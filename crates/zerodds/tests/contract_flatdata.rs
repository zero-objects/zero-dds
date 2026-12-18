// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! Contract of `zerodds` with `zerodds-flatdata`
//! (projector #5601, "Crate tier").
//!
//! What this crate uses of `zerodds-flatdata` (`src/lib.rs`): the whole
//! crate, re-exported as `zerodds::flatdata` behind the feature `flatdata`,
//! without its default feature `posix-mmap`, and the trait `FlatStruct` at
//! the top level.
//!
//! What it relies on: the re-exported items are the `zerodds-flatdata`
//! items themselves.
//!
//! Oracles: the identity of the re-exported items (`TypeId`);
//! zerodds-flatdata-1.0: `FlatStruct::WIRE_SIZE` is the size of the
//! `repr(C)` type.

#![allow(missing_docs)]

use core::any::TypeId;

// The fields are read through `as_bytes` only.
#[allow(dead_code)]
#[derive(Clone, Copy)]
#[repr(C)]
struct Pose {
    x: f64,
    y: f64,
    z: f64,
}

// SAFETY: `Pose` is `repr(C)`, `Copy`, and has no padding: three `f64`.
unsafe impl zerodds::FlatStruct for Pose {
    const TYPE_HASH: [u8; 16] = [7; 16];
}

#[test]
fn the_flatdata_module_is_zerodds_flatdata_itself() {
    assert_eq!(
        TypeId::of::<zerodds::flatdata::InMemorySlotAllocator>(),
        TypeId::of::<zerodds_flatdata::InMemorySlotAllocator>()
    );
    assert_eq!(
        TypeId::of::<zerodds::flatdata::SlotHeader>(),
        TypeId::of::<zerodds_flatdata::SlotHeader>()
    );
}

#[test]
fn flatdata_1_0_the_wire_size_is_the_size_of_the_type() {
    assert_eq!(<Pose as zerodds::flatdata::FlatStruct>::WIRE_SIZE, 24);
    let pose = Pose {
        x: 1.0,
        y: 2.0,
        z: 3.0,
    };
    assert_eq!(zerodds::FlatStruct::as_bytes(&pose).len(), 24);
}
