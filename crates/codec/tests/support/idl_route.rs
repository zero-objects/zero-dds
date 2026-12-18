// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! The IDL route a derived type is held to: hand-written IDL composed with
//! `zerodds-idl-compose`, as a `.idl` file is, and the identity
//! `zerodds-types` forms for one type of it (the specification's form).
//! The derived side goes the same way from the IDL its description stands
//! for (`zerodds_codec::idl`), and the runtime's identity from the model
//! (`zerodds_dcps::DdsType`).

use zerodds_types::TypeIdentifier;
use zerodds_types::from_ast::{self, Form};
use zerodds_types::type_object::CompleteTypeObject;

/// The MINIMAL and COMPLETE `TypeIdentifier`s and the COMPLETE
/// `TypeObject` of one type.
#[derive(Debug, PartialEq)]
pub struct Identity {
    pub minimal: TypeIdentifier,
    pub complete: TypeIdentifier,
    pub object: CompleteTypeObject,
}

/// The identity of the type `name` (`u::MyUnion`) declared in `idl`.
pub fn identity(idl: &str, name: &str) -> Identity {
    let composed = zerodds_idl_compose::compose_source(
        "route.idl",
        idl,
        &zerodds_idl_compose::PathLoader::bare(),
    );
    assert!(
        !composed.failed(),
        "the IDL composes: {:?}\n{idl}",
        composed
            .diagnostics
            .iter()
            .map(|d| d.message.clone())
            .collect::<Vec<_>>()
    );
    let ast = &composed.ast;
    let (id, _) = ast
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
        .unwrap_or_else(|| panic!("`{name}` in\n{idl}"));
    Identity {
        minimal: from_ast::type_identifier(ast, id, Form::Minimal).expect("a MINIMAL identifier"),
        complete: from_ast::type_identifier(ast, id, Form::Complete)
            .expect("a COMPLETE identifier"),
        object: from_ast::complete_type_object(ast, id).expect("a COMPLETE object"),
    }
}

/// The identity of the derived type `T` under its IDL name `name`: from
/// the IDL its description stands for, and the runtime's COMPLETE
/// identifier and object (the model's) checked against it.
pub fn derived_identity<T>(name: &str) -> Identity
where
    T: zerodds_codec::DdsTypeInfo + zerodds_dcps::DdsType,
{
    let idl = zerodds_codec::idl::<T>().expect("the derived type's IDL");
    let identity = identity(&idl, name);
    assert_eq!(
        <T as zerodds_dcps::DdsType>::type_identifier(),
        identity.complete,
        "the model's COMPLETE identifier of {name} is its IDL's"
    );
    assert_eq!(
        <T as zerodds_dcps::DdsType>::type_object(),
        Some(zerodds_types::TypeObject::Complete(identity.object.clone())),
        "the model's COMPLETE object of {name} is its IDL's"
    );
    identity
}

/// `octets` as lowercase hex, for a message.
pub fn hex(octets: &[u8]) -> String {
    octets.iter().map(|b| format!("{b:02x}")).collect()
}
