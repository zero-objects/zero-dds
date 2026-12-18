// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! Contract of `zerodds` with `zerodds-qos`
//! (projector #5601, "Crate tier").
//!
//! What this crate uses of `zerodds-qos` (`src/lib.rs`): the whole crate,
//! re-exported as `zerodds::qos` behind the feature `dcps`, and
//! `Duration` at the top level.
//!
//! What it relies on: the re-exported items are the `zerodds-qos` items
//! themselves, and the request/offered rule of a policy answers through
//! the facade as in the crate.
//!
//! Oracles: the identity of the re-exported items (`TypeId`); DDS 1.4
//! §2.2.3, the RxO table: RELIABILITY is compatible when the offered kind
//! is at least the requested one (`BEST_EFFORT < RELIABLE`), DEADLINE when
//! the offered period is at most the requested one.

#![allow(missing_docs)]

use core::any::TypeId;

use zerodds::qos::{DeadlineQosPolicy, ReliabilityKind, ReliabilityQosPolicy};

#[test]
fn the_qos_module_is_zerodds_qos_itself() {
    assert_eq!(
        TypeId::of::<zerodds::qos::ReliabilityQosPolicy>(),
        TypeId::of::<zerodds_qos::ReliabilityQosPolicy>()
    );
    assert_eq!(
        TypeId::of::<zerodds::Duration>(),
        TypeId::of::<zerodds_qos::Duration>()
    );
}

#[test]
fn dds_2_2_3_request_offered_through_the_facade() {
    let reliable = ReliabilityQosPolicy {
        kind: ReliabilityKind::Reliable,
        ..ReliabilityQosPolicy::default()
    };
    let best_effort = ReliabilityQosPolicy {
        kind: ReliabilityKind::BestEffort,
        ..ReliabilityQosPolicy::default()
    };
    assert!(reliable.is_compatible_with(best_effort));
    assert!(!best_effort.is_compatible_with(reliable));

    let fast = DeadlineQosPolicy {
        period: zerodds::Duration::from_millis(10),
    };
    let slow = DeadlineQosPolicy {
        period: zerodds::Duration::from_millis(100),
    };
    assert!(fast.is_compatible_with(slow));
    assert!(!slow.is_compatible_with(fast));
}
