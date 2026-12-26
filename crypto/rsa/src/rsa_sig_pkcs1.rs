use crate::crypto_util;
use crate::hash;
use crate::rsa::Private_Key;
use crate::rsa::Public_Key;
use crate::rsa_int;
use crate::rsa_modpow_priv::private_modpow;
use crate::rsa_modpow_pub::public_modpow;
use crate::Algorithm;

const OID_SHA1: [u8; 6] = [0x05, 0x2b, 0x0e, 0x03, 0x02, 0x1a];
const OID_SHA224: [u8; 10] = [0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x04];
const OID_SHA256: [u8; 10] = [0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01];
const OID_SHA384: [u8; 10] = [0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x02];
const OID_SHA512: [u8; 10] = [0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x03];
const OID_SHA512_256: [u8; 10] = [0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x06];

/// pkcs1_hash_oid returns the DER-encoded AlgorithmIdentifier OID bytes for the hash algorithm, or None if unsupported.
pub fn pkcs1_hash_oid(hash_algo: Algorithm) -> Option<&'static [u8]> {
    match hash_algo {
        Algorithm::Insecure_SHA1 => return Some(&OID_SHA1),
        Algorithm::SHA224 => return Some(&OID_SHA224),
        Algorithm::SHA256 => return Some(&OID_SHA256),
        Algorithm::SHA384 => return Some(&OID_SHA384),
        Algorithm::SHA512 => return Some(&OID_SHA512),
        Algorithm::SHA512_256 => return Some(&OID_SHA512_256),
        Algorithm::Invalid => return None,
        Algorithm::BLAKE2B => return None,
        Algorithm::BLAKE2S => return None,
        Algorithm::SHA3_224 => return None,
        Algorithm::SHA3_256 => return None,
        Algorithm::SHA3_384 => return None,
        Algorithm::SHA3_512 => return None,
        Algorithm::SM3 => return None,
        Algorithm::Legacy_KECCAK_224 => return None,
        Algorithm::Legacy_KECCAK_256 => return None,
        Algorithm::Legacy_KECCAK_384 => return None,
        Algorithm::Legacy_KECCAK_512 => return None,
        Algorithm::Insecure_MD5 => return None,
    }
}

const PKCS1_SELFTEST_DIGEST_SHA256: [u8; 32] = [
    0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x10,
    0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x20,
];

/// verify_pkcs1 verifies a PKCS#1 v1.5 signature by pub_key over msg hashed with hash_algo. If is_prehashed is true, msg is assumed to be a digest.
pub fn verify_pkcs1(
    pub_key: &Public_Key,
    hash_algo: Algorithm,
    msg: &[u8],
    sig: &[u8],
    is_prehashed: bool,
) -> bool {
    if !pub_key._is_initialized {
        return false;
    }
    if sig.len() != rsa_int::modulus_len(&pub_key._n) {
        return false;
    }
    let oid = match pkcs1_hash_oid(hash_algo) {
        Some(oid) => oid,
        None => return false,
    };
    let hash_len = hash::digest_size(hash_algo);

    let mut msg_hash_buf = [0u8; hash::MAX_DIGEST_SIZE];
    if is_prehashed && msg.len() != hash_len {
        return false;
    }
    let msg_hash: &[u8] = if is_prehashed {
        msg
    } else {
        hash::hash_bytes_to_buffer(hash_algo, msg, &mut msg_hash_buf)
    };

    let mut sig_buf = [0u8; 512];
    let mut padded_hash_buf = [0u8; 512];
    if sig.len() > sig_buf.len() {
        return false;
    }
    let padded_hash_ = &mut padded_hash_buf[..sig.len()];
    if pkcs1_sig_pad(oid, msg_hash, padded_hash_) != 1 {
        return false;
    }

    let sig_ = &mut sig_buf[..sig.len()];
    let mut i: usize = 0;
    while i < sig.len() {
        sig_[i] = sig[i];
        i += 1;
    }
    if public_modpow(sig_, pub_key) != 1 {
        return false;
    }
    return bytes_equal(sig_, padded_hash_);
}

/// sign_pkcs1 signs msg with priv_key using PKCS#1 v1.5 and hash_algo, writing the signature into sig.
pub fn sign_pkcs1(
    priv_key: &Private_Key,
    hash_algo: Algorithm,
    msg: &[u8],
    sig: &mut [u8],
    is_prehashed: bool,
) -> bool {
    if !priv_key._is_initialized {
        return false;
    }
    if sig.len() != rsa_int::modulus_len(&priv_key._pub_key._n) {
        return false;
    }
    let oid = match pkcs1_hash_oid(hash_algo) {
        Some(oid) => oid,
        None => return false,
    };

    let mut msg_hash_buf = [0u8; hash::MAX_DIGEST_SIZE];
    if is_prehashed && msg.len() != hash::digest_size(hash_algo) {
        return false;
    }
    let msg_hash: &[u8] = if is_prehashed {
        msg
    } else {
        hash::hash_bytes_to_buffer(hash_algo, msg, &mut msg_hash_buf)
    };

    if pkcs1_sig_pad(oid, msg_hash, sig) != 1 {
        return false;
    }
    return private_modpow(sig, priv_key) == 1;
}

fn bytes_equal(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i: usize = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    return true;
}

fn pkcs1_sig_pad(hash_oid: &[u8], hash: &[u8], x: &mut [u8]) -> u32 {
    let xlen = x.len();
    let hash_len = hash.len();
    let x3 = hash_oid[0] as usize;
    if xlen < x3 + hash_len + 21 {
        return 0;
    }
    x[0] = 0x00;
    x[1] = 0x01;
    let mut u = xlen - x3 - hash_len - 11;
    let mut i: usize = 2;
    while i < u {
        x[i] = 0xff;
        i += 1;
    }
    x[u] = 0x00;
    x[u + 1] = 0x30;
    x[u + 2] = (x3 + hash_len + 8) as u8;
    x[u + 3] = 0x30;
    x[u + 4] = (x3 + 4) as u8;
    x[u + 5] = 0x06;
    i = 0;
    while i < hash_oid.len() {
        x[u + 6 + i] = hash_oid[i];
        i += 1;
    }
    u += x3 + 7;
    x[u] = 0x05;
    u += 1;
    x[u] = 0x00;
    u += 1;
    x[u] = 0x04;
    u += 1;
    x[u] = hash_len as u8;
    u += 1;
    i = 0;
    while i < hash_len {
        x[u + i] = hash[i];
        i += 1;
    }
    return 1;
}

/// pkcs1_sig_selftest signs and verifies a fixed SHA-256 digest to validate a private key.
pub(crate) fn pkcs1_sig_selftest(priv_key: &Private_Key) -> bool {
    let mut sig_buf = [0u8; 512];
    let size = crate::rsa::private_key_size(priv_key);
    let sig = &mut sig_buf[..size];
    if !sign_pkcs1(
        priv_key,
        Algorithm::SHA256,
        &PKCS1_SELFTEST_DIGEST_SHA256,
        sig,
        true,
    ) {
        return false;
    }
    let ok = verify_pkcs1(
        &priv_key._pub_key,
        Algorithm::SHA256,
        &PKCS1_SELFTEST_DIGEST_SHA256,
        sig,
        true,
    );
    crypto_util::zero_explicit_bytes(&mut sig_buf);
    return ok;
}
