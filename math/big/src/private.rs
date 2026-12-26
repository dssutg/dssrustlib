//! Private arithmetic helpers and tables.

use crate::common::*;
use crate::int::*;

/// The first 256 primes used for trial division.
pub const _private_prime_table: [DIGIT; 256] = [
    0x0002, 0x0003, 0x0005, 0x0007, 0x000B, 0x000D, 0x0011, 0x0013, 0x0017, 0x001D, 0x001F, 0x0025,
    0x0029, 0x002B, 0x002F, 0x0035, 0x003B, 0x003D, 0x0043, 0x0047, 0x0049, 0x004F, 0x0053, 0x0059,
    0x0061, 0x0065, 0x0067, 0x006B, 0x006D, 0x0071, 0x007F, 0x0083, 0x0089, 0x008B, 0x0095, 0x0097,
    0x009D, 0x00A3, 0x00A7, 0x00AD, 0x00B3, 0x00B5, 0x00BF, 0x00C1, 0x00C5, 0x00C7, 0x00D3, 0x00DF,
    0x00E3, 0x00E5, 0x00E9, 0x00EF, 0x00F1, 0x00FB, 0x0101, 0x0107, 0x010D, 0x010F, 0x0115, 0x0119,
    0x011B, 0x0125, 0x0133, 0x0137, 0x0139, 0x013D, 0x014B, 0x0151, 0x015B, 0x015D, 0x0161, 0x0167,
    0x016F, 0x0175, 0x017B, 0x017F, 0x0185, 0x018D, 0x0191, 0x0199, 0x01A3, 0x01A5, 0x01AF, 0x01B1,
    0x01B7, 0x01BB, 0x01C1, 0x01C9, 0x01CD, 0x01CF, 0x01D3, 0x01DF, 0x01E7, 0x01EB, 0x01F3, 0x01F7,
    0x01FD, 0x0209, 0x020B, 0x021D, 0x0223, 0x022D, 0x0233, 0x0239, 0x023B, 0x0241, 0x024B, 0x0251,
    0x0257, 0x0259, 0x025F, 0x0265, 0x0269, 0x026B, 0x0277, 0x0281, 0x0283, 0x0287, 0x028D, 0x0293,
    0x0295, 0x02A1, 0x02A5, 0x02AB, 0x02B3, 0x02BD, 0x02C5, 0x02CF, 0x02D7, 0x02DD, 0x02E3, 0x02E7,
    0x02EF, 0x02F5, 0x02F9, 0x0301, 0x0305, 0x0313, 0x031D, 0x0329, 0x032B, 0x0335, 0x0337, 0x033B,
    0x033D, 0x0347, 0x0355, 0x0359, 0x035B, 0x035F, 0x036D, 0x0371, 0x0373, 0x0377, 0x038B, 0x038F,
    0x0397, 0x03A1, 0x03A9, 0x03AD, 0x03B3, 0x03B9, 0x03C7, 0x03CB, 0x03D1, 0x03D7, 0x03DF, 0x03E5,
    0x03F1, 0x03F5, 0x03FB, 0x03FD, 0x0407, 0x0409, 0x040F, 0x0419, 0x041B, 0x0425, 0x0427, 0x042D,
    0x043F, 0x0443, 0x0445, 0x0449, 0x044F, 0x0455, 0x045D, 0x0463, 0x0469, 0x047F, 0x0481, 0x048B,
    0x0493, 0x049D, 0x04A3, 0x04A9, 0x04B1, 0x04BD, 0x04C1, 0x04C7, 0x04CD, 0x04CF, 0x04D5, 0x04E1,
    0x04EB, 0x04FD, 0x04FF, 0x0503, 0x0509, 0x050B, 0x0511, 0x0515, 0x0517, 0x051B, 0x0527, 0x0529,
    0x052F, 0x0551, 0x0557, 0x055D, 0x0565, 0x0577, 0x0581, 0x058F, 0x0593, 0x0595, 0x0599, 0x059F,
    0x05A7, 0x05AB, 0x05AD, 0x05B3, 0x05BF, 0x05C9, 0x05CB, 0x05CF, 0x05D1, 0x05D5, 0x05DB, 0x05E7,
    0x05F3, 0x05FB, 0x0607, 0x060D, 0x0611, 0x0617, 0x061F, 0x0623, 0x062B, 0x062F, 0x063D, 0x0641,
    0x0647, 0x0649, 0x064D, 0x0653,
];

/// A divisor of one digit prepared for reciprocal division.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct _Digit_Reciprocal {
    /// The divisor shifted left until its top bit is set.
    pub divisor: u64,
    /// `floor((2^128 - 1) / divisor) - 2^64`.
    pub reciprocal: u64,
    /// The left shift applied to the divisor.
    pub shift: u32,
}

/// Prepare a one-digit divisor for reciprocal division.
pub fn _private_digit_reciprocal(d: DIGIT) -> _Digit_Reciprocal {
    let shift = d.leading_zeros();
    let divisor = d << shift;
    let numerator = ((!divisor as u128) << 64) | (u64::MAX as u128);
    let reciprocal = (numerator / (divisor as u128)) as u64;
    return _Digit_Reciprocal {
        divisor,
        reciprocal,
        shift,
    };
}

/// Greatest common divisor of two `u64`s by the binary algorithm.
pub fn _private_gcd_u64(a: u64, b: u64) -> u64 {
    if a == 0 {
        return b;
    }
    if b == 0 {
        return a;
    }
    let mut x = a;
    let mut y = b;
    let shift = (x | y).trailing_zeros();
    x >>= x.trailing_zeros();
    loop {
        y >>= y.trailing_zeros();
        if x > y {
            let t = x;
            x = y;
            y = t;
        }
        y -= x;
        if y == 0 {
            return x << shift;
        }
    }
}

/// Return `|a| mod d` for a nonzero digit `d`.
pub fn _private_int_mod_digit(a: &Int, d: DIGIT) -> DIGIT {
    if a.used == 0 {
        return 0;
    }
    if a.used == 1 {
        return a.digit[0] % d;
    }
    let ma = mag_from_int(a);
    let res = mag_divmod_digit(&ma, d);
    return res.1;
}

/// Multiply magnitudes and keep only the low `digits` limbs.
pub fn _private_int_mul(dest: &mut Int, a: &Int, b: &Int, digits: isize) -> Error {
    if digits <= 0 {
        return internal_int_clear(dest, false);
    }
    let ma = mag_from_int(a);
    let mb = mag_from_int(b);
    let mut m = mag_mul(&ma, &mb);
    if m.len() > digits as usize {
        m.truncate(digits as usize);
    }
    return assign_mag(dest, &m, Sign::Zero_or_Positive, false);
}

/// Comba multiplication (schoolbook result truncated to `digits` limbs).
pub fn _private_int_mul_comba(dest: &mut Int, a: &Int, b: &Int, digits: isize) -> Error {
    return _private_int_mul(dest, a, b, digits);
}

/// Schoolbook squaring of magnitudes.
pub fn _private_int_sqr(dest: &mut Int, src: &Int) -> Error {
    let ma = mag_from_int(src);
    let m = mag_mul(&ma, &ma);
    return assign_mag(dest, &m, Sign::Zero_or_Positive, false);
}

/// Comba squaring.
pub fn _private_int_sqr_comba(dest: &mut Int, src: &Int) -> Error {
    return _private_int_sqr(dest, src);
}

/// Multiply magnitudes and zero the low `digits` limbs.
pub fn _private_int_mul_high(dest: &mut Int, a: &Int, b: &Int, digits: isize) -> Error {
    let pa = a.used;
    let pb = b.used;
    let mut t = vec![0u64; pa + pb + 1];
    let mut ix = 0usize;
    while ix < pa {
        let mut carry = 0u64;
        let mut iy = if digits > ix as isize {
            (digits - ix as isize) as usize
        } else {
            0usize
        };
        while iy < pb {
            let r = t[ix + iy] as u128 + a.digit[ix] as u128 * b.digit[iy] as u128 + carry as u128;
            t[ix + iy] = (r & _MASK as u128) as u64;
            carry = (r >> _DIGIT_BITS) as u64;
            iy += 1;
        }
        t[ix + pb] = carry;
        ix += 1;
    }
    let m = trim_mag(t);
    return assign_mag(dest, &m, Sign::Zero_or_Positive, false);
}

/// Schoolbook division.
pub fn _private_int_div_school(
    quotient: &mut Int,
    remainder: &mut Int,
    numerator: &Int,
    denominator: &Int,
) -> Error {
    return internal_int_divmod(Some(quotient), Some(remainder), numerator, denominator);
}

/// Recursive division (schoolbook result).
pub fn _private_int_div_recursive(
    quotient: &mut Int,
    remainder: &mut Int,
    numerator: &Int,
    denominator: &Int,
) -> Error {
    return internal_int_divmod(Some(quotient), Some(remainder), numerator, denominator);
}

/// Divide an `Int` by three, returning the positive remainder.
pub fn _private_int_div_3(quotient: &mut Int, numerator: &Int) -> (DIGIT, Error) {
    let ma = mag_from_int(numerator);
    let (q, r) = mag_divmod_digit(&ma, 3);
    let err = assign_mag(quotient, &q, numerator.sign, false);
    if err != Error::None {
        return (r, err);
    }
    return (r, Error::None);
}

/// Binary-split factorial (simple product).
pub fn _private_int_factorial_binary_split(res: &mut Int, n: isize) -> Error {
    return internal_int_factorial(res, n);
}

/// Internal logarithm implementation.
pub fn _private_int_log(a: &Int, base: DIGIT) -> (isize, Error) {
    if base < 2 {
        return (-1, Error::Invalid_Argument);
    }
    let mut b = Int::new();
    let err = internal_int_set_from_integer(&mut b, base, false);
    if err != Error::None {
        return (-1, err);
    }
    let c = internal_int_compare(a, &b);
    if c <= 0 {
        if c == 0 {
            return (1, Error::None);
        }
        return (0, Error::None);
    }
    let mut bracket_low = Int::new();
    let mut bracket_high = Int::new();
    let err = internal_one(&mut bracket_low);
    if err != Error::None {
        return (-1, err);
    }
    let err = internal_int_copy(&mut bracket_high, &b, false);
    if err != Error::None {
        return (-1, err);
    }
    let mut low = 0isize;
    let mut high = 1isize;
    while internal_lt(&bracket_high, a) {
        low = high;
        bracket_low = bracket_high.clone();
        high <<= 1;
        let hcopy = bracket_high.clone();
        let err = internal_int_mul(&mut bracket_high, &hcopy, &hcopy);
        if err != Error::None {
            return (-1, err);
        }
    }
    while high - low > 1 {
        let mid = (low + high) >> 1;
        let mut t = Int::new();
        let err = internal_int_pow(&mut t, &b, mid - low);
        if err != Error::None {
            return (-1, err);
        }
        let mut bracket_mid = Int::new();
        let err = internal_int_mul(&mut bracket_mid, &bracket_low, &t);
        if err != Error::None {
            return (-1, err);
        }
        let mc = internal_int_compare(a, &bracket_mid);
        if mc < 0 {
            high = mid;
            bracket_high = bracket_mid;
        } else if mc == 0 {
            return (mid, Error::None);
        } else {
            low = mid;
            bracket_low = bracket_mid;
        }
    }
    if internal_eq(&bracket_high, a) {
        return (high, Error::None);
    }
    return (low, Error::None);
}

/// Set up Montgomery reduction for an odd modulus.
pub fn _private_int_montgomery_setup(n: &Int) -> (DIGIT, Error) {
    if n.used == 0 {
        return (0, Error::Invalid_Argument);
    }
    let b = n.digit[0];
    if (b & 1) == 0 {
        return (0, Error::Invalid_Argument);
    }
    let mut x = (((b.wrapping_add(2)) & 4) << 1).wrapping_add(b);
    x = x.wrapping_mul(2u64.wrapping_sub(b.wrapping_mul(x)));
    x = x.wrapping_mul(2u64.wrapping_sub(b.wrapping_mul(x)));
    x = x.wrapping_mul(2u64.wrapping_sub(b.wrapping_mul(x)));
    x = x.wrapping_mul(2u64.wrapping_sub(b.wrapping_mul(x)));
    let rho = (((1u128 << _DIGIT_BITS).wrapping_sub(x as u128)) & (_MASK as u128)) as DIGIT;
    return (rho, Error::None);
}

/// Compute the Montgomery normalization factor `R mod b`.
pub fn _private_int_montgomery_calc_normalization(a: &mut Int, b: &Int) -> Error {
    let mut bits = (internal_count_bits(b) % (_DIGIT_BITS as usize)) as isize;
    if b.used > 1 {
        let power = ((b.used - 1) * (_DIGIT_BITS as usize)) as isize + bits - 1;
        let err = internal_int_power_of_two(a, power);
        if err != Error::None {
            return err;
        }
    } else {
        let err = internal_one(a);
        if err != Error::None {
            return err;
        }
        bits = 1;
    }
    let mut x = bits - 1;
    while x < _DIGIT_BITS as isize {
        let acopy = a.clone();
        let err = internal_int_shl1(a, &acopy);
        if err != Error::None {
            return err;
        }
        if internal_gte_abs(a, b) {
            let acopy2 = a.clone();
            let err = internal_int_sub_signed(a, &acopy2, b);
            if err != Error::None {
                return err;
            }
        }
        x += 1;
    }
    return Error::None;
}

fn montgomery_reduce(x: &mut Int, n: &Int, rho: DIGIT) -> Error {
    let nused = n.used;
    let n_mag = mag_from_int(n);
    let mut t = mag_from_int(x);
    let need = nused * 2 + 2;
    while t.len() < need {
        t.push(0);
    }
    let mut ix = 0usize;
    while ix < nused {
        let mu = ((t[ix] & _MASK).wrapping_mul(rho)) & _MASK;
        let mut carry = 0u128;
        let mut iy = 0usize;
        while iy < nused {
            let cur = t[ix + iy] as u128 + (mu as u128) * (n_mag[iy] as u128) + carry;
            t[ix + iy] = (cur & _MASK as u128) as u64;
            carry = cur >> _DIGIT_BITS;
            iy += 1;
        }
        let mut k = ix + nused;
        while carry != 0 {
            if k >= t.len() {
                t.push(0);
            }
            let cur = t[k] as u128 + carry;
            t[k] = (cur & _MASK as u128) as u64;
            carry = cur >> _DIGIT_BITS;
            k += 1;
        }
        ix += 1;
    }
    let mut r = Vec::new();
    let mut i = nused;
    while i < t.len() {
        r.push(t[i]);
        i += 1;
    }
    let mut rmag = trim_mag(r);
    if mag_cmp(&rmag, &n_mag) >= 0 {
        rmag = mag_sub(&rmag, &n_mag);
    }
    return assign_mag(x, &rmag, Sign::Zero_or_Positive, false);
}

/// Montgomery reduction using the comba path.
pub fn _private_montgomery_reduce_comba(x: &mut Int, n: &Int, rho: DIGIT) -> Error {
    return montgomery_reduce(x, n, rho);
}

/// Montgomery reduction.
pub fn _private_int_montgomery_reduce(x: &mut Int, n: &Int, rho: DIGIT) -> Error {
    return montgomery_reduce(x, n, rho);
}

/// Precompute the Barrett reduction constant.
pub fn _private_int_reduce_setup(mu: &mut Int, p: &Int) -> Error {
    let err = internal_int_power_of_two(mu, (p.used * 2 * (_DIGIT_BITS as usize)) as isize);
    if err != Error::None {
        return err;
    }
    let mucopy = mu.clone();
    return internal_int_div(mu, &mucopy, p);
}

/// Barrett reduction.
pub fn _private_int_reduce(x: &mut Int, m: &Int, mu: &Int) -> Error {
    let um = m.used;
    let mut q = Int::new();
    let err = internal_int_copy(&mut q, x, false);
    if err != Error::None {
        return err;
    }
    let qcopy = q.clone();
    let err = internal_int_shr(&mut q, &qcopy, ((um - 1) * (_DIGIT_BITS as usize)) as isize);
    if err != Error::None {
        return err;
    }
    let qcopy2 = q.clone();
    let err = internal_int_mul(&mut q, &qcopy2, mu);
    if err != Error::None {
        return err;
    }
    let qcopy3 = q.clone();
    let err = internal_int_shr(
        &mut q,
        &qcopy3,
        ((um + 1) * (_DIGIT_BITS as usize)) as isize,
    );
    if err != Error::None {
        return err;
    }
    let xcopy = x.clone();
    let err = internal_int_mod_bits(x, &xcopy, ((um + 1) * (_DIGIT_BITS as usize)) as isize);
    if err != Error::None {
        return err;
    }
    let qcopy4 = q.clone();
    let err = internal_int_mul(&mut q, &qcopy4, m);
    if err != Error::None {
        return err;
    }
    let qcopy5 = q.clone();
    let err = internal_int_mod_bits(
        &mut q,
        &qcopy5,
        ((um + 1) * (_DIGIT_BITS as usize)) as isize,
    );
    if err != Error::None {
        return err;
    }
    let xcopy2 = x.clone();
    let err = internal_int_sub_signed(x, &xcopy2, &q);
    if err != Error::None {
        return err;
    }
    if internal_int_is_negative(x) {
        let mut t = Int::new();
        let err = internal_one(&mut t);
        if err != Error::None {
            return err;
        }
        let tcopy = t.clone();
        let err = internal_int_shl(&mut t, &tcopy, ((um + 1) * (_DIGIT_BITS as usize)) as isize);
        if err != Error::None {
            return err;
        }
        let xcopy3 = x.clone();
        let err = internal_int_add_signed(x, &xcopy3, &t);
        if err != Error::None {
            return err;
        }
    }
    while internal_gte(x, m) {
        let xcopy4 = x.clone();
        let err = internal_int_sub_signed(x, &xcopy4, m);
        if err != Error::None {
            return err;
        }
    }
    return Error::None;
}

/// Diminished-radix reduction for `n = 2^p - d`.
pub fn _private_int_reduce_2k(a: &mut Int, n: &Int, d: DIGIT) -> Error {
    let p = internal_count_bits(n) as isize;
    loop {
        let mut q = Int::new();
        let acopy = a.clone();
        let err = internal_int_shrmod(&mut q, Some(a), &acopy, p);
        if err != Error::None {
            return err;
        }
        if d != 1 {
            let qcopy = q.clone();
            let err = internal_int_mul_digit(&mut q, &qcopy, d);
            if err != Error::None {
                return err;
            }
        }
        let acopy2 = a.clone();
        let err = internal_int_add_signed(a, &acopy2, &q);
        if err != Error::None {
            return err;
        }
        if internal_lt_abs(a, n) {
            break;
        }
        let acopy3 = a.clone();
        let err = internal_int_sub_signed(a, &acopy3, n);
        if err != Error::None {
            return err;
        }
    }
    return Error::None;
}

/// Diminished-radix reduction for `n = 2^p - d` with a big `d`.
pub fn _private_int_reduce_2k_l(a: &mut Int, n: &Int, d: &Int) -> Error {
    let p = internal_count_bits(n) as isize;
    loop {
        let mut q = Int::new();
        let acopy = a.clone();
        let err = internal_int_shrmod(&mut q, Some(a), &acopy, p);
        if err != Error::None {
            return err;
        }
        let qcopy = q.clone();
        let err = internal_int_mul(&mut q, &qcopy, d);
        if err != Error::None {
            return err;
        }
        let acopy2 = a.clone();
        let err = internal_int_add_signed(a, &acopy2, &q);
        if err != Error::None {
            return err;
        }
        if internal_lt_abs(a, n) {
            break;
        }
        let acopy3 = a.clone();
        let err = internal_int_sub_signed(a, &acopy3, n);
        if err != Error::None {
            return err;
        }
    }
    return Error::None;
}

/// Return whether `a` is a diminished-radix modulus.
pub fn _private_int_reduce_is_2k(a: &Int) -> (bool, Error) {
    if internal_int_is_zero(a) {
        return (false, Error::None);
    }
    if a.used == 1 {
        return (true, Error::None);
    }
    if a.digit[0] == 0 {
        return (false, Error::None);
    }
    let iy = internal_count_bits(a);
    let mut iw = 1usize;
    let mut iz = 1u64;
    let mut ix = _DIGIT_BITS as usize;
    while ix < iy {
        if (a.digit[iw] & iz) == 0 {
            return (false, Error::None);
        }
        iz <<= 1;
        if iz > _DIGIT_MAX {
            iw += 1;
            iz = 1;
        }
        ix += 1;
    }
    return (true, Error::None);
}

/// Return whether `a` is a diminished-radix modulus with a big `d`.
pub fn _private_int_reduce_is_2k_l(a: &Int) -> (bool, Error) {
    if internal_int_is_zero(a) {
        return (false, Error::None);
    }
    if a.used == 1 {
        return (true, Error::None);
    }
    let mut iy = 0usize;
    let mut ix = 0usize;
    while ix < a.used {
        if a.digit[ix] == _DIGIT_MAX {
            iy += 1;
        }
        ix += 1;
    }
    return (iy >= a.used / 2, Error::None);
}

/// Compute the diminished-radix setup digit.
pub fn _private_int_reduce_2k_setup(a: &Int) -> (DIGIT, Error) {
    let mut tmp = Int::new();
    let err = internal_int_power_of_two(&mut tmp, internal_count_bits(a) as isize);
    if err != Error::None {
        return (0, err);
    }
    let tcopy = tmp.clone();
    let err = internal_int_sub_signed(&mut tmp, &tcopy, a);
    if err != Error::None {
        return (0, err);
    }
    return (tmp.digit[0], Error::None);
}

/// Compute the diminished-radix setup value for a big `d`.
pub fn _private_int_reduce_2k_setup_l(mu: &mut Int, p: &Int) -> Error {
    let mut tmp = Int::new();
    let err = internal_int_power_of_two(&mut tmp, internal_count_bits(p) as isize);
    if err != Error::None {
        return err;
    }
    let tcopy = tmp.clone();
    return internal_int_sub_signed(mu, &tcopy, p);
}
