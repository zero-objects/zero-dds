// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors

//! The setting `dcps.endpoint_qos_from_topic` (env
//! `ZERODDS_ENDPOINT_QOS_FROM_TOPIC`, `RuntimeConfig::endpoint_qos_from_topic`,
//! GitHub #75).
//!
//! DDS 1.4 §2.2.2.4.1.5 and §2.2.2.5.2.5: with `DATAWRITER_QOS_DEFAULT` /
//! `DATAREADER_QOS_DEFAULT` an endpoint gets the default QoS of its
//! Publisher or Subscriber, with `DATAWRITER_QOS_USE_TOPIC_QOS` /
//! `DATAREADER_QOS_USE_TOPIC_QOS` that QoS with the Topic QoS copied over
//! it. A DEADLINE set on the topic alone therefore does not reach the
//! writer (GitHub #71). The setting makes `*_QOS_DEFAULT` take the Topic
//! QoS as `*_QOS_USE_TOPIC_QOS` does; without it nothing changes, and a QoS
//! value handed to the call, `DataWriterQos::default()` included, is taken
//! as it is under both.
//!
//! The setting belongs to the runtime, so the participants here have one,
//! read from the settings as a deployment gives them. Every test starts a
//! runtime; none is for the macOS selection of `ci/platform_jobs.py`.

#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic, missing_docs)]

#[path = "common/mod.rs"]
mod common;

use common::{DomainLease, ParticipantGuard};
use zerodds_dcps::qos::{
    DeadlineQosPolicy, DurabilityKind, LifespanQosPolicy, OwnershipStrengthQosPolicy,
};
use zerodds_dcps::runtime::{ConfigSource, RuntimeConfig};
use zerodds_dcps::{
    DATAREADER_QOS_DEFAULT, DATAREADER_QOS_USE_TOPIC_QOS, DATAWRITER_QOS_DEFAULT,
    DATAWRITER_QOS_USE_TOPIC_QOS, DataReaderQos, DataWriterQos, DomainParticipantFactory,
    DomainParticipantQos, Entity, PublisherQos, RawBytes, SubscriberQos, TopicQos,
};
use zerodds_qos::Duration;

/// Settings by the name of their environment variable.
type Settings<'a> = &'a [(&'a str, &'a str)];

/// No setting: the specification's `*_QOS_DEFAULT`.
const DEFAULTS: Settings<'static> = &[];

/// The setting on, in both spellings of a boolean.
const FROM_TOPIC: [Settings<'static>; 2] = [
    &[("ZERODDS_ENDPOINT_QOS_FROM_TOPIC", "1")],
    &[("ZERODDS_ENDPOINT_QOS_FROM_TOPIC", "true")],
];

/// The configuration `settings` give, with the periods and the multicast
/// group of `common::isolated_cfg`.
fn configured(settings: Settings<'_>) -> RuntimeConfig {
    let isolated = common::isolated_cfg();
    let source =
        ConfigSource::from_command_line_with_env(&zerodds_config::CommandLine::default(), |name| {
            settings
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_string())
        })
        .expect("source");
    RuntimeConfig {
        tick_period: isolated.tick_period,
        spdp_period: isolated.spdp_period,
        nack_response_delay: isolated.nack_response_delay,
        reader_heartbeat_response_delay: isolated.reader_heartbeat_response_delay,
        spdp_multicast_group: isolated.spdp_multicast_group,
        ..RuntimeConfig::from_source(&source).expect("valid settings")
    }
}

/// A participant with a runtime of `settings`.
fn participant(lease: &DomainLease, settings: Settings<'_>) -> ParticipantGuard {
    ParticipantGuard::new(
        DomainParticipantFactory::instance()
            .create_participant_with_config(
                lease.id(),
                DomainParticipantQos::default(),
                configured(settings),
            )
            .expect("participant"),
    )
}

/// DEADLINE 3 s, as in GitHub #71.
fn three_seconds() -> DeadlineQosPolicy {
    DeadlineQosPolicy {
        period: Duration::from_secs(3),
    }
}

/// A Topic QoS with policies a writer and a reader both carry, set away
/// from their defaults: DEADLINE 3 s, LIFESPAN 5 s, DURABILITY
/// TRANSIENT_LOCAL.
fn topic_qos() -> TopicQos {
    let mut qos = TopicQos {
        deadline: three_seconds(),
        lifespan: LifespanQosPolicy {
            duration: Duration::from_secs(5),
        },
        ..TopicQos::default()
    };
    qos.durability.kind = DurabilityKind::TransientLocal;
    qos
}

#[test]
fn the_setting_is_off_by_default() {
    assert!(!RuntimeConfig::default().endpoint_qos_from_topic);
    assert!(!configured(DEFAULTS).endpoint_qos_from_topic);
    for settings in FROM_TOPIC {
        assert!(configured(settings).endpoint_qos_from_topic, "{settings:?}");
    }
    assert!(
        !configured(&[("ZERODDS_ENDPOINT_QOS_FROM_TOPIC", "0")]).endpoint_qos_from_topic,
        "0 is off"
    );
}

/// Without the setting, DATAWRITER_QOS_DEFAULT is the publisher's default
/// (§2.2.2.4.1.5): the topic's DEADLINE does not reach the writer. With
/// it, the writer gets the publisher's default with the Topic QoS copied
/// over it, as with DATAWRITER_QOS_USE_TOPIC_QOS: a writer-only policy of
/// the default stays, the policies the topic carries come from the topic.
#[test]
fn a_writer_created_with_datawriter_qos_default_takes_the_topic_qos_with_the_setting() {
    for (settings, from_topic) in [
        (DEFAULTS, false),
        (FROM_TOPIC[0], true),
        (FROM_TOPIC[1], true),
    ] {
        let lease = common::lease_domain();
        let p = participant(&lease, settings);
        let topic = p
            .create_topic::<RawBytes>("EndpointQosFromTopicW", topic_qos())
            .expect("topic");
        let publisher = p.create_publisher(PublisherQos::default());
        let default = DataWriterQos {
            ownership_strength: OwnershipStrengthQosPolicy { value: 7 },
            ..DataWriterQos::default()
        };
        publisher
            .set_default_datawriter_qos(default.clone())
            .unwrap();

        let defaulted = publisher
            .create_datawriter(&topic, DATAWRITER_QOS_DEFAULT)
            .expect("writer")
            .get_qos();
        let combined = publisher
            .create_datawriter(&topic, DATAWRITER_QOS_USE_TOPIC_QOS)
            .expect("writer")
            .get_qos();
        assert_eq!(combined.deadline, three_seconds(), "{settings:?}");
        assert_eq!(combined.ownership_strength.value, 7, "{settings:?}");
        if from_topic {
            assert_eq!(defaulted, combined, "{settings:?}");
            assert_eq!(defaulted.lifespan.duration, Duration::from_secs(5));
            assert_eq!(defaulted.durability.kind, DurabilityKind::TransientLocal);
        } else {
            assert_eq!(defaulted, default, "{settings:?}");
            assert_eq!(defaulted.deadline, DataWriterQos::default().deadline);
        }
    }
}

/// A QoS handed to the call as a value is taken as it is, with and without
/// the setting; `DataWriterQos::default()` is such a value.
#[test]
fn a_writer_qos_given_as_a_value_wins_over_the_setting() {
    for settings in [DEFAULTS, FROM_TOPIC[0]] {
        let lease = common::lease_domain();
        let p = participant(&lease, settings);
        let topic = p
            .create_topic::<RawBytes>("EndpointQosFromTopicValue", topic_qos())
            .expect("topic");
        let publisher = p.create_publisher(PublisherQos::default());
        let writer = publisher
            .create_datawriter(&topic, DataWriterQos::default())
            .expect("writer");
        assert_eq!(writer.get_qos(), DataWriterQos::default(), "{settings:?}");

        let subscriber = p.create_subscriber(SubscriberQos::default());
        let reader = subscriber
            .create_datareader(&topic, DataReaderQos::default())
            .expect("reader");
        assert_eq!(reader.get_qos(), DataReaderQos::default(), "{settings:?}");
    }
}

/// The reader half, also on a ContentFilteredTopic, whose Topic is the
/// related one (§2.2.2.5.2.5).
#[test]
fn a_reader_created_with_datareader_qos_default_takes_the_topic_qos_with_the_setting() {
    for (settings, from_topic) in [(DEFAULTS, false), (FROM_TOPIC[0], true)] {
        let lease = common::lease_domain();
        let p = participant(&lease, settings);
        let topic = p
            .create_topic::<RawBytes>("EndpointQosFromTopicR", topic_qos())
            .expect("topic");
        let subscriber = p.create_subscriber(SubscriberQos::default());

        let defaulted = subscriber
            .create_datareader(&topic, DATAREADER_QOS_DEFAULT)
            .expect("reader")
            .get_qos();
        let combined = subscriber
            .create_datareader(&topic, DATAREADER_QOS_USE_TOPIC_QOS)
            .expect("reader")
            .get_qos();
        assert_eq!(combined.deadline, three_seconds(), "{settings:?}");
        assert_eq!(combined.durability.kind, DurabilityKind::TransientLocal);

        let cft = p
            .create_contentfilteredtopic::<RawBytes>(
                "EndpointQosFromTopicCft",
                &topic,
                "x = 1",
                Vec::new(),
            )
            .expect("content-filtered topic");
        let filtered = subscriber
            .create_datareader_with_cft(&cft, DATAREADER_QOS_DEFAULT)
            .expect("filtered reader")
            .get_qos();

        if from_topic {
            assert_eq!(defaulted, combined, "{settings:?}");
            assert_eq!(filtered, combined, "{settings:?}");
        } else {
            assert_eq!(defaulted, DataReaderQos::default(), "{settings:?}");
            assert_eq!(filtered, DataReaderQos::default(), "{settings:?}");
        }
    }
}
