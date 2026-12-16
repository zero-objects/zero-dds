// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors

//! The `Ping`/`Pong` types and their XCDR2 codec, in any endpoint language.
//!
//! One entry point for all fourteen language tests. The fifteen
//! `crates/idl-<lang>` generators this crate used to name were removed with
//! the IDL transplant; what replaced them is a single rule layer reached
//! through [`zerodds_lang_rules::generate::source`], the same call
//! `tools/idlc` and `crates/lang-rules/tests/generate_contract.rs` make.
//!
//! ## What the generated code needs
//!
//! The emitted codec is **not** self-contained: it calls a per-language wire
//! runtime (Go's `zdwire`, Python's `zdwire`, …) that lives in `runtime/<lang>`
//! at the workspace root. The old per-language generators inlined their own
//! marshaller instead, which is why every app in `tests/` had to be re-pointed.
//! [`runtime_dir`] resolves that directory; [`endpoints_dir`] resolves the
//! endpoint SDK the framing cases additionally link.
//!
//! ## The wire is unchanged
//!
//! `Ping { seq: 1, msg: "hello from app" }` encodes to the same 23 octets it
//! did before the transplant — `01 00 00 00 | 0f 00 00 00 | "hello from app\0"`
//! — which is what lets the peer in `crate` stay exactly as it was.

use std::path::{Path, PathBuf};
use std::process::Command;

use zerodds_test_build_cache::{Key, build_once, run, shared_dir};

pub use zerodds_lang_cst::Language;

/// The `Ping`/`Pong` declarations **and** codec as source in `language`,
/// XCDR2 little-endian — the encoding the peer decodes with.
///
/// # Panics
/// Panics if [`crate::IDL`] does not parse, lower, resolve or generate. All
/// four are properties of this crate's own constant and the generator, not of
/// anything a test passes in, so a failure here is a broken build, not a
/// failing case.
///
/// zerodds-lint: recursion-depth 1 — this does not recurse. The callee
/// is `zerodds_lang_rules::generate::source`, the rule layer's entry
/// point; `dds_bounded_recursion` compares only the last segment of a
/// call path, so the delegation reads as a self-call.
#[must_use]
pub fn source(language: Language) -> String {
    let parsed = zerodds_idl_parse::parse(crate::IDL);
    assert!(
        parsed.diagnostics().is_empty(),
        "IDL does not parse: {:?}",
        parsed.diagnostics()
    );
    let lowered = zerodds_idl_lower::lower_with(
        &parsed.syntax(),
        "pingpong.idl",
        zerodds_idl_lower::Options::default(),
    );
    assert!(
        lowered.diagnostics.is_empty(),
        "IDL does not lower: {:?}",
        lowered.diagnostics
    );
    let mut ast = lowered.ast;
    ast.resolve_all_by_name().expect("resolve Ping/Pong");
    // The endpoint apps read the public fields of the generated C++ structures: the native
    // mapping, which is a named choice (the default is DDS-PSM-Cxx 1.0 §7.4 and §8.1).
    let _cpp = zerodds_lang_rules::adapter::cpp::CppMappingScope::enter(
        zerodds_lang_rules::adapter::cpp::CppMapping::Native,
    );
    // The endpoint apps read the public fields of the generated Java types:
    // the IDL-to-Java mapping, which is a named choice (the default is Clause 9).
    zerodds_lang_rules::adapter::java::with_mapping(
        zerodds_lang_rules::adapter::java::JavaMapping::Omg,
        || zerodds_lang_rules::generate::source(&ast, language, layout_key()),
    )
    .unwrap_or_else(|error| panic!("{language:?}: {error}"))
}

/// The layout every app and the peer agree on: plain XCDR2, little-endian.
fn layout_key() -> zerodds_ast_layout::LayoutKey {
    zerodds_ast_layout::LayoutKey::data(
        zerodds_ast_layout::Encoding::PlainCdr2,
        zerodds_ast_layout::Endianness::Little,
    )
}

/// The workspace root — `crates/endpoint-e2e` up two.
///
/// # Panics
/// Panics if this crate is not two levels below the workspace root, which
/// would mean the crate was moved without this function.
#[must_use]
pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("workspace root two above crates/endpoint-e2e")
        .to_path_buf()
}

/// The wire runtime the generated codec calls, e.g. `runtime/go`.
///
/// Canonicalised: Go's `replace` and Python's `sys.path` both need a real
/// path, and a relative one resolved against the app's temporary directory
/// would point nowhere.
///
/// # Panics
/// Panics if `runtime/<name>` does not exist — a missing runtime is a broken
/// checkout, not a language that happens to be absent from this host.
#[must_use]
pub fn runtime_dir(name: &str) -> PathBuf {
    let dir = workspace_root().join("runtime").join(name);
    dir.canonicalize()
        .unwrap_or_else(|error| panic!("runtime/{name}: {error}"))
}

/// The endpoint SDK the framing cases link, e.g. `endpoints/go`.
///
/// # Panics
/// Panics if `endpoints/<name>` does not exist.
#[must_use]
pub fn endpoints_dir(name: &str) -> PathBuf {
    let dir = workspace_root().join("endpoints").join(name);
    dir.canonicalize()
        .unwrap_or_else(|error| panic!("endpoints/{name}: {error}"))
}

/// A fresh, empty scratch directory for one app build, named after `label`.
///
/// Removed first if a previous run left it behind: a stale `main.go` or
/// `.class` from an earlier generator would otherwise be compiled instead of
/// the one this run wrote, and the case would pass on the wrong source.
///
/// # Panics
/// Panics if the directory cannot be created.
#[must_use]
pub fn scratch_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("pp_{label}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir)
        .unwrap_or_else(|error| panic!("mkdir {}: {error}", dir.display()));
    dir
}

/// Every `.ex` of `runtime/elixir/lib`: `zerodds_wire.ex`, then the modules
/// under `zerodds_wire/` sorted by name.
///
/// # Panics
/// Panics if `runtime/elixir/lib/zerodds_wire` cannot be read.
#[must_use]
pub fn elixir_runtime_sources() -> Vec<PathBuf> {
    let lib = runtime_dir("elixir").join("lib");
    let mut out = vec![lib.join("zerodds_wire.ex")];
    let mut rest: Vec<_> = std::fs::read_dir(lib.join("zerodds_wire"))
        .expect("runtime/elixir/lib/zerodds_wire")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "ex"))
        .collect();
    rest.sort();
    out.extend(rest);
    out
}

/// `sources` and the `generated` texts, each `(file name, text)`, compiled by
/// `elixirc` into one directory of `.beam` files once per content, for
/// `elixir -pa <dir>`.
///
/// What `elixir -r <file>` did before for every run of an app: compile the
/// wire runtime and the SDK in memory, some three seconds per test (projector
/// arc 39, K2, #15124). The key is `elixir --version` and every source; the
/// entry is kept under `zerodds_test_build_cache::cache_root`. `elixirc`
/// compiles the files together and resolves their order itself, so a struct
/// another file defines is there when it is used.
///
/// # Panics
/// When the sources do not compile, with `elixirc`'s output.
#[must_use]
pub fn elixir_ebin(label: &str, sources: &[PathBuf], generated: &[(&str, String)]) -> PathBuf {
    let mut key = Key::new(label);
    key.tool(Command::new("elixir").arg("--version"));
    for source in sources {
        key.file(source);
    }
    for (name, text) in generated {
        key.text(name, text);
    }
    let entry = build_once(&key, |dir| {
        let src = dir.join("src");
        let ebin = dir.join("ebin");
        for created in [&src, &ebin] {
            std::fs::create_dir_all(created).map_err(|e| format!("{}: {e}", created.display()))?;
        }
        let mut compile = Command::new("elixirc");
        compile.arg("-o").arg(&ebin).args(sources);
        for (name, text) in generated {
            let file = src.join(name);
            std::fs::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))?;
            compile.arg(file);
        }
        run(&mut compile).map(drop)
    })
    .unwrap_or_else(|why| panic!("elixirc ({label}) failed:\n{why}"));
    entry.join("ebin")
}

/// The name of the cache entry `dir` is, which names its content.
fn entry_name(dir: &Path) -> String {
    dir.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// `go` with cgo off.
///
/// `net` links the system resolver through cgo by default on macOS, and a
/// cgo-linked Go binary aborts before `main` there (`dyld: missing LC_UUID
/// load command`). Nothing here needs cgo — the apps resolve numeric
/// loopback addresses — so the pure-Go resolver is both sufficient and the
/// portable choice.
#[must_use]
pub fn go_command() -> Command {
    let mut go = Command::new("go");
    go.env("CGO_ENABLED", "0");
    go
}

/// The part of every Go key: `go version` and cgo off.
fn go_key(label: &str) -> Key {
    let mut key = Key::new(label);
    key.tool(go_command().arg("version"))
        .text("environment", "CGO_ENABLED=0");
    key
}

/// `go build -o <entry>/app` in `dir`, the step every Go build here ends in.
fn go_build(dir: &Path, entry: &Path, package: &str) -> Result<(), String> {
    run(go_command()
        .arg("build")
        .arg("-o")
        .arg(entry.join("app"))
        .arg(package)
        .current_dir(dir))
    .map(drop)
}

/// A Go `main` module, built by `go build` once per content: `files`
/// (`(file name, text)`: its `go.mod` and its sources), whose `go.mod`
/// `replace`s the module directories `modules`. The path of the binary.
///
/// The key is `go version`, every file and every file of `modules`; the
/// packages it compiles come from Go's build cache (`GOCACHE`, kept by the
/// CI jobs in `/zerodds-cache/go-build`, `$HOME/.cache/go-build` elsewhere).
///
/// # Panics
/// When the module does not build, with `go`'s output.
#[must_use]
pub fn go_program(label: &str, files: &[(&str, String)], modules: &[PathBuf]) -> PathBuf {
    let mut key = go_key(label);
    for (name, text) in files {
        key.text(name, text);
    }
    for module in modules {
        key.tree(module);
    }
    let entry = build_once(&key, |dir| {
        for (name, text) in files {
            std::fs::write(dir.join(name), text).map_err(|e| format!("write {name}: {e}"))?;
        }
        go_build(dir, dir, ".")
    })
    .unwrap_or_else(|why| panic!("go build ({label}) failed:\n{why}"));
    entry.join("app")
}

/// The `main` package `package` (e.g. `reliable_bench`) of the module in
/// `module`, built in place by `go build` once per content: the key is
/// `go version`, the package and every file of the module. The path of the
/// binary.
///
/// # Panics
/// When the package does not build, with `go`'s output.
#[must_use]
pub fn go_package(label: &str, module: &Path, package: &str) -> PathBuf {
    let mut key = go_key(label);
    key.text("package", package).tree(module);
    let entry = build_once(&key, |dir| go_build(module, dir, &format!("./{package}")))
        .unwrap_or_else(|why| panic!("go build ./{package} ({label}) failed:\n{why}"));
    entry.join("app")
}

/// The Swift language mode of every `swiftc` here.
const SWIFT_MODE: [&str; 2] = ["-swift-version", "5"];

/// `swiftc` in [`SWIFT_MODE`], its Clang module cache in the shared directory
/// `swift-module-cache` (`zerodds_test_build_cache::shared_dir`): the modules
/// of Foundation and of the C library are compiled there once and not again
/// in a fresh default directory of every run.
///
/// # Panics
/// When the shared directory cannot be created.
#[must_use]
pub fn swiftc() -> Command {
    let cache = shared_dir("swift-module-cache").unwrap_or_else(|why| panic!("{why}"));
    let mut swiftc = Command::new("swiftc");
    swiftc.args(SWIFT_MODE).arg("-module-cache-path").arg(cache);
    swiftc
}

/// The part of every Swift key: `swiftc --version` and the language mode.
fn swift_key(label: &str) -> Key {
    let mut key = Key::new(label);
    key.tool(Command::new("swiftc").arg("--version"))
        .text("options", SWIFT_MODE.join(" "));
    key
}

/// Every `.swift` in `runtime/swift/Sources/ZdWire`, sorted: the wire
/// runtime, which compiles into an app's module beside the generated codec.
///
/// # Panics
/// When the directory cannot be read or holds no source.
#[must_use]
pub fn swift_runtime_sources() -> Vec<PathBuf> {
    let dir = runtime_dir("swift").join("Sources/ZdWire");
    let mut out: Vec<_> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("read {}: {e}", dir.display()))
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "swift"))
        .collect();
    out.sort();
    assert!(!out.is_empty(), "no runtime sources in {}", dir.display());
    out
}

/// `source` compiled as a module of its own, `name` (`<name>.o` and
/// `<name>.swiftmodule`), once per content: the directory that holds both,
/// for [`swift_program`]. A module of its own, so that its wire-core types
/// do not collide with those of a generated codec in the app's module.
///
/// # Panics
/// When the source does not compile, with `swiftc`'s output.
#[must_use]
pub fn swift_module(label: &str, name: &str, source: &Path) -> PathBuf {
    let mut key = swift_key(label);
    key.text("module-name", name).file(source);
    build_once(&key, |dir| {
        run(swiftc()
            .args(["-parse-as-library", "-module-name", name])
            .arg("-emit-module")
            .arg("-emit-module-path")
            .arg(dir.join(format!("{name}.swiftmodule")))
            .arg("-emit-object")
            .arg("-o")
            .arg(dir.join(format!("{name}.o")))
            .arg(source))
        .map(drop)
    })
    .unwrap_or_else(|why| panic!("swiftc ({name} module) failed:\n{why}"))
}

/// A program of the files `sources` and the texts `generated`
/// (`(file name, text)`; top-level statements only in `main.swift`),
/// compiled as the module `module_name` against `modules` (a directory of
/// [`swift_module`] and the module's name: `-I` and its object linked), once
/// per content. The path of the binary.
///
/// # Panics
/// When the program does not compile, with `swiftc`'s output.
#[must_use]
pub fn swift_program(
    label: &str,
    module_name: &str,
    modules: &[(PathBuf, &str)],
    sources: &[PathBuf],
    generated: &[(&str, String)],
) -> PathBuf {
    let mut key = swift_key(label);
    key.text("module-name", module_name);
    for (module, name) in modules {
        key.text(name, entry_name(module));
    }
    for source in sources {
        key.file(source);
    }
    for (name, text) in generated {
        key.text(name, text);
    }
    let entry = build_once(&key, |dir| {
        let mut compile = swiftc();
        compile.args(["-module-name", module_name]);
        for (module, _) in modules {
            compile.arg("-I").arg(module);
        }
        compile.args(sources);
        for (name, text) in generated {
            let file = dir.join(name);
            std::fs::write(&file, text).map_err(|e| format!("write {name}: {e}"))?;
            compile.arg(file);
        }
        for (module, name) in modules {
            compile.arg(module.join(format!("{name}.o")));
        }
        run(compile.arg("-o").arg(dir.join("app"))).map(drop)
    })
    .unwrap_or_else(|why| panic!("swiftc ({label}) failed:\n{why}"));
    entry.join("app")
}

/// Is `tool` on `PATH` and runnable?
///
/// The one gate every language case takes. A missing toolchain skips its case
/// with a printed reason — it never reports a pass.
#[must_use]
pub fn tool_available(tool: &str, arg: &str) -> bool {
    std::process::Command::new(tool)
        .arg(arg)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}
