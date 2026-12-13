# `zerodds-omg-xtypes-test-main`

The ZeroDDS client for the OMG `dds-xtypes` interoperability test suite,
**version 2** — the suite that actually runs.

## Two suites with one name

`github.com/omg-dds/dds-xtypes` carries two different programs, and only
one of them has a harness.

| | `master` (`f6acbe08`) | `feature/xml-driver-enhanced` (`fb74a5d`) |
|---|---|---|
| client source | `srcCxx/ShapeType_main.cxx` | `src/cxx/test_main.cxx`, `src/c/test_main.c`, `src/rs/{DustDDS,HDDS}` |
| types | 25, compiled in | 128, in ten files read at run time |
| command line | `-pub`, `-type Shape1Final` | `-P`, `-y Test::struct_f1`, `--type-folder types` |
| the expectation | `compatibility_matrix.xlsx`, a spreadsheet a person reads | `test_suite.py`, 335 cases |
| the harness | none | `interoperability_report.py`, `pexpect`, JUnit output |
| released binaries | none | `v2.0.2025-wip`, `*_test_main_linux` |
| our client | `tools/omg-xtypes-main` | **this crate** |

`master`'s own workflow (`.github/workflows/1_run_interoperability_tests.yml`)
invokes `interoperability_report.py`, `requirements.txt` and
`generate_xlsx_report.py` — three files that do not exist on `master`. It
cannot run there. On the v2 branch they all exist and it does.

## What the suite asks

335 cases, each one publisher and one subscriber on the topic `test`,
each side naming its own type out of the same type-definition file. The
expectations across all 670 entity slots:

| expected | count |
|---|---|
| `OK` — the pair matches and the sample arrives | 219 |
| `INCONSISTENT_TOPIC` — the types are not assignable | 430 |
| `DATA_NOT_RECEIVED` | 21 |

Every case checks the sample with `tsf.data_is_correct`, which waits for
the line `Received sample is the same as loaded`.

So the suite is one question asked 335 times: **do the two steps of
XTypes 1.3 §7.6.3.4.2 give the answer the clause gives?** That decision
lives in `crates/dcps/src/runtime.rs::decide_type_consistency` and
`crates/types/src/assignability.rs`, and nothing in this crate may
answer it.

## How a run gets its type

The type is not known until the run starts, and cannot be compiled in:
`Test::struct_x1` is one struct in `type_consistency` and a different one
in `type_consistency_force_type_val`, which is what that pair of files is
for. `src/model.rs` reads the file the command line names, through
`zerodds-idl-compose` — the same load path a `build.rs` and
`zerodds-idlc` take — and builds the `CompleteTypeObject` and
`TypeIdentifier` from the model with `zerodds_types::from_ast`.

`src/carrier.rs` presents that to DDS. The sample octets come from
`zerodds_wire_codec::encode` against the same model and the suite's own
`data/json/<name>.json`; `Sample::encode` hands them to the writer
unchanged. Nothing here reframes anything — the DHEADER of an
`@appendable` type and the EMHEADERs of a `@mutable` one are inside the
octets, written by the plan a compiled-in type's generated codec is
compiled from.

`src/listeners.rs` carries every line `interoperability_report.py`
matches on, each with the `expect` index it satisfies.

## The one production change this needed

`DdsType` states a type's name, identity, extensibility and keyedness in
associated **constants**. A type that arrives at run time has none, so no
such type could be a DDS topic type at all. `crates/dcps/src/dds_type.rs`
now also has five accessors — `type_name`, `type_identifier`,
`extensibility`, `has_key`, `key_holder_max_size` — whose defaults return
the constants, and the DCPS entities read those. Every existing
implementation is unchanged. `DomainParticipant::register_type_object`
was added beside it so a caller holding a model can register the types an
aggregate names by identifier (XTypes 1.3 §7.3.4.6).

## Running it

```bash
cargo build -p zerodds-omg-xtypes-test-main

# in a checkout of the suite's feature/xml-driver-enhanced branch:
python3 -m venv .venv && .venv/bin/pip install -r requirements.txt
.venv/bin/python interoperability_report.py \
    --pub-exe .../target/debug/zerodds_test_main \
    --sub-exe .../target/debug/zerodds_test_main \
    -o report.xml
```

The type and data folders are resolved relative to the working
directory, so the harness has to be started from the suite checkout —
that is what the suite's own `--type-folder types` assumes.

## What does not run yet

Six of the ten type-definition files cannot be read through the IDL
front end, and 102 of the 335 cases use them:

* `arrays.idl`, `sequences.idl`, `struct_names.idl` each declare two
  enumerations in module `Test` that share the enumerator names `VAL0`,
  `VAL1`, `VAL2`. IDL 4.2 §7.4.15 puts an enumerator into the scope
  containing the `enum`, so the second declaration is a duplicate name
  and the file is not valid IDL. The XML beside it has no such rule and
  is what the suite's own clients read.
* `unions.idl` declares a member `uint32 DeFault;`. IDL 4.2 §7.2.3
  refuses an identifier that differs from a keyword only in case.
* `try_construct`, `unions_bitmask` and `unions_key_discriminator` exist
  **only** as XML — there is no IDL for them at all.

Reading the XML instead needs a DDS-XML type description to become a
`zerodds_ast::Ast`, which this project does not have yet:
`crates/xml` builds its own `TypeLibrary` and a `MinimalTypeObject` from
it, not a model. That is the next piece of work and it is production
work, not client work.

## Where the suite expects another answer than the clause

On four axes the suite's expectations assume the other answer. The
runtime's defaults stay the clause's; this client's defaults are the
suite's answers, because the official matrix starts it with a case's
arguments only. The flags give the clause's reading
(`--key-member-bounds enforced`, `--key-on-union-discriminator refused`,
`--defaulted-discriminator-member type-default`,
`--strong-assignability equivalence`). The suite runs also pass the four
suite values as flags: the weekly run of ZeroDDS's own CI
(`OMG_OURS_ARGS`), and the interop workflow of the `dds-xtypes` fork on
GitHub.

| flag | the case it is for | where it is argued |
|---|---|---|
| `--key-member-bounds ignored` | `struct_key_string_3`, `struct_key_enum_2`, `struct_key_seq_2`, `struct_key_struct_2`, `struct_key_union_2`; the default enforces the key-member bullets of XTypes 1.3 §7.2.4.4.4.4, Table 19 | `crates/types/src/assignability.rs`, `KeyMemberBounds` |
| `--key-on-union-discriminator carried` | `union_uint32_one_key`, whose discriminator carries `key="true"` | `crates/idl-lower/src/lower.rs`, `KeyOnUnionDiscriminator` |
| `--defaulted-discriminator-member stream-value` | `tryc_union_enum_disc_2`; the default is Table 19's member step, what RTI Connext and OpenDDS were measured handing back | `crates/ast-layout/src/key.rs`, `DefaultedDiscriminatorMember` |
| `--strong-assignability names_ignored` | `SFinal[10]_S[20]_SFinalAlt[10]_S[20]`, `seq(SFinal,10)_seq(SFinalAlt,10)`; the default is the MINIMAL relation of XTypes 1.3 §7.2.4.3 | `crates/types/src/assignability.rs`, `StrongAssignability` |

Measured on the Linux test host with the suite at the fork's commit
`4529036`, ZeroDDS against itself, in the four `-x`/`--type-object-version`
configurations: without the flags the eight cases above other than
`union_uint32_one_key` fail in all four (32 of 32 runs), as in the GitHub
runs 42392808571 and 42392811708 of the fork; with the four flags all 32
pass. `struct_key_union_2` passes with `--key-member-bounds ignored` alone
and fails with each of the other three alone (measured with `-x 2
--type-object-version 2`).

## Empty ACKNACK of the vendors

Fast DDS (and, as recorded, OpenDDS and RTI Connext) send the ACKNACK of a reader that
holds nothing with `bitmapBase` 0 and `numBits` 0, which DDSI-RTPS 2.5 §8.3.5.5 makes
invalid. ZeroDDS by default drops the rest of such a datagram (§8.3.4.1 rule 6), and with
it the SEDP data that follows in it (measured on the Linux test host, sec-diag16/17: every red
zerodds->fastdds cell had rejections with `left_out` > 0, every green cell none; with the
setting all 24 cells green and no rejection). The client sets
`wire.accept_empty_acknack_base_zero` itself unless `ZERODDS_WIRE_ACCEPT_EMPTY_ACKNACK_BASE_ZERO`
names it (`suite_settings` in `src/main.rs`, as `omg-shape-main` does for dds-rtps): the
official matrix starts the binary without an environment. `run_configs.sh` sets the variable
as well. The default of ZeroDDS stays the reading of the spec.

## PL_CDR1 parameters with the rounded length

Cyclone DDS (extended header) and RTI Connext (short header) write the length of a PL_CDR1
parameter rounded up to four, the form of DDSI-RTPS 2.5 §9.4.2.11 (recorded rows;
`ast-layout` `Dialect::Cyclone` and `Dialect::Rti`, `pads_declared_length`). XTypes 1.3
§7.4.1.2.2 has the exact length, and the default reader of ZeroDDS refuses the other form.
The client sets `wire.pl_cdr1_reading=tolerant` itself unless `ZERODDS_WIRE_PL_CDR1_READING`
names it (`suite_settings`); `run_configs.sh` sets the variable as well. Fast DDS and
OpenDDS write the exact length. The default of ZeroDDS stays the reading of the spec. The client reads a received
sample with its own codec and hands that codec the setting of the run's configuration
(`carrier::request_for`); before, the setting reached the runtime and not the samples. A
sample that does not decode is reported with the codec's reason after the verdict line.

The must-understand bit on `PID_EXTENDED` and `PID_LIST_END` needs no setting: XTypes 1.3
§7.4.1.2.1 has every reader take either setting, and the default reader does (CoreDX 6.15.3
closes a list with a bare `3f02`). Measured on the Linux test host: Cyclone 11.0.1 ->
ZeroDDS `primitives_struct_mutable` passes under `-x 1` and `-x 2` with the setting.

## A reader that announces no TypeConsistencyEnforcement

Cyclone DDS 11.0.1's reader leaves PID `0x0074` out when its TypeConsistencyEnforcement is
the default, and XTypes 1.3 §7.6.3.4.1 makes such a reader DISALLOW_TYPE_COERCION; the suite
expects the pairs ZeroDDS -> Cyclone of `ext_appendable_struct_2`, `_3`,
`ext_mutable_struct_2` to `_5` and `union_different_order_2` to match. The client sets
`xtypes.type_consistency_absent=allow` itself unless `ZERODDS_TYPE_CONSISTENCY_ABSENT` names it
(`suite_settings`). Measured on the Linux test host: the seven pass under `-x 1` and `-x 2`.

## The typeid hashes

The typeid cases compare the equivalence hash each product prints for a type
(`--print-typeid`). The client prints the one its runtime announces, and forms it as RTI
Connext 7.7.0, CoreDX 6.15.3, Cyclone DDS 11.0.1 and HDDS 1.4.8 do where they read Annex B
otherwise than this tree's default (`zerodds_types::from_ast::TypeObjectForm`):

| flag | default (the suite's answer) | Annex B's reading |
|---|---|---|
| `--minimal-type-flags` | `kept`: the MINIMAL object keeps `IS_AUTOID_HASH` and `IS_NESTED` (`DomainParticipant::set_minimal_type_flags_kept`) | `masked`: `TypeFlagMinimalMask` |
| `--hash-id` | `omitted`: the COMPLETE object has no `hash_id` for a member with `@hashid` | `written`: the name the member id is hashed from; `argument` is Cyclone DDS's `idlc`: the argument as written, `""` without one |
| `--minimal-hash-camp` | `cyclone`: no trailing octet per minimal member | `rti`: one (projector #10338 §C2) |

Two more flags form a recursive type, which no case of the suite has; their default is the
specification's, and `cyclone` is Cyclone DDS 11.1.0's form
(`zerodds_ast_layout::Dialect::component_hash_without_dheader`,
`Dialect::component_dependents_as_members`). The live measurements of
`tools/interop-live-peers` (section `scc`) run the client with them on corpus cases:

| flag | default | `cyclone` |
|---|---|---|
| `--component-hash` | `specification`: the hash of a strongly connected component over the `TypeObjectSeq` with its `DHEADER` (XTypes 1.3 §7.3.4.9.2 step 4d, §7.4.3.5.3 rule (12)) | without the `DHEADER` |
| `--component-dependents` | `specification`: the TypeInformation names the component by its `SCCIdentifier` (§7.6.3.2.1) | the other members by their own `scc_index` (`RuntimeConfig::component_dependents_as_members`) |

The first two decide `struct_hashid_1` and `struct_hashid_2`, red against every vendor with
Annex B's reading in the fork runs 42504601421 and 42504609519
(`crates/types/tests/typeobject_vendor_forms.rs` holds the vendors' hashes). The third has
no setting that meets both camps: the harness starts each executable alone
(`print_ids.py`) and reads one hash, and Connext and CoreDX print the octet, Cyclone and
HDDS do not. In the data cases ZeroDDS meets both camps.

`--type-object-form configured` takes the form of every `TypeObject` from the runtime
configuration instead (`RuntimeConfig::type_object_form`: `wire.codec_dialect` and the
settings `xtypes.minimal_type_flags`, `xtypes.hash_id`, `xtypes.key_must_understand_written`,
`xtypes.component_hash`, `xtypes.component_dependents`, from the files, the environment or
`--runtime-config`). The five flags above are then not read, and the client sets nothing on
the configuration or the participant: none of the suite's settings, no
`set_minimal_type_object_camp`, no `set_minimal_type_flags_kept`. A run with
`ZERODDS_CODEC_DIALECT=cyclone` is then what a program that sets `wire.codec_dialect: cyclone`
and nothing else announces (`tools/interop-live-peers`, section `gh79`).

With `--type-object-version 1` the client prints the `_TypeId` of DDS-XTypes 1.1 (XTypes 1.3
Annex D `TypeIdV1`, `zerodds_types::type_object_v1`) as `Type ID: <number>`. No two
products print the same number for a type of the suite (ZeroDDS, Connext, CoreDX, Cyclone,
HDDS, 153 types, measured on the Linux test host); the client prints its own so that its
runs against itself pass, as every other product's do. Seven types with `int8`, `uint8` or
`char` members have no form in 1.1 and print nothing.

The TypeLookup samples of ZeroDDS are CDR2_LE (XCDR2) by default (XTypes 1.4 Beta 1
§7.6.3.3.3), the form Cyclone DDS 11.0.1, OpenDDS 3.34.0 and RTI Connext 7.7.0 write and the
only one they read (projector #5620).
`run_configs.sh` sets nothing for it.
