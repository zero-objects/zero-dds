// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! A dialect set on a `RuntimeConfig` in code gives what the same dialect
//! gives as a setting (GitHub #79; projector arc 40, K1).
//!
//! The fields that follow `codec_dialect` or `rtps_dialect` where their own
//! setting is not given (`minimal_type_flags_kept`, `hash_id`,
//! `key_must_understand_declared`, `component_hash_without_dheader`,
//! `component_dependents_as_members`, `key_must_understand`,
//! `non_final_writers_offer_xcdr2`, `rtps_behaviour`), and `spdp_period`,
//! which follows `participant_lease_duration`, hold `None` until a setting
//! or the program sets them and are resolved where they are used. The
//! loader resolved them before, so
//! `RuntimeConfig { codec_dialect: Dialect::Cyclone, ..RuntimeConfig::from_standard_paths().unwrap() }`
//! moved only the numbering of union branches
//! (`TypeObjectForm::union_branches_from_zero`, which the form reads from
//! the dialect itself).
//!
//! The settings come from an injected environment
//! (`ConfigSource::from_command_line_with_env`); the process environment is
//! neither read nor changed. `a_struct_update_announces_the_identifiers_of_the_setting`
//! and `set_minimal_type_flags_kept_moves_the_form_of_later_topics` start
//! runtimes on a leased domain.

#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic, missing_docs)]

#[path = "common/mod.rs"]
mod common;

use std::time::Duration;

use common::{DomainLease, ParticipantGuard};
use zerodds_ast_layout::Dialect;
use zerodds_codec::DdsType;
use zerodds_dcps::runtime::{ConfigSource, RuntimeConfig};
use zerodds_dcps::{
    DataWriterQos, DomainParticipantFactory, DomainParticipantQos, PublisherQos, TopicQos,
};
use zerodds_rtps::dialect::{BehaviourTable, RtpsBehaviour, RtpsDialect};
use zerodds_rtps::publication_data::data_representation::{XCDR, XCDR2};
use zerodds_types::assignability::KeyMustUnderstand;
use zerodds_types::from_ast::{HashIdForm, TypeObjectForm};
use zerodds_types::{TypeIdentifier, TypeInformation};

/// Spellings of `wire.codec_dialect`, each a dialect.
const CODEC_DIALECTS: [&str; 10] = [
    "specification",
    "cyclone",
    "cyclone-11.0",
    "ros-cyclone",
    "ros-fastrtps",
    "fastdds",
    "opendds",
    "rti",
    "opensplice",
    "hdds",
];

/// The spellings of `wire.rtps_dialect`, each a dialect.
const RTPS_DIALECTS: [&str; 4] = ["maximally-interoperable", "cyclone", "fastdds", "opendds"];

/// The configuration the settings `vars` give, named by their environment
/// variables (`ZERODDS_CODEC_DIALECT` is `wire.codec_dialect`).
fn loaded(vars: &[(&str, &str)]) -> RuntimeConfig {
    let source =
        ConfigSource::from_command_line_with_env(&zerodds_config::CommandLine::default(), |name| {
            vars.iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_string())
        })
        .expect("a configuration source");
    RuntimeConfig::from_source(&source).expect("valid settings")
}

/// What a configuration resolves to where the runtime uses it.
#[derive(Debug, PartialEq)]
struct Resolved {
    type_object_form: TypeObjectForm,
    minimal_type_flags_kept: bool,
    hash_id: HashIdForm,
    key_must_understand_declared: bool,
    component_hash_without_dheader: bool,
    component_dependents_as_members: bool,
    key_must_understand: KeyMustUnderstand,
    non_final_writers_offer_xcdr2: bool,
    data_representation_offer: Vec<i16>,
    default_behaviour: RtpsBehaviour,
    spdp_period: Duration,
}

fn resolved(config: &RuntimeConfig) -> Resolved {
    Resolved {
        type_object_form: config.type_object_form(),
        minimal_type_flags_kept: config.minimal_type_flags_kept(),
        hash_id: config.hash_id(),
        key_must_understand_declared: config.key_must_understand_declared(),
        component_hash_without_dheader: config.component_hash_without_dheader(),
        component_dependents_as_members: config.component_dependents_as_members(),
        key_must_understand: config.key_must_understand(),
        non_final_writers_offer_xcdr2: config.non_final_writers_offer_xcdr2(),
        data_representation_offer: config.data_representation_offer.clone(),
        default_behaviour: config.rtps_behaviour().default_behaviour(),
        spdp_period: config.spdp_period(),
    }
}

/// (a) `wire.codec_dialect` set on the configuration in code, over the
/// loaded settings (the struct update of the issue) or over
/// `RuntimeConfig::default()`, resolves as the setting does: the form of
/// the `TypeObject`s, each form field, the `key_must_understand` reading,
/// the offer of a non-final writer and the RTPS table. Over the loaded
/// settings the two configurations are the same, field for field.
#[test]
fn github_79_a_codec_dialect_set_in_code_resolves_as_the_setting() {
    for spelling in CODEC_DIALECTS {
        let by_setting = loaded(&[("ZERODDS_CODEC_DIALECT", spelling)]);
        let in_code = RuntimeConfig {
            codec_dialect: by_setting.codec_dialect,
            ..loaded(&[])
        };
        assert_eq!(resolved(&in_code), resolved(&by_setting), "{spelling}");
        assert_eq!(
            format!("{in_code:?}"),
            format!("{by_setting:?}"),
            "{spelling}: every field"
        );
        let over_default = RuntimeConfig {
            codec_dialect: by_setting.codec_dialect,
            ..RuntimeConfig::default()
        };
        assert_eq!(
            resolved(&over_default),
            resolved(&by_setting),
            "{spelling}: over the default"
        );
        // And back: the dialect of no setting over a configuration loaded
        // under this one.
        let back = RuntimeConfig {
            codec_dialect: loaded(&[]).codec_dialect,
            ..by_setting
        };
        assert_eq!(resolved(&back), resolved(&loaded(&[])), "{spelling}: back");
    }

    // The issue's case, spelled out: under `cyclone` the form is `idlc`'s
    // in every field, not only in the numbering of union branches.
    let in_code = RuntimeConfig {
        codec_dialect: Dialect::Cyclone,
        ..loaded(&[])
    };
    assert_eq!(
        in_code.type_object_form(),
        TypeObjectForm::of_dialect(Dialect::Cyclone)
    );
    assert_ne!(in_code.type_object_form(), TypeObjectForm::default());
    assert!(in_code.minimal_type_flags_kept());
    assert_eq!(in_code.hash_id(), HashIdForm::Argument);
    assert!(in_code.key_must_understand_declared());
    assert!(in_code.component_hash_without_dheader());
    assert!(in_code.component_dependents_as_members());
    assert_eq!(
        in_code.key_must_understand(),
        KeyMustUnderstand::ImpliedByKey
    );
    assert!(in_code.non_final_writers_offer_xcdr2());
    assert_eq!(in_code.data_representation_offer, vec![XCDR]);
}

/// (a) `wire.rtps_dialect` set in code (`RuntimeConfig::rtps_dialect`)
/// resolves as the setting does: the RTPS table, the `key_must_understand`
/// reading and the offer of a non-final writer. Together with a codec
/// dialect the two set in code give what the two settings give.
#[test]
fn github_79_an_rtps_dialect_set_in_code_resolves_as_the_setting() {
    for spelling in RTPS_DIALECTS {
        let by_setting = loaded(&[("ZERODDS_RTPS_DIALECT", spelling)]);
        let in_code = RuntimeConfig {
            rtps_dialect: by_setting.rtps_dialect,
            ..loaded(&[])
        };
        assert_eq!(resolved(&in_code), resolved(&by_setting), "{spelling}");
        assert_eq!(
            format!("{in_code:?}"),
            format!("{by_setting:?}"),
            "{spelling}: every field"
        );
        assert_eq!(
            in_code.rtps_behaviour().default_behaviour(),
            by_setting.rtps_dialect.behaviour(),
            "{spelling}: the dialect's table"
        );
        let over_default = RuntimeConfig {
            rtps_dialect: by_setting.rtps_dialect,
            ..RuntimeConfig::default()
        };
        assert_eq!(
            resolved(&over_default),
            resolved(&by_setting),
            "{spelling}: over the default"
        );
    }
    let cyclone = RuntimeConfig {
        rtps_dialect: RtpsDialect::Cyclone,
        ..loaded(&[])
    };
    assert_eq!(
        cyclone.key_must_understand(),
        KeyMustUnderstand::ImpliedByKey
    );
    assert!(cyclone.non_final_writers_offer_xcdr2());
    // `wire.rtps_dialect` names no TypeObject form.
    assert_eq!(cyclone.type_object_form(), TypeObjectForm::default());

    for codec in CODEC_DIALECTS {
        for rtps in RTPS_DIALECTS {
            let settings = [
                ("ZERODDS_CODEC_DIALECT", codec),
                ("ZERODDS_RTPS_DIALECT", rtps),
            ];
            let by_setting = loaded(&settings);
            let in_code = RuntimeConfig {
                codec_dialect: by_setting.codec_dialect,
                rtps_dialect: by_setting.rtps_dialect,
                ..loaded(&[])
            };
            assert_eq!(
                resolved(&in_code),
                resolved(&by_setting),
                "{codec} with {rtps}"
            );
        }
    }
}

/// (a) `spdp_period` without its own setting follows the lease set in code
/// as it follows `discovery.participant_lease_duration_ms`: at most a third
/// of the lease (DDSI-RTPS 2.5 §8.5.3.2), 30 s at most.
#[test]
fn github_79_a_lease_set_in_code_moves_the_spdp_period_as_the_setting() {
    let by_setting = loaded(&[("ZERODDS_PARTICIPANT_LEASE_MS", "10000")]);
    let in_code = RuntimeConfig {
        participant_lease_duration: Duration::from_secs(10),
        ..loaded(&[])
    };
    assert_eq!(in_code.spdp_period(), by_setting.spdp_period());
    assert_eq!(format!("{in_code:?}"), format!("{by_setting:?}"));
    assert!(in_code.spdp_period() * 3 <= in_code.participant_lease_duration);
    assert_eq!(loaded(&[]).spdp_period(), Duration::from_secs(30));
    let over_default = RuntimeConfig {
        participant_lease_duration: Duration::from_secs(10),
        ..RuntimeConfig::default()
    };
    assert_eq!(over_default.spdp_period(), by_setting.spdp_period());
}

/// (c) A field set explicitly wins over both dialects, in code as from its
/// setting, and the dialect still decides the fields left unset.
#[test]
fn github_79_a_field_set_explicitly_wins_over_the_dialect() {
    let cyclone = RuntimeConfig {
        codec_dialect: Dialect::Cyclone,
        rtps_dialect: RtpsDialect::Cyclone,
        ..loaded(&[])
    };
    let set = RuntimeConfig {
        minimal_type_flags_kept: Some(false),
        hash_id: Some(HashIdForm::HashedName),
        key_must_understand_declared: Some(false),
        component_hash_without_dheader: Some(false),
        component_dependents_as_members: Some(false),
        key_must_understand: Some(KeyMustUnderstand::Flagged),
        non_final_writers_offer_xcdr2: Some(false),
        rtps_behaviour: Some(BehaviourTable::new(RtpsDialect::FastDds.behaviour())),
        spdp_period: Some(Duration::from_secs(7)),
        ..cyclone.clone()
    };
    assert!(!set.minimal_type_flags_kept());
    assert_eq!(set.hash_id(), HashIdForm::HashedName);
    assert!(!set.key_must_understand_declared());
    assert!(!set.component_hash_without_dheader());
    assert!(!set.component_dependents_as_members());
    assert_eq!(set.key_must_understand(), KeyMustUnderstand::Flagged);
    assert!(!set.non_final_writers_offer_xcdr2());
    assert_eq!(
        set.rtps_behaviour().default_behaviour(),
        RtpsDialect::FastDds.behaviour()
    );
    assert_eq!(set.spdp_period(), Duration::from_secs(7));
    // The form: the five fields as set, the others the dialect's.
    assert_eq!(
        set.type_object_form(),
        TypeObjectForm {
            minimal_type_flags_kept: false,
            hash_id: HashIdForm::HashedName,
            key_must_understand_declared: false,
            component_hash_without_dheader: false,
            component_dependents_as_members: false,
            ..TypeObjectForm::of_dialect(Dialect::Cyclone)
        }
    );

    // The same values from the settings, under both dialects.
    let by_settings = loaded(&[
        ("ZERODDS_CODEC_DIALECT", "cyclone"),
        ("ZERODDS_RTPS_DIALECT", "cyclone"),
        ("ZERODDS_MINIMAL_TYPE_FLAGS", "masked"),
        ("ZERODDS_HASH_ID", "name"),
        ("ZERODDS_KEY_MUST_UNDERSTAND_WRITTEN", "always"),
        ("ZERODDS_COMPONENT_HASH", "dheader"),
        ("ZERODDS_COMPONENT_DEPENDENTS", "component"),
        ("ZERODDS_KEY_MUST_UNDERSTAND", "flagged"),
        ("ZERODDS_DATA_REPR_OFFER", "XCDR1"),
        ("ZERODDS_SPDP_PERIOD_MS", "7000"),
    ]);
    let without_table = Resolved {
        default_behaviour: RtpsDialect::Cyclone.behaviour(),
        ..resolved(&set)
    };
    assert_eq!(resolved(&by_settings), without_table);
    // A dialect set in code over them moves none of them.
    let moved = RuntimeConfig {
        codec_dialect: loaded(&[]).codec_dialect,
        rtps_dialect: RtpsDialect::default(),
        ..by_settings.clone()
    };
    let unmoved = resolved(&by_settings);
    let after = resolved(&moved);
    assert_eq!(
        after.minimal_type_flags_kept,
        unmoved.minimal_type_flags_kept
    );
    assert_eq!(after.hash_id, unmoved.hash_id);
    assert_eq!(
        after.key_must_understand_declared,
        unmoved.key_must_understand_declared
    );
    assert_eq!(
        after.component_hash_without_dheader,
        unmoved.component_hash_without_dheader
    );
    assert_eq!(
        after.component_dependents_as_members,
        unmoved.component_dependents_as_members
    );
    assert_eq!(after.key_must_understand, unmoved.key_must_understand);
    assert_eq!(
        after.non_final_writers_offer_xcdr2,
        unmoved.non_final_writers_offer_xcdr2
    );
    assert_eq!(after.spdp_period, unmoved.spdp_period);

    // One field set, the others from the dialect.
    let one = RuntimeConfig {
        minimal_type_flags_kept: Some(false),
        ..cyclone.clone()
    };
    assert_eq!(
        one.type_object_form(),
        cyclone
            .type_object_form()
            .with_minimal_type_flags_kept(false)
    );
    assert_eq!(one.key_must_understand(), KeyMustUnderstand::ImpliedByKey);
}

// --- (b) the identifiers a participant announces --------------------------

/// `@final @nested struct Position { long x; long y; };`
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "gh79::Position", extensibility = "final", nested)]
struct Position {
    x: i32,
    y: i32,
}

/// `@final @nested struct Colour { octet red; octet green; octet blue; };`
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "gh79::Colour", extensibility = "final", nested)]
struct Colour {
    red: u8,
    green: u8,
    blue: u8,
}

/// `@final struct Shape { @key string id; Position position; Colour colour; };`
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "gh79::Shape", extensibility = "final")]
struct Shape {
    #[dds(key)]
    id: String,
    position: Position,
    colour: Colour,
}

/// `@appendable struct Note { @key string id; string text; };`, whose
/// writer's offer the dialect moves.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "gh79::Note", extensibility = "appendable")]
struct Note {
    #[dds(key)]
    id: String,
    text: String,
}

/// What a participant of a configuration announces and resolves.
#[derive(Debug, PartialEq)]
struct Announced {
    form: TypeObjectForm,
    /// The COMPLETE identifier of `Shape` in the participant's form.
    complete: TypeIdentifier,
    /// The TypeInformation of `Shape` as the participant's TypeLookup
    /// registry holds it once a writer exists: what it announces in
    /// PID_TYPE_INFORMATION.
    information: TypeInformation,
    key_must_understand: KeyMustUnderstand,
    /// The first element of the offer of a writer of `Note`.
    note_offer: Option<i16>,
    /// Whether the registry projects the MINIMAL objects with the type
    /// flags kept.
    registry_flags_kept: bool,
    /// The MINIMAL identifier the registry projects `Shape`'s COMPLETE
    /// object to.
    registry_minimal: TypeIdentifier,
}

fn announced(lease: &DomainLease, config: RuntimeConfig) -> Announced {
    announced_after(lease, config, |_| {})
}

/// [`announced`], with `before` called on the participant before its
/// topics are created.
fn announced_after(
    lease: &DomainLease,
    config: RuntimeConfig,
    before: impl FnOnce(&zerodds_dcps::DomainParticipant),
) -> Announced {
    let participant = ParticipantGuard::new(
        DomainParticipantFactory::instance()
            .create_participant_with_config(lease.id(), DomainParticipantQos::default(), config)
            .expect("a participant"),
    );
    before(&participant);
    let publisher = participant.create_publisher(PublisherQos::default());
    let shapes = participant
        .create_topic::<Shape>("Gh79Shape", TopicQos::default())
        .expect("a topic of Shape");
    let _shape_writer = publisher
        .create_datawriter::<Shape>(&shapes, DataWriterQos::default())
        .expect("a writer of Shape");
    let notes = participant
        .create_topic::<Note>("Gh79Note", TopicQos::default())
        .expect("a topic of Note");
    let note_writer = publisher
        .create_datawriter::<Note>(&notes, DataWriterQos::default())
        .expect("a writer of Note");
    let form = participant.type_object_form();
    let complete = <Shape as zerodds_dcps::DdsType>::type_identifier_in(form);
    let TypeIdentifier::EquivalenceHashComplete(hash) = &complete else {
        panic!("not a COMPLETE hash: {complete:?}");
    };
    let runtime = participant.runtime().expect("a runtime");
    let (information, registry_flags_kept, registry_minimal) = {
        let server = runtime.type_lookup_server.lock().expect("the registry");
        let topic = server
            .registry
            .get_complete(hash)
            .expect("the topic type is registered")
            .clone();
        (
            TypeInformation::from_registry(&topic, &server.registry).expect("a TypeInformation"),
            server.registry.minimal_type_flags_kept(),
            TypeIdentifier::EquivalenceHashMinimal(
                server
                    .registry
                    .minimal_hash_of_complete(hash)
                    .expect("the topic type projects"),
            ),
        )
    };
    let (writer_runtime, eid) = note_writer.runtime_handle().expect("a live writer");
    Announced {
        form,
        complete: complete.clone(),
        information,
        key_must_understand: runtime.config.key_must_understand(),
        note_offer: writer_runtime.user_writer_offer_first(eid),
        registry_flags_kept,
        registry_minimal,
    }
}

fn minimal(information: &TypeInformation) -> &TypeIdentifier {
    &information.minimal.typeid_with_size.type_id
}

/// (b) A participant built from the struct update of the issue announces
/// for a `derive(DdsType)` topic type with a `@key string` and two `@final
/// @nested` members the MINIMAL and COMPLETE identifiers of a participant
/// of `ZERODDS_CODEC_DIALECT=cyclone`, resolves `key_must_understand` and
/// the offer of a writer of an `@appendable` type as it does, and announces
/// other identifiers than a participant of the specification's form.
#[test]
fn github_79_a_struct_update_announces_the_identifiers_of_the_setting() {
    let lease = common::lease_domain();
    let by_setting = announced(&lease, loaded(&[("ZERODDS_CODEC_DIALECT", "cyclone")]));
    let in_code = announced(
        &lease,
        RuntimeConfig {
            codec_dialect: Dialect::Cyclone,
            ..loaded(&[])
        },
    );
    let over_default = announced(
        &lease,
        RuntimeConfig {
            codec_dialect: Dialect::Cyclone,
            ..RuntimeConfig::default()
        },
    );
    let specification = announced(&lease, loaded(&[]));

    assert_eq!(in_code, by_setting, "over the loaded settings");
    assert_eq!(over_default, by_setting, "over the default");
    assert_eq!(
        by_setting.key_must_understand,
        KeyMustUnderstand::ImpliedByKey
    );
    assert_eq!(by_setting.note_offer, Some(XCDR2));

    // The case discriminates: the specification's form gives other
    // identifiers for this type, MINIMAL (IS_NESTED kept) and COMPLETE (the
    // key member's flags), and the clause's offer.
    assert_ne!(
        minimal(&by_setting.information),
        minimal(&specification.information),
        "MINIMAL"
    );
    assert_ne!(by_setting.complete, specification.complete, "COMPLETE");
    assert_eq!(
        specification.key_must_understand,
        KeyMustUnderstand::Flagged
    );
    assert_eq!(specification.note_offer, Some(XCDR));
}

/// `DomainParticipant::set_minimal_type_flags_kept` before a topic is
/// created gives the topic what the configuration gives it: the
/// participant's form (`DomainParticipant::type_object_form`), the
/// registry's projection and the TypeInformation of a participant
/// configured with the value, both ways. `set_minimal_type_object_camp`
/// moves the form's camp with the registry's.
#[test]
fn github_79_set_minimal_type_flags_kept_moves_the_form_of_later_topics() {
    let lease = common::lease_domain();

    // Masked by the configuration, kept by the call.
    let configured = announced(
        &lease,
        RuntimeConfig {
            minimal_type_flags_kept: Some(true),
            ..loaded(&[])
        },
    );
    let called = announced_after(&lease, loaded(&[]), |participant| {
        participant
            .set_minimal_type_flags_kept(true)
            .expect("the call");
    });
    assert!(called.form.minimal_type_flags_kept, "the form");
    assert!(called.registry_flags_kept, "the registry");
    assert_eq!(minimal(&called.information), &called.registry_minimal);
    assert_eq!(
        called, configured,
        "kept by the call and by the configuration"
    );
    let uncalled = announced(&lease, loaded(&[]));
    assert_ne!(
        minimal(&called.information),
        minimal(&uncalled.information),
        "the call moves the MINIMAL identifier of a type with @nested members"
    );

    // Kept by the cyclone dialect, masked by the call.
    let configured = announced(
        &lease,
        RuntimeConfig {
            codec_dialect: Dialect::Cyclone,
            minimal_type_flags_kept: Some(false),
            ..loaded(&[])
        },
    );
    let called = announced_after(
        &lease,
        RuntimeConfig {
            codec_dialect: Dialect::Cyclone,
            ..loaded(&[])
        },
        |participant| {
            participant
                .set_minimal_type_flags_kept(false)
                .expect("the call");
        },
    );
    assert!(!called.form.minimal_type_flags_kept, "the form");
    assert!(!called.registry_flags_kept, "the registry");
    assert_eq!(minimal(&called.information), &called.registry_minimal);
    assert_eq!(
        called, configured,
        "masked by the call and by the configuration"
    );

    // The camp: the form carries the trailing octet the registry hashes
    // with; the COMPLETE identity does not change.
    let camp = announced_after(&lease, loaded(&[]), |participant| {
        participant
            .set_minimal_type_object_camp(true)
            .expect("the call");
    });
    assert!(camp.form.minimal_member_trailing_octet, "the form");
    assert_eq!(minimal(&camp.information), &camp.registry_minimal);
    assert_eq!(camp.complete, uncalled.complete);
    assert_ne!(
        minimal(&camp.information),
        minimal(&uncalled.information),
        "the camp moves the MINIMAL identifier"
    );
}

/// GitHub #79, Carlo's follow-up: the two dialects of `RuntimeConfig` are
/// named through `zerodds_dcps::runtime`, so a configuration set in code
/// needs neither `zerodds-ast-layout` nor `zerodds-rtps` in the manifest.
/// `CodecDialect` is `zerodds_ast_layout::Dialect` and `RtpsDialect` is
/// `zerodds_rtps::dialect::RtpsDialect`, not types of their own.
#[test]
fn github_79_the_dialects_are_named_through_zerodds_dcps() {
    use zerodds_dcps::runtime::{CodecDialect, RtpsDialect as DcpsRtpsDialect};
    let config = RuntimeConfig {
        codec_dialect: CodecDialect::Cyclone,
        rtps_dialect: DcpsRtpsDialect::Cyclone,
        ..RuntimeConfig::default()
    };
    let same_codec: Dialect = config.codec_dialect;
    let same_rtps: RtpsDialect = config.rtps_dialect;
    assert_eq!(same_codec, Dialect::Cyclone);
    assert_eq!(same_rtps, RtpsDialect::Cyclone);
}
