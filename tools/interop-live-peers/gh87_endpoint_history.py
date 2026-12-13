#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 ZeroDDS Contributors
"""The Cyclone DDS side of the live check of GitHub #87.

Reads Cyclone's builtin topics DCPSPublication and DCPSSubscription on
`--domain` with the Python binding of Cyclone DDS (`cyclonedds`, 11.1.0 in
the interop image) and prints the HISTORY Cyclone holds for every remote
writer and reader of the topics `Issue87KeepAll` and `Issue87Default`, which
`cargo run -p zerodds-dcps --example history_announcement` creates. That is
the QoS Cyclone DDS Insight shows: Cyclone merges its defaults into the QoS
an SEDP announcement carries (11.1.0 `ddsi_handle_sedp_alive_endpoint`), so
a policy the announcement leaves out reads as Cyclone's default, KEEP_LAST 1
for HISTORY.

Exit code 0: the writer and the reader of `Issue87KeepAll` read KEEP_ALL and
those of `Issue87Default` KEEP_LAST 1. 1: one of them reads otherwise. 2:
not all four endpoints were seen within `--timeout` seconds.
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

EXPECTED = {
    ("writer", "Issue87KeepAll"): "KeepAll",
    ("reader", "Issue87KeepAll"): "KeepAll",
    ("writer", "Issue87Default"): "KeepLast(depth=1)",
    ("reader", "Issue87Default"): "KeepLast(depth=1)",
}


def history_of(qos):
    """The HISTORY of a builtin-topic sample's QoS, as the binding prints it."""
    try:
        return repr(qos[Policy.History])
    except KeyError:
        return "absent"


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
                history = history_of(sample.qos)
                if (kind, topic) not in seen:
                    print(f"{kind} {topic} {sample.key}: {history}", flush=True)
                seen[(kind, topic)] = history
        time.sleep(0.2)

    failed = False
    for key, want in EXPECTED.items():
        got = seen.get(key)
        if got is None:
            print(f"MISSING {key[0]} {key[1]}")
            continue
        if want not in got:
            failed = True
            print(f"UNEXPECTED {key[0]} {key[1]}: {got}, expected {want}")
    if len(seen) < len(EXPECTED):
        return 2
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
