// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! Contract of `zerodds` with `zerodds-codec`
//! (projector #5601, "Crate tier").
//!
//! What this crate uses of `zerodds-codec` (`src/lib.rs`): the whole crate,
//! re-exported as `zerodds::codec` behind the feature `derive`, and the
//! derive macros `DdsType` and `WireRepr` with the trait `WireRepr` at the
//! top level.
//!
//! What it relies on: the re-exported items are the `zerodds-codec` items
//! themselves; `derive(DdsType)`, named through the facade, writes the
//! impl of the trait the facade exports as `zerodds::DdsType`, and a
//! sample encoded through it decodes to the same value. The derive output
//! names `::zerodds_codec`, which this test crate has as a dependency of
//! the package under test.
//!
//! Oracles: the identity of the re-exported items (`TypeId`); the `name`
//! of `#[dds(..)]` is the topic type name (XTypes 1.3 §7.6.3); a value
//! round-trips through its codec.

#![allow(clippy::unwrap_used, missing_docs)]

use core::any::TypeId;

#[derive(Debug, PartialEq, zerodds::DdsType)]
#[dds(name = "facade::Point", extensibility = "final")]
struct Point {
    x: i32,
    y: i32,
}

#[test]
fn the_codec_module_is_zerodds_codec_itself() {
    assert_eq!(
        TypeId::of::<zerodds::codec::Model>(),
        TypeId::of::<zerodds_codec::Model>()
    );
    assert_eq!(
        TypeId::of::<zerodds::codec::DisplayFromStr>(),
        TypeId::of::<zerodds_codec::DisplayFromStr>()
    );
}

#[test]
fn xtypes_7_6_3_a_type_derived_through_the_facade_is_a_topic_type() {
    assert_eq!(<Point as zerodds::DdsType>::TYPE_NAME, "facade::Point");
    let point = Point { x: 3, y: -4 };
    let mut bytes = Vec::new();
    <Point as zerodds::DdsType>::encode(&point, &mut bytes).unwrap();
    assert_eq!(<Point as zerodds::DdsType>::decode(&bytes).unwrap(), point);
}
