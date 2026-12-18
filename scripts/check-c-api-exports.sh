#!/usr/bin/env bash
# The exported symbols of the C library after the split of zerodds-c-api
# (GitHub #80, way L3): zerodds-c-api is a cdylib and staticlib with no code
# of its own, over the rlib zerodds-c-ffi that holds every `extern "C"`
# function. A cdylib exports the C-level symbols of the crates it links,
# and a staticlib carries their object code; whether the split library
# exports what the library before the split exported is measured here, not
# assumed.
#
#   bash scripts/check-c-api-exports.sh                      # baseline HEAD^
#   bash scripts/check-c-api-exports.sh --baseline <rev>     # another baseline
#   bash scripts/check-c-api-exports.sh --features security  # both builds with it
#   bash scripts/check-c-api-exports.sh --release            # release profile
#   bash scripts/check-c-api-exports.sh --workspace          # and the workspace steps
#
# Steps, each reported:
#   1. `cargo build --locked -p zerodds-c-api` of this checkout and of the
#      baseline (a detached git worktree), each in a target directory of its
#      own under $WORK (default: target/c-api-exports);
#   2. the defined dynamic symbols of the shared library (Linux:
#      `nm -D --defined-only libzerodds.so`; macOS: `nm -gU libzerodds.dylib`)
#      and the defined `zerodds_*` text symbols of `libzerodds.a`, of both
#      builds: a symbol the baseline exports and the split does not fails;
#      one the split adds is reported;
#   3. the functions `include/zerodds.h` declares against the split's shared
#      library (reported; the header lists every function whatever the
#      features, so one behind a feature the build lacks is reported as
#      such);
#   4. the `#[no_mangle]` functions of crates/zerodds-c-ffi/src against the
#      split's shared library (reported, as 3);
#   5. no Rust library named `zerodds` from `cargo build -p zerodds-c-api`
#      (`libzerodds*.rlib` in the split's target directory fails);
#   6. with --workspace: `cargo build --locked --workspace` and
#      `cargo doc --locked --workspace --no-deps` of this checkout in the
#      split's target directory; an "output filename collision" or a
#      "document output filename collision" in their output fails.
#
# Exit 0 when every failing condition above is absent. The lists are written
# to $WORK/*.txt.
set -euo pipefail
export LC_ALL=C

baseline="HEAD^"
features=""
profile="debug"
workspace=0
while [ $# -gt 0 ]; do
  case "$1" in
    --baseline) baseline="$2"; shift 2 ;;
    --features) features="$2"; shift 2 ;;
    --release) profile="release"; shift ;;
    --workspace) workspace=1; shift ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done

root="$(git rev-parse --show-toplevel)"
work="${WORK:-$root/target/c-api-exports}"
mkdir -p "$work"
base_src="$work/baseline-src"
build_args=(--locked -p zerodds-c-api)
[ -n "$features" ] && build_args+=(--features "$features")
[ "$profile" = "release" ] && build_args+=(--release)

case "$(uname -s)" in
  Darwin) shared="libzerodds.dylib" ;;
  *) shared="libzerodds.so" ;;
esac

cleanup() {
  if [ -d "$base_src" ]; then
    git -C "$root" worktree remove --force "$base_src" >/dev/null 2>&1 || true
  fi
}
trap cleanup EXIT

dynamic_symbols() { # <shared library>
  case "$(uname -s)" in
    Darwin) nm -gU "$1" | awk 'NF >= 3 {print $3}' | sed 's/^_//' | sort -u ;;
    *) nm -D --defined-only "$1" | awk 'NF >= 3 {print $3}' | sort -u ;;
  esac
}

static_symbols() { # <static library>
  case "$(uname -s)" in
    Darwin) nm -gU "$1" 2>/dev/null | awk '$2 == "T" {print $3}' | sed 's/^_//' ;;
    *) nm --defined-only "$1" 2>/dev/null | awk '$2 == "T" {print $3}' ;;
  esac | { grep '^zerodds_' || true; } | sort -u
}

failed=0
fail() { echo "FAIL: $*"; failed=1; }

echo "== 1. build: this checkout ($(git -C "$root" rev-parse --short HEAD)), features '${features:-default}', $profile"
(cd "$root" && CARGO_TARGET_DIR="$work/target-split" cargo build "${build_args[@]}")
echo "== 1. build: baseline $baseline ($(git -C "$root" rev-parse --short "$baseline"))"
cleanup
git -C "$root" worktree add --detach "$base_src" "$baseline" >/dev/null
(cd "$base_src" && CARGO_TARGET_DIR="$work/target-baseline" cargo build "${build_args[@]}")

split_dir="$work/target-split/$profile"
base_dir="$work/target-baseline/$profile"
for dir in "$split_dir" "$base_dir"; do
  [ -f "$dir/$shared" ] || fail "no $dir/$shared"
  [ -f "$dir/libzerodds.a" ] || fail "no $dir/libzerodds.a"
done
[ "$failed" -eq 0 ] || exit 1

echo "== 2. exported symbols, baseline against split"
dynamic_symbols "$base_dir/$shared" > "$work/dynamic-baseline.txt"
dynamic_symbols "$split_dir/$shared" > "$work/dynamic-split.txt"
static_symbols "$base_dir/libzerodds.a" > "$work/static-baseline.txt"
static_symbols "$split_dir/libzerodds.a" > "$work/static-split.txt"
for kind in dynamic static; do
  comm -23 "$work/$kind-baseline.txt" "$work/$kind-split.txt" > "$work/$kind-missing.txt"
  comm -13 "$work/$kind-baseline.txt" "$work/$kind-split.txt" > "$work/$kind-added.txt"
  echo "$kind: baseline $(wc -l < "$work/$kind-baseline.txt"), split $(wc -l < "$work/$kind-split.txt"), missing $(wc -l < "$work/$kind-missing.txt"), added $(wc -l < "$work/$kind-added.txt")"
  if [ -s "$work/$kind-missing.txt" ]; then
    fail "$kind symbols of the baseline the split does not export ($work/$kind-missing.txt):"
    head -20 "$work/$kind-missing.txt"
  fi
  if [ -s "$work/$kind-added.txt" ]; then
    echo "$kind symbols the split adds ($work/$kind-added.txt):"
    head -20 "$work/$kind-added.txt"
  fi
done
echo "zerodds_* in the split shared library: $(grep -c '^zerodds_' "$work/dynamic-split.txt" || true)"

echo "== 3. include/zerodds.h against the split shared library"
{ grep -vE '^[[:space:]]*(//|\*|/\*|#)' "$root/crates/zerodds-c-api/include/zerodds.h" || true; } \
  | { grep -oE '[[:space:]*]zerodds_[A-Za-z0-9_]+\(' || true; } | sed -E 's/^[[:space:]*]//; s/\($//' \
  | sort -u > "$work/header.txt"
comm -23 "$work/header.txt" "$work/dynamic-split.txt" > "$work/header-not-exported.txt"
echo "declared $(wc -l < "$work/header.txt"), not exported $(wc -l < "$work/header-not-exported.txt") (features '${features:-default}')"
head -40 "$work/header-not-exported.txt"

echo "== 4. #[no_mangle] functions of crates/zerodds-c-ffi/src against the split shared library"
{ grep -rhA3 -E '#\[(unsafe\()?no_mangle' "$root/crates/zerodds-c-ffi/src" || true; } \
  | { grep -vE '^[[:space:]]*//' || true; } | { grep -oE 'extern "C" fn [A-Za-z0-9_]+' || true; } | awk '{print $4}' | sort -u > "$work/no-mangle.txt"
comm -23 "$work/no-mangle.txt" "$work/dynamic-split.txt" > "$work/no-mangle-not-exported.txt"
echo "no_mangle $(wc -l < "$work/no-mangle.txt"), not exported $(wc -l < "$work/no-mangle-not-exported.txt") (a function behind a feature the build lacks is among them)"
head -40 "$work/no-mangle-not-exported.txt"

echo "== 5. no Rust library named zerodds"
rlibs="$(find "$work/target-split/$profile" -name 'libzerodds.rlib' -o -name 'libzerodds-*.rlib' | head -5)"
if [ -n "$rlibs" ]; then
  fail "an rlib named zerodds: $rlibs"
else
  echo "none"
fi

if [ "$workspace" -eq 1 ]; then
  echo "== 6. cargo build --workspace, cargo doc --workspace"
  (cd "$root" && CARGO_TARGET_DIR="$work/target-split" cargo build --locked --workspace 2>&1) \
    | tee "$work/workspace-build.log" | tail -3
  (cd "$root" && CARGO_TARGET_DIR="$work/target-split" cargo doc --locked --workspace --no-deps 2>&1) \
    | tee "$work/workspace-doc.log" | tail -3
  if grep -n "filename collision" "$work/workspace-build.log" "$work/workspace-doc.log"; then
    fail "a filename collision"
  fi
fi

if [ "$failed" -ne 0 ]; then
  echo "c-api exports: FAILED"
  exit 1
fi
echo "c-api exports: the split exports every symbol of the baseline"
