// i31 representation: x[0] encodes the announced bit length as `((k / 31) << 5) + (k % 31)`; x[1], x[2], ... are 31-bit little-endian value words.

use crate::rng;
use crate::subtle;

/// I31_MASK is the mask for one 31-bit value word.
pub(crate) const I31_MASK: u32 = 0x7fff_ffff;
const I62_MASK: u64 = 0x3fff_ffff_ffff_ffff;

/// _u32_bit_length returns the bit length of x, between 0 and 32 inclusive, in constant time.
pub(crate) fn _u32_bit_length(x_in: u32) -> u32 {
    let mut x = x_in;
    let mut k = subtle::neq_u32(x, 0);
    let mut c = subtle::gt_u32(x, 0xffff);
    x = subtle::csel_u32(x, x >> 16, c);
    k = k.wrapping_add(c << 4);
    c = subtle::gt_u32(x, 0x00ff);
    x = subtle::csel_u32(x, x >> 8, c);
    k = k.wrapping_add(c << 3);
    c = subtle::gt_u32(x, 0x000f);
    x = subtle::csel_u32(x, x >> 4, c);
    k = k.wrapping_add(c << 2);
    c = subtle::gt_u32(x, 0x0003);
    x = subtle::csel_u32(x, x >> 2, c);
    k = k.wrapping_add(c << 1);
    k = k.wrapping_add(subtle::gt_u32(x, 0x0001));
    return k;
}

/// _mul31 multiplies two 31-bit integers with a 62-bit result.
pub(crate) fn _mul31(x: u32, y: u32) -> u64 {
    return (x as u64) * (y as u64);
}

fn mul31_lo(x: u32, y: u32) -> u32 {
    return x.wrapping_mul(y) & I31_MASK;
}

fn rem_u32(hi: u32, lo: u32, d: u32) -> u32 {
    let qr = div_rem_u32(hi, lo, d);
    return qr.1;
}

fn div_u32(hi: u32, lo: u32, d: u32) -> u32 {
    let qr = div_rem_u32(hi, lo, d);
    return qr.0;
}

/// div_rem_u32 performs a constant-time division of hi:lo by d, returning (quotient, remainder).
pub(crate) fn div_rem_u32(hi_in: u32, lo_in: u32, d: u32) -> (u32, u32) {
    let mut hi = hi_in;
    let mut lo = lo_in;
    let mut quo: u32 = 0;
    let ch = subtle::eq_u32(hi, d);
    hi = subtle::csel_u32(hi, 0, ch);
    let mut k: u32 = 31;
    while k > 0 {
        let j: u32 = 32 - k;
        let w: u32 = (hi << j) | (lo >> k);
        let ctl: u32 = subtle::ge_u32(w, d) | (hi >> k);
        let hi2: u32 = (w.wrapping_sub(d)) >> j;
        let lo2: u32 = lo.wrapping_sub(d << k);
        hi = subtle::csel_u32(hi, hi2, ctl);
        lo = subtle::csel_u32(lo, lo2, ctl);
        quo |= ctl << k;
        k -= 1;
    }
    let cf: u32 = subtle::ge_u32(lo, d) | hi;
    quo |= cf;
    let rem: u32 = subtle::csel_u32(lo, lo.wrapping_sub(d), cf);
    return (quo, rem);
}

/// i31_rem computes the remainder of x divided by y.
pub(crate) fn i31_rem(x: &[u32], y: u32) -> u32 {
    let words: usize = ((x[0].wrapping_add(31)) >> 5) as usize;
    let mut r: u32 = 0;
    let mut i: isize = words as isize - 1;
    while i >= 0 {
        r = rem_u32(r, x[1 + i as usize], y);
        i -= 1;
    }
    return r;
}

/// i31_is_zero returns 1 if and only if x is zero, in constant time.
pub(crate) fn i31_is_zero(x: &[u32]) -> u32 {
    let mut z: u32 = 0;
    let mut u: u32 = (x[0].wrapping_add(31)) >> 5;
    while u > 0 {
        z |= x[u as usize];
        u -= 1;
    }
    return (!(z | 0u32.wrapping_sub(z))) >> 31;
}

/// i31_add adds b into a and returns the final carry when ctl is 1; when ctl is 0, a is left untouched but the carry is still computed.
pub(crate) fn i31_add(a: &mut [u32], b: &[u32], ctl: u32) -> u32 {
    let words: usize = ((a[0].wrapping_add(63)) >> 5) as usize;
    let mut carry: u32 = 0;
    let mut u: usize = 1;
    while u < words {
        let aw = a[u];
        let bw = b[u];
        let naw = aw.wrapping_add(bw).wrapping_add(carry);
        carry = naw >> 31;
        a[u] = subtle::csel_u32(aw, naw & I31_MASK, ctl);
        u += 1;
    }
    return carry;
}

/// i31_sub subtracts b from a and returns the final borrow (1 on underflow) when ctl is 1; when ctl is 0, a is left untouched but the borrow is still computed.
pub(crate) fn i31_sub(a: &mut [u32], b: &[u32], ctl: u32) -> u32 {
    let words: usize = ((a[0].wrapping_add(63)) >> 5) as usize;
    let mut carry: u32 = 0;
    let mut u: usize = 1;
    while u < words {
        let aw = a[u];
        let bw = b[u];
        let naw = aw.wrapping_sub(bw).wrapping_sub(carry);
        carry = naw >> 31;
        a[u] = subtle::csel_u32(aw, naw & I31_MASK, ctl);
        u += 1;
    }
    return carry;
}

/// i31_bit_length returns the encoded bit length of the value words x.
pub(crate) fn i31_bit_length(x: &[u32]) -> u32 {
    let mut tw: u32 = 0;
    let mut twk: u32 = 0;
    let mut xlen: usize = x.len();
    while xlen > 0 {
        xlen -= 1;
        let c = subtle::eq0_u32(tw);
        let w = x[xlen];
        tw = subtle::csel_u32(tw, w, c);
        twk = subtle::csel_u32(twk, xlen as u32, c);
    }
    return (twk << 5).wrapping_add(_u32_bit_length(tw));
}

/// i31_decode decodes a big-endian unsigned integer from src into x.
pub(crate) fn i31_decode(x: &mut [u32], src: &[u8]) {
    let mut u: isize = src.len() as isize - 1;
    let mut v: usize = 1;
    let mut acc: u32 = 0;
    let mut acc_len: u32 = 0;
    while u >= 0 {
        let b: u32 = src[u as usize] as u32;
        acc |= b << acc_len;
        acc_len = acc_len.wrapping_add(8);
        if acc_len >= 31 {
            x[v] = acc & I31_MASK;
            acc_len -= 31;
            acc = b >> (8 - acc_len);
            v += 1;
        }
        u -= 1;
    }
    if acc_len != 0 {
        x[v] = acc;
    }
    x[0] = i31_bit_length(&x[1..]);
    return;
}

/// i31_decode_mod decodes a big-endian integer into x and reduces it modulo m, returning 1 if the decoded value was lower than m and 0 otherwise.
pub(crate) fn i31_decode_mod(x: &mut [u32], src: &[u8], m: &[u32]) -> u32 {
    let _len: usize = src.len();
    let mlen: usize = ((m[0].wrapping_add(31)) >> 5) as usize;
    let mut tlen: usize = mlen << 2;
    if tlen < _len {
        tlen = _len;
    }
    tlen += 4;

    let mut res: u32 = 0;
    let mut pass: u32 = 0;
    while pass < 2 {
        let mut v: usize = 1;
        let mut acc: u32 = 0;
        let mut acc_len: u32 = 0;
        let mut u: usize = 0;
        while u < tlen {
            let b: u32 = if u < _len {
                src[_len - 1 - u] as u32
            } else {
                0
            };
            acc |= b << acc_len;
            acc_len = acc_len.wrapping_add(8);
            if acc_len >= 31 {
                let xw = acc & I31_MASK;
                acc_len -= 31;
                acc = b >> (8 - acc_len);
                if v <= mlen {
                    if pass == 1 {
                        x[v] = res & xw;
                    } else {
                        let cc: u32 = subtle::cmp_u32(xw, m[v]) as u32;
                        res = subtle::csel_u32(cc, res, subtle::eq0_u32(cc));
                    }
                } else if pass == 0 {
                    res = subtle::csel_u32(1, res, subtle::eq_u32(xw, 0));
                }
                v += 1;
            }
            u += 1;
        }
        res >>= 1;
        res |= res << 1;
        pass += 1;
    }

    x[0] = m[0];
    return res & 1;
}

/// i31_zero zeroes x and sets its encoded bit length to bit_len.
pub(crate) fn i31_zero(x: &mut [u32], bit_len: u32) {
    x[0] = bit_len;
    let words: usize = ((bit_len.wrapping_add(31)) >> 5) as usize;
    let mut i: usize = 1;
    while i <= words {
        x[i] = 0;
        i += 1;
    }
    return;
}

/// i31_mkrand fills x with random 31-bit words of the encoded size esize.
pub(crate) fn i31_mkrand(x: &mut [u32], esize: u32) {
    let _len: usize = ((esize.wrapping_add(31)) >> 5) as usize;
    let mut bytes: Vec<u8> = vec![u8::default(); _len * 4];
    rng::rand_bytes(&mut bytes);
    let mut u: usize = 0;
    while u < _len {
        let v = u * 4;
        x[1 + u] = (bytes[v] as u32)
            | ((bytes[v + 1] as u32) << 8)
            | ((bytes[v + 2] as u32) << 16)
            | ((bytes[v + 3] as u32) << 24);
        u += 1;
    }
    u = 1;
    while u < _len {
        x[u] &= I31_MASK;
        u += 1;
    }
    let m: u32 = (_len as u32) & 31;
    if m == 0 {
        x[_len] &= I31_MASK;
    } else {
        x[_len] &= I31_MASK >> (31 - m);
    }
    crate::crypto_util::zero_explicit_bytes(&mut bytes);
    return;
}

/// i31_rshift shifts x right by shift_amount bits (less than 31).
pub(crate) fn i31_rshift(x: &mut [u32], shift_amount: i32) {
    let _len: usize = ((x[0].wrapping_add(31)) >> 5) as usize;
    if _len == 0 {
        return;
    }
    let count: u32 = shift_amount as u32;
    let mut r: u32 = x[1] >> count;
    let mut u: usize = 2;
    while u <= _len {
        let w: u32 = x[u];
        x[u - 1] = ((w << (31 - count)) | r) & I31_MASK;
        r = w >> count;
        u += 1;
    }
    x[_len] = r;
    return;
}

/// i31_reduce reduces a modulo m and writes the result to x.
pub(crate) fn i31_reduce(x: &mut [u32], a: &[u32], m: &[u32]) {
    let m_bitlen = m[0];
    let mlen: usize = ((m_bitlen.wrapping_add(31)) >> 5) as usize;
    x[0] = m_bitlen;
    if m_bitlen == 0 {
        return;
    }
    let a_bitlen = a[0];
    let alen: usize = ((a_bitlen.wrapping_add(31)) >> 5) as usize;
    if a_bitlen < m_bitlen {
        let mut u: usize = 0;
        while u < alen {
            x[1 + u] = a[1 + u];
            u += 1;
        }
        while u < mlen {
            x[1 + u] = 0;
            u += 1;
        }
        return;
    }
    // Copy mlen-1 top words of a, then inject the remaining words one by one.
    let src_start = 2 + (alen - mlen);
    let mut u: usize = 0;
    while u < mlen - 1 {
        x[1 + u] = a[src_start + u];
        u += 1;
    }
    x[mlen] = 0;
    let mut uu: usize = 1 + alen - mlen;
    while uu > 0 {
        uu -= 1;
        i31_muladd_small(x, a[1 + uu], m);
    }
    return;
}

/// i31_decode_reduce decodes a big-endian integer from src and reduces it modulo m.
pub(crate) fn i31_decode_reduce(x: &mut [u32], src: &[u8], m: &[u32]) {
    let m_ebitlen = m[0];
    if m_ebitlen == 0 {
        x[0] = 0;
        return;
    }
    i31_zero(x, m_ebitlen);
    let mut m_rbitlen: u32 = m_ebitlen >> 5;
    m_rbitlen = (m_ebitlen & 31)
        .wrapping_add(m_rbitlen << 5)
        .wrapping_sub(m_rbitlen);
    let mblen: usize = ((m_rbitlen.wrapping_add(7)) >> 3) as usize;
    let mut k: usize = mblen - 1;
    let _len: usize = src.len();
    if k >= _len {
        i31_decode(x, src);
        x[0] = m_ebitlen;
        return;
    }
    i31_decode(x, &src[..k]);
    x[0] = m_ebitlen;
    let mut acc: u32 = 0;
    let mut acc_len: u32 = 0;
    loop {
        let v: u32 = src[k] as u32;
        if acc_len >= 23 {
            acc_len -= 23;
            acc <<= 8 - acc_len;
            acc |= v >> acc_len;
            i31_muladd_small(x, acc, m);
            acc = v & (0xffu32 >> (8 - acc_len));
        } else {
            acc = (acc << 8) | v;
            acc_len += 8;
        }
        k += 1;
        if k >= _len {
            break;
        }
    }
    if acc_len != 0 {
        acc = (acc | (x[1] << acc_len)) & I31_MASK;
        i31_rshift(x, (31 - acc_len) as i32);
        i31_muladd_small(x, acc, m);
    }
    return;
}

/// i31_muladd_small multiplies x by 2^31 and adds z, modulo m.
pub(crate) fn i31_muladd_small(x: &mut [u32], z: u32, m: &[u32]) {
    let m_bitlen = m[0];
    if m_bitlen == 0 {
        return;
    }
    if m_bitlen <= 31 {
        let hi: u32 = x[1] >> 1;
        let lo: u32 = (x[1] << 31) | z;
        x[1] = rem_u32(hi, lo, m[1]);
        return;
    }
    let mlen: usize = ((m_bitlen.wrapping_add(31)) >> 5) as usize;
    let mblr: u32 = m_bitlen & 31;
    let hi: u32 = x[mlen];
    let a0: u32;
    let a1: u32;
    let b0: u32;
    if mblr == 0 {
        a0 = x[mlen];
        let mut u: usize = mlen;
        while u >= 2 {
            x[u] = x[u - 1];
            u -= 1;
        }
        x[1] = z;
        a1 = x[mlen];
        b0 = m[mlen];
    } else {
        a0 = ((x[mlen] << (31 - mblr)) | (x[mlen - 1] >> mblr)) & I31_MASK;
        let mut u: usize = mlen;
        while u >= 2 {
            x[u] = x[u - 1];
            u -= 1;
        }
        x[1] = z;
        a1 = ((x[mlen] << (31 - mblr)) | (x[mlen - 1] >> mblr)) & I31_MASK;
        b0 = ((m[mlen] << (31 - mblr)) | (m[mlen - 1] >> mblr)) & I31_MASK;
    }
    let g = div_u32(a0 >> 1, a1 | (a0 << 31), b0);
    let q = subtle::csel_u32(
        subtle::csel_u32(g.wrapping_sub(1), 0, subtle::eq0_u32(g)),
        I31_MASK,
        subtle::eq_u32(a0, b0),
    );

    let mut cc: u32 = 0;
    let mut tb: u32 = 1;
    let mut u: usize = 1;
    while u <= mlen {
        let mw = m[u];
        let zl = _mul31(mw, q).wrapping_add(cc as u64);
        cc = (zl >> 31) as u32;
        let zw = (zl as u32) & I31_MASK;
        let xw = x[u];
        let mut nxw = xw.wrapping_sub(zw);
        cc = cc.wrapping_add(nxw >> 31);
        nxw &= I31_MASK;
        x[u] = nxw;
        tb = subtle::csel_u32(subtle::gt_u32(nxw, mw), tb, subtle::eq_u32(nxw, mw));
        u += 1;
    }
    let over = subtle::gt_u32(cc, hi);
    let under = subtle::not_u32(over) & (tb | subtle::lt_u32(cc, hi));
    let _ = i31_add(x, m, over);
    let _ = i31_sub(x, m, under);
    return;
}

/// i31_encode encodes x into big-endian unsigned bytes, truncating or zero-extending to dst.len().
pub(crate) fn i31_encode(dst: &mut [u8], x: &[u32]) {
    let xlen: usize = ((x[0].wrapping_add(31)) >> 5) as usize;
    if xlen == 0 {
        let mut i: usize = 0;
        while i < dst.len() {
            dst[i] = 0;
            i += 1;
        }
        return;
    }
    let mut _len: usize = dst.len();
    let mut k: usize = 1;
    let mut acc: u32 = 0;
    let mut acc_len: u32 = 0;
    while _len != 0 {
        let w: u32 = if k <= xlen { x[k] } else { 0 };
        k += 1;
        if acc_len == 0 {
            acc = w;
            acc_len = 31;
        } else {
            let z: u32 = acc | (w << acc_len);
            acc_len -= 1;
            acc = w >> (31 - acc_len);
            if _len >= 4 {
                _len -= 4;
                let bytes = [
                    ((z >> 24) & 0xff) as u8,
                    ((z >> 16) & 0xff) as u8,
                    ((z >> 8) & 0xff) as u8,
                    (z & 0xff) as u8,
                ];
                dst[_len] = bytes[0];
                dst[_len + 1] = bytes[1];
                dst[_len + 2] = bytes[2];
                dst[_len + 3] = bytes[3];
            } else {
                if _len >= 3 {
                    dst[_len - 3] = ((z >> 16) & 0xff) as u8;
                }
                if _len >= 2 {
                    dst[_len - 2] = ((z >> 8) & 0xff) as u8;
                }
                if _len >= 1 {
                    dst[_len - 1] = (z & 0xff) as u8;
                }
                return;
            }
        }
    }
    return;
}

/// i31_ninv31 computes -(1/x) mod 2^31; returns 0 for an even x.
pub(crate) fn i31_ninv31(x: u32) -> u32 {
    let mut y: u32 = 2u32.wrapping_sub(x);
    let mut i: usize = 0;
    while i < 4 {
        y = y.wrapping_mul(2u32.wrapping_sub(y.wrapping_mul(x)));
        i += 1;
    }
    return subtle::csel_u32(0, 0u32.wrapping_sub(y), x & 1) & I31_MASK;
}

/// i31_montymul computes d = x*y/R mod m (Montgomery multiplication).
pub(crate) fn i31_montymul(d: &mut [u32], x: &[u32], y: &[u32], m: &[u32], m0i: u32) {
    let _len: usize = ((m[0].wrapping_add(31)) >> 5) as usize;
    let len4: usize = _len & !3usize;
    i31_zero(d, m[0]);
    let mut dh: u32 = 0;
    let mut u: usize = 0;
    while u < _len {
        let xu = x[u + 1];
        let f = mul31_lo(d[1].wrapping_add(mul31_lo(xu, y[1])), m0i);
        let mut r: u64 = 0;
        let mut v: usize = 0;
        while v < len4 {
            let mut z = (d[v + 1] as u64)
                .wrapping_add(_mul31(xu, y[v + 1]))
                .wrapping_add(_mul31(f, m[v + 1]))
                .wrapping_add(r);
            r = z >> 31;
            d[v] = (z as u32) & I31_MASK;
            z = (d[v + 2] as u64)
                .wrapping_add(_mul31(xu, y[v + 2]))
                .wrapping_add(_mul31(f, m[v + 2]))
                .wrapping_add(r);
            r = z >> 31;
            d[v + 1] = (z as u32) & I31_MASK;
            z = (d[v + 3] as u64)
                .wrapping_add(_mul31(xu, y[v + 3]))
                .wrapping_add(_mul31(f, m[v + 3]))
                .wrapping_add(r);
            r = z >> 31;
            d[v + 2] = (z as u32) & I31_MASK;
            z = (d[v + 4] as u64)
                .wrapping_add(_mul31(xu, y[v + 4]))
                .wrapping_add(_mul31(f, m[v + 4]))
                .wrapping_add(r);
            r = z >> 31;
            d[v + 3] = (z as u32) & I31_MASK;
            v += 4;
        }
        while v < _len {
            let z = (d[v + 1] as u64)
                .wrapping_add(_mul31(xu, y[v + 1]))
                .wrapping_add(_mul31(f, m[v + 1]))
                .wrapping_add(r);
            r = z >> 31;
            d[v] = (z as u32) & I31_MASK;
            v += 1;
        }
        dh = dh.wrapping_add(r as u32);
        d[_len] = dh & I31_MASK;
        dh >>= 31;
        u += 1;
    }
    d[0] = m[0];
    let c = i31_sub(d, m, 0);
    let ctl = subtle::neq_u32(dh, 0) | subtle::not_u32(c);
    let _ = i31_sub(d, m, ctl);
    return;
}

/// i31_to_monty converts x into Montgomery representation modulo m.
pub(crate) fn i31_to_monty(x: &mut [u32], m: &[u32]) {
    let mut k: u32 = (m[0].wrapping_add(31)) >> 5;
    while k > 0 {
        i31_muladd_small(x, 0, m);
        k -= 1;
    }
    return;
}

/// i31_from_monty converts x back from Montgomery representation modulo m.
pub(crate) fn i31_from_monty(x: &mut [u32], m: &[u32], m0i: u32) {
    let _len: usize = ((m[0].wrapping_add(31)) >> 5) as usize;
    let mut iter: usize = 0;
    while iter < _len {
        let f = mul31_lo(x[1], m0i);
        let mut cc: u64 = 0;
        let mut v: usize = 0;
        while v < _len {
            let z = (x[v + 1] as u64)
                .wrapping_add(_mul31(f, m[v + 1]))
                .wrapping_add(cc);
            cc = z >> 31;
            if v != 0 {
                x[v] = (z as u32) & I31_MASK;
            }
            v += 1;
        }
        x[_len] = cc as u32;
        iter += 1;
    }
    let c = i31_sub(x, m, 0);
    let _ = i31_sub(x, m, subtle::not_u32(c));
    return;
}

/// i31_modpow computes x = x^e mod m in constant time.
pub(crate) fn i31_modpow(
    x: &mut [u32],
    e: &[u8],
    m: &[u32],
    m0i: u32,
    t1: &mut [u32],
    t2: &mut [u32],
) {
    let mlen: usize = ((m[0].wrapping_add(63)) >> 5) as usize;
    let elen: usize = e.len();
    let mut i: usize = 0;
    while i < mlen {
        t1[i] = x[i];
        i += 1;
    }
    i31_to_monty(t1, m);
    i31_zero(x, m[0]);
    x[1] = 1;
    let mut k: usize = 0;
    while k < elen << 3 {
        let ctl = ((e[elen - 1 - (k >> 3)] >> (k & 7)) & 1) as u32;
        i31_montymul(t2, x, t1, m, m0i);
        let mut j: usize = 0;
        while j < mlen {
            x[j] = subtle::csel_u32(x[j], t2[j], ctl);
            j += 1;
        }
        i31_montymul(t2, t1, t1, m, m0i);
        j = 0;
        while j < mlen {
            t1[j] = t2[j];
            j += 1;
        }
        k += 1;
    }
    return;
}

/// i31_mulacc computes d = d + a*b.
pub(crate) fn i31_mulacc(d: &mut [u32], a: &[u32], b: &[u32]) {
    let a_len: usize = ((a[0].wrapping_add(31)) >> 5) as usize;
    let b_len: usize = ((b[0].wrapping_add(31)) >> 5) as usize;
    let d_l: u32 = (a[0] & 31).wrapping_add(b[0] & 31);
    let d_h: u32 = (a[0] >> 5).wrapping_add(b[0] >> 5);
    d[0] = (d_h << 5)
        .wrapping_add(d_l)
        .wrapping_add((!d_l.wrapping_sub(31)) >> 31);
    let mut u: usize = 0;
    while u < b_len {
        let f = b[1 + u];
        let mut cc: u64 = 0;
        let mut v: usize = 0;
        while v < a_len {
            let z = (d[1 + u + v] as u64)
                .wrapping_add(_mul31(f, a[1 + v]))
                .wrapping_add(cc);
            cc = z >> 31;
            d[1 + u + v] = (z as u32) & I31_MASK;
            v += 1;
        }
        d[1 + u + a_len] = cc as u32;
        u += 1;
    }
    return;
}

fn fma1(x: u64, y: u64, v1: u64, v2: u64) -> (u64, u64) {
    let sum = (x as u128) * (y as u128) + (v1 as u128) + (v2 as u128);
    return ((sum >> 64) as u64, sum as u64);
}

fn fma2(x1: u64, y1: u64, x2: u64, y2: u64, v1: u64, v2: u64) -> (u64, u64) {
    let sum =
        (x1 as u128) * (y1 as u128) + (x2 as u128) * (y2 as u128) + (v1 as u128) + (v2 as u128);
    return ((sum >> 64) as u64, sum as u64);
}

fn mul62_lo(x: u64, y: u64) -> u64 {
    return x.wrapping_mul(y) & I62_MASK;
}

fn i62_sub(a: &mut [u64], b: &[u64], num: usize, ctl32: u32) -> u32 {
    let mut cc: u64 = 0;
    let ctl: u32 = 0u32.wrapping_sub(ctl32);
    let mask: u64 = (ctl as u64) | ((ctl as u64) << 32);
    let mut u: usize = 0;
    while u < num {
        let aw = a[u];
        let bw = b[u];
        let mut dw = aw.wrapping_sub(bw).wrapping_sub(cc);
        cc = dw >> 63;
        dw &= I62_MASK;
        a[u] = aw ^ (mask & (dw ^ aw));
        u += 1;
    }
    return cc as u32;
}

fn i62_montymul(d: &mut [u64], x: &[u64], y: &[u64], m: &[u64], num: usize, m0i: u64) {
    let mut dh: u64 = 0;
    let mut u: usize = 0;
    while u < num {
        d[u] = 0;
        u += 1;
    }
    u = 0;
    while u < num {
        let xu = x[u] << 2;
        let f = mul62_lo(d[0].wrapping_add(mul62_lo(x[u], y[0])), m0i) << 2;
        let first = fma2(xu, y[0], f, m[0], d[0] << 2, 0);
        let mut r = first.0;
        let mut v: usize = 1;
        while v < num {
            let pr = fma2(xu, y[v], f, m[v], d[v] << 2, r << 2);
            r = pr.0.wrapping_add(r >> 62);
            d[v - 1] = pr.1 >> 2;
            v += 1;
        }
        let zh = dh.wrapping_add(r);
        d[num - 1] = zh & I62_MASK;
        dh = zh >> 62;
        u += 1;
    }
    let c = i62_sub(d, m, num, 0);
    let ctl = (dh as u32) | subtle::not_u32(c);
    let _ = i62_sub(d, m, num, ctl);
    return;
}

fn i62_frommonty(x: &mut [u64], m: &[u64], num: usize, m0i: u64) {
    let mut iter: usize = 0;
    while iter < num {
        let mut cc: u64 = 0;
        let f = mul62_lo(x[0], m0i) << 2;
        let mut v: usize = 0;
        while v < num {
            let pr = fma1(f, m[v], x[v] << 2, cc);
            cc = pr.0 << 2;
            if v != 0 {
                x[v - 1] = pr.1 >> 2;
            }
            v += 1;
        }
        x[num - 1] = cc >> 2;
        iter += 1;
    }
    let c = i62_sub(x, m, num, 0);
    let _ = i62_sub(x, m, num, subtle::not_u32(c));
    return;
}

/// i62_modpow_opt computes x31 = x31^e mod m31 using 62-bit word operations with a window optimization when tmp has room.
/// The scratch contents are not observable to callers.
pub(crate) fn i62_modpow_opt(
    x31: &mut [u32],
    e: &[u8],
    m31: &[u32],
    m0i31: u32,
    tmp: &mut [u64],
) -> u32 {
    let twlen: usize = tmp.len();
    let mw31num: usize = ((m31[0].wrapping_add(31)) >> 5) as usize;
    let mw62num: usize = (mw31num + 1) >> 1;

    if mw31num < 4 || (mw62num << 2) > twlen {
        let txlen: usize = mw31num + 1;
        if twlen < txlen {
            return 0;
        }
        let mut scratch: Vec<u32> = vec![u32::default(); twlen * 2];
        let (t1, t2) = scratch.split_at_mut(txlen);
        i31_modpow(x31, e, m31, m0i31, t1, t2);
        return 1;
    }

    // Convert x to Montgomery representation (two 31-bit steps per 62-bit word).
    let mut i: usize = 0;
    while i < mw62num {
        i31_muladd_small(x31, 0, m31);
        i31_muladd_small(x31, 0, m31);
        i += 1;
    }

    let mut m: Vec<u64> = vec![u64::default(); mw62num];
    let mut x: Vec<u64> = vec![u64::default(); mw62num];
    let remaining_after_mx: usize = twlen - (mw62num << 1);
    let mut u: usize = 0;
    while u < mw31num {
        let v = u >> 1;
        if u + 1 == mw31num {
            m[v] = m31[u + 1] as u64;
            x[v] = x31[u + 1] as u64;
        } else {
            m[v] = (m31[u + 1] as u64) + ((m31[u + 2] as u64) << 31);
            x[v] = (x31[u + 1] as u64) + ((x31[u + 2] as u64) << 31);
        }
        u += 2;
    }

    let mut win_len: usize = 5;
    while win_len > 1 {
        let needed: usize = ((1usize << win_len) + 1) * mw62num;
        if needed <= remaining_after_mx {
            break;
        }
        win_len -= 1;
    }

    let mut m0i: u64 = m0i31 as u64;
    m0i = mul62_lo(m0i, 2u64.wrapping_add(mul62_lo(m0i, m[0])));

    let t2_slots: usize = 1usize << win_len;
    let mut t1: Vec<u64> = vec![u64::default(); mw62num];
    let mut t2: Vec<u64> = vec![u64::default(); t2_slots * mw62num];
    if win_len == 1 {
        let mut j: usize = 0;
        while j < mw62num {
            t2[j] = x[j];
            j += 1;
        }
    } else {
        let mut j: usize = 0;
        while j < mw62num {
            t2[mw62num + j] = x[j];
            j += 1;
        }
        let mut slot: usize = 2;
        while slot < t2_slots {
            let base_start = slot * mw62num;
            let prev_start = (slot - 1) * mw62num;
            // Compute t2[slot] = t2[slot-1] * x.
            let (left, right) = t2.split_at_mut(base_start);
            let prev = &left[prev_start..prev_start + mw62num];
            let base = &mut right[..mw62num];
            i62_montymul(base, prev, &x, &m, mw62num, m0i);
            slot += 1;
        }
    }

    // Set x to 1, in Montgomery representation.
    i31_zero(x31, m31[0]);
    let xw_index: usize = ((m31[0].wrapping_add(31)) >> 5) as usize;
    x31[xw_index] = 1;
    i31_muladd_small(x31, 0, m31);
    if (mw31num & 1) != 0 {
        i31_muladd_small(x31, 0, m31);
    }
    u = 0;
    while u < mw31num {
        let v = u >> 1;
        if u + 1 == mw31num {
            x[v] = x31[u + 1] as u64;
        } else {
            x[v] = (x31[u + 1] as u64) + ((x31[u + 2] as u64) << 31);
        }
        u += 2;
    }

    let mut e_pos: usize = 0;
    let e_len_total: usize = e.len();
    let mut acc: u32 = 0;
    let mut acc_len: usize = 0;
    while acc_len > 0 || e_pos < e_len_total {
        let mut k: usize = win_len;
        if acc_len < win_len {
            if e_pos < e_len_total {
                acc = (acc << 8) | (e[e_pos] as u32);
                e_pos += 1;
                acc_len += 8;
            } else {
                k = acc_len;
            }
        }
        let bits: u32 = (acc >> (acc_len - k)) & ((1u32 << k) - 1);
        acc_len -= k;

        let mut j: usize = 0;
        while j < k {
            i62_montymul(&mut t1, &x, &x, &m, mw62num, m0i);
            let mut q: usize = 0;
            while q < mw62num {
                x[q] = t1[q];
                q += 1;
            }
            j += 1;
        }

        if win_len > 1 {
            let mut q: usize = 0;
            while q < mw62num {
                t2[q] = 0;
                q += 1;
            }
            let mut ui: u32 = 1;
            let limit: u32 = 1u32 << k;
            while ui < limit {
                let mask: u64 = 0u64.wrapping_sub(subtle::eq_u32(ui, bits) as u64);
                let base_start: usize = (ui as usize) * mw62num;
                let mut vv: usize = 0;
                while vv < mw62num {
                    t2[vv] |= mask & t2[base_start + vv];
                    vv += 1;
                }
                ui += 1;
            }
        }

        i62_montymul(&mut t1, &x, &t2, &m, mw62num, m0i);
        let mask1: u64 = 0u64.wrapping_sub(subtle::eq0_u32(bits) as u64);
        let mask2: u64 = !mask1;
        let mut q: usize = 0;
        while q < mw62num {
            x[q] = (mask1 & x[q]) | (mask2 & t1[q]);
            q += 1;
        }
    }

    i62_frommonty(&mut x, &m, mw62num, m0i);

    u = 0;
    while u < mw31num {
        let zw = x[u >> 1];
        x31[u + 1] = (zw as u32) & I31_MASK;
        if u + 1 < mw31num {
            x31[u + 2] = (zw >> 31) as u32;
        }
        u += 2;
    }
    return 1;
}

/// i62_modpow_opt_as_i31 is i62_modpow_opt with a u32 scratch slice of even length.
pub(crate) fn i62_modpow_opt_as_i31(
    x31: &mut [u32],
    e: &[u8],
    m31: &[u32],
    m0i31: u32,
    tmp: &mut [u32],
) -> u32 {
    assert!(
        (tmp.len() & 1) == 0,
        "crypto/_bigint: temporary buffer length must be even"
    );
    let mut tmp64: Vec<u64> = vec![u64::default(); tmp.len() / 2];
    return i62_modpow_opt(x31, e, m31, m0i31, &mut tmp64);
}

const PRIME_TABLE: [u32; 256] = [
    0x0002u32, 0x0003u32, 0x0005u32, 0x0007u32, 0x000bu32, 0x000du32, 0x0011u32, 0x0013u32,
    0x0017u32, 0x001du32, 0x001fu32, 0x0025u32, 0x0029u32, 0x002bu32, 0x002fu32, 0x0035u32,
    0x003bu32, 0x003du32, 0x0043u32, 0x0047u32, 0x0049u32, 0x004fu32, 0x0053u32, 0x0059u32,
    0x0061u32, 0x0065u32, 0x0067u32, 0x006bu32, 0x006du32, 0x0071u32, 0x007fu32, 0x0083u32,
    0x0089u32, 0x008bu32, 0x0095u32, 0x0097u32, 0x009du32, 0x00a3u32, 0x00a7u32, 0x00adu32,
    0x00b3u32, 0x00b5u32, 0x00bfu32, 0x00c1u32, 0x00c5u32, 0x00c7u32, 0x00d3u32, 0x00dfu32,
    0x00e3u32, 0x00e5u32, 0x00e9u32, 0x00efu32, 0x00f1u32, 0x00fbu32, 0x0101u32, 0x0107u32,
    0x010du32, 0x010fu32, 0x0115u32, 0x0119u32, 0x011bu32, 0x0125u32, 0x0133u32, 0x0137u32,
    0x0139u32, 0x013du32, 0x014bu32, 0x0151u32, 0x015bu32, 0x015du32, 0x0161u32, 0x0167u32,
    0x016fu32, 0x0175u32, 0x017bu32, 0x017fu32, 0x0185u32, 0x018du32, 0x0191u32, 0x0199u32,
    0x01a3u32, 0x01a5u32, 0x01afu32, 0x01b1u32, 0x01b7u32, 0x01bbu32, 0x01c1u32, 0x01c9u32,
    0x01cdu32, 0x01cfu32, 0x01d3u32, 0x01dfu32, 0x01e7u32, 0x01ebu32, 0x01f3u32, 0x01f7u32,
    0x01fdu32, 0x0209u32, 0x020bu32, 0x021du32, 0x0223u32, 0x022du32, 0x0233u32, 0x0239u32,
    0x023bu32, 0x0241u32, 0x024bu32, 0x0251u32, 0x0257u32, 0x0259u32, 0x025fu32, 0x0265u32,
    0x0269u32, 0x026bu32, 0x0277u32, 0x0281u32, 0x0283u32, 0x0287u32, 0x028du32, 0x0293u32,
    0x0295u32, 0x02a1u32, 0x02a5u32, 0x02abu32, 0x02b3u32, 0x02bdu32, 0x02c5u32, 0x02cfu32,
    0x02d7u32, 0x02ddu32, 0x02e3u32, 0x02e7u32, 0x02efu32, 0x02f5u32, 0x02f9u32, 0x0301u32,
    0x0305u32, 0x0313u32, 0x031du32, 0x0329u32, 0x032bu32, 0x0335u32, 0x0337u32, 0x033bu32,
    0x033du32, 0x0347u32, 0x0355u32, 0x0359u32, 0x035bu32, 0x035fu32, 0x036du32, 0x0371u32,
    0x0373u32, 0x0377u32, 0x038bu32, 0x038fu32, 0x0397u32, 0x03a1u32, 0x03a9u32, 0x03adu32,
    0x03b3u32, 0x03b9u32, 0x03c7u32, 0x03cbu32, 0x03d1u32, 0x03d7u32, 0x03dfu32, 0x03e5u32,
    0x03f1u32, 0x03f5u32, 0x03fbu32, 0x03fdu32, 0x0407u32, 0x0409u32, 0x040fu32, 0x0419u32,
    0x041bu32, 0x0425u32, 0x0427u32, 0x042du32, 0x043fu32, 0x0443u32, 0x0445u32, 0x0449u32,
    0x044fu32, 0x0455u32, 0x045du32, 0x0463u32, 0x0469u32, 0x047fu32, 0x0481u32, 0x048bu32,
    0x0493u32, 0x049du32, 0x04a3u32, 0x04a9u32, 0x04b1u32, 0x04bdu32, 0x04c1u32, 0x04c7u32,
    0x04cdu32, 0x04cfu32, 0x04d5u32, 0x04e1u32, 0x04ebu32, 0x04fdu32, 0x04ffu32, 0x0503u32,
    0x0509u32, 0x050bu32, 0x0511u32, 0x0515u32, 0x0517u32, 0x051bu32, 0x0527u32, 0x0529u32,
    0x052fu32, 0x0551u32, 0x0557u32, 0x055du32, 0x0565u32, 0x0577u32, 0x0581u32, 0x058fu32,
    0x0593u32, 0x0595u32, 0x0599u32, 0x059fu32, 0x05a7u32, 0x05abu32, 0x05adu32, 0x05b3u32,
    0x05bfu32, 0x05c9u32, 0x05cbu32, 0x05cfu32, 0x05d1u32, 0x05d5u32, 0x05dbu32, 0x05e7u32,
    0x05f3u32, 0x05fbu32, 0x0607u32, 0x060du32, 0x0611u32, 0x0617u32, 0x061fu32, 0x0623u32,
    0x062bu32, 0x062fu32, 0x063du32, 0x0641u32, 0x0647u32, 0x0649u32, 0x064du32, 0x0653u32,
];

fn trial_divisions(x: &[u32]) -> u32 {
    let mut i: usize = 0;
    while i < PRIME_TABLE.len() {
        let factor = PRIME_TABLE[i];
        if factor > 11 && i31_rem(x, factor) == 0 {
            return 0;
        }
        i += 1;
    }
    return 1;
}

fn i62_miller_rabin(x: &[u32], n: usize, t: &mut [u32]) -> u32 {
    let xm1d2_len: usize = (((x[0].wrapping_sub(x[0] >> 5)).wrapping_add(7)) >> 3) as usize;
    let mut xm1d2: Vec<u8> = vec![u8::default(); xm1d2_len];
    i31_encode(&mut xm1d2, x);
    let mut cc: u32 = 0;
    let mut u: usize = 0;
    while u < xm1d2_len {
        let w: u32 = xm1d2[u] as u32;
        xm1d2[u] = ((w >> 1) | cc) as u8;
        cc = w << 7;
        u += 1;
    }
    let xm1d2_len_u32: usize = (xm1d2_len + 3) >> 2;
    let t_ = &mut t[xm1d2_len_u32..];
    let tlen: usize = t_.len();
    let xlen: usize = ((x[0].wrapping_add(31)) >> 5) as usize;
    let asize: u32 = x[0]
        .wrapping_sub(1)
        .wrapping_sub(subtle::eq0_u32(x[0] & 31));
    let x0i = i31_ninv31(x[1]);

    let mut round: usize = 0;
    while round < n {
        {
            let a = &mut t_[..];
            a[0] = x[0];
            a[xlen] = 0;
            i31_mkrand(a, asize);
        }
        let (a_part, t2_part) = t_.split_at_mut(1 + xlen);
        let mut t2 = t2_part;
        let mut t2len: usize = tlen - 1 - xlen;
        if (t2len & 1) != 0 {
            t2 = &mut t2[1..];
            t2len -= 1;
        }
        i62_modpow_opt_as_i31(a_part, &xm1d2, x, x0i, &mut t2[..t2len]);

        let mut eq1: u32 = a_part[1] ^ 1;
        let mut eqm1: u32 = a_part[1] ^ (x[1].wrapping_sub(1));
        let mut w: usize = 2;
        while w <= xlen {
            eq1 |= a_part[w];
            eqm1 |= a_part[w] ^ x[w];
            w += 1;
        }
        if (subtle::eq0_u32(eq1) | subtle::eq0_u32(eqm1)) == 0 {
            return 0;
        }
        round += 1;
    }
    return 1;
}

/// i62_mkprime generates a random prime of the encoded bit size esize into x.
pub(crate) fn i62_mkprime(x: &mut [u32], esize: u32, pubexp: u32, t: &mut [u32]) {
    x[0] = esize;
    let _len: usize = ((esize.wrapping_add(31)) >> 5) as usize;
    loop {
        i31_mkrand(x, esize);
        if (esize & 31) == 0 {
            x[_len] |= 0x6000_0000;
        } else if (esize & 31) == 1 {
            x[_len] |= 0x0000_0001;
            x[_len - 1] |= 0x4000_0000;
        } else {
            x[_len] |= 0x0000_0003u32 << ((esize & 31) - 2);
        }
        x[1] |= 0x0000_0003;

        let mut m3: u32 = 0;
        let mut m5: u32 = 0;
        let mut m7: u32 = 0;
        let mut m11: u32 = 0;
        let mut s7: usize = 0;
        let mut s11: usize = 0;
        let mut u: usize = 0;
        while u < _len {
            let w = x[1 + u];
            let w3 = (w & 0xffff) + (w >> 16);
            let w5 = (w & 0xffff) + (w >> 16);
            let w7 = (w & 0x7fff) + (w >> 15);
            let w11 = (w & 0xfffff) + (w >> 20);

            m3 = m3.wrapping_add(w3 << (u & 1));
            m3 = (m3 & 0xff).wrapping_add(m3 >> 8);

            m5 = m5.wrapping_add(w5 << ((4usize.wrapping_sub(u)) & 3));
            m5 = (m5 & 0xfff).wrapping_add(m5 >> 12);

            m7 = m7.wrapping_add(w7 << (s7 as u32));
            m7 = (m7 & 0x1ff).wrapping_add(m7 >> 9);
            s7 += 1;
            if s7 == 3 {
                s7 = 0;
            }

            m11 = m11.wrapping_add(w11 << (s11 as u32));
            s11 += 1;
            if s11 == 10 {
                s11 = 0;
            }
            m11 = (m11 & 0x3ff).wrapping_add(m11 >> 10);
            u += 1;
        }

        m3 = (m3 & 0x3f).wrapping_add(m3 >> 6);
        m3 = (m3 & 0x0f).wrapping_add(m3 >> 4);
        m3 = ((m3.wrapping_mul(43)) >> 5) & 3;

        m5 = (m5 & 0xff).wrapping_add(m5 >> 8);
        m5 = (m5 & 0x0f).wrapping_add(m5 >> 4);
        m5 = m5.wrapping_sub(20 & 0u32.wrapping_sub(subtle::gt_u32(m5, 19)));
        m5 = m5.wrapping_sub(10 & 0u32.wrapping_sub(subtle::gt_u32(m5, 9)));
        m5 = m5.wrapping_sub(5 & 0u32.wrapping_sub(subtle::gt_u32(m5, 4)));

        m7 = (m7 & 0x3f).wrapping_add(m7 >> 6);
        m7 = (m7 & 0x07).wrapping_add(m7 >> 3);
        m7 = ((m7.wrapping_mul(147)) >> 7) & 7;

        m11 = (m11 & 0x3ff).wrapping_add(m11 >> 10);
        m11 = (m11 & 0x3ff).wrapping_add(m11 >> 10);
        m11 = (m11 & 0x1f).wrapping_add(33).wrapping_sub(m11 >> 5);
        m11 = m11.wrapping_sub(44 & 0u32.wrapping_sub(subtle::gt_u32(m11, 43)));
        m11 = m11.wrapping_sub(22 & 0u32.wrapping_sub(subtle::gt_u32(m11, 21)));
        m11 = m11.wrapping_sub(11 & 0u32.wrapping_sub(subtle::gt_u32(m11, 10)));

        if m3 == 0 || m5 == 0 || m7 == 0 || m11 == 0 {
            continue;
        }
        if (pubexp == 3 && m3 == 1)
            || (pubexp == 5 && m5 == 1)
            || (pubexp == 7 && m7 == 1)
            || (pubexp == 11 && m11 == 1)
        {
            continue;
        }
        if trial_divisions(x) == 0 {
            continue;
        }

        let rounds: usize = if esize < 309 {
            12
        } else if esize < 464 {
            9
        } else if esize < 670 {
            6
        } else if esize < 877 {
            4
        } else if esize < 1341 {
            3
        } else {
            2
        };
        if i62_miller_rabin(x, rounds, t) == 1 {
            return;
        }
    }
}
