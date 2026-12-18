# `zerodds-c-ffi`

The Rust half of the ZeroDDS C library: the `extern "C"` functions that
[`zerodds-c-api`](../zerodds-c-api/README.md) links into `libzerodds.so`,
`libzerodds.a`, `libzerodds.dylib` and `zerodds.dll`, and that
`crates/zerodds-c-api/include/zerodds.h` declares (cbindgen reads this
crate's source).

Part of the [**ZeroDDS**](../../README.md) project. Safety class
**STANDARD** — `unsafe` allowed at the FFI boundary, every block carries
a `// SAFETY:` comment.

## Who depends on it

- `zerodds-c-api`: the C library. C, C++, C#, TypeScript and the Apex.AI
  plugin use that one.
- A Rust crate that calls the C functions directly, as the ROS 2 RMW shim
  (`crates/rmw-zerodds-shim`) and the bench suite (`tools/bench-suite`) do:

```toml
[dependencies]
zerodds-c-ffi = "1.0.0-rc.7"
```

```rust,ignore
// SAFETY: the C contract of zerodds.h; the handle is released with
// zerodds_runtime_destroy.
let runtime = unsafe { zerodds_c_ffi::zerodds_runtime_create(0) };
```

Until GitHub #80 this code was the `rlib` of `zerodds-c-api`, named
`zerodds`. The library name `zerodds` is now the Rust facade's
([`crates/zerodds`](../zerodds/README.md)); `zerodds-c-api` has no `rlib`.

## Features

The same as `zerodds-c-api`'s, which forwards to these: `std`,
`same-host-shm`, `flatdata-loan`, `rt`, `rpc` (default), `delivery-iceoryx`,
`security`, `fips`, `wolfcrypt`.

## Tests

```bash
cargo test -p zerodds-c-ffi
```

The unit tests in `src/`. The integration and contract targets that call
these functions are those of `zerodds-c-api` (`crates/zerodds-c-api/tests`),
which runs them when a file of this crate changes (`build.rs` of
`zerodds-c-api` reads this crate's source, ci/data_readers.py).
