// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! GitHub #96: variants of a derived union that share an IDL name are one
//! branch with the labels of all of them, as the IDL route declares it:
//! `case B: case C: case D: string bcd;`.
//!
//! The oracle is the issue's IDL, composed with `zerodds-idl-compose` and
//! named by `zerodds-types` (`support/idl_route.rs`): the MINIMAL and
//! COMPLETE identifiers and the COMPLETE object of the derived union are
//! those of the IDL's (one member `bcd` whose `label_seq` holds the three
//! labels in the order of the variants, as the IDL route keeps the order of
//! a case's labels), also with the variants written in another order.
//! The octets are those of XTypes 1.3 §7.4.3.5.3 rules (10) and (26):
//! the discriminator a variant names, then the string. That the derived
//! union and the one `zerodds-build` generates from the IDL write the same
//! octets is held by `crates/zerodds-build/tests/dds_type.rs`
//! (`xtypes_7_3_4_7_4_issue_33_a_derived_type_and_its_idl_are_one_type`).

#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic, missing_docs)]

#[path = "support/idl_route.rs"]
mod idl_route;

use idl_route::{derived_identity, hex, identity};
use zerodds_codec::{DdsType, Encapsulation};

#[derive(DdsType, Debug, Clone, Copy, PartialEq)]
#[dds(name = "u::MyUnionDiscriminator")]
enum MyUnionDiscriminator {
    A,
    B,
    C,
    D,
}

/// The issue's union, as its proposal writes it.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "u::MyUnion", discriminator = "MyUnionDiscriminator")]
enum MyUnion {
    #[dds(case = MyUnionDiscriminator::A, name = "a")]
    A(u8),
    #[dds(case = MyUnionDiscriminator::B, name = "bcd")]
    B(String),
    #[dds(case = MyUnionDiscriminator::C, name = "bcd")]
    C(String),
    #[dds(case = MyUnionDiscriminator::D, name = "bcd")]
    D(String),
}

/// The same union with the variants of `bcd` in another order and apart.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "u::MyUnion", discriminator = "MyUnionDiscriminator")]
enum MyUnionShuffled {
    #[dds(case = MyUnionDiscriminator::D, name = "bcd")]
    D(String),
    #[dds(case = MyUnionDiscriminator::A, name = "a")]
    A(u8),
    #[dds(case = MyUnionDiscriminator::C, name = "bcd")]
    C(String),
    #[dds(case = MyUnionDiscriminator::B, name = "bcd")]
    B(String),
}

/// The issue's IDL, with the extensibility the derived union has unsaid.
const IDL: &str = "\
module u {
    enum MyUnionDiscriminator { A, B, C, D };
    @appendable union MyUnion switch (u::MyUnionDiscriminator) {
        case A: uint8 a;
        case B: case C: case D: string bcd;
    };
};
";

/// IDL 4.2 §7.4.1.4.4.4.2: one case with three labels and one member, the
/// labels in the order of the variants.
#[test]
fn gh96_variants_of_one_name_export_one_case_with_their_labels() {
    let expected = "module u { enum MyUnionDiscriminator { A, B, C, D }; };\n\
                    module u { @appendable union MyUnion switch (::u::MyUnionDiscriminator) { \
                    case ::u::A: uint8 a; case ::u::B: case ::u::C: case ::u::D: string bcd; }; \
                    };\n";
    assert_eq!(MyUnion::idl().expect("the IDL"), expected);
    // The member stands where its first variant does.
    assert_eq!(
        MyUnionShuffled::idl().expect("the IDL"),
        "module u { enum MyUnionDiscriminator { A, B, C, D }; };\n\
         module u { @appendable union MyUnion switch (::u::MyUnionDiscriminator) { case ::u::D: \
         case ::u::C: case ::u::B: string bcd; case ::u::A: uint8 a; }; };\n"
    );
}

/// DDS-XTypes 1.3 §7.3.4.5, §7.3.4.6: the MINIMAL and COMPLETE identifiers
/// and the COMPLETE object of the derived union are the IDL's.
#[test]
fn gh96_the_derived_union_has_the_identifiers_of_its_idl() {
    let route = identity(IDL, "u::MyUnion");
    let derived = derived_identity::<MyUnion>("u::MyUnion");
    assert_eq!(derived, route);
    // With the variants of `bcd` first, the member stands first: another
    // type, whose members are in declaration order (§7.3.4.5.3) and whose
    // labels are in the order of the variants, as the IDL route keeps them.
    let shuffled = derived_identity::<MyUnionShuffled>("u::MyUnion");
    let reordered = identity(
        "module u { enum MyUnionDiscriminator { A, B, C, D }; @appendable union MyUnion switch \
         (u::MyUnionDiscriminator) { case D: case C: case B: string bcd; case A: uint8 a; }; };",
        "u::MyUnion",
    );
    assert_eq!(shuffled, reordered);
    assert_ne!(shuffled.complete, route.complete);
}

fn encoded<T: zerodds_codec::DdsSerialize>(value: &T, encapsulation: Encapsulation) -> Vec<u8> {
    let mut out = Vec::new();
    zerodds_codec::encode(value, encapsulation, &mut out).expect("encode");
    out
}

/// XTypes 1.3 §7.4.3.5.3 rules (10) and (26): an `@appendable` union under
/// XCDR2 is its DHEADER, the discriminator (the enumerator's value as a
/// `long`) and the member; under XCDR1 without the DHEADER. Each variant
/// goes out under its own label, and each label reads back as the variant
/// that names it, in all four encodings.
#[test]
fn gh96_each_variant_goes_out_under_its_label_and_reads_back() {
    for (value, label) in [
        (MyUnion::B("Hi".into()), 1u8),
        (MyUnion::C("Hi".into()), 2),
        (MyUnion::D("Hi".into()), 3),
    ] {
        let xcdr2 = encoded(&value, Encapsulation::Xcdr2Le);
        let expected = [0x0b, 0, 0, 0, label, 0, 0, 0, 3, 0, 0, 0, b'H', b'i', 0];
        assert_eq!(xcdr2, expected, "{value:?}: {}", hex(&xcdr2));
        let xcdr1 = encoded(&value, Encapsulation::Xcdr1Le);
        assert_eq!(xcdr1, expected[4..], "{value:?}: {}", hex(&xcdr1));
        for encapsulation in Encapsulation::ALL {
            let bytes = encoded(&value, encapsulation);
            let back: MyUnion = zerodds_codec::decode(&bytes, encapsulation).expect("read back");
            assert_eq!(back, value, "{encapsulation:?}");
            let shuffled: MyUnionShuffled =
                zerodds_codec::decode(&bytes, encapsulation).expect("read back");
            let text = String::from("Hi");
            assert_eq!(
                shuffled,
                match label {
                    1 => MyUnionShuffled::B(text),
                    2 => MyUnionShuffled::C(text),
                    _ => MyUnionShuffled::D(text),
                },
                "{encapsulation:?}"
            );
        }
    }
    let a = encoded(&MyUnion::A(7), Encapsulation::Xcdr2Le);
    assert_eq!(a, [5, 0, 0, 0, 0, 0, 0, 0, 7], "{}", hex(&a));
}

/// DDS-XTypes 1.4 Beta 1 §7.6.7.1: a filter names the shared branch by
/// its member's name, and the discriminator by `#discriminator`, the
/// enumerator's name (DDS 1.4 Annex B.2).
#[test]
fn gh96_a_filter_reads_the_shared_branch_and_the_label() {
    use zerodds_dcps::DdsType as _;
    let value = MyUnion::C("Hi".into());
    assert_eq!(
        value.field_value("bcd"),
        Some(zerodds_dcps::FilterValue::String("Hi".into()))
    );
    assert_eq!(
        value.field_value("#discriminator"),
        Some(zerodds_dcps::FilterValue::String("C".into()))
    );
    assert!(MyUnion::A(1).field_unselected("bcd"));
    assert!(!value.field_unselected("bcd"));
}

/// A union whose discriminator's default, `0`, is a label of a shared
/// branch.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "u::Count", discriminator = "i32", extensibility = "final")]
enum Count {
    #[dds(case = 1, name = "n")]
    One(String),
    #[dds(case = 0, name = "n")]
    Nought(String),
}

/// XTypes 1.3 Table 9: a union's default is its discriminator's default
/// and the member that selects at its own default; where that label is
/// one of a shared branch's, the variant that names it. The same from the
/// description (`DdsMember::default_member`) and from the deserializer
/// of a struct the sample does not carry (`default_struct`).
#[test]
fn gh96_the_default_is_the_variant_of_the_discriminators_default() {
    use zerodds_codec::DdsMember as _;
    assert_eq!(
        Count::default_member().expect("a default"),
        Count::Nought(String::new())
    );
    assert_eq!(
        zerodds_codec::codec::default_struct::<Count>().expect("a default"),
        Count::Nought(String::new())
    );
    assert_eq!(
        MyUnion::default_member().expect("a default"),
        MyUnion::A(0),
        "`A`, the first enumerator, selects `a`"
    );
    let bytes = encoded(&Count::One("x".into()), Encapsulation::Xcdr2Le);
    assert_eq!(bytes, [1, 0, 0, 0, 2, 0, 0, 0, b'x', 0], "{}", hex(&bytes));
}
