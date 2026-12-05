// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//
// endpoint-qos.test.ts — the `qos` argument of a DataWriter's and a
// DataReader's creation (DDS 1.4 §2.2.2.4.1.5, §2.2.2.5.2.5) through the
// koffi binding:
//
// - a QoS is taken as it is;
// - no QoS and DATAWRITER_QOS_DEFAULT / DATAREADER_QOS_DEFAULT are the
//   default the Publisher or Subscriber holds at the call; with the runtime
//   setting `dcps.endpoint_qos_from_topic` (env ZERODDS_ENDPOINT_QOS_FROM_TOPIC)
//   that default with the Topic QoS copied over it;
// - DATAWRITER_QOS_USE_TOPIC_QOS / DATAREADER_QOS_USE_TOPIC_QOS are that
//   default with the Topic QoS copied over it, always; for a reader of a
//   ContentFilteredTopic the related Topic's.
//
// The C API resolves all three (crates/zerodds-c-api/tests/endpoint_qos_from_topic_c.rs);
// the binding passes them on. Before, a Publisher or Subscriber with a
// PARTITION made the binding build a QoS value from `defaultDataWriterQos()`
// / `defaultDataReaderQos()` for an endpoint created without one, which
// bypassed the Publisher's or Subscriber's default and the setting.
//
// The setting is read when a participant is created, from the standard paths
// and the environment; the test of it runs `support/endpoint-qos-child.ts`
// once without the variable and once with it.

import test from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import {
  DomainParticipantFactory,
  DATAWRITER_QOS_DEFAULT, DATAWRITER_QOS_USE_TOPIC_QOS,
  DATAREADER_QOS_DEFAULT, DATAREADER_QOS_USE_TOPIC_QOS,
  ZeroDdsError,
} from "../src/index.js";
import { probe } from "./gen/typed_probe.js";
import { uniqueDomain } from "./support/test-domains.js";
import {
  CHILD, CHILD_DOMAIN, CHILD_PASSED, SETTING,
  READER_COMBINED, WRITER_COMBINED,
  assertDefaultsDiffer, publisherWithStrength7, readerPolicies, standardPathsSetting,
  subscriberWithDepth2, topicQos, writerPolicies,
} from "./support/endpoint-qos.js";

// One domain of the band of `crates/test-domains`, leased for the life of the
// process (`support/test-domains.ts`); the child runs use it too.
const DOMAIN = uniqueDomain();
const BAD_PARAMETER = -6;

test("dcps 2.2.2.4.1.5: USE_TOPIC_QOS copies the Topic QoS over the default, a QoS is taken as it is", () => {
  const dp = DomainParticipantFactory.instance().createParticipant(DOMAIN);
  try {
    const topic = dp.createBytesTopic("TsEndpointQosUseTopic", topicQos());
    const pub = publisherWithStrength7(dp);
    const sub = subscriberWithDepth2(dp);
    const wAlone = writerPolicies(pub.getDefaultDataWriterQos());
    const rAlone = readerPolicies(sub.getDefaultDataReaderQos());
    assertDefaultsDiffer(wAlone, rAlone);

    assert.deepEqual(writerPolicies(pub.createBytesWriter(topic, DATAWRITER_QOS_USE_TOPIC_QOS).getQos()),
      WRITER_COMBINED, "DATAWRITER_QOS_USE_TOPIC_QOS");
    assert.deepEqual(writerPolicies(pub.createBytesWriter(topic, pub.getDefaultDataWriterQos()).getQos()),
      wAlone, "a QoS value");
    // No QoS and DATAWRITER_QOS_DEFAULT are one; what the setting makes of
    // them is the test below.
    assert.deepEqual(writerPolicies(pub.createBytesWriter(topic).getQos()),
      writerPolicies(pub.createBytesWriter(topic, DATAWRITER_QOS_DEFAULT).getQos()));

    assert.deepEqual(readerPolicies(sub.createBytesReader(topic, DATAREADER_QOS_USE_TOPIC_QOS).getQos()),
      READER_COMBINED, "DATAREADER_QOS_USE_TOPIC_QOS");
    assert.deepEqual(readerPolicies(sub.createBytesReader(topic, sub.getDefaultDataReaderQos()).getQos()),
      rAlone, "a QoS value");
    assert.deepEqual(readerPolicies(sub.createBytesReader(topic).getQos()),
      readerPolicies(sub.createBytesReader(topic, DATAREADER_QOS_DEFAULT).getQos()));

    const cft = dp.createContentFilteredTopic("TsEndpointQosUseTopicCft", topic, "%0 = 'on'", ["'on'"]);
    assert.deepEqual(readerPolicies(sub.createFilteredReader(cft, DATAREADER_QOS_USE_TOPIC_QOS).getQos()),
      READER_COMBINED, "DATAREADER_QOS_USE_TOPIC_QOS on a ContentFilteredTopic");
    assert.deepEqual(readerPolicies(sub.createFilteredReader(cft, sub.getDefaultDataReaderQos()).getQos()),
      rAlone, "a QoS value on a ContentFilteredTopic");

    const typed = dp.createTypedTopic("TsEndpointQosUseTopicTyped", probe.ReadingTypeSupport, topicQos());
    assert.deepEqual(writerPolicies(pub.createTypedWriter(typed, DATAWRITER_QOS_USE_TOPIC_QOS).getQos()),
      WRITER_COMBINED, "typed DATAWRITER_QOS_USE_TOPIC_QOS");
    assert.deepEqual(readerPolicies(sub.createTypedReader(typed, DATAREADER_QOS_USE_TOPIC_QOS).getQos()),
      READER_COMBINED, "typed DATAREADER_QOS_USE_TOPIC_QOS");
  } finally {
    dp.destroy();
  }
});

// PARTITION is the Publisher's and the Subscriber's (DDS 1.4 §2.2.3.13); the
// C API announces an endpoint whose QoS names none in theirs. The binding
// built a QoS value from `defaultDataWriterQos()` / `defaultDataReaderQos()`
// for an endpoint created without one under a Publisher or Subscriber with a
// PARTITION: OWNERSHIP_STRENGTH 0 instead of the Publisher's 7, HISTORY depth
// 1 and RELIABLE instead of the Subscriber's depth 2 and BEST_EFFORT. Such an
// endpoint now has the QoS of one created without a PARTITION, whatever the
// setting makes of it.
test("dcps 2.2.3.13: a Publisher's and a Subscriber's PARTITION leave their endpoints on their default QoS", async () => {
  const dp = DomainParticipantFactory.instance().createParticipant(DOMAIN);
  try {
    const topic = dp.createBytesTopic("TsEndpointQosPartition");
    const pub = publisherWithStrength7(dp, { partition: { names: ["P"] } });
    const sub = subscriberWithDepth2(dp, { partition: { names: ["P"] } });
    const w = pub.createBytesWriter(topic);
    const r = sub.createBytesReader(topic);
    const wPlain = publisherWithStrength7(dp).createBytesWriter(topic);
    const rPlain = subscriberWithDepth2(dp).createBytesReader(topic);
    assert.equal(w.getQos().ownershipStrength.value, 7, "the Publisher's default");
    assert.deepEqual(w.getQos(), wPlain.getQos(), "the writer of a Publisher without a PARTITION");
    assert.deepEqual(r.getQos(), rPlain.getQos(), "the reader of a Subscriber without a PARTITION");
    // The partition still decides: the pair of partition P matches.
    await w.waitForMatchedSubscription(1, 5000);
    await r.waitForMatchedPublication(1, 5000);
  } finally {
    dp.destroy();
  }
});

// DDS 1.4 §2.2.2.4.1.15, §2.2.2.5.2.15: `set_default_*_qos` with
// `*_QOS_DEFAULT` goes back to the initial default, `set_qos` with it is the
// factory's default; `*_QOS_USE_TOPIC_QOS` belongs to the creation alone.
test("dcps 2.2.2.4.1.15: the placeholders in setQos and setDefault*Qos", () => {
  const dp = DomainParticipantFactory.instance().createParticipant(DOMAIN);
  const badParameter = (e: unknown) => e instanceof ZeroDdsError && e.code === BAD_PARAMETER;
  try {
    const topic = dp.createBytesTopic("TsEndpointQosPlaceholders");
    const pub = publisherWithStrength7(dp);
    const sub = subscriberWithDepth2(dp);

    // Created with the default as a QoS value, so that set_qos with the
    // default changes no policy that is immutable once enabled.
    const w = pub.createBytesWriter(topic, pub.getDefaultDataWriterQos());
    assert.throws(() => w.setQos(DATAWRITER_QOS_USE_TOPIC_QOS), badParameter);
    w.setQos(DATAWRITER_QOS_DEFAULT);
    assert.equal(w.getQos().ownershipStrength.value, 7, "the Publisher's default");
    assert.throws(() => pub.setDefaultDataWriterQos(DATAWRITER_QOS_USE_TOPIC_QOS), badParameter);
    pub.setDefaultDataWriterQos(DATAWRITER_QOS_DEFAULT);
    assert.equal(pub.getDefaultDataWriterQos().ownershipStrength.value, 0, "the initial default");

    const r = sub.createBytesReader(topic, sub.getDefaultDataReaderQos());
    assert.throws(() => r.setQos(DATAREADER_QOS_USE_TOPIC_QOS), badParameter);
    r.setQos(DATAREADER_QOS_DEFAULT);
    assert.equal(r.getQos().history.depth, 2, "the Subscriber's default");
    assert.throws(() => sub.setDefaultDataReaderQos(DATAREADER_QOS_USE_TOPIC_QOS), badParameter);
    sub.setDefaultDataReaderQos(DATAREADER_QOS_DEFAULT);
    assert.equal(sub.getDefaultDataReaderQos().history.depth, 1, "the initial default");

    // A writer's placeholder is no reader's.
    assert.throws(() => sub.createBytesReader(topic, DATAWRITER_QOS_DEFAULT as never), TypeError);
  } finally {
    dp.destroy();
  }
});

test("dcps 2.2.2.4.1.5: no QoS and *_QOS_DEFAULT follow dcps.endpoint_qos_from_topic", (t) => {
  const file = standardPathsSetting();
  if (file !== undefined) {
    t.diagnostic(`${file} names dcps.endpoint_qos_from_topic; ${SETTING} decides nothing here`);
    return;
  }
  const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
  const child = resolve(root, "test", "support", "endpoint-qos-child.ts");
  for (const [setting, expected] of [[undefined, "0"], ["1", "1"]] as const) {
    const env: NodeJS.ProcessEnv = { ...process.env, [CHILD]: expected, [CHILD_DOMAIN]: String(DOMAIN) };
    if (setting === undefined) delete env[SETTING];
    else env[SETTING] = setting;
    const run = spawnSync(process.execPath, ["--import", "tsx", child],
      { cwd: root, env, encoding: "utf8", timeout: 120_000 });
    assert.ok(run.status === 0 && run.stdout.includes(CHILD_PASSED),
      `child run with ${SETTING}=${setting ?? "(unset)"}: status ${run.status}\n${run.stdout}\n${run.stderr}`);
  }
});
