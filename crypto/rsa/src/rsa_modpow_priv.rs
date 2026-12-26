use crate::bigint;
use crate::rsa::Private_Key;
use crate::rsa::FACTOR_MAX_SIZE;
use crate::rsa_int;

const U: usize = 2 + FACTOR_MAX_SIZE.div_ceil(31);
const TLEN: usize = 4 * U;

/// private_modpow computes x = x^d mod n using the private key's CRT values, returning 1 on success and 0 on invalid input.
pub(crate) fn private_modpow(x: &mut [u8], sk: &Private_Key) -> u32 {
    assert!(sk._is_initialized, "crypto/rsa: uninitialized private key");

    let p_full = rsa_int::factor_bytes(&sk._p);
    let mut p = p_full;
    while !p.is_empty() && p[0] == 0 {
        p = &p[1..];
    }
    let q_full = rsa_int::factor_bytes(&sk._q);
    let mut q = q_full;
    while !q.is_empty() && q[0] == 0 {
        q = &q[1..];
    }
    let plen = p.len();
    let qlen = q.len();

    let big_len = if plen > qlen { plen } else { qlen };
    let mut z: i32 = (big_len << 3) as i32;
    let mut fwlen: usize = 1;
    while z > 0 {
        z -= 31;
        fwlen += 1;
    }
    // Convert size to 62-bit words.
    fwlen = (fwlen + 1) >> 1;

    if 6 * fwlen > TLEN {
        return 0;
    }

    let xlen = rsa_int::modulus_len(&sk._pub_key._n);
    let buf_len = 2 * TLEN;

    let mut mq: Vec<u32> = vec![u32::default(); buf_len];
    let mut mp: Vec<u32> = vec![u32::default(); buf_len];
    let mut s1: Vec<u32> = vec![u32::default(); buf_len];
    let mut s2: Vec<u32> = vec![u32::default(); buf_len];
    let mut t1: Vec<u32> = vec![u32::default(); buf_len];
    let mut t2: Vec<u32> = vec![u32::default(); buf_len];

    // Decode q and p.
    bigint::i31_decode(&mut mq, q);
    bigint::i31_decode(&mut mp, p);

    // Compare x with the encoded modulus n by computing the borrow carry.
    let n_bytes = rsa_int::modulus_bytes(&sk._pub_key._n);
    let mut r: u32 = 0;
    let mut u: usize = xlen;
    while u > 0 {
        u -= 1;
        let wn: u32 = n_bytes[u] as u32;
        let wx: u32 = x[u] as u32;
        r = ((wx.wrapping_sub(wn.wrapping_add(r))) >> 8) & 1;
    }

    // Compute s2 = x^dq mod q.
    let q0i = bigint::i31_ninv31(mq[1]);
    bigint::i31_decode_reduce(&mut s2, x, &mq);
    let scratch_q_len = TLEN - 3 * fwlen;
    let mut scratch_q: Vec<u64> = vec![u64::default(); scratch_q_len];
    let dq = rsa_int::factor_bytes(&sk._dq);
    r &= bigint::i62_modpow_opt(&mut s2, dq, &mq, q0i, &mut scratch_q);

    // Compute s1 = x^dp mod p.
    let p0i = bigint::i31_ninv31(mp[1]);
    bigint::i31_decode_reduce(&mut s1, x, &mp);
    let scratch_p_len = TLEN - 4 * fwlen;
    let mut scratch_p: Vec<u64> = vec![u64::default(); scratch_p_len];
    let dp = rsa_int::factor_bytes(&sk._dp);
    r &= bigint::i62_modpow_opt(&mut s1, dp, &mp, p0i, &mut scratch_p);

    // h = (s1 - s2) * (1/q) mod p
    bigint::i31_reduce(&mut t2, &s2, &mp);
    let borrow = bigint::i31_sub(&mut s1, &t2, 1);
    let _ = bigint::i31_add(&mut s1, &mp, borrow);
    bigint::i31_to_monty(&mut s1, &mp);
    let iq = rsa_int::factor_bytes(&sk._iq);
    bigint::i31_decode_reduce(&mut t1, iq, &mp);
    bigint::i31_montymul(&mut t2, &s1, &t1, &mp, p0i);

    // s = s2 + q*h
    let mut t3: Vec<u32> = vec![u32::default(); buf_len];
    let mut i: usize = 0;
    while i < buf_len {
        t3[i] = s2[i];
        i += 1;
    }
    bigint::i31_mulacc(&mut t3, &mq, &t2);

    bigint::i31_encode(x, &t3);
    return p0i & q0i & r;
}
