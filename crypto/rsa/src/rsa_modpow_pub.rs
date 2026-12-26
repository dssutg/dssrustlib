use crate::bigint;
use crate::crypto_util;
use crate::rsa::Public_Key;
use crate::rsa::EXPONENT_MAX_SIZE;
use crate::rsa::MODULUS_MAX_SIZE;
use crate::rsa_int;

const TLEN: usize = 2 * (2 + MODULUS_MAX_SIZE.div_ceil(31));

/// public_modpow computes x = x^e mod n using the public key, returning 1 on success and 0 on invalid input.
pub(crate) fn public_modpow(x: &mut [u8], pk: &Public_Key) -> u32 {
    assert!(pk._is_initialized, "crypto/rsa: uninitialized public key");

    let mut n = rsa_int::modulus_bytes(&pk._n);
    let mut nlen = rsa_int::modulus_len(&pk._n);
    while nlen > 0 && n[0] == 0 {
        n = &n[1..];
        nlen -= 1;
    }
    if nlen == 0 || nlen > (MODULUS_MAX_SIZE >> 3) || x.len() != nlen {
        return 0;
    }
    let mut z: i32 = (nlen << 3) as i32;
    let mut fwlen: usize = 1;
    while z > 0 {
        z -= 31;
        fwlen += 1;
    }
    // Convert fwlen to a count in 62-bit words.
    fwlen = (fwlen + 1) >> 1;

    let mut m: Vec<u32> = vec![u32::default(); 2 * fwlen];
    let mut a: Vec<u32> = vec![u32::default(); 2 * fwlen];

    bigint::i31_decode(&mut m, n);
    let m0i = bigint::i31_ninv31(m[1]);
    // If m[] is even then m0i == 0; otherwise m0i must be odd.
    let mut r = m0i & 1;
    r &= bigint::i31_decode_mod(&mut a, x, &m);

    let mut e_ = [0u8; EXPONENT_MAX_SIZE >> 3];
    crypto_util::write_u32_be(&mut e_, pk._e);
    let mut e_off: usize = 0;
    if e_[0] == 0 {
        e_off = 1;
    }
    let scratch_len = TLEN - 2 * fwlen;
    let mut scratch: Vec<u64> = vec![u64::default(); scratch_len];
    let _ = bigint::i62_modpow_opt(&mut a, &e_[e_off..], &m, m0i, &mut scratch);

    bigint::i31_encode(x, &a);
    return r;
}
