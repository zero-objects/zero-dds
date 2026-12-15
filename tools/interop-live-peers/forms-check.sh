#!/bin/bash
# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 ZeroDDS Contributors
#
# forms-check.sh — live runs against Cyclone DDS 11.1.0 that matrix.sh does
# not have, by section; same layout of logs ($LIVE_PEERS_OUT/logs/<section>/
# <label>/, pair.sh), so `table.py <logs> <section>` reads them.
#
#   forms-check.sh build              cyclone-endpoints (the other peers:
#                                     matrix.sh build zerodds zgh88 cyi, and
#                                     cargo build -p zerodds-foreign-typeobject-probe,
#                                     cargo build -p zerodds-dcps --example history_announcement)
#   forms-check.sh run <section...>   gh88idl sccconf ti gh87
#
# Sections:
#
#   gh88idl  the types of GitHub #88 from their IDL (zerodds_test_main
#            --type-object-form configured, ZERODDS_CODEC_DIALECT=cyclone
#            alone) against the idlc peer of the same IDL, both directions,
#            and with an absent TCE read as `disallow`.
#   sccconf  the recursive corpus types with the forms of the component
#            hash taken from the configuration (--type-object-form
#            configured): ZERODDS_CODEC_DIALECT=cyclone alone, and the same
#            with ZERODDS_COMPONENT_HASH=dheader and
#            ZERODDS_COMPONENT_DEPENDENTS=component (the specification's
#            forms), both directions.
#   ti       the TypeInformation of gh88-union-struct-branches (a union with
#            two structure branches): the ZeroDDS decoder
#            (zerodds-foreign-typeobject-probe: decodes the announced
#            TypeInformation, fetches the TypeObjects over TypeLookup,
#            decodes the samples) against the idlc peer and against
#            gh88_peer; Cyclone's decoder (cyclone-endpoints listen --types)
#            against gh88_peer, zerodds_test_main and the idlc peer; and
#            per run deser.txt: every PID_TYPE_INFORMATION of the capture
#            decoded by `cyclone-endpoints deser`.
#   gh87     HISTORY, RELIABILITY and RESOURCE_LIMITS of the endpoints of the example history_announcement
#            as Cyclone holds them: cyclone-endpoints listen (libddsc of
#            CYCLONE_HOME), gh87_endpoint_history.py (the Python binding
#            $INTEROP_PYBIN finds) and `ddsls -a -j` of that binding ($DDSLS),
#            and per run history.txt: PID_HISTORY of every SEDP announcement
#            of the capture.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
. "$HERE/common.sh"

LOGS="$LIVE_PEERS_OUT/logs"
CASES="$HERE/cases"
CORPUS="$LIVE_ROOT/tests/interop-corpus"
SCC_CASES="recursive-mutual recursive-self-sequence recursive-union-branch"
SECS=16
ZENV="ZERODDS_OBSERVABILITY=stderr-json"
ZD="$HERE/zerodds.sh run"
Z88="$HERE/zerodds.sh run-gh88"
CE="$HERE/cyclone-endpoints.sh run"
PROBE="${ZERODDS_FOREIGN_PROBE:-$LIVE_TARGET/debug/zerodds-foreign-typeobject-probe}"
HIST="${ZERODDS_HISTORY_ANNOUNCEMENT:-$LIVE_TARGET/debug/examples/history_announcement}"
PYBIN="${INTEROP_PYBIN:-python3}"
DDSLS="${DDSLS:-ddsls}"
cy_home="${CYCLONE_HOME:-/opt/cyclone-11.1.0}"

cyi() { printf 'env CYCLONE_HOME=%s %s run %s' "$cy_home" "$HERE/cyclone-idl.sh" "$1"; }

dom=200
next_domain() { dom=$((dom + 1)); [ $dom -gt 230 ] && dom=201; }
band_free() {
    local base=$((7400 + 250 * dom))
    ! ss -uln | awk -v b="$base" -v h="$((base + 249))" \
        '{n=$5; sub(/.*:/,"",n); if (n+0>=b && n+0<=h) f=1} END {exit !f}'
}
failed=0 ran=0
# pair <section> <label> <secs> <pub-cmd> <sub-cmd> — @DOM@ is the domain.
pair() {
    next_domain
    local tries=0
    while ! band_free && [ $tries -lt 30 ]; do next_domain; tries=$((tries + 1)); done
    if "$HERE/pair.sh" "$LOGS/$1" "$2" "$3" "${4//@DOM@/$dom}" "${5//@DOM@/$dom}"; then
        ran=$((ran + 1))
    else
        echo "FAILED $1/$2"
        failed=$((failed + 1))
    fi
}

# deser <section> <label> — every TypeInformation of the capture through
# Cyclone's decoder.
deser() {
    local d="$LOGS/$1/$2" line hex
    python3 "$HERE/pcap_sedp_pid.py" "$d/cap.pcap" --topic test > "$d/typeinfo.txt" 2>&1
    : > "$d/deser.txt"
    while read -r line; do
        hex="${line##*0x0075=}"
        [ "$hex" = absent ] && continue
        echo "${line%% 0x0075=*}" >> "$d/deser.txt"
        $CE deser "$hex" >> "$d/deser.txt" 2>&1
        echo "exit $?" >> "$d/deser.txt"
    done < "$d/typeinfo.txt"
    cat "$d/deser.txt"
}

run_sections() {
    local section c g type zcase zenv short form
    mkdir -p "$LOGS"
    for section in "$@"; do
        echo "== $(date -u +%H:%M:%S) section $section"
        case $section in
        gh88idl)
            for c in union-enum union-struct-branches; do
                g=gh88-$c
                type="$(tr -d '[:space:]' < "$CASES/$g/type")"
                zcase="-t test -y $type --type-folder $CASES/$g --type-file type --data-folder $CASES/$g --data-file values -d @DOM@ -x 2 --type-object-form configured"
                zenv="env $ZENV ZERODDS_CODEC_DIALECT=cyclone"
                pair gh88idl "z2cyi-$c" $SECS "$zenv $ZD -P $zcase" "$(cyi "$g") sub -d @DOM@ -x 2 --secs $SECS"
                pair gh88idl "cyi-2z-$c" $SECS "$(cyi "$g") pub -d @DOM@ -x 2 --secs $((SECS - 1))" "$zenv $ZD -S $zcase"
                pair gh88idl "z2cyi-$c-disallow" $SECS "$zenv ZERODDS_TYPE_CONSISTENCY_ABSENT=disallow $ZD -P $zcase" \
                    "$(cyi "$g") sub -d @DOM@ -x 2 --secs $SECS"
            done ;;
        sccconf)
            for c in $SCC_CASES; do
                short=${c#recursive-}
                type="$(tr -d '[:space:]' < "$CORPUS/$c/type")"
                zcase="-t test -y $type --type-folder $CORPUS/$c --type-file type --data-folder $CORPUS/$c --data-file values -d @DOM@ -x 2 --type-object-form configured"
                for form in cyclone dheader; do
                    zenv="env $ZENV ZERODDS_CODEC_DIALECT=cyclone"
                    [ $form = dheader ] && zenv="$zenv ZERODDS_COMPONENT_HASH=dheader ZERODDS_COMPONENT_DEPENDENTS=component"
                    pair sccconf "z2cyi-$short-$form" $SECS "$zenv $ZD -P $zcase" "$(cyi "$c") sub -d @DOM@ -x 2 --secs $SECS"
                    pair sccconf "cyi-2z-$short-$form" $SECS "$(cyi "$c") pub -d @DOM@ -x 2 --secs $((SECS - 1))" "$zenv $ZD -S $zcase"
                done
            done ;;
        ti)
            g=gh88-union-struct-branches
            type="$(tr -d '[:space:]' < "$CASES/$g/type")"
            zcase="-t test -y $type --type-folder $CASES/$g --type-file type --data-folder $CASES/$g --data-file values -d @DOM@ -x 2 --type-object-form configured"
            zenv="env $ZENV ZERODDS_CODEC_DIALECT=cyclone"
            pair ti "cyi-2probe" $SECS "$(cyi "$g") pub -d @DOM@ -x 2 --secs $((SECS - 1))" \
                "$PROBE --domain @DOM@ --topic test --type-name $type --count 3 --timeout-s $((SECS - 3))"
            deser ti cyi-2probe
            pair ti "z88-2probe" $SECS "$zenv $Z88 pub -d @DOM@ -x 2 --secs $((SECS - 1)) --case union-struct-branches" \
                "$PROBE --domain @DOM@ --topic test --type-name $type --count 3 --timeout-s $((SECS - 3))"
            deser ti z88-2probe
            pair ti "z88-2ce" $SECS "$zenv $Z88 pub -d @DOM@ -x 2 --secs $((SECS - 1)) --case union-struct-branches" \
                "$CE listen -d @DOM@ -t test --secs $((SECS - 2)) --types"
            deser ti z88-2ce
            pair ti "zidl-2ce" $SECS "$zenv $ZD -P $zcase" "$CE listen -d @DOM@ -t test --secs $((SECS - 2)) --types"
            deser ti zidl-2ce
            pair ti "cyi-2ce" $SECS "$(cyi "$g") pub -d @DOM@ -x 2 --secs $((SECS - 1))" \
                "$CE listen -d @DOM@ -t test --secs $((SECS - 2)) --types"
            deser ti cyi-2ce ;;
        gh87)
            local s=20 l
            pair gh87 "z2ce" $s "$HIST @DOM@ 40" "$CE listen -d @DOM@ --secs $((s - 3))"
            pair gh87 "z2py" $s "$HIST @DOM@ 40" "$PYBIN $HERE/gh87_endpoint_history.py --domain @DOM@ --timeout $((s - 4))"
            # pair.sh ends 0 whatever its commands did; the script's verdict
            # is its exit code, kept in exit.txt.
            if ! grep -qx "sub exit 0" "$LOGS/gh87/z2py/exit.txt"; then
                echo "FAILED gh87/z2py: $(grep sub "$LOGS/gh87/z2py/exit.txt")"
                failed=$((failed + 1))
            fi
            pair gh87 "z2ddsls" $s "$HIST @DOM@ 40" "$DDSLS -i @DOM@ -a -j -r $((s - 4))"
            for l in z2ce z2py z2ddsls; do
                python3 "$HERE/pcap_sedp_pid.py" "$LOGS/gh87/$l/cap.pcap" --pid 0x0040 --pid 0x0041 --pid 0x001a \
                    > "$LOGS/gh87/$l/history.txt"
                cat "$LOGS/gh87/$l/history.txt"
            done ;;
        *) echo "unknown section $section" >&2; failed=$((failed + 1)) ;;
        esac
    done
    echo "== $(date -u +%H:%M:%S) done: $ran pairs ran, $failed failed"
    [ "$failed" -eq 0 ]
}

cmd="${1:-}"
[ $# -gt 0 ] && shift
case "$cmd" in
    build) "$HERE/cyclone-endpoints.sh" build ;;
    run) [ $# -gt 0 ] || { sed -n '5,/^set -uo/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//' >&2; exit 2; }
         run_sections "$@" ;;
    *) sed -n '5,/^set -uo/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//' >&2; exit 2 ;;
esac
