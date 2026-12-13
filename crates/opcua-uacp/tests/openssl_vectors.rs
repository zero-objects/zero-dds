// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! The RSA side of the secured SecurityPolicies (OPC 10000-7
//! `Basic256Sha256`, `Aes128_Sha256_RsaOaep`, `Aes256_Sha256_RsaPss`)
//! against OpenSSL.
//!
//! Oracle: `tests/fixtures/openssl_vectors.txt`, written by
//! `tests/fixtures/generate_openssl_vectors.py` with the OpenSSL command
//! line (the version is in the file's first line). Every signature and
//! every RSA-OAEP block in it comes from `openssl`; the OPN chunks are
//! OPC 10000-6 §6.7.2 (Figure 13, Tables 57, 58, 60, 61) laid out by the
//! script, not by this crate. The keys are the PKCS #8 fixtures
//! `rsa2048_a.der` (sender) and `rsa2048_b.der` (receiver).
//!
//! RSA-PKCS#1-v1.5 is deterministic, so this crate must write OpenSSL's
//! octets; RSA-PSS and RSA-OAEP are randomized, so this crate must accept
//! OpenSSL's.
#![cfg(feature = "crypto")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use rsa::pkcs8::DecodePrivateKey;
use sha2::{Digest, Sha256};
use zerodds_opcua_uacp::connection::{ChunkType, MessageType};
use zerodds_opcua_uacp::crypto::{
    CryptoError, RsaPrivateKey, SecurityPolicy, TryCryptoRng, TryRng, open_asymmetric_chunk,
    sign_with_policy, verify_with_policy,
};

const VECTORS: &str = include_str!("fixtures/openssl_vectors.txt");
const KEY_A: &[u8] = include_bytes!("fixtures/rsa2048_a.der");
const KEY_B: &[u8] = include_bytes!("fixtures/rsa2048_b.der");

fn vector(name: &str) -> Vec<u8> {
    let value = VECTORS
        .lines()
        .find_map(|l| l.strip_prefix(name)?.strip_prefix(' '))
        .unwrap_or_else(|| panic!("{name} missing in openssl_vectors.txt"));
    (0..value.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&value[i..i + 2], 16).unwrap())
        .collect()
}

fn number(name: &str) -> u32 {
    VECTORS
        .lines()
        .find_map(|l| l.strip_prefix(name)?.strip_prefix(' '))
        .unwrap()
        .parse()
        .unwrap()
}

fn key(der: &[u8]) -> RsaPrivateKey {
    RsaPrivateKey::from_pkcs8_der(der).expect("fixture key")
}

/// A deterministic SHA-256-CTR RNG (blinding and PSS salts only; the
/// assertions below do not depend on its output).
struct TestRng(u64);

impl TryRng for TestRng {
    type Error = core::convert::Infallible;
    fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
        let mut b = [0u8; 4];
        self.try_fill_bytes(&mut b)?;
        Ok(u32::from_le_bytes(b))
    }
    fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
        let mut b = [0u8; 8];
        self.try_fill_bytes(&mut b)?;
        Ok(u64::from_le_bytes(b))
    }
    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), Self::Error> {
        for chunk in dest.chunks_mut(32) {
            let d = Sha256::digest(self.0.to_le_bytes());
            chunk.copy_from_slice(&d[..chunk.len()]);
            self.0 += 1;
        }
        Ok(())
    }
}

impl TryCryptoRng for TestRng {}

/// OPC 10000-7 `Basic256Sha256` and `Aes128_Sha256_RsaOaep`:
/// AsymmetricSignatureAlgorithm RsaPkcs15-Sha2-256 (RFC 8017 §8.2). The
/// signature is a function of key and message alone, so it is OpenSSL's to
/// the octet — with the blinding of the private-key operation in place.
#[test]
fn uacs_6_7_2_the_pkcs1v15_signature_is_the_one_openssl_writes() {
    let sender = key(KEY_A);
    let message = vector("message");
    let expected = vector("pkcs1v15_sha256");
    for policy in [
        SecurityPolicy::Basic256Sha256,
        SecurityPolicy::Aes128Sha256RsaOaep,
    ] {
        for seed in [1, 2] {
            let ours =
                sign_with_policy(&mut TestRng(seed), policy, &sender, &message).expect("sign");
            assert_eq!(ours, expected, "{policy:?}, RNG seed {seed}");
        }
        verify_with_policy(policy, &sender.to_public_key(), &message, &expected)
            .expect("verify OpenSSL's signature");
    }
}

/// OPC 10000-7 `Aes256_Sha256_RsaPss`: AsymmetricSignatureAlgorithm
/// RsaPss-Sha2-256 (RFC 8017 §8.1, MGF1-SHA-256, a 32-octet salt). OpenSSL's
/// signature verifies; a flipped bit and the PKCS#1-v1.5 reading do not.
#[test]
fn uacs_6_7_2_the_pss_signature_of_openssl_verifies() {
    let public = key(KEY_A).to_public_key();
    let message = vector("message");
    let signature = vector("pss_sha256");
    verify_with_policy(
        SecurityPolicy::Aes256Sha256RsaPss,
        &public,
        &message,
        &signature,
    )
    .expect("verify OpenSSL's PSS signature");

    let mut flipped = signature.clone();
    flipped[100] ^= 0x01;
    assert_eq!(
        verify_with_policy(
            SecurityPolicy::Aes256Sha256RsaPss,
            &public,
            &message,
            &flipped
        ),
        Err(CryptoError::BadSignature)
    );
    assert_eq!(
        verify_with_policy(
            SecurityPolicy::Basic256Sha256,
            &public,
            &message,
            &signature
        ),
        Err(CryptoError::BadSignature)
    );
}

/// OPC 10000-6 §6.7.2: an OPN chunk made with OpenSSL — RSA-OAEP with
/// SHA-1 (SHA-256 for `Aes256_Sha256_RsaPss`) to the receiver's key, the
/// sender's PKCS#1-v1.5 (PSS) signature — opens to its SequenceHeader and
/// body under the receiver's key and the sender's public key.
#[test]
fn uacs_6_7_2_an_opn_chunk_of_openssl_opens() {
    let receiver = key(KEY_B);
    let sender_public = key(KEY_A).to_public_key();
    for (name, policy) in [
        ("opn_basic256sha256", SecurityPolicy::Basic256Sha256),
        (
            "opn_aes128_sha256_rsaoaep",
            SecurityPolicy::Aes128Sha256RsaOaep,
        ),
        (
            "opn_aes256_sha256_rsapss",
            SecurityPolicy::Aes256Sha256RsaPss,
        ),
    ] {
        let chunk = vector(name);
        let opened =
            open_asymmetric_chunk(&mut TestRng(7), policy, &receiver, &sender_public, &chunk)
                .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(
            opened.message_type,
            MessageType::OpenSecureChannel,
            "{name}"
        );
        assert_eq!(opened.chunk_type, ChunkType::Final, "{name}");
        assert_eq!(opened.channel_id, number("opn_channel_id"), "{name}");
        assert_eq!(opened.token_id, None, "{name}");
        assert_eq!(
            opened.sequence_number,
            number("opn_sequence_number"),
            "{name}"
        );
        assert_eq!(opened.request_id, number("opn_request_id"), "{name}");
        assert_eq!(opened.body, vector("opn_body"), "{name}");
    }
}

/// The OAEP digest and the signature scheme are the policy's: the
/// `Aes256_Sha256_RsaPss` chunk of OpenSSL does not open as
/// `Basic256Sha256`, nor the `Basic256Sha256` chunk as
/// `Aes256_Sha256_RsaPss`.
#[test]
fn uacs_6_7_2_an_opn_chunk_of_openssl_does_not_open_under_another_policy() {
    let receiver = key(KEY_B);
    let sender_public = key(KEY_A).to_public_key();
    for (name, policy) in [
        ("opn_aes256_sha256_rsapss", SecurityPolicy::Basic256Sha256),
        ("opn_basic256sha256", SecurityPolicy::Aes256Sha256RsaPss),
    ] {
        assert!(
            open_asymmetric_chunk(
                &mut TestRng(7),
                policy,
                &receiver,
                &sender_public,
                &vector(name)
            )
            .is_err(),
            "{name} as {policy:?}"
        );
    }
}
