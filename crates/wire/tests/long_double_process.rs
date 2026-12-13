// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! The process's FLOAT128 form (`zerodds_wire::set_long_double_format`),
//! which a typed encoder's writer and reader take because generated code
//! builds them with no form of their own.
//!
//! One test, in a binary of its own: the setting, the rounding counter and
//! the x87 suspicion are the process's, and tests in one binary run in
//! parallel.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use zerodds_float128::Float128;
use zerodds_wire::{
    Endianness, LongDoubleFormat, Reader, Writer, long_double_format, long_double_inexact_writes,
    long_double_x87_suspected, set_long_double_format,
};

#[test]
fn writers_and_readers_without_a_form_follow_the_process() {
    let value = Float128::from_f64(1.5);

    // Unset: binary128, and nothing suspected or rounded yet.
    assert_eq!(long_double_format(), LongDoubleFormat::Binary128);
    assert!(!long_double_x87_suspected());
    let mut w = Writer::with_max_align(Endianness::Little, 8);
    w.write_f128(value);
    let binary128 = w.finish();
    assert_eq!(binary128, value.to_le_bytes());
    let mut r = Reader::with_max_align(&binary128, Endianness::Little, 8);
    assert_eq!(r.read_f128().unwrap().to_bits(), value.to_bits());
    assert!(!long_double_x87_suspected(), "binary128 octets are not x87");

    // x87 for the process: a writer built afterwards, and one built before
    // that has written nothing yet, both write x87.
    let mut early = Writer::with_max_align(Endianness::Little, 8);
    set_long_double_format(LongDoubleFormat::X87);
    assert_eq!(long_double_format(), LongDoubleFormat::X87);
    early.write_f128(value);
    let x87 = early.finish();
    assert_eq!(
        x87,
        LongDoubleFormat::X87.encode(value, Endianness::Little).0
    );
    let mut late = Writer::with_max_align(Endianness::Little, 8);
    late.write_f128(value);
    assert_eq!(late.finish(), x87);
    let mut r = Reader::with_max_align(&x87, Endianness::Little, 8);
    assert_eq!(r.read_f128().unwrap().to_bits(), value.to_bits());
    assert!(
        !long_double_x87_suspected(),
        "a reader in x87 has nothing to suspect"
    );

    // A writer or reader with a form of its own keeps it.
    let mut pinned = Writer::with_max_align(Endianness::Little, 8)
        .with_long_double_format(LongDoubleFormat::Binary128);
    pinned.write_f128(value);
    assert_eq!(pinned.finish(), binary128);

    // Rounding is counted for the process as well.
    let before = long_double_inexact_writes();
    let mut w = Writer::with_max_align(Endianness::Little, 8);
    w.write_f128(Float128::MAX);
    assert_eq!(w.long_double_inexact(), 1);
    assert_eq!(long_double_inexact_writes(), before + 1);

    // Back to binary128: x87 octets now look like x87, and the process
    // says so.
    set_long_double_format(LongDoubleFormat::Binary128);
    let mut r = Reader::with_max_align(&x87, Endianness::Little, 8);
    let misread = r.read_f128().unwrap();
    assert_ne!(misread.to_bits(), value.to_bits());
    assert!(r.long_double_x87_suspected());
    assert!(long_double_x87_suspected());
}
