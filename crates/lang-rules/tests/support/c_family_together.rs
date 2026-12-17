// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! The cases of one corpus share of the C and C++ gates through one
//! compiler invocation.
//!
//! `c_corpus_compiles.rs` and `cpp_corpus_compiles.rs` started the compiler
//! once per case, each case in a directory of its own made and removed
//! around it: about 210 invocations per share of the C gate, about 17 per
//! share of the C++ gate. In the weekly run 10304 (job 243315) both C shares,
//! five C++ shares and `every_rpc_corpus_case_compiles` ran into the 25 s of
//! a test while the job stood 26.9 s in its own I/O stall (projector arc 39,
//! K2, #15348).
//!
//! Here the cases of a share are the translation units of one invocation,
//! `<compiler> <flags> …/zd-case-0/<unit> …/zd-case-1/<unit> …`, in one
//! scratch directory. Each unit's only line includes its case's header,
//! which lies beside it, so every case is a translation unit of its own as
//! before: no case sees another's declarations, and nothing collides. A
//! diagnostic names its case by the directory of its file, `…/zd-case-<n>/`
//! (`path:line:column: error:` and the `In file included from` and
//! `required from` lines that lead to it). A case the output of a failed
//! invocation names is compiled again alone, and its verdict and its words
//! are that compile's; the other cases go through one invocation again, as
//! in `rust_corpus_compiles.rs`, because a driver that stopped at a failed
//! unit would have left the units after it unchecked. A failed invocation
//! whose output names no case sends every remaining case through
//! [`compiles`].
//!
//! The GCC driver still starts `cc1` or `cc1plus` once per unit; one driver
//! per share remains of one per case.
//!
//! Included through `#[path = "support/c_family_together.rs"]` by both
//! gates.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::process::Command;

use zerodds_test_build_cache::Scratch;

/// The directory of case `n` in the scratch directory of an invocation is
/// `zd-case-<n>`; a diagnostic names its case by it.
const CASE_DIRECTORY: &str = "zd-case-";

/// How a gate compiles one generated header.
pub struct Toolchain {
    /// The compiler, as `CC` or `CXX` or the spelling found names it.
    pub compiler: String,
    /// Its arguments ahead of the translation units: the flags and the
    /// include paths.
    pub args: Vec<OsString>,
    /// The file name of the generated header in a case's directory.
    pub header: &'static str,
    /// The file name of the translation unit beside it, whose only line is
    /// `#include "<header>"`.
    pub unit: &'static str,
    /// The label of the scratch directories (`Scratch::new`).
    pub label: &'static str,
}

/// One generated header through the compiler, as a consumer includes it;
/// what the compiler said when it does not compile.
pub fn compiles(tool: &Toolchain, source: &str) -> Result<(), String> {
    match invoke(tool, &[(0, source)])? {
        None => Ok(()),
        Some(said) => Err(said),
    }
}

/// The cases `sources` through one invocation; the cases that do not
/// compile, by their index, each with what the compiler said of it alone
/// ([`compiles`]).
///
/// # Errors
/// When a case cannot be written or the compiler cannot be started.
pub fn compiles_together(
    tool: &Toolchain,
    sources: &[String],
) -> Result<BTreeMap<usize, String>, String> {
    let mut failed = BTreeMap::new();
    let mut remaining: Vec<usize> = (0..sources.len()).collect();
    while !remaining.is_empty() {
        let units: Vec<(usize, &str)> = remaining
            .iter()
            .map(|&index| (index, sources[index].as_str()))
            .collect();
        let Some(said) = invoke(tool, &units)? else {
            break;
        };
        let named = cases_named(&said);
        let alone: Vec<usize> = if remaining.iter().any(|index| named.contains(index)) {
            remaining
                .iter()
                .copied()
                .filter(|index| named.contains(index))
                .collect()
        } else {
            remaining.clone()
        };
        for &index in &alone {
            if let Err(why) = compiles(tool, &sources[index]) {
                failed.insert(index, why);
            }
        }
        remaining.retain(|index| !alone.contains(index));
    }
    Ok(failed)
}

/// Writes each of `units` as `zd-case-<n>/<header>` and `zd-case-<n>/<unit>`
/// into a scratch directory and runs the compiler over every unit at once:
/// `None` when it succeeds, else what it said.
///
/// What it said is its standard error, where GCC and Clang write their
/// diagnostics; when that is empty, the exit status and standard output.
fn invoke(tool: &Toolchain, units: &[(usize, &str)]) -> Result<Option<String>, String> {
    let scratch = Scratch::new(tool.label)?;
    let include = format!("#include \"{}\"\n", tool.header);
    let mut command = Command::new(&tool.compiler);
    command.args(&tool.args);
    for &(index, source) in units {
        let dir = scratch.path().join(format!("{CASE_DIRECTORY}{index}"));
        std::fs::create_dir(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
        let header = dir.join(tool.header);
        std::fs::write(&header, source)
            .map_err(|error| format!("{}: {error}", header.display()))?;
        let unit = dir.join(tool.unit);
        std::fs::write(&unit, &include).map_err(|error| format!("{}: {error}", unit.display()))?;
        command.arg(unit);
    }
    let output = command
        .output()
        .map_err(|error| format!("{}: {error}", tool.compiler))?;
    if output.status.success() {
        return Ok(None);
    }
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    if stderr.trim().is_empty() {
        return Ok(Some(format!(
            "{} exited with {} and wrote nothing to standard error\n--- stdout ---\n{}",
            tool.compiler,
            output.status,
            String::from_utf8_lossy(&output.stdout)
        )));
    }
    Ok(Some(stderr))
}

/// The cases the output of an invocation names: every `zd-case-<n>` that
/// stands as a directory of a path in it.
fn cases_named(said: &str) -> BTreeSet<usize> {
    let mut named = BTreeSet::new();
    for (at, _) in said.match_indices(CASE_DIRECTORY) {
        if !said[..at].ends_with(['/', '\\']) {
            continue;
        }
        let after = &said[at + CASE_DIRECTORY.len()..];
        let digits = after.bytes().take_while(u8::is_ascii_digit).count();
        if digits > 0 && after[digits..].starts_with(['/', '\\']) {
            named.extend(after[..digits].parse::<usize>().ok());
        }
    }
    named
}
