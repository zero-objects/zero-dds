#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 ZeroDDS Contributors
"""table.py against run directories written here: what it reads from the
logs and the capture summary, and how a run is held to expected.tsv.

  python3 tools/interop-live-peers/test_table.py
"""
import contextlib
import importlib.util
import io
import os
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("live_table", os.path.join(HERE, "table.py"))
table = importlib.util.module_from_spec(spec)
spec.loader.exec_module(table)

# The lines pair.sh leaves for an OpenDDS 3.34 writer of a FLOAT128 in x87
# form and a ZeroDDS reader under binary128, as in logs/ld2 of Arc 30.
PUB = "OpenDDS 3.34.0 pub type=float128\nMATCHED current_count=1 total_count=1\nWRITE 1\n"
SUB = ('{"level":"warn","component":"dcps","name":"sample.long_double.x87_suspected","attrs":{}}\n'
       "Received sample is not the same as loaded: expected {\"x1\":\"0.5\"} got {\"x1\":\"9.19e-4933\"}\n"
       "Received sample is not the same as loaded: expected {\"x1\":\"0.5\"} got {\"x1\":\"9.19e-4933\"}\n")
RTPS = (
    "1.0 SPDP 0103bc24114cce07e53fe942 OpenDDS sn=1 {'proto': '0204', 'vendor': '0103', '0xb005': '03000000'}\n"
    "1.1 SEDP-SUB 01f091839248b117f31fde93 ZeroDDS sn=1 {'topic': 'test', "
    "'tce': 'raw=0100010101000000 kind16=1', 'type': 'Test::struct_primitive_float128'}\n"
    "1.2 USER-DATA 0103bc24114cce07e53fe942 OpenDDS writer=00000003 sn=1 enc=0007 options=0000 len=20 "
    "payload=000700000000000000000080fe3f23db00070000\n"
    "1.3 TL-REQUEST 0103bc24114cce07e53fe942 OpenDDS sn=1 enc=0007 len=80 "
    "strings=['dds.builtin.TOS.01f091839248f1f0e91f1b9a000001c1'] head=00\n"
    "1.4 TL-REPLY 01f091839248b117f31fde93 ZeroDDS sn=1 enc=0007 len=90 strings=[] remoteEx@28=0 head=00\n"
)


def run_dir(root, section, label, pub=PUB, sub=SUB, rtps=RTPS):
    d = os.path.join(root, section, label)
    os.makedirs(d)
    for name, text in (("pub.log", pub), ("sub.log", sub), ("rtps.txt", rtps)):
        with open(os.path.join(d, name), "w") as handle:
            handle.write(text)
    return d


HEADER = ["section", "label", "pub", "sub", "incons", "recv", "same", "notsame", "values", "events",
          "peer_tce", "zerodds_tce", "spdp", "tl_req", "tl_rep", "user_data", "projector", "typeids"]


def expected_row(**cells):
    row = {c: "-" for c in HEADER}
    row.update(section="ld2", label="od34-2z-0.5-binary128", projector="12399")
    row.update(cells)
    return row


class Measure(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)

    def test_the_fields_of_one_run(self):
        m = table.measure(run_dir(self.tmp.name, "ld2", "od34-2z-0.5-binary128"))
        self.assertEqual(m["pub"], "yes")
        self.assertEqual(m["sub"], "no")
        self.assertEqual(m["incons"], "0/0")
        self.assertEqual((m["recv"], m["same"], m["notsame"]), (0, 0, 2))
        self.assertEqual(m["events"], {"sample.long_double.x87_suspected": 1})
        self.assertEqual(m["zerodds_tce"], "raw=0100010101000000 kind16=1")
        self.assertEqual(m["peer_tce"], "")
        self.assertEqual(m["spdp"], "OpenDDS:0xb005=03000000")
        self.assertEqual(m["tl_req"], "OpenDDS:'dds.builtin.TOS.01f091839248f1f0e91f1b9a000001c1'")
        self.assertEqual(m["tl_rep"], "ZeroDDS:remoteEx=0")
        self.assertTrue(m["user_data"].startswith("OpenDDS:enc=0007,opt=0000,len=20,"))

    def test_a_peer_reader_without_tce_is_absent(self):
        rtps = ("1.0 SEDP-SUB 0103bc24114cce07e53fe942 OpenDDS sn=1 {'topic': 'test', "
                "'type': 'Test::struct_a1'}\n")
        m = table.measure(run_dir(self.tmp.name, "tce", "z2odm-a1-vendor", rtps=rtps))
        self.assertEqual(m["peer_tce"], "absent")

    def test_the_type_identifiers_of_both_sides_on_the_topic(self):
        m14 = "e2" * 14
        rtps = (
            "1.0 SEDP-PUB 01f091839248b117f31fde93 ZeroDDS sn=1 {'topic': 'test', "
            f"'ti': 'M=hash:{m14} count=2 deps=[hash:{'aa' * 14}] C=hash:{'c1' * 14} count=2 deps=[]'}}\n"
            "1.1 SEDP-SUB 0110a1b2c3d4e5f600000001 Eclipse sn=1 {'topic': 'test', "
            f"'ti': 'M=hash:{m14} count=2 deps=[] C=hash:{'c2' * 14} count=2 deps=[]'}}\n"
            "1.2 SEDP-SUB 0110a1b2c3d4e5f600000001 Eclipse sn=2 {'topic': 'other', "
            f"'ti': 'M=hash:{'ff' * 14} count=0 deps=[] C=hash:{'ff' * 14} count=0 deps=[]'}}\n"
        )
        m = table.measure(run_dir(self.tmp.name, "gh79", "z2cyi-cyclone", rtps=rtps))
        self.assertEqual(m["typeids"], "M=same,C=differ")
        self.assertIn(f"zerodds:M=hash:{m14}", m["typeid_values"])
        self.assertEqual(table.compare(expected_row(typeids="M=same,C=differ"), m), [])
        self.assertEqual([d.split(":")[0] for d in table.compare(expected_row(typeids="M=same,C=same"), m)],
                         ["typeids"])
        # One side alone compares nothing.
        alone = table.measure(run_dir(self.tmp.name, "gh79", "alone", rtps=rtps.splitlines()[0] + "\n"))
        self.assertEqual(alone["typeids"], "")

    def test_the_line_keeps_the_arc_30_columns(self):
        m = table.measure(run_dir(self.tmp.name, "ld2", "od34-2z-0.5-binary128"))
        text = table.line("od34-2z-0.5-binary128", m)
        self.assertTrue(text.startswith("od34-2z-0.5-binary128 | pub=yes | sub=no | incons=0/0 | "
                                        "recv=0 | same=0 | notsame=2 | why="))
        self.assertIn(" | events=sample.long_double.x87_suspected=1 | ", text)


class Compare(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.m = table.measure(run_dir(tmp.name, "ld2", "od34-2z-0.5-binary128"))

    def test_a_run_that_meets_its_row(self):
        want = expected_row(pub="yes", sub="no", incons="0/0", recv="0", same="0", notsame=">0",
                            events="sample.long_double.x87_suspected=1",
                            zerodds_tce="raw=0100010101000000 kind16=1", peer_tce="none",
                            spdp="OpenDDS:0xb005=03000000",
                            tl_req="OpenDDS:'dds.builtin.TOS.<prefix>000001c1'",
                            tl_rep="ZeroDDS:remoteEx=0", user_data="OpenDDS:enc=0007,opt=0000,len=20")
        self.assertEqual(table.compare(want, self.m), [])

    def test_every_column_that_differs_is_named(self):
        want = expected_row(pub="no", notsame="0", events="none", spdp="OpenDDS:0xb005=13000000",
                            user_data="OpenDDS:enc=0007,opt=0003,len=5", tl_rep="none")
        cols = [d.split(":")[0] for d in table.compare(want, self.m)]
        self.assertEqual(cols, ["pub", "notsame", "events", "tl_rep", "spdp", "user_data"])

    def test_an_event_the_row_does_not_list_differs(self):
        self.assertEqual([d.split(":")[0] for d in table.compare(expected_row(events="none"), self.m)],
                         ["events"])

    def test_values_are_prefixes_of_what_the_peer_printed(self):
        m = dict(self.m, values=["x1=0.5 octets(memory)=0000000000000080fe3f6ffd00070000"])
        self.assertEqual(table.compare(expected_row(values="x1=0.5"), m), [])
        self.assertEqual(len(table.compare(expected_row(values="x1=0.25"), m)), 1)


class Expect(unittest.TestCase):
    def test_a_missing_and_a_differing_run_fail_the_check(self):
        with tempfile.TemporaryDirectory() as tmp:
            logs = os.path.join(tmp, "logs")
            run_dir(logs, "ld2", "od34-2z-0.5-binary128")
            path = os.path.join(tmp, "expected.tsv")
            with open(path, "w") as handle:
                handle.write("# comment\n" + "\t".join(HEADER) + "\n")
                for label, events in (("od34-2z-0.5-binary128", "none"), ("fd363-2z-0.5-binary128", "-")):
                    row = expected_row(label=label, events=events)
                    handle.write("\t".join(row[c] for c in HEADER) + "\n")
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                rc = table.main(["--expect", path, logs, "ld2"])
            self.assertEqual(rc, 1)
            text = out.getvalue()
            self.assertIn("DIFF ld2/od34-2z-0.5-binary128 (#12399): events:", text)
            self.assertIn("MISSING ld2/fd363-2z-0.5-binary128: no logs", text)

    def test_the_committed_expectation_reads(self):
        rows = table.load_expect(os.path.join(HERE, "expected.tsv"))
        # 99 runs of Arc 30, 16 of section scc, 8 of section gh79, 9 of
        # section gh88 (Arc 32) and its 4 runs of GitHub #79 (projector
        # arc 40).
        self.assertEqual(len(rows), 136)
        sections = {s for s, _ in rows}
        self.assertEqual(
            sections,
            {"tce", "tcerev", "tce34", "tl", "ld", "ld2", "pad", "smoke", "scc", "gh79", "gh88"},
        )
        for row in rows.values():
            self.assertEqual(set(row), set(HEADER))


if __name__ == "__main__":
    unittest.main()
