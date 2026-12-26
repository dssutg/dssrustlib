//! Ristretto255 prime-order group (RFC 9496).
//! Its field backend is derived from the fiat-crypto project (BSD 1-Clause).
#![allow(non_camel_case_types, non_upper_case_globals)]

mod edwards25519;
mod field_curve25519;
mod scalar25519;

use edwards25519 as grp;
use field_curve25519 as field;

/// The size of a byte-encoded ristretto255 group element.
pub const ELEMENT_SIZE: usize = 32;
/// The size of a wide byte-encoded ristretto255 group element.
pub const WIDE_ELEMENT_SIZE: usize = 64;
/// The size of a byte-encoded ristretto255 scalar.
pub const SCALAR_SIZE: usize = 32;
/// The size of a wide byte-encoded ristretto255 scalar.
pub const WIDE_SCALAR_SIZE: usize = 64;

const FE_NEG_ONE: field::Tight_Field_Element = [
    2251799813685228,
    2251799813685247,
    2251799813685247,
    2251799813685247,
    2251799813685247,
];
const FE_INVSQRT_A_MINUS_D: field::Tight_Field_Element = [
    278908739862762,
    821645201101625,
    8113234426968,
    1777959178193151,
    2118520810568447,
];
const FE_ONE_MINUS_D_SQ: field::Tight_Field_Element = [
    1136626929484150,
    1998550399581263,
    496427632559748,
    118527312129759,
    45110755273534,
];
const FE_D_MINUS_ONE_SQUARED: field::Tight_Field_Element = [
    1507062230895904,
    1572317787530805,
    683053064812840,
    317374165784489,
    1572899562415810,
];
const FE_SQRT_AD_MINUS_ONE: field::Tight_Field_Element = [
    2241493124984347,
    425987919032274,
    2207028919301688,
    1220490630685848,
    974799131293748,
];

const GE_IDENTITY: Group_Element = Group_Element {
    _p: grp::GE_IDENTITY,
    _is_initialized: true,
};

/// A ristretto255 group element. The zero-initialized value is invalid.
#[derive(Clone, Copy, Default)]
pub struct Group_Element {
    // WARNING: The internal representation is an Edwards25519 element, but this is not guaranteed to always remain so; do not touch `_p`.
    _p: grp::Group_Element,
    _is_initialized: bool,
}

/// A ristretto255 scalar. The zero-initialized value is valid and represents zero.
pub type Scalar = grp::Scalar;

fn copy_bytes32(b: &[u8]) -> [u8; 32] {
    assert!(b.len() == 32, "crypto/ristretto255: invalid input size");
    let mut out: [u8; 32] = [0u8; 32];
    let mut i: usize = 0;
    while i < 32 {
        out[i] = b[i];
        i += 1;
    }
    return out;
}

fn copy_bytes64(b: &[u8]) -> [u8; 64] {
    assert!(
        b.len() == 64,
        "crypto/ristretto255: invalid wide input size"
    );
    let mut out: [u8; 64] = [0u8; 64];
    let mut i: usize = 0;
    while i < 64 {
        out[i] = b[i];
        i += 1;
    }
    return out;
}

fn _ge_ensure_initialized(ges: &[&Group_Element]) {
    let mut i: usize = 0;
    while i < ges.len() {
        assert!(
            ges[i]._is_initialized,
            "crypto/ristretto255: uninitialized group element"
        );
        i += 1;
    }
    return;
}

/// Clear a group element to the uninitialized state.
pub fn ge_clear(ge: &mut Group_Element) {
    *ge = Group_Element::default();
    return;
}

/// Set `ge = a`.
pub fn ge_set(ge: &mut Group_Element, a: &Group_Element) {
    _ge_ensure_initialized(&[a]);
    grp::ge_set(&mut ge._p, &a._p);
    ge._is_initialized = true;
    return;
}

/// Set `ge` to the identity (neutral) element.
pub fn ge_identity(ge: &mut Group_Element) {
    grp::ge_identity(&mut ge._p);
    ge._is_initialized = true;
    return;
}

/// Set `ge` to the group generator.
pub fn ge_generator(ge: &mut Group_Element) {
    grp::ge_generator(&mut ge._p);
    ge._is_initialized = true;
    return;
}

/// Decode a 32-byte canonical ristretto255 encoding into `ge`.
/// Returns true on success. On failure `ge` is left unchanged and false is returned.
pub fn ge_set_bytes(ge: &mut Group_Element, b: &[u8]) -> bool {
    // 1. Interpret as unsigned little-endian s; reject wrong length or values >= p. 2. If IS_NEGATIVE(s), reject.
    if b.len() != ELEMENT_SIZE {
        return false;
    }
    let b_arr: [u8; 32] = copy_bytes32(b);
    if (b_arr[31] & 128) != 0 || (b_arr[0] & 1) != 0 {
        // Fail early if b is clearly > p, or negative.
        return false;
    }

    let s: field::Tight_Field_Element = field::fe_from_bytes(&b_arr);
    if field::fe_equal_bytes(&s, &b_arr) != 1 {
        // Reject non-canonical encodings of s.
        return false;
    }

    // 3. Process s as follows: ss = s^2 u1 = 1 - ss u2 = 1 + ss u2_sqr = u2^2
    let ss: field::Tight_Field_Element = field::fe_carry_square(&s);
    let u1: field::Loose_Field_Element = field::fe_sub(&field::FE_ONE, &ss);
    let u2: field::Loose_Field_Element = field::fe_add(&field::FE_ONE, &ss);
    let u2_sqr: field::Tight_Field_Element = field::fe_carry_square(&u2);

    // v = -(D * u1^2) - u2_sqr
    let u1_sq: field::Tight_Field_Element = field::fe_carry_square(&u1);
    let d_u1_sq: field::Tight_Field_Element = field::fe_carry_mul(&grp::FE_D, &u1_sq);
    let tmp_sum: field::Tight_Field_Element = field::fe_carry_add(&d_u1_sq, &u2_sqr);
    let v: field::Loose_Field_Element = field::fe_opp(&tmp_sum);

    // (was_square, invsqrt) = SQRT_RATIO_M1(1, v * u2_sqr)
    let v_u2_sqr: field::Tight_Field_Element = field::fe_carry_mul(&v, &u2_sqr);
    let sqrt_res = field::fe_carry_sqrt_ratio_m1(&field::FE_ONE, &v_u2_sqr);
    let (invsqrt, was_square) = sqrt_res;

    // den_x = invsqrt * u2 den_y = invsqrt * den_x * v
    let den_x: field::Tight_Field_Element = field::fe_carry_mul(&invsqrt, &u2);
    let den_y0: field::Tight_Field_Element = field::fe_carry_mul(&invsqrt, &den_x);
    let den_y: field::Tight_Field_Element = field::fe_carry_mul(&den_y0, &v);

    // x = CT_ABS(2 * s * den_x)
    let x0: field::Tight_Field_Element = field::fe_carry_mul(&s, &den_x);
    let x1: field::Tight_Field_Element = field::fe_carry_add(&x0, &x0);
    let x: field::Tight_Field_Element = field::fe_carry_abs(&x1);

    // y = u1 * den_y
    let y: field::Tight_Field_Element = field::fe_carry_mul(&u1, &den_y);

    // t = x * y
    let t: field::Tight_Field_Element = field::fe_carry_mul(&x, &y);

    // 4. Reject if was_square is false, IS_NEGATIVE(t), or y == 0.
    if was_square == 0 {
        return false;
    }
    if field::fe_is_negative(&t) != 0 {
        return false;
    }
    if field::fe_equal(&y, &field::FE_ZERO) != 0 {
        return false;
    }

    let mut x_set: field::Tight_Field_Element = field::FE_ZERO;
    let mut y_set: field::Tight_Field_Element = field::FE_ZERO;
    let mut z_set: field::Tight_Field_Element = field::FE_ZERO;
    let mut t_set: field::Tight_Field_Element = field::FE_ZERO;
    field::fe_set(&mut x_set, &x);
    field::fe_set(&mut y_set, &y);
    field::fe_one(&mut z_set);
    field::fe_set(&mut t_set, &t);
    ge._p.x = x_set;
    ge._p.y = y_set;
    ge._p.z = z_set;
    ge._p.t = t_set;
    ge._is_initialized = true;
    return true;
}

/// Derive a ristretto255 group element from a wide (512-bit) byte string.
/// Panics if the input is not 64 bytes.
pub fn ge_set_wide_bytes(ge: &mut Group_Element, b: &[u8]) {
    assert!(
        b.len() == WIDE_ELEMENT_SIZE,
        "crypto/ristretto255: invalid wide input size"
    );

    // 1. P1 = MAP(b[0:32]); 2. P2 = MAP(b[32:64]); 3. return P1 + P2.
    let mut p1: Group_Element = Group_Element::default();
    let mut p2: Group_Element = Group_Element::default();
    ge_map(&mut p1, &b[0..32]);
    ge_map(&mut p2, &b[32..64]);

    ge_add(ge, &p1, &p2);

    ge_clear(&mut p1);
    ge_clear(&mut p2);
    return;
}

/// Write the canonical 32-byte encoding of `ge` to `dst`.
/// Panics if `ge` is uninitialized or `dst` is not 32 bytes.
pub fn ge_bytes(ge: &Group_Element, dst: &mut [u8]) {
    _ge_ensure_initialized(&[ge]);
    assert!(
        dst.len() == ELEMENT_SIZE,
        "crypto/ristretto255: invalid destination size"
    );

    let x0: field::Tight_Field_Element = ge._p.x;
    let y0: field::Tight_Field_Element = ge._p.y;
    let z0: field::Tight_Field_Element = ge._p.z;
    let t0: field::Tight_Field_Element = ge._p.t;

    // 1. Process the internal representation into a field element s. u1 = (z0 + y0) * (z0 - y0) u2 = x0 * y0
    let tmp1: field::Loose_Field_Element = field::fe_add(&z0, &y0);
    let tmp2: field::Loose_Field_Element = field::fe_sub(&z0, &y0);
    let u1: field::Tight_Field_Element = field::fe_carry_mul(&tmp1, &tmp2);
    let u2: field::Tight_Field_Element = field::fe_carry_mul(&x0, &y0);

    // Ignore was_square since this is always square. (_, invsqrt) = SQRT_RATIO_M1(1, u1 * u2^2)
    let u2_sq: field::Tight_Field_Element = field::fe_carry_square(&u2);
    let u1_u2_sq: field::Tight_Field_Element = field::fe_carry_mul(&u1, &u2_sq);
    let sqrt_res = field::fe_carry_sqrt_ratio_m1(&field::FE_ONE, &u1_u2_sq);
    let invsqrt: field::Tight_Field_Element = sqrt_res.0;

    // den1 = invsqrt * u1 den2 = invsqrt * u2 z_inv = den1 * den2 * t0
    let den1: field::Tight_Field_Element = field::fe_carry_mul(&invsqrt, &u1);
    let den2: field::Tight_Field_Element = field::fe_carry_mul(&invsqrt, &u2);
    let den12: field::Tight_Field_Element = field::fe_carry_mul(&den1, &den2);
    let z_inv: field::Tight_Field_Element = field::fe_carry_mul(&den12, &t0);

    // rotate = IS_NEGATIVE(t0 * z_inv)
    let t0_z_inv: field::Tight_Field_Element = field::fe_carry_mul(&t0, &z_inv);
    let rotate: i32 = field::fe_is_negative(&t0_z_inv);

    // ix0 = x0 * SQRT_M1; iy0 = y0 * SQRT_M1 enchanted_denominator = den1 * INVSQRT_A_MINUS_D
    let ix0: field::Tight_Field_Element = field::fe_carry_mul(&x0, &field::FE_SQRT_M1);
    let iy0: field::Tight_Field_Element = field::fe_carry_mul(&y0, &field::FE_SQRT_M1);
    let enchanted: field::Tight_Field_Element = field::fe_carry_mul(&den1, &FE_INVSQRT_A_MINUS_D);

    // Conditionally rotate x and y.
    let x_rot: field::Tight_Field_Element = field::fe_cond_select(&x0, &iy0, rotate);
    let y_rot: field::Tight_Field_Element = field::fe_cond_select(&y0, &ix0, rotate);
    let den_inv: field::Tight_Field_Element = field::fe_cond_select(&den2, &enchanted, rotate);

    // y = CT_SELECT(-y IF IS_NEGATIVE(x * z_inv) ELSE y)
    let x_aff: field::Tight_Field_Element = field::fe_carry_mul(&x_rot, &z_inv);
    let x_neg: i32 = field::fe_is_negative(&x_aff);
    let y_aff: field::Tight_Field_Element = field::fe_cond_negate(&y_rot, x_neg);

    // s = CT_ABS(den_inv * (z - y))
    let z_minus_y: field::Loose_Field_Element = field::fe_sub(&z0, &y_aff);
    let s0: field::Tight_Field_Element = field::fe_carry_mul(&den_inv, &z_minus_y);
    let s: field::Tight_Field_Element = field::fe_carry_abs(&s0);

    // 2. Return the 32-byte little-endian encoding of s.
    let out: [u8; 32] = field::fe_to_bytes(&s);
    let mut i: usize = 0;
    while i < 32 {
        dst[i] = out[i];
        i += 1;
    }
    return;
}

/// Add two group elements: `ge = a + b`.
pub fn ge_add(ge: &mut Group_Element, a: &Group_Element, b: &Group_Element) {
    _ge_ensure_initialized(&[a, b]);
    let a_copy: grp::Group_Element = a._p;
    let b_copy: grp::Group_Element = b._p;
    let mut result: grp::Group_Element = grp::Group_Element::default();
    grp::ge_add(&mut result, &a_copy, &b_copy);
    ge._p = result;
    ge._is_initialized = true;
    return;
}

/// Double a group element: `ge = a + a`.
pub fn ge_double(ge: &mut Group_Element, a: &Group_Element) {
    _ge_ensure_initialized(&[a]);
    let a_copy: grp::Group_Element = a._p;
    let mut result: grp::Group_Element = grp::Group_Element::default();
    grp::ge_double(&mut result, &a_copy);
    ge._p = result;
    ge._is_initialized = true;
    return;
}

/// Negate a group element: `ge = -a`.
pub fn ge_negate(ge: &mut Group_Element, a: &Group_Element) {
    _ge_ensure_initialized(&[a]);
    let a_copy: grp::Group_Element = a._p;
    let mut result: grp::Group_Element = grp::Group_Element::default();
    grp::ge_negate(&mut result, &a_copy);
    ge._p = result;
    ge._is_initialized = true;
    return;
}

/// Scalar multiplication: `ge = A * sc`.
pub fn ge_scalarmult(ge: &mut Group_Element, a: &Group_Element, sc: &Scalar) {
    _ge_ensure_initialized(&[a]);
    let a_copy: grp::Group_Element = a._p;
    let sc_copy: Scalar = *sc;
    let mut result: grp::Group_Element = grp::Group_Element::default();
    grp::ge_scalarmult(&mut result, &a_copy, &sc_copy);
    ge._p = result;
    ge._is_initialized = true;
    return;
}

/// Basepoint scalar multiplication: `ge = G * sc`.
pub fn ge_scalarmult_generator(ge: &mut Group_Element, sc: &Scalar) {
    let sc_copy: Scalar = *sc;
    let mut result: grp::Group_Element = grp::Group_Element::default();
    grp::ge_scalarmult_basepoint(&mut result, &sc_copy);
    ge._p = result;
    ge._is_initialized = true;
    return;
}

/// Variable-time scalar multiplication: `ge = A * sc`.
pub fn ge_scalarmult_vartime(ge: &mut Group_Element, a: &Group_Element, sc: &Scalar) {
    _ge_ensure_initialized(&[a]);
    let a_copy: grp::Group_Element = a._p;
    let sc_copy: Scalar = *sc;
    let mut result: grp::Group_Element = grp::Group_Element::default();
    grp::ge_scalarmult_vartime(&mut result, &a_copy, &sc_copy);
    ge._p = result;
    ge._is_initialized = true;
    return;
}

/// Variable-time double scalar multiplication: `ge = A * a + G * b`.
pub fn ge_double_scalarmult_generator_vartime(
    ge: &mut Group_Element,
    a: &Scalar,
    big_a: &Group_Element,
    b: &Scalar,
) {
    _ge_ensure_initialized(&[big_a]);
    let a_scalar: Scalar = *a;
    let a_point: grp::Group_Element = big_a._p;
    let b_scalar: Scalar = *b;
    let mut result: grp::Group_Element = grp::Group_Element::default();
    grp::ge_double_scalarmult_basepoint_vartime(&mut result, &a_scalar, &a_point, &b_scalar);
    ge._p = result;
    ge._is_initialized = true;
    return;
}

/// Conditionally negate: `ge = a` when ctrl is 0, `ge = -a` when ctrl is 1.
pub fn ge_cond_negate(ge: &mut Group_Element, a: &Group_Element, ctrl: i32) {
    _ge_ensure_initialized(&[a]);
    let a_copy: grp::Group_Element = a._p;
    let mut result: grp::Group_Element = grp::Group_Element::default();
    grp::ge_cond_negate(&mut result, &a_copy, ctrl);
    ge._p = result;
    ge._is_initialized = true;
    return;
}

/// Conditional assignment: `ge = a` when ctrl is 1, otherwise unchanged.
pub fn ge_cond_assign(ge: &mut Group_Element, a: &Group_Element, ctrl: i32) {
    _ge_ensure_initialized(&[ge, a]);
    let a_copy: grp::Group_Element = a._p;
    grp::ge_cond_assign(&mut ge._p, &a_copy, ctrl);
    return;
}

/// Constant-time select: `ge = a` when ctrl is 0, `ge = b` when ctrl is 1.
pub fn ge_cond_select(ge: &mut Group_Element, a: &Group_Element, b: &Group_Element, ctrl: i32) {
    _ge_ensure_initialized(&[a, b]);
    let a_copy: grp::Group_Element = a._p;
    let b_copy: grp::Group_Element = b._p;
    let mut result: grp::Group_Element = grp::Group_Element::default();
    grp::ge_cond_select(&mut result, &a_copy, &b_copy, ctrl);
    ge._p = result;
    ge._is_initialized = true;
    return;
}

/// Return 1 if `a == b`, and 0 otherwise.
pub fn ge_equal(a: &Group_Element, b: &Group_Element) -> i32 {
    _ge_ensure_initialized(&[a, b]);

    // CT_EQ(x1 * y2, y1 * x2) | CT_EQ(y1 * y2, x1 * x2)
    let ax_by: field::Tight_Field_Element = field::fe_carry_mul(&a._p.x, &b._p.y);
    let ay_bx: field::Tight_Field_Element = field::fe_carry_mul(&a._p.y, &b._p.x);
    let ay_by: field::Tight_Field_Element = field::fe_carry_mul(&a._p.y, &b._p.y);
    let ax_bx: field::Tight_Field_Element = field::fe_carry_mul(&a._p.x, &b._p.x);

    let ret: i32 = field::fe_equal(&ax_by, &ay_bx) | field::fe_equal(&ay_by, &ax_bx);
    return ret;
}

/// Return 1 if `ge` is the identity element, and 0 otherwise.
pub fn ge_is_identity(ge: &Group_Element) -> i32 {
    return ge_equal(ge, &GE_IDENTITY);
}

fn ge_map(ge: &mut Group_Element, b: &[u8]) {
    let b_arr: [u8; 32] = copy_bytes32(b);

    // The MAP function on 32-byte strings: 1. Mask MSB and reduce r mod p to obtain t.
    let t: field::Tight_Field_Element = field::fe_from_bytes(&b_arr);

    // 2. Process t: r = SQRT_M1 * t^2 u = (r + 1) * ONE_MINUS_D_SQ v = (-1 - r*D) * (r + D)
    let t_sq: field::Tight_Field_Element = field::fe_carry_square(&t);
    let r: field::Tight_Field_Element = field::fe_carry_mul(&field::FE_SQRT_M1, &t_sq);

    let r_plus_one: field::Loose_Field_Element = field::fe_add(&field::FE_ONE, &r);
    let u: field::Tight_Field_Element = field::fe_carry_mul(&r_plus_one, &FE_ONE_MINUS_D_SQ);

    let r_d: field::Tight_Field_Element = field::fe_carry_mul(&r, &grp::FE_D);
    let v_one_plus: field::Tight_Field_Element = field::fe_carry_add(&field::FE_ONE, &r_d);
    let v_neg: field::Tight_Field_Element = field::fe_carry_opp(&v_one_plus);
    let r_plus_d: field::Loose_Field_Element = field::fe_add(&r, &grp::FE_D);
    let v: field::Tight_Field_Element = field::fe_carry_mul(&v_neg, &r_plus_d);

    // (was_square, s) = SQRT_RATIO_M1(u, v)
    let sqrt_res = field::fe_carry_sqrt_ratio_m1(&u, &v);
    let (s_sqrt, was_square) = sqrt_res;

    // s_prime = -CT_ABS(s*t) s = CT_SELECT(s IF was_square ELSE s_prime) c = CT_SELECT(-1 IF was_square ELSE r)
    let s_t: field::Tight_Field_Element = field::fe_carry_mul(&s_sqrt, &t);
    let s_abs: field::Tight_Field_Element = field::fe_carry_abs(&s_t);
    let s_prime: field::Tight_Field_Element = field::fe_carry_opp(&s_abs);
    let s: field::Tight_Field_Element = field::fe_cond_select(&s_prime, &s_sqrt, was_square);
    let c: field::Tight_Field_Element = field::fe_cond_select(&r, &FE_NEG_ONE, was_square);

    // N = c * (r - 1) * D_MINUS_ONE_SQ - v
    let r_minus_one: field::Loose_Field_Element = field::fe_sub(&r, &field::FE_ONE);
    let n0: field::Tight_Field_Element = field::fe_carry_mul(&c, &r_minus_one);
    let n1: field::Tight_Field_Element = field::fe_carry_mul(&n0, &FE_D_MINUS_ONE_SQUARED);
    let n_val: field::Tight_Field_Element = field::fe_carry_sub(&n1, &v);

    // w0 = 2 * s * v w1 = N * SQRT_AD_MINUS_ONE w2 = 1 - s^2 w3 = 1 + s^2
    let w0_0: field::Tight_Field_Element = field::fe_carry_mul(&s, &v);
    let w0: field::Tight_Field_Element = field::fe_carry_add(&w0_0, &w0_0);
    let w1: field::Tight_Field_Element = field::fe_carry_mul(&n_val, &FE_SQRT_AD_MINUS_ONE);
    let s_sq: field::Tight_Field_Element = field::fe_carry_square(&s);
    let w2: field::Loose_Field_Element = field::fe_sub(&field::FE_ONE, &s_sq);
    let w3: field::Loose_Field_Element = field::fe_add(&field::FE_ONE, &s_sq);

    // 3. Return the element (w0*w3, w2*w1, w1*w3, w0*w2).
    let x: field::Tight_Field_Element = field::fe_carry_mul(&w0, &w3);
    let y: field::Tight_Field_Element = field::fe_carry_mul(&w2, &w1);
    let z: field::Tight_Field_Element = field::fe_carry_mul(&w1, &w3);
    let t_out: field::Tight_Field_Element = field::fe_carry_mul(&w0, &w2);
    ge._p.x = x;
    ge._p.y = y;
    ge._p.z = z;
    ge._p.t = t_out;
    ge._is_initialized = true;
    return;
}

/// Clear a scalar to zero.
pub fn sc_clear(sc: &mut Scalar) {
    grp::sc_clear(sc);
    return;
}

/// Set `sc = a`.
pub fn sc_set(sc: &mut Scalar, a: &Scalar) {
    let a_copy: Scalar = *a;
    grp::sc_set(sc, &a_copy);
    return;
}

/// Set `sc = i`.
pub fn sc_set_u64(sc: &mut Scalar, i: u64) {
    grp::sc_set_u64(sc, i);
    return;
}

/// Decode a 32-byte canonical scalar. Returns true on success.
pub fn sc_set_bytes(sc: &mut Scalar, b: &[u8]) -> bool {
    if b.len() != SCALAR_SIZE {
        return false;
    }
    return grp::sc_set_bytes(sc, b);
}

/// Decode a 64-byte little-endian scalar and reduce it modulo L.
pub fn sc_set_bytes_wide(sc: &mut Scalar, b: &[u8]) {
    assert!(
        b.len() == WIDE_SCALAR_SIZE,
        "crypto/ristretto255: invalid wide input size"
    );
    let arr: [u8; 64] = copy_bytes64(b);
    grp::sc_set_bytes_wide(sc, &arr);
    return;
}

/// Write the canonical 32-byte encoding of `sc` to `dst`.
pub fn sc_bytes(sc: &Scalar, dst: &mut [u8]) {
    assert!(
        dst.len() == SCALAR_SIZE,
        "crypto/ristretto255: invalid destination size"
    );
    let sc_copy: Scalar = *sc;
    grp::sc_bytes(dst, &sc_copy);
    return;
}

/// Set `sc = a + b`.
pub fn sc_add(sc: &mut Scalar, a: &Scalar, b: &Scalar) {
    let a_copy: Scalar = *a;
    let b_copy: Scalar = *b;
    let mut out: Scalar = [0u64; 4];
    grp::sc_add(&mut out, &a_copy, &b_copy);
    *sc = out;
    return;
}

/// Set `sc = a - b`.
pub fn sc_sub(sc: &mut Scalar, a: &Scalar, b: &Scalar) {
    let a_copy: Scalar = *a;
    let b_copy: Scalar = *b;
    let mut out: Scalar = [0u64; 4];
    grp::sc_sub(&mut out, &a_copy, &b_copy);
    *sc = out;
    return;
}

/// Set `sc = -a`.
pub fn sc_negate(sc: &mut Scalar, a: &Scalar) {
    let a_copy: Scalar = *a;
    let mut out: Scalar = [0u64; 4];
    grp::sc_negate(&mut out, &a_copy);
    *sc = out;
    return;
}

/// Set `sc = a * b`.
pub fn sc_mul(sc: &mut Scalar, a: &Scalar, b: &Scalar) {
    let a_copy: Scalar = *a;
    let b_copy: Scalar = *b;
    let mut out: Scalar = [0u64; 4];
    grp::sc_mul(&mut out, &a_copy, &b_copy);
    *sc = out;
    return;
}

/// Set `sc = a^2`.
pub fn sc_square(sc: &mut Scalar, a: &Scalar) {
    let a_copy: Scalar = *a;
    let mut out: Scalar = [0u64; 4];
    grp::sc_square(&mut out, &a_copy);
    *sc = out;
    return;
}

/// Conditional assignment: `sc = a` when ctrl is 1, otherwise unchanged.
pub fn sc_cond_assign(sc: &mut Scalar, a: &Scalar, ctrl: i32) {
    let a_copy: Scalar = *a;
    grp::sc_cond_assign(sc, &a_copy, ctrl);
    return;
}

/// Return 1 if `a == b`, and 0 otherwise.
pub fn sc_equal(a: &Scalar, b: &Scalar) -> i32 {
    let a_copy: Scalar = *a;
    let b_copy: Scalar = *b;
    return grp::sc_equal(&a_copy, &b_copy);
}

#[cfg(test)]
mod ristretto255_test;
