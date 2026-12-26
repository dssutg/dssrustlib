//! RSA PKCS#1 v1.5 and RSASSA-PSS signature verification using the crate's Montgomery big-integer arithmetic.
//! Key generation/signing are not needed by X.509 or TLS and are not inlined.

use crate::x509::bigint::{BigUint, Mont};
use crate::x509::hash;

/// MODULUS_MAX_SIZE is the maximum RSA modulus size in bits.
pub(crate) const MODULUS_MAX_SIZE: usize = 4096;
/// MODULUS_MIN_SIZE is the minimum RSA modulus size in bits.
pub(crate) const MODULUS_MIN_SIZE: usize = 1024;
/// EXPONENT_MAX_SIZE is the maximum public exponent size in bits.
pub(crate) const EXPONENT_MAX_SIZE: usize = 32;

/// Public_Key is a validated RSA public key.
#[derive(Clone, Debug)]
pub(crate) struct Public_Key {
    /// n holds the modulus magnitude bytes (trimmed of leading zeros).
    pub n_bytes: Vec<u8>,
    /// e is the public exponent.
    pub e: u32,
    /// n is the modulus as a BigUint.
    pub n: BigUint,
    /// mont is the Montgomery context modulo n.
    pub mont: Mont,
}

/// public_key_set_bytes validates and decodes a modulus and exponent.
pub(crate) fn public_key_set_bytes(n: &[u8], e: &[u8]) -> Option<Public_Key> {
    let mut n_start = 0usize;
    while n_start < n.len() && n[n_start] == 0 {
        n_start += 1;
    }
    let n_trim = &n[n_start..];
    if n_trim.is_empty() || n_trim.len() > MODULUS_MAX_SIZE >> 3 {
        return None;
    }
    if n_trim.len() < MODULUS_MIN_SIZE >> 3 {
        return None;
    }
    let n_big = BigUint::from_be_bytes(n_trim);
    if !n_big.is_odd() {
        return None;
    }
    let mut e_start = 0usize;
    while e_start < e.len() && e[e_start] == 0 {
        e_start += 1;
    }
    let e_trim = &e[e_start..];
    if e_trim.len() > EXPONENT_MAX_SIZE >> 3 {
        return None;
    }
    let mut e_val: u32 = 0;
    let mut i = 0usize;
    while i < e_trim.len() {
        e_val = (e_val << 8) | (e_trim[i] as u32);
        i += 1;
    }
    if e_val < 3 || (e_val & 1) == 0 {
        return None;
    }
    let mont = Mont::new(&n_big);
    return Some(Public_Key {
        n_bytes: n_trim.to_vec(),
        e: e_val,
        n: n_big,
        mont,
    });
}

/// public_modpow computes sig^e mod n and returns the fixed-width result.
fn public_modpow(sig: &[u8], pub_key: &Public_Key) -> Option<Vec<u8>> {
    let nlen = pub_key.n_bytes.len();
    if sig.len() != nlen {
        return None;
    }
    let sig_big = BigUint::from_be_bytes(sig);
    if sig_big.cmp_big(&pub_key.n) != std::cmp::Ordering::Less {
        return None;
    }
    let mut exp_buf = [0u8; 4];
    let e = pub_key.e;
    exp_buf[0] = (e >> 24) as u8;
    exp_buf[1] = (e >> 16) as u8;
    exp_buf[2] = (e >> 8) as u8;
    exp_buf[3] = e as u8;
    let mut start = 0usize;
    while start < 4 && exp_buf[start] == 0 {
        start += 1;
    }
    let base = pub_key.mont.to_mont(&sig_big);
    let result = pub_key.mont.pow(&base, &exp_buf[start..]);
    return Some(pub_key.mont.from_mont_bytes(&result, nlen));
}

fn pkcs1_hash_oid(alg: hash::Algorithm) -> Option<&'static [u8]> {
    match alg {
        hash::Algorithm::Insecure_SHA1 => {
            return Some(&[0x05, 0x2B, 0x0E, 0x03, 0x02, 0x1A]);
        }
        hash::Algorithm::SHA224 => {
            return Some(&[0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x04]);
        }
        hash::Algorithm::SHA256 => {
            return Some(&[0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01]);
        }
        hash::Algorithm::SHA384 => {
            return Some(&[0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x02]);
        }
        hash::Algorithm::SHA512 => {
            return Some(&[0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x03]);
        }
        hash::Algorithm::SHA512_256 => {
            return Some(&[0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x06]);
        }
        hash::Algorithm::Invalid => return None,
        hash::Algorithm::BLAKE2B => return None,
        hash::Algorithm::BLAKE2S => return None,
        hash::Algorithm::SHA3_224 => return None,
        hash::Algorithm::SHA3_256 => return None,
        hash::Algorithm::SHA3_384 => return None,
        hash::Algorithm::SHA3_512 => return None,
        hash::Algorithm::SM3 => return None,
        hash::Algorithm::Legacy_KECCAK_224 => return None,
        hash::Algorithm::Legacy_KECCAK_256 => return None,
        hash::Algorithm::Legacy_KECCAK_384 => return None,
        hash::Algorithm::Legacy_KECCAK_512 => return None,
        hash::Algorithm::Insecure_MD5 => return None,
    }
}

fn pkcs1_sig_pad(hash_oid: &[u8], hash: &[u8], x: &mut [u8]) -> bool {
    let xlen = x.len();
    let hash_len = hash.len();
    let x3 = hash_oid[0] as usize;
    if xlen < x3 + hash_len + 21 {
        return false;
    }
    x[0] = 0x00;
    x[1] = 0x01;
    let mut u = xlen - x3 - hash_len - 11;
    let mut i = 2usize;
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
    let mut j = 0usize;
    while j < hash_oid.len() {
        x[u + 6 + j] = hash_oid[j];
        j += 1;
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
    j = 0;
    while j < hash_len {
        x[u + j] = hash[j];
        j += 1;
    }
    return true;
}

/// verify_pkcs1 verifies a PKCS#1 v1.5 signature.
pub(crate) fn verify_pkcs1(
    pub_key: &Public_Key,
    hash_algo: hash::Algorithm,
    msg: &[u8],
    sig: &[u8],
    is_prehashed: bool,
) -> bool {
    if sig.len() != pub_key.n_bytes.len() {
        return false;
    }
    let oid_opt = pkcs1_hash_oid(hash_algo);
    let oid;
    match oid_opt {
        Some(v) => oid = v,
        None => return false,
    }
    let hash_len = hash::digest_size(hash_algo);
    let msg_hash_vec: Vec<u8>;
    if is_prehashed {
        if msg.len() != hash_len {
            return false;
        }
        msg_hash_vec = msg.to_vec();
    } else {
        if hash_len == 0 {
            return false;
        }
        let mut buf = [0u8; hash::MAX_DIGEST_SIZE];
        let _ = hash::hash_bytes_to_buffer(hash_algo, msg, &mut buf[..hash_len]);
        msg_hash_vec = buf[..hash_len].to_vec();
    }
    let msg_hash: &[u8] = &msg_hash_vec;
    let mut padded = vec![0u8; sig.len()];
    if !pkcs1_sig_pad(oid, msg_hash, &mut padded) {
        return false;
    }
    let dec_opt = public_modpow(sig, pub_key);
    let dec;
    match dec_opt {
        Some(v) => dec = v,
        None => return false,
    }
    let mut i = 0usize;
    while i < dec.len() {
        if dec[i] != padded[i] {
            return false;
        }
        i += 1;
    }
    return true;
}

fn mgf1_xor(data: &mut [u8], hash_algo: hash::Algorithm, seed: &[u8]) {
    let mut tmp = [0u8; hash::MAX_DIGEST_SIZE];
    let hlen = hash::digest_size(hash_algo);
    if hlen == 0 {
        return;
    }
    let blen = data.len();
    let mut u = 0usize;
    let mut c: u32 = 0;
    while u < blen {
        let mut counter = [0u8; 4];
        counter[0] = (c >> 24) as u8;
        counter[1] = (c >> 16) as u8;
        counter[2] = (c >> 8) as u8;
        counter[3] = c as u8;
        let mut combined = Vec::with_capacity(seed.len() + 4);
        combined.extend_from_slice(seed);
        combined.extend_from_slice(&counter);
        let _ = hash::hash_bytes_to_buffer(hash_algo, &combined, &mut tmp[..hlen]);
        let mut v = 0usize;
        while v < hlen && u + v < blen {
            data[u + v] ^= tmp[v];
            v += 1;
        }
        u += hlen;
        c = c.wrapping_add(1);
    }
    return;
}

fn pss_sig_unpad(
    data_algo: hash::Algorithm,
    mgf1_algo: hash::Algorithm,
    digest: &[u8],
    salt_len: usize,
    pub_key: &Public_Key,
    sig: &[u8],
) -> bool {
    let hash_len = hash::digest_size(data_algo);
    let mut x_vec = sig.to_vec();
    let n = &pub_key.n_bytes;
    let nlen = n.len();
    let mut u = 0usize;
    while u < nlen && n[u] == 0 {
        u += 1;
    }
    if u == nlen {
        return false;
    }
    let n_bitlen_full = (n_len_bits(n[u]) + ((nlen - u - 1) * 8) as u32) as usize;
    let n_bitlen = n_bitlen_full - 1;
    let mut r: u32 = 0;
    if (n_bitlen & 7) == 0 {
        r |= x_vec[0] as u32;
        x_vec.remove(0);
    } else {
        let mask = ((0xFFu32 << (n_bitlen & 7)) & 0xFF) as u8;
        r |= (x_vec[0] & mask) as u32;
    }
    let xlen = (n_bitlen + 7) >> 3;
    if hash_len > xlen || salt_len > xlen || (hash_len + salt_len + 2) > xlen {
        return false;
    }
    r |= (x_vec[xlen - 1] ^ 0xBC) as u32;
    let seed_start = xlen - hash_len - 1;
    let seed = x_vec[seed_start..seed_start + hash_len].to_vec();
    {
        let db = &mut x_vec[..seed_start];
        mgf1_xor(db, mgf1_algo, &seed);
    }
    if (n_bitlen & 7) != 0 {
        x_vec[0] &= 0xFFu8 >> (8 - (n_bitlen & 7));
    }
    let ps_end = xlen - hash_len - salt_len - 2;
    let mut i = 0usize;
    while i < ps_end {
        r |= x_vec[i] as u32;
        i += 1;
    }
    r |= (x_vec[ps_end] ^ 0x01) as u32;
    if r != 0 {
        return false;
    }
    let salt_start = xlen - hash_len - salt_len - 1;
    let salt = &x_vec[salt_start..salt_start + salt_len];
    let mut h = [0u8; hash::MAX_DIGEST_SIZE];
    let zeros = [0u8; 8];
    let mut combined = Vec::with_capacity(8 + digest.len() + salt.len());
    combined.extend_from_slice(&zeros);
    combined.extend_from_slice(digest);
    combined.extend_from_slice(salt);
    let _ = hash::hash_bytes_to_buffer(data_algo, &combined, &mut h[..hash_len]);
    let h_start = xlen - hash_len - 1;
    let mut eq = true;
    let mut j = 0usize;
    while j < hash_len {
        if h[j] != x_vec[h_start + j] {
            eq = false;
        }
        j += 1;
    }
    return eq;
}

fn n_len_bits(top: u8) -> u32 {
    let mut v = top as u32;
    let mut n = 0u32;
    while v != 0 {
        n += 1;
        v >>= 1;
    }
    return n;
}

/// verify_pss verifies an RSASSA-PSS signature.
pub(crate) fn verify_pss(
    pub_key: &Public_Key,
    hash_algo: hash::Algorithm,
    salt_len: usize,
    msg: &[u8],
    sig: &[u8],
    is_prehashed: bool,
    mgf1_algo: Option<hash::Algorithm>,
) -> bool {
    if hash_algo == hash::Algorithm::Invalid {
        return false;
    }
    if sig.len() != pub_key.n_bytes.len() {
        return false;
    }
    let mut mgf1 = hash_algo;
    match mgf1_algo {
        Some(v) => {
            if v != hash::Algorithm::Invalid {
                mgf1 = v;
            }
        }
        None => {}
    }
    let hash_len = hash::digest_size(hash_algo);
    if hash_len == 0 {
        return false;
    }
    if hash::digest_size(mgf1) == 0 {
        return false;
    }
    let msg_hash_vec: Vec<u8>;
    if is_prehashed {
        if msg.len() != hash_len {
            return false;
        }
        msg_hash_vec = msg.to_vec();
    } else {
        let mut buf = [0u8; hash::MAX_DIGEST_SIZE];
        let _ = hash::hash_bytes_to_buffer(hash_algo, msg, &mut buf[..hash_len]);
        msg_hash_vec = buf[..hash_len].to_vec();
    }
    let msg_hash: &[u8] = &msg_hash_vec;
    let dec_opt = public_modpow(sig, pub_key);
    let dec;
    match dec_opt {
        Some(v) => dec = v,
        None => return false,
    }
    return pss_sig_unpad(hash_algo, mgf1, msg_hash, salt_len, pub_key, &dec);
}
