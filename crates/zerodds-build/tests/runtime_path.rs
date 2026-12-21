// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! `Config::runtime_path` (GitHub #80): the generated code reaches the
//! runtime crates through one crate's path, as the facade `zerodds`
//! re-exports them, or each by its crate name. Without the call the
//! manifest of the crate being built decides; for these tests that is
//! `crates/zerodds-build/Cargo.toml` (`CARGO_MANIFEST_DIR` of the test
//! process), which names no facade, so each crate keeps its crate name. The
//! rule over other manifests is held by the unit tests of `src/manifest.rs`
//! and `src/lib.rs`.
//!
//! The text is held here for both roots, over a unit that reaches every
//! emitter that names a runtime crate: the codec's runtime imports and its
//! paths into `zerodds-wire` (key holder, map entries, fixed digits,
//! wstring, `rust_type` conversions and defaults), a `long double` and its
//! `@default` (`zerodds-float128`), the `DdsType` impls (`zerodds-dcps`,
//! `zerodds-types`, the reader and writer settings of a dialect) and the
//! `type_identifiers` module. A consumer that names `zerodds` alone and
//! compiles the result is the `#[ignore]`d test
//! `github_80_a_consumer_that_names_zerodds_alone_builds_and_round_trips` of
//! `dds_type.rs` (integration-codegen-build).

#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic, missing_docs)]

use std::fs;

use zerodds_build::{Config, Error};

const UNIT: &str = "\
module app {
    typedef string<12> Dtg;
    enum Color { RED, GREEN };
    @bit_bound(8) bitmask Flags { FLAG_A, FLAG_B };
    @final struct Inner { long x; };
    @final struct Stamp { Dtg at; };
    @mutable struct Track {
        @key uint32 id;
        long double precise;
        @default(1.5) long double scale;
        map<string, long> counts;
        wstring label;
        @optional Inner nested;
        Color hue;
        Flags bits;
        fixed<5,2> amount;
    };
    @final union Choice switch (@key long) { case 0: long a; case 1: string b; };
};
";

/// The crate names of the runtime, and the facade's module for each.
const ROOTS: [(&str, &str); 4] = [
    ("zerodds_wire", "::zerodds::wire"),
    ("zerodds_float128", "::zerodds::float128"),
    ("zerodds_dcps", "::zerodds::dcps"),
    ("zerodds_types", "::zerodds::types"),
];

/// Generate `UNIT` with every emitter that names the runtime on, then the
/// given configuration, and answer the module, or the error.
fn generate(configure: impl FnOnce(&mut Config) -> &mut Config) -> Result<String, Error> {
    let dir = tempfile::tempdir().expect("tempdir");
    let idl = dir.path().join("app.idl");
    fs::write(&idl, UNIT).expect("write");
    let mut config = Config::new();
    config
        .out_dir(dir.path())
        .emit_cargo_directives(false)
        .dds_type_impls(true)
        .type_identifier_constants(true)
        .dialect(zerodds_ast_layout::Dialect::FastDds)
        .rust_type("app::Dtg", "crate::dtg::Dtg");
    configure(&mut config).compile(&[&idl])?;
    Ok(fs::read_to_string(dir.path().join("app.rs")).expect("the module"))
}

/// Does `text` hold `word` as a word of its own (not inside a longer
/// identifier)?
fn mentions_word(text: &str, word: &str) -> bool {
    let is_ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    text.match_indices(word).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + word.len()..].chars().next();
        !before.is_some_and(is_ident) && !after.is_some_and(is_ident)
    })
}

/// Without `runtime_path`, and with a manifest that names no facade, each
/// runtime crate is named by its crate name, as before the option existed.
#[test]
fn github_80_by_default_each_runtime_crate_is_named_by_its_crate_name() {
    let text = generate(|config| config).unwrap();
    for expected in [
        "use zerodds_wire::{",
        "zerodds_wire::Endianness::Big",
        "zerodds_wire::MapEntry<",
        "zerodds_wire::FixedDigits::",
        "zerodds_wire::repr::idl_type_is::<crate::dtg::Dtg, str>()",
        "zerodds_float128::Float128",
        "zerodds_float128::Float128::from_bits(",
        "impl zerodds_dcps::DdsType for app::Track",
        "zerodds_dcps::FilterValue::",
        ".with_pl_cdr1_framing(zerodds_wire::PlCdr1Framing {",
        "zerodds_types::TypeIdentifier::",
        "zerodds_types::from_ast::TypeObjectForm",
    ] {
        assert!(text.contains(expected), "`{expected}` missing:\n{text}");
    }
    assert!(!text.contains("::zerodds::"), "{text}");
}

/// With `runtime_path("::zerodds")` every path into a runtime crate goes
/// through the facade's module for it, and no crate name of the runtime is
/// left: a consumer that names `zerodds` alone has no other in its extern
/// prelude.
#[test]
fn github_80_with_the_facade_path_every_runtime_path_goes_through_it() {
    let text = generate(|config| config.runtime_path("::zerodds")).unwrap();
    for expected in [
        "use ::zerodds::wire::{",
        "::zerodds::wire::Endianness::Big",
        "::zerodds::wire::MapEntry<",
        "::zerodds::wire::FixedDigits::",
        "::zerodds::wire::repr::idl_type_is::<crate::dtg::Dtg, str>()",
        "::zerodds::float128::Float128",
        "::zerodds::float128::Float128::from_bits(",
        "impl ::zerodds::dcps::DdsType for app::Track",
        "::zerodds::dcps::FilterValue::",
        ".with_pl_cdr1_framing(::zerodds::wire::PlCdr1Framing {",
        "::zerodds::types::TypeIdentifier::",
        "::zerodds::types::from_ast::TypeObjectForm",
    ] {
        assert!(text.contains(expected), "`{expected}` missing:\n{text}");
    }
    for (crate_name, _) in ROOTS {
        assert!(
            !mentions_word(&text, crate_name),
            "`{crate_name}` is left:\n{text}"
        );
    }
}

/// Only the paths differ: the facade's text with each module path written
/// back as its crate name is the default's text, byte for byte.
#[test]
fn github_80_the_two_roots_differ_only_in_the_paths() {
    let by_crates = generate(|config| config).unwrap();
    let mut by_facade = generate(|config| config.runtime_path("::zerodds")).unwrap();
    for (crate_name, module) in ROOTS {
        by_facade = by_facade.replace(module, crate_name);
    }
    assert_eq!(by_facade, by_crates);
}

/// Any Rust path is a root: a crate of the consumer's own that re-exports
/// the runtime crates as modules, for one.
#[test]
fn github_80_a_path_of_the_consumer_s_own_crate_is_a_root_too() {
    let text = generate(|config| config.runtime_path("crate::rt")).unwrap();
    assert!(text.contains("use crate::rt::wire::{"), "{text}");
    assert!(
        text.contains("impl crate::rt::dcps::DdsType for app::Track"),
        "{text}"
    );
    assert!(!mentions_word(&text, "zerodds_dcps"), "{text}");
}

/// Text that is no Rust path stops the build and names what was given; no
/// module is written.
#[test]
fn github_80_a_runtime_path_that_is_no_rust_path_is_refused() {
    for bad in [
        "",
        "::",
        "zerodds::",
        "zero-dds",
        "::zerodds::wire::{Writer}",
    ] {
        let dir = tempfile::tempdir().expect("tempdir");
        let idl = dir.path().join("app.idl");
        fs::write(&idl, UNIT).expect("write");
        let error = Config::new()
            .out_dir(dir.path())
            .emit_cargo_directives(false)
            .runtime_path(bad)
            .compile(&[&idl])
            .expect_err("no Rust path");
        assert!(
            matches!(&error, Error::RuntimePath { path } if path == bad),
            "{bad}: {error}"
        );
        assert!(error.to_string().contains("runtime_path"), "{error}");
        assert!(!dir.path().join("app.rs").exists(), "{bad}");
    }
}

/// `compile_bundle` writes its one module through the root as `compile`
/// does.
#[test]
fn github_80_a_bundle_takes_the_root_too() {
    let dir = tempfile::tempdir().expect("tempdir");
    let first = dir.path().join("first.idl");
    let second = dir.path().join("second.idl");
    fs::write(
        &first,
        "module shared { @final struct A { long double x; }; };",
    )
    .expect("write");
    fs::write(&second, "module shared { @final struct B { long y; }; };").expect("write");
    Config::new()
        .out_dir(dir.path())
        .emit_cargo_directives(false)
        .dds_type_impls(true)
        .runtime_path("::zerodds")
        .compile_bundle(&[&first, &second], "world")
        .unwrap();
    let text = fs::read_to_string(dir.path().join("world.rs")).expect("the module");
    assert!(text.contains("::zerodds::float128::Float128"), "{text}");
    assert!(
        text.contains("impl ::zerodds::dcps::DdsType for shared::B"),
        "{text}"
    );
    for (crate_name, _) in ROOTS {
        assert!(!mentions_word(&text, crate_name), "`{crate_name}`:\n{text}");
    }
}
