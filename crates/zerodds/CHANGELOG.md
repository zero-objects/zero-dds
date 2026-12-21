# Changelog — `zerodds`

Format follows [Keep a Changelog](https://keepachangelog.com/de/1.1.0/),
versioning follows [Semantic Versioning](https://semver.org/lang/de/).

Up to 1.0.0-rc.7 the package was `zerodds-rs` in `crates/rs`; the entries
below the first section are that package's.

## [Unreleased]

### Removed (projector arc 40, K2, GitHub #80, decision #16859)
- BREAKING: the feature `build`, the optional dependency `zerodds-build`
  and the module `zerodds::build`, with the contract target
  `tests/contract_build.rs`. `zerodds-build` is named under
  `[build-dependencies]` itself; it finds `zerodds` in the manifest of the
  crate being built and writes the paths of the generated code through it
  without `runtime_path("::zerodds")`.

### Changed (projector arc 39, K19, GitHub #80, way L3)
- The README's section on the C library: `zerodds-c-api` has no Rust
  library any more; a crate that calls the C functions depends on
  `zerodds-c-ffi`.

### Changed (projector arc 39, K19, GitHub #80)
- The package is `zerodds` (`crates/zerodds`), the crate `zerodds`; it was
  `zerodds-rs` (`crates/rs`). The Rust API Guidelines: "Crate names should
  not use -rs or -rust as a suffix or prefix."
- Every dependency but `zerodds-wire` and `zerodds-float128` is behind a
  feature. Default: `dcps` and `metrics`. `zerodds-recorder` and
  `zerodds-monitor` were fixed dependencies and are the features `recorder`
  and `monitor`.
- `aio` is `dds_async`, behind the feature `async`.
- Safety class STANDARD, `#![forbid(unsafe_code)]` (was SAFE in the crate
  docs, `#![deny(unsafe_code)]`).

### Added (projector arc 39, K19, GitHub #80)
- Modules `wire` and `float128` (always), `codec` (`derive`), `build`
  (`build`), `flatdata` (`flatdata`), `xml`, `rpc`; at
  the top level `DdsType` and `WireRepr` as derives (`derive`) and
  `FlatStruct` as trait and derive (`flatdata`).
- Features `std`, `dcps`, `metrics`, `async`, `tokio`, `derive`, `build`,
  `security`, `fips`, `wolfcrypt`, `shm`, `uds`, `tsn`, `flatdata`,
  `iceoryx2`, `rt`, `xml`, `rpc`, `recorder`, `monitor`. Without `std` the
  crate is `no_std`.
- `[package.metadata.docs.rs]` with every feature that builds without a
  system library.
- Contract targets for every dependency, `[package.metadata.crate-tier]`
  with one feature run.

### Added (zerodds-rs)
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

