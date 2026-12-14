#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 ZeroDDS Contributors
"""Reads a pcap (tcpdump -i any) of a live pair (pair.sh) and prints, per
participant, the discovery fields the measurements of README.md ask for.

  pcap_rtps.py <cap.pcap>

SPDP (writer 0x000100c2): vendor id, PID 0x8007 (Eclipse flags), PID 0xB005
(OpenDDS participant flags). SEDP publications/subscriptions (0x000003c2,
0x000004c2): topic, type, PID 0x0074 (TypeConsistencyEnforcement) raw and
kind, PID 0x0073 (DataRepresentation), PID 0x0075 (TypeInformation) as the
identifiers of both sides with their dependencies (`ti`: C= COMPLETE, M=
MINIMAL; `hash:<the 14 octets in hex>` or `scc:<first 8 hex digits>:<length>:<index>`).
TypeLookup request/reply writers
(0x000300c3, 0x000301c3): instanceName and remoteEx. User writers (entity
kind 0x02/0x03): encapsulation, its options (padding count in the last two
bits) and the payload length. Only DATA submessages; DATA_FRAG is counted.
"""
import collections, hashlib, struct, sys

VENDORS = {0x0101: "RTI", 0x0103: "OpenDDS", 0x010f: "FastDDS", 0x0110: "Eclipse",
           0x01f0: "ZeroDDS"}

def packets(path):
    data = open(path, "rb").read()
    magic = struct.unpack_from("<I", data, 0)[0]
    e = "<" if magic in (0xa1b2c3d4, 0xa1b23c4d) else ">"
    linktype = struct.unpack_from(e + "I", data, 20)[0]
    off = 24
    while off + 16 <= len(data):
        ts, tus, incl, orig = struct.unpack_from(e + "IIII", data, off)
        off += 16
        pkt = data[off:off + incl]
        off += incl
        if linktype == 276:  # LINUX_SLL2
            proto = struct.unpack_from(">H", pkt, 0)[0]; l2 = 20
        elif linktype == 113:  # LINUX_SLL
            proto = struct.unpack_from(">H", pkt, 14)[0]; l2 = 16
        elif linktype == 1:
            proto = struct.unpack_from(">H", pkt, 12)[0]; l2 = 14
        else:
            continue
        if proto != 0x0800:
            continue
        ip = pkt[l2:]
        if len(ip) < 20 or ip[9] != 17:
            continue
        ihl = (ip[0] & 15) * 4
        sport, dport = struct.unpack_from(">HH", ip, ihl)
        yield ts + tus / 1e6, sport, dport, ip[ihl + 8:]

def submessages(udp):
    """The submessages of the RTPS message `udp` after its 20-octet header:
    submessageId, flags, the E flag (little endian) and the body. A length
    of 0 is the rest of the message. pcap_sedp_pid.py imports it."""
    i = 20
    while i + 4 <= len(udp):
        sid, flags = udp[i], udp[i + 1]
        le = flags & 1
        ln = struct.unpack_from("<H" if le else ">H", udp, i + 2)[0]
        body = udp[i + 4:i + 4 + ln] if ln else udp[i + 4:]
        i += 4 + (ln if ln else len(udp))
        yield sid, flags, le, body

def plist(buf, le):
    e = "<" if le else ">"
    out = []
    i = 0
    while i + 4 <= len(buf):
        pid, ln = struct.unpack_from(e + "HH", buf, i)
        i += 4
        if pid == 1:
            break
        out.append((pid & 0x3fff if pid & 0x8000 == 0 else pid, buf[i:i + ln]))
        i += ln
    return out

def cdr_string(v, le):
    n = struct.unpack_from("<I" if le else ">I", v, 0)[0]
    return v[4:4 + n].rstrip(b"\0").decode("latin1")

def strings_in(buf):
    """Length-prefixed (little endian) printable strings."""
    found = []
    for i in range(0, len(buf) - 5):
        n = struct.unpack_from("<I", buf, i)[0]
        if 4 <= n <= 200 and i + 4 + n <= len(buf):
            s = buf[i + 4:i + 4 + n]
            if s[-1] == 0 and all(32 <= c < 127 for c in s[:-1]):
                found.append((i, s[:-1].decode()))
    return found

def type_identifier(v, off):
    """One TypeIdentifier of an XCDR2 little-endian TypeInformation, short:
    a hash identifier or a strongly connected component (XTypes 1.3
    7.3.4.9.3)."""
    d = v[off]
    if d in (0xF1, 0xF2):
        return f"hash:{v[off + 1:off + 15].hex()}"
    if d == 0xB0:
        o = (off + 1 + 3) & ~3
        length, index = struct.unpack_from("<ii", v, o + 20)
        return f"scc:{v[o + 5:o + 9].hex()}:{length}:{index}"
    return f"0x{d:02x}"

def with_size(v, off):
    """A TypeIdentifierWithSize (DHEADER) at `off`: its identifier and the
    offset after it."""
    off = (off + 3) & ~3
    dh = struct.unpack_from("<I", v, off)[0]
    return type_identifier(v, off + 4), off + 4 + dh

def type_information(v):
    """PID 0x0075 (XTypes 1.3 7.6.3.2.1): per side the topic type's
    identifier, dependent_typeid_count and the dependencies."""
    try:
        dh = struct.unpack_from("<I", v, 0)[0]
        o, out = 4, []
        while o < 4 + dh:
            o = (o + 3) & ~3
            em = struct.unpack_from("<I", v, o)[0]
            o += 8 if (em >> 28) & 7 == 4 else 4
            side = {0x1001: "M", 0x1002: "C"}.get(em & 0x0FFFFFFF, hex(em & 0x0FFFFFFF))
            end = o + 4 + struct.unpack_from("<I", v, o)[0]
            top, q = with_size(v, o + 4)
            q = (q + 3) & ~3
            count = struct.unpack_from("<i", v, q)[0]
            n = struct.unpack_from("<I", v, q + 8)[0]
            q += 12
            deps = []
            for _ in range(n):
                dep, q = with_size(v, q)
                deps.append(dep)
            out.append(f"{side}={top} count={count} deps=[{','.join(deps)}]")
            o = end
        return " ".join(out)
    except (struct.error, IndexError):
        return f"undecodable:{v[:16].hex()}"

def main(path):
    seen = set()
    frags = collections.Counter()
    vendor_of = {}
    lines = []
    for ts, sport, dport, udp in packets(path):
        if udp[:4] != b"RTPS":
            continue
        vendor = struct.unpack_from(">H", udp, 6)[0]
        prefix = udp[8:20].hex()
        vendor_of[prefix] = VENDORS.get(vendor, hex(vendor))
        for sid, flags, le, body in submessages(udp):
            if sid == 0x16:
                wid = body[8:12].hex()
                frags[(prefix, wid)] += 1
                continue
            if sid != 0x15 or len(body) < 20:
                continue
            otiq = struct.unpack_from("<H" if le else ">H", body, 2)[0]
            wid = body[8:12].hex()
            hi, lo = struct.unpack_from("<iI" if le else ">iI", body, 12)
            sn = (hi << 32) | lo
            p = 4 + otiq
            if flags & 2:
                q = plist(body[p:], le)
                p += sum(4 + len(v) for _, v in q) + 4
            if not flags & 4:
                continue
            payload = body[p:]
            key = (prefix, wid, sn, hashlib.sha1(payload).hexdigest())
            if key in seen:
                continue
            seen.add(key)
            enc = payload[:2]
            # The little-endian encapsulations: CDR_LE, PL_CDR_LE, CDR2_LE,
            # D_CDR2_LE, PL_CDR2_LE.
            ple = enc in (b"\x00\x01", b"\x00\x03", b"\x00\x07", b"\x00\x09", b"\x00\x0b")
            if wid == "000100c2":
                fields = {}
                for pid, v in plist(payload[4:], ple):
                    if pid == 0x16:
                        fields["vendor"] = v[:2].hex()
                    elif pid == 0x8007:
                        fields["0x8007"] = v.hex()
                    elif pid == 0xb005:
                        fields["0xb005"] = v.hex()
                    elif pid == 0x0015:
                        fields["proto"] = v[:2].hex()
                lines.append((ts, f"SPDP {prefix} {vendor_of[prefix]} sn={sn} {fields}"))
            elif wid in ("000003c2", "000004c2"):
                kind = "PUB" if wid == "000003c2" else "SUB"
                fields = {}
                for pid, v in plist(payload[4:], ple):
                    if pid == 0x05:
                        fields["topic"] = cdr_string(v, ple)
                    elif pid == 0x07:
                        fields["type"] = cdr_string(v, ple)
                    elif pid == 0x74:
                        k = struct.unpack_from("<H" if ple else ">H", v, 0)[0]
                        fields["tce"] = f"raw={v.hex()} kind16={k}"
                    elif pid == 0x73:
                        fields["repr"] = v.hex()
                    elif pid == 0x75:
                        fields["typeinfo_len"] = len(v)
                        fields["ti"] = type_information(v)
                    elif pid == 0x5a:
                        fields["guid"] = v.hex()
                lines.append((ts, f"SEDP-{kind} {prefix} {vendor_of[prefix]} sn={sn} {fields}"))
            elif wid[-2:] in ("02", "03"):
                # user writer: encapsulation, options (padding count in the
                # last two bits) and payload length
                opts = payload[2:4].hex()
                lines.append((ts, f"USER-DATA {prefix} {vendor_of[prefix]} writer={wid} sn={sn} "
                                  f"enc={enc.hex()} options={opts} len={len(payload)} "
                                  f"payload={payload[:24].hex()}"))
            elif wid in ("000300c3", "000301c3"):
                kind = "TL-REQUEST" if wid == "000300c3" else "TL-REPLY"
                enc_hex = enc.hex()
                strs = strings_in(payload[4:])
                extra = ""
                if kind == "TL-REPLY" and len(payload) >= 32:
                    extra = f" remoteEx@28={struct.unpack_from('<I', payload, 28)[0]}"
                lines.append((ts, f"{kind} {prefix} {vendor_of[prefix]} sn={sn} enc={enc_hex} "
                                  f"len={len(payload)} strings={[s for _, s in strs][:3]}{extra} "
                                  f"head={payload[:48].hex()}"))
    for ts, text in sorted(lines):
        print(f"{ts:.3f} {text}")
    for (prefix, wid), n in sorted(frags.items()):
        print(f"DATA_FRAG {prefix} {vendor_of.get(prefix)} writer={wid} count={n}")

if __name__ == "__main__":
    main(sys.argv[1])
