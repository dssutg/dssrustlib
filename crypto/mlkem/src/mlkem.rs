// ML-KEM is Module-Lattice-Based Key-Encapsulation Mechanism, defined in FIPS 203.

use crate::_mlkem;
use crate::crypto;

pub use crate::_mlkem::Decapsulation_Key;
pub use crate::_mlkem::Encapsulation_Key;

/// Parameters are the supported ML-KEM parameter sets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(usize)]
pub enum Parameters {
    /// Invalid/uninitialized parameter set.
    #[default]
    Invalid,
    /// ML-KEM-512 (NIST security category 1).
    ML_KEM_512,
    /// ML-KEM-768 (NIST security category 3).
    ML_KEM_768,
    /// ML-KEM-1024 (NIST security category 5).
    ML_KEM_1024,
}

/// DECAPSULATION_KEY_SEED_SIZE is the size of a decapsulation key seed in bytes (64: the pair (d, z) in NIST terms).
pub const DECAPSULATION_KEY_SEED_SIZE: usize = 64;

/// DECAPSULATION_KEY_EXPANDED_SIZES is the per-parameter size of the expanded decapsulation key in bytes, indexed by the numeric value of [Parameters].
pub const DECAPSULATION_KEY_EXPANDED_SIZES: [usize; 4] = [
    0,
    _mlkem::DECAPSKEYBYTES_512,  // 1632-bytes
    _mlkem::DECAPSKEYBYTES_768,  // 2400-bytes
    _mlkem::DECAPSKEYBYTES_1024, // 3168-bytes
];

/// ENCAPSULATION_KEY_SIZES is the per-parameter size of the encapsulation key in bytes, indexed by the numeric value of [Parameters].
pub const ENCAPSULATION_KEY_SIZES: [usize; 4] = [
    0,
    _mlkem::ENCAPSKEYBYTES_512,  // 800-bytes
    _mlkem::ENCAPSKEYBYTES_768,  // 1184-bytes
    _mlkem::ENCAPSKEYBYTES_1024, // 1568-bytes
];

/// CIPHERTEXT_SIZES is the per-parameter size of the ciphertext in bytes, indexed by the numeric value of [Parameters].
pub const CIPHERTEXT_SIZES: [usize; 4] = [
    0,
    _mlkem::CIPHERTEXTBYTES_512,  // 768-bytes
    _mlkem::CIPHERTEXTBYTES_768,  // 1088-bytes
    _mlkem::CIPHERTEXTBYTES_1024, // 1568-bytes
];

/// SHARED_SECRET_SIZE is the size of the final shared secret in bytes.
pub const SHARED_SECRET_SIZE: usize = 32;

// params_to_k maps the public parameter selector to the internal K value.
fn params_to_k(params: Parameters) -> usize {
    match params {
        Parameters::ML_KEM_512 => {
            return _mlkem::K_512;
        }
        Parameters::ML_KEM_768 => {
            return _mlkem::K_768;
        }
        Parameters::ML_KEM_1024 => {
            return _mlkem::K_1024;
        }
        Parameters::Invalid => {
            return 0;
        }
    }
}

// k_to_params maps an internal K value back to the public selector.
fn k_to_params(k: usize) -> Parameters {
    if k == _mlkem::K_512 {
        return Parameters::ML_KEM_512;
    }
    if k == _mlkem::K_768 {
        return Parameters::ML_KEM_768;
    }
    if k == _mlkem::K_1024 {
        return Parameters::ML_KEM_1024;
    }
    return Parameters::Invalid;
}

/// decapsulation_key_generate uses the system entropy source to generate a decapsulation key. This will only fail if and only if the system entropy source is missing or broken.
pub fn decapsulation_key_generate(dk: &mut Decapsulation_Key, params: Parameters) -> bool {
    _mlkem::decapsulation_key_clear(dk);

    if !crypto::HAS_RAND_BYTES {
        return false;
    }

    let k = params_to_k(params);
    if k == 0 {
        panic!("crypto/mlkem: invalid parameter set");
    }

    let mut seed = [0u8; DECAPSULATION_KEY_SEED_SIZE];
    crypto::rand_bytes(&mut seed);
    _mlkem::kem_keygen_internal(dk, &seed, k);
    crypto::zero_explicit_bytes(&mut seed);

    return true;
}

/// decapsulation_key_set_bytes decodes a byte-encoded decapsulation key in the `(d, z)` seed format and returns true if and only if the operation was successful.
pub fn decapsulation_key_set_bytes(
    dk: &mut Decapsulation_Key,
    params: Parameters,
    seed: &[u8],
) -> bool {
    let k = params_to_k(params);
    if k == 0 {
        return false;
    }
    if seed.len() != DECAPSULATION_KEY_SEED_SIZE {
        return false;
    }

    _mlkem::kem_keygen_internal(dk, seed, k);
    return true;
}

/// decapsulation_key_bytes sets dst to the byte-encoding of dk in the `(d, z)` seed format.
pub fn decapsulation_key_bytes(dk: &Decapsulation_Key, dst: &mut [u8]) {
    assert!(
        dk.pke_dk.k != 0,
        "crypto/mlkem: uninitialized Decapsulation_Key"
    );
    assert!(
        dst.len() == DECAPSULATION_KEY_SEED_SIZE,
        "crypto/mlkem: invalid destination size"
    );

    let mut i = 0usize;
    while i < DECAPSULATION_KEY_SEED_SIZE {
        dst[i] = dk.seed[i];
        i += 1;
    }
    return;
}

/// decapsulation_key_expanded_bytes sets dst to the byte-encoding of dk in the expanded FIPS 203 format. This primarily exists for export purposes.
pub fn decapsulation_key_expanded_bytes(dk: &Decapsulation_Key, dst: &mut [u8]) {
    let dk_len: usize = if dk.pke_dk.k == _mlkem::K_512 {
        DECAPSULATION_KEY_EXPANDED_SIZES[Parameters::ML_KEM_512 as usize]
    } else if dk.pke_dk.k == _mlkem::K_768 {
        DECAPSULATION_KEY_EXPANDED_SIZES[Parameters::ML_KEM_768 as usize]
    } else if dk.pke_dk.k == _mlkem::K_1024 {
        DECAPSULATION_KEY_EXPANDED_SIZES[Parameters::ML_KEM_1024 as usize]
    } else {
        panic!("crypto/mlkem: uninitialized Decapsulation_Key");
    };
    assert!(
        dst.len() == dk_len,
        "crypto/mlkem: invalid destination size"
    );

    _mlkem::decapsulation_key_expanded_bytes(dk, dst);
    return;
}

/// decapsulation_key_encaps_bytes sets dst to the byte-encoding of the encapsulation key corresponding to dk.
pub fn decapsulation_key_encaps_bytes(dk: &Decapsulation_Key, dst: &mut [u8]) {
    encapsulation_key_bytes(&dk.ek, dst);
    return;
}

/// decapsulation_key_clear clears dk to the uninitialized state.
pub fn decapsulation_key_clear(dk: &mut Decapsulation_Key) {
    _mlkem::decapsulation_key_clear(dk);
    return;
}

/// encapsulation_key_set_bytes decodes a byte-encoded encapsulation key and returns true if and only if the operation was successful.
pub fn encapsulation_key_set_bytes(
    ek: &mut Encapsulation_Key,
    params: Parameters,
    b: &[u8],
) -> bool {
    let k = params_to_k(params);
    if k == 0 {
        return false;
    }
    if b.len() != ENCAPSULATION_KEY_SIZES[params as usize] {
        return false;
    }
    return _mlkem::encapsulation_key_set_bytes(ek, k, b);
}

/// encapsulation_key_set_decaps sets ek to the encapsulation key corresponding to dk.
pub fn encapsulation_key_set_decaps(ek: &mut Encapsulation_Key, dk: &Decapsulation_Key) {
    assert!(
        dk.pke_dk.k != 0,
        "crypto/mlkem: uninitialized Decapsulation_Key"
    );
    _mlkem::encapsulation_key_set_decaps(ek, dk);
    return;
}

/// encapsulation_key_bytes sets dst to the byte-encoding of ek.
pub fn encapsulation_key_bytes(ek: &Encapsulation_Key, dst: &mut [u8]) {
    assert!(
        ek.pke_ek.k != 0,
        "crypto/mlkem: uninitialized Encapsulation_Key"
    );

    let k_len: usize = if ek.pke_ek.k == _mlkem::K_512 {
        ENCAPSULATION_KEY_SIZES[Parameters::ML_KEM_512 as usize]
    } else if ek.pke_ek.k == _mlkem::K_768 {
        ENCAPSULATION_KEY_SIZES[Parameters::ML_KEM_768 as usize]
    } else if ek.pke_ek.k == _mlkem::K_1024 {
        ENCAPSULATION_KEY_SIZES[Parameters::ML_KEM_1024 as usize]
    } else {
        panic!("crypto/mlkem: invalid destination size");
    };

    let n = if dst.len() < k_len { dst.len() } else { k_len };
    let mut i = 0usize;
    while i < n {
        dst[i] = ek.raw_bytes[i];
        i += 1;
    }
    return;
}

/// encapsulation_key_clear clears ek to the uninitialized state.
pub fn encapsulation_key_clear(ek: &mut Encapsulation_Key) {
    _mlkem::encapsulation_key_clear(ek);
    return;
}

/// encaps_ek_raw_bytes uses the byte-encoded encapsulation key to generate a shared secret and an associated ciphertext. This routine fails if the system entropy source is unavailable or if the encapsulation key is invalid.
pub fn encaps_ek_raw_bytes(
    params: Parameters,
    raw_ek: &[u8],
    shared_secret: &mut [u8],
    ciphertext: &mut [u8],
) -> bool {
    let mut ek = Encapsulation_Key::default();
    if !encapsulation_key_set_bytes(&mut ek, params, raw_ek) {
        return false;
    }

    let ok = encaps_ek(&ek, shared_secret, ciphertext);
    encapsulation_key_clear(&mut ek);
    return ok;
}

///
pub fn encaps(
    params: Parameters,
    raw_ek: &[u8],
    shared_secret: &mut [u8],
    ciphertext: &mut [u8],
) -> bool {
    return encaps_ek_raw_bytes(params, raw_ek, shared_secret, ciphertext);
}

/// encaps_ek uses the encapsulation key to generate a shared secret and an associated ciphertext. This routine fails if the system entropy source is unavailable.
pub fn encaps_ek(ek: &Encapsulation_Key, shared_secret: &mut [u8], ciphertext: &mut [u8]) -> bool {
    assert!(
        shared_secret.len() == SHARED_SECRET_SIZE,
        "crypto/mlkem: invalid shared secret size"
    );

    if !crypto::HAS_RAND_BYTES {
        return false;
    }

    let mut m = [0u8; _mlkem::SYMBYTES];
    crypto::rand_bytes(&mut m);
    _mlkem::kem_encaps_internal(shared_secret, ciphertext, ek, &m);
    crypto::zero_explicit_bytes(&mut m);

    return true;
}

/// decaps uses the decapsulation key to generate a shared secret from a ciphertext. Due to ML-KEM's implicit rejection mechanism, this function will only return false if and only if the lengths of the inputs are invalid or the decapsulation key is uninitialized.
/// This routine returning true does not guarantee that the shared secret matches that generated by the peer.
pub fn decaps(dk: &Decapsulation_Key, ciphertext: &[u8], shared_secret: &mut [u8]) -> bool {
    assert!(
        shared_secret.len() == SHARED_SECRET_SIZE,
        "crypto/mlkem: invalid shared secret size"
    );

    let ct_len: usize = if dk.pke_dk.k == _mlkem::K_512 {
        CIPHERTEXT_SIZES[Parameters::ML_KEM_512 as usize]
    } else if dk.pke_dk.k == _mlkem::K_768 {
        CIPHERTEXT_SIZES[Parameters::ML_KEM_768 as usize]
    } else if dk.pke_dk.k == _mlkem::K_1024 {
        CIPHERTEXT_SIZES[Parameters::ML_KEM_1024 as usize]
    } else {
        return false;
    };
    if ciphertext.len() != ct_len {
        return false;
    }

    _mlkem::kem_decaps_internal(shared_secret, dk, ciphertext);
    return true;
}

/// encapsulation_key_params returns the Parameters used by an Encapsulation_Key.
pub fn encapsulation_key_params(k: &Encapsulation_Key) -> Parameters {
    return k_to_params(k.pke_ek.k);
}

/// decapsulation_key_params returns the Parameters used by a Decapsulation_Key.
pub fn decapsulation_key_params(k: &Decapsulation_Key) -> Parameters {
    return k_to_params(k.pke_dk.k);
}

/// encapsulation_key_size returns the byte size of an Encapsulation_Key.
pub fn encapsulation_key_size(k: &Encapsulation_Key) -> usize {
    return ENCAPSULATION_KEY_SIZES[encapsulation_key_params(k) as usize];
}

/// decapsulation_key_size returns the byte size of a Decapsulation_Key seed.
pub fn decapsulation_key_size(_k: &Decapsulation_Key) -> usize {
    return DECAPSULATION_KEY_SEED_SIZE;
}
