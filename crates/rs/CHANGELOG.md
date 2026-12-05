# Changelog

Format follows [Keep a Changelog](https://keepachangelog.com/de/1.1.0/),
versioning follows [Semantic Versioning](https://semver.org/lang/de/).

## [Unreleased]

### Added
- Top-level re-exports of the QoS argument of every `create_*` and its
  placeholders (DDS 1.4 §2.3.3): `QosArg`, `EndpointQosArg`,
  `PARTICIPANT_QOS_DEFAULT`, `TOPIC_QOS_DEFAULT`, `PUBLISHER_QOS_DEFAULT`,
  `SUBSCRIBER_QOS_DEFAULT`, `DATAWRITER_QOS_DEFAULT`,
  `DATAREADER_QOS_DEFAULT`, `DATAWRITER_QOS_USE_TOPIC_QOS`,
  `DATAREADER_QOS_USE_TOPIC_QOS`. They were reachable only as
  `zerodds_rs::dcps::…`.

### Changed
- The crate example creates its entities with the `*_QOS_DEFAULT`
  placeholders: `DataWriterQos::default()` is a value and is taken as it
  is, so neither a default set with `set_default_datawriter_qos` nor
  `dcps.endpoint_qos_from_topic` applies to it (DDS 1.4 §2.2.2.4.1.5).

## [1.0.0-rc.1] — 2026-05-07

Initial release materialization of the **`zerodds-rs`** crate as a Layer-6 PSM/binding.

### Spec references
- OMG DDS 1.4 §2.2.2 + DDS-PSM-Cxx 1.0 §7.5: PSM API surface
- ZeroDDS vendor spec `zerodds-c-api-1.0` (C-FFI foundation)

### Public API
See `README.md` + `src/lib.rs` doc comments + the associated coverage doc.

### Implementation
Idiomatic Rust SDK, async/await, streams

### Architecture
- Layer: 6 (PSMs / bindings)
- Dependencies (in): `zerodds-c-api` (foundation) + language-specific helper crates
- Dependents (out): application code

### Stability
All `pub` items are RC1-stable; breaking changes require a major bump.

