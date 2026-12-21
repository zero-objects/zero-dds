// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! Where the generated code reaches the runtime from when
//! [`crate::Config::runtime_path`] is not called: the manifest of the crate
//! whose build script runs decides (GitHub #80).
//!
//! A dependency is read as `zerodds-derive` reads it for the path of
//! `zerodds-codec` (`crates/derive/src/lib.rs`, `codec_root`, through
//! `proc-macro-crate`): it is the package its `package = "…"` names, else
//! its key, through `[workspace.dependencies]` for `workspace = true`; Rust
//! reaches it by its key with `-` written as `_`, the crate's own package by
//! its own name; `[build-dependencies]` are not read.
//!
//! Which tables count differs from the derive. `proc-macro-crate` reads
//! `[dependencies]` and `[dev-dependencies]` as one: a derive expands in the
//! target being compiled, the library or a test, and cannot tell which. A
//! build script writes its module once for the package, and the library
//! that includes it sees `[dependencies]` alone. Read as one, the runtime
//! crates under `[dev-dependencies]` would win over the facade under
//! `[dependencies]`, and the library would not build. So `[dependencies]`,
//! also under `[target.'…']`, decides first; what a test sees,
//! `[dependencies]` and `[dev-dependencies]` together, decides only when
//! `[dependencies]` names neither the runtime crates the code needs nor the
//! facade: code that only a test includes.
//!
//! [`root`] decides over what [`Dependencies::of`] reads off a parsed
//! manifest and touches no process state; [`read`] reads the manifest of a
//! directory, `CARGO_MANIFEST_DIR` in a build script.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use toml_edit::{DocumentMut, Item, TableLike};
use zerodds_lang_rules::rust_runtime::{RuntimeCrate, RuntimeRoot, is_runtime_path};

/// The package of the facade, which re-exports the runtime crates as its
/// modules `wire`, `float128`, `dcps` and `types`.
const FACADE: &str = "zerodds";

/// The table the library of the crate sees.
const LIBRARY: &str = "dependencies";
/// The table a test of the crate sees besides [`LIBRARY`].
const TESTS: &str = "dev-dependencies";

/// The packages one view of a manifest names, each with the names Rust
/// reaches it by, in the order of the tables: the table itself, then those
/// under `[target.'…']`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Names(BTreeMap<String, Vec<String>>);

impl Names {
    /// The package `package`, reached by the dependency key `key`.
    fn add(&mut self, package: &str, key: &str) {
        self.0
            .entry(package.to_owned())
            .or_default()
            .push(rust_name(key));
    }

    /// Whether Rust reaches `krate` by its crate name, `zerodds_wire` for
    /// the package `zerodds-wire`. A dependency renamed to another key is
    /// no such name.
    fn by_crate_name(&self, krate: RuntimeCrate) -> bool {
        let package = krate.crate_name().replace('_', "-");
        self.0
            .get(&package)
            .is_some_and(|names| names.iter().any(|name| name == krate.crate_name()))
    }

    /// The first name Rust reaches the facade by, if the view names it.
    fn facade(&self) -> Option<&str> {
        self.0
            .get(FACADE)?
            .iter()
            .map(String::as_str)
            .find(|name| is_runtime_path(name))
    }

    /// The root by this view: each crate by its crate name when it names
    /// every crate of `needed` by it, else through the facade when it names
    /// `zerodds`; `None` when it names neither.
    fn root(&self, needed: &[RuntimeCrate]) -> Option<RuntimeRoot> {
        if needed.iter().all(|&krate| self.by_crate_name(krate)) {
            return Some(RuntimeRoot::Crates);
        }
        self.facade()
            .map(|name| RuntimeRoot::Facade(format!("::{name}")))
    }
}

/// What a manifest names, as the library of the crate sees it and as a
/// test sees it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Dependencies {
    /// The crate itself, `[dependencies]` and those under `[target.'…']`.
    library: Names,
    /// `library`, then `[dev-dependencies]` and those under
    /// `[target.'…']`.
    tests: Names,
}

impl Dependencies {
    /// What `manifest` names. `workspace` is the manifest of the workspace
    /// root, whose `[workspace.dependencies]` a dependency with
    /// `workspace = true` takes its package from; `None` reads them from
    /// `manifest` itself, the root of its own workspace or of none.
    pub(crate) fn of(manifest: &DocumentMut, workspace: Option<&DocumentMut>) -> Self {
        let own = manifest
            .get("package")
            .and_then(|package| package.get("name"))
            .and_then(Item::as_str);
        let inherited = workspace_packages(workspace.unwrap_or(manifest));
        let mut library = Names::default();
        if let Some(own) = own {
            library.add(own, own);
        }
        for (package, key) in entries(&dependency_tables(manifest, LIBRARY), &inherited, own) {
            library.add(package, key);
        }
        let mut tests = library.clone();
        for (package, key) in entries(&dependency_tables(manifest, TESTS), &inherited, own) {
            tests.add(package, key);
        }
        Self { library, tests }
    }
}

/// The root the generated code reaches the runtime from, by what the
/// manifest names (`dependencies`) and the runtime crates the code names
/// (`needed`). First by what the library sees, `[dependencies]`; by what a
/// test sees only when that names neither:
///
/// 1. each crate by its crate name ([`RuntimeRoot::Crates`]) when Rust
///    reaches every crate of `needed` by it: a manifest that names the
///    crates keeps the paths it had before detection, also when it names
///    the facade as well;
/// 2. else through the facade when the manifest names `zerodds`, by the
///    name it gives it: `::zerodds`, or `::dds` for
///    `dds = { package = "zerodds", … }`;
/// 3. else each crate by its crate name, the default before detection; the
///    compiler then names the crate that is missing.
pub(crate) fn root(dependencies: &Dependencies, needed: &[RuntimeCrate]) -> RuntimeRoot {
    dependencies
        .library
        .root(needed)
        .or_else(|| dependencies.tests.root(needed))
        .unwrap_or(RuntimeRoot::Crates)
}

/// What the manifest in `dir` names, with every manifest read for it, for
/// `cargo:rerun-if-changed`: `dir/Cargo.toml` and, when one of its
/// dependencies says `workspace = true`, the workspace root's.
///
/// `None` when `dir/Cargo.toml` cannot be read or is no TOML: the default
/// root holds. A workspace root that is not found leaves an inherited
/// dependency the package of its key.
pub(crate) fn read(dir: &Path) -> Option<(Dependencies, Vec<PathBuf>)> {
    let path = dir.join("Cargo.toml");
    let manifest = parse(&path)?;
    let mut read = vec![path];
    let mut workspace = None;
    if manifest.get("workspace").is_none()
        && [LIBRARY, TESTS]
            .into_iter()
            .flat_map(|kind| dependency_tables(&manifest, kind))
            .any(|table| table.iter().any(|(_, value)| inherits(value)))
        && let Some((path, root)) = workspace_root(dir, &manifest)
    {
        read.push(path);
        workspace = Some(root);
    }
    Some((Dependencies::of(&manifest, workspace.as_ref()), read))
}

/// The manifest of the workspace root of the package in `dir`, as Cargo
/// finds it: the directory `package.workspace` names, else the nearest
/// directory above `dir` whose manifest has a `[workspace]` table.
fn workspace_root(dir: &Path, manifest: &DocumentMut) -> Option<(PathBuf, DocumentMut)> {
    if let Some(root) = manifest
        .get("package")
        .and_then(|package| package.get("workspace"))
        .and_then(Item::as_str)
    {
        let path = dir.join(root).join("Cargo.toml");
        return parse(&path).map(|root| (path, root));
    }
    dir.ancestors().skip(1).find_map(|above| {
        let path = above.join("Cargo.toml");
        parse(&path)
            .filter(|root| root.get("workspace").is_some())
            .map(|root| (path, root))
    })
}

fn parse(path: &Path) -> Option<DocumentMut> {
    std::fs::read_to_string(path).ok()?.parse().ok()
}

/// Whether a dependency takes its entry from `[workspace.dependencies]`.
fn inherits(value: &Item) -> bool {
    value.get("workspace").and_then(Item::as_bool) == Some(true)
}

/// The name Rust reaches a dependency by: its key with `-` written as `_`.
fn rust_name(key: &str) -> String {
    key.replace('-', "_")
}

/// Each dependency of `tables` as its package and its key, the package
/// through `inherited` for `workspace = true`; the crate itself (`own`),
/// named for its features, is left out.
fn entries<'a>(
    tables: &[&'a dyn TableLike],
    inherited: &'a BTreeMap<String, String>,
    own: Option<&str>,
) -> Vec<(&'a str, &'a str)> {
    let mut entries = Vec::new();
    for &table in tables {
        for (key, value) in table.iter() {
            let mut package = value.get("package").and_then(Item::as_str).unwrap_or(key);
            if inherits(value) {
                package = inherited.get(package).map_or(package, String::as_str);
            }
            if Some(package) != own {
                entries.push((package, key));
            }
        }
    }
    entries
}

/// The tables of one kind (`dependencies` or `dev-dependencies`): the
/// table itself, then those under `[target.'…']`.
fn dependency_tables<'a>(manifest: &'a DocumentMut, kind: &str) -> Vec<&'a dyn TableLike> {
    let mut tables: Vec<&dyn TableLike> = manifest
        .get(kind)
        .and_then(Item::as_table_like)
        .into_iter()
        .collect();
    if let Some(targets) = manifest.get("target").and_then(Item::as_table_like) {
        tables.extend(
            targets
                .iter()
                .filter_map(|(_, target)| target.get(kind))
                .filter_map(Item::as_table_like),
        );
    }
    tables
}

/// `[workspace.dependencies]` of a workspace root: for each key, its
/// package.
fn workspace_packages(root: &DocumentMut) -> BTreeMap<String, String> {
    root.get("workspace")
        .and_then(|workspace| workspace.get("dependencies"))
        .and_then(Item::as_table_like)
        .map(|table| {
            table
                .iter()
                .map(|(key, value)| {
                    let package = value.get("package").and_then(Item::as_str).unwrap_or(key);
                    (key.to_owned(), package.to_owned())
                })
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
    use super::*;

    use RuntimeCrate::{Dcps, Float128, Types, Wire};

    /// What the generated code names with `dds_type_impls(true)` and a
    /// `long double`.
    const ALL: [RuntimeCrate; 4] = [Wire, Float128, Dcps, Types];

    fn manifest(text: &str) -> DocumentMut {
        text.parse().expect("a manifest")
    }

    /// The root for `text`, with `workspace` as the workspace root's
    /// manifest.
    fn root_of(text: &str, workspace: Option<&str>, needed: &[RuntimeCrate]) -> RuntimeRoot {
        let workspace = workspace.map(manifest);
        root(
            &Dependencies::of(&manifest(text), workspace.as_ref()),
            needed,
        )
    }

    fn facade(path: &str) -> RuntimeRoot {
        RuntimeRoot::Facade(String::from(path))
    }

    const PACKAGE: &str = "[package]\nname = \"app\"\nversion = \"0.1.0\"\n";

    /// (a) A manifest that names the facade alone reaches every runtime
    /// crate through it, whichever crates the code needs.
    #[test]
    fn github_80_a_manifest_with_zerodds_alone_reaches_the_runtime_through_it() {
        let text = format!("{PACKAGE}\n[dependencies]\nzerodds = \"1.0.0-rc.7\"\n");
        for needed in [&[Wire][..], &ALL[..]] {
            assert_eq!(
                root_of(&text, None, needed),
                facade("::zerodds"),
                "{needed:?}"
            );
        }
        // As a table of its own, and with the features it needs.
        let text = format!(
            "{PACKAGE}\n[dependencies.zerodds]\nversion = \"1.0.0-rc.7\"\n\
             default-features = false\nfeatures = [\"dcps\"]\n"
        );
        assert_eq!(root_of(&text, None, &ALL), facade("::zerodds"));
    }

    /// (b) A renamed facade is reached by the name the manifest gives it,
    /// also through `[workspace.dependencies]`; `-` in the key is `_` in
    /// Rust.
    #[test]
    fn github_80_a_renamed_zerodds_is_reached_by_its_new_name() {
        let text = format!(
            "{PACKAGE}\n[dependencies]\ndds = {{ package = \"zerodds\", version = \"1.0.0-rc.7\" }}\n"
        );
        assert_eq!(root_of(&text, None, &ALL), facade("::dds"));

        let text = format!(
            "{PACKAGE}\n[dependencies]\nmy-dds = {{ package = \"zerodds\", path = \"../zerodds\" }}\n"
        );
        assert_eq!(root_of(&text, None, &[Wire]), facade("::my_dds"));

        let member = format!("{PACKAGE}\n[dependencies]\ndds = {{ workspace = true }}\n");
        let workspace = "[workspace]\nmembers = [\"app\"]\n\n[workspace.dependencies]\n\
                         dds = { package = \"zerodds\", version = \"1.0.0-rc.7\" }\n";
        assert_eq!(root_of(&member, Some(workspace), &ALL), facade("::dds"));

        // A key `zerodds` of another package is no facade (the manifest of
        // `crates/zerodds-c-api` has `zerodds = { package = "zerodds-c-ffi" }`).
        let text = format!(
            "{PACKAGE}\n[dependencies]\nzerodds = {{ package = \"zerodds-c-ffi\", version = \"1.0.0-rc.7\" }}\n"
        );
        assert_eq!(root_of(&text, None, &[Wire]), RuntimeRoot::Crates);
    }

    /// (c) A manifest that names the runtime crates keeps their crate
    /// names, also under `[target.'…']` and `[dev-dependencies]`.
    #[test]
    fn github_80_a_manifest_with_the_runtime_crates_keeps_their_crate_names() {
        let text = format!(
            "{PACKAGE}\n[dependencies]\nzerodds-wire = \"1.0.0-rc.7\"\n\
             zerodds-float128 = \"1.0.0-rc.7\"\nzerodds-dcps = \"1.0.0-rc.7\"\n\
             zerodds-types = \"1.0.0-rc.7\"\n"
        );
        assert_eq!(root_of(&text, None, &ALL), RuntimeRoot::Crates);

        let text = format!(
            "{PACKAGE}\n[target.'cfg(unix)'.dependencies]\nzerodds-wire = \"1.0.0-rc.7\"\n\n\
             [dev-dependencies]\nzerodds-types = \"1.0.0-rc.7\"\n"
        );
        assert_eq!(root_of(&text, None, &[Wire, Types]), RuntimeRoot::Crates);
    }

    /// (d) A manifest that names the facade and every runtime crate the
    /// code needs keeps the crate names: the direct crates win, as
    /// `zerodds-codec` wins over the facade in `zerodds-derive`. When one
    /// of them is missing, or is reached by another name, the facade
    /// holds them all.
    #[test]
    fn github_80_with_both_the_crates_the_code_needs_win_over_the_facade() {
        let text = format!(
            "{PACKAGE}\n[dependencies]\nzerodds = \"1.0.0-rc.7\"\n\
             zerodds-wire = \"1.0.0-rc.7\"\n"
        );
        assert_eq!(root_of(&text, None, &[Wire]), RuntimeRoot::Crates);
        // `dds_type_impls(true)` needs `zerodds-dcps` and `zerodds-types`,
        // which this manifest has only through the facade.
        assert_eq!(
            root_of(&text, None, &[Wire, Dcps, Types]),
            facade("::zerodds")
        );
        // A `long double` needs `zerodds-float128`.
        assert_eq!(root_of(&text, None, &[Wire, Float128]), facade("::zerodds"));

        let renamed = format!(
            "{PACKAGE}\n[dependencies]\nzerodds = \"1.0.0-rc.7\"\n\
             wire = {{ package = \"zerodds-wire\", version = \"1.0.0-rc.7\" }}\n"
        );
        assert_eq!(root_of(&renamed, None, &[Wire]), facade("::zerodds"));
    }

    /// (e) A manifest that names neither keeps the default, each crate by
    /// its crate name; so does one that names a crate partly, and one that
    /// names the facade only as a build dependency.
    #[test]
    fn github_80_a_manifest_with_neither_keeps_the_default() {
        assert_eq!(root_of(PACKAGE, None, &ALL), RuntimeRoot::Crates);

        let partly = format!("{PACKAGE}\n[dependencies]\nzerodds-wire = \"1.0.0-rc.7\"\n");
        assert_eq!(root_of(&partly, None, &ALL), RuntimeRoot::Crates);

        let build_only = format!(
            "{PACKAGE}\n[build-dependencies]\nzerodds = \"1.0.0-rc.7\"\n\
             zerodds-build = \"1.0.0-rc.7\"\n"
        );
        assert_eq!(root_of(&build_only, None, &[Wire]), RuntimeRoot::Crates);
    }

    /// The library sees `[dependencies]` alone, and the code a build script
    /// writes is the library's: the facade under `[dependencies]` wins
    /// over the runtime crates under `[dev-dependencies]`, where
    /// `zerodds-derive` would take the crates.
    #[test]
    fn github_80_the_facade_under_dependencies_wins_over_the_crates_under_dev_dependencies() {
        let text = format!(
            "{PACKAGE}\n[dependencies]\nzerodds = \"1.0.0-rc.7\"\n\n\
             [dev-dependencies]\nzerodds-wire = \"1.0.0-rc.7\"\n\
             zerodds-float128 = \"1.0.0-rc.7\"\nzerodds-dcps = \"1.0.0-rc.7\"\n\
             zerodds-types = \"1.0.0-rc.7\"\n"
        );
        for needed in [&[Wire][..], &ALL[..]] {
            assert_eq!(
                root_of(&text, None, needed),
                facade("::zerodds"),
                "{needed:?}"
            );
        }
        // Also under `[target.'…']`.
        let text = format!(
            "{PACKAGE}\n[target.'cfg(unix)'.dependencies]\nzerodds = \"1.0.0-rc.7\"\n\n\
             [target.'cfg(unix)'.dev-dependencies]\nzerodds-wire = \"1.0.0-rc.7\"\n"
        );
        assert_eq!(root_of(&text, None, &[Wire]), facade("::zerodds"));
    }

    /// The other way round: the runtime crates under `[dependencies]` win
    /// over the facade under `[dev-dependencies]`.
    #[test]
    fn github_80_the_crates_under_dependencies_win_over_the_facade_under_dev_dependencies() {
        let text = format!(
            "{PACKAGE}\n[dependencies]\nzerodds-wire = \"1.0.0-rc.7\"\n\
             zerodds-float128 = \"1.0.0-rc.7\"\nzerodds-dcps = \"1.0.0-rc.7\"\n\
             zerodds-types = \"1.0.0-rc.7\"\n\n\
             [dev-dependencies]\nzerodds = \"1.0.0-rc.7\"\n"
        );
        assert_eq!(root_of(&text, None, &ALL), RuntimeRoot::Crates);
    }

    /// When `[dependencies]` names neither the crates the code needs nor
    /// the facade, what a test sees decides, `[dependencies]` and
    /// `[dev-dependencies]` together: code that only a test includes.
    #[test]
    fn github_80_dev_dependencies_decide_when_dependencies_name_neither() {
        let facade_only = format!("{PACKAGE}\n[dev-dependencies]\nzerodds = \"1.0.0-rc.7\"\n");
        assert_eq!(root_of(&facade_only, None, &ALL), facade("::zerodds"));

        let crates_only = format!(
            "{PACKAGE}\n[dev-dependencies]\nzerodds-wire = \"1.0.0-rc.7\"\n\
             zerodds-dcps = \"1.0.0-rc.7\"\nzerodds-types = \"1.0.0-rc.7\"\n"
        );
        assert_eq!(
            root_of(&crates_only, None, &[Wire, Dcps, Types]),
            RuntimeRoot::Crates
        );

        // Part of the crates in each table: a test sees them all.
        let split = format!(
            "{PACKAGE}\n[dependencies]\nzerodds-wire = \"1.0.0-rc.7\"\n\n\
             [dev-dependencies]\nzerodds-dcps = \"1.0.0-rc.7\"\n\
             zerodds-types = \"1.0.0-rc.7\"\n"
        );
        assert_eq!(
            root_of(&split, None, &[Wire, Dcps, Types]),
            RuntimeRoot::Crates
        );
        // The library sees `zerodds-wire`, and code that needs it alone
        // names it, whatever a test sees besides.
        let wire_and_dev_facade = format!(
            "{PACKAGE}\n[dependencies]\nzerodds-wire = \"1.0.0-rc.7\"\n\n\
             [dev-dependencies]\nzerodds = \"1.0.0-rc.7\"\n"
        );
        assert_eq!(
            root_of(&wire_and_dev_facade, None, &[Wire]),
            RuntimeRoot::Crates
        );
        assert_eq!(
            root_of(&wire_and_dev_facade, None, &[Wire, Dcps, Types]),
            facade("::zerodds")
        );

        // Inherited from the workspace, also under `[dev-dependencies]`.
        let member = format!("{PACKAGE}\n[dev-dependencies]\ndds = {{ workspace = true }}\n");
        let workspace = "[workspace]\nmembers = [\"app\"]\n\n[workspace.dependencies]\n\
                         dds = { package = \"zerodds\", version = \"1.0.0-rc.7\" }\n";
        assert_eq!(root_of(&member, Some(workspace), &[Wire]), facade("::dds"));
    }

    /// The crate being built is reached by its own name, as
    /// `zerodds-derive` has it: `zerodds` itself through `::zerodds`.
    #[test]
    fn the_crate_being_built_is_reached_by_its_own_name() {
        let text = "[package]\nname = \"zerodds\"\nversion = \"0.1.0\"\n\n\
                    [dev-dependencies]\nzerodds = { path = \".\", features = [\"derive\"] }\n";
        assert_eq!(root_of(text, None, &[Wire]), facade("::zerodds"));
    }

    /// `read` takes the manifest of a directory, and the workspace root's
    /// for an inherited dependency: the one `package.workspace` names, else
    /// the nearest above with a `[workspace]` table.
    #[test]
    fn read_finds_the_workspace_root_for_an_inherited_dependency() {
        let dir = tempfile::tempdir().expect("tempdir");
        let member = dir.path().join("crates").join("app");
        std::fs::create_dir_all(&member).expect("member dir");
        std::fs::write(
            dir.path().join("Cargo.toml"),
            "[workspace]\nmembers = [\"crates/app\"]\n\n[workspace.dependencies]\n\
             dds = { package = \"zerodds\", version = \"1.0.0-rc.7\" }\n",
        )
        .expect("root manifest");
        std::fs::write(
            member.join("Cargo.toml"),
            format!("{PACKAGE}\n[dependencies]\ndds = {{ workspace = true }}\n"),
        )
        .expect("member manifest");

        let (dependencies, paths) = read(&member).expect("the manifest");
        assert_eq!(root(&dependencies, &[Wire]), facade("::dds"));
        assert_eq!(
            paths,
            [member.join("Cargo.toml"), dir.path().join("Cargo.toml")]
        );

        // Without an inherited dependency only the member's manifest is
        // read.
        std::fs::write(
            member.join("Cargo.toml"),
            format!("{PACKAGE}\n[dependencies]\nzerodds = \"1.0.0-rc.7\"\n"),
        )
        .expect("member manifest");
        let (dependencies, paths) = read(&member).expect("the manifest");
        assert_eq!(root(&dependencies, &[Wire]), facade("::zerodds"));
        assert_eq!(paths, [member.join("Cargo.toml")]);

        // No manifest, or no TOML: nothing to decide by.
        assert!(read(&dir.path().join("nowhere")).is_none());
        std::fs::write(member.join("Cargo.toml"), "[package\n").expect("broken manifest");
        assert!(read(&member).is_none());
    }
}
