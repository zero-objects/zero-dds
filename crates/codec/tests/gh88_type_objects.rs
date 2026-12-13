// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! GitHub #88: the TypeObjects of the issue's types, from its IDL and from
//! `derive(DdsType)`, against the ones `idlc` of Cyclone DDS 11.1.0 writes,
//! without a network.
//!
//! The reference is `idlc`'s own output for the IDL of each case in
//! `tools/interop-live-peers/cases/` (`idlc-11.1.0-type-objects.tsv`, made
//! by `tools/expected-bytes/idlc_type_objects.py` from the C `idlc` 11.1.0
//! generated on the test host): the MINIMAL and COMPLETE TypeObjects of the
//! topic type and of every type it depends on, octet for octet, and the
//! TypeInformation of the topic type. The cases:
//!
//! - `gh88-union-enum`: the issue's IDL, a `@final` enumeration as the
//!   discriminator of a `@final @nested` union with `uint8`, `uint16` and
//!   `uint32` branches, the member of a `@final @topic` structure; the
//!   issue's Rust types as written (`A(u8)`: a `u8` is IDL `uint8`,
//!   projector #14231);
//! - `gh88-union-enum-octet`: the same with `octet a;`, the issue's Rust
//!   types with `#[dds(idl = "octet")]` on the branch (what `A(u8)` was
//!   before #14231);
//! - `gh88-union-struct-branches`: a `@final @nested` union whose two
//!   branches are structures, the last member of the topic type, as the
//!   issue's second report describes it.
//!
//! The form is the one a participant takes from `wire.codec_dialect:
//! cyclone` alone (`RuntimeConfig::type_object_form`), and the MINIMAL
//! objects are projected from the COMPLETE ones by a `TypeRegistry` that
//! keeps the type flags as that configuration says, as the runtime projects
//! the ones it announces and serves.

#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic, missing_docs)]

use std::collections::BTreeMap;
use std::path::PathBuf;

use zerodds_codec::DdsType;
use zerodds_dcps::DdsType as DcpsType;
use zerodds_dcps::runtime::{ConfigSource, RuntimeConfig};
use zerodds_types::from_ast::TypeObjectForm;
use zerodds_types::hash::{
    complete_hash_input, compute_complete_hash, hash_bytes, minimal_hash_input_with,
};
use zerodds_types::resolve::TypeRegistry;
use zerodds_types::{CompleteTypeObject, TypeIdentifier, TypeInformation, TypeObject};

// --- the issue's types --------------------------------------------------

#[derive(DdsType, Debug, Clone, Copy, PartialEq, Eq)]
#[dds(
    name = "interoperability::test::MyUnionDiscriminator",
    extensibility = "final"
)]
enum MyUnionDiscriminator {
    #[dds(name = "MY_UNION_DISCRIMINATOR_A")]
    A = 0,
    #[dds(name = "MY_UNION_DISCRIMINATOR_B")]
    B = 1,
    #[dds(name = "MY_UNION_DISCRIMINATOR_C")]
    C = 2,
}

/// The union as the issue's Rust code declares it: `A(u8)` is `uint8 a;`,
/// as the IDL of the issue declares it.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(
    name = "interoperability::test::MyUnion",
    extensibility = "final",
    nested,
    discriminator = "MyUnionDiscriminator"
)]
enum MyUnion {
    #[dds(case = MyUnionDiscriminator::A, name = "a")]
    A(u8),
    #[dds(case = MyUnionDiscriminator::B, name = "b")]
    B(u16),
    #[dds(case = MyUnionDiscriminator::C, name = "c")]
    C(u32),
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "interoperability::test::MyStruct", extensibility = "final")]
struct MyStruct {
    my_union: MyUnion,
}

/// The union with `idl = "uint8"` written on the branch: what `A(u8)` is
/// unsaid.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(
    name = "interoperability::test::MyUnion",
    extensibility = "final",
    nested,
    discriminator = "MyUnionDiscriminator"
)]
enum MyUnionSaid {
    #[dds(case = MyUnionDiscriminator::A, name = "a", idl = "uint8")]
    A(u8),
    #[dds(case = MyUnionDiscriminator::B, name = "b")]
    B(u16),
    #[dds(case = MyUnionDiscriminator::C, name = "c")]
    C(u32),
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "interoperability::test::MyStruct", extensibility = "final")]
struct MyStructSaid {
    my_union: MyUnionSaid,
}

/// The union with `octet a;`: `A(u8)` with `#[dds(idl = "octet")]`, what
/// the issue's `A(u8)` was before projector #14231.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(
    name = "interoperability::test::MyUnion",
    extensibility = "final",
    nested,
    discriminator = "MyUnionDiscriminator"
)]
enum MyUnionOctet {
    #[dds(case = MyUnionDiscriminator::A, name = "a", idl = "octet")]
    A(u8),
    #[dds(case = MyUnionDiscriminator::B, name = "b")]
    B(u16),
    #[dds(case = MyUnionDiscriminator::C, name = "c")]
    C(u32),
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "interoperability::test::MyStruct", extensibility = "final")]
struct MyStructOctet {
    my_union: MyUnionOctet,
}

// --- a union with two structure branches ---------------------------------

#[derive(DdsType, Debug, Clone, Copy, PartialEq, Eq)]
#[dds(name = "interoperability::test::BranchKind", extensibility = "final")]
enum BranchKind {
    #[dds(name = "BRANCH_KIND_A")]
    A,
    #[dds(name = "BRANCH_KIND_B")]
    B,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(
    name = "interoperability::test::BranchA",
    extensibility = "final",
    nested
)]
struct BranchA {
    count: i32,
    ratio: f64,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(
    name = "interoperability::test::BranchB",
    extensibility = "final",
    nested
)]
struct BranchB {
    name: String,
    flag: bool,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(
    name = "interoperability::test::Header",
    extensibility = "final",
    nested
)]
struct Header {
    serial: u32,
    stamp: i64,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(
    name = "interoperability::test::TwoStructs",
    extensibility = "final",
    nested,
    discriminator = "BranchKind"
)]
enum TwoStructs {
    #[dds(case = BranchKind::A, name = "a")]
    A(BranchA),
    #[dds(case = BranchKind::B, name = "b")]
    B(BranchB),
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "interoperability::test::WithUnion", extensibility = "final")]
struct WithUnion {
    header: Header,
    body: TwoStructs,
}

// --- two corpus cases whose identifiers depend on the form -----------------

/// `tests/interop-corpus/annotation-key-single`: `@final struct Sample {
/// @key long id; long payload; };`.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "Sample", extensibility = "final")]
struct KeySingle {
    #[dds(key)]
    id: i32,
    payload: i32,
}

/// `tests/interop-corpus/annotation-hashid-named`: `@mutable struct Sample
/// { @hashid("alpha") long renamed; @hashid long beta; long plain; };`.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "Sample", extensibility = "mutable")]
struct HashIdNamed {
    #[dds(hashid = "alpha")]
    renamed: i32,
    #[dds(hashid)]
    beta: i32,
    plain: i32,
}

// --- the references ------------------------------------------------------

fn repository() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn case_dir(case: &str) -> PathBuf {
    repository()
        .join("tools/interop-live-peers/cases")
        .join(case)
}

fn unhex(text: &str) -> Vec<u8> {
    assert!(text.len().is_multiple_of(2), "hex of odd length");
    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&text[at..at + 2], 16).expect("hex"))
        .collect()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn hash14(text: &str) -> [u8; 14] {
    unhex(text).try_into().expect("14 octets")
}

/// What `idlc` wrote for one case.
#[derive(Default)]
struct Idlc {
    information: Vec<u8>,
    topic_minimal: Option<[u8; 14]>,
    topic_complete: Option<[u8; 14]>,
    minimal: BTreeMap<[u8; 14], Vec<u8>>,
    complete: BTreeMap<[u8; 14], Vec<u8>>,
}

fn idlc(case: &str) -> Idlc {
    let path = case_dir(case).join("idlc-11.1.0-type-objects.tsv");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let mut out = Idlc::default();
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 4, "{case}: {line}");
        let (equivalence, role, hash, octets) = (fields[0], fields[1], fields[2], fields[3]);
        if equivalence == "typeinformation" {
            out.information = unhex(octets);
            continue;
        }
        let hash = hash14(hash);
        let octets = unhex(octets);
        assert_eq!(hash_bytes(&octets).0, hash, "{case}: MD5 of the octets");
        let (map, topic) = match equivalence {
            "minimal" => (&mut out.minimal, &mut out.topic_minimal),
            "complete" => (&mut out.complete, &mut out.topic_complete),
            other => panic!("{case}: equivalence {other}"),
        };
        if role == "topic" {
            assert!(topic.replace(hash).is_none(), "{case}: two topic rows");
        }
        map.insert(hash, octets);
    }
    assert!(
        !out.information.is_empty(),
        "{case}: no TypeInformation row"
    );
    out
}

/// The form a participant takes from `wire.codec_dialect: cyclone` and
/// nothing else (`ZERODDS_CODEC_DIALECT=cyclone`).
fn cyclone_form() -> TypeObjectForm {
    let command_line = zerodds_config::CommandLine::default();
    let source = ConfigSource::from_command_line_with_env(&command_line, |name| {
        (name == "ZERODDS_CODEC_DIALECT").then(|| String::from("cyclone"))
    })
    .expect("a configuration source");
    RuntimeConfig::from_source(&source)
        .expect("valid settings")
        .type_object_form()
}

/// The TypeObjects and the TypeInformation a participant in `form` holds
/// for a topic type whose COMPLETE object is `topic` and whose dependencies
/// are `dependencies`: the registry it registers them in, with the MINIMAL
/// objects projected as the runtime projects them.
struct Ours {
    topic_complete: [u8; 14],
    topic_minimal: [u8; 14],
    minimal: BTreeMap<[u8; 14], Vec<u8>>,
    complete: BTreeMap<[u8; 14], Vec<u8>>,
    information: TypeInformation,
}

fn ours(
    topic: &CompleteTypeObject,
    dependencies: &[CompleteTypeObject],
    form: TypeObjectForm,
) -> Ours {
    let mut registry = TypeRegistry::new();
    registry.set_minimal_type_flags_kept(form.minimal_type_flags_kept);
    let mut complete = BTreeMap::new();
    for object in std::iter::once(topic).chain(dependencies) {
        let hash = compute_complete_hash(object).expect("a COMPLETE hash");
        complete.insert(
            hash.0,
            complete_hash_input(object).expect("COMPLETE octets"),
        );
        registry.insert_complete(hash, object.clone());
    }
    registry.project_completes_to_minimal();
    let mut minimal = BTreeMap::new();
    for hash in complete.keys() {
        let hash = zerodds_types::EquivalenceHash(*hash);
        let projected = registry
            .minimal_hash_of_complete(&hash)
            .expect("the COMPLETE object projects");
        let object = registry.get_minimal(&projected).expect("the projection");
        minimal.insert(
            projected.0,
            minimal_hash_input_with(object, false).expect("MINIMAL octets"),
        );
    }
    let topic_hash = compute_complete_hash(topic).expect("a COMPLETE hash");
    let topic_minimal = registry
        .minimal_hash_of_complete(&topic_hash)
        .expect("the topic type projects");
    let information = TypeInformation::from_registry(topic, &registry).expect("a TypeInformation");
    Ours {
        topic_complete: topic_hash.0,
        topic_minimal: topic_minimal.0,
        minimal,
        complete,
        information,
    }
}

/// The dependencies of a TypeInformation side by identifier, with sizes:
/// the order is the announcer's and no part of the type.
fn sorted_side(side: &zerodds_types::TypeIdentifierWithDependencies) -> (String, i32, Vec<String>) {
    let mut dependencies: Vec<String> = side
        .dependent_typeids
        .iter()
        .map(|d| format!("{:?}/{}", d.type_id, d.typeobject_serialized_size))
        .collect();
    dependencies.sort();
    (
        format!(
            "{:?}/{}",
            side.typeid_with_size.type_id, side.typeid_with_size.typeobject_serialized_size
        ),
        side.dependent_typeid_count,
        dependencies,
    )
}

/// Every identifier, object and the TypeInformation of `ours` against
/// `idlc`'s, as a list of what differs.
fn differences(case: &str, ours: &Ours, theirs: &Idlc) -> Vec<String> {
    let mut out = Vec::new();
    if Some(ours.topic_complete) != theirs.topic_complete {
        out.push(format!(
            "{case}: COMPLETE identifier ours {}, idlc's {:?}",
            hex(&ours.topic_complete),
            theirs.topic_complete.map(|h| hex(&h))
        ));
    }
    if Some(ours.topic_minimal) != theirs.topic_minimal {
        out.push(format!(
            "{case}: MINIMAL identifier ours {}, idlc's {:?}",
            hex(&ours.topic_minimal),
            theirs.topic_minimal.map(|h| hex(&h))
        ));
    }
    for (kind, mine, idlcs) in [
        ("MINIMAL", &ours.minimal, &theirs.minimal),
        ("COMPLETE", &ours.complete, &theirs.complete),
    ] {
        for (hash, octets) in idlcs {
            match mine.get(hash) {
                Some(same) if same == octets => {}
                Some(other) => out.push(format!(
                    "{case}: {kind} {}: ours {}, idlc's {}",
                    hex(hash),
                    hex(other),
                    hex(octets)
                )),
                None => out.push(format!(
                    "{case}: {kind} {}: idlc's object {} is none of ours ({})",
                    hex(hash),
                    hex(octets),
                    mine.keys().map(|h| hex(h)).collect::<Vec<_>>().join(", ")
                )),
            }
        }
        if mine.len() != idlcs.len() {
            out.push(format!(
                "{case}: {} {kind} objects here, {} from idlc",
                mine.len(),
                idlcs.len()
            ));
        }
    }
    let information =
        TypeInformation::from_bytes_le(&theirs.information).expect("idlc's TypeInformation reads");
    for (side, mine, idlcs) in [
        ("minimal", &ours.information.minimal, &information.minimal),
        (
            "complete",
            &ours.information.complete,
            &information.complete,
        ),
    ] {
        if sorted_side(mine) != sorted_side(idlcs) {
            out.push(format!(
                "{case}: TypeInformation, {side}: ours {:?}, idlc's {:?}",
                sorted_side(mine),
                sorted_side(idlcs)
            ));
        }
    }
    out
}

fn completes(objects: Vec<TypeObject>) -> Vec<CompleteTypeObject> {
    objects
        .into_iter()
        .map(|object| match object {
            TypeObject::Complete(object) => object,
            other => panic!("a dependency that is not COMPLETE: {other:?}"),
        })
        .collect()
}

/// The identity of a derived type in `form`, as a participant in that form
/// takes it (`DdsType::type_object_in`, `type_object_dependencies_in`).
fn derived<T: DcpsType>(form: TypeObjectForm) -> Ours {
    let Some(TypeObject::Complete(topic)) = T::type_object_in(form) else {
        panic!("{}: no COMPLETE TypeObject", T::type_name());
    };
    let dependencies = completes(T::type_object_dependencies_in(form));
    let out = ours(&topic, &dependencies, form);
    assert_eq!(
        T::type_identifier_in(form),
        TypeIdentifier::EquivalenceHashComplete(zerodds_types::EquivalenceHash(out.topic_complete)),
        "{}: type_identifier_in names the object type_object_in hands out",
        T::type_name()
    );
    out
}

/// The type `name` of `idl`, read as `zerodds-idlc` reads a file.
fn from_idl(case: &str, form: TypeObjectForm) -> Ours {
    let dir = case_dir(case);
    let idl = std::fs::read_to_string(dir.join("type.idl")).expect("type.idl");
    let name = std::fs::read_to_string(dir.join("type")).expect("type");
    let name = name.trim();
    let composed = zerodds_idl_compose::compose_source(
        "type.idl",
        &idl,
        &zerodds_idl_compose::PathLoader::bare(),
    );
    assert!(!composed.failed(), "{case}: {:?}", composed.diagnostics);
    let ast = composed.ast;
    let (root, _) = ast
        .types()
        .find(|(id, node)| {
            !node.name.is_empty()
                && ast
                    .scoped_name_of(zerodds_ast::AnyId::Type(*id, node.node_id))
                    .is_some_and(|scoped| {
                        let text = scoped.to_string();
                        text.strip_prefix("::").unwrap_or(&text) == name
                    })
        })
        .unwrap_or_else(|| panic!("{case}: no type {name}"));
    let topic = zerodds_types::from_ast::complete_type_object_in(&ast, root, form)
        .unwrap_or_else(|error| panic!("{case}: {error}"));
    let dependencies = zerodds_types::from_ast::dependency_type_objects_in(&ast, root, form)
        .unwrap_or_else(|error| panic!("{case}: {error}"));
    ours(&topic, &dependencies, form)
}

const CASES: [&str; 3] = [
    "gh88-union-enum",
    "gh88-union-enum-octet",
    "gh88-union-struct-branches",
];

// --- the tests -----------------------------------------------------------

/// The IDL of each case, under the form `wire.codec_dialect: cyclone`
/// names, has `idlc` 11.1.0's identifiers, objects and TypeInformation.
#[test]
fn gh88_the_idl_of_each_case_has_idlcs_type_objects_under_the_cyclone_dialect() {
    let form = cyclone_form();
    let mut moved = Vec::new();
    for case in CASES {
        moved.extend(differences(case, &from_idl(case, form), &idlc(case)));
    }
    assert!(moved.is_empty(), "{}", moved.join("\n"));
}

/// K9: the derived types of each case, in the form of a participant under
/// `wire.codec_dialect: cyclone`, have `idlc` 11.1.0's identifiers,
/// objects and TypeInformation, as the IDL of the case has.
#[test]
fn gh88_the_derived_types_have_idlcs_type_objects_under_the_cyclone_dialect() {
    let form = cyclone_form();
    let mut moved = Vec::new();
    moved.extend(differences(
        "gh88-union-enum",
        &derived::<MyStruct>(form),
        &idlc("gh88-union-enum"),
    ));
    moved.extend(differences(
        "gh88-union-enum-octet",
        &derived::<MyStructOctet>(form),
        &idlc("gh88-union-enum-octet"),
    ));
    moved.extend(differences(
        "gh88-union-struct-branches",
        &derived::<WithUnion>(form),
        &idlc("gh88-union-struct-branches"),
    ));
    assert!(moved.is_empty(), "{}", moved.join("\n"));
}

/// Projector #14231: the issue's Rust types as written (`A(u8)`) are its
/// IDL (`uint8 a;`), both identifiers `idlc`'s; `idl = "uint8"` on the
/// branch says the same and changes nothing. With `idl = "octet"` they
/// declare `octet a;`: `TK_BYTE` and `TK_UINT8` are distinct types
/// (DDS-XTypes 1.3 §7.3.4.6.1), so both identifiers of the union and of
/// the topic type then differ from `idlc`'s for the issue's IDL, under
/// every form. The octets of a sample are the same either way.
#[test]
fn gh88_the_issues_rust_types_are_its_idl_and_octet_is_said() {
    let form = cyclone_form();
    let idl = idlc("gh88-union-enum");
    let issue = derived::<MyStruct>(form);
    assert_eq!(Some(issue.topic_minimal), idl.topic_minimal);
    assert_eq!(Some(issue.topic_complete), idl.topic_complete);
    let said = derived::<MyStructSaid>(form);
    assert_eq!(said.topic_minimal, issue.topic_minimal);
    assert_eq!(said.topic_complete, issue.topic_complete);
    assert_eq!(said.complete, issue.complete);
    let octet = derived::<MyStructOctet>(form);
    assert_ne!(Some(octet.topic_minimal), idl.topic_minimal);
    assert_ne!(Some(octet.topic_complete), idl.topic_complete);
    let issue_text = zerodds_codec::idl::<MyStruct>().expect("IDL");
    assert!(issue_text.contains("uint8 a;"), "{issue_text}");
    assert_eq!(
        zerodds_codec::idl::<MyStructSaid>().expect("IDL"),
        issue_text
    );
    let text = zerodds_codec::idl::<MyStructOctet>().expect("IDL");
    assert!(text.contains("octet a;"), "{text}");
    // The enumeration and the discriminator are the same either way.
    let enumeration = idl
        .complete
        .keys()
        .find(|hash| octet.complete.contains_key(*hash));
    assert!(
        enumeration.is_some(),
        "the enumeration's COMPLETE object is idlc's in both"
    );
    for encapsulation in zerodds_codec::Encapsulation::ALL {
        let mut uint8 = Vec::new();
        zerodds_codec::encode(
            &MyStruct {
                my_union: MyUnion::A(0xa5),
            },
            encapsulation,
            &mut uint8,
        )
        .expect("uint8 a");
        let mut octets = Vec::new();
        zerodds_codec::encode(
            &MyStructOctet {
                my_union: MyUnionOctet::A(0xa5),
            },
            encapsulation,
            &mut octets,
        )
        .expect("octet a");
        assert_eq!(uint8, octets, "{encapsulation:?}");
    }
}

/// The issue's type has no `@key`, no `@hashid` and no recursion: its
/// COMPLETE objects are the same in the specification's form and in
/// Cyclone's. The MINIMAL identifiers differ by `IS_NESTED` of the union,
/// which the specification's `TypeFlagMinimalMask` takes out; the issue's
/// `set_minimal_type_flags_kept(true)` kept it. The form was not what
/// parted the issue's writer from Cyclone; the `octet` that
/// `derive(DdsType)` made of its `u8` before projector #14231 was.
#[test]
fn gh88_for_the_issues_type_the_forms_part_in_is_nested_alone() {
    let cyclone = derived::<MyStruct>(cyclone_form());
    let specification = derived::<MyStruct>(TypeObjectForm::default());
    assert_eq!(cyclone.complete, specification.complete);
    assert_eq!(cyclone.topic_complete, specification.topic_complete);
    assert_ne!(cyclone.topic_minimal, specification.topic_minimal);
    let kept = derived::<MyStruct>(TypeObjectForm::default().with_minimal_type_flags_kept(true));
    assert_eq!(kept.topic_minimal, cyclone.topic_minimal);
    assert_eq!(
        <MyStruct as DcpsType>::type_identifier_in(TypeObjectForm::default()),
        <MyStruct as DcpsType>::type_identifier(),
        "the form-free identity is the specification's"
    );
}

/// The rows of `tests/interop-corpus/cyclone-type-objects.tsv` (`idlc`
/// 11.1.0) of one corpus case: the topic type's COMPLETE octets and its
/// MINIMAL identifier.
fn corpus(case: &str) -> ([u8; 14], [u8; 14], Vec<u8>) {
    let path = repository().join("tests/interop-corpus/cyclone-type-objects.tsv");
    let text = std::fs::read_to_string(&path).expect("cyclone-type-objects.tsv");
    let mut minimal = None;
    let mut complete = None;
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() != 6 || fields[0] != case || fields[2] != "topic" {
            continue;
        }
        match fields[1] {
            "minimal" => minimal = Some(hash14(fields[3])),
            "complete" => complete = Some((hash14(fields[3]), unhex(fields[5]))),
            _ => {}
        }
    }
    let (hash, octets) = complete.unwrap_or_else(|| panic!("{case}: no COMPLETE row"));
    (
        minimal.unwrap_or_else(|| panic!("{case}: no MINIMAL row")),
        hash,
        octets,
    )
}

/// K9, the form of a derived type follows the participant: a `@key`
/// member and `@hashid` members, whose objects Cyclone's `idlc` forms
/// otherwise than the specification (a key member without its own
/// `@must_understand` at `0x21`, `hash_id` the argument as written), are
/// `idlc`'s under `wire.codec_dialect: cyclone` and the specification's
/// under the default.
#[test]
fn k9_a_derived_type_takes_the_participants_form_of_key_and_hashid_members() {
    let form = cyclone_form();
    for (case, cyclone, specification) in [
        (
            "annotation-key-single",
            derived::<KeySingle>(form),
            derived::<KeySingle>(TypeObjectForm::default()),
        ),
        (
            "annotation-hashid-named",
            derived::<HashIdNamed>(form),
            derived::<HashIdNamed>(TypeObjectForm::default()),
        ),
    ] {
        let (minimal, complete, octets) = corpus(case);
        assert_eq!(cyclone.topic_minimal, minimal, "{case}: MINIMAL");
        assert_eq!(cyclone.topic_complete, complete, "{case}: COMPLETE");
        assert_eq!(
            cyclone.complete.get(&complete),
            Some(&octets),
            "{case}: COMPLETE octets"
        );
        assert_ne!(
            specification.topic_complete, complete,
            "{case}: the specification's form parts from idlc's"
        );
    }
}

/// Projector #14231: a `u8` is `uint8` unsaid, as a field, as the element
/// of a `Vec` and of an array, as a `&[u8]` and as an `Option`; `idl =
/// "octet"` reaches the element of a sequence and of an array and the
/// value of an `Option`; `idl = "uint8"` changes nothing; a `WireRepr`
/// type is the IDL type its `idl` names; a member that says either and
/// holds no `u8` has no model.
#[test]
fn gh88_a_u8_is_uint8_and_idl_octet_says_octet() {
    /// `#[wire(idl = "octet")]`: a `u8` that is IDL `octet`.
    #[derive(zerodds_codec::WireRepr, Debug, Clone, Copy, PartialEq)]
    #[wire(idl = "octet")]
    struct Flags(u8);

    impl From<Flags> for u8 {
        fn from(flags: Flags) -> Self {
            flags.0
        }
    }

    impl From<u8> for Flags {
        fn from(bits: u8) -> Self {
            Self(bits)
        }
    }

    /// `#[wire(idl = "uint8")]`.
    #[derive(zerodds_codec::WireRepr, Debug, Clone, Copy, PartialEq)]
    #[wire(idl = "uint8")]
    struct Level(u8);

    impl From<Level> for u8 {
        fn from(level: Level) -> Self {
            level.0
        }
    }

    impl From<u8> for Level {
        fn from(value: u8) -> Self {
            Self(value)
        }
    }

    #[derive(DdsType, Debug, Clone, PartialEq)]
    #[dds(name = "gh88::Octets", extensibility = "appendable")]
    struct Octets {
        one: u8,
        #[dds(idl = "uint8")]
        said: u8,
        #[dds(idl = "octet")]
        plain: u8,
        #[dds(idl = "octet", bound = 8)]
        some: Vec<u8>,
        #[dds(idl = "octet")]
        four: [u8; 4],
        other: Vec<u8>,
        two: [u8; 2],
        #[dds(idl = "octet")]
        maybe: Option<u8>,
        perhaps: Option<u8>,
        flags: Flags,
        level: Level,
    }
    let text = zerodds_codec::idl::<Octets>().expect("IDL");
    for declared in [
        "uint8 one;",
        "uint8 said;",
        "octet plain;",
        "sequence<octet, 8> some;",
        "octet four[4];",
        "sequence<uint8> other;",
        "uint8 two[2];",
        "@optional octet maybe;",
        "@optional uint8 perhaps;",
        "octet flags;",
        "uint8 level;",
    ] {
        assert!(text.contains(declared), "{declared} in {text}");
    }
    let value = Octets {
        one: 1,
        said: 2,
        plain: 3,
        some: vec![4, 5],
        four: [6, 7, 8, 9],
        other: vec![10],
        two: [11, 12],
        maybe: Some(13),
        perhaps: None,
        flags: Flags(14),
        level: Level(15),
    };
    for encapsulation in zerodds_codec::Encapsulation::ALL {
        let mut bytes = Vec::new();
        zerodds_codec::encode(&value, encapsulation, &mut bytes)
            .expect("uint8 and octet members encode from a u8");
        let back: Octets =
            zerodds_codec::decode(&bytes, encapsulation).expect("and decode into one");
        assert_eq!(back, value, "{encapsulation:?}");
    }

    /// A borrowed sequence: `sequence<uint8>`, or `sequence<octet>` said.
    #[derive(DdsType, Debug, Clone, PartialEq)]
    #[dds(name = "gh88::Lent", extensibility = "final")]
    struct Lent<'a> {
        data: &'a [u8],
        #[dds(idl = "octet")]
        blob: std::borrow::Cow<'a, [u8]>,
    }
    let text = zerodds_codec::idl::<Lent<'static>>().expect("IDL");
    for declared in ["sequence<uint8> data;", "sequence<octet> blob;"] {
        assert!(text.contains(declared), "{declared} in {text}");
    }

    #[derive(DdsType, Debug, Clone, PartialEq)]
    #[dds(name = "gh88::NoU8", extensibility = "final")]
    struct NoU8 {
        #[dds(idl = "uint8")]
        wide: u32,
    }
    let error = zerodds_codec::idl::<NoU8>().expect_err("no u8 to be uint8");
    assert!(error.to_string().contains("`idl = \"uint8\"`"), "{error}");

    #[derive(DdsType, Debug, Clone, PartialEq)]
    #[dds(name = "gh88::NoU8Octet", extensibility = "final")]
    struct NoU8Octet {
        #[dds(idl = "octet")]
        shorts: Vec<u16>,
    }
    let error = zerodds_codec::idl::<NoU8Octet>().expect_err("no u8 to be octet");
    assert!(error.to_string().contains("`idl = \"octet\"`"), "{error}");
}

/// K9 through the DCPS API: a participant created with
/// `wire.codec_dialect: cyclone` and nothing set on it afterwards announces
/// the derived topic type of the issue with `idlc`'s TypeInformation, as a
/// second participant receives it in SEDP.
///
/// Linux-only: macOS multicast loopback is unreliable for SPDP.
#[cfg(target_os = "linux")]
#[test]
fn gh88_a_participant_under_the_cyclone_dialect_announces_idlcs_type_information() {
    use std::time::{Duration, Instant};
    use zerodds_dcps::{
        DATAWRITER_QOS_USE_TOPIC_QOS, DomainParticipantFactory, DomainParticipantQos,
        PUBLISHER_QOS_DEFAULT, TopicQos,
    };

    let lease = zerodds_test_domains::lease_domain();
    let command_line = zerodds_config::CommandLine::default();
    let source = ConfigSource::from_command_line_with_env(&command_line, |name| {
        (name == "ZERODDS_CODEC_DIALECT").then(|| String::from("cyclone"))
    })
    .expect("a configuration source");
    let config = RuntimeConfig::from_source(&source).expect("valid settings");
    let writer_side = DomainParticipantFactory::instance()
        .create_participant_with_config(lease.id(), DomainParticipantQos::default(), config)
        .expect("participant under cyclone");
    let reader_side = DomainParticipantFactory::instance()
        .create_participant(lease.id(), DomainParticipantQos::default())
        .expect("participant");
    assert_eq!(writer_side.type_object_form(), cyclone_form());
    let topic = writer_side
        .create_topic::<MyStruct>("interoperability.test.MyStruct", TopicQos::default())
        .expect("topic");
    let _writer = writer_side
        .create_publisher(PUBLISHER_QOS_DEFAULT)
        .create_datawriter(&topic, DATAWRITER_QOS_USE_TOPIC_QOS)
        .expect("writer");
    let prefix = writer_side.runtime().expect("a runtime").guid_prefix;
    let runtime = reader_side.runtime().expect("a runtime");
    let deadline = Instant::now() + Duration::from_secs(20);
    let announced = loop {
        let found = runtime
            .sedp
            .lock()
            .expect("sedp")
            .cache()
            .publications_for(prefix)
            .filter(|p| p.data.topic_name == "interoperability.test.MyStruct")
            .find_map(|p| p.data.type_information.clone());
        if let Some(found) = found {
            break found;
        }
        assert!(
            Instant::now() < deadline,
            "no PID_TYPE_INFORMATION from the writer"
        );
        std::thread::sleep(Duration::from_millis(20));
    };
    let ours = TypeInformation::from_bytes_le(&announced).expect("our TypeInformation reads");
    let theirs = TypeInformation::from_bytes_le(&idlc("gh88-union-enum").information)
        .expect("idlc's TypeInformation reads");
    assert_eq!(sorted_side(&ours.minimal), sorted_side(&theirs.minimal));
    assert_eq!(sorted_side(&ours.complete), sorted_side(&theirs.complete));
}
