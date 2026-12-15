// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! The TypeObjects of a `SerializedTypeSupport` and the identity a participant announces for its
//! type (projector arc 38, #14222):
//!
//! - K2: a support formed from a model takes the form of the participant
//!   (`SerializedTypeSupport::create_type_support_in`, `in_form`, and `create_dynamic_topic`,
//!   which forms a support of `create_type_support` in the participant's form). Under the form of
//!   `wire.codec_dialect: cyclone` the identifiers, objects and TypeInformation are those Cyclone
//!   DDS 11.1.0's `idlc` writes for the IDL of GitHub #88 (`tools/interop-live-peers/cases/gh88-*`)
//!   and for a keyed corpus type (`tests/interop-corpus/annotation-key-single`);
//! - K6: a type rebuilt from received TypeObjects keeps the identity it was received with: the
//!   COMPLETE objects of `idlc` for a keyed type (a key member at `0x21`), where the
//!   specification's form of the rebuilt model gives the key member `0x31`, and the MINIMAL
//!   objects of `idlc` for #88's types (`IS_NESTED` kept), where a participant that projects with
//!   Annex B's mask announces other MINIMAL identifiers.
//!
//! The identity a participant announces is modelled as its runtime forms it
//! (`DcpsRuntime::register_type_object`, `register_received_minimal_type_object`,
//! `TypeInformation::from_registry`); the last test takes it from the runtime of a participant.

#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic, missing_docs)]

use std::sync::Arc;

use zerodds_dcps::serialized_type::SerializedTypeSupport;
use zerodds_types::dynamic::{
    DynamicType, DynamicTypeBuilderFactory, MEMBER_ID_INVALID, MemberDescriptor, TryConstructKind,
    TypeKind,
};
use zerodds_types::from_ast::TypeObjectForm;
use zerodds_types::hash::compute_complete_hash;
use zerodds_types::resolve::TypeRegistry;
use zerodds_types::{
    CompleteTypeObject, MinimalTypeObject, TypeIdentifier, TypeInformation, TypeObject,
};

#[path = "common/idlc_tables.rs"]
mod idlc_tables;

use idlc_tables::{Table, cyclone_config};

/// The #88 cases whose IDL `idlc` 11.1.0 wrote both forms of.
const GH88: [&str; 2] = ["gh88-union-enum", "gh88-union-struct-branches"];

/// The keyed corpus cases, a key member at `0x21` in `idlc`'s objects.
const KEYED: [&str; 2] = ["annotation-key-single", "annotation-key-nested-struct"];

fn cyclone_form() -> TypeObjectForm {
    cyclone_config().type_object_form()
}

/// The topic type of the IDL of a table.
fn dynamic_type(table: &Table) -> DynamicType {
    let ast = zerodds_wire_probe::encode::model_from_idl(&table.idl, "type.idl").expect("the IDL");
    DynamicType::find(&Arc::new(ast), &table.topic_type).expect("the topic type")
}

fn complete_hash(support: &SerializedTypeSupport) -> [u8; 14] {
    match support.type_identifier() {
        TypeIdentifier::EquivalenceHashComplete(hash) => hash.0,
        other => panic!("not a COMPLETE hash: {other:?}"),
    }
}

/// The TypeInformation a participant announces for the type of `support`: its registry holds
/// the support's objects, projects the MINIMAL ones with the type flags kept or with Annex B's
/// mask (`kept`), and holds the MINIMAL objects the type was received with.
fn announced(support: &SerializedTypeSupport, kept: bool) -> TypeInformation {
    let mut registry = TypeRegistry::new();
    registry.set_minimal_type_flags_kept(kept);
    for (complete, minimal) in support.received_minimal_type_objects() {
        registry
            .insert_received_minimal(*complete, minimal.clone())
            .expect("a MINIMAL hash");
    }
    for object in support.type_objects() {
        registry.insert_object(object.clone()).expect("a hash");
    }
    registry.project_completes_to_minimal();
    let hash = zerodds_types::EquivalenceHash(complete_hash(support));
    let topic = registry
        .get_complete(&hash)
        .expect("the topic type")
        .clone();
    TypeInformation::from_registry(&topic, &registry).expect("a TypeInformation")
}

fn minimal_hash(information: &TypeInformation) -> [u8; 14] {
    match &information.minimal.typeid_with_size.type_id {
        TypeIdentifier::EquivalenceHashMinimal(hash) => hash.0,
        other => panic!("not a MINIMAL hash: {other:?}"),
    }
}

/// Both sides of a TypeInformation, each identifier with its size, the dependencies sorted: the
/// order of the dependencies is the announcer's and no part of the type.
fn sides(information: &TypeInformation) -> Vec<String> {
    let mut out = Vec::new();
    for side in [&information.minimal, &information.complete] {
        let mut dependencies: Vec<String> = side
            .dependent_typeids
            .iter()
            .map(|d| format!("{:?}:{}", d.type_id, d.typeobject_serialized_size))
            .collect();
        dependencies.sort();
        out.push(format!(
            "{:?}:{} count {} [{}]",
            side.typeid_with_size.type_id,
            side.typeid_with_size.typeobject_serialized_size,
            side.dependent_typeid_count,
            dependencies.join(", ")
        ));
    }
    out
}

fn sorted(mut octets: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    octets.sort();
    octets
}

/// The COMPLETE objects of a support, serialized.
fn complete_octets(support: &SerializedTypeSupport) -> Vec<Vec<u8>> {
    sorted(
        support
            .type_objects()
            .map(|object| object.to_bytes_le().expect("octets"))
            .collect(),
    )
}

/// The flags of the first member of a structure's COMPLETE object.
fn first_member_flags(object: &CompleteTypeObject) -> u16 {
    match object {
        CompleteTypeObject::Struct(structure) => structure.member_seq[0].common.member_flags.0,
        other => panic!("not a structure: {other:?}"),
    }
}

/// A support of the type `idlc` wrote the COMPLETE objects of, built from them.
fn received(table: &Table, keyed: bool) -> Arc<SerializedTypeSupport> {
    let (root, dependencies) = table
        .complete
        .split_first()
        .expect("the topic type's object");
    SerializedTypeSupport::from_type_objects(&table.topic_type, root, dependencies, keyed, 0)
        .expect("a support from idlc's objects")
}

/// K2: in the form of `wire.codec_dialect: cyclone`, a support of #88's IDL has `idlc`'s
/// objects, both identifiers and TypeInformation, and one of a keyed type both identifiers; the
/// specification's form of `create_type_support` stays as it was, and `in_form` takes it to the
/// form of the participant.
#[test]
fn k2_a_type_support_in_the_cyclone_form_has_idlcs_identifiers() {
    let form = cyclone_form();
    for name in GH88 {
        let table = idlc_tables::case(name);
        let support = SerializedTypeSupport::create_type_support_in(&dynamic_type(&table), form)
            .expect("a support");
        assert_eq!(support.type_object_form(), Some(form));
        assert_eq!(
            complete_hash(&support),
            table.topic_complete,
            "{name}: COMPLETE"
        );
        assert_eq!(
            complete_octets(&support),
            sorted(table.complete.clone()),
            "{name}: the COMPLETE objects"
        );
        let ours = announced(&support, form.minimal_type_flags_kept);
        assert_eq!(minimal_hash(&ours), table.topic_minimal, "{name}: MINIMAL");
        let theirs = TypeInformation::from_bytes_le(table.information.as_ref().expect("a row"))
            .expect("idlc's TypeInformation");
        assert_eq!(sides(&ours), sides(&theirs), "{name}: TypeInformation");
    }
    let table = idlc_tables::corpus("annotation-key-single");
    let type_ = dynamic_type(&table);
    let cyclone = SerializedTypeSupport::create_type_support_in(&type_, form).expect("a support");
    assert_eq!(complete_hash(&cyclone), table.topic_complete, "COMPLETE");
    assert_eq!(
        minimal_hash(&announced(&cyclone, form.minimal_type_flags_kept)),
        table.topic_minimal,
        "MINIMAL"
    );
    let specification = SerializedTypeSupport::create_type_support(&type_).expect("a support");
    assert_eq!(
        specification.type_object_form(),
        Some(TypeObjectForm::default())
    );
    let formed = zerodds_types::from_ast::complete_type_object(type_.ast(), type_.id())
        .expect("the specification's object");
    assert_eq!(
        complete_hash(&specification),
        compute_complete_hash(&formed).expect("a hash").0,
        "create_type_support forms in the specification's form"
    );
    assert_eq!(
        first_member_flags(&formed),
        0x31,
        "IS_KEY | IS_MUST_UNDERSTAND | DISCARD"
    );
    assert_ne!(complete_hash(&specification), table.topic_complete);
    let reformed = Arc::clone(&specification)
        .in_form(form)
        .expect("formed anew");
    assert_eq!(reformed.type_identifier(), cyclone.type_identifier());
    assert_eq!(reformed.get_type_name(), "Sample");
    assert_eq!(reformed.type_object_form(), Some(form));
}

/// K6: a type rebuilt from `idlc`'s COMPLETE objects of a keyed type (a key member at `0x21`)
/// keeps their identity in every form: from the objects, from the `DynamicType` of the support
/// (`get_type`) and from `create_type_w_type_object`. Its model formed in the specification's
/// form, which is what `create_type_support` did with it, gives the key member `0x31` and another
/// COMPLETE identifier. A model changed after it was rebuilt is formed anew.
#[test]
fn k6_a_type_rebuilt_from_cyclones_objects_keeps_their_identity() {
    let cyclone = cyclone_form();
    for name in KEYED {
        let table = idlc_tables::corpus(name);
        let support = received(&table, true);
        assert_eq!(support.type_object_form(), None);
        assert_eq!(
            complete_hash(&support),
            table.topic_complete,
            "{name}: received"
        );
        let rebuilt = support.get_type().expect("the rebuilt type");
        let respecified =
            zerodds_types::from_ast::complete_type_object(rebuilt.ast(), rebuilt.id())
                .expect("the specification's object");
        let TypeObject::Complete(theirs) =
            TypeObject::from_bytes_le(&table.complete[0]).expect("idlc's object")
        else {
            panic!("{name}: not a COMPLETE object");
        };
        assert_eq!(
            first_member_flags(&theirs),
            0x21,
            "{name}: IS_KEY | DISCARD"
        );
        assert_eq!(first_member_flags(&respecified), 0x31, "{name}: re-formed");
        assert_ne!(
            compute_complete_hash(&respecified).expect("a hash").0,
            table.topic_complete,
            "{name}: the specification's form of the rebuilt model is another type"
        );
        for form in [TypeObjectForm::default(), cyclone] {
            let again =
                SerializedTypeSupport::create_type_support_in(&rebuilt, form).expect("a support");
            assert_eq!(
                complete_hash(&again),
                table.topic_complete,
                "{name}: {form:?}"
            );
            assert_eq!(complete_octets(&again), complete_octets(&support), "{name}");
            assert_eq!(
                minimal_hash(&announced(&again, cyclone.minimal_type_flags_kept)),
                table.topic_minimal,
                "{name}: MINIMAL under the cyclone form"
            );
        }
        let mut registry = TypeRegistry::new();
        for object in support.type_objects() {
            registry.insert_object(object.clone()).expect("a hash");
        }
        let root = TypeObject::from_bytes_le(&table.complete[0]).expect("idlc's object");
        let factory = DynamicTypeBuilderFactory::get_instance();
        let mut builder = factory
            .create_type_w_type_object(&root, &registry)
            .expect("a builder");
        let built = builder.build().expect("the type");
        let from_builder = SerializedTypeSupport::create_type_support(&built).expect("a support");
        assert_eq!(
            complete_hash(&from_builder),
            table.topic_complete,
            "{name}: built"
        );
        builder
            .add_member(&MemberDescriptor {
                name: "added".to_string(),
                id: MEMBER_ID_INVALID,
                type_: factory.get_primitive_type(TypeKind::Int32).expect("long"),
                index: u32::MAX,
                label: Vec::new(),
                is_default_label: false,
                try_construct_kind: TryConstructKind::Discard,
                is_key: false,
                is_optional: false,
                is_must_understand: false,
                is_shared: false,
                has_default_value: false,
                default_value: String::new(),
            })
            .expect("a member added");
        let changed = builder.build().expect("the changed type");
        let changed_support =
            SerializedTypeSupport::create_type_support(&changed).expect("a support");
        let formed = zerodds_types::from_ast::complete_type_object(changed.ast(), changed.id())
            .expect("the specification's object");
        assert_eq!(
            complete_hash(&changed_support),
            compute_complete_hash(&formed).expect("a hash").0,
            "{name}: a changed model is formed in the form asked for"
        );
    }
}

/// K6: a type received with `idlc`'s MINIMAL objects (#88's union is `@nested`, which `idlc`
/// keeps in the MINIMAL object and Annex B's mask takes out) announces `idlc`'s MINIMAL
/// identifier and TypeInformation also where the participant projects with Annex B's mask;
/// without them it announces the participant's projection, another MINIMAL identifier.
#[test]
fn k6_a_type_received_with_its_minimal_objects_announces_them() {
    for name in GH88 {
        let table = idlc_tables::case(name);
        let complete_only = received(&table, false);
        assert_ne!(
            minimal_hash(&announced(&complete_only, false)),
            table.topic_minimal,
            "{name}: Annex B's projection is another MINIMAL identifier"
        );
        let mut dependencies = table.complete[1..].to_vec();
        dependencies.extend(table.minimal.iter().cloned());
        let support = SerializedTypeSupport::from_type_objects(
            &table.topic_type,
            &table.complete[0],
            &dependencies,
            false,
            0,
        )
        .expect("a support with the MINIMAL objects");
        assert_eq!(
            support.received_minimal_type_objects().len(),
            table.complete.len(),
            "{name}: one MINIMAL object per COMPLETE one"
        );
        let theirs = TypeInformation::from_bytes_le(table.information.as_ref().expect("a row"))
            .expect("idlc's TypeInformation");
        for kept in [false, true] {
            let ours = announced(&support, kept);
            assert_eq!(
                minimal_hash(&ours),
                table.topic_minimal,
                "{name}: kept {kept}"
            );
            assert_eq!(sides(&ours), sides(&theirs), "{name}: kept {kept}");
        }
        let minimal: Vec<MinimalTypeObject> = table
            .minimal
            .iter()
            .map(
                |octets| match TypeObject::from_bytes_le(octets).expect("idlc's object") {
                    TypeObject::Minimal(object) => object,
                    other => panic!("{name}: not a MINIMAL object: {other:?}"),
                },
            )
            .collect();
        let rebuilt = SerializedTypeSupport::create_type_support(
            &complete_only.get_type().expect("the rebuilt type"),
        )
        .expect("a support")
        .with_minimal_type_objects(&minimal)
        .expect("the MINIMAL objects are the type's");
        assert_eq!(complete_hash(&rebuilt), table.topic_complete, "{name}");
        assert_eq!(
            minimal_hash(&announced(&rebuilt, false)),
            table.topic_minimal,
            "{name}: rebuilt"
        );
        let other = idlc_tables::case(GH88.iter().find(|other| **other != name).expect("two"));
        let foreign: Vec<MinimalTypeObject> = other
            .minimal
            .iter()
            .filter_map(|octets| match TypeObject::from_bytes_le(octets).ok()? {
                TypeObject::Minimal(object) => Some(object),
                _ => None,
            })
            .collect();
        assert!(
            complete_only.with_minimal_type_objects(&foreign).is_err(),
            "{name}: the MINIMAL objects of another type are refused"
        );
    }
}

/// K2 and K6 through a participant: under `wire.codec_dialect: cyclone` a dynamic topic of a
/// support of `create_type_support` (the specification's form) announces `idlc`'s identity for
/// #88's IDL and the keyed corpus type, as the participant's TypeLookup registry holds it once
/// a writer exists; under the default configuration a type received with `idlc`'s MINIMAL
/// objects announces `idlc`'s MINIMAL identifier.
#[test]
fn k2_k6_a_participant_announces_the_identity_of_its_form_and_the_received_one() {
    use zerodds_dcps::{
        DataWriterQos, DomainParticipantFactory, DomainParticipantQos, PublisherQos, TopicQos,
    };
    let lease = zerodds_test_domains::lease_domain();
    let factory = DomainParticipantFactory::instance();
    let under_cyclone = factory
        .create_participant_with_config(
            lease.id(),
            DomainParticipantQos::default(),
            cyclone_config(),
        )
        .expect("a participant under cyclone");
    let specification = factory
        .create_participant(lease.id(), DomainParticipantQos::default())
        .expect("a participant");
    let announced_by = |participant: &zerodds_dcps::DomainParticipant, hash: [u8; 14]| {
        let runtime = participant.runtime().expect("a runtime");
        let server = runtime.type_lookup_server.lock().expect("the registry");
        let hash = zerodds_types::EquivalenceHash(hash);
        let topic = server
            .registry
            .get_complete(&hash)
            .expect("the topic type")
            .clone();
        TypeInformation::from_registry(&topic, &server.registry).expect("a TypeInformation")
    };
    let mut tables: Vec<Table> = GH88.iter().map(|name| idlc_tables::case(name)).collect();
    tables.push(idlc_tables::corpus("annotation-key-single"));
    for (at, table) in tables.iter().enumerate() {
        let support =
            SerializedTypeSupport::create_type_support(&dynamic_type(table)).expect("a support");
        let topic = under_cyclone
            .create_dynamic_topic(&format!("Form{at}"), TopicQos::default(), support)
            .expect("a dynamic topic");
        let _writer: zerodds_dcps::serialized_type::DynamicDataWriter = under_cyclone
            .create_publisher(PublisherQos::default())
            .create_datawriter(&topic, DataWriterQos::default())
            .expect("a writer");
        let ours = announced_by(&under_cyclone, table.topic_complete);
        assert_eq!(
            minimal_hash(&ours),
            table.topic_minimal,
            "{}",
            table.topic_type
        );
    }
    let table = idlc_tables::case(GH88[0]);
    let mut dependencies = table.complete[1..].to_vec();
    dependencies.extend(table.minimal.iter().cloned());
    let support = SerializedTypeSupport::from_type_objects(
        &table.topic_type,
        &table.complete[0],
        &dependencies,
        false,
        0,
    )
    .expect("a support with the MINIMAL objects");
    let topic = specification
        .create_serialized_topic("Received", TopicQos::default(), support)
        .expect("a topic");
    let _writer: zerodds_dcps::DataWriter<zerodds_dcps::serialized_type::SerializedSample> =
        specification
            .create_publisher(PublisherQos::default())
            .create_datawriter(&topic, DataWriterQos::default())
            .expect("a writer");
    let ours = announced_by(&specification, table.topic_complete);
    assert_eq!(minimal_hash(&ours), table.topic_minimal, "received");
}
