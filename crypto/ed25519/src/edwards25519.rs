//! The edwards25519 composite-order group in extended homogeneous coordinates (X, Y, Z, T) with x = X/Z, y = Y/Z, x*y = T/Z.
//! The complete-addition/doubling formulas are from <https://www.hyperelliptic.org/EFD/g1p/auto-twisted-extended-1.html>.
//! Scalar arithmetic is provided by the crate's `scalar25519` module instead of the fiat-crypto backend.
#![allow(dead_code)]

use crate::field_curve25519::*;
use crate::scalar25519;

// d = -121665/121666 mod p
pub const FE_D: Tight_Field_Element = [
    929955233495203,
    466365720129213,
    1662059464998953,
    2033849074728123,
    1442794654840575,
];

// a = -1 mod p
pub const FE_A: Tight_Field_Element = [
    2251799813685228,
    2251799813685247,
    2251799813685247,
    2251799813685247,
    2251799813685247,
];

// 2*d mod p
pub const FE_D2: Tight_Field_Element = [
    1859910466990425,
    932731440258426,
    1072319116312658,
    1815898335770999,
    633789495995903,
];

/// The Ed25519 base point.
pub const GE_BASEPOINT: Group_Element = Group_Element {
    x: [
        1738742601995546,
        1146398526822698,
        2070867633025821,
        562264141797630,
        587772402128613,
    ],
    y: [
        1801439850948184,
        1351079888211148,
        450359962737049,
        900719925474099,
        1801439850948198,
    ],
    z: [1, 0, 0, 0, 0],
    t: [
        1841354044333475,
        16398895984059,
        755974180946558,
        900171276175154,
        1821297809914039,
    ],
};

/// The neutral element (0, 1, 1, 0).
pub const GE_IDENTITY: Group_Element = Group_Element {
    x: [0, 0, 0, 0, 0],
    y: [1, 0, 0, 0, 0],
    z: [1, 0, 0, 0, 0],
    t: [0, 0, 0, 0, 0],
};

/// An edwards25519 group element in extended homogeneous coordinates.
#[derive(Clone, Copy, Default)]
pub struct Group_Element {
    pub x: Tight_Field_Element,
    pub y: Tight_Field_Element,
    pub z: Tight_Field_Element,
    pub t: Tight_Field_Element,
}

/// Clear a group element to the zero-initialized state.
pub fn ge_clear(ge: &mut Group_Element) {
    *ge = Group_Element::default();
    return;
}

/// Copy a group element.
pub fn ge_set(ge: &mut Group_Element, a: &Group_Element) {
    *ge = *a;
    return;
}

fn copy_bytes32(b: &[u8]) -> [u8; 32] {
    assert!(b.len() == 32, "edwards25519: invalid group element size");
    let mut out: [u8; 32] = [0u8; 32];
    let mut i: usize = 0;
    while i < 32 {
        out[i] = b[i];
        i += 1;
    }
    return out;
}

/// Decode a 32-byte canonical encoding as a group element.
/// Rejects non-canonical encodings and points not on the curve. On failure `ge` is left unchanged.
pub fn ge_set_bytes(ge: &mut Group_Element, b: &[u8]) -> bool {
    let b_arr: [u8; 32] = copy_bytes32(b);

    let mut tmp: Group_Element = Group_Element::default();
    tmp.z = FE_ONE; // Z = 1

    // The encoding is the y-coordinate with x polarity in the MSB.
    tmp.y = fe_from_bytes(&b_arr); // ignores high bit

    // Recover candidate x via the curve equation: x^2 = (y^2 - 1) / (d * y^2 + 1) mod p
    let y2: Tight_Field_Element = fe_carry_square(&tmp.y);
    let num: Loose_Field_Element = fe_carry_sub(&y2, &FE_ONE);
    let den0: Tight_Field_Element = fe_carry_mul(&y2, &FE_D);
    let den: Tight_Field_Element = fe_carry_add(&den0, &FE_ONE);

    let sqrt_res = fe_carry_sqrt_ratio_m1(&num, &den);
    let mut x_candidate: Tight_Field_Element = sqrt_res.0;
    let is_square: i32 = sqrt_res.1;
    if is_square == 0 {
        return false;
    }

    // Pick the right x-coordinate.
    x_candidate = fe_cond_negate(&x_candidate, (b_arr[31] >> 7) as i32);
    tmp.x = x_candidate;

    // t = x * y
    tmp.t = fe_carry_mul(&tmp.x, &tmp.y);

    // Reject non-canonical encodings of ge.
    let mut buf: [u8; 32] = fe_to_bytes(&tmp.y);
    buf[31] |= (fe_is_negative(&tmp.x) as u8) << 7;
    let is_canonical: i32 = compare_constant_time(&b_arr, &buf);

    ge_cond_assign(ge, &tmp, is_canonical);
    return is_canonical == 1;
}

/// Encode a group element in canonical 32-byte form.
pub fn ge_bytes(ge: &Group_Element, dst: &mut [u8]) {
    assert!(dst.len() == 32, "edwards25519: invalid group element size");

    // Convert to affine (x, y).
    let z_inv: Tight_Field_Element = fe_carry_inv(&ge.z);
    let x: Tight_Field_Element = fe_carry_mul(&ge.x, &z_inv);
    let y: Tight_Field_Element = fe_carry_mul(&ge.y, &z_inv);

    let mut bytes: [u8; 32] = fe_to_bytes(&y);
    // Copy the least significant bit of x into the MSB of encoded y.
    bytes[31] |= ((x[0] & 1) as u8) << 7;

    let mut i: usize = 0;
    while i < 32 {
        dst[i] = bytes[i];
        i += 1;
    }
    return;
}

/// Set a group element to the neutral element.
pub fn ge_identity(ge: &mut Group_Element) {
    *ge = GE_IDENTITY;
    return;
}

/// Set a group element to the generator.
pub fn ge_generator(ge: &mut Group_Element) {
    *ge = GE_BASEPOINT;
    return;
}

/// Precomputed addend for the complete addition formula.
#[derive(Clone, Copy, Default)]
pub struct Addend_Group_Element {
    pub y2_minus_x2: Loose_Field_Element,  // t1
    pub y2_plus_x2: Loose_Field_Element,   // t3
    pub k_times_t2: Tight_Field_Element,   // t4
    pub two_times_z2: Loose_Field_Element, // t5
}

/// Precompute the addend-dependent terms for a group element.
pub fn ge_addend_set(ge_a: &mut Addend_Group_Element, ge: &Group_Element) {
    ge_a.y2_minus_x2 = fe_sub(&ge.y, &ge.x);
    ge_a.y2_plus_x2 = fe_add(&ge.y, &ge.x);
    ge_a.k_times_t2 = fe_carry_mul(&FE_D2, &ge.t);
    ge_a.two_times_z2 = fe_add(&ge.z, &ge.z);
    return;
}

fn ge_addend_conditional_assign(
    ge_a: &mut Addend_Group_Element,
    a: &Addend_Group_Element,
    ctrl: i32,
) {
    fe_cond_assign(&mut ge_a.y2_minus_x2, &a.y2_minus_x2, ctrl);
    fe_cond_assign(&mut ge_a.y2_plus_x2, &a.y2_plus_x2, ctrl);
    fe_cond_assign(&mut ge_a.k_times_t2, &a.k_times_t2, ctrl);
    fe_cond_assign(&mut ge_a.two_times_z2, &a.two_times_z2, ctrl);
    return;
}

/// Complete addition of a group element and a precomputed addend.
fn ge_add_addend(a: &Group_Element, b: &Addend_Group_Element) -> Group_Element {
    // https://www.hyperelliptic.org/EFD/g1p/auto-twisted-extended-1.html#addition-add-2008-hwcd-3 Assumptions: k = 2*d.
    let t0: Loose_Field_Element = fe_sub(&a.y, &a.x);
    let a_term: Tight_Field_Element = fe_carry_mul(&t0, &b.y2_minus_x2);
    let t2: Loose_Field_Element = fe_add(&a.y, &a.x);
    let b_term: Tight_Field_Element = fe_carry_mul(&t2, &b.y2_plus_x2);
    let c_term: Tight_Field_Element = fe_carry_mul(&a.t, &b.k_times_t2);
    let d_term: Tight_Field_Element = fe_carry_mul(&a.z, &b.two_times_z2);

    let e_term: Loose_Field_Element = fe_sub(&b_term, &a_term);
    let f_term: Loose_Field_Element = fe_sub(&d_term, &c_term);
    let g_term: Loose_Field_Element = fe_add(&d_term, &c_term);
    let h_term: Loose_Field_Element = fe_add(&b_term, &a_term);

    return Group_Element {
        x: fe_carry_mul(&e_term, &f_term),
        y: fe_carry_mul(&g_term, &h_term),
        z: fe_carry_mul(&f_term, &g_term),
        t: fe_carry_mul(&e_term, &h_term),
    };
}

/// Complete addition `ge = a + b`.
pub fn ge_add(ge: &mut Group_Element, a: &Group_Element, b: &Group_Element) {
    let mut b_addend: Addend_Group_Element = Addend_Group_Element::default();
    ge_addend_set(&mut b_addend, b);
    *ge = ge_add_addend(a, &b_addend);
    return;
}

/// Complete doubling of a group element.
fn ge_double_elem(a: &Group_Element) -> Group_Element {
    // https://www.hyperelliptic.org/EFD/g1p/auto-twisted-extended-1.html#doubling-dbl-2008-hwcd
    let a_term: Tight_Field_Element = fe_carry_square(&a.x);
    let b_term: Tight_Field_Element = fe_carry_square(&a.y);
    let t0: Tight_Field_Element = fe_carry_square(&a.z);
    let c_term: Tight_Field_Element = fe_carry_add(&t0, &t0);
    let d_term: Tight_Field_Element = fe_carry_mul(&FE_A, &a_term);
    let t1: Loose_Field_Element = fe_add(&a.x, &a.y);
    let t2: Tight_Field_Element = fe_carry_square(&t1);
    let t3: Tight_Field_Element = fe_carry_sub(&t2, &a_term);
    let e_term: Loose_Field_Element = fe_sub(&t3, &b_term);
    let g_term: Tight_Field_Element = fe_carry_add(&d_term, &b_term);
    let f_term: Loose_Field_Element = fe_sub(&g_term, &c_term);
    let h_term: Loose_Field_Element = fe_sub(&d_term, &b_term);

    return Group_Element {
        x: fe_carry_mul(&e_term, &f_term),
        y: fe_carry_mul(&g_term, &h_term),
        z: fe_carry_mul(&f_term, &g_term),
        t: fe_carry_mul(&e_term, &h_term),
    };
}

/// Complete doubling `ge = a + a`.
pub fn ge_double(ge: &mut Group_Element, a: &Group_Element) {
    *ge = ge_double_elem(a);
    return;
}

fn ge_negate_elem(a: &Group_Element) -> Group_Element {
    return Group_Element {
        x: fe_carry_opp(&a.x),
        y: a.y,
        z: a.z,
        t: fe_carry_opp(&a.t),
    };
}

/// Negate a group element.
pub fn ge_negate(ge: &mut Group_Element, a: &Group_Element) {
    *ge = ge_negate_elem(a);
    return;
}

/// Conditionally negate: `ge = -a` when ctrl is 1, otherwise `ge = a`.
pub fn ge_cond_negate(ge: &mut Group_Element, a: &Group_Element, ctrl: i32) {
    let tmp: Group_Element = ge_negate_elem(a);
    ge_cond_assign(ge, &tmp, ctrl);
    return;
}

/// Conditional assignment: copy `a` into `ge` when ctrl is 1.
pub fn ge_cond_assign(ge: &mut Group_Element, a: &Group_Element, ctrl: i32) {
    fe_cond_assign(&mut ge.x, &a.x, ctrl);
    fe_cond_assign(&mut ge.y, &a.y, ctrl);
    fe_cond_assign(&mut ge.z, &a.z, ctrl);
    fe_cond_assign(&mut ge.t, &a.t, ctrl);
    return;
}

/// Constant-time select: `ge = a` when ctrl is 0, `ge = b` when ctrl is 1.
pub fn ge_cond_select(ge: &mut Group_Element, a: &Group_Element, b: &Group_Element, ctrl: i32) {
    ge.x = fe_cond_select(&a.x, &b.x, ctrl);
    ge.y = fe_cond_select(&a.y, &b.y, ctrl);
    ge.z = fe_cond_select(&a.z, &b.z, ctrl);
    ge.t = fe_cond_select(&a.t, &b.t, ctrl);
    return;
}

/// Return 1 when a and b represent the same affine point, 0 otherwise.
pub fn ge_equal(a: &Group_Element, b: &Group_Element) -> i32 {
    // (X/Z, Y/Z) ?= (X'/Z', Y'/Z') -> X*Z' ?= X'*Z, Y*Z' ?= Y'*Z
    let ax_bz: Tight_Field_Element = fe_carry_mul(&a.x, &b.z);
    let bx_az: Tight_Field_Element = fe_carry_mul(&b.x, &a.z);
    let ay_bz: Tight_Field_Element = fe_carry_mul(&a.y, &b.z);
    let by_az: Tight_Field_Element = fe_carry_mul(&b.y, &a.z);
    let ret: i32 = fe_equal(&ax_bz, &bx_az) & fe_equal(&ay_bz, &by_az);
    return ret;
}

/// Return true when 8 * ge is the neutral element.
pub fn ge_is_small_order(ge: &Group_Element) -> bool {
    let tmp1: Group_Element = ge_double_elem(ge);
    let tmp2: Group_Element = ge_double_elem(&tmp1);
    let tmp3: Group_Element = ge_double_elem(&tmp2);
    return ge_equal(&tmp3, &GE_IDENTITY) == 1;
}

/// Return true when ge is in the prime-order subgroup (variable time).
pub fn ge_in_prime_order_subgroup_vartime(ge: &Group_Element) -> bool {
    let mut tmp: Group_Element = Group_Element::default();
    let sc_ell: scalar25519::Non_Montgomery_Domain_Field_Element = scalar25519::ELL;
    ge_scalarmult_raw(&mut tmp, ge, &sc_ell, true);
    return ge_equal(&tmp, &GE_IDENTITY) == 1;
}

fn subtle_eq_u64(a: u64, b: u64) -> i32 {
    let q: u64 = a ^ b;
    let neq: u64 = (q | q.wrapping_neg()) >> 63;
    return (neq ^ 1) as i32;
}

type Multiply_Table = [Addend_Group_Element; 15];

fn mul_tbl_set(ge: &Group_Element) -> Multiply_Table {
    let mut tbl: Multiply_Table = [Addend_Group_Element::default(); 15];
    let mut tmp: Group_Element = *ge;
    ge_addend_set(&mut tbl[0], ge);
    let mut i: usize = 1;
    while i < 15 {
        tmp = ge_add_addend(&tmp, &tbl[0]);
        ge_addend_set(&mut tbl[i], &tmp);
        i += 1;
    }
    return tbl;
}

fn mul_tbl_add(
    ge: &Group_Element,
    tbl: &Multiply_Table,
    idx: u64,
    unsafe_is_vartime: bool,
) -> Group_Element {
    if unsafe_is_vartime {
        if idx != 0 {
            return ge_add_addend(ge, &tbl[(idx - 1) as usize]);
        }
        return *ge;
    }

    let mut tmp_addend: Addend_Group_Element = Addend_Group_Element {
        // Point at infinity (0, 1, 1, 0) in precomputed form.
        y2_minus_x2: FE_ONE,
        y2_plus_x2: FE_ONE,
        k_times_t2: FE_ZERO,
        two_times_z2: [2, 0, 0, 0, 0],
    };
    let mut i: u64 = 1;
    while i < 16 {
        let ctrl: i32 = subtle_eq_u64(i, idx);
        ge_addend_conditional_assign(&mut tmp_addend, &tbl[(i - 1) as usize], ctrl);
        i += 1;
    }
    return ge_add_addend(ge, &tmp_addend);
}

/// Raw scalar multiplication of a group element by a non-Montgomery scalar.
pub fn ge_scalarmult_raw(
    ge: &mut Group_Element,
    p: &Group_Element,
    sc: &scalar25519::Non_Montgomery_Domain_Field_Element,
    unsafe_is_vartime: bool,
) {
    let p_tbl: Multiply_Table = mul_tbl_set(p);
    let mut tmp: Group_Element = GE_IDENTITY;

    let mut i: i32 = 31;
    while i >= 0 {
        let limb: usize = (i / 8) as usize;
        let shift: u32 = ((i & 7) * 8) as u32;
        let limb_byte: u64 = sc[limb] >> shift;
        let hi: u64 = (limb_byte >> 4) & 0x0f;
        let lo: u64 = limb_byte & 0x0f;

        if i != 31 {
            tmp = ge_double_elem(&tmp);
            tmp = ge_double_elem(&tmp);
            tmp = ge_double_elem(&tmp);
            tmp = ge_double_elem(&tmp);
        }
        tmp = mul_tbl_add(&tmp, &p_tbl, hi, unsafe_is_vartime);

        tmp = ge_double_elem(&tmp);
        tmp = ge_double_elem(&tmp);
        tmp = ge_double_elem(&tmp);
        tmp = ge_double_elem(&tmp);
        tmp = mul_tbl_add(&tmp, &p_tbl, lo, unsafe_is_vartime);
        i -= 1;
    }
    *ge = tmp;
    return;
}

/// Constant-time scalar multiplication `ge = p * sc`.
pub fn ge_scalarmult(ge: &mut Group_Element, p: &Group_Element, sc: &Scalar) {
    let tmp: scalar25519::Non_Montgomery_Domain_Field_Element = scalar25519::fe_from_montgomery(sc);
    let p_copy: Group_Element = *p;
    ge_scalarmult_raw(ge, &p_copy, &tmp, false);
    return;
}

/// Variable-time scalar multiplication `ge = p * sc`.
pub fn ge_scalarmult_vartime(ge: &mut Group_Element, p: &Group_Element, sc: &Scalar) {
    let tmp: scalar25519::Non_Montgomery_Domain_Field_Element = scalar25519::fe_from_montgomery(sc);
    let p_copy: Group_Element = *p;
    ge_scalarmult_raw(ge, &p_copy, &tmp, true);
    return;
}

/// Constant-time basepoint multiplication `ge = G * sc`.
pub fn ge_scalarmult_basepoint(ge: &mut Group_Element, sc: &Scalar) {
    let base: Group_Element = GE_BASEPOINT;
    ge_scalarmult(ge, &base, sc);
    return;
}

/// Variable-time double scalar multiplication `ge = A * a + G * b`.
pub fn ge_double_scalarmult_basepoint_vartime(
    ge: &mut Group_Element,
    a: &Scalar,
    big_a: &Group_Element,
    b: &Scalar,
) {
    let a_copy: Group_Element = *big_a;
    let a_tbl: Multiply_Table = mul_tbl_set(&a_copy);
    let base_point: Group_Element = GE_BASEPOINT;
    let g_tbl: Multiply_Table = mul_tbl_set(&base_point);

    let sc_a: scalar25519::Non_Montgomery_Domain_Field_Element = scalar25519::fe_from_montgomery(a);
    let sc_b: scalar25519::Non_Montgomery_Domain_Field_Element = scalar25519::fe_from_montgomery(b);

    let mut tmp: Group_Element = GE_IDENTITY;
    let mut i: i32 = 31;
    while i >= 0 {
        let limb: usize = (i / 8) as usize;
        let shift: u32 = ((i & 7) * 8) as u32;
        let limb_byte_a: u64 = sc_a[limb] >> shift;
        let limb_byte_b: u64 = sc_b[limb] >> shift;
        let hi_a: u64 = (limb_byte_a >> 4) & 0x0f;
        let lo_a: u64 = limb_byte_a & 0x0f;
        let hi_b: u64 = (limb_byte_b >> 4) & 0x0f;
        let lo_b: u64 = limb_byte_b & 0x0f;

        if i != 31 {
            tmp = ge_double_elem(&tmp);
            tmp = ge_double_elem(&tmp);
            tmp = ge_double_elem(&tmp);
            tmp = ge_double_elem(&tmp);
        }
        tmp = mul_tbl_add(&tmp, &a_tbl, hi_a, true);
        tmp = mul_tbl_add(&tmp, &g_tbl, hi_b, true);

        tmp = ge_double_elem(&tmp);
        tmp = ge_double_elem(&tmp);
        tmp = ge_double_elem(&tmp);
        tmp = ge_double_elem(&tmp);
        tmp = mul_tbl_add(&tmp, &a_tbl, lo_a, true);
        tmp = mul_tbl_add(&tmp, &g_tbl, lo_b, true);
        i -= 1;
    }
    *ge = tmp;
    return;
}

/// The edwards25519 scalar type (Montgomery-domain scalar field element).
pub type Scalar = scalar25519::Montgomery_Domain_Field_Element;

/// Non-canonical L used only for prime-order subgroup checks.
pub const SC_ELL: scalar25519::Non_Montgomery_Domain_Field_Element = scalar25519::ELL;

/// Set a scalar from a u64.
pub fn sc_set_u64(sc: &mut Scalar, i: u64) {
    let tmp: [u64; 4] = [i, 0, 0, 0];
    *sc = scalar25519::fe_to_montgomery(&tmp);
    return;
}

/// Decode a 32-byte little-endian scalar, rejecting values >= L.
pub fn sc_set_bytes(sc: &mut Scalar, b: &[u8]) -> bool {
    assert!(b.len() == 32, "edwards25519: invalid scalar size");
    let mut arr: [u8; 32] = [0u8; 32];
    let mut i: usize = 0;
    while i < 32 {
        arr[i] = b[i];
        i += 1;
    }
    return scalar25519::fe_from_bytes(sc, &arr, false);
}

/// Decode and clamp a scalar as specified by RFC 8032.
pub fn sc_set_bytes_rfc8032(sc: &mut Scalar, b: &[u8]) {
    assert!(b.len() == 32, "edwards25519: invalid scalar size");
    let mut arr: [u8; 32] = [0u8; 32];
    let mut i: usize = 0;
    while i < 32 {
        arr[i] = b[i];
        i += 1;
    }
    scalar25519::fe_from_bytes_rfc8032(sc, &arr);
    return;
}

/// Clear a scalar to zero.
pub fn sc_clear(sc: &mut Scalar) {
    scalar25519::fe_clear(sc);
    return;
}

/// Copy a scalar.
pub fn sc_set(sc: &mut Scalar, a: &Scalar) {
    scalar25519::fe_set(sc, a);
    return;
}

/// Decode a 64-byte little-endian scalar and reduce it modulo L.
pub fn sc_set_bytes_wide(sc: &mut Scalar, b: &[u8; 64]) {
    scalar25519::fe_from_bytes_wide(sc, b);
    return;
}

/// Encode a scalar canonically as 32 little-endian bytes.
pub fn sc_bytes(dst: &mut [u8], sc: &Scalar) {
    assert!(dst.len() == 32, "edwards25519: invalid scalar size");
    let out: [u8; 32] = scalar25519::fe_to_bytes(sc);
    let mut i: usize = 0;
    while i < 32 {
        dst[i] = out[i];
        i += 1;
    }
    return;
}

/// Set a scalar to zero.
pub fn sc_zero(sc: &mut Scalar) {
    scalar25519::fe_zero(sc);
    return;
}

/// Set a scalar to one.
pub fn sc_one(sc: &mut Scalar) {
    scalar25519::fe_one(sc);
    return;
}

/// Add two scalars modulo L.
pub fn sc_add(sc: &mut Scalar, a: &Scalar, b: &Scalar) {
    *sc = scalar25519::fe_add(a, b);
    return;
}

/// Subtract two scalars modulo L.
pub fn sc_sub(sc: &mut Scalar, a: &Scalar, b: &Scalar) {
    *sc = scalar25519::fe_sub(a, b);
    return;
}

/// Negate a scalar modulo L.
pub fn sc_negate(sc: &mut Scalar, a: &Scalar) {
    *sc = scalar25519::fe_opp(a);
    return;
}

/// Multiply two scalars modulo L.
pub fn sc_mul(sc: &mut Scalar, a: &Scalar, b: &Scalar) {
    *sc = scalar25519::fe_mul(a, b);
    return;
}

/// Square a scalar modulo L.
pub fn sc_square(sc: &mut Scalar, a: &Scalar) {
    *sc = scalar25519::fe_square(a);
    return;
}

/// Constant-time conditional assignment: copy `a` when ctrl is 1.
pub fn sc_cond_assign(sc: &mut Scalar, a: &Scalar, ctrl: i32) {
    scalar25519::fe_cond_assign(sc, a, ctrl);
    return;
}

/// Return 1 when two scalars are equal, 0 otherwise.
pub fn sc_equal(a: &Scalar, b: &Scalar) -> i32 {
    return scalar25519::fe_equal(a, b);
}
