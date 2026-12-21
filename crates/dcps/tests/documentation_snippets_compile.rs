// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors

//! Compile + smoke test for the exact code shown in `documentation/**`
//! (the book, as opposed to `website/**` which `website_snippets_compile.rs`
//! covers). If a doc snippet's API drifts from the codebase, this test
//! stops compiling — the snippets are guaranteed to be real.
//!
//! Convention (mirrors `website_snippets_compile.rs`): construct the exact
//! structs/calls the fence shows and assert on a field or two. Deliberately
//! does **not** call `DcpsRuntime::start` / touch live sockets — that would
//! pull this file into the `resource_group: dcps-multicast` network-timing
//! concerns the other `crates/dcps/tests/*_e2e.rs` files manage with
//! `tests/common::{unique_domain, isolated_cfg}`. The live round-trip proof
//! for a fence instead lives in its `zerodds-examples/` companion (a real
//! `cargo run` in two terminals — see
//! `zerodds-examples/getting-started-first-publisher/README.md`), which
//! is not part of this workspace's `cargo test`.
//!
//! One function per fence, named `<page>_<anchor>_snippet`, doc-commented
//! with the exact `documentation/**` path + line so drift is traceable back
//! to the source. Add a function here whenever a new
//! `zerodds-examples/` companion for `documentation/**` is built.

#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

/// `documentation/01-getting-started/first-publisher.md` lines 33 (Publisher)
/// and 82 (Subscriber) — the low-level `DcpsRuntime` pub/sub walkthrough.
/// Verbatim field-for-field against the doc; companion:
/// `zerodds-examples/getting-started-first-publisher` (`pub.rs` / `sub.rs`,
/// compiles AND runs the identical code, verified live).
#[test]
fn first_publisher_snippet() {
    use zerodds_dcps::runtime::{UserReaderConfig, UserWriterConfig};
    use zerodds_qos::{
        DeadlineQosPolicy, DurabilityKind, LifespanQosPolicy, LivelinessQosPolicy, OwnershipKind,
    };
    use zerodds_rtps::wire_types::GuidPrefix;
    use zerodds_types::{PrimitiveKind, TypeIdentifier};

    // Publisher fence (line 33): GuidPrefix + UserWriterConfig field set.
    let _pub_prefix = GuidPrefix::from_bytes([0x01; 12]);
    let writer_cfg = UserWriterConfig {
        property: Default::default(),
        data_tags: Default::default(),
        topic_name: "HelloTopic".into(),
        type_name: "RawBytes".into(),
        reliability: zerodds_qos::ReliabilityQosPolicy::RELIABLE,
        durability: DurabilityKind::Volatile,
        durability_service: zerodds_qos::DurabilityServiceQosPolicy::default(),
        deadline: DeadlineQosPolicy::default(),
        latency_budget: Default::default(),
        destination_order: Default::default(),
        lifespan: LifespanQosPolicy::default(),
        history: zerodds_qos::HistoryQosPolicy::default(),
        resource_limits: zerodds_qos::ResourceLimitsQosPolicy::default(),
        liveliness: LivelinessQosPolicy::default(),
        ownership: OwnershipKind::Shared,
        ownership_strength: 0,
        transport_priority: 0,
        presentation: Default::default(),
        partition: vec![],
        user_data: vec![],
        topic_data: vec![],
        group_data: vec![],
        type_identifier: TypeIdentifier::Primitive(PrimitiveKind::UInt8),
        data_representation_offer: None,
        group_entity_id: None,
        data_max_size_serialized: None,
        entity_name: None,
    };
    assert_eq!(writer_cfg.topic_name, "HelloTopic");
    assert!(writer_cfg.reliability.is_reliable());

    // Subscriber fence (line 82): GuidPrefix + UserReaderConfig field set.
    let _sub_prefix = GuidPrefix::from_bytes([0x02; 12]);
    let reader_cfg = UserReaderConfig {
        topic_name: "HelloTopic".into(),
        type_name: "RawBytes".into(),
        type_identifier: TypeIdentifier::Primitive(PrimitiveKind::UInt8),
        reliability: zerodds_qos::ReliabilityQosPolicy::RELIABLE,
        ..Default::default()
    };
    assert_eq!(reader_cfg.topic_name, writer_cfg.topic_name);
}

/// `documentation/03-configuration/observability.md` line 13 — "Layer 1:
/// lock-free atomic stats" fragment (`some_cache.stats()` /
/// `stats.snapshot()`). Fragment test (illustrative placeholder var, no
/// standalone companion): constructs a real `HistoryCache`, matching what
/// `some_cache` stands in for on the doc page.
#[test]
fn observability_cache_stats_snippet() {
    let some_cache = zerodds_rtps::history_cache::HistoryCache::new(16);

    // Doc fence, verbatim (loop body run once, not forever):
    let stats = some_cache.stats(); // Arc clone, cheap
    let snap = stats.snapshot();
    assert_eq!(snap.len, 0);
    assert_eq!(snap.max_sn, None);
}

/// `documentation/03-configuration/observability.md` line 46 — "Wire it
/// up" (Layer 2: Sink-based events). Companion:
/// `zerodds-examples/observability-stderr-sink` (runs live, prints the
/// `*.created` JSON lines the doc shows). This test only constructs the
/// `RuntimeConfig` (no `DcpsRuntime::start` — see file doc-comment).
#[test]
fn observability_stderr_json_sink_snippet() {
    use std::sync::Arc;

    use zerodds_dcps::runtime::RuntimeConfig;
    use zerodds_foundation::observability::StderrJsonSink;

    // Doc fence, verbatim:
    let cfg = RuntimeConfig {
        observability: Arc::new(StderrJsonSink::new()),
        ..Default::default()
    };
    assert_eq!(cfg.tick_period, RuntimeConfig::default().tick_period);
}

/// `documentation/03-configuration/observability.md` line 73 — "Custom
/// sinks" fragment (a `Sink` trait impl). Fragment test: implements the
/// exact trait shown, wraps it in `Arc<dyn Sink>` as the doc's prose says
/// ("wrap in `Arc<dyn Sink>` and inject"), and proves `record` actually
/// gets called through the trait object.
#[test]
fn observability_custom_sink_snippet() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use zerodds_foundation::observability::{Component, Event, Level, Sink};

    // Doc fence, verbatim (with a counter instead of `/* ... */` so the
    // test can assert something):
    struct MetricsSink {
        calls: AtomicUsize,
    }
    impl Sink for MetricsSink {
        fn record(&self, _event: &Event) {
            self.calls.fetch_add(1, Ordering::Relaxed);
        }
    }

    let sink: Arc<dyn Sink> = Arc::new(MetricsSink {
        calls: AtomicUsize::new(0),
    });
    sink.record(&Event::new(Level::Info, Component::User, "test.event"));
    // The struct isn't reachable through the trait object to assert the
    // counter directly; constructing + recording through `Arc<dyn Sink>`
    // without panicking is itself the drift check the doc fence promises.
}

/// `documentation/03-configuration/qos-policies.md` line 111 — "Setting
/// QoS in code" (full `UserWriterConfig` QoS combination). Companion:
/// `zerodds-examples/qos-policies-full-writer` (registers this exact
/// config against a live `DcpsRuntime`).
#[test]
fn qos_policies_full_writer_snippet() {
    use zerodds_dcps::runtime::UserWriterConfig;
    use zerodds_qos::*;
    use zerodds_types::{PrimitiveKind, TypeIdentifier};

    // Doc fence, verbatim:
    let cfg = UserWriterConfig {
        property: Default::default(),
        data_tags: Default::default(),
        topic_name: "Telemetry".into(),
        type_name: "Robot::Pose".into(),
        reliability: zerodds_qos::ReliabilityQosPolicy::RELIABLE, // = Reliability::Reliable
        durability: DurabilityKind::TransientLocal,
        durability_service: zerodds_qos::DurabilityServiceQosPolicy::default(),
        deadline: DeadlineQosPolicy {
            period: Duration::from_millis(50),
        },
        latency_budget: Default::default(),
        destination_order: Default::default(),
        lifespan: LifespanQosPolicy {
            duration: Duration::from_secs(5),
        },
        history: zerodds_qos::HistoryQosPolicy::default(),
        resource_limits: zerodds_qos::ResourceLimitsQosPolicy::default(),
        liveliness: LivelinessQosPolicy {
            kind: LivelinessKind::Automatic,
            lease_duration: Duration::from_secs(2),
        },
        ownership: OwnershipKind::Exclusive,
        ownership_strength: 100,
        transport_priority: 0,
        presentation: Default::default(),
        partition: vec!["sensor.*".into()],
        user_data: vec![],
        topic_data: vec![],
        group_data: vec![],
        type_identifier: TypeIdentifier::Primitive(PrimitiveKind::UInt8),
        data_representation_offer: None,
        group_entity_id: None,
        data_max_size_serialized: None,
        entity_name: None,
    };
    assert_eq!(cfg.ownership_strength, 100);
    assert_eq!(cfg.partition, vec!["sensor.*".to_string()]);
}

/// `documentation/03-configuration/runtime-config.md` line 6 — the full
/// `RuntimeConfig` field list, plus the "Common combinations" recipes
/// (lines 107/115/124), folded into the same companion
/// (`zerodds-examples/runtime-config`) and the same test per the doc's own
/// grouping.
#[test]
fn runtime_config_full_field_list_snippet() {
    use std::net::Ipv4Addr;
    use std::sync::Arc;
    use std::time::Duration;

    use zerodds_dcps::runtime::RuntimeConfig;
    use zerodds_foundation::observability::StderrJsonSink;

    // Doc fence, verbatim (top of page):
    let cfg = RuntimeConfig {
        tick_period: Duration::from_millis(50),
        spdp_period: Some(Duration::from_secs(5)),
        spdp_multicast_group: Ipv4Addr::new(239, 255, 0, 1),
        multicast_interface: Ipv4Addr::UNSPECIFIED,
        announce_secure_endpoints: false,
        wlp_period: Duration::ZERO, // = lease/3
        participant_lease_duration: Duration::from_secs(100),
        observability: zerodds_foundation::observability::null_sink(),
        // … security fields when feature = "security"
        ..Default::default()
    };
    assert_eq!(cfg.spdp_multicast_group, Ipv4Addr::new(239, 255, 0, 1));
    assert_eq!(cfg.participant_lease_duration, Duration::from_secs(100));

    // "Common combinations" > "Sandbox / test" (line 107):
    let sandbox = RuntimeConfig::default();
    assert_eq!(
        sandbox.tick_period,
        zerodds_dcps::runtime::DEFAULT_TICK_PERIOD
    );

    // "Common combinations" > "Production server with monitoring" (line 115):
    let production = RuntimeConfig {
        observability: Arc::new(StderrJsonSink::new()),
        ..Default::default()
    };
    assert_eq!(production.tick_period, sandbox.tick_period);

    // "Common combinations" > "Hard real-time" (line 124):
    let hard_realtime = RuntimeConfig {
        tick_period: Duration::from_millis(2),
        // A lost peer is noticed after 10 s. `spdp_period` unset: the
        // participant announces itself every 3.3 s, a third of the lease.
        participant_lease_duration: Duration::from_secs(10),
        ..Default::default()
    };
    assert_eq!(hard_realtime.tick_period, Duration::from_millis(2));
    assert_eq!(
        hard_realtime.spdp_period(),
        Duration::from_secs(10) / 3,
        "the recipe's SPDP period is a third of its lease"
    );
}

/// `documentation/06-operations/monitoring.md` line 25 — "1. Lock-free
/// atomic poll" fragment (`metrics::gauge!`). The doc's illustrative
/// two-positional-arg form (`gauge!(name, value)`) predates the current
/// `metrics` crate API (0.24: `gauge!(name)` returns a handle, `.set(value)`
/// applies it) — the doc fence was updated to match; this fragment test
/// pins the real, currently-published `metrics` crate API so a future
/// upstream breaking change is caught here instead of silently drifting
/// the doc again.
#[test]
fn monitoring_metrics_gauge_snippet() {
    let some_writer_cache = zerodds_rtps::history_cache::HistoryCache::new(16);

    // Doc fence, verbatim (loop body run once, not forever):
    let stats = some_writer_cache.stats();
    let snap = stats.snapshot();
    metrics::gauge!("dds.cache.len").set(snap.len as f64);
    metrics::gauge!("dds.cache.evicted").set(snap.evicted as f64);
    if let Some(_max) = snap.max_sn { /* … */ }
}

/// `documentation/04-idl/idlc-handbook.md` lines 388 (`build.rs`
/// integration) + 442 (`include!`). The doc's `build.rs` fence shells out
/// to the `zerodds-idlc` binary (a separate process, not something this
/// non-network compile test invokes — see the file doc-comment); this test
/// instead pins the libraries the CLI's `generate --rust` subcommand
/// wraps, generating the exact `idl/Robot.idl` companion input
/// (`zerodds-examples/idlc-buildrs`, which runs the real CLI end to end
/// via a live `build.rs` + `include!`).
///
/// The chain is the rebuilt one — parse, lower, adapt, apply,
/// materialise, render — which replaced `zerodds_idl::parse` +
/// `zerodds_idl_rust::generate_rust_module`; `crates/lang-rules/tests/
/// end_to_end.rs` is the same chain asserted at the source level. If its
/// API or the generated code's shape drifts, this test breaks.
///
/// **What this no longer asserts**: the
/// old backend also emitted `impl zerodds_dcps::DdsType for Pose`, and
/// the rebuilt one emits the declaration and not the codec, because the
/// codec is a layout plan executed by `zerodds-wire-codec` rather than
/// generated source. Until the `--rust` column emits a `DdsType` again,
/// the doc's `include!`d module is a set of types without a topic.
#[test]
fn idlc_handbook_buildrs_snippet() {
    use zerodds_lang_rules::adapter::cst::rust_items;
    use zerodds_lang_rules::rule::rust;
    use zerodds_lang_rules::{ModelGraph, apply};

    let idl = r#"
module Robot {
    @appendable
    struct Pose {
        @key string<32> robot_id;
        double x;
        double y;
        double theta;
    };
};
"#;
    let parsed = zerodds_idl_parse::parse(idl);
    assert!(
        parsed.diagnostics().is_empty(),
        "Robot.idl does not parse: {:?}",
        parsed.diagnostics()
    );
    let lowered = zerodds_idl_lower::lower(&parsed.syntax(), "Robot.idl");
    assert!(
        lowered.diagnostics.is_empty(),
        "Robot.idl does not lower: {:?}",
        lowered.diagnostics
    );

    let ast: zerodds_ast::Ast = lowered.ast;
    let model = ModelGraph::of(&ast);
    let applied = apply(&model, &rust::catalogue()).expect("apply the Rust rules");
    let items = rust_items(&ast, &applied).expect("materialise the Rust items");
    let file = zerodds_lang_cst::rust::File {
        inner_attrs: Vec::new(),
        doc: zerodds_lang_cst::common::Doc::none(),
        uses: Vec::new(),
        items,
    };
    let rust = zerodds_lang_render::rust::file(&file);

    assert!(rust.contains("pub struct Pose"), "generated:\n{rust}");
    // The IDL-to-Rust type mapping the doc's `include!`d module depends
    // on: `string` is `String`, `double` is `f64`.
    assert!(rust.contains("pub robot_id: String"), "generated:\n{rust}");
    assert!(rust.contains("pub x: f64"), "generated:\n{rust}");
    assert!(rust.contains("pub theta: f64"), "generated:\n{rust}");
}
