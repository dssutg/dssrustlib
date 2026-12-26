//! Prime-order short Weierstrass curves secp256r1 and secp384r1.
//! Scalar multiplication uses the compact on-the-fly 15-entry table path.
//! This avoids duplicating the point formulas and keeps the code trait-free.
#![allow(dead_code)]

use crate::mont;

/// The two supported Weierstrass curves.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Curve {
    #[default]
    P256r1,
    P384r1,
}

/// Field element storage (up to six 64-bit limbs).
pub type Field_Element = [u64; 6];
/// Scalar element storage (up to six 64-bit limbs).
pub type Scalar = [u64; 6];

/// Size of a p256r1 field/scalar element in bytes.
pub const FE_SIZE_P256R1: usize = 32;
/// Size of a p384r1 field/scalar element in bytes.
pub const FE_SIZE_P384R1: usize = 48;
/// Size of a p256r1 scalar in bytes.
pub const SC_SIZE_P256R1: usize = 32;
/// Size of a p384r1 scalar in bytes.
pub const SC_SIZE_P384R1: usize = 48;
/// Maximum scalar size.
pub const SC_SIZE_MAX: usize = SC_SIZE_P384R1;

/// SEC identity prefix byte.
pub const SEC_PREFIX_IDENTITY: u8 = 0x00;
/// SEC compressed even-y prefix byte.
pub const SEC_PREFIX_COMPRESSED_EVEN: u8 = 0x02;
/// SEC compressed odd-y prefix byte.
pub const SEC_PREFIX_COMPRESSED_ODD: u8 = 0x03;
/// SEC uncompressed prefix byte.
pub const SEC_PREFIX_UNCOMPRESSED: u8 = 0x04;

static P256_FIELD_P: [u64; 6] = [
    0xffffffffffffffff,
    0x00000000ffffffff,
    0x0000000000000000,
    0xffffffff00000001,
    0,
    0,
];
static P256_FIELD_R2: [u64; 6] = [
    0x0000000000000003,
    0xfffffffbffffffff,
    0xfffffffffffffffe,
    0x00000004fffffffd,
    0,
    0,
];
static P256_FIELD_ONE: [u64; 6] = [
    0x0000000000000001,
    0xffffffff00000000,
    0xffffffffffffffff,
    0x00000000fffffffe,
    0,
    0,
];
static P256_FIELD_A: [u64; 6] = [
    18446744073709551612,
    17179869183,
    0,
    18446744056529682436,
    0,
    0,
];
static P256_FIELD_B: [u64; 6] = [
    15608596021259845087,
    12461466548982526096,
    16546823903870267094,
    15866188208926050356,
    0,
    0,
];
static P256_GEN_X: [u64; 6] = [
    8784043285714375740,
    8483257759279461889,
    8789745728267363600,
    1770019616739251654,
    0,
    0,
];
static P256_GEN_Y: [u64; 6] = [
    15992936863339206154,
    10037038012062884956,
    15197544864945402661,
    9615747158586711429,
    0,
    0,
];
static P256_FIELD_INV_EXP: [u64; 6] = [
    0xfffffffffffffffd,
    0x00000000ffffffff,
    0x0000000000000000,
    0xffffffff00000001,
    0,
    0,
];
static P256_FIELD_SQRT_EXP: [u64; 6] = [
    0x0000000000000000,
    0x0000000040000000,
    0x4000000000000000,
    0x3fffffffc0000000,
    0,
    0,
];

static P384_FIELD_P: [u64; 6] = [
    0x00000000ffffffff,
    0xffffffff00000000,
    0xfffffffffffffffe,
    0xffffffffffffffff,
    0xffffffffffffffff,
    0xffffffffffffffff,
];
static P384_FIELD_R2: [u64; 6] = [
    0xfffffffe00000001,
    0x0000000200000000,
    0xfffffffe00000000,
    0x0000000200000000,
    0x0000000000000001,
    0x0000000000000000,
];
static P384_FIELD_ONE: [u64; 6] = [
    0xffffffff00000001,
    0x00000000ffffffff,
    0x0000000000000001,
    0,
    0,
    0,
];
static P384_FIELD_A: [u64; 6] = [
    17179869180,
    18446744056529682432,
    18446744073709551611,
    18446744073709551615,
    18446744073709551615,
    18446744073709551615,
];
static P384_FIELD_B: [u64; 6] = [
    581395848458481100,
    17809957346689692396,
    8643006485390950958,
    16372638458395724514,
    13126622871277412500,
    14774077593024970745,
];
static P384_GEN_X: [u64; 6] = [
    4454189113653900584,
    2369870743683386936,
    9771750146904378734,
    7229551204834152191,
    9308930686126579243,
    5564951339003155731,
];
static P384_GEN_Y: [u64; 6] = [
    2523209505731486974,
    11655219901025790380,
    10064955099576512592,
    14322381509056856025,
    15960759442596276288,
    3132442392059561449,
];
static P384_FIELD_INV_EXP: [u64; 6] = [
    0x00000000fffffffd,
    0xffffffff00000000,
    0xfffffffffffffffe,
    0xffffffffffffffff,
    0xffffffffffffffff,
    0xffffffffffffffff,
];
static P384_FIELD_SQRT_EXP: [u64; 6] = [
    0x0000000040000000,
    0xbfffffffc0000000,
    0xffffffffffffffff,
    0xffffffffffffffff,
    0xffffffffffffffff,
    0x3fffffffffffffff,
];

static P256_SCALAR_P: [u64; 6] = [
    0xf3b9cac2fc632551,
    0xbce6faada7179e84,
    0xffffffffffffffff,
    0xffffffff00000000,
    0,
    0,
];
static P256_SCALAR_R2: [u64; 6] = [
    0x83244c95be79eea2,
    0x4699799c49bd6fa6,
    0x2845b2392b6bec59,
    0x66e12d94f3d95620,
    0,
    0,
];
static P256_SCALAR_ONE: [u64; 6] = [
    0x0c46353d039cdaaf,
    0x4319055258e8617b,
    0x0000000000000000,
    0x00000000ffffffff,
    0,
    0,
];
static P256_SCALAR_INV_EXP: [u64; 6] = [
    0xf3b9cac2fc63254f,
    0xbce6faada7179e84,
    0xffffffffffffffff,
    0xffffffff00000000,
    0,
    0,
];

static P384_SCALAR_P: [u64; 6] = [
    0xecec196accc52973,
    0x581a0db248b0a77a,
    0xc7634d81f4372ddf,
    0xffffffffffffffff,
    0xffffffffffffffff,
    0xffffffffffffffff,
];
static P384_SCALAR_R2: [u64; 6] = [
    0x2d319b2419b409a9,
    0xff3d81e5df1aa419,
    0xbc3e483afcb82947,
    0xd40d49174aab1cc5,
    0x3fb05b7a28266895,
    0x0c84ee012b39bf21,
];
static P384_SCALAR_ONE: [u64; 6] = [
    0x1313e695333ad68d,
    0xa7e5f24db74f5885,
    0x389cb27e0bc8d220,
    0,
    0,
    0,
];
static P384_SCALAR_INV_EXP: [u64; 6] = [
    0xecec196accc52971,
    0x581a0db248b0a77a,
    0xc7634d81f4372ddf,
    0xffffffffffffffff,
    0xffffffffffffffff,
    0xffffffffffffffff,
];

pub(crate) fn curve_limbs(curve: Curve) -> usize {
    match curve {
        Curve::P256r1 => return 4,
        Curve::P384r1 => return 6,
    }
}

pub(crate) fn fe_size(curve: Curve) -> usize {
    match curve {
        Curve::P256r1 => return FE_SIZE_P256R1,
        Curve::P384r1 => return FE_SIZE_P384R1,
    }
}

pub(crate) fn sc_size(curve: Curve) -> usize {
    match curve {
        Curve::P256r1 => return SC_SIZE_P256R1,
        Curve::P384r1 => return SC_SIZE_P384R1,
    }
}

pub(crate) fn field_mod(curve: Curve) -> &'static [u64] {
    match curve {
        Curve::P256r1 => return &P256_FIELD_P[0..4],
        Curve::P384r1 => return &P384_FIELD_P[0..6],
    }
}

pub(crate) fn field_n0inv(curve: Curve) -> u64 {
    match curve {
        Curve::P256r1 => return 1,
        Curve::P384r1 => return 0x0000000100000001,
    }
}

pub(crate) fn field_r2(curve: Curve) -> &'static [u64] {
    match curve {
        Curve::P256r1 => return &P256_FIELD_R2[0..4],
        Curve::P384r1 => return &P384_FIELD_R2[0..6],
    }
}

pub(crate) fn field_one_const(curve: Curve) -> Field_Element {
    match curve {
        Curve::P256r1 => return P256_FIELD_ONE,
        Curve::P384r1 => return P384_FIELD_ONE,
    }
}

pub(crate) fn fe_a(curve: Curve) -> Field_Element {
    match curve {
        Curve::P256r1 => return P256_FIELD_A,
        Curve::P384r1 => return P384_FIELD_A,
    }
}

pub(crate) fn fe_b(curve: Curve) -> Field_Element {
    match curve {
        Curve::P256r1 => return P256_FIELD_B,
        Curve::P384r1 => return P384_FIELD_B,
    }
}

pub(crate) fn fe_gen_x(curve: Curve) -> Field_Element {
    match curve {
        Curve::P256r1 => return P256_GEN_X,
        Curve::P384r1 => return P384_GEN_X,
    }
}

pub(crate) fn fe_gen_y(curve: Curve) -> Field_Element {
    match curve {
        Curve::P256r1 => return P256_GEN_Y,
        Curve::P384r1 => return P384_GEN_Y,
    }
}

pub(crate) fn field_inv_exp(curve: Curve) -> [u64; 6] {
    match curve {
        Curve::P256r1 => return P256_FIELD_INV_EXP,
        Curve::P384r1 => return P384_FIELD_INV_EXP,
    }
}

pub(crate) fn field_sqrt_exp(curve: Curve) -> [u64; 6] {
    match curve {
        Curve::P256r1 => return P256_FIELD_SQRT_EXP,
        Curve::P384r1 => return P384_FIELD_SQRT_EXP,
    }
}

pub(crate) fn scalar_mod(curve: Curve) -> &'static [u64] {
    match curve {
        Curve::P256r1 => return &P256_SCALAR_P[0..4],
        Curve::P384r1 => return &P384_SCALAR_P[0..6],
    }
}

pub(crate) fn scalar_n0inv(curve: Curve) -> u64 {
    match curve {
        Curve::P256r1 => return 0xccd1c8aaee00bc4f,
        Curve::P384r1 => return 0x6ed46089e88fdc45,
    }
}

pub(crate) fn scalar_r2(curve: Curve) -> &'static [u64] {
    match curve {
        Curve::P256r1 => return &P256_SCALAR_R2[0..4],
        Curve::P384r1 => return &P384_SCALAR_R2[0..6],
    }
}

pub(crate) fn scalar_one_const(curve: Curve) -> Scalar {
    match curve {
        Curve::P256r1 => return P256_SCALAR_ONE,
        Curve::P384r1 => return P384_SCALAR_ONE,
    }
}

pub(crate) fn scalar_inv_exp(curve: Curve) -> [u64; 6] {
    match curve {
        Curve::P256r1 => return P256_SCALAR_INV_EXP,
        Curve::P384r1 => return P384_SCALAR_INV_EXP,
    }
}

pub(crate) fn fe_zero_value() -> Field_Element {
    return [0u64; 6];
}

pub(crate) fn fe_one_value(curve: Curve) -> Field_Element {
    return field_one_const(curve);
}

pub(crate) fn fe_set(a: &Field_Element) -> Field_Element {
    return *a;
}

pub(crate) fn fe_add(curve: Curve, a: &Field_Element, b: &Field_Element) -> Field_Element {
    let n: usize = curve_limbs(curve);
    let m: &[u64] = field_mod(curve);
    let mut out: [u64; 6] = [0u64; 6];
    mont::add_mod(&a[0..n], &b[0..n], m, &mut out[0..n]);
    return out;
}

pub(crate) fn fe_sub(curve: Curve, a: &Field_Element, b: &Field_Element) -> Field_Element {
    let n: usize = curve_limbs(curve);
    let m: &[u64] = field_mod(curve);
    let mut diff: [u64; 6] = [0u64; 6];
    let borrow: u64 = mont::sub_limbs(&a[0..n], &b[0..n], &mut diff[0..n]);
    let mut added: [u64; 6] = [0u64; 6];
    mont::add_limbs(&diff[0..n], m, &mut added[0..n]);
    let mut out: [u64; 6] = [0u64; 6];
    mont::select_limbs(&diff[0..n], &added[0..n], borrow, &mut out[0..n]);
    return out;
}

pub(crate) fn fe_negate(curve: Curve, a: &Field_Element) -> Field_Element {
    let zero: [u64; 6] = [0u64; 6];
    return fe_sub(curve, &zero, a);
}

pub(crate) fn fe_mul(curve: Curve, a: &Field_Element, b: &Field_Element) -> Field_Element {
    let n: usize = curve_limbs(curve);
    let m: &[u64] = field_mod(curve);
    let mut out: [u64; 6] = [0u64; 6];
    mont::mont_mul(&a[0..n], &b[0..n], m, field_n0inv(curve), &mut out[0..n]);
    return out;
}

pub(crate) fn fe_square(curve: Curve, a: &Field_Element) -> Field_Element {
    return fe_mul(curve, a, a);
}

pub(crate) fn fe_cond_select(
    curve: Curve,
    a: &Field_Element,
    b: &Field_Element,
    ctrl: i32,
) -> Field_Element {
    let n: usize = curve_limbs(curve);
    let mut out: [u64; 6] = [0u64; 6];
    let c: u64 = ctrl as u64;
    mont::select_limbs(&a[0..n], &b[0..n], c, &mut out[0..n]);
    return out;
}

pub(crate) fn fe_equal(curve: Curve, a: &Field_Element, b: &Field_Element) -> i32 {
    let n: usize = curve_limbs(curve);
    return mont::limbs_equal_i32(&a[0..n], &b[0..n]);
}

pub(crate) fn fe_non_zero(curve: Curve, a: &Field_Element) -> u64 {
    let n: usize = curve_limbs(curve);
    return mont::limbs_non_zero(&a[0..n]);
}

pub(crate) fn fe_is_zero(curve: Curve, a: &Field_Element) -> i32 {
    let q: u64 = fe_non_zero(curve, a);
    let neq: u64 = (q | q.wrapping_neg()) >> 63;
    return (neq ^ 1) as i32;
}

pub(crate) fn fe_is_odd(curve: Curve, a: &Field_Element) -> i32 {
    let n: usize = curve_limbs(curve);
    let m: &[u64] = field_mod(curve);
    let mut tmp: [u64; 6] = [0u64; 6];
    mont::from_montgomery(&a[0..n], m, field_n0inv(curve), &mut tmp[0..n]);
    return (tmp[0] & 1) as i32;
}

pub(crate) fn fe_from_montgomery(curve: Curve, a: &Field_Element) -> Field_Element {
    let n: usize = curve_limbs(curve);
    let m: &[u64] = field_mod(curve);
    let mut out: [u64; 6] = [0u64; 6];
    mont::from_montgomery(&a[0..n], m, field_n0inv(curve), &mut out[0..n]);
    return out;
}

pub(crate) fn fe_to_montgomery(curve: Curve, a: &Field_Element) -> Field_Element {
    let n: usize = curve_limbs(curve);
    let m: &[u64] = field_mod(curve);
    let mut out: [u64; 6] = [0u64; 6];
    mont::to_montgomery(
        &a[0..n],
        field_r2(curve),
        m,
        field_n0inv(curve),
        &mut out[0..n],
    );
    return out;
}

pub(crate) fn fe_from_bytes(curve: Curve, out1: &mut Field_Element, arg1: &[u8]) -> bool {
    let n: usize = curve_limbs(curve);
    assert!(
        arg1.len() == n * 8,
        "weierstrass: invalid field element size"
    );
    let m: &[u64] = field_mod(curve);
    let mut tmp: [u64; 6] = [0u64; 6];
    mont::parse_be_limbs(arg1, &mut tmp[0..n]);
    if !mont::limbs_lt(&tmp[0..n], m) {
        return false;
    }
    let mont_val: Field_Element = fe_to_montgomery(curve, &tmp);
    *out1 = mont_val;
    return true;
}

pub(crate) fn fe_to_bytes(curve: Curve, out1: &mut [u8], arg1: &Field_Element) {
    let n: usize = curve_limbs(curve);
    assert!(
        out1.len() == n * 8,
        "weierstrass: invalid field output size"
    );
    let tmp: Field_Element = fe_from_montgomery(curve, arg1);
    mont::write_be_limbs(out1, &tmp[0..n]);
    return;
}

pub(crate) fn fe_pow(curve: Curve, base: &Field_Element, exp: &[u64; 6]) -> Field_Element {
    let n: usize = curve_limbs(curve);
    let mut result: Field_Element = fe_one_value(curve);
    let mut bit: i32 = (n * 64 - 1) as i32;
    while bit >= 0 {
        let limb: usize = (bit / 64) as usize;
        let shift: u32 = (bit % 64) as u32;
        result = fe_square(curve, &result);
        if ((exp[limb] >> shift) & 1) != 0 {
            result = fe_mul(curve, &result, base);
        }
        bit -= 1;
    }
    return result;
}

pub(crate) fn fe_inv(curve: Curve, a: &Field_Element) -> Field_Element {
    let exp: [u64; 6] = field_inv_exp(curve);
    return fe_pow(curve, a, &exp);
}

pub(crate) fn fe_sqrt(curve: Curve, out1: &mut Field_Element, arg1: &Field_Element) -> i32 {
    let base: Field_Element = *arg1;
    let exp: [u64; 6] = field_sqrt_exp(curve);
    let candidate: Field_Element = fe_pow(curve, &base, &exp);
    let check: Field_Element = fe_square(curve, &candidate);
    let is_valid: i32 = fe_equal(curve, &check, &base);
    let zero: Field_Element = fe_zero_value();
    *out1 = fe_cond_select(curve, &zero, &candidate, is_valid);
    return is_valid;
}

pub(crate) fn sc_zero_value() -> Scalar {
    return [0u64; 6];
}

pub(crate) fn sc_one_value(curve: Curve) -> Scalar {
    return scalar_one_const(curve);
}

pub(crate) fn sc_set(a: &Scalar) -> Scalar {
    return *a;
}

pub(crate) fn sc_add(curve: Curve, a: &Scalar, b: &Scalar) -> Scalar {
    let n: usize = curve_limbs(curve);
    let m: &[u64] = scalar_mod(curve);
    let mut out: [u64; 6] = [0u64; 6];
    mont::add_mod(&a[0..n], &b[0..n], m, &mut out[0..n]);
    return out;
}

pub(crate) fn sc_sub(curve: Curve, a: &Scalar, b: &Scalar) -> Scalar {
    let n: usize = curve_limbs(curve);
    let m: &[u64] = scalar_mod(curve);
    let mut diff: [u64; 6] = [0u64; 6];
    let borrow: u64 = mont::sub_limbs(&a[0..n], &b[0..n], &mut diff[0..n]);
    let mut added: [u64; 6] = [0u64; 6];
    mont::add_limbs(&diff[0..n], m, &mut added[0..n]);
    let mut out: [u64; 6] = [0u64; 6];
    mont::select_limbs(&diff[0..n], &added[0..n], borrow, &mut out[0..n]);
    return out;
}

pub(crate) fn sc_negate(curve: Curve, a: &Scalar) -> Scalar {
    let zero: Scalar = sc_zero_value();
    return sc_sub(curve, &zero, a);
}

pub(crate) fn sc_mul(curve: Curve, a: &Scalar, b: &Scalar) -> Scalar {
    let n: usize = curve_limbs(curve);
    let m: &[u64] = scalar_mod(curve);
    let mut out: [u64; 6] = [0u64; 6];
    mont::mont_mul(&a[0..n], &b[0..n], m, scalar_n0inv(curve), &mut out[0..n]);
    return out;
}

pub(crate) fn sc_square(curve: Curve, a: &Scalar) -> Scalar {
    return sc_mul(curve, a, a);
}

pub(crate) fn sc_inv(curve: Curve, a: &Scalar) -> Scalar {
    let n: usize = curve_limbs(curve);
    let exp: [u64; 6] = scalar_inv_exp(curve);
    let mut result: Scalar = sc_one_value(curve);
    let mut bit: i32 = (n * 64 - 1) as i32;
    while bit >= 0 {
        let limb: usize = (bit / 64) as usize;
        let shift: u32 = (bit % 64) as u32;
        result = sc_mul(curve, &result, &result);
        if ((exp[limb] >> shift) & 1) != 0 {
            result = sc_mul(curve, &result, a);
        }
        bit -= 1;
    }
    return result;
}

pub(crate) fn sc_is_zero(curve: Curve, a: &Scalar) -> i32 {
    let n: usize = curve_limbs(curve);
    let q: u64 = mont::limbs_non_zero(&a[0..n]);
    let neq: u64 = (q | q.wrapping_neg()) >> 63;
    return (neq ^ 1) as i32;
}

pub(crate) fn sc_equal(curve: Curve, a: &Scalar, b: &Scalar) -> i32 {
    let n: usize = curve_limbs(curve);
    return mont::limbs_equal_i32(&a[0..n], &b[0..n]);
}

pub(crate) fn sc_from_bytes(curve: Curve, out1: &mut Scalar, arg1: &[u8]) -> bool {
    assert!(arg1.len() <= 64, "weierstrass: invalid scalar input buffer");
    let n: usize = curve_limbs(curve);
    let m: &[u64] = scalar_mod(curve);
    let mod_bytes: usize = n * 8;

    let mut reduced: [u64; 6] = [0u64; 6];
    mont::reduce_mod_be(arg1, m, &mut reduced[0..n]);

    let mut did_reduce: bool = false;
    if arg1.len() > mod_bytes {
        did_reduce = true;
    } else if arg1.len() == mod_bytes {
        did_reduce = !mont::bytes_lt_mod_be(arg1, m);
    }

    let mut out: [u64; 6] = [0u64; 6];
    mont::to_montgomery(
        &reduced[0..n],
        scalar_r2(curve),
        m,
        scalar_n0inv(curve),
        &mut out[0..n],
    );
    *out1 = out;
    return did_reduce;
}

pub(crate) fn sc_bytes(curve: Curve, out1: &mut [u8], arg1: &Scalar) {
    let n: usize = curve_limbs(curve);
    assert!(
        out1.len() == n * 8,
        "weierstrass: invalid scalar output size"
    );
    let m: &[u64] = scalar_mod(curve);
    let mut tmp: [u64; 6] = [0u64; 6];
    mont::from_montgomery(&arg1[0..n], m, scalar_n0inv(curve), &mut tmp[0..n]);
    mont::write_be_limbs(out1, &tmp[0..n]);
    return;
}

pub(crate) fn sc_set_random(curve: Curve, sc: &mut Scalar) {
    let mut done: bool = false;
    while !done {
        let mut b: [u8; 48] = [0u8; 48];
        let ok: bool = crate::rand_bytes(&mut b);
        if !ok {
            panic!("weierstrass: entropy source required");
        }
        let did_reduce: bool = sc_from_bytes(curve, sc, &b);
        let zero: bool = sc_is_zero(curve, sc) == 1;
        match curve {
            Curve::P256r1 => {
                if !zero {
                    done = true;
                }
            }
            Curve::P384r1 => {
                if !did_reduce && !zero {
                    done = true;
                }
            }
        }
    }
    return;
}

/// A projective point (X:Y:Z) on a short Weierstrass curve.
#[derive(Clone, Copy, Default)]
pub struct Point {
    pub x: Field_Element,
    pub y: Field_Element,
    pub z: Field_Element,
}

pub(crate) fn pt_identity_value(curve: Curve) -> Point {
    return Point {
        x: fe_zero_value(),
        y: fe_one_value(curve),
        z: fe_zero_value(),
    };
}

pub(crate) fn pt_generator_value(curve: Curve) -> Point {
    return Point {
        x: fe_gen_x(curve),
        y: fe_gen_y(curve),
        z: fe_one_value(curve),
    };
}

pub(crate) fn pt_set(p: &mut Point, q: &Point) {
    *p = *q;
    return;
}

pub(crate) fn pt_identity(curve: Curve, p: &mut Point) {
    *p = pt_identity_value(curve);
    return;
}

pub(crate) fn pt_generator(curve: Curve, p: &mut Point) {
    *p = pt_generator_value(curve);
    return;
}

pub(crate) fn pt_clear(p: &mut Point) {
    *p = Point::default();
    return;
}

pub(crate) fn pt_cond_select(curve: Curve, p: &mut Point, a: &Point, b: &Point, ctrl: i32) {
    let av: Point = *a;
    let bv: Point = *b;
    p.x = fe_cond_select(curve, &av.x, &bv.x, ctrl);
    p.y = fe_cond_select(curve, &av.y, &bv.y, ctrl);
    p.z = fe_cond_select(curve, &av.z, &bv.z, ctrl);
    return;
}

pub(crate) fn pt_negate(curve: Curve, p: &mut Point, a: &Point) {
    let av: Point = *a;
    p.x = av.x;
    p.y = fe_negate(curve, &av.y);
    p.z = av.z;
    return;
}

pub(crate) fn pt_is_identity(curve: Curve, p: &Point) -> i32 {
    return fe_is_zero(curve, &p.z);
}

pub(crate) fn pt_is_y_odd(curve: Curve, p: &Point) -> i32 {
    let mut tmp: Point = *p;
    let src: Point = *p;
    pt_rescale(curve, &mut tmp, &src);
    return fe_is_odd(curve, &tmp.y);
}

pub(crate) fn pt_equal(curve: Curve, a: &Point, b: &Point) -> i32 {
    let x1z2: Field_Element = fe_mul(curve, &a.x, &b.z);
    let x2z1: Field_Element = fe_mul(curve, &b.x, &a.z);
    let y1z2: Field_Element = fe_mul(curve, &a.y, &b.z);
    let y2z1: Field_Element = fe_mul(curve, &b.y, &a.z);
    return fe_equal(curve, &x1z2, &x2z1) & fe_equal(curve, &y1z2, &y2z1);
}

pub(crate) fn pt_rescale(curve: Curve, p: &mut Point, a: &Point) {
    let av: Point = *a;
    let was_identity: i32 = pt_is_identity(curve, &av);
    let z_inv: Field_Element = fe_inv(curve, &av.z);
    let x_aff: Field_Element = fe_mul(curve, &av.x, &z_inv);
    let y_aff: Field_Element = fe_mul(curve, &av.y, &z_inv);
    let z_one: Field_Element = fe_one_value(curve);
    let res: Point = Point {
        x: x_aff,
        y: y_aff,
        z: z_one,
    };
    let ident: Point = pt_identity_value(curve);
    let mut out: Point = res;
    pt_cond_select(curve, &mut out, &res, &ident, was_identity);
    *p = out;
    return;
}

pub(crate) fn pt_add(curve: Curve, p: &mut Point, a: &Point, b: &Point) {
    // Algorithm 4 from "Complete addition formulas for prime order elliptic curves" (Renes, Costello, Batina), specialized for a = -3.
    let av: Point = *a;
    let bv: Point = *b;
    let x1: Field_Element = av.x;
    let y1: Field_Element = av.y;
    let z1: Field_Element = av.z;
    let x2: Field_Element = bv.x;
    let y2: Field_Element = bv.y;
    let z2: Field_Element = bv.z;
    let b_fe: Field_Element = fe_b(curve);

    let t0: Field_Element = fe_mul(curve, &x1, &x2);
    let t1a: Field_Element = fe_mul(curve, &y1, &y2);
    let t2: Field_Element = fe_mul(curve, &z1, &z2);

    let t3a: Field_Element = fe_add(curve, &x1, &y1);
    let t4a: Field_Element = fe_add(curve, &x2, &y2);
    let t3b: Field_Element = fe_mul(curve, &t3a, &t4a);

    let t4b: Field_Element = fe_add(curve, &t0, &t1a);
    let t3c: Field_Element = fe_sub(curve, &t3b, &t4b);
    let t4c: Field_Element = fe_add(curve, &y1, &z1);

    let x3a: Field_Element = fe_add(curve, &y2, &z2);
    let t4d: Field_Element = fe_mul(curve, &t4c, &x3a);
    let x3b: Field_Element = fe_add(curve, &t1a, &t2);

    let t4e: Field_Element = fe_sub(curve, &t4d, &x3b);
    let x3c: Field_Element = fe_add(curve, &x1, &z1);
    let y3a: Field_Element = fe_add(curve, &x2, &z2);

    let x3d: Field_Element = fe_mul(curve, &x3c, &y3a);
    let y3b: Field_Element = fe_add(curve, &t0, &t2);
    let y3c: Field_Element = fe_sub(curve, &x3d, &y3b);

    let z3a: Field_Element = fe_mul(curve, &b_fe, &t2);
    let x3e: Field_Element = fe_sub(curve, &y3c, &z3a);
    let z3b: Field_Element = fe_add(curve, &x3e, &x3e);

    let x3f: Field_Element = fe_add(curve, &x3e, &z3b);
    let z3c: Field_Element = fe_sub(curve, &t1a, &x3f);
    let x3g: Field_Element = fe_add(curve, &t1a, &x3f);

    let y3d: Field_Element = fe_mul(curve, &b_fe, &y3c);
    let t1b: Field_Element = fe_add(curve, &t2, &t2);
    let t2a: Field_Element = fe_add(curve, &t1b, &t2);

    let y3e: Field_Element = fe_sub(curve, &y3d, &t2a);
    let y3f: Field_Element = fe_sub(curve, &y3e, &t0);
    let t1c: Field_Element = fe_add(curve, &y3f, &y3f);

    let y3g: Field_Element = fe_add(curve, &t1c, &y3f);
    let t1d: Field_Element = fe_add(curve, &t0, &t0);
    let t0a: Field_Element = fe_add(curve, &t1d, &t0);

    let t0b: Field_Element = fe_sub(curve, &t0a, &t2a);
    let t1e: Field_Element = fe_mul(curve, &t4e, &y3g);
    let t2b: Field_Element = fe_mul(curve, &t0b, &y3g);

    let y3h: Field_Element = fe_mul(curve, &x3g, &z3c);
    let y3i: Field_Element = fe_add(curve, &y3h, &t2b);
    let x3h: Field_Element = fe_mul(curve, &t3c, &x3g);

    let x3i: Field_Element = fe_sub(curve, &x3h, &t1e);
    let z3d: Field_Element = fe_mul(curve, &t4e, &z3c);
    let t1f: Field_Element = fe_mul(curve, &t3c, &t0b);
    let z3e: Field_Element = fe_add(curve, &z3d, &t1f);

    p.x = x3i;
    p.y = y3i;
    p.z = z3e;
    return;
}

pub(crate) fn pt_double(curve: Curve, p: &mut Point, a: &Point) {
    // Algorithm 6 from "Complete addition formulas for prime order elliptic curves" (Renes, Costello, Batina), specialized for a = -3.
    let av: Point = *a;
    let x: Field_Element = av.x;
    let y: Field_Element = av.y;
    let z: Field_Element = av.z;
    let b_fe: Field_Element = fe_b(curve);

    let t0a: Field_Element = fe_square(curve, &x);
    let t1a: Field_Element = fe_square(curve, &y);
    let t2a: Field_Element = fe_square(curve, &z);

    let t3a: Field_Element = fe_mul(curve, &x, &y);
    let t3b: Field_Element = fe_add(curve, &t3a, &t3a);
    let z3a: Field_Element = fe_mul(curve, &x, &z);

    let z3b: Field_Element = fe_add(curve, &z3a, &z3a);
    let y3a: Field_Element = fe_mul(curve, &b_fe, &t2a);
    let y3b: Field_Element = fe_sub(curve, &y3a, &z3b);

    let x3a: Field_Element = fe_add(curve, &y3b, &y3b);
    let y3c: Field_Element = fe_add(curve, &x3a, &y3b);
    let x3b: Field_Element = fe_sub(curve, &t1a, &y3c);

    let y3d: Field_Element = fe_add(curve, &t1a, &y3c);
    let y3e: Field_Element = fe_mul(curve, &x3b, &y3d);
    let x3c: Field_Element = fe_mul(curve, &x3b, &t3b);

    let t3c: Field_Element = fe_add(curve, &t2a, &t2a);
    let t2b: Field_Element = fe_add(curve, &t2a, &t3c);
    let z3c: Field_Element = fe_mul(curve, &b_fe, &z3b);

    let z3d: Field_Element = fe_sub(curve, &z3c, &t2b);
    let z3e: Field_Element = fe_sub(curve, &z3d, &t0a);
    let t3d: Field_Element = fe_add(curve, &z3e, &z3e);

    let z3f: Field_Element = fe_add(curve, &z3e, &t3d);
    let t3e: Field_Element = fe_add(curve, &t0a, &t0a);
    let t0b: Field_Element = fe_add(curve, &t3e, &t0a);

    let t0c: Field_Element = fe_sub(curve, &t0b, &t2b);
    let t0d: Field_Element = fe_mul(curve, &t0c, &z3f);
    let y3f: Field_Element = fe_add(curve, &y3e, &t0d);

    let t0e: Field_Element = fe_mul(curve, &y, &z);
    let t0f: Field_Element = fe_add(curve, &t0e, &t0e);
    let z3g: Field_Element = fe_mul(curve, &t0f, &z3f);

    let x3d: Field_Element = fe_sub(curve, &x3c, &z3g);
    let z3h: Field_Element = fe_mul(curve, &t0f, &t1a);
    let z3i: Field_Element = fe_add(curve, &z3h, &z3h);
    let z3j: Field_Element = fe_add(curve, &z3i, &z3i);

    p.x = x3d;
    p.y = y3f;
    p.z = z3j;
    return;
}

pub(crate) fn set_yy_candidate(curve: Curve, x: &Field_Element) -> Field_Element {
    let x2: Field_Element = fe_square(curve, x);
    let rhs0: Field_Element = fe_mul(curve, &x2, x);
    let a_fe: Field_Element = fe_a(curve);
    let ax: Field_Element = fe_mul(curve, &a_fe, x);
    let rhs: Field_Element = fe_add(curve, &rhs0, &ax);
    let b_fe: Field_Element = fe_b(curve);
    return fe_add(curve, &rhs, &b_fe);
}

pub(crate) fn is_on_curve(curve: Curve, x: &Field_Element, y: &Field_Element) -> bool {
    let maybe_yy: Field_Element = set_yy_candidate(curve, x);
    let yy: Field_Element = fe_square(curve, y);
    return fe_equal(curve, &maybe_yy, &yy) == 1;
}

pub(crate) fn pt_set_xy_bytes(curve: Curve, p: &mut Point, x_raw: &[u8], y_raw: &[u8]) -> bool {
    let fe_sz: usize = fe_size(curve);
    if x_raw.len() != fe_sz || y_raw.len() != fe_sz {
        return false;
    }
    let mut x: Field_Element = fe_zero_value();
    let mut y: Field_Element = fe_zero_value();
    if !fe_from_bytes(curve, &mut x, x_raw) {
        return false;
    }
    if !fe_from_bytes(curve, &mut y, y_raw) {
        return false;
    }
    if !is_on_curve(curve, &x, &y) {
        return false;
    }
    p.x = x;
    p.y = y;
    p.z = fe_one_value(curve);
    return true;
}

pub(crate) fn pt_set_x_bytes(curve: Curve, p: &mut Point, x_raw: &[u8], y_is_odd: i32) -> bool {
    let fe_sz: usize = fe_size(curve);
    if x_raw.len() != fe_sz {
        return false;
    }
    let mut x: Field_Element = fe_zero_value();
    if !fe_from_bytes(curve, &mut x, x_raw) {
        return false;
    }
    let yy: Field_Element = set_yy_candidate(curve, &x);
    let mut y: Field_Element = fe_zero_value();
    if fe_sqrt(curve, &mut y, &yy) != 1 {
        return false;
    }
    let y_neg: Field_Element = fe_negate(curve, &y);
    let parity_neq: i32 = (y_is_odd ^ fe_is_odd(curve, &y)) & 1;
    p.x = x;
    p.y = fe_cond_select(curve, &y, &y_neg, parity_neq);
    p.z = fe_one_value(curve);
    return true;
}

pub(crate) fn pt_bytes(curve: Curve, x: &mut [u8], y: &mut [u8], p: &Point) -> bool {
    let fe_sz: usize = fe_size(curve);
    if pt_is_identity(curve, p) == 1 {
        return false;
    }
    let mut affine: Point = *p;
    let src: Point = *p;
    pt_rescale(curve, &mut affine, &src);

    if x.len() == 0 {
    } else if x.len() == fe_sz {
        fe_to_bytes(curve, x, &affine.x);
    } else {
        panic!("weierstrass: invalid x buffer");
    }
    if y.len() == 0 {
    } else if y.len() == fe_sz {
        fe_to_bytes(curve, y, &affine.y);
    } else {
        panic!("weierstrass: invalid y buffer");
    }
    return true;
}

pub(crate) fn pt_set_sec_bytes(curve: Curve, p: &mut Point, b: &[u8]) -> bool {
    let fe_sz: usize = fe_size(curve);
    let b_len: usize = b.len();
    if b_len < 1 {
        return false;
    }
    match b[0] {
        SEC_PREFIX_IDENTITY => {
            if b_len != 1 {
                return false;
            }
            pt_identity(curve, p);
            return true;
        }
        SEC_PREFIX_COMPRESSED_EVEN => {
            if b_len != 1 + fe_sz {
                return false;
            }
            return pt_set_x_bytes(curve, p, &b[1..], 0);
        }
        SEC_PREFIX_COMPRESSED_ODD => {
            if b_len != 1 + fe_sz {
                return false;
            }
            return pt_set_x_bytes(curve, p, &b[1..], 1);
        }
        SEC_PREFIX_UNCOMPRESSED => {
            if b_len != 1 + 2 * fe_sz {
                return false;
            }
            let x_raw: &[u8] = &b[1..1 + fe_sz];
            let y_raw: &[u8] = &b[1 + fe_sz..];
            return pt_set_xy_bytes(curve, p, x_raw, y_raw);
        }
        _ => return false,
    }
}

pub(crate) fn pt_sec_bytes(curve: Curve, b: &mut [u8], p: &Point, compressed: bool) -> bool {
    let fe_sz: usize = fe_size(curve);
    let b_len: usize = b.len();
    if pt_is_identity(curve, p) == 1 {
        if b_len != 1 {
            return false;
        }
        b[0] = SEC_PREFIX_IDENTITY;
        return true;
    }

    let mut affine: Point = *p;
    let src: Point = *p;
    pt_rescale(curve, &mut affine, &src);
    let mut x_buf: [u8; FE_SIZE_P384R1] = [0u8; FE_SIZE_P384R1];
    let mut y_buf: [u8; FE_SIZE_P384R1] = [0u8; FE_SIZE_P384R1];
    fe_to_bytes(curve, &mut x_buf[0..fe_sz], &affine.x);
    fe_to_bytes(curve, &mut y_buf[0..fe_sz], &affine.y);

    if compressed {
        if b_len != 1 + fe_sz {
            return false;
        }
        let y_is_odd: u8 = y_buf[fe_sz - 1] & 1;
        b[0] = SEC_PREFIX_COMPRESSED_EVEN + y_is_odd;
        let mut i: usize = 0;
        while i < fe_sz {
            b[1 + i] = x_buf[i];
            i += 1;
        }
        return true;
    }

    if b_len != 1 + 2 * fe_sz {
        return false;
    }
    b[0] = SEC_PREFIX_UNCOMPRESSED;
    let mut i: usize = 0;
    while i < fe_sz {
        b[1 + i] = x_buf[i];
        b[1 + fe_sz + i] = y_buf[i];
        i += 1;
    }
    return true;
}

pub(crate) fn subtle_eq_u64(a: u64, b: u64) -> i32 {
    let q: u64 = a ^ b;
    let neq: u64 = (q | q.wrapping_neg()) >> 63;
    return (neq ^ 1) as i32;
}

type Multiply_Table = [Point; 15];

pub(crate) fn mul_tbl_set(curve: Curve, point: &Point) -> Multiply_Table {
    let mut tbl: Multiply_Table = [Point::default(); 15];
    let p0: Point = *point;
    let mut tmp: Point = p0;
    tbl[0] = tmp;
    let mut i: usize = 1;
    while i < 15 {
        let prev: Point = tmp;
        pt_add(curve, &mut tmp, &prev, &p0);
        tbl[i] = tmp;
        i += 1;
    }
    return tbl;
}

pub(crate) fn mul_tbl_lookup_add(
    curve: Curve,
    point: &mut Point,
    tbl: &Multiply_Table,
    idx: u64,
    unsafe_is_vartime: bool,
) {
    if unsafe_is_vartime {
        if idx != 0 {
            let addend: Point = tbl[(idx - 1) as usize];
            let current: Point = *point;
            pt_add(curve, point, &current, &addend);
        }
        return;
    }

    let mut tmp: Point = pt_identity_value(curve);
    let mut i: u64 = 1;
    while i < 16 {
        let ctrl: i32 = subtle_eq_u64(i, idx);
        let addend: Point = tbl[(i - 1) as usize];
        let old_tmp: Point = tmp;
        pt_cond_select(curve, &mut tmp, &old_tmp, &addend, ctrl);
        i += 1;
    }
    let current: Point = *point;
    pt_add(curve, point, &current, &tmp);
    return;
}

pub(crate) fn pt_scalar_mul_bytes(
    curve: Curve,
    p: &mut Point,
    a: &Point,
    sc: &[u8],
    unsafe_is_vartime: bool,
) {
    let sc_sz: usize = sc_size(curve);
    assert!(sc.len() == sc_sz, "weierstrass: invalid scalar size");
    let a_copy: Point = *a;
    let p_tbl: Multiply_Table = mul_tbl_set(curve, &a_copy);
    let mut q: Point = pt_identity_value(curve);

    let mut i: usize = 0;
    while i < sc.len() {
        let limb_byte: u8 = sc[i];
        let hi: u64 = ((limb_byte >> 4) & 0x0f) as u64;
        let lo: u64 = (limb_byte & 0x0f) as u64;

        if i != 0 {
            let q1: Point = q;
            pt_double(curve, &mut q, &q1);
            let q2: Point = q;
            pt_double(curve, &mut q, &q2);
            let q3: Point = q;
            pt_double(curve, &mut q, &q3);
            let q4: Point = q;
            pt_double(curve, &mut q, &q4);
        }
        mul_tbl_lookup_add(curve, &mut q, &p_tbl, hi, unsafe_is_vartime);

        let q5: Point = q;
        pt_double(curve, &mut q, &q5);
        let q6: Point = q;
        pt_double(curve, &mut q, &q6);
        let q7: Point = q;
        pt_double(curve, &mut q, &q7);
        let q8: Point = q;
        pt_double(curve, &mut q, &q8);
        mul_tbl_lookup_add(curve, &mut q, &p_tbl, lo, unsafe_is_vartime);
        i += 1;
    }
    pt_set(p, &q);
    return;
}

pub(crate) fn pt_scalar_mul(
    curve: Curve,
    p: &mut Point,
    a: &Point,
    sc: &Scalar,
    unsafe_is_vartime: bool,
) {
    let sc_sz: usize = sc_size(curve);
    let mut b: [u8; SC_SIZE_MAX] = [0u8; SC_SIZE_MAX];
    sc_bytes(curve, &mut b[0..sc_sz], sc);
    pt_scalar_mul_bytes(curve, p, a, &b[0..sc_sz], unsafe_is_vartime);
    return;
}

pub(crate) fn pt_scalar_mul_generator(
    curve: Curve,
    p: &mut Point,
    sc: &Scalar,
    unsafe_is_vartime: bool,
) {
    let g: Point = pt_generator_value(curve);
    pt_scalar_mul(curve, p, &g, sc, unsafe_is_vartime);
    return;
}
