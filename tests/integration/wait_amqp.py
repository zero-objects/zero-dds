#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 ZeroDDS Contributors
"""Waits until an AMQP 1.0 broker answers the SASL protocol header with a
protocol header (OASIS AMQP 1.0 Part 2 §2.2, Part 5 §5.3.1).

For a broker that is a service container of the job and comes up after the
job's first test would begin: Solace PubSub+ answered about a minute after
its start in the weekly job (pipeline 10103, job 240199), while each test
waits 20 s for it (crates/amqp-endpoint/tests/support/solace.rs).

    wait_amqp.py HOST:PORT SECONDS

Exit 0 when the broker answers, 1 when it has not answered within SECONDS.
"""

import socket
import sys
import time

SASL_HEADER = b"AMQP\x03\x01\x00\x00"


def answers(host, port):
    """Whether the broker at host:port answers the header with a header."""
    try:
        with socket.create_connection((host, port), timeout=2) as s:
            s.settimeout(2)
            s.sendall(SASL_HEADER)
            header = b""
            while len(header) < len(SASL_HEADER):
                chunk = s.recv(len(SASL_HEADER) - len(header))
                if not chunk:
                    return False
                header += chunk
            return header[:4] == b"AMQP"
    except OSError:
        return False


def main(argv):
    if len(argv) != 3:
        print(__doc__, file=sys.stderr)
        return 2
    host, _, port = argv[1].rpartition(":")
    seconds = float(argv[2])
    start = time.monotonic()
    while not answers(host, int(port)):
        if time.monotonic() - start > seconds:
            print(f"wait_amqp: {argv[1]} did not answer the AMQP header within {seconds:.0f} s",
                  file=sys.stderr)
            return 1
        time.sleep(1)
    print(f"wait_amqp: {argv[1]} answered after {time.monotonic() - start:.1f} s")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
