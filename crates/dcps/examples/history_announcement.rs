//! history_announcement — the ZeroDDS side of the live check of GitHub #87:
//! a DataWriter and a DataReader whose HISTORY KEEP_ALL comes from the Topic
//! (`DATAWRITER_QOS_USE_TOPIC_QOS`, `DATAREADER_QOS_USE_TOPIC_QOS`), and a
//! DataWriter and a DataReader at the default KEEP_LAST 1, kept alive so that
//! a peer can read their SEDP announcements.
//!
//! # Usage
//!
//! ```text
//! cargo run -p zerodds-dcps --example history_announcement -- <domain> <seconds>
//! ```
//!
//! Topics: `Issue87KeepAll` (RELIABLE, max_blocking_time 100 ms, KEEP_ALL with
//! depth -1, as in the issue), `Issue87Default` (the Topic QoS default) and
//! `Issue87Limits` (RELIABLE, max_blocking_time 250 ms, KEEP_LAST 5,
//! RESOURCE_LIMITS 100 / 10 / 20: the policies the announcement carried at
//! their default before projector arc 36), all of type `RawBytes`. The
//! program prints, per endpoint, the HISTORY, RELIABILITY and RESOURCE_LIMITS
//! of its QoS and those its SEDP announcement carries, then waits `<seconds>`
//! (default 30) and exits. The Cyclone side is
//! `tools/interop-live-peers/gh87_endpoint_history.py`.

#![allow(clippy::print_stdout, clippy::print_stderr)]

use std::thread;
use std::time::Duration;

use zerodds_dcps::{
    DATAREADER_QOS_USE_TOPIC_QOS, DATAWRITER_QOS_USE_TOPIC_QOS, DomainParticipantFactory,
    DomainParticipantQos, PublisherQos, RawBytes, SubscriberQos, TopicQos,
};
use zerodds_qos::{
    HistoryKind, HistoryQosPolicy, ReliabilityKind, ReliabilityQosPolicy, ResourceLimitsQosPolicy,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let domain: i32 = args.next().map_or(Ok(0), |a| a.parse())?;
    let seconds: u64 = args.next().map_or(Ok(30), |a| a.parse())?;

    let participant = DomainParticipantFactory::instance()
        .create_participant(domain, DomainParticipantQos::default())?;
    let keep_all = participant.create_topic::<RawBytes>(
        "Issue87KeepAll",
        TopicQos {
            reliability: ReliabilityQosPolicy {
                kind: ReliabilityKind::Reliable,
                max_blocking_time: zerodds_qos::Duration::from_millis(100),
            },
            history: HistoryQosPolicy {
                kind: HistoryKind::KeepAll,
                depth: -1,
            },
            ..TopicQos::default()
        },
    )?;
    let default = participant.create_topic::<RawBytes>("Issue87Default", TopicQos::default())?;
    let limits = participant.create_topic::<RawBytes>(
        "Issue87Limits",
        TopicQos {
            reliability: ReliabilityQosPolicy {
                kind: ReliabilityKind::Reliable,
                max_blocking_time: zerodds_qos::Duration::from_millis(250),
            },
            history: HistoryQosPolicy {
                kind: HistoryKind::KeepLast,
                depth: 5,
            },
            resource_limits: ResourceLimitsQosPolicy {
                max_samples: 100,
                max_instances: 10,
                max_samples_per_instance: 20,
            },
            ..TopicQos::default()
        },
    )?;
    let publisher = participant.create_publisher(PublisherQos::default());
    let subscriber = participant.create_subscriber(SubscriberQos::default());

    let mut writers = Vec::new();
    let mut readers = Vec::new();
    for topic in [&keep_all, &default, &limits] {
        let writer = publisher.create_datawriter(topic, DATAWRITER_QOS_USE_TOPIC_QOS)?;
        let announced = writer
            .runtime_handle()
            .and_then(|(rt, eid)| rt.latest_announced_publication(eid))
            .map(|p| (p.history, p.reliability, p.resource_limits));
        let qos = writer.qos();
        println!(
            "writer {}: qos {:?}, announced {:?}",
            topic.name(),
            (qos.history, qos.reliability, qos.resource_limits),
            announced
        );
        writers.push(writer);
        let reader = subscriber.create_datareader(topic, DATAREADER_QOS_USE_TOPIC_QOS)?;
        let announced = reader
            .runtime_handle()
            .and_then(|(rt, eid)| rt.latest_announced_subscription(eid))
            .map(|s| (s.history, s.reliability, s.resource_limits));
        let qos = reader.qos();
        println!(
            "reader {}: qos {:?}, announced {:?}",
            topic.name(),
            (qos.history, qos.reliability, qos.resource_limits),
            announced
        );
        readers.push(reader);
    }
    println!("ready; domain {domain}, {seconds} s");
    thread::sleep(Duration::from_secs(seconds));
    drop(writers);
    drop(readers);
    Ok(())
}
