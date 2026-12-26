//! Two's-complement logical operations on `Int`.

use crate::common::*;
use crate::int::*;

fn to_twos(a: &Int, used: usize) -> Vec<u64> {
    let mut out = vec![0u64; used];
    if a.sign == Sign::Zero_or_Positive {
        let mut i = 0usize;
        while i < used {
            if i < a.used {
                out[i] = a.digit[i];
            } else {
                out[i] = 0;
            }
            i += 1;
        }
        return out;
    }
    let mut carry = 1u128;
    let mut i = 0usize;
    while i < used {
        let add: u128;
        if i >= a.used {
            add = _MASK as u128;
        } else {
            add = ((!a.digit[i]) & _MASK) as u128;
        }
        carry += add;
        out[i] = (carry & _MASK as u128) as u64;
        carry >>= _DIGIT_BITS;
        i += 1;
    }
    return out;
}

fn from_twos(r: &mut [u64], negative: bool) {
    if !negative {
        return;
    }
    let mut carry = 1u128;
    let mut i = 0usize;
    while i < r.len() {
        carry += ((!r[i]) & _MASK) as u128;
        r[i] = (carry & _MASK as u128) as u64;
        carry >>= _DIGIT_BITS;
        i += 1;
    }
    return;
}

/// Two's-complement bitwise AND.
pub fn internal_int_and(dest: &mut Int, a: &Int, b: &Int) -> Error {
    let mut used = a.used;
    if b.used > used {
        used = b.used;
    }
    used += 1;
    let x = to_twos(a, used);
    let y = to_twos(b, used);
    let neg_a = internal_int_is_negative(a);
    let neg_b = internal_int_is_negative(b);
    let neg = neg_a && neg_b;
    let mut r = vec![0u64; used];
    let mut i = 0usize;
    while i < used {
        r[i] = x[i] & y[i];
        i += 1;
    }
    from_twos(&mut r, neg);
    let sign = if neg {
        Sign::Negative
    } else {
        Sign::Zero_or_Positive
    };
    return assign_mag(dest, &r, sign, false);
}

/// Two's-complement bitwise AND.
pub fn internal_and(dest: &mut Int, a: &Int, b: &Int) -> Error {
    return internal_int_and(dest, a, b);
}

/// Two's-complement bitwise OR.
pub fn internal_int_or(dest: &mut Int, a: &Int, b: &Int) -> Error {
    let mut used = a.used;
    if b.used > used {
        used = b.used;
    }
    used += 1;
    let x = to_twos(a, used);
    let y = to_twos(b, used);
    let neg_a = internal_int_is_negative(a);
    let neg_b = internal_int_is_negative(b);
    let neg = neg_a || neg_b;
    let mut r = vec![0u64; used];
    let mut i = 0usize;
    while i < used {
        r[i] = x[i] | y[i];
        i += 1;
    }
    from_twos(&mut r, neg);
    let sign = if neg {
        Sign::Negative
    } else {
        Sign::Zero_or_Positive
    };
    return assign_mag(dest, &r, sign, false);
}

/// Two's-complement bitwise OR.
pub fn internal_or(dest: &mut Int, a: &Int, b: &Int) -> Error {
    return internal_int_or(dest, a, b);
}

/// Two's-complement bitwise XOR.
pub fn internal_int_xor(dest: &mut Int, a: &Int, b: &Int) -> Error {
    let mut used = a.used;
    if b.used > used {
        used = b.used;
    }
    used += 1;
    let x = to_twos(a, used);
    let y = to_twos(b, used);
    let neg_a = internal_int_is_negative(a);
    let neg_b = internal_int_is_negative(b);
    let neg = neg_a != neg_b;
    let mut r = vec![0u64; used];
    let mut i = 0usize;
    while i < used {
        r[i] = x[i] ^ y[i];
        i += 1;
    }
    from_twos(&mut r, neg);
    let sign = if neg {
        Sign::Negative
    } else {
        Sign::Zero_or_Positive
    };
    return assign_mag(dest, &r, sign, false);
}

/// Two's-complement bitwise XOR.
pub fn internal_xor(dest: &mut Int, a: &Int, b: &Int) -> Error {
    return internal_int_xor(dest, a, b);
}

/// Two's-complement bitwise complement.
pub fn internal_int_complement(dest: &mut Int, src: &Int) -> Error {
    let mut t = Int::new();
    let err = internal_int_neg(&mut t, src);
    if err != Error::None {
        return err;
    }
    return internal_int_sub_digit(dest, &t, 1);
}

/// Two's-complement bitwise complement.
pub fn internal_complement(dest: &mut Int, src: &Int) -> Error {
    return internal_int_complement(dest, src);
}

/// Two's-complement bitwise AND.
pub fn int_bit_and(dest: &mut Int, a: &Int, b: &Int) -> Error {
    let err = error_if_immutable(dest);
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
    clear_non_finite(dest);
    return internal_int_and(dest, a, b);
}

/// Two's-complement bitwise AND.
pub fn bit_and(dest: &mut Int, a: &Int, b: &Int) -> Error {
    return int_bit_and(dest, a, b);
}

/// Two's-complement bitwise OR.
pub fn int_bit_or(dest: &mut Int, a: &Int, b: &Int) -> Error {
    let err = error_if_immutable(dest);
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
    clear_non_finite(dest);
    return internal_int_or(dest, a, b);
}

/// Two's-complement bitwise OR.
pub fn bit_or(dest: &mut Int, a: &Int, b: &Int) -> Error {
    return int_bit_or(dest, a, b);
}

/// Two's-complement bitwise XOR.
pub fn int_bit_xor(dest: &mut Int, a: &Int, b: &Int) -> Error {
    let err = error_if_immutable(dest);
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
    clear_non_finite(dest);
    return internal_int_xor(dest, a, b);
}

/// Two's-complement bitwise XOR.
pub fn bit_xor(dest: &mut Int, a: &Int, b: &Int) -> Error {
    return int_bit_xor(dest, a, b);
}

/// Two's-complement bitwise complement.
pub fn int_bit_complement(dest: &mut Int, src: &Int) -> Error {
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(src);
    if err != Error::None {
        return err;
    }
    clear_non_finite(dest);
    return internal_int_complement(dest, src);
}

/// Two's-complement bitwise complement.
pub fn bit_complement(dest: &mut Int, src: &Int) -> Error {
    return int_bit_complement(dest, src);
}
