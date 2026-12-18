// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! Contract of `zerodds` with `zerodds-build`
//! (projector #5601, "Crate tier").
//!
//! What this crate uses of `zerodds-build` (`src/lib.rs`): the whole crate,
//! re-exported as `zerodds::build` behind the feature `build`, for the
//! `build.rs` of a consumer that names `zerodds` alone.
//!
//! What it relies on: the re-exported items are the `zerodds-build` items
//! themselves, and a `Config` reached through the facade compiles an IDL
//! unit into one Rust module named after it.
//!
//! Oracles: the identity of the re-exported items (`TypeId`); the crate
//! documentation of `zerodds-build`: "Each `.idl` becomes one `.rs` in
//! `OUT_DIR`, named after the file".

#![allow(clippy::unwrap_used, clippy::expect_used, missing_docs)]

use core::any::TypeId;
use std::path::PathBuf;

/// A fresh directory of its own under the system's temporary directory.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "zerodds-facade-contract-build-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch dir");
    dir
}

#[test]
fn the_build_module_is_zerodds_build_itself() {
    assert_eq!(
        TypeId::of::<zerodds::build::Config>(),
        TypeId::of::<zerodds_build::Config>()
    );
    assert_eq!(
        TypeId::of::<zerodds::build::Error>(),
        TypeId::of::<zerodds_build::Error>()
    );
}

#[test]
fn a_config_reached_through_the_facade_writes_one_module_per_unit() {
    let dir = scratch("unit");
    let idl = dir.join("Robot.idl");
    std::fs::write(
        &idl,
        "module robot { @final struct Pose { long id; double x; }; };",
    )
    .expect("write idl");
    zerodds::build::Config::new()
        .out_dir(&dir)
        .emit_cargo_directives(false)
        .compile(&[&idl])
        .unwrap();
    let generated = std::fs::read_to_string(dir.join("Robot.rs")).expect("the module");
    assert!(generated.contains("pub mod robot"), "{generated}");
    assert!(generated.contains("pub struct Pose"), "{generated}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// GitHub #80: with `runtime_path("::zerodds")` the generated code reaches
/// the runtime through this crate's modules, which hold the crates the
/// default names (`contract_wire`, `contract_dcps`, `contract_types`).
#[test]
fn github_80_the_runtime_path_of_the_facade_reaches_its_modules() {
    let dir = scratch("runtime-path");
    let idl = dir.join("Robot.idl");
    std::fs::write(
        &idl,
        "module robot { @final struct Pose { @key long id; long double x; }; };",
    )
    .expect("write idl");
    zerodds::build::Config::new()
        .out_dir(&dir)
        .emit_cargo_directives(false)
        .runtime_path("::zerodds")
        .dds_type_impls(true)
        .compile(&[&idl])
        .unwrap();
    let generated = std::fs::read_to_string(dir.join("Robot.rs")).expect("the module");
    assert!(generated.contains("use ::zerodds::wire::{"), "{generated}");
    assert!(
        generated.contains("::zerodds::float128::Float128"),
        "{generated}"
    );
    assert!(
        generated.contains("impl ::zerodds::dcps::DdsType for robot::Pose"),
        "{generated}"
    );
    assert!(!generated.contains("zerodds_wire"), "{generated}");
    let _ = std::fs::remove_dir_all(&dir);
}
