# 03 – Configuration

Every knob ZeroDDS exposes, organised by what you tune and when.

## Sub-stations

- [Runtime config](runtime-config.md) — `RuntimeConfig` fields,
  domain ID, tick period, multicast group, lease duration.
- [QoS policies](qos-policies.md) — Reliability, Durability,
  History, Deadline, Liveliness, Lifespan, Ownership, Partition,
  Resource-Limits, full reference per policy.
- [Transport](transport.md) — UDP / TCP / SHM / UDS / TSN —
  pick the right transport for your topology.
- [Security](security.md) — Governance + Permissions XML, plugin
  config, certificate management.
- [Observability](observability.md) — Sink injection, atomic
  stats, OTel bridge.

## Configuration matrix

When you change one knob you often have to think about another.
This is the cheat-sheet:

| Goal | Knobs to set |
|---|---|
| Lossless reliable delivery | `Reliability=Reliable`, `History=KeepAll`, `ResourceLimits.max_samples` high |
| Late-joining replay | `Durability=TransientLocal`, `History=KeepLast(N)` |
| Hard real-time | `tick_period=5ms`, `RealtimeFifo{50}` via `zerodds-rt-linux`, `History=KeepLast(1)`, `BestEffort` |
| Cross-vendor interop | RTPS 2.1 vendor handling enabled (default) |
| Audit trail | `RuntimeConfig.observability = StderrJsonSink::new()` |
| Production crypto | enable `security` feature, configure governance + permissions XML, deploy CA chain |

## Defaults

ZeroDDS defaults match the OMG DDS 1.4 and DDSI-RTPS 2.5 defaults
wherever there is one: KeepLast depth = 1 (`HistoryQosPolicy::default()`),
and an SPDP period of 30 s (`spdp_period`, `DEFAULT_SPDP_PERIOD` in
`crates/dcps/src/runtime.rs`; DDSI-RTPS 2.5 §9.6.2.4, `resendPeriod =
{30, 0}`), which a participant lease below 90 s lowers to a third of
the lease, at least 100 ms (`default_spdp_period_for`). Where the spec
defers to vendor choice, ZeroDDS picks its own, e.g. `tick_period` =
5 ms (`DEFAULT_TICK_PERIOD`).

## Source of truth

This documentation describes what the knobs do; the actual
defaults live in `RuntimeConfig::default()` and the various
`*QosPolicy::default()` impls. When in doubt, read the rustdoc.
