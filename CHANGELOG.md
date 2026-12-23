# Changelog

All notable changes to ZeroDDS at the workspace level are documented
here. Per-crate CHANGELOGs in each `crates/<name>/CHANGELOG.md`.

Format follows [Keep a Changelog 1.1](https://keepachangelog.com/en/1.1.0/).
Versioning follows [Semantic Versioning 2.0](https://semver.org/).

## [Unreleased]

### Added

- **`zerodds_dcps::runtime::CodecDialect` and `zerodds_dcps::runtime::RtpsDialect`:
  the two dialects of `RuntimeConfig` without a dependency on
  `zerodds-ast-layout` or `zerodds-rtps`** (GitHub #79; projector arc 40,
  K6). `CodecDialect` re-exports `zerodds_ast_layout::Dialect`, the type of
  `RuntimeConfig::codec_dialect`; `RtpsDialect` re-exports
  `zerodds_rtps::dialect::RtpsDialect`, the type of `rtps_dialect`; beside
  `TcpDialect`, and through the facade as `zerodds::dcps::runtime::…`. Test:
  `github_79_the_dialects_are_named_through_zerodds_dcps`, and the doctest
  of `CodecDialect`.

- **`derive(DdsType)`: `#[dds(from = "P", into = "P")]` and
  `#[dds(try_from = "P", into = "P")]` write and read a struct or an enum
  as `P`, a struct or union of `derive(DdsType)`, so a newtype such as
  `struct Duration(pub std::time::Duration)` needs no hand-written impl**
  (GitHub #97; projector arc 40, K7). The form is serde's
  (`#[serde(from = "…", into = "…")]`), with string values as `with`,
  `discriminator` and `crate` take them. The type is the IDL type `P` is:
  each impl hands over to `P`'s, the member list, extensibility and
  description (`LAYOUT_REF` too, so the model is `P`'s), the codec, the
  member impls and `TYPE_NAME`, `EXTENSIBILITY`, `HAS_KEY` and
  `IS_NESTED`. A value is written through `From<&T> for P` and read
  through `From<P> for T` or `TryFrom<P>`; the write takes a reference,
  unlike serde's `into`, so a sample is not cloned for every write, KeyHash
  and filter evaluation, and a type without `Clone` takes the attribute.
  A refused `try_from` refuses the sample with the error's text, as a
  member at the offset it began at (`Decoded::try_map`, new in
  `zerodds-wire`). `from` and `into` name one type, written alike;
  beside them the items that describe an IDL type (`name`,
  `extensibility`, `autoid`, `nested`, `codec`, `bit_bound`,
  `discriminator`, `discriminator_idl`, `key`) are refused at their value
  or word, and so are parameters, lifetimes and a `#[dds(…)]` on a field or
  a variant. Such a type gets no `DdsBase` and `DdsBaseRead`:
  `serialize_base` lends members for the lifetime of the serializer it
  hands back, which a `P` converted inside it does not reach, and a union
  `P` has none. A `#[dds(parent)]` field of such a type does not compile,
  with `DdsBase`'s message and a new note naming `P` as the base to hold.
  `P` is at least as visible as the type (a private `P` behind a `pub`
  type is E0446). Tests (written, not run on the development host):
  `crates/codec/tests/derive_proxy.rs` (new) against `P` itself, for a
  nested `@final` struct, a keyed `@mutable` struct and a union: member
  list, extensibility, IDL, identifiers, objects and DCPS constants
  (`gh97_a_proxy_type_has_the_description_and_identity_of_the_type_it_names`),
  the octets in all four encodings through the codec and the
  `zerodds_dcps::DdsType` methods
  (`gh97_a_proxy_type_writes_and_reads_the_octets_of_the_type_it_names`),
  as members of another struct
  (`gh97_a_proxy_type_as_a_member_of_another_struct`), key holder, KeyHash
  and the key read from the body, also as a key member
  (`gh97_a_proxy_type_keeps_the_key_of_the_type_it_names`), filter values
  and defaults
  (`gh97_a_filter_and_the_default_reach_the_members_of_the_type_it_names`),
  `try_from` refusals (`gh97_try_from_refuses_a_value_the_type_does_not_hold`);
  derive unit tests for the impls and each refusal with message and span
  (`gh97_a_type_with_from_and_into_hands_its_impls_to_the_type_they_name`,
  `gh97_from_and_into_that_cannot_be_are_refused`,
  `gh97_an_item_that_describes_an_idl_type_is_refused_beside_from_and_into`,
  and `from`, `try_from`, `into` given twice); `crates/zerodds-build/tests/
  dds_type.rs`: `gh97_a_type_with_from_and_into_as_a_parent_does_not_compile`
  (ignored, runs in `integration-codegen-build`). Docs: the crate docs and
  README of `zerodds-derive`, `website/docs/build.html` (English and
  German).

- **`zerodds-wire`: `StructSerializer::member_owned` and
  `StructSerializer::member_with_owned` take a member's value by value, so
  a hand-written `DdsBase::serialize_base` hands over values it computes**
  (GitHub #97; projector arc 40, K7). `member` lends its value for `'v`,
  the lifetime of the serializer, because a key holder holds its members
  until `end` and writes them in the holder's order (XTypes 1.3 §7.6.8).
  `serialize_base` hands the serializer back to the derived struct, so a
  value computed there (`self.0.as_secs()` of a newtype over
  `std::time::Duration`) did not live long enough, and the issue's impl
  did not compile ("cannot return value referencing temporary value").
  Under a struct's data plan `member_owned` writes the value at once,
  unboxed; a key holder keeps it, boxed, until `end`. `member_with_owned`
  does the same for a member through an adapter (`With<A, V>`).
  `member_with` writes its value unboxed under a data plan too; a key
  holder boxes it as before. Tests (written, not run on the development
  host): `crates/codec/tests/member_owned.rs` (new): the issue's
  `Duration`, written by hand with `member_owned` in `serialize_base`, and
  a hand-written `util::Peer` whose address goes out through
  `member_with_owned`, against the structs `derive(DdsType)` derives for
  the same IDL: the IDL, the XCDR2 octets, the octets in all four
  encodings and the read-back, alone
  (`gh97_member_owned_writes_a_value_computed_in_serialize_base`), as
  members of another struct
  (`gh97_member_owned_as_a_member_of_another_struct`), as the base of a
  derived struct (`gh97_member_owned_in_the_base_of_a_derived_struct`),
  and as key members, each its own key holder: the key holder, the
  KeyHash, the value read back from the holder and the sample's octets
  (`gh97_member_owned_inside_a_key_holder`). Docs: the codec module of
  `zerodds-wire`.

- **`zerodds-build` reads the manifest of the crate whose `build.rs` runs:
  a crate that names the facade `zerodds` and not the runtime crates gets
  paths through `::zerodds` without `runtime_path`** (GitHub #80; projector
  arc 40, K2, decision #16859). Without `Config::runtime_path` the manifest
  in `CARGO_MANIFEST_DIR` decides. A dependency is read as `zerodds-derive`
  reads it for the path of `zerodds-codec`, with a `package = "…"` rename,
  also one of `[workspace.dependencies]` (the workspace root is the one
  `package.workspace` names, else the nearest directory above with a
  `[workspace]` table, read only for `workspace = true`);
  `[build-dependencies]` are not read. `[dependencies]`, also under
  `[target.'…']`, decides first: the library includes the generated module
  and sees them alone. Only when they name neither the runtime crates the
  code needs nor the facade does what a test sees decide, `[dependencies]`
  and `[dev-dependencies]` together. This differs from the derive, which
  reads both tables as one because it cannot tell the library from a test:
  read so here, the runtime crates under `[dev-dependencies]` would win
  over the facade under `[dependencies]` and the library would not build.
  Steps (1) and (2) are asked of what the library sees, then of what a test
  sees; (3) holds when neither answers. (1) When the manifest names every
  runtime crate the unit's code needs under its own name, the code names
  each by its crate name, also when the manifest names
  the facade as well: the crates win, as `zerodds-codec` wins over the
  facade in the derive. The code needs `zerodds-wire` always,
  `zerodds-float128` when the model holds a `long double`, `zerodds-dcps`
  and `zerodds-types` with `dds_type_impls(true)`, `zerodds-types` with
  `type_identifier_constants(true)`. (2) Else, when it names `zerodds`, the
  code goes through it by the name the manifest gives it: `::zerodds::wire::…`,
  `::dds::wire::…` for `dds = { package = "zerodds", … }`. (3) Else each
  crate by its crate name, the text before. A runtime crate renamed to
  another key is not named under its own name. `runtime_path` names the
  root whatever the manifest says. The manifest read is reported as
  `cargo:rerun-if-changed`, so a changed dependency list writes the module
  again; a manifest that cannot be read leaves the crate names. The rule is
  a function over the parsed manifest (`crates/zerodds-build/src/manifest.rs`),
  read with `toml_edit` 0.25 (0.25.13, MIT OR Apache-2.0, already in
  `Cargo.lock` through `proc-macro-crate`), feature `parse` alone. Why not
  `proc-macro-crate` as in the derive: it works outside a proc macro (it
  reads `CARGO_MANIFEST_DIR` and runs `cargo locate-project`), but answers
  only for the manifest of the process environment, so no test could hold
  the rule to a manifest text. Measured on the development host:
  `cargo check --offline` and `cargo clippy --offline --all-targets -- -D
  warnings` of `examples/rust-facade`, whose `build.rs` no longer calls
  `runtime_path` (the workspace's `Cargo.lock` copied in, not committed):
  both pass, the generated `plant.rs` holds `use ::zerodds::wire::{…}` and
  `impl ::zerodds::dcps::DdsType for plant::Reading` and none of the four
  crate names, and the build script reports `Cargo.toml` as
  `rerun-if-changed`. Tests (written, not run on the development host):
  `crates/zerodds-build/src/manifest.rs` (a manifest with `zerodds` alone,
  renamed, renamed through `[workspace.dependencies]`, a key `zerodds` of
  another package, the runtime crates, both, both with a crate missing or
  renamed, neither, `zerodds` only as a build dependency, the facade under
  `[dependencies]` and the crates under `[dev-dependencies]` and the other
  way round, only `[dev-dependencies]`, the crates split over both tables,
  the crate itself, `read` with and without an inherited dependency),
  `src/lib.rs`
  (`github_80_a_facade_manifest_writes_the_paths_through_the_facade`,
  `github_80_a_manifest_with_the_runtime_crates_writes_their_crate_names`,
  `github_80_runtime_path_overrides_the_manifest`,
  `github_80_without_a_manifest_the_crate_names_stay`); the `#[ignore]`d
  consumer build `github_80_a_consumer_that_names_zerodds_alone_builds_and_round_trips`
  (`tests/dds_type.rs`, integration-codegen-build) names `zerodds-build` as
  the build dependency and calls no `runtime_path`. Docs: the crate docs and
  README of `zerodds-build` and of the facade, `examples/rust-facade`,
  `documentation/01-getting-started/installation.md`,
  `docs/doc-map/crates-languages-codegen(.en).md`,
  `docs/doc-map/system-setup(.en).md`, `website/docs/build.html`,
  `website/docs/rs.html`, `website/bindings/rust/index.html`.

- **`derive(DdsType)`, `derive(WireRepr)` and `derive(FlatStruct)` name
  the crates they write for by the path the deriving crate's manifest
  gives; a crate that names the facade `zerodds` alone derives its types**
  (GitHub #80; projector arc 39, K19, the derive part). One place in each
  macro decides the root, read from `CARGO_MANIFEST_DIR` through
  `proc-macro-crate` 3 (3.5.0, MIT OR Apache-2.0, already in `Cargo.lock`
  through `stabby-macros`; with `toml_edit` 0.25, likewise): `zerodds-codec`
  among the dependencies, also renamed with `package = "…"` (also in
  `[workspace.dependencies]`), is `::zerodds_codec` or the new name; else
  the facade `zerodds` is `::zerodds::codec` (feature `derive`); else
  `::zerodds_codec`, the path before. The same for `zerodds-flatdata`
  (`::zerodds_flatdata`, `::zerodds::flatdata`, feature `flatdata`). The
  crate being compiled names itself as its examples and tests do.
  `#[dds(crate = "…")]`, `#[wire(crate = "…")]` and `#[flat(crate = "…")]`
  name the path as written, as serde's `#[serde(crate = "…")]` does, for a
  crate that reaches the codec through a crate of its own or builds
  outside Cargo; a value that is no path is refused at the value. Why
  `proc-macro-crate` and not code of its own: it is in the lock already,
  follows renames through the workspace manifest (`cargo locate-project`)
  and target-specific tables, and is the crate other derives use for this;
  what it does not read is `[build-dependencies]`, where a derive is not
  used. Before, the expansion named `::zerodds_codec` (43 lines of
  `crates/derive/src/lib.rs` with K12 and K14) and `derive(FlatStruct)`
  `::zerodds_flatdata`, so a crate with the facade alone had to name
  `zerodds-codec` or `zerodds-flatdata` as well. `examples/rust-facade`
  defines a type with `#[derive(zerodds::DdsType)]`, its manifest naming
  `zerodds` alone with the feature `derive`; `cargo check` and `cargo
  clippy -- -D warnings` there pass. Tests (written, not run on the
  development host): `crates/derive/src/lib.rs`
  `the_path_of_zerodds_codec_follows_the_manifest` (each combination of
  what the manifest names), `crate_names_the_path_of_zerodds_codec` (a
  struct, a struct with a parent, a union, an enum, a generic struct and
  `derive(WireRepr)`: the expansion goes through the given path and names
  no `zerodds_codec`; a value that is no path), `crate` in the duplicate
  and unknown-item tests; `crates/flatdata-derive/src/lib.rs`
  `the_path_of_zerodds_flatdata_follows_the_manifest`,
  `flat_crate_names_the_path_of_zerodds_flatdata`. Docs: the crate docs and
  README of `zerodds-derive` and `zerodds-flatdata-derive`, the facade's
  crate docs and README (it said a deriving crate names `zerodds-codec` as
  well), `examples/rust-facade/README.md`, `website/docs/build.html`,
  `docs/spec-coverage/zerodds-xcdr2-rust-1.0(.en).md`,
  `docs/spec-coverage/zerodds-flatdata-1.0(.en).md`,
  `crates/flatdata-derive/CHANGELOG.md`.

- **`derive(DdsType)`: `#[dds(parent)]`, a struct that derives from
  another, `struct Cat : Animal`** (GitHub #81 by Carlo Corradini; projector
  arc 39, K12). A field with `#[dds(parent)]` holds the base, as DDS-XTypes
  1.3 §7.5.1.4.1.3 binds inheritance in a language without its own ("as if
  an instance of the base type were the first member of the subtype"),
  wherever it stands. It is no member: the IDL is `struct Cat :
  ::zoo::Animal { uint8 lives; };` with the base declared before it, and
  the `TypeObject` names the base (`CompleteStructHeader.base_type`). On the
  wire the base's members come first, "exactly as if all of the members had
  been defined, in the same order, in the most-derived type"
  (§7.4.1.1.5.1): one DHEADER, and under `@mutable` member ids that go on
  from the base's. The key is the base's (§7.2.2.4.5: "The derived type
  does not define any key fields"), a content filter reaches a base's
  member by its name, and the default is the base's and the own members'.
  Refused when the program compiles, with a message: a second `parent`; an
  item beside it on its field (`key`, `optional`, `id`, `hashid`, `bound`,
  `name`, `with`, `idl`); a `key` field in a struct with a `parent`; a type
  parameter as the base; for a type without parameters or lifetimes, at
  the field's type, a base of another extensibility than the derived
  struct's (§7.2.2.4.5; the derive's default `appendable` counts) and one
  that is no struct of `derive(DdsType)` (`DdsBase`'s
  `#[diagnostic::on_unimplemented]`); for a generic one the same through
  `DdsTypeInfo::CHECK` when it is serialized and through the IDL front end.
  A member named like one of the base's is refused by the IDL front end
  when the model is built (`DuplicateName`), not when the program
  compiles. `zerodds-wire`: the field `base: Option<&'static TypeDesc>` of
  `codec::TypeKind::Struct` and the builder `TypeDesc::base` (a pattern that
  names every field of `TypeKind::Struct` without `..` has to name it),
  `TypeDesc::all_member_count`, the associated type
  `MemberList::Append<N>` (the base's member types followed by the own),
  the traits `DdsBase` (`serialize_base`, `from_values`) and `DdsBaseRead`
  (`deserialize_base`), which `derive(DdsType)` implements for every
  struct; `check_layout` counts the base's members and holds the base to
  the extensibility. `zerodds-codec`: the IDL declares `struct Name :
  Base`, the plans and the key holder count the base's members
  (`Ast::all_members_of`), `has_key` the base's keys. BREAKING
  (`zerodds-derive`): a `#[dds(…)]` on the field of a union branch
  (`A(#[dds(key)] u8)`) is a compile error ("the attributes of a union
  branch stand on its variant"); it was read by nothing. No such attribute
  is in the repository. Tests (written, not run on the development host):
  `crates/codec/tests/derive_inheritance.rs` (new): the IDL, the MINIMAL
  and COMPLETE identifiers and the COMPLETE object of `Cat` and `Kitten :
  Cat` against `struct Cat : zoo::Animal` composed by `zerodds-idl-compose`
  and named by `zerodds-types`, the base in the object's header, the XCDR2
  and XCDR1 octets and the octets of the flat struct in four encodings
  under `@appendable`, `@final` and `@mutable`, the key holder and KeyHash
  of the base's key, the filter and the default, a generic and a borrowing
  struct with a parent; `crates/derive/src/lib.rs`
  `a_struct_with_a_parent_derives_from_it` (the expansion),
  `a_parent_that_cannot_be_is_refused` (message and span of each refusal),
  `parent` in the duplicate and unknown-item tests, `DdsBase` and
  `DdsBaseRead` among the impls; `crates/codec/tests/contract_derive.rs`
  names `base`. `crates/zerodds-build/tests/dds_type.rs` (ignored, run by
  integration-codegen-build): `Cat : Animal`, `Kitten : Cat`, a
  `@mutable` and a `@final` pair against the structs `zerodds-build`
  generates from the IDL (`parent` as their first member), identifiers,
  objects, octets in four encodings, key holder;
  `gh81_a_parent_of_another_extensibility_or_of_no_struct_does_not_compile`.
  Docs: the crate docs of `zerodds-derive` (`## A struct that derives from
  another`), `zerodds-codec` (`## Inheritance`) and `zerodds-wire`'s codec
  module, `crates/derive/README.md`, `website/docs/build.html`,
  `docs/spec-coverage/zerodds-xcdr2-rust-1.0(.en).md` §7.5.1,
  `docs/spec-coverage/dds-xtypes-1.3(.en).md` §7.4.1.1.5.1 and
  §7.5.1.4.1.3.

- **`derive(DdsType)`: variants of a union that share an IDL name are one
  branch with the labels of all of them** (GitHub #96 by Carlo Corradini;
  projector arc 39, K14). `#[dds(case = K::B, name = "bcd")] B(String)`,
  `… K::C …] C(String)` and `… K::D …] D(String)` are the IDL member `case
  B: case C: case D: string bcd;`: one `CaseDesc` and one branch type, where
  the first of them stands, with the labels in the order of the variants, as
  the IDL route (`zerodds_types::from_ast`) and Cyclone DDS's idlc keep a
  case's labels in `label_seq` (DDS-XTypes 1.3 Annex B comments
  `UnionCaseLabelSeq` "Ordered by their values"; neither route sorts). A variant goes out under its own label, and
  each label reads back as the variant that names it, so no value holds a
  label of another case, which `Bcd(K, String)` could; a filter reads the
  branch by its name and `#discriminator` by the variant's label; the
  default (XTypes 1.3 Table 9) is the variant of the discriminator's
  default where that is one of the labels. The variants need not stand
  together, and a name from `name = "…"` and one from the Rust identifier
  (`_A` and `A`) group alike. Each must be `V(T)` with one `case = label`,
  of one type as written, with the same `id`, `hashid`, `bound` and `idl`
  or none; otherwise the derive refuses at the first variant that differs:
  a `default` case or a `V(D, T)` among them, one with several labels or a
  counted one, another type (at the type; `String` and
  `std::string::String` are two spellings the macro cannot compare), other
  annotations. `V(D, T)` with `case = [label, …]` stays as it was. Before,
  two variants of one name were refused ("two branches with one IDL name").
  Tests (written, not run on the development host): `crates/derive/src/lib.rs`
  `variants_that_share_an_idl_name_are_one_branch` (the issue's union with
  its variants out of order, the expansion's description, label function,
  arms) and `variants_that_share_an_idl_name_and_differ_are_refused`
  (message and span of each refusal, with and without a variant between);
  `names_collide_without_the_escape` takes `_a` and `A`, since `_A` and
  `A` are one branch now; `crates/codec/tests/derive_union_shared_branch.rs`:
  the IDL the issue's union exports, its MINIMAL and COMPLETE identifiers
  and COMPLETE object against the issue's IDL composed by
  `zerodds-idl-compose` and named by `zerodds-types`
  (`crates/codec/tests/support/idl_route.rs`), also with the variants in
  another order, the XCDR2 and XCDR1 octets of each variant, the read-back
  in all four encodings, the filter and the default;
  `crates/zerodds-build/tests/dds_type.rs`
  (`xtypes_7_3_4_7_4_issue_33_a_derived_type_and_its_idl_are_one_type`,
  ignored, run by integration-codegen-build): the union against the one
  `zerodds-build` generates from `case SK_B: case SK_C: case SK_D: string
  bcd;`, identifiers, objects, octets in four encodings. Docs: the crate
  docs of `zerodds-derive` and `zerodds-codec`, `crates/derive/README.md`,
  `website/docs/build.html`, `docs/spec-coverage/zerodds-xcdr2-rust-1.0(.en).md`.

- **A participant announces its host, program and process id in its SPDP
  data, under the names of Cyclone DDS** (projector arc 39, K18, GitHub #91).
  `PID_PROPERTY_LIST` carries `__Hostname` (the host name), `__ProcessName`
  (the program's file name without a directory) and `__Pid` (the process id
  in decimal) with `propagate = TRUE`, the names Cyclone DDS Insight and
  `cyclonedds ps` read; no user name, no path, no network addresses. A
  `DomainParticipant` takes them into its `PropertyQosPolicy` for each name
  the application's QoS does not set, at its creation and at each `set_qos`,
  as Cyclone DDS does: an entry of the application wins, and one with
  `propagate = FALSE` keeps the name off the wire. A runtime without a
  `DomainParticipant` (the C API's runtime, which the bindings and
  `rmw_zerodds` use, and the bridges) adds them to its SPDP data. On by
  default; `discovery.participant_system_info: false` (env
  `ZERODDS_PARTICIPANT_SYSTEM_INFO`) turns them off. Without the RTPS
  pre-shared key (DDS-Security 1.2 §9.4.2.4) the values go out as plain text
  in every SPDP message, by multicast too, also with DDS-Security and a
  `discovery_protection_kind` of ENCRYPT. The names are the documented
  exception to the prefix `org.zerodds.` (`docs/spec-coverage/dds-security-1.2.md`,
  §7.3.2). `zerodds-dcps`: `RuntimeConfig::participant_system_info`, the
  module `system_info`. Tests (written, not run on the development host):
  `crates/dcps/src/runtime.rs` (`security_7_5_1_4_*`,
  `security_7_3_21_*_system_information*`), `crates/dcps/src/system_info.rs`.
  Docs: `man/man5/zerodds.yaml.5`, `packaging/linux/configs/zerodds.yaml.example`,
  `docs/doc-map/config(.en).md`, `docs/spec-coverage/dds-security-1.2(.en).md`.
- **Every release carries a CycloneDX SBOM** (projector arc 39, K21, GitHub
  #94). The new job `sbom` of `.github/workflows/release.yml` runs
  `packaging/github-actions/cyclonedx-sbom.sh` with cargo-cyclonedx 0.5.10
  and attaches `zerodds-<version>-sbom.tar.gz` to the GitHub release: one
  CycloneDX 1.6 document (JSON) per workspace crate, the crate and every
  package it depends on with all features and for every target
  (`--all-features --target all`, the graph `cargo deny --all-features
  check` checks; dev-dependencies left out, build dependencies kept), at
  the versions of the tag's `Cargo.lock` (`cargo metadata --locked` before
  the run, the lock compared after it). The script fails when a direct
  dependency a crate declares from crates.io or git is not a component of
  its document. `SOURCE_DATE_EPOCH`, the commit's time, makes the documents
  and the archive the same on every run. The release waits for the job as
  for the other files, and `SHA512SUMS` with its two signatures covers the
  archive. `ci/release-packaging-check.yml` runs the same script as job
  `sbom` before the tag, with the cargo-cyclonedx version read from
  release.yml. Not run yet: the GitHub job runs at the next tag, the GitLab
  job by hand (`RELEASE_PACKAGING_CHECK=true`).
- **`ci/dependency_backlog.py`: the direct crates.io dependencies whose
  newest release lies outside the requirement** (projector arc 39, K20,
  GitHub #94). A Markdown table with the requirement, the locked version,
  the newest release and its `rust-version` (marked when above the
  workspace's), the date of the first release outside the requirement, the
  workspace crates that declare it, and an empty decision column. It builds
  nothing: `cargo metadata --no-deps`, `Cargo.lock` and the crates.io sparse
  index (releases with `pubtime`; yanked releases and pre-releases do not
  count). On 2026-12-18 (3b35870a80b): 86 direct dependencies of 192
  members, 38 with a release outside the requirement, 29 locked below the
  newest release their requirement admits (6 of them among the 38), 25
  current. Tests: `ci/test_dependency_backlog.py` (version requirements,
  the lock, the rows; no network).
- **Docs: the entry point for Rust is `zerodds`** (projector arc 39, K19,
  GitHub #80). `documentation/01-getting-started/installation.md` has the
  section "Your own crate" (the facade from the checkout, its features,
  `default-features = false` for a library, types from IDL through
  `zerodds::build`); `first-publisher.md` and the station README name it.
  `docs/async/rust.md`: `zerodds = { features = ["tokio"] }` and
  `zerodds::dds_async`, with the crates of 1.0.0-rc.7 named one by one
  beside it. Website: `bindings/rust/` (hero, quickstart `cargo add zerodds`
  and `use zerodds::*`, installation with the features and the note for a
  library, typed topics with `runtime_path("::zerodds")`, async with
  `zerodds::dds_async`, links), `bindings/index.html` and its translations
  (`what_rs_spec`, `lang_rust_blurb`, `lang_rust_install`; the `.js`
  mirrors regenerated), `docs/rs.html` (the page of the facade, the file name
  kept so the rails of the other pages stay), the usage of `docs/build.html`;
  `gen_navmap.py` and `gen_links_report.py` rewrote their outputs. Each page
  that recommends `zerodds` says that 1.0.0-rc.7 is on crates.io without it.
  `internal/documentation`: the review decisions of the changed chapter and
  of the pages that depend on it are checked again and say so; the
  inventory is generated.
- **`examples/rust-facade/`: a crate whose manifest names `zerodds` alone**
  (projector arc 39, K19, GitHub #80). `build.rs` generates the types of
  `idl/plant.idl` through `zerodds::build` with `runtime_path("::zerodds")`
  and `dds_type_impls(true)`; `src/main.rs` encodes and decodes a sample
  through `zerodds::DdsType` and creates a topic, a writer and a reader of
  the generated type on an offline participant. Measured on the development
  host: `cargo check --offline` and `cargo clippy --offline -- -D warnings`
  of the example pass (with the workspace's `Cargo.lock` copied in, as the
  consumer builds of `zerodds-build`'s tests do; not committed). The
  generated `field_value` writes `f64::from(self.value)` for an IDL
  `double`, which `clippy::useless_conversion` reports in the consumer; the
  example allows it on the module that includes the generated file. Not
  run. Excluded from the workspace like `examples/rust-type`.
- **`zerodds_build::Config::runtime_path`: generated code that reaches the
  runtime through the facade, `::zerodds::wire::…`** (projector arc 39, K19,
  GitHub #80). The generated code named `zerodds_wire`, `zerodds_float128`,
  `zerodds_dcps` and `zerodds_types` as path roots, so a consumer named each
  crate as a dependency. `runtime_path("::zerodds")` writes the path given,
  then the module `wire`, `float128`, `dcps` or `types`; the consumer names
  `zerodds` alone, with `zerodds = { default-features = false, features =
  ["build"] }` as the build dependency and `zerodds::build::Config` in
  `build.rs`. A leading `::` keeps an IDL module named `zerodds` out of the
  way. Without the call the text is the same as before. Text that is no
  Rust path is `Error::RuntimePath` (`Error` is `non_exhaustive`).
  `zerodds-lang-rules`: the module `rust_runtime` (`RuntimeCrate`,
  `RuntimeRoot`, `RuntimeRootScope`, `root`, `path`), a scope like
  `RustMapFormScope`, read by the paths of the Rust codec (`encode.rs`), of
  the defaults (`default_rust.rs`) and of `Float128` and `MapEntry`
  (`adapter/cst.rs`); `zerodds-build` reads it for the runtime imports, the
  `DdsType` impls, the `rust_type` assertions and the `type_identifiers`
  module. The emitters of `zerodds-idlc` for interfaces and type pairs
  (`emit/interface_rust.rs`, `emit/type_pair_rust.rs`) keep the crate
  names. Tests (written, not run on the development host):
  `crates/zerodds-build/tests/runtime_path.rs` holds the text of one unit
  that reaches every such emitter (key holder, map, fixed, wstring, `long
  double` with `@default`, `rust_type`, the dialect's reader and writer
  settings, `type_identifiers`) for both roots: the crate names by default;
  only the facade's paths and no crate name of the runtime with
  `::zerodds`; both texts equal once the module paths are written back as
  crate names; `crate::rt` as a root; five texts that are no path refused;
  `compile_bundle`. `crates/lang-rules/src/rust_runtime.rs` has unit tests
  of the roots and of the path check. `dds_type.rs`:
  `github_80_a_consumer_that_names_zerodds_alone_builds_and_round_trips`
  (`#[ignore]`d, integration-codegen-build) builds a crate whose manifest
  names `zerodds` alone, round-trips a sample and creates a topic.
  `crates/zerodds/tests/contract_build.rs`: the runtime path through the
  facade. Docs: `crates/zerodds-build/README.md` (usage through the facade,
  a table of what the generated code names by root), the crate docs of
  `zerodds-build` and `zerodds`, `crates/zerodds/README.md`.
- **`zerodds`: one crate for Rust, with features; the facade `zerodds-rs`
  becomes it** (projector arc 39, K19, GitHub #80; decision #15957, option
  (a): the crates stay apart). `crates/rs` is `crates/zerodds`, the package
  `zerodds`. Every module is a whole crate (`pub use zerodds_dcps as dcps`):
  `wire` and `float128` always, what generated code names; with `dcps`
  (default, with `metrics`) `dcps`, `qos`, `types`, `foundation`; `async`
  gives `dds_async` (`async` is a keyword; `zerodds-rs` called it `aio`),
  `derive` gives `codec` and the derives `DdsType` and `WireRepr` at the top
  level, `build` gives `build` for `[build-dependencies]`, `flatdata` gives
  `flatdata` with `FlatStruct`, and `xml`, `rpc`, `recorder`, `monitor`
  their crate (`recorder` and `monitor` were fixed dependencies of
  `zerodds-rs`). Features of the runtime without a module: `security`,
  `fips`, `wolfcrypt`, `shm`, `uds`, `tsn`, `iceoryx2`, `rt`, `tokio`; no
  `tcp` (`zerodds-dcps` always carries the TCP transport) and no bridges.
  Without `std` the crate is `no_std` with `wire` and `float128` (`cargo
  check --target thumbv7em-none-eabihf --no-default-features`). The top-level
  names of `zerodds-rs` stay. `[package.metadata.docs.rs]` lists every
  feature but `fips` (aws-lc-sys runs CMake), `wolfcrypt` (a wolfSSL source
  tree) and `iceoryx2` (iceoryx2-pal-posix runs bindgen). Safety class
  STANDARD, `forbid(unsafe_code)`: the `lib.rs` of `zerodds-rs` said SAFE,
  its README and `docs/architecture/02_architecture.md` STANDARD. Tests
  (written, not run on the development host): `crates/zerodds/tests/`, one
  contract target per dependency (`contract_wire`, `contract_float128`,
  `contract_dcps`, `contract_qos`, `contract_types`, `contract_foundation`,
  `contract_dcps_async`, `contract_codec`, `contract_build`,
  `contract_flatdata`, `contract_flatdata_derive`, `contract_xml`,
  `contract_rpc`, `contract_recorder`, `contract_monitor`), each with the
  feature of its dependency as `required-features`, and the feature run
  `async,tokio,derive,build,flatdata,xml,rpc,recorder,monitor` in
  `[package.metadata.crate-tier]`; the unit test
  `github_80_the_use_lines_of_the_issue_resolve`. Release step, not in this
  change: a last version of `zerodds-rs` on crates.io that re-exports
  `zerodds`; the workspace has no package `zerodds-rs` any more.
- **The library name `zerodds` twice: `zerodds-c-api` keeps it, with `doc =
  false`** (projector arc 39, K19, GitHub #80; way L1 of the decision).
  Measured on the development host, cargo 1.97.1: `cargo doc --no-deps -p
  zerodds -p zerodds-c-api` refused with "document output filename
  collision" (exit 101); with `doc = false` on the library of
  `zerodds-c-api` it passes, and `cargo rustdoc -p zerodds-c-api --lib`
  documents that library (exit 0, `RUSTDOCFLAGS=-D warnings`). The weekly
  job `rustdoc` (ci/weekly-checks.yml) runs it after `cargo doc
  --workspace`. `cargo build --workspace` writes `libzerodds.rlib` of both
  packages to one path; Cargo reports that as the warning "output filename
  collision" (cargo#6313; not measured here, no build on the development
  host). A crate that depends on `zerodds` and `zerodds-c-api` renames one
  (`package = ...`).
- **`#[dds(discriminator_idl = "octet")]`: a union of `derive(DdsType)` over
  a `u8` declares `switch (octet)`** (projector arc 38, K4, #14233). A `u8`
  discriminator is IDL `uint8` (`TK_UINT8`) unsaid; beside `discriminator =
  "u8"`, `discriminator_idl = "octet"` makes it `octet` (`TK_BYTE`), as a
  peer's IDL with `switch (octet)` declares it, and `"uint8"` says the
  default. The name joins the two attributes it qualifies: `discriminator`
  names the discriminator's Rust type, `idl` the IDL type of a `u8` on a
  field or a variant; a bare `idl` on the type would read as the type's own
  IDL type, which it is in `#[wire(idl = …)]`. On a union whose
  discriminator is not written `u8` (`core::primitive::u8` and
  `std::primitive::u8` count; the default `i32` and an alias of `u8` do
  not), on a struct and on an IDL `enum` the attribute is a compile error at
  the item. `zerodds-wire`: the field `discriminator_u8_idl` of
  `codec::TypeKind::Union` and the builders `TypeDesc::discriminator_octet`
  and `TypeDesc::discriminator_uint8` beside `key_discriminator`; a pattern
  that names every field of `TypeKind::Union` without `..` has to name it.
  `zerodds-codec`: the IDL text writes the discriminator as the union says,
  and a description that says either of a discriminator that is no `u8` has
  no IDL (`` `discriminator_idl = "octet"` on a union whose discriminator is
  no u8 ``). The octets on the wire do not change. Tests (written, not run
  on the development host): `crates/codec/tests/gh88_type_objects.rs` writes
  the corpus case `union-discriminator-octet` with `derive(DdsType)`:
  `switch (octet)` in its IDL, both identifiers and the COMPLETE object
  those of `idlc` 11.1.0 (`tests/interop-corpus/cyclone-type-objects.tsv`)
  under `wire.codec_dialect: cyclone`, other identifiers with the
  discriminator unsaid (`switch (uint8)`), the XCDR1 and XCDR2 octets of
  `tests/interop-corpus/expected-bytes.tsv`; a hand-written description
  with an `i16` discriminator is refused. `crates/derive/src/lib.rs`: the
  expansion, the refusals with message and span, `discriminator_idl` given
  twice. Docs: `crates/derive/README.md`, the crate docs of
  `zerodds-derive` and `zerodds-codec`,
  `docs/doc-map/interop-and-dialects(.en).md`,
  `docs/doc-map/migration(.en).md`.
- **Tests: identifiers that are keywords of a target language keep their
  IDL spelling in the TypeObjects of generated code and of
  `derive(DdsType)`** (projector arc 38, K5).
  `tools/idlc/tests/keyword_type_objects.rs` generates the corpus cases
  `identifier-target-keywords` and `identifier-escaped-keyword` for C++,
  Python, Java, C# and TypeScript (`zerodds-idlc generate`) and for Rust
  (`zerodds_build::Config` with `dds_type_impls`, a new dev-dependency of
  `zerodds-idlc`), under the specification's form and under `--dialect
  cyclone`, reads the TypeObjects and TypeInformation from the generated
  text (hex strings and runs of `0x..` literals) and holds each to the
  objects and identifiers `zerodds_types::from_ast` forms for the same
  model and form; the topic type's COMPLETE object has to be among them.
  `crates/codec/tests/derive_behaviour.rs`: the fields `r#type`, `class`
  and `r#in` of a derived struct are `type`, `class` and `in` in the
  COMPLETE object and their name hashes in the MINIMAL object the registry
  projects. Written, not run on the development host.
- **`SerializedTypeSupport` and the dynamic types of the C API form their
  TypeObjects in the participant's form; a type rebuilt from received
  TypeObjects keeps the identity it was received with** (projector arc 38,
  K2 and K6, #14222). `zerodds-dcps`:
  `SerializedTypeSupport::create_type_support_in(type_, form)` forms the
  objects in a form (`zerodds_types::from_ast::topic_type_objects_in`);
  `create_type_support` stays in the specification's form, as
  `DdsType::type_identifier()` does, and `create_serialized_topic`,
  `create_dynamic_topic` and `register_type` form such a support anew in the
  participant's form (`DomainParticipant::type_object_form`;
  `SerializedTypeSupport::in_form`, `type_object_form`). A support formed in
  another form keeps it; one built from objects keeps the objects.
  `zerodds-c-api`: `zerodds_dyntype_type_object_in`,
  `zerodds_dyntype_dependency_count_in` and `zerodds_dyntype_dependency_in`
  take a participant and hand out the dynamic type's objects in its form,
  formed once per form; `zerodds_dyntype_type_object` and the other existing
  functions keep the specification's form (no symbol changed);
  `ZeroDdsDomainParticipant::new` wraps a participant created with the Rust
  API. Under `wire.codec_dialect: cyclone` both give the objects of Cyclone
  DDS 11.1.0's `idlc` for the IDL of GitHub #88 and of the corpus case
  `annotation-key-single` (a key member at `0x21`). A type rebuilt from a
  received `CompleteTypeObject` (`ModelFromTypeObjects`, which records the
  object's COMPLETE hash, `Ast::type_identifiers_of`,
  `from_ast::received_complete_hash`; `TypeBuilder::build` carries the record
  over) is handed out with the objects it was received with while its model
  is unchanged (`TypeObjectForm::as_recorded`: a key member's
  `IS_MUST_UNDERSTAND` and `hash_id` as the model records them); before,
  `create_type_support` formed the model in the specification's form, which
  gives a key member received at `0x21` the flags `0x31` and the type another
  COMPLETE identifier (the test asserts both on the formed object; not
  measured on the wire). `SerializedTypeSupport::with_minimal_type_objects`,
  and MINIMAL objects among the dependencies of `from_type_objects`, keep the
  MINIMAL objects a type was received with; the participant registers them
  (`DcpsRuntime::register_received_minimal_type_object`,
  `TypeRegistry::insert_received_minimal`) and announces and serves their
  identifiers (`TypeInformation::from_registry`,
  `TypeRegistry::minimal_hash_of_complete`, `to_minimal` of a type that names
  one) in place of its own projection, which for #88's types under Annex B's
  mask (`IS_NESTED` taken out) is another MINIMAL identifier than `idlc`'s.
  Not changed: the C++ binding (`crates/cpp`,
  `dds::core::xtypes::detail::DynTypeHandle`) hands the specification's
  objects of `zerodds_dyntype_type_object` to the C API. Tests (written, run
  on the test host in the check): `crates/dcps/tests/type_support_form.rs`
  (against `idlc` 11.1.0's tables in `tools/interop-live-peers/cases/gh88-*`
  and `tests/interop-corpus/cyclone-type-objects.tsv`, read by
  `crates/dcps/tests/common/idlc_tables.rs`; one test through two
  participants), `crates/zerodds-c-api/tests/dyntype_form.rs`.
- **The TypeObjects of `derive(DdsType)` and of the built-in types follow
  the participant's form; `#[dds(idl = …)]`** (GitHub #88; projector
  arc 32, K9 #14179, #14182). A participant takes a topic type's identity in
  its own form (`DomainParticipant::type_object_form`, i.e.
  `RuntimeConfig::type_object_form`: `wire.codec_dialect` and the `xtypes.*`
  form settings) when the topic is created; new provided methods of
  `zerodds_dcps::DdsType`: `type_identifier_in`, `type_object_in`,
  `type_object_dependencies_in`, `type_component_in`, whose defaults forward
  to the methods without a form, so generated code keeps the form of its
  generation. `derive(DdsType)` (`zerodds_codec::model::identity_in`, one
  composition of the type's IDL per form) and `DDS::String`,
  `DDS::KeyedString`, `DDS::Bytes`, `DDS::KeyedBytes` answer them: under
  `wire.codec_dialect: cyclone` and nothing else their TypeObjects are those
  of Cyclone DDS's `idlc` (a `@key` member at `0x21`, `hash_id` as written,
  `IS_NESTED` kept), as `zerodds-idlc generate --dialect cyclone` forms the
  same IDL. `DdsType::type_identifier()` and the other methods without a form
  stay in the specification's form. On a field or a union branch
  `#[dds(idl = "octet")]` or `#[dds(idl = "uint8")]` names the IDL type of
  its `u8`, or of the elements of a `Vec` or array of `u8`; a member that
  says either and holds no `u8` has no model (`MemberDesc::u8_idl`,
  `CaseDesc::u8_idl` in `zerodds-wire`). A `u8` unsaid is `uint8` (see
  Changed: it was `octet`). The cause of #88, derived from `idlc` 11.1.0's
  TypeObjects and measured live against Cyclone DDS 11.1.0 (projector arc 32,
  #14573): the issue's Rust
  types declared `octet a;` where its IDL declares `uint8 a;`, so both
  identifiers of the union and of the topic type differed from Cyclone's and
  the types were not assignable; the rest of the type is formed as `idlc`
  forms it, and its one form difference, `IS_NESTED` in the MINIMAL object,
  was kept by `set_minimal_type_flags_kept(true)`. Tests: `crates/codec/tests/gh88_type_objects.rs`
  (the issue's IDL and types, a union with two structure branches, and the
  corpus cases `annotation-key-single` and `annotation-hashid-named` written
  with `derive(DdsType)`, against `idlc` 11.1.0's octets in
  `tools/interop-live-peers/cases/gh88-*/idlc-11.1.0-type-objects.tsv`,
  written by the new `tools/expected-bytes/idlc_type_objects.py`; on Linux
  also the TypeInformation a participant under `cyclone` announces in SEDP).
  Live: `tools/interop-live-peers`, section `gh88` with the new peer
  `crates/codec/examples/gh88_peer.rs` (the issue's program, configured by
  `ZERODDS_CODEC_DIALECT` alone); its nine runs went as the rows of
  `expected.tsv` say (projector #14573): with the issue's types and IDL
  under `cyclone` both identifiers are Cyclone's and samples flow in both
  directions. The C API (`zerodds_dyntype_*`) and `SerializedTypeSupport`
  followed in projector arc 38 (#14222, the entry above).
  `packaging/linux/configs/zerodds.yaml.example` no longer sets
  `xtypes.key_must_understand: flagged`, so that it follows the dialects as
  unset (#13877). Wireshark, measured with tshark 4.6.5: it reads the
  `PID_TYPE_INFORMATION` of Cyclone DDS 11.1.0 and of ZeroDDS alike as
  malformed (no `DHEADER` expected before `TypeIdentifierWithSize`; 5.0.0
  reads it), and both 4.6.5 and 5.0.0 (from the source) read the
  `complete_to_minimal` pairs of a getTypes reply with four octets too many;
  the TypeObjects of a union with two structure branches dissect without
  error (`docs/doc-map/interop-and-dialects.md`).
- **`derive(DdsType)` and `derive(WireRepr)`: every trait impl carries
  `#[automatically_derived]`** (GitHub #84; projector arc 32, #14183;
  `zerodds-derive`, `zerodds-wire` `dds_member_via_wire_repr!`). Marked:
  `DdsTypeInfo`, `DdsUnionInfo`, `DdsSerialize`, `DdsDeserialize`,
  `DdsMember`, `DdsMemberRead` and `zerodds_dcps::DdsType` of a struct or
  union, `DdsMember`, `DdsMemberRead` and `Discriminator` of a field-less
  enum, `WireRepr` and the `DdsMember` and `DdsMemberRead` impls of
  `derive(WireRepr)`, which `dds_member_via_wire_repr!(#[automatically_derived]
  T)` writes; called without the attribute, the macro writes the impls as
  before. The inherent impl that holds `T::idl()` stays unmarked: rustc
  1.97.1 warns on `#[automatically_derived]` there ("cannot be used on
  inherent impl blocks", to become a hard error; measured with
  `cargo check`). Tests: `every_trait_impl_of_a_struct_is_automatically_derived`,
  `every_trait_impl_of_a_union_and_an_enum_is_automatically_derived`,
  `every_trait_impl_of_wire_repr_is_automatically_derived` in
  `crates/derive/src/lib.rs`.
- **The dialects `cyclone` and `cyclone-11.0` write Cyclone DDS's
  TypeObjects, and each form has a setting** (projector arc 32, #13858;
  GitHub #79). Cyclone DDS Insight worked with ZeroDDS only after
  `DomainParticipant::set_minimal_type_flags_kept(true)`, which no setting
  reached. Cyclone's `idlc` (11.0.1 and 11.1.0) keeps `IS_NESTED` and
  `IS_AUTOID_HASH` in its MINIMAL objects, writes a `@key` member without
  `IS_MUST_UNDERSTAND` (`0x21`) and writes the argument of `@hashid` in
  `hash_id` as written, `""` without one (measured in
  `tests/interop-corpus/cyclone*-type-objects.tsv`). `zerodds-idlc generate
  --dialect cyclone` and `zerodds_build::Config::dialect(Dialect::Cyclone)`
  now form all of them so, together with the component forms; the runtime
  takes the MINIMAL type flags and the TypeInformation of a component from
  `wire.codec_dialect`. New settings, each unset following
  `wire.codec_dialect`: `xtypes.minimal_type_flags` (`masked` | `kept`,
  `ZERODDS_MINIMAL_TYPE_FLAGS`), `xtypes.hash_id` (`name` | `argument` |
  `omitted`, `ZERODDS_HASH_ID`), `xtypes.key_must_understand_written`
  (`always` | `declared`, `ZERODDS_KEY_MUST_UNDERSTAND_WRITTEN`),
  `xtypes.component_hash` (`dheader` | `no-dheader`, `ZERODDS_COMPONENT_HASH`),
  `xtypes.component_dependents` (`component` | `members`,
  `ZERODDS_COMPONENT_DEPENDENTS`). The default stays the specification's.
  `type_object_bridge.rs` holds every corpus identifier and every COMPLETE
  object of a case's mapping to `idlc`'s under the dialect of the corpus
  file. Measured live against Cyclone DDS 11.1.0 with the type of #79 (a
  `@key string` and two `@final @nested` member types; `tools/interop-live-peers`,
  section `gh79`, projector #13870), ZeroDDS set by `wire.codec_dialect`
  alone: under `cyclone` the MINIMAL and COMPLETE identifiers of both sides
  are the same and samples flow in both directions; under `specification`
  no sample arrives in either direction.

- **A recursive type in Cyclone DDS 11.1.0's form under the dialects
  `cyclone` and `cyclone-11.0`** (projector arc 32, #13722). Cyclone DDS
  11.1.0 takes the hash of a strongly connected component (DDS-XTypes 1.3
  §7.3.4.9.2) over the member count and the members' TypeObjects without the
  `DHEADER` that rule (12) of §7.4.3.5.3 puts before the `TypeObjectSeq`,
  and names the other members of the component in the TypeInformation of a
  recursive type, each by its own `scc_index`, instead of the
  `SCCIdentifier` of §7.6.3.2.1; its `libddsc` refuses a component whose
  hash it does not compute itself and marks a type invalid whose
  TypeInformation names a component with `scc_index` 0 (read at tag
  `11.1.0`). `TypeObjectForm::component_hash_without_dheader` and
  `TypeObjectForm::component_dependents_as_members` form it,
  `Dialect::component_hash_without_dheader` and
  `Dialect::component_dependents_as_members` answer them (`cyclone` and
  `cyclone-11.0`; `idlc` 11.0.1 compiles no recursive type), `zerodds-build`
  and `zerodds-idlc generate --dialect` take the hash, and the runtime
  announces the TypeInformation in that form under
  `RuntimeConfig::component_dependents_as_members`, which
  `wire.codec_dialect` `cyclone` and `cyclone-11.0` set. The default stays
  the specification's. `crates/types/tests/type_object_bridge.rs` holds the
  components and the TypeInformation of the seven recursive corpus cases to
  `idlc` 11.1.0's for equality, and rebuilds the types from Cyclone's
  components (`TypeRegistry::insert_component`) to write Cyclone's octets;
  `tests/interop-corpus/cyclone*-type-objects.tsv` carry `idlc`'s
  TypeInformation of the recursive cases (`tools/expected-bytes/type_objects.py`,
  matrix 5a5aeaaadd1). `zerodds_test_main` takes `--component-hash` and
  `--component-dependents`; `tools/interop-live-peers` has a Cyclone peer
  built from `idlc`'s type support of a corpus case (`cyclone-idl.sh`) and
  the section `scc`. Measured live against Cyclone DDS 11.1.0 with
  `recursive-mutual`, `recursive-self-sequence` and `recursive-union-branch`
  (projector #13766): in Cyclone's form match and samples in both directions,
  in the specification's form no data in either direction.
- **`zerodds-idlc lint`: an enumerator outside the holder of its
  `@bit_bound`** (DDS-XTypes 1.3 §7.4.1.1.3.1, Table 32: 1–8 an Int8,
  9–16 an Int16). `@value(200)` under `@bit_bound(8)` goes out as `c8`;
  Cyclone DDS 11.0.1 wrote that, 11.1.0 refuses the type. A warning of
  `lint`, not a front-end diagnostic: the interop corpus keeps the case.
  Test: `tools/idlc/src/lint.rs`
  `xtypes_7_4_1_1_3_1_an_enumerator_outside_its_holder_is_reported`.
- **`xtypes.beta`: the writer default of DDS-XTypes 1.4 Beta 1** (env
  `ZERODDS_XTYPES_BETA`, default `false`; GitHub #76). DDS-XTypes 1.4 Beta 1
  (ptc/2026-02-06) §7.6.3.1.1 has writers of XTYPES 1.2 and later "default
  to announce the XCDR2 representation identifier", which 1.3 does not say;
  both keep the empty list as the single element XCDR. With the setting,
  and `wire.data_representation_offer` not set, every DataWriter whose QoS
  and Topic QoS leave DATA_REPRESENTATION unset offers `[XCDR2]` and writes
  XCDR2, `@final` types included. A set `wire.data_representation_offer`
  and a policy set on the writer or its topic win. Without the setting the
  offer stays the XCDR of 1.3. A reader with the default QoS requests
  `[XCDR2, XCDR1]` under both. Test:
  `crates/dcps/tests/writer_data_representation_dialect.rs`.
- **`dcps.endpoint_qos_from_topic`** (env `ZERODDS_ENDPOINT_QOS_FROM_TOPIC`,
  default `false`; GitHub #75). With it, `Publisher::create_datawriter` and
  `Subscriber::create_datareader` take the Topic QoS for
  `DATAWRITER_QOS_DEFAULT` / `DATAREADER_QOS_DEFAULT` as they do for
  `*_QOS_USE_TOPIC_QOS` (DDS 1.4 §2.2.2.4.1.5, §2.2.2.5.2.5): the default
  QoS of the Publisher or Subscriber with the Topic QoS copied over it. A
  QoS given to the call as a value, `DataWriterQos::default()` included, is
  taken as it is; a reader of a MultiTopic keeps the default. Test:
  `crates/dcps/tests/endpoint_qos_from_topic.rs`.
- **XCDR2 as the default offer of a non-final writer under the Cyclone
  dialects** (`RuntimeConfig::non_final_writers_offer_xcdr2`,
  `Dialect::non_final_writers_offer_xcdr2`,
  `qos::writer_data_representation_offer`). With `wire.rtps_dialect:
  cyclone` or `wire.codec_dialect: cyclone` (or `ros-cyclone`), and
  `wire.data_representation_offer` not set, a DataWriter of an
  `@appendable` or `@mutable` type whose QoS leaves DATA_REPRESENTATION
  unset offers `[XCDR2]` and writes its samples in XCDR2 (D_CDR2 / PL_CDR2
  header); the announcement, the match, the encapsulation header and the
  body encoder read the one offer the writer is registered with. A Cyclone
  DDS 11.0.1 reader of such a type requests XCDR2: measured on the Linux
  test host, a ZeroDDS writer of an `@appendable` type with the default QoS
  offered XCDR1 and the pair did not match (OFFERED_INCOMPATIBLE_QOS,
  DATA_REPRESENTATION, policy id 23); with XCDR2 set on the writer it
  matched and the samples arrived. The switch follows
  `xtypes.key_must_understand`: either dialect setting names the vendor, a
  set `wire.data_representation_offer` wins, nothing is inferred from a
  vendor id. Without a dialect the offer stays the XCDR of DDS-XTypes 1.3
  §7.6.3.1.1; `@final` types keep it under every dialect; a
  DataRepresentation set on the writer or its topic always wins. Writers
  registered with the runtime directly (C API `zerodds_writer_create_typed`,
  C++ `TypedWriter<T>`, bridges, durability service, XRCE agent) keep the
  runtime's offer (projector #5592).
- **Union branch ids in the Cyclone DDS numbering**
  (`Dialect::union_branches_from_zero`,
  `TypeObjectForm::union_branches_from_zero`, `from_ast::register_all_in`).
  Under `zerodds-idlc generate --dialect cyclone` (or `ros-cyclone`) and
  `zerodds-build`'s `Config::dialect(Dialect::Cyclone)` the TypeObjects and
  type identifiers number a union's branches without `@id` from 0, as
  Cyclone DDS 11.0.1's `idlc` does; the specification's numbering (the
  discriminator 0, the branches from 1) stays the default. In the default,
  no type holding a union matched a Cyclone DDS peer in either direction
  (measured against Cyclone 11.0.1: `a union member name and member id do
  not agree` as a reader, unequal hashes under DISALLOW_TYPE_COERCION as a
  writer). `crates/types/tests/type_object_bridge.rs` compares the union
  cases of the corpus with Cyclone's own objects in that numbering; its
  former explanation (the discriminator's must-understand bit) was wrong,
  Cyclone sets the bit too.
- **`zerodds-corba-iiop`: `Acceptor::start_on`** starts the acceptor on a
  listener the caller has bound, for a server that names its port in what
  it hands out (an IOR) and binds port 0.
- **`zerodds-monitor`: `admin` and `json`** — the admin endpoints of a daemon
  (`/catalog`, `/healthz`, the metrics path, `/`) and the JSON log text (escaping,
  RFC 3339 timestamp, the five log levels, threshold, log line);
  **`zerodds-observability-otlp`: `OtlpConfig::from_endpoint`,
  `OtlpConfig::from_env` and `spawn_flush_loop`**. The bridge daemons (AMQP,
  CoAP, CORBA/DDS, gRPC, MQTT, WebSocket, WebDDS, Zenoh, OPC UA) use them
  instead of a copy each; their public functions stay as thin wrappers.
- **CORBA 3.3 (`corba-3.3`): the ORB, interoperability and component parts
  completed**. System exceptions of Part 1 §8.12 with minor codes and
  completion status; `orb_init` with the `-ORB*` arguments and the initial
  references; portable interceptors redesigned after §16 (flow stack,
  ForwardRequest, PICurrent, `IorInfo`, `ORBInitInfo`); DynAny and
  DynAnyFactory (§13.2); client-side policy management. TypeCode with all 37
  TCKinds and `any` values of every kind; IOP::Codec and CodecFactory
  (ENCODING_CDR_ENCAPS 1.0 to 1.4, checked octet for octet against JacORB
  3.9). GIOP 1.3 and 1.4, Table 7.2 as data, service contexts after §7.7,
  code set negotiation after §7.10.2.6, LOCATION_FORWARD(_PERM) and
  NEEDS_ADDRESSING_MODE, ZIOP (§12.1) and MIOP with the Multicast Group
  Manager and the gateway (§11, measured against JacORB 3.9); CSIv2 identity
  assertion and authorization tokens; corbaloc/corbaname after §7.6.10 and
  Full IOR conformance. CCM: connector fragments, the IDL3+ model of port
  types and connectors, the D&C extension for connectors, the executor
  equivalent IDL and the `ExecutorLocator` of the CIF. OMG CIDL (Part 3 §8)
  under `Dialect::cidl` with PSDL, `zerodds_ast::cidl` and
  `zerodds-idlc dump-cidl`.
- **`zerodds-transport-uds`: the stream mode, Windows and shared
  directories** (`zerodds-uds-transport-1.0`). `UdsStreamTransport` over
  `AF_UNIX` `SOCK_STREAM` (hello `ZUDS` plus the sender id, length-prefixed
  frames), the UDS transport on Windows (a protected ACL on a created
  `base_dir`, reparse points refused); `UdsConfig::socket_mode`,
  `base_dir_mode` and `send_timeout` (a send to a full peer fails with EAGAIN
  after it), the socket mode set without following a symlink, the
  recommended shared directory mode 3770; a datagram above `max_datagram` is
  `RecvError::BufferTooSmall`, the bind checks the socket buffers the kernel
  granted. `zerodds-dcps`: `transport.uds.base_dir`, `socket_mode`,
  `base_dir_mode`, `max_datagram` and `mode`, the events
  `transport.user_recv.datagram_above_limit` and `transport.uds.bind_failed`.
  Platform jobs `platform-macos-transport-uds`, `platform-windows-transport-uds`
  and `platform-windows-dcps-uds` (not run on Windows from here).
- **`zerodds-transport-shm`: a ring a reader checks, one wait on every
  platform, Windows and a region without an operating system**
  (`zerodds-shm-transport-1.0`). The reader checks every length, skip and
  head against what a writer can publish and resumes after a corrupt frame
  (event `shm.corrupt_frame`); the pair lock in a per-user pair directory
  keyed by the segment name; futex, `os_sync_wait_on_address`,
  `__ulock_wait` or a FIFO per segment instead of a sleep-poll; the owner's
  drop decided under the pair lock (a superseded owner's send fails); on
  Windows segment files mapped through an unnamed file mapping, renamed
  before removal, and the sweeps at a participant's start. `RegionShmTransport`
  is a no_std + alloc transport over a region the integrator gives, with a
  session rule and an integrator-chosen wait; measured between two
  bare-metal Cortex-A53 cores under QEMU (10 000 frames) and on
  armv5te under qemu-arm (weekly jobs `no-std-shm-two-cores`,
  `no-std-shm-armv5te`). Platform job `platform-windows-dcps-shm`.
- **`zerodds-mqtt-bridge`: the standalone broker server holds the server
  statements of MQTT 5.0** (`mqtt-5.0` chapters 3, 4 and 6). Session Expiry
  and Session Present, takeover with DISCONNECT 0x8E, Keep Alive and Server
  Keep Alive, Assigned Client Identifier, Will with Will Delay Interval,
  forwarded properties, Message Expiry, Retain Handling, No Local,
  Subscription Identifiers, Shared Subscriptions, Topic Alias, Receive
  Maximum and Maximum Packet Size in both directions, enhanced
  authentication, a strict reading of every client packet
  (`server/inbound.rs`) and the typed property set of Table 2-4
  (`property_set.rs`). Listeners on TCP, TLS, WebSocket and WebSocket over
  TLS (features `websocket` and `tls`). Measured against Mosquitto 2.0.21
  clients and Eclipse Paho in the weekly job `integration-bridges-vendor`.
- **`zerodds-mqtt-bridged`: the daemon of `zerodds-mqtt-bridge-1.0`** (§1 to
  §12). The CONNECT and PUBLISH properties of §4.2, MQTT 3.1.1 as a
  compatibility mode, tenants, the keys of §3, the exit codes of §2; one
  SUBSCRIBE per topic filter with its Subscription Identifier, no echo of the
  bridge's own messages, dispose and unregister in both directions
  (`zerodds_op`), the catalog of §5.2 on `<own_topic_prefix>/<client_id>/
  catalog`, the QoS of §6 (lifespan, deadline, liveliness, partition, the
  replay of transient and persistent topics, `data_representation`), the
  session kept in `mqtt.session_dir` across restarts, reconnect with
  `mqtt.reconnect`; `auth.mode` none, password, mtls and enhanced
  (SCRAM-SHA-256, OAUTHBEARER) with the ACL of §7.3 per subject; the metrics
  of §8.2, one JSON log line per event on stdout and OTLP spans per PUBLISH
  round trip; SIGHUP reloads TLS material and credentials; the Windows
  service `ZeroDDSMQTTBridge` (not run on Windows). The broker matrix
  Mosquitto 2.0.21, EMQX 5.8.6, HiveMQ 4.57.0 and Aedes 1.0.2 with Cyclone
  DDS, Fast DDS and RTI Connext participants (`tests/cross_vendor.rs`).
- **`zerodds-bridge-security`: `ScramClient`** (SCRAM-SHA-256 client, RFC
  5802/7677), `oauthbearer_initial_response` (RFC 7628) and
  `jwt_subject_unverified`. **`zerodds-dcps`: `cli::running_as_service()`.**
- **`zerodds-time-service`: the Timer Event Service, CORBA objects and secure
  time** (`omg-time-1.1`). Module `timer_event` (CosTimerEvent, §2.2 to §2.4,
  feature `timer-event`, default) pushes `TimerEventT` to a
  `CosEventComm::PushConsumer`; feature `serve` gives `CosTime::TimeService`,
  UTO and TIO as CORBA objects over IIOP (GIOP 1.0 to 1.2, checked against an
  omniORB 4.3 client), a remote caller gets no current time by default
  (`CORBA::NO_PERMISSION`) and `proxy::TimeServiceProxy` widens time and
  inaccuracy by half the measured round trip (App. B.2). `TimeService::
  administered` with `admin::TimeAdmin` (authorized by an `AdminAuthorizer`,
  recorded by an `AuditSink` before it takes effect); `secure_universal_time`
  returns a time only from a designated source that is synchronized,
  protected in transit and monotonic (App. A, App. B). Absolute UTOs carry
  the time displacement factor of the local time zone (§1.3.2.4).
- **`zerodds-dcps`: `time_source::KernelClock`** (Linux) reads the time, the
  error bound and the synchronization state with one `adjtimex(2)`.
  **`zerodds-security-logging`: feature `time-service`**, the
  `JsonLinesLoggingPlugin` as the audit sink of the Time Service.
- **`zerodds-xrce-agent`: federation of agents and HEARTBEATs only to an
  active client** (`dds-xrce-1.0` §10.4, §8.3.5.12). With `upstream:` the
  agent is a client of another agent for its routed clients and relays their
  operations; requests on a reliable stream stay with the relay until the
  upstream agent acknowledged them; a RESET ends the client's reads upstream;
  measured against the eProsima Micro-XRCE-DDS Agent 3.0.1 (weekly job
  `vendor-live-xrce`). HEARTBEATs go out while the client was heard within
  `heartbeat.client_active_window_ms`. **`zerodds-xrce-client`:**
  `XrceClient::forward` and the calls a relay needs.
- **`zerodds-grpc-bridged`: the daemon of `zerodds-grpc-bridge-1.0`** (§1 to
  §12). The `grpc.*` limits of §3 on the wire (SETTINGS, connection and
  stream windows, keepalive PINGs, `SETTINGS_MAX_HEADER_LIST_SIZE` 16384);
  tenants with a participant each, bound to the client certificate; Publish
  as a client stream with one PublishAck; the messages of §4.2 on the wire
  (`proto/zerodds/chat/v1/bridge.proto`); HTTP/2 flow control on the sending
  side, CONTINUATION, padding; gzip and deflate; `grpc-timeout`; the status
  table; reflection (`grpc.reflection.v1` and `v1alpha`) with file
  descriptors; the §5.1 default service and package, `topics[].idl_file` and
  `GET /idl/<dds_name>`; the QoS map of §6 (best-effort drops, retained
  samples of TRANSIENT_LOCAL topics within one limit of 10 000 per
  participant, lifespan per topic and per call, deadline, KEEP_ALL on the
  writer); `topics[].keyed`; `grpc.tls.min_version` and `cipher_suites`; JWT
  with ES256 beside RS256, `auth.mode none` only on a loopback bind, h2c only
  on a loopback bind; one JSON log line per event on stdout with an `rpc`
  line per call; OTLP server spans with a W3C traceparent and `intValue`
  attributes; the drain on SIGTERM (`grpc.drain_secs`, GOAWAY with the last
  stream, REFUSED_STREAM, the DDS acknowledgements awaited); the Windows
  service `ZeroDDSGrpcBridge` (not run on Windows; the weekly job
  `platform-windows-grpc-bridge-build` builds it); the modules of §12.1.
  grpc-go, grpc-java, tonic, ghz, BloomRPC, grpcurl and the OpenTelemetry
  Collector run against the daemon in the weekly job
  `integration-bridges-vendor-grpc`, with a Cyclone DDS participant on the
  DDS side.
- **`zerodds-hpack`: `Decoder::set_max_header_list_size`** (RFC 9113 §6.5.2):
  a larger header list is decoded to its end without its fields and reported
  as `HeaderListTooLarge`.
- **`zerodds-observability-otlp`: `IntAttribute` and
  `OtlpExporter::add_span_with_ints`** write span attributes as an AnyValue
  with `intValue`; the connect waits at most the configured timeout per
  resolved address, and an endpoint with an IPv6 address in brackets works.
- **`zerodds-monitor`: `TraceParent` implements `FromStr`** per W3C Trace
  Context §3.2.
- **`zerodds-dds4ccm`: the DDS-DLRL ports and connectors** (`dds4ccm-1.1`
  §8, Annex B). The trait `CacheOperation` (implemented by
  `zerodds_dlrl::cache::Cache`), `DlrlPortType` with a home receptacle per
  class (the `ObjectHome` of the class), `DlrlPort` and `DlrlConnector` on
  `DDS_Base` with a mirror port per DLRL port. The fragment creates the Cache
  by `cache_usage`, registers the homes, applies the QoS profile
  (`topic_filter` per topic; the DomainParticipant, Publisher and Subscriber
  take the container the filter selects for every topic of the port) and
  enables the DCPS entities; `error_listener` gets the statuses of the DCPS
  entities of the ports; names that collide with an IDL keyword are refused.
  The IDL of Annex B, `idl/ccm_dds_dlrl.idl`, over the DLRL IDL of
  `zerodds-dlrl`, checked against `DDS::Cache` and the trait. Not built: home
  receptacles typed by generated home classes (no Rust generator for the
  DLRL classes yet).
- **`zerodds-dlrl`: `Cache::set_new_topic_qos`** gives the QoS of a Topic
  that `register_all_for_pubsub` creates; a Topic the DomainParticipant
  already has is used with its QoS (`dlrl-1.2` §8.1.5.3).
- **`amqp-dds-endpoint`: the listener is an AMQP 1.0 container**
  (`amqp-1.0` Part 2, Part 3). Begin, attach, flow, transfer, disposition,
  detach and end follow the rules of Part 2; links attach to queue nodes
  shared by the connections, with the outcomes of Part 3 §3.4 and dynamic
  nodes; idle time-out with heartbeats. `<limits>` is applied
  (`idle-timeout-ms`, `max-sessions-per-connection`, `max-links-per-session`,
  `max-connections`), the nodes are bounded (`<nodes max-nodes max-messages
  max-octets>`, beyond a bound `amqp:resource-limit-exceeded`). A protocol
  header it does not support is answered with the one it supports. Measured
  against Apache Qpid Proton (weekly job `integration-bridges-vendor-amqp`).
- **`zerodds-amqp-bridge`: the type system of AMQP 1.0 Part 1 completed**
  (`amqp-1.0` §1.6). `decimal32`, `decimal64` and `decimal128`; described
  values with a symbolic descriptor (module `descriptors`); arrays of
  described values with their shared constructor and arrays of elements
  without octets. The decoder bounds what a value takes beyond its octets
  over the whole value.
- **`zerodds-amqp-endpoint`, `amqp-dds-endpoint`: transactions of AMQP 1.0
  Part 4** (`amqp-1.0` §4.1 to §4.5.8). The listener is a transactional
  resource (coordinator, declare and discharge, transactional posting,
  retirement and acquisition, `<transactions max-transactions timeout-ms>`);
  `txn::TxnClient` and `txn::TxnController` are a transaction controller on
  the client connection. Measured with Apache Qpid Proton as the controller
  and Apache ActiveMQ Artemis 2.44.0 as the resource. New modules `peer` (the
  answering side of a connection as a state machine without I/O) and
  `terminus`.
- **`zerodds-amqp-bridged`: the daemon of `zerodds-amqp-bridge-daemon-1.0`**
  (§1 to §12). The QoS of §6 (KEEP_ALL, `qos.deadline_ms`,
  `qos.liveliness_lease_ms`, `qos.partition`, a durable node for a
  durability other than volatile, the heartbeat at half the idle time-out);
  released and modified as Part 3 §3.4.4 and §3.4.5 say; tenants, each with
  its own participant and broker connection; SASL SCRAM-SHA-256 and
  SCRAM-SHA-512, EXTERNAL with the subject DN of the client certificate in
  the topic ACL, and XOAUTH2; claims-based security (`amqp.cbs.*`, a SAS
  token per address on `$cbs`, renewed at four fifths of its lifetime); one
  JSON log line per event on stdout and OTLP spans per TRANSFER round trip;
  the startup steps and the drain of §9.2 logged (`drain_started`,
  `shutdown_with_queued`), credit granted during the drain sends no message
  queued before the stop; the console control handler on Windows;
  `topics[].type_file` on every keyed topic computes the KeyHash of a writer
  that sends none (Cyclone DDS 11.0.1). The modules of §12.1. The broker
  matrix of §10 measured against Apache ActiveMQ Artemis 2.44.0, Apache Qpid
  Dispatch Router 1.19.0, Apache Qpid Broker-J 9.2.1, RabbitMQ 4.0.5 and
  Solace PubSub+ Standard 10.26 (weekly jobs `integration-bridges-vendor-amqp`
  and `integration-bridges-vendor-amqp-solace`), a Cyclone DDS writer in
  front of the daemon in `vendor-live-dispose-bridges`. Not measured: Azure
  Service Bus.
- **`zerodds-amqp-endpoint`: the flow control of AMQP 1.0 §2.6.7 on every
  link** (`amqp-1.0` §2.6.7). A sending link asked to drain consumes the
  credit it cannot use and sends its flow state; a flow with `echo` is
  answered with the state of the link or the session; a receiving link
  follows the broker's delivery-count and grants consumed credit again. The
  same for the `$cbs` links and the transaction controller.
- **`zerodds-dcps`: `DcpsRuntime::set_user_reader_key_support`** gives a
  reader registered without a TypeIdentifier the type its instance keys are
  read with; `participant::host_name` returns the host name the host id is
  built from.
- **traceability: every key a bridge daemon reads is in its man page**, under
  the heading of its own section (`zerodds-amqp-bridge-daemon-1.0` §11).
- **`zerodds-dlrl`: the DLRL of DDS 1.2 chapter 8 over `zerodds-dcps`**
  (`dlrl-1.2` §8.1.3 to §8.1.6, §8.2.2, Annex B). The model of §8.1.3
  (`model`) and the structural mapping of §8.1.4 with its rows (`mapping`,
  `rows`), including classes on a fixed DCPS model (`NoOid` keys,
  `KeyAssociation`). The run-time entities of §8.1.6 (`cache`, feature
  `dcps`): `CacheFactory`, `Cache`, `CacheAccess`, `Contract`, `ObjectHome`,
  `ObjectRoot`, the listeners, `Selection` with `FilterCriterion`,
  `QueryCriterion` and `SelectionListener`, and the collections `List`,
  `Set`, `StrMap` and `IntMap`. Update rounds run on a thread of the Cache in
  the order of §8.1.6.4; manual mode with `load`; `Cache::lock` and `unlock`,
  `deref_reference` and `auto_deref`. `CacheAccess::write` publishes created,
  modified and destroyed objects, also objects received from another
  participant. Each Cache has its own Publisher and Subscriber, created not
  enabled, so PRESENTATION can be set before `enable_all_for_pubsub`; a graph
  written by one `write` arrives in one update round. Every operation of a
  deleted entity raises `AlreadyDeleted`; the exceptions carry a message and
  the repository id `IDL:DDS/<name>:1.0`. Queries and filters in the grammar
  of Annex B (`criterion`) and `ObjectHome::set_content_filter`. The XML
  model tags of §8.2.2.3.1 (`model_tags`, feature `model-tags`) and the
  generator from model description and tags (`generation`). Oids carry the
  host id and the namespaced process id. Measured against a Cyclone DDS
  0.10.5 C program on a fixed DCPS model in both directions (weekly vendor
  job).
- **`zerodds-dlrl`, `zerodds-dlrl-codegen`, `zerodds-idlc`: the IDL PSM of
  DLRL** (`dlrl-1.2` §8.2.1). `crates/dlrl/idl/dds_dlrl.idl` and
  `dds_dcps.idl`, each declaration bound to its Rust item by a test;
  `generate_implied_idl` writes the implied IDL of an application class
  (§8.2.1.2.2); `zerodds-idlc dlrl --lang idl` writes it for the valuetypes
  deriving from `DDS::ObjectRoot`, and `--lang all` includes it. Compiled by
  omniidl 4.3.3 in the weekly job `integration-bridges-vendor-corba`.
- **`zerodds-dcps`: `DomainParticipant::create_disabled_publisher` and
  `create_disabled_subscriber`** create a Publisher or Subscriber not enabled,
  whatever the participant's ENTITY_FACTORY says.
- **`zerodds-sql-filter`: `Grammar::Dlrl12` and `parse_with`** for the
  grammar of DDS 1.2 Annex B; `CmpOp` and `Operand` are exported.
  **`zerodds-xml`: `parse_xml_tree_bytes`** reads a document in UTF-8 or
  ISO-8859-1 as its declaration says.
- **`zerodds-websocket-bridge`: RFC 6455 in full and permessage-deflate**
  (`websocket-rfc-6455`). New module `connection` (`Receiver`, `Sender`):
  every frame is checked at its header (masking by role, reserved bits and
  opcodes, shortest length, control frames, size limits), fragments are
  reassembled, invalid data fails the connection with its close code (1002,
  1007, 1009) and the closing handshake of §7 behind it. permessage-deflate
  (RFC 7692) with negotiated window and context takeover. Masking keys come
  from the operating system, one per frame. The Autobahn|TestSuite runs
  against both roles in the weekly jobs `integration-bridges-vendor-autobahn`
  and `-autobahn-deflate-a`/`-b` (517 cases, 514 OK, 3 INFORMATIONAL on the
  Linux test host). The WebSocket client of the MQTT daemon validates the
  server's frames and fails with a Close frame of the violation's code.
- **`zerodds-ws-bridged`: the daemon of `zerodds-ws-bridge-1.0`** (§1 to
  §12). Origin check (`origin.allowed`, `origin.required`, HTTP 403), frame
  and message limits (`limits.*`), the HTTP status of an invalid handshake
  (400, 403, 405, 408, 426), the QoS map of §6 (bounded send queues,
  RELIABLE waits and BEST_EFFORT drops the oldest, kept samples for late
  subscribers, `deadline_missed`, Ping with Close 1011), `/healthz`, the
  catalog (`catalog_on_connect`) and `/schema/<slug>` as IDL and XML, JWT
  with ES256 beside RS256, the metric families of §8.2, one JSON log line
  per event on stdout (the daemon wrote free text to stderr and ignored
  `log_level`), OTLP spans per connection and message, tenants as
  participants of their own (§1 L6), the drain on SIGTERM
  (`shutdown_drain_ms`, Close 1001 on every connection) and the Windows
  service `ZeroDDSWSBridge` (`zerodds_dcps::cli::run_as_service`, not run on
  Windows). Measured against Cyclone DDS and Fast DDS (`tests/cross_vendor.rs`)
  and Python websockets 17.4.
- **`zerodds-transport-tcp`: the dialects of other vendors and discovery over
  TCP** (`zerodds-tcp-transport-1.0` §2.5, §4.1 to §4.3, §6.1).
  `transport.tcp_dialect` names the dialect of the connections a runtime
  opens: `zerodds` (the handshake of §3, default), `rtps` (RTPS messages back
  to back, delimited by the messageLength of the HeaderExtension), `cyclone`
  (the stream of Cyclone DDS, length submessage 0x81) and `fastdds` (RTCP of
  Fast DDS with its control messages, logical ports in locators above 65535).
  The listener detects the dialect of an accepted connection at its first
  octets; `transport.tcp_accept_dialects` restricts it. SPDP, SEDP, WLP,
  TypeLookup and the DDS-Security builtin endpoints run over TCP
  (`transport.tcp_port`, `discovery.peers` entries `tcp://ip:port`,
  `discovery.unicast_transports`); a participant without unicast locators is
  reached on the connection it opened. Measured over TCP alone against
  Cyclone DDS 0.10.5 (`ddsperf`) and a running Fast DDS 3.6.1. Not built:
  the TCP and TLS protocol of RTI Connext (§6.2).
- **`zerodds-transport-tcp`: the handshake of §3 in full**
  (`zerodds-tcp-transport-1.0` §3.3 to §3.8). The accepting side decides a
  request against `handshake::ServerPolicy` (version, reserved flags, vendor
  id from `transport.tcp_accepted_vendors`, peer limit, logical-port claim
  from `transport.tcp_logical_port_claim`); a request with a reserved flag
  is answered `ReservedFlagsSet` (code 5, new), a connection beyond the limit
  `ResourceLimit` within the client's budget, after which the client waits
  1 s; one deadline of 2 s per side; counters `truncated_frames`,
  `connection_errors`, `refused_unanswered`, `connect_rejections`,
  `peer_closed_connections`.
- **`zerodds-dds4ccm`: DDS for Lightweight CCM 1.1, the DCPS part**
  (`dds4ccm-1.1` §7.2 to §7.4, Annex A, C, D, E). New crate over the DCPS
  entities: the basic port interfaces of §7.2.2.1 (`InstanceHandleManager`,
  `Writer`, `Updater`, `Reader`, `Getter`, `Listener`, `StateListener`, the
  two listener controls, `ContentFilterSetting`, `PortStatusListener`,
  `ConnectorStatusListener`) with their connector fragments and
  `ReadInfo::instance_status` by Figure 7.2, including
  `INSTANCE_FILTERED_IN`/`OUT` for the query of a Reader; the port types
  `DDS_Write`, `DDS_Update`, `DDS_Read`, `DDS_Get`, `DDS_Listen`,
  `DDS_StateListen` with the attribute `filter`; the connectors `DDS_Base`,
  `DDS_TopicBase`, `DDS_State` and `DDS_Event` with their mirror ports
  (HISTORY KEEP_LAST and KEEP_ALL where the profile sets none); the DCPS
  entities of the ports from the container's or component's defaults or
  dedicated to the port (§7.4.1, §7.4.3); the threading policy of §7.4.4;
  `qos_profile` as XML or `file:` URL with a `#Profile` fragment; the QoS
  profiles of Annex E. The IDL of Annex A is shipped
  (`crates/dds4ccm/idl/ccm_dds.idl`) and a test compares every method of the
  Rust interfaces with it. A connector that finds a topic with other
  `topic_qos` is refused with `ConnectorError::TopicQos`; a refused port
  connection deletes what it created. Not built: the DLRL ports and
  connectors of §8 and Annex B, which need `Cache`, `CacheAccess` and
  `ObjectHome` of DDS-DLRL in `crates/dlrl`.
- **`zerodds-dcps`: `DataReader::read_instance_w_condition`** (DDS 1.4
  §2.2.2.5.3.14), the read of one instance through a ReadCondition or
  QueryCondition.
- **`zerodds-xml`: the schema of the DDS4CCM QoS profiles and the default
  profile of Annex D** (`DDS4CCM_QOS_PROFILE_XSD`,
  `DDS4CCM_DEFAULT_QOS_PROFILE_XML`), measured against the reader with
  `xmllint`; the ci-rust image installs `libxml2-utils` for these tests.
- **`zerodds-corba-bridged`: the types of a mapping from the IDL of its
  interface** (`zerodds-corba-bridge-1.0` §5.2, §4.3). `mappings[].idl_file`
  names the IDL; the daemon looks up the operation (an attribute as
  `_get_<name>`/`_set_<name>`) and generates
  `<Interface>::<operation>::Request`, `Reply` and `Notify` into
  `corba.idl_dir` (default `/var/lib/zerodds/corba-bridge`), one file per
  `idl_file`. The layout is the one of §4.3, so the argument bytes pass
  through; a user exception is a variant of the reply type by its
  `exception_kind`, and the daemon writes the GIOP exception (repository id
  and members) from it. `correlation_id` names the first member of the
  generated types. Operations with `wchar`, `wstring`, `fixed`, `any`,
  object references or valuetypes are refused at start. Measured against
  omniORB 4.3 and Cyclone DDS 0.10.5 (idlc compiles the generated IDL).
- **`zerodds-corba-bridged`: tenants, SSLIOP only, the QoS of Bridge-Spec
  §6, the log line, the spans and the CSIv2 metric of §8**
  (`zerodds-corba-bridge-1.0` §1 L6, §4.7, §6, §8). Each entry of `tenants`
  is a DDS participant of its own on its domain with its mappings; an SSLIOP
  session whose client certificate it names is bound to it, its IORs are
  the lines `@<tenant> …` of `ior_file`. `corba.ssliop.required` reaches
  the objects over SSLIOP only: the IORs name IIOP port 0, the plain
  listener answers a LocateRequest with `OBJECT_FORWARD` and a Request with
  `LOCATION_FORWARD`. `qos.history`, `lifespan_ms`, `deadline_ms`,
  `liveliness_lease_ms` and `partition` go to the DDS endpoints; with
  `transient_local` the replies are kept per request hash and a repeated
  request is answered from them; a reply topic that misses its deadline
  answers the waiting requests with `TRANSIENT`. Every exchange is one JSON
  line (`exchange`, with `timestamp` and the fields of §8.1), and with
  `OTEL_EXPORTER_OTLP_ENDPOINT` a span `giop.request` with `dds.publish`,
  `dds.subscribe` and `giop.reply`; `zerodds_corba_bridge_csiv2_failures_total{reason}`.
  GIOP 1.1 replies are fragmented too. The daemon is split into the modules
  of §12.1 (`src/bridge_daemon/`).
- **`zerodds-coap-bridged`: a topic's type, the five forms of a sample,
  DELETE, No-Response, the QoS of Bridge-Spec §6, the ops of §8**
  (`zerodds-coap-bridge-1.0` §3 to §8; RFC 7641, RFC 7959, RFC 7967). A
  topic's `idl_file` gives the daemon the type: a POST or PUT in
  XCDR2 little or big endian (65000, 65001), XCDR1 little endian (65002),
  JSON (50) or CBOR (60) is read as a sample of it (`4.00` otherwise) and
  written keyed by its instance; a GET or a notification gives the form
  Accept names; `/.well-known/core` names the forms and `type=`,
  `GET /schema/<slug>` returns the IDL. DELETE disposes the instance named
  by `key_hash` or by a sample in the body, with its key holder. No-Response
  suppresses the response classes its bits name, also at the proxy.
  Notifications of a RELIABLE topic are Confirmable and retransmitted, a
  newer one takes the place of one in flight; a Reset, an unacknowledged
  notification, an unanswered ping (`coap.keep_alive_secs`) or a missed
  deadline (`deadline_ms`, `5.03` with Max-Age 0) ends an observation;
  `observe_max_age_secs` bounds the time without an acknowledgement (RFC
  7641 §4.5). TRANSIENT_LOCAL with KEEP_LAST(N) gives a new observer the
  last N samples, VOLATILE none; `lifespan_ms` is the Max-Age; the partition
  and the liveliness lease go to the DDS endpoints. `coap.block_size` cuts
  every representation into Block2 blocks, `coap.max_body_size` bounds a
  Block1 transfer (`4.13` with Size1), a block out of order is `4.08`. The
  log is JSON on stdout with the fields of §8.1; `metrics.path`; the ten
  families `zerodds_coap_bridge_*` of §8.2 with their labels (DTLS handshakes
  by result through `zerodds_dtls_openssl::Server::failed_handshakes`); with
  `OTEL_EXPORTER_OTLP_ENDPOINT` a span `coap.request` per exchange with its
  child `dds.write`. `content_format.*` sets the numbers;
  `data_representation: xcdr1` writes XCDR1 for readers that accept only it.
- **`zerodds-coap-bridge`: the client matrix of Bridge-Spec §10 and
  §12.3** (`tests/cross_vendor.rs`). Besides libcoap: aiocoap and Eclipse
  Californium post, read and observe a typed topic in JSON; Eclipse
  Wakaama's LwM2M client registers and reads the daemon's answer; a JSON
  sample libcoap POSTs reaches a Cyclone DDS reader, and a Cyclone DDS
  writer's sample reaches libcoap's observation. The weekly job
  `integration-bridges-vendor` provisions them (`tests/integration/provision.sh`:
  `aiocoap`, `cyclonedds-dev`, `californium` 3.14.0 from Maven Central with
  its sha256, `wakaama` built from its tag at its commit).
- **`zerodds-coap-bridged`: tenants** (`zerodds-coap-bridge-1.0` §1 L6,
  `tenants`). Each tenant is a DomainParticipant of its own with its
  topics, observations and catalog; a DTLS session whose subject a tenant
  names is bound to it for its life. Plaintext, multicast and the sessions
  no tenant names address the participant of `domain`. The metrics of a
  tenant's topic carry `topic="<tenant>/<dds_name>"`.

- **`zerodds-dtls-openssl`: DTLS 1.2 on OpenSSL 3.2 or later, with raw
  public keys** (RFC 6347; RFC 7252 §9; RFC 7250; RFC 6920; ADR 0014). A new
  crate: pre-shared keys, X.509 certificates checked against trust anchors
  and the peer's name, and raw public keys checked against RFC 6920 names
  (`KeyName`: `ni:`, `nih:` with its Luhn mod 16 check digit, the binary
  form; `sha-256` to `sha-256-32`). A server on one UDP socket with the
  cookie exchange of RFC 6347 §4.2.1 and at most 64 handshakes at a time, a
  client, blocking, a thread per session, `Waker` to interrupt a waiting
  receive. The suites RFC 7252 makes mandatory are offered first; a security
  callback lets TLS_PSK_WITH_AES_128_CCM_8 and
  TLS_ECDHE_ECDSA_WITH_AES_128_CCM_8 pass, which OpenSSL 3 rates below its
  default level, CCM and GCM follow for peers whose OpenSSL leaves CCM out
  (OpenSSL 3.5.6's `DEFAULT` has no CCM suite, measured). `vendored` builds
  OpenSSL from source.

- **`zerodds-coap-bridged`: RawPublicKey mode** (RFC 7252 §9.1.3.2,
  §9.1.3.2.1; `coap.dtls.rpk_key_file`, `coap.dtls.rpk_trusted`,
  `proxy.dtls.rpk_key_file`, `proxy.dtls.rpk_trusted`). The daemon shows a
  raw public key and accepts the client keys whose RFC 6920 names it lists;
  the proxy does the same towards `coaps` destinations. The ACL subject of a
  raw public key is `rpk:` and its `ni` URI. Checked against libcoap 4.3.4
  with GnuTLS in both directions; an untrusted key gets no session.

- **`zerodds-coap-bridged`: CoAP-to-CoAP proxy** (RFC 7252 §5.7, §5.6,
  §8.2.2, §11.2; RFC 8768; RFC 7959 §2.10; `proxy.*`). A forward proxy for
  requests with Proxy-Uri or Proxy-Scheme (without `proxy.forward` they are
  `5.05`, unless they name the daemon itself, which serves them), reverse
  routes from a path to an origin URI with the Location-Path mapped back.
  Every option of a proxy request is processed: an unrecognized Unsafe one
  is `4.02`, an unrecognized Safe-to-Forward one is forwarded; an
  unrecognized Unsafe option in a response, an undecodable response or a
  Reset is `5.02`, no response `5.04`. Hop-Limit is decremented or
  inserted (16), `5.08` with the daemon's identifier at zero, a loop seen
  in a `5.08` diagnostic is not forwarded. A cache for `2.05` responses to
  GET with the Max-Age reduced by the time in the cache, ETag validation,
  invalidation on `2.01`/`2.02`/`2.04`; the response to a `coaps` request is
  kept per DTLS identity only. `coaps` destinations over DTLS with the
  certificate checked against `proxy.dtls.ca_file` (new
  `DtlsCoapClient::connect_verified`) or with a PSK, by default only for a
  client that comes over DTLS. Multicast destinations return every
  response within `proxy.multicast_wait_ms`. The proxy joins Block2 blocks
  of the destination and Block1 blocks of the client and cuts its answers
  into blocks within the amplification limit of §11.3. A slow response is
  preceded by an empty ACK and sent as a separate Confirmable response; a
  retransmitted request is carried out once. `CoapCache` takes a
  `CacheKey` with a `CacheScope` (`store_response`, `serve`,
  `revalidated`, `invalidate`) and evicts the entry stored longest ago.

- **`zerodds-coap-bridged`: Block2 for GET, and no large amplification
  without authentication** (RFC 7959 §2.2, §2.4, §2.6; RFC 7252 §11.3). A
  GET is answered with the block its Block2 option asks for; a request
  without DTLS, OSCORE or auth token gets at most 8 times its size back,
  in Block2 blocks with ETag and Size2, and so do the notifications to an
  observer that registered so.

- **`zerodds-coap-bridged`: multicast CoAP** (RFC 7252 §8, §7.1, §11.3;
  `coap.multicast.*`). The daemon joins the all-CoAP-nodes groups or the
  configured ones, learns the destination of each datagram from
  `IP_PKTINFO`/`IPV6_RECVPKTINFO` and answers a Non-confirmable multicast
  request for an allowed resource by unicast at a random point of the
  leisure period; no Reset, no error, no empty response; without OSCORE
  only `.well-known/core` by default. `/.well-known/core` takes the query
  filters of RFC 6690 §4.1 (`zerodds_coap_bridge::core_link::filter_links`).

- **Case-sensitive IDL identifiers as a switch:
  `zerodds_build::Config::case_sensitive_identifiers` and `zerodds-idlc
  --case-sensitive`** (GitHub #66; `zerodds-idl-parse`
  `Dialect::case_sensitive`, `zerodds-idl-lower`, `zerodds-ast`
  `Ast::set_case_sensitive_identifiers`). With it two names of one scope
  that differ only in case both stand (`module shape` beside `struct
  Shape`, a member beside its aggregate or a type used in its scope, a
  parameter beside its type), and a keyword is its own spelling only, as
  `idlc -f case-sensitive` of Cyclone DDS reads a file. Off by default: OMG
  IDL 4.2 §7.2.3 and §7.2.4 have them collide. A name was always resolved
  by its exact spelling, and the TypeObject and the wire carry the IDL's
  spelling either way.
- **`FileLoader::identity`** (`zerodds-idl-parse`; GitHub #67, contributed
  by Matteo Stefanelli): what a loader takes two names of one source for.
  The default is the name itself; `zerodds_idl_compose::PathLoader` answers
  with the canonical path.

- **A Rust naming scheme after RFC 430: `zerodds_build::Config::rust_naming`,
  `zerodds-idlc --rust-naming` and `@rust_mapping`** (GitHub #61;
  `zerodds-lang-rules` `rust_names`, `zerodds-ast`
  `MappingLanguage::Rust`). `RustNaming::Rust` writes modules, fields and
  the locals of the codec in `snake_case`, types, enumerators and union
  branches in `UpperCamelCase`, constants and the bits of a bit mask in
  `SCREAMING_SNAKE_CASE`; an acronym is one word (`HTTPReading` is
  `HttpReading`), and with `strip_enum_prefix` the enumeration's name is cut
  first. `RustNaming::Idl`, the IDL names, stays the default, as in IDL4 to
  Java 1.0 and IDL4 to C# 1.0 §7.1.1. `@rust_mapping(apply_naming_convention
  = RUST_NAMING_CONVENTION | IDL_NAMING_CONVENTION)` sets the scheme for a
  module or for a type, constant, exception or interface. Two declarations
  of one scope that come out as one name stop the build. The TypeObject,
  member ids, content filters, type matching and the keys of
  `Config::rust_type` keep the IDL names. An interface's trait, its methods
  and parameters, the client, the dispatcher and the types DDS-RPC 1.0
  §7.5.1.1.4-7 composes (`Service_operation_In`) take the scheme as Rust
  items; their registered type names and TypeObjects stay DDS-RPC's
  (`zerodds-rpc-rust-e2e` `tests/rust_naming.rs`: the same octets for the
  Basic and the Enhanced Service Mapping). An interface and its base take
  one scheme. Tests:
  `github_61_both_naming_schemes_give_the_same_type_and_the_same_octets`
  (one IDL file compiled under both schemes into one crate, the renamed
  module under `deny(nonstandard_style)`: the same octets in XCDR1 and
  XCDR2, both byte orders, the same TypeIdentifier and TypeObject),
  `github_61_the_rust_naming_scheme_is_written_only_when_asked`,
  `github_61_rust_mapping_sets_the_scheme_per_module_and_declaration`,
  `github_61_two_names_that_are_one_under_the_rust_scheme_stop_the_build`,
  `rust_mapping_reaches_the_model_and_is_held_to_its_declaration`.

- **`zerodds_build::Config::strip_enum_prefix` and `zerodds-idlc
  --strip-enum-prefix`** (GitHub #61; `zerodds-lang-rules`
  `adapter::cst::RustEnumPrefixScope`, `enumerator_ident`). They cut each
  enumeration's name off its enumerators' Rust names: `MY_ENUM_A` of
  `MyEnum` is `A`, as prost does by default. The name matches without
  regard to case and underscores and ends at an `_` or a change from lower
  to upper case; it is cut only where a valid identifier is left (not
  empty, not starting with a digit), and two enumerators that come out as
  one name stop the build. Off by default. The declaration, a `@default`,
  a union's case label and the codec take the cut name; the TypeObject and
  a content filter keep the IDL's. Tests:
  `github_61_the_enum_prefix_is_cut_only_when_asked`,
  `github_61_two_enumerators_that_are_one_name_after_the_cut_stop_the_build`,
  `github_61_every_place_that_names_an_enumerator_takes_the_cut_name`.

- **The forms in which the implementations write XTypes TypeObjects, as
  options** (`zerodds-types` `from_ast::TypeObjectForm`, `zerodds-dcps`
  `DomainParticipant::set_minimal_type_flags_kept`). RTI Connext 7.7.0,
  CoreDX 6.15.3, Cyclone DDS 11.0.1 and HDDS 1.4.8 keep `IS_AUTOID_HASH` in
  the MINIMAL object and leave `AppliedBuiltinMemberAnnotations::hash_id` out
  of the COMPLETE one; the defaults stay Annex B's (projector #10338
  B11, B12). The OMG dds-xtypes client selects the vendors' form, the suite's
  answer, and its typeid cases `struct_hashid_1` and `_2` print the vendors'
  hashes (`--minimal-type-flags`, `--hash-id` give Annex B's). The client
  also sets the settings the suite needs where the runtime keeps the clause
  (an endpoint without PID 0x0074 as ALLOW_TYPE_COERCION, PL_CDR1 lengths of
  either convention, the empty ACKNACK), as `omg-shape-main` does, and
  prints the TypeObject V1 id of DDS-XTypes 1.1. Measured on the Linux test
  host: the seven cases ZeroDDS -> Cyclone and `primitives_struct_mutable`
  Cyclone -> ZeroDDS that were declared deviations pass; their rows left
  `tests/interop/omg/vendor-deviations.tsv`.

- **`PID_WRITER_GROUP_INFO` in 16 octets for Dust DDS participants**
  (`zerodds-rtps` `dialect::WriterGroupInfoWidth`, `VendorId::DUST`). A Dust
  0.17.0 reader reads the parameter as 16 octets (`GroupDigest = [Octet;
  16]`, dust-dds `dds/src/rtps_messages/types.rs`, read in
  `cache_change.rs`) and drops a DATA that carries the 4 octets of
  DDSI-RTPS 2.5 §9.3.2.5. `WriterGroupInfoWidth::Sixteen` writes the digest
  followed by 12 zero octets; the default stays the specification's form, and
  a ZeroDDS reader reads the first 4 octets of either. `shape_main` sets it
  for `VendorId::DUST` (0x0114). Measured on the Linux test host: OMG
  dds-rtps ZeroDDS -> Dust `Test_CoherentSets_6`, `_7`, `_8`, `_12`, `_16`,
  `_17`, `_18`, `_21` and `Test_OrderedAccess_6`, `_7`, `_8`, `_14`, `_15`,
  `_16` red before, 14 of 14 green after; the whole suite ZeroDDS -> Dust
  110 of 110, ZeroDDS -> Connext 110 of 110. Tests:
  `a_participant_set_to_sixteen_octets_gets_the_writer_set_widened`,
  `a_sixteen_octet_writer_group_info_is_read_by_its_first_four`.

- **`derive(DdsType)`: a `@final` or `@appendable` enumeration, and a
  discriminator value without a member as a unit variant** (GitHub #33;
  `zerodds-derive`, `zerodds-codec`, `zerodds-wire` `TypeDesc::
  enum_extensibility`; DDS-XTypes 1.3 §7.2.3 Table 12, IDL 4.2
  §7.4.1.4.4.4). A field-less enum takes `extensibility = "final"` or
  `"appendable"` and exports it; the TypeObject carries it, and Table 18
  assigns enumerations of one kind only. In a union, `#[dds(case = label)]
  V` is that discriminator value without a member: it goes out alone,
  reads back as `V` and declares no branch; the `no_member` variant beside
  it takes the values no variant names and refuses one a variant names.
  Tests: `issue_33_a_union_whose_discriminator_values_select_no_member`
  (in `xtypes_7_3_4_7_4_issue_33_a_derived_type_and_its_idl_are_one_type`:
  the reporter's `@final enum` and union, as unit variants and as
  `no_member`, give the TypeIdentifier, TypeObject, dependencies and the
  octets of all four encodings of the IDL route), and two tests in
  `crates/codec/tests/derive_union_generic_borrowed.rs`.
- **A loaned take, and a type whose fields borrow through a DataReader and
  a DataWriter** (GitHub #33; `zerodds-dcps` `DataReader::take_loan`,
  `return_loan_of`, `loan::Loan`, `WriteAs`, `DataWriter::write_as`,
  `DdsType::BORROWS`, `DdsType::key_material_from_body`; `zerodds-codec`
  `LoanExt::read_as`, `write`, `Borrowed`; `zerodds-derive`; DDS 1.4
  §2.2.2.5.3.5, §2.2.2.5.3.20). `take_loan` takes the samples out of the
  cache as the octets they arrived in, with their `SampleInfo`; from the
  first call on the reader admits by key members, so what it lends was not
  decoded. `return_loan_of(&mut loan)` refuses a loan of another reader and
  leaves a returned loan empty; a reader with a loan that was not returned
  or dropped is not deleted, alone or with its subscriber or participant
  (§2.2.2.5.2.6, §2.2.2.5.2.14). `read_as::<Lent<'_>>(i)` reads a derived
  type with a lifetime lent out of the received datagram; `zerodds_codec::write(&writer, &value)`
  writes one with borrows of any lifetime through the writer of its
  `'static` form, whose `decode` refuses. Test
  `issue_33_a_borrowing_type_is_written_and_read_lent_through_dcps`: the
  text and the octets read are inside the received body.
- **`derive(DdsType)`: an enum with data as an IDL union, generic types,
  borrowed fields** (GitHub #33, projector #5610, "Derive route",
  maintainer's decision of 2026-11-05). An enum whose variants carry data
  is a `union`: `#[dds(discriminator = "…")]` (an integer, `bool`, `char` or
  a derived field-less enum, default `i32`), `case` labels written or
  counted, `default`, `no_member` for a discriminator no case takes, branch
  `id`/`hashid`/`name`/`bound`, every extensibility; a case with several
  labels and the `default:` case are `V(D, T)` and go out under the
  discriminator they were read with. The codec API types a union too:
  `serialize_union::<T>()` and `branch::<B1>(&d, &value)` with a type-level
  index, so a value of another branch type does not compile. A generic type
  is one IDL type per instantiation, its name a template (`Pair_{T}`,
  `Pair<u32>` → `Pair_unsigned_long`), each with its own `TypeObject` and
  `TypeIdentifier`; `const` parameters too. A field may be `&'a str`,
  `&'a [u8]`, `Cow<'a, str>` or `Cow<'a, [u8]>`, which `zerodds_codec::
  decode` lends out of the received bytes; such a type has no
  `zerodds_dcps::DdsType` impl, because the loaned take of
  projector #5608 is not built. `DdsMember` no longer
  reads: `DdsMemberRead<'de>` does, and the derive builds a member's default
  from its fields. Tests: `crates/zerodds-build/tests/dds_type.rs::
  xtypes_7_3_4_7_4_issue_33_a_derived_type_and_its_idl_are_one_type` (now
  also unions as roots, members, in a sequence and as a key, `@mutable`
  framing, an enumeration discriminator, no member, `Pair<i32>`,
  `Pair<Inner>`, `Grid<3>`, a borrowed struct; all four encodings against
  the generated codec), `xtypes_7_4_issue_33_a_c_peer_reads_a_derived_union_
  and_generic_type`, `issue_33_a_hand_written_union_codec_of_another_branch_
  type_does_not_compile` (integration-codegen-build);
  `crates/codec/tests/derive_union_generic_borrowed.rs`. Example:
  `examples/rust-derive/` with a union, a generic pair and a borrowed view.

- **A union keyed by its discriminator** (DDS-XTypes 1.3 §7.2.2.4.4.4.8,
  `switch (@key D)`): `#[dds(key)]` on a derived union, and `zerodds-build`
  carries the annotation (`KeyOnUnionDiscriminator::Carried`, before
  `Refused`). The union is a keyed topic type whose key holder is the
  discriminator alone (§7.6.8 step 1); as a key member of a struct only
  its discriminator is part of that key, and a union without a key
  discriminator is whole and `@final` there. Tests:
  `crates/zerodds-build/tests/dds_type.rs::xtypes_7_6_8_a_nested_key_member_is_its_own_final_key_holder`
  (octets worked by hand from §7.6.8), `…::xtypes_7_3_4_7_4_issue_33_a_derived_type_and_its_idl_are_one_type`
  (`a_union_keyed_by_its_discriminator`),
  `crates/codec/tests/derive_union_generic_borrowed.rs::xtypes_7_6_8_the_key_holder_of_a_union_keyed_by_its_discriminator`.
- **Content filters reach union members** (DDS-XTypes 1.4 Beta 1
  §7.6.7.1, DDSXTY14-1): a branch by its member's name, the discriminator
  as `#discriminator`; an expression that names a branch the
  discriminator does not select is `false` as a whole
  (`RowAccess::unselected`, `DdsType::field_unselected`). For
  `derive(DdsType)`, the types `zerodds-build` generates and samples with
  a run-time type. An enumerated member compares with its enumerator's
  name in the types `zerodds-build` generates and in `derive(DdsType)`
  (DDS 1.4 Annex B.2 ENUMERATEDVALUE); before, it had no filter value.
  Tests: `crates/sql-filter/src/evaluator.rs::tests::xtypes_1_4_7_6_7_1_a_member_the_discriminator_does_not_select_makes_the_filter_false`,
  `crates/dcps/src/serialized_type.rs::tests::xtypes_1_4_7_6_7_1_a_dynamic_union_branch_the_discriminator_does_not_select`,
  `crates/codec/tests/derive_union_generic_borrowed.rs::xtypes_1_4_7_6_7_1_a_filter_reads_the_selected_branch_and_the_discriminator`,
  `crates/zerodds-build/tests/dds_type.rs::xtypes_7_3_4_7_4_issue_33_a_derived_type_and_its_idl_are_one_type`
  (`a_filter_reads_union_branches_and_the_discriminator`).

- **`long double` constant expressions are evaluated in IEEE binary128**
  (`zerodds-float128`: the `core::ops` operators `+`, `-`, `*` and `/`,
  each rounded once to nearest, ties to even; `zerodds-ast`
  evaluates a `long double` constant, and a `double` or `float` one with
  a `long double` operand, in them, IDL 4.2 §7.4.1.4.2). Before, such an
  expression was refused with `EvalError::LongDouble`. A sub-expression
  beyond the range of binary128, and a floating literal that does not
  fit the type of the constant it is the value of, is
  `EvalError::Overflow`. The four operations give the bits GCC's
  `__float128` gives for 6072 operand pairs (oracle
  `crates/float128/tests/oracle/quad_ops.c`, test
  `crates/float128/tests/gcc_binary128_ops.rs`).
- **`#include <orb.idl>` and `#include <TypeCode.idl>` bring the CORBA
  module** (OMG IDL 4.2 §7.4.6.4.7): the IDL of the CORBA module as the
  OMG publishes it with CORBA 3.3 is built into the preprocessor
  (`crates/idl-parse/src/preprocess/corba/`, two transcription changes
  named in its README) and is read when the caller's loader has no file
  of that name. Test:
  `crates/idl-compose/tests/corba_module.rs`.
- **`zerodds-corba-rust`: a `custom valuetype` is marshaled by the
  application** (OMG IDL 4.2 §7.4.7.4.4, CORBA 3.3 part 1 §9.5.1). The
  generated code declares `<Name>CustomMarshal` with `marshal` and
  `unmarshal`; the generated `ValueMarshal` and the registered factory
  call it. Test:
  `crates/corba-rust/tests/compile_check.rs::idl_7_4_7_4_4_a_custom_valuetype_is_marshaled_by_the_application`.

- **The IDL front end checks the scoping, inheritance, component-model
  and profile rules of OMG IDL 4.2** (`crates/idl-lower`,
  `crates/idl-parse/src/building_block.rs`). Names resolve as §7.5
  gives it: a name used in a scope is introduced there and may not be
  declared again in it (§7.5.2), an inherited name is found through the
  bases and an ambiguous one is reported with every candidate (§7.5.1).
  Refused now, with the clause in the message: a base interface named
  twice, an abstract interface with a concrete base, an inherited
  operation or attribute redefined (§7.4.3.4.3.2.1); the value
  inheritance combinations of §7.4.7.4.3 and Table 7-19, `truncatable`
  on a custom value type (§7.4.7.4.5); a constant outside the range of
  its type (Table 7-26); a bit position taken twice (§7.4.13.4.3.3);
  `@range` with max below min and a `@default` or `@range` value that
  does not fit the element (§8.3.3); a `oneway` operation with a result,
  an `out` parameter or a `raises` clause (§7.4.6.4.5, §8.3.6.2); a
  native parameter in a remote interface (§7.4.6.4.4; the setting
  `native_in_remote_interfaces: Admitted` keeps the TAO and JacORB
  reading); a malformed `context` string (§7.4.6.4.6); `#pragma ID` or
  `#pragma prefix` disagreeing with `typeid` or `typeprefix`
  (§7.4.6.4.1.3); a `\u` escape in a narrow literal (§7.2.6.2.2); an
  operation named like its interface (§7.5.2); facets, receptacles,
  homes, port types and connectors that do not name what §7.4.8 to
  §7.4.11 require. `@oneway(FALSE)` and `@ami(FALSE)` are honoured.
  IDL that the front end accepted before can be refused by these rules.
  `zerodds-idlc --idl-profile <P>` reports every construct outside one
  of the seven profiles of clause 9 (`IDL0023`). Tests:
  `crates/idl-lower/tests/idl_4_2_rules.rs`,
  `crates/idl-parse/tests/building_blocks.rs`,
  `tools/idlc/tests/idl_4_2_gaps.rs` (every probe of the gap scan
  against the specification's answer).

- **`zerodds-codec` and `zerodds-derive`: a DDS topic type defined in Rust**
  (GitHub #33, projector #5610, "Derive route" and "Codec API").
  `#[derive(DdsType)]` on a struct with named fields writes the type's
  description (`zerodds_wire::codec::DdsTypeInfo`: the members' Rust types
  as a type list, the declaration as a constant), its codec
  (`DdsSerialize`, `DdsDeserialize<'de>`), its `DdsMember` impl and the
  `zerodds_dcps::DdsType` impl, and `T::idl()` exports the IDL for C, C++
  and other vendors. Attributes after the IDL annotations: `name`,
  `extensibility`, `autoid`, `nested`, `codec = "manual"` on the struct;
  `key`, `id`, `hashid`, `bound`, `name`, `optional`, `with` on a field;
  `name`, `bit_bound` on a field-less enum and `name`, `value` on a
  variant. `#[derive(WireRepr)]` with `#[wire(idl = "string")]` reads
  through `FromStr` and writes through `Display`, with an IDL
  primitive through `TryFrom`/`Into`; such a type works as a member and as
  the target of `rust_type`. The description becomes IDL and goes through
  `zerodds-idl-compose`, `zerodds-types` and `zerodds-ast-layout` as a
  `.idl` file does; the plans drive the serializer of `zerodds-wire`, one
  per encapsulation. A hand-written codec is checked at compile time:
  `serialize_struct::<T>()` is typed by `T::Members`, `member` takes the
  head's type and `end` exists only on the empty list; `@mutable` decoding
  fills one typed slot per member id. `core::time::Duration` is
  `DDS::Duration_t`, `std::time::SystemTime` (feature `std` of
  `zerodds-wire`) `DDS::Time_t`. Tests:
  `crates/zerodds-build/tests/dds_type.rs::xtypes_7_3_4_7_4_issue_33_a_derived_type_and_its_idl_are_one_type`
  (integration-codegen-build: per construct the same `TypeIdentifier`,
  `TypeObject`, dependencies, octets in all four encodings and key holder
  as the type generated from the equivalent IDL),
  `xtypes_7_4_issue_33_a_c_peer_reads_what_a_derived_type_wrote`, the two
  `issue_33_a_hand_written_codec_*_does_not_compile`;
  `crates/codec/tests/derive_behaviour.rs` and the contract targets of
  `zerodds-codec`. Example: `examples/rust-derive/`, both routes and a C
  peer generated by `zerodds-idlc` from the exported IDL. Not in this
  version: data-carrying enums, generic types, borrowed fields.
- **The annotations of the IDL4 language mappings reach the model**:
  `@java_mapping` (IDL4 to Java 1.0 §8.1), `@csharp_mapping` (IDL4 to
  C# 1.0 §8.1) and `@cpp_mapping` (IDL4 to C++ 1.0 §8.1) are built-in
  annotations, checked against the declaration their clause gives —
  an unknown parameter, an enumerator the enumeration does not have, a
  value of the wrong kind and the positional form are `IDL0007` — and
  held as `Facets::mappings` (`zerodds_ast::MappingSetting`). The
  snapshot carries them (`SNAPSHOT_VERSION` 5; a version-4 snapshot is
  refused as before for an unknown version). Test:
  `crates/idl-lower/tests/mapping_annotations.rs`.
- **An attribute in a value type body is an attribute of the value type**
  (OMG IDL 4.2 §7.4.5.3, rule (105)). It was refused with
  `Unsupported`; `AttributeNode::parent` is now an `AnyId`, and
  `zerodds-corba-rust` declares its getter and, unless it is `readonly`,
  its setter on the value type's trait. Tests:
  `crates/idl-lower/tests/dialects.rs::idl_7_4_5_3_an_attribute_in_a_value_type_body_is_an_attribute_of_it`,
  `crates/corba-rust/tests/compile_check.rs::idl_7_4_5_3_a_value_types_attributes_are_methods_of_its_trait`.
- **An annotation prefixing the type of a typedef annotates the typedef**
  (OMG IDL 4.2 §7.4.15.4.2): `typedef @max(100) long Length;`, the
  form IDL4 to Java 1.0 §7.2.4.6 uses, was a parse error; the annotation
  now annotates each declared alias. Test:
  `crates/idl-lower/tests/idl_4_2_rules.rs::idl_7_4_15_4_2_an_annotation_prefixing_a_typedefs_type_annotates_the_typedef`.
- **`zerodds-ccm` maps extended ports and connectors** (OMG IDL 4.2
  §7.4.11, DDS4CCM 1.1 §7.2): `expand_extended_ports` turns a `port` into
  the basic ports of its port type, named `<port>_<port feature>`, with
  `mirrorport` swapping provides and uses, nested ports expanded and the
  port type's attributes declared on the component;
  `transform_connector` maps a connector through its ports as a
  component. A multiple receptacle declares `<name>Connection` and
  `<name>Connections` in the component's scope (CCM 4.0 §6.5.1), and
  the `<home>Explicit`, `<home>Implicit` and `<event type>Consumer`
  references name the scope of the declaration they derive from; they
  named the root scope, which only reached them when the component was
  declared there. A port's `<event type>Consumer` is the object reference
  to the consumer interface the event type's transform declared, and that
  interface is declared once. The operations and attributes of a home
  body move to `<home>Explicit` (CCM 4.0 §6.7.2): a `factory` returns the
  managed component and raises `Components::CreateFailure` besides its own
  exceptions, a `finder` raises `Components::FinderFailure`; they stayed
  on the equivalent interface, a `factory` returning nothing. The front end
  marks the two (`CorbaFacet::home_operation`, in the snapshot), and
  `Ast::set_return_type`, `Ast::move_operation` and
  `Ast::move_attribute` make the move. Tests:
  `crates/ccm/tests/equivalent_idl.rs`.
- **A template module's `const` formal parameter has its type** (OMG IDL
  4.2 §7.4.12.4.2): the binding of `const long Capacity` in an instance
  was a constant without a type, which no resolve pass could resolve; it
  has the formal's `<const_type>` now, and the instance records its actual
  arguments (`CorbaFacet::template_args`), so a mapping can tell the
  binding from a declaration of the instance. Test:
  `crates/idl-lower/tests/dialects.rs::idl_7_4_12_4_2_a_const_formal_has_its_type_and_is_an_actual_argument`.
- **`zerodds-idlc generate --lang java --java-mapping idl4`: the IDL4 to
  Java Language Mapping 1.0** (`crates/lang-rules/src/emit/idl4_java/`).
  A package per module and a file per class; structures with private
  fields, accessors, modifiers and the default and all-values
  constructors; unions with `__discriminator`; Java enums with
  `valueOf(int)`; bit sets, bit masks (`<Name>Flags` and
  `java.util.BitSet`), maps (`java.util.Map`), the sequence classes of
  Table 7.4 and `org.omg.type.Holder<E>` (`runtime/java/.../org/omg/type`);
  interfaces with `throws`, value types as `<Name>Abstract` and `<Name>`,
  user annotations as annotation types; the IDL and Java naming schemes
  (`--java-naming`) and `@java_mapping`; components, homes, ports,
  connectors and template module instances through their intermediate IDL
  (`crates/lang-rules/src/emit/intermediate_idl.rs`); the CORBA platform of
  Annex A (`--java-platform corba`) with `org.omg.CORBA.UserException`,
  `TypeCode`, `Object` and `Any` in `runtime/java/corba/org/omg/CORBA` and
  `--java-corba-module` for the Java of the CORBA module, whose pseudo IDL
  is transcribed in `runtime/corba/CORBA_PIDL.idl`. The default of `--lang
  java` stays the DDS-Java-PSM binding. Tests:
  `crates/lang-rules/tests/java_idl4_mapping.rs`,
  `java_idl4_corba.rs`, `java_idl4_components.rs` (each compiled with
  `javac --release 8 -Xlint:all -Werror` and run).
- **`zerodds-idlc generate --lang csharp --csharp-mapping idl4`: the IDL4
  to C# Language Mapping 1.0** (`crates/lang-rules/src/emit/idl4_csharp/`).
  A namespace per module; constants as static classes or a `Constants`
  container; structures as classes (or, with `@csharp_mapping(struct_type =
  "struct")`, structs) with properties, the default, copy and all-values
  constructors and `IEquatable<T>`; unions with `Discriminator`; enums
  with the underlying type of `@bit_bound`; `I<Name>` interfaces with
  `ref` and `out`, `I<Name>Operations` and a class for embedded
  declarations (§7.5); exceptions on `System.Exception`; value types as
  abstract classes with `[Omg.Types.Factory]`; bit sets as structs; bit
  masks as `[Flags]` enums and `BitArray`; maps as `IDictionary`;
  `@optional`, `@key`, `@unit`, `@range` and `@external` as Tables 7.5 to
  7.8 say; user annotations as attribute classes; the IDL and .NET naming
  schemes (`--csharp-naming`); components through their intermediate IDL;
  the CORBA platform (`--csharp-platform corba`, `--csharp-corba-module`)
  with `Corba.UserException`, `TypeCode`, `IObject`, `Object` and `Any`
  (`crates/idl-csharp/runtime/Corba.cs`). `Omg.Types`
  (`crates/idl-csharp/runtime/Omg.Types.cs`) carries `ISequence<T>` with
  the methods of §7.2.4.2.1, its bounded and unbounded implementations, a
  bounded dictionary, `Any` and the attributes. The default of `--lang
  csharp` stays the XCDR2 binding. Tests:
  `crates/lang-rules/tests/csharp_idl4_mapping.rs`, `csharp_idl4_corba.rs`
  (each compiled with Roslyn, `-warnaserror+`, and run).
- **A snapshot's modules are children of their parents again after
  loading**: `Ast::from_snapshot` left `ModuleNode::children` empty, so a
  walk down from the root found no nested module. Test:
  `crates/ast/tests/snapshot_sections.rs::a_loaded_module_is_a_child_of_its_parent`.

- **`zerodds_build::Config::rust_type` and `rust_type_with`: an IDL
  typedef, struct member or union branch held as a Rust type of one's
  own** (GitHub #33, projector #5610). `rust_type("app::Dtg",
  "crate::Dtg")` makes every use of the typedef — a member, a sequence,
  array or map element, a union branch, `@optional`, `@external` — hold
  the Rust type; `rust_type("app::Track.id", "core::num::NonZeroU32")`
  does it for one member, ahead of a typedef mapping. The generated codec
  writes the IDL value through `zerodds_wire::WireRepr::to_wire` and reads
  it — a `string` lent out of the sample — through `from_wire`; a value
  the Rust type refuses rejects the sample with that reason. The
  `TypeObject`, the `TypeIdentifier`, assignability and the key hash stay
  the IDL's. `rust_type_with` goes through an adapter
  (`zerodds_wire::DisplayFromStr` for `Display + FromStr` types). A path
  that names no typedef, member or branch of the compiled units, an IDL
  type no Rust type can stand for (a collection, `wstring`, `wchar`,
  `long double`) and a Rust type that is no type path fail the build
  (`Error::RustType`); a Rust type of another IDL type fails to compile
  at `zerodds_wire::repr::idl_type_is`, which the generated file states
  per mapping. A type whose member refuses its IDL default (`NonZeroU32`
  and the default zero) has no `impl Default`, and a sample without that
  member — an older `@appendable` writer, a key-only sample — is rejected.
  `field_value` compares the IDL value. Tests:
  `crates/zerodds-build/tests/rust_type.rs` (the refused paths; the
  `TypeObject`s and `TypeIdentifier`s of a mapped unit equal the IDL's),
  `crates/zerodds-build/tests/dds_type.rs::xtypes_7_4_issue_33_*` and
  `issue_33_a_rust_type_of_another_idl_type_fails_the_build`
  (integration-codegen-build: the octets equal the unmapped types' in all
  four encodings, rejected samples, the key hash over the IDL value,
  Table 19 defaults, and a C peer generated from the same IDL reading the
  samples). Example: `examples/rust-type/`.

- **`zerodds_wire::WireRepr`: a Rust type that stands for an IDL primitive
  or `string`** (GitHub #33, projector #5610). `type Idl` names the
  IDL type (`str`, `u32`, …); `to_wire` writes through an `IdlOut` for
  exactly that type and returns the `Written` only an `IdlOut` makes;
  `from_wire` reads `&Self::Idl`, a `string` lent out of the received
  sample. `IdlOut::display` formats a `Display` value straight into the
  sample's buffer and patches the length in afterwards, with the bound
  and NUL checks on the written text; `Reader::read_str` and
  `Reader::fit_str` read and narrow a `string` without allocating
  (`read_string` is `read_str` copied). Impls for `core::num::NonZero*`,
  `String`, `Cow<'_, str>` and the primitives; `WireReprWith` with the
  `DisplayFromStr` adapter for `Display + FromStr` types;
  `WireError::invalid_value` for a refusal. Tests:
  `crates/wire/tests/repr.rs` (the octets of XTypes 1.3 §7.4.1.1.2 for a
  displayed string, the refusals that leave the buffer as it was, the
  lent text, a zero refused for `NonZeroU32`, `DisplayFromStr`).

- **The vendor dialects bring `xtypes.key_must_understand: implied`.**
  `wire.rtps_dialect` or `wire.codec_dialect` set to `cyclone`, `fastdds`
  or `opendds` selects `implied` when `xtypes.key_must_understand` is not
  set; the setting, where given, wins. Measured besides Cyclone `master`:
  the Fast DDS 3.6.1 and OpenDDS 3.35 readers of `tools/dispose-reader`
  without `@must_understand` announce the key member without
  IS_MUST_UNDERSTAND and no PID 0x0074, and a ZeroDDS writer refused both
  with the default and matched both with `implied`. The readers of Connext
  7.7.0, CoreDX 6.15.3, Dust 0.16.1, HDDS 1.4.9 and InterCOM 4.3.1 announce
  PID 0x0074 and match with the default.

- **`xtypes.key_must_understand`** (`flagged`, the default, or `implied`;
  environment `ZERODDS_KEY_MUST_UNDERSTAND`). A Cyclone DDS reader built
  with its type library announces a `TypeObject` whose key member lacks
  `IS_MUST_UNDERSTAND` (the `idlc` of 11.0.1 and of `master`) and no
  TypeConsistencyEnforcement; DDS-XTypes 1.3 §7.6.3.4.1 holds it to
  DISALLOW_TYPE_COERCION, the minimal identifiers differ in that bit
  (1.4 Beta 1 §7.3.3.4), and a ZeroDDS writer does not match it. The
  default keeps the clause; `implied` compares with `IS_KEY` implying the
  bit. The dds-rtps `shape_main` of Cyclone `master` in the ci-omg image
  is built with Cyclone's type library again, and the weekly group
  `rtps-cyclone-master` runs with `implied` (`rtps-vendor-1`: 15 of 15
  cases with ZeroDDS publishing red without the setting, passed with it).

- **The IDL 4.2 gap scan is a gate.** `tools/idl-4.2-gap-scan/scan.sh` ran
  in no CI job, and its record had drifted from `main` by 58 cells. It runs
  now in the push lane as `merge-idl-gap-scan` for a change to
  `zerodds-idlc`, a package it depends on directly or the scan's own files
  (`ci/merge_lane.py`, `gap_scan`), and weekly as `idl-gap-scan`
  (`ci/weekly-checks.yml`). The direction of a changed cell is judged
  against the probe's `expect` column (OMG IDL 4.2), not against the
  record; each changed cell prints the subcommand's first lines; the
  probes run in parallel (7 s on the CI runner, job 230868).

- **`integration-dds-chat`**: every port of the dds-chat tutorial reads
  the ten fixtures of `shared/fixtures/` to their values and writes them
  back to their octets (C++ three, Python two, TypeScript three, Java two,
  C# two, Rust: the tutorial crate and the `no_std` codec; the five bridges
  carry a fixture; `tests/integration/dds_chat.sh`, weekly).
  `vendor-live-dcps` serializes the same samples with Cyclone DDS's Python
  binding (`fixtures.py --cyclone`).

- **The Java PSM, the WASM build and the Flutter binding exchange samples
  with a Rust process** (zerodds-ffi-loader-1.0 §5): a
  DataReader of the Java PSM on its RTPS path (job `integration-java-psm`),
  the DCPS client of `zerodds-ts-wasm` through the daemon
  `zerodds-ws-bridged` with the crate's WebAssembly codec decoding every
  body, in Node without a browser (job `integration-ts-wasm`), and a Dart
  subscriber over the dart:ffi loader of the dds-chat tutorial (job
  `integration-flutter`) each take the 16 samples of a Rust publisher in
  another process, held to the bodies DDS-XTypes 1.3 §7.4.3.5 gives.

- **HDDS in the speed pillar**: the row `hdds` of `tests/perf/speed/speed.py`,
  a Rust app over the HDDS API (`tests/perf/dds-roundtrip-bench/hdds`, HDDS
  v1.1.5 and hddsgen 1.2.0 from git.hdds.io, the type generated from
  `roundtrip.idl`), built by `build.sh` and measured by `speed-vendors-4`
  in the setup of every other vendor (UDPv4, the same sizes and QoS,
  rate at the reader, loss, latency quantiles). Its values are in
  `tests/perf/baseline/speed.json` under the label `vendors`.

- **Dust DDS in the speed pillar**: the row `dust` of
  `tests/perf/speed/speed.py`, a Rust app over the dust_dds API
  (`tests/perf/dds-roundtrip-bench/dust`, dust_dds and dust_dds_gen 0.16.0
  from crates.io, the type generated from `roundtrip.idl`), built by
  `build.sh` and measured by `speed-vendors-5` in the same run as HDDS. Dust
  DDS 0.16.0 has RTPS over UDPv4 only; its app refuses
  `ZERODDS_BENCH_TRANSPORT=SHM`. Under KEEP_ALL its writer keeps every
  sample, so a write after `max_samples` writes returns `OutOfResources`
  (measured on the Linux test host, `max_samples` 1000: 1000 written, every
  later write refused, RELIABLE and BEST_EFFORT); the app's header says so.

- **Cyclone DDS `master` beside its release in the interop pillar** (GitHub
  #60). The ci-omg image builds Cyclone at `CYCLONEDDS_MASTER_COMMIT`
  (`ci/Dockerfile.omg`, stage `cyclone-master`) and the dds-rtps and
  dds-xtypes clients of the pinned harnesses against it,
  statically (`ci/build-cyclone-suite-clients.sh`); the weekly groups
  `rtps-cyclone-master` (`rtps-vendor-1`) and `xtypes-cyclone-master`
  (`xtypes-master-1`, 99 cases of the union, try-construct, extensibility,
  struct, widening and enumeration families) run against them. Against
  the release column, measured on the Linux test host: every case run
  against both gave the same verdict (dds-xtypes 328 per direction,
  dds-rtps 68 and 70), master fails the same cases against itself, and the
  seven declared deviations stay. The released
  `eclipse_cyclone-11.0.1` executables are master builds of mid-2026, not
  the tag (projector #5602, "Interop").

- **The weekly run without the duplicate dds-xtypes group**: `xtypes-cyclone-master`
  runs on a release candidate and when the Cyclone `master` pin moves
  (release playbook, "Vendor pins", step 3), not every week: in pipelines
  9097, 9170 and 9186 its 99 cases gave the results of the same cases
  against 11.0.1 (4.0 minutes of the CI runner host in 9186). `rtps-cyclone-master`
  stays weekly; it is the one group that runs
  `xtypes.key_must_understand: implied` against a live peer.

- **JacORB and its Java 8 JDK in the integration hosts' tool cache**
  (`tests/integration/provision.sh`): `integration-bridges-vendor-corba`
  downloaded both in every job, and the download of JacORB 3.9 stalled
  until the job's 5 minutes ran out (pipeline 9186, job 231150, 296.6 s
  provisioning; projector #5555). A download that stays below 1 KiB/s for
  30 s is retried, and each download prints its duration.

- **The speed pillar measures ZeroDDS against HDDS of the same run** (`tests/perf/speed/speed.py`): the row `zerodds-hdds-timing` runs ZeroDDS with the reliability timing HDDS 1.1.5 uses (its reader answers a HEARTBEAT at once and at most every 10 ms, its writer a NACK at once), the job `speed-zerodds-hdds-timing` measures it next to HDDS, and the report lists every ZeroDDS row against HDDS cell by cell (the targets of projector #5594 D3: equal or better). ZeroDDS' defaults stay the specification's.

- **One weekly run of the core crates' tests**: the coverage jobs of
  `zerodds-wire`, `-types`, `-rtps`, `-discovery`, `-transport-udp` and
  `-dcps` decide the week's result for these packages (a failing test fails
  the run, 60 s per test under instrumentation), and the weekly crate tier
  leaves out their default-feature jobs, which ran the same tests a second
  time (294 s in pipelines 9186 and 9187; maintainer's decision,
  2026-11-04). Feature runs stay in the crate tier; the merge lane is
  unchanged.

- **ci-interop on the pinned toolchain**: the image of the vendor jobs is
  rebuilt on ci-rust with rustc 1.97.1 (pipeline 9198); built on 1.88, every
  `vendor-live` job downloaded the toolchain of `rust-toolchain.toml` first,
  6.0 minutes of the CI runner host in the weekly run 9186. `.vendor-live` and the byte
  gate take the new digest.

- **Vendor pins and when they move** (projector #5616,
  "Vendor pins"): every vendor version is pinned in one place per artifact
  and moves before a release candidate run (Cyclone `master`), on a new
  release of the vendor, or by hand for a fix, with the result of every
  case recorded against the pin before (`tests/interop/omg/compare_runs.py`).
  The weekly job `omg-vendor-pins` (`ci/vendor_pins.py`) prints how far
  each pin lies behind its vendor and turns nothing red.

- **Tests without a CI job have one.** The Flutter app of the dds-chat
  tutorial: the weekly job `integration-flutter`
  (`tests/integration/flutter_chat.sh`, the Flutter SDK from
  `tests/integration/provision.sh flutter`, JUnit from
  `ci/flutter_junit.py`) runs its dart:ffi loader between two Dart processes
  on a leased domain and its codec against octets spelled out from DDS-XTypes
  1.3. The TypeLookup service and the non-assignable type pairs against
  Cyclone DDS: `crates/dcps/tests/cyclone_live_type_lookup.rs` in
  `vendor-live-dcps` (a type with a member appended fetched and assignable in
  both directions, `label` as a string and a `@final` writer under XCDR1 and
  XCDR2 refused with INCONSISTENT_TOPIC). The cross-ORB cells of the former
  `competitors/run_interop.sh` of `zerodds-corba-interop` as tests against
  omniORB and JacORB (`integration-bridges-vendor-corba`) and TAO
  (`vendor-live-corba-tao`), built by `competitors/build_peers.sh`, with the
  AMI client against omniORB, JacORB's OTS context and the Features and
  Shapes operations against omniORB's stubs and skeletons.
  `website/_tools/gen_navmap.py --check` runs in `merge-docs` for a change
  under `website/` or `man/man1/`; without the zerodds-examples checkout it
  reads `website/_data/navmap-examples.json`, which it holds to the checkout
  where one exists.

- **The bindings over `libzerodds` exchange samples with a Rust process**
  (zerodds-ffi-loader-1.0 §5 and §8.3). A subscriber in C,
  C++, Python (the ctypes loader), TypeScript (the koffi binding) and C#
  (`DllImport`), each in a process of its own, takes the 16 samples of a Rust
  publisher in another process on a leased domain and prints their bodies;
  `tests/integration/tests/bindings_ffi.rs` compares them with the XCDR2
  bodies DDS-XTypes 1.3 §7.4.3.5 gives, stated before the run: count,
  content, order. New weekly job `integration-bindings-ffi`
  (`tests/integration/ffi_peers.sh` builds the subscribers).

- **reliable-endpoint-1.0 §5 point 4 for Ada, Ada 83, native Ada, Kotlin,
  Node and Rust**: `reliable_5_4_<lang>_the_producer_enqueue_costs_less_than_the_inline_send`
  runs each SDK's bench mode and checks that the decoupled enqueue is below
  the inline send. Ada 83 has a decoupled writer now
  (`endpoints/ada-83/src/zerodds_ada83_async_writer`, an Ada 83 task
  draining the SPSC ring `zerodds_ada83_ring`).

- **The five runtime operations no corpus case reaches are checked in all 20
  runtimes**: `write_pid_extended` against Cyclone DDS's
  recording of `annotation-autoid-sequential`, `write_union_overlay` against
  Cyclone DDS 11.0.1's union storage, `reader_clear_discard`, and
  `reader_save`/`reader_restore` over the counting pass of a delimited map.
  `crates/lang-rules/tests/codec_backend_prerequisites.rs` generates four
  declarations that reach the five in every column and holds every runtime
  to publishing them.

- **`ci/coverage_results.py`: every test the coverage documents cite,
  against its result in CI.** It reads the job logs and JUnit reports of the
  pipelines of `main` from the GitLab API (nextest's and libtest's status
  lines, CTest, the steps of `ci/run_integration.py`, the summary of
  `tools/endpoints-gate`, node's test runner) and reports per document the
  items whose cited tests are green, red or skipped, or ran in no job of the
  new suite; `--test-run` prints a document's Test-Lauf block. The 15
  coverage documents without a Test-Lauf line have it now, and `merge-docs`
  declares no finding (projector #5534). A pipeline started by hand with
  `MERGE_PACKAGES="<package> ..."` runs the crate tier of the named packages
  (`ci/merge_lane.py`): 45 packages whose crate tier had run in no pipeline
  since the merge lane began ran in pipeline 8996, all 45 crate-tier jobs
  green. `ts-node-test` runs `runtime/typescript/run-tests.sh`, which no job
  ran and `dds-ts-1.0.md` cites.

- **The C#, Java and Kotlin column tests of `zerodds-wire-probe` read and
  write the octets of `tests/interop-corpus/expected-bytes.tsv`**. They held the columns against the Rust column's recordings, and the
  Java round trip read back only what the Java column wrote. Now
  `csharp_column_gate` and `java_column_gate` run the probe under the
  dialect of the table's row and compare with its octets, `java_reads_the_table`
  (the round trip before) and `kotlin_bounded_collections` read a vendor's
  octets back to the case's sample; one test per case. They need `dotnet`, a
  JDK or `kotlinc` and run in the codegen jobs of their language
  (`ci/integration_scenarios.py`, `CODEGEN`), not in the crate tier, where
  they said SKIPPED. On the Linux test host: Java 1.4 to 7.5 s, Kotlin 17.8 s
  per test. `primitive-longdouble` has no row in the table and left both
  write checks.

- **`integration-ts-wasm`: the JavaScript tests of `zerodds-ts-wasm` in
  CI.** `tests/integration/ts_wasm.sh` builds the crate for
  `wasm32-unknown-unknown`, generates the glue for Node and the web with the
  wasm-bindgen CLI (the version of `Cargo.lock`; target and CLI from
  `tests/integration/provision.sh wasm`, the archive pinned by its sha256)
  and runs `npm test`: the codec through the binding and the
  DCPS-over-WebSocket facade of DDS-TS Annex C, 7 tests in 14.4 s
  (pipeline 8879). Weekly and on a change to the crate. The glue for Node
  is CommonJS and gets a `package.json` that says so, as wasm-pack writes
  it; under the crate's `"type": "module"` Node read it as an ES module
  without exports.

- **The C and the Python column hold their octets against
  `tests/interop-corpus/expected-bytes.tsv`** (decision 3 of
  projector #5601).
  `tools/wireprobe/wireprobe-zerodds-{c,python}-gen/tests/expected_bytes.rs`
  run each column's matrix driver per configuration (new option
  `--encoding`) and hold the payloads to the vendors' octets and the
  column's read of them to the case's sample, through
  `zerodds_wire_probe::expected`; one test per configuration, 2 to 8 s each.
  `crates/wire-probe/tests/three_column_gate.rs`, which compared the three
  columns with each other in no tier, goes with its record;
  `tools/wireprobe/three-column-gate` only writes the two columns for
  `tools/interop-results`. Found and fixed: the Python generator lowered
  the IDL without the dialect's answer on a declaration named like its
  enclosing scope, and the C driver read the C column's octets back
  against a model lowered the same way, so `resolve-module-named-as-type`
  was refused under Fast DDS, RTI and the ROS middlewares, which write it.

- **The tiers of the Java PSM, the C# binding and the Gradle plugin
  (projector #5601, "Crate tier" point 3).** A change to
  `crates/java-omgdds` (or to the Java sources its POM compiles in) runs
  `merge-java-omgdds`, the JUnit tests under Maven; a change to `crates/cs`
  or `zerodds-c-api` runs `merge-cs`, the C# binding's xUnit tests against
  `libzerodds`; a change to `build-integration/java-gradle` runs
  `merge-java-gradle`, which builds the Gradle plugin and runs its sample.
  `ci/foreign_tests.py` lists the tests a Maven or `dotnet` step runs by
  name, `ci/run_integration.py` holds the Surefire reports and the TRX log
  to that list, and `ci/cutover_gate.py` counts them as run. Weekly:
  `integration-java-psm` (the round trip of `GrpcBridgeClientTest` against
  the gRPC bridge daemon, a declared skip before),
  `integration-java-typelookup` and `integration-java-gradle`.
  The cutover list of the three is empty; `endpoints-java-async` and
  `cs-smoke` left `ci/full.yml`.

- **The platform jobs (projector #5604, decision 6).** The core crates
  (`zerodds-wire`, `-types`, `-rtps`, `-discovery`, `-transport-udp`,
  `-dcps`) run as the crate tier runs them on Linux arm64 (the macOS runner,
  in colima's VM) and on Windows, weekly, on a release candidate and
  alone with `PLATFORMS=1`; `zerodds-transport-shm` runs on macOS on merge
  and weekly, so its two flink-sweep tests of `zerodds-shm-transport-1.0`
  §5.5 run in a tier and the crate left the `test` job.
  `ci/platform_jobs.py` holds the table, `ci/cutover_gate.py` counts a
  platform job's tests under that platform's `cfg`. The first runs found a
  late LIVELINESS_LOST (below) and two tests of `zerodds-dcps` that did not
  hold on Windows (a path built with a slash, a scan that read each file
  once per function and ran past its 25 s).

- **The integration pillar (projector #5601, "Pillars → Integration").**
  `tests/integration` runs ZeroDDS end to end in processes of its own,
  each scenario on a leased DDS domain, waiting on events instead of
  sleeping, against an oracle outside the code under test: DCPS over UDPv4,
  TCPv4, Unix domain sockets, the same-host shared memory channel and TSN
  on a veth pair, with the kernel's view of the sockets and frames; writer
  restarts (killed, deleted, best effort, four generations, two live
  writers); DDS-Security 1.2 with key material made by `openssl` and the
  sent bytes recorded by `strace`; the durability and routing services as
  daemons; the MQTT, CoAP, WebSocket, gRPC, AMQP, OPC UA and CORBA bridges
  against Mosquitto, libcoap, `websockets`, grpcio, RabbitMQ with pika,
  open62541 and omniORB; the endpoint SDKs of all 21 languages at runtime;
  the C and C++ SDK through CMake, CTest and an installed-package consumer;
  the safe-profile gates of `docs/architecture/04_safety_by_architecture.md`
  §3. `ci/integration_scenarios.py` places each job (weekly, release
  candidate; on merge where the merge pipeline stays within its budget),
  `ci/run_integration.py` runs one.

- **The speed setup and its baseline (projector #5594 D1, D2).**
  `tests/perf/speed/speed.py` measures ZeroDDS, Cyclone DDS, Fast DDS, RTI
  Connext, OpenDDS and OpenSplice the same way on one host: each stack's
  self pair over UDPv4, 64 B, 1 KiB and 64 KiB, BEST_EFFORT and RELIABLE
  with KEEP_ALL, throughput, share received, CPU per sample on both ends,
  latency p50/p99/p99.9. The apps of `tests/perf/dds-roundtrip-bench` got
  the throughput modes `tput-pub`/`tput-sub` and take their QoS from the
  environment; the sequence bound of `roundtrip.idl` is 65 536.
  `tests/perf/baseline/speed.json` holds ten runs per value of rc.7 and
  `main` and five per vendor; `ci/jobs/speed-pillar.yml` measures weekly and
  on a release candidate on the exclusive host and reports against it.

- **Expected wire bytes from the matrix (projector #5604 decision 3).**
  `tests/interop-corpus/expected-bytes.tsv`, written by
  `tools/expected-bytes/generate.py` from one `zerodds-matrix` commit, holds
  the octets other implementations wrote for 417 corpus cases per ZeroDDS
  dialect; the oracles are the vendors' columns and, for `specification`,
  the octets the DDS implementations agree on. `cargo test -p
  zerodds-wire-probe --test expected_bytes` checks the reflective codec
  against it in both directions.

- **The OMG interoperability suites in CI.** The merge lane runs the
  dds-rtps suite against Cyclone DDS in both directions when `wire`, `types`,
  `rtps`, `discovery` or `security-*` change (`ci/interop_scenarios.py`);
  `ci/interop-omg-weekly.yml` runs dds-rtps, dds-xtypes and dds-security
  against the vendors in jobs of at most 120 s of cases, in groups picked
  with `OMG_GROUPS`. The image `ci-omg` carries the suites and the vendors'
  released executables; `tests/interop/omg/omg_suite.py` leases the DDS
  domains by the protocol of `crates/test-domains`.

### Fixed

- **`zerodds-test-build-cache`: an entry that lacks a file of its build is
  built again** (projector arc 40). The weekly coverage job on GitHub
  restored entries from its cache whose directories were there and whose
  files were not (`zd_prelude.hpp` of the C++ corpus, the Java classes of
  `org.zerodds.wire`, the `zerodds_float128` rlib; run 50774486664), and
  `build_once` took them because it asked only for the directory: the C++,
  Java, Kotlin and Rust corpus tests failed. A build now lists its files in
  `.contents`, and an entry is taken only with all of them; one without
  the list, as every entry made before, is built again once. Test:
  `an_entry_that_lacks_a_file_of_its_build_is_built_again`.

- **The runtime-config recipes: `Sandbox / test` names the default SPDP
  period, 30 s, and `Hard real-time` no longer sets a 60 s SPDP period
  beside a 10 s lease** (projector arc 40). A ZeroDDS peer renews a
  participant's lease on its SPDP announcements, so the peers would drop the
  participant between two announcements; unset, the period follows the
  lease (3.3 s). `documentation_snippets_compile` checks it, and
  zero-dds-snippets `runtime-config` follows. `zerodds.yaml.example` leaves
  `discovery.spdp_period_ms` and `wire.data_representation_offer` unset:
  set to their defaults they no longer followed the lease and the dialect.
  The links to the facade example name `rust-facade` in zero-dds-snippets,
  since `examples/` is not in the public repository.

- **`zerodds-dcps`: a topic created after `set_minimal_type_flags_kept` or
  `set_minimal_type_object_camp` is formed as the registry projects and
  announces it** (GitHub #79; projector arc 40, K1). Both setters changed
  only the projection of the participant's TypeLookup registry, and
  `DomainParticipant::type_object_form` read the runtime's configuration:
  a topic created after the call took its form (the form of a
  `SerializedTypeSupport`, the `type.form.mismatch` comparison) in the
  value the participant started with. The new `DcpsRuntime::type_object_form`
  is `RuntimeConfig::type_object_form()` with the type flags and the camp
  the registry holds now, and the participant returns it. A topic created
  before the call keeps its form; `DcpsRuntime::config` keeps the starting
  value. Test (written, not run on the development host):
  `crates/dcps/tests/runtime_config_follows_dialect.rs`,
  `github_79_set_minimal_type_flags_kept_moves_the_form_of_later_topics`.

- **`zerodds-ws-bridged`: the samples of the JSON frames and the KeyHashes
  are in the participant's `wire.codec_dialect`** (zerodds-ws-bridge-1.0
  §4.3, §6; projector arc 39, #15586). The daemon's DataReader reads the
  bodies it gets and computes a missing KeyHash in the runtime's codec
  dialect; the daemon itself encoded a client's `data`, decoded a DDS
  sample and formed the KeyHash in the specification's dialect whatever
  the runtime's was. Under a dialect whose key holder differs (OpenSplice
  packs it) a client's sample and a peer's sample of the same value named
  two instances. `TopicType::in_dialect` takes the dialect; the daemon
  builds its topic types with `RuntimeConfig::codec_dialect`.
- **`zerodds-ws-bridged`: a client's `dispose` and `unregister` of a topic
  with key carry the instance's serialized key** (zerodds-ws-bridge-1.0 §6;
  DDSI-RTPS 2.5 §9.4.5.3; projector arc 39, #15586). The daemon gave the
  topic's type to its DataReader only. Its DataWriter, registered without a
  TypeIdentifier, sent a marker that names its instance by `key_hash` (or
  by the key members of `data`) with the KeyHash alone, which Fast DDS
  3.6.1, Eclipse Cyclone 11.0.1 and OpenDDS 3.35 do not read as a dispose.
  The writer now gets the same type support
  (`DcpsRuntime::set_user_writer_key_support`) and sends the key it
  recorded from the instance's samples or, for a key of at most 16 octets,
  the one the KeyHash spells out.
- **`zerodds-ws-bridged`: `qos.history` of a topic is the HISTORY of the
  daemon's DataWriter** (zerodds-ws-bridge-1.0 §6; DDS 1.4 §2.2.3.4,
  §2.2.3.18; projector arc 39, #15662). The daemon kept the last N samples
  of each instance for its WebSocket clients, but registered its DataWriter
  without `set_user_writer_history_depth`: the writer kept the runtime's
  default of one sample per instance, and a TRANSIENT_LOCAL DataReader that
  joined later got only the last sample of each instance whatever
  `qos.history` said. The writer now keeps `qos.history.depth` samples per
  instance under `keep_last` and every sample under `keep_all`.
- **DDS-Security, PSK: after the handshake the two participants no longer
  trade reply and final without end** (projector arc 39, K3, #14827, #15157,
  #15724, #15727, #15744). `SecurityBuiltinStack::on_stateless_message`
  took a message after the handshake's completion for a final only when its
  class name ended in `+Final`, as PKI's does; the final of the ZeroDDS PSK
  handshake (`org.zerodds.auth.psk-handshake:1.0+AuthFinal`) did not, so the
  replier answered a late final with its reply and the initiator every
  reply with its final: about 4 000 datagrams a second each way on the
  Linux test host. The metatraffic receive buffers of both participants
  stayed full (`UdpRcvbufErrors` 62 620 of 65 780 datagrams in one run),
  and the kernel dropped the larger datagrams of the
  ParticipantVolatileMessageSecure channel: the crypto token of a user
  writer, sent and repaired nine times, never arrived, and
  `security_matrix_e2e::matrix_auth_methods` failed in 6 of 600 runs. Now a
  message that relates to the last message this side sent is the final
  (DDS-Security 1.2 §7.5.3.6.2), a class name ending in `Final` stays the
  fallback, a final is never answered, and a duplicate is answered at most
  once per peer and half retry timeout. Along the way: a per-endpoint token
  for a participant whose volatile reader is not matched yet is held until
  the match instead of being written into the void; one undecodable change
  no longer takes the changes released with it; the volatile writer's and
  reader's ticks run apart; the volatile channel records where it loses a
  message (`security.volatile.undelivered`, `…acknack_sent`,
  `…nack_received`, `…resent`, `security.builtin.send_failed`,
  `security.token.held`). Measured on the Linux test host (board job 9462):
  `matrix_auth_methods` 600 of 600 green, 500 to 520 datagrams per run
  and no receive-buffer drops; `zerodds-discovery` 299 of 299,
  `zerodds-dcps --features security` 1898 of 1898.

- **`zerodds-ws-bridged`: a binary sample of a topic with a key is written
  with its KeyHash, and a sample a DataReader of the daemon receives
  without `PID_KEY_HASH` names its instance** (projector arc 39, K7, #15574,
  #15585; zero/zerocollab #15554). The daemon wrote a client's binary frame
  without a KeyHash, also on a topic whose `idl_file` type has a key: the
  sample named no instance (history per instance, DEADLINE and `dispose`
  did not apply), and every one counted in
  `zerodds_ws_bridge_errors_total` (log `sample_without_key_hash`). Now
  `TopicType::key_hash_of_body` reads the key members of the body under its
  encapsulation and forms the KeyHash with the function of the JSON path,
  so both paths give the same octets; a body whose key members do not read
  is refused with the error frame 422 and nothing is written
  (`zerodds-ws-bridge-1.0` §4.3, §4.4). The daemon's DataReaders get the
  topic's type support (`set_user_reader_key_support`), so a sample without
  `PID_KEY_HASH` (Cyclone DDS sends none) is given its KeyHash from the data
  (DDSI-RTPS 2.5 §8.7.10) instead of counting as an error (§6, §8). The
  requests of a topic's type are prepared once per topic. Tests:
  `crates/websocket-bridge/src/daemon/json_frames.rs::tests::wsbridge_4_3_*`,
  `crates/websocket-bridge/tests/daemon_e2e.rs::wsbridge_4_3_a_binary_sample_of_a_topic_with_key_names_its_instance`,
  `::wsbridge_4_3_a_binary_sample_whose_key_does_not_read_is_refused_with_422`,
  `::wsbridge_6_a_sample_of_a_writer_without_key_hash_names_its_instance`,
  `crates/websocket-bridge/tests/contract_dcps.rs::rtps_8_7_10_the_reader_key_hash_of_a_body_is_the_one_the_bridge_gives`
  (green on the Linux test host, board jobs 9442 and 9449).
- **`@zerodds/wasm`: `DataWriter.write` and `writeSample` write the
  encapsulation header of the type's extensibility** (projector arc 39, K6,
  #15573, #15584; zero/zerocollab #15554). Both wrote `00 07` (PLAIN_CDR2
  LE) for every type, and the WebSocket bridge refused a sample of an
  `@appendable` or `@mutable` type with 400. The header now comes from the
  generated `TypeSupport` (`extensibility`, `representation`): XCDR2
  `0x0007`, `0x0009`, `0x000b`, XCDR1 `0x0001`, `0x0001`, `0x0003`, little
  endian like the body; a topic without a `TypeSupport` writes `0x0007` as
  before, and a header given to `BridgeTransport.publish` is kept. New:
  `registerTypeSupport`, `createTypedTopic`, `TypedDataWriter`,
  `TypedDataReader` (refuses a sample whose header names another format).
  Tests: `crates/ts-wasm/test/dcps.test.ts`;
  `tests/integration/tests/bindings_ffi.rs::wsbridge_4_3_a_wasm_writer_names_the_extensibility_of_its_type_in_the_header`
  (a WASM writer through `zerodds-ws-bridged` to Rust DataReaders, one
  topic each of `@final`, `@appendable` and `@mutable`; it writes probes
  until the daemon's DataWriter delivers, since VOLATILE samples written
  before its match go to no reader), job `integration-ts-wasm` (green on
  the Linux test host, board job 9449).

- **The producer-latency bench of the F# and C# reliable examples
  (`ExampleReliable bench`) ends after printing its figures** (projector
  arc 39, K2, #15124). Its sink sends no ACKNACK, so the 16 samples in
  flight were never acknowledged and `Shutdown()` returned only after the
  drain thread's 5 s close deadline: 5 s of each of
  `reliable_5_4_fsharp_…` and `reliable_5_4_csharp_…` of
  `zerodds-endpoint-e2e`. The bench no longer calls `Shutdown()`; the
  drain thread is a background thread and ends with the process.
  `AsyncReliableWriter.Shutdown()` is unchanged
  (`zerodds-endpoint-csharp-1.0` §4: it blocks until the window has
  drained or 5 s have passed). The figures are taken from
  `Stopwatch.Elapsed.Ticks` (100 ns each) instead of
  `Stopwatch.ElapsedTicks` (1/`Stopwatch.Frequency` s each, 1 ns on Linux
  and macOS), which made the bench print 100 times the nanoseconds there;
  the comparison of the two figures does not change. Not run on the
  development host.
- **A DataWriter and a DataReader announce RELIABILITY's `max_blocking_time`
  and RESOURCE_LIMITS in SEDP** (GitHub #87; projector arc 36). The
  publication and the subscription carried a `max_blocking_time` of 100 ms
  whatever the QoS said and no `PID_RESOURCE_LIMITS` (0x0041), so Cyclone
  DDS Insight showed 100 ms and LENGTH_UNLIMITED. Cyclone DDS 11.1.0, read
  from the source: it sends `PID_RESOURCE_LIMITS` on an endpoint
  announcement when the limits differ from its writer or reader default
  (`sedp_write_endpoint_impl`, `ddsi_xqos_delta`), reads it there
  (`piddesc_omg`, `QPV (RESOURCE_LIMITS, resource_limits, Xix3)`), takes
  LENGTH_UNLIMITED where it is absent, and refuses a whole announcement
  whose limits are below 1 and not LENGTH_UNLIMITED, whose `max_samples` is
  below `max_samples_per_instance`, or whose KEEP_LAST depth is above
  `max_samples_per_instance`. `zerodds_rtps`'s `PublicationBuiltinTopicData`
  and `SubscriptionBuiltinTopicData` carry `resource_limits`, written as
  HISTORY is (when not at its default) and read as LENGTH_UNLIMITED when
  absent. BREAKING in `zerodds-dcps`: `UserWriterConfig::reliable` and
  `UserReaderConfig::reliable` are `reliability` (`ReliabilityQosPolicy`,
  kind and `max_blocking_time`), and `UserWriterConfig` has
  `resource_limits`; `create_datawriter`, `create_datareader`, the C API,
  the XRCE agent and the bridges fill them from the endpoint's QoS where
  they have one. The bridges that keep a HISTORY of their own on the DDS
  endpoint (AMQP, gRPC, MQTT, XRCE, the durability service, the Zenoh
  writer of a keyed topic without a type) announce it; they announced
  KEEP_LAST 1 (projector #14209). Cyclone DDS 11.0.1's own
  `PID_RESOURCE_LIMITS` (`max_samples` 10000 in `ddsperf`'s capture) is read
  and written back with its octets. Not measured live. Tests:
  `publication_data.rs::tests::every_announced_policy_survives_the_round_trip`,
  `subscription_data.rs::tests::every_announced_policy_survives_the_round_trip`,
  `runtime.rs::tests::the_announcements_carry_max_blocking_time_and_resource_limits`,
  `vendor_discovery_frames.rs::rtps_9_6_3_2_cyclone_resource_limits_and_max_blocking_time_are_read`.
- **A DataWriter and a DataReader announce their HISTORY in SEDP**
  (GitHub #87; projector arc 32, #14182). A reliable writer at KEEP_ALL —
  set on the Topic and taken with `DATAWRITER_QOS_USE_TOPIC_QOS`, which
  `writer.qos()` showed — appeared in Cyclone DDS Insight as KEEP_LAST 1.
  DDS 1.4 §2.2.5's `PublicationBuiltinTopicData` and
  `SubscriptionBuiltinTopicData` have no HISTORY member and DDSI-RTPS 2.5
  Table 9.19 maps `PID_HISTORY` (0x0040) to the topic alone, so the
  publication and the subscription carried none; Cyclone DDS 11.1.0 reads
  the parameter on an endpoint announcement and takes KEEP_LAST 1 where it
  is absent (`ddsi_handle_sedp_alive_endpoint` merges
  `ddsi_default_qos_writer` / `ddsi_default_qos_reader`; read from the
  source). Measured live against Cyclone DDS 11.1.0
  (`tools/interop-live-peers/forms-check.sh run gh87`, projector #14578):
  Cyclone's DCPSPublication and DCPSSubscription hold KEEP_ALL for the
  writer and the reader of a KEEP_ALL Topic; Cyclone DDS Insight itself was
  not measured. `zerodds_rtps`'s `PublicationBuiltinTopicData`
  and `SubscriptionBuiltinTopicData` carry `history`, written as
  `PID_HISTORY` when it is not KEEP_LAST 1 and read as KEEP_LAST 1 when
  absent; a `PID_HISTORY` that does not decode refuses the announcement, as
  Cyclone does. `UserWriterConfig` and `UserReaderConfig` carry `history`,
  which `create_datawriter` / `create_datareader` and the C API's endpoint
  paths fill (the DCPS entry points of the C API announce a KEEP_LAST depth
  below 1 as 1, the depth they keep). Cyclone DDS 11.0.1's own
  `PID_HISTORY` (KEEP_ALL, depth 1, in `ddsperf`'s capture) is read and
  written back with its octets (`vendor_discovery_frames.rs`). Read from
  the source, not measured: Dust DDS 0.15.0, 0.17.0 and the revision of
  the OMG `dds-rtps` suite read no `PID_HISTORY` on an endpoint
  announcement; Fast DDS reads it into its optional QoS. Tests:
  `crates/dcps/tests/sedp_history_announcement.rs`,
  `publication_data.rs::tests::issue87_history_is_announced_when_it_is_not_keep_last_1`,
  `subscription_data.rs::tests::issue87_reader_history_is_announced_when_it_is_not_keep_last_1`,
  `vendor_discovery_frames.rs::rtps_9_6_3_2_cyclone_history_is_read_from_its_endpoint_announcements`.
- **C# codec under the dialect `hdds`: the generated code compiles.** The
  generated codec holds the origin `BeginPackedElement` displaces in a local
  of `Scalar::Size`, which is `long` in C#, and hands it back to
  `FinishPackedElement`; `runtime/csharp` took and returned `int`, so every
  type under `ElementPadding::Packed` failed with CS1503 (measured in the
  matrix column `zerodds-csharp`, all four option sets of `hdds`, projector
  arc 32, #13725). `Writer.BeginPackedElement` / `FinishPackedElement` and
  `Reader.ReaderBeginPackedElement` / `ReaderFinishPackedElement` take and
  return `long` now, as `ReaderSkipTo` takes its target.
- **`interop-results`: the dialect fit takes a `map`'s entry count from the
  dialect.** `dialect_fit::Assignment::of` set `MapLengthPolicy::default()`
  for every dialect, although `ProbeRequest::in_dialect` takes
  `Dialect::map_count_omitted_when_delimited`, so `--dialect opendds`
  alone wrote a count after the DHEADER of a delimited `map` and missed
  the twelve XCDR2 rows of OpenDDS 3.34 that omit it (`map-key-enum` and
  `map-value-struct` with their unannotated twins, `map-struct-value`,
  `recursive-through-map`, both byte orders; `map-value-struct`, little
  endian: `1e000000 01000000 06000000 …`, the DHEADER and no count). They
  are written and read back now (`interop-results --dialects`: opendds
  XCDR2 618 of 618, `map-length` pinned `rule-15-omits`). The five weekly
  ignored tests of `zerodds-interop-results` follow the record of
  projector arc 30, which they had not: the counts per system (Cyclone
  1344, Fast DDS 1456, OpenDDS 1236 rows written and read back), the
  recorded slot count 1636, no row left without a branch to read since
  `Dialect::Cyclone` takes `UnionLabelMatch::SignExtended`,
  `SELECTED_BY_NO_DIALECT` without `map-length = rule-15-omits` (OpenDDS
  selects it), `READ_INSENSITIVE` with `opendds/map-entries` (projector
  arc 32, #12983).
- **Documentation: `cyclone-11.0` is Cyclone DDS 11.0.x; a peer on Cyclone
  DDS 11.1.0 under `idlc -f legacy-union-member-ids` writes the octets of
  `cyclone`.** The documentation had the dialect stand for both. Measured
  against the matrix column `cyclone-11.1-legacy-ids` (`zerodds-matrix`
  `5a5aeaaadd1`): all 1380 of its cells are the octets of the column
  `cyclone-11.1`, `--dialect cyclone` writes all 1380 and `--dialect
  cyclone-11.0` 1344. The 36 others are 24 rows of a negative case label
  on a signed discriminator narrower than 32 bits, where 11.1.0 writes the
  branch, and 12 rows of `@mutable` unions (LC4 with a NEXTINT, the union
  member's own length, the must-understand flag on the discriminator).
  The option changes the member ids of a `@final` or `@appendable` union's
  branches in the TypeObjects, which are `cyclone-11.0`'s; no dialect
  gives both. `Dialect::Cyclone`, `Dialect::Cyclone11_0`, the
  `interop-results` configuration descriptions, `zerodds.yaml(5)`,
  `tools/idlc/README.md`, `docs/doc-map/interop-and-dialects` and
  `docs/wire-axis-flags.md` say so (projector arc 32, #12951).
- **A recursive type whose cycle runs through a union's branch gets its
  component identifier** (DDS-XTypes 1.3 §7.3.4.9.2). The walk that finds
  strongly connected components followed a structure's members and a
  kind's references, not a union's branches, so `struct Node { Branch
  link; }` with `default: sequence<Node> nodes;` in `union Branch` was in
  no component (measured, `type_component` answered none), and the walk
  that builds its TypeObject meets the cycle and answers
  `FromAstError::Recursive` (read from the code). `m::Branch` and
  `m::Node` are now one component, numbered 1 and 2 as Cyclone DDS 11.1.0's
  `idlc` numbers them. Found by the comparison with `idlc` 11.1.0
  (`recursive-union-branch`). Test:
  `crates/types/tests/strongly_connected_components.rs`
  `xtypes_7_3_4_9_2_a_cycle_through_a_union_branch_is_one_component`.
- **A sample whose encapsulation announces padding it does not carry is
  read** (DDS-XTypes 1.3 §7.6.3.1.2): the option count is taken off the
  payload only where the payload length is a multiple of 4. OpenDDS up to
  3.34 sets the count without writing the padding; a `@final` struct of
  one octet arrived as 5 octets with count 3 and was dropped.
- **TypeLookup requests are answered for the instanceName forms of Fast DDS
  and OpenDDS** (DDS-XTypes 1.3 §7.6.3.3.4, OMG issue DDSXTY14-53): the
  first 24 hex digits are compared with the participant's GUID prefix
  without regard to case, as OpenDDS master (#5319) does; Fast DDS sends
  the prefix with the entity id of a SEDP writer. A request naming the null
  GUID is answered only when a requested type is known.
- **Daemons on port 0 name the port they bound; tests no longer pick a
  port by closing a probe socket.** `zerodds-grpc-bridged` names the
  address its listener bound in the `listening` line and as the catalog's
  fallback authority (§5.2), where it named `grpc.bind` as written.
  `zerodds-naming-svc` binds before it builds its servant, so that the
  IORs of its contexts carry the bound port where `naming.bind` names port
  0 (they carried port 0), and `listening_ssliop` names the bound address.
  The tests start these daemons on port 0 and read the port from the log.
  The tests of the other peers (Mosquitto, RabbitMQ, Artemis, Broker-J,
  omniORB, TAO, JacORB, Cyclone DDS and Fast DDS over TCP, and
  `zerodds-corba-bridged`, whose participant takes its GUID from the bind
  address before it binds, spec §9.1) take their ports from
  `zerodds_test_domains::free_tcp_ports`: the probes stay open until every
  port is picked, and a process hands a port out once. A test that closed
  its probe before the next pick gave `zerodds-grpc-bridged` its admin
  endpoint and its listener on one port (GitHub run 45424496317,
  `grpcbridge_3_the_limits_of_the_file_reach_the_wire`: `bind
  127.0.0.1:33415: Address already in use`).
- **The DDS tests of `zerodds-grpc-bridged` wait until the daemon's
  DataWriter matched their reader, not only until their reader matched the
  DataWriter.** The reader matches when the daemon's SEDP publication
  arrives, the DataWriter when the reader's SEDP subscription reaches the
  daemon, which can be later; a sample written before is not sent to the
  reader. `grpcbridge_9_2_an_acknowledgement_outstanding_at_sigterm_holds_the_exit_to_the_drain_limit`
  stopped its reader's participant in between, the write needed no
  acknowledgement and the daemon exited 72 ms after SIGTERM (merge
  pipeline 10029, job 239344; on the Linux test host 3 of 40 runs). The three tests of
  `daemon_security_e2e` that read the daemon's samples now publish until a
  sample arrives and take the samples of the further calls before they go
  on (on the Linux test host 0 of 140 runs of the drain test, 0 of 40 of the other
  two).
- **The DDS tests of `zerodds-grpc-bridge` (`bridge_e2e`, `cross_vendor`)
  and of `zerodds-coap-bridge` (`topic_e2e`) wait as `daemon_security_e2e`
  does for the daemon's DataWriter to match their reader.** The wait is
  `zerodds_test_domains::publish_until_received`: calls until a sample
  arrives, the samples of the later calls taken; `daemon_security_e2e` uses
  it as well. The sequence numbers the tests expect in a `PublishAck`
  (grpcurl, the clients of `client_matrix`, BloomRPC) and the counts of the
  CoAP metrics add these calls.
- **`dlrl_8_1_4_5_a_fixed_cyclone_model_is_read_and_written_as_objects`
  runs its Cache with `xtypes.key_must_understand: implied`.** The `idlc`
  of Cyclone 11.0.1 writes the key members of `Legacy::StationType`
  without IS_MUST_UNDERSTAND (member flags 0x21, the Cache's type 0x31),
  and Cyclone's reader announces no TypeConsistencyEnforcement, which
  DDS-XTypes 1.3 §7.6.3.4.1 reads as DISALLOW_TYPE_COERCION: the Cache's
  DataWriter found the two minimal types not equivalent and did not match
  the reader (`type.inconsistent`), so the direction DLRL to Cyclone failed
  in every run since the test came (weekly pipeline 9999, job 238912; on
  the Linux test host 10 of 10 runs, also at the test's own commit `d380dbfcb1c`; with
  the setting 0 of 10; projector #5515).
- **The coverage of `zerodds-dcps` builds in a job of its own,
  `coverage-dcps-build`.** `coverage-dcps-1` built the instrumented test
  binaries (2:37), ran its share (0:51), wrote the tracefile (0:47) and
  went past its 5 minutes while `cargo llvm-cov report --summary-only`
  read the profiles a second time (weekly pipeline 9999, job 238920). The
  build job runs nextest with the filter `none()` (cargo-llvm-cov refuses
  `--no-run` beside `--no-report`); the summary of a job is now taken from
  its tracefile. On the Linux test host a share after the build compiles nothing and
  ends in 69 s.
- **On Windows a closed transport ends the reading of a connection whose
  peer holds it open (`zerodds-transport-tcp`, the stream transport of
  `zerodds-transport-uds`).** The shutdown of the connection ends a `recv`
  waiting on it on Linux and macOS, not on Windows: the close waited on the
  reading thread, the shutdown of a runtime whose peer held its TCP
  connection did not end within 25 s (`tcp_4_1` and `tcp_4_3` of
  `zerodds-dcps`), nor the drop of a UDS stream transport with a
  connection of another (five tests of `zerodds-transport-uds`); measured
  on the Windows CI runner, pipeline 10050. A read there waits with `WSAPoll`, at most
  50 ms at a time, and looks at the closed flag in between; a receive
  timeout would leave the connection in an indeterminate state
  (Microsoft, `setsockopt`). A send of the UDS stream transport on
  Windows looks first whether the peer has closed its connection and
  connects anew if so: the write after the close succeeded there and the
  frame was lost (`uds_3_5_stream_reconnects_after_the_peer_restarts`).
  A UDS base directory created by a process
  that runs as `SYSTEM` gets one ACL entry, `D:P(A;OICI;FA;;;SY)`, as
  Windows kept anyway (the test expected two equal entries; weekly
  pipeline 9999, jobs 238929, 238930 and 238934).
- **The lock files of the Rust ports of the dds-chat tutorial
  (`examples/tutorials/dds-chat/code`, `00-base/03-rust-tui`) list what the
  workspace crates depend on now**: `stringprep` with its dependencies,
  `windows-sys` 0.52 under `zerodds-transport-tcp`, at the versions of the
  workspace's lock file. `cargo test --locked` refused to update them
  (weekly pipelines 9999 and 10093, `integration-dds-chat`).
- **The Artemis instance of the AMQP tests lies under the temporary
  directory, its data in `/dev/shm`.** A Docker container mounts
  `/dev/shm` `noexec`, and `artemis run` of an instance there ended in
  EACCES (weekly pipeline 10093, job 239792; on the Linux test host with
  `/dev/shm` mounted `noexec` the same, with the change `artemis_txn_e2e`
  4 of 4 and `bridge_artemis_e2e` 8 of 8). `tests/integration/provision.sh`
  builds Qpid Dispatch without its web console, whose build ended with
  `ERR_OSSL_EVP_UNSUPPORTED` on the Node.js 26 of the CI image.
- **`external_storage_is_finite_and_round_trips_without_changing_wire_values`
  of `zerodds-build` runs in `integration-codegen-build`**, as every other
  test that builds a crate around the generated module; without the
  `#[ignore]` it built that crate in the merge job of the crate and ran
  past 25 s there (weekly pipeline 10093, crate tier).
- **The weekly jobs with service containers (`integration-bridges-vendor`,
  `-amqp-solace`, the three Autobahn jobs) reach their services on
  127.0.0.1, each service on ports of its own.** The runner of these jobs
  runs a job and its services in the host's network: the aliases (`emqx`,
  `solace`, `autobahn`) did not resolve, the two EMQX nodes, HiveMQ and
  Aedes collided on 4370 and 1883, and the three Autobahn jobs on 9001
  (weekly pipelines 9999 and 10093). EMQX gets its listeners, node name
  and gen_rpc port from variables, HiveMQ its ports from an edited
  `config.xml`, Aedes `--port`, the Autobahn service its ports from the
  job's variables and `--webport 0`. The MQTT broker matrix (`emqx_auth`,
  `cross_vendor` of `zerodds-mqtt-bridge`) runs in a job of its own,
  `integration-bridges-vendor-mqtt`: with the four broker services
  `integration-bridges-vendor` ran past its 5 minutes. The Solace job waits
  for the broker's AMQP port before the tests (`tests/integration/wait_amqp.py`;
  the broker answered about a minute after its start, each test waits
  20 s), and the tests wait for its AMQP TLS port once they have set its
  server certificate.
- **`mqttbridge_7_2_mtls_and_the_dn_subject_against_mosquitto` injects its
  samples once `mosquitto_sub` has its SUBACK** (`-d` under `stdbuf -oL`)
  instead of after 800 ms, and a failure shows what the watcher wrote to
  stdout and stderr (weekly job, pipeline 10103: the watcher printed
  nothing, its stderr was dropped). On the Linux test host 10 of 10 runs.
- **`zerodds-time-service` with the feature `serve` compiles again**: the
  pseudo-operations of `CORBA::Object` get the request body as an
  `AlignedBody` at its offset, as `object_ops::dispatch_with_bases` takes it
  since the GIOP 1.0/1.1 offset change. Documentation links that rustdoc
  could not resolve under the default features (`zerodds-time-service`,
  `zerodds-dcps`, `zerodds-transport-shm`, `zerodds-transport-tcp`) and
  public documentation that linked to private items (`zerodds-corba-interop`,
  `zerodds-mqtt-bridge`, `zerodds-amqp-endpoint`, `zerodds-websocket-bridge`,
  `zerodds-transport-shm`) are fixed; `cargo doc --workspace` with
  `-D warnings` passes.
- **IDL4 to C++, CORBA platform: a member of type `CORBA::TypeCode` has the
  TypeCode `CORBA::_tc_TypeCode`** (kind `tk_TypeCode`, CORBA 3.3 Part 1
  §8.11.1); before, the generator wrote a new object reference TypeCode for
  it.
- **`zerodds-websocket-bridge`: the pump's unit tests compile again** (the
  field `key_hash_unavailable` of `UserSample::Lifecycle` was missing since
  `e2427416cf7`). The OTLP flush thread of the AMQP daemon flushes once at
  the stop (it could flush twice).
- **`scripts/cpd-gate.sh`: the Rust run of PMD CPD gets 8 GiB of heap by
  default**; with 4 GiB it ended in an OutOfMemoryError on the current tree
  and the gate reported no count. Copied code in the bridge daemons and their
  tests is shared, which brings Rust from 1204 to 1153 blocks (baseline 1154).
- **`zerodds-corba-giop` and its users: a GIOP 1.0/1.1 body is read and
  written at its offset in the message** (projector #5508) — requests, replies,
  user exceptions, AMI and Bi-Directional replies, the DII result, the POA,
  the naming service and the DSI; before, 8-octet arguments of a servant that
  read the body itself were misaligned.
- **`zerodds-corba-rt`, `zerodds-corba-iiop`, `zerodds-corba-ccm`,
  `zerodds-corba-ior`: input from the wire is bounded** — an `any` nested
  deeper than `MAX_VALUE_DEPTH` and values without octets are a `WireError`
  (they could overflow the stack or the allocator), the MIOP reassembler
  refuses a packet beyond `number_of_packets`, an oversized HTTP chunk size
  of an object URL is an error instead of an overflow, `corbaloc:miop` takes
  only two hex digits after `%`.
- **`zerodds-idlc`: the corpus test reads `crates/dds4ccm/idl` with
  `crates/dlrl/idl` on the include path.**
- **`zerodds-transport-uds`: on macOS a stream peer that wrote and closed
  before its connection was accepted is read whole** (accept without
  `SO_NOSIGPIPE`, the hello deadline with `poll` instead of `SO_RCVTIMEO`);
  before, the connection and its frames were dropped as a connection error.
  The full-queue tests fill until the kernel refuses with EAGAIN and check
  whether the peer's queue or the sender's send buffer was full, instead of
  assuming `max_dgram_qlen + 1` (they failed in the CI container).
- **`zerodds-transport-shm`: an existing pair directory of the user that group
  and others may only read is accepted and set to 0700**; one they may write
  to is still refused. On macOS the flink root `zerodds-dcps` creates had left
  it 0755 and every open failed. The macOS test sandbox admits
  `file-write-setugid`, so a set-group-ID bit is set as outside a sandbox.
- **`zerodds-dcps`: a same-host channel is never visible without its
  routes**; under load SEDP and samples no longer went over UDP although the
  channel was open (`zerodds-shm-transport-1.0`).
- **`zerodds-transport-shm`:** the flink sweeps accept a segment name only in
  the shape `segment_os_id` gives (a flink pointing out of the pair directory
  made the Linux sweep remove a file there); the sweep of the pair directory
  removes the `.wake` FIFO of a gone segment; the owner's drop ends a `recv`
  parked over a caller's region.
- **`zerodds-xrce-agentd`: the DATA of a reliable output stream are bounded by
  its sender window** of 16 messages (`dds-xrce-1.0` §8.4.14.1). A read takes
  samples out of its DataReader only while the window has room, the others
  stay in the DataReader under its History QoS, and an ACKNACK that frees the
  window takes the next samples at once; a READ_DATA without delivery_control
  on a reliable stream reads at most the free room (§8.3.5.9.2). A relay
  (§10.4) leaves the answers of the upstream agent unacknowledged while its
  client's window is full, so the upstream agent's window fills.
  **`zerodds-xrce-client`:** `XrceClient::poll_held` and `holds_input`;
  **`zerodds-xrce`:** `ReliableStreamState::next_in_order`, `has_in_order`
  and `acknowledgement`.
- **`zerodds-xrce`: `ReliableStreamState::recv_acknack`** acknowledges only
  the messages before `first_unacked_seq_num`; a clear bit of the nack bitmap
  was taken as an acknowledgement, and such a message, when lost, was never
  sent again (`dds-xrce-1.0` §8.4.14.1). **`zerodds-xrce-client`:** a
  best-effort stream numbers its messages (they all went out with sequence
  number 0), and a reliable stream takes a request whole or not at all.
- **`zerodds-dcps`: ENTITY_FACTORY** (`dds-dcps-1.4` §2.2.3.20). A
  `DomainParticipant::set_qos` the runtime refuses no longer changes the value
  the enable cascade reads; a participant creation reads the factory's value
  once.
- **`zerodds-time-service`:** an inaccuracy above 48 bits is `BAD_PARAM`
  instead of being cut to its low 48 bits (§2.1.2.1); the crate builds without
  std again.
- **`zerodds-dcps`: the shutdown wakes the same-host receive thread** also
  while the participant has no same-host channel (it slept 100 ms at a time
  and a shutdown waited out the rest: 99 to 100 ms measured, now 1 to 2 ms),
  and the thread reads what it waits on before its stop flag, so a wake is no
  longer lost (up to 250 ms on the doorbell).
- **`zerodds-amqp-endpoint`: the credit of a sending link** is zero when the
  receiver's limit lies behind its delivery-count (it was a wrapped value),
  and a link attached again counts from the attach's initial-delivery-count
  (`amqp-1.0` §2.6.7).
- **`zerodds-grpc-bridge`: `qos.history keep_all`** sets the DataWriter to
  KEEP_ALL; before, it kept the runtime default depth. `keep_all` with a
  depth is refused.
- **DDS-Security: RTPS message protection and the HeaderExtension**
  (DDS-Security 1.2 §10.5.3.3.1 Table 80, §8.4.2.4 Table 27). A protected
  message whose SRTPS_PREFIX follows a HeaderExtension was taken as plain
  and blocked; `decode_rtps_message` without the flag A handed on the
  HeaderExtension no tag covers. Under `rtps_protection_kind` the HEARTBEAT
  of the secure SPDP writer and the ACKNACK, DATA and HEARTBEAT replies of
  the secure SPDP endpoints went out in the clear; they are protected as a
  whole. A runtime with a TCP listener that takes the dialect `rtps` puts
  the HeaderExtension with the message length in before a pre-shared key or
  the form with additional authenticated data.
- **Generated C: the copy of external members by Table 45**
  (`dds-xtypes-1.3` §7.5.1.2.3.1). A deep copy with `ZD_COPY_RELEASE` into a
  member that points at the source's object (after a shallow copy) no longer
  frees that object; a shallow copy releases the destination member also with
  `ZD_COPY_REPLACE` where the source member is NULL or a union holds another
  branch; `zd_copy_<T>` and `zd_copy_with_<T>` of an object onto itself
  change nothing and answer true (the copy released or replaced the object's
  own external members). The generated code runs over a counting allocator
  under gcc with the address and undefined-behaviour sanitizers and under
  clang.
- **`zerodds-corba-bridged`**: with CSIv2 and SSLIOP the IOR named
  `TAG_SSL_SEC_TRANS` with the SSLIOP body as the transport of its CSIv2
  mechanism; it is `TAG_TLS_SEC_TRANS` with the address, beside a mechanism
  over plain IIOP. The IOR required GSSUP, but a request without it and
  without a client certificate went on to the ACL; it is `NO_PERMISSION`.
  With `ca_file` and without `require_client_cert` the IOR named trust in
  the client and the server asked for no certificate; it asks and checks
  one now. A message with a wrong magic, an unknown GIOP version or a header
  that does not decode closed the connection without `MessageError`. A
  notify target that closed its connection got the next sample written
  into the closed one; the connection is opened again.
- **`zerodds-coap-bridged`: the encapsulation header of a CoAP sample, and
  the Content-Format of a DDS one.** The daemon's writer offered XCDR1 first
  and sent a 65000 body (XCDR2) under `CDR_LE`; a reader decoded a type with
  an 8-octet member at the wrong offsets. The writer now offers and sends
  XCDR2 under the header of the type's extensibility (`extensibility:`
  without a type, `appendable` by default after DDS-XTypes 1.3
  §7.3.1.2.1.8). A DDS sample in XCDR1 went to observers as 65000; it now
  carries the Content-Format of its representation, or is converted with
  the type. A failed DDS write left the request without an answer (a
  Confirmable one was retransmitted); it is `5.00`. DELETE answered `2.02`
  without a dispose. A Block1 block out of order went unanswered, it is
  `4.08`; the transfer is kept per endpoint and resource, not per token
  (RFC 7959 §2.3). A registration with the endpoint and token of one the
  daemon has replaces it instead of adding a second (RFC 7641 §4.1).

- **`zerodds-coap-bridged`: a retransmitted request is processed once;
  options, methods and preconditions** (RFC 7252 §4.5, §5.4.1, §5.8,
  §5.10.3, §5.10.4, §5.10.6, §5.10.8). The daemon did not deduplicate: a
  retransmitted POST was written to DDS again; now a Confirmable duplicate
  gets the first acknowledgement and a Non-confirmable one is ignored
  (`reliability::DuplicateDetector`, over UDP, DTLS and multicast). An
  unrecognized critical option was ignored; now `4.02` (a Non-confirmable
  request is reset). An unknown method was `4.00`, now `4.05`, also for
  anything but GET on `/.well-known/core`. An Accept the resource cannot
  serve is `4.06`; a body in a Content-Format other than 65000 was written
  to DDS as XCDR2 and is now `4.15`. If-Match and If-None-Match were
  ignored and are now checked against the topic's last sample (`4.12`); a
  GET carries the ETag of the sample and an ETag that names it gets `2.03
  Valid`.

- **`zerodds-coap-bridged`: the message layer, and URIs with an IPv6
  address or percent-encodings** (RFC 7252 §4.2, §4.3, §6.4). An
  Acknowledgement, a Reset or an empty Confirmable message (a CoAP ping)
  got a `4.00` response; now an empty Confirmable message and any other
  Confirmable message that is no request get a Reset, an Acknowledgement
  or Reset ends the retransmission it answers, and an undecodable
  Confirmable message is reset. `zerodds_coap_bridge::uri::parse_coap_uri`
  read neither an IPv6 literal (`coap://[2001:db8::1]:5683/`) nor
  percent-encodings and dropped empty path segments; it now decomposes a
  URI as §6.4 does (an empty segment is a Uri-Path option, every segment
  and query argument percent-decoded, scheme and host without regard to
  case, user information refused); `CoapUri::to_uri` composes it again
  (§6.5).

- **`zerodds-coap-bridged`: requests to an unknown resource, dot segments,
  "/" in a segment, GET** (RFC 7252 §5.9.2.5, §5.10.1, §6.5, §5.8.1, §11.1).
  A request to a resource the daemon does not have got no response (an
  error in the log, the client retransmitting until it gave up); now `4.04
  Not Found`. A Uri-Path "." or ".." is `4.00 Bad Request`. A "/" inside one
  Uri-Path segment is percent-encoded into the resource name as §6.5 says,
  so `["a/b"]` no longer reaches (and is no longer authorized as) the
  resource `a/b`. A GET returned an empty `2.05`; it returns the last
  sample of the topic, as does the first response of an observation.
  `zerodds_coap_bridge::content_format` names the Content-Formats of RFC
  7252 §12.3 and the bridge's own.

- **`zerodds-opcua-bridged`: types with a union, an `@optional` member, an
  array of several dimensions or a named member type.** A sample of a type
  with a union was refused (`UnknownMember "_d"`), as was one whose
  `@optional` member was absent and one with an array of several
  dimensions; a PubSub publisher of such a type did not start. A type from
  an IDL file with a structure, a union or an enumeration as a member did
  not start the daemon (`incomplete TypeObject`): the TypeObjects of the
  member types were not passed on. A client's Write of one member wrote
  the type's zero value for every other member into DDS; the sample now
  keeps what was written last.

- **`PosixShmTransport::interrupt_recv` reaches a `recv` that is about to
  park** (`zerodds-transport-shm`). The flag it sets is not the word the
  consumer parks on, and it woke the ring once. A `recv` that had looked at
  the flag before the store and parked after the wake slept on; without a
  `recv_timeout`, which is how the runtime's SHM adapter opens its
  consumers, for good, and `forget_destination` or `close` then stayed in
  the join of that receive thread. The waiter now announces the span
  between its look at the flag and the return of its park, and
  `interrupt_recv` repeats the wake until the waiter has left that span or
  taken the flag.

- **A secured participant's first handshake no longer goes out with an
  empty `c.pdata`** (`zerodds-dcps`). The runtime made its security
  builtin stack reachable for the receive path before it gave the stack
  the local `ParticipantBuiltinTopicData`. A peer's SPDP that arrived in
  between began a handshake whose request carried no participant data;
  the peer refused it ("c.pdata: no PID_PARTICIPANT_GUID") on every
  resend, and the two participants never authenticated. Measured on the
  Linux test host under CPU load with `security_matrix_e2e
  matrix_origin_authentication_kinds`: 3 of 144 runs before, 0 of 150
  after.

- **`#pragma once` holds for a file included under two spellings of its
  path** (`zerodds-idl-parse`, `zerodds-idl-compose`; GitHub #65, fixed by
  Matteo Stefanelli in #67). `#include "shared.idl"` and `#include
  "./shared.idl"`, directly or through another file, read the file twice
  and ended in "`Shared` is already declared in this scope"; a symbolic
  link and, under Windows, another case of the name did the same. The
  include guard and the check for a file that includes itself compare the
  loader's identity of the file.

- **Generated Rust compiles for IDL names the generated code uses itself**
  (`zerodds-lang-cst`, `zerodds-lang-rules`, `zerodds-build`; found with a
  matrix of cases beside GitHub #62 to #64; zero-dds-snippets
  `zerodds-build-cases`). A member named like a local
  of the codec (`r`, `w`, `value`, `zd_origin`, …) hid it: it is bound to a
  local of its own, `zd_m_<name>`. `crate`, `self`, `super` and `Self`
  have no raw form and take a trailing `_`; `gen`, reserved since the 2024
  edition, is `r#gen`. A type, module or constant named like an item the
  generated code uses without a path (`Option`, `Vec`, `Result`, `Reader`,
  …) takes a trailing `_`. The `DdsType` impls name `::core::mem::take`,
  so a module `core` or `std` no longer hides it. The IDL names stay in
  the TypeObject and on the wire.

- **The key-only read compiles for a non-key array held in a sequence, a
  map or `@external`** (`zerodds-lang-rules`). The dropped read is
  annotated with the member's own type, from which rustc takes the array's
  length (`sequence<C4>` with `typedef char C4[4]` stopped at `E0284`).

- **A numeric `@default` takes the member's type in generated Rust**
  (`zerodds-lang-rules`). A constant of a floating-point or fixed-point
  type is a value (`const float CF = 2.5; @default(CF) float f;` was
  refused as a `@default` it cannot evaluate); an integer on a
  `fixed<P,S>` is the decimal at the member's scale (`"1.00"`, it was the
  integer `1`); a `long double` default is computed as binary128 while
  generating and written as `zerodds_float128::Float128::from_bits(…)`,
  and a `long double` member's zero is `zerodds_float128::Float128::ZERO`
  by its crate (`Float128::ZERO` did not resolve).

- **Discovery asks the routing table once per destination, not once per pair
  of endpoints** (`zerodds-dcps`, projector #5561). Choosing among the UDPv4
  locators a peer announced cost a socket, `bind`, `connect` and
  `getsockname` per locator for every pair of a local and a remote endpoint
  matched; in a ring of 20 processes with 40 writers and 40 readers each,
  that was 43 % of all CPU samples. The answer is kept 5 s per destination.
  Measured on the Linux test host in that ring, CPU seconds of all
  processes until every endpoint matched: 19.7–26.8 before, 8.8–11.3 after;
  time until matched 2.2–2.7 s before, 1.28–1.39 s after (4 runs each).

- **`zerodds-record`, `zerodds-spy` and `zerodds-recorder-bridge` take the
  history a TRANSIENT_LOCAL writer keeps** (`zerodds-cli-common`
  `monitor_reader_configs`, `MonitorReader`). Their readers were VOLATILE,
  and a VOLATILE reader is sent nothing written before it matched (DDS 1.4
  §2.2.3.4); since `9351ab2d37c` the runtime holds to that, and a recording
  started after its writers lacked the samples written before (a measured
  topic went from 14 samples per recording to 0). A third
  reader, RELIABLE and TRANSIENT_LOCAL, matches the writers that offer
  TRANSIENT_LOCAL or more; a sample that reaches several readers is kept
  once, by writer GUID and sequence number. Test:
  `dcps_2_2_3_4_the_recorder_records_the_history_of_a_transient_local_writer`.

- **`@key ::m::T id;` parses: an annotation name ends at a `::` with white
  space before it** (`zerodds-idl-parse`; zero-objects/zero-dds#62). IDL 4.2
  rules (4) and (218) make the line ambiguous; it read as the annotation
  `key::m::T` and failed with "expected a declarator name". White space
  decides it, as in Cyclone DDS's `idlc` (`scan_scope`); `@ann::mark(7)`
  stays one name. The preprocessor keeps the source's white space between
  tokens in its expanded text, so the composed path decides the same way.

- **Generated Rust compiles for a keyed type with a non-key `char` array**
  (`zerodds-lang-rules`; zero-objects/zero-dds#63). The key-only read
  dropped the array as `let _ = r.read_array_n(...)?`, and with no field to
  give `N` rustc stopped at `E0284`. The dropped read now writes each
  dimension out (`read_array`).

- **An integer `@default` on a `float` or `double` member is a
  floating-point literal in generated Rust** (`zerodds-lang-rules`;
  zero-objects/zero-dds#64). `@default(1)` gave `f32_value: 1`, which does
  not compile (`E0308`); it gives `1.0f32`.

- **The skeleton `zerodds-corba-rust` generates for an operation that raises
  every user exception of its interface has no unreachable `_` arm.** The
  shared `{Interface}Error` match took a wildcard for the variants other
  operations raise even when there were none, and rustc's
  `unreachable_patterns` stopped the generated crate under `-D warnings`.

- **`DataWriterImpl.retainForDurability` of the Java binding has one doc
  comment.** A second `/**` above it was attached to nothing, and javac 23
  and later refuse that under `-Xlint` with `-Werror` (`dangling-doc-comments`).

- **In the RTI/CoreDX minimal camp, the announced and served minimal hashes
  agree with the registry** (`zerodds-types` `TypeInformation::from_registry`,
  `from_component`; `zerodds-dcps` TypeLookup replies). They were taken in
  the default camp.

- **The end of a group coherent set is checked against its members'
  first sequence number** (DDSI-RTPS 2.5 §8.7.6; `zerodds-dcps`, and through
  it `zerodds-c-api`). The end-of-coherent-set DATA of a group coherent set
  carries `PID_GROUP_SEQ_NUM`, `PID_GROUP_COHERENT_SET` and
  `PID_WRITER_GROUP_INFO`; `PID_COHERENT_SET`, where the writer's part
  began, is on each member. ZeroDDS read an end without it as "this writer
  wrote nothing into the set" and discarded every set of Dust DDS 0.17.0 as
  incomplete. Measured in the official dds-rtps workflow of the ZeroDDS fork
  and on the Linux test host: Dust 0.17.0 -> ZeroDDS `Test_CoherentSets_12`
  and `_21` `DATA_NOT_RECEIVED`, the subscriber reporting
  `subscriber.group_order.incomplete_set_discarded` 63 times in one run.

- **`begin_access` presents one cut of the group** (DDS 1.4 §2.2.2.5.2.8;
  `zerodds-dcps` `Subscriber`, `zerodds-c-api` `zerodds_sub_begin_access`).
  Under GROUP access scope with ordered or coherent access, a coherent set
  that became complete while the application read its readers one after the
  other inside one `begin_access`/`end_access` bracket reached the readers
  read after that moment and not those read before. Measured in the official
  dds-rtps workflow of the ZeroDDS fork, `Test_CoherentSets_12` and `_21`
  ZeroDDS -> ZeroDDS: `DATA_NOT_CORRECT`, topic `Square` with the first set,
  `Square1` and `Square2` with the first two, in one read. `begin_access` now
  releases what is complete and opens the access; nothing more is released
  until the last `end_access`. On the Linux test host the 40
  `Test_CoherentSets_*` and `Test_OrderedAccess_*` cases ZeroDDS -> ZeroDDS
  passed five times in a row, 200 of 200.

- **A writer removes its expired samples before every send** (DDS 1.4
  §2.2.3.16). The removal ran only on the housekeeping tick, which comes late
  under load, and a repair sent on receipt of an ACKNACK did not look at the
  lifespan at all; a repair of an expired sample delivered it after its
  expiry. Measured on the Linux test host, OMG dds-rtps `Test_Lifespan_0`
  ZeroDDS -> Connext 7.7.0: SN 13 and 14 sent again 300 ms after their source
  timestamp with a lifespan of 250 ms. Removed, a repair of them is a GAP.
  `Test_Lifespan_0`/`_1` ZeroDDS -> Connext under load: 19 of 20 green (1 of
  9 red before); the one left is projector #5518.

- **An OpenDDS reader's `TypeConsistencyKind` 2 reads as
  `ALLOW_TYPE_COERCION`.** OpenDDS numbers the kind one more than XTypes 1.3
  Annex D (`dds/DdsDcpsCore.idl`: `DISALLOW_TYPE_COERCION = 1`,
  `ALLOW_TYPE_COERCION = 2`), and its default reader announces `02 00 01 01
  01`. ZeroDDS read the unknown 2 as DISALLOW and dropped the three
  `ignore_*` flags after it, so a ZeroDDS writer called an OpenDDS reader of an
  assignable type inconsistent. The lenient decoder of the SEDP path reads 2
  as ALLOW, any other unknown value as DISALLOW, and keeps the flags; the strict
  `try_from_bytes` still refuses both. Measured on the Linux test host,
  dds-xtypes ZeroDDS -> OpenDDS 3.35.0-dev: 294 of 335 (234 before; CoreDX
  6.15.3 -> OpenDDS 291 in the official base), no case red that is green for
  CoreDX. OpenDDS -> ZeroDDS stays 231: OpenDDS reads the spec's 1 of a ZeroDDS
  reader as its DISALLOW, as it does for Connext, CoreDX and Cyclone readers
  in the base.

- **A peer's type that answers only in its COMPLETE form is resolved and
  decided.** A type missing under the identifier a peer announced is asked for
  under the COMPLETE identifier of the same TypeInformation as well, and the
  pair is decided by the complete identifier once that object and its closure
  are here; the assignability walk projects the pair down itself. XTypes 1.3
  §7.6.3.3.4 has a peer answer for any identifier it announced; Dust DDS
  0.16.0 files only COMPLETE TypeObjects, leaves a request for its MINIMAL
  identifier unanswered, and its minimal hash agrees with neither computation
  of projector #10338 C2. Measured on the Linux test host, every
  dds-xtypes case with the client of the OMG pull request, no flags: Dust
  0.16.0 335 of 335 in each direction (305 before); HDDS 1.3.0 335/335 both
  ways; CoreDX 6.15.3 332 and 335; Cyclone 11.0.1 328 and 321 with 7 declared
  deviations; Connext 7.7.0 307 both ways; OpenDDS 3.35.0-dev 231 and 234 —
  every red case Connext's, Cyclone's or CoreDX's in the official base, the
  OpenDDS pairs as in the GitHub run of 2026-11-07.

- **A TypeLookup request that names its own sender as the service is
  answered.** XTypes 1.3 §7.6.3.3.4 gives the `instanceName` as
  "dds.builtin.TOS." and "the DomainParticipant GUID" without saying whose.
  ZeroDDS names the server and answered only a request naming this
  participant or none (all zeros); Dust DDS 0.16.0 names itself, and its
  requests were refused, so Dust matched no ZeroDDS endpoint of a type it had
  to look up. A request naming its own sender is for no other service and is
  answered now. Measured: OMG dds-xtypes Dust -> ZeroDDS 258 cases red in the
  fork run of 2026-11-07; on the Linux test host with the change 305 of 335
  green in each direction, the 30 left a type ZeroDDS cannot obtain from
  Dust 0.16.0 (it files only COMPLETE TypeObjects and leaves the request for
  the MINIMAL identifier it announces unanswered). Filed as
  projector #10338 B10.

- **A participant pinned to an interface names it as its SPDP multicast
  device** (`IP_MULTICAST_IF`). It bound the sender to the pinned address
  only; Linux picks the multicast device by the source address, macOS by
  the route, so on macOS a participant pinned to 127.0.0.1
  (`ZERODDS_INTERFACE`) sent its SPDP and the wake-up datagram of its
  shutdown through the route's interface, and a receiver joined on
  127.0.0.1 got neither. Closing a socket does not wake its receive thread
  on macOS, so every shutdown waited out the SPDP multicast receiver's 1 s
  read timeout: 0.74–0.84 s per process, measured on a MacBook Pro in a
  ten-process chain. On macOS loopback a sender bound to 127.0.0.1 reached
  a receiver joined there with 0 of 200 datagrams without the option and
  200 of 200 with it. Where a platform refuses the option the sender binds
  as before and the event `discovery.spdp_multicast.sender_refused` says
  so.

- **The default PL_CDR1 reader takes either setting of the must-understand
  bit on `PID_EXTENDED` and `PID_LIST_END`**, as DDS-XTypes 1.3 §7.4.1.2.1
  has every reader do ("shall be robust to any setting of the
  FLAG_MUST_UNDERSTAND bit and accept the parameter nevertheless"). CoreDX
  6.15.3 closes a `@mutable` sample under XCDR1 with a bare `3f02`; the
  default reader refused it, and six OMG dds-xtypes cases with CoreDX as
  publisher ended in `DATA_NOT_CORRECT`. They pass now (Linux test host).
  Another `FLAG_IMPL_EXTENSION`, and a declared length rounded up to four,
  still need `wire.pl_cdr1_reading = tolerant`.
- **The OMG dds-xtypes client reads received samples under the run's
  `wire.pl_cdr1_reading`** and reports why a sample does not decode. Its
  codec took the specification's framing whatever the configuration said,
  so the setting `run_configs.sh` gives never reached the samples. Cyclone
  11.0.1's rounded PL_CDR1 length is a declared deviation under `-x 1` in
  `tests/interop/omg/vendor-deviations.tsv`, which gains an optional column
  for the harness arguments a row holds for.

- **Samples of an RTI Connext writer whose type ends in a one- or two-octet
  member were refused**: the reader held the payload against the writer's
  `dataMaxSizeSerialized` (DDSI-RTPS 2.5 Table 8.72) with the padding octets
  the encapsulation options count. DDS-XTypes 1.3 §7.6.3.1.2 puts them after
  the end of the serialized payload, and ZeroDDS' own writer announces the
  header and the data without them. Connext 7.7.0 announces 5 for
  `@final struct { uint8 x1; }` and sends 8 octets, three declared padding;
  OMG dds-xtypes, Connext as publisher: `struct_uint8_uint8` and seven other
  cases ended in `DATA_NOT_RECEIVED` in all four configurations and pass in
  32 of 32 runs (Linux test host). The refusal of a payload beyond the bound
  is no longer silent: it counts as SAMPLE_LOST (DDS 1.4 §2.2.4.1; it was
  marked irrelevant, which RTPS leaves out of the lost changes), and the
  event `reader.sample.oversize_refused`, once per reader and writer, names
  the bound.

- **A `shape_main` reader without `-b` is RELIABLE**, as in the reference
  client: OMG dds-rtps `srcCxx/shape_main.cxx` sets `reliability_kind =
  RELIABLE_RELIABILITY_QOS` in `ShapeOptions()` and applies it to the writer
  and the reader; only `-b` gives BEST_EFFORT. `shape_main` left the DDS
  default when neither `-r` nor `-b` was given, and the default of a
  DataReader is BEST_EFFORT: in the 39 suite cases whose subscriber names
  neither flag the ZeroDDS reader was the one best-effort endpoint.
  Measured: `Test_FinalInstanceState_1` CoreDX -> ZeroDDS red in both runs
  of the whole suite (the zero-objects fork of dds-rtps on GitHub, the Linux
  test host), green in 16 runs outside it (11 alone, 5 after
  `Test_FinalInstanceState_0`); in the red run no HEARTBEAT or ACKNACK of
  the user writer was on the wire and CoreDX never sent its four dispose
  DATA. After:
  each of the ten products (ZeroDDS included) -> ZeroDDS 39 of 39 for the
  39 cases, the whole suite CoreDX -> ZeroDDS 110 of 110, and HEARTBEAT and
  ACKNACK of the user writer on the wire. `-b` with `-r` is refused. Test:
  `reliability_is_reliable_unless_b_for_writer_and_reader`.

- **`zerodds-lint check` reports no error**
  (`docs/architecture/04_safety_by_architecture.md` §3.4): of the 40, 24 were a method named `expect` in `zerodds-wire`'s
  codec that returns a `Result` (now `require`); a `dyn` became a generic
  in `zerodds-wire`, `zerodds-sql-filter`, `zerodds-lang-rules` and
  `zerodds-derive`; six recursive functions state their depth. Two files
  carry an exception marker with the reason: the key holder's held
  members in `zerodds-wire` (`dyn`, XTypes 1.3 §7.6.8), and
  `encode_key_holder_be` of `zerodds-codec` (`panic!`, projector #5528).
- **A BEST_EFFORT DataReader with finite RESOURCE_LIMITS holds no more
  than them while the application does not take** (`zerodds-dcps`,
  `ReaderRoom`, DDS 1.4 §2.2.3.18, §2.2.3.19): past the limit, the thread
  that queued the sample takes the reader's channel into its cache, whose
  admission discards the oldest. Before, the channel kept every sample with
  its datagram until the application took. Measured on the Linux test host
  (`zerodds_perf`, BEST_EFFORT KEEP_ALL, `max_samples` 100 000, 1 KiB,
  15 s, the subscriber taking every 3 s): peak 310 MB instead of 6.88 GB;
  the receive thread admits each sample past the limit itself and no longer
  keeps up, 791 374 datagrams dropped by the kernel instead of 5 523
 . A RELIABLE reader is unchanged.
- **A DataReader with a full cache counted it again for every sample it
  admitted** (`zerodds-dcps`, `DataReader` admission, DDS 1.4 §2.2.3.19
  RESOURCE_LIMITS `max_samples`): the count of samples with data is now
  taken once per run under the cache lock and kept up to date. Measured on
  the Linux test host (`zerodds_perf`, BEST_EFFORT KEEP_ALL, `max_samples`
  100 000, 1 KiB, 4 s at 600 kS/s): before, 1 199 631 of 1 500 473 samples
  taken, a 22 s stall and 80.7 % of the subscriber's CPU in the admission;
  after, 2 395 136 of 2 395 136, the admission 3.4 %. Over 15 s the
  subscriber had run into an 8 GB limit; now 9 148 976 of 9 149 184 samples
  arrive. A `take` of the full cache no longer takes 47 s.
- **A RELIABLE writer sent changes again that no reader had asked for.**
  An ACKNACK whose SequenceNumberSet was empty requested every change past
  its base (`ReliableWriter::handle_acknack_window`), also the changes still
  on their way to the reader; DDSI-RTPS 2.5 Table 8.66 T8 requests what the
  set names and nothing else. Each ACKNACK that answered a HEARTBEAT while
  samples were in flight sent them all again, with a HEARTBEAT that drew the
  next ACKNACK. Measured on the Linux test host with `zerodds-roundtrip`
  (`tput-pub`/`tput-sub`, RELIABLE, KEEP_ALL, 64 KiB, 5 s,
  `reader.heartbeat_response_delay_ms` and `writer.nack_response_delay_ms`
  0), loopback capture: before, 816 samples (0.158 kS/s), 239 998
  datagrams, 6.98 GB of UDP payload, each DATA_FRAG sent 130 times on
  average and at most 234 times, 4.67 ms of CPU per sample at the reader;
  after, 76 240 samples (15.2 kS/s), 287 590 datagrams, 5.72 GB, each
  DATA_FRAG 1.23 times on average and at most 3 times, the repeats asked for
  by NACK or NACK_FRAG, 74 µs per sample. Test:
  `crates/rtps/src/reliable_writer.rs::tests::rtps_8_4_9_2_an_acknack_with_an_empty_set_requests_no_change`.

- **A nested key member's KeyHash in the Rust code of `zerodds-build` and
  in `derive(DdsType)`** (DDS-XTypes 1.3 §7.6.8 step 3). A struct or union
  inside a key holder was written by its data codec, with its DHEADER, its
  EMHEADERs and its non-key members: `@key Inner who` over an
  `@appendable Inner { long x; string<8> tag; }` gave the holder
  `00 00 00 0a 00 00 00 03 …` where the specification and
  `zerodds-wire-codec` give `00 00 00 03 …`; over a `@mutable` nested
  type with its own key the holder carried every member. Each aggregate
  inside a key holder is now its own holder: `@final`, its key members
  alone when it declares any (`encode_key_holder`/`decode_key_holder` in
  the generated code, `HolderPlan` in `zerodds-codec`). The KeyHash of
  such a type changes; a type whose nested key members are `@final`
  structs without own keys keeps it. Test:
  `crates/zerodds-build/tests/dds_type.rs::xtypes_7_6_8_a_nested_key_member_is_its_own_final_key_holder`.

- **The generated key-holder reader of a type with a struct-typed key
  member refused every holder.** `key_members_with` names the key members
  of the nested struct too; the reader looked each of them up as a member
  of the outer type, found none and generated a reader that refuses
  (`a key holder with a member this emitter cannot read`). It reads only
  the type's own members now, the nested ones with their struct
  (`crates/lang-rules/src/encode.rs`). Found by the equivalence tests of
  `derive(DdsType)`, which read a struct-typed key back on both routes.
  Test: `crates/zerodds-build/tests/dds_type.rs::xtypes_7_6_8_a_struct_typed_key_member_is_read_back_from_the_key_holder`
  (integration-codegen-build).

- **One simple type name in two IDL modules compiles through `zerodds-build`**
 . The constants of `type_objects_<unit>` and
  `type_identifiers_<unit>` were named after the type's simple name in one
  flat module, so `module v1 { struct Part … }; module v2 { struct Part … };`
  gave `pub const Part` twice and `error[E0428]`. Each constant now sits in
  one `pub mod` per IDL module, as the type does
  (`type_objects_<unit>::v1::Part`); a constant of a type at file scope
  keeps its path. Tests:
  `crates/zerodds-build/tests/reported_issues.rs::idl_4_2_7_5_2_one_simple_name_in_two_modules_is_two_constants`,
  and `crates/zerodds-build/tests/dds_type.rs::xtypes_7_2_3_a_nested_appendable_type_reads_a_newer_and_an_older_writer`,
  which now builds a crate around `v1::Part` and `v2::Part`.

- **The generated Rust decoder of an `@appendable` struct steps over the members a newer writer appended** (`crates/lang-rules/src/encode.rs`, `decode_in_plan_order`). Under XCDR2 it stopped after its own last member; a type nested in another then read the enclosing type's next member out of the unknown ones, with no error. Measured with `EvoOld { PartOld piece; long tail; }` reading the bytes of `EvoNew`, whose `PartNew` has a third member `short c = -3`: `tail` came back as 65533 instead of 42. The reader now moves to the DHEADER's end, which also refuses a reader that read past it, as the other columns do (`emit/decode.rs`, `close_delimiter`). Tests: `crates/zerodds-build/tests/dds_type.rs::xtypes_7_2_3_a_nested_appendable_type_reads_a_newer_and_an_older_writer` (both directions), `crates/lang-rules/tests/codec.rs::xtypes_7_2_3_an_appendable_reader_steps_over_the_members_a_newer_writer_appended`.

- **`speed-async-write` measured a tree no pipeline had built for it**:
  after a failed `speed-build` it ran `perf_targets` in the speed store's
  checkout of an earlier pipeline and passed (weekly run 9186, job 231135);
  it refuses now without this pipeline's build, as the measuring steps do.

- **`runtime_drop_threads` (zerodds-dcps) counted the lease heartbeat
  thread as one of the runtime's**: the thread names itself once it runs,
  and under load it still carried the process's name in the test's
  snapshot (job 231306). Threads are told apart by task id.

- **`zerodds-lint` and `rustdoc` on `zerodds-types`**: a `&dyn Fn` in a
  SAFE crate and an intra-doc link read from "[its]" in a quotation, both
  red in weekly run 9186 (jobs 231200, 231202).

- **A TypeLookup reply reaches the Cyclone DDS reader that asked for it.**
  The TypeLookup service of `zerodds-dcps` sent a written request or reply
  and the HEARTBEATs of its tick after it had released the transport, so a
  HEARTBEAT could announce a reply before its DATA left. Cyclone DDS 11.0.1
  starts a VOLATILE reader at a writer's first HEARTBEAT and dropped the
  reply; the match it had deferred on the writer's type never came
  (`vendor-live-dispose-bridges` red in pipeline 9149; the Cyclone test of
  `zerodds-zenoh-bridge`'s `dispose_reaches_a_foreign_reader` failed 8 of
  300 times with Cyclone's trace, pipeline 9171). Both now send while the
  transport is held: 0 of 490 runs with the trace and 0 of 469 without
  (pipelines 9176 and 9177), and the five TypeLookup tests against Cyclone
  of `cyclone_live_type_lookup` pass.

- **The Java PSM counts the endpoints of other processes in
  SUBSCRIPTION_MATCHED and PUBLICATION_MATCHED** (DDS 1.4 §2.2.4.1).
  Both statuses counted the endpoints of their own process
  only: a writer or reader matched over SEDP was in
  `getMatchedPublications`/`getMatchedSubscriptions` and not in
  `current_count`, `total_count` or the change counts, and no listener was
  told of it. The RTPS participant reports every match and its end
  (`RtpsParticipant.MatchListener`: SEDP match, lease expiry, ignore, no
  common representation) in order on a thread of its own, and
  `DataReaderImpl`/`DataWriterImpl` count and report them as they do the
  endpoints of their own process. `tests/integration/tests/bindings_ffi.rs`
  checks both sides against a Rust writer and a Rust reader, the match and
  its end by `ignore_publication`/`ignore_subscription` (job
  `integration-java-psm`); the Java subscriber of zerodds-ffi-loader-1.0 §5
  waits on SUBSCRIPTION_MATCHED again.

- **The dds-chat tutorial writes XCDR2 as DDS-XTypes 1.3 gives it.** Its
  three `@appendable` types were written with `unsigned long long` aligned
  to eight under the header CDR2_LE, beside a non-standard "XCDR1-Compact"
  form, and the fixtures came from the Rust port's own codec. Every port
  (Rust, C++, C#, Java, Python, TypeScript, Dart) now writes D_CDR2_LE with
  the padding count in the options, the DHEADER, members aligned to at most
  four and the `<is_present>` octet of an optional member;
  `shared/fixtures/fixtures.py` derives the fixtures from the rules. Over
  DDS the writers are declared appendable and offer XCDR2, and hand the
  runtime the stream after the header (the C-API ports put the tutorial's
  own header into the payload before, so the wire carried two). The Flutter
  loader declares the fourth parameter of `zerodds_reader_take`. Chapter 10
  implements the current `AccessControlPlugin`, which the tutorial crate
  had not compiled against; its lock files are current.

- **idl-lower: the two readings of an omitted annotation member, and an
  `any` member.** An annotation applied without a value for a member that
  declares no default is refused under `--strict`, as OMG IDL 4.2
  §7.4.15.4.2 requires, and read with a warning otherwise, as DDS-XTypes 1.3
  §7.3.1.2.5 gives it (it was accepted silently in every mode). An
  annotation member of type `any` (IDL 4.2 rules 223, 224) is read with a
  warning, as DDS-XTypes 1.3 §7.3.1.1.1 asks for a construct outside its
  profile; it was refused.

- **`zerodds-ts-wasm` speaks the binary frames of zerodds-ws-bridge-1.0**
 . Its WebSocket transport sent JSON messages
  (`{"op":"subscribe","topic"…}`, `publish` with base64 data) the daemon
  `zerodds-ws-bridged` does not have, and waited for a `notify` it never
  sends, so the browser DCPS client exchanged no sample with a bridge. It
  opens a connection per topic on the topic's path (§4.2, the slug of
  §5.1), sends and reads the frames of §4.3 (`ZDB1`, flags, encapsulation
  header, payload), takes the byte order from the header and the instance
  state from the flags, and keeps the daemon's `error` messages (§4.4). The
  base64 helpers are gone from the package's exports.

- **Every test that binds a socket leases its DDS domain**.
  `simulation_clock_e2e` ran on domain 93 with fixed GUID prefixes,
  `participant_config_user_data` on 173, and about 230 call sites in
  `zerodds-dcps`, `zerodds-c-api` and `zerodds-dcps-async` on literal
  domains, which the same test on another host of the LAN shares at the same
  time. `domain_hygiene` follows a literal through a `let`, a `const` or
  `static` and a helper that forwards it, for the factory,
  `DcpsRuntime::start` and the six C entry points, and takes 0.75 s instead
  of 2.6 s on the CI runner host (pipelines 9094 and 9051).

- **The tests of `zerodds-dcps` that start a `DcpsRuntime` shut it down on
  their own thread** (projector #5557). 27 of its 1583 test processes ended
  with threads of a runtime still running; none does now (pipelines 9094
  and 9113), and the five weekly coverage jobs had no negative line count in
  three runs (pipelines 9114, 9117, 9124).

- **The destroy test of `zerodds-c-api` checks what destroy promises since
  the runtime's threads hold it weakly**: the caller's clone is the only
  strong reference left and the threads end. It asserted more than two
  strong references and failed since `6c018d1662a` (job 230640).

- **The Node and TypeScript runtimes wrote PID_EXTENDED without the
  must-understand bit by default.** Their `PL_CDR1_DEFAULT` used no PID flags;
  `zerodds_wire::PlCdr1Framing::DEFAULT` and the other 18 runtimes set the
  bit on the extended marker and on the sentinel, which is what Cyclone DDS
  recorded (`017f0800`). Found by the new self-test vector of
  `write_pid_extended`. A generated codec passes its framing and was not
  affected.

- **F#: `ReaderSave`/`ReaderRestore` did not carry the reader's status**, so
  a refusal inside a counting pass outlived the restore. `ReaderMark` carries
  it now, and `ReaderClearDiscard` returns whether it cleared.

- **The reliable end-to-end tests of the endpoint SDKs use generated code**
 . All 21 `crates/endpoint-e2e/tests/*_reliable.rs` build
  their app from the `Ping` the language's generator writes from the IDL of
  `crates/endpoint-e2e/src/codegen.rs` and the SDK's reliable writer, and
  `assert_reliable_pings` reads every delivered body by the IDL's XCDR2
  layout. The Rust app's generated codec is committed
  (`crates/endpoint-e2e/tests/generated/pingpong_rust.rs`) and held to the
  generator's output.
  `endpoints/c/test/reliable_udp_app.c` and `endpoints/ocaml/reliable_app.ml`,
  the former senders that nothing builds any more, are removed.

- **The test `transient_backend_restore_keys_and_times_history_and_serves_every_late_joiner_once`
  of `zerodds-dcps` raced the runtime's own tick**. It
  ticks the writer itself and looks at a reader proxy between a match and
  its own tick; a tick of the runtime's scheduler in between pushed the
  history to the new reader, and the proxy's `highest_sent_sn` read 4
  instead of 0. Red on Windows in the weekly run 9037 (job 230275). On the
  Linux test host 7 of 300 runs failed on `b1999073f5b` and 4 of 300 on
  `3be7f0f9a81`, before `6c018d1662a`; with a pause of 300 ms after the
  second match every run failed on both. The test starts its runtime with
  `external_tick` now, so no tick but its own runs: 300 of 300 runs pass,
  with the pause 5 of 5.

- **The integration pillar's nextest steps reach GitLab's test report.**
  nextest writes its JUnit file below the workspace's `target/nextest`, not
  below `CARGO_TARGET_DIR`, where `ci/run_integration.py` looked; no job of
  the pillar had a JUnit report (pipeline 8967).

- **`zerodds-types`: a plain collection of a plain collection of a hashed
  type said `EK_BOTH` in its header.** XTypes 1.3 §7.3.4.6.1 gives
  `EK_BOTH` to a collection whose element (and key) identifier is fully
  descriptive; `from_ast`, the minimal projection and the TypeObject v1
  conversion gave it to every element that was a plain collection, so
  `sequence<sequence<S>>` had a TypeIdentifier no other implementation
  computes (CycloneDDS writes `EK_COMPLETE`, case `sequence-nested-struct`).
  `TypeIdentifier::is_fully_descriptive` decides it in all three.

- **`zerodds-dcps`: a participant that sends no multicast stops without
  waiting a second**. `DcpsRuntime::shutdown` woke its
  receive threads with a datagram to their own sockets, and the one to the
  SPDP multicast group went out only where the participant sends multicast:
  with `discovery.no_multicast`, or not yet enabled, the thread of the SPDP
  multicast socket waited out its 1 s read timeout, and so did every
  deletion of such a participant. The shutdown now also closes the receive
  sockets: `UdpTransport` implements `Transport::close`, which shuts the
  read side down and on Linux wakes a thread waiting in it at once (sending
  stays possible, the SPDP departure still goes out). A layered user
  transport ends a waiting receive on `close` as well. On the Linux test
  host the 145 tests of `zerodds-dcps --features security` took 118.0 s, 49
  of them 1.0 to 1.1 s each, and take 57.8 s now, none of them in that
  range.

- **`zerodds-dcps`: `delete_participant` returned while a listener of the
  participant was still running.** The thread that calls the status
  listeners was told to stop and not waited for; it is joined now, so a
  listener call in progress has returned when the deletion returns and none
  follows. A thread of the runtime that ends up deleting its own
  participant (a listener that deletes it) joins every thread but itself.
  `participant_deletion_threads.rs` checks it, and on Linux that every
  thread the participant started has ended.

- **`vendor-live-corba-tao` is back.** The TAO 2.5.24 clients of
  `zerodds-corba-dds-bridge`'s `tao_e2e` ended with `SIGSEGV` in the interop
  image: its open-file limit is 1073741816, TAO sizes its tables by it and
  the client's transport cache was not allocated (gdb: `bind_i` of
  `TAO::Transport_Cache_Manager_T`, pipeline 8912, job 229335). With
  `ulimit -n 1024` both tests pass (pipeline 8916); the test now starts the
  TAO programs that way, the job runs them weekly again (pipeline 8917, job
  229347: 2 tests in 18.3 s), `zerodds-corba-bridge-1.0` §10 and §12.3 cite
  them.

- **`bench-regression` passed a cell that measured nothing.** A ping
  without an echo ends at its maximum runtime with an empty histogram whose
  quantiles read 0; the SHM cells stood at 0.00 µs as OK (pipeline 8827).
  The gate counts the samples now and fails a cell with fewer than half of
  them (SETUP_FAIL): the SHM cells get 0 of 30 000 (pipeline 8888).

- **The Gradle plugin of `build-integration/java-gradle` did not compile.**
  Its Kotlin used `it` in `Action` lambdas, which `kotlin-dsl` gives their
  argument as the receiver; it had never been built (its README said so).
  Built with Gradle 8.10.2 in `merge-java-gradle`, and the sample holds the
  octets of its generated type to DDS-XTypes 1.3 §7.4 instead of round-tripping
  it; the sample compiles for Java 17 with the JDK Gradle runs on instead of a
  toolchain of a fixed version.

- **`zerodds-dcps`: LIVELINESS_LOST of a new writer comes when its lease
  runs out.** Registering a user writer did not wake the scheduler's
  housekeeping pass; with nothing pending before, a silent MANUAL_BY_TOPIC
  writer was counted up to 250 ms (the pass's idle park) after its lease ran
  out (DDS 1.4 §2.2.4.1). Found by the first run on Linux arm64.

- **`rmw-zerodds-shim` and `zerodds-opcua-bridge` keep the header of a
  sample's type.** The shim handed every taken sample (and every service
  request and reply) on under a header rebuilt from the XCDR version and
  the byte order, PLAIN_CDR2 also for a sample that came as D_CDR2 or
  PL_CDR2; the OPC UA bridge wrote its XCDR2 bodies without an XCDR2
  offer and under the header of a `@final` type whatever the topic type
  was (DDS-XTypes 1.3 §7.6.3.1.2, Table 60). `zerodds-dcps`'s
  `SampleOrigin` and the C API's `ZeroDdsSampleOrigin` carry the
  representation identifier of the header for that; the shim takes it from
  there, the bridge sets the writer's offer and extensibility from the
  topic type.

- **`zerodds-opcua-pubsub`: a DataValue writes each timestamp followed by
  its picoseconds.** OPC 10000-6 Table 27 orders the fields Value, Status,
  SourceTimestamp, SourcePicoseconds, ServerTimestamp, ServerPicoseconds;
  the encoder and the decoder put both timestamps before both picosecond
  fields, so a DataValue with picoseconds and a server timestamp went out
  and was read with the fields swapped. Found by
  `uacs_5_2_2_17_a_data_value_is_its_mask_and_the_fields_in_the_order_of_table_27`.

- **`zerodds-opcua-pubsub`: the AES-CTR counter block starts at 1.** The
  BlockCounter of the counter block KeyNonce ‖ MessageNonce ‖ BlockCounter
  was 0 for the first block; OPC 10000-14 §7.2.4.4.3.2, Table 157, and
  RFC 3686 §4 start it at 1, so every encrypted payload of PubSub-Aes128-CTR
  and PubSub-Aes256-CTR used the keystream of another implementation shifted
  by one block. Found by the RFC 3686 test vectors #1 and #7.

- **`zerodds-opcua-pubsub`: UADP discovery messages carry the SecurityHeader
  and the ProbeType.** OPC 10000-14 §7.2.4.6.3 and §7.2.4.6.12.1 set the
  SecurityHeader bit of ExtendedFlags1 for discovery announcements and
  probes; the header was missing, and a probe went out without its
  ProbeType (Table 178) before the InformationType. Both now follow Tables
  168 and 178 to 180; a signed or encrypted discovery message is refused on
  decode.

- **`zerodds-opcua-bridge`: a PubSub publisher sends the connection's
  `publisher_id`.** The WriterGroup took the default
  NetworkMessageContentMask, which does not name the PublisherId, and the
  configured `opcua.pubsub.connections[].publisher_id` never went out
  (OPC 10000-14 §7.2.4.4.2 Table 154); a Subscriber that filters by
  PublisherId (§6.2.9.1) did not match the bridge. Found by the contract
  test with `zerodds-opcua-pubsub`.

- **`zerodds-webdds-bridge`: a type a peer answers at once is no longer
  missed.** `TypeRegistry::resolve_named` read the generation of the
  TypeLookup registry after it sent `getTypes`; a reply that landed in
  between was counted already, the generation did not move again, and
  `create_topic` of an unconfigured type ended in "never resolved via
  TypeLookup within the bound" with the type in the registry (merge
  pipeline 8660, `create_topic_resolves_an_unconfigured_type_via_type_lookup`).
  The generation is read before the first look into the registry, and the
  request, one datagram, is sent again every 500 ms until the reply is in.

- `zerodds-record` records a dispose with unregister of one instance
  (DDSI-RTPS 2.5 §9.6.4.9, the D and U bits of a status info) as two
  entries, `NotAliveDisposed` and then `NotAliveUnregistered`; it recorded
  the unregister alone and the dispose was lost.

- **What the integration pillar found in the services and bridges.**
  `zerodds-durability-service`'s replay writer offered TRANSIENT_LOCAL, so
  a late TRANSIENT or PERSISTENT reader never matched it (DDS 1.4
  §2.2.3.4); it offers PERSISTENT. `zerodds-mqtt-bridge` published the CDR
  bytes without the encapsulation header and wrote a received header into
  the sample (zerodds-mqtt-bridge-1.0 §4.2). `zerodds-websocket-bridge`
  sent JSON text frames to every client and read binary frames as text; it
  sends binary `ZDB1` frames unless the client asks for
  `zerodds-ws-bridge-1.0+json` (§4.1, §4.3). `zerodds-grpc-bridged` refused
  the §3 keys `dds_type`, `grpc_package` and `qos`, answered `Subscribe`
  with one sample instead of a server stream, let two streams of one topic
  split its samples, and carried `cdr_payload` without its header (§3,
  §4.3, §4.4); every `Subscribe` stream now has a DataReader of its own.
  `zeroddsConfig.cmake` refused every consumer of an SDK built without
  idlc. The Nim reliable endpoint dropped ACKNACKs and ended at its 20 s
  safety valve.

- **`zerodds-routing-service` reads and forwards a sample in the format and
  byte order of its encapsulation header (DDSI-RTPS 2.5 §10.5).** The filter
  and the transform read every body little-endian, so a filter over a
  `CDR_BE` sample compared swapped values, and the output writer framed a
  forwarded body by its XCDR version alone: a `D_CDR2_BE` or `PL_CDR2_BE`
  body went out under `CDR2_LE`. A route, a relay route included, now gives
  its output the input's representation identifier (XCDR version, plain,
  delimited or parameter list, byte order); a transformed body is written
  in the input's byte order. A body a flat shape does not describe (a
  parameter list, or a DHEADER the shape does not expect, DDS-XTypes 1.3
  §7.4.3.4) is refused and counted as an error instead of read at wrong
  offsets. `SampleProcessor::process` takes the identifier and returns a
  `Processed`.

- **What the contract tests with `zerodds-dcps` found in its consumers.**
  `zerodds-durability-service` told its own replay samples apart by the
  writer's entity handle, which no `SampleInfo` carries; it takes
  `publication_handle()` (DDS 1.4 §2.2.2.5.5). `zerodds-mq` and
  `zerodds-monitor` end their participants with `shutdown()`, so the peers
  get the SPDP departure instead of waiting for the lease. The Python
  binding documented a listener mask of 0 as every status; it is none, as
  in `zerodds-dcps`.

- **What the contract tests of the core crates found in their consumers
  (projector #5601, "Crate tier").** `zerodds-opcua-bridge` gave an
  unbounded sequence or map the bound 4294967295 (`LENGTH_UNLIMITED`,
  DDS-XTypes 1.3 §7.5.2.4.2), so the gateway announced ArrayDimensions
  `[4294967295]` instead of `[0]`, and it now enables the `dynamic` feature
  of `zerodds-types` it uses (as do `zerodds-record`, `zerodds-spy` and
  `zerodds-webdds-bridge`); `zerodds-corba-cos-transactions` wrote a
  non-nil IOR after another one without the alignment of CORBA 3.3 part 2
  §9.3.1.1; `zerodds-corba-interop`'s `decode_string_body` returns the
  error of a body that is no string instead of an empty one. Dependencies
  nothing in a crate's shipped code used are gone or moved to the
  dev-dependencies (`zerodds-wire` of `zerodds-wire-probe`,
  `zerodds-discovery` of `zerodds-admin`, `zerodds-types` of the CoAP, MQTT,
  WebSocket and CORBA bridges and of `zerodds-cli-common`,
  `zerodds-wire-codec` of `zerodds-recorder-decode`).

- **`chaos-clock-skew` drifts from elapsed time.** `CHAOS_CLOCK_DRIFT_PPM`
  used the time since the epoch scaled by 1e-9: 100 ppm was a fixed jump of
  about 176 s. The drift now accumulates from the first intercepted call
  (`elapsed_ns * ppm / 1e6`) in both `clock_gettime` and `gettimeofday`
  (`302e6aad1d0`).

- **The arm64 `zerodds-dev` package carried x86-64 static libraries.**
  `assemble-debs.sh` built the SDK for the host; it now cross-builds for
  `--target` and checks every `.a` against the package architecture
  (`de738d7e0c1`).

- **docs.rs could not build `zerodds-c-api` and `zerodds-bench-suite`.**
  The build script of `zerodds-c-api` rewrote `include/zerodds.h` on every
  build; docs.rs builds in a read-only source directory and the write
  failed (os error 30). The build scripts of `zerodds-c-api` and
  `rmw-zerodds-shim` skip the header under `DOCS_RS` and write it only when
  it changed. The binary-only tools (`zerodds-idlc`, `-replay`, `-admin`,
  `-recorder-bridge`, `-xmlc`) link their documentation to zerodds.org
  (`8dec7db570c`).

- **No `.rpm` for aarch64.** `publish-rpm.yml` built x86_64 only; aarch64
  is built natively on an arm64 runner (`01cee6e5cfe`).

- **No `zerodds-core` RPM could be installed.** `libzerodds.so` has no
  SONAME, so the package required `libzerodds.so()(64bit)` (from the
  `libzerodds.so` link) and provided only `libzerodds.so.1.0.0()(64bit)`.
  The spec sets the SONAME `libzerodds.so.1` (`4e52e463515`).

### Removed

- **BREAKING (`zerodds`): the feature `build` and the module
  `zerodds::build`** (GitHub #80; projector arc 40, K2, decision #16859).
  `zerodds-build` runs in `build.rs` only, and the facade named it as a
  second, build-time dependency (`zerodds = { default-features = false,
  features = ["build"] }` under `[build-dependencies]`). A crate names
  `zerodds-build = "…"` under `[build-dependencies]` and calls
  `zerodds_build::Config`; `runtime_path("::zerodds")` is no longer needed
  for a manifest that names `zerodds` alone (Added, above). Gone with it:
  the optional dependency, the feature in `[package.metadata.docs.rs]` and
  in the feature run of `[package.metadata.crate-tier]`, and the contract
  target `tests/contract_build.rs`; what it held besides the identity of the
  re-export (one module per unit, the paths of `runtime_path("::zerodds")`)
  the tests of `zerodds-build` hold (`src/lib.rs`, `tests/runtime_path.rs`).

- **`zerodds-dlrl`: the modules `relationship`, `subscription` and `query`**,
  `metamodel::{ClassMetamodel, MultiAttributeMetamodel, MonoRelationMetamodel,
  default_mapping, CacheAttachmentState, CacheMode}`,
  `mapping::CellType::ExternalKey` and `rows::RowError::NoOidKey`; replaced
  by `model`, `mapping`, `cache` and `criterion` (`dlrl-1.2`).
- **`zerodds-corba-interop`: `tests/codegen_roundtrip.rs` and
  `tests/valuetype_wire.rs`**, which checked the generated stub against the
  generated skeleton and the value codec against itself (the cross-ORB tests
  and the octets of `value_wire` check the same against omniORB, TAO and
  JacORB), and `competitors/run_interop.sh`, `run_suite.sh` and
  `build_tao_naming_service.sh`.

- **`tests/cross_lang_live` and the step `cross-lang-live` of
  `tools/interop-gate`**. The six scripts printed `PASS`
  without starting a publisher or reading a sample. A subscriber of a
  binding over `libzerodds` against a Rust publisher in another process is
  still missing; the binding jobs of `crates/endpoint-e2e` check the
  endpoint SDKs over DDS-XRCE, not these bindings.

- **`zerodds-corba-dds-bridge`: the six library modules no code used**
  (`locate`, `notify`, `qos_translation`, `servant`, `sync`, `wire`).
  The daemon implements LocateRequest, the request, reply
  and notify mappings and the QoS of `zerodds-corba-bridge-1.0` §4.3, §4.4,
  §4.7 and §6 in `bridge_daemon`; the modules described designs the spec
  does not have. Their 24 tests and the 6 of `mapping` checked the code
  against itself; `mapping` stays, the dds-chat tutorial and the
  dds-warehouse demo describe their mappings with it.

### Changed

- **BREAKING (`zerodds-dcps`): the `RuntimeConfig` fields that follow a
  dialect or the lease are `Option`s, resolved where they are used**
  (GitHub #79; projector arc 40, K1). `RuntimeConfig { codec_dialect:
  Dialect::Cyclone, ..RuntimeConfig::from_standard_paths().unwrap() }`
  moved only the numbering of union branches: the loader had already
  resolved the fields that follow `wire.codec_dialect`, so the MINIMAL and
  COMPLETE identifiers of a `derive(DdsType)` type stayed the
  specification's while `ZERODDS_CODEC_DIALECT=cyclone` gave `idlc`'s. Now
  the loader keeps a field without its own setting at `None`, and the
  method of the same name resolves it where the runtime reads it; a field
  set to `Some(..)` wins over the dialect. Changed fields:
  `minimal_type_flags_kept`, `key_must_understand_declared`,
  `component_hash_without_dheader` and `component_dependents_as_members`
  (`bool` to `Option<bool>`) and `hash_id` (`HashIdForm` to
  `Option<HashIdForm>`), which follow `codec_dialect` and give
  `type_object_form()`; `key_must_understand` (`KeyMustUnderstand` to
  `Option<KeyMustUnderstand>`) and `non_final_writers_offer_xcdr2` (`bool`
  to `Option<bool>`), which follow `codec_dialect` and `rtps_dialect`;
  `rtps_behaviour` (`BehaviourTable` to `Option<BehaviourTable>`; the method
  returns `Cow<'_, BehaviourTable>`), which follows `rtps_dialect`; and
  `spdp_period` (`Duration` to `Option<Duration>`), which follows
  `participant_lease_duration` (at most a third of it, 30 s at most). New
  field `rtps_dialect: RtpsDialect`, the value of `wire.rtps_dialect`
  (`MaximallyInteroperable` where it is unset or unknown): the dialect
  could not be read back from the table, because `opendds` and
  `maximally-interoperable` have the same one. Unchanged:
  `data_representation_offer` is resolved when the settings are read,
  because `xtypes.beta` is no field, and where `wire.data_representation_offer`
  is set the loader sets `non_final_writers_offer_xcdr2: Some(false)`; an
  offer set in code (`ros_defaults()`, the C API's ROS profile) leaves the
  dialect's XCDR2 for writers of non-final types in place.
  `DomainParticipant::set_minimal_type_flags_kept` works as before.
  Migration: write `spdp_period: Some(d)`, `key_must_understand: Some(k)`
  and so on where a field is set; read the resolved value with the method
  (`config.spdp_period()`, `config.key_must_understand()`); a dialect set in
  code no longer needs the fields that follow it set beside it. Updated in
  this repository: the struct literals and reads in `crates/dcps`,
  `crates/dlrl`, `crates/dds4ccm`, `crates/py`, `crates/zerodds`,
  `tests/integration`, `tools/omg-shape-main`, `tools/omg-xtypes-test-main`,
  `examples/tutorials/dds-chat`, `documentation/03-configuration/runtime-config.md`
  and `website/topics/dev-install/index.html`; the runnable examples of
  `zero-dds-snippets` that set `spdp_period` are outside this repository.
  Docs: `docs/doc-map/interop-and-dialects.en.md` §6.1 (and the German
  sibling). Tests (written, not run on the development host):
  `crates/dcps/tests/runtime_config_follows_dialect.rs`
  (`github_79_a_codec_dialect_set_in_code_resolves_as_the_setting`,
  `github_79_an_rtps_dialect_set_in_code_resolves_as_the_setting`,
  `github_79_a_lease_set_in_code_moves_the_spdp_period_as_the_setting`,
  `github_79_a_field_set_explicitly_wins_over_the_dialect`,
  `github_79_a_struct_update_announces_the_identifiers_of_the_setting`),
  and the runtime's own tests read the fields as `None` where only a
  dialect is set.

- **`zerodds-transport-tcp`: a connection that a thread reads is judged closed
  by that thread's flag, without a look at the socket before every write**
  (ZeroDDS TCP Transport 1.0 §5.1; projector arc 39, #15996, decision
  #16022). The `recv` with `MSG_PEEK` before each write of such a
  connection cost about 1.4 µs per roundtrip of 4096 octets on the Linux
  test host (TCPv4/4096 +10.2 % against rc.7 with it, +6.1 % without, four
  rounds) and saw only a close that had arrived but that the reading
  thread had not read yet. Such a close is now seen by the following send:
  a frame written in between is lost with `Ok` and the connection counted,
  as a frame written before the close arrived already was. A connection
  that no thread reads is looked at as before. §5.1 of the specification
  says when this side has seen the close.
- **BREAKING (`zerodds-derive`): a union of `derive(DdsType)` names its
  discriminator** (GitHub #82 by Carlo Corradini; projector arc 39, K13).
  An enum whose variants carry data and whose `#[dds(…)]` named no
  `discriminator` was a union over `i32`, `switch (long)`. Now it does not
  compile: "a union names the Rust type of its discriminator:
  `#[dds(discriminator = "…")]`, an integer, `bool`, `char` or a derived
  field-less enum; IDL declares no union without it (`union U switch
  (<switch_type_spec>)`, IDL 4.2 §7.4.1.4.4.4.2)", at the enum's
  identifier. IDL 4.2 §7.4.1.4.4.4.2, rule (50), `"union" <identifier>
  "switch" "(" <switch_type_spec> ")"`, has no union without the type of
  its discriminator. A field-less enum without the item is an IDL `enum` as
  before. Migration: `#[dds(discriminator = "i32")]` is the type as it was,
  with the same IDL, `TypeObject`, `TypeIdentifier` and octets. In this
  repository three unions named none and now say `discriminator = "i32"`:
  `Counted` in `crates/codec/tests/derive_union_generic_borrowed.rs`,
  `Flex` (in the derived items of the IDL comparison) and `Either` in
  `crates/zerodds-build/tests/dds_type.rs`; no example, README, website or
  documentation snippet had one. The generators from IDL to Rust
  (`zerodds-build`, `zerodds-idlc generate --lang rust`, `crates/lang-rules`)
  write no `derive(DdsType)`: their Rust union takes its discriminator's
  type from the IDL's `switch` (`rust_union.rs`, `adapter/cst.rs`), so
  they do not change. Tests (written, not run on the development host):
  `crates/derive/src/lib.rs` `a_union_without_its_discriminator_is_refused_at_its_identifier`
  (the issue's enum and five others, with `key`, `nested`, a `default`, a
  `no_member` variant, a type parameter, a lifetime and `codec = "manual"`:
  message and span; `discriminator = "i32"` named is a union over `i32`;
  a field-less enum stays an enum); the union inputs of the other unit
  tests name their discriminator. Docs: the crate docs of `zerodds-derive`
  and `zerodds-codec`, `crates/derive/README.md`, `website/docs/build.html`,
  `docs/spec-coverage/zerodds-xcdr2-rust-1.0(.en).md`.
- **Dependencies: resolver 3, and a rule before every release candidate**
  (projector arc 39, K20, GitHub #94). The workspace sets `resolver = "3"`
  (was "2"), and so do the eight Cargo projects with a `[workspace]` of
  their own and edition 2021 (those with edition 2024 have it by default):
  `cargo update` picks versions whose `rust-version` the pinned toolchain
  covers (`resolver.incompatible-rust-versions = "fallback"`), where
  resolver 2 took the newest whatever toolchain it needs. Measured with
  cargo 1.97.1 on scratch projects with `rust-version = "1.88"` and
  `uuid = "1"`: resolver 2 locks uuid 1.29.3 (rust-version 1.89), resolver
  3 locks 1.26.1 (1.85), also with `resolver = "3"` in the `[workspace]` of
  an edition 2021 package. `Cargo.lock` does not change (`cargo metadata
  --locked`, same sha256), nor does the lock of dust-roundtrip (`cargo
  metadata --locked`); the two HDDS projects were not resolved (their git
  source was not fetched). `cargo update --dry-run` plans the same 273
  changes as before (241 updated, 33 added, 31 removed), now "to latest Rust
  1.97 compatible versions", so no target version needs more than 1.97
  today. The rule (CONTRIBUTING.md, "Dependencies"; pointer in
  `ci/release-candidate.yml`): `cargo update`, committed before the
  candidate's pipeline, which is the full test run on it, and the list of
  `ci/dependency_backlog.py` with a decision per crate before the tag.
  Docs: `docs/architecture/07_risks_and_strategy.md` §5.3,
  `01_scope_and_specs.md` §2 and `04_safety_by_architecture.md` §6.3 name
  the SBOM of release.yml and cargo-deny with where it runs, instead of
  "continuous `cargo audit` in CI, auto-patch for critical CVEs", which no
  job did. `deny.toml` says that both CI jobs scan with `--all-features`
  (it said GitLab scanned the default features) and points its "RC3
  follow-up: dep consolidation wave" notes to the rule.
- **`zerodds-derive` reads `#[dds(…)]` and `#[wire(…)]` with darling**
  (GitHub #85 by Carlo Corradini; projector arc 39, K11). darling 0.24.1,
  the newest line, which is on syn 3 (MIT; with `ident_case` and `strsim`,
  MIT/Apache-2.0; `rust-version` 1.88). `FromDeriveInput`, `FromField`
  and `FromVariant` structs say what the type, a field and a variant take;
  `case = label`/`case = [label, …]`, `hashid`/`hashid = "text"`,
  integers (also `value = -1` in any position of the list) and the span of
  `discriminator_idl` have `FromMeta` impls of their own. The hand-written
  parser of the attribute list (`nested_attrs`, `dds_attrs`) is gone. The
  attributes and what they mean are unchanged, and so is every message
  about what a value means (`codec`, `idl`, `discriminator_idl`, the
  standard references after the list is read). Changed messages: an
  unknown item is "Unknown field: `nme`. Did you mean `name`?" or names
  the items the place takes, at the whole item, instead of "unknown `dds`
  attribute on a type; known: …"; an item given twice is "Duplicate field
  `name`" at the second whole item (`name = "b"`), instead of "duplicate
  `name` in the `#[dds(…)]` of this type: each is given once" at the
  second name; a second `case` keeps "several labels are one `case = [a,
  b]`"; a string value of the wrong kind (`name = 5`) is darling's
  "Unexpected type `int`", an integer's stays syn's "expected integer
  literal". darling reports every unknown or doubled item of a place at
  once.
  `deny.toml`: skips for `darling`, `darling_core` and `darling_macro`,
  0.23 through `serde_with_macros` 3.22 and 0.24 here. Tests (written, not
  run on the development host): `crates/derive/src/lib.rs`
  `a_meta_item_given_twice_on_one_place_is_refused_at_the_second` (darling's
  message and span), `an_unknown_item_is_refused_at_the_item`,
  `an_item_reads_the_same_in_any_position_of_its_list`. `cargo deny
  --all-features check`: advisories, bans, licenses, sources ok.
- **`zerodds-derive`, `zerodds-flatdata-derive` and `zerodds-lint` are on
  syn 3** (GitHub #94; projector arc 39, K10). `syn = "3"` (locked 3.0.10,
  which the 11 foreign proc macros already on syn 3 take as well; syn
  3.0.3 before); proc-macro2 1.0.106 and quote 1.0.45 meet syn 3's
  requirements and stay. A user who builds `zerodds-codec` together with a
  current `serde_derive`, `thiserror-impl`, `tokio-macros` or `clap_derive`
  no longer compiles syn 2 for ZeroDDS's sake; the workspace keeps syn 2
  for 40 foreign packages without a syn 3 release (`deny.toml`: the
  comment of the `syn` skip says so). Code: `zerodds-lint`'s
  `require_safety_comment` reads `Signature::safety` (`Safety::Unsafe`)
  for the removed `unsafety`; `is_option` of `zerodds-derive` leaves the
  attributes syn 3 gives a type path; the test visitor reads
  `ItemImpl::trait_` as `(Path, for)`. New in syn 3 is the default field
  value (`a: u32 = 5`, Rust's unstable `default_field_values`):
  `derive(DdsType)` refuses it at `= value`, since it writes no IDL
  `@default` and a member's default is its type's (DDS-XTypes 1.3 Table
  9). Test (written, not run on the development host): `a_default_field_value_is_refused_at_the_value`
  (`crates/derive/src/lib.rs`, message and span). `cargo deny
  --all-features check`: advisories, bans, licenses, sources ok;
  `python3 ci/standalone_locks.py --check`: no standalone lock takes the
  three crates.
- **`derive(DdsType)`: one leading `_` of a name is the escape of IDL 4.2
  §7.2.3.2, as the IDL front end reads it, and `_` and `__x` are refused**
  (projector arc 39, K17). The derive and `zerodds_codec::idl` took `_` as
  the first character of an identifier; the IDL front end removes exactly
  one leading `_` (`zerodds_idl_cst::identifier_name`). A field `_reserved`
  or `name = "_x"` was therefore `_reserved`/`_x` in the description, in
  the filter paths and in the collision checks of the derive, and
  `reserved`/`x` in the TypeObject and in the member ID hashed from the
  name: `_x` and `x` passed as two members, the derived `field_value`
  answered to `_reserved` and not to `reserved`, the name in the
  TypeObject, and `name = "_"` and `name = "__x"` left an empty identifier
  and `_x`. Now the derive removes the escape from every name it
  forms, from `name = "…"` and from Rust identifiers (type, member, branch,
  enumerator, the template of a generic type), the rest has to be an
  identifier that starts with an ASCII letter, and names collide without
  case and without the escape. The TypeObjects, the member IDs and the
  octets do not change for any name that was accepted and worked before.
  Changed: a type named `app::_Track` (or a struct `_Track`) has
  `TYPE_NAME` `app::Track`; with the escape its model was not found
  (`its IDL declares no such type`; read from the code, not run). Refused
  now: `_` and `__x` as a name, and `_x` beside `x` or `X`. In
  `zerodds_codec::idl` a description that names a type with the escape is
  refused with that reason; a description holds the name the front end
  declares. Docs: the crate docs (`## Names`) and the README of
  `zerodds-derive`, `docs/spec-coverage/idl-4.2(.en).md` §7.2.3 and
  §7.2.3.2. `tools/silent-drop-allowlist.tsv`: `unescaped`. Tests (written,
  not run on the development host): `crates/derive/src/lib.rs`
  `the_escape_alone_or_before_an_underscore_is_refused`,
  `the_escape_is_no_part_of_the_name`, `names_collide_without_the_escape`;
  `crates/codec/src/idl.rs`
  `a_type_name_with_the_escape_is_refused_with_the_reason`.
- **`derive(DdsType)` and `zerodds-codec`: an empty name has a message of
  its own, and a member, a branch or an enumerator that is no identifier
  is refused as an identifier** (GitHub PR #95 by Carlo Corradini;
  projector arc 39, K16). Which names are refused is unchanged (IDL 4.2
  §7.2.3); the messages are. `name = ""` on a type, a field, a union branch
  or an enumerator: "an empty IDL name: an identifier has at least one
  character (IDL 4.2 §7.2.3)". Any other name of a field, a branch or an
  enumerator that is no identifier (`"1x"`, `"a::b"`): "an IDL identifier:
  …, without `::`" instead of the message of a scoped name with
  `app::Track` as its example, which a member does not have. A type's name:
  the scoped name's message, now with the rule for each identifier. The
  check at run time in `zerodds_codec::idl` (the name of every type a
  description reaches, a generic type's with its arguments) gives the same
  two messages. Tests (written, not run on the development host):
  `a_name_that_is_no_idl_name_is_refused_at_its_value`
  (`crates/derive/src/lib.rs`: `""`, `"1x"` and others on a struct, a
  union, an enum, a field, a branch and an enumerator, with message and
  span), `a_type_name_that_is_no_scoped_name_is_refused_by_name`
  (`crates/codec/src/idl.rs`).
- **`derive(DdsType)`: `optional` and `key` take `Option<T>` only in its
  five spellings, and a key member is held to its type's `DESC`** (GitHub
  #92, PR #93 by Carlo Corradini; projector arc 39, K15). `is_option` took
  any path whose last segment is `Option`; now `Option<T>`,
  `core::option::Option<T>` and `std::option::Option<T>`, the latter two
  also with a leading `::`, each with exactly one type argument and without
  a qualified self type (as `serde_with`'s `skip_serializing_none` reads
  them). `#[dds(optional)]` on another path (`other::Option<T>`, a
  re-export `crate::Option<T>`) is refused at the type; `#[dds(key)]` on a
  type of its own named `Option` is no longer refused. For a type without
  parameters or lifetimes the expansion now asserts at compile time that a
  key member's `DdsMember::DESC` (of the adapter's member type under `with`)
  is not `ValueDesc::Optional`, as it asserted the opposite for `optional`:
  `key` on an alias or a re-export of `Option` does not compile (DDS-XTypes
  1.3 §7.2.2.4.4.4.8, "Key members shall never be optional"); for a generic
  type or one with a lifetime the IDL front end refuses the member when the
  model is built, as before. Whether a member is `@optional` is unchanged:
  it comes from `DESC`, and the IDL, the TypeObjects and the octets do not
  change. The crate docs name the limit of reading names in a proc macro
  (alias, re-export, import under the name `Option`). syn's `extra-traits`
  is a dev-dependency only. `tools/silent-drop-allowlist.tsv`: the
  `let … else` of `is_option` in place of its `_ => false`. Tests
  (`crates/derive/src/lib.rs`, written, not run on the development host):
  `is_option_true`, `is_option_false` (from the PR),
  `key_and_optional_read_the_field_type_as_written`,
  `a_key_member_is_held_to_a_desc_that_is_not_optional`.
- **L3: `zerodds-c-api` is the C library alone, its Rust code is the new
  rlib `zerodds-c-ffi`** (projector arc 39, K19, GitHub #80; way L3 of the
  decision, to be measured on the Linux test host before it is kept). The
  library name `zerodds` was two Rust libraries: the facade's and the rlib
  of `zerodds-c-api`. `crates/zerodds-c-api/src` is `crates/zerodds-c-ffi/src`
  (`git mv`), the package `zerodds-c-ffi` with the features, the dependencies
  and the crate-tier runs of `zerodds-c-api` and the library name
  `zerodds_c_ffi`. `zerodds-c-api` keeps its directory, its name, `[lib] name
  = "zerodds"`, its features (forwarded), its tests, `include/` and
  `build.rs`, and is `crate-type = ["cdylib", "staticlib"]` with `pub use
  zerodds::*` over `zerodds-c-ffi`, which its manifest names `zerodds` (Cargo
  takes one name per dependency; the targets in `tests/` and `examples/`
  keep `zerodds::zerodds_runtime_create(...)`). The files of the C library and
  `cargo build -p zerodds-c-api` stay. `build.rs` runs cbindgen over
  `../zerodds-c-ffi` and leaves the shipped header where that directory is
  not there; the header regenerated with four comment lines that name
  `crates/zerodds-c-ffi/src` and no other change. `rmw-zerodds-shim` and
  `tools/bench-suite` depend on `zerodds-c-ffi` and write `zerodds_c_ffi::`
  (was `zerodds::`); their `tests/contract_c_api.rs` are
  `tests/contract_c_ffi.rs`. CI: `zerodds-c-ffi` beside `zerodds-c-api` in
  the nodes of integration-sdk and integration-bindings-ffi, in the upstream
  of merge-cs and as an edge to the C# binding (the merge lane selects for a
  change of `crates/zerodds-c-ffi/src/lib.rs` the jobs a change of the old
  `crates/zerodds-c-api/src/lib.rs` selected, and runs the tests of
  `zerodds-c-api`, which reads that source through `build.rs`); in
  ci/cutover-packages.txt; the weekly job `rustdoc` is one `cargo doc
  --workspace` again (`zerodds-c-api` keeps `doc = false`, its code is
  documented as `zerodds-c-ffi`). 56 files that named
  `crates/zerodds-c-api/src/…` name `crates/zerodds-c-ffi/src/…`; `cargo
  test -p zerodds-c-api --lib listener_ffi` is `-p zerodds-c-ffi`.
  `scripts/check-c-api-exports.sh` builds `zerodds-c-api` of the checkout
  and of a baseline revision (default `HEAD^`) and fails when the split
  library lacks a symbol the baseline's `libzerodds.so` (`nm -D
  --defined-only`) or `libzerodds.a` exports, or when a Rust library named
  `zerodds` comes out; it reports the header's and the `#[no_mangle]`
  functions the library does not export, and with `--workspace` fails on a
  filename collision of `cargo build --workspace` or `cargo doc
  --workspace`. Measured on the development host: `cargo check` and `cargo
  clippy --all-targets -D warnings` of `zerodds-c-api`, `zerodds-c-ffi`,
  `rmw-zerodds-shim` and `zerodds-bench-suite` (and of the first two with
  `security`), `cargo doc --no-deps -p zerodds -p zerodds-c-api -p
  zerodds-c-ffi` with `-D warnings`; the parsing steps of the script against
  the header (412 functions) and the sources (412 `#[no_mangle]` functions,
  the same names). Not measured: the symbols the cdylib and the staticlib
  export (no build on the development host).

- **TCP, dialect `zerodds`: one connection per pair of transports carries
  both directions** (projector arc 39, K9, #15576, #15588, #15590, #15634,
  #15668). Each side opened its own connection to the other's listener, so
  a connection carried data one way and every acknowledgement was a segment
  of its own. Since metatraffic goes over the TCP leg (5ca23aaf1d4, 15
  November) Linux sent that ACK in the reading thread's `recvmsg`
  (`__tcp_cleanup_rbuf`) instead of at the arrival of the segment, on the
  round trip's critical path: TCPv4/4096 of the round trip gate rose to
  +20 % against rc.7 (weekly runs 9999 to 10304; bisected on the Linux
  test host). Now a side that sends to a peer's listener writes on the
  connection that peer opened with a claim of that listener
  (`zerodds-tcp-transport-1.0` §5.6); when both connected at once, the
  connection of the side with the smaller listener stays and the other one
  is closed after the peer read it to its end (at most 2 s). Measured on
  the Linux test host against rc.7 (board job 9448): 2.0 TCP segments per
  round trip instead of 3.0, TCPv4/4096 +16.8/+8.7/+7.7 % instead of
  +19.3/+19.8 %, TCPv4/64 -7.8/-10.1/-11.1 %. Unreleased states of 15
  November between 051a91a235c and 16599f74b80 claim a port and do not read
  their outgoing connection; they do not work with this one. rc.7 claims
  no port and is not affected. Tests: `tcp_5_6_*` in
  `crates/transport-tcp/src/tcp_transport.rs` and
  `crates/dcps/src/runtime.rs` (green on the Linux test host, board job
  9449).
- **The writers of the builtin endpoints answer an ACKNACK without the
  Final flag at once and repair without `nackResponseDelay`** (projector
  arc 39, K8, #15575, #15583). A SEDP writer answered such an ACKNACK one
  heartbeat period later (100 ms) and repaired after 200 ms; a peer that
  dropped the first SEDP announcement (RTI Connext 7.7.0, which had not
  processed the SPDP yet) matched the writer about 300 ms after ZeroDDS
  matched its reader, and the OMG case `Test_Lifespan_0` was red in 4 of 22
  runs (projector #5518, #15397). Now SEDP, ParticipantMessage, TypeLookup
  and ParticipantVolatileMessageSecure writers answer at once while the
  reader has not acknowledged the whole history, at most once per
  heartbeat period and reader (DDSI-RTPS 2.5 §8.3.8.1, §9.4.5.3), and
  repair on the next tick; user writers keep their settings. Tests:
  `crates/rtps/src/reliable_writer.rs::tests::a_builtin_writer_*`,
  `crates/discovery/src/sedp/stack.rs::tests::a_peer_that_dropped_the_first_announcement_gets_it_on_the_next_ticks`,
  `crates/dcps/src/runtime.rs::tests::a_peer_that_dropped_the_first_sedp_announcement_gets_it_within_a_round_trip`
  (green on the Linux test host, board jobs 9442 and 9449).

- **`zerodds-grpc-bridged`: `grpc-timeout` is the deadline of a call and no
  longer the LIFESPAN of its samples; a write that changes the topic's
  DataWriter waits for the acknowledgements of the previous one**
  (projector arc 39, #15363, #15550). The daemon took a call's
  `grpc-timeout`, rounded up to whole seconds, as the lifespan of its
  samples and wrote with a DataWriter of that lifespan, one per value and
  up to 8 per topic. grpcio sends `10S` or `10100m` for one timeout of
  10 s, so consecutive `PublishOne` calls went to two DataWriters and the
  DDS reader of `grpc_bridge_against_grpcio`
  (`tests/integration/tests/bridges.rs`) received them out of order in the
  weekly run 10304. Now the lifespan comes from `qos.lifespan_ms` or the
  metadata `zerodds-lifespan-ms` alone (`zerodds-grpc-bridge-1.0` §4.3,
  §6); `DEADLINE_EXCEEDED` is unchanged. A write with another DataWriter
  than the topic's last write waits under the topic's lock until the
  reliable readers of the last one acknowledged its samples, at most 1 s
  (twice the default heartbeatResponseDelay of DDSI-RTPS 2.5 §8.4.10.1, the
  limit of the other waits of §6); past it the write goes ahead and the
  daemon logs `writer_change_unacknowledged` at `warn`. The writes of a
  topic hold a lock of the topic instead of one lock of all topics. In
  `tests/integration/tests/bridges.rs` `take_in` compares the samples
  itself and names, on a difference, the `publication_handle` of each
  sample taken. Tests (green on the Linux test host, board jobs 9442 and
  9449; `integration-bridges` 8 of 8):
  `crates/grpc-bridge/src/bridge_daemon/dispatch.rs::grpcbridge_6_grpc_timeout_is_no_lifespan`,
  `::grpcbridge_6_zerodds_lifespan_ms_is_the_lifespan`,
  `crates/grpc-bridge/src/bridge_daemon/dds_pump.rs::grpcbridge_6_a_change_of_writer_keeps_the_order_of_the_writes`,
  `::grpcbridge_6_a_change_of_writer_past_the_limit_writes_and_says_so`;
  `crates/grpc-bridge/tests/rpc_flows_e2e.rs::grpcbridge_6_lifespan_metadata_reaches_the_writer`
  and `::grpcbridge_6_a_ninth_lifespan_takes_the_place_of_the_least_recently_used`
  no longer derive a lifespan from `grpc-timeout`.
- **CI: the speed pillar builds the programs over the Rust API in a package
  of their own** (projector #15550 (2), #15114). `zerodds_perf` and
  `zerodds_perf_loan` are the bins of `tests/perf/zerodds-perf-rust`
  (`zerodds-perf-rust`, a workspace member, not published); they were
  examples of `zerodds-dcps` and `zerodds-codec`, their sources are
  unchanged but for a path in a doc comment. `speed-build`
  (`tests/perf/speed/build.sh`, `pillar.sh build`) took 302 to 361 s of its
  6 minutes since `zerodds_perf_loan` (1c2faed7ec5). It built
  `zerodds-dcps` and the crates it uses in three feature sets, in the
  release profile (thin LTO, one codegen unit): the C API's, which the
  bench suite's bins share; the one of the example of `zerodds-dcps`, whose
  dev-dependencies turn on `zerodds-security/std` and
  `zerodds-wire-codec/serde-json`; the one of the example of
  `zerodds-codec`, with `zerodds-wire/std`. Now the two programs are built
  in one cargo invocation with the default features of `zerodds-dcps`,
  `zerodds-qos` and `zerodds-codec`, and there are two feature sets
  (`cargo build --unit-graph` for x86_64-unknown-linux-gnu: 209 compile
  units instead of 344). Measured on the speed host (board job
  9450), each layout in a fresh target directory: the cargo invocations of
  build.sh and pillar.sh took 319 s before (C API 90 s, the two examples
  106 s and 66 s, the bench suite's bins 57 s) and 223 s now (93 s, 73 s,
  57 s), 177 instead of 303 rlibs; rows `zerodds-rust` and
  `zerodds-rust-loan` of the new programs against the old, two runs each,
  alternating: throughput -4.5 % to +4.1 % per cell, within the spread of
  two runs of one program.
  Not in one invocation with the bench suite's `regression` and
  `roundtrip-1us`: the bench suite depends on `zerodds-c-api`, whose
  default features turn on `rt` and `same-host-shm` of `zerodds-dcps`, and
  `zerodds-codec` would give the bench suite `zerodds-wire/std`. What
  changes in the measured programs: `zerodds_perf_loan` is built from the
  same units as before; `zerodds_perf` no longer gets the features of the
  dev-dependencies of `zerodds-dcps` (`zerodds-security` without `std`,
  `zerodds-wire-codec` without `serde-json`) and gets `zerodds-wire/std`
  from `zerodds-codec`; `zerodds-dcps` keeps `std` and `metrics`. The rows
  `zerodds-rust` and `zerodds-rust-loan` may move against
  `tests/perf/baseline/speed.json` for that. `build.sh` copies both
  programs to `<out>/bench`, where `pillar.sh measure` passes
  `--perf-bin`; a tree without the package (rc.7) builds them as examples,
  as before. `tests/perf/lxc_bench_runner.sh`,
  `tests/perf/llvm_bench_runner.sh` and `tools/perf-gate/run.sh` build the
  bin. Tests: `ci/test_speed_pillar.py` (the package's dependencies as
  shipped, no invocation with the C API or the bench suite, `build.sh` on a
  tree with the package, on rc.7 and on a tree between).
- **BREAKING (`zerodds-derive`, `zerodds-codec`, `zerodds-wire`): a `u8` of
  `derive(DdsType)` and `derive(WireRepr)` is IDL `uint8` (`TK_UINT8`,
  `0x0d`), no longer `octet` (`TK_BYTE`, `0x02`)** (GitHub #88; projector
  arc 32, decision #14231 on #14223). It holds wherever derive maps a `u8`:
  a field, a union branch, a union discriminator (`switch (uint8)`), the
  element of `Vec<u8>`, `[u8; N]`, `&[u8]` and `Cow<[u8]>`, the value of
  `Option<u8>`, `core::num::NonZero<u8>`, a generic argument (`Pair<u8>` is
  named `Pair_uint8`, was `Pair_octet`), and a hand-written `WireRepr` type
  whose `Idl` is `u8`. Why: Rust's `u8` is the unsigned 8-bit integer that
  IDL 4 names `uint8`; the issue's Rust types (`A(u8)`) were meant as its
  IDL's `uint8 a;` and declared `octet a;`, so both identifiers differed
  from Cyclone DDS's and the types were not assignable (DDS-XTypes 1.3
  §7.3.4.6.1, Table 15). What changes: the `TypeObject`s, the
  `TypeIdentifier`s and the IDL `T::idl()` prints of every derived type
  that holds a `u8`, and of every type that contains one; the octets on
  the wire do not change, and a `u8` still reads and writes an `octet` or
  `uint8` plan. A program built with this version and one built with an
  earlier one announce different identifiers for the same derived type
  where it holds a `u8`, and the two types are not assignable (Table 15);
  how a reader of either treats the other's writer was not measured. Not
  affected: the built-in types (`DDS::Bytes`,
  `DDS::KeyedBytes` stay `sequence<octet>`), code `zerodds-idlc` and
  `zerodds-build` generate (it follows its IDL), and `i8`, which was and is
  `int8` (`TK_INT8`). Migration: where the peer's IDL says `octet` or
  `sequence<octet>` (a byte buffer in many IDL files), write
  `#[dds(idl = "octet")]` on the field or the union branch; it reaches the
  elements of a `Vec`, an array, a `&[u8]`, a `Cow<[u8]>` and the value of
  an `Option`. `#[dds(idl = "uint8")]` stays valid and says the default;
  either is refused on a field that holds no `u8`, and on an enumerator.
  `derive(WireRepr)` with `#[wire(idl = "octet")]` describes the type as
  `octet` (before, `"octet"` and `"uint8"` both described it as `octet`);
  a hand-written one says so with `dds_member_via_wire_repr!(T => octet)`
  (`zerodds_wire::codec::octet_desc`). No attribute selects `octet` for a
  `u8` discriminator. `MemberDesc::uint8` and `CaseDesc::uint8` (field
  `uint8: bool`, added in this release) are now the field `u8_idl:
  Option<Primitive>` with the builders `octet()` and `uint8()`. In this
  repository: `crates/zerodds-build/tests/dds_type.rs` (`UnionKeys.tag`
  and `Borrowed.blob` say `octet`, the IDL of `Prims.o` and `Borrowed.data`
  is `uint8`), `crates/codec/examples/gh88_peer.rs`; the example
  `zerodds_perf_loan`'s `&[u8]` payload is now `sequence<uint8>`, as
  `shape.idl` declares it. Tests (written, not run here):
  `crates/codec/tests/gh88_type_objects.rs`
  (`gh88_the_issues_rust_types_are_its_idl_and_octet_is_said`,
  `gh88_a_u8_is_uint8_and_idl_octet_says_octet`),
  `crates/codec/tests/derive_union_generic_borrowed.rs`,
  `crates/codec/tests/derive_behaviour.rs`, and in
  `crates/derive/src/lib.rs` `idl_names_octet_or_uint8_on_a_field_or_a_branch`,
  `every_trait_impl_of_wire_repr_is_automatically_derived` and the
  duplicate test for `idl` on a field and a variant.
- **BREAKING (`zerodds-derive`): a meta item given twice on one place is a
  compile error** (GitHub #83; projector arc 32, #14183). Before, the parse
  of `#[dds(…)]` kept the last value of an item given twice, and a flag
  twice counted once: `#[dds(name = "hello", name = "world")]` named the
  type `world`. Now each item is given once per place, in one `#[dds(…)]`
  or across several on the same type, field or variant, and the error
  stands at the second occurrence: "duplicate `name` in the `#[dds(…)]` of
  this type: each is given once". It covers every item the macro knows: on
  a type `name`, `extensibility`, `autoid`, `nested`, `codec`, `bit_bound`,
  `discriminator`, `key`; on a field `key`, `id`, `hashid`, `bound`,
  `name`, `optional`, `with`, `idl`; on a variant `name`, `value`, `case`,
  `default`, `no_member`, `id`, `hashid`, `bound`, `idl`; and `idl` of
  `#[wire(…)]`. Two `case` items name `case = [a, b]` for several labels.
  No `#[dds(…)]` or `#[wire(…)]` in the repository gives an item twice (280
  attributes in 26 files, examples, tests and documentation included).
  Migration: keep the value that was in effect, the last one. Test:
  `a_meta_item_given_twice_on_one_place_is_refused_at_the_second` in
  `crates/derive/src/lib.rs`, each item in one attribute and across two,
  with the message and the line and column of the span.

- **CI: the crate-tier jobs of `zerodds-dcps` run in a package chain**
  (projector arc 32, K12 #14277, #14278). After a change below
  `zerodds-dcps`, `merge-rust-dcps` and `-features-security-1` and `-2`
  built for the whole of their 263 s and ran no test (pipelines 10241,
  10244, #14272): the default and the security build ran at the same time,
  one in each slot directory, and the security feature set was built in
  both. A package that names `prebuild-jobs` in its
  `[package.metadata.crate-tier]` (`zerodds-dcps`: 3) now runs its jobs one
  after another in `/zerodds-cache/target-chain-<name>` under the resource
  group `merge-package-chain-<name>`, after that many jobs
  `merge-prebuild-<name>-<k>` that build each feature set of the chain with
  the arguments its jobs pass (`cargo nextest run --no-run`,
  `ci/run_merge_prebuild.py`), each within the 5-minute budget
  (`ci/merge_budget.py` unchanged): a prebuild job stops its build 30 s
  before the budget's end and passes, the next job continues it, and the
  lane, which runs the same build, gives the verdict. Each job of the chain
  first gives the tracked files of its checkout the modification times the
  directory was built against (`ci/chain_source_times.py`), since the
  checkouts of the two slots were written at different times and cargo
  judges freshness by them. The jobs and their tests are the same as
  before; the weekly crate tier runs the feature runs
  of `zerodds-dcps` in the same chain (`ci/merge_lane.py`,
  `ci/weekly_crate_tier.py`, `ci/merge-jobs.yml`, `ci/dependency-graph.md`).
  The tests of the CI scripts run in two jobs, `merge-ci` and `merge-ci-2`,
  with the same suites: in one job they took 198 to 231 s, and 305 s beside
  the prebuild, where the 5-minute timeout cut off the last suite (job
  242668).

- **`--dialect cyclone` closes a `@mutable` union member's XCDR1
  parameter with the value's own length.** Cyclone DDS 11.1.0 does:
  `dds_stream_write_mutable_uniBO` (`dds_cdrstream_write.part.h` at tag
  `11.1.0`, line 643) closes each parameter of a `@mutable` union with
  `dds_stream_write_xcdr1_paramheader_closeBO`, the call that closes an
  `@optional` member of a type that is not `@mutable` (line 876), where a
  structure's member is aligned to four first (line 919).
  `evolution-union-unselected`, sample `values`, XCDR1 little endian, the
  branch `short b = -3`: Cyclone `017f0800 02000000 02000000 fdff0000`,
  the dialect declared `04000000` (`tests/interop-corpus/expected-bytes.tsv`,
  matrix `5a5aeaaadd1`). `MutableUnionFraming::NextIntMembers`
  (`--union-framing nextint-members`, the value of `cyclone`) now closes
  a union's discriminator and branch in the role of an `@optional`
  member's parameter (`MutableUnionFraming::member_role`). The role is
  carried in the plan — `MemberHeader::PidCdr1` has a field `role`, new
  type `zerodds_ast_layout::PidRole` — and every writer and reader takes
  it from there: `zerodds-codec`, `zerodds-wire-codec`, the Rust code
  `zerodds-lang-rules` generates, and the code of every other language
  column, which passes the runtime's optional role to `write_pid` and
  `read_pid_as`. No runtime changed; each answers both roles. Who sees
  other octets: code generated or probed with `--dialect cyclone` or
  `--union-framing nextint-members` and a runtime under
  `wire.codec_dialect: cyclone`, for a `@mutable` union under XCDR1 whose
  discriminator or branch value does not end on a multiple of four: the
  declared length is the value's own, and the reader checks that length.
  Every other dialect keeps the role of a structure's member and writes
  what it wrote. `interop-results --dialects`: cyclone XCDR1 reaches every
  recorded row of Cyclone DDS 11.1.0. The gap entries of #12915 in the
  three `expected_bytes_gaps.tsv`, `CYCLONE_11_1_UNREPRODUCED`,
  `DIALECT_GAPS` and `READ_GAPS` are gone (projector arc 32, #12985).
  Tests: `crates/wire-probe/tests/cyclone_11_1_union_and_optional_framing.rs`,
  `crates/lang-rules/tests/codec.rs` and `c_end_to_end.rs`
  `xtypes_7_4_1_2_a_mutable_union_takes_its_parameter_role_from_the_plan`.
- **`--dialect cyclone` frames a `@mutable` union's members with LC4 and
  a NEXTINT under XCDR2, and the Cyclone dialects end a PL_CDR1 sample on
  a final `@optional` parameter's value.** Cyclone DDS 11.1.0 writes both
  (`tests/interop-corpus/expected-bytes.tsv`, matrix `5a5aeaaadd1`:
  `union-mutable`, XCDR2 big endian, `00000018 c0000000 00000004
  00000001 40000001 00000004 ffed2979`; `annotation-must-understand-unannotated`,
  XCDR1, 30 octets ending `06000000 c3bc6265 7200`), and its source says
  why (`dds_stream_write_xcdr2_mutable_union_memberBO` and
  `dds_stream_write_adrBO` at tag `11.1.0`; the second is the same at
  `11.0.1`). New value `nextint-members` of `MutableUnionFraming`
  (`--union-framing nextint-members`), which `Dialect::Cyclone` takes;
  `PlCdr1HeaderPolicy::AlwaysExtended` (`--pl-cdr1-headers
  always-extended`, the policy of `cyclone` and `cyclone-11.0`) writes no
  padding after a parameter's value. Who sees other octets: code
  generated or probed with `--dialect cyclone` (`zerodds-idlc generate`,
  `zerodds-build` `Config::dialect`, `wireprobe-zerodds* --dialect
  cyclone`) and a runtime under `wire.codec_dialect: cyclone`, for every
  `@mutable` union under XCDR2: four octets more per member written, the
  DHEADER with them; `cyclone-11.0` keeps the compact codes, and its
  `idlc` writes no `@mutable` union. Under `cyclone`, `cyclone-11.0` or
  `always-extended`, under XCDR1: a non-`@mutable` type whose `@optional`
  member's value ends short of four and is the last thing in the sample,
  or is followed by a member aligned below four, loses the fill octets
  after it, and the reader no longer expects them; between two
  parameters and before a sentinel nothing moves. One Cyclone 11.1.0
  departure stayed: under XCDR1 it declares a `@mutable` union member's
  own length where the dialect rounded it to four
  (`evolution-union-unselected`, projector #12915); the entry above
  closes it (#12985).
- **`--dialect cyclone` writes the branch a negative case label of a
  narrow signed discriminator selects.** Cyclone DDS 11.1.0 does
  (`union-discriminator-short`, XCDR1 little endian:
  `c7cf0000 7929edff ffffffff`, as RTI, Fast DDS and OpenDDS write it;
  recorded in `tests/interop-results/sources/vendor-corpus.tsv` since
  `747342bb067`), so `Dialect::Cyclone` takes
  `UnionLabelMatch::SignExtended`, the clause, and
  `UnionLabelMatch::NegativeLabelUnmatchedBelow32` stays with
  `cyclone-11.0` (Cyclone DDS 11.0.x, which drops the branch:
  `c7cf0000 ffffffff`). Who sees other octets: code generated or probed
  with `--dialect cyclone` (`zerodds-idlc generate`, `zerodds-build`
  `Config::dialect`, `wireprobe-zerodds* --dialect cyclone`) and a runtime
  under `wire.codec_dialect: cyclone`, for a union over `int8` or
  `short` with a negative case label: it writes the selected branch where
  it wrote none, and with a `default:` it writes the selected member where
  it wrote the union's storage read through the `default:` member
  (`combined-everything`); its reader reads such a branch back. A peer on
  Cyclone DDS 11.0.x needs `--dialect cyclone-11.0` or
  `--union-labels negative-unmatched-below-32`. Unions over wider or
  unsigned discriminators, and every other construct, write what they
  wrote. Cyclone 11.0.1's rows of those unions are kept in
  `crates/wire-probe/tests/fixtures/cyclone-11.0.1-union-labels.tsv`,
  and `crates/wire-probe/tests/union_label_match.rs` holds each record to
  its dialect.
- **The `ci-interop` image and the recorded vendor bytes on Cyclone DDS
  11.1.0, Fast DDS 3.6.3, Fast CDR 2.3.8 and Fast-DDS-Gen 4.3.1.**
  `ci/Dockerfile.interop` pins the cyclonedds 11.1.0 wheel by SHA-256 and
  the C SDK and the eProsima sources by commit; OpenDDS stays 3.34.0,
  because 3.35.0 has no tag yet. The rows of the byte gate
  (`crates/ast-layout/tests/fixtures/vendor_bytes.rows.tsv`) are
  re-recorded on the Linux test host with the same releases and RTI
  Connext 7.7.0: twelve Cyclone rows moved and no other. Cyclone 11.1.0
  writes `enum_negative` (11.0.1 refused `@value(-1)`), refuses
  `enum_bb8_200` (`@value(200)` outside -128..127 under `@bit_bound(8)`;
  11.0.1 wrote `c8`) and writes `mut_union` (11.0.1: "Mutable unions are
  not supported yet"), with the discriminator as member 0 with
  must-understand and the case as member 1. `vendor_bytes.md` gives the
  bytes. The jobs `interop-vendor-bytes-*` and `vendor-live-*` take the
  image by its new digest.
- **BREAKING (`wire.codec_dialect`): `cyclone` follows Cyclone DDS 11.1.0;
  the former behaviour is `cyclone-11.0`.** Cyclone 11.1.0 numbers union
  cases from 1 and sets must-understand on the discriminator (DDS-XTypes
  1.3 §7.3.1.2.1.1, §7.2.2.4.4.3, §7.2.2.4.4.4.6), as `specification`
  does; `cyclone` now writes and announces that (new must-understand
  policy `declared-and-discriminator`). `cyclone-11.0` keeps the
  numbering from 0 for final and appendable unions; `ros-cyclone` stays
  on it, because ROS 2 ships Cyclone from releases/11.0.x. `opendds`
  (3.34.0) numbers the cases of its TypeObjects from 0 as on its wire;
  OpenDDS master (#5300) is `specification` on these axes. API of
  `zerodds-ast-layout`: `Dialect::ALL` has 13 entries,
  `MustUnderstandPolicy` a fifth value, `TypeObjectForm` a new field.
- **TypeConsistencyEnforcement absent from a reader is read per vendor**
  (DDS-XTypes 1.3 §7.6.3.4.1): `xtypes.type_consistency_absent` has the new
  default `vendor`. OpenDDS (all versions) and Cyclone up to 11.1.0 leave
  PID 0x0074 out when the reader keeps the default ALLOW, and mean ALLOW;
  an Eclipse participant that sets bit 0x40 in its PID 0x8007 flags
  (Cyclone after PR #2517), Fast DDS, RTI and every other vendor follow the
  specification (DISALLOW). `disallow` and `allow` still override. The
  kind of an OpenDDS participant without bit 0x10 in PID 0xB005 (OpenDDS
  up to 3.34) is read with its numbering (1 DISALLOW, 2 ALLOW); new
  setting `xtypes.type_consistency_kind_encoding` (`specification` |
  `opendds-legacy`) for deployments that talk to such OpenDDS alone.
- **`wire.long_double_format`** (`binary128` | `x87`): ZeroDDS writes and
  reads `long double` as IEEE binary128 (DDS-XTypes 1.3 §7.4.1.1.1),
  as OpenDDS master (#5311) and Cyclone 11.1.0 do; OpenDDS up to 3.34 and
  Fast DDS on x86-64 put the x87 extended value in the 16 octets. `x87`
  writes and reads that form; under `binary128` a received value that
  looks like x87 is reported once (`sample.long_double.x87_suspected`).
  The six filler octets after the x87 value need not be zero: OpenDDS
  3.34 and Fast DDS 3.6.3 and 3.6.1 copy them from the writer's stack
  (measured, arc 30), and the event fires for them when the binary128
  exponent in the last two octets is zero. Every octet pattern the event
  fires for is a binary128 subnormal as well, so a genuine subnormal whose
  octets 0 to 9 read as a normal x87 value fires it too; no condition on
  the octets tells it from the peers' patterns, which are such subnormals
  themselves. Kept: only the event, the value read is the binary128 one.
  Test: `crates/wire/src/long_double.rs`
  `a_binary128_subnormal_shaped_like_x87_is_suspected_as_the_peers_are`.
- **The component identifiers of recursive types, compared with Cyclone
  DDS 11.1.0** (XTypes 1.3 §7.3.4.9.2). `idlc` 11.1.0 identifies the seven
  recursive cases of the interop corpus by `TI_STRONGLY_CONNECTED_COMPONENT`;
  `tools/expected-bytes/type_objects.py` now writes those rows
  (`component` column, `<scc_index>/<scc_length>`, every member's object)
  into `tests/interop-corpus/cyclone*-type-objects.tsv`, and
  `crates/types/tests/type_object_bridge.rs` holds ZeroDDS to them. The
  members, their order, `scc_length`, `scc_index` and the members'
  TypeObjects are Cyclone's. The component hash is not: `idlc` takes the
  MD5 over the member count and the objects without the `DHEADER` that
  rule (12) of §7.4.3.5.3 puts before a sequence of `TypeObject`; ZeroDDS
  writes it. A type in a component therefore has another identifier in
  ZeroDDS than in Cyclone DDS 11.1.0; ZeroDDS keeps the specification's
  stream. `FromAstError::Recursive` no longer says component identifiers
  are not implemented.
- **The QoS argument of create_datawriter / create_datareader means the
  same in every interface** (DDS 1.4 §2.2.2.4.1.5, §2.2.2.5.2.5; GitHub
  #75). A QoS value is taken as it is; `*_QOS_DEFAULT`, or no QoS, is the
  default the Publisher or Subscriber holds at the call, with
  `dcps.endpoint_qos_from_topic` that default with the Topic QoS copied
  over it; `*_QOS_USE_TOPIC_QOS` is the latter always, for a reader on a
  ContentFilteredTopic with the related Topic's QoS. One rule,
  `zerodds_dcps::EndpointQosArg::resolve` (with `copy_from_topic_qos`), is
  used by the Rust API and every binding that creates endpoints on an
  application's behalf; until now the setting reached only the Rust API.
  - C API: NULL resolves by the rule (it was the C entity's default alone);
    new placeholders `zerodds_datawriter_qos_default()`,
    `zerodds_datawriter_qos_use_topic_qos()`, `zerodds_datareader_qos_*()`
    and the macros `ZERODDS_DATA{WRITER,READER}_QOS_{DEFAULT,USE_TOPIC_QOS}`;
    a MultiTopic reader refuses USE_TOPIC_QOS and takes the C subscriber's
    default; `zerodds_pub/sub_copy_from_topic_qos` copy the policies of the
    rule (no TOPIC_DATA; DATA_REPRESENTATION by DDS-XTypes 1.3 §7.6.3.1.1).
  - C++: `zerodds::psm::DATAWRITER_QOS_DEFAULT`, `…_USE_TOPIC_QOS` and the
    reader counterparts with new DataWriter/DataReader constructors;
    `DataWriterQos(const TopicQos&)` / `DataReaderQos(const TopicQos&)`
    take DATA_REPRESENTATION by the rule.
  - Python: module constants `DATAWRITER_QOS_DEFAULT`,
    `DATAWRITER_QOS_USE_TOPIC_QOS`, `DATAREADER_QOS_*`, `TOPIC_QOS_DEFAULT`;
    `TopicQos`; `set/get_default_datawriter_qos`, `…_datareader_qos`,
    `…_topic_qos`; `get_qos()` on endpoints and topics. Endpoints created
    without QoS passed `DataWriterQos::default()` as a value, so neither a
    Publisher/Subscriber default nor the setting applied.
  - Java stack: `createDataWriter(Topic)`, `createDataReader(…)` and a
    `null` QoS follow the setting (ServiceEnvironment map entry or system
    property `zerodds.dcps.endpoint_qos_from_topic`, or the environment);
    `copyFromTopicQos` copies the policies of the rule (no
    TYPE_CONSISTENCY_ENFORCEMENT; DATA_REPRESENTATION by §7.6.3.1.1).
  - C#: `DataWriterQosPlaceholder` / `DataReaderQosPlaceholder` (`.Default`,
    `.UseTopicQos`) with new DataWriter/DataReader constructors; a `null`
    QoS is DEFAULT; `Get/SetDefaultDataWriterQos`, `Get/SetDefaultDataReaderQos`,
    `GetQos/SetQos`. TypeScript node: `DATAWRITER_QOS_DEFAULT`,
    `DATAWRITER_QOS_USE_TOPIC_QOS`, `DATAREADER_QOS_*` (unique symbols),
    `get/setDefaultDataWriterQos`, `getQos/setQos`, a `qos` for
    `createFilteredReader`. Both built a fresh QoS value for an endpoint of
    a Publisher/Subscriber with PARTITION, which bypassed the default and the
    setting; the C API applies the group's PARTITION itself, so that value
    is gone. In TS such a reader was RELIABLE and is now the C default.
  - `zerodds-rs` re-exports `QosArg`, `EndpointQosArg` and the eight
    constants; DLRL creates its endpoints with `*_QOS_DEFAULT` (readers
    RELIABLE through the subscriber's default); DDS4CCM ports without an
    endpoint QoS in their profile take `*_QOS_DEFAULT`; WebDDS endpoints
    without QoS take `*_QOS_DEFAULT`.
- **BREAKING (`zerodds-xrce-agent`): an endpoint an XRCE client creates
  without QoS no longer takes the policies of its Topic** unless
  `dcps.endpoint_qos_from_topic` is set; an endpoint that states some
  policies never takes them (DDS 1.4 §2.2.2.4.1.5). Since 3906abf91b8 the
  Topic's policies were the defaults of every endpoint of it. Migration:
  set `dcps.endpoint_qos_from_topic: true` or state the policies on the
  endpoint.
- **BREAKING (`zerodds-web`, implementors of `DdsBackend`):**
  `create_data_writer` / `create_data_reader` take the object
  representation as `body: &[u8]`; a `<qos>` or `<qos_profile>` in a REST
  or SOAP create is now the endpoint's QoS (DDS-WEB 1.0 §7.4.5.1,
  §7.4.6.1), where it was ignored.
- **BREAKING (`zerodds-dcps-async`, type inference only): the QoS
  arguments of the sync API** (GitHub #75, PR #78). `AsyncPublisher::create_datawriter` takes
  `impl Into<EndpointQosArg<DataWriterQos>>`;
  `AsyncSubscriber::create_datareader`, `create_datareader_filtered` and
  `create_datareader_cft` take `impl Into<EndpointQosArg<DataReaderQos>>`;
  `AsyncDomainParticipant::create_topic`, `create_publisher`,
  `create_subscriber` and `AsyncDomainParticipantFactory::
  create_participant_with_qos` / `spawn_in_tokio_with_qos` take
  `impl Into<QosArg<…>>`. `DATAWRITER_QOS_USE_TOPIC_QOS`,
  `DATAREADER_QOS_USE_TOPIC_QOS`, the `*_QOS_DEFAULT` constants and
  `dcps.endpoint_qos_from_topic` now reach async endpoints; the crate
  re-exports them with `EndpointQosArg`, `QosArg` and `RuntimeConfig`. A
  QoS value compiles as before; an argument whose type was inferred from
  the parameter (`Default::default()`, `x.into()`) no longer names one
  type. Migration: name it (`DataWriterQos::default()`).
  `AsyncSubscriber::create_datareader_cft` is
  `Subscriber::create_datareader_with_cft`: the reader announces its
  filter in SEDP and holds the ContentFilteredTopic, where it read the
  related topic with a filter of its own; on a ContentFilteredTopic of a
  registered filter class (`create_contentfilteredtopic_with_class`) that
  reader delivered nothing, `evaluate` answering `BadParameter` for such a
  class. `spawn_in_tokio` reads the runtime settings from the standard
  paths, as `create_participant` does, where it started from
  `RuntimeConfig::default()`: a system file that does not load now fails
  the call with `DdsError::Configuration`, and `ZERODDS_*` variables apply.
  `spawn_in_tokio_with_config(domain, qos, RuntimeConfig::default(),
  handle)` keeps the former behaviour. New:
  `AsyncDomainParticipantFactory::create_participant_with_config`,
  `spawn_in_tokio_with_config`. Tests:
  `crates/dcps-async/tests/endpoint_qos_from_topic.rs`,
  `crates/dcps-async/tests/spawn_in_tokio_settings.rs`.
- **BREAKING (`zerodds-derive`): `derive(WireRepr)` with
  `#[wire(idl = "string")]` reads through `FromStr` instead of
  `TryFrom<&str>`** (GitHub #68, #69). zerodds-derive 1.0.0-rc.7.2 on
  crates.io generates the call of `TryFrom<&str>`. Migration: implement
  `core::str::FromStr` for the type, with the error type its
  `TryFrom<&str>` had (the generated code turns the error into text through
  `Display`), e.g. by moving the body of `try_from` into `from_str`;
  `"…".parse::<T>()` then works too. Writing is unchanged (`Display`).

- **IDL4 to C++, CORBA platform: each TypeCode is written once.** The `_tc_`
  constant of a type declared in an interface or a value type is declared in
  the class and defined after it, an inline variable from C++17 on
  (`OMG_CORBA_INLINE_VARIABLE` in `omg/corba.hpp`); the expression no longer
  stands twice. `CORBA::TypeCode::Member` has a constructor with the label
  defaulting to none and the visibility to `PUBLIC_MEMBER`, and the generated
  member lists write only what differs. `omg/corba_module.hpp` is
  regenerated. With the shared helpers of the C and C++ endpoint tests and
  of the Cyclone DDS backends of `zerodds-corba-dds-bridge`, PMD CPD counts
  67 C/C++ blocks in the GitHub mirror's tree (baseline 67, before 96).
- **BREAKING (CORBA crates):** `CorbaException::SystemException` is replaced
  by `CorbaException::System(SystemException)`; `Servant::invoke`,
  `NamingServant::dispatch`, `CorbaException::UserException::body` and
  `RequestException::User::body` take or carry an `AlignedBody`;
  `CorbaConnection::invoke` takes `MarshalArgs`; `ZiopConfig`,
  `cidl::{HomeExecutor, StorageType, StorageHome}` and `corba-ccm::time_psm`
  are removed (the second CosTimerEvent implementation, replaced by
  `zerodds_time_service::timer_event`); corba-iiop no longer
  depends on corba-ccm.
- **BREAKING (`zerodds-transport-uds`):** `AbstractDgramConfig::recv_buf` is
  renamed `max_datagram` (default 65 536, was 212 992), `DEFAULT_RECV_BUF` is
  removed, `UdsAddress::Filesystem` gains `socket_mode` and `base_dir_mode`,
  `UdsConfig` gains `socket_mode`, `base_dir_mode` and `send_timeout`; the
  filesystem mode of `UdsAbstractDgramTransport` binds
  `<base_dir>/<hex32>.sock` under `/tmp/zerodds/uds`. **`zerodds-transport-shm`:**
  segment layout version 3; `shared_memory` and `libc` are optional under
  `std`.
- **BREAKING (`zerodds-xrce-agentd`): the key `limits.max_pending_samples` is
  removed**; it bounded a queue the daemon never fills. A file that sets it
  stops the start with an error that names the key and the sender window that
  replaces it (`dds-xrce-1.0` §8.4.14).
- **BREAKING (`zerodds-mqtt-bridged`): `auth.sasl_users` is removed** (it fed
  a check the daemon never called); `auth.mode` takes `none`, `password`,
  `mtls` or `enhanced`, and `bearer`, `sasl` and `sasl_plain` are read as
  `password`. The daemon's own topics begin with `mqtt.own_topic_prefix`
  (default `$zerodds`); the default client id is `zerodds-bridge-<host>`
  (`zerodds-mqtt-bridge-1.0` §3, §7.2).
- **BREAKING (`zerodds-time-service`):** the public fields
  `TimeService::default_tdf` and `default_inaccuracy` are replaced by
  `with_tdf`, `with_inaccuracy`, `inaccuracy()` and `tdf_at()`;
  `new_interval` returns `BadParam` for `lower > upper` (`omg-time-1.1`).
- **BREAKING (`zerodds-grpc-bridge`): the server library hands calls out as
  `CallEvent`s and queues answers per stream** (`zerodds-grpc-bridge-1.0`
  §4). New modules `messages` and `compression`; `GrpcRequest` and the module
  `qos_translation` are removed. `zerodds-grpc-bridged`:
  `OTEL_EXPORTER_OTLP_ENDPOINT` is read as `http://host[:port]`, anything
  else stops the start; `metrics.listen` must be an IP address and port.
- **BREAKING (`amqp-dds-endpoint`, `zerodds-amqp-endpoint`, `zerodds-dcps`):
  the APIs around the AMQP container** (`amqp-1.0`,
  `zerodds-amqp-bridge-daemon-1.0`). `handle_connection` takes a
  `frame_io::Transport`; `HandlerConfig` gains `nodes`, `idle_time_out` and
  `poll_interval`, `ServerConfig` gains `nodes`; new `HandlerError::Closed`;
  `FrameIoError::UnsupportedVersion` carries the revision; `AmqpError` and
  `Outcome` move to `terminus` (re-exported from `broker`); `Peer::drained`
  takes the container; `UserSample::Lifecycle` has the new field
  `key_hash_unavailable`. A txn-id longer than 32 octets is a protocol error
  unless `TxnClient::set_txn_id_limit` admits it.
- **`zerodds-amqp-bridged`: the container id and the exit codes**
  (`zerodds-amqp-bridge-daemon-1.0` §2). The default container id is
  `zerodds-bridge-<host>` from `gethostname`, no longer from `$HOSTNAME`; a
  failed TLS handshake, SASL exchange or open before the first connection
  ends with exit 4, 5 or 6 also without `--once`; a broker open with fewer
  channels than links is exit 6 (was 2).
- **BREAKING (`zerodds-dlrl`): the API follows the PSM of DDS 1.2 §8.2.1**
  (`dlrl-1.2`). `DlrlException` moves to the module `error`;
  `UNLIMITED_RELATED_OBJECTS` is a `RelatedObjectDepth` (`i16`); the remove
  of `List`, `Set`, `StrMap` and `IntMap` and `Set::remove_object` return a
  boolean instead of raising `NoSuchElement`; `Cache::attach_listener`,
  `detach_listener`, `enable_updates`, `disable_updates`, `find_home_by_name`,
  `find_home_by_index`, `CacheAccess::purge`, `Contract::set_depth`,
  `set_scope`, `Selection::set_listener`, `ObjectRoot::is_modified`,
  `which_contained_modified` and `is_attribute_modified`, the queries of
  `Set` and the listings of `ObjectHome` return a `Result`.
- **BREAKING (`zerodds-websocket-bridge`, `zerodds-bridge-security`): the
  WebSocket library API** (`websocket-rfc-6455`, `zerodds-ws-bridge-1.0`).
  `InsecureSplitmixProvider` is removed; `generate_masking_key` and
  `MaskingKeyProvider::next_key` return `Result<[u8; 4], EntropyError>`;
  `validate_wire_status_code` refuses the undefined codes of 1000 to 2999;
  `parse_client_request` refuses a request without `Host`, another method
  than GET, below HTTP/1.1, or a key that is not 16 octets; `SendError`,
  `HandshakeError`, `CodecError` and `NegotiationError` have new variants;
  `ClientHandshake` has `origin`, `DaemonConfig` new fields.
  `AuthMode::Jwt` carries `key: JwtKey` (RS256 or ES256) instead of
  `pkcs1_pubkey_der`. `auth.mode: none` on a listen address that is not
  loopback is a configuration error; the default listen address is
  `127.0.0.1:8080`; the nine metric families `zerodds_ws_*` without labels
  are replaced by `zerodds_ws_bridge_*`.
- **BREAKING (`zerodds-transport-tcp`, `zerodds-rtps`): TCP framing and
  locator kinds** (`zerodds-tcp-transport-1.0` §1.1, §2.3, §2.4, §3.6, §5.1).
  `FramingError` is `#[non_exhaustive]` with `Closed` for the end of a
  stream on a frame boundary; `accept_one` returns an error for a
  connection closed inside a frame (it returned `Ok`). `send` refuses a
  payload above 16 MiB before it connects. A send to a peer that closed its
  connection connects anew in the same call; a frame written before the
  close arrived can be lost with `Ok` and is counted. An outgoing connection
  claims its listener's port as logical port, and the source of its frames
  is that listener. `set_tcp_kinds_fast_dds` is removed: the locator kinds 4
  and 8 are the variants `LocatorKind::Tcpv4Kind4`/`Tcpv6Kind8`, chosen per
  runtime by `transport.tcp_locator_kinds`. A runtime with a TCP transport
  announces its TCP listener as a metatraffic unicast locator beside the UDP
  one.
- **`zerodds-xml`: the Boolean and number forms of DDS4CCM 1.1 §7.4.2.1
  Table 7.1** (`dds4ccm-1.1` §7.4.2.1). `yes`, `no`, `BOOLEAN_TRUE`,
  `BOOLEAN_FALSE` in every case, hexadecimal numbers in the numeric fields of
  a QoS policy, a negative `ownership_strength` or `transport_priority`,
  `LENGTH_UNLIMITED` in those two and the spaces around a partition name are
  vendor forms: the default reading refuses them with `XmlError::VendorForm`
  (`True` ended with `ValueOutOfRange` before), `ReadOptions` with
  `VendorForms::Accept` reads and reports each once per element.
- **`zerodds-idl-lower`: template modules** (IDL 4.2 §7.4.12.4). The body of
  a template module names what the scope of its declaration declares; a
  `<sequence_type>` formal parameter over an earlier formal is checked
  against the actual, comparing element types through their typedefs by
  kind, width, bound, digits and dimensions.
- **BREAKING (`zerodds-ccm`): the DDS4CCM data model is the one of the
  specification.** `dds4ccm::BasicPortKind` names the 13 interfaces of
  §7.2.2.1, `ExtendedPortKind` the six port types of §7.2.2.2,
  `ConnectorKind` the connectors and `ThreadingLevel` the levels of the
  threading policy. Removed, because the specification does not name them
  and nothing read them: the port kinds `MultiTopicReader`,
  `ContentFilteredReader`, `QueryConditionReader`, `WaitsetReader`,
  `ConnectorThreadingPolicy`, `Connector`, `ConnectorPattern`,
  `qos_profiles`, `DlrlPort`, `DlrlPortKind`, `IdlOutputForm`.
- **BREAKING (generated C): an `@external string`, `wstring` or `fixed`
  member is owned by its aggregate** (`dds-xtypes-1.3` §7.5.1.2.3.1). It is
  owned like every other external member, a union branch included:
  `zd_fini_<T>` frees its characters, a deep `zd_copy_<T>` copies them, and a
  copy into an object that already holds one writes into its characters
  (`ZD_COPY_REUSE`) or frees them; it was assigned and never freed. An
  application that points such a member at a literal or other storage of its
  own sets it to NULL before `zd_fini_<T>` and before the object is the
  destination of a copy. A sample a generated decoder filled is not passed to
  `zd_fini_<T>` and is not a destination.
- **Generated C: `zd_copy_<T>` and `zd_copy_with_<T>` copy a sequence or map
  behind an `@external` or `@optional` member with its elements**
  (`dds-xtypes-1.3` §7.5.1.2.3.1), at every nesting depth; the header was
  assigned and `_buffer` shared with the source. `zd_fini_<T>` finalises the
  elements and frees a buffer the collection owns (`_release`). Table 45
  "Deep Copy | Reuse": the copy answers false where an existing sequence or
  map has `_maximum` below the source's `_length`, or an existing string is
  shorter than the source. A member behind an external or optional pointer
  whose arrays and collections nest 64 levels or deeper is refused with an
  error that names the member.
- **Generated C: `zd_init_<T>` of a union sets `_d`** to the default value of
  the discriminator type (DDS-XTypes 1.3 Table 9) and clears the branches; it
  left `_d` as it was, and `zd_fini_<T>` and the copy read `_d`. A `_d`
  written before `zd_init_<T>` is overwritten.
- **`zerodds-coap-bridge`: the DTLS transport is OpenSSL, blocking**
  (feature `dtls`; ADR 0014 supersedes ADR 0011). webrtc-dtls, webrtc-util,
  tokio, pem and rustls leave the feature; it links libssl 3.2 or later
  (`dtls-vendored-openssl` builds OpenSSL from source). `dtls_transport`
  keeps its type names and becomes blocking: `DtlsCoapSession::send_message`
  and `recv_message(timeout)` take `&mut self`, `waker()` interrupts a
  receive; `DtlsCoapServer::accept(timeout)`; `DtlsCoapClient::connect` takes
  a `zerodds_dtls_openssl::ClientConfig`, `connect_verified` a CA file and
  checks the server's certificate and name, `connect_rpk` is new;
  `load_certificate`, `load_client_cas` and `connect_with_certificate` are
  gone (a key in SEC1 or PKCS#1 form is read as well). A client no longer
  accepts a server certificate unchecked. The daemon serves a DTLS session
  on a thread of its own; a bind or credential error of the DTLS listener
  stops the start (exit 4) instead of being only logged.

- **`zerodds-codec`: a sample read with a loan costs no MD5, no lock and
  no `String` per sample.** `key_material_from_body` of a type that borrows
  wrote the key holder twice and hashed it for every sample; it writes it
  once and keeps the KeyHash while the holder is the one the thread saw
  last. `model_of` kept every type's model in one map behind a lock and
  asked it per value encoded or decoded; the model a thread asked for last
  is kept beside it. `LoanExt::read_as` compared the two type names through
  two copies. Measured on the Linux test host with a reader taking with a
  loan (`crates/codec/examples/zerodds_perf_loan.rs`), 1 kB, BEST_EFFORT,
  the writer batching: 2.7 → 2.15 µs of CPU per sample, 71 → 94 % received
  of 960 kS/s written; the owned take beside it 2.0–2.3 µs.

- **`zerodds-opcua-bridged`: the answer to a client's Write is the outcome
  of the write into DDS** (`zerodds-opcua-server` `Server::set_write_commit`,
  `zerodds-opcua-bridge`). A Write the AddressSpace accepted was answered
  `Good` and written into DDS by the poll 100 ms later, where a failure was
  only logged. Now the daemon writes into DDS before the client is answered;
  a value that does not encode for the topic's type or that DDS does not
  take is answered `Bad_CommunicationError` and taken back out of the
  AddressSpace.

- **`zerodds-opcua-bridged`: the DataTypes of a topic's type and the value
  of its aggregate Variables** (DDS-OPCUA Gateway 1.0 §9.2). Every
  structure, union, enumeration and bitmask is a `<Name>DataType` node with
  its `DataTypeDefinition` and its `Default Binary` encoding, a structure
  also a `<Name>VariableType`; every Variable carries its DataType,
  ValueRank and TypeDefinition (all were `BaseDataType` before). The Value
  of a structure, union or bitset Variable is its ExtensionObject (OPC
  10000-6 §5.2.6 to §5.2.8), of a collection of structures the array of
  them, of a `map` its `KeyValuePair`s; a client writes it whole. A bitmask
  is an `OptionSet` (Table 9.12), no longer an integer. A union's
  discriminator is the leaf `SwitchField`. A collection whose elements are
  collections has a Variable per inner collection (§9.2.5.2.2.5); a sample
  of such a type was refused. Checked against the client of
  `asyncua` (FreeOpcUa), which loads the definitions and reads and writes
  structures, unions and optional members.

- **`zerodds-opcua-bridged`: the SKS pushes keys to its push targets**
  (OPC 10000-14 §8.6, §8.7): `KeyPushTargets` with `AddPushTarget`,
  `RemovePushTarget` and the folder Methods, a `PubSubKeyPushTargetType`
  Object per target with `ConnectSecurityGroups`,
  `DisconnectSecurityGroups` and `TriggerKeyUpdate`; the daemon opens a
  SignAndEncrypt channel to the target with its server's certificate and
  calls `SetSecurityKeys` at half the key lifetime, after an error after
  the `RetryInterval`. **`zerodds-opcua-server`:
  `AddressSpace::remove_reference`.**

- **`zerodds-opcua-bridged`: SecurityGroups and their folders added and
  removed at run time, and the SKS roles** (OPC 10000-14 §8.5, §8.8):
  `AddSecurityGroup`, `RemoveSecurityGroup`, `AddSecurityGroupFolder`,
  `RemoveSecurityGroupFolder` and `SupportedSecurityPolicyUris` on the
  `SecurityGroups` folder; `opcua.server.roles` with
  `security_key_server_admin`, `security_key_server_access` and
  `security_key_server_push`. **`zerodds-opcua-server`:
  `AddressSpace::add_method_mut`, `call_mut` and `remove_subtree`** for a
  Method that adds or removes nodes.

- **`zerodds-opcua-bridged`: the `DataSetMetaData` of a subscriber
  describes its fields and their DataTypes** (OPC 10000-14 §6.2.3.2): the
  DataType, ValueRank, ArrayDimensions and built-in type of each field
  from its DDS type, a `DataSetFieldId` per field (all were zero), the
  namespaces and the `structureDataTypes`/`enumDataTypes`. A RawData
  DataSet with an array field was read as a scalar (every field had
  ValueRank −1), a field whose sequence was empty in the type's zero value
  was read as an Int32, and a field naming no part of the type was taken
  as an Int32. **`zerodds-opcua-server`: the `Server` Object with
  `ServerArray` and `NamespaceArray`** (OPC 10000-5 §8.3.2,
  `AddressSpace::ensure_server_object`, `server::APPLICATION_URI`).

- **`zerodds-opcua-bridged`: `fixed<P,S>` is an OPC UA `Decimal`** (OPC
  10000-6 §5.1.10), both directions; a type with a `fixed` member was not
  converted.

- **`zerodds-opcua-bridged`: PubSub keys from a Security Key Service, and
  the daemon as one** (OPC 10000-14 §5.4.5, §8, §9.1.3.3; features `crypto`
  and `pubsub-security`). A secured PubSub connection had one static key.
  Its `security.key_source` is now `static`, `local` (the daemon's own
  SecurityGroup), `sks` (pulled with `GetSecurityKeys` over an encrypted
  session, again at half the key lifetime and when a message names an
  unknown token) or `push` (`SetSecurityKeys`); the keys rotate as the SKS
  says. `opcua.server.security_groups` makes the daemon an SKS: keys from
  the operating system's random source, `GetSecurityKeys`,
  `GetSecurityGroup`, a `SecurityGroupType` Object per group with
  `InvalidateKeys` and `ForceKeyRotation`. `zerodds-opcua-server`: a Method
  handler gets the session's user and the security of its channel
  (`MethodContext`), and `AddressSpace::add_method` adds a Method with its
  `InputArguments`/`OutputArguments`. `zerodds-opcua-pubsub`:
  `GetSecurityKeys` follows §8.3.2 (`RequestedKeyCount` 0 is the current key
  alone, an unknown `StartingTokenId` the oldest key, `TimeToNextKey` the
  time the owner sets); past keys are kept; the method arguments as
  Variants.

- **`zerodds-opcua-bridged`: a PubSub subscriber of a struct with a member
  `value` writes its value.** The subscriber took every DataSet field named
  `value` for the one field of a scalar topic and wrote the struct's
  default, 0, into DDS. It read one NetworkMessage a tick; a publisher
  that sent faster than the daemon ticked left its values ever further
  behind. It reads what is there now (at most 256 a tick). Several
  subscribers of one multicast group on one
  host each bind the group's port now (`zerodds-opcua-pubsub`
  `UdpTransport::bind_shared`, `SO_REUSEADDR`/`SO_REUSEPORT`); the second
  failed with "address in use".

- **Two `zerodds-opcua-bridged` on one host and domain no longer share a
  GUID prefix.** The prefix came from the daemon's name and the domain
  alone; it now includes the address the daemon's server listens on.
  `zerodds-rtps`: an ACKNACK that acknowledges more than the writer wrote
  (what a reader of the other daemon's writer of the same GUID sent)
  acknowledges what was written; before, the next HEARTBEAT announced
  firstSN beyond lastSN + 1, and a debug build stopped its tick thread on
  the assertion that catches it.

- **`zerodds-opcua-bridged`: a topic whose type is in no IDL file gets
  its type from the remote endpoints of the topic** (DDS-XTypes 1.3
  §7.6.3.3). A gateway entry whose type no `opcua.idl` file declared stopped
  the start. Now the daemon asks the remote endpoints that announce a
  complete `TypeIdentifier` for the type (`getTypes`,
  `getTypeDependencies`) and builds the topic when the type is there; this
  holds for both connection directions, for client nodes and for PubSub
  publishers and subscribers. The daemon's own endpoints announce their
  type and answer for it. `zerodds-dcps`: `DiscoveredEndpointInfo` carries
  the complete identifier of a remote endpoint's type
  (`complete_type_identifier`), read from its `PID_TYPE_INFORMATION` in
  either byte order; `SerializedTypeSupport::type_identifier` and
  `type_objects` are public.

- **`zerodds-opcua-bridged`: the elements of an array or a sequence of
  structures have values** (DDS-OPCUA 1.0 §9.2.5.1.2.3, §9.2.5.2.2.3): one
  Variable per element, `<TypeName>_<index>`, an ordered component of the
  collection's Variable (`zerodds-opcua-server`
  `reference_types::HAS_ORDERED_COMPONENT`), with the members under it. The
  collection was a valueless node before.

- **`zerodds-opcua-bridged`: a Write of an array value reaches DDS.** A
  Variant written to a leaf that is an array or a sequence of scalars was
  dropped: the sample went out with the collection it had before. It now
  replaces the collection.

- **`zerodds-opcua-bridged`: `long double` and `bitset` have values.** A
  type with a `long double` or a `bitset` member was not converted at all.
  `long double` is now a `ByteString` of 16 octets (DDS-OPCUA 1.0 §9.2.1), a
  `bitset` the structure of its named bitfields, one leaf each; both
  directions. `zerodds-types` exports `dynamic::Float128`.

- **`zerodds-opcua-bridged`: a `map` key a DDS sample brings gets its node
  and its DataSet field.** The AddressSpace and the PublishedDataSet were
  built once from the type's default sample, whose maps are empty, so the
  value of every map entry was reported as an unmatched path and reached no
  client. Now the entry's Variable is created under the map member's node
  when the sample is applied, and a PublishedDataSet gets the field appended
  with a new `MinorVersion` (`zerodds-opcua-pubsub` `Publisher::append_field`).

- **Debian: `zerodds-opcua-bridge` is declared in the control file**
  (`packaging/linux/deb/control.tmpl`); `assemble-debs.sh` built the package
  and the control file did not name it. `zerodds-opcua-bridged.yaml(5)` and
  the example configuration name the same keys.

- **`zerodds-opcua-bridged`: `log_level` filters the log.** The value was
  read and not used; every line went to stderr. A line now carries its
  level and is written when the level reaches `log_level`; a decode failure
  and a failed DDS write name their topic.

- **A DataWriter applies the content filters of its remote readers**
  (DDSI-RTPS 2.5 §8.7.3; `zerodds-rtps`, `zerodds-dcps`). A typed DataWriter
  evaluates the DDSSQL filter a matched reader announces in its subscription
  (`PID_CONTENT_FILTER_PROPERTY`) against each sample. A sample that passes
  goes out with `PID_CONTENT_FILTER_INFO` (§9.6.4.1: the signatures of the
  filters applied and their results); the first sample of an instance that
  does not pass after one that did goes out as a DATA without payload and
  with the FilteredFlag (§8.7.3.2, §8.7.3.4); a further one is a GAP with
  `filteredCount` 1. A filter of another class, an expression that does not
  parse or names a field the writer's type does not have, and the 33rd
  filter of one writer are left to the reader, as is every filter of a
  writer that has only serialized samples (the runtime API, the C API). The
  reader keeps applying its own filter. Not measured against another
  vendor's reader or writer.

- **A sample KEEP_LAST replaced no longer counts in the flow-control window**
  (`zerodds-rtps` `ReliableWriter`). The window counted every sample sent
  until the readers acknowledged it, also one the history no longer held and
  the writer could not send again, so a RELIABLE writer with KEEP_LAST waited
  up to `max_blocking_time` after every 8 MiB. DDS 1.4 §2.2.3.18 has a
  KEEP_LAST writer keep the latest `depth` values and discard the older
  ones; now the window counts what the history holds. Measured on the Linux
  test host: the self pair with KEEP_LAST 64 and 8 KiB samples, p99.9 60 to
  94 µs over five runs, 100 ms in each run before. A KEEP_ALL writer is held
  as before.

- **The flow-control window of a writer with reliable readers is 8 MiB by
  default, 512 KiB before** (`writer.unacked_window_bytes`,
  `ZERODDS_WRITER_UNACKED_WINDOW`; `zerodds-rtps`
  `DEFAULT_UNACKED_WINDOW`). With the specification's
  `heartbeatResponseDelay` of 500 ms (DDSI-RTPS 2.5 §8.4.7.1) a reader
  acknowledges twice a second, so a writer moves one window per 500 ms.
  Measured on the Linux test host (`net.core.rmem_max` 4 MiB, the host
  reserved exclusively, `tests/perf/speed/speed.py`, row `zerodds`, three
  runs, median) with 512 KiB, 8, 16, 32 and 64 MiB: RELIABLE 12.0, 142,
  146, 146 and 148 kS/s at 64 octets; 1.01, 15.5, 31.1, 56.5 and 116 kS/s
  at 1 KiB; 0.026, 0.262, 0.509, 0.873 and 1.25 kS/s at 64 KiB, where the
  reader's kernel dropped 0, 0, 133, 593 and 1361 datagrams over the three
  runs. 8 MiB is the largest size without a dropped datagram. The round
  trip of a 1 KiB sample: p99.9 100 ms with 512 KiB, 90 µs with 8 MiB; of a
  64 KiB sample p99 stays at 100 ms (RELIABILITY `max_blocking_time`), with
  every size. BEST_EFFORT is not held by the window.

- **`tools/omg-xtypes-test-main`: the suite's answers are the client's
  defaults.** On the four axes where the OMG dds-xtypes suite expects another
  answer than the clause (README "Where the suite expects another answer than
  the clause"), the client now takes the suite's without flags:
  `--key-member-bounds ignored`, `--defaulted-discriminator-member
  stream-value`, `--strong-assignability names_ignored` (unless
  `ZERODDS_STRONG_ASSIGNABILITY` names one), `--key-on-union-discriminator
  carried` as before. The official matrix starts the client with a case's
  arguments only; the runtime's defaults stay the clause's, and the flags
  give the clause's reading. Measured on the Linux test host, every case Dust
  0.16.0 <-> ZeroDDS: without flags 305 of 335 in each direction, the same as
  with the four flags.

- **A generated type reads its key members alone** (`zerodds-lang-rules`
  `decode_keys…`, `zerodds-build`, `zerodds-dcps`
  `DdsType::decode_key_members`, `zerodds-wire` `Reader::skip_*`, XTypes 1.3
  §7.6.8): a `@final` or `@appendable` structure with a `@key` member gets
  a read of the key members that steps over every other member — a
  primitive, a `string`, a sequence or array of primitives, anything a
  DHEADER delimits — or reads and drops it, and leaves it at its default.
  Test `xtypes_7_6_8_decode_key_members_gives_the_key_of_the_whole_sample`
  (a consumer build): the KeyHash is the whole sample's in XCDR2 and XCDR1,
  both byte orders. `interop::ShapeType` reads its `color` alone.
- **A BEST_EFFORT DataReader past its RESOURCE_LIMITS takes its channel
  in by the eighth of its limit, by key alone** (`zerodds-dcps`,
  `ReaderRoom`, `DataReader::ingest_for_room`): a take-in run walks the
  whole cache, and one run per sample past the limit kept the receive
  thread busy; the run now admits by the key members where no filter and
  no EXCLUSIVE ownership needs the value, which is decoded when it is
  taken. Linux test host, BEST_EFFORT KEEP_ALL, `max_samples` 100 000,
  1 KiB, the subscriber taking every 3 s: 65 040 instead of 785 293
  datagrams dropped by the kernel in 15 s, peak 330 MB. Admitting by key
  alone made no difference measured on its own (785 293 either way).
- **The runtime computes a KeyHash from the key members alone**
  (`zerodds-wire-codec` `key_of_sample`, `decode_with`, `DecodePlans`;
  `zerodds-dcps` `SerializedTypeSupport::key_material_from_body`, XTypes 1.3
  §7.6.8): for a sample whose writer sent no `PID_KEY_HASH`, the runtime
  read the whole body dynamically to hash its key; it now reads the key
  members and steps over the others (a primitive, a `string`, a sequence or
  array of primitives, anything behind a DHEADER or an EMHEADER). Linux
  test host, release build, a kilobyte of octets before the key: 3.3 µs
  instead of 92 µs per sample. Keeping the decoder's layout plans per type
  (`DecodePlans`) made the whole read 1 % faster (92.8 → 91.5 µs). Test:
  `xtypes_7_6_8_the_key_from_the_body_is_the_key_of_the_whole_sample`
  (seven types, XCDR1 and XCDR2, both byte orders).
- **A derived type that owns its fields reads its key from a body by the
  plan** (`zerodds-wire` `codec::key_holder_from_body`; `zerodds-codec`
  `key_material_by_plan`; `zerodds-derive`; XTypes 1.3 §7.6.8): its
  `DdsType::key_material_from_body` reads the key members into the key
  holder and steps over every other member by the plan, without building
  a value, so a reader that admits by key — after `take_loan`, or past a
  BEST_EFFORT reader's limit — decodes no sample for its instance. A shape
  the read does not take (a final union on the way, an `@optional` key
  member, a key member a writer left out, a PL_CDR1 parameter list) answers
  `None`, and the reader reads the whole sample as before. Test
  `xtypes_7_6_8_the_key_read_by_the_plan_is_the_key_of_the_whole_sample`:
  final, appendable and mutable types with a nested key struct, strings,
  sequences, an array and an `@optional` member, under XCDR1 and XCDR2 in
  both byte orders, give the KeyHash and holder of the whole sample.
  Measured on the Linux test host (release build, 2 408 octets): 1.13 µs
  per sample against 3.47 µs to decode the sample and key the value.
- **A DATA's in-line QoS of only PID_KEY_HASH and PID_STATUS_INFO is read
  in place** (`zerodds-rtps`, `DataSubmessage::inline_qos` is an
  `inline_qos::InlineQos`; DDSI-RTPS 2.5 §9.4.5.3.2): such a list, the
  in-line QoS of almost every sample, is held without an allocation, as
  Cyclone DDS's `ddsi_plist_quickscan` reads it; any other list is parsed
  into a `ParameterList` as before. `InlineQos::key_hash` and
  `status_info` answer for both forms, `parsed` gives the list for the
  other parameters, `to_list`/`into_list` the whole list, and a list built
  for a DATA goes in with `.into()`. Test
  `ddsi_9_4_5_3_2_inline_qos_read_in_place_is_what_the_parser_reads`: the
  same parameters, octets taken and refusals as the parser, for both
  orders, both byte orders, both list ends, PAD, IGNORE, a duplicate, the
  must-understand bit, a wrong length and a cut-off list. Measured on the
  Linux test host (1 kB samples, BEST_EFFORT, six pairs in alternating
  order): 0.26 instead of 1.26 allocations per sample on the receive
  thread, 6.8–7.0 % fewer user-space instructions per sample in the
  subscriber; the writer is unchanged.
- **An in-line QoS value of up to 24 octets no longer has an allocation of
  its own** (`zerodds-rtps`, `Parameter::value` is a `ParameterValue`,
  `INLINE_VALUE`; DDSI-RTPS 2.5 §9.4.2.11): PID_KEY_HASH, PID_STATUS_INFO
  and the other short values lie in the `Parameter`, a longer one in a
  `Vec<u8>`. `ParameterValue` dereferences to `[u8]`, compares with
  `[u8]`, `Vec<u8>` and arrays, and is built with `.into()` from them.
  Measured on the Linux test host (1 kB samples, BEST_EFFORT, three pairs
  in alternating order): 1.25 instead of 2.26–2.30 allocations per sample
  on the receive thread, 1.7 % fewer user-space instructions per sample in
  the subscriber; the writer is unchanged.
- **A received datagram is a `Payload`** (`zerodds-transport`,
  `ReceivedDatagram::data`; `zerodds-rtps` `Payload`; `zerodds-dcps`
  `SampleBytes`): a payload is a range of an `Arc<[u8]>` or of a shared
  `Vec<u8>`, which it takes over without a copy. A transport builds `data`
  with `.into()` from a `Vec<u8>`, an `Arc<[u8]>` or a `&[u8]`. Measured on
  the Linux test host (1 kB samples, BEST_EFFORT): the receive thread's CPU
  time per sample is unchanged (1.15–1.17 µs).
- **A writer no longer copies its QoS for every sample to learn the
  in-line QoS length** (`zerodds-rtps`, `ReliableWriter`, DDSI-RTPS 2.5
  §8.4.9.2.4, §8.4.14.1): the length the fragment size is made of is
  counted from the parts. Measured on the Linux test host (1 kB samples,
  BEST_EFFORT, two runs each): 707–712 instead of 596–610 kS/s written,
  4.1 instead of 14.1 allocations per sample on the writing thread.
- **The receiver state no longer allocates per submessage** (`zerodds-rtps`,
  `ReceiverState`, DDSI-RTPS 2.5 §8.3.4): its reply-locator lists are a
  `ReplyLocators` that holds one locator in place. Measured on the Linux
  test host (1 kB samples, BEST_EFFORT, 600 kS/s for 15 s): 20.2 instead
  of 59.7 million allocations on the receive thread; the CPU time per
  sample is unchanged within the spread of the measurement.
- **The Windows platform jobs of the weekly run and of a release candidate
  start after every job on the CI runner host** (the stage `windows`;
  projector #5604, decision 12): the Windows runner shares the
  virtualization host's disk with the CI runner host, and its tests ran into
  their 25 s beside the CI runner host's builds. `crate-tier-record` moved to the stage `record`
  after them. Weekly run 9186: the Windows jobs started 3 s after the last
  job of the CI runner host, 11 of 11 green, the slowest of 3868 test results 4.3 s.

- **The speed pillar's clones fetch with the CI job's token** instead of
  the speed host's git credential store, which had dropped its credential
  after a rejection (weekly run 9186, job 231127).

- **The weekly coverage jobs name a negative line count and fail** instead
  of counting the line again from the regions of `cargo llvm-cov report
  --json` (`ci/coverage_jobs.py`): such a count is a test that ends with
  threads of its own still running.

- **`wireprobe-c-matrix` hands the units of a run to the compiler in
  groups**, one compiler call and one program for up to 48 units, where it
  compiled and linked each unit alone: a configuration with
  an empty cache 8.4 to 9.7 s on the CI runner host (pipelines 9068 and 9075). Its
  `expected_bytes` test runs a configuration per encoding, and the CORBA and
  ROS 2 configurations, whose rows in the table are `xcdr1` only, no longer
  compile `xcdr2`: at most 4.0 s per test with an empty cache on the Linux
  test host (two runs).

- **`ros-rmw-deb` takes rustup's toolchain and the crates.io registry from
  the cache volume of the runner host** (projector #5553): 1.4 GiB written by
  a job instead of 4.3 to 4.4 GiB (jobs 230660, 229526, 229706).

- **`integration-bindings-ffi` runs on merge** for every change to
  `zerodds-c-api`, `zerodds-cpp`, `zerodds-py`, `crates/cs` or
  `crates/ts-node`, beside the job of the touched area: the merge lane runs
  at most one job per area and, new, the jobs a specification has run on
  every push of what it covers (`merge_beside` in
  `ci/integration_scenarios.py`). zerodds-ffi-loader-1.0 §5 says so now
  in place of a `cross-lang-matrix` job on every push.

- **The C column gives a structure without members one member,
  `uint8_t zd_no_members`, that is not serialized** (C23 §6.7.2.1p8 leaves a
  structure with no named member undefined; IDL 4.2 allows one). It refused
  the structure before; the 32 cells of `empty-struct`,
  `empty-struct-as-base` and `empty-struct-in-sequence` that the C column's
  gaps file declared as a language limit now match
  `tests/interop-corpus/expected-bytes.tsv`. Cyclone DDS's idlc 11.0.1 puts
  such a structure under `#if 0` and a type using it does not compile; RTI's
  rtiddsgen 4.7.0 writes an empty structure, a GNU C extension.
- **The Flutter app of the dds-chat tutorial writes and reads XCDR2**: a
  DHEADER and members aligned to at most four octets, where it wrote neither.
- **The round trip gate compares with the last release in the same
  window** (the maintainer's decision). `speed-regression-1`
  and `-2` measure `roundtrip-1us` of the release tag (v1.0.0-rc.7, built
  by `speed-build-reference` with the checked tree's `roundtrip_1us.rs`)
  and of the checked tree in turn, five repetitions per side and cell; a
  cell is red when the median p50 of the checked tree lies more than 25 %
  above the release's. The tolerance comes from one binary measured
  against itself on the speed host: 24 cell-runs, differences -10.4 to
  +17.0 %, standard deviation 5.6 %. The stored baselines
  (`tests/perf/internal-bench/baselines.txt`, `--update`,
  `RUN_BENCH_REGRESSION_UPDATE`) are gone. rc.7 cannot measure the SHM
  cells (its SHM user transport, fixed in `9ba7af8cf3a`); the gate declares
  that per tag and measures the checked tree alone there.

- **The round trip gate measures on the exclusive speed host.** The
  release job `bench-regression` ran on a shared CI runner, where its SHM
  and SameHost cells measured above the +20 % tolerance while other jobs
  ran beside it (pipeline 8962). It is now `speed-regression`, a step of
  the speed pillar (`ci/jobs/speed-pillar.yml`, `tests/perf/speed/pillar.sh
  regression`): the same eight cells and the same gate, built by
  `speed-build` and run on the host the pillar reserves exclusively through
  the board. It blocks a release candidate and reports in the weekly run;
  `SPEED_PILLAR=regression` runs it alone, `RUN_BENCH_REGRESSION_UPDATE=true`
  keeps new baselines as an artifact.

- **`zerodds-dcps`: the last handle of a `DcpsRuntime` stops it.** Its
  worker threads, and the tick driver of an external executor, hold the
  runtime weakly and only for one datagram or one tick, not while they
  wait; when the last `Arc<DcpsRuntime>` its owner holds drops, `Drop`
  stops the threads and joins them, as `shutdown` does. Before, each
  thread held its own strong reference, and a dropped handle stopped
  nothing: the five threads of a runtime ran on until the process ended
  (measured on the Linux test host). `runtime_drop_threads.rs` checks it
  without a participant and without `shutdown`.

- **`zerodds-idl-lower`: the caller's `default_extensibility` reaches
  enumerations and bitmasks**, every type that carries an extensibility
  (XTypes 1.3 §7.3.1.2.1.8, Annex B `EnumTypeFlag`, `BitmaskTypeFlag`), as
  CycloneDDS's `idlc` applies its default; it filled structures and unions
  only, and an unannotated enumeration under a `@final` default kept the
  appendable position in its TypeObject flags.

- **A coverage item whose cited test runs in no CI job is `partial`**
  (projector #5637: `done` needs a test that is green in
  CI), and the missing run is an `open` item of its own beside it:
  `ros2-rmw.md` 17 items and `zerodds-py-1.0.md` §6.4 (the ROS 2 tests and
  check programs, projector #5540), `zerodds-ffi-loader-1.0.md` §3.6 (the
  Flutter tests, 59), `cross-vendor-validation.md` CV-18b and CV-21b (62). A
  test of `ci/manual-tests.tsv` with a green last run counts as green
  (decision 11 of projector #5604), shown apart: `dds-tsn-1.0.md` Annex A
  stays `done`; so does a test only the speed pillar's `speed-async-write`
  runs, by that job's status (three items of `zerodds-async-1.0.md`). CV-3 cites the OMG cases by their
  names in the JUnit report of `omg-rtps-fastdds`. Every coverage document's
  Test-Lauf line names the CI jobs that ran its cited tests green
  (`coverage_results.py --test-run`), not a run on a host.

- **The weekly run runs the crate tier of the packages a change of the week
  reaches** (`ci/weekly-crate-tier.yml`, `ci/weekly_crate_tier.py`): every
  package one of whose transitive dependencies, or which itself, changed
  since the last green weekly run, the first time every package. The merge
  lane runs a package's own tests only when the package changes. Its first
  run (pipeline 9041): 200 jobs, 74.2 minutes of job time, two red, one a
  test of `zerodds-routing-service` that dropped its sink runtime (fixed),
  one a C column case past 25 s under load. The
  `security-pki` contract with `zerodds-security` holds that a class id
  without versions is not PKI-DH 1.x.

- **The TypeObjects of the interop corpus are held to CycloneDDS's**
  (`crates/types/tests/type_object_bridge.rs`). The test compared this
  project's TypeObjects with its own decoder. Now
  `tests/interop-corpus/cyclone-type-objects.tsv` holds the TypeObjects
  Cyclone's `idlc` wrote for 333 corpus cases (generated from the matrix by
  `tools/expected-bytes/type_objects.py`, MD5 of each object checked
  against its identifier): the model rebuilt from Cyclone's COMPLETE object
  writes the sample as Cyclone does (`expected-bytes.tsv`, XCDR2 and XCDR1
  little endian, 630 cells), and the identifiers computed
  from the IDL, read with Cyclone's default extensibility (`@final`), are
  Cyclone's in 263 COMPLETE and 266 MINIMAL cases; the others part where
  XTypes 1.3 and Cyclone do: the must-understand bit of a union
  discriminator (§7.2.2.4.4.4.6) and of a key member (§7.2.2.4.4.4.8), the
  `hash_id` of a `@hashid` member, and Annex B's minimal type-flag mask.

- **`zerodds-float128` reads a long decimal from its first forty
  significant digits** when the two values they bound the decimal by round
  to the same binary128; only a value that close to a rounding boundary
  reads every digit
  (IEEE 754-2019 §5.12.2 still holds, checked at the tie between one and
  its successor written out to 200 digits). The exact form of the smallest
  normal value, 11 458 digits, which the JSON column writes, took 49.3 ms
  to read in a test build and takes 5.5 ms. The `dynamic_corpus` test of
  XTypes 7.5.2, which reads it 16 times, took 1.69 to 1.73 s on the Linux
  test host and takes 0.98 to 0.99 s.

- **`zerodds_dcps::runtime::setting_path` looks a name up in a table** built
  once out of `SETTINGS`, the first row of a name winning as before; it
  walked the rows per lookup, and every configuration read looks up each of
  its settings.

- **The Elixir corpus check compiles a share's cases in one Erlang VM**
  (`elixir_compiles_together` in `crates/lang-rules/tests/elixir_end_to_end.rs`)
  and unloads a case's modules before the next; a share that does not pass
  cleanly goes through `elixirc` case by case as before. All Elixir codegen
  tests are one job, `integration-codegen-elixir`: 107.0 s on the CI runner host (pipeline
  8976) instead of three jobs of 497.0 s together (pipeline 8967).

- **The weekly run checks each property once** (projector #5602,
  "Interop" and "The weekly run measured"). The OMG dds-rtps suite runs
  every case against Cyclone and the cases that carry a vendor's dialect
  (one per family) against Fast DDS and Connext, Connext with the
  presentation families only it runs; dds-security the permission
  combinations and protection kinds against Connext (83 of 275 cells) and
  every protection kind against CoreDX: 14 jobs instead of 26. The
  `vendor-live` jobs are four (one build of the vendor programs per job);
  the three against the Fast DDS shapes client went, the dds-rtps cases
  against Fast DDS check the same exchanges. The byte gate
  (`ci/vendor-bytes.yml`) runs when the pinned interop image, its cases or
  the recorded rows change and on a release candidate, not weekly. The
  three SwiftPM examples run in `integration-bindings-swift` as the
  programs `swift build` built: under `swift run` each ended about two
  minutes after its last line. The F# corpus is one job: the cases of a
  share go through one `dotnet fsi` (the header comment of a generated file
  had sent each case through one of its own), 16 shares instead of 256.
  `provision.sh` keeps the SDK archives once per runner host and the
  Debian packages per slot (`integration-codegen-swift` wrote 142 instead of
  3407 MiB, pipelines 8952 and 8956). `cutover-owners` went with the empty
  cutover list (B5). `ci/job_io.sh` (`JOB_IO_SCAN=1`) reports what a job
  wrote.

- **The speed pillar starts with the weekly run.** Its jobs belong to the
  pipeline itself, in its first stage (`ci/jobs/speed-pillar.yml`), and no
  longer to a child pipeline in the last stage: GitLab gives a runner the
  pending job with the lowest id, and a child pipeline's jobs are created
  after every job of its parent (the `cutover-owners` child of pipeline
  8823 was created at 04:24 and started at 05:28). Every job may fail; a
  job without a reservation or without the pipeline's build stops at once
  and says so (`tests/perf/speed/board.py`, `pillar.sh measure`), pipeline
  8863.

- **`integration-sdk` without the C++ programs of DDS-RPC.** They run in
  `integration-rpc-cpp` (`tests/integration/rpc_cpp.sh`, `zerodds-rpc`
  `cpp_*`), on a change to `zerodds-rpc` and weekly. `integration-sdk` took
  292.3 s of its 300 with them (pipeline 8791) and 163.9 s without
  (pipeline 8856); `integration-rpc-cpp` 40.8 s.

- **`bench-regression` leases its DDS domains** through
  `tests/integration/with_domains.py` (`ZERODDS_TEST_DOMAINS`) from the
  runner host's share of the band, instead of domains 140 to 175 it
  computed itself, whose RTPS ports lie in the kernel's ephemeral range.

- **The whole-corpus tests of `zerodds-interop-results` run weekly.** The
  job `interop-results` runs `--verify` and the 12 tests in the cargo
  profile `corpus`, a test build with `opt-level = 2`: 4.0 to 16.4 s each
  instead of 22.5 to 75.3 s, the job 113 s (pipelines 8854, 8877). Four tests went: they compared
  the committed tree, ledger, tables, generated documents and page with a
  fresh run, which `--verify` does.

- **The first job of each coverage chain fetches no artifacts** of the
  jobs before it; it uses none (17.5 and 17.3 s in pipeline 8823).

- **`ci/full.yml` is deleted.** No pipeline included it; its last job,
  `test`, only carried the `--exclude` list of the packages cut over to the
  crate tier. That list is `ci/cutover-packages.txt` now, one package per
  line, and `ci/cutover_gate.py --check` also fails on a name there that is
  no package of the workspace. `ci/select_merge.py` loses the child
  configuration that included the file (no job called it; the merge lane is
  `ci/merge_lane.py`).

- **`macos-bundle` runs by hand in the release packaging check**
  (`RELEASE_PACKAGING_CHECK=true`, `RELEASE_PACKAGING_JOB=macos-bundle`;
  `ci/jobs/macos-bundle.yml`, which `ci/full.yml` includes for release
  tags). Its manual rule on a push to `main` never fired, because a push
  pipeline does not include `ci/full.yml`. The job does not let `brew
  style` install gems into the runner's Homebrew.

- **Rust toolchain 1.97.1 (Ferrocene 26.08).** `rust-toolchain.toml` pins
  1.97.1, the workspace declares `rust-version = "1.97"`; the CI image
  (`ci/Dockerfile.rust`, base `rust:1.97.1-slim-trixie`), the tool pins, the
  GitHub workflows, the `.deb`/`.rpm` builds and the Docker images under
  `packaging/docker/` follow. `rust-toolchain.toml` lists the Ferrocene 26.08
  targets; `aarch64-unknown-linux-gnu` is not one of them. The code follows
  the lints of clippy and rustdoc 1.97: nested `if let` as let chains,
  `is_multiple_of`, derived `Default`, `ptr::slice_from_raw_parts_mut`
  instead of a reference cast, and intra-doc links that name a crate by its
  Rust name.

- **Release files.** `source.tar.gz` comes from `git archive` with one top
  directory `zerodds-<version>/`; one `SHA512SUMS` over all release files is
  signed with minisign (`SHA512SUMS.minisig`) and keyless with cosign
  (`SHA512SUMS.cosign.bundle`); the per-file signatures of the Linux builds,
  never published, are gone (`de738d7e0c1`).

- **Homebrew.** The macOS release jobs build the bundle the formulae
  install; `publish-distros.yml` renders the formulae from the release,
  installs them on macOS and pushes the tap. Formulae point to
  `zero-objects/zero-dds` (`de738d7e0c1`).

- **RPM repository.** The pull deploy of `packages.zerodds.org` is in the
  repository (`packaging/linux/repo-server/sync-zerodds-packages`). It
  verifies `SHA512SUMS.minisig` and every package against `SHA512SUMS`,
  signs every `.rpm` with the repository key and publishes it only after
  the signature verifies against `zerodds.gpg`, and writes one `.repo` file
  per distribution (`zerodds-fedora.repo`, `zerodds-rhel-9.repo`,
  `zerodds-opensuse-leap-15.6.repo`). The release workflow installs every
  `.rpm` from a signed local repository with `gpgcheck=1` before
  publishing (`01cee6e5cfe`, `4e52e463515`).

- **Crate docs follow the code** in `durability-store-file`, `cli-common`,
  `corba-rt`, `corba-rust`, `corba-cos-notify`, `opcua-pubsub`,
  `recorder-decode` and `opcua-server` (`e398c0db084`).

### Security

- **The OPC-UA crates move to `rsa` 0.10.0, outside RUSTSEC-2023-0071**
  (GHSA-c38w-74pg-36hr, the Marvin attack: a timing side channel on
  operations with the RSA private key; projector arc 32, #13861).
  `zerodds-opcua-uacp` decrypts the RSA-OAEP of every incoming `OPN` and
  signs with RSA-PKCS#1-v1.5 and RSA-PSS; under `rsa` 0.9.10 that ran on
  the non-constant-time arithmetic the advisory names. `zerodds-opcua-uacp`,
  `-opcua-server` and `-opcua-bridge` take `rsa` 0.10 with its RustCrypto
  line (`sha1`/`sha2` 0.11, `hmac` 0.13, `rand_core`/`rand` 0.10), and every
  operation with the private key — the OAEP decryption, both signatures —
  is now blinded with the caller's RNG (`oaep_decrypt_with_rng`,
  `pkcs1v15_sign_with_rng`, `pss_sign_with_rng`). The SecurityPolicies
  `Basic256Sha256`, `Aes128_Sha256_RsaOaep` and `Aes256_Sha256_RsaPss`
  compute what they computed: the same algorithms and parameters (OAEP with
  SHA-1 or SHA-256 for hash and MGF1 and an empty label, PSS with
  MGF1-SHA-256 and a 32-octet salt), the same deterministic octets (the
  PKCS#1-v1.5 signature does not depend on the blinding; HMAC-SHA256 and
  P_SHA256, now from `hmac` 0.13 and `sha2` 0.11, are held to RFC 4231 and
  RFC 5246 by the unit tests of `crypto.rs`), and the OAEP and PSS outputs
  stay randomized. New test
  `crates/opcua-uacp/tests/openssl_vectors.rs` holds the RSA side to the
  OpenSSL command line (`tests/fixtures/generate_openssl_vectors.py`):
  this crate's PKCS#1-v1.5 signature is OpenSSL's to the octet, OpenSSL's
  PSS signature verifies, and an `OPN` chunk OpenSSL signed and encrypted
  opens under each of the three policies. API, `zerodds-opcua-uacp::crypto`:
  `open_asymmetric_chunk` takes the RNG as its first argument; the
  operations take `R: TryCryptoRng + ?Sized`; the re-exports are
  `CryptoRng`, `Rng`, `TryCryptoRng`, `TryRng` (`rand_core` 0.10) in place
  of `CryptoRngCore`, `RngCore`, and `RsaPrivateKey`/`RsaPublicKey` name
  `rsa` 0.10's `PrivateKey`/`PublicKey`. `ServerSecurity::rng` and
  `ClientSecurity::rng` (`zerodds-opcua-server`) are `Box<dyn CryptoRng +
  Send>`; the OS RNG is `rand_core::UnwrapErr(rand::rngs::SysRng)`.
  `rsa` 0.9.10 stays in `Cargo.lock` under `cms` 0.2.3 (its `builder`, used
  by `tools/secure-permissions`, which signs with ECDSA) and
  `zenoh-transport` 1.10 (a private key only with `transport/auth/pubkey`
  or `transport/unicast/max_links` above 1 in an operator's zenoh
  configuration); no stable `cms` or `zenoh` is on `rsa` 0.10. `deny.toml`
  states both paths at RUSTSEC-2023-0071 and skips the 0.9/0.10 pairs of
  `rsa`, `pkcs1`, `pkcs8`, `spki`, `der`, `pem-rfc7468`, `signature` and
  `sha1` in `[bans]`. `rsa` 0.10 requires `crypto-bigint` 0.7.11, so the
  lock moves the `crypto-bigint` of `zerodds-security-crypto` (RSA-PSS) and
  `zerodds-security-keyexchange` (`DhModp2048_256`) from 0.7.9 to 0.7.12
  (0.7.11: constant-time fixes on Thumb-1; 0.7.12: no branch on the modulus
  in `BoxedMontyParams::new`); `zerodds-security-keyexchange` requires
  0.7.11 and counts bits with `bit_width_vartime`, the name 0.7.11 gives
  `bits_vartime`.
- **`url` 2.5.9 closes RUSTSEC-2026-0592**, a stack overflow in
  `Url::origin()` on nested `blob:` URLs; `url` comes in through
  `zenoh-link-ws` under `zerodds-zenoh-bridge`. `form_urlencoded` 1.2.3 with
  it.
- **`rusqlite` 0.41 closes RUSTSEC-2026-0459.** The SQLite that
  `libsqlite3-sys` 0.30.1 bundled (before 3.54.0) can return uninitialized
  page-cache memory when a database is opened with a `-wal` file of another
  page size. `zerodds-durability-store-sqlite`, `zerodds-recorder-decode`
  and `zerodds-record` take `rusqlite` 0.41.1 with `libsqlite3-sys` 0.39.1
  (SQLite 3.54.1); the API they use did not change.

## [1.0.0-rc.7.7] — 2026-11-10

Five crates on crates.io only; no other channel.

### Added

- `zerodds-build` `Config::rust_naming`, `zerodds-idlc --rust-naming` and
  `@rust_mapping(apply_naming_convention = ...)`: the Rust naming scheme
  after RFC 430 (GitHub #61; the Unreleased section above), in
  `zerodds-lang-rules`, with the annotation in `zerodds-idl-lower` and
  `zerodds-ast`.

### Fixed

- `zerodds-lang-rules`: a `@default` naming an enumerator writes the
  enumeration by its path from the module the value stands in; it did not
  compile where the `Default` impl of an enclosing type sits in another
  module. An `@optional` member under XCDR1 is bound like every other
  member of the decoder.

`zerodds-idl-lower` requires `zerodds-ast` `^1.0.0-rc.7.7`,
`zerodds-lang-rules` requires both, `zerodds-build` and `zerodds-idlc`
require the three; `zerodds-build` names `zerodds-idl-lower` for that, since
an older front end ignores `@rust_mapping` as an annotation it does not
know. The three that required `zerodds-lang-cst` `^1.0.0-rc.7.6` still do;
`zerodds-lang-cst` is unchanged and was not uploaded again. Checked on the
Linux test host before the upload, with the five packaged crates patched
in: every published zerodds crate checks as without them (133 of 146, the
13 others stop with "no longer part of ZeroDDS" either way), the binary of
`zerodds-idlc` builds and writes both schemes, and zero-dds-snippets
`zerodds-build-cases` builds and passes with its naming case. After the
upload, from crates.io alone: `zerodds-build-cases` passes, `cargo install
zerodds-idlc` installs 1.0.0-rc.7.7, and every published crate checks as
before. With the next release the five return to the workspace version.

## [1.0.0-rc.7.6] — 2026-11-10

Four crates on crates.io only; no other channel.

### Added

- `zerodds-build` `Config::strip_enum_prefix` and `zerodds-idlc
  --strip-enum-prefix` (GitHub #61; the Unreleased section above).

### Fixed

- `zerodds-lang-cst`, `zerodds-lang-rules` and `zerodds-build`: generated
  Rust compiles for names the generated code uses itself, for a non-key
  array the key-only read drops inside a sequence, a map or `@external`,
  and for numeric `@default`s in the member's type (the Unreleased section
  above).
- `zerodds-idlc`: its last release was 1.0.0-rc.7, so it carries everything
  since, among it `--idl-profile`, `--java-mapping idl4` and
  `--csharp-mapping idl4` with their naming and platform options.

`zerodds-build` and `zerodds-idlc` require `zerodds-lang-rules` and
`zerodds-lang-cst` `^1.0.0-rc.7.6`, `zerodds-lang-rules` requires
`zerodds-lang-cst` `^1.0.0-rc.7.6`. Checked on the Linux test host before
the upload, with the four packaged crates patched in: every published
zerodds crate checks as without them (133 of 146, the 13 others stop with
"no longer part of ZeroDDS" either way), the binary of `zerodds-idlc`
builds, and zero-dds-snippets `zerodds-build-cases` builds and passes.
After the upload, from crates.io alone: `zerodds-build-cases` passes,
`cargo install zerodds-idlc` installs 1.0.0-rc.7.6, and every published
crate checks as before. With the next release the four return to the
workspace version.

## [1.0.0-rc.7.5] — 2026-11-09

Fourteen crates on crates.io only; no other channel.

### Fixed

- `zerodds-idl-parse` and `zerodds-lang-rules`: GitHub #62, #63 and #64 (the
  Unreleased section above). `zerodds-build` 1.0.0-rc.7.3 takes them on a
  `cargo update`.
- `zerodds-dcps`: discovery asks the routing table once per destination
  (projector #5561).
- `zerodds-record`, `zerodds-spy`, `zerodds-recorder-bridge` and
  `zerodds-cli-common` record the history a TRANSIENT_LOCAL writer keeps
  (projector #5530). Their last release was 1.0.0-rc.7, so they carry
  everything since, and so do `zerodds-recorder` and
  `zerodds-recorder-decode`, which they build on (capture format 3).
- `zerodds-recorder-decode` links SQLite through rusqlite 0.41
  (RUSTSEC-2026-0459). `zerodds-durability-store-sqlite` 1.0.0-rc.7 links it
  through rusqlite 0.32, and the two cannot share a graph, so the durability
  crates are released with it: `zerodds-durability-store`, `-store-file`,
  `-store-postgres`, `-store-sqlite` and `zerodds-durability-service`.

Requirements on `zerodds-wire`, `-wire-codec` and `-rtps` are
`^1.0.0-rc.7.3`, on `zerodds-types` `^1.0.0-rc.7.4`. Checked on the Linux
test host before the upload, with the fourteen packaged crates patched in:
every published zerodds crate checks as without them (133 of 146, the 13
others stop with "no longer part of ZeroDDS" either way), the binaries of
`zerodds-record`, `-spy` and `-recorder-bridge` build, and the
reproductions of #62 to #64 build and pass with `zerodds-build`
1.0.0-rc.7.3. With the next release the fourteen return to the workspace
version.

## [1.0.0-rc.7.4] — 2026-11-09

Two crates on crates.io only; no other channel.

### Added

- `zerodds-types` and `zerodds-dcps`, the two that changed since rc.7.3: the
  forms in which the implementations write XTypes TypeObjects, as options
  (`from_ast::TypeObjectForm`, `DomainParticipant::set_minimal_type_flags_kept`),
  and the RTI/CoreDX minimal camp in the announced TypeInformation and the
  TypeLookup replies (`eb2a0597371`; the Unreleased section above). The OMG
  dds-xtypes client builds against them. Their requirements on
  `zerodds-wire`, `-wire-codec` and `-rtps` are `^1.0.0-rc.7.3`. Checked on
  the Linux test host before the upload (the clients with the two packaged
  crates patched in) and after it: the three OMG clients built from
  crates.io, every zerodds package from the registry; every published
  zerodds crate checks with them as with rc.7.3 (133 of 146, the 13 others
  stop with "no longer part of ZeroDDS" either way). With the next release
  the two return to the workspace version.

## [1.0.0-rc.7.3] — 2026-11-08

Six crates on crates.io only; no other channel.

### Fixed

- The crates the clients of the OMG interoperability pull requests build
  against (dds-rtps, dds-xtypes, dds-security): `zerodds-wire`,
  `zerodds-wire-codec`, `zerodds-types`, `zerodds-build`, `zerodds-rtps`
  and `zerodds-dcps`, the six that changed since rc.7.2. Their fixes are in
  the Unreleased section above (`804c1b4989c` to `b6b8179437c`), among
  them `PID_WRITER_GROUP_INFO` in 16 octets for Dust
  DDS, `dataMaxSizeSerialized` without declared padding, the must-understand
  bit on `PID_EXTENDED` and `PID_LIST_END` read either way, TypeLookup
  requests naming their sender and peers that answer only for COMPLETE
  identifiers, OpenDDS's `TypeConsistencyKind` numbering, lifespan before
  every send, one group cut per `begin_access`, and the end of a group
  coherent set without `PID_COHERENT_SET`. Their requirements on each other
  are `^1.0.0-rc.7.3`; the other crates stay as published and take them
  when they resolve. Checked after the upload on the Linux test host: every
  published zerodds crate checks against them as against rc.7.2 (133 of
  146; the 13 others are the crates that stop with "no longer part of
  ZeroDDS" either way), and the three clients built from crates.io pass a
  short run (dds-rtps against themselves and both ways with Connext 7.7.0,
  dds-xtypes against themselves). With the next release the six return to
  the workspace version.

## [1.0.0-rc.7.2] — 2026-11-06

44 crates on crates.io only; no other channel.

### Added

- The crates of GitHub #33 on crates.io, ahead of RC8: `zerodds-codec`
  and `zerodds-derive` (new), `zerodds-build` with `rust_type`, and the 41
  other crates of the workspace they depend on that changed since rc.7,
  among them `zerodds-dcps`, `-types`, `-wire` and `-rtps`
  (`7726f6ce3a8`). Their requirements on each other are `^1.0.0-rc.7.2`;
  the published crates that ask for `^1.0.0-rc.7` take them when they
  resolve. Checked before the upload: every published zerodds crate checks
  against them as against rc.7, and the cargo examples of zero-dds-snippets
  build against them. `rust-version` is 1.97 (rc.7: 1.88). With the next
  release the 44 return to the workspace version.

## [1.0.0-rc.7.1] — 2026-10-31

Three crates on crates.io only; no other channel.

### Fixed

- crates.io had the rc.7 crates from `a13c80b07`, before three fixes in
  the tag. Published alone as `1.0.0-rc.7.1`: `zerodds-transport-udp`
  builds for musl, `zerodds-webdds-bridge` for Windows, `zerodds-lang-rules`
  writes Javadoc that doclint accepts. Dependents ask for `^1.0.0-rc.7` and
  take rc.7.1. With the next release the three return to the workspace
  version.

## [1.0.0-rc.7] — 2026-10-28

The workspace was taken apart and rebuilt. `f225e12ef5e` reduced `members`
from 141 entries to three, `fa2ed8b0a9c` deleted the old code — 1321 files,
367,739 lines, 37 `Cargo.toml` — and everything since is a crate re-entering
on the new foundation. That single fact explains most of what follows.

### Removed

- **The `pages` job is gone.** It copied `documentation/specs/index.html`,
  which no longer exists, to `specs.zerodds.io`, which was never set up
  (`zerodds.io` does not resolve); a spec tag would have failed on it. The
  two spec PDFs stay linked from the website.

- **Twelve published crates no longer exist.** `zerodds-cdr`,
  `zerodds-cdr-derive`, `zerodds-idl`, `zerodds-idl-rust`, `zerodds-idl-cpp`,
  `zerodds-idl-java`, `zerodds-idl-python`, `zerodds-idl-ts`,
  `zerodds-idl-csharp`, `zerodds-cs`, `zerodds-java-omgdds` and
  `tools/dds-roundtrip-codegen` were members at rc.6 and are neither members
  nor on disk at rc.7 (`fa2ed8b0a9c`).

  **Migration:** `zerodds-cdr` → `zerodds-wire`. `zerodds-idl` →
  `zerodds-idl-cst` / `-parse` / `-lower` over `zerodds-ast`. The
  `zerodds-idl-<lang>` backends → `zerodds-lang-rules` with `-cst`, `-render`
  and `-python`. For a `build.rs`, the whole chain is one call:
  `zerodds_build::Config::new().compile(&["types.idl"])`. The C# source
  tree came back under `crates/cs/csharp/` on the C FFI, the Java source
  tree under `crates/java-omgdds/java/` as a pure-Java implementation with
  its own RTPS stack and no JNI (`043616494b3`); neither has a Rust crate of
  its own.

- **`zerodds-idlc` keeps its name and loses its whole flag surface.** Gone:
  `--c`, `--rust`, `--cpp`, `--ts`, `--csharp`, `--java`, `--python` (now
  `generate --lang <name>`), `--all`, `-o`/`--output`, `--out-<lang>`, `-I`,
  `-D`, `--scaffold`, `--rti`, `--corba`, `--no-typeobject`,
  `--with-typeobject`, `--dump-typeobject` and its subcommand, `--parse-only`,
  `--dump-deps`, `--default-nested`, `--opendds`, `--cyclone`,
  `-v`/`--verbose`, `-q`/`--quiet`, `--color`. New: the `lint` and `format`
  subcommands, `--json`, `--deny-warnings`, `--strict`,
  `generate --encoding`, `generate --endian`.

  **The loss of `-D` binds every build system** that passed preprocessor
  defines on the command line; `zerodds-build` carries it (`Config::define`)
  and is the supported path. `--default-extensibility` was removed with the
  rest and put back in `926bfa9d184`, this time on all six subcommands.
  `-I`/`--include` came back in `998acfd871c`, with `generate --stamp`,
  `--depfile` and `--output-manifest`: the build contract the CMake function
  `zerodds_idlc_generate` drives.

- **Python: `zerodds.idl` and `zerodds.cdr` are gone** (`8ae310a6e6f`). Their
  callers use the code `zerodds-idlc generate --lang python` writes and the
  separately versioned wire runtime (`runtime/python`, `zerodds_wire`).

- **The `interop.rti_group_coherent` setting is gone** (`af9b246601e`), with
  the RTI group-coherent virtual-GUID emulation it switched (`f95383939ba`):
  RTI reassembles a group-coherent set by a proprietary rule that the
  emulation did not reach.

- **DDS-RPC 1.0: names the specification does not define are gone from
  `zerodds-rpc`** (`1e28b13546c`, `e305669e2c4`, `2fe2b7cdea1`).
  `RpcAnnotation::RpcRequest` and `RpcReply` (`@RPCRequest`, `@RPCReply`);
  `codegen::build_enhanced_pair`, `build_enhanced_all` and `MethodPair`,
  which described one topic pair per operation with a header, where
  §7.4.3 and §7.5.1.2 have one `Request` and one `Reply` type per
  interface; `RemoteExceptionCode::UnknownInterface` (wire value 6;
  §7.5.1.1.1 lists six codes, and `from_u32(6)` is refused); the
  `discovery_ext` types with a service name and a mapping profile, and
  `client_matches_service`/`service_matches_client`.

  **Migration:** `codegen::build_enhanced_service` for the Enhanced
  mapping; `discovery_ext::service_matching_complete` and
  `client_matching_complete` for matching (§7.6.2).

- **DDS Java PSM: `org.omg.dds.topic.TopicType` is gone**
  (`81d3f84b59b`). DDS-Java-PSM 1.0 §7.2.6 forbids an implementation's
  extensions in `org.omg.dds` or any package with that prefix, and nothing
  referenced the type. The annotation bridge of the IDL-Java runtime is in
  `org.zerodds.types` and `org.zerodds.rpc`.

### Security

- **`cryptoki` 0.12 and `duckdb` 1.10506.1 close four advisories.**
  `zerodds-security-runtime`'s `pkcs11` feature took `cryptoki` 0.7, which
  RUSTSEC-2026-0286 covers (an out-of-bounds read when decoding
  `CKA_ALLOWED_MECHANISMS`); it now takes 0.12, with `CInitializeArgs::new`
  and the `secrecy` PIN of that release. The lakehouse store's `duckdb`
  feature reached `zip` 6 through `libduckdb-sys` 1.10505.0
  (RUSTSEC-2026-0367, -0368, -0369, all in archive extraction);
  `libduckdb-sys` 1.10506.1 takes `zip` 9. Both CIs run `cargo deny` with
  `--all-features` now, which is where the four showed: without it the
  optional features were not checked. `serialport`, the XRCE agent's serial
  line behind its `serial` feature, is allowed under MPL-2.0 as a single
  exception.

- **A deeply nested XML text no longer overflows the stack of its reader.**
  `roxmltree` 0.20 recurses once per open element and has no limit of its
  own; 100 000 unclosed start tags overflowed an 8 MiB main thread in a
  release build (measured on the Linux test host). The readers of
  permissions and governance documents (`zerodds-security-permissions`, the
  permissions document reaches it from the handshake), of the AMQP
  endpoint, routing-service, TSN and OPC UA gateway configurations now run
  `zerodds_foundation::check_nesting` first, with the limit
  `XML_NESTING_LIMIT` = 64 that `zerodds-xml` uses. Test per reader:
  `a_deeply_nested_text_is_refused_before_the_parser`.

- **`PermissionsAccessControl::validate_remote_permissions` verifies the
  remote permissions** (DDS-Security 1.2 §9.4.1.2.1, §9.4.2.9.2). The
  exported plugin read the token as plain XML, checked no signature, and
  bound the peer to the document's first grant. It now verifies the S/MIME
  signature against the Permissions CA armed with
  `arm_remote_permissions_verifier`, and takes the grant of the subject of
  the remote identity certificate (DER, `remote_credential`). The runtime's
  own gate was not affected: it verifies `c.perm` against the Permissions
  CA. **Migration:** a caller of the plugin arms the Permissions CA;
  without it every remote token is refused. Tests:
  `crates/security-permissions/tests/remote_permissions.rs`.

- **A topic without a governance rule gets no endpoint** (DDS-Security 1.2
  §10.4.1.2.7). It was taken as unprotected: writers and readers were
  created and remote ones matched. Test: `a_topic_without_a_rule_is_refused`.

- **`check_remote_participant` is called; an unauthorized peer is ignored**
  (DDS-Security 1.2 §9.4.2.9.9, §9.8.7). In a domain with
  `enable_join_access_control` an authenticated peer whose permissions do
  not validate or do not allow joining is ignored as by
  `ignore_participant`. The operation was never called.

- **A forged handshake reply or final no longer takes the handshake down**
  (DDS-Security 1.2 §9.3.2.11.5/.6). The PKI-DH plugin removed the
  handshake state before checking the message; the genuine message that
  followed found none. The state is removed once the checks passed. Test:
  `a_forged_reply_does_not_take_the_handshake_down`.

- **Governance and permissions documents outside the XSD are refused**
  (DDS-Security 1.2 §10.4.1.2.3, §10.4.1.3, §10.4.1.5.3.3/.5). A typo in a
  ProtectionKind was read as NONE, in a boolean as FALSE, in `<default>` as
  ALLOW; an unreadable domain id as every domain, an unreadable validity
  bound as none. Each is an error now; an unknown governance element is one
  unless it has `must_interpret="false"`. The zone of an `xs:dateTime` is
  applied. Tests: `a_governance_outside_the_xsd_is_refused`,
  `an_unreadable_validity_or_default_is_refused`.

- **Permissions are bound to the identity's SubjectName; the remote
  endpoint checks fail closed** (DDS-Security 1.2 §10.4.1.5.3.1, Table 70,
  §9.4.2.9.10/.11). Every grant of a permissions document counted for every
  identity; now only the one whose `subject_name` is the certificate's, and
  a `SecurityProfile` without one is refused. A peer's endpoints on an
  access-controlled topic were permitted while its grant was unknown; they
  are denied until the handshake hands it to the gate, and matched then.
  `SharedSecurityGate::set_remote_permissions` takes the peer's subject and
  returns `RemotePermissions`. Tests: `only_the_grant_of_the_subject_counts`,
  `a_peer_without_a_grant_is_denied_on_an_access_controlled_topic`.

- **PKI-DH checks the participant GUID in `c.pdata`** (DDS-Security 1.2
  §10.3.3 Table 59, §7.4.3). Bit 0 set and bits 1 to 47 from the SHA-256 of
  the certificate's SubjectName, for the request and the reply, and the
  prefix the one the participant was discovered with. A participant with a
  valid certificate could hand in any GUID, and announce another
  participant's over SPDP. A test that builds its own PKI plugin needs a
  GUID bound to its certificate (`adjust_participant_guid_prefix`) and
  `set_local_participant_data`. Tests in `security-pki` `plugin::tests`.

- **The PKI-DH replier hands out the SharedSecret only after a verified
  final** (DDS-Security 1.2 §9.3.2.5.2.3, §10.3.3 Table 59). The replier
  registered its secret when it sent the reply; the discovery stack, which
  asks for the secret after every handshake step, took the peer as
  authenticated before the final arrived or its signature was checked. A
  final that fails its checks now leaves no secret. Test:
  `the_replier_has_no_shared_secret_before_a_verified_final`.

- **PKI-DH: `hash_c1`, `hash_c2`, `dh1` and `dh2` are optional in the
  final** (DDS-Security 1.2 §10.3.2.5.3 Table 58). The final parser wanted
  all four and refused a final without them ("missing binary property:
  hash_c1"); an echo that is sent must still match, and the signature covers
  the replier's own values. Cyclone sends them only with
  `IncludeOptionalFields`. Since the replier hands out its secret only after
  the final, no handshake with Cyclone or OpenDDS as initiator completed.
  Tests: `a_final_without_the_optional_echoes_completes_the_replier`,
  `a_final_with_a_wrong_optional_echo_fails`.

- **A refused handshake step keeps the handshake in the discovery stack**
  (DDS-Security 1.2 §9.3.2.11.5, §9.3.2.11.6). The stack took the peer out
  of its table for the step and did not put it back when the plugin refused
  it; after a forged reply or final the genuine one found no peer and was
  dropped, though the plugin had kept its state. Test:
  `a_forged_final_does_not_take_the_handshake_down`.

- **An undiscovered PKI-DH initiator is bound to the prefix it sent from**
  (DDS-Security 1.2 §7.4.3, §10.3.3 Table 59). A request from a participant
  whose SPDP had not arrived got the local handle as a placeholder identity,
  and `begin_handshake_reply` had no GUID to compare `c.pdata` with: a
  participant with a valid certificate could authenticate under another
  participant's prefix. The stack now validates such an initiator under the
  RTPS prefix of the request; a refused first request keeps no peer and
  returns the identity. New: `AuthenticationPlugin::return_identity_handle`
  (§9.3.2.11.18), for the PKI-DH and PSK plugins. Tests:
  `an_undiscovered_request_under_another_prefix_is_refused`,
  `a_returned_identity_handle_is_disposed_of`.

- **Handshake messages are taken only as DDS-Security 1.2 addresses them**
  (§7.5.3.4, §9.3.2.11.5, §9.3.2.11.6). A stateless message whose
  `destination_participant_guid` names another participant is not taken; a
  handshake message whose `message_identity.source_guid` is not the sender's
  is refused; a reply or final whose `related_message_identity` is not the
  last message sent to the peer is refused and leaves the handshake as it
  was. The reply to an undiscovered initiator is addressed to its
  participant GUID; it took the request's `source_guid`, which Fast DDS sets
  to its stateless writer and then drops the reply. Tests:
  `a_handshake_message_is_taken_only_as_the_spec_addresses_it`,
  `the_reply_to_an_undiscovered_initiator_is_addressed_to_its_participant`.

- **An inbound datagram the security layer refuses is recorded** (DDS-Security
  1.2 §8.4.2.4, §8.5). The refusals of `classify_inbound` went only to a
  configured security log, and a DATA with an encrypted SerializedPayload
  that decodes with no key of the sender was dropped without any trace. Both
  are now the event `security.inbound.refused` with `peer`, `check` and
  `reason`. Tests: `a_refused_inbound_datagram_is_recorded`,
  `an_undecodable_encrypted_payload_is_recorded`.

- **PKI-DH sends and checks the AuthRequestMessageToken** (DDS-Security 1.2
  §9.3.2.11.3, §10.3.2.4 Table 55, §10.3.3 Table 59).
  `AuthenticationPlugin::validate_remote_identity` takes the
  `remote_auth_request_token` that caused the authentication to begin, and
  `local_auth_request_token` gives the one to send. Without a remote token
  PKI-DH makes one; its `future_challenge` is this side's `challenge1` or
  `challenge2`, and a remote token's must be the peer's (Table 59). The
  discovery stack sends its token on discovery, ahead of a request, and
  keeps one from a participant not yet discovered (at most 256) for its
  discovery; one for a peer whose authentication runs is not taken. The
  stack sent none and dropped the ones it got; challenges were fresh NONCEs
  and never checked. Cyclone and OpenDDS send the token, use its challenge
  and check the peer's (`authentication.c`,
  `AuthenticationBuiltInImpl.cpp`); Fast DDS 3.6.1 neither sends nor reads
  it (`PKIDH.cpp`). Tests:
  `the_auth_request_announces_the_challenge1_of_the_request`,
  `a_request_whose_challenge1_is_not_the_announced_one_is_refused`,
  `a_malformed_auth_request_fails_validate_remote_identity`,
  `an_auth_request_goes_out_on_discovery_and_binds_the_challenge`,
  `a_reply_whose_challenge2_is_not_the_announced_one_is_refused`.

- **The SRTPS_POSTFIX of a signed message is found by the submessages that
  lead to it** (DDS-Security 1.2 §9.5.2.4, DDSI-RTPS 2.5 §9.4.5.1.3). A fast
  path took the octet 24 before the end of a GMAC SRTPS message for the
  POSTFIX id when it was 0x34; Fast DDS puts a vendor submessage after the
  POSTFIX or receiver-specific MACs into it, and about once in 256 messages
  that octet is 0x34 by chance. ct and the MAC were cut in the wrong place
  and the message was refused ("srtps gmac verify failed"). The submessage
  walks of SRTPS, SEC_PREFIX/SEC_POSTFIX and the runtime also read
  `octetsToNextHeader == 0` of a PAD or INFO_TS as an empty body, not as the
  rest of the message. Tests:
  `the_srtps_postfix_is_found_by_its_submessages_not_by_its_place`,
  `an_info_ts_with_otn_zero_inside_srtps_is_an_empty_submessage`.

- **A message of an RTPS header without submessages is taken, not refused
  as malformed** (DDSI-RTPS 2.5 §8.3.6.3: a header is invalid when the
  message is shorter than a full header). `classify_inbound` wanted 28
  octets; Fast DDS sends 20-octet messages, and each was refused and, since
  the refusals are recorded, reported. Test:
  `classify_inbound_takes_a_header_without_submessages`.

- **A secured participant matches the builtin endpoints of a peer as its
  authentication allows** (DDS-Security 1.2 §9.8.3). The SEDP endpoints,
  regular and secure, and the volatile secure endpoints were matched by the
  `builtin_endpoint_set` of the SPDP announcement, before any
  authentication. With `allow_unauthenticated_participants` FALSE a peer is
  now matched with the ParticipantStatelessMessage endpoints only until it
  authenticates, then with all its builtin endpoints; with TRUE an
  unauthenticated peer gets the regular ones and the secure ones follow its
  authentication. A participant ignored for its permissions gets none. The
  endpoints of a secured same-process participant are taken once it
  authenticated, and the secure SPDP goes to authenticated participants only.
  Tests: `the_sedp_of_a_peer_is_matched_once_it_authenticated`,
  `an_unauthenticated_peer_gets_the_regular_sedp_only`.

- **The key material of an endpoint follows the protection kinds of its
  topic** (DDS-Security 1.2 §10.5.3.1 Table 78, §10.4.1.2.6.6,
  §10.4.1.2.6.7, §10.4.1.2.5). Every endpoint got the suites of the topic
  rule for the empty topic name; a writer of a topic with
  `data_protection_kind` ENCRYPT under a SIGN rule for that name had an
  AES-256-GMAC key and an only authenticated payload. A user endpoint now
  gets its key material at creation for the Metadata and Data Protection
  Kind of the rule of its topic, a secure builtin endpoint for the discovery
  or the liveliness protection kind of the domain.
  `SharedSecurityGate::endpoint_protection_kinds`,
  `register_local_endpoint_with_kinds`; the crypto plugin reads the kinds
  from the properties `zerodds.crypto.metadata_protection_kind` and
  `zerodds.crypto.data_protection_kind`. Tests:
  `the_key_material_of_an_endpoint_follows_its_protection_kinds`,
  `the_protection_kinds_of_an_endpoint_come_from_its_topic_rule`,
  `a_writer_gets_the_key_material_of_its_topic_rule`.

- **Crypto: kind 0x01 is AES128-GMAC, `master_salt` up to 32 octets,
  distinct key ids** (DDS-Security 1.2 §10.5.2 Table 77, §10.5.2.1.1,
  §10.5.2.2). The slot 0x01 carried HMAC-SHA256: an AES128-GMAC key of
  another vendor was verified with HMAC, and AES128-GMAC did not exist. It is
  now `Suite::Aes128Gmac`; the SIGN hint of the policy is AES-256-GMAC
  (`SuiteHint::Aes256Gmac`, capability string `AES_256_GMAC`), and the
  auth-only path of `seal_with`/`open_with` is AES-GMAC with a 16-octet tag
  instead of a 32-octet HMAC. `master_salt` is a `sequence<octet, 32>`: a
  peer's 16 octets for AES-128 were refused, and a new key now gets one of
  its key length, as Cyclone makes it. The `transformation_key_id` of a new
  key is drawn until no other key of this side has it, and never 0. Tests:
  `aes128_gmac_uses_spec_id_1`,
  `an_aes128_gmac_key_with_a_short_salt_crosses_instances`,
  `the_local_keys_have_distinct_nonzero_key_ids`.

- **SRTPS: the flags A and P and a HeaderExtension are read** (DDS-Security
  1.2 §7.4.6.6 Table 7, §10.5.3.3.1 Table 80). A message whose SRTPS_PREFIX
  sets A ("the RTPS Header and HeaderExtension are also protected as
  Additional Authenticated Data") was checked against no AAD; it is now
  checked with them, the HeaderExtension with `messageLength` and
  `messageChecksum` set to zero. A message with P (pre-shared key) is
  refused as such instead of being checked with the participant key. A
  HeaderExtension between the RTPS Header and the SRTPS_PREFIX is found and
  kept in the decoded message, without the two fields that describe the
  encoded one. ZeroDDS sends with A and P unset; Cyclone, Fast DDS and
  OpenDDS set neither. Tests:
  `a_message_with_the_flag_a_is_checked_with_its_header`,
  `the_header_extension_is_adjusted_for_the_aad_and_the_decoded_message`.

- **The permissions are evaluated as DDS-Security 1.2 §10.4.1.5.3 and
  Table 70 say.** The rules of a grant apply in document order and the
  first match decides; they were folded into two lists and any deny beat
  every allow. The domains and partitions of a deny rule, and the
  partitions and data tags of each rule, now count for that rule: an allow
  rule needs all partitions of the entity in its set (`""` without a
  `<partitions>`) and all its data tags in its set; a deny rule needs one
  partition (`*` without the element) and one data tag (every tag without
  it). `<relay>` is read; a remote reader whose grant allows only relaying
  is `EndpointAccess::RelayOnly` (see the relay entries below).
  `<subject_name_expression>` is matched with
  `fnmatch()` as §10.4.1.5.3.2.1 says. Joining follows Table 70: the
  grant's first rule for the domain decides. The "legacy matching" of the
  partitions (§10.4.1.5.3.4.1.4) is selected with the participant property
  `zerodds.sec.access.partition_matching: legacy`.

  The documents follow the XSD: `<dds>` as the root, `<validity>`, at
  least one rule, `<domains>` in every rule and `<topics>` in every
  action are required, and an element outside the XSD needs
  `must_interpret="false"` (§10.4.1.6). A grant without `<validity>` was
  valid forever; the grant-level `<domains>` and `<data_tags>` and a bare
  `<topic>` were taken. Fast DDS refuses such documents too
  (`PermissionsParser::parse_grant`). `<default>` may be absent and is
  then DENY.

  Topic, partition, domain tag and subject expressions are POSIX
  `fnmatch()`: sets, ranges, negation and the backslash; only `*` and `?`
  were known, `Sq[ua]are` matched nothing.

  Governance: a domain rule matches the participant's DomainTag
  (`<tag>`, `<tag_expression>`, `""` without them, §10.4.1.2.5.1); the
  tags were read and not applied. A missing
  `allow_unauthenticated_participants` or `enable_join_access_control` is
  TRUE (Table 70); it was FALSE. A rule with `rtps_protection_kind` other
  than NONE and `allow_unauthenticated_participants` TRUE is refused
  (§9.4.2.4 Table 33). DDS:Access:PSK returns TRUE from every check
  (§10.8.3 Table 85); it evaluated grants.

  **Migration:** permissions documents outside the XSD are refused; give
  each grant a `<validity>`, each rule `<domains>`, each action `<topics>`.
  A governance that relied on a missing `allow_unauthenticated_participants`
  or `enable_join_access_control` meaning FALSE sets it. `Grant`,
  `Permissions::find_grant`, `Governance::find_domain_rule` and the
  `check_*` functions take the new model (`Rule`, `Criteria`, `Action`,
  `Domain`); `SecurityProfileConfig` has `partition_matching`. Tests:
  `the_first_matching_rule_decides`,
  `a_deny_rule_holds_only_in_its_domains`,
  `partitions_of_allow_and_deny_rules`,
  `data_tags_of_allow_and_deny_rules`, `relay_is_an_action_of_its_own`,
  `joining_follows_the_first_rule_for_the_domain`,
  `rules_match_the_domain_tag`, `a_subject_name_expression_matches_by_fnmatch`,
  `a_document_outside_the_xsd_is_refused`,
  `missing_domain_rule_flags_are_true`,
  `rtps_protection_with_unauthenticated_participants_is_refused`,
  `domain_rules_match_the_domain_tag`,
  `sets_ranges_and_negation_match_one_character`,
  `pathname_keeps_slashes_out_of_wildcards`.

- **Crypto tokens reach their destination only, and never in plaintext**
  (DDS-Security 1.2 §7.5.4, §7.5.4.4). With two or more authenticated
  peers, the repairs, HEARTBEATs and ACKNACKs of the
  ParticipantVolatileMessageSecure channel went out unprotected: the tick
  protected them only while exactly one peer was authenticated, and a write
  protected the datagrams to every reader with the key of the one it was
  addressed to, so the others asked for them again and got them in
  plaintext, the crypto tokens with their keys included (read in the code
  and measured as a relay-only reader taking another peer's keys; since
  `9aa15bca5fc`, in `v1.0.0-rc.6`). Each volatile datagram is now protected
  with the key of the peer its INFO_DST names, or dropped and recorded as
  `security.volatile.unprotectable`. A message with a
  `destination_participant_guid` goes as DATA to that participant's reader
  only, the others get a GAP for its number, and a reader takes only what
  is addressed to its participant. Tests:
  `a_volatile_datagram_goes_out_protected_or_not_at_all`,
  `a_change_for_one_participant_reaches_the_others_as_a_gap`,
  `the_implied_content_filter`,
  `reader_does_not_take_a_message_for_another_participant`.

- **Plaintext from loopback is accepted only when configured** (DDS-Security
  1.2 §9.4.2.4 Table 33). It was accepted from `Loopback` and `LocalHost`
  whatever the governance said. **Migration:** a deployment that relied on
  it sets the participant property `zerodds.sec.plaintext_loopback: true`;
  a participant without a security configuration is unaffected. Tests:
  `classify_inbound_plain_on_loopback_needs_the_setting`,
  `inbound_loopback_plaintext_needs_the_setting`.

- **A relay-only reader is matched and gets the submessage keys only**
  (DDS-Security 1.2 §9.4.2.9.11, §9.5.1.9.5, Table 70). A writer whose
  submessages and payload are both protected has two keys, as Cyclone DDS
  and OpenDDS have; the relay's token carries the first. A peer whose SPDP
  PermissionsToken is missing or names another PluginClassName or
  MajorVersion keeps no grant. Test:
  `a_relay_only_reader_is_matched_and_cannot_read_the_payload`.

- **A sample above the fragment size is protected** (DDS-Security 1.2
  §9.5.3.3.4.4). The payload layer covered DATA only; under
  `data_protection_kind` a fragmented sample went out with its payload in
  plaintext, and a fragmented CryptoContent of another vendor was not
  opened. The whole SerializedPayload is protected as it enters the
  writer's history and carries the NonStandardPayloadFlag; each reader
  opens it before recording the change as received, a reassembled one too.
  The fast path to participants in the same process protects a datagram as
  the wire does for its target; it used the participant key. Tests:
  `matrix_fragmented_samples_all_payload_kinds`,
  `a_protected_sample_enters_the_history_as_crypto_content`.

- **A relay service forwards what it may not read** (DDS-Security 1.2
  §7.1.1.4). A reader created with `UserReaderConfig::relay` on the
  `<relay>` action of the grant does not open a protected payload; it hands
  the samples on as `UserSample::Alive` with `crypto_content`, through its
  channel only. `DcpsRuntime::write_user_sample_relayed` sends such a
  payload unchanged, on behalf of its writer (DDSI-RTPS 2.5 §8.7.9),
  protecting only the submessage with the forwarder's key. A reader takes a
  forwarded sample as the original writer's only from a writer whose grant
  allows `<relay>` on the topic, and opens it with the original writer's
  key. The routing service has a relay mode for that (`Route::relay`,
  JSON and the `relay` attribute of the native XML). Tests:
  `a_relay_forwards_what_it_cannot_read_and_the_reader_takes_it_as_the_originals`,
  `a_relay_route_forwards_on_behalf_of_the_writer`,
  `relaying_needs_the_relay_action_where_access_is_controlled`.

- **The SessionId changes after `max_blocks_per_session` blocks**
  (DDS-Security 1.2 §10.5.3.3.2 Table 81, §10.5.3.3.4). A key's SessionId
  never changed. Before ciphering, the blocks of 16 octets are counted; when
  they would exceed `max_blocks_per_session`, the SessionId is incremented
  and a new session key derived. Receivers follow it from the CryptoHeader,
  as before. The value is the participant property
  `dds.sec.crypto.maxblockspersession` (the name Fast DDS reads; the
  specification names none), default 2^32 blocks; a value that is not a
  positive whole number refuses the participant. Tests:
  `the_session_id_changes_after_max_blocks_per_session`,
  `max_blocks_per_session_reaches_the_profile_config`.

- **PKI-DH takes the algorithm names of DDS-Security 1.2** (§8.2 Table 25,
  §8.3 Table 26, §10.3.2.5.1). `c.dsign_algo` `ECDSA+P256+SHA256` and
  `RSASSA-PSS-MGF1SHA256+2048+SHA256` and `c.kagree_algo` `ECDHE-CEUM+P256`
  were refused; they are taken next to their names of 1.1, which Table 25
  and 26 keep as deprecated and which ZeroDDS sends, as Cyclone, Fast DDS
  and OpenDDS do. A replier answers in the names of the request. `X25519`,
  a vendor extension, is taken only where this side runs it itself; it was
  taken from any initiator. Tests:
  `the_algorithm_names_of_1_2_and_1_1_are_taken`,
  `a_replier_answers_in_the_names_of_the_request`.

- **PKI-DH checks identity certificates against a CRL** (DDS-Security 1.2
  §10.3.3 Table 59: "The operation shall check a CRL and/or an OCSP (RFC
  2560) responder"). The two CRL and OCSP modules had no caller, and a
  revoked certificate was taken. The participant property `dds.sec.auth.crl`
  (the name Cyclone DDS reads; `dds.sec.auth.builtin.PKI-DH.identity_crl`,
  the one Fast DDS reads, too) names the CRL(s) of the identity CA, PEM or
  DER; the local and every remote identity certificate are checked against
  them in the path validation of rustls-webpki, with the signature of the CRL
  against its issuer and its `nextUpdate`. A CRL together with the X.509 v1
  deviation is refused, since that path does not consult it. OCSP is not
  done. Tests: `a_certificate_the_crl_lists_is_refused`,
  `an_expired_crl_is_refused_and_one_of_another_ca_has_no_say`,
  `crls_are_read_from_pem_and_der`.

- **The PreSharedKeyFlag of the SRTPS_PREFIX is 0x04** (DDS-Security 1.2
  §7.4.7.8.1 `|X|X|X|X|X|P|A|E|`, Table 7). `zerodds-security-rtps` set 0x02,
  the AdditionalAuthenticatedDataFlag, for a message protected with a
  pre-shared key. Test: `psk_encode_sets_pre_shared_key_flag`.

- **A failed handshake step is recorded with its reason** (DDS-Security 1.2
  §8.3.2.9). The runtime dropped the error of `begin_handshake_reply` and
  `process_handshake`; the peer stayed unmatched without a trace. It is now
  the event `security.handshake.failed` with `peer` and `reason`, and an
  entry `authentication.handshake.failed` in the security log. Test:
  `a_refused_handshake_request_is_recorded_with_its_reason`.

### Changed

- **BREAKING (generated Rust): an IDL `map` is a `Vec<MapEntry<K, V>>`**
  (`9ea4944e251`, `06ca537fe49`). XTypes 1.3 §7.5.1.3.6 binds a map to the
  sequence of `MapEntry` where a language has no map of its own; rc.6
  generated a `BTreeMap<K, V>`, whose entries come out in ascending key
  order rather than in the order they were put in. The entry is
  `zerodds_wire::MapEntry { key, value }`. **Migration:** build the
  entries (`vec![MapEntry::new(k, v)]`), or keep the `BTreeMap` with
  `zerodds-idlc --rust-map btree-map` or, in a `build.rs`,
  `zerodds_build::Config::rust_map(RustMapForm::BTreeMap)`.

- **BREAKING: `UserWriterConfig` and `UserReaderConfig` grew fields since
  rc.6.** `UserWriterConfig`: `data_max_size_serialized`, `entity_name`,
  `group_entity_id`, `durability_service`, `latency_budget`,
  `destination_order`, `transport_priority`, `presentation`, `property`,
  `data_tags`. `UserReaderConfig`, besides `resource_limits` below:
  `entity_name`, `group_entity_id`, `time_based_filter`, `latency_budget`,
  `destination_order`, `presentation`, `content_filter`, `relay`,
  `property`, `data_tags`. A struct literal that names every field does
  not compile. **Migration:** both have a `Default` (`UserWriterConfig`
  since `f2b52d2cd1e`); `..Default::default()` keeps a literal to the
  fields that differ.

- **BREAKING (`zerodds-rtps`): `ParticipantBuiltinTopicData` grew six
  fields** besides the locator lists below: `domain_tag`,
  `available_builtin_endpoints_ext`, `expects_inline_qos`,
  `manual_liveliness_count`, `entity_name`, `builtin_endpoint_qos`. The
  struct has no `Default`; a struct literal names them.

- **BREAKING (`zerodds-security`): `LoggingPlugin` has the operations of
  DDS-Security 1.2 Table 46** (`889ebc4488b`): `set_log_options`,
  `enable_logging` and `set_listener` (§9.6.2.2.1, .3, .4) are required
  methods. An implementation outside the workspace implements them; `log`
  logs according to the options only after `enable_logging`.

- **The C++ generators prefix an identifier that is a C++ reserved word
  with `cxx_`** (DDS-RPC 1.0 §7.11.1.1.2 rule 8, `cxx_name` in
  `crates/lang-rules/src/adapter/cpp.rs`): a member `class` is `cxx_class`.
  rc.6 appended an underscore (`class_`, GitHub #14). Code that names the
  escaped member changes with it; the IDL name on the wire and in the
  TypeObject is unchanged.

- **`zerodds-build`: several units that share a module are one output.**
  `compile_bundle(idls, name)` composes them into one model and writes
  `name.rs` with each shared module declared once (GitHub #39,
  `tests/reported_issues.rs`). `compile(idls)` still writes one file per
  unit. `flatten_shared_includes` and `cdr_only` of the build API on
  `main` before the rebuild are gone: the first is `compile_bundle`, the
  second selected a codec that no longer exists.

- **The DDS-XML reader takes the DDS-XML 1.0 forms and refuses the rest
  by default** (DDS-XML 1.0, with the normative XSD files of the OMG, which
  `crates/xml/schemas` now ships unchanged). An element the schemas do not
  have in its place ends the load with `XmlError::UnknownElement` naming
  its path; it was skipped without a message. The spellings other products
  write for what the schemas define (`participant_qos` and
  `domainparticipant_qos`, `<topic_filter>` as an element, `qos_profile_ref`,
  IDL type names such as `long`, `extensibility="appendable"`, enumeration
  values such as `RELIABLE`) are refused with `XmlError::VendorForm`, which
  names the DDS-XML form. Octet sequences are read from `<valueB64>`,
  partition names from `<name><element>`, and `initial_samples` and
  `initial_instances` are read. Migration: `ReadOptions::report_and_skip()`
  leaves an unknown element out and lists it with its path,
  `ReadOptions::accept_vendor_forms()` reads the vendor forms and reports
  each; `zerodds-admin` and `zerodds-xmlc` have `--skip-unknown` and
  `--vendor-forms`, the XRCE agent `vendor_forms: accept`.

- **XRCE: the Annex A types without `@extensibility` are APPENDABLE, and the
  agent follows DDS-XRCE 1.0 where eProsima Micro-XRCE-DDS does not**
  (DDS-XTypes 1.3 §7.3.1.2.1.8). `ACKNACK_Payload` and the other unannotated
  Annex A types carry a DHEADER, so an ACKNACK is 17 octets instead of 13;
  readers accept both forms. A CREATE in a representation format §7.7.3.1
  does not allow for its object kind is `STATUS_ERR_INVALID_DATA`, a topic
  of a type the agent does not hold `STATUS_ERR_UNKNOWN_REFERENCE`
  (§7.7.3.7.3), and a WRITE_DATA is answered with a STATUS. The readings
  the specification leaves open are named settings: `representation_timestamps`,
  `sample_info`, `status_agent`, `delete_client_reply`,
  `max_elapsed_time_unit`, `unsupported_qos`, `update_of_missing_object`,
  `same_session_create_client`, `read_without_delivery_control`.
  Migration for eProsima clients: `unannotated_types: final` on the agent
  (and the unannotated-types option of the SDK clients),
  `representation_formats: any`, `unknown_topic_types: forward`,
  `status_agent: with_result_status`.

- **DataRepresentation matches strictly, and a reader without PID 0x0074
  is held to DISALLOW_TYPE_COERCION** (DDS-XTypes 1.3 §7.6.3.1.1,
  §7.6.3.4.1). A writer's offered representation has to be in the reader's
  sequence; any overlap matched before. A remote reader that announces no
  TypeConsistencyEnforcement is matched by equivalence; it was taken for
  ALLOW_TYPE_COERCION. Migration: `wire.data_representation_match:
  tolerant` (`ZERODDS_DATA_REPR_MATCH=tolerant`) restores the overlap rule,
  `xtypes.type_consistency_absent: allow`
  (`ZERODDS_TYPE_CONSISTENCY_ABSENT=allow`) the policy's default for such a
  reader. A reader that announces DISALLOW itself keeps it under `allow`
  (`SubscriptionBuiltinTopicData::type_consistency_announced`). Tests:
  `the_xtypes_defaults_are_the_clauses_and_each_has_a_named_way_back`,
  `runtime_config_data_rep_match_mode_default_is_strict`.

- **A user payload is padded to a multiple of four octets** and the two
  low bits of the encapsulation options give the count (DDS-XTypes 1.3
  §7.6.3.1.2); the options were always 0 and the payload ended where its
  data ended. A reader removes exactly the padding the options name. Test:
  `a_user_payload_names_its_padding_in_the_options`.

- **C API: `set_qos` with NULL takes the factory's current default**
  (DDS 1.4 §2.2.2.1.1.1, `*_QOS_DEFAULT`); it took the specification's
  default. `zerodds_dp_get_current_time` reads the participant's clock
  (`time_source`, §2.2.2.2.1.32) and returns NOT_ENABLED for a disabled
  participant; it read the system clock. Test:
  `set_qos_with_null_takes_the_current_default_of_the_factory`.

- **Default QoS of the factories, `*_QOS_DEFAULT`, `*_QOS_USE_TOPIC_QOS`,
  `THE_PARTICIPANT_FACTORY`** (DDS 1.4 §2.2.2.2.1.20–25, §2.2.2.4.1.15–16,
  §2.2.2.5.2.15–16, §2.2.2.2.2.1, §2.3.3). `DomainParticipant` has
  `set_default_{topic,publisher,subscriber}_qos` and the getters,
  `Publisher` `set_default_datawriter_qos`, `Subscriber`
  `set_default_datareader_qos`. The QoS argument of `create_*`, `set_qos`
  and `set_default_*_qos` is `impl Into<QosArg<Q>>`
  (`impl Into<EndpointQosArg<Q>>` for `create_datawriter`/`create_datareader`):
  a QoS value reads as before, `PUBLISHER_QOS_DEFAULT` and the others take
  the factory's default, `DATAWRITER_QOS_USE_TOPIC_QOS` that default with
  the Topic QoS copied over it. `create_participant` did not read
  `set_default_participant_qos`; `ParticipantBuilder` without `with_qos` now
  takes it. `set_qos(*_QOS_DEFAULT)` applies the factory's current default
  under the immutability rules of a value. `Publisher::get_participant`,
  `Subscriber::get_participant`. **Migration:** a call that passed
  `Default::default()` as the QoS no longer infers its type; name it
  (`PublisherQos::default()`) or pass the placeholder. Tests:
  `crates/dcps/tests/default_qos.rs`.

- **A read or take keeps an instance's samples together and, under GROUP
  scope, wants `begin_access`** (DDS 1.4 §2.2.2.5.3.8, §2.2.2.5.2.8). The
  samples of an instance are consecutive except under TOPIC or GROUP with
  `ordered_access`; the default presentation interleaved them. Under GROUP
  with `ordered_access` a read or take returns at most one sample. Under
  GROUP scope every read and take outside `begin_access`/`end_access` is
  PRECONDITION_NOT_MET, except inside a data listener; only
  `get_datareaders` asked. Tests:
  `the_default_presentation_groups_the_plain_take_by_instance`,
  `a_take_under_group_scope_wants_begin_access`.

- **`DomainParticipant::get_current_time`** (DDS 1.4 §2.2.2.2.1.32): the
  time the runtime stamps writes with (`RuntimeConfig::time_source`), the
  system clock offline. The participant had no such operation. Test:
  `get_current_time_is_the_clock_writes_are_stamped_with`.

- **The state masks have the values of the IDL PSM** (DDS 1.4 §2.3.3):
  `sample_info::sample_state_mask::READ` is `0x0001`, `NOT_READ` `0x0002`,
  and the `ANY` masks of sample, view and instance state are `0xffff`, as
  `psm_constants::state` has them. `READ` and `NOT_READ` were the other way
  round, so a caller passing the PSM constant to `read`/`take` or
  `create_readcondition` got READ samples for NOT_READ. Python:
  `zerodds.sample_state.READ == 1`, `NOT_READ == 2`; the C API had the PSM
  values. Test: `the_state_masks_are_those_of_the_idl`.

- **`delete_participant` refuses a participant that still has entities,
  and deletes the participant** (DDS 1.4 §2.2.2.2.2.2: "Otherwise the error
  PRECONDITION_NOT_MET is returned"). It deleted the contained entities
  itself and left the participant working. Call
  `delete_contained_entities` first; a deleted participant's runtime stops,
  and its operations return ALREADY_DELETED. The C API refused already.
  Test: `delete_participant_wants_its_entities_deleted_first`.

- **On equal strength the writer with the lower GUID owns an EXCLUSIVE
  instance**, as in Cyclone DDS (DDS 1.4 §2.2.3.9.2: "all DataReader
  objects will make the same choice"). The higher one did. Test:
  `exclusive_ownership_tie_break_by_lower_guid`.

- **Group operations of a disabled Publisher or Subscriber return
  NOT_ENABLED** (DDS 1.4 §2.2.2.1.1.7): `suspend_publications`,
  `resume_publications`, `begin_coherent_changes`, `end_coherent_changes`,
  `begin_access`, `end_access`, `get_datareaders`, `notify_datareaders`
  and `ignore_*`. `Subscriber::begin_access` returns a Result. Test:
  `group_operations_of_a_disabled_publisher_or_subscriber_are_not_enabled`.

- **`begin_coherent_changes` nests; `suspend_publications` and
  `resume_publications` return a Result** (DDS 1.4 §2.2.2.4.1.8–10). A
  coherent set ends with the `end_coherent_changes` that matches the first
  `begin`; an inner pair closed it. Each `suspend` wants a `resume`, and a
  `resume` without one is PRECONDITION_NOT_MET, in Rust and in the C API;
  it did nothing and returned OK. Tests:
  `nested_coherent_changes_end_with_the_last_end`,
  `resume_without_suspend_is_precondition_not_met`.

- **The XRCE agent's clock reaches TCP and serial clients** (DDS-XRCE 1.0
  §11.3.2, §8.4.14.1, §8.3.5.9). Only the UDP listener called `tick`, and it
  sent its output — HEARTBEATs of the reliable streams, the samples of a
  running READ_DATA, the FRAGMENTs that follow — for a TCP client over UDP to
  the TCP address; over TCP and serial none of it arrived. One ticker thread
  now drives the engine for all listeners and sends each message over the
  transport its client registered on: a UDP listener's socket, or the queue
  of the writer of a TCP connection or serial line; the routes of a closed
  connection go with it. Test:
  `a_tcp_client_gets_the_messages_of_the_agent_over_its_connection`.

- **The XRCE agent reads after DDS-XRCE 1.0 §7.8.5.1 Table 9 and
  §8.3.5.9.2.** `max_samples` 0 (`MAX_SAMPLES_ZERO`) cancels the active
  read of the DataReader and sends nothing more; it started a read without
  a limit. 0xFFFF (`MAX_SAMPLES_UNLIMITED`) has no limit; it ended the read
  after 65 535 samples. A READ_DATA without `delivery_control` calls the
  read once and returns the samples in the cache; it returned the first of
  several and then the next sample that arrived. `preferred_stream_id`
  STREAMID_NONE lets the agent choose: DATA goes on the built-in
  best-effort stream, where it went on STREAMID_NONE. A read takes from the
  DataReader only the samples it delivers: up to 64 were taken at every
  pump, and what a read ended by `max_samples` had not delivered was lost,
  also for the next read. A sample longer than a DATA submessage carries
  (65 535 octets of body) is reported and answered with STATUS
  `STATUS_ERR_RESOURCES`; it was skipped without a word.

  `read_without_delivery_control: next-sample` reads as Micro-XRCE-DDS
  3.0.1 does (`DataReader::read`: `max_samples(1)` without a time limit);
  the default is `once`. `zerodds-xrce`: `MAX_SAMPLES_ZERO`,
  `MAX_SAMPLES_UNLIMITED`, `ReadStream::once`, `ReadStream::capacity`;
  `DeliveryControl::single_shot` is gone and the default of `max_samples`
  is `MAX_SAMPLES_UNLIMITED`. Tests:
  `max_samples_zero_cancels_the_active_read`,
  `a_read_without_delivery_control_returns_the_cache_once`,
  `next_sample_waits_for_one_sample`,
  `a_read_takes_only_the_samples_it_delivers`,
  `streamid_none_lets_the_agent_choose_the_stream`,
  `a_sample_too_large_for_data_is_reported`,
  `max_samples_zero_ends_the_read_and_unlimited_has_no_limit`,
  `the_capacity_is_what_the_stream_still_delivers`.

- **HEARTBEAT of agent and client is tested on STREAMID_NONE** (DDS-XRCE
  1.0 §8.3.5.12). Tests: `a_heartbeat_of_the_agent_is_on_streamid_none`,
  `a_heartbeat_of_the_client_is_on_streamid_none`.

- **The XRCE serial line is framed after DDS-XRCE 1.0 Annex C.1**, in
  `zerodds-xrce`, the agent and the C, C++, Java, Python and Ada-native
  endpoint SDKs. A frame was `7E | stuffed payload | CRC big endian | 7E`:
  no `sourceAddress`, `remoteAddress` or `payloadLength`, and the CRC was
  CCITT-FALSE (not reflected, not complemented, 0x29B1 for "123456789") over
  the payload. A frame is now `7E | sourceAddress | remoteAddress |
  payloadLength LE | payload | frameCheck LE` (C.1.1); `frameCheck` is the
  FCS-16 of RFC 1662 over addresses, length and payload (C.1.1.6, 0x906E for
  "123456789"). A frame ends after its length, and a non-escaped `0x7E`
  before that drops it and begins the next (C.1.3).

  The agent took every frame of the line as the frames of one client,
  `[0xFE; 4]`, whatever the client's ClientKey, and its replies carried no
  address. It now has an address on the line (`address:`, default 0) and
  takes only the frames to it; a frame belongs to the client its header or
  CREATE_CLIENT names, else to the client registered from its
  `sourceAddress`, and the agent's messages go to that address. A failed
  write or encode on the line is reported; a read error other than the
  timeout ends the listener with the error, where it retried without a word.

  eProsima Micro-XRCE-DDS 3.0.1 frames as Annex C does but computes
  `frameCheck` as CRC-16/ARC over the payload alone
  (`StreamFramingProtocol.cpp`, `stream_framing_protocol.c`). The agent
  takes and makes those frames with `frame_check: crc16-arc-payload`;
  `zerodds-xrce` has `FrameCheck::Crc16ArcPayload`. The SDKs frame after
  Annex C only. Tests:
  `the_frame_check_is_the_fcs16_of_rfc_1662`,
  `a_frame_carries_the_addresses_the_length_and_a_little_endian_check`,
  `a_begin_flag_inside_a_frame_drops_it_and_begins_the_next`,
  `the_frame_check_of_micro_xrce_dds_is_taken_when_chosen`,
  `the_clients_of_a_serial_line_are_told_apart_by_their_address`,
  `a_serial_listener_takes_its_address_and_frame_check`, and the serial
  goldens of the SDKs.

- **A reassembled XRCE `FRAGMENT` run yields every submessage** (DDS-XRCE
  1.0 §8.3.5.14, 4-aligned as after a header, §8.3.3), at the agent and at
  the client. Both took the first and dropped the rest without a word. A
  run that is no sequence of submessages is a STATUS
  `STATUS_ERR_INVALID_DATA` at the agent and the new
  `ClientEvent::FragmentDiscarded` at the client, as is a failed
  reassembly at the client. `zerodds_xrce::submessages::decode_submessages`
  is the decoder `Message::decode` uses. Tests:
  `a_fragmented_run_of_two_submessages_runs_both`,
  `a_submessage_run_decodes_every_submessage_past_the_padding`.

- **`zerodds_sub_get_datareaders` takes the three state masks** of DDS 1.4
  §2.2.2.5.2.10 and lists the readers that hold samples in them; under
  GROUP access scope with `ordered_access` a reader once per sample, by
  source timestamp. It listed every reader, with samples or not.

  **Migration:** append `sample_states, view_states, instance_states`
  (`0, 0, 0` for any state) to the call; a reader without samples is not
  in the list.

- **`zerodds_sub_notify_datareaders` calls `on_data_available`** of every
  DataReader of the subscriber whose DATA_AVAILABLE changed (DDS 1.4
  §2.2.2.5.2.14), on the calling thread; it did nothing. The call covers
  the data: the next `zerodds_poll_listeners` does not report it again, and
  a poll's call is not repeated by `notify_datareaders` (§2.2.4.2.2). Test:
  `notify_datareaders_calls_on_data_available_once_per_change`.

- **A C reader applies HISTORY and RESOURCE_LIMITS** (DDS 1.4 §2.2.3.18,
  §2.2.3.19), as the typed reader does: KEEP_LAST(depth) keeps the newest
  `depth` samples of an instance; over `max_samples_per_instance` or
  `max_samples` a BEST_EFFORT reader drops the oldest, a RELIABLE one
  refuses the sample with SAMPLE_REJECTED and delivers it with a later
  take. It applied `max_instances` only and kept every sample: the
  default KEEP_LAST(1) now holds one sample per instance, and a C, C++ or
  C# reader that wants all of them sets KEEP_ALL. Tests:
  `crates/zerodds-c-api/tests/reader_resource_limits.rs`.

- **TIME_BASED_FILTER measures on a clock the setting
  `reader.time_based_filter_clock` chooses, and a RELIABLE reader gets
  the last filtered sample** (DDS 1.4 §2.2.3.12, which leaves the clock
  open):
  - `sender`, the default: the source timestamp of the change (INFO_TS),
    the reception time for a sample without one. `receiver`: the
    reception time. Env `ZERODDS_READER_TIME_BASED_FILTER_CLOCK`.
  - The typed reader measured with the time of its ingest, at the
    application's read. A writer that filters for the reader itself lost
    every sample that came in less than `minimum_separation` after the one
    before: InterCom DDS 4.3.1 → ZeroDDS delivered `size` 17, 37, 47, 57 …
    of 7, 17, 27 … (OMG `Test_TimeBasedFilter_0/1`).
  - Under RELIABLE the last filtered sample of each instance is delivered
    `minimum_separation` after it arrived when none passed until then
    ("the system should guarantee delivery the last sample"), with
    DATA_AVAILABLE, in the typed reader and in the C API and rmw. It was
    dropped.
  - The runtime path of the C API and rmw filters by the key hash it
    computed, not only by the writer's `PID_KEY_HASH` (without it all
    instances were one), and a reader in the writer's participant is
    filtered too. Under BY_SOURCE_TIMESTAMP the filter compared the
    reception time against the order's source timestamp; the two keep
    their own time.

  `UserSample::Alive` has the field `reception_timestamp`; `DcpsRuntime`
  has `add_tick_hook`. Tests: `crates/dcps/tests/time_based_filter_qos.rs`,
  `crates/zerodds-c-api/tests/time_based_filter.rs`.

- **The C API has coherent sets, the GROUP order and the PRESENTATION
  read order** (DDS 1.4 §2.2.2.4.1.9–10, §2.2.2.5.2.8–9, §2.2.2.5.3.8,
  §2.2.3.6; DDSI-RTPS 2.5 §8.7.5, §8.7.6), on the path of the typed API:
  - `zerodds_pub_begin_coherent_changes` and
    `zerodds_pub_end_coherent_changes` open and close a set on every writer
    of the publisher. The calls nest, a writer created inside an open set
    joins it, and an end without a set is PRECONDITION_NOT_MET. Under
    GROUP access scope the set spans the writers, which draw their group
    sequence numbers from the publisher's group; a writer is neither
    created nor deleted while the set is open (§8.7.6), in Rust
    `delete_contained_entities` neither.
  - A C reader under a subscriber with `coherent_access` takes a set whole
    once it ended and discards an incomplete one with the event
    `reader.coherent_set.incomplete_discarded`. Under GROUP access scope
    the subscriber orders the samples of a GROUP-scope publisher across its
    readers.
  - `zerodds_sub_begin_access` and `zerodds_sub_end_access` count: under
    GROUP access scope a read, a take and `get_datareaders` without an open
    `begin_access` are PRECONDITION_NOT_MET, except inside a data listener,
    and an `end_access` without one too.
  - A read or take returns the samples of an instance consecutively, in
    write order under TOPIC scope with `ordered_access`, one per call under
    GROUP scope with `ordered_access`.
  - C writers announce their publisher as `PID_GROUP_GUID`, C readers their
    subscriber.

  The four calls did nothing and returned OK; the reader handed out the
  members of an open set and the instances interleaved. The hold and the
  group order are one code for both APIs now,
  `zerodds_dcps::presentation`. Tests: `crates/zerodds-c-api/tests/presentation.rs`.

- **DATA_AVAILABLE and DATA_ON_READERS are flags** (DDS 1.4 §2.2.4.2.2):
  an `on_data_available` call or any read or take lowers DATA_AVAILABLE;
  `on_data_on_readers`, `on_data_available` of any reader or a read or take
  on any reader of the Subscriber lowers DATA_ON_READERS. They were up
  while unread samples were held: a `read_instance` of one instance left
  them up for another's, a WaitSet on them returned at once again, and a
  listener call left them up until the application read. Tests:
  `a_read_of_one_instance_lowers_data_available`,
  `an_on_data_available_call_lowers_data_available`,
  `a_take_on_one_reader_lowers_data_on_readers`.

- **Deleting a DataWriter unregisters its instances and, with
  WRITER_DATA_LIFECYCLE `autodispose_unregistered_instances` (default
  TRUE), disposes them** (DDS 1.4 §2.2.2.4.1.6, §2.2.3.21: the flag
  "will determine whether instances are ultimately disposed when the
  DataWriter is deleted"). A deleted writer sent no lifecycle marker;
  its readers took the instances to NOT_ALIVE_NO_WRITERS when the SEDP
  dispose of the publication arrived. `writer.unregister_on_delete:
  false` (env `ZERODDS_WRITER_UNREGISTER_ON_DELETE=0`) keeps that way.
  It is the state a reader ends in with Connext 7.7.0, Fast DDS 3.6.1,
  CoreDX 6.15.3 and HDDS 1.4.6 as the publisher, which the OMG dds-rtps
  case `Test_FinalInstanceState_2` asks for; with the default, ZeroDDS
  as the publisher fails that case against Connext and Fast DDS, as
  Cyclone 11.0.1 and OpenDDS 3.35 do against themselves (measured on the
  Linux test host). Test:
  `delete_datawriter_disposes_and_unregisters_its_instances`.

- **Deleting a reliable DataWriter waits for its readers to acknowledge
  what it sent**, the unregister and dispose markers of §2.2.2.4.1.6
  among it, at most `writer.linger_ms` (env `ZERODDS_WRITER_LINGER_MS`,
  default 1000, the default of Cyclone DDS's
  `Internal/WriterLingerDuration`; `0` removes the writer at once). It
  asks for the acknowledgment with a HEARTBEAT; a writer whose readers
  have everything goes at once. The writer used to remove itself right
  after the markers, its SEDP dispose 77 µs behind the last one, and
  could repair none of them; now Connext 7.7.0 acknowledges every marker
  before the SEDP dispose goes out (both measured with the OMG dds-rtps
  `Test_FinalInstanceState_1`). In 1 of 14 runs of that case before,
  Connext reported NOT_ALIVE_NO_WRITERS for the disposed instances, in 0
  of 10 after; the run was not captured, its cause is not established.
  Test: `a_deleted_writer_goes_once_its_reader_has_the_dispose`.

- **`on_data_on_readers` takes an arrival from `on_data_available`**
  (DDS 1.4 §2.2.4.4: "if on_data_on_readers is called, then the
  middleware will not try to call on_data_available"). Both were called.
  `Subscriber::notify_datareaders` hands the change on to the
  DataReaderListeners. Tests: `listener_integration.rs`, six
  tests changed to the specification's expectations.

- **`DataWriter<T>` and `DataReader<T>` are handles**: `Clone` gives
  another handle to the same endpoint, as `lookup_datawriter` and
  `lookup_datareader` do. The endpoint ends with its deletion or with
  its last handle, as it ended with its value before; an operation on a
  handle of a deleted endpoint returns `AlreadyDeleted` (§2.2.1.1).
  `DataReader::with_filter` sets the filter for every handle.

- **`Topic<T>` and `ContentFilteredTopic<T>` are `Send` and `Sync`
  whatever `T` is**: they hold no `T` (`PhantomData<fn() -> T>`).

- **A DataReader's data listeners run on the thread that handed it the
  samples** — a receive thread, or the writing thread for a reader of the
  same participant — as Cyclone DDS and Fast DDS call them, and one
  thread at a time per reader. They ran on the listener dispatcher's
  thread, which spun for 50 µs after every data pass so the receive
  thread need not wake it per datagram, and so held a core for as long
  as a stream ran: 0.94–1.07 µs of CPU per sample on the Linux test host
  with a 1 kB BEST_EFFORT stream at 800 kS/s; it takes none now, with
  the taking and the receive thread as before. A RELIABLE write from
  inside a data listener does not wait for the flow-control window: the
  thread may be the one that processes the acknowledgements. The other
  statuses' listeners stay on the dispatcher. Test:
  `a_listener_writes_from_the_receive_thread_without_waiting_for_the_window`.

- **`DataReader<T>`'s operations ask `T: Send + 'static`**, as
  `Subscriber::create_datareader` already did: `take` hands out the `T`
  admission decoded, which the reader cache keeps as
  `Box<dyn Any + Send>`. **Migration:** generic code over a
  `DataReader<T>` with `T: DdsType` alone adds `Send + 'static` to its
  bound.

- **The zerodds-async §9.1 gate (`write().await` within 5 % of
  `write()`) measures one live writer on the release build.** It compared
  two offline writers whose writes only fill a test queue, 78 ns each on
  the Linux test host, in the instrumented debug build of the `test` job;
  pipeline 7214 failed it at 1.070 once the sync write had lost its
  per-write allocations. Two sync writers measured that way differed by as
  much as the overhead looked for, and against 78 ns any `.await` is 7 %:
  an `async` block around the sync write cost 5.2–5.9 ns,
  `AsyncDataWriter::write` 5.8–6.4 ns. The test now times the async
  writer's own sync writer against its `write().await` on a live
  participant without a reader, alternating which goes first, and is
  `#[ignore]` under `debug_assertions`; `perf-gate` runs it with
  `--release`: 1.003–1.029 over six runs, about 511 ns per sync write.
  `AsyncDataWriter::write` keeps its retry loop in a future of its own,
  entered only on `OutOfResources`: inline it made every write's future
  larger, 10 ns per offline write against 3.5 ns apart.

- **`OutboundDatagram::targets` and `MessageBuilder::open` take an
  `Arc<Vec<Locator>>` instead of an `Rc<Vec<Locator>>`** (`zerodds-rtps`).
  A writer now keeps one target list per matched reader and hands every
  datagram a reference to it; a writer moves between threads, so the list
  it keeps has to be `Send`. Callers that built an `Rc::new(vec![..])`
  build an `Arc::new(vec![..])`.

- **`zerodds_perf sub` takes when its listener wakes it.** It used to sleep
  1 ms between `take()` calls, so under `KEEP_LAST(1)` its loss column
  measured its own loop: about 500 samples a second of a 440 kS/s stream.
  `ZERODDS_PERF_SUB_POLL_US` still selects the poll loop. `pub` writes one
  sample over and over with its counter moved, as `ddsperf` does, and reads
  the clock once per 256 writes.

- **The `bench-regression` baselines are reseeded on the CI runner**
  (pipeline 7166, `RUN_BENCH_REGRESSION_UPDATE=true`), each transport
  without the same-host channel and the channel as a cell of its own: p50
  roundtrip, median of three runs, UDPv4/64 41.25 µs, TCPv4/64 86.59 µs,
  SHM/64 59.94 µs, SameHost/64 29.87 µs (4096 bytes: 42.40, 99.07, 65.79,
  33.38). The old TCPv4 and SHM rows, 64.51 and 64.67 µs, were taken while
  the same-host path carried every transport's payload.

- **`bench-regression` measures each transport and the same-host channel
  apart.** Since `c996fd7a076` the same-host channel carries datagrams to
  UDP locators only, so the `UDPv4` cell measured the channel; before it,
  the older same-host path carried user data for every transport and the
  `TCPv4` and `SHM` cells measured that path too. The jump the nightly of
  2026-10-06 reported (TCPv4/64 p50 90.1 µs against a baseline of 64.5) is
  that change and not a slower transport: on the Linux test host without the channel,
  TCPv4/64 is 50.8 µs at `8f94dbd7d6e` and 58.6 µs now, SHM/64 31.8 and
  32.7, UDPv4/64 34.7 and 36.8. The transport cells now run with
  `ZERODDS_SAME_HOST_SHM=0` and a `SameHost` cell measures the channel.
- **The Homebrew channel has a build.** A `macos-bundle` job on a runner
  tagged `macos` packs `zerodds-<v>-{aarch64,x86_64}-apple-darwin.tar.gz`
  with their sha256, `render-homebrew.sh` renders the formulae from them,
  and the bridge sub-formulae are service formulae over the meta
  formula's binaries with an `install` method. The runner is not
  registered yet, so the job has not run.
- **`ros-<distro>-rmw-zerodds-cpp` is built for Humble, Jazzy, Kilted and
  Rolling** (`ros-rmw-deb` as a matrix), Iron is out of the supported list,
  and the job has two processes exchange twenty `std_msgs/String`
  messages through the installed package. Only the Jazzy build has run so
  far (nightly 7117), before the matrix and the exchange were added.

- **A ZeroDDS GUID prefix opens with the vendor id** (`06ee6f30fe9`).
  DDSI-RTPS 2.5 §9.3.1.5 puts `vendorId` in octets 0..2 of `guidPrefix`
  ("shall"); ZeroDDS put a host id there. `GuidPrefix::zerodds` writes
  `0x01F0`, the host id in octets 2..6 (`GuidPrefix::host_id` reads it
  there) and six octets made unique from the PID and a clock-seeded
  counter. Every generator uses it. The wire identity of every
  participant changes; same-host SHM and UDS decisions read the new
  host id.

- **BREAKING: a `DdsType` without a big-endian codec refuses big-endian**
  (`0df940ec023`). `encode_be`/`decode_be` defaulted to the
  little-endian codec and wrote little-endian octets under a big-endian
  encapsulation. They refuse now unless the type sets
  `BYTE_ORDER_AGNOSTIC`.

- **BREAKING: `ReconnectExhausted` carries the last error**
  (`06ee6f30fe9`). `amqp-dds-endpoint`'s
  `ClientError::ReconnectExhausted { attempts, last }` keeps the error of
  the last attempt; it was a count alone.

- **BREAKING: `zerodds_idl_parse::Diagnostic` has a `file` field**
  (`70ac19a8b05`), `None` for the unit itself. A struct literal adds
  `file: None`.

- **Model snapshots are version 3** (`c5910638396`). A version 2
  snapshot is refused rather than misread.

- **Status listeners run when a status changes** (`18d4f22089b`,
  `54d289e7d3f`). DDS 1.4 §2.2.4.1: a reader's, writer's and topic's
  communication statuses were dispatched only inside the status getters
  and `drive_listeners()`. A dispatcher thread per runtime runs them on
  the runtime's status hook; a first poll at zero dispatches nothing.

- **21 crates no longer claim `no_std`** (`e57af154bcd`). They did not
  build for `thumbv7em-none-eabihf`; the category, the keyword and the
  documentation line went. The remaining 23 are built by
  `tools/no-std-claims-gate.sh` in the CI job `no-std`.

- **`#![no_std]` in `lib.rs` is a claim the gate measures** (GitHub #44–#59).
  73 crates carried `#![no_std]` or `#![cfg_attr(not(feature = "std"),
  no_std)]`; 34 of them did not build for `thumbv7em-none-eabihf` with
  `--no-default-features` (plus `alloc`). 19 build now: workspace
  dependencies are taken without default features and `std`/`alloc` are
  passed on, socket2 and the monitor are optional under `std` in
  `zerodds-transport-udp`, roxmltree is taken without default features, and
  the parts behind a `std::sync::Mutex` are behind `std` — the POA instance,
  the CosEvent channels, the CCM `HomeFinder` and `PortRegistry`, the
  in-memory `NamingContext`, the D&C `ContainerHost`, the bridge servant.
  `zerodds-dlrl` takes its 64-bit atomics from portable-atomic. 15 crates
  lose the attribute because their function needs `std`: `zerodds-dcps`
  (`alloc` implied `std` already), `-dcps-async`, `-rpc`, `-rt-linux`,
  `-transport-shm`, `-monitor`, `-proto`, `-conformance`, `-ts-wasm` and the
  six security plugin crates `-crypto`, `-keyexchange`, `-pki`,
  `-permissions`, `-runtime`, `-logging`. `tools/no-std-claims-gate.sh`
  reads the attribute as well as the manifest: 58 crates, 0 failures.

- **BREAKING: the default dialect is the specification, not Cyclone**
  (`b1560e5ec68`). Four axes change what goes on the wire when a caller names
  no dialect: `default_extensibility` `Final` → `Appendable` (XTypes 1.3
  §7.3.1.2.1.8), `pl_cdr1_headers` `AlwaysExtended` → the short header wherever
  §7.4.1.2.2 allows it, `must_understand` `Declared` → `DeclaredAndKey`, plus
  a `wstring`'s code-unit byte order and the branch for a negative case label
  on a signed discriminator narrower than 32 bits.

  In practice: an aggregate whose IDL carries no extensibility annotation now
  gets a DHEADER under XCDR2. Cyclone's `idlc` reads the same silence as
  `@final` and will read that DHEADER as the first member. **A caller talking
  to a Cyclone peer asks for its answers by name** — `--dialect cyclone` on
  the probes, `zerodds-idlc --default-extensibility final` for generated code,
  or `zerodds_build::Config::default_extensibility(DefaultExt::Final)` in a
  `build.rs`.

- **BREAKING (generated code): a bounded collection's helper names carry
  the bound in front of the element** (`2e8f74034fe`). `sequence<string, 4>` and
  `sequence<string<4> >` used to get one name, `seq_string_b4`, and so one
  codec body — the member declared first decided whether the length or the
  string was checked. Same for nested sequences and for a map's bound against
  its value's. Now `seq_b4_string` beside `seq_string_b4` in every column;
  unbounded names are unchanged. In C the name is also the struct a header
  declares (`zd_seq_long_b4` is `zd_seq_b4_long`), so code that names one
  has to follow.

- **BREAKING (`zerodds-security-runtime`): `SecurityProfileConfig` carries
  a `Material` per entry and the key's password** (`f44e6061f25`,
  `e29a7520cb7`). The six paths are `Material::File` or `Material::Inline`
  — a `data:` URI is content, not a path — and `identity_key_password`
  is new; so are `max_blocks_per_session` (`7f684a325da`) and
  `identity_crl` (`011b8e183b8`). **Migration:** `.into()` on a `PathBuf`,
  `identity_key_password: None` where the key is not encrypted, and
  `max_blocks_per_session: None, identity_crl: None` for the defaults.

- **BREAKING (`zerodds-lang-rules`, `zerodds-lang-cst`): `@verbatim`
  nodes in every column** (`a7c29ac5be5`). Seventeen target CSTs gained a
  `Verbatim` variant, several structs a `BodyText` field, and
  `adapter::elixir::elixir_modules` returns `elixir::TopLevel` entries.
  A `match` over one of those enums, or a struct literal of one, has to
  name the new parts.

- **BREAKING: annotations in a `CompleteTypeObject` take the form of
  DDS-XTypes 1.3 Annex B** (`45eb03d1048`). A member with `@min`, `@max`,
  `@unit` or `@hashid`, or a type with `@verbatim`, got a `COMPLETE` hash no
  vendor computes: `AppliedBuiltinMemberAnnotations` had no `DHEADER`, every
  `AnnotationParameterValue` sat behind a length of its own instead of being
  the final union, and `@default` went on the wire as a fifth member the IDL
  does not have. Measured on one struct against Cyclone DDS 11.0.1 and RTI
  Connext 7.7.0: ZeroDDS's object is now Cyclone's octet for octet, and RTI's
  decodes. `@default` stays in the in-memory object only; XTypes 1.3 has no
  slot for it. `AppliedAnnotationParameter::value` is an
  `AnnotationParameterValue`, not bytes.

- **BREAKING: `long double` goes on the wire as binary128** (`a3dc668fff5`).
  It used to be a `double` followed by eight zero bytes — right length, wrong
  value, reported as success. Now sixteen octets per CORBA 3.3 part 2
  §9.3.1.3 and XTypes 1.3 table 31, all sixteen reversed on big-endian. An
  rc.6 peer that sends or reads `long double` is not compatible with rc.7.

- **BREAKING: the encapsulation options carry the padding count**
  (`16884c5e117`), the low two bits of the second options byte per XTypes 1.3
  §7.6.3.1.2. ZeroDDS neither wrote nor read the field. Measured with tshark:
  Cyclone and RTI write `options 0x0003` for a one-octet payload — a peer that
  evaluated the field took every ZeroDDS payload of non-multiple-of-four
  length to be up to three bytes shorter than it was.

- **BREAKING (`zerodds-rtps`): `ParticipantBuiltinTopicData` locator fields are
  now `Vec<Locator>`, not `Option<Locator>`.** Every field that is semantically a
  locator list per DDSI-RTPS 2.5 §9.6.1 (`default_unicast_locators`,
  `default_multicast_locators`, `metatraffic_unicast_locators`,
  `metatraffic_multicast_locators`) changed type, and the four fields were
  renamed to the plural. This is required for #27 (a `*_LOCATOR` PID may repeat;
  the wire already allowed it — decode now retains all, in LE and BE).

  **Migration:**
  - Construction: `default_unicast_locator: Some(loc)` → `default_unicast_locators: vec![loc]`; `…: None` → `…: Vec::new()`.
  - Single-value reads: use `primary_default_unicast_locator()` /
    `primary_metatraffic_unicast_locator()` (return `Option<Locator>`, first of
    the list), or `metatraffic_or_default_unicast_locators()` for the full
    fan-out set.
  - Decode no longer filters locators; routing/usability selection moved to
    DCPS/transport (`locator_looks_routable` is a public predicate there).
  - No wire-format change and no on-the-wire compatibility break — repeated
    locator PIDs are standard RTPS and are emitted/parsed by Cyclone/FastDDS.

- **BREAKING: `ParsedSubmessage` is `#[non_exhaustive]`** (`f71a2ec85c7`). An
  exhaustive `match` outside this workspace needs a wildcard arm. The variant
  that forced it is `InfoDestination` (`1cbe25e22cc`).

- **BREAKING: two builtin-topic structs and one config struct grew a field.**
  `PublicationBuiltinTopicData` and `SubscriptionBuiltinTopicData` carry
  `vendor_id` (`52128b12557`); `UserReaderConfig` carries `resource_limits`
  (`8e3688b6fdf`). `UserReaderConfig` has a `Default` since `71b9ff4d8cc`, so
  `..Default::default()` makes the next field a change to one file rather
  than to seventy.

- **The reliable receive cache holds 65,536 samples per writer proxy, not 256**
  (`6f4d4a569b2`). Measured on a quiet host at 114.7 kS/s: the same cell lost
  between 1.78 and 6.69 percent with 256 and 0.00 with 65,536. It is a cap and
  not a reservation — the cache is a `BTreeMap` — so the memory appears only
  while an earlier sequence number is genuinely missing. A reader's own
  RESOURCE_LIMITS now reaches it (`8e3688b6fdf`); where memory is the tighter
  constraint, `ZERODDS_MAX_SAMPLES_PER_PROXY` lowers it per participant.

- **BREAKING (CMake): the option names carry a prefix** (`ae548d63f22`).
  `BUILD_ZERODDS_CPP` → `ZERODDS_BUILD_CPP`, `BUILD_ZERODDS_IDLC` →
  `ZERODDS_BUILD_IDLC`, `BUILD_EXAMPLES` → `ZERODDS_BUILD_EXAMPLES`,
  `BUILD_TESTS` → `ZERODDS_BUILD_TESTS`. `CMAKE_BUILD_TYPE` is no longer
  forced to `Release` unconditionally.

- **BREAKING (Rust API): `CacheChange` carries `inline_qos`, DATA_FRAG has no
  key-hash flag** (`5536e2abcac`). A struct literal of `CacheChange` outside
  this workspace needs the new field (constructor callers are unchanged). The
  non-standard DATA_FRAG `hash_key_flag`, its H-bit constant and its decoder
  argument were removed; a key hash travels as `PID_KEY_HASH` in the inline
  QoS, as for DATA.

- **Same-host traffic between ZeroDDS participants runs over one shared-memory
  channel per participant pair** (`c996fd7a076`, `51274f0cb96`,
  `5ab1427ddd0`), not over a segment per writer/reader pair. The channel
  carries every unicast datagram, user data, SEDP and WLP alike; SPDP stays
  on multicast. `transport.same_host_shm: false` turns it off at run time
  (`f2f9d22cc20`). Its lifetime is the participant's: a lock on each
  segment and doorbell marks it in use, orphans are swept at start, on Linux,
  macOS and Windows (`8a7cde41e7d`, `6b3be68cbcf`, `1b56fde6644`), and a
  mapping keeps no file descriptor (`3e714db8c59`).

- **`zerodds_runtime_destroy` shuts the runtime down** (`7489df77b9e`). It
  stops the threads, announces the participant's departure and closes its
  channels and sockets; freeing the handle alone left the participant on the
  wire until the process ended. `DcpsRuntime::shutdown` wakes its receive
  threads and closes the user transport (`4b96317ab0a`, `f04d083ed2f`); a
  new `Transport::close` (default: nothing) is what a transport ends there.

- **`DataReaderQos` and `DataWriterQos` default `RESOURCE_LIMITS` to
  `LENGTH_UNLIMITED`** (`a2c35049f2e`, `2932c24cd05`), as DDS 1.4 specifies;
  a live writer holds its limits and a write without room waits, then
  returns `TIMEOUT` (`fc3b5ae4ba3`).

- **Without a configured SPDP period a participant beacons at least three
  times a lease** (`f1b40400dfa`): the period is the lesser of 5 s and a
  third of the lease, at least 100 ms.

- **The bridge daemons read their command line through
  `zerodds_config::cli`** (`492a70ad206`). The webdds and websocket daemons
  now say `flag X needs a value` and `bad value for X: V` like the others.

- **BREAKING: the DDS-RPC Basic mapping writes classic CDR samples, announces
  the interface's topic types and places the `Call` union after the header**
  (DDS-RPC 1.0 §7.5.1.1, §7.5.1.1.6/7; `c5285c57fad`, `e305669e2c4`,
  `80df19b642f`, `ec3707125a9`, `3a6ff8b0a50`). `Requester` and `Replier`
  announced `zerodds::RawBytes` as the type name, wrote XCDR2, put the
  payload unaligned behind the header and answered an error with a reply
  that had no `data`. They now announce `${interfaceName}_Request` and
  `_Reply`, write XCDR1 (§7.5.1.1 targets DDS 1.3), start the `Call` union
  on a 4-octet boundary after the `RequestHeader` and let an error reply
  carry the `default` case of the `Return` union
  (`wire_codec::ERROR_REPLY_DATA`). The endpoints offer the XCDR1 data
  representation. A peer that expects the earlier samples neither matches
  on the type name nor decodes the sample. The Enhanced mapping stays
  XCDR2. The bridge requester of `zerodds-webdds-bridge` announces the same
  type names and speaks classic CDR.

  **Migration:** `RpcEndpointOptions::wire_encoding` with
  `WireEncoding::Xcdr2` (Rust), `wire_encoding()` on the params (C++),
  `WireEncoding.XCDR2` (Java) select the earlier samples. Tests:
  `the_call_union_starts_on_a_4_octet_boundary`,
  `the_error_reply_data_is_the_default_case_of_the_union`,
  `the_topics_are_announced_with_the_interface_type_names`,
  `the_two_headers_take_the_same_octets_in_both_columns`.

- **BREAKING: a `Replier` answers requests for its own instance only, a
  `Requester` drops replies to other clients, and the request identity is
  the identity of the sample** (DDS-RPC 1.0 §7.2.1, §7.6.2, §7.8.1,
  §7.8.2, §7.11.1.4.3; `4432cc165c6`, `35aa702e490`, `58634aa2702`,
  `2314c1c5fb5`, `2fe2b7cdea1`). A named replier answered requests that
  carried no instance name; it ignores them now, and a request whose
  `instanceName` differs from the replier's is ignored in Rust, C++ and
  Java, also when one of the names is empty. A requester on a shared reply
  topic received the replies of other clients; the C++ and Java
  requesters drop a reply whose related request id carries another
  request-writer GUID. `Requester` writes the RTPS GUID of its request
  writer and the sequence number the writer is about to assign into the
  `RequestHeader` (offline it keeps a synthesized GUID). The C++ and Java
  bindings correlate over the explicit `RequestHeader::requestId`, so a
  binding whose reader reports no sample identity correlates.
  `SampleIdentity::RELATED_SAMPLE_IDENTITY_INVALID` is
  `{ GUID_UNKNOWN, SEQUENCENUMBER_UNKNOWN }`, sequence number
  `{ high = -1, low = 0 }`, not 0.

  **Migration:** give the requester the instance name of the replier it
  talks to (`Requester::with_instance`); code that compares a sequence
  number against 0 as "no identity" compares against
  `SampleIdentity::UNKNOWN`. Tests:
  `a_named_replier_does_not_answer_a_request_without_an_instance`,
  `tick_filters_requests_for_other_instance_name`.

- **BREAKING: operation opcodes are the HASH of the operation name, an
  attribute implies two operations, and the dispatcher's error codes follow
  §7.5.2** (DDS-RPC 1.0 §7.5.1.1.3, §7.5.1.1.6 rule 5a, §7.5.2, §7.7.1.1;
  `c4a68d07800`, `259cf675efd`, `b527a9f5802`, `2fe2b7cdea1`,
  `b7f5da73ca2`). `function_call` numbered the operations sequentially; the
  opcode is now the HASH that the case labels of the `Call` and `Return`
  unions carry. `ServiceDef::all_methods` implies
  `get_attribute_<name>` and `set_attribute_<name>` for an interface
  attribute, so the unions include them, and a declared operation of that
  name is refused. A generated Rust dispatcher answers an unknown operation
  with `REMOTE_EX_UNSUPPORTED` and an undeclared exception with
  `REMOTE_EX_UNKNOWN_EXCEPTION`; the replier answers a failed reply encoding
  with `REMOTE_EX_UNKNOWN_EXCEPTION`, not `REMOTE_EX_OUT_OF_RESOURCES`.
  `@DDSService(name = "…")` supplies the service segment of the topic name
  (`<interface>_<name>_Request`) in `JavaServiceDef` and no longer replaces
  the interface name. A caller that built case labels or topic names
  itself recomputes them.

- **`evolution_rules::is_compatible` follows DDS-RPC 1.0 §7.7** (`17fe2de3f32`).
  The Basic mapping treats added, removed and reordered operations as
  compatible and a signature change as breaking. The Enhanced mapping treats
  added, removed and reordered parameters and return values as breaking
  (default `@final`) and allows type changes; `AddRemoveException` is a new
  entry. Tests: `basic_mapping_change_signature_is_breaking`,
  `basic_mapping_add_remove_operation_is_compatible`.

- **BREAKING (`zerodds-rpc`): the default QoS keeps all samples, and
  `instance_name` is limited to 255 octets** (DDS-RPC 1.0 §7.10.2,
  §7.5.1.1.1; `ff6353d0ef2`, `e5f4e895ad1`).
  `RpcQos::default_basic` and `default_enhanced` used KEEP_LAST with depth
  10 and 64; they use KEEP_ALL, and `DEFAULT_HISTORY_QOS` replaces
  `DEFAULT_BASIC_HISTORY_DEPTH` and `DEFAULT_ENHANCED_HISTORY_DEPTH`.
  `RequestHeader::to_cdr_le`, `to_cdr_be` and
  `wire_codec::encode_request_frame` return `RpcResult` and refuse an
  `instance_name` longer than `string<255>`; `MAX_STRING_LEN` is 255.

- **BREAKING (C++ and Java runtimes of DDS-RPC): the classes take the form
  the specification gives them** (DDS-RPC 1.0 §7.11.1.3–.5, §7.11.2.2;
  `2ea2abb7d84`, `208e7e0b25c`, `771f1284680`). C++: `RequesterParams`,
  `ReplierParams`, `ServiceParams` and `ClientParams` carry participant,
  publisher, subscriber, service name, instance name, topic name suffixes,
  interface name, binding style and QoS; the service name names the topic
  (§7.4.1) and `instance_name()` the instance, where the service name had
  been used as the instance name. `Requester`, `Replier`, `ServiceEndpoint`,
  `ClientEndpoint`, `ServiceProxy` and `Server` are reference types, endpoints
  are created through a `Publisher` and `Subscriber`, `send_request` takes a
  `WriteSampleRef`, and a local failure is a `LocalError` (Figure 7.6), not
  `RemoteOutOfResourcesError`. `DomainParticipant::create_writer` and
  `create_reader` take the DDS type name beside the topic name, so a
  request topic is announced as `${interfaceName}_Request`. Java:
  `Requester`, `Replier`, `RequesterParams`, `ReplierParams` and `Server`
  are interfaces with `…Impl` classes behind them, `RPCRuntime.over`
  returns one runtime per participant and is the factory for params and
  server, `Sample.Iterator` is a `ListIterator`, and the `Support` topic
  constants of generated code are module-qualified
  (`robot::Calculator_Request`).

  **Migration:** construct through `RPCRuntime.over(participant)` in Java
  and through `ServiceParams`/`ClientParams` in C++. Tests:
  `the_cpp_rpc_runtime_and_the_generated_header_run_together`,
  `the_java_rpc_runtime_and_the_generated_services_run_together`.

- **`zerodds_writer_set_qos` and `zerodds_reader_set_qos` refuse a change of
  HISTORY, RESOURCE_LIMITS and the `max_blocking_time` of RELIABILITY**
  (DDS 1.4 §2.2.3; `19814c9f2e9`). They returned success for these; the
  result is `ImmutablePolicy`, as for RELIABILITY and DURABILITY. Of the
  policies the DDS-RPC QoS carries (§7.10.2), only DEADLINE and LIFESPAN
  (writers) are changeable. **Migration (C):** set these policies at the
  creation. Test: `the_mutable_policies_of_a_live_endpoint_change_and_the_immutable_ones_are_refused`.

- **`RpcQos::from_xml_profile` and `from_qos_url` follow `base_name` and refuse
  what `RpcQos` cannot carry** (DDS-XML 1.0 §7.3.2.4.2, §7.3.2.4.3;
  `9b74a81b0a9`). The named profile was read without its base chain, so
  the policies of a base profile were missing. The chain is resolved through
  `zerodds_xml::resolve_profile`. A policy beyond reliability, durability,
  history, resource limits, lifespan and deadline, the container of an entity
  the RPC layer does not configure, `lifespan` in a reader container, and a
  policy that the writer and reader containers set differently are
  `RpcError::UnmodelledQos`. A circular `base_name` chain and a base defined
  after its derived profile are `QosProfileInvalid { path, reason }`; only
  an unknown library or profile is `QosProfileNotFound`. A profile with
  several `<datawriter_qos>` or `<datareader_qos>` containers uses the one
  without a topic filter, else the first (`zerodds_xml::default_qos`).
  **Migration:** `XmlProfileOptions::ignore_unmodelled`
  (`from_xml_profile_with`, `from_qos_url_with`, `from_service_profiles_with`)
  reads what it can. Tests: `from_xml_profile_follows_base_name_chain`,
  `from_xml_profile_unresolvable_chain_is_invalid_not_missing`,
  `a_policy_the_endpoints_cannot_carry_is_refused_by_name`.

- **`service_mapping::lower_service` refuses the IDL that the DDS-RPC service
  grammar leaves out** (DDS-RPC 1.0 §7.3.1.1; `1627b386b56`). `import`,
  `typeid`/`typeprefix`, CCM and non-plain interface forms, declarations of
  types, constants and exceptions inside an interface body, `oneway` (and
  `@oneway`) and `context` clauses are `RpcError::OutsideServiceGrammar`,
  naming the first construct found. A constant in an interface body used to
  vanish and a `oneway` operation lost its reply structure and `Return`-union
  case without a message. Tests:
  `a_nested_declaration_is_outside_the_service_grammar`,
  `the_oneway_keyword_is_outside_the_service_grammar`.

- **`zerodds-idlc generate --lang java` writes `ZdServices` to a file of its
  own** (`25aa4020218`). The Java text holds `ZdTypes`, `ZdServices` and
  `ZdCodec` as public top-level classes, and JLS §7.6 allows one per file;
  `ZdServices` stayed in `ZdTypes.java`, which does not compile. The output
  is one file per public class (`generate::java_units`). Test:
  `crates/lang-rules/tests/java_units.rs`.

- **BREAKING (C++ API): the `dds::` value, QoS, status and sample classes are
  the ones DDS-PSM-Cxx 1.0 §7.5 and §7.6 define** (`036e7235a9e`,
  `8e2afae80f4`, `b5df4c0dc8e`, `9feb13103aa`, `cd7f594cdff`, `124b33e4dee`).
  `Duration::from_millis` and `to_millis` are `from_millisecs` and
  `to_millisecs`; `Duration::is_infinite()` is gone (compare with
  `Duration::infinite()`, which is `{0x7fffffff, 0x7fffffff}` as DDS 1.2
  IDL §9.3.2 has it and also accepts the C API's spelling); `Time::sec()`
  is `int64_t`. The policies are in `dds::core::policy` with `safe_enum`
  kinds, the QoS classes are `TEntityQos` containers, and `dds/core/qos.hpp`
  and the `dds::core::*Qos` classes are gone; `DataWriterQos` and
  `DataReaderQos` no longer hold PARTITION, PRESENTATION, GROUP_DATA and
  TOPIC_DATA, which belong to the Publisher, Subscriber and Topic;
  `Reliability::Reliable_` is `Reliability::Reliable`. The status classes
  have constructors and accessors instead of public fields.
  `read(max_samples)` and `take(max_samples)` are gone
  (`select().max_samples(n)`). `dispose_instance(handle)` and
  `unregister_instance(handle)` took a sample and take a handle.
  `ContentFilteredTopic<T>(topic, name, Filter)` replaces the constructor
  with participant, expression and parameter list, and `topic()` replaces
  `related_topic()`. `ReadCondition` and `QueryCondition` are classes, not
  templates; `Query::data_reader()` replaces `native_reader_handle()`.
  `BuiltinTopicKey::value()` is `dds::core::array<uint8_t, 16>`, and
  `ParticipantBuiltinTopicData::key()` replaces `guid()`.

  **Migration:** `from_millisecs`/`to_millisecs`, `select().max_samples(n)`,
  `Reliability::Reliable` and the other replacements named above;
  `crates/cpp/tests/smoke_dds_psm.cpp` shows the forms
  (`test_qos_composition`, `test_samples_api`, `test_entity_operations`,
  `test_default_qos_matches_the_specification`).

- **BREAKING (C++ generated types): `zerodds-idlc generate --lang c++`
  writes the DDS-PSM-Cxx 1.0 §7.4 and §8.1 mapping by default**
  (`13777502ceb`). A structure is a class with accessor functions
  (`t.celsius()` reads, `t.celsius(21.5)` writes) instead of public fields,
  a union has `_d()` and one accessor per case, `@optional` is
  `dds::core::optional`, an array `dds::core::array` and a `map`
  `std::map`. The native types the codec reads and writes stand in the
  namespace `zd_native`.

  **Migration:** accessor calls instead of field access, or
  `--cpp-mapping native` for the structures with public fields of rc.6.

- **BREAKING (C++ API): vendor interfaces left the namespaces that
  DDS-PSM-Cxx 1.0 §2.2 reserves, and entity classes carry no vendor
  members** (`4dbadb87eda`, `34dd648fbb7`, `71ff4943db2`).
  `check_status`, `DataRepresentationKind`, `cdr_lite` and `Fixed` are in
  `zerodds::psm` (`zerodds/psm/check_status.hpp`, `type_support.hpp`,
  `Fixed.hpp`); `dds/core/Fixed.hpp` is gone and `dds::topic::core` no longer
  exists. `DomainParticipantFactory`, the `ignore_*` members,
  `discovered_*_count`, `native_handle`, `participant_handle`, `borrow`, the
  per-entity `*_handle` accessors, `wait_for_matched` and
  `native_cft_handle` are removed from the public classes;
  `StatusCondition` takes an entity instead of `void*`. `zerodds-idlc`
  writes `::zerodds::psm::DataRepresentationKind`, so generated headers are
  regenerated. Every header that names `uint32_t`, `int64_t` and the like
  includes `<stdint.h>`, which declares them globally as §7.4.2 requires.

  **Migration:** vendor access goes through `operator->` or `delegate()`;
  `default_participant_qos` stays on `DomainParticipant`.

- **The `dds::` reference and value types are `T…<DELEGATE>` templates**
  (DDS-PSM-Cxx 1.0 §7.5; `429cdde1978`, `4a96017d92a`). `Publisher`,
  `Subscriber`, `DomainParticipant`, `Topic<T>`, `ContentFilteredTopic<T>`,
  `DataReader<T>`, `GuardCondition`, `StatusCondition` and `WaitSet` derive
  from `TPublisher`, `TSubscriber`, … over ZeroDDS's delegates, and the 22
  policies, the 11 status classes, `InstanceHandle`, `SampleInfo` and
  `DomainId` are `typedef T…<detail::…>`. A `Value<D>` takes its delegate by
  move. Where the specification's text has a template template parameter
  for the delegate, ZeroDDS takes the full delegate type
  (`TSample<T, DELEGATE>`, `DataReaderDelegate<T>`).
  `TWaitSet::dispatch`, `conditions` and `detach_condition` return `bool`.

- **BREAKING (Java PSM): errors are exceptions, not `ReturnCode` values**
  (DDS-Java-PSM 1.0 §7.3.2, Table 7.1; `7f18142b5e1`). The binding had its
  own `org.omg.dds.core.ReturnCode` enum. A `write()` on a closed or not yet
  enabled writer returned a code, and the sample was lost if the caller did
  not check it; `read()`/`take()` on a closed reader returned an empty list
  that could not be told from "no data". `org.omg.dds.core` has the
  abstract `DDSException` and its eight PSM subclasses, with ZeroDDS's
  concrete ones in `org.zerodds.core`. `write`, `dispose`,
  `unregisterInstance`, `assertLiveliness` and `enable` return `void` and
  throw `AlreadyClosedException` or `NotEnabledException`; `read`/`take`
  throw instead of returning an empty list; a null argument is an
  `IllegalArgumentException` (RETCODE_BAD_PARAMETER). The `ReturnCode`
  enum is removed. **Migration:** catch the exceptions where the code
  tested the return value. Tests:
  `writeOnAClosedWriterThrowsAlreadyClosed`,
  `readAndTakeOnAClosedReaderThrowAlreadyClosed`,
  `aNotEnabledWriterRefusesToWrite` (`ExceptionMappingTest`).

- **BREAKING (Java PSM): the participant factory takes a `ServiceEnvironment`,
  and `createParticipant` returns a new participant per call**
  (DDS-Java-PSM 1.0 §7.3.1, §7.4.1, §7.2.3; DDS 1.2 §7.1.2.2.2.1;
  `0840f9ed436`, `5041698cee3`, `9e7c893dd93`, `b6d007ac00a`).
  `DomainParticipantFactory.getInstance()` without an argument is gone;
  `getInstance(null)` throws `NullPointerException`; the factory's
  `deleteParticipant` is gone, `close()` deletes (§7.2.3). The factory had
  cached one participant per domain and returned it again, also after
  close; it creates a fresh one on every call, and a closed participant
  refuses `createPublisher`, `createSubscriber` and `createTopic`.
  **Migration:** set the system property
  `org.omg.dds.serviceClassName` to `org.zerodds.ServiceEnvironmentImpl`
  (`ServiceEnvironment.IMPLEMENTATION_CLASS_NAME_PROPERTY`) and call
  `DomainParticipantFactory.getInstance(ServiceEnvironment.createInstance(classLoader))`.
  Tests: `QuickstartApiTest`, `DomainParticipantFactoryTest`.

- **BREAKING (Java PSM): the types of `org.omg.dds` are the interfaces and
  abstract classes of the specification** (DDS-Java-PSM 1.0 §7.2.1, §7.3–§7.7;
  `5041698cee3`, `d23eff980f3`, `9267b77a38a`, `a91e0f632bb`, `5eb3cb8ca5b`,
  `0840f9ed436`). `Time`, `Duration`, `InstanceHandle`, the 21 QoS policies
  (immutable, with a `with*` DSL), the 13 communication statuses,
  `Entity` (generic and `Closeable`), `DomainEntity`, `StatusCondition`, the
  fourteen `org.omg.dds.core.event` types, `ReadCondition`,
  `QueryCondition`, `TopicDescription`, `Topic`, `Sample`, `Publisher`,
  `Subscriber`, `DataWriter`, `DataReader` and the participant types were
  final classes or enums of ZeroDDS with other names and accessors; the
  implementations are in `org.zerodds` (`DomainParticipantImpl`,
  `PublisherImpl`, `DataWriterImpl`, …). A listener receives one event
  object that names the entity and carries the status, and is told only
  about the statuses of its mask. `Sample` has the bean properties of
  `SampleInfo` (`getData`, `getSampleState`, …) in place of `data()`,
  `sampleState()`. `read`/`take` have the `Sample.Iterator` form and the
  copy-into-a-list form; code that used a `List` return walks an iterator or
  calls the list flavour. `createDataWriter(Topic, TopicTypeSupport,
  DataWriterQos)` moved to `PublisherImpl` and `SubscriberImpl`. The
  operations of DDS 1.2 that the binding lacked are there, among them
  `findTopic`, `lookupTopicDescription`, `closeContainedEntities`,
  `waitForAcknowledgments`, `waitForHistoricalData`, `getKeyValue`,
  `beginCoherentChanges`, `beginAccess` and `ignore*`. **Migration:**
  `event.getSource()` and `event.getStatus()` in listener callbacks; `TimeUnit`
  in place of `toMillis`.

- **BREAKING (Java PSM wire): a narrow `String` is written as UTF-8**
  (DDS-XTypes 1.3 §7.2.2.2.1.2.4, §7.4.1.1.2; `8950dc6c224`). Reflection
  type support and `DynamicDataTypeSupport` truncated each Java character to
  its least-significant byte (DDS-Java-PSM 1.0 §8.5.1, which predates
  XTypes 1.3); `été` was `e9 74 e9` and is `c3 a9 74 c3 a9`, the form of
  `tests/interop-corpus` and of generated code. Up to U+007F the forms are
  equal. IDL `char` is one octet and refuses a character above U+00FF in
  both. **Migration:** `-Dzerodds.java.narrow-string=truncate` selects the
  earlier form.

- **Java PSM entity behaviour follows DDS 1.2: defaults, matching, states
  and closing** (DDS 1.2 §7.1.2.4.2.7, §7.1.2.5.1, §7.1.3; DDS-Java-PSM 1.0
  §7.2.3; `04d956d2b1d`, `4cef53c6cc0`, `096be70d055`, `c1612b69777`,
  `dadfce7b8f6`). The default RELIABILITY of a reader and a topic is
  BEST_EFFORT with HISTORY KEEP_LAST and depth 1 (`DataReaderQosImpl.defaults`,
  `TopicQosImpl.defaults`); a single default of RELIABLE with depth 10 had
  served every entity. The writer default is RELIABLE. A writer and a reader match
  on the type name and the request-offered QoS rules, and an incompatible
  peer is recorded in `OFFERED_INCOMPATIBLE_QOS` and
  `REQUESTED_INCOMPATIBLE_QOS`; the bus had matched on domain and topic
  name only, so a reader decoded the bytes of a foreign type. `sample_state`
  becomes READ with a read, `view_state` is NEW until the first access, and
  the instance state is the current one for all samples of the instance.
  NOT_ALIVE_NO_WRITERS is reported when no writer remains; closing one of
  two writers reported it. `close()` of a participant, publisher and
  subscriber closes the contained entities; their writers had stayed on the
  bus. Tests: `reliabilityAndHistoryQosDefaults` (`CoreTypesTest`),
  `QosCompatibilityTest`, `SampleStateTest`, `CloseCascadeTest`,
  `closingOneWriterDoesNotMarkNoWritersWhileAnotherWrites`.

- **BREAKING (`zerodds-xml`): QoS numbers take the types the OMG's XSD
  gives them, and `-1` is written `LENGTH_UNLIMITED`** (DDS-XML 1.0
  §7.2.2.1; `7fbca3f5f05`). `max_samples`, `max_instances` and
  `max_samples_per_instance` of `resource_limits` and
  `durability_service` are `positiveInteger_UNLIMITED`: 1 or more, or the
  name `LENGTH_UNLIMITED`. The history `depth`, `history_depth`,
  `initial_samples` and `initial_instances` are `xs:positiveInteger`, and the
  `value` of `ownership_strength` and `transport_priority` is
  `xs:nonNegativeInteger`. The reader took any `long`, so `0`, `-1` and a
  negative priority passed; it refuses them with `XmlError::ValueOutOfRange`.
  `parse_positive_long_unlimited`, which had no caller, reads the limits.
  **Migration:** a document that wrote `-1` for a limit writes
  `LENGTH_UNLIMITED`; the value still reads as `-1` in `ResourceLimitsQosPolicy`.
  Tests: `numbers_outside_the_schemas_types_are_refused` (`spec_items`),
  `t11_length_unlimited_in_resource_limits` (`qos_profile`).

- **BREAKING (`zerodds-xml`): a `register_type` refers to a type defined before
  its domain library, and an application's participant inherits only from
  libraries defined before the application** (DDS-XML 1.0 §7.3.4.4.1,
  §7.3.6.4.2; `a83476cb034`, `5e03ee5e374`). `resolve_participant` searched
  every `<types>` block of the document, so a block after the domain library
  satisfied the reference; the registrations of the referenced domain,
  including those inherited through `base_name`, now resolve in the
  `<types>` blocks that precede the library, and a later block gives
  `XmlError::UnresolvedReference`. `resolve_application` did not check
  the position of a base; a base in a participant library after the application is
  `XmlError::InvalidXml`. `DomainLibrary::type_libraries_before` and
  `ApplicationLibrary::participant_libraries_before` record the count of
  preceding blocks (`None` for a library read on its own); both structures
  have a new public field, so a struct literal outside this workspace adds
  `None`. **Migration:** move the `<types>` block, or the participant library,
  in front of the element that uses it. Tests:
  `register_type_refers_to_a_type_defined_before_the_domain`,
  `application_inherits_only_from_libraries_defined_before_it`.

### Added

- **Coherent and ordered access with Connext, HDDS, zzdds and InterCOM.**
  Measured against the published OMG dds-rtps run of 2026-09-30: of 430 red
  cases of ZeroDDS against the vendors, 48 were cases another product passes
  in ZeroDDS's position; 14 of them coherent and ordered cases. Two new axes
  of `zerodds_rtps::dialect::RtpsBehaviour`: `GroupWireForm::CoherentSetsOnly`
  sends a GROUP-scope publisher's sets as under TOPIC, without the group
  information of DDSI-RTPS 2.5 §8.7.5/§8.7.6, the form HDDS and zzdds send
  and Connext 7.7.0, HDDS 1.4.8 and zzdds 0.3.2 read (setting
  `writer.group_info_on_wire`, default `true`); `EndOfSetForm::Gap` gives a
  peer the end of a writer's coherent set as a GAP, which InterCOM 4.3.1
  takes where it requests the DATA of Table 9.22 again and again.
  `DcpsRuntime::set_vendor_rtps_behaviour` sets a behaviour for every
  participant of a vendor the application names, `user_writer_behaviour`
  is the configured base. `shape_main` uses both for these vendors, writes
  a GROUP-scope coherent or ordered publisher's first sample once its
  writers have matched readers (Connext delivers nothing of a writer whose
  samples start past SN 1 for it; CoreDX fails the same cases against
  Connext in the published run) and writes the iterations of one coherent
  set without a pause (a zzdds reader takes a HEARTBEAT inside a set as its
  end). ZeroDDS -> Connext `Test_CoherentSets_8`, `_12`, `_18`, `_21`,
  `Test_OrderedAccess_8`, -> HDDS and -> zzdds `Test_CoherentSets_12`/`_21`,
  -> InterCOM `Test_CoherentSets_10`/`_19` green on the Linux test host.

- **XRCE: a `<types>` CREATE may reference types the agent already knows**
  (DDS-XRCE 1.0 §7.7.3.3.2): the types of the client, of `type_files:` and
  of the profile files, through the new
  `zerodds_xml::bridge_library_complete_with_known`; a name that is in
  neither is `STATUS_ERR_UNKNOWN_REFERENCE`. Tests:
  `a_types_string_may_reference_types_the_agent_knows`,
  `a_types_string_references_a_type_created_before`.

- **Deletion and lookup on DomainParticipant, Publisher and
  Subscriber** (DDS 1.4 §2.2.2.2.1.2, .4, §2.2.2.4.1.6, .7, .14,
  §2.2.2.5.2.6, .7, .10, .11, .14): `delete_publisher`,
  `delete_subscriber`, `delete_datawriter`, `lookup_datawriter`,
  `delete_datareader`, `lookup_datareader`, `get_datareaders` (returning
  `AnyDataReader`, a reader of any type with `typed::<T>()`),
  `notify_datareaders`, and `delete_contained_entities` on Publisher and
  Subscriber, with the specification's PRECONDITION_NOT_MET cases (an
  endpoint of another factory; a publisher with writers; a subscriber
  with readers; a reader with ReadConditions or QueryConditions).
  `get_datareaders` under PRESENTATION GROUP scope needs `begin_access`
  and, with `ordered_access`, lists a reader once per sample in source
  timestamp order. Tests: `crates/dcps/tests/entity_deletion.rs`, 18.

- **A DataReader creates and deletes its ReadConditions and
  QueryConditions** (DDS 1.4 §2.2.2.5.3): `create_readcondition`,
  `create_querycondition`, `delete_readcondition` and
  `delete_contained_entities`. A condition's trigger reads the reader's
  cache as `read_w_condition` does, the QueryCondition's with its
  expression and parameters; a sample received and not yet in the cache
  counts as NOT_READ with any view and instance state. A deleted
  condition does not trigger. The Rust API had only `ReadCondition::new`
  with a closure the caller had to write. Tests:
  `crates/dcps/tests/reader_conditions.rs`.

- **A RELIABLE writer holds what its reliable readers have not
  acknowledged to a window, 512 KiB by default**
  (`writer.unacked_window_bytes`, `ZERODDS_WRITER_UNACKED_WINDOW`, `0`
  for none). A write past it waits for acknowledgements up to RELIABILITY
  `max_blocking_time`, then returns `TIMEOUT`; half a window asks for a
  HEARTBEAT at once. Cyclone DDS holds its writers to 500 kB. Measured on
  the Linux test host with `zerodds_perf`, RELIABLE, 1 kB, KEEP_ALL, in
  turn with Cyclone's `ddsperf`: 496–542 kS/s with no datagram dropped by
  the kernel and every sample received, `ddsperf` 543–547; without the
  window the same writer reached 480–520 kS/s for the first seconds, then
  the reader's kernel dropped 46 551–61 638 datagrams per cell. With it, a
  RELIABLE write arms its next HEARTBEAT instead of waking the scheduler
  for a pass (the tick thread took 3.0 µs of CPU per sample), the history
  gives up acknowledged changes from the front instead of `split_off`, and
  a reader with a room takes a run of DATA under one budget.

- **A BEST_EFFORT reader takes 93–100 % of a 1 kB stream of 800 000
  samples a second instead of 45–47 %; a RELIABLE stream runs at 271–295
  kS/s instead of 51–149.** Measured on the Linux test host with
  `zerodds_perf`, 1 kB, KEEP_ALL on both ends, in turn with Cyclone's
  `ddsperf`: the BEST_EFFORT reader received 45–47 % of the samples
  written before; after, 99.95–100.00 % in four cells written at 781–803
  kS/s, and 93.07–99.96 % (median 99.7 %) in twelve cells written at
  767–851 kS/s, the low ones where other guests loaded the host;
  `ddsperf` received 97.0–99.8 % in its series, at 839–898 kS/s. RELIABLE, in turn with the build before: 51–149 kS/s
  before with 6 400–28 507 datagrams dropped by the kernel for a full
  receive buffer (`RcvbufErrors`) per cell, 271–295 kS/s after with none
  and every written sample received; before, one cell ended with 90 330
  written samples not yet received. `ddsperf` 573–613. One cell of an
  earlier series still dropped 11 558 datagrams and fell to 114 kS/s;
  the recovery is under Fixed ("A RELIABLE stream recovers from lost
  datagrams at round-trip speed"), the window above keeps the drops off.
  CPU per sample on the subscriber after: taking thread 0.87–0.95 µs,
  receive thread 1.10–1.24 µs. On the receive thread:
  - a DATA's serializedPayload is a range of the received datagram, not a
    copy of its own (`zerodds_rtps::payload::Payload`);
  - the DATA of one writer to one reader in a datagram go to the reader
    under one lock and in one release. The INFO_TS a writer puts in front
    of each DATA ended the run, so every run was one DATA long;
  - a BEST_EFFORT sample behind a gap is handed out at once, not through
    the receive cache;
  - the writer proxy keeps the run of known sequence numbers as one number,
    not one set entry per sequence number;
  - the lists a datagram is decoded and handed over in, and the
    `recvmmsg` header arrays and buffers, stay with the receiving thread;
  - WaitSets are told once per run and only while one waits; the async
    waker is woken once per run.

  On the thread that takes:
  - the reader cache is a `VecDeque`. Evicting the oldest of 100 000
    samples moved the other 99 999, and a KEEP_ALL BEST_EFFORT reader spent
    55 s in one `take`;
  - `take` hands out the `T` admission decoded, where it decoded the bytes
    again;
  - admission notes a sample's instance under one lock of the instance
    tracker instead of seven, and a `take` notes a run of one instance's
    samples once; the reader QoS is read once per `take` instead of twice
    per sample; SAMPLE_LOST is counted once per `take` instead of once per
    evicted sample, each time under the reader's runtime slot, which the
    receive thread holds while it hands the reader samples; and a `take`
    asks for departed writers without that lock;
  - a keyless reader counts its cache only once the cache is as long as
    a limit, where it counted it for every sample.

- **The receive path decodes a user datagram once and hands an in-order
  sample on without the receive cache.** Every user datagram was decoded
  in full for the TypeLookup service before the reader decoded it again;
  a walk over the submessage headers now answers that. A sample that is
  next in order, with nothing waiting before it, no longer goes into the
  reader's receive cache and straight out again (a cache node, a copy of
  the inline QoS, a removal). A receive batch wakes the scheduler only
  when it held a HEARTBEAT, GAP, DATA_FRAG, ACKNACK or NACK_FRAG or reached
  a reader watching a DEADLINE; the reader-progress signal and the
  listener dispatcher are woken only while a thread waits on them —
  `Condvar::notify_*` is a futex call either way. A reader reads an
  instance's state without copying it and builds a key holder only for a
  new instance. Measured on the Linux test host with `zerodds_perf`
  BEST_EFFORT, 1 kB, KEEP_ALL on both ends: the reader received 31–33 % of
  the samples written before (3.98–4.15 million of 12.6–12.9 million) and
  45–47 % after (5.43–5.61 million of 11.8–12.4 million); the kernel
  dropped 686 458 datagrams for a full receive buffer (`RcvbufErrors`)
  in one cell before and 479 916–519 794 after; the receive thread made
  about 14 allocations per received sample before and 5.5 after.

- **A BEST_EFFORT write makes five heap allocations instead of 34.**
  Measured with an allocation counter on the Linux test host,
  `zerodds_perf` BEST_EFFORT, 1 kB, keyed: 27.3 `malloc` and 6.3 `realloc`
  per sample before, 5.1 and 0 after; Cyclone's `ddsperf` makes one of
  each. Written: 444–453 kS/s before, 800–885 after, `ddsperf` 867–949 in
  the same cells; publisher CPU per sample 2.66 µs before, 1.36 after,
  `ddsperf` 1.20. What went:
  - the two metric series of a write (`dds_dcps_samples_written_total`,
    `dds_dcps_sample_size_bytes`) are looked up once per writer, not per
    write with fresh label strings under the registry's lock — nine
    allocations; a reader holds its `dds_dcps_samples_read_total` the
    same way;
  - an encoder writes into the buffer it is handed
    (`zerodds_wire::Writer::appending`), in `ShapeType` and in the
    `DdsType` bridge `zerodds-build` generates, instead of growing a
    writer of its own and copying it over;
  - the key holder is written into a buffer the writer keeps, and the
    instance tracker gets a copy only for a new instance;
  - the RTPS writer's payload pool is refilled from what a VOLATILE writer
    removes right after the write, its target list per reader is built
    when the reader is added, a keyed DATA goes into the message as a
    stack prefix with `[PID_KEY_HASH, PID_SENTINEL]` and the payload
    (the octets `DataSubmessage::write_body` writes, pinned by
    `the_compact_data_prefix_writes_the_octets_write_body_writes`), INFO_TS
    is written without a heap buffer, and a message reserves at most an
    Ethernet datagram — with readers on the same host it reserved the
    64 000-octet loopback MTU per sample;
  - a batch keeps its buffer for the next one instead of releasing it on
    the scheduler thread, which took glibc's lock on the writing thread's
    arena, shares its target list with the datagram, and is no longer
    copied once per target when there is no security gate.

- **The language runtimes' self-tests run in CI.** `tools/runtime-selftests.sh`
  runs each runtime's own test against recorded octets and reports a
  missing toolchain as a failure. The new `runtime-selftests` job runs
  thirteen in every full pipeline (C, C++, Python, Go, Node, TypeScript, Ada,
  Ada 83, D, Elixir, Lua, OCaml, Java), and the weekly `endpoints-<lang>`
  jobs run the other seven with the toolchain each installs (C#, F#, Kotlin,
  Swift, Zig, Julia, Nim). None ran anywhere before; three were broken
  (Ada, Ada 83, F#) and were fixed when the script first ran them.

- **A BEST_EFFORT writer no longer wakes the scheduler per write or per
  batch.** Every write raised a scheduler pass for the HEARTBEAT a reliable
  writer owes; a BEST_EFFORT writer owes none, and the pass locked every
  writer slot against the next write. Now only a write that moved a
  HEARTBEAT, DEADLINE, LIFESPAN or manual-LIVELINESS window wakes it. Under
  LATENCY_BUDGET every opened batch also armed a scheduler deadline of its
  own, one futex wake per thirteen samples; one armed deadline now covers
  every batch due no earlier, and the tick re-arms for the earliest batch
  still pending. The encode buffer starts at the last body's length, and a
  write reads the clock for the instance tracker only when it registers.
  Measured on the Linux test host, `zerodds_perf` BEST_EFFORT 1 kB: 292–319
  kS/s before, 444–453 after; futex calls per sample 0.20 before, 0.044
  after; Cyclone's `ddsperf` in the same cell 846–895 kS/s.

- **A keyed writer no longer hashes the same key on every write.** Since
  `2e9ce2e2f9a` every write of a keyed sample computed its KeyHash, which
  for a key holder that can exceed sixteen octets is an MD5 over it (XTypes
  1.3 §7.6.8). `zerodds_perf` carries its 1 kB payload in `ShapeType`'s
  `@key` string, and its write rate fell from 396.8 to 173.9 kS/s at that
  commit (bisected on the Linux test host). Writer and reader now keep
  their last key holder and its hash and reuse the hash for the same
  octets; `zerodds_wire::md5` pads on the stack instead of copying its
  input into a `Vec`; the holder is moved instead of copied twice, and the
  instance tracker answers under one lock. Measured: 281–320 kS/s written,
  against 151–156 before; Cyclone's `ddsperf` in the same cell 876–932.
  `zerodds_perf` now carries its size in OMG `shape.idl`'s
  `additional_payload_size` sequence with `BLUE` as the key, as `ddsperf`
  keeps its baggage out of its key: 292–319 kS/s written, `ddsperf`
  858–915.

- **The wire capture covers OpenSplice and HDDS.** `tools/wire-capture`
  runs a real DataWriter for both: OpenSplice 6.9 through SACPP over DDSI2
  on the loopback (`opensplice-wire-template.cpp`), HDDS through the
  published runtime 1.1.2 with hddsgen 1.2.0's type, forwarded by an
  adapter that writes no octet of its own (`hdds-wire-template.rs`).
  `wire-goldens.tsv` holds 1605 rows for eleven implementations, 901 of
  them goldens. OpenSplice: 28 goldens, 69 refusals (the in-memory
  probe's), 10 rows whose alignment fill differs from sample to sample.
  HDDS: 51 captured samples, every one XCDR2 octets under encapsulation
  `0x0001` (PLAIN_CDR_LE), because hddsgen marks every struct `IS_FINAL`
  and the runtime takes `0x0001` for `@final`; 55 refusals where the
  generated code does not compile, as in memory. `extract-rtps.py` now
  attributes a sample to its writer by the whole GUID and not the entity
  id: OpenSplice's subscriber publishes its built-in `DCPSParticipant`
  through a writer whose entity id is `00000202`, the same id as the
  publisher's writer of a keyed user topic, and two cases were recorded as
  "SEDP never named the topic". `recheck.sh` gives the same 839 rows for
  the nine earlier implementations before and after. `--all` counts the
  domain offsets of the RTPS implementations and the three ORBs apart: the
  eleventh at a common count would start at domain 220, and HDDS refuses a
  domain id above 232. 27 earlier rows that stood `wire-only` now compare
  against the in-memory rows recorded since (26 `same`, TAO
  `char-and-wchar` `differs`).

- **The OpenDDS column has `fixed` cells.** `wireprobe-opendds` and
  `wireprobe-batch` build a case whose IDL names `fixed<` through OpenDDS's
  FACE mapping (`opendds_idl -Lface`, linked with `libOpenDDS_FACE`), the
  one mapping OpenDDS 3.34 carries `fixed` in; the classic mapping dropped
  the member (`tao_idl -Sa -St`: "fixed data types are not supported", exit
  0), and every `fixed` case stood as refused for a missing member. Of the
  ten `fixed` cases, `fixed-basic` and `fixed-scales` with their
  unannotated twins write the declared `(P + 2) / 2` octets in both
  encoding versions and both byte orders (16 rows, OpenDDS 1148 → 1164 rows
  with octets) and read omniORB's octets back; `Dialect::OpenDds`
  reproduces and reads back all 1164. `fixed-scale-equals-digits` and its
  twin are refused with `CORBA::DATA_CONVERSION` from `Fixed_T<P,P>`'s
  default constructor; `sequence-fixed` and `array-1d-fixed` with their
  twins are refused with the compiler's errors on the C++ the FACE
  generator writes for an anonymous sequence or array of a `fixed` typedef.
  The `-Wreturn-type` warning that follows those errors is classified as a
  cascade in `WARNINGS.md`.

- **`FixedDigitCount::ValueStringDigits`, the digit count ACE's own CDR
  operator writes a `fixed<P,S>` with** (`--fixed-digits
  value-string-digits`). ACE/TAO 2.5.24's `ACE_CDR::Fixed::from_string`
  counts the digits of the string it was parsed from and adds one leading
  zero to an even count: `0.12345` under `fixed<5,5>` is `0012345c`, `0.00`
  under `fixed<5,2>` is `000c` (`unspecified_constructs.md` §3, seven
  measured rows, each a decimal with `S` fraction digits). The count here is
  the integer digits as written plus `S`: the fraction as written would have
  cut `7` under `fixed<5,2>` to its last nibble, `0c`. The Rust writer and
  all 20 language runtimes write and read it, with a test against those
  rows in each runtime that has self-tests; a count past 31 digits is
  refused rather than wrapped in the `u8` it was counted into. No dialect
  selects it: OpenDDS 3.34, which an earlier note took for ACE's writer,
  writes `OpenDDS::FaceTypes::Fixed_T<P,S>`, the declared count — measured
  through its FACE mapping, `0.00` under `fixed<5,2>` as `00000c` and `7` as
  `00700c` — so `Dialect::OpenDds` keeps `Declared`. In the same run
  `Fixed_T<5,5>` threw `CORBA::DATA_CONVERSION` from its default
  constructor, and an anonymous `fixed` member came out as an undefined
  `Sample::fixed` type, under both the FACE and the C++11 mapping.

- **`Dialect::Hdds`, opt-in (`--dialect hdds`, `wire.codec_dialect: hdds`).**
  HDDS's generated serialiser (hddsgen 1.2.0) departs from XTypes 1.3 in
  four ways, each pinned by a recorded row: collection elements packed
  without alignment (`array-1d-struct-final`: `01000000 0200 03000000 …`),
  every aggregate framed as `@final` with no DHEADER and no EMHEADER, a
  four-octet length in front of each element of a sequence of a
  non-`@final` type, and a `wstring` in UTF-8. Four axes carry them
  (`ElementPadding`, `AggregateDelimiter`, `SequenceElementDelimiter`,
  `WstringCodeUnits`), each with the specification as its default; the
  dialect reproduces all 326 recorded HDDS rows in both directions
  (`dialect_completeness.rs`, `dialect_read_completeness.rs`), where the
  best assignment of the existing axes reached 123 of 163 constructs under
  XCDR1 and 115 under XCDR2. The planner and `zerodds-wire-codec` carry the
  axes, and so do the generated Rust codec and all twenty generated codecs
  (Ada, Ada 83, C, C++, C#, D, Elixir, F#, Go, Java, Julia, Kotlin, Lua,
  Nim, Node, OCaml, Python, Swift, TypeScript, Zig): `zerodds-idlc generate
  --dialect hdds` writes them. The generated Rust writes and reads the
  octets HDDS wrote for five corpus cases under PLAIN_CDR and PLAIN_CDR2
  (`tools/idlc/tests/dialect_byte_equality.rs`), and each of the twenty
  runtimes tests each axis against a recorded HDDS file; all twenty
  self-tests passed on the Linux test host. A caller that names no target
  still gets the refusal naming the three axes
  (`lang-rules/tests/hdds_axes_are_refused.rs`).

- **`rmw_zerodds_cpp` answers Rolling's `rmw_get_servers_info_by_service`
  and `rmw_get_clients_info_by_service`** (`ros2 service info --verbose`).
  A server is a reader on the request topic and a writer on the reply
  topic, a client the other way round; each entry pairs a reader with the
  writer of the same node and service type, reader first, as
  `rmw_dds_common`'s `GraphCache` does for `rmw_fastrtps` and
  `rmw_cyclonedds`. `no_mangle` is refused, as there. On Rolling the
  package loaded with `failed to resolve symbol` for both. A topic's
  endpoint list that could not store a row returned the others with
  `RMW_RET_OK`; it now fails with `RMW_RET_BAD_ALLOC`. The four
  `ros-rmw-deb` jobs (Humble, Jazzy, Kilted, Rolling) build the package,
  load it and exchange 20 of 20 messages through it in pipeline 7166; in
  the nightly before, Kilted and Rolling did not build.

- **`rmw_zerodds_cpp` announces type hashes (REP 2011) and reads the
  peers'.** Every publisher, subscription, client and service puts
  `typehash=RIHS01_<hex>;` into the USER_DATA of its DDS endpoints, from the
  type support's `get_type_hash_func`, as `rmw_dds_common` does for
  `rmw_fastrtps` and `rmw_cyclonedds`; a client's request writer carries it
  beside `clientid=`. The topic and service endpoint info parses it back, so
  `ros2 topic info -v` and `ros2 service info -v` no longer show
  `Type hash: INVALID`. Underneath, `zerodds_writer_create_qos_user_data` and
  `zerodds_reader_create_qos_user_data` in the C API set an endpoint's
  USER_DATA, and `ZeroDdsEndpointInfo` returns the one a peer announced. Humble
  has no type hashes and builds without them. The `ros-rmw-deb` job checks it
  with `packaging/linux/deb/rmw-type-hash-check.py` against the package
  itself and both ways against `rmw_fastrtps_cpp` (Jazzy, Kilted, Rolling),
  and Rolling's service endpoint info with `rmw-service-info-check.py`; both
  passed on the CI runner in the distro images.

- **`wireprobe-cpp-matrix`, the C++ column over the whole matrix.** One
  binary per case, plan and encoding answers both byte orders and all
  four emit forms. Against the Rust column in
  `crates/wire-probe/tests/reference_columns.rs`: 176,400 slots, 0
  disagreements — 101,000 with the same octets, 49,900 read back as the
  sample, 60 read back as the Rust column read them, 25,440 refused where
  the Rust column refused (Linux test host, `eba97aa9ea2`).
- **`wireprobe-java-matrix`, the Java column over the whole matrix.**
  176,400 slots, 0 disagreements against the Rust column: 100,920 with
  the same octets, 49,860 read back as the sample, 60 read back as the
  Rust column read them, 25,140 refused where the Rust column refused,
  and 420 refused in `resolve-module-named-as-type`, which has no Java
  form (JLS 8.1: a nested class may not share the simple name of an
  enclosing one) and is named as such in the test (Linux test host,
  `c08eeb989a6`). On the way the generated PL_CDR1 per-sample `Pid`
  handle became a declaration, since `runtime/java`'s constructor is
  package-private and javac refused 21 cells under `rti`.

- **An RTI reader keeps one instance for a key that RTI and ZeroDDS both
  write under XCDR1.** `tools/keyhash-probe/rti-live/run.sh`: the key
  holder `@key short a; @key long long b;` puts `b` at 4 under PLAIN_CDR2,
  which XTypes 1.3 §7.6.8 prescribes for the KeyHash, and at 8 under
  XCDR1. RTI Connext 7.7.0's reader put 20 samples of its own writer and
  15 of ZeroDDS's in one instance, whose handle is the PLAIN_CDR2 KeyHash
  `00010000 00000000 00000002 00000000`; ZeroDDS's reader put 16 and 18 in
  one instance.
- **Foreign TypeObjects read against the foreign data.**
  `tools/foreign-typeobject-probe` takes the `TypeInformation` a writer
  announced, fetches the complete `TypeObject` over TypeLookup (`getTypes`,
  `getTypeDependencies`), builds a `DynamicType` from it and decodes the
  writer's samples. Over the 102 publisher variants of the OMG `dds-xtypes`
  v2 suite, XCDR2: CoreDX 100, Cyclone 100, RTI 93, OpenDDS 91 of 100 equal
  to the suite's data; every remaining variant is missing type information,
  a PL_CDR1 framing, OpenDDS's `long double`, or a sample that did not
  arrive — none a type object that described its data otherwise. Fast DDS
  3.6.1, which the suite has no `test_main` for, publishes through
  `fastdds_pub.cpp` with its own IDL parser and JSON reader: 57 of 57
  published variants equal under XCDR2 and under XCDR1; its parser or
  reader refused the other 43 before anything reached the wire.
- **`pkcs11:` URIs for the DDS-Security identity** (DDS-Security 1.2
  §9.3.1 Table 44, RFC 7512), behind the `pkcs11` feature of
  `zerodds-security-runtime`. The CA and identity certificates are read
  from the token, and the private key stays on it: the handshake signs
  through `IdentitySigner`, which for a token key calls `C_Sign`.
  Measured against SoftHSM 2.6.1: the token key signs a handshake-shaped
  message that the certificate read from the token verifies
  (`tools/pkcs11/softhsm-fixture.sh`, `tests/pkcs11_softhsm.rs`). A full
  two-participant handshake with a token identity has not been run.
- **Coverage page `idl-4.2` is back**, 189 items, each `done` quoting the
  assertion that holds it; every published coverage page has its source
  again.
- **The website's generated matrix covers the 420-case corpus**, 419
  rendered: `resolve-module-named-as-type` is refused by the front end
  (OMG IDL 4.2 §7.5.2). It listed 376.
- **Coverage pages `dds-java-psm-1.0` and `idl4-csharp-1.0` are back**,
  each `done` item quoting the assertion that holds it.
- **Every tracked `Cargo.toml` is named by the workspace's `members` or
  `exclude`;** `ci/test_dependency_graph.py` holds the list complete.
- **The full three-column tier reads its matrix back** and fails on a
  recorded disagreement, and `interop-results` reads the warning tags of
  rustc (`#[warn(...)]`) and the C# compiler (`CSnnnn`).
- **`ros-<distro>-rmw-zerodds-cpp`, the RMW implementation as a Debian
  package** (`zerodds-ros2-bridge-1.0` §11: "Pro ROS-Distro ein .deb-Package:
  ros-humble-rmw-zerodds-cpp, ros-iron-rmw-zerodds-cpp, etc.").
  `packaging/linux/deb/build-rmw-deb.sh --distro <humble|iron|jazzy|rolling>`
  builds it from the ament project `crates/rmw-zerodds-shim/ament` and
  installs it into the distro's own ROS prefix `/opt/ros/<distro>`:
  `librmw_zerodds_cpp.so`, the two libraries it resolves through
  `RPATH=$ORIGIN`, the REP-2007/REP-2008 headers, the ament index entries
  and `package.xml` — the layout the RMW packages on packages.ros.org have.
  The file list comes from `cmake --install` alone, no second hand-kept copy
  list next to it, and a staging tree without the library or an index entry
  is an error rather than a `.deb` that installs an RMW rcl cannot load.
  There are no maintainer scripts: a library, not a daemon.
  `ci/full.yml::ros-rmw-deb` (weekly) builds the package inside
  `ros:jazzy-ros-base-noble`, checks the .deb's own file list for the library
  and the resource index entry and installs it back into the ROS prefix;
  `packaging/docker/ros2-shim/Dockerfile` dpkg-installs that package instead
  of keeping a second copy of the install tree under `/opt/zerodds`.
  Checked without ROS 2 by
  `crates/rmw-zerodds-shim/tests/ros2_deb_package.rs`; building the package
  and the image needs the Linux host and is not measured here.
- **`DomainParticipant::delete_topic`** (DDS 1.4 §2.2.2.2.1.6): refused
  with `PreconditionNotMet` while a DataWriter, DataReader,
  ContentFilteredTopic or MultiTopic uses the topic or when another
  participant owns it; a deleted topic is disposed on the SEDP topics
  writer. `zerodds_dp_delete_topic` applies the same precondition.
- **The DDS:Logging:DDS_LogTopic builtin logging plugin** (DDS-Security 1.2
  §10.6): security log events are published on `DDS:Security:LogTopicV2`
  (`BuiltinLoggingTypeV2`), optionally also on the legacy
  `DDS:Security:LogTopic`; the permissions plugin applies the clause's
  topic rule to them.
- **The C++ PSM's `get_discovered_topics` and
  `get_discovered_topic_data`.**

- **`DomainParticipant::delete_topic`** (DDS 1.4 §2.2.2.2.1.6). The Rust API
  had no way to delete one topic: a topic was disposed only by
  `delete_contained_entities`. The new operation refuses with
  `PreconditionNotMet` while a DataWriter, DataReader, ContentFilteredTopic
  or MultiTopic uses the topic, and with the same code when it is called on a
  `DomainParticipant` that did not create it — both sentences of the clause.
  It then removes the topic from the participant's registry and disposes it on
  the SEDP topics writer (DDSI-RTPS 2.5 Table 8.84), and only when the
  deletion is legal. The precondition is a count of *live* users, kept per
  topic name: every endpoint and topic description registers itself at
  creation and unregisters on `Drop`, so a deleted writer stops holding its
  topic. `lookup_topicdescription` (§2.2.2.2.1.12) and `contains_entity`
  (§2.2.2.2.1.10) stop seeing a deleted topic, and a second `delete_topic` on
  another handle of the same topic — the handles share one entity, §2.2.2.2.1.10
  — reports `AlreadyDeleted` (DDS 1.4 §2.2.2.1.1) rather than succeeding
  twice. `delete_topic_by_name` is the untyped form the C FFI needs, and
  `topic_users` reads the counts without attempting the delete.

  **Migration:** `zerodds_dp_delete_topic` now applies the same
  precondition and returns `ZERODDS_PRECONDITION_NOT_MET` while a DataWriter,
  DataReader or ContentFilteredTopic of that participant still uses the topic;
  it also reaches the Rust participant so the topic is disposed on the SEDP
  topics writer. A caller that destroys a topic before its endpoints now sees
  the refusal instead of a freed handle. The participant also tracks its
  ContentFilteredTopics, so `zerodds_dp_delete_contentfilteredtopic` takes
  theirs out of that count and `delete_contained_entities` frees them.

- **The SEDP topics writer and reader** (DDSI-RTPS 2.5 §8.5.4.2,
  `ENTITYID_SEDP_BUILTIN_TOPICS_ANNOUNCER`/`DETECTOR`), announced in
  `PID_BUILTIN_ENDPOINT_SET`. A created topic is announced (at its enable),
  announced again on a QoS change and disposed by `delete_topic` or
  `delete_contained_entities`. A peer's announcement fills `DCPSTopic` with
  every member DDS 1.4 §2.2.5 lists — `TopicBuiltinTopicData` in Rust, the C
  API (`zerodds_topic_builtin_topic_data_free` releases it) and C++ carry
  them all; HISTORY, RESOURCE_LIMITS and TRANSPORT_PRIORITY were missing
  before, because no endpoint announcement holds them. The key is
  `PID_ENDPOINT_GUID` (Table 9.19). Measured against Cyclone DDS 11.0.1 with
  `Discovery/EnableTopicDiscoveryEndpoints`: Cyclone's topics reach
  `DCPSTopic` with every member. The other direction does not: Cyclone keys
  topic samples on its own vendor parameter `0x801b` and refuses ours
  ("deserialization failed", `serdata_plist_fix`). A topic sample that does
  not decode is counted (`DcpsRuntime::refused_topic_announcements`) and no
  longer costs the endpoint announcements in the same datagram.

  **Migration:** `TopicBuiltinTopicData::durability` and `::reliability`
  are the full policies, not their kinds (`.durability.kind`). The C struct
  `ZeroDdsTopicBuiltinTopicData` lost `durability_kind`/`reliability_kind`
  and is released with `zerodds_topic_builtin_topic_data_free`.

- **A ROS 2 dialect for the front end** (`zerodds-idlc --ros2`,
  `Dialect::ros2`): it admits ROS 2's own member form, `Pose pose;`, which
  OMG IDL 4.2 §7.2.3.1 refuses because the member name and the type name
  differ only in case. Only that collision within one declaration is
  admitted; every other one stays an error. `crates/spatial-ros2` reads its
  ROS message IDL under it.

- **A C DDS TypeSupport per topic type** (`9575bf2b4d8`).
  `zerodds-idlc generate --lang c` writes `<stem>_typesupport.h` beside
  the codec header: one `zerodds_typesupport_t` with the type name,
  extensibility, keyedness, the EquivalenceHash of the CompleteTypeObject,
  and `encode`, `decode`, `decode_repr`, `key_hash` and `sample_free` for
  `zerodds_writer_write_typed` and `zerodds_reader_take_typed`. It writes
  XCDR2 and reads XCDR1 and XCDR2 in either byte order; a decoded sample
  owns its strings, sequence buffers and indirections, and `sample_free`
  releases them. Include the companion instead of the codec header.

- **The C preprocessor of ISO/IEC 14882:2003 §16**, which IDL 4.2 §7.3
  adopts (`9303a2a33cf`): function-like macros, `#` and `##`, the rescan
  with hide sets, `#if` over a full constant expression, `__LINE__`,
  `__FILE__`, `#line`, backslash continuation. New code `IDL0022`.

- **IDL 4.2 grammar** (`811b31a6685`): adjacent string literals
  (§7.2.6.3), a constructed type defined inside a `typedef` (rule 64),
  and `typeid`/`typeprefix`/`import` in interface and valuetype bodies
  (rule 112).

- **`expectsInlineQos` is read and answered** (`493eb7e3b5e`).
  `PID_EXPECTS_INLINE_QOS` (0x0043) in SEDP and SPDP; a reader that
  expects in-line QoS gets the topic name and the writer's Table 8.85
  policies in every DATA (DDSI-RTPS 2.5 §8.4.9.2.4).

- **Floating-point constant expressions** (`46fa40c9b8c`). IDL 4.2
  §7.4.1.4.2: evaluated in `double`; `long double` arithmetic, mixed
  integer operands and operators other than `+ - * /` are refused by
  name.

- **`nackResponseDelay` and `nackSuppressionDuration` are settable**
  (`35a2dcf9608`). DDSI-RTPS 2.5 §8.4.7.1, per writer
  (`ReliableWriter::set_nack_response_delay`,
  `set_nack_suppression_duration`) and for every user writer through
  `writer.nack_response_delay_ms` / `writer.nack_suppression_duration_ms`.
  Defaults stay 0 and 0.

- **`Subscriber::copy_from_topic_qos`** (`591e3e38505`), the reader half
  of `Publisher::copy_from_topic_qos`.

- **`AmqpClient::send_to_accepted`** (`e04ef1d2646`): returns once the
  broker settled the delivery as `accepted` (AMQP 1.0 §3.4.2).

- **A C++ header reads both XCDR versions** (`eae15a59d7f`): the other
  version's decoders in a nested namespace; `topic_type_support<T>::decode`
  threw for the version `--encoding` did not name.

- **The C++, Java, C# and TypeScript wireprobe columns write a KeyHash**
  (`d9c8eddc559`).

- **Gates**: the C column compiles the whole corpus
  (`d06d88bf0a2`, job `idl-c-corpus`); every coverage citation must
  resolve (`3dcc6cb9540`, job `coverage-evidence`); every `no_std` claim
  is built (`e57af154bcd`); `interop-results --verify` compares every
  file `--regenerate` writes (`12c41058497`).

- **`@verbatim` in every column** (`a7c29ac5be5`). OMG IDL 4.2 §8.3.5.1:
  the C, C++, C# and Java columns wove the text; the other seventeen
  dropped it. All twenty-one place the six placements now, with
  `BEGIN_DECLARATION`/`END_DECLARATION` inside the declaration's body
  where the language has one (Lua and Node, whose structs are literals,
  take them adjacent). `generate::source` moves `END_FILE` past the codec,
  where it used to stand between the declarations and the codec in every
  column. `crates/lang-rules/tests/verbatim_every_column.rs`.

- **`dds.sec.auth.password` opens an encrypted private key**
  (`e29a7520cb7`). It was refused. PKCS#8 `ENCRYPTED PRIVATE KEY` opens
  with it as the passphrase; the OpenSSL form (`Proc-Type: 4,ENCRYPTED`,
  AES-CBC) with it first as the base64 AES-128 key DDS-Security 1.2
  §10.3.1 Table 50 names and then as the OpenSSL passphrase Cyclone DDS
  and Fast DDS read it as.

- **`data:` URIs in the `dds.sec.*` properties** (`f44e6061f25`,
  `679ed2ee75c`). Table 50 allows them by RFC 2397; they were refused.
  `data:,<content>` is read as Cyclone DDS reads it, the `;base64` and
  percent-encoded forms decode. `pkcs11:` is still refused by name.

- **The Nim endpoint's decoupled send path is a lock-free ring**
  (`631dfc08708`). `spsc_ring.nim` replaces the stdlib `Channel`;
  `spsc_ring_test.nim` runs in `endpoints-gate`, and ThreadSanitizer
  reports nothing on it.

- **Configurable minimal-`TypeObject` vendor camp (XTypes 1.3 7.3.4.5).**
  The minimal `EquivalenceHash` splits into two vendor camps: RTI
  Connext/CoreDX append one octet inside each aggregated member's
  `DHEADER`, Cyclone/Fast DDS/HDDS do not. It is now a serialization axis
  (`Writer::with_minimal_member_trailing_octet`, `to_bytes_le_with`,
  `hash::*_with`, `from_ast::*_with`, carried through `to_minimal` on the
  `TypeRegistry`), mapped per vendor by
  `Dialect::minimal_member_trailing_octet` and selected on a participant
  with `DomainParticipant::set_minimal_type_object_camp`. Default is the
  Cyclone camp (unchanged); with the axis on, the tree reproduces RTI's
  minimal hash octet-for-octet, recursively through nested members.
  projector #10338 C2.

- **A new IDL and wire stack.** `zerodds-ast-core` and `zerodds-ast` (the
  source-neutral node space), `zerodds-ast-layout` (XCDR1/XCDR2 member plans
  and the `Dialect` type), `zerodds-idl-cst` / `-parse` / `-lower` (a
  lossless CST, a recursive-descent parser with error recovery, and the
  lowering into the AST), `zerodds-wire` and `zerodds-wire-codec` (the runtime
  a generated codec calls, and the plan executor over it), `zerodds-lang-cst`
  / `-render` / `-rules` / `-python` (target-language CSTs, a renderer that
  decides nothing, and the rules that map the AST onto them),
  `zerodds-idl-compose` and `zerodds-xml-compose` (one call from source to
  registered types, for IDL and for DDS-XML).

- **`zerodds-build`** (`fe13dbca516`) — the `build.rs` path, in the shape a
  Rust caller expects: one module per `.idl`, with `#include` dependency
  tracking so Cargo re-runs when a header changes.

- **`zerodds-config`** (`c2238816875`) — layered configuration with a
  traceable origin: a typed base file, drop-in directories read in order and
  sorted by name inside each, nested `include:` with cycle detection, `+key`
  to append where `key` replaces, and `origin_of` to answer where a value came
  from. It replaces three copies of the same YAML-subset parser in the CoAP,
  MQTT and WebSocket bridges. `RuntimeConfig` reads files underneath the
  environment since `4bb89b627b9`, instead of 23 `ZERODDS_*` variables inline
  in `default()`.

- **`zerodds-proto`** (`6b86783e613` and predecessors) — Protobuf type reuse:
  a `FileDescriptorSet` becomes an XTypes `DynamicType`, so a `.proto` data
  model rides the DDS-native XCDR wire. `no_std` + `alloc`, covering
  `map<K,V>`, repeated message and enum, and `oneof` as a union.

- **`zerodds-float128`** (`a3dc668fff5`) — IEEE-754 binary128 in software, the
  value type behind the sixteen octets CDR gives a `long double`.

- **Native endpoint SDKs in twenty languages** and XRCE endpoint clients
  beside them — Go, Zig, Kotlin, Node, Elixir, OCaml, Julia, F#, Nim, D, Lua,
  Swift, Ada and Ada 83 among them — plus `zerodds-endpoint-rust`
  (`2276f8f5a71`) and the live cross-language ping-pong that exercises them
  (`f619eded8f0`).

- **Dialects as a mechanism** (`fa2ed8b0a9c`): one flag picks a whole
  implementation's answers, over ten axes — map entry order, union label
  matching, enum holder width, fixed digit count, RTI's member-id counter
  after `@hashid`, OpenDDS's map and PID behaviour, and more. Each axis was
  derived from recorded octets, not from plausibility.

- **Coherent sets** (`640808cf1ea`, `05ab9f969dd`) — `begin_coherent_changes`
  and `end_coherent_changes` on the Publisher, `PID_COHERENT_SET` on every
  DATA of the set, and a reader that holds an open set back.

- **`PID_TYPE_INFORMATION` is announced** (`4427eeeb777`, #42). Before this a
  ZeroDDS endpoint wrote its type identity only into its own vendor PID,
  which no other vendor reads.

- **`idlc lint` and `idlc format`** — four rules (`topic-missing-key`,
  `unbounded-collection`, `unbounded-key`, `unused-typedef`), each reporting
  the declaration's own span.

- **Four OMG reference clients**, built and validated locally: dds-rtps
  (`743798b03cc`), dds-security (`892536e1b10`) and dds-xtypes in both suite
  versions (`a33f13ef853`, `f2685b2a07b`).

- **A participant that shuts down announces its departure** (`a0f5b69b9ad`),
  the key-only SPDP DATA of DDSI-RTPS 2.5 §8.5.3.3. A peer dropped a
  ZeroDDS participant only when its lease ran out (100 s by default).

- **DataReaders on a `ContentFilteredTopic`, with the filter announced in
  SEDP** (`28cded5af6b`).

- **`zerodds-idlc dlrl`**, DDS 1.2 §8 object and home classes (`eaea9467ab3`);
  **`generate --dialect`** and every wire-axis flag (`3af36dd60ec`).

- **`threads.*` real-time scheduling** through `zerodds-rt-linux` behind the
  `rt` feature (`f46eb132c85`), and a pluggable time source for
  `SOURCE_TIMESTAMP` and `DESTINATION_ORDER` (`c7ed10e56cf`).

- **`DurabilityServiceQosPolicy` travels in SEDP** (`012ec81b230`,
  `d0b3271b581`).

- **DDS-RPC 1.0: the Enhanced Service Mapping, in `zerodds-rpc` and in the
  generated Rust, C++ and Java bindings** (§7.5.1.2, §7.8.2; `0edbbcf1132`,
  `e305669e2c4`, `41b3b02f7a2`, `45ead22cc2b`, `2ea77f7dad8`).
  `codegen::build_enhanced_service` maps an interface to one `@Choice
  @Autoid` `Request` and one `Reply` structure over all operations with a
  `remoteEx` member, an `In`, `Out` and `Result` structure per operation,
  flat inheritance (§7.5.1.2.6) and `@Mutable` (§7.5.1.2.1.4);
  `RpcError::MemberIdCollision` reports an `@Autoid` hash collision. An
  operation without parameters carries the `dummy` member of §7.5.1.1.4
  rule 3c; `EnhancedOptions::empty_operations` selects the `@Empty`
  reading. `Requester` and `Replier` take
  `RpcEndpointOptions { mapping: RpcMapping::Enhanced }`: the sample is the
  `Request`/`Reply` structure alone, the request is identified by the
  writer GUID and sequence number of its DATA, the reply carries
  `PID_RELATED_SAMPLE_IDENTITY` and is correlated by it, and a remote
  exception is the `remoteEx` member. The C++ and Java bindings have a
  PL_CDR2 codec and the function-call classes for it. Tests:
  `an_enhanced_call_is_answered_through_the_related_sample_identity`,
  `an_enhanced_remote_exception_is_the_remote_ex_member`,
  `an_enhanced_request_has_no_header`.

- **`zerodds-idlc generate --rpc-mapping basic|enhanced|enhanced-empty`**
  (DDS-RPC 1.0 §7.2.4, §7.5.1; `c17fbe91ffe`). The option selects the
  service mapping an `interface` is written for. The specification names
  no default; `basic` needs no extension of DDS and is used when the
  option is absent. `enhanced-empty` writes an operation without
  parameters as an `@Empty` structure (§7.5.1.2.1.3). The DDS-RPC
  annotations `@DDSRequestTopic`, `@DDSReplyTopic`, `@RPCRequestType`,
  `@RPCReplyType`, `@Qos`, `@Choice`, `@Autoid`, `@Empty` and `@Mutable`
  are predefined, so a file uses them without declaring them
  (`6c7f585a36e`). Test:
  `the_rpc_mapping_selects_what_an_interface_is_written_as`.

- **DDS-RPC 1.0 discovery extension and topic aliases** (§7.4.3, §7.6.2.1,
  §7.6.2.2; `211d416cdda`, `bdf9ab1e6ca`, `17a3aef7436`, `5a472acf053`,
  `8385434c232`). Endpoints announce `PID_SERVICE_INSTANCE_NAME` (0x0080),
  `PID_RELATED_ENTITY_GUID` (0x0081) and `PID_TOPIC_ALIASES` (0x0082) and
  read them from matched peers: `DataWriter::set_rpc_discovery`,
  `DataReader::set_rpc_discovery`, `matched_rpc_readers`,
  `matched_rpc_writers` in Rust; `zerodds_writer_set_rpc_discovery`,
  `zerodds_reader_set_rpc_discovery`, `zerodds_writer_matched_rpc_readers`,
  `zerodds_reader_matched_rpc_writers` in C;
  `zerodds_rpc_service_matching_complete` (Figure 7.4) and
  `zerodds_rpc_client_matching_complete` (Figure 7.3) run the matching
  algorithms. A reader and a writer on different topics match when the topic
  of one is among the announced aliases of the other
  (`sedp::topics_correspond`). The Enhanced client sends no request before
  it has discovered both service endpoints, and the service holds the
  requests of a client it has not discovered completely;
  `ServiceMatching`, `ClientMatching` and
  `RpcEndpointOptions::accept_unannounced` select the other readings. The
  C++ and Java runtimes do the same where the binding offers the extension.
  Tests: `the_extension_is_announced_read_and_decides_the_matching`,
  `an_enhanced_request_of_an_undiscovered_client_is_held`.

- **Related sample identity on write and take** (DDS-RPC 1.0 §7.8.2;
  `8385434c232`, `5a472acf053`, `771f1284680`). `DataWriter::write_related`
  and `zerodds_writer_write_related` write a sample with
  `PID_RELATED_SAMPLE_IDENTITY` in its inline QoS; `DataReader::take_with_wire`
  and `zerodds_reader_take_wire` return the writer GUID, the RTPS sequence
  number and the related identity of each sample's DATA;
  `DataWriter::next_sequence_number` names the sequence number of the next
  sample; `DomainParticipant::create_topic_with_type_name` announces a topic
  under a type name of the caller's choice; `DdsType::encode_continuing` and
  `decode_continuing` encode a value that continues a sample at an offset.
  On the DDS Java PSM binding, `DataWriterImpl.writeIdentified(data, related)`
  returns the identity a sample was sent under, and
  `SerializedSample.identity()`/`relatedIdentity()` give both to the reader.
  Tests: `crates/zerodds-c-api/tests/related_sample_identity.rs`,
  `the_zerodds_binding_sends_and_reads_the_related_sample_identity`.

- **DDS-RPC 1.0: listeners run when the sample arrives, and the three request
  processing ways** (§7.9.2.2, §7.9.3; `cd07b2221f0`, `c5af5c7c138`,
  `05c799d7e04`). `Replier::activate`, `activate_async` and
  `Requester::activate` call the synchronous listener, the asynchronous
  listener or the reply delivery as the request or reply arrives, and
  `deactivate_listener` returns to pumping; `close` deletes the DataReader
  and DataWriter (Java: `deleteWriter`/`deleteReader` on the participant
  seam). The `Replier` offers the synchronous `ReplierHandler`/`tick`, the
  asynchronous `AsyncReplierHandler`/`dispatch_async` and polling through
  `receive_requests`, `send_reply` and `send_exception`; the last two hand
  the `RequestIdentity` to the application. In C++, a listener ran only
  inside `dispatch_requests()` or `dispatch_replies()` and a future was
  fulfilled only by a later read; both run on arrival now. The C API has
  `zerodds_reader_set_arrival_callback`, which calls a function on the
  receive thread after each run of samples and leaves the samples in the
  reader (unlike `zerodds_reader_set_data_callback`, whose callback may not
  call ZeroDDS), and `zerodds_writer_set_data_representation` (`0` XCDR1,
  `2` XCDR2). The Java runtime has `ListenerDelivery.ON_ARRIVAL`;
  `ON_PUMP` is the named setting for a reader that cannot notify. Tests:
  `a_signal_follows_a_run_of_samples_and_the_samples_stay_in_the_reader`,
  `the_zerodds_reader_calls_its_callback_on_arrival_and_not_after_removal`.

- **DDS-RPC 1.0 `@Qos` profiles and run-time QoS changes** (§7.10.1,
  §7.10.2; `152906e062f`, `5e31aafecaa`, `e0eb1bf9c60`, `7253f822258`,
  `771f1284680`). `RpcQos::from_qos_url` resolves
  `[file://]path[#library]` (`file` is the only protocol);
  `RpcQos::from_service_profiles(request_url, reply_url)` resolves
  `@Qos(RequestProfile, ReplyProfile)`, and the reply endpoints are built
  from the reply profile when one is named. The generated Rust binding
  reads `@Qos` and has `new_with_declared_qos` and `serve_with_declared_qos`;
  the C++ params have `request_profile()`/`reply_profile()` and
  `DomainParticipant::load_qos_profile`; the Java runtime has `RpcQos` and
  `setQos`. A profile that does not resolve is an error, not the default.
  `set_qos` on `Requester`, `Replier`, `ClientEndpoint` and `ServiceEndpoint`
  changes the mutable policies of the live endpoints, and an immutable or
  inconsistent policy is `RpcError::Dcps` (C++: `ImmutablePolicyError`). The
  C API has `zerodds_endpoint_qos_from_profile_url`. Tests:
  `a_profile_url_resolves_the_named_library_over_the_rpc_defaults`,
  `the_zerodds_binding_carries_the_rpc_qos_to_the_c_api`.

- **DDS-RPC 1.0: a service defined by a pair of types** (§7.3.1.4, §7.4.2.2;
  `1e28b13546c`, `d9446301d9b`, `f641beefbe7`, `217bc385a33`, `80894d01a97`,
  `35156b3406a`). `type_pair::lower_type_pairs` reads two struct types marked
  `@RPCRequestType` and `@RPCReplyType`: a `header` member of
  `dds::rpc::RequestHeader` and `dds::rpc::ReplyHeader` in both types
  (Basic) or in neither (Enhanced), topic names from `@DDSRequestTopic` and
  `@DDSReplyTopic`, and the service name from `@DDSService` on either type.
  `header_pair::{RequestWithHeader, ReplyWithHeader}`,
  `Requester::with_pair` and `Replier::with_pair` run it; the generated Rust
  binding (`emit::type_pair_rust`), C++ (`dds_type_traits` and
  `<Request>Support`) and Java (`<Request>Support` in `ZdServices`) write the
  traits, type names and params. The common types of §7.5.1.1.1 are the
  runtime's, so idlc writes no declaration, codec or `topic_type_support`
  for them. Tests: `a_pair_of_types_with_headers_is_called_and_answered`,
  `a_marked_pair_with_headers_is_a_basic_service`.

- **DDS-RPC 1.0: generated clients and services in C++ and Java, and the
  Rust XCDR1 forms** (§7.2.2.3, §7.9.1, §7.11.1.1.2; `ec3707125a9`,
  `c512ee36551`, `cdb7355e374`, `771f1284680`). In C++, `${I}Client` and
  `${I}Service` pack and unpack the `Call`, `Return` and `Result` unions,
  throw a declared exception or the exception of a remote exception code,
  and return a future from `${op}_async`; `${I}Service` derives from
  `dds::rpc::Service`, so a `Server` takes it, and a derived interface holds
  the client and service of each base on the base's topics (§7.5.1.1.8).
  The Java binding runs over the DDS Java PSM through
  `org.omg.dds.rpc.zerodds.ZeroDdsParticipant`. The generated Rust binding
  writes `encode_xcdr1` and `decode_xcdr1` for every topic type, exception
  and declared type they reach, so a nested `@appendable` member has no
  DHEADER and a nested `@mutable` member is a parameter list under classic
  CDR (XTypes 1.3 §7.4.1); a type that reaches one without an XCDR1 form
  keeps the refusing defaults of the trait. Tests:
  `the_generated_function_call_client_calls_the_generated_service`,
  `crates/rpc-rust-e2e/tests/xcdr1_nested.rs`.

- **`zerodds-c-api`: the RPC calls are behind the `rpc` feature, which is in
  the default set** (`a0d1af7efd7`, `50c8e93c2c5`, `5001d179667`). The
  discovery calls and the profile-URL loader need it; `set_qos` does not. A
  build with `--no-default-features --features std` does not link
  `zerodds-rpc`; `zerodds-xml` is linked either way. `zerodds.h` lists the symbols either
  way, because cbindgen does not evaluate features. The two peer-list calls
  report `OutOfResources` past their capacity, and
  `ZeroDdsRpcPeer.name_truncated` is set when an announced instance name did
  not fit its 257-octet buffer; a truncated name is never compared. Tests:
  `writer_matched_rpc_readers_bounds`, `reader_matched_rpc_writers_bounds`.

- **`zerodds-idlc generate --lang c++ --cpp-mapping native|psm|classic`**
  (DDS-PSM-Cxx 1.0 §8.1; `1db807cbf0f`, `13777502ceb`, `f5fde275918`).
  `psm` is the default; `native` is the mapping that existed; `classic` is
  the OMG IDL to C++ 1.3 mapping in C++03, over the native codec (test:
  `tools/idlc/tests/cpp_classic.rs`). `psm` writes a structure as a class with the
  accessors of §7.4.6, an all-members constructor, `swap` and `==`; a union
  as a class with `_d()` and one accessor per case; `wchar` as `wchar_t`,
  `wstring` as `std::wstring`, `map` as `std::map`, an array as
  `dds::core::array` and `@optional` as `dds::core::optional`. The wire
  codec, the TypeObject and the endpoint gates are the native ones: the
  native types move into the namespace `zd_native`, and
  `zerodds::psm::Conv<P>` (`zerodds/psm/convert.hpp`) converts between a PSM
  class and its native type. A PSM sample costs one conversion on `write`
  and one on `take`. `long double` converts through IEEE binary128 and
  rounds to the width of the platform's `long double`. Exceptions, value
  types and constants stay native, and the spellings `@Optional` and
  `@Shared` are not recognised, because IDL 4.2 §8.2 makes annotation names
  case-sensitive. Under `native`, generated structures have a member
  `swap(T&)` and an `inline swap(T&, T&)` in the type's namespace
  (DDS-PSM-Cxx 1.0 §7.12; `fcc81cc5e24`); a structure with a member spelled
  `swap` gets neither. Test:
  `a_psm_mapped_type_round_trips_through_the_dds_psm_writer_and_reader`
  (`generated_psm_roundtrip.cpp` from `tests/generated/psm_probe.idl`).

- **`dds::core::QosProvider` and `zerodds_qosprovider_*`** (DDS-PSM-Cxx 1.0
  §7.6.2.1; `ebaa3c4e2e6`, `4ef7021a8ed`, `4ed2678ac5b`, `0e91cffd853`).
  The provider loads the DDS-XML QoS profiles of a URI and answers
  `participant_qos`, `topic_qos`, `publisher_qos`, `subscriber_qos`,
  `datawriter_qos` and `datareader_qos` by profile id (`Library::Profile`,
  `base_name` inheritance per DDS-XML 1.0 §7.3.2.4.2) or for the provider's
  own profile. URIs: `file:` (RFC 8089), `data:` (RFC 2397, percent-encoded
  or `;base64`), `http:` (one HTTP/1.1 GET, status 200 only, no redirect,
  10 s timeout) and `https:` (TLS 1.2/1.3 through rustls with the webpki
  roots; not exercised against a TLS server). Another scheme is
  `ZERODDS_UNSUPPORTED` (C++ `UnsupportedError`), a text that is no URI is
  `BAD_PARAMETER`, a profile the document lacks is `InvalidArgumentError`.
  Of several QoS containers in a profile the provider returns the one
  without a `topic_filter`, else the first; no call selects by topic name,
  because the PSM `QosProvider` has none. New dependencies of
  `zerodds-c-api`: `zerodds-xml`, `base64`, `rustls`, `rustls-pki-types`,
  `webpki-roots`. Tests:
  `a_provider_answers_the_qos_of_every_entity_kind_with_inheritance`,
  `a_data_uri_and_an_http_uri_name_the_document_too`,
  `an_unknown_scheme_is_unsupported_and_a_missing_file_or_a_closed_https_port_is_bad_parameter`,
  `test_qos_provider`.

- **DDS-XTypes dynamic types in C++ and the C API** (DDS-PSM-Cxx 1.0 §7.5;
  `6909f5fe2aa`, `854cd8fabfa`, `ae11c055ad2`, `7d5ea3d45b3`).
  `zerodds_dyntype_from_idl` builds a dynamic type from IDL text, with the
  name, key, extensibility, TypeObject, TypeObject dependencies and default
  value as JSON, and `zerodds_dyntype_encode_json`/`decode_json` between a
  value in the JSON dialect of `zerodds-wire-probe` and the body of a sample
  (XCDR1 or XCDR2, either byte order). `zerodds_types_load` and
  `zerodds_types_describe_idl` describe the types of an IDL or DDS-XML
  document as JSON; `zerodds_dr_set_type_objects` gives a reader the type of
  its samples. C++ has `dds/core/xtypes/`: `DynamicType`, the primitive,
  string, sequence, map, structure and union types, `TDynamicData` with
  `value<T>` by member name or id, `encode` and `decode`, `TypeProvider`
  (`load_type`, `load_types` from `file:`, `data:`, `http:`, `https:`),
  `Topic<DynamicData>`, and `BytesTopicType`, `StringTopicType`,
  `KeyedBytesTopicType`, `KeyedStringTopicType` (XTypes 1.3 Annex E).
  Not included: bitmasks, arrays, unions with a default case or an
  enumeration discriminator, members of a union by name, `fixed`. Tests:
  `a_type_from_idl_has_the_identity_of_a_compiled_one_and_a_value_round_trips`,
  `idl_types_are_described_with_members_keys_enumerators_and_aliases`,
  `a_dds_xml_type_library_is_described_like_the_idl_it_stands_for`,
  `xtypes_dynamic_data.cpp`, `xtypes_dynamic_topic.cpp`.

- **C API: `enable`, `get_status_changes` and `get_instance_handle` for every
  entity, and ENTITY_FACTORY `autoenable_created_entities`** (DDS 1.4
  §2.2.2.1.1.6–8, §2.2.3.20; `789ac482d54`, `5d6bf43ff4b`).
  `zerodds_{dp,topic,pub,sub,dw,dr}_enable`, `_get_status_changes` and
  `_get_instance_handle` are new. An entity created from a disabled factory,
  or from one that does not autoenable, is created disabled; a DataWriter or
  DataReader is announced and matched at its first `enable`, and an
  operation the specification does not allow on a disabled entity returns
  `ZERODDS_NOT_ENABLED`. `zerodds_dpf_set_qos` reaches the factory that
  creates participants. Tests:
  `entities_of_a_participant_that_does_not_autoenable_are_created_disabled`,
  `a_writer_of_a_publisher_that_does_not_autoenable_is_not_announced_until_enabled`.

- **C API and C++: QueryCondition setters, instance reads with a condition,
  key hash, incompatible-QoS counts** (`267fcd18f01`, `d7324a52745`,
  `b2ef9044822`, `b5df4c0dc8e`). `zerodds_querycondition_set_expression` and
  `_set_parameters` change a query condition (DDS 1.4 §2.2.2.5.9), and
  `zerodds_dr_{read,take}_instance_w_condition` and
  `_next_instance_w_condition` read the samples of an instance that a
  condition selects; C++ `QueryCondition::expression(str)`, `parameters(..)`,
  `add_parameter`, `select().next_instance(h).content(query)` and
  `StatusCondition::entity()` use them (a content filter together with
  `instance(h)` is refused, since DDS has no such read).
  `zerodds_dw_instance_key_hash` returns the key hash of a handle's instance,
  so `dispose_instance(handle)` and `unregister_instance(handle)` reach
  `zerodds_dw_dispose`.
  `zerodds_dw_get_offered_incompatible_qos_status_ex` and
  `zerodds_dr_get_requested_incompatible_qos_status_ex` return the count per
  policy (`ZeroDdsIncompatibleQosStatusEx`, up to 32
  `ZeroDdsQosPolicyCount`); the plain status has the last policy id only.
  Tests: `the_key_hash_of_a_registered_instance_comes_back_and_an_unknown_handle_is_refused`,
  `both_sides_report_the_incompatible_policy_with_its_count`.

- **The headers and functions DDS-PSM-Cxx 1.0 §7.2 lists and the library
  lacked** (`f1a07de5ec2`, `4dbadb87eda`, `49df7a275e3`, `9feb13103aa`,
  `cd7f594cdff`). `dds/core/macros.hpp`, `conformance.hpp`
  (`OMG_DDS_*_SUPPORT`), `Optional.hpp`, `array.hpp`, `dds/pub/CoherentSet.hpp`,
  `SuspendedPublication.hpp`, `sub/CoherentAccess.hpp`,
  `topic/BuiltinTopicKey.hpp`, `dds/{pub,sub,topic}/find.hpp`;
  `dds::domain::find`, `dds::{domain,pub,sub,topic}::ignore`;
  `topic::discover<TOPIC>(dp, name, timeout)` and the forms without a
  participant, which read from all participants the process created and
  still holds; the iterator form of `matched_subscriptions` and
  `matched_publications`; the normative listener classes with a `NoOp`
  class each; `AnyTopic`, `AnyTopicDescription`, `AnyDataWriter`,
  `AnyDataReader`, `Filter`, `TopicInstance<T>`. `find` reads a registry of
  weak references to what the process created. Each public header compiles
  on its own; a CMake object library builds one translation unit per
  header. Tests: `test_layout_headers_and_find`,
  `test_topic_any_topic_and_listener`, `test_publisher_subscriber_datawriter_api`.

- **`zerodds-idlc generate --lang java --java-mapping omg|psm`**
  (DDS-Java-PSM 1.0 §9.1.1, §9.1.2; `5e078003c16`). `omg`, the IDL-to-Java
  mapping, stays the default and its output is unchanged. `psm` is Clause 9:
  a structure, union, bit set or exception is a final class with private
  state, a no-argument constructor and Bean accessors (`isX()` too for a
  `boolean`); an unbounded sequence is `java.util.Collection<E>`, a bounded
  one and an array are Java arrays. The codec reads and writes through the
  accessors and calls `org.zerodds.wire.Sequences` for the one thing it
  cannot decide by type (count, index, allocate, fill and trim an array or a
  `Collection`). An `interface` is refused under `psm`, by name. The
  generated output of the 418 renderable cases of `tests/interop-corpus`
  compiled under both mappings with `javac -Xlint:all` and no warning
  (stated in the commit message; not re-run for this entry). Tests:
  `the_default_is_the_idl_to_java_mapping_and_the_option_is_scoped`
  (`crates/lang-rules/tests/java_psm_mapping.rs`), `SequencesTest`.

- **Java Type Representation of DDS-Java-PSM 1.0 §8 in the reflective type
  support and in `createType(Class)`** (`30a9d32dfc7`, `36094b9d871`,
  `cb60331dfa9`). `@SerializeAs` (§8.2) gives the DDS kind of a field in
  place of the default of Table 8.1 (`UINT_16`, `UINT_32`, `UINT_64`,
  `FLOAT_128`, `CHAR_32`, wide and bounded strings, bounded sequences and
  maps, arrays with their dimensions, bit sets); a combination Table 8.2
  does not list is an `XcdrException` at the first introspection. A class
  annotated `@SerializeAs(UNION_TYPE)` with one `@UnionDiscriminator` field
  and `@UnionMember(discriminatorValue = …)` fields is a union (§8.6.2). An
  enumeration annotated `@BitSet` is a bit set type, and an `EnumSet` or
  `java.util.BitSet` member marked `@BitSet` is a bit mask (§8.7).
  `createType(Class)` mapped every member by a recursive `createType`, so a
  primitive became an empty structure; it follows Table 8.1 and reflects
  strings, enumerations, maps, collections, arrays, nested structures,
  unions and the annotations `Extensibility`, `Key`, `Optional` and
  `MustUnderstand`. `@SerializeAs(ALIAS_TYPE)` and `ANNOTATION_TYPE` on a
  member stay refused, with the reason in the message. Tests:
  `SerializeAsTest`, `ReflectionTypeSupportTest`, `DynamicTypeReflectionTest`.

- **`createTopic(String, DynamicType)` works** (DDS-Java-PSM 1.0 §7.5.1;
  `d2ca428c7b8`, `3cfc4060517`). Both forms threw
  `UnsupportedOperationException`. PSM 1.0 types the result
  `Topic<DynamicType>` while its samples are `DynamicData`;
  `DynamicTopics.dataTopic(topic)` gives the `Topic<DynamicData>` that
  `createDataWriter` and `createDataReader` take, and
  `DomainParticipantImpl.createDynamicTopic` does both steps.
  `DynamicDataTypeSupport` is the XCDR2 codec of a `DynamicType` (FINAL,
  EXTENSIBLE, APPENDABLE and MUTABLE structures, unions, sequences, arrays,
  maps, strings, enumerations, bit sets and the primitive kinds) with the
  bytes of `ReflectionTypeSupport` for the corresponding class.
  `createTopic(name, DynamicType, TypeSupport)` keeps the topic's type name;
  a null `TypeSupport` is an `IllegalArgumentException`. Test:
  `aWriterAndAReaderOnTheTopicOfADynamicTypeMoveDynamicData`.

- **Content filters and `MultiTopic`** (DDS 1.4 §2.2.2.3.4, §2.2.2.5.3.8,
  Annex B; DDSI-RTPS 2.5 §9.4.1.1; `926a94382a1`, `2ded60e772b`,
  `fd437c122cf`). `createContentFilteredTopic`, the trigger value of
  `createQueryCondition` and the query expression of a read/take
  `Selector` raised `UnsupportedOperationException`. `org.zerodds.sub.ContentFilter`
  evaluates the comparison operators, `AND`, `OR`, `NOT`, parentheses,
  `LIKE` (with `ESCAPE`), `BETWEEN`, `IN`, `IS [NOT] NULL`, `%n` parameters
  and the operands `FIELDNAME RelOp FIELDNAME` and `Parameter RelOp FIELDNAME`
  over a dotted member path (`getX()`, `isX()`, a method named like the
  member, or a field). A `MultiTopic` takes `SELECT <fields | *> FROM
  <topic> [NATURAL JOIN <topic> …] [WHERE <condition>]`; its reader reads
  the topics of the FROM clause through readers of its own, joins the
  current samples on the members the topics share by name (a cross product
  when none), projects, filters and delivers an ordinary reader.
  `-Dzerodds.multitopic.join=key` restricts the join to members that are
  keys in every topic that has them. The expression is checked when the
  MultiTopic is created (`IllegalArgumentException`); `ORDER BY` is a syntax
  error. Tests: `ContentFilterTest`, `MultiTopicTest`, `MultiTopicJoinTest`.

- **Built-in topics with their QoS** (DDS 1.2 §2.2.1.3.1, DDS 1.4 §2.2.5,
  DDSI-RTPS 2.5 §9.3.1.2, §9.6.2; `4b11df9eaaf`, `f7567dbd513`,
  `62d0de660ef`). A `DomainParticipant` creates `DCPSParticipant`,
  `DCPSPublication`, `DCPSSubscription` and `DCPSTopic` and announces itself,
  its topics, writers and readers on them, so `getBuiltinSubscriber()` sees
  the domain; `createTopic` with a built-in name returns that topic. The data
  carries every member of the structure and travels as a `PL_CDR_LE`
  ParameterList (Table 9.13); it was the identifying members only. SEDP
  announces the QoS of each writer and reader (reliability and durability
  kinds only before), SPDP the USER_DATA of the participant, and a policy
  absent from an announcement is the default of the entity kind.
  `getMatchedSubscriptionData` and `getMatchedPublicationData` return the
  matched entity's data and `BAD_PARAMETER` for a handle that is not
  matched; they threw `PreconditionNotMetException`. The TypeInformation of
  the entity's type is `PID_TYPE_INFORMATION` (0x0075) in the built-in
  samples. `equivalentTypeName` and `baseTypeName` travel on the
  vendor-specific parameters 0x8003 and 0x8004, since the PSM's `@ID(0x0075)`
  and `@ID(0x0076)` collide with XTypes 1.3. Tests: `BuiltinTopicsTest`,
  `thePublicationWireFormCarriesTheQosOnTheParameterIdsOfTable913`
  (`BuiltinTopicQosTest`).

### Fixed

- **C++: a structure with a bitset member compiles under the default
  mapping.** Under `--cpp-mapping psm` a bitset is the native type, and the
  `operator==` of a PSM class compares every member with `==`; the native
  bitset had none, so the header did not compile. A native bitset has
  `operator==` and `operator!=` over its named fields now. A bitset of
  padding alone left its decoder an unused `zd_bits` local, an error under
  `-Wextra -Werror`; the anchor is read and not kept. Test:
  `a_structure_with_a_bitset_member_compiles_under_the_default_mapping`.

- **Java: a topic of a generated TypeSupport carries samples.**
  `createTopic(name, ZdTypeSupports.Support_<tag>.INSTANCE)`, the
  explicit-TypeSupport form of DDS-Java-PSM 1.0 §7.5.1, created the topic,
  and `createDataWriter` and `createDataReader` refused it with "topic
  carries a TypeSupport of another implementation". A TypeSupport that is
  its own codec (`org.zerodds.cdr.TopicTypeSupport`), as every generated one
  is, is taken. Test: `generated_type_supports_extend_the_psm_type_support`,
  which sends a sample through such a topic.

- **Generated Kotlin compiles under Kotlin 2.4.** A typedef of a plain
  value had a function of the alias's own name beside its `typealias`
  (`typealias ValueT = Int`, `fun ValueT(): ValueT`), for the codec's
  `Array(n) { ValueT() }`; kotlinc 2.4.21 reports the two as conflicting
  overloads, 2.0.21 accepted them. The function is gone; the codec writes
  the zero into the slots (`Array(n) { 0 }`), and a defaulter's empty
  sequence of such an alias does the same. Test:
  `the_generated_kotlin_compiles` under kotlinc 2.4.21.

- **DDS-RPC: a type from `zerodds-build` is answered under XCDR1.** A
  reply stands behind its 28-octet `ReplyHeader` (DDS-RPC 1.0 §7.5.1.1).
  The `DdsType` impls of `zerodds-build` had no `encode_continuing` and
  `decode_continuing`, so the trait's default refused that offset under
  XCDR1, and the replier sent `REMOTE_EX_UNKNOWN_EXCEPTION` in place of the
  reply. The generated codec now continues at any offset
  (`Writer::continuing`, `Reader::skip_to`), as the interface emitter's
  types already did. Tests: `the_continuing_pair_is_overridden`,
  `a_generated_type_continues_behind_a_reply_header`.

- **Generated Java has no documentation comment that documents nothing.**
  The Java generator wrote what is left of a `typedef` or a `native` type,
  and a note between statements, as Javadoc; javac 23 and later report
  that as `dangling-doc-comments` and `-Werror` refuses it. They are line
  comments now, as in the C# generator. A file's leading comment is a line
  comment as well: above `package`, or above a class with its own Javadoc,
  it was a second Javadoc attached to nothing, and the Java wire-probe
  column did not compile under javac 25. Eleven hand-written Java comments
  that had been separated from their method by a later insertion are back
  at it.

- **The script locks hold under uutils `mkdir`.** The wire-probe runtime
  cache, the eleven corpus sweeps and `silent-drop-guard.sh --update` took
  their lock with `mkdir`. uutils `mkdir` before 0.11.0, the `mkdir` of
  Ubuntu 26.04 (`rust-coreutils` 0.10.0), reports success to a concurrent
  loser (uutils #13970): on the GitHub runner two cache publishers held the
  lock at once and `runtime_cache_gate` was red. With uutils 0.10.0, 16
  concurrent `mkdir` of one path had more than one winner in 194 of 500
  rounds, GNU `mkdir` in none. The lock is a file the shell creates with
  `O_EXCL` (`set -o noclobber`) now. Test: `runtime_cache_gate`, whose 24
  parallel publishers see a `mkdir` that ignores `EEXIST`.

- **The GitHub interop workflow has its scripts and its Python.** The
  mirror's exclude list named `ci/` without a leading slash, which also
  left out `tests/interop/ci/`: `interop.yml` stopped at
  `install_fastdds.sh: No such file or directory`. The entry is `/ci/` now,
  and `build-github-mirror.sh` reports a workflow step that names a file the
  mirror leaves out (with the old entry: 7 references in `interop.yml`).
  `cyclonedds` 11.0.1 has wheels for CPython 3.10 to 3.13; the cyclone and
  harness jobs set up 3.13, where the runner's 3.14 made pip build the
  sdist. The harness job builds the reader as the GitLab job does; the
  `zerodds-idlc generate` step it still ran is gone with the generator.
  `install_fastdds.sh` hands CMake the generator by its own path: through
  the symlink it put on `PATH`, the Fast-DDS-Gen launcher looked for its
  jar beside the symlink and the `fastdds_robot` configure failed.
  The harness job then passed with `test_domain_arg.sh` failing
  (`cyclonedds not importable`): a step without `shell: bash` runs
  `bash -e` without `pipefail`, and `test.sh | tee log` reported `tee`'s
  status. The Linux workflows run bash with `pipefail` now, the harness job
  installs `cyclonedds`, and `build-github-mirror.sh` reports a workflow step
  that pipes without `pipefail` (on the previous workflows: 9 steps).

- **`generated_type_via_cargo` makes the C++ runtime archive once.** Its
  three tests run in parallel, and each ran `make` for
  `runtime/cpp/build/libzerodds_wire.a` in the same directory. On the GitHub
  runner two of them met in `ar`: "file format not recognized" and "No such
  file or directory". The archive is made once per test process now.

- **Zenoh bridge: an auto-discovered topic waits for its type.** The
  daemon asked once for a discovered endpoint's type and waited at most
  1 s; a reply that came later left the topic bridged without its type for
  good, a keyed topic's Zenoh -> DDS samples then without their key hash.
  On a loaded CI host `auto_discovered_keyed_topic_with_registered_type_bridges_keyed`
  was red that way in one of three pipelines. A direction whose
  `EquivalenceHashComplete` the registry does not have now waits without
  blocking the discovery loop, is asked for again every second and wired
  as soon as its type resolves, or after 10 s with the entity-kind fallback
  as before. Tests: `a_keyed_topic_whose_type_arrives_late_is_bridged_with_it`,
  `a_keyed_topic_whose_type_never_resolves_is_bridged_after_the_deadline`.

- **dust_dds 0.16.1 and ZeroDDS match each other.** ZeroDDS announced
  LIVELINESS, DEADLINE and LIFESPAN also at their default, a Duration_t
  INFINITE. dust_dds 0.16.1 reads that value as a finite duration and
  refused ZeroDDS endpoints as incompatible, LIVELINESS at its reader and
  DEADLINE at its writer: in OMG dds-rtps ZeroDDS -> dust_dds 91 of 105
  cases were red, dust_dds -> ZeroDDS 90. The three policies are left out
  at their default now, as Cyclone 11.0.1, Connext 7.7.0 and OpenDDS 3.34.0
  do (`crates/discovery/tests/fixtures/vendor-discovery/`); a reader takes
  the default for an absent parameter (DDSI-RTPS 2.5 §9.4.2.11). Tests:
  `the_infinite_defaults_are_left_out_and_read_back`,
  `the_readers_infinite_defaults_are_left_out_and_read_back`. dust_dds
  0.16.1 also announces the key `color` of ShapeType unbounded where the
  suite's IDL has `string<128>`, and a ZeroDDS reader refuses such a writer
  under XTypes 1.3 Table 19; `shape_main` sets
  `xtypes.key_member_bounds=ignored` itself. Measured on the Linux test
  host: ZeroDDS -> dust_dds 40 red, dust_dds -> ZeroDDS 41. The 40 of each
  direction are cases every other product fails against dust_dds in the
  published run of 2026-09-30; the 41st, `Test_LargeData_0`, is green 6 of 6
  with the HEARTBEAT suppression of the next entry. Against the other eight
  products `Test_Reliability_0`,
  `Test_Deadline_0`/`_1` and `Test_Lifespan_0`/`_1` in both directions 74 of
  80 green, the 6 red ones red for every other product as well.

- **`shape_main` readers ignore a HEARTBEAT that comes within 62.5 ms of
  the previous one**, as the suite's Connext reader does: Connext 7.7.0
  keeps its default `heartbeat_suppression_duration` of 62.5 ms there, and
  the suite sets only its response delay to 0, which `shape_main` already
  took over. A reader that answered every HEARTBEAT at once asked dust_dds
  0.16.1, which puts one between the fragments of a sample, again for every
  sample in flight: `Test_LargeData_0` dust_dds -> ZeroDDS 1.5 GB on the
  wire for 180 samples, a Cyclone reader 26 MB for 199; red once in four
  runs at 457 of 500 samples. Measured after: dust_dds -> ZeroDDS
  `Test_LargeData_0` 6 of 6 green; each of the nine products -> ZeroDDS
  `Test_Reliability_3`/`_4`, `Test_History_0`/`_1`, `Test_Durability_9` and
  `Test_LargeData_0` 54 of 54 green. The runtime's default stays 0
  (DDSI-RTPS 2.5 §8.4.10.1).

- **A bitmask discriminator with a bit its type does not declare is
  refused** (DDS-XTypes 1.3 §7.2.2.4.4.3). The bit was left out, so the
  discriminator read as another value and selected another case or none.
  A plain bitmask member still leaves such a bit out, as §7.4.1.1.3.2 has
  it. Test: `an_undeclared_bit_in_the_discriminator_is_refused`.

- **XRCE: a reliable stream with a full reorder buffer takes the sample it
  waits for.** `recv_data` refused every sample once 64 were held, the
  expected one too, which is the one that empties the buffer; the stream
  stopped. Test: `recv_data_accepts_the_expected_sample_when_the_buffer_is_full`.

- **XRCE: two agents on one host find each other.** The GUID prefix of
  their runtimes came from the domain and the host alone, so both agents
  had the same one. It carries the process and a counter now. Test:
  `crates/xrce-agent/tests/two_agents.rs`.

- **An endpoint ignored while its match was being made does not stay
  matched** (DDS 1.4 §2.2.2.2.1.14–17). `ignore_participant`,
  `ignore_topic`, `ignore_publication` and `ignore_subscription` took out
  the matches already made, and the filter kept new ones from forming; a
  match a thread was wiring at the moment of the call formed after the
  disconnect and stayed, since later passes only refused to wire it again.
  The match path asks the filter again after wiring and takes such a match
  out. Seen once on the Linux test host with security in
  `ignore_topic_unmatches_the_endpoints_of_the_topic`, where the same-process
  peer's endpoints are taken after its authentication.

- **A data listener runs on the thread that handed the samples over, not
  on the listener dispatcher's.** Every pass of the dispatcher, which a
  change of any status starts, called the data listeners for what had
  arrived; a pass that came before the receiving thread ran them on
  `zerodds-listeners`. The pass now calls them only for what no thread
  handed over: samples that came before a data listener was set, samples
  still untold at two passes in a row, and writers that left. Seen once on
  the Linux test host in `a_listener_writes_from_the_receive_thread_without_waiting_for_the_window`.

- **Forwarded and directed samples are taken as DDSI-RTPS 2.5 §8.7.7 and
  §8.7.9 say.** A change with `PID_ORIGINAL_WRITER_INFO` is handed out as
  the original writer's, with its sequence number; one the reader has
  already, from the original or another forwarder, is a duplicate. A reader
  that no `PID_DIRECTED_WRITE` names acknowledges the sample and absorbs it
  as after a GAP; only the first of several targets was read. Neither
  parameter was evaluated. `DcpsRuntime::write_user_sample_on_behalf` and
  `write_user_lifecycle_on_behalf` write on behalf of another writer; the
  durability service replays its stored samples so. Before, a late joiner
  that received a writer's history from the writer and from the service
  held every sample twice. Tests: nine in `reliable_reader::tests`, among
  them `a_forwarded_change_is_the_originals_and_its_direct_copy_a_duplicate`
  and `a_writer_that_comes_back_starts_a_new_stream`;
  `a_sample_written_on_behalf_of_another_writer_is_that_writers`,
  `a_replayed_sample_goes_out_on_behalf_of_its_writer`.

- **A dispose or unregister with its `serializedKey` reaches the instance of
  that key.** The DataReader keyed a data sample by the hash it computes
  from the sample and a lifecycle marker by the writer's `PID_KEY_HASH`,
  and dropped the key holder the marker came with. zzdds 0.2.0 sends the
  key's octets as `PID_KEY_HASH` where DDSI-RTPS 2.5 §9.6.4.8 takes the
  MD5 of a key that can exceed sixteen octets; its dispose landed on an
  instance of its own without a key holder, and every `take` after it
  returned `Unsupported`. OMG dds-rtps `Test_FinalInstanceState_0`/`_1`/
  `_2` with zzdds as the publisher failed and pass now (measured). Test:
  `a_dispose_with_a_foreign_key_hash_disposes_the_instance_of_its_key`.

- **The QoS policy ids of DataRepresentation and TypeConsistencyEnforcement
  are 23 and 24**, as XTypes 1.3 Annex D has them; they were the other way
  round, and the incompatible-QoS status named a representation that did
  not match by the id of the other policy. Test:
  `the_xtypes_policy_ids_are_those_of_its_idl`.

- **A listener's status is read before the listener runs** (DDS 1.4
  §2.2.4.2.1: "if the application calls the get_<plain communication
  status> from inside the listener it will see the status already
  reset"). It was acknowledged after the listener returned; a
  `get_*_status` inside it read the changes a second time. Test:
  `the_status_is_read_before_the_listener_runs`.

- **Attaching a condition wakes a waiting WaitSet** (DDS 1.4
  §2.2.2.1.6.1). A wait over read conditions alone slept until the next
  sample or its timeout (measured: 5 s, now 0.10 s). Test:
  `attaching_a_triggered_condition_unblocks_a_waiting_waitset`.

- **`create_topic`, `create_datawriter`, `create_datareader` and `set_qos`
  refuse an inconsistent QoS** with INCONSISTENT_POLICY (DDS 1.4 §2.2.3,
  §2.2.3.12, §2.2.3.18, §2.2.3.19): a HISTORY depth above
  max_samples_per_instance, max_samples below max_samples_per_instance, a
  KEEP_LAST depth below 1, a TIME_BASED_FILTER longer than the DEADLINE.
  They were taken. Tests: `qos_consistency.rs`.

- **The instance state and view state in a SampleInfo are those of the
  instance when it is read** (DDS 1.4 §2.2.2.5.1.3, §2.2.2.5.1.8). They
  were set when the sample arrived: a sample read after its instance was
  disposed showed ALIVE, a second read NEW, and the state masks selected
  by the old state. Tests:
  `the_instance_state_of_a_sample_is_that_of_its_instance_when_read`,
  `the_view_state_of_a_sample_is_that_of_its_instance_when_read`.

- **An instance whose writers lost their liveliness is
  NOT_ALIVE_NO_WRITERS** (DDS 1.4 §2.2.2.5.1.3, §2.2.4.2.2). A writer whose
  lease ran out changed only LIVELINESS_CHANGED; the instance stayed
  ALIVE. An unregister of one of several writers of an instance made it
  NOT_ALIVE_NO_WRITERS; it leaves the instance ALIVE now. Under OWNERSHIP
  EXCLUSIVE the owner gives an instance up when it loses its liveliness,
  its match or unregisters it (§2.2.3.9.2, §2.2.3.23.3), and only the
  owner disposes it. Tests: `instance_writers_lifecycle.rs`,
  `an_instance_whose_writer_lost_its_liveliness_has_no_writers`.

- **A writer that leaves raises DATA_AVAILABLE for the
  NOT_ALIVE_NO_WRITERS markers it leaves** (DDS 1.4 §2.2.4.2.2). A writer
  unmatched, gone with its participant or out of liveliness left its
  markers for the next read or take, and until then no
  `on_data_available` was called, and the reader's StatusCondition and a
  ReadCondition for NOT_ALIVE_NO_WRITERS samples stayed down. Tests:
  `a_lost_writer_raises_data_available_before_any_read`,
  `a_writer_that_leaves_raises_data_available_before_any_read`.

- **A writer lost with its participant counts in `not_alive_count`**
  (DDS 1.4 §2.2.4.1: it "becomes not alive for some reason other than the
  normal deletion of that DataWriter"). A participant whose lease ran out
  took its writers out of `alive_count` and out of every count, as an SPDP
  or SEDP dispose does; the writer stays not alive until it matches again
  under its GUID and reasserts. Cyclone DDS 11 and OpenDDS count it as
  deleted. Tests:
  `a_writer_lost_with_its_participant_is_not_alive_until_it_reasserts`,
  `a_writer_lost_with_its_participant_counts_as_not_alive`.

- **An ACKNACK with the FinalFlag clear is answered by a HEARTBEAT**
  (DDSI-RTPS 2.5 §9.4.5.3), for user, SEDP and TypeLookup writers: at
  once when the reader had none yet, else a period after the last one at
  the earliest. The flag stopped at the receive path. The ZeroDDS reader
  cleared F in every ACKNACK to a writer without data, also after that
  writer's HEARTBEAT; it sets F once a HEARTBEAT came and nothing is
  missing. Test:
  `an_acknack_with_the_final_flag_clear_is_answered_by_a_heartbeat`.

- **A change acknowledged before and asked for again is sent again**
  (DDSI-RTPS 2.5 §8.4.2.3), as a GAP when the writer no longer holds it.
  A reader that came back under the same GUID got nothing for what its
  earlier self had acknowledged. Tests:
  `a_request_for_an_acknowledged_change_is_kept`,
  `an_acknowledged_change_asked_for_again_is_sent_again`.

- **A best-effort reader is passive, and a writer serves it as one**
  (DDSI-RTPS 2.5 §8.4.2.3, §8.4.4, §8.4.9.1). A best-effort user reader
  sent ACKNACK and NACK_FRAG like a reliable one; it sends nothing now. A
  writer made the proxy of every matched reader with its own reliability,
  so a RELIABLE writer waited for the acknowledgments of a BEST_EFFORT
  reader, and such a reader got the history of a TRANSIENT_LOCAL writer
  only by asking for it. The proxy is reliable only when writer and reader
  are, and `tick` pushes a lagging best-effort proxy every change it has
  not been sent, a GAP for one the cache no longer holds. Tests:
  `a_best_effort_reader_sends_no_acknack`,
  `a_best_effort_reader_matched_late_is_pushed_what_the_cache_holds`,
  `transient_local_writer_delivers_history_to_late_joiner`.

- **An invalid submessage invalidates the rest of the message, not the
  submessages before it** (DDSI-RTPS 2.5 §8.3.4.1 rules 1, 2, 6). The
  whole datagram was dropped. A DATA or DATA_FRAG with an unrecognized
  must-understand ParameterId is skipped and parsing goes on (Table 9.6);
  in the HeaderExtension it still drops the message.
  `ParsedDatagram::invalid_rest` names the error. Tests:
  `the_submessages_before_an_invalid_one_stand`,
  `a_submessage_length_past_the_end_invalidates_the_rest`,
  `a_data_with_an_unknown_must_understand_pid_is_skipped`.

- **A TypeLookup request padded to four octets without its options word
  is answered.** InterCom DDS 4.3.1 pads a `getTypes` request that ends
  one octet short of four and leaves the options word at `00 00`, where
  XTypes 1.3 §7.6.3.1.2 has the writer count the padding. ZeroDDS read the
  octet as trailing data and dropped the request without an event;
  InterCom could not resolve the reader's type and matched it only in some
  runs (measured, OMG dds-rtps FinalInstanceState cases: 3 of 24 green
  before, `_0` and `_1` 8 of 8 after). Up to three zero octets that end the
  payload on a four-octet offset are padding now; a dropped request
  reports `typelookup.request.rejected`. Tests:
  `an_intercom_get_types_request_padded_without_its_options_is_read`,
  `only_zero_octets_up_to_the_next_four_octet_offset_are_padding`.

- **A dispose with `PID_KEY_HASH` alone no longer blocks the reads of a
  DataReader that does not know the instance.** It went into the cache
  without a key holder, and every `take` and `read` that selected it
  failed with `Unsupported`, whatever else the cache held (read from the
  code, not measured on the wire). The key is now read from the KeyHash
  where DDSI-RTPS 2.5 §9.6.4.8 Step 5.1 makes it the key's octets; where
  the KeyHash is an MD5 the marker is not taken in and
  `reader.lifecycle.unknown_instance` is reported, as Cyclone DDS drops
  it. Tests: `a_hash_only_marker_of_an_unknown_md5_instance_is_not_taken_in`,
  `a_hash_only_marker_of_a_known_instance_keeps_its_holder`,
  `a_hash_only_marker_of_an_unknown_short_key_reads_the_key_from_the_hash`.

- **An unregister of a disposed instance leaves it NOT_ALIVE_DISPOSED.**
  The DataReader brought the instance of a lifecycle marker back to ALIVE,
  with a disposed generation counted, before the marker applied, and an
  unregister after a dispose ended NOT_ALIVE_NO_WRITERS. DDS 1.4
  §2.2.2.5.1.3 makes an instance ALIVE when a writer writes it, §2.2.3.22
  ends it NOT_ALIVE_DISPOSED when the last writer disposed it. Measured
  with InterCom 4.3.1 as the publisher. Test:
  `an_unregister_after_a_dispose_leaves_the_instance_disposed`.

- **`wait_for_acknowledgments` waits for the reliable readers only**
  (DDS 1.4 §2.2.2.4.2.15). A best-effort reader, which sends no ACKNACK,
  was counted. Test:
  `all_samples_acknowledged_asks_the_reliable_readers_only`.

- **`wait_for_acknowledgments` no longer sleeps to its deadline after an
  ACKNACK it missed.** It waited on a bare notifier, and an ACKNACK
  between its check and the wait was lost; it waits on a generation now,
  which an ACKNACK and the loss of a reader move.

- **A RELIABLE reader of Cyclone DDS matched after a ZeroDDS writer had
  emptied its cache received nothing.** A VOLATILE writer removes what
  every reader acknowledged (since `93d61c1adcd`), and a HEARTBEAT took
  lastSN from the cache: 0 once it was empty, first 32 and last 0 after
  SN 31. DDSI-RTPS 2.5 §8.3.7.5 requires lastSN >= firstSN - 1; Cyclone
  11.0.1 drops such a message as malformed with the DATA in it. lastSN
  is the last SN written now. Measured with the OMG dds-rtps suite on
  the Linux test host, ZeroDDS publisher to Cyclone subscriber:
  `Test_DataRepresentation_0`/`_3`, `Test_Reliability_3`,
  `Test_History_0`, `Test_Ownership_0` and `Test_FinalInstanceState_0`/
  `_1` failed with DATA_NOT_RECEIVED on `aae4a255f82` and pass now;
  BEST_EFFORT was not affected. Test:
  `a_heartbeat_after_the_cache_emptied_announces_the_last_sn_written`.

- **`DomainParticipant::delete_contained_entities` deletes what it
  contains.** It emptied its lists of publishers and subscribers and left
  their writers and readers running. `contains_entity`,
  `Publisher::contains_writer` and `Subscriber::contains_reader` no
  longer report a writer or reader that is gone: the lists of handles
  they read were never emptied.

- **`on_data_on_readers` is called with the subscriber's handle**; it
  was called with the reader's.

- **A RELIABLE stream recovers from lost datagrams at round-trip speed.**
  A reader's ACKNACK names what it misses in a window of 256 sequence
  numbers from the first one missing. The writer sent a HEARTBEAT with
  its repair only when the set named 256 changes, so that the reader
  could ask for the next window; gaps spread over a stream leave a few
  changes in each window, and the next one waited for the periodic
  HEARTBEAT, 100 ms later. A set that spans the whole window
  (`numBits` 256) now gets one too. Measured on the Linux test host with
  `zerodds_perf`, RELIABLE, 1 kB, KEEP_ALL, four cells each in turn:
  before, 83–283 kS/s, and the cells in which the kernel dropped
  datagrams spent 2 to 7 of 15 seconds below 20 000 samples a second;
  after, 240–294 kS/s and no such second, with up to 53 661 datagrams
  dropped. Test:
  `a_nack_set_spanning_the_window_gets_a_heartbeat_with_its_repair`.

- **A take of the C API takes only what it selects.**
  `zerodds_dr_take_instance`, `zerodds_dr_take_next_instance` and
  `zerodds_dr_take_w_condition` took every sample and filtered what they
  handed out: the samples of the other instances, or in the other states,
  were gone. The read variants marked every sample READ, and
  `zerodds_dr_read`/`zerodds_dr_take` did not look at their state masks.
  The reader now reads or takes from its cache only what the masks and the
  instance select (DDS 1.4 §2.2.2.5.3.8, §2.2.2.5.3.14–17). Tests:
  `an_instance_read_or_take_leaves_the_other_instances`,
  `take_next_instance_takes_one_instance`.

- **`dispose` and `unregister_instance` return what sending their marker
  returned** (DDS 1.4 §2.2.2.4.2.7, §2.2.2.4.2.13: TIMEOUT,
  OUT_OF_RESOURCES). They returned OK, with the instance changed at the
  writer and no marker sent, when a reader's or the writer's room ran out.
  The marker goes first now; the instance changes once it went out. Test:
  `a_dispose_a_full_reader_holds_back_times_out`.

- **`read_next_instance` and `take_next_instance` return the next
  instance with samples, one instance** (DDS 1.4 §2.2.2.5.3.16): the
  smallest handle above `previous_handle` that has samples, also for a
  handle the reader does not manage. They went by the key hashes, stopped
  at an instance without samples, and under `ordered_access` above INSTANCE
  scope returned every instance's samples. Tests:
  `next_instance_passes_over_an_instance_without_samples`,
  `take_next_instance_returns_one_instance_under_ordered_access`.

- **EXCLUSIVE ownership changes with the owner's strength and its
  deadline** (DDS 1.4 §2.2.3.9.2 (b), (d)). An owner that lowered its
  strength refused its own samples; a strength announced over SEDP did not
  reach the reader's owners; an owner that missed the reader's DEADLINE
  kept its instances. Tests:
  `an_owner_that_lowers_its_strength_keeps_the_instance_until_a_stronger_one`,
  `an_owner_that_missed_its_deadline_gives_the_instance_up`.

- **A topic created twice goes with its second `delete_topic`** (DDS 1.4
  §2.2.2.2.1.11: "it must also be deleted that same number of times").
  The first `delete_topic` deleted it. Test:
  `a_topic_created_twice_goes_with_the_second_delete`.

- **PRECONDITION_NOT_MET where the spec names it** (DDS 1.4
  §2.2.2.2.1.8, .10, .28, .30, §2.2.2.4.2.7): `get_discovered_*_data` with
  an unknown handle, `delete_contentfilteredtopic`/`delete_multitopic` of
  another participant, and `dispose`/`unregister_instance` with the handle
  of another existing instance returned BAD_PARAMETER, in the C API too.

- **A timestamp with nanosec of 10^9 or more is BAD_PARAMETER** at the
  `*_w_timestamp` operations (DDS 1.4 §2.3.2); it went on the wire. The C
  API's `dispose_w_timestamp` and `unregister_instance_w_timestamp` dropped
  their timestamp and send it with the marker now. Tests:
  `a_timestamp_out_of_range_is_bad_parameter`,
  `dw_w_timestamp_calls_refuse_a_nanosec_out_of_range`.

- **A built-in reader's instance handle is that of the entity, and
  `ignore_*` unmatches** (DDS 1.4 §2.2.2.2.1.14–17, §2.2.2.4.2.24). The
  built-in readers numbered their instances 1, 2, …, so the handle from a
  `DCPSParticipant` sample ignored nothing and matched no
  `get_matched_*` handle; it is `InstanceHandle::from_guid` of the entity's
  GUID now. `ignore_participant`, `ignore_topic`, `ignore_publication` and
  `ignore_subscription` unmatch what was matched before the call, and a
  match asks whether the endpoint's Topic is ignored. Tests:
  `ignore_entities.rs`.

- **A Publisher's or Subscriber's `set_qos` that fails changes nothing**
  (DDS 1.4 §2.2.2.1.1.1). ENTITY_FACTORY was set before the PARTITION check
  of the endpoints and stayed set when it refused.

- **A lifecycle marker names its writer and carries its source time**
  (DDS 1.4 §2.2.2.5.5, §2.2.2.4.2.11). Its SampleInfo had HANDLE_NIL and
  the reader's clock. Test:
  `a_dispose_marker_names_its_writer_and_its_source_time`.

- **Two partition names that both hold wildcards never match** (DDS 1.4
  §2.2.3.13). `p*` matched `p*` and `p?`, since the literal string `p*`
  fits the pattern `p*`. Test: `two_wildcard_names_never_match`.

- **A deadline or liveliness lease of 0 is the shortest in the RxO
  comparison** (DDS 1.4 §2.2.3.7, §2.2.3.11). The match compared the
  nanoseconds the runtime keeps for its monitoring, where 0 stands for
  INFINITE: a reader that requested 0 accepted every writer. Test:
  `a_request_of_zero_is_met_by_an_offer_of_zero_only`.

- **INCONSISTENT_TOPIC counts each discovered Topic once** (DDS 1.4
  §2.2.4.1: "Total cumulative count of the Topics discovered"). Every
  refused pair of a local and a remote endpoint counted; a remote
  participant's Topic of the name counts once now, until the participant
  leaves. A local `create_topic` of a name with another type tells the
  listener dispatcher at once. Test:
  `an_inconsistent_topic_counts_once_per_remote_participant`.

- **The receive path runs the data listener before it wakes the
  WaitSets** (DDS 1.4 §2.2.4.6: "the listener mechanism is used first and
  then the WaitSet objects are signalled"). It woke them first. Test:
  `the_listener_runs_before_the_waitset_is_signalled`.

- **The built-in Subscriber presents by TOPIC** (DDS 1.4 §2.2.5:
  "PRESENTATION access_scope = TOPIC"). It had INSTANCE. Test:
  `the_builtin_subscriber_presents_by_topic`.

- **SAMPLE_LOST counts only samples that never arrived** (DDS 1.4
  §2.2.4.1: "A sample has been lost (never received)"). A BEST_EFFORT
  reader counted the received samples it discarded for room under
  `max_samples` or `max_samples_per_instance`; they change no status now,
  as under KEEP_LAST (§2.2.3.18 KEEP_ALL: "the old values will be
  discarded"). The sample it refuses for `max_instances` is SAMPLE_REJECTED
  with REJECTED_BY_INSTANCES_LIMIT, as on a RELIABLE reader, in Rust and in
  the C API. RTI Connext reports the discarded ones as lost. Tests:
  `keep_all_max_samples_per_instance_discards_the_oldest_when_best_effort`,
  `max_instances_rejects_when_best_effort`.

- **SAMPLE_LOST counts the samples a reader never gets** (DDS 1.4
  §2.2.4.1). A BEST_EFFORT reader that stepped over a gap and a RELIABLE
  reader whose writer's HEARTBEAT `firstSN` passed changes it never
  received counted nothing: SAMPLE_LOST held only what a departed writer
  left missing, and a sample lost in transit showed in no status. What
  came before the first sample a reader took from a writer is not
  counted; a reader that joined late was never sent it. Tests:
  `a_best_effort_reader_counts_the_samples_a_gap_lost`,
  `a_reliable_reader_counts_the_changes_its_writer_dropped`,
  `samples_a_best_effort_reader_steps_over_are_sample_lost`.

- **A PAD or INFO_TS with `octetsToNextHeader` 0 does not end the
  message.** DDSI-RTPS 2.5 §9.4.5.1.3 makes a zero length mean "to the
  end of the message" for every submessage "other than PAD or INFO_TS".
  An INFO_TS with the invalidate flag has no body; read as the last
  submessage, everything after it in the datagram was taken for its body
  and lost. Test:
  `an_info_ts_without_a_body_is_not_the_last_submessage`.

- **A DATA whose inline QoS holds a PID_IGNORE is read from the right
  octets.** The length of the inline QoS was taken from the parsed list
  encoded again, which leaves out the skipped PID_IGNORE parameter
  (DDSI-RTPS 2.5 §9.6.2.2.1): the serializedPayload started that many
  octets early and the sample decoded from the wrong octets. The parser's
  own count is used now, as DATA_FRAG already did.
  Test: `a_pid_ignore_in_the_inline_qos_does_not_move_the_payload`.

- **A live DataReader's `on_data_available` is called when samples
  arrive.** It was called only from `DataReader::wait_for_data`, when the
  application itself waited; a reader with a listener and no wait heard
  nothing, and no test covered it — the listener tests run offline and
  push samples by hand. Measured on the Linux test host, `zerodds_perf
  sub` taking in its listener read 957 samples of a 13 million sample
  stream. The receive path now signals each run of samples it hands a
  reader whose chain has a DATA_AVAILABLE or DATA_ON_READERS listener, and
  the listener dispatcher's thread calls the listener in a pass of its own
  that runs no other status poll (DDS 1.4 §2.2.4.1). A listener set after
  samples arrived hears of them. `wait_for_data` no longer calls the
  listener too, and blocked WaitSets are told once per run instead of once
  per sample. Tests: `crates/dcps/tests/data_available_live.rs`.

- **SPDP multicast went out, and was heard, on one interface only.** The
  SPDP group was joined, and SPDP sent, on the interface the kernel picks by
  route; on a host with a LAN and a container bridge that was the LAN.
  Measured on the CI runner, domain 231, one participant in a container on
  the default bridge and one in a container on the host network: 0 samples
  in either direction, where Fast DDS (`rmw_fastrtps_cpp`, Rolling) found
  its peer both ways; with the host side pinned to the bridge
  (`ZERODDS_INTERFACE`), 2 492 and 680. The group is now joined on every
  eligible interface and SPDP goes out through one sender per interface
  (`IP_MULTICAST_IF`); a join or a sender that fails is skipped, the event
  `discovery.spdp_multicast.interfaces` names what was joined, and a pinned
  `transport.interface` keeps its one interface. Same measurement after:
  5 749 and 468. No multicast arrives between the CI runner and the Linux
  test host with either build, so the LAN direction rests on
  `udp_transport::tests::a_group_joined_on_every_interface_hears_a_sender_on_each`
  and not on a run between hosts.

- **A RELIABLE reader lost the samples it held for want of room when their
  writer left.** A sample past the DataReader's room stays in the RTPS
  reader's receive cache, received and acknowledged; removing the writer's
  proxy removed that cache. A writer process that ended after
  `wait_for_acknowledgments` returned therefore took up to a receive cache
  of samples with it: `zerodds_perf`, RELIABLE KEEP_ALL, `max_samples`
  100 000, a reader that takes every 3 s, 10 s of writing on the Linux test host —
  400 001 of 485 249 samples arrived. `ReliableReader::depart_writer_proxy`
  keeps the departed writer's receive state until the consumer has taken
  what it holds; a change missing in front of a held sample can no longer
  arrive and counts as SAMPLE_LOST (DDS 1.4 §2.2.4.1), and the DataReader
  learns of the departure (§2.2.2.5.1, NOT_ALIVE_NO_WRITERS) after the last
  held sample. Same run since: 485 761 of 485 761, 777 966 of 777 966 with
  20 s and 1 029 669 of 1 029 669 with 30 s of writing.
  `reliable_e2e::e2e_a_slow_consumer_gets_every_sample_in_order` takes
  27 000 of 30 000 with the old removal and all with the new one.

- **After a KEEP_ALL reader overflowed, what it had not acknowledged came
  back at about 2 560 samples a second.** The writer repairs only what an
  ACKNACK names, at most one `SequenceNumberSet` of 256 (DDSI-RTPS 2.5
  §9.4.2.6), and the reader asks again only in response to a HEARTBEAT
  (§8.4.2.3), 10 a second: measured 7 680 samples per 3 s take. A repair of
  a full set now carries a HEARTBEAT, so the next set is asked for a round
  trip later; a reader whose receive cache is full of samples the consumer
  has not taken holds its ACKNACK back until it takes (§8.4.2.3, "only if
  the Reader can accommodate these missing samples in its cache") and then
  names no more than it has room for. Before, 30 s of writing delivered
  455 690 of 503 835 samples in 67 s; now each 3 s take is a full 100 000.

- **A full receive cache refused the change that would have let it drain.**
  A KEEP_ALL receive cache full of changes behind a missing one refused the
  missing one when it was repaired, so nothing behind it was delivered
  again. The cache now gives up its highest change, which is MISSING again
  and asked for later
  (`reliable_reader::tests::a_full_cache_takes_the_change_in_front_of_what_it_holds`).

- **A status read while the listener thread looked at it could stay
  flagged.** The twelve `get_*_status` getters cleared the
  StatusChangedFlag and then took the status; the listener thread's look
  could see the status unread before the take and set the flag after the
  clear (DDS 1.4 §2.2.4.1 resets it on the read). Since `7aff265c730`
  `status_reads::a_status_change_raises_the_flag_and_the_read_lowers_it`
  failed in 6 of 80 runs on the Linux test host and failed the nightly of 2026-10-07;
  0 of 80 before. The getters now take and then clear, and a look checks
  the status again after it sets the flag: 0 failing tests in 200 runs of
  the whole binary, against 10 in 200 before.

- **The IDL load of the generated wire probes refused a declaration named
  like its scope in every dialect.** `wireprobe-zerodds-gen`'s copy of the
  lowering call did not pass `name_of_the_enclosing_scope`, so Fast DDS,
  RTI and both ROS dialects, which take `resolve-module-named-as-type`
  (IDL 4.2 §7.5.2), were answered with a refusal; measured as 140 slots
  of the C++ column against the Rust column's octets. The Ada and Ada 83
  copies had the same gap and also threw away the resolve report, which
  a reference that resolves to nothing passes silently; both now refuse
  an unresolved model as the shared copy does.
- **The spatial bridge forwarded a sample to nobody when its writer had
  not been discovered yet.** Both bridge writers were RELIABLE,
  KEEP_LAST(10), VOLATILE, so a pose the pump converted before the writer
  on the far side had a matched reader was gone: a VOLATILE writer keeps
  no sample for a reader that matches later (DDS 1.4 §2.2.3.4). Measured
  against a ROS 2 Jazzy node with `rmw_zerodds_cpp` (Linux test host, the
  `rmw-spatial-bridge` example): `ros_to_dds`, one run of three delivered
  59 of 60 poses with the first missing; `dds_to_ros`, one run of 13
  delivered 57 of 58, again without the first. Both writers offer TRANSIENT_LOCAL now, with the
  KEEP_LAST(10) they had, so a reader joining late is served the last ten.
  The bridge's readers stay VOLATILE: a reader requesting TRANSIENT_LOCAL
  matches no VOLATILE publisher (§2.2.3, table "QoS compatibility",
  DURABILITY RxO), and ROS publishers are VOLATILE unless the application
  says otherwise. Both directions in-process, with the VOLATILE case that
  keeps the TRANSIENT_LOCAL one honest
  (`crates/rmw-zerodds-shim/tests/spatial_bridge_e2e.rs`).
- **A VOLATILE reader was served samples written before it matched.** The
  late-joiner history was suppressed on the writer's own durability alone,
  on both delivery paths: a reader in the writer's own runtime got every
  retained sample of a TRANSIENT_LOCAL writer whatever it had requested,
  and over the wire the same held for a remote reader — a ROS subscription
  on its default profile included. A VOLATILE reader never receives
  samples written before it matched (DDS 1.4 §2.2.3.4). The pair still
  matches (offered TRANSIENT_LOCAL satisfies a requested VOLATILE,
  §2.2.3 table "QoS compatibility") and the samples written from the
  match on still arrive; only the history is declined now, decided on the
  reader's requested durability on both paths
  (`crates/dcps/tests/transient_local_durability.rs`).

- **A full RELIABLE KEEP_ALL reader holds its writer back.** A DataReader
  whose RESOURCE_LIMITS bound it took every sample the runtime received
  onto its channel, and RTPS acknowledged each at once, so a KEEP_ALL
  writer with finite RESOURCE_LIMITS never blocked and the reader held
  whatever the writer sent (DDS 1.4 §2.2.3.14, §2.2.2.4.2.11). The runtime
  now hands such a reader no more than its limit and one sample, which the
  reader refuses and reports in SAMPLE_REJECTED. The rest waits in the
  RTPS receive cache, capped at the reader's limit per writer, and what
  does not fit there is not acknowledged. A writer in the reader's own
  runtime waits for the reader's room as it waits for its own. Measured
  with a reader in a second participant, `max_samples` 4, writer
  `max_samples` 8: the writer's write times out after at most 64 samples
  and every sample it placed arrives, in order
  (`crates/dcps/tests/reader_room_backpressure.rs`). With `zerodds_perf`,
  `max_samples` 100 000 on both sides, a reader that takes every 3 s and
  30 s of writing: before, the writer wrote 2 097 805 samples without
  blocking and the reader's resident set peaked at 1.61 GB; now the writer
  waits and writes 648 629, the reader peaks at 393 MB, and every sample
  arrives in both. Throughput with a reader that keeps up is unchanged:
  68.8 kS/s median on the Linux test host (69–70 before).
- **The Rust codec writes a member id past 16 bits whole.** The plan's
  16-bit parameter id saturates at `u16::MAX` for such a member, and
  `rust_codec` handed it to `write_pid_extended`: a `@hashid` member of a
  PL_CDR1 type went out as member 65535 (XTypes 1.3 §7.4.1.2.2). The
  extended header takes `member_id` now. Six corpus cases change their
  generated Rust under `--encoding pl-cdr1`.
- **Rust's codec under `--dialect rti` frames a nested `@mutable` type by
  the sample it is in**, as the 20 languages on the shared walk do since
  `9243765fe90`: each encoder body takes the sample's decision and the
  public `encode` resolves it from its root (`LayoutKey::for_sample`). Over
  the 421-file corpus the generated Rust is byte-identical under
  `--dialect cyclone` and `fastdds`; under `rti` with `pl-cdr1` 420 files
  gain the per-sample body and no decoder changes. Held by two compiled
  and run tests against the reflective encoder and decoder
  (`tools/idlc/tests/dialect_byte_equality.rs`).
- **A wide gap no longer stops the RELIABLE repair.** An ACKNACK's
  `SequenceNumberSet` took the span of the missing list as `numBits`; with
  received samples between the missing ones it reached 1168 bits, and every
  receiver, this one included, refuses more than 256 (DDSI-RTPS 2.5
  §9.4.2.6). The writer never learned what was missing: with the reader
  under load, 24 603 of 120 393 samples arrived and the following 20 s held
  HEARTBEAT/ACKNACK pairs and no repair. The set is cut at 256 bits now, as
  the fragment set already was; under the same load 366 956 of 366 956 and
  418 806 of 418 806 arrived. This was the loss the throughput gate's CI
  runs reported. `zerodds_perf`'s writer now also waits for its
  acknowledgments before it leaves, and the gate's reader runs 30 s past it.
- **Generated codecs under `--dialect rti` frame a nested `@mutable`
  type by the sample it is in**, the short PL_CDR1 header below RTI's step
  and `PID_EXTENDED` above it, in the 20 languages on the shared walk
  (`crates/lang-rules/src/emit/encode.rs`). Held by a generated-C test
  against the reflective encoder and by the three-column gate, whose two
  recursive-case exemptions are retired. Rust's `rust_codec` still writes
  the short form.
- **The full three-column tier runs in CI** (`three-column-gate-full`,
  444 s, green) and reads its matrix back.
- **A RELIABLE sample RESOURCE_LIMITS refuses is held back, not
  dropped.** The throughput gate's first CI run lost 60 098 of 904 814
  samples under RELIABLE KEEP_ALL. The reader drains its channel on
  `take`; what the cache could not admit was counted in SAMPLE_REJECTED
  and dropped after the RTPS layer had acknowledged it, so no writer
  sent it again. It now waits, with everything after it and in arrival
  order, for the next ingest (DDS 1.4 §2.2.4.1: "a rejected sample may
  be accepted in the future"). Measured with a reader that takes every
  3 s and `max_samples` 100 000: before 300 000 of 680 100 samples
  arrived, now 523 273 of 523 273.
- **Every endpoint SDK writes `double`, DHEADER-framed and `@mutable`
  samples as the Rust column does.** Measured with
  `wireprobe-endpoint-corpus` over `primitive-mixed`, `struct-appendable`
  and `struct-mutable` in all ten configurations: 30 of 30 cells the same
  in each of the 17 SDKs. Four had not built the generated program — the
  generator spelled `Pid`, `emheaderBegin`, the length code and Swift's
  `pidBegin` labels otherwise than kotlin, nim, swift and zig declare
  them.
- **`transport.same_host_shm` follows the build.** It defaulted to `true`
  in every build, and `zerodds-dcps` does not carry `same-host-shm` by
  default: such a build sent every same-host sample over UDP under a
  setting that said shared memory. Measured, two processes, 1 kB RELIABLE
  for 5 s: without the feature 301 677 samples in 301 794 UDP datagrams,
  with it 512 946 samples and 1 033 datagrams (the ring-full fallbacks
  `same_host_shm_udp_fallbacks` counts). The default is now the feature,
  and `true` without it makes `DcpsRuntime::start` refuse.
- **`zerodds-rtps` builds without `std` again.** The DCPSTopic sample's
  module lacked the `alloc` gate its neighbours carry
  (`tools/no-std-claims-gate.sh`, `thumbv7em-none-eabihf`).
- **The rmw package script finds the repository root** (it read
  `packaging/Cargo.toml`), the staged-tree guard no longer reads a quoted
  word in a comment of the member list as a member, and `xrce-agent`'s
  test-only import moved into the tests.

- **A participant whose `PID_DOMAIN_ID` names another domain is not
  discovered.** `spdp_announced` compared the domain tag and never the
  domain id it parsed, so a beacon of another domain that reached a
  socket was taken: the participant answered it and sent SEDP to that
  domain's ports, as in the recorded capture of a domain-122 participant
  writing to 7416. Cyclone DDS 11.0.1 ignores such a participant the
  same way (`ddsi_discovery_spdp.c:573`); an absent `PID_DOMAIN_ID` is
  the receiver's own domain. `DcpsRuntime::ignored_spdp_samples` counts
  what was ignored for another domain id or tag. How the foreign beacon
  reached the socket is not reproduced.
- **A status change reaches its listener once.** The listener thread and
  a `get_*_status` caller both read the StatusChangedFlag before either
  acknowledged it and both called the listener:
  `on_sample_rejected_listener_fires` saw two calls for one rejection in
  4 of 8 runs on the Linux test host. One look at a status runs at a time
  per entity now, and a change that arrives during a callback is handed
  over after it. 100 runs of both listener tests, 0 failed.
- **A `get_*_status` between a listener's look and its acknowledgement
  is not taken off twice.** The read reset the change fields and the
  acknowledgement subtracted the reported changes again, leaving
  `total_count_change` at -1, which is unread and handed the listener a
  second, negative change. `StatusLedger` counts its reads and an
  acknowledgement takes nothing off when a read came between
  (`a_read_between_the_look_and_the_acknowledgement_is_not_taken_off_twice`).
- **The HDDS dump refuses a type handle that does not resolve** instead
  of skipping it, and its tests read the field forms the emitter writes.
- **The ten endpoint renderers hand `put_f32` the corpus decimal**, not a
  value rounded through `f64` first (`wireprobe-endpoint-gen`,
  `surface_and_renderers_agree`).

- **Two gates against classes of defects.** The silent-drop guard
  watches every crate for a list or buffer cut to the caller's capacity
  (`capacity_clip`). The nightly runs the C# binding's smoke, which ran in
  no pipeline and was red on main (its status check read a reader that a
  match could make live), and `tools/perf-gate/run.sh`, a RELIABLE KEEP_ALL
  throughput cell that fails on a lost sample and below a floor.

- **A RELIABLE writer with RESOURCE_LIMITS walked its whole history on
  every write.** `HistoryCache::instance_len`, asked by the RESOURCE_LIMITS
  check since fc3b5ae4ba3, and the KEEP_LAST per-instance eviction counted
  an instance by scanning every change. The cache keeps an index per
  instance now. Bisected and measured on the Linux test host with
  `zerodds_perf`, RELIABLE KEEP_ALL, 1 kB: 72 kS/s before that commit, 42
  after it, 67–69 with the index; no sample lost in any run.
- **DDS-XRCE `CREATE_CLIENT` carries the typed `CLIENT_Representation`**
  in `crates/xrce`, not opaque bytes.

- **The C API reports the total length of every list it copies.** Seven
  functions wrote `min(len, cap)` entries and set `*out_count` to that, so a
  caller with too small a buffer silently got a shorter list. They now write
  `min(len, cap)` entries, set `*out_count` to the total and return
  `ZERODDS_OUT_OF_RESOURCES` when `len > cap`; `cap == 0` with a NULL buffer
  asks for the length (`docs/specs/zerodds-c-api-1.0.md` §2.8). The C++ and
  C# callers retry with the reported total.

- **An SEDP sample that does not decode no longer takes its datagram's
  other events with it.** `handle_sedp_datagram` dropped every event of a
  datagram in which one publication, subscription or topic sample failed
  to decode, without a word, and the reliable reader had already taken
  those samples. Each such sample is now refused on its own
  (`SedpEvents::refused`, by writer GUID) and counted
  (`DcpsRuntime::refused_sedp_samples`); a datagram that is not RTPS at
  all is counted in `refused_sedp_datagrams`.

- **The annotation TypeObjects are the ones DDS-XTypes 1.3 Annex B
  declares.** `MinimalAnnotationType`/`CompleteAnnotationType` carried a
  `member_id` Annex B does not have, the full name where the minimal form
  has a `name_hash`, a `CompleteTypeDetail` where the complete header has
  `annotation_name` alone, the default value as length-prefixed bytes, no
  `DHEADER` on the appendable parameter and header structs, and the
  parameters in declaration order instead of by name hash / name. The
  `EquivalenceHash` of an annotation type changes with it; no other kind's.

- **A user-declared annotation reaches the `TypeObject`
  (DDS-XTypes 1.3 §7.3.4.3, Annex B).** An application of an
  `@annotation` in a file lowered to nothing on the wire: `from_ast`
  wrote `ann_custom` absent wherever one appeared, so a `@Unit("m")` a
  reader was told nothing about, and `to_ast` read none back. Both halves
  are in place now. `from_ast` writes an `AppliedAnnotation` whose
  `annotation_typeid` is the `EK_COMPLETE` hash of that declaration's own
  `CompleteTypeObject` (Table 29's `TK_ANNOTATION` row, which Annex B's
  `TypeIdentifier` union has no case for — projector #10338 §B9),
  with one `AppliedAnnotationParameter` per parameter given, each named by
  its `NameHash` and holding the value in its declared kind, both sequences
  in the order §7.3.4.5 requires. `to_ast` looks the hash up in the
  registry, rebuilds the declaration from the `CompleteAnnotationType`
  there — its qualified name, its parameters, their defaults — and puts
  the application back on `Facets::annotations`. Every position that has
  an `ann_custom` is read: a `CompleteTypeDetail`, a
  `CompleteMemberDetail`, a `CompleteDiscriminatorMember`, a
  `CompleteAliasBody`, a `CompleteCollectionElement`, an enumeration
  literal, a bitmask flag and a bitfield.

  **BREAKING:** the `COMPLETE` hash of any type or member that carries an
  applied annotation changes, because `ann_custom` is in the object it is
  hashed over. §7.3.4.4 leaves user-defined annotations out of the
  `MINIMAL` form, so no minimal hash changes and assignability is
  unaffected.

  `register_all` files every `@annotation` declaration's two objects under
  their hashes, and `dependency_type_objects` returns the declarations a
  type's closure applies — an `annotation_typeid` **is** a hash reference,
  and an endpoint that served the annotated type without the annotation
  would announce a dependency it cannot answer for (§7.6.3.3.4). An
  annotation the file does not declare is still ignored, which is IDL 4.2
  §7.4.15.4.2's own instruction: there is no declaration to hash. A
  declaration the model cannot build — a `wchar` parameter has no
  `AnnotationParameterValue` case — is refused by name rather than
  producing a member with the application quietly missing.
- **IDL 4.2: the 26 constructs both code generators emitted and no
  committed `.idl` contained have a fixture each**
  (`tools/idlc/tests/idl-4.2-gaps/`, swept by
  `tools/idlc/tests/idl_4_2_gaps.rs`); section D of the gap page is empty.

- **The c, cpp, java, python, rust and typescript endpoint SDKs refuse a
  sample the XRCE WRITE_DATA frame cannot describe.** Its
  `submessage_length` is sixteen bits; a body (`BaseObjectRequest` plus
  sample) above 0xFFFF was framed with a truncated length (cpp, python),
  saturated to 0xFFFF (rust `reliable`) or panicked (rust). Each now
  refuses — `std::length_error`, `ValueError`, `FrameError::BodyTooLarge` —
  and no caller hands a refused frame to the transport. The other fifteen
  SDKs did so already.

- **`--dialect rti` writes RTI's PL_CDR1 header form in a large sample**
  (`08ae1d7161f`). RTI Connext 7.7 gives `PID_EXTENDED` to every member
  whose type is not a primitive or an enumeration once the sample's type
  can exceed what a short parameter header states — nested types and
  `@optional` members included, a recursive type always. Measured on
  rtiddsgen's type support at six steps; the reflective encoder and
  decoder decide the form for the sample's type
  (`LayoutKey::for_sample`). `--dialect rti` now reproduces all 1090 rows
  RTI wrote in the interop corpus. Generated encoders under
  `--dialect rti` still write the short form there.

- **CORBA: a ZeroDDS server's `wstring` and CosNaming's exceptions reach
  omniORB, TAO and JacORB.** A generated skeleton writes a reply's
  `wstring` with its byte-order mark (omniORB and TAO read the unmarked
  little-endian units wrong). An exception, type or constant declared in
  an interface or value type is named through it, so
  `CosNaming::NamingContext::NotFound` has the repository id the three
  ORBs raise and expect. **Migration:** a declaration in an interface or
  value type is found as `Scope::Interface::Name`, no longer as
  `Scope::Name`; an AST snapshot is format 4.

- **A reliable writer with nothing written answers a reader that keeps
  asking.** An OpenDDS reader stayed unmatched for 25 s in 2 of 30 runs:
  the writer's one handshake HEARTBEAT reached it before it held the
  writer, and its preemptive ACKNACK closed the handshake. An ACKNACK a
  heartbeat period after the last HEARTBEAT reopens it (`9c1d99a0a42`);
  60 of 60 runs matched.

- **The merge pipeline checks what a long push changed.** A push of more
  commits than the clone depth left the diff base outside the clone, and
  the lane planned the push as no change; it fetches the base now.

- **`zerodds_xcdr2.h` and `zerodds.h` compile in one translation unit.**
  The typed-dispatch header declared the typed functions a second time
  over a struct of its own; it names `zerodds.h`'s `zerodds_ZeroDdsTypeSupport`
  as `zerodds_typesupport_t` now and adds the `ZERODDS_TS_*` status values
  and the representation byte's `ZERODDS_TS_REPR_BIG_ENDIAN` bit.
  **Migration (C):** code that defined a table as `struct
  zerodds_typesupport_s` names `zerodds_typesupport_t` instead.

- **The typed C path keeps the byte order, the key and the framing.**
  `zerodds_reader_take_typed` read a big-endian sample as little-endian;
  it hands `decode_repr` the order, and a table with only `decode` answers
  UNSUPPORTED for one. `zerodds_writer_write_typed` wrote a keyed type
  without its KeyHash, and under the writer's default FINAL framing; it
  writes the KeyHash and sets the framing from the table.

- **A status listener hears a change made before it was set.** A match
  that discovery made before `set_listener` was consumed by the listener
  path with no listener attached and reached none; a change stays unread
  until a listener or a `get_*_status` takes it, and `set_listener` runs
  the listeners once (`01565bd5896`, `19f87ff5151`). An acknowledgement no
  longer resets the StatusChangedFlag over a change made after the
  listener's look.

- **An older SEDP announcement no longer overwrites a newer one from a
  peer in the same process** (`4553fd2598c`, `5cc7b7483a6`). A reader's
  changed QoS came back as the old one under load, and its writer matched
  it again.

- **A model node's source range is a range of its file**
  (`3f20f7a41d2`). A node lowered from a preprocessed file held an offset
  into the parser's tree, which omits the expanded text's token
  separators; lint findings and diagnostics raised on the model pointed
  at the wrong declaration. `Parse::source_span` is new.

- **A Rust union's enumeration discriminator crosses the wire through
  the `EnumeratorValue` axis** (`941c83666e3`); it wrote and read the
  declared value under every setting.

- **TRANSPORT_PRIORITY reaches the wire** (DDS 1.4 §2.2.3.15). A
  writer's datagrams go out with the value as the IPv4 TOS octet or the
  IPv6 Traffic Class (1 to 255), a reader that expects in-line QoS gets
  `PID_TRANSPORT_PRIORITY`, and `set_qos` changes it; the value stayed in
  the DCPS QoS before. `Transport` has `send_with_priority`.

- **The C API's QoS reaches the runtime.** `zerodds_dw_set_qos` and
  `zerodds_dr_set_qos` stored the QoS in the handle and stopped; they
  announce a changeable policy and refuse an immutable one with
  `ZERODDS_IMMUTABLE_POLICY`. A C writer's LATENCY_BUDGET and
  DESTINATION_ORDER and a C reader's TIME_BASED_FILTER, LATENCY_BUDGET,
  DESTINATION_ORDER and TYPE_CONSISTENCY_ENFORCEMENT were dropped at the
  creation; a C reader's TIME_BASED_FILTER filters now. **Migration (C):**
  a `set_qos` that changes an immutable policy fails; set it at the
  creation.

- **A duration rounds to the nearest nanosecond.** Every conversion
  between the 2^-32 s fraction of `Duration_t`/`Time_t` and nanoseconds
  cut: a C `set_qos` of 300 ms read back as 299 999 999 ns, a written
  source timestamp came back one nanosecond early, and the AMQP, CORBA,
  gRPC and WebSocket bridges translated a 300 ms deadline as 299 ms.
  `zerodds_qos::Duration` has `from_sec_nanosec`, `to_sec_nanosec`,
  `fraction_of_nanosec` and `to_millis`, all rounding; `from_millis`,
  `from_micros` and `to_nanos` round as well, and every whole nanosecond
  survives the way there and back.

- **DEADLINE is watched per instance** (DDS 1.4 §2.2.3.7, §2.2.4.1). A
  writer of two instances that updated one missed nothing, and a reader
  that never received a sample missed deadlines from its creation; now
  each instance has its period, an instance leaves with its dispose or
  unregister, and OFFERED_/REQUESTED_DEADLINE_MISSED name the instance in
  `last_instance_handle` (Rust and C), which stayed NIL.

- **`wait_for_historical_data` waits for the history** (DDS 1.4
  §2.2.2.5.3). `DataReader::wait_for_historical_data` is new; it and
  `zerodds_dr_wait_for_historical_data` block until every reliable
  matched writer's announced history has arrived, or answer TIMEOUT. The
  C function answered OK at once for every reader.

- **A StatusCondition triggers on what changed** (DDS 1.4 §2.2.2.1.6,
  §2.2.4.1). In Rust DATA_AVAILABLE and DATA_ON_READERS are up while a
  reader holds data not read yet; no flag was set for them. In C the
  StatusCondition answered `enabled_statuses != 0`, so a WaitSet holding
  one returned at once; it now reads the flags of its writer, reader,
  topic or subscriber.

- **The communication statuses can be read, and a read resets them**
  (DDS 1.4 §2.2.2.4.2, §2.2.2.5.3, §2.2.4.1). `DataWriter` and
  `DataReader` have the ten `get_*_status` operations, `Topic` has
  `get_inconsistent_topic_status`; a read or a listener call takes the
  change fields and resets the StatusChangedFlag, which no status set
  before, so a StatusCondition never triggered on one. PUBLICATION_ and
  SUBSCRIPTION_MATCHED count every endpoint that ever matched and name
  the last that joined or left; `total_count` was the larger of the last
  and the current count. The C API wrote the match count into both counts,
  0 into every change field and NIL into every handle, and zeros for
  INCONSISTENT_TOPIC; the Python bindings did the same. Both hand the
  real record through. `DataWriter::get_publisher` and
  `DataReader::get_subscriber` are new. **Migration (Rust):**
  `get_liveliness_changed_status` returns a `Result` (NOT_ENABLED before
  `enable`). **Migration (Python):** the status methods raise on a
  disabled entity.

- **A writer's matched subscriptions and a reader's matched publications
  have their data** (DDS 1.4 §2.2.2.4.2, §2.2.2.5.3). Rust had the count
  alone; `DataWriter::matched_subscriptions`/`matched_subscription_data`
  and `DataReader::matched_publications`/`matched_publication_data` are
  new, and C++ has `dds::pub::matched_subscription_data` and
  `dds::sub::matched_publication_data` with `BuiltinTopic.hpp`'s classes
  holding every policy. The C API looked a handle up in the builtin
  reader, which holds discovered endpoints only: a handle
  `get_matched_subscriptions` listed for a reader of the same participant
  answered NO_DATA, and a discovered reader the writer was not matched
  with answered with data. A handle with no match is BAD_PARAMETER.
  **Migration (C):** test for `ZERODDS_BAD_PARAMETER` where the code
  tested for `ZERODDS_NO_DATA`.

- **A model node names the file it was written in.** Its `SourceFacet`
  held a range of the expanded text under the unit's path and no macro
  chain; a reader of a node's source pointed into the wrong file or line.
  The composer now gives each node its file, the range in that file and
  the macros that wrote it (`MacroExpansion::path` is new), and an
  unresolved name is reported where it is written instead of at offset 0.

- **`zerodds-idlc format` lays out a file with a function-like macro
  call.** It refused one: it checked the source before the preprocessor,
  where `TWICE(3)` is no IDL syntax, while `check` accepted the file after
  expansion. `format` now decides validity as `check` does and lays the
  text out over the source's tokens; the call stays as written.

- **A Rust union keeps its discriminator.** The Rust column's union enum
  held one variant per case and no discriminator: a value read under the
  second label of a case, or under any value the `default:` case takes,
  went out again under the first label or under a value of the column's
  choosing; a discriminator selecting no member had no value and was
  refused on read; and a `boolean` or `char` discriminator was written as
  an integer (`w.write_bool(1)`, `w.write_char(97)`), which `rustc`
  refuses. A variant whose case does not fix the discriminator carries it
  ahead of the member, `_NoMember(<discriminator>)` holds one that selects
  no member, and an encode refuses a pairing the type does not allow.
  **Migration (Rust):** such variants take the discriminator as their
  first field, `U::N(7, value)`; a union without `default:` has the extra
  variant.

- **An entity created disabled is not discovered before its `enable`**
  (`a72a554f2a5`, `312e9a97949`). DDS 1.4 §2.2.2.1.1.7: a DataWriter or
  DataReader is registered with the runtime and announced at its first
  `enable`, with the QoS it has then; a participant its factory created
  disabled sends no SPDP before. `enable` with a disabled factory returns
  PRECONDITION_NOT_MET, a factory's `enable` enables what it created when
  its ENTITY_FACTORY says so, and data operations of a disabled endpoint
  return NOT_ENABLED. A participant's `set_qos` of USER_DATA goes out in
  the SPDP beacon.

- **The DCPSPublication and DCPSSubscription samples carry every policy**
  (`fe3fa5c5a4e`, `c34d466e5db`). DDS 1.4 §2.2.5: each member as its QoS
  policy, in Rust and in the C API's matched publication and subscription
  data; they held four kinds and three durations in whole seconds, and no
  USER_DATA, TOPIC_DATA, GROUP_DATA, LATENCY_BUDGET, DESTINATION_ORDER or
  PRESENTATION. **Migration (C):** the struct members changed; release a
  filled struct with `zerodds_publication_builtin_topic_data_free` or
  `zerodds_subscription_builtin_topic_data_free`, which frees the names
  as well.

- **A subscription announces its TIME_BASED_FILTER** (`e1041b4e842`),
  `PID_TIME_BASED_FILTER` in SEDP (DDS 1.4 §2.2.5).

- **`ros2 topic info -v` shows durations as set** (`2017519c67f`). The
  endpoint info carried whole seconds: a 150 ms deadline read as 0 s and
  a remote INFINITE as 2147483647 s.

- **A `set_qos` once enabled is announced and decides the pairs again**
  (`591e3e38505`). DataWriter, DataReader, Publisher, Subscriber and
  Topic hand the changeable policies (DDS 1.4 §2.2.3) to the runtime;
  the endpoint announces again, and a matched pair is held to the
  latest announcement of either side by the rules of a first match. A
  Topic's TOPIC_DATA reaches the endpoints that set none of their own.
  A matched writer's new OWNERSHIP_STRENGTH and LIFESPAN reach the
  reader. OFFERED_ and REQUESTED_INCOMPATIBLE_QOS count a remote
  endpoint once per policy, not once per matching pass.
  `Publisher::copy_from_topic_qos` copies every shared policy, not
  DURABILITY and RELIABILITY alone. Changing DURABILITY_SERVICE,
  DESTINATION_ORDER or PRESENTATION on an enabled endpoint, PRESENTATION
  on an enabled group and the Changeable=NO topic policies is refused.

- **A diagnostic is placed in the file it points at** (`70ac19a8b05`).
  Spans were offsets into the preprocessor's output and were read as
  line and column of the unit as written; comments above an error moved
  it, and an error in an included file was printed against the unit.
  `zerodds-idlc` prints the file and position the diagnostic names and
  `zerodds-build` prefixes each message with `file:line:column`.

- **A `@mutable` type on an `@optional` cycle over two types is planned**
  (`e3ef9a95346`). The EMHEADER's length code planned the member's type
  outside the `@optional` barrier and reported IDL0014.

- **A snapshot keeps a constant's type and an unresolved reference's
  key** (`c5910638396`). The constant's type was not written at all.

- **A member on a type cycle is held behind an indirection**
  (`7ed0d6c547e`) in the C++, Rust, D, Zig, Nim and Swift columns, as an
  `@external` one is; a C default that needs storage takes the reader.

- **A `ParticipantGenericMessage` under `CDR_BE` is read**
  (`3918f83dbed`); it was refused.

- **`cargo deny` duplicate `md-5`** (`65145a60731`): `security-pki` uses
  0.11, the version the rest of the tree has.

- **Generated Rust passes clippy without allowances** (`b620eed7ac1`).
  `unit_arg`, `derivable_impls`, and on a `@mutable` decode
  `collapsible_else_if`, `manual_unwrap_or` and
  `manual_unwrap_or_default` fired in every crate that included the
  text — 214 in `tools/omg-xtypes-main`. The four consumers dropped their
  allowances.

- **`tools/wireprobe/endpoint-number-surface` measured nothing for seven
  columns and exited 0** (`baaee669ff7`). Writer constructors had grown
  an argument, two columns had no emitter, the Ada `use type` clause was
  never written. A control `put_u16(1)` per binding now fails the run when
  the probe's own program breaks, and `endpoints-gate` runs it. Measured:
  all seventeen bindings refuse `put_u16(70000)`.

- **The Java RPC PSM test ran nowhere with a JDK** (`7736a7947fe`). It
  passed in `test:` without measuring; `endpoints-java-async` runs it with
  `ZERODDS_REQUIRE_JDK=1`.

- **Kotlin: generated code that did not compile, and `long double` values
  written wrong** (`98b68a603ae`, `85f5dff960c`, `51f1611c18d`). Measured on
  the Kotlin column of the matrix, recorded but never reported because the
  matrix's defect reader did not list the column: 1965 cells whose generated
  program did not compile in one direction or both (3237 defect rows), and 176 `long double` cells that wrote other
  values than every other column while reporting the write as done.
  `Float128.parse` halved a `BigDecimal` with Kotlin's `/`, which rounds to
  the dividend's scale (`-2.75` went out as `-2.76`), and wrote subnormals as
  zero; it now rounds the exact rational once, as the Java runtime does, and
  `toString` writes every digit. A decoded array's slots start with a value
  of their own form (`IntArray(0)`, `emptyArray<T>()`, `Float128.zero()`), a
  typedef of a plain value gets a function of its name that answers its
  zero, and the runtime's constants are written with their package where an
  IDL type of the same name shadows them.
- **F#: every bounded string and wstring was a compile error**
  (`35af67f88ae`). The codec writes bounds as `uint32` literals and
  `WriteStringBounded`/`WriteWstringBounded` took an `int`.

- **A durability-service restart never served a `--topic NAME` entry with no
  `type` override, so a late joiner got zero of the samples still on disk**
  (`eaf36de300f`, `a47414f1dba`, `546ed7aa060`, `bda02ce0d42`, `bd9f597b457`,
  `5eccbe704c1`, `2e56c405a9d`). Such an entry always resolved through
  `serve_discovered`, which calls `serve_typed` only once a writer's SEDP
  announcement arrives; on a restart with no application writer running,
  that wait never ends. Every `DurabilityStore` backend (in-memory, file,
  sqlite, lakehouse, postgres) now persists a topic's type name, keyedness
  and retention contract (`TopicMeta`) the moment it is first served, and
  `serve_if_stored` resumes serving it from that alone on the next run —
  before falling back to discovery for a genuinely new topic. Fixing this
  also surfaced a self-deadlock in the sqlite/lakehouse/postgres adapters:
  `cleanup()` held its connection/client lock while iterating rows of
  another statement, and the new contract lookup re-locked the same handle
  from inside that loop; `contract_for_conn`/`topic_meta_row_conn` now take
  an already-locked connection instead of re-locking it.

- **`zerodds-spy` did not build** (`427a342d9b5`). The coherent-set-end
  line formatted `Option<i64>` with `{}`, which `Option` does not
  implement; formatted with `{:?}` like the neighbouring lifecycle arm.

- **A RELIABLE stream lost samples permanently and without a trace**
  (`924342d75c0`). `ReliableReader::handle_data` marked the sequence number
  received and discarded the cache insert's result with `let _ =`. With a full
  proxy cache the number counted as received with no sample behind it, and the
  reader never asked again — one lost datagram could take several hundred
  later samples with it.

- **Every sample taken through the C API created an instance with a full
  payload copy that never went away** (`f5faadc9cbe`). Measured externally:
  258.4 MB in 545,265 live allocations after 613 s, 69 % of the process image,
  24.7 MiB/min. `payload_key_hash` hashes the whole payload, so on a keyless
  topic every sample was its own instance.

- **A reader received nothing after a writer restart** (#32, `fc86c9d2f4c`,
  `31d0cebe210`, `ba56dad5c96`). A restarted writer inherits its dead
  predecessor's unicast port; the reader keeps the dead proxy for the SPDP
  lease and sends both proxies' HEARTBEATs to that one port — 632 for the dead
  one announcing an empty range, 2 for the live one. Without `INFO_DST` the
  successor applies the dead proxy's range and the endpoints never match.
  The fix is scoping, and it had to be repaired twice more: a later
  `set_behaviour` reset the axis the constructor had set, and GAP, lifecycle
  DATA, single DATA and the DATA_FRAG paths were opening their datagram
  without it.

- **Every sample went to the same process twice** (`cb17648c134`) on a host
  with two IPv4 addresses. Measured with `strace -c`: 2.011 `sendto` per
  sample.

- **A reliable ZeroDDS reader rejected a Cyclone writer by RxO**
  (`71c8286ee95`). Both SEDP parsers ended the RELIABILITY parameter with
  `.unwrap_or_default()`, and the policy's default is the reader's
  (BEST_EFFORT) — while DDS 1.4 table 12 gives a DataWriter RELIABLE. Cyclone
  omits the parameter because it is the default.

- **A foreign vendor id was read, discarded and replaced with our own**
  (`52128b12557`) in three of four rewritten captures. **A vendor PID was read
  as ours** (`78b0b317d8b`): `PID_ZERODDS_TYPE_ID` is 0x8002, and DDSI-RTPS
  2.5 §9.6.2.2.1 gives that range to every vendor — RTI's announcement carries
  an 0x8002 with a different meaning, and both `ci-rti` cells matched nothing.

- **Cross-vendor type matching fell back to the topic type name** (#30,
  `a9a790d5473`, `8081dfc6a7e`). The `PID_TYPE_INFORMATION` blob was stored
  and never turned into a comparable `TypeIdentifier`, so the assignability
  guard never ran: a `@final`-against-`@appendable` conflict produced a match
  followed by a decode error, instead of a refusal at match time.

- **LIFESPAN expired only in the writer cache** (`6ef38c4250d`) and **instance
  end states never reached the reader** (`d586f258dc8`) — the OMG dds-rtps
  suite's `Test_Lifespan_0..7` and `Test_FinalInstanceState_0..2` were red.

- **Wildcard partitions never matched** (`1f61814288c`): partition names were
  compared for exact string equality, so a writer in `p1` never matched a
  reader in `p*`.

- **A WaitSet of ReadConditions ticked while idle** (`08caf769173`) — measured
  by a user at 226 trigger evaluations per 300 ms and reader with nothing
  arriving — and **`get_trigger_value` drained the channel on every
  evaluation** (`440416d3325`).

- **Multi-homed discovery (#27).** On a host with more than one interface (VPN,
  Docker, second NIC) ZeroDDS announced a single discovery locator resolved from
  the default-route source-address probe. When that interface differs from the
  one a peer shares, the announced unicast locator is unreachable: the peer
  discovers the participant over multicast (`discovered=1`) but never matches an
  endpoint (`matched=0`) and no data flows. Automatic mode now enumerates every
  eligible unicast interface (`if-addrs`) and announces **all** of them, so a
  peer on any shared segment finds a reachable locator. Metatraffic is fanned out
  to every de-duplicated usable peer locator (UDP cannot detect a dead
  destination). `ZERODDS_INTERFACE` keeps its deterministic single-interface
  behaviour. Multi-interface multicast join/TX is intentionally deferred —
  packet capture proved multicast was never the failing operation.

- **Wire-supplied lengths are capped before allocation** (`ac00e4cb8c8`) — a
  network-reachable denial of service in the OPC UA PubSub and AMQP paths.

- **Secured interoperation with Fast DDS.** A secured ZeroDDS participant
  announced the reliable secure SPDP endpoints and ran them only with
  `ZERODDS_SECURE_SPDP=1`; Fast DDS 3.6.1 authenticates and admits such a
  peer but matches its secure SEDP endpoints only after the participant
  data arrived on that channel, so no secured pair with Fast DDS matched.
  `security.secure_spdp` is on by default on every secured participant;
  the 13 governance profiles of the security deep matrix match ZeroDDS
  with Fast DDS in both directions, with EC identities (RSA is not needed).

- **Two secured ZeroDDS participants no longer flood each other.** The
  replier answered every handshake final after completion with its cached
  reply, and the initiator answered that with its final again: 143,262
  replies and 162,991 finals in one bench cell. The secure SPDP writer
  answered an ACKNACK that asked for nothing with DATA and a HEARTBEAT,
  which drew the next ACKNACK. Both crowded out discovery (no match, lost
  samples); a final after completion and an ACKNACK past the one sample
  now get no answer.

- **TCP user transport** (`f3b06241837`, `87c830bbedd`). The listener read
  one connection until it closed: a second peer's frames stayed unread and
  its send waited for ever on the handshake. Each connection is now read in
  a thread of its own; connect, handshake and a stalled write are bounded;
  `shutdown` closes the transport instead of waiting for every peer to
  disconnect. With several user transports, every TCP leg gets its accept
  worker.

- **Reliability** (`cd32ebf67b8`, `e9ca5bfdd9f`, `3de606317e1`, `084ae7aa499`):
  a reliable reader requests what a writer sent before the match, a writer
  with nothing written heartbeats a reliable reader until it answers, a GAP
  lets the next DATA through before any HEARTBEAT, and what a HEARTBEAT
  releases is delivered. `LIVELINESS` counts each matched writer
  (`ad1c1b43bd2`).

- **DataReader QoS on `take`/`read`**: `HISTORY`, `RESOURCE_LIMITS`,
  `TIME_BASED_FILTER` and `DESTINATION_ORDER` hold on every read path
  (`26f2c6b0c53`, `ae3e1e8de4d`, `729c7e33a96`); a `TRANSIENT_LOCAL` late
  joiner gets what the writer's `HISTORY` keeps (`f55afcdcd74`).

- **DDS-Security payloads**: a protected payload is padded to four bytes
  before encryption and a received one loses the padding its options word
  names (`2c32030d7b6`, `1b3b2c744f3`); remote endpoint permissions are
  enforced (DDS-Security 8.4.2.9.9/10, `7ccbbc23eed`).

- **Discovery**: every participant an SPDP datagram announces is
  discovered (`ddfe5702dde`); submessages are attributed by the receiver
  state in force, not the datagram header (`d4a4489dd0a`, `7cf44ef40cc`),
  which OpenSplice's bundled SEDP needs; `discovery.no_multicast` sends no
  multicast packet (`c5aa6d5ad6a`).

- **UDP**: a departed participant's connected sockets are closed
  (`ee3ec6ea4eb`), and a bound socket gets a send buffer that holds the
  largest datagram (`b59ae01f433`; macOS limits a datagram to 9216 bytes
  otherwise).

- **A vendor-specific parameter 0x8083 is not read as
  `PID_RELATED_SAMPLE_IDENTITY`** (DDS-RPC 1.0 §7.8.2, DDSI-RTPS 2.5
  §9.6.2.2.1; `1a30e3dd368`). `inline_qos::find_related_sample_identity`
  cleared the vendor bit as well as the must-understand bit, so
  `0x8083` read as DDS-RPC's `0x0083`. It masks the must-understand bit
  only.

- **C++ DDS-RPC: a reply with a remote exception code no longer hides the
  replies behind it** (DDS-RPC 1.0 §7.11.1.4.13; `05c799d7e04`). A reply
  that carries a remote exception code is the exception of the future or
  callback that waits for it. One nobody waits for stays for
  `receive_reply` and `receive_replies` to raise; the samples behind it were
  lost. A synchronous listener that throws answers with the code of what it
  threw (§7.5.2), else `REMOTE_EX_UNKNOWN_EXCEPTION`.

- **`read`/`take` with a QueryCondition apply its expression** (DDS 1.4
  §2.2.2.5.9; `d7324a52745`, `0ab5db250d6`). `zerodds_dr_read_w_condition`,
  `zerodds_dr_take_w_condition` and the `*_next_instance_w_condition` reads
  ignored the expression and returned every sample the state masks let
  through; the trigger value evaluated the expression against a row without
  fields and passed every sample. They read the fields through the reader's
  type now. A QueryCondition that names a field on a reader without a type
  returns `NO_DATA` while the reader holds no sample to judge and
  `PRECONDITION_NOT_MET` as soon as it holds one; `BAD_PARAMETER` stays for
  an expression that does not parse. Tests:
  `read_and_take_with_a_query_condition_return_only_the_samples_the_expression_selects`,
  `a_query_condition_without_a_type_has_no_data_to_judge_when_empty_and_refuses_a_sample_it_cannot_read`.

- **C++: entity operations called the C API instead of returning defaults,
  and `DataWriter::enable` compiled** (DDS 1.4 §2.2.2.1.1.6–8;
  `5d6bf43ff4b`). `enable`, `status_changes` and `instance_handle` returned
  `0` or a nil handle, and `DataWriter::enable` called a C function that
  does not exist, so the header did not compile. `Topic::qos(q)`,
  `Topic::inconsistent_topic_status()`, `Topic::qos()` and
  `DomainParticipant::qos()` reach the C API; `default_participant_qos()`
  returned the default-constructed QoS. Test: `test_entity_operations`.

- **C++: `DataReader::read` kept the samples it read, a throwing decode
  returned the loan, listeners saw the real entity** (DDS 1.2 §7.1.2.5.3.8,
  §7.1.2.4.4, DDS-PSM-Cxx 1.0 §7.3; `56661152a10`, `68c83d552ba`,
  `0482f3b2af3`, `9918966832b`, `41c2384a98c`). `read` called `take`, so
  the samples were consumed and `sample_state` READ never appeared. A decode
  that threw after `zerodds_dr_take` left the loan open. A listener callback
  received a default-constructed entity without a handle and an all-zero
  status, and two writers of one type in one thread shared one listener table;
  each entity owns its table now, deregisters it on close, and the callback
  gets the entity and its status (`DataReader<T>::sample_rejected_status()`
  and `requested_incompatible_qos_status()` are new).
  `ContentFilteredTopic::name()` returned the related topic's name.
  The millisecond conversion of `Duration` wrapped the seconds past `int32_t`
  and `nanosec` took values above 999 999 999; the conversion throws
  `std::overflow_error` and `nanosec` normalises into the seconds. `wait_for_acknowledgments` and `wait_for_matched` turned an
  infinite `Duration` into 2^31 · 1000 − 706 ms; they pass
  `ZERODDS_BLOCKING_INFINITE`. Tests: `test_read_keeps_samples_take_removes_them`,
  `test_take_returns_the_loan_when_decode_throws`,
  `test_listener_table_is_per_entity_and_deregisters_on_destroy`,
  `test_duration_sentinel_conversion_and_overflow`.

- **Java PSM: durations and times keep their units** (`819bfcb46cb`).
  `Duration` and `Time` `split()` left the sub-second part in the unit it was
  given, so 50 ms was 50 ns and every deadline and lease was zero, and a
  duration of any whole number of seconds was infinite. `String` and the
  primitive wrappers (Table 8.1) are topic types of their own; a null member
  that is not optional is an `XcdrException`. The order of Deadline,
  LatencyBudget and Liveliness for request-offered matching treats the
  shorter period as the greater service.

- **Java PSM: the reflective type support follows DDS-Java-PSM 1.0 §8, and
  `byte[]` is `DDS::Bytes`** (`cb60331dfa9`, `62ca1705ea3`). The
  extensibility was FINAL for every class; it is FINAL for a final class
  that extends `Object` directly (§8.6.1.2) and EXTENSIBLE otherwise
  (`ExtensibilityKind.EXTENSIBLE`, PLAIN_CDR2 like FINAL). The fields of a
  base class were left out without a message; they are written before the
  class's own (§8.6.1.1). `java.util.Collection` is a sequence,
  `BigInteger` a UInt64, `BigDecimal` a Float128 and a Java enum an
  enumeration (Table 8.1); reading them failed before. An annotation was
  matched by its simple name; only those of `org.omg.dds.type` and
  `org.zerodds.types` are read (§8.9), and an `@Id` whose value is no number
  is refused with the field's name. The built-in `byte[]` topic announced
  `DDS::Octets` and wrote the octets without framing; `ByteArrayTypeSupport`
  reports `DDS::Bytes` (XTypes 1.3 Annex E), APPENDABLE, and writes a
  DHEADER, the 4-octet `ByteSeq` length and the octets; truncated framing is
  an `XcdrException`. Tests: `ReflectionTypeSupportTest`,
  `ByteArrayTypeSupportTest`.

- **Java PSM: `read()`/`take()` return copies, durability TRANSIENT and
  PERSISTENT survive the writer, and deadline and liveliness listeners
  fire** (DDS-Java-PSM 1.0 §7.7.3; DDS 1.2 §7.1.3.4, §7.1.4.2; `ec59b455ee5`,
  `1d30c852d96`, `68b82f541e0`). A reader returned its own decoded objects,
  so changing a returned sample changed the next `read()`; it deep-copies
  through the `TypeSupport`. TRANSIENT and PERSISTENT were treated as
  TRANSIENT_LOCAL; `org.zerodds.internal.DurabilityService` retains the
  samples beyond the writer and replays them to late readers (TRANSIENT is
  dropped when the participant closes; PERSISTENT outlives it, in memory,
  with no disk in the pure-Java stack). `REQUESTED_DEADLINE_MISSED` and
  `LIVELINESS_CHANGED`/`LIVELINESS_LOST` were evaluated only when the
  application polled the status getter; a daemon-thread lease
  (`org.zerodds.internal.LeaseMonitor`) raises the callback, and
  `DataWriterListener` has `onOfferedDeadlineMissed` and `onLivelinessLost`.
  Entity operations were not reentrant (§7.2.4): `write()` held the writer's
  monitor while it delivered, and delivery held the reader's monitor while
  the listener ran; state changes happen under the entity's own monitor and
  callbacks run without it. Tests: `transientSurvivesTheWriter`,
  `persistentSurvivesTheParticipant` (`DurabilityServiceTest`),
  `requestedDeadlineMissedFiresWithoutPolling` (`LeaseTest`),
  `aCallbackDoesNotHoldTheReaderMonitor` (`ReentrancyTest`).

- **Java PSM: the shipped main sources compile with `--release 8` again**
  (`2e0b194caf5`, `7d991374fd4`). `mvn -Pjava8` builds the main artifact for
  Java 8 (class file version 52); `instanceof` patterns, a `record` and
  Java 9+ library calls (`List.of`, `Set.of`, `String.isBlank`, `Path.of`,
  `Arrays.compareUnsigned`, `AccessibleObject.canAccess`) were used in about
  forty files. The tests stay at Java 17. `javac -Xlint:all -Werror` over the
  binding reports no warning; the value types of §7.3.3 are `Serializable`.
  The binding has no dependency on `crates/zerodds-c-api`: no JNI, no
  `System.loadLibrary`; over RTPS it talks to the Rust stack on the wire.

- **The Data Samples root elements `<data>` and `<sample>` are declared in
  the namespaced schema file** (DDS-XML 1.0 §7.3.1; `5e03ee5e374`). A
  `_nonamespace.xsd` file "specifies neither a targetNamespace nor a root
  element"; the Data Samples chameleon file declared both. They are in
  `dds-xml_data_samples_definitions.xsd` now, and no chameleon file declares
  a root. `serialize_sample_output_validates` validates the namespaced form.
  **Migration:** validate a sample document against the namespaced file.
  Tests: `namespaced_xsds_define_top_level_element` (`schemas`),
  `serialize_sample_output_validates` (`schema_validation`).

## [1.0.0-rc.6] — 2026-07-22

Native-reach + hardening release. 93 commits over rc.5.

### Added

- Native endpoint SDKs (ADR 0013): no-Rust DDS-XRCE endpoints in C89 / C++98 /
  pure-Python / Java-8 for constrained, legacy and big-endian platforms a full
  Rust stack cannot reach. One wire truth — every encoder byte-identical to the
  Rust core (verified native x86-64 and big-endian PowerPC), `wire-fixed`
  codegen (C/Python/Java) + `wire-variable` reflective codec (C/Python/Java,
  C++ via C-reuse), full extensibility (final/appendable/mutable), XRCE
  (`WRITE_DATA`/`DATA`/`HEARTBEAT`/`ACKNACK`) + serial (Annex-C HDLC) framing, a
  single frame-hook integration point, and a live-UDP end-to-end path against a
  real `zerodds-xrce` agent. Runnable C/Python/Java publish + receive examples.
- SpatialDDS 1.6 profile (`zerodds-spatial-dds`) — every published module run
  through ZeroDDS' own IDL→Rust codegen, XCDR-native; SpatialDDS↔ROS 2 semantic
  mapping (`zerodds-spatial-ros2`).
- PostgreSQL durability cold adapter (`zerodds-durability-store-postgres`),
  sqlite-identical semantics, optional TimescaleDB hypertable; 10k-sensor load.
- Routing-Service: preserve_source_timestamp, per-route token-bucket throttle +
  drop metric, tenant-scoped ACL, RS↔RS chaining.
- Durability-Service: source-identity dedup (a restart no longer duplicates a
  writer's history).
- Opt-in multicast-locator allowlist (fail-closed); per-topic security overhead
  measurements; iceoryx delivery selector (doc + CI gate).

### Changed

- rmw multi-distro CI gate is now required (humble/jazzy); docker `cargo chef`
  images carry libclang.

### Fixed

- `durability-store-lakehouse`: O2 P5 source-identity parity — the feature-gated
  (libduckdb) cold adapter now carries `source_guid`/`source_sequence` like the
  sqlite/postgres/file adapters (schema + migration + insert + read).

### Verification

- All CI gates green: fmt, clippy `--all-features`, `cargo-deny`, `zerodds-lint`,
  build (x86_64 + aarch64 + no-std), test, coverage, compliance, ts-node,
  python-tests, tsn-live, sphinx-docs, windows-smoke. Native endpoints
  byte-identical native x86-64 + PowerPC-BE + live-UDP E2E; SpatialDDS 12/12 +
  ROS 2 mapping 7/7; PostgreSQL 8/8 (live PG 17 + TimescaleDB); routing 31/0.

## [1.0.0-rc.5] — 2026-07-08

Hardening + reflective-completeness release. 32 commits over rc.4.

### Added

- Reflective `DynamicData` codec `map<K,V>` support end-to-end — `read_map` /
  `write_map` byte-identical to the compiled `BTreeMap` CdrEncode (XCDR1/XCDR2,
  primitive-pair + non-primitive DHEADER), `DynamicValue::Map`,
  `collection::map_of`, and JSON/SQLite recorder sinks. Works uniformly in the
  TypeObject bridge, `record`, `replay` and `spy`.
- Composite-in-collection reflection: `sequence<Struct>`, `Struct[N]`, and
  arbitrary nesting (`sequence<sequence<Struct>>`) resolve to fully-populated
  `DynamicType`s via `dynamic::collection`, so a bridge-built type is codec-usable.
- `resolve_minimal` — Minimal TypeObjects resolve to working `DynamicType`s (all
  kinds + `EquivalenceHashMinimal` members), wire-identical to their Complete
  twin (member/type names are synthetic hashes, an intrinsic XTypes property).
- Endpoint-delete lifecycle: `Drop` for `DataWriter`/`DataReader` → local
  teardown + SEDP dispose, the `remove_remote_writer/reader` unmatch primitive,
  cache eviction, and builtin-reader dispose. Both directions verified
  cross-host on Linux multicast.
- `DomainParticipantFactory` RAII: weak refs release the runtime (threads +
  sockets) when the user handle drops.
- CoAP-bridge serves `coaps://` over DTLS (ADR 0011), fail-closed on
  `dtls.enabled` — never serves plaintext silently.
- Website: favicon, `robots.txt`, `sitemap.xml`.

### Changed

- Composite `typedef` targets resolve transparently in the TypeObject bridge
  (a typedef has its target's wire form).
- Shared `read_element` / `write_element` factored across the sequence, array
  and map codecs.

### Fixed

- rmw `rmw_wait` segfault on nodes using rcl-internal guard conditions (e.g.
  rclrs): both wait-set casts now gate on `implementation_identifier` before
  touching `gc->data`. Reported via PR #8; verified against the real ROS-Humble
  ABI.
- Reliable SEDP dispose delivery — `write_lifecycle` drains a lagging proxy so
  the dispose reaches cursor-independent readers.
- RUSTSEC-2026-0204: bump `crossbeam-epoch` 0.9.18 → 0.9.20.

### Verification

- `zerodds-types` 324 tests + `recorder-decode` green; `map<K,V>` byte-oracle
  vs the compiled `BTreeMap`; Minimal-vs-Complete wire identity; `cargo check
  --workspace` green. The rmw fix verified on the Linux test host against the real
  ROS-Humble ABI (deterministic before/after segfault harness).

## [1.0.0-rc.4] — 2026-06-30

Cross-vendor wire-conformance and full multi-language parity release.
The headline: **every language binding now encodes byte-identically over
the wire, in every representation (XCDR1, XCDR2, big-endian), and is
anchored against the Cyclone / Fast DDS / OpenDDS / RTI Connext encoders.**
167 commits over rc.3.1.

### Added

- **Reflective dynamic XTypes codec** (`zerodds-types`) — `DynamicData` ↔
  CDR over XCDR1 (classic CDR / PL_CDR1), XCDR2, and `@mutable` (PL_CDR2)
  union framing; registry-aware `TypeObject` → `DynamicType` resolution
  across all 10 type kinds, nested composites, scalar/composite-element
  collections, `wstring`, and bitmask/bitset. Lets `zerodds-spy` /
  `zerodds-record` follow a writer's real `type_name` and decode samples
  with no compile-time type.
- **Recorder decode + replay** (`zerodds-record`, `zerodds-replay`,
  `zerodds-spy`) — `--decode` / `--type-file` / `--out-json` /
  `--out-sqlite` wired into capture; typed per-topic SQLite + JSON/NDJSON
  sinks; type-following live `.zddsrec` capture; `replay` reads
  `.zddsrec | NDJSON | SQLite` byte-exact.
- **`fixed<P,S>` through all seven PSMs** (C++, C, C#, Java, Python,
  TypeScript, Rust) — previously silently dropped on the wire in some
  backends; now byte-identical to the CORBA BCD oracle.
- **XCDR1 (classic CDR / PL_CDR1) encode + decode in every binding** —
  Java, TypeScript, C#, Python, the C backend (`c_mode`), and C++ (which
  was secretly XCDR2 under the hood).
- **Big-endian receive + emit end-to-end** — threaded through the typed
  decode path in C++, C, Python, C#, Java, TypeScript and Rust, the
  C-API loan-batch `SampleInfo`, the WASM / websocket-bridge browser
  path, and durability (stored samples retain + replay their wire
  byte-order).
- **iceoryx ↔ Cyclone same-host zero-copy bridge** (`cyclone-iox`
  feature) — ZeroDDS ↔ Cyclone over iceoryx C++ (POSH); the PSMX chunk
  is stamped with the writer's real RTPS GUID.
- **`zerodds-idlc` default-extensibility flag** —
  `ext-default-{appendable,final,mutable}` cfg option.
- INFO_TS source timestamp wired end-to-end through the writer send path
  (RTPS-F1).
- Per-binding DDS QoS + entity-lifecycle surface completed
  (dispose/status/CFT/partition/policy classes; Java + TypeScript reached
  parity).

### Changed

- **Same-host SHM carrier is now event-driven (shared futex)** instead of
  sleep-poll. Removes a same-host round-trip latency regression
  (≈66 µs → ≈18 µs on the internal bench).
- **DuckDB (lakehouse) durability backend is now opt-in** — the
  self-contained `-sqlite` / `-file` backends are the default; the
  lakehouse adapter + daemon are `publish = false` (they link the system
  `libduckdb`, which has no portable crates.io build).
- Default nested-struct extensibility settled on `@final` (matches our
  cross-vendor `@final`-everywhere bench decision; SX2).

### Fixed

- **Cross-PSM XCDR2 wire divergence** — the 7 backends produced 7
  different encodings (0/42 cross-decode); all converged to one
  byte-identical encoding, anchored against vendor `idlc` output.
- **Canonical XCDR2 encoding**: spurious DHEADER on primitive multi-dim
  arrays (PARRAY §7.4.3.5), `@mutable` EMHEADER length-code compaction
  (LC=4 → compact 0–3/5), `@mutable` decoder now accepts all length codes
  including LC5–7 from Fast DDS, and bitmask holder size honours the
  `@bit_bound` default.
- **`TypeObject` / `TypeIdentifier`** serialization + hash non-conformance
  versus all three vendors; **TYPE_CONSISTENCY** — typed endpoints with a
  complete `TypeIdentifier` now match (was a foundational matching
  failure).
- **DATA_REPRESENTATION (DR1)** — the reader announced only XCDR2 and
  dropped XCDR1 writers (Cyclone / legacy RTI); it now accepts both.
- DCPS runtime hardcoded the XCDR data-representation tag to 0 on the
  same-runtime loopback path (R4 / R4b).
- **CORBA wire**: `fixed<P,S>` BCD packing dropped the most-significant
  digit / emitted the wrong octet count; standalone `wchar` / `wstring`
  GIOP 1.2 wire form corrected.
- **ROS rmw wire codec**: `wstring` / `wchar` fields no longer abort the
  codec; `char` maps to `uint8` (1 byte) per REP-2008, not IDL `wchar`.
- **Code-generation correctness sweep across all backends** — the A–Q bug
  cluster: union (enum / scoped discriminator), map, typedef-to-primitive
  (data loss), nested + forward-declared / mutually-recursive types
  (one was a stack-overflow crash), sequence element types, fixed-size
  array members, `@optional`, `const` declarations, and `@value(N)` enum
  discriminants — fixed across Rust, C++, C, C#, Java, Python and
  TypeScript, with a committed language × IDL-feature conformance matrix.
- KeyHash (≤16 B inline + MD5 over 16 B) and `@key` instance handling;
  `@bit_bound(8/16)` enums narrow-encode (spec / Cyclone), per the
  recorded decision.

### Verification

- Cross-vendor rich-typed XCDR2 + DDS-Security perf/interop matrices over
  all five stacks (`tests/perf/dds-roundtrip-bench/`), plus public proof
  projects in the `zero-dds-snippets` example repo.

## [1.0.0-rc.3] — 2026-06-19

Protocol-reach release: OPC-UA client/server + Pub/Sub, a
production-grade ROS-2 RMW with same-host zero-copy, and the in-DDS
routing service. 121 publishable crates (rc.1 had 97; +24 new).

> rc.2 was never tagged on the GitLab root — it shipped as a GitHub-only
> `zerodds-websocket-bridge` hotfix. Root went rc.1 → rc.3 directly; this
> section therefore also covers what rc.2 carried publicly.

### Added

- **OPC-UA client/server wire stack** — UACP connection protocol +
  secured SecureChannel handshake (Part 6 §6.7) + Session + Read / Write /
  Call + Browse (View §5.9.2) + Discovery (GetEndpoints / FindServers) +
  Subscription / MonitoredItem (§5.13/§5.14), end-to-end over `opc.tcp`.
- **OPC-UA Pub/Sub (Part 14)** — JSON message mapping (§7.2.3), AMQP /
  Kafka / Ethernet carriers, AES256-GCM security policy (AEAD), the
  PubSub Information Model (§9), and SKS `GetSecurityKeys`.
- **`zerodds-routing-service`** — in-DDS domain routing service (v1–v3).
- **`zerodds-secure-permissions`** — CMS / PKCS#7 signer for DDS-Security
  governance + permissions XML.
- **Same-host zero-copy** — real in-place `flatdata` SHM loan on the
  runtime FFI, plus the ROS-2 `RawSameHost` / iceoryx delivery modes and
  the rmw-side loaning path (fixed-POD + CDR interop).
- **ROS-2 RMW shim productionized** — event-driven `rmw_wait` (no
  busy-poll), services + actions in the C-ABI, serialized pub/take
  (rosbag2 path), topic-level graph introspection, endpoint-info
  (REP-2009 layers 1–5), and `rmw_get_node_names` via `ros_discovery_info`.
- `zerodds-admin` grown into a real operator CLI (live + offline,
  `--json`); `xmlc` / traceability binaries wired; `zerodds-monitor` 1.1.
- Complete `TypeObject` for Bitset + Annotation; idl-cpp XCDR2
  `sequence<@appendable/@mutable struct>` (last XCDR2 gap closed);
  C3 initial-announcement burst for WiFi-robust discovery.

## [1.0.0-rc.3.1] — 2026-06-20

Release-machinery hotfix over rc.3 — no library behaviour change.

### Fixed

- The DuckDB lakehouse adapter + durability daemon are `publish = false`
  (source-only): they link the *system* `libduckdb`, so the crates.io
  verify build fails `cannot find -lduckdb` for every consumer. The
  self-contained `-sqlite` / `-file` backends stay published.
- `zerodds-py` pinned to `1.0.0-rc.3` so maturin can build a PyPI wheel —
  PEP 440 cannot represent the dotted SemVer prerelease `1.0.0-rc.3.1`;
  PyPI publish skipped for rc.3.1.
- `c-api` `smoke_ffi` `take_into` test used a `domain_id` outside the SPDP
  port range; rustfmt + `zerodds-lint` compliance in rc.3.1 binding code.

## [1.0.0-rc.2] — 2026-05-15

Hotfix release. Fixes two reported bugs in `zerodds-websocket-bridge`
that prevented the `zerodds-ws-bridged` daemon from being usable in
production-style deployments (zeroCollab Wave 2b ran into both).
No other crates changed materially — workspace-shared version bump
keeps versions consistent across all 90 crates.

### Fixed

- `zerodds-websocket-bridge`: `--topic`, `--auth-token`, `--tls-cert`,
  `--tls-key` and `--metrics` CLI flags were parsed but never applied
  to `DaemonConfig`. The daemon booted with `topics=0 auth-mode=none
  tls=off metrics=off` regardless of CLI overrides. Extracted
  `apply_cli_overrides()` with replace-semantics for scalars and
  additive semantics for `--topic` per spec §2. 8 new unit tests.
  (Resolves GitHub issue #1, PR #5.)
- `zerodds-websocket-bridge`: shipped `ws-bridged.yaml.example` used
  the old nested `participant:/websocket:/routes:/observability:`
  schema; the real parser expects flat top-level keys per spec §3.
  Bridge silently ignored the unknown keys and booted with defaults.
  Example rewritten + spec ref corrected (§4 → §3) + `include_str!`-
  based loadback integration test added to fail CI on future drift.
  (Resolves GitHub issue #3, PR #5.)

### Added

- `zerodds-websocket-bridge`: `load_from_str` now emits a stderr
  WARN-line for unknown top-level config keys instead of silently
  ignoring them (forward-compat preserved, drift visible). Was an
  announced follow-up to issue #3.

## [1.0.0-rc.1] — 2026-05-07

Initial Release Candidate. 90/91 crates RC1-ready under the RC1
guardrails' Definition of Done.

### Added — Layer 0 Foundation

- `dds-foundation` — error types, `PoolBuffer<CAP>`, `BufferPool`,
  fixed-capacity stack-allocated buffers for the hot path.
- `zerodds-monitor` — Prometheus metric registry with
  `serve_prometheus()` HTTP exposition.
- `zerodds-observability-otlp` — OTLP/HTTP/JSON v1.4 exporter for
  traces, metrics (explicit-buckets histograms), and log records.
- `zerodds-time` — OMG Time 1.1 implementation.
- `zerodds-flatdata` — zero-copy memory-mapped storage backend.
- `zerodds-flatdata-derive` — proc-macro derive for flatdata schemas.

### Added — Layer 1 Transport

- `zerodds-transport-udp` — UDP unicast + multicast with PVE-aware
  multicast setup.
- `zerodds-transport-tcp` — TCP transport with connection pooling.
- `zerodds-transport-shm` — shared-memory transport (iceoryx2-compatible).
- `zerodds-transport-tsn` — Time-Sensitive Networking profile (IEEE 802.1).

### Added — Layer 2 Wire Protocol

- `zerodds-rtps` — OMG DDSI-RTPS 2.5 (121/121 normative sections + 3 n/a),
  reliable + best-effort writers, fragmentation, NACK_FRAG, all 8
  submessage types.
- `zerodds-discovery` — SPDP + SEDP, ParameterList encoding,
  cross-vendor live discovery against Cyclone DDS.
- `zerodds-builtin-topics` — DCPSParticipant, DCPSPublication,
  DCPSSubscription, DCPSTopic readers.

### Added — Layer 3 Core Services

- `zerodds-dcps` — OMG DDS DCPS 1.4 (100/100 + 2 n/a), Factory →
  Participant → Pub/Sub → Writer/Reader.
- `zerodds-qos` — all standard QoS policies, validation, XML-Loader.
- `zerodds-types` — OMG DDS-XTypes 1.3 (82/82 + 1 n/a), TypeObject,
  TypeLookup, Assignability.
- `zerodds-security` — OMG DDS-Security 1.2 (50/50 + 3 n/a),
  Auth/AccessControl/Crypto/Logging/DataTagging plugins, CRL, RTPS-AAD.
- `zerodds-sql-filter` — content-filtered topic SQL parser + evaluator.
- `zerodds-listener-callbacks` — listener dispatch with safety guarantees.

### Added — Layer 4 Schema

- `zerodds-cdr` + `zerodds-cdr-derive` — XCDR1 + XCDR2 codec with
  derive-macro for `DdsType`.
- `zerodds-idl` — OMG IDL 4.2 (649/649 + 24 n/a) parser + AST + validator.
- `zerodds-idl-{cpp,csharp,java,rust,ts}` — code generators per language.

### Added — Layer 5 Protocol Bridges

- `zerodds-websocket-bridge` — RFC 6455 + 7692, daemon
  `zerodds-ws-bridged`.
- `zerodds-mqtt-bridge` — OASIS MQTT 5.0, daemon `zerodds-mqtt-bridged`.
- `zerodds-coap-bridge` — RFC 7252 + 7641 + 7959 + 6690, daemon
  `zerodds-coap-bridged`.
- `zerodds-amqp-endpoint` — OASIS AMQP 1.0, daemon
  `zerodds-amqp-bridged`.
- `zerodds-grpc-bridge` — gRPC HTTP/2 + gRPC-Web, service auto-generation
  per topic, gRPC reflection v1alpha, daemon `zerodds-grpc-bridged`.
- `zerodds-corba-dds-bridge` — bidirectional CORBA ↔ DDS bridge with
  GIOP/IIOP, Notify channel, LocateRequest, daemon `zerodds-corba-bridged`.
- `bridge-security` — shared TLS (rustls 0.23) + auth (bearer / JWT-RS256
  / mTLS / SASL-PLAIN) + ACL (wildcard + group matching) + SIGHUP cert
  rotation across all six bridge daemons.
- `zerodds-amqp-bridge` — separate AMQP-bridge crate.
- `zerodds-hpack` + `zerodds-http2` — HTTP/2 + HPACK primitives for
  the gRPC bridge.
- `zerodds-zenoh-bridge` — Zenoh interop bridge.

### Added — Layer 6 Language Bindings

- `zerodds-c-api` — extern "C" API, 185 exported symbols, ABI-snapshot
  test (`abi.snapshot.json`).
- `zerodds-cpp` — C++17 header + ABI bridge.
- `zerodds-cs` — C# / .NET 8 P/Invoke bindings.
- `zerodds-java-jni` — JNI bridge.
- `zerodds-py` — PyO3 Python bindings.
- `zerodds-rs` — pure-Rust convenience layer.
- `zerodds-ts-node` — Node.js NAPI bindings.
- `zerodds-ts-wasm` — browser WASM bindings.
- `sys` — marker crate for the C-FFI foundation.

### Added — Layer 7 Bridging Services

- `zerodds-conformance` — workspace-wide conformance test harness.
- `zerodds-soap` — DDS-SOAP-PSM bridge.
- `zerodds-dlrl` + `zerodds-dlrl-codegen` — OMG DLRL 1.2.
- `zerodds-opcua-gateway` — OPC-UA Pub/Sub gateway.
- `zerodds-rmw-zerodds-shim` + `zerodds-ros2-rmw` — ROS-2 RMW
  implementation for ZeroDDS, REP-2007/2008/2009 service + action
  patterns.
- `zerodds-web` — DDS-Web 1.0.
- `zerodds-xrce` + `zerodds-xrce-agent` + `zerodds-xrce-client` — OMG
  DDS-XRCE 1.0 (82/82 + 13 n/a).

### Added — Layer 8 CORBA + CCM

- `zerodds-corba-codegen` — OMG CORBA 3.3 Annex-A.1 IDL-Mapping.
- `zerodds-corba-cos-event` — OMG CosEventService 1.2.
- `zerodds-corba-csiv2` — OMG CORBA 3.3 Part 2 §10 CSIv2 with SAS
  protocol and TLS mechanism OID.
- `zerodds-corba-giop` — GIOP wire codec for 1.0/1.1/1.2 plus
  Bidirectional GIOP.
- `zerodds-corba-iiop` — IIOP TCP transport.
- `zerodds-corba-ior` — IOR struct, all standard tagged components,
  corbaloc / corbaname URLs.
- `zerodds-corba-cosnaming` — OMG CosNaming 1.3.
- `zerodds-corba-poa` — POA implementation with all 7 policies.
- `zerodds-corba-ir` — Interface Repository.
- `zerodds-ami4ccm` — OMG AMI4CCM 1.1.
- `zerodds-ccm` + `zerodds-corba-ccm` + `zerodds-corba-ccm-lib` +
  `zerodds-corba-ccm-ejb` + `zerodds-corba-dnc` — full OMG CCM 4.0 +
  DDS4CCM 1.1 stack with EJB bridge and Deployment & Configuration.
- `zerodds-rtc` — OMG RTC 1.0.

### Added — Vendor Specifications

Seven Vendor Specifications published in OMG-DDS-stylistic format:

- **DDS-AMQP 1.0** — DDS over OASIS AMQP 1.0.
- **DDS-TS 1.0** — TypeScript PSM for OMG IDL 4.2.
- **DDS-WebSocket-Bridge 1.0**, **DDS-MQTT-Bridge 1.0**,
  **DDS-CoAP-Bridge 1.0**, **DDS-gRPC-Bridge 1.0**,
  **DDS-CORBA-Bridge 1.0**, **DDS-ROS2-Bridge 1.0** — daemon-mode
  bridge specifications with conformance levels L1–L6.
- **ZeroDDS-FFI-Loader 1.0** — cross-language ABI loading specification
  with 185-symbol ABI snapshot baseline.
- **ZeroDDS-Deployment 1.0** — Linux/macOS/Windows deployment with
  systemd / launchd / Windows Service registration.

LaTeX sources under `documentation/specs/`, PDFs auto-built via
`tectonic` on tag push.

### Added — Examples + Demos

- `examples/tutorials/dds-chat/` — 15-chapter curriculum covering
  pub/sub, QoS, security, type evolution, recording, and performance,
  with 9 language ports (Rust, C++, C++/Qt6, C#, Java, Python, TS-Node,
  TS-Browser, Flutter), 7 bridges, and 4 apps (Mobile, Web SPA,
  Qt Desktop, MCU).
- `examples/demos/dds-warehouse/` — 10-station industrial-IoT
  automated high-rack-warehouse demo covering DLRL cache, TimeService,
  RTC robotics, TSN-RT, XRCE sensors, OPC-UA PLC, AMI4CCM,
  CCM/DDS4CCM, CORBA mainframe, COS-Event-Service, DDS-Web, DDS-XML.
- `examples/demos/perf-camera-dds/` — Flutter mobile camera publisher
  → WebSocket bridge → DDS → Qt6 desktop tile-view performance demo.
- `examples/demos/otel/` — OpenTelemetry observability sample with
  Jaeger compose file.

### Added — Packaging

- Linux: `.deb` and `.rpm` packages with systemd units; Arch `PKGBUILD`;
  AppImage with musl-static builds.
- macOS: Homebrew formulae plus `launchd` plists.
- Windows: WiX 4 MSI registering each bridge as a Windows service;
  Scoop and Chocolatey manifests for developer workstations.
- Multi-arch Docker images (`linux/amd64`, `linux/arm64`) with
  `docker-compose.yml` covering all seven bridges plus auxiliary
  brokers.

### Stability

- All `pub` items in RC-tagged crates are stable for `1.0`. Breaking
  changes require a new major version.
- The wire format (XCDR1, XCDR2, RTPS 2.5, GIOP 1.2) is fixed by the
  underlying OMG specifications and will not change in `1.x`.
- Internal APIs (anything `pub(crate)`) and "unstable-" prefixed
  modules are not subject to SemVer.

### Acknowledgements

ZeroDDS exists thanks to the OMG specification authors, the broader
DDS community at Eclipse Cyclone DDS, OpenDDS, eProsima Fast DDS, and
RTI Connext, the Rust language and ecosystem maintainers, and the
mosquitto, RabbitMQ, libcoap, and omniORB teams whose
implementations served as reference points for cross-vendor
verification.
