// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! Which sixteen-octet form a FLOAT128 (`long double`) takes on the wire.
//!
//! DDS-XTypes 1.3 §7.4.1.1.1 Table 31 makes FLOAT128 IEEE 754 binary128,
//! sixteen octets, alignment eight; §7.4.2 caps the alignment at four
//! under XCDR2. OpenDDS master (#5311) and Cyclone DDS 11.1.0 write that.
//! OpenDDS up to 3.34 and Fast CDR on x86-64 copy the compiler's
//! `long double` instead: the x87 80-bit extended value in octets 0 to 9,
//! six filler octets after it, and the sixteen octets reversed as a whole
//! in a big-endian stream (`zerodds_float128::x87`). Size and alignment
//! are the same, so a reader that expects the other form reads every
//! value as a different number and reports nothing.
//!
//! The stream does not say which form a peer used. The form follows the
//! peer's CPU architecture, not its vendor or its encoding, so it is a
//! setting of its own ([`LongDoubleFormat`], `wire.long_double_format` of
//! the DCPS runtime) and not part of a codec dialect.
//!
//! The setting is the process's. A typed encoder builds its
//! [`crate::Writer`] inside generated code that has no parameter for it,
//! so [`crate::Writer::write_f128`] and [`crate::Reader::read_f128`] read
//! [`long_double_format`] unless the writer or reader was given a form of
//! its own ([`crate::Writer::with_long_double_format`],
//! [`crate::Reader::with_long_double_format`]).

use crate::Endianness;
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use zerodds_float128::Float128;

/// The form of a FLOAT128 on the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LongDoubleFormat {
    /// IEEE 754 binary128. DDS-XTypes 1.3 §7.4.1.1.1 Table 31 and
    /// CORBA 3.3 part 2 §9.3.1.3; the default.
    #[default]
    Binary128,
    /// x87 80-bit extended in octets 0 to 9 and six zero octets, the
    /// sixteen reversed as a whole in a big-endian stream. What OpenDDS up
    /// to 3.34 and Fast CDR write on x86-64.
    ///
    /// Writing in this form rounds a value whose significand needs more
    /// than 64 bits; the rounding is counted, not refused
    /// ([`crate::Writer::long_double_inexact`],
    /// [`long_double_inexact_writes`]).
    X87,
}

impl LongDoubleFormat {
    /// Both forms.
    pub const ALL: [Self; 2] = [Self::Binary128, Self::X87];

    /// Whether this is the default.
    #[must_use]
    pub const fn is_default(self) -> bool {
        matches!(self, Self::Binary128)
    }

    /// The name the configuration uses.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Binary128 => "binary128",
            Self::X87 => "x87",
        }
    }

    /// Parse a configuration value.
    ///
    /// An unknown value returns `None` rather than the default: a typo in
    /// this setting changes every FLOAT128 that is read or written.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|format| format.as_str() == value)
    }

    /// The sixteen octets of `value` in this form and in `endianness`, and
    /// whether they hold `value` exactly.
    ///
    /// Binary128 is always exact. x87 is exact when the significand fits
    /// 64 bits and the exponent fits x87's range; otherwise the value is
    /// rounded to nearest, ties to even
    /// ([`Float128::to_x87_extended`]), and `false` says so.
    #[must_use]
    pub fn encode(self, value: Float128, endianness: Endianness) -> ([u8; 16], bool) {
        match self {
            Self::Binary128 => (
                if endianness.is_little() {
                    value.to_le_bytes()
                } else {
                    value.to_be_bytes()
                },
                true,
            ),
            Self::X87 => {
                let (octets, exact) = value.to_x87_padded_bytes();
                (little_endian_order(octets, endianness), exact)
            }
        }
    }

    /// The value the sixteen octets hold in this form, read in
    /// `endianness`.
    ///
    /// x87 to binary128 is always exact. The six filler octets are not
    /// part of the value and are ignored
    /// ([`zerodds_float128::x87::Extended80::from_padded_le_bytes`]).
    #[must_use]
    pub fn decode(self, octets: [u8; 16], endianness: Endianness) -> Float128 {
        match self {
            Self::Binary128 => {
                if endianness.is_little() {
                    Float128::from_le_bytes(octets)
                } else {
                    Float128::from_be_bytes(octets)
                }
            }
            Self::X87 => Float128::from_x87_padded_bytes(little_endian_order(octets, endianness)),
        }
    }

    const fn to_byte(self) -> u8 {
        match self {
            Self::Binary128 => 0,
            Self::X87 => 1,
        }
    }

    const fn from_byte(byte: u8) -> Self {
        match byte {
            1 => Self::X87,
            _ => Self::Binary128,
        }
    }
}

/// The sixteen octets as a little-endian stream carries them.
fn little_endian_order(mut octets: [u8; 16], endianness: Endianness) -> [u8; 16] {
    if !endianness.is_little() {
        octets.reverse();
    }
    octets
}

/// Whether sixteen octets read as binary128 have the shape of x87
/// extended ([`zerodds_float128::x87::looks_like_x87`]).
///
/// A heuristic. All-zero octets are positive zero in both forms and
/// answer `false`.
///
/// The six filler octets need not be zero. OpenDDS 3.34 and Fast DDS 3.6.3
/// and 3.6.1 on x86-64 copy them from the writer's stack (measured on the
/// Linux test host, arc 30, after the x87 value 0.5: `4b4700070000`,
/// `244fff7f0000`, `000000000080`). A filler whose last two octets, the
/// sign and exponent of binary128, carry a zero exponent makes the
/// binary128 reading zero or subnormal; with a normal x87 value in octets
/// 0 to 9 that also answers `true`. A filler with a non-zero exponent there
/// answers `false`.
///
/// Every sixteen octets that answer `true` are a binary128 subnormal as
/// well: the binary128 exponent is zero, and the fraction is not, because
/// x87's integer bit (bit 63) or its significand is in it. So a binary128
/// subnormal whose octets 0 to 9 read as x87 answers `true` (projector
/// #12417), and no condition on the octets refuses it and keeps the peers:
/// their octets are such subnormals too, the filler being whatever was on
/// the writer's stack. Accepted, because the answer only raises the
/// warning; the value read is the binary128 one.
#[must_use]
pub fn binary128_looks_like_x87(octets: [u8; 16], endianness: Endianness) -> bool {
    let le = little_endian_order(octets, endianness);
    if le == [0; 16] {
        return false;
    }
    if zerodds_float128::x87::looks_like_x87(le) {
        return true;
    }
    let [x87 @ .., _, _, _, _, _, _] = le;
    let [.., e8, e9] = x87;
    let [.., b14, b15] = le;
    let x87_exponent = u16::from_le_bytes([e8, e9]) & 0x7fff;
    let binary128_exponent = u16::from_le_bytes([b14, b15]) & 0x7fff;
    let mut filler_zeroed = [0u8; 16];
    for (to, from) in filler_zeroed.iter_mut().zip(x87) {
        *to = from;
    }
    binary128_exponent == 0
        && x87_exponent != 0
        && zerodds_float128::x87::looks_like_x87(filler_zeroed)
}

static PROCESS_FORMAT: AtomicU8 = AtomicU8::new(0);
static INEXACT_WRITES: AtomicUsize = AtomicUsize::new(0);
static X87_SUSPECTED: AtomicBool = AtomicBool::new(false);

/// Sets the form every [`crate::Writer`] and [`crate::Reader`] without a
/// form of its own uses for a FLOAT128 from now on.
///
/// A process-wide setting, because the typed encoders construct their
/// writers and readers in generated code. Set it at start-up, before a
/// sample is encoded or decoded.
pub fn set_long_double_format(format: LongDoubleFormat) {
    PROCESS_FORMAT.store(format.to_byte(), Ordering::Relaxed);
}

/// The form [`set_long_double_format`] set; [`LongDoubleFormat::Binary128`]
/// until it is called.
#[must_use]
pub fn long_double_format() -> LongDoubleFormat {
    LongDoubleFormat::from_byte(PROCESS_FORMAT.load(Ordering::Relaxed))
}

/// How many FLOAT128 values the writers of this process rounded to write
/// them as [`LongDoubleFormat::X87`].
///
/// The process-wide counterpart of [`crate::Writer::long_double_inexact`],
/// for the writers that generated code builds and drops.
#[must_use]
pub fn long_double_inexact_writes() -> usize {
    INEXACT_WRITES.load(Ordering::Relaxed)
}

pub(crate) fn note_inexact_write() {
    INEXACT_WRITES.fetch_add(1, Ordering::Relaxed);
}

/// Whether a reader of this process has read a FLOAT128 as
/// [`LongDoubleFormat::Binary128`] whose octets look like x87 extended
/// ([`binary128_looks_like_x87`]).
///
/// It stays set once set. It suggests that a peer writes
/// [`LongDoubleFormat::X87`]; it does not prove it.
#[must_use]
pub fn long_double_x87_suspected() -> bool {
    X87_SUSPECTED.load(Ordering::Relaxed)
}

pub(crate) fn note_x87_suspected() {
    X87_SUSPECTED.store(true, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]
    use super::*;

    #[test]
    fn the_names_parse_back_and_an_unknown_name_is_refused() {
        for format in LongDoubleFormat::ALL {
            assert_eq!(LongDoubleFormat::parse(format.as_str()), Some(format));
        }
        assert_eq!(LongDoubleFormat::default(), LongDoubleFormat::Binary128);
        assert!(LongDoubleFormat::Binary128.is_default());
        assert_eq!(LongDoubleFormat::parse("binary-128"), None);
        assert_eq!(LongDoubleFormat::parse("X87"), None);
        assert_eq!(LongDoubleFormat::parse(""), None);
    }

    #[test]
    fn the_byte_round_trips_for_both_forms() {
        for format in LongDoubleFormat::ALL {
            assert_eq!(LongDoubleFormat::from_byte(format.to_byte()), format);
        }
    }

    #[test]
    fn x87_one_and_a_half_is_the_x86_octets_in_both_byte_orders() {
        // `1.5L` as gcc 14.2 on x86-64 stores it (`zerodds_float128::x87`),
        // filler zeroed.
        let little = [
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xc0, 0xff, 0x3f, 0, 0, 0, 0, 0, 0,
        ];
        let mut big = little;
        big.reverse();
        let value = Float128::from_f64(1.5);
        assert_eq!(
            LongDoubleFormat::X87.encode(value, Endianness::Little),
            (little, true)
        );
        assert_eq!(
            LongDoubleFormat::X87.encode(value, Endianness::Big),
            (big, true)
        );
        assert_eq!(
            LongDoubleFormat::X87
                .decode(little, Endianness::Little)
                .to_bits(),
            value.to_bits()
        );
        assert_eq!(
            LongDoubleFormat::X87.decode(big, Endianness::Big).to_bits(),
            value.to_bits()
        );
    }

    #[test]
    fn binary128_is_the_value_s_own_octets() {
        let value = Float128::from_f64(-2.75);
        assert_eq!(
            LongDoubleFormat::Binary128.encode(value, Endianness::Little),
            (value.to_le_bytes(), true)
        );
        assert_eq!(
            LongDoubleFormat::Binary128.encode(value, Endianness::Big),
            (value.to_be_bytes(), true)
        );
    }

    #[test]
    fn the_heuristic_sees_x87_and_not_binary128_or_zero() {
        let x87 = LongDoubleFormat::X87
            .encode(Float128::from_f64(1.5), Endianness::Little)
            .0;
        assert!(binary128_looks_like_x87(x87, Endianness::Little));
        let mut x87_big = x87;
        x87_big.reverse();
        assert!(binary128_looks_like_x87(x87_big, Endianness::Big));
        assert!(!binary128_looks_like_x87(
            Float128::from_f64(1.5).to_le_bytes(),
            Endianness::Little
        ));
        assert!(!binary128_looks_like_x87(
            Float128::from_f64(1.5).to_be_bytes(),
            Endianness::Big
        ));
        assert!(!binary128_looks_like_x87([0; 16], Endianness::Little));
    }

    #[test]
    fn the_heuristic_sees_x87_with_the_filler_peers_leave() {
        // 0.5 as x87, with the six filler octets measured on the Linux test
        // host (arc 30): OpenDDS 3.34, Fast DDS 3.6.3, Fast DDS 3.6.1.
        let x87 = LongDoubleFormat::X87
            .encode(Float128::from_f64(0.5), Endianness::Little)
            .0;
        for filler in [
            [0x4b, 0x47, 0x00, 0x07, 0x00, 0x00],
            [0x24, 0x4f, 0xff, 0x7f, 0x00, 0x00],
            [0x00, 0x00, 0x00, 0x00, 0x00, 0x80],
        ] {
            let mut octets = x87;
            octets[10..].copy_from_slice(&filler);
            assert!(
                binary128_looks_like_x87(octets, Endianness::Little),
                "{filler:02x?}"
            );
            octets.reverse();
            assert!(
                binary128_looks_like_x87(octets, Endianness::Big),
                "{filler:02x?}"
            );
        }
        // A binary128 exponent in the last two octets: a normal binary128
        // number, whatever octets 0 to 9 hold.
        let mut normal = x87;
        normal[14] = 0xff;
        normal[15] = 0x3f;
        assert!(!binary128_looks_like_x87(normal, Endianness::Little));
        for value in [0.5, 1.5, 12.3, 123_456_789.125, -2.0e-300, 1.0e300] {
            assert!(
                !binary128_looks_like_x87(
                    Float128::from_f64(value).to_le_bytes(),
                    Endianness::Little
                ),
                "{value}"
            );
        }
        // x87 zero with a filler cannot be told from a binary128 subnormal.
        let mut zero = [0u8; 16];
        zero[10] = 0x4b;
        assert!(!binary128_looks_like_x87(zero, Endianness::Little));
    }

    /// projector #12417: a binary128 subnormal whose octets 0 to 9 read as
    /// a normal x87 value answers `true`, and the peers' octets cannot be
    /// told from it.
    #[test]
    fn a_binary128_subnormal_shaped_like_x87_is_suspected_as_the_peers_are() {
        // Built from its fields: sign and exponent zero; the fraction's
        // bit 63 (x87's integer bit) and bits 64 to 78 (x87's exponent,
        // 0x3ffe, which with that bit is 0.5) set, and bits 80 to 111
        // (the filler) not zero.
        let bits = (0xdead_beef_u128 << 80) | (0x3ffe_u128 << 64) | (1_u128 << 63);
        let subnormal = Float128::from_bits(bits);
        assert!(subnormal.is_subnormal());
        for (octets, endianness) in [
            (subnormal.to_le_bytes(), Endianness::Little),
            (subnormal.to_be_bytes(), Endianness::Big),
        ] {
            assert!(binary128_looks_like_x87(octets, endianness));
            assert_eq!(
                LongDoubleFormat::Binary128
                    .decode(octets, endianness)
                    .to_bits(),
                bits,
                "the value read is the subnormal"
            );
            assert_eq!(
                LongDoubleFormat::X87.decode(octets, endianness).to_bits(),
                Float128::from_f64(0.5).to_bits()
            );
        }

        // The peers' octets (`the_heuristic_sees_x87_with_the_filler_peers_leave`)
        // are binary128 subnormals of the same shape.
        let x87 = LongDoubleFormat::X87
            .encode(Float128::from_f64(0.5), Endianness::Little)
            .0;
        for filler in [
            [0x4b, 0x47, 0x00, 0x07, 0x00, 0x00],
            [0x24, 0x4f, 0xff, 0x7f, 0x00, 0x00],
            [0x00, 0x00, 0x00, 0x00, 0x00, 0x80],
        ] {
            let mut octets = x87;
            octets[10..].copy_from_slice(&filler);
            assert!(
                Float128::from_le_bytes(octets).is_subnormal(),
                "{filler:02x?}"
            );
        }

        // And every answer `true` is a binary128 subnormal: over a sweep
        // of octets, half of them with the binary128 exponent cleared and
        // octets 0 to 9 shaped as a normal x87 value.
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let mut suspected = 0usize;
        for round in 0..200_000_u32 {
            let mut octets = [0u8; 16];
            octets[..8].copy_from_slice(&next().to_le_bytes());
            octets[8..].copy_from_slice(&next().to_le_bytes());
            if round.is_multiple_of(2) {
                octets[7] |= 0x80;
                octets[14] = 0;
                octets[15] &= 0x80;
            }
            if binary128_looks_like_x87(octets, Endianness::Little) {
                suspected += 1;
                assert!(
                    Float128::from_le_bytes(octets).is_subnormal(),
                    "{octets:02x?}"
                );
            }
        }
        assert!(suspected > 50_000, "{suspected} suspected");
    }
}
