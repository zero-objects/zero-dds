#!/usr/bin/env python3
r"""Write tests/interop-corpus/cyclone-type-objects.tsv from a zerodds-matrix commit.

CycloneDDS's `idlc` compiles every corpus case in the matrix
(`cyclone/<encoding>/<case>/src/values/gen.c`), and each topic descriptor it
emits carries the type's `TypeInformation` and `TypeMapping` (DDS-XTypes 1.3
7.6.3.2.1 and 7.6.3.2.2) as C byte arrays, `TYPE_INFO_CDR_<T>` and
`TYPE_MAP_CDR_<T>`: the serialized MINIMAL and COMPLETE TypeObjects of the
type and of every type it depends on, each keyed by its TypeIdentifier. They
are Cyclone's own wire form of the case's type, the TypeObjects it sends in a
TypeLookup reply, and the oracle `crates/types/tests/type_object_bridge.rs`
holds this project's TypeObjects to.

The arrays are the same in the four encoding directories of a case; the
script reads `xcdr2-le`. A row per TypeObject of the topic type's mapping:

- `equivalence`: `minimal` or `complete`;
- `role`: `topic` for the topic type's own object (the first identifier of
  that kind in its `TypeInformation`), `dependency` otherwise;
- `hash`: the 14 octets of the TypeIdentifier (`EK_MINIMAL` 0xf1,
  `EK_COMPLETE` 0xf2), which the script checks is `MD5(octets)[0:14]`;
  for a `TI_STRONGLY_CONNECTED_COMPONENT` identifier the 14 octets of its
  `sc_component_id`, the hash of the whole component;
- `component`: empty for a hash identifier; `<scc_index>/<scc_length>` for a
  `TI_STRONGLY_CONNECTED_COMPONENT` identifier (0xb0, XTypes 1.3 7.3.4.9.2);
- `octets`: the serialized TypeObject, `DHEADER` included, for the
  `complete` rows and for every row of a component; the `minimal` rows of a
  hash identifier carry the hash only.

A case whose topic type is in a component has one more row, `equivalence`
`typeinformation`, `role` `topic`, `hash` and `component` empty: its octets
are `TYPE_INFO_CDR_<type>`, the topic type's TypeInformation (XTypes 1.3
7.6.3.2.1) as `idlc` writes it, XCDR2 little endian without an encapsulation
header. `crates/types/tests/type_object_bridge.rs` holds the TypeInformation
the runtime announces for a recursive type to it.

`idlc` 11.1.0 maps a recursive type under `TI_STRONGLY_CONNECTED_COMPONENT`
identifiers (`idlc` 11.0.1 wrote no TypeInformation for it). Their hash is
the component's, not one object's MD5. The script checks it the way `idlc`
computes it (`get_scc_type_hash`,
`src/tools/idlc/libidl/src/descriptor_type_meta.c` of Cyclone DDS 11.1.0):
MD5 over the member count as a `UInt32` and the members' TypeObjects in
`scc_index` order, each on a four-octet boundary, every reference to the
component carrying hash zero (7.3.4.9.2 step 4b.i); the first 14 octets. No `DHEADER` precedes the
count, where XTypes 1.3 7.4.3.5.3 rule (12) puts one before a sequence of
`TypeObject` (step 4d: "the XCDR serialization for sequences with encoding
version 2").

A case enters only when its IDL and top-level type are the corpus case's
(as in `generate.py`) and Cyclone emitted a mapping for the type; the header
names the cases left out and why.

`--column` names the matrix column read (default `cyclone-11.1`), `--dialect` the
ZeroDDS dialect the file is held to (default `cyclone`), written as the
`# dialect:` header line that `crates/types/tests/type_object_bridge.rs`
reads: `cyclone` for `idlc` 11.1.0, `cyclone-11.0` for `idlc` 11.0.x and for
11.1.0 under `-f legacy-union-member-ids` (the two part on the member ids of
a union's branches, XTypes 1.3 7.3.1.2.1.1).

    tools/expected-bytes/type_objects.py --matrix matrix --check
    tools/expected-bytes/type_objects.py --matrix matrix --column cyclone-11.1-legacy-ids \
        --dialect cyclone-11.0 --out tests/interop-corpus/cyclone-11.0-type-objects.tsv --check

The file of matrix commit 6875a8ab317 is `idlc` 11.0.1's, from the column
`cyclone`:

    tools/expected-bytes/type_objects.py --matrix matrix --column cyclone \
        --rev 6875a8ab31743e37400fdb95ebb9b60bf8c9ce37 --dialect cyclone-11.0 --check

Regenerating with Cyclone DDS 11.1.0 (Linux host with /opt/cyclone-11.1.0, the
matrix checked out as `matrix/` of a zerodds checkout, `cargo build --release
-p zerodds-wire-probe` done; the matrix's `gen-cyclone.sh` takes the column
name, the toolchain variable and its default directory from the environment):

    cd matrix && ./gen-cases.sh
    CYCLONE_COLUMN=cyclone-11.1 CYCLONE_COLUMN_VAR=CYCLONE_111_HOME \
        CYCLONE_COLUMN_DIR=/opt/cyclone-11.1.0 ./gen-cyclone.sh
    ./run.sh cyclone-11.1/xcdr2-le
    # legacy numbering: an idlc that always passes the flag
    mkdir -p /opt/cyclone-11.1.0-legacy-ids/bin
    ln -sfn /opt/cyclone-11.1.0/include /opt/cyclone-11.1.0-legacy-ids/include
    ln -sfn /opt/cyclone-11.1.0/lib /opt/cyclone-11.1.0-legacy-ids/lib
    printf '#!/bin/sh\nexec /opt/cyclone-11.1.0/bin/idlc -f legacy-union-member-ids "$@"\n' \
        > /opt/cyclone-11.1.0-legacy-ids/bin/idlc
    chmod +x /opt/cyclone-11.1.0-legacy-ids/bin/idlc
    CYCLONE_COLUMN=cyclone-11.1-legacy-ids CYCLONE_COLUMN_VAR=CYCLONE_111_LEGACY_HOME \
        CYCLONE_COLUMN_DIR=/opt/cyclone-11.1.0-legacy-ids ./gen-cyclone.sh
    ./run.sh cyclone-11.1-legacy-ids/xcdr2-le
    git add cyclone-11.1 cyclone-11.1-legacy-ids && git commit -m "cyclone 11.1.0 columns"
    git add -A cases && git commit -m "cases from the corpus"
    cd ..
    tools/expected-bytes/type_objects.py --matrix matrix --column cyclone-11.1 --dialect cyclone
    tools/expected-bytes/type_objects.py --matrix matrix --column cyclone-11.1-legacy-ids \
        --dialect cyclone-11.0 --out tests/interop-corpus/cyclone-11.0-type-objects.tsv
"""
import collections
import hashlib
import re
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from generate import matrix_arguments, read_blobs, tree  # noqa: E402

ENCODING_DIR = "xcdr2-le"


def arrays(source):
    """The `TYPE_INFO_CDR_*` and `TYPE_MAP_CDR_*` initialisers of a gen.c."""
    out = {}
    for match in re.finditer(
            r"#define\s+(TYPE_(?:INFO|MAP)_CDR_\w+)\s+\(const unsigned char \[\]\)\{(.*?)\}",
            source, re.S):
        out[match[1]] = bytes(int(x, 16) for x in re.findall(r"0x([0-9a-fA-F]{2})", match[2]))
    return out


TI_STRONGLY_CONNECTED_COMPONENT = 0xB0
# The DHEADER of an `@appendable` `StronglyConnectedComponentId`: the
# `TypeObjectHashId` (discriminator, 14 octets), a padding octet and the two
# `long`s.
SCC_ID_DHEADER = 24


def component_tail(kind, digest, index, length):
    """The octets of a `StronglyConnectedComponentId` from its `DHEADER` on,
    which is where it starts four-aligned whatever precedes the 0xb0."""
    return (struct.pack("<I", SCC_ID_DHEADER) + bytes([kind]) + digest + b"\0"
            + struct.pack("<ii", length, index))


def identifier(data, offset):
    """One TypeIdentifier of a mapping at `offset`: (kind, digest, component,
    offset after it). `kind` is `EK_MINIMAL` 0xf1 or `EK_COMPLETE` 0xf2, for a
    component identifier the kind of its `TypeObjectHashId`; `component` is
    None for a hash identifier and (scc_index, scc_length) for a
    `TI_STRONGLY_CONNECTED_COMPONENT` one."""
    discriminator = data[offset]
    if discriminator in (0xF1, 0xF2):
        return discriminator, data[offset + 1:offset + 15], None, offset + 15
    if discriminator != TI_STRONGLY_CONNECTED_COMPONENT:
        raise SystemExit(f"type_objects.py: TypeIdentifier {discriminator:#x} at {offset}")
    offset = (offset + 1 + 3) & ~3
    if struct.unpack_from("<I", data, offset)[0] != SCC_ID_DHEADER:
        raise SystemExit(f"type_objects.py: a component identifier at {offset} is not 24 octets")
    kind = data[offset + 4]
    if kind not in (0xF1, 0xF2):
        raise SystemExit(f"type_objects.py: a component identifier of kind {kind:#x}")
    digest = data[offset + 5:offset + 19]
    length, index = struct.unpack_from("<ii", data, offset + 20)
    return kind, digest, (index, length), offset + 4 + SCC_ID_DHEADER


def pairs(data, offset):
    """One `TypeIdentifierTypeObjectPairSeq` (XCDR2 little endian) at
    `offset`: its pairs as (kind, hash, component, octets) and the offset
    after it. A pair is the TypeIdentifier and the TypeObject, whose
    `DHEADER` is 4-aligned. A hash identifier's object is checked against
    it here, a component's in `check_components`."""
    length = struct.unpack_from("<I", data, offset)[0]
    offset += 4
    end = offset + length
    count = struct.unpack_from("<I", data, offset)[0]
    offset += 4
    out = []
    for _ in range(count):
        kind, digest, component, offset = identifier(data, offset)
        offset = (offset + 3) & ~3
        size = struct.unpack_from("<I", data, offset)[0]
        octets = data[offset:offset + 4 + size]
        offset += 4 + size
        if component is None and hashlib.md5(octets).digest()[:14] != digest:
            raise SystemExit("type_objects.py: a TypeObject whose MD5 is not its identifier")
        out.append((kind, digest, component, octets))
    if offset > end:
        raise SystemExit("type_objects.py: a pair runs past its sequence")
    return out, (end + 3) & ~3


def with_hash_zero(octets, kind, digest):
    """`octets` with every reference to the component `digest` carrying hash
    zero, as XTypes 1.3 7.3.4.9.2 step 4b.i builds the objects the hash is
    taken over, and the number of references."""
    out = bytearray(octets)
    pattern = struct.pack("<I", SCC_ID_DHEADER) + bytes([kind]) + digest
    found = 0
    at = out.find(pattern)
    while at >= 0:
        if at % 4 or TI_STRONGLY_CONNECTED_COMPONENT not in out[max(at - 4, 0):at]:
            raise SystemExit(f"type_objects.py: the component hash at {at} is not in an "
                             "identifier")
        out[at + 5:at + 19] = bytes(14)
        found += 1
        at = out.find(pattern, at + 1)
    return bytes(out), found


def check_components(objects):
    """Every component among `objects` (one kind): its members are numbered
    1 to `scc_length`, once each, and its hash is what `idlc` 11.1.0's
    `get_scc_type_hash` computes over them (the module docstring)."""
    components = collections.defaultdict(dict)
    for kind, digest, component, octets in objects:
        if component is not None:
            index, length = component
            components[(kind, digest, length)][index] = octets
    for (kind, digest, length), members in components.items():
        if sorted(members) != list(range(1, length + 1)):
            raise SystemExit(f"type_objects.py: component {digest.hex()} holds the indices "
                             f"{sorted(members)} of {length}")
        stream = bytearray(struct.pack("<I", length))
        references = 0
        for index in range(1, length + 1):
            octets, found = with_hash_zero(members[index], kind, digest)
            references += found
            stream += bytes(-len(stream) % 4) + octets
        if references == 0 or hashlib.md5(stream).digest()[:14] != digest:
            raise SystemExit(f"type_objects.py: component {digest.hex()} is not the hash of its "
                             "members")


def extra_arguments(parser):
    parser.add_argument("--column", default="cyclone-11.1",
                        help="the matrix column whose gen.c files are read "
                             "(default cyclone-11.1)")
    parser.add_argument("--dialect", default="cyclone",
                        help="the ZeroDDS dialect the file is held to, written as its "
                             "`# dialect:` line (default cyclone)")


def main():
    args, out_path, commit, when = matrix_arguments(
        __doc__.split("\n\n")[0], "cyclone-type-objects.tsv", extra_arguments)
    column = args.column
    blobs = tree(args.matrix, commit, ["cases", f"{column}/{ENCODING_DIR}"])
    corpus = sorted(p.name for p in args.corpus.iterdir() if (p / "type.idl").is_file())
    wanted = {}
    for case in corpus:
        for name in ("type.idl", "type"):
            entry = blobs.get(f"cases/{case}/{name}")
            if entry:
                wanted[(case, name)] = entry[0]
        entry = blobs.get(f"{column}/{ENCODING_DIR}/{case}/src/values/gen.c")
        if entry:
            wanted[(case, "gen.c")] = entry[0]
    texts = read_blobs(args.matrix, wanted.values())

    rows = []
    excluded = collections.defaultdict(list)
    for case in corpus:
        here = args.corpus / case
        idl = wanted.get((case, "type.idl"))
        top = wanted.get((case, "type"))
        if idl is None or top is None:
            excluded["not in the matrix"].append(case)
            continue
        type_name = (here / "type").read_text().strip()
        if (texts[idl].decode() != (here / "type.idl").read_text()
                or texts[top].decode().strip() != type_name):
            excluded["differs from the corpus"].append(case)
            continue
        gen = wanted.get((case, "gen.c"))
        if gen is None:
            excluded["idlc wrote no gen.c"].append(case)
            continue
        found = arrays(texts[gen].decode())
        symbol = type_name.strip(":").replace("::", "_")
        mapping = found.get("TYPE_MAP_CDR_" + symbol)
        information = found.get("TYPE_INFO_CDR_" + symbol)
        if mapping is None or information is None:
            excluded["idlc wrote no TypeInformation for the type"].append(case)
            continue
        minimal, offset = pairs(mapping, 0)
        complete, _ = pairs(mapping, offset)
        check_components(minimal)
        check_components(complete)

        def serialized(kind, digest, component):
            # How the identifier stands in a TypeInformation: a hash
            # identifier whole, a component identifier from its DHEADER on.
            if component is None:
                return bytes([kind]) + digest
            return component_tail(kind, digest, *component)

        def topic(objects):
            # The topic type's identifier comes before its dependencies'
            # in its TypeInformation.
            found_at = [(information.find(serialized(kind, digest, component)), digest, component)
                        for kind, digest, component, _ in objects]
            return min((at, digest, component) for at, digest, component in found_at
                       if at >= 0)[1:]

        tops = {topic(minimal), topic(complete)}
        seen = set()
        for kind, digest, component, octets in minimal + complete:
            if (digest, component) in seen:
                continue
            seen.add((digest, component))
            equivalence = "minimal" if kind == 0xF1 else "complete"
            carries_octets = equivalence == "complete" or component is not None
            rows.append((case, equivalence,
                         "topic" if (digest, component) in tops else "dependency",
                         digest.hex(), "" if component is None else "%d/%d" % component,
                         octets.hex() if carries_octets else ""))
        if any(component is not None for _, component in tops):
            rows.append((case, "typeinformation", "topic", "", "", information.hex()))

    cases = len({row[0] for row in rows})
    objects = sum(1 for row in rows if row[1] != "typeinformation")
    lines = [
        "# The TypeObjects CycloneDDS writes for the types of the interop corpus.",
        "# Generated by tools/expected-bytes/type_objects.py; do not edit by hand.",
        f"# matrix-commit: {commit} ({when})",
        f"# dialect: {args.dialect}",
        f"# source: TYPE_MAP_CDR_<type> and TYPE_INFO_CDR_<type> of {column}/{ENCODING_DIR}/<case>/"
        "src/values/gen.c (idlc of CycloneDDS, the version in the matrix's PROVENANCE).",
        "# hash: MD5 of the octets, first 14, checked; octets: the serialized TypeObject with its",
        "#   DHEADER, complete rows only.",
        "# component: <scc_index>/<scc_length> of a TI_STRONGLY_CONNECTED_COMPONENT identifier",
        "#   (XTypes 1.3 7.3.4.9.2); hash is then the component's, checked as idlc computes it",
        "#   (MD5 of the UInt32 member count and the members' octets, references to the component",
        "#   with hash zero, no DHEADER before the count), and every row of it carries octets.",
        "# typeinformation: for a topic type in a component, TYPE_INFO_CDR_<type> (XTypes 1.3",
        "#   7.6.3.2.1, XCDR2 little endian), hash and component empty.",
        f"# cases: {cases} of {len(corpus)} corpus cases;"
        + "".join(f" {len(v)} {k};" for k, v in sorted(excluded.items())),
    ]
    for reason, names in sorted(excluded.items()):
        lines.append(f"# excluded ({reason}): {' '.join(names)}")
    lines.append("case\tequivalence\trole\thash\tcomponent\toctets")
    lines.extend("\t".join(row) for row in rows)
    text = "\n".join(lines) + "\n"

    if args.check:
        current = out_path.read_text() if out_path.is_file() else ""
        if current != text:
            print(f"{out_path}: not what matrix {commit[:11]} gives; rerun without --check",
                  file=sys.stderr)
            return 1
        print(f"{out_path}: matrix {commit[:11]}, {len(rows)} rows, {objects} TypeObjects")
        return 0
    out_path.write_text(text)
    print(f"{out_path}: {len(rows)} rows, {objects} TypeObjects, {cases} cases")
    return 0


if __name__ == "__main__":
    sys.exit(main())
