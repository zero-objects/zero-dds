// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//
// endpoint-qos.ts — the fixture of `endpoint-qos.test.ts` and of the child
// runs it starts (`endpoint-qos-child.ts`): a Topic QoS, a Publisher and a
// Subscriber whose defaults differ from the Topic QoS and from the initial
// defaults, and the policies the checks compare.

import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import {
  DomainParticipantFactory,
  DATAWRITER_QOS_DEFAULT, DATAREADER_QOS_DEFAULT,
  DurabilityKind, HistoryKind, defaultTopicQos,
  type DomainParticipant, type Publisher, type Subscriber,
  type DataWriterQos, type DataReaderQos, type TopicQos, type PublisherQos,
  type SubscriberQos, type Duration,
} from "../../src/index.js";
import { probe } from "../gen/typed_probe.js";

/// The setting's environment variable (`dcps.endpoint_qos_from_topic`).
export const SETTING = "ZERODDS_ENDPOINT_QOS_FROM_TOPIC";
/// Set in a child run: `1` when the child expects the setting on, `0` off.
export const CHILD = "ZERODDS_TS_ENDPOINT_QOS_CHILD";
/// The domain the parent leased, for the child run.
export const CHILD_DOMAIN = "ZERODDS_TS_ENDPOINT_QOS_DOMAIN";
/// What the child prints when its checks passed.
export const CHILD_PASSED = "endpoint-qos child: checks passed";

const THREE_SECONDS: Duration = { sec: 3, nanosec: 0 };

/// The Topic QoS of the tests: DEADLINE 3 s, DURABILITY TRANSIENT_LOCAL and
/// HISTORY KEEP_LAST 4, each away from the default of a writer and a reader.
export function topicQos(): TopicQos {
  const q = defaultTopicQos();
  q.deadline.period = { ...THREE_SECONDS };
  q.durability.kind = DurabilityKind.TransientLocal;
  q.history = { kind: HistoryKind.KeepLast, depth: 4 };
  return q;
}

/// A Publisher whose default DataWriter QoS has OWNERSHIP_STRENGTH 7, a
/// policy a Topic does not carry.
export function publisherWithStrength7(dp: DomainParticipant, qos?: PublisherQos): Publisher {
  const pub = dp.createPublisher(qos);
  const d = pub.getDefaultDataWriterQos();
  d.ownershipStrength.value = 7;
  pub.setDefaultDataWriterQos(d);
  assert.equal(pub.getDefaultDataWriterQos().ownershipStrength.value, 7, "the publisher's default");
  return pub;
}

/// A Subscriber whose default DataReader QoS has HISTORY KEEP_LAST 2.
export function subscriberWithDepth2(dp: DomainParticipant, qos?: SubscriberQos): Subscriber {
  const sub = dp.createSubscriber(qos);
  const d = sub.getDefaultDataReaderQos();
  d.history = { kind: HistoryKind.KeepLast, depth: 2 };
  sub.setDefaultDataReaderQos(d);
  assert.equal(sub.getDefaultDataReaderQos().history.depth, 2, "the subscriber's default");
  return sub;
}

/// The policies of a writer's QoS the checks compare.
export interface WriterPolicies {
  deadline: Duration;
  durability: DurabilityKind;
  depth: number;
  strength: number;
}
export function writerPolicies(q: DataWriterQos): WriterPolicies {
  return {
    deadline: q.deadline.period,
    durability: q.durability.kind,
    depth: q.history.depth,
    strength: q.ownershipStrength.value,
  };
}

/// The policies of a reader's QoS the checks compare.
export interface ReaderPolicies {
  deadline: Duration;
  durability: DurabilityKind;
  depth: number;
}
export function readerPolicies(q: DataReaderQos): ReaderPolicies {
  return { deadline: q.deadline.period, durability: q.durability.kind, depth: q.history.depth };
}

/// A writer of the fixture with the Topic QoS copied over the Publisher's default.
export const WRITER_COMBINED: WriterPolicies = {
  deadline: THREE_SECONDS, durability: DurabilityKind.TransientLocal, depth: 4, strength: 7,
};
/// A reader of the fixture with the Topic QoS copied over the Subscriber's default.
export const READER_COMBINED: ReaderPolicies = {
  deadline: THREE_SECONDS, durability: DurabilityKind.TransientLocal, depth: 4,
};

/// The default alone differs from the Topic QoS in every policy compared but
/// OWNERSHIP_STRENGTH, which a Topic does not carry.
export function assertDefaultsDiffer(writer: WriterPolicies, reader: ReaderPolicies): void {
  assert.equal(writer.strength, 7);
  assert.notDeepEqual(writer.deadline, THREE_SECONDS);
  assert.notEqual(writer.durability, DurabilityKind.TransientLocal);
  assert.notEqual(writer.depth, 4);
  assert.notDeepEqual(reader.deadline, THREE_SECONDS);
  assert.notEqual(reader.durability, DurabilityKind.TransientLocal);
  assert.equal(reader.depth, 2);
}

/// The checks of one child run: the endpoints created with no QoS and with
/// `*_QOS_DEFAULT` get the default alone without the setting and the
/// default with the Topic QoS over it with it, under a Publisher and a
/// Subscriber with a PARTITION too, on a ContentFilteredTopic and through
/// the typed creates; a QoS value is taken as it is under both.
export function settingChecks(domain: number, fromTopic: boolean): void {
  const dp = DomainParticipantFactory.instance().createParticipant(domain);
  try {
    const on = `dcps.endpoint_qos_from_topic ${fromTopic ? "on" : "off"}`;
    const topic = dp.createBytesTopic("TsEndpointQosFromTopic", topicQos());
    const pub = publisherWithStrength7(dp);
    const sub = subscriberWithDepth2(dp);
    const pubP = publisherWithStrength7(dp, { partition: { names: ["P"] } });
    const subP = subscriberWithDepth2(dp, { partition: { names: ["P"] } });
    const wAlone = writerPolicies(pub.getDefaultDataWriterQos());
    const rAlone = readerPolicies(sub.getDefaultDataReaderQos());
    assertDefaultsDiffer(wAlone, rAlone);
    const w = fromTopic ? WRITER_COMBINED : wAlone;
    const r = fromTopic ? READER_COMBINED : rAlone;

    assert.deepEqual(writerPolicies(pub.createBytesWriter(topic).getQos()), w, `no QoS, ${on}`);
    assert.deepEqual(writerPolicies(pub.createBytesWriter(topic, DATAWRITER_QOS_DEFAULT).getQos()), w,
      `DATAWRITER_QOS_DEFAULT, ${on}`);
    assert.deepEqual(writerPolicies(pubP.createBytesWriter(topic).getQos()), w,
      `no QoS under a Publisher with a PARTITION, ${on}`);
    assert.deepEqual(writerPolicies(pub.createBytesWriter(topic, pub.getDefaultDataWriterQos()).getQos()),
      wAlone, `a QoS value, ${on}`);

    assert.deepEqual(readerPolicies(sub.createBytesReader(topic).getQos()), r, `no QoS, ${on}`);
    assert.deepEqual(readerPolicies(sub.createBytesReader(topic, DATAREADER_QOS_DEFAULT).getQos()), r,
      `DATAREADER_QOS_DEFAULT, ${on}`);
    assert.deepEqual(readerPolicies(subP.createBytesReader(topic).getQos()), r,
      `no QoS under a Subscriber with a PARTITION, ${on}`);
    assert.deepEqual(readerPolicies(sub.createBytesReader(topic, sub.getDefaultDataReaderQos()).getQos()),
      rAlone, `a QoS value, ${on}`);

    // A filter that reads no field needs no schema; the Topic QoS of a
    // ContentFilteredTopic is its related Topic's.
    const cft = dp.createContentFilteredTopic("TsEndpointQosFromTopicCft", topic, "%0 = 'on'", ["'on'"]);
    assert.deepEqual(readerPolicies(sub.createFilteredReader(cft).getQos()), r,
      `no QoS on a ContentFilteredTopic, ${on}`);

    // The `_typed_wire` creates of a generated TypeSupport.
    const typed = dp.createTypedTopic("TsEndpointQosFromTopicTyped", probe.ReadingTypeSupport, topicQos());
    assert.deepEqual(writerPolicies(pub.createTypedWriter(typed).getQos()), w, `typed, no QoS, ${on}`);
    assert.deepEqual(readerPolicies(sub.createTypedReader(typed).getQos()), r, `typed, no QoS, ${on}`);
  } finally {
    dp.destroy();
  }
}

/// The file of the standard paths that names `endpoint_qos_from_topic`, or
/// undefined. A file there overrides the environment, so the variable decides
/// nothing. The paths are those of `zerodds_config::SystemLayout` for the stem
/// `zerodds`, which `zerodds_dpf_create_participant` reads: `/etc/zerodds` and
/// `/run/zerodds/zerodds.d` on Linux, `/usr/local/etc/zerodds` on macOS,
/// `%PROGRAMDATA%\ZeroDDS` on Windows. The check is textual and does not
/// follow includes.
export function standardPathsSetting(): string | undefined {
  let dir: string;
  if (process.platform === "win32") {
    dir = join(process.env.PROGRAMDATA ?? "C:\\ProgramData", "ZeroDDS");
  } else if (process.platform === "darwin") {
    dir = "/usr/local/etc/zerodds";
  } else {
    dir = "/etc/zerodds";
  }
  const files = [join(dir, "zerodds.yaml")];
  const dropIns = [join(dir, "zerodds.d")];
  if (process.platform === "linux") dropIns.push("/run/zerodds/zerodds.d");
  for (const dropIn of dropIns) {
    try {
      for (const name of readdirSync(dropIn).sort()) files.push(join(dropIn, name));
    } catch {
      // no such directory
    }
  }
  for (const file of files) {
    try {
      if (readFileSync(file, "utf8").includes("endpoint_qos_from_topic")) return file;
    } catch {
      // missing or unreadable
    }
  }
  return undefined;
}
