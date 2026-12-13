#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 ZeroDDS Contributors
"""Writes openssl_vectors.txt: RSA outputs of the OpenSSL command line for
the three secured SecurityPolicies of crates/opcua-uacp/src/crypto.rs, read
by tests/openssl_vectors.rs. Nothing in it comes from ZeroDDS code: every
signature and every RSA-OAEP block is made by `openssl`, the layout of the
OPN chunks is OPC 10000-6 §6.7.2 (Figure 13, Tables 57, 58, 60, 61) written
out here in Python.

Keys: rsa2048_a.der (the sender, signs) and rsa2048_b.der (the receiver,
decrypts), the PKCS #8 fixtures the unit tests of crypto.rs use.

    cd crates/opcua-uacp/tests/fixtures
    python3 generate_openssl_vectors.py

The signatures with RSA-PKCS#1-v1.5 are deterministic; RSA-PSS and RSA-OAEP
draw OpenSSL's randomness, so a second run writes other octets for those.
"""
from __future__ import annotations

import hashlib
import struct
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
KEY_A = HERE / "rsa2048_a.der"
KEY_B = HERE / "rsa2048_b.der"
OUT = HERE / "openssl_vectors.txt"

# The message the stand-alone signatures sign.
MESSAGE = b"OPC 10000-6 6.7.2 asymmetric signature, known answer from OpenSSL"

# (name, URI, OAEP digest, signature scheme) per OPC 10000-7.
POLICIES = [
    ("basic256sha256", "http://opcfoundation.org/UA/SecurityPolicy#Basic256Sha256", "sha1", "pkcs1"),
    (
        "aes128_sha256_rsaoaep",
        "http://opcfoundation.org/UA/SecurityPolicy#Aes128_Sha256_RsaOaep",
        "sha1",
        "pkcs1",
    ),
    (
        "aes256_sha256_rsapss",
        "http://opcfoundation.org/UA/SecurityPolicy#Aes256_Sha256_RsaPss",
        "sha256",
        "pss",
    ),
]

# Fields of the OPN chunks.
SENDER_CERT = b"openssl-sender-der-cert"
RECEIVER_CERT = b"openssl-receiver-der-cert"
CHANNEL_ID = 0
SEQUENCE_NUMBER = 51
REQUEST_ID = 7
BODY = b"\x01\xbe\x01OpenSecureChannelRequest body from the OpenSSL vector\xff"

KEY_BYTES = 256  # RSA-2048, both keys.


def openssl(*args: str, data: bytes) -> bytes:
    return subprocess.run(
        ["openssl", *args], input=data, stdout=subprocess.PIPE, check=True
    ).stdout


def sign(scheme: str, data: bytes) -> bytes:
    opts = ["dgst", "-sha256", "-sign", str(KEY_A), "-keyform", "DER"]
    if scheme == "pss":
        opts += [
            "-sigopt", "rsa_padding_mode:pss",
            "-sigopt", "rsa_pss_saltlen:32",
            "-sigopt", "rsa_mgf1_md:sha256",
        ]
    sig = openssl(*opts, data=data)
    assert len(sig) == KEY_BYTES, len(sig)
    return sig


def oaep_encrypt(digest: str, block: bytes) -> bytes:
    ct = openssl(
        "pkeyutl", "-encrypt", "-inkey", str(KEY_B), "-keyform", "DER",
        "-pkeyopt", "rsa_padding_mode:oaep",
        "-pkeyopt", f"rsa_oaep_md:{digest}",
        "-pkeyopt", f"rsa_mgf1_md:{digest}",
        data=block,
    )
    assert len(ct) == KEY_BYTES, len(ct)
    return ct


def ua_bytes(b: bytes) -> bytes:
    """A String or ByteString (OPC 10000-6 §5.2.2.4, §5.2.2.7)."""
    return struct.pack("<i", len(b)) + b if b else struct.pack("<i", -1)


def opn_chunk(uri: str, digest: str, scheme: str) -> bytes:
    overhead = 66 if digest == "sha256" else 42  # 2 * hLen + 2
    plain_block = KEY_BYTES - overhead
    sig_len = KEY_BYTES
    sec_header = (
        ua_bytes(uri.encode())
        + ua_bytes(SENDER_CERT)
        + ua_bytes(hashlib.sha1(RECEIVER_CERT).digest())
    )
    plain = struct.pack("<II", SEQUENCE_NUMBER, REQUEST_ID) + BODY
    # PaddingSize and Padding: every octet the PaddingSize (Table 61); no
    # ExtraPaddingSize for a 2048-bit receiver key.
    pad_count = (plain_block - (len(plain) + 1 + sig_len) % plain_block) % plain_block
    padding = bytes([pad_count]) * (1 + pad_count)
    cipher_len = (len(plain) + len(padding) + sig_len) // plain_block * KEY_BYTES
    message_size = 8 + 4 + len(sec_header) + cipher_len
    header = b"OPNF" + struct.pack("<II", message_size, CHANNEL_ID) + sec_header
    signature = sign(scheme, header + plain + padding)
    region = plain + padding + signature
    assert len(region) % plain_block == 0
    ciphertext = b"".join(
        oaep_encrypt(digest, region[i : i + plain_block])
        for i in range(0, len(region), plain_block)
    )
    chunk = header + ciphertext
    assert len(chunk) == message_size
    return chunk


def main() -> int:
    version = openssl("version", data=b"").decode().strip()
    lines = [
        f"# Written by generate_openssl_vectors.py with {version}.",
        f"message {MESSAGE.hex()}",
        f"pkcs1v15_sha256 {sign('pkcs1', MESSAGE).hex()}",
        f"pss_sha256 {sign('pss', MESSAGE).hex()}",
        f"opn_sender_cert {SENDER_CERT.hex()}",
        f"opn_receiver_cert {RECEIVER_CERT.hex()}",
        f"opn_channel_id {CHANNEL_ID}",
        f"opn_sequence_number {SEQUENCE_NUMBER}",
        f"opn_request_id {REQUEST_ID}",
        f"opn_body {BODY.hex()}",
    ]
    for name, uri, digest, scheme in POLICIES:
        lines.append(f"opn_{name} {opn_chunk(uri, digest, scheme).hex()}")
    OUT.write_text("\n".join(lines) + "\n")
    print(f"wrote {OUT.name} ({version})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
