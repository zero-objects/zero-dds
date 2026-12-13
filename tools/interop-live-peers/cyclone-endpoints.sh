#!/bin/bash
# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 ZeroDDS Contributors
#
# cyclone-endpoints.sh — what Cyclone DDS of $CYCLONE_HOME holds for the
# remote writers and readers of a topic (cyclone-endpoints/endpoints.c):
# their HISTORY and RELIABILITY, the TypeInformation Cyclone decoded from
# their SEDP announcements and, with --types, the TypeObjects it fetched for
# it over TypeLookup; or Cyclone's decoding of a TypeInformation in hex.
#
#   cyclone-endpoints.sh build
#   cyclone-endpoints.sh run listen -d <domain> [-t <topic>] [--secs <n>] [--types]
#   cyclone-endpoints.sh run deser <hex>
#   cyclone-endpoints.sh path
#
# CYCLONE_HOME defaults to /opt/cyclone-11.1.0; the program links libddsc
# and libcycloneddsdyntypelib of it.
set -euo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

home="${CYCLONE_HOME:-/opt/cyclone-11.1.0}"
B="$(live_build_dir cyclone-endpoints "$home")"
bin="$B/endpoints"

case "${1:-}" in
    build)
        mkdir -p "$B"
        live_step "endpoints against $home ($(ls "$home"/lib/libddsc.so.*.*.* 2>/dev/null | head -n 1 | sed 's,.*/,,'))"
        gcc -O1 -Wall -o "$bin" "$LIVE_HERE/cyclone-endpoints/endpoints.c" \
            -I"$home/include" -I"$home/include/dds/dyntypelib" \
            -L"$home/lib" -lddsc -lcycloneddsdyntypelib -Wl,-rpath,"$home/lib" > "$B/cc.log" 2>&1 \
            || { tail -n 20 "$B/cc.log" >&2; live_die "gcc failed, log $B/cc.log"; }
        echo "$bin" ;;
    path) echo "$bin" ;;
    run)
        shift
        [ -x "$bin" ] || live_die "$bin is not built (CYCLONE_HOME=$home); run: $0 build"
        export LD_LIBRARY_PATH="$home/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
        exec "$bin" "$@" ;;
    *) sed -n '5,/^set -euo/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//' >&2; exit 2 ;;
esac
