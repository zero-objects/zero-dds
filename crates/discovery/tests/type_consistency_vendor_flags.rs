// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! The vendor-specific SPDP flags that decide how a peer's
//! `TypeConsistencyEnforcement` (PID 0x0074, DDS-XTypes 1.3 §7.6.3.4) is
//! read, off the SPDP announcements four vendors sent
//! (`tests/fixtures/vendor-discovery/*.frames`, see its README).
//!
//! * OpenDDS 3.34.0 announces `PID_OPENDDS_PARTICIPANT_FLAGS` (0xB005) = 3,
//!   without `PFLAGS_XTYPES_TYPE_CONSISTENCY_KIND` (0x10): its readers
//!   number the kind 1/2, and a reader without PID 0x0074 is ALLOW.
//! * Cyclone DDS 11.0.1 announces `PID_ADLINK_PARTICIPANT_VERSION_INFO`
//!   (0x8007) with `flags` = 0, without
//!   `DDSI_CYCLONE_FL_DISCOVERY_TCE_DISALLOW` (0x40): a reader without
//!   PID 0x0074 is ALLOW.
//! * Fast DDS and RTI Connext write PID 0x0074 for every reader; a reader
//!   without it is the clause's DISALLOW.
//!
//! The variants with the bit set are the captured datagrams with the one
//! flags word changed.

use std::fs;
use std::path::PathBuf;

use zerodds_discovery::spdp::{DiscoveredParticipant, SpdpReader, SpdpSample};
use zerodds_rtps::vendor_participant_flags::{
    CYCLONE_DISCOVERY_TCE_DISALLOW, OPENDDS_XTYPES_TYPE_CONSISTENCY_KIND,
};
use zerodds_rtps::wire_types::VendorId;
use zerodds_types::qos::{TypeConsistencyKind, TypeConsistencyKindEncoding};

fn datagrams(vendor: &str) -> Vec<Vec<u8>> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/vendor-discovery")
        .join(format!("{vendor}.frames"));
    fs::read_to_string(path)
        .expect("the fixture")
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            (0..l.len() / 2)
                .map(|i| u8::from_str_radix(&l[2 * i..2 * i + 2], 16).unwrap())
                .collect()
        })
        .collect()
}

/// The first participant a datagram of `datagrams` announces.
fn participant_of(datagrams: &[Vec<u8>]) -> DiscoveredParticipant {
    let reader = SpdpReader::new();
    datagrams
        .iter()
        .filter_map(|d| reader.samples(d).ok())
        .flatten()
        .find_map(|s| match s {
            SpdpSample::Announced(p) => Some(*p),
            _ => None,
        })
        .expect("an SPDP announcement")
}

/// `datagrams` with the first occurrence of `from` replaced by `to` in
/// each.
fn patched(datagrams: &[Vec<u8>], from: &[u8], to: &[u8]) -> Vec<Vec<u8>> {
    let mut hits = 0;
    let out = datagrams
        .iter()
        .map(|d| {
            let mut d = d.clone();
            if let Some(at) = d.windows(from.len()).position(|w| w == from) {
                d[at..at + to.len()].copy_from_slice(to);
                hits += 1;
            }
            d
        })
        .collect();
    assert!(hits > 0, "the pattern is in the fixture");
    out
}

#[test]
fn xtypes_7_6_3_4_1_opendds_3_34_announces_flags_without_bit_0x10() {
    let p = participant_of(&datagrams("opendds"));
    assert_eq!(p.sender_vendor, VendorId::OPENDDS);
    assert_eq!(p.vendor_flags.opendds, Some(3));
    assert_eq!(p.vendor_flags.eclipse, None);
    assert_eq!(
        p.type_consistency_kind_encoding(),
        TypeConsistencyKindEncoding::OpenDdsLegacy
    );
    assert_eq!(
        p.absent_type_consistency_kind(),
        TypeConsistencyKind::AllowTypeCoercion
    );
}

#[test]
fn xtypes_7_6_3_4_1_an_opendds_participant_with_bit_0x10_numbers_the_kind_as_annex_d() {
    // PID 0xB005, length 4, value 3 → 0x13 (little-endian list).
    let with_bit = patched(
        &datagrams("opendds"),
        &[0x05, 0xb0, 0x04, 0x00, 0x03, 0x00, 0x00, 0x00],
        &[0x05, 0xb0, 0x04, 0x00, 0x13, 0x00, 0x00, 0x00],
    );
    let p = participant_of(&with_bit);
    assert_eq!(
        p.vendor_flags.opendds,
        Some(3 | OPENDDS_XTYPES_TYPE_CONSISTENCY_KIND)
    );
    assert_eq!(
        p.type_consistency_kind_encoding(),
        TypeConsistencyKindEncoding::Specification
    );
    // OpenDDS reads an absent policy as ALLOW whatever its flags.
    assert_eq!(
        p.absent_type_consistency_kind(),
        TypeConsistencyKind::AllowTypeCoercion
    );
}

#[test]
fn xtypes_7_6_3_4_1_cyclone_11_0_1_reads_an_absent_policy_as_allow() {
    let p = participant_of(&datagrams("cyclone"));
    assert_eq!(p.sender_vendor, VendorId::CYCLONE);
    assert_eq!(p.vendor_flags.eclipse, Some(0));
    assert_eq!(p.vendor_flags.opendds, None);
    assert_eq!(
        p.absent_type_consistency_kind(),
        TypeConsistencyKind::AllowTypeCoercion
    );
    assert_eq!(
        p.type_consistency_kind_encoding(),
        TypeConsistencyKindEncoding::Specification
    );
}

#[test]
fn xtypes_7_6_3_4_1_cyclone_with_the_tce_disallow_flag_reads_it_as_the_clause() {
    // PID 0x8007, length 0x34: version 0, flags 0 → 0x40.
    let with_flag = patched(
        &datagrams("cyclone"),
        &[
            0x07, 0x80, 0x34, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ],
        &[
            0x07, 0x80, 0x34, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40, 0x00, 0x00, 0x00,
        ],
    );
    let p = participant_of(&with_flag);
    assert_eq!(p.vendor_flags.eclipse, Some(CYCLONE_DISCOVERY_TCE_DISALLOW));
    assert_eq!(
        p.absent_type_consistency_kind(),
        TypeConsistencyKind::DisallowTypeCoercion
    );
}

#[test]
fn xtypes_7_6_3_4_1_fast_dds_and_rti_are_held_to_the_clause() {
    for vendor in ["fastdds", "rti"] {
        let p = participant_of(&datagrams(vendor));
        assert_eq!(p.vendor_flags, Default::default(), "{vendor}");
        assert_eq!(
            p.absent_type_consistency_kind(),
            TypeConsistencyKind::DisallowTypeCoercion,
            "{vendor}"
        );
        assert_eq!(
            p.type_consistency_kind_encoding(),
            TypeConsistencyKindEncoding::Specification,
            "{vendor}"
        );
    }
}
