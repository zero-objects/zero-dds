// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors

//! The DataRepresentation a writer offers when its QoS leaves the policy
//! unset, under a vendor dialect (DDS-XTypes 1.3 §7.6.3.1.1).
//!
//! The clause's default is the single element XCDR, and it stays the
//! default. Under `wire.rtps_dialect: cyclone` or `wire.codec_dialect:
//! cyclone` / `ros-cyclone` (`RuntimeConfig::non_final_writers_offer_xcdr2`)
//! a writer of an `@appendable` or `@mutable` type offers XCDR2 and writes
//! its samples in it: a Cyclone DDS 11.0.1 reader of such a type requests
//! XCDR2, and against the default offer the pair did not match
//! (OFFERED_INCOMPATIBLE_QOS, DATA_REPRESENTATION; measured on the Linux
//! test host). The reader here is a ZeroDDS reader in another participant
//! of the process that requests XCDR2 alone, as that reader does. A
//! `@final` type keeps the default; a set `wire.data_representation_offer`
//! wins over the dialect, and a policy set on the writer or on its topic
//! wins under every setting.
//!
//! `xtypes.beta` (env `ZERODDS_XTYPES_BETA`) moves the default of every
//! writer to XCDR2, `@final` included: DDS-XTypes 1.4 Beta 1
//! (ptc/2026-02-06) §7.6.3.1.1 has writers of XTYPES 1.2 and later "default
//! to announce the XCDR2 representation identifier" (GitHub #76). A set
//! `wire.data_representation_offer` and a policy set on the writer win
//! over it as over the dialect.
//!
//! The configurations are read from the settings, as a deployment gives
//! them (`ZERODDS_CODEC_DIALECT` is `wire.codec_dialect`).
//!
//! The two non-final test types have no XCDR1 codec (`XCDR1_MATCHES_XCDR2`
//! stays `false`), so a write the writer took as XCDR1 fails: a sample
//! that arrives was encoded as XCDR2, under the header the offer names.
//!
//! Every test starts a runtime; none is for the macOS selection of
//! `ci/platform_jobs.py`.

#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic, missing_docs)]

#[path = "common/mod.rs"]
mod common;

use std::time::{Duration, Instant};

use common::{DomainLease, ParticipantGuard};
use zerodds_dcps::psm_constants::qos_policy_id;
use zerodds_dcps::qos::{ReliabilityKind, ReliabilityQosPolicy};
use zerodds_dcps::runtime::{ConfigSource, RuntimeConfig};
use zerodds_dcps::{
    DATAWRITER_QOS_USE_TOPIC_QOS, DataReaderQos, DataWriter, DataWriterQos, DdsType, DecodeError,
    DomainParticipantFactory, DomainParticipantQos, EncodeError, EndpointQosArg, Extensibility,
    PublisherQos, SubscriberQos, TopicQos,
};
use zerodds_rtps::publication_data::data_representation::{XCDR, XCDR2};

/// The last four octets of an XCDR2 body, little-endian.
fn value_of(bytes: &[u8]) -> Result<u32, DecodeError> {
    let tail = bytes
        .len()
        .checked_sub(4)
        .and_then(|start| bytes.get(start..))
        .ok_or(DecodeError::Invalid {
            what: "shorter than the member",
        })?;
    let mut octets = [0u8; 4];
    octets.copy_from_slice(tail);
    Ok(u32::from_le_bytes(octets))
}

/// `@final struct FinalSample { unsigned long value; };`
#[derive(Debug, Clone, PartialEq)]
struct FinalSample(u32);

impl DdsType for FinalSample {
    const TYPE_NAME: &'static str = "representation::FinalSample";
    const EXTENSIBILITY: Extensibility = Extensibility::Final;
    /// One `unsigned long`: PLAIN_CDR and PLAIN_CDR2 are the same octets.
    const XCDR1_MATCHES_XCDR2: bool = true;
    fn encode(&self, out: &mut Vec<u8>) -> Result<(), EncodeError> {
        out.extend_from_slice(&self.0.to_le_bytes());
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        value_of(bytes).map(Self)
    }
}

/// `@appendable struct AppendableSample { unsigned long value; };`
#[derive(Debug, Clone, PartialEq)]
struct AppendableSample(u32);

impl DdsType for AppendableSample {
    const TYPE_NAME: &'static str = "representation::AppendableSample";
    const EXTENSIBILITY: Extensibility = Extensibility::Appendable;
    /// DELIMITED_CDR2: the DHEADER, then the member.
    fn encode(&self, out: &mut Vec<u8>) -> Result<(), EncodeError> {
        out.extend_from_slice(&4u32.to_le_bytes());
        out.extend_from_slice(&self.0.to_le_bytes());
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        value_of(bytes).map(Self)
    }
}

/// `@mutable struct MutableSample { @id(0) unsigned long value; };`
#[derive(Debug, Clone, PartialEq)]
struct MutableSample(u32);

impl DdsType for MutableSample {
    const TYPE_NAME: &'static str = "representation::MutableSample";
    const EXTENSIBILITY: Extensibility = Extensibility::Mutable;
    /// PL_CDR2: the DHEADER, the EMHEADER (LC 2, member id 0), the member.
    fn encode(&self, out: &mut Vec<u8>) -> Result<(), EncodeError> {
        out.extend_from_slice(&8u32.to_le_bytes());
        out.extend_from_slice(&0x2000_0000u32.to_le_bytes());
        out.extend_from_slice(&self.0.to_le_bytes());
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        value_of(bytes).map(Self)
    }
}

/// Settings by the name of their environment variable, e.g.
/// `("ZERODDS_CODEC_DIALECT", "cyclone")` for `wire.codec_dialect`.
type Settings<'a> = &'a [(&'a str, &'a str)];

/// No setting: the specification's defaults.
const DEFAULTS: Settings<'static> = &[];

/// The configuration `settings` give, on the multicast group and with the
/// short periods of `isolated` (`common::isolated_cfg`), so that two
/// participants built from one `isolated` find each other and no other.
fn configured(settings: Settings<'_>, isolated: &RuntimeConfig) -> RuntimeConfig {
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

/// A participant of `config`.
fn participant(lease: &DomainLease, config: RuntimeConfig) -> ParticipantGuard {
    ParticipantGuard::new(
        DomainParticipantFactory::instance()
            .create_participant_with_config(lease.id(), DomainParticipantQos::default(), config)
            .expect("participant"),
    )
}

/// The first element of the offer the writer is registered with: what it
/// announces (PID_DATA_REPRESENTATION), matches with, frames its samples
/// under and encodes them in.
fn offer_first<T: DdsType>(writer: &DataWriter<T>) -> Option<i16> {
    let (runtime, eid) = writer.runtime_handle().expect("live writer");
    runtime.user_writer_offer_first(eid)
}

/// A writer of `T` with `qos` in a participant of `settings`, and its offer.
fn offer_of<T: DdsType + Send + 'static>(
    settings: Settings<'_>,
    topic: &str,
    topic_qos: TopicQos,
    qos: impl Into<EndpointQosArg<DataWriterQos>>,
) -> Option<i16> {
    let lease = common::lease_domain();
    let p = participant(&lease, configured(settings, &common::isolated_cfg()));
    let topic = p.create_topic::<T>(topic, topic_qos).expect("topic");
    let writer = p
        .create_publisher(PublisherQos::default())
        .create_datawriter::<T>(&topic, qos)
        .expect("writer");
    offer_first(&writer)
}

/// RELIABLE, so the one sample a test writes is repaired if the first
/// datagram is lost.
fn reliable() -> ReliabilityQosPolicy {
    ReliabilityQosPolicy {
        kind: ReliabilityKind::Reliable,
        ..ReliabilityQosPolicy::default()
    }
}

/// A RELIABLE reader that requests XCDR2 alone, as a Cyclone DDS 11.0.1
/// reader of a type that is not `@final` does.
fn xcdr2_reader() -> DataReaderQos {
    DataReaderQos {
        data_representation: Some(vec![XCDR2]),
        reliability: reliable(),
        ..DataReaderQos::default()
    }
}

/// What `reader` takes within `window`.
fn take_within<T: DdsType + Send + 'static>(
    reader: &zerodds_dcps::subscriber::DataReader<T>,
    window: Duration,
) -> Vec<T> {
    let until = Instant::now() + window;
    loop {
        if let Ok(samples) = reader.take()
            && !samples.is_empty()
        {
            return samples;
        }
        if Instant::now() >= until {
            return Vec::new();
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// A writer of `T` in a participant of `settings` and an XCDR2-only reader
/// in another participant of the process, with the defaults: they match,
/// and `sample` arrives.
fn delivered_to_an_xcdr2_reader<T>(settings: Settings<'_>, topic: &str, sample: &T) -> Vec<T>
where
    T: DdsType + Send + 'static,
{
    let lease = common::lease_domain();
    let isolated = common::isolated_cfg();
    let writing = participant(&lease, configured(settings, &isolated));
    let reading = participant(&lease, configured(DEFAULTS, &isolated));
    let writer = writing
        .create_publisher(PublisherQos::default())
        .create_datawriter::<T>(
            &writing
                .create_topic::<T>(topic, TopicQos::default())
                .expect("writer topic"),
            DataWriterQos {
                reliability: reliable(),
                ..DataWriterQos::default()
            },
        )
        .expect("writer");
    let reader = reading
        .create_subscriber(SubscriberQos::default())
        .create_datareader::<T>(
            &reading
                .create_topic::<T>(topic, TopicQos::default())
                .expect("reader topic"),
            xcdr2_reader(),
        )
        .expect("reader");
    assert_eq!(offer_first(&writer), Some(XCDR2), "{settings:?} {topic}");
    writer
        .wait_for_matched_subscription(1, common::match_timeout())
        .unwrap_or_else(|e| panic!("{settings:?} {topic}: the writer matched no reader: {e:?}"));
    reader
        .wait_for_matched_publication(1, common::match_timeout())
        .unwrap_or_else(|e| panic!("{settings:?} {topic}: the reader matched no writer: {e:?}"));
    assert_eq!(
        writer
            .get_offered_incompatible_qos_status()
            .unwrap()
            .total_count,
        0,
        "{settings:?} {topic}"
    );
    writer
        .write(sample)
        .unwrap_or_else(|e| panic!("{settings:?} {topic}: write: {e:?}"));
    take_within(&reader, common::match_timeout())
}

/// The settings that name Cyclone DDS: either dialect setting.
const CYCLONE: [Settings<'static>; 3] = [
    &[("ZERODDS_CODEC_DIALECT", "cyclone")],
    &[("ZERODDS_CODEC_DIALECT", "ros-cyclone")],
    &[("ZERODDS_RTPS_DIALECT", "cyclone")],
];

/// The clause's default, and the failure the Cyclone dialects remove: an
/// `@appendable` or `@mutable` writer that leaves the policy unset offers
/// XCDR1 without a setting and under the dialects of other vendors, and a
/// reader that requests XCDR2 alone does not match the `@appendable` one;
/// the writer counts OFFERED_INCOMPATIBLE_QOS with DATA_REPRESENTATION.
#[test]
fn xtypes_7_6_3_1_1_without_a_cyclone_dialect_a_non_final_writer_offers_xcdr1() {
    for settings in [
        DEFAULTS,
        &[("ZERODDS_CODEC_DIALECT", "fastdds")],
        &[("ZERODDS_RTPS_DIALECT", "fastdds")],
        &[("ZERODDS_RTPS_DIALECT", "opendds")],
    ] {
        assert_eq!(
            offer_of::<AppendableSample>(
                settings,
                "UnmovedAppendable",
                TopicQos::default(),
                DataWriterQos::default()
            ),
            Some(XCDR),
            "{settings:?}"
        );
        assert_eq!(
            offer_of::<MutableSample>(
                settings,
                "UnmovedMutable",
                TopicQos::default(),
                DataWriterQos::default()
            ),
            Some(XCDR),
            "{settings:?}"
        );
    }

    let lease = common::lease_domain();
    let isolated = common::isolated_cfg();
    let writing = participant(&lease, configured(DEFAULTS, &isolated));
    let reading = participant(&lease, configured(DEFAULTS, &isolated));
    let topic = "DefaultAppendableAgainstXcdr2";
    let writer = writing
        .create_publisher(PublisherQos::default())
        .create_datawriter::<AppendableSample>(
            &writing
                .create_topic::<AppendableSample>(topic, TopicQos::default())
                .expect("writer topic"),
            DataWriterQos::default(),
        )
        .expect("writer");
    let _reader = reading
        .create_subscriber(SubscriberQos::default())
        .create_datareader::<AppendableSample>(
            &reading
                .create_topic::<AppendableSample>(topic, TopicQos::default())
                .expect("reader topic"),
            xcdr2_reader(),
        )
        .expect("reader");
    let until = Instant::now() + common::match_timeout();
    let refused = loop {
        let status = writer.get_offered_incompatible_qos_status().unwrap();
        if status.total_count > 0 || Instant::now() >= until {
            break status;
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    assert!(refused.total_count > 0, "the pair was not refused");
    assert_eq!(refused.last_policy_id, qos_policy_id::DATA_REPRESENTATION);
    assert!(writer.matched_subscriptions().unwrap().is_empty());
}

/// Under `wire.codec_dialect: cyclone` or `ros-cyclone`, and under
/// `wire.rtps_dialect: cyclone`, a writer of an `@appendable` or `@mutable`
/// type that leaves the policy unset offers XCDR2, matches a reader that
/// requests XCDR2 alone, and writes a sample that reader takes.
#[test]
fn xtypes_7_6_3_1_1_under_a_cyclone_dialect_a_non_final_writer_offers_and_writes_xcdr2() {
    for settings in CYCLONE {
        let appendable = AppendableSample(0x0A0B_0C0D);
        assert_eq!(
            delivered_to_an_xcdr2_reader(settings, "CycloneAppendable", &appendable),
            vec![appendable],
            "{settings:?}"
        );
        let mutable = MutableSample(0x0102_0304);
        assert_eq!(
            delivered_to_an_xcdr2_reader(settings, "CycloneMutable", &mutable),
            vec![mutable],
            "{settings:?}"
        );
    }
}

/// A `@final` type keeps the runtime's offer under the Cyclone dialects:
/// XCDR1, as without a setting.
#[test]
fn xtypes_7_6_3_1_1_under_a_cyclone_dialect_a_final_writer_keeps_xcdr1() {
    for settings in CYCLONE {
        assert_eq!(
            offer_of::<FinalSample>(
                settings,
                "CycloneFinal",
                TopicQos::default(),
                DataWriterQos::default()
            ),
            Some(XCDR),
            "{settings:?}"
        );
    }
}

/// A set `wire.data_representation_offer` is the offer of every writer that
/// sets none, and the Cyclone dialects do not move it, as a set
/// `xtypes.key_must_understand` is not moved by them either.
#[test]
fn xtypes_7_6_3_1_1_a_set_runtime_offer_wins_over_a_cyclone_dialect() {
    for (variable, dialect) in [
        ("ZERODDS_CODEC_DIALECT", "cyclone"),
        ("ZERODDS_RTPS_DIALECT", "cyclone"),
    ] {
        let settings: Settings<'_> = &[(variable, dialect), ("ZERODDS_DATA_REPR_OFFER", "XCDR1")];
        assert_eq!(
            offer_of::<AppendableSample>(
                settings,
                "OfferSetAppendable",
                TopicQos::default(),
                DataWriterQos::default()
            ),
            Some(XCDR),
            "{settings:?}"
        );
        assert_eq!(
            offer_of::<MutableSample>(
                settings,
                "OfferSetMutable",
                TopicQos::default(),
                DataWriterQos::default()
            ),
            Some(XCDR),
            "{settings:?}"
        );
    }
}

/// DDS-XTypes 1.3 §7.6.3.1.1: a DataRepresentation set on the writer, or
/// on the topic whose QoS the writer takes ("the first element of the
/// sequence applies to writers of the Topic"), is the offer under a Cyclone
/// dialect too, an empty list being the single element XCDR.
#[test]
fn xtypes_7_6_3_1_1_a_representation_set_on_the_writer_or_its_topic_wins_over_a_cyclone_dialect() {
    let cyclone: Settings<'_> = &[("ZERODDS_CODEC_DIALECT", "cyclone")];
    let set = |representation: Vec<i16>| DataWriterQos {
        data_representation: Some(representation),
        ..DataWriterQos::default()
    };
    assert_eq!(
        offer_of::<AppendableSample>(
            cyclone,
            "WriterSetXcdr1",
            TopicQos::default(),
            set(vec![XCDR])
        ),
        Some(XCDR)
    );
    assert_eq!(
        offer_of::<MutableSample>(
            cyclone,
            "WriterSetEmpty",
            TopicQos::default(),
            set(Vec::new())
        ),
        Some(XCDR)
    );
    let topic_xcdr1 = TopicQos {
        data_representation: Some(vec![XCDR, XCDR2]),
        ..TopicQos::default()
    };
    assert_eq!(
        offer_of::<AppendableSample>(
            cyclone,
            "TopicSetXcdr1",
            topic_xcdr1,
            DATAWRITER_QOS_USE_TOPIC_QOS
        ),
        Some(XCDR)
    );
    // A topic that leaves the policy unset leaves it to the dialect.
    assert_eq!(
        offer_of::<AppendableSample>(
            cyclone,
            "TopicUnset",
            TopicQos::default(),
            DATAWRITER_QOS_USE_TOPIC_QOS
        ),
        Some(XCDR2)
    );
}

/// `xtypes.beta` on, in both spellings of a boolean.
const BETA: [Settings<'static>; 2] = [
    &[("ZERODDS_XTYPES_BETA", "1")],
    &[("ZERODDS_XTYPES_BETA", "true")],
];

/// DDS-XTypes 1.4 Beta 1 §7.6.3.1.1, under `xtypes.beta`: a writer that
/// leaves the policy unset offers XCDR2 and writes its samples in it, for
/// `@final`, `@appendable` and `@mutable` types alike, and a reader that
/// requests XCDR2 alone takes them.
#[test]
fn xtypes_1_4_beta_7_6_3_1_1_under_xtypes_beta_every_writer_offers_and_writes_xcdr2() {
    for settings in BETA {
        let final_sample = FinalSample(0x1122_3344);
        assert_eq!(
            delivered_to_an_xcdr2_reader(settings, "BetaFinal", &final_sample),
            vec![final_sample],
            "{settings:?}"
        );
        let appendable = AppendableSample(0x0A0B_0C0D);
        assert_eq!(
            delivered_to_an_xcdr2_reader(settings, "BetaAppendable", &appendable),
            vec![appendable],
            "{settings:?}"
        );
        let mutable = MutableSample(0x0102_0304);
        assert_eq!(
            delivered_to_an_xcdr2_reader(settings, "BetaMutable", &mutable),
            vec![mutable],
            "{settings:?}"
        );
    }
}

/// Without `xtypes.beta`, and with it off, the default of DDS-XTypes 1.3
/// stays: a `@final` writer that sets nothing offers XCDR1.
#[test]
fn xtypes_1_4_beta_7_6_3_1_1_without_xtypes_beta_the_writer_default_is_xcdr1() {
    for settings in [DEFAULTS, &[("ZERODDS_XTYPES_BETA", "0")]] {
        assert_eq!(
            offer_of::<FinalSample>(
                settings,
                "NoBetaFinal",
                TopicQos::default(),
                DataWriterQos::default()
            ),
            Some(XCDR),
            "{settings:?}"
        );
    }
}

/// A set `wire.data_representation_offer`, and a DataRepresentation set on
/// the writer (an empty list being the single element XCDR), win over
/// `xtypes.beta`.
#[test]
fn xtypes_1_4_beta_7_6_3_1_1_a_set_offer_or_representation_wins_over_xtypes_beta() {
    let with_offer: Settings<'_> = &[
        ("ZERODDS_XTYPES_BETA", "1"),
        ("ZERODDS_DATA_REPR_OFFER", "XCDR1"),
    ];
    assert_eq!(
        offer_of::<FinalSample>(
            with_offer,
            "BetaOfferFinal",
            TopicQos::default(),
            DataWriterQos::default()
        ),
        Some(XCDR)
    );
    assert_eq!(
        offer_of::<MutableSample>(
            with_offer,
            "BetaOfferMutable",
            TopicQos::default(),
            DataWriterQos::default()
        ),
        Some(XCDR)
    );
    let set = |representation: Vec<i16>| DataWriterQos {
        data_representation: Some(representation),
        ..DataWriterQos::default()
    };
    assert_eq!(
        offer_of::<AppendableSample>(
            BETA[0],
            "BetaWriterSetXcdr1",
            TopicQos::default(),
            set(vec![XCDR])
        ),
        Some(XCDR)
    );
    assert_eq!(
        offer_of::<FinalSample>(
            BETA[0],
            "BetaWriterSetEmpty",
            TopicQos::default(),
            set(Vec::new())
        ),
        Some(XCDR)
    );
}
