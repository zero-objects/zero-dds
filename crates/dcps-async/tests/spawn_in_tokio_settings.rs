// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors

//! `AsyncDomainParticipantFactory::spawn_in_tokio` reads the runtime
//! settings from the standard paths, as
//! `DomainParticipantFactory::create_participant` does
//! (`RuntimeConfig::from_standard_paths`). It built its configuration on
//! `RuntimeConfig::default()`, so that no setting of the deployment reached
//! a participant of the tokio glue: `dcps.endpoint_qos_from_topic` (GitHub
//! #75) among them.
//!
//! The settings come from the environment of the process. The test runs
//! itself once more as a child with `ZERODDS_ENDPOINT_QOS_FROM_TOPIC=1`, so
//! that no other test of this binary sees the variable. A file of the
//! standard paths overrides the environment (`ConfigSource`); on a host
//! whose system configuration sets `dcps.endpoint_qos_from_topic` the
//! variable decides nothing, and the child says so and checks nothing.

#![cfg(feature = "tokio-glue")]
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::print_stdout,
    missing_docs
)]

use std::process::Command;

use zerodds_dcps::RawBytes;
use zerodds_dcps::qos::DeadlineQosPolicy;
use zerodds_dcps_async::{
    AsyncDomainParticipantFactory, DATAWRITER_QOS_DEFAULT, PUBLISHER_QOS_DEFAULT, TopicQos,
};
use zerodds_qos::Duration;

/// Set in the child run.
const CHILD: &str = "ZERODDS_ASYNC_SETTINGS_TEST_CHILD";

const NAME: &str = "spawn_in_tokio_reads_the_settings_of_the_standard_paths";

#[test]
fn spawn_in_tokio_reads_the_settings_of_the_standard_paths() {
    if std::env::var_os(CHILD).is_some() {
        with_the_setting();
        return;
    }
    let output = Command::new(std::env::current_exe().expect("this test binary"))
        .args(["--exact", NAME, "--nocapture", "--test-threads=1"])
        .env(CHILD, "1")
        .env("ZERODDS_ENDPOINT_QOS_FROM_TOPIC", "1")
        .output()
        .expect("the child run");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "child run:\n{stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// In the child: a writer created with DATAWRITER_QOS_DEFAULT on a
/// participant of `spawn_in_tokio` takes the topic's DEADLINE.
fn with_the_setting() {
    let source = zerodds_dcps::runtime::ConfigSource::from_standard_paths()
        .expect("the settings of the standard paths");
    if let Some(value) = source.var("ZERODDS_ENDPOINT_QOS_FROM_TOPIC") {
        println!(
            "a file of the standard paths sets dcps.endpoint_qos_from_topic ({value}); \
             the variable decides nothing here"
        );
        return;
    }
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .expect("tokio runtime");
    let lease = zerodds_test_domains::lease_domain();
    let p = AsyncDomainParticipantFactory::instance()
        .spawn_in_tokio(lease.id(), runtime.handle())
        .expect("spawn_in_tokio participant");
    let deadline = DeadlineQosPolicy {
        period: Duration::from_secs(3),
    };
    let topic = p
        .create_topic::<RawBytes>(
            "SpawnInTokioSettings",
            TopicQos {
                deadline,
                ..TopicQos::default()
            },
        )
        .expect("topic");
    let writer = p
        .create_publisher(PUBLISHER_QOS_DEFAULT)
        .create_datawriter(&topic, DATAWRITER_QOS_DEFAULT)
        .expect("writer");
    assert_eq!(
        writer.qos().deadline,
        deadline,
        "ZERODDS_ENDPOINT_QOS_FROM_TOPIC=1 reaches the participant"
    );
    let sync = p.as_sync();
    let _ = sync.delete_contained_entities();
    let _ = zerodds_dcps::DomainParticipantFactory::instance().delete_participant(sync);
}
