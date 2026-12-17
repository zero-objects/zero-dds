// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//
// The WASM publisher of tests/integration/tests/bindings_ffi.rs
// (`wsbridge_4_3_a_wasm_writer_*`): the DCPS client of zerodds-ts-wasm
// (DDS-TS Annex C, crates/ts-wasm/src/dcps) writing typed samples through the
// daemon zerodds-ws-bridged (zerodds-ws-bridge-1.0), each topic with the
// TypeSupport `zerodds-idlc generate --lang typescript` emitted for its type.
// The TypeSupport encodes the body and names the encapsulation header. Run
// from crates/ts-wasm, whose packages hold `ws` and tsx:
//
//   node --import tsx pub_wasm.mts <bridge url> <generated module> <samples> (<topic> <TypeSupport>)...
//
// `<TypeSupport>` is the name of the const in the module's namespace
// `integration` (`WasmFinalTypeSupport`). Sample `seq` of every topic is
// `{ seq, text: "wasm" + seq in three digits }`.
//
// The daemon's DataWriter of a topic may match a DataReader of the test later
// than the reader matches it, and a VOLATILE sample written before that
// reaches no reader; the bridge reports no discovery (zerodds-ws-bridge-1.0
// §4.4). So, once the connections are open, the writer writes a probe
// `{ seq: 4294967295, text: "probe00" }` on every topic every 50 ms until the
// test sends the line `go` (each reader took one), then the samples, once.
//
// Protocol: `EVENT header <topic> <hex>` per topic (the header its writers
// write under), `EVENT matched` once every topic's connection is open, the
// probes until the line `go` on standard input, `EVENT probes n=<count>` and
// `EVENT written n=<count>` after the writes; after standard input closed
// `EVENT error <topic> <message>` per error frame of the daemon (§4.4),
// `EVENT errors n=<count>`, `EVENT done`.

import { createRequire } from "node:module";
import { createInterface } from "node:readline";
import { pathToFileURL } from "node:url";

import { DomainParticipant, type TypedDataWriter } from "../../../../crates/ts-wasm/src/dcps/facade.js";
import { BridgeTransport, type WebSocketLike } from "../../../../crates/ts-wasm/src/dcps/transport.js";
import type { TypeSupport } from "../../../../crates/ts-wasm/src/dcps/typesupport.js";

// `ws` resolves from the crate's own packages.
const require = createRequire(new URL("../../../../crates/ts-wasm/package.json", import.meta.url));
const { WebSocket } = require("ws") as {
  WebSocket: new (url: string, protocols?: string[]) => WebSocketLike;
};

interface WasmSample {
  seq: number;
  text: string;
}

/// The probe of every topic: an `unsigned long` no sample of the test has,
/// seven characters as every sample's text.
const PROBE: WasmSample = { seq: 4294967295, text: "probe00" };
/// How often the probes go out.
const PROBE_PERIOD_MS = 50;

function hex(octets: Uint8Array): string {
  return Buffer.from(octets).toString("hex");
}

async function main(argv: string[]): Promise<number> {
  if (argv.length < 5 || (argv.length - 3) % 2 !== 0) {
    console.error(
      "usage: pub_wasm.mts <bridge url> <generated module> <samples> (<topic> <TypeSupport>)...",
    );
    return 2;
  }
  const [url, modulePath, samples, ...pairs] = argv;
  const count = Number(samples);
  const generated = (await import(pathToFileURL(modulePath).href)) as {
    integration?: Record<string, unknown>;
  };
  const transport = await BridgeTransport.connect(url, (u, protocols) => {
    const ws = new WebSocket(u, protocols);
    // What ends a topic's connection, on standard error for the transcript;
    // the `ws` package passes the close code and reason with the event.
    const events = ws as unknown as {
      addEventListener(type: string, cb: (ev: unknown) => void): void;
    };
    events.addEventListener("close", (ev) => {
      const e = ev as { code?: number; reason?: string };
      console.error(`websocket ${u} closed: ${e.code ?? ""} ${e.reason ?? ""}`);
    });
    events.addEventListener("error", (ev) => {
      const e = ev as { message?: string };
      console.error(`websocket ${u} error: ${e.message ?? String(ev)}`);
    });
    return ws;
  });
  const participant = new DomainParticipant(transport, 0);
  const topics: string[] = [];
  try {
    const writers: TypedDataWriter<WasmSample>[] = [];
    const publisher = participant.createPublisher();
    for (let i = 0; i < pairs.length; i += 2) {
      const [topicName, supportName] = [pairs[i], pairs[i + 1]];
      const support = generated.integration?.[supportName] as TypeSupport<WasmSample> | undefined;
      if (!support) {
        console.error(`${modulePath} has no integration.${supportName}`);
        return 1;
      }
      const topic = participant.createTypedTopic(topicName, support);
      console.log(`EVENT header ${topicName} ${hex(topic.encapsulation)}`);
      topics.push(topicName);
      writers.push(publisher.createDataWriter(topic));
    }
    try {
      for (const writer of writers) await writer.waitForMatchedSubscription(1, 10000);
    } catch (e) {
      console.log("EVENT unmatched " + String(e));
      return 1;
    }
    console.log("EVENT matched");
    const stdin = createInterface({ input: process.stdin })[Symbol.asyncIterator]();
    let probes = 0;
    const probe = () => {
      for (const writer of writers) writer.write(PROBE);
      probes++;
    };
    probe();
    const timer = setInterval(probe, PROBE_PERIOD_MS);
    const go = await stdin.next();
    clearInterval(timer);
    console.log(`EVENT probes n=${probes}`);
    if (go.done || go.value.trim() !== "go") {
      console.log("EVENT stopped before go");
      return 1;
    }
    let written = 0;
    for (const writer of writers) {
      for (let seq = 0; seq < count; seq++) {
        writer.write({ seq, text: "wasm" + String(seq).padStart(3, "0") });
        written++;
      }
    }
    console.log(`EVENT written n=${written}`);
    while (!(await stdin.next()).done) {
      // Standard input stays open until the test has taken the samples.
    }
    let errors = 0;
    for (const topicName of topics) {
      for (const message of transport.errors.get(topicName) ?? []) {
        console.log(`EVENT error ${topicName} ${message}`);
        errors++;
      }
    }
    console.log(`EVENT errors n=${errors}`);
    console.log("EVENT done");
    return 0;
  } finally {
    participant.destroy();
  }
}

process.exitCode = await main(process.argv.slice(2));
