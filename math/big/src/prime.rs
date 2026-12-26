//! Primality testing, prime generation, modular exponentiation and related number-theoretic helpers.

use crate::common::*;
use crate::int::*;
use crate::private::_private_prime_table;
use crate::radix::int_atoi;

/// Return whether an `Int` is divisible by one of the small primes.
pub fn internal_int_prime_is_divisible(a: &Int) -> (bool, Error) {
    let mut i = 0usize;
    while i < _private_prime_table.len() {
        let prime = _private_prime_table[i];
        let rem = int_mod_digit(a, prime);
        if rem.1 != Error::None {
            return (false, rem.1);
        }
        if rem.0 == 0 {
            return (true, Error::None);
        }
        i += 1;
    }
    return (false, Error::None);
}

/// Return whether an `Int` is divisible by one of the small primes.
pub fn internal_int_prime_is_divisible_default(a: &Int) -> (bool, Error) {
    return internal_int_prime_is_divisible(a);
}

fn exponent_mod(res: &mut Int, g: &Int, x: &Int, p: &Int) -> Error {
    let mut result = Int::new();
    let err = internal_one(&mut result);
    if err != Error::None {
        return err;
    }
    let mut base = Int::new();
    let err = internal_int_mod(&mut base, g, p);
    if err != Error::None {
        return err;
    }
    let mut exp = Int::new();
    let err = internal_int_copy(&mut exp, x, false);
    if err != Error::None {
        return err;
    }
    while exp.used > 0 {
        if internal_int_is_odd(&exp) {
            let rcopy = result.clone();
            let err = internal_int_mulmod(&mut result, &rcopy, &base, p);
            if err != Error::None {
                return err;
            }
        }
        let ecopy = exp.clone();
        let err = internal_int_shr(&mut exp, &ecopy, 1);
        if err != Error::None {
            return err;
        }
        if exp.used > 0 {
            let bcopy = base.clone();
            let err = internal_int_sqrmod(&mut base, &bcopy, p);
            if err != Error::None {
                return err;
            }
        }
    }
    return internal_int_copy(res, &result, false);
}

/// Compute `res = G^X mod P`.
pub fn internal_int_power_modulo(res: &mut Int, g: &Int, x: &Int, p: &Int) -> Error {
    if internal_int_is_negative(p) {
        return Error::Invalid_Argument;
    }
    if internal_eq(p, &{
        let mut one = Int::new();
        let _ = internal_one(&mut one);
        one
    }) {
        return internal_int_clear(res, false);
    }
    if internal_int_is_negative(x) {
        let mut tmp_g = Int::new();
        let mut tmp_x = Int::new();
        let err = internal_int_inverse_modulo(&mut tmp_g, g, p);
        if err != Error::None {
            return err;
        }
        let err = internal_int_abs(&mut tmp_x, x);
        if err != Error::None {
            return err;
        }
        return exponent_mod(res, &tmp_g, &tmp_x, p);
    }
    return exponent_mod(res, g, x, p);
}

/// Compute `res = G^X mod P`.
pub fn internal_int_exponent_mod(res: &mut Int, g: &Int, x: &Int, p: &Int) -> Error {
    return internal_int_power_modulo(res, g, x, p);
}

/// Compute `res = G^X mod P`.
pub fn internal_int_powmod(res: &mut Int, g: &Int, x: &Int, p: &Int) -> Error {
    return internal_int_power_modulo(res, g, x, p);
}

/// Compute `res = G^X mod P`.
pub fn internal_powmod(res: &mut Int, g: &Int, x: &Int, p: &Int) -> Error {
    return internal_int_power_modulo(res, g, x, p);
}

/// Compute the modular inverse of `a` modulo `b`.
pub fn internal_int_inverse_modulo(dest: &mut Int, a: &Int, b: &Int) -> Error {
    if internal_int_is_positive(a)
        && internal_eq(b, &{
            let mut one = Int::new();
            let _ = internal_one(&mut one);
            one
        })
    {
        return internal_int_clear(dest, false);
    }
    if internal_int_is_negative(b)
        || !internal_int_greater_than(b, &{
            let mut one = Int::new();
            let _ = internal_one(&mut one);
            one
        })
    {
        return Error::Invalid_Argument;
    }
    let mut a_mod = Int::new();
    let err = internal_int_mod(&mut a_mod, a, b);
    if err != Error::None {
        return err;
    }
    if internal_int_is_zero(&a_mod) {
        return Error::Invalid_Argument;
    }
    let mut old_r = Int::new();
    let mut r = Int::new();
    let err = internal_int_copy(&mut old_r, b, false);
    if err != Error::None {
        return err;
    }
    let err = internal_int_copy(&mut r, &a_mod, false);
    if err != Error::None {
        return err;
    }
    let mut old_s = Int::new();
    let mut s = Int::new();
    let err = internal_one(&mut s);
    if err != Error::None {
        return err;
    }
    while !internal_int_is_zero(&r) {
        let mut q = Int::new();
        let err = internal_int_div(&mut q, &old_r, &r);
        if err != Error::None {
            return err;
        }
        let mut t = Int::new();
        let err = internal_int_mul(&mut t, &q, &r);
        if err != Error::None {
            return err;
        }
        let mut new_r = Int::new();
        let err = internal_int_sub_signed(&mut new_r, &old_r, &t);
        if err != Error::None {
            return err;
        }
        let err = internal_int_mul(&mut t, &q, &s);
        if err != Error::None {
            return err;
        }
        let mut new_s = Int::new();
        let err = internal_int_sub_signed(&mut new_s, &old_s, &t);
        if err != Error::None {
            return err;
        }
        old_r = r;
        r = new_r;
        old_s = s;
        s = new_s;
    }
    if !internal_eq(&old_r, &{
        let mut one = Int::new();
        let _ = internal_one(&mut one);
        one
    }) {
        return Error::Invalid_Argument;
    }
    let err = internal_int_mod(dest, &old_s, b);
    if err != Error::None {
        return err;
    }
    return Error::None;
}

/// Compute the modular inverse of `a` modulo `b`.
pub fn internal_int_invmod(dest: &mut Int, a: &Int, b: &Int) -> Error {
    return internal_int_inverse_modulo(dest, a, b);
}

/// Compute the modular inverse of `a` modulo `b`.
pub fn internal_invmod(dest: &mut Int, a: &Int, b: &Int) -> Error {
    return internal_int_inverse_modulo(dest, a, b);
}

/// Compute the Kronecker/Legendre symbol `(a|p)`.
pub fn internal_int_kronecker(a: &Int, p: &Int) -> (isize, Error) {
    let table: [isize; 8] = [0, 1, 0, -1, 0, -1, 0, 1];
    if internal_int_is_zero(p) {
        if a.used == 1 && a.digit[0] == 1 {
            return (1, Error::None);
        }
        return (0, Error::None);
    }
    if internal_int_is_even(a) && internal_int_is_even(p) {
        return (0, Error::None);
    }
    let mut a1 = Int::new();
    let mut p1 = Int::new();
    let err = internal_int_copy(&mut a1, a, false);
    if err != Error::None {
        return (0, err);
    }
    let err = internal_int_copy(&mut p1, p, false);
    if err != Error::None {
        return (0, err);
    }
    let v = internal_int_count_lsb(&p1);
    if v.1 != Error::None {
        return (0, v.1);
    }
    let p1copy = p1.clone();
    let err = internal_int_shr(&mut p1, &p1copy, v.0 as isize);
    if err != Error::None {
        return (0, err);
    }
    let mut k: isize;
    if (v.0 & 1) == 0 {
        k = 1;
    } else {
        let idx = if a.used > 0 {
            (a.digit[0] & 7) as usize
        } else {
            0
        };
        k = table[idx];
    }
    if internal_int_is_negative(&p1) {
        p1.sign = Sign::Zero_or_Positive;
        if internal_int_is_negative(&a1) {
            k = -k;
        }
    }
    let mut r = Int::new();
    let err = internal_int_clear(&mut r, false);
    if err != Error::None {
        return (0, err);
    }
    loop {
        if internal_int_is_zero(&a1) {
            if internal_eq(&p1, &{
                let mut one = Int::new();
                let _ = internal_one(&mut one);
                one
            }) {
                return (k, Error::None);
            }
            return (0, Error::None);
        }
        let v2 = internal_int_count_lsb(&a1);
        if v2.1 != Error::None {
            return (0, v2.1);
        }
        let a1copy = a1.clone();
        let err = internal_int_shr(&mut a1, &a1copy, v2.0 as isize);
        if err != Error::None {
            return (0, err);
        }
        if (v2.0 & 1) == 1 {
            let idx = if p1.used > 0 {
                (p1.digit[0] & 7) as usize
            } else {
                0
            };
            k = k * table[idx];
        }
        if internal_int_is_negative(&a1) {
            if ((a1.digit[0].wrapping_add(1)) & p1.digit[0] & 2) != 0 {
                k = -k;
            }
        } else if (a1.digit[0] & p1.digit[0] & 2) != 0 {
            k = -k;
        }
        let err = internal_int_copy(&mut r, &a1, false);
        if err != Error::None {
            return (0, err);
        }
        r.sign = Sign::Zero_or_Positive;
        let err = internal_int_mod(&mut a1, &p1, &r);
        if err != Error::None {
            return (0, err);
        }
        let err = internal_int_copy(&mut p1, &r, false);
        if err != Error::None {
            return (0, err);
        }
    }
}

/// Miller-Rabin test of `a` to base `b`.
pub fn internal_int_prime_miller_rabin(a: &Int, b: &Int) -> (bool, Error) {
    let mut one = Int::new();
    let err = internal_one(&mut one);
    if err != Error::None {
        return (false, err);
    }
    if internal_lte(b, &one) {
        return (false, Error::Invalid_Argument);
    }
    let mut n1 = Int::new();
    let err = internal_int_copy(&mut n1, a, false);
    if err != Error::None {
        return (false, err);
    }
    let n1copy = n1.clone();
    let err = internal_int_sub_digit(&mut n1, &n1copy, 1);
    if err != Error::None {
        return (false, err);
    }
    let mut r = Int::new();
    let err = internal_int_copy(&mut r, &n1, false);
    if err != Error::None {
        return (false, err);
    }
    let s = internal_int_count_lsb(&r);
    if s.1 != Error::None {
        return (false, s.1);
    }
    let rcopy = r.clone();
    let err = internal_int_shr(&mut r, &rcopy, s.0 as isize);
    if err != Error::None {
        return (false, err);
    }
    let mut y = Int::new();
    let err = exponent_mod(&mut y, b, &r, a);
    if err != Error::None {
        return (false, err);
    }
    if !internal_eq(&y, &one) && !internal_eq(&y, &n1) {
        let mut j = 1usize;
        while j <= s.0 - 1 && !internal_eq(&y, &n1) {
            let ycopy = y.clone();
            let err = internal_int_sqrmod(&mut y, &ycopy, a);
            if err != Error::None {
                return (false, err);
            }
            if internal_eq(&y, &one) {
                return (false, Error::None);
            }
            j += 1;
        }
        if !internal_eq(&y, &n1) {
            return (false, Error::None);
        }
    }
    return (true, Error::None);
}

/// Frobenius-Underwood primality test.
pub fn internal_int_prime_frobenius_underwood(n: &Int) -> (bool, Error) {
    const FROBENIUS_UNDERWOOD_A: isize = 32764;
    let mut t1z = Int::new();
    let mut t2z = Int::new();
    let mut np1z = Int::new();
    let mut sz = Int::new();
    let mut tz = Int::new();
    let mut a = 0isize;
    let mut found = false;
    while a < FROBENIUS_UNDERWOOD_A {
        let skip = a == 2
            || a == 4
            || a == 7
            || a == 8
            || a == 10
            || a == 14
            || a == 18
            || a == 23
            || a == 26
            || a == 28;
        if !skip {
            let err = internal_int_set_from_integer(&mut t1z, (a * a - 4) as i64, false);
            if err != Error::None {
                return (false, err);
            }
            let j = internal_int_kronecker(&t1z, n);
            if j.1 != Error::None {
                return (false, j.1);
            }
            if j.0 == -1 {
                found = true;
                break;
            }
            if j.0 == 0 {
                return (false, Error::None);
            }
        }
        a += 1;
    }
    if !found {
        return (false, Error::Max_Iterations_Reached);
    }
    let err = internal_int_set_from_integer(&mut t1z, ((a + 4) * (2 * a + 5)) as i64, false);
    if err != Error::None {
        return (false, err);
    }
    let t1copy = t1z.clone();
    let err = internal_int_gcd(&mut t1z, &t1copy, n);
    if err != Error::None {
        return (false, err);
    }
    if !(t1z.used == 1 && t1z.digit[0] == 1) {
        return (false, Error::None);
    }
    let ap2 = a + 2;
    let err = internal_int_add_digit(&mut np1z, n, 1);
    if err != Error::None {
        return (false, err);
    }
    let err = internal_int_set_from_integer(&mut sz, 1i32, false);
    if err != Error::None {
        return (false, err);
    }
    let err = internal_int_set_from_integer(&mut tz, 2i32, false);
    if err != Error::None {
        return (false, err);
    }
    let mut i = internal_count_bits(&np1z) as isize - 2;
    while i >= 0 {
        let tzcopy = tz.clone();
        let err = internal_int_shl1(&mut t2z, &tzcopy);
        if err != Error::None {
            return (false, err);
        }
        if a != 0 {
            let szcopy = sz.clone();
            let err = internal_int_mul_digit(&mut t1z, &szcopy, a as DIGIT);
            if err != Error::None {
                return (false, err);
            }
            let t2copy = t2z.clone();
            let err = internal_int_add_signed(&mut t2z, &t2copy, &t1z);
            if err != Error::None {
                return (false, err);
            }
        }
        let t2copy = t2z.clone();
        let szcopy = sz.clone();
        let err = internal_int_mul(&mut t1z, &t2copy, &szcopy);
        if err != Error::None {
            return (false, err);
        }
        let tzcopy2 = tz.clone();
        let szcopy2 = sz.clone();
        let err = internal_int_sub_signed(&mut t2z, &tzcopy2, &szcopy2);
        if err != Error::None {
            return (false, err);
        }
        let szcopy3 = sz.clone();
        let tzcopy3 = tz.clone();
        let err = internal_int_add_signed(&mut sz, &szcopy3, &tzcopy3);
        if err != Error::None {
            return (false, err);
        }
        let szcopy4 = sz.clone();
        let t2copy2 = t2z.clone();
        let err = internal_int_mul(&mut tz, &szcopy4, &t2copy2);
        if err != Error::None {
            return (false, err);
        }
        let tzcopy4 = tz.clone();
        let err = internal_int_mod(&mut tz, &tzcopy4, n);
        if err != Error::None {
            return (false, err);
        }
        let t1copy = t1z.clone();
        let err = internal_int_mod(&mut sz, &t1copy, n);
        if err != Error::None {
            return (false, err);
        }
        let bit = internal_int_bitfield_extract_bool(&np1z, i);
        if bit.1 != Error::None {
            return (false, bit.1);
        }
        if bit.0 {
            if a == 0 {
                let szcopy5 = sz.clone();
                let err = internal_int_shl1(&mut t1z, &szcopy5);
                if err != Error::None {
                    return (false, err);
                }
            } else {
                let szcopy5 = sz.clone();
                let err = internal_int_mul_digit(&mut t1z, &szcopy5, ap2 as DIGIT);
                if err != Error::None {
                    return (false, err);
                }
            }
            let t1copy2 = t1z.clone();
            let tzcopy5 = tz.clone();
            let err = internal_int_add_signed(&mut t1z, &t1copy2, &tzcopy5);
            if err != Error::None {
                return (false, err);
            }
            let tzcopy6 = tz.clone();
            let err = internal_int_shl1(&mut t2z, &tzcopy6);
            if err != Error::None {
                return (false, err);
            }
            let t2copy3 = t2z.clone();
            let szcopy6 = sz.clone();
            let err = internal_int_sub_signed(&mut tz, &t2copy3, &szcopy6);
            if err != Error::None {
                return (false, err);
            }
            let tmp = sz.clone();
            sz = t1z.clone();
            t1z = tmp;
        }
        i -= 1;
    }
    let err = internal_int_set_from_integer(&mut t1z, ((2 * a) + 5) as i64, false);
    if err != Error::None {
        return (false, err);
    }
    let t1copy = t1z.clone();
    let err = internal_int_mod(&mut t1z, &t1copy, n);
    if err != Error::None {
        return (false, err);
    }
    let result = internal_int_is_zero(&sz) && internal_eq(&tz, &t1z);
    return (result, Error::None);
}

/// Strong Lucas-Selfridge primality test.
pub fn internal_int_prime_strong_lucas_selfridge(a: &Int) -> (bool, Error) {
    let mut dz = Int::new();
    let mut gcd = Int::new();
    let mut np1 = Int::new();
    let mut uz = Int::new();
    let mut vz = Int::new();
    let mut u2mz = Int::new();
    let mut v2mz = Int::new();
    let mut qmz = Int::new();
    let mut q2mz = Int::new();
    let mut qkdz = Int::new();
    let mut t1z = Int::new();
    let mut t2z = Int::new();
    let mut t3z = Int::new();
    let mut t4z = Int::new();
    let mut q2kdz = Int::new();

    let mut d = 5isize;
    let mut sign = 1isize;
    let mut ds: isize;
    loop {
        ds = sign * d;
        sign = -sign;
        let err = internal_int_set_from_integer(&mut dz, d as i64, false);
        if err != Error::None {
            return (false, err);
        }
        let err = internal_int_gcd(&mut gcd, a, &dz);
        if err != Error::None {
            return (false, err);
        }
        let mut one = Int::new();
        let _ = internal_one(&mut one);
        if internal_int_greater_than(&gcd, &one) && internal_int_less_than(&gcd, a) {
            return (false, Error::None);
        }
        if ds < 0 {
            dz.sign = Sign::Negative;
        }
        let j = internal_int_kronecker(&dz, a);
        if j.1 != Error::None {
            return (false, j.1);
        }
        if j.0 == -1 {
            break;
        }
        d += 2;
        if d == 23 {
            let sq = internal_int_is_square(a);
            if sq.1 != Error::None {
                return (false, sq.1);
            }
            if sq.0 {
                return (false, Error::None);
            }
        }
        if d > isize::MAX - 2 {
            return (false, Error::Invalid_Argument);
        }
    }
    let q_val = (1 - ds) / 4;
    let err = internal_int_add_digit(&mut np1, a, 1);
    if err != Error::None {
        return (false, err);
    }
    let s = internal_int_count_lsb(&np1);
    if s.1 != Error::None {
        return (false, s.1);
    }
    let np1copy = np1.clone();
    let err = internal_int_shr(&mut dz, &np1copy, s.0 as isize);
    if err != Error::None {
        return (false, err);
    }
    let err = internal_int_set_from_integer(&mut uz, 1i32, false);
    if err != Error::None {
        return (false, err);
    }
    let err = internal_int_set_from_integer(&mut vz, 1i32, false);
    if err != Error::None {
        return (false, err);
    }
    let err = internal_int_set_from_integer(&mut u2mz, 1i32, false);
    if err != Error::None {
        return (false, err);
    }
    let err = internal_int_set_from_integer(&mut v2mz, 1i32, false);
    if err != Error::None {
        return (false, err);
    }
    let err = internal_int_set_from_integer(&mut qmz, q_val as i64, false);
    if err != Error::None {
        return (false, err);
    }
    let qmzcopy = qmz.clone();
    let err = internal_int_shl1(&mut q2mz, &qmzcopy);
    if err != Error::None {
        return (false, err);
    }
    let err = internal_int_set_from_integer(&mut qkdz, q_val as i64, false);
    if err != Error::None {
        return (false, err);
    }
    let nbits = internal_count_bits(&dz) as isize;
    let mut u = 1isize;
    while u < nbits {
        let u2copy = u2mz.clone();
        let v2copy = v2mz.clone();
        let err = internal_int_mul(&mut u2mz, &u2copy, &v2copy);
        if err != Error::None {
            return (false, err);
        }
        let u2copy2 = u2mz.clone();
        let err = internal_int_mod(&mut u2mz, &u2copy2, a);
        if err != Error::None {
            return (false, err);
        }
        let v2copy2 = v2mz.clone();
        let err = internal_int_sqr(&mut v2mz, &v2copy2);
        if err != Error::None {
            return (false, err);
        }
        let v2copy3 = v2mz.clone();
        let q2copy = q2mz.clone();
        let err = internal_int_sub_signed(&mut v2mz, &v2copy3, &q2copy);
        if err != Error::None {
            return (false, err);
        }
        let v2copy4 = v2mz.clone();
        let err = internal_int_mod(&mut v2mz, &v2copy4, a);
        if err != Error::None {
            return (false, err);
        }
        let qmzcopy2 = qmz.clone();
        let err = internal_int_sqr(&mut qmz, &qmzcopy2);
        if err != Error::None {
            return (false, err);
        }
        let qmzcopy3 = qmz.clone();
        let err = internal_int_mod(&mut qmz, &qmzcopy3, a);
        if err != Error::None {
            return (false, err);
        }
        let qmzcopy4 = qmz.clone();
        let err = internal_int_shl1(&mut q2mz, &qmzcopy4);
        if err != Error::None {
            return (false, err);
        }
        let bit = internal_int_bitfield_extract_bool(&dz, u);
        if bit.1 != Error::None {
            return (false, bit.1);
        }
        if bit.0 {
            let u2copy3 = u2mz.clone();
            let vzcopy = vz.clone();
            let err = internal_int_mul(&mut t1z, &u2copy3, &vzcopy);
            if err != Error::None {
                return (false, err);
            }
            let uzcopy = uz.clone();
            let v2copy5 = v2mz.clone();
            let err = internal_int_mul(&mut t2z, &uzcopy, &v2copy5);
            if err != Error::None {
                return (false, err);
            }
            let v2copy6 = v2mz.clone();
            let vzcopy2 = vz.clone();
            let err = internal_int_mul(&mut t3z, &v2copy6, &vzcopy2);
            if err != Error::None {
                return (false, err);
            }
            let u2copy4 = u2mz.clone();
            let uzcopy2 = uz.clone();
            let err = internal_int_mul(&mut t4z, &u2copy4, &uzcopy2);
            if err != Error::None {
                return (false, err);
            }
            let t4copy = t4z.clone();
            let mut dsz = Int::new();
            let err = internal_int_set_from_integer(&mut dsz, ds as i64, false);
            if err != Error::None {
                return (false, err);
            }
            let err = internal_int_mul(&mut t4z, &t4copy, &dsz);
            if err != Error::None {
                return (false, err);
            }
            let t1copy = t1z.clone();
            let t2copy = t2z.clone();
            let err = internal_int_add_signed(&mut uz, &t1copy, &t2copy);
            if err != Error::None {
                return (false, err);
            }
            if internal_int_is_odd(&uz) {
                let uzcopy3 = uz.clone();
                let err = internal_int_add_signed(&mut uz, &uzcopy3, a);
                if err != Error::None {
                    return (false, err);
                }
            }
            let oddness = internal_int_is_odd(&uz);
            let uzcopy4 = uz.clone();
            let err = internal_int_shr1(&mut uz, &uzcopy4);
            if err != Error::None {
                return (false, err);
            }
            if internal_int_is_negative(&uz) && oddness {
                let uzcopy5 = uz.clone();
                let err = internal_int_sub_digit(&mut uz, &uzcopy5, 1);
                if err != Error::None {
                    return (false, err);
                }
            }
            let t3copy = t3z.clone();
            let t4copy2 = t4z.clone();
            let err = internal_int_add_signed(&mut vz, &t3copy, &t4copy2);
            if err != Error::None {
                return (false, err);
            }
            if internal_int_is_odd(&vz) {
                let vzcopy3 = vz.clone();
                let err = internal_int_add_signed(&mut vz, &vzcopy3, a);
                if err != Error::None {
                    return (false, err);
                }
            }
            let oddness2 = internal_int_is_odd(&vz);
            let vzcopy4 = vz.clone();
            let err = internal_int_shr1(&mut vz, &vzcopy4);
            if err != Error::None {
                return (false, err);
            }
            if internal_int_is_negative(&vz) && oddness2 {
                let vzcopy5 = vz.clone();
                let err = internal_int_sub_digit(&mut vz, &vzcopy5, 1);
                if err != Error::None {
                    return (false, err);
                }
            }
            let uzcopy6 = uz.clone();
            let err = internal_int_mod(&mut uz, &uzcopy6, a);
            if err != Error::None {
                return (false, err);
            }
            let vzcopy6 = vz.clone();
            let err = internal_int_mod(&mut vz, &vzcopy6, a);
            if err != Error::None {
                return (false, err);
            }
            let qkdcopy = qkdz.clone();
            let qmzcopy5 = qmz.clone();
            let err = internal_int_mul(&mut qkdz, &qkdcopy, &qmzcopy5);
            if err != Error::None {
                return (false, err);
            }
            let qkdcopy2 = qkdz.clone();
            let err = internal_int_mod(&mut qkdz, &qkdcopy2, a);
            if err != Error::None {
                return (false, err);
            }
        }
        u += 1;
    }
    if internal_int_is_zero(&uz) || internal_int_is_zero(&vz) {
        return (true, Error::None);
    }
    let qkdcopy3 = qkdz.clone();
    let err = internal_int_shl1(&mut q2kdz, &qkdcopy3);
    if err != Error::None {
        return (false, err);
    }
    let mut r = 1usize;
    while r < s.0 {
        let vzcopy7 = vz.clone();
        let err = internal_int_sqr(&mut vz, &vzcopy7);
        if err != Error::None {
            return (false, err);
        }
        let vzcopy8 = vz.clone();
        let q2kcopy = q2kdz.clone();
        let err = internal_int_sub_signed(&mut vz, &vzcopy8, &q2kcopy);
        if err != Error::None {
            return (false, err);
        }
        let vzcopy9 = vz.clone();
        let err = internal_int_mod(&mut vz, &vzcopy9, a);
        if err != Error::None {
            return (false, err);
        }
        if internal_int_is_zero(&vz) {
            return (true, Error::None);
        }
        if r < s.0 - 1 {
            let qkdcopy4 = qkdz.clone();
            let err = internal_int_sqr(&mut qkdz, &qkdcopy4);
            if err != Error::None {
                return (false, err);
            }
            let qkdcopy5 = qkdz.clone();
            let err = internal_int_mod(&mut qkdz, &qkdcopy5, a);
            if err != Error::None {
                return (false, err);
            }
            let qkdcopy6 = qkdz.clone();
            let err = internal_int_shl1(&mut q2kdz, &qkdcopy6);
            if err != Error::None {
                return (false, err);
            }
        }
        r += 1;
    }
    return (false, Error::None);
}

/// One Fermat test.
pub fn internal_prime_fermat(a: &Int, b: &Int) -> (bool, Error) {
    let mut one = Int::new();
    let _ = internal_one(&mut one);
    if !internal_int_greater_than(b, &one) {
        return (false, Error::Invalid_Argument);
    }
    let mut t = Int::new();
    let err = exponent_mod(&mut t, b, a, a);
    if err != Error::None {
        return (false, err);
    }
    return (internal_eq(&t, b), Error::None);
}

/// Tonelli-Shanks modular square root.
pub fn internal_int_sqrtmod_prime(res: &mut Int, n: &Int, prime: &Int) -> Error {
    if internal_int_is_zero(n) {
        return internal_int_clear(res, false);
    }
    if internal_int_is_even(prime) || internal_int_less_than_digit(prime, 3) {
        return Error::Invalid_Argument;
    }
    let legendre = internal_int_kronecker(n, prime);
    if legendre.1 != Error::None {
        return legendre.1;
    }
    if legendre.0 != 1 {
        return Error::Invalid_Argument;
    }
    let mut t1 = Int::new();
    let mut c = Int::new();
    let mut q = Int::new();
    let mut z = Int::new();
    let mut t = Int::new();
    let mut r = Int::new();
    let mut two = Int::new();
    let err = internal_int_set_from_integer(&mut two, 2i32, false);
    if err != Error::None {
        return err;
    }
    if (prime.digit[0] & 3) == 3 {
        let err = internal_int_add_digit(&mut t1, prime, 1);
        if err != Error::None {
            return err;
        }
        let t1copy = t1.clone();
        let err = internal_int_shr(&mut t1, &t1copy, 2);
        if err != Error::None {
            return err;
        }
        return exponent_mod(res, n, &t1, prime);
    }
    let err = internal_int_copy(&mut q, prime, false);
    if err != Error::None {
        return err;
    }
    let qcopy = q.clone();
    let err = internal_int_sub_digit(&mut q, &qcopy, 1);
    if err != Error::None {
        return err;
    }
    let mut s = 0usize;
    while internal_int_is_even(&q) {
        let qcopy = q.clone();
        let err = internal_int_shr1(&mut q, &qcopy);
        if err != Error::None {
            return err;
        }
        s += 1;
    }
    let err = internal_int_set_from_integer(&mut z, 2i32, false);
    if err != Error::None {
        return err;
    }
    loop {
        let leg = internal_int_kronecker(&z, prime);
        if leg.1 != Error::None {
            return leg.1;
        }
        if leg.0 == 0 {
            return Error::Invalid_Argument;
        }
        if leg.0 == -1 {
            break;
        }
        let zcopy = z.clone();
        let err = internal_int_add_digit(&mut z, &zcopy, 1);
        if err != Error::None {
            return err;
        }
    }
    let err = exponent_mod(&mut c, &z, &q, prime);
    if err != Error::None {
        return err;
    }
    let err = internal_int_add_digit(&mut t1, &q, 1);
    if err != Error::None {
        return err;
    }
    let t1copy = t1.clone();
    let err = internal_int_shr1(&mut t1, &t1copy);
    if err != Error::None {
        return err;
    }
    let err = exponent_mod(&mut r, n, &t1, prime);
    if err != Error::None {
        return err;
    }
    let err = exponent_mod(&mut t, n, &q, prime);
    if err != Error::None {
        return err;
    }
    let mut m = s;
    loop {
        let err = internal_int_copy(&mut t1, &t, false);
        if err != Error::None {
            return err;
        }
        let mut i = 0usize;
        loop {
            if internal_eq(&t1, &{
                let mut one = Int::new();
                let _ = internal_one(&mut one);
                one
            }) {
                break;
            }
            if m == i {
                return Error::Invalid_Argument;
            }
            let t1copy2 = t1.clone();
            let err = exponent_mod(&mut t1, &t1copy2, &two, prime);
            if err != Error::None {
                return err;
            }
            i += 1;
        }
        if i == 0 {
            return internal_int_copy(res, &r, false);
        }
        let err = internal_int_set_from_integer(&mut t1, (m - i - 1) as i64, false);
        if err != Error::None {
            return err;
        }
        let t1copy3 = t1.clone();
        let err = exponent_mod(&mut t1, &two, &t1copy3, prime);
        if err != Error::None {
            return err;
        }
        let t1copy4 = t1.clone();
        let err = exponent_mod(&mut t1, &c, &t1copy4, prime);
        if err != Error::None {
            return err;
        }
        let t1copy5 = t1.clone();
        let err = internal_int_sqrmod(&mut c, &t1copy5, prime);
        if err != Error::None {
            return err;
        }
        let rcopy = r.clone();
        let t1copy6 = t1.clone();
        let err = internal_int_mulmod(&mut r, &rcopy, &t1copy6, prime);
        if err != Error::None {
            return err;
        }
        let tcopy = t.clone();
        let ccopy = c.clone();
        let err = internal_int_mulmod(&mut t, &tcopy, &ccopy, prime);
        if err != Error::None {
            return err;
        }
        m = i;
    }
}

/// Find the next prime after `a` (in place).
pub fn internal_int_prime_next_prime(a: &mut Int, trials: isize, bbs_style: bool) -> Error {
    a.sign = Sign::Zero_or_Positive;
    let last = _private_prime_table[_private_prime_table.len() - 1];
    if internal_int_less_than_digit(a, last) {
        let mut i = 0usize;
        while i < _private_prime_table.len() {
            let p = _private_prime_table[i];
            let cmp = internal_int_compare_digit(a, p);
            if cmp == 0 {
                i += 1;
                continue;
            }
            if cmp != 1 {
                if bbs_style && (p & 3) != 3 {
                    i += 1;
                    continue;
                }
                return internal_int_set_from_integer(a, p, false);
            }
            i += 1;
        }
    }
    let kstep: DIGIT = if bbs_style { 4 } else { 2 };
    if bbs_style {
        if (a.digit[0] & 3) != 3 {
            let sub = (a.digit[0] & 3) + 1;
            let acopy = a.clone();
            let err = internal_int_sub_digit(a, &acopy, sub);
            if err != Error::None {
                return err;
            }
        }
    } else if internal_int_is_even(a) {
        let acopy = a.clone();
        let err = internal_int_sub_digit(a, &acopy, 1);
        if err != Error::None {
            return err;
        }
    }
    loop {
        let acopy = a.clone();
        let err = internal_int_add_digit(a, &acopy, kstep);
        if err != Error::None {
            return err;
        }
        let prime = internal_int_is_prime(a, trials, USE_MILLER_RABIN_ONLY);
        if prime.1 != Error::None {
            return prime.1;
        }
        if prime.0 {
            return Error::None;
        }
    }
}

/// Generate a random prime of the given bit size.
pub fn internal_random_prime(
    a: &mut Int,
    size_in_bits: isize,
    trials_in: isize,
    flags_in: Primality_Flags,
) -> Error {
    if size_in_bits <= 1 || trials_in < -1 {
        return Error::Invalid_Argument;
    }
    let mut flags = flags_in;
    let mut trials = trials_in;
    if flags.contains(Primality_Flags::SAFE) {
        if size_in_bits < 3 {
            return Error::Invalid_Argument;
        }
        flags.insert(Primality_Flags::BLUM_BLUM_SHUB);
    }
    if trials < 0 {
        trials = number_of_rabin_miller_trials(size_in_bits);
    }
    let mut iterations = 0usize;
    loop {
        if MAX_ITERATIONS_RANDOM_PRIME > 0 {
            iterations += 1;
            if iterations > MAX_ITERATIONS_RANDOM_PRIME {
                return Error::Max_Iterations_Reached;
            }
        }
        let err = internal_int_random(a, size_in_bits);
        if err != Error::None {
            return err;
        }
        let top = ((size_in_bits - 1) / (_DIGIT_BITS as isize)) as usize;
        a.used = top + 1;
        a.digit[top] |= 1u64 << ((size_in_bits - 1) % (_DIGIT_BITS as isize));
        if size_in_bits > 2 {
            a.digit[0] |= 1;
        } else {
            if flags.contains(Primality_Flags::BLUM_BLUM_SHUB)
                || flags.contains(Primality_Flags::SECOND_MSB_ON)
            {
                a.digit[0] |= 1;
            }
            return Error::None;
        }
        if flags.contains(Primality_Flags::BLUM_BLUM_SHUB) {
            a.digit[0] |= 3;
        }
        if flags.contains(Primality_Flags::SECOND_MSB_ON) {
            let err = internal_int_bitfield_set_single(a, size_in_bits - 2);
            if err != Error::None {
                return err;
            }
        }
        let prime = internal_int_is_prime(a, trials, USE_MILLER_RABIN_ONLY);
        if prime.1 != Error::None {
            return prime.1;
        }
        if !prime.0 {
            continue;
        }
        if flags.contains(Primality_Flags::SAFE) {
            let acopy = a.clone();
            let err = internal_int_sub_digit(a, &acopy, 1);
            if err != Error::None {
                return err;
            }
            let acopy2 = a.clone();
            let err = internal_int_shr1(a, &acopy2);
            if err != Error::None {
                return err;
            }
            let prime2 = internal_int_is_prime(a, trials, USE_MILLER_RABIN_ONLY);
            if prime2.1 != Error::None {
                return prime2.1;
            }
            if !prime2.0 {
                continue;
            }
        }
        break;
    }
    if flags.contains(Primality_Flags::SAFE) {
        let acopy = a.clone();
        let err = internal_int_shl1(a, &acopy);
        if err != Error::None {
            return err;
        }
        let acopy2 = a.clone();
        let err = internal_int_add_digit(a, &acopy2, 1);
        if err != Error::None {
            return err;
        }
    }
    return Error::None;
}

/// Extended Euclidean algorithm.
pub fn internal_int_extended_euclidean(
    a: &Int,
    b: &Int,
    u1: &mut Int,
    u2: &mut Int,
    u3: &mut Int,
) -> Error {
    let mut u1v = Int::new();
    let mut u2v = Int::new();
    let mut u3v = Int::new();
    let mut v1 = Int::new();
    let mut v2 = Int::new();
    let mut v3 = Int::new();
    let err = internal_int_set_from_integer(&mut u1v, 1i32, false);
    if err != Error::None {
        return err;
    }
    let err = internal_int_copy(&mut u3v, a, false);
    if err != Error::None {
        return err;
    }
    let err = internal_int_set_from_integer(&mut v2, 1i32, false);
    if err != Error::None {
        return err;
    }
    let err = internal_int_copy(&mut v3, b, false);
    if err != Error::None {
        return err;
    }
    while !internal_int_is_zero(&v3) {
        let mut q = Int::new();
        let err = internal_int_div(&mut q, &u3v, &v3);
        if err != Error::None {
            return err;
        }
        let mut tmp = Int::new();
        let mut t1 = Int::new();
        let err = internal_int_mul(&mut tmp, &v1, &q);
        if err != Error::None {
            return err;
        }
        let err = internal_int_sub_signed(&mut t1, &u1v, &tmp);
        if err != Error::None {
            return err;
        }
        let mut t2 = Int::new();
        let err = internal_int_mul(&mut tmp, &v2, &q);
        if err != Error::None {
            return err;
        }
        let err = internal_int_sub_signed(&mut t2, &u2v, &tmp);
        if err != Error::None {
            return err;
        }
        let mut t3 = Int::new();
        let err = internal_int_mul(&mut tmp, &v3, &q);
        if err != Error::None {
            return err;
        }
        let err = internal_int_sub_signed(&mut t3, &u3v, &tmp);
        if err != Error::None {
            return err;
        }
        u1v = v1;
        u2v = v2;
        u3v = v3;
        v1 = t1;
        v2 = t2;
        v3 = t3;
    }
    if internal_int_is_negative(&u3v) {
        let c1 = u1v.clone();
        let err = internal_int_neg(&mut u1v, &c1);
        if err != Error::None {
            return err;
        }
        let c2 = u2v.clone();
        let err = internal_int_neg(&mut u2v, &c2);
        if err != Error::None {
            return err;
        }
        let c3 = u3v.clone();
        let err = internal_int_neg(&mut u3v, &c3);
        if err != Error::None {
            return err;
        }
    }
    let err = internal_int_copy(u1, &u1v, false);
    if err != Error::None {
        return err;
    }
    let err = internal_int_copy(u2, &u2v, false);
    if err != Error::None {
        return err;
    }
    return internal_int_copy(u3, &u3v, false);
}

/// Return the number of Rabin-Miller trials for a bit size.
pub fn number_of_rabin_miller_trials(bit_size: isize) -> isize {
    if bit_size <= 80 {
        return -1;
    }
    if bit_size < 96 {
        return 37;
    }
    if bit_size < 128 {
        return 32;
    }
    if bit_size < 160 {
        return 40;
    }
    if bit_size < 256 {
        return 35;
    }
    if bit_size < 384 {
        return 27;
    }
    if bit_size < 512 {
        return 16;
    }
    if bit_size < 768 {
        return 18;
    }
    if bit_size < 896 {
        return 11;
    }
    if bit_size < 1024 {
        return 10;
    }
    if bit_size < 1536 {
        return 12;
    }
    if bit_size < 2048 {
        return 8;
    }
    if bit_size < 3072 {
        return 6;
    }
    if bit_size < 4096 {
        return 4;
    }
    if bit_size < 5120 {
        return 5;
    }
    if bit_size < 6144 {
        return 4;
    }
    if bit_size < 8192 {
        return 4;
    }
    if bit_size < 9216 {
        return 3;
    }
    if bit_size < 10240 {
        return 3;
    }
    return 2;
}

/// Test whether an `Int` is prime.
pub fn internal_int_is_prime(
    a: &Int,
    miller_rabin_trials_in: isize,
    miller_rabin_only: bool,
) -> (bool, Error) {
    let mut miller_rabin_trials = miller_rabin_trials_in;
    if internal_int_is_negative(a) {
        return (false, Error::None);
    }
    if a.used == 1 {
        if a.digit[0] == 0 || a.digit[0] == 1 {
            return (false, Error::None);
        }
        if a.digit[0] == 2 {
            return (true, Error::None);
        }
    }
    if internal_int_is_even(a) {
        return (false, Error::None);
    }
    let sq = internal_int_is_square(a);
    if sq.1 != Error::None {
        return (false, sq.1);
    }
    if sq.0 {
        return (false, Error::None);
    }
    let mut i = 0usize;
    while i < _private_prime_table.len() {
        let p = _private_prime_table[i];
        if internal_int_equals_digit(a, p) {
            return (true, Error::None);
        }
        i += 1;
    }
    let div = internal_int_prime_is_divisible(a);
    if div.1 != Error::None {
        return (false, div.1);
    }
    if div.0 {
        return (false, Error::None);
    }
    let mut b = Int::new();
    let err = internal_int_set_from_integer(&mut b, 2i32, false);
    if err != Error::None {
        return (false, err);
    }
    let mr2 = internal_int_prime_miller_rabin(a, &b);
    if mr2.1 != Error::None {
        return (false, mr2.1);
    }
    if !mr2.0 {
        return (false, Error::None);
    }
    b.digit[0] += 1;
    let mr3 = internal_int_prime_miller_rabin(a, &b);
    if mr3.1 != Error::None {
        return (false, mr3.1);
    }
    if !mr3.0 {
        return (false, Error::None);
    }
    if !miller_rabin_only && miller_rabin_trials >= 0 {
        if MATH_BIG_USE_FROBENIUS_TEST {
            let f = internal_int_prime_frobenius_underwood(a);
            if f.1 != Error::None {
                return (false, f.1);
            }
            if !f.0 {
                return (false, Error::None);
            }
        } else {
            let l = internal_int_prime_strong_lucas_selfridge(a);
            if l.1 != Error::None {
                return (false, l.1);
            }
            if !l.0 {
                return (false, Error::None);
            }
        }
    }
    if miller_rabin_trials == 0 {
        miller_rabin_trials = 1;
    }
    if miller_rabin_trials < 0 {
        let p_max: usize;
        let err = int_atoi(&mut b, "437ae92817f9fc85b7e5", 16, None);
        if err != Error::None {
            return (false, err);
        }
        if internal_int_less_than(a, &b) {
            p_max = 12;
        } else {
            let err = int_atoi(&mut b, "2be6951adc5b22410a5fd", 16, None);
            if err != Error::None {
                return (false, err);
            }
            if internal_int_less_than(a, &b) {
                p_max = 13;
            } else {
                return (false, Error::Invalid_Argument);
            }
        }
        let mut ix = 2usize;
        while ix < p_max {
            let err = internal_int_set_from_integer(&mut b, _private_prime_table[ix], false);
            if err != Error::None {
                return (false, err);
            }
            let mr = internal_int_prime_miller_rabin(a, &b);
            if mr.1 != Error::None {
                return (false, mr.1);
            }
            if !mr.0 {
                return (false, Error::None);
            }
            ix += 1;
        }
    } else if miller_rabin_trials > 0 {
        let size_a = internal_count_bits(a) as isize;
        let mut ix = 0isize;
        while ix < miller_rabin_trials {
            loop {
                let err = internal_int_random(&mut b, size_a);
                if err != Error::None {
                    return (false, err);
                }
                if internal_int_compare_magnitude(&b, a) >= 0 {
                    let diff = internal_count_bits(&b) as isize - size_a + 1;
                    if diff > 0 {
                        let bcopy = b.clone();
                        let err = internal_int_shr(&mut b, &bcopy, diff);
                        if err != Error::None {
                            return (false, err);
                        }
                    }
                }
                let mut three = Int::new();
                let _ = internal_int_set_from_integer(&mut three, 3i32, false);
                if internal_int_greater_than(&b, &three) && internal_int_less_than(&b, a) {
                    break;
                }
            }
            let mr = internal_int_prime_miller_rabin(a, &b);
            if mr.1 != Error::None {
                return (false, mr.1);
            }
            if !mr.0 {
                return (false, Error::None);
            }
            ix += 1;
        }
    }
    return (true, Error::None);
}

/// Test whether an `Int` is prime.
pub fn internal_int_is_prime_default(a: &Int) -> (bool, Error) {
    return internal_int_is_prime(a, -1, USE_MILLER_RABIN_ONLY);
}

/// Test whether an `Int` is prime.
pub fn internal_int_prime_frobenius_underwood_default(a: &Int) -> (bool, Error) {
    return internal_int_prime_frobenius_underwood(a);
}

/// Test whether an `Int` is prime.
pub fn internal_int_prime_strong_lucas_selfridge_default(a: &Int) -> (bool, Error) {
    return internal_int_prime_strong_lucas_selfridge(a);
}

/// Test whether an `Int` is prime.
pub fn internal_int_prime_miller_rabin_default(a: &Int, b: &Int) -> (bool, Error) {
    return internal_int_prime_miller_rabin(a, b);
}

/// Test whether an `Int` is prime.
pub fn internal_prime_fermat_default(a: &Int, b: &Int) -> (bool, Error) {
    return internal_prime_fermat(a, b);
}

/// Test whether an `Int` is prime.
pub fn internal_int_sqrtmod_prime_default(res: &mut Int, n: &Int, p: &Int) -> Error {
    return internal_int_sqrtmod_prime(res, n, p);
}

/// Test whether an `Int` is prime.
pub fn internal_int_prime_next_prime_default(a: &mut Int, trials: isize, bbs_style: bool) -> Error {
    return internal_int_prime_next_prime(a, trials, bbs_style);
}

/// Test whether an `Int` is prime.
pub fn internal_random_prime_default(
    a: &mut Int,
    size_in_bits: isize,
    trials: isize,
    flags: Primality_Flags,
) -> Error {
    return internal_random_prime(a, size_in_bits, trials, flags);
}

/// Test whether an `Int` is prime.
pub fn internal_int_prime_is_divisible_default2(a: &Int) -> (bool, Error) {
    return internal_int_prime_is_divisible(a);
}

/// Test whether an `Int` is prime.
pub fn internal_int_kronecker_default(a: &Int, p: &Int) -> (isize, Error) {
    return internal_int_kronecker(a, p);
}

/// Test whether an `Int` is prime.
pub fn internal_int_extended_euclidean_default(
    a: &Int,
    b: &Int,
    u1: &mut Int,
    u2: &mut Int,
    u3: &mut Int,
) -> Error {
    return internal_int_extended_euclidean(a, b, u1, u2, u3);
}
