// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! The types of GitHub #88 with `derive(DdsType)`, as the IDL of the cases
//! `gh88-union-enum`, `gh88-union-enum-octet` and
//! `gh88-union-struct-branches` in `tools/interop-live-peers/cases/`
//! declares them. Their names and attributes are their wire form.
//!
//! Included with `#[path]` by the test `gh88_type_objects.rs`, which holds
//! their TypeObjects to the ones `idlc` 11.1.0 writes, and by the example
//! `gh88_peer`, the ZeroDDS peer of the live measurement
//! (`tools/interop-live-peers`, section `gh88`).

use zerodds_codec::DdsType;

// --- the issue's types --------------------------------------------------

/// The discriminator of #88.
#[derive(DdsType, Debug, Clone, Copy, PartialEq, Eq)]
#[dds(
    name = "interoperability::test::MyUnionDiscriminator",
    extensibility = "final"
)]
pub enum MyUnionDiscriminator {
    #[dds(name = "MY_UNION_DISCRIMINATOR_A")]
    A = 0,
    #[dds(name = "MY_UNION_DISCRIMINATOR_B")]
    B = 1,
    #[dds(name = "MY_UNION_DISCRIMINATOR_C")]
    C = 2,
}

/// The union of #88 as the issue's Rust code declares it: `A(u8)` is
/// `uint8 a;`, as its IDL has it.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(
    name = "interoperability::test::MyUnion",
    extensibility = "final",
    nested,
    discriminator = "MyUnionDiscriminator"
)]
pub enum MyUnion {
    #[dds(case = MyUnionDiscriminator::A, name = "a")]
    A(u8),
    #[dds(case = MyUnionDiscriminator::B, name = "b")]
    B(u16),
    #[dds(case = MyUnionDiscriminator::C, name = "c")]
    C(u32),
}

/// The topic type of #88.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "interoperability::test::MyStruct", extensibility = "final")]
pub struct MyStruct {
    pub my_union: MyUnion,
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
pub enum MyUnionOctet {
    #[dds(case = MyUnionDiscriminator::A, name = "a", idl = "octet")]
    A(u8),
    #[dds(case = MyUnionDiscriminator::B, name = "b")]
    B(u16),
    #[dds(case = MyUnionDiscriminator::C, name = "c")]
    C(u32),
}

/// The topic type of #88 over [`MyUnionOctet`].
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "interoperability::test::MyStruct", extensibility = "final")]
pub struct MyStructOctet {
    pub my_union: MyUnionOctet,
}

// --- a union with two structure branches ---------------------------------

/// The discriminator of the union with two structure branches.
#[derive(DdsType, Debug, Clone, Copy, PartialEq, Eq)]
#[dds(name = "interoperability::test::BranchKind", extensibility = "final")]
pub enum BranchKind {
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
pub struct BranchA {
    pub count: i32,
    pub ratio: f64,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(
    name = "interoperability::test::BranchB",
    extensibility = "final",
    nested
)]
pub struct BranchB {
    pub name: String,
    pub flag: bool,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(
    name = "interoperability::test::Header",
    extensibility = "final",
    nested
)]
pub struct Header {
    pub serial: u32,
    pub stamp: i64,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(
    name = "interoperability::test::TwoStructs",
    extensibility = "final",
    nested,
    discriminator = "BranchKind"
)]
pub enum TwoStructs {
    #[dds(case = BranchKind::A, name = "a")]
    A(BranchA),
    #[dds(case = BranchKind::B, name = "b")]
    B(BranchB),
}

/// The topic type whose last member is the union with two structure
/// branches.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "interoperability::test::WithUnion", extensibility = "final")]
pub struct WithUnion {
    pub header: Header,
    pub body: TwoStructs,
}
