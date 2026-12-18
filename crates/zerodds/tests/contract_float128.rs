// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! Contract of `zerodds` with `zerodds-float128`
//! (projector #5601, "Crate tier").
//!
//! What this crate uses of `zerodds-float128` (`src/lib.rs`): the whole
//! crate, re-exported as `zerodds::float128` with every feature set: the
//! code `zerodds-build` generates for an IDL `long double` names
//! `Float128`.
//!
//! What it relies on: the re-exported type is `zerodds-float128`'s, and a
//! `f64` converts to it and back exactly.
//!
//! Oracles: the identity of the re-exported type (`TypeId`); IEEE 754-2019
//! §3.6: every binary64 value is a binary128 value.

#![allow(missing_docs)]

use core::any::TypeId;

use zerodds::float128::Float128;

#[test]
fn the_float128_module_is_zerodds_float128_itself() {
    assert_eq!(
        TypeId::of::<zerodds::float128::Float128>(),
        TypeId::of::<zerodds_float128::Float128>()
    );
}

#[test]
fn ieee_754_a_binary64_value_is_a_binary128_value() {
    let quad = Float128::from(1.5_f64);
    assert_eq!(quad.to_f64(), Ok(1.5));
}
