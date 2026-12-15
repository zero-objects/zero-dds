// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! Bridge from SEDP BuiltinTopicData (wire) to zerodds-qos policies.
//!
//! `as_writer_qos()` / `as_reader_qos()` lift the wire-carried QoS
//! fields up to a full `WriterQos`/`ReaderQos` form; the remaining
//! policies stay at their defaults.

use crate::publication_data::PublicationBuiltinTopicData;
use crate::subscription_data::SubscriptionBuiltinTopicData;

use zerodds_qos::{DurabilityQosPolicy, ReaderQos, WriterQos};

// ---------- BuiltinTopicData → Qos-Aggregate ----------
//
// **Important:** `PublicationBuiltinTopicData` /
// `SubscriptionBuiltinTopicData` carry only a subset of the QoS on the
// wire (durability, reliability, presentation, latency_budget,
// destination_order, history, resource_limits). The remaining policies
// (liveliness, partition, ownership, …) stay at the zerodds-qos defaults if
// they are not set explicitly.
//
// Effect on `zerodds_qos::check_compatibility`: if a peer actually
// requests a strict deadline but we assume the default INFINITE, the
// check reports "Compatible" even though the real wire connection
// would trigger the OFFERED_INCOMPATIBLE_QOS listener.
//
// For locally constructed QoS (e.g. in the DCPS layer), applications
// can use the `with_*` helpers to carry a full QoS along in the bridge
// types.

impl PublicationBuiltinTopicData {
    /// Builds a `WriterQos` from the wire fields.
    ///
    /// **Limitation:** only durability + reliability + presentation +
    /// latency_budget + destination_order + history + resource_limits are
    /// taken from `self`; all other policies stay at their
    /// `WriterQos::default()` values. Applications that want to match
    /// against the discovered peer must be aware of this limitation —
    /// see the module documentation.
    #[must_use]
    pub fn as_writer_qos(&self) -> WriterQos {
        WriterQos {
            durability: DurabilityQosPolicy {
                kind: self.durability,
            },
            reliability: self.reliability,
            presentation: self.presentation,
            latency_budget: self.latency_budget,
            destination_order: self.destination_order,
            history: self.history,
            resource_limits: self.resource_limits,
            ..WriterQos::default()
        }
    }

    /// Applies a full `WriterQos` to this builtin-topic-data payload,
    /// as far as the wire fields allow.
    /// Policies not (yet) serialized are lost.
    #[must_use]
    pub fn with_writer_qos(mut self, qos: &WriterQos) -> Self {
        self.durability = qos.durability.kind;
        self.reliability = qos.reliability;
        self.presentation = qos.presentation;
        self.latency_budget = qos.latency_budget;
        self.destination_order = qos.destination_order;
        self.history = qos.history;
        self.resource_limits = qos.resource_limits;
        self
    }
}

impl SubscriptionBuiltinTopicData {
    /// Analogous to [`PublicationBuiltinTopicData::as_writer_qos`] for readers.
    ///
    /// **Limitation:** only durability + reliability + presentation +
    /// latency_budget + destination_order + history + resource_limits; the
    /// remaining policies at `ReaderQos::default()`.
    #[must_use]
    pub fn as_reader_qos(&self) -> ReaderQos {
        ReaderQos {
            durability: DurabilityQosPolicy {
                kind: self.durability,
            },
            reliability: self.reliability,
            presentation: self.presentation,
            latency_budget: self.latency_budget,
            destination_order: self.destination_order,
            history: self.history,
            resource_limits: self.resource_limits,
            ..ReaderQos::default()
        }
    }

    /// Analogous to [`PublicationBuiltinTopicData::with_writer_qos`] for readers.
    #[must_use]
    pub fn with_reader_qos(mut self, qos: &ReaderQos) -> Self {
        self.durability = qos.durability.kind;
        self.reliability = qos.reliability;
        self.presentation = qos.presentation;
        self.latency_budget = qos.latency_budget;
        self.destination_order = qos.destination_order;
        self.history = qos.history;
        self.resource_limits = qos.resource_limits;
        self
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::unreachable, clippy::panic)]
mod tests {
    use super::*;
    use crate::publication_data::{DurabilityKind, ReliabilityKind, ReliabilityQos};
    use crate::wire_types::{EntityId, Guid, GuidPrefix};
    use zerodds_qos::Duration;

    #[test]
    fn durability_kind_is_reexport_not_duplicate() {
        // The test pins this invariant — if someone wanted to duplicate
        // the types again, it breaks here.
        fn assert_same_type<T>(_a: &T, _b: &T) {}
        let rtps = DurabilityKind::Transient;
        let qos = zerodds_qos::DurabilityKind::Transient;
        assert_same_type(&rtps, &qos);
        assert_eq!(rtps, qos);
    }

    #[test]
    fn reliability_kind_is_reexport_not_duplicate() {
        let rtps = ReliabilityKind::Reliable;
        let qos = zerodds_qos::ReliabilityKind::Reliable;
        assert_eq!(rtps, qos);
    }

    #[test]
    fn duration_is_reexport_not_duplicate() {
        let d = Duration::from_secs(7);
        let qd = zerodds_qos::Duration::from_secs(7);
        assert_eq!(d, qd);
    }

    /// A ZeroDDS writer of "T"/"X" offering XCDR2, with `durability` and a
    /// RELIABILITY of `reliability` with a `max_blocking_time` of zero.
    fn writer(
        durability: DurabilityKind,
        reliability: ReliabilityKind,
    ) -> PublicationBuiltinTopicData {
        PublicationBuiltinTopicData {
            vendor_id: Some(crate::wire_types::VendorId::ZERODDS),
            durability,
            reliability: ReliabilityQos {
                kind: reliability,
                max_blocking_time: Duration::ZERO,
            },
            data_representation: alloc::vec![2],
            ..PublicationBuiltinTopicData::new(
                Guid::new(
                    GuidPrefix::from_bytes([1; 12]),
                    EntityId::user_writer_with_key([0, 0, 1]),
                ),
                Guid::new(GuidPrefix::from_bytes([1; 12]), EntityId::PARTICIPANT),
                "T",
                "X",
            )
        }
    }

    /// A ZeroDDS reader of "T"/"X" requesting XCDR2 and announcing
    /// TYPE_CONSISTENCY_ENFORCEMENT at its default, with `durability` and a
    /// RELIABILITY of `reliability` with a `max_blocking_time` of zero.
    fn reader(
        durability: DurabilityKind,
        reliability: ReliabilityKind,
    ) -> SubscriptionBuiltinTopicData {
        SubscriptionBuiltinTopicData {
            vendor_id: Some(crate::wire_types::VendorId::ZERODDS),
            durability,
            reliability: ReliabilityQos {
                kind: reliability,
                max_blocking_time: Duration::ZERO,
            },
            type_consistency: zerodds_types::qos::TypeConsistencyEnforcement::default(),
            type_consistency_announced: true,
            data_representation: alloc::vec![2],
            ..SubscriptionBuiltinTopicData::new(
                Guid::new(
                    GuidPrefix::from_bytes([2; 12]),
                    EntityId::user_reader_with_key([0, 0, 2]),
                ),
                Guid::new(GuidPrefix::from_bytes([2; 12]), EntityId::PARTICIPANT),
                "T",
                "X",
            )
        }
    }

    #[test]
    fn writer_reader_qos_match_by_defaults() {
        let pub_data = writer(DurabilityKind::TransientLocal, ReliabilityKind::Reliable);
        let sub_data = reader(DurabilityKind::Volatile, ReliabilityKind::BestEffort);
        let wq = pub_data.as_writer_qos();
        let rq = sub_data.as_reader_qos();
        assert!(zerodds_qos::check_compatibility(&wq, &rq).is_compatible());
    }

    /// #24 Round-2-Review: bridged negative-compatibility test.
    ///
    /// A BestEffort writer (discovered) + reliable reader (local) must
    /// NOT be compatible after bridge conversion — otherwise the bridge
    /// masks a real QoS mismatch.
    #[test]
    fn besteffort_writer_reliable_reader_is_incompatible_via_bridge() {
        let pub_data = writer(DurabilityKind::Volatile, ReliabilityKind::BestEffort);
        let sub_data = reader(DurabilityKind::Volatile, ReliabilityKind::Reliable);
        let wq = pub_data.as_writer_qos();
        let rq = sub_data.as_reader_qos();
        let res = zerodds_qos::check_compatibility(&wq, &rq);
        assert!(!res.is_compatible());
        match res {
            zerodds_qos::CompatibilityResult::Incompatible(reasons) => {
                assert!(
                    reasons.contains(&zerodds_qos::IncompatibleReason::Reliability),
                    "expected Reliability reason, got {reasons:?}"
                );
            }
            zerodds_qos::CompatibilityResult::Compatible => {
                unreachable!("BestEffort writer vs Reliable reader must not match")
            }
        }
    }

    /// Durability-Mismatch: Volatile-Writer vs TransientLocal-Reader →
    /// durability-Reason.
    #[test]
    fn volatile_writer_transient_local_reader_incompatible_via_bridge() {
        let pub_data = writer(DurabilityKind::Volatile, ReliabilityKind::Reliable);
        let sub_data = reader(DurabilityKind::TransientLocal, ReliabilityKind::BestEffort);
        let wq = pub_data.as_writer_qos();
        let rq = sub_data.as_reader_qos();
        let res = zerodds_qos::check_compatibility(&wq, &rq);
        assert!(!res.is_compatible());
    }
}
