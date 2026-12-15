// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! The TypeObjects Cyclone DDS 11.1.0's `idlc` writes for the IDL of a case, as the tables of
//! the repository hold them, with the IDL itself:
//!
//! - [`case`]: `tools/interop-live-peers/cases/<case>/idlc-11.1.0-type-objects.tsv`, both forms
//!   with their octets and the TypeInformation (`tools/expected-bytes/idlc_type_objects.py`);
//! - [`corpus`]: the rows of one case of `tests/interop-corpus/cyclone-type-objects.tsv`, the
//!   COMPLETE octets and the MINIMAL identifiers (`tools/expected-bytes/type_objects.py`).
//!
//! Every hash is checked against the MD5 of its octets where the table has them.
//! [`cyclone_config`] is the configuration whose form is `idlc`'s.
//!
//! Shared by `crates/dcps/tests/type_support_form.rs` and
//! `crates/zerodds-c-api/tests/dyntype_form.rs`.

#![allow(dead_code)]

use std::path::{Path, PathBuf};

use zerodds_dcps::runtime::{ConfigSource, RuntimeConfig};

/// The configuration of `wire.codec_dialect: cyclone` and nothing else
/// (`ZERODDS_CODEC_DIALECT=cyclone`), whose `type_object_form` is `idlc`'s.
pub fn cyclone_config() -> RuntimeConfig {
    let command_line = zerodds_config::CommandLine::default();
    let source = ConfigSource::from_command_line_with_env(&command_line, |name| {
        (name == "ZERODDS_CODEC_DIALECT").then(|| String::from("cyclone"))
    })
    .expect("a configuration source");
    RuntimeConfig::from_source(&source).expect("valid settings")
}

/// What `idlc` wrote for the IDL of one case.
pub struct Table {
    /// The IDL text (`type.idl`).
    pub idl: String,
    /// The scoped name of the topic type (`type`), without a leading `::`.
    pub topic_type: String,
    /// The MINIMAL equivalence hash of the topic type.
    pub topic_minimal: [u8; 14],
    /// The COMPLETE equivalence hash of the topic type.
    pub topic_complete: [u8; 14],
    /// The COMPLETE TypeObjects (`TypeObject::to_bytes_le`), the topic type's first.
    pub complete: Vec<Vec<u8>>,
    /// The MINIMAL TypeObjects, the topic type's first; none where the table has no octets.
    pub minimal: Vec<Vec<u8>>,
    /// The TypeInformation of the topic type, XCDR2-LE, where the table has it.
    pub information: Option<Vec<u8>>,
}

fn repository() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn octets_of(text: &str) -> Vec<u8> {
    assert!(text.len().is_multiple_of(2), "hex of odd length: {text}");
    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&text[at..at + 2], 16).expect("hex"))
        .collect()
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The table of `rows` (equivalence, role, hash, octets) with the IDL of `dir`.
fn table(dir: &Path, rows: Vec<[String; 4]>) -> Table {
    let mut out = Table {
        idl: read(&dir.join("type.idl")),
        topic_type: read(&dir.join("type"))
            .trim()
            .trim_start_matches("::")
            .to_string(),
        topic_minimal: [0; 14],
        topic_complete: [0; 14],
        complete: Vec::new(),
        minimal: Vec::new(),
        information: None,
    };
    for [equivalence, role, hash, octets] in rows {
        if equivalence == "typeinformation" {
            out.information = Some(octets_of(&octets));
            continue;
        }
        let hash: [u8; 14] = octets_of(&hash).try_into().expect("a 14-octet hash");
        let (list, topic) = match equivalence.as_str() {
            "minimal" => (&mut out.minimal, &mut out.topic_minimal),
            "complete" => (&mut out.complete, &mut out.topic_complete),
            other => panic!("{}: equivalence {other}", dir.display()),
        };
        if role == "topic" {
            *topic = hash;
        }
        if octets.is_empty() {
            continue;
        }
        let octets = octets_of(&octets);
        assert_eq!(
            zerodds_types::hash::hash_bytes(&octets).0,
            hash,
            "{}: the MD5 of the octets",
            dir.display()
        );
        if role == "topic" {
            list.insert(0, octets);
        } else {
            list.push(octets);
        }
    }
    out
}

/// The table of a case of `tools/interop-live-peers/cases`.
pub fn case(name: &str) -> Table {
    let dir = repository()
        .join("tools/interop-live-peers/cases")
        .join(name);
    let text = read(&dir.join("idlc-11.1.0-type-objects.tsv"));
    let rows = text
        .lines()
        .filter(|line| !line.starts_with('#'))
        .skip(1)
        .map(|line| {
            let fields: Vec<String> = line.split('\t').map(str::to_string).collect();
            fields
                .try_into()
                .unwrap_or_else(|f| panic!("{name}: {f:?}"))
        })
        .collect();
    table(&dir, rows)
}

/// The rows of a case of `tests/interop-corpus`, without the component column.
pub fn corpus(name: &str) -> Table {
    let text = read(&repository().join("tests/interop-corpus/cyclone-type-objects.tsv"));
    let rows = text
        .lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            (fields.len() == 6 && fields[0] == name)
                .then(|| [fields[1], fields[2], fields[3], fields[5]].map(str::to_string))
        })
        .collect();
    table(&repository().join("tests/interop-corpus").join(name), rows)
}
