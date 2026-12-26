// Private X448 / Curve448 field and scalar multiplication implementation.

/// SCALAR_SIZE is the size of an X448 scalar (private key) in bytes.
pub(crate) const SCALAR_SIZE: usize = 56;
/// POINT_SIZE is the size of an X448 point (public key/shared secret) in bytes.
pub(crate) const POINT_SIZE: usize = 56;

const N: usize = 8;
const RADIX: usize = 56;
const MASK_U64: u64 = (1u64 << RADIX) - 1;
const MASK_U128: u128 = (1u128 << RADIX) - 1;

// P is 2^448 - 2^224 - 1 in radix 2^56 limbs.
const P: [u64; N] = [
    MASK_U64,
    MASK_U64,
    MASK_U64,
    MASK_U64,
    MASK_U64 - 1,
    MASK_U64,
    MASK_U64,
    MASK_U64,
];

// Field_Element is a value in GF(2^448 - 2^224 - 1) in eight 56-bit limbs.
type Field_Element = [u64; N];

// carry_reduce normalizes u128 limb accumulators back to eight 56-bit limbs.
fn carry_reduce(mut t: [u128; N]) -> Field_Element {
    let mut pass = 0usize;
    loop {
        let mut carried = false;
        let mut i = 0usize;
        while i < N {
            let c = t[i] >> RADIX;
            if c != 0 {
                carried = true;
            }
            t[i] &= MASK_U128;
            if i + 1 < N {
                t[i + 1] = t[i + 1].wrapping_add(c);
            } else {
                // B^8 = B^4 + 1 modulo p.
                t[0] = t[0].wrapping_add(c);
                t[4] = t[4].wrapping_add(c);
            }
            i += 1;
        }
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

// fe_from_bytes decodes a little-endian field element.
pub(crate) fn fe_from_bytes(bytes: &[u8; POINT_SIZE]) -> Field_Element {
    let mut out = [0u64; N];
    let mut i = 0usize;
    while i < N {
        let byte_off = i * 7;
        let mut acc = 0u64;
        let mut j = 0usize;
        while j < 7 {
            acc |= (bytes[byte_off + j] as u64) << (j * 8);
            j += 1;
        }
        out[i] = acc & MASK_U64;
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

// fe_to_bytes encodes a field element as 56 little-endian bytes.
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

// reduce_product reduces a polynomial of degree up to 14 modulo p.
fn reduce_product(mut t: [u128; 15]) -> Field_Element {
    let mut k = 14usize;
    while k >= 8 {
        let v = t[k];
        t[k] = 0;
        // B^k = B^(k-4) + B^(k-8) modulo p.
        t[k - 4] = t[k - 4].wrapping_add(v);
        t[k - 8] = t[k - 8].wrapping_add(v);
        k -= 1;
    }
    let low = [t[0], t[1], t[2], t[3], t[4], t[5], t[6], t[7]];
    return carry_reduce(low);
}

// fe_mul multiplies two field elements modulo p.
pub(crate) fn fe_mul(a: &Field_Element, b: &Field_Element) -> Field_Element {
    let mut t = [0u128; 15];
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
    let mut t = [0u128; 15];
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

pub(crate) fn fe_inv(a: &Field_Element) -> Field_Element {
    // Step 1-3: t0 = x^3, t0 = x^7.
    let mut t0 = fe_square(a);
    t0 = fe_mul(a, &t0);
    t0 = fe_square(&t0);
    t0 = fe_mul(a, &t0);
    // Step 7: t1 = x^0x38.
    let mut t1 = fe_sq_n(&t0, 3);
    // Step 8: t0 = x^0x3f.
    t0 = fe_mul(&t0, &t1);
    // Step 14: t1 = x^0xfc0.
    t1 = fe_sq_n(&t0, 6);
    // Step 15: t1 = x^0xfff.
    t1 = fe_mul(&t0, &t1);
    // Step 27: t2 = x^0xfff000.
    let mut t2 = fe_sq_n(&t1, 12);
    // Step 28: t1 = x^0xffffff.
    t1 = fe_mul(&t1, &t2);
    // Step 34: t2 = x^0x3fffffc0.
    t2 = fe_sq_n(&t1, 6);
    // Step 35: t0 = x^0x3fffffff.
    t0 = fe_mul(&t0, &t2);
    // Step 53: t2 = x^0xffffff000000.
    t2 = fe_sq_n(&t2, 18);
    // Step 54: t1 = x^0xffffffffffff.
    t1 = fe_mul(&t1, &t2);
    // Step 102: t2 = x^0xffffffffffff000000000000.
    t2 = fe_sq_n(&t1, 48);
    // Step 103: t1 = x^0xffffffffffffffffffffffff.
    t1 = fe_mul(&t1, &t2);
    // Step 199: t2 = x^(0xffffffffffffffffffffffff << 96).
    t2 = fe_sq_n(&t1, 96);
    // Step 200: t1 = x^0xffffffffffffffffffffffffffffffffffffffffffffffff.
    t1 = fe_mul(&t1, &t2);
    // Step 230.
    t1 = fe_sq_n(&t1, 30);
    // Step 231: t0 = x^0x3fffffffffffffffffffffffffffffffffffffffffffffffffffffff.
    t0 = fe_mul(&t0, &t1);
    // Step 232-233.
    t1 = fe_square(&t0);
    t1 = fe_mul(a, &t1);
    // Step 456.
    t1 = fe_sq_n(&t1, 223);
    // Step 457.
    t0 = fe_mul(&t0, &t1);
    // Step 459.
    t0 = fe_sq_n(&t0, 2);
    // Step 460.
    return fe_mul(a, &t0);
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
        "crypto/x448: invalid scalar size"
    );
    assert!(point.len() == POINT_SIZE, "crypto/x448: invalid point size");
    assert!(
        dst.len() == POINT_SIZE,
        "crypto/x448: invalid destination point size"
    );

    // Clamp the scalar.
    let mut e = [0u8; SCALAR_SIZE];
    let mut i = 0usize;
    while i < SCALAR_SIZE {
        e[i] = scalar[i];
        i += 1;
    }
    e[0] &= 252;
    e[55] |= 128;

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

    // For t = 448 - 1 down to 0.
    let mut swap: u64 = 0;
    let mut pos: isize = 447;
    while pos >= 0 {
        let k_t = scalar_bit(&e, pos) as u64;
        swap ^= k_t;
        fe_cond_swap(&mut x2, &mut x3, swap);
        fe_cond_swap(&mut z2, &mut z3, swap);
        swap = k_t;

        // A = x_2 + z_2
        let a = fe_add(&x2, &z2);
        // B = x_2 - z_2
        let b = fe_sub(&x2, &z2);
        // D = x_3 - z_3
        let d = fe_sub(&x3, &z3);
        // DA = D * A
        let da = fe_mul(&d, &a);
        // C = x_3 + z_3
        let c = fe_add(&x3, &z3);
        // CB = C * B
        let cb = fe_mul(&c, &b);
        // z_3 = x_1 * (DA - CB)^2
        let da_minus_cb = fe_sub(&da, &cb);
        let diff_sq = fe_square(&da_minus_cb);
        let z3_new = fe_mul(&x1, &diff_sq);
        // x_3 = (DA + CB)^2
        let da_plus_cb = fe_add(&da, &cb);
        let x3_new = fe_square(&da_plus_cb);

        // AA = A^2
        let aa = fe_square(&a);
        // BB = B^2
        let bb = fe_square(&b);
        // x_2 = AA * BB
        let x2_new = fe_mul(&aa, &bb);
        // E = AA - BB
        let e_diff = fe_sub(&aa, &bb);
        // z_2 = E * (AA + a24 * E), a24 = 39081
        let a24_e = fe_mul_small(&e_diff, 39081);
        let sum = fe_add(&aa, &a24_e);
        let z2_new = fe_mul(&e_diff, &sum);

        x2 = x2_new;
        x3 = x3_new;
        z2 = z2_new;
        z3 = z3_new;
        pos -= 1;
    }
    fe_cond_swap(&mut x2, &mut x3, swap);
    fe_cond_swap(&mut z2, &mut z3, swap);

    // Return x_2 * (z_2^(p - 2)).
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
    base[0] = 5;
    scalarmult(dst, scalar, &base);
    return;
}
