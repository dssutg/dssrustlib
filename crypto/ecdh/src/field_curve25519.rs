//! Arithmetic in the field Z/(2^255 - 19) using unsaturated 51-bit limbs.
//! The `Tight_Field_Element` and `Loose_Field_Element` distinction is kept: loose elements may hold unreduced sums or differences, while tight elements are fully carried and canonically reduced after every operation. All operations that touch secret data are branchless and use masked conditional selection.
#![allow(dead_code)]

/// A fully carried field element (five 51-bit limbs, little-endian).
pub type Tight_Field_Element = [u64; 5];

/// A relaxed field element that may be unreduced but is bounded.
pub type Loose_Field_Element = [u64; 5];

/// The additive zero element.
pub const FE_ZERO: Tight_Field_Element = [0, 0, 0, 0, 0];

/// The multiplicative identity element.
pub const FE_ONE: Tight_Field_Element = [1, 0, 0, 0, 0];

/// sqrt(-1) modulo p.
pub const FE_SQRT_M1: Tight_Field_Element = [
    1718705420411056,
    234908883556509,
    2233514472574048,
    2117202627021982,
    765476049583133,
];

const MASK51: u64 = 0x7ffffffffffff;
const MASK51_U128: u128 = 0x7ffffffffffff;

/// p = 2^255 - 19 in 51-bit limbs.
const P_LIMBS: [u64; 5] = [
    0x7ffffffffffed,
    0x7ffffffffffff,
    0x7ffffffffffff,
    0x7ffffffffffff,
    0x7ffffffffffff,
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

/// Return 1 when a equals b, 0 otherwise, in constant time.
fn subtle_eq_byte(a: u8, b: u8) -> u8 {
    let v: u32 = (a ^ b) as u32;
    return ((v.wrapping_sub(1)) >> 31) as u8;
}

/// Compare two equal-length byte slices in constant time.
pub fn compare_constant_time(a: &[u8], b: &[u8]) -> i32 {
    if a.len() != b.len() {
        return 0;
    }
    let mut v: u8 = 0;
    let mut i: usize = 0;
    while i < a.len() {
        v |= a[i] ^ b[i];
        i += 1;
    }
    return subtle_eq_byte(0, v) as i32;
}

///
fn select_u64(a: u64, b: u64, ctrl: u64) -> u64 {
    let mask: u64 = 0u64.wrapping_sub(ctrl & 1);
    return (mask & b) | ((!mask) & a);
}

/// Subtract p from a 255-bit value when it is at least p, in constant time.
fn sub_p(a: &Tight_Field_Element) -> Tight_Field_Element {
    let mut d: [u64; 5] = [0u64; 5];
    let mut borrow: u64 = 0;
    let mut i: usize = 0;
    while i < 5 {
        let lhs: u128 = (a[i] as u128) + (1u128 << 51) - (P_LIMBS[i] as u128) - (borrow as u128);
        d[i] = (lhs & MASK51_U128) as u64;
        borrow = 1 - (((lhs >> 51) as u64) & 1);
        i += 1;
    }
    let mut out: [u64; 5] = [0u64; 5];
    i = 0;
    while i < 5 {
        // borrow == 0 means a >= p, so select the difference; otherwise keep a.
        out[i] = select_u64(d[i], a[i], borrow);
        i += 1;
    }
    return out;
}

/// Carry and canonically reduce a 5-limb accumulator modulo p.
fn normalize(acc: &[u128; 5]) -> Tight_Field_Element {
    let mut x: [u128; 5] = *acc;
    let mut round: usize = 0;
    while round < 8 {
        let mut i: usize = 0;
        while i < 4 {
            let carry: u128 = x[i] >> 51;
            x[i] &= MASK51_U128;
            x[i + 1] += carry;
            i += 1;
        }
        let carry: u128 = x[4] >> 51;
        x[4] &= MASK51_U128;
        x[0] += carry * 19;
        round += 1;
    }
    let mut limbs: [u64; 5] = [0u64; 5];
    let mut i: usize = 0;
    while i < 5 {
        limbs[i] = (x[i] & MASK51_U128) as u64;
        i += 1;
    }
    return sub_p(&limbs);
}

/// Decode a 32-byte little-endian value modulo p (the high bit is ignored).
pub fn fe_from_bytes(arg1: &[u8; 32]) -> Tight_Field_Element {
    let mut bytes: [u8; 32] = [0u8; 32];
    let mut i: usize = 0;
    while i < 32 {
        bytes[i] = arg1[i];
        i += 1;
    }
    bytes[31] &= 127;

    let mut limbs: [u64; 5] = [0u64; 5];
    let mut bit_pos: usize = 0;
    i = 0;
    while i < 5 {
        let mut val: u64 = 0;
        let mut k: usize = 0;
        while k < 51 {
            let byte_index: usize = (bit_pos + k) / 8;
            let bit_index: u32 = ((bit_pos + k) % 8) as u32;
            let bit: u64 = ((bytes[byte_index] >> bit_index) & 1) as u64;
            val |= bit << k;
            k += 1;
        }
        limbs[i] = val;
        bit_pos += 51;
        i += 1;
    }
    return sub_p(&limbs);
}

/// Encode a field element canonically as 32 little-endian bytes.
pub fn fe_to_bytes(arg1: &Tight_Field_Element) -> [u8; 32] {
    let canonical: [u64; 5] = sub_p(arg1);
    let mut out: [u8; 32] = [0u8; 32];
    let mut bit_pos: usize = 0;
    let mut i: usize = 0;
    while i < 5 {
        let mut k: usize = 0;
        while k < 51 {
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

/// Return 1 when the canonical encoding is odd (negative), 0 otherwise.
pub fn fe_is_negative(arg1: &Tight_Field_Element) -> i32 {
    let tmp: [u8; 32] = fe_to_bytes(arg1);
    return (tmp[0] & 1) as i32;
}

/// Return 1 when two field elements are equal, 0 otherwise, in constant time.
pub fn fe_equal(arg1: &Tight_Field_Element, arg2: &Tight_Field_Element) -> i32 {
    let b1: [u8; 32] = fe_to_bytes(arg1);
    let b2: [u8; 32] = fe_to_bytes(arg2);
    return compare_constant_time(&b1, &b2);
}

/// Return 1 when a field element equals a 32-byte encoding, in constant time.
pub fn fe_equal_bytes(arg1: &Tight_Field_Element, arg2: &[u8; 32]) -> i32 {
    let tmp: [u8; 32] = fe_to_bytes(arg1);
    return compare_constant_time(&tmp, arg2);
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
    while i < 5 {
        let x: u64 = (out1[i] ^ out2[i]) & mask;
        let a: u64 = out1[i] ^ x;
        let b: u64 = out2[i] ^ x;
        out1[i] = a;
        out2[i] = b;
        i += 1;
    }
    return;
}

/// Constant-time select: return `arg1` when ctrl is 0 and `arg2` when ctrl is 1.
pub fn fe_cond_select(
    arg1: &Tight_Field_Element,
    arg2: &Tight_Field_Element,
    arg3: i32,
) -> Tight_Field_Element {
    let mask: u64 = (arg3 as i64 as u64).wrapping_mul(0xffffffffffffffffu64);
    let mut out: [u64; 5] = [0u64; 5];
    let mut i: usize = 0;
    while i < 5 {
        out[i] = ((mask & arg2[i]) | ((!mask) & arg1[i])) & MASK51;
        i += 1;
    }
    return out;
}

/// Conditional assignment: copy `arg1` into `out1` when ctrl is 1.
pub fn fe_cond_assign(out1: &mut Tight_Field_Element, arg1: &Tight_Field_Element, arg2: i32) {
    let selected: Tight_Field_Element = fe_cond_select(out1, arg1, arg2);
    *out1 = selected;
    return;
}

/// Return `arg1` negated when ctrl is 1, otherwise `arg1`.
pub fn fe_cond_negate(arg1: &Tight_Field_Element, ctrl: i32) -> Tight_Field_Element {
    let tmp: Tight_Field_Element = fe_carry_opp(arg1);
    return fe_cond_select(arg1, &tmp, ctrl);
}

/// Return the absolute (non-negative) value of a field element.
pub fn fe_carry_abs(arg1: &Tight_Field_Element) -> Tight_Field_Element {
    return fe_cond_negate(arg1, fe_is_negative(arg1));
}

/// Loose addition of two tight elements.
pub fn fe_add(arg1: &Tight_Field_Element, arg2: &Tight_Field_Element) -> Loose_Field_Element {
    let mut out: [u64; 5] = [0u64; 5];
    let mut i: usize = 0;
    while i < 5 {
        out[i] = arg1[i] + arg2[i];
        i += 1;
    }
    return out;
}

/// Loose subtraction of two tight elements (adds 2p so limbs stay positive).
pub fn fe_sub(arg1: &Tight_Field_Element, arg2: &Tight_Field_Element) -> Loose_Field_Element {
    let mut out: [u64; 5] = [0u64; 5];
    out[0] = 0xfffffffffffda + arg1[0] - arg2[0];
    let mut i: usize = 1;
    while i < 5 {
        out[i] = 0xffffffffffffe + arg1[i] - arg2[i];
        i += 1;
    }
    return out;
}

/// Loose negation of a tight element.
pub fn fe_opp(arg1: &Tight_Field_Element) -> Loose_Field_Element {
    let mut out: [u64; 5] = [0u64; 5];
    out[0] = 0xfffffffffffda - arg1[0];
    let mut i: usize = 1;
    while i < 5 {
        out[i] = 0xffffffffffffe - arg1[i];
        i += 1;
    }
    return out;
}

/// Carry a loose element into canonical tight form.
pub fn fe_carry(arg1: &Loose_Field_Element) -> Tight_Field_Element {
    let mut acc: [u128; 5] = [0u128; 5];
    let mut i: usize = 0;
    while i < 5 {
        acc[i] = arg1[i] as u128;
        i += 1;
    }
    return normalize(&acc);
}

/// Add two tight elements and carry the result.
pub fn fe_carry_add(arg1: &Tight_Field_Element, arg2: &Tight_Field_Element) -> Tight_Field_Element {
    let loose: Loose_Field_Element = fe_add(arg1, arg2);
    return fe_carry(&loose);
}

/// Subtract two tight elements and carry the result.
pub fn fe_carry_sub(arg1: &Tight_Field_Element, arg2: &Tight_Field_Element) -> Tight_Field_Element {
    let loose: Loose_Field_Element = fe_sub(arg1, arg2);
    return fe_carry(&loose);
}

/// Negate a tight element and carry the result.
pub fn fe_carry_opp(arg1: &Tight_Field_Element) -> Tight_Field_Element {
    let loose: Loose_Field_Element = fe_opp(arg1);
    return fe_carry(&loose);
}

/// Multiply two loose elements modulo p and canonically reduce.
pub fn fe_carry_mul(arg1: &Loose_Field_Element, arg2: &Loose_Field_Element) -> Tight_Field_Element {
    let mut acc: [u128; 5] = [0u128; 5];
    let mut i: usize = 0;
    while i < 5 {
        let mut j: usize = 0;
        while j < 5 {
            let term: u128 = (arg1[i] as u128) * (arg2[j] as u128);
            let mut k: usize = i + j;
            if k >= 5 {
                k -= 5;
                acc[k] += term * 19;
            } else {
                acc[k] += term;
            }
            j += 1;
        }
        i += 1;
    }
    return normalize(&acc);
}

/// Square a loose element modulo p.
pub fn fe_carry_square(arg1: &Loose_Field_Element) -> Tight_Field_Element {
    return fe_carry_mul(arg1, arg1);
}

/// Multiply a loose element by the a24 constant 121666.
pub fn fe_carry_scmul_121666(arg1: &Loose_Field_Element) -> Tight_Field_Element {
    let mut acc: [u128; 5] = [0u128; 5];
    let mut i: usize = 0;
    while i < 5 {
        acc[i] = (arg1[i] as u128) * 121666u128;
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

/// SQRT_RATIO_M1(u, v) from RFC 9496: returns (r, was_square).
/// The returned root is non-negative.
pub fn fe_carry_sqrt_ratio_m1(
    arg1: &Loose_Field_Element,
    arg2: &Loose_Field_Element,
) -> (Tight_Field_Element, i32) {
    let w: Tight_Field_Element = fe_carry_mul(arg1, arg2); // u * v

    let mut tmp1: Tight_Field_Element = fe_carry_pow2k(&w, 1);
    let mut tmp2: Tight_Field_Element = fe_carry_pow2k(&tmp1, 2);
    tmp2 = fe_carry_mul(&w, &tmp2);
    tmp1 = fe_carry_mul(&tmp1, &tmp2);
    tmp1 = fe_carry_pow2k(&tmp1, 1);
    tmp1 = fe_carry_mul(&tmp2, &tmp1);
    tmp2 = fe_carry_pow2k(&tmp1, 5);
    tmp1 = fe_carry_mul(&tmp2, &tmp1);
    tmp2 = fe_carry_pow2k(&tmp1, 10);
    tmp2 = fe_carry_mul(&tmp2, &tmp1);
    let mut tmp3: Tight_Field_Element = fe_carry_pow2k(&tmp2, 20);
    tmp2 = fe_carry_mul(&tmp3, &tmp2);
    tmp2 = fe_carry_pow2k(&tmp2, 10);
    tmp1 = fe_carry_mul(&tmp2, &tmp1);
    tmp2 = fe_carry_pow2k(&tmp1, 50);
    tmp2 = fe_carry_mul(&tmp2, &tmp1);
    tmp3 = fe_carry_pow2k(&tmp2, 100);
    tmp2 = fe_carry_mul(&tmp3, &tmp2);
    tmp2 = fe_carry_pow2k(&tmp2, 50);
    tmp1 = fe_carry_mul(&tmp2, &tmp1);
    tmp1 = fe_carry_pow2k(&tmp1, 2);
    tmp1 = fe_carry_mul(&tmp1, &w); // w^((p-5)/8)
    tmp1 = fe_carry_mul(&tmp1, arg1); // u * w^((p-5)/8)

    let r: Tight_Field_Element = tmp1;
    let check0: Tight_Field_Element = fe_carry_square(&r);
    let check: Tight_Field_Element = fe_carry_mul(&check0, arg2);
    let b: [u8; 32] = fe_to_bytes(&check);

    let u_c: Tight_Field_Element = fe_carry(arg1);
    let neg_u: Tight_Field_Element = fe_carry_opp(&u_c);
    let neg_u_i: Tight_Field_Element = fe_carry_mul(&neg_u, &FE_SQRT_M1);

    let correct_sign_sqrt: i32 = fe_equal_bytes(&u_c, &b);
    let flipped_sign_sqrt: i32 = fe_equal_bytes(&neg_u, &b);
    let flipped_sign_sqrt_i: i32 = fe_equal_bytes(&neg_u_i, &b);

    let r_prime: Tight_Field_Element = fe_carry_mul(&r, &FE_SQRT_M1);
    let r_selected: Tight_Field_Element =
        fe_cond_select(&r, &r_prime, flipped_sign_sqrt | flipped_sign_sqrt_i);

    let out1: Tight_Field_Element = fe_carry_abs(&r_selected);
    return (out1, correct_sign_sqrt | flipped_sign_sqrt);
}

/// Multiplicative inverse modulo p, computed via the square-root chain.
pub fn fe_carry_inv(arg1: &Loose_Field_Element) -> Tight_Field_Element {
    let a2: Tight_Field_Element = fe_carry_square(arg1);
    let sqrt_result = fe_carry_sqrt_ratio_m1(&FE_ONE, &a2);
    let inv_root: Tight_Field_Element = sqrt_result.0;
    let inv_root_sq: Tight_Field_Element = fe_carry_square(&inv_root);
    return fe_carry_mul(&inv_root_sq, arg1);
}

/// Clear a loose element to zero.
pub fn fe_clear_loose(arg1: &mut Loose_Field_Element) {
    *arg1 = FE_ZERO;
    return;
}
