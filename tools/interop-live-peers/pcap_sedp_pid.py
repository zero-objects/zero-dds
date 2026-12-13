#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 ZeroDDS Contributors
"""The octets of chosen parameters of every SEDP publication and
subscription in a capture of pair.sh, one line per distinct announcement:

  pcap_sedp_pid.py <cap.pcap> [--topic <t>] [--pid <0xNNNN>]...

  SEDP-PUB|SEDP-SUB <guid prefix> <vendor> topic=<t> <pid>=<hex>|absent ...

Default parameter PID_TYPE_INFORMATION (0x0075): its value as sent (XCDR2,
the byte order of the parameter list) is what `cyclone-endpoints.sh run
deser <hex>` decodes with Cyclone's decoder. `--pid 0x0040` is PID_HISTORY
(kind, depth; DDSI-RTPS 2.5 Table 9.12).
"""
import argparse
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pcap_rtps import VENDORS, cdr_string, packets, plist  # noqa: E402

LITTLE = (b"\x00\x01", b"\x00\x03", b"\x00\x07", b"\x00\x09", b"\x00\x0b")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("pcap")
    parser.add_argument("--topic")
    parser.add_argument("--pid", action="append", type=lambda s: int(s, 0))
    args = parser.parse_args()
    pids = args.pid or [0x0075]
    seen = set()
    for _ts, _sport, _dport, udp in packets(args.pcap):
        if udp[:4] != b"RTPS":
            continue
        vendor = VENDORS.get(struct.unpack_from(">H", udp, 6)[0], "?")
        prefix = udp[8:20].hex()
        i = 20
        while i + 4 <= len(udp):
            sid, flags = udp[i], udp[i + 1]
            le = flags & 1
            ln = struct.unpack_from("<H" if le else ">H", udp, i + 2)[0]
            body = udp[i + 4:i + 4 + ln] if ln else udp[i + 4:]
            i += 4 + (ln if ln else len(udp))
            if sid != 0x15 or len(body) < 20 or not flags & 4:
                continue
            wid = body[8:12].hex()
            if wid not in ("000003c2", "000004c2"):
                continue
            otiq = struct.unpack_from("<H" if le else ">H", body, 2)[0]
            p = 4 + otiq
            if flags & 2:
                q = plist(body[p:], le)
                p += sum(4 + len(v) for _, v in q) + 4
            payload = body[p:]
            ple = payload[:2] in LITTLE
            name, values = None, {}
            for pid, v in plist(payload[4:], ple):
                if pid == 0x05:
                    name = cdr_string(v, ple)
                elif pid in pids:
                    values[pid] = v.hex()
            if name is None or (args.topic and name != args.topic):
                continue
            kind = "SEDP-PUB" if wid == "000003c2" else "SEDP-SUB"
            fields = " ".join(f"0x{pid:04x}={values.get(pid, 'absent')}" for pid in pids)
            key = (kind, prefix, name, fields)
            if key in seen:
                continue
            seen.add(key)
            print(f"{kind} {prefix} {vendor} topic={name} {fields}")


if __name__ == "__main__":
    main()
