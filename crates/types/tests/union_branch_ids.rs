// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! The member ids of a union's branches in its `TypeObject`s, in the
//! specification's numbering (the default) and in Cyclone DDS's
//! (`TypeObjectForm::union_branches_from_zero`, which
//! `Dialect::union_branches_from_zero` selects for the Cyclone dialects).
//!
//! The Cyclone numbering is Cyclone's own output: `idlc` 11.0.1 writes
//! `whole` 0 and `fraction` 1 for the first union below
//! (`tests/interop-corpus/cyclone-type-objects.tsv`; the hash equality over
//! the whole corpus is `type_object_bridge.rs`).

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use zerodds_ast::{Ast, Extensibility};
use zerodds_ast_layout::Dialect;
use zerodds_types::from_ast::{
    Form, TypeObjectForm, complete_type_object_in, minimal_type_object_in, type_identifier_in,
};
use zerodds_types::{CompleteTypeObject, MinimalTypeObject};

const IDL: &str = "
module probe {
  @final union Choice switch (long) { case 1: long whole; case 2: double fraction; };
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

fn cyclone() -> TypeObjectForm {
    TypeObjectForm::default().with_union_branches_from_zero(true)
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

#[test]
fn the_specifications_numbering_gives_the_first_branch_member_id_1() {
    let ast = model();
    assert_eq!(
        branch_ids(&ast, "probe::Choice", TypeObjectForm::default()),
        (vec![1, 2], vec![1, 2])
    );
}

#[test]
fn cyclones_numbering_gives_the_first_branch_member_id_0() {
    let ast = model();
    assert_eq!(
        branch_ids(&ast, "probe::Choice", cyclone()),
        (vec![0, 1], vec![0, 1])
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
        branch_ids(&ast, "probe::Pinned", cyclone()),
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
        identifier("probe::Sample", cyclone())
    );
    assert_eq!(
        identifier("probe::Plain", TypeObjectForm::default()),
        identifier("probe::Plain", cyclone())
    );
}

#[test]
fn the_cyclone_dialects_select_the_numbering_and_no_other_dialect_does() {
    for dialect in [Dialect::Cyclone, Dialect::RosCyclone] {
        assert!(dialect.union_branches_from_zero(), "{dialect:?}");
    }
    for dialect in [
        Dialect::Specification,
        Dialect::Rti,
        Dialect::FastDds,
        Dialect::OpenDds,
        Dialect::OmniOrb,
        Dialect::Tao,
        Dialect::JacOrb,
        Dialect::RosFastRtps,
        Dialect::OpenSplice,
        Dialect::Hdds,
    ] {
        assert!(!dialect.union_branches_from_zero(), "{dialect:?}");
    }
    assert!(!Dialect::default().union_branches_from_zero());
    assert_eq!(
        TypeObjectForm::default(),
        TypeObjectForm::default().with_union_branches_from_zero(false)
    );
}
