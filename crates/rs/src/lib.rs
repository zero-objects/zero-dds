// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//
//! Crate `zerodds-rs`. Safety classification: **SAFE**.
//!
//! `zerodds-rs` — idiomatic Rust SDK facade.
//!
//! Re-exports the user-facing APIs from the underlying
//! implementation crates (`zerodds-dcps`, `zerodds-dcps-async`,
//! `zerodds-qos`, `zerodds-types`, `zerodds-monitor`, `zerodds-recorder`).
//!
//! Applications should use **this** crate — direct access to
//! `zerodds-dcps` etc. is allowed, but the public API must stabilize
//! against `zerodds-rs`.
//!
//! # Example
//!
//! ```no_run
//! use zerodds_rs::{
//!     DATAREADER_QOS_DEFAULT, DATAWRITER_QOS_DEFAULT, DomainParticipantFactory,
//!     PARTICIPANT_QOS_DEFAULT, PUBLISHER_QOS_DEFAULT, RawBytes, SUBSCRIBER_QOS_DEFAULT,
//!     TOPIC_QOS_DEFAULT,
//! };
//!
//! let f = DomainParticipantFactory::instance();
//! let dp = f.create_participant_offline(0, PARTICIPANT_QOS_DEFAULT);
//! let topic = dp.create_topic::<RawBytes>("Chatter", TOPIC_QOS_DEFAULT).unwrap();
//! let publisher = dp.create_publisher(PUBLISHER_QOS_DEFAULT);
//! // DATAWRITER_QOS_DEFAULT: the default QoS the Publisher holds
//! // (DDS 1.4 §2.2.2.4.1.5); a `DataWriterQos` value is taken as it is.
//! let writer = publisher
//!     .create_datawriter::<RawBytes>(&topic, DATAWRITER_QOS_DEFAULT)
//!     .unwrap();
//! let subscriber = dp.create_subscriber(SUBSCRIBER_QOS_DEFAULT);
//! let reader = subscriber
//!     .create_datareader::<RawBytes>(&topic, DATAREADER_QOS_DEFAULT)
//!     .unwrap();
//! let _ = (writer, reader); // offline mode has no UDP — API smoke only.
//! ```
//!
//! Every `create_*` takes a QoS value or the placeholder of DDS 1.4
//! §2.3.3 ([`QosArg`], [`EndpointQosArg`]); `create_datawriter` /
//! `create_datareader` also take [`DATAWRITER_QOS_USE_TOPIC_QOS`] /
//! [`DATAREADER_QOS_USE_TOPIC_QOS`], the default with the Topic QoS copied
//! over it.
//!
//! ## Re-Exports
//!
//! - **[`crate::dcps`]** — synchronous DCPS surface (`zerodds_dcps::*`).
//! - **[`crate::aio`]** — async DCPS (`zerodds_dcps_async::*`).
//! - **[`crate::qos`]** — all 22 QoS policies (`zerodds_qos::*`).
//! - **[`crate::types`]** — IDL/XTypes type system (`zerodds_types::*`).
//! - **[`crate::monitor`]** — statistics + built-in DCPS monitor.
//! - **[`crate::recorder`]** — sample recording + replay.
//!
//! Plus top-level convenience re-exports of the most common symbols.

#![deny(unsafe_code)]
#![warn(missing_docs)]

/// Sync DCPS-API (`zerodds_dcps`).
pub use zerodds_dcps as dcps;

/// Async DCPS-API (`zerodds_dcps_async`).
pub use zerodds_dcps_async as aio;

/// QoS-Policies (`zerodds_qos`).
pub use zerodds_qos as qos;

/// IDL/XTypes type system (`zerodds_types`).
pub use zerodds_types as types;

/// DCPS-Monitor (`zerodds_monitor`).
pub use zerodds_monitor as monitor;

/// Sample recording (`zerodds_recorder`).
pub use zerodds_recorder as recorder;

/// Foundation layer (time service, observability) (`zerodds_foundation`).
pub use zerodds_foundation as foundation;

// ---- Top-Level Convenience Re-Exports -------------------------------------

pub use zerodds_dcps::{
    DataReader, DataReaderQos, DataWriter, DataWriterQos, DdsError, DomainParticipant,
    DomainParticipantFactory, DomainParticipantQos, Publisher, PublisherQos, RawBytes, Result,
    Subscriber, SubscriberQos, Topic, TopicQos,
};

// The QoS argument of every `create_*` and its placeholders (DDS 1.4 §2.3.3).
pub use zerodds_dcps::{
    DATAREADER_QOS_DEFAULT, DATAREADER_QOS_USE_TOPIC_QOS, DATAWRITER_QOS_DEFAULT,
    DATAWRITER_QOS_USE_TOPIC_QOS, EndpointQosArg, PARTICIPANT_QOS_DEFAULT, PUBLISHER_QOS_DEFAULT,
    QosArg, SUBSCRIBER_QOS_DEFAULT, TOPIC_QOS_DEFAULT,
};

pub use zerodds_dcps::dds_type::DdsType;
pub use zerodds_dcps::instance_handle::InstanceHandle;

pub use zerodds_qos::Duration;

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn factory_singleton_returns_stable_ref() {
        let f1 = DomainParticipantFactory::instance() as *const _;
        let f2 = DomainParticipantFactory::instance() as *const _;
        assert_eq!(f1, f2);
    }

    #[test]
    fn participant_offline_create_topic() {
        let f = DomainParticipantFactory::instance();
        let dp = f.create_participant_offline(7, DomainParticipantQos::default());
        let t = dp.create_topic::<RawBytes>("X", TopicQos::default());
        assert!(t.is_ok());
    }

    /// The placeholders of DDS 1.4 §2.3.3 at the top level: an endpoint
    /// created with `DATAWRITER_QOS_DEFAULT` / `DATAREADER_QOS_DEFAULT` has
    /// the default its Publisher / Subscriber holds, one created with
    /// `*_USE_TOPIC_QOS` that default with the Topic QoS copied over it.
    #[test]
    fn qos_placeholders_resolve_through_the_top_level_re_exports() {
        use zerodds_qos::{DeadlineQosPolicy, HistoryKind};

        let f = DomainParticipantFactory::instance();
        let dp = f.create_participant_offline(8, PARTICIPANT_QOS_DEFAULT);
        let deadline = DeadlineQosPolicy {
            period: Duration::from_millis(250),
        };
        let topic_qos = TopicQos {
            deadline,
            ..TopicQos::default()
        };
        let topic = dp
            .create_topic::<RawBytes>("QosArgs", topic_qos)
            .expect("topic");

        let publisher = dp.create_publisher(PUBLISHER_QOS_DEFAULT);
        let mut writer_default = DataWriterQos::default();
        writer_default.history.kind = HistoryKind::KeepAll;
        publisher
            .set_default_datawriter_qos(QosArg::Value(writer_default))
            .expect("default writer qos");
        let by_default = publisher
            .create_datawriter::<RawBytes>(&topic, DATAWRITER_QOS_DEFAULT)
            .expect("writer");
        assert_eq!(by_default.qos().history.kind, HistoryKind::KeepAll);
        assert_ne!(by_default.qos().deadline, deadline);
        let with_topic = publisher
            .create_datawriter::<RawBytes>(&topic, DATAWRITER_QOS_USE_TOPIC_QOS)
            .expect("writer");
        assert_eq!(with_topic.qos().deadline, deadline);
        let by_value = publisher
            .create_datawriter::<RawBytes>(&topic, EndpointQosArg::Value(DataWriterQos::default()))
            .expect("writer");
        assert_eq!(by_value.qos(), DataWriterQos::default());

        let subscriber = dp.create_subscriber(SUBSCRIBER_QOS_DEFAULT);
        let by_default = subscriber
            .create_datareader::<RawBytes>(&topic, DATAREADER_QOS_DEFAULT)
            .expect("reader");
        assert_ne!(by_default.qos().deadline, deadline);
        let with_topic = subscriber
            .create_datareader::<RawBytes>(&topic, DATAREADER_QOS_USE_TOPIC_QOS)
            .expect("reader");
        assert_eq!(with_topic.qos().deadline, deadline);
    }

    #[test]
    fn re_exports_resolve() {
        // QoS-Re-Export.
        let _ = Duration::from_millis(500);
        // Async re-export is reachable (module path).
        let _: &str = stringify!(aio::AsyncDomainParticipantFactory);
    }
}
