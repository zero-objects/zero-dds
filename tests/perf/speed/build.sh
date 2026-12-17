#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
#
# Builds what tests/perf/speed/speed.py measures, for one ZeroDDS tree, on
# the speed host:
#
#   <out>/target/release/libzerodds.so          the C API, default features
#                                               (as the packages ship it)
#   <out>/bench/zerodds_perf                    rows zerodds-rust and
#                                               zerodds-rust-loan (writer)
#   <out>/bench/zerodds_perf_loan               row zerodds-rust-loan (reader),
#                                               where the tree has it
#   <out>/bench/<stack>-roundtrip               the apps of
#                                               tests/perf/dds-roundtrip-bench
#   <out>/bench/hdds-roundtrip                  the HDDS app (a cargo package
#                                               of its own, dds-roundtrip-bench/
#                                               hdds, target <out>/hdds-target)
#   <out>/bench/dust-roundtrip                  the Dust DDS app (a cargo
#                                               package of its own, dds-roundtrip-
#                                               bench/dust, target <out>/dust-target)
#
# Usage: build.sh <zerodds-tree> <out-dir> [<harness-tree>]
#
# <harness-tree> holds the measuring code (the apps, bench_common.hpp,
# zerodds_perf.rs) when it is not <zerodds-tree>: the RC7 baseline measures
# the rc.7 library with the current harness, so the numbers differ by the
# library only. TARGETS limits the CMake targets (e.g. TARGETS=zerodds-roundtrip
# when the vendors' apps are built already). CARGO_BUILD_JOBS limits cargo.
#
# zerodds_perf and zerodds_perf_loan are the bins of tests/perf/zerodds-perf-rust,
# built in a cargo invocation of their own: there zerodds-dcps has the
# features it ships with. In one invocation with zerodds-c-api, or with
# tools/bench-suite (which depends on zerodds-c-api), they would get its
# `rt` and `same-host-shm`, and the C API and the bench-suite bins
# zerodds-wire's `std`, which zerodds-codec turns on. A tree before that
# package (rc.7) has them as examples of zerodds-dcps and zerodds-codec,
# and they are built there as before.
set -euo pipefail

TREE=$(cd "$1" && pwd)
mkdir -p "$2"
OUT=$(cd "$2" && pwd)
HARNESS=$(cd "${3:-$1}" && pwd)
export CARGO_TARGET_DIR="$OUT/target"

PERF=tests/perf/zerodds-perf-rust
# The harness's zerodds_perf.rs: in the package, or in a harness before it
# among the examples of zerodds-dcps.
harness_perf=$HARNESS/$PERF/src/bin/zerodds_perf.rs
[ -f "$harness_perf" ] || harness_perf=$HARNESS/crates/dcps/examples/zerodds_perf.rs
# Where cargo puts the two programs, and whether the tree has the loaned
# take's reader (row `zerodds-rust-loan`): a release before it has no such
# example.
if [ -f "$TREE/$PERF/Cargo.toml" ]; then
    built=$OUT/target/release
    loan=1
elif [ -f "$TREE/crates/codec/examples/zerodds_perf_loan.rs" ]; then
    built=$OUT/target/release/examples
    loan=1
else
    built=$OUT/target/release/examples
    loan=0
fi
# --locked: the tree's Cargo.lock as committed. Without it cargo rewrote a
# stale lock in the speed store's clone (at 7bf8c4fa5d7: 3cbbe443679 had
# dropped proptest from zerodds-amqp-bridge and left its lock entry), and
# the next checkout there stopped on the changed file (pipeline 9025).
(
    cd "$TREE"
    cargo build --locked --release -p zerodds-c-api
    if [ -f "$PERF/Cargo.toml" ]; then
        if [ "$HARNESS" != "$TREE" ]; then
            cp "$harness_perf" "$PERF/src/bin/zerodds_perf.rs"
        fi
        cargo build --locked --release -p zerodds-perf-rust --bin zerodds_perf --bin zerodds_perf_loan
    else
        if [ "$HARNESS" != "$TREE" ]; then
            cp "$harness_perf" crates/dcps/examples/zerodds_perf.rs
        fi
        cargo build --locked --release -p zerodds-dcps --example zerodds_perf
        if [ "$loan" = 1 ]; then
            cargo build --locked --release -p zerodds-codec --example zerodds_perf_loan
        fi
    fi
)
# Beside the apps, where speed.py finds them (--perf-bin) whichever way they
# were built; a zerodds_perf_loan of an earlier build does not stay.
mkdir -p "$OUT/bench"
cp "$built/zerodds_perf" "$OUT/bench/zerodds_perf"
rm -f "$OUT/bench/zerodds_perf_loan"
if [ "$loan" = 1 ]; then
    cp "$built/zerodds_perf_loan" "$OUT/bench/zerodds_perf_loan"
fi

cmake -S "$HARNESS/tests/perf/dds-roundtrip-bench" -B "$OUT/bench" \
    -DCMAKE_BUILD_TYPE=Release \
    -DZERODDS_REPO="$TREE" \
    -DZERODDS_LIB="$OUT/target/release/libzerodds.so" \
    -DZERODDS_BENCH_NOSEC=ON >"$OUT/cmake-configure.log"
# TARGETS without hdds-roundtrip and dust-roundtrip, which are not CMake
# targets.
cmake_targets=""
for t in ${TARGETS:-}; do
    case "$t" in
    hdds-roundtrip | dust-roundtrip) ;;
    *) cmake_targets="$cmake_targets${cmake_targets:+ }$t" ;;
    esac
done
if [ -z "${TARGETS:-}" ] || [ -n "$cmake_targets" ]; then
    # shellcheck disable=SC2086
    cmake --build "$OUT/bench" -j"$(nproc)" ${cmake_targets:+--target $cmake_targets}
fi
# HDDS (and its IDL code generator) from git.hdds.io at the revisions its
# Cargo.toml pins, with its Cargo.lock.
case " ${TARGETS:-hdds-roundtrip} " in
*" hdds-roundtrip "*)
    CARGO_TARGET_DIR="$OUT/hdds-target" \
        cargo build --locked --release --manifest-path "$HARNESS/tests/perf/dds-roundtrip-bench/hdds/Cargo.toml"
    cp "$OUT/hdds-target/release/hdds-roundtrip" "$OUT/bench/hdds-roundtrip"
    ;;
esac
# Dust DDS (and its IDL code generator) from crates.io at the versions its
# Cargo.toml pins, with its Cargo.lock.
case " ${TARGETS:-dust-roundtrip} " in
*" dust-roundtrip "*)
    CARGO_TARGET_DIR="$OUT/dust-target" \
        cargo build --locked --release --manifest-path "$HARNESS/tests/perf/dds-roundtrip-bench/dust/Cargo.toml"
    cp "$OUT/dust-target/release/dust-roundtrip" "$OUT/bench/dust-roundtrip"
    ;;
esac
echo "build.sh: $OUT/bench (the apps, zerodds_perf), $OUT/target/release/libzerodds.so"
