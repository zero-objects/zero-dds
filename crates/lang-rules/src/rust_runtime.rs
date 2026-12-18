// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! Where the generated Rust finds the ZeroDDS runtime crates.
//!
//! The generated codec names `zerodds-wire` (the writers and readers, the
//! `WireRepr` conversions), a `long double` names `zerodds-float128`, and
//! the `DdsType` impls of `zerodds-build` name `zerodds-dcps` and
//! `zerodds-types`. By default each by its own crate name,
//! `zerodds_wire::…`: the consumer depends on each crate
//! ([`RuntimeRoot::Crates`]). A consumer that depends on one crate that
//! re-exports them as modules, as the facade `zerodds` does (`wire`,
//! `float128`, `dcps`, `types`), has the generated code reach them through
//! that crate's path: `::zerodds::wire::…` ([`RuntimeRoot::Facade`]).
//!
//! The root of a build comes from [`RuntimeRootScope`]
//! (`zerodds_build::Config::runtime_path`). The emitters of `zerodds-idlc`
//! (the interface and type-pair columns) write the crate names.

use std::cell::RefCell;

use zerodds_lang_cst::common::Path;

/// A runtime crate the generated Rust names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RuntimeCrate {
    /// `zerodds-wire`: the writers, readers and conversions of the codec.
    Wire,
    /// `zerodds-float128`: the IDL `long double`.
    Float128,
    /// `zerodds-dcps`: `DdsType`, its errors and the filter values.
    Dcps,
    /// `zerodds-types`: `TypeIdentifier`, `TypeObject`.
    Types,
}

impl RuntimeCrate {
    /// The crate's name as a path root: `zerodds_wire`.
    #[must_use]
    pub const fn crate_name(self) -> &'static str {
        match self {
            Self::Wire => "zerodds_wire",
            Self::Float128 => "zerodds_float128",
            Self::Dcps => "zerodds_dcps",
            Self::Types => "zerodds_types",
        }
    }

    /// The crate's module in a facade: `wire`.
    #[must_use]
    pub const fn module(self) -> &'static str {
        match self {
            Self::Wire => "wire",
            Self::Float128 => "float128",
            Self::Dcps => "dcps",
            Self::Types => "types",
        }
    }
}

/// Where the generated Rust reaches the runtime crates from.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum RuntimeRoot {
    /// Each crate by its own name: `zerodds_wire::Writer`. The consumer
    /// names each crate the generated code uses as a dependency.
    #[default]
    Crates,
    /// Each crate as a module of the path given: with `::zerodds`,
    /// `::zerodds::wire::Writer`. The consumer names the crate of that
    /// path.
    Facade(String),
}

impl RuntimeRoot {
    /// The root of `krate`, as Rust text: `zerodds_wire` or
    /// `::zerodds::wire`.
    #[must_use]
    pub fn of(&self, krate: RuntimeCrate) -> String {
        match self {
            Self::Crates => krate.crate_name().to_string(),
            Self::Facade(path) => format!("{path}::{}", krate.module()),
        }
    }
}

/// Whether `text` is a Rust path a facade can be reached by: identifiers
/// separated by `::`, a leading `::` allowed (`::zerodds`, `crate::rt`).
#[must_use]
pub fn is_runtime_path(text: &str) -> bool {
    let rest = text.strip_prefix("::").unwrap_or(text);
    !rest.is_empty()
        && rest.split("::").all(|segment| {
            let mut chars = segment.chars();
            chars
                .next()
                .is_some_and(|first| first == '_' || first.is_ascii_alphabetic())
                && chars.all(|c| c == '_' || c.is_ascii_alphanumeric())
                && segment != "_"
        })
}

thread_local! {
    static ROOT: RefCell<RuntimeRoot> = const { RefCell::new(RuntimeRoot::Crates) };
}

/// Selects where the generated Rust reaches the runtime crates from, on
/// the current thread until dropped.
///
/// A scope and not a parameter for the reason
/// [`crate::adapter::cst::RustMapFormScope`] is one: every walk of the Rust
/// column names the runtime, and a parameter would have to reach each of
/// them.
#[derive(Debug)]
pub struct RuntimeRootScope {
    previous: RuntimeRoot,
}

impl RuntimeRootScope {
    /// Selects `root` on this thread.
    #[must_use]
    pub fn enter(root: RuntimeRoot) -> Self {
        let previous = ROOT.with(|cell| cell.replace(root));
        Self { previous }
    }
}

impl Drop for RuntimeRootScope {
    fn drop(&mut self) {
        let previous = core::mem::take(&mut self.previous);
        ROOT.with(|cell| {
            cell.replace(previous);
        });
    }
}

/// The root of `krate` in force on this thread, as Rust text.
#[must_use]
pub fn root(krate: RuntimeCrate) -> String {
    ROOT.with(|cell| cell.borrow().of(krate))
}

/// The path to `rest` in `krate`, from the root in force on this thread:
/// `zerodds_wire::Endianness::Big`, or `::zerodds::wire::Endianness::Big`.
///
/// A leading `::` is an empty first segment, which the Rust renderer
/// writes as the `::` it stands for.
#[must_use]
pub fn path(krate: RuntimeCrate, rest: &[&str]) -> Path {
    let root = root(krate);
    let mut segments: Vec<&str> = root.split("::").collect();
    segments.extend_from_slice(rest);
    Path::new(&segments)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rendered(path: &Path) -> String {
        path.segments()
            .iter()
            .map(zerodds_lang_cst::common::Ident::as_str)
            .collect::<Vec<_>>()
            .join("::")
    }

    #[test]
    fn the_default_names_each_crate() {
        assert_eq!(root(RuntimeCrate::Wire), "zerodds_wire");
        assert_eq!(
            rendered(&path(RuntimeCrate::Float128, &["Float128", "ZERO"])),
            "zerodds_float128::Float128::ZERO"
        );
    }

    #[test]
    fn a_facade_names_each_crate_as_its_module() {
        let _root = RuntimeRootScope::enter(RuntimeRoot::Facade(String::from("::zerodds")));
        assert_eq!(root(RuntimeCrate::Dcps), "::zerodds::dcps");
        assert_eq!(root(RuntimeCrate::Types), "::zerodds::types");
        assert_eq!(
            rendered(&path(RuntimeCrate::Wire, &["Endianness", "Big"])),
            "::zerodds::wire::Endianness::Big"
        );
        assert_eq!(
            rendered(&path(RuntimeCrate::Float128, &["Float128"])),
            "::zerodds::float128::Float128"
        );
    }

    #[test]
    fn the_scope_restores_the_root_before_it() {
        {
            let _root = RuntimeRootScope::enter(RuntimeRoot::Facade(String::from("crate::rt")));
            assert_eq!(root(RuntimeCrate::Wire), "crate::rt::wire");
        }
        assert_eq!(root(RuntimeCrate::Wire), "zerodds_wire");
    }

    #[test]
    fn a_runtime_path_is_a_rust_path() {
        for good in ["::zerodds", "zerodds", "crate::rt", "::a_b::c1", "_x"] {
            assert!(is_runtime_path(good), "{good}");
        }
        for bad in [
            "",
            "::",
            "zerodds::",
            "::zerodds::",
            "a-b",
            "1a",
            "a::_",
            "a b",
            "a<b>",
        ] {
            assert!(!is_runtime_path(bad), "{bad}");
        }
    }
}
