// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! GitHub #81: a struct of `derive(DdsType)` with a `#[dds(parent)]`
//! field derives from the struct that field holds, as the IDL route
//! declares it: `struct Cat : Animal { uint8 lives; };` (DDS-XTypes 1.3
//! §7.2.2.4.5), the language binding of §7.5.1.4.1.3 ("as if an instance
//! of the base type were the first member of the subtype").
//!
//! The oracle is the IDL, composed with `zerodds-idl-compose` and named by
//! `zerodds-types` (`support/idl_route.rs`): the MINIMAL and COMPLETE
//! identifiers and the COMPLETE object of the derived struct are those of
//! the IDL's, whose header names the base (`CompleteStructHeader.base_type`,
//! §7.3.4.5). The octets follow §7.4.1.1.5.1, "exactly as if all of the
//! members had been defined, in the same order, in the most-derived type":
//! a derived struct writes and reads as the struct that declares the
//! base's members and its own, under `@final`, `@appendable` and
//! `@mutable` (one DHEADER, member ids that go on from the base's), in the
//! four encodings. The key is the base's (§7.2.2.4.5: "The derived type
//! does not define any key fields"). That the derived struct and the one
//! `zerodds-build` generates from the IDL write the same octets is held by
//! `crates/zerodds-build/tests/dds_type.rs`
//! (`xtypes_7_3_4_7_4_issue_33_a_derived_type_and_its_idl_are_one_type`).

#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic, missing_docs)]

#[path = "support/idl_route.rs"]
mod idl_route;

use idl_route::{derived_identity, hex, identity};
use zerodds_codec::{DdsSerialize, DdsType, Encapsulation};
use zerodds_types::type_object::CompleteTypeObject;

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "zoo::Animal")]
struct Animal {
    #[dds(key)]
    id: u8,
    name: String,
}

/// The issue's types.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "zoo::Cat")]
struct Cat {
    #[dds(parent)]
    animal: Animal,
    lives: u8,
}

/// Three levels: `Kitten : Cat : Animal`.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "zoo::Kitten")]
struct Kitten {
    toy: String,
    #[dds(parent)]
    cat: Cat,
}

/// The members of `Cat` declared in one struct: the same octets.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "zoo::CatFlat")]
struct CatFlat {
    #[dds(key)]
    id: u8,
    name: String,
    lives: u8,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "zoo::KittenFlat")]
struct KittenFlat {
    #[dds(key)]
    id: u8,
    name: String,
    lives: u8,
    toy: String,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "zoo::FinalAnimal", extensibility = "final")]
struct FinalAnimal {
    #[dds(key)]
    id: u8,
    name: String,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "zoo::FinalCat", extensibility = "final")]
struct FinalCat {
    #[dds(parent)]
    animal: FinalAnimal,
    lives: u8,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "zoo::FinalCatFlat", extensibility = "final")]
struct FinalCatFlat {
    #[dds(key)]
    id: u8,
    name: String,
    lives: u8,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "zoo::MutableAnimal", extensibility = "mutable")]
struct MutableAnimal {
    #[dds(key)]
    id: u8,
    name: String,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "zoo::MutableCat", extensibility = "mutable")]
struct MutableCat {
    #[dds(parent)]
    animal: MutableAnimal,
    lives: u8,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "zoo::MutableCatFlat", extensibility = "mutable")]
struct MutableCatFlat {
    #[dds(key)]
    id: u8,
    name: String,
    lives: u8,
}

/// A generic struct with a parent, and one that borrows.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "zoo::Tagged_{T}")]
struct Tagged<T> {
    #[dds(parent)]
    animal: Animal,
    tag: T,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "zoo::Noted")]
struct Noted<'a> {
    #[dds(parent)]
    animal: Animal,
    note: &'a str,
}

const IDL: &str = "\
module zoo {
    @appendable struct Animal { @key uint8 id; string name; };
    @appendable struct Cat : zoo::Animal { uint8 lives; };
    @appendable struct Kitten : zoo::Cat { string toy; };
};
";

fn cat() -> Cat {
    Cat {
        animal: Animal {
            id: 7,
            name: "Tom".into(),
        },
        lives: 9,
    }
}

fn encoded<T: DdsSerialize>(value: &T, encapsulation: Encapsulation) -> Vec<u8> {
    let mut out = Vec::new();
    zerodds_codec::encode(value, encapsulation, &mut out).expect("encode");
    out
}

/// IDL 4.2 §7.4.1.4.4.4.1 and DDS-XTypes 1.3 §7.2.2.4.5: the derived
/// struct exports `struct Cat : ::zoo::Animal` with its own member, the
/// base declared before it; three levels name their own base each.
#[test]
fn gh81_a_derived_struct_exports_struct_name_colon_base() {
    assert_eq!(
        Cat::idl().expect("the IDL"),
        "module zoo { @appendable struct Animal { @key uint8 id; string name; }; };\n\
         module zoo { @appendable struct Cat : ::zoo::Animal { uint8 lives; }; };\n"
    );
    assert_eq!(
        Kitten::idl().expect("the IDL"),
        "module zoo { @appendable struct Animal { @key uint8 id; string name; }; };\n\
         module zoo { @appendable struct Cat : ::zoo::Animal { uint8 lives; }; };\n\
         module zoo { @appendable struct Kitten : ::zoo::Cat { string toy; }; };\n"
    );
}

/// DDS-XTypes 1.3 §7.3.4.5, §7.3.4.6: the MINIMAL and COMPLETE identifiers
/// and the COMPLETE object of `Cat` and `Kitten` are those of the IDL's;
/// the object's header names the base's COMPLETE identifier.
#[test]
fn gh81_the_derived_struct_has_the_identifiers_of_its_idl() {
    for name in ["zoo::Animal", "zoo::Cat", "zoo::Kitten"] {
        let route = identity(IDL, name);
        let derived = match name {
            "zoo::Animal" => derived_identity::<Animal>(name),
            "zoo::Cat" => derived_identity::<Cat>(name),
            _ => derived_identity::<Kitten>(name),
        };
        assert_eq!(derived, route, "{name}");
    }
    let animal = identity(IDL, "zoo::Animal");
    let CompleteTypeObject::Struct(cat) = identity(IDL, "zoo::Cat").object else {
        panic!("a struct");
    };
    assert_eq!(cat.header.base_type, animal.complete);
    assert_eq!(cat.member_seq.len(), 1, "the own member, `lives`");
    assert_ne!(
        <Cat as zerodds_dcps::DdsType>::type_identifier(),
        <CatFlat as zerodds_dcps::DdsType>::type_identifier(),
        "a derived struct is another type than the flat one"
    );
}

/// DDS-XTypes 1.3 §7.4.1.1.5.1 and §7.4.3.5.3: the base's members first,
/// then the own, as the struct that declares them all; one DHEADER for an
/// `@appendable` struct under XCDR2, none under XCDR1. Read back in all
/// four encodings, also as the flat struct and the flat one as the
/// derived.
#[test]
fn gh81_the_base_members_go_first_as_if_declared_in_the_derived_struct() {
    let cat = cat();
    let xcdr2 = encoded(&cat, Encapsulation::Xcdr2Le);
    assert_eq!(
        xcdr2,
        [
            0x0d, 0, 0, 0, 7, 0, 0, 0, 4, 0, 0, 0, b'T', b'o', b'm', 0, 9
        ],
        "{}",
        hex(&xcdr2)
    );
    let xcdr1 = encoded(&cat, Encapsulation::Xcdr1Le);
    assert_eq!(xcdr1, xcdr2[4..], "{}", hex(&xcdr1));
    let flat = CatFlat {
        id: 7,
        name: "Tom".into(),
        lives: 9,
    };
    let kitten = Kitten {
        toy: "ball".into(),
        cat: cat.clone(),
    };
    let kitten_flat = KittenFlat {
        id: 7,
        name: "Tom".into(),
        lives: 9,
        toy: "ball".into(),
    };
    for encapsulation in Encapsulation::ALL {
        let bytes = encoded(&cat, encapsulation);
        assert_eq!(bytes, encoded(&flat, encapsulation), "{encapsulation:?}");
        let back: Cat = zerodds_codec::decode(&bytes, encapsulation).expect("read back");
        assert_eq!(back, cat, "{encapsulation:?}");
        let as_flat: CatFlat = zerodds_codec::decode(&bytes, encapsulation).expect("read flat");
        assert_eq!(as_flat, flat, "{encapsulation:?}");

        let bytes = encoded(&kitten, encapsulation);
        assert_eq!(
            bytes,
            encoded(&kitten_flat, encapsulation),
            "{encapsulation:?}"
        );
        let back: Kitten = zerodds_codec::decode(&bytes, encapsulation).expect("read back");
        assert_eq!(back, kitten, "{encapsulation:?}");
    }
}

/// `@final` and `@mutable` (DDS-XTypes 1.3 §7.4.3.5.3 rules (21) to (25)):
/// a mutable derived struct carries one EMHEADER per member, the base's
/// included, with member ids that go on from the base's
/// (§7.3.1.2.1.1); its octets are the flat struct's and it reads back
/// from them in any order the stream names the members.
#[test]
fn gh81_final_and_mutable_derived_structs_are_their_flat_structs() {
    let final_cat = FinalCat {
        animal: FinalAnimal {
            id: 1,
            name: "A".into(),
        },
        lives: 2,
    };
    let final_flat = FinalCatFlat {
        id: 1,
        name: "A".into(),
        lives: 2,
    };
    let mutable_cat = MutableCat {
        animal: MutableAnimal {
            id: 3,
            name: "B".into(),
        },
        lives: 4,
    };
    let mutable_flat = MutableCatFlat {
        id: 3,
        name: "B".into(),
        lives: 4,
    };
    for encapsulation in Encapsulation::ALL {
        let bytes = encoded(&final_cat, encapsulation);
        assert_eq!(
            bytes,
            encoded(&final_flat, encapsulation),
            "{encapsulation:?}"
        );
        let back: FinalCat = zerodds_codec::decode(&bytes, encapsulation).expect("read back");
        assert_eq!(back, final_cat, "{encapsulation:?}");

        let bytes = encoded(&mutable_cat, encapsulation);
        assert_eq!(
            bytes,
            encoded(&mutable_flat, encapsulation),
            "{encapsulation:?}"
        );
        let back: MutableCat = zerodds_codec::decode(&bytes, encapsulation).expect("read back");
        assert_eq!(back, mutable_cat, "{encapsulation:?}");
    }
    assert_eq!(
        <MutableCat as zerodds_dcps::DdsType>::EXTENSIBILITY,
        zerodds_dcps::Extensibility::Mutable
    );
}

/// DDS-XTypes 1.3 §7.2.2.4.5 and §7.6.8: a derived struct is keyed by its
/// base's key members; its key holder and KeyHash are those of the flat
/// struct with the same key.
#[test]
fn gh81_the_key_is_the_bases() {
    let cat = cat();
    const { assert!(<Cat as zerodds_dcps::DdsType>::HAS_KEY) };
    const { assert!(<Kitten as zerodds_dcps::DdsType>::HAS_KEY) };
    assert_eq!(zerodds_codec::key_holder(&cat).expect("holder"), [7]);
    let flat = CatFlat {
        id: 7,
        name: String::new(),
        lives: 0,
    };
    assert_eq!(
        zerodds_codec::key_hash(&cat).expect("key hash"),
        zerodds_codec::key_hash(&flat).expect("key hash")
    );
    assert_eq!(
        zerodds_dcps::DdsType::key_hash(&cat),
        Some([7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])
    );
    let other = Cat {
        animal: Animal {
            id: 7,
            name: "Felix".into(),
        },
        lives: 1,
    };
    assert_eq!(
        zerodds_dcps::DdsType::key_hash(&other),
        zerodds_dcps::DdsType::key_hash(&cat),
        "the members outside the key do not change it"
    );
    let back: Cat =
        zerodds_codec::from_key_holder(&zerodds_codec::key_holder(&cat).expect("holder"))
            .expect("from the holder");
    assert_eq!(back.animal.id, 7);
    assert_eq!(back.lives, 0, "a member outside the key at its default");
}

/// A filter reaches a base's member by its name (DDS 1.4 Annex B); the
/// default (XTypes 1.3 Table 9) is the base's and the own members' each.
#[test]
fn gh81_a_filter_and_the_default_reach_the_base() {
    use zerodds_dcps::DdsType as _;
    let cat = cat();
    assert_eq!(
        cat.field_value("name"),
        Some(zerodds_dcps::FilterValue::String("Tom".into()))
    );
    assert_eq!(
        cat.field_value("id"),
        Some(zerodds_dcps::FilterValue::Int(7))
    );
    assert_eq!(
        cat.field_value("lives"),
        Some(zerodds_dcps::FilterValue::Int(9))
    );
    assert_eq!(cat.field_value("animal"), None, "the field is no member");
    let kitten = Kitten {
        toy: "ball".into(),
        cat,
    };
    assert_eq!(
        kitten.field_value("id"),
        Some(zerodds_dcps::FilterValue::Int(7))
    );
    assert_eq!(
        zerodds_codec::codec::default_struct::<Cat>().expect("a default"),
        Cat {
            animal: Animal {
                id: 0,
                name: String::new()
            },
            lives: 0
        }
    );
}

/// A generic struct with a parent and one that borrows: each
/// instantiation derives from the base, and a borrowed member is lent out
/// of the sample.
#[test]
fn gh81_a_generic_and_a_borrowing_struct_derive_from_a_base() {
    let tagged = Tagged {
        animal: Animal {
            id: 2,
            name: "Rex".into(),
        },
        tag: 5u32,
    };
    assert_eq!(
        <Tagged<u32> as zerodds_dcps::DdsType>::type_name(),
        "zoo::Tagged_unsigned_long"
    );
    assert!(
        Tagged::<u32>::idl()
            .expect("the IDL")
            .contains("struct Tagged_unsigned_long : ::zoo::Animal { unsigned long tag; };")
    );
    let noted = Noted {
        animal: Animal {
            id: 3,
            name: "Max".into(),
        },
        note: "lent",
    };
    for encapsulation in Encapsulation::ALL {
        let bytes = encoded(&tagged, encapsulation);
        let back: Tagged<u32> = zerodds_codec::decode(&bytes, encapsulation).expect("read back");
        assert_eq!(back, tagged, "{encapsulation:?}");
        let bytes = encoded(&noted, encapsulation);
        let back: Noted<'_> = zerodds_codec::decode(&bytes, encapsulation).expect("read back");
        assert_eq!(back, noted, "{encapsulation:?}");
        assert!(bytes.as_ptr_range().contains(&back.note.as_ptr()));
    }
}

/// GitHub #81, follow-up: a level without members of its own,
/// `struct Mammal : Animal { };` (IDL 4.2 §7.4.13.4.1 allows a derived
/// struct with no members), between the base and `Cat`.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "farm::Animal")]
struct FarmAnimal {
    #[dds(key)]
    id: u8,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "farm::Mammal")]
struct Mammal {
    #[dds(parent)]
    animal: FarmAnimal,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "farm::Cat")]
struct FarmCat {
    #[dds(parent)]
    mammal: Mammal,
    lives: u8,
}

/// The members of `farm::Cat` declared in one struct.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "farm::CatFlat")]
struct FarmCatFlat {
    #[dds(key)]
    id: u8,
    lives: u8,
}

const FARM_IDL: &str = "\
module farm {
    @appendable struct Animal { @key uint8 id; };
    @appendable struct Mammal : farm::Animal { };
    @appendable struct Cat : farm::Mammal { uint8 lives; };
};
";

fn farm_cat() -> FarmCat {
    FarmCat {
        mammal: Mammal {
            animal: FarmAnimal { id: 7 },
        },
        lives: 9,
    }
}

/// IDL 4.2 §7.4.13.4.1, DDS-XTypes 1.3 §7.2.2.4.5: the level without
/// members exports `struct Mammal : ::farm::Animal { };`, and `Cat` names
/// it as its base.
#[test]
fn gh81_a_level_without_members_exports_an_empty_derived_struct() {
    assert_eq!(
        FarmCat::idl().expect("the IDL"),
        "module farm { @appendable struct Animal { @key uint8 id; }; };\n\
         module farm { @appendable struct Mammal : ::farm::Animal { }; };\n\
         module farm { @appendable struct Cat : ::farm::Mammal { uint8 lives; }; };\n"
    );
}

/// DDS-XTypes 1.3 §7.3.4.5, §7.3.4.6: the MINIMAL and COMPLETE identifiers
/// of all three levels are those of the IDL's; `Mammal`'s object has no
/// member and names `Animal`, `Cat`'s names `Mammal`.
#[test]
fn gh81_a_level_without_members_has_the_identifiers_of_its_idl() {
    for name in ["farm::Animal", "farm::Mammal", "farm::Cat"] {
        let route = identity(FARM_IDL, name);
        let derived = match name {
            "farm::Animal" => derived_identity::<FarmAnimal>(name),
            "farm::Mammal" => derived_identity::<Mammal>(name),
            _ => derived_identity::<FarmCat>(name),
        };
        assert_eq!(derived, route, "{name}");
    }
    let animal = identity(FARM_IDL, "farm::Animal");
    let mammal = identity(FARM_IDL, "farm::Mammal");
    let CompleteTypeObject::Struct(mammal_object) = mammal.object.clone() else {
        panic!("a struct");
    };
    assert_eq!(mammal_object.header.base_type, animal.complete);
    assert!(mammal_object.member_seq.is_empty(), "no member of its own");
    let CompleteTypeObject::Struct(cat) = identity(FARM_IDL, "farm::Cat").object else {
        panic!("a struct");
    };
    assert_eq!(cat.header.base_type, mammal.complete);
    assert_eq!(cat.member_seq.len(), 1, "the own member, `lives`");
}

/// DDS-XTypes 1.3 §7.4.1.1.5.1: over two levels, one without members, the
/// octets are those of the flat struct in all four encodings, and read
/// back; `Mammal` writes as `Animal`.
#[test]
fn gh81_a_level_without_members_writes_as_the_flat_struct() {
    let cat = farm_cat();
    let flat = FarmCatFlat { id: 7, lives: 9 };
    assert_eq!(
        encoded(&cat, Encapsulation::Xcdr2Le),
        [2, 0, 0, 0, 7, 9],
        "one DHEADER, then `id` and `lives`"
    );
    for encapsulation in Encapsulation::ALL {
        let bytes = encoded(&cat, encapsulation);
        assert_eq!(bytes, encoded(&flat, encapsulation), "{encapsulation:?}");
        let back: FarmCat = zerodds_codec::decode(&bytes, encapsulation).expect("read back");
        assert_eq!(back, cat, "{encapsulation:?}");
        let as_flat: FarmCatFlat = zerodds_codec::decode(&bytes, encapsulation).expect("read flat");
        assert_eq!(as_flat, flat, "{encapsulation:?}");
        assert_eq!(
            encoded(&cat.mammal, encapsulation),
            encoded(&cat.mammal.animal, encapsulation),
            "{encapsulation:?}"
        );
    }
}

/// DDS-XTypes 1.3 §7.2.2.4.5 and §7.6.8: over two levels the key is
/// `Animal`'s `id`; a filter reaches it by its name.
#[test]
fn gh81_a_level_without_members_keeps_the_bases_key() {
    use zerodds_dcps::DdsType as _;
    const { assert!(<Mammal as zerodds_dcps::DdsType>::HAS_KEY) };
    const { assert!(<FarmCat as zerodds_dcps::DdsType>::HAS_KEY) };
    let cat = farm_cat();
    assert_eq!(zerodds_codec::key_holder(&cat).expect("holder"), [7]);
    assert_eq!(
        zerodds_codec::key_hash(&cat).expect("key hash"),
        zerodds_codec::key_hash(&FarmCatFlat { id: 7, lives: 0 }).expect("key hash")
    );
    assert_eq!(
        cat.field_value("id"),
        Some(zerodds_dcps::FilterValue::Int(7))
    );
    assert_eq!(cat.field_value("mammal"), None, "the field is no member");
    let back: FarmCat =
        zerodds_codec::from_key_holder(&zerodds_codec::key_holder(&cat).expect("holder"))
            .expect("from the holder");
    assert_eq!(back.mammal.animal.id, 7);
    assert_eq!(back.lives, 0, "a member outside the key at its default");
}
