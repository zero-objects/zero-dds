// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! The TypeObjects of the interop corpus against the ones CycloneDDS writes.
//!
//! `tests/interop-corpus/cyclone*-type-objects.tsv` hold the MINIMAL and
//! COMPLETE TypeObjects Cyclone's `idlc` writes for the type of every corpus
//! case it compiles, with their TypeIdentifiers
//! (`tools/expected-bytes/type_objects.py`, from one commit of
//! `zerodds-matrix`), and `tests/interop-corpus/expected-bytes.tsv` the
//! octets Cyclone writes for each case's sample. Both are Cyclone's own
//! output; nothing here compares this project's encoder with its own
//! decoder.
//!
//! Each corpus file names, in its `# dialect:` header line, the dialect its
//! `idlc` corresponds to, and is held to that dialect: `cyclone` for
//! `idlc` 11.1.0, `cyclone-11.0` for `idlc` 11.0.x and for 11.1.0 under
//! `-f legacy-union-member-ids`. The two part on the numbering of a
//! `@final` or `@appendable` union's branches (from 1 under 11.1.0, from
//! 0 under 11.0.x; `Dialect::union_branches_from_zero`).
//! `cyclone-type-objects.tsv` is `idlc` 11.1.0's and names `cyclone`;
//! `cyclone-11.0-type-objects.tsv` is the same `idlc` under
//! `-f legacy-union-member-ids` and names `cyclone-11.0`. Both come from
//! the `cyclone-11.1` and `cyclone-11.1-legacy-ids` columns of one
//! `zerodds-matrix` commit (`tools/expected-bytes/type_objects.py`'s
//! docstring has the commands).
//!
//! - The TypeIdentifiers this project computes for a case's type, from its
//!   IDL read as Cyclone's `idlc` reads it, are Cyclone's (XTypes 1.3
//!   §7.3.4.6.5, §7.3.4.6.6: the MD5 of the serialized TypeObject,
//!   §7.3.4.5), formed as the file's dialect forms them, and its COMPLETE
//!   objects octet for octet. Under the specification's readings of the
//!   three constructs [`Constructs`] names, each with its clause, the
//!   identifiers part from Cyclone's exactly where the case has one.
//! - A recursive case, which `idlc` 11.1.0 identifies by a strongly
//!   connected component (`TI_STRONGLY_CONNECTED_COMPONENT`, §7.3.4.9.2):
//!   the component's members, their order and numbering, their TypeObjects
//!   and the component hash are Cyclone's under the file's dialect, which
//!   takes the hash without the `DHEADER` of the `TypeObjectSeq`; the
//!   specification's form parts from them in the hash alone
//!   ([`components_are_cyclones`]). The TypeInformation of the topic type
//!   is Cyclone's too (§7.6.3.2.1, [`type_information_is_cyclones`]).
//! - The model rebuilt from Cyclone's COMPLETE TypeObject and its
//!   dependencies (`dynamic::dynamic_type`), or from the members of its
//!   component (`TypeRegistry::insert_component`), writes the case's sample as
//!   Cyclone does (§7.3.4.3: back to IDL without loss): every property of
//!   the type that reaches the wire — extensibility, member ids, `@optional`,
//!   `@key`, bounds, dimensions, enumerator values, bit positions — has to
//!   come back from the TypeObject for the octets to be the same. In XCDR2
//!   and XCDR1, little endian: the byte order is no property of a type.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::Value;
use zerodds_ast::{Ast, Extensibility};
use zerodds_ast_layout::{Dialect, Encoding, Endianness};
use zerodds_types::from_ast::{
    Form, FromAstError, HashIdForm, TypeObjectForm, complete_type_object_in,
    dependency_type_objects_in, minimal_type_object_in, register_all_in, type_component_in,
    type_identifier_in,
};
use zerodds_types::hash::{
    complete_hash_input, compute_complete_hash, compute_minimal_hash, hash_bytes,
    minimal_hash_input_with,
};
use zerodds_types::resolve::TypeRegistry;
use zerodds_types::type_identifier::kinds::{EK_COMPLETE, EK_MINIMAL};
use zerodds_types::type_identifier::{EquivalenceHash, TypeIdentifier};
use zerodds_types::{CompleteTypeObject, TypeInformation, TypeObject};
use zerodds_wire_codec::encode;
use zerodds_wire_codec::value::ProbeRequest;

fn corpus_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/interop-corpus")
        .canonicalize()
        .expect("tests/interop-corpus")
}

fn unhex(text: &str) -> Vec<u8> {
    assert!(text.len().is_multiple_of(2), "odd hex length");
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).expect("hex"))
        .collect()
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn hash_of(text: &str) -> EquivalenceHash {
    EquivalenceHash(unhex(text).try_into().expect("a 14-octet hash"))
}

/// Cyclone's TypeObjects of one case.
#[derive(Default)]
struct CycloneTypes {
    topic_minimal: Option<EquivalenceHash>,
    topic_complete: Option<EquivalenceHash>,
    /// Every COMPLETE object of the case's mapping, the topic type's among
    /// them, by its identifier.
    complete: BTreeMap<[u8; 14], CompleteTypeObject>,
    /// The octets of each of [`Self::complete`], `DHEADER` included, by
    /// its identifier.
    complete_octets: BTreeMap<[u8; 14], Vec<u8>>,
    /// The MINIMAL component the topic type is in, for a recursive case.
    minimal_component: Option<CycloneComponent>,
    /// The COMPLETE component the topic type is in, for a recursive case.
    complete_component: Option<CycloneComponent>,
    /// The topic type's TypeInformation (`TYPE_INFO_CDR_<type>`), for a
    /// recursive case.
    information: Option<Vec<u8>>,
}

impl CycloneTypes {
    fn is_component(&self) -> bool {
        self.minimal_component.is_some() || self.complete_component.is_some()
    }
}

/// A registry holding every COMPLETE object of a case's mapping under its
/// identifier, as a TypeLookup reply fills it.
fn registry_of(types: &CycloneTypes) -> TypeRegistry {
    let mut registry = TypeRegistry::new();
    for (hash, object) in &types.complete {
        registry.insert_complete(EquivalenceHash(*hash), object.clone());
    }
    registry
}

/// The COMPLETE members of Cyclone's component, by `scc_index`, and the
/// topic type's among them.
fn component_members(
    case: &str,
    component: &CycloneComponent,
) -> (Vec<CompleteTypeObject>, CompleteTypeObject) {
    let members: Vec<CompleteTypeObject> = component
        .members
        .values()
        .map(|octets| match TypeObject::from_bytes_le(octets) {
            Ok(TypeObject::Complete(object)) => object,
            other => panic!("{case}: Cyclone's COMPLETE component member: {other:?}"),
        })
        .collect();
    let topic = component
        .topic
        .and_then(|index| usize::try_from(index).ok()?.checked_sub(1))
        .and_then(|position| members.get(position))
        .unwrap_or_else(|| panic!("{case}: the topic type's scc_index"))
        .clone();
    (members, topic)
}

/// One form of the strongly connected component `idlc` puts a recursive
/// type in: the rows of a `TI_STRONGLY_CONNECTED_COMPONENT` identifier
/// (XTypes 1.3 §7.3.4.9.2), whose `component` column is
/// `<scc_index>/<scc_length>`.
#[derive(Default)]
struct CycloneComponent {
    /// The hash of `sc_component_id`, the component's.
    hash: Option<EquivalenceHash>,
    /// `scc_length`.
    length: i32,
    /// The topic type's `scc_index`.
    topic: Option<i32>,
    /// Each member's serialized TypeObject, `DHEADER` included, by
    /// `scc_index`.
    members: BTreeMap<i32, Vec<u8>>,
}

/// The corpus files, `cyclone*-type-objects.tsv`, each with the dialect
/// its `# dialect:` header line names. A file without that line, or with
/// a name `Dialect::parse` does not take, fails here.
fn corpora() -> Vec<(String, Dialect)> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(corpus_root()).expect("tests/interop-corpus") {
        let name = entry
            .expect("a directory entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if !(name.starts_with("cyclone") && name.ends_with("-type-objects.tsv")) {
            continue;
        }
        let text = std::fs::read_to_string(corpus_root().join(&name))
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        let dialect = text
            .lines()
            .take_while(|line| line.starts_with('#'))
            .find_map(|line| line.strip_prefix("# dialect: "))
            .map(|value| value.split_whitespace().next().unwrap_or_default())
            .unwrap_or_else(|| panic!("{name}: no `# dialect:` header line"));
        let dialect =
            Dialect::parse(dialect).unwrap_or_else(|| panic!("{name}: `{dialect}` is no dialect"));
        out.push((name, dialect));
    }
    out.sort();
    assert!(
        !out.is_empty(),
        "no cyclone*-type-objects.tsv in the corpus"
    );
    out
}

/// The form `dialect` forms its `TypeObject`s in, the one `zerodds-idlc
/// generate --dialect` and `zerodds-build` take
/// ([`TypeObjectForm::of_dialect`]).
fn form_of(dialect: Dialect) -> TypeObjectForm {
    TypeObjectForm::of_dialect(dialect)
}

/// `form` with the three readings [`Constructs`] names taken as the
/// specification takes them, and everything else (the numbering of union
/// branches, the component forms) left as it is.
fn specification_readings(form: TypeObjectForm) -> TypeObjectForm {
    form.with_minimal_type_flags_kept(false)
        .with_hash_id(HashIdForm::HashedName)
        .with_key_must_understand_declared(false)
}

/// One corpus file, by case. Each COMPLETE object of a hash identifier is
/// read back from Cyclone's octets and its identifier checked: MD5 of the
/// octets. The rows of a component identifier are gathered by form, and the
/// `typeinformation` row of a recursive case is kept as its octets.
fn cyclone_types(file: &str) -> BTreeMap<String, CycloneTypes> {
    let path = corpus_root().join(file);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{file}: {error}"));
    let mut out: BTreeMap<String, CycloneTypes> = BTreeMap::new();
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 6, "{line}");
        let (case, equivalence, role, hash, component, octets) = (
            fields[0], fields[1], fields[2], fields[3], fields[4], fields[5],
        );
        let types = out.entry(case.to_string()).or_default();
        if equivalence == "typeinformation" {
            assert!(
                types.information.replace(unhex(octets)).is_none(),
                "{case}: two TypeInformation rows"
            );
            continue;
        }
        let hash = hash_of(hash);
        if !component.is_empty() {
            let (index, length) = component
                .split_once('/')
                .unwrap_or_else(|| panic!("{case}: component `{component}`"));
            let index: i32 = index.parse().expect("scc_index");
            let length: i32 = length.parse().expect("scc_length");
            let held = match equivalence {
                "minimal" => &mut types.minimal_component,
                "complete" => &mut types.complete_component,
                other => panic!("{case}: equivalence {other}"),
            }
            .get_or_insert_with(CycloneComponent::default);
            if let Some(earlier) = held.hash {
                assert_eq!(earlier, hash, "{case}: two components in one form");
            }
            held.hash = Some(hash);
            held.length = length;
            if role == "topic" {
                held.topic = Some(index);
            }
            held.members.insert(index, unhex(octets));
            continue;
        }
        match (equivalence, role) {
            ("minimal", "topic") => types.topic_minimal = Some(hash),
            ("complete", "topic") => types.topic_complete = Some(hash),
            _ => {}
        }
        if equivalence == "complete" {
            let octets = unhex(octets);
            assert_eq!(hash_bytes(&octets), hash, "{case}: MD5 of the octets");
            let object = match TypeObject::from_bytes_le(&octets) {
                Ok(TypeObject::Complete(object)) => object,
                other => panic!(
                    "{case}: Cyclone's COMPLETE object {}: {other:?}",
                    hex(&hash.0)
                ),
            };
            types.complete.insert(hash.0, object);
            types.complete_octets.insert(hash.0, octets);
        }
    }
    out
}

/// Cyclone's octets of a case's sample, little endian, by case and
/// encoding (`expected-bytes.tsv`, the rows of `dialect`: `cyclone` holds
/// Cyclone DDS 11.1.0's, `cyclone-11.0` 11.0.1's).
fn cyclone_octets(dialect: Dialect) -> BTreeMap<(String, Encoding), Vec<u8>> {
    let path = corpus_root().join("expected-bytes.tsv");
    let text = std::fs::read_to_string(&path).expect("expected-bytes.tsv");
    let mut out = BTreeMap::new();
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 6, "{line}");
        if fields[1] != "values"
            || fields[3] != "le"
            || !fields[4].split(',').any(|name| name == dialect.as_str())
        {
            continue;
        }
        let encoding = match fields[2] {
            "xcdr1" => Encoding::PlainCdr1,
            "xcdr2" => Encoding::PlainCdr2,
            other => panic!("encoding {other}"),
        };
        out.insert((fields[0].to_string(), encoding), unhex(fields[5]));
    }
    out
}

fn read(case: &str, file: &str) -> String {
    let path = corpus_root().join(case).join(file);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{case}/{file}: {error}"))
}

/// The case's IDL read as Cyclone's `idlc` reads it: a type whose
/// extensibility the source does not say is `@final`, its default (XTypes
/// 1.3 §7.3.1.2.1.8 leaves the default to the IDL compiler's options; the
/// flags of Cyclone's objects say `IS_FINAL` for every such type,
/// enumerations and bitmasks included). The front end's
/// `default_extensibility` fills every type that carries one.
fn model_as_cyclone_reads_it(case: &str) -> Ast {
    model_of(case, Some(Extensibility::Final)).unwrap_or_else(|error| panic!("{case}: {error}"))
}

/// The case's IDL parsed, lowered with `default_extensibility` for a type
/// whose source says none, and resolved; the reason where a step refuses.
fn model_of(case: &str, default_extensibility: Option<Extensibility>) -> Result<Ast, String> {
    let idl = read(case, "type.idl");
    let parsed = zerodds_idl_parse::parse(&idl);
    if parsed.has_errors() {
        return Err(format!("{:?}", parsed.diagnostics()));
    }
    let options = zerodds_idl_lower::Options {
        default_extensibility,
        ..zerodds_idl_lower::Options::default()
    };
    let lowered =
        zerodds_idl_lower::lower_with(&parsed.syntax(), &format!("{case}/type.idl"), options);
    if !lowered.diagnostics.is_empty() {
        return Err(format!("{:?}", lowered.diagnostics));
    }
    let mut ast = lowered.ast;
    let report = ast
        .resolve_all_by_name()
        .map_err(|error| error.to_string())?;
    if !report.is_clean() {
        return Err(format!("{:?}", report.broken));
    }
    Ok(ast)
}

/// The type of one case, by the scoped name the case names.
fn find(ast: &Ast, name: &str) -> Option<zerodds_ast_core::Id<zerodds_ast::TypeNode>> {
    let segments: Vec<String> = name
        .split("::")
        .filter(|segment| !segment.is_empty())
        .map(std::string::ToString::to_string)
        .collect();
    ast.find_by_scoped_name(&zerodds_ast_core::ScopedName::absolute(segments))
        .ok()
        .and_then(zerodds_ast::AnyId::as_type)
}

/// Where the specification's readings and Cyclone's `idlc` part, by the
/// construct in the IDL, measured over the corpus. Each is a reading of
/// XTypes 1.3 that this project's default follows and `idlc` (11.0.1 and
/// 11.1.0) does not, and each is a field of [`TypeObjectForm`] that the
/// dialects `cyclone` and `cyclone-11.0` set to `idlc`'s:
///
/// - a `@key` member: its `IS_MUST_UNDERSTAND`, §7.2.2.4.4.4.8: key members
///   "shall always have their must understand attribute set to true";
///   `idlc` sets it from `@must_understand` alone. Both forms
///   (`TypeObjectForm::key_must_understand_declared`).
/// - a `@hashid` member without an argument (or with `""`): the COMPLETE
///   object's `AppliedBuiltinMemberAnnotations::hash_id` (Annex B) holds
///   the name the member id is hashed from, so that the type goes back to
///   its IDL (§7.3.4.3); `idlc` writes the argument as written, `""`
///   without one (`TypeObjectForm::hash_id`, `HashIdForm::Argument`).
/// - `@nested`, `@default_nested` or `@autoid(HASH)`: the MINIMAL object's
///   type flags are masked with Annex B's `TypeFlagMinimalMask`, which
///   takes `IS_NESTED` and `IS_AUTOID_HASH` out; `idlc` keeps them
///   (`TypeObjectForm::minimal_type_flags_kept`).
///
/// A union is not among them. It was, under a wrong reason: the
/// discriminator's `IS_MUST_UNDERSTAND`, which Cyclone sets as well (its
/// discriminator flags are `0x0011`, ours too). What parted every union
/// was the numbering of its branches, 0 and on in Cyclone 11.0.1's objects
/// and 1 and on in the specification's reading and in 11.1.0's; the
/// objects below are formed in the numbering of the file's dialect, and a
/// union case that parts them now is a finding.
struct Constructs {
    key: bool,
    hashid_without_argument: bool,
    nested_or_autoid_hash: bool,
}

impl Constructs {
    fn of(idl: &str) -> Self {
        let text: String = idl
            .lines()
            .map(|line| line.split("//").next().unwrap_or_default())
            .collect::<Vec<_>>()
            .join("\n");
        let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        // `@key` on a union's discriminator parts nothing: the identifiers
        // of key-on-union-discriminator are Cyclone's (`idlc` 11.1.0, both
        // numberings). Only a `@key` elsewhere counts.
        let keys = compact.matches("@key").count();
        let discriminator_keys = compact.matches("switch(@key").count();
        // `@hashid("name")` is written as the name in both readings; only
        // `@hashid` and `@hashid("")` part them.
        let hashid_without_argument = compact.match_indices("@hashid").any(|(at, word)| {
            let rest = &compact[at + word.len()..];
            !rest.starts_with('(') || rest.starts_with("(\"\")")
        });
        Self {
            key: keys > discriminator_keys || text.contains("#pragma keylist"),
            hashid_without_argument,
            nested_or_autoid_hash: text.contains("@nested")
                || text.contains("@default_nested")
                || compact.contains("@autoid(HASH)"),
        }
    }

    fn complete_differs(&self) -> bool {
        self.key || self.hashid_without_argument
    }

    fn minimal_differs(&self) -> bool {
        self.key || self.nested_or_autoid_hash
    }
}

#[test]
fn xtypes_7_3_4_6_the_type_identifiers_of_the_corpus_types_are_cyclones() {
    for (file, dialect) in corpora() {
        identifiers_are_cyclones(&file, dialect);
    }
}

/// Each case of `file` but the recursive ones, twice.
///
/// Under the file's dialect every identifier is Cyclone's, MINIMAL and
/// COMPLETE, and every COMPLETE object of the case's mapping in Cyclone's
/// file is one this project forms, octet for octet. Under the
/// specification's readings of the three [`Constructs`] (everything else
/// as the dialect forms it) the identifiers part from Cyclone's exactly
/// where a construct of the case says they do.
fn identifiers_are_cyclones(file: &str, dialect: Dialect) {
    let cyclone = cyclone_types(file);
    assert!(cyclone.len() >= 333, "{file}: {} cases", cyclone.len());
    let form = form_of(dialect);
    let specification = specification_readings(form);
    let mut moved: Vec<String> = Vec::new();
    let mut cases = 0usize;
    let mut same_under_the_dialect = 0usize;
    let mut same_under_the_specification = 0usize;
    let mut objects = 0usize;
    for (case, types) in &cyclone {
        // A recursive case has no hash identifier of its own; its
        // component is held by `components_are_cyclones`.
        if types.is_component() {
            continue;
        }
        cases += 1;
        let ast = model_as_cyclone_reads_it(case);
        let type_name = read(case, "type").trim().to_string();
        let Some(type_) = find(&ast, &type_name) else {
            panic!("{case}: `{type_name}` is not in the model");
        };
        let constructs = Constructs::of(&read(case, "type.idl"));
        for (reading, under_the_dialect, object_form, complete_differs, minimal_differs) in [
            ("the dialect", true, form, false, false),
            (
                "the specification's readings",
                false,
                specification,
                constructs.complete_differs(),
                constructs.minimal_differs(),
            ),
        ] {
            let complete = complete_type_object_in(&ast, type_, object_form)
                .map_err(|error: FromAstError| error.to_string())
                .and_then(|object| compute_complete_hash(&object).map_err(|e| format!("{e:?}")))
                .unwrap_or_else(|error| panic!("{case}: our COMPLETE TypeObject: {error}"));
            let minimal = minimal_type_object_in(&ast, type_, object_form)
                .map_err(|error: FromAstError| error.to_string())
                .and_then(|object| compute_minimal_hash(&object).map_err(|e| format!("{e:?}")))
                .unwrap_or_else(|error| panic!("{case}: our MINIMAL TypeObject: {error}"));
            for (equivalence, ours, theirs, differs) in [
                ("COMPLETE", complete, types.topic_complete, complete_differs),
                ("MINIMAL", minimal, types.topic_minimal, minimal_differs),
            ] {
                let theirs = theirs.expect("Cyclone's identifier");
                match (ours == theirs, differs) {
                    (true, false) if under_the_dialect => same_under_the_dialect += 1,
                    (true, false) => same_under_the_specification += 1,
                    (false, true) => {}
                    (true, true) => moved.push(format!(
                        "  {case} {equivalence} under {reading}: Cyclone's identifier, where a \
                         construct of the case should part them"
                    )),
                    (false, false) => moved.push(format!(
                        "  {case} {equivalence} under {reading}: ours {}, Cyclone's {}",
                        hex(&ours.0),
                        hex(&theirs.0)
                    )),
                }
            }
        }
        // The COMPLETE objects octet for octet: each one Cyclone's file
        // holds for the case (the topic type's and its dependencies') is
        // one this project forms under the dialect.
        let mut ours: BTreeMap<[u8; 14], Vec<u8>> = BTreeMap::new();
        let topic = complete_type_object_in(&ast, type_, form)
            .unwrap_or_else(|error| panic!("{case}: our COMPLETE TypeObject: {error}"));
        let dependencies = dependency_type_objects_in(&ast, type_, form)
            .unwrap_or_else(|error| panic!("{case}: our dependencies: {error}"));
        for object in std::iter::once(topic).chain(dependencies) {
            let octets = complete_hash_input(&object).expect("our COMPLETE object serialises");
            ours.insert(hash_bytes(&octets).0, octets);
        }
        for (hash, theirs) in &types.complete_octets {
            match ours.get(hash) {
                Some(octets) if octets == theirs => objects += 1,
                Some(octets) => moved.push(format!(
                    "  {case} COMPLETE {}: ours {}, Cyclone's {}",
                    hex(hash),
                    hex(octets),
                    hex(theirs)
                )),
                None => moved.push(format!(
                    "  {case} COMPLETE {}: Cyclone's object is none of ours",
                    hex(hash)
                )),
            }
        }
    }
    assert!(
        moved.is_empty(),
        "{file} under {}: {} identifiers or objects moved against Cyclone's:\n{}",
        dialect.as_str(),
        moved.len(),
        moved.join("\n")
    );
    // 332 cases of 339 over each of `idlc` 11.1.0's two files, the seven
    // recursive ones aside.
    assert!(cases >= 332, "{file}: {cases} cases compared");
    assert_eq!(same_under_the_dialect, 2 * cases, "{file}");
    assert!(
        objects >= cases,
        "{file}: {objects} COMPLETE objects compared"
    );
    // 263 COMPLETE and 266 MINIMAL identifiers of 333 cases over `idlc`
    // 11.0.1's file; 637 of 339 cases over each of `idlc` 11.1.0's two.
    assert!(
        same_under_the_specification >= 637,
        "{file}: {same_under_the_specification} identifiers the same as Cyclone's under the \
         specification's readings"
    );
}

/// The recursive cases of the corpus against the strongly connected
/// components `idlc` 11.1.0 puts them in (XTypes 1.3 §7.3.4.9.2), formed as
/// the file's dialect forms them.
#[test]
fn xtypes_7_3_4_9_2_the_recursive_corpus_types_are_cyclones_components() {
    for (file, dialect) in corpora() {
        components_are_cyclones(&file, dialect);
    }
}

/// `octets` with every reference to the component `hash` of kind `kind`
/// carrying hash zero, the temporary identifier of §7.3.4.9.2 step 4b.i
/// that the objects of step 4b.ii are built with, and the number of
/// references. A reference is a `StronglyConnectedComponentId`: from its
/// `DHEADER` (24, four-aligned, the `TI_STRONGLY_CONNECTED_COMPONENT`
/// octet before it) on, the `TypeObjectHashId` discriminator and the
/// fourteen octets.
fn with_hash_zero(octets: &[u8], kind: u8, hash: &EquivalenceHash) -> (Vec<u8>, usize) {
    let mut pattern = vec![24u8, 0, 0, 0, kind];
    pattern.extend_from_slice(&hash.0);
    let mut out = octets.to_vec();
    let mut found = 0usize;
    let mut at = 0usize;
    while at + pattern.len() <= out.len() {
        if out[at..at + pattern.len()] == pattern[..] {
            assert!(
                at.is_multiple_of(4) && out[at.saturating_sub(4)..at].contains(&0xB0),
                "the component hash at {at} of {} is not in an identifier",
                hex(octets)
            );
            out[at + 5..at + pattern.len()].fill(0);
            found += 1;
            at += pattern.len();
        } else {
            at += 1;
        }
    }
    (out, found)
}

/// The stream `idlc` 11.1.0 takes a component's hash over
/// (`get_scc_type_hash`, `src/tools/idlc/libidl/src/descriptor_type_meta.c`):
/// the member count as a `UInt32`, then each member's TypeObject on a
/// four-octet boundary. No `DHEADER`.
fn cyclone_component_stream(members: &[Vec<u8>]) -> Vec<u8> {
    let mut stream = u32::try_from(members.len())
        .expect("a count")
        .to_le_bytes()
        .to_vec();
    for member in members {
        while !stream.len().is_multiple_of(4) {
            stream.push(0);
        }
        stream.extend_from_slice(member);
    }
    stream
}

/// §7.3.4.9.2 step 4d, "the XCDR serialization for sequences with
/// encoding version 2": rule (12) of §7.4.3.5.3 for a sequence whose
/// element, `TypeObject`, is not primitive, a `DHEADER` before the count
/// and the elements.
fn xcdr2_type_object_seq(members: &[Vec<u8>]) -> Vec<u8> {
    let body = cyclone_component_stream(members);
    let mut stream = u32::try_from(body.len())
        .expect("a length")
        .to_le_bytes()
        .to_vec();
    stream.extend_from_slice(&body);
    stream
}

/// The serialized members of a component, MINIMAL and COMPLETE, each with
/// its `DHEADER`: the octets the corpus files hold and the hash is taken
/// over.
fn member_octets(
    component: &zerodds_types::resolve::TypeComponent,
    object_form: TypeObjectForm,
) -> (Vec<Vec<u8>>, Vec<Vec<u8>>) {
    let minimal = component
        .minimal
        .iter()
        .map(|object| {
            minimal_hash_input_with(object, object_form.minimal_member_trailing_octet)
                .expect("our MINIMAL member serialises")
        })
        .collect();
    let complete = component
        .complete
        .iter()
        .map(|object| complete_hash_input(object).expect("our COMPLETE member serialises"))
        .collect();
    (minimal, complete)
}

/// Each recursive case of `file`, both forms, against Cyclone's component.
///
/// Under the file's dialect (`cyclone` or `cyclone-11.0`, both of which
/// set `TypeObjectForm::component_hash_without_dheader`) everything meets:
/// the members of the component and their order (step 4b: by fully
/// qualified name, numbered from 1), `scc_length`, the topic type's
/// `scc_index`, the component hash and every member's TypeObject, octet for
/// octet with the hash its references carry.
///
/// The specification's form, the same dialect with the hash over the
/// `TypeObjectSeq` under rule (12) of §7.4.3.5.3 ([`xcdr2_type_object_seq`]),
/// parts from it in the hash alone: its members are Cyclone's once the hash
/// is set aside on both sides, its hash is the MD5 of them with the
/// `DHEADER`, and Cyclone's the MD5 of the same members without it
/// ([`cyclone_component_stream`]). A case where anything else parts them is
/// a finding.
fn components_are_cyclones(file: &str, dialect: Dialect) {
    let cyclone = cyclone_types(file);
    let object_form = form_of(dialect);
    assert!(
        object_form.component_hash_without_dheader,
        "{file}: `{}` does not form Cyclone's component hash",
        dialect.as_str()
    );
    let specification = object_form.with_component_hash_without_dheader(false);
    let mut moved: Vec<String> = Vec::new();
    let mut compared = 0usize;
    for (case, types) in &cyclone {
        if !types.is_component() {
            continue;
        }
        let ast = model_as_cyclone_reads_it(case);
        let type_name = read(case, "type").trim().to_string();
        let Some(type_) = find(&ast, &type_name) else {
            panic!("{case}: `{type_name}` is not in the model");
        };
        let component = |form: TypeObjectForm| match type_component_in(&ast, type_, form) {
            Ok(Some(component)) => Ok(component),
            Ok(None) => Err(format!("  {case}: in no component here")),
            Err(error) => Err(format!("  {case}: our component: {error}")),
        };
        let (ours, spec) = match (component(object_form), component(specification)) {
            (Ok(ours), Ok(spec)) => (ours, spec),
            (Err(error), _) | (_, Err(error)) => {
                moved.push(error);
                continue;
            }
        };
        let (minimal, complete) = member_octets(&ours, object_form);
        let (spec_minimal, spec_complete) = member_octets(&spec, specification);
        for (label, form, kind, (our_hash, our_members), (spec_hash, spec_members), theirs) in [
            (
                "MINIMAL",
                Form::Minimal,
                EK_MINIMAL,
                (ours.minimal_hash, &minimal),
                (spec.minimal_hash, &spec_minimal),
                &types.minimal_component,
            ),
            (
                "COMPLETE",
                Form::Complete,
                EK_COMPLETE,
                (ours.complete_hash, &complete),
                (spec.complete_hash, &spec_complete),
                &types.complete_component,
            ),
        ] {
            let Some(theirs) = theirs else {
                moved.push(format!("  {case} {label}: Cyclone wrote no component"));
                continue;
            };
            let their_hash = theirs.hash.expect("Cyclone's component hash");
            let identifier = match type_identifier_in(&ast, type_, form, object_form) {
                Ok(TypeIdentifier::StronglyConnectedComponent(id)) => id,
                other => {
                    moved.push(format!("  {case} {label}: our identifier is {other:?}"));
                    continue;
                }
            };
            assert_eq!(identifier.hash, our_hash, "{case} {label}");
            assert_eq!(identifier.equivalence_kind, kind, "{case} {label}");
            if identifier.scc_length != theirs.length
                || Some(identifier.scc_index) != theirs.topic
                || our_members.len() != theirs.members.len()
            {
                moved.push(format!(
                    "  {case} {label}: ours index {} of {} ({} objects), Cyclone's {:?} of {} \
                     ({} objects)",
                    identifier.scc_index,
                    identifier.scc_length,
                    our_members.len(),
                    theirs.topic,
                    theirs.length,
                    theirs.members.len()
                ));
                continue;
            }
            if our_hash != their_hash {
                moved.push(format!(
                    "  {case} {label}: our component hash {}, Cyclone's {}",
                    hex(&our_hash.0),
                    hex(&their_hash.0)
                ));
                continue;
            }
            let mut objects_differ = false;
            for (index, (our_object, their_object)) in
                our_members.iter().zip(theirs.members.values()).enumerate()
            {
                if our_object != their_object {
                    objects_differ = true;
                    moved.push(format!(
                        "  {case} {label} member {}: ours {}, Cyclone's {}",
                        index + 1,
                        hex(our_object),
                        hex(their_object)
                    ));
                }
            }
            if objects_differ {
                continue;
            }
            // Cyclone's hash is its computation over its members, with the
            // references set to hash zero (step 4b.i).
            let mut references = 0usize;
            let theirs_zeroed: Vec<Vec<u8>> = theirs
                .members
                .values()
                .map(|octets| {
                    let (zeroed, found) = with_hash_zero(octets, kind, &their_hash);
                    references += found;
                    zeroed
                })
                .collect();
            assert!(
                references > 0,
                "{case} {label}: no reference to the component"
            );
            assert_eq!(
                hash_bytes(&cyclone_component_stream(&theirs_zeroed)),
                their_hash,
                "{case} {label}: Cyclone's hash over Cyclone's members"
            );
            // The specification's form: the same members, the hash under
            // rule (12), and no other difference.
            let spec_zeroed: Vec<Vec<u8>> = spec_members
                .iter()
                .map(|octets| with_hash_zero(octets, kind, &spec_hash).0)
                .collect();
            assert_eq!(
                hash_bytes(&xcdr2_type_object_seq(&spec_zeroed)),
                spec_hash,
                "{case} {label}: the specification's hash over its members, rule (12)"
            );
            if spec_zeroed != theirs_zeroed {
                moved.push(format!(
                    "  {case} {label}: under the specification's form the members part from \
                     Cyclone's beyond the hash"
                ));
            } else if spec_hash == their_hash {
                moved.push(format!(
                    "  {case} {label}: Cyclone's hash under the specification's form, where \
                     the DHEADER should part them"
                ));
            } else {
                compared += 1;
            }
        }
    }
    assert!(
        moved.is_empty(),
        "{file} under {}: {} components moved against Cyclone's:\n{}",
        dialect.as_str(),
        moved.len(),
        moved.join("\n")
    );
    // recursive-array, -mutual, -optional, -optional-external,
    // -self-sequence, -typedef-sequence and -union-branch, both forms.
    assert!(compared >= 14, "{file}: {compared} components compared");
}

/// The TypeInformation of each recursive corpus type against the one
/// `idlc` 11.1.0 writes for it (`TYPE_INFO_CDR_<type>`, XTypes 1.3
/// §7.6.3.2.1).
#[test]
fn xtypes_7_6_3_2_1_the_type_information_of_a_recursive_corpus_type_is_cyclones() {
    for (file, dialect) in corpora() {
        type_information_is_cyclones(&file, dialect);
    }
}

/// Each recursive case of `file`: the TypeInformation the runtime announces
/// for the topic type (`TypeInformation::from_component_in`, over a
/// registry holding the component in both forms), formed as the file's
/// dialect forms it, is Cyclone's, as a value and octet for octet. Cyclone
/// names the type by its own `scc_index` and lists the other members of
/// the component, each by its own index with the size of its own object;
/// for a component of one type the list is empty.
///
/// The specification's form (§7.6.3.2.1: "the identifier of the whole
/// Strongly-Connected Component (SCCIdentifier)") names the component with
/// `scc_index` 0 instead, which Cyclone DDS 11.1.0's `libddsc` refuses
/// (`type_add_deps`, `ddsi_typelib.c`): held to differ.
fn type_information_is_cyclones(file: &str, dialect: Dialect) {
    let cyclone = cyclone_types(file);
    let object_form = form_of(dialect);
    let mut moved: Vec<String> = Vec::new();
    let mut compared = 0usize;
    for (case, types) in &cyclone {
        if !types.is_component() {
            continue;
        }
        let Some(octets) = &types.information else {
            moved.push(format!("  {case}: no TypeInformation row"));
            continue;
        };
        let theirs = TypeInformation::from_bytes_le(octets)
            .unwrap_or_else(|error| panic!("{case}: Cyclone's TypeInformation: {error:?}"));
        let ast = model_as_cyclone_reads_it(case);
        let type_name = read(case, "type").trim().to_string();
        let Some(type_) = find(&ast, &type_name) else {
            panic!("{case}: `{type_name}` is not in the model");
        };
        let Ok(Some(component)) = type_component_in(&ast, type_, object_form) else {
            moved.push(format!("  {case}: in no component here"));
            continue;
        };
        let Ok(TypeIdentifier::StronglyConnectedComponent(scc)) =
            type_identifier_in(&ast, type_, Form::Complete, object_form)
        else {
            moved.push(format!("  {case}: no component identifier"));
            continue;
        };
        let mut registry = TypeRegistry::new();
        registry.insert_type_component(&component);
        let ours = TypeInformation::from_component_in(&scc, &registry, object_form)
            .unwrap_or_else(|error| panic!("{case}: our TypeInformation: {error:?}"));
        if ours != theirs {
            moved.push(format!("  {case}: ours {ours:?}\n    Cyclone's {theirs:?}"));
            continue;
        }
        let our_octets = ours.to_bytes_le().expect("our TypeInformation encodes");
        if &our_octets != octets {
            moved.push(format!(
                "  {case}: the same value in other octets: ours {}, Cyclone's {}",
                hex(&our_octets),
                hex(octets)
            ));
            continue;
        }
        let specification = TypeInformation::from_component_in(
            &scc,
            &registry,
            object_form.with_component_dependents_as_members(false),
        )
        .unwrap_or_else(|error| panic!("{case}: the specification's TypeInformation: {error:?}"));
        let names_the_component = |side: &zerodds_types::TypeIdentifierWithDependencies| {
            matches!(
                side.dependent_typeids.first().map(|dependency| &dependency.type_id),
                Some(TypeIdentifier::StronglyConnectedComponent(id)) if id.scc_index == 0
            )
        };
        if specification == theirs
            || !names_the_component(&specification.minimal)
            || !names_the_component(&specification.complete)
        {
            moved.push(format!(
                "  {case}: the specification's form does not name the component by its \
                 SCCIdentifier: {specification:?}"
            ));
            continue;
        }
        compared += 1;
    }
    assert!(
        moved.is_empty(),
        "{file} under {}: {} TypeInformation moved against Cyclone's:\n{}",
        dialect.as_str(),
        moved.len(),
        moved.join("\n")
    );
    // The seven recursive cases: recursive-mutual and recursive-union-branch
    // with one dependency, recursive-typedef-sequence with the alias in the
    // component, the four components of one type with none.
    assert!(compared >= 7, "{file}: {compared} TypeInformation compared");
}

#[test]
fn xtypes_7_3_4_3_a_type_rebuilt_from_cyclones_type_object_writes_cyclones_octets() {
    for (file, dialect) in corpora() {
        let octets = cyclone_octets(dialect);
        rebuilt_types_write_cyclones_octets(&file, dialect, &octets);
        rebuilt_components_write_cyclones_octets(&file, dialect, &octets);
    }
}

/// The recursive cases of `file`: the type rebuilt from the members of
/// Cyclone's COMPLETE component (`TypeRegistry::insert_component` under
/// Cyclone's component hash, the topic type at its `scc_index`) writes the
/// case's sample as Cyclone does, in the cells `expected-bytes.tsv` holds
/// for the file's dialect. §7.3.4.3 for a recursive type: every property
/// that reaches the wire comes back from the objects of the component,
/// through references that name the component and a position in it.
fn rebuilt_components_write_cyclones_octets(
    file: &str,
    dialect: Dialect,
    octets: &BTreeMap<(String, Encoding), Vec<u8>>,
) {
    let cyclone = cyclone_types(file);
    let mut compared = 0usize;
    let mut moved: Vec<String> = Vec::new();
    for (case, types) in &cyclone {
        let Some(component) = &types.complete_component else {
            continue;
        };
        let cells: Vec<(Encoding, &Vec<u8>)> = [Encoding::PlainCdr2, Encoding::PlainCdr1]
            .into_iter()
            .filter_map(|encoding| {
                octets
                    .get(&(case.clone(), encoding))
                    .map(|expected| (encoding, expected))
            })
            .collect();
        // recursive-array has no cell (no implementation writes a value of
        // it, and this project plans no layout for it: the case's README);
        // under `cyclone-11.0` the cells are 11.0.1's, whose `idlc`
        // compiles no recursive type.
        if cells.is_empty() {
            continue;
        }
        let (members, topic) = component_members(case, component);
        let mut registry = registry_of(types);
        registry.insert_component(component.hash.expect("Cyclone's component hash"), members);
        let rebuilt = match zerodds_types::dynamic::dynamic_type(&topic, &registry) {
            Ok(view) => view,
            Err(error) => {
                moved.push(format!(
                    "  {case}: Cyclone's component does not rebuild: {error}"
                ));
                continue;
            }
        };
        let values: Value = serde_json::from_str(&read(case, "values.json"))
            .unwrap_or_else(|error| panic!("{case}/values.json: {error}"));
        for (encoding, expected) in cells {
            let request = ProbeRequest::in_dialect(
                &rebuilt.qualified_name(),
                encoding,
                Endianness::Little,
                dialect,
            );
            match encode::<Value>(rebuilt.ast(), &request, &values) {
                Ok(written) if &written == expected => compared += 1,
                Ok(written) => moved.push(format!(
                    "  {case} {encoding:?}: the rebuilt type wrote {}, Cyclone {}",
                    hex(&written),
                    hex(expected)
                )),
                Err(error) => moved.push(format!(
                    "  {case} {encoding:?}: the rebuilt type does not write the sample: {error}"
                )),
            }
        }
    }
    assert!(
        moved.is_empty(),
        "{file} under {}: {} of Cyclone's cells of a recursive case are not written by the type \
         rebuilt from its component:\n{}",
        dialect.as_str(),
        moved.len(),
        moved.join("\n")
    );
    // `cyclone`: recursive-mutual, -optional, -optional-external,
    // -self-sequence, -typedef-sequence and -union-branch, XCDR2 and XCDR1
    // little endian (matrix column `cyclone-11.1`). `cyclone-11.0`: none.
    let least = if dialect == Dialect::Cyclone { 12 } else { 0 };
    assert!(
        compared >= least,
        "{file}: {compared} cells of a recursive case compared"
    );
}

/// The little-endian cells of Cyclone DDS 11.1.0 (`expected-bytes.tsv`,
/// dialect `cyclone`) that no value of the axes reproduces, so that a
/// type rebuilt from 11.1.0's TypeObject and written under the dialect
/// `cyclone` writes other octets. The same cells are declared in
/// `crates/wire-probe/tests/fixtures/expected_bytes_gaps.tsv`. A listed
/// cell that is written as Cyclone writes it fails the test too.
///
/// Empty since projector arc 32 (#12985). The four #12889 named are
/// written: `annotation-must-understand-unannotated` under XCDR1 since
/// `PlCdr1HeaderPolicy::AlwaysExtended` pads nothing after a final
/// parameter, `evolution-union-unselected` and `union-mutable` under
/// XCDR2 since the dialect takes `MutableUnionFraming::NextIntMembers`,
/// and `evolution-union-unselected` under XCDR1 since that value closes a
/// `@mutable` union member's parameter in an `@optional` member's role,
/// as `dds_stream_write_mutable_uniBO` does at tag 11.1.0.
const CYCLONE_11_1_UNREPRODUCED: [(&str, &str); 0] = [];

/// The octets of `expected-bytes.tsv` are the matrix's Cyclone columns:
/// the rows of the dialect `cyclone` are `idlc` and `libddsc` 11.1.0's
/// (column `cyclone-11.1`), those of `cyclone-11.0` 11.0.1's (column
/// `cyclone`). Each file is held to the rows of its own dialect.
fn rebuilt_types_write_cyclones_octets(
    file: &str,
    dialect: Dialect,
    octets: &BTreeMap<(String, Encoding), Vec<u8>>,
) {
    let cyclone = cyclone_types(file);
    let declared: &[(&str, &str)] = if dialect == Dialect::Cyclone {
        &CYCLONE_11_1_UNREPRODUCED
    } else {
        &[]
    };
    let mut compared = 0usize;
    let mut unreproduced: Vec<(String, String)> = Vec::new();
    let mut moved: Vec<String> = Vec::new();
    for (case, types) in &cyclone {
        // A type rebuilt from a component (`TypeRegistry::insert_component`)
        // is held to Cyclone's octets in
        // `rebuilt_components_write_cyclones_octets`.
        if types.is_component() {
            continue;
        }
        let topic = types.topic_complete.expect("a topic type");
        let registry = registry_of(types);
        let object = &types.complete[&topic.0];
        let rebuilt = match zerodds_types::dynamic::dynamic_type(object, &registry) {
            Ok(view) => view,
            Err(error) => {
                moved.push(format!(
                    "  {case}: Cyclone's object does not rebuild: {error}"
                ));
                continue;
            }
        };
        let values: Value = serde_json::from_str(&read(case, "values.json"))
            .unwrap_or_else(|error| panic!("{case}/values.json: {error}"));
        for encoding in [Encoding::PlainCdr2, Encoding::PlainCdr1] {
            let Some(expected) = octets.get(&(case.clone(), encoding)) else {
                continue;
            };
            let request = ProbeRequest::in_dialect(
                &rebuilt.qualified_name(),
                encoding,
                Endianness::Little,
                dialect,
            );
            let written = encode::<Value>(rebuilt.ast(), &request, &values);
            if !matches!(&written, Ok(octets) if octets == expected)
                && declared.contains(&(case.as_str(), format!("{encoding:?}").as_str()))
            {
                unreproduced.push((case.clone(), format!("{encoding:?}")));
                continue;
            }
            match written {
                Ok(written) if &written == expected => compared += 1,
                Ok(written) => moved.push(format!(
                    "  {case} {encoding:?}: the rebuilt type wrote {}, Cyclone {}",
                    hex(&written),
                    hex(expected)
                )),
                Err(error) => moved.push(format!(
                    "  {case} {encoding:?}: the rebuilt type does not write the sample: {error}"
                )),
            }
        }
    }
    assert!(
        moved.is_empty(),
        "{file} under {}: {} of Cyclone's cells are not written by the type rebuilt from its \
         TypeObject:\n{}",
        dialect.as_str(),
        moved.len(),
        moved.join("\n")
    );
    let stale: Vec<String> = declared
        .iter()
        .filter(|(case, encoding)| !unreproduced.iter().any(|(c, e)| c == case && e == encoding))
        .map(|(case, encoding)| format!("  {case} {encoding}"))
        .collect();
    assert!(
        stale.is_empty(),
        "{file} under {}: declared in CYCLONE_11_1_UNREPRODUCED and written as Cyclone writes \
         it, or not in the table; remove it:\n{}",
        dialect.as_str(),
        stale.join("\n")
    );
    // The little-endian `values` cells of `expected-bytes.tsv` (matrix
    // 5a5aeaaadd1) of the file's dialect whose case the file holds,
    // measured: `cyclone` 648 over the file's 339 cases, none of them
    // declared above (4 until projector #12915, 1 until #12985);
    // `cyclone-11.0` 626, the file (`idlc` 11.1.0
    // under `-f legacy-union-member-ids`) holding neither
    // enum-bitbound-8-value nor its twin, which 11.0.1 writes. The table of
    // the full run of December 2026 adds two `cyclone-11.0` cells the file
    // holds the case of (key-in-base-struct, xcdr1 and xcdr2, the octets of
    // the `cyclone` rows; projector arc 32, #13714): 628 expected there, not
    // measured, and the bound stays the measured one. Neither
    // file holds evolution-mutable-map (`idlc` wrote no gen.c for it), and
    // the seven `recursive-*` cases the files hold are left out above;
    // 11.1.0 writes all eight.
    let least = if dialect == Dialect::Cyclone {
        648
    } else {
        626
    };
    assert!(compared >= least, "{file}: {compared} cells compared");
}

/// The octets of a COMPLETE object as a TypeLookup reply carries it,
/// `DHEADER` included.
fn octets_of(object: &CompleteTypeObject) -> Vec<u8> {
    TypeObject::Complete(object.clone())
        .to_bytes_le()
        .expect("a COMPLETE object encodes")
}

/// The qualified name an object carries, read from its `Debug` spelling,
/// for a message.
fn named(object: &CompleteTypeObject) -> String {
    let text = format!("{object:?}");
    ["type_name: \"", "annotation_name: \""]
        .iter()
        .find_map(|field| text.split(field).nth(1)?.split('"').next())
        .unwrap_or("<anonymous>")
        .to_string()
}

/// Where two objects of one type first part, in their `Debug` spelling:
/// the field that holds the difference, as formed and as received.
fn parting(formed: &CompleteTypeObject, received: &CompleteTypeObject) -> String {
    let (ours, theirs): (Vec<char>, Vec<char>) = (
        format!("{formed:?}").chars().collect(),
        format!("{received:?}").chars().collect(),
    );
    let at = ours
        .iter()
        .zip(&theirs)
        .position(|(a, b)| a != b)
        .unwrap_or_else(|| ours.len().min(theirs.len()));
    let from = ours[..at]
        .windows(2)
        .rposition(|pair| pair == [',', ' '])
        .map_or(0, |position| position + 2);
    let excerpt = |text: &[char]| -> String {
        text[from.min(text.len())..(at + 48).min(text.len())]
            .iter()
            .collect()
    };
    format!(
        "formed `{}`, received `{}`",
        excerpt(&ours),
        excerpt(&theirs)
    )
}

/// `formed` against `received`, by identifier: each received object is
/// formed again octet for octet, and nothing else is formed. A received
/// object formed otherwise is named with the field where the two part.
fn compare_formed(
    case: &str,
    received: &[CompleteTypeObject],
    formed: &[CompleteTypeObject],
    parted: &mut Vec<String>,
) -> usize {
    let by_hash = |objects: &[CompleteTypeObject]| -> BTreeMap<[u8; 14], CompleteTypeObject> {
        objects
            .iter()
            .map(|object| (hash_bytes(&octets_of(object)).0, object.clone()))
            .collect()
    };
    let (theirs, ours) = (by_hash(received), by_hash(formed));
    let mut equal = 0usize;
    for (hash, object) in &theirs {
        if ours.contains_key(hash) {
            equal += 1;
            continue;
        }
        let name = named(object);
        match ours.values().find(|other| named(other) == name) {
            Some(other) => parted.push(format!("  {case}: {name}: {}", parting(other, object))),
            None => parted.push(format!("  {case}: {name} is not formed again")),
        }
    }
    for (hash, object) in &ours {
        let name = named(object);
        if !theirs.contains_key(hash) && !theirs.values().any(|other| named(other) == name) {
            parted.push(format!("  {case}: {name} is formed and was not received"));
        }
    }
    equal
}

/// What the model rebuilt from `root` (`dynamic::dynamic_type` over
/// `registry`) forms in `form`: the topic type and its dependencies, or,
/// for a type in a strongly connected component, the component's members
/// and its hash.
fn formed_again(
    root: &CompleteTypeObject,
    registry: &TypeRegistry,
    form: TypeObjectForm,
) -> Result<(Vec<CompleteTypeObject>, Option<EquivalenceHash>), String> {
    let rebuilt =
        zerodds_types::dynamic::dynamic_type(root, registry).map_err(|error| error.to_string())?;
    let (ast, id) = (rebuilt.ast(), rebuilt.id());
    if let Some(component) = type_component_in(ast, id, form).map_err(|error| error.to_string())? {
        return Ok((component.complete, Some(component.complete_hash)));
    }
    let mut objects =
        vec![complete_type_object_in(ast, id, form).map_err(|error| error.to_string())?];
    objects.extend(dependency_type_objects_in(ast, id, form).map_err(|error| error.to_string())?);
    Ok((objects, None))
}

/// §7.3.4.3 read the other way: the model rebuilt from Cyclone's COMPLETE
/// objects forms them again, octet for octet, in the form the model
/// records (`TypeObjectForm::as_recorded` over the file's dialect: each
/// key member's flags and each `hash_id` as received). For a plain case
/// that is the topic type and each of its dependencies; for a recursive one
/// the members of its component and the component's hash. A property
/// `dynamic::to_ast` does not read back shows here as another object, and
/// so as another identifier for the type and for every type naming it, as
/// `enum_flags` and `bitmask_flags` did until projector arc 38 (arc 39,
/// K1).
#[test]
fn xtypes_7_3_4_3_a_type_rebuilt_from_cyclones_type_objects_forms_them_again() {
    for (file, dialect) in corpora() {
        let recorded = form_of(dialect).as_recorded();
        let mut parted: Vec<String> = Vec::new();
        let mut equal = 0usize;
        for (case, types) in &cyclone_types(&file) {
            let mut registry = registry_of(types);
            let (root, received, component_hash) = match &types.complete_component {
                Some(component) => {
                    let (members, topic) = component_members(case, component);
                    let hash = component.hash.expect("Cyclone's component hash");
                    registry.insert_component(hash, members.clone());
                    (topic, members, Some(hash))
                }
                None => {
                    let topic = types.topic_complete.expect("a topic type");
                    let received: Vec<CompleteTypeObject> =
                        types.complete.values().cloned().collect();
                    (types.complete[&topic.0].clone(), received, None)
                }
            };
            match formed_again(&root, &registry, recorded) {
                Ok((formed, hash)) => {
                    equal += compare_formed(case, &received, &formed, &mut parted);
                    if hash != component_hash {
                        parted.push(format!(
                            "  {case}: the component's hash is {:?}, Cyclone's {:?}",
                            hash.map(|h| hex(&h.0)),
                            component_hash.map(|h| hex(&h.0))
                        ));
                    }
                }
                Err(error) => parted.push(format!("  {case}: does not form again: {error}")),
            }
        }
        assert!(
            parted.is_empty(),
            "{file} under {}: {} of Cyclone's COMPLETE objects do not come back from the model \
             rebuilt from them:\n{}",
            dialect.as_str(),
            parted.len(),
            parted.join("\n")
        );
        assert!(equal > 0, "{file}: no object compared");
    }
}

/// The corpus cases, each a directory with a `type.idl` and a `type`
/// naming its topic type.
fn corpus_cases() -> Vec<String> {
    let mut cases: Vec<String> = std::fs::read_dir(corpus_root())
        .expect("tests/interop-corpus")
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            (path.join("type.idl").is_file() && path.join("type").is_file())
                .then(|| path.file_name()?.to_str().map(str::to_string))?
        })
        .collect();
    cases.sort();
    cases
}

/// §7.3.4.3 for this project's own objects: for each corpus case, the
/// COMPLETE objects `from_ast` forms for its topic type — in the
/// specification's form from the IDL as written, and in the `cyclone` form
/// from the IDL as Cyclone's `idlc` reads it — go through the wire,
/// rebuild, and form again octet for octet in the recorded form. A case
/// whose IDL the front end refuses, or whose type `from_ast` does not form,
/// is no round trip and is counted, not compared (arc 39, K1).
#[test]
fn xtypes_7_3_4_3_a_type_rebuilt_from_its_own_type_objects_forms_them_again() {
    let mut parted: Vec<String> = Vec::new();
    let mut refused: Vec<String> = Vec::new();
    let mut equal = 0usize;
    for case in corpus_cases() {
        let name = read(&case, "type").trim().to_string();
        for (default_extensibility, form) in [
            (None, TypeObjectForm::SPECIFICATION),
            (Some(Extensibility::Final), form_of(Dialect::Cyclone)),
        ] {
            let label = format!("{case} ({form})");
            let ast = match model_of(&case, default_extensibility) {
                Ok(ast) => ast,
                Err(error) => {
                    refused.push(format!("  {label}: the front end refuses: {error}"));
                    continue;
                }
            };
            let Some(id) = find(&ast, &name) else {
                refused.push(format!("  {label}: no type `{name}`"));
                continue;
            };
            let mut registry = TypeRegistry::new();
            let formed = register_all_in(&ast, &mut registry, form)
                .map_err(|error| error.to_string())
                .and_then(|_| match type_component_in(&ast, id, form) {
                    Ok(Some(component)) => {
                        let position = component
                            .complete
                            .iter()
                            .position(|member| named(member) == name.trim_start_matches("::"))
                            .unwrap_or(0);
                        Ok((
                            component.complete[position].clone(),
                            component.complete.clone(),
                            Some(component.complete_hash),
                        ))
                    }
                    Ok(None) => {
                        let root = complete_type_object_in(&ast, id, form)
                            .map_err(|error| error.to_string())?;
                        let mut all = vec![root.clone()];
                        all.extend(
                            dependency_type_objects_in(&ast, id, form)
                                .map_err(|error| error.to_string())?,
                        );
                        Ok((root, all, None))
                    }
                    Err(error) => Err(error.to_string()),
                });
            let (root, received, component_hash) = match formed {
                Ok(formed) => formed,
                Err(error) => {
                    refused.push(format!("  {label}: from_ast does not form it: {error}"));
                    continue;
                }
            };
            let root = match TypeObject::from_bytes_le(&octets_of(&root)) {
                Ok(TypeObject::Complete(object)) => object,
                other => {
                    panic!("{label}: the object does not come back from its octets: {other:?}")
                }
            };
            match formed_again(&root, &registry, form.as_recorded()) {
                Ok((formed, hash)) => {
                    equal += compare_formed(&label, &received, &formed, &mut parted);
                    if hash != component_hash {
                        parted.push(format!("  {label}: the component's hash moved"));
                    }
                }
                Err(error) => parted.push(format!("  {label}: does not form again: {error}")),
            }
        }
    }
    assert!(
        parted.is_empty(),
        "{} of the corpus types' own COMPLETE objects do not come back from the model rebuilt \
         from them:\n{}",
        parted.len(),
        parted.join("\n")
    );
    let unexpected: Vec<&String> = refused
        .iter()
        .filter(|line| {
            !NOT_FORMED
                .iter()
                .any(|case| line.starts_with(&format!("  {case} (")))
        })
        .collect();
    assert!(
        unexpected.is_empty(),
        "{} corpus types are not formed and not declared in NOT_FORMED:\n{}",
        unexpected.len(),
        unexpected
            .iter()
            .map(|line| line.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    );
    let stale: Vec<&&str> = NOT_FORMED
        .iter()
        .filter(|case| {
            !refused
                .iter()
                .any(|line| line.starts_with(&format!("  {case} (")))
        })
        .collect();
    assert!(
        stale.is_empty(),
        "declared in NOT_FORMED and formed: {stale:?}"
    );
    assert!(equal > 0, "no object compared");
}

/// The corpus cases whose type is no round trip: the front end refuses
/// the IDL, or `from_ast` forms no object for the type, by a clause each
/// (measured in the check of projector arc 39: these 17, in both forms). A
/// case formed again fails the test until it is taken out.
const NOT_FORMED: [&str; 17] = [
    // XTypes 1.3 §7.3 has no TypeIdentifier for `fixed` (DDSXTY14-28 asks
    // for one, §7.3.4.2 has no kind).
    "array-1d-fixed",
    "array-1d-fixed-unannotated",
    "fixed-basic",
    "fixed-basic-unannotated",
    "fixed-scale-equals-digits",
    "fixed-scale-equals-digits-unannotated",
    "fixed-scales",
    "fixed-scales-unannotated",
    "sequence-fixed",
    "sequence-fixed-unannotated",
    // §7.3.4.5.3.2 writes a case label as a 32-bit integer; a label of
    // these discriminators does not fit one.
    "union-discriminator-longlong",
    "union-discriminator-longlong-unannotated",
    "union-discriminator-ulong",
    "union-discriminator-ulong-unannotated",
    "union-discriminator-ulonglong",
    "union-discriminator-ulonglong-unannotated",
    // OMG IDL 4.2 §7.5.2: a module named as the scope it is declared in;
    // the front end refuses the IDL.
    "resolve-module-named-as-type",
];
