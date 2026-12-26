//! Encoding and decoding of hex-encoded binary, e.g. `0x23` -> `#`.
//! The public free-function shape and names are preserved: lowercase and uppercase encoding, slice/buffer decoding, and the two-digit sequence decoder.
//! `encode`/`encode_upper` return the encoded bytes directly. - `decode_into_buffer` keeps the `&[u8]` source plus `&mut [u8]` destination signature. Safe Rust cannot pass one slice as both immutable source and mutable destination in place, so callers that decode in place must copy the source or use non-overlapping ranges.
#![allow(non_camel_case_types, non_upper_case_globals)]
// Orthodox Rust requires explicit returns; clippy prefers the opposite.
#![allow(
    clippy::needless_return,
    clippy::question_mark,
    clippy::byte_char_slices,
    clippy::manual_range_contains,
    clippy::single_match,
    clippy::manual_unwrap_or_default,
    clippy::manual_unwrap_or,
    clippy::manual_is_multiple_of,
    clippy::io_other_error
)]

use std::io::Write;

/// The result code returned by hex decoding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decode_Error {
    /// No error.
    None,
    /// The source length was odd.
    Invalid_Length,
    /// The source contained a byte that is not a hex digit.
    Invalid_Character,
}

/// The error type of this package.
pub type Error = Decode_Error;

/// Lowercase hexadecimal digit table.
const LOWER: [u8; 16] = [
    b'0', b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9', b'a', b'b', b'c', b'd', b'e', b'f',
];

/// Uppercase hexadecimal digit table.
const UPPER: [u8; 16] = [
    b'0', b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9', b'A', b'B', b'C', b'D', b'E', b'F',
];

/// Decodes one hexadecimal digit to its 0..=15 value, or returns `None`.
fn hex_digit(char: u8) -> Option<u8> {
    if char >= b'0' && char <= b'9' {
        return Some(char - b'0');
    }
    if char >= b'a' && char <= b'f' {
        return Some(char - b'a' + 10);
    }
    if char >= b'A' && char <= b'F' {
        return Some(char - b'A' + 10);
    }
    return None;
}

/// Writes all of `data` to `dst`, returning the first write error.
fn write_full(dst: &mut dyn Write, data: &[u8]) -> std::io::Result<()> {
    let mut written: usize = 0;
    while written < data.len() {
        let result = dst.write(&data[written..]);
        match result {
            Ok(0) => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::WriteZero,
                    "failed to write whole buffer",
                ));
            }
            Ok(n) => {
                written += n;
            }
            Err(e) => {
                if e.kind() == std::io::ErrorKind::Interrupted {
                    continue;
                }
                return Err(e);
            }
        }
    }
    return Ok(());
}

/// Encodes a byte slice into a lowercase hex sequence.
pub fn encode(src: &[u8]) -> Vec<u8> {
    let mut res: Vec<u8> = Vec::with_capacity(src.len() * 2);
    let mut i: usize = 0;
    while i < src.len() {
        let v = src[i];
        res.push(LOWER[(v >> 4) as usize]);
        res.push(LOWER[(v & 0x0f) as usize]);
        i += 1;
    }
    return res;
}

/// Encodes a byte slice into an uppercase hex sequence.
pub fn encode_upper(src: &[u8]) -> Vec<u8> {
    let mut res: Vec<u8> = Vec::with_capacity(src.len() * 2);
    let mut i: usize = 0;
    while i < src.len() {
        let v = src[i];
        res.push(UPPER[(v >> 4) as usize]);
        res.push(UPPER[(v & 0x0f) as usize]);
        i += 1;
    }
    return res;
}

/// Encodes a byte slice as a lowercase hex sequence into a writer.
pub fn encode_into_writer(dst: &mut dyn Write, src: &[u8]) -> std::io::Result<()> {
    return encode_into_writer_table(dst, src, &LOWER);
}

/// Encodes a byte slice as an uppercase hex sequence into a writer.
pub fn encode_upper_into_writer(dst: &mut dyn Write, src: &[u8]) -> std::io::Result<()> {
    return encode_into_writer_table(dst, src, &UPPER);
}

fn encode_into_writer_table(
    dst: &mut dyn Write,
    src: &[u8],
    table: &[u8; 16],
) -> std::io::Result<()> {
    let mut buf = [0u8; 256];
    let mut n: usize = 0;
    let mut i: usize = 0;
    while i < src.len() {
        let v = src[i];
        buf[n] = table[(v >> 4) as usize];
        buf[n + 1] = table[(v & 0x0f) as usize];
        n += 2;
        if n == buf.len() {
            match write_full(dst, &buf[..]) {
                Ok(()) => {}
                Err(e) => return Err(e),
            }
            n = 0;
        }
        i += 1;
    }
    if n > 0 {
        match write_full(dst, &buf[..n]) {
            Ok(()) => {}
            Err(e) => return Err(e),
        }
    }
    return Ok(());
}

/// Decodes a hex sequence into a byte slice.
/// Returns an empty vector and [`Decode_Error::Invalid_Length`] if `src` has odd length, otherwise [`Decode_Error::Invalid_Character`] if `src` holds a byte that is not a hex digit, or [`Decode_Error::None`] on success.
pub fn decode(src: &[u8]) -> (Vec<u8>, Error) {
    if src.len() % 2 == 1 {
        return (Vec::new(), Decode_Error::Invalid_Length);
    }

    let mut dst: Vec<u8> = Vec::with_capacity(src.len() / 2);
    let mut j: usize = 1;
    while j < src.len() {
        let p = src[j - 1];
        let q = src[j];

        let a = match hex_digit(p) {
            Some(v) => v,
            None => return (Vec::new(), Decode_Error::Invalid_Character),
        };
        let b = match hex_digit(q) {
            Some(v) => v,
            None => return (Vec::new(), Decode_Error::Invalid_Character),
        };

        dst.push((a << 4) | b);
        j += 2;
    }

    return (dst, Decode_Error::None);
}

/// Decodes a hex sequence into a caller-provided buffer.
/// Returns `buf[..src.len() / 2]` holding the decoded bytes and `true` on success. Returns an empty slice and `false` if `len(src)` is odd, if `buf` is shorter than `len(src) / 2`, or if `src` holds a byte that is not a hex digit. In the last case `buf` already holds the bytes decoded from the pairs before the bad one.
pub fn decode_into_buffer<'a>(src: &[u8], buf: &'a mut [u8]) -> (&'a [u8], bool) {
    if src.len() % 2 == 1 {
        return (&buf[..0], false);
    }
    let dst_len = src.len() / 2;
    if buf.len() < dst_len {
        return (&buf[..0], false);
    }

    let mut i: usize = 0;
    let mut j: usize = 1;
    while j < src.len() {
        let p = src[j - 1];
        let q = src[j];

        let a = match hex_digit(p) {
            Some(v) => v,
            None => return (&buf[..0], false),
        };
        let b = match hex_digit(q) {
            Some(v) => v,
            None => return (&buf[..0], false),
        };

        buf[i] = (a << 4) | b;
        i += 1;
        j += 2;
    }

    return (&buf[..dst_len], true);
}

/// Decodes two hex digits, optionally prefixed with `0x` or `0X`, to a byte.
/// Returns `(byte, true)` on success and `(0, false)` if `str` is not exactly two hex digits after the optional prefix.
pub fn decode_sequence(str: &str) -> (u8, bool) {
    let bytes = str.as_bytes();
    let mut start: usize = 0;
    if bytes.len() >= 2 && bytes[0] == b'0' && (bytes[1] == b'x' || bytes[1] == b'X') {
        start = 2;
    }
    let rest = &bytes[start..];
    if rest.len() != 2 {
        return (0, false);
    }
    let upper = match hex_digit(rest[0]) {
        Some(v) => v,
        None => return (0, false),
    };
    let lower = match hex_digit(rest[1]) {
        Some(v) => v,
        None => return (0, false),
    };
    return ((upper << 4) | lower, true);
}

#[cfg(test)]
mod hex_test;
