// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! The OMG dds-xtypes test suite spells a `float128` as `0x` and 32 hex
//! digits, the binary128 octets least significant first
//! (`struct_float128_x1.json`: `0x0000000000000000000000000000fe3f`, 0.5;
//! `struct_primitives.json`: `0x9A999999999999999999999999890240`, 12.3).
//! With `wire.long_double_format` at its default, binary128 (DDS-XTypes 1.3
//! §7.4.1.1.1 Table 31), those octets are the payload, in both byte orders
//! and both encoding versions, and they decode back to the same value.
//!
//! No test in this binary changes the process's form.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use serde_json::{Value, json};
use zerodds_ast::{Ast, Extensibility, MemberSpec, PrimitiveKind, TypeKind};
use zerodds_ast_core::Ref;
use zerodds_ast_layout::{Encoding, Endianness};
use zerodds_wire_codec::value::ProbeRequest;
use zerodds_wire_codec::{decode, encode};

/// `@final struct S { long double x; };`
fn model() -> Ast {
    let mut ast = Ast::new();
    let root = ast.root_module();
    let long_double = ast
        .add_type(
            root,
            "LongDouble",
            TypeKind::Primitive(PrimitiveKind::Float128),
        )
        .expect("primitive");
    let s = ast
        .add_type(
            root,
            "S",
            TypeKind::Structure {
                base: None,
                members: Vec::new(),
            },
        )
        .expect("struct");
    let any = ast.any_of_type(s).expect("any");
    ast.facets_mut(any)
        .expect("facets")
        .xtypes_mut()
        .extensibility = Some(Extensibility::Final);
    ast.add_member(s, MemberSpec::new("x", Ref::Resolved(long_double)))
        .expect("member");
    ast
}

/// The suite's two literals and the octets they name, least significant
/// first.
const LITERALS: [(&str, [u8; 16]); 2] = [
    (
        "0x0000000000000000000000000000fe3f",
        [
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0xfe, 0x3f,
        ],
    ),
    (
        "0x9A999999999999999999999999890240",
        [
            0x9a, 0x99, 0x99, 0x99, 0x99, 0x99, 0x99, 0x99, 0x99, 0x99, 0x99, 0x99, 0x99, 0x89,
            0x02, 0x40,
        ],
    ),
];

#[test]
fn the_suite_s_float128_hex_is_the_binary128_payload() {
    let ast = model();
    for (literal, little) in LITERALS {
        let mut big = little;
        big.reverse();
        for encoding in [Encoding::PlainCdr1, Encoding::PlainCdr2] {
            for (endianness, octets) in [(Endianness::Little, little), (Endianness::Big, big)] {
                let request = ProbeRequest::new("S", encoding, endianness);
                let payload =
                    encode::encode(&ast, &request, &json!({ "x": literal })).expect("encodes");
                assert_eq!(payload, octets, "{literal} {encoding:?} {endianness:?}");

                // Read back, the value re-encodes to the same octets.
                let decoded: Value = decode::decode(&ast, &request, &payload).expect("decodes");
                let again = encode::encode(&ast, &request, &decoded).expect("re-encodes");
                assert_eq!(again, octets, "{literal} {encoding:?} {endianness:?}");
            }
        }
    }
}

#[test]
fn the_suite_s_one_half_reads_back_as_one_half() {
    let ast = model();
    let request = ProbeRequest::new("S", Encoding::PlainCdr2, Endianness::Little);
    let payload = encode::encode(
        &ast,
        &request,
        &json!({ "x": "0x0000000000000000000000000000fe3f" }),
    )
    .expect("encodes");
    let decoded: Value = decode::decode(&ast, &request, &payload).expect("decodes");
    assert_eq!(decoded, json!({ "x": "0.5" }));
    assert!(
        !zerodds_wire::long_double_x87_suspected(),
        "binary128 octets of 0.5 do not look like x87"
    );
}
