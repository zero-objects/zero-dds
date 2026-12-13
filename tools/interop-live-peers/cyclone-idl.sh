#!/bin/bash
# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 ZeroDDS Contributors
#
# cyclone-idl.sh — the Cyclone DDS peer for a type of the interop corpus,
# or of cases/ here, with the type support `idlc` of $CYCLONE_HOME generates
# for the case's type.idl (cyclone-idl/peer.c). Its topic descriptor carries
# `idlc`'s own TypeInformation and TypeObjects, which is what the
# measurements of a recursive type and of the type of GitHub #79 need
# (README.md, sections scc and gh79). A case is looked up in
# tests/interop-corpus/<case> first, then in cases/<case>.
#
#   cyclone-idl.sh build <case>          idlc, wireprobe-fill, wireprobe-dump, gcc
#   cyclone-idl.sh run <case> <args>     run the one built for <case>
#   cyclone-idl.sh path <case>           print its path
#
#   tools/interop-live-peers/cyclone-idl.sh build recursive-mutual
#   tools/interop-live-peers/cyclone-idl.sh run recursive-mutual sub -d 203 -x 2 --secs 16
#
# CYCLONE_HOME defaults to /opt/cyclone-11.1.0. The statements that fill the
# sample from tests/interop-corpus/<case>/values.json and print a received
# one as JSON come from the wire probe's generators, `wireprobe-fill` and
# `wireprobe-dump` (cargo build -p zerodds-wire-probe --bins); WIREPROBE_FILL
# and WIREPROBE_DUMP name them, default $CARGO_TARGET_DIR/debug/. dump.inc
# declares nested functions, so the compiler is gcc.
set -euo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

home="${CYCLONE_HOME:-/opt/cyclone-11.1.0}"
FILL="${WIREPROBE_FILL:-$LIVE_TARGET/debug/wireprobe-fill}"
DUMP="${WIREPROBE_DUMP:-$LIVE_TARGET/debug/wireprobe-dump}"
CORPUS="$LIVE_ROOT/tests/interop-corpus"

[ $# -ge 2 ] || { sed -n '5,/^set -euo/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//' >&2; exit 2; }
cmd=$1 case_name=$2
shift 2
B="$(live_build_dir cyclone-idl "$home")/$case_name"
bin="$B/peer"

build() {
    local dir="$CORPUS/$case_name" type_name c_name
    [ -f "$dir/type.idl" ] || dir="$LIVE_HERE/cases/$case_name"
    [ -f "$dir/type.idl" ] || live_die "no case $case_name in $CORPUS or $LIVE_HERE/cases"
    [ -x "$home/bin/idlc" ] || live_die "no idlc under CYCLONE_HOME=$home"
    [ -x "$FILL" ] && [ -x "$DUMP" ] || live_die "no $FILL or $DUMP; run: cargo build -p zerodds-wire-probe --bins"
    type_name="$(tr -d '[:space:]' < "$dir/type")"
    rm -rf "$B"
    mkdir -p "$B"
    live_step "$case_name ($type_name) against $home ($(ls "$home"/lib/libddsc.so.*.*.* 2>/dev/null | head -n 1 | sed 's,.*/,,'))"
    cp "$dir/type.idl" "$B/gen.idl"
    (cd "$B" && "$home/bin/idlc" gen.idl) > "$B/idlc.log" 2>&1 \
        || { tail -n 5 "$B/idlc.log" >&2; live_die "idlc failed, log $B/idlc.log"; }
    c_name="$("$FILL" --vendor cyclone --idl "$dir/type.idl" --type "$type_name" --print-c-name)"
    "$FILL" --vendor cyclone --idl "$dir/type.idl" --type "$type_name" \
        --values "$dir/values.json" --out "$B/fill.inc"
    "$DUMP" --vendor cyclone --idl "$dir/type.idl" --type "$type_name" --out "$B/dump.inc"
    cp "$LIVE_ROOT/tools/wireprobe/dumpjson.h" "$B/"
    sed -e "s/@TYPE@/$c_name/g" "$LIVE_HERE/cyclone-idl/peer.c" > "$B/peer.c"
    (cd "$B" && gcc -O1 -o peer peer.c gen.c -I. -I"$home/include" \
        -L"$home/lib" -lddsc -Wl,-rpath,"$home/lib") > "$B/cc.log" 2>&1 \
        || { tail -n 12 "$B/cc.log" >&2; live_die "gcc failed, log $B/cc.log"; }
    echo "$bin ($c_name)"
}

case "$cmd" in
    build) build ;;
    path) echo "$bin" ;;
    run)
        [ -x "$bin" ] || live_die "$bin is not built (CYCLONE_HOME=$home); run: $0 build $case_name"
        export LD_LIBRARY_PATH="$home/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
        exec "$bin" "$@" ;;
    *) sed -n '5,/^set -euo/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//' >&2; exit 2 ;;
esac
