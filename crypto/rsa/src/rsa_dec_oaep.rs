use crate::crypto_util;
use crate::hash;
use crate::rsa::Key;
use crate::rsa::Private_Key;
use crate::rsa_int;
use crate::rsa_mgf1::mgf1_xor;
use crate::rsa_modpow_priv::private_modpow;
use crate::subtle;
use crate::Algorithm;

/// decrypt_oaep decrypts ciphertext with OAEP parameterized by label, hash_algo and mgf1_algo, writing the plaintext into dst and returning the plaintext slice and true on success.
pub fn decrypt_oaep<'a>(
    priv_key: &Private_Key,
    hash_algo: Algorithm,
    ciphertext: &[u8],
    dst: &'a mut [u8],
    label: &[u8],
    mgf1_algo: Algorithm,
) -> (&'a [u8], bool) {
    if !priv_key._is_initialized {
        return (&[], false);
    }
    let ct_len = ciphertext.len();
    if ct_len != rsa_int::modulus_len(&priv_key._pub_key._n) {
        return (&[], false);
    }
    if hash_algo == Algorithm::Invalid {
        return (&[], false);
    }
    let mut mgf1_algo_ = mgf1_algo;
    if mgf1_algo == Algorithm::Invalid {
        mgf1_algo_ = hash_algo;
    }

    let mut tmp = [0u8; 512];
    let pt_buf = &mut tmp[..ct_len];
    let mut i: usize = 0;
    while i < ct_len {
        pt_buf[i] = ciphertext[i];
        i += 1;
    }
    let r = private_modpow(pt_buf, priv_key);
    let (r_, l) = oaep_dec_unpad(hash_algo, mgf1_algo_, label, pt_buf);

    let mut ok = (r & r_) == 1;
    let mut plaintext: &'a [u8] = &[];
    if ok {
        if l <= dst.len() {
            let mut j: usize = 0;
            while j < l {
                dst[j] = pt_buf[j];
                j += 1;
            }
            plaintext = &dst[..l];
        } else {
            ok = false;
        }
    }
    crypto_util::zero_explicit_bytes(pt_buf);
    return (plaintext, ok);
}

/// oaep_max_plaintext_size returns the maximum supported plaintext size for a key with OAEP parameterized by hash_algo and mgf1_algo.
pub fn oaep_max_plaintext_size<T: Key>(k: &T, hash_algo: Algorithm, mgf1_algo: Algorithm) -> isize {
    if !k.key_is_initialized() {
        return 0;
    }
    if hash_algo == Algorithm::Invalid {
        return 0;
    }
    let mut mgf1_algo_ = mgf1_algo;
    if mgf1_algo == Algorithm::Invalid {
        mgf1_algo_ = hash_algo;
    }
    let overhead: isize =
        2 + hash::digest_size(hash_algo) as isize + hash::digest_size(mgf1_algo_) as isize;
    let mlen: isize = k.key_modulus_len() as isize;
    return mlen - overhead;
}

fn xor_hash_data(hash_algo: Algorithm, dst: &mut [u8], src: &[u8]) {
    let mut tmp = [0u8; hash::MAX_DIGEST_SIZE];
    let hash_len = hash::digest_size(hash_algo);
    hash::hash_into(hash_algo, src, &mut tmp[..hash_len]);
    let mut u: usize = 0;
    while u < hash_len {
        dst[u] ^= tmp[u];
        u += 1;
    }
    crypto_util::zero_explicit_bytes(&mut tmp[..hash_len]);
    return;
}

fn oaep_dec_unpad(
    hash_algo: Algorithm,
    mgf1_algo: Algorithm,
    label: &[u8],
    data: &mut [u8],
) -> (u32, usize) {
    let hash_len = hash::digest_size(hash_algo);
    let mut k = data.len();
    if k < (hash_len << 1) + 2 {
        return (0, 0);
    }

    // Unmask the seed, then the DB value.
    {
        let (left, db) = data.split_at_mut(1 + hash_len);
        let seed = &mut left[1..1 + hash_len];
        mgf1_xor(seed, mgf1_algo, db);
        mgf1_xor(db, mgf1_algo, seed);
        xor_hash_data(hash_algo, db, label);
    }

    // Verify padding in constant time.
    let mut r: u32 = subtle::eq_byte(data[0], 0) as u32;
    let mut s: u32 = 0;
    let mut zlen: u32 = 0;
    let mut u: usize = hash_len + 1;
    while u < k {
        let w: u32 = data[u] as u32;
        let nz: u32 = r & ((w.wrapping_add(0xff)) >> 8);
        s |= nz & subtle::eq_u32(w, 0x01);
        r &= subtle::not_u32(nz);
        zlen = zlen.wrapping_add(r);
        u += 1;
    }

    s &= subtle::ge_u32(zlen, hash_len as u32);

    if s != 0 {
        let plen: usize = 2 + hash_len + zlen as usize;
        k -= plen;
        let mut j: usize = 0;
        while j < k {
            data[j] = data[plen + j];
            j += 1;
        }
    }
    return (s, k);
}
