# Changelog

Format folgt [Keep a Changelog](https://keepachangelog.com/de/1.1.0/),
Versionierung folgt [Semantic Versioning](https://semver.org/lang/de/).

## [Unreleased]

### Changed
- `DdsBackend::create_data_writer` and `DdsBackend::create_data_reader`
  take the `datawriterObjectRepresentation` /
  `datareaderObjectRepresentation` as `body: &[u8]` (DDS-WEB 1.0
  §7.4.5.1, §7.4.6.1: "optionally Qos"). A `<qos>` or `<qos_profile>` in
  it is the QoS of the endpoint; without one the endpoint is created with
  `DATAWRITER_QOS_DEFAULT` / `DATAREADER_QOS_DEFAULT`. Breaking for
  implementors of the trait: the parameter is new.

## [1.0.0-rc.1] — 2026-05-07

Initial release materialization of the **`zerodds-web`** crate as a Layer-7 profile.

### Spec-Referenzen
Siehe `README.md` + `docs/spec-coverage/<spec>.md`.

### Public-API
Siehe `README.md` + `src/lib.rs` Doc-Comments.

### Implementation
OMG DDS-WEB 1.0 (formal/2014-12-01) WebDDS Object Model + REST PSM

### Architektur
- Layer: 7 (Profiles)

### Stabilitaet
All `pub` items are RC1-stable; breaking changes require a major bump.
