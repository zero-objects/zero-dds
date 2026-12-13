#!/bin/bash
# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 ZeroDDS Contributors
#
# cyclone.sh — the Cyclone DDS peer of the live measurements: the C client of
# the OMG dds-xtypes suite (src/c/test_main.c of $DDS_XTYPES_SUITE, branch
# feature/xml-driver-enhanced), built against $CYCLONE_HOME. Its source is the
# suite's and is not copied here.
#
#   cyclone.sh build          build it against $CYCLONE_HOME
#   cyclone.sh run <args>     run the one built against $CYCLONE_HOME
#   cyclone.sh path           print its path
#
#   CYCLONE_HOME=/opt/cyclone-pr2517 tools/interop-live-peers/cyclone.sh build
#   # in the suite checkout:
#   <repo>/tools/interop-live-peers/cyclone.sh run -S -t test -y Test::struct_a2 \
#       --type-folder types --type-file extensibility --data-folder data \
#       --data-file struct_num_x1 -d 203 -x 2 --ignore-member-names f
#
# CYCLONE_HOME defaults to /opt/cyclone-11.1.0. The client reads its types
# and data relative to the working directory (types/, data/), so it runs in
# the suite checkout; pair.sh starts every command there. The suite's CMake
# file links CycloneDDS::dyntypelib, so the installation needs it.
#
# GCC 14 makes incompatible pointer types an error, and test_main.c passes
# one-argument listener callbacks where Cyclone DDS 11 declares two
# (dds_on_data_on_readers_fn); the build turns that error back into a warning.
set -euo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

home="${CYCLONE_HOME:-/opt/cyclone-11.1.0}"
B="$(live_build_dir cyclone "$home")"
bin="$B/test_main"

build() {
    local cmake_dir="$DDS_XTYPES_SUITE/src/c/cyclone-dds-cmake"
    [ -f "$cmake_dir/CMakeLists.txt" ] || live_die "no suite C client at $cmake_dir (DDS_XTYPES_SUITE=$DDS_XTYPES_SUITE)"
    [ -d "$home/lib" ] || live_die "no Cyclone DDS under CYCLONE_HOME=$home"
    rm -rf "$B"
    mkdir -p "$B"
    live_step "suite C client ($(git -C "$DDS_XTYPES_SUITE" rev-parse --short HEAD 2>/dev/null || echo 'no git')) against $home ($(ls "$home"/lib/libddsc.so.*.*.* 2>/dev/null | head -n 1 | sed 's,.*/,,'))"
    live_cmake "$B/suite" -S "$cmake_dir" -B "$B/cmake" -DCMAKE_BUILD_TYPE=Release \
        -DCMAKE_C_FLAGS=-Wno-error=incompatible-pointer-types \
        -DCMAKE_PREFIX_PATH="$home" -DCMAKE_INSTALL_RPATH="$home/lib" -DCMAKE_BUILD_WITH_INSTALL_RPATH=ON
    local exe
    exe="$(find "$B/cmake" -maxdepth 1 -type f -name '*_test_main_linux' | head -n 1)"
    [ -n "$exe" ] || live_die "the build left no *_test_main_linux in $B/cmake"
    cp "$exe" "$bin"
    echo "$bin (${exe##*/})"
}

case "${1:-}" in
    build) build ;;
    path) echo "$bin" ;;
    run)
        shift
        [ -x "$bin" ] || live_die "$bin is not built (CYCLONE_HOME=$home); run: $0 build"
        export LD_LIBRARY_PATH="$home/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
        exec "$bin" "$@" ;;
    *) sed -n '5,/^set -euo/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//' >&2; exit 2 ;;
esac
