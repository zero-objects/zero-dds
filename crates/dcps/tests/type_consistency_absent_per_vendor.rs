// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! `xtypes.type_consistency_absent`: the policy a remote reader that
//! announces no `TypeConsistencyEnforcement` (PID 0x0074) is held to.
//!
//! DDS-XTypes 1.3 §7.6.3.4.1 makes such a reader DISALLOW_TYPE_COERCION;
//! OpenDDS and Cyclone DDS without `DDSI_CYCLONE_FL_DISCOVERY_TCE_DISALLOW`
//! write no PID for a reader at the default policy and read its absence as
//! ALLOW_TYPE_COERCION. The default, `vendor`, follows the vendor of the
//! reader's participant; `disallow` and `allow`, when set, decide for every
//! peer. The participants are the SPDP announcements of
//! `crates/discovery/tests/fixtures/vendor-discovery/`.

use std::fs;
use std::path::PathBuf;

use zerodds_dcps::runtime::AbsentTypeConsistency;
use zerodds_discovery::spdp::{DiscoveredParticipant, SpdpReader, SpdpSample};
use zerodds_types::qos::TypeConsistencyEnforcement;

fn datagrams(vendor: &str) -> Vec<Vec<u8>> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../discovery/tests/fixtures/vendor-discovery")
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

fn participant(vendor: &str) -> DiscoveredParticipant {
    participant_of(&datagrams(vendor))
}

/// Cyclone DDS 11.0.1's announcement with `flags` of
/// `PID_ADLINK_PARTICIPANT_VERSION_INFO` set to
/// `DDSI_CYCLONE_FL_DISCOVERY_TCE_DISALLOW`, as Cyclone DDS pull request
/// #2517 announces it.
fn cyclone_with_tce_disallow() -> DiscoveredParticipant {
    let from = [
        0x07, 0x80, 0x34, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ];
    let to = [
        0x07, 0x80, 0x34, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40, 0x00, 0x00, 0x00,
    ];
    let patched: Vec<Vec<u8>> = datagrams("cyclone")
        .into_iter()
        .map(|mut d| {
            if let Some(at) = d.windows(from.len()).position(|w| w == from) {
                d[at..at + to.len()].copy_from_slice(&to);
            }
            d
        })
        .collect();
    participant_of(&patched)
}

#[test]
fn xtypes_7_6_3_4_1_the_default_reads_an_absent_policy_as_the_peers_vendor_does() {
    let allow = TypeConsistencyEnforcement::default();
    let disallow = TypeConsistencyEnforcement::not_announced();
    let vendor = AbsentTypeConsistency::default();
    assert_eq!(vendor, AbsentTypeConsistency::Vendor);
    assert_eq!(vendor.policy_for(Some(&participant("opendds"))), allow);
    assert_eq!(vendor.policy_for(Some(&participant("cyclone"))), allow);
    assert_eq!(
        vendor.policy_for(Some(&cyclone_with_tce_disallow())),
        disallow
    );
    assert_eq!(vendor.policy_for(Some(&participant("fastdds"))), disallow);
    assert_eq!(vendor.policy_for(Some(&participant("rti"))), disallow);
    // A reader whose participant is not known: the clause.
    assert_eq!(vendor.policy_for(None), disallow);
}

#[test]
fn xtypes_7_6_3_4_1_an_explicit_setting_decides_for_every_peer() {
    let allow = TypeConsistencyEnforcement::default();
    let disallow = TypeConsistencyEnforcement::not_announced();
    let peers = [
        Some(participant("opendds")),
        Some(participant("cyclone")),
        Some(cyclone_with_tce_disallow()),
        Some(participant("fastdds")),
        Some(participant("rti")),
        None,
    ];
    for peer in &peers {
        assert_eq!(
            AbsentTypeConsistency::Disallow.policy_for(peer.as_ref()),
            disallow
        );
        assert_eq!(
            AbsentTypeConsistency::Allow.policy_for(peer.as_ref()),
            allow
        );
    }
}

/// The three spellings; the two of before `vendor` mean what they meant.
#[test]
fn the_setting_keeps_its_spellings_and_adds_vendor() {
    for (spelling, value) in [
        ("disallow", AbsentTypeConsistency::Disallow),
        ("allow", AbsentTypeConsistency::Allow),
        ("vendor", AbsentTypeConsistency::Vendor),
    ] {
        assert_eq!(AbsentTypeConsistency::parse(spelling), Some(value));
        assert_eq!(value.as_str(), spelling);
    }
    assert_eq!(AbsentTypeConsistency::parse("maybe"), None);
}
