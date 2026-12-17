# @zerodds/wasm — ZeroDDS WASM bindings

WASM bindings over `zerodds-wire` (the Rust reference XCDR1/XCDR2 codec,
`crates/wire`) to JS/TS via `wasm-bindgen`, plus a TypeScript
DCPS-over-WebSocket runtime, for browser and Node WASM environments.
`CdrEncoder`/`CdrDecoder` are `zerodds-wire`'s `Writer`/`Reader` — the same
runtime the generated Rust encoders call — and not a second, hand-written
codec (an earlier `src/cdr/` TypeScript copy of one was removed; it had
drifted from the spec — XTypes 1.3 §7.4.3.4.2's EMHEADER length code 3 with a
NEXTINT for a variable-length `@mutable` member, which desyncs a conformant
reader). Published as the `@zerodds/wasm` npm package (`dist/index.js`
combines the wasm codec glue with the DCPS layer).

## Scope

**In scope:**
- `CdrEncoder` — writes primitives, strings, bytes
- `CdrDecoder` — reads primitives, strings
- LE/BE endianness via 0/1 constants
- the encoding version as the constructors' second argument: 1 (XCDR1,
  `MAXALIGN` 8, the default) or 2 (XCDR2, `MAXALIGN` 4), DDS-XTypes 1.3
  §7.4.3.2.2 Table 37; `encodingXcdr1()`, `encodingXcdr2()`, `maxAlign()`
- DDS-TS 1.0 vendor-spec-conform TS PSM (see
  `documentation/specs/dds-ts-1.0/`)
- **DDS-TS 1.0 Annex C WASM-Bindings Profile** — a browser DCPS runtime
  (`src/dcps/`): `DomainParticipantFactory.instance()`,
  `createParticipantWebSocket(url, domain)`, and the participant / topic /
  publisher / subscriber / writer / reader entities, speaking the binary
  frames of zerodds-ws-bridge-1.0 §4.3 to the daemon `zerodds-ws-bridged`, a
  WebSocket connection per topic on the topic's path (§4.2). Both the
  fluent facade (`facade.ts`) and the normative flat C.2 operations
  (`operations.ts`, signature-for-signature with the spec) are exported.
  A topic of a type with the TypeSupport `zerodds-idlc generate --lang
  typescript` emits (`createTypedTopic(name, support)`, or
  `registerTypeSupport` before `createTopic` with the type name) writes
  under the encapsulation header that support's `extensibility` and
  `representation` name (`typesupport.ts`; XCDR2 `00 07`, `00 09`, `00 0b`
  for `@final`, `@appendable`, `@mutable`, XCDR1 `00 01`, `00 01`, `00 03`,
  little endian); a topic without one writes under `00 07 00 00`.

**Out of scope:**
- Native UDP / multicast in the browser — WASM cannot do that; the WebSocket
  bridge (`crates/websocket-bridge/`) is the off-host transport per Annex C.4.1
  (browser transport SHALL be WebSocket / WebTransport / HTTP-3). The DCPS
  layer here is the browser-side client of that bridge.
- RTPS wire decode in the browser — theoretically possible, but without
  a UDP path rarely useful.
- KeyHash computation (XTypes 1.3 §7.6.8) — the removed `src/cdr/` carried
  one; `zerodds-wire` has none to wrap, so this is an open gap rather than a
  reintroduced local copy of the removed codec.

## Build

```bash
cd crates/ts-wasm
# 1. wasm codec (Node + Web targets):
npm run build:wasm
#    (= wasm-pack build --release --target web  --out-dir pkg-web
#       wasm-pack build --release --target nodejs --out-dir pkg-node)
# 2. TypeScript DCPS layer -> dist/:
npm install
npm run build        # tsc -p tsconfig.json
```

## Tests

```bash
npm test
# = node --test test/smoke.test.mjs           (wasm codec roundtrip)
#   node --test --import tsx test/dcps.test.ts (DCPS-over-WebSocket roundtrip,
#                                               flat C.2 ops, handle sentinel)
```

The codec smoke verifies the encode/decode roundtrip in LE/BE, bytes blob,
version. The DCPS test stands up an in-process bridge and drives a full browser
pub/sub roundtrip plus the Annex C.2 flat operations and C.5.3 handle cleanup,
and the header a writer writes for each extensibility and representation of
its topic's TypeSupport. Against the daemon `zerodds-ws-bridged`, with
generated TypeSupports and Rust readers, the same headers are held in
`tests/integration/tests/bindings_ffi.rs` (`wsbridge_4_3_a_wasm_writer_*`).

## Use-case examples

### CDR validation in the browser frontend

```ts
import init, { CdrEncoder } from "@zerodds/wasm";
await init();
const enc = new CdrEncoder(0, 2); // little-endian, XCDR2
enc.writeU32(temperature);
enc.writeString(sensorId);
const cdr = enc.finish();
ws.send(cdr); // to the WebSocket gateway
```

### Schema-conform type check without a server roundtrip

Validate form inputs against the IDL type before they go over the wire:
the encoder enforces range checks (e.g. write_u8 rejects 256),
alignment bugs become visible locally.

## Bundle size

- Node build (`pkg-node/`): WASM ~ 45 kB optimized via `wasm-opt -Oz`
- Web build (`pkg-web/`): identical WASM, only different JS glue.
