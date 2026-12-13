# union-discriminator-short

**Construct** — `union` over `short`

A signed two-byte discriminator, negative label selected, the other at the positive limit. The union is a member rather than the top-level type so that the padding between the discriminator and the selected member, and between the union and what follows it, are both on the wire.

## What Cyclone DDS 11.0.x does with the narrow signed discriminator

Measured on the Linux test host over `plain-cdr1/le`, from a fill that is
byte-identical for both C vendors — `sample.picked._u.whole = -1234567;`
followed by `sample.picked._d = -12345;` — and from the recorded tree:

```text
union-discriminator-short   cyclone 11.0.1  c7cf0000 ffffffff
                            cyclone 11.1.0  c7cf0000 7929edff ffffffff
                            RTI             c7cf0000 7929edff ffffffff
                            Fast DDS        c7cf0000 7929edff ffffffff
                            ZD-Rust         c7cf0000 7929edff ffffffff
```

Cyclone DDS 11.0.1 writes the discriminator and then the member *after* the
union. The selected branch is not on the wire, so a reader takes `tail` for
`whole`. Cyclone DDS 11.1.0 writes the branch, as RTI and Fast DDS do
(`tests/interop-results/sources/vendor-corpus.tsv` since `747342bb067`;
the 11.0.1 rows are kept in
`crates/wire-probe/tests/fixtures/cyclone-11.0.1-union-labels.tsv`).

It is the label's width and sign together, not either alone. The same sweep,
Cyclone DDS 11.0.1:

| case | discriminator | label | Cyclone 11.0.1 |
|---|---|---|---|
| `union-discriminator-int8` | `int8` | `-13` | branch dropped |
| `union-discriminator-short` | `short` | `-12345` | branch dropped |
| `union-discriminator-long` | `long` | `-1234567` | agrees, byte for byte |
| `union-discriminator-octet` | `octet` | `171` | agrees, byte for byte |

A negative label on a 32-bit discriminator matches and an unsigned narrow one
matches; a negative label on a discriminator narrower than 32 bits does not.
`f3` read as 243 is not `-13` and `cfc7` read as 53191 is not `-12345`.

## The setting that reproduces it

`--union-labels negative-unmatched-below-32`, which is
`UnionLabelMatch::NegativeLabelUnmatchedBelow32` in
`crates/ast-layout/src/key.rs`. Under it all three columns wrote Cyclone
11.0.1's octets (measured before arc 30, when `--dialect cyclone` carried
the rule and the three-column gate's `cyclone` column reached it):

```text
--encoding xcdr1 --endian le --dialect cyclone
                            ZD-Rust  c7cf0000 ffffffff
                            ZD-C     c7cf0000 ffffffff
                            ZD-Py    c7cf0000 ffffffff
```

**`--dialect cyclone-11.0` selects it**, because it is what Cyclone DDS
11.0.x puts on the wire and a dialect name is a promise that naming the
product reaches the product. The rule does take the selected branch off the
wire, which is exactly what a peer talking to Cyclone 11.0.x has to expect.
`--dialect cyclone` is Cyclone DDS 11.1.0, which writes the branch, and
selects the clause since arc 30. `Dialect::Cyclone` was `Dialect::default`
when the rule moved into it, so this became what this project wrote when
nobody named a dialect — and that is what moved the default to
`Dialect::Specification`, which matches the label. The `Probe status` rows
below are the clause's and carry the branch; `--dialect cyclone-11.0` is
what drops it.
`crates/wire-probe/tests/union_label_match.rs` is the
measurement, including the half with a `default:` —
`combined-everything`, where the branch that goes out is the union's own
storage read through the `default:` member.

## Probe status

| run | `wireprobe-zerodds` |
|---|---|
| `--encoding xcdr2 --endian le` | 16 bytes — `08000000c7cf00007929edffffffffff` |
| `--encoding xcdr2 --endian be` | 16 bytes — `00000008cfc70000ffed2979ffffffff` |
| `--encoding xcdr1 --endian le` | 12 bytes — `c7cf00007929edffffffffff` |
| `--encoding xcdr1 --endian be` | 12 bytes — `cfc70000ffed2979ffffffff` |

The bytes are what the Rust probe produces today, recorded so that this
case is known to have been run and not merely written. They are not a
reference: the reference is the foreign implementation's own output, which
the suite compares against.
