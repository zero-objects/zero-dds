// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors

//! GitHub #87: HISTORY in the SEDP announcement of a DataWriter and a
//! DataReader.
//!
//! A reliable writer at HISTORY KEEP_ALL, set on the Topic and taken with
//! `DATAWRITER_QOS_USE_TOPIC_QOS`, showed up in Cyclone DDS Insight as
//! KEEP_LAST 1. DDS 1.4 §2.2.5's `PublicationBuiltinTopicData` and
//! `SubscriptionBuiltinTopicData` have no HISTORY member and DDSI-RTPS 2.5
//! Table 9.19 maps `PID_HISTORY` (0x0040) to the topic alone, so the
//! endpoint announcements carried none; Cyclone DDS 11.1.0 reads the
//! parameter on an endpoint announcement and takes KEEP_LAST 1 where it is
//! absent (`ddsi_handle_sedp_alive_endpoint` merges
//! `ddsi_default_qos_writer` / `ddsi_default_qos_reader`). The endpoints
//! now announce `PID_HISTORY` when it is not KEEP_LAST 1 and, at KEEP_LAST
//! 1, none, as before.
//!
//! Each test starts a runtime; none needs a peer, because the runtime keeps
//! the announcement it sent (`latest_announced_publication`,
//! `latest_announced_subscription`).

#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic, missing_docs)]

#[path = "common/mod.rs"]
mod common;

use common::{DomainLease, ParticipantGuard};
use zerodds_dcps::{
    DATAREADER_QOS_USE_TOPIC_QOS, DATAWRITER_QOS_USE_TOPIC_QOS, DataReaderQos, DataWriterQos,
    DomainParticipantFactory, DomainParticipantQos, PublisherQos, RawBytes, SubscriberQos,
    TopicQos,
};
use zerodds_qos::{Duration, HistoryKind, HistoryQosPolicy, ReliabilityKind, ReliabilityQosPolicy};
use zerodds_rtps::parameter_list::{ParameterList, pid};

fn participant(lease: &DomainLease) -> ParticipantGuard {
    ParticipantGuard::new(
        DomainParticipantFactory::instance()
            .create_participant_with_config(
                lease.id(),
                DomainParticipantQos::default(),
                common::isolated_cfg(),
            )
            .expect("participant"),
    )
}

/// The value of the one `PID_HISTORY` in a `PL_CDR_LE` announcement;
/// `None` without one.
fn history_param(payload: &[u8]) -> Option<Vec<u8>> {
    assert_eq!(&payload[..2], &[0x00, 0x03], "PL_CDR_LE");
    let list = ParameterList::from_bytes(&payload[4..], true).expect("parameter list");
    let values: Vec<Vec<u8>> = list
        .parameters
        .iter()
        .filter(|p| p.id == pid::HISTORY)
        .map(|p| p.value.to_vec())
        .collect();
    assert!(values.len() <= 1, "PID_HISTORY more than once");
    values.into_iter().next()
}

const KEEP_ALL: HistoryQosPolicy = HistoryQosPolicy {
    kind: HistoryKind::KeepAll,
    depth: -1,
};

/// The Topic QoS of the issue: RELIABLE with 100 ms, KEEP_ALL with depth -1.
fn issue_topic_qos() -> TopicQos {
    TopicQos {
        reliability: ReliabilityQosPolicy {
            kind: ReliabilityKind::Reliable,
            max_blocking_time: Duration::from_millis(100),
        },
        history: KEEP_ALL,
        ..TopicQos::default()
    }
}

/// The issue's program: the writer's QoS is the Topic's HISTORY, and its
/// SEDP publication carries `PID_HISTORY` = `01 00 00 00 ff ff ff ff`
/// (KEEP_ALL, depth -1, little-endian). The same for a reader created
/// with `DATAREADER_QOS_USE_TOPIC_QOS` and its subscription.
#[test]
fn issue87_a_keep_all_topic_qos_reaches_the_sedp_announcements() {
    let lease = common::lease_domain();
    let p = participant(&lease);
    let topic = p
        .create_topic::<RawBytes>("Issue87KeepAll", issue_topic_qos())
        .expect("topic");

    let writer = p
        .create_publisher(PublisherQos::default())
        .create_datawriter(&topic, DATAWRITER_QOS_USE_TOPIC_QOS)
        .expect("writer");
    assert_eq!(writer.qos().history, KEEP_ALL);
    let (rt, eid) = writer.runtime_handle().expect("live writer");
    let publication = rt.latest_announced_publication(eid).expect("announced");
    assert_eq!(publication.history, KEEP_ALL);
    assert_eq!(
        history_param(&publication.to_pl_cdr_le().unwrap()),
        Some(vec![0x01, 0, 0, 0, 0xff, 0xff, 0xff, 0xff])
    );

    let reader = p
        .create_subscriber(SubscriberQos::default())
        .create_datareader(&topic, DATAREADER_QOS_USE_TOPIC_QOS)
        .expect("reader");
    assert_eq!(reader.qos().history, KEEP_ALL);
    let (rt, eid) = reader.runtime_handle().expect("live reader");
    let subscription = rt.latest_announced_subscription(eid).expect("announced");
    assert_eq!(subscription.history, KEEP_ALL);
    assert_eq!(
        history_param(&subscription.to_pl_cdr_le().unwrap()),
        Some(vec![0x01, 0, 0, 0, 0xff, 0xff, 0xff, 0xff])
    );
}

/// At the default KEEP_LAST 1 the announcements carry no `PID_HISTORY`,
/// as before; a KEEP_LAST depth set on the endpoint itself is announced.
#[test]
fn issue87_keep_last_1_is_left_out_and_another_depth_is_announced() {
    let lease = common::lease_domain();
    let p = participant(&lease);
    let topic = p
        .create_topic::<RawBytes>("Issue87KeepLast", TopicQos::default())
        .expect("topic");
    let publisher = p.create_publisher(PublisherQos::default());
    let subscriber = p.create_subscriber(SubscriberQos::default());

    let writer = publisher
        .create_datawriter(&topic, DataWriterQos::default())
        .expect("writer");
    let (rt, eid) = writer.runtime_handle().expect("live writer");
    let publication = rt.latest_announced_publication(eid).expect("announced");
    assert_eq!(publication.history, HistoryQosPolicy::default());
    assert_eq!(history_param(&publication.to_pl_cdr_le().unwrap()), None);

    let reader = subscriber
        .create_datareader(&topic, DataReaderQos::default())
        .expect("reader");
    let (rt, eid) = reader.runtime_handle().expect("live reader");
    let subscription = rt.latest_announced_subscription(eid).expect("announced");
    assert_eq!(history_param(&subscription.to_pl_cdr_le().unwrap()), None);

    let keep_last_8 = HistoryQosPolicy {
        kind: HistoryKind::KeepLast,
        depth: 8,
    };
    let writer = publisher
        .create_datawriter(
            &topic,
            DataWriterQos {
                history: keep_last_8,
                ..DataWriterQos::default()
            },
        )
        .expect("writer");
    let (rt, eid) = writer.runtime_handle().expect("live writer");
    let publication = rt.latest_announced_publication(eid).expect("announced");
    assert_eq!(
        history_param(&publication.to_pl_cdr_le().unwrap()),
        Some(vec![0, 0, 0, 0, 8, 0, 0, 0])
    );
    let reader = subscriber
        .create_datareader(
            &topic,
            DataReaderQos {
                history: keep_last_8,
                ..DataReaderQos::default()
            },
        )
        .expect("reader");
    let (rt, eid) = reader.runtime_handle().expect("live reader");
    let subscription = rt.latest_announced_subscription(eid).expect("announced");
    assert_eq!(subscription.history, keep_last_8);
}
