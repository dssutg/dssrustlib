//! This crate has no dependencies, so the needed parsing and value types are kept privately here.

///
pub type int = i64;
///
pub type uint = u64;
///
pub type rune = char;
///
pub type byte = u8;
///
pub type string = String;
///
pub type cstring = String;
///
pub type b8 = bool;
///
pub type b16 = bool;
///
pub type b32 = bool;
///
pub type b64 = bool;

/// IEEE binary16 value used by `f16`, `complex32`, and `quaternion64`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct f16 {
    /// The raw IEEE binary16 bit pattern.
    pub bits: u16,
}

impl f16 {
    /// Builds an `f16` from its raw bit pattern.
    pub fn from_bits(bits: u16) -> f16 {
        return f16 { bits };
    }

    /// Returns the raw IEEE binary16 bit pattern.
    pub fn to_bits(&self) -> u16 {
        return self.bits;
    }

    /// Converts an `f64` to the nearest `f16` (via `f32`).
    pub fn from_f64(value: f64) -> f16 {
        let bits = f32_to_f16_bits(value as f32);
        return f16 { bits };
    }

    /// Widens this `f16` to `f32`.
    pub fn to_f32(&self) -> f32 {
        return f16_to_f32(self.bits);
    }

    /// Widens this `f16` to `f64`.
    pub fn to_f64(&self) -> f64 {
        return self.to_f32() as f64;
    }
}

fn f16_to_f32(bits: u16) -> f32 {
    let sign = ((bits >> 15) & 1) as u32;
    let exponent = ((bits >> 10) & 0x1f) as u32;
    let fraction = (bits & 0x03ff) as u32;
    if exponent == 0 {
        if fraction == 0 {
            if sign == 1 {
                return -0.0;
            }
            return 0.0;
        }
        let value = (fraction as f32) * 2f32.powi(-24);
        if sign == 1 {
            return -value;
        }
        return value;
    }
    if exponent == 0x1f {
        let bits32 = (sign << 31) | 0x7f80_0000 | (fraction << 13);
        return f32::from_bits(bits32);
    }
    let bits32 = (sign << 31) | ((exponent - 15 + 127) << 23) | (fraction << 13);
    return f32::from_bits(bits32);
}

fn f32_to_f16_bits(value: f32) -> u16 {
    let bits = value.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exponent = ((bits >> 23) & 0xff) as i32;
    let fraction = bits & 0x007f_ffff;
    if exponent == 0xff {
        if fraction == 0 {
            return sign | 0x7c00;
        }
        let mut nan = sign | 0x7e00 | ((fraction >> 13) as u16);
        if nan & 0x03ff == 0 {
            nan |= 1;
        }
        return nan;
    }
    let new_exp = exponent - 127 + 15;
    if new_exp >= 31 {
        return sign | 0x7c00;
    }
    if new_exp <= 0 {
        if new_exp < -10 {
            return sign;
        }
        let mantissa = fraction | 0x0080_0000;
        let shift = (14 - new_exp) as u32;
        let mut half = (mantissa >> shift) as u16;
        let round_bit = 1u32 << (shift - 1);
        if (mantissa & (round_bit | (round_bit - 1))) != 0 {
            half += 1;
        }
        return sign | half;
    }
    let mut half = sign | ((new_exp as u16) << 10) | ((fraction >> 13) as u16);
    let remainder = fraction & 0x1fff;
    if remainder > 0x1000 || (remainder == 0x1000 && (half & 1) != 0) {
        half += 1;
    }
    return half;
}

/// 32-bit complex number (two `f16` components).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct complex32 {
    /// Real component.
    pub real: f16,
    /// Imaginary component.
    pub imag: f16,
}

/// 64-bit complex number (two `f32` components).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct complex64 {
    /// Real component.
    pub real: f32,
    /// Imaginary component.
    pub imag: f32,
}

/// 128-bit complex number (two `f64` components).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct complex128 {
    /// Real component.
    pub real: f64,
    /// Imaginary component.
    pub imag: f64,
}

/// 64-bit quaternion (four `f16` components).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct quaternion64 {
    /// Real component.
    pub real: f16,
    /// Imaginary (`i`) component.
    pub imag: f16,
    /// `j` component.
    pub jmag: f16,
    /// `k` component.
    pub kmag: f16,
}

/// 128-bit quaternion (four `f32` components).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct quaternion128 {
    /// Real component.
    pub real: f32,
    /// Imaginary (`i`) component.
    pub imag: f32,
    /// `j` component.
    pub jmag: f32,
    /// `k` component.
    pub kmag: f32,
}

/// 256-bit quaternion (four `f64` components).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct quaternion256 {
    /// Real component.
    pub real: f64,
    /// Imaginary (`i`) component.
    pub imag: f64,
    /// `j` component.
    pub jmag: f64,
    /// `k` component.
    pub kmag: f64,
}

/// Calendar date used by [`DateTime`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Date {
    /// Year.
    pub year: i64,
    /// Month (1-12).
    pub month: u8,
    /// Day of month (1-31).
    pub day: u8,
}

/// Time of day used by [`DateTime`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Time_Of_Day {
    /// Hour (0-23).
    pub hour: u8,
    /// Minute (0-59).
    pub minute: u8,
    /// Second (0-60, allowing a leap second).
    pub second: u8,
    /// Nanoseconds within the second.
    pub nanosecond: u32,
}

/// Date and time components parsed from an RFC 3339 string.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DateTime {
    /// Calendar date.
    pub date: Date,
    /// Time of day.
    pub time: Time_Of_Day,
}

///
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Time {
    /// Seconds since the Unix epoch (UTC).
    pub seconds: i64,
    /// Nanoseconds within the second.
    pub nanoseconds: i32,
}

///
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Host {
    /// Hostname text.
    pub hostname: String,
    ///
    pub port: i64,
}

///
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Endpoint {
    /// Address text (IPv4 or IPv6).
    pub address: String,
    ///
    pub port: i64,
}

/// A parsed network host or endpoint, mirroring `net.Host_Or_Endpoint`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Host_Or_Endpoint {
    ///
    Host(Host),
    ///
    Endpoint(Endpoint),
}

pub(crate) fn parse_bool_value(s: &str) -> Option<bool> {
    match s {
        "1" | "t" | "T" | "true" | "TRUE" | "True" => return Some(true),
        "0" | "f" | "F" | "false" | "FALSE" | "False" => return Some(false),
        _ => return None,
    }
}

fn digit_value(byte: u8) -> u32 {
    if byte >= b'0' && byte <= b'9' {
        return (byte - b'0') as u32;
    }
    if byte >= b'a' && byte <= b'z' {
        return (byte - b'a') as u32 + 10;
    }
    if byte >= b'A' && byte <= b'Z' {
        return (byte - b'A') as u32 + 10;
    }
    return 16;
}

pub(crate) fn parse_u64_base(s: &str, base: u32) -> Option<u64> {
    if s.is_empty() {
        return None;
    }
    let bytes = s.as_bytes();
    let mut start: usize = 0;
    if bytes.len() > 1 && bytes[0] == b'+' {
        start = 1;
    }
    let mut value: u64 = 0;
    let mut digits: usize = 0;
    let mut i = start;
    while i < bytes.len() {
        let byte = bytes[i];
        if byte == b'_' {
            i += 1;
            continue;
        }
        let v = digit_value(byte) as u64;
        if v >= base as u64 {
            return None;
        }
        let multiplied = match value.checked_mul(base as u64) {
            Some(result) => result,
            None => return None,
        };
        let added = match multiplied.checked_add(v) {
            Some(result) => result,
            None => return None,
        };
        value = added;
        digits += 1;
        i += 1;
    }
    if digits == 0 {
        return None;
    }
    return Some(value);
}

fn parse_u128_with_base(bytes: &[u8], base: u32) -> Option<u128> {
    let mut value: u128 = 0;
    let mut digits: usize = 0;
    let mut i: usize = 0;
    while i < bytes.len() {
        let byte = bytes[i];
        if byte == b'_' {
            i += 1;
            continue;
        }
        let v = digit_value(byte) as u128;
        if v >= base as u128 {
            return None;
        }
        let multiplied = match value.checked_mul(base as u128) {
            Some(result) => result,
            None => return None,
        };
        let added = match multiplied.checked_add(v) {
            Some(result) => result,
            None => return None,
        };
        value = added;
        digits += 1;
        i += 1;
    }
    if digits == 0 {
        return None;
    }
    return Some(value);
}

pub(crate) fn parse_u128_value(s: &str) -> Option<u128> {
    if s.is_empty() {
        return None;
    }
    let bytes = s.as_bytes();
    let mut start: usize = 0;
    if bytes.len() > 1 && bytes[0] == b'+' {
        start = 1;
    }
    let rest = &bytes[start..];
    if rest.is_empty() {
        return None;
    }
    let mut base: u32 = 10;
    let mut digits_start: usize = 0;
    if rest.len() > 2 && rest[0] == b'0' {
        match rest[1] {
            b'b' => {
                base = 2;
                digits_start = 2;
            }
            b'o' => {
                base = 8;
                digits_start = 2;
            }
            b'd' => {
                base = 10;
                digits_start = 2;
            }
            b'z' => {
                base = 12;
                digits_start = 2;
            }
            b'x' => {
                base = 16;
                digits_start = 2;
            }
            _ => {}
        }
    }
    return parse_u128_with_base(&rest[digits_start..], base);
}

pub(crate) fn parse_i128_value(s: &str) -> Option<i128> {
    if s.is_empty() {
        return None;
    }
    let bytes = s.as_bytes();
    let mut start: usize = 0;
    let mut negative = false;
    if bytes[0] == b'-' {
        negative = true;
        start = 1;
    } else if bytes[0] == b'+' {
        start = 1;
    }
    if start >= bytes.len() {
        return None;
    }
    let rest = &bytes[start..];
    let mut base: u32 = 10;
    let mut digits_start: usize = 0;
    if rest.len() > 2 && rest[0] == b'0' {
        match rest[1] {
            b'b' => {
                base = 2;
                digits_start = 2;
            }
            b'o' => {
                base = 8;
                digits_start = 2;
            }
            b'd' => {
                base = 10;
                digits_start = 2;
            }
            b'z' => {
                base = 12;
                digits_start = 2;
            }
            b'x' => {
                base = 16;
                digits_start = 2;
            }
            _ => {}
        }
    }
    let magnitude = match parse_u128_with_base(&rest[digits_start..], base) {
        Some(value) => value,
        None => return None,
    };
    if negative {
        let min_magnitude: u128 = 1u128 << 127;
        if magnitude > min_magnitude {
            return None;
        }
        if magnitude == min_magnitude {
            return Some(i128::MIN);
        }
        return Some(-(magnitude as i128));
    }
    if magnitude > i128::MAX as u128 {
        return None;
    }
    return Some(magnitude as i128);
}

fn common_prefix_len_ignore_case(s: &str, prefix: &str) -> usize {
    let s_bytes = s.as_bytes();
    let p_bytes = prefix.as_bytes();
    let mut n = p_bytes.len();
    if n > s_bytes.len() {
        n = s_bytes.len();
    }
    let mut i: usize = 0;
    while i < n {
        let mut c = s_bytes[i];
        if c >= b'A' && c <= b'Z' {
            c += b'a' - b'A';
        }
        if c != p_bytes[i] {
            return i;
        }
        i += 1;
    }
    return n;
}

pub(crate) fn parse_f64_prefix(s: &str) -> (f64, usize, bool) {
    if s.is_empty() {
        return (0.0, 0, false);
    }
    let bytes = s.as_bytes();
    let mut sign: i32 = 1;
    let mut nsign: usize = 0;
    if bytes[0] == b'+' || bytes[0] == b'-' {
        if bytes[0] == b'-' {
            sign = -1;
        }
        nsign = 1;
    }
    let rest = &s[nsign..];
    if !rest.is_empty() {
        let first = rest.as_bytes()[0];
        if first == b'i' || first == b'I' {
            let m = common_prefix_len_ignore_case(rest, "infinity");
            if m >= 3 && m < 9 {
                let nr = if m == 8 { nsign + 8 } else { nsign + 3 };
                let value = if sign < 0 {
                    f64::NEG_INFINITY
                } else {
                    f64::INFINITY
                };
                return (value, nr, true);
            }
        } else if first == b'n' || first == b'N' {
            if common_prefix_len_ignore_case(rest, "nan") == 3 {
                let mut nr = nsign + 3;
                let rest_bytes = rest.as_bytes();
                if rest_bytes.len() > 3 && rest_bytes[3] == b'(' {
                    let mut j: usize = 4;
                    while j < rest_bytes.len() {
                        let b = rest_bytes[j];
                        if b == b')' {
                            nr = nsign + j + 1;
                            break;
                        }
                        let allowed = (b >= b'0' && b <= b'9')
                            || (b >= b'a' && b <= b'z')
                            || (b >= b'A' && b <= b'Z')
                            || b == b'_';
                        if !allowed {
                            break;
                        }
                        j += 1;
                    }
                }
                let value = if sign < 0 { -f64::NAN } else { f64::NAN };
                return (value, nr, true);
            }
        }
    }

    let mut i: usize = 0;
    if bytes[0] == b'+' || bytes[0] == b'-' {
        i = 1;
    }
    let mut digits: usize = 0;
    while i < bytes.len() && bytes[i] >= b'0' && bytes[i] <= b'9' {
        i += 1;
        digits += 1;
    }
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        while i < bytes.len() && bytes[i] >= b'0' && bytes[i] <= b'9' {
            i += 1;
            digits += 1;
        }
    }
    if digits == 0 {
        return (0.0, 0, false);
    }
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        let mut j = i + 1;
        if j < bytes.len() && (bytes[j] == b'+' || bytes[j] == b'-') {
            j += 1;
        }
        let exp_start = j;
        while j < bytes.len() && bytes[j] >= b'0' && bytes[j] <= b'9' {
            j += 1;
        }
        if j > exp_start {
            i = j;
        }
    }
    let prefix = &s[..i];
    match prefix.parse::<f64>() {
        Ok(value) => return (value, i, true),
        Err(_) => return (0.0, 0, false),
    }
}

pub(crate) fn parse_f64_full(s: &str) -> Option<f64> {
    let result = parse_f64_prefix(s);
    let value = result.0;
    let nr = result.1;
    let ok = result.2;
    if ok && nr == s.len() {
        return Some(value);
    }
    return None;
}

pub(crate) fn parse_complex128(s: &str) -> Option<complex128> {
    let real_result = parse_f64_prefix(s);
    let mut real_value = real_result.0;
    let nr_r = real_result.1;
    let real_ok = real_result.2;
    let mut imag_value: f64 = 0.0;
    let mut nr_i: usize = 0;
    let mut imag_ok = true;
    let bytes = s.as_bytes();
    if nr_r < bytes.len() {
        let c = bytes[nr_r];
        if c == b'+' || c == b'-' || c == b'n' || c == b'N' {
            let imag_result = parse_f64_prefix(&s[nr_r..]);
            imag_value = imag_result.0;
            nr_i = imag_result.1;
            imag_ok = imag_result.2;
        }
    }
    let mut i_parsed = s.len() > nr_r + nr_i && bytes[nr_r + nr_i] == b'i';
    if !i_parsed {
        imag_value = 0.0;
        nr_i = 0;
    } else if nr_i == 0 {
        let old_real = real_value;
        real_value = 0.0;
        imag_value = old_real;
        i_parsed = nr_r > 0;
    }
    let ok = i_parsed && real_ok && imag_ok && s.len() == nr_r + nr_i + 1;
    if !ok {
        return None;
    }
    return Some(complex128 {
        real: real_value,
        imag: imag_value,
    });
}

fn quat_iter(
    iter: &mut &str,
    terminator: u8,
    nr_total: &mut usize,
    state: bool,
    valid: &mut bool,
) -> (f64, bool) {
    if !state || iter.is_empty() {
        return (0.0, false);
    }
    let first = iter.as_bytes()[0];
    if first != b'+' && first != b'-' && first != b'n' && first != b'N' {
        return (0.0, false);
    }
    let result = parse_f64_prefix(iter);
    let mut value = result.0;
    let nr = result.1;
    let number_ok = result.2;
    *iter = &iter[nr..];
    if nr > 0 && !iter.is_empty() && iter.as_bytes()[0] == terminator {
        *iter = &iter[1..];
        *nr_total += nr + 1;
        *valid = *valid && number_ok;
        return (value, true);
    }
    value = 0.0;
    return (value, false);
}

pub(crate) fn parse_quaternion256(s: &str) -> Option<quaternion256> {
    let real_result = parse_f64_prefix(s);
    let mut real_value = real_result.0;
    let nr_initial = real_result.1;
    let mut valid = real_result.2;
    let mut nr = nr_initial;
    let mut iter = &s[nr_initial..];
    let mut ok = nr_initial > 0;
    let imag_value: f64;
    let jmag_value: f64;
    let kmag_value: f64;

    if ok && !iter.is_empty() && iter.as_bytes()[0] == b'i' {
        imag_value = real_value;
        real_value = 0.0;
        iter = &iter[1..];
        nr += 1;
    } else {
        let result = quat_iter(&mut iter, b'i', &mut nr, ok, &mut valid);
        imag_value = result.0;
        ok = result.1;
    }
    let j_result = quat_iter(&mut iter, b'j', &mut nr, ok, &mut valid);
    jmag_value = j_result.0;
    ok = j_result.1;
    let k_result = quat_iter(&mut iter, b'k', &mut nr, ok, &mut valid);
    kmag_value = k_result.0;
    ok = k_result.1;

    if !iter.is_empty() || !valid {
        ok = false;
    }
    if !ok {
        return None;
    }
    return Some(quaternion256 {
        real: real_value,
        imag: imag_value,
        jmag: jmag_value,
        kmag: kmag_value,
    });
}

pub(crate) fn parse_rune_value(s: &str) -> Option<char> {
    let mut chars = s.chars();
    let first = chars.next();
    let second = chars.next();
    match first {
        Some(value) => match second {
            None => return Some(value),
            Some(_) => return None,
        },
        None => return None,
    }
}

fn parse_digits(s: &str, start: usize, count: usize) -> Option<i64> {
    let bytes = s.as_bytes();
    if start + count > bytes.len() {
        return None;
    }
    let mut value: i64 = 0;
    let mut i: usize = 0;
    while i < count {
        let b = bytes[start + i];
        if b < b'0' || b > b'9' {
            return None;
        }
        value = value * 10 + (b - b'0') as i64;
        i += 1;
    }
    return Some(value);
}

struct Rfc3339_Parts {
    date: Date,
    time: Time_Of_Day,
    offset_seconds: i64,
}

fn parse_rfc3339_parts(s: &str) -> Option<Rfc3339_Parts> {
    let bytes = s.as_bytes();
    if bytes.len() < 20 {
        return None;
    }
    if bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    if bytes[10] != b'T' && bytes[10] != b't' {
        return None;
    }
    if bytes[13] != b':' || bytes[16] != b':' {
        return None;
    }
    let year = match parse_digits(s, 0, 4) {
        Some(value) => value,
        None => return None,
    };
    let month = match parse_digits(s, 5, 2) {
        Some(value) => value,
        None => return None,
    };
    let day = match parse_digits(s, 8, 2) {
        Some(value) => value,
        None => return None,
    };
    let hour = match parse_digits(s, 11, 2) {
        Some(value) => value,
        None => return None,
    };
    let minute = match parse_digits(s, 14, 2) {
        Some(value) => value,
        None => return None,
    };
    let second = match parse_digits(s, 17, 2) {
        Some(value) => value,
        None => return None,
    };
    if month < 1 || month > 12 || day < 1 || day > 31 {
        return None;
    }
    if hour < 0 || hour > 23 || minute < 0 || minute > 59 || second < 0 || second > 60 {
        return None;
    }
    let mut i: usize = 19;
    let mut nanosecond: u32 = 0;
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        let frac_start = i;
        let mut scale: u32 = 100_000_000;
        while i < bytes.len() && bytes[i] >= b'0' && bytes[i] <= b'9' {
            if scale > 0 {
                nanosecond += ((bytes[i] - b'0') as u32) * scale;
                scale /= 10;
            }
            i += 1;
        }
        if i == frac_start {
            return None;
        }
    }
    let mut offset_seconds: i64 = 0;
    if i >= bytes.len() {
        return None;
    }
    if bytes[i] == b'Z' || bytes[i] == b'z' {
        i += 1;
    } else if bytes[i] == b'+' || bytes[i] == b'-' {
        let sign: i64 = if bytes[i] == b'-' { -1 } else { 1 };
        if i + 6 > bytes.len() || bytes[i + 3] != b':' {
            return None;
        }
        let off_hour = match parse_digits(s, i + 1, 2) {
            Some(value) => value,
            None => return None,
        };
        let off_minute = match parse_digits(s, i + 4, 2) {
            Some(value) => value,
            None => return None,
        };
        if off_hour > 23 || off_minute > 59 {
            return None;
        }
        offset_seconds = sign * (off_hour * 3600 + off_minute * 60);
        i += 6;
    } else {
        return None;
    }
    if i != bytes.len() {
        return None;
    }
    let date = Date {
        year,
        month: month as u8,
        day: day as u8,
    };
    let time = Time_Of_Day {
        hour: hour as u8,
        minute: minute as u8,
        second: second as u8,
        nanosecond,
    };
    return Some(Rfc3339_Parts {
        date,
        time,
        offset_seconds,
    });
}

pub(crate) fn parse_datetime(s: &str) -> Option<DateTime> {
    let parts = match parse_rfc3339_parts(s) {
        Some(value) => value,
        None => return None,
    };
    return Some(DateTime {
        date: parts.date,
        time: parts.time,
    });
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = month + if month > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    return era * 146097 + doe - 719468;
}

pub(crate) fn parse_time(s: &str) -> Option<Time> {
    let parts = match parse_rfc3339_parts(s) {
        Some(value) => value,
        None => return None,
    };
    let days = days_from_civil(
        parts.date.year,
        parts.date.month as i64,
        parts.date.day as i64,
    );
    let seconds = days * 86400
        + (parts.time.hour as i64) * 3600
        + (parts.time.minute as i64) * 60
        + (parts.time.second as i64)
        - parts.offset_seconds;
    return Some(Time {
        seconds,
        nanoseconds: parts.time.nanosecond as i32,
    });
}

fn parse_port_text(s: &str) -> Option<i64> {
    let value = match parse_i128_value(s) {
        Some(result) => result,
        None => return None,
    };
    if value < 0 || value > 65535 {
        return None;
    }
    return Some(value as i64);
}

fn is_ipv4_text(s: &str) -> bool {
    let bytes = s.as_bytes();
    let mut parts: usize = 0;
    let mut i: usize = 0;
    while i < bytes.len() {
        let start = i;
        let mut value: u32 = 0;
        while i < bytes.len() && bytes[i] >= b'0' && bytes[i] <= b'9' {
            value = value * 10 + (bytes[i] - b'0') as u32;
            i += 1;
        }
        if i == start || value > 255 {
            return false;
        }
        parts += 1;
        if i < bytes.len() {
            if bytes[i] != b'.' {
                return false;
            }
            i += 1;
            if i == bytes.len() {
                return false;
            }
        }
    }
    return parts == 4;
}

fn is_ipv6_text(s: &str) -> bool {
    if !s.contains(':') {
        return false;
    }
    let bytes = s.as_bytes();
    let mut i: usize = 0;
    while i < bytes.len() {
        let b = bytes[i];
        let allowed = (b >= b'0' && b <= b'9')
            || (b >= b'a' && b <= b'f')
            || (b >= b'A' && b <= b'F')
            || b == b':'
            || b == b'.';
        if !allowed {
            return false;
        }
        i += 1;
    }
    return true;
}

fn validate_hostname(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    let bytes = s.as_bytes();
    let mut i: usize = 0;
    while i < bytes.len() {
        let b = bytes[i];
        let allowed = (b >= b'a' && b <= b'z')
            || (b >= b'A' && b <= b'Z')
            || (b >= b'0' && b <= b'9')
            || b == b'-'
            || b == b'.'
            || b == b'_';
        if !allowed {
            return false;
        }
        i += 1;
    }
    return true;
}

pub(crate) fn parse_host_or_endpoint(s: &str) -> Option<Host_Or_Endpoint> {
    let mut host = s;
    let mut port: i64 = 0;
    let bytes = s.as_bytes();
    if !bytes.is_empty() && bytes[0] == b'[' {
        let mut close_index: Option<usize> = None;
        let mut i: usize = 1;
        while i + 1 < bytes.len() {
            if bytes[i] == b']' && bytes[i + 1] == b':' {
                close_index = Some(i);
                break;
            }
            i += 1;
        }
        match close_index {
            Some(index) => {
                host = &s[1..index];
                let port_text = &s[index + 2..];
                match parse_port_text(port_text) {
                    Some(value) => port = value,
                    None => return None,
                }
            }
            None => return None,
        }
    } else {
        let mut colon_count: usize = 0;
        let mut last_colon: usize = 0;
        let mut i: usize = 0;
        while i < bytes.len() {
            if bytes[i] == b':' {
                colon_count += 1;
                last_colon = i;
            }
            i += 1;
        }
        if colon_count == 1 {
            host = &s[..last_colon];
            let port_text = &s[last_colon + 1..];
            match parse_port_text(port_text) {
                Some(value) => port = value,
                None => return None,
            }
        }
    }
    if is_ipv4_text(host) || is_ipv6_text(host) {
        return Some(Host_Or_Endpoint::Endpoint(Endpoint {
            address: host.to_string(),
            port,
        }));
    }
    if !validate_hostname(host) {
        return None;
    }
    return Some(Host_Or_Endpoint::Host(Host {
        hostname: host.to_string(),
        port,
    }));
}
