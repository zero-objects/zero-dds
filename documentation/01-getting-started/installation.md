# Installation from the candidate checkout

This guide follows the source revision you have checked out. It does not
assert that RC7 packages, container images or registry crates have been
published. Release-channel availability must be checked separately when the
candidate is released.

## Requirements

The workspace declares Rust 1.97 or newer in [Cargo.toml](../../Cargo.toml).
Install a compatible Rust toolchain and your platform's native linker.
Run the commands below from the ZeroDDS checkout root. Keep Cargo.lock and
the source revision together.

## Build the introductory examples

```bash
cargo build --locked -j 1 -p zerodds-dcps \
  --example hello_dds_publisher --example hello_dds_subscriber
```

This builds just the two examples needed for the next chapter, not every
binding, bridge and tool in the workspace. Their executables are placed in
target/debug/examples (with .exe on Windows). Cargo may need network access
to fetch dependencies on the first build.

## Your own crate

A crate of your own names one dependency, the facade `zerodds`
([crates/zerodds](../../crates/zerodds/README.md)), here from the checkout:

```toml
[dependencies]
zerodds = { path = "<checkout>/crates/zerodds" }
```

1.0.0-rc.7 is on crates.io without `zerodds`; up to that release the facade
was `zerodds-rs`. The default features are the DCPS API with its QoS
policies, the type system and the wire. The other parts are features:
`async` (the module `dds_async`), `derive`, `security`, `shm`, `uds`,
`tsn`, `flatdata`, `xml`, `rpc`, `recorder`, `monitor` and others; the
README of the crate lists them. A library sets `default-features = false`
and names the features it needs. Types from IDL are generated in
`build.rs` by `zerodds-build`, the build dependency
([crates/zerodds-build](../../crates/zerodds-build/README.md)). It finds
`zerodds` in the manifest and writes the paths of the generated code
through it
([rust-facade](https://github.com/zero-objects/zero-dds-snippets/tree/main/rust-facade) in zero-dds-snippets):

```toml
[build-dependencies]
zerodds-build = { path = "<checkout>/crates/zerodds-build" }
```

The commands describe the current source targets. They are not a claim
that every platform or external distribution channel has passed the RC7
release gate.

## Configuration before running

The participant factory loads runtime configuration from
/etc/zerodds/zerodds.yaml, then sorted YAML fragments in
/etc/zerodds/zerodds.d and /run/zerodds/zerodds.d. Missing implicit paths
use defaults. Malformed or unreadable configuration fails startup.
The examples have no --config argument.

See the [runtime configuration contract](../../crates/config/README.md)
and [executable layering examples](../../crates/dcps/tests/runtime_config_layering.rs).
Do not copy legacy ZERODDS_PEERS or ZERODDS_CONFIG exports into this workflow.

## Next

[Run the publisher and subscriber](first-publisher.md) ·
[Website companion](../../website/docs/examples/getting-started-first-publisher.html)
