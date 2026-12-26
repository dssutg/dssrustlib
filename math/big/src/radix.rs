//! Radix conversion, string parsing/formatting, byte packing and ASCII files.

use crate::common::*;
use crate::int::*;
use crate::logical::*;

/// Characters used in radix conversions: `0-9`, `A-Z`, `a-z`, `+`, `/`.
pub const RADIX_TABLE: &[u8; 64] =
    b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz+/";

/// Reverse lookup table for characters `'+'` through `'z'`.
pub const RADIX_TABLE_REVERSE: [u8; 80] = [
    0x3e, 0xff, 0xff, 0xff, 0x3f, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0xff,
    0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13,
    0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x20, 0x21, 0x22, 0x23,
    0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d,
    0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d,
];

/// Size of [`RADIX_TABLE_REVERSE`].
pub const RADIX_TABLE_REVERSE_SIZE: usize = 80;

fn non_finite_string(a: &Int) -> &'static str {
    if a.flags.contains(Flags::NAN) {
        return "NaN";
    }
    if a.sign == Sign::Negative {
        return "-Inf";
    }
    return "+Inf";
}

fn format_int(a: &Int, radix: i8, zero_terminate: bool) -> Result<Vec<u8>, Error> {
    let mut r = radix;
    if r <= 0 {
        r = 10;
    }
    if r < 2 || r > 64 {
        return Err(Error::Invalid_Argument);
    }
    if a.flags.contains(Flags::NAN) || a.flags.contains(Flags::INF) {
        if r > _MAX_NON_FINITE_RADIX {
            return Err(Error::Invalid_Argument);
        }
        let s = non_finite_string(a);
        let mut out: Vec<u8> = Vec::with_capacity(s.len() + 1);
        let mut i = 0usize;
        while i < s.len() {
            out.push(s.as_bytes()[i]);
            i += 1;
        }
        if zero_terminate {
            out.push(0);
        }
        return Ok(out);
    }

    let zero = internal_int_is_zero(a);
    if zero {
        let mut out: Vec<u8> = Vec::with_capacity(2);
        out.push(b'0');
        if zero_terminate {
            out.push(0);
        }
        return Ok(out);
    }

    let mut mag = mag_from_int(a);
    let mut digits: Vec<u8> = Vec::new();
    let rdigit = r as u64;
    if (rdigit & (rdigit - 1)) == 0 {
        let mut shift = 0u32;
        let mut b = rdigit;
        while b > 1 {
            b >>= 1;
            shift += 1;
        }
        let count = internal_count_bits(a);
        let mut offset = 0usize;
        while offset < count {
            let bits_to_get = if count - offset < shift as usize {
                count - offset
            } else {
                shift as usize
            };
            let part = internal_int_bitfield_extract(a, offset as isize, bits_to_get as isize);
            digits.push(RADIX_TABLE[(part.0 & 0x3f) as usize]);
            offset += shift as usize;
        }
        digits.reverse();
    } else {
        while mag.len() != 0 {
            let (q, rem) = mag_divmod_digit(&mag, rdigit);
            digits.push(RADIX_TABLE[rem as usize]);
            mag = q;
        }
        digits.reverse();
    }

    let mut out: Vec<u8> = Vec::with_capacity(digits.len() + 2);
    if a.sign == Sign::Negative {
        out.push(b'-');
    }
    let mut i = 0usize;
    while i < digits.len() {
        out.push(digits[i]);
        i += 1;
    }
    if zero_terminate {
        out.push(0);
    }
    return Ok(out);
}

/// Convert an `Int` to a string in the given radix.
pub fn int_itoa_string(a: &Int, radix: i8, zero_terminate: bool) -> (String, Error) {
    let res = format_int(a, radix, zero_terminate);
    match res {
        Ok(bytes) => {
            let mut s = String::with_capacity(bytes.len());
            let mut i = 0usize;
            while i < bytes.len() {
                if bytes[i] != 0 {
                    s.push(bytes[i] as char);
                }
                i += 1;
            }
            return (s, Error::None);
        }
        Err(e) => return (String::new(), e),
    }
}

/// Convert an `Int` to a NUL-terminated string.
pub fn int_itoa_cstring(a: &Int, radix: i8) -> (String, Error) {
    let res = format_int(a, radix, true);
    match res {
        Ok(bytes) => {
            let mut s = String::with_capacity(bytes.len());
            let mut i = 0usize;
            while i < bytes.len() {
                if bytes[i] != 0 {
                    s.push(bytes[i] as char);
                }
                i += 1;
            }
            return (s, Error::None);
        }
        Err(e) => return (String::new(), e),
    }
}

/// Write an `Int` into a caller-provided buffer.
pub fn int_itoa_raw(
    a: &Int,
    radix: i8,
    buffer: &mut [u8],
    size: isize,
    zero_terminate: bool,
) -> (usize, Error) {
    let res = format_int(a, radix, zero_terminate);
    let bytes = match res {
        Ok(b) => b,
        Err(e) => return (0, e),
    };
    let needed = if size < 0 { bytes.len() } else { size as usize };
    if buffer.len() < needed || buffer.len() < bytes.len() {
        return (0, Error::Buffer_Overflow);
    }
    let mut i = 0usize;
    while i < bytes.len() {
        buffer[i] = bytes[i];
        i += 1;
    }
    return (bytes.len(), Error::None);
}

/// Convert an `Int` to a string in the given radix.
pub fn itoa(a: &Int, radix: i8) -> (String, Error) {
    return int_itoa_string(a, radix, false);
}

/// Convert an `Int` to a string in the given radix.
pub fn int_to_string(a: &Int, radix: i8) -> (String, Error) {
    return int_itoa_string(a, radix, false);
}

/// Convert an `Int` to a NUL-terminated string.
pub fn int_to_cstring(a: &Int, radix: i8) -> (String, Error) {
    return int_itoa_cstring(a, radix);
}

/// Old digit extraction procedure, kept as ground truth for tests.
pub fn _itoa_raw_old(
    a: &Int,
    radix: i8,
    buffer: &mut [u8],
    zero_terminate: bool,
) -> (usize, Error) {
    return int_itoa_raw(a, radix, buffer, -1, zero_terminate);
}

/// Full digit extraction procedure.
pub fn _itoa_raw_full(
    a: &Int,
    radix: i8,
    buffer: &mut [u8],
    zero_terminate: bool,
) -> (usize, Error) {
    return int_itoa_raw(a, radix, buffer, -1, zero_terminate);
}

fn is_whitespace_or_nul(s: &[u8]) -> bool {
    let mut i = 0usize;
    while i < s.len() {
        match s[i] {
            b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r' | 0 => {}
            _ => return false,
        }
        i += 1;
    }
    return true;
}

/// Parse an ASCII string in the given radix into an `Int`.
pub fn int_atoi(res: &mut Int, input: &str, radix: i8, mut n: Option<&mut isize>) -> Error {
    let bytes = input.as_bytes();
    let mut pos = 0usize;
    if let Some(nn) = n.as_deref_mut() {
        *nn = 0;
    }
    if radix < 2 || radix > 64 {
        return Error::Invalid_Argument;
    }
    let err = error_if_immutable(res);
    if err != Error::None {
        return err;
    }
    let err = internal_int_clear(res, false);
    if err != Error::None {
        return err;
    }

    if radix <= _MAX_NON_FINITE_RADIX {
        let mut special = 0usize;
        if bytes.len() >= 4 && &bytes[0..4] == b"+Inf" {
            let err = internal_inf(res);
            if err != Error::None {
                return err;
            }
            special = 4;
        } else if bytes.len() >= 4 && &bytes[0..4] == b"-Inf" {
            let err = internal_minus_inf(res);
            if err != Error::None {
                return err;
            }
            special = 4;
        } else if bytes.len() >= 3 && &bytes[0..3] == b"NaN" {
            let err = internal_nan(res);
            if err != Error::None {
                return err;
            }
            special = 3;
        }
        if special > 0 {
            if let Some(nn) = n.as_deref_mut() {
                *nn = special as isize;
            }
            pos = special;
            if pos == bytes.len() {
                return Error::None;
            }
            if is_whitespace_or_nul(&bytes[pos..]) {
                return Error::Trailing_Whitespace;
            }
            return Error::Invalid_Character;
        }
    }

    let mut sign = Sign::Zero_or_Positive;
    if pos < bytes.len() && bytes[pos] == b'-' {
        pos += 1;
        sign = Sign::Negative;
    }
    if pos == bytes.len() {
        return Error::Empty_Input;
    }
    let digits_start = pos;

    while pos < bytes.len() {
        let mut ch = bytes[pos];
        if radix <= 36 && ch >= b'a' && ch <= b'z' {
            ch -= 32;
        }
        let pos_i = ch as i32 - b'+' as i32;
        if pos_i < 0 || (pos_i as usize) >= RADIX_TABLE_REVERSE_SIZE {
            break;
        }
        let y = RADIX_TABLE_REVERSE[pos_i as usize];
        if y >= radix as u8 {
            break;
        }
        let copy = res.clone();
        let err = internal_int_mul_digit(res, &copy, radix as DIGIT);
        if err != Error::None {
            return err;
        }
        let copy2 = res.clone();
        let err = internal_int_add_digit(res, &copy2, y as DIGIT);
        if err != Error::None {
            return err;
        }
        pos += 1;
    }

    if let Some(nn) = n.as_deref_mut() {
        if pos > digits_start {
            *nn = pos as isize;
        }
    }

    if pos == digits_start {
        if sign == Sign::Zero_or_Positive && is_whitespace_or_nul(&bytes[pos..]) {
            return Error::Empty_Input;
        }
        return Error::Invalid_Character;
    }

    if res.used > 0 {
        res.sign = sign;
    }
    let err = internal_clamp(res);
    if err != Error::None {
        return err;
    }

    if pos == bytes.len() {
        return Error::None;
    }
    if is_whitespace_or_nul(&bytes[pos..]) {
        return Error::Trailing_Whitespace;
    }
    return Error::Invalid_Character;
}

/// Parse an ASCII string in the given radix into an `Int`.
pub fn atoi(res: &mut Int, input: &str, radix: i8, n: Option<&mut isize>) -> Error {
    return int_atoi(res, input, radix, n);
}

/// Parse an ASCII string in the given radix into an `Int`.
pub fn string_to_int(res: &mut Int, input: &str, radix: i8, n: Option<&mut isize>) -> Error {
    return int_atoi(res, input, radix, n);
}

/// Return the buffer size needed to format an `Int` in the given radix.
pub fn radix_size(a: &Int, radix: i8, zero_terminate: bool) -> (isize, Error) {
    let res = format_int(a, radix, zero_terminate);
    match res {
        Ok(bytes) => return (bytes.len() as isize, Error::None),
        Err(e) => return (-1, e),
    }
}

/// Read an `Int` from an ASCII file.
pub fn internal_int_read_from_ascii_file(a: &mut Int, filename: &str, radix: i8) -> Error {
    let data = match std::fs::read(filename) {
        Ok(d) => d,
        Err(_) => return Error::Cannot_Read_File,
    };
    let mut s = String::new();
    let mut i = 0usize;
    while i < data.len() {
        s.push(data[i] as char);
        i += 1;
    }
    let mut err = int_atoi(a, &s, radix, None);
    if err == Error::Trailing_Whitespace {
        err = Error::None;
    }
    return err;
}

/// Write an `Int` to an ASCII file.
pub fn internal_int_write_to_ascii_file(a: &Int, filename: &str, radix: i8) -> Error {
    let res = int_itoa_string(a, radix, false);
    if res.1 != Error::None {
        return res.1;
    }
    let s = res.0;
    let bytes = s.as_bytes();
    match std::fs::write(filename, bytes) {
        Ok(_) => return Error::None,
        Err(_) => return Error::Cannot_Write_File,
    }
}

/// Return the byte size needed for the binary representation.
pub fn int_to_bytes_size(a: &Int, signed: bool) -> (isize, Error) {
    let err = error_if_non_finite(a);
    if err != Error::None {
        return (0, err);
    }
    let size_in_bits = internal_count_bits(a);
    let mut size_in_bytes = size_in_bits / 8;
    if size_in_bits % 8 != 0 {
        size_in_bytes += 1;
    }
    if signed {
        size_in_bytes += 1;
    }
    return (size_in_bytes as isize, Error::None);
}

/// Write a little-endian binary representation.
pub fn int_to_bytes_little(a: &Int, buf: &mut [u8], signed: bool) -> Error {
    let size = int_to_bytes_size(a, signed);
    if size.1 != Error::None {
        return size.1;
    }
    if size.0 as usize > buf.len() {
        return Error::Buffer_Overflow;
    }
    let mut i = 0usize;
    while i < buf.len() {
        buf[i] = 0;
        i += 1;
    }
    let size_in_bits = internal_count_bits(a);
    let mut byte_count = size_in_bits / 8;
    if size_in_bits % 8 != 0 {
        byte_count += 1;
    }
    if signed {
        buf[buf.len() - 1] = if a.sign == Sign::Negative { 1 } else { 0 };
    }
    i = 0;
    while i < byte_count {
        let bits = internal_int_bitfield_extract(a, (i * 8) as isize, 8);
        buf[i] = (bits.0 & 255) as u8;
        i += 1;
    }
    return Error::None;
}

/// Write a big-endian binary representation.
pub fn int_to_bytes_big(a: &Int, buf: &mut [u8], signed: bool) -> Error {
    let size = int_to_bytes_size(a, signed);
    if size.1 != Error::None {
        return size.1;
    }
    if size.0 as usize > buf.len() {
        return Error::Buffer_Overflow;
    }
    let mut i = 0usize;
    while i < buf.len() {
        buf[i] = 0;
        i += 1;
    }
    let size_in_bits = internal_count_bits(a);
    let mut byte_count = size_in_bits / 8;
    if size_in_bits % 8 != 0 {
        byte_count += 1;
    }
    if signed {
        buf[0] = if a.sign == Sign::Negative { 1 } else { 0 };
    }
    i = 0;
    while i < byte_count {
        let bits = internal_int_bitfield_extract(a, (i * 8) as isize, 8);
        buf[buf.len() - 1 - i] = (bits.0 & 255) as u8;
        i += 1;
    }
    return Error::None;
}

/// Write a Python-compatible little-endian binary representation.
pub fn int_to_bytes_little_python(a: &Int, buf: &mut [u8], signed: bool) -> Error {
    if !signed && a.sign == Sign::Negative {
        return Error::Invalid_Argument;
    }
    let size = int_to_bytes_size(a, signed);
    if size.1 != Error::None {
        return size.1;
    }
    if size.0 as usize > buf.len() {
        return Error::Buffer_Overflow;
    }
    let l = buf.len();
    if a.sign == Sign::Negative {
        let mut t = Int::new();
        let err = internal_int_complement(&mut t, a);
        if err != Error::None {
            return err;
        }
        let mut i = 0usize;
        while i < l {
            buf[i] = 255;
            i += 1;
        }
        let size_in_bits = internal_count_bits(&t);
        let mut byte_count = size_in_bits / 8;
        if size_in_bits % 8 != 0 {
            byte_count += 1;
        }
        i = 0;
        while i < byte_count {
            let bits = internal_int_bitfield_extract(&t, (i * 8) as isize, 8);
            buf[i] = 255 - (bits.0 & 255) as u8;
            i += 1;
        }
        buf[l - 1] = 255;
    } else {
        let mut i = 0usize;
        while i < l {
            buf[i] = 0;
            i += 1;
        }
        let size_in_bits = internal_count_bits(a);
        let mut byte_count = size_in_bits / 8;
        if size_in_bits % 8 != 0 {
            byte_count += 1;
        }
        i = 0;
        while i < byte_count {
            let bits = internal_int_bitfield_extract(a, (i * 8) as isize, 8);
            buf[i] = (bits.0 & 255) as u8;
            i += 1;
        }
    }
    return Error::None;
}

/// Write a Python-compatible big-endian binary representation.
pub fn int_to_bytes_big_python(a: &Int, buf: &mut [u8], signed: bool) -> Error {
    if !signed && a.sign == Sign::Negative {
        return Error::Invalid_Argument;
    }
    if a.sign == Sign::Zero_or_Positive {
        return int_to_bytes_big(a, buf, signed);
    }
    let size = int_to_bytes_size(a, signed);
    if size.1 != Error::None {
        return size.1;
    }
    if size.0 as usize > buf.len() {
        return Error::Buffer_Overflow;
    }
    let l = buf.len();
    let mut t = Int::new();
    let err = internal_int_complement(&mut t, a);
    if err != Error::None {
        return err;
    }
    let mut i = 0usize;
    while i < l {
        buf[i] = 255;
        i += 1;
    }
    let size_in_bits = internal_count_bits(&t);
    let mut byte_count = size_in_bits / 8;
    if size_in_bits % 8 != 0 {
        byte_count += 1;
    }
    i = 0;
    while i < byte_count {
        let bits = internal_int_bitfield_extract(&t, (i * 8) as isize, 8);
        buf[l - 1 - i] = 255 - (bits.0 & 255) as u8;
        i += 1;
    }
    buf[0] = 255;
    return Error::None;
}

fn accumulate_bytes(dest: &mut Int, data: &[u8], big_endian: bool, complement: bool) -> Error {
    let err = internal_int_clear(dest, false);
    if err != Error::None {
        return err;
    }
    let mut i = 0usize;
    while i < data.len() {
        let idx = if big_endian { i } else { data.len() - 1 - i };
        let mut v = data[idx];
        if complement {
            v = 255 - v;
        }
        let copy = dest.clone();
        let err = internal_int_mul_digit(dest, &copy, 256);
        if err != Error::None {
            return err;
        }
        let copy2 = dest.clone();
        let err = internal_int_add_digit(dest, &copy2, v as DIGIT);
        if err != Error::None {
            return err;
        }
        i += 1;
    }
    return Error::None;
}

/// Read a big-endian binary representation.
pub fn int_from_bytes_big(a: &mut Int, buf: &[u8], signed: bool) -> Error {
    let err = error_if_immutable(a);
    if err != Error::None {
        return err;
    }
    if buf.len() == 0 {
        return internal_int_clear(a, false);
    }
    let mut sign = Sign::Zero_or_Positive;
    let data: &[u8];
    if signed {
        sign = if buf[0] == 0 {
            Sign::Zero_or_Positive
        } else {
            Sign::Negative
        };
        data = &buf[1..];
    } else {
        data = buf;
    }
    let err = accumulate_bytes(a, data, true, false);
    if err != Error::None {
        return err;
    }
    a.sign = sign;
    return internal_clamp(a);
}

/// Read a big-endian Python binary representation.
pub fn int_from_bytes_big_python(a: &mut Int, buf: &[u8], signed: bool) -> Error {
    let err = error_if_immutable(a);
    if err != Error::None {
        return err;
    }
    if buf.len() == 0 {
        return internal_int_clear(a, false);
    }
    let mut sign = Sign::Zero_or_Positive;
    if signed && (buf[0] & 0x80) != 0 {
        sign = Sign::Negative;
    }
    if sign == Sign::Negative {
        let err = accumulate_bytes(a, buf, true, true);
        if err != Error::None {
            return err;
        }
        let copy = a.clone();
        let err = internal_int_add_digit(a, &copy, 1);
        if err != Error::None {
            return err;
        }
        a.sign = Sign::Negative;
        return internal_clamp(a);
    }
    let err = accumulate_bytes(a, buf, true, false);
    if err != Error::None {
        return err;
    }
    a.sign = Sign::Zero_or_Positive;
    return internal_clamp(a);
}

/// Read a little-endian binary representation.
pub fn int_from_bytes_little(a: &mut Int, buf: &[u8], signed: bool) -> Error {
    let err = error_if_immutable(a);
    if err != Error::None {
        return err;
    }
    if buf.len() == 0 {
        return internal_int_clear(a, false);
    }
    let mut sign = Sign::Zero_or_Positive;
    let data: &[u8];
    if signed {
        sign = if buf[buf.len() - 1] == 0 {
            Sign::Zero_or_Positive
        } else {
            Sign::Negative
        };
        data = &buf[..buf.len() - 1];
    } else {
        data = buf;
    }
    let err = accumulate_bytes(a, data, false, false);
    if err != Error::None {
        return err;
    }
    a.sign = sign;
    return internal_clamp(a);
}

/// Read a little-endian Python binary representation.
pub fn int_from_bytes_little_python(a: &mut Int, buf: &[u8], signed: bool) -> Error {
    let err = error_if_immutable(a);
    if err != Error::None {
        return err;
    }
    if buf.len() == 0 {
        return internal_int_clear(a, false);
    }
    let mut sign = Sign::Zero_or_Positive;
    if signed && (buf[buf.len() - 1] & 0x80) != 0 {
        sign = Sign::Negative;
    }
    if sign == Sign::Negative {
        let err = accumulate_bytes(a, buf, false, true);
        if err != Error::None {
            return err;
        }
        let copy = a.clone();
        let err = internal_int_add_digit(a, &copy, 1);
        if err != Error::None {
            return err;
        }
        a.sign = Sign::Negative;
        return internal_clamp(a);
    }
    let err = accumulate_bytes(a, buf, false, false);
    if err != Error::None {
        return err;
    }
    a.sign = Sign::Zero_or_Positive;
    return internal_clamp(a);
}

/// Unsigned integer word types accepted by pack/unpack.
pub trait Pack_Word: Copy {
    /// Bit width of the word.
    const BITS: usize;
    /// Convert from a `u128`.
    fn from_u128(v: u128) -> Self;
    /// Convert to a `u128`.
    fn to_u128(self) -> u128;
}

macro_rules! impl_pack_word {
    ($($t:ty),*) => {
        $(
            impl Pack_Word for $t {
                const BITS: usize = <$t>::BITS as usize;
                fn from_u128(v: u128) -> Self {
                    return v as $t;
                }
                fn to_u128(self) -> u128 {
                    return self as u128;
                }
            }
        )*
    };
}

impl_pack_word!(u8, u16, u32, u64, u128);

/// Return the number of words needed to pack an `Int`.
pub fn internal_int_pack_count<T: Pack_Word>(a: &Int, nails: usize) -> usize {
    let bits = internal_count_bits(a);
    let size = std::mem::size_of::<T>();
    let type_bits = size * 8 - nails;
    let mut size_needed = bits / type_bits;
    if bits % type_bits != 0 {
        size_needed += 1;
    }
    return size_needed;
}

/// Pack an `Int` into unsigned words.
pub fn internal_int_pack<T: Pack_Word>(
    a: &Int,
    buf: &mut [T],
    nails: usize,
    order: Order,
) -> (usize, Error) {
    let type_size = std::mem::size_of::<T>();
    let type_bits = type_size * 8 - nails;
    let word_count = internal_int_pack_count::<T>(a, nails);
    let bit_count = internal_count_bits(a);
    if buf.len() < word_count {
        return (0, Error::Buffer_Overflow);
    }
    let mut i = 0usize;
    while i < word_count {
        let bit_offset = i * type_bits;
        let word_offset = if order == Order::MSB_First {
            word_count - i - 1
        } else {
            i
        };
        let mut bits_to_get = type_bits;
        if bit_count - bit_offset < bits_to_get {
            bits_to_get = bit_count - bit_offset;
        }
        let mut w = 0u128;
        let mut got = 0usize;
        while got < bits_to_get {
            let mut n = bits_to_get - got;
            if n > _WORD_BITS as usize {
                n = _WORD_BITS as usize;
            }
            let part = internal_int_bitfield_extract(a, (bit_offset + got) as isize, n as isize);
            w |= part.0 << got;
            got += n;
        }
        buf[word_offset] = T::from_u128(w);
        i += 1;
    }
    return (word_count, Error::None);
}

/// Unpack unsigned words into an `Int`.
pub fn internal_int_unpack<T: Pack_Word>(
    a: &mut Int,
    buf: &[T],
    nails: usize,
    order: Order,
) -> Error {
    let type_size = std::mem::size_of::<T>();
    let type_bits = type_size * 8 - nails;
    let err = internal_int_clear(a, false);
    if err != Error::None {
        return err;
    }
    if buf.len() == 0 {
        return Error::None;
    }
    let mask: u128;
    if type_bits >= 128 {
        mask = u128::MAX;
    } else {
        mask = (1u128 << type_bits) - 1;
    }
    if order == Order::LSB_First {
        let mut i = 0usize;
        while i < buf.len() {
            let mut t = Int::new();
            let word = buf[i].to_u128() & mask;
            let err = internal_int_set_from_integer(&mut t, word, false);
            if err != Error::None {
                return err;
            }
            let tcopy = t.clone();
            let err = internal_int_shl(&mut t, &tcopy, (type_bits * i) as isize);
            if err != Error::None {
                return err;
            }
            let acopy = a.clone();
            let err = internal_int_add_signed(a, &acopy, &t);
            if err != Error::None {
                return err;
            }
            i += 1;
        }
    } else {
        let mut i = 0usize;
        while i < buf.len() {
            let mut t = Int::new();
            let word = buf[i].to_u128() & mask;
            let err = internal_int_set_from_integer(&mut t, word, false);
            if err != Error::None {
                return err;
            }
            let acopy = a.clone();
            let err = internal_int_shl(a, &acopy, type_bits as isize);
            if err != Error::None {
                return err;
            }
            let acopy2 = a.clone();
            let err = internal_int_add_signed(a, &acopy2, &t);
            if err != Error::None {
                return err;
            }
            i += 1;
        }
    }
    return internal_clamp(a);
}
