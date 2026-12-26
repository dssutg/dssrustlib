//! Arithmetic in the field Z/(2^448 - 2^224 - 1) using unsaturated 56-bit limbs.
//! All field operations are branchless with respect to secret values.
#![allow(dead_code)]

/// A fully carried field element (eight 56-bit limbs, little-endian).
pub type Tight_Field_Element = [u64; 8];

/// A relaxed field element that may be unreduced but is bounded.
pub type Loose_Field_Element = [u64; 8];

/// The additive zero element.
pub const FE_ZERO: Tight_Field_Element = [0, 0, 0, 0, 0, 0, 0, 0];

/// The multiplicative identity element.
pub const FE_ONE: Tight_Field_Element = [1, 0, 0, 0, 0, 0, 0, 0];

const MASK56: u64 = 0xffffffffffffff;
const MASK56_U128: u128 = 0xffffffffffffff;

/// p = 2^448 - 2^224 - 1 in 56-bit limbs.
const P_LIMBS: [u64; 8] = [
    0xffffffffffffff,
    0xffffffffffffff,
    0xffffffffffffff,
    0xffffffffffffff,
    0xfffffffffffffe,
    0xffffffffffffff,
    0xffffffffffffff,
    0xffffffffffffff,
];

/// Reinterpret a tight element as a loose one.
pub fn fe_relax_cast(arg1: &Tight_Field_Element) -> Loose_Field_Element {
    return *arg1;
}

/// Reinterpret a loose element as a tight one.
pub fn fe_tighten_cast(arg1: &Loose_Field_Element) -> Tight_Field_Element {
    return *arg1;
}

/// Clear a field element to all zeroes.
pub fn fe_clear(arg1: &mut Tight_Field_Element) {
    *arg1 = FE_ZERO;
    return;
}

/// Clear a loose field element to all zeroes.
pub fn fe_clear_loose(arg1: &mut Loose_Field_Element) {
    *arg1 = FE_ZERO;
    return;
}

fn select_u64(a: u64, b: u64, ctrl: u64) -> u64 {
    let mask: u64 = 0u64.wrapping_sub(ctrl & 1);
    return (mask & b) | ((!mask) & a);
}

fn sub_p(a: &Tight_Field_Element) -> Tight_Field_Element {
    let mut d: [u64; 8] = [0u64; 8];
    let mut borrow: u64 = 0;
    let mut i: usize = 0;
    while i < 8 {
        let lhs: u128 = (a[i] as u128) + (1u128 << 56) - (P_LIMBS[i] as u128) - (borrow as u128);
        d[i] = (lhs & MASK56_U128) as u64;
        borrow = 1 - (((lhs >> 56) as u64) & 1);
        i += 1;
    }
    let mut out: [u64; 8] = [0u64; 8];
    i = 0;
    while i < 8 {
        out[i] = select_u64(d[i], a[i], borrow);
        i += 1;
    }
    return out;
}

/// Carry a polynomial-basis accumulator modulo p, then canonicalise.
fn normalize(acc: &[u128; 8]) -> Tight_Field_Element {
    let mut x: [u128; 8] = *acc;
    let mut round: usize = 0;
    while round < 10 {
        let mut i: usize = 0;
        while i < 7 {
            let carry: u128 = x[i] >> 56;
            x[i] &= MASK56_U128;
            x[i + 1] += carry;
            i += 1;
        }
        let carry: u128 = x[7] >> 56;
        x[7] &= MASK56_U128;
        // x^8 = x^4 + 1 modulo p.
        x[4] += carry;
        x[0] += carry;
        round += 1;
    }
    let mut limbs: [u64; 8] = [0u64; 8];
    let mut i: usize = 0;
    while i < 8 {
        limbs[i] = (x[i] & MASK56_U128) as u64;
        i += 1;
    }
    return sub_p(&limbs);
}

/// Decode a 56-byte little-endian value modulo p.
pub fn fe_from_bytes(arg1: &[u8; 56]) -> Tight_Field_Element {
    let mut limbs: [u64; 8] = [0u64; 8];
    let mut bit_pos: usize = 0;
    let mut i: usize = 0;
    while i < 8 {
        let mut val: u64 = 0;
        let mut k: usize = 0;
        while k < 56 {
            let byte_index: usize = (bit_pos + k) / 8;
            let bit_index: u32 = ((bit_pos + k) % 8) as u32;
            let bit: u64 = ((arg1[byte_index] >> bit_index) & 1) as u64;
            val |= bit << k;
            k += 1;
        }
        limbs[i] = val;
        bit_pos += 56;
        i += 1;
    }
    return sub_p(&limbs);
}

/// Encode a field element canonically as 56 little-endian bytes.
pub fn fe_to_bytes(arg1: &Tight_Field_Element) -> [u8; 56] {
    let canonical: [u64; 8] = sub_p(arg1);
    let mut out: [u8; 56] = [0u8; 56];
    let mut bit_pos: usize = 0;
    let mut i: usize = 0;
    while i < 8 {
        let mut k: usize = 0;
        while k < 56 {
            let bit: u8 = ((canonical[i] >> k) & 1) as u8;
            let byte_index: usize = bit_pos / 8;
            let bit_index: u32 = (bit_pos % 8) as u32;
            out[byte_index] |= bit << bit_index;
            bit_pos += 1;
            k += 1;
        }
        i += 1;
    }
    return out;
}

/// Set `out` to zero.
pub fn fe_zero(out1: &mut Tight_Field_Element) {
    *out1 = FE_ZERO;
    return;
}

/// Set `out` to one.
pub fn fe_one(out1: &mut Tight_Field_Element) {
    *out1 = FE_ONE;
    return;
}

/// Copy a field element.
pub fn fe_set(out1: &mut Tight_Field_Element, arg1: &Tight_Field_Element) {
    *out1 = *arg1;
    return;
}

/// Conditional swap: if ctrl is 1, swap a and b; otherwise do nothing.
pub fn fe_cond_swap(out1: &mut Tight_Field_Element, out2: &mut Tight_Field_Element, arg1: i32) {
    let mask: u64 = (arg1 as i64 as u64).wrapping_mul(0xffffffffffffffffu64);
    let mut i: usize = 0;
    while i < 8 {
        let x: u64 = (out1[i] ^ out2[i]) & mask;
        let a: u64 = out1[i] ^ x;
        let b: u64 = out2[i] ^ x;
        out1[i] = a;
        out2[i] = b;
        i += 1;
    }
    return;
}

/// Loose addition of two tight elements.
pub fn fe_add(arg1: &Tight_Field_Element, arg2: &Tight_Field_Element) -> Loose_Field_Element {
    let mut out: [u64; 8] = [0u64; 8];
    let mut i: usize = 0;
    while i < 8 {
        out[i] = arg1[i] + arg2[i];
        i += 1;
    }
    return out;
}

/// Loose subtraction of two tight elements (adds 2p so limbs stay positive).
pub fn fe_sub(arg1: &Tight_Field_Element, arg2: &Tight_Field_Element) -> Loose_Field_Element {
    let mut out: [u64; 8] = [0u64; 8];
    let mut i: usize = 0;
    while i < 8 {
        let two_p: u64 = if i == 4 {
            0x1fffffffffffffc
        } else {
            0x1fffffffffffffe
        };
        out[i] = two_p + arg1[i] - arg2[i];
        i += 1;
    }
    return out;
}

/// Loose negation of a tight element.
pub fn fe_opp(arg1: &Tight_Field_Element) -> Loose_Field_Element {
    let mut out: [u64; 8] = [0u64; 8];
    let mut i: usize = 0;
    while i < 8 {
        let two_p: u64 = if i == 4 {
            0x1fffffffffffffc
        } else {
            0x1fffffffffffffe
        };
        out[i] = two_p - arg1[i];
        i += 1;
    }
    return out;
}

/// Multiply two loose elements modulo p and canonically reduce.
pub fn fe_carry_mul(arg1: &Loose_Field_Element, arg2: &Loose_Field_Element) -> Tight_Field_Element {
    let mut raw: [u128; 15] = [0u128; 15];
    let mut i: usize = 0;
    while i < 8 {
        let mut j: usize = 0;
        while j < 8 {
            raw[i + j] += (arg1[i] as u128) * (arg2[j] as u128);
            j += 1;
        }
        i += 1;
    }
    // Reduce high degrees using x^8 = x^4 + 1.
    let mut d: usize = 14;
    while d >= 8 {
        let term: u128 = raw[d];
        raw[d] = 0;
        raw[d - 4] += term;
        raw[d - 8] += term;
        if d == 8 {
            break;
        }
        d -= 1;
    }
    let mut acc: [u128; 8] = [0u128; 8];
    i = 0;
    while i < 8 {
        acc[i] = raw[i];
        i += 1;
    }
    return normalize(&acc);
}

/// Square a loose element modulo p.
pub fn fe_carry_square(arg1: &Loose_Field_Element) -> Tight_Field_Element {
    return fe_carry_mul(arg1, arg1);
}

/// Multiply a loose element by a small scalar modulo p.
pub fn fe_carry_mul_small(arg1: &Loose_Field_Element, arg2: u64) -> Tight_Field_Element {
    let mut acc: [u128; 8] = [0u128; 8];
    let mut i: usize = 0;
    while i < 8 {
        acc[i] = (arg1[i] as u128) * (arg2 as u128);
        i += 1;
    }
    return normalize(&acc);
}

/// Compute arg1^(2^k) by repeated squaring.
pub fn fe_carry_pow2k(arg1: &Loose_Field_Element, arg2: u32) -> Tight_Field_Element {
    if arg2 == 0 {
        return FE_ONE;
    }
    let mut out: Tight_Field_Element = fe_carry_square(arg1);
    let mut i: u32 = 1;
    while i < arg2 {
        out = fe_carry_square(&out);
        i += 1;
    }
    return out;
}

///
pub fn fe_carry_inv(arg1: &Loose_Field_Element) -> Tight_Field_Element {
    let mut t0: Tight_Field_Element = fe_carry_square(arg1); // x^2
    t0 = fe_carry_mul(arg1, &t0); // x^3
    t0 = fe_carry_square(&t0); // x^6
    t0 = fe_carry_mul(arg1, &t0); // x^7
    let mut t1: Tight_Field_Element = fe_carry_pow2k(&t0, 3); // x^38
    t0 = fe_carry_mul(&t0, &t1); // x^3f
    t1 = fe_carry_pow2k(&t0, 6); // x^fc0
    t1 = fe_carry_mul(&t0, &t1); // x^fff
    let mut t2: Tight_Field_Element = fe_carry_pow2k(&t1, 12); // x^fff000
    t1 = fe_carry_mul(&t1, &t2); // x^ffffff
    t2 = fe_carry_pow2k(&t1, 6); // x^3fffffc0
    t0 = fe_carry_mul(&t0, &t2); // x^3fffffff
    t2 = fe_carry_pow2k(&t2, 18); // x^ffffff000000
    t1 = fe_carry_mul(&t1, &t2); // x^ffffffffffff
    t2 = fe_carry_pow2k(&t1, 48);
    t1 = fe_carry_mul(&t1, &t2);
    t2 = fe_carry_pow2k(&t1, 96);
    t1 = fe_carry_mul(&t1, &t2);
    t1 = fe_carry_pow2k(&t1, 30);
    t0 = fe_carry_mul(&t0, &t1);
    t1 = fe_carry_square(&t0);
    t1 = fe_carry_mul(arg1, &t1);
    t1 = fe_carry_pow2k(&t1, 223);
    t0 = fe_carry_mul(&t0, &t1);
    t0 = fe_carry_pow2k(&t0, 2);
    let out: Tight_Field_Element = fe_carry_mul(arg1, &t0);
    return out;
}
