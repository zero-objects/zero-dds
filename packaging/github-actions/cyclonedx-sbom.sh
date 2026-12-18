#!/usr/bin/env bash
# packaging/github-actions/cyclonedx-sbom.sh
# The CycloneDX SBOM of a release: one document (CycloneDX 1.6, JSON) per
# crate of the workspace, packed into <out>/zerodds-<version>-sbom.tar.gz.
# release.yml (job sbom) attaches the archive to the GitHub release;
# ci/release-packaging-check.yml (job sbom) runs it before the tag.
#
# Usage:
#   cyclonedx-sbom.sh --version 1.0.0-rc.8 --out DIR
#
# Needs cargo-cyclonedx on PATH (the version release.yml installs), python3,
# git, GNU tar and the network for the crates `cargo metadata` reads.
#
# A crate's document lists the crate and every package it depends on,
# directly or not, with every feature of the workspace on and for every
# target (`--all-features --target all`): the graph `cargo deny
# --all-features check` checks. Dev-dependencies are left out, build
# dependencies stay. The versions are those of Cargo.lock: `cargo metadata
# --locked` refuses a lock the manifests do not match, and the lock is
# compared after the run. Every direct dependency a crate declares from
# crates.io or git (normal or build) must be a component of its document,
# else the script fails.
#
# SOURCE_DATE_EPOCH (default: the time of the checked-out commit) makes the
# output the same on every run: cargo-cyclonedx then writes that time and no
# random serial number, and the archive has sorted names, fixed times and
# owners, and a gzip header without name or time.
set -euo pipefail

usage() { echo "usage: $0 --version <version> --out <dir>" >&2; exit 2; }
VERSION=""
OUT=""
while [ $# -gt 0 ]; do
    case "$1" in
        --version) VERSION="${2:-}"; shift 2 || usage;;
        --out)     OUT="${2:-}";     shift 2 || usage;;
        *) usage;;
    esac
done
[ -n "$VERSION" ] && [ -n "$OUT" ] || usage
command -v cargo-cyclonedx >/dev/null || { echo "cargo-cyclonedx is not on PATH" >&2; exit 1; }

mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"
NAME="zerodds-$VERSION-sbom"
STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
mkdir -p "$STAGE/$NAME"

SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-$(git log -1 --format=%ct)}"
export SOURCE_DATE_EPOCH

cargo metadata --locked --all-features --format-version 1 > /dev/null
cargo cyclonedx --all-features --target all --format json --spec-version 1.6
git diff --exit-code -- Cargo.lock

# cargo-cyclonedx writes <crate>.cdx.json beside each crate's Cargo.toml;
# each one is checked and moved into the archive's directory.
python3 - "$STAGE/$NAME" <<'PY'
import json
import shutil
import subprocess
import sys
from pathlib import Path

dest = Path(sys.argv[1])
meta = json.loads(subprocess.run(
    ["cargo", "metadata", "--no-deps", "--offline", "--format-version", "1"],
    check=True, capture_output=True, text=True).stdout)
faults = []
for package in meta["packages"]:
    name = package["name"]
    doc = Path(package["manifest_path"]).parent / f"{name}.cdx.json"
    if not doc.is_file():
        faults.append(f"{name}: no document at {doc}")
        continue
    bom = json.loads(doc.read_text())
    if bom.get("bomFormat") != "CycloneDX" or \
            bom.get("metadata", {}).get("component", {}).get("name") != name:
        faults.append(f"{name}: {doc} is not the crate's CycloneDX document")
        continue
    components = {c.get("name") for c in bom.get("components", [])}
    for dep in package["dependencies"]:
        if dep["kind"] != "dev" and dep["source"] and dep["name"] not in components:
            faults.append(f"{name}: its dependency {dep['name']} is not in the document")
    shutil.move(str(doc), str(dest / doc.name))
for fault in faults:
    print(f"::error::{fault}")
print(f"{len(meta['packages'])} crates, {len(faults)} faults")
sys.exit(1 if faults else 0)
PY

tar -C "$STAGE" --sort=name --mtime="@$SOURCE_DATE_EPOCH" \
    --owner=0 --group=0 --numeric-owner -cf - "$NAME" | gzip -n -9 > "$OUT/$NAME.tar.gz"
echo "$OUT/$NAME.tar.gz: $(find "$STAGE/$NAME" -type f | wc -l | tr -d ' ') documents"
