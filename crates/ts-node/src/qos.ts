// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//
// qos.ts — public DDS QoS policy surface (OMG DDS-DCPS 1.4 §2.2.3) over the
// zerodds-c-api QoS structs. Each `*Qos` object is a plain, mutable
// JS record with spec-default policy values; `build*QosBuffer` marshals it into
// a koffi-encoded buffer whose layout is byte-identical to the corresponding
// `zerodds_ZeroDds*Qos` C struct (see native.ts). Pointer-bearing fields
// (PARTITION `const char *const *`, *_data `const uint8_t*`) are pinned in a
// {@link QosScope} that MUST stay alive across the native create call.

import koffi from "koffi";
import * as N from "./native.js";

/// Duration (Spec §2.2.3.5). The INFINITE sentinel is `{sec: 0x7fffffff,
/// nanosec: 0xffffffff}`; the zero duration (default for deadline/lifespan/...)
/// is treated as "infinite/disabled" by the core, matching the spec defaults.
export interface Duration {
  sec: number;
  nanosec: number;
}
export const DURATION_ZERO: Duration = { sec: 0, nanosec: 0 };
export const DURATION_INFINITE: Duration = { sec: 0x7fffffff, nanosec: 0xffffffff };

/// ReliabilityQosPolicy.Kind (Spec §2.2.3.14). 1 = BEST_EFFORT, 2 = RELIABLE.
export enum ReliabilityKind {
  BestEffort = 1,
  Reliable = 2,
}
/// DurabilityQosPolicy.Kind (Spec §2.2.3.4).
export enum DurabilityKind {
  Volatile = 0,
  TransientLocal = 1,
  Transient = 2,
  Persistent = 3,
}
/// HistoryQosPolicy.Kind (Spec §2.2.3.18).
export enum HistoryKind {
  KeepLast = 0,
  KeepAll = 1,
}
/// OwnershipQosPolicy.Kind (Spec §2.2.3.23).
export enum OwnershipKind {
  Shared = 0,
  Exclusive = 1,
}
/// LivelinessQosPolicy.Kind (Spec §2.2.3.11).
export enum LivelinessKind {
  Automatic = 0,
  ManualByParticipant = 1,
  ManualByTopic = 2,
}
/// DestinationOrderQosPolicy.Kind (Spec §2.2.3.17).
export enum DestinationOrderKind {
  ByReception = 0,
  BySource = 1,
}

// ---- Policy records (with spec defaults) ----

export interface ReliabilityPolicy {
  kind: ReliabilityKind;
  maxBlockingTime: Duration;
}
export interface DurabilityPolicy {
  kind: DurabilityKind;
}
export interface HistoryPolicy {
  kind: HistoryKind;
  depth: number;
}
export interface DeadlinePolicy {
  period: Duration;
}
export interface LivelinessPolicy {
  kind: LivelinessKind;
  leaseDuration: Duration;
}
export interface OwnershipPolicy {
  kind: OwnershipKind;
}
export interface OwnershipStrengthPolicy {
  value: number;
}
export interface PartitionPolicy {
  names: string[];
}

/// DataWriterQos (Spec §2.2.3.x, RxO offered side). Only the policies the
/// binding can act on are surfaced as named fields; the rest are filled with
/// spec defaults by the marshaller.
export interface DataWriterQos {
  reliability: ReliabilityPolicy;
  durability: DurabilityPolicy;
  history: HistoryPolicy;
  deadline: DeadlinePolicy;
  liveliness: LivelinessPolicy;
  ownership: OwnershipPolicy;
  ownershipStrength: OwnershipStrengthPolicy;
}
/// DataReaderQos (Spec §2.2.3.x, RxO requested side).
export interface DataReaderQos {
  reliability: ReliabilityPolicy;
  durability: DurabilityPolicy;
  history: HistoryPolicy;
  deadline: DeadlinePolicy;
  liveliness: LivelinessPolicy;
  ownership: OwnershipPolicy;
}
/// Publisher/Subscriber QoS carry the PARTITION policy (Spec §2.2.3.13).
export interface PublisherQos {
  partition: PartitionPolicy;
}
export type SubscriberQos = PublisherQos;
/// TopicQos carries the topic-level policies (RELIABILITY/DURABILITY/HISTORY/...).
export interface TopicQos {
  reliability: ReliabilityPolicy;
  durability: DurabilityPolicy;
  history: HistoryPolicy;
  deadline: DeadlinePolicy;
  liveliness: LivelinessPolicy;
  ownership: OwnershipPolicy;
}

// ---- The special values of an endpoint's `qos` argument (DDS 1.4 §2.3.3) ----

/// DATAWRITER_QOS_DEFAULT (DDS 1.4 §2.3.3, §2.2.2.4.1.5). As the `qos` of a
/// DataWriter's creation (`Publisher.createTypedWriter`,
/// `createBytesWriter`, `DataWriter.create`) the writer gets the default
/// DataWriter QoS its Publisher holds at the call, as with no `qos`; with the
/// runtime setting `dcps.endpoint_qos_from_topic` (environment
/// `ZERODDS_ENDPOINT_QOS_FROM_TOPIC`) that default with the Topic QoS copied
/// over it. `Publisher.setDefaultDataWriterQos` takes it for the initial
/// default, `DataWriter.setQos` for the Publisher's default.
export const DATAWRITER_QOS_DEFAULT: unique symbol = Symbol("DATAWRITER_QOS_DEFAULT");
/// DATAWRITER_QOS_USE_TOPIC_QOS (DDS 1.4 §2.3.3, §2.2.2.4.1.5): the default
/// DataWriter QoS the Publisher holds at the call with the Topic QoS copied
/// over it, whatever `dcps.endpoint_qos_from_topic` says. `setQos` and
/// `setDefaultDataWriterQos` refuse it (BAD_PARAMETER).
export const DATAWRITER_QOS_USE_TOPIC_QOS: unique symbol = Symbol("DATAWRITER_QOS_USE_TOPIC_QOS");
/// DATAREADER_QOS_DEFAULT (DDS 1.4 §2.3.3, §2.2.2.5.2.5): the reader
/// counterpart of {@link DATAWRITER_QOS_DEFAULT}; the Subscriber's default
/// DataReader QoS, with `dcps.endpoint_qos_from_topic` that default with the
/// Topic QoS (of a ContentFilteredTopic: its related Topic's) copied over it.
export const DATAREADER_QOS_DEFAULT: unique symbol = Symbol("DATAREADER_QOS_DEFAULT");
/// DATAREADER_QOS_USE_TOPIC_QOS (DDS 1.4 §2.3.3, §2.2.2.5.2.5): the
/// Subscriber's default DataReader QoS with the Topic QoS (of a
/// ContentFilteredTopic: its related Topic's) copied over it, always.
export const DATAREADER_QOS_USE_TOPIC_QOS: unique symbol = Symbol("DATAREADER_QOS_USE_TOPIC_QOS");

/// The `qos` of a DataWriter's creation that names no QoS.
export type DataWriterQosPlaceholder =
  typeof DATAWRITER_QOS_DEFAULT | typeof DATAWRITER_QOS_USE_TOPIC_QOS;
/// The `qos` of a DataReader's creation that names no QoS.
export type DataReaderQosPlaceholder =
  typeof DATAREADER_QOS_DEFAULT | typeof DATAREADER_QOS_USE_TOPIC_QOS;

/// The C API's address for a writer placeholder
/// (`zerodds_datawriter_qos_default()` / `_use_topic_qos()`), passed through
/// a `const void* qos` parameter; compared there, never read.
export function writerQosPlaceholderAddress(qos: DataWriterQosPlaceholder): unknown {
  if (qos === DATAWRITER_QOS_DEFAULT) return N.zerodds_datawriter_qos_default();
  if (qos === DATAWRITER_QOS_USE_TOPIC_QOS) return N.zerodds_datawriter_qos_use_topic_qos();
  throw new TypeError(`not a DataWriter QoS placeholder: ${String(qos)}`);
}
/// The reader counterpart of {@link writerQosPlaceholderAddress}.
export function readerQosPlaceholderAddress(qos: DataReaderQosPlaceholder): unknown {
  if (qos === DATAREADER_QOS_DEFAULT) return N.zerodds_datareader_qos_default();
  if (qos === DATAREADER_QOS_USE_TOPIC_QOS) return N.zerodds_datareader_qos_use_topic_qos();
  throw new TypeError(`not a DataReader QoS placeholder: ${String(qos)}`);
}

// ---- Spec-default factories ----

/// RELIABLE is the writer/reader default in this binding (matches the implicit
/// reliable-loopback the C-FFI gives for a NULL qos, and the rust/c# bindings).
function defaultReliability(): ReliabilityPolicy {
  return { kind: ReliabilityKind.Reliable, maxBlockingTime: { sec: 0, nanosec: 100_000_000 } };
}
function defaultHistory(): HistoryPolicy {
  return { kind: HistoryKind.KeepLast, depth: 1 };
}

/// Returns a fresh {@link DataWriterQos} with all-default policies.
export function defaultDataWriterQos(): DataWriterQos {
  return {
    reliability: defaultReliability(),
    durability: { kind: DurabilityKind.Volatile },
    history: defaultHistory(),
    deadline: { period: { ...DURATION_INFINITE } },
    liveliness: { kind: LivelinessKind.Automatic, leaseDuration: { ...DURATION_INFINITE } },
    ownership: { kind: OwnershipKind.Shared },
    ownershipStrength: { value: 0 },
  };
}
/// Returns a fresh {@link DataReaderQos} with all-default policies.
export function defaultDataReaderQos(): DataReaderQos {
  return {
    reliability: defaultReliability(),
    durability: { kind: DurabilityKind.Volatile },
    history: defaultHistory(),
    deadline: { period: { ...DURATION_INFINITE } },
    liveliness: { kind: LivelinessKind.Automatic, leaseDuration: { ...DURATION_INFINITE } },
    ownership: { kind: OwnershipKind.Shared },
  };
}
/// Returns a fresh {@link PublisherQos} (empty partition = the default
/// partition, Spec §2.2.3.13).
export function defaultPublisherQos(): PublisherQos {
  return { partition: { names: [] } };
}
/// Returns a fresh {@link SubscriberQos}.
export function defaultSubscriberQos(): SubscriberQos {
  return { partition: { names: [] } };
}
/// Returns a fresh {@link TopicQos}.
export function defaultTopicQos(): TopicQos {
  return {
    reliability: defaultReliability(),
    durability: { kind: DurabilityKind.Volatile },
    history: defaultHistory(),
    deadline: { period: { ...DURATION_INFINITE } },
    liveliness: { kind: LivelinessKind.Automatic, leaseDuration: { ...DURATION_INFINITE } },
    ownership: { kind: OwnershipKind.Shared },
  };
}

// ---- koffi marshalling ----

/// Owns the off-heap allocations a QoS buffer points into (the PARTITION
/// `char**` array + its strings). koffi `alloc`/Buffer values are GC-rooted by
/// keeping them referenced here; the buffer + scope MUST outlive the native
/// create call.
export class QosScope {
  /** Kept alive so koffi-allocated externals are not collected mid-call. */
  readonly roots: unknown[] = [];
  /** Builds a `const char *const *` array; empty list -> NULL ptr. */
  partition(names: string[]): { names: unknown; names_len: number } {
    if (!names || names.length === 0) return { names: null, names_len: 0 };
    const bufs = names.map((s) => {
      const b = Buffer.from(s + "\0", "utf8");
      this.roots.push(b);
      return b;
    });
    const arr = koffi.alloc("char *", names.length);
    koffi.encode(arr, koffi.array("char *", names.length), bufs);
    this.roots.push(arr);
    return { names: arr, names_len: names.length };
  }
}

const EMPTY_BYTES = { value: null, value_len: 0 };
// DDS-XTypes 1.3 Annex D: the policies are left at their defaults.
const DEFAULT_DATA_REPRESENTATION = { is_set: 0, count: 0, ids: new Array<number>(8).fill(0) };
const DEFAULT_TYPE_CONSISTENCY = {
  is_set: 0,
  kind: 0,
  ignore_sequence_bounds: 0,
  ignore_string_bounds: 0,
  ignore_member_names: 0,
  prevent_type_widening: 0,
  force_type_validation: 0,
};
// DDS-Security 1.2 §7.3.21: no property entries and no tags.
const EMPTY_PROPERTY = {
  entries: null,
  entries_len: 0,
  binary_entries: null,
  binary_entries_len: 0,
};
const EMPTY_DATA_TAGS = { tags: null, tags_len: 0 };
const DEFAULT_LATENCY = { duration: DURATION_ZERO };
const DEFAULT_PRESENTATION = { access_scope: 0, coherent_access: false, ordered_access: false };
const DEFAULT_RESOURCE_LIMITS = {
  max_samples: -1,
  max_instances: -1,
  max_samples_per_instance: -1,
};
const DEFAULT_DURABILITY_SERVICE = {
  service_cleanup_delay: DURATION_ZERO,
  history_kind: HistoryKind.KeepLast,
  history_depth: 1,
  max_samples: -1,
  max_instances: -1,
  max_samples_per_instance: -1,
};

function rel(p: ReliabilityPolicy) {
  return { kind: p.kind >>> 0, max_blocking_time: p.maxBlockingTime };
}
function live(p: LivelinessPolicy) {
  return { kind: p.kind >>> 0, lease_duration: p.leaseDuration };
}

/// Encodes a {@link DataWriterQos} into a `ZeroDdsDataWriterQos` buffer.
/// `partition` fills the writer QoS's own PARTITION slot; left empty, as the
/// binding leaves it, the C API announces the writer in its Publisher's
/// partitions (DDS 1.4 §2.2.3.13).
export function buildDataWriterQosBuffer(
  q: DataWriterQos,
  scope: QosScope,
  partition: string[] = [],
): Buffer {
  const buf = Buffer.alloc(koffi.sizeof(N.DataWriterQosStruct));
  koffi.encode(buf, N.DataWriterQosStruct, {
    reliability: rel(q.reliability),
    durability: { kind: q.durability.kind >>> 0 },
    durability_service: DEFAULT_DURABILITY_SERVICE,
    deadline: { period: q.deadline.period },
    latency_budget: DEFAULT_LATENCY,
    liveliness: live(q.liveliness),
    destination_order: { kind: DestinationOrderKind.ByReception },
    lifespan: { duration: DURATION_INFINITE },
    ownership: { kind: q.ownership.kind >>> 0 },
    ownership_strength: { value: q.ownershipStrength.value | 0 },
    partition: scope.partition(partition),
    presentation: DEFAULT_PRESENTATION,
    history: { kind: q.history.kind >>> 0, depth: q.history.depth | 0 },
    resource_limits: DEFAULT_RESOURCE_LIMITS,
    transport_priority: { value: 0 },
    writer_data_lifecycle: { autodispose_unregistered_instances: true },
    user_data: EMPTY_BYTES,
    topic_data: EMPTY_BYTES,
    group_data: EMPTY_BYTES,
    data_representation: DEFAULT_DATA_REPRESENTATION,
    property: EMPTY_PROPERTY,
    data_tags: EMPTY_DATA_TAGS,
  });
  return buf;
}

/// Encodes a {@link DataReaderQos} into a `ZeroDdsDataReaderQos` buffer.
/// `partition` fills the reader QoS's own PARTITION slot; left empty, as the
/// binding leaves it, the C API announces the reader in its Subscriber's
/// partitions (DDS 1.4 §2.2.3.13).
export function buildDataReaderQosBuffer(
  q: DataReaderQos,
  scope: QosScope,
  partition: string[] = [],
): Buffer {
  const buf = Buffer.alloc(koffi.sizeof(N.DataReaderQosStruct));
  koffi.encode(buf, N.DataReaderQosStruct, {
    reliability: rel(q.reliability),
    durability: { kind: q.durability.kind >>> 0 },
    deadline: { period: q.deadline.period },
    latency_budget: DEFAULT_LATENCY,
    liveliness: live(q.liveliness),
    destination_order: { kind: DestinationOrderKind.ByReception },
    ownership: { kind: q.ownership.kind >>> 0 },
    partition: scope.partition(partition),
    presentation: DEFAULT_PRESENTATION,
    history: { kind: q.history.kind >>> 0, depth: q.history.depth | 0 },
    resource_limits: DEFAULT_RESOURCE_LIMITS,
    time_based_filter: { minimum_separation: DURATION_ZERO },
    reader_data_lifecycle: {
      autopurge_nowriter_samples_delay: DURATION_INFINITE,
      autopurge_disposed_samples_delay: DURATION_INFINITE,
    },
    user_data: EMPTY_BYTES,
    topic_data: EMPTY_BYTES,
    group_data: EMPTY_BYTES,
    data_representation: DEFAULT_DATA_REPRESENTATION,
    type_consistency: DEFAULT_TYPE_CONSISTENCY,
    property: EMPTY_PROPERTY,
    data_tags: EMPTY_DATA_TAGS,
  });
  return buf;
}

/// Encodes a {@link PublisherQos} (carries PARTITION) into a buffer.
export function buildPublisherQosBuffer(q: PublisherQos, scope: QosScope): Buffer {
  const buf = Buffer.alloc(koffi.sizeof(N.PublisherQosStruct));
  koffi.encode(buf, N.PublisherQosStruct, {
    presentation: DEFAULT_PRESENTATION,
    partition: scope.partition(q.partition.names),
    group_data: EMPTY_BYTES,
    entity_factory: { autoenable_created_entities: true },
  });
  return buf;
}
/// Encodes a {@link SubscriberQos} (identical layout to PublisherQos).
export const buildSubscriberQosBuffer = buildPublisherQosBuffer;

/// Encodes a {@link TopicQos} into a `ZeroDdsTopicQos` buffer.
export function buildTopicQosBuffer(q: TopicQos, scope: QosScope): Buffer {
  const buf = Buffer.alloc(koffi.sizeof(N.TopicQosStruct));
  koffi.encode(buf, N.TopicQosStruct, {
    durability: { kind: q.durability.kind >>> 0 },
    durability_service: DEFAULT_DURABILITY_SERVICE,
    deadline: { period: q.deadline.period },
    latency_budget: DEFAULT_LATENCY,
    liveliness: live(q.liveliness),
    reliability: rel(q.reliability),
    destination_order: { kind: DestinationOrderKind.ByReception },
    history: { kind: q.history.kind >>> 0, depth: q.history.depth | 0 },
    resource_limits: DEFAULT_RESOURCE_LIMITS,
    transport_priority: { value: 0 },
    lifespan: { duration: DURATION_INFINITE },
    ownership: { kind: q.ownership.kind >>> 0 },
    topic_data: EMPTY_BYTES,
    data_representation: DEFAULT_DATA_REPRESENTATION,
  });
  return buf;
}

// ---- C API -> QoS records: what get_qos and get_default_*_qos return ----

/// A QoS struct as `koffi.decode` gives it.
type DecodedQos = Record<string, any>;

function durationFromC(d: { sec: number; nanosec: number }): Duration {
  return { sec: Number(d.sec), nanosec: Number(d.nanosec) };
}
function reliabilityFromC(p: DecodedQos): ReliabilityPolicy {
  return { kind: Number(p.kind) as ReliabilityKind, maxBlockingTime: durationFromC(p.max_blocking_time) };
}
function livelinessFromC(p: DecodedQos): LivelinessPolicy {
  return { kind: Number(p.kind) as LivelinessKind, leaseDuration: durationFromC(p.lease_duration) };
}

/// The policies of a decoded `ZeroDdsDataWriterQos` that {@link DataWriterQos}
/// carries (DDS 1.4 §2.2.2.1.1.2 get_qos, §2.2.2.4.1.16).
export function dataWriterQosFromC(c: DecodedQos): DataWriterQos {
  return {
    reliability: reliabilityFromC(c.reliability),
    durability: { kind: Number(c.durability.kind) as DurabilityKind },
    history: { kind: Number(c.history.kind) as HistoryKind, depth: Number(c.history.depth) },
    deadline: { period: durationFromC(c.deadline.period) },
    liveliness: livelinessFromC(c.liveliness),
    ownership: { kind: Number(c.ownership.kind) as OwnershipKind },
    ownershipStrength: { value: Number(c.ownership_strength.value) },
  };
}

/// The policies of a decoded `ZeroDdsDataReaderQos` that {@link DataReaderQos}
/// carries (DDS 1.4 §2.2.2.1.1.2 get_qos, §2.2.2.5.2.16).
export function dataReaderQosFromC(c: DecodedQos): DataReaderQos {
  return {
    reliability: reliabilityFromC(c.reliability),
    durability: { kind: Number(c.durability.kind) as DurabilityKind },
    history: { kind: Number(c.history.kind) as HistoryKind, depth: Number(c.history.depth) },
    deadline: { period: durationFromC(c.deadline.period) },
    liveliness: livelinessFromC(c.liveliness),
    ownership: { kind: Number(c.ownership.kind) as OwnershipKind },
  };
}

/// Runs a C API QoS getter on a zeroed buffer of `struct` and decodes what
/// it wrote. The getter copies USER_DATA, TOPIC_DATA and GROUP_DATA into
/// buffers the struct names and answers OUT_OF_RESOURCES with the length it
/// needs for the first one that does not fit; each such one gets a buffer of
/// that length and the getter runs again. Returns the status of the last call
/// and, on success, the decoded struct.
export function readQos(
  struct: typeof N.DataWriterQosStruct,
  get: (out: Buffer) => number,
): { status: number; qos: DecodedQos | null } {
  const buf = Buffer.alloc(koffi.sizeof(struct));
  const held: unknown[] = [];
  try {
    for (let attempt = 0; ; attempt++) {
      const status = get(buf);
      if (status === N.ZeroDdsStatus.Ok) {
        return { status, qos: koffi.decode(buf, struct) as DecodedQos };
      }
      if (status !== N.ZeroDdsStatus.OutOfResources || attempt >= 3) return { status, qos: null };
      const c = koffi.decode(buf, struct) as DecodedQos;
      let grown = false;
      for (const field of ["user_data", "topic_data", "group_data"]) {
        const len = Number(c[field].value_len);
        if (c[field].value === null && len > 0) {
          const p = koffi.alloc("uint8_t", len);
          held.push(p);
          c[field] = { value: p, value_len: len };
          grown = true;
        }
      }
      if (!grown) return { status, qos: null };
      koffi.encode(buf, struct, c);
    }
  } finally {
    for (const p of held) koffi.free(p);
  }
}
