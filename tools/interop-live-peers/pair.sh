#!/bin/bash
# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 ZeroDDS Contributors
#
# pair.sh — one publisher/subscriber pair with a capture.
#
#   pair.sh <log-root> <label> <secs> <pub-cmd> <sub-cmd>
#
# Both commands run through `bash -c` in the suite checkout
# ($DDS_XTYPES_SUITE: types/, data/), the subscriber first and the publisher
# one second later; both get SIGINT after <secs> (the publisher one second
# earlier). `tcpdump -i any` captures UDP for the whole pair, so it needs
# the capability to capture (root on the test host).
#
# <log-root>/<label>/ then holds pub.cmd, sub.cmd, pub.log, sub.log,
# exit.txt, cap.pcap, rtps.txt (pcap_rtps.py of the capture) and
# summary.txt (the matching lines of both logs and the discovery lines of
# the capture), which is also printed.
set -euo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

[ $# -eq 5 ] || { sed -n '5,/^set -euo/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//' >&2; exit 2; }
label=$2 secs=$3 pubcmd=$4 subcmd=$5
mkdir -p "$1"
L="$(cd "$1" && pwd)"
command -v tcpdump >/dev/null || live_die "tcpdump is not installed"
[ -d "$DDS_XTYPES_SUITE/types" ] || live_die "no suite checkout at DDS_XTYPES_SUITE=$DDS_XTYPES_SUITE"
d=$L/$label
rm -rf "$d"
mkdir -p "$d"
cd "$DDS_XTYPES_SUITE"
printf '%s\n' "$pubcmd" > "$d/pub.cmd"
printf '%s\n' "$subcmd" > "$d/sub.cmd"
set +e
tcpdump -i any -U -s 0 -w "$d/cap.pcap" udp > "$d/tcpdump.log" 2>&1 &
tp=$!
sleep 1
timeout -s INT -k 5 "$secs" bash -c "$subcmd" > "$d/sub.log" 2>&1 &
sp=$!
sleep 1
timeout -s INT -k 5 "$((secs - 1))" bash -c "$pubcmd" > "$d/pub.log" 2>&1 &
pp=$!
wait $pp; echo "pub exit $?" > "$d/exit.txt"
wait $sp; echo "sub exit $?" >> "$d/exit.txt"
sleep 0.5
kill -INT $tp; wait $tp 2>/dev/null
python3 "$LIVE_HERE/pcap_rtps.py" "$d/cap.pcap" > "$d/rtps.txt" 2>&1
pat='MATCHED|matched|INCONSISTENT|inconsistent|incompatible|INCOMPATIBLE|RECV|RECEIVED|WRITE 1$|sample_received|Received sample|typelookup|long_double|ERROR|rror'
{
    echo "### $label"
    echo "pub: $pubcmd"
    echo "sub: $subcmd"
    cat "$d/exit.txt"
    echo "--- pub"; grep -E "$pat" "$d/pub.log" | sort | uniq -c | sort -rn | head -12
    echo "--- sub"; grep -E "$pat" "$d/sub.log" | sort | uniq -c | sort -rn | head -12
    echo "--- rtps"; grep -E "SEDP|TL-|SPDP" "$d/rtps.txt" \
        | sed -E 's/^[0-9.]+ //; s/ sn=[0-9]+//; s/ head=[0-9a-f]+//' \
        | awk '!seen[$0]++' | cut -c1-400 | head -40
} > "$d/summary.txt"
cat "$d/summary.txt"
