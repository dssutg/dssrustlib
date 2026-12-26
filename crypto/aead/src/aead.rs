use crate::aegis;
use crate::aes;
use crate::chacha20;
use crate::chacha20poly1305;
use crate::deoxysii;

/// AES_Implementation is the AES implementation selector used by this crate's AES-GCM, AEGIS and Deoxys-II algorithms.
pub use crate::aes::Implementation as AES_Implementation;
/// ChaCha20_Implementation is the ChaCha20 implementation selector used by this crate's (X)ChaCha20-Poly1305 algorithms.
pub use crate::chacha20::Implementation as ChaCha20_Implementation;

/// Implementation is an AEAD implementation. Most callers will not need to use this as the package will automatically select the most performant implementation available.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Implementation {
    /// Select an AES implementation for AES-GCM, AEGIS or Deoxys-II.
    AES(AES_Implementation),
    /// Select a ChaCha20 implementation for (X)ChaCha20-Poly1305.
    ChaCha20(ChaCha20_Implementation),
}

/// MAX_TAG_SIZE is the maximum size tag that can be returned by any of the Algorithms supported via this package.
pub const MAX_TAG_SIZE: usize = 32;

/// Algorithm is the algorithm identifier associated with a given Context.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(usize)]
pub enum Algorithm {
    /// Uninitialized/invalid algorithm.
    #[default]
    Invalid,
    /// AES-128-GCM.
    AES_GCM_128,
    /// AES-192-GCM.
    AES_GCM_192,
    /// AES-256-GCM.
    AES_GCM_256,
    /// AEAD_CHACHA20_POLY1305.
    CHACHA20POLY1305,
    /// AEAD_XCHACHA20_POLY1305.
    XCHACHA20POLY1305,
    /// AEGIS-128L with a 128-bit tag.
    AEGIS_128L,
    /// AEGIS-128L with a 256-bit tag.
    AEGIS_128L_256,
    /// AEGIS-256 with a 128-bit tag.
    AEGIS_256,
    /// AEGIS-256 with a 256-bit tag.
    AEGIS_256_256,
    /// Deoxys-II-256.
    DEOXYS_II_256,
}

/// ALGORITHM_NAMES is the Algorithm to algorithm name string, indexed by the numeric value of [Algorithm].
pub const ALGORITHM_NAMES: [&str; 11] = [
    "Invalid",
    "AES-GCM-128",
    "AES-GCM-192",
    "AES-GCM-256",
    "chacha20poly1305",
    "xchacha20poly1305",
    "AEGIS-128L",
    "AEGIS-128L-256",
    "AEGIS-256",
    "AEGIS-256-256",
    "Deoxys-II-256",
];

/// TAG_SIZES is the Algorithm to tag size in bytes, indexed by the numeric value of [Algorithm].
pub const TAG_SIZES: [usize; 11] = [
    0,
    aes::GCM_TAG_SIZE,
    aes::GCM_TAG_SIZE,
    aes::GCM_TAG_SIZE,
    chacha20poly1305::TAG_SIZE,
    chacha20poly1305::TAG_SIZE,
    aegis::TAG_SIZE_128,
    aegis::TAG_SIZE_256,
    aegis::TAG_SIZE_128,
    aegis::TAG_SIZE_256,
    deoxysii::TAG_SIZE,
];

/// KEY_SIZES is the Algorithm to key size in bytes, indexed by the numeric value of [Algorithm].
pub const KEY_SIZES: [usize; 11] = [
    0,
    aes::KEY_SIZE_128,
    aes::KEY_SIZE_192,
    aes::KEY_SIZE_256,
    chacha20poly1305::KEY_SIZE,
    chacha20poly1305::KEY_SIZE,
    aegis::KEY_SIZE_128L,
    aegis::KEY_SIZE_128L,
    aegis::KEY_SIZE_256,
    aegis::KEY_SIZE_256,
    deoxysii::KEY_SIZE,
];

/// IV_SIZES is the Algorithm to initialization vector size in bytes, indexed by the numeric value of [Algorithm].
/// Note: Some algorithms (such as AES-GCM) support variable IV sizes.
pub const IV_SIZES: [usize; 11] = [
    0,
    aes::GCM_IV_SIZE,
    aes::GCM_IV_SIZE,
    aes::GCM_IV_SIZE,
    chacha20poly1305::IV_SIZE,
    chacha20poly1305::XIV_SIZE,
    aegis::IV_SIZE_128L,
    aegis::IV_SIZE_128L,
    aegis::IV_SIZE_256,
    aegis::IV_SIZE_256,
    deoxysii::IV_SIZE,
];

// Context_Impl is the concrete per-algorithm context held by [Context].
#[derive(Default)]
enum Context_Impl {
    #[default]
    None,
    AES_GCM(aes::Context_GCM),
    ChaCha20Poly1305(chacha20poly1305::Context),
    AEGIS(aegis::Context),
    DEOXYS_II(deoxysii::Context),
}

/// Context is a concrete instantiation of a specific AEAD algorithm.
#[derive(Default)]
pub struct Context {
    _algo: Algorithm,
    _impl: Context_Impl,
}

// compare_constant_time_pub returns true if and only if a and b are equal, accumulating XOR differences without early exit on content.
pub(crate) fn compare_constant_time_pub(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut v = 0u8;
    let mut i = 0usize;
    while i < a.len() {
        v |= a[i] ^ b[i];
        i += 1;
    }
    let eq = ((v as u32).wrapping_sub(1) >> 31) & 1;
    return eq == 1;
}

// aes_impl_from resolves an optional AEAD selector to an AES implementation.
fn aes_impl_from(impl_kind: Option<Implementation>) -> aes::Implementation {
    match impl_kind {
        None => {
            return aes::DEFAULT_IMPLEMENTATION;
        }
        Some(v) => match v {
            Implementation::AES(a) => {
                return a;
            }
            Implementation::ChaCha20(_) => {
                panic!("crypto/aead: invalid implementation");
            }
        },
    }
}

// chacha20_impl_from resolves an optional AEAD selector to a ChaCha20 implementation.
fn chacha20_impl_from(impl_kind: Option<Implementation>) -> chacha20::Implementation {
    match impl_kind {
        None => {
            return chacha20::DEFAULT_IMPLEMENTATION;
        }
        Some(v) => match v {
            Implementation::ChaCha20(c) => {
                return c;
            }
            Implementation::AES(_) => {
                panic!("crypto/aead: invalid implementation");
            }
        },
    }
}

/// init initializes a [Context] with a specific AEAD [Algorithm].
pub fn init(
    ctx: &mut Context,
    algorithm: Algorithm,
    key: &[u8],
    impl_kind: Option<Implementation>,
) {
    reset(ctx);

    assert!(
        key.len() == KEY_SIZES[algorithm as usize],
        "crypto/aead: invalid key size"
    );

    match algorithm {
        Algorithm::Invalid => {
            panic!("crypto/aead: uninitialized algorithm");
        }
        Algorithm::AES_GCM_128 | Algorithm::AES_GCM_192 | Algorithm::AES_GCM_256 => {
            let impl_ = aes_impl_from(impl_kind);
            let mut inner = aes::Context_GCM::default();
            aes::init_gcm(&mut inner, key, impl_);
            ctx._impl = Context_Impl::AES_GCM(inner);
        }
        Algorithm::CHACHA20POLY1305 => {
            let impl_ = chacha20_impl_from(impl_kind);
            let mut inner = chacha20poly1305::Context::default();
            chacha20poly1305::init(&mut inner, key, impl_);
            ctx._impl = Context_Impl::ChaCha20Poly1305(inner);
        }
        Algorithm::XCHACHA20POLY1305 => {
            let impl_ = chacha20_impl_from(impl_kind);
            let mut inner = chacha20poly1305::Context::default();
            chacha20poly1305::init_xchacha(&mut inner, key, impl_);
            ctx._impl = Context_Impl::ChaCha20Poly1305(inner);
        }
        Algorithm::AEGIS_128L
        | Algorithm::AEGIS_128L_256
        | Algorithm::AEGIS_256
        | Algorithm::AEGIS_256_256 => {
            let impl_ = aes_impl_from(impl_kind);
            let mut inner = aegis::Context::default();
            aegis::init(&mut inner, key, impl_);
            ctx._impl = Context_Impl::AEGIS(inner);
        }
        Algorithm::DEOXYS_II_256 => {
            let impl_ = aes_impl_from(impl_kind);
            let mut inner = deoxysii::Context::default();
            deoxysii::init(&mut inner, key, impl_);
            ctx._impl = Context_Impl::DEOXYS_II(inner);
        }
    }

    ctx._algo = algorithm;
    return;
}

/// seal_ctx encrypts the plaintext and authenticates the aad and ciphertext, with the provided [Context] and `iv`, stores the output in `dst` and `tag`.
pub fn seal_ctx(
    ctx: &mut Context,
    dst: &mut [u8],
    tag: &mut [u8],
    iv: &[u8],
    aad: &[u8],
    plaintext: &[u8],
) {
    assert!(
        tag.len() == TAG_SIZES[ctx._algo as usize],
        "crypto/aead: invalid tag size"
    );

    match &mut ctx._impl {
        Context_Impl::AES_GCM(impl_) => {
            aes::seal_gcm(impl_, dst, tag, iv, aad, plaintext);
        }
        Context_Impl::ChaCha20Poly1305(impl_) => {
            chacha20poly1305::seal(impl_, dst, tag, iv, aad, plaintext);
        }
        Context_Impl::AEGIS(impl_) => {
            aegis::seal(impl_, dst, tag, iv, aad, plaintext);
        }
        Context_Impl::DEOXYS_II(impl_) => {
            deoxysii::seal(impl_, dst, tag, iv, aad, plaintext);
        }
        Context_Impl::None => {
            panic!("crypto/aead: uninitialized algorithm");
        }
    }
    return;
}

/// open_ctx authenticates the aad and ciphertext, and decrypts the ciphertext, with the provided [Context], `iv`, and `tag`, and stores the output in `dst`, returning true if and only if the authentication was successful. If authentication fails, the destination buffer will be zeroed.
pub fn open_ctx(
    ctx: &mut Context,
    dst: &mut [u8],
    iv: &[u8],
    aad: &[u8],
    ciphertext: &[u8],
    tag: &[u8],
) -> bool {
    assert!(
        tag.len() == TAG_SIZES[ctx._algo as usize],
        "crypto/aead: invalid tag size"
    );

    match &mut ctx._impl {
        Context_Impl::AES_GCM(impl_) => {
            return aes::open_gcm(impl_, dst, iv, aad, ciphertext, tag);
        }
        Context_Impl::ChaCha20Poly1305(impl_) => {
            return chacha20poly1305::open(impl_, dst, iv, aad, ciphertext, tag);
        }
        Context_Impl::AEGIS(impl_) => {
            return aegis::open(impl_, dst, iv, aad, ciphertext, tag);
        }
        Context_Impl::DEOXYS_II(impl_) => {
            return deoxysii::open(impl_, dst, iv, aad, ciphertext, tag);
        }
        Context_Impl::None => {
            panic!("crypto/aead: uninitialized algorithm");
        }
    }
}

/// seal_oneshot encrypts the plaintext and authenticates the aad and ciphertext, with the provided algorithm, key, and iv, stores the output in `dst` and `tag`.
/// The `impl = nil` default becomes `Option<Implementation>`.
pub fn seal_oneshot(
    algorithm: Algorithm,
    dst: &mut [u8],
    tag: &mut [u8],
    key: &[u8],
    iv: &[u8],
    aad: &[u8],
    plaintext: &[u8],
    impl_kind: Option<Implementation>,
) {
    let mut ctx = Context::default();
    init(&mut ctx, algorithm, key, impl_kind);
    seal_ctx(&mut ctx, dst, tag, iv, aad, plaintext);
    reset(&mut ctx);
    return;
}

/// open_oneshot authenticates the aad and ciphertext, and decrypts the ciphertext, with the provided algorithm, key, iv, and tag, and stores the output in `dst`, returning true if and only if the authentication was successful. If authentication fails, the destination buffer will be zeroed.
/// The `impl = nil` default becomes `Option<Implementation>`.
pub fn open_oneshot(
    algorithm: Algorithm,
    dst: &mut [u8],
    key: &[u8],
    iv: &[u8],
    aad: &[u8],
    ciphertext: &[u8],
    tag: &[u8],
    impl_kind: Option<Implementation>,
) -> bool {
    let mut ctx = Context::default();
    init(&mut ctx, algorithm, key, impl_kind);
    let ok = open_ctx(&mut ctx, dst, iv, aad, ciphertext, tag);
    reset(&mut ctx);
    return ok;
}

/// reset sanitizes the [Context]. The [Context] must be re-initialized to be used again.
pub fn reset(ctx: &mut Context) {
    match &mut ctx._impl {
        Context_Impl::AES_GCM(impl_) => {
            aes::reset_gcm(impl_);
        }
        Context_Impl::ChaCha20Poly1305(impl_) => {
            chacha20poly1305::reset(impl_);
        }
        Context_Impl::AEGIS(impl_) => {
            aegis::reset(impl_);
        }
        Context_Impl::DEOXYS_II(impl_) => {
            deoxysii::reset(impl_);
        }
        Context_Impl::None => {
            // Calling reset repeatedly is fine.
        }
    }

    ctx._algo = Algorithm::Invalid;
    ctx._impl = Context_Impl::None;
    return;
}

/// algorithm returns the [Algorithm] used by a [Context] instance.
pub fn algorithm(ctx: &Context) -> Algorithm {
    return ctx._algo;
}

/// iv_size returns the IV size of a [Context] instance in bytes.
pub fn iv_size(ctx: &Context) -> usize {
    return IV_SIZES[ctx._algo as usize];
}

/// tag_size returns the tag size of a [Context] instance in bytes.
pub fn tag_size(ctx: &Context) -> usize {
    return TAG_SIZES[ctx._algo as usize];
}
