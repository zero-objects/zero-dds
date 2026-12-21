// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//
//! Crate `zerodds`. Safety classification: **STANDARD**.
//!
//! ZeroDDS for Rust in one dependency. The crate holds no code of its own:
//! it re-exports the `zerodds-*` crates as modules and turns them on with
//! features, so an application names one crate, one version or one `git`
//! revision, and the parts it uses come from the same source.
//!
//! ```toml
//! [dependencies]
//! zerodds = { version = "1.0.0-rc.7", features = ["async"] }
//! ```
//!
//! # Example
//!
//! ```no_run
//! use zerodds::{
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
//! # Modules and features
//!
//! | Module | Crate | Feature |
//! |---|---|---|
//! | `wire` | `zerodds-wire`: XCDR1 and XCDR2 writers and readers | always |
//! | `float128` | `zerodds-float128`: the IDL `long double` | always |
//! | `dcps` | `zerodds-dcps`: the DCPS API, OMG DDS 1.4 §2.2.2 | `dcps` (default) |
//! | `qos` | `zerodds-qos`: the 22 QoS policies | `dcps` |
//! | `types` | `zerodds-types`: the XTypes 1.3 type system | `dcps` |
//! | `foundation` | `zerodds-foundation`: buffers, hashes, observability | `dcps` |
//! | `dds_async` | `zerodds-dcps-async`: futures and streams | `async` |
//! | `codec` | `zerodds-codec`: `derive(DdsType)`, `derive(WireRepr)` | `derive` |
//! | `flatdata` | `zerodds-flatdata`: zero-copy `FlatStruct` samples | `flatdata` |
//! | `xml` | `zerodds-xml`: DDS-XML 1.0, QoS profiles | `xml` |
//! | `rpc` | `zerodds-rpc`: DDS-RPC 1.0 | `rpc` |
//! | `recorder` | `zerodds-recorder`: record and replay | `recorder` |
//! | `monitor` | `zerodds-monitor`: metrics, Prometheus | `monitor` |
//!
//! The asynchronous API is `dds_async` because `async` is a keyword.
//!
//! Features that change the DCPS runtime and add no module: `metrics`
//! (default), `security`, `fips`, `wolfcrypt` (DDS-Security 1.2 and its
//! crypto backend), `shm`, `uds`, `tsn`, `iceoryx2` (transports), `rt`
//! (real-time threads), `tokio` (the Tokio glue of `dds_async`). The
//! manifest says what each turns on.
//!
//! A library that depends on `zerodds` sets `default-features = false` and
//! names the features it needs: Cargo unites the features of every
//! dependent, and an application cannot turn off what a library turned on.
//!
//! Without `std` the crate is `no_std` and holds `wire` and `float128`.
//!
//! # Generated code and derives
//!
//! Types from IDL: `zerodds-build`, the build dependency, reads the
//! manifest of the crate whose `build.rs` calls it. When that names
//! `zerodds` and not the runtime crates the generated code needs, the code
//! reaches them through this crate's modules, `::zerodds::wire::…`,
//! `::zerodds::float128::…`, `::zerodds::dcps::…` and
//! `::zerodds::types::…`:
//!
//! ```toml
//! [dependencies]
//! zerodds = "1.0.0-rc.7"
//!
//! [build-dependencies]
//! zerodds-build = "1.0.0-rc.7"
//! ```
//!
//! `zerodds-build` is not re-exported: `build.rs` alone uses it, from
//! `[build-dependencies]`.
//!
//! `derive(DdsType)` and `derive(FlatStruct)` name the crates they write
//! for by the path the deriving crate's manifest gives: with `zerodds`
//! alone (features `derive`, `flatdata`) `::zerodds::codec` and
//! `::zerodds::flatdata`, with `zerodds-codec` or `zerodds-flatdata` among
//! the dependencies those; `#[dds(crate = "…")]`, `#[wire(crate = "…")]`
//! and `#[flat(crate = "…")]` name another path.
//!
//! # Versions
//!
//! Every module is the whole crate behind it. A breaking change of one of
//! them is a breaking change of `zerodds`.

#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

/// The runtime the generated encoders call: XCDR1 and XCDR2 writers and
/// readers (`zerodds_wire`).
pub use zerodds_wire as wire;

/// IEEE 754 binary128, the IDL `long double` (`zerodds_float128`).
pub use zerodds_float128 as float128;

/// The DCPS API of OMG DDS 1.4 §2.2.2 (`zerodds_dcps`).
#[cfg(feature = "dcps")]
pub use zerodds_dcps as dcps;

/// The QoS policies of DDS 1.4 §2.2.3 (`zerodds_qos`).
#[cfg(feature = "dcps")]
pub use zerodds_qos as qos;

/// The XTypes 1.3 type system (`zerodds_types`).
#[cfg(feature = "dcps")]
pub use zerodds_types as types;

/// Buffers, wire-integrity hashes, observability events (`zerodds_foundation`).
#[cfg(feature = "dcps")]
pub use zerodds_foundation as foundation;

/// The async API of zerodds-async-1.0 (`zerodds_dcps_async`).
#[cfg(feature = "async")]
pub use zerodds_dcps_async as dds_async;

/// Topic types defined in Rust and their codec (`zerodds_codec`).
#[cfg(feature = "derive")]
pub use zerodds_codec as codec;

/// Zero-copy same-host samples of a `FlatStruct` type (`zerodds_flatdata`).
#[cfg(feature = "flatdata")]
pub use zerodds_flatdata as flatdata;

/// DDS-XML 1.0 and its QoS profiles (`zerodds_xml`).
#[cfg(feature = "xml")]
pub use zerodds_xml as xml;

/// DDS-RPC 1.0 (`zerodds_rpc`).
#[cfg(feature = "rpc")]
pub use zerodds_rpc as rpc;

/// Recording and replay of DDS sessions (`zerodds_recorder`).
#[cfg(feature = "recorder")]
pub use zerodds_recorder as recorder;

/// Metrics, the Prometheus exporter and the trace context of
/// zerodds-monitor-1.1 (`zerodds_monitor`).
#[cfg(feature = "monitor")]
pub use zerodds_monitor as monitor;

// ---- The most used names at the top level ---------------------------------

#[cfg(feature = "dcps")]
pub use zerodds_dcps::{
    DataReader, DataReaderQos, DataWriter, DataWriterQos, DdsError, DomainParticipant,
    DomainParticipantFactory, DomainParticipantQos, Publisher, PublisherQos, RawBytes, Result,
    Subscriber, SubscriberQos, Topic, TopicQos,
};

// The QoS argument of every `create_*` and its placeholders (DDS 1.4 §2.3.3).
#[cfg(feature = "dcps")]
pub use zerodds_dcps::{
    DATAREADER_QOS_DEFAULT, DATAREADER_QOS_USE_TOPIC_QOS, DATAWRITER_QOS_DEFAULT,
    DATAWRITER_QOS_USE_TOPIC_QOS, EndpointQosArg, PARTICIPANT_QOS_DEFAULT, PUBLISHER_QOS_DEFAULT,
    QosArg, SUBSCRIBER_QOS_DEFAULT, TOPIC_QOS_DEFAULT,
};

/// The trait of a topic type; with `derive`, also its derive macro.
#[cfg(feature = "dcps")]
pub use zerodds_dcps::dds_type::DdsType;
#[cfg(feature = "dcps")]
pub use zerodds_dcps::instance_handle::InstanceHandle;

#[cfg(feature = "dcps")]
pub use zerodds_qos::Duration;

/// `derive(DdsType)` and `derive(WireRepr)`, with the trait `WireRepr`.
#[cfg(feature = "derive")]
pub use zerodds_codec::{DdsType, WireRepr};

/// The trait of a zero-copy sample type and its derive macro.
#[cfg(feature = "flatdata")]
pub use zerodds_flatdata::FlatStruct;
#[cfg(feature = "flatdata")]
pub use zerodds_flatdata_derive::FlatStruct;

#[cfg(all(test, feature = "dcps"))]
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
        use crate::qos::{DeadlineQosPolicy, HistoryKind};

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

    /// The `use` lines of GitHub #80, with `dds_async` for the module the
    /// issue calls `async` (a keyword): every name resolves through the
    /// facade alone.
    #[cfg(feature = "async")]
    #[test]
    fn github_80_the_use_lines_of_the_issue_resolve() {
        #[allow(unused_imports)]
        use crate::{
            dcps::{DATAWRITER_QOS_USE_TOPIC_QOS, DomainParticipantQos, PublisherQos},
            dds_async::{AsyncDomainParticipantFactory, RuntimeConfig, TopicQos},
            qos::{DeadlineQosPolicy, ReliabilityKind, ReliabilityQosPolicy},
            types::assignability::KeyMustUnderstand,
        };
        let config = RuntimeConfig {
            key_must_understand: Some(KeyMustUnderstand::default()),
            ..RuntimeConfig::default()
        };
        assert_eq!(config.key_must_understand(), KeyMustUnderstand::default());
    }
}
