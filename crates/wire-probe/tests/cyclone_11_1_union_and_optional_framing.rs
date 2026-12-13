// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! **The three Cyclone DDS 11.1.0 departures #12889 left unreproduced,
//! each held to its cause** (projector arc 31, #12915; arc 32, #12985).
//!
//! `interop-results --dialects` found eight recorded Cyclone 11.1.0 rows
//! no value of the axes wrote (projector #12887). The causes, read from
//! `src/core/cdr/src/dds_cdrstream_write.part.h` at tag `11.1.0` and
//! measured against the rows of `tests/interop-corpus/expected-bytes.tsv`
//! (dialect `cyclone`, matrix column `cyclone-11.1`):
//!
//! | rows | cause in Cyclone | here |
//! |---|---|---|
//! | `annotation-must-understand-unannotated` XCDR1 | `dds_stream_write_adrBO` closes a final `@optional` parameter with no alignment after it (11.0.1 the same, line 738) | `PlCdr1HeaderPolicy::AlwaysExtended` pads nothing after a value |
//! | `union-mutable`, `evolution-union-unselected` (both samples) XCDR2 | `dds_stream_write_xcdr2_mutable_union_memberBO` writes `LENGTH_CODE_NEXTINT` for every member of a `@mutable` union | `MutableUnionFraming::NextIntMembers` |
//! | `evolution-union-unselected` XCDR1 | `dds_stream_write_mutable_uniBO` closes a union member's parameter with `dds_stream_write_xcdr1_paramheader_closeBO`, as `dds_stream_write_adrBO` closes an `@optional` member's; a struct member's is aligned to four first (`dds_stream_write_xcdr1_pl_memberBO`) | `MutableUnionFraming::NextIntMembers` gives the union's members the `@optional` role (`MutableUnionFraming::member_role`) |
//!
//! Each test asks the setting and not only the dialect, so that a dialect
//! that reaches the rows by another route does not pass for the cause.
#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use std::path::PathBuf;

use serde_json::Value;
use zerodds_ast_core::ScopedName;
use zerodds_ast_layout::{
    DepCollector, Dialect, Encoding, Endianness, LayoutKey, MemberHeader, MutableUnionFraming,
    PidRole, PlCdr1HeaderPolicy, Purpose,
};
use zerodds_wire_probe::canonical::{canonicalise, text};
use zerodds_wire_probe::decode::decode;
use zerodds_wire_probe::encode::{encode, hex, model_from_idl_in_dialect};
use zerodds_wire_probe::value::ProbeRequest;

fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}

/// The octets `expected-bytes.tsv` holds for the dialect `cyclone`.
fn cyclone_row(case: &str, sample: &str, encoding: &str, endian: &str) -> Vec<u8> {
    let path = repository_root().join("tests/interop-corpus/expected-bytes.tsv");
    let table = std::fs::read_to_string(&path).expect("tests/interop-corpus/expected-bytes.tsv");
    let hex = table
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .find(|f| {
            f.len() == 6
                && f[0] == case
                && f[1] == sample
                && f[2] == encoding
                && f[3] == endian
                && f[4].split(',').any(|dialect| dialect == "cyclone")
        })
        .unwrap_or_else(|| panic!("{case}/{sample} {encoding} {endian}: no `cyclone` row"))[5]
        .to_string();
    (0..hex.len() / 2)
        .map(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).expect("hex"))
        .collect()
}

struct Model {
    ast: zerodds_ast::Ast,
    type_name: String,
    sample: Value,
}

fn model(case: &str, sample: &str) -> Model {
    let dir = repository_root().join("tests/interop-corpus").join(case);
    let own = dir.join(format!("{sample}.idl"));
    let idl = if own.is_file() {
        own
    } else {
        dir.join("type.idl")
    };
    let source = std::fs::read_to_string(&idl).expect("the IDL");
    let type_name = std::fs::read_to_string(dir.join("type"))
        .expect("the type")
        .trim()
        .to_string();
    let values: Value = serde_json::from_str(
        &std::fs::read_to_string(dir.join(format!("{sample}.json"))).expect("the sample"),
    )
    .expect("the sample as JSON");
    let ast = model_from_idl_in_dialect(&source, &idl.display().to_string(), Dialect::Cyclone)
        .expect("the model");
    let root = ast
        .find_by_scoped_name(&ScopedName::absolute(vec![type_name.clone()]))
        .ok()
        .and_then(zerodds_ast::AnyId::as_type)
        .expect("the case's type");
    let sample = canonicalise(&ast, root, &values, &type_name).expect("canonical form");
    Model {
        ast,
        type_name,
        sample,
    }
}

fn request(model: &Model, encoding: &str, endian: &str) -> ProbeRequest {
    ProbeRequest::in_dialect(
        &model.type_name,
        if encoding == "xcdr1" {
            Encoding::PlainCdr1
        } else {
            Encoding::PlainCdr2
        },
        if endian == "be" {
            Endianness::Big
        } else {
            Endianness::Little
        },
        Dialect::Cyclone,
    )
}

const ORDERS: [&str; 2] = ["le", "be"];

/// Under XCDR2 a `@mutable` union's discriminator and branch take LC4
/// with a NEXTINT under `--dialect cyclone`, and the setting is what does
/// it: the same dialect with the clause's union framing writes the
/// compact codes and misses all six rows.
#[test]
fn xtypes_7_4_3_4_2_cyclone_11_1_frames_every_mutable_union_member_with_a_nextint() {
    assert_eq!(
        Dialect::Cyclone.union_framing(),
        MutableUnionFraming::NextIntMembers
    );
    let mut compared = 0;
    for (case, sample) in [
        ("union-mutable", "values"),
        ("evolution-union-unselected", "values"),
        ("evolution-union-unselected", "old"),
    ] {
        let model = model(case, sample);
        for endian in ORDERS {
            let theirs = cyclone_row(case, sample, "xcdr2", endian);
            let mut asked = request(&model, "xcdr2", endian);
            let ours = encode(&model.ast, &asked, &model.sample).expect("written");
            assert_eq!(
                hex(&ours),
                hex(&theirs),
                "{case}/{sample} xcdr2 {endian}: --dialect cyclone"
            );
            asked.union_framing = MutableUnionFraming::Specification;
            let compact = encode(&model.ast, &asked, &model.sample).expect("written");
            assert_ne!(
                hex(&compact),
                hex(&theirs),
                "{case}/{sample} xcdr2 {endian}: the clause's framing reaches the row too, \
                 so the row does not pin the setting"
            );
            // Four octets per member: the discriminator's NEXTINT, and
            // the branch's where one is selected.
            let members = if sample == "old" { 1 } else { 2 };
            assert_eq!(ours.len(), compact.len() + 4 * members, "{case}/{sample}");
            compared += 1;
        }
    }
    assert_eq!(compared, 6);
}

/// Under XCDR1 the value changes the role a union member's parameter is
/// closed in and nothing else, so a member whose value fills four octets
/// declares the same length either way: `union-mutable`'s Cyclone rows
/// (a `long` discriminator, a `long` branch) are written the same under
/// both framings, and both are Cyclone's.
#[test]
fn xtypes_7_4_1_2_a_member_that_fills_four_octets_declares_the_same_length_in_either_role() {
    let model = model("union-mutable", "values");
    for endian in ORDERS {
        let theirs = cyclone_row("union-mutable", "values", "xcdr1", endian);
        let mut asked = request(&model, "xcdr1", endian);
        let ours = encode(&model.ast, &asked, &model.sample).expect("written");
        asked.union_framing = MutableUnionFraming::Specification;
        let clause = encode(&model.ast, &asked, &model.sample).expect("written");
        assert_eq!(hex(&ours), hex(&theirs), "union-mutable xcdr1 {endian}");
        assert_eq!(hex(&clause), hex(&theirs), "union-mutable xcdr1 {endian}");
    }
}

/// A final `@optional` parameter ends the sample where its value does:
/// Cyclone 11.1.0 writes 30 octets for
/// `annotation-must-understand-unannotated` under XCDR1, the string's
/// parameter declaring its own ten. RTI's framing pads to 32.
#[test]
fn xtypes_7_4_1_2_cyclone_pads_nothing_after_a_final_optional_parameter() {
    assert!(!PlCdr1HeaderPolicy::AlwaysExtended.pads_after_value());
    assert!(PlCdr1HeaderPolicy::ExtendedForConstructedInLargeSamples.pads_after_value());
    let model = model("annotation-must-understand-unannotated", "values");
    for endian in ORDERS {
        let theirs = cyclone_row(
            "annotation-must-understand-unannotated",
            "values",
            "xcdr1",
            endian,
        );
        assert_eq!(theirs.len(), 30, "the recorded row");
        let ours =
            encode(&model.ast, &request(&model, "xcdr1", endian), &model.sample).expect("written");
        assert_eq!(hex(&ours), hex(&theirs), "xcdr1 {endian}");
    }
}

/// Every row above reads back as the sample under `--dialect cyclone`.
/// The final `@optional` row is the one a reader that aligned after the
/// parameter refused: it read two octets past the end. The XCDR1 rows of
/// `evolution-union-unselected` are the ones a reader checking the
/// branch's length in a structure's member's role refused.
#[test]
fn xtypes_7_4_1_2_cyclones_octets_read_back_under_its_dialect() {
    let mut read = 0;
    for (case, sample, encoding) in [
        ("annotation-must-understand-unannotated", "values", "xcdr1"),
        ("union-mutable", "values", "xcdr1"),
        ("union-mutable", "values", "xcdr2"),
        ("evolution-union-unselected", "values", "xcdr1"),
        ("evolution-union-unselected", "old", "xcdr1"),
        ("evolution-union-unselected", "values", "xcdr2"),
        ("evolution-union-unselected", "old", "xcdr2"),
    ] {
        let model = model(case, sample);
        for endian in ORDERS {
            let theirs = cyclone_row(case, sample, encoding, endian);
            let back = decode(&model.ast, &request(&model, encoding, endian), &theirs)
                .unwrap_or_else(|error| panic!("{case}/{sample} {encoding} {endian}: {error}"));
            assert_eq!(
                text(&back),
                text(&model.sample),
                "{case}/{sample} {encoding} {endian}"
            );
            read += 1;
        }
    }
    assert_eq!(read, 14);
}

/// Under XCDR1 Cyclone 11.1.0 declares the `short` branch of
/// `evolution-union-unselected` as two octets, the length of an
/// `@optional` member's parameter, and `--dialect cyclone` writes the
/// row. The setting is what does it: the same dialect with the clause's
/// union framing closes the branch as a structure's member and declares
/// four, one octet apart from the row and nothing else (projector
/// #12915, #12985). The `old` sample selects no branch and its
/// discriminator is a `long`, so both framings write its row.
#[test]
fn xtypes_7_4_1_2_cyclone_11_1_closes_a_union_member_in_the_optional_role() {
    assert_eq!(
        MutableUnionFraming::NextIntMembers.member_role(),
        Some(PidRole::Optional)
    );
    assert_eq!(MutableUnionFraming::Specification.member_role(), None);
    assert_eq!(MutableUnionFraming::BranchesFromZero.member_role(), None);
    // The role reaches the length only where the two roles answer
    // differently, which is Cyclone's own header policy.
    assert!(PlCdr1HeaderPolicy::AlwaysExtended.pads_declared_length());
    assert!(!PlCdr1HeaderPolicy::AlwaysExtended.pads_declared_optional_length());

    let values = model("evolution-union-unselected", "values");
    for endian in ORDERS {
        let theirs = cyclone_row("evolution-union-unselected", "values", "xcdr1", endian);
        let mut asked = request(&values, "xcdr1", endian);
        let ours = encode(&values.ast, &asked, &values.sample).expect("written");
        assert_eq!(
            hex(&ours),
            hex(&theirs),
            "values xcdr1 {endian}: --dialect cyclone"
        );

        asked.union_framing = MutableUnionFraming::Specification;
        let member = encode(&values.ast, &asked, &values.sample).expect("written");
        assert_eq!(member.len(), theirs.len(), "values xcdr1 {endian}");
        let differ: Vec<(usize, u8, u8)> = member
            .iter()
            .zip(&theirs)
            .enumerate()
            .filter(|(_, (a, b))| a != b)
            .map(|(i, (a, b))| (i, *a, *b))
            .collect();
        // The branch's parameter length: the second PID_EXTENDED header
        // starts at 16, its length word at 24.
        let at = if endian == "le" { 24 } else { 27 };
        assert_eq!(differ, vec![(at, 4, 2)], "values xcdr1 {endian}");

        // A reader in a structure's member's role refuses the length
        // Cyclone declared rather than reading on: the role is consulted
        // on the read side as well.
        let refused = decode(&values.ast, &asked, &theirs)
            .expect_err("the clause's union framing reads Cyclone's branch length");
        assert!(
            refused.to_string().contains("parameter length"),
            "values xcdr1 {endian}: {refused}"
        );
    }

    let old = model("evolution-union-unselected", "old");
    for endian in ORDERS {
        let theirs = cyclone_row("evolution-union-unselected", "old", "xcdr1", endian);
        let mut asked = request(&old, "xcdr1", endian);
        let ours = encode(&old.ast, &asked, &old.sample).expect("written");
        asked.union_framing = MutableUnionFraming::Specification;
        let member = encode(&old.ast, &asked, &old.sample).expect("written");
        assert_eq!(hex(&ours), hex(&theirs), "old xcdr1 {endian}");
        assert_eq!(hex(&member), hex(&theirs), "old xcdr1 {endian}");
    }
}

/// The plan carries the role, for the discriminator as well as the
/// branch, and only for a `@mutable` union's members.
///
/// Not a recorded row: no case of the corpus has a `@mutable` union
/// whose discriminator is narrower than four octets, so the
/// discriminator's half rests on `dds_stream_write_mutable_uniBO` at tag
/// `11.1.0`, which closes the discriminator's parameter and the branch's
/// with the same call (projector #12949). A structure's members beside
/// the union keep the structure's role, and under XCDR2 the headers are
/// EMHEADERs with no role at all.
#[test]
fn xtypes_7_4_1_2_the_plan_gives_the_union_members_their_role() {
    let source = "@mutable union Choice switch (short) { case 1: short a; default: long b; };\n\
                  @mutable struct Holder { short first; Choice picked; };";
    let ast = model_from_idl_in_dialect(source, "role.idl", Dialect::Cyclone).expect("the model");
    let find = |name: &str| {
        ast.find_by_scoped_name(&ScopedName::absolute(vec![name.to_string()]))
            .ok()
            .and_then(zerodds_ast::AnyId::as_type)
            .expect("the type")
    };
    let roles = |name: &str, dialect: Dialect, encoding: Encoding| -> Vec<Option<PidRole>> {
        let key = LayoutKey::in_dialect(dialect, encoding, Endianness::Little, Purpose::Data);
        let layout = zerodds_ast_layout::plan(&ast, find(name), key, &mut DepCollector::new())
            .expect("a plan");
        layout
            .discriminator
            .iter()
            .chain(layout.members.iter().map(|member| &member.header))
            .map(|header| match header {
                MemberHeader::PidCdr1 { role, .. } => Some(*role),
                _ => None,
            })
            .collect()
    };
    let optional = Some(PidRole::Optional);
    let member = Some(PidRole::Member);
    assert_eq!(
        roles("Choice", Dialect::Cyclone, Encoding::PlainCdr1),
        vec![optional, optional, optional]
    );
    assert_eq!(
        roles("Holder", Dialect::Cyclone, Encoding::PlainCdr1),
        vec![member, member]
    );
    for dialect in [
        Dialect::Specification,
        Dialect::Cyclone11_0,
        Dialect::Rti,
        Dialect::FastDds,
        Dialect::OpenDds,
    ] {
        assert_eq!(
            roles("Choice", dialect, Encoding::PlainCdr1),
            vec![member, member, member],
            "{}",
            dialect.as_str()
        );
    }
    assert_eq!(
        roles("Choice", Dialect::Cyclone, Encoding::PlainCdr2),
        vec![None, None, None]
    );

    // And the writer declares what the role says: the `short`
    // discriminator's parameter two octets under Cyclone's framing, four
    // under the clause's.
    let sample: Value = serde_json::json!({"_d": 1, "a": -3});
    let sample = canonicalise(&ast, find("Choice"), &sample, "Choice").expect("canonical form");
    let mut asked = ProbeRequest::in_dialect(
        "Choice",
        Encoding::PlainCdr1,
        Endianness::Little,
        Dialect::Cyclone,
    );
    let ours = encode(&ast, &asked, &sample).expect("written");
    asked.union_framing = MutableUnionFraming::Specification;
    let clause = encode(&ast, &asked, &sample).expect("written");
    // PID_EXTENDED, its 8, the member header, then the length word.
    assert_eq!(hex(&ours[8..12]), "02000000", "{}", hex(&ours));
    assert_eq!(hex(&clause[8..12]), "04000000", "{}", hex(&clause));
    assert_eq!(ours.len(), clause.len());
}
