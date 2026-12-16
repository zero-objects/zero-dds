// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors

//! Elixir endpoint ping-pong: raw generated codegen over UDP, plus the full
//! stack (generated `Zdgen.*` types + `ZeroDDS.*` endpoint SDK, sync `Client`
//! and async `AsyncReader` process/mailbox) with XRCE framing. Gated on
//! `elixir` on PATH. The generated module (`Ping`/`Pong`/`ZdCodec`), the wire
//! runtime (`ZeroddsWire.*`) and the SDK (`ZeroDDS.Wire`/`ZeroDDS.Client`/…)
//! live in disjoint namespaces, so all three are compiled side by side with
//! no clash, once per content (`codegen::elixir_ebin`), and the app script
//! runs with them on the code path (`elixir -pa`).

#![allow(clippy::expect_used, clippy::panic, clippy::print_stderr)]

use std::process::{Child, Command, Stdio};

use zerodds_endpoint_e2e::codegen::{
    Language, elixir_ebin, elixir_runtime_sources, endpoints_dir, source, tool_available,
};
use zerodds_endpoint_e2e::{Peer, bind_peer, ping_pong, xcdr2_reader, xcdr2_writer};
use zerodds_test_build_cache::Scratch;

fn elixir_available() -> bool {
    tool_available("elixir", "--version")
}

/// Absolute path to the canonical Elixir endpoint SDK (`endpoints/elixir`).
fn sdk_path() -> std::path::PathBuf {
    endpoints_dir("elixir").join("lib/zerodds.ex")
}

/// The generated `Ping`/`Pong` structs and the `ZdCodec` module.
fn gen_module() -> String {
    source(Language::Elixir)
}

/// The XCDR2 little-endian framing both directions use.
const ELIXIR_FRAMING: &str = "zd_framing = %ZeroddsWire.PlCdr1Framing{\n\
     \x20 pid_flags: :\"sentinel-must-understand\",\n\
     \x20 highest_short_id: 16128,\n\
     \x20 pad_declared_length: true,\n\
     \x20 pad_declared_optional_length: true,\n\
     \x20 member_must_understand: true,\n\
     \x20 pad_after_value: true\n\
     }\n";

/// The wire runtime, the SDK and the generated module, compiled once per
/// content. The generated structs are compiled before the script runs: a
/// struct cannot be used in the compilation context that defines it, so
/// `%Ping{}` in the script needs `Ping` to have been compiled already.
fn ebin() -> std::path::PathBuf {
    let mut sources = elixir_runtime_sources();
    sources.push(sdk_path());
    elixir_ebin("elixir-pingpong", &sources, &[("gen.ex", gen_module())])
}

/// Writes `<main>` to a scratch `.exs` and spawns
/// `elixir -pa <ebin> <script> <args...>`; the scratch directory lives as long
/// as the returned value, which the caller holds until the app has ended.
fn spawn_app(tag: &str, main: &str, args: &[&str]) -> (Child, Scratch) {
    let ebin = ebin();
    let scratch = Scratch::new(&format!("elixir_{tag}")).unwrap_or_else(|why| panic!("{why}"));
    let script = scratch.path().join("app.exs");
    std::fs::write(&script, main.replace("__FRAMING__", ELIXIR_FRAMING)).expect("write app.exs");
    let child = Command::new("elixir")
        .arg("-pa")
        .arg(&ebin)
        .arg(&script)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn elixir");
    (child, scratch)
}

// ---- 1) raw codegen over a plain UDP socket ----

const ELIXIR_RAW_MAIN: &str = r#"
[port] = System.argv()
{:ok, sock} = :gen_udp.open(0, [:binary, active: false])
__FRAMING__
zd_w = ZdCodec.zd_enc_Ping(ZeroddsWire.Writer.new(:le, 4, zd_framing, false), %Ping{seq: 1, msg: "hello from app"})
sample = ZeroddsWire.Writer.finish(zd_w)
:ok = :gen_udp.send(sock, {127, 0, 0, 1}, String.to_integer(port), sample)
{:ok, {_ip, _p, data}} = :gen_udp.recv(sock, 0, 90_000)
{pong, _} = ZdCodec.zd_dec_Pong(ZeroddsWire.Reader.new(data, :le, 4, zd_framing), :discard)
IO.puts("PONG seq=#{pong.seq} reply=#{pong.reply}")
"#;

/// zerodds-endpoint-elixir-1.0 §5 item 1: the Elixir app sends the `Ping` of the generated codec as a
/// bare XCDR2 datagram, without the XRCE frame; the test reads it with the
/// XCDR2 reader (DDS-XTypes 1.3 §7.4) and answers with a bare `Pong`, which
/// the app decodes and prints.
#[test]
#[ignore = "needs the Elixir toolchain; runs in integration-bindings-gnat-beam"]
fn endpoint_elixir_5_1_the_generated_codec_pings_without_the_xrce_frame() {
    if !elixir_available() {
        eprintln!("SKIP elixir raw udp: `elixir` not on PATH");
        return;
    }
    // The raw app sends a bare XCDR2 Ping (no XRCE frame); run a minimal peer.
    use std::net::UdpSocket;
    use std::time::Duration;
    let sock = UdpSocket::bind("127.0.0.1:0").expect("bind");
    let port = sock.local_addr().expect("addr").port();
    let (child, _scratch) = spawn_app("raw", ELIXIR_RAW_MAIN, &[&port.to_string()]);
    sock.set_read_timeout(Some(Duration::from_secs(30)))
        .expect("timeout");
    let mut buf = [0u8; 4096];
    let (n, app) = sock.recv_from(&mut buf).expect("recv");
    let mut r = xcdr2_reader(&buf[..n]);
    let seq = r.read_u32().expect("seq");
    let msg = r.read_string().expect("msg");
    assert_eq!((seq, msg.as_str()), (1, "hello from app"));
    let mut w = xcdr2_writer();
    w.write_u32(seq);
    w.write_string(&format!("pong:{msg}"));
    sock.send_to(&w.finish(), app).expect("send");
    let out = child.wait_with_output().expect("wait");
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("PONG seq=1 reply=pong:hello from app"),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

// ---- 2/3) full stack: generated types + endpoint SDK (sync/async) over XRCE ----
//
// A real `:gen_udp` transport (`%{deliver, receive}`) feeds the SDK. `receive`
// is non-blocking (10 ms recv timeout; any error — including a transient
// `:not_owner` during the async control handoff — maps to `nil` and retries).
// sync: `ZeroDDS.Client` polls in-process. async: `ZeroDDS.AsyncReader` owns the
// socket and pushes `{:zerodds_sample, body}` to our mailbox (BEAM idiom).

const ELIXIR_ENDPOINT_MAIN: &str = r#"
[mode, port] = System.argv()
peer_port = String.to_integer(port)
{:ok, sock} = :gen_udp.open(0, [:binary, active: false])

recv_fun = fn ->
  case :gen_udp.recv(sock, 0, 10) do
    {:ok, {_ip, _p, data}} -> data
    {:error, _} -> nil
  end
end

transport = %{
  deliver: fn frame ->
    :ok = :gen_udp.send(sock, {127, 0, 0, 1}, peer_port, frame)
    true
  end,
  receive: recv_fun
}

__FRAMING__
zd_w = ZdCodec.zd_enc_Ping(ZeroddsWire.Writer.new(:le, 4, zd_framing, false), %Ping{seq: 1, msg: "hello from app"})
sample = ZeroddsWire.Writer.finish(zd_w)

body =
  case mode do
    "async" ->
      # Write while the main process still owns the socket, then hand the
      # socket to the reader process and wait for the sample in our mailbox.
      c = ZeroDDS.Client.new(
          transport,
          ZeroDDS.Endpoint.object_id(0x001, ZeroDDS.Endpoint.objk_datawriter())
        )
      ZeroDDS.Client.write(c, sample)
      reader = ZeroDDS.AsyncReader.start(transport, self())
      :ok = :gen_udp.controlling_process(sock, reader)

      b =
        receive do
          {:zerodds_sample, body} -> body
        after
          90_000 -> raise("async: no pong")
        end

      ZeroDDS.AsyncReader.stop(reader)
      b

    _ ->
      c = ZeroDDS.Client.new(
          transport,
          ZeroDDS.Endpoint.object_id(0x001, ZeroDDS.Endpoint.objk_datawriter())
        )
      c = ZeroDDS.Client.write(c, sample)
      deadline = System.monotonic_time(:millisecond) + 90_000

      poll = fn poll ->
        case ZeroDDS.Client.poll(c) do
          nil ->
            if System.monotonic_time(:millisecond) > deadline do
              raise("sync: no pong")
            else
              poll.(poll)
            end

          b ->
            b
        end
      end

      poll.(poll)
  end

{pong, _} = ZdCodec.zd_dec_Pong(ZeroddsWire.Reader.new(body, :le, 4, zd_framing), :discard)
IO.puts("PONG seq=#{pong.seq} reply=#{pong.reply}")
"#;

fn endpoint_case(mode: &str) {
    if !elixir_available() {
        eprintln!("SKIP elixir endpoint {mode}: `elixir` not on PATH");
        return;
    }
    let peer: Peer = bind_peer().expect("bind peer");
    let (child, _scratch) = spawn_app(mode, ELIXIR_ENDPOINT_MAIN, &[mode, &peer.port.to_string()]);
    ping_pong(&peer, child, &format!("elixir/{mode}"));
}

/// DDS-XRCE 1.0 §8.3.5.8 and §8.3.5.10: the Elixir app sends its `Ping`
/// through the endpoint SDK's sync API as a `WRITE_DATA`; the Rust peer
/// decodes the frame with `zerodds-xrce` and the body with the XCDR2 reader
/// (DDS-XTypes 1.3 §7.4), and the app reads the `Pong` the peer sends as `DATA`.
#[test]
#[ignore = "needs the Elixir toolchain; runs in integration-bindings-gnat-beam"]
fn xrce_8_3_5_8_elixir_sync_app_writes_the_ping_and_reads_the_pong() {
    endpoint_case("sync");
}

/// DDS-XRCE 1.0 §8.3.5.8 and §8.3.5.10: the Elixir app sends its `Ping`
/// through the endpoint SDK's async API as a `WRITE_DATA`; the Rust peer
/// decodes the frame with `zerodds-xrce` and the body with the XCDR2 reader
/// (DDS-XTypes 1.3 §7.4), and the app reads the `Pong` the peer sends as `DATA`.
#[test]
#[ignore = "needs the Elixir toolchain; runs in integration-bindings-gnat-beam"]
fn xrce_8_3_5_8_elixir_async_app_writes_the_ping_and_reads_the_pong() {
    endpoint_case("async");
}
