// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors

//! Crate `zerodds-flatdata-derive`. Safety classification: **STANDARD**
//! (the proc-macro generates `unsafe impl FlatStruct` — layout
//! guarantees are checked by the macro itself, not by a caller comment).
//!
//! `#[derive(FlatStruct)]` for
//! [`zerodds_flatdata::FlatStruct`](https://docs.rs/zerodds-flatdata).
//!
//! Spec: `docs/specs/zerodds-flatdata-1.0.md` §1.2 (derive macro).
//!
//! ## Layer position
//!
//! Layer 4 — Core Services (proc-macro for `zerodds-flatdata`).
//!
//! ## Public API
//!
//! - `#[derive(FlatStruct)]` — generates `unsafe impl FlatStruct for T`
//!   with `TYPE_HASH = sha256(type_name + field_layout)[..16]`.
//!
//! ## Compile-time checks
//!
//! The macro rejects with `compile_error!` when:
//! - `T` is an `enum` or `union` (layout not stable).
//! - `T` carries neither `#[repr(C)]` nor `#[repr(transparent)]`
//!   (the default repr is undefined).
//!
//! The `Copy + 'static + Send + Sync` bounds are enforced by the trait
//! itself — the compiler emits understandable errors when attempting to
//! derive on a non-`Copy` type.
//!
//! ## The path of `zerodds-flatdata`
//!
//! The impl names the trait through the path the crate being compiled
//! knows `zerodds-flatdata` by (GitHub #80): its manifest
//! (`CARGO_MANIFEST_DIR`, read through `proc-macro-crate`, which follows a
//! `package = "…"` rename, also one of `[workspace.dependencies]`) names
//! `zerodds-flatdata`, `::zerodds_flatdata` or the name it is renamed to;
//! else the facade `zerodds`, `::zerodds::flatdata` (its feature
//! `flatdata`); else `::zerodds_flatdata`. `#[flat(crate = "path")]`
//! names it as written, a path to `zerodds-flatdata` or to a module that
//! re-exports it whole.
//!
//! ## Example
//!
//! ```ignore
//! use zerodds_flatdata_derive::FlatStruct;
//!
//! #[derive(Copy, Clone, FlatStruct)]
//! #[repr(C)]
//! struct Pose { x: f64, y: f64, z: f64 }
//! ```

#![warn(missing_docs)]

use proc_macro::TokenStream;
use proc_macro_crate::FoundCrate;
use proc_macro2::Span;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use sha2::{Digest, Sha256};
use syn::{Attribute, Data, DeriveInput, Fields, LitStr, Path, parse_macro_input};

/// `#[derive(FlatStruct)]` — generates `unsafe impl FlatStruct for T`.
#[proc_macro_derive(FlatStruct, attributes(flat))]
pub fn derive_flat_struct(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(input).unwrap_or_else(|e| e.to_compile_error().into())
}

fn expand(input: DeriveInput) -> Result<TokenStream, syn::Error> {
    expand_tokens(input).map(Into::into)
}

fn expand_tokens(input: DeriveInput) -> Result<TokenStream2, syn::Error> {
    let root = match flat_crate(&input.attrs)? {
        Some(path) => quote!(#path),
        None => root_of(
            proc_macro_crate::crate_name("zerodds-flatdata").ok(),
            proc_macro_crate::crate_name("zerodds").ok(),
        ),
    };
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let layout_string = match &input.data {
        Data::Struct(s) => layout_signature(name, &s.fields),
        Data::Enum(_) => {
            return Err(syn::Error::new_spanned(
                &input,
                "FlatStruct cannot be derived on an enum — repr(C) enum layout is not stable",
            ));
        }
        Data::Union(_) => {
            return Err(syn::Error::new_spanned(
                &input,
                "FlatStruct cannot be derived on a union",
            ));
        }
    };

    if !has_repr_c_or_transparent(&input.attrs) {
        return Err(syn::Error::new_spanned(
            &input,
            "FlatStruct requires #[repr(C)] or #[repr(transparent)] — \
             Default repr Rust has undefined field layout, hence \
             would be `as_bytes()`/`from_bytes_unchecked()` UB",
        ));
    }

    let mut hasher = Sha256::new();
    hasher.update(layout_string.as_bytes());
    let digest = hasher.finalize();
    let hash_bytes: [u8; 16] = match digest[..16].try_into() {
        Ok(b) => b,
        Err(_) => {
            return Err(syn::Error::new_spanned(
                &input,
                "internal: sha256 truncate to 16 bytes failed",
            ));
        }
    };
    let hash_tokens = hash_bytes.iter().map(|b| quote! { #b });

    let expanded: TokenStream2 = quote! {
        // SAFETY: derive(FlatStruct) checks `repr(C)`/`repr(transparent)`
        // and rejects enum/union. The trait bounds `Copy + 'static + Send +
        // Sync` are enforced by the compiler via the trait definition.
        // TYPE_HASH is SHA-256 over `<TypeName>{<field>:<ty>,...}`,
        // detecting type rename / field add/remove / field reorder /
        // field type change.
        #[automatically_derived]
        unsafe impl #impl_generics #root::FlatStruct for #name #ty_generics #where_clause {
            const TYPE_HASH: [u8; 16] = [#( #hash_tokens ),*];
        }
    };
    Ok(expanded)
}

/// `#[flat(crate = "path")]`: the path of `zerodds-flatdata` as written.
/// Another item, and `crate` given twice, are refused at the item.
fn flat_crate(attrs: &[Attribute]) -> Result<Option<Path>, syn::Error> {
    let mut found: Option<Path> = None;
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("flat")) {
        attr.parse_nested_meta(|meta| {
            if !meta.path.is_ident("crate") {
                return Err(meta
                    .error("`#[flat(…)]` takes `crate = \"path\"`, the path of zerodds-flatdata"));
            }
            if found.is_some() {
                return Err(meta.error("`crate` is given once"));
            }
            let value: LitStr = meta.value()?.parse()?;
            found = Some(value.parse()?);
            Ok(())
        })?;
    }
    Ok(found)
}

/// The path of `zerodds-flatdata` from what the manifest says of it and of
/// the facade `zerodds` (GitHub #80): `::zerodds_flatdata` (or the name it
/// is renamed to), else `::zerodds::flatdata`, else `::zerodds_flatdata`.
/// The crate itself names itself as its examples and tests do.
fn root_of(own: Option<FoundCrate>, facade: Option<FoundCrate>) -> TokenStream2 {
    match (own, facade) {
        (Some(found), _) => crate_path(found, "zerodds_flatdata"),
        (None, Some(found)) => {
            let facade = crate_path(found, "zerodds");
            quote!(#facade::flatdata)
        }
        (None, None) => crate_path(FoundCrate::Itself, "zerodds_flatdata"),
    }
}

/// `::name` of a crate as the manifest names it; the crate being compiled
/// by `itself`.
fn crate_path(found: FoundCrate, itself: &str) -> TokenStream2 {
    let name = match found {
        FoundCrate::Itself => itself.to_string(),
        FoundCrate::Name(name) => name,
    };
    let ident = syn::parse_str::<syn::Ident>(&name)
        .unwrap_or_else(|_| syn::Ident::new(itself, Span::call_site()));
    quote!(::#ident)
}

fn has_repr_c_or_transparent(attrs: &[Attribute]) -> bool {
    for attr in attrs {
        if !attr.path().is_ident("repr") {
            continue;
        }
        let mut found = false;
        let _ = attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("C") || meta.path.is_ident("transparent") {
                found = true;
            }
            Ok(())
        });
        if found {
            return true;
        }
    }
    false
}

/// Builds a layout string for SHA-256.
///
/// Format: `<TypeName>{<field-name>:<field-ty-string>,...}`. With this,
/// the hash detects:
/// - Type rename → new hash.
/// - Field add/remove → new hash.
/// - Field reorder → new hash.
/// - Field type change → new hash.
fn layout_signature(name: &syn::Ident, fields: &Fields) -> String {
    let mut s = name.to_string();
    s.push('{');
    match fields {
        Fields::Named(f) => {
            for (i, field) in f.named.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                if let Some(id) = &field.ident {
                    s.push_str(&id.to_string());
                    s.push(':');
                }
                s.push_str(&type_signature(&field.ty));
            }
        }
        Fields::Unnamed(f) => {
            for (i, field) in f.unnamed.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                s.push_str(&type_signature(&field.ty));
            }
        }
        Fields::Unit => {
            s.push_str("()");
        }
    }
    s.push('}');
    s
}

fn type_signature(ty: &syn::Type) -> String {
    quote! { #ty }.to_string().replace(' ', "")
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::unreachable,
    clippy::panic
)]
mod tests {
    use super::{expand_tokens, has_repr_c_or_transparent, layout_signature, root_of};
    use proc_macro_crate::FoundCrate;
    use syn::{DeriveInput, parse_str};

    fn parse(src: &str) -> DeriveInput {
        parse_str::<DeriveInput>(src).expect("parse")
    }

    fn reject_reason(src: &str) -> String {
        match expand_tokens(parse(src)) {
            Err(e) => e.to_string(),
            Ok(_) => panic!("expansion must be refused: {src}"),
        }
    }

    /// Spec §1.2 — the macro refuses an `enum`: `repr(C)` enum layout is
    /// not the fixed byte layout `from_bytes_unchecked` relies on.
    #[test]
    fn derive_rejects_enum() {
        let msg = reject_reason("#[repr(C)] enum E { A, B }");
        assert!(msg.contains("enum"), "{msg}");
    }

    /// Spec §1.2 — the macro refuses a `union`.
    #[test]
    fn derive_rejects_union() {
        let msg = reject_reason("#[repr(C)] union U { a: u32, b: f32 }");
        assert!(msg.contains("union"), "{msg}");
    }

    /// Spec §1.2 — a struct without `#[repr(C)]` / `#[repr(transparent)]`
    /// is refused: the default Rust repr has no guaranteed field order, so
    /// the byte cast would be undefined behaviour.
    #[test]
    fn derive_rejects_struct_without_repr_c() {
        let msg = reject_reason("struct S { a: u32, b: u32 }");
        assert!(msg.contains("repr(C)"), "{msg}");
    }

    /// Spec §1.2 — `#[repr(transparent)]` and `#[repr(C)]` are the two
    /// accepted forms; `#[repr(packed)]` alone is not.
    #[test]
    fn repr_attribute_gate_accepts_c_and_transparent_only() {
        assert!(has_repr_c_or_transparent(
            &parse("#[repr(C)] struct S;").attrs
        ));
        assert!(has_repr_c_or_transparent(
            &parse("#[repr(transparent)] struct S(u32);").attrs
        ));
        assert!(has_repr_c_or_transparent(
            &parse("#[repr(C, packed)] struct S { a: u8 }").attrs
        ));
        assert!(!has_repr_c_or_transparent(
            &parse("#[repr(packed)] struct S { a: u8 }").attrs
        ));
        assert!(!has_repr_c_or_transparent(
            &parse("struct S { a: u8 }").attrs
        ));
    }

    /// Spec §1.2 — `TYPE_HASH` is taken over
    /// `<TypeName>{<field-name>:<field-ty>,...}`, so a rename, a reorder,
    /// a type change and an added field each produce a different string.
    #[test]
    fn layout_signature_covers_name_order_and_types() {
        let sig = |src: &str| {
            let input = parse(src);
            match &input.data {
                syn::Data::Struct(s) => layout_signature(&input.ident, &s.fields),
                _ => unreachable!("struct expected"),
            }
        };
        let base = sig("#[repr(C)] struct Pose { x: f64, y: f64 }");
        assert_eq!(base, "Pose{x:f64,y:f64}");
        assert_ne!(base, sig("#[repr(C)] struct Pose2 { x: f64, y: f64 }"));
        assert_ne!(base, sig("#[repr(C)] struct Pose { y: f64, x: f64 }"));
        assert_ne!(base, sig("#[repr(C)] struct Pose { x: f32, y: f64 }"));
        assert_ne!(
            base,
            sig("#[repr(C)] struct Pose { x: f64, y: f64, z: f64 }")
        );
        assert_eq!(sig("#[repr(C)] struct Unit;"), "Unit{()}");
        assert_eq!(sig("#[repr(transparent)] struct W(u32);"), "W{u32}");
    }

    /// GitHub #80 (projector arc 39, K19): the path of zerodds-flatdata
    /// from what the manifest says: the crate itself, also renamed, before
    /// the facade `zerodds` (`::zerodds::flatdata`); the crate being
    /// compiled by its own name; neither, `::zerodds_flatdata`.
    #[test]
    fn the_path_of_zerodds_flatdata_follows_the_manifest() {
        let name = |name: &str| Some(FoundCrate::Name(name.to_string()));
        for (own, facade, path) in [
            (name("zerodds_flatdata"), None, "::zerodds_flatdata"),
            (name("flat"), name("zerodds"), "::flat"),
            (Some(FoundCrate::Itself), None, "::zerodds_flatdata"),
            (None, name("zerodds"), "::zerodds::flatdata"),
            (None, name("dds"), "::dds::flatdata"),
            (None, Some(FoundCrate::Itself), "::zerodds::flatdata"),
            (None, None, "::zerodds_flatdata"),
        ] {
            assert_eq!(root_of(own, facade).to_string().replace(' ', ""), path);
        }
    }

    /// `#[flat(crate = "path")]` names the path as written; another item,
    /// `crate` twice and a value that is no path are refused.
    #[test]
    fn flat_crate_names_the_path_of_zerodds_flatdata() {
        for (src, path) in [
            (
                "#[flat(crate = \"::zerodds::flatdata\")] #[repr(C)] struct P { x: f64 }",
                "unsafe impl ::zerodds::flatdata::FlatStruct for P",
            ),
            (
                "#[repr(C)] #[flat(crate = \"my::flat\")] struct P { x: f64 }",
                "unsafe impl my::flat::FlatStruct for P",
            ),
        ] {
            let tokens = expand_tokens(parse(src)).expect("the expansion");
            assert!(
                tokens
                    .to_string()
                    .replace(' ', "")
                    .contains(&path.replace(' ', "")),
                "no `{path}` in the expansion of {src}: {tokens}"
            );
        }
        for (src, message) in [
            (
                "#[flat(krate = \"x\")] #[repr(C)] struct P { x: f64 }",
                "`#[flat(…)]` takes `crate = \"path\"`, the path of zerodds-flatdata",
            ),
            (
                "#[flat(crate = \"a\", crate = \"b\")] #[repr(C)] struct P { x: f64 }",
                "`crate` is given once",
            ),
            (
                "#[flat(crate = \"a\")] #[flat(crate = \"b\")] #[repr(C)] struct P { x: f64 }",
                "`crate` is given once",
            ),
        ] {
            assert_eq!(reject_reason(src), message, "{src}");
        }
        reject_reason("#[flat(crate = \"1x\")] #[repr(C)] struct P { x: f64 }");
    }
}
