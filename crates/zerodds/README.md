# `zerodds`

[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://www.apache.org/licenses/LICENSE-2.0)
[![docs.rs](https://docs.rs/zerodds/badge.svg)](https://docs.rs/zerodds)

ZeroDDS for Rust in one dependency. The crate re-exports the `zerodds-*`
crates as modules and turns them on with features: an application names one
crate, one version or one `git` revision, and every part it uses comes from
the same source.

Part of [**ZeroDDS**](../../README.md). Safety classification: **STANDARD**.

## Usage

```toml
[dependencies]
zerodds = "1.0.0-rc.7"
```

1.0.0-rc.7 is on crates.io without this crate: up to that release the
facade was `zerodds-rs`. From a checkout or a revision:

```toml
[dependencies]
zerodds = { path = "../zero-dds/crates/zerodds" }
# or
zerodds = { git = "https://github.com/zero-objects/zero-dds.git", rev = "<commit>" }
```

```rust,no_run
use zerodds::{
    DATAREADER_QOS_DEFAULT, DATAWRITER_QOS_DEFAULT, DomainParticipantFactory,
    PARTICIPANT_QOS_DEFAULT, PUBLISHER_QOS_DEFAULT, RawBytes, SUBSCRIBER_QOS_DEFAULT,
    TOPIC_QOS_DEFAULT,
};

fn main() -> zerodds::Result<()> {
    let factory = DomainParticipantFactory::instance();
    let participant = factory.create_participant(0, PARTICIPANT_QOS_DEFAULT)?;
    let topic = participant.create_topic::<RawBytes>("Chatter", TOPIC_QOS_DEFAULT)?;
    let writer = participant
        .create_publisher(PUBLISHER_QOS_DEFAULT)
        .create_datawriter::<RawBytes>(&topic, DATAWRITER_QOS_DEFAULT)?;
    let reader = participant
        .create_subscriber(SUBSCRIBER_QOS_DEFAULT)
        .create_datareader::<RawBytes>(&topic, DATAREADER_QOS_DEFAULT)?;
    writer.write(&RawBytes::new(b"hello".to_vec()))?;
    let _ = reader;
    Ok(())
}
```

## Modules and features

| Module | Crate | Feature |
|---|---|---|
| `wire` | `zerodds-wire`: XCDR1 and XCDR2 writers and readers | always |
| `float128` | `zerodds-float128`: the IDL `long double` | always |
| `dcps` | `zerodds-dcps`: the DCPS API, OMG DDS 1.4 §2.2.2 | `dcps` (default) |
| `qos` | `zerodds-qos`: the 22 QoS policies | `dcps` |
| `types` | `zerodds-types`: the XTypes 1.3 type system | `dcps` |
| `foundation` | `zerodds-foundation`: buffers, hashes, observability | `dcps` |
| `dds_async` | `zerodds-dcps-async`: futures and streams, zerodds-async-1.0 | `async` |
| `codec` | `zerodds-codec`: `derive(DdsType)`, `derive(WireRepr)` | `derive` |
| `flatdata` | `zerodds-flatdata`: zero-copy `FlatStruct` samples | `flatdata` |
| `xml` | `zerodds-xml`: DDS-XML 1.0, QoS profiles | `xml` |
| `rpc` | `zerodds-rpc`: DDS-RPC 1.0 | `rpc` |
| `recorder` | `zerodds-recorder`: record and replay, `.zddsrec` | `recorder` |
| `monitor` | `zerodds-monitor`: metrics, Prometheus exporter | `monitor` |

The most used names of `dcps` are also at the top level
(`zerodds::DomainParticipantFactory`, `zerodds::DataWriterQos`, the
`*_QOS_DEFAULT` placeholders, `zerodds::DdsType`, …).

Features that change the DCPS runtime and add no module:

| Feature | Turns on |
|---|---|
| `metrics` (default) | the metric hooks of zerodds-monitor-1.1 §2.3 (`zerodds-dcps/metrics`) |
| `security` | DDS-Security 1.2, crypto by ring (`zerodds-dcps/security`) |
| `fips` | DDS-Security with AWS-LC (aws-lc-rs), FIPS 140-3 validatable; needs CMake |
| `wolfcrypt` | DDS-Security with wolfCrypt; needs a wolfSSL source tree (`WOLFSSL_SRC`) |
| `shm` | the same-host shared-memory channel (`zerodds-dcps/same-host-shm`) |
| `uds` | the user data over Unix datagram sockets (`zerodds-dcps/same-host-uds`) |
| `tsn` | the live TSN transport, Linux (`zerodds-dcps/tsn-live`) |
| `iceoryx2` | the flatdata slots over Eclipse iceoryx2 (`zerodds-dcps/same-host-iceoryx2`) |
| `rt` | real-time threads and CPU affinity for `threads.*` (`zerodds-dcps/rt`) |
| `tokio` | the Tokio glue of `dds_async` (`zerodds-dcps-async/tokio-glue`) |

The TCP transport has no feature: `zerodds-dcps` always carries it. The
bridges (MQTT, OPC UA, gRPC, …) are programs with their own crates and are
not part of this one.

### In a library

```toml
[dependencies]
zerodds = { version = "1.0.0-rc.7", default-features = false, features = ["dcps"] }
```

Cargo unites the features of every crate that depends on `zerodds`. A
library that keeps the default features turns them on for every
application that uses it, and the application cannot turn them off.

Without `std` the crate is `no_std` and holds `wire` and `float128`.

## Async

```toml
[dependencies]
zerodds = { version = "1.0.0-rc.7", features = ["tokio"] }
```

```rust,ignore
use zerodds::dds_async::{AsyncDomainParticipantFactory, DataWriterQos, PublisherQos, TopicQos};
use zerodds::RawBytes;

let factory = AsyncDomainParticipantFactory::instance();
let participant = factory.create_participant(0)?;
let topic = participant.create_topic::<RawBytes>("Chatter", TopicQos::default())?;
let writer = participant
    .create_publisher(PublisherQos::default())
    .create_datawriter::<RawBytes>(&topic, DataWriterQos::default())?;
writer.write(&RawBytes::new(b"hello".to_vec())).await?;
```

The module is `dds_async`: `async` is a keyword.

## Types from IDL

`zerodds-build` generates the types in `build.rs`; it is the build
dependency and no module of this crate. It reads the manifest of the crate
whose `build.rs` calls it: when that names `zerodds` and not the runtime
crates the generated code needs (`zerodds-wire`, `zerodds-float128`,
`zerodds-dcps`, `zerodds-types`), the code reaches them through this crate
(`::zerodds::wire::…`, `::zerodds::dcps::…`), also when `zerodds` is
renamed (`dds = { package = "zerodds", … }` gives `::dds::wire::…`):

```toml
[dependencies]
zerodds = "1.0.0-rc.7"

[build-dependencies]
zerodds-build = "1.0.0-rc.7"
```

```rust,no_run
// build.rs
fn main() -> Result<(), zerodds_build::Error> {
    zerodds_build::Config::new()
        .dds_type_impls(true)
        .compile(&["idl/Robot.idl"])
}
```

```rust,ignore
// src/main.rs
#[allow(non_snake_case, unused_imports)]
mod robot {
    include!(concat!(env!("OUT_DIR"), "/Robot.rs"));
}
```

[`rust-facade`](https://github.com/zero-objects/zero-dds-snippets/tree/main/rust-facade) in zero-dds-snippets is a crate
built this way. The rule, and
`runtime_path` that names the root itself, are in the documentation of
`zerodds_build::Config::runtime_path`.

## Derives

`derive(DdsType)` and `derive(FlatStruct)` are re-exported
(`zerodds::DdsType` with `derive`, `zerodds::FlatStruct` with `flatdata`).
Their output names the crates they write for by the path the deriving
crate's manifest gives: with `zerodds` alone `::zerodds::codec` and
`::zerodds::flatdata`; with `zerodds-codec` or `zerodds-flatdata` among the
dependencies `::zerodds_codec` and `::zerodds_flatdata`.
`#[dds(crate = "…")]`, `#[wire(crate = "…")]` and `#[flat(crate = "…")]`
name another path.

## The C library

`zerodds-c-api` builds the C library `libzerodds` and has no Rust
library. A Rust crate that calls the C functions directly depends on
`zerodds-c-ffi`, the Rust half of that library:

```toml
[dependencies]
zerodds = "1.0.0-rc.7"
zerodds-c-ffi = "1.0.0-rc.7"
```

## Versions

Every module is the whole crate behind it, and every crate of the workspace
carries the workspace's version. A breaking change of a re-exported crate
is a breaking change of `zerodds`.

## Tests

```bash
cargo test -p zerodds
cargo test -p zerodds --features async,tokio,derive,flatdata,xml,rpc,recorder,monitor
```

The contract targets `tests/contract_<x>.rs` hold each re-export to the
crate behind it (projector #5601, "Crate tier").

## See also

* [`docs/architecture/02_architecture.md`](../../docs/architecture/02_architecture.md) —
  layered crate architecture.
* [`docs/doc-map/crates-languages-codegen.en.md`](../../docs/doc-map/crates-languages-codegen.en.md) —
  the Rust column, §7.8.
