//! Inlined AEAD and hash helpers for TLS.

use crate::aes;
use crate::chacha20;
use crate::chacha20poly1305;
use crate::hash;

/// Aead_Algorithm is the AEAD algorithm selector used by TLS 1.3.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Aead_Algorithm {
    /// Uninitialized/invalid algorithm.
    #[default]
    Invalid,
    /// AES-128-GCM.
    AES_GCM_128,
    /// AES-256-GCM.
    AES_GCM_256,
    /// ChaCha20-Poly1305.
    CHACHA20POLY1305,
}

/// Aead_Ctx is a concrete AEAD context.
#[derive(Default)]
pub(crate) enum Aead_Ctx {
    /// Uninitialized context.
    #[default]
    None,
    /// AES-GCM context.
    AesGcm(aes::Context_GCM),
    /// ChaCha20-Poly1305 context.
    ChaCha(chacha20poly1305::Context),
}

/// AEAD_TAG_SIZE is the TLS AEAD tag size in bytes.
pub(crate) const AEAD_TAG_SIZE: usize = 16;
/// AEAD_IV_SIZE is the TLS AEAD IV size in bytes.
pub(crate) const AEAD_IV_SIZE: usize = 12;

/// aead_key_size returns the key size in bytes for an algorithm.
pub(crate) fn aead_key_size(algo: Aead_Algorithm) -> usize {
    match algo {
        Aead_Algorithm::Invalid => return 0,
        Aead_Algorithm::AES_GCM_128 => return 16,
        Aead_Algorithm::AES_GCM_256 => return 32,
        Aead_Algorithm::CHACHA20POLY1305 => return 32,
    }
}

/// aead_init initializes `ctx` with `algo` and `key`.
pub(crate) fn aead_init(ctx: &mut Aead_Ctx, algo: Aead_Algorithm, key: &[u8]) {
    *ctx = Aead_Ctx::None;
    match algo {
        Aead_Algorithm::Invalid => {
            panic!("tls: invalid AEAD algorithm");
        }
        Aead_Algorithm::AES_GCM_128 => {
            let mut c = aes::Context_GCM::default();
            aes::init_gcm(&mut c, key, aes::DEFAULT_IMPLEMENTATION);
            *ctx = Aead_Ctx::AesGcm(c);
        }
        Aead_Algorithm::AES_GCM_256 => {
            let mut c = aes::Context_GCM::default();
            aes::init_gcm(&mut c, key, aes::DEFAULT_IMPLEMENTATION);
            *ctx = Aead_Ctx::AesGcm(c);
        }
        Aead_Algorithm::CHACHA20POLY1305 => {
            let mut c = chacha20poly1305::Context::default();
            chacha20poly1305::init(&mut c, key, chacha20::DEFAULT_IMPLEMENTATION);
            *ctx = Aead_Ctx::ChaCha(c);
        }
    }
    return;
}

/// aead_seal seals `plaintext` into `dst` and writes the tag.
pub(crate) fn aead_seal(
    ctx: &mut Aead_Ctx,
    dst: &mut [u8],
    tag: &mut [u8],
    iv: &[u8],
    aad: &[u8],
    plaintext: &[u8],
) {
    match ctx {
        Aead_Ctx::AesGcm(c) => {
            aes::seal_gcm(c, dst, tag, iv, aad, plaintext);
        }
        Aead_Ctx::ChaCha(c) => {
            chacha20poly1305::seal(c, dst, tag, iv, aad, plaintext);
        }
        Aead_Ctx::None => {
            panic!("tls: uninitialized AEAD context");
        }
    }
    return;
}

/// aead_open authenticates and decrypts `ciphertext` into `dst`.
pub(crate) fn aead_open(
    ctx: &mut Aead_Ctx,
    dst: &mut [u8],
    iv: &[u8],
    aad: &[u8],
    ciphertext: &[u8],
    tag: &[u8],
) -> bool {
    match ctx {
        Aead_Ctx::AesGcm(c) => return aes::open_gcm(c, dst, iv, aad, ciphertext, tag),
        Aead_Ctx::ChaCha(c) => return chacha20poly1305::open(c, dst, iv, aad, ciphertext, tag),
        Aead_Ctx::None => return false,
    }
}

/// aead_seal_inplace seals data in place using a temporary plaintext copy.
pub(crate) fn aead_seal_inplace(
    ctx: &mut Aead_Ctx,
    data: &mut [u8],
    tag: &mut [u8],
    iv: &[u8],
    aad: &[u8],
) {
    let plain = data.to_vec();
    aead_seal(ctx, data, tag, iv, aad, &plain);
    return;
}

/// aead_open_inplace opens a ciphertext in place using a temporary copy.
pub(crate) fn aead_open_inplace(
    ctx: &mut Aead_Ctx,
    data: &mut [u8],
    iv: &[u8],
    aad: &[u8],
    tag: &[u8],
) -> bool {
    let cipher = data.to_vec();
    return aead_open(ctx, data, iv, aad, &cipher, tag);
}

/// aead_reset resets an AEAD context.
pub(crate) fn aead_reset(ctx: &mut Aead_Ctx) {
    match ctx {
        Aead_Ctx::AesGcm(c) => {
            aes::reset_gcm(c);
        }
        Aead_Ctx::ChaCha(c) => {
            chacha20poly1305::reset(c);
        }
        Aead_Ctx::None => {}
    }
    *ctx = Aead_Ctx::None;
    return;
}

/// hash_len returns the digest length of an initialized hash context.
pub(crate) fn hash_len(ctx: &hash::Context) -> usize {
    return hash::digest_size(hash::algorithm(ctx));
}

/// hash_final_clone finalizes a copy of `ctx`, leaving `ctx` unchanged.
pub(crate) fn hash_final_clone(ctx: &hash::Context, dst: &mut [u8]) {
    let mut tmp = *ctx;
    hash::finalize(&mut tmp, dst);
    return;
}

/// hash_bytes computes a one-shot digest into `dst`.
pub(crate) fn hash_bytes(algorithm: hash::Algorithm, data: &[u8], dst: &mut [u8]) {
    let mut ctx = hash::empty_context();
    hash::init(&mut ctx, algorithm);
    hash::update(&mut ctx, data);
    hash::finalize(&mut ctx, dst);
    return;
}
