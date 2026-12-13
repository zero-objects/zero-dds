// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! Secured SecureChannel cryptography (OPC-UA Part 6 §6.7) — the secured
//! SecurityPolicies on top of the plaintext `None` framing in
//! [`crate::securechannel`]. Feature `crypto`.
//!
//! Implements, per Part 7 SecurityPolicies:
//!
//! - **`Basic256Sha256`** — asym RSA-OAEP(SHA1) + RSA-PKCS#1-v1.5(SHA256),
//!   sym AES-256-CBC + HMAC-SHA256, key derivation P-SHA256.
//! - **`Aes128_Sha256_RsaOaep`** — as above but AES-128-CBC.
//! - **`Aes256_Sha256_RsaPss`** — asym RSA-OAEP(SHA256) + RSA-PSS(SHA256),
//!   sym AES-256-CBC + HMAC-SHA256.
//!
//! The chunk security layout (§6.7.2): the region from the `SequenceHeader`
//! onward is `SequenceHeader || Body || Padding || Signature`; the signature
//! covers everything from the `MessageHeader` through the padding (computed on
//! the plaintext), then that region is encrypted. `Sign` mode keeps the
//! plaintext and appends the signature without padding/encryption.
//!
//! Key derivation (§6.7.6): `P_SHA256(secret = remoteNonce, seed = localNonce)`
//! yields `SigningKey || EncryptingKey || InitializationVector`.
//!
//! The RSA operations are those of `rsa` 0.10, the first release outside
//! RUSTSEC-2023-0071 (the Marvin attack). Every operation with the private
//! key — the OAEP decryption of an `OPN` and both signature schemes — is
//! blinded with the caller's RNG; blinding changes neither a decrypted
//! plaintext nor an RSA-PKCS#1-v1.5 signature.

use alloc::vec::Vec;

use aes::cipher::block_padding::NoPadding;
use aes::cipher::{BlockDecryptMut, BlockEncryptMut, KeyIvInit};
use hmac::{Hmac, KeyInit, Mac};
use rsa::traits::PublicKeyParts;
use sha1::Sha1;
use sha2::{Digest, Sha256};

use zerodds_opcua_pubsub::{UaReader, UaWriter};

use crate::connection::{ChunkType, MessageHeader, MessageType};

/// Re-exports for configuring secured Client/Server endpoints: the RSA key
/// types of `rsa` 0.10 (there `PrivateKey`/`PublicKey`) under the names this
/// API has always used, and the `rand_core` 0.10 RNG traits. The operations
/// take any [`TryCryptoRng`]; a secured endpoint holds a boxed
/// [`CryptoRng`] (an infallible one, e.g. `rand_core::UnwrapErr` around
/// `getrandom::SysRng`).
pub use rsa::rand_core::{CryptoRng, Rng, TryCryptoRng, TryRng};
pub use rsa::{PrivateKey as RsaPrivateKey, PublicKey as RsaPublicKey};

type HmacSha256 = Hmac<Sha256>;
type Aes128CbcEnc = cbc::Encryptor<aes::Aes128>;
type Aes128CbcDec = cbc::Decryptor<aes::Aes128>;
type Aes256CbcEnc = cbc::Encryptor<aes::Aes256>;
type Aes256CbcDec = cbc::Decryptor<aes::Aes256>;

/// Symmetric AES-CBC block size (and IV length) in bytes.
pub const CBC_BLOCK: usize = 16;
/// HMAC-SHA256 signature length in bytes.
pub const HMAC_SHA256_LEN: usize = 32;

/// An error from a SecureChannel cryptographic operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CryptoError {
    /// A key/IV had the wrong length for the cipher.
    BadKeyLength,
    /// RSA encryption/decryption failed.
    Rsa,
    /// A signature did not verify.
    BadSignature,
    /// The chunk was malformed (truncated, bad padding, wrong size).
    Malformed(&'static str),
}

impl core::fmt::Display for CryptoError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::BadKeyLength => write!(f, "bad key/IV length"),
            Self::Rsa => write!(f, "RSA operation failed"),
            Self::BadSignature => write!(f, "signature verification failed"),
            Self::Malformed(m) => write!(f, "malformed secured chunk: {m}"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for CryptoError {}

// ---------------------------------------------------------------------------
// SecurityPolicy.
// ---------------------------------------------------------------------------

/// A secured OPC-UA SecurityPolicy (Part 7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityPolicy {
    /// `Basic256Sha256`: AES-256-CBC, RSA-OAEP(SHA1), RSA-PKCS#1-v1.5(SHA256).
    Basic256Sha256,
    /// `Aes128_Sha256_RsaOaep`: AES-128-CBC, RSA-OAEP(SHA1), RSA-PKCS#1-v1.5.
    Aes128Sha256RsaOaep,
    /// `Aes256_Sha256_RsaPss`: AES-256-CBC, RSA-OAEP(SHA256), RSA-PSS(SHA256).
    Aes256Sha256RsaPss,
}

impl SecurityPolicy {
    /// The SecurityPolicy URI.
    #[must_use]
    pub const fn uri(self) -> &'static str {
        match self {
            Self::Basic256Sha256 => "http://opcfoundation.org/UA/SecurityPolicy#Basic256Sha256",
            Self::Aes128Sha256RsaOaep => {
                "http://opcfoundation.org/UA/SecurityPolicy#Aes128_Sha256_RsaOaep"
            }
            Self::Aes256Sha256RsaPss => {
                "http://opcfoundation.org/UA/SecurityPolicy#Aes256_Sha256_RsaPss"
            }
        }
    }

    /// Parses a SecurityPolicy from its URI.
    #[must_use]
    pub fn from_uri(uri: &str) -> Option<Self> {
        [
            Self::Basic256Sha256,
            Self::Aes128Sha256RsaOaep,
            Self::Aes256Sha256RsaPss,
        ]
        .into_iter()
        .find(|p| p.uri() == uri)
    }

    /// Symmetric encryption key length in bytes (AES-128 = 16, AES-256 = 32).
    #[must_use]
    pub const fn sym_enc_key_len(self) -> usize {
        match self {
            Self::Aes128Sha256RsaOaep => 16,
            Self::Basic256Sha256 | Self::Aes256Sha256RsaPss => 32,
        }
    }

    /// Symmetric signing (HMAC) key length in bytes.
    #[must_use]
    pub const fn sym_sig_key_len(self) -> usize {
        HMAC_SHA256_LEN
    }

    /// `true` if the asymmetric encryption uses RSA-OAEP with SHA-256 (else
    /// SHA-1).
    #[must_use]
    pub const fn oaep_sha256(self) -> bool {
        matches!(self, Self::Aes256Sha256RsaPss)
    }

    /// `true` if the asymmetric signature uses RSA-PSS (else RSA-PKCS#1-v1.5).
    #[must_use]
    pub const fn asym_pss(self) -> bool {
        matches!(self, Self::Aes256Sha256RsaPss)
    }

    /// RSA-OAEP plaintext overhead in bytes (`2*hashLen + 2`).
    #[must_use]
    pub const fn oaep_overhead(self) -> usize {
        if self.oaep_sha256() { 66 } else { 42 }
    }
}

// ---------------------------------------------------------------------------
// Key derivation (§6.7.6).
// ---------------------------------------------------------------------------

/// Derived symmetric keys for one direction (§6.7.6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DerivedKeys {
    /// HMAC signing key.
    pub signing: Vec<u8>,
    /// AES encryption key.
    pub encrypting: Vec<u8>,
    /// AES-CBC initialization vector.
    pub iv: Vec<u8>,
}

fn hmac(secret: &[u8], data: &[u8]) -> Result<[u8; 32], CryptoError> {
    let mut m =
        <HmacSha256 as KeyInit>::new_from_slice(secret).map_err(|_| CryptoError::BadKeyLength)?;
    m.update(data);
    Ok(m.finalize().into_bytes().into())
}

/// The P-SHA256 pseudo-random function (RFC 5246 §5 / OPC-UA §6.7.6).
///
/// # Errors
/// [`CryptoError::BadKeyLength`] only if the HMAC key is unusable (never for a
/// nonce).
pub fn p_sha256(secret: &[u8], seed: &[u8], out_len: usize) -> Result<Vec<u8>, CryptoError> {
    let mut out = Vec::with_capacity(out_len + 32);
    // A(1) = HMAC(secret, seed).
    let mut a = hmac(secret, seed)?;
    while out.len() < out_len {
        // output += HMAC(secret, A(i) || seed)
        let mut m = <HmacSha256 as KeyInit>::new_from_slice(secret)
            .map_err(|_| CryptoError::BadKeyLength)?;
        m.update(&a);
        m.update(seed);
        out.extend_from_slice(&m.finalize().into_bytes());
        // A(i+1) = HMAC(secret, A(i))
        a = hmac(secret, &a)?;
    }
    out.truncate(out_len);
    Ok(out)
}

/// Derives the keys used to protect messages this endpoint **sends to** /
/// **receives from** the peer.
///
/// Per §6.7.6 a sender derives its keys with `secret = remoteNonce`,
/// `seed = localNonce`; the receiver mirrors this. Returns `SigningKey`,
/// `EncryptingKey`, `IV` for `secret`/`seed`.
///
/// # Errors
/// [`CryptoError`] only on an unusable HMAC key (never for a nonce).
pub fn derive_keys(
    policy: SecurityPolicy,
    secret_nonce: &[u8],
    seed_nonce: &[u8],
) -> Result<DerivedKeys, CryptoError> {
    let sig = policy.sym_sig_key_len();
    let enc = policy.sym_enc_key_len();
    let total = sig + enc + CBC_BLOCK;
    let block = p_sha256(secret_nonce, seed_nonce, total)?;
    Ok(DerivedKeys {
        signing: block[..sig].to_vec(),
        encrypting: block[sig..sig + enc].to_vec(),
        iv: block[sig + enc..].to_vec(),
    })
}

// ---------------------------------------------------------------------------
// Symmetric primitives.
// ---------------------------------------------------------------------------

fn aes_cbc_encrypt(key: &[u8], iv: &[u8], data: &[u8]) -> Result<Vec<u8>, CryptoError> {
    match key.len() {
        16 => Ok(Aes128CbcEnc::new_from_slices(key, iv)
            .map_err(|_| CryptoError::BadKeyLength)?
            .encrypt_padded_vec_mut::<NoPadding>(data)),
        32 => Ok(Aes256CbcEnc::new_from_slices(key, iv)
            .map_err(|_| CryptoError::BadKeyLength)?
            .encrypt_padded_vec_mut::<NoPadding>(data)),
        _ => Err(CryptoError::BadKeyLength),
    }
}

fn aes_cbc_decrypt(key: &[u8], iv: &[u8], data: &[u8]) -> Result<Vec<u8>, CryptoError> {
    match key.len() {
        16 => Aes128CbcDec::new_from_slices(key, iv)
            .map_err(|_| CryptoError::BadKeyLength)?
            .decrypt_padded_vec_mut::<NoPadding>(data)
            .map_err(|_| CryptoError::Malformed("AES-CBC block misalignment")),
        32 => Aes256CbcDec::new_from_slices(key, iv)
            .map_err(|_| CryptoError::BadKeyLength)?
            .decrypt_padded_vec_mut::<NoPadding>(data)
            .map_err(|_| CryptoError::Malformed("AES-CBC block misalignment")),
        _ => Err(CryptoError::BadKeyLength),
    }
}

fn hmac_sign(key: &[u8], data: &[u8]) -> Result<[u8; 32], CryptoError> {
    hmac(key, data)
}

fn hmac_verify(key: &[u8], data: &[u8], sig: &[u8]) -> Result<(), CryptoError> {
    let mut m =
        <HmacSha256 as KeyInit>::new_from_slice(key).map_err(|_| CryptoError::BadKeyLength)?;
    m.update(data);
    m.verify_slice(sig).map_err(|_| CryptoError::BadSignature)
}

// ---------------------------------------------------------------------------
// Asymmetric primitives.
// ---------------------------------------------------------------------------

/// RSA-OAEP encrypts `plaintext` (already a multiple of the plaintext block
/// size) to the peer's public key, block by block. OAEP and MGF1 use the
/// same digest, the label is empty (Part 7, `RsaEncryption_Sha1` /
/// `RsaEncryption_Sha256`); `rng` draws the OAEP seed.
fn rsa_oaep_encrypt<R: TryCryptoRng + ?Sized>(
    rng: &mut R,
    pubkey: &RsaPublicKey,
    sha256: bool,
    plaintext: &[u8],
) -> Result<Vec<u8>, CryptoError> {
    let plain_block = pubkey.size() - if sha256 { 66 } else { 42 };
    let mut out = Vec::new();
    for chunk in plaintext.chunks(plain_block) {
        let ct = if sha256 {
            pubkey.oaep_encrypt_with_rng::<Sha256, _>(rng, chunk)
        } else {
            pubkey.oaep_encrypt_with_rng::<Sha1, _>(rng, chunk)
        }
        .map_err(|_| CryptoError::Rsa)?;
        out.extend_from_slice(&ct);
    }
    Ok(out)
}

/// RSA-OAEP decrypts `ciphertext` (a multiple of the key size) with our private
/// key, block by block, each private-key operation blinded with `rng`.
fn rsa_oaep_decrypt<R: TryCryptoRng + ?Sized>(
    rng: &mut R,
    privkey: &RsaPrivateKey,
    sha256: bool,
    ciphertext: &[u8],
) -> Result<Vec<u8>, CryptoError> {
    let key_bytes = privkey.size();
    if ciphertext.is_empty() || !ciphertext.len().is_multiple_of(key_bytes) {
        return Err(CryptoError::Malformed(
            "RSA ciphertext not a key-size multiple",
        ));
    }
    let mut out = Vec::new();
    for block in ciphertext.chunks(key_bytes) {
        let pt = if sha256 {
            privkey.oaep_decrypt_with_rng::<Sha256, _>(rng, block)
        } else {
            privkey.oaep_decrypt_with_rng::<Sha1, _>(rng, block)
        }
        .map_err(|_| CryptoError::Rsa)?;
        out.extend_from_slice(&pt);
    }
    Ok(out)
}

/// RSA signs `data` (RSA-PSS with a 32-octet salt, or RSA-PKCS#1-v1.5, both
/// over SHA-256). `rng` blinds the private-key operation and, for PSS, draws
/// the salt; a PKCS#1-v1.5 signature does not depend on it.
fn rsa_sign<R: TryCryptoRng + ?Sized>(
    rng: &mut R,
    privkey: &RsaPrivateKey,
    pss: bool,
    data: &[u8],
) -> Result<Vec<u8>, CryptoError> {
    if pss {
        privkey.pss_sign_with_rng::<Sha256, _>(rng, data)
    } else {
        privkey.pkcs1v15_sign_with_rng::<Sha256, _>(rng, data)
    }
    .map_err(|_| CryptoError::Rsa)
}

/// RSA verifies a signature over `data` (RSA-PSS requires the 32-octet salt
/// of [`rsa_sign`]).
fn rsa_verify(
    pubkey: &RsaPublicKey,
    pss: bool,
    data: &[u8],
    sig: &[u8],
) -> Result<(), CryptoError> {
    if pss {
        pubkey.pss_verify::<Sha256>(data, sig)
    } else {
        pubkey.pkcs1v15_verify::<Sha256>(data, sig)
    }
    .map_err(|_| CryptoError::BadSignature)
}

/// Signs `data` with the AsymmetricSignatureAlgorithm of `policy`.
///
/// Part 4 §6.1.8 defines the application- and user-token signatures of
/// CreateSession/ActivateSession as an RSA signature over the peer's
/// ApplicationInstanceCertificate concatenated with the last nonce; this is
/// the primitive that produces them. See [`signature_data`] for the exact byte
/// sequence to pass in.
///
/// # Errors
/// [`CryptoError::Rsa`] if the RSA operation fails, the RNG included.
pub fn sign_with_policy<R: TryCryptoRng + ?Sized>(
    rng: &mut R,
    policy: SecurityPolicy,
    private_key: &RsaPrivateKey,
    data: &[u8],
) -> Result<Vec<u8>, CryptoError> {
    rsa_sign(rng, private_key, policy.asym_pss(), data)
}

/// Verifies a [`sign_with_policy`] signature.
///
/// # Errors
/// [`CryptoError::BadSignature`] if the signature does not verify.
pub fn verify_with_policy(
    policy: SecurityPolicy,
    public_key: &RsaPublicKey,
    data: &[u8],
    signature: &[u8],
) -> Result<(), CryptoError> {
    rsa_verify(public_key, policy.asym_pss(), data, signature)
}

/// The byte sequence Part 4 §6.1.8 signs: the peer's DER certificate followed
/// by the last nonce it sent.
#[must_use]
pub fn signature_data(peer_certificate: &[u8], peer_nonce: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(peer_certificate.len() + peer_nonce.len());
    out.extend_from_slice(peer_certificate);
    out.extend_from_slice(peer_nonce);
    out
}

/// The SHA-1 thumbprint of a DER certificate (used in the
/// `AsymmetricAlgorithmSecurityHeader.ReceiverCertificateThumbprint`).
#[must_use]
pub fn sha1_thumbprint(der_certificate: &[u8]) -> Vec<u8> {
    Sha1::digest(der_certificate).to_vec()
}

// ---------------------------------------------------------------------------
// Symmetric chunk security (MSG / CLO).
// ---------------------------------------------------------------------------

/// Whether a chunk is signed only, or signed and encrypted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecuredMode {
    /// `MessageSecurityMode::Sign` — signature appended, no encryption/padding.
    Sign,
    /// `MessageSecurityMode::SignAndEncrypt` — padded, signed, then encrypted.
    SignAndEncrypt,
}

/// Builds a fully secured symmetric (`MSG`/`CLO`) chunk:
/// `MessageHeader || ChannelId || TokenId || protect(SequenceHeader || Body)`.
///
/// `keys` are this endpoint's **send** keys. The symmetric signature is always
/// HMAC-SHA256 across the secured policies, so no policy argument is needed.
///
/// # Errors
/// [`CryptoError`] on a bad key/IV length.
#[allow(clippy::too_many_arguments)]
pub fn build_symmetric_chunk(
    mode: SecuredMode,
    keys: &DerivedKeys,
    message_type: MessageType,
    channel_id: u32,
    token_id: u32,
    sequence_number: u32,
    request_id: u32,
    body: &[u8],
) -> Result<Vec<u8>, CryptoError> {
    build_symmetric_chunk_typed(
        mode,
        keys,
        message_type,
        ChunkType::Final,
        channel_id,
        token_id,
        sequence_number,
        request_id,
        body,
    )
}

/// [`build_symmetric_chunk`] with an explicit `IsFinal` byte, for the
/// intermediate (`C`) and abort (`A`) chunks of a chunked Message
/// (Part 6 §6.7.2.2 / §6.7.3).
///
/// # Errors
/// [`CryptoError`] on a bad key/IV length.
#[allow(clippy::too_many_arguments)]
pub fn build_symmetric_chunk_typed(
    mode: SecuredMode,
    keys: &DerivedKeys,
    message_type: MessageType,
    chunk_type: ChunkType,
    channel_id: u32,
    token_id: u32,
    sequence_number: u32,
    request_id: u32,
    body: &[u8],
) -> Result<Vec<u8>, CryptoError> {
    let sig_len = HMAC_SHA256_LEN;

    // Plaintext region after the headers: SequenceHeader || Body.
    let mut plain = Vec::with_capacity(8 + body.len());
    plain.extend_from_slice(&sequence_number.to_le_bytes());
    plain.extend_from_slice(&request_id.to_le_bytes());
    plain.extend_from_slice(body);

    // Padding (SignAndEncrypt only): make SeqHeader+Body+1+pad+sig a block
    // multiple.
    let padding = match mode {
        SecuredMode::Sign => Vec::new(),
        SecuredMode::SignAndEncrypt => {
            let pre = plain.len() + 1 + sig_len;
            let pad_count = (CBC_BLOCK - (pre % CBC_BLOCK)) % CBC_BLOCK;
            let pad_byte = u8::try_from(pad_count).map_err(|_| CryptoError::BadKeyLength)?;
            // PaddingSize byte (== pad_byte) followed by pad_count bytes (each
            // == pad_byte): all 1 + pad_count bytes hold the same value.
            alloc::vec![pad_byte; 1 + pad_count]
        }
    };

    // MessageSize is known now (CBC preserves length).
    let signed_len = 8 + 4 + 4 + plain.len() + padding.len();
    let message_size = u32::try_from(signed_len + sig_len)
        .map_err(|_| CryptoError::Malformed("message too large"))?;

    let mut header = Vec::with_capacity(16);
    {
        let mut w = UaWriter::new();
        MessageHeader {
            message_type,
            chunk_type,
            message_size,
        }
        .encode(&mut w);
        header.extend_from_slice(w.as_slice());
    }
    header.extend_from_slice(&channel_id.to_le_bytes());
    header.extend_from_slice(&token_id.to_le_bytes());

    // Signature over MessageHeader..Padding (plaintext).
    let mut signed = Vec::with_capacity(signed_len);
    signed.extend_from_slice(&header);
    signed.extend_from_slice(&plain);
    signed.extend_from_slice(&padding);
    let signature = hmac_sign(&keys.signing, &signed)?;

    let mut out = Vec::with_capacity(message_size as usize);
    out.extend_from_slice(&header);
    match mode {
        SecuredMode::Sign => {
            out.extend_from_slice(&plain);
            out.extend_from_slice(&signature);
        }
        SecuredMode::SignAndEncrypt => {
            let mut region = Vec::with_capacity(plain.len() + padding.len() + sig_len);
            region.extend_from_slice(&plain);
            region.extend_from_slice(&padding);
            region.extend_from_slice(&signature);
            let ct = aes_cbc_encrypt(&keys.encrypting, &keys.iv, &region)?;
            out.extend_from_slice(&ct);
        }
    }
    Ok(out)
}

/// The recovered plaintext of a secured chunk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenedChunk {
    /// Message type.
    pub message_type: MessageType,
    /// The `IsFinal` byte: `F` final, `C` intermediate, `A` abort
    /// (Part 6 §6.7.2.2).
    pub chunk_type: ChunkType,
    /// SecureChannel id.
    pub channel_id: u32,
    /// Token id (symmetric) — `None` for asymmetric chunks.
    pub token_id: Option<u32>,
    /// Sequence number.
    pub sequence_number: u32,
    /// Request id.
    pub request_id: u32,
    /// The recovered service message body.
    pub body: Vec<u8>,
}

/// Verifies and decrypts a secured symmetric chunk. `keys` are this endpoint's
/// **receive** keys (i.e. the peer's send keys).
///
/// # Errors
/// [`CryptoError`] on a bad signature, bad padding, or truncation.
pub fn open_symmetric_chunk(
    mode: SecuredMode,
    keys: &DerivedKeys,
    bytes: &[u8],
) -> Result<OpenedChunk, CryptoError> {
    if bytes.len() < 16 {
        return Err(CryptoError::Malformed("chunk shorter than headers"));
    }
    let mut r = UaReader::new(bytes);
    let header = MessageHeader::decode(&mut r).map_err(|_| CryptoError::Malformed("bad header"))?;
    let channel_id = u32::from_le_bytes(slice4(bytes, 8)?);
    let token_id = u32::from_le_bytes(slice4(bytes, 12)?);
    let rest = &bytes[16..];
    let sig_len = HMAC_SHA256_LEN;

    let plain = match mode {
        SecuredMode::Sign => {
            if rest.len() < sig_len + 8 {
                return Err(CryptoError::Malformed("sign-only chunk too short"));
            }
            let split = rest.len() - sig_len;
            hmac_verify(&keys.signing, &bytes[..16 + split], &rest[split..])?;
            rest[..split].to_vec()
        }
        SecuredMode::SignAndEncrypt => {
            let mut decrypted = aes_cbc_decrypt(&keys.encrypting, &keys.iv, rest)?;
            if decrypted.len() < sig_len + 1 + 8 {
                return Err(CryptoError::Malformed("encrypted chunk too short"));
            }
            let sig_start = decrypted.len() - sig_len;
            // Verify over MessageHeader..Padding (everything before signature).
            let mut signed = Vec::with_capacity(16 + sig_start);
            signed.extend_from_slice(&bytes[..16]);
            signed.extend_from_slice(&decrypted[..sig_start]);
            hmac_verify(&keys.signing, &signed, &decrypted[sig_start..])?;
            // Strip signature + padding.
            let pad_byte = decrypted[sig_start - 1] as usize;
            if sig_start < 1 + pad_byte + 8 {
                return Err(CryptoError::Malformed("padding larger than payload"));
            }
            decrypted.truncate(sig_start - 1 - pad_byte);
            decrypted
        }
    };

    if plain.len() < 8 {
        return Err(CryptoError::Malformed("missing SequenceHeader"));
    }
    Ok(OpenedChunk {
        message_type: header.message_type,
        chunk_type: header.chunk_type,
        channel_id,
        token_id: Some(token_id),
        sequence_number: u32::from_le_bytes(slice4(&plain, 0)?),
        request_id: u32::from_le_bytes(slice4(&plain, 4)?),
        body: plain[8..].to_vec(),
    })
}

// ---------------------------------------------------------------------------
// Asymmetric chunk security (OPN).
// ---------------------------------------------------------------------------

/// The asymmetric (`OPN`) crypto material for one direction.
pub struct AsymmetricContext<'a> {
    /// SecurityPolicy.
    pub policy: SecurityPolicy,
    /// Our DER application certificate (sent in the header).
    pub sender_certificate: &'a [u8],
    /// Our RSA private key (signs the request, decrypts the response).
    pub sender_private_key: &'a RsaPrivateKey,
    /// The peer's DER certificate (its thumbprint goes in the header).
    pub receiver_certificate: &'a [u8],
    /// The peer's RSA public key (encrypts to it).
    pub receiver_public_key: &'a RsaPublicKey,
}

/// Builds a secured asymmetric (`OPN`) chunk: header + asym security header +
/// `RSA-encrypt(SequenceHeader || Body || Padding || RSA-Signature)`.
///
/// `rng` draws the OAEP seeds and the PSS salt and blinds the signature.
///
/// # Errors
/// [`CryptoError`] on an RSA failure, the RNG included.
pub fn build_asymmetric_chunk<R: TryCryptoRng + ?Sized>(
    rng: &mut R,
    ctx: &AsymmetricContext<'_>,
    channel_id: u32,
    sequence_number: u32,
    request_id: u32,
    body: &[u8],
) -> Result<Vec<u8>, CryptoError> {
    let key_bytes = ctx.receiver_public_key.size();
    let plain_block = key_bytes - ctx.policy.oaep_overhead();
    let sig_len = ctx.sender_private_key.size();
    let extra = usize::from(key_bytes > 256); // ExtraPaddingByte for keys > 2048 bit

    // SecurityHeader.
    let mut sec_header = Vec::new();
    {
        let mut w = UaWriter::new();
        write_string(&mut w, ctx.policy.uri());
        write_byte_string(&mut w, ctx.sender_certificate);
        write_byte_string(&mut w, &sha1_thumbprint(ctx.receiver_certificate));
        sec_header.extend_from_slice(w.as_slice());
    }

    // Plaintext: SequenceHeader || Body.
    let mut plain = Vec::with_capacity(8 + body.len());
    plain.extend_from_slice(&sequence_number.to_le_bytes());
    plain.extend_from_slice(&request_id.to_le_bytes());
    plain.extend_from_slice(body);

    // Padding so that (plain + 1 + extra + pad + signature) % plain_block == 0.
    let pre = plain.len() + 1 + extra + sig_len;
    let pad_count = (plain_block - (pre % plain_block)) % plain_block;
    let low = u8::try_from(pad_count & 0xFF).map_err(|_| CryptoError::BadKeyLength)?;
    // PaddingSize byte + pad_count padding bytes, all == low.
    let mut padding = alloc::vec![low; 1 + pad_count];
    if extra == 1 {
        padding.push(u8::try_from(pad_count >> 8).map_err(|_| CryptoError::BadKeyLength)?);
    }

    let cipher_input_len = plain.len() + padding.len() + sig_len;
    let num_blocks = cipher_input_len / plain_block;
    let cipher_len = num_blocks * key_bytes;
    let message_size = u32::try_from(8 + 4 + sec_header.len() + cipher_len)
        .map_err(|_| CryptoError::Malformed("OPN too large"))?;

    let mut header = Vec::new();
    {
        let mut w = UaWriter::new();
        MessageHeader {
            message_type: MessageType::OpenSecureChannel,
            chunk_type: ChunkType::Final,
            message_size,
        }
        .encode(&mut w);
        header.extend_from_slice(w.as_slice());
    }
    header.extend_from_slice(&channel_id.to_le_bytes());
    header.extend_from_slice(&sec_header);

    // Signature over MessageHeader || ChannelId || SecHeader || Plain || Pad.
    let mut signed = Vec::with_capacity(header.len() + plain.len() + padding.len());
    signed.extend_from_slice(&header);
    signed.extend_from_slice(&plain);
    signed.extend_from_slice(&padding);
    let signature = rsa_sign(rng, ctx.sender_private_key, ctx.policy.asym_pss(), &signed)?;

    // Encrypt SequenceHeader..Signature with the receiver's public key.
    let mut region = Vec::with_capacity(cipher_input_len);
    region.extend_from_slice(&plain);
    region.extend_from_slice(&padding);
    region.extend_from_slice(&signature);
    let ciphertext = rsa_oaep_encrypt(
        rng,
        ctx.receiver_public_key,
        ctx.policy.oaep_sha256(),
        &region,
    )?;

    let mut out = Vec::with_capacity(message_size as usize);
    out.extend_from_slice(&header);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

/// Verifies and decrypts a secured asymmetric (`OPN`) chunk. We decrypt with
/// our own private key and verify with the peer's public key. `rng` blinds
/// the decryption: the ciphertext comes from the network, and the private-key
/// operation on it is what the Marvin attack (RUSTSEC-2023-0071) times.
///
/// # Errors
/// [`CryptoError`] on an RSA failure (the RNG included), bad signature, or
/// truncation.
pub fn open_asymmetric_chunk<R: TryCryptoRng + ?Sized>(
    rng: &mut R,
    policy: SecurityPolicy,
    our_private_key: &RsaPrivateKey,
    sender_public_key: &RsaPublicKey,
    bytes: &[u8],
) -> Result<OpenedChunk, CryptoError> {
    let mut r = UaReader::new(bytes);
    let header = MessageHeader::decode(&mut r).map_err(|_| CryptoError::Malformed("bad header"))?;
    let channel_id = r
        .read_u32()
        .map_err(|_| CryptoError::Malformed("bad channel id"))?;
    // SecurityHeader: SecurityPolicyUri, SenderCertificate, ReceiverThumbprint.
    read_string(&mut r).map_err(|_| CryptoError::Malformed("bad policy uri"))?;
    let _sender_cert = read_byte_string(&mut r).map_err(|_| CryptoError::Malformed("bad cert"))?;
    let _thumb = read_byte_string(&mut r).map_err(|_| CryptoError::Malformed("bad thumbprint"))?;
    let sec_header_end = bytes.len() - r.remaining();
    let ciphertext = &bytes[sec_header_end..];

    let plaintext = rsa_oaep_decrypt(rng, our_private_key, policy.oaep_sha256(), ciphertext)?;
    let sig_len = sender_public_key.size();
    if plaintext.len() < sig_len + 1 + 8 {
        return Err(CryptoError::Malformed("OPN plaintext too short"));
    }
    let sig_start = plaintext.len() - sig_len;

    // Verify over MessageHeader || ChannelId || SecHeader || Plain || Pad.
    let mut signed = Vec::with_capacity(sec_header_end + sig_start);
    signed.extend_from_slice(&bytes[..sec_header_end]);
    signed.extend_from_slice(&plaintext[..sig_start]);
    rsa_verify(
        sender_public_key,
        policy.asym_pss(),
        &signed,
        &plaintext[sig_start..],
    )?;

    // Strip signature + padding (with optional extra padding byte).
    let extra = usize::from(our_private_key.size() > 256);
    let pad_low = plaintext[sig_start - 1 - extra] as usize;
    let pad_count = if extra == 1 {
        pad_low + ((plaintext[sig_start - 1] as usize) << 8)
    } else {
        pad_low
    };
    if sig_start < 1 + extra + pad_count + 8 {
        return Err(CryptoError::Malformed("OPN padding larger than payload"));
    }
    let body_end = sig_start - 1 - extra - pad_count;

    Ok(OpenedChunk {
        message_type: header.message_type,
        chunk_type: header.chunk_type,
        channel_id,
        token_id: None,
        sequence_number: u32::from_le_bytes(slice4(&plaintext, 0)?),
        request_id: u32::from_le_bytes(slice4(&plaintext, 4)?),
        body: plaintext[8..body_end].to_vec(),
    })
}

// ---------------------------------------------------------------------------
// Small local codec helpers (mirroring securechannel.rs).
// ---------------------------------------------------------------------------

fn slice4(b: &[u8], at: usize) -> Result<[u8; 4], CryptoError> {
    b.get(at..at + 4)
        .and_then(|s| s.try_into().ok())
        .ok_or(CryptoError::Malformed("truncated u32"))
}

fn write_string(w: &mut UaWriter, s: &str) {
    w.write_i32(i32::try_from(s.len()).unwrap_or(-1));
    w.write_bytes(s.as_bytes());
}

fn write_byte_string(w: &mut UaWriter, b: &[u8]) {
    if b.is_empty() {
        w.write_i32(-1);
    } else {
        w.write_i32(i32::try_from(b.len()).unwrap_or(-1));
        w.write_bytes(b);
    }
}

fn read_string(r: &mut UaReader<'_>) -> Result<(), CryptoError> {
    read_byte_string(r).map(|_| ())
}

fn read_byte_string(r: &mut UaReader<'_>) -> Result<Vec<u8>, CryptoError> {
    let len = r
        .read_i32()
        .map_err(|_| CryptoError::Malformed("truncated length"))?;
    if len < 0 {
        return Ok(Vec::new());
    }
    Ok(r.read_bytes(len as usize)
        .map_err(|_| CryptoError::Malformed("truncated bytes"))?
        .to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A deterministic SHA-256-CTR RNG for reproducible tests (NOT for
    /// production randomness).
    struct TestRng {
        seed: [u8; 32],
        ctr: u64,
    }
    impl TestRng {
        fn new(tag: u8) -> Self {
            Self {
                seed: [tag; 32],
                ctr: 0,
            }
        }
    }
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
                let mut h = Sha256::new();
                h.update(self.seed);
                h.update(self.ctr.to_le_bytes());
                let d = h.finalize();
                chunk.copy_from_slice(&d[..chunk.len()]);
                self.ctr += 1;
            }
            Ok(())
        }
    }
    impl TryCryptoRng for TestRng {}

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    /// OPC 10000-6 §6.7.5: P_SHA256 is the P_hash of RFC 5246 §5; the TLS
    /// 1.2 PRF test vector for SHA-256 (secret 9bbe…db35, label "test
    /// label", seed a0ba…198c, 100 octets) is P_SHA256(secret, label ‖
    /// seed).
    #[test]
    fn uacs_6_7_5_p_sha256_is_the_p_hash_of_rfc_5246_5() {
        let mut seed = b"test label".to_vec();
        seed.extend_from_slice(&hex("a0ba9f936cda311827a6f796ffd5198c"));
        assert_eq!(
            p_sha256(&hex("9bbe436ba940f017b17652849a71db35"), &seed, 100).unwrap(),
            hex(
                "e3f229ba727be17b8d122620557cd453c2aab21d07c3d495329b52d4e61edb5a\
                 6b301791e90d35c9c9a46b4e14baf9af0fa022f7077def17abfd3797c0564bab\
                 4fbc91666e9def9b97fce34f796789baa48082d122ee42c5a72e5a5110fff701\
                 87347b66"
            )
        );
    }

    /// The symmetric signature is HMAC-SHA256 (OPC 10000-6 Table 66):
    /// RFC 4231 test case 2.
    #[test]
    fn rfc4231_4_3_hmac_sha256_of_test_case_2() {
        assert_eq!(
            hmac_sign(b"Jefe", b"what do ya want for nothing?")
                .unwrap()
                .to_vec(),
            hex("5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843")
        );
    }

    /// The symmetric encryption is AES-CBC (OPC 10000-6 Table 66):
    /// NIST SP 800-38A F.2.1 (AES-128) and F.2.5 (AES-256), first block.
    #[test]
    fn sp800_38a_f_2_aes_cbc_of_the_nist_vectors() {
        let iv = hex("000102030405060708090a0b0c0d0e0f");
        let plain = hex("6bc1bee22e409f96e93d7e117393172a");
        for (key, cipher) in [
            (
                "2b7e151628aed2a6abf7158809cf4f3c",
                "7649abac8119b246cee98e9b12e9197d",
            ),
            (
                "603deb1015ca71be2b73aef0857d77811f352c073b6108d72d9810a30914dff4",
                "f58c4c04d6e5f1ba779eabfb5f7bfbd6",
            ),
        ] {
            assert_eq!(
                aes_cbc_encrypt(&hex(key), &iv, &plain).unwrap(),
                hex(cipher)
            );
            assert_eq!(
                aes_cbc_decrypt(&hex(key), &iv, &hex(cipher)).unwrap(),
                plain
            );
        }
    }

    /// OPC 10000-6 §6.7.5, Tables 66 and 67: the keys are P_SHA256(secret,
    /// seed) cut into SigningKey (32 octets), EncryptingKey (32 for
    /// Basic256Sha256 and Aes256Sha256RsaPss, 16 for Aes128Sha256RsaOaep)
    /// and the IV (the 16-octet block), in that order.
    #[test]
    fn uacs_6_7_5_the_keys_are_p_sha256_cut_into_signing_key_encrypting_key_and_iv() {
        let (secret, seed) = ([2u8; 32], [1u8; 32]);
        for (policy, enc) in [
            (SecurityPolicy::Basic256Sha256, 32),
            (SecurityPolicy::Aes128Sha256RsaOaep, 16),
            (SecurityPolicy::Aes256Sha256RsaPss, 32),
        ] {
            let block = p_sha256(&secret, &seed, 32 + enc + 16).unwrap();
            let keys = derive_keys(policy, &secret, &seed).unwrap();
            assert_eq!(keys.signing, block[..32]);
            assert_eq!(keys.encrypting, block[32..32 + enc]);
            assert_eq!(keys.iv, block[32 + enc..]);
        }
    }

    /// The message header (Table 57), SecureChannelId and TokenId
    /// (Table 59) of a final MSG chunk of `size` octets.
    fn symmetric_header(size: usize, channel_id: u32, token_id: u32) -> Vec<u8> {
        let mut out = b"MSGF".to_vec();
        out.extend_from_slice(&u32::try_from(size).unwrap().to_le_bytes());
        out.extend_from_slice(&channel_id.to_le_bytes());
        out.extend_from_slice(&token_id.to_le_bytes());
        out
    }

    /// OPC 10000-6 §6.7.2, Figure 11 and Table 62 in Sign mode: the
    /// headers and the plaintext SequenceHeader ‖ Body, followed by the
    /// HMAC-SHA256 under the SigningKey of everything before it.
    #[test]
    fn uacs_6_7_2_a_signed_chunk_is_its_plaintext_and_the_hmac_over_it() {
        let keys = derive_keys(SecurityPolicy::Basic256Sha256, &[7u8; 32], &[9u8; 32]).unwrap();
        let body = b"\x01\x02service-payload\xAA";
        let mut expected = symmetric_header(16 + 8 + body.len() + 32, 42, 7);
        expected.extend_from_slice(&1_u32.to_le_bytes());
        expected.extend_from_slice(&99_u32.to_le_bytes());
        expected.extend_from_slice(body);
        let signature = hmac_sign(&keys.signing, &expected).unwrap();
        expected.extend_from_slice(&signature);
        let chunk = build_symmetric_chunk(
            SecuredMode::Sign,
            &keys,
            MessageType::Message,
            42,
            7,
            1,
            99,
            body,
        )
        .expect("build");
        assert_eq!(chunk, expected);
        let opened = open_symmetric_chunk(SecuredMode::Sign, &keys, &expected).expect("open");
        assert_eq!(
            (
                opened.channel_id,
                opened.token_id,
                opened.sequence_number,
                opened.request_id
            ),
            (42, Some(7), 1, 99)
        );
        assert_eq!(opened.body, body);
    }

    /// OPC 10000-6 §6.7.2, Figure 11, Tables 61 and 62 in SignAndEncrypt
    /// mode: PaddingSize and Padding (every octet the PaddingSize) make
    /// SequenceHeader ‖ Body ‖ Padding ‖ Signature a multiple of the AES
    /// block; the HMAC covers the headers and the plaintext up to the
    /// padding; AES-CBC under the EncryptingKey and IV encrypts everything
    /// after the TokenId.
    #[test]
    fn uacs_6_7_2_5_an_encrypted_chunk_is_aes_cbc_of_sequence_body_padding_and_signature() {
        for policy in [
            SecurityPolicy::Basic256Sha256,
            SecurityPolicy::Aes128Sha256RsaOaep,
            SecurityPolicy::Aes256Sha256RsaPss,
        ] {
            let keys = derive_keys(policy, &[7u8; 32], &[9u8; 32]).unwrap();
            let body = b"\x01\x02service-payload\xAA";
            let mut plain = 1_u32.to_le_bytes().to_vec();
            plain.extend_from_slice(&99_u32.to_le_bytes());
            plain.extend_from_slice(body);
            let pad = (16 - (plain.len() + 1 + 32) % 16) % 16;
            plain.extend_from_slice(&alloc::vec![u8::try_from(pad).unwrap(); 1 + pad]);
            let size = 16 + plain.len() + 32;
            let mut signed = symmetric_header(size, 42, 7);
            signed.extend_from_slice(&plain);
            let mut region = plain.clone();
            region.extend_from_slice(&hmac_sign(&keys.signing, &signed).unwrap());
            let mut expected = symmetric_header(size, 42, 7);
            expected
                .extend_from_slice(&aes_cbc_encrypt(&keys.encrypting, &keys.iv, &region).unwrap());
            let chunk = build_symmetric_chunk(
                SecuredMode::SignAndEncrypt,
                &keys,
                MessageType::Message,
                42,
                7,
                1,
                99,
                body,
            )
            .expect("build");
            assert_eq!(chunk, expected, "{policy:?}");
            let opened =
                open_symmetric_chunk(SecuredMode::SignAndEncrypt, &keys, &expected).expect("open");
            assert_eq!(opened.body, body, "{policy:?}");
        }
    }

    #[test]
    fn uacs_6_7_symmetric_tamper_is_rejected() {
        let policy = SecurityPolicy::Basic256Sha256;
        let keys = derive_keys(policy, &[7u8; 32], &[9u8; 32]).unwrap();
        let mut chunk = build_symmetric_chunk(
            SecuredMode::SignAndEncrypt,
            &keys,
            MessageType::Message,
            1,
            1,
            1,
            1,
            b"payload",
        )
        .expect("build");
        let last = chunk.len() - 1;
        chunk[last] ^= 0xFF;
        assert!(open_symmetric_chunk(SecuredMode::SignAndEncrypt, &keys, &chunk).is_err());
    }

    // Three RSA-2048 keys generated once with OpenSSL (`openssl genrsa 2048 |
    // openssl pkcs8 -topk8 -nocrypt -outform DER`). Generating them in each
    // test took up to 25 s in a debug build; the handshake under test does
    // not care which keys it runs on.
    const KEY_A: &[u8] = include_bytes!("../tests/fixtures/rsa2048_a.der");
    const KEY_B: &[u8] = include_bytes!("../tests/fixtures/rsa2048_b.der");
    const KEY_C: &[u8] = include_bytes!("../tests/fixtures/rsa2048_c.der");

    fn fixture_key(der: &[u8]) -> RsaPrivateKey {
        use rsa::pkcs8::DecodePrivateKey;
        RsaPrivateKey::from_pkcs8_der(der).expect("fixture key")
    }

    /// OPC 10000-6 §6.7.2, Figure 13, Tables 57, 58, 60 and 61: an OPN
    /// chunk is the message header and SecureChannelId, the asymmetric
    /// security header (the policy URI, the SenderCertificate, the SHA-1
    /// thumbprint of the receiver's certificate), then RSA-OAEP (SHA-1, or
    /// SHA-256 for Aes256Sha256RsaPss) of SequenceHeader ‖ Body ‖ Padding ‖
    /// Signature in key-sized blocks; the signature (PKCS #1 v1.5, or PSS
    /// for Aes256Sha256RsaPss, over SHA-256) covers everything before it in
    /// plaintext. Read here with the RSA operations directly, not through
    /// `open_asymmetric_chunk`, and through rsa's padding-scheme types
    /// rather than the inherent methods the production code calls.
    #[test]
    fn uacs_6_7_2_an_open_secure_channel_chunk_is_the_layout_of_figure_13() {
        use rsa::signature::Verifier;
        use rsa::{Oaep, Pkcs1v15Sign};
        let client_key = fixture_key(KEY_A);
        let server_key = fixture_key(KEY_B);
        let client_cert = b"client-der-cert".to_vec();
        let server_cert = b"server-der-cert".to_vec();
        let body = b"\x01OpenSecureChannelRequest-body-payload\xFF";
        for policy in [
            SecurityPolicy::Basic256Sha256,
            SecurityPolicy::Aes128Sha256RsaOaep,
            SecurityPolicy::Aes256Sha256RsaPss,
        ] {
            let ctx = AsymmetricContext {
                policy,
                sender_certificate: &client_cert,
                sender_private_key: &client_key,
                receiver_certificate: &server_cert,
                receiver_public_key: &server_key.to_public_key(),
            };
            let chunk =
                build_asymmetric_chunk(&mut TestRng::new(2), &ctx, 0, 1, 55, body).expect("build");

            let mut head = b"OPNF".to_vec();
            head.extend_from_slice(&u32::try_from(chunk.len()).unwrap().to_le_bytes());
            head.extend_from_slice(&0_u32.to_le_bytes());
            for field in [
                policy.uri().as_bytes(),
                client_cert.as_slice(),
                Sha1::digest(&server_cert).as_slice(),
            ] {
                head.extend_from_slice(&i32::try_from(field.len()).unwrap().to_le_bytes());
                head.extend_from_slice(field);
            }
            assert_eq!(chunk[..head.len()], head, "{policy:?}");

            let mut plain = Vec::new();
            for block in chunk[head.len()..].chunks(256) {
                let pt = if policy.oaep_sha256() {
                    server_key.decrypt(Oaep::<Sha256>::new(), block)
                } else {
                    server_key.decrypt(Oaep::<Sha1>::new(), block)
                };
                plain.extend_from_slice(&pt.expect("OAEP"));
            }
            let (signed_part, signature) = plain.split_at(plain.len() - 256);
            assert_eq!(signed_part[..4], 1_u32.to_le_bytes());
            assert_eq!(signed_part[4..8], 55_u32.to_le_bytes());
            assert_eq!(&signed_part[8..8 + body.len()], body);
            let padding = &signed_part[8 + body.len()..];
            assert!(
                padding.iter().all(|b| usize::from(*b) == padding.len() - 1),
                "{policy:?}"
            );
            let mut signed = head.clone();
            signed.extend_from_slice(signed_part);
            let client_pub = client_key.to_public_key();
            if policy.asym_pss() {
                let vk = rsa::pss::VerifyingKey::<Sha256>::new(client_pub.clone());
                let sig = rsa::pss::Signature::try_from(signature).expect("signature");
                vk.verify(&signed, &sig).expect("PSS");
            } else {
                client_pub
                    .verify(
                        Pkcs1v15Sign::new::<Sha256>(),
                        &Sha256::digest(&signed),
                        signature,
                    )
                    .expect("PKCS #1 v1.5");
            }
            let opened = open_asymmetric_chunk(
                &mut TestRng::new(3),
                policy,
                &server_key,
                &client_pub,
                &chunk,
            )
            .expect("open");
            assert_eq!(opened.body, body, "{policy:?}");
        }
    }

    #[test]
    fn uacs_6_7_asymmetric_wrong_signer_is_rejected() {
        let policy = SecurityPolicy::Basic256Sha256;
        let client_key = fixture_key(KEY_A);
        let server_key = fixture_key(KEY_B);
        let attacker = fixture_key(KEY_C);
        let ctx = AsymmetricContext {
            policy,
            sender_certificate: b"c",
            sender_private_key: &client_key,
            receiver_certificate: b"s",
            receiver_public_key: &server_key.to_public_key(),
        };
        let mut rng2 = TestRng::new(4);
        let chunk = build_asymmetric_chunk(&mut rng2, &ctx, 0, 1, 1, b"body").expect("build");
        // Verifying against the attacker's public key must fail.
        let err = open_asymmetric_chunk(
            &mut rng2,
            policy,
            &server_key,
            &attacker.to_public_key(),
            &chunk,
        );
        assert_eq!(err, Err(CryptoError::BadSignature));
    }

    /// OPC 10000-6 Table 58: the ReceiverCertificateThumbprint is the SHA-1
    /// of the DER certificate; FIPS 180-4's example "abc".
    #[test]
    fn uacs_6_7_2_3_the_thumbprint_is_sha_1() {
        assert_eq!(
            sha1_thumbprint(b"abc"),
            hex("a9993e364706816aba3e25717850c26c9cd0d89d")
        );
    }

    /// Ties the whole secured handshake together: an asymmetric OPN carries the
    /// nonces, both sides derive the §6.7.6 keys, then symmetric MSGs flow both
    /// ways — exactly the sequence a secured Client/Server performs.
    #[test]
    fn uacs_6_7_full_secured_handshake_flow() {
        let policy = SecurityPolicy::Basic256Sha256;
        let client_key = fixture_key(KEY_A);
        let server_key = fixture_key(KEY_B);
        let client_cert = b"client-cert".to_vec();
        let server_cert = b"server-cert".to_vec();
        let client_nonce = [0x11u8; 32];
        let server_nonce = [0x22u8; 32];

        // 1. Client → OPN (carries client_nonce as the "body" here).
        let ctx = AsymmetricContext {
            policy,
            sender_certificate: &client_cert,
            sender_private_key: &client_key,
            receiver_certificate: &server_cert,
            receiver_public_key: &server_key.to_public_key(),
        };
        let mut r = TestRng::new(11);
        let opn = build_asymmetric_chunk(&mut r, &ctx, 0, 1, 1, &client_nonce).expect("opn");

        // 2. Server opens OPN, recovers client_nonce.
        let opened = open_asymmetric_chunk(
            &mut r,
            policy,
            &server_key,
            &client_key.to_public_key(),
            &opn,
        )
        .expect("open opn");
        assert_eq!(opened.body, client_nonce);

        // 3. Both derive the two key sets (§6.7.6).
        // client→server: secret=serverNonce seed=clientNonce.
        let c2s_send = derive_keys(policy, &server_nonce, &client_nonce).unwrap();
        let c2s_recv = derive_keys(policy, &server_nonce, &client_nonce).unwrap();
        // server→client: secret=clientNonce seed=serverNonce.
        let s2c_send = derive_keys(policy, &client_nonce, &server_nonce).unwrap();
        let s2c_recv = derive_keys(policy, &client_nonce, &server_nonce).unwrap();

        // 4. Client sends a secured MSG; server opens it with its recv keys.
        let req = b"\x01ReadRequest-payload";
        let msg = build_symmetric_chunk(
            SecuredMode::SignAndEncrypt,
            &c2s_send,
            MessageType::Message,
            1,
            7,
            1,
            42,
            req,
        )
        .expect("msg");
        let got =
            open_symmetric_chunk(SecuredMode::SignAndEncrypt, &c2s_recv, &msg).expect("srv open");
        assert_eq!(got.body, req);
        assert_eq!(got.request_id, 42);

        // 5. Server replies with a secured MSG; client opens it.
        let resp = b"\x01ReadResponse-payload";
        let reply = build_symmetric_chunk(
            SecuredMode::SignAndEncrypt,
            &s2c_send,
            MessageType::Message,
            1,
            7,
            1,
            42,
            resp,
        )
        .expect("reply");
        let back =
            open_symmetric_chunk(SecuredMode::SignAndEncrypt, &s2c_recv, &reply).expect("cli open");
        assert_eq!(back.body, resp);
    }
}
