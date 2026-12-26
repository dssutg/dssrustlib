//! Hash algorithm selector and one-shot helpers used by the X.509 API.
//! The implementation is inlined so this crate is independent.

use crate::x509::sha2::{Sha2_256, Sha2_512};

///
pub const MAX_DIGEST_SIZE: usize = 64;

/// Algorithm is the hash algorithm selector used by X.509/PKCS#8 structures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Algorithm {
    /// Invalid is the uninitialized/unsupported sentinel.
    Invalid,
    /// BLAKE2B is BLAKE2b (recognized selector; not used by X.509).
    BLAKE2B,
    /// BLAKE2S is BLAKE2s (recognized selector; not used by X.509).
    BLAKE2S,
    /// SHA224 is SHA-224.
    SHA224,
    /// SHA256 is SHA-256.
    SHA256,
    /// SHA384 is SHA-384.
    SHA384,
    /// SHA512 is SHA-512.
    SHA512,
    /// SHA512_256 is SHA-512/256.
    SHA512_256,
    /// SHA3_224 is SHA3-224.
    SHA3_224,
    /// SHA3_256 is SHA3-256.
    SHA3_256,
    /// SHA3_384 is SHA3-384.
    SHA3_384,
    /// SHA3_512 is SHA3-512.
    SHA3_512,
    /// SM3 is SM3.
    SM3,
    /// Legacy_KECCAK_224 is Keccak-224.
    Legacy_KECCAK_224,
    /// Legacy_KECCAK_256 is Keccak-256.
    Legacy_KECCAK_256,
    /// Legacy_KECCAK_384 is Keccak-384.
    Legacy_KECCAK_384,
    /// Legacy_KECCAK_512 is Keccak-512.
    Legacy_KECCAK_512,
    /// Insecure_MD5 is MD5 (legacy/insecure).
    Insecure_MD5,
    /// Insecure_SHA1 is SHA-1 (legacy/insecure).
    Insecure_SHA1,
}

/// DIGEST_SIZES is the Algorithm to digest size in bytes.
pub const DIGEST_SIZES: [usize; 19] = [
    0, 64, 32, 28, 32, 48, 64, 32, 28, 32, 48, 64, 32, 28, 32, 48, 64, 16, 20,
];

/// digest_size returns the digest size of `algorithm` in bytes.
pub fn digest_size(algorithm: Algorithm) -> usize {
    return DIGEST_SIZES[algorithm as usize];
}

/// hash_bytes_to_buffer hashes `data` with `algorithm` into `dst` and returns the prefix of `dst` holding the digest.
pub fn hash_bytes_to_buffer<'a>(algorithm: Algorithm, data: &[u8], dst: &'a mut [u8]) -> &'a [u8] {
    let len = digest_size(algorithm);
    assert!(
        dst.len() >= len,
        "crypto/hash: destination buffer too small"
    );
    match algorithm {
        Algorithm::SHA256 => {
            let mut ctx = Sha2_256::init();
            ctx.update(data);
            ctx.finalize(&mut dst[..len]);
            return &dst[..len];
        }
        Algorithm::SHA384 => {
            let mut ctx = Sha2_512::init_384();
            ctx.update(data);
            ctx.finalize(&mut dst[..len]);
            return &dst[..len];
        }
        Algorithm::SHA512 => {
            let mut ctx = Sha2_512::init_512();
            ctx.update(data);
            ctx.finalize(&mut dst[..len]);
            return &dst[..len];
        }
        Algorithm::Invalid => {
            panic!("crypto/hash: invalid hash algorithm");
        }
        Algorithm::BLAKE2B => {
            panic!("crypto/hash: unsupported hash algorithm in x509");
        }
        Algorithm::BLAKE2S => {
            panic!("crypto/hash: unsupported hash algorithm in x509");
        }
        Algorithm::SHA224 => {
            panic!("crypto/hash: unsupported hash algorithm in x509");
        }
        Algorithm::SHA512_256 => {
            panic!("crypto/hash: unsupported hash algorithm in x509");
        }
        Algorithm::SHA3_224 => {
            panic!("crypto/hash: unsupported hash algorithm in x509");
        }
        Algorithm::SHA3_256 => {
            panic!("crypto/hash: unsupported hash algorithm in x509");
        }
        Algorithm::SHA3_384 => {
            panic!("crypto/hash: unsupported hash algorithm in x509");
        }
        Algorithm::SHA3_512 => {
            panic!("crypto/hash: unsupported hash algorithm in x509");
        }
        Algorithm::SM3 => {
            panic!("crypto/hash: unsupported hash algorithm in x509");
        }
        Algorithm::Legacy_KECCAK_224 => {
            panic!("crypto/hash: unsupported hash algorithm in x509");
        }
        Algorithm::Legacy_KECCAK_256 => {
            panic!("crypto/hash: unsupported hash algorithm in x509");
        }
        Algorithm::Legacy_KECCAK_384 => {
            panic!("crypto/hash: unsupported hash algorithm in x509");
        }
        Algorithm::Legacy_KECCAK_512 => {
            panic!("crypto/hash: unsupported hash algorithm in x509");
        }
        Algorithm::Insecure_MD5 => {
            panic!("crypto/hash: unsupported hash algorithm in x509");
        }
        Algorithm::Insecure_SHA1 => {
            panic!("crypto/hash: unsupported hash algorithm in x509");
        }
    }
}
