#!/bin/bash
# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 ZeroDDS Contributors
#
# wireprobe-batch with a fill that refuses the whole chunk for one case's
# sake (projector #12408), without any vendor toolchain: `idlc`, the C
# compiler and `wireprobe-fill` are stand-ins that do what the batch needs
# of them and nothing else.
#
# `wireprobe-fill` plans the layout of the whole `gen.idl` it is given.
# The stand-in refuses every type of a file that holds the case `poison`,
# as the real one refused every case of a chunk that held
# `recursive-array`; and it refuses the case `selfish` wherever it is, as
# a fill with no form for a construct does. Expected: the two cases next
# to them write, `poison` and `selfish` are refused with their own text,
# the batch is built twice and no case is retried alone.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../.." && pwd)"
work=$(mktemp -d)
trap 'rm -rf "${work:?}"' EXIT
fail() { echo "wireprobe-batch fill regression: $*" >&2; [ -f "$work/log" ] && cat "$work/log" >&2; exit 1; }

mkdir -p "$work/bin" "$work/cyclone/bin" "$work/corpus" "$work/logs"
for name in aaa bbb poison selfish; do
    mkdir -p "$work/corpus/$name"
    printf 'struct Sample { long x; };\n' > "$work/corpus/$name/type.idl"
    printf 'Sample\n' > "$work/corpus/$name/type"
    printf '{"x": 1}\n' > "$work/corpus/$name/values.json"
done
printf '// POISON\n' >> "$work/corpus/poison/type.idl"
printf '// SELFISH\n' >> "$work/corpus/selfish/type.idl"

cat > "$work/bin/wireprobe-fill" <<'EOF'
#!/bin/bash
idl="" type="" out="" print=0
while [ $# -gt 0 ]; do
    case "$1" in
        --idl) idl="$2"; shift 2 ;;
        --type) type="$2"; shift 2 ;;
        --out) out="$2"; shift 2 ;;
        --values|--vendor) shift 2 ;;
        --print-c-name) print=1; shift ;;
        *) shift ;;
    esac
done
if grep -q POISON "$idl"; then
    echo "$idl: the layout could not be planned: error [IDL0014] at 10..20: a cycle nothing ends" >&2
    exit 1
fi
module="${type%%::*}"
if awk -v m="module $module {" '$0 == m { inside = 1; next } /^};$/ { inside = 0 } inside && /SELFISH/ { found = 1 } END { exit !found }' "$idl"; then
    echo "wireprobe-fill: $type.x: no form for this construct" >&2
    exit 1
fi
if [ "$print" = 1 ]; then
    printf '%s\n' "${type//::/_}"
else
    printf '/* fill */\n' > "$out"
fi
EOF
cat > "$work/cyclone/bin/idlc" <<'EOF'
#!/bin/bash
: > gen.h
: > gen.c
EOF
# The compiler builds a program that prints, per case the driver calls,
# the four rows the real one prints.
cat > "$work/bin/gcc" <<'EOF'
#!/bin/bash
names=$(grep -o 'zd_emit("[^"]*"' driver.c | sed 's/^zd_emit("//; s/"$//' | tr '\n' ' ')
cat > probe <<EOS
#!/bin/bash
for n in $names; do for v in xcdr1 xcdr2; do for o in le be; do
    printf '%s\t%s\t%s\t0102\n' "\$n" "\$v" "\$o"
done; done; done
EOS
chmod +x probe
EOF
chmod +x "$work/bin/wireprobe-fill" "$work/cyclone/bin/idlc" "$work/bin/gcc"

PATH="$work/bin:$PATH" CYCLONE_HOME="$work/cyclone" WIREPROBE_FILL="$work/bin/wireprobe-fill" \
    TOOL_LOGS="$work/logs" WIREPROBE_CACHE="$work/cache" \
    bash "$here/wireprobe-batch" --vendor cyclone --corpus "$work/corpus" "$work/out.tsv" \
    2> "$work/log" || fail "the batch exited $?"

for name in aaa bbb; do
    [ "$(awk -F'\t' -v c="$name" '$1 == c && $4 == "wrote" && $5 == "0102"' "$work/out.tsv" | wc -l)" -eq 4 ] \
        || fail "$name is not written in all four combinations"
done
[ "$(awk -F'\t' '$1 == "poison" && $4 == "refused"' "$work/out.tsv" | wc -l)" -eq 4 ] \
    || fail "poison is not refused"
awk -F'\t' '$1 == "poison" { print $5 }' "$work/out.tsv" | grep -q '^the layout could not be planned' \
    || fail "poison does not carry the fill's own text"
grep -qF "$work" "$work/out.tsv" && fail "a reason names the run's temporary directory"
[ "$(awk -F'\t' '$1 == "selfish" && $4 == "refused" && $5 ~ /no form for this construct/' "$work/out.tsv" | wc -l)" -eq 4 ] \
    || fail "selfish is not refused with its own text"
line="$(grep -E '^wireprobe-batch: cyclone: [0-9]+ batch build' "$work/log")" \
    || fail "no accounting line"
[ "$line" = "wireprobe-batch: cyclone: 2 batch build(s) + 0 per-case retries for 16 cells, 8 carrying bytes" ] \
    || fail "accounting: $line"
[ "$(python3 "$root/tools/interop-results/verify_record.py" --batch-count "$work/log")" = 2 ] \
    || fail "verify_record.py does not read the accounting line as 2"
echo "wireprobe-batch fill regression: ok"
