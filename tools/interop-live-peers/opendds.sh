#!/bin/bash
# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 ZeroDDS Contributors
#
# opendds.sh — odds_peer, the OpenDDS peer of the live measurements
# (opendds/odds_peer.cpp, types opendds/live.idl).
#
#   opendds.sh build          build it against $OPENDDS_HOME
#   opendds.sh run <args>     run the one built against $OPENDDS_HOME
#   opendds.sh path           print its path
#
#   OPENDDS_HOME=/opt/opendds-master tools/interop-live-peers/opendds.sh build
#   tools/interop-live-peers/opendds.sh run sub a1 -d 203 -x 2 --tce default --secs 16
#
# OPENDDS_HOME defaults to /opt/opendds. The peer's own options are in the
# head of opendds/odds_peer.cpp. `--legacy-tck` exists only when the
# installation has RtpsDiscovery::use_legacy_type_consistency_kind (OpenDDS
# 3.35 and master); the build looks for it in the installed header.
#
# An installed OpenDDS CMake package names the source tree it was built from
# (OPENDDS_SOURCE_DIR, OPENDDS_MPC, OPENDDS_ACE, OPENDDS_TAO in
# share/cmake/OpenDDS/config.cmake) and takes that tree when it is set. Where
# that tree no longer exists (/opt/opendds-master on the test host, the
# ci-interop image), the build configures against a prefix of symbolic links
# with a copy of the package without those four lines, which takes the
# install prefix instead.
set -euo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

home="${OPENDDS_HOME:-/opt/opendds}"
B="$(live_build_dir odds "$home")"
bin="$B/odds_peer"

build() {
    local cfg="$home/share/cmake/OpenDDS/config.cmake"
    [ -f "$cfg" ] || live_die "no OpenDDS CMake package at $cfg (OPENDDS_HOME=$home)"
    local prefix="$home" extra=() src
    src="$(sed -n 's/^set(OPENDDS_SOURCE_DIR "\{0,1\}\([^")]*\)"\{0,1\})$/\1/p' "$cfg" | head -n 1)"
    rm -rf "$B"
    mkdir -p "$B"
    if [ -n "$src" ] && [ ! -d "$src" ]; then
        live_step "OPENDDS_SOURCE_DIR $src is gone; configuring against a prefix of links"
        prefix="$B/prefix"
        mkdir -p "$prefix/share/cmake"
        local e
        for e in "$home"/*; do [ "${e##*/}" = share ] || ln -s "$e" "$prefix/"; done
        for e in "$home"/share/*; do [ "${e##*/}" = cmake ] || ln -s "$e" "$prefix/share/"; done
        for e in "$home"/share/cmake/*; do [ "${e##*/}" = OpenDDS ] || ln -s "$e" "$prefix/share/cmake/"; done
        cp -r "$home/share/cmake/OpenDDS" "$prefix/share/cmake/"
        sed -i '/^set(OPENDDS_\(SOURCE_DIR\|MPC\|ACE\|TAO\) /d' "$prefix/share/cmake/OpenDDS/config.cmake"
    fi
    if grep -q use_legacy_type_consistency_kind "$home/include/dds/DCPS/RTPS/RtpsDiscovery.h" 2>/dev/null; then
        extra+=(-DODDS_HAS_LEGACY_TCK=ON)
    fi
    live_step "odds_peer against $home ($(head -n 1 "$home/share/dds/VERSION.txt" 2>/dev/null || echo 'no VERSION.txt'))${extra[*]:+, ${extra[*]}}"
    live_cmake "$B/odds" -S "$LIVE_HERE/opendds" -B "$B/cmake" -DCMAKE_BUILD_TYPE=Release \
        -DCMAKE_PREFIX_PATH="$prefix" -DCMAKE_INSTALL_RPATH="$home/lib" -DCMAKE_BUILD_WITH_INSTALL_RPATH=ON \
        "${extra[@]+"${extra[@]}"}"
    cp "$B/cmake/odds_peer" "$bin"
    echo "$bin"
}

case "${1:-}" in
    build) build ;;
    path) echo "$bin" ;;
    run)
        shift
        [ -x "$bin" ] || live_die "$bin is not built (OPENDDS_HOME=$home); run: $0 build"
        export LD_LIBRARY_PATH="$home/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
        exec "$bin" "$@" ;;
    *) sed -n '5,/^set -euo/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//' >&2; exit 2 ;;
esac
