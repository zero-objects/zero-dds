// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! Projector arc 38, K5: an identifier that is a keyword of a target
//! language keeps its IDL spelling in the `TypeObject`s generated code
//! carries.
//!
//! The generators escape such a name in the target's syntax only (Python
//! and Java with `_` after it, C++ with `cxx_` before it, C# with `@`,
//! TypeScript with `_`, Rust with `r#`); the `TypeObject`s they embed are
//! formed from the IDL model when the code is generated
//! (`src/type_metadata.rs`, `src/generate.rs`,
//! `src/{python,java,csharp,typescript}_support.rs`, and `dds_type.rs` of
//! `zerodds-build` for Rust). For the corpus cases
//! `identifier-target-keywords` (`class`, `type`, `new`, `delete`,
//! `operator`, `static`, `async` and more, in a module `package`) and
//! `identifier-escaped-keyword` (`_long`, `_double`, `_switch` with
//! `@hashid`), under the specification's form and under `--dialect
//! cyclone`, every `TypeObject` and `TypeInformation` that the generated
//! C++, Python, Java, C# and TypeScript (`zerodds-idlc generate`) and Rust
//! (`zerodds_build::Config` with `dds_type_impls`) carry is one that
//! `zerodds_types::from_ast` forms for the same model in the same form,
//! octet for octet, and the topic type's COMPLETE object is among them.
//! `crates/types/tests/type_object_bridge.rs` holds the objects of
//! `from_ast` to those of Cyclone DDS's `idlc` for every corpus case.
//!
//! The octets are read from the generated text as the generators write
//! them: a string of hex digits (Python's `bytes.fromhex`, Java's
//! `HexBytes.decode`), or a run of `0x..` literals (C++, C#, TypeScript,
//! Rust, Java's `(byte)0x..`). A run that does not read back as a
//! `TypeObject` or a `TypeInformation`, octet for octet, is neither (a
//! hash, a key) and is not compared.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use zerodds_ast::Ast;
use zerodds_ast_layout::{Dialect, DialectLowering};
use zerodds_idl_compose::{
    ComposeOptions, HashedIdCounter, HashedNameSpelling, PathLoader, compose_source_with,
};
use zerodds_types::TypeInformation;
use zerodds_types::from_ast::TypeObjectForm;
use zerodds_types::type_object::TypeObject;

/// The corpus cases whose identifiers are keywords of a target language.
const CASES: [&str; 2] = ["identifier-target-keywords", "identifier-escaped-keyword"];

/// How a column's code is generated.
#[derive(Clone, Copy)]
enum Generator {
    /// `zerodds-idlc generate --lang <name>`.
    Idlc(&'static str),
    /// `zerodds_build::Config::compile`, as a `build.rs` runs it.
    Build,
}

/// Every column whose generated code carries `TypeObject`s.
const COLUMNS: [(&str, Generator); 6] = [
    ("C++", Generator::Idlc("c++")),
    ("Python", Generator::Idlc("python")),
    ("Java", Generator::Idlc("java")),
    ("C#", Generator::Idlc("csharp")),
    ("TypeScript", Generator::Idlc("typescript")),
    ("Rust", Generator::Build),
];

fn corpus_case(case: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/interop-corpus")
        .join(case)
}

/// The model of `idl` as `generate` composes it under `dialect` (`None`:
/// no `--dialect`): the dialect's default extensibility, and its reading of
/// a `@hashid` member's spelling and of the counter after it.
fn model(case: &str, idl: &str, dialect: Option<Dialect>) -> Ast {
    let lowering = DialectLowering::for_dialect(dialect.unwrap_or_default());
    let composed = compose_source_with(
        "type.idl",
        idl,
        &PathLoader::bare(),
        ComposeOptions {
            default_extensibility: dialect.map(Dialect::default_extensibility),
            hashed_id_advances_the_counter: if lowering.hashed_id_advances_the_counter {
                HashedIdCounter::Advances
            } else {
                HashedIdCounter::Skipped
            },
            hashed_name_spelling: if lowering.hashid_reads_the_escaped_spelling {
                HashedNameSpelling::AsWritten
            } else {
                HashedNameSpelling::Stripped
            },
            ..ComposeOptions::default()
        },
    );
    assert!(!composed.failed(), "{case}: {:?}", composed.diagnostics);
    composed.ast
}

/// What `from_ast` forms for a model in one form: the octets of the
/// COMPLETE and MINIMAL object of every type that has one, their
/// identifiers, and the COMPLETE object of the topic type.
struct Formed {
    objects: BTreeSet<Vec<u8>>,
    identifiers: BTreeSet<Vec<u8>>,
    topic: Vec<u8>,
}

fn formed(case: &str, ast: &Ast, form: TypeObjectForm) -> Formed {
    use zerodds_types::from_ast::{complete_type_object_in, minimal_type_object_in};
    use zerodds_types::{EquivalenceHash, TypeIdentifier, compute_hash};
    let mut objects = BTreeSet::new();
    let mut identifiers = BTreeSet::new();
    let mut record = |object: TypeObject, identifier: fn(EquivalenceHash) -> TypeIdentifier| {
        let hash = compute_hash(&object).expect("a hash");
        identifiers.insert(identifier(hash).to_bytes_le().expect("identifier octets"));
        objects.insert(object.to_bytes_le().expect("TypeObject octets"));
    };
    for (id, _) in ast.types() {
        if let Ok(object) = complete_type_object_in(ast, id, form) {
            record(
                TypeObject::Complete(object),
                TypeIdentifier::EquivalenceHashComplete,
            );
        }
        if let Ok(object) = minimal_type_object_in(ast, id, form) {
            record(
                TypeObject::Minimal(object),
                TypeIdentifier::EquivalenceHashMinimal,
            );
        }
    }
    let name = std::fs::read_to_string(corpus_case(case).join("type")).expect("type");
    let segments: Vec<String> = name
        .trim()
        .split("::")
        .filter(|segment| !segment.is_empty())
        .map(str::to_string)
        .collect();
    let topic = ast
        .find_by_scoped_name(&zerodds_ast_core::ScopedName::absolute(segments))
        .ok()
        .and_then(zerodds_ast::AnyId::as_type)
        .unwrap_or_else(|| panic!("{case}: no type {name}"));
    let topic = complete_type_object_in(ast, topic, form)
        .unwrap_or_else(|error| panic!("{case}: the topic type's COMPLETE object: {error:?}"));
    Formed {
        objects,
        identifiers,
        topic: TypeObject::Complete(topic)
            .to_bytes_le()
            .expect("TypeObject octets"),
    }
}

/// The text of every file `column` generates for `idl` under `dialect`.
fn generated(column: Generator, idl: &Path, dialect: Option<Dialect>) -> String {
    let out = tempfile::tempdir().expect("an output directory");
    match column {
        Generator::Idlc(lang) => {
            let mut command = Command::new(env!("CARGO_BIN_EXE_zerodds-idlc"));
            command.args(["generate", "--lang", lang, "--out"]);
            command.arg(out.path());
            if let Some(dialect) = dialect {
                command.args(["--dialect", dialect.as_str()]);
            }
            command.arg(idl);
            let output = command.output().expect("the binary runs");
            assert!(
                output.status.success(),
                "generate --lang {lang} {}: {:?}\n{}",
                idl.display(),
                output.status,
                String::from_utf8_lossy(&output.stderr)
            );
        }
        Generator::Build => {
            let mut config = zerodds_build::Config::new();
            config
                .out_dir(out.path())
                .emit_cargo_directives(false)
                .dds_type_impls(true);
            if let Some(dialect) = dialect {
                config.dialect(dialect);
            }
            config
                .compile(&[idl])
                .unwrap_or_else(|error| panic!("zerodds-build {}: {error}", idl.display()));
        }
    }
    let mut text = String::new();
    let mut pending = vec![out.path().to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).expect("the output directory") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                pending.push(path);
            } else {
                text.push_str(&String::from_utf8_lossy(
                    &std::fs::read(&path).expect("a generated file"),
                ));
                text.push('\n');
            }
        }
    }
    text
}

/// The octet at `at`: `0x` and two hex digits, a whole token.
fn octet_at(text: &[u8], at: usize) -> Option<u8> {
    let word = |c: &u8| c.is_ascii_alphanumeric() || *c == b'_';
    if (at > 0 && word(&text[at - 1])) || text.get(at + 4).is_some_and(word) {
        return None;
    }
    let token = text.get(at..at + 4)?;
    if token[0] != b'0' || !matches!(token[1], b'x' | b'X') {
        return None;
    }
    u8::from_str_radix(std::str::from_utf8(&token[2..]).ok()?, 16).ok()
}

/// Every octet string `text` spells: a string literal of hex digits, and a
/// run of `0x..` literals separated by commas, each perhaps cast with
/// `(byte)`.
fn octet_strings(text: &str) -> Vec<Vec<u8>> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    for (open, _) in text.match_indices('"') {
        let digits = bytes[open + 1..]
            .iter()
            .take_while(|c| c.is_ascii_hexdigit())
            .count();
        let close = open + 1 + digits;
        if digits >= 16 && digits % 2 == 0 && bytes.get(close) == Some(&b'"') {
            let hex = &text[open + 1..close];
            out.push(
                (0..digits)
                    .step_by(2)
                    .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("hex"))
                    .collect(),
            );
        }
    }
    let mut at = 0;
    while at < bytes.len() {
        let Some(first) = octet_at(bytes, at) else {
            at += 1;
            continue;
        };
        let mut run = vec![first];
        at += 4;
        loop {
            let mut next = at;
            loop {
                if bytes
                    .get(next)
                    .is_some_and(|c| c.is_ascii_whitespace() || *c == b',')
                {
                    next += 1;
                } else if bytes[next..].starts_with(b"(byte)") {
                    next += 6;
                } else {
                    break;
                }
            }
            match octet_at(bytes, next) {
                Some(octet) => {
                    run.push(octet);
                    at = next + 4;
                }
                None => break,
            }
        }
        out.push(run);
    }
    out
}

/// What of `text` is not formed as `formed` forms it, as lines.
fn differences(column: &str, text: &str, formed: &Formed) -> Vec<String> {
    let mut out = Vec::new();
    let mut objects = 0usize;
    let mut topic = false;
    for octets in octet_strings(text) {
        if let Ok(object) = TypeObject::from_bytes_le(&octets)
            && object.to_bytes_le().is_ok_and(|again| again == octets)
        {
            objects += 1;
            topic |= octets == formed.topic;
            if !formed.objects.contains(&octets) {
                out.push(format!(
                    "{column}: a TypeObject from_ast does not form: {object:?}"
                ));
            }
        } else if let Ok(information) = TypeInformation::from_bytes_le(&octets)
            && information.to_bytes_le().is_ok_and(|again| again == octets)
        {
            for side in [&information.minimal, &information.complete] {
                for with_size in
                    std::iter::once(&side.typeid_with_size).chain(&side.dependent_typeids)
                {
                    let identifier = with_size.type_id.to_bytes_le().expect("identifier");
                    if !formed.identifiers.contains(&identifier) {
                        out.push(format!(
                            "{column}: a TypeInformation names {:?}, which from_ast does not \
                             form",
                            with_size.type_id
                        ));
                    }
                }
            }
        }
    }
    if !topic {
        out.push(format!(
            "{column}: the topic type's COMPLETE object is not among the {objects} TypeObjects \
             the code carries"
        ));
    }
    out
}

/// Projector arc 38, K5: each column's generated code carries the
/// `TypeObject`s of the model with the names as the IDL spells them.
#[test]
fn keyword_identifiers_keep_their_idl_spelling_in_generated_type_objects() {
    let mut moved = Vec::new();
    for case in CASES {
        let idl = corpus_case(case).join("type.idl");
        let source = std::fs::read_to_string(&idl).expect("type.idl");
        for dialect in [None, Some(Dialect::Cyclone)] {
            let form = TypeObjectForm::of_dialect(dialect.unwrap_or_default());
            let formed = formed(case, &model(case, &source, dialect), form);
            let reading = dialect.map_or("the specification", Dialect::as_str);
            for (column, generator) in COLUMNS {
                let text = generated(generator, &idl, dialect);
                moved.extend(
                    differences(column, &text, &formed)
                        .into_iter()
                        .map(|line| format!("{case}, {reading}: {line}")),
                );
            }
        }
    }
    assert!(moved.is_empty(), "{}", moved.join("\n"));
}
