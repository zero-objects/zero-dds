#!/bin/bash
# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 ZeroDDS Contributors
#
# zerodds.sh — the ZeroDDS side of the live measurements: zerodds_test_main,
# the client of the OMG dds-xtypes suite in tools/omg-xtypes-test-main
# (README.md there), with the suite's command line.
#
#   zerodds.sh build          cargo build -p zerodds-omg-xtypes-test-main (debug)
#   zerodds.sh run <args>     run $ZERODDS_TEST_MAIN
#   zerodds.sh path           print its path
#   zerodds.sh build-gh88     cargo build -p zerodds-codec --example gh88_peer (debug):
#                             the types of GitHub #88 with derive(DdsType)
#   zerodds.sh run-gh88 <args>  run $ZERODDS_GH88_PEER (gh88_peer pub|sub -d <domain>
#                             -x 2 --secs <n> --case <case>)
#   zerodds.sh path-gh88      print its path
#
#   # in the suite checkout:
#   ZERODDS_OBSERVABILITY=stderr-json <repo>/tools/interop-live-peers/zerodds.sh run \
#       -P -t test -y Test::struct_a1 --type-folder types --type-file extensibility \
#       --data-folder data --data-file struct_num_x1 -d 203 -x 2
#
# ZERODDS_TEST_MAIN defaults to $CARGO_TARGET_DIR/debug/zerodds_test_main
# (target/ of this checkout). The settings the measurements vary are the
# runtime's environment variables (crates/dcps/src/runtime.rs):
# ZERODDS_TYPE_CONSISTENCY_ABSENT, ZERODDS_TYPE_CONSISTENCY_KIND_ENCODING,
# ZERODDS_LONG_DOUBLE_FORMAT; ZERODDS_OBSERVABILITY=stderr-json prints the
# events (type.inconsistent, typelookup.*, sample.long_double.x87_suspected).
set -euo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

case "${1:-}" in
    build)
        live_step "zerodds_test_main ($(git -C "$LIVE_ROOT" rev-parse --short HEAD 2>/dev/null || echo 'no git'))"
        (cd "$LIVE_ROOT" && cargo build -p zerodds-omg-xtypes-test-main --bin zerodds_test_main) >&2
        [ -x "$ZERODDS_TEST_MAIN" ] || live_die "no $ZERODDS_TEST_MAIN after the build"
        echo "$ZERODDS_TEST_MAIN" ;;
    path) echo "$ZERODDS_TEST_MAIN" ;;
    run)
        shift
        [ -x "$ZERODDS_TEST_MAIN" ] || live_die "$ZERODDS_TEST_MAIN is not built; run: $0 build"
        exec "$ZERODDS_TEST_MAIN" "$@" ;;
    build-gh88)
        live_step "gh88_peer ($(git -C "$LIVE_ROOT" rev-parse --short HEAD 2>/dev/null || echo 'no git'))"
        (cd "$LIVE_ROOT" && cargo build -p zerodds-codec --example gh88_peer) >&2
        [ -x "$ZERODDS_GH88_PEER" ] || live_die "no $ZERODDS_GH88_PEER after the build"
        echo "$ZERODDS_GH88_PEER" ;;
    path-gh88) echo "$ZERODDS_GH88_PEER" ;;
    run-gh88)
        shift
        [ -x "$ZERODDS_GH88_PEER" ] || live_die "$ZERODDS_GH88_PEER is not built; run: $0 build-gh88"
        exec "$ZERODDS_GH88_PEER" "$@" ;;
    *) sed -n '5,/^set -euo/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//' >&2; exit 2 ;;
esac
