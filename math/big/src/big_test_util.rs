use crate::common::*;
use crate::int::*;
use crate::radix::*;
use crate::rat::*;

pub fn set_dec(a: &mut Int, s: &str) -> Error {
    return int_atoi(a, s, 10, None);
}

pub fn set_i64(a: &mut Int, v: i64) -> Error {
    return int_set_from_integer(a, v, false);
}

pub fn set_u64(a: &mut Int, v: u64) -> Error {
    return int_set_from_integer(a, v, false);
}

pub fn set_i128(a: &mut Int, v: i128) -> Error {
    return int_set_from_integer(a, v, false);
}

pub fn set_u128(a: &mut Int, v: u128) -> Error {
    return int_set_from_integer(a, v, false);
}

pub fn to_dec(a: &Int) -> String {
    let r = int_itoa_string(a, 10, false);
    assert_eq!(r.1, Error::None);
    return r.0;
}

pub fn to_radix(a: &Int, radix: i8) -> String {
    let r = int_itoa_string(a, radix, false);
    assert_eq!(r.1, Error::None);
    return r.0;
}

pub fn to_hex(a: &Int) -> String {
    return to_radix(a, 16);
}

pub fn add_assign(a: &mut Int, b: &Int) -> Error {
    let c = a.clone();
    return int_add(a, &c, b);
}

pub fn sub_assign(a: &mut Int, b: &Int) -> Error {
    let c = a.clone();
    return int_sub(a, &c, b);
}

pub fn mul_assign(a: &mut Int, b: &Int) -> Error {
    let c = a.clone();
    return int_mul(a, &c, b);
}

pub fn shl_assign(a: &mut Int, bits: isize) -> Error {
    let c = a.clone();
    return int_shl(a, &c, bits);
}

pub fn neg_assign(a: &mut Int) -> Error {
    let c = a.clone();
    return int_neg(a, &c);
}

pub fn abs_assign(a: &mut Int) -> Error {
    let c = a.clone();
    return int_abs(a, &c);
}

pub fn add_digit_assign(a: &mut Int, d: DIGIT) -> Error {
    let c = a.clone();
    return int_add_digit(a, &c, d);
}

pub fn sub_digit_assign(a: &mut Int, d: DIGIT) -> Error {
    let c = a.clone();
    return int_sub_digit(a, &c, d);
}

pub fn rat_add_assign(a: &mut Rat, b: &Rat) -> Error {
    let c = a.clone();
    return rat_add_rat(a, &c, b);
}

pub fn valid_int(a: &Int) -> bool {
    if a.used > a.digit.len() {
        return false;
    }
    if a.used > 0 && a.digit[a.used - 1] == 0 {
        return false;
    }
    if a.used == 0 && a.sign == Sign::Negative {
        return false;
    }
    let mut i = 0usize;
    while i < a.digit.len() {
        if a.digit[i] > _MASK || (i >= a.used && a.digit[i] != 0) {
            return false;
        }
        i += 1;
    }
    return true;
}
