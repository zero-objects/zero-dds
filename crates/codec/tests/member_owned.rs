// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! GitHub #97, part (a): `StructSerializer::member_owned` and
//! `StructSerializer::member_with_owned` take a member's value by value.
//!
//! `member` lends its value for as long as the serializer lives, because
//! a key holder holds its members until `end` (XTypes 1.3 §7.6.8). A
//! hand-written `DdsBase::serialize_base` hands the serializer back to the
//! derived struct, so a value it computes (`self.0.as_secs()` of a newtype
//! over `std::time::Duration`) does not live long enough for `member`; the
//! issue's impl did not compile ("cannot return value referencing
//! temporary value"). With `member_owned` it compiles, and it writes in
//! all four encodings the octets of the struct `derive(DdsType)` derives
//! for the same IDL: alone, as a member of another struct, as the base of
//! a derived struct, and inside a key holder, where the serializer holds
//! the value until `end`.
//!
//! The issue's IDL:
//!
//! ```idl
//! module util { @nested @final struct Duration { uint64 secs; uint32 nanos; }; };
//! ```

#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic, missing_docs)]

use std::net::Ipv4Addr;

use zerodds_codec::codec::{
    Appendable, DdsBase, DdsBaseRead, DdsDeserialize, DdsDeserializer, DdsMember, DdsMemberRead,
    DdsSerialize, DdsSerializer, DdsTypeInfo, Decoded, Final, MemberDesc, MemberList, Serialized,
    StructDeserializer, StructSerializer, TypeDesc, ValueDesc, ValueDeserializer, ValueSerializer,
    With,
};
use zerodds_codec::{DdsType, DisplayFromStr, Encapsulation, WireError};

/// `DdsSerialize`, `DdsDeserialize`, `DdsMember` and `DdsMemberRead` of a
/// hand-written struct through its `DdsBase` and `DdsBaseRead`, which
/// write and read its members; `$default` is its value with every member
/// at its default.
macro_rules! codec_through_base {
    ($ty:ty, $default:expr) => {
        impl DdsSerialize for $ty {
            fn serialize(&self, out: DdsSerializer<'_>) -> Result<Serialized, WireError> {
                let out = out.serialize_struct::<Self>()?;
                self.serialize_base::<()>(out)?.end()
            }
        }

        impl<'de> DdsDeserialize<'de> for $ty {
            fn deserialize(input: DdsDeserializer<'_, 'de>) -> Result<Decoded<Self>, WireError> {
                let input = input.deserialize_struct::<Self>()?;
                let (value, input) = <Self as DdsBaseRead<'de>>::deserialize_base::<()>(input)?;
                Ok(input.end()?.with(value))
            }
        }

        impl DdsMember for $ty {
            const DESC: ValueDesc = ValueDesc::Type {
                desc: <Self as DdsTypeInfo>::LAYOUT_REF,
            };

            fn serialize_member(&self, out: ValueSerializer<'_>) -> Result<(), WireError> {
                out.nested(self)
            }

            fn default_member() -> Result<Self, WireError> {
                Ok($default)
            }
        }

        impl<'de> DdsMemberRead<'de> for $ty {
            fn deserialize_member(input: ValueDeserializer<'_, 'de>) -> Result<Self, WireError> {
                input.nested()
            }
        }
    };
}

/// The issue's types, written by hand.
mod hand {
    use super::*;

    const NANOS_PER_SECOND: u32 = 1_000_000_000;

    /// `util::Duration { uint64 secs; uint32 nanos; }`, `@nested @final`.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Duration(pub std::time::Duration);

    impl Duration {
        fn from_parts(secs: u64, nanos: u32) -> Result<Self, WireError> {
            if nanos >= NANOS_PER_SECOND {
                return Err(WireError::invalid_value(
                    "fewer than 10^9 nanoseconds past the second",
                ));
            }
            Ok(Self(std::time::Duration::new(secs, nanos)))
        }
    }

    impl DdsTypeInfo for Duration {
        type Members = (u64, (u32, ()));
        type Extensibility = Final;
        const LAYOUT: TypeDesc = TypeDesc::structure::<Self::Members, Final>(
            "util::Duration",
            &[MemberDesc::new("secs"), MemberDesc::new("nanos")],
        )
        .nested();
    }

    /// The issue's `serialize_base`, with `member_owned` in place of
    /// `member`.
    impl DdsBase for Duration {
        fn serialize_base<'a, 'v, N: MemberList>(
            &'v self,
            serializer: StructSerializer<'a, 'v, <Self::Members as MemberList>::Append<N>>,
        ) -> Result<StructSerializer<'a, 'v, N>, WireError> {
            let secs = self.0.as_secs();
            let nanos = self.0.subsec_nanos();
            serializer.member_owned(secs)?.member_owned(nanos)
        }

        fn from_values<N: MemberList>(
            values: <<Self::Members as MemberList>::Append<N> as MemberList>::Values,
        ) -> Result<(Self, N::Values), WireError> {
            let (secs, (nanos, rest)) = values;
            Ok((Self::from_parts(secs, nanos)?, rest))
        }
    }

    impl<'de> DdsBaseRead<'de> for Duration {
        fn deserialize_base<'r, N: MemberList>(
            input: StructDeserializer<'r, 'de, <Self::Members as MemberList>::Append<N>>,
        ) -> Result<(Self, StructDeserializer<'r, 'de, N>), WireError> {
            let (secs, input) = input.member()?;
            let (nanos, input) = input.member()?;
            Ok((Self::from_parts(secs, nanos)?, input))
        }
    }

    codec_through_base!(Duration, Duration(std::time::Duration::ZERO));

    /// `util::Peer { string address; unsigned short port; }`, `@appendable`:
    /// the address is held as a `u32` and goes out as the text of the
    /// `Ipv4Addr` it stands for, through the adapter `DisplayFromStr`.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Peer {
        pub raw: u32,
        pub port: u16,
    }

    impl DdsTypeInfo for Peer {
        type Members = (With<DisplayFromStr, Ipv4Addr>, (u16, ()));
        type Extensibility = Appendable;
        const LAYOUT: TypeDesc = TypeDesc::structure::<Self::Members, Appendable>(
            "util::Peer",
            &[MemberDesc::new("address"), MemberDesc::new("port")],
        );
    }

    /// The address is computed here: `member_with_owned`.
    impl DdsBase for Peer {
        fn serialize_base<'a, 'v, N: MemberList>(
            &'v self,
            serializer: StructSerializer<'a, 'v, <Self::Members as MemberList>::Append<N>>,
        ) -> Result<StructSerializer<'a, 'v, N>, WireError> {
            serializer
                .member_with_owned(Ipv4Addr::from(self.raw))?
                .member(&self.port)
        }

        fn from_values<N: MemberList>(
            values: <<Self::Members as MemberList>::Append<N> as MemberList>::Values,
        ) -> Result<(Self, N::Values), WireError> {
            let (address, (port, rest)) = values;
            Ok((
                Self {
                    raw: u32::from(address.into_inner()),
                    port,
                },
                rest,
            ))
        }
    }

    impl<'de> DdsBaseRead<'de> for Peer {
        fn deserialize_base<'r, N: MemberList>(
            input: StructDeserializer<'r, 'de, <Self::Members as MemberList>::Append<N>>,
        ) -> Result<(Self, StructDeserializer<'r, 'de, N>), WireError> {
            let (address, input) = input.member_with()?;
            let (port, input) = input.member()?;
            Ok((
                Self {
                    raw: u32::from(address),
                    port,
                },
                input,
            ))
        }
    }

    codec_through_base!(
        Peer,
        Peer {
            raw: u32::from(Ipv4Addr::UNSPECIFIED),
            port: 0
        }
    );
}

/// The same IDL, derived.
#[derive(DdsType, Debug, Clone, Copy, PartialEq)]
#[dds(name = "util::Duration", extensibility = "final", nested)]
struct DurationIdl {
    secs: u64,
    nanos: u32,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "util::Peer")]
struct PeerIdl {
    #[dds(with = "zerodds_codec::DisplayFromStr")]
    address: Ipv4Addr,
    port: u16,
}

/// Members of another struct, the hand-written types and the derived
/// ones, under one IDL name each.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "util::Span")]
struct Span {
    start: hand::Duration,
    length: hand::Duration,
    peer: hand::Peer,
    label: String,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "util::Span")]
struct SpanIdl {
    start: DurationIdl,
    length: DurationIdl,
    peer: PeerIdl,
    label: String,
}

/// Derived structs whose base is a hand-written type (`serialize_base`
/// with `member_owned` and `member_with_owned`), and the same over the
/// derived bases.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "util::Stamp", extensibility = "final")]
struct Stamp {
    #[dds(parent)]
    at: hand::Duration,
    label: String,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "util::Stamp", extensibility = "final")]
struct StampIdl {
    #[dds(parent)]
    at: DurationIdl,
    label: String,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "util::Session")]
struct Session {
    #[dds(parent)]
    peer: hand::Peer,
    count: u32,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "util::Session")]
struct SessionIdl {
    #[dds(parent)]
    peer: PeerIdl,
    count: u32,
}

/// Keyed by structs without key members of their own, so each is its
/// own key holder with all its members in it (XTypes 1.3 §7.6.8 step 3):
/// the hand-written ones, and the derived ones whose base is one.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "util::Timed")]
struct Timed {
    #[dds(key)]
    at: hand::Duration,
    #[dds(key)]
    stamp: Stamp,
    #[dds(key)]
    peer: hand::Peer,
    #[dds(key)]
    session: Session,
    value: u8,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "util::Timed")]
struct TimedIdl {
    #[dds(key)]
    at: DurationIdl,
    #[dds(key)]
    stamp: StampIdl,
    #[dds(key)]
    peer: PeerIdl,
    #[dds(key)]
    session: SessionIdl,
    value: u8,
}

fn encoded<T: DdsSerialize>(value: &T, encapsulation: Encapsulation) -> Vec<u8> {
    let mut out = Vec::new();
    zerodds_codec::encode(value, encapsulation, &mut out).expect("encode");
    out
}

fn duration() -> (hand::Duration, DurationIdl) {
    (
        hand::Duration(std::time::Duration::new(3, 500)),
        DurationIdl {
            secs: 3,
            nanos: 500,
        },
    )
}

fn peer() -> (hand::Peer, PeerIdl) {
    let address = Ipv4Addr::new(192, 0, 2, 7);
    (
        hand::Peer {
            raw: u32::from(address),
            port: 7400,
        },
        PeerIdl {
            address,
            port: 7400,
        },
    )
}

/// The issue's `Duration` writes the derived struct's octets in all four
/// encodings and reads back from them; `secs` and `nanos` as a `@final`
/// struct carries them (XCDR2: no DHEADER, the `uint64` aligned to 4).
/// `Peer`'s address goes out through `member_with_owned`.
#[test]
fn gh97_member_owned_writes_a_value_computed_in_serialize_base() {
    let (hand, idl) = duration();
    assert_eq!(
        zerodds_codec::idl::<hand::Duration>().expect("the IDL"),
        DurationIdl::idl().expect("the IDL")
    );
    assert_eq!(
        encoded(&hand, Encapsulation::Xcdr2Le),
        [3, 0, 0, 0, 0, 0, 0, 0, 0xf4, 0x01, 0, 0]
    );
    let (hand_peer, idl_peer) = peer();
    for encapsulation in Encapsulation::ALL {
        let bytes = encoded(&hand, encapsulation);
        assert_eq!(bytes, encoded(&idl, encapsulation), "{encapsulation:?}");
        let back: hand::Duration = zerodds_codec::decode(&bytes, encapsulation).expect("read");
        assert_eq!(back, hand, "{encapsulation:?}");

        let bytes = encoded(&hand_peer, encapsulation);
        assert_eq!(
            bytes,
            encoded(&idl_peer, encapsulation),
            "{encapsulation:?}"
        );
        let back: hand::Peer = zerodds_codec::decode(&bytes, encapsulation).expect("read");
        assert_eq!(back, hand_peer, "{encapsulation:?}");
    }
}

/// As members of a derived struct: the octets of the struct over the
/// derived members, in all four encodings, and read back.
#[test]
fn gh97_member_owned_as_a_member_of_another_struct() {
    let (start, start_idl) = duration();
    let length = hand::Duration(std::time::Duration::new(u64::MAX, 999_999_999));
    let length_idl = DurationIdl {
        secs: u64::MAX,
        nanos: 999_999_999,
    };
    let (peer, peer_idl) = peer();
    let span = Span {
        start,
        length,
        peer,
        label: "lap".into(),
    };
    let span_idl = SpanIdl {
        start: start_idl,
        length: length_idl,
        peer: peer_idl,
        label: "lap".into(),
    };
    assert_eq!(
        Span::idl().expect("the IDL"),
        SpanIdl::idl().expect("the IDL")
    );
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

/// As the base of a derived struct (`#[dds(parent)]`), where
/// `serialize_base` hands the serializer back to the derived struct's own
/// members: the octets of the struct over the derived base, in all four
/// encodings, and read back.
#[test]
fn gh97_member_owned_in_the_base_of_a_derived_struct() {
    let (at, at_idl) = duration();
    let stamp = Stamp {
        at,
        label: "t0".into(),
    };
    let stamp_idl = StampIdl {
        at: at_idl,
        label: "t0".into(),
    };
    let (peer, peer_idl) = peer();
    let session = Session { peer, count: 12 };
    let session_idl = SessionIdl {
        peer: peer_idl,
        count: 12,
    };
    assert_eq!(
        Stamp::idl().expect("the IDL"),
        StampIdl::idl().expect("the IDL")
    );
    for encapsulation in Encapsulation::ALL {
        let bytes = encoded(&stamp, encapsulation);
        assert_eq!(
            bytes,
            encoded(&stamp_idl, encapsulation),
            "{encapsulation:?}"
        );
        let back: Stamp = zerodds_codec::decode(&bytes, encapsulation).expect("read back");
        assert_eq!(back, stamp, "{encapsulation:?}");

        let bytes = encoded(&session, encapsulation);
        assert_eq!(
            bytes,
            encoded(&session_idl, encapsulation),
            "{encapsulation:?}"
        );
        let back: Session = zerodds_codec::decode(&bytes, encapsulation).expect("read back");
        assert_eq!(back, session, "{encapsulation:?}");
    }
}

/// Inside a key holder the serializer holds the values handed over until
/// `end` (XTypes 1.3 §7.6.8): the holder, the KeyHash and the struct read
/// back from the holder are those of the derived types; the sample's
/// octets too, in all four encodings.
#[test]
fn gh97_member_owned_inside_a_key_holder() {
    let (at, at_idl) = duration();
    let (peer, peer_idl) = peer();
    let timed = Timed {
        at,
        stamp: Stamp {
            at: hand::Duration(std::time::Duration::new(9, 1)),
            label: "s".into(),
        },
        peer,
        session: Session { peer, count: 5 },
        value: 42,
    };
    let timed_idl = TimedIdl {
        at: at_idl,
        stamp: StampIdl {
            at: DurationIdl { secs: 9, nanos: 1 },
            label: "s".into(),
        },
        peer: peer_idl.clone(),
        session: SessionIdl {
            peer: peer_idl,
            count: 5,
        },
        value: 42,
    };
    const { assert!(<Timed as zerodds_dcps::DdsType>::HAS_KEY) };
    let holder = zerodds_codec::key_holder(&timed).expect("holder");
    assert!(!holder.is_empty());
    assert_eq!(
        holder,
        zerodds_codec::key_holder(&timed_idl).expect("holder")
    );
    assert_eq!(
        zerodds_codec::key_hash(&timed).expect("key hash"),
        zerodds_codec::key_hash(&timed_idl).expect("key hash")
    );
    assert_eq!(
        zerodds_dcps::DdsType::key_hash(&timed),
        zerodds_dcps::DdsType::key_hash(&timed_idl)
    );
    let back: Timed = zerodds_codec::from_key_holder(&holder).expect("from the holder");
    assert_eq!(back.at, timed.at);
    assert_eq!(back.stamp, timed.stamp);
    assert_eq!(back.peer, timed.peer);
    assert_eq!(back.session, timed.session);
    assert_eq!(back.value, 0, "a member outside the key at its default");
    for encapsulation in Encapsulation::ALL {
        let bytes = encoded(&timed, encapsulation);
        assert_eq!(
            bytes,
            encoded(&timed_idl, encapsulation),
            "{encapsulation:?}"
        );
        let back: Timed = zerodds_codec::decode(&bytes, encapsulation).expect("read back");
        assert_eq!(back, timed, "{encapsulation:?}");
    }
}
