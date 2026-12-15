// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! A dynamic type of the C API hands out its TypeObjects in the form of the participant it is
//! used with (`zerodds_dyntype_type_object_in`, `_dependency_count_in`, `_dependency_in`;
//! projector arc 38, K2, #14222): under `wire.codec_dialect: cyclone` they are the objects
//! Cyclone DDS 11.1.0's `idlc` writes for the IDL of GitHub #88
//! (`tools/interop-live-peers/cases/gh88-*`) and of a keyed corpus type
//! (`tests/interop-corpus/annotation-key-single`), and the identifiers a participant in that
//! form announces for them are `idlc`'s; under the default configuration they are the
//! specification's objects of `zerodds_dyntype_type_object`, as before.

#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic, missing_docs)]

use std::ffi::CString;

use zerodds::dyntype_ffi::{
    ZeroDdsDynType, zerodds_dyntype_dependency, zerodds_dyntype_dependency_count,
    zerodds_dyntype_dependency_count_in, zerodds_dyntype_dependency_in, zerodds_dyntype_destroy,
    zerodds_dyntype_from_idl, zerodds_dyntype_type_object, zerodds_dyntype_type_object_in,
};
use zerodds::entities::ZeroDdsDomainParticipant;
use zerodds_dcps::{DomainParticipantFactory, DomainParticipantQos};
use zerodds_types::TypeObject;
use zerodds_types::hash::compute_complete_hash;
use zerodds_types::resolve::TypeRegistry;

#[path = "../../dcps/tests/common/idlc_tables.rs"]
mod idlc_tables;

/// The COMPLETE TypeObject of a type and those of its dependencies, as the C API hands them out.
#[derive(Debug, PartialEq)]
struct Objects {
    root: Vec<u8>,
    dependencies: Vec<Vec<u8>>,
}

impl Objects {
    /// Every object, sorted.
    fn all(&self) -> Vec<Vec<u8>> {
        let mut all = self.dependencies.clone();
        all.push(self.root.clone());
        all.sort();
        all
    }

    /// The COMPLETE and the MINIMAL hash of the type, as a participant whose registry holds the
    /// objects and projects them with the type flags kept or with Annex B's mask (`kept`)
    /// announces them.
    fn identity(&self, kept: bool) -> ([u8; 14], [u8; 14]) {
        let mut registry = TypeRegistry::new();
        registry.set_minimal_type_flags_kept(kept);
        for octets in self.all() {
            let object = TypeObject::from_bytes_le(&octets).expect("a TypeObject");
            registry.insert_object(object).expect("a hash");
        }
        registry.project_completes_to_minimal();
        let TypeObject::Complete(root) = TypeObject::from_bytes_le(&self.root).expect("the root")
        else {
            panic!("the root is not a COMPLETE object");
        };
        let complete = compute_complete_hash(&root).expect("a hash");
        let minimal = registry
            .minimal_hash_of_complete(&complete)
            .expect("the root projects");
        (complete.0, minimal.0)
    }
}

/// `(pointer, len)` as octets.
///
/// # Safety
/// `pointer` is NULL or readable for `len` octets.
unsafe fn octets(pointer: *const u8, len: usize) -> Option<Vec<u8>> {
    // SAFETY: readable per the contract.
    (!pointer.is_null()).then(|| unsafe { std::slice::from_raw_parts(pointer, len) }.to_vec())
}

/// The objects of `t` in the specification's form.
///
/// # Safety
/// `t` is a live dynamic type.
unsafe fn standard(t: *const ZeroDdsDynType) -> Objects {
    let mut len = 0usize;
    // SAFETY: a live type and writable lengths.
    unsafe {
        Objects {
            root: octets(zerodds_dyntype_type_object(t, &mut len), len).expect("the object"),
            dependencies: (0..zerodds_dyntype_dependency_count(t))
                .map(|i| {
                    octets(zerodds_dyntype_dependency(t, i, &mut len), len).expect("a dependency")
                })
                .collect(),
        }
    }
}

/// The objects of `t` in the form of `participant`.
///
/// # Safety
/// `t` is a live dynamic type.
unsafe fn formed_for(t: *const ZeroDdsDynType, participant: &ZeroDdsDomainParticipant) -> Objects {
    let mut len = 0usize;
    // SAFETY: a live type and participant and writable lengths.
    unsafe {
        Objects {
            root: octets(
                zerodds_dyntype_type_object_in(t, participant, &mut len),
                len,
            )
            .expect("the object"),
            dependencies: (0..zerodds_dyntype_dependency_count_in(t, participant))
                .map(|i| {
                    octets(
                        zerodds_dyntype_dependency_in(t, participant, i, &mut len),
                        len,
                    )
                    .expect("a dependency")
                })
                .collect(),
        }
    }
}

#[test]
fn k2_a_dyntype_takes_the_form_of_the_participant_it_is_used_with() {
    let lease = zerodds_test_domains::lease_domain();
    let factory = DomainParticipantFactory::instance();
    let config = idlc_tables::cyclone_config();
    let form = config.type_object_form();
    let cyclone = ZeroDdsDomainParticipant::new(
        factory
            .create_participant_with_config(lease.id(), DomainParticipantQos::default(), config)
            .expect("a participant under cyclone"),
    );
    let default = ZeroDdsDomainParticipant::new(
        factory
            .create_participant(lease.id(), DomainParticipantQos::default())
            .expect("a participant"),
    );
    assert_eq!(cyclone.dp.type_object_form(), form);
    let tables = [
        idlc_tables::case("gh88-union-enum"),
        idlc_tables::case("gh88-union-struct-branches"),
        idlc_tables::corpus("annotation-key-single"),
    ];
    for table in &tables {
        let idl = CString::new(table.idl.as_str()).unwrap();
        let name = CString::new(table.topic_type.as_str()).unwrap();
        let what = &table.topic_type;
        // SAFETY: NUL-terminated strings, live handles, the type destroyed once at the end.
        unsafe {
            let mut status = -1;
            let t = zerodds_dyntype_from_idl(idl.as_ptr(), name.as_ptr(), &mut status);
            assert!(!t.is_null(), "{what}: status {status}");
            let ours = formed_for(t, &cyclone);
            assert_eq!(
                ours.identity(form.minimal_type_flags_kept),
                (table.topic_complete, table.topic_minimal),
                "{what}: COMPLETE and MINIMAL under cyclone"
            );
            assert_eq!(ours.all(), {
                let mut theirs = table.complete.clone();
                theirs.sort();
                theirs
            });
            let specification = standard(t);
            assert_eq!(
                formed_for(t, &default),
                specification,
                "{what}: the default configuration is the specification's form"
            );
            if what == "Sample" {
                assert_ne!(
                    specification.identity(false).0,
                    table.topic_complete,
                    "the specification's form of a key member is not idlc's"
                );
            }
            // Formed once: the second call points at the same octets.
            let mut len = 0usize;
            let first = zerodds_dyntype_type_object_in(t, &cyclone, &mut len);
            assert_eq!(zerodds_dyntype_type_object_in(t, &cyclone, &mut len), first);
            assert!(zerodds_dyntype_type_object_in(t, std::ptr::null(), &mut len).is_null());
            assert_eq!(zerodds_dyntype_dependency_count_in(t, std::ptr::null()), 0);
            zerodds_dyntype_destroy(t);
        }
    }
}
