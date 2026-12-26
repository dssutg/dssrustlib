// Field operations are value-returning safe Rust wrappers over the inlined fiat-crypto field modules.

use crate::field_p384r1 as field;
use crate::field_scalarp384r1 as scalarf;
use crate::rng;
use crate::subtle;

/// FE_SIZE is the field element size in bytes.
pub(crate) const FE_SIZE: usize = 48;
/// SC_SIZE is the scalar size in bytes.
pub(crate) const SC_SIZE: usize = 48;
/// SEC_PREFIX_UNCOMPRESSED is the SEC1 uncompressed point prefix.
pub(crate) const SEC_PREFIX_UNCOMPRESSED: u8 = 0x04;
const SEC_PREFIX_IDENTITY: u8 = 0x00;
const SEC_PREFIX_COMPRESSED_EVEN: u8 = 0x02;
const SEC_PREFIX_COMPRESSED_ODD: u8 = 0x03;

/// Field_Element is a Montgomery-domain field element.
pub(crate) type Field_Element = field::Montgomery_Domain_Field_Element;
/// Scalar is a Montgomery-domain scalar.
pub(crate) type Scalar = scalarf::Montgomery_Domain_Field_Element;

const FE_A: Field_Element = [
    17179869180,
    18446744056529682432,
    18446744073709551611,
    18446744073709551615,
    18446744073709551615,
    18446744073709551615,
];
const FE_B: Field_Element = [
    581395848458481100,
    17809957346689692396,
    8643006485390950958,
    16372638458395724514,
    13126622871277412500,
    14774077593024970745,
];
const FE_GEN_X: Field_Element = [
    4454189113653900584,
    2369870743683386936,
    9771750146904378734,
    7229551204834152191,
    9308930686126579243,
    5564951339003155731,
];
const FE_GEN_Y: Field_Element = [
    2523209505731486974,
    11655219901025790380,
    10064955099576512592,
    14322381509056856025,
    15960759442596276288,
    3132442392059561449,
];

/// Point is a projective short-Weierstrass point.
#[derive(Clone, Copy)]
pub(crate) struct Point {
    /// x is the projective X coordinate.
    pub(crate) x: Field_Element,
    /// y is the projective Y coordinate.
    pub(crate) y: Field_Element,
    /// z is the projective Z coordinate (zero means the identity).
    pub(crate) z: Field_Element,
}

impl Default for Point {
    fn default() -> Point {
        return Point {
            x: [0u64; 6],
            y: [0u64; 6],
            z: [0u64; 6],
        };
    }
}

fn fe_a_value() -> Field_Element {
    return FE_A;
}

fn fe_b_value() -> Field_Element {
    return FE_B;
}

/// fe_a writes the curve coefficient a.
pub(crate) fn fe_a(out1: &mut Field_Element) {
    *out1 = FE_A;
    return;
}

/// fe_b writes the curve coefficient b.
pub(crate) fn fe_b(out1: &mut Field_Element) {
    *out1 = FE_B;
    return;
}

/// fe_gen_x writes the generator x coordinate.
pub(crate) fn fe_gen_x(out1: &mut Field_Element) {
    *out1 = FE_GEN_X;
    return;
}

/// fe_gen_y writes the generator y coordinate.
pub(crate) fn fe_gen_y(out1: &mut Field_Element) {
    *out1 = FE_GEN_Y;
    return;
}

/// fe_clear clears a field element.
pub(crate) fn fe_clear(out1: &mut Field_Element) {
    field::fe_clear_value(out1);
    return;
}

/// fe_zero writes zero.
pub(crate) fn fe_zero(out1: &mut Field_Element) {
    *out1 = field::fe_zero();
    return;
}

/// fe_one writes the multiplicative identity.
pub(crate) fn fe_one(out1: &mut Field_Element) {
    *out1 = field::fe_one();
    return;
}

/// fe_set copies arg1 into out1.
pub(crate) fn fe_set(out1: &mut Field_Element, arg1: &Field_Element) {
    *out1 = *arg1;
    return;
}

/// fe_bytes writes the big-endian canonical encoding of arg1 into out1.
pub(crate) fn fe_bytes(out1: &mut [u8], arg1: &Field_Element) {
    assert!(out1.len() == FE_SIZE, "p384r1: invalid fe output buffer");
    let b = field::fe_to_bytes(arg1);
    let mut i: usize = 0;
    while i < FE_SIZE {
        out1[i] = b[i];
        i += 1;
    }
    return;
}

/// fe_set_bytes decodes a canonical big-endian field element into out1.
pub(crate) fn fe_set_bytes(out1: &mut Field_Element, arg1: &[u8]) -> bool {
    let res = field::fe_from_bytes(arg1, false);
    match res {
        Some(v) => {
            *out1 = v;
            return true;
        }
        None => {
            return false;
        }
    }
}

/// fe_add writes arg1 + arg2.
pub(crate) fn fe_add(out1: &mut Field_Element, arg1: &Field_Element, arg2: &Field_Element) {
    *out1 = field::fe_add(arg1, arg2);
    return;
}

/// fe_sub writes arg1 - arg2.
pub(crate) fn fe_sub(out1: &mut Field_Element, arg1: &Field_Element, arg2: &Field_Element) {
    *out1 = field::fe_sub(arg1, arg2);
    return;
}

/// fe_negate writes -arg1.
pub(crate) fn fe_negate(out1: &mut Field_Element, arg1: &Field_Element) {
    *out1 = field::fe_opp(arg1);
    return;
}

/// fe_mul writes arg1 * arg2.
pub(crate) fn fe_mul(out1: &mut Field_Element, arg1: &Field_Element, arg2: &Field_Element) {
    *out1 = field::fe_mul(arg1, arg2);
    return;
}

/// fe_square writes arg1^2.
pub(crate) fn fe_square(out1: &mut Field_Element, arg1: &Field_Element) {
    *out1 = field::fe_square(arg1);
    return;
}

/// fe_inv writes arg1^(-1).
pub(crate) fn fe_inv(out1: &mut Field_Element, arg1: &Field_Element) {
    *out1 = field::fe_inv(arg1);
    return;
}

/// fe_sqrt computes a square root and returns 1 if arg1 is a quadratic residue, 0 otherwise.
pub(crate) fn fe_sqrt(out1: &mut Field_Element, arg1: &Field_Element) -> i32 {
    let res = field::fe_sqrt(arg1);
    *out1 = res.0;
    return res.1;
}

/// fe_equal returns 1 if and only if arg1 == arg2.
pub(crate) fn fe_equal(arg1: &Field_Element, arg2: &Field_Element) -> i32 {
    return field::fe_equal(arg1, arg2);
}

/// fe_is_odd returns 1 if arg1 is odd.
pub(crate) fn fe_is_odd(arg1: &Field_Element) -> i32 {
    return field::fe_is_odd(arg1);
}

fn fe_is_zero(arg1: &Field_Element) -> i32 {
    return subtle::eq0_u64(field::fe_non_zero(arg1)) as i32;
}

/// fe_set_random writes a uniform nonzero scalar using system entropy.
pub(crate) fn sc_set_random(sc: &mut Scalar) {
    if !rng::HAS_RAND_BYTES {
        panic!("weierstrass: entropy source required");
    }
    let mut b = [0u8; 48];
    loop {
        rng::rand_bytes(&mut b);
        let res = scalarf::fe_from_bytes(&b);
        *sc = res.0;
        if !res.1 && sc_is_zero(sc) == 0 {
            break;
        }
    }
    b.fill(0);
    std::hint::black_box(&b);
    return;
}

/// sc_set_bytes decodes a big-endian scalar, reducing if needed and returning true if a reduction took place.
pub(crate) fn sc_set_bytes(sc: &mut Scalar, arg1: &[u8]) -> bool {
    let res = scalarf::fe_from_bytes(arg1);
    *sc = res.0;
    return res.1;
}

/// sc_bytes writes the big-endian encoding of sc into out1.
pub(crate) fn sc_bytes(out1: &mut [u8], sc: &Scalar) {
    assert!(
        out1.len() == SC_SIZE,
        "p384r1: invalid scalar output buffer"
    );
    let b = scalarf::fe_to_bytes(sc);
    let mut i: usize = 0;
    while i < SC_SIZE {
        out1[i] = b[i];
        i += 1;
    }
    return;
}

/// sc_clear clears a scalar.
pub(crate) fn sc_clear(sc: &mut Scalar) {
    scalarf::fe_clear_value(sc);
    return;
}

/// sc_set copies arg1 into out1.
pub(crate) fn sc_set(out1: &mut Scalar, arg1: &Scalar) {
    *out1 = *arg1;
    return;
}

/// sc_zero writes zero.
pub(crate) fn sc_zero(out1: &mut Scalar) {
    *out1 = scalarf::fe_zero();
    return;
}

/// sc_one writes the scalar one.
pub(crate) fn sc_one(out1: &mut Scalar) {
    *out1 = scalarf::fe_one();
    return;
}

/// sc_add writes arg1 + arg2.
pub(crate) fn sc_add(out1: &mut Scalar, arg1: &Scalar, arg2: &Scalar) {
    *out1 = scalarf::fe_add(arg1, arg2);
    return;
}

/// sc_sub writes arg1 - arg2.
pub(crate) fn sc_sub(out1: &mut Scalar, arg1: &Scalar, arg2: &Scalar) {
    *out1 = scalarf::fe_sub(arg1, arg2);
    return;
}

/// sc_negate writes -arg1.
pub(crate) fn sc_negate(out1: &mut Scalar, arg1: &Scalar) {
    *out1 = scalarf::fe_opp(arg1);
    return;
}

/// sc_mul writes arg1 * arg2.
pub(crate) fn sc_mul(out1: &mut Scalar, arg1: &Scalar, arg2: &Scalar) {
    *out1 = scalarf::fe_mul(arg1, arg2);
    return;
}

/// sc_square writes arg1^2.
pub(crate) fn sc_square(out1: &mut Scalar, arg1: &Scalar) {
    *out1 = scalarf::fe_square(arg1);
    return;
}

/// sc_inv writes arg1^(-1).
pub(crate) fn sc_inv(out1: &mut Scalar, arg1: &Scalar) {
    *out1 = scalarf::fe_inv(arg1);
    return;
}

/// sc_cond_assign copies arg1 into out1 if ctrl == 1.
pub(crate) fn sc_cond_assign(out1: &mut Scalar, arg1: &Scalar, ctrl: i32) {
    *out1 = scalarf::fe_cond_select(out1, arg1, ctrl);
    return;
}

/// sc_equal returns 1 if and only if arg1 == arg2.
pub(crate) fn sc_equal(arg1: &Scalar, arg2: &Scalar) -> i32 {
    return scalarf::fe_equal(arg1, arg2);
}

/// sc_is_odd returns 1 if arg1 is odd.
pub(crate) fn sc_is_odd(arg1: &Scalar) -> i32 {
    return scalarf::fe_is_odd(arg1);
}

/// sc_is_zero returns 1 if and only if arg1 is zero.
pub(crate) fn sc_is_zero(arg1: &Scalar) -> i32 {
    return subtle::eq0_u64(scalarf::fe_non_zero(arg1)) as i32;
}

fn is_on_curve(x: &Field_Element, y: &Field_Element) -> bool {
    let maybe_yy = set_yy_candidate(x);
    let yy = field::fe_square(y);
    return field::fe_equal(&maybe_yy, &yy) == 1;
}

fn set_yy_candidate(x: &Field_Element) -> Field_Element {
    let tmp = field::fe_square(x);
    let mut rhs = field::fe_mul(&tmp, x);
    let a = fe_a_value();
    let tmp2 = field::fe_mul(&a, x);
    rhs = field::fe_add(&rhs, &tmp2);
    let b = fe_b_value();
    return field::fe_add(&rhs, &b);
}

/// pt_set_xy_bytes sets p from canonical x/y field encodings.
pub(crate) fn pt_set_xy_bytes(p: &mut Point, x_raw: &[u8], y_raw: &[u8]) -> bool {
    if x_raw.len() != FE_SIZE || y_raw.len() != FE_SIZE {
        return false;
    }
    let x = match field::fe_from_bytes(x_raw, false) {
        Some(v) => v,
        None => return false,
    };
    let y = match field::fe_from_bytes(y_raw, false) {
        Some(v) => v,
        None => return false,
    };
    if !is_on_curve(&x, &y) {
        return false;
    }
    p.x = x;
    p.y = y;
    p.z = field::fe_one();
    return true;
}

/// pt_set_x_bytes sets p from an x coordinate and requested y parity.
pub(crate) fn pt_set_x_bytes(p: &mut Point, x_raw: &[u8], y_is_odd: i32) -> bool {
    if x_raw.len() != FE_SIZE {
        return false;
    }
    let x = match field::fe_from_bytes(x_raw, false) {
        Some(v) => v,
        None => return false,
    };
    let yy = set_yy_candidate(&x);
    let (y, valid) = field::fe_sqrt(&yy);
    if valid != 1 {
        return false;
    }
    let y_neg = field::fe_opp(&y);
    let parity_neq = ((y_is_odd as u32) ^ (field::fe_is_odd(&y) as u32)) & 1;
    p.x = x;
    p.y = field::fe_cond_select(&y, &y_neg, parity_neq as i32);
    p.z = field::fe_one();
    return true;
}

/// pt_bytes writes the affine x and y coordinates into x and y buffers when non-empty (each must be FE_SIZE bytes). Returns false for the identity.
pub(crate) fn pt_bytes(x: &mut [u8], y: &mut [u8], p: &Point) -> bool {
    if pt_is_identity(p) == 1 {
        return false;
    }
    let affine = pt_rescale_value(p);
    if !x.is_empty() && x.len() != FE_SIZE {
        panic!("weierstrass: invalid x buffer");
    }
    if !y.is_empty() && y.len() != FE_SIZE {
        panic!("weierstrass: invalid y buffer");
    }
    if x.len() == FE_SIZE {
        let xb = field::fe_to_bytes(&affine.x);
        let mut i: usize = 0;
        while i < FE_SIZE {
            x[i] = xb[i];
            i += 1;
        }
    }
    if y.len() == FE_SIZE {
        let yb = field::fe_to_bytes(&affine.y);
        let mut i: usize = 0;
        while i < FE_SIZE {
            y[i] = yb[i];
            i += 1;
        }
    }
    return true;
}

/// pt_set copies q into p.
pub(crate) fn pt_set(p: &mut Point, q: &Point) {
    p.x = q.x;
    p.y = q.y;
    p.z = q.z;
    return;
}

/// pt_identity sets p to the point at infinity.
pub(crate) fn pt_identity(p: &mut Point) {
    p.x = field::fe_zero();
    p.y = field::fe_one();
    p.z = field::fe_zero();
    return;
}

/// pt_generator sets p to the curve generator.
pub(crate) fn pt_generator(p: &mut Point) {
    p.x = FE_GEN_X;
    p.y = FE_GEN_Y;
    p.z = field::fe_one();
    return;
}

/// pt_clear clears p.
pub(crate) fn pt_clear(p: &mut Point) {
    field::fe_clear_value(&mut p.x);
    field::fe_clear_value(&mut p.y);
    field::fe_clear_value(&mut p.z);
    return;
}

fn pt_add_value(a: &Point, b: &Point) -> Point {
    // Algorithm 4 from "Complete addition formulas for prime order elliptic curves" by Renes, Costello, and Batina.
    let x1 = a.x;
    let y1 = a.y;
    let z1 = a.z;
    let x2 = b.x;
    let y2 = b.y;
    let z2 = b.z;
    let b_fe = fe_b_value();

    let mut t0 = field::fe_mul(&x1, &x2);
    let mut t1 = field::fe_mul(&y1, &y2);
    let mut t2 = field::fe_mul(&z1, &z2);

    let mut t3 = field::fe_add(&x1, &y1);
    let mut t4 = field::fe_add(&x2, &y2);
    t3 = field::fe_mul(&t3, &t4);

    t4 = field::fe_add(&t0, &t1);
    t3 = field::fe_sub(&t3, &t4);
    t4 = field::fe_add(&y1, &z1);

    let mut x3 = field::fe_add(&y2, &z2);
    t4 = field::fe_mul(&t4, &x3);
    x3 = field::fe_add(&t1, &t2);

    t4 = field::fe_sub(&t4, &x3);
    x3 = field::fe_add(&x1, &z1);
    let mut y3 = field::fe_add(&x2, &z2);

    x3 = field::fe_mul(&x3, &y3);
    y3 = field::fe_add(&t0, &t2);
    y3 = field::fe_sub(&x3, &y3);

    let mut z3 = field::fe_mul(&b_fe, &t2);
    x3 = field::fe_sub(&y3, &z3);
    z3 = field::fe_add(&x3, &x3);

    x3 = field::fe_add(&x3, &z3);
    z3 = field::fe_sub(&t1, &x3);
    x3 = field::fe_add(&t1, &x3);

    y3 = field::fe_mul(&b_fe, &y3);
    t1 = field::fe_add(&t2, &t2);
    t2 = field::fe_add(&t1, &t2);

    y3 = field::fe_sub(&y3, &t2);
    y3 = field::fe_sub(&y3, &t0);
    t1 = field::fe_add(&y3, &y3);

    y3 = field::fe_add(&t1, &y3);
    t1 = field::fe_add(&t0, &t0);
    t0 = field::fe_add(&t1, &t0);

    t0 = field::fe_sub(&t0, &t2);
    t1 = field::fe_mul(&t4, &y3);
    t2 = field::fe_mul(&t0, &y3);

    y3 = field::fe_mul(&x3, &z3);
    y3 = field::fe_add(&y3, &t2);
    x3 = field::fe_mul(&t3, &x3);

    x3 = field::fe_sub(&x3, &t1);
    z3 = field::fe_mul(&t4, &z3);
    t1 = field::fe_mul(&t3, &t0);

    z3 = field::fe_add(&z3, &t1);

    return Point {
        x: x3,
        y: y3,
        z: z3,
    };
}

/// pt_add writes p = a + b using the complete projective formula.
pub(crate) fn pt_add(p: &mut Point, a: &Point, b: &Point) {
    *p = pt_add_value(a, b);
    return;
}

fn pt_add_mixed_value(a: &Point, x2: &Field_Element, y2: &Field_Element) -> Point {
    // Algorithm 5 from Renes-Costello-Batina; assumes Z2 == 1 and the addend is not the point at infinity.
    let x1 = a.x;
    let y1 = a.y;
    let z1 = a.z;
    let b_fe = fe_b_value();

    let mut t0 = field::fe_mul(&x1, x2);
    let mut t1 = field::fe_mul(&y1, y2);
    let mut t3 = field::fe_add(x2, y2);

    let mut t4 = field::fe_add(&x1, &y1);
    t3 = field::fe_mul(&t3, &t4);
    t4 = field::fe_add(&t0, &t1);

    t3 = field::fe_sub(&t3, &t4);
    t4 = field::fe_mul(y2, &z1);
    t4 = field::fe_add(&t4, &y1);

    let mut y3 = field::fe_mul(x2, &z1);
    y3 = field::fe_add(&y3, &x1);
    let mut z3 = field::fe_mul(&b_fe, &z1);

    let mut x3 = field::fe_sub(&y3, &z3);
    z3 = field::fe_add(&x3, &x3);
    x3 = field::fe_add(&x3, &z3);

    z3 = field::fe_sub(&t1, &x3);
    x3 = field::fe_add(&t1, &x3);
    y3 = field::fe_mul(&b_fe, &y3);

    t1 = field::fe_add(&z1, &z1);
    let mut t2 = field::fe_add(&t1, &z1);
    y3 = field::fe_sub(&y3, &t2);

    y3 = field::fe_sub(&y3, &t0);
    t1 = field::fe_add(&y3, &y3);
    y3 = field::fe_add(&t1, &y3);

    t1 = field::fe_add(&t0, &t0);
    t0 = field::fe_add(&t1, &t0);
    t0 = field::fe_sub(&t0, &t2);

    t1 = field::fe_mul(&t4, &y3);
    t2 = field::fe_mul(&t0, &y3);
    y3 = field::fe_mul(&x3, &z3);

    y3 = field::fe_add(&y3, &t2);
    x3 = field::fe_mul(&t3, &x3);
    x3 = field::fe_sub(&x3, &t1);

    z3 = field::fe_mul(&t4, &z3);
    t1 = field::fe_mul(&t3, &t0);
    z3 = field::fe_add(&z3, &t1);

    return Point {
        x: x3,
        y: y3,
        z: z3,
    };
}

fn pt_double_value(a: &Point) -> Point {
    // Algorithm 6 from Renes-Costello-Batina.
    let x = a.x;
    let y = a.y;
    let z = a.z;
    let b_fe = fe_b_value();

    let mut t0 = field::fe_square(&x);
    let t1 = field::fe_square(&y);
    let mut t2 = field::fe_square(&z);

    let mut t3 = field::fe_mul(&x, &y);
    t3 = field::fe_add(&t3, &t3);
    let mut z3 = field::fe_mul(&x, &z);

    z3 = field::fe_add(&z3, &z3);
    let mut y3 = field::fe_mul(&b_fe, &t2);
    y3 = field::fe_sub(&y3, &z3);

    let mut x3 = field::fe_add(&y3, &y3);
    y3 = field::fe_add(&x3, &y3);
    x3 = field::fe_sub(&t1, &y3);

    y3 = field::fe_add(&t1, &y3);
    y3 = field::fe_mul(&x3, &y3);
    x3 = field::fe_mul(&x3, &t3);

    t3 = field::fe_add(&t2, &t2);
    t2 = field::fe_add(&t2, &t3);
    z3 = field::fe_mul(&b_fe, &z3);

    z3 = field::fe_sub(&z3, &t2);
    z3 = field::fe_sub(&z3, &t0);
    t3 = field::fe_add(&z3, &z3);

    z3 = field::fe_add(&z3, &t3);
    t3 = field::fe_add(&t0, &t0);
    t0 = field::fe_add(&t3, &t0);

    t0 = field::fe_sub(&t0, &t2);
    t0 = field::fe_mul(&t0, &z3);
    y3 = field::fe_add(&y3, &t0);

    t0 = field::fe_mul(&y, &z);
    t0 = field::fe_add(&t0, &t0);
    z3 = field::fe_mul(&t0, &z3);

    x3 = field::fe_sub(&x3, &z3);
    z3 = field::fe_mul(&t0, &t1);
    z3 = field::fe_add(&z3, &z3);

    z3 = field::fe_add(&z3, &z3);

    return Point {
        x: x3,
        y: y3,
        z: z3,
    };
}

/// pt_double writes p = a + a.
pub(crate) fn pt_double(p: &mut Point, a: &Point) {
    *p = pt_double_value(a);
    return;
}

fn pt_negate_value(a: &Point) -> Point {
    return Point {
        x: a.x,
        y: field::fe_opp(&a.y),
        z: a.z,
    };
}

/// pt_negate writes p = -a.
pub(crate) fn pt_negate(p: &mut Point, a: &Point) {
    *p = pt_negate_value(a);
    return;
}

/// pt_sub writes p = a - b.
pub(crate) fn pt_sub(p: &mut Point, a: &Point, b: &Point) {
    let neg = pt_negate_value(b);
    *p = pt_add_value(a, &neg);
    return;
}

fn pt_rescale_value(a: &Point) -> Point {
    let was_identity = pt_is_identity(a);
    let z_inv = field::fe_inv(&a.z);
    let mut out = Point {
        x: field::fe_mul(&a.x, &z_inv),
        y: field::fe_mul(&a.y, &z_inv),
        z: field::fe_one(),
    };
    let mut ident = Point::default();
    pt_identity(&mut ident);
    out = pt_cond_select_value(&out, &ident, was_identity);
    field::fe_clear_value(&mut { z_inv });
    return out;
}

/// pt_rescale converts a into affine coordinates.
pub(crate) fn pt_rescale(p: &mut Point, a: &Point) {
    *p = pt_rescale_value(a);
    return;
}

fn pt_cond_select_value(a: &Point, b: &Point, ctrl: i32) -> Point {
    return Point {
        x: field::fe_cond_select(&a.x, &b.x, ctrl),
        y: field::fe_cond_select(&a.y, &b.y, ctrl),
        z: field::fe_cond_select(&a.z, &b.z, ctrl),
    };
}

/// pt_cond_select writes p = a if ctrl == 0, b if ctrl == 1.
pub(crate) fn pt_cond_select(p: &mut Point, a: &Point, b: &Point, ctrl: i32) {
    *p = pt_cond_select_value(a, b, ctrl);
    return;
}

/// pt_equal returns 1 if and only if a == b.
pub(crate) fn pt_equal(a: &Point, b: &Point) -> i32 {
    let x1z2 = field::fe_mul(&a.x, &b.z);
    let x2z1 = field::fe_mul(&b.x, &a.z);
    let y1z2 = field::fe_mul(&a.y, &b.z);
    let y2z1 = field::fe_mul(&b.y, &a.z);
    return field::fe_equal(&x1z2, &x2z1) & field::fe_equal(&y1z2, &y2z1);
}

/// pt_is_identity returns 1 if p is the point at infinity.
pub(crate) fn pt_is_identity(p: &Point) -> i32 {
    return fe_is_zero(&p.z);
}

/// pt_is_y_odd returns the parity of the affine y coordinate.
pub(crate) fn pt_is_y_odd(p: &Point) -> i32 {
    let tmp = pt_rescale_value(p);
    return field::fe_is_odd(&tmp.y);
}

fn mul_tbl_set(point: &Point, unsafe_is_vartime: bool) -> [Point; 15] {
    let mut tbl = [Point::default(); 15];
    let mut tmp = *point;
    tbl[0] = tmp;
    let mut i: usize = 1;
    while i < 15 {
        tmp = pt_add_value(&tmp, point);
        tbl[i] = tmp;
        i += 1;
    }
    if !unsafe_is_vartime {
        pt_clear(&mut tmp);
    }
    return tbl;
}

fn mul_tbl_lookup_add(point: &mut Point, tbl: &[Point; 15], idx: u64, unsafe_is_vartime: bool) {
    if unsafe_is_vartime {
        if idx != 0 {
            *point = pt_add_value(point, &tbl[(idx - 1) as usize]);
        }
        return;
    }
    let mut tmp = Point::default();
    pt_identity(&mut tmp);
    let mut i: u64 = 1;
    while i < 16 {
        let ctrl = subtle::eq_u64(i, idx) as i32;
        tmp = pt_cond_select_value(&tmp, &tbl[(i - 1) as usize], ctrl);
        i += 1;
    }
    *point = pt_add_value(point, &tmp);
    return;
}

/// pt_scalar_mul_bytes multiplies a by the big-endian scalar bytes.
pub(crate) fn pt_scalar_mul_bytes(p: &mut Point, a: &Point, sc: &[u8], unsafe_is_vartime: bool) {
    assert!(sc.len() == SC_SIZE, "weierstrass: invalid scalar size");
    let p_tbl = mul_tbl_set(a, unsafe_is_vartime);
    let mut q = Point::default();
    pt_identity(&mut q);
    let mut i: usize = 0;
    while i < SC_SIZE {
        let limb = sc[i];
        let hi = ((limb >> 4) & 0x0f) as u64;
        let lo = (limb & 0x0f) as u64;
        if i != 0 {
            q = pt_double_value(&q);
            q = pt_double_value(&q);
            q = pt_double_value(&q);
            q = pt_double_value(&q);
        }
        mul_tbl_lookup_add(&mut q, &p_tbl, hi, unsafe_is_vartime);
        q = pt_double_value(&q);
        q = pt_double_value(&q);
        q = pt_double_value(&q);
        q = pt_double_value(&q);
        mul_tbl_lookup_add(&mut q, &p_tbl, lo, unsafe_is_vartime);
        i += 1;
    }
    *p = q;
    if !unsafe_is_vartime {
        let mut t = p_tbl;
        let mut j: usize = 0;
        while j < t.len() {
            pt_clear(&mut t[j]);
            j += 1;
        }
        pt_clear(&mut q);
    }
    return;
}

/// pt_scalar_mul writes p = a * sc.
pub(crate) fn pt_scalar_mul(p: &mut Point, a: &Point, sc: &Scalar, unsafe_is_vartime: bool) {
    let b = scalarf::fe_to_bytes(sc);
    pt_scalar_mul_bytes(p, a, &b, unsafe_is_vartime);
    if !unsafe_is_vartime {
        let mut b2 = b;
        b2.fill(0);
        std::hint::black_box(&b2);
    }
    return;
}

/// pt_scalar_mul_generator writes p = G * sc.
pub(crate) fn pt_scalar_mul_generator(p: &mut Point, sc: &Scalar, unsafe_is_vartime: bool) {
    let mut g = Point::default();
    pt_generator(&mut g);
    pt_scalar_mul(p, &g, sc, unsafe_is_vartime);
    return;
}

/// pt_double_scalar_mul_generator_vartime writes p = q*sc_q + G*sc_g using Shamir's trick.
pub(crate) fn pt_double_scalar_mul_generator_vartime(
    p: &mut Point,
    q: &Point,
    sc_g: &Scalar,
    sc_q: &Scalar,
) {
    let sc_q_bytes = scalarf::fe_to_bytes(sc_q);
    let sc_g_bytes = scalarf::fe_to_bytes(sc_g);
    let mut g = Point::default();
    pt_generator(&mut g);
    let g_tbl = mul_tbl_set(&g, true);
    let q_tbl = mul_tbl_set(q, true);

    let mut r = Point::default();
    pt_identity(&mut r);
    let mut i: usize = 0;
    while i < SC_SIZE {
        let limb_byte_q = sc_q_bytes[i];
        let limb_byte_g = sc_g_bytes[i];
        let hi_q = ((limb_byte_q >> 4) & 0x0f) as u64;
        let lo_q = (limb_byte_q & 0x0f) as u64;
        let hi_g = ((limb_byte_g >> 4) & 0x0f) as u64;
        let lo_g = (limb_byte_g & 0x0f) as u64;
        if i != 0 {
            r = pt_double_value(&r);
            r = pt_double_value(&r);
            r = pt_double_value(&r);
            r = pt_double_value(&r);
        }
        mul_tbl_lookup_add(&mut r, &q_tbl, hi_q, true);
        mul_tbl_lookup_add(&mut r, &g_tbl, hi_g, true);

        r = pt_double_value(&r);
        r = pt_double_value(&r);
        r = pt_double_value(&r);
        r = pt_double_value(&r);
        mul_tbl_lookup_add(&mut r, &q_tbl, lo_q, true);
        mul_tbl_lookup_add(&mut r, &g_tbl, lo_g, true);
        i += 1;
    }
    *p = r;
    return;
}

/// pt_set_sec_bytes decodes a SEC1 point (identity, compressed or uncompressed).
pub(crate) fn pt_set_sec_bytes(p: &mut Point, b: &[u8]) -> bool {
    if b.is_empty() {
        return false;
    }
    let prefix = b[0];
    if prefix == SEC_PREFIX_IDENTITY {
        if b.len() != 1 {
            return false;
        }
        pt_identity(p);
        return true;
    }
    if prefix == SEC_PREFIX_COMPRESSED_EVEN || prefix == SEC_PREFIX_COMPRESSED_ODD {
        if b.len() != 1 + FE_SIZE {
            return false;
        }
        let y_is_odd = (prefix - SEC_PREFIX_COMPRESSED_EVEN) as i32;
        return pt_set_x_bytes(p, &b[1..], y_is_odd);
    }
    if prefix == SEC_PREFIX_UNCOMPRESSED {
        if b.len() != 1 + 2 * FE_SIZE {
            return false;
        }
        return pt_set_xy_bytes(p, &b[1..1 + FE_SIZE], &b[1 + FE_SIZE..]);
    }
    return false;
}

/// pt_sec_bytes encodes p in SEC1 compressed or uncompressed form.
pub(crate) fn pt_sec_bytes(b: &mut [u8], p: &Point, compressed: bool) -> bool {
    if pt_is_identity(p) == 1 {
        if b.len() != 1 {
            return false;
        }
        b[0] = SEC_PREFIX_IDENTITY;
        return true;
    }
    let affine = pt_rescale_value(p);
    if compressed {
        if b.len() != 1 + FE_SIZE {
            return false;
        }
        let xb = field::fe_to_bytes(&affine.x);
        let yb = field::fe_to_bytes(&affine.y);
        b[0] = SEC_PREFIX_COMPRESSED_EVEN + (yb[FE_SIZE - 1] & 1);
        let mut i: usize = 0;
        while i < FE_SIZE {
            b[1 + i] = xb[i];
            i += 1;
        }
        return true;
    }
    if b.len() != 1 + 2 * FE_SIZE {
        return false;
    }
    b[0] = SEC_PREFIX_UNCOMPRESSED;
    let xb = field::fe_to_bytes(&affine.x);
    let yb = field::fe_to_bytes(&affine.y);
    let mut i: usize = 0;
    while i < FE_SIZE {
        b[1 + i] = xb[i];
        b[1 + FE_SIZE + i] = yb[i];
        i += 1;
    }
    return true;
}
