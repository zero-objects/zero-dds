// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! Contract of `zerodds` with `zerodds-xml`
//! (projector #5601, "Crate tier").
//!
//! What this crate uses of `zerodds-xml` (`src/lib.rs`): the whole crate,
//! re-exported as `zerodds::xml` behind the feature `xml`, with its default
//! feature `std`.
//!
//! What it relies on: the re-exported items are the `zerodds-xml` items
//! themselves, and a QoS library parses through the facade as in the
//! crate.
//!
//! Oracles: the identity of the re-exported items (`TypeId`); DDS-XML 1.0
//! §7.3.2.4.1: a `<qos_library>` carries its `name` and holds its
//! `<qos_profile>`s in document order.

#![allow(clippy::unwrap_used, missing_docs)]

use core::any::TypeId;

#[test]
fn the_xml_module_is_zerodds_xml_itself() {
    assert_eq!(
        TypeId::of::<zerodds::xml::XmlError>(),
        TypeId::of::<zerodds_xml::XmlError>()
    );
}

#[test]
fn dds_xml_7_3_2_4_1_a_qos_library_parses_through_the_facade() {
    let library = zerodds::xml::parse_qos_library(
        r#"<dds><qos_library name="L"><qos_profile name="A"/><qos_profile name="B"/></qos_library></dds>"#,
    )
    .unwrap();
    assert_eq!(library.name, "L");
    let names: Vec<&str> = library
        .profiles
        .iter()
        .map(|profile| profile.name.as_str())
        .collect();
    assert_eq!(names, ["A", "B"]);
}
