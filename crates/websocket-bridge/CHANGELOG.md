# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), versioning follows [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Changed

- The subprotocols are `zerodds-ws-bridge-1.0` and `zerodds-ws-bridge-1.0+json`
  (zerodds-ws-bridge-1.0 §4.1). Their names were `zerodds-ws-bridge/1.0` and
  `zerodds-ws-bridge/1.0+json`, which are no tokens of RFC 6455 §4.1 (`/` is a
  separator): Python's `websockets` refused to connect with them, and the
  `WebSocket` constructor of the WHATWG standard throws for such a name
  (read in the standard, not measured).
- The JSON text frames follow zerodds-ws-bridge-1.0 §4.3 and §4.4. A client
  that asks for `zerodds-ws-bridge-1.0+json` gets a sample frame per DDS
  sample, `{"topic","op":"publish","key_hash","data","timestamp_ns"}` with
  the sample as JSON in `data`, and a `dispose` or `unregister` frame per
  marker; it publishes with `data` and disposes or unregisters by
  `key_hash` or the key members of `data`. The control messages are
  `subscribe` and `unsubscribe` with a list of `topics`, `ping`, answered
  with `subscribed`, `pong` and `{"op":"error","code","message"}`. Before,
  the daemon sent `{"op":"notify","topic","data"}` with the body's bytes as
  text or as an array of numbers, took `subscribe` with one `topic`, and
  wrote a text frame it could not read into DDS as it was.
- `topics[].idl_file`: the IDL file that declares the topic's type. The
  daemon reads and writes the JSON samples with it and keys the topic's
  reader and writer when the type has a key member; a JSON-mode client of a
  topic without it gets an error 415.
- A dispose or an unregister reaches the clients: as the binary frame's
  flag bit 0 or bit 2 (bit 2 is new in the spec) with the key holder, or as
  the JSON op. Before, the daemon dropped them.
- Every error frame is `{"op":"error","code","message"}` (§4.4); the
  `reason` and `topic` fields are gone.

### Removed

- The module `dds_bridge` (`BridgeOp`, `parse_op`, `Notification`,
  `render_notification`, `SubscriptionRegistry`, `BridgeError`): the JSON
  form it read and wrote was not the spec's.

### Fixed

- The samples of the JSON frames and the KeyHashes are in the
  participant's `wire.codec_dialect` (`TopicType::in_dialect`), the dialect
  the daemon's DataReader reads and hashes in (zerodds-ws-bridge-1.0 §4.3,
  §6). Before, they were in the specification's dialect whatever the
  runtime's was.
- A client's `dispose` and `unregister` of a topic with key carry the
  instance's serialized key beside the KeyHash (zerodds-ws-bridge-1.0 §6;
  DDSI-RTPS 2.5 §9.4.5.3): the daemon's DataWriter has the topic's type
  (`set_user_writer_key_support`). Before, the marker carried the KeyHash
  alone, which Fast DDS, Cyclone and OpenDDS do not read as a dispose.
- `qos.history` of a topic is also the HISTORY of the daemon's DataWriter
  (zerodds-ws-bridge-1.0 §6; DDS 1.4 §2.2.3.4, §2.2.3.18): KEEP_LAST(N)
  keeps N samples per instance, KEEP_ALL every sample, for a late-joining
  TRANSIENT_LOCAL DataReader. Before, the writer kept the runtime's
  default of one sample per instance.
- A client's binary sample of a topic whose `idl_file` declares a key goes
  into DDS with the KeyHash of its instance (zerodds-ws-bridge-1.0 §4.3,
  §6; DDSI-RTPS 2.5 §9.6.4.8). The daemon reads the key members of the
  sample in the format and byte order of the frame's header
  (`zerodds_wire_codec::key_of_sample` with layout plans kept per topic
  type, the other members stepped over) and hashes them with
  `TopicType::key_hash`, the function the JSON sample frames use, so both
  paths name the same instance for the same value. A sample whose key
  members do not read is answered with an error frame 422 and not written.
  Before, a binary sample went out without a KeyHash: it named no instance,
  was not kept for later subscribers (KEEP_LAST per instance) and started
  no deadline, and each one counted
  in `zerodds_ws_bridge_errors_total` with the log event
  `sample_without_key_hash`. A binary sample of a topic without key or
  without `idl_file` is written as before and counts no error.
  `TopicType::key_hash_of_body` and `TopicType::name` are new. The requests
  of the key read and of the KeyHash are made once per topic type.
- A DDS sample without `PID_KEY_HASH` on a topic whose `idl_file` declares
  a key names its instance (zerodds-ws-bridge-1.0 §6; DDSI-RTPS 2.5
  §8.7.10: a DataReader that receives no key hash computes it from the
  data). The daemon gives the topic's DataReader a type support built from
  the topic's type (`SerializedTypeSupport::create_type_support`,
  `DcpsRuntime::set_user_reader_key_support`); the reader computes the
  KeyHash once per sample that arrives without one, and reads the key of a
  dispose or an unregister without one from its serialized key. Before,
  such a sample (Eclipse Cyclone DDS 11.0.1 sends none) was not kept for
  later subscribers, started no deadline and counted in
  `zerodds_ws_bridge_errors_total`. A topic whose reader gets no type
  support logs `key_support_unavailable` at the start and keeps the
  previous behaviour.

## [1.0.0-rc.2] — 2026-05-15

Hotfix for two bugs that made `zerodds-ws-bridged` unusable in
production-like deployments. ZeroCollab Wave 2b had been deferred to
the workaround "YAML instead of CLI" — with rc.2 both paths work.

### Fixed

- **CLI merge:** `bin/zerodds-ws-bridged.rs::run()` previously merged only
  `--listen`, `--domain` and `--log-level` from the parsed `CliArgs`
  into the `DaemonConfig`. `--topic`, `--auth-token`, `--tls-cert`,
  `--tls-key` and `--metrics` stayed no-op. Spec §2 says "the CLI
  overrides file values" — which only held partially. Fix: `apply_cli_overrides`
  extracted as a testable function; `--topic` additive with
  `default_ws_path`/`type_name=name`/`direction="bidir"` (Spec §5);
  `--auth-token` implies `auth_mode="bearer"`; `--tls-cert`/`--tls-key`
  implies `tls_enabled=true`; `--metrics` implies
  `metrics_enabled=true`. Eight unit tests in the bin crate. (GitHub #1, PR #5.)

- **yaml.example did not match the parser schema:** The shipped
  `packaging/linux/configs/ws-bridged.yaml.example` had
  nested top-level keys (`participant:`, `websocket:`,
  `routes:`, `observability:`). The parser expects flat keys
  (`listen/domain/log_level/tls/auth/acl/metrics/topics` per Spec §3)
  and ignored unknown keys silently → the bridge booted
  with defaults. Example rewritten, spec §-ref corrected from §4 (wire) to
  §3 (config file format). New integration test
  `tests/example_yaml_loadback.rs` includes the shipped
  example yaml via `include_str!` and runs it through
  `DaemonConfig::load_from_str` — drift surfaces immediately as a
  test failure instead of only in the field. (GitHub #3, PR #5.)

### Added

- **Parser WARN for unknown top-level keys:**
  `DaemonConfig::load_from_str` no longer ignores unknown keys
  silently, but emits a WARN line on stderr with a
  hint about the expected keys and spec-ref §3. Forward compatibility
  is kept (no `ConfigError`). A unit test freezes the semantics.

## [1.0.0-rc.1] — 2026-05-06

Initial release materialization of the `zerodds-websocket-bridge` crate.

### Spec references

- **RFC 6455** (WebSocket): §3 (URI), §4 (opening handshake), §5.2 (base framing protocol), §5.3 (client-to-server masking), §6 (send/receive algorithm), §7.4 (status codes), §8.1 (UTF-8 handling), §9 (extensions + subprotocols).
- **RFC 7692** (permessage-deflate): compression extension for WebSocket.

### Public-API

**Frame/Codec (`frame` + `codec` + `masking`):**
- `Frame { fin, rsv1, rsv2, rsv3, opcode, mask, payload }`, `Opcode::{Continuation, Text, Binary, Close, Ping, Pong}`.
- `encode(&Frame, &mut Vec<u8>)`, `decode(&[u8]) -> Result<(Frame, usize), CodecError>`, `CodecError`.
- `apply_mask(payload, mask_key)`, `generate_masking_key`, `MaskingKeyProvider` (Trait), `InsecureSplitmixProvider`, `ClosureMaskingKeyProvider`.

**Handshake (`handshake` module):**
- `WEBSOCKET_GUID`, `WEBSOCKET_VERSION`.
- `ClientHandshake`, `ServerHandshake`, `HandshakeError`.
- `compute_accept`, `parse_client_request`, `build_server_response`, `render_server_response`.

**Negotiation (`negotiation` module):**
- `ExtensionOffer`, `parse_extensions`, `parse_subprotocols`, `select_subprotocol`.
- `SUBPROTOCOL_HEADER`, `EXTENSIONS_HEADER`.

**Close (`close` module):**
- `CloseCode`, `ClosePayload`, `StatusCodeRange`.
- `encode_close_payload`, `decode_close_payload`.
- `classify_status_code`, `is_forbidden_on_wire`, `validate_wire_status_code`.

**permessage-deflate (`permessage_deflate` module):**
- `PermessageDeflateParams { server_no_context_takeover, client_no_context_takeover, server_max_window_bits, client_max_window_bits }`.
- `parse_offer`, `render_accept`, `NegotiationError`.
- `append_tail`, `strip_tail`, `DEFLATE_TAIL` (`[0x00, 0x00, 0xFF, 0xFF]`).

**URI (`uri` module):**
- `WebSocketUri`, `parse_websocket_uri`, `default_port`, `is_local_loopback`, `resource_name`, `UriError`.

**UTF-8 (`utf8` module):**
- `StreamingValidator`, `validate as validate_utf8`, `Utf8Error`.

**DDS bridge (`dds_bridge` module):**
- `BridgeOp::{Subscribe, Unsubscribe, Publish}`, `BridgeError`.
- `Notification`, `SubscriptionRegistry`.
- `parse_op`, `render_notification`.

**Message (`message` module):**
- §6.1 / §6.2 send / receive algorithm with fragmentation reassembly.

### Implementation

`encode`/`decode` implements the WebSocket wire format §5.2 exactly, including the spec requirement "Payload-Length MUST be encoded in the minimum number of bytes" (the decoder rejects non-minimal encoding when, e.g., a 16-bit length is used even though 7-bit would suffice).

`compute_accept` realizes §4.2.2 step 5: SHA1(`client_key` + WEBSOCKET_GUID), Base64-encoded. The WebSocket GUID `258EAFA5-E914-47DA-95CA-C5AB0DC85B11` is exposed as a constant.

`StreamingValidator` is an incremental UTF-8 validator that can be fed byte-by-byte (for text frames where the payload may be fragmented across multiple frames); it rejects surrogates (D800-DFFF), overlong encodings, and code points > 0x10FFFF.

`PermessageDeflateParams` only parses and renders the negotiation headers — the actual compression is delegated by the caller to `flate2` or another zlib bridge (no_std-compatible; permessage-deflate itself is negotiated spec-conformantly in the crate).

`#![forbid(unsafe_code)]` is set. `extern crate alloc;`.

### Architecture

- **Layer:** 5 (bridges).
- **Dependencies (in):** none (substrate crate). Only `core` + `alloc`.
- **Dependents (out):** (planned) DDS web gateway / browser endpoint layer.
- **Feature flags:** `std` (default), `alloc` (via std).

### Stability

- Public API: RC1-stable.
- Wire format: fixed by RFC 6455 / RFC 7692.
- Error discriminants: stable; new discriminants are major-additive.

### Added — daemon wireup

- Cross-cutting daemon runtime: the `daemon` feature enables
  Prometheus metrics (§8.2), the catalog/healthz/metrics admin endpoint
  (§5.2), a signal watcher for graceful shutdown (§9.2), and the
  OTLP span exporter (§8.3).
- Bridge security: TLS acceptor (rustls 0.23 ServerConnection wrapping
  of TcpStream) + auth modes + topic ACL via the `zerodds-bridge-security`
  substrate (bridge spec §7.1/§7.2/§7.3); SIGHUP hook for
  TLS cert hot-reload via `RotatingTlsConfig`.
- Cross-vendor interop: `cross_vendor.rs` module for conformance
  tests against external WebSocket implementations.
- DDS QoS → WebSocket behavior translation in `qos_translation`
  (bridge spec §6).
