#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 ZeroDDS Contributors
"""The Cyclone DDS side of the live check of GitHub #87.

Reads Cyclone's builtin topics DCPSPublication and DCPSSubscription on
`--domain` with the Python binding of Cyclone DDS (`cyclonedds`, 11.1.0 in
the interop image) and prints the HISTORY, RELIABILITY and RESOURCE_LIMITS
Cyclone holds for every remote writer and reader of the topics
`Issue87KeepAll`, `Issue87Default` and `Issue87Limits`, which
`cargo run -p zerodds-dcps --example history_announcement` creates. That is
the QoS Cyclone DDS Insight shows: Cyclone merges its defaults into the QoS
an SEDP announcement carries (11.1.0 `ddsi_handle_sedp_alive_endpoint`), so
a policy the announcement leaves out reads as Cyclone's default: KEEP_LAST 1,
RELIABILITY's max_blocking_time 100 ms, RESOURCE_LIMITS unlimited.

Exit code 0: every endpoint reads the policies of EXPECTED. 1: one of them
reads otherwise. 2: not all six endpoints were seen within `--timeout`
seconds.
"""

import argparse
import sys
import time

from cyclonedds.builtin import (
    BuiltinDataReader,
    BuiltinTopicDcpsPublication,
    BuiltinTopicDcpsSubscription,
)
from cyclonedds.core import Policy
from cyclonedds.domain import DomainParticipant

# HISTORY, RELIABILITY's max_blocking_time (nanoseconds; None for BEST_EFFORT) and RESOURCE_LIMITS
# (max_samples, max_instances, max_samples_per_instance; -1 unlimited) per
# endpoint.
UNLIMITED = (-1, -1, -1)
EXPECTED = {
    (kind, topic): want
    for kind in ("writer", "reader")
    for topic, want in {
        "Issue87KeepAll": ("KeepAll", 100_000_000, UNLIMITED),
        # BEST_EFFORT: the binding's Policy.Reliability.BestEffort carries
        # no max_blocking_time.
        "Issue87Default": ("KeepLast(depth=1)", None, UNLIMITED),
        "Issue87Limits": ("KeepLast(depth=5)", 250_000_000, (100, 10, 20)),
    }.items()
}


def policies_of(qos):
    """HISTORY as the binding prints it, max_blocking_time and the limits."""
    def get(policy):
        try:
            return qos[policy]
        except KeyError:
            return None
    history = get(Policy.History)
    reliability = get(Policy.Reliability)
    limits = get(Policy.ResourceLimits)
    return (
        repr(history) if history is not None else "absent",
        getattr(reliability, "max_blocking_time", None),
        (limits.max_samples, limits.max_instances, limits.max_samples_per_instance)
        if limits is not None else None,
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--domain", type=int, default=0)
    parser.add_argument("--timeout", type=float, default=20.0)
    args = parser.parse_args()

    participant = DomainParticipant(args.domain)
    readers = {
        "writer": BuiltinDataReader(participant, BuiltinTopicDcpsPublication),
        "reader": BuiltinDataReader(participant, BuiltinTopicDcpsSubscription),
    }
    seen = {}
    deadline = time.monotonic() + args.timeout
    while time.monotonic() < deadline and len(seen) < len(EXPECTED):
        for kind, reader in readers.items():
            for sample in reader.take(N=64):
                topic = getattr(sample, "topic_name", None)
                if (kind, topic) not in EXPECTED:
                    continue
                got = policies_of(sample.qos)
                if (kind, topic) not in seen:
                    print(f"{kind} {topic} {sample.key}: {got}", flush=True)
                seen[(kind, topic)] = got
        time.sleep(0.2)

    failed = False
    for key, want in EXPECTED.items():
        got = seen.get(key)
        if got is None:
            print(f"MISSING {key[0]} {key[1]}")
            continue
        history_ok = want[0] in got[0]
        if not history_ok or got[1] != want[1] or (got[2] or UNLIMITED) != want[2]:
            failed = True
            print(f"UNEXPECTED {key[0]} {key[1]}: {got}, expected {want}")
    if len(seen) < len(EXPECTED):
        return 2
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
