// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//
// endpoint-qos-child.ts — one child run of the setting test of
// `endpoint-qos.test.ts`: the parent starts it with `ZERODDS_ENDPOINT_QOS_FROM_TOPIC`
// set or unset, `ZERODDS_TS_ENDPOINT_QOS_CHILD` naming what it expects and
// the domain it leased in `ZERODDS_TS_ENDPOINT_QOS_DOMAIN`. The runtime reads
// the setting when `zerodds_dpf_create_participant` creates a participant,
// from the process environment; a variable set inside the test process would
// reach every other test of it.

import { CHILD, CHILD_DOMAIN, CHILD_PASSED, settingChecks } from "./endpoint-qos.js";

const domain = Number(process.env[CHILD_DOMAIN]);
if (!Number.isInteger(domain)) throw new Error(`${CHILD_DOMAIN} names no domain`);
settingChecks(domain, process.env[CHILD] === "1");
// Exits once the line is written: a pipe may take it asynchronously.
process.stdout.write(CHILD_PASSED + "\n", () => process.exit(0));
