# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 ZeroDDS Contributors
#
# common.sh — sourced by the scripts of tools/interop-live-peers.
#
# Every location is an environment variable. The defaults are the layout of
# the Linux test host on which the measurements of Arc 30 were taken
# (projector #12392 to #12401); the variable names are the ones
# tools/wireprobe and tools/interop-vendors.sh read, so a shell that has set
# them for those finds the same toolchains here.
#
#   OPENDDS_HOME         OpenDDS install prefix          /opt/opendds (3.34.0)
#   CYCLONE_HOME         Cyclone DDS install prefix      /opt/cyclone-11.1.0
#   FASTDDS_HOME         Fast DDS install prefix         /opt/fastdds-3.6.3
#   FASTDDSGEN           fastddsgen of that Fast DDS     /opt/fastddsgen-4.3.1/scripts/fastddsgen
#   DDS_XTYPES_SUITE     checkout of github.com/omg-dds/dds-xtypes, branch
#                        feature/xml-driver-enhanced     /root/dds-xtypes-suite
#   ZERODDS_TEST_MAIN    the ZeroDDS client              $CARGO_TARGET_DIR/debug/zerodds_test_main
#   ZERODDS_GH88_PEER    the ZeroDDS peer of GitHub #88  $CARGO_TARGET_DIR/debug/examples/gh88_peer
#                        (crates/codec/examples/gh88_peer.rs, derive(DdsType))
#   LIVE_PEERS_OUT       builds and run logs             $CARGO_TARGET_DIR/interop-live-peers
#
# A build lands in $LIVE_PEERS_OUT/build/<peer>-<prefix>, the prefix written
# with its slashes as dashes, so two installations of one vendor (OpenDDS
# 3.34 and master, Cyclone 11.1.0 and PR #2517) build side by side.

LIVE_HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
LIVE_ROOT="$(cd "$LIVE_HERE/../.." && pwd)"
LIVE_TARGET="${CARGO_TARGET_DIR:-$LIVE_ROOT/target}"
LIVE_PEERS_OUT="${LIVE_PEERS_OUT:-$LIVE_TARGET/interop-live-peers}"
DDS_XTYPES_SUITE="${DDS_XTYPES_SUITE:-/root/dds-xtypes-suite}"
ZERODDS_TEST_MAIN="${ZERODDS_TEST_MAIN:-$LIVE_TARGET/debug/zerodds_test_main}"
ZERODDS_GH88_PEER="${ZERODDS_GH88_PEER:-$LIVE_TARGET/debug/examples/gh88_peer}"
export LIVE_PEERS_OUT DDS_XTYPES_SUITE ZERODDS_TEST_MAIN ZERODDS_GH88_PEER

live_die() {
    echo "$(basename "$0"): $*" >&2
    exit 1
}

# live_build_dir <peer> <prefix> -> $LIVE_PEERS_OUT/build/<peer>-<prefix>
live_build_dir() {
    local prefix="${2#/}"
    printf '%s/build/%s-%s' "$LIVE_PEERS_OUT" "$1" "${prefix//\//-}"
}

# live_step <text> — one progress line on stderr.
live_step() {
    echo "== $(date -u +%H:%M:%S) $*" >&2
}

# live_cmake <log-stem> <cmake args...> — configure and build; the two logs
# are <log-stem>.cmake.log and <log-stem>.build.log, their last lines are
# shown on a failure.
live_cmake() {
    local stem="$1" build=""; shift
    local a prev=""
    for a in "$@"; do
        [ "$prev" = "-B" ] && build="$a"
        prev="$a"
    done
    if ! cmake "$@" > "$stem.cmake.log" 2>&1; then
        tail -n 20 "$stem.cmake.log" >&2
        live_die "cmake configure failed, log $stem.cmake.log"
    fi
    if ! cmake --build "$build" --parallel "${CMAKE_BUILD_PARALLEL_LEVEL:-4}" > "$stem.build.log" 2>&1; then
        tail -n 20 "$stem.build.log" >&2
        live_die "build failed, log $stem.build.log"
    fi
}
