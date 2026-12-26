use crate::bigint;
use crate::crypto_util;
use crate::rsa::Private_Key;
use crate::rsa::MODULUS_MAX_SIZE;
use crate::rsa::MODULUS_MIN_SIZE;
use crate::rsa::PUBLIC_EXPONENT;
use crate::subtle;

const TEMPS: usize = {
    let a = (((MODULUS_MAX_SIZE + 1) >> 1) + 61) / 31;
    let b = (7 * a + 1) >> 1;
    let c = b << 1;
    if 512 > c {
        512
    } else {
        c
    }
};

fn bufswap_u32(b1: &mut [u32], b2: &mut [u32]) {
    let l = b1.len();
    let mut u: usize = 0;
    while u < l {
        std::mem::swap(&mut b1[u], &mut b2[u]);
        u += 1;
    }
    return;
}

/// keygen_inner generates p, q, n, d, dp, dq and iq into sk for the requested key size in bits.
pub(crate) fn keygen_inner(sk: &mut Private_Key, key_size: usize) -> u32 {
    assert!((MODULUS_MIN_SIZE..=MODULUS_MAX_SIZE).contains(&key_size));

    let mut t32: Vec<u32> = vec![u32::default(); TEMPS];

    let mut esize_p: u32 = ((key_size as u32) + 1) >> 1;
    let mut esize_q: u32 = (key_size as u32) - esize_p;
    sk._p.v_len = ((esize_p + 7) >> 3) as usize;
    sk._q.v_len = ((esize_q + 7) >> 3) as usize;
    sk._dp.v_len = sk._p.v_len;
    sk._dq.v_len = sk._q.v_len;
    sk._iq.v_len = sk._p.v_len;

    sk._pub_key._n.v_len = (key_size + 7) >> 3;
    sk._pub_key._e = PUBLIC_EXPONENT;
    sk._d.v_len = sk._pub_key._n.v_len;

    // Convert bit sizes to encoded 31-bit word headers.
    esize_p += (bigint::_mul31(esize_p, 16913) >> 19) as u32;
    esize_q += (bigint::_mul31(esize_q, 16913) >> 19) as u32;
    let plen: usize = ((esize_p + 31) >> 5) as usize;
    let qlen: usize = ((esize_q + 31) >> 5) as usize;

    let p0_vlen = sk._p.v_len;
    let q0_vlen = sk._q.v_len;

    let (p_slice, rest) = t32.split_at_mut(1 + plen);
    let p = p_slice;
    let (q_slice, t) = rest.split_at_mut(1 + qlen);
    let q = q_slice;

    loop {
        bigint::i62_mkprime(p, esize_p, PUBLIC_EXPONENT, t);
        p[1] = p[1].wrapping_sub(1);
        if bigint::i31_rem(p, PUBLIC_EXPONENT) != 0 {
            p[1] = p[1].wrapping_add(1);
            break;
        }
    }
    loop {
        bigint::i62_mkprime(q, esize_q, PUBLIC_EXPONENT, t);
        q[1] = q[1].wrapping_sub(1);
        if bigint::i31_rem(q, PUBLIC_EXPONENT) != 0 {
            q[1] = q[1].wrapping_add(1);
            break;
        }
    }

    if esize_p == esize_q && bigint::i31_sub(p, q, 0) == 1 {
        bufswap_u32(&mut p[..1 + plen], q);
    }

    bigint::i31_encode(&mut sk._p.v[..p0_vlen], p);
    bigint::i31_encode(&mut sk._q.v[..q0_vlen], q);
    if crypto_util::compare_constant_time(&sk._p.v[..p0_vlen], &sk._q.v[..q0_vlen]) == 1 {
        return 0;
    }

    // Compute the public modulus n = p*q.
    bigint::i31_zero(t, p[0]);
    bigint::i31_mulacc(t, p, q);
    let n_vlen = sk._pub_key._n.v_len;
    bigint::i31_encode(&mut sk._pub_key._n.v[..n_vlen], t);

    // Compute the private exponent.
    p[1] = p[1].wrapping_sub(1);
    q[1] = q[1].wrapping_sub(1);
    let pub_e = sk._pub_key._e;
    if compute_privexp(sk, p, q, pub_e, t) != 1 {
        return 0;
    }

    // Compute d % (p - 1) and d % (q - 1).
    {
        let d_mod = &mut t[..1 + plen];
        bigint::i31_decode_reduce(d_mod, &sk._d.v[..sk._d.v_len], p);
        let dp_vlen = sk._dp.v_len;
        bigint::i31_encode(&mut sk._dp.v[..dp_vlen], d_mod);
    }
    {
        let d_mod = &mut t[..1 + plen];
        bigint::i31_decode_reduce(d_mod, &sk._d.v[..sk._d.v_len], q);
        let dq_vlen = sk._dq.v_len;
        bigint::i31_encode(&mut sk._dq.v[..dq_vlen], d_mod);
    }

    p[1] = p[1].wrapping_add(1);
    q[1] = q[1].wrapping_add(1);
    return compute_qinv(sk, p, q, plen, t);
}

fn compute_qinv(
    sk: &mut Private_Key,
    p: &mut [u32],
    q: &mut [u32],
    plen: usize,
    t: &mut [u32],
) -> u32 {
    // q^(-1) mod p = q^(p-2) mod p by Fermat's Little Theorem.
    {
        let (p_minus_two, two) = t.split_at_mut(1 + plen);
        let mut i: usize = 0;
        while i < 1 + plen {
            p_minus_two[i] = p[i];
            i += 1;
        }
        bigint::i31_zero(two, p[0]);
        bigint::i31_decode(two, &[2]);
        let _ = bigint::i31_sub(p_minus_two, two, 1);
        let iq_vlen = sk._iq.v_len;
        bigint::i31_encode(&mut sk._iq.v[..iq_vlen], p_minus_two);
    }

    let t_ = if (t.len() & 1) != 0 { &mut t[1..] } else { t };
    let m0i = bigint::i31_ninv31(p[1]);
    let ret = {
        let iq_vlen = sk._iq.v_len;
        let iq_bytes = &sk._iq.v[..iq_vlen];
        bigint::i62_modpow_opt_as_i31(q, iq_bytes, p, m0i, t_)
    };
    if ret != 0 {
        let iq_vlen = sk._iq.v_len;
        bigint::i31_encode(&mut sk._iq.v[..iq_vlen], q);
    }
    return ret;
}

fn compute_privexp(
    sk: &mut Private_Key,
    p_minus_one: &[u32],
    q_minus_one: &[u32],
    e: u32,
    tmp: &mut [u32],
) -> u32 {
    // phi = (p-1)*(q-1)
    bigint::i31_zero(tmp, p_minus_one[0]);
    bigint::i31_mulacc(tmp, p_minus_one, q_minus_one);
    let mut len: usize = ((tmp[0].wrapping_add(31)) >> 5) as usize;
    tmp[0] = bigint::i31_bit_length(&tmp[1..1 + len]);
    len = ((tmp[0].wrapping_add(31)) >> 5) as usize;

    // Divide phi by e, writing quotient k over phi and keeping r = phi % e.
    let mut r: u32 = 0;
    let mut u: usize = len;
    while u >= 1 {
        let hi: u32 = r >> 1;
        let lo: u32 = (r << 31).wrapping_add(tmp[u]);
        let qr = bigint::div_rem_u32(hi, lo, e);
        tmp[u] = qr.0;
        r = qr.1;
        u -= 1;
    }
    if r == 0 {
        return 0;
    }

    // Binary GCD for u0*e - v0*r = 1.
    let mut a: u32 = e;
    let mut b: u32 = r;
    let mut u0: u32 = 1;
    let mut v0: u32 = 0;
    let mut u1: u32 = r;
    let mut v1: u32 = e - 1;
    let hr: u32 = r.wrapping_add(1) >> 1;
    let he: u32 = (e >> 1).wrapping_add(1);
    let mut iter: usize = 0;
    while iter < 62 {
        let oa = a & 1;
        let ob = b & 1;
        let agtb = subtle::gt_u32(a, b);
        let bgta = subtle::gt_u32(b, a);
        let sab = oa & ob & agtb;
        let sba = oa & ob & bgta;

        let mut ctl = subtle::gt_u32(v1, v0);
        a = a.wrapping_sub(b & 0u32.wrapping_sub(sab));
        u0 = u0.wrapping_sub(u1.wrapping_sub(r & 0u32.wrapping_sub(ctl)) & 0u32.wrapping_sub(sab));
        v0 = v0.wrapping_sub(v1.wrapping_sub(e & 0u32.wrapping_sub(ctl)) & 0u32.wrapping_sub(sab));

        ctl = subtle::gt_u32(v0, v1);
        b = b.wrapping_sub(a & 0u32.wrapping_sub(sba));
        u1 = u1.wrapping_sub(u0.wrapping_sub(r & 0u32.wrapping_sub(ctl)) & 0u32.wrapping_sub(sba));
        v1 = v1.wrapping_sub(v0.wrapping_sub(e & 0u32.wrapping_sub(ctl)) & 0u32.wrapping_sub(sba));

        let da = subtle::not_u32(oa) | sab;
        let db = (oa & subtle::not_u32(ob)) | sba;

        ctl = v0 & 1;
        a ^= (a ^ (a >> 1)) & 0u32.wrapping_sub(da);
        u0 ^= (u0 ^ ((u0 >> 1).wrapping_add(hr & 0u32.wrapping_sub(ctl)))) & 0u32.wrapping_sub(da);
        v0 ^= (v0 ^ ((v0 >> 1).wrapping_add(he & 0u32.wrapping_sub(ctl)))) & 0u32.wrapping_sub(da);

        ctl = v1 & 1;
        b ^= (b ^ (b >> 1)) & 0u32.wrapping_sub(db);
        u1 ^= (u1 ^ ((u1 >> 1).wrapping_add(hr & 0u32.wrapping_sub(ctl)))) & 0u32.wrapping_sub(db);
        v1 ^= (v1 ^ ((v1 >> 1).wrapping_add(he & 0u32.wrapping_sub(ctl)))) & 0u32.wrapping_sub(db);
        iter += 1;
    }

    if a != 1 {
        return 0;
    }

    // d = u0 + v0*k
    let m_start: usize = 1 + len;
    let z_start: usize = m_start + 3;
    tmp[m_start] = (1 << 5) + 1;
    tmp[m_start + 1] = v0 & bigint::I31_MASK;
    tmp[m_start + 2] = v0 >> 31;
    let (before_z, z_slice) = tmp.split_at_mut(z_start);
    let (k_slice, m_slice) = before_z.split_at_mut(m_start);
    bigint::i31_zero(z_slice, k_slice[0]);
    z_slice[1] = u0 & bigint::I31_MASK;
    z_slice[2] = u0 >> 31;
    bigint::i31_mulacc(z_slice, k_slice, m_slice);

    let d_vlen = sk._d.v_len;
    bigint::i31_encode(&mut sk._d.v[..d_vlen], z_slice);
    return 1;
}
