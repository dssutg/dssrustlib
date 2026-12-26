//! `X448` (curve448) Elliptic-Curve Diffie-Hellman key exchange.
#![allow(non_camel_case_types, non_upper_case_globals)]

use std::sync::atomic::compiler_fence;
use std::sync::atomic::Ordering;

mod field_curve448;

use field_curve448::*;

/// The size of an X448 scalar (private key) in bytes.
pub const SCALAR_SIZE: usize = 56;

/// The size of an X448 point (public key/shared secret) in bytes.
pub const POINT_SIZE: usize = 56;

/// The canonical X448 base point (u = 5).
const _BASE_POINT: [u8; 56] = [
    5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

fn zero_explicit_bytes(buf: &mut [u8]) {
    let mut i: usize = 0;
    while i < buf.len() {
        buf[i] = 0;
        i += 1;
    }
    compiler_fence(Ordering::SeqCst);
    return;
}

fn _scalar_bit(s: &[u8; 56], i: i32) -> u8 {
    if i < 0 {
        return 0;
    }
    let byte_index: usize = (i >> 3) as usize;
    let bit_index: u32 = (i & 7) as u32;
    return (s[byte_index] >> bit_index) & 1;
}

/// Montgomery ladder scalar multiplication writing the 56-byte result.
fn _scalarmult(out: &mut [u8; 56], scalar: &[u8; 56], point: &[u8; 56]) {
    let x1: Tight_Field_Element = fe_from_bytes(point);

    let mut x2: Tight_Field_Element = FE_ZERO;
    let mut z2: Tight_Field_Element = FE_ZERO;
    let mut x3: Tight_Field_Element = FE_ZERO;
    let mut z3: Tight_Field_Element = FE_ZERO;

    fe_one(&mut x2);
    fe_zero(&mut z2);
    fe_set(&mut x3, &x1);
    fe_one(&mut z3);

    let mut swap: i32 = 0;
    let mut t: i32 = 448 - 1;
    while t >= 0 {
        let k_t: i32 = _scalar_bit(scalar, t) as i32;
        swap ^= k_t;
        fe_cond_swap(&mut x2, &mut x3, swap);
        fe_cond_swap(&mut z2, &mut z3, swap);
        swap = k_t;

        // A = x_2 + z_2
        let t1_1: Loose_Field_Element = fe_add(&x2, &z2);
        // B = x_2 - z_2
        let t2_1: Loose_Field_Element = fe_sub(&x2, &z2);
        // D = x_3 - z_3
        let z2_1: Loose_Field_Element = fe_sub(&x3, &z3);
        // DA = D * A
        let x2_1: Tight_Field_Element = fe_carry_mul(&z2_1, &t1_1);
        // C = x_3 + z_3
        let z3_1: Loose_Field_Element = fe_add(&x3, &z3);
        // CB = C * B
        let x3_1: Tight_Field_Element = fe_carry_mul(&t2_1, &z3_1);
        // z_3 = x_1 * (DA - CB)^2
        let z3_sub: Loose_Field_Element = fe_sub(&x2_1, &x3_1);
        let z3_sq: Tight_Field_Element = fe_carry_square(&z3_sub);
        let z3_2: Tight_Field_Element = fe_carry_mul(&x1, &z3_sq);
        // x_3 = (DA + CB)^2
        let z2_add: Loose_Field_Element = fe_add(&x2_1, &x3_1);
        let x3_2: Tight_Field_Element = fe_carry_square(&z2_add);

        // AA = A^2
        let z2_2: Tight_Field_Element = fe_carry_square(&t1_1);
        // BB = B^2
        let t1_2: Tight_Field_Element = fe_carry_square(&t2_1);
        // x_2 = AA * BB
        let x2_2: Tight_Field_Element = fe_carry_mul(&z2_2, &t1_2);
        // E = AA - BB
        let t2_2: Loose_Field_Element = fe_sub(&z2_2, &t1_2);
        // z_2 = E * (AA + a24 * E)
        let t1_3: Tight_Field_Element = fe_carry_mul_small(&t2_2, 39081);
        let t1_4: Loose_Field_Element = fe_add(&z2_2, &t1_3);
        let z2_3: Tight_Field_Element = fe_carry_mul(&t2_2, &t1_4);

        x2 = x2_2;
        x3 = x3_2;
        z2 = z2_3;
        z3 = z3_2;
        t -= 1;
    }

    fe_cond_swap(&mut x2, &mut x3, swap);
    fe_cond_swap(&mut z2, &mut z3, swap);

    let z2_inv: Tight_Field_Element = fe_carry_inv(&z2);
    let x2_final: Tight_Field_Element = fe_carry_mul(&x2, &z2_inv);
    *out = fe_to_bytes(&x2_final);

    let mut clear_x1: Tight_Field_Element = x1;
    let mut clear_x2: Tight_Field_Element = x2;
    let mut clear_x3: Tight_Field_Element = x3;
    let mut clear_z2: Tight_Field_Element = z2;
    let mut clear_z3: Tight_Field_Element = z3;
    fe_clear(&mut clear_x1);
    fe_clear(&mut clear_x2);
    fe_clear(&mut clear_x3);
    fe_clear(&mut clear_z2);
    fe_clear(&mut clear_z3);
    return;
}

/// Multiply the provided scalar and point, writing the resulting point to `dst`.
/// Panics if the scalar, point, or destination has the wrong size.
pub fn scalarmult(dst: &mut [u8], scalar: &[u8], point: &[u8]) {
    assert!(
        scalar.len() == SCALAR_SIZE,
        "crypto/x448: invalid scalar size"
    );
    assert!(point.len() == POINT_SIZE, "crypto/x448: invalid point size");
    assert!(
        dst.len() == POINT_SIZE,
        "crypto/x448: invalid destination point size"
    );

    // Clamp the scalar as specified by RFC 7748.
    let mut e: [u8; 56] = [0u8; 56];
    let mut i: usize = 0;
    while i < 56 {
        e[i] = scalar[i];
        i += 1;
    }
    e[0] &= 252;
    e[55] |= 128;

    let mut p: [u8; 56] = [0u8; 56];
    i = 0;
    while i < 56 {
        p[i] = point[i];
        i += 1;
    }

    let mut d: [u8; 56] = [0u8; 56];
    _scalarmult(&mut d, &e, &p);

    i = 0;
    while i < 56 {
        dst[i] = d[i];
        i += 1;
    }

    zero_explicit_bytes(&mut e);
    zero_explicit_bytes(&mut d);
    return;
}

/// Multiply the provided scalar with the X448 base point and write the resulting point to `dst`.
/// Panics if the scalar or destination has the wrong size.
pub fn scalarmult_basepoint(dst: &mut [u8], scalar: &[u8]) {
    scalarmult(dst, scalar, &_BASE_POINT);
    return;
}

#[cfg(test)]
mod x448_test;
