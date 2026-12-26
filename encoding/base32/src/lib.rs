//! Base32 encoding and decoding, as specified in RFC 4648.
//! A secondary parameter supplies a custom 32-byte encoding alphabet and matching 256-entry decoding table; the package provides the standard alphabet ([`ENC_TABLE`] / [`DEC_TABLE`]) and the "Extended Hex" alphabet of RFC 4648 section 7 ([`ENC_HEX_TABLE`] / [`DEC_HEX_TABLE`]).
//! By default `encode` emits padding. With [`Encode_Options::No_Padding`] it omits padding and [`encoded_len`] reports the shorter length. By default `decode` is lenient, accepting padded and unpadded input and not checking trailing padding bits; [`Decode_Options::Strict`] requires canonical input (RFC 4648 section 3.5) and [`Decode_Options::No_Padding`] rejects the padding character.
//! - Rust ownership replaces allocators: `encode` returns `Vec<u8>` directly and allocation failure paths do not exist. `decode` returns `(Vec<u8>, Decode_Error)`.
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
    clippy::io_other_error,
    clippy::len_zero,
    clippy::redundant_closure,
    clippy::needless_range_loop,
    clippy::too_many_arguments,
    clippy::collapsible_if,
    clippy::explicit_auto_deref,
    clippy::manual_div_ceil
)]

use std::io::Write;

/// A decoding failure reported by the Base32 routines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decode_Error {
    /// No error.
    None,
    /// A byte was not part of the decoding alphabet.
    Invalid_Character,
    /// Padding appeared in an invalid position or quantity.
    Invalid_Padding,
    /// Strict decoding found non-zero trailing padding bits.
    Non_Canonical,
    /// The number of non-padding characters cannot form a quantum.
    Malformed_Quantum,
}

///
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decode_Option {
    /// Require canonical input as described in RFC 4648 section 3.5.
    Strict,
    /// Reject the padding character, requiring unpadded input.
    No_Padding,
}

/// The set of Base32 decoding options.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Decode_Options(pub u8);

impl Decode_Options {
    /// The empty option set (lenient, padded input accepted).
    pub const EMPTY: Decode_Options = Decode_Options(0);
    /// Require canonical input (RFC 4648 section 3.5).
    pub const Strict: Decode_Options = Decode_Options(1);
    /// Reject padding characters.
    pub const No_Padding: Decode_Options = Decode_Options(2);

    /// Returns whether `option` is set.
    pub fn contains(self, option: Decode_Option) -> bool {
        match option {
            Decode_Option::Strict => return self.0 & 1 != 0,
            Decode_Option::No_Padding => return self.0 & 2 != 0,
        }
    }

    /// Returns the union of two option sets.
    pub fn union(self, other: Decode_Options) -> Decode_Options {
        return Decode_Options(self.0 | other.0);
    }
}

///
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encode_Option {
    /// Omit the padding character from the output.
    No_Padding,
}

/// The set of Base32 encoding options.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Encode_Options(pub u8);

impl Encode_Options {
    /// The empty option set (emit padding).
    pub const EMPTY: Encode_Options = Encode_Options(0);
    /// Omit padding characters from the output.
    pub const No_Padding: Encode_Options = Encode_Options(1);

    /// Returns whether `option` is set.
    pub fn contains(self, option: Encode_Option) -> bool {
        match option {
            Encode_Option::No_Padding => return self.0 & 1 != 0,
        }
    }

    /// Returns the union of two option sets.
    pub fn union(self, other: Encode_Options) -> Encode_Options {
        return Encode_Options(self.0 | other.0);
    }
}

/// The package error type.
/// Rust allocation is infallible, so this enum carries the buffer-too-small and writer-failure codes plus a wrapped decode error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// No error.
    None,
    /// The destination buffer was shorter than the encoded or decoded length.
    Short_Buffer,
    /// A writer failed while streaming output.
    Unexpected_EOF,
    /// A Base32 decode error.
    Decode(Decode_Error),
}

/// The standard Base32 encoding alphabet (RFC 4648 section 6).
pub const ENC_TABLE: [u8; 32] = *b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/// The Extended Hex Base32 encoding alphabet (RFC 4648 section 7).
pub const ENC_HEX_TABLE: [u8; 32] = *b"0123456789ABCDEFGHIJKLMNOPQRSTUV";

/// The Base32 padding byte.
pub const PADDING: u8 = b'=';

/// The standard Base32 decoding table.
pub const DEC_TABLE: [i8; 256] = [
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, 26, 27, 28, 29, 30, 31, -1, -1, -1, -1, -1, -1, -1, -1, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8,
    9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
];

/// The Extended Hex Base32 decoding table (RFC 4648 section 7).
pub const DEC_HEX_TABLE: [i8; 256] = [
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, -1, -1, -1, -1, -1, -1, -1, 10, 11, 12, 13, 14, 15, 16, 17, 18,
    19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
];

/// Writes all of `data` to `dst`, mapping any writer failure to `Error::Unexpected_EOF`.
fn write_full(dst: &mut dyn Write, data: &[u8]) -> Result<(), Error> {
    let mut written: usize = 0;
    while written < data.len() {
        let result = dst.write(&data[written..]);
        match result {
            Ok(0) => return Err(Error::Unexpected_EOF),
            Ok(n) => written += n,
            Err(e) => {
                if e.kind() == std::io::ErrorKind::Interrupted {
                    continue;
                }
                return Err(Error::Unexpected_EOF);
            }
        }
    }
    return Ok(());
}

/// The length `encode` produces for `data` with `options`.
pub fn encoded_len(data: &[u8], options: Encode_Options) -> usize {
    let length = data.len();
    if length > usize::MAX / 8 * 5 {
        return usize::MAX;
    }

    let quanta = length / 5;
    let rem = length % 5;
    if rem == 0 {
        return quanta * 8;
    }
    if options.contains(Encode_Option::No_Padding) {
        return quanta * 8 + (rem * 8 + 4) / 5;
    }
    return quanta * 8 + 8;
}

fn encode_impl(dst: &mut [u8], data: &[u8], enc_tbl: &[u8; 32], options: Encode_Options) {
    let length = data.len();
    let mut pos: usize = 0;
    let mut i: usize = 0;
    while i < length {
        let mut n = length - i;
        if n > 5 {
            n = 5;
        }
        let mut block: u64 = 0;
        let mut j: usize = 0;
        while j < n {
            block |= (data[i + j] as u64) << (32 - 8 * j);
            j += 1;
        }

        let emit = (n * 8 + 4) / 5;
        let mut write = 8usize;
        if options.contains(Encode_Option::No_Padding) {
            write = emit;
        }
        j = 0;
        while j < write {
            if j < emit {
                let shift = 35 - 5 * j;
                dst[pos + j] = enc_tbl[((block >> shift) & 31) as usize];
            } else {
                dst[pos + j] = PADDING;
            }
            j += 1;
        }

        pos += write;
        i += 5;
    }
}

/// Encodes `data` into a newly allocated byte vector.
/// `enc_tbl` is normally [`ENC_TABLE`] or [`ENC_HEX_TABLE`]; `options` controls padding.
pub fn encode(data: &[u8], enc_tbl: &[u8; 32], options: Encode_Options) -> Vec<u8> {
    let out_length = encoded_len(data, options);
    if out_length == 0 {
        return Vec::new();
    }
    let mut out = vec![0u8; out_length];
    encode_impl(&mut out, data, enc_tbl, options);
    return out;
}

/// Encodes `data` into `dst`, returning the written prefix and an error code.
/// Returns an empty slice and [`Error::Short_Buffer`] if `dst` is too small.
pub fn encode_into_buf<'a>(
    dst: &'a mut [u8],
    data: &[u8],
    enc_tbl: &[u8; 32],
    options: Encode_Options,
) -> (&'a [u8], Error) {
    let out_length = encoded_len(data, options);
    if out_length == 0 {
        return (&dst[..0], Error::None);
    }
    if dst.len() < out_length {
        return (&dst[..0], Error::Short_Buffer);
    }
    encode_impl(&mut dst[..out_length], data, enc_tbl, options);
    return (&dst[..out_length], Error::None);
}

/// Encodes `data` into a writer.
pub fn encode_into(
    dst: &mut dyn Write,
    data: &[u8],
    enc_tbl: &[u8; 32],
    options: Encode_Options,
) -> Result<(), Error> {
    let mut buf = [0u8; 1024];
    let mut offset: usize = 0;
    while offset < data.len() {
        let mut n = data.len() - offset;
        let limit = buf.len() / 8 * 5;
        if n > limit {
            n = limit;
        }
        let encoded = encode_into_buf(&mut buf, &data[offset..offset + n], enc_tbl, options);
        if encoded.1 != Error::None {
            return Err(encoded.1);
        }
        let write_result = write_full(dst, encoded.0);
        match write_result {
            Ok(()) => {}
            Err(e) => return Err(e),
        }
        offset += n;
    }
    return Ok(());
}

struct Decode_Info<'a> {
    out_length: usize,
    trimmed_in: &'a [u8],
}

fn validate_strict_decode(
    data: &[u8],
    dec_tbl: &[i8; 256],
    options: Decode_Options,
) -> Decode_Error {
    if options.0 == 0 {
        return Decode_Error::None;
    }

    let bytes = data;
    let n = bytes.len();
    if n == 0 {
        return Decode_Error::None;
    }

    let mut si = n;
    let mut pad: usize = 0;
    if options.contains(Decode_Option::No_Padding) {
        let mut i: usize = 0;
        while i < n {
            if bytes[i] == PADDING {
                return Decode_Error::Invalid_Padding;
            }
            i += 1;
        }
    } else {
        while si > 0 && bytes[si - 1] == PADDING {
            si -= 1;
            pad += 1;
        }
        let mut i: usize = 0;
        while i < si {
            if bytes[i] == PADDING {
                return Decode_Error::Invalid_Padding;
            }
            i += 1;
        }
    }

    let rem = si % 8;
    if rem == 1 || rem == 3 || rem == 6 {
        return Decode_Error::Malformed_Quantum;
    }

    if !options.contains(Decode_Option::Strict) {
        return Decode_Error::None;
    }

    if !options.contains(Decode_Option::No_Padding) {
        if n % 8 != 0 {
            return Decode_Error::Invalid_Padding;
        }
        if (rem == 0 && pad != 0) || (rem != 0 && pad != 8 - rem) {
            return Decode_Error::Invalid_Padding;
        }
    }

    if rem != 0 {
        let c = dec_tbl[bytes[si - 1] as usize];
        if c < 0 {
            return Decode_Error::Invalid_Character;
        }
        let shift = (rem * 5) % 8;
        let mask: i8 = ((1i16 << shift) - 1) as i8;
        if c & mask != 0 {
            return Decode_Error::Non_Canonical;
        }
    }
    return Decode_Error::None;
}

fn decode_analyze<'a>(
    data: &'a [u8],
    dec_tbl: &[i8; 256],
    options: Decode_Options,
) -> (Decode_Info<'a>, Decode_Error) {
    let err = validate_strict_decode(data, dec_tbl, options);
    if err != Decode_Error::None {
        return (
            Decode_Info {
                out_length: 0,
                trimmed_in: &data[..0],
            },
            err,
        );
    }

    let bytes = data;
    let mut length_in = bytes.len();
    while length_in > 0 && bytes[length_in - 1] == PADDING {
        length_in -= 1;
    }

    let rem_in = length_in % 8;
    if rem_in == 1 || rem_in == 3 || rem_in == 6 {
        return (
            Decode_Info {
                out_length: 0,
                trimmed_in: &data[..0],
            },
            Decode_Error::Malformed_Quantum,
        );
    }

    let info = Decode_Info {
        out_length: length_in / 8 * 5 + rem_in * 5 / 8,
        trimmed_in: &data[..length_in],
    };
    return (info, Decode_Error::None);
}

fn decode_group_error(group: &[u8], dec_tbl: &[i8; 256]) -> Decode_Error {
    let mut i: usize = 0;
    while i < group.len() {
        let b = group[i];
        if b != PADDING && dec_tbl[b as usize] & !0x1f_i8 != 0 {
            return Decode_Error::Invalid_Character;
        }
        i += 1;
    }
    return Decode_Error::Invalid_Padding;
}

fn decode_impl(dst: &mut [u8], data: &[u8], dec_tbl: &[i8; 256]) -> (usize, Decode_Error) {
    let mut pos: usize = 0;
    let mut i: usize = 0;
    while i < data.len() {
        let mut n = data.len() - i;
        if n > 8 {
            n = 8;
        }
        let mut block: u64 = 0;
        let mut j: usize = 0;
        while j < n {
            let d = dec_tbl[data[i + j] as usize];
            if d & !0x1f_i8 != 0 {
                return (0, decode_group_error(&data[i..i + n], dec_tbl));
            }
            block |= (d as u64) << (35 - 5 * j);
            j += 1;
        }

        let m = n * 5 / 8;
        j = 0;
        while j < m {
            dst[pos + j] = (block >> (32 - 8 * j)) as u8;
            j += 1;
        }
        pos += m;
        i += 8;
    }
    return (pos, Decode_Error::None);
}

/// Decodes Base32 text into a newly allocated byte vector.
/// `dec_tbl` is normally [`DEC_TABLE`] or [`DEC_HEX_TABLE`]; `options` selects lenient or strict validation.
pub fn decode(
    data: &[u8],
    dec_tbl: &[i8; 256],
    options: Decode_Options,
) -> (Vec<u8>, Decode_Error) {
    let analyzed = decode_analyze(data, dec_tbl, options);
    let info = analyzed.0;
    if analyzed.1 != Decode_Error::None {
        return (Vec::new(), analyzed.1);
    }
    if info.out_length == 0 {
        return (Vec::new(), Decode_Error::None);
    }

    let mut buf = vec![0u8; info.out_length];
    let result = decode_impl(&mut buf, info.trimmed_in, dec_tbl);
    if result.1 != Decode_Error::None {
        return (Vec::new(), result.1);
    }
    buf.truncate(result.0);
    return (buf, Decode_Error::None);
}

/// Decodes Base32 text into a caller-provided buffer.
/// Returns the decoded prefix and [`Error::None`] on success, or an empty slice and an error code.
pub fn decode_into_buf<'a>(
    dst: &'a mut [u8],
    data: &[u8],
    dec_tbl: &[i8; 256],
    options: Decode_Options,
) -> (&'a [u8], Error) {
    let analyzed = decode_analyze(data, dec_tbl, options);
    let info = analyzed.0;
    if analyzed.1 != Decode_Error::None {
        return (&dst[..0], Error::Decode(analyzed.1));
    }
    if info.out_length == 0 {
        return (&dst[..0], Error::None);
    }
    if dst.len() < info.out_length {
        return (&dst[..0], Error::Short_Buffer);
    }
    let result = decode_impl(dst, info.trimmed_in, dec_tbl);
    if result.1 != Decode_Error::None {
        return (&dst[..0], Error::Decode(result.1));
    }
    return (&dst[..result.0], Error::None);
}

/// Decodes Base32 text and streams the decoded bytes to a writer.
pub fn decode_into(
    dst: &mut dyn Write,
    data: &[u8],
    dec_tbl: &[i8; 256],
    options: Decode_Options,
) -> Result<(), Error> {
    let analyzed = decode_analyze(data, dec_tbl, options);
    let info = analyzed.0;
    if analyzed.1 != Decode_Error::None {
        return Err(Error::Decode(analyzed.1));
    }

    let mut buf = [0u8; 1024];
    let bytes = info.trimmed_in;
    let mut offset: usize = 0;
    while offset < bytes.len() {
        let mut n = bytes.len() - offset;
        let limit = buf.len() / 5 * 8;
        if n > limit {
            n = limit;
        }
        let result = decode_impl(&mut buf, &bytes[offset..offset + n], dec_tbl);
        if result.1 != Decode_Error::None {
            return Err(Error::Decode(result.1));
        }
        let write_result = write_full(dst, &buf[..result.0]);
        match write_result {
            Ok(()) => {}
            Err(e) => return Err(e),
        }
        offset += n;
    }
    return Ok(());
}

/// Returns the decoded length for `data` with the same table and options as `decode`.
/// Not every character is checked, so this can succeed where `decode` fails.
pub fn decoded_len(
    data: &[u8],
    dec_tbl: &[i8; 256],
    options: Decode_Options,
) -> (usize, Decode_Error) {
    let analyzed = decode_analyze(data, dec_tbl, options);
    if analyzed.1 != Decode_Error::None {
        return (0, analyzed.1);
    }
    return (analyzed.0.out_length, Decode_Error::None);
}

#[cfg(test)]
mod base32_test;
