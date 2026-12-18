// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors

//! ZeroDDS C-FFI — the C library `zerodds`.
//!
//! Crate `zerodds-c-api`. Safety classification: **STANDARD**.
//!
//! This crate builds the C library: `libzerodds.so`, `libzerodds.a`,
//! `libzerodds.dylib`, `zerodds.dll`, with the header `include/zerodds.h`
//! (cbindgen, `build.rs`). It holds no code of its own: the `extern "C"`
//! functions are those of the crate `zerodds-c-ffi`, which this crate links
//! in whole. A `cdylib` exports the `#[no_mangle]` functions of every crate it
//! links, at the C level, and a `staticlib` carries their object code.
//!
//! A Rust crate that calls the C functions directly depends on
//! `zerodds-c-ffi`; this crate has no `rlib`, so that the library name
//! `zerodds` is the Rust facade's (`crates/zerodds`, GitHub #80).

#![forbid(unsafe_code)]

/// The Rust half of the C library, `zerodds-c-ffi`, linked in whole. The
/// manifest names the dependency `zerodds` (see the comment there).
pub use zerodds::*;
