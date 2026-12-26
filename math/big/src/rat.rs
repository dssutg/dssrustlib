//! Arbitrary-precision rational numbers.

use crate::common::*;
use crate::int::*;
use crate::private::_private_gcd_u64;

fn rat_check_denominator(x: &Rat) -> Error {
    if x.b.used == 0 && x.a.used != 0 {
        return Error::Division_by_Zero;
    }
    return Error::None;
}

fn rat_check(x: &Rat) -> Error {
    let err = rat_check_denominator(x);
    if err != Error::None {
        return err;
    }
    if x.a.flags.contains(Flags::NAN) || x.a.flags.contains(Flags::INF) {
        return Error::Invalid_Argument;
    }
    return Error::None;
}

fn rat_clear_non_finite(dst: &mut Rat) {
    dst.a.flags.remove(Flags::NAN | Flags::INF);
    dst.b.flags.remove(Flags::NAN | Flags::INF);
    return;
}

fn rat_is_one_int(x: &Int) -> bool {
    return x.used == 1 && x.digit[0] == 1;
}

fn rat_is_small(x: &Rat) -> bool {
    return x.a.used == 1 && x.b.used == 1;
}

fn rat_words(x: &Rat) -> (u64, u64, bool) {
    return (x.a.digit[0], x.b.digit[0], x.a.sign == Sign::Negative);
}

fn rat_set_u128(dst: &mut Int, value: u128, negative: bool) -> Error {
    let err = error_if_immutable(dst);
    if err != Error::None {
        return err;
    }
    if !internal_int_is_initialized(dst) {
        let err = internal_int_grow(dst, _DEFAULT_DIGIT_COUNT as isize, false);
        if err != Error::None {
            return err;
        }
    }
    let old_used = dst.used;
    let mut used = 0usize;
    let mut v = value;
    while v != 0 {
        if used >= dst.digit.len() {
            let err = internal_int_grow(dst, (used + 1) as isize, false);
            if err != Error::None {
                return err;
            }
        }
        dst.digit[used] = (v as DIGIT) & _MASK;
        used += 1;
        v >>= _DIGIT_BITS;
    }
    dst.used = used;
    if negative && used > 0 {
        dst.sign = Sign::Negative;
    } else {
        dst.sign = Sign::Zero_or_Positive;
    }
    dst.flags = Flags::EMPTY;
    internal_int_zero_unused(dst, old_used as isize);
    return Error::None;
}

fn rat_set_words(dst: &mut Rat, num: u128, negative: bool, den: u128) -> Error {
    let err = rat_set_u128(&mut dst.a, num, negative);
    if err != Error::None {
        return err;
    }
    return rat_set_u128(&mut dst.b, den, false);
}

fn rat_set_zero(dst: &mut Rat) -> Error {
    return rat_set_words(dst, 0, false, 1);
}

fn rat_set_one_int(dst: &mut Int) -> Error {
    return rat_set_u128(dst, 1, false);
}

fn rat_copy_int(dst: &mut Int, src: &Int, minimize: bool) -> Error {
    if src.used == 0 {
        return rat_set_u128(dst, 0, false);
    }
    return internal_int_copy(dst, src, minimize);
}

fn rat_set_rat_internal(dst: &mut Rat, x: &Rat, negate: bool) -> Error {
    if internal_int_is_zero(&x.a) {
        return rat_set_zero(dst);
    }
    let err = internal_int_copy(&mut dst.a, &x.a, false);
    if err != Error::None {
        return err;
    }
    let err = internal_int_copy(&mut dst.b, &x.b, false);
    if err != Error::None {
        return err;
    }
    if negate {
        let acopy = dst.a.clone();
        let err = internal_int_neg(&mut dst.a, &acopy);
        if err != Error::None {
            return err;
        }
    }
    return Error::None;
}

/// Set a `Rat` from an `f64`.
pub fn rat_set_f64(dst: &mut Rat, f: f64) -> Error {
    let err = error_if_immutable(&dst.a);
    if err != Error::None {
        return err;
    }
    let err = error_if_immutable(&dst.b);
    if err != Error::None {
        return err;
    }
    const EXP_MASK: u64 = (1u64 << 11) - 1;
    let bits = f.to_bits();
    let mantissa = bits & ((1u64 << 52) - 1);
    let exp = ((bits >> 52) & EXP_MASK) as i32;
    let negative = (bits >> 63) != 0;
    if exp == EXP_MASK as i32 {
        let err = rat_set_u128(&mut dst.a, 1, negative && mantissa == 0);
        if err != Error::None {
            return err;
        }
        if mantissa != 0 {
            dst.a.flags = Flags::NAN;
        } else {
            dst.a.flags = Flags::INF;
        }
        return rat_set_one_int(&mut dst.b);
    }
    let mut mant = mantissa;
    let mut e = exp;
    if e == 0 {
        if mant == 0 {
            return rat_set_zero(dst);
        }
        e = 1;
    } else {
        mant |= 1u64 << 52;
    }
    let mut shift = e - 1075;
    if shift < 0 {
        let mut zeros = mant.trailing_zeros() as i32;
        if zeros > -shift {
            zeros = -shift;
        }
        mant >>= zeros as u32;
        shift += zeros;
    }
    let err = rat_set_u128(&mut dst.a, mant as u128, negative);
    if err != Error::None {
        return err;
    }
    if shift >= 0 {
        let acopy = dst.a.clone();
        let err = internal_int_shl(&mut dst.a, &acopy, shift as isize);
        if err != Error::None {
            return err;
        }
        return rat_set_one_int(&mut dst.b);
    }
    let err = internal_int_power_of_two(&mut dst.b, (-shift) as isize);
    if err != Error::None {
        return err;
    }
    dst.b.sign = Sign::Zero_or_Positive;
    dst.b.flags = Flags::EMPTY;
    return Error::None;
}

/// Set a `Rat` from an `f32`.
pub fn rat_set_f32(dst: &mut Rat, f: f32) -> Error {
    return rat_set_f64(dst, f as f64);
}

/// Set a `Rat` from an `f16`.
pub fn rat_set_f16(dst: &mut Rat, f: f16) -> Error {
    return rat_set_f64(dst, f.to_f64());
}

/// Set a `Rat` from two unsigned digits.
pub fn rat_set_frac_digit(dst: &mut Rat, a: DIGIT, b: DIGIT) -> Error {
    if b == 0 {
        return Error::Division_by_Zero;
    }
    let err = error_if_immutable(&dst.a);
    if err != Error::None {
        return err;
    }
    let err = error_if_immutable(&dst.b);
    if err != Error::None {
        return err;
    }
    let g = _private_gcd_u64(a, b);
    let err = rat_set_u128(&mut dst.a, (a / g) as u128, false);
    if err != Error::None {
        return err;
    }
    return rat_set_u128(&mut dst.b, (b / g) as u128, false);
}

/// Set a `Rat` from two `Int`s.
pub fn rat_set_frac_int(dst: &mut Rat, a: &Int, b: &Int) -> Error {
    if internal_int_is_zero(b) {
        return Error::Division_by_Zero;
    }
    let err = error_if_immutable(&dst.a);
    if err != Error::None {
        return err;
    }
    let err = error_if_immutable(&dst.b);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(a);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(b);
    if err != Error::None {
        return err;
    }
    let err = rat_copy_int(&mut dst.a, a, false);
    if err != Error::None {
        return err;
    }
    let err = rat_copy_int(&mut dst.b, b, false);
    if err != Error::None {
        return err;
    }
    return internal_rat_norm(dst);
}

/// Set a `Rat` from an `Int`.
pub fn rat_set_int(dst: &mut Rat, a: &Int) -> Error {
    let err = error_if_immutable(&dst.a);
    if err != Error::None {
        return err;
    }
    let err = error_if_immutable(&dst.b);
    if err != Error::None {
        return err;
    }
    let err = rat_copy_int(&mut dst.a, a, false);
    if err != Error::None {
        return err;
    }
    return rat_set_one_int(&mut dst.b);
}

/// Set a `Rat` from an unsigned digit.
pub fn rat_set_digit(dst: &mut Rat, a: DIGIT) -> Error {
    let err = error_if_immutable(&dst.a);
    if err != Error::None {
        return err;
    }
    let err = error_if_immutable(&dst.b);
    if err != Error::None {
        return err;
    }
    let err = rat_set_u128(&mut dst.a, a as u128, false);
    if err != Error::None {
        return err;
    }
    return rat_set_one_int(&mut dst.b);
}

/// Set a `Rat` from a `u64`.
pub fn rat_set_u64(dst: &mut Rat, x: u64) -> Error {
    let err = error_if_immutable(&dst.a);
    if err != Error::None {
        return err;
    }
    let err = error_if_immutable(&dst.b);
    if err != Error::None {
        return err;
    }
    let err = rat_set_u128(&mut dst.a, x as u128, false);
    if err != Error::None {
        return err;
    }
    return rat_set_one_int(&mut dst.b);
}

/// Set a `Rat` from an `i64`.
pub fn rat_set_i64(dst: &mut Rat, x: i64) -> Error {
    let err = error_if_immutable(&dst.a);
    if err != Error::None {
        return err;
    }
    let err = error_if_immutable(&dst.b);
    if err != Error::None {
        return err;
    }
    let negative = x < 0;
    let mag = if negative {
        (x as i128 as u128).wrapping_neg()
    } else {
        x as u128
    };
    let err = rat_set_u128(&mut dst.a, mag, negative);
    if err != Error::None {
        return err;
    }
    return rat_set_one_int(&mut dst.b);
}

/// Copy one `Rat` to another.
pub fn rat_copy(dst: &mut Rat, src: &Rat, minimize: bool) -> Error {
    let err = error_if_immutable(&dst.a);
    if err != Error::None {
        return err;
    }
    let err = error_if_immutable(&dst.b);
    if err != Error::None {
        return err;
    }
    let err = rat_check_denominator(src);
    if err != Error::None {
        return err;
    }
    let err = rat_copy_int(&mut dst.a, &src.a, minimize);
    if err != Error::None {
        return err;
    }
    let err = rat_copy_int(&mut dst.b, &src.b, minimize);
    if err != Error::None {
        return err;
    }
    return internal_rat_norm(dst);
}

/// Set a `Rat` from another `Rat`.
pub fn rat_set_rat(dst: &mut Rat, x: &Rat) -> Error {
    let err = error_if_immutable(&dst.a);
    if err != Error::None {
        return err;
    }
    let err = error_if_immutable(&dst.b);
    if err != Error::None {
        return err;
    }
    let err = rat_check_denominator(x);
    if err != Error::None {
        return err;
    }
    return rat_set_rat_internal(dst, x, false);
}

/// Swap two `Rat`s.
pub fn rat_swap(a: &mut Rat, b: &mut Rat) {
    assert!(
        !a.a.flags.contains(Flags::IMMUTABLE)
            && !a.b.flags.contains(Flags::IMMUTABLE)
            && !b.a.flags.contains(Flags::IMMUTABLE)
            && !b.b.flags.contains(Flags::IMMUTABLE),
        "Assignment to immutable"
    );
    std::mem::swap(a, b);
    return;
}

/// Destroy a `Rat`.
pub fn rat_destroy(r: &mut Rat) {
    internal_int_destroy(&mut r.a);
    internal_int_destroy(&mut r.b);
    return;
}

/// Normalize a `Rat` to canonical form.
pub fn internal_rat_norm(z: &mut Rat) -> Error {
    if internal_int_is_zero(&z.a) {
        z.a.sign = Sign::Zero_or_Positive;
        return rat_set_one_int(&mut z.b);
    }
    if internal_int_is_zero(&z.b) {
        return Error::Division_by_Zero;
    }
    let negative = z.a.sign != z.b.sign;
    z.a.sign = Sign::Zero_or_Positive;
    z.b.sign = Sign::Zero_or_Positive;
    if rat_is_one_int(&z.b) {
        if negative {
            z.a.sign = Sign::Negative;
        }
        return Error::None;
    }
    if z.a.used == 1 && z.b.used == 1 {
        let g = _private_gcd_u64(z.a.digit[0], z.b.digit[0]);
        z.a.digit[0] /= g;
        z.b.digit[0] /= g;
    } else {
        let mut g = Int::new();
        let err = internal_int_gcd(&mut g, &z.a, &z.b);
        if err != Error::None {
            return err;
        }
        if g.used == 1 && g.digit[0] == 1 {
            // already reduced
        } else if g.used == 1 {
            let acopy = z.a.clone();
            let res = internal_int_divmod_digit(Some(&mut z.a), &acopy, g.digit[0]);
            if res.1 != Error::None {
                return res.1;
            }
            let bcopy = z.b.clone();
            let res2 = internal_int_divmod_digit(Some(&mut z.b), &bcopy, g.digit[0]);
            if res2.1 != Error::None {
                return res2.1;
            }
        } else {
            let acopy = z.a.clone();
            let err = internal_int_div(&mut z.a, &acopy, &g);
            if err != Error::None {
                return err;
            }
            let bcopy = z.b.clone();
            let err = internal_int_div(&mut z.b, &bcopy, &g);
            if err != Error::None {
                return err;
            }
        }
    }
    if negative {
        z.a.sign = Sign::Negative;
    }
    return Error::None;
}

/// Return the sign of a `Rat`.
pub fn rat_sign(z: &Rat) -> Sign {
    return z.a.sign;
}

/// Return whether a `Rat` is an integer.
pub fn rat_is_int(z: &Rat) -> bool {
    if z.a.flags.contains(Flags::NAN) || z.a.flags.contains(Flags::INF) {
        return false;
    }
    return internal_int_is_zero(&z.a) || rat_is_one_int(&z.b);
}

/// Return whether a `Rat` is zero.
pub fn rat_is_zero(z: &Rat) -> bool {
    return internal_int_is_zero(&z.a);
}

/// Add two `Rat`s.
pub fn rat_add_rat(dst: &mut Rat, x: &Rat, y: &Rat) -> Error {
    let err = error_if_immutable(&dst.a);
    if err != Error::None {
        return err;
    }
    let err = error_if_immutable(&dst.b);
    if err != Error::None {
        return err;
    }
    let err = rat_check(x);
    if err != Error::None {
        return err;
    }
    let err = rat_check(y);
    if err != Error::None {
        return err;
    }
    rat_clear_non_finite(dst);
    if internal_int_is_zero(&x.a) {
        return rat_set_rat_internal(dst, y, false);
    }
    if internal_int_is_zero(&y.a) {
        return rat_set_rat_internal(dst, x, false);
    }
    let mut n1 = Int::new();
    let mut n2 = Int::new();
    let mut d = Int::new();
    let err = internal_int_mul(&mut n1, &x.a, &y.b);
    if err != Error::None {
        return err;
    }
    let err = internal_int_mul(&mut n2, &y.a, &x.b);
    if err != Error::None {
        return err;
    }
    let n1copy = n1.clone();
    let err = internal_int_add_signed(&mut n1, &n1copy, &n2);
    if err != Error::None {
        return err;
    }
    let err = internal_int_mul(&mut d, &x.b, &y.b);
    if err != Error::None {
        return err;
    }
    let err = rat_copy_int(&mut dst.a, &n1, false);
    if err != Error::None {
        return err;
    }
    let err = rat_copy_int(&mut dst.b, &d, false);
    if err != Error::None {
        return err;
    }
    return internal_rat_norm(dst);
}

/// Subtract two `Rat`s.
pub fn rat_sub_rat(dst: &mut Rat, x: &Rat, y: &Rat) -> Error {
    let err = error_if_immutable(&dst.a);
    if err != Error::None {
        return err;
    }
    let err = error_if_immutable(&dst.b);
    if err != Error::None {
        return err;
    }
    let err = rat_check(x);
    if err != Error::None {
        return err;
    }
    let err = rat_check(y);
    if err != Error::None {
        return err;
    }
    rat_clear_non_finite(dst);
    if internal_int_is_zero(&y.a) {
        return rat_set_rat_internal(dst, x, false);
    }
    if internal_int_is_zero(&x.a) {
        return rat_set_rat_internal(dst, y, true);
    }
    let mut n1 = Int::new();
    let mut n2 = Int::new();
    let mut d = Int::new();
    let err = internal_int_mul(&mut n1, &x.a, &y.b);
    if err != Error::None {
        return err;
    }
    let err = internal_int_mul(&mut n2, &y.a, &x.b);
    if err != Error::None {
        return err;
    }
    let n1copy = n1.clone();
    let err = internal_int_sub_signed(&mut n1, &n1copy, &n2);
    if err != Error::None {
        return err;
    }
    let err = internal_int_mul(&mut d, &x.b, &y.b);
    if err != Error::None {
        return err;
    }
    let err = rat_copy_int(&mut dst.a, &n1, false);
    if err != Error::None {
        return err;
    }
    let err = rat_copy_int(&mut dst.b, &d, false);
    if err != Error::None {
        return err;
    }
    return internal_rat_norm(dst);
}

/// Multiply two `Rat`s.
pub fn rat_mul_rat(dst: &mut Rat, x: &Rat, y: &Rat) -> Error {
    let err = error_if_immutable(&dst.a);
    if err != Error::None {
        return err;
    }
    let err = error_if_immutable(&dst.b);
    if err != Error::None {
        return err;
    }
    let err = rat_check(x);
    if err != Error::None {
        return err;
    }
    let err = rat_check(y);
    if err != Error::None {
        return err;
    }
    rat_clear_non_finite(dst);
    if internal_int_is_zero(&x.a) || internal_int_is_zero(&y.a) {
        return rat_set_zero(dst);
    }
    let mut n = Int::new();
    let mut d = Int::new();
    let err = internal_int_mul(&mut n, &x.a, &y.a);
    if err != Error::None {
        return err;
    }
    let err = internal_int_mul(&mut d, &x.b, &y.b);
    if err != Error::None {
        return err;
    }
    let err = rat_copy_int(&mut dst.a, &n, false);
    if err != Error::None {
        return err;
    }
    let err = rat_copy_int(&mut dst.b, &d, false);
    if err != Error::None {
        return err;
    }
    return internal_rat_norm(dst);
}

/// Divide two `Rat`s.
pub fn rat_div_rat(dst: &mut Rat, x: &Rat, y: &Rat) -> Error {
    let err = error_if_immutable(&dst.a);
    if err != Error::None {
        return err;
    }
    let err = error_if_immutable(&dst.b);
    if err != Error::None {
        return err;
    }
    let err = rat_check(x);
    if err != Error::None {
        return err;
    }
    let err = rat_check(y);
    if err != Error::None {
        return err;
    }
    if internal_int_is_zero(&y.a) {
        return Error::Division_by_Zero;
    }
    rat_clear_non_finite(dst);
    if internal_int_is_zero(&x.a) {
        return rat_set_zero(dst);
    }
    let mut n = Int::new();
    let mut d = Int::new();
    let err = internal_int_mul(&mut n, &x.a, &y.b);
    if err != Error::None {
        return err;
    }
    let err = internal_int_mul(&mut d, &x.b, &y.a);
    if err != Error::None {
        return err;
    }
    let err = rat_copy_int(&mut dst.a, &n, false);
    if err != Error::None {
        return err;
    }
    let err = rat_copy_int(&mut dst.b, &d, false);
    if err != Error::None {
        return err;
    }
    return internal_rat_norm(dst);
}

/// Square a `Rat`.
pub fn rat_sqr(dst: &mut Rat, src: &Rat) -> Error {
    return rat_mul_rat(dst, src, src);
}

/// Absolute value of a `Rat`.
pub fn rat_abs(dst: &mut Rat, x: &Rat) -> Error {
    let err = rat_set_rat(dst, x);
    if err != Error::None {
        return err;
    }
    let acopy = dst.a.clone();
    return internal_int_abs(&mut dst.a, &acopy);
}

/// Negation of a `Rat`.
pub fn rat_neg(dst: &mut Rat, x: &Rat) -> Error {
    let err = rat_set_rat(dst, x);
    if err != Error::None {
        return err;
    }
    let acopy = dst.a.clone();
    return internal_int_neg(&mut dst.a, &acopy);
}

/// Return whether a `Rat` is positive.
pub fn rat_is_positive(z: &Rat) -> (bool, Error) {
    let err = rat_check(z);
    if err != Error::None {
        return (false, err);
    }
    return (z.a.sign == z.b.sign, Error::None);
}

/// Return whether a `Rat` is negative.
pub fn rat_is_negative(z: &Rat) -> (bool, Error) {
    let err = rat_check(z);
    if err != Error::None {
        return (false, err);
    }
    return (z.a.sign != z.b.sign, Error::None);
}

/// Return whether a `Rat` is an even integer.
pub fn rat_is_even(z: &Rat) -> (bool, Error) {
    let err = rat_check(z);
    if err != Error::None {
        return (false, err);
    }
    return (rat_is_int(z) && internal_int_is_even(&z.a), Error::None);
}

/// Return whether a `Rat` is an odd integer.
pub fn rat_is_odd(z: &Rat) -> (bool, Error) {
    let err = rat_check(z);
    if err != Error::None {
        return (false, err);
    }
    return (rat_is_int(z) && internal_int_is_odd(&z.a), Error::None);
}

/// Compare two `Rat`s.
pub fn rat_compare(x: &Rat, y: &Rat) -> (isize, Error) {
    let err = rat_check(x);
    if err != Error::None {
        return (0, err);
    }
    let err = rat_check(y);
    if err != Error::None {
        return (0, err);
    }
    let x_sign: isize;
    if x.a.used == 0 {
        x_sign = 0;
    } else if x.a.sign == Sign::Negative {
        x_sign = -1;
    } else {
        x_sign = 1;
    }
    let y_sign: isize;
    if y.a.used == 0 {
        y_sign = 0;
    } else if y.a.sign == Sign::Negative {
        y_sign = -1;
    } else {
        y_sign = 1;
    }
    if x_sign < y_sign {
        return (-1, Error::None);
    }
    if x_sign > y_sign {
        return (1, Error::None);
    }
    if x_sign == 0 {
        return (0, Error::None);
    }
    let magnitude: isize;
    if rat_is_small(x) && rat_is_small(y) {
        let xw = rat_words(x);
        let yw = rat_words(y);
        let left = (xw.0 as u128) * (yw.1 as u128);
        let right = (yw.0 as u128) * (xw.1 as u128);
        if left < right {
            magnitude = -1;
        } else if left > right {
            magnitude = 1;
        } else {
            magnitude = 0;
        }
    } else if rat_is_one_int(&x.b) && rat_is_one_int(&y.b) {
        magnitude = internal_int_compare_magnitude(&x.a, &y.a);
    } else {
        let mut l = Int::new();
        let mut r = Int::new();
        let err = internal_int_mul(&mut l, &x.a, &y.b);
        if err != Error::None {
            return (0, err);
        }
        let err = internal_int_mul(&mut r, &y.a, &x.b);
        if err != Error::None {
            return (0, err);
        }
        magnitude = internal_int_compare_magnitude(&l, &r);
    }
    return (magnitude * x_sign, Error::None);
}

/// Add an `Int` to a `Rat`.
pub fn rat_add_int(dst: &mut Rat, x: &Rat, y: &Int) -> Error {
    let err = error_if_immutable(&dst.a);
    if err != Error::None {
        return err;
    }
    let err = error_if_immutable(&dst.b);
    if err != Error::None {
        return err;
    }
    let err = rat_check(x);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(y);
    if err != Error::None {
        return err;
    }
    let mut n = Rat::default();
    let err = rat_set_int(&mut n, y);
    if err != Error::None {
        return err;
    }
    return rat_add_rat(dst, x, &n);
}

/// Subtract an `Int` from a `Rat`.
pub fn rat_sub_int(dst: &mut Rat, x: &Rat, y: &Int) -> Error {
    let err = error_if_immutable(&dst.a);
    if err != Error::None {
        return err;
    }
    let err = error_if_immutable(&dst.b);
    if err != Error::None {
        return err;
    }
    let err = rat_check(x);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(y);
    if err != Error::None {
        return err;
    }
    let mut n = Rat::default();
    let err = rat_set_int(&mut n, y);
    if err != Error::None {
        return err;
    }
    return rat_sub_rat(dst, x, &n);
}

/// Multiply a `Rat` by an `Int`.
pub fn rat_mul_int(dst: &mut Rat, x: &Rat, y: &Int) -> Error {
    let err = error_if_immutable(&dst.a);
    if err != Error::None {
        return err;
    }
    let err = error_if_immutable(&dst.b);
    if err != Error::None {
        return err;
    }
    let err = rat_check(x);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(y);
    if err != Error::None {
        return err;
    }
    let mut n = Rat::default();
    let err = rat_set_int(&mut n, y);
    if err != Error::None {
        return err;
    }
    return rat_mul_rat(dst, x, &n);
}

/// Divide a `Rat` by an `Int`.
pub fn rat_div_int(dst: &mut Rat, x: &Rat, y: &Int) -> Error {
    let err = error_if_immutable(&dst.a);
    if err != Error::None {
        return err;
    }
    let err = error_if_immutable(&dst.b);
    if err != Error::None {
        return err;
    }
    let err = rat_check(x);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(y);
    if err != Error::None {
        return err;
    }
    if internal_int_is_zero(y) {
        return Error::Division_by_Zero;
    }
    let mut n = Rat::default();
    let err = rat_set_int(&mut n, y);
    if err != Error::None {
        return err;
    }
    return rat_div_rat(dst, x, &n);
}

/// Add a `Rat` to an `Int`.
pub fn int_add_rat(dst: &mut Rat, x: &Int, y: &Rat) -> Error {
    let err = error_if_immutable(&dst.a);
    if err != Error::None {
        return err;
    }
    let err = error_if_immutable(&dst.b);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(x);
    if err != Error::None {
        return err;
    }
    let mut n = Rat::default();
    let err = rat_set_int(&mut n, x);
    if err != Error::None {
        return err;
    }
    return rat_add_rat(dst, &n, y);
}

/// Subtract a `Rat` from an `Int`.
pub fn int_sub_rat(dst: &mut Rat, x: &Int, y: &Rat) -> Error {
    let err = error_if_immutable(&dst.a);
    if err != Error::None {
        return err;
    }
    let err = error_if_immutable(&dst.b);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(x);
    if err != Error::None {
        return err;
    }
    let mut n = Rat::default();
    let err = rat_set_int(&mut n, x);
    if err != Error::None {
        return err;
    }
    return rat_sub_rat(dst, &n, y);
}

/// Multiply an `Int` by a `Rat`.
pub fn int_mul_rat(dst: &mut Rat, x: &Int, y: &Rat) -> Error {
    let err = error_if_immutable(&dst.a);
    if err != Error::None {
        return err;
    }
    let err = error_if_immutable(&dst.b);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(x);
    if err != Error::None {
        return err;
    }
    let mut n = Rat::default();
    let err = rat_set_int(&mut n, x);
    if err != Error::None {
        return err;
    }
    return rat_mul_rat(dst, &n, y);
}

/// Divide an `Int` by a `Rat`.
pub fn int_div_rat(dst: &mut Rat, x: &Int, y: &Rat) -> Error {
    let err = error_if_immutable(&dst.a);
    if err != Error::None {
        return err;
    }
    let err = error_if_immutable(&dst.b);
    if err != Error::None {
        return err;
    }
    let err = rat_check(y);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(x);
    if err != Error::None {
        return err;
    }
    if internal_int_is_zero(&y.a) {
        return Error::Division_by_Zero;
    }
    let mut n = Rat::default();
    let err = rat_set_int(&mut n, x);
    if err != Error::None {
        return err;
    }
    return rat_div_rat(dst, &n, y);
}

fn rat_to_float_impl(z: &Rat, msize: i32, esize: i32, ebias: i32, emin: i32) -> (f64, bool, Error) {
    let a = &z.a;
    let b = &z.b;
    if a.flags.contains(Flags::NAN) {
        return (f64::NAN, false, Error::None);
    }
    if a.flags.contains(Flags::INF) {
        if a.sign == Sign::Negative {
            return (f64::NEG_INFINITY, false, Error::None);
        }
        return (f64::INFINITY, false, Error::None);
    }
    let alen = internal_count_bits(a);
    if alen == 0 {
        return (0.0, true, Error::None);
    }
    let blen = internal_count_bits(b);
    if blen == 0 {
        return (f64::NAN, false, Error::Division_by_Zero);
    }
    let has_sign = a.sign != b.sign;
    let msize1 = msize + 1;
    let msize2 = msize + 2;
    if alen <= msize1 as usize && blen <= msize1 as usize {
        let n = a.digit[0];
        let d = b.digit[0];
        let mut f = (n as f64) / (d as f64);
        let exact = n % (d >> d.trailing_zeros()) == 0;
        if has_sign {
            f = -f;
        }
        return (f, exact, Error::None);
    }
    let mut exp = alen as i32 - blen as i32;
    let mut a2 = Int::new();
    let mut b2 = Int::new();
    let err = internal_int_abs(&mut a2, a);
    if err != Error::None {
        return (0.0, false, err);
    }
    let err = internal_int_abs(&mut b2, b);
    if err != Error::None {
        return (0.0, false, err);
    }
    let shift = msize2 - exp;
    if shift > 0 {
        let a2copy = a2.clone();
        let err = internal_int_shl(&mut a2, &a2copy, shift as isize);
        if err != Error::None {
            return (0.0, false, err);
        }
    } else if shift < 0 {
        let b2copy = b2.clone();
        let err = internal_int_shl(&mut b2, &b2copy, (-shift) as isize);
        if err != Error::None {
            return (0.0, false, err);
        }
    }
    let mut q = Int::new();
    let mut r = Int::new();
    let err = internal_int_divmod(Some(&mut q), Some(&mut r), &a2, &b2);
    if err != Error::None {
        return (0.0, false, err);
    }
    let mut has_rem = !internal_int_is_zero(&r);
    let mut mantissa = match internal_int_get::<u64>(&q) {
        (v, Error::None) => v,
        (_, e) => return (0.0, false, e),
    };
    if (mantissa >> msize2) == 1 {
        if (mantissa & 1) == 1 {
            has_rem = true;
        }
        mantissa >>= 1;
        exp += 1;
    }
    if emin - msize <= exp && exp <= emin {
        let shift = (emin - (exp - 1)) as u32;
        let lost_bits = mantissa & ((1u64 << shift) - 1);
        if lost_bits != 0 {
            has_rem = true;
        }
        mantissa >>= shift;
        exp = 2 - ebias;
    }
    let mut exact = !has_rem;
    if (mantissa & 1) != 0 {
        exact = false;
        if has_rem || (mantissa & 2) != 0 {
            mantissa += 1;
            if mantissa >= (1u64 << msize2) {
                mantissa >>= 1;
                exp += 1;
            }
        }
    }
    mantissa >>= 1;
    let mut f = ldexp_f64(mantissa as f64, exp - msize1);
    if f.is_infinite() || f == 0.0 {
        exact = false;
    }
    if has_sign {
        f = -f.abs();
    }
    let _ = esize;
    return (f, exact, Error::None);
}

/// Convert a `Rat` to `f16`.
pub fn rat_to_f16(z: &Rat) -> (f16, bool, Error) {
    let res = rat_to_float_impl(z, 10, 5, 15, -14);
    let f = f16::from_f64(res.0);
    let mut exact = res.1;
    if !internal_int_is_zero(&z.a) && (f.is_inf() || (f.to_bits() & 0x7fff) == 0) {
        exact = false;
    }
    return (f, exact, res.2);
}

/// Convert a `Rat` to `f32`.
pub fn rat_to_f32(z: &Rat) -> (f32, bool, Error) {
    let res = rat_to_float_impl(z, 23, 8, 127, -126);
    let f = res.0 as f32;
    let mut exact = res.1;
    if !internal_int_is_zero(&z.a) && (f.is_infinite() || f == 0.0) {
        exact = false;
    }
    return (f, exact, res.2);
}

/// Convert a `Rat` to `f64`.
pub fn rat_to_f64(z: &Rat) -> (f64, bool, Error) {
    return rat_to_float_impl(z, 52, 11, 1023, -1022);
}
