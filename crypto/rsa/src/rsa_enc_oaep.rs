use crate::hash;
use crate::rng;
use crate::rsa::Public_Key;
use crate::rsa_dec_oaep::oaep_max_plaintext_size;
use crate::rsa_int;
use crate::rsa_mgf1::mgf1_xor;
use crate::rsa_modpow_pub::public_modpow;
use crate::Algorithm;

/// encrypt_oaep encrypts plaintext with OAEP parameterized by label, hash_algo and mgf1_algo, writing the ciphertext into dst.
pub fn encrypt_oaep(
    pub_key: &Public_Key,
    hash_algo: Algorithm,
    plaintext: &[u8],
    dst: &mut [u8],
    label: &[u8],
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
    if dst.len() != rsa_int::modulus_len(&pub_key._n) {
        return false;
    }
    let max_pt = oaep_max_plaintext_size(pub_key, hash_algo, mgf1_algo_);
    if max_pt < 0 || plaintext.len() > max_pt as usize {
        return false;
    }
    if !rng::HAS_RAND_BYTES {
        return false;
    }
    if oaep_enc_pad(hash_algo, mgf1_algo_, label, dst, plaintext) != 1 {
        return false;
    }
    return public_modpow(dst, pub_key) == 1;
}

fn oaep_enc_pad(
    hash_algo: Algorithm,
    mgf1_algo: Algorithm,
    label: &[u8],
    dst: &mut [u8],
    src: &[u8],
) -> u32 {
    let hash_len = hash::digest_size(hash_algo);
    let src_len = src.len();
    let k = dst.len();

    // Place the message at the end of the buffer.
    let mut i: usize = 0;
    while i < src_len {
        dst[k - src_len + i] = src[i];
        i += 1;
    }
    hash::hash_into(hash_algo, label, &mut dst[1 + hash_len..1 + 2 * hash_len]);
    // Zero the PS padding region.
    let ps_start = 1 + 2 * hash_len;
    let ps_end = k - src_len - 1;
    i = ps_start;
    while i < ps_end {
        dst[i] = 0;
        i += 1;
    }
    dst[k - src_len - 1] = 0x01;

    // Split out seed and DB: EM = 0x00 || maskedSeed || maskedDB.
    let (left, db) = dst.split_at_mut(1 + hash_len);
    let seed = &mut left[1..1 + hash_len];
    rng::rand_bytes(seed);
    mgf1_xor(db, mgf1_algo, seed);
    mgf1_xor(seed, mgf1_algo, db);
    dst[0] = 0x00;
    return 1;
}
