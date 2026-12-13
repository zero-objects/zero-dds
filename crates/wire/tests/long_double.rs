// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! FLOAT128 in its two wire forms, with the form given to each writer and
//! reader. DDS-XTypes 1.3 §7.4.1.1.1 Table 31 makes it binary128, sixteen
//! octets aligned to eight (four under XCDR2, §7.4.2); OpenDDS up to 3.34
//! and Fast CDR on x86-64 put the x87 80-bit extended value in octets 0 to
//! 9 and six filler octets in the same place.
//!
//! No test here changes the process's form
//! (`zerodds_wire::set_long_double_format`); `long_double_process.rs` does,
//! in a binary of its own.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use zerodds_float128::Float128;
use zerodds_float128::x87::Extended80;
use zerodds_wire::{Endianness, LongDoubleFormat, Reader, Writer};

/// The smallest x87 subnormal, `2^-16445`: a binary128 subnormal as well,
/// and one x87 holds exactly.
fn x87_smallest_subnormal() -> Float128 {
    Float128::from_x87_extended(Extended80 {
        sign_exponent: 0,
        significand: 1,
    })
}

/// The largest finite x87 value, `(2 - 2^-63) * 2^16383`.
fn x87_max() -> Float128 {
    Float128::from_x87_extended(Extended80 {
        sign_exponent: 0x7ffe,
        significand: u64::MAX,
    })
}

/// The values the round trip covers, each one x87 holds exactly.
fn representative() -> Vec<(&'static str, Float128)> {
    vec![
        ("1.5", Float128::from_f64(1.5)),
        ("-2.75", Float128::from_f64(-2.75)),
        ("0.0", Float128::ZERO),
        ("-0.0", Float128::NEG_ZERO),
        ("subnormal", x87_smallest_subnormal()),
        (
            "subnormal 2^-16400",
            Float128::from_x87_extended(Extended80 {
                sign_exponent: 0,
                significand: 1 << 45,
            }),
        ),
        ("inf", Float128::INFINITY),
        ("-inf", Float128::NEG_INFINITY),
        ("nan", Float128::NAN),
        ("max", x87_max()),
        ("-max", x87_max().neg()),
    ]
}

/// One octet, then the value: the value's offset is the alignment.
fn written(
    value: Float128,
    format: LongDoubleFormat,
    endianness: Endianness,
    max_align: usize,
) -> Vec<u8> {
    let mut w = Writer::with_max_align(endianness, max_align).with_long_double_format(format);
    w.write_u8(0xab);
    w.write_f128(value);
    assert_eq!(
        w.long_double_inexact(),
        0,
        "every representative value is exact"
    );
    w.finish()
}

fn read_back(
    bytes: &[u8],
    format: LongDoubleFormat,
    endianness: Endianness,
    max_align: usize,
) -> Float128 {
    let mut r =
        Reader::with_max_align(bytes, endianness, max_align).with_long_double_format(format);
    assert_eq!(r.read_u8().expect("the octet"), 0xab);
    let value = r.read_f128().expect("sixteen octets");
    assert_eq!(r.remaining(), 0, "nothing after the value");
    value
}

#[test]
fn x87_round_trips_the_representative_values_in_both_orders_and_both_encodings() {
    for (name, value) in representative() {
        for endianness in Endianness::ALL {
            for max_align in [8, 4] {
                let bytes = written(value, LongDoubleFormat::X87, endianness, max_align);
                assert_eq!(
                    bytes.len(),
                    max_align + 16,
                    "{name}: size and alignment as binary128"
                );
                let back = read_back(&bytes, LongDoubleFormat::X87, endianness, max_align);
                assert_eq!(
                    back.to_bits(),
                    value.to_bits(),
                    "{name} {endianness:?} max_align {max_align}"
                );
            }
        }
    }
}

#[test]
fn x87_puts_the_extended_value_in_octets_0_to_9_and_zeros_behind_it() {
    // `1.5L` from gcc 14.2 on x86-64 (`zerodds_float128::x87`).
    let ten = [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xc0, 0xff, 0x3f];
    let bytes = written(
        Float128::from_f64(1.5),
        LongDoubleFormat::X87,
        Endianness::Little,
        8,
    );
    assert_eq!(&bytes[8..18], &ten);
    assert_eq!(&bytes[18..], &[0; 6], "the filler is zero");

    // A big-endian stream reverses the sixteen octets as a whole.
    let bytes = written(
        Float128::from_f64(1.5),
        LongDoubleFormat::X87,
        Endianness::Big,
        8,
    );
    let mut little = [0u8; 16];
    little[..10].copy_from_slice(&ten);
    let mut big = little;
    big.reverse();
    assert_eq!(&bytes[8..], &big);

    // -0.0 is the sign bit alone, at octet 9.
    let bytes = written(
        Float128::NEG_ZERO,
        LongDoubleFormat::X87,
        Endianness::Little,
        8,
    );
    assert_eq!(
        &bytes[8..],
        &[0, 0, 0, 0, 0, 0, 0, 0, 0x00, 0x80, 0, 0, 0, 0, 0, 0]
    );

    // Infinity: exponent all ones and the explicit integer bit.
    let bytes = written(
        Float128::INFINITY,
        LongDoubleFormat::X87,
        Endianness::Little,
        8,
    );
    assert_eq!(
        &bytes[8..],
        &[0, 0, 0, 0, 0, 0, 0, 0x80, 0xff, 0x7f, 0, 0, 0, 0, 0, 0]
    );
}

#[test]
fn the_filler_a_writer_left_is_not_part_of_the_value() {
    let mut bytes = written(
        Float128::from_f64(-2.75),
        LongDoubleFormat::X87,
        Endianness::Little,
        8,
    );
    for octet in &mut bytes[18..] {
        *octet = 0x5a;
    }
    assert_eq!(
        read_back(&bytes, LongDoubleFormat::X87, Endianness::Little, 8).to_bits(),
        Float128::from_f64(-2.75).to_bits()
    );
}

#[test]
fn a_value_x87_cannot_hold_is_rounded_and_counted() {
    for (name, value, rounded) in [
        // 1 + 2^-70: 71 significand bits, x87 keeps 64.
        (
            "1 + 2^-70",
            Float128::from_bits(Float128::ONE.to_bits() | (1u128 << (112 - 70))),
            Float128::ONE,
        ),
        // The largest binary128 rounds past x87's largest.
        ("binary128 max", Float128::MAX, Float128::INFINITY),
        // Below x87's smallest subnormal.
        (
            "binary128 smallest subnormal",
            Float128::MIN_SUBNORMAL,
            Float128::ZERO,
        ),
    ] {
        let mut w = Writer::with_max_align(Endianness::Little, 8)
            .with_long_double_format(LongDoubleFormat::X87);
        w.write_f128(value);
        w.write_f128(Float128::from_f64(1.5));
        assert_eq!(
            w.long_double_inexact(),
            1,
            "{name}: one rounding, one exact value"
        );
        let bytes = w.finish();
        let mut r = Reader::with_max_align(&bytes, Endianness::Little, 8)
            .with_long_double_format(LongDoubleFormat::X87);
        assert_eq!(
            r.read_f128().unwrap().to_bits(),
            rounded.to_bits(),
            "{name}"
        );
        assert_eq!(
            r.read_f128().unwrap().to_bits(),
            Float128::from_f64(1.5).to_bits()
        );
    }
}

#[test]
fn binary128_is_unchanged_by_default() {
    // Nothing in this binary sets the process's form, so a writer and a
    // reader without one of their own are binary128.
    let value = Float128::from_f64(12.3);
    for endianness in Endianness::ALL {
        let mut w = Writer::with_max_align(endianness, 8);
        assert_eq!(w.long_double_format(), LongDoubleFormat::Binary128);
        w.write_f128(value);
        let bytes = w.finish();
        let expected = if endianness.is_little() {
            value.to_le_bytes()
        } else {
            value.to_be_bytes()
        };
        assert_eq!(bytes, expected, "{endianness:?}");
        let mut r = Reader::with_max_align(&bytes, endianness, 8);
        assert_eq!(r.long_double_format(), LongDoubleFormat::Binary128);
        assert_eq!(r.read_f128().unwrap().to_bits(), value.to_bits());
        assert!(!r.long_double_x87_suspected());
    }
}

#[test]
fn a_pinned_form_is_used_whatever_the_writer_s_form_is() {
    let value = Float128::from_f64(1.5);
    let mut w = Writer::with_max_align(Endianness::Little, 8)
        .with_long_double_format(LongDoubleFormat::X87);
    w.write_f128_as(value, LongDoubleFormat::Binary128);
    let bytes = w.finish();
    assert_eq!(bytes, value.to_le_bytes());
    let mut r = Reader::with_max_align(&bytes, Endianness::Little, 8)
        .with_long_double_format(LongDoubleFormat::X87);
    assert_eq!(
        r.read_f128_as(LongDoubleFormat::Binary128)
            .unwrap()
            .to_bits(),
        value.to_bits()
    );
}

#[test]
fn x87_octets_read_as_binary128_are_suspected_and_binary128_octets_are_not() {
    for endianness in Endianness::ALL {
        let x87 = written(
            Float128::from_f64(1.5),
            LongDoubleFormat::X87,
            endianness,
            8,
        );
        let mut r = Reader::with_max_align(&x87, endianness, 8)
            .with_long_double_format(LongDoubleFormat::Binary128);
        r.read_u8().unwrap();
        let misread = r.read_f128().unwrap();
        assert_ne!(misread.to_bits(), Float128::from_f64(1.5).to_bits());
        assert!(r.long_double_x87_suspected(), "{endianness:?}");

        for (name, value) in representative() {
            let bytes = written(value, LongDoubleFormat::Binary128, endianness, 8);
            let mut r = Reader::with_max_align(&bytes, endianness, 8)
                .with_long_double_format(LongDoubleFormat::Binary128);
            r.read_u8().unwrap();
            r.read_f128().unwrap();
            // The x87 subnormals are tiny binary128 subnormals with zero
            // high octets, which the heuristic cannot tell apart.
            if !name.starts_with("subnormal") {
                assert!(!r.long_double_x87_suspected(), "{name} {endianness:?}");
            }
        }
    }
}

#[test]
fn a_reader_in_x87_does_not_suspect_anything() {
    let bytes = written(
        Float128::from_f64(1.5),
        LongDoubleFormat::X87,
        Endianness::Little,
        8,
    );
    let mut r = Reader::with_max_align(&bytes, Endianness::Little, 8)
        .with_long_double_format(LongDoubleFormat::X87);
    r.read_u8().unwrap();
    r.read_f128().unwrap();
    assert!(!r.long_double_x87_suspected());
}
