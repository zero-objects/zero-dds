# `interop-live-peers`

Live measurements of ZeroDDS against OpenDDS, Cyclone DDS and Fast DDS over
RTPS: one publisher and one subscriber per run, a capture of the run, and
the discovery fields read out of it. They answer seven questions:

* TypeConsistencyEnforcement (TCE) over SEDP: what a peer reader announces
  in PID `0x0074`, how ZeroDDS reads an absent PID
  (`xtypes.type_consistency_absent`), and how OpenDDS numbers the kind
  (PID `0xB005`, `xtypes.type_consistency_kind_encoding`).
* TypeLookup requests from a peer to a ZeroDDS writer and the reply.
* `long double` between ZeroDDS and peers that write the x87 form on x86-64
  (`wire.long_double_format`, event `sample.long_double.x87_suspected`).
* The 1-octet `@final` struct `Test::struct_primitive_byte` from OpenDDS
  (encapsulation options, padding).
* A recursive type of the interop corpus against Cyclone DDS 11.1.0 with
  `idlc`'s type support: the component hash and the TypeInformation of a
  strongly connected component in the specification's form and in Cyclone's
  (`--component-hash`, `--component-dependents` of `zerodds_test_main`).
* The type of GitHub #79 (a `@key string` and two `@final @nested` member
  types) against Cyclone DDS 11.1.0 with `idlc`'s type support, ZeroDDS set
  by `wire.codec_dialect` alone: the MINIMAL and COMPLETE identifiers of
  both sides and the data flow under `cyclone` and `specification`.
* The types of GitHub #88 (a `@final` enumeration as the discriminator of a
  `@final @nested` union, and a union whose two branches are structures),
  defined with `derive(DdsType)`, against Cyclone DDS 11.1.0 with `idlc`'s
  type support, ZeroDDS set by `wire.codec_dialect` alone.

The peers and scripts were written for Arc 30 (projector #12392 to #12401)
and are kept here so the measurements can be repeated; the sections `scc`
(#13722), `gh79` (#13858) and `gh88` (#14182) and the peers `cyi` and
`zgh88` for Arc 32.

## Files

| file | what |
|---|---|
| `opendds/odds_peer.cpp`, `opendds/live.idl`, `opendds/CMakeLists.txt` | the OpenDDS peer (3.34 and master) |
| `fastdds/fdds_peer.cpp`, `fastdds/live.idl`, `fastdds/CMakeLists.txt` | the Fast DDS 3 peer, with a `discover` mode that registers no type |
| `opendds.sh`, `fastdds.sh`, `cyclone.sh`, `zerodds.sh` | build and start script of each peer (`build`, `run`, `path`) |
| `cyclone-idl/peer.c`, `cyclone-idl.sh` | the Cyclone DDS peer of one corpus case, or of one case of `cases/`, with `idlc`'s type support (`build <case>`, `run <case>`, `path <case>`) |
| `cases/gh79-nested-key/` | `type.idl`, `type`, `values.json` of the type of GitHub #79, in the layout of a corpus case |
| `cases/gh88-union-enum/`, `cases/gh88-union-enum-octet/`, `cases/gh88-union-struct-branches/` | the types of GitHub #88 in the same layout, each with `idlc-11.1.0-type-objects.tsv`: the TypeObjects and the TypeInformation `idlc` 11.1.0 writes for its `type.idl` (`tools/expected-bytes/idlc_type_objects.py`), which `crates/codec/tests/gh88_type_objects.rs` holds the derived and the IDL types to |
| `zerodds.sh build-gh88` | the ZeroDDS peer of section `gh88`, `crates/codec/examples/gh88_peer.rs`: the types of #88 with `derive(DdsType)` (`crates/codec/tests/support/gh88_types.rs`, which `crates/codec/tests/gh88_type_objects.rs` includes as well), a participant from `RuntimeConfig::from_standard_paths()` with nothing set on it afterwards |
| `common.sh` | the locations, read from the environment |
| `common/hex16.hpp` | `hex16` of the OpenDDS and the Fast DDS peer (the octets of a `long double` member); on the include path of both CMake builds |
| `pair.sh` | one pair with `tcpdump -i any` |
| `pcap_rtps.py` | SPDP, SEDP (with the identifiers of `PID_TYPE_INFORMATION`), TypeLookup and user-data fields of a capture |
| `matrix.sh` | the runs of each measurement (`build`, `run`, `table`, `check`) |
| `table.py`, `expected.tsv` | one line per run; the runs against the expected outcome |
| `test_table.py` | tests of `table.py`: `python3 tools/interop-live-peers/test_table.py` |
| `data/json/` | sample files the suite does not have (`byte_7`, `ld_123456789_125`) |
| `gh87_endpoint_history.py` | the Cyclone side of the QoS check of GitHub #87: the HISTORY, RELIABILITY and RESOURCE_LIMITS Cyclone holds for the writers and readers of `cargo run -p zerodds-dcps --example history_announcement` (Python binding of Cyclone DDS) |

The Cyclone DDS peer is the C client of the OMG `dds-xtypes` suite
(`src/c/test_main.c`), built from the suite checkout by `cyclone.sh`; its
source is not copied here. It builds its types at run time. The peer of
section `scc` (`cyi`, `cyclone-idl.sh`) is compiled per corpus case against
the C that `idlc` writes for `tests/interop-corpus/<case>/type.idl`, so its
topic descriptor carries `idlc`'s TypeInformation and TypeObjects; the sample
it writes is the case's `values.json` (statements of `wireprobe-fill`), and a
sample it receives is printed as JSON (`wireprobe-dump`,
`tools/wireprobe/dumpjson.h`). The ZeroDDS side is `zerodds_test_main` of
`tools/omg-xtypes-test-main`. Both read the suite's `types/` and `data/`
relative to the working directory, so `pair.sh` starts every command in the
suite checkout.

## What a run needs

A Linux x86-64 host, `tcpdump` with the right to capture (root), `ss`,
`cmake`, `g++`, `gcc`, Java for `fastddsgen`, cargo, and the installations
below. Every location is an environment variable; the defaults are the
layout of the test host the Arc 30 measurements ran on.

| peer | variable | default | measured with |
|---|---|---|---|
| `od34` | `OPENDDS_HOME` | `/opt/opendds` | OpenDDS 3.34.0 |
| `odm` | `OPENDDS_MASTER_HOME` | `/opt/opendds-master` | OpenDDS master `9a433c5` (3.35.0-dev) |
| `cy11` | `CYCLONE_HOME` | `/opt/cyclone-11.1.0` | Cyclone DDS 11.1.0 (`179ae6f`) |
| `cyi` | `CYCLONE_HOME`, `WIREPROBE_FILL`, `WIREPROBE_DUMP` | `/opt/cyclone-11.1.0`, `$CARGO_TARGET_DIR/debug/wireprobe-{fill,dump}` | Cyclone DDS 11.1.0 with `idlc`'s type support of the cases of sections `scc`, `gh79` and `gh88` (`matrix.sh build cyi` builds the two generators first) |
| `zgh88` | `ZERODDS_GH88_PEER` | `$CARGO_TARGET_DIR/debug/examples/gh88_peer` | |
| `cypr` | `CYCLONE_PR2517_HOME` | `/opt/cyclone-pr2517` | Cyclone DDS PR #2517 (`98e0e14d`) |
| `fd363` | `FASTDDS_HOME`, `FASTDDSGEN` | `/opt/fastdds-3.6.3`, `/opt/fastddsgen-4.3.1/scripts/fastddsgen` | Fast DDS 3.6.3, Fast-DDS-Gen 4.3.1 |
| `fd361` | `FASTDDS_361_HOME`, `FASTDDSGEN_361` | `/opt/fastdds`, `/opt/fastddsgen/scripts/fastddsgen` | Fast DDS 3.6.1 |
| suite | `DDS_XTYPES_SUITE` | `/root/dds-xtypes-suite` | `omg-dds/dds-xtypes` branch `feature/xml-driver-enhanced`, `5a6454ad` |
| `zerodds` | `ZERODDS_TEST_MAIN` | `$CARGO_TARGET_DIR/debug/zerodds_test_main` | |
| output | `LIVE_PEERS_OUT` | `$CARGO_TARGET_DIR/interop-live-peers` | |

`OPENDDS_HOME`, `CYCLONE_HOME`, `FASTDDS_HOME` and `FASTDDSGEN` are the
names `tools/wireprobe` and `tools/interop-vendors.sh` read; a shell that
has sourced `tools/interop-env.sh` builds against the installations named
there. The build scripts print the version they build against.

A peer that is not built is not run: `matrix.sh run` prints the pair as
`SKIP` with the installation it needed and ends with exit code 3.

## Where it runs, and why no CI job runs it

The whole matrix runs on the Linux test host only, by hand: OpenDDS
master (`/opt/opendds-master`), Cyclone DDS PR #2517
(`/opt/cyclone-pr2517`) and Fast DDS 3.6.1 (`/opt/fastdds`) are installed
there and nowhere else, and the CMake package of `/opt/opendds-master`
names a deleted source tree (`opendds.sh` works around it). The CI image
`ci-interop` (`ci/Dockerfile.interop`) has OpenDDS 3.34.0, Cyclone DDS
11.1.0 and Fast DDS 3.6.3 with Fast-DDS-Gen 4.3.1: in it `matrix.sh run`
would leave the pairs of `odm`, `cypr` and `fd361` out as `SKIP` (exit
code 3). Not tried in the image: the build of the suite's C client
against its `/opt/cyclone` (the CMake file asks for
`CycloneDDS::dyntypelib`), and the captures (`tcpdump` needs the right to
capture). `matrix.sh` takes domains 201 to 230 after a look at their port
band, without a lease of `crates/test-domains`, so two runs on one host at
the same time can meet.

There is no CI job, scheduled or otherwise, and none is planned: runs
against other vendors stay manual jobs (Sandra, 09.12.2026, projector
#13718: "das sollten manuelle jobs bleiben, wir wollen nicht die server
ausbrennen"). The matrix runs in the check of an arc that changes what it
measures (TCE, TypeLookup, `long double`, the discovery fields), on the
test host with a board reservation, and its result goes to projector as a
measurement (last: #12977, `99 runs as expected, 0 not`). `test_table.py`
needs no peer and is run by hand as well
(`python3 tools/interop-live-peers/test_table.py`).

## Build

```bash
tools/interop-live-peers/matrix.sh build            # all nine peers
tools/interop-live-peers/matrix.sh build zerodds od34
OPENDDS_HOME=/opt/opendds-master tools/interop-live-peers/opendds.sh build
```

Notes on the builds, all measured on the test host in Arc 30:

* `opendds.sh`: the CMake package of an installed OpenDDS names the source
  tree it was built from; `/opt/opendds-master` names a deleted one. The
  script then configures against a prefix of links with a copy of the
  package without those settings. `--legacy-tck` is compiled in when the
  installed `RtpsDiscovery.h` has `use_legacy_type_consistency_kind`.
* `cyclone.sh`: GCC 14 refuses `test_main.c` (`incompatible-pointer-types`,
  one-argument listener callbacks); the build passes
  `-Wno-error=incompatible-pointer-types`.
* `fastdds.sh`: the type support is generated by `$FASTDDSGEN` at configure
  time; generator and library have to be of one release.

## Run

```bash
tools/interop-live-peers/matrix.sh run tce tcerev   # or: run all
tools/interop-live-peers/matrix.sh table tce        # one line per run
tools/interop-live-peers/matrix.sh check            # against expected.tsv
```

Each run takes 16 s and a domain from 201 to 230 whose port band is free.
The logs of a run are in `$LIVE_PEERS_OUT/logs/<section>/<label>/`:
`pub.cmd`, `sub.cmd`, `pub.log`, `sub.log`, `cap.pcap`, `rtps.txt`,
`summary.txt`. Labels: `z2<peer>-…` is a ZeroDDS writer and a peer reader,
`<peer>-2z-…` a peer writer and a ZeroDDS reader.

`matrix.sh check` prints `OK`, `DIFF` (with the columns that differ and the
projector number of the measurement) or `MISSING` per run and ends with
`<n> runs as expected, <m> not`. `expected.tsv` is taken from the Arc 30
runs; its head says how. The last full run (`matrix.sh build`, `run all`,
`check` on the test host, projector #12977) ended with
`99 runs as expected, 0 not`.

A line of `matrix.sh table`:

```
z2odm-a2-explicit-allow | pub=yes | sub=yes | incons=0/0 | recv=122 | same=0 | notsame=0 | values=x1=1 x2=0 | peer-tce=raw=0100010101000000 kind16=1 | spdp=OpenDDS:0xb005=13000000 | user-data=ZeroDDS:enc=0009,opt=0000,len=12,000900000400000001000000
```

`pub`/`sub`: the side reported a match (a ZeroDDS reader by a received
sample); `incons`: inconsistent-topic reports of publisher/subscriber;
`same`/`notsame`: the suite client's comparison with the data file (the
OpenDDS and Fast DDS peers print `values` instead); `peer-tce` and
`zerodds-tce`: PID `0x0074` of the reader's SEDP announcement, `absent` when
the peer sent none; `spdp`: PID `0x8007` (Cyclone) or `0xB005` (OpenDDS);
`typeids`: whether the MINIMAL (`M`) and COMPLETE (`C`) identifiers of the
topic type in the `PID_TYPE_INFORMATION` of the SEDP announcements of
ZeroDDS and the peer are the same, with `typeid-values` the identifiers
themselves (`pcap_rtps.py` prints an equivalence hash whole). The column
`typeids` of `expected.tsv` is `-` in the rows written before it.

## The measurements

### TCE over SEDP: OpenDDS master, Cyclone DDS 11.1.0 and PR #2517

```bash
tools/interop-live-peers/matrix.sh run tce tcerev
tools/interop-live-peers/matrix.sh check tce tcerev
```

Expected (28 + 8 runs):

* OpenDDS master: PID `0xB005` = `13000000` without `--legacy-tck`,
  `03000000` with it. Its reader at the default TCE sends no PID `0x0074`
  (`peer-tce=absent`); explicit ALLOW is kind 1 (`raw=0100010101000000`)
  without and 2 with the option, DISALLOW 0 and 1.
* ZeroDDS writer `Test::struct_a1`, reader `a1`: match, samples, with
  `ZERODDS_TYPE_CONSISTENCY_ABSENT=vendor` and `=disallow`.
* Writer `a1`, OpenDDS reader `a2`, PID absent: `vendor` matches
  (`values=x1=1 x2=0`), `disallow` does not (`pub=no`, `incons=1/0`).
  Explicit ALLOW matches; explicit DISALLOW matches on neither side
  (`incons=1/1`).
* Cyclone DDS 11.1.0: PID `0x8007` = `0000000000000000`, no PID `0x0074`;
  `a1 -> a2` matches under `vendor`; under `disallow` the ZeroDDS writer does
  not match and the Cyclone reader reports a matched writer and receives
  nothing (`pub=no | sub=yes | incons=1/0 | recv=0`).
* Cyclone DDS PR #2517: `0x8007` = `0000000040000000`, PID `0x0074` kind 1
  (`raw=0100010100000000`); `a1 -> a2` matches under both settings.
* Peer writer `a1` to a ZeroDDS reader `a1` or `a2` (ZeroDDS sends
  `raw=0100010100000000`): match, `same` > 0, in `tce` and with
  `disallow` in `tcerev`.

Last measurement: projector #12977 (Arc 31, as expected). First
measurement: #12392 (OpenDDS master), #12393 (Cyclone DDS).

### TCE: OpenDDS 3.34

```bash
tools/interop-live-peers/matrix.sh run tce34
```

Expected (6 runs): PID `0xB005` = `03000000`. Writer `a1`, OpenDDS 3.34
reader `a2`: PID absent matches under `vendor`, not under `disallow`;
explicit ALLOW (kind 2) matches, DISALLOW (kind 1) does not
(`incons=1/1`). OpenDDS 3.34 writer `a1` to a ZeroDDS reader `a2`: with
`ZERODDS_TYPE_CONSISTENCY_KIND_ENCODING=specification` (kind 1) OpenDDS
reports an inconsistent topic and nothing arrives; with `opendds-legacy`
(kind 2, `zerodds-tce=raw=0200010100000000`) match and `same` > 0.

Last measurement: projector #12977 (Arc 31, as expected). First
measurement: #12394.

### TypeLookup requests to a ZeroDDS writer

```bash
tools/interop-live-peers/matrix.sh run tl
```

Expected (8 runs): the ZeroDDS writer of `Test::struct_a3`, which is not in
the peers' types; the reader of `Test::struct_a1` asks for it. OpenDDS
master (with and without `--legacy-tck`) and 3.34 send one request each,
`tl-req=OpenDDS:'dds.builtin.TOS.<24 hex digits of the ZeroDDS GUID
prefix>000001c1'`; ZeroDDS replies (`tl-rep=ZeroDDS:remoteEx=0`), the peer
matches and prints `x1=1`. Cyclone DDS knows the type from the XML file
and asks nothing. Fast DDS (`discover`, 3.6.3 and 3.6.1) asks nothing and
matches nothing (`pub=no | sub=no`): it drops `PID_TYPE_INFORMATION` of a
participant whose vendor is not eProsima. No `typelookup.request.rejected`
event in any run.

Last measurement: projector #12977 (Arc 31, as expected). First
measurement: #12395; Fast DDS #12396.

### `long double` against x87 peers

```bash
tools/interop-live-peers/matrix.sh run ld ld2
```

Expected (32 + 8 runs), type `Test::struct_primitive_float128`, values 0.5
and 123456789.125:

* OpenDDS 3.34, Fast DDS 3.6.3 and 3.6.1 write and read the x87 form. With
  `ZERODDS_LONG_DOUBLE_FORMAT=x87` every sample is `same` in both
  directions (the peer prints `x1=0.5` or `x1=123456789.125`). With
  `binary128` every sample is `notsame` and the peers read 0.
* Octets 10 to 15 of an x87 writer carry its stack (e.g. `23db00070000` from
  OpenDDS 3.34); ZeroDDS writes them as zero.
* The ZeroDDS reader under `binary128` reports
  `sample.long_double.x87_suspected=1` once per run against the three x87
  writers (`ld` and `ld2`), and not against OpenDDS master.
* OpenDDS master writes binary128: `binary128` is `same`, `x87` reads 0 and
  the master reader a subnormal value (`x1=1.95682242825632612928e-4942`).

Last measurement: projector #12977 (Arc 31, as expected). First
measurement: #12397 (`ld`), #12399 (`ld2`, the event after
`114db4a087c`).

### 1-octet `@final` struct from OpenDDS

```bash
tools/interop-live-peers/matrix.sh run pad
```

Expected (4 runs): OpenDDS 3.34 writes encapsulation options `0003` and five
octets without padding (`user-data=OpenDDS:enc=0007,opt=0003,len=5`, XCDR1
`enc=0001`); OpenDDS master writes options `0003` and eight octets. The
ZeroDDS reader has every sample `same` in all four.

Last measurement: projector #12977 (Arc 31, as expected). First
measurement: #12400.

### The peers against themselves

```bash
tools/interop-live-peers/matrix.sh run smoke
```

Expected (5 runs, no ZeroDDS): every pair matches and receives;
Fast DDS 3.6.3 `discover` against a Fast DDS writer sends two TypeLookup
requests (`...000003c2` and `...000301c3`) and resolves the type.

Last measurement: projector #12977 (Arc 31, as expected). First
measurement: #12401 (tools), #12396 (the Fast DDS requests).

### Recursive types against Cyclone DDS 11.1.0

```bash
tools/interop-live-peers/matrix.sh build zerodds cyi
tools/interop-live-peers/matrix.sh run scc
tools/interop-live-peers/matrix.sh check scc
```

The cases `recursive-mutual` (a strongly connected component of two
structures), `recursive-self-sequence` (of one) and `recursive-union-branch`
(of a union and a structure), both directions, with `zerodds_test_main` in
the specification's forms (`--component-hash specification
--component-dependents specification`: the component hash over the
`TypeObjectSeq` with its `DHEADER`, DDS-XTypes 1.3 §7.3.4.9.2 and rule (12)
of §7.4.3.5.3; the TypeInformation names the component by its
`SCCIdentifier`, §7.6.3.2.1) and in Cyclone's (`cyclone` for both, what the
dialects `cyclone` and `cyclone-11.0` select). For `recursive-mutual` also
each form alone and an absent TCE read as `disallow`.

Expected (16 runs):

* Cyclone's forms: match and samples in both directions for all three
  cases. The Cyclone reader prints the case's `values.json`; the
  TypeInformation of both sides in the capture is the same
  (`ti=M=scc:46aac978:2:1 ... deps=[scc:46aac978:2:2]` for `m::A`). The
  ZeroDDS reader of `recursive-union-branch` receives every sample and
  reports it `notsame`: it compares against an expectation that carries
  both branches of the union (projector #13767), so `same` and `notsame`
  of that row are not compared.
* The specification's forms: no sample in either direction. The ZeroDDS
  writer matches the Cyclone reader after a TypeLookup reply; the Cyclone
  reader matches no ZeroDDS writer, the Cyclone writer no ZeroDDS reader.
* The hash in Cyclone's form with the `SCCIdentifier` in the TypeInformation:
  no match on Cyclone's side (its tracing: `invalid top-level type`).
  The TypeInformation in Cyclone's form with the specification's hash:
  Cyclone asks for the component, ZeroDDS answers, and Cyclone refuses it
  (`SCC import verify ... ret=-3`, the hash is not its own computation).
* `disallow` in the specification's forms: the ZeroDDS writer reports an
  inconsistent topic (`incons=1/0`); in Cyclone's forms the identifiers are
  the same and the pair matches.

Last measurement: projector #13766 (Arc 32, board jobs 8974 and 8977, the
second with Cyclone's tracing of the categories `discovery` and `typelib`).

### The type of GitHub #79 against Cyclone DDS 11.1.0

```bash
tools/interop-live-peers/matrix.sh build zerodds cyi
tools/interop-live-peers/matrix.sh run gh79
tools/interop-live-peers/matrix.sh check gh79
```

`cases/gh79-nested-key`: `@topic @final struct MyStruct { @key string id;
AStruct a; BStruct b; }` with `AStruct` and `BStruct` `@final @nested`, the
form the reporter of #79 confirmed (the members of the two are chosen here).
Both directions. ZeroDDS is `zerodds_test_main --type-object-form configured`:
its TypeObjects take the form of the runtime configuration, it sets nothing
of its own and calls no setter of the participant, and the runs differ in
`ZERODDS_CODEC_DIALECT` (`cyclone`, `specification`) alone; each also with an
absent TCE read as `disallow`. The two `api-flags` runs are the setup #79
reported working: the TypeObjects in the specification's form but for the
MINIMAL type flags, kept through `DomainParticipant::set_minimal_type_flags_kept`.

Expected (8 runs):

* `cyclone`: the MINIMAL and COMPLETE identifiers of both sides are the same
  (`typeids=M=same,C=same`; `ee1b8d0b35c030346299793b5c74` and
  `ae3d936ad855373e5f210716b4ce`), match and samples in both directions, no
  TypeLookup; with `disallow` as well.
* `specification`: both identifiers differ (the key member's
  `IS_MUST_UNDERSTAND`, `IS_NESTED` of the member types); no sample in either
  direction. The ZeroDDS writer matches the Cyclone reader after a TypeLookup
  reply; Cyclone matches no ZeroDDS endpoint. With `disallow` the ZeroDDS
  writer reports an inconsistent topic.
* `api-flags`: the identifiers differ in the key member's flag alone; both
  directions match after a TypeLookup and carry the samples.

Last measurement: projector #13870 (Arc 32, board job 8991).

### The types of GitHub #88 against Cyclone DDS 11.1.0

```bash
tools/interop-live-peers/matrix.sh build zgh88 cyi
tools/interop-live-peers/matrix.sh run gh88
tools/interop-live-peers/matrix.sh check gh88
```

`cases/gh88-union-enum`: the IDL of #88, `@final enum MyUnionDiscriminator`
(values 0, 1, 2), `@final @nested union MyUnion switch
(MyUnionDiscriminator)` with the branches `uint8 a`, `uint16 b`, `uint32 c`,
and `@final @topic struct MyStruct { MyUnion my_union; }`, module
`interoperability::test`. `cases/gh88-union-enum-octet` is the same with
`octet a;`. `cases/gh88-union-struct-branches`: `@final @topic struct
WithUnion { Header header; TwoStructs body; }`, whose last member is a
`@final @nested` union over a `@final` enumeration with two `@final @nested`
structures as its branches (the form of the issue's second report; the
members are chosen here). The Cyclone side is `cyi` built for each case; its
writer writes the case's `values.json` (`my_union` = branch `b`, 32767).

The ZeroDDS side is `gh88_peer` (`zerodds.sh build-gh88`), the issue's
program with `derive(DdsType)`: a participant from
`RuntimeConfig::from_standard_paths()`, a reliable topic, the writer and the
reader from `*_QOS_USE_TOPIC_QOS`, no `set_minimal_type_flags_kept` and no
`key_must_understand` in code. Its TypeObjects take the form of the runtime
configuration, and the runs set `ZERODDS_CODEC_DIALECT` alone. `-x 2`
writes XCDR2 on both sides. `--case union-enum` is the issue's types as
written (`A(u8)`, IDL `uint8 a;`: since projector #14231 `derive(DdsType)`
makes a `u8` IDL `uint8`); `--case union-enum-octet` the same types with
`#[dds(idl = "octet")]` on the branch `a` (IDL `octet a;`, what `A(u8)` was
before #14231); `--case union-struct-branches` the third case. The peer
prints the identifier it announces (`TYPE complete=…`) and, as a reader,
compares every sample with the value of the case.

Runs (9): `z2cyi-<case>` and `cyi-2z-<case>` for `union-enum` (the issue's
Rust types against the issue's IDL, its report; until #14231 the runs
`issue-octet`, expected without a sample) and `union-struct-branches` under
`cyclone`; `z2cyi-union-enum-disallow` (an absent TCE read as `disallow`,
under which only equal identifiers match); `z2cyi-octet-uint8` and
`cyi-2z-octet-uint8` (the types with `#[dds(idl = "octet")]` against the
issue's IDL); `z2cyi-octet` (the same types against the IDL with `octet
a;`); `z2cyi-union-enum-specification` (the specification's form).

Runs of GitHub #79 (4, projector arc 40): the same peer with
`--codec-dialect cyclone`, which sets the dialect in code on the loaded
configuration (`RuntimeConfig { codec_dialect, ..from_standard_paths()? }`)
and no `ZERODDS_CODEC_DIALECT`: `z2cyi-union-enum-in-code`,
`cyi-2z-union-enum-in-code`, `z2cyi-union-enum-in-code-disallow` and
`z2cyi-union-struct-branches-in-code`. Expected as the runs under the
setting; not measured when the rows were written.

Expected, written before the first run from `idlc` 11.1.0's TypeObjects
(`crates/codec/tests/gh88_type_objects.rs`) and the runs of section `gh79`
(the rows of section `gh88` in `expected.tsv`); measured on 2026-12-13
against Cyclone DDS 11.1.0, all nine runs as expected (projector #14573):

* `union-enum` and `union-struct-branches` under `cyclone`: both identifiers
  of both sides the same (`typeids=M=same,C=same`; for `union-enum`
  `5f9a2ee09f8800362d906a823b42` and `4272e3318b88febe35d4beda9742`), match
  and samples in both directions, no TypeLookup; with `disallow` as well.
* `octet-uint8`: both identifiers differ (`TK_BYTE` where the IDL has
  `TK_UINT8`); no sample in either direction, the Cyclone endpoint matches
  nothing. `z2cyi-octet`: the identifiers are the same, match and samples.
* `specification`: the MINIMAL identifiers differ (`IS_NESTED` of the union
  masked), the COMPLETE ones are the same; no sample at the Cyclone reader
  (#13870 measured that Cyclone 11.1.0 refuses member types without
  `IS_NESTED`).

Cyclone DDS Insight (the issue's report that "Create Reader" does nothing)
is not part of the run.

### HISTORY, RELIABILITY and RESOURCE_LIMITS of a ZeroDDS writer and reader in Cyclone DDS 11.1.0 (GitHub #87)

Not part of `matrix.sh`: a ZeroDDS program and a reader of Cyclone's builtin
topics, no capture needed. Cyclone DDS Insight shows the QoS that Cyclone
holds for a remote endpoint, its SEDP announcement with Cyclone's defaults
merged in (11.1.0 `ddsi_handle_sedp_alive_endpoint`); the script reads the
same QoS from `DCPSPublication` and `DCPSSubscription`.

```bash
cargo build -p zerodds-dcps --example history_announcement
"$CARGO_TARGET_DIR"/debug/examples/history_announcement 87 40 &
"${INTEROP_PYBIN:-python3}" tools/interop-live-peers/gh87_endpoint_history.py --domain 87 --timeout 30
wait
```

The example creates `Issue87KeepAll` (RELIABLE, KEEP_ALL with depth -1, as
in the issue), `Issue87Default` (the Topic QoS default) and `Issue87Limits`
(RELIABLE with a max_blocking_time of 250 ms, KEEP_LAST 5, RESOURCE_LIMITS
100 / 10 / 20), each with a writer from `DATAWRITER_QOS_USE_TOPIC_QOS` and a
reader from `DATAREADER_QOS_USE_TOPIC_QOS`, and prints each endpoint's
HISTORY, RELIABILITY and RESOURCE_LIMITS in its QoS and in its announcement.
Expected: the script prints `KeepAll` for the writer and the reader of
`Issue87KeepAll` and `KeepLast(depth=1)` for those of `Issue87Default`, both
with a max_blocking_time of 100 ms and unlimited resource limits, and
`KeepLast(depth=5)`, 250 ms and `(100, 10, 20)` for those of `Issue87Limits`,
and ends with exit code 0 (1: a policy differs, 2: an endpoint was not
seen). HISTORY was measured on 2026-12-13 (projector #14578); before projector
arc 36 the announcement carried a max_blocking_time of 100 ms and no
RESOURCE_LIMITS whatever the QoS, so `Issue87Limits` read 100 ms and
unlimited.
