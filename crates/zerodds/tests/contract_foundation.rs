// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! Contract of `zerodds` with `zerodds-foundation`
//! (projector #5601, "Crate tier").
//!
//! What this crate uses of `zerodds-foundation` (`src/lib.rs`): the whole
//! crate, re-exported as `zerodds::foundation` behind the feature `dcps`.
//!
//! What it relies on: the re-exported items are the `zerodds-foundation`
//! items themselves, and its hashes answer through the facade as in the
//! crate.
//!
//! Oracles: the identity of the re-exported items (`TypeId`); RFC 3720
//! Appendix B.4: the CRC-32C of the ASCII digits `123456789` is
//! `0xE3069283`.

#![allow(missing_docs)]

use core::any::TypeId;

#[test]
fn the_foundation_module_is_zerodds_foundation_itself() {
    assert_eq!(
        TypeId::of::<zerodds::foundation::PoolBuffer<64>>(),
        TypeId::of::<zerodds_foundation::PoolBuffer<64>>()
    );
}

#[test]
fn rfc_3720_b_4_the_crc32c_check_value() {
    assert_eq!(zerodds::foundation::crc32c(b"123456789"), 0xE306_9283);
}
