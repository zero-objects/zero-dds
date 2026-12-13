// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! The Lua interpreter and compiler the Lua gates run.
//!
//! The generated code needs Lua 5.3 or later (integers, `string.pack`,
//! `//`). Debian installs the versions side by side and `lua` is whichever
//! the alternatives system picked: 5.1 on the Linux test host, where these
//! gates failed with `lua5.4` installed beside it (Arc 29). So `LUA` names
//! the interpreter when it is set (the merge lane sets `LUA=lua5.4`,
//! `ci/run_merge_scope.py`), and otherwise the first of `lua5.4`, `lua5.3`
//! and `lua` that is 5.3 or later is taken.
#![allow(dead_code)]

use std::process::Command;

/// The interpreter: `LUA`, else the first of `lua5.4`, `lua5.3`, `lua`
/// that has `math.type` (5.3 and later).
pub fn lua() -> Option<String> {
    if let Some(named) = std::env::var("LUA").ok().filter(|name| !name.is_empty()) {
        return Some(named);
    }
    ["lua5.4", "lua5.3", "lua"]
        .into_iter()
        .find(|candidate| {
            Command::new(candidate)
                .args(["-e", "assert(math.type)"])
                .output()
                .is_ok_and(|output| output.status.success())
        })
        .map(str::to_owned)
}

/// The compiler of the same version: `LUAC`, else `luac5.4`, `luac5.3`,
/// `luac`, the first whose `-v` names Lua 5.3 or later.
pub fn luac() -> Option<String> {
    if let Some(named) = std::env::var("LUAC").ok().filter(|name| !name.is_empty()) {
        return Some(named);
    }
    ["luac5.4", "luac5.3", "luac"]
        .into_iter()
        .find(|candidate| {
            Command::new(candidate)
                .arg("-v")
                .output()
                .is_ok_and(|output| {
                    output.status.success()
                        && at_least_5_3(&String::from_utf8_lossy(&output.stdout))
                })
        })
        .map(str::to_owned)
}

/// Whether a `-v` banner (`Lua 5.4.6  Copyright …`) names 5.3 or later.
fn at_least_5_3(banner: &str) -> bool {
    let Some(version) = banner.split_whitespace().nth(1) else {
        return false;
    };
    let mut parts = version.split('.').map(str::parse::<u32>);
    match (parts.next(), parts.next()) {
        (Some(Ok(major)), Some(Ok(minor))) => (major, minor) >= (5, 3),
        _ => false,
    }
}
