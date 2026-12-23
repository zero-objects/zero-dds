// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! Crate `zerodds-derive`. Safety classification: **SAFE**.
//!
//! `derive(DdsType)` and `derive(WireRepr)` for `zerodds-codec`, which
//! re-exports both, as the facade `zerodds` does with its feature `derive`
//! (`use zerodds::DdsType;`). The expansion names `zerodds-codec` by the
//! path the crate being compiled knows it by (`## The path of
//! zerodds-codec`).
//!
//! ## `derive(DdsType)` on a struct
//!
//! A DDS topic type defined in Rust:
//!
//! ```ignore
//! #[derive(DdsType)]
//! #[dds(name = "app::Track", extensibility = "appendable")]
//! struct Track {
//!     #[dds(key)]
//!     id: core::num::NonZeroU32,
//!     at: Dtg,
//!     #[dds(bound = 64)]
//!     label: String,
//!     note: Option<String>,
//! }
//! ```
//!
//! The expansion is the type's description (`DdsTypeInfo`: the member
//! types as a list, the declaration as a constant), its codec
//! (`DdsSerialize`, `DdsDeserialize`), its `DdsMember` and `DdsMemberRead`
//! impls for use as a member of another type, the `zerodds_dcps::DdsType`
//! impl, and `Track::idl()`. The macro sees the struct's tokens and nothing
//! else, so it decides no IDL type: each member's comes from its Rust type
//! through `DdsMember::DESC` when the program is compiled, and the layout,
//! the `TypeObject` and the `TypeIdentifier` come from that IDL through the
//! IDL front end and the layout planner when it runs.
//!
//! On the struct: `name = "mod::Name"` (default: the struct's name),
//! `extensibility = "final" | "appendable" | "mutable"` (default
//! `appendable`, the XTypes 1.3 default), `autoid = "sequential" |
//! "hash"`, `nested`, `codec = "manual"` (the description, the member
//! impls and the DCPS impl only; `DdsSerialize` and `DdsDeserialize` are
//! written by hand); or `from = "Type"` (or `try_from = "Type"`) with
//! `into = "Type"` alone, on a struct or an enum written and read as
//! another type (`## A type written as another`).
//!
//! On a field: `key`, `id = N`, `hashid` or `hashid = "text"`, `bound =
//! N` (of a `string` or the outermost `sequence`), `name = "idl_name"`,
//! `optional` (checked: the field's type must be an `Option`, which is
//! what makes a member `@optional`), `with = "path::Adapter"` (a type from
//! another crate, through a `WireReprWith` adapter that implements
//! `Default`), `idl = "octet"` (the field's `u8`, or the elements of a
//! `Vec`, an array, a `&[u8]`, a `Cow<[u8]>` or an `Option` of them, are
//! IDL `octet` and not `uint8`: the two are distinct types to DDS-XTypes
//! 1.3, `TK_BYTE` and `TK_UINT8`, and a peer whose IDL says `octet` or
//! `sequence<octet>` matches only the former; `idl = "uint8"` says the
//! default, and either is refused on a field that holds no `u8`).
//!
//! `optional` and `key` read the field's type as it is written:
//! `Option<T>`, `core::option::Option<T>` and `std::option::Option<T>`, the
//! latter two also with a leading `::`, each with one type argument, are an
//! `Option`, and no other spelling is. A proc macro runs before names are
//! resolved, so it cannot see through an alias (`type Maybe<T> =
//! Option<T>`), a re-export (`crate::Option<T>`) or an import under the
//! name `Option` (`use other::Maybe as Option;`): `optional` is refused on
//! the first two, and `key` on the third. Whether a member is `@optional`
//! does not depend on the spelling; it comes from the type's
//! `DdsMember::DESC`. For a type without parameters or lifetimes the
//! expansion also holds both attributes to `DESC` when the program
//! compiles, so `optional` on a type that is no `Option` and `key` on one
//! that is do not compile, whatever their spelling; for a generic type or
//! one with a lifetime the IDL front end refuses a member that is `@key`
//! and `@optional` when the type's model is built (DDS-XTypes 1.3
//! §7.2.2.4.4.4.8: "Key members shall never be optional").
//!
//! A member's IDL type comes from its Rust type: `bool` `boolean`, `u8`
//! `uint8`, `i8` `int8`, `i16` `short`, `u16` `unsigned short`, `i32`
//! `long`, `u32` `unsigned long`, `i64` `long long`, `u64` `unsigned long
//! long`, `f32` `float`, `f64` `double`, `char` `char`, `core::num::NonZero`
//! of an integer that integer, `String`, `&str` and `Cow<str>` `string`,
//! `Vec<T>` `sequence<T>` (`&[u8]` and `Cow<[u8]>` `sequence<uint8>`),
//! `[T; N]` an array, `Option<T>` `@optional T`, `core::time::Duration`
//! `DDS::Duration_t`, `std::time::SystemTime` `DDS::Time_t`, a derived type
//! its name, a `WireRepr` type the `idl` it names.
//!
//! The `TypeObject`s are formed when the program runs, in the form of the
//! participant the topic is created on (`RuntimeConfig::type_object_form`,
//! which `wire.codec_dialect` and the `xtypes.*` form settings decide):
//! under `wire.codec_dialect: cyclone` the form Cyclone DDS's `idlc`
//! writes, as `zerodds-idlc generate --dialect cyclone` generates it for
//! the same IDL. `DdsType::type_object()` and the other methods without a
//! form are the specification's form.
//!
//! ## A struct that derives from another: `#[dds(parent)]`
//!
//! A field with `#[dds(parent)]` holds the struct this one derives from
//! (GitHub #81), as DDS-XTypes 1.3 §7.5.1.4.1.3 binds inheritance in a
//! language without its own, "as if an instance of the base type were the
//! first member of the subtype":
//!
//! ```ignore
//! #[derive(DdsType)]
//! #[dds(name = "zoo::Animal")]
//! struct Animal {
//!     #[dds(key)]
//!     id: u8,
//!     name: String,
//! }
//!
//! #[derive(DdsType)]
//! #[dds(name = "zoo::Cat")]
//! struct Cat {
//!     #[dds(parent)]
//!     animal: Animal,              // struct Cat : ::zoo::Animal {
//!     lives: u8,                   //     uint8 lives;
//! }                                // };
//! ```
//!
//! The field is no member: the IDL is `struct Cat : ::zoo::Animal` with the
//! struct's own members, and the `TypeObject` names the base
//! (`CompleteStructHeader.base_type`). On the wire the base's members come
//! first, "exactly as if all of the members had been defined, in the same
//! order, in the most-derived type" (§7.4.1.1.5.1), wherever the field
//! stands: one DHEADER, and under `@mutable` member ids that go on from the
//! base's. The key is the base's. The base is a struct of
//! `derive(DdsType)` (any of them implements `DdsBase`, which writes and
//! reads its members inside the derived struct's), not a type parameter,
//! with the same extensibility (§7.2.2.4.5; the derive's default
//! `appendable` included, so a `final` or `mutable` base needs the same
//! `extensibility` on the derived struct). A content filter reaches a
//! base's member by its name. Refused: a second `parent`; `parent` beside
//! another item of its field (`key`, `optional`, `id`, `hashid`, `bound`,
//! `name`, `with`, `idl`); a `key` field in a struct with a `parent`
//! (§7.2.2.4.5: "The derived type does not define any key fields"); a base
//! of another extensibility or that is no such struct, when the program
//! compiles (for a type with parameters or lifetimes when it is
//! serialized, and by the IDL front end); a member named like one of the
//! base's, by the IDL front end when the model is built. A `#[dds(…)]` on
//! the field of a union branch is refused; it said nothing before.
//!
//! ## `derive(DdsType)` on an enum
//!
//! A field-less enum is an IDL `enum`: `name`, `extensibility = "final" |
//! "appendable"` (DDS-XTypes 1.3 §7.2.3, Table 12; unwritten, the IDL
//! default), `bit_bound = N`; on a variant `name` and `value = N` (or an
//! integer discriminant), the IDL `@value`. It is also a union
//! discriminator type.
//!
//! An enum whose variants carry data is an IDL `union`:
//!
//! ```ignore
//! #[derive(DdsType)]
//! #[dds(name = "app::Reading", discriminator = "i16", extensibility = "final")]
//! enum Reading {
//!     #[dds(case = 1)]
//!     Celsius(f64),                // case 1: double celsius;
//!     #[dds(case = [2, 3], name = "kelvin")]
//!     Kelvin(i16, f64),            // case 2: case 3: double kelvin;
//!     #[dds(default)]
//!     Raw(i16, Vec<u8>),           // default: sequence<uint8> raw;
//! }
//! ```
//!
//! On the enum, beside `name`, `extensibility`, `autoid`, `nested` and
//! `codec = "manual"`: `discriminator = "Type"`, the Rust type of the
//! discriminator — an integer, `bool`, `char` or a derived field-less enum.
//! It is required: an IDL union names its discriminator's type
//! (`union U switch (<switch_type_spec>)`, IDL 4.2 §7.4.1.4.4.4.2), and a
//! union without it does not compile (GitHub #82; until then it was
//! `i32`); `discriminator = "i32"` is `switch (long)`.
//! `discriminator_idl = "octet"` beside
//! `discriminator = "u8"`, the IDL type of that `u8`: `switch (octet)`
//! (`TK_BYTE`) and not `switch (uint8)` (`TK_UINT8`), as `idl = "octet"`
//! says it of a field, for a peer whose IDL says `switch (octet)`;
//! `"uint8"` says the default, and either is a compile error on any other
//! discriminator, an alias of `u8` included; `key`, the discriminator is
//! the union's key (`switch (@key D)`, DDS-XTypes 1.3 §7.2.2.4.4.4.8): a
//! union topic type is then keyed and its key holder is the discriminator,
//! and as a `key` field of a struct only its discriminator is part of that
//! key. On a
//! variant: `case = label` or `case = [label,
//! …]` (expressions of the discriminator type); without `case` and without
//! `default` the label is one past the highest label before it, the first
//! `0`; `default`; `id = N`, `hashid`, `name`, `bound`, `idl = "octet"`
//! (or `"uint8"`, as on a field); `no_member` for a
//! variant `V(D)` that holds a discriminator no case takes (the member is
//! absent, IDL 4.2 §7.4.1.4.4.4). A unit variant with one label,
//! `#[dds(case = label)] V`, is that discriminator value without a member:
//! it goes out alone and declares no branch, beside or instead of the
//! `no_member` variant, which then holds the values no variant names; a
//! `default` case leaves no such value and excludes both. A variant `V(T)` holds the branch member;
//! a variant of a case with several labels, and of the `default:` case, is
//! `V(D, T)` and holds the discriminator it was read with, so it goes out
//! again under the same label. A hand-written codec names the branch by a
//! type-level index (`B0`, `B1`, …) and a value of exactly that branch's
//! type: another type does not compile.
//!
//! Variants of one IDL name share one branch (GitHub #96): each `V(T)`
//! with one `case = label`, of one type as written, with the same `id`,
//! `hashid`, `bound` and `idl` or none, they are one member with the labels
//! of all of them, in the order of the variants as IDL declares a case's
//! labels (the IDL route and Cyclone DDS's idlc keep that order in
//! `label_seq`), where the first of them stands:
//!
//! ```ignore
//! #[derive(DdsType)]
//! #[dds(name = "app::MyUnion", discriminator = "MyUnionDiscriminator")]
//! enum MyUnion {
//!     #[dds(case = MyUnionDiscriminator::A, name = "a")]
//!     A(u8),                       // case A: uint8 a;
//!     #[dds(case = MyUnionDiscriminator::B, name = "bcd")]
//!     B(String),                   // case B: case C: case D: string bcd;
//!     #[dds(case = MyUnionDiscriminator::C, name = "bcd")]
//!     C(String),
//!     #[dds(case = MyUnionDiscriminator::D, name = "bcd")]
//!     D(String),
//! }
//! ```
//!
//! A variant goes out under its own label and each label reads back as
//! the variant that names it, so a value holds no label of another case.
//! Variants of one name that are not so — a `default` case or a `V(D, T)`
//! among them, one with several labels or none, another type or other
//! annotations — are refused at the first that differs. A `V(D, T)` with
//! `case = [label, …]` stays the one variant of its branch.
//!
//! ## Generic types and borrowed fields
//!
//! A generic type is one IDL type per instantiation. Its name is a
//! template in which `{P}` stands for the argument of the parameter `P`;
//! the default template is the type's name with `_{P}` per type or `const`
//! parameter (`Pair<T>` is `Pair_{T}`; `Pair<u32>` is `Pair_unsigned_long`).
//! `name = "app::Pair_{T}"` sets it, and must name every parameter. An
//! argument is spelled from its IDL type (`zerodds_wire::codec::desc::
//! arg_spelling`). A type parameter is bound by `DdsMember`.
//!
//! A field may borrow from the received sample: `&'a str`, `&'a [u8]`,
//! `Cow<'a, str>`, `Cow<'a, [u8]>`, or a derived type with a lifetime. The
//! codec API reads them lent out of the bytes (`zerodds_codec::decode`
//! over `&'de [u8]`). A type with a lifetime gets its `zerodds_dcps::
//! DdsType` impl for its `'static` form (`DdsType::BORROWS`): a DataReader
//! and a DataWriter are of that form, the reader lends its samples
//! (`DataReader::take_loan`) and `zerodds_codec::LoanExt::read_as` reads
//! the type with its lifetime from the loan; `zerodds_codec::write` writes
//! one of any lifetime. Its `decode` refuses: `'static` borrows do not
//! outlive the received octets.
//!
//! ## A type written as another: `from` and `into`
//!
//! `#[dds(from = "P", into = "P")]` (GitHub #97) makes a struct or an enum
//! the IDL type `P` is, a struct or union of `derive(DdsType)`; serde's
//! `#[serde(from = "…", into = "…")]` has the same form. A newtype over a
//! type of another crate needs no hand-written impl:
//!
//! ```ignore
//! #[derive(DdsType)]
//! #[dds(name = "util::Duration", extensibility = "final", nested)]
//! pub struct DurationIdl {
//!     pub secs: u64,
//!     pub nanos: u32,
//! }
//!
//! #[derive(DdsType)]
//! #[dds(from = "DurationIdl", into = "DurationIdl")]
//! pub struct Duration(pub std::time::Duration);
//!
//! impl From<DurationIdl> for Duration {
//!     fn from(idl: DurationIdl) -> Self {
//!         Self(std::time::Duration::from_secs(idl.secs)
//!             .saturating_add(std::time::Duration::from_nanos(idl.nanos.into())))
//!     }
//! }
//!
//! impl From<&Duration> for DurationIdl {
//!     fn from(duration: &Duration) -> Self {
//!         Self { secs: duration.0.as_secs(), nanos: duration.0.subsec_nanos() }
//!     }
//! }
//! ```
//!
//! Every impl hands over to `P`'s: the member list, the extensibility and
//! the description (`LAYOUT_REF` too, so the type has `P`'s model), hence
//! `P`'s IDL, `TypeIdentifier`s and `TypeObject`s; `TYPE_NAME`,
//! `EXTENSIBILITY`, `HAS_KEY` and `IS_NESTED` of `P`; `P`'s octets in every
//! encoding, its key holder and KeyHash, its content filter values, its
//! default; as a member of another type it is `P` as that member. A value
//! is written through `From<&Self> for P` and read through `From<P> for
//! Self`, or `TryFrom<P>` under `try_from`, whose refusal refuses the
//! sample with the error's text (`Display`) as the reason; a member names
//! the offset it began at. The write takes a reference, unlike serde's
//! `into`, which clones the value: a sample is converted for every write,
//! KeyHash and filter evaluation, and a type without `Clone` takes the
//! attribute too; a type with `Clone` and `From<Self> for P` writes `impl
//! From<&T> for P { fn from(t: &T) -> P { t.clone().into() } }`.
//!
//! `from` and `into` name one type, written alike. Beside them the type
//! takes `crate` and nothing that describes an IDL type (`name`,
//! `extensibility`, `autoid`, `nested`, `codec`, `bit_bound`,
//! `discriminator`, `discriminator_idl`, `key`), which stand on `P`; no
//! parameters or lifetimes, and no `#[dds(…)]` on a field or a variant.
//! `P` is at least as visible as the type: the impls name it (`type
//! Members`), and a private `P` behind a `pub` type does not compile
//! (E0446). The type is no base: it gets no `DdsBase` and `DdsBaseRead`,
//! whose `serialize_base` lends the members of a value for the lifetime of
//! the serializer it hands back to the derived struct, which a `P`
//! converted inside it does not reach, and a `P` that is a union has none
//! to hand over to. A `#[dds(parent)]` field of such a type does not
//! compile, with `DdsBase`'s message; the field holds `P`. A hand-written
//! `DdsBase` hands a computed member over with
//! `StructSerializer::member_owned`.
//!
//! ## `derive(WireRepr)`
//!
//! A checked type that stands for an IDL primitive or `string`:
//!
//! ```ignore
//! #[derive(WireRepr)]
//! #[wire(idl = "string")] // reads through FromStr, writes through Display
//! struct Dtg(DateTimeGroup);
//!
//! #[derive(WireRepr, Clone)]
//! #[wire(idl = "uint32")] // reads through TryFrom<u32>, writes through Into<u32>
//! struct Channel(u32);
//! ```
//!
//! A refused `try_from` refuses the sample, with the error's text as the
//! reason. The type works as a member of a derived type and as the
//! target of `rust_type` in a `build.rs` of `zerodds-build`. As a member it
//! is the IDL type `idl` names: `octet` and `uint8` both hold a `u8`, and
//! each is the IDL type it names (`octet` through
//! `dds_member_via_wire_repr!(T => octet)`).
//!
//! ## Names
//!
//! A name is `name = "…"`, else the Rust identifier without `r#`. A
//! type's name is an IDL scoped name (`app::Track`); the name of a member,
//! a branch or an enumerator is one IDL identifier: an ASCII letter, then
//! ASCII letters, digits and `_` (IDL 4.2 §7.2.3). One leading `_` is the
//! escape of IDL 4.2 §7.2.3.2 and no part of the name, as the IDL front
//! end reads it: a field `_reserved` is the member `reserved`, and
//! `name = "app::_Track"` the type `app::Track`, in the description, in
//! `TYPE_NAME`, in the `TypeObject`, in the member ID hashed from the name
//! and in a content filter. Names collide without case and without the
//! escape (`_x` and `X` are one name). `_` and `__x` are no identifier and
//! are refused, at the `name` value or at the Rust identifier; `name =
//! "…"` gives such a field another name. A name that is an IDL keyword is
//! written with the escape in the IDL text (`r#type` is `_type` there and
//! `type` in the `TypeObject`).
//!
//! ## The path of `zerodds-codec`
//!
//! Every name of the expansion goes through one path (GitHub #80). The
//! manifest of the crate being compiled decides it (`CARGO_MANIFEST_DIR`,
//! read through `proc-macro-crate`, which follows `package = "…"`, also in
//! `[workspace.dependencies]`, and target-specific tables, not
//! `[build-dependencies]`): `zerodds-codec` among the dependencies is
//! `::zerodds_codec`, or the name it is renamed to; else the facade
//! `zerodds` is `::zerodds::codec`, so a crate whose manifest names
//! `zerodds` with the feature `derive` alone derives its types; else
//! `::zerodds_codec`, the path before, whose error names the crate.
//! `#[dds(crate = "…")]` and `#[wire(crate = "…")]` name the path as
//! written, a path to `zerodds-codec` or to a module that re-exports it
//! whole, as serde's `#[serde(crate = "…")]` does: for a crate that reaches
//! the codec through a crate of its own, or outside Cargo.
//!
//! ## Unknown attributes, attributes given twice, and the impls
//!
//! The attributes are read with darling. An item a place does not take is
//! refused at the item ("Unknown field: `nme`. Did you mean `name`?", or
//! the items the place takes). A meta item is given once per place (the
//! type, a field, a variant), in one `#[dds(…)]` or across several:
//! `#[dds(name = "a", name = "b")]`, `#[dds(key, key)]` or `#[dds(case =
//! 1)] #[dds(case = 2)]` does not compile ("Duplicate field `name`"), and
//! the error stands at the second item; several labels are one `case = [a,
//! b]`. The same holds for `idl` in `#[wire(…)]`.
//!
//! Every trait impl of the expansion carries `#[automatically_derived]`,
//! the `DdsMember` and `DdsMemberRead` impls of `derive(WireRepr)` too. The
//! inherent impl that holds `idl()` does not: rustc warns on the attribute
//! there.
#![forbid(unsafe_code)]

use darling::{FromDeriveInput, FromField, FromVariant};
use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as Tokens};
use quote::{ToTokens, format_ident, quote};
use syn::{
    Data, DeriveInput, Expr, ExprLit, Fields, GenericParam, Lit, LitInt, LitStr, Path, Type,
    ext::IdentExt, parse_macro_input, spanned::Spanned,
};
use written::{FieldMeta, HashIdMeta, TypeMeta, VariantMeta, WireMeta};

/// `derive(DdsType)`: see the crate documentation.
#[proc_macro_derive(DdsType, attributes(dds))]
pub fn derive_dds_type(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match dds_type(&input) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

/// `derive(WireRepr)`: see the crate documentation.
#[proc_macro_derive(WireRepr, attributes(wire))]
pub fn derive_wire_repr(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match wire_repr(&input) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

// --- derive(DdsType) -------------------------------------------------

/// What the `#[dds(…)]` items of a type say ([`type_attrs`]).
struct TypeAttrs {
    /// The path of `zerodds-codec` in the expansion ([`codec_root`]).
    root: Tokens,
    name: Option<LitStr>,
    extensibility: Option<(String, Span)>,
    autoid: Option<(String, Span)>,
    nested: bool,
    manual: bool,
    bit_bound: Option<LitInt>,
    discriminator: Option<Type>,
    /// `discriminator_idl = "octet"` or `"uint8"` on a union whose
    /// discriminator is a `u8`: the IDL type of that `u8`, at the span of
    /// the item.
    discriminator_idl: Option<(U8Idl, Span)>,
    /// `key` on a union: its discriminator is its key.
    key: Option<Span>,
    /// `from` or `try_from` with `into`: the type is written and read as
    /// another ([`proxy_attrs`]).
    proxy: Option<Proxy>,
}

/// `from = "P"` or `try_from = "P"`, with `into = "P"` (GitHub #97): the
/// type is written and read as `P`, whose IDL type it is.
struct Proxy {
    /// `P`.
    ty: Type,
    /// `try_from`: the conversion from `P` may refuse the value.
    fallible: bool,
}

/// What the `#[dds(…)]` items of a field say ([`field_attrs`]).
struct FieldAttrs {
    /// `parent`: the field holds the struct this one derives from, at the
    /// span of the item.
    parent: Option<Span>,
    key: bool,
    id: Option<LitInt>,
    hashid: Option<Option<LitStr>>,
    bound: Option<LitInt>,
    name: Option<LitStr>,
    optional: bool,
    with: Option<Path>,
    /// `idl = "octet"` or `idl = "uint8"`: the IDL type of the field's `u8`.
    u8_idl: Option<U8Idl>,
}

/// What the `#[dds(…)]` items of a variant say ([`variant_attrs`]).
struct VariantAttrs {
    name: Option<LitStr>,
    value: Option<LitInt>,
    labels: Option<Vec<Expr>>,
    default: bool,
    no_member: bool,
    id: Option<LitInt>,
    hashid: Option<Option<LitStr>>,
    bound: Option<LitInt>,
    /// `idl = "octet"` or `idl = "uint8"`: the IDL type of the branch's `u8`.
    u8_idl: Option<U8Idl>,
}

/// The IDL type a field or a union branch names for the `u8` it holds
/// (`idl = "…"`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum U8Idl {
    /// `octet` (`TK_BYTE`).
    Octet,
    /// `uint8` (`TK_UINT8`), what a `u8` is unsaid.
    UInt8,
}

impl U8Idl {
    /// The builder of `MemberDesc` and `CaseDesc` that says it.
    fn method(self) -> syn::Ident {
        format_ident!(
            "{}",
            match self {
                Self::Octet => "octet",
                Self::UInt8 => "uint8",
            }
        )
    }
}

/// `idl = "octet"` or `idl = "uint8"` on a field or a variant: the IDL type
/// of the `u8` it holds, or of the elements of a `Vec`, an array or an
/// `Option` of them; `discriminator_idl` on a union, of its `u8`
/// discriminator (`attribute` names which). A `u8` stands for both IDL
/// types and is `uint8` unsaid (GitHub #88: `uint8 a;` in a Cyclone DDS
/// peer's IDL); DDS-XTypes 1.3 keeps them apart (`TK_UINT8`, `TK_BYTE`),
/// so the choice is part of the type's identity, and a peer whose IDL says
/// `octet`, `sequence<octet>` or `switch (octet)` matches only `"octet"`.
fn u8_idl(value: &LitStr, attribute: &str) -> syn::Result<U8Idl> {
    match value.value().as_str() {
        "octet" => Ok(U8Idl::Octet),
        "uint8" => Ok(U8Idl::UInt8),
        _ => Err(syn::Error::new(
            value.span(),
            format!(
                "`{attribute}` names the IDL type of a `u8`: \"octet\" or \"uint8\" (the default)"
            ),
        )),
    }
}

/// Whether the discriminator type is written as `u8`, or as
/// `core::primitive::u8` or `std::primitive::u8`, the one Rust type
/// `discriminator_idl` takes. The macro sees the tokens, not the type an
/// alias stands for, so an alias of `u8` is refused with the rest.
fn is_u8(ty: &Type) -> bool {
    if let Type::Path(path) = ty {
        let names: Vec<String> = path
            .path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        path.qself.is_none()
            && path
                .path
                .segments
                .iter()
                .all(|segment| segment.arguments.is_none())
            && matches!(
                names.as_slice(),
                ["u8"] | ["core" | "std", "primitive", "u8"]
            )
    } else {
        false
    }
}

/// The attributes as they are written, read by darling (GitHub #85).
/// `TypeMeta`, `FieldMeta`, `VariantMeta` and `WireMeta` say what each
/// place takes; darling refuses an item they do not name, and an item given
/// twice on one place, in one `#[dds(…)]` or across several (GitHub #83),
/// each at the item. `type_attrs`, `field_attrs` and `variant_attrs` turn
/// what is written into what the expansion uses.
///
/// darling's derives expand their item extractor with a `_ =>
/// unreachable!()` for a literal item, which the loop around it has
/// already refused (darling_core 0.24 `codegen/field.rs`); the expansion is
/// spanned at each field's type, so clippy counts it as this crate's code,
/// which denies `clippy::unreachable`. The allow covers this module only.
#[allow(clippy::unreachable)]
mod written {
    use darling::{FromDeriveInput, FromField, FromMeta, FromVariant, util::Flag};
    use proc_macro2::Span;
    use quote::ToTokens;
    use syn::{Expr, Lit, LitInt, LitStr, Meta, spanned::Spanned};

    /// An integer literal: `id = 5`, `bound = 64`, `value = -1`. darling hands
    /// the last item of a list over as a literal and any other as an
    /// expression, in which `-1` is a negation; syn reads both as the one
    /// literal.
    pub(super) struct Int(pub(super) LitInt);

    impl FromMeta for Int {
        fn from_expr(expr: &Expr) -> darling::Result<Self> {
            syn::parse2(expr.to_token_stream())
                .map(Self)
                .map_err(|error| darling::Error::from(error).with_span(expr))
        }
    }

    /// A value with the span of the item's name, for an error about the item
    /// and not its value (`discriminator_idl` of `discriminator_idl =
    /// "octet"`).
    pub(super) struct Named<T> {
        pub(super) value: T,
        pub(super) name: Span,
    }

    impl<T: FromMeta> FromMeta for Named<T> {
        fn from_meta(item: &Meta) -> darling::Result<Self> {
            Ok(Self {
                value: T::from_meta(item)?,
                name: item.path().span(),
            })
        }
    }

    /// `hashid`, the member ID hashed from the member's name, or `hashid =
    /// "text"`, hashed from the text.
    pub(super) enum HashIdMeta {
        Name,
        Text(LitStr),
    }

    impl FromMeta for HashIdMeta {
        fn from_word() -> darling::Result<Self> {
            Ok(Self::Name)
        }

        fn from_value(value: &Lit) -> darling::Result<Self> {
            match value {
                Lit::Str(text) => Ok(Self::Text(text.clone())),
                other => Err(darling::Error::unexpected_lit_type(other).with_span(other)),
            }
        }
    }

    impl HashIdMeta {
        /// As `FieldAttrs` and `VariantAttrs` hold it: the text, or `None` for
        /// the name.
        pub(super) fn text(self) -> Option<LitStr> {
            match self {
                Self::Name => None,
                Self::Text(text) => Some(text),
            }
        }
    }

    /// `case = label` or `case = [label, …]`: expressions of the
    /// discriminator type, which the compiler checks where the expansion uses
    /// them; with the span of the item, for a second `case`.
    pub(super) struct CaseMeta {
        pub(super) labels: Vec<Expr>,
        pub(super) span: Span,
    }

    impl FromMeta for CaseMeta {
        fn from_meta(item: &Meta) -> darling::Result<Self> {
            let labels = match item {
                Meta::NameValue(pair) => match &pair.value {
                    Expr::Array(array) => array.elems.iter().cloned().collect(),
                    other => vec![other.clone()],
                },
                Meta::Path(_) => {
                    return Err(darling::Error::unsupported_format("word").with_span(item));
                }
                Meta::List(_) => {
                    return Err(darling::Error::unsupported_format("list").with_span(item));
                }
            };
            Ok(Self {
                labels,
                span: item.span(),
            })
        }
    }

    /// The `#[dds(…)]` items of a type, as written.
    #[derive(FromDeriveInput)]
    #[darling(attributes(dds))]
    pub(super) struct TypeMeta {
        /// `crate = "path"`: where the expansion finds `zerodds-codec`.
        #[darling(rename = "crate")]
        pub(super) krate: Option<LitStr>,
        pub(super) name: Option<LitStr>,
        pub(super) extensibility: Option<LitStr>,
        pub(super) autoid: Option<LitStr>,
        pub(super) nested: Flag,
        pub(super) codec: Option<LitStr>,
        pub(super) bit_bound: Option<Int>,
        pub(super) discriminator: Option<LitStr>,
        pub(super) discriminator_idl: Option<Named<LitStr>>,
        pub(super) key: Flag,
        /// `from = "Type"`: the type is read as `Type` (GitHub #97).
        pub(super) from: Option<LitStr>,
        /// `try_from = "Type"`: as `from`, through `TryFrom`.
        pub(super) try_from: Option<LitStr>,
        /// `into = "Type"`: the type is written as `Type`.
        pub(super) into: Option<LitStr>,
    }

    /// The `#[dds(…)]` items of a field, as written.
    #[derive(FromField)]
    #[darling(attributes(dds))]
    pub(super) struct FieldMeta {
        pub(super) parent: Flag,
        pub(super) key: Flag,
        pub(super) id: Option<Int>,
        pub(super) hashid: Option<HashIdMeta>,
        pub(super) bound: Option<Int>,
        pub(super) name: Option<LitStr>,
        pub(super) optional: Flag,
        pub(super) with: Option<LitStr>,
        pub(super) idl: Option<LitStr>,
    }

    /// The `#[dds(…)]` items of a variant, an enumerator's or a union
    /// branch's, as written. `case` is collected, so that a second one is
    /// refused with the form for several labels.
    #[derive(FromVariant)]
    #[darling(attributes(dds))]
    pub(super) struct VariantMeta {
        pub(super) name: Option<LitStr>,
        pub(super) value: Option<Int>,
        #[darling(multiple)]
        pub(super) case: Vec<CaseMeta>,
        pub(super) default: Flag,
        pub(super) no_member: Flag,
        pub(super) id: Option<Int>,
        pub(super) hashid: Option<HashIdMeta>,
        pub(super) bound: Option<Int>,
        pub(super) idl: Option<LitStr>,
    }

    /// The `#[wire(…)]` items of a `derive(WireRepr)` type, as written.
    #[derive(FromDeriveInput)]
    #[darling(attributes(wire))]
    pub(super) struct WireMeta {
        /// `crate = "path"`: where the expansion finds `zerodds-codec`.
        #[darling(rename = "crate")]
        pub(super) krate: Option<LitStr>,
        pub(super) idl: Option<LitStr>,
    }
}

/// What the `#[dds(…)]` items of a type say ([`TypeMeta`]): `codec`
/// takes `"manual"`, `discriminator` a Rust type and `discriminator_idl`
/// an IDL type of a `u8`, each refused at its value otherwise.
fn type_attrs(input: &DeriveInput) -> syn::Result<TypeAttrs> {
    let meta = TypeMeta::from_derive_input(input)?;
    // First: beside `from` and `into` the items that describe an IDL type
    // are refused as such, whatever their values.
    let proxy = proxy_attrs(&meta)?;
    let manual = match &meta.codec {
        None => false,
        Some(value) if value.value() == "manual" => true,
        Some(value) => {
            return Err(syn::Error::new(
                value.span(),
                "`codec` takes \"manual\": the codec is written by hand",
            ));
        }
    };
    let discriminator = match &meta.discriminator {
        Some(value) => Some(value.parse::<Type>()?),
        None => None,
    };
    let discriminator_idl = match &meta.discriminator_idl {
        Some(item) => Some((u8_idl(&item.value, "discriminator_idl")?, item.name)),
        None => None,
    };
    Ok(TypeAttrs {
        root: codec_root(meta.krate.as_ref())?,
        name: meta.name,
        extensibility: meta
            .extensibility
            .map(|value| (value.value(), value.span())),
        autoid: meta.autoid.map(|value| (value.value(), value.span())),
        nested: meta.nested.is_present(),
        manual,
        bit_bound: meta.bit_bound.map(|bits| bits.0),
        discriminator,
        discriminator_idl,
        key: meta.key.is_present().then_some(meta.key.span()),
        proxy,
    })
}

/// `from` or `try_from`, with `into` (GitHub #97): one type, as written,
/// in both. The items that describe an IDL type (`name`, `extensibility`,
/// …) are that type's, and are refused beside them, each at its value or
/// its word.
fn proxy_attrs(meta: &TypeMeta) -> syn::Result<Option<Proxy>> {
    let (read, fallible) = match (&meta.from, &meta.try_from) {
        (Some(_), Some(second)) => return Err(syn::Error::new(second.span(), PROXY_FROM_TWICE)),
        (Some(from), None) => (Some(from), false),
        (None, Some(from)) => (Some(from), true),
        (None, None) => (None, false),
    };
    let (read, written) = match (read, &meta.into) {
        (None, None) => return Ok(None),
        (Some(read), None) => return Err(syn::Error::new(read.span(), PROXY_NO_INTO)),
        (None, Some(written)) => return Err(syn::Error::new(written.span(), PROXY_NO_FROM)),
        (Some(read), Some(written)) => (read, written),
    };
    let ty: Type = read.parse()?;
    let written_ty: Type = written.parse()?;
    if ty.to_token_stream().to_string() != written_ty.to_token_stream().to_string() {
        return Err(syn::Error::new(written.span(), PROXY_TWO_TYPES));
    }
    let described = [
        meta.name.as_ref().map(|value| ("name", value.span())),
        meta.extensibility
            .as_ref()
            .map(|value| ("extensibility", value.span())),
        meta.autoid.as_ref().map(|value| ("autoid", value.span())),
        meta.nested
            .is_present()
            .then(|| ("nested", meta.nested.span())),
        meta.codec.as_ref().map(|value| ("codec", value.span())),
        meta.bit_bound
            .as_ref()
            .map(|value| ("bit_bound", value.0.span())),
        meta.discriminator
            .as_ref()
            .map(|value| ("discriminator", value.span())),
        meta.discriminator_idl
            .as_ref()
            .map(|item| ("discriminator_idl", item.name)),
        meta.key.is_present().then(|| ("key", meta.key.span())),
    ];
    if let Some((item, span)) = described.into_iter().flatten().next() {
        return Err(syn::Error::new(
            span,
            format!(
                "`{item}` describes an IDL type, and a type with `from` and `into` is the IDL \
                 type they name: `{item}` stands on that type (GitHub #97)"
            ),
        ));
    }
    Ok(Some(Proxy { ty, fallible }))
}

/// What the `#[dds(…)]` items of a field say ([`FieldMeta`]): `with`
/// takes a path and `idl` an IDL type of a `u8`, each refused at its value
/// otherwise.
fn field_attrs(field: &syn::Field) -> syn::Result<FieldAttrs> {
    let meta = FieldMeta::from_field(field)?;
    let with = match &meta.with {
        Some(value) => Some(value.parse::<Path>()?),
        None => None,
    };
    let u8_idl = match &meta.idl {
        Some(value) => Some(u8_idl(value, "idl")?),
        None => None,
    };
    Ok(FieldAttrs {
        parent: meta.parent.is_present().then_some(meta.parent.span()),
        key: meta.key.is_present(),
        id: meta.id.map(|id| id.0),
        hashid: meta.hashid.map(HashIdMeta::text),
        bound: meta.bound.map(|bound| bound.0),
        name: meta.name,
        optional: meta.optional.is_present(),
        with,
        u8_idl,
    })
}

/// What the `#[dds(…)]` items of a variant say ([`VariantMeta`]): one
/// `case`, refused at the second with the form for several labels, and
/// `idl` an IDL type of a `u8`.
fn variant_attrs(variant: &syn::Variant) -> syn::Result<VariantAttrs> {
    let meta = VariantMeta::from_variant(variant)?;
    if let Some(second) = meta.case.get(1) {
        return Err(syn::Error::new(
            second.span,
            "Duplicate field `case`; several labels are one `case = [a, b]`",
        ));
    }
    let u8_idl = match &meta.idl {
        Some(value) => Some(u8_idl(value, "idl")?),
        None => None,
    };
    Ok(VariantAttrs {
        name: meta.name,
        value: meta.value.map(|value| value.0),
        labels: meta.case.into_iter().next().map(|case| case.labels),
        default: meta.default.is_present(),
        no_member: meta.no_member.is_present(),
        id: meta.id.map(|id| id.0),
        hashid: meta.hashid.map(HashIdMeta::text),
        bound: meta.bound.map(|bound| bound.0),
        u8_idl,
    })
}

/// The path the expansion names `zerodds-codec` by (GitHub #80, projector
/// arc 39, K19). `crate = "…"` in `#[dds(…)]` or `#[wire(…)]` is taken as
/// written, a path to `zerodds-codec` or to a module that re-exports it
/// whole. Else the manifest of the crate being compiled decides
/// (`CARGO_MANIFEST_DIR`, read through `proc-macro-crate`, which follows a
/// `package = "…"` rename, also one of `[workspace.dependencies]`, and
/// target-specific tables; not `[build-dependencies]`): `zerodds-codec`
/// among its dependencies is `::zerodds_codec`, or the name it is renamed
/// to; else the facade `zerodds` is `::zerodds::codec` (its feature
/// `derive`); else `::zerodds_codec`, the path the derive wrote before,
/// whose error then names the crate. A crate that is `zerodds-codec` or
/// `zerodds` itself names itself as its examples and tests do.
fn codec_root(given: Option<&LitStr>) -> syn::Result<Tokens> {
    if let Some(path) = given {
        let path: Path = path.parse()?;
        return Ok(quote!(#path));
    }
    Ok(root_of(
        proc_macro_crate::crate_name("zerodds-codec").ok(),
        proc_macro_crate::crate_name("zerodds").ok(),
        "codec",
    ))
}

/// The root from what the manifest says of `zerodds-codec` (`own`) and of
/// the facade `zerodds`, whose module `module` re-exports it;
/// `::zerodds_codec` where the manifest names neither.
fn root_of(
    own: Option<proc_macro_crate::FoundCrate>,
    facade: Option<proc_macro_crate::FoundCrate>,
    module: &str,
) -> Tokens {
    match (own, facade) {
        (Some(found), _) => crate_path(found, "zerodds_codec"),
        (None, Some(found)) => {
            let facade = crate_path(found, "zerodds");
            let module = format_ident!("{module}");
            quote!(#facade::#module)
        }
        (None, None) => quote!(::zerodds_codec),
    }
}

/// `::name` of a crate as the manifest names it; the crate being compiled
/// by `itself`, the name its examples, tests and doc tests use.
fn crate_path(found: proc_macro_crate::FoundCrate, itself: &str) -> Tokens {
    let name = match found {
        proc_macro_crate::FoundCrate::Itself => itself.to_string(),
        proc_macro_crate::FoundCrate::Name(name) => name,
    };
    let ident = syn::parse_str::<syn::Ident>(&name)
        .unwrap_or_else(|_| syn::Ident::new(itself, Span::call_site()));
    quote!(::#ident)
}

/// `#root::codec`, the module of the codec API.
fn codec_of(root: &Tokens) -> Tokens {
    quote!(#root::codec)
}

/// The name as written: the attribute's, else the Rust identifier without
/// a raw prefix. The IDL name is this without the escape
/// ([`check_identifier`], [`check_scoped_name`]).
#[inline]
#[must_use]
fn written_name(given: Option<&LitStr>, ident: &syn::Ident) -> String {
    given.map_or_else(|| ident.unraw().to_string(), LitStr::value)
}

/// The IDL name of a member, a branch or an enumerator: the written one
/// ([`written_name`]), checked and without the escape; an error stands at
/// the attribute's value, else at the Rust identifier.
fn identifier_of(given: Option<&LitStr>, ident: &syn::Ident) -> syn::Result<String> {
    check_identifier(
        &written_name(given, ident),
        given.map_or(ident.span(), LitStr::span),
    )
}

/// The message for a union without `discriminator = "…"` (GitHub #82).
const NO_DISCRIMINATOR: &str = "a union names the Rust type of its discriminator: \
                                `#[dds(discriminator = \"…\")]`, an integer, `bool`, `char` or a \
                                derived field-less enum; IDL declares no union without it \
                                (`union U switch (<switch_type_spec>)`, IDL 4.2 §7.4.1.4.4.4.2)";

/// The messages for `#[dds(parent)]` (GitHub #81): a second one, one with
/// another item on its field, a key member beside it, one on a type
/// parameter, and a base of another extensibility.
const PARENT_TWICE: &str = "a struct derives from one struct: one field is `#[dds(parent)]` \
                            (DDS-XTypes 1.3 §7.2.2.4.5, single inheritance)";
const PARENT_ALONE: &str = "`parent` stands alone on its field: the base is no member and takes \
                            no `key`, `optional`, `id`, `hashid`, `bound`, `name`, `with` or \
                            `idl`; its own members carry theirs (DDS-XTypes 1.3 §7.2.2.4.5)";
const PARENT_KEY: &str = "a struct with a `parent` defines no key members: its keys are its \
                          base's (DDS-XTypes 1.3 §7.2.2.4.5)";
const PARENT_PARAMETER: &str = "the `parent` of a struct is a struct of derive(DdsType), not a \
                                type parameter: the derive names its members when the program \
                                compiles";
const PARENT_EXTENSIBILITY: &str = "a struct and its `parent` have one extensibility: write the \
                                    base's `extensibility` on the derived struct (DDS-XTypes 1.3 \
                                    §7.2.2.4.5)";
const BRANCH_FIELD_ATTRIBUTE: &str = "the attributes of a union branch stand on its variant, \
                                      `#[dds(…)] V(T)`, not on its field; `parent` is for a \
                                      field of a struct";

/// The messages for variants that share a branch's IDL name and cannot be
/// one member (GitHub #96): one that is no `V(T)` or is the `default` case,
/// one without exactly one label, one of another type, one with other
/// annotations.
const SHARED_SHAPE: &str = "variants that share a branch's IDL name are each `V(T)`, one value of \
                            the branch's type: a `default` case or a `V(D, T)` is a branch of its \
                            own (GitHub #96)";
const SHARED_LABEL: &str = "a variant of a branch whose IDL name several variants share has one \
                            label, `case = label`, the discriminator it goes out under (GitHub \
                            #96)";
const SHARED_TYPE: &str = "variants that share a branch's IDL name hold one type, written alike: \
                           they are one IDL member (GitHub #96)";
const SHARED_ANNOTATIONS: &str = "variants that share a branch's IDL name give it the same `id`, \
                                  `hashid`, `bound` and `idl`, or none: they are one IDL member \
                                  (GitHub #96)";

/// The messages for `from`, `try_from` and `into` (GitHub #97): both
/// conversions for reading, one without the other, two types, a type with
/// parameters, and a `#[dds(…)]` on a field or a variant of the type.
const PROXY_FROM_TWICE: &str = "`from` or `try_from`: the type is read through one of them \
                                (GitHub #97)";
const PROXY_NO_INTO: &str = "`from` and `try_from` stand with `into` of the same type: the type \
                             is written as the type it is read as (GitHub #97)";
const PROXY_NO_FROM: &str = "`into` stands with `from` or `try_from` of the same type: the type \
                             is read as the type it is written as (GitHub #97)";
const PROXY_TWO_TYPES: &str = "`from` (or `try_from`) and `into` name one type, written alike: \
                               it is the IDL type, and a DDS type has one description (GitHub \
                               #97)";
const PROXY_GENERIC: &str = "a type with `from` and `into` takes no parameters or lifetimes: it \
                             is the one IDL type they name (GitHub #97)";
const PROXY_MEMBER_ATTRIBUTE: &str = "a type with `from` and `into` has no members of its own: \
                                      its members are those of the type they name, and a \
                                      `#[dds(…)]` on its field or variant says nothing (GitHub \
                                      #97)";

/// The message for an empty name, of a type, a member, a branch or an
/// enumerator (GitHub #95).
const EMPTY_NAME: &str = "an empty IDL name: an identifier has at least one character (IDL 4.2 \
                          §7.2.3)";

/// IDL 4.2 §7.2.3.2: one leading `_` escapes an identifier, "a purely
/// lexical convention that ONLY turns off keyword checking"; `_Track` "is
/// treated as if it were" `Track`. The IDL front end removes it
/// (`zerodds_idl_cst::identifier_name`), so the `TypeObject`, the member
/// IDs hashed from the name and a content filter know the name without
/// it; the derive removes it as well, and the description, `TYPE_NAME`,
/// the filter paths and the collision checks hold that name. The IDL text
/// escapes a name that is a keyword again (`zerodds_codec::idl`).
fn unescaped(text: &str) -> &str {
    text.strip_prefix('_').unwrap_or(text)
}

/// Whether `text` is one IDL identifier: after one leading `_`, the
/// escape ([`unescaped`]), an ASCII letter, then ASCII letters, digits and
/// `_` (IDL 4.2 §7.2.3). `_` and `__x` are none: the first is the escape
/// of nothing, the second escapes `_x`, which starts with no letter.
fn is_identifier(text: &str) -> bool {
    let mut chars = unescaped(text).chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// `name`, an IDL scoped name, without the escape of each identifier.
fn unescaped_scoped(name: &str) -> String {
    name.split("::")
        .map(unescaped)
        .collect::<Vec<&str>>()
        .join("::")
}

/// The name of a type: identifiers separated by `::` (IDL 4.2 §7.4.1.4.2,
/// rule (4), without the leading `::` of a reference); the name without
/// the escape of each identifier.
fn check_scoped_name(name: &str, span: Span) -> syn::Result<String> {
    if name.is_empty() {
        return Err(syn::Error::new(span, EMPTY_NAME));
    }
    if name.split("::").all(is_identifier) {
        Ok(unescaped_scoped(name))
    } else {
        Err(syn::Error::new(
            span,
            "an IDL scoped name: identifiers separated by `::`, as `app::Track`, each an ASCII \
             letter, then ASCII letters, digits or `_` (IDL 4.2 §7.2.3), after one leading `_`, \
             the escape of §7.2.3.2",
        ))
    }
}

/// The name of a member, a branch or an enumerator: one identifier, not
/// a scoped name; the name without the escape.
fn check_identifier(name: &str, span: Span) -> syn::Result<String> {
    if name.is_empty() {
        return Err(syn::Error::new(span, EMPTY_NAME));
    }
    if is_identifier(name) {
        Ok(unescaped(name).to_string())
    } else {
        Err(syn::Error::new(
            span,
            "an IDL identifier: an ASCII letter, then ASCII letters, digits or `_`, without `::` \
             (IDL 4.2 §7.2.3), after one leading `_`, the escape of §7.2.3.2",
        ))
    }
}

/// Returns `true` if `ty` is an [`Option`] (possibly in a [`Type::Group`] and/or [`Type::Paren`])
/// in any of the following valid forms:
///   - `Option<T>`
///   - `core::option::Option<T>`
///   - `::core::option::Option<T>`
///   - `std::option::Option<T>`
///   - `::std::option::Option<T>`
fn is_option(mut ty: &Type) -> bool {
    loop {
        ty = match ty {
            Type::Group(group) => &group.elem,
            Type::Paren(paren) => &paren.elem,
            _ => break,
        };
    }

    // syn 3 gives a type path its attributes (`attrs`); they do not
    // change which type is written. A qualified path (`<X as Y>::Option`)
    // is none of the five spellings.
    let Type::Path(syn::TypePath { qself, path, .. }) = ty else {
        return false;
    };
    if qself.is_some() {
        return false;
    }

    let segments = &path.segments;
    let segment = match segments.len() {
        1 if path.leading_colon.is_none() && segments[0].ident == "Option" => &segments[0],
        3 if (segments[0].ident == "core" || segments[0].ident == "std")
            && segments[1].ident == "option"
            && segments[2].ident == "Option" =>
        {
            &segments[2]
        }
        _ => return false,
    };

    let syn::PathArguments::AngleBracketed(bracketed) = &segment.arguments else {
        return false;
    };

    bracketed.args.len() == 1 && matches!(bracketed.args[0], syn::GenericArgument::Type(_))
}

/// The generic parameters of the derived type, and the impl headers made
/// from them.
struct Generics<'a> {
    input: &'a DeriveInput,
    /// The type and `const` parameters, by name, in declaration order.
    named: Vec<syn::Ident>,
    /// The type parameters.
    types: Vec<syn::Ident>,
    /// The lifetimes.
    lifetimes: Vec<syn::Lifetime>,
    /// `TypeArg` of each type and `const` parameter, for the name.
    args: Vec<Tokens>,
    /// The parameters of `__args`, the function that lists them.
    args_params: Vec<Tokens>,
    /// The path of `zerodds-codec` ([`codec_root`]).
    root: Tokens,
}

impl<'a> Generics<'a> {
    fn new(input: &'a DeriveInput, root: &Tokens) -> syn::Result<Self> {
        let codec = codec_of(root);
        let mut out = Self {
            root: root.clone(),
            input,
            named: Vec::new(),
            types: Vec::new(),
            lifetimes: Vec::new(),
            args: Vec::new(),
            args_params: Vec::new(),
        };
        for param in &input.generics.params {
            match param {
                GenericParam::Lifetime(lifetime) => out.lifetimes.push(lifetime.lifetime.clone()),
                GenericParam::Type(type_param) => {
                    let ident = &type_param.ident;
                    out.named.push(ident.clone());
                    out.types.push(ident.clone());
                    out.args
                        .push(quote!(#codec::TypeArg::Type(<#ident as #codec::DdsMember>::DESC)));
                    out.args_params.push(quote!(#ident: #codec::DdsMember));
                }
                GenericParam::Const(const_param) => {
                    let ident = &const_param.ident;
                    let ty = &const_param.ty;
                    out.named.push(ident.clone());
                    let kind = match ty {
                        Type::Path(path) if path.path.is_ident("bool") => {
                            quote!(#codec::TypeArg::Bool(#ident))
                        }
                        Type::Path(path) if path.path.is_ident("char") => {
                            quote!(#codec::TypeArg::Char(#ident))
                        }
                        Type::Path(path)
                            if [
                                "u8", "u16", "u32", "u64", "usize", "i8", "i16", "i32", "i64",
                                "isize",
                            ]
                            .iter()
                            .any(|name| path.path.is_ident(name)) =>
                        {
                            quote!(#codec::TypeArg::Int(#ident as i128))
                        }
                        _ => {
                            return Err(syn::Error::new(
                                ty.span(),
                                "a `const` parameter of an integer type, `bool` or `char`",
                            ));
                        }
                    };
                    out.args.push(kind);
                    out.args_params.push(quote!(const #ident: #ty));
                }
            }
        }
        Ok(out)
    }

    fn is_generic(&self) -> bool {
        !self.named.is_empty()
    }

    fn has_lifetimes(&self) -> bool {
        !self.lifetimes.is_empty()
    }

    /// The parameters as written, for an impl header.
    fn params(&self) -> Vec<&GenericParam> {
        self.input.generics.params.iter().collect()
    }

    /// The type as the impls name it: `Track<'a, T>`.
    fn self_ty(&self) -> Tokens {
        let ident = &self.input.ident;
        let (_, ty_generics, _) = self.input.generics.split_for_impl();
        quote!(#ident #ty_generics)
    }

    /// The written `where` predicates, and `extra` per type parameter.
    fn predicates(&self, extra: &impl Fn(&syn::Ident) -> Tokens) -> Vec<Tokens> {
        let mut out: Vec<Tokens> = self
            .input
            .generics
            .where_clause
            .iter()
            .flat_map(|clause| clause.predicates.iter().map(|p| quote!(#p)))
            .collect();
        for ident in &self.types {
            out.push(extra(ident));
        }
        out
    }

    /// `#[automatically_derived] impl<…> #trait for Self where …` with
    /// every type parameter a `DdsMember`.
    ///
    /// Each trait impl header carries `#[automatically_derived]` (GitHub
    /// #84). The inherent impl of `idl()` does not: rustc 1.97 warns that
    /// the attribute cannot be used on inherent impl blocks.
    fn owned_impl(&self, trait_: &Tokens, more: &[Tokens]) -> Tokens {
        let codec = codec_of(&self.root);
        let params = self.params();
        let self_ty = self.self_ty();
        let mut predicates = self.predicates(&|ident| quote!(#ident: #codec::DdsMember));
        predicates.extend(more.iter().cloned());
        quote! {
            #[automatically_derived]
            impl<#(#params),*> #trait_ for #self_ty where #(#predicates,)*
        }
    }

    /// `#[automatically_derived] impl<…> #trait for Track<'static, …>
    /// where …`: a type with lifetimes, each of them `'static`; the type
    /// and `const` parameters as written, every type parameter a
    /// `DdsMember`.
    fn static_impl(&self, trait_: &Tokens) -> Tokens {
        let codec = codec_of(&self.root);
        let ident = &self.input.ident;
        let params: Vec<&GenericParam> = self
            .input
            .generics
            .params
            .iter()
            .filter(|param| !matches!(param, GenericParam::Lifetime(_)))
            .collect();
        let args: Vec<Tokens> = self
            .input
            .generics
            .params
            .iter()
            .map(|param| match param {
                GenericParam::Lifetime(_) => quote!('static),
                GenericParam::Type(type_param) => {
                    let name = &type_param.ident;
                    quote!(#name)
                }
                GenericParam::Const(const_param) => {
                    let name = &const_param.ident;
                    quote!(#name)
                }
            })
            .collect();
        let predicates = self.predicates(&|name| quote!(#name: #codec::DdsMember));
        quote! {
            #[automatically_derived]
            impl<#(#params),*> #trait_ for #ident<#(#args),*> where #(#predicates,)*
        }
    }

    /// `#[automatically_derived] impl<'__de: 'a + …, …> #trait for Self
    /// where …` with every type parameter a `DdsMemberRead<'__de>`: the
    /// impls that read, and may lend from the bytes.
    fn read_impl(&self, trait_: &Tokens, more: &[Tokens]) -> Tokens {
        let codec = codec_of(&self.root);
        let params = self.params();
        let self_ty = self.self_ty();
        let lifetimes = &self.lifetimes;
        let de = if lifetimes.is_empty() {
            quote!('__de)
        } else {
            quote!('__de: #(#lifetimes)+*)
        };
        let mut predicates = self.predicates(&|ident| quote!(#ident: #codec::DdsMemberRead<'__de>));
        predicates.extend(more.iter().cloned());
        quote! {
            #[automatically_derived]
            impl<#de, #(#params),*> #trait_ for #self_ty where #(#predicates,)*
        }
    }

    /// The name template: the given one or the type's name with `_{P}` per
    /// parameter; every parameter must appear in it. Each identifier
    /// without its escape ([`unescaped`]).
    fn template(&self, given: Option<&LitStr>) -> syn::Result<String> {
        let ident = &self.input.ident;
        let span = given.map_or(ident.span(), LitStr::span);
        let template = match given {
            Some(name) => name.value(),
            None => {
                let mut name = written_name(None, ident);
                for param in &self.named {
                    name.push_str(&format!("_{{{param}}}"));
                }
                name
            }
        };
        // `{P}` for every parameter, nothing else in braces, and a scoped
        // name once each is replaced by an identifier part.
        let mut plain = template.clone();
        for param in &self.named {
            let placeholder = format!("{{{param}}}");
            if !plain.contains(&placeholder) {
                return Err(syn::Error::new(
                    span,
                    format!(
                        "the IDL name of a generic type names every parameter: `{placeholder}` \
                         is missing, and every instantiation would have one name"
                    ),
                ));
            }
            plain = plain.replace(&placeholder, "x");
        }
        if plain.contains('{') || plain.contains('}') {
            return Err(syn::Error::new(
                span,
                "a `{…}` in the IDL name that names no type or const parameter",
            ));
        }
        check_scoped_name(&plain, span)?;
        // `plain` has an `x` where the template has a `{P}`, so an
        // identifier of the template starts with `_` where the one checked
        // does, and the escapes removed are those checked.
        Ok(unescaped_scoped(&template))
    }

    /// `__args`, the function that lists the arguments, and the
    /// `TypeArgs` the description takes; nothing for a type without
    /// parameters.
    fn args_items(&self) -> (Tokens, Tokens) {
        if !self.is_generic() {
            return (quote!(), quote!());
        }
        let codec = codec_of(&self.root);
        let params = &self.args_params;
        let args = &self.args;
        let names: Vec<String> = self.named.iter().map(ToString::to_string).collect();
        let named = &self.named;
        (
            quote! {
                #[allow(non_snake_case)]
                fn __args<#(#params),*>() -> ::std::vec::Vec<#codec::TypeArg> {
                    ::std::vec![#(#args),*]
                }
            },
            quote! {
                .generic(#codec::TypeArgs {
                    params: &[#(#names),*],
                    values: __args::<#(#named),*>,
                })
            },
        )
    }
}

fn dds_type(input: &DeriveInput) -> syn::Result<Tokens> {
    let attrs = type_attrs(input)?;
    if let Some(proxy) = &attrs.proxy {
        return proxied(input, &attrs, proxy);
    }
    let generics = Generics::new(input, &attrs.root)?;
    // `discriminator_idl` names the IDL type of a `u8` discriminator; on
    // another discriminator, on a union that names none, and on a struct
    // or an IDL enum, which have none, it would say nothing.
    if let Some((_, span)) = attrs.discriminator_idl
        && !attrs.discriminator.as_ref().is_some_and(is_u8)
    {
        return Err(syn::Error::new(
            span,
            "`discriminator_idl` is for a union whose discriminator is a `u8` \
             (`discriminator = \"u8\"`): it names the IDL type of that `u8`, \"octet\" or \
             \"uint8\" (the default)",
        ));
    }
    match &input.data {
        Data::Struct(data) => {
            if let Some(bits) = &attrs.bit_bound {
                return Err(syn::Error::new(
                    bits.span(),
                    "`bit_bound` is for a field-less enum",
                ));
            }
            if let Some(discriminator) = &attrs.discriminator {
                return Err(syn::Error::new(
                    discriminator.span(),
                    "`discriminator` is for an enum whose variants carry data",
                ));
            }
            if let Some(span) = attrs.key {
                return Err(syn::Error::new(
                    span,
                    "`key` on a type is for a union, whose key is its discriminator; a struct's \
                     key members are its fields marked `#[dds(key)]`",
                ));
            }
            let template = generics.template(attrs.name.as_ref())?;
            let fields: Vec<&syn::Field> = match &data.fields {
                Fields::Named(fields) => fields.named.iter().collect(),
                Fields::Unit => Vec::new(),
                Fields::Unnamed(fields) => {
                    return Err(syn::Error::new(
                        fields.span(),
                        "derive(DdsType) takes a struct with named fields: the field names are \
                         the IDL member names",
                    ));
                }
            };
            structure(&attrs, &generics, &template, &fields)
        }
        Data::Enum(data) => {
            let all_unit = data
                .variants
                .iter()
                .all(|variant| matches!(variant.fields, Fields::Unit));
            if all_unit && attrs.discriminator.is_none() {
                if let Some(span) = attrs.key {
                    return Err(syn::Error::new(
                        span,
                        "`key` is for a union, whose key is its discriminator; an IDL enum has \
                         no members to be a key",
                    ));
                }
                if generics.is_generic() || generics.has_lifetimes() {
                    return Err(syn::Error::new(
                        input.generics.span(),
                        "a field-less enum is an IDL enum, which takes no parameters",
                    ));
                }
                let name = check_scoped_name(
                    &written_name(attrs.name.as_ref(), &input.ident),
                    attrs.name.as_ref().map_or(input.ident.span(), LitStr::span),
                )?;
                enumeration(input, &attrs, &name, data)
            } else {
                if let Some(bits) = &attrs.bit_bound {
                    return Err(syn::Error::new(
                        bits.span(),
                        "`bit_bound` is for a field-less enum",
                    ));
                }
                // IDL 4.2 §7.4.1.4.4.4.2, rule (50): `"union" <identifier>
                // "switch" "(" <switch_type_spec> ")"`; a union has no IDL
                // without its discriminator's type, and the derive takes
                // none for it (GitHub #82).
                let Some(discriminator) = attrs.discriminator.clone() else {
                    return Err(syn::Error::new(input.ident.span(), NO_DISCRIMINATOR));
                };
                let template = generics.template(attrs.name.as_ref())?;
                union(input, &attrs, &discriminator, &generics, &template, data)
            }
        }
        Data::Union(data) => Err(syn::Error::new(
            data.union_token.span(),
            "derive(DdsType) takes a struct or an enum",
        )),
    }
}

/// The extensibility named by the attribute: the kind's type and the
/// `zerodds_dcps::Extensibility` variant.
fn extensibility(attrs: &TypeAttrs) -> syn::Result<(Tokens, syn::Ident)> {
    let codec = codec_of(&attrs.root);
    Ok(match attrs.extensibility.as_ref() {
        None => (quote!(#codec::Appendable), format_ident!("Appendable")),
        Some((text, span)) => match text.as_str() {
            "final" => (quote!(#codec::Final), format_ident!("Final")),
            "appendable" => (quote!(#codec::Appendable), format_ident!("Appendable")),
            "mutable" => (quote!(#codec::Mutable), format_ident!("Mutable")),
            _ => {
                return Err(syn::Error::new(
                    *span,
                    "`extensibility` is \"final\", \"appendable\" or \"mutable\"",
                ));
            }
        },
    })
}

/// `.autoid(…)` and `.nested()` behind a layout constructor.
fn layout_modifiers(attrs: &TypeAttrs) -> syn::Result<Tokens> {
    let codec = codec_of(&attrs.root);
    let mut out = quote!();
    if let Some((text, span)) = &attrs.autoid {
        let autoid = match text.as_str() {
            "sequential" => quote!(#codec::AutoId::Sequential),
            "hash" => quote!(#codec::AutoId::Hash),
            _ => {
                return Err(syn::Error::new(
                    *span,
                    "`autoid` is \"sequential\" or \"hash\"",
                ));
            }
        };
        out = quote!(#out.autoid(#autoid));
    }
    if attrs.nested {
        out = quote!(#out.nested());
    }
    Ok(out)
}

/// The impls a struct and a union share: `DdsMember`, `DdsMemberRead`,
/// the `zerodds_dcps::DdsType` impl (for a type without a lifetime) and
/// `idl()`.
fn common_impls(
    generics: &Generics<'_>,
    template: &str,
    kind_value: &syn::Ident,
    nested: bool,
    field_value_body: &Tokens,
    default_body: &Tokens,
) -> Tokens {
    let root = &generics.root;
    let codec = codec_of(root);
    let private = quote!(#root::__private);
    // The impls carry bounds on the type parameters only, and the member
    // impl none that reads: a `where` bound on `Self`, or one reading at
    // `'static`, shadows the type's own impls inside the reading ones (the
    // compiler then reads every `DdsMemberRead` at `'static`).
    let member_impl = generics.owned_impl(&quote!(#codec::DdsMember), &[]);
    let read_impl = generics.read_impl(&quote!(#codec::DdsMemberRead<'__de>), &[]);
    let doc_idl = format!(
        "The IDL `{template}` stands for, with every type it reaches: what a C, C++ or other \
         vendor's peer is generated from."
    );
    let idl_impl = idl_impl(generics, &doc_idl);
    let dcps_impl = dcps_impl(
        generics,
        &quote! {
            const TYPE_NAME: &'static str = #template;
            const EXTENSIBILITY: #private::dcps::Extensibility =
                #private::dcps::Extensibility::#kind_value;
            const HAS_KEY: bool =
                #private::has_key(&<Self as #codec::DdsTypeInfo>::LAYOUT);
            const IS_NESTED: bool = #nested;
        },
    );
    quote! {
        #member_impl {
            const DESC: #codec::ValueDesc = #codec::ValueDesc::Type {
                desc: <Self as #codec::DdsTypeInfo>::LAYOUT_REF,
            };

            fn serialize_member(
                &self,
                __out: #codec::ValueSerializer<'_>,
            ) -> ::core::result::Result<(), #root::WireError> {
                __out.nested(self)
            }

            /// XTypes 1.3 Table 9: every member at its default.
            fn default_member() -> ::core::result::Result<Self, #root::WireError> {
                #default_body
            }

            fn field_value(
                &self,
                __path: ::core::option::Option<&str>,
            ) -> ::core::option::Option<#codec::FieldValue> {
                #field_value_body
            }
        }

        #read_impl {
            fn deserialize_member(
                __input: #codec::ValueDeserializer<'_, '__de>,
            ) -> ::core::result::Result<Self, #root::WireError> {
                __input.nested()
            }
        }

        #dcps_impl

        #idl_impl
    }
}

/// The inherent impl that holds `idl()`, documented by `doc`: without
/// `#[automatically_derived]`, which rustc 1.97 refuses on inherent impl
/// blocks with a warning.
fn idl_impl(generics: &Generics<'_>, doc: &str) -> Tokens {
    let root = &generics.root;
    let codec = codec_of(root);
    let self_ty = generics.self_ty();
    let params = generics.params();
    let predicates = generics.predicates(&|ident| quote!(#ident: #codec::DdsMember));
    quote! {
        impl<#(#params),*> #self_ty where #(#predicates,)* {
            #[doc = #doc]
            ///
            /// # Errors
            /// A description that does not compose, with the front end's reason.
            #[allow(dead_code)]
            pub fn idl() -> ::core::result::Result<::std::string::String, #root::ModelError> {
                #root::idl::<Self>()
            }
        }
    }
}

/// The `zerodds_dcps::DdsType` impl, with `consts` for `TYPE_NAME`,
/// `EXTENSIBILITY`, `HAS_KEY` and `IS_NESTED`; the rest goes through the
/// type's description and codec.
///
/// The DCPS impl reads into an owned `T`. A type that borrows from the
/// sample gets it for its `'static` form: the topic type a DataReader and
/// a DataWriter are of. It writes and names the type and its key; it
/// cannot be read from received octets, which `'static` borrows do not
/// outlive: a DataReader lends them (`take_loan`) and
/// `zerodds_codec::LoanExt::read_as` reads the type with its lifetime from
/// the loan. `zerodds_codec::write` writes one of any lifetime.
#[allow(clippy::too_many_lines)] // one impl, read top to bottom
fn dcps_impl(generics: &Generics<'_>, consts: &Tokens) -> Tokens {
    let root = &generics.root;
    let codec = codec_of(root);
    let private = quote!(#root::__private);
    let borrowing = generics.has_lifetimes();
    let header = if borrowing {
        generics.static_impl(&quote!(#private::dcps::DdsType))
    } else {
        let owned_reads: Vec<Tokens> = generics
            .types
            .iter()
            .map(|ident| quote!(#ident: for<'__de> #codec::DdsMemberRead<'__de>))
            .collect();
        generics.owned_impl(&quote!(#private::dcps::DdsType), &owned_reads)
    };
    let refused = quote! {
        ::core::result::Result::Err(#private::dcps::DecodeError::Invalid {
            what: "a type that borrows from the sample is read from a DataReader's \
                   take_loan with zerodds_codec::LoanExt::read_as",
        })
    };
    let decode = |encapsulation: Tokens| {
        if borrowing {
            quote!({
                let _ = bytes;
                #refused
            })
        } else {
            quote!(#private::decode(bytes, #root::Encapsulation::#encapsulation))
        }
    };
    let decode_le = decode(quote!(Xcdr2Le));
    let decode_be = decode(quote!(Xcdr2Be));
    let decode_xcdr1 = decode(quote!(Xcdr1Le));
    let decode_xcdr1_be = decode(quote!(Xcdr1Be));
    let decode_continuing = if borrowing {
        quote!({
            let _ = (bytes, offset, xcdr1);
            #refused
        })
    } else {
        quote!(#private::decode_continuing(bytes, offset, xcdr1))
    };
    let decode_key_holder = if borrowing {
        quote!({
            let _ = bytes;
            #refused
        })
    } else {
        quote!(#private::decode_key_holder_be(bytes))
    };
    // A type that borrows: its readers learn the instance from the
    // key read lent out of the body.
    let key_items = if borrowing {
        let ident = &generics.input.ident;
        let lent_args: Vec<Tokens> = generics
            .input
            .generics
            .params
            .iter()
            .map(|param| match param {
                GenericParam::Lifetime(_) => quote!('_),
                GenericParam::Type(type_param) => {
                    let name = &type_param.ident;
                    quote!(#name)
                }
                GenericParam::Const(const_param) => {
                    let name = &const_param.ident;
                    quote!(#name)
                }
            })
            .collect();
        quote! {
            const BORROWS: bool = true;

            fn key_material_from_body(
                bytes: &[u8],
                xcdr1: bool,
                big_endian: bool,
            ) -> #private::dcps::dds_type::KeyMaterialRead {
                ::core::option::Option::Some(
                    #private::key_material_from_body::<#ident<#(#lent_args),*>>(
                        bytes, xcdr1, big_endian,
                    ),
                )
            }
        }
    } else {
        // A type that owns its fields: the key read from the body by
        // the plan, so a reader that admits by key builds no value.
        quote! {
            fn key_material_from_body(
                bytes: &[u8],
                xcdr1: bool,
                big_endian: bool,
            ) -> #private::dcps::dds_type::KeyMaterialRead {
                #private::key_material_by_plan::<Self>(bytes, xcdr1, big_endian)
            }
        }
    };
    quote! {
        #header {
            #consts
            #key_items

            fn type_name() -> &'static str {
                #private::type_name::<Self>()
            }

            fn type_identifier() -> #private::types::TypeIdentifier {
                #private::type_identifier::<Self>()
            }

            fn type_object() -> ::core::option::Option<#private::types::type_object::TypeObject> {
                #private::type_object::<Self>()
            }

            fn type_object_dependencies()
                -> ::std::vec::Vec<#private::types::type_object::TypeObject>
            {
                #private::type_object_dependencies::<Self>()
            }

            fn type_component() -> ::core::option::Option<#private::types::resolve::TypeComponent> {
                #private::type_component::<Self>()
            }

            // The identity in the participant's form (wire.codec_dialect,
            // xtypes.*): the objects are formed as the program runs.
            fn type_identifier_in(
                form: #private::types::from_ast::TypeObjectForm,
            ) -> #private::types::TypeIdentifier {
                #private::type_identifier_in::<Self>(form)
            }

            fn type_object_in(
                form: #private::types::from_ast::TypeObjectForm,
            ) -> ::core::option::Option<#private::types::type_object::TypeObject> {
                #private::type_object_in::<Self>(form)
            }

            fn type_object_dependencies_in(
                form: #private::types::from_ast::TypeObjectForm,
            ) -> ::std::vec::Vec<#private::types::type_object::TypeObject> {
                #private::type_object_dependencies_in::<Self>(form)
            }

            fn type_component_in(
                form: #private::types::from_ast::TypeObjectForm,
            ) -> ::core::option::Option<#private::types::resolve::TypeComponent> {
                #private::type_component_in::<Self>(form)
            }

            fn key_holder_max_size() -> ::core::option::Option<usize> {
                #private::key_holder_max_size::<Self>()
            }

            fn encode(
                &self,
                out: &mut ::std::vec::Vec<u8>,
            ) -> ::core::result::Result<(), #private::dcps::EncodeError> {
                #private::encode(self, #root::Encapsulation::Xcdr2Le, out)
            }

            fn encode_be(
                &self,
                out: &mut ::std::vec::Vec<u8>,
            ) -> ::core::result::Result<(), #private::dcps::EncodeError> {
                #private::encode(self, #root::Encapsulation::Xcdr2Be, out)
            }

            fn decode(bytes: &[u8]) -> ::core::result::Result<Self, #private::dcps::DecodeError> {
                #decode_le
            }

            fn decode_be(bytes: &[u8]) -> ::core::result::Result<Self, #private::dcps::DecodeError> {
                #decode_be
            }

            fn encode_xcdr1(
                &self,
                out: &mut ::std::vec::Vec<u8>,
            ) -> ::core::result::Result<(), #private::dcps::EncodeError> {
                #private::encode(self, #root::Encapsulation::Xcdr1Le, out)
            }

            fn encode_xcdr1_be(
                &self,
                out: &mut ::std::vec::Vec<u8>,
            ) -> ::core::result::Result<(), #private::dcps::EncodeError> {
                #private::encode(self, #root::Encapsulation::Xcdr1Be, out)
            }

            fn decode_xcdr1(bytes: &[u8]) -> ::core::result::Result<Self, #private::dcps::DecodeError> {
                #decode_xcdr1
            }

            fn decode_xcdr1_be(
                bytes: &[u8],
            ) -> ::core::result::Result<Self, #private::dcps::DecodeError> {
                #decode_xcdr1_be
            }

            fn encode_continuing(
                &self,
                prefix: &mut ::std::vec::Vec<u8>,
                xcdr1: bool,
            ) -> ::core::result::Result<(), #private::dcps::EncodeError> {
                #private::encode_continuing(self, prefix, xcdr1)
            }

            fn decode_continuing(
                bytes: &[u8],
                offset: usize,
                xcdr1: bool,
            ) -> ::core::result::Result<Self, #private::dcps::DecodeError> {
                #decode_continuing
            }

            fn encode_key_holder_be(
                &self,
                holder: &mut #private::dcps::dds_type::PlainCdr2BeKeyHolder,
            ) {
                if <Self as #private::dcps::DdsType>::HAS_KEY {
                    #private::encode_key_holder_be(self, holder);
                }
            }

            fn decode_key_holder_be(
                bytes: &[u8],
            ) -> ::core::result::Result<Self, #private::dcps::DecodeError> {
                #decode_key_holder
            }

            fn field_value(&self, path: &str) -> ::core::option::Option<#private::dcps::FilterValue> {
                #private::field_value(
                    <Self as #codec::DdsMember>::field_value(self, ::core::option::Option::Some(path)),
                )
            }

            fn field_unselected(&self, path: &str) -> bool {
                #private::field_unselected(
                    <Self as #codec::DdsMember>::field_value(self, ::core::option::Option::Some(path)),
                )
            }
        }
    }
}

#[allow(clippy::too_many_lines)] // one expansion, read top to bottom
fn structure(
    attrs: &TypeAttrs,
    generics: &Generics<'_>,
    template: &str,
    fields: &[&syn::Field],
) -> syn::Result<Tokens> {
    let root = &attrs.root;
    let codec = codec_of(root);

    let mut member_descs = Vec::new();
    let mut member_types = Vec::new();
    let mut checks = Vec::new();
    let mut ser_calls = Vec::new();
    let mut de_steps = Vec::new();
    let mut bindings = Vec::new();
    let mut inits = Vec::new();
    let mut filter_arms = Vec::new();
    let mut withs = Vec::new();
    let mut seen_names: Vec<String> = Vec::new();
    // The fields that are members, and the one that holds the base.
    let mut own_fields: Vec<&syn::Field> = Vec::new();
    let mut parent: Option<(&syn::Ident, &Type)> = None;
    let mut keys: Vec<Span> = Vec::new();
    let simple = template
        .rfind("::")
        .map_or(template, |at| &template[at + 2..]);

    for (index, field) in fields.iter().enumerate() {
        let field_ident = field
            .ident
            .as_ref()
            .ok_or_else(|| syn::Error::new(field.span(), "a named field"))?;
        // syn 3 reads a default field value (`a: u32 = 5`, Rust's
        // `default_field_values`). The derive has no IDL for it: it writes
        // no `@default` (IDL 4.2 §8.3.3.1), and a member's default stays its
        // type's (DDS-XTypes 1.3 Table 9), so the value would be lost.
        if let Some((eq_token, value)) = &field.default {
            return Err(syn::Error::new_spanned(
                quote!(#eq_token #value),
                "a default field value, which derive(DdsType) does not carry: it writes no IDL \
                 @default (IDL 4.2 §8.3.3.1), and a member's default is its type's (DDS-XTypes \
                 1.3 Table 9)",
            ));
        }
        let fa = field_attrs(field)?;
        // GitHub #81: the field that holds the base, `struct Name : Base`
        // (DDS-XTypes 1.3 §7.2.2.4.5); no member of its own.
        if let Some(span) = fa.parent {
            if parent.is_some() {
                return Err(syn::Error::new(span, PARENT_TWICE));
            }
            if fa.key
                || fa.optional
                || fa.id.is_some()
                || fa.hashid.is_some()
                || fa.bound.is_some()
                || fa.name.is_some()
                || fa.with.is_some()
                || fa.u8_idl.is_some()
            {
                return Err(syn::Error::new(span, PARENT_ALONE));
            }
            if let Type::Path(path) = &field.ty
                && path.qself.is_none()
                && generics.types.iter().any(|param| path.path.is_ident(param))
            {
                return Err(syn::Error::new(field.ty.span(), PARENT_PARAMETER));
            }
            parent = Some((field_ident, &field.ty));
            continue;
        }
        if fa.key {
            keys.push(field_ident.span());
        }
        own_fields.push(field);
        // Without the escape: `_x` and `x` are one name (IDL 4.2
        // §7.2.3.2), and the collisions are of that name.
        let member_name = identifier_of(fa.name.as_ref(), field_ident)?;
        if member_name.eq_ignore_ascii_case(simple) {
            return Err(syn::Error::new(
                field_ident.span(),
                "a member named like its struct, which IDL 4.2 §7.5 refuses: the struct's \
                 name is declared in its own scope",
            ));
        }
        if seen_names
            .iter()
            .any(|seen| seen.eq_ignore_ascii_case(&member_name))
        {
            return Err(syn::Error::new(
                field_ident.span(),
                "two members with one IDL name, compared without case (IDL 4.2 §7.2.3.1) and \
                 without the escape `_` (§7.2.3.2)",
            ));
        }
        seen_names.push(member_name.clone());
        let ty = &field.ty;
        if fa.optional && !is_option(ty) {
            return Err(syn::Error::new(
                ty.span(),
                "`optional` is on an `Option<T>` field: the `Option` is what makes the member \
                 @optional",
            ));
        }
        if fa.optional && !generics.is_generic() && !generics.has_lifetimes() {
            checks.push(quote! {
                const _: () = ::core::assert!(
                    ::core::matches!(
                        <#ty as #codec::DdsMember>::DESC,
                        #codec::ValueDesc::Optional { .. }
                    ),
                    "`optional` is on a field whose type is not `Option<T>`"
                );
            });
        }
        if fa.key && is_option(ty) {
            return Err(syn::Error::new(
                ty.span(),
                "a @key member cannot be @optional (XTypes 1.3 §7.2.2.4.4.4.8)",
            ));
        }
        // DDS-XTypes 1.3 §7.2.2.4.4.4.8: "Key members shall never be
        // optional." `is_option` reads the type as it is written; the
        // member's `DESC` is what makes it @optional, and for a type
        // without parameters or lifetimes the compiler holds a key member
        // to it, so an alias or a re-export of `Option` does not compile
        // either. A generic type or one with a lifetime has no such
        // constant; the IDL front end refuses `@key` with `@optional` when
        // its model is built.
        if fa.key && !generics.is_generic() && !generics.has_lifetimes() {
            let member_ty = match &fa.with {
                Some(adapter) => quote!(#codec::With<#adapter, #ty>),
                None => quote!(#ty),
            };
            let message = "`key` is on a field whose type is an `Option`: key members shall \
                           never be optional (DDS-XTypes 1.3 §7.2.2.4.4.4.8)";
            checks.push(quote! {
                const _: () = ::core::assert!(
                    !::core::matches!(
                        <#member_ty as #codec::DdsMember>::DESC,
                        #codec::ValueDesc::Optional { .. }
                    ),
                    #message
                );
            });
        }

        let mut desc = quote!(#codec::MemberDesc::new(#member_name));
        if fa.key {
            desc = quote!(#desc.key());
        }
        if let Some(id) = &fa.id {
            desc = quote!(#desc.id(#id));
        }
        match &fa.hashid {
            Some(Some(text)) => desc = quote!(#desc.hash_id(#codec::HashId::Text(#text))),
            Some(None) => desc = quote!(#desc.hash_id(#codec::HashId::Name)),
            None => {}
        }
        if let Some(bound) = &fa.bound {
            desc = quote!(#desc.bound(#bound));
        }
        if let Some(said) = fa.u8_idl {
            let method = said.method();
            desc = quote!(#desc.#method());
        }
        member_descs.push(desc);

        let binding = format_ident!("__field{}", index);
        withs.push(fa.with.is_some());
        match &fa.with {
            Some(adapter) => {
                member_types.push(quote!(#codec::With<#adapter, #ty>));
                ser_calls.push(quote!(.member_with(&self.#field_ident)?));
                de_steps.push(quote!(let (#binding, __input) = __input.member_with()?;));
                inits.push(quote!(#field_ident: #binding));
                bindings.push(binding.clone());
                filter_arms.push(quote! {
                    #member_name => #codec::with_field_value::<#adapter, #ty>(&self.#field_ident, __rest),
                });
            }
            None => {
                member_types.push(quote!(#ty));
                ser_calls.push(quote!(.member(&self.#field_ident)?));
                de_steps.push(quote!(let (#binding, __input) = __input.member()?;));
                inits.push(quote!(#field_ident: #binding));
                bindings.push(binding.clone());
                filter_arms.push(quote! {
                    #member_name => <#ty as #codec::DdsMember>::field_value(&self.#field_ident, __rest),
                });
            }
        }
    }

    // DDS-XTypes 1.3 §7.2.2.4.5: "The derived type does not define any key
    // fields."
    if let (Some(_), Some(key)) = (parent, keys.first()) {
        return Err(syn::Error::new(*key, PARENT_KEY));
    }
    // The struct's own member types, followed by `()` or by the members
    // after them (`__N`, inside a struct that derives from this one).
    let own_list = |tail: Tokens| {
        member_types
            .iter()
            .rev()
            .fold(tail, |rest, ty| quote!((#ty, #rest)))
    };
    let own_members = own_list(quote!(()));
    // The members as the wire carries them: the base's, then the own
    // (§7.4.1.1.5.1).
    let members_list = match parent {
        Some((_, base)) => quote! {
            <<#base as #codec::DdsTypeInfo>::Members as #codec::MemberList>::Append<#own_members>
        },
        None => own_members.clone(),
    };
    let (kind_ty, kind_value) = extensibility(attrs)?;
    let mutable = kind_value == "Mutable";
    let modifiers = layout_modifiers(attrs)?;
    let (args_fn, generic) = generics.args_items();
    let base_desc = match parent {
        Some((_, base)) => quote!(.base(<#base as #codec::DdsTypeInfo>::LAYOUT_REF)),
        None => quote!(),
    };
    let layout = quote! {
        #codec::TypeDesc::structure::<#members_list, #kind_ty>(#template, __MEMBERS)
            #modifiers #base_desc #generic
    };
    // DDS-XTypes 1.3 §7.2.2.4.5: the base is a structure, and "has the same
    // extensibility kind"; held when the program compiles for a type
    // without parameters or lifetimes, at the field's type (a type that is
    // no `DdsBase` with that trait's message), and for every type by the
    // impls that name `DdsBase`, by `DdsTypeInfo::CHECK` and by the IDL
    // front end.
    if let Some((_, base)) = parent
        && !generics.is_generic()
        && !generics.has_lifetimes()
    {
        checks.push(quote::quote_spanned! {base.span()=>
            const _: fn() = || {
                fn __parent_is_a_struct<__P: #codec::DdsBase>() {}
                __parent_is_a_struct::<#base>();
            };
        });
        checks.push(quote::quote_spanned! {base.span()=>
            const _: () = ::core::assert!(
                ::core::matches!(
                    <#base as #codec::DdsTypeInfo>::LAYOUT.kind,
                    #codec::TypeKind::Struct {
                        extensibility: #codec::Extensibility::#kind_value,
                        ..
                    }
                ),
                #PARENT_EXTENSIBILITY
            );
        });
    }
    // The base's value and the field that holds it, where there is one.
    let (parent_init, parent_default) = match parent {
        Some((ident, base)) => (
            quote!(#ident: __parent,),
            quote!(#ident: <#base as #codec::DdsMember>::default_member()?,),
        ),
        None => (quote!(), quote!()),
    };
    let unwrapped: Vec<Tokens> = own_fields
        .iter()
        .zip(&bindings)
        .zip(&withs)
        .map(|((field, binding), with)| {
            let field_ident = &field.ident;
            if *with {
                quote!(#field_ident: #binding.into_inner())
            } else {
                quote!(#field_ident: #binding)
            }
        })
        .collect();

    let deserialize_body = if mutable {
        // One typed slot per member, filled in the order the stream names
        // them; a `With` member arrives wrapped. The base's come first.
        let pattern = bindings
            .iter()
            .rev()
            .fold(quote!(()), |rest, binding| quote!((#binding, #rest)));
        match parent {
            Some((_, base)) => quote! {
                let __slots = __input.deserialize_mutable::<Self>()?;
                let (__values, __finish) = __slots.values()?;
                let (__parent, #pattern) =
                    <#base as #codec::DdsBase>::from_values::<#own_members>(__values)?;
                ::core::result::Result::Ok(__finish.with(Self { #parent_init #(#unwrapped),* }))
            },
            None => quote! {
                let __slots = __input.deserialize_mutable::<Self>()?;
                let (#pattern, __finish) = __slots.values()?;
                ::core::result::Result::Ok(__finish.with(Self { #(#unwrapped),* }))
            },
        }
    } else {
        let read_base = match parent {
            Some((_, base)) => quote! {
                let (__parent, __input) =
                    <#base as #codec::DdsBaseRead<'__de>>::deserialize_base::<#own_members>(__input)?;
            },
            None => quote!(),
        };
        quote! {
            let __input = __input.deserialize_struct::<Self>()?;
            #read_base
            #(#de_steps)*
            let __finish = __input.end()?;
            ::core::result::Result::Ok(__finish.with(Self { #parent_init #(#inits),* }))
        }
    };
    let write_base = |tail: Tokens| match parent {
        Some((ident, base)) => quote! {
            let __out = <#base as #codec::DdsBase>::serialize_base::<#tail>(&self.#ident, __out)?;
        },
        None => quote!(),
    };
    let write_base_own = write_base(own_members.clone());
    // A filter path the struct's own members do not take is its base's.
    let filter_rest = match parent {
        Some((ident, base)) => quote! {
            <#base as #codec::DdsMember>::field_value(
                &self.#ident,
                ::core::option::Option::Some(__path),
            )
        },
        None => quote!(::core::option::Option::None),
    };
    let codec_impls = if attrs.manual {
        quote!()
    } else {
        let serialize_header = generics.owned_impl(&quote!(#codec::DdsSerialize), &[]);
        let deserialize_header = generics.read_impl(&quote!(#codec::DdsDeserialize<'__de>), &[]);
        quote! {
            #serialize_header {
                fn serialize(
                    &self,
                    __out: #codec::DdsSerializer<'_>,
                ) -> ::core::result::Result<#codec::Serialized, #root::WireError> {
                    let __out = __out.serialize_struct::<Self>()?;
                    #write_base_own
                    __out
                        #(#ser_calls)*
                        .end()
                }
            }

            #deserialize_header {
                fn deserialize(
                    __input: #codec::DdsDeserializer<'_, '__de>,
                ) -> ::core::result::Result<#codec::Decoded<Self>, #root::WireError> {
                    #deserialize_body
                }
            }
        }
    };
    let field_value_body = quote! {
        let __path = __path?;
        let (__head, __rest) = match __path.split_once('.') {
            ::core::option::Option::Some((__head, __rest)) => {
                (__head, ::core::option::Option::Some(__rest))
            }
            ::core::option::Option::None => (__path, ::core::option::Option::None),
        };
        match __head {
            #(#filter_arms)*
            _ => #filter_rest,
        }
    };
    let defaults: Vec<Tokens> = own_fields
        .iter()
        .zip(&member_types)
        .zip(&withs)
        .map(|((field, member_ty), with)| {
            let field_ident = &field.ident;
            if *with {
                quote!(#field_ident: <#member_ty as #codec::DdsMember>::default_member()?.into_inner())
            } else {
                quote!(#field_ident: <#member_ty as #codec::DdsMember>::default_member()?)
            }
        })
        .collect();
    let default_body = quote!(::core::result::Result::Ok(Self { #parent_default #(#defaults),* }));
    let info_header = generics.owned_impl(&quote!(#codec::DdsTypeInfo), &[]);
    // As a base of another struct (GitHub #81): the members, the own
    // base's first, inside the derived struct's serializer and
    // deserializer, which go on with its own (`__N`).
    let own_tail = own_list(quote!(__N));
    let write_base_tail = write_base(own_tail.clone());
    let (read_base_tail, values_base_tail) = match parent {
        Some((_, base)) => (
            quote! {
                let (__parent, __input) =
                    <#base as #codec::DdsBaseRead<'__de>>::deserialize_base::<#own_tail>(__input)?;
            },
            quote! {
                let (__parent, __values) =
                    <#base as #codec::DdsBase>::from_values::<#own_tail>(__values)?;
            },
        ),
        None => (quote!(), quote!()),
    };
    let rest_pattern = bindings
        .iter()
        .rev()
        .fold(quote!(__rest), |rest, binding| quote!((#binding, #rest)));
    // The own members onto the serializer the base left, where there are
    // any.
    let write_own_tail = if ser_calls.is_empty() {
        quote!()
    } else {
        quote!(let __out = __out #(#ser_calls)*;)
    };
    let members_of = quote!(<Self as #codec::DdsTypeInfo>::Members);
    let appended = quote!(<#members_of as #codec::MemberList>::Append<__N>);
    let base_header = generics.owned_impl(&quote!(#codec::DdsBase), &[]);
    let base_read_header = generics.read_impl(&quote!(#codec::DdsBaseRead<'__de>), &[]);
    let base_impls = quote! {
        #base_header {
            fn serialize_base<'__a, '__v, __N: #codec::MemberList>(
                &'__v self,
                __out: #codec::StructSerializer<'__a, '__v, #appended>,
            ) -> ::core::result::Result<
                #codec::StructSerializer<'__a, '__v, __N>,
                #root::WireError,
            > {
                #write_base_tail
                #write_own_tail
                ::core::result::Result::Ok(__out)
            }

            fn from_values<__N: #codec::MemberList>(
                __values: <#appended as #codec::MemberList>::Values,
            ) -> ::core::result::Result<
                (Self, <__N as #codec::MemberList>::Values),
                #root::WireError,
            > {
                #values_base_tail
                let #rest_pattern = __values;
                ::core::result::Result::Ok((Self { #parent_init #(#unwrapped),* }, __rest))
            }
        }

        #base_read_header {
            fn deserialize_base<'__r, __N: #codec::MemberList>(
                __input: #codec::StructDeserializer<'__r, '__de, #appended>,
            ) -> ::core::result::Result<
                (Self, #codec::StructDeserializer<'__r, '__de, __N>),
                #root::WireError,
            > {
                #read_base_tail
                #(#de_steps)*
                ::core::result::Result::Ok((Self { #parent_init #(#inits),* }, __input))
            }
        }
    };
    let common = common_impls(
        generics,
        template,
        &kind_value,
        attrs.nested,
        &field_value_body,
        &default_body,
    );

    Ok(quote! {
        const _: () = {
            const __MEMBERS: &[#codec::MemberDesc] = &[#(#member_descs),*];

            #args_fn

            #(#checks)*

            #info_header {
                type Members = #members_list;
                type Extensibility = #kind_ty;
                const LAYOUT: #codec::TypeDesc = #layout;
            }

            #codec_impls

            #base_impls

            #common
        };
    })
}

/// The type-level index of branch `index`: `Here`, `There<Here>`, ….
fn branch_index(codec: &Tokens, index: usize) -> Tokens {
    let mut out = quote!(#codec::Here);
    for _ in 0..index {
        out = quote!(#codec::There<#out>);
    }
    out
}

/// The shape of one variant of a union that holds a member.
enum Shape<'a> {
    /// `V(T)`: the branch member.
    Member(&'a Type),
    /// `V(D, T)`: the discriminator it was read with, then the member.
    Carried(&'a Type),
}

/// The `CaseDesc` of one branch: its IDL name, the function of its
/// labels, and what its variant says: `default`, `id`, `hashid`, `bound`,
/// `idl`.
fn case_desc(codec: &Tokens, name: &str, label_fn: &syn::Ident, va: &VariantAttrs) -> Tokens {
    let mut case = quote!(#codec::CaseDesc::new(#name, #label_fn));
    if va.default {
        case = quote!(#case.default_case());
    }
    if let Some(id) = &va.id {
        case = quote!(#case.id(#id));
    }
    match &va.hashid {
        Some(Some(text)) => case = quote!(#case.hash_id(#codec::HashId::Text(#text))),
        Some(None) => case = quote!(#case.hash_id(#codec::HashId::Name)),
        None => {}
    }
    if let Some(bound) = &va.bound {
        case = quote!(#case.bound(#bound));
    }
    if let Some(said) = va.u8_idl {
        let method = said.method();
        case = quote!(#case.#method());
    }
    case
}

/// Variants that share one branch by its IDL name (GitHub #96): the
/// branch's type, and each variant with the label it goes out under.
struct Shared<'a> {
    ty: &'a Type,
    variants: Vec<(&'a syn::Ident, &'a Expr)>,
}

/// The annotations a variant gives its branch, comparable between the
/// variants of one branch: `id`, `hashid`, `bound`, `idl`.
type Annotations = (
    Option<String>,
    Option<Option<String>>,
    Option<String>,
    Option<U8Idl>,
);

fn annotations_of(va: &VariantAttrs) -> Annotations {
    (
        va.id.as_ref().map(|id| id.base10_digits().to_string()),
        va.hashid
            .as_ref()
            .map(|text| text.as_ref().map(LitStr::value)),
        va.bound
            .as_ref()
            .map(|bound| bound.base10_digits().to_string()),
        va.u8_idl,
    )
}

/// GitHub #96: the variants of one IDL name are one member of the union
/// with the labels of all of them (`case B: case C: case D: string bcd;`),
/// when each is `V(T)` with one `case = label`, of one type as written and
/// with the same `id`, `hashid`, `bound` and `idl` (all or none). A
/// variant goes out under its label, and each label reads back as its
/// variant. A refusal stands at the first variant that is not so.
fn shared_branch<'a>(
    variants: impl IntoIterator<Item = (&'a syn::Variant, &'a VariantAttrs)>,
) -> syn::Result<Shared<'a>> {
    let mut first: Option<(&'a Type, String, Annotations)> = None;
    let mut out = Vec::new();
    for (variant, va) in variants {
        let ident = &variant.ident;
        let member = match &variant.fields {
            Fields::Unnamed(fields) if fields.unnamed.len() == 1 && !va.default => {
                fields.unnamed.first()
            }
            _ => None,
        };
        let Some(member) = member else {
            return Err(syn::Error::new(ident.span(), SHARED_SHAPE));
        };
        let Some([label]) = va.labels.as_deref() else {
            return Err(syn::Error::new(ident.span(), SHARED_LABEL));
        };
        let written = member.ty.to_token_stream().to_string();
        let annotations = annotations_of(va);
        match &first {
            None => first = Some((&member.ty, written, annotations)),
            Some((_, ty, _)) if *ty != written => {
                return Err(syn::Error::new(member.ty.span(), SHARED_TYPE));
            }
            Some((_, _, given)) if *given != annotations => {
                return Err(syn::Error::new(ident.span(), SHARED_ANNOTATIONS));
            }
            Some(_) => {}
        }
        out.push((ident, label));
    }
    first
        .map(|(ty, _, _)| Shared { ty, variants: out })
        .ok_or_else(|| syn::Error::new(Span::call_site(), SHARED_SHAPE))
}

#[allow(clippy::too_many_lines)] // one expansion, read top to bottom
fn union(
    input: &DeriveInput,
    attrs: &TypeAttrs,
    discriminator: &Type,
    generics: &Generics<'_>,
    template: &str,
    data: &syn::DataEnum,
) -> syn::Result<Tokens> {
    let root = &attrs.root;
    let codec = codec_of(root);
    let simple = template
        .rfind("::")
        .map_or(template, |at| &template[at + 2..]);

    let mut cases = Vec::new();
    let mut label_fns = Vec::new();
    let mut branch_types = Vec::new();
    let mut serialize_arms = Vec::new();
    let mut deserialize_arms = Vec::new();
    let mut field_arms = Vec::new();
    let mut branch_names = Vec::new();
    let mut no_member_arm = None;
    // Variants without a member, each one discriminator value:
    // `#[dds(case = label)] V`.
    let mut unit_variants: Vec<(syn::Ident, syn::Expr)> = Vec::new();
    let mut seen_names: Vec<String> = Vec::new();
    let mut defaults = 0usize;
    // XTypes 1.3 Table 9 for a union: the discriminator's default, and the
    // member it selects at its own default.
    let mut default_by_label = Vec::new();
    let mut default_case = None;

    // Each variant as written, and the IDL name of each that holds a
    // branch: variants of one name share its branch (GitHub #96).
    let read = data
        .variants
        .iter()
        .map(|variant| Ok((variant, variant_attrs(variant)?)))
        .collect::<syn::Result<Vec<_>>>()?;
    let mut names: Vec<Option<String>> = Vec::with_capacity(read.len());
    for (variant, va) in &read {
        names.push(match &variant.fields {
            // Without the escape, as a member's (IDL 4.2 §7.2.3.2).
            Fields::Unnamed(_) if !va.no_member => {
                Some(identifier_of(va.name.as_ref(), &variant.ident)?)
            }
            _ => None,
        });
    }

    for (position, (variant, va)) in read.iter().enumerate() {
        let variant_ident = &variant.ident;
        if let Some(value) = &va.value {
            return Err(syn::Error::new(
                value.span(),
                "`value` is for an enumerator; a union branch takes `case`",
            ));
        }
        let fields: Vec<&syn::Field> = match &variant.fields {
            Fields::Unnamed(fields) => {
                // An attribute on a branch's field would say nothing: the
                // branch's are on its variant (GitHub #81 for `parent`).
                if let Some(attr) = fields
                    .unnamed
                    .iter()
                    .flat_map(|field| &field.attrs)
                    .find(|attr| attr.path().is_ident("dds"))
                {
                    return Err(syn::Error::new(attr.span(), BRANCH_FIELD_ATTRIBUTE));
                }
                fields.unnamed.iter().collect()
            }
            // A discriminator value that selects no member (IDL 4.2
            // §7.4.1.4.4.4): it goes out alone, and the union's type
            // declares no branch for it.
            Fields::Unit => {
                let labels = va.labels.clone().unwrap_or_default();
                let extra = va.default
                    || va.no_member
                    || va.id.is_some()
                    || va.hashid.is_some()
                    || va.name.is_some()
                    || va.bound.is_some()
                    || va.u8_idl.is_some();
                let [label] = labels.as_slice() else {
                    return Err(syn::Error::new(
                        variant.span(),
                        "a variant without a member is one discriminator value: \
                         `#[dds(case = label)] V`; for several, `#[dds(no_member)] V(D)`; a branch \
                         with a member is `V(T)` or `V(D, T)`",
                    ));
                };
                if extra {
                    return Err(syn::Error::new(
                        variant.span(),
                        "a variant without a member takes `case` only: it declares no branch",
                    ));
                }
                unit_variants.push((variant_ident.clone(), label.clone()));
                serialize_arms.push(quote! {
                    Self::#variant_ident => {
                        let __d: #discriminator = #label;
                        __union.no_member(&__d)
                    }
                });
                field_arms.push(quote! {
                    Self::#variant_ident => {
                        if __head == "#discriminator" {
                            let __d: #discriminator = #label;
                            return match __rest {
                                ::core::option::Option::None => #codec::DdsMember::field_value(&__d, ::core::option::Option::None),
                                ::core::option::Option::Some(_) => ::core::option::Option::None,
                            };
                        }
                    }
                });
                default_by_label.push(quote! {
                    if <#discriminator as #codec::Discriminator>::label(&(#label)) == __label {
                        return ::core::result::Result::Ok(Self::#variant_ident);
                    }
                });
                continue;
            }
            Fields::Named(fields) => {
                return Err(syn::Error::new(
                    fields.span(),
                    "a union branch is `V(T)` or `V(D, T)`: an IDL branch holds one member, and \
                     a struct of several is a derived struct as `T`",
                ));
            }
        };
        if va.no_member {
            if fields.len() != 1 || va.labels.is_some() || va.default {
                return Err(syn::Error::new(
                    variant.span(),
                    "`no_member` is on a variant `V(D)` without `case` or `default`",
                ));
            }
            if no_member_arm.is_some() {
                return Err(syn::Error::new(variant.span(), "one `no_member` variant"));
            }
            no_member_arm = Some(variant_ident.clone());
            field_arms.push(quote! {
                Self::#variant_ident(__d) => {
                    if __head == "#discriminator" {
                        return match __rest {
                            ::core::option::Option::None => #codec::DdsMember::field_value(__d, ::core::option::Option::None),
                            ::core::option::Option::Some(_) => ::core::option::Option::None,
                        };
                    }
                }
            });
            continue;
        }
        let shape = match fields.as_slice() {
            [member] => Shape::Member(&member.ty),
            [_, member] => Shape::Carried(&member.ty),
            _ => {
                return Err(syn::Error::new(
                    variant.fields.span(),
                    "a union branch is `V(T)` or `V(D, T)`",
                ));
            }
        };
        // Without the escape, as a member's (IDL 4.2 §7.2.3.2).
        let branch_name = identifier_of(va.name.as_ref(), variant_ident)?;
        // GitHub #96: the variants of one IDL name are one branch, written
        // where the first of them stands.
        let sharing: Vec<usize> = names
            .iter()
            .enumerate()
            .filter(|(_, name)| name.as_deref() == Some(branch_name.as_str()))
            .map(|(at, _)| at)
            .collect();
        if sharing.first().is_some_and(|first| *first != position) {
            continue;
        }
        if branch_name.eq_ignore_ascii_case(simple) {
            return Err(syn::Error::new(
                variant_ident.span(),
                "a branch named like its union, which IDL 4.2 §7.5 refuses",
            ));
        }
        if seen_names
            .iter()
            .any(|seen| seen.eq_ignore_ascii_case(&branch_name))
        {
            return Err(syn::Error::new(
                variant_ident.span(),
                "two branches with one IDL name, compared without case (IDL 4.2 §7.2.3.1) and \
                 without the escape `_` (§7.2.3.2)",
            ));
        }
        seen_names.push(branch_name.clone());
        branch_names.push(branch_name.clone());

        if sharing.len() > 1 {
            let shared = shared_branch(
                sharing
                    .iter()
                    .filter_map(|at| read.get(*at))
                    .map(|(variant, va)| (*variant, va)),
            )?;
            let index = branch_types.len();
            let label_fn = format_ident!("__labels{}", index);
            let index_ty = branch_index(&codec, index);
            let label_values: Vec<Tokens> = shared
                .variants
                .iter()
                .map(|(_, label)| quote!(<#discriminator as #codec::Discriminator>::label(&(#label))))
                .collect();
            // The labels in the order of the variants, as IDL declares a
            // case's labels: the IDL route keeps that order in `label_seq`
            // (`zerodds_types::from_ast`), and so does Eclipse Cyclone DDS's
            // idlc (`descriptor_type_meta.c`, `label_seq` filled in the
            // order of the case labels). DDS-XTypes 1.3 Annex B comments
            // `UnionCaseLabelSeq` "Ordered by their values"; neither route
            // sorts, and a derived type sorted on its own would differ from
            // the same IDL (projector #16052).
            label_fns.push(quote! {
                fn #label_fn() -> ::std::vec::Vec<i128> {
                    ::std::vec![#(#label_values),*]
                }
            });
            let member_ty = shared.ty;
            branch_types.push(member_ty.clone());
            cases.push(case_desc(&codec, &branch_name, &label_fn, va));
            let mut reads = Vec::new();
            for (ident, label) in &shared.variants {
                default_by_label.push(quote! {
                    if <#discriminator as #codec::Discriminator>::label(&(#label)) == __label {
                        return ::core::result::Result::Ok(Self::#ident(
                            <#member_ty as #codec::DdsMember>::default_member()?,
                        ));
                    }
                });
                field_arms.push(quote! {
                    Self::#ident(__v) => {
                        if __head == "#discriminator" {
                            let __d: &#discriminator = &(#label);
                            return match __rest {
                                ::core::option::Option::None => #codec::DdsMember::field_value(__d, ::core::option::Option::None),
                                ::core::option::Option::Some(_) => ::core::option::Option::None,
                            };
                        }
                        if __head == #branch_name {
                            return #codec::DdsMember::field_value(__v, __rest);
                        }
                    }
                });
                // A variant goes out under its own label.
                serialize_arms.push(quote! {
                    Self::#ident(__v) => {
                        let __d: #discriminator = #label;
                        __union.branch::<#index_ty>(&__d, __v)
                    }
                });
                reads.push(quote! {
                    if __label == <#discriminator as #codec::Discriminator>::label(&(#label)) {
                        return ::core::result::Result::Ok(__finish.with(Self::#ident(__v)));
                    }
                });
            }
            // Each label reads back as the variant that names it; the plan
            // selected the branch by these labels.
            deserialize_arms.push(quote! {
                ::core::option::Option::Some(#index) => {
                    let (__d, __v, __finish) = __input.branch::<#index_ty>()?;
                    let __label = <#discriminator as #codec::Discriminator>::label(&__d);
                    #(#reads)*
                    let _ = (__v, __finish);
                    ::core::result::Result::Err(#root::WireError::refused(
                        0,
                        "a label of one of the variants that share the branch",
                    ))
                }
            });
            continue;
        }

        if va.default {
            defaults += 1;
        }

        let index = branch_types.len();
        let label_fn = format_ident!("__labels{}", index);
        // The labels: the written ones, or one past the highest so far.
        let explicit = va.labels.clone().unwrap_or_default();
        let label_body = if !explicit.is_empty() {
            let values: Vec<Tokens> = explicit
                .iter()
                .map(|label| quote!(<#discriminator as #codec::Discriminator>::label(&(#label))))
                .collect();
            quote!(::std::vec![#(#values),*])
        } else if va.default {
            quote!(::std::vec::Vec::new())
        } else if index == 0 {
            quote!(::std::vec![0])
        } else {
            let earlier: Vec<syn::Ident> =
                (0..index).map(|k| format_ident!("__labels{}", k)).collect();
            quote! {
                let __earlier: ::std::vec::Vec<i128> =
                    [#(#earlier()),*].into_iter().flatten().collect();
                ::std::vec![__earlier.into_iter().max().map_or(0, |__m| __m + 1)]
            }
        };
        label_fns.push(quote! {
            fn #label_fn() -> ::std::vec::Vec<i128> { #label_body }
        });
        let several = explicit.len() > 1 || va.default;
        let member_ty = match shape {
            Shape::Member(ty) => {
                if several {
                    return Err(syn::Error::new(
                        variant.fields.span(),
                        "a case with several labels, or the `default:` case, holds the \
                         discriminator it was read with: `V(D, T)`",
                    ));
                }
                ty
            }
            Shape::Carried(ty) => ty,
        };
        branch_types.push(member_ty.clone());
        cases.push(case_desc(&codec, &branch_name, &label_fn, va));

        let member_default = quote!(<#member_ty as #codec::DdsMember>::default_member()?);
        let constructed = match shape {
            Shape::Carried(_) => quote!(Self::#variant_ident(__d, #member_default)),
            Shape::Member(_) => quote!(Self::#variant_ident(#member_default)),
        };
        if va.default {
            default_case = Some(constructed);
        } else {
            default_by_label.push(quote! {
                if #label_fn().contains(&__label) {
                    return ::core::result::Result::Ok(#constructed);
                }
            });
        }

        let index_ty = branch_index(&codec, index);
        // DDS-XTypes 1.4 Beta 1 §7.6.7.1: a branch by its name, the
        // discriminator by `#discriminator`.
        let field_discriminator = match (&shape, explicit.first()) {
            (Shape::Carried(_), _) => quote!(let __d: &#discriminator = __d;),
            (Shape::Member(_), Some(label)) => {
                quote!(let __d: &#discriminator = &(#label);)
            }
            (Shape::Member(_), None) => quote! {
                let __owned: #discriminator = #label_fn()
                    .first()
                    .copied()
                    .and_then(<#discriminator as #codec::Discriminator>::from_label)?;
                let __d: &#discriminator = &__owned;
            },
        };
        let field_pattern = match shape {
            Shape::Carried(_) => quote!(Self::#variant_ident(__d, __v)),
            Shape::Member(_) => quote!(Self::#variant_ident(__v)),
        };
        field_arms.push(quote! {
            #field_pattern => {
                if __head == "#discriminator" {
                    #field_discriminator
                    return match __rest {
                        ::core::option::Option::None => #codec::DdsMember::field_value(__d, ::core::option::Option::None),
                        ::core::option::Option::Some(_) => ::core::option::Option::None,
                    };
                }
                if __head == #branch_name {
                    return #codec::DdsMember::field_value(__v, __rest);
                }
            }
        });
        match shape {
            Shape::Carried(_) => {
                serialize_arms.push(quote! {
                    Self::#variant_ident(__d, __v) => __union.branch::<#index_ty>(__d, __v),
                });
                deserialize_arms.push(quote! {
                    ::core::option::Option::Some(#index) => {
                        let (__d, __v, __finish) = __input.branch::<#index_ty>()?;
                        ::core::result::Result::Ok(__finish.with(Self::#variant_ident(__d, __v)))
                    }
                });
            }
            Shape::Member(_) => {
                // One label: a written one is an expression of the
                // discriminator type, checked by the compiler; a counted
                // one is converted from its value.
                let discriminator_value = match explicit.first() {
                    Some(label) => quote!(let __d: #discriminator = #label;),
                    None => quote! {
                        let __d: #discriminator = #label_fn()
                            .first()
                            .copied()
                            .and_then(<#discriminator as #codec::Discriminator>::from_label)
                            .ok_or_else(|| #root::WireError::refused(
                                0,
                                "a counted label the discriminator type holds",
                            ))?;
                    },
                };
                serialize_arms.push(quote! {
                    Self::#variant_ident(__v) => {
                        #discriminator_value
                        __union.branch::<#index_ty>(&__d, __v)
                    }
                });
                deserialize_arms.push(quote! {
                    ::core::option::Option::Some(#index) => {
                        let (_, __v, __finish) = __input.branch::<#index_ty>()?;
                        ::core::result::Result::Ok(__finish.with(Self::#variant_ident(__v)))
                    }
                });
            }
        }
    }
    if defaults > 1 {
        return Err(syn::Error::new(
            input.ident.span(),
            "one `default` case, as IDL 4.2 §7.4.1.4.4.4 allows",
        ));
    }
    // The `no_member` variant holds the values no unit variant names: one
    // that a unit variant names would be read back as that variant.
    if let Some(variant_ident) = &no_member_arm {
        let unit_labels: Vec<Tokens> = unit_variants
            .iter()
            .map(|(_, label)| quote!(<#discriminator as #codec::Discriminator>::label(&(#label))))
            .collect();
        serialize_arms.push(if unit_labels.is_empty() {
            quote!(Self::#variant_ident(__d) => __union.no_member(__d),)
        } else {
            quote! {
            Self::#variant_ident(__d) => {
                let __label = <#discriminator as #codec::Discriminator>::label(__d);
                if [#(#unit_labels),*].contains(&__label) {
                    return ::core::result::Result::Err(#root::WireError::refused(
                        0,
                        "the variant without a member that names this discriminator",
                    ));
                }
                __union.no_member(__d)
            }
            }
        });
    }
    if defaults == 1 && !unit_variants.is_empty() {
        return Err(syn::Error::new(
            input.ident.span(),
            "a variant without a member and a `default` case exclude each other: the \
             `default:` case takes every label no other case takes (IDL 4.2 §7.4.1.4.4.4)",
        ));
    }
    if branch_types.is_empty() {
        return Err(syn::Error::new(
            input.ident.span(),
            "an IDL union has at least one case",
        ));
    }

    let members_list = branch_types
        .iter()
        .rev()
        .fold(quote!(()), |rest, ty| quote!((#ty, #rest)));
    let (kind_ty, kind_value) = extensibility(attrs)?;
    let modifiers = layout_modifiers(attrs)?;
    let (args_fn, generic) = generics.args_items();
    // DDS-XTypes 1.3 §7.2.2.4.4.4.8: "for union types, only the
    // discriminator member can have the “is key” attribute set to true".
    let keyed = if attrs.key.is_some() {
        quote!(.key_discriminator())
    } else {
        quote!()
    };
    // `switch (octet)` or `switch (uint8)` where the union says which;
    // `dds_type` has held the discriminator to a `u8`.
    let discriminator_idl = match attrs.discriminator_idl {
        Some((idl, _)) => {
            let method = format_ident!("discriminator_{}", idl.method());
            quote!(.#method())
        }
        None => quote!(),
    };
    let layout = quote! {
        #codec::TypeDesc::union::<#members_list, #kind_ty, #discriminator>(#template, __CASES)
            #modifiers #keyed #discriminator_idl #generic
    };
    // A discriminator that selects no member: the variant of its value,
    // else the `no_member` variant, else refused.
    let unit_reads: Vec<Tokens> = unit_variants
        .iter()
        .map(|(variant_ident, label)| {
            quote! {
                if __label == <#discriminator as #codec::Discriminator>::label(&(#label)) {
                    return ::core::result::Result::Ok(__finish.with(Self::#variant_ident));
                }
            }
        })
        .collect();
    let no_member_read = match (&no_member_arm, unit_variants.is_empty()) {
        (Some(variant_ident), _) => quote! {
            ::core::option::Option::None => {
                let (__d, __finish) = __input.no_member()?;
                let __label = <#discriminator as #codec::Discriminator>::label(&__d);
                #(#unit_reads)*
                ::core::result::Result::Ok(__finish.with(Self::#variant_ident(__d)))
            }
        },
        (None, false) => quote! {
            ::core::option::Option::None => {
                let (__d, __finish) = __input.no_member()?;
                let __label = <#discriminator as #codec::Discriminator>::label(&__d);
                #(#unit_reads)*
                let _ = __finish;
                ::core::result::Result::Err(#root::WireError::refused(
                    0,
                    "a discriminator without a member that the Rust type holds",
                ))
            }
        },
        (None, true) => quote! {
            ::core::option::Option::None => ::core::result::Result::Err(
                #root::WireError::refused(
                    0,
                    "a discriminator that selects a branch: the Rust type holds no \
                     discriminator without a member",
                ),
            ),
        },
    };
    let codec_impls = if attrs.manual {
        quote!()
    } else {
        let serialize_header = generics.owned_impl(&quote!(#codec::DdsSerialize), &[]);
        let deserialize_header = generics.read_impl(&quote!(#codec::DdsDeserialize<'__de>), &[]);
        quote! {
            #serialize_header {
                fn serialize(
                    &self,
                    __out: #codec::DdsSerializer<'_>,
                ) -> ::core::result::Result<#codec::Serialized, #root::WireError> {
                    let __union = __out.serialize_union::<Self>()?;
                    match self {
                        #(#serialize_arms)*
                    }
                }
            }

            #deserialize_header {
                fn deserialize(
                    __input: #codec::DdsDeserializer<'_, '__de>,
                ) -> ::core::result::Result<#codec::Decoded<Self>, #root::WireError> {
                    let __input = __input.deserialize_union::<Self>()?;
                    match __input.selected() {
                        #(#deserialize_arms)*
                        #no_member_read
                        ::core::option::Option::Some(_) => ::core::result::Result::Err(
                            #root::WireError::refused(0, "a branch the type declares"),
                        ),
                    }
                }
            }
        }
    };
    let info_header = generics.owned_impl(&quote!(#codec::DdsTypeInfo), &[]);
    let union_header = generics.owned_impl(&quote!(#codec::DdsUnionInfo), &[]);
    // DDS-XTypes 1.4 Beta 1 §7.6.7.1: a branch the discriminator does not
    // select is `Unselected`, and the filter that names it is false.
    let field_value_body = quote! {
        let __path = __path?;
        let (__head, __rest) = match __path.split_once('.') {
            ::core::option::Option::Some((__head, __rest)) => {
                (__head, ::core::option::Option::Some(__rest))
            }
            ::core::option::Option::None => (__path, ::core::option::Option::None),
        };
        match self {
            #(#field_arms)*
        }
        if [#(#branch_names),*].contains(&__head) {
            ::core::option::Option::Some(#codec::FieldValue::Unselected)
        } else {
            ::core::option::Option::None
        }
    };
    let fallback = match (&default_case, &no_member_arm) {
        (Some(constructed), _) => quote!(::core::result::Result::Ok(#constructed)),
        (None, Some(variant_ident)) => {
            quote!(::core::result::Result::Ok(Self::#variant_ident(__d)))
        }
        (None, None) => quote! {
            ::core::result::Result::Err(#root::WireError::refused(
                0,
                "a union whose discriminator's default selects a branch",
            ))
        },
    };
    let default_body = quote! {
        let __d = <#discriminator as #codec::DdsMember>::default_member()?;
        let __label = <#discriminator as #codec::Discriminator>::label(&__d);
        #(#default_by_label)*
        #fallback
    };
    let common = common_impls(
        generics,
        template,
        &kind_value,
        attrs.nested,
        &field_value_body,
        &default_body,
    );

    Ok(quote! {
        const _: () = {
            #(#label_fns)*

            const __CASES: &[#codec::CaseDesc] = &[#(#cases),*];

            #args_fn

            #info_header {
                type Members = #members_list;
                type Extensibility = #kind_ty;
                const LAYOUT: #codec::TypeDesc = #layout;
            }

            #union_header {
                type Discriminator = #discriminator;
            }

            #codec_impls

            #common
        };
    })
}

fn enumeration(
    input: &DeriveInput,
    attrs: &TypeAttrs,
    name: &str,
    data: &syn::DataEnum,
) -> syn::Result<Tokens> {
    for (what, set) in [
        ("autoid", attrs.autoid.is_some()),
        ("nested", attrs.nested),
        ("codec", attrs.manual),
    ] {
        if set {
            return Err(syn::Error::new(
                input.ident.span(),
                format!(
                    "`{what}` is for a struct or a union; an enum takes `name`, `extensibility` \
                     and `bit_bound`"
                ),
            ));
        }
    }
    // DDS-XTypes 1.3 §7.2.3, Table 12: "Enumerated Types: These types may
    // be final or appendable on a type-by-type basis." Unwritten, the IDL
    // default; the TypeObject carries the kind in `enum_flags`, and Table 18
    // assigns enumerations of one kind only.
    let enum_extensibility = match attrs.extensibility.as_ref() {
        None => None,
        Some((kind, _)) if kind == "final" => Some(quote!(Final)),
        Some((kind, _)) if kind == "appendable" => Some(quote!(Appendable)),
        Some((_, span)) => {
            return Err(syn::Error::new(
                *span,
                "an enum is \"final\" or \"appendable\" (DDS-XTypes 1.3 §7.2.3, Table 12)",
            ));
        }
    };
    if data.variants.is_empty() {
        return Err(syn::Error::new(
            input.ident.span(),
            "an IDL enum has at least one enumerator",
        ));
    }
    let ident = &input.ident;
    let root = &attrs.root;
    let codec = codec_of(root);
    let mut enumerators = Vec::new();
    let mut to_index = Vec::new();
    let mut from_index = Vec::new();
    let mut to_label = Vec::new();
    let mut from_label = Vec::new();
    let mut to_name = Vec::new();
    let mut first = None;
    // The wire value of each enumerator: its `@value`, else one past the
    // one before, the first 0.
    let mut next: i128 = 0;
    for (index, variant) in data.variants.iter().enumerate() {
        let va = variant_attrs(variant)?;
        let enumerator = identifier_of(va.name.as_ref(), &variant.ident)?;
        if va.labels.is_some()
            || va.default
            || va.no_member
            || va.id.is_some()
            || va.u8_idl.is_some()
        {
            return Err(syn::Error::new(
                variant.span(),
                "`case`, `default`, `no_member`, `id` and `idl` are for a union branch",
            ));
        }
        let value = match (&va.value, &variant.discriminant) {
            (Some(value), _) => Some(value.base10_parse::<i32>()?),
            (
                None,
                Some((
                    _,
                    Expr::Lit(ExprLit {
                        lit: Lit::Int(value),
                        ..
                    }),
                )),
            ) => Some(value.base10_parse::<i32>()?),
            (None, Some((_, other))) => {
                return Err(syn::Error::new(
                    other.span(),
                    "an integer literal, the enumerator's IDL @value; or `#[dds(value = N)]`",
                ));
            }
            (None, None) => None,
        };
        let wire = value.map_or(next, i128::from);
        next = wire + 1;
        let value = match value {
            Some(value) => quote!(::core::option::Option::Some(#value)),
            None => quote!(::core::option::Option::None),
        };
        enumerators.push(quote! {
            #codec::EnumeratorDesc { name: #enumerator, value: #value }
        });
        let variant_ident = &variant.ident;
        to_index.push(quote!(Self::#variant_ident => #index,));
        from_index.push(quote!(#index => ::core::result::Result::Ok(Self::#variant_ident),));
        to_label.push(quote!(Self::#variant_ident => #wire,));
        to_name.push(quote!(Self::#variant_ident => #enumerator,));
        from_label.push(quote!(#wire => ::core::option::Option::Some(Self::#variant_ident),));
        if first.is_none() {
            first = Some(variant_ident.clone());
        }
    }
    let mut layout = quote!(#codec::TypeDesc::enumeration(#name, __ENUMERATORS));
    if let Some(bits) = &attrs.bit_bound {
        let bits: u16 = bits.base10_parse()?;
        if bits == 0 || bits > 32 {
            return Err(syn::Error::new(
                attrs.bit_bound.span(),
                "an enum's @bit_bound is 1 to 32 (IDL 4.2 §8.3.1.2)",
            ));
        }
        layout = quote!(#layout.bit_bound(#bits));
    }
    if let Some(kind) = enum_extensibility {
        layout = quote!(#layout.enum_extensibility(#codec::Extensibility::#kind));
    }
    Ok(quote! {
        const _: () = {
            const __ENUMERATORS: &[#codec::EnumeratorDesc] = &[#(#enumerators),*];
            const __LAYOUT: #codec::TypeDesc = #layout;

            #[automatically_derived]
            impl #codec::DdsMember for #ident {
                const DESC: #codec::ValueDesc = #codec::ValueDesc::Type { desc: &__LAYOUT };

                fn serialize_member(
                    &self,
                    __out: #codec::ValueSerializer<'_>,
                ) -> ::core::result::Result<(), #root::WireError> {
                    __out.enumeration(match self { #(#to_index)* })
                }

                /// XTypes 1.3 Table 9: the first enumerator.
                fn default_member() -> ::core::result::Result<Self, #root::WireError> {
                    ::core::result::Result::Ok(Self::#first)
                }

                /// DDS 1.4 Annex B.2 ENUMERATEDVALUE: an enumerated member
                /// compares with the name of its enumerator.
                fn field_value(
                    &self,
                    __path: ::core::option::Option<&str>,
                ) -> ::core::option::Option<#codec::FieldValue> {
                    match __path {
                        ::core::option::Option::None => ::core::option::Option::Some(
                            #codec::FieldValue::Text(::std::string::String::from(
                                match self { #(#to_name)* },
                            )),
                        ),
                        ::core::option::Option::Some(_) => ::core::option::Option::None,
                    }
                }
            }

            #[automatically_derived]
            impl<'__de> #codec::DdsMemberRead<'__de> for #ident {
                fn deserialize_member(
                    __input: #codec::ValueDeserializer<'_, '__de>,
                ) -> ::core::result::Result<Self, #root::WireError> {
                    let __at = __input.position();
                    match __input.enumeration()? {
                        #(#from_index)*
                        _ => ::core::result::Result::Err(#root::WireError::refused(
                            __at,
                            "a value that names an enumerator",
                        )),
                    }
                }
            }

            /// As a union's discriminator: the enumerator's wire value.
            #[automatically_derived]
            impl #codec::Discriminator for #ident {
                fn label(&self) -> i128 {
                    match self { #(#to_label)* }
                }

                fn from_label(__label: i128) -> ::core::option::Option<Self> {
                    match __label {
                        #(#from_label)*
                        _ => ::core::option::Option::None,
                    }
                }
            }
        };
    })
}

/// `derive(DdsType)` with `from` (or `try_from`) and `into` (GitHub #97):
/// the type is written and read as `P`, the type they name, and is the IDL
/// type `P` is. Each impl hands over to `P`'s: the description
/// (`DdsTypeInfo`, `LAYOUT_REF` included, so the model is `P`'s), the
/// codec, the member impls and the four DCPS constants. A value goes to
/// `P` through `From<&Self>` and comes back through `From<P>` or
/// `TryFrom<P>`; a refused `try_from` refuses the sample with the error's
/// text.
///
/// No `DdsBase` and `DdsBaseRead`. `DdsBase::serialize_base` lends the
/// members of `&'v self` for the lifetime of the serializer it hands back
/// to the derived struct, and a `P` converted inside it does not live that
/// long; a `P` that is a union has no `DdsBase` to hand over to. A
/// `#[dds(parent)]` field of such a type does not compile, with
/// `DdsBase`'s message.
#[allow(clippy::too_many_lines)] // one expansion, read top to bottom
fn proxied(input: &DeriveInput, attrs: &TypeAttrs, proxy: &Proxy) -> syn::Result<Tokens> {
    if !input.generics.params.is_empty() {
        return Err(syn::Error::new(input.generics.span(), PROXY_GENERIC));
    }
    // The expansion reads no field and no variant: a `#[dds(…)]` on one
    // would say nothing.
    let attributes: Vec<&syn::Attribute> = match &input.data {
        Data::Struct(data) => data.fields.iter().flat_map(|field| &field.attrs).collect(),
        Data::Enum(data) => data
            .variants
            .iter()
            .flat_map(|variant| {
                variant
                    .attrs
                    .iter()
                    .chain(variant.fields.iter().flat_map(|field| &field.attrs))
            })
            .collect(),
        Data::Union(data) => {
            return Err(syn::Error::new(
                data.union_token.span(),
                "derive(DdsType) takes a struct or an enum",
            ));
        }
    };
    if let Some(attr) = attributes
        .into_iter()
        .find(|attr| attr.path().is_ident("dds"))
    {
        return Err(syn::Error::new(attr.span(), PROXY_MEMBER_ATTRIBUTE));
    }

    let root = &attrs.root;
    let codec = codec_of(root);
    let private = quote!(#root::__private);
    let generics = Generics::new(input, root)?;
    let p = &proxy.ty;
    let to_proxy = quote!(<#p as ::core::convert::From<&Self>>::from(self));
    // `__value`, a `P`, as a `Result<Self, WireError>`; a refusal names
    // `at`, where the reader knows the offset the value began at.
    let from_proxy = |at: Option<Tokens>| {
        if proxy.fallible {
            let refusal = match at {
                Some(at) => quote! {
                    #root::WireError::refused(#at, &::std::string::ToString::to_string(&__error))
                },
                None => quote! {
                    #root::WireError::invalid_value(::std::string::ToString::to_string(&__error))
                },
            };
            quote! {
                <Self as ::core::convert::TryFrom<#p>>::try_from(__value)
                    .map_err(|__error| #refusal)
            }
        } else {
            quote! {
                ::core::result::Result::Ok(<Self as ::core::convert::From<#p>>::from(__value))
            }
        }
    };
    let converted = from_proxy(None);
    let (position, read) = if proxy.fallible {
        (
            quote!(let __at = __input.position();),
            from_proxy(Some(quote!(__at))),
        )
    } else {
        (quote!(), converted.clone())
    };

    let info_header = generics.owned_impl(&quote!(#codec::DdsTypeInfo), &[]);
    let serialize_header = generics.owned_impl(&quote!(#codec::DdsSerialize), &[]);
    let deserialize_header = generics.read_impl(&quote!(#codec::DdsDeserialize<'__de>), &[]);
    let member_header = generics.owned_impl(&quote!(#codec::DdsMember), &[]);
    let read_header = generics.read_impl(&quote!(#codec::DdsMemberRead<'__de>), &[]);
    let dcps = quote!(#private::dcps::DdsType);
    let dcps_impl = dcps_impl(
        &generics,
        &quote! {
            const TYPE_NAME: &'static str = <#p as #dcps>::TYPE_NAME;
            const EXTENSIBILITY: #private::dcps::Extensibility = <#p as #dcps>::EXTENSIBILITY;
            const HAS_KEY: bool = <#p as #dcps>::HAS_KEY;
            const IS_NESTED: bool = <#p as #dcps>::IS_NESTED;
        },
    );
    let idl_impl = idl_impl(
        &generics,
        "The IDL of the type `from` and `into` name, which this type is written and read as, \
         with every type it reaches: what a C, C++ or other vendor's peer is generated from.",
    );

    Ok(quote! {
        #info_header {
            type Members = <#p as #codec::DdsTypeInfo>::Members;
            type Extensibility = <#p as #codec::DdsTypeInfo>::Extensibility;
            const LAYOUT: #codec::TypeDesc = <#p as #codec::DdsTypeInfo>::LAYOUT;
            const LAYOUT_REF: &'static #codec::TypeDesc =
                <#p as #codec::DdsTypeInfo>::LAYOUT_REF;
        }

        #serialize_header {
            fn serialize(
                &self,
                __out: #codec::DdsSerializer<'_>,
            ) -> ::core::result::Result<#codec::Serialized, #root::WireError> {
                <#p as #codec::DdsSerialize>::serialize(&#to_proxy, __out)
            }
        }

        #deserialize_header {
            fn deserialize(
                __input: #codec::DdsDeserializer<'_, '__de>,
            ) -> ::core::result::Result<#codec::Decoded<Self>, #root::WireError> {
                <#p as #codec::DdsDeserialize<'__de>>::deserialize(__input)?
                    .try_map(|__value| #converted)
            }
        }

        #member_header {
            const DESC: #codec::ValueDesc = <#p as #codec::DdsMember>::DESC;

            fn serialize_member(
                &self,
                __out: #codec::ValueSerializer<'_>,
            ) -> ::core::result::Result<(), #root::WireError> {
                <#p as #codec::DdsMember>::serialize_member(&#to_proxy, __out)
            }

            fn default_member() -> ::core::result::Result<Self, #root::WireError> {
                let __value = <#p as #codec::DdsMember>::default_member()?;
                #converted
            }

            fn field_value(
                &self,
                __path: ::core::option::Option<&str>,
            ) -> ::core::option::Option<#codec::FieldValue> {
                <#p as #codec::DdsMember>::field_value(&#to_proxy, __path)
            }
        }

        #read_header {
            fn deserialize_member(
                __input: #codec::ValueDeserializer<'_, '__de>,
            ) -> ::core::result::Result<Self, #root::WireError> {
                #position
                let __value = <#p as #codec::DdsMemberRead<'__de>>::deserialize_member(__input)?;
                #read
            }
        }

        #dcps_impl

        #idl_impl
    })
}

// --- derive(WireRepr) ------------------------------------------------

/// The IDL types `#[wire(idl = …)]` takes, with the Rust type that holds
/// each.
fn idl_holder(idl: &str) -> Option<Tokens> {
    Some(match idl {
        "boolean" => quote!(bool),
        "octet" | "uint8" => quote!(u8),
        "int8" => quote!(i8),
        "short" | "int16" => quote!(i16),
        "unsigned short" | "uint16" => quote!(u16),
        "long" | "int32" => quote!(i32),
        "unsigned long" | "uint32" => quote!(u32),
        "long long" | "int64" => quote!(i64),
        "unsigned long long" | "uint64" => quote!(u64),
        "float" => quote!(f32),
        "double" => quote!(f64),
        "char" => quote!(char),
        _ => return None,
    })
}

fn wire_repr(input: &DeriveInput) -> syn::Result<Tokens> {
    if !input.generics.params.is_empty() {
        return Err(syn::Error::new(
            input.generics.span(),
            "derive(WireRepr) does not take a generic type in this version",
        ));
    }
    let meta = WireMeta::from_derive_input(input)?;
    let root = codec_root(meta.krate.as_ref())?;
    let idl = meta.idl.ok_or_else(|| {
        syn::Error::new(
            input.ident.span(),
            "derive(WireRepr) needs `#[wire(idl = \"string\")]` or an IDL primitive \
             (`\"uint32\"`, `\"double\"`, …)",
        )
    })?;
    let ident = &input.ident;
    let wire = root;
    let text = idl.value();
    let body = if text == "string" {
        quote! {
            #[automatically_derived]
            impl #wire::WireRepr for #ident {
                type Idl = str;

                fn to_wire(
                    &self,
                    __out: #wire::IdlOut<'_, str>,
                ) -> ::core::result::Result<#wire::Written, #wire::WireError> {
                    __out.display(self)
                }

                fn from_wire(__wire: &str) -> ::core::result::Result<Self, #wire::WireError> {
                    <Self as ::core::str::FromStr>::from_str(__wire).map_err(|__error| {
                        #wire::WireError::invalid_value(::std::string::ToString::to_string(&__error))
                    })
                }
            }
        }
    } else if let Some(holder) = idl_holder(&text) {
        quote! {
            #[automatically_derived]
            impl #wire::WireRepr for #ident {
                type Idl = #holder;

                fn to_wire(
                    &self,
                    __out: #wire::IdlOut<'_, #holder>,
                ) -> ::core::result::Result<#wire::Written, #wire::WireError> {
                    __out.value(::core::convert::Into::<#holder>::into(
                        ::core::clone::Clone::clone(self),
                    ))
                }

                fn from_wire(__wire: &#holder) -> ::core::result::Result<Self, #wire::WireError> {
                    <Self as ::core::convert::TryFrom<#holder>>::try_from(*__wire).map_err(|__error| {
                        #wire::WireError::invalid_value(::std::string::ToString::to_string(&__error))
                    })
                }
            }
        }
    } else {
        return Err(syn::Error::new(
            idl.span(),
            "`idl` is \"string\" or an IDL primitive: boolean, octet, char, int8, uint8, short \
             (int16), unsigned short (uint16), long (int32), unsigned long (uint32), long long \
             (int64), unsigned long long (uint64), float, double",
        ));
    };
    // The `DdsMember` and `DdsMemberRead` impls, marked as derived as well.
    // A `u8` describes itself as `uint8`; `octet` is said (GitHub #88).
    let members = if text == "octet" {
        quote!(#[automatically_derived] #ident => octet)
    } else {
        quote!(#[automatically_derived] #ident)
    };
    Ok(quote! {
        #body
        #wire::__private::wire::dds_member_via_wire_repr!(#members);
    })
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::{Tokens, dds_type, wire_repr};
    use proc_macro2::{Delimiter, Group, LineColumn, TokenTree};
    use std::assert_matches;
    use syn::{DeriveInput, Type, parse_str, visit::Visit};

    fn parse(src: &str) -> DeriveInput {
        parse_str::<DeriveInput>(src).expect("a derive input")
    }

    type Derive = fn(&DeriveInput) -> syn::Result<Tokens>;

    /// One meta item on one place, given twice.
    struct Twice {
        derive: Derive,
        /// `dds` or `wire`.
        attr: &'static str,
        /// The meta item.
        item: &'static str,
        /// `type`, `field` or `variant`, for the test's own messages.
        place: &'static str,
        first: &'static str,
        second: &'static str,
        /// The input on one line, `{}` where the attributes go. It names
        /// `item` nowhere else.
        template: &'static str,
    }

    /// Every meta item `derive(DdsType)` and `derive(WireRepr)` know, each
    /// on a place that takes it: on the type the thirteen of `TypeMeta`, on a
    /// field the nine of `FieldMeta`, on a variant the nine of
    /// `VariantMeta` (`name` on an enumerator and on a union branch), and
    /// the two of `WireMeta`.
    const TWICE: &[Twice] = &[
        // On the type (`TypeMeta`).
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "name",
            place: "type",
            first: "name = \"hello\"",
            second: "name = \"world\"",
            template: "{} struct S { #[dds(key)] a: u8, b: String }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "extensibility",
            place: "type",
            first: "extensibility = \"final\"",
            second: "extensibility = \"mutable\"",
            template: "{} struct S { a: u8 }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "autoid",
            place: "type",
            first: "autoid = \"hash\"",
            second: "autoid = \"sequential\"",
            template: "{} struct S { a: u8 }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "nested",
            place: "type",
            first: "nested",
            second: "nested",
            template: "{} struct S { a: u8 }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "codec",
            place: "type",
            first: "codec = \"manual\"",
            second: "codec = \"manual\"",
            template: "{} struct S { a: u8 }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "bit_bound",
            place: "type",
            first: "bit_bound = 8",
            second: "bit_bound = 16",
            template: "{} enum E { A, B }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "discriminator",
            place: "type",
            first: "discriminator = \"i16\"",
            second: "discriminator = \"i32\"",
            template: "{} enum U { #[dds(case = 1)] A(u8) }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "discriminator_idl",
            place: "type",
            first: "discriminator_idl = \"octet\"",
            second: "discriminator_idl = \"uint8\"",
            template: "#[dds(discriminator = \"u8\")] {} enum U { #[dds(case = 1)] A(u8) }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "crate",
            place: "type",
            first: "crate = \"::a\"",
            second: "crate = \"::b\"",
            template: "{} struct S { a: u8 }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "key",
            place: "type",
            first: "key",
            second: "key",
            template: "#[dds(discriminator = \"i32\")] {} enum U { #[dds(case = 1)] A(u8) }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "from",
            place: "type",
            first: "from = \"P\"",
            second: "from = \"Q\"",
            template: "#[dds(into = \"P\")] {} struct S(u8);",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "try_from",
            place: "type",
            first: "try_from = \"P\"",
            second: "try_from = \"Q\"",
            template: "#[dds(into = \"P\")] {} struct S(u8);",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "into",
            place: "type",
            first: "into = \"P\"",
            second: "into = \"Q\"",
            template: "#[dds(from = \"P\")] {} struct S(u8);",
        },
        // On a field (`FieldMeta`).
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "key",
            place: "field",
            first: "key",
            second: "key",
            template: "struct S { {} a: u8 }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "id",
            place: "field",
            first: "id = 1",
            second: "id = 2",
            template: "struct S { {} a: u8 }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "hashid",
            place: "field",
            first: "hashid",
            second: "hashid = \"b\"",
            template: "struct S { {} a: u8 }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "bound",
            place: "field",
            first: "bound = 8",
            second: "bound = 16",
            template: "struct S { {} a: String }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "name",
            place: "field",
            first: "name = \"b\"",
            second: "name = \"c\"",
            template: "struct S { {} a: u8 }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "optional",
            place: "field",
            first: "optional",
            second: "optional",
            template: "struct S { {} a: Option<u8> }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "with",
            place: "field",
            first: "with = \"m::A\"",
            second: "with = \"m::B\"",
            template: "struct S { {} a: u8 }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "idl",
            place: "field",
            first: "idl = \"octet\"",
            second: "idl = \"uint8\"",
            template: "struct S { {} a: u8 }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "parent",
            place: "field",
            first: "parent",
            second: "parent",
            template: "struct S { {} a: Base, b: u8 }",
        },
        // On an enumerator (`VariantMeta`).
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "name",
            place: "variant",
            first: "name = \"X\"",
            second: "name = \"Y\"",
            template: "enum E { {} A, B }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "value",
            place: "variant",
            first: "value = 1",
            second: "value = 2",
            template: "enum E { {} A, B }",
        },
        // On a union branch (`VariantMeta`).
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "name",
            place: "variant",
            first: "name = \"x\"",
            second: "name = \"y\"",
            template: "#[dds(discriminator = \"i32\")] enum U { #[dds(case = 1)] {} A(u8) }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "case",
            place: "variant",
            first: "case = 1",
            second: "case = 2",
            template: "#[dds(discriminator = \"i32\")] enum U { {} A(u8) }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "default",
            place: "variant",
            first: "default",
            second: "default",
            template: "#[dds(discriminator = \"i32\")] enum U { #[dds(case = 1)] A(u8), {} \
                       B(i32, u8) }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "no_member",
            place: "variant",
            first: "no_member",
            second: "no_member",
            template: "#[dds(discriminator = \"i32\")] enum U { #[dds(case = 1)] A(u8), {} \
                       B(i32) }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "id",
            place: "variant",
            first: "id = 1",
            second: "id = 2",
            template: "#[dds(discriminator = \"i32\")] enum U { #[dds(case = 1)] {} A(u8) }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "hashid",
            place: "variant",
            first: "hashid = \"x\"",
            second: "hashid",
            template: "#[dds(discriminator = \"i32\")] enum U { #[dds(case = 1)] {} A(u8) }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "bound",
            place: "variant",
            first: "bound = 8",
            second: "bound = 16",
            template: "#[dds(discriminator = \"i32\")] enum U { #[dds(case = 1)] {} A(String) }",
        },
        Twice {
            derive: dds_type,
            attr: "dds",
            item: "idl",
            place: "variant",
            first: "idl = \"octet\"",
            second: "idl = \"octet\"",
            template: "#[dds(discriminator = \"i32\")] enum U { #[dds(case = 1)] {} A(u8) }",
        },
        // `derive(WireRepr)`.
        Twice {
            derive: wire_repr,
            attr: "wire",
            item: "idl",
            place: "type",
            first: "idl = \"string\"",
            second: "idl = \"uint32\"",
            template: "{} struct C(String);",
        },
        Twice {
            derive: wire_repr,
            attr: "wire",
            item: "crate",
            place: "type",
            first: "crate = \"::a\"",
            second: "crate = \"::b\"",
            template: "#[wire(idl = \"string\")] {} struct C(String);",
        },
    ];

    /// The columns of `word` as a whole word in the one-line `src`.
    fn columns_of(src: &str, word: &str) -> Vec<usize> {
        let chars: Vec<char> = src.chars().collect();
        let word: Vec<char> = word.chars().collect();
        let ident = |c: char| c.is_alphanumeric() || c == '_';
        (0..=chars.len().saturating_sub(word.len()))
            .filter(|&at| {
                chars[at..at + word.len()] == word[..]
                    && (at == 0 || !ident(chars[at - 1]))
                    && chars.get(at + word.len()).is_none_or(|&c| !ident(c))
            })
            .collect()
    }

    /// GitHub #83: a meta item given twice on one place, in one
    /// `#[dds(…)]` and across two, is refused with its name, at the second
    /// item; given once, the same input expands. darling (GitHub #85) says
    /// "Duplicate field" and spans the whole item; a second `case` gets the
    /// form for several labels.
    #[test]
    fn a_meta_item_given_twice_on_one_place_is_refused_at_the_second() {
        for case in TWICE {
            let Twice {
                derive,
                attr,
                item,
                place,
                first,
                second,
                template,
            } = case;
            let once = template.replace("{}", &format!("#[{attr}({first})]"));
            if let Err(error) = derive(&parse(&once)) {
                panic!("`{item}` once on a {place} is refused: {error}; input {once}");
            }
            for attrs in [
                format!("#[{attr}({first}, {second})]"),
                format!("#[{attr}({first})] #[{attr}({second})]"),
            ] {
                let src = template.replace("{}", &attrs);
                let error = match derive(&parse(&src)) {
                    Err(error) => error,
                    Ok(_) => panic!("`{item}` twice on a {place} expands: {src}"),
                };
                let hint = if *item == "case" {
                    "; several labels are one `case = [a, b]`"
                } else {
                    ""
                };
                assert_eq!(
                    error.to_string(),
                    format!("Duplicate field `{item}`{hint}"),
                    "{src}"
                );
                let at = src.rfind(second).expect("the second item is in the input");
                assert_eq!(
                    (error.span().start(), error.span().end()),
                    (
                        LineColumn {
                            line: 1,
                            column: at,
                        },
                        LineColumn {
                            line: 1,
                            column: at + second.chars().count(),
                        }
                    ),
                    "the error spans the second item, `{second}`, of {src}"
                );
            }
        }
    }

    /// GitHub #83: duplicates are counted per place; the same meta item on
    /// the type, on two fields and on two variants is no duplicate.
    #[test]
    fn the_same_meta_item_on_distinct_places_is_accepted() {
        for src in [
            "#[dds(name = \"m::S\")] struct S { #[dds(key, name = \"x\")] a: u8, \
             #[dds(key, name = \"y\")] b: u8 }",
            "#[dds(key, name = \"m::U\", discriminator = \"i32\")] enum U { #[dds(case = 1, name \
             = \"x\")] A(u8), \
             #[dds(case = 2, name = \"y\")] B(u8) }",
            "#[dds(name = \"m::E\")] enum E { #[dds(name = \"X\", value = 1)] A, \
             #[dds(name = \"Y\", value = 2)] B }",
        ] {
            if let Err(error) = dds_type(&parse(src)) {
                panic!("refused: {error}; input {src}");
            }
        }
    }

    /// The impls of an expansion.
    #[derive(Default)]
    struct Impls {
        /// Each trait impl: the trait's last path segment, and whether the
        /// impl carries `#[automatically_derived]`.
        traits: Vec<(String, bool)>,
        /// Each inherent impl: whether it carries `#[automatically_derived]`.
        inherent: Vec<bool>,
        /// The tokens of each macro call among the items, without spaces.
        macros: Vec<String>,
    }

    impl<'ast> Visit<'ast> for Impls {
        fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
            let marked = item
                .attrs
                .iter()
                .any(|attr| attr.path().is_ident("automatically_derived"));
            match &item.trait_ {
                Some((path, _)) => {
                    let name = path
                        .segments
                        .last()
                        .map(|segment| segment.ident.to_string())
                        .unwrap_or_default();
                    self.traits.push((name, marked));
                }
                None => self.inherent.push(marked),
            }
            syn::visit::visit_item_impl(self, item);
        }

        fn visit_item_macro(&mut self, item: &'ast syn::ItemMacro) {
            self.macros
                .push(item.mac.tokens.to_string().replace(' ', ""));
            syn::visit::visit_item_macro(self, item);
        }
    }

    /// The impls `derive` writes for `src`: every trait impl carries
    /// `#[automatically_derived]`, no inherent impl does (rustc 1.97 warns
    /// on one there), and each of `traits` is among the trait impls.
    fn derived(derive: Derive, src: &str, traits: &[&str]) -> Impls {
        let tokens = derive(&parse(src)).expect("the input expands");
        let file: syn::File = syn::parse2(tokens).expect("the expansion is items");
        let mut found = Impls::default();
        found.visit_file(&file);
        for (name, marked) in &found.traits {
            assert!(
                marked,
                "`impl {name}` without #[automatically_derived] in the expansion of {src}"
            );
        }
        for marked in &found.inherent {
            assert!(
                !marked,
                "an inherent impl with #[automatically_derived] in the expansion of {src}"
            );
        }
        for name in traits {
            assert!(
                found.traits.iter().any(|(found, _)| found == name),
                "no `impl {name}` in the expansion of {src}: {:?}",
                found.traits
            );
        }
        found
    }

    /// GitHub #84: each trait impl of a struct, with and without its codec,
    /// generic and borrowing, carries `#[automatically_derived]`.
    #[test]
    fn every_trait_impl_of_a_struct_is_automatically_derived() {
        let owned = derived(
            dds_type,
            "#[dds(name = \"m::S\")] struct S { #[dds(key)] a: u8, b: String }",
            &[
                "DdsTypeInfo",
                "DdsSerialize",
                "DdsDeserialize",
                "DdsMember",
                "DdsMemberRead",
                "DdsType",
                "DdsBase",
                "DdsBaseRead",
            ],
        );
        assert_eq!(owned.inherent.len(), 1, "the impl of `idl()`");
        let manual = derived(
            dds_type,
            "#[dds(codec = \"manual\")] struct S { a: u8 }",
            &[
                "DdsTypeInfo",
                "DdsMember",
                "DdsMemberRead",
                "DdsType",
                "DdsBase",
                "DdsBaseRead",
            ],
        );
        assert!(
            !manual
                .traits
                .iter()
                .any(|(name, _)| name == "DdsSerialize" || name == "DdsDeserialize"),
            "a hand-written codec: {:?}",
            manual.traits
        );
        derived(
            dds_type,
            "struct P<T> { a: T, b: u8 }",
            &[
                "DdsTypeInfo",
                "DdsSerialize",
                "DdsDeserialize",
                "DdsType",
                "DdsBase",
                "DdsBaseRead",
            ],
        );
        // The DCPS impl of a type with a lifetime is for its `'static` form.
        derived(
            dds_type,
            "struct B<'a, T> { a: &'a str, b: T }",
            &[
                "DdsTypeInfo",
                "DdsSerialize",
                "DdsDeserialize",
                "DdsType",
                "DdsBase",
                "DdsBaseRead",
            ],
        );
        // GitHub #81: a struct with a parent is a base in turn.
        derived(
            dds_type,
            "struct C { #[dds(parent)] a: A, b: u8 }",
            &[
                "DdsTypeInfo",
                "DdsSerialize",
                "DdsDeserialize",
                "DdsType",
                "DdsBase",
                "DdsBaseRead",
            ],
        );
    }

    /// GitHub #84: each trait impl of a union and of a field-less enum
    /// carries `#[automatically_derived]`.
    #[test]
    fn every_trait_impl_of_a_union_and_an_enum_is_automatically_derived() {
        derived(
            dds_type,
            "#[dds(discriminator = \"i16\")] enum U { #[dds(case = 1)] A(u8), \
             #[dds(default)] B(i16, String) }",
            &[
                "DdsTypeInfo",
                "DdsUnionInfo",
                "DdsSerialize",
                "DdsDeserialize",
                "DdsMember",
                "DdsMemberRead",
                "DdsType",
            ],
        );
        derived(
            dds_type,
            "#[dds(codec = \"manual\", discriminator = \"i32\")] enum U<'a> { #[dds(case = 1)] \
             A(&'a str) }",
            &["DdsTypeInfo", "DdsUnionInfo", "DdsType"],
        );
        let enumeration = derived(
            dds_type,
            "#[dds(bit_bound = 8)] enum E { A, B }",
            &["DdsMember", "DdsMemberRead", "Discriminator"],
        );
        assert!(enumeration.inherent.is_empty());
    }

    /// GitHub #84: `derive(WireRepr)` marks its `WireRepr` impl, and the
    /// `DdsMember` and `DdsMemberRead` impls through
    /// `dds_member_via_wire_repr!(#[automatically_derived] …)`. GitHub #88:
    /// `idl = "octet"` says `=> octet`, since its `u8` describes itself as
    /// `uint8`; `idl = "uint8"` is a `u8` as it is.
    #[test]
    fn every_trait_impl_of_wire_repr_is_automatically_derived() {
        for (src, call) in [
            (
                "#[wire(idl = \"string\")] struct C(String);",
                "#[automatically_derived]C",
            ),
            (
                "#[wire(idl = \"uint32\")] struct C(u32);",
                "#[automatically_derived]C",
            ),
            (
                "#[wire(idl = \"uint8\")] struct C(u8);",
                "#[automatically_derived]C",
            ),
            (
                "#[wire(idl = \"octet\")] struct C(u8);",
                "#[automatically_derived]C=>octet",
            ),
        ] {
            let found = derived(wire_repr, src, &["WireRepr"]);
            assert_eq!(found.macros, [call], "the member impls of {src}");
        }
    }

    /// GitHub #88: `idl` is a field's and a union branch's; on an
    /// enumerator it is refused, and a value other than `octet` or `uint8`
    /// everywhere.
    #[test]
    fn idl_names_octet_or_uint8_on_a_field_or_a_branch() {
        for src in [
            "struct S { #[dds(idl = \"octet\")] a: u8, #[dds(idl = \"uint8\")] b: Vec<u8> }",
            "#[dds(discriminator = \"i32\")] enum U { #[dds(case = 1, idl = \"octet\")] A(u8), \
             #[dds(case = 2)] B(u8) }",
        ] {
            if let Err(error) = dds_type(&parse(src)) {
                panic!("refused: {error}; input {src}");
            }
        }
        for (src, message) in [
            (
                "struct S { #[dds(idl = \"byte\")] a: u8 }",
                "`idl` names the IDL type of a `u8`: \"octet\" or \"uint8\" (the default)",
            ),
            (
                "enum E { #[dds(idl = \"octet\")] A, B }",
                "`case`, `default`, `no_member`, `id` and `idl` are for a union branch",
            ),
            (
                "#[dds(discriminator = \"i32\")] enum U { #[dds(case = 1)] A(u8), #[dds(case = \
                 2, idl = \"octet\")] B }",
                "a variant without a member takes `case` only: it declares no branch",
            ),
        ] {
            match dds_type(&parse(src)) {
                Err(error) => assert_eq!(error.to_string(), message, "{src}"),
                Ok(_) => panic!("expands: {src}"),
            }
        }
    }

    /// Projector #14233: `discriminator_idl` names the IDL type of a `u8`
    /// discriminator, and the description says it
    /// (`.discriminator_octet()`, `.discriminator_uint8()`). On a union
    /// whose discriminator is another type (the default `i32`, `i16`, an
    /// alias of `u8`), on a struct and on an IDL enum it is refused at the
    /// item; a value other than `octet` or `uint8` at the value.
    #[test]
    fn discriminator_idl_is_for_a_u8_discriminator() {
        for (src, call) in [
            (
                "#[dds(discriminator = \"u8\", discriminator_idl = \"octet\")] enum U { \
                 #[dds(case = 171)] A(i32), #[dds(case = 1)] B(f64) }",
                ".discriminator_octet()",
            ),
            (
                "#[dds(discriminator = \"core::primitive::u8\", discriminator_idl = \"uint8\")] \
                 enum U { #[dds(case = 1)] A(i32) }",
                ".discriminator_uint8()",
            ),
        ] {
            let tokens = match dds_type(&parse(src)) {
                Ok(tokens) => tokens,
                Err(error) => panic!("refused: {error}; input {src}"),
            };
            assert!(
                tokens.to_string().replace(' ', "").contains(call),
                "no `{call}` in the expansion of {src}"
            );
        }
        let item = "discriminator_idl";
        for src in [
            "#[dds(discriminator = \"i16\", discriminator_idl = \"octet\")] enum U { \
             #[dds(case = 1)] A(i32) }",
            "#[dds(discriminator_idl = \"octet\")] enum U { #[dds(case = 1)] A(i32) }",
            "#[dds(discriminator = \"Byte\", discriminator_idl = \"octet\")] enum U { \
             #[dds(case = 1)] A(i32) }",
            "#[dds(discriminator_idl = \"uint8\")] struct S { a: u8 }",
            "#[dds(discriminator_idl = \"octet\")] enum E { A, B }",
        ] {
            let error = match dds_type(&parse(src)) {
                Err(error) => error,
                Ok(_) => panic!("expands: {src}"),
            };
            assert_eq!(
                error.to_string(),
                "`discriminator_idl` is for a union whose discriminator is a `u8` \
                 (`discriminator = \"u8\"`): it names the IDL type of that `u8`, \"octet\" or \
                 \"uint8\" (the default)",
                "{src}"
            );
            let at = columns_of(src, item);
            assert_eq!(at.len(), 1, "`{item}` once in {src}");
            assert_eq!(
                (error.span().start(), error.span().end()),
                (
                    LineColumn {
                        line: 1,
                        column: at[0]
                    },
                    LineColumn {
                        line: 1,
                        column: at[0] + item.len()
                    }
                ),
                "the error spans `{item}` in {src}"
            );
        }
        let src = "#[dds(discriminator = \"u8\", discriminator_idl = \"byte\")] enum U { \
                   #[dds(case = 1)] A(i32) }";
        match dds_type(&parse(src)) {
            Err(error) => assert_eq!(
                error.to_string(),
                "`discriminator_idl` names the IDL type of a `u8`: \"octet\" or \"uint8\" (the \
                 default)"
            ),
            Ok(_) => panic!("expands: {src}"),
        }
    }

    /// GitHub #82: an enum whose variants carry data is an IDL union, and
    /// IDL 4.2 §7.4.1.4.4.4.2 declares none without its discriminator's
    /// type. Without `discriminator = "…"` the derive refuses it at the
    /// enum's identifier, whatever else the type and its variants say (the
    /// issue's own enum first); it takes no `i32` for it. Named, `i32` is
    /// `switch (long)`. A field-less enum without it is an IDL enum.
    #[test]
    fn a_union_without_its_discriminator_is_refused_at_its_identifier() {
        let message = "a union names the Rust type of its discriminator: `#[dds(discriminator = \
                       \"…\")]`, an integer, `bool`, `char` or a derived field-less enum; IDL \
                       declares no union without it (`union U switch (<switch_type_spec>)`, IDL \
                       4.2 §7.4.1.4.4.4.2)";
        for src in [
            "enum Reading { #[dds(case = 1)] A(u8), #[dds(case = 2)] B(String), #[dds(case = 3)] \
             C }",
            "#[dds(name = \"app::Other\", extensibility = \"final\")] enum Reading { A(u8) }",
            "#[dds(key, nested)] enum Reading { #[dds(case = 1)] A(u8), #[dds(default)] B(i32, \
             u8) }",
            "enum Reading { #[dds(case = 1)] A(u8), #[dds(no_member)] Idle(i32) }",
            "enum Reading<T> { #[dds(case = 1)] A(T) }",
            "#[dds(codec = \"manual\")] enum Reading<'a> { #[dds(case = 1)] A(&'a str) }",
        ] {
            let error = refused(src);
            assert_eq!(error.to_string(), message, "{src}");
            assert_spans(&error, src, "Reading");
        }
        let expansion = expanded(
            "#[dds(discriminator = \"i32\")] enum Reading { #[dds(case = 1)] A(u8), #[dds(case = \
             2)] B(String) }",
        );
        assert!(
            expansion.contains(
                "TypeDesc::union::<(u8,(String,())),::zerodds_codec::codec::\
                                Appendable,i32>("
            ),
            "{expansion}"
        );
        assert!(expanded("enum E { A, B }").contains("TypeDesc::enumeration("));
    }

    /// GitHub #96: variants of one IDL name are one branch with the labels
    /// of all of them when each is `V(T)` with one `case = label` (the
    /// issue's union, its variants out of order). The description has one
    /// `CaseDesc` for `bcd`, whose label function gives the labels in the
    /// order of the variants, as the IDL route keeps a case's labels; each
    /// variant goes out under its own label, each label
    /// reads back as its variant, and the union's branch types are two. A
    /// name from the Rust identifier groups as one from `name` does (`_A`
    /// and `A`), and the annotations the variants give alike go to the one
    /// `CaseDesc`.
    #[test]
    fn variants_that_share_an_idl_name_are_one_branch() {
        let expansion = expanded(
            "#[dds(discriminator = \"MyUnionDiscriminator\")] enum MyUnion { #[dds(case = \
             MyUnionDiscriminator::A, name = \"a\")] A(u8), #[dds(case = MyUnionDiscriminator::D, \
             name = \"bcd\")] D(String), #[dds(case = MyUnionDiscriminator::B, name = \"bcd\")] \
             B(String), #[dds(case = MyUnionDiscriminator::C, name = \"bcd\")] C(String) }",
        );
        let label = |variant: &str| {
            format!(
                "<MyUnionDiscriminatoras::zerodds_codec::codec::Discriminator>::label(&(\
                 MyUnionDiscriminator::{variant}))"
            )
        };
        let branch1 = "::zerodds_codec::codec::There<::zerodds_codec::codec::Here>";
        for text in [
            String::from("typeMembers=(u8,(String,()));"),
            String::from("CaseDesc::new(\"a\",__labels0)"),
            String::from("CaseDesc::new(\"bcd\",__labels1)"),
            format!(
                "fn__labels1()->::std::vec::Vec<i128>{{::std::vec![{},{},{}]}}",
                label("D"),
                label("B"),
                label("C")
            ),
            format!(
                "Self::C(__v)=>{{let__d:MyUnionDiscriminator=MyUnionDiscriminator::C;__union.\
                 branch::<{branch1}>(&__d,__v)}}"
            ),
            format!(
                "::core::option::Option::Some(1usize)=>{{let(__d,__v,__finish)=__input.branch::<\
                 {branch1}>()?;let__label=<MyUnionDiscriminatoras::zerodds_codec::codec::\
                 Discriminator>::label(&__d);"
            ),
            format!(
                "if__label=={}{{return::core::result::Result::Ok(__finish.with(Self::B(__v)));}}",
                label("B")
            ),
        ] {
            assert!(
                expansion.contains(&text),
                "no `{text}` in the expansion:\n{expansion}"
            );
        }
        assert_eq!(expansion.matches("CaseDesc::new(").count(), 2);

        let expansion = expanded(
            "#[dds(discriminator = \"i32\")] enum U { #[dds(case = 1)] _A(u8), #[dds(case = 2)] \
             A(u8), #[dds(case = 3, name = \"x\", id = 4, bound = 8)] X(String), #[dds(case = 4, \
             bound = 8, name = \"x\", id = 4)] Y(String) }",
        );
        for text in [
            "typeMembers=(u8,(String,()));",
            "CaseDesc::new(\"A\",__labels0)",
            "CaseDesc::new(\"x\",__labels1).id(4).bound(8)",
            "Self::_A(__v)=>",
            "Self::Y(__v)=>",
        ] {
            assert!(
                expansion.contains(text),
                "no `{text}` in the expansion:\n{expansion}"
            );
        }
        assert_eq!(expansion.matches("CaseDesc::new(").count(), 2);
    }

    /// GitHub #96: variants that share a branch's IDL name and cannot be
    /// one member are refused at the first that cannot, the first variant
    /// included: a `default` case or a `V(D, T)` among them, one with
    /// several labels or none, one of another type as written (at the
    /// type), one whose `id`, `hashid`, `bound` or `idl` differ from the
    /// first's.
    #[test]
    fn variants_that_share_an_idl_name_and_differ_are_refused() {
        let shape = "variants that share a branch's IDL name are each `V(T)`, one value of the \
                     branch's type: a `default` case or a `V(D, T)` is a branch of its own \
                     (GitHub #96)";
        let label = "a variant of a branch whose IDL name several variants share has one label, \
                     `case = label`, the discriminator it goes out under (GitHub #96)";
        let ty = "variants that share a branch's IDL name hold one type, written alike: they are \
                  one IDL member (GitHub #96)";
        let annotations = "variants that share a branch's IDL name give it the same `id`, \
                           `hashid`, `bound` and `idl`, or none: they are one IDL member (GitHub \
                           #96)";
        let first = "#[dds(case = 1, name = \"bcd\")] B(String)";
        for (other, at, message) in [
            ("#[dds(default, name = \"bcd\")] X(i32, String)", "X", shape),
            (
                "#[dds(case = [2, 3], name = \"bcd\")] X(i32, String)",
                "X",
                shape,
            ),
            (
                "#[dds(case = [2, 3], name = \"bcd\")] X(String)",
                "X",
                label,
            ),
            ("#[dds(name = \"bcd\")] X(String)", "X", label),
            ("#[dds(case = 2, name = \"bcd\")] X(u8)", "u8", ty),
            (
                "#[dds(case = 2, name = \"bcd\")] X(std::string::String)",
                "std::string::String",
                ty,
            ),
            (
                "#[dds(case = 2, name = \"bcd\", bound = 8)] X(String)",
                "X",
                annotations,
            ),
            (
                "#[dds(case = 2, name = \"bcd\", id = 4)] X(String)",
                "X",
                annotations,
            ),
            (
                "#[dds(case = 2, name = \"bcd\", hashid)] X(String)",
                "X",
                annotations,
            ),
            (
                "#[dds(case = 2, name = \"bcd\", idl = \"octet\")] X(String)",
                "X",
                annotations,
            ),
        ] {
            for src in [
                format!("#[dds(discriminator = \"i32\")] enum U {{ {first}, {other} }}"),
                format!(
                    "#[dds(discriminator = \"i32\")] enum U {{ {first}, #[dds(case = 9)] Z(i64), \
                     {other} }}"
                ),
            ] {
                let error = refused(&src);
                assert_eq!(error.to_string(), message, "{src}");
                assert_spans(&error, &src, at);
            }
        }
        // The first variant is the one that cannot; or it gives annotations
        // the second does not repeat, and the error stands at the second.
        for (src, at, message) in [
            (
                "#[dds(discriminator = \"i32\")] enum U { #[dds(default, name = \"bcd\")] X(i32, \
                 String), #[dds(case = 1, name = \"bcd\")] B(String) }",
                "X",
                shape,
            ),
            (
                "#[dds(discriminator = \"i32\")] enum U { #[dds(case = 1, name = \"bcd\", bound = \
                 8)] B(String), #[dds(case = 2, name = \"bcd\")] X(String) }",
                "X",
                annotations,
            ),
        ] {
            let error = refused(src);
            assert_eq!(error.to_string(), message, "{src}");
            assert_spans(&error, src, at);
        }
    }

    /// GitHub #81, DDS-XTypes 1.3 §7.2.2.4.5 and §7.5.1.4.1.3: the
    /// `#[dds(parent)]` field holds the base. The member types are the
    /// base's followed by the own (`MemberList::Append`), the description
    /// names the base (`TypeDesc::base`) and the own members only; the
    /// codec writes and reads the base's members first through `DdsBase`
    /// and `DdsBaseRead`, a `@mutable` one from the values through
    /// `DdsBase::from_values`; the default and a filter path the own
    /// members do not take are the base's. A type without parameters holds
    /// its base to `DdsBase` and to its extensibility when it compiles; a
    /// generic one does not. Every struct is a base in turn, the field
    /// standing anywhere.
    #[test]
    fn a_struct_with_a_parent_derives_from_it() {
        let codec = "::zerodds_codec::codec";
        let expansion = expanded(
            "#[dds(name = \"zoo::Cat\")] struct Cat { #[dds(parent)] animal: Animal, lives: u8 }",
        );
        for text in [
            format!(
                "typeMembers=<<Animalas{codec}::DdsTypeInfo>::Membersas{codec}::MemberList>::\
                 Append<(u8,())>;"
            ),
            format!(".base(<Animalas{codec}::DdsTypeInfo>::LAYOUT_REF)"),
            String::from(
                "const__MEMBERS:&[::zerodds_codec::codec::MemberDesc]=&[::zerodds_codec::\
                          codec::MemberDesc::new(\"lives\")];",
            ),
            format!(
                "let__out=__out.serialize_struct::<Self>()?;let__out=<Animalas{codec}::DdsBase>::\
                 serialize_base::<(u8,())>(&self.animal,__out)?;__out.member(&self.lives)?.end()"
            ),
            format!(
                "let(__parent,__input)=<Animalas{codec}::DdsBaseRead<'__de>>::deserialize_base::<\
                 (u8,())>(__input)?;let(__field1,__input)=__input.member()?;"
            ),
            String::from("Self{animal:__parent,lives:__field1}"),
            format!("animal:<Animalas{codec}::DdsMember>::default_member()?,"),
            format!("_=><Animalas{codec}::DdsMember>::field_value(&self.animal,"),
            format!(
                "fn__parent_is_a_struct<__P:{codec}::DdsBase>(){{}}__parent_is_a_struct::<Animal>\
                 ();"
            ),
            format!(
                "::core::matches!(<Animalas{codec}::DdsTypeInfo>::LAYOUT.kind,{codec}::TypeKind::\
                 Struct{{extensibility:{codec}::Extensibility::Appendable,..}})"
            ),
            // As a base itself: the own members after the base's, then `__N`.
            format!(
                "let__out=<Animalas{codec}::DdsBase>::serialize_base::<(u8,__N)>(&self.animal,\
                 __out)?;let__out=__out.member(&self.lives)?;::core::result::Result::Ok(__out)"
            ),
            format!(
                "let(__parent,__values)=<Animalas{codec}::DdsBase>::from_values::<(u8,__N)>(\
                 __values)?;let(__field1,__rest)=__values;"
            ),
        ] {
            assert!(
                expansion.contains(&text),
                "no `{text}` in the expansion:\n{expansion}"
            );
        }
        assert!(!expansion.contains("MemberDesc::new(\"animal\")"));

        // `@mutable`: the base's values first.
        let expansion = expanded(
            "#[dds(extensibility = \"mutable\")] struct Cat { lives: u8, #[dds(parent)] animal: \
             Animal }",
        );
        let text = format!(
            "let(__parent,(__field0,()))=<Animalas{codec}::DdsBase>::from_values::<(u8,())>(\
             __values)?;"
        );
        assert!(
            expansion.contains(&text),
            "no `{text}` in the expansion:\n{expansion}"
        );
        assert!(expansion.contains("extensibility:::zerodds_codec::codec::Extensibility::Mutable"));

        // A struct without a parent as a base: its members, then `__N`.
        let expansion = expanded("struct Animal { #[dds(key)] id: u8, name: String }");
        for text in [
            "let__out=__out.member(&self.id)?.member(&self.name)?;::core::result::Result::Ok(\
             __out)",
            "let(__field0,__input)=__input.member()?;let(__field1,__input)=__input.member()?;::\
             core::result::Result::Ok((Self{id:__field0,name:__field1},__input))",
            "let(__field0,(__field1,__rest))=__values;::core::result::Result::Ok((Self{id:\
             __field0,name:__field1},__rest))",
        ] {
            assert!(
                expansion.contains(text),
                "no `{text}` in the expansion:\n{expansion}"
            );
        }

        // A generic struct: no constant that names its parameters.
        let expansion = expanded(
            "#[dds(name = \"zoo::Tagged_{T}\")] struct Tagged<T> { #[dds(parent)] a: Animal, t: \
             T }",
        );
        assert!(!expansion.contains("__parent_is_a_struct"));
        assert!(!expansion.contains("LAYOUT.kind"));
        assert!(
            expansion.contains(".base(<Animalas::zerodds_codec::codec::DdsTypeInfo>::LAYOUT_REF)")
        );
    }

    /// Asserts that `error` spans the last `text` of the one-line `src`.
    fn assert_spans_last(error: &syn::Error, src: &str, text: &str) {
        let at = src.rfind(text).expect("the text is in the input");
        assert_eq!(
            (error.span().start(), error.span().end()),
            (
                LineColumn {
                    line: 1,
                    column: at
                },
                LineColumn {
                    line: 1,
                    column: at + text.len()
                }
            ),
            "the error spans the last `{text}` in {src}"
        );
    }

    /// GitHub #81: what `parent` cannot be is refused with a message: a
    /// second one (at its item), one beside another item of its field (at
    /// `parent`), a key member beside it (at the key field, DDS-XTypes 1.3
    /// §7.2.2.4.5: "The derived type does not define any key fields"), a
    /// type parameter as the base (at the type), `parent` on a union
    /// branch's field (at the attribute; every `dds` attribute there, which
    /// said nothing before) and on a type or a variant (darling's unknown
    /// item). A base that is no struct of the derive or of another
    /// extensibility does not compile (`a_struct_with_a_parent_derives_from_it`).
    #[test]
    fn a_parent_that_cannot_be_is_refused() {
        let twice = "a struct derives from one struct: one field is `#[dds(parent)]` (DDS-XTypes \
                     1.3 §7.2.2.4.5, single inheritance)";
        let alone = "`parent` stands alone on its field: the base is no member and takes no \
                     `key`, `optional`, `id`, `hashid`, `bound`, `name`, `with` or `idl`; its \
                     own members carry theirs (DDS-XTypes 1.3 §7.2.2.4.5)";
        let key = "a struct with a `parent` defines no key members: its keys are its base's \
                   (DDS-XTypes 1.3 §7.2.2.4.5)";
        let parameter = "the `parent` of a struct is a struct of derive(DdsType), not a type \
                         parameter: the derive names its members when the program compiles";
        let branch = "the attributes of a union branch stand on its variant, `#[dds(…)] V(T)`, \
                      not on its field; `parent` is for a field of a struct";
        for (src, at, message) in [
            (
                "struct S { #[dds(parent)] a: A, #[dds(parent)] b: B }",
                "parent",
                twice,
            ),
            (
                "struct S { #[dds(key)] kk: u8, #[dds(parent)] a: A }",
                "kk",
                key,
            ),
            (
                "struct S { #[dds(parent)] a: A, #[dds(key)] kk: u8 }",
                "kk",
                key,
            ),
            ("struct S<T> { #[dds(parent)] a: T, b: u8 }", "T", parameter),
            (
                "#[dds(discriminator = \"i32\")] enum U { #[dds(case = 1)] A(#[dds(parent)] B) }",
                "#[dds(parent)]",
                branch,
            ),
            (
                "#[dds(discriminator = \"i32\")] enum U { #[dds(case = 1)] A(#[dds(key)] u8) }",
                "#[dds(key)]",
                branch,
            ),
        ] {
            let error = refused(src);
            assert_eq!(error.to_string(), message, "{src}");
            assert_spans_last(&error, src, at);
        }
        for item in [
            "key",
            "optional",
            "id = 1",
            "hashid",
            "bound = 8",
            "name = \"x\"",
            "with = \"m::W\"",
            "idl = \"octet\"",
        ] {
            for src in [
                format!("struct S {{ #[dds(parent, {item})] a: A, b: u8 }}"),
                format!("struct S {{ #[dds({item})] #[dds(parent)] a: A, b: u8 }}"),
            ] {
                let error = refused(&src);
                assert_eq!(error.to_string(), alone, "{src}");
                assert_spans(&error, &src, "parent");
            }
        }
        for src in [
            "#[dds(parent)] struct S { a: u8 }",
            "enum E { #[dds(parent)] A, B }",
            "#[dds(discriminator = \"i32\")] enum U { #[dds(case = 1, parent)] A(u8) }",
        ] {
            let error = refused(src);
            assert!(
                error.to_string().starts_with("Unknown field: `parent`"),
                "{src}: {error}"
            );
        }
    }

    /// GitHub #97: a type with `from` (or `try_from`) and `into` gets the
    /// impls of a struct of the derive but `DdsBase` and `DdsBaseRead`,
    /// each handing over to the type they name: its member list,
    /// extensibility and description, its codec and member impls through
    /// the conversions, its DCPS constants. `from` reads through `From`,
    /// `try_from` through `TryFrom` and refuses at the offset the member
    /// began at; both write through `From<&Self>`. An enum takes them as a
    /// struct does, and `crate` stands beside them.
    #[test]
    fn gh97_a_type_with_from_and_into_hands_its_impls_to_the_type_they_name() {
        let codec = "::c::codec";
        let proxied = [
            "DdsTypeInfo",
            "DdsSerialize",
            "DdsDeserialize",
            "DdsMember",
            "DdsMemberRead",
            "DdsType",
        ];
        for src in [
            "#[dds(from = \"m::P\", into = \"m::P\", crate = \"::c\")] pub struct S(pub u8);",
            "#[dds(try_from = \"m::P\", into = \"m::P\", crate = \"::c\")] struct S { a: u8 }",
            "#[dds(from = \"m::P\", into = \"m::P\", crate = \"::c\")] enum S { A(u8), B }",
        ] {
            let found = derived(dds_type, src, &proxied);
            assert_eq!(
                found.traits.len(),
                proxied.len(),
                "{src}: {:?}",
                found.traits
            );
            assert!(
                !found
                    .traits
                    .iter()
                    .any(|(name, _)| name == "DdsBase" || name == "DdsBaseRead"),
                "{src}: no base impls, {:?}",
                found.traits
            );
            assert_eq!(found.inherent.len(), 1, "the impl of `idl()`: {src}");
            let tokens = expanded(src);
            for handed in [
                format!("typeMembers=<m::Pas{codec}::DdsTypeInfo>::Members;"),
                format!("typeExtensibility=<m::Pas{codec}::DdsTypeInfo>::Extensibility;"),
                format!("constLAYOUT:{codec}::TypeDesc=<m::Pas{codec}::DdsTypeInfo>::LAYOUT;"),
                format!(
                    "constLAYOUT_REF:&'static{codec}::TypeDesc=<m::Pas{codec}::DdsTypeInfo>::\
                     LAYOUT_REF;"
                ),
                format!("constDESC:{codec}::ValueDesc=<m::Pas{codec}::DdsMember>::DESC;"),
                format!(
                    "<m::Pas{codec}::DdsSerialize>::serialize(&<m::Pas::core::convert::From<&\
                     Self>>::from(self),__out)"
                ),
                format!(
                    "<m::Pas{codec}::DdsMember>::serialize_member(&<m::Pas::core::convert::\
                     From<&Self>>::from(self),__out)"
                ),
                format!(
                    "<m::Pas{codec}::DdsMember>::field_value(&<m::Pas::core::convert::From<&\
                     Self>>::from(self),__path)"
                ),
                "constTYPE_NAME:&'staticstr=<m::Pas::c::__private::dcps::DdsType>::TYPE_NAME;"
                    .to_string(),
                "constHAS_KEY:bool=<m::Pas::c::__private::dcps::DdsType>::HAS_KEY;".to_string(),
                "constIS_NESTED:bool=<m::Pas::c::__private::dcps::DdsType>::IS_NESTED;".to_string(),
                "constEXTENSIBILITY:::c::__private::dcps::Extensibility=<m::Pas::c::__private::\
                 dcps::DdsType>::EXTENSIBILITY;"
                    .to_string(),
            ] {
                assert!(tokens.contains(&handed), "{src}: no `{handed}` in {tokens}");
            }
            if src.contains("try_from") {
                assert!(
                    tokens.contains("<Selfas::core::convert::TryFrom<m::P>>::try_from(__value)"),
                    "{src}: {tokens}"
                );
                assert!(
                    tokens.contains("let__at=__input.position();"),
                    "{src}: {tokens}"
                );
                assert!(
                    tokens.contains("::c::WireError::refused(__at,"),
                    "{src}: {tokens}"
                );
                assert!(!tokens.contains("convert::From<m::P>"), "{src}: {tokens}");
            } else {
                assert!(
                    tokens.contains("<Selfas::core::convert::From<m::P>>::from(__value)"),
                    "{src}: {tokens}"
                );
                assert!(!tokens.contains("TryFrom"), "{src}: {tokens}");
                assert!(!tokens.contains("position()"), "{src}: {tokens}");
            }
        }
    }

    /// GitHub #97: what `from`, `try_from` and `into` cannot be is
    /// refused with a message, at the item that cannot be: both `from` and
    /// `try_from` (at the second), one without the other (at the one),
    /// two types, also two spellings of one (at `into`), a type with
    /// parameters (at them), a `#[dds(…)]` on a field or a variant (at the
    /// attribute), a Rust `union` (at `union`).
    #[test]
    fn gh97_from_and_into_that_cannot_be_are_refused() {
        let from_twice = "`from` or `try_from`: the type is read through one of them (GitHub #97)";
        let no_into = "`from` and `try_from` stand with `into` of the same type: the type is \
                       written as the type it is read as (GitHub #97)";
        let no_from = "`into` stands with `from` or `try_from` of the same type: the type is read \
                       as the type it is written as (GitHub #97)";
        let two_types = "`from` (or `try_from`) and `into` name one type, written alike: it is \
                         the IDL type, and a DDS type has one description (GitHub #97)";
        let generic = "a type with `from` and `into` takes no parameters or lifetimes: it is the \
                       one IDL type they name (GitHub #97)";
        let member = "a type with `from` and `into` has no members of its own: its members are \
                      those of the type they name, and a `#[dds(…)]` on its field or variant \
                      says nothing (GitHub #97)";
        for (src, at, message) in [
            (
                "#[dds(from = \"P\", try_from = \"Q\", into = \"P\")] struct S(u8);",
                "\"Q\"",
                from_twice,
            ),
            ("#[dds(from = \"P\")] struct S(u8);", "\"P\"", no_into),
            ("#[dds(try_from = \"P\")] struct S(u8);", "\"P\"", no_into),
            ("#[dds(into = \"P\")] struct S(u8);", "\"P\"", no_from),
            (
                "#[dds(from = \"P\", into = \"Q\")] struct S(u8);",
                "\"Q\"",
                two_types,
            ),
            (
                "#[dds(from = \"m::P\", into = \"P\")] struct S(u8);",
                "\"P\"",
                two_types,
            ),
            (
                "#[dds(from = \"P\", into = \"P\")] struct S<T>(T);",
                "<T>",
                generic,
            ),
            (
                "#[dds(from = \"P\", into = \"P\")] struct S<'a>(&'a str);",
                "<'a>",
                generic,
            ),
            (
                "#[dds(from = \"P\", into = \"P\")] struct S { #[dds(key)] a: u8 }",
                "#[dds(key)]",
                member,
            ),
            (
                "#[dds(from = \"P\", into = \"P\")] enum E { #[dds(case = 1)] A(u8) }",
                "#[dds(case = 1)]",
                member,
            ),
            (
                "#[dds(from = \"P\", into = \"P\")] enum E { A(#[dds(key)] u8) }",
                "#[dds(key)]",
                member,
            ),
            (
                "#[dds(from = \"P\", into = \"P\")] union U { a: u8 }",
                "union",
                "derive(DdsType) takes a struct or an enum",
            ),
        ] {
            let error = refused(src);
            assert_eq!(error.to_string(), message, "{src}");
            assert_spans(&error, src, at);
        }
    }

    /// GitHub #97: the items that describe an IDL type are that type's;
    /// beside `from` and `into` each is refused at its value, or at its
    /// word where it has none, whatever the value says.
    #[test]
    fn gh97_an_item_that_describes_an_idl_type_is_refused_beside_from_and_into() {
        for (item, at) in [
            ("name = \"m::S\"", "\"m::S\""),
            ("extensibility = \"final\"", "\"final\""),
            ("autoid = \"hash\"", "\"hash\""),
            ("nested", "nested"),
            ("codec = \"manual\"", "\"manual\""),
            ("codec = \"other\"", "\"other\""),
            ("bit_bound = 8", "8"),
            ("discriminator = \"i16\"", "\"i16\""),
            ("discriminator_idl = \"octet\"", "discriminator_idl"),
            ("key", "key"),
        ] {
            let name = item.split([' ', '=']).next().expect("a name");
            for src in [
                format!("#[dds(from = \"P\", into = \"P\", {item})] struct S(bool);"),
                format!("#[dds({item})] #[dds(try_from = \"P\", into = \"P\")] struct S(bool);"),
            ] {
                let error = refused(&src);
                assert_eq!(
                    error.to_string(),
                    format!(
                        "`{name}` describes an IDL type, and a type with `from` and `into` is \
                         the IDL type they name: `{name}` stands on that type (GitHub #97)"
                    ),
                    "{src}"
                );
                assert_spans(&error, &src, at);
            }
        }
    }

    /// GitHub #80 (projector arc 39, K19): the path of zerodds-codec from
    /// what the manifest of the crate being compiled says: zerodds-codec,
    /// also renamed, before the facade `zerodds` (`::zerodds::codec`); the
    /// crate being compiled by its own name; neither, `::zerodds_codec`.
    #[test]
    fn the_path_of_zerodds_codec_follows_the_manifest() {
        use proc_macro_crate::FoundCrate;
        let name = |name: &str| Some(FoundCrate::Name(name.to_string()));
        for (own, facade, path) in [
            (name("zerodds_codec"), None, "::zerodds_codec"),
            (name("zerodds_codec"), name("zerodds"), "::zerodds_codec"),
            (name("codec"), None, "::codec"),
            (Some(FoundCrate::Itself), None, "::zerodds_codec"),
            (None, name("zerodds"), "::zerodds::codec"),
            (None, name("dds"), "::dds::codec"),
            (None, Some(FoundCrate::Itself), "::zerodds::codec"),
            (None, None, "::zerodds_codec"),
        ] {
            assert_eq!(
                super::root_of(own.clone(), facade.clone(), "codec")
                    .to_string()
                    .replace(' ', ""),
                path,
                "{own:?}, {facade:?}"
            );
        }
    }

    /// GitHub #80: `crate = "…"` in `#[dds(…)]` and `#[wire(…)]` is the
    /// path every name of the expansion goes through, as written: on a
    /// struct, a struct with a parent, a union, an IDL enum and a
    /// `derive(WireRepr)` type no `zerodds_codec` is left. A value that is
    /// no path is refused at the value.
    #[test]
    fn crate_names_the_path_of_zerodds_codec() {
        for src in [
            "#[dds(crate = \"::zerodds::codec\", name = \"m::S\")] struct S { #[dds(key)] a: u8, \
             b: Vec<String>, c: Option<i32> }",
            "#[dds(crate = \"::zerodds::codec\", extensibility = \"mutable\")] struct C { \
             #[dds(parent)] a: A, b: u8 }",
            "#[dds(crate = \"::zerodds::codec\", discriminator = \"i32\", key)] enum U { \
             #[dds(case = 1, name = \"x\")] A(u8), #[dds(case = 2, name = \"x\")] B(u8), \
             #[dds(default)] C(i32, String) }",
            "#[dds(crate = \"::zerodds::codec\")] enum E { A, B }",
            "#[dds(crate = \"::zerodds::codec\")] struct P<T, const N: usize> { a: [T; N] }",
        ] {
            let expansion = expanded(src);
            assert!(
                expansion.contains("::zerodds::codec::codec::"),
                "the given path in the expansion of {src}"
            );
            assert!(
                !expansion.contains("zerodds_codec"),
                "`zerodds_codec` in the expansion of {src}:\n{expansion}"
            );
        }
        for (src, path) in [
            (
                "#[wire(idl = \"string\", crate = \"my::codec\")] struct C(String);",
                "my::codec::__private::wire::dds_member_via_wire_repr!",
            ),
            (
                "#[wire(crate = \"my::codec\", idl = \"uint32\")] struct C(u32);",
                "implmy::codec::WireReprforC",
            ),
        ] {
            let expansion = match wire_repr(&parse(src)) {
                Ok(tokens) => tokens.to_string().replace(' ', ""),
                Err(error) => panic!("refused: {error}; input {src}"),
            };
            assert!(expansion.contains(path), "no `{path}` in {expansion}");
            assert!(!expansion.contains("zerodds_codec"), "{expansion}");
        }
        let src = "#[dds(crate = \"1x\")] struct S { a: u8 }";
        let error = refused(src);
        assert_spans(&error, src, "\"1x\"");
    }

    #[test]
    fn is_option_true() {
        for ty_str in [
            "Option<T>",
            "(Option<T>)",
            "core::option::Option<T>",
            "(core::option::Option<T>)",
            "::core::option::Option<T>",
            "(::core::option::Option<T>)",
            "std::option::Option<T>",
            "(std::option::Option<T>)",
            "::std::option::Option<T>",
            "(::std::option::Option<T>)",
        ] {
            // Type
            let ty = syn::parse_str(ty_str).unwrap();
            assert!(super::is_option(&ty), "{ty_str}");

            // Group
            let group = Group::new(Delimiter::None, ty_str.parse().unwrap());
            let group = syn::parse2(TokenTree::Group(group).into()).unwrap();
            assert_matches!(group, Type::Group(_));
            assert!(super::is_option(&group), "{ty_str}");
        }
    }

    #[test]
    fn is_option_false() {
        for ty_str in [
            "T",
            "Option",
            "::Option<T>",
            "foo::Option<T>",
            "core::Option<T>",
            "std::Option<T>",
            "core::opt::Option<T>",
            "std::opt::Option<T>",
            "Option<T, U>",
            "Option<'a>",
            "&Option<T>",
            "(Option<T>,)",
            "<X as Y>::Option<T>",
        ] {
            // Type
            let ty = syn::parse_str(ty_str).unwrap();
            assert!(!super::is_option(&ty), "{ty_str}");

            // Group
            let group = Group::new(Delimiter::None, ty_str.parse().unwrap());
            let group = syn::parse2(TokenTree::Group(group).into()).unwrap();
            assert_matches!(group, Type::Group(_));
            assert!(!super::is_option(&group), "{ty_str}");
        }
    }

    /// The error of `src`, which must not expand.
    fn refused(src: &str) -> syn::Error {
        match dds_type(&parse(src)) {
            Err(error) => error,
            Ok(_) => panic!("expands: {src}"),
        }
    }

    /// The expansion of `src` without spaces, which must expand.
    fn expanded(src: &str) -> String {
        match dds_type(&parse(src)) {
            Ok(tokens) => tokens.to_string().replace(' ', ""),
            Err(error) => panic!("refused: {error}; input {src}"),
        }
    }

    /// Asserts that `error` spans `text`, which stands once in the
    /// one-line `src`.
    fn assert_spans(error: &syn::Error, src: &str, text: &str) {
        assert_eq!(src.matches(text).count(), 1, "`{text}` once in {src}");
        let at = src.find(text).expect("the text is in the input");
        assert_eq!(
            (error.span().start(), error.span().end()),
            (
                LineColumn {
                    line: 1,
                    column: at
                },
                LineColumn {
                    line: 1,
                    column: at + text.len()
                }
            ),
            "the error spans `{text}` in {src}"
        );
    }

    /// GitHub #92/#93: `key` and `optional` read the field's type as it
    /// is written. `key` on an `Option` in any of its spellings is refused
    /// at the type; `optional` on a path that is no such spelling too
    /// (`crate::Option<T>` is a re-export the macro cannot see through).
    #[test]
    fn key_and_optional_read_the_field_type_as_written() {
        for ty in [
            "Option<u8>",
            "core::option::Option<u8>",
            "::core::option::Option<u8>",
            "std::option::Option<u8>",
            "::std::option::Option<u8>",
        ] {
            let src = format!("struct S {{ #[dds(key)] a: {ty} }}");
            let error = refused(&src);
            assert_eq!(
                error.to_string(),
                "a @key member cannot be @optional (XTypes 1.3 §7.2.2.4.4.4.8)",
                "{src}"
            );
            assert_spans(&error, &src, ty);
            let src = format!("struct S {{ #[dds(optional)] a: {ty} }}");
            expanded(&src);
        }
        for ty in [
            "crate::Option<u8>",
            "other::Option<u8>",
            "Maybe<u8>",
            "Option<u8, u8>",
        ] {
            let src = format!("struct S {{ #[dds(optional)] a: {ty} }}");
            let error = refused(&src);
            assert_eq!(
                error.to_string(),
                "`optional` is on an `Option<T>` field: the `Option` is what makes the member \
                 @optional",
                "{src}"
            );
            assert_spans(&error, &src, ty);
        }
    }

    /// DDS-XTypes 1.3 §7.2.2.4.4.4.8: a key member of a type without
    /// parameters or lifetimes is held to its type's `DESC` by a constant
    /// assertion, the member type an adapter makes included, so a type
    /// spelled otherwise than `Option` (an alias, a re-export) that is
    /// one does not compile. A generic type and one with a lifetime have
    /// no such constant; the IDL front end refuses them when the model is
    /// built.
    #[test]
    fn a_key_member_is_held_to_a_desc_that_is_not_optional() {
        let codec = "::zerodds_codec::codec";
        let message = "\"`key` is on a field whose type is an `Option`: key members shall never be \
                       optional (DDS-XTypes 1.3 §7.2.2.4.4.4.8)\"";
        for (src, member) in [
            (
                "struct S { #[dds(key)] a: u32, b: String }",
                "u32".to_string(),
            ),
            (
                "struct S { #[dds(key)] a: crate::Option<u8> }",
                "crate::Option<u8>".to_string(),
            ),
            (
                "struct S { #[dds(key, with = \"m::A\")] a: other::Uuid }",
                format!("{codec}::With<m::A,other::Uuid>"),
            ),
        ] {
            let expansion = expanded(src);
            let assertion = format!(
                "const_:()=::core::assert!(!::core::matches!(<{member}as{codec}::DdsMember>::DESC,\
                 {codec}::ValueDesc::Optional{{..}}),{message});"
            )
            .replace(' ', "");
            assert!(
                expansion.contains(&assertion),
                "no `{assertion}` in the expansion of {src}"
            );
        }
        for src in [
            "struct S { a: u32 }",
            "struct P<T> { #[dds(key)] a: T }",
            "struct B<'a> { #[dds(key)] a: &'a str }",
        ] {
            assert!(
                !expanded(src).contains("!::core::matches!("),
                "a key assertion in the expansion of {src}"
            );
        }
    }

    /// An empty name (GitHub #95).
    const EMPTY: &str = "an empty IDL name: an identifier has at least one character (IDL 4.2 \
                         §7.2.3)";

    /// A type's name that is no scoped name.
    const SCOPED: &str = "an IDL scoped name: identifiers separated by `::`, as `app::Track`, \
                          each an ASCII letter, then ASCII letters, digits or `_` (IDL 4.2 \
                          §7.2.3), after one leading `_`, the escape of §7.2.3.2";

    /// A name of a member, a branch or an enumerator that is no
    /// identifier.
    const IDENTIFIER: &str = "an IDL identifier: an ASCII letter, then ASCII letters, digits or \
                              `_`, without `::` (IDL 4.2 §7.2.3), after one leading `_`, the \
                              escape of §7.2.3.2";

    /// `name = "…"` on a struct, a union and an IDL enum, `{}` where the
    /// value goes.
    const TYPE_NAMES: &[&str] = &[
        "#[dds(name = {})] struct S { a: u8 }",
        "#[dds(name = {}, discriminator = \"i32\")] enum U { #[dds(case = 1)] A(u8) }",
        "#[dds(name = {})] enum E { A, B }",
    ];

    /// `name = "…"` on a field, a union branch and an enumerator.
    const MEMBER_NAMES: &[&str] = &[
        "struct S { #[dds(name = {})] a: u8 }",
        "#[dds(discriminator = \"i32\")] enum U { #[dds(case = 1, name = {})] A(u8) }",
        "enum E { #[dds(name = {})] A, B }",
    ];

    /// The error of `template` with the string literal of `name` in it;
    /// it must span the literal.
    fn refused_name(template: &str, name: &str) -> syn::Error {
        let literal = format!("\"{name}\"");
        let src = template.replace("{}", &literal);
        let error = refused(&src);
        assert_spans(&error, &src, &literal);
        error
    }

    /// GitHub #95: an empty name has a message of its own on a type, a
    /// field, a union branch and an enumerator. Any other name that is no
    /// identifier gets the identifier's message on a field, a branch and
    /// an enumerator, which have no scoped name, and the scoped name's on
    /// a type. Each error spans the `name = "…"` value.
    #[test]
    fn a_name_that_is_no_idl_name_is_refused_at_its_value() {
        for template in TYPE_NAMES {
            for (name, message) in [
                ("", EMPTY),
                ("1x", SCOPED),
                ("app::1Track", SCOPED),
                ("app::", SCOPED),
                ("::app::Track", SCOPED),
                ("app-Track", SCOPED),
            ] {
                let error = refused_name(template, name);
                assert_eq!(error.to_string(), message, "{template} with {name:?}");
            }
        }
        for template in MEMBER_NAMES {
            for (name, message) in [
                ("", EMPTY),
                ("1x", IDENTIFIER),
                ("a::b", IDENTIFIER),
                ("a-b", IDENTIFIER),
            ] {
                let error = refused_name(template, name);
                assert_eq!(error.to_string(), message, "{template} with {name:?}");
            }
        }
    }

    /// IDL 4.2 §7.2.3.2: one leading `_` is the escape, and what follows
    /// it must be an identifier. `"_"` escapes nothing and `"__x"` escapes
    /// `_x`, which starts with no letter: both are refused at the
    /// `name = "…"` value on a type, a field, a branch and an enumerator,
    /// and a Rust identifier `__x` at the identifier.
    #[test]
    fn the_escape_alone_or_before_an_underscore_is_refused() {
        for template in TYPE_NAMES {
            for name in ["_", "__x", "app::_", "app::__Track"] {
                let error = refused_name(template, name);
                assert_eq!(error.to_string(), SCOPED, "{template} with {name:?}");
            }
        }
        for template in MEMBER_NAMES {
            for name in ["_", "__x", "_1"] {
                let error = refused_name(template, name);
                assert_eq!(error.to_string(), IDENTIFIER, "{template} with {name:?}");
            }
        }
        for (src, ident, message) in [
            ("struct S { __x: u8 }", "__x", IDENTIFIER),
            (
                "#[dds(discriminator = \"i32\")] enum U { #[dds(case = 1)] __A(u8) }",
                "__A",
                IDENTIFIER,
            ),
            ("enum E { __A, B }", "__A", IDENTIFIER),
            ("struct __S { a: u8 }", "__S", SCOPED),
            ("enum __E { A, B }", "__E", SCOPED),
        ] {
            let error = refused(src);
            assert_eq!(error.to_string(), message, "{src}");
            assert_spans(&error, src, ident);
        }
    }

    /// IDL 4.2 §7.2.3.2: `_x` is `x`, as the IDL front end reads it. The
    /// description, `TYPE_NAME`, the filter paths and the enumerator names
    /// hold the name without the escape, from `name = "…"` and from a Rust
    /// identifier alike; the IDL text escapes a keyword again.
    #[test]
    fn the_escape_is_no_part_of_the_name() {
        for (src, present, absent) in [
            (
                "struct S { _reserved: u8, #[dds(name = \"_note\")] b: String }",
                &[
                    "MemberDesc::new(\"reserved\")",
                    "MemberDesc::new(\"note\")",
                    "\"reserved\"=><u8as",
                    "\"note\"=><Stringas",
                ][..],
                &["\"_reserved\"", "\"_note\""][..],
            ),
            (
                "#[dds(name = \"_app::_Track\")] struct S { a: u8 }",
                &["constTYPE_NAME:&'staticstr=\"app::Track\";"][..],
                &["_app", "_Track"][..],
            ),
            (
                "struct _Track { a: u8 }",
                &["constTYPE_NAME:&'staticstr=\"Track\";"][..],
                &["\"_Track\""][..],
            ),
            (
                "#[dds(name = \"app::_Pair_{T}\")] struct P<T> { a: T }",
                &["constTYPE_NAME:&'staticstr=\"app::Pair_{T}\";"][..],
                &["_Pair"][..],
            ),
            (
                "#[dds(discriminator = \"i32\")] enum U { #[dds(case = 1)] _A(u8), #[dds(case = \
                 2, name = \"_long\")] B(u8) }",
                &["CaseDesc::new(\"A\",", "CaseDesc::new(\"long\","][..],
                &["\"_A\"", "\"_long\""][..],
            ),
            (
                "#[dds(name = \"_app::_Color\")] enum E { _Red, #[dds(name = \"_Green\")] G }",
                &[
                    "TypeDesc::enumeration(\"app::Color\",",
                    "EnumeratorDesc{name:\"Red\",",
                    "EnumeratorDesc{name:\"Green\",",
                    "Self::_Red=>\"Red\",",
                ][..],
                &["\"_Red\"", "\"_Green\"", "\"_app"][..],
            ),
        ] {
            let expansion = expanded(src);
            for text in present {
                assert!(
                    expansion.contains(text),
                    "no `{text}` in the expansion of {src}"
                );
            }
            for text in absent {
                assert!(
                    !expansion.contains(text),
                    "`{text}` in the expansion of {src}"
                );
            }
        }
    }

    /// IDL 4.2 §7.2.3.1 and §7.2.3.2: names collide without case and
    /// without the escape, between two members, two branches and a member
    /// and its struct; the error stands at the second Rust identifier.
    /// Two branches of one name, `_A` and `A`, are one branch since GitHub
    /// #96 (`variants_that_share_an_idl_name_are_one_branch`); `_a` and
    /// `A` differ in case and collide.
    #[test]
    fn names_collide_without_the_escape() {
        let members = "two members with one IDL name, compared without case (IDL 4.2 \
                       §7.2.3.1) and without the escape `_` (§7.2.3.2)";
        let branches = "two branches with one IDL name, compared without case (IDL 4.2 \
                        §7.2.3.1) and without the escape `_` (§7.2.3.2)";
        let like_struct = "a member named like its struct, which IDL 4.2 §7.5 refuses: the \
                           struct's name is declared in its own scope";
        for (src, second, message) in [
            ("struct S { _x: u8, x: u8 }", "x", members),
            ("struct S { x: u8, _X: u8 }", "_X", members),
            (
                "struct S { #[dds(name = \"_b\")] a: u8, b: u8 }",
                "b",
                members,
            ),
            ("struct S { _s: u8 }", "_s", like_struct),
            (
                "#[dds(name = \"app::_Track\")] struct S { track: u8 }",
                "track",
                like_struct,
            ),
            (
                "#[dds(discriminator = \"i32\")] enum U { #[dds(case = 1)] _a(u8), #[dds(case = \
                 2)] A(u8) }",
                "A",
                branches,
            ),
        ] {
            let error = refused(src);
            assert_eq!(error.to_string(), message, "{src}");
            let at = columns_of(src, second);
            let column = *at.last().expect("the second identifier");
            assert_eq!(
                (error.span().start(), error.span().end()),
                (
                    LineColumn { line: 1, column },
                    LineColumn {
                        line: 1,
                        column: column + second.len()
                    }
                ),
                "the error spans the last `{second}` of {src}"
            );
        }
    }

    /// syn 3 reads a default field value (`a: u32 = 5`). derive(DdsType)
    /// has no IDL for it and refuses it at `= value`, on a field with and
    /// without attributes of its own.
    #[test]
    fn a_default_field_value_is_refused_at_the_value() {
        for (src, value) in [
            ("struct S { a: u32 = 5 }", "= 5"),
            (
                "struct S { #[dds(key)] a: u32, #[dds(bound = 8)] b: String = String::new() }",
                "= String::new()",
            ),
            ("struct P<T> { a: T, b: Option<u8> = Some(1) }", "= Some(1)"),
        ] {
            let error = refused(src);
            assert_eq!(
                error.to_string(),
                "a default field value, which derive(DdsType) does not carry: it writes no IDL \
                 @default (IDL 4.2 §8.3.3.1), and a member's default is its type's (DDS-XTypes \
                 1.3 Table 9)",
                "{src}"
            );
            assert_spans(&error, src, value);
        }
    }

    /// GitHub #85: darling reads the attributes. An item no place takes is
    /// refused at the item, with the closest name it knows or, where none
    /// is close, the names it takes; on the type, a field, an enumerator,
    /// a union branch and `#[wire(…)]`.
    #[test]
    fn an_unknown_item_is_refused_at_the_item() {
        // darling lists the values an item could have only when there are
        // fewer than ten of them (`ErrorUnknownValue`'s `Display`,
        // darling_core 0.24.1 `error/kind.rs`): the thirteen of a type
        // (`autoid`, `bit_bound`, `codec`, `crate`, `discriminator`,
        // `discriminator_idl`, `extensibility`, `from`, `into`, `key`, `name`,
        // `nested`, `try_from`) are not listed, the nine of a field and of a
        // variant are.
        let field_names = "`bound`, `hashid`, `id`, `idl`, `key`, `name`, `optional`, `parent`, \
                           `with`";
        let variant_names = "`bound`, `case`, `default`, `hashid`, `id`, `idl`, `name`, \
                             `no_member`, `value`";
        for (derive, src, item, message) in [
            (
                dds_type as Derive,
                "#[dds(nme = \"m::S\")] struct S { a: u8 }",
                "nme = \"m::S\"",
                "Unknown field: `nme`. Did you mean `name`?".to_string(),
            ),
            (
                dds_type,
                "#[dds(extensibility = \"final\", zzz)] struct S { a: u8 }",
                "zzz",
                "Unknown field: `zzz`".to_string(),
            ),
            (
                dds_type,
                "struct S { #[dds(key)] #[dds(optinal)] a: Option<u8> }",
                "optinal",
                "Unknown field: `optinal`. Did you mean `optional`?".to_string(),
            ),
            (
                dds_type,
                "struct S { #[dds(zzz = 1, key)] a: u8 }",
                "zzz = 1",
                format!("Unknown field: `zzz`. Available values: {field_names}"),
            ),
            (
                dds_type,
                "enum E { #[dds(zzz = \"X\")] A, B }",
                "zzz = \"X\"",
                format!("Unknown field: `zzz`. Available values: {variant_names}"),
            ),
            (
                dds_type,
                "#[dds(discriminator = \"i32\")] enum U { #[dds(case = 1)] A(u8), \
                 #[dds(defualt)] B(i32, u8) }",
                "defualt",
                "Unknown field: `defualt`. Did you mean `default`?".to_string(),
            ),
            (
                wire_repr,
                "#[wire(idl = \"string\", kind = \"text\")] struct C(String);",
                "kind = \"text\"",
                "Unknown field: `kind`. Available values: `crate`, `idl`".to_string(),
            ),
        ] {
            let error = match derive(&parse(src)) {
                Err(error) => error,
                Ok(_) => panic!("expands: {src}"),
            };
            assert_eq!(error.to_string(), message, "{src}");
            assert_spans(&error, src, item);
        }
    }

    /// darling hands the last item of a list over as a literal and any
    /// other as an expression; an integer (`value`, `id`, `bound`) and a
    /// label read the same in either position, a negative one included,
    /// and `case = [a, b]` is the labels of one case.
    #[test]
    fn an_item_reads_the_same_in_any_position_of_its_list() {
        for (src, present) in [
            (
                "enum E { #[dds(value = -1, name = \"X\")] A, #[dds(name = \"Y\", value = -3)] B }",
                &[
                    "EnumeratorDesc{name:\"X\",value:::core::option::Option::Some(-1i32)}",
                    "EnumeratorDesc{name:\"Y\",value:::core::option::Option::Some(-3i32)}",
                ][..],
            ),
            (
                "#[dds(discriminator = \"i16\")] enum U { #[dds(case = -1, id = 7)] A(u8), \
                 #[dds(id = 8, case = -2)] B(u8), #[dds(case = [3, -4], bound = 9)] C(i16, \
                 String), #[dds(bound = 10, case = [5, 6])] D(i16, String) }",
                &[
                    "label(&(-1))",
                    "label(&(-2))",
                    "::std::vec![<i16as::zerodds_codec::codec::Discriminator>::label(&(3)),\
                     <i16as::zerodds_codec::codec::Discriminator>::label(&(-4))]",
                    "::std::vec![<i16as::zerodds_codec::codec::Discriminator>::label(&(5)),\
                     <i16as::zerodds_codec::codec::Discriminator>::label(&(6))]",
                    ".id(7)",
                    ".id(8)",
                    ".bound(9)",
                    ".bound(10)",
                ][..],
            ),
            (
                "struct S { #[dds(id = 4, hashid)] a: u8, #[dds(hashid = \"t\", bound = 5)] b: \
                 String }",
                &[
                    "MemberDesc::new(\"a\").id(4).hash_id(::zerodds_codec::codec::HashId::Name)",
                    "MemberDesc::new(\"b\").hash_id(::zerodds_codec::codec::HashId::Text(\"t\"))\
                     .bound(5)",
                ][..],
            ),
        ] {
            let expansion = expanded(src);
            for text in present {
                assert!(
                    expansion.contains(text),
                    "no `{text}` in the expansion of {src}"
                );
            }
        }
    }
}
