// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors

//! The QoS arguments of the async factory, participant, publisher and
//! subscriber are those of the sync API (zerodds-async-1.0 "Goals":
//! "identical QoS semantics"; GitHub #75, comment of 2026-12-05, and PR #78).
//!
//! `AsyncPublisher::create_datawriter` and the reader creations of
//! `AsyncSubscriber` took a `DataWriterQos` / `DataReaderQos` value, and a
//! value is taken as it is: neither `*_QOS_USE_TOPIC_QOS` nor
//! `dcps.endpoint_qos_from_topic` reached an async endpoint. They take
//! `impl Into<EndpointQosArg<…>>` now, the participant and factory
//! `impl Into<QosArg<…>>`, as their sync counterparts do, and the crate
//! re-exports the argument types and the constants of DDS 1.4 §2.3.3.
//!
//! `AsyncSubscriber::create_datareader_cft` is
//! `Subscriber::create_datareader_with_cft`: the reader holds its
//! ContentFilteredTopic (§2.2.2.2.1.8) and announces the filter in SEDP;
//! the announcement is covered by the sync tests of that call
//! (`crates/dcps/tests/writer_side_content_filter.rs`), the hold here.

#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic, missing_docs)]

use zerodds_dcps::RawBytes;
use zerodds_dcps::qos::{
    DeadlineQosPolicy, DurabilityKind, LifespanQosPolicy, OwnershipStrengthQosPolicy,
};
use zerodds_dcps_async::{
    AsyncDomainParticipant, AsyncDomainParticipantFactory, DATAREADER_QOS_DEFAULT,
    DATAREADER_QOS_USE_TOPIC_QOS, DATAWRITER_QOS_DEFAULT, DATAWRITER_QOS_USE_TOPIC_QOS,
    DataReaderQos, DataWriterQos, DdsError, PARTICIPANT_QOS_DEFAULT, PUBLISHER_QOS_DEFAULT,
    RuntimeConfig, SUBSCRIBER_QOS_DEFAULT, TOPIC_QOS_DEFAULT, TopicQos,
};
use zerodds_qos::Duration;
use zerodds_test_domains::DomainLease;

/// An async participant that the factory forgets when the test ends.
struct Participant(AsyncDomainParticipant);

impl Drop for Participant {
    fn drop(&mut self) {
        let p = self.0.as_sync();
        let _ = p.delete_contained_entities();
        let _ = zerodds_dcps::DomainParticipantFactory::instance().delete_participant(p);
    }
}

impl core::ops::Deref for Participant {
    type Target = AsyncDomainParticipant;
    fn deref(&self) -> &AsyncDomainParticipant {
        &self.0
    }
}

/// A live participant on the leased domain, its runtime with
/// `dcps.endpoint_qos_from_topic` as `from_topic`.
fn participant(lease: &DomainLease, from_topic: bool) -> Participant {
    let config = RuntimeConfig {
        endpoint_qos_from_topic: from_topic,
        ..RuntimeConfig::default()
    };
    Participant(
        AsyncDomainParticipantFactory::instance()
            .create_participant_with_config(lease.id(), PARTICIPANT_QOS_DEFAULT, config)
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

/// The constants of §2.3.3 go where the sync API takes them, on an offline
/// participant as well: `*_QOS_USE_TOPIC_QOS` gives an async endpoint the
/// Topic QoS (§2.2.2.4.1.5, §2.2.2.5.2.5).
#[test]
fn async_endpoints_take_the_topic_qos_with_use_topic_qos() {
    let p = Participant(AsyncDomainParticipantFactory::instance().create_participant_offline(0));
    let defaulted = p
        .create_topic::<RawBytes>("AsyncUseTopicQosDefaulted", TOPIC_QOS_DEFAULT)
        .expect("topic with TOPIC_QOS_DEFAULT");
    assert_eq!(defaulted.qos(), TopicQos::default());
    let topic = p
        .create_topic::<RawBytes>("AsyncUseTopicQos", topic_qos())
        .expect("topic");
    let publisher = p.create_publisher(PUBLISHER_QOS_DEFAULT);
    let subscriber = p.create_subscriber(SUBSCRIBER_QOS_DEFAULT);

    let writer = publisher
        .create_datawriter(&topic, DATAWRITER_QOS_USE_TOPIC_QOS)
        .expect("writer");
    assert_eq!(writer.qos().deadline, three_seconds());
    assert_eq!(writer.qos().lifespan.duration, Duration::from_secs(5));
    assert_eq!(writer.qos().durability.kind, DurabilityKind::TransientLocal);

    let reader = subscriber
        .create_datareader(&topic, DATAREADER_QOS_USE_TOPIC_QOS)
        .expect("reader");
    assert_eq!(reader.qos().deadline, three_seconds());
    assert_eq!(reader.qos().durability.kind, DurabilityKind::TransientLocal);

    let filtered = subscriber
        .create_datareader_filtered(&topic, DATAREADER_QOS_USE_TOPIC_QOS, |_: &RawBytes| true)
        .expect("filtered reader");
    assert_eq!(filtered.qos(), reader.qos());

    let writer = publisher
        .create_datawriter(&topic, DATAWRITER_QOS_DEFAULT)
        .expect("writer");
    assert_eq!(
        writer.qos(),
        DataWriterQos::default(),
        "no runtime: the default"
    );
}

/// Without the setting, DATAWRITER_QOS_DEFAULT is the publisher's default;
/// with it, the publisher's default with the Topic QoS copied over it, as
/// with DATAWRITER_QOS_USE_TOPIC_QOS. As `Publisher::create_datawriter`.
#[test]
fn an_async_writer_created_with_datawriter_qos_default_takes_the_topic_qos_with_the_setting() {
    for from_topic in [false, true] {
        let lease = zerodds_test_domains::lease_domain();
        let p = participant(&lease, from_topic);
        let topic = p
            .create_topic::<RawBytes>("AsyncEndpointQosFromTopicW", topic_qos())
            .expect("topic");
        let publisher = p.create_publisher(PUBLISHER_QOS_DEFAULT);
        let default = DataWriterQos {
            ownership_strength: OwnershipStrengthQosPolicy { value: 7 },
            ..DataWriterQos::default()
        };
        publisher
            .as_sync()
            .set_default_datawriter_qos(default.clone())
            .unwrap();

        let defaulted = publisher
            .create_datawriter(&topic, DATAWRITER_QOS_DEFAULT)
            .expect("writer")
            .qos();
        let combined = publisher
            .create_datawriter(&topic, DATAWRITER_QOS_USE_TOPIC_QOS)
            .expect("writer")
            .qos();
        assert_eq!(
            combined.deadline,
            three_seconds(),
            "from_topic {from_topic}"
        );
        assert_eq!(
            combined.ownership_strength.value, 7,
            "from_topic {from_topic}"
        );
        if from_topic {
            assert_eq!(defaulted, combined);
        } else {
            assert_eq!(defaulted, default);
        }
    }
}

/// The reader half: `create_datareader`, `create_datareader_filtered` and
/// `create_datareader_cft`, whose Topic is the related one.
#[test]
fn async_readers_created_with_datareader_qos_default_take_the_topic_qos_with_the_setting() {
    for from_topic in [false, true] {
        let lease = zerodds_test_domains::lease_domain();
        let p = participant(&lease, from_topic);
        let topic = p
            .create_topic::<RawBytes>("AsyncEndpointQosFromTopicR", topic_qos())
            .expect("topic");
        let subscriber = p.create_subscriber(SUBSCRIBER_QOS_DEFAULT);
        let cft = p
            .create_contentfilteredtopic::<RawBytes>(
                "AsyncEndpointQosFromTopicCft",
                &topic,
                "x = 1",
                Vec::new(),
            )
            .expect("content-filtered topic");

        let combined = subscriber
            .create_datareader(&topic, DATAREADER_QOS_USE_TOPIC_QOS)
            .expect("reader")
            .qos();
        assert_eq!(combined.deadline, three_seconds());
        let expected = if from_topic {
            combined
        } else {
            DataReaderQos::default()
        };
        let plain = subscriber
            .create_datareader(&topic, DATAREADER_QOS_DEFAULT)
            .expect("reader")
            .qos();
        let filtered = subscriber
            .create_datareader_filtered(&topic, DATAREADER_QOS_DEFAULT, |_: &RawBytes| true)
            .expect("filtered reader")
            .qos();
        let content_filtered = subscriber
            .create_datareader_cft(&cft, DATAREADER_QOS_DEFAULT)
            .expect("content-filtered reader")
            .qos();
        assert_eq!(plain, expected, "from_topic {from_topic}");
        assert_eq!(filtered, expected, "from_topic {from_topic}");
        assert_eq!(content_filtered, expected, "from_topic {from_topic}");
    }
}

/// A QoS handed to the call as a value is taken as it is, with and without
/// the setting; `DataWriterQos::default()` is such a value.
#[test]
fn an_async_qos_given_as_a_value_wins_over_the_setting() {
    for from_topic in [false, true] {
        let lease = zerodds_test_domains::lease_domain();
        let p = participant(&lease, from_topic);
        let topic = p
            .create_topic::<RawBytes>("AsyncEndpointQosFromTopicValue", topic_qos())
            .expect("topic");
        let writer = p
            .create_publisher(PUBLISHER_QOS_DEFAULT)
            .create_datawriter(&topic, DataWriterQos::default())
            .expect("writer");
        assert_eq!(writer.qos(), DataWriterQos::default());
        let reader = p
            .create_subscriber(SUBSCRIBER_QOS_DEFAULT)
            .create_datareader(&topic, DataReaderQos::default())
            .expect("reader");
        assert_eq!(reader.qos(), DataReaderQos::default());
    }
}

/// A reader of `create_datareader_cft` holds its ContentFilteredTopic:
/// `delete_contentfilteredtopic` refuses while it exists (DDS 1.4
/// §2.2.2.2.1.8), as for a reader of `Subscriber::create_datareader_with_cft`.
/// The earlier async path read the related topic with a filter of its own
/// and held nothing.
#[test]
fn an_async_content_filtered_reader_holds_its_content_filtered_topic() {
    let p = Participant(AsyncDomainParticipantFactory::instance().create_participant_offline(0));
    let topic = p
        .create_topic::<RawBytes>("AsyncCftHold", TopicQos::default())
        .expect("topic");
    let cft = p
        .create_contentfilteredtopic::<RawBytes>(
            "AsyncCftHoldFiltered",
            &topic,
            "x = 1",
            Vec::new(),
        )
        .expect("content-filtered topic");
    let subscriber = p.create_subscriber(SUBSCRIBER_QOS_DEFAULT);
    let reader = subscriber
        .create_datareader_cft(&cft, DATAREADER_QOS_DEFAULT)
        .expect("content-filtered reader");
    assert!(
        matches!(
            p.as_sync().delete_contentfilteredtopic(&cft),
            Err(DdsError::PreconditionNotMet { .. })
        ),
        "a reader on the ContentFilteredTopic exists"
    );
    drop(reader);
}
