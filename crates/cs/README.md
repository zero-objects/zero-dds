# ZeroDDS for C#

C# binding over the ZeroDDS C API (`libzerodds`) by P/Invoke, NativeAOT
compatible, with the IDL4-C# runtime. A .NET 8 solution, not a Cargo package.
Part of [**ZeroDDS**](../../README.md).

| Project | Content |
|---|---|
| `csharp/ZeroDDS` | the binding (NuGet package `ZeroDDS`) |
| `csharp/ZeroDDS.Cdr` | the `IDdsTopicType<T>` contract a generated `*TypeSupport` companion implements, bridged into `ZeroDDS`'s typed-topic path (`Typed.cs`) |
| `csharp/ZeroDDS.Tests` | xUnit tests of the binding over `libzerodds` |

Types come from `zerodds-idlc generate --lang c#`, which also emits the
`*TypeSupport` companion (`tools/idlc/src/csharp_support.rs`). The actual
XCDR2 codec is `runtime/csharp` (`ZeroDds.Wire.Writer`/`Reader`) — the
companion calls it directly. There is no second, hand-written codec in
this crate to keep in sync with it.

## Tests

```bash
cargo build -p zerodds-c-api
LD_LIBRARY_PATH=target/debug python3 tests/integration/with_domains.py 1 -- \
    dotnet test crates/cs/csharp/ZeroDDS.Tests   # .NET SDK 9 (global.json)
```

The merge job `merge-cs` (`ci/integration_scenarios.py`) runs them when a file
under `crates/cs` or `crates/zerodds-c-api` changes, each test by name
(`ci/foreign_tests.py`). The test of the runtime setting
`dcps.endpoint_qos_from_topic` (`EndpointQosTests`) runs itself as a child
`dotnet test` of the test assembly, once without `ZERODDS_ENDPOINT_QOS_FROM_TOPIC`
and once with it; it finds `dotnet` through `DOTNET_HOST_PATH`, the running
host or `PATH`.

## Endpoint QoS

`ZeroDDS.Qos.DataWriterQosPlaceholder` and `DataReaderQosPlaceholder` are the
`qos` of an endpoint's creation that names no QoS (DDS 1.4 §2.3.3,
§2.2.2.4.1.5, §2.2.2.5.2.5): `.Default` (DATAWRITER_QOS_DEFAULT, also a
constructor without QoS or with `null`) is the default the Publisher or
Subscriber holds (`Get/SetDefaultDataWriterQos`, `Get/SetDefaultDataReaderQos`),
with the runtime setting `dcps.endpoint_qos_from_topic` (env
`ZERODDS_ENDPOINT_QOS_FROM_TOPIC`) that default with the Topic QoS copied over
it; `.UseTopicQos` is that default with the Topic QoS copied over it, always.
A `DataWriterQos` / `DataReaderQos` is taken as it is. `GetQos` / `SetQos`
read and set an endpoint's QoS. The C# wire runtime has its self-test in
`runtime/csharp/run-tests.sh` (job `integration-bindings-dotnet`).
