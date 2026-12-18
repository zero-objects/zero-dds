// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! Contract of `zerodds` with `zerodds-monitor`
//! (projector #5601, "Crate tier").
//!
//! What this crate uses of `zerodds-monitor` (`src/lib.rs`): the whole
//! crate, re-exported as `zerodds::monitor` behind the feature `monitor`,
//! with its default features (`std`, `prometheus-server`).
//!
//! What it relies on: the re-exported items are the `zerodds-monitor` items
//! themselves, and a counter registered through them is in the Prometheus
//! text the registry renders.
//!
//! Oracles: the identity of the re-exported items (`TypeId`); the
//! Prometheus text exposition format 0.0.4: a `# TYPE <name> counter` line,
//! then `<name> <value>` for a counter without labels.

#![allow(missing_docs)]

use core::any::TypeId;

use zerodds::monitor::{Labels, Registry};

#[test]
fn the_monitor_module_is_zerodds_monitor_itself() {
    assert_eq!(
        TypeId::of::<zerodds::monitor::Registry>(),
        TypeId::of::<zerodds_monitor::Registry>()
    );
}

#[test]
fn prometheus_0_0_4_a_counter_registered_through_the_facade_is_rendered() {
    let registry = Registry::new();
    registry
        .counter("facade_samples_total", Labels::new())
        .add(3);
    let text = registry.render_prometheus();
    assert!(
        text.contains("# TYPE facade_samples_total counter\n"),
        "{text}"
    );
    assert!(text.contains("facade_samples_total 3\n"), "{text}");
}
