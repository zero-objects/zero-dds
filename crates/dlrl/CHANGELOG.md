# Changelog

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
versioning follows [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Changed
- `register_all_for_pubsub` creates the DataWriters and DataReaders of a
  Cache with `DATAWRITER_QOS_DEFAULT` / `DATAREADER_QOS_DEFAULT` (DDS 1.4
  §2.2.2.4.1.5, §2.2.2.5.2.5), where it passed `DataWriterQos::default()`
  and a RELIABLE `DataReaderQos::default()` as values. A default set on
  `the_publisher` / `the_subscriber` before `register_all_for_pubsub`
  is the QoS they are created with; with the runtime setting
  `dcps.endpoint_qos_from_topic` the Topic QoS (`set_topic_qos`,
  `set_new_topic_qos`, or the QoS of a Topic the DomainParticipant has)
  is copied over that default. `create_cache` sets the default DataReader
  QoS of the Subscriber to RELIABLE, so the readers are RELIABLE as before.
  With `dcps.endpoint_qos_from_topic` the Topic QoS wins, RELIABILITY
  included: a Topic without a RELIABLE QoS (`set_topic_qos`) gives
  BEST_EFFORT DataWriters and DataReaders, the default of a Topic in DDS.
  DDS 1.2 §8.1.5.3 leaves the QoS of these entities to the application;
  setting it between `register_all_for_pubsub` and `enable_all_for_pubsub`
  works as before.

## [1.0.0-rc.1] — 2026-05-07

Initial release materialization of the **`zerodds-dlrl`** crate as a layer-7 profile.

### Spec references
See `README.md` + `docs/spec-coverage/<spec>.md`.

### Public API
See `README.md` + `src/lib.rs` doc comments.

### Implementation
DDS Data-Local-Reconstruction-Layer (DLRL) — DDS 1.4 §2.2 + §B

### Architecture
- Layer: 7 (Profiles)

### Stability
All `pub` items are RC1-stable; breaking changes require a major bump.
