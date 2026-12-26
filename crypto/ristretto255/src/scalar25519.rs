//! Arithmetic in the scalar field Z/(2^252 + 27742317777372353535851937790883648493) using a four-limb Montgomery representation.
//! Wide 512-bit reduction is done with a fixed 512-step shift/subtract loop, so it is branchless with respect to the input value.
//! Both produce identical residues and constant-time control flow.
#![allow(dead_code)]

/// A scalar in Montgomery-domain representation (four 64-bit limbs, LE).
pub type Montgomery_Domain_Field_Element = [u64; 4];

/// A scalar in ordinary (non-Montgomery) representation.
pub type Non_Montgomery_Domain_Field_Element = [u64; 4];

/// The scalar field order L, least-significant limb first.
pub const ELL: [u64; 4] = [
    0x5812631a5cf5d3ed,
    0x14def9dea2f79cd6,
    0x0000000000000000,
    0x1000000000000000,
];

const L_LIMBS: [u64; 4] = ELL;
const N0INV: u64 = 0xd2b51da312547e1b;
const R_MOD_L: [u64; 4] = [
    0xd6ec31748d98951d,
    0xc6ef5bf4737dcf70,
    0xfffffffffffffffe,
    0x0fffffffffffffff,
];
const R2_MOD_L: [u64; 4] = [
    0xa40611e3449c0f01,
    0xd00e1ba768859347,
    0xceec73d217f5be65,
    0x0399411b7c309a3d,
];

const ONE_NONMONT: [u64; 4] = [1, 0, 0, 0];

fn sub_limbs4(a: &[u64; 4], b: &[u64; 4]) -> ([u64; 4], u64) {
    let mut out: [u64; 4] = [0u64; 4];
    let mut borrow: u64 = 0;
    let mut i: usize = 0;
    while i < 4 {
        let lhs: u128 = (a[i] as u128) + (1u128 << 64) - (b[i] as u128) - (borrow as u128);
        out[i] = lhs as u64;
        borrow = 1 - (((lhs >> 64) as u64) & 1);
        i += 1;
    }
    return (out, borrow);
}

fn add_limbs4(a: &[u64; 4], b: &[u64; 4]) -> ([u64; 4], u64) {
    let mut out: [u64; 4] = [0u64; 4];
    let mut carry: u64 = 0;
    let mut i: usize = 0;
    while i < 4 {
        let sum: u128 = (a[i] as u128) + (b[i] as u128) + (carry as u128);
        out[i] = sum as u64;
        carry = (sum >> 64) as u64;
        i += 1;
    }
    return (out, carry);
}

fn select_limbs4(a: &[u64; 4], b: &[u64; 4], ctrl: u64) -> [u64; 4] {
    let mask: u64 = 0u64.wrapping_sub(ctrl & 1);
    let mut out: [u64; 4] = [0u64; 4];
    let mut i: usize = 0;
    while i < 4 {
        out[i] = (mask & b[i]) | ((!mask) & a[i]);
        i += 1;
    }
    return out;
}

fn reduce_once_l(a: &[u64; 4]) -> [u64; 4] {
    let pair = sub_limbs4(a, &L_LIMBS);
    let diff: [u64; 4] = pair.0;
    let borrow: u64 = pair.1;
    // borrow == 0 means a >= L: select diff; otherwise keep a.
    return select_limbs4(&diff, a, borrow);
}

fn mont_mul(a: &[u64; 4], b: &[u64; 4]) -> [u64; 4] {
    let mut t: [u64; 8] = [0u64; 8];

    // Schoolbook product a * b.
    let mut i: usize = 0;
    while i < 4 {
        let ai: u128 = a[i] as u128;
        let mut carry: u128 = 0;
        let mut j: usize = 0;
        while j < 4 {
            let s: u128 = (t[i + j] as u128) + ai * (b[j] as u128) + carry;
            t[i + j] = s as u64;
            carry = s >> 64;
            j += 1;
        }
        let mut k: usize = i + 4;
        while k < 8 {
            let s: u128 = (t[k] as u128) + carry;
            t[k] = s as u64;
            carry = s >> 64;
            k += 1;
        }
        i += 1;
    }

    // Montgomery REDC: T * R^-1 mod L, R = 2^256.
    i = 0;
    while i < 4 {
        let q: u64 = t[i].wrapping_mul(N0INV);
        let mut carry: u128 = 0;
        let mut j: usize = 0;
        while j < 4 {
            let idx: usize = i + j;
            let s: u128 = (t[idx] as u128) + (q as u128) * (L_LIMBS[j] as u128) + carry;
            t[idx] = s as u64;
            carry = s >> 64;
            j += 1;
        }
        let mut k: usize = i + 4;
        while k < 8 {
            let s: u128 = (t[k] as u128) + carry;
            t[k] = s as u64;
            carry = s >> 64;
            k += 1;
        }
        i += 1;
    }

    let mut res: [u64; 4] = [t[4], t[5], t[6], t[7]];
    res = reduce_once_l(&res);
    return res;
}

fn reduce_wide_le(bytes: &[u64; 8]) -> [u64; 4] {
    let mut rem: [u64; 4] = [0u64; 4];
    let mut bit: i32 = 511;
    while bit >= 0 {
        let word_index: usize = (bit / 64) as usize;
        let word_bit: u32 = (bit % 64) as u32;
        let next_bit: u64 = (bytes[word_index] >> word_bit) & 1;
        let mut carry: u64 = next_bit;
        let mut i: usize = 0;
        while i < 4 {
            let next_carry: u64 = rem[i] >> 63;
            rem[i] = (rem[i] << 1) | carry;
            carry = next_carry;
            i += 1;
        }
        rem = reduce_once_l(&rem);
        bit -= 1;
    }
    return rem;
}

fn bytes32_to_limbs_le(b: &[u8; 32]) -> [u64; 4] {
    let mut out: [u64; 4] = [0u64; 4];
    let mut i: usize = 0;
    while i < 4 {
        let mut v: u64 = 0;
        let mut j: usize = 0;
        while j < 8 {
            v |= (b[i * 8 + j] as u64) << (j * 8);
            j += 1;
        }
        out[i] = v;
        i += 1;
    }
    return out;
}

fn limbs_to_bytes32_le(a: &[u64; 4]) -> [u8; 32] {
    let mut out: [u8; 32] = [0u8; 32];
    let mut i: usize = 0;
    while i < 4 {
        let mut j: usize = 0;
        while j < 8 {
            out[i * 8 + j] = ((a[i] >> (j * 8)) & 0xff) as u8;
            j += 1;
        }
        i += 1;
    }
    return out;
}

fn bytes64_to_words_le(b: &[u8; 64]) -> [u64; 8] {
    let mut out: [u64; 8] = [0u64; 8];
    let mut i: usize = 0;
    while i < 8 {
        let mut v: u64 = 0;
        let mut j: usize = 0;
        while j < 8 {
            v |= (b[i * 8 + j] as u64) << (j * 8);
            j += 1;
        }
        out[i] = v;
        i += 1;
    }
    return out;
}

/// Clear a scalar to zero.
pub fn fe_clear(arg1: &mut Montgomery_Domain_Field_Element) {
    *arg1 = [0u64; 4];
    return;
}

/// Decode a 32-byte little-endian scalar, rejecting values >= L unless `unsafe_assume_canonical` is true. Returns true on success.
pub fn fe_from_bytes(
    out1: &mut Montgomery_Domain_Field_Element,
    arg1: &[u8; 32],
    unsafe_assume_canonical: bool,
) -> bool {
    let tmp: [u64; 4] = bytes32_to_limbs_le(arg1);
    if !unsafe_assume_canonical {
        let pair = sub_limbs4(&tmp, &L_LIMBS);
        let borrow: u64 = pair.1;
        // borrow == 1 means tmp < L.
        if borrow == 0 {
            return false;
        }
    }
    *out1 = fe_to_montgomery(&tmp);
    return true;
}

/// Decode and clamp a scalar as specified by RFC 8032, then reduce mod L.
pub fn fe_from_bytes_rfc8032(out1: &mut Montgomery_Domain_Field_Element, arg1: &[u8; 32]) {
    let mut tmp: [u8; 64] = [0u8; 64];
    let mut i: usize = 0;
    while i < 32 {
        tmp[i] = arg1[i];
        i += 1;
    }
    tmp[0] &= 248;
    tmp[31] &= 127;
    tmp[31] |= 64; // Sets the 254th bit, so the encoding is non-canonical.
    fe_from_bytes_wide(out1, &tmp);
    return;
}

/// Decode a 64-byte little-endian scalar and reduce it modulo L.
pub fn fe_from_bytes_wide(out1: &mut Montgomery_Domain_Field_Element, arg1: &[u8; 64]) {
    let words: [u64; 8] = bytes64_to_words_le(arg1);
    let reduced: [u64; 4] = reduce_wide_le(&words);
    *out1 = fe_to_montgomery(&reduced);
    return;
}

/// Encode a scalar canonically as 32 little-endian bytes.
pub fn fe_to_bytes(arg1: &Montgomery_Domain_Field_Element) -> [u8; 32] {
    let tmp: [u64; 4] = fe_from_montgomery(arg1);
    return limbs_to_bytes32_le(&tmp);
}

/// Return 1 when two scalars are equal, 0 otherwise, in constant time.
pub fn fe_equal(
    arg1: &Montgomery_Domain_Field_Element,
    arg2: &Montgomery_Domain_Field_Element,
) -> i32 {
    let diff: [u64; 4] = fe_sub(arg1, arg2);
    let nz: u64 = fe_non_zero(&diff);
    let q: u64 = nz;
    let eq: u64 = (((q | q.wrapping_neg()) >> 63) ^ 1) & 1;
    return eq as i32;
}

/// Set a Montgomery scalar to zero.
pub fn fe_zero(out1: &mut Montgomery_Domain_Field_Element) {
    *out1 = [0u64; 4];
    return;
}

/// Set a Montgomery scalar to the multiplicative identity (R mod L).
pub fn fe_one(out1: &mut Montgomery_Domain_Field_Element) {
    *out1 = R_MOD_L;
    return;
}

/// Copy a Montgomery scalar.
pub fn fe_set(out1: &mut Montgomery_Domain_Field_Element, arg1: &Montgomery_Domain_Field_Element) {
    *out1 = *arg1;
    return;
}

/// Return 0 when the scalar is zero and a nonzero value otherwise.
pub fn fe_non_zero(arg1: &Montgomery_Domain_Field_Element) -> u64 {
    return arg1[0] | (arg1[1] | (arg1[2] | arg1[3]));
}

/// Constant-time conditional assignment: copy `arg1` when ctrl is 1.
pub fn fe_cond_assign(
    out1: &mut Montgomery_Domain_Field_Element,
    arg1: &Montgomery_Domain_Field_Element,
    arg2: i32,
) {
    let selected: [u64; 4] = select_limbs4(out1, arg1, arg2 as u64);
    *out1 = selected;
    return;
}

/// Return 1 when the scalar is odd, 0 otherwise.
pub fn fe_is_odd(arg1: &Montgomery_Domain_Field_Element) -> i32 {
    let tmp: [u64; 4] = fe_from_montgomery(arg1);
    return (tmp[0] & 1) as i32;
}

/// Multiply two Montgomery scalars.
pub fn fe_mul(
    arg1: &Montgomery_Domain_Field_Element,
    arg2: &Montgomery_Domain_Field_Element,
) -> Montgomery_Domain_Field_Element {
    return mont_mul(arg1, arg2);
}

/// Square a Montgomery scalar.
pub fn fe_square(arg1: &Montgomery_Domain_Field_Element) -> Montgomery_Domain_Field_Element {
    return mont_mul(arg1, arg1);
}

/// Add two Montgomery scalars modulo L.
pub fn fe_add(
    arg1: &Montgomery_Domain_Field_Element,
    arg2: &Montgomery_Domain_Field_Element,
) -> Montgomery_Domain_Field_Element {
    let pair = add_limbs4(arg1, arg2);
    let sum: [u64; 4] = pair.0;
    return reduce_once_l(&sum);
}

/// Subtract two Montgomery scalars modulo L.
pub fn fe_sub(
    arg1: &Montgomery_Domain_Field_Element,
    arg2: &Montgomery_Domain_Field_Element,
) -> Montgomery_Domain_Field_Element {
    let pair = sub_limbs4(arg1, arg2);
    let diff: [u64; 4] = pair.0;
    let borrow: u64 = pair.1;
    let added_pair = add_limbs4(&diff, &L_LIMBS);
    let added: [u64; 4] = added_pair.0;
    return select_limbs4(&diff, &added, borrow);
}

/// Negate a Montgomery scalar modulo L.
pub fn fe_opp(arg1: &Montgomery_Domain_Field_Element) -> Montgomery_Domain_Field_Element {
    let zero: [u64; 4] = [0u64; 4];
    return fe_sub(&zero, arg1);
}

/// Convert a Montgomery scalar to ordinary representation.
pub fn fe_from_montgomery(
    arg1: &Montgomery_Domain_Field_Element,
) -> Non_Montgomery_Domain_Field_Element {
    return mont_mul(arg1, &ONE_NONMONT);
}

/// Convert an ordinary scalar to Montgomery representation.
pub fn fe_to_montgomery(
    arg1: &Non_Montgomery_Domain_Field_Element,
) -> Montgomery_Domain_Field_Element {
    return mont_mul(arg1, &R2_MOD_L);
}
