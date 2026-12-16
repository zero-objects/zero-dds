// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors

//! Swift reliable-stream endpoint E2E. The swift app is the reliable
//! **sender** (`endpoints/swift/Reliable.swift`): it submits N samples on
//! `stream_id 0x80`, sends `WRITE_DATA`, and retransmits on `ACKNACK` from
//! the shared Rust [`ReliablePeer`], which injects loss. The samples are the
//! `Ping` of the codec the Swift generator writes from the IDL, so the run
//! checks IDL, generated codec and runtime together. And the async-writer
//! latency comparison. The unit and byte-golden tests and the runnable
//! example run in the endpoints-gate column of Swift. Gated on `swiftc`.
//!
//! `Reliable.swift` is compiled as its own `ZeroddsReliable` module (object +
//! `.swiftmodule`, `codegen::swift_module`) — the same recipe
//! `crates/endpoint-e2e/tests/swift.rs` uses for the ping-pong `Zerodds`
//! module — so it never collides with a generated IDL module's own wire-core
//! types. Module and app are built once per content (`codegen::swift_program`).

#![allow(clippy::expect_used, clippy::panic, clippy::print_stderr)]

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use zerodds_endpoint_e2e::codegen::{
    Language, source, swift_module, swift_program, swift_runtime_sources,
};
use zerodds_endpoint_e2e::{
    RELIABLE_SAMPLES, assert_reliable_pings, bind_reliable_peer, reliable_receive,
};

fn swiftc_available() -> bool {
    Command::new("swiftc").arg("--version").output().is_ok()
}

fn reliable_swift() -> String {
    format!(
        "{}/../../endpoints/swift/Reliable.swift",
        env!("CARGO_MANIFEST_DIR")
    )
}

// The reliable sender app: `e2e <port> <N>` submits N and recovers loss via
// ACKNACK-driven retransmit (direct `ReliableSender` usage, matching the
// spec's sender protocol); `bench <port>` reports the async-writer wait-free
// enqueue latency vs inline `sendto`.
const SWIFT_RELIABLE_MAIN: &str = r#"import Foundation
#if canImport(Glibc)
import Glibc
#endif
import ZeroddsReliable

final class UDP {
    let fd: Int32
    var peerAddr: sockaddr_in
    init(port: UInt16) {
        // Work on the local `s` so no closure captures `self` before both
        // stored properties are assigned (Swift init rule).
        // SOCK_DGRAM is Int32 on Darwin but a `__socket_type` enum on Glibc.
        #if canImport(Glibc)
        let s = socket(AF_INET, Int32(SOCK_DGRAM.rawValue), 0)
        #else
        let s = socket(AF_INET, SOCK_DGRAM, 0)
        #endif
        var local = sockaddr_in()
        local.sin_family = sa_family_t(AF_INET)
        local.sin_port = 0
        local.sin_addr.s_addr = inet_addr("127.0.0.1")
        _ = withUnsafePointer(to: &local) {
            $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                bind(s, $0, socklen_t(MemoryLayout<sockaddr_in>.size))
            }
        }
        let flags = fcntl(s, F_GETFL, 0)
        _ = fcntl(s, F_SETFL, flags | O_NONBLOCK)
        var p = sockaddr_in()
        p.sin_family = sa_family_t(AF_INET)
        p.sin_port = in_port_t(port).bigEndian
        p.sin_addr.s_addr = inet_addr("127.0.0.1")
        fd = s
        peerAddr = p
    }
    func send(_ frame: [UInt8]) {
        var p = peerAddr
        _ = frame.withUnsafeBytes { (raw: UnsafeRawBufferPointer) in
            withUnsafePointer(to: &p) {
                $0.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
                    sendto(fd, raw.baseAddress, raw.count, 0, sa, socklen_t(MemoryLayout<sockaddr_in>.size))
                }
            }
        }
    }
    func recvNonBlocking() -> [UInt8]? {
        var buf = [UInt8](repeating: 0, count: 8192)
        let n = buf.withUnsafeMutableBytes { (raw: UnsafeMutableRawBufferPointer) -> Int in
            recvfrom(fd, raw.baseAddress, raw.count, 0, nil, nil)
        }
        if n <= 0 { return nil }
        return Array(buf[0..<n])
    }
}

/// The DataWriter this app writes to (ObjectId = raw 0x001 + OBJK_DATAWRITER,
/// DDS-XRCE 1.0 7.2.1). It rides in every frame's BaseObjectRequest.
let writerId: UInt16 = 0x0015

/// `Ping(seq: i, msg: "reliable")`, written by the codec the Swift generator
/// writes from the IDL (`gen.swift`, compiled into this module with
/// `runtime/swift`).
func encodePing(_ i: Int) -> [UInt8] {
    let zdFraming = ZdPlCdr1Framing("sentinel-must-understand", 16128, true, true, true, true)
    let zdWriter = ZdWriter(ZdEndianness.little, 4, zdFraming, false)
    do {
        try zd_enc_Ping(zdWriter, Ping(seq: Int32(i), msg: "reliable"))
    } catch {
        FileHandle.standardError.write("encode failed: \(error)\n".data(using: .utf8)!)
        exit(1)
    }
    return zdWriter.finish()
}

func modeE2E(port: UInt16, n: Int) {
    let udp = UDP(port: port)
    let sender = ReliableSender()
    for i in 0..<n {
        let payload = encodePing(i)
        guard let seq = try? sender.submit(payload) else {
            FileHandle.standardError.write("submit failed\n".data(using: .utf8)!)
            exit(1)
        }
        udp.send(writeDataFrame(seq: seq, objectId: writerId, sample: payload))
    }
    let start = Date()
    var round = 0
    while sender.inFlightCount > 0 && round < 2000 {
        while let frame = udp.recvNonBlocking() {
            if let an = parseAckNack(frame) { sender.recvAckNack(an) }
        }
        if sender.inFlightCount == 0 { break }
        for seq in sender.inFlightSeqs() {
            if let data = sender.getInFlight(seq) {
                udp.send(writeDataFrame(seq: seq, objectId: writerId, sample: data))
            }
        }
        let nowMs = Int64(Date().timeIntervalSince(start) * 1000)
        if let hb = sender.pendingHeartbeat(nowMs: nowMs) {
            udp.send(heartbeatFrame(hb))
        }
        usleep(2000)
        round += 1
    }
    print("SENT count=\(n) rounds=\(round) inflight=\(sender.inFlightCount)")
}

func modeBench(port: UInt16) {
    let udp = UDP(port: port)
    let payload: [UInt8] = [1, 2, 3, 4]
    let m = 4000
    let frame = writeDataFrame(seq: 0, objectId: writerId, sample: payload)

    let t0 = Date()
    for _ in 0..<m { udp.send(frame) }
    let inlineNs = Int(Date().timeIntervalSince(t0) / Double(m) * 1_000_000_000)

    let writer = AsyncWriter(
        sendFn: { f in udp.send(f) }, recvFn: { udp.recvNonBlocking() }, objectId: writerId)
    writer.start()
    for _ in 0..<100 { _ = writer.write(payload) } // warmup
    var pushed = 0
    let t1 = Date()
    for _ in 0..<m {
        if writer.write(payload) { pushed += 1 }
    }
    let decNs = Int(Date().timeIntervalSince(t1) / Double(m) * 1_000_000_000)
    writer.close()
    print("BENCH decoupled_ns=\(decNs) inline_ns=\(inlineNs) pushed=\(pushed)/\(m)")
}

let args = CommandLine.arguments
let mode = args[1]
let port = UInt16(args[2]) ?? 0
if mode == "bench" {
    modeBench(port: port)
} else {
    let n = Int(args[3]) ?? 0
    modeE2E(port: port, n: n)
}
"#;

/// The reliable sender app: the generated codec, the runtime and
/// `SWIFT_RELIABLE_MAIN` against the `ZeroddsReliable` module, built once per
/// content for every mode. The path of the binary.
fn reliable_app() -> PathBuf {
    let module = swift_module(
        "swift-reliable-sdk",
        "ZeroddsReliable",
        Path::new(&reliable_swift()),
    );
    swift_program(
        "swift-reliable-app",
        "swiftrelapp",
        &[(module, "ZeroddsReliable")],
        &swift_runtime_sources(),
        &[
            (
                "gen.swift",
                format!("import Foundation\n{}", source(Language::Swift)),
            ),
            // `main.swift`: with the runtime and the generated codec beside
            // it, the module has several files, and only the one of that
            // name may hold top-level statements.
            ("main.swift", SWIFT_RELIABLE_MAIN.to_string()),
        ],
    )
}

fn spawn_app(mode: &str, port: u16, n: u32) -> Child {
    Command::new(reliable_app())
        .arg(mode)
        .arg(port.to_string())
        .arg(n.to_string())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn swift app")
}

fn loss_case(drop_every: Option<usize>, label: &str) {
    if !swiftc_available() {
        eprintln!("SKIP {label}: `swiftc` not on PATH");
        return;
    }
    let n = RELIABLE_SAMPLES;
    let peer = bind_reliable_peer(drop_every).expect("bind reliable peer");
    let child = spawn_app("e2e", peer.port, u32::try_from(n).expect("count"));
    let delivered = reliable_receive(&peer, child, label, n);
    assert_reliable_pings(label, &delivered, n);
}

/// reliable-endpoint 1.0 §5 point 3: the Swift app sends its samples on the
/// reliable stream (DDS-XRCE 1.0 §8.4.10, stream id 0x80); the Rust peer
/// drops datagrams and answers with ACKNACK (§8.3.5.11), and every sample
/// arrives once and in order.
#[test]
#[ignore = "needs the Swift toolchain; runs in integration-bindings-swift"]
fn reliable_5_3_swift_samples_arrive_in_order_despite_dropped_datagrams() {
    // Peer drops every 3rd distinct sample once -> the app must retransmit.
    loss_case(Some(3), "swift/loss");
}

/// reliable-endpoint 1.0 §5 point 4 and §2: the Swift producer's enqueue into
/// the async-decoupled writer costs less than the inline send it replaces,
/// which enters the kernel with `sendto`; both values are printed.
#[test]
#[ignore = "needs the Swift toolchain; runs in integration-bindings-swift"]
fn reliable_5_4_swift_the_producer_enqueue_costs_less_than_the_inline_send() {
    // Async-decoupled writer: wait-free queue push vs inline sendto.
    if !swiftc_available() {
        eprintln!("SKIP swift reliable latency bench: `swiftc` not on PATH");
        return;
    }
    let child = spawn_app("bench", 9, 0);
    let out = child.wait_with_output().expect("bench wait");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let line = stdout
        .lines()
        .find(|l| l.starts_with("BENCH "))
        .unwrap_or_else(|| {
            panic!(
                "no BENCH line\nstderr: {}",
                String::from_utf8_lossy(&out.stderr)
            )
        });
    let dec = parse_kv(line, "decoupled_ns=");
    let inl = parse_kv(line, "inline_ns=");
    eprintln!("swift async-writer latency: decoupled={dec} ns, inline(sendto)={inl} ns");
    assert!(
        dec < inl,
        "decoupled push ({dec} ns) must beat inline sendto ({inl} ns)"
    );
}

fn parse_kv(line: &str, key: &str) -> u64 {
    line.split_whitespace()
        .find_map(|tok| tok.strip_prefix(key))
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| panic!("missing {key} in `{line}`"))
}
