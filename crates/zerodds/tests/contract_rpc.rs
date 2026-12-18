// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! Contract of `zerodds` with `zerodds-rpc`
//! (projector #5601, "Crate tier").
//!
//! What this crate uses of `zerodds-rpc` (`src/lib.rs`): the whole crate,
//! re-exported as `zerodds::rpc` behind the feature `rpc`.
//!
//! What it relies on: the re-exported items are the `zerodds-rpc` items
//! themselves, and the topic names of a service come out as the crate
//! composes them.
//!
//! Oracles: the identity of the re-exported items (`TypeId`); DDS-RPC 1.0
//! §7.4.1: `<interface_name>` is the module names and the interface name
//! joined by `_`, and the request and reply topics of the function-call
//! binding are `<interface_name>_<service_name>_Request` and `_Reply` with
//! `Service` as the default `<service_name>`.

#![allow(clippy::unwrap_used, missing_docs)]

use core::any::TypeId;

use zerodds::rpc::{qualified_interface_name, reply_topic_name, request_topic_name};

#[test]
fn the_rpc_module_is_zerodds_rpc_itself() {
    assert_eq!(
        TypeId::of::<zerodds::rpc::RpcError>(),
        TypeId::of::<zerodds_rpc::RpcError>()
    );
}

#[test]
fn rpc_7_4_1_the_topic_names_of_a_service() {
    let interface = qualified_interface_name(&["robot", "arm"], "Gripper");
    assert_eq!(interface, "robot_arm_Gripper");
    assert_eq!(
        request_topic_name(&interface).unwrap(),
        "robot_arm_Gripper_Service_Request"
    );
    assert_eq!(
        reply_topic_name(&interface).unwrap(),
        "robot_arm_Gripper_Service_Reply"
    );
}
