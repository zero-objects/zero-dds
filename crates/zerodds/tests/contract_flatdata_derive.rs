// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! Contract of `zerodds` with `zerodds-flatdata-derive`
//! (projector #5601, "Crate tier").
//!
//! What this crate uses of `zerodds-flatdata-derive` (`src/lib.rs`): the
//! derive macro `FlatStruct`, re-exported at the top level behind the
//! feature `flatdata`.
//!
//! What it relies on: `derive(zerodds::FlatStruct)` is the crate's derive:
//! it implements the trait the facade exports and writes the hash the
//! crate's own derive writes for the same declaration. The derive output
//! names `::zerodds_flatdata`, which this test crate has as a dependency of
//! the package under test.
//!
//! Oracles: zerodds-flatdata-1.0: `TYPE_HASH` is the first 16 octets of
//! the SHA-256 of `<TypeName>{<field>:<ty>,...}`, so two declarations with
//! one name and one layout have one hash, wherever they are declared;
//! `WIRE_SIZE` is the size of the `repr(C)` type.

#![allow(missing_docs)]

// The fields are never read: the test reads the derived constants.
#[allow(dead_code)]
#[derive(Clone, Copy, zerodds::FlatStruct)]
#[repr(C)]
struct Pose {
    x: f64,
    y: f64,
    z: f64,
}

mod direct {
    #[allow(dead_code)]
    #[derive(Clone, Copy, zerodds_flatdata_derive::FlatStruct)]
    #[repr(C)]
    pub(crate) struct Pose {
        x: f64,
        y: f64,
        z: f64,
    }
}

#[test]
fn flatdata_1_0_the_facade_derive_is_the_crate_s() {
    use zerodds::flatdata::FlatStruct;

    assert_eq!(
        <Pose as FlatStruct>::TYPE_HASH,
        <direct::Pose as FlatStruct>::TYPE_HASH
    );
    assert_ne!(<Pose as FlatStruct>::TYPE_HASH, [0; 16]);
    assert_eq!(<Pose as FlatStruct>::WIRE_SIZE, 24);
}
