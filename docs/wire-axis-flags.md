# The wire axes, and which flag reaches which peer

The axes of the table below decide what ZeroDDS puts on the wire where
the specification leaves room or an implementation departed from it. This
document answers one question per cell: **can that peer do this, and if
our default is not what it does, which flag makes us match it.**

## Three tools, one table

The flag column is not `wireprobe-zerodds`'s alone. `crates/ast-layout/src/axes.rs`
holds the flag names, their parsers, the help text and the
dialect-first-then-flags order once, and three tools read it:

- `wireprobe-zerodds --dialect <name> --<axis> <value>` — the measurement
  probe this document's table is produced from.
- `zerodds-idlc generate --dialect <name> --<axis> <value>` — the same
  two, reaching the generated codec and the TypeSupport companions
  (`man/man1/zerodds-idlc.1`, `tools/idlc/README.md`).
- `zerodds-build`'s `Config::dialect(Dialect)` and `Config::axis(AxisFlag, value)`
  — the same preset and the same overrides, from a `build.rs`
  (`crates/zerodds-build/README.md`).

A value this table's `Flag` column names is a value all three accept,
under the same spelling, with the same precedence: the dialect first,
then each `--<axis>` overriding one of its answers.

## How this document is produced, and why that matters

Nothing here is asserted. `tools/interop-results/src/dialect_fit.rs`
takes each system's **recorded octets** and searches the axis product
for an assignment that reproduces every one of its rows. The table below
and the sentence of totals under this heading are written by

```sh
cargo run --release -p zerodds-interop-results --bin interop-results -- --write-axis-table
```

from the same search `--dialects` prints, one block per system and
encoding; `--axis-table` prints the two without writing them. `interop-results
--verify`, the weekly job `interop-results`, names this document when it
no longer says what the search says. Before projector arc 31 the table
was copied out of the `--dialects` blocks by hand: 19 of the 350 cells
of its 25 rows, none of them in the Cyclone columns, no longer said what
the search said, and seven axes of the search had no row (measured on
the Linux test host, projector #12916; #12890 had counted fifteen).

Measured on 2026-12-09 over the record of Cyclone DDS 11.1.0, Fast DDS
3.6.3 and OpenDDS 3.34 (projector arc 30), over the dialect-gated systems
this table holds — `hdds` is measured and has no column here (below),
and is not in the count: **14 system/encoding columns, 6758 recorded rows, 6387 reproduced byte-for-byte, 371 padding-only, 0 missed.** Eight rows of
Cyclone 11.1.0 were missed until projector arc 31
(`annotation-must-understand-unannotated` under XCDR1,
`evolution-union-unselected` and `union-mutable` under XCDR2, and
`evolution-union-unselected` under XCDR1); `cyclone` reproduces six since
`pl-cdr1-headers` `always-extended` pads nothing after a parameter's value
and `union-framing` takes `nextint-members` (projector #12915), and the
last two, a case Cyclone 11.0.1 did not write, since `nextint-members`
closes a `@mutable` union member's XCDR1 parameter in an `@optional`
member's role: Cyclone declares the `short b` of the branch as 2 where it
rounds a structure's member to four (projector #12985).

A value in parentheses is **unpinned**: no recorded row of that system
asks the question, so the value is what the fit chose and not what the
system demands. It is shown rather than hidden, because a value nothing
pins is a value nothing would catch if it were wrong. A bold axis name
means the columns disagree on it — those are the axes where "which
flag" has a real answer.

Which value the fit chose follows from how it searches. It starts from
each dialect's own assignment in the order of `Dialect::ALL`, `cyclone`
first, stops at the first start from which it reproduces every row, and
moves an axis only to a value that reproduces more. An axis no row pins
keeps the value of that start. Every column below was reached from
`cyclone` except `RTI¹`, reached from `rti` (`--axis-table` names the
start of each), so a parenthesised value is in general Cyclone DDS
11.1.0's answer: `(declared-and-discriminator)` for `must-understand`,
for one, which `cyclone` holds since 11.1.0.

An axis is pinned when moving it alone to any other value loses a row
(`Fit::pinned` in `tools/interop-results/src/dialect_fit.rs`).
`union-framing` is the case where rows answer part of the question:
`nextint-members` writes what `specification` writes except the length
codes of a `@mutable` union's members under XCDR2 and, under XCDR1, the
length a union member's parameter declares where an `@optional` member's
role and a structure's member's part, which is `always-extended` alone.
So in `RTI¹`, `FD¹` and `FD²` the rows rule out `branches-from-zero` and
nothing else, and the column shows the value of its start in
parentheses, `(nextint-members)` of `cyclone` and `(specification)` of
`rti` in `RTI¹`. `Cyc¹` pins `nextint-members` since projector #12985:
the `values` rows of `evolution-union-unselected` separate it from
`specification`.

No recorded row of either ROS column carries a union, so `union-labels`
is unpinned there and shows what `cyclone` holds:
`(negative-unmatched-below-32)` while `cyclone` was Cyclone DDS 11.0.1,
`(sign-extended)` since it is 11.1.0. Started from `ros-fastrtps` or
`ros-cyclone` themselves, which hold `sign-extended` as well, the axis
stays unpinned (`tools/interop-results/tests/dialect_completeness.rs`,
`the_ros_columns_take_their_union_labels_from_the_seed`).

## The default is the specification, not a vendor

`Dialect::Specification` is ZeroDDS's default: the clause-by-clause
reading of XTypes 1.3. **No measured implementation produces it in
full.** That is the argument for it rather than against it — a dialect
is a deliberate choice to talk to one peer and to carry that peer's
departures while doing it, and the default should be what the
specifications say.

Consequence for a mixed fleet: talking to one peer with `--dialect` may
move you away from another. The table is what makes that visible before
it is a field problem.

## Beyond the octets: a union's branch ids in its TypeObject

One answer of a dialect is about the type's description and not about
its octets: `Dialect::union_branches_from_zero` for a `@final` or
`@appendable` union, `Dialect::mutable_union_branches_from_zero` for a
`@mutable` one. The specification's reading, and the default, gives a
union's discriminator member id 0 and its branches without `@id` 1 and on
(XTypes 1.3 §7.2.2.4.4.3, §7.3.1.2.1.1). A union whose branch ids
disagree is neither equivalent nor assignable (§7.6.3.4.2,
§7.2.4.4.4.5), so a type holding a union matches a peer only where both
number alike.

| Dialect | `@final`/`@appendable` | `@mutable` | Peer |
|---|---|---|---|
| `specification`, `cyclone`, `rti`, `fastdds` and the rest | from 1 | from 1 | the clause; Cyclone DDS 11.1.0 (read from its source at tag `11.1.0`); OpenDDS `master` after PR #5300 (read from its source, in no release) |
| `cyclone-11.0` | from 0 | from 1 | Cyclone DDS 11.0.x (`idlc` 11.0.1: `case 1: long whole; case 2: double fraction;` is `whole` 0 and `fraction` 1 in its COMPLETE object, `tests/interop-corpus/cyclone-type-objects.tsv` of matrix commit 6875a8ab317; measured on the Linux test host); 11.1.0 under `idlc -f legacy-union-member-ids` (`tests/interop-corpus/cyclone-11.0-type-objects.tsv`) |
| `ros-cyclone` | from 0 | from 1 | ROS 2 ships Cyclone DDS from `releases/11.0.x` |
| `opendds` | from 0 | from 0 | OpenDDS 3.34.0: `opendds_idl` numbers the branches from 0 in the TypeObject as on the wire (`union-framing` `branches-from-zero`) |

The `@mutable` column is the frame's numbering (`union-framing`): a
`@mutable` union's branches carry their member ids on the wire, and the
TypeObject takes the ids the samples carry. Cyclone DDS 11.1.0 numbers a
`@mutable` union from 1 with and without `-f legacy-union-member-ids`;
11.0.x refuses one.

`zerodds-idlc generate --dialect`, `zerodds-build`'s `Config::dialect` and
`zerodds_types::from_ast::TypeObjectForm::with_union_branches_from_zero` /
`with_mutable_union_branches_from_zero` form the TypeObjects in the
dialect's numbering; a branch with `@id` keeps it. No octet of a sample of
a `@final` or `@appendable` union changes: it carries no member id on the
wire. The runtime does not choose the numbering from `wire.rtps_dialect`
or `wire.codec_dialect`: the objects are formed where the type is
generated.

`cyclone` and `cyclone-11.0` part on three wire answers as well. The
framing of a `@mutable` union (`union-framing`): `cyclone` takes
`nextint-members`, `cyclone-11.0` the clause's, which 11.0.x, refusing
such a union, does not contradict. The
must-understand flag on the discriminator of a `@mutable` union
(§7.2.2.4.4.4.6): `cyclone` sets it and leaves an undeclared `@key`
member clear (`MustUnderstandPolicy::DeclaredAndDiscriminator`, read from
Cyclone's `dds_stream_write_mutable_uniBO` at tag `11.1.0`),
`cyclone-11.0` sets neither (`declared`). And the branch a negative case
label of a signed discriminator narrower than 32 bits selects: `cyclone`
writes it (`sign-extended`), `cyclone-11.0` writes no branch
(`negative-unmatched-below-32`, what Cyclone DDS 11.0.1 wrote; its rows
are kept in `crates/wire-probe/tests/fixtures/cyclone-11.0.1-union-labels.tsv`).
The Cyclone columns of the table below are the recording of Cyclone DDS
11.1.0 (`tests/interop-results/sources/vendor-corpus.tsv` since
`747342bb067`), whose `union-mutable` rows pin `declared-and-discriminator`
under XCDR1 and, since `cyclone` reproduces them there (projector arc 31,
#12915), under XCDR2.

A peer on Cyclone DDS 11.1.0 under `idlc -f legacy-union-member-ids`
numbers a union's branches as `cyclone-11.0` does and writes the octets
of `cyclone`: all 1380 cells of the matrix column
`cyclone-11.1-legacy-ids` (`zerodds-matrix` `5a5aeaaadd1`) are the octets
of the column `cyclone-11.1`, `--dialect cyclone` writes all 1380 and
`--dialect cyclone-11.0` 1344 — not the 24 rows of a negative case label
on a narrow signed discriminator, nor the 12 rows of `@mutable` unions
(projector #12951). No dialect gives that peer's octets and its
TypeObjects at once.

## Outside the dialect: `long double` and an absent TypeConsistencyEnforcement

Two settings adapt the wire to a peer and are not dialect axes, because
the dialect is the vendor's reading of the type and neither question is
answered by the vendor alone.

- **`wire.long_double_format`** (`binary128` | `x87`, env
  `ZERODDS_LONG_DOUBLE_FORMAT`). XTypes 1.3 §7.4.1.1.1 Table 31 makes
  FLOAT128 IEEE 754 binary128, as OpenDDS `master` (#5311) and Cyclone
  DDS 11.1.0 write it. OpenDDS up to 3.34 and Fast CDR on x86-64 copy the
  compiler's `long double`, the x87 80-bit extended value in octets 0 to 9
  and six filler octets; size and alignment are the same. The peer's CPU
  architecture decides the form and the stream does not show it, so it is
  a runtime setting for the whole process (`crates/wire/src/long_double.rs`)
  and not part of `wire.codec_dialect`. A TypeObject stays binary128.
  Under binary128 a received value that looks like x87 raises the event
  `sample.long_double.x87_suspected` once per process.
- **`xtypes.type_consistency_absent`** (`vendor` | `disallow` | `allow`)
  and **`xtypes.type_consistency_kind_encoding`** (`specification` |
  `opendds-legacy`). The first decides what a remote reader that sends no
  PID 0x0074 requests: by default what its participant's vendor reads the
  absence as, ALLOW_TYPE_COERCION for OpenDDS and for Cyclone DDS without
  bit 0x40 in the flags of its PID 0x8007, the clause's
  DISALLOW_TYPE_COERCION (§7.6.3.4.1) for every other. The second numbers
  `TypeConsistencyKind` in the local readers' PID 0x0074 (Annex D, or kind
  + 1 as OpenDDS before 3.35); a peer's value is read in the numbering its
  SPDP announcement names (PID 0xB005, bit 0x10). Both are discovery
  matters and read the peer's SPDP data, which a dialect never does
  (`crates/rtps/src/vendor_participant_flags.rs`;
  `docs/doc-map/interop-and-dialects.en.md` §6.1.6, §6.1.8).

## The table

Columns are system and encoding: `Cyc¹` is Cyclone under XCDR1, `Cyc²`
under XCDR2, and so on. `omni`, `TAO` and `Jac` are the three ORBs over
CORBA CDR, which is XCDR1; `ros-f` and `ros-c` are `rosidl` over Fast
RTPS and over Cyclone.

| Achse | Flag | Cyc¹ | Cyc² | RTI¹ | RTI² | FD¹ | FD² | ODDS¹ | ODDS² | OSPL¹ | omni | TAO | Jac | ros-f | ros-c |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `aggregate-delimiter` | `--aggregate-delimiter` | specification | specification | specification | specification | specification | specification | specification | specification | (specification) | (specification) | (specification) | (specification) | (specification) | (specification) |
| **`array-element-flattening`** | `(dialect only)` | (through-aliases-and-arrays) | through-aliases-and-arrays | (through-aliases-and-arrays) | (through-aliases-and-arrays) | (through-aliases-and-arrays) | through-aliases-and-arrays | (through-aliases-and-arrays) | stops-at-alias | (through-aliases-and-arrays) | (through-aliases-and-arrays) | (through-aliases-and-arrays) | (through-aliases-and-arrays) | (through-aliases-and-arrays) | (through-aliases-and-arrays) |
| **`collection-delimiters`** | `--collection-delimiters` | (specification) | specification | (never) | never | (specification) | enum-is-primitive | (specification) | specification | (specification) | (specification) | (specification) | (specification) | (specification) | (specification) |
| **`default-extensibility`** | `--default-extensibility` | (final) | final | (appendable) | appendable | (final) | appendable | (final) | appendable | (final) | (final) | (final) | (final) | (final) | (final) |
| `element-padding` | `--element-padding` | aligned | aligned | aligned | aligned | aligned | aligned | aligned | aligned | aligned | aligned | aligned | aligned | aligned | aligned |
| **`enclosing-scope-name`** | `(dialect only)` | (refused) | (refused) | admitted | admitted | (refused) | (refused) | (refused) | (refused) | (refused) | (refused) | (refused) | (refused) | (refused) | (refused) |
| **`enum-holder`** | `--enum-holder` | declared | declared | (declared) | (declared) | bit-bound-dropped | bit-bound-dropped | bit-bound-dropped | bit-bound-dropped | (declared) | (declared) | (declared) | (declared) | (declared) | (declared) |
| **`enumerator-value`** | `--enumerator-value` | declared | declared | declared | declared | declared | declared | ordinal | ordinal | (declared) | (declared) | (declared) | (declared) | (declared) | (declared) |
| **`fixed-digits`** | `--fixed-digits` | (declared) | (declared) | (declared) | (declared) | (declared) | (declared) | declared | declared | (declared) | declared | (declared) | value-precision | (declared) | (declared) |
| **`hashed-id-counter`** | `(compose option)` | advances | advances | skipped | skipped | advances | advances | skipped | skipped | (advances) | (advances) | (advances) | (advances) | (advances) | (advances) |
| **`hashid-name-spelling`** | `(dialect only)` | (stripped) | (stripped) | as-written | as-written | (stripped) | (stripped) | stripped | stripped | (stripped) | (stripped) | (stripped) | (stripped) | (stripped) | (stripped) |
| **`key-holder`** | `--key-holder` | (forced-final) | (forced-final) | (as-declared) | (forced-final) | (forced-final) | (forced-final) | (forced-final) | (forced-final) | (forced-final) | (forced-final) | (forced-final) | (forced-final) | (forced-final) | (forced-final) |
| **`key-holder-nesting`** | `--key-holder` | (recursive) | (recursive) | (keyless-nested-whole) | (recursive) | (recursive) | (recursive) | (recursive) | (recursive) | (recursive) | (recursive) | (recursive) | (recursive) | (recursive) | (recursive) |
| **`key-holder-order`** | `--key-holder-order` | (ascending-member-id) | (ascending-member-id) | (declaration) | (ascending-member-id) | (ascending-member-id) | (ascending-member-id) | (ascending-member-id) | (ascending-member-id) | (ascending-member-id) | (ascending-member-id) | (ascending-member-id) | (ascending-member-id) | (ascending-member-id) | (ascending-member-id) |
| **`length-codes`** | `--length-codes` | (compact) | compact | (reuse-nested-delimiter) | reuse-nested-delimiter | (compact) | short-where-it-fits | (compact) | sized-or-nextint | (compact) | (compact) | (compact) | (compact) | (compact) | (compact) |
| **`map-delimiter`** | `--map-delimiter` | (either-half) | (either-half) | (either-half) | (either-half) | (either-half) | value-only | (either-half) | either-half | (either-half) | (either-half) | (either-half) | (either-half) | (either-half) | (either-half) |
| **`map-entries`** | `--map-entries` | (declaration) | (declaration) | (declaration) | (declaration) | ascending-key | ascending-key | ascending-key | ascending-key | (declaration) | (declaration) | (declaration) | (declaration) | (declaration) | (declaration) |
| **`map-length`** | `--map-length` | (sequence-equivalent) | (sequence-equivalent) | (sequence-equivalent) | (sequence-equivalent) | (sequence-equivalent) | sequence-equivalent | (sequence-equivalent) | rule-15-omits | (sequence-equivalent) | (sequence-equivalent) | (sequence-equivalent) | (sequence-equivalent) | (sequence-equivalent) | (sequence-equivalent) |
| **`must-understand`** | `--pid-flags` | declared-and-discriminator | declared-and-discriminator | declared | declared | omitted | omitted | (declared-and-discriminator) | declared-and-key | (declared-and-discriminator) | (declared-and-discriminator) | (declared-and-discriminator) | (declared-and-discriminator) | (declared-and-discriminator) | (declared-and-discriminator) |
| **`pid-flags`** | `--pid-flags` | sentinel-must-understand | (sentinel-must-understand) | sentinel-must-understand | (sentinel-must-understand) | bare | (sentinel-must-understand) | impl-extension-members | (sentinel-must-understand) | (sentinel-must-understand) | (sentinel-must-understand) | (sentinel-must-understand) | (sentinel-must-understand) | (sentinel-must-understand) | (sentinel-must-understand) |
| **`pl-cdr1-headers`** | `--pl-cdr1-headers` | always-extended | (always-extended) | extended-for-constructed-in-large-samples | (always-extended) | short-true-length | (always-extended) | (specification) | (always-extended) | (always-extended) | (always-extended) | (always-extended) | (always-extended) | (always-extended) | (always-extended) |
| `sequence-element-delimiter` | `--sequence-element-delimiter` | never | never | never | never | never | never | never | never | never | never | never | never | never | never |
| **`short-pid-range`** | `--short-pid-range` | (up-to-reserved) | (up-to-reserved) | up-to-reserved | (up-to-reserved) | up-to-reserved | (up-to-reserved) | all-fourteen-bits | (up-to-reserved) | (up-to-reserved) | (up-to-reserved) | (up-to-reserved) | (up-to-reserved) | (up-to-reserved) | (up-to-reserved) |
| **`union-framing`** | `--union-framing` | nextint-members | nextint-members | (specification) | specification | (nextint-members) | (nextint-members) | branches-from-zero | branches-from-zero | (nextint-members) | (nextint-members) | (nextint-members) | (nextint-members) | (nextint-members) | (nextint-members) |
| `union-labels` | `--union-labels` | sign-extended | sign-extended | sign-extended | sign-extended | sign-extended | sign-extended | sign-extended | sign-extended | sign-extended | sign-extended | sign-extended | sign-extended | (sign-extended) | (sign-extended) |
| **`wchar-framing`** | `--wchar-framing` | fixed | fixed | fixed | fixed | fixed | fixed | fixed | fixed | (fixed) | giop-length-prefixed | giop-length-prefixed-member-only | giop-length-prefixed | fixed | fixed |
| **`wchar-width`** | `--wchar-width` | 2 | 2 | 4 | 2 | 2 | 2 | 2 | 2 | (2) | 2 | 4 | 2 | 4 | 2 |
| `wstring-code-units` | `--wstring-code-units` | utf16 | utf16 | utf16 | utf16 | utf16 | utf16 | utf16 | utf16 | (utf16) | utf16 | utf16 | utf16 | utf16 | utf16 |
| **`wstring-counts`** | `--wstring-length` | octets | octets | characters | octets | characters | characters | octets | octets | (octets) | octets | octets | octets | characters | characters |
| **`wstring-terminator`** | `--wstring-length` | unterminated | unterminated | terminated | unterminated | unterminated | unterminated | unterminated | unterminated | (unterminated) | unterminated | unterminated | unterminated | unterminated | unterminated |
| **`wstring-unit`** | `--wstring-units` | 2 | 2 | 4 | 2 | 2 | 2 | 2 | 2 | (2) | 2 | 4 | 2 | 4 | 4 |
| **`wstring-unit-order`** | `--wstring-units` | host-unswapped | host-unswapped | stream | stream | stream | stream | stream | stream | (host-unswapped) | byte-order-mark | stream | (stream) | host-unswapped | (host-unswapped) |

## Reading a row

`wstring-counts` is the clearest example of what this table is for. RTI
under XCDR1 and Fast DDS count **characters**; Cyclone, OpenDDS and RTI
under XCDR2 count **octets**. Both are defensible readings of the same
clause, and a `wstring` sent under the wrong one is a length field the
peer misreads. `--wstring-length` is the flag; the column says which
value each peer needs.

`hashed-id-counter` is the one axis with no probe flag: it is a
composition option (`ComposeOptions::hashed_id_advances_the_counter`),
because the member id is decided when the IDL is lowered and not when a
sample is written. Cyclone and Fast DDS advance the counter past a
hashed id; RTI and OpenDDS skip it.

`OSPL¹` is OpenSplice Community Edition 6.9, XCDR1 only — it has no
encoding version 2, so there is no `OSPL²` column. Every axis but one is
parenthesised: `idlpp` and `opensplice-idl.py` refuse the constructs
that would ask them a question — `wchar`, `wstring`, `@mutable`, `map`,
a narrow `@bit_bound`, an enumerator's `@value`, `fixed` — so no
recorded row pins a value and the column carries the specification's
answer instead of a guess. The one measured axis is `union-labels`:
OpenSplice's own rows put it beside Cyclone DDS 11.1.0, RTI, Fast DDS and
OpenDDS on `sign-extended`. 30 of its 191 recorded rows differ only in padding
content from what this project writes for the same sample — OpenSplice
leaves the alignment fill between members unwritten, and the measured
values are still in the row.

## What is not in here yet

- The ORB and ROS columns carry many unpinned axes, because their
  recorded rows do not reach length codes or key holders at all. That is
  a limit of what those rows ask, not a claim about those systems.
- HDDS has no column in this table (`tools/interop-results/src/axis_table.rs`,
  `COLUMNS`). `--dialects` has its two blocks: 163 recorded rows under
  each encoding version, all reproduced (projector arc 31). See projector #10372 for what is measured about it.
