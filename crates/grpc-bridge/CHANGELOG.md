# Changelog

Format follows [Keep a Changelog](https://keepachangelog.com/de/1.1.0/), versioning follows [Semantic Versioning](https://semver.org/lang/de/).

## [Unreleased]

### Changed

- `grpc-timeout` is the deadline of a call and no longer the LIFESPAN of
  its samples (spec §4.3, §6; projector arc 39, #15363, #15550). A
  `Publish` or `PublishOne` without the metadata `zerodds-lifespan-ms`
  writes with the topic's DataWriter (`qos.lifespan_ms`). The daemon took
  the `grpc-timeout`, rounded up to whole seconds, as the lifespan and
  wrote with a DataWriter of that lifespan; grpcio sends `10S` or `10100m`
  for one timeout of 10 s, so consecutive `PublishOne` calls went to two
  DataWriters, and the DDS reader of `grpc_bridge_against_grpcio`
  (`tests/integration/tests/bridges.rs`) received them out of order in the
  weekly run 10304.
- A write of a topic with another DataWriter than the topic's last write
  (the topic's own or one of another `zerodds-lifespan-ms`) waits until the
  reliable readers of the last one acknowledged its samples, at most 1 s
  (`WRITER_CHANGE_WAIT`; twice the default heartbeatResponseDelay of
  DDSI-RTPS 2.5 §8.4.10.1), so that they receive the samples of the topic
  in the order of the writes (spec §6 "Order of the writes of a topic").
  Past the limit the write goes ahead and the daemon logs
  `writer_change_unacknowledged` at `warn`. A write holds a lock of its
  topic, no longer one lock of all topics of the participant; the writes
  of other topics do not wait. `BridgeDds::publish` returns `Written`
  (sequence number and whether the change went unacknowledged). Tests,
  written and not run on the development host:
  `dispatch.rs::grpcbridge_6_grpc_timeout_is_no_lifespan`,
  `dispatch.rs::grpcbridge_6_zerodds_lifespan_ms_is_the_lifespan`,
  `dds_pump.rs::grpcbridge_6_a_change_of_writer_keeps_the_order_of_the_writes`,
  `dds_pump.rs::grpcbridge_6_a_change_of_writer_past_the_limit_writes_and_says_so`;
  `rpc_flows_e2e.rs::grpcbridge_6_lifespan_metadata_reaches_the_writer`
  expects the topic's DataWriter for a call with only `grpc-timeout`, and
  `grpcbridge_6_a_ninth_lifespan_takes_the_place_of_the_least_recently_used`
  sends ten `zerodds-lifespan-ms` values instead of ten `grpc-timeout`
  values.

### Fixed

- The DDS writer and the retaining DDS reader of a topic announce the
  topic's `qos.history` in SEDP (`PID_HISTORY`, GitHub #87, projector arc
  36); they announced KEEP_LAST 1 whatever the topic said.
- The `listening` line names the address the listener bound, and the
  catalog's fallback authority (spec §5.2) is that address: with port 0 in
  `grpc.bind` both named port 0.
- `Sample.cdr_payload` keeps the encapsulation header the sample came under
  (spec §4.4; DDSI-RTPS 2.5 §10.5, DDS-XTypes 1.3 §7.6.3.1.2, Table 60). The
  daemon built it from the XCDR version and the byte order, so a
  `@mutable` (`PL_CDR2`) or `@appendable` (`D_CDR2`) sample went to a stream
  as `CDR2`; the DataWriter of a `Publish` takes the representation, the
  extensibility and the byte order from the header in front of the body
 . The daemon depends on `zerodds-types` (feature `std`).

### Removed

- The feature `cross-vendor-tests`: `tests/cross_vendor.rs` builds with
  `std`; its grpcurl tests are `#[ignore]` in the crate tier and run in the
  integration pillar's job `integration-bridges-vendor`, without the
  `GRPC_GRPCURL` gate that let them pass without running.

## [1.0.0-rc.1] — 2026-05-06

Initial release materialization of the `zerodds-grpc-bridge` crate.

### Spec references

- **gRPC HTTP/2 Protocol** (`grpc.io/docs/what-is-grpc/core-concepts/`): length-prefixed message, `:path` format `/<service>/<method>`, `grpc-timeout` header (H/M/S/m/u/n), `grpc-status` status codes (0..=16), custom metadata (`-bin` suffix → Base64).
- **gRPC-Web Specification**: trailer frame (LPM with compressed-flag MSB=1), content types (`application/grpc-web`, `application/grpc-web+proto`, `application/grpc-web-text`, `application/grpc-web+json`).

### Public API

**Frame (`frame` module):**
- `encode_message(payload: &[u8], compressed: bool) -> Result<Vec<u8>, FrameError>`.
- `decode_message(bytes: &[u8]) -> Result<(u8 /* flag */, Vec<u8>, usize), FrameError>`.
- `FrameError`.

**Path (`path` module):**
- `parse_path(path: &str) -> Result<(&str /* service */, &str /* method */), PathError>`.
- `PathError`.

**Timeout (`timeout` module):**
- `TimeoutUnit::{Hours, Minutes, Seconds, Milliseconds, Microseconds, Nanoseconds}`.
- `encode_timeout(value: u64, unit: TimeoutUnit) -> Result<String, TimeoutError>`.
- `decode_timeout(s: &str) -> Result<(u64, TimeoutUnit), TimeoutError>`.

**Status (`status` module):**
- `Status::{Ok, Cancelled, Unknown, InvalidArgument, DeadlineExceeded, NotFound, AlreadyExists, PermissionDenied, ResourceExhausted, FailedPrecondition, Aborted, OutOfRange, Unimplemented, Internal, Unavailable, DataLoss, Unauthenticated}` (all 17 §"Status" codes).

**Metadata (`metadata` module):**
- `BIN_SUFFIX = "-bin"`.
- `is_binary_header(name) -> bool`.
- `encode_header_value(value: &[u8], binary: bool) -> Result<String, MetadataError>` / `decode_header_value(name, value) -> Result<Vec<u8>, MetadataError>`.
- `encode_base64` / `decode_base64`.
- `request_headers(...)` / `response_headers(...)` — Standard-Header-Sets (incl. `:method=POST`, `content-type`, `te=trailers`).
- `content_types::{GRPC, GRPC_PROTO, GRPC_WEB, GRPC_WEB_PROTO, GRPC_WEB_TEXT, GRPC_WEB_JSON}`.
- `MetadataError`.

**Server (`server` module):**
- `GrpcRequest { service, method, headers, body }`.
- `GrpcResponse { status, headers, body }`.
- `GrpcServer::{new, dispatch}` — skeleton for caller-configured HTTP/2 listeners; the caller hooks its own dispatch logic via a trait closure.

### Implementation

`encode_message` / `decode_message` implements the LPM wire format strictly per spec: `[flag: u8, length: u32 BE, bytes...]`. `flag & 0x80` signals a gRPC-Web trailer frame; `flag & 0x01` signals a compressed body. The decoder rejects when `bytes.len() < 5 + length`.

`parse_path` rejects non-`/<svc>/<method>` forms (e.g. missing slash, wrong number of slashes, empty components).

`encode_timeout` automatically selects the most compact unit bytes; `decode_timeout` accepts all standard units. The spec mandates an 8-digit maximum (e.g. `99999999H`); the encoder rejects oversized values.

Custom metadata: `is_binary_header` checks only the `-bin` suffix (case-insensitive). `encode_header_value` does Base64 when binary, otherwise raw ASCII (rejects non-printable). `decode_header_value` reverses the Base64 encoding.

`GrpcServer` is intentionally a skeleton — the crate ships **no** TCP/TLS/HTTP/2 connection management (the caller handles that via `zerodds-http2`); it provides only the application-layer dispatch hooks.

`#![forbid(unsafe_code)]` is set. `extern crate alloc;`.

### Architecture

- **Layer:** 5 (Bridges).
- **Dependencies (in):** `zerodds-http2` (framing + streams), `zerodds-hpack` (HEADERS compression).
- **Dependents (out):** (planned) DDS-RPC service endpoint layer.
- **Feature flags:** `std` (default), `alloc` (via std).

### Stability

- Public API: RC1-stable.
- Wire format: fixed by gRPC HTTP/2 Protocol + gRPC-Web.
- Error discriminants: stable; new discriminants are major-additive.

### Added — daemon wireup

- Cross-cutting daemon runtime: the `daemon` feature enables
  Prometheus metrics (§8.2), the catalog/healthz/metrics admin endpoint
  (§5.2), a signal watcher for graceful shutdown (§9.2), and an
  OTLP span exporter (§8.3).
- Bridge security: TLS server (rustls 0.23) with ALPN-`h2` + auth modes
  + topic ACL via `zerodds-bridge-security` (bridge spec §7.1/§7.2/§7.3).
- Service codegen helper (`service_gen.rs`) +
  reflection API module (`reflection.rs`) +
  cross-vendor interop module.
- DDS QoS → gRPC behavior translation in `qos_translation`.
