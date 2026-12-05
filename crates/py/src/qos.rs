// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! PyO3 bindings for the DCPS QoS surface (§6.2 vendor spec
//! `zerodds-py-1.0`).
//!
//! Exposes `DataWriterQos` and `DataReaderQos` as PyClasses with
//! setter methods for all 22 DDS-1.4 policies. Users build QoS
//! objects and pass them to `Publisher.create_*_writer_with_qos()`
//! / `Subscriber.create_*_reader_with_qos()`. `TopicQos` carries the
//! policies of a Topic (DDS 1.4 §2.2.2.3.2) for `create_*_topic` and
//! `set_default_topic_qos`. The binding has no `PublisherQos`,
//! `SubscriberQos` or `DomainParticipantQos` class: those entities are
//! created with `*_QOS_DEFAULT`.
//!
//! Where a writer or reader QoS is taken, the placeholders of DDS 1.4
//! §2.3.3 are taken as well ([`PyQosPlaceholder`], the module constants
//! `DATAWRITER_QOS_DEFAULT`, `DATAWRITER_QOS_USE_TOPIC_QOS`,
//! `DATAREADER_QOS_DEFAULT`, `DATAREADER_QOS_USE_TOPIC_QOS`), and a
//! `create_*` without QoS is `*_QOS_DEFAULT`. They become the
//! `EndpointQosArg` of `zerodds-dcps`, whose `resolve` is the one rule of
//! every binding (DDS 1.4 §2.2.2.4.1.5, §2.2.2.5.2.5).

#![allow(clippy::missing_errors_doc)]
#![allow(unsafe_code)] // PyO3 macros expand to unsafe
#![allow(unsafe_op_in_unsafe_fn)] // Rust 2024: PyO3 macros cannot wrap
#![allow(clippy::useless_conversion)] // PyO3-macro-generated `.into()` calls
#![allow(clippy::needless_lifetimes)] // PyO3 signatures with Bound<'py, T>
#![allow(clippy::new_without_default)] // #[new] constructors are Python constructors
#![allow(clippy::unwrap_used)] // PyO3 macros + Test-Helper
#![allow(clippy::expect_used)] // PyO3 macros + Test-Helper

use std::sync::Mutex;

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use zerodds_dcps::qos::{
    DataReaderQos, DataWriterQos, DeadlineQosPolicy, DestinationOrderKind,
    DestinationOrderQosPolicy, DurabilityKind, DurabilityQosPolicy, DurabilityServiceQosPolicy,
    GroupDataQosPolicy, HistoryKind, HistoryQosPolicy, LatencyBudgetQosPolicy, LifespanQosPolicy,
    LivelinessKind, LivelinessQosPolicy, OwnershipKind, OwnershipQosPolicy,
    OwnershipStrengthQosPolicy, PartitionQosPolicy, PresentationAccessScope, PresentationQosPolicy,
    ReaderDataLifecycleQosPolicy, ReliabilityKind, ReliabilityQosPolicy, ResourceLimitsQosPolicy,
    TimeBasedFilterQosPolicy, TopicDataQosPolicy, TopicQos, TransportPriorityQosPolicy,
    UserDataQosPolicy, WriterDataLifecycleQosPolicy,
};
use zerodds_dcps::{EndpointQosArg, QosArg};
use zerodds_qos::Duration as DdsDuration;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Converts an `f64` number of seconds into `zerodds_qos::Duration`.
///
/// - `secs < 0.0`, `NaN` or `Inf` → `Duration::INFINITE` (§9.3.2).
/// - otherwise → milliseconds, rounded (Duration stores i32 seconds +
///   u32 fraction; `from_millis(i32)` is the standard conversion
///   from the crate).
fn duration_from_secs_or_infinite(secs: f64) -> DdsDuration {
    if !secs.is_finite() || secs < 0.0 {
        return DdsDuration::INFINITE;
    }
    let millis = (secs * 1000.0).round();
    let clamped = millis.clamp(0.0, i32::MAX as f64) as i32;
    DdsDuration::from_millis(clamped)
}

/// A `zerodds_qos::Duration` in seconds; `INFINITE` is `float('inf')`.
fn secs_of(duration: DdsDuration) -> f64 {
    if duration.is_infinite() {
        return f64::INFINITY;
    }
    // Nanoseconds of a finite DDS duration fit an f64 to the nanosecond up
    // to 2^53 ns (104 days); beyond that the seconds are rounded.
    duration.to_nanos() as f64 / 1e9
}

fn parse_reliability_kind(s: &str) -> PyResult<ReliabilityKind> {
    match s {
        "Reliable" | "RELIABLE" | "reliable" => Ok(ReliabilityKind::Reliable),
        "BestEffort" | "BEST_EFFORT" | "best_effort" | "besteffort" => {
            Ok(ReliabilityKind::BestEffort)
        }
        other => Err(PyValueError::new_err(format!(
            "unknown ReliabilityKind {other:?}; expected 'Reliable' | 'BestEffort'"
        ))),
    }
}

fn parse_durability_kind(s: &str) -> PyResult<DurabilityKind> {
    match s {
        "Volatile" | "volatile" => Ok(DurabilityKind::Volatile),
        "TransientLocal" | "transient_local" => Ok(DurabilityKind::TransientLocal),
        "Transient" | "transient" => Ok(DurabilityKind::Transient),
        "Persistent" | "persistent" => Ok(DurabilityKind::Persistent),
        other => Err(PyValueError::new_err(format!(
            "unknown DurabilityKind {other:?}; expected 'Volatile'|'TransientLocal'|'Transient'|'Persistent'"
        ))),
    }
}

fn parse_history_kind(s: &str) -> PyResult<HistoryKind> {
    match s {
        "KeepLast" | "keep_last" => Ok(HistoryKind::KeepLast),
        "KeepAll" | "keep_all" => Ok(HistoryKind::KeepAll),
        other => Err(PyValueError::new_err(format!(
            "unknown HistoryKind {other:?}; expected 'KeepLast' | 'KeepAll'"
        ))),
    }
}

fn parse_liveliness_kind(s: &str) -> PyResult<LivelinessKind> {
    match s {
        "Automatic" | "automatic" => Ok(LivelinessKind::Automatic),
        "ManualByParticipant" | "manual_by_participant" => Ok(LivelinessKind::ManualByParticipant),
        "ManualByTopic" | "manual_by_topic" => Ok(LivelinessKind::ManualByTopic),
        other => Err(PyValueError::new_err(format!(
            "unknown LivelinessKind {other:?}; expected 'Automatic'|'ManualByParticipant'|'ManualByTopic'"
        ))),
    }
}

fn parse_ownership_kind(s: &str) -> PyResult<OwnershipKind> {
    match s {
        "Shared" | "shared" => Ok(OwnershipKind::Shared),
        "Exclusive" | "exclusive" => Ok(OwnershipKind::Exclusive),
        other => Err(PyValueError::new_err(format!(
            "unknown OwnershipKind {other:?}; expected 'Shared' | 'Exclusive'"
        ))),
    }
}

fn parse_destination_order_kind(s: &str) -> PyResult<DestinationOrderKind> {
    match s {
        "ByReceptionTimestamp" | "by_reception" => Ok(DestinationOrderKind::ByReceptionTimestamp),
        "BySourceTimestamp" | "by_source" => Ok(DestinationOrderKind::BySourceTimestamp),
        other => Err(PyValueError::new_err(format!(
            "unknown DestinationOrderKind {other:?}; expected 'ByReceptionTimestamp'|'BySourceTimestamp'"
        ))),
    }
}

fn parse_presentation_scope(s: &str) -> PyResult<PresentationAccessScope> {
    match s {
        "Instance" | "instance" => Ok(PresentationAccessScope::Instance),
        "Topic" | "topic" => Ok(PresentationAccessScope::Topic),
        "Group" | "group" => Ok(PresentationAccessScope::Group),
        other => Err(PyValueError::new_err(format!(
            "unknown PresentationAccessScope {other:?}; expected 'Instance'|'Topic'|'Group'"
        ))),
    }
}

// ---------------------------------------------------------------------------
// PyDataWriterQos
// ---------------------------------------------------------------------------

/// QoS builder for a `DataWriter`. Spec: DDS 1.4 §2.2.3 (all 22
/// policies). Default values follow the DDS 1.4 §2.2.3 defaults (see
/// `crates/dcps/src/qos.rs::DataWriterQos::default`).
#[pyclass(name = "DataWriterQos", module = "zerodds_py")]
pub struct PyDataWriterQos {
    pub inner: Mutex<DataWriterQos>,
}

impl PyDataWriterQos {
    pub fn cloned_inner(&self) -> DataWriterQos {
        self.inner
            .lock()
            .expect("DataWriterQos lock poisoned")
            .clone()
    }

    /// A Python `DataWriterQos` holding `qos`: what `get_qos` and
    /// `get_default_datawriter_qos` return.
    pub fn from_qos(qos: DataWriterQos) -> Self {
        Self {
            inner: Mutex::new(qos),
        }
    }
}

#[pymethods]
impl PyDataWriterQos {
    #[new]
    fn new() -> Self {
        Self {
            inner: Mutex::new(DataWriterQos::default()),
        }
    }

    fn set_reliability(&self, kind: &str, max_blocking_time_secs: f64) -> PyResult<()> {
        let k = parse_reliability_kind(kind)?;
        let mut q = self.inner.lock().unwrap();
        q.reliability = ReliabilityQosPolicy {
            kind: k,
            max_blocking_time: duration_from_secs_or_infinite(max_blocking_time_secs),
        };
        Ok(())
    }

    fn set_durability(&self, kind: &str) -> PyResult<()> {
        let k = parse_durability_kind(kind)?;
        self.inner.lock().unwrap().durability = DurabilityQosPolicy { kind: k };
        Ok(())
    }

    fn set_durability_service(
        &self,
        cleanup_delay_secs: f64,
        history_kind: &str,
        history_depth: i32,
        max_samples: i32,
        max_instances: i32,
        max_samples_per_instance: i32,
    ) -> PyResult<()> {
        let hk = parse_history_kind(history_kind)?;
        self.inner.lock().unwrap().durability_service = DurabilityServiceQosPolicy {
            service_cleanup_delay: duration_from_secs_or_infinite(cleanup_delay_secs),
            history_kind: hk,
            history_depth,
            max_samples,
            max_instances,
            max_samples_per_instance,
        };
        Ok(())
    }

    fn set_deadline(&self, period_secs: f64) -> PyResult<()> {
        self.inner.lock().unwrap().deadline = DeadlineQosPolicy {
            period: duration_from_secs_or_infinite(period_secs),
        };
        Ok(())
    }

    fn set_latency_budget(&self, duration_secs: f64) -> PyResult<()> {
        self.inner.lock().unwrap().latency_budget = LatencyBudgetQosPolicy {
            duration: duration_from_secs_or_infinite(duration_secs),
        };
        Ok(())
    }

    fn set_liveliness(&self, kind: &str, lease_duration_secs: f64) -> PyResult<()> {
        let k = parse_liveliness_kind(kind)?;
        self.inner.lock().unwrap().liveliness = LivelinessQosPolicy {
            kind: k,
            lease_duration: duration_from_secs_or_infinite(lease_duration_secs),
        };
        Ok(())
    }

    fn set_destination_order(&self, kind: &str) -> PyResult<()> {
        let k = parse_destination_order_kind(kind)?;
        self.inner.lock().unwrap().destination_order = DestinationOrderQosPolicy { kind: k };
        Ok(())
    }

    fn set_lifespan(&self, duration_secs: f64) -> PyResult<()> {
        self.inner.lock().unwrap().lifespan = LifespanQosPolicy {
            duration: duration_from_secs_or_infinite(duration_secs),
        };
        Ok(())
    }

    fn set_ownership(&self, kind: &str) -> PyResult<()> {
        let k = parse_ownership_kind(kind)?;
        self.inner.lock().unwrap().ownership = OwnershipQosPolicy { kind: k };
        Ok(())
    }

    fn set_ownership_strength(&self, value: i32) -> PyResult<()> {
        self.inner.lock().unwrap().ownership_strength = OwnershipStrengthQosPolicy { value };
        Ok(())
    }

    fn set_partition(&self, names: Vec<String>) -> PyResult<()> {
        self.inner.lock().unwrap().partition = PartitionQosPolicy { names };
        Ok(())
    }

    fn set_presentation(
        &self,
        scope: &str,
        coherent_access: bool,
        ordered_access: bool,
    ) -> PyResult<()> {
        let s = parse_presentation_scope(scope)?;
        self.inner.lock().unwrap().presentation = PresentationQosPolicy {
            access_scope: s,
            coherent_access,
            ordered_access,
        };
        Ok(())
    }

    fn set_history(&self, kind: &str, depth: i32) -> PyResult<()> {
        let k = parse_history_kind(kind)?;
        self.inner.lock().unwrap().history = HistoryQosPolicy { kind: k, depth };
        Ok(())
    }

    fn set_resource_limits(
        &self,
        max_samples: i32,
        max_instances: i32,
        max_samples_per_instance: i32,
    ) -> PyResult<()> {
        self.inner.lock().unwrap().resource_limits = ResourceLimitsQosPolicy {
            max_samples,
            max_instances,
            max_samples_per_instance,
        };
        Ok(())
    }

    fn set_transport_priority(&self, value: i32) -> PyResult<()> {
        self.inner.lock().unwrap().transport_priority = TransportPriorityQosPolicy { value };
        Ok(())
    }

    fn set_writer_data_lifecycle(&self, autodispose_unregistered_instances: bool) -> PyResult<()> {
        self.inner.lock().unwrap().writer_data_lifecycle = WriterDataLifecycleQosPolicy {
            autodispose_unregistered_instances,
        };
        Ok(())
    }

    fn set_user_data(&self, data: Vec<u8>) -> PyResult<()> {
        self.inner.lock().unwrap().user_data = UserDataQosPolicy { value: data };
        Ok(())
    }

    fn set_topic_data(&self, data: Vec<u8>) -> PyResult<()> {
        self.inner.lock().unwrap().topic_data = TopicDataQosPolicy { value: data };
        Ok(())
    }

    fn set_group_data(&self, data: Vec<u8>) -> PyResult<()> {
        self.inner.lock().unwrap().group_data = GroupDataQosPolicy { value: data };
        Ok(())
    }

    // --- Read-only Reflection ---

    fn reliability_kind(&self) -> &'static str {
        match self.inner.lock().unwrap().reliability.kind {
            ReliabilityKind::Reliable => "Reliable",
            ReliabilityKind::BestEffort => "BestEffort",
        }
    }

    fn durability_kind(&self) -> &'static str {
        match self.inner.lock().unwrap().durability.kind {
            DurabilityKind::Volatile => "Volatile",
            DurabilityKind::TransientLocal => "TransientLocal",
            DurabilityKind::Transient => "Transient",
            DurabilityKind::Persistent => "Persistent",
        }
    }

    fn history_kind(&self) -> &'static str {
        match self.inner.lock().unwrap().history.kind {
            HistoryKind::KeepLast => "KeepLast",
            HistoryKind::KeepAll => "KeepAll",
        }
    }

    fn history_depth(&self) -> i32 {
        self.inner.lock().unwrap().history.depth
    }

    /// DATA_REPRESENTATION (DDS-XTypes 1.3 §7.6.3.1.1): the list of
    /// representation ids, `None` when the policy is not set.
    fn data_representation(&self) -> Option<Vec<i16>> {
        self.inner.lock().unwrap().data_representation.clone()
    }

    /// DEADLINE period in seconds; `float('inf')` for INFINITE.
    fn deadline_period_secs(&self) -> f64 {
        secs_of(self.inner.lock().unwrap().deadline.period)
    }
}

// ---------------------------------------------------------------------------
// PyDataReaderQos
// ---------------------------------------------------------------------------

#[pyclass(name = "DataReaderQos", module = "zerodds_py")]
pub struct PyDataReaderQos {
    pub inner: Mutex<DataReaderQos>,
}

impl PyDataReaderQos {
    pub fn cloned_inner(&self) -> DataReaderQos {
        self.inner
            .lock()
            .expect("DataReaderQos lock poisoned")
            .clone()
    }

    /// A Python `DataReaderQos` holding `qos`: what `get_qos` and
    /// `get_default_datareader_qos` return.
    pub fn from_qos(qos: DataReaderQos) -> Self {
        Self {
            inner: Mutex::new(qos),
        }
    }
}

#[pymethods]
impl PyDataReaderQos {
    #[new]
    fn new() -> Self {
        Self {
            inner: Mutex::new(DataReaderQos::default()),
        }
    }

    fn set_reliability(&self, kind: &str, max_blocking_time_secs: f64) -> PyResult<()> {
        let k = parse_reliability_kind(kind)?;
        self.inner.lock().unwrap().reliability = ReliabilityQosPolicy {
            kind: k,
            max_blocking_time: duration_from_secs_or_infinite(max_blocking_time_secs),
        };
        Ok(())
    }

    fn set_durability(&self, kind: &str) -> PyResult<()> {
        let k = parse_durability_kind(kind)?;
        self.inner.lock().unwrap().durability = DurabilityQosPolicy { kind: k };
        Ok(())
    }

    fn set_deadline(&self, period_secs: f64) -> PyResult<()> {
        self.inner.lock().unwrap().deadline = DeadlineQosPolicy {
            period: duration_from_secs_or_infinite(period_secs),
        };
        Ok(())
    }

    fn set_latency_budget(&self, duration_secs: f64) -> PyResult<()> {
        self.inner.lock().unwrap().latency_budget = LatencyBudgetQosPolicy {
            duration: duration_from_secs_or_infinite(duration_secs),
        };
        Ok(())
    }

    fn set_liveliness(&self, kind: &str, lease_duration_secs: f64) -> PyResult<()> {
        let k = parse_liveliness_kind(kind)?;
        self.inner.lock().unwrap().liveliness = LivelinessQosPolicy {
            kind: k,
            lease_duration: duration_from_secs_or_infinite(lease_duration_secs),
        };
        Ok(())
    }

    fn set_destination_order(&self, kind: &str) -> PyResult<()> {
        let k = parse_destination_order_kind(kind)?;
        self.inner.lock().unwrap().destination_order = DestinationOrderQosPolicy { kind: k };
        Ok(())
    }

    fn set_ownership(&self, kind: &str) -> PyResult<()> {
        let k = parse_ownership_kind(kind)?;
        self.inner.lock().unwrap().ownership = OwnershipQosPolicy { kind: k };
        Ok(())
    }

    fn set_partition(&self, names: Vec<String>) -> PyResult<()> {
        self.inner.lock().unwrap().partition = PartitionQosPolicy { names };
        Ok(())
    }

    fn set_presentation(
        &self,
        scope: &str,
        coherent_access: bool,
        ordered_access: bool,
    ) -> PyResult<()> {
        let s = parse_presentation_scope(scope)?;
        self.inner.lock().unwrap().presentation = PresentationQosPolicy {
            access_scope: s,
            coherent_access,
            ordered_access,
        };
        Ok(())
    }

    fn set_history(&self, kind: &str, depth: i32) -> PyResult<()> {
        let k = parse_history_kind(kind)?;
        self.inner.lock().unwrap().history = HistoryQosPolicy { kind: k, depth };
        Ok(())
    }

    fn set_resource_limits(
        &self,
        max_samples: i32,
        max_instances: i32,
        max_samples_per_instance: i32,
    ) -> PyResult<()> {
        self.inner.lock().unwrap().resource_limits = ResourceLimitsQosPolicy {
            max_samples,
            max_instances,
            max_samples_per_instance,
        };
        Ok(())
    }

    fn set_time_based_filter(&self, minimum_separation_secs: f64) -> PyResult<()> {
        self.inner.lock().unwrap().time_based_filter = TimeBasedFilterQosPolicy {
            minimum_separation: duration_from_secs_or_infinite(minimum_separation_secs),
        };
        Ok(())
    }

    fn set_reader_data_lifecycle(
        &self,
        autopurge_nowriter_samples_delay_secs: f64,
        autopurge_disposed_samples_delay_secs: f64,
    ) -> PyResult<()> {
        self.inner.lock().unwrap().reader_data_lifecycle = ReaderDataLifecycleQosPolicy {
            autopurge_nowriter_samples_delay: duration_from_secs_or_infinite(
                autopurge_nowriter_samples_delay_secs,
            ),
            autopurge_disposed_samples_delay: duration_from_secs_or_infinite(
                autopurge_disposed_samples_delay_secs,
            ),
        };
        Ok(())
    }

    fn set_user_data(&self, data: Vec<u8>) -> PyResult<()> {
        self.inner.lock().unwrap().user_data = UserDataQosPolicy { value: data };
        Ok(())
    }

    fn set_topic_data(&self, data: Vec<u8>) -> PyResult<()> {
        self.inner.lock().unwrap().topic_data = TopicDataQosPolicy { value: data };
        Ok(())
    }

    fn set_group_data(&self, data: Vec<u8>) -> PyResult<()> {
        self.inner.lock().unwrap().group_data = GroupDataQosPolicy { value: data };
        Ok(())
    }

    // --- Read-only Reflection ---

    fn reliability_kind(&self) -> &'static str {
        match self.inner.lock().unwrap().reliability.kind {
            ReliabilityKind::Reliable => "Reliable",
            ReliabilityKind::BestEffort => "BestEffort",
        }
    }

    fn durability_kind(&self) -> &'static str {
        match self.inner.lock().unwrap().durability.kind {
            DurabilityKind::Volatile => "Volatile",
            DurabilityKind::TransientLocal => "TransientLocal",
            DurabilityKind::Transient => "Transient",
            DurabilityKind::Persistent => "Persistent",
        }
    }

    fn history_kind(&self) -> &'static str {
        match self.inner.lock().unwrap().history.kind {
            HistoryKind::KeepLast => "KeepLast",
            HistoryKind::KeepAll => "KeepAll",
        }
    }

    fn history_depth(&self) -> i32 {
        self.inner.lock().unwrap().history.depth
    }

    /// DATA_REPRESENTATION (DDS-XTypes 1.3 §7.6.3.1.1): the list of
    /// representation ids, `None` when the policy is not set.
    fn data_representation(&self) -> Option<Vec<i16>> {
        self.inner.lock().unwrap().data_representation.clone()
    }

    /// DEADLINE period in seconds; `float('inf')` for INFINITE.
    fn deadline_period_secs(&self) -> f64 {
        secs_of(self.inner.lock().unwrap().deadline.period)
    }
}

// ---------------------------------------------------------------------------
// PyTopicQos
// ---------------------------------------------------------------------------

/// QoS builder for a `Topic` (DDS 1.4 §2.2.2.3.2): the policies a Topic
/// carries, with the defaults of DDS 1.4 §2.2.3 (RELIABILITY BEST_EFFORT,
/// HISTORY KEEP_LAST 1, …). `DATAWRITER_QOS_USE_TOPIC_QOS` /
/// `DATAREADER_QOS_USE_TOPIC_QOS` copy those the endpoint carries as well,
/// TOPIC_DATA excepted, over the endpoint's default (`copy_from_topic_qos`,
/// DDS 1.4 §2.2.2.4.1.17, §2.2.2.5.2.17); of DATA_REPRESENTATION a writer
/// takes the first element, a reader the whole list (DDS-XTypes 1.3
/// §7.6.3.1.1).
#[pyclass(name = "TopicQos", module = "zerodds_py")]
pub struct PyTopicQos {
    pub inner: Mutex<TopicQos>,
}

impl PyTopicQos {
    pub fn cloned_inner(&self) -> TopicQos {
        self.inner.lock().expect("TopicQos lock poisoned").clone()
    }

    /// A Python `TopicQos` holding `qos`: what `get_qos` and
    /// `get_default_topic_qos` return.
    pub fn from_qos(qos: TopicQos) -> Self {
        Self {
            inner: Mutex::new(qos),
        }
    }
}

#[pymethods]
impl PyTopicQos {
    #[new]
    fn new() -> Self {
        Self::from_qos(TopicQos::default())
    }

    fn set_durability(&self, kind: &str) -> PyResult<()> {
        let k = parse_durability_kind(kind)?;
        self.inner.lock().unwrap().durability = DurabilityQosPolicy { kind: k };
        Ok(())
    }

    fn set_durability_service(
        &self,
        cleanup_delay_secs: f64,
        history_kind: &str,
        history_depth: i32,
        max_samples: i32,
        max_instances: i32,
        max_samples_per_instance: i32,
    ) -> PyResult<()> {
        let hk = parse_history_kind(history_kind)?;
        self.inner.lock().unwrap().durability_service = DurabilityServiceQosPolicy {
            service_cleanup_delay: duration_from_secs_or_infinite(cleanup_delay_secs),
            history_kind: hk,
            history_depth,
            max_samples,
            max_instances,
            max_samples_per_instance,
        };
        Ok(())
    }

    fn set_deadline(&self, period_secs: f64) -> PyResult<()> {
        self.inner.lock().unwrap().deadline = DeadlineQosPolicy {
            period: duration_from_secs_or_infinite(period_secs),
        };
        Ok(())
    }

    fn set_latency_budget(&self, duration_secs: f64) -> PyResult<()> {
        self.inner.lock().unwrap().latency_budget = LatencyBudgetQosPolicy {
            duration: duration_from_secs_or_infinite(duration_secs),
        };
        Ok(())
    }

    fn set_liveliness(&self, kind: &str, lease_duration_secs: f64) -> PyResult<()> {
        let k = parse_liveliness_kind(kind)?;
        self.inner.lock().unwrap().liveliness = LivelinessQosPolicy {
            kind: k,
            lease_duration: duration_from_secs_or_infinite(lease_duration_secs),
        };
        Ok(())
    }

    fn set_reliability(&self, kind: &str, max_blocking_time_secs: f64) -> PyResult<()> {
        let k = parse_reliability_kind(kind)?;
        self.inner.lock().unwrap().reliability = ReliabilityQosPolicy {
            kind: k,
            max_blocking_time: duration_from_secs_or_infinite(max_blocking_time_secs),
        };
        Ok(())
    }

    fn set_destination_order(&self, kind: &str) -> PyResult<()> {
        let k = parse_destination_order_kind(kind)?;
        self.inner.lock().unwrap().destination_order = DestinationOrderQosPolicy { kind: k };
        Ok(())
    }

    fn set_history(&self, kind: &str, depth: i32) -> PyResult<()> {
        let k = parse_history_kind(kind)?;
        self.inner.lock().unwrap().history = HistoryQosPolicy { kind: k, depth };
        Ok(())
    }

    fn set_resource_limits(
        &self,
        max_samples: i32,
        max_instances: i32,
        max_samples_per_instance: i32,
    ) -> PyResult<()> {
        self.inner.lock().unwrap().resource_limits = ResourceLimitsQosPolicy {
            max_samples,
            max_instances,
            max_samples_per_instance,
        };
        Ok(())
    }

    fn set_transport_priority(&self, value: i32) -> PyResult<()> {
        self.inner.lock().unwrap().transport_priority = TransportPriorityQosPolicy { value };
        Ok(())
    }

    fn set_lifespan(&self, duration_secs: f64) -> PyResult<()> {
        self.inner.lock().unwrap().lifespan = LifespanQosPolicy {
            duration: duration_from_secs_or_infinite(duration_secs),
        };
        Ok(())
    }

    fn set_ownership(&self, kind: &str) -> PyResult<()> {
        let k = parse_ownership_kind(kind)?;
        self.inner.lock().unwrap().ownership = OwnershipQosPolicy { kind: k };
        Ok(())
    }

    fn set_topic_data(&self, data: Vec<u8>) -> PyResult<()> {
        self.inner.lock().unwrap().topic_data = TopicDataQosPolicy { value: data };
        Ok(())
    }

    /// DATA_REPRESENTATION (DDS-XTypes 1.3 §7.6.3.1.1): representation ids
    /// (XCDR = 0, XML = 1, XCDR2 = 2), `None` for the policy unset.
    #[pyo3(signature = (ids))]
    fn set_data_representation(&self, ids: Option<Vec<i16>>) -> PyResult<()> {
        self.inner.lock().unwrap().data_representation = ids;
        Ok(())
    }

    // --- Read-only Reflection ---

    fn reliability_kind(&self) -> &'static str {
        match self.inner.lock().unwrap().reliability.kind {
            ReliabilityKind::Reliable => "Reliable",
            ReliabilityKind::BestEffort => "BestEffort",
        }
    }

    fn durability_kind(&self) -> &'static str {
        match self.inner.lock().unwrap().durability.kind {
            DurabilityKind::Volatile => "Volatile",
            DurabilityKind::TransientLocal => "TransientLocal",
            DurabilityKind::Transient => "Transient",
            DurabilityKind::Persistent => "Persistent",
        }
    }

    fn history_kind(&self) -> &'static str {
        match self.inner.lock().unwrap().history.kind {
            HistoryKind::KeepLast => "KeepLast",
            HistoryKind::KeepAll => "KeepAll",
        }
    }

    fn history_depth(&self) -> i32 {
        self.inner.lock().unwrap().history.depth
    }

    /// DEADLINE period in seconds; `float('inf')` for INFINITE.
    fn deadline_period_secs(&self) -> f64 {
        secs_of(self.inner.lock().unwrap().deadline.period)
    }

    /// DATA_REPRESENTATION: the list of representation ids, `None` when
    /// the policy is not set.
    fn data_representation(&self) -> Option<Vec<i16>> {
        self.inner.lock().unwrap().data_representation.clone()
    }

    fn topic_data(&self) -> Vec<u8> {
        self.inner.lock().unwrap().topic_data.value.clone()
    }
}

// ---------------------------------------------------------------------------
// The placeholders of DDS 1.4 §2.3.3
// ---------------------------------------------------------------------------

/// Which placeholder of DDS 1.4 §2.3.3 a [`PyQosPlaceholder`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Placeholder {
    TopicDefault,
    WriterDefault,
    WriterUseTopicQos,
    ReaderDefault,
    ReaderUseTopicQos,
}

impl Placeholder {
    const ALL: [Self; 5] = [
        Self::TopicDefault,
        Self::WriterDefault,
        Self::WriterUseTopicQos,
        Self::ReaderDefault,
        Self::ReaderUseTopicQos,
    ];

    /// The name of the constant in DDS 1.4 §2.3.3 and in the module.
    const fn name(self) -> &'static str {
        match self {
            Self::TopicDefault => "TOPIC_QOS_DEFAULT",
            Self::WriterDefault => "DATAWRITER_QOS_DEFAULT",
            Self::WriterUseTopicQos => "DATAWRITER_QOS_USE_TOPIC_QOS",
            Self::ReaderDefault => "DATAREADER_QOS_DEFAULT",
            Self::ReaderUseTopicQos => "DATAREADER_QOS_USE_TOPIC_QOS",
        }
    }
}

/// A QoS placeholder of DDS 1.4 §2.3.3, taken where a `TopicQos`,
/// `DataWriterQos` or `DataReaderQos` is taken. The five instances are the
/// module constants `TOPIC_QOS_DEFAULT`, `DATAWRITER_QOS_DEFAULT`,
/// `DATAWRITER_QOS_USE_TOPIC_QOS`, `DATAREADER_QOS_DEFAULT` and
/// `DATAREADER_QOS_USE_TOPIC_QOS`; the class has no constructor.
///
/// - `TOPIC_QOS_DEFAULT`: the default Topic QoS the DomainParticipant holds
///   at the call (`set_default_topic_qos`).
/// - `*_QOS_DEFAULT`: the default QoS the Publisher or Subscriber holds at
///   the call (`set_default_datawriter_qos` / `set_default_datareader_qos`);
///   with the runtime setting `dcps.endpoint_qos_from_topic` that default
///   with the Topic QoS copied over it.
/// - `*_QOS_USE_TOPIC_QOS`: that default with the Topic QoS copied over it
///   (`copy_from_topic_qos`), for `create_*` only.
#[pyclass(name = "QosPlaceholder", module = "zerodds_py", frozen, eq, hash)]
#[derive(PartialEq, Eq, Hash)]
pub struct PyQosPlaceholder {
    kind: Placeholder,
}

#[pymethods]
impl PyQosPlaceholder {
    /// The name of the constant, e.g. `"DATAWRITER_QOS_DEFAULT"`.
    #[getter]
    fn name(&self) -> &'static str {
        self.kind.name()
    }

    fn __repr__(&self) -> &'static str {
        self.kind.name()
    }
}

/// Adds the five placeholders to the module, by their names.
pub fn add_placeholders(m: &Bound<'_, PyModule>) -> PyResult<()> {
    for kind in Placeholder::ALL {
        m.add(kind.name(), PyQosPlaceholder { kind })?;
    }
    Ok(())
}

/// The placeholder `qos` is, `None` for any other object.
fn placeholder_of(qos: &Bound<'_, PyAny>) -> Option<Placeholder> {
    qos.cast::<PyQosPlaceholder>().ok().map(|p| p.get().kind)
}

/// The QoS argument of a `create_*_topic` and of `set_default_topic_qos`
/// (DDS 1.4 §2.2.2.2.1.5, §2.2.2.2.1.24): no QoS or `TOPIC_QOS_DEFAULT` is
/// `QosArg::Default`, a `TopicQos` that value.
pub fn topic_qos_arg(qos: Option<&Bound<'_, PyAny>>) -> PyResult<QosArg<TopicQos>> {
    let Some(qos) = qos else {
        return Ok(QosArg::Default);
    };
    if let Ok(value) = qos.cast::<PyTopicQos>() {
        return Ok(QosArg::Value(value.borrow().cloned_inner()));
    }
    match placeholder_of(qos) {
        Some(Placeholder::TopicDefault) => Ok(QosArg::Default),
        Some(other) => Err(PyValueError::new_err(format!(
            "{} is no Topic QoS",
            other.name()
        ))),
        None => Err(PyTypeError::new_err(
            "expected a TopicQos or TOPIC_QOS_DEFAULT",
        )),
    }
}

/// The QoS argument of a `create_*_writer` (DDS 1.4 §2.2.2.4.1.5): no QoS
/// or `DATAWRITER_QOS_DEFAULT` is the default, `DATAWRITER_QOS_USE_TOPIC_QOS`
/// the default with the Topic QoS over it, a `DataWriterQos` that value.
pub fn writer_qos_arg(qos: Option<&Bound<'_, PyAny>>) -> PyResult<EndpointQosArg<DataWriterQos>> {
    let Some(qos) = qos else {
        return Ok(EndpointQosArg::Default);
    };
    if let Ok(value) = qos.cast::<PyDataWriterQos>() {
        return Ok(EndpointQosArg::Value(value.borrow().cloned_inner()));
    }
    match placeholder_of(qos) {
        Some(Placeholder::WriterDefault) => Ok(EndpointQosArg::Default),
        Some(Placeholder::WriterUseTopicQos) => Ok(EndpointQosArg::UseTopicQos),
        Some(other) => Err(PyValueError::new_err(format!(
            "{} is no DataWriter QoS",
            other.name()
        ))),
        None => Err(PyTypeError::new_err(
            "expected a DataWriterQos, DATAWRITER_QOS_DEFAULT or DATAWRITER_QOS_USE_TOPIC_QOS",
        )),
    }
}

/// The QoS argument of a `create_*_reader` (DDS 1.4 §2.2.2.5.2.5), as
/// [`writer_qos_arg`].
pub fn reader_qos_arg(qos: Option<&Bound<'_, PyAny>>) -> PyResult<EndpointQosArg<DataReaderQos>> {
    let Some(qos) = qos else {
        return Ok(EndpointQosArg::Default);
    };
    if let Ok(value) = qos.cast::<PyDataReaderQos>() {
        return Ok(EndpointQosArg::Value(value.borrow().cloned_inner()));
    }
    match placeholder_of(qos) {
        Some(Placeholder::ReaderDefault) => Ok(EndpointQosArg::Default),
        Some(Placeholder::ReaderUseTopicQos) => Ok(EndpointQosArg::UseTopicQos),
        Some(other) => Err(PyValueError::new_err(format!(
            "{} is no DataReader QoS",
            other.name()
        ))),
        None => Err(PyTypeError::new_err(
            "expected a DataReaderQos, DATAREADER_QOS_DEFAULT or DATAREADER_QOS_USE_TOPIC_QOS",
        )),
    }
}

/// The argument of `set_default_datawriter_qos` (DDS 1.4 §2.2.2.4.1.15): a
/// `DataWriterQos`, or `DATAWRITER_QOS_DEFAULT` for "the values that would
/// be used if the set_default_datawriter_qos operation had never been
/// called". `DATAWRITER_QOS_USE_TOPIC_QOS` names no QoS without a Topic.
pub fn writer_default_arg(qos: &Bound<'_, PyAny>) -> PyResult<QosArg<DataWriterQos>> {
    match writer_qos_arg(Some(qos))? {
        EndpointQosArg::Value(qos) => Ok(QosArg::Value(qos)),
        EndpointQosArg::Default => Ok(QosArg::Default),
        EndpointQosArg::UseTopicQos => Err(PyValueError::new_err(
            "DATAWRITER_QOS_USE_TOPIC_QOS is an argument of create_datawriter only",
        )),
    }
}

/// The argument of `set_default_datareader_qos` (DDS 1.4 §2.2.2.5.2.15),
/// as [`writer_default_arg`].
pub fn reader_default_arg(qos: &Bound<'_, PyAny>) -> PyResult<QosArg<DataReaderQos>> {
    match reader_qos_arg(Some(qos))? {
        EndpointQosArg::Value(qos) => Ok(QosArg::Value(qos)),
        EndpointQosArg::Default => Ok(QosArg::Default),
        EndpointQosArg::UseTopicQos => Err(PyValueError::new_err(
            "DATAREADER_QOS_USE_TOPIC_QOS is an argument of create_datareader only",
        )),
    }
}
