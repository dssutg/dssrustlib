//! `X25519` (curve25519) Elliptic-Curve Diffie-Hellman key exchange.
//! The result is mathematically identical and constant-time, and it avoids inlining the Edwards implementation and its large tables into this standalone crate.
#![allow(non_camel_case_types, non_upper_case_globals)]

use std::sync::atomic::compiler_fence;
use std::sync::atomic::Ordering;

mod field_curve25519;

use field_curve25519::*;

/// The size of an X25519 scalar (private key) in bytes.
pub const SCALAR_SIZE: usize = 32;

/// The size of an X25519 point (public key/shared secret) in bytes.
pub const POINT_SIZE: usize = 32;

/// The canonical X25519 base point (u = 9).
const _BASE_POINT: [u8; 32] = [
    9, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

/// Best-effort explicit clearing of a byte slice.
fn zero_explicit_bytes(buf: &mut [u8]) {
    let mut i: usize = 0;
    while i < buf.len() {
        buf[i] = 0;
        i += 1;
    }
    compiler_fence(Ordering::SeqCst);
    return;
}

/// Return bit `i` of a 32-byte little-endian scalar (0 when `i` is negative).
fn _scalar_bit(s: &[u8; 32], i: i32) -> u8 {
    if i < 0 {
        return 0;
    }
    let byte_index: usize = (i >> 3) as usize;
    let bit_index: u32 = (i & 7) as u32;
    return (s[byte_index] >> bit_index) & 1;
}

/// Montgomery ladder scalar multiplication writing the 32-byte result.
/// It deliberately omits reductions after add/sub operations when the result is only used as input to a mul/square, because those carry the unreduced input.
fn _scalarmult(out: &mut [u8; 32], scalar: &[u8; 32], point: &[u8; 32]) {
    let x1: Tight_Field_Element = fe_from_bytes(point);

    let mut x2: Tight_Field_Element = FE_ZERO;
    let mut z2: Tight_Field_Element = FE_ZERO;
    let mut x3: Tight_Field_Element = FE_ZERO;
    let mut z3: Tight_Field_Element = FE_ZERO;

    // Montgomery ladder: x = X / Z in projective coordinates.
    fe_one(&mut x2); // "zero" point
    fe_zero(&mut z2);
    fe_set(&mut x3, &x1); // "one" point
    fe_one(&mut z3);

    let mut swap: i32 = 0;
    let mut pos: i32 = 255 - 1;
    while pos >= 0 {
        // Constant-time conditional swap before the ladder step.
        let b: i32 = _scalar_bit(scalar, pos) as i32;
        swap ^= b; // xor trick avoids swapping at the end of the loop
        fe_cond_swap(&mut x2, &mut x3, swap);
        fe_cond_swap(&mut z2, &mut z3, swap);
        swap = b; // anticipates one last swap after the loop

        // Montgomery ladder step: replaces (P2, P3) by (P2*2, P2+P3) with differential addition.
        let t0_1: Loose_Field_Element = fe_sub(&x3, &z3);
        let t1_1: Loose_Field_Element = fe_sub(&x2, &z2);
        let x2_add: Loose_Field_Element = fe_add(&x2, &z2);
        let z2_add: Loose_Field_Element = fe_add(&x3, &z3);
        let z3_1: Tight_Field_Element = fe_carry_mul(&t0_1, &x2_add);
        let z2_1: Tight_Field_Element = fe_carry_mul(&z2_add, &t1_1);
        let t0_2: Tight_Field_Element = fe_carry_square(&t1_1);
        let t1_2: Tight_Field_Element = fe_carry_square(&x2_add);
        let x3_add: Loose_Field_Element = fe_add(&z3_1, &z2_1);
        let z2_sub: Loose_Field_Element = fe_sub(&z3_1, &z2_1);
        let x2_2: Tight_Field_Element = fe_carry_mul(&t1_2, &t0_2);
        let t1_3: Loose_Field_Element = fe_sub(&t1_2, &t0_2);
        let z2_2: Tight_Field_Element = fe_carry_square(&z2_sub);
        let z3_2: Tight_Field_Element = fe_carry_scmul_121666(&t1_3);
        let x3_2: Tight_Field_Element = fe_carry_square(&x3_add);
        let t0_3: Loose_Field_Element = fe_add(&t0_2, &z3_2);
        let z3_3: Tight_Field_Element = fe_carry_mul(&x1, &z2_2);
        let z2_3: Tight_Field_Element = fe_carry_mul(&t1_3, &t0_3);

        x2 = x2_2;
        z2 = z2_3;
        x3 = x3_2;
        z3 = z3_3;

        pos -= 1;
    }

    // Last swap compensates for the xor trick; afterwards P3 == P2 + P1.
    fe_cond_swap(&mut x2, &mut x3, swap);
    fe_cond_swap(&mut z2, &mut z3, swap);

    // Normalise coordinates: x == X / Z.
    let z2_inv: Tight_Field_Element = fe_carry_inv(&z2);
    let x2_final: Tight_Field_Element = fe_carry_mul(&x2, &z2_inv);
    *out = fe_to_bytes(&x2_final);

    // Best-effort clearing of sensitive locals.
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

    // Clamp the scalar as specified by RFC 7748.
    let mut e: [u8; 32] = [0u8; 32];
    let mut i: usize = 0;
    while i < 32 {
        e[i] = scalar[i];
        i += 1;
    }
    e[0] &= 248;
    e[31] &= 127;
    e[31] |= 64;

    let mut p: [u8; 32] = [0u8; 32];
    i = 0;
    while i < 32 {
        p[i] = point[i];
        i += 1;
    }

    let mut d: [u8; 32] = [0u8; 32];
    _scalarmult(&mut d, &e, &p);

    i = 0;
    while i < 32 {
        dst[i] = d[i];
        i += 1;
    }

    zero_explicit_bytes(&mut e);
    zero_explicit_bytes(&mut d);
    return;
}

/// Multiply the provided scalar with the X25519 base point and write the resulting point to `dst`.
/// Panics if the scalar or destination has the wrong size.
pub fn scalarmult_basepoint(dst: &mut [u8], scalar: &[u8]) {
    scalarmult(dst, scalar, &_BASE_POINT);
    return;
}

#[cfg(test)]
mod x25519_test;
