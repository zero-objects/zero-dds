// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! Contract of `zerodds` with `zerodds-wire`
//! (projector #5601, "Crate tier").
//!
//! What this crate uses of `zerodds-wire` (`src/lib.rs`): the whole crate,
//! re-exported as `zerodds::wire` with every feature set, because the code
//! `zerodds-build` generates names it; `zerodds-wire/std` with the feature
//! `std`.
//!
//! What it relies on: the re-exported items are the `zerodds-wire` items
//! themselves, and a value written through them reads back.
//!
//! Oracles: the identity of the re-exported items (`TypeId`); XTypes 1.3
//! §7.4.1: a `uint32` after a `uint8` is aligned to four, little endian.

#![allow(clippy::unwrap_used, missing_docs)]

use core::any::TypeId;

use zerodds::wire::{Endianness, Reader, Writer};

#[test]
fn the_wire_module_is_zerodds_wire_itself() {
    assert_eq!(
        TypeId::of::<zerodds::wire::Writer>(),
        TypeId::of::<zerodds_wire::Writer>()
    );
    assert_eq!(
        TypeId::of::<zerodds::wire::WireError>(),
        TypeId::of::<zerodds_wire::WireError>()
    );
}

#[test]
fn xtypes_7_4_1_a_value_written_through_the_facade_reads_back() {
    let mut writer = Writer::with_max_align(Endianness::Little, 4);
    writer.write_u8(1);
    writer.write_u32(0x0403_0201);
    let bytes = writer.finish();
    assert_eq!(bytes, [1, 0, 0, 0, 1, 2, 3, 4]);
    let mut reader = Reader::with_max_align(&bytes, Endianness::Little, 4);
    assert_eq!(reader.read_u8().unwrap(), 1);
    assert_eq!(reader.read_u32().unwrap(), 0x0403_0201);
}
