// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! `wireprobe-batch` refuses only the case whose fill breaks a chunk
//! (projector #12408), tested with stand-ins for the vendor's generator,
//! the compiler and `wireprobe-fill`: no vendor toolchain is needed.
#![cfg(unix)]
#![allow(clippy::expect_used)]

#[test]
fn a_fill_that_breaks_the_chunk_refuses_only_its_own_case() {
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tools/wireprobe/test-batch-fill.sh");
    let output = std::process::Command::new("bash")
        .arg(script)
        .output()
        .expect("run the batch fill regression script");
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
