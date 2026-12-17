// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! The whole interop corpus through a C compiler.
//!
//! The six oldest columns got their corpus compile gate back after the
//! `idl-<lang>` crates were folded into `lang-rules`; the C column never
//! had one, and nothing measured its generated source over the corpus.
//! This is that gate: every case renders through
//! `generate::source(…, Language::C, …)` — the declarations and the
//! codec — behind the preamble `zerodds-idlc` writes for C, and goes
//! through the compiler with the flags `tools/wireprobe/wireprobe-zerodds-c`
//! compiles the measured C column with, minus the link step.
//!
//! ## One compiler invocation per share
//!
//! The cases of a share go through one invocation, each case a translation
//! unit of its own whose only line includes its header
//! (`support/c_family_together.rs`), where a share started the compiler
//! once per case, about 210 times, each in a directory made and removed
//! around it. In the weekly run 10304 both shares ran into the 25 s of a
//! test (projector arc 39, K2, #15348). A case the compiler's output names
//! is compiled again alone, and its verdict is that compile's.
//!
//! Nothing is precompiled here, as `cpp_corpus_compiles.rs` precompiles its
//! prelude: `zerodds_wire.h` includes only `<stdbool.h>`, `<stddef.h>` and
//! `<stdint.h>`, and a case took about 20 ms, rendering included, on the
//! Linux test host (8.2 s for the corpus, one invocation per case) where a
//! C++ case took about 0.4 s. What a precompiled `zerodds_wire.h` would save
//! of the 20 ms has not been measured.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::print_stderr,
    clippy::unwrap_used
)]

#[path = "support/corpus_frontend.rs"]
mod corpus_frontend;

use std::ffi::OsString;
use std::process::Command;

use zerodds_ast::Ast;
use zerodds_ast_layout::{Encoding, Endianness, LayoutKey};
use zerodds_lang_cst::Language;

#[path = "support/c_family_together.rs"]
mod c_family_together;
#[path = "support/corpus.rs"]
mod corpus_harness;

use c_family_together::{Toolchain, compiles, compiles_together};

/// IDL in, one C header out — naming the layer that refused instead of
/// panicking.
fn try_generate(idl: &str, origin: &str) -> Result<String, String> {
    let parsed = zerodds_idl_parse::parse(idl);
    if !parsed.diagnostics().is_empty() {
        return Err(format!("parse: {:?}", parsed.diagnostics()));
    }
    let lowered = zerodds_idl_lower::lower(&parsed.syntax(), origin);
    if !lowered.diagnostics.is_empty() {
        return Err(format!("lower: {:?}", lowered.diagnostics));
    }
    let mut ast: Ast = lowered.ast;
    let report = ast
        .resolve_all_by_name()
        .map_err(|error| format!("resolve: {error:?}"))?;
    if !report.is_clean() {
        return Err(format!("resolve: broken references {:?}", report.broken));
    }
    let body = zerodds_lang_rules::generate::source(
        &ast,
        Language::C,
        LayoutKey::data(Encoding::PlainCdr2, Endianness::Little),
    )
    .map_err(|error| format!("generate: {error:?}"))?;
    // `tools/idlc/src/generate.rs::preamble` for C.
    Ok(format!(
        "#ifndef ZD_GEN_H\n#define ZD_GEN_H\n#include \"zerodds_wire.h\"\n\
         #define ZD_ENDIANNESS ZDW_LITTLE\n{body}\n#endif\n"
    ))
}

// -- the corpus ----------------------------------------------------------

/// How many corpus cases have to reach the compiler for this gate to
/// mean anything: a generator that refused everything would otherwise
/// pass it.
const MUST_RENDER: usize = 350;

/// The names the C column itself refuses, each with the reason. A list
/// and not a filter, as in the C++ gate: a case here that starts
/// rendering fails.
///
/// None: the three cases with a structure without members
/// (`empty-struct`, `empty-struct-as-base`, `empty-struct-in-sequence`)
/// were refused until the column gave such a structure a member that
/// stands in for none and is not serialized
/// (`zerodds_lang_rules::adapter::c::EMPTY_PLACEHOLDER`; C23 §6.7.2.1p8
/// leaves a structure with no named member undefined), and they compile
/// under `-Wpedantic -Werror` here.
const REFUSED: &[(&str, &str)] = &[];

/// The cases whose generated C a C compiler rejects, each with the
/// message it answers. A list and not a filter: a case here that starts
/// compiling fails, so an entry cannot outlive its defect.
const DOES_NOT_COMPILE: &[(&str, &str)] = &[];

// -- the compiler --------------------------------------------------------

/// The C compiler: `CC` first, otherwise the first of the usual
/// spellings that answers `--version`.
fn compiler() -> Option<String> {
    if let Ok(chosen) = std::env::var("CC") {
        return Some(chosen);
    }
    ["cc", "gcc", "clang"]
        .iter()
        .find(|candidate| {
            Command::new(candidate)
                .arg("--version")
                .output()
                .is_ok_and(|out| out.status.success())
        })
        .map(|found| (*found).to_string())
}

/// The flag set `tools/wireprobe/wireprobe-zerodds-c` compiles the measured
/// C column with, minus the link step.
const FLAGS: [&str; 8] = [
    "-std=c99",
    "-fsyntax-only",
    "-Wall",
    "-Wextra",
    "-Wpedantic",
    "-Wconversion",
    "-Wsign-conversion",
    "-Werror",
];

/// The C compiler `cc` with [`FLAGS`] and the C runtime on the include
/// path; a case is the header `gen.h` and the unit `tu.c` that includes it,
/// as a consumer includes it. The unit finds `gen.h` in its own directory.
fn toolchain(cc: &str) -> Toolchain {
    let mut args: Vec<OsString> = FLAGS.iter().map(OsString::from).collect();
    let mut runtime = OsString::from("-I");
    runtime.push(corpus_harness::repository_root().join("runtime/c/include"));
    args.push(runtime);
    Toolchain {
        compiler: cc.to_string(),
        args,
        header: "gen.h",
        unit: "tu.c",
        label: "c-corpus",
    }
}

#[test]
fn the_compiler_check_catches_a_deliberate_error() {
    // Without this, a green result below could come from a compiler that
    // accepts anything, or from a harness that never ran one.
    let Some(cc) = compiler() else {
        eprintln!("SKIPPED: no C compiler on the path.");
        return;
    };
    let tool = toolchain(&cc);
    let bad = "struct S { NoSuchTypeExists x; };\n";
    let why = compiles(&tool, bad).expect_err("the compiler accepted a bad header");
    assert!(why.contains("NoSuchTypeExists"), "{why}");
    let good = "struct S { int x; };\n";
    compiles(&tool, good).expect("the compiler rejected a good header");
    // And through one invocation, the way the corpus goes: the bad case is
    // named with its own error, and the good ones beside it, which declare
    // the same `S` in units of their own, are not.
    let together = compiles_together(
        &tool,
        &[good.to_string(), bad.to_string(), good.to_string()],
    )
    .expect("the cases are written and the compiler starts");
    assert_eq!(
        together.keys().copied().collect::<Vec<_>>(),
        [1],
        "{together:#?}"
    );
    assert!(together[&1].contains("NoSuchTypeExists"), "{together:#?}");
}

/// The whole corpus through the C compiler: every case renders or is
/// refused as listed, and the cases of `share` (of `shares`) compile, all
/// through one invocation (`c_family_together::compiles_together`). One
/// invocation per case took 8.2 s for the corpus on the Linux test host.
///
/// Every case renders in every share: the refusal list and `MUST_RENDER`
/// hold over the whole corpus.
fn every_corpus_case_that_renders_also_compiles(share: usize, shares: usize) {
    let Some(cc) = compiler() else {
        eprintln!("SKIPPED: no C compiler on the path.");
        return;
    };
    let tool = toolchain(&cc);
    let mut failures = Vec::new();
    let mut unexpectedly_fine = Vec::new();
    let mut frontend = Vec::new();
    let mut rendered = 0_usize;
    let mut names = Vec::new();
    let mut texts = Vec::new();
    for (position, (name, path)) in corpus_harness::corpus().into_iter().enumerate() {
        let source = std::fs::read_to_string(&path).expect("a corpus source");
        if !corpus_frontend::accepts(&source, &path.display().to_string()) {
            continue;
        }
        let refused = REFUSED.iter().find(|(case, _)| *case == name);
        let text = match (try_generate(&source, &path.display().to_string()), refused) {
            (Ok(text), None) => text,
            (Ok(_), Some((case, why))) => {
                unexpectedly_fine.push(format!("{case}: renders now, but is listed as {why}"));
                continue;
            }
            (Err(why), None) => {
                // `parse` and `lower` are the frontend's and the same for
                // every column; anything later is this column's.
                if why.starts_with("parse:") || why.starts_with("lower:") {
                    frontend.push(format!("{name}: {why}"));
                } else {
                    failures.push(format!("{name}: {why}"));
                }
                continue;
            }
            (Err(why), Some((case, reason))) => {
                // Refused, and for the reason listed: a refusal for
                // another reason is a failure of its own.
                if !why.contains(reason) {
                    failures.push(format!("{case}: refused, but not as {reason}: {why}"));
                }
                continue;
            }
        };
        rendered += 1;
        if position % shares != share {
            continue;
        }
        names.push(name);
        texts.push(text);
    }
    let checked = texts.len();
    let failed =
        compiles_together(&tool, &texts).expect("the cases are written and the compiler starts");
    for (index, name) in names.iter().enumerate() {
        let known = DOES_NOT_COMPILE
            .iter()
            .find(|(case, _)| *case == name.as_str());
        match (failed.get(&index), known) {
            (None, None) | (Some(_), Some(_)) => {}
            (None, Some((case, why))) => {
                unexpectedly_fine.push(format!("{case}: compiles now, but is listed as {why}"));
            }
            (Some(why), None) => failures.push(format!("{name}: {why}")),
        }
    }
    eprintln!(
        "{checked} corpus case(s) reached C; {} failed unexpectedly",
        failures.len()
    );
    if !frontend.is_empty() {
        eprintln!(
            "{} corpus case(s) the frontend refuses, so C never saw them:\n{frontend:#?}",
            frontend.len()
        );
    }
    assert!(
        failures.is_empty(),
        "{} of {checked} did not compile:\n{failures:#?}",
        failures.len()
    );
    assert!(unexpectedly_fine.is_empty(), "{unexpectedly_fine:#?}");
    assert!(
        rendered >= MUST_RENDER,
        "only {rendered} corpus cases rendered; the gate says nothing \
         below {MUST_RENDER}"
    );
}

/// Every corpus case that renders compiles under the C compiler.
///
/// The corpus in 2 shares, each within the 25 s a test has
/// (projector #5601, "Crate tier"); the shares
/// together are every case. `#[ignore]`: the crate tier has no
/// toolchain for it; the weekly `integration-codegen` job runs them
/// with the toolchain, eight shares at a time.
mod every_corpus_case_that_renders_also_compiles_shares {
    #[test]
    #[ignore = "a half of the corpus through the C compiler; runs in integration-codegen"]
    fn share_01() {
        super::every_corpus_case_that_renders_also_compiles(0, 2);
    }

    #[test]
    #[ignore = "a half of the corpus through the C compiler; runs in integration-codegen"]
    fn share_02() {
        super::every_corpus_case_that_renders_also_compiles(1, 2);
    }
}
