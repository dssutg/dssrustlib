// ML-DSA is the Module-Lattice-Based Digital Signature Algorithm defined in FIPS 204.

use crate::_mldsa;
use crate::crypto;

pub use crate::_mldsa::Private_Key;
pub use crate::_mldsa::Public_Key;

/// Parameters are the supported ML-DSA parameter sets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(usize)]
pub enum Parameters {
    /// Invalid/uninitialized parameter set.
    #[default]
    Invalid,
    /// ML-DSA-44 (NIST security category 2).
    ML_DSA_44,
    /// ML-DSA-65 (NIST security category 3).
    ML_DSA_65,
    /// ML-DSA-87 (NIST security category 5).
    ML_DSA_87,
}

/// PRIVATE_KEY_SEED_SIZE is the size of a private key seed in bytes.
pub const PRIVATE_KEY_SEED_SIZE: usize = _mldsa::SEEDBYTES; // 32-bytes

/// MAX_CTX_SIZE is the maximum size of the signature context (domain separation tag) in bytes.
pub const MAX_CTX_SIZE: usize = _mldsa::CTXBYTES_MAX; // 255-bytes

/// PUBLIC_KEY_SIZES are the per-parameter sizes of a public key in bytes, indexed by the numeric value of [Parameters].
pub const PUBLIC_KEY_SIZES: [usize; 4] = [0, 1312, 1952, 2592];

/// SIGNATURE_SIZES are the per-parameter sizes of a signature in bytes, indexed by the numeric value of [Parameters].
pub const SIGNATURE_SIZES: [usize; 4] = [0, 2420, 3309, 4627];

// params_to_internal maps the public selector to the static internal Params.
fn params_to_internal(params: Parameters) -> Option<&'static _mldsa::Params> {
    match params {
        Parameters::Invalid => {
            return None;
        }
        Parameters::ML_DSA_44 => {
            return Some(&_mldsa::PARAMS_44);
        }
        Parameters::ML_DSA_65 => {
            return Some(&_mldsa::PARAMS_65);
        }
        Parameters::ML_DSA_87 => {
            return Some(&_mldsa::PARAMS_87);
        }
    }
}

// internal_to_params maps an internal Params reference back to the public selector by identity.
fn internal_to_params(params: Option<&'static _mldsa::Params>) -> Parameters {
    match params {
        None => {
            return Parameters::Invalid;
        }
        Some(p) => {
            if std::ptr::eq(p, &_mldsa::PARAMS_44) {
                return Parameters::ML_DSA_44;
            }
            if std::ptr::eq(p, &_mldsa::PARAMS_65) {
                return Parameters::ML_DSA_65;
            }
            if std::ptr::eq(p, &_mldsa::PARAMS_87) {
                return Parameters::ML_DSA_87;
            }
            return Parameters::Invalid;
        }
    }
}

/// private_key_generate uses the system entropy source to generate a new Private_Key. This will only fail if and only if the system entropy source is missing or broken.
pub fn private_key_generate(priv_key: &mut Private_Key, params: Parameters) -> bool {
    _mldsa::clear_sk(priv_key);

    if !crypto::HAS_RAND_BYTES {
        return false;
    }

    let params_ = match params_to_internal(params) {
        None => {
            return false;
        }
        Some(p) => p,
    };

    let mut seed = [0u8; PRIVATE_KEY_SEED_SIZE];
    crypto::rand_bytes(&mut seed);
    _mldsa::dsa_keygen_internal(priv_key, &seed, params_);
    crypto::zero_explicit_bytes(&mut seed);

    return true;
}

/// private_key_set_bytes decodes a byte-encoded private key in the seed format and returns true if and only if the operation was successful.
pub fn private_key_set_bytes(priv_key: &mut Private_Key, params: Parameters, b: &[u8]) -> bool {
    _mldsa::clear_sk(priv_key);

    let params_ = match params_to_internal(params) {
        None => {
            return false;
        }
        Some(p) => p,
    };
    if b.len() != PRIVATE_KEY_SEED_SIZE {
        return false;
    }

    _mldsa::dsa_keygen_internal(priv_key, b, params_);
    return true;
}

/// private_key_bytes sets dst to the byte-encoding of priv_key in the seed format.
pub fn private_key_bytes(priv_key: &Private_Key, dst: &mut [u8]) {
    assert!(
        priv_key.params.is_some(),
        "crypto/mldsa: uninitialized private key"
    );
    assert!(
        dst.len() == PRIVATE_KEY_SEED_SIZE,
        "crypto/mldsa: invalid destination size"
    );

    let mut i = 0usize;
    while i < PRIVATE_KEY_SEED_SIZE {
        dst[i] = priv_key.seed[i];
        i += 1;
    }
    return;
}

/// private_key_public_bytes sets dst to the byte-encoding of the public key corresponding to priv_key.
pub fn private_key_public_bytes(priv_key: &Private_Key, dst: &mut [u8]) {
    public_key_bytes(&priv_key.pub_key, dst);
    return;
}

/// private_key_set sets priv_key to src.
pub fn private_key_set(priv_key: &mut Private_Key, src: &Private_Key) {
    if internal_to_params(src.params) == Parameters::Invalid {
        private_key_clear(priv_key);
        return;
    }
    _mldsa::set_sk(priv_key, src);
    return;
}

/// private_key_equal returns true if and only if the private keys are equal, in constant time.
pub fn private_key_equal(p: &Private_Key, q: &Private_Key) -> bool {
    if !_mldsa::params_equal(p.params, q.params) {
        return false;
    }
    if p.params.is_none() {
        return true;
    }

    // Just compare the seed that was passed to dsa_keygen_internal, since the process is completely deterministic.
    return crypto::compare_constant_time(&p.seed, &q.seed);
}

/// private_key_clear clears priv_key to the uninitialized state.
pub fn private_key_clear(priv_key: &mut Private_Key) {
    _mldsa::clear_sk(priv_key);
    return;
}

/// public_key_set_bytes decodes a byte-encoded public key and returns true if and only if the operation was successful.
pub fn public_key_set_bytes(pub_key: &mut Public_Key, params: Parameters, b: &[u8]) -> bool {
    let params_ = match params_to_internal(params) {
        None => {
            return false;
        }
        Some(p) => p,
    };
    return _mldsa::unpack_pk(pub_key, b, params_);
}

/// public_key_set sets pub_key to src.
pub fn public_key_set(pub_key: &mut Public_Key, src: &Public_Key) {
    if internal_to_params(src.params) == Parameters::Invalid {
        public_key_clear(pub_key);
        return;
    }
    _mldsa::set_pk(pub_key, src);
    return;
}

/// public_key_set_priv sets pub_key to the public component of priv_key.
pub fn public_key_set_priv(pub_key: &mut Public_Key, priv_key: &Private_Key) {
    assert!(
        priv_key.params.is_some(),
        "crypto/mldsa: uninitialized private key"
    );
    public_key_set(pub_key, &priv_key.pub_key);
    return;
}

/// public_key_bytes sets dst to the byte-encoding of pub_key.
pub fn public_key_bytes(pub_key: &Public_Key, dst: &mut [u8]) {
    assert!(
        pub_key.params.is_some(),
        "crypto/mldsa: uninitialized public key"
    );
    let params = internal_to_params(pub_key.params);
    assert!(
        params != Parameters::Invalid,
        "crypto/mldsa: uninitialized public key"
    );
    assert!(
        dst.len() == PUBLIC_KEY_SIZES[params as usize],
        "crypto/mldsa: invalid destination size"
    );

    let _ = _mldsa::pack_pk(dst, pub_key);
    return;
}

/// public_key_equal returns true if and only if the public keys are equal, in constant time.
pub fn public_key_equal(p: &Public_Key, q: &Public_Key) -> bool {
    if !_mldsa::params_equal(p.params, q.params) {
        return false;
    }
    if p.params.is_none() {
        return true;
    }

    // Comparing the pre-computed hash should be enough, but pack both public keys and do the comparisons.
    const PUBLIC_KEY_SIZE_MAX: usize = 2592;

    let l = PUBLIC_KEY_SIZES[internal_to_params(p.params) as usize];
    let mut p_buf_ = [0u8; PUBLIC_KEY_SIZE_MAX];
    let mut q_buf_ = [0u8; PUBLIC_KEY_SIZE_MAX];
    let _ = _mldsa::pack_pk(&mut p_buf_[..l], p);
    let _ = _mldsa::pack_pk(&mut q_buf_[..l], q);

    return crypto::compare_constant_time(&p_buf_[..l], &q_buf_[..l]);
}

/// public_key_clear clears pub_key to the uninitialized state.
pub fn public_key_clear(pub_key: &mut Public_Key) {
    _mldsa::clear_pk(pub_key);
    return;
}

/// sign writes the signature by priv_key over (ctx, msg) to sig and returns true if and only if the signing succeeded. ctx is an optional domain separation tag and may be empty.
pub fn sign(priv_key: &Private_Key, ctx: &[u8], msg: &[u8], sig: &mut [u8]) -> bool {
    return sign_with(priv_key, ctx, msg, sig, !crypto::HAS_RAND_BYTES);
}

/// When deterministic is false and the system entropy source is unavailable, signing fails.
pub fn sign_with(
    priv_key: &Private_Key,
    ctx: &[u8],
    msg: &[u8],
    sig: &mut [u8],
    deterministic: bool,
) -> bool {
    let params = internal_to_params(priv_key.params);
    assert!(
        params != Parameters::Invalid,
        "crypto/mldsa: invalid private key"
    );
    assert!(
        sig.len() == SIGNATURE_SIZES[params as usize],
        "crypto/mldsa: invalid destination size"
    );

    if !deterministic && !crypto::HAS_RAND_BYTES {
        return false;
    }
    if ctx.len() > MAX_CTX_SIZE {
        return false;
    }

    let mut rnd = [0u8; _mldsa::RNDBYTES];
    if !deterministic {
        crypto::rand_bytes(&mut rnd);
    }

    let ok = _mldsa::dsa_sign_internal(sig, msg, ctx, &rnd, priv_key, &[]);
    crypto::zero_explicit_bytes(&mut rnd);
    return ok;
}

/// verify returns true if and only if sig is a valid signature by pub_key over (ctx, msg).
pub fn verify(pub_key: &Public_Key, ctx: &[u8], msg: &[u8], sig: &[u8]) -> bool {
    let params = internal_to_params(pub_key.params);
    assert!(
        params != Parameters::Invalid,
        "crypto/mldsa: invalid public key"
    );

    if sig.len() != SIGNATURE_SIZES[params as usize] {
        return false;
    }
    if ctx.len() > MAX_CTX_SIZE {
        return false;
    }

    return _mldsa::dsa_verify_internal(sig, msg, ctx, pub_key);
}

/// private_key_params returns the Parameters used by a Private_Key.
pub fn private_key_params(k: &Private_Key) -> Parameters {
    return internal_to_params(k.params);
}

/// public_key_params returns the Parameters used by a Public_Key.
pub fn public_key_params(k: &Public_Key) -> Parameters {
    return internal_to_params(k.params);
}

/// private_key_size returns the seed size of a Private_Key in bytes.
pub fn private_key_size(_k: &Private_Key) -> usize {
    return PRIVATE_KEY_SEED_SIZE;
}

/// public_key_size returns the byte size of a Public_Key.
pub fn public_key_size(k: &Public_Key) -> usize {
    return PUBLIC_KEY_SIZES[internal_to_params(k.params) as usize];
}

/// private_key_signature_size returns the signature size for a Private_Key's parameter set.
pub fn private_key_signature_size(k: &Private_Key) -> usize {
    return SIGNATURE_SIZES[internal_to_params(k.params) as usize];
}

/// public_key_signature_size returns the signature size for a Public_Key's parameter set.
pub fn public_key_signature_size(k: &Public_Key) -> usize {
    return SIGNATURE_SIZES[internal_to_params(k.params) as usize];
}
