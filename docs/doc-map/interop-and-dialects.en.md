# Interop and dialects

German original: [interop-and-dialects.md](interop-and-dialects.md)

This page describes how ZeroDDS is connected on the wire to a running system of another vendor: domain and ports, discovery, vendor IDs and vendor-specific parameter IDs, type compatibility (TypeObject, TypeLookup, extensibility, XCDR1/XCDR2, big endian), security interop, and all switches that adapt the wire behaviour to a peer. For each switch the page lists name, location (runtime setting, `zerodds-idlc` flag, tool flag, API), values, default, the peer it concerns and evidence. The basis is the code on `main`. Statements that come only from a documentation file or a code comment are marked "(per docs)" or "(per code comment)". Migrating an application is described in [migration.en.md](migration.en.md).

Related pages: [README.en.md](README.en.md) · [architecture.en.md](architecture.en.md) · [crates-core.en.md](crates-core.en.md) · [crates-bridges-services.en.md](crates-bridges-services.en.md) · [crates-languages-codegen.en.md](crates-languages-codegen.en.md) · [config.en.md](config.en.md) · [cli-options.en.md](cli-options.en.md) · [tools-and-man.en.md](tools-and-man.en.md) · [system-setup.en.md](system-setup.en.md) · [security.en.md](security.en.md) · [migration.en.md](migration.en.md) · [interop-and-dialects.en.md](interop-and-dialects.en.md) · [ros2.en.md](ros2.en.md)

## 1 Summary

- **Discovery and ports** follow DDSI-RTPS 2.5 §9.6.1.4.1 without deviation; the parameters PB, DG, PG and d0–d3 of the formula are the settings `ports.*`, their defaults are the specification's values (`crates/rtps/src/wire_types.rs:1015–1154`, `PortMapping::SPEC` at `:1055`; read in `crates/dcps/src/runtime.rs:4450–4467`).
- **Ten runtime settings** adapt the wire to a peer: `wire.data_representation_offer`, `wire.data_representation_match`, `wire.rtps_dialect`, `wire.codec_dialect`, `wire.big_endian`, `wire.long_double_format`, `xtypes.key_member_bounds`, `xtypes.type_consistency_absent`, `xtypes.type_consistency_kind_encoding`, `xtypes.key_must_understand` (`crates/dcps/src/runtime.rs:3034–3238`, table `SETTINGS`). In practice almost only `wire.data_representation_offer` is needed.
- **CDR dialects for generated code.** Generated application code reaches the thirteen dialects (`zerodds_ast_layout::Dialect`) and their axes through `zerodds-idlc generate --dialect <name>` and `--<axis> <value>` (`tools/idlc/src/main.rs:601`) and through `zerodds-build` (`Config::dialect`, `Config::axis`, `crates/zerodds-build/src/lib.rs:283`, `:325`); the default is `specification`. The names and values of the axis flags live once in `crates/ast-layout/src/axes.rs` (`AXES`, 26 flags) and are the same for `wireprobe-zerodds` and the `wireprobe-zerodds-*-gen`. The reflective runtime codecs read and write in the dialect of the setting `wire.codec_dialect` (`ZERODDS_CODEC_DIALECT`, default `specification`): the body check and key derivation for the language bindings (`SerializedTypeSupport`, set in `create_serialized_topic` and when the runtime builds key-hash support), webdds-bridge (gateway and RPC), the ROS 2 dynamic type support (`crates/rmw-zerodds-shim/src/dynamic.rs`, once per process from the same configuration layers), and as the default of `zerodds-spy`/`zerodds-record --dialect`. It is the dialect the application's types were generated in; like `wire.rtps_dialect` it is configured and never inferred from a peer's vendor id. Still in the specification's: `wire-probe::probe`/`unprobe` (shorthand API) and `omg-xtypes-test-main`.
- **The IDL switch relevant for applications** is `zerodds-idlc --default-extensibility` (Cyclone: `final`).
- **Some adaptations happen automatically** based on the peer's vendor ID (OpenDDS handshake, eProsima PID 0x800f, Cyclone ROS services, the vendor-specific SPDP flags of OpenDDS and Cyclone for the TypeConsistencyEnforcement, 3.2) or fixed for all peers (INFO_DST in SEDP and `VolatileSecure`).
- **Measured** live and at the serialisation level are Cyclone DDS 11.0.1, Fast DDS 3.6.1, OpenDDS 3.34.0 and RTI Connext 7.7.0; OpenSplice CE 6.9 live (OMG `dds-rtps`, `-x 1`) and at the serialisation level (191 cells with octets, dialect `opensplice`); HDDS 1.4.8 live (OMG `dds-rtps`) and with `hddsgen` 1.2.0 at the serialisation level (`tools/interop-results/src/systems.rs`, `documentation/07-migration/from-opensplice.md`).

## 2 Domain, ports, discovery

### 2.1 Ports

| Quantity | Value | Formula | Source |
|---|---|---|---|
| SPDP multicast group | `239.255.0.1` | – | `wire_types.rs:1016` (`SPDP_DEFAULT_MULTICAST_ADDRESS`) |
| SPDP multicast port | 7400 + 250·D | `PB + DG·D + d0` | `wire_types.rs:1122` |
| SPDP unicast port | 7410 + 250·D + 2·P | `PB + DG·D + d1 + PG·P` | `wire_types.rs:1132` |
| User multicast port | 7401 + 250·D | `PB + DG·D + d2` | `wire_types.rs:1142` |
| User unicast port | 7411 + 250·D + 2·P | `PB + DG·D + d3 + PG·P` | `wire_types.rs:1152` |

D = domain ID, P = participant index. ZeroDDS takes the first free index 0..119 (`crates/dcps/src/runtime.rs:9147–9165`); if all are taken, it falls back to an ephemeral port and can then only be found via multicast (comment `runtime.rs:9141`). The multicast group can be changed via `discovery.spdp_multicast_group`, PB, DG, PG and d0–d3 via `ports.*`; the table shows the default values.

### 2.2 Discovery settings for foreign networks

| Setting | Environment | Values | Default | Effect |
|---|---|---|---|---|
| `discovery.peers` | `ZERODDS_PEERS` | list of `ip` or `ip:port` | empty | unicast SPDP in addition to multicast; `ip` without a port is expanded to the SPDP unicast ports of the first N indices (`runtime.rs:5114–5162`) |
| `discovery.max_peer_participants` | `ZERODDS_MAX_PEER_PARTICIPANTS` | 1..120 | 10 | N from the row above; counterpart to Cyclone's `MaxAutoParticipantIndex` (comment `runtime.rs:5114`) |
| `discovery.no_multicast` | `ZERODDS_NO_MULTICAST` | `true`/`false` | `false` | not a single SPDP multicast packet (`runtime.rs:1851–1856`) |
| `discovery.multicast_allowlist` | `ZERODDS_MULTICAST_ALLOWLIST` | IPv4 multicast addresses | empty | see [config.en.md](config.en.md) |
| `transport.interface` | `ZERODDS_INTERFACE` | IPv4 address | automatic | all IP sockets bind to this address (comment `runtime.rs:9143–9146`, comparison with Cyclone `NetworkInterface`) |
| `discovery.initial_announce_count`, `discovery.initial_announce_period_ms` | `ZERODDS_INITIAL_ANNOUNCE_*` | integers | 10, 200 ms (`runtime.rs:253–256`) | SPDP sequence at startup |
| `discovery.spdp_period_ms` | `ZERODDS_SPDP_PERIOD_MS` | ms > 0 | 30000 (`runtime.rs:166`); with a lease below 90 s a third of the lease, at least 100 ms (`default_spdp_period_for`, `:6557`; in Rust `RuntimeConfig::spdp_period()`) | SPDP period |
| `discovery.server` | `ZERODDS_DISCOVERY_SERVER` | `true`/`false` | `false` | own SPDP relay; SEDP stays peer-to-peer (`runtime.rs:1858–1868`). No client for the Fast DDS Discovery Server protocol |

Predefined profiles in Rust: `RuntimeConfig::ros_defaults()` (`[XCDR1, XCDR2]`), `RuntimeConfig::multi_robot()` (without multicast, lease 300 s) (`runtime.rs:4872–4922`).

### 2.3 Response to a new SPDP

On the first beacon of a new participant ZeroDDS responds immediately. Axis `SpdpResponseTargets` (`crates/rtps/src/dialect.rs`):

| Value | Target | Who needs it |
|---|---|---|
| `AnnouncedLocatorsAndBeaconSource` (default) | announced locators and sender address | OpenDDS 3.34.0 under `rtps_protection != NONE`; measured 0/5 with the other value, 5/5 with this one (per code comment) |
| `AnnouncedLocatorsOnly` | announced locators only | relay and NAT scenarios; Cyclone and Fast DDS are reached with both values (26/26, per code comment) |

Set via `wire.rtps_dialect` (6.1.3): `cyclone` and `fastdds` select `AnnouncedLocatorsOnly`, `maximally-interoperable` and `opendds` the default.

## 3 Vendor IDs and vendor-specific parameter IDs

### 3.1 Vendor IDs

| Constant | Value | Source |
|---|---|---|
| `VendorId::ZERODDS` | `0x01F0` (interim value, not on the OMG list) | `crates/rtps/src/wire_types.rs:87–101` |
| `VendorId::OPENDDS` | `0x0103` | `wire_types.rs:104` |
| `VendorId::FASTDDS` | `0x010F` | `wire_types.rs:107` |
| `VendorId::CYCLONE` | `0x0110` | `wire_types.rs:110` |
| RTI | `0x0101`, only in tests (`crates/rtps/src/publication_data.rs:1977`, `:2032`) | – |

### 3.2 Vendor-specific PIDs

DDSI-RTPS 2.5 §9.4.2.11.2 Table 9.6 assigns the range from `0x8000` to all vendors in common; such a PID means what the sending vendor defines (`crates/rtps/src/parameter_list.rs:761`, `publication_data.rs:1216–1236`).

| PID | Name | Direction | Rule | Source |
|---|---|---|---|---|
| `0x8001` | `SHM_LOCATOR` | ZeroDDS writes it into its own announcements; no reader in the code (per code comment) | same-host locator, without must-understand bit | `parameter_list.rs:231–247` |
| `0x8002` | `PID_ZERODDS_TYPE_ID` | ZeroDDS writes it only under its own vendor ID; read only from `VendorId::ZERODDS` | RTI 7.7.0 sends its own `0x8002`; formerly read as `TK_BOOLEAN`, all RTI endpoints rejected | `publication_data.rs:689–706`, `:1004–1043`, `subscription_data.rs:482` |
| `0x800f` | eProsima `PID_RELATED_SAMPLE_IDENTITY` | ZeroDDS writes it next to `0x0083` in every reply with a reference; read only from Fast DDS and ZeroDDS | Fast DDS 2.6 reads only `0x800f` | `crates/rtps/src/inline_qos.rs:119–127`, `crates/dcps/src/runtime.rs:11167–11175`, `:17854–17862` |
| `0x801c` | Cyclone `PID_CYCLONE_REQUESTS_KEYHASH` | ZeroDDS does not send it; when `PID_KEY_HASH` is missing, the reader computes the KeyHash from its type | Cyclone sends `PID_KEY_HASH` only to readers with this PID | `crates/dcps/src/runtime.rs:25692` (`compute_alive_key_material`) |
| `0xB005` | OpenDDS `PID_OPENDDS_PARTICIPANT_FLAGS` | ZeroDDS reads it in SPDP only under the OpenDDS vendor ID (`0x0103`) and does not write it | bit `0x10` (`PFLAGS_XTYPES_TYPE_CONSISTENCY_KIND`): `TypeConsistencyKind` numbered as Annex D does; without the bit ZeroDDS reads the PID 0x0074 of this participant's readers with 1 = DISALLOW, 2 = ALLOW (6.1.8). OpenDDS 3.34.0 sends 3 (capture `crates/discovery/tests/fixtures/vendor-discovery/opendds.frames`) | `crates/rtps/src/vendor_participant_flags.rs`, `crates/discovery/src/spdp.rs` |
| `0x8007` | Cyclone `PID_ADLINK_PARTICIPANT_VERSION_INFO` | ZeroDDS reads its second word (`flags`) in SPDP only under the Eclipse vendor ID (`0x0110`) and does not write it | bit `0x40` (`DDSI_CYCLONE_FL_DISCOVERY_TCE_DISALLOW`, Cyclone with PR #2517): a reader without PID 0x0074 is DISALLOW_TYPE_COERCION, without the bit ALLOW_TYPE_COERCION (6.1.6). Cyclone DDS 11.0.1 sends `flags` = 0 (capture `…/vendor-discovery/cyclone.frames`) | `crates/rtps/src/vendor_participant_flags.rs`, `crates/discovery/src/spdp.rs` |
| `0x0D00` | `PID_VENDOR_TRACE_CONTEXT` | ZeroDDS writes it, in the standard range without must-understand bit | foreign receivers ignore it | `parameter_list.rs:257–263` |

Must-understand: an unknown PID with bit `0x4000` discards the message (`parameter_list.rs:758`, `validate_must_understand_in_data_pipeline` in `crates/rtps/src/datagram.rs:743`, `:789`, `:896`). `PID_DOMAIN_TAG` (`0x4014`) is a standard PID: ZeroDDS sends it when `discovery.domain_tag` is set and ignores participants with a different tag (`participant_data.rs`, `handle_spdp_datagram`).

### 3.3 Where the vendor ID controls behaviour

The rule for RTPS dialects is "configured, never inferred" (`crates/rtps/src/dialect.rs`, module header; `runtime.rs:11539–11547`). Independently of that, the code reads the vendor ID at these places:

| Location | Condition | Effect |
|---|---|---|
| `publication_data.rs:1027`, `subscription_data.rs:482` | peer ≠ ZeroDDS | `0x8002` is not read, type identity from `PID_TYPE_INFORMATION` |
| `runtime.rs:11170–11175` (`speaks_eprosima_pids`) | peer = Fast DDS or ZeroDDS | `0x800f` is read as related sample identity |
| `crates/discovery/src/security/stack.rs:1098–1103` (`prime_plugin`, called in `begin_handshake_with` `:1025` and `on_stateless_message` `:1694`) | peer = OpenDDS, only with `security.algo_name_nul: by_vendor` | NUL-terminated `c.dsign_algo`/`c.kagree_algo` in the handshake; the default `spec` writes the NUL for every peer (`crates/security/src/vendor_forms.rs:47–53`) |
| `crates/rmw-zerodds-shim/src/services.rs:425–433`, `:891` | server = Cyclone | ROS 2 service special path for `rmw_cyclonedds` |
| `crates/discovery/src/sedp/stack.rs` (`on_participant_discovered`), `crates/dcps/src/runtime.rs` (`remote_reader_consistency`, `AbsentTypeConsistency::policy_for`) | peer = OpenDDS or Cyclone, flags from `0xB005`/`0x8007` (3.2) | numbering of `TypeConsistencyKind` in the PID 0x0074 of its subscriptions; with `xtypes.type_consistency_absent: vendor` (the default) the policy of one of its readers without PID 0x0074 (6.1.6, 6.1.8) |

## 4 Type compatibility

### 4.1 TypeObject and TypeLookup

- ZeroDDS announces type information when the writer or reader was created with a TypeObject (Rust `DdsType`, C `*_create_typed`). The plain C functions `*_create` announce `TypeIdentifier::None` (`crates/zerodds-c-api/README.md`, "Type model").
- Foreign announcements: `PID_TYPE_INFORMATION` is translated into a comparable `TypeIdentifier`; on a parse error the raw block is kept and the match layer reports it (`publication_data.rs:1046–1055`).
- TypeLookup server and client run in every `DcpsRuntime` (`runtime.rs:8372–8381`, `:9560–9562`). The server returns the closure of all dependencies named by hash, because RTI Connext 7.7.0 requests the COMPLETE form and expects the dependencies with it (`crates/discovery/src/type_lookup/server.rs:116–286`, per code comment). Cyclone evidence: the `(TypeLookup)` cells of `tests/interop/ci/run_vendor.sh cyclone`; locally `crates/discovery/tests/type_lookup_requests.rs`, `cyclone_typelookup_responder.rs`.
- TypeLookup requests (XTypes 1.3 §7.6.3.3.4, OMG issue DDSXTY14-53: the specification leaves open whose GUID the `instanceName` holds): the server compares the first 24 hexadecimal digits behind `dds.builtin.TOS.` without regard to case and does not read what follows (`type_lookup_request_addressee` in `crates/dcps/src/runtime.rs`). A request naming the GUID prefix of this participant or of the sender is answered. Forms: ZeroDDS `<prefix>000001c1` (ENTITYID_PARTICIPANT), Fast DDS `<prefix>000003c2` or `<prefix>000004c2`, the entity id of the SEDP writer that announced the endpoint (per code comment), Dust DDS 0.16.0 the sender's prefix (measured); OpenDDS `master` (#5319) compares the first 24 digits as well (per code comment). 24 zeros name no participant: such a request is answered only when the server knows one of the types asked for (`TypeLookupServer::knows_any`, `crates/discovery/src/type_lookup/server.rs`) and otherwise passed over with the event `typelookup.request.ignored`. Another prefix, or a name without 24 hexadecimal digits, is refused. Tests: `crates/dcps/src/runtime.rs::tests::xtypes_7_6_3_3_4_a_request_naming_this_prefix_or_its_sender_is_for_this_service`, `…::xtypes_7_6_3_3_4_a_request_naming_the_null_guid_is_answered_only_for_a_known_type`, `…::xtypes_7_6_3_3_4_a_type_lookup_request_naming_a_foreign_prefix_is_refused`, `crates/dcps/tests/type_lookup_e2e.rs::xtypes_7_6_3_3_4_a_request_naming_the_null_guid_is_answered_only_for_a_known_type`.
- OpenDDS requires complete XTypes information from the remote writer by default; against ZeroDDS writers without a TypeObject, `use_xtypes=no` must be set there (comment `tests/perf/dds-roundtrip-bench/opendds_rtps.ini`).
- Key members and `IS_MUST_UNDERSTAND`: XTypes 1.3 §7.2.2.4.4.4.8 makes every key member must-understand, and DDS-XTypes 1.4 Beta 1 §7.3.3.4 (resolution of DDSXTY14-64) encodes that in the flag; ZeroDDS sets it. The `idlc` of Cyclone DDS 0.10.5 sets it, that of 11.0.1 and of `master` does not (measured on the OMG suite's `ShapeType.color`: `0x31` and `0x21`); against a Cyclone reader built with its type library, which announces no PID 0x0074, see 6.1.6 and 6.1.7. The type support fastddsgen generates for Fast DDS 3.6.1 and opendds_idl for OpenDDS 3.35 set it only when `@must_understand` is written (measured with `@final struct KeyedPointA { @key long id; long value; }`: both readers announce the same minimal identifier, OpenDDS's getTypes reply carries member flags `0x0021`), OpenDDS's reader announces no PID 0x0074 under the default policy; Fast DDS writes it for every reader, with ALLOW_TYPE_COERCION and the policy's defaults (SEDP capture in `crates/discovery/tests/fixtures/vendor-discovery/`, comment on `TypeConsistencyEnforcement::to_bytes_le` in `crates/types/src/qos.rs`). A ZeroDDS writer that announces its TypeInformation refused both readers under the former default `xtypes.type_consistency_absent: disallow` (measured; for the OpenDDS reader `DISALLOW_TYPE_COERCION`, the minimal identifiers differ; why the Fast DDS reader was refused although it announces ALLOW_TYPE_COERCION is not recorded here) and matches them with `xtypes.key_must_understand: implied` (6.1.7) or with `@must_understand` on the key in the peer's IDL (`tools/dispose-reader/fastdds/KeyedPointA.idl`, `…/opendds/KeyedPointA.idl`). Under the default `vendor` the OpenDDS reader is ALLOW_TYPE_COERCION (6.1.6); whether it then matches without `implied` is not measured. The `shape_main` executables of the OMG `dds-rtps` suite of Fast DDS and OpenDDS announce no TypeInformation and match by type name.
- Key member bounds (XTypes 1.3 Table 19): setting `xtypes.key_member_bounds`, 6.1.5.

### 4.2 Extensibility and encapsulation

The writer sets the encapsulation header according to the first offered format and the declared extensibility (`crates/dcps/src/runtime.rs:714–893`, `crates/dcps/src/publisher.rs:3585–3603`):

| Representation | `@final` | `@appendable` | `@mutable` |
|---|---|---|---|
| XCDR1 LE | `0x0001` CDR_LE | `0x0001` CDR_LE | `0x0003` PL_CDR_LE |
| XCDR2 LE | `0x0007` PLAIN_CDR2_LE | `0x0009` D_CDR2_LE | `0x000b` PL_CDR2_LE |
| Big endian | ID − 1 in each case (`0x0000`, `0x0002`, `0x0006`, `0x0008`, `0x000a`) | | |

The reader decodes according to the received header, including big endian (`crates/dcps/src/subscriber.rs:56–79`). Measured writer forms of the vendors (per docs, `docs/spec-coverage/cross-vendor-validation.md`, "What each writer puts on the wire"): Cyclone `@final` XCDR1, extensible XCDR2; Fast DDS and RTI everything XCDR1, `@mutable` as PL_CDR; OpenDDS everything XCDR2.

Padding at the end of the payload (XTypes 1.3 §7.6.3.1.2): the writer pads to a multiple of four and writes the count into the two lowest bits of the options. The reader takes that count off only where the payload is a multiple of four octets long, and reads 0 otherwise (`padding_present`, `crates/wire-codec/src/decode.rs`). OpenDDS up to 3.34 sets the count without writing the octets: a `@final struct { octet x; }` arrives as `00 07 00 03 AB` and was dropped before this change; OpenDDS `master` (#5306) and Fast CDR read it the same way (per code comment). On a payload that is a multiple of four, a count the body cannot hold is refused. Tests: `crates/wire-codec/src/decode.rs::padding_tests::padding_is_counted_only_where_it_can_be_present`, `crates/dcps/tests/contract_wire_codec.rs::xtypes_7_6_3_1_2_the_padding_count_ends_the_data_where_it_can_be_padding`, `crates/wire-probe/tests/vendor_bytes.rs::xtypes_7_4_3_5_3_a_reader_that_is_told_the_padding_count_stops_at_the_data`, `crates/dcps/src/runtime.rs::tests::xtypes_7_6_3_1_2_strip_user_encap_reads_an_unaligned_body_whose_count_exceeds_it`.

### 4.3 Data representation

- A writer serialises each sample once, in the first element of its offer list (`crates/rtps/src/publication_data.rs:75–94`). A writer therefore cannot serve an XCDR1-only reader and an XCDR2-only reader at the same time (per docs, `cross-vendor-validation.md`).
- Default `[XCDR1]` (XTypes 1.3 §7.6.3.1.1; `[XCDR1, XCDR2]` is a setting): fits readers with the DDS default list `[XCDR1]` (Cyclone and Fast DDS `shape_main`, RTI DataReader). A reader that accepts only XCDR2 (Cyclone `shape_main -x 2`) does not match; case `N1` in `tools/dcps-shapes-interop.sh:249–255`.
- A runtime from the C API (`zerodds_runtime_create*`) offers `[XCDR2, XCDR1]`, because its callers hand it XCDR2 bytes (`ffi_data_representation_offer`, `crates/zerodds-c-ffi/src/lib.rs`). A Fast DDS 3.6.1 reader with default QoS sends no `PID_DATA_REPRESENTATION`, so it requests XCDR only, and does not match such a writer (measured); XTypes 1.3 §7.6.3.1.1 requires a reader of version 1.2 or later to request XCDR2. Remedy on the Fast DDS side: add `XCDR2_DATA_REPRESENTATION` to `representation()` (`tools/dispose-reader/fastdds/reader.cpp`).
- Per writer or reader: `DataWriterQos.data_representation`, `DataReaderQos.data_representation` (`Option<Vec<i16>>`, `crates/dcps/src/qos.rs:74`, `:235`).

### 4.4 Byte order

All vendors write little endian on x86. ZeroDDS always reads big endian and writes it with `wire.big_endian` (6.1.4). Cross-check per docs: Cyclone 59/59, Fast DDS 60/60, OpenDDS 40/40, RTI 60/60 decode ZeroDDS big endian (`cross-vendor-validation.md`, "Big-endian axis").

### 4.5 `long double`

DDS-XTypes 1.3 §7.4.1.1.1 Table 31 makes FLOAT128 IEEE 754 binary128 (16 octets, alignment 8, 4 under XCDR2); OpenDDS `master` (#5311) and Cyclone DDS 11.1.0 write that (per code comment, `crates/wire/src/long_double.rs`). OpenDDS up to 3.34 and Fast DDS (Fast CDR) on x86-64 write the x87 80-bit extended value in octets 0 to 9 and six filler octets, with the same size and alignment (per code comment). The stream does not show the form; a reader of the other form reads a different value without an error. ZeroDDS writes and reads binary128; `wire.long_double_format: x87` (6.1.9) switches the process to the x87 form. Under binary128 the runtime reports a received value whose octets look like x87 once per process with the event `sample.long_double.x87_suspected` (a heuristic, `zerodds_wire::long_double::binary128_looks_like_x87`). A TypeObject stays binary128.

## 5 Security interop

Details in [security.en.md](security.en.md). For connecting to a foreign system:

- Same identity CA, same governance and permissions documents in OMG format; ZeroDDS loads them e.g. via `security.enclave_dir` (SROS2 layout, `runtime.rs:2326–2340`).
- Handshake role: the smaller GUID initiates (comment `crates/discovery/src/security/stack.rs:925–928`, checked against Cyclone).
- Automatic and cannot be switched off: INFO_DST before every directed SEDP datagram (`crates/discovery/src/sedp/writer.rs:565–597`) and before every `VolatileSecure` datagram, because Cyclone's filtered `VolatileSecure` reader matches on the full GUID (`crates/discovery/src/security/volatile_secure.rs:91–94`).
- Measured matrix (per docs, `docs/spec-coverage/cross-vendor-validation.md`, "DDS-Security, cross-vendor"): ZeroDDS↔Cyclone secured in both directions; ZeroDDS↔OpenDDS for the rich type; ZeroDDS↔Fast DDS only with RSA identity certificates; RTI not measured (licence).
- projector #10376 ("The gaps"): no cell starts two secured participants from one governance/permissions set and checks a decoded sample.

## 6 Switches that adapt the wire to a peer

### 6.1 Runtime settings

Location: `zerodds.yaml`/`zerodds.d/`, environment, `--set path=value`; precedence default < environment < file < flag (`runtime.rs:3013–3024`). Invalid values in a file prevent startup and report the location (`runtime.rs:3521–3579`). Invalid values only in the environment fall back to the default; for `wire.rtps_dialect` the runtime then reports `config.rtps_dialect.unknown` on the observability sink (`runtime.rs:5030–5074`, `:9446–9458`).

In Rust the settings are the fields of `RuntimeConfig`. A field whose value, unset, follows another field holds `None` until its setting or the program sets it, and is resolved where the runtime uses it, by the method of the same name: `minimal_type_flags_kept()`, `hash_id()`, `key_must_understand_declared()`, `component_hash_without_dheader()`, `component_dependents_as_members()` and with them `type_object_form()` follow `codec_dialect`; `key_must_understand()` and `non_final_writers_offer_xcdr2()` follow `codec_dialect` and `rtps_dialect`; `rtps_behaviour()` follows `rtps_dialect`; `spdp_period()` follows `participant_lease_duration`. A dialect set in code, `RuntimeConfig { codec_dialect: Dialect::Cyclone, ..RuntimeConfig::from_standard_paths()? }`, therefore gives what `wire.codec_dialect: cyclone` gives. Before GitHub #79 was fixed the loader resolved these fields, and the same struct update moved only the numbering of union branches. A field set to `Some(..)` wins over the dialect. `data_representation_offer` is resolved when the settings are read, because `xtypes.beta` is no field; where `wire.data_representation_offer` is set, the loader also sets `non_final_writers_offer_xcdr2: Some(false)`. An offer set in code leaves the dialect's `[XCDR2]` for non-final writers in place. Test: `crates/dcps/tests/runtime_config_follows_dialect.rs`.

#### 6.1.1 `wire.data_representation_offer`

| | |
|---|---|
| Environment | `ZERODDS_DATA_REPR_OFFER` |
| Values | `XCDR1`, `XCDR2`, as comma list or YAML list, order is significant |
| Default | `XCDR1` (`DEFAULT_OFFER`, `publication_data.rs`) |
| Effect | offer list in SEDP; first element = format of every sample |
| Peer | `[XCDR2]` for readers that accept only XCDR2 (Cyclone with `-x 2`); default for RTI, Fast DDS, Cyclone default, ROS 2 |
| Dialect | Unset and `wire.rtps_dialect: cyclone` or `wire.codec_dialect: cyclone`/`cyclone-11.0`/`ros-cyclone`: a writer of an `@appendable` or `@mutable` type without a DataRepresentation of its own offers `[XCDR2]` and writes XCDR2 (`RuntimeConfig::non_final_writers_offer_xcdr2()`, resolved when the writer is created, so a dialect set in code moves it too); a Cyclone 11.0.1 reader of such a type requests XCDR2. Set, this value wins over the dialect; an offer set in code (`RuntimeConfig::data_representation_offer`) does not, `non_final_writers_offer_xcdr2: Some(false)` does |
| XTypes 1.4 Beta | Unset and `xtypes.beta: true` (`ZERODDS_XTYPES_BETA`): default `[XCDR2]` for every writer, `@final` included, after DDS-XTypes 1.4 Beta 1 (ptc/2026-02-06) §7.6.3.1.1 "Shall default to announce the XCDR2 representation identifier" (GitHub #76); test `crates/dcps/tests/writer_data_representation_dialect.rs`. Set, this value wins |
| Evidence | `tools/dcps-shapes-interop.sh` cases M1–M16 and N1; `crates/dcps/tests/sedp_data_representation_pid.rs`; test `crates/dcps/tests/runtime_config_layering.rs:302–316` |
| Special case | The C API sets the ROS list for `zerodds_runtime_create_ros_defaults` when the value is not set (`crates/zerodds-c-ffi/src/lib.rs:1087`) |

#### 6.1.2 `wire.data_representation_match`

| | |
|---|---|
| Environment | `ZERODDS_DATA_REPR_MATCH` |
| Values | `strict` (XTypes 1.3 §7.6.3.1.1: the writer's offered representation in the reader list), `tolerant` (any overlap) |
| Default | `strict`, the clause (`runtime.rs:4653–4658`; `DataRepMatchMode::default()`, `publication_data.rs:129`) |
| Effect | only on the reader side; on the writer side both modes decide the same, because the writer sends only its first element (comment `publication_data.rs:102–126`) |
| Peer | none measured; `tolerant` serves a remote writer whose first offered element is missing from the reader list while a later one is in it |
| Evidence | `runtime_config_layering.rs:888` (`xtypes_7_6_3_4_1_the_xtypes_defaults_and_each_has_a_named_way_back`), `sedp_data_representation_pid.rs:387`; OMG `Test_DataRepresentation_0..3` with `strict` against Connext, Cyclone, Fast DDS, both directions: 24/24 (Linux test host) |

#### 6.1.3 `wire.rtps_dialect`

| | |
|---|---|
| Environment | `ZERODDS_RTPS_DIALECT` |
| Values | `maximally-interoperable`, `cyclone`, `fastdds`, `opendds` (`crates/rtps/src/dialect.rs:425–516`) |
| Default | `maximally-interoperable` |
| Effect | two axes: form of the SEDP dispose (`DisposeKeyForm`) and target of the SPDP response (`SpdpResponseTargets`); `cyclone`, `fastdds` and `opendds` also set `xtypes.key_must_understand: implied` unless that setting is given (6.1.7), as `wire.codec_dialect` with the same names and with `cyclone-11.0` does; `cyclone` also has a DataWriter of an `@appendable` or `@mutable` type whose DataRepresentation is set neither on the writer nor on the topic offer `[XCDR2]` and write XCDR2 unless `wire.data_representation_offer` is given (6.1.1), as `wire.codec_dialect: cyclone`, `cyclone-11.0` or `ros-cyclone` does (`RuntimeConfig::non_final_writers_offer_xcdr2`; a Cyclone DDS 11.0.1 reader requests XCDR2 for such types and does not match `[XCDR1]`, measured on the Linux test host) |
| In Rust | `RuntimeConfig::rtps_dialect`; its table (`RuntimeConfig::rtps_behaviour()`) is resolved where it is used unless the field `rtps_behaviour` sets one (6.1) |
| Per peer | `DcpsRuntime::set_peer_rtps_dialect(prefix, dialect)`, `set_peer_rtps_behaviour(prefix, behaviour)` (`runtime.rs:11539–11570`); for every participant of one vendor `set_vendor_rtps_behaviour(vendor, behaviour)` (`runtime.rs:11597–11626`); API only |
| Evidence | `crates/rtps/tests/dialect_no_drift.rs`; `runtime_config_layering.rs:304`, `:435` |

| Value | Dispose form | SPDP response | Measured version |
|---|---|---|---|
| `maximally-interoperable` | `K=1`, key in payload **and** `PID_KEY_HASH` | locators + sender | – |
| `cyclone` | `K=1`, key in payload, no `PID_KEY_HASH` | locators only | Cyclone DDS 11.0.1 |
| `fastdds` | `K=0`, `PID_KEY_HASH` only | locators only | Fast DDS 3.6.1 |
| `opendds` | as default | locators + sender | OpenDDS 3.34.0 |

The default is accepted by all three measured implementations (per code comment `dialect.rs`, `DisposeKeyForm::KeyInPayloadWithHash`). The code gives no reason to change the value for one of the three peers; `cyclone`/`fastdds` reproduce their own form. The third axis `DirectedAddressing` is fixed to `PrefixEveryDatagram` for SEDP writers (`sedp/writer.rs:555–563`). Five more axes concern user writers only and belong to no dialect name: `GroupCoherentSetPid` (`writer.group_coherent_set_pid`), `HeartbeatGroupDigests` (`wire.omit_heartbeat_group_digests`), `GroupWireForm` (`writer.group_info_on_wire`), `EndOfSetForm` (API only; the end of a set as a GAP, for InterCOM 4.3.1) and `WriterGroupInfoWidth` (API only; `PID_WRITER_GROUP_INFO` in 16 octets, for Dust 0.17.0).

#### 6.1.4 `wire.big_endian`

| | |
|---|---|
| Environment | `ZERODDS_WIRE_BIG_ENDIAN` |
| Values | `1`/`0` (in files; the help text also names `true`/`false`, `runtime.rs:3819–3822`, `:3898–3901`) |
| Default | `false` |
| Effect | writers write `*_BE` encapsulation and a big-endian body |
| Peer | none requires it; measurement and interop switch (`runtime.rs:2310–2313`) |
| Evidence | `crates/dcps/tests/shapes_type_idl_agreement.rs` (four modes); `cross-vendor-validation.md`, "Big-endian axis" (per docs) |

#### 6.1.5 `xtypes.key_member_bounds`

| | |
|---|---|
| Environment | `ZERODDS_KEY_MEMBER_BOUNDS` |
| Values | `enforced`, `ignored` (`crates/types/src/assignability.rs:228–252`) |
| Default | `enforced` (clause) |
| Effect | key member rules from XTypes 1.3 Table 19 (bound, literals) in the assignability check |
| Peer | `ignored` corresponds to RTI 7.7.0, OpenDDS 3.35, CoreDX 6.15.3, HDDS 1.3.0 (all four `struct_key_*` pairs match); `enforced` corresponds to Cyclone 11.0.1 (refuses three of four); measured 2026-09-13 in self-pairs of the OMG suite (per code comment `assignability.rs:207–227`) |
| Evidence | `crates/types/tests/table19_key_members.rs`; projector #10338 §C1 |

#### 6.1.6 `xtypes.type_consistency_absent`

| | |
|---|---|
| Environment | `ZERODDS_TYPE_CONSISTENCY_ABSENT` |
| Values | `vendor`, `disallow`, `allow` (`crates/dcps/src/runtime.rs`, `AbsentTypeConsistency`) |
| Default | `vendor` |
| Effect | a remote reader whose announcement carries no PID 0x0074 (`SubscriptionBuiltinTopicData::type_consistency_announced` false) is held to the policy this setting names for its participant (`remote_reader_consistency`, `AbsentTypeConsistency::policy_for`). `vendor`: ALLOW_TYPE_COERCION with the policy's defaults for a participant of OpenDDS (`0x0103`) and of Eclipse Cyclone DDS (`0x0110`) without bit `0x40` in the `flags` of its PID 0x8007 (3.2); DISALLOW_TYPE_COERCION, the clause of XTypes 1.3 §7.6.3.4.1, for every other participant and for one not known (`VendorParticipantFlags::absent_type_consistency_kind`, `crates/rtps/src/vendor_participant_flags.rs`). `disallow`: the clause for every peer. `allow`: ALLOW_TYPE_COERCION for every peer. A reader that announces DISALLOW itself keeps it |
| Peer | OpenDDS (3.34.0 and `master`) writes the PID only for a reader whose policy differs from the default and reads its absence as ALLOW; Cyclone DDS up to 11.1.0 does the same (per code comment, `ParameterListConverter.cpp` and `ddsi_default_qos_reader`; captures of the DATA(r) of Cyclone 11.0.1 and `master`: the `dds-xtypes` client with `--ignore-member-names f`, the `dds-rtps` `shape_main` of `master`). Cyclone with PR #2517 sets bit `0x40` and reads the absence as DISALLOW. Fast DDS and RTI Connext write the PID for every reader (captures in `crates/discovery/tests/fixtures/vendor-discovery/`). §7.6.3.4.1 footnote 8 asks that both sides reach the same conclusion; `vendor` reads the PID as the peer does. Behaviour change against the former default `disallow`: against OpenDDS and Cyclone 11.x a reader without PID 0x0074 is ALLOW_TYPE_COERCION and is matched by assignability instead of equivalence |
| Evidence | `crates/dcps/tests/type_consistency_absent_per_vendor.rs`; `crates/discovery/tests/type_consistency_vendor_flags.rs` (SPDP captures of OpenDDS 3.34.0, Cyclone DDS 11.0.1, Fast DDS and RTI Connext, variants with the bit set); `crates/rtps/src/vendor_participant_flags.rs`, test `xtypes_7_6_3_4_1_an_absent_policy_per_vendor`; `crates/dcps/tests/runtime_config_layering.rs::xtypes_7_6_3_4_1_the_xtypes_defaults_and_each_has_a_named_way_back`; `subscription_data.rs`, test of the stripped PID 0x0074 |

#### 6.1.7 `xtypes.key_must_understand`

| | |
|---|---|
| Environment | `ZERODDS_KEY_MUST_UNDERSTAND` |
| Values | `flagged`, `implied` (`crates/types/src/assignability.rs`, `KeyMustUnderstand`) |
| Default | `flagged` (clause: DDS-XTypes 1.4 Beta 1 §7.3.3.4, 1.3 §7.2.2.4.4.4.8); unset, `implied` when `wire.rtps_dialect` names `cyclone`, `fastdds` or `opendds`, or `wire.codec_dialect` names `cyclone`, `cyclone-11.0`, `fastdds` or `opendds` (`dialect_key_must_understand` in `crates/dcps/src/runtime.rs`, read by `RuntimeConfig::key_must_understand()` where types are compared); the setting, where given, wins |
| Effect | where two types are compared for MINIMAL equivalence (DISALLOW_TYPE_COERCION, strong assignability) a key member's `IS_MUST_UNDERSTAND` is compared as the TypeObject carries it; `implied` takes it from `IS_KEY`, in both types and in every type they name. Assignability under ALLOW_TYPE_COERCION compares no member flag and is the same under both |
| Peer | `implied` for Cyclone DDS 11.0.1 and `master` with the type library, for Fast DDS 3.6.1 with the type support of fastddsgen and for OpenDDS 3.35 with that of opendds_idl: a ZeroDDS writer matches their reader only with it (OMG `dds-rtps` `rtps-vendor-1` against `master`, Linux test host: 15 of 15 red without it, 15 of 15 passed with it; the readers of `tools/dispose-reader` without `@must_understand`: refused without it, matched with it); the weekly group `rtps-cyclone-master` sets it. Not needed against Connext 7.7.0, CoreDX 6.15.3, Dust 0.16.1, HDDS 1.4.9 and InterCOM 4.3.1, whose readers announce PID 0x0074 (their OMG `shape_main`), nor against the Python binding of Cyclone DDS, whose reader announces it as well. The measurements predate `xtypes.type_consistency_absent: vendor`; under that default a reader of OpenDDS, or of Cyclone without bit `0x40`, that announces no PID 0x0074 is ALLOW_TYPE_COERCION, whose assignability compares no member flag (derived from the code, not measured) |
| Evidence | `crates/types/tests/key_must_understand_cyclone.rs` (Cyclone's `PID_TYPE_INFORMATION` and getTypes reply as captured); `crates/dcps/tests/contract_types.rs`; `runtime.rs`, `a_vendor_dialect_brings_its_key_must_understand_reading_and_the_setting_wins` |
| Writing | how the bit is written in ZeroDDS's own TypeObjects is 6.1.13 and the dialect (6.3, "TypeObject forms") |

#### 6.1.8 `xtypes.type_consistency_kind_encoding`

| | |
|---|---|
| Environment | `ZERODDS_TYPE_CONSISTENCY_KIND_ENCODING` |
| Values | `specification`, `opendds-legacy` (`crates/types/src/qos.rs`, `TypeConsistencyKindEncoding`) |
| Default | `specification` (Annex D: DISALLOW_TYPE_COERCION 0, ALLOW_TYPE_COERCION 1) |
| Effect | numbering of `TypeConsistencyKind` in the PID 0x0074 of the local readers' SEDP announcements (`SedpStack::set_type_consistency_kind_encoding`); `opendds-legacy` writes the value plus one (1 DISALLOW, 2 ALLOW). A peer's PID is read, whatever this says, in the numbering its SPDP announcement names: an OpenDDS participant without bit `0x10` in `PID_OPENDDS_PARTICIPANT_FLAGS` (3.2) in the legacy one, every other as Annex D does (`VendorParticipantFlags::type_consistency_kind_encoding`). A 12-octet value as in DDS-XTypes 1.4 Beta 1 §7.6.3.4.1 is read up to `force_type_validation`, the appended members are not |
| Peer | OpenDDS before 3.35 numbers 1/2 (OpenDDS 3.34.0 announces `0xB005` = 3, without bit `0x10`, captured); OpenDDS 3.35 numbers as Annex D does, sets the bit and reads the legacy numbering from an OpenDDS participant without it, and writes the legacy numbering with `UseLegacyTypeConsistencyKind` (per code comment). `opendds-legacy` only for a deployment that talks to OpenDDS before 3.35 alone: Cyclone DDS refuses a value above 1 (per code comment) |
| Evidence | `crates/dcps/tests/runtime_config_layering.rs::xtypes_7_6_3_4_3_the_type_consistency_kind_encoding_is_a_setting`; `crates/discovery/src/sedp/stack.rs`, tests `xtypes_7_6_3_4_3_the_kind_of_an_opendds_participant_without_bit_0x10_is_read_as_before_3_35` and `a_lost_participant_takes_its_kind_numbering_with_it`; `crates/types/src/qos.rs`, tests `opendds_legacy_numbering_reads_one_as_disallow_and_two_as_allow`, `opendds_legacy_numbering_writes_the_kind_plus_one`, `xtypes_1_4_beta_1_a_twelve_octet_policy_reads_its_first_seven` |

#### 6.1.9 `wire.long_double_format`

| | |
|---|---|
| Environment | `ZERODDS_LONG_DOUBLE_FORMAT` |
| Values | `binary128`, `x87` (`crates/wire/src/long_double.rs`, `LongDoubleFormat`); an unknown value is refused, not replaced by the default |
| Default | `binary128` (DDS-XTypes 1.3 §7.4.1.1.1 Table 31) |
| Effect | form of a FLOAT128 in a user sample, written and read (4.5): `x87` is the 80-bit extended value in octets 0 to 9 and six zero octets, the sixteen reversed as a whole in big endian. A value x87 cannot hold (more than 64 significand bits) is rounded and counted (`zerodds_wire::long_double_inexact_writes`). Under `binary128` a received value that looks like x87 raises `sample.long_double.x87_suspected` once per process (level Warn). A TypeObject stays binary128. Process-wide (`zerodds_wire::set_long_double_format`): the first runtime with `x87` sets the form for the Rust writers and readers of the whole process (generated Rust code, reflective codecs); the wire runtimes of the other languages under `runtime/` have no such setting and write binary128. Not bound to `wire.codec_dialect`: the form follows the peer's CPU architecture, not its vendor |
| Peer | `x87` for OpenDDS up to 3.34 and Fast DDS (Fast CDR) on x86-64; the default for OpenDDS `master` (#5311) and Cyclone DDS 11.1.0 (per code comment) |
| Evidence | `crates/wire/tests/long_double.rs`, `crates/wire/tests/long_double_process.rs`, `crates/dcps/tests/long_double_format.rs`, `crates/wire-codec/tests/float128_json_hex.rs`; `crates/dcps/src/runtime.rs`, tests `x87_octets_under_binary128_warn_once` and `under_x87_nothing_is_suspected` |

#### 6.1.10 Other runtime levers without a file key

| Lever | Location | Purpose |
|---|---|---|
| `DataWriterQos.data_representation`, `DataReaderQos.data_representation` | `crates/dcps/src/qos.rs:74`, `:235` | representation per endpoint |
| `set_peer_rtps_dialect`, `set_peer_rtps_behaviour` | `runtime.rs:11548–11570` | RTPS dialect per peer |
| `RuntimeConfig::ros_defaults()`, `multi_robot()` | `runtime.rs:4872–4922` | profiles |
| `RuntimeConfig { codec_dialect, rtps_dialect, .. }` | `crates/dcps/src/runtime.rs` | the dialects set in code; the fields that follow them are resolved where they are used (6.1) |
| `delivery.mode` (`portable`, `raw-same-host`, `iceoryx`) | setting, `runtime.rs:3876` | same-host path, `iceoryx` for Cyclone iceoryx ([crates-bridges-services.en.md](crates-bridges-services.en.md)) |
| `DomainParticipant::set_minimal_type_object_camp` | `crates/dcps/src/participant.rs` | MINIMAL hash with one trailing octet per member (RTI Connext, CoreDX; projector #10338 §C2); no setting |
| `DomainParticipant::set_minimal_type_flags_kept` | `crates/dcps/src/participant.rs` | changes `xtypes.minimal_type_flags` (6.1.11) for one participant after it started; topics created afterwards take it in their form (`DomainParticipant::type_object_form`) |

#### 6.1.11 `xtypes.minimal_type_flags`

| | |
|---|---|
| Environment | `ZERODDS_MINIMAL_TYPE_FLAGS` |
| Values | `masked`, `kept` |
| Default | `masked` (DDS-XTypes 1.3 Annex B, `TypeFlagMinimalMask`); unset, `kept` when `wire.codec_dialect` names `cyclone` or `cyclone-11.0` (`Dialect::minimal_type_flags_kept`); the setting, where given, wins |
| Effect | the type flags of the MINIMAL TypeObject of a structure or union that the participant projects from the registered COMPLETE objects, announces in `PID_TYPE_INFORMATION` and serves over TypeLookup: `masked` keeps the extensibility alone, `kept` keeps `IS_NESTED` and `IS_AUTOID_HASH` as well. The MINIMAL identifier of a type that is `@nested`, `@default_nested` or `@autoid(HASH)`, or names one, differs between the two. Set when the participant starts (`RuntimeConfig::minimal_type_flags_kept()`: the field where it is set, else the codec dialect's); `DomainParticipant::set_minimal_type_flags_kept` changes it afterwards, for the registry's projection and for the form of the topics created after the call (`DomainParticipant::type_object_form`; test `crates/dcps/tests/runtime_config_follows_dialect.rs`, `github_79_set_minimal_type_flags_kept_moves_the_form_of_later_topics`) |
| Peer | `kept` for Cyclone DDS's `idlc` 11.0.1 and 11.1.0 (`get_struct_flags`, `get_union_flags`, read; the corpus cases with these annotations in `tests/interop-corpus/cyclone*-type-objects.tsv`, measured). Cyclone DDS 11.1.0 refuses a type whose `@nested` member types are announced without `IS_NESTED` (the type of GitHub #79, measured, see below) and Cyclone DDS Insight works only with `kept` (#79, reported). RTI Connext 7.7.0, CoreDX 6.15.3 and HDDS 1.4.8 keep `IS_AUTOID_HASH` too (the OMG `struct_hashid_1`); no dialect of theirs selects it |
| Evidence | `crates/types/tests/type_object_bridge.rs`; `crates/types/tests/typeobject_vendor_forms.rs`; `runtime.rs`, tests `xtypes_annex_b_the_type_object_forms_follow_the_codec_dialect_and_each_setting_wins` and `xtypes_annex_b_the_started_runtime_projects_in_the_configured_minimal_form`; live: `tools/interop-live-peers`, section `gh79` (projector #13870) |

#### 6.1.12 `xtypes.hash_id`

| | |
|---|---|
| Environment | `ZERODDS_HASH_ID` |
| Values | `name`, `argument`, `omitted` (`zerodds_types::from_ast::HashIdForm`) |
| Default | `name`; unset, `argument` when `wire.codec_dialect` names `cyclone` or `cyclone-11.0` (`Dialect::hash_id_as_written`, resolved by `RuntimeConfig::hash_id()`) |
| Effect | what a COMPLETE TypeObject writes in `AppliedBuiltinMemberAnnotations::hash_id` for a member with `@hashid`: the name the member id is hashed from (`name`), the argument as written and `""` for `@hashid` without one (`argument`), nothing (`omitted`). The member id is the same under all three. The setting is the form of the TypeObjects a program forms from a model at run time (`RuntimeConfig::type_object_form`; `zerodds_test_main --type-object-form configured`; the types of `derive(DdsType)` and the built-in types, which a participant takes in its own form when a topic is created). The TypeObjects of generated code are formed when it is generated, in the dialect of `zerodds-idlc generate --dialect` or `zerodds_build::Config::dialect` (6.3, "TypeObject forms") |
| Peer | `argument` for Cyclone DDS's `idlc` 11.0.1 and 11.1.0 (`get_builtin_member_ann`, read; the corpus case `annotation-hashid-named` carries `"alpha"` for `@hashid("alpha") long renamed` and `""` for `@hashid long beta` in the files of both versions, measured); `omitted` for the OMG dds-xtypes clients of RTI Connext 7.7.0, CoreDX 6.15.3, HDDS 1.4.8 and Cyclone DDS 11.0.1, which builds its types at run time and not with `idlc` (their hashes of `struct_hashid_2`). Not reproduced under `argument`: `@hashid("x")` on a member named `x`, which `idlc` writes as `"x"` and ZeroDDS as `""` (the model keeps the hashed name, not whether an argument was written) |
| Evidence | `crates/types/tests/typeobject_vendor_forms.rs`, tests `xtypes_annex_b_hash_id_is_the_name_the_argument_or_nothing` and `xtypes_annex_b_the_omitted_hash_id_gives_the_vendors_complete_hash`; `type_object_bridge.rs` |

#### 6.1.13 `xtypes.key_must_understand_written`

| | |
|---|---|
| Environment | `ZERODDS_KEY_MUST_UNDERSTAND_WRITTEN` |
| Values | `always`, `declared` |
| Default | `always` (DDS-XTypes 1.3 §7.2.2.4.4.4.8: key members "shall always have their must understand attribute set to true"); unset, `declared` when `wire.codec_dialect` names `cyclone` or `cyclone-11.0` (`Dialect::key_must_understand_declared`, resolved by `RuntimeConfig::key_must_understand_declared()`) |
| Effect | whether a key member carries `IS_MUST_UNDERSTAND` (`0x10`) in a TypeObject always or only where it is `@must_understand` itself. The flag is in the MINIMAL and the COMPLETE object, so it moves both identifiers of every keyed type. Form of the TypeObjects formed at run time; generated code as in 6.1.12. How the flag of a peer's TypeObject is read is 6.1.7 |
| Peer | `declared` for Cyclone DDS's `idlc` since 11.0.0 (`get_struct_member_flags`: "Key and must-understand are independent member flags", read; `@key long` at `0x21` in the corpus files of 11.0.1 and 11.1.0, measured). Cyclone DDS 11.1.0 matches a type that differs from its own in this flag alone after a TypeLookup (measured, section `gh79`, runs `api-flags`) |
| Evidence | `crates/types/tests/typeobject_vendor_forms.rs`, test `xtypes_7_2_2_4_4_4_8_a_key_member_is_must_understand_unless_the_form_is_cyclones`; `type_object_bridge.rs`; `crates/zerodds-build/src/lib.rs`, test `the_cyclone_dialect_writes_a_key_member_without_must_understand` |

#### 6.1.14 `xtypes.component_hash`

| | |
|---|---|
| Environment | `ZERODDS_COMPONENT_HASH` |
| Values | `dheader`, `no-dheader` |
| Default | `dheader` (§7.3.4.9.2 step 4d, rule (12) of §7.4.3.5.3); unset, `no-dheader` when `wire.codec_dialect` names `cyclone` or `cyclone-11.0` (`Dialect::component_hash_without_dheader`, resolved by `RuntimeConfig::component_hash_without_dheader()`) |
| Effect | the hash of a strongly connected component over the `TypeObjectSeq` of its members with or without its `DHEADER` (6.3, "Recursive types"). Form of the TypeObjects formed at run time; generated code as in 6.1.12 |
| Peer | `no-dheader` for Cyclone DDS 11.1.0 (`idlc` and `libddsc`, which refuses a component whose hash it does not compute so; measured, section `scc`, projector #13766) |
| Evidence | `type_object_bridge.rs`, test `xtypes_7_3_4_9_2_the_recursive_corpus_types_are_cyclones_components`; `crates/dcps/tests/recursive_topic_type_wire.rs` |

#### 6.1.15 `xtypes.component_dependents`

| | |
|---|---|
| Environment | `ZERODDS_COMPONENT_DEPENDENTS` |
| Values | `component`, `members` |
| Default | `component` (§7.6.3.2.1: the `SCCIdentifier`); unset, `members` when `wire.codec_dialect` names `cyclone` or `cyclone-11.0` (`Dialect::component_dependents_as_members`, resolved by `RuntimeConfig::component_dependents_as_members()`) |
| Effect | what the `PID_TYPE_INFORMATION` of an endpoint whose type is in a strongly connected component names as its dependencies: the component's `SCCIdentifier`, or the other members of the component, each by its own `scc_index` (6.3, "Recursive types"; `RuntimeConfig::component_dependents_as_members()`). The runtime's own announcement, for generated code as well |
| Peer | `members` for Cyclone DDS 11.1.0, which marks a type invalid whose TypeInformation names a component with `scc_index` 0 (measured, section `scc`, projector #13766) |
| Evidence | `runtime.rs`, tests `xtypes_7_6_3_2_1_the_cyclone_codec_dialects_name_a_components_other_members` and `xtypes_annex_b_the_type_object_forms_follow_the_codec_dialect_and_each_setting_wins`; `type_object_bridge.rs`, test `xtypes_7_6_3_2_1_the_type_information_of_a_recursive_corpus_type_is_cyclones` |

### 6.2 `zerodds-idlc`

`tools/idlc/src/main.rs:1336–1390`. `--dialect <name>` and the axis flags `--<axis> <value>` apply to `generate` only and select the CDR dialect of the generated code (section 6.3; `main.rs:601`, `:637`).

| Flag | Values | Default | Peer relevance |
|---|---|---|---|
| `--strict` | – | off (`Dialect::ALL_VENDORS`) | rejects every vendor extension (`keylist`, `#pragma keylist`, `DCPS_*`); portability check |
| `--default-extensibility` | `final`, `appendable`, `mutable` | `appendable` | Cyclone IDL without annotation: `final` (Cyclone column `default-extensibility` = `final` in `docs/wire-axis-flags.md`) |
| `--encoding` | `xcdr1`, `xcdr2`, `pl-cdr1`, `pl-cdr2`, `delimited-cdr` | `xcdr2` | selects the XCDR version of the generated codec; `xcdr2`, `delimited-cdr`, `pl-cdr2` produce the same text (`main.rs:50–60`) |
| `--endian` / `--xcdr-endianness` | `le`/`be` or `LE`/`BE` | `le` | changes only the preamble; the writer selects the byte order (`main.rs:60–65`) |
| `--deny-warnings` | – | off | vendor warnings as errors |
| `--dialect` | the names in section 6.3 | `specification` | `generate` only: one peer's answers to every wire axis at once, before the axis flags (`main.rs:601`) |
| `--ros2` | – | off | ROS 2 dialect: an unqualified member type that differs from the member name only in case (`Pose pose;`) resolves to the type (`main.rs:431`) |

The parser dialect (`zerodds_idl_parse::Dialect`) has five boolean fields `rti`, `cyclone`, `fast_dds`, `open_dds`, `ros2` (`crates/idl-parse/src/dialect.rs:12–24`). `zerodds-idlc` knows the two positions `ALL_VENDORS` and `STRICT` (`--strict`) and additionally sets `ros2` with `--ros2` (`tools/idlc/src/main.rs:188–198`); individual vendors cannot be selected from the command line.

### 6.3 CDR dialect and axes

`zerodds_ast_layout::Dialect` (`crates/ast-layout/src/key.rs:4976`, `ALL` at `:5141`): `specification` (default), `cyclone`, `cyclone-11.0`, `rti`, `fastdds`, `opendds`, `opensplice`, `ros-fastrtps`, `ros-cyclone`, `omniorb`, `tao`, `jacorb`, `hdds`. An unknown value yields `None` instead of the default (`Dialect::parse`). `zerodds_dcps::runtime::CodecDialect` is the same type, for the field `RuntimeConfig::codec_dialect` without a dependency on `zerodds-ast-layout`; likewise `zerodds_dcps::runtime::RtpsDialect` for `rtps_dialect` (GitHub #79).

Unions: the member ids of branches without `@id` in the TypeObject (XTypes 1.3 §7.2.2.4.4.3 and §7.3.1.2.1.1: the discriminator is 0, the branches follow from 1) and the must-understand flag on the discriminator of a `@mutable` union (§7.2.2.4.4.4.6), per dialect (`Dialect::union_branches_from_zero`, `Dialect::mutable_union_branches_from_zero`, `Dialect::must_understand` in `crates/ast-layout/src/key.rs`; applied through `zerodds_types::from_ast::TypeObjectForm`):

| Dialect | `@final`/`@appendable` branches | `@mutable` branches (TypeObject and wire) | `must-understand` | Peer |
|---|---|---|---|---|
| `specification` | from 1 | from 1, `PID_SENTINEL` under XCDR1 | `declared-key-and-discriminator` | the clause; OpenDDS `master` after PR #5300 (read from its source, not measured, in no release) |
| `cyclone` | from 1 | from 1, `PID_SENTINEL` under XCDR1 and every member's parameter declaring its value's own length (an `@optional` member's role), under XCDR2 every member with LC4 and a NEXTINT (`nextint-members`) | `declared-and-discriminator` | Cyclone DDS 11.1.0 (read from its source at tag `11.1.0`; wire recorded since projector arc 30) |
| `cyclone-11.0` | from 0 | from 1 | `declared` | Cyclone DDS 11.0.x (measured 11.0.1; its `idlc` refuses a `@mutable` union); the TypeObject numbering also of 11.1.0 under `idlc -f legacy-union-member-ids`, whose octets are `cyclone`'s (matrix column `cyclone-11.1-legacy-ids`: 1380 of 1380 cells equal to `cyclone-11.1`, `cyclone-11.0` writes 1344; projector #12951) |
| `ros-cyclone` | from 0 | from 1 | `declared` | ROS 2 ships Cyclone DDS from `releases/11.0.x`; a ROS message holds no union |
| `opendds` | from 0 | from 0, no sentinel (`branches-from-zero`) | `declared-and-key` | OpenDDS 3.34.0 (wire measured, TypeObject per code comment) |
| the others | from 1 | from 1 | see the axis table | – |

The numbering of the TypeObjects is decided by `zerodds-idlc generate --dialect` and `zerodds-build` (`Config::dialect`); `wire.codec_dialect` and `wire.rtps_dialect` do not change it. Two unions with different branch ids are neither equivalent nor assignable (§7.6.3.4.2, §7.2.4.4.4.5). The corpus `tests/interop-corpus/cyclone-type-objects.tsv` was generated with `idlc` 11.1.0 and carries `# dialect: cyclone`, `tests/interop-corpus/cyclone-11.0-type-objects.tsv` with the same `idlc` under `-f legacy-union-member-ids` and carries `# dialect: cyclone-11.0` (columns `cyclone-11.1` and `cyclone-11.1-legacy-ids` of `zerodds-matrix`); `crates/types/tests/type_object_bridge.rs` holds every `cyclone*-type-objects.tsv` to the dialect of its header line.

Recursive types: the hash of a strongly connected component (`TI_STRONGLY_CONNECTED_COMPONENT`, XTypes 1.3 §7.3.4.9.2) and the dependencies the TypeInformation of a type in a component names (§7.6.3.2.1), per dialect (`Dialect::component_hash_without_dheader`, `Dialect::component_dependents_as_members`; applied through `TypeObjectForm::component_hash_without_dheader` and `TypeObjectForm::component_dependents_as_members`):

| Dialect | Component hash | Dependencies in the TypeInformation | Peer |
|---|---|---|---|
| `specification` and every dialect not named | MD5 over the `TypeObjectSeq` with its `DHEADER` (step 4d, rule (12) of §7.4.3.5.3) | the `SCCIdentifier` (`scc_index` 0) | the clause |
| `cyclone`, `cyclone-11.0` | MD5 over the count and the objects, no `DHEADER` | the other members of the component, each with its own `scc_index`; none for a component of one type | Cyclone DDS 11.1.0, with and without `-f legacy-union-member-ids` (measured: the seven recursive corpus cases of the matrix columns `cyclone-11.1` and `cyclone-11.1-legacy-ids`, `type_object_bridge.rs`); `idlc` 11.0.1 compiles no recursive type |

The hash is decided by `zerodds-idlc generate --dialect` and `zerodds-build`, like the numbering of union branches; the TypeInformation is the runtime's and follows `wire.codec_dialect` (`RuntimeConfig::component_dependents_as_members`). `zerodds_test_main` takes both as `--component-hash` and `--component-dependents`. Cyclone DDS 11.1.0's `libddsc` recomputes the hash of a component it receives and refuses one that differs, and marks a type invalid whose TypeInformation names a component with `scc_index` 0 (`type_scc_verify_component_hash`, `type_add_deps`, read at tag `11.1.0`).

TypeObject forms: where Cyclone DDS's `idlc` forms its TypeObjects otherwise than the specification's readings, each a field of `zerodds_types::from_ast::TypeObjectForm` that a dialect answers (`crates/ast-layout/src/key.rs`) and that has a runtime setting (6.1.11 to 6.1.15):

| Form | `specification` and every dialect not named | `cyclone`, `cyclone-11.0` | Decided by |
|---|---|---|---|
| type flags of a MINIMAL structure or union (`Dialect::minimal_type_flags_kept`) | `TypeFlagMinimalMask` (Annex B) | `IS_NESTED` and `IS_AUTOID_HASH` kept | generation, and the projection of the runtime (`xtypes.minimal_type_flags`) |
| `hash_id` of a member with `@hashid` (`Dialect::hash_id_as_written`) | the hashed name | the argument as written, `""` without one | generation (`xtypes.hash_id` for objects formed at run time) |
| `IS_MUST_UNDERSTAND` of a key member (`Dialect::key_must_understand_declared`) | always (§7.2.2.4.4.4.8) | only for `@must_understand` | generation (`xtypes.key_must_understand_written`) |
| hash of a strongly connected component (`Dialect::component_hash_without_dheader`) | with `DHEADER` | without | generation (`xtypes.component_hash`) |
| dependencies in the TypeInformation of a component member (`Dialect::component_dependents_as_members`) | `SCCIdentifier` | the other members | runtime (`xtypes.component_dependents`) |

The COMPLETE objects of generated code are formed when it is generated; the MINIMAL objects the runtime announces are projected from them in the runtime's setting, and the TypeInformation is the runtime's. A program that talks to Cyclone DDS generates its types with `zerodds-idlc generate --dialect cyclone` (or `zerodds_build::Config::dialect(Dialect::Cyclone)`; `cyclone-11.0` against 11.0.x) and sets `wire.codec_dialect: cyclone`: then its TypeObjects and identifiers are `idlc`'s. Types generated in the specification's form and run under `wire.codec_dialect: cyclone` get Cyclone's MINIMAL type flags and TypeInformation, but keep `IS_MUST_UNDERSTAND` on key members and the hashed name in `hash_id`, so the identifiers of a keyed type differ from Cyclone's. Measured against Cyclone DDS 11.1.0 with the type of GitHub #79 (`@topic @final struct MyStruct { @key string id; AStruct a; BStruct b; }`, `AStruct` and `BStruct` `@final @nested`; `tools/interop-live-peers`, section `gh79`, projector #13870), ZeroDDS configured by `wire.codec_dialect` alone: under `cyclone` both identifiers of both sides are the same (MINIMAL `ee1b8d0b35c030346299793b5c74`, COMPLETE `ae3d936ad855373e5f210716b4ce`), the pair matches and carries the samples in both directions, also with an absent TCE read as `disallow`; under `specification` the identifiers differ (the key flag, `IS_NESTED` of the member types) and no sample arrives in either direction. With the MINIMAL type flags kept and the key flag in the specification's form (the setup of #79) the identifiers differ in the key flag alone, and both directions match after a TypeLookup. `type_object_bridge.rs` holds the corpus types to `idlc`'s identifiers and COMPLETE objects under the dialect of each corpus file.

The types of `derive(DdsType)` and the built-in types of Annex E (`DDS::String`, `DDS::KeyedString`, `DDS::Bytes`, `DDS::KeyedBytes`) form their TypeObjects when the program runs, and a participant takes them in its own form when a topic is created (`DomainParticipant::type_object_form`, which is `RuntimeConfig::type_object_form` with the MINIMAL projection the runtime holds, moved by `set_minimal_type_flags_kept` and `set_minimal_type_object_camp`; `DdsType::type_identifier_in`, `type_object_in`, `type_object_dependencies_in`, `type_component_in`, whose defaults keep the form of generated code). Under `wire.codec_dialect: cyclone`, with no call on the participant, they are formed as `zerodds-idlc generate --dialect cyclone` forms the same IDL. `DdsType::type_identifier()` and the other methods without a form stay in the specification's form. Held to `idlc` 11.1.0's octets by `crates/codec/tests/gh88_type_objects.rs`: the types of GitHub #88, a union with two structure branches, and the corpus cases `annotation-key-single` and `annotation-hashid-named` written with `derive(DdsType)`. `SerializedTypeSupport` takes the participant's form too: `create_type_support` forms in the specification's form, and `create_serialized_topic`, `create_dynamic_topic` and `register_type` form such a support anew in the participant's (`SerializedTypeSupport::create_type_support_in`, `in_form`); a support formed in another form keeps it. A dynamic type of the C API hands its TypeObjects out in the form of a participant with `zerodds_dyntype_type_object_in`, `zerodds_dyntype_dependency_count_in` and `zerodds_dyntype_dependency_in` (`crates/zerodds-c-ffi/src/dyntype_ffi.rs`); `zerodds_dyntype_type_object` and `zerodds_dyntype_dependency` stay in the specification's form, and the C++ binding (`DynTypeHandle`) hands those to the C API. A type rebuilt from received TypeObjects keeps the identity it was received with: its COMPLETE objects while its model is unchanged (`zerodds_types::from_ast::topic_type_objects_in`, `TypeObjectForm::as_recorded`; the specification's form gave a key member received at `0x21` the flags `0x31`), and the MINIMAL objects it was received with where they are given (`SerializedTypeSupport::with_minimal_type_objects`), which the participant announces in place of its own projection. Tests: `crates/dcps/tests/type_support_form.rs`, `crates/zerodds-c-api/tests/dyntype_form.rs` (projector arc 38, #14222).

Generated code names the form of its identity. `zerodds-build` writes `DdsType::TYPE_OBJECT_FORM` into every `DdsType` impl that carries a `TYPE_IDENTIFIER` or a `type_object()`: the form of its `Config::dialect`, field by field. It is `None` for `derive(DdsType)`, the built-in types and a hand-written impl that sets nothing: a participant forms their identity in its own form. `DomainParticipant::create_topic`, `create_topic_with_type_name` and `create_multitopic` compare the form a type names with the participant's (`DomainParticipant::type_object_form`) and, where the two differ, record the observability event `type.form.mismatch` (Warn) with the attributes `topic`, `type`, `generated_form` and `participant_form`; a form is written as the `Display` of `TypeObjectForm` writes it, the settings that depart from the specification's (`minimal_type_flags_kept, key_must_understand_declared, component_hash_without_dheader, component_dependents_as_members, hash_id=argument` under `cyclone`) or `specification`. The topic is created all the same: a type generated for another dialect than the participant's can be deliberate, and refusing it would stop systems that run. This is the setup of GitHub #79, types generated in the specification's form on a participant under `wire.codec_dialect: cyclone`. `zerodds-idlc generate --lang rust` writes a `DdsType` impl only for the request and reply types of an RPC service, without `TYPE_IDENTIFIER` and without a form. The mapping from a dialect to a form is one function, `TypeObjectForm::of_dialect` (`crates/types/src/from_ast.rs`): `zerodds-idlc generate --dialect`, `zerodds-build` and `RuntimeConfig::type_object_form` take it, and the runtime puts the `xtypes.*` settings over it (projector arc 38, #13877). Tests: `xtypes_annex_b_a_type_in_another_form_is_reported_once_and_its_topic_created`, `xtypes_annex_b_a_type_in_the_participants_form_reports_no_form_mismatch` and `xtypes_annex_b_a_type_that_names_no_form_reports_no_form_mismatch` in `crates/dcps/src/runtime.rs`.

In `derive(DdsType)` and `derive(WireRepr)` a Rust `u8` is IDL `uint8` (`TK_UINT8`): as a field, as a union branch, as a discriminator, as the element of `Vec<u8>`, `[u8; N]`, `&[u8]`, `Cow<[u8]>` and as the value of `Option<u8>` (projector #14231). A field or branch whose peer's IDL declares `octet` (`TK_BYTE`), such as a buffer declared `sequence<octet>`, is written `#[dds(idl = "octet")]`; a `derive(WireRepr)` type with `#[wire(idl = "octet")]` is `octet`; a union whose peer's IDL declares `switch (octet)` is written `#[dds(discriminator = "u8", discriminator_idl = "octet")]` (projector #14233; held to `idlc` 11.1.0's identifiers of the corpus case `union-discriminator-octet` by `crates/codec/tests/gh88_type_objects.rs`). `TK_BYTE` and `TK_UINT8` are distinct types, so otherwise both identifiers of the type and of every type that contains it differ from the peer's and the two are not assignable. The octets on the wire are the same for both. Until #14231 a `u8` was `octet`, and GitHub #88 was such a case: its Rust types (`A(u8)`) declared `octet a;` where its IDL declares `uint8 a;`; `idlc` 11.1.0's identifiers of the two IDLs differ (MINIMAL `5f9a2ee09f8800362d906a823b42` against `423e247074180b9cb1b94648600b` for `MyStruct`), and the rest of the type (the `@final` enumeration with `IS_DEFAULT_LITERAL` on its first literal, discriminator flags `0x0011`, branch ids from 1, `IS_NESTED` of the union) is formed as `idlc` forms it. Since #14231 the issue's Rust types declare `uint8 a;` without an attribute. The built-in types (`DDS::Bytes`, `DDS::KeyedBytes`: `sequence<octet>`) and IDL-generated code follow their IDL and are not affected. Measured live against Cyclone DDS 11.1.0 on the Linux test host with `tools/interop-live-peers`, section `gh88`, under `wire.codec_dialect: cyclone` (projector #14573, 13 December 2026): the issue's Rust types without an attribute and the union with two structure branches have `idlc`'s MINIMAL and COMPLETE identifiers, match and exchange samples in both directions; with `#[dds(idl = "octet")]` against `uint8 a;` the identifiers differ and the endpoints do not match.

Wireshark: tshark 4.6.5 reads the `PID_TYPE_INFORMATION` of Cyclone DDS 11.1.0 and of ZeroDDS alike as malformed: it expects no `DHEADER` before a `TypeIdentifierWithSize`, which Annex B declares `@appendable` (measured on the captures of section `gh79`; Wireshark 5.0.0 reads it, commit `84d62967`, from the source). Both versions read the pairs of `complete_to_minimal` in a getTypes reply with four octets between the two identifiers of a `TypeIdentifierPair`, which Annex B declares `@final` (measured with 4.6.5 on a reply in ZeroDDS's framing; ZeroDDS fills the list for every COMPLETE identifier it answers, Cyclone DDS leaves it empty). A getTypes reply with the TypeObjects of a union with two structure branches dissects without error in 4.6.5, as one DATA and reassembled from DATA_FRAGs.

Where reachable:

| Location | Kind |
|---|---|
| `zerodds-idlc generate` (`tools/idlc/src/main.rs:601`) | `--dialect` and the axis flags; the generated codec and the TypeSupport companions |
| `zerodds-build` (`crates/zerodds-build/src/lib.rs:283`, `:325`) | `Config::dialect`, `Config::axis` from a `build.rs` |
| `wireprobe-zerodds` (`crates/wire-probe/src/main.rs`) | `--dialect` and all axis flags below; write bytes (`--values`) or read them (`--in`) |
| `tools/wireprobe/wireprobe-zerodds-gen`, `-c-gen`, `-zig-gen` | `--dialect` and axis flags; probe programs |
| `interop-results --dialects` (`tools/interop-results/src/dialect_fit.rs`) | searches, per system, for the axis assignment that reproduces its recorded bytes |
| `zerodds_lang_rules::generate::source(ast, language, key: LayoutKey)` (`crates/lang-rules/src/generate.rs:679`) | programmatic: a caller passes `LayoutKey::in_dialect(...)`; `zerodds-idlc` passes the key `--dialect` selected |
| `crates/corba-interop/build.rs:328` | ORB dialects for the CORBA bridge at build time |

Values of the axis flags (`wireprobe-zerodds --help`, `crates/wire-probe/src/main.rs`, constant `USAGE`):

| Flag | Values | Value of `specification` |
|---|---|---|
| `--length-codes` | `compact`, `universal-nextint` (dialects additionally `reuse-nested-delimiter`, `short-where-it-fits`, `sized-or-nextint`) | `compact` |
| `--collection-delimiters` | `specification`, `enum-is-primitive`, `never` | `specification` |
| `--wstring-length` | `specification`, `character-count`, `character-count-terminated`, `specification-wide-units`, `ros-type-support` or coordinates `octets\|characters/terminated\|unterminated/2\|4` | `specification` (octets, no terminator, 2) |
| `--wchar-framing` | `fixed`, `giop-length-prefixed` | `fixed` |
| `--wchar-width` | `2`, `4` | `2` |
| `--map-delimiter` | `either-half`, `value-only` | `either-half` |
| `--wstring-units` | `stream`, `big-endian-always`, `byte-order-mark`, `host-unswapped` | `stream` |
| `--map-length` | `sequence-equivalent`, `rule-15-omits` | see `map_count_omitted_when_delimited` (`key.rs`) |
| `--fixed-digits` | `declared`, `value-precision`, `value-string-digits` | `declared` |
| `--enumerator-value` | `declared`, `ordinal` | `declared` |
| `--union-framing` | `specification`, `branches-from-zero`, `nextint-members` | `specification` |
| `--short-pid-range` | `up-to-reserved`, `all-fourteen-bits` | `up-to-reserved` |
| `--map-entries` | `declaration`, `ascending-key` | `declaration` |
| `--pl-cdr1-headers` | `specification`, `always-extended`, `short-true-length` | `specification` |
| `--pid-flags` | `sentinel-must-understand`, `bare`, `impl-extension-members` | `sentinel-must-understand` |
| `--enum-holder` | `declared`, `bit-bound-dropped` | `declared` |
| `--union-labels` | `sign-extended`, `negative-unmatched-below-32` | `sign-extended` |
| `--key-holder` | `forced-final`, `as-declared` | – |
| `--key-holder-order` | `ascending-member-id`, `declaration` | – |
| `--key-holder-alignment` | `aligned`, `data-encoding`, `packed` | `aligned` |
| `--default-extensibility` | `final`, `appendable`, `mutable` | `appendable` |
| `--defaulted-discriminator-member` | `type-default`, `stream-value` | `type-default` |
| `--element-padding` | `aligned`, `packed` | `aligned` |
| `--aggregate-delimiter` | `specification`, `never` | `specification` |
| `--sequence-element-delimiter` | `never`, `before-each-non-final-element` | `never` |
| `--wstring-code-units` | `utf16`, `utf8` | `utf16` |
| `hashed-id-counter` | no flag; `ComposeOptions::hashed_id_advances_the_counter` during lowering | "advances" (`key.rs`, `hashed_id_advances_the_counter`) |

Vendor values of the axes on which DDS implementations differ (per docs, `docs/wire-axis-flags.md`, generated by `interop-results --dialects`; values in parentheses there = not fixed by a recording, omitted here and replaced by "·"; superscript digit = XCDR version). The Cyclone columns are the recording of Cyclone DDS 11.0.1, that is `cyclone-11.0`; on the wire `cyclone` (11.1.0) departs from it only by the must-understand flag on the discriminator of a `@mutable` union, which 11.0.1 refuses:

| Axis | Cyc¹ | Cyc² | RTI¹ | RTI² | FD¹ | FD² | ODDS¹ | ODDS² |
|---|---|---|---|---|---|---|---|---|
| `collection-delimiters` | · | specification | · | never | · | enum-is-primitive | · | specification |
| `default-extensibility` | · | final | · | appendable | · | appendable | · | appendable |
| `enum-holder` | declared | declared | · | · | bit-bound-dropped | bit-bound-dropped | bit-bound-dropped | bit-bound-dropped |
| `enumerator-value` | declared | declared | declared | declared | declared | declared | ordinal | ordinal |
| `hashed-id-counter` | advances | advances | skipped | skipped | advances | advances | skipped | skipped |
| `length-codes` | · | compact | · | reuse-nested-delimiter | · | short-where-it-fits | · | sized-or-nextint |
| `map-delimiter` | · | · | · | · | · | value-only | · | · |
| `map-entries` | · | · | · | · | ascending-key | ascending-key | ascending-key | ascending-key |
| `must-understand` | declared-and-discriminator | · | declared | declared | omitted | omitted | · | declared-and-key |
| `pid-flags` | sentinel-must-understand | · | sentinel-must-understand | · | bare | · | impl-extension-members | · |
| `pl-cdr1-headers` | always-extended | · | specification | · | short-true-length | · | short-true-length | · |
| `short-pid-range` | · | · | up-to-reserved | · | up-to-reserved | · | all-fourteen-bits | · |
| `union-framing` | specification | · | specification | specification | specification | specification | branches-from-zero | branches-from-zero |
| `union-labels` | sign-extended | sign-extended | sign-extended | sign-extended | sign-extended | sign-extended | sign-extended | sign-extended |
| `wchar-width` | 2 | 2 | 4 | 2 | 2 | 2 | 2 | 2 |
| `wstring-counts` | octets | octets | characters | octets | characters | characters | octets | octets |
| `wstring-terminator` | unterminated | unterminated | terminated | unterminated | unterminated | unterminated | unterminated | unterminated |
| `wstring-unit` | 2 | 2 | 4 | 2 | 2 | 2 | 2 | 2 |
| `wstring-unit-order` | host-unswapped | host-unswapped | stream | stream | stream | stream | stream | stream |

Gate: `tools/interop-results/tests/dialect_completeness.rs` checks that `--dialect <name>` alone reproduces every recorded row of the system; row counts Cyclone 1148, RTI 1090, Fast DDS 1412, OpenDDS 1148, OpenSplice 191 (161 byte-for-byte, 30 padding-only), HDDS 326 (per docs, `0b2e8df9f6b:docs/wire-axes-followup.md`, "The gate"). The same file checks the read direction through `dialect_read_completeness.rs`. `hdds` is **opt-in** like every other dialect: `--dialect hdds` and nothing else. Its four recorded departures from XTypes 1.3 are packed collection elements (`ElementPadding::Packed`), every aggregate written as `@final` with no DHEADER and no EMHEADER (`AggregateDelimiter::Never`), a four-octet length in front of each element of a `sequence` whose element type is not `@final` (`SequenceElementDelimiter::BeforeEachNonFinalElement`), and a `wstring` written in UTF-8 (`WstringCodeUnits::Utf8`). `systems.rs:144–175` records what the column is.

Consequence for applications: if a peer deviates from `specification` on an axis and the construct occurs in the type, application and peer exchange different bytes. There is no runtime setting for this. Affected constructs per peer:

| Peer | Constructs with a deviating wire form |
|---|---|
| Cyclone | `wstring` (units in host order), negative union labels with a discriminator < 32 bit without `default:` (11.0.x only, dialect `cyclone-11.0`; 11.1.0 writes the branch), `@mutable` under XCDR1 (always extended PL header), extensibility without annotation |
| RTI | `wstring`/`wchar` under XCDR1 (characters, terminator, 4 bytes), sequence delimiters and length codes under XCDR2 |
| Fast DDS | `wstring` (characters), enum with `@bit_bound`, `map` (order, delimiter), `@mutable` (PID flags, must-understand, short PL headers), sequences of enums under XCDR2 |
| OpenDDS | enumerators with `@value`, enum with `@bit_bound`, `map`, `@mutable` (PID flags, length codes), `@mutable union` |
| HDDS | `@appendable` and `@mutable` (framed as `@final`, no DHEADER/EMHEADER/parameter header), collection elements packed, a per-element length in front of a `sequence` of a non-`@final` type, `wstring` as UTF-8, big endian (no encoder). Opt-in via `--dialect hdds` (`systems.rs:144–175`) |

### 6.4 Automatic adaptations without a switch

| Behaviour | Trigger | Source |
|---|---|---|
| encapsulation header according to declared extensibility | every writer | `crates/dcps/src/publisher.rs:3585–3603` (reason: OpenDDS `EncapsulationHeader::to_encoding`) |
| key-only ALIVE DATA is acknowledged and skipped | OpenDDS `register_instance` | `crates/rtps/src/reliable_reader.rs` (per docs, `cross-vendor-validation.md`) |
| PID flags `& 0x3FFF` when reading PL_CDR1 | RTI `PID_EXTENDED` with must-understand (`0x7F01`) | `crates/wire/src/reader.rs` (mask `0x3FFF`); tests `crates/wire/tests/vendor_reader.rs`, `crates/wire-probe/tests/pid_flag_positions.rs`. `cross-vendor-validation.md` still names the removed `crates/cdr/src/xcdr1.rs` |
| `0x0083` and `0x800f` side by side | every reply with related sample identity | `runtime.rs:17939–17947` |
| INFO_DST before SEDP and `VolatileSecure` | always | `sedp/writer.rs:565–597`, `security/volatile_secure.rs:91–94` |
| reader decodes XCDR1/XCDR2 and LE/BE according to the header | always | `crates/dcps/src/subscriber.rs:56–79` |
| padding count of the options taken off only where the payload is a multiple of four (4.2) | OpenDDS up to 3.34: a count without padding | `crates/wire-codec/src/decode.rs::padding_present`, `crates/dcps/src/runtime.rs::user_encap_body` |
| TypeLookup `instanceName` by its first 24 hexadecimal digits, any case and entity id (4.1) | Fast DDS (`…000003c2`/`…000004c2`), Dust DDS (the sender's prefix), 24 zeros | `crates/dcps/src/runtime.rs::type_lookup_request_addressee` |
| numbering of `TypeConsistencyKind` in PID 0x0074 after `0xB005` (3.2) | OpenDDS participant without bit `0x10` | `crates/discovery/src/sedp/stack.rs` (`on_participant_discovered`) |

## 7 Peer, settings, evidence

| Peer | Required settings | Evidence |
|---|---|---|
| Cyclone DDS 11.0.1 | none for standard cases. `wire.data_representation_offer: [XCDR2]` only against readers with an XCDR2 list (`-x 2`). IDL without annotation with `zerodds-idlc --default-extensibility final`. Types holding a union: `zerodds-idlc --dialect cyclone-11.0` against 11.0.x, `cyclone` against 11.1.0 (6.3). TypeObjects and identifiers as `idlc`'s: generate with that dialect and set `wire.codec_dialect` to the same; Cyclone DDS Insight needs at least the MINIMAL type flags (6.1.11, GitHub #79). Avoid constructs from 6.3. Cyclone side with `Discovery/Tag`: the same value in `discovery.domain_tag` | `crates/discovery/tests/cyclone_live_sedp.rs`; `crates/dcps/tests/cyclone_live_wlp.rs`; `crates/rtps/tests/cyclone_compliance.rs`; CI gate `tests/interop/ci/`; `tools/dcps-shapes-interop.sh` A/B, M cases, N1 |
| Fast DDS 3.6.1 | none for standard cases. Security only with RSA identity certificates (per docs). `long double` against Fast DDS on x86-64: `wire.long_double_format: x87` (6.1.9). Avoid constructs from 6.3 | `crates/discovery/tests/fastdds_live_spdp.rs`; the OMG dds-rtps cases of `rtps-vendor-1` (`tests/interop/omg/chunks.tsv`); CI gate `tests/interop/ci/`; `tools/dcps-shapes-interop.sh` C/D |
| RTI Connext 7.7.0 | ZeroDDS: none. `xtypes.key_member_bounds: ignored` if RTI writers are to send wider keys. RTI side: `transport_builtin` = `UDPv4` on the same host; extend the reader representation by XCDR2 if ZeroDDS writes XCDR2; `NDDSHOME` set | `tools/dcps-shapes-interop.sh` E/F; `tests/interop/ci/rti/USER_QOS_PROFILES.xml` (comment); `crates/rtps/src/publication_data.rs:1004–1043` (`0x8002`); `crates/discovery/src/type_lookup/server.rs:116–286` |
| OpenDDS 3.34.0 | ZeroDDS: `wire.data_representation_offer: [XCDR2]` against XCDR2-only readers; leave `wire.rtps_dialect` at the default or `opendds` (SPDP response to sender). OpenDDS side: `DCPSDefaultDiscovery` RTPS, `transport_type=rtps_udp`, `use_xtypes=no` against ZeroDDS writers without TypeObject. Types holding a union: `zerodds-idlc --dialect opendds` (6.3). `long double` on x86-64: `wire.long_double_format: x87` (6.1.9). A reader without PID 0x0074 is ALLOW_TYPE_COERCION under the default `xtypes.type_consistency_absent: vendor` (6.1.6). IDL: `DCPS_DATA_KEY` is read; a key path (`p.x`) makes `p` and `x` in the inner type keys, an array element (`a[0]`) is refused | `tools/dcps-shapes-interop.sh` G/H, M15/M16; `tests/perf/dds-roundtrip-bench/opendds_rtps.ini`; `crates/wire-probe/tests/opendds_mutable_framing.rs`; `crates/rtps/src/dialect.rs` (`SpdpResponseTargets`, 0/5 versus 5/5) |
| OpenSplice CE 6.9 | XCDR1 only, measured with `-x 1` on both sides. IDL: `#pragma keylist` is read as `idlpp` reads it (inside a module, commas, path `a.b`); no struct inheritance and no annotations on the OpenSplice side. OpenSplice sends `PID_KEY_HASH` without padding between keys of different widths (measured); `wire.codec_dialect: opensplice` makes ZeroDDS compute it the same way, the default stays §7.6.8 | `tools/opensplice/README.md`; `tools/interop-results/src/systems.rs`; `crates/idl-lower/tests/keys_and_inheritance.rs` |
| HDDS (hddsgen 1.2.0) | only little endian; the reflective runtime codecs reach it opt-in with `wire.codec_dialect: hdds`. `zerodds-idlc generate --dialect hdds` generates the Rust codec and all twenty generated codecs, which carry all three axes; each runtime tests each axis against a recorded HDDS file. Only a caller that names no target is still refused, naming `element-padding`, `sequence-element-delimiter` and `wstring-code-units` (`zerodds_lang_rules::encode::axes_the_rust_codec_carries` / `axes_the_codecs_carry_for` / `axes_the_codecs_carry`, `crates/lang-rules/tests/hdds_axes_are_refused.rs`, `crates/lang-rules/tests/hdds_rust_codec.rs`; the generated Rust against HDDS's octets: `tools/idlc/tests/dialect_byte_equality.rs::generated_rust_under_hdds_writes_and_reads_what_hdds_wrote`). RTPS runtime operation not measured | `tools/interop-results/src/systems.rs:144–175`; `crates/wire-probe/tests/hdds_fill.rs`; `crates/wire-probe/tests/hdds_dialect.rs`; projector #10372 (per docs: 5 of 17 HDDS cells octet-identical with ZeroDDS) |
| dust_dds 0.16.1 | `xtypes.key_member_bounds: ignored`: dust_dds announces the key `color` of ShapeType unbounded where the suite's IDL has `string<128>`; under XTypes 1.3 Table 19 a ZeroDDS reader refuses the writer otherwise | `tools/omg-shape-main/src/main.rs` (`suite_settings`); `tools/omg-shape-main/README.md` |
| ROS 2 (`rmw_cyclonedds_cpp`, `rmw_fastrtps_cpp`) | none via `rmw_zerodds_cpp`; `RuntimeConfig::ros_defaults` | [ros2.en.md](ros2.en.md); `crates/ros2-rmw/interop/run_multicast_free_xvendor.sh` |

## 8 Procedure "Setting dialect flags correctly"

1. **Determine peer and version.** `zerodds-admin discovery snapshot <domain>` shows the participants with their SPDP content (`tools/admin/src/main.rs:394`). The vendor ID is in `PID_VENDORID`. Versions that are not listed in `tools/interop-results/src/systems.rs` are not measured.
2. **Check the vendor side for standard wire.** RTPS discovery, UDP instead of shared memory, standard ports, same domain ID, no domain tags. On the ZeroDDS side these points look like an interop error (`tools/dcps-shapes-interop.sh`, header comment "Three configuration traps").
3. **Compare the type before setting a flag.** Generate both sides from the same IDL. Annotate extensibility or set `--default-extensibility` as the peer does. Remove or replace constructs from the table in 6.3 for this peer. With `wireprobe-zerodds --dialect <peer>` the bytes the peer expects can be compared against `--dialect specification`.
4. **Set the data representation.** Determine the reader lists of the other side. If a foreign reader accepts only XCDR2: `wire.data_representation_offer: [XCDR2]`, otherwise leave the default. If a writer of a peer writes XCDR2 and another reader requires XCDR1, separate this writer per endpoint via `DataWriterQos.data_representation`; one writer does not serve both.
5. **Align the type check.** If endpoints do not match despite the same type name: check whether the ZeroDDS endpoint announces a TypeObject (C: `*_typed`), whether the peer requires XTypes information (OpenDDS `use_xtypes`), and whether key bounds differ (`xtypes.key_member_bounds`).
6. **Change the RTPS dialect only with a reason.** Leave `wire.rtps_dialect` at the default as long as no peer rejects the dispose form or the SPDP response. If a value is set, set it in `zerodds.yaml` (typos prevent startup) instead of in the environment (typos silently fall back to the default; report only on the observability sink).
7. **Enable vendor special paths that a feature requires.** `wire.big_endian` only for measurements.
8. **Check with sample counts in both directions.** A match is not proof; the measure is the number of decoded samples (projector #10376, "The five stages of a live proof"). Template for a run: `tools/dcps-shapes-interop.sh`.
9. **Record the flag.** Store each vendor-related setting as its own drop-in (e.g. `zerodds.d/50-opendds.yaml`), so that it can be removed again together with the peer; `Config::origin_of` or the source attribution of the runtime names the file ([config.en.md](config.en.md)).

## 9 Open and contradictory points

| Point | Status |
|---|---|
| Application-side CDR dialects | The thirteen layout dialects (`zerodds_ast_layout::Dialect`) are selectable only in `wireprobe-zerodds`; `zerodds-idlc` and the runtime codecs produce the spec layout. `0b2e8df9f6b:docs/wire-axes-followup.md` ("The dialect pass: a name that reaches the product") describes them as a path to the product (D3). |
| `0x801c` request to Cyclone | has no effect: Cyclone reads vendor-specific PIDs only with the table of the sender's vendor ID (Eclipse/ADLINK, `ddsi_plist.c` 11.0.x); measured against Cyclone 11.0.1: 0 of 167 DATA with `PID_KEY_HASH` (D7). |
| GROUP-coherent sets against RTI | measured against Connext 7.7.0 (OMG `Test_CoherentSets_12`/`_21`, 3 runs each): `_21` OK, `_12` not. |
| OpenDDS reader representation list | named only in the code comment, not measured individually; M15/M16 only show that ZeroDDS reads the OpenDDS writer (XCDR2). |
| OpenSplice | live `ShapeType` (OMG `dds-rtps`, `-x 1`) and the KeyHash column of `tools/keyhash-probe` (six types, `PID_KEY_HASH` off the wire): no padding between keys of different widths, as `KEYHASH_HAS_PADDING 0` in its source says; XTypes 1.3 §7.6.8 pads. Axis `KeyHolderAlignment`, `packed` in the `opensplice` dialect (D9). |
| KeyHash under XCDR1 | Cyclone 11.0.1 and RTI 7.7.0 align the key holder to eight under XCDR1 (`@key short s; @key long long ll` → `0102 000000000000 0304…`) and to four under XCDR2 as §7.6.8 says; measured with `tools/keyhash-probe`. RTI sends it in `PID_KEY_HASH`. The `rti` and `cyclone` dialects reproduce it under XCDR1 for generated code and `wireprobe-zerodds` (`data-encoding`); the runtime always computes the KeyHash over the canonical XCDR2 holder, as it already does for order and nesting. For Cyclone the value `data-encoding` reproduces the C core up to 11.1.0 and cyclonedds-cxx `master` (PR #592); Cyclone C with PR #2517 (open) computes the KeyHash for XCDR1 from the PLAIN_CDR2 holder as §7.6.8 says, which is `aligned`. Cyclone C up to 11.1.0 decides between zero padding and MD5 by a maximum that counts the PL_CDR1 parameter headers (Cyclone issue #2498); ZeroDDS does not reproduce that (per code comment, `KeyHolderAlignment::DataEncoding` in `crates/ast-layout/src/key.rs`). Tests without a runtime change: `crates/wire-codec/tests/keyhash_xtypes_7_6_8_examples.rs`, `crates/wire-probe/tests/key_holder_alignment.rs`. |
| Cyclone 11.1.0 TypeObjects | Measured with `idlc` 11.1.0 (`cyclone-type-objects.tsv`, dialect `cyclone`) and with 11.1.0 under `-f legacy-union-member-ids` (`cyclone-11.0-type-objects.tsv`, dialect `cyclone-11.0`), 339 cases each: under the dialect of each file `type_object_bridge.rs` finds every identifier the same as Cyclone's and every COMPLETE object of a case's mapping octet for octet; under the specification's readings the identifiers part from Cyclone's at the three constructs of 6.3, "TypeObject forms" (a `@key` member, `@hashid` without argument, `@nested`/`@default_nested`/`@autoid(HASH)`), and nowhere else. For the seven recursive cases (`recursive-*`) `idlc` 11.1.0 writes identifiers of a strongly connected component (`TI_STRONGLY_CONNECTED_COMPONENT`, XTypes 1.3 §7.3.4.9.2), and both tables hold them with `idlc`'s TypeInformation. `idlc` leaves out the DHEADER before the count of the `TypeObjectSeq` (rule (12) of §7.4.3.5.3) and names the other members in the TypeInformation instead of the `SCCIdentifier`. Under the dialects `cyclone` and `cyclone-11.0` ZeroDDS forms both so (§6.3, "Recursive types"), and `type_object_bridge.rs` compares the components and the TypeInformation of the seven cases for equality; the default stays the specification's. Measured live against Cyclone DDS 11.1.0 with `idlc`'s type support (`tools/interop-live-peers`, section `scc`, projector #13766): in Cyclone's form match and samples in both directions, in the specification's form no data in either; Cyclone refuses a component hash it does not compute so itself, and a type whose TypeInformation names the `SCCIdentifier`. |
| HDDS | serialisation with crate `hdds` 1.1.2/`hddsgen` 1.2.0, dds-xtypes suite with `hdds-1.3.0_test_main`, dds-rtps suite with `hdds-1.4.8_shape_main`. The generated serialiser's four departures from XTypes 1.3 are carried by `Dialect::Hdds`, opt-in; the dialect reproduces all 326 recorded rows. |
| Endpoint QoS in Cyclone DDS Insight | Insight shows the QoS Cyclone keeps for a remote endpoint: what its SEDP announcement carries, and Cyclone's default for a policy that is absent (11.1.0 `ddsi_handle_sedp_alive_endpoint`, read from the source). HISTORY: ZeroDDS sends `PID_HISTORY` when it is not KEEP_LAST 1 (GitHub #87; `crates/dcps/tests/sedp_history_announcement.rs`); measured against Cyclone 11.1.0: its DCPSPublication and DCPSSubscription hold KEEP_ALL for the writer and the reader of a KEEP_ALL Topic (`tools/interop-live-peers/forms-check.sh run gh87`, projector #14578); Insight itself not measured. RESOURCE_LIMITS: ZeroDDS sends `PID_RESOURCE_LIMITS` when a limit is not LENGTH_UNLIMITED, Cyclone 11.1.0 reads it from an endpoint announcement (projector arc 36; not measured live). RELIABILITY: `PID_RELIABILITY` carries the endpoint's kind and `max_blocking_time` as its QoS sets them (`UserWriterConfig::reliability`, `UserReaderConfig::reliability`; before, 100 ms whatever the QoS said); no matching compares `max_blocking_time`. Cyclone refuses a whole announcement whose RESOURCE_LIMITS hold a limit below 1 other than LENGTH_UNLIMITED, `max_samples` below `max_samples_per_instance`, or a KEEP_LAST depth above `max_samples_per_instance` (`validate_resource_limits_qospolicy`, `final_validation_qos`, read from the source). |

Fixed or measured: `idlc --dialect` in the comment (`9629d14dc91`), the vendor ID exceptions in the `dialect` module header, the default writer representation in `cross-vendor-validation.md`, `PID_DOMAIN_TAG` (built, measured against Cyclone), `wire.data_representation_match: strict` (OMG `Test_DataRepresentation_0..3` against Connext, Cyclone, Fast DDS, both directions, 24/24), the security statement of projector #10376 (refers to the stages of its own chain), boolean runtime values (`true`/`false` are normalised to `1`/`0`, test `every_boolean_setting_reads_true_and_false_as_the_digits`).
