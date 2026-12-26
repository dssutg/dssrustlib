use crate::bigint;
use crate::crypto_util;
use crate::hash;
use crate::rng;
use crate::rsa::Private_Key;
use crate::rsa::Public_Key;
use crate::rsa_int;
use crate::rsa_mgf1::mgf1_xor;
use crate::rsa_modpow_priv::private_modpow;
use crate::rsa_modpow_pub::public_modpow;
use crate::subtle;
use crate::Algorithm;

/// verify_pss verifies a PSS signature by pub_key over msg hashed using hash_algo, with MGF1 parameterized by mgf1_algo and salt_len.
pub fn verify_pss(
    pub_key: &Public_Key,
    hash_algo: Algorithm,
    salt_len: usize,
    msg: &[u8],
    sig: &[u8],
    is_prehashed: bool,
    mgf1_algo: Algorithm,
) -> bool {
    if !pub_key._is_initialized {
        return false;
    }
    if hash_algo == Algorithm::Invalid {
        return false;
    }
    let mut mgf1_algo_ = mgf1_algo;
    if mgf1_algo == Algorithm::Invalid {
        mgf1_algo_ = hash_algo;
    }
    if sig.len() != rsa_int::modulus_len(&pub_key._n) {
        return false;
    }

    let mut msg_hash_buf = [0u8; hash::MAX_DIGEST_SIZE];
    let hash_len = hash::digest_size(hash_algo);
    if is_prehashed && msg.len() != hash_len {
        return false;
    }
    let msg_hash: &[u8] = if is_prehashed {
        msg
    } else {
        hash::hash_bytes_to_buffer(hash_algo, msg, &mut msg_hash_buf)
    };

    let mut sig_buf = [0u8; 512];
    let sig_ = &mut sig_buf[..sig.len()];
    let mut i: usize = 0;
    while i < sig.len() {
        sig_[i] = sig[i];
        i += 1;
    }
    if public_modpow(sig_, pub_key) != 1 {
        return false;
    }
    return pss_sig_unpad(hash_algo, mgf1_algo_, msg_hash, salt_len, pub_key, sig_) == 1;
}

/// sign_pss signs msg with priv_key using PSS and hash_algo, with MGF1 parameterized by mgf1_algo and salt_len, writing the signature into sig.
pub fn sign_pss(
    priv_key: &Private_Key,
    hash_algo: Algorithm,
    salt_len: usize,
    msg: &[u8],
    sig: &mut [u8],
    is_prehashed: bool,
    mgf1_algo: Algorithm,
) -> bool {
    if !priv_key._is_initialized {
        return false;
    }
    if sig.len() != rsa_int::modulus_len(&priv_key._pub_key._n) {
        return false;
    }
    if hash_algo == Algorithm::Invalid {
        return false;
    }
    let mut mgf1_algo_ = mgf1_algo;
    if mgf1_algo == Algorithm::Invalid {
        mgf1_algo_ = hash_algo;
    }
    if !rng::HAS_RAND_BYTES && salt_len != 0 {
        return false;
    }

    let mut msg_hash_buf = [0u8; hash::MAX_DIGEST_SIZE];
    let hash_len = hash::digest_size(hash_algo);
    if is_prehashed && msg.len() != hash_len {
        return false;
    }
    let msg_hash: &[u8] = if is_prehashed {
        msg
    } else {
        hash::hash_bytes_to_buffer(hash_algo, msg, &mut msg_hash_buf)
    };

    let n = rsa_int::modulus_bytes(&priv_key._pub_key._n);
    assert!(!n.is_empty() && n[0] != 0);
    let n_bitlen: usize = bigint::_u32_bit_length(n[0] as u32) as usize + (n.len() - 1) * 8;
    if pss_sig_pad(hash_algo, mgf1_algo_, msg_hash, salt_len, n_bitlen, sig) != 1 {
        return false;
    }
    return private_modpow(sig, priv_key) == 1;
}

fn pss_sig_unpad(
    data_algo: Algorithm,
    mgf1_algo: Algorithm,
    digest: &[u8],
    salt_len: usize,
    pk: &Public_Key,
    sig: &mut [u8],
) -> u32 {
    let hash_len = hash::digest_size(data_algo);
    let mut x: &mut [u8] = sig;

    let mut r: u32 = 0;

    let n = rsa_int::modulus_bytes(&pk._n);
    let nlen = rsa_int::modulus_len(&pk._n);
    let mut u: usize = 0;
    while u < nlen {
        if n[u] != 0 {
            break;
        }
        u += 1;
    }
    if u == nlen {
        return 0;
    }
    let mut n_bitlen: u32 = bigint::_u32_bit_length(n[u] as u32) + (((nlen - u - 1) as u32) << 3);
    n_bitlen -= 1;
    if (n_bitlen & 7) == 0 {
        r |= x[0] as u32;
        x = &mut x[1..];
    } else {
        let mask: u8 = 0xffu8 << (n_bitlen & 7);
        r |= (x[0] & mask) as u32;
    }
    let xlen: usize = ((n_bitlen + 7) >> 3) as usize;

    if hash_len > xlen || salt_len > xlen || (hash_len + salt_len + 2) > xlen {
        return 0;
    }

    r |= (x[xlen - 1] ^ 0xbc) as u32;

    let split = xlen - hash_len - 1;
    {
        let (mask_area, seed_area) = x.split_at_mut(split);
        mgf1_xor(mask_area, mgf1_algo, &seed_area[..hash_len]);
    }
    if (n_bitlen & 7) != 0 {
        x[0] &= 0xff >> (8 - (n_bitlen & 7));
    }

    let ps_len = xlen - hash_len - salt_len - 2;
    let mut i: usize = 0;
    while i < ps_len {
        r |= x[i] as u32;
        i += 1;
    }
    r |= (x[ps_len] ^ 0x01) as u32;

    // Recompute H = Hash(zeros8 || digest || salt).
    let mut tmp = [0u8; hash::MAX_DIGEST_SIZE];
    let h = &mut tmp[..hash_len];
    let zeros8 = [0u8; 8];
    let mut ctx = hash::empty_context();
    hash::init(&mut ctx, data_algo);
    hash::update(&mut ctx, &zeros8);
    hash::update(&mut ctx, digest);
    let salt_start = xlen - hash_len - salt_len - 1;
    {
        let salt = &x[salt_start..salt_start + salt_len];
        hash::update(&mut ctx, salt);
    }
    hash::finalize(&mut ctx, h);

    x = &mut x[xlen - hash_len - 1..];
    r |= subtle::eq0_u32(crypto_util::compare_constant_time(h, &x[..hash_len]) as u32);
    return subtle::eq0_u32(r);
}

fn pss_sig_pad(
    data_algo: Algorithm,
    mgf1_algo: Algorithm,
    digest: &[u8],
    salt_len: usize,
    n_bitlen_in: usize,
    sig: &mut [u8],
) -> u32 {
    let mut x: &mut [u8] = sig;
    let mut n_bitlen = n_bitlen_in;
    let hash_len = hash::digest_size(data_algo);

    n_bitlen -= 1;
    if (n_bitlen & 7) == 0 {
        x[0] = 0;
        x = &mut x[1..];
    }
    let xlen: usize = (n_bitlen + 7) >> 3;

    if hash_len > xlen || salt_len > xlen || (hash_len + salt_len + 2) > xlen {
        return 0;
    }

    let salt_start = xlen - hash_len - salt_len - 1;
    if salt_len != 0 {
        rng::rand_bytes(&mut x[salt_start..salt_start + salt_len]);
    }

    let seed_start = xlen - hash_len - 1;
    {
        let (left, right) = x.split_at_mut(seed_start);
        let salt = &left[salt_start..seed_start];
        let seed = &mut right[..hash_len];
        let zeros8 = [0u8; 8];
        let mut ctx = hash::empty_context();
        hash::init(&mut ctx, data_algo);
        hash::update(&mut ctx, &zeros8);
        hash::update(&mut ctx, digest);
        hash::update(&mut ctx, salt);
        hash::finalize(&mut ctx, seed);
    }

    let ps_len = xlen - salt_len - hash_len - 2;
    let mut i: usize = 0;
    while i < ps_len {
        x[i] = 0;
        i += 1;
    }
    x[ps_len] = 0x01;

    {
        let (mask_area, seed_area) = x.split_at_mut(seed_start);
        mgf1_xor(mask_area, mgf1_algo, &seed_area[..hash_len]);
    }

    let shift = ((xlen as u32) << 3) - (n_bitlen as u32);
    x[0] &= 0xffu8 >> shift;
    x[xlen - 1] = 0xbc;
    return 1;
}
