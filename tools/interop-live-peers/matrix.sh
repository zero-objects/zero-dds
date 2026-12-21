#!/bin/bash
# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 ZeroDDS Contributors
#
# matrix.sh — the live measurements of README.md, by section.
#
#   matrix.sh build [peer...]      build the peers; default all nine
#   matrix.sh run <section...>     run sections; `all` for every one
#   matrix.sh table [section...]   one line per run (table.py)
#   matrix.sh check [section...]   the runs against expected.tsv (table.py --expect)
#
# Sections: tce tcerev tce34 tl ld ld2 pad smoke scc gh79 gh88. Logs:
# $LIVE_PEERS_OUT/logs/<section>/<label>/ (pair.sh); a section run again
# replaces the runs of the same label.
#
# Peers and their installations (defaults: the test host of Arc 30):
#
#   zerodds  ZERODDS_TEST_MAIN                    zerodds_test_main of this checkout
#   od34     OPENDDS_HOME         /opt/opendds         OpenDDS 3.34.0
#   odm      OPENDDS_MASTER_HOME  /opt/opendds-master  OpenDDS master (3.35.0-dev)
#   cy11     CYCLONE_HOME         /opt/cyclone-11.1.0  Cyclone DDS 11.1.0
#   cypr     CYCLONE_PR2517_HOME  /opt/cyclone-pr2517  Cyclone DDS PR #2517
#   fd363    FASTDDS_HOME         /opt/fastdds-3.6.3   Fast DDS 3.6.3, with
#            FASTDDSGEN           /opt/fastddsgen-4.3.1/scripts/fastddsgen
#   fd361    FASTDDS_361_HOME     /opt/fastdds         Fast DDS 3.6.1, with
#            FASTDDSGEN_361       /opt/fastddsgen/scripts/fastddsgen
#   cyi      CYCLONE_HOME         /opt/cyclone-11.1.0  Cyclone DDS 11.1.0 with idlc's
#            type support for the corpus cases of SCC_CASES and the cases of
#            GH79_CASE and GH88_CASES (cyclone-idl.sh)
#   zgh88    ZERODDS_GH88_PEER                    gh88_peer of this checkout, the
#            types of GitHub #88 with derive(DdsType) (zerodds.sh build-gh88)
#
# A pair whose peer is not built is not run: it is printed as SKIP with the
# installation it needed and listed in logs/skipped.txt. `run` ends with exit
# code 0 when every pair ran, 3 when a pair was skipped, 1 when pair.sh failed.
#
# Each pair takes a domain from 201 to 230 whose RTPS port band
# (DDSI-RTPS 2.5 §9.6.1.1) has no listener on the host, and runs 16 s.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
. "$HERE/common.sh"

od34_home="${OPENDDS_HOME:-/opt/opendds}"
odm_home="${OPENDDS_MASTER_HOME:-/opt/opendds-master}"
cy11_home="${CYCLONE_HOME:-/opt/cyclone-11.1.0}"
cypr_home="${CYCLONE_PR2517_HOME:-/opt/cyclone-pr2517}"
fd363_home="${FASTDDS_HOME:-/opt/fastdds-3.6.3}"
fd363_gen="${FASTDDSGEN:-/opt/fastddsgen-4.3.1/scripts/fastddsgen}"
fd361_home="${FASTDDS_361_HOME:-/opt/fastdds}"
fd361_gen="${FASTDDSGEN_361:-/opt/fastddsgen/scripts/fastddsgen}"
ALL_PEERS="zerodds od34 odm cy11 cypr fd363 fd361 cyi zgh88"
ALL_SECTIONS="tce tcerev tce34 tl ld ld2 pad smoke scc gh79 gh88"
LOGS="$LIVE_PEERS_OUT/logs"
DATA="$HERE/data"
CORPUS="$LIVE_ROOT/tests/interop-corpus"
# The recursive corpus cases of section scc: a component of two structures,
# of one structure, and of a union and a structure.
SCC_CASES="recursive-mutual recursive-self-sequence recursive-union-branch"
# The type of GitHub #79 (cases/): a @topic @final structure with a @key
# string and two @final @nested member types.
GH79_CASE="gh79-nested-key"
# The types of GitHub #88 (cases/): the issue's IDL (a @final enumeration as
# the discriminator of a @final @nested union with uint8, uint16 and uint32
# branches; what the issue's Rust types declare since projector #14231), the
# same with `octet a;` (the Rust types with #[dds(idl = "octet")] on the
# branch), and a union whose two branches are structures.
GH88_CASES="gh88-union-enum gh88-union-enum-octet gh88-union-struct-branches"
CASES="$HERE/cases"
SECS=16

usage() { sed -n '5,/^set -uo/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//' >&2; exit 2; }

# peer_env <peer> -> the assignments that select its installation
peer_env() {
    case "$1" in
        zerodds) printf '' ;;
        od34)  printf 'OPENDDS_HOME=%s' "$od34_home" ;;
        odm)   printf 'OPENDDS_HOME=%s' "$odm_home" ;;
        cy11|cyi)  printf 'CYCLONE_HOME=%s' "$cy11_home" ;;
        cypr)  printf 'CYCLONE_HOME=%s' "$cypr_home" ;;
        fd363) printf 'FASTDDS_HOME=%s FASTDDSGEN=%s' "$fd363_home" "$fd363_gen" ;;
        fd361) printf 'FASTDDS_HOME=%s FASTDDSGEN=%s' "$fd361_home" "$fd361_gen" ;;
        *) return 1 ;;
    esac
}

# peer_script <peer> -> its build/start script
peer_script() {
    case "$1" in
        zerodds) echo "$HERE/zerodds.sh" ;;
        od34|odm) echo "$HERE/opendds.sh" ;;
        cy11|cypr) echo "$HERE/cyclone.sh" ;;
        fd363|fd361) echo "$HERE/fastdds.sh" ;;
        *) return 1 ;;
    esac
}

# peer_cmd <peer> -> the command that starts it, or MISSING:<peer>(<setting>)
# when it is not built.
peer_cmd() {
    local script envs bin
    script="$(peer_script "$1")" || return 1
    envs="$(peer_env "$1")"
    # shellcheck disable=SC2086
    bin="$(env $envs "$script" path)"
    if [ -x "$bin" ]; then
        printf 'env %s%s run' "${envs:+$envs }" "$script"
    else
        envs="${envs:-ZERODDS_TEST_MAIN=$ZERODDS_TEST_MAIN}"
        printf 'MISSING:%s(%s)' "$1" "${envs// /,}"
    fi
}

# cyi_cmd <case> -> the command that starts the idlc peer of <case>, or
# MISSING:cyi-<case>(<setting>) when it is not built.
cyi_cmd() {
    local envs bin
    envs="$(peer_env cyi)"
    # shellcheck disable=SC2086
    bin="$(env $envs "$HERE/cyclone-idl.sh" path "$1")"
    if [ -x "$bin" ]; then
        printf 'env %s %s run %s' "$envs" "$HERE/cyclone-idl.sh" "$1"
    else
        printf 'MISSING:cyi-%s(%s)' "$1" "$envs"
    fi
}

# gh88_cmd -> the command that starts gh88_peer, or MISSING:zgh88(<setting>)
# when it is not built.
gh88_cmd() {
    if [ -x "$ZERODDS_GH88_PEER" ]; then
        printf '%s run-gh88' "$HERE/zerodds.sh"
    else
        printf 'MISSING:zgh88(ZERODDS_GH88_PEER=%s)' "$ZERODDS_GH88_PEER"
    fi
}

# build_cyi — the generators of the fill and dump statements, then one idlc
# peer per case of SCC_CASES, GH79_CASE and GH88_CASES.
build_cyi() {
    local c envs rc=0
    envs="$(peer_env cyi)"
    (cd "$LIVE_ROOT" && cargo build -p zerodds-wire-probe --bin wireprobe-fill --bin wireprobe-dump) >&2 || return 1
    for c in $SCC_CASES $GH79_CASE $GH88_CASES; do
        # shellcheck disable=SC2086
        env $envs "$HERE/cyclone-idl.sh" build "$c" || rc=1
    done
    return $rc
}

build_peers() {
    local p script envs rc=0
    for p in ${*:-$ALL_PEERS}; do
        if [ "$p" = cyi ]; then
            if build_cyi; then echo "BUILT cyi"; else echo "BUILD FAILED cyi ($(peer_env cyi))"; rc=1; fi
            continue
        fi
        if [ "$p" = zgh88 ]; then
            if "$HERE/zerodds.sh" build-gh88; then echo "BUILT zgh88"; else echo "BUILD FAILED zgh88"; rc=1; fi
            continue
        fi
        script="$(peer_script "$p")" || { echo "unknown peer $p" >&2; rc=2; continue; }
        envs="$(peer_env "$p")"
        # shellcheck disable=SC2086
        if env $envs "$script" build; then
            echo "BUILT $p"
        else
            echo "BUILD FAILED $p ($envs)"
            rc=1
        fi
    done
    return $rc
}

dom=200
next_domain() { dom=$((dom + 1)); [ $dom -gt 230 ] && dom=201; }
band_free() {
    local base=$((7400 + 250 * dom))
    ! ss -uln | awk -v b="$base" -v h="$((base + 249))" \
        '{n=$5; sub(/.*:/,"",n); if (n+0>=b && n+0<=h) f=1} END {exit !f}'
}

skipped=0 failed=0 ran=0
# pair <section> <label> <pub-cmd> <sub-cmd> — @DOM@ in the commands is the domain.
pair() {
    local miss
    miss="$(printf '%s\n%s\n' "$3" "$4" | grep -o 'MISSING:[^ ]*' | sort -u | tr '\n' ' ')"
    if [ -n "$miss" ]; then
        echo "SKIP $1/$2: not built: $miss"
        echo "$1/$2 $miss" >> "$LOGS/skipped.txt"
        skipped=$((skipped + 1))
        return
    fi
    next_domain
    local tries=0
    while ! band_free && [ $tries -lt 30 ]; do next_domain; tries=$((tries + 1)); done
    if "$HERE/pair.sh" "$LOGS/$1" "$2" "$SECS" "${3//@DOM@/$dom}" "${4//@DOM@/$dom}"; then
        ran=$((ran + 1))
    else
        echo "FAILED $1/$2"
        failed=$((failed + 1))
    fi
}

ZENV="ZERODDS_OBSERVABILITY=stderr-json"
# suite_args <P|S> <type> <type-file> <data-file> [data-folder]
suite_args() {
    echo "-$1 -t test -y $2 --type-folder types --type-file $3 --data-folder ${5:-data} --data-file $4 -d @DOM@ -x 2"
}

run_sections() {
    local ZD OD34 ODM CY11 CYPR FD363 FD361
    ZD="$(peer_cmd zerodds)"; OD34="$(peer_cmd od34)"; ODM="$(peer_cmd odm)"
    CY11="$(peer_cmd cy11)"; CYPR="$(peer_cmd cypr)"
    FD363="$(peer_cmd fd363)"; FD361="$(peer_cmd fd361)"
    mkdir -p "$LOGS"
    : > "$LOGS/skipped.txt"
    local section absent t k enc zpub zsub v val rest file folder peer name exe fmt x
    for section in "$@"; do
        echo "== $(date -u +%H:%M:%S) section $section"
        case $section in
        tce)
            # ZeroDDS writer -> peer reader at its default TCE (no PID 0x0074
            # from OpenDDS master and Cyclone 11.1.0, PID present from PR
            # #2517); identical (a1/a1) and coercion-only (a1 -> a2); an
            # absent PID read as `vendor` (the default) and `disallow`.
            for absent in vendor disallow; do
                zpub="env $ZENV ZERODDS_TYPE_CONSISTENCY_ABSENT=$absent $ZD $(suite_args P Test::struct_a1 extensibility struct_num_x1)"
                for t in a1 a2; do
                    pair tce "z2cy11-$t-$absent" "$zpub" "$CY11 $(suite_args S Test::struct_$t extensibility struct_num_x1) --ignore-member-names f"
                    pair tce "z2cypr-$t-$absent" "$zpub" "$CYPR $(suite_args S Test::struct_$t extensibility struct_num_x1) --ignore-member-names f"
                    pair tce "z2odm-$t-$absent" "$zpub" "$ODM sub $t -d @DOM@ -x 2 --tce default --secs $SECS"
                    pair tce "z2odmleg-$t-$absent" "$zpub" "$ODM sub $t -d @DOM@ -x 2 --tce default --legacy-tck --secs $SECS"
                done
            done
            # Explicit TCE of the OpenDDS master reader (PID 0x0074 present):
            # legacy numbering without bit 0x10 in PID 0xB005, specification
            # numbering with it.
            zpub="env $ZENV $ZD $(suite_args P Test::struct_a1 extensibility struct_num_x1)"
            for k in allow disallow; do
                pair tce "z2odm-a2-explicit-$k" "$zpub" "$ODM sub a2 -d @DOM@ -x 2 --tce $k --secs $SECS"
                pair tce "z2odmleg-a2-explicit-$k" "$zpub" "$ODM sub a2 -d @DOM@ -x 2 --tce $k --legacy-tck --secs $SECS"
            done
            # Peer writer -> ZeroDDS reader (ZeroDDS always sends PID 0x0074).
            for t in a1 a2; do
                zsub="env $ZENV $ZD $(suite_args S Test::struct_$t extensibility struct_num_x1) --ignore-member-names f"
                pair tce "cy11-2z-$t" "$CY11 $(suite_args P Test::struct_a1 extensibility struct_num_x1)" "$zsub"
                pair tce "cypr-2z-$t" "$CYPR $(suite_args P Test::struct_a1 extensibility struct_num_x1)" "$zsub"
                pair tce "odm-2z-$t" "$ODM pub a1 -d @DOM@ -x 2 --value 1 --secs $((SECS - 1))" "$zsub"
                pair tce "odmleg-2z-$t" "$ODM pub a1 -d @DOM@ -x 2 --value 1 --legacy-tck --secs $((SECS - 1))" "$zsub"
            done ;;
        tcerev)
            # Peer writer -> ZeroDDS reader with an absent PID read as
            # `disallow`: the setting reads a remote reader, so this
            # direction does not change.
            for t in a1 a2; do
                zsub="env $ZENV ZERODDS_TYPE_CONSISTENCY_ABSENT=disallow $ZD $(suite_args S Test::struct_$t extensibility struct_num_x1) --ignore-member-names f"
                pair tcerev "cy11-2z-$t-disallow" "$CY11 $(suite_args P Test::struct_a1 extensibility struct_num_x1)" "$zsub"
                pair tcerev "cypr-2z-$t-disallow" "$CYPR $(suite_args P Test::struct_a1 extensibility struct_num_x1)" "$zsub"
                pair tcerev "odm-2z-$t-disallow" "$ODM pub a1 -d @DOM@ -x 2 --value 1 --secs $((SECS - 1))" "$zsub"
                pair tcerev "odmleg-2z-$t-disallow" "$ODM pub a1 -d @DOM@ -x 2 --value 1 --legacy-tck --secs $((SECS - 1))" "$zsub"
            done ;;
        tce34)
            # OpenDDS 3.34: an absent PID (vendor/disallow), explicit TCE in
            # its legacy numbering, and its reading of the PID 0x0074 of
            # ZeroDDS under xtypes.type_consistency_kind_encoding
            # specification / opendds-legacy.
            for absent in vendor disallow; do
                zpub="env $ZENV ZERODDS_TYPE_CONSISTENCY_ABSENT=$absent $ZD $(suite_args P Test::struct_a1 extensibility struct_num_x1)"
                pair tce34 "z2od34-a2-$absent" "$zpub" "$OD34 sub a2 -d @DOM@ -x 2 --tce default --secs $SECS"
            done
            for k in allow disallow; do
                pair tce34 "z2od34-a2-explicit-$k" "env $ZENV $ZD $(suite_args P Test::struct_a1 extensibility struct_num_x1)" \
                    "$OD34 sub a2 -d @DOM@ -x 2 --tce $k --secs $SECS"
            done
            for enc in specification opendds-legacy; do
                zsub="env $ZENV ZERODDS_TYPE_CONSISTENCY_KIND_ENCODING=$enc $ZD $(suite_args S Test::struct_a2 extensibility struct_num_x1) --ignore-member-names f"
                pair tce34 "od34-2z-a2-$enc" "$OD34 pub a1 -d @DOM@ -x 2 --value 1 --secs $((SECS - 1))" "$zsub"
            done ;;
        tl)
            # TypeLookup requests to a ZeroDDS writer. The discover mode of
            # fdds_peer registers no type and would have to ask for it.
            zpub="env $ZENV $ZD $(suite_args P Test::struct_a1 extensibility struct_num_x1)"
            pair tl "z2fd363-discover" "$zpub" "$FD363 discover -d @DOM@ -x 2 --secs $SECS"
            pair tl "z2fd361-discover" "$zpub" "$FD361 discover -d @DOM@ -x 2 --secs $SECS"
            # Test::struct_a3 is not in the peers' types (OpenDDS registers
            # every type of live.idl, the Cyclone client every type of the
            # XML file), so a reader of Test::struct_a1 has to ask for it;
            # a3 -> a1 is assignable (trailing members).
            zpub="env $ZENV $ZD $(suite_args P Test::struct_a3 extensibility struct_num_x1_x3_x2)"
            pair tl "z2odm-a3" "$zpub" "$ODM sub a1 -d @DOM@ -x 2 --tce default --secs $SECS"
            pair tl "z2odmleg-a3" "$zpub" "$ODM sub a1 -d @DOM@ -x 2 --tce default --legacy-tck --secs $SECS"
            pair tl "z2od34-a3" "$zpub" "$OD34 sub a1 -d @DOM@ -x 2 --tce default --secs $SECS"
            pair tl "z2fd363-a3-discover" "$zpub" "$FD363 discover -d @DOM@ -x 2 --secs $SECS"
            pair tl "z2cy11-a3" "$zpub" "$CY11 $(suite_args S Test::struct_a1 extensibility struct_num_x1) --ignore-member-names f"
            pair tl "z2cypr-a3" "$zpub" "$CYPR $(suite_args S Test::struct_a1 extensibility struct_num_x1) --ignore-member-names f" ;;
        ld)
            # long double: x87 writers and readers (OpenDDS 3.34, Fast DDS
            # 3.6.3 and 3.6.1 on x86-64) and OpenDDS master (binary128) as
            # the cross-check, ZeroDDS under wire.long_double_format x87 and
            # binary128, both directions. 0.5 and 123456789.125 are exact in
            # both forms.
            for v in "0.5:struct_float128_x1:data" "123456789.125:ld_123456789_125:$DATA"; do
                val=${v%%:*}; rest=${v#*:}; file=${rest%%:*}; folder=${rest#*:}
                for peer in "od34:$OD34" "fd363:$FD363" "fd361:$FD361" "odm:$ODM"; do
                    name=${peer%%:*}; exe=${peer#*:}
                    for fmt in x87 binary128; do
                        zsub="env $ZENV ZERODDS_LONG_DOUBLE_FORMAT=$fmt $ZD $(suite_args S Test::struct_primitive_float128 primitives "$file" "$folder")"
                        zpub="env $ZENV ZERODDS_LONG_DOUBLE_FORMAT=$fmt $ZD $(suite_args P Test::struct_primitive_float128 primitives "$file" "$folder")"
                        pair ld "$name-2z-$val-$fmt" "$exe pub float128 -d @DOM@ -x 2 --value $val --secs $((SECS - 1))" "$zsub"
                        pair ld "z2$name-$val-$fmt" "$zpub" "$exe sub float128 -d @DOM@ -x 2 --secs $SECS"
                    done
                done
            done ;;
        ld2)
            # The ZeroDDS reader at its default (binary128) against the x87
            # writers: sample.long_double.x87_suspected once per run; none
            # against OpenDDS master, which writes binary128.
            for v in "0.5:struct_float128_x1:data" "123456789.125:ld_123456789_125:$DATA"; do
                val=${v%%:*}; rest=${v#*:}; file=${rest%%:*}; folder=${rest#*:}
                for peer in "od34:$OD34" "fd363:$FD363" "fd361:$FD361" "odm:$ODM"; do
                    name=${peer%%:*}; exe=${peer#*:}
                    zsub="env $ZENV $ZD $(suite_args S Test::struct_primitive_float128 primitives "$file" "$folder")"
                    pair ld2 "$name-2z-$val-binary128" "$exe pub float128 -d @DOM@ -x 2 --value $val --secs $((SECS - 1))" "$zsub"
                done
            done ;;
        pad)
            # The 1-octet @final struct from OpenDDS 3.34 (padding count 3 in
            # the encapsulation options, no padding octets) and master
            # (count 3 and three padding octets), XCDR2 and XCDR1.
            for x in 2 1; do
                for peer in "od34:$OD34" "odm:$ODM"; do
                    name=${peer%%:*}; exe=${peer#*:}
                    zsub="env $ZENV $ZD -S -t test -y Test::struct_primitive_byte --type-folder types --type-file primitives --data-folder $DATA --data-file byte_7 -d @DOM@ -x $x"
                    pair pad "$name-2z-byte-x$x" "$exe pub byte -d @DOM@ -x $x --value 7 --secs $((SECS - 1))" "$zsub"
                done
            done ;;
        smoke)
            # The peers against themselves, without ZeroDDS; fd363-discover
            # is Fast DDS asking Fast DDS over TypeLookup.
            pair smoke odm-a1 "$ODM pub a1 -d @DOM@ --value 5 --secs $((SECS - 1))" "$ODM sub a1 -d @DOM@ --secs $SECS"
            pair smoke od34-ld "$OD34 pub float128 -d @DOM@ --value 0.5 --secs $((SECS - 1))" "$OD34 sub float128 -d @DOM@ --secs $SECS"
            pair smoke fd363-ld "$FD363 pub float128 -d @DOM@ --value 0.5 --secs $((SECS - 1))" "$FD363 sub float128 -d @DOM@ --secs $SECS"
            pair smoke fd363-discover "$FD363 pub a1 -d @DOM@ --value 5 --secs $((SECS - 1))" "$FD363 discover -d @DOM@ --secs $SECS"
            pair smoke cy11-a1 "$CY11 $(suite_args P Test::struct_a1 extensibility struct_num_x1)" \
                "$CY11 $(suite_args S Test::struct_a2 extensibility struct_num_x1) --ignore-member-names f" ;;
        scc)
            # Recursive corpus types (XTypes 1.3 7.3.4.9.2) against Cyclone
            # DDS 11.1.0 with idlc's type support, both directions, ZeroDDS in
            # the specification's forms of the component hash and the
            # TypeInformation and in Cyclone's (--component-hash,
            # --component-dependents). For recursive-mutual also each form
            # alone and an absent TCE read as `disallow`.
            local c short type cyi zcase form
            for c in $SCC_CASES; do
                short=${c#recursive-}
                type="$(tr -d '[:space:]' < "$CORPUS/$c/type")"
                cyi="$(cyi_cmd "$c")"
                zcase="-t test -y $type --type-folder $CORPUS/$c --type-file type --data-folder $CORPUS/$c --data-file values -d @DOM@ -x 2"
                for form in specification cyclone; do
                    zpub="env $ZENV $ZD -P $zcase --component-hash $form --component-dependents $form"
                    zsub="env $ZENV $ZD -S $zcase --component-hash $form --component-dependents $form"
                    pair scc "z2cyi-$short-$form" "$zpub" "$cyi sub -d @DOM@ -x 2 --secs $SECS"
                    pair scc "cyi-2z-$short-$form" "$cyi pub -d @DOM@ -x 2 --secs $((SECS - 1))" "$zsub"
                done
                [ "$c" = recursive-mutual ] || continue
                pair scc "z2cyi-$short-hash-only" \
                    "env $ZENV $ZD -P $zcase --component-hash cyclone --component-dependents specification" \
                    "$cyi sub -d @DOM@ -x 2 --secs $SECS"
                pair scc "z2cyi-$short-dependents-only" \
                    "env $ZENV $ZD -P $zcase --component-hash specification --component-dependents cyclone" \
                    "$cyi sub -d @DOM@ -x 2 --secs $SECS"
                for form in specification cyclone; do
                    pair scc "z2cyi-$short-$form-disallow" \
                        "env $ZENV ZERODDS_TYPE_CONSISTENCY_ABSENT=disallow $ZD -P $zcase --component-hash $form --component-dependents $form" \
                        "$cyi sub -d @DOM@ -x 2 --secs $SECS"
                done
            done ;;
        gh79)
            # The type of GitHub #79 against Cyclone DDS 11.1.0 with idlc's
            # type support, both directions. ZeroDDS takes its TypeObject
            # forms from the runtime configuration alone
            # (--type-object-form configured: no flag, no setter of the
            # participant) with wire.codec_dialect cyclone and, as the
            # cross-check, specification; each also with an absent TCE of
            # the Cyclone reader read as `disallow`, under which only equal
            # identifiers match.
            local g gtype gcyi gcase dialect zenv
            g=$GH79_CASE
            gtype="$(tr -d '[:space:]' < "$CASES/$g/type")"
            gcyi="$(cyi_cmd "$g")"
            gcase="-t test -y $gtype --type-folder $CASES/$g --type-file type --data-folder $CASES/$g --data-file values -d @DOM@ -x 2 --type-object-form configured"
            for dialect in cyclone specification; do
                zenv="env $ZENV ZERODDS_CODEC_DIALECT=$dialect"
                pair gh79 "z2cyi-$dialect" "$zenv $ZD -P $gcase" "$gcyi sub -d @DOM@ -x 2 --secs $SECS"
                pair gh79 "cyi-2z-$dialect" "$gcyi pub -d @DOM@ -x 2 --secs $((SECS - 1))" "$zenv $ZD -S $gcase"
                pair gh79 "z2cyi-$dialect-disallow" \
                    "$zenv ZERODDS_TYPE_CONSISTENCY_ABSENT=disallow $ZD -P $gcase" \
                    "$gcyi sub -d @DOM@ -x 2 --secs $SECS"
            done
            # The setup #79 reported working: the TypeObjects in the
            # specification's form but for the MINIMAL type flags, kept
            # through DomainParticipant::set_minimal_type_flags_kept (the
            # flags of zerodds_test_main), key_must_understand implied
            # (which wire.codec_dialect cyclone brings).
            gcase="${gcase% --type-object-form configured} --minimal-type-flags kept --hash-id written"
            zenv="env $ZENV ZERODDS_CODEC_DIALECT=cyclone ZERODDS_KEY_MUST_UNDERSTAND=implied"
            pair gh79 "z2cyi-api-flags" "$zenv $ZD -P $gcase" "$gcyi sub -d @DOM@ -x 2 --secs $SECS"
            pair gh79 "cyi-2z-api-flags" "$gcyi pub -d @DOM@ -x 2 --secs $((SECS - 1))" "$zenv $ZD -S $gcase" ;;
        gh88)
            # The types of GitHub #88 with derive(DdsType) (gh88_peer,
            # crates/codec/examples/gh88_peer.rs) against Cyclone DDS 11.1.0
            # with idlc's type support for the cases' IDL, both directions.
            # ZeroDDS is set by ZERODDS_CODEC_DIALECT alone: no setter of the
            # participant, no flag; -x 2 (XCDR2) on both sides.
            local Z88 zc zs cy c
            Z88="$(gh88_cmd)"
            zc="env $ZENV ZERODDS_CODEC_DIALECT=cyclone $Z88"
            zs="env $ZENV ZERODDS_CODEC_DIALECT=specification $Z88"
            for c in union-enum union-struct-branches; do
                cy="$(cyi_cmd "gh88-$c")"
                pair gh88 "z2cyi-$c" "$zc pub -d @DOM@ -x 2 --secs $((SECS - 1)) --case $c" \
                    "$cy sub -d @DOM@ -x 2 --secs $SECS"
                pair gh88 "cyi-2z-$c" "$cy pub -d @DOM@ -x 2 --secs $((SECS - 1))" \
                    "$zc sub -d @DOM@ -x 2 --secs $SECS --case $c"
            done
            cy="$(cyi_cmd gh88-union-enum)"
            # An absent TCE of the Cyclone reader read as `disallow`: only
            # equal identifiers match.
            pair gh88 "z2cyi-union-enum-disallow" \
                "env $ZENV ZERODDS_CODEC_DIALECT=cyclone ZERODDS_TYPE_CONSISTENCY_ABSENT=disallow $Z88 pub -d @DOM@ -x 2 --secs $((SECS - 1)) --case union-enum" \
                "$cy sub -d @DOM@ -x 2 --secs $SECS"
            # The union-enum runs above are the issue's Rust types as written
            # (`A(u8)`: IDL `uint8 a;` since projector #14231) against the
            # issue's IDL. The same types with #[dds(idl = "octet")] on the
            # branch (`octet a;`, what `A(u8)` was before #14231) against
            # the issue's IDL (`uint8 a;`), both directions.
            pair gh88 "z2cyi-octet-uint8" "$zc pub -d @DOM@ -x 2 --secs $((SECS - 1)) --case union-enum-octet" \
                "$cy sub -d @DOM@ -x 2 --secs $SECS"
            pair gh88 "cyi-2z-octet-uint8" "$cy pub -d @DOM@ -x 2 --secs $((SECS - 1))" \
                "$zc sub -d @DOM@ -x 2 --secs $SECS --case union-enum-octet"
            # The types with #[dds(idl = "octet")] against an IDL that says
            # `octet a;`.
            pair gh88 "z2cyi-octet" "$zc pub -d @DOM@ -x 2 --secs $((SECS - 1)) --case union-enum-octet" \
                "$(cyi_cmd gh88-union-enum-octet) sub -d @DOM@ -x 2 --secs $SECS"
            # The specification's form: the MINIMAL identifiers part by
            # IS_NESTED of the union, the COMPLETE ones are the same.
            pair gh88 "z2cyi-union-enum-specification" \
                "$zs pub -d @DOM@ -x 2 --secs $((SECS - 1)) --case union-enum" \
                "$cy sub -d @DOM@ -x 2 --secs $SECS"
            # GitHub #79: the dialect set in code on the loaded
            # configuration (gh88_peer --codec-dialect cyclone), with no
            # ZERODDS_CODEC_DIALECT; the same outcome as the runs above
            # under the setting, the disallow run included.
            local zi="env $ZENV $Z88"
            pair gh88 "z2cyi-union-enum-in-code" \
                "$zi pub -d @DOM@ -x 2 --secs $((SECS - 1)) --case union-enum --codec-dialect cyclone" \
                "$cy sub -d @DOM@ -x 2 --secs $SECS"
            pair gh88 "cyi-2z-union-enum-in-code" "$cy pub -d @DOM@ -x 2 --secs $((SECS - 1))" \
                "$zi sub -d @DOM@ -x 2 --secs $SECS --case union-enum --codec-dialect cyclone"
            pair gh88 "z2cyi-union-enum-in-code-disallow" \
                "env $ZENV ZERODDS_TYPE_CONSISTENCY_ABSENT=disallow $Z88 pub -d @DOM@ -x 2 --secs $((SECS - 1)) --case union-enum --codec-dialect cyclone" \
                "$cy sub -d @DOM@ -x 2 --secs $SECS"
            pair gh88 "z2cyi-union-struct-branches-in-code" \
                "$zi pub -d @DOM@ -x 2 --secs $((SECS - 1)) --case union-struct-branches --codec-dialect cyclone" \
                "$(cyi_cmd gh88-union-struct-branches) sub -d @DOM@ -x 2 --secs $SECS" ;;
        *) echo "unknown section $section (sections: $ALL_SECTIONS)" >&2; failed=$((failed + 1)) ;;
        esac
    done
    echo "== $(date -u +%H:%M:%S) matrix done: $ran pairs ran, $skipped not run, $failed failed"
    [ "$failed" -eq 0 ] || return 1
    [ "$skipped" -eq 0 ] || return 3
}

cmd="${1:-}"
[ $# -gt 0 ] && shift
case "$cmd" in
    build) build_peers "$@" ;;
    run)
        [ $# -gt 0 ] || usage
        if [ "$*" = all ]; then set -- $ALL_SECTIONS; fi
        run_sections "$@" ;;
    table) python3 "$HERE/table.py" "$LOGS" "$@" ;;
    check) python3 "$HERE/table.py" --expect "$HERE/expected.tsv" "$LOGS" "$@" ;;
    *) usage ;;
esac
