// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! GitHub #97, part (b): `#[dds(from = "P", into = "P")]` (or `try_from`)
//! of `derive(DdsType)`. The type is written and read as `P`, a struct or
//! union of `derive(DdsType)`, and is the IDL type `P` is: no hand-written
//! impl for a newtype such as the issue's `Duration(std::time::Duration)`.
//!
//! The oracle is `P` itself. The proxy type has `P`'s member list and
//! extensibility, its IDL, `TYPE_NAME`, `EXTENSIBILITY`, `HAS_KEY`,
//! `IS_NESTED`, its `TypeIdentifier`s and `TypeObject`s, its octets in the
//! four encodings (also through the `zerodds_dcps::DdsType` methods), its
//! key holder, KeyHash and the key read from the body, its filter values
//! and its default; as a member of another struct it is `P` as that
//! member. A refused `try_from` refuses the sample with the error's text.
//! That such a type is no base (`#[dds(parent)]`) is held, as a compile
//! error, by `crates/zerodds-build/tests/dds_type.rs`
//! (`gh97_a_type_with_from_and_into_as_a_parent_does_not_compile`).

#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic, missing_docs)]

use std::collections::BTreeSet;
use std::marker::PhantomData;

use zerodds_codec::codec::{DdsMember, DdsTypeInfo, ValueDesc};
use zerodds_codec::{CodecError, DdsSerialize, DdsType, Encapsulation, WireError};
use zerodds_dcps::DdsType as DcpsType;
use zerodds_dcps::FilterValue;
use zerodds_types::from_ast::TypeObjectForm;

/// The issue's IDL type: `@nested @final struct Duration { uint64 secs;
/// uint32 nanos; };` in the module `util`. `pub`, as the `pub` type
/// written as it: the impls of `Duration` name it (`type Members`), and
/// a private type there does not compile (E0446).
#[derive(DdsType, Debug, Clone, Copy, PartialEq)]
#[dds(name = "util::Duration", extensibility = "final", nested)]
pub struct DurationIdl {
    pub secs: u64,
    pub nanos: u32,
}

/// The issue's newtype.
#[derive(DdsType, Debug, Clone, Copy, PartialEq)]
#[dds(from = "DurationIdl", into = "DurationIdl")]
pub struct Duration(pub std::time::Duration);

impl From<DurationIdl> for Duration {
    fn from(idl: DurationIdl) -> Self {
        Self(
            std::time::Duration::from_secs(idl.secs)
                .saturating_add(std::time::Duration::from_nanos(u64::from(idl.nanos))),
        )
    }
}

impl From<&Duration> for DurationIdl {
    fn from(duration: &Duration) -> Self {
        Self {
            secs: duration.0.as_secs(),
            nanos: duration.0.subsec_nanos(),
        }
    }
}

/// The same newtype through `TryFrom`: a `nanos` of 10^9 or more is
/// refused.
#[derive(DdsType, Debug, Clone, Copy, PartialEq)]
#[dds(try_from = "DurationIdl", into = "DurationIdl")]
struct Checked(std::time::Duration);

impl TryFrom<DurationIdl> for Checked {
    type Error = &'static str;

    fn try_from(idl: DurationIdl) -> Result<Self, Self::Error> {
        if idl.nanos >= 1_000_000_000 {
            return Err("fewer than 10^9 nanoseconds past the second");
        }
        Ok(Self(std::time::Duration::new(idl.secs, idl.nanos)))
    }
}

impl From<&Checked> for DurationIdl {
    fn from(checked: &Checked) -> Self {
        Self {
            secs: checked.0.as_secs(),
            nanos: checked.0.subsec_nanos(),
        }
    }
}

/// A keyed `@mutable` topic type, and a type that holds its names in a
/// `BTreeSet`, which goes out as the sorted `sequence<string>`.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "util::Labels", extensibility = "mutable")]
struct LabelsIdl {
    #[dds(key)]
    owner: u32,
    #[dds(bound = 8)]
    names: Vec<String>,
    note: Option<String>,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(from = "LabelsIdl", into = "LabelsIdl")]
struct Labels {
    owner: u32,
    names: BTreeSet<String>,
    note: Option<String>,
}

impl From<LabelsIdl> for Labels {
    fn from(idl: LabelsIdl) -> Self {
        Self {
            owner: idl.owner,
            names: idl.names.into_iter().collect(),
            note: idl.note,
        }
    }
}

impl From<&Labels> for LabelsIdl {
    fn from(labels: &Labels) -> Self {
        Self {
            owner: labels.owner,
            names: labels.names.iter().cloned().collect(),
            note: labels.note.clone(),
        }
    }
}

/// A union, and a Rust enum written as it: the proxy is an enum whose
/// variants carry data and that names no discriminator. The
/// discriminator's default, 0, selects `count` (XTypes 1.3 Table 9).
#[derive(DdsType, Debug, Clone, Copy, PartialEq)]
#[dds(name = "util::Limit", discriminator = "i16")]
enum LimitIdl {
    #[dds(case = 0)]
    Count(u32),
    #[dds(case = 2)]
    Bytes(u64),
}

#[derive(DdsType, Debug, Clone, Copy, PartialEq)]
#[dds(from = "LimitIdl", into = "LimitIdl")]
enum Limit {
    Count(u32),
    Bytes(u64),
}

impl From<LimitIdl> for Limit {
    fn from(idl: LimitIdl) -> Self {
        match idl {
            LimitIdl::Count(count) => Self::Count(count),
            LimitIdl::Bytes(bytes) => Self::Bytes(bytes),
        }
    }
}

impl From<&Limit> for LimitIdl {
    fn from(limit: &Limit) -> Self {
        match *limit {
            Limit::Count(count) => Self::Count(count),
            Limit::Bytes(bytes) => Self::Bytes(bytes),
        }
    }
}

/// The proxy types as members, and the same structs over the types they
/// name, under one IDL name each.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "util::Span")]
struct Span {
    start: Duration,
    length: Duration,
    limit: Limit,
    label: String,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "util::Span")]
struct SpanIdl {
    start: DurationIdl,
    length: DurationIdl,
    limit: LimitIdl,
    label: String,
}

/// A proxy type as a key member: a struct without key members of its
/// own, so all its members are in the key holder (XTypes 1.3 §7.6.8).
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "util::Timed")]
struct Timed {
    #[dds(key)]
    at: Duration,
    value: u8,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "util::Timed")]
struct TimedIdl {
    #[dds(key)]
    at: DurationIdl,
    value: u8,
}

/// A `try_from` member: a refusal names the offset the value began at.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "util::Window")]
struct Window {
    start: Checked,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "util::Window")]
struct WindowIdl {
    start: DurationIdl,
}

fn encoded<T: DdsSerialize>(value: &T, encapsulation: Encapsulation) -> Vec<u8> {
    let mut out = Vec::new();
    zerodds_codec::encode(value, encapsulation, &mut out).expect("encode");
    out
}

fn duration() -> (Duration, DurationIdl) {
    (
        Duration(std::time::Duration::new(3, 500)),
        DurationIdl {
            secs: 3,
            nanos: 500,
        },
    )
}

fn labels() -> (Labels, LabelsIdl) {
    let labels = Labels {
        owner: 17,
        names: ["b", "a", "c"].into_iter().map(String::from).collect(),
        note: None,
    };
    let idl = LabelsIdl {
        owner: 17,
        names: vec!["a".into(), "b".into(), "c".into()],
        note: None,
    };
    (labels, idl)
}

/// Holds `A` and `B` to one type: the call compiles only then.
fn same_type<A, B>(_: PhantomData<A>, _: PhantomData<B>)
where
    PhantomData<A>: Into<PhantomData<B>>,
    A: Same<B>,
{
}

trait Same<T> {}

impl<T> Same<T> for T {}

/// The DCPS constants and identity of `T` are those of `P`.
fn same_identity<T, P>()
where
    T: DdsTypeInfo + DcpsType,
    P: DdsTypeInfo + DcpsType,
{
    let name = P::TYPE_NAME;
    assert_eq!(T::TYPE_NAME, P::TYPE_NAME, "{name}");
    assert_eq!(T::EXTENSIBILITY, P::EXTENSIBILITY, "{name}");
    assert_eq!(T::HAS_KEY, P::HAS_KEY, "{name}");
    assert_eq!(T::IS_NESTED, P::IS_NESTED, "{name}");
    assert_eq!(T::type_name(), P::type_name(), "{name}");
    assert_eq!(T::type_identifier(), P::type_identifier(), "{name}");
    assert_ne!(
        T::type_identifier(),
        zerodds_types::TypeIdentifier::None,
        "{name}"
    );
    assert_eq!(T::type_object(), P::type_object(), "{name}");
    assert!(T::type_object().is_some(), "{name}");
    assert_eq!(
        T::type_object_dependencies(),
        P::type_object_dependencies(),
        "{name}"
    );
    assert_eq!(T::key_holder_max_size(), P::key_holder_max_size(), "{name}");
    let kept = TypeObjectForm::default().with_minimal_type_flags_kept(true);
    assert_eq!(
        T::type_identifier_in(kept),
        P::type_identifier_in(kept),
        "{name}"
    );
    assert_eq!(T::type_object_in(kept), P::type_object_in(kept), "{name}");
    assert_eq!(
        zerodds_codec::idl::<T>().expect("the IDL"),
        zerodds_codec::idl::<P>().expect("the IDL"),
        "{name}"
    );
    assert_eq!(T::LAYOUT.name, P::LAYOUT.name);
}

/// The description, the DCPS constants and the identity of a proxy type
/// are those of the type it names: a nested `@final` struct, a keyed
/// `@mutable` topic type and a union.
#[test]
fn gh97_a_proxy_type_has_the_description_and_identity_of_the_type_it_names() {
    same_type(
        PhantomData::<<Duration as DdsTypeInfo>::Members>,
        PhantomData::<<DurationIdl as DdsTypeInfo>::Members>,
    );
    same_type(
        PhantomData::<<Duration as DdsTypeInfo>::Extensibility>,
        PhantomData::<<DurationIdl as DdsTypeInfo>::Extensibility>,
    );
    same_type(
        PhantomData::<<Labels as DdsTypeInfo>::Members>,
        PhantomData::<<LabelsIdl as DdsTypeInfo>::Members>,
    );
    same_type(
        PhantomData::<<Limit as DdsTypeInfo>::Members>,
        PhantomData::<<LimitIdl as DdsTypeInfo>::Members>,
    );
    same_identity::<Duration, DurationIdl>();
    same_identity::<Checked, DurationIdl>();
    same_identity::<Labels, LabelsIdl>();
    same_identity::<Limit, LimitIdl>();
    const { assert!(<Duration as DcpsType>::IS_NESTED) };
    const { assert!(!<Duration as DcpsType>::HAS_KEY) };
    const { assert!(<Labels as DcpsType>::HAS_KEY) };
    assert_eq!(
        <Labels as DcpsType>::EXTENSIBILITY,
        zerodds_dcps::Extensibility::Mutable
    );
    assert_eq!(<Duration as DcpsType>::TYPE_NAME, "util::Duration");
    assert_eq!(
        Duration::idl().expect("the IDL"),
        "module util { @final @nested struct Duration { unsigned long long secs; unsigned long nanos; }; };\n"
    );
    assert!(matches!(
        <Duration as DdsMember>::DESC,
        ValueDesc::Type { desc } if desc.name == "util::Duration"
    ));
}

/// The octets of the type it names in all four encodings, through
/// `zerodds_codec::encode` and through the `zerodds_dcps::DdsType`
/// methods, and the value read back from them.
#[test]
fn gh97_a_proxy_type_writes_and_reads_the_octets_of_the_type_it_names() {
    let (duration, duration_idl) = duration();
    assert_eq!(
        encoded(&duration, Encapsulation::Xcdr2Le),
        [3, 0, 0, 0, 0, 0, 0, 0, 0xf4, 0x01, 0, 0]
    );
    let (labels, labels_idl) = labels();
    let limits = [
        (Limit::Count(5), LimitIdl::Count(5)),
        (Limit::Bytes(1 << 40), LimitIdl::Bytes(1 << 40)),
    ];
    for encapsulation in Encapsulation::ALL {
        let bytes = encoded(&duration, encapsulation);
        assert_eq!(
            bytes,
            encoded(&duration_idl, encapsulation),
            "{encapsulation:?}"
        );
        let back: Duration = zerodds_codec::decode(&bytes, encapsulation).expect("read back");
        assert_eq!(back, duration, "{encapsulation:?}");

        let bytes = encoded(&labels, encapsulation);
        assert_eq!(
            bytes,
            encoded(&labels_idl, encapsulation),
            "{encapsulation:?}"
        );
        let back: Labels = zerodds_codec::decode(&bytes, encapsulation).expect("read back");
        assert_eq!(back, labels, "{encapsulation:?}");

        for (limit, limit_idl) in limits {
            let bytes = encoded(&limit, encapsulation);
            assert_eq!(
                bytes,
                encoded(&limit_idl, encapsulation),
                "{encapsulation:?}"
            );
            let back: Limit = zerodds_codec::decode(&bytes, encapsulation).expect("read back");
            assert_eq!(back, limit, "{encapsulation:?}");
        }
    }

    // The four encodings of `zerodds_dcps::DdsType`.
    type Encode<T> = fn(&T, &mut Vec<u8>) -> Result<(), zerodds_dcps::EncodeError>;
    type Decode<T> = fn(&[u8]) -> Result<T, zerodds_dcps::DecodeError>;
    fn dcps_round_trip<T, P>(value: &T, idl: &P)
    where
        T: DcpsType + PartialEq + core::fmt::Debug,
        P: DcpsType,
    {
        let ways: [(Encode<T>, Encode<P>, Decode<T>); 4] = [
            (T::encode, P::encode, T::decode),
            (T::encode_be, P::encode_be, T::decode_be),
            (T::encode_xcdr1, P::encode_xcdr1, T::decode_xcdr1),
            (T::encode_xcdr1_be, P::encode_xcdr1_be, T::decode_xcdr1_be),
        ];
        for (index, (encode, encode_idl, decode)) in ways.into_iter().enumerate() {
            let mut bytes = Vec::new();
            encode(value, &mut bytes).expect("encode");
            let mut idl_bytes = Vec::new();
            encode_idl(idl, &mut idl_bytes).expect("encode");
            assert_eq!(bytes, idl_bytes, "way {index}");
            assert_eq!(&decode(&bytes).expect("decode"), value, "way {index}");
        }
    }
    dcps_round_trip(&duration, &duration_idl);
    dcps_round_trip(&labels, &labels_idl);
    for (limit, limit_idl) in limits {
        dcps_round_trip(&limit, &limit_idl);
    }
}

/// As a member of another struct the proxy type is the type it names:
/// the IDL, the identity and the octets of the struct over that type, in
/// all four encodings, and the value read back.
#[test]
fn gh97_a_proxy_type_as_a_member_of_another_struct() {
    let (start, start_idl) = duration();
    let span = Span {
        start,
        length: Duration(std::time::Duration::new(u64::MAX, 999_999_999)),
        limit: Limit::Bytes(4096),
        label: "lap".into(),
    };
    let span_idl = SpanIdl {
        start: start_idl,
        length: DurationIdl {
            secs: u64::MAX,
            nanos: 999_999_999,
        },
        limit: LimitIdl::Bytes(4096),
        label: "lap".into(),
    };
    same_identity::<Span, SpanIdl>();
    for encapsulation in Encapsulation::ALL {
        let bytes = encoded(&span, encapsulation);
        assert_eq!(
            bytes,
            encoded(&span_idl, encapsulation),
            "{encapsulation:?}"
        );
        let back: Span = zerodds_codec::decode(&bytes, encapsulation).expect("read back");
        assert_eq!(back, span, "{encapsulation:?}");
    }
}

/// The key of a keyed type it names, and the proxy type as a key member
/// (XTypes 1.3 §7.6.8): the key holder, the KeyHash, the key material
/// read from the body in all four encodings, and the value read back from
/// the holder. The read from the body takes the XCDR2 bodies of the
/// `@mutable` type; for its XCDR1 (PL_CDR1) bodies it gives `None`, as
/// for the type it names, and a reader reads the whole sample.
#[test]
fn gh97_a_proxy_type_keeps_the_key_of_the_type_it_names() {
    let (labels, labels_idl) = labels();
    let holder = zerodds_codec::key_holder(&labels).expect("holder");
    assert!(!holder.is_empty());
    assert_eq!(
        holder,
        zerodds_codec::key_holder(&labels_idl).expect("holder")
    );
    assert_eq!(
        zerodds_codec::key_hash(&labels).expect("key hash"),
        zerodds_codec::key_hash(&labels_idl).expect("key hash")
    );
    assert!(DcpsType::key_hash(&labels).is_some());
    assert_eq!(DcpsType::key_hash(&labels), DcpsType::key_hash(&labels_idl));
    let back = <Labels as DcpsType>::decode_key_holder_be(&holder).expect("from the holder");
    assert_eq!(back.owner, 17);
    assert!(
        back.names.is_empty(),
        "a member outside the key at its default"
    );
    for encapsulation in Encapsulation::ALL {
        let bytes = encoded(&labels, encapsulation);
        let xcdr1 = encapsulation.is_xcdr1();
        let big_endian = encapsulation.endianness() == zerodds_wire::Endianness::Big;
        let material = <Labels as DcpsType>::key_material_from_body(&bytes, xcdr1, big_endian);
        if xcdr1 {
            assert!(material.is_none(), "{encapsulation:?}: {material:?}");
        } else {
            assert!(
                matches!(&material, Some(Ok((_, read))) if *read == holder),
                "{encapsulation:?}: {material:?}"
            );
        }
        assert_eq!(
            material,
            <LabelsIdl as DcpsType>::key_material_from_body(&bytes, xcdr1, big_endian),
            "{encapsulation:?}"
        );
    }

    let (at, at_idl) = duration();
    let timed = Timed { at, value: 9 };
    let timed_idl = TimedIdl {
        at: at_idl,
        value: 9,
    };
    let holder = zerodds_codec::key_holder(&timed).expect("holder");
    assert_eq!(
        holder,
        zerodds_codec::key_holder(&timed_idl).expect("holder")
    );
    assert_eq!(DcpsType::key_hash(&timed), DcpsType::key_hash(&timed_idl));
    let back: Timed = zerodds_codec::from_key_holder(&holder).expect("from the holder");
    assert_eq!(back.at, at);
    assert_eq!(back.value, 0, "a member outside the key at its default");
}

/// A content filter reaches the members of the type it names (DDS 1.4
/// Annex B), on the proxy type and through it as a member; the default
/// (XTypes 1.3 Table 9) is the one the type it names converts to.
#[test]
fn gh97_a_filter_and_the_default_reach_the_members_of_the_type_it_names() {
    let (labels, labels_idl) = labels();
    assert_eq!(
        DcpsType::field_value(&labels, "owner"),
        Some(FilterValue::Int(17))
    );
    assert_eq!(
        DcpsType::field_value(&labels, "owner"),
        DcpsType::field_value(&labels_idl, "owner")
    );
    assert_eq!(
        DcpsType::field_value(&labels, "note"),
        DcpsType::field_value(&labels_idl, "note")
    );
    let (start, start_idl) = duration();
    let span = Span {
        start,
        length: start,
        limit: Limit::Count(2),
        label: "x".into(),
    };
    let span_idl = SpanIdl {
        start: start_idl,
        length: start_idl,
        limit: LimitIdl::Count(2),
        label: "x".into(),
    };
    assert_eq!(
        DcpsType::field_value(&span, "start.nanos"),
        Some(FilterValue::Int(500))
    );
    for path in [
        "start.nanos",
        "start.secs",
        "limit.count",
        "limit.bytes",
        "label",
    ] {
        assert_eq!(
            DcpsType::field_value(&span, path),
            DcpsType::field_value(&span_idl, path),
            "{path}"
        );
        assert_eq!(
            DcpsType::field_unselected(&span, path),
            DcpsType::field_unselected(&span_idl, path),
            "{path}"
        );
    }
    assert_eq!(
        <Duration as DdsMember>::default_member().expect("a default"),
        Duration(std::time::Duration::ZERO)
    );
    assert_eq!(
        zerodds_codec::codec::default_struct::<Span>().expect("a default"),
        Span {
            start: Duration(std::time::Duration::ZERO),
            length: Duration(std::time::Duration::ZERO),
            limit: Limit::Count(0),
            label: String::new(),
        }
    );
}

/// `try_from`: a value the type holds reads back; one its `TryFrom`
/// refuses refuses the sample with the error's text, as a topic type, as
/// a member (at the offset the member began at) and through
/// `zerodds_dcps::DdsType::decode`.
#[test]
fn gh97_try_from_refuses_a_value_the_type_does_not_hold() {
    let checked = Checked(std::time::Duration::new(1, 2));
    let bad = DurationIdl {
        secs: 1,
        nanos: 1_000_000_000,
    };
    for encapsulation in Encapsulation::ALL {
        let bytes = encoded(&checked, encapsulation);
        let back: Checked = zerodds_codec::decode(&bytes, encapsulation).expect("read back");
        assert_eq!(back, checked, "{encapsulation:?}");

        let bytes = encoded(&bad, encapsulation);
        match zerodds_codec::decode::<Checked>(&bytes, encapsulation) {
            Err(CodecError::Wire(WireError::OutOfRange { expected, .. })) => assert!(
                expected.contains("fewer than 10^9 nanoseconds past the second"),
                "{encapsulation:?}: {expected}"
            ),
            other => panic!("{encapsulation:?}: a refusal, got {other:?}"),
        }

        let bytes = encoded(&WindowIdl { start: bad }, encapsulation);
        match zerodds_codec::decode::<Window>(&bytes, encapsulation) {
            Err(CodecError::Wire(WireError::OutOfRange { at, expected })) => {
                assert!(
                    expected.contains("fewer than 10^9 nanoseconds past the second"),
                    "{encapsulation:?}: {expected}"
                );
                // XCDR2: the member begins behind the DHEADER of the
                // `@appendable` struct; XCDR1 has none.
                let begins = if encapsulation.is_xcdr1() { 0 } else { 4 };
                assert_eq!(at, begins, "{encapsulation:?}");
            }
            other => panic!("{encapsulation:?}: a refusal, got {other:?}"),
        }
    }
    let mut bytes = Vec::new();
    bad.encode(&mut bytes).expect("encode");
    let error = <Checked as DcpsType>::decode(&bytes).expect_err("nanos of 10^9");
    assert!(
        error
            .to_string()
            .contains("fewer than 10^9 nanoseconds past the second"),
        "{error}"
    );
}
