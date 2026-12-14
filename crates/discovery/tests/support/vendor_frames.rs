// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! The SPDP announcements of `crates/discovery/tests/fixtures/vendor-discovery/`
//! (see its README), for the tests of this crate and of `zerodds-dcps` that
//! read them.

use std::fs;
use std::path::PathBuf;

use zerodds_discovery::spdp::{DiscoveredParticipant, SpdpReader, SpdpSample};

/// The datagrams of `<vendor>.frames`, one hex line each. The fixture
/// directory is named from the crate's manifest directory through
/// `../discovery`, which is the same directory for `zerodds-discovery`
/// and for its sibling `zerodds-dcps`.
pub fn datagrams(vendor: &str) -> Vec<Vec<u8>> {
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

/// The first participant a datagram of `datagrams` announces.
pub fn participant_of(datagrams: &[Vec<u8>]) -> DiscoveredParticipant {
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
