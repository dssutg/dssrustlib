// Private X25519 / Curve25519 field and scalar multiplication implementation.

/// SCALAR_SIZE is the size of an X25519 scalar (private key) in bytes.
pub(crate) const SCALAR_SIZE: usize = 32;
/// POINT_SIZE is the size of an X25519 point (public key/shared secret) in bytes.
pub(crate) const POINT_SIZE: usize = 32;

const N: usize = 5;
const RADIX: usize = 51;
const MASK_U64: u64 = (1u64 << RADIX) - 1;
const MASK_U128: u128 = (1u128 << RADIX) - 1;

// P is 2^255 - 19 in radix 2^51 limbs.
const P: [u64; N] = [MASK_U64 - 18, MASK_U64, MASK_U64, MASK_U64, MASK_U64];

// Field_Element is a value in GF(2^255 - 19) in five 51-bit limbs.
type Field_Element = [u64; N];

// carry_reduce normalizes u128 limb accumulators back to five 51-bit limbs.
fn carry_reduce(mut t: [u128; N]) -> Field_Element {
    let mut pass = 0usize;
    loop {
        let mut carried = false;
        let mut i = 0usize;
        while i < N - 1 {
            let c = t[i] >> RADIX;
            if c != 0 {
                carried = true;
            }
            t[i] &= MASK_U128;
            t[i + 1] = t[i + 1].wrapping_add(c);
            i += 1;
        }
        let c = t[N - 1] >> RADIX;
        if c != 0 {
            carried = true;
        }
        t[N - 1] &= MASK_U128;
        t[0] = t[0].wrapping_add(c.wrapping_mul(19));
        if !carried {
            break;
        }
        pass += 1;
        if pass >= 8 {
            break;
        }
    }
    let mut out = [0u64; N];
    let mut i = 0usize;
    while i < N {
        out[i] = t[i] as u64;
        i += 1;
    }
    return out;
}

// fe_zero sets a field element to zero.
pub(crate) fn fe_zero() -> Field_Element {
    return [0u64; N];
}

// fe_one sets a field element to one.
pub(crate) fn fe_one() -> Field_Element {
    let mut out = [0u64; N];
    out[0] = 1;
    return out;
}

// fe_from_bytes decodes a little-endian field element, ignoring the unused high bit.
pub(crate) fn fe_from_bytes(bytes: &[u8; POINT_SIZE]) -> Field_Element {
    let mut b = *bytes;
    b[31] &= 127;
    let mut out = [0u64; N];
    let mut i = 0usize;
    while i < N {
        let start = i * RADIX;
        let byte_off = start / 8;
        let shift = start % 8;
        let mut acc = 0u128;
        let mut j = 0usize;
        while j < 8 {
            let idx = byte_off + j;
            if idx < b.len() {
                acc |= (b[idx] as u128) << (j * 8);
            }
            j += 1;
        }
        out[i] = ((acc >> shift) & MASK_U128) as u64;
        i += 1;
    }
    return out;
}

// fe_canonical reduces a normalized limb array modulo p into canonical form.
fn fe_canonical(a: Field_Element) -> Field_Element {
    let mut tmp = [0u64; N];
    let mut borrow = 0i128;
    let mut i = 0usize;
    while i < N {
        let v = (a[i] as i128) - (P[i] as i128) - borrow;
        if v < 0 {
            tmp[i] = (v + (1i128 << RADIX)) as u64;
            borrow = 1;
        } else {
            tmp[i] = v as u64;
            borrow = 0;
        }
        i += 1;
    }
    if borrow == 0 {
        return tmp;
    }
    return a;
}

// fe_to_bytes encodes a field element as 32 little-endian bytes.
pub(crate) fn fe_to_bytes(out: &mut [u8; POINT_SIZE], a: &Field_Element) {
    let canon = fe_canonical(*a);
    let mut i = 0usize;
    while i < out.len() {
        out[i] = 0;
        i += 1;
    }
    let mut acc = 0u128;
    let mut acc_bits = 0usize;
    let mut out_idx = 0usize;
    let mut limb = 0usize;
    while limb < N {
        acc |= (canon[limb] as u128) << acc_bits;
        acc_bits += RADIX;
        while acc_bits >= 8 {
            if out_idx < out.len() {
                out[out_idx] = (acc & 0xff) as u8;
                out_idx += 1;
            }
            acc >>= 8;
            acc_bits -= 8;
        }
        limb += 1;
    }
    if acc_bits > 0 && out_idx < out.len() {
        out[out_idx] = (acc & 0xff) as u8;
    }
    return;
}

// fe_add adds two field elements modulo p.
pub(crate) fn fe_add(a: &Field_Element, b: &Field_Element) -> Field_Element {
    let mut t = [0u128; N];
    let mut i = 0usize;
    while i < N {
        t[i] = (a[i] as u128).wrapping_add(b[i] as u128);
        i += 1;
    }
    return carry_reduce(t);
}

// fe_sub subtracts two field elements modulo p.
pub(crate) fn fe_sub(a: &Field_Element, b: &Field_Element) -> Field_Element {
    let mut t = [0u128; N];
    let mut i = 0usize;
    while i < N {
        // Adding 2p keeps every limb non-negative before carry reduction.
        t[i] = (a[i] as u128)
            .wrapping_add((P[i] as u128).wrapping_mul(2))
            .wrapping_sub(b[i] as u128);
        i += 1;
    }
    return carry_reduce(t);
}

// reduce_product reduces a polynomial of degree up to 8 modulo 2^255 - 19.
fn reduce_product(mut t: [u128; 9]) -> Field_Element {
    let mut k = 8usize;
    while k >= 5 {
        let v = t[k];
        t[k] = 0;
        t[k - 5] = t[k - 5].wrapping_add(v.wrapping_mul(19));
        k -= 1;
    }
    let low = [t[0], t[1], t[2], t[3], t[4]];
    return carry_reduce(low);
}

// fe_mul multiplies two field elements modulo p.
pub(crate) fn fe_mul(a: &Field_Element, b: &Field_Element) -> Field_Element {
    let mut t = [0u128; 9];
    let mut i = 0usize;
    while i < N {
        let mut j = 0usize;
        while j < N {
            t[i + j] = t[i + j].wrapping_add((a[i] as u128).wrapping_mul(b[j] as u128));
            j += 1;
        }
        i += 1;
    }
    return reduce_product(t);
}

// fe_square squares a field element modulo p.
pub(crate) fn fe_square(a: &Field_Element) -> Field_Element {
    let mut t = [0u128; 9];
    let mut i = 0usize;
    while i < N {
        let ai = a[i] as u128;
        t[i + i] = t[i + i].wrapping_add(ai.wrapping_mul(ai));
        let mut j = i + 1;
        while j < N {
            let prod = ai.wrapping_mul(a[j] as u128);
            t[i + j] = t[i + j].wrapping_add(prod.wrapping_mul(2));
            j += 1;
        }
        i += 1;
    }
    return reduce_product(t);
}

// fe_mul_small multiplies a field element by a small constant.
pub(crate) fn fe_mul_small(a: &Field_Element, k: u64) -> Field_Element {
    let mut t = [0u128; N];
    let mut i = 0usize;
    while i < N {
        t[i] = (a[i] as u128).wrapping_mul(k as u128);
        i += 1;
    }
    return carry_reduce(t);
}

// fe_cond_swap conditionally swaps a and b when swap is non-zero.
pub(crate) fn fe_cond_swap(a: &mut Field_Element, b: &mut Field_Element, swap: u64) {
    let mask = swap.wrapping_neg();
    let mut i = 0usize;
    while i < N {
        let x = (a[i] ^ b[i]) & mask;
        a[i] ^= x;
        b[i] ^= x;
        i += 1;
    }
    return;
}

// fe_sq_n squares a repeatedly count times.
fn fe_sq_n(a: &Field_Element, count: usize) -> Field_Element {
    let mut x = *a;
    let mut i = 0usize;
    while i < count {
        x = fe_square(&x);
        i += 1;
    }
    return x;
}

// fe_inv returns the multiplicative inverse of a modulo p using the standard addition chain for p - 2 = 2^255 - 21 (254 squarings, 11 multiplies).
pub(crate) fn fe_inv(a: &Field_Element) -> Field_Element {
    let z2 = fe_square(a);
    let z4 = fe_square(&z2);
    let z8 = fe_square(&z4);
    let z9 = fe_mul(a, &z8);
    let z11 = fe_mul(&z2, &z9);
    let z22 = fe_square(&z11);
    let z31 = fe_mul(&z9, &z22);

    let s5 = fe_sq_n(&z31, 5);
    let z2_10_0 = fe_mul(&s5, &z31);
    let s10 = fe_sq_n(&z2_10_0, 10);
    let z2_20_0 = fe_mul(&s10, &z2_10_0);
    let s20 = fe_sq_n(&z2_20_0, 20);
    let z2_40_0 = fe_mul(&s20, &z2_20_0);
    let s40_10 = fe_sq_n(&z2_40_0, 10);
    let z2_50_0 = fe_mul(&s40_10, &z2_10_0);
    let s50 = fe_sq_n(&z2_50_0, 50);
    let z2_100_0 = fe_mul(&s50, &z2_50_0);
    let s100 = fe_sq_n(&z2_100_0, 100);
    let z2_200_0 = fe_mul(&s100, &z2_100_0);
    let s200_50 = fe_sq_n(&z2_200_0, 50);
    let z2_250_0 = fe_mul(&s200_50, &z2_50_0);
    let s250_5 = fe_sq_n(&z2_250_0, 5);
    return fe_mul(&s250_5, &z11);
}

// scalar_bit returns bit i of a scalar, or zero when i is negative.
fn scalar_bit(s: &[u8; SCALAR_SIZE], i: isize) -> u8 {
    if i < 0 {
        return 0;
    }
    let idx = (i >> 3) as usize;
    let shift = (i & 7) as u32;
    return (s[idx] >> shift) & 1;
}

// scalarmult computes scalar * point and writes the encoded result to dst.
pub(crate) fn scalarmult(dst: &mut [u8], scalar: &[u8], point: &[u8]) {
    assert!(
        scalar.len() == SCALAR_SIZE,
        "crypto/x25519: invalid scalar size"
    );
    assert!(
        point.len() == POINT_SIZE,
        "crypto/x25519: invalid point size"
    );
    assert!(
        dst.len() == POINT_SIZE,
        "crypto/x25519: invalid destination point size"
    );

    // Clamp the scalar.
    let mut e = [0u8; SCALAR_SIZE];
    let mut i = 0usize;
    while i < SCALAR_SIZE {
        e[i] = scalar[i];
        i += 1;
    }
    e[0] &= 248;
    e[31] &= 127;
    e[31] |= 64;

    let mut p = [0u8; POINT_SIZE];
    i = 0;
    while i < POINT_SIZE {
        p[i] = point[i];
        i += 1;
    }
    let x1 = fe_from_bytes(&p);
    let mut x2 = fe_one();
    let mut z2 = fe_zero();
    let mut x3 = x1;
    let mut z3 = fe_one();

    // Montgomery ladder.
    let mut swap: u64 = 0;
    let mut pos: isize = 254;
    while pos >= 0 {
        let b = scalar_bit(&e, pos) as u64;
        swap ^= b;
        fe_cond_swap(&mut x2, &mut x3, swap);
        fe_cond_swap(&mut z2, &mut z3, swap);
        swap = b;

        let t0 = fe_sub(&x3, &z3);
        let t1 = fe_sub(&x2, &z2);
        let x2_sum = fe_add(&x2, &z2);
        let z2_old_sum = fe_add(&x3, &z3);
        let z3_1 = fe_mul(&t0, &x2_sum);
        let z2_1 = fe_mul(&z2_old_sum, &t1);
        let t0_1 = fe_square(&t1);
        let t1_1 = fe_square(&x2_sum);
        let x3_1 = fe_add(&z3_1, &z2_1);
        let z2_diff = fe_sub(&z3_1, &z2_1);
        let x2_1 = fe_mul(&t1_1, &t0_1);
        let t1_diff = fe_sub(&t1_1, &t0_1);
        let z2_2 = fe_square(&z2_diff);
        let z3_2 = fe_mul_small(&t1_diff, 121666);
        let x3_2 = fe_square(&x3_1);
        let t0_2 = fe_add(&t0_1, &z3_2);
        let z3_3 = fe_mul(&x1, &z2_2);
        let z2_3 = fe_mul(&t1_diff, &t0_2);

        x2 = x2_1;
        x3 = x3_2;
        z2 = z2_3;
        z3 = z3_3;
        pos -= 1;
    }
    fe_cond_swap(&mut x2, &mut x3, swap);
    fe_cond_swap(&mut z2, &mut z3, swap);

    // Normalize coordinates: x = X / Z.
    let z2_inv = fe_inv(&z2);
    let result = fe_mul(&x2, &z2_inv);
    let mut out = [0u8; POINT_SIZE];
    fe_to_bytes(&mut out, &result);
    i = 0;
    while i < POINT_SIZE {
        dst[i] = out[i];
        i += 1;
    }
    crate::crypto::zero_explicit(&mut e);
    return;
}

// scalarmult_basepoint computes scalar * basepoint and writes the encoded result to dst.
pub(crate) fn scalarmult_basepoint(dst: &mut [u8], scalar: &[u8]) {
    let mut base = [0u8; POINT_SIZE];
    base[0] = 9;
    scalarmult(dst, scalar, &base);
    return;
}
