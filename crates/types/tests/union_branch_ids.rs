// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! The member ids of a union's branches in its `TypeObject`s and in a
//! `@mutable` union's frame, in the specification's numbering (the
//! default) and in the dialects that number otherwise.
//!
//! XTypes 1.3 §7.2.2.4.4.3: "The discriminator member is always considered
//! to be the first member of a union"; §7.3.1.2.1.1 numbers the members of
//! an aggregated type from 0 and on by one, so the first branch is 1 (1.4
//! Beta 1 §7.2.3.2.4.3: the discriminator "has ID 0").
//!
//! | dialect | `@final`/`@appendable`, `TypeObject` | `@mutable`, `TypeObject` and frame | discriminator `M` |
//! |---|---|---|---|
//! | `specification` | from 1 | from 1, sentinel | set |
//! | `cyclone` (11.1.0) | from 1 | from 1, sentinel | set |
//! | `cyclone-11.0` | from 0 | from 1, sentinel | clear |
//! | `ros-cyclone` | from 0 | from 1, sentinel | clear |
//! | `opendds` (3.34.0) | from 0 | from 0, no sentinel | clear |
//!
//! The 11.0.x numbering is Cyclone's own output: `idlc` 11.0.1 writes
//! `whole` 0 and `fraction` 1 for the first union below
//! (`tests/interop-corpus/cyclone-type-objects.tsv` as generated with
//! 11.0.1, matrix commit 6875a8ab317). The 11.1.0 rows were read from
//! Cyclone's source at tag `11.1.0` (`tree.c` `assign_field_ids`,
//! `dds_cdrstream_write.part.h` `dds_stream_write_mutable_uniBO`) and are
//! now its output too: `cyclone-type-objects.tsv` is `idlc` 11.1.0's,
//! `cyclone-11.0-type-objects.tsv` the same `idlc` under
//! `-f legacy-union-member-ids`, and `type_object_bridge.rs` holds the
//! identifiers of the cases they carry to them, `union-mutable` included. The
//! OpenDDS rows are its recorded octets (`union-mutable`). No test here
//! reads the corpus.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use std::fmt::Write as _;

use serde_json::json;
use zerodds_ast::{Ast, Extensibility};
use zerodds_ast_layout::{Dialect, Encoding, Endianness};
use zerodds_types::from_ast::{
    Form, TypeObjectForm, complete_type_object_in, minimal_type_object_in, type_identifier_in,
};
use zerodds_types::{CompleteTypeObject, MinimalTypeObject};
use zerodds_wire_codec::encode;
use zerodds_wire_codec::value::ProbeRequest;

const IDL: &str = "
module probe {
  @final union Choice switch (long) { case 1: long whole; case 2: double fraction; };
  @appendable union AChoice switch (long) { case 1: long whole; case 2: double fraction; };
  @mutable union MChoice switch (long) { case 1: long whole; default: double fraction; };
  @final union Pinned switch (long) { case 1: @id(7) long whole; case 2: double fraction; };
  @final struct Sample { Choice picked; long tail; };
  @final struct Plain { long a; long tail; };
};
";

fn model() -> Ast {
    let parsed = zerodds_idl_parse::parse(IDL);
    assert!(!parsed.has_errors(), "{:?}", parsed.diagnostics());
    let options = zerodds_idl_lower::Options {
        default_extensibility: Some(Extensibility::Final),
        ..zerodds_idl_lower::Options::default()
    };
    let lowered = zerodds_idl_lower::lower_with(&parsed.syntax(), "probe.idl", options);
    assert!(lowered.diagnostics.is_empty(), "{:?}", lowered.diagnostics);
    let mut ast = lowered.ast;
    let report = ast.resolve_all_by_name().expect("resolves");
    assert!(report.is_clean(), "{:?}", report.broken);
    ast
}

fn find(ast: &Ast, name: &str) -> zerodds_ast_core::Id<zerodds_ast::TypeNode> {
    let segments = name.split("::").map(str::to_string).collect();
    ast.find_by_scoped_name(&zerodds_ast_core::ScopedName::absolute(segments))
        .ok()
        .and_then(zerodds_ast::AnyId::as_type)
        .unwrap_or_else(|| panic!("`{name}` is not in the model"))
}

/// The form of a `@final` or `@appendable` union numbered from 0, the
/// `@mutable` one left at the specification's.
fn from_zero() -> TypeObjectForm {
    TypeObjectForm::default().with_union_branches_from_zero(true)
}

/// The form `dialect` forms its `TypeObject`s in, as `zerodds-idlc
/// generate --dialect` and `zerodds-build` put it together.
fn form_of(dialect: Dialect) -> TypeObjectForm {
    TypeObjectForm::default()
        .with_union_branches_from_zero(dialect.union_branches_from_zero())
        .with_mutable_union_branches_from_zero(dialect.mutable_union_branches_from_zero())
}

/// The member ids of the branches of union `name`, COMPLETE and MINIMAL.
fn branch_ids(ast: &Ast, name: &str, form: TypeObjectForm) -> (Vec<u32>, Vec<u32>) {
    let id = find(ast, name);
    let CompleteTypeObject::Union(complete) =
        complete_type_object_in(ast, id, form).expect("COMPLETE object")
    else {
        panic!("`{name}` is not a union");
    };
    let MinimalTypeObject::Union(minimal) =
        minimal_type_object_in(ast, id, form).expect("MINIMAL object")
    else {
        panic!("`{name}` is not a union");
    };
    (
        complete
            .member_seq
            .iter()
            .map(|m| m.common.member_id)
            .collect(),
        minimal
            .member_seq
            .iter()
            .map(|m| m.common.member_id)
            .collect(),
    )
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// The payload `dialect` writes for `probe::<name>` with the first branch
/// selected, big endian.
fn written(ast: &Ast, name: &str, dialect: Dialect, encoding: Encoding) -> Vec<u8> {
    let request = ProbeRequest::in_dialect(
        &format!("probe::{name}"),
        encoding,
        Endianness::Big,
        dialect,
    );
    let values = json!({ "_d": 1, "whole": -1_234_567 });
    encode(ast, &request, &values)
        .unwrap_or_else(|error| panic!("{name} under {}: {error}", dialect.as_str()))
}

#[test]
fn the_specifications_numbering_gives_the_first_branch_member_id_1() {
    let ast = model();
    for union in ["probe::Choice", "probe::AChoice", "probe::MChoice"] {
        assert_eq!(
            branch_ids(&ast, union, TypeObjectForm::default()),
            (vec![1, 2], vec![1, 2]),
            "{union}"
        );
    }
}

#[test]
fn the_numbering_from_0_gives_the_first_branch_member_id_0() {
    let ast = model();
    for union in ["probe::Choice", "probe::AChoice"] {
        assert_eq!(
            branch_ids(&ast, union, from_zero()),
            (vec![0, 1], vec![0, 1]),
            "{union}"
        );
    }
    // The `@mutable` union is the other field's.
    assert_eq!(
        branch_ids(&ast, "probe::MChoice", from_zero()),
        (vec![1, 2], vec![1, 2])
    );
    assert_eq!(
        branch_ids(
            &ast,
            "probe::MChoice",
            TypeObjectForm::default().with_mutable_union_branches_from_zero(true)
        ),
        (vec![0, 1], vec![0, 1])
    );
    assert_eq!(
        branch_ids(
            &ast,
            "probe::Choice",
            TypeObjectForm::default().with_mutable_union_branches_from_zero(true)
        ),
        (vec![1, 2], vec![1, 2])
    );
}

#[test]
fn a_branch_with_id_keeps_it_in_either_numbering() {
    let ast = model();
    assert_eq!(
        branch_ids(&ast, "probe::Pinned", TypeObjectForm::default()),
        (vec![7, 2], vec![7, 2])
    );
    assert_eq!(
        branch_ids(&ast, "probe::Pinned", from_zero()),
        (vec![7, 1], vec![7, 1])
    );
}

/// The numbering reaches every identifier that names the union, so the
/// structure holding it is announced under another hash; a type that holds
/// no union is announced under the same one.
#[test]
fn the_numbering_moves_the_identifier_of_a_type_holding_a_union_and_no_other() {
    let ast = model();
    let identifier = |name: &str, form: TypeObjectForm| {
        type_identifier_in(&ast, find(&ast, name), Form::Complete, form).expect("identifier")
    };
    assert_ne!(
        identifier("probe::Sample", TypeObjectForm::default()),
        identifier("probe::Sample", from_zero())
    );
    assert_eq!(
        identifier("probe::Plain", TypeObjectForm::default()),
        identifier("probe::Plain", from_zero())
    );
}

/// Every dialect's answer to the two `TypeObject` questions, exact in both
/// directions: a dialect added to [`Dialect::ALL`] without a line here
/// fails.
#[test]
fn every_dialect_numbers_the_branches_as_its_peer_does() {
    let expected = |dialect: Dialect| -> (bool, bool) {
        match dialect {
            // Cyclone DDS 11.0.x; ROS 2 ships Cyclone from `releases/11.0.x`.
            Dialect::Cyclone11_0 | Dialect::RosCyclone => (true, false),
            // OpenDDS 3.34.0, in the type as in the frame.
            Dialect::OpenDds => (true, true),
            // Cyclone DDS 11.1.0 and everyone else: the clause.
            Dialect::Cyclone
            | Dialect::Rti
            | Dialect::FastDds
            | Dialect::Specification
            | Dialect::OmniOrb
            | Dialect::Tao
            | Dialect::JacOrb
            | Dialect::RosFastRtps
            | Dialect::OpenSplice
            | Dialect::Hdds => (false, false),
        }
    };
    for dialect in Dialect::ALL {
        assert_eq!(
            (
                dialect.union_branches_from_zero(),
                dialect.mutable_union_branches_from_zero()
            ),
            expected(dialect),
            "{}",
            dialect.as_str()
        );
    }
    assert!(!Dialect::default().union_branches_from_zero());
    assert!(!Dialect::default().mutable_union_branches_from_zero());
    assert_eq!(
        TypeObjectForm::default(),
        TypeObjectForm::default()
            .with_union_branches_from_zero(false)
            .with_mutable_union_branches_from_zero(false)
    );
}

/// The `TypeObject` member ids of the three unions under the four named
/// dialects and the default.
#[test]
fn xtypes_7_3_1_2_1_1_the_type_objects_of_the_cyclone_and_opendds_dialects() {
    let ast = model();
    let from_one = (vec![1, 2], vec![1, 2]);
    let from_zero = (vec![0, 1], vec![0, 1]);
    for (dialect, final_ids, mutable_ids) in [
        (Dialect::Specification, &from_one, &from_one),
        (Dialect::Cyclone, &from_one, &from_one),
        (Dialect::Cyclone11_0, &from_zero, &from_one),
        (Dialect::RosCyclone, &from_zero, &from_one),
        (Dialect::OpenDds, &from_zero, &from_zero),
    ] {
        let form = form_of(dialect);
        for union in ["probe::Choice", "probe::AChoice"] {
            assert_eq!(
                &branch_ids(&ast, union, form),
                final_ids,
                "{union} under {}",
                dialect.as_str()
            );
        }
        assert_eq!(
            &branch_ids(&ast, "probe::MChoice", form),
            mutable_ids,
            "probe::MChoice under {}",
            dialect.as_str()
        );
    }
}

/// A `@final` union carries no member id on the wire: every dialect here
/// writes the discriminator and the branch, whatever it numbers the
/// branches in the `TypeObject`.
#[test]
fn xtypes_7_4_3_5_3_a_final_union_carries_no_member_id() {
    let ast = model();
    for dialect in [
        Dialect::Specification,
        Dialect::Cyclone,
        Dialect::Cyclone11_0,
        Dialect::RosCyclone,
        Dialect::OpenDds,
    ] {
        for encoding in [Encoding::PlainCdr2, Encoding::PlainCdr1] {
            assert_eq!(
                hex(&written(&ast, "Choice", dialect, encoding)),
                "00000001ffed2979",
                "{} {encoding:?}",
                dialect.as_str()
            );
        }
    }
}

/// The `@mutable` union under XCDR2, big endian: DHEADER, the
/// discriminator's EMHEADER (member id 0, `M_FLAG` per the dialect), the
/// discriminator, the branch's EMHEADER (member id 1, or 0 for OpenDDS
/// 3.34.0), the branch. The OpenDDS and the Cyclone rows are their
/// recorded `union-mutable` cells (`crates/ast-layout/src/key.rs`,
/// `MutableUnionFraming`); Cyclone DDS 11.1.0 gives both members LC4 and
/// a NEXTINT (`MutableUnionFraming::NextIntMembers`).
#[test]
fn xtypes_7_4_3_5_3_rule_27_the_mutable_union_under_xcdr2() {
    let ast = model();
    for (dialect, expected) in [
        // §7.2.2.4.4.4.6: `M_FLAG` on the discriminator.
        (
            Dialect::Specification,
            "00000010 a0000000 00000001 20000001 ffed2979",
        ),
        // Cyclone DDS 11.1.0: the flag too, and each member with LC4 and
        // a NEXTINT.
        (
            Dialect::Cyclone,
            "00000018 c0000000 00000004 00000001 40000001 00000004 ffed2979",
        ),
        // No flag; 11.0.x writes no `@mutable` union, the clause's ids.
        (
            Dialect::Cyclone11_0,
            "00000010 20000000 00000001 20000001 ffed2979",
        ),
        (
            Dialect::RosCyclone,
            "00000010 20000000 00000001 20000001 ffed2979",
        ),
        // OpenDDS 3.34.0, recorded: the branch takes member id 0.
        (
            Dialect::OpenDds,
            "00000010 20000000 00000001 20000000 ffed2979",
        ),
    ] {
        assert_eq!(
            hex(&written(&ast, "MChoice", dialect, Encoding::PlainCdr2)),
            expected.replace(' ', ""),
            "{}",
            dialect.as_str()
        );
    }
}

/// The `@mutable` union under XCDR1, big endian (rule (28)): a parameter
/// header per member and `PID_SENTINEL` at the end, except under OpenDDS
/// 3.34.0, which numbers the branch 0 and writes no sentinel (its recorded
/// `union-mutable` cell). Cyclone writes the extended header throughout
/// (`PlCdr1HeaderPolicy::AlwaysExtended`), so its must-understand flag is
/// `FLAG_2` of the extended id (`40000000`); the short header's is bit 14
/// (`4000`).
#[test]
fn xtypes_7_4_3_5_3_rule_28_the_mutable_union_under_xcdr1() {
    let ast = model();
    for (dialect, expected) in [
        (
            Dialect::Specification,
            "40000004 00000001 00010004 ffed2979 7f020000",
        ),
        (
            Dialect::Cyclone,
            "7f010008 40000000 00000004 00000001 7f010008 00000001 00000004 ffed2979 7f020000",
        ),
        (
            Dialect::Cyclone11_0,
            "7f010008 00000000 00000004 00000001 7f010008 00000001 00000004 ffed2979 7f020000",
        ),
        (
            Dialect::RosCyclone,
            "00000004 00000001 00010004 ffed2979 7f020000",
        ),
        (Dialect::OpenDds, "c0000004 00000001 c0000004 ffed2979"),
    ] {
        assert_eq!(
            hex(&written(&ast, "MChoice", dialect, Encoding::PlainCdr1)),
            expected.replace(' ', ""),
            "{}",
            dialect.as_str()
        );
    }
}

/// Under every dialect that frames a `@mutable` union's members, the
/// member id the `TypeObject` gives the first branch is the id its XCDR2
/// frame carries: the low 28 bits of the branch's EMHEADER, the fourth
/// word of the payload, or the fifth behind the discriminator's NEXTINT
/// (`MutableUnionFraming::NextIntMembers`). `Dialect::Hdds` writes every
/// aggregate as `@final` (`AggregateDelimiter::Never`) and is left out by
/// that test.
#[test]
fn xtypes_7_3_1_2_1_1_a_mutable_unions_type_object_and_frame_agree() {
    let ast = model();
    let mut compared = 0usize;
    for dialect in Dialect::ALL {
        let key = zerodds_ast_layout::LayoutKey::in_dialect(
            dialect,
            Encoding::PlainCdr2,
            Endianness::Big,
            zerodds_ast_layout::Purpose::Data,
        );
        if !key.aggregate_delimiter.frames_mutable_members() {
            continue;
        }
        let (complete, _) = branch_ids(&ast, "probe::MChoice", form_of(dialect));
        let bytes = written(&ast, "MChoice", dialect, Encoding::PlainCdr2);
        let word =
            |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().expect("four octets"));
        // LC4 on the discriminator's EMHEADER puts a NEXTINT before it,
        // and on the branch's one before the branch.
        let nextint = (word(4) >> 28) & 0x7 == 4;
        let (at, length) = if nextint { (16, 28) } else { (12, 20) };
        assert_eq!(bytes.len(), length, "{}: {}", dialect.as_str(), hex(&bytes));
        let emheader = word(at);
        assert_eq!(
            emheader & 0x0fff_ffff,
            complete[0],
            "{}: the frame's id against the TypeObject's",
            dialect.as_str()
        );
        compared += 1;
    }
    assert_eq!(compared, Dialect::ALL.len() - 1, "every dialect but HDDS");
}
