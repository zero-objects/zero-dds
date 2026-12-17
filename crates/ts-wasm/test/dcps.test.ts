// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//
// dcps.test.ts — browser DCPS-over-WebSocket (DDS-TS Annex C) through the
// binary frames of zerodds-ws-bridge-1.0.
//
// The frame layout and the topic paths are held to the specification's text
// (§4.3, the example of §5.1). The facade and the flat C.2 operations run
// against an in-process WebSocket server that routes by path as the daemon
// does (§4.2) and hands every binary frame a client sends to the
// connections on the same path, so the client stack runs without a browser;
// the daemon itself is the peer in tests/integration/tests/bindings_ffi.rs.
// The browser uses the same code with the global `WebSocket`; here the Node
// `ws` package is injected through a WebSocketFactory.
//
// The header a writer puts before a body is held to DDSI-RTPS 2.5 §10.5 and
// DDS-XTypes 1.3 Table 60 for the extensibility and representation of the
// topic's TypeSupport. The TypeSupports here are written by hand in the shape
// `zerodds-idlc generate --lang typescript` emits, with bodies stated from
// DDS-XTypes 1.3 §7.4.3.5; a generated one against the daemon is the case
// `wsbridge_4_3_a_wasm_writer_*` of tests/integration/tests/bindings_ffi.rs.

import test from "node:test";
import assert from "node:assert/strict";
import { WebSocket, WebSocketServer } from "ws";

import {
  BridgeTransport,
  DomainParticipant,
  DomainParticipantFactory,
  SUBPROTOCOL,
  decodeFrame,
  encapsulationOf,
  encodeFrame,
  representationIdentifier,
  sampleFromBytes,
  topicPath,
  type TypeSupport,
  type WebSocketLike,
} from "../src/index.js";
import {
  registerParticipant,
  registerTypeSupport,
  createTopic,
  createPublisher,
  createSubscriber,
  createDataWriter,
  createDataReader,
  writeSample,
  takeSamples,
  deleteParticipant,
} from "../src/index.js";

/// An in-process server routing by path (§4.2): a binary frame a client
/// sends goes to every connection on its path, the sender's included, as the
/// daemon's DDS writer and reader of one topic would carry it. It records the
/// paths and the subprotocols the clients asked for, and every binary frame
/// with the path it came on.
function startBridge(): Promise<{
  url: string;
  paths: string[];
  protocols: string[];
  frames: { path: string; frame: Uint8Array }[];
  close: () => Promise<void>;
}> {
  const paths: string[] = [];
  const protocols: string[] = [];
  const frames: { path: string; frame: Uint8Array }[] = [];
  return new Promise((resolve) => {
    const wss = new WebSocketServer(
      {
        port: 0,
        handleProtocols: (offered) => {
          protocols.push(...offered);
          return offered.has(SUBPROTOCOL) ? SUBPROTOCOL : false;
        },
      },
      () => {
        const addr = wss.address();
        const port = typeof addr === "object" && addr ? addr.port : 0;
        resolve({
          url: `ws://127.0.0.1:${port}`,
          paths,
          protocols,
          frames,
          close: () => new Promise<void>((r) => wss.close(() => r())),
        });
      },
    );
    const pathOf = new Map<unknown, string>();
    wss.on("connection", (ws, req) => {
      const path = req.url ?? "/";
      paths.push(path);
      pathOf.set(ws, path);
      ws.on("message", (raw, isBinary) => {
        if (!isBinary) return;
        const frame = new Uint8Array(raw as Buffer);
        assert.ok(decodeFrame(frame), "the client sends binary frames of §4.3");
        frames.push({ path, frame });
        for (const client of wss.clients) {
          if (pathOf.get(client) === path) client.send(frame);
        }
      });
    });
  });
}

const nodeWsFactory = (url: string, protocols?: string[]): WebSocketLike =>
  new WebSocket(url, protocols) as unknown as WebSocketLike;

test("wsbridge 5.1: the topic path is the slug of the topic name", () => {
  // The example of zerodds-ws-bridge-1.0 §5.1.
  assert.equal(topicPath("Chat::Message"), "/topics/chat/message");
  // Step 3: every other character outside [a-z0-9/_-] is an underscore.
  assert.equal(topicPath("Sensor Reading!"), "/topics/sensor_reading_");
});

test("wsbridge 4.3: a sample frame is ZDB1, flags, the encapsulation header, the payload", () => {
  const frame = encodeFrame(new Uint8Array([7, 0, 0, 0]));
  // `ZDB1`, flags 0, `00 07 00 00` (XCDR2 little endian), the payload.
  assert.deepEqual(
    Array.from(frame),
    [0x5a, 0x44, 0x42, 0x31, 0x00, 0x00, 0x07, 0x00, 0x00, 7, 0, 0, 0],
  );
  const back = decodeFrame(frame)!;
  assert.equal(back.flags, 0);
  assert.equal(back.identifier, 0x0007);
  assert.deepEqual(Array.from(back.payload), [7, 0, 0, 0]);
  // Shorter than magic, flags and header; another magic; no CDR representation.
  assert.equal(decodeFrame(new Uint8Array([0x5a, 0x44, 0x42, 0x31, 0, 0, 7, 0])), null);
  assert.equal(decodeFrame(new Uint8Array([0x5a, 0x44, 0x42, 0x32, 0, 0, 7, 0, 0])), null);
  assert.equal(decodeFrame(new Uint8Array([0x5a, 0x44, 0x42, 0x31, 0, 0, 0x04, 0, 0])), null);
});

test("wasm DCPS facade: a writer's sample reaches the reader of its topic over the topic's path", async () => {
  const bridge = await startBridge();
  try {
    const factory = DomainParticipantFactory.instance();
    const participant = await factory.createParticipantWebSocket(
      bridge.url,
      0,
      nodeWsFactory,
    );

    const topic = participant.createBytesTopic("Chat::Message");
    const writer = participant.createPublisher().createBytesWriter(topic);
    const reader = participant.createSubscriber().createBytesReader(topic);

    await writer.waitForMatchedSubscription(1, 5000);
    await reader.waitForMatchedPublication(1, 5000);
    // One connection for the topic, on its path, asking for the binary
    // frames' subprotocol (§4.1).
    assert.deepEqual(bridge.paths, ["/topics/chat/message"]);
    assert.ok(bridge.protocols.includes(SUBPROTOCOL));

    writer.write(new TextEncoder().encode("hello from browser"));

    const ready = await reader.waitForData(3000);
    assert.equal(ready, true, "waitForData timed out");

    const decoded = reader.take().map((b) => new TextDecoder().decode(b));
    assert.deepEqual(decoded, ["hello from browser"]);

    participant.destroy();
  } finally {
    await bridge.close();
  }
});

test("wasm DCPS flat C.2 operations: handle table roundtrip", async () => {
  const bridge = await startBridge();
  try {
    const participant = await DomainParticipantFactory.instance().createParticipantWebSocket(
      bridge.url,
      0,
      nodeWsFactory,
    );
    const p = registerParticipant(participant);

    const t = createTopic(p, "Echo", "PrimitiveSample");
    const pub = createPublisher(p);
    const sub = createSubscriber(p);
    const w = createDataWriter(pub, t);
    const r = createDataReader(sub, t);

    const xcdr2 = new Uint8Array([7, 0, 0, 0]); // a 'long v = 7' LE payload
    // Written before the topic's connection is open: it goes out when it is.
    writeSample(w, xcdr2);

    // Poll takeSamples within 1s (Annex C.5.1).
    let samples = takeSamples(r, 10);
    for (let i = 0; i < 100 && samples.length === 0; i++) {
      await new Promise((res) => setTimeout(res, 10));
      samples = takeSamples(r, 10);
    }
    assert.equal(samples.length, 1, "expected exactly one sample");
    assert.equal(samples[0].info.validData, true);
    assert.equal(samples[0].info.bigEndian, false);
    assert.deepEqual(Array.from(samples[0].bytes), [7, 0, 0, 0]);
    assert.equal(samples[0].info.representation, 2);
    // No TypeSupport is registered under "PrimitiveSample": XCDR2 little
    // endian, the header of a @final type.
    assert.deepEqual(
      bridge.frames.map((f) => [f.path, Array.from(f.frame.subarray(5, 9))]),
      [["/topics/echo", [0x00, 0x07, 0x00, 0x00]]],
    );

    deleteParticipant(p);
    assert.throws(() => takeSamples(r, 1), /invalid or deleted reader/);
  } finally {
    await bridge.close();
  }
});

test("wasm DCPS: invalid-handle sentinel rejects at runtime (Annex C.1.1)", () => {
  assert.throws(() => takeSamples(0 as never, 1), RangeError);
});

// The byte order comes from the frame's encapsulation header (DDSI-RTPS 2.5
// §10.5: the identifiers of big endian are even), the instance state from its
// flags (§4.3: bit 0 a dispose, bit 2 an unregister); an `error` control
// message (§4.4) is kept for its topic. Drives a fake socket directly.
test("wsbridge 4.3: the header names the byte order, the flags the instance state", async () => {
  type MsgCb = (ev: { data: unknown }) => void;
  const listeners: Record<string, ((ev: unknown) => void)[]> = {};
  const fake = {
    send() {},
    close() {},
    addEventListener(type: string, cb: (ev: unknown) => void) {
      (listeners[type] ??= []).push(cb);
    },
  };
  const transport = await BridgeTransport.connect("ws://fake", () => fake as never);
  transport.subscribe("T");

  const emit = (data: unknown) =>
    (listeners["message"] as MsgCb[] | undefined)?.forEach((cb) => cb({ data }));
  const frame = (flags: number, identifier: number, payload: number[]) =>
    new Uint8Array([0x5a, 0x44, 0x42, 0x31, flags, 0x00, identifier, 0x00, 0x00, ...payload]).buffer;

  emit(frame(0x00, 0x07, [1, 2])); // XCDR2 little endian
  emit(frame(0x00, 0x06, [1, 2])); // XCDR2 big endian
  emit(frame(0x01, 0x06, [3])); // a dispose with its key holder
  emit(frame(0x04, 0x06, [3])); // an unregister
  emit(frame(0x00, 0x03, [5])); // XCDR1 PL_CDR little endian
  emit(JSON.stringify({ op: "error", code: 404, message: "T is not bridged in" }));

  const drained = transport.drain("T", 0);
  assert.equal(drained.length, 5);
  assert.deepEqual(
    drained.map((s) => s.identifier),
    [0x0007, 0x0006, 0x0006, 0x0006, 0x0003],
  );
  const samples = drained.map(sampleFromBytes);
  assert.deepEqual(
    samples.map((s) => [s.info.bigEndian, s.info.validData, s.info.instanceState, s.info.representation]),
    [
      [false, true, "alive", 2],
      [true, true, "alive", 2],
      [true, false, "not_alive_disposed", 2],
      [true, false, "not_alive_no_writers", 2],
      [false, true, "alive", 0],
    ],
  );
  assert.deepEqual(transport.errors.get("T"), ["404 T is not bridged in"]);
});

// ---- The header of a topic's TypeSupport ----

const sleep = (ms: number): Promise<void> => new Promise((r) => setTimeout(r, ms));

/// The sample of the hand-written TypeSupports: `struct S { unsigned long v; }`.
interface V {
  v: number;
}

/// `struct S { unsigned long v; }` under `extensibility` and XCDR2, written
/// by hand in the shape of a generated TypeSupport. The bodies are the ones
/// DDS-XTypes 1.3 §7.4.3.5 gives it: the member alone (@final), a DHEADER of
/// 4 before it (@appendable), a DHEADER of 8 and the EMHEADER of member id 0
/// with length code 2 (`20 00 00 00` read little endian) before it
/// (@mutable). `encode` writes little endian; `decode` reads either order
/// and records the byte order and representation it was asked for.
function handSupport(extensibility: number): TypeSupport<V> & { readonly decodes: [string, number][] } {
  const decodes: [string, number][] = [];
  const at = [0, 4, 8][extensibility];
  return {
    typeName: `test::S${extensibility}`,
    extensibility,
    representation: 2,
    decodes,
    encode(sample: V, endian: "le" | "be" = "le", representation = 2): Uint8Array {
      if (endian !== "le" || representation !== 2) {
        throw new Error("this hand-written codec writes XCDR2 little endian");
      }
      const member = [sample.v & 0xff, (sample.v >> 8) & 0xff, (sample.v >> 16) & 0xff, sample.v >>> 24];
      const prefix = [[], [4, 0, 0, 0], [8, 0, 0, 0, 0x00, 0x00, 0x00, 0x20]][extensibility];
      return new Uint8Array([...prefix, ...member]);
    },
    decode(
      bytes: Uint8Array,
      offset = 0,
      length: number = bytes.length - offset,
      endian: "le" | "be" = "le",
      representation = 2,
    ): V {
      decodes.push([endian, representation]);
      const body = bytes.subarray(offset, offset + length);
      const view = new DataView(body.buffer, body.byteOffset, body.byteLength);
      return { v: view.getUint32(at, endian === "le") };
    },
  };
}

/// A socket that records the binary frames sent on it and hands the events
/// it is given to the transport (one socket for every topic).
function fakeSocket(): {
  factory: () => WebSocketLike;
  sent: Uint8Array[];
  emit: (type: string, ev?: unknown) => void;
} {
  const listeners: Record<string, ((ev: unknown) => void)[]> = {};
  const sent: Uint8Array[] = [];
  const socket = {
    send(data: string | Uint8Array) {
      if (typeof data !== "string") sent.push(data);
    },
    close() {},
    addEventListener(type: string, cb: (ev: unknown) => void) {
      (listeners[type] ??= []).push(cb);
    },
  };
  return {
    factory: () => socket as unknown as WebSocketLike,
    sent,
    emit: (type, ev) => listeners[type]?.forEach((cb) => cb(ev)),
  };
}

test("typesupport: the header follows the extensibility and the representation (DDSI-RTPS 2.5 §10.5, DDS-XTypes 1.3 Table 60)", () => {
  const header = (extensibility: number, representation: number, bigEndian = false) =>
    Array.from(encapsulationOf({ extensibility, representation }, bigEndian));
  // XCDR2: CDR2 (@final), D_CDR2 (@appendable), PL_CDR2 (@mutable).
  assert.deepEqual(header(0, 2), [0x00, 0x07, 0x00, 0x00]);
  assert.deepEqual(header(1, 2), [0x00, 0x09, 0x00, 0x00]);
  assert.deepEqual(header(2, 2), [0x00, 0x0b, 0x00, 0x00]);
  assert.deepEqual(header(0, 2, true), [0x00, 0x06, 0x00, 0x00]);
  assert.deepEqual(header(1, 2, true), [0x00, 0x08, 0x00, 0x00]);
  assert.deepEqual(header(2, 2, true), [0x00, 0x0a, 0x00, 0x00]);
  // XCDR1: CDR for @final and @appendable, PL_CDR for @mutable.
  assert.deepEqual(header(0, 0), [0x00, 0x01, 0x00, 0x00]);
  assert.deepEqual(header(1, 0), [0x00, 0x01, 0x00, 0x00]);
  assert.deepEqual(header(2, 0), [0x00, 0x03, 0x00, 0x00]);
  assert.deepEqual(header(0, 0, true), [0x00, 0x00, 0x00, 0x00]);
  assert.deepEqual(header(1, 0, true), [0x00, 0x00, 0x00, 0x00]);
  assert.deepEqual(header(2, 0, true), [0x00, 0x02, 0x00, 0x00]);
  // No header for an extensibility or a representation outside the two
  // fields' values.
  assert.throws(() => representationIdentifier({ extensibility: 3, representation: 2 }), RangeError);
  assert.throws(() => representationIdentifier({ extensibility: 0, representation: 1 }), RangeError);
});

test("wasm DCPS facade: a writer writes under the header of its topic's TypeSupport, the reader decodes with it", async () => {
  const bridge = await startBridge();
  try {
    const participant = await DomainParticipantFactory.instance().createParticipantWebSocket(
      bridge.url,
      0,
      nodeWsFactory,
    );
    const cases = [
      { extensibility: 0, topic: "Ext::Final", path: "/topics/ext/final", header: [0x00, 0x07, 0x00, 0x00] },
      { extensibility: 1, topic: "Ext::Appendable", path: "/topics/ext/appendable", header: [0x00, 0x09, 0x00, 0x00] },
      { extensibility: 2, topic: "Ext::Mutable", path: "/topics/ext/mutable", header: [0x00, 0x0b, 0x00, 0x00] },
    ];
    for (const c of cases) {
      const support = handSupport(c.extensibility);
      const topic = participant.createTypedTopic(c.topic, support);
      assert.equal(topic.typeName, support.typeName);
      assert.deepEqual(Array.from(topic.encapsulation), c.header);
      const writer = participant.createPublisher().createDataWriter(topic);
      const reader = participant.createSubscriber().createDataReader(topic);
      await writer.waitForMatchedSubscription(1, 5000);
      await reader.waitForMatchedPublication(1, 5000);

      writer.write({ v: 42 });
      assert.equal(await reader.waitForData(3000), true, `${c.topic}: waitForData timed out`);
      assert.deepEqual(reader.take(), [{ v: 42 }]);
      assert.deepEqual(support.decodes, [["le", 2]]);
      // `ZDB1`, flags 0, the header of the extensibility, the body the
      // support encoded.
      assert.deepEqual(
        bridge.frames.filter((f) => f.path === c.path).map((f) => Array.from(f.frame)),
        [[0x5a, 0x44, 0x42, 0x31, 0x00, ...c.header, ...support.encode({ v: 42 })]],
      );
    }
    participant.destroy();
  } finally {
    await bridge.close();
  }
});

test("wasm DCPS flat C.2: writeSample writes under the header of the TypeSupport registered for the topic's type", async () => {
  const bridge = await startBridge();
  try {
    const participant = await DomainParticipantFactory.instance().createParticipantWebSocket(
      bridge.url,
      0,
      nodeWsFactory,
    );
    const p = registerParticipant(participant);
    const support = handSupport(2);
    registerTypeSupport(p, support);
    // The name again with the same form is ignored; with another form it
    // throws.
    registerTypeSupport(p, handSupport(2));
    assert.throws(
      () => registerTypeSupport(p, { ...handSupport(1), typeName: support.typeName }),
      /test::S2 is registered with extensibility 2/,
    );

    const t = createTopic(p, "Typed", support.typeName);
    const w = createDataWriter(createPublisher(p), t);
    const r = createDataReader(createSubscriber(p), t);
    writeSample(w, support.encode({ v: 7 }));

    let samples = takeSamples(r, 10);
    for (let i = 0; i < 100 && samples.length === 0; i++) {
      await sleep(10);
      samples = takeSamples(r, 10);
    }
    assert.equal(samples.length, 1, "expected exactly one sample");
    const { bytes, info } = samples[0];
    assert.equal(info.representation, 2);
    assert.deepEqual(
      support.decode(bytes, 0, bytes.length, info.bigEndian ? "be" : "le", info.representation),
      { v: 7 },
    );
    assert.deepEqual(
      bridge.frames.map((f) => [f.path, Array.from(f.frame.subarray(5, 9))]),
      [["/topics/typed", [0x00, 0x0b, 0x00, 0x00]]],
    );
    deleteParticipant(p);
  } finally {
    await bridge.close();
  }
});

test("wsbridge 4.3: BridgeTransport.publish writes under the header its caller names", async () => {
  const fake = fakeSocket();
  const transport = await BridgeTransport.connect("ws://fake", fake.factory);
  transport.publish("T", new Uint8Array([1]), new Uint8Array([0x00, 0x0b, 0x00, 0x00]));
  transport.publish("T", new Uint8Array([2]));
  fake.emit("open");
  assert.deepEqual(
    fake.sent.map((f) => Array.from(f.subarray(5, 10))),
    [
      [0x00, 0x0b, 0x00, 0x00, 1],
      [0x00, 0x07, 0x00, 0x00, 2],
    ],
  );
  transport.close();
});

test("wasm DCPS facade: a topic of an XCDR1 TypeSupport writes under CDR or PL_CDR", async () => {
  const fake = fakeSocket();
  const participant = new DomainParticipant(await BridgeTransport.connect("ws://fake", fake.factory), 0);
  const xcdr1 = (extensibility: number): TypeSupport<V> => ({
    typeName: `test::X${extensibility}`,
    extensibility,
    representation: 0,
    encode() {
      throw new Error("no sample is encoded in this test");
    },
    decode() {
      throw new Error("no sample is decoded in this test");
    },
  });
  const publisher = participant.createPublisher();
  for (const [extensibility, name] of [
    [0, "F"],
    [1, "A"],
    [2, "M"],
  ] as const) {
    publisher
      .createBytesWriter(participant.createTypedTopic(name, xcdr1(extensibility)))
      .write(new Uint8Array([9, 0, 0, 0]));
  }
  fake.emit("open");
  assert.deepEqual(
    fake.sent.map((f) => Array.from(f.subarray(5, 9))),
    [
      [0x00, 0x01, 0x00, 0x00],
      [0x00, 0x01, 0x00, 0x00],
      [0x00, 0x03, 0x00, 0x00],
    ],
  );
  participant.destroy();
});

test("wasm DCPS facade: the typed reader decodes in the byte order of the header and refuses another format", async () => {
  const fake = fakeSocket();
  const participant = new DomainParticipant(await BridgeTransport.connect("ws://fake", fake.factory), 0);
  const support = handSupport(1);
  const topic = participant.createTypedTopic("T", support);
  const reader = participant.createSubscriber().createDataReader(topic);
  const frame = (identifier: number, body: number[]) =>
    new Uint8Array([0x5a, 0x44, 0x42, 0x31, 0x00, 0x00, identifier, 0x00, 0x00, ...body]).buffer;

  // D_CDR2 big endian: the DHEADER 4, then v = 42.
  fake.emit("message", { data: frame(0x08, [0, 0, 0, 4, 0, 0, 0, 0x2a]) });
  assert.deepEqual(reader.take(), [{ v: 42 }]);
  assert.deepEqual(support.decodes, [["be", 2]]);
  // CDR2 little endian frames a @final body, without DHEADER: refused, not
  // read as the @appendable one.
  fake.emit("message", { data: frame(0x07, [0x2a, 0, 0, 0]) });
  assert.throws(
    () => reader.take(),
    /test::S1: a sample under encapsulation 0x0007; the TypeSupport reads 0x0008 or 0x0009/,
  );
  assert.equal(support.decodes.length, 1);

  // A topic without TypeSupport has no typed endpoints.
  const bytesTopic = participant.createBytesTopic("B");
  assert.throws(() => participant.createPublisher().createDataWriter(bytesTopic), /has no TypeSupport/);
  assert.throws(() => participant.createSubscriber().createDataReader(bytesTopic), /has no TypeSupport/);
  participant.destroy();
});
