// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! The whole interop corpus, as Rust, through `rustc`.
//!
//! The counterpart of the `every_corpus_case_that_renders_also_compiles`
//! that `swift_end_to_end.rs`, `go_end_to_end.rs` and eight more carry.
//! The Rust column had none: `end_to_end.rs` walks the chain and asserts
//! the text, and the six oldest columns
//! lost their compile gate when `zerodds-idl-<lang>` was removed.
//!
//! `--emit=metadata` and not `cargo check`: what is in question is the
//! generated file, and a scratch crate per case would spend a second in
//! Cargo before `rustc` saw a line.
//!
//! ## One `rustc` per share
//!
//! The cases of a share go through one `rustc` as the modules of one crate
//! (`rust_compiles_together`), each case a file of its own behind
//! [`PREAMBLE`], where a share started `rustc` once per case, some 210
//! times (projector arc 39, K2, #15124). A case the crate's errors name is
//! compiled again alone, and its verdict is that compile's.
//!
//! ## Built once per content
//!
//! `zerodds-float128`, `zerodds-wire` and the programs of the union, the
//! derived structure and the map are built once per content and kept
//! (`zerodds_test_build_cache::build_once`): under nextest every test is a
//! process of its own, and a `LazyLock` alone built them in each of them
//! (projector arc 39, K2, #15124).
//!
//! ## What a generated file needs around it
//!
//! Two things, and both are the column's contract with its consumer
//! rather than this harness inventing a runtime:
//!
//! 1. **`use std::collections::BTreeMap;`** — `adapter::cst` renders an
//!    IDL `map` as a bare `BTreeMap<K, V>`, so the file must be placed
//!    where that name is in scope. `crates/wire-conformance/build.rs`
//!    and `crates/corba-rust/tests/compile_check.rs` both write a
//!    preamble for the same reason.
//! 2. **`zerodds_float128`** — an IDL `long double` becomes
//!    `zerodds_float128::Float128`, a real binary128. The crate is in
//!    this tree and is compiled here, by the same `rustc`, because an
//!    rlib built by another toolchain is an `E0514` about the harness
//!    rather than about the generated code.
//!
//! Every `rustc` runs with the repository as its working directory, so
//! `rust-toolchain.toml` decides which compiler answers.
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

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

use zerodds_lang_cst::Language;
use zerodds_test_build_cache::{Key, Scratch, build_once, run};

#[path = "support/corpus.rs"]
mod corpus_harness;
#[path = "support/generate.rs"]
mod generate_harness;

/// What every generated file is compiled behind.
///
/// `dead_code` and `unused_imports`: a declarations file declares and
/// calls nothing, and a case with no `map` member does not use the
/// import. Neither is a statement about the generated code.
const PREAMBLE: &str = "#![allow(dead_code, unused_imports)]\nuse std::collections::BTreeMap;\n";
// -- the corpus ----------------------------------------------------------
/// How many corpus cases have to reach `rustc` for this gate to mean
/// anything. 418 cases render today.
const MUST_RENDER: usize = 350;

/// The names the Rust column itself refuses, each with the reason.
///
/// A list and not a filter: a case on it that starts rendering fails
/// too — an exemption nothing checks is an exemption that outlives its
/// cause.
const REFUSED: &[(&str, &str)] = &[];

/// The cases whose generated Rust `rustc` rejects, each with the message
/// it answers.
///
/// Frontend-invalid array cycles are checked by `corpus_frontend`, not
/// accepted as compiler failures. An admitted binding failure, including
/// missing `@external` indirection, must fail this compiler gate.
const DOES_NOT_COMPILE: &[(&str, &str)] = &[];

// -- the compiler --------------------------------------------------------

/// Whether `rustc` is usable at all.
fn rustc_available() -> bool {
    Command::new("rustc")
        .current_dir(corpus_harness::repository_root())
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
}

/// A `rustc` in the repository, so `rust-toolchain.toml` decides which
/// compiler answers.
fn rustc() -> Command {
    let mut rustc = Command::new("rustc");
    rustc.current_dir(corpus_harness::repository_root());
    rustc
}

/// The name of the cache entry `artefact` is in, which names its content.
fn entry_of(artefact: &Path) -> String {
    artefact
        .parent()
        .and_then(Path::file_name)
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The rlib of the crate in `directory`, compiled by the same `rustc` that
/// compiles the cases, against `externs`; once per content
/// (`zerodds_test_build_cache::build_once`), the key being `rustc -vV`, the
/// options, the crate's `src` and the entries of `externs`. The rlib, or
/// the compiler's own message.
///
/// Not the artefact Cargo left in `target/debug/deps`: that one was
/// built by whichever toolchain last ran there, and `rustc` answers
/// `E0514` for an rlib from another — again a message about the harness
/// and not about the generated code.
fn build_rlib(
    crate_name: &str,
    directory: &str,
    externs: &[(&str, &Path)],
) -> Result<PathBuf, String> {
    let source = corpus_harness::repository_root()
        .join(directory)
        .join("src");
    let options = [
        "--edition",
        "2024",
        "--crate-type=lib",
        "--crate-name",
        crate_name,
    ];
    let mut key = Key::new(&format!("rust-{crate_name}"));
    key.tool(rustc().arg("-vV"))
        .text("options", options.join(" "))
        .tree(&source);
    for (name, rlib) in externs {
        key.text(name, entry_of(rlib));
    }
    let entry = build_once(&key, |dir| {
        let mut command = rustc();
        command.args(options);
        for (name, rlib) in externs {
            command
                .arg("--extern")
                .arg(format!("{name}={}", rlib.display()));
        }
        run(command.arg("--out-dir").arg(dir).arg(source.join("lib.rs"))).map(drop)
    })?;
    Ok(entry.join(format!("lib{crate_name}.rlib")))
}

/// `zerodds-float128`: an IDL `long double` is a
/// `zerodds_float128::Float128`. Looked up once per process; built once per
/// content.
static DEPENDENCY: LazyLock<Result<PathBuf, String>> =
    LazyLock::new(|| build_rlib("zerodds_float128", "crates/float128", &[]));

/// The rlib every case is compiled against, or the compiler's own
/// message.
fn dependency() -> Result<PathBuf, String> {
    DEPENDENCY.clone()
}

/// `zerodds-wire`, for the reason [`DEPENDENCY`] is.
///
/// A generated map member is a `Vec<zerodds_wire::MapEntry<K, V>>` (XTypes 1.3 §7.5.1.3.6).
static WIRE: LazyLock<Result<PathBuf, String>> = LazyLock::new(|| {
    let float128 = dependency()?;
    build_rlib(
        "zerodds_wire",
        "crates/wire",
        &[("zerodds_float128", &float128)],
    )
});

/// The `zerodds-wire` rlib, or the compiler's own message.
fn wire() -> Result<PathBuf, String> {
    WIRE.clone()
}

/// A `rustc` with `zerodds-float128` and `zerodds-wire` to compile against.
fn rustc_against(float128: &Path, wire: &Path) -> Command {
    let mut rustc = rustc();
    for (name, rlib) in [("zerodds_float128", float128), ("zerodds_wire", wire)] {
        rustc
            .arg("--extern")
            .arg(format!("{name}={}", rlib.display()))
            .arg("-L")
            .arg(rlib.parent().unwrap_or(Path::new(".")));
    }
    rustc
}

/// One generated file through `rustc`, behind [`PREAMBLE`].
fn rust_compiles(source: &str) -> Result<(), String> {
    let float128 = dependency()?;
    let wire = wire()?;
    let scratch = Scratch::new("rust-corpus")?;
    let file = scratch.path().join("zd_types.rs");
    std::fs::write(&file, format!("{PREAMBLE}{source}")).map_err(|error| error.to_string())?;
    let output = rustc_against(&float128, &wire)
        .args(["--edition", "2024", "--crate-type=lib", "--emit=metadata"])
        .arg("-o")
        .arg(scratch.path().join("zd_types.rmeta"))
        .arg(&file)
        .output()
        .map_err(|error| error.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).into_owned())
    }
}

/// The cases `sources` through one `rustc`; the cases that do not compile,
/// by their index, each with what `rustc` said of it alone.
///
/// The crate's root declares each case as a module of its own,
/// `#[path = "case_<n>.rs"] mod case_<n>;`, every file behind [`PREAMBLE`].
/// The modules share nothing — a case's names are in its own module, the
/// two extern crates in every module's prelude — so a case compiles in the
/// crate as it does alone. The verdict is still [`rust_compiles`]'s: a case
/// an error of the crate names, by the file of the error's primary span
/// (`--error-format=json`), is compiled alone, and its verdict and its words
/// are that compile's; the other cases go through the crate again, since an
/// error in one module can stop `rustc` before it checks the next. An error
/// that names no case sends every remaining case through [`rust_compiles`].
fn rust_compiles_together(sources: &[String]) -> Result<BTreeMap<usize, String>, String> {
    let float128 = dependency()?;
    let wire = wire()?;
    let mut failed = BTreeMap::new();
    let mut remaining: Vec<usize> = (0..sources.len()).collect();
    while !remaining.is_empty() {
        let Some(named) = crate_errors(&float128, &wire, sources, &remaining)? else {
            break;
        };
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
            if let Err(why) = rust_compiles(&sources[index]) {
                failed.insert(index, why);
            }
        }
        remaining.retain(|index| !alone.contains(index));
    }
    Ok(failed)
}

/// The crate of the cases `which` of `sources` through `rustc`: `None` when
/// it compiles, else the cases its errors name.
fn crate_errors(
    float128: &Path,
    wire: &Path,
    sources: &[String],
    which: &[usize],
) -> Result<Option<BTreeSet<usize>>, String> {
    let scratch = Scratch::new("rust-corpus-crate")?;
    let mut root = String::new();
    for &index in which {
        let file = format!("case_{index}.rs");
        std::fs::write(
            scratch.path().join(&file),
            format!("{PREAMBLE}{}", sources[index]),
        )
        .map_err(|error| error.to_string())?;
        root.push_str(&format!("#[path = \"{file}\"]\nmod case_{index};\n"));
    }
    let lib = scratch.path().join("lib.rs");
    std::fs::write(&lib, root).map_err(|error| error.to_string())?;
    let output = rustc_against(float128, wire)
        .args([
            "--edition",
            "2024",
            "--crate-type=lib",
            "--crate-name",
            "zd_corpus",
            "--emit=metadata",
            "--error-format=json",
        ])
        .arg("-o")
        .arg(scratch.path().join("zd_corpus.rmeta"))
        .arg(&lib)
        .output()
        .map_err(|error| error.to_string())?;
    if output.status.success() {
        return Ok(None);
    }
    let mut named = BTreeSet::new();
    for line in String::from_utf8_lossy(&output.stderr).lines() {
        let Ok(diagnostic) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if !diagnostic["level"]
            .as_str()
            .is_some_and(|level| level.starts_with("error"))
        {
            continue;
        }
        for span in diagnostic["spans"].as_array().into_iter().flatten() {
            if span["is_primary"].as_bool() != Some(true) {
                continue;
            }
            let index = span["file_name"].as_str().and_then(|name| {
                Path::new(name)
                    .file_name()?
                    .to_str()?
                    .strip_prefix("case_")?
                    .strip_suffix(".rs")?
                    .parse::<usize>()
                    .ok()
            });
            named.extend(index);
        }
    }
    Ok(Some(named))
}

#[test]
fn the_compiler_check_catches_a_deliberate_error() {
    // Without this, a green result below could come from a compiler that
    // accepts anything — or from a harness that never ran one.
    if !rustc_available() {
        eprintln!("SKIPPED: `rustc` is not usable.");
        return;
    }
    let bad = "pub struct S {\n    pub x: NoSuchTypeExists,\n}\n";
    let why = rust_compiles(bad).expect_err("rustc accepted a bad file");
    assert!(why.contains("NoSuchTypeExists"), "{why}");
    // And a good one passes, so the check is not simply always red — and
    // it names the two things the preamble and the `--extern` are here
    // for, so a gate that lost either goes red at this test rather than
    // over a third of the corpus.
    let good = "pub struct S {\n    pub table: BTreeMap<i32, i32>,\n    \
                pub wide: zerodds_float128::Float128,\n}\n";
    rust_compiles(good).expect("rustc rejected a good file");
    // And through one crate, the way the corpus goes: the bad case is named
    // with its own error, and the good ones beside it, which declare the
    // same `S`, are not.
    let together = rust_compiles_together(&[good.to_string(), bad.to_string(), good.to_string()])
        .expect("zerodds-float128 and zerodds-wire compile");
    assert_eq!(
        together.keys().copied().collect::<Vec<_>>(),
        [1],
        "{together:#?}"
    );
    assert!(together[&1].contains("NoSuchTypeExists"), "{together:#?}");
}

// -- a union's discriminator, compiled and run -------------------------

/// A program of generated Rust and a `main`, compiled against
/// `zerodds-wire` and `zerodds-float128` once per content
/// (`zerodds_test_build_cache::build_once`), and run; `what` names the
/// generated types and `run` the program in the failure. `source` is the
/// generated body, shown when it does not compile.
fn compile_and_run(label: &str, text: &str, source: &str, what: &str, ran: &str) {
    let float128 = dependency().expect("zerodds-float128 compiles");
    let wire = wire().expect("zerodds-wire compiles");
    let options = ["--edition", "2024", "--crate-type=bin"];
    let mut key = Key::new(label);
    key.tool(rustc().arg("-vV"))
        .text("options", options.join(" "))
        .text("zerodds_float128", entry_of(&float128))
        .text("zerodds_wire", entry_of(&wire))
        .text("main.rs", text);
    let entry = build_once(&key, |dir| {
        let file = dir.join("main.rs");
        std::fs::write(&file, text).map_err(|error| error.to_string())?;
        run(rustc_against(&float128, &wire)
            .args(options)
            .arg("-o")
            .arg(dir.join("program"))
            .arg(&file))
        .map(drop)
    })
    .unwrap_or_else(|why| panic!("the generated {what} do not compile:\n{why}\n{source}"));
    let run = Command::new(entry.join("program"))
        .output()
        .expect("the program runs");
    assert!(
        run.status.success(),
        "{ran} failed:\n{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

/// IDL 4.2 §7.4.1.4.4.4: a union's value is its discriminator and the
/// member it selects. The Rust column dropped the discriminator where the
/// case does not fix it — a value read under the second label of a case,
/// or under any value the `default:` case takes, went out under another —
/// had no value for a discriminator selecting no member, and wrote a
/// `boolean` or `char` discriminator as an integer `rustc` refuses. The
/// program round-trips each shape, checks the octets of a discriminator,
/// and checks that a pairing the type does not allow is refused.
const UNION_IDL: &str = "
    union U switch (long) { case 1: case 2: long m; default: short n; };
    union Ua switch (long) { case 1: long m; };
    enum Color { RED, GREEN, BLUE };
    union V switch (Color) { case RED: case GREEN: long m; case BLUE: short n; };
    union X switch (boolean) { case TRUE: long t; case FALSE: short f; };
    union Y switch (char) { case 'a': long m; default: short d; };
";

/// What `idlc generate --lang rust` writes ahead of the body, little
/// endian.
const UNION_PREAMBLE: &str = "#![allow(dead_code, unused_imports)]\n\
     use zerodds_wire::{Endianness, Reader, WireError, Writer};\n\
     pub const ZD_ENDIANNESS: Endianness = Endianness::Little;\n";

const UNION_PROGRAM: &str = r#"
fn bytes<T>(value: &T, encode: fn(&T, &mut Writer) -> Result<(), WireError>) -> Vec<u8> {
    let mut w = Writer::new(ZD_ENDIANNESS);
    encode(value, &mut w).expect("encodes");
    w.finish()
}

fn refused<T>(value: &T, encode: fn(&T, &mut Writer) -> Result<(), WireError>) -> bool {
    let mut w = Writer::new(ZD_ENDIANNESS);
    encode(value, &mut w).is_err()
}

macro_rules! round_trip {
    ($type:ident, $value:expr) => {{
        let value = $value;
        let octets = bytes(&value, $type::encode);
        let mut r = Reader::new(&octets, ZD_ENDIANNESS);
        assert_eq!($type::decode(&mut r).expect("decodes"), value);
        octets
    }};
}

fn main() {
    // The second label of a case comes back as itself, and goes out as
    // itself: the discriminator sits right after the union's DHEADER.
    let octets = round_trip!(U, U::M(2, 5));
    assert_eq!(&octets[4..8], &2i32.to_le_bytes());
    round_trip!(U, U::M(1, 6));
    let octets = round_trip!(U, U::N(7, 3));
    assert_eq!(&octets[4..8], &7i32.to_le_bytes());
    assert!(refused(&U::M(3, 1), U::encode), "3 is no label of `m`");
    assert!(refused(&U::N(1, 0), U::encode), "1 selects `m`, not the default");

    // A discriminator that selects no member.
    let octets = round_trip!(Ua, Ua::_NoMember(9));
    assert_eq!(octets.len(), 8, "the DHEADER and the discriminator, no member");
    round_trip!(Ua, Ua::M(4));
    assert!(refused(&Ua::_NoMember(1), Ua::encode), "1 selects `m`");
    assert_eq!(Ua::default(), Ua::_NoMember(0));

    // An enumeration, a boolean and a character discriminator.
    round_trip!(V, V::M(Color::GREEN, 4));
    round_trip!(V, V::N(8));
    assert!(refused(&V::M(Color::BLUE, 4), V::encode), "BLUE selects `n`");
    round_trip!(X, X::T(1));
    round_trip!(X, X::F(2));
    round_trip!(Y, Y::M(1));
    let octets = round_trip!(Y, Y::D('z', 2));
    assert_eq!(octets[4], b'z');
    assert!(refused(&Y::D('a', 2), Y::encode), "'a' selects `m`");
}
"#;

#[test]
fn xtypes_7_2_2_4_4_3_a_union_keeps_its_discriminator_through_rustc_and_back() {
    if !rustc_available() {
        eprintln!("SKIPPED: `rustc` is not usable.");
        return;
    }
    let parsed = zerodds_idl_parse::parse(UNION_IDL);
    assert!(
        parsed.diagnostics().is_empty(),
        "{:?}",
        parsed.diagnostics()
    );
    let lowered = zerodds_idl_lower::lower(&parsed.syntax(), "unions.idl");
    assert!(lowered.diagnostics.is_empty(), "{:?}", lowered.diagnostics);
    let mut ast = lowered.ast;
    ast.resolve_all_by_name().expect("resolves");
    let key = zerodds_ast_layout::key::LayoutKey::data(
        zerodds_ast_layout::key::Encoding::DelimitedCdr,
        zerodds_ast_layout::key::Endianness::Little,
    );
    let source =
        zerodds_lang_rules::generate::source(&ast, Language::Rust, key).expect("generates");

    // `generate::source` is the body; the `use` line and the byte order
    // are the preamble `idlc` puts in front (`tools/idlc/src/generate.rs`).
    compile_and_run(
        "rust-unions",
        &format!("{UNION_PREAMBLE}{source}\n{UNION_PROGRAM}"),
        &source,
        "unions",
        "a union round trip",
    );
}

/// XTypes 1.3 §7.5.1.4.1.3: a language with no mapping of its own for inheritance binds a
/// derived structure as if an instance of the base type were its first member `parent`. The wire
/// still carries the base's members first (§7.4.1.1.5.1), so the derived structure's octets are
/// those of the flat one; a key of the base is a key of the derived structure.
const PARENT_IDL: &str = "
    @final struct Base { @key long id; octet o; };
    @final struct Derived : Base { string s; @optional long maybe; };
    @final struct Further : Derived { short z; };
    @final struct Flat { long id; octet o; string s; @optional long maybe; short z; };
    @mutable struct MBase { long a; };
    @mutable struct MDerived : MBase { long b; };
";

const PARENT_PROGRAM: &str = r#"
fn bytes<T>(value: &T, encode: fn(&T, &mut Writer) -> Result<(), WireError>) -> Vec<u8> {
    let mut w = Writer::new(ZD_ENDIANNESS);
    encode(value, &mut w).expect("encodes");
    w.finish()
}

fn main() {
    // The base is the first member and the others are the structure's own.
    let further = Further {
        parent: Derived {
            parent: Base { id: 7, o: 200 },
            s: "text".to_string(),
            maybe: Some(5),
        },
        z: -3,
    };
    let flat = Flat { id: 7, o: 200, s: "text".to_string(), maybe: Some(5), z: -3 };
    // Final structures of different shapes are not the same octets by accident: the derived one
    // is what the flat one is, member by member.
    let derived_octets = bytes(&further, Further::encode);
    let flat_octets = bytes(&flat, Flat::encode);
    assert_eq!(derived_octets, flat_octets, "the wire form of a derived structure");
    let mut r = Reader::new(&derived_octets, ZD_ENDIANNESS);
    assert_eq!(Further::decode(&mut r).expect("decodes"), further);
    assert_eq!(further.parent.parent.id, 7);
    // The default of a derived structure holds the default of its base.
    assert_eq!(Further::default().parent.parent, Base::default());

    // A mutable structure: the parameter list names every member of the chain.
    let m = MDerived { parent: MBase { a: 1 }, b: 2 };
    let octets = bytes(&m, MDerived::encode);
    let mut r = Reader::new(&octets, ZD_ENDIANNESS);
    assert_eq!(MDerived::decode(&mut r).expect("decodes"), m);

    // The key of the base is the key of the derived structure.
    let a = Derived { parent: Base { id: 9, o: 1 }, s: String::new(), maybe: None };
    let b = Derived { parent: Base { id: 9, o: 2 }, s: "x".to_string(), maybe: Some(1) };
    assert_eq!(a.key_hash().expect("hash"), b.key_hash().expect("hash"));
    let c = Derived { parent: Base { id: 10, o: 1 }, s: String::new(), maybe: None };
    assert_ne!(a.key_hash().expect("hash"), c.key_hash().expect("hash"));
    let holder = a.key_holder_be().expect("holder");
    let mut r = Reader::new(&holder, Endianness::Big);
    let back = Derived::key_from_holder_be(&mut r).expect("key from holder");
    assert_eq!(back.parent.id, 9);
}
"#;

#[test]
fn xtypes_7_5_1_4_1_3_a_derived_structure_holds_its_base_as_its_first_member_parent() {
    if !rustc_available() {
        eprintln!("SKIPPED: `rustc` is not usable.");
        return;
    }
    let parsed = zerodds_idl_parse::parse(PARENT_IDL);
    assert!(
        parsed.diagnostics().is_empty(),
        "{:?}",
        parsed.diagnostics()
    );
    let lowered = zerodds_idl_lower::lower(&parsed.syntax(), "parent.idl");
    assert!(lowered.diagnostics.is_empty(), "{:?}", lowered.diagnostics);
    let mut ast = lowered.ast;
    ast.resolve_all_by_name().expect("resolves");
    let key = zerodds_ast_layout::key::LayoutKey::data(
        zerodds_ast_layout::key::Encoding::DelimitedCdr,
        zerodds_ast_layout::key::Endianness::Little,
    );
    let source =
        zerodds_lang_rules::generate::source(&ast, Language::Rust, key).expect("generates");
    assert!(source.contains("pub parent: Base,"), "{source}");
    compile_and_run(
        "rust-parent",
        &format!("{UNION_PREAMBLE}{source}\n{PARENT_PROGRAM}"),
        &source,
        "structures",
        "a derived structure",
    );
}

/// XTypes 1.3 §7.5.1.3.6: a map in a language with no mapping of its own is the sequence of
/// `MapEntry` structures of §7.4.1.1.4. A Rust map member is a `Vec<MapEntry<K, V>>`: the entries
/// keep the order they were put in and go out in it; `BTreeMap` is the named option
/// (`--rust-map btree-map`) and writes ascending by key.
const MAP_IDL: &str = "
    @final struct Table { map<string, long> counts; map<long, string, 3> small; };
";

const MAP_PREAMBLE: &str = "#![allow(dead_code, unused_imports)]\n\
     use zerodds_wire::{Endianness, Narrowed, Reader, TryConstruct, WireError, Writer};\n\
     pub const ZD_ENDIANNESS: Endianness = Endianness::Little;\n";

const MAP_PROGRAM: &str = r#"
use zerodds_wire::MapEntry;

fn bytes<T>(value: &T, encode: fn(&T, &mut Writer) -> Result<(), WireError>) -> Vec<u8> {
    let mut w = Writer::new(ZD_ENDIANNESS);
    encode(value, &mut w).expect("encodes");
    w.finish()
}

fn main() {
    let table = Table {
        counts: vec![MapEntry::new("b".to_string(), 1), MapEntry::new("a".to_string(), 2)],
        small: vec![MapEntry::new(5, "x".to_string())],
    };
    let octets = bytes(&table, Table::encode);
    // The DHEADER of the delimited map, the count of entries, then the entries as they were
    // put in: "b" before "a".
    assert_eq!(&octets[4..8], &2u32.to_le_bytes());
    let b = octets.iter().position(|&o| o == b'b').expect("b");
    let a = octets.iter().position(|&o| o == b'a').expect("a");
    assert!(b < a, "the entries go out in the order they are held");
    let mut r = Reader::new(&octets, ZD_ENDIANNESS);
    assert_eq!(Table::decode(&mut r).expect("decodes"), table);
    // A bound counts entries.
    let over = Table {
        counts: Vec::new(),
        small: (0..4).map(|n| MapEntry::new(n, String::new())).collect(),
    };
    let mut w = Writer::new(ZD_ENDIANNESS);
    assert!(over.encode(&mut w).is_err(), "four entries in a map<long, string, 3>");
}
"#;

#[test]
fn xtypes_7_5_1_3_6_a_map_is_a_sequence_of_entries_that_keeps_its_order() {
    if !rustc_available() {
        eprintln!("SKIPPED: `rustc` is not usable.");
        return;
    }
    let parsed = zerodds_idl_parse::parse(MAP_IDL);
    assert!(
        parsed.diagnostics().is_empty(),
        "{:?}",
        parsed.diagnostics()
    );
    let lowered = zerodds_idl_lower::lower(&parsed.syntax(), "map.idl");
    assert!(lowered.diagnostics.is_empty(), "{:?}", lowered.diagnostics);
    let mut ast = lowered.ast;
    ast.resolve_all_by_name().expect("resolves");
    let key = zerodds_ast_layout::key::LayoutKey::data(
        zerodds_ast_layout::key::Encoding::PlainCdr2,
        zerodds_ast_layout::key::Endianness::Little,
    );
    let source =
        zerodds_lang_rules::generate::source(&ast, Language::Rust, key).expect("generates");
    assert!(
        source.contains("Vec<zerodds_wire::MapEntry<String, i32>>"),
        "{source}"
    );
    // The idiomatic container, by name.
    {
        let _form = zerodds_lang_rules::adapter::cst::RustMapFormScope::enter(
            zerodds_lang_rules::adapter::cst::RustMapForm::BTreeMap,
        );
        let btree =
            zerodds_lang_rules::generate::source(&ast, Language::Rust, key).expect("generates");
        assert!(btree.contains("BTreeMap<String, i32>"), "{btree}");
    }
    compile_and_run(
        "rust-map",
        &format!("{MAP_PREAMBLE}{source}\n{MAP_PROGRAM}"),
        &source,
        "maps",
        "a map round trip",
    );
}

/// The whole corpus through `rustc`, the cases of a share through one
/// invocation (`rust_compiles_together`).
///
/// `share` of `shares`: every case renders in every share (the refusal
/// lists and `MUST_RENDER` hold over the whole corpus), and only the
/// cases at `position % shares == share` reach the tool.
fn every_corpus_case_that_renders_also_compiles(share: usize, shares: usize) {
    if !rustc_available() {
        eprintln!("SKIPPED: `rustc` is not usable.");
        return;
    }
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
        let text = match (
            generate_harness::generate_declarations(
                &source,
                &path.display().to_string(),
                Language::Rust,
            ),
            refused,
        ) {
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
        names.push(name);
        texts.push(text);
    }
    let checked = texts.len();
    let failed = rust_compiles_together(&texts).expect("zerodds-float128 and zerodds-wire compile");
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
        "{checked} corpus case(s) reached rustc; {} failed unexpectedly",
        failures.len()
    );
    // What the shares build is in the cache (`build_rlib`) and stays there;
    // what one `rustc` writes is in a `Scratch` that is removed with it.
    if !frontend.is_empty() {
        eprintln!(
            "{} corpus case(s) the frontend refuses, so Rust never saw them:\n{frontend:#?}",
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

/// The corpus through `rustc`, in shares.
///
/// The corpus in 2 shares, each within the 25 s a test has
/// (projector #5601, "Crate tier"); the shares
/// together are every case. `#[ignore]`: a `rustc` over half the corpus is
/// no unit test; the weekly `integration-codegen` job runs them, eight
/// shares at a time.
mod every_corpus_case_that_renders_also_compiles_shares {
    #[test]
    #[ignore = "a half of the corpus through `rustc`; runs in integration-codegen"]
    fn share_01() {
        super::every_corpus_case_that_renders_also_compiles(0, 2);
    }

    #[test]
    #[ignore = "a half of the corpus through `rustc`; runs in integration-codegen"]
    fn share_02() {
        super::every_corpus_case_that_renders_also_compiles(1, 2);
    }
}
