// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//
// facade.ts — fluent browser DCPS API over the websocket-bridge transport.
//
// This is the ergonomic instance-method facade used by the @zerodds/wasm
// quickstart (DomainParticipantFactory.instance() ->
// createParticipantWebSocket -> participant.createBytesTopic ->
// publisher.createBytesWriter / subscriber.createBytesReader). The flat,
// signature-for-signature DDS-TS Annex C.2 surface is in `operations.ts`; both
// drive the same BridgeTransport.
//
// A topic carries the TypeSupport of its type when it has one
// (`createTypedTopic`, or `createTopic` with a type name registered through
// `registerTypeSupport`). Its writers put the header that support's
// extensibility and representation name before every body, and its typed
// readers decode with it (`typesupport.ts`): header and body come from the
// same description of the type. A topic without one writes under XCDR2
// little endian, the header of a `@final` type.

import {
  BridgeTransport,
  XCDR2_LE,
  type WebSocketFactory,
} from "./transport.js";
import { type DataAvailableCallback, type Sample } from "./handles.js";
import { sampleFromBytes } from "./operations.js";
import {
  type TypeSupport,
  decodeWithSupport,
  encapsulationOf,
} from "./typesupport.js";

/// Entry point: the DDS DomainParticipantFactory singleton, browser flavour.
export class DomainParticipantFactory {
  private static singleton: DomainParticipantFactory | null = null;

  private constructor() {}

  /// Returns the process-wide factory instance.
  static instance(): DomainParticipantFactory {
    if (!DomainParticipantFactory.singleton) {
      DomainParticipantFactory.singleton = new DomainParticipantFactory();
    }
    return DomainParticipantFactory.singleton;
  }

  /// A participant on `domainId` through the ZeroDDS websocket bridge at
  /// `url` (`ws://host:port`). The bridge fronts a native DDS domain; the
  /// browser speaks DCPS to it over WebSocket (Annex C.4.1: browser transport
  /// SHALL be WebSocket / WebTransport / HTTP-3, never native UDP-multicast),
  /// a connection per topic (zerodds-ws-bridge-1.0 §4.2). `domainId` is the
  /// domain the bridge was started on; the bridge's configuration fixes it.
  async createParticipantWebSocket(
    url: string,
    domainId: number,
    factory?: WebSocketFactory,
  ): Promise<DomainParticipant> {
    const transport = await BridgeTransport.connect(url, factory);
    return new DomainParticipant(transport, domainId);
  }
}

/// A browser DomainParticipant bound to one bridge connection.
export class DomainParticipant {
  private disposed = false;
  /// The TypeSupports registered with this participant, by type name.
  private readonly types = new Map<string, TypeSupport<unknown>>();

  constructor(
    private readonly transport: BridgeTransport,
    private readonly domain: number,
  ) {}

  /// The DDS domain id this participant joined.
  domainId(): number {
    return this.domain;
  }

  /// Registers `support` under its `typeName` (DDS 1.4 §2.2.2.3.6
  /// `register_type`): a topic `createTopic` creates later with that type
  /// name carries it. A second registration of the name with a support of
  /// another extensibility or representation throws; one of the same form is
  /// ignored. Throws a `RangeError` for a support whose extensibility or
  /// representation names no header (`encapsulationOf`).
  registerTypeSupport(support: TypeSupport<unknown>): void {
    this.ensureLive();
    encapsulationOf(support);
    const known = this.types.get(support.typeName);
    if (!known) {
      this.types.set(support.typeName, support);
      return;
    }
    if (
      known.extensibility !== support.extensibility ||
      known.representation !== support.representation
    ) {
      throw new Error(
        `${support.typeName} is registered with extensibility ${known.extensibility} and ` +
          `representation ${known.representation}; this TypeSupport has ` +
          `${support.extensibility} and ${support.representation}`,
      );
    }
  }

  /// Creates a bytes topic (raw XCDR2 octets, no codec). Its writers write
  /// under XCDR2 little endian, the header of a `@final` type.
  createBytesTopic(name: string): Topic<Uint8Array> {
    this.ensureLive();
    return new Topic<Uint8Array>(this.transport, name, "DDS::Bytes");
  }

  /// Creates a topic of the type `typeName`. It carries the TypeSupport
  /// registered under that name (`registerTypeSupport`), whose header its
  /// writers write under; without one they write under XCDR2 little endian.
  createTopic(name: string, typeName: string): Topic<unknown> {
    this.ensureLive();
    return new Topic(this.transport, name, typeName, this.types.get(typeName));
  }

  /// Creates a topic of the type `support` describes, named by its
  /// `typeName`. Its writers write under the header the support's
  /// extensibility and representation name; `createDataWriter` and
  /// `createDataReader` encode and decode its samples with it. Throws a
  /// `RangeError` for a support whose extensibility or representation names
  /// no header.
  createTypedTopic<T>(name: string, support: TypeSupport<T>): Topic<T> {
    this.ensureLive();
    return new Topic<T>(this.transport, name, support.typeName, support);
  }

  /// Creates a Publisher.
  createPublisher(): Publisher {
    this.ensureLive();
    return new Publisher(this.transport);
  }

  /// Creates a Subscriber.
  createSubscriber(): Subscriber {
    this.ensureLive();
    return new Subscriber(this.transport);
  }

  /// Closes the bridge connection and invalidates derived entities.
  destroy(): void {
    if (this.disposed) throw new RangeError("DomainParticipant already deleted");
    this.disposed = true;
    this.transport.close();
  }

  private ensureLive(): void {
    if (this.disposed) throw new RangeError("DomainParticipant deleted");
  }
}

/// A browser Topic: its name, its DDS type name and, when it has one, the
/// TypeSupport of the type.
export class Topic<T = unknown> {
  /// The encapsulation header its writers put before every body: the one
  /// `typeSupport` names (`encapsulationOf`), XCDR2 little endian without
  /// one.
  readonly encapsulation: Uint8Array;

  constructor(
    readonly transport: BridgeTransport,
    readonly name: string,
    readonly typeName: string,
    readonly typeSupport?: TypeSupport<T>,
  ) {
    this.encapsulation = typeSupport ? encapsulationOf(typeSupport) : XCDR2_LE;
  }
}

/// A browser Publisher.
export class Publisher {
  constructor(private readonly transport: BridgeTransport) {}

  /// Creates a bytes DataWriter on `topic`; it writes under the topic's
  /// header.
  createBytesWriter(topic: Topic<unknown>): DataWriter {
    return new DataWriter(this.transport, topic);
  }

  /// Creates a DataWriter of samples of `topic`'s type, which encodes them
  /// with the topic's TypeSupport. Throws for a topic without one.
  createDataWriter<T>(topic: Topic<T>): TypedDataWriter<T> {
    return new TypedDataWriter(this.transport, topic);
  }
}

/// A browser Subscriber.
export class Subscriber {
  constructor(private readonly transport: BridgeTransport) {}

  /// Creates a bytes DataReader on `topic`. The reader subscribes to the bridge
  /// immediately so samples published after this call are buffered.
  createBytesReader(topic: Topic<unknown>): DataReader {
    const reader = new DataReader(this.transport, topic);
    reader.subscribe();
    return reader;
  }

  /// Creates a DataReader of samples of `topic`'s type, which decodes them
  /// with the topic's TypeSupport. It subscribes immediately, as
  /// `createBytesReader`. Throws for a topic without TypeSupport.
  createDataReader<T>(topic: Topic<T>): TypedDataReader<T> {
    const reader = new TypedDataReader(this.transport, topic);
    reader.subscribe();
    return reader;
  }
}

/// The TypeSupport of `topic`, or an `Error` naming how a topic gets one.
function supportOf<T>(topic: Topic<T>): TypeSupport<T> {
  if (!topic.typeSupport) {
    throw new Error(
      `topic ${topic.name} has no TypeSupport: create it with createTypedTopic, or register ` +
        `the TypeSupport of ${topic.typeName} before createTopic`,
    );
  }
  return topic.typeSupport;
}

const POLL_MS = 10;
const sleep = (ms: number): Promise<void> => new Promise((r) => setTimeout(r, ms));

/// A browser DataWriter publishing raw bytes over the bridge.
export class DataWriter {
  constructor(
    private readonly transport: BridgeTransport,
    private readonly topic: Topic<unknown>,
  ) {}

  /// Publishes `bytes`, the body of one sample, to the topic under the
  /// topic's header: the one its TypeSupport's extensibility and
  /// representation name, XCDR2 little endian for a topic without one.
  /// Synchronous (Annex C.2.3 `writeSample`): listener delivery never occurs
  /// inside this call.
  write(bytes: Uint8Array): void {
    this.transport.publish(this.topic.name, bytes, this.topic.encapsulation);
  }

  /// Promise-returning publish (mirrors the Node binding's writeAsync).
  async writeAsync(bytes: Uint8Array): Promise<void> {
    await Promise.resolve();
    this.write(bytes);
  }

  /// Resolves once the topic's connection to the bridge is open: the bridge
  /// writes the samples of this writer into DDS through its own DataWriter of
  /// the topic. The bridge reports no discovery count (zerodds-ws-bridge-1.0
  /// §4.4), so `min` is not checked against DDS readers. Rejects after
  /// `timeoutMs`.
  async waitForMatchedSubscription(_min: number, timeoutMs: number): Promise<void> {
    await this.transport.whenOpen(this.topic.name, timeoutMs);
  }
}

/// A browser DataWriter of the samples of a topic with TypeSupport: the
/// support encodes each sample, little endian and in its own
/// representation, and names the header the body goes under.
export class TypedDataWriter<T> {
  private readonly support: TypeSupport<T>;
  private readonly bytes: DataWriter;

  constructor(transport: BridgeTransport, topic: Topic<T>) {
    this.support = supportOf(topic);
    this.bytes = new DataWriter(transport, topic);
  }

  /// Encodes `sample` and publishes it. Synchronous, as `DataWriter.write`;
  /// throws what the support's `encode` throws.
  write(sample: T): void {
    this.bytes.write(this.support.encode(sample, "le", this.support.representation));
  }

  /// Promise-returning `write`.
  async writeAsync(sample: T): Promise<void> {
    await Promise.resolve();
    this.write(sample);
  }

  /// As `DataWriter.waitForMatchedSubscription`.
  async waitForMatchedSubscription(min: number, timeoutMs: number): Promise<void> {
    await this.bytes.waitForMatchedSubscription(min, timeoutMs);
  }
}

/// A browser DataReader pulling raw bytes from the bridge.
export class DataReader {
  private subscribed = false;
  private subId = `sub-${Math.random().toString(36).slice(2)}`;
  private listenerUnsub: (() => void) | null = null;

  constructor(
    private readonly transport: BridgeTransport,
    private readonly topic: Topic<unknown>,
  ) {}

  /// Subscribes this reader's topic on the bridge (idempotent).
  subscribe(): void {
    if (this.subscribed) return;
    this.subscribed = true;
    this.transport.subscribe(this.topic.name, this.subId);
  }

  /// Takes all currently-buffered samples and returns the payloads of those
  /// with data; a dispose or an unregister carries none (its info is in
  /// `takeSamples`).
  take(): Uint8Array[] {
    return this.transport
      .drain(this.topic.name, 0)
      .filter((s) => s.kind === "alive")
      .map((s) => s.bytes);
  }

  /// Annex C.2.3 `takeSamples`: returns up to `max` full Samples (bytes+info).
  takeSamples(max: number): ReadonlyArray<Sample> {
    return this.transport.drain(this.topic.name, max).map(sampleFromBytes);
  }

  /// Resolves once the topic's connection to the bridge is open: from then on
  /// the bridge forwards the samples its DataReader of the topic takes (see
  /// the writer's note on `min`). Rejects after `timeoutMs`.
  async waitForMatchedPublication(_min: number, timeoutMs: number): Promise<void> {
    await this.transport.whenOpen(this.topic.name, timeoutMs);
  }

  /// Resolves once at least one sample is buffered, or after `timeoutMs`.
  async waitForData(timeoutMs: number): Promise<boolean> {
    const deadline = Date.now() + timeoutMs;
    for (;;) {
      if (this.transport.pending(this.topic.name) > 0) return true;
      if (Date.now() >= deadline) return false;
      await sleep(POLL_MS);
    }
  }

  /// Async iterator over byte payloads as they arrive.
  async *streamSamples(): AsyncIterableIterator<Uint8Array> {
    for (;;) {
      const batch = this.take();
      if (batch.length > 0) {
        yield* batch;
        continue;
      }
      await sleep(POLL_MS);
    }
  }

  /// Annex C.2.4 — registers a data-available listener; `null` unregisters.
  /// Delivery is on the host event loop (the transport's message callback).
  setDataAvailableListener(cb: DataAvailableCallback | null): void {
    if (this.listenerUnsub) {
      this.listenerUnsub();
      this.listenerUnsub = null;
    }
    if (!cb) return;
    this.listenerUnsub = this.transport.onNotify((n) => {
      if (n.topic === this.topic.name) cb(0 as never);
    });
  }
}

/// A browser DataReader of the samples of a topic with TypeSupport: each
/// sample is decoded with the support, in the byte order its header names.
export class TypedDataReader<T> {
  private readonly support: TypeSupport<T>;
  private readonly bytes: DataReader;

  constructor(
    private readonly transport: BridgeTransport,
    private readonly topic: Topic<T>,
  ) {
    this.support = supportOf(topic);
    this.bytes = new DataReader(transport, topic);
  }

  /// Subscribes this reader's topic on the bridge (idempotent).
  subscribe(): void {
    this.bytes.subscribe();
  }

  /// Takes all currently buffered samples and returns those with data,
  /// decoded. A sample whose header names another format than the
  /// support's (a body framed for another extensibility or representation)
  /// or that does not decode throws (`decodeWithSupport`); the samples taken
  /// with it are not returned.
  take(): T[] {
    return this.transport
      .drain(this.topic.name, 0)
      .filter((s) => s.kind === "alive")
      .map((s) => decodeWithSupport(this.support, s.bytes, s.identifier));
  }

  /// As `DataReader.waitForMatchedPublication`.
  async waitForMatchedPublication(min: number, timeoutMs: number): Promise<void> {
    await this.bytes.waitForMatchedPublication(min, timeoutMs);
  }

  /// As `DataReader.waitForData`.
  waitForData(timeoutMs: number): Promise<boolean> {
    return this.bytes.waitForData(timeoutMs);
  }

  /// As `DataReader.setDataAvailableListener`.
  setDataAvailableListener(cb: DataAvailableCallback | null): void {
    this.bytes.setDataAvailableListener(cb);
  }
}
