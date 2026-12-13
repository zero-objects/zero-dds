#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 ZeroDDS Contributors
"""One line per run of <logs>/<section>/<label>/ (pair.sh), and the runs
against the expected outcome.

  table.py <logs-dir> [section...]
  table.py --expect expected.tsv <logs-dir> [section...]

Columns: label | pub matched | sub matched | inconsistent (pub/sub) |
received / same-as-loaded / not-same | values the peer printed | events |
peer SEDP-SUB TCE | ZeroDDS SEDP-SUB TCE | SPDP flags | TypeLookup requests
(instanceName) / replies | user data (encapsulation, options, length) |
typeids: whether the MINIMAL (M) and COMPLETE (C) identifiers of the topic
type in the PID_TYPE_INFORMATION of the SEDP announcements of ZeroDDS and of
the peer on topic `test` are the same (`M=same,C=same`), with the
identifiers themselves in the line.

With --expect, every run is compared with its row of the file (columns in
its header; `-` is not compared, `none` is expected absent, `>0` a count
above zero) and a line is printed per run: OK, DIFF with the columns that
differ, or MISSING for an expected run without logs. Exit code 1 if any run
differs or is missing.
"""
import os
import re
import sys

EVENTS = ("typelookup.request.rejected", "sample.long_double.x87_suspected",
          "typelookup.request.answered", "type_consistency")


def count(text, pat):
    return len(re.findall(pat, text, re.M))


def matched(text):
    # The ZeroDDS reader prints no matched line; a received sample counts.
    if re.search(r"^sample_received\(\)", text, re.M):
        return "yes"
    if re.search(r"on_publication_matched\(\) current_count=[1-9]|on_subscription_matched\(\) current_count=[1-9]"
                 r"|matched (readers|writers) [1-9]|MATCHED current_count=[1-9]", text):
        return "yes"
    return "no"


def read(d, name):
    path = os.path.join(d, name)
    if not os.path.exists(path):
        return ""
    with open(path, errors="replace") as handle:
        return handle.read()


def type_identifiers(rtps):
    """The identifiers of the topic type the SEDP announcements on topic
    `test` carry in PID_TYPE_INFORMATION (pcap_rtps.py's `ti`), by side
    (M, C) and by announcer (ZeroDDS or the peer)."""
    ids = {}
    for text in rtps.splitlines():
        # A line of rtps.txt starts with the capture time.
        if not re.search(r"(?:^| )SEDP-(PUB|SUB) ", text) or "'topic': 'test'" not in text:
            continue
        ti = re.search(r"'ti': '([^']*)'", text)
        if not ti:
            continue
        who = "zerodds" if " ZeroDDS " in text else "peer"
        for side, ident in re.findall(r"(?:^| )([MC])=(\S+)", ti.group(1)):
            ids.setdefault((side, who), set()).add(ident)
    return ids


def typeids(ids):
    """`M=same,C=same` and the like for the sides both announced."""
    out = []
    for side in ("M", "C"):
        ours, theirs = ids.get((side, "zerodds")), ids.get((side, "peer"))
        if ours and theirs:
            out.append(f"{side}={'same' if ours == theirs else 'differ'}")
    return ",".join(out)


def measure(d):
    """The fields of one run directory."""
    pub, sub, rtps = read(d, "pub.log"), read(d, "sub.log"), read(d, "rtps.txt")
    both = pub + sub
    why = re.search(r"Received sample is not the same as loaded: ?(.*)", sub)
    events = {}
    for name in EVENTS:
        n = count(both, '"name":"' + re.escape(name))
        if n:
            events[name] = n
    tce = sorted(set(re.findall(r"SEDP-SUB \S+ (?!ZeroDDS)\S+ sn=\d+ .*?'tce': '([^']*)'", rtps)))
    sub_no_tce = [line for line in rtps.splitlines() if "SEDP-SUB" in line and "'topic': 'test'" in line
                  and "ZeroDDS" not in line and "'tce'" not in line]
    ztce = sorted(set(re.findall(r"SEDP-SUB \S+ ZeroDDS sn=\d+ .*?'tce': '([^']*)'", rtps)))
    flags = sorted(set(re.findall(r"SPDP \S+ (OpenDDS|Eclipse) sn=\d+ \{.*?'(0x8007|0xb005)': '([0-9a-f]{0,16})", rtps)))
    tlq = sorted(set(re.findall(r"TL-REQUEST \S+ (\S+) sn=\d+ .*?strings=\[([^\]]*)\]", rtps)))
    tlr = sorted(set(re.findall(r"TL-REPLY \S+ (\S+) sn=\d+ .*?remoteEx@28=(\d+)", rtps)))
    user = sorted(set(re.findall(
        r"USER-DATA \S+ (\S+) writer=\S+ sn=\d+ enc=(\w+) options=(\w+) len=(\d+) payload=(\w+)", rtps)))
    ids = type_identifiers(rtps)
    return {
        "pub": matched(pub),
        "sub": matched(sub),
        "incons": "%d/%d" % (count(pub, r"on_inconsistent_topic|INCONSISTENT_TOPIC|inconsistent_topic"),
                             count(sub, r"on_inconsistent_topic|INCONSISTENT_TOPIC|inconsistent_topic")),
        "recv": count(sub, r"^sample_received\(\)|^RECV "),
        "same": count(sub, r"Received sample is the same as loaded"),
        "notsame": count(sub, r"Received sample is not the same as loaded"),
        "why": why.group(1)[:160] if why else "",
        "values": sorted(set(re.findall(r"^RECV \d+ (.*)$", sub, re.M)))[:3],
        "events": events,
        "peer_tce": ",".join(tce) if tce else ("absent" if sub_no_tce else ""),
        "zerodds_tce": ",".join(ztce),
        "spdp": ",".join(f"{v}:{k}={x[:16]}" for v, k, x in flags),
        "tl_req": ";".join(f"{v}:{s}" for v, s in tlq),
        "tl_rep": ";".join(f"{v}:remoteEx={x}" for v, x in tlr),
        "user_data": ";".join(f"{v}:enc={e},opt={o},len={n},{p[:40]}" for v, e, o, n, p in user[:3]),
        "typeids": typeids(ids),
        "typeid_values": ";".join(f"{who}:{side}={','.join(sorted(v))}"
                                  for (side, who), v in sorted(ids.items())),
    }


def line(label, m):
    cols = [label, f"pub={m['pub']}", f"sub={m['sub']}", f"incons={m['incons']}",
            f"recv={m['recv']}", f"same={m['same']}", f"notsame={m['notsame']}"]
    if m["why"]:
        cols.append("why=" + m["why"])
    if m["values"]:
        cols.append("values=" + " | ".join(m["values"]))
    if m["events"]:
        cols.append("events=" + ",".join(f"{k}={v}" for k, v in m["events"].items()))
    for key, name in (("peer_tce", "peer-tce"), ("zerodds_tce", "zerodds-tce"), ("spdp", "spdp"),
                      ("tl_req", "tl-req"), ("tl_rep", "tl-rep"), ("user_data", "user-data"),
                      ("typeids", "typeids"), ("typeid_values", "typeid-values")):
        if m[key]:
            cols.append(f"{name}={m[key]}")
    return " | ".join(cols)


def prefix_free(text):
    """A TypeLookup instanceName with the 24 hex digits of the GUID prefix
    replaced: they name the participant of that run."""
    return re.sub(r"dds\.builtin\.TOS\.[0-9a-f]{24}", "dds.builtin.TOS.<prefix>", text)


def compare(want, m):
    """The columns of an expected row that the run does not meet."""
    diffs = []

    def differ(col, got):
        diffs.append(f"{col}: expected {want[col]!r}, got {got!r}")

    for col in ("pub", "sub", "incons"):
        if want[col] != "-" and want[col] != m[col]:
            differ(col, m[col])
    for col in ("recv", "same", "notsame"):
        w = want[col]
        if w == "-":
            continue
        ok = m[col] > 0 if w == ">0" else m[col] == int(w)
        if not ok:
            differ(col, m[col])
    if want["values"] != "-":
        for v in want["values"].split(" | "):
            if not any(got.startswith(v) for got in m["values"]):
                differ("values", m["values"])
                break
    if want["events"] != "-":
        expected = {} if want["events"] == "none" else dict(
            (k, int(n)) for k, n in (e.split("=") for e in want["events"].split(",")))
        if expected != m["events"]:
            differ("events", m["events"] or "none")
    for col in ("peer_tce", "zerodds_tce", "tl_rep"):
        w = want[col]
        if w != "-" and (w if w != "none" else "") != m[col]:
            differ(col, m[col] or "none")
    if want["tl_req"] != "-":
        got = prefix_free(m["tl_req"])
        if (want["tl_req"] if want["tl_req"] != "none" else "") != got:
            differ("tl_req", got or "none")
    if want["spdp"] != "-":
        for item in want["spdp"].split(","):
            if item not in m["spdp"].split(","):
                differ("spdp", m["spdp"])
                break
    # A row written before the column was there has none: not compared.
    w = want.get("typeids", "-")
    if w != "-" and (w if w != "none" else "") != m["typeids"]:
        differ("typeids", m["typeids"] or "none")
    if want["user_data"] != "-":
        got = m["user_data"].split(";") if m["user_data"] else []
        expected = [] if want["user_data"] == "none" else want["user_data"].split(";")
        if (not expected and got) or any(not any(g.startswith(e) for g in got) for e in expected):
            differ("user_data", m["user_data"] or "none")
    return diffs


def load_expect(path):
    rows = {}
    with open(path, encoding="utf-8") as handle:
        header = None
        for raw in handle:
            text = raw.rstrip("\n")
            if not text or text.startswith("#"):
                continue
            parts = text.split("\t")
            if header is None:
                header = parts
                continue
            row = dict(zip(header, parts))
            rows[(row["section"], row["label"])] = row
    return rows


def runs(root, sections):
    for s in sections or sorted(os.listdir(root)):
        sd = os.path.join(root, s)
        if not os.path.isdir(sd):
            continue
        labels = [x for x in os.listdir(sd) if os.path.exists(os.path.join(sd, x, "pub.log"))]
        for label in sorted(labels, key=lambda x: os.path.getmtime(os.path.join(sd, x))):
            yield s, label, os.path.join(sd, label)


def main(argv):
    expect = None
    if argv[:1] == ["--expect"]:
        expect = load_expect(argv[1])
        argv = argv[2:]
    if not argv:
        print(__doc__.strip(), file=sys.stderr)
        return 2
    root, sections = argv[0], argv[1:]
    if expect is None:
        current = None
        for s, label, d in runs(root, sections):
            if s != current:
                print(f"## {s}")
                current = s
            print(line(label, measure(d)))
        return 0
    seen, bad, ok = set(), 0, 0
    for s, label, d in runs(root, sections):
        want = expect.get((s, label))
        if want is None:
            print(f"UNEXPECTED {s}/{label}: no row in the expectation")
            bad += 1
            continue
        seen.add((s, label))
        diffs = compare(want, measure(d))
        if diffs:
            bad += 1
            print(f"DIFF {s}/{label} (#{want['projector']}): " + "; ".join(diffs))
        else:
            ok += 1
            print(f"OK {s}/{label}")
    asked = set(sections) if sections else {s for s, _ in expect}
    for key in sorted(k for k in expect if k[0] in asked and k not in seen):
        bad += 1
        print(f"MISSING {key[0]}/{key[1]}: no logs")
    print(f"{ok} runs as expected, {bad} not")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
