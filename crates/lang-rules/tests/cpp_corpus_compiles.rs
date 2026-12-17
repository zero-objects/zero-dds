// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! The whole interop corpus, as C++, through a C++ compiler.
//!
//! The counterpart of the `every_corpus_case_that_renders_also_compiles`
//! that `swift_end_to_end.rs`, `go_end_to_end.rs` and eight more carry.
//! The C++ column had none: the six
//! oldest columns lost theirs when `zerodds-idl-<lang>` was removed, and
//! that the pipeline job which would have caught it calls a package that
//! no longer exists.
//!
//! A snapshot says the emitter produced the text it produced last time.
//! It does not say the text is C++, that every name in it resolves, or
//! that a member's type is complete where the standard requires it to
//! be — `std::array<T, N>` and a by-value member both require `T`
//! complete, and an emitter that orders its declarations wrongly
//! produces a header no consumer can include.
//!
//! The header is compiled the way a consumer includes it: a translation
//! unit whose only line is `#include "zd_types.hpp"`, under the flag set
//! `tools/wireprobe/wireprobe-zerodds-cpp` compiles the measured column
//! with. `-fsyntax-only` and no link step, because what is in question is
//! the header and not a program.
//!
//! ## One invocation per share, behind a precompiled prelude
//!
//! The cases of a share go through one compiler invocation, each case a
//! translation unit of its own whose only line includes its header
//! (`support/c_family_together.rs`), where a share started the compiler
//! once per case: about 0.4 s a case on the Linux test host, 162 s for the
//! corpus. In the weekly run 10304 five shares and
//! `every_rpc_corpus_case_compiles` ran into the 25 s of a test (projector
//! arc 39, K2, #15348). A case the compiler's output names is compiled
//! again alone, and its verdict is that compile's.
//!
//! Every generated header begins, after its `#pragma once`, with the same
//! include lines, `adapter::cpp::includes()`: seven standard headers,
//! `zerodds/map.hpp` and `zerodds/wire.hpp`, parsed again for every case.
//! Those lines are the prelude ([`prelude`]). It is precompiled once per
//! content (`zerodds_test_build_cache::build_once`; the key is the
//! compiler's version text and installation, [`FLAGS`], the prelude and
//! `runtime/cpp/include`), and every unit is compiled behind it. The
//! header's own include lines then find the guards of those headers
//! defined and add nothing, so a unit sees the same declarations in the
//! same order as before. A header that does not begin with the prelude is
//! a failure of its own ([`begins_with_prelude`]): the precompiled lines
//! would stand in for includes it does not have.
//!
//! The `#include <dds/rpc.hpp>` of an RPC header stands after its data
//! declarations and is not part of the prelude; each unit reads it where
//! the header puts it.
//!
//! The prelude is compiled against a copy of `runtime/cpp/include` in the
//! cache (`zerodds_test_build_cache::copy_tree`), and the units use that
//! copy: Clang records the paths and modification times of a precompiled
//! header's inputs and refuses the header once one of them changes, which
//! a checkout's files do on every `git checkout`.
//!
//! `print_stderr` is allowed here on purpose: a skipped compiler check
//! and a frontend refusal both have to be *said*, and standard error is
//! the channel a passing test does not otherwise use.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::print_stderr,
    clippy::unwrap_used
)]

#[path = "support/corpus_frontend.rs"]
mod corpus_frontend;

use std::ffi::OsString;
use std::path::Path;
use std::process::Command;

use zerodds_ast::Ast;
use zerodds_lang_rules::adapter::interface::ServiceMapping;
use zerodds_lang_rules::rule::cpp;
use zerodds_lang_rules::{ModelGraph, apply};
use zerodds_test_build_cache::{Key, build_once, copy_tree, run};

#[path = "support/c_family_together.rs"]
mod c_family_together;
#[path = "support/corpus.rs"]
mod corpus_harness;

use c_family_together::{Toolchain, compiles, compiles_together};

/// IDL in, one C++ header out — naming the layer that refused instead of
/// panicking.
///
/// The declarations and the RPC binding of DDS-RPC 1.0 §7.11.1 after
/// them, which is the pair `zerodds_lang_rules::generate::declarations`
/// assembles for `Language::Cpp`, wrapped in the file the C++ generator
/// writes: `#pragma once` and `adapter::cpp::includes()`.
fn try_generate(idl: &str, origin: &str) -> Result<String, String> {
    try_generate_with(idl, origin, ServiceMapping::Basic)
}

/// [`try_generate`] for the given service mapping.
fn try_generate_with(idl: &str, origin: &str, mapping: ServiceMapping) -> Result<String, String> {
    let _native = zerodds_lang_rules::adapter::cpp::CppMappingScope::enter(
        zerodds_lang_rules::adapter::cpp::CppMapping::Native,
    );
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
    let model = ModelGraph::of(&ast);
    let applied = apply(&model, &cpp::catalogue()).map_err(|error| format!("apply: {error}"))?;
    let mut decls = zerodds_lang_rules::adapter::cpp::cpp_items(&ast, &applied)
        .map_err(|error| format!("materialise: {error}"))?;
    decls.extend(
        zerodds_lang_rules::emit::interface_cpp::cpp_interface_items_with(&ast, mapping)
            .map_err(|error| format!("materialise: {error}"))?,
    );
    Ok(zerodds_lang_render::cpp::file(
        &zerodds_lang_cst::cpp::File {
            doc: zerodds_lang_cst::common::Doc::none(),
            pragma_once: true,
            includes: zerodds_lang_rules::adapter::cpp::includes(),
            decls,
        },
    ))
}

// -- the corpus ----------------------------------------------------------
/// How many corpus cases have to reach the compiler for this gate to
/// mean anything.
///
/// What would make it vacuous is a generator that refused everything,
/// and this is the number that stops it. 418 cases render today.
const MUST_RENDER: usize = 350;

/// The names the C++ column itself refuses, each with the reason.
///
/// A list and not a filter: a case on it that starts rendering fails
/// too — an exemption nothing checks is an exemption that outlives its
/// cause.
const REFUSED: &[(&str, &str)] = &[];

/// The cases whose generated C++ a C++ compiler rejects, each with the
/// message it answers.
///
/// The same list-and-not-a-filter rule: a case here that starts
/// compiling fails, so the entry cannot outlive the defect. Every one
/// names the compiler's own text.
///
/// A by-value array cycle is now rejected by the production frontend
/// before this compiler gate, through `corpus_frontend`.
///
/// `recursive-optional-external` was a second entry and is not one any
/// more. An `@external` member is a `std::shared_ptr<T>` since the C++
/// column was given the indirection XTypes 1.3 Table 21 asks for
/// (`crates/lang-rules/tests/external_is_an_indirection.rs`), and a
/// `std::shared_ptr` is complete whatever it points at. The fix landed
/// after this file did and did not reach the list here, so the entry
/// outlived its cause — which is the failure this list is shaped to
/// produce, and it produced it: g++ 14.2.0, clang 19.1.7 and Apple clang
/// 21.0.0 all accept the case today.
// Array cycles are frontend refusals, not successful compiler checks.
const DOES_NOT_COMPILE: &[(&str, &str)] = &[];

// -- the compiler --------------------------------------------------------

/// The C++ compiler to use, or `None` where there is none.
///
/// `CXX` first, so a host with several says which; otherwise the first
/// of the three usual spellings that answers `--version`.
fn compiler() -> Option<String> {
    if let Ok(chosen) = std::env::var("CXX") {
        return Some(chosen);
    }
    ["c++", "g++", "clang++"]
        .iter()
        .find(|candidate| {
            Command::new(candidate)
                .arg("--version")
                .output()
                .is_ok_and(|out| out.status.success())
        })
        .map(|found| (*found).to_string())
}

/// The flag set `tools/wireprobe/wireprobe-zerodds-cpp` compiles the
/// measured C++ column with, minus the link step; the prelude is
/// precompiled under the same set.
const FLAGS: [&str; 4] = ["-std=c++20", "-Wall", "-Wextra", "-Werror"];

/// The file name of the prelude, in the cache entry of its sources and in
/// the entry of its precompiled form, beside `zd_prelude.hpp.gch`.
const PRELUDE: &str = "zd_prelude.hpp";

/// What GCC reads in place of the precompiled prelude when it cannot use
/// `zd_prelude.hpp.gch`: an error and not the prelude's lines, so a gate
/// whose precompiled header goes unused fails, `-Winvalid-pch` naming why,
/// rather than turning slow unseen.
const NOT_PRECOMPILED: &str = "#error \"zd_prelude.hpp.gch beside this file was not used \
                               (-Winvalid-pch above says why)\"\n";

/// The include lines every generated header begins with after its
/// `#pragma once`, written by the renderer that writes the header:
/// `adapter::cpp::includes()`.
fn prelude() -> String {
    zerodds_lang_render::cpp::file(&zerodds_lang_cst::cpp::File {
        doc: zerodds_lang_cst::common::Doc::none(),
        pragma_once: false,
        includes: zerodds_lang_rules::adapter::cpp::includes(),
        decls: Vec::new(),
    })
}

/// Whether `header` is `#pragma once` and then the lines of `prelude`, so
/// that the precompiled prelude stands for the header's own first lines.
fn begins_with_prelude(header: &str, prelude: &str) -> bool {
    header
        .strip_prefix("#pragma once\n\n")
        .and_then(|rest| rest.strip_prefix(prelude.trim_end()))
        .is_some_and(|after| after.is_empty() || after.starts_with('\n'))
}

/// The name of the cache entry `entry` is, which names its content.
fn entry_name(entry: &Path) -> String {
    entry
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The C++ compiler `cxx` with [`FLAGS`], `-fsyntax-only` and the
/// precompiled prelude; a case is the header `zd_types.hpp` and the unit
/// `tu.cpp` that includes it, as a consumer includes it. The unit finds
/// `zd_types.hpp` in its own directory.
///
/// A translation unit of one `#include` and not the header on the command
/// line: a header compiled as a main file warns about its own
/// `#pragma once`, which under `-Werror` is an error about the harness
/// rather than about the generated code.
///
/// The prelude and its precompiled form are built once per content
/// (`build_once`): first `runtime/cpp/include` copied beside the prelude,
/// keyed by the prelude and the tree; then the prelude compiled with
/// `-x c++-header` against that copy, keyed by `cxx --version`, the
/// installation of `cxx`, [`FLAGS`] and the first entry. GCC takes it by
/// `-include <entry>/zd_prelude.hpp`, finding `zd_prelude.hpp.gch` beside
/// it ([`NOT_PRECOMPILED`] when it does not use it); Clang by
/// `-include-pch`, and refuses one it cannot use.
///
/// # Errors
/// When `cxx --version` fails, the copy cannot be made or the prelude does
/// not compile: the command and what it said.
fn toolchain(cxx: &str) -> Result<Toolchain, String> {
    let runtime = corpus_harness::repository_root().join("runtime/cpp/include");
    let text = prelude();
    let mut key = Key::new("cpp-corpus-prelude");
    key.text(PRELUDE, &text).tree(&runtime);
    let sources = build_once(&key, |dir| {
        copy_tree(&runtime, &dir.join("include"))?;
        std::fs::write(dir.join(PRELUDE), &text).map_err(|error| error.to_string())
    })?;
    let mut include = OsString::from("-I");
    include.push(sources.join("include"));

    let version = run(Command::new(cxx).arg("--version"))?.stdout;
    let clang = String::from_utf8_lossy(&version).contains("clang");
    let mut key = Key::new("cpp-corpus-pch");
    key.text(&format!("{cxx} --version"), &version)
        .program(cxx)
        .text("flags", FLAGS.join(" "))
        .text("sources", entry_name(&sources));
    let precompiled = build_once(&key, |dir| {
        run(Command::new(cxx)
            .args(FLAGS)
            .arg(&include)
            .args(["-x", "c++-header"])
            .arg(sources.join(PRELUDE))
            .arg("-o")
            .arg(dir.join(format!("{PRELUDE}.gch"))))?;
        std::fs::write(dir.join(PRELUDE), NOT_PRECOMPILED).map_err(|error| error.to_string())
    })?;

    let mut args: Vec<OsString> = FLAGS.iter().map(OsString::from).collect();
    args.push("-fsyntax-only".into());
    args.push(include);
    if clang {
        args.push("-include-pch".into());
        args.push(precompiled.join(format!("{PRELUDE}.gch")).into_os_string());
    } else {
        args.push("-Winvalid-pch".into());
        args.push("-include".into());
        args.push(precompiled.join(PRELUDE).into_os_string());
    }
    Ok(Toolchain {
        compiler: cxx.to_string(),
        args,
        header: "zd_types.hpp",
        unit: "tu.cpp",
        label: "cpp-corpus",
    })
}

#[test]
fn idl4cpp_2_1_the_compiler_check_catches_a_deliberate_error() {
    // Without this, a green result below could come from a compiler that
    // accepts anything — or from a harness that never ran one.
    let Some(cxx) = compiler() else {
        eprintln!("SKIPPED: no C++ compiler on the path.");
        return;
    };
    let tool = toolchain(&cxx).expect("the prelude precompiles");
    let bad = "#pragma once\nstruct S { NoSuchTypeExists x; };\n";
    let why = compiles(&tool, bad).expect_err("the compiler accepted a bad header");
    assert!(why.contains("NoSuchTypeExists"), "{why}");
    // And a good one passes, so the check is not simply always red.
    let good = "#pragma once\nstruct S { int x; };\n";
    compiles(&tool, good).expect("the compiler rejected a good header");
    // A header of the corpus's form, the prelude and then declarations that
    // use what it includes, passes behind the precompiled prelude.
    let prelude = prelude();
    let shaped = format!(
        "#pragma once\n\n{prelude}struct T {{ std::optional<std::string> s; \
         zerodds::wire::Float128 wide; }};\n"
    );
    assert!(begins_with_prelude(&shaped, &prelude), "{shaped}");
    assert!(!begins_with_prelude(good, &prelude));
    compiles(&tool, &shaped).expect("the compiler rejected a header of the corpus's form");
    // And through one invocation, the way the corpus goes: the bad case is
    // named with its own error, and the good ones beside it, which declare
    // the same `S` in units of their own, are not.
    let together = compiles_together(
        &tool,
        &[good.to_string(), bad.to_string(), shaped, good.to_string()],
    )
    .expect("the cases are written and the compiler starts");
    assert_eq!(
        together.keys().copied().collect::<Vec<_>>(),
        [1],
        "{together:#?}"
    );
    assert!(together[&1].contains("NoSuchTypeExists"), "{together:#?}");
}

/// The whole corpus through the C++ compiler: every case renders or is
/// refused as listed, and the cases of `share` (of `shares`) compile, all
/// through one invocation behind the precompiled prelude
/// (`c_family_together::compiles_together`).
///
/// Every case renders in every share: the refusal lists and `MUST_RENDER`
/// hold over the whole corpus.
fn every_corpus_case_that_renders_also_compiles(share: usize, shares: usize) {
    let Some(cxx) = compiler() else {
        eprintln!("SKIPPED: no C++ compiler on the path.");
        return;
    };
    let tool = toolchain(&cxx).expect("the prelude precompiles");
    let prelude = prelude();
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
                // The stage that refused is what decides whose failure it
                // is. `parse` and `lower` are the frontend's and are the
                // same for every column.
                if why.starts_with("parse:") || why.starts_with("lower:") {
                    frontend.push(format!("{name}: {why}"));
                } else {
                    failures.push(format!("{name}: {why}"));
                }
                continue;
            }
            (Err(_), Some(_)) => continue,
        };
        rendered += 1;
        if position % shares != share {
            continue;
        }
        if !begins_with_prelude(&text, &prelude) {
            failures.push(format!(
                "{name}: the header does not begin with the precompiled prelude\n{prelude}"
            ));
            continue;
        }
        names.push(name);
        texts.push(text);
    }
    let checked = names.len();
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
        "{checked} corpus case(s) reached C++; {} failed unexpectedly",
        failures.len()
    );
    if !frontend.is_empty() {
        eprintln!(
            "{} corpus case(s) the frontend refuses, so C++ never saw them:\n{frontend:#?}",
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
        "only {rendered} corpus cases rendered; the gate says nothing below {MUST_RENDER}"
    );
}

/// The RPC corpus — interfaces, under both service mappings — through the
/// C++ compiler, the cases through one invocation behind the precompiled
/// prelude. The data corpus above has no `interface` in it, so nothing
/// there compiles the RPC binding.
///
/// Not `#[ignore]`: there are a handful of cases.
#[test]
fn every_rpc_corpus_case_compiles() {
    let Some(cxx) = compiler() else {
        eprintln!("SKIPPED: no C++ compiler on the path.");
        return;
    };
    let tool = toolchain(&cxx).expect("the prelude precompiles");
    let prelude = prelude();
    let cases = corpus_harness::rpc_corpus();
    assert!(
        cases.len() >= 4,
        "the RPC corpus has Basic and Enhanced cases: {}",
        cases.len()
    );
    let mut failures = Vec::new();
    let mut names = Vec::new();
    let mut texts = Vec::new();
    for (name, path, mapping) in cases {
        let source = std::fs::read_to_string(&path).expect("a corpus source");
        match try_generate_with(&source, &path.display().to_string(), mapping) {
            Err(why) => failures.push(format!("{name}: {why}")),
            Ok(text) if !begins_with_prelude(&text, &prelude) => failures.push(format!(
                "{name}: the header does not begin with the precompiled prelude\n{prelude}"
            )),
            Ok(text) => {
                names.push(name);
                texts.push(text);
            }
        }
    }
    let failed =
        compiles_together(&tool, &texts).expect("the cases are written and the compiler starts");
    for (index, why) in failed {
        failures.push(format!("{}: {why}", names[index]));
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// IDL4 to C++ 1.0 §7.1.3: every corpus case that renders compiles under C++17.
///
/// The corpus in 24 shares, each within the 25 s a test has
/// (projector #5601, "Crate tier"); the shares
/// together are every case. `#[ignore]`: the crate tier has no
/// toolchain for it; the weekly `integration-codegen` job runs them
/// with the toolchain, eight shares at a time.
mod idl4cpp_7_1_3_every_corpus_case_that_renders_also_compiles {
    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_01() {
        super::every_corpus_case_that_renders_also_compiles(0, 24);
    }

    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_02() {
        super::every_corpus_case_that_renders_also_compiles(1, 24);
    }

    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_03() {
        super::every_corpus_case_that_renders_also_compiles(2, 24);
    }

    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_04() {
        super::every_corpus_case_that_renders_also_compiles(3, 24);
    }

    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_05() {
        super::every_corpus_case_that_renders_also_compiles(4, 24);
    }

    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_06() {
        super::every_corpus_case_that_renders_also_compiles(5, 24);
    }

    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_07() {
        super::every_corpus_case_that_renders_also_compiles(6, 24);
    }

    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_08() {
        super::every_corpus_case_that_renders_also_compiles(7, 24);
    }

    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_09() {
        super::every_corpus_case_that_renders_also_compiles(8, 24);
    }

    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_10() {
        super::every_corpus_case_that_renders_also_compiles(9, 24);
    }

    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_11() {
        super::every_corpus_case_that_renders_also_compiles(10, 24);
    }

    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_12() {
        super::every_corpus_case_that_renders_also_compiles(11, 24);
    }

    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_13() {
        super::every_corpus_case_that_renders_also_compiles(12, 24);
    }

    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_14() {
        super::every_corpus_case_that_renders_also_compiles(13, 24);
    }

    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_15() {
        super::every_corpus_case_that_renders_also_compiles(14, 24);
    }

    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_16() {
        super::every_corpus_case_that_renders_also_compiles(15, 24);
    }

    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_17() {
        super::every_corpus_case_that_renders_also_compiles(16, 24);
    }

    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_18() {
        super::every_corpus_case_that_renders_also_compiles(17, 24);
    }

    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_19() {
        super::every_corpus_case_that_renders_also_compiles(18, 24);
    }

    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_20() {
        super::every_corpus_case_that_renders_also_compiles(19, 24);
    }

    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_21() {
        super::every_corpus_case_that_renders_also_compiles(20, 24);
    }

    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_22() {
        super::every_corpus_case_that_renders_also_compiles(21, 24);
    }

    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_23() {
        super::every_corpus_case_that_renders_also_compiles(22, 24);
    }

    #[test]
    #[ignore = "a twenty-fourth of the corpus through the C++ compiler; runs in integration-codegen"]
    fn share_24() {
        super::every_corpus_case_that_renders_also_compiles(23, 24);
    }
}
