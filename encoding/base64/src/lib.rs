//! Base64 encoding and decoding.
//! A secondary parameter supplies a custom 64-byte encoding alphabet and matching 256-entry decoding table; the package provides the standard alphabet ([`ENC_TABLE`] / [`DEC_TABLE`]) and the Base64url alphabet ([`ENC_URL_TABLE`] / [`DEC_URL_TABLE`]).
//! By default `encode` emits padding. With [`Encode_Options::No_Padding`] it omits padding and [`encoded_len`] reports the shorter length. By default `decode` is lenient: it accepts padded and unpadded input, ignores excess trailing padding, and does not check trailing padding bits. [`Decode_Options::Strict`] requests canonical decoding per RFC 4648 section 3.5; [`Decode_Options::No_Padding`] rejects padding; [`Decode_Options::Optional_Padding`] accepts either padded or unpadded input when combined with `Strict`.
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
    clippy::manual_div_ceil,
    clippy::needless_late_init
)]

use std::io::Write;

/// A decoding failure reported by the Base64 routines.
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
    /// Accept unpadded input as well as padded input; padding that is present must still be exact under `Strict`. `No_Padding` takes precedence.
    Optional_Padding,
}

/// The set of Base64 decoding options.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Decode_Options(pub u8);

impl Decode_Options {
    /// The empty option set (lenient decoding).
    pub const EMPTY: Decode_Options = Decode_Options(0);
    /// Require canonical input (RFC 4648 section 3.5).
    pub const Strict: Decode_Options = Decode_Options(1);
    /// Reject the padding character.
    pub const No_Padding: Decode_Options = Decode_Options(2);
    /// Accept either padded or unpadded input.
    pub const Optional_Padding: Decode_Options = Decode_Options(4);

    /// Returns whether `option` is set.
    pub fn contains(self, option: Decode_Option) -> bool {
        match option {
            Decode_Option::Strict => return self.0 & 1 != 0,
            Decode_Option::No_Padding => return self.0 & 2 != 0,
            Decode_Option::Optional_Padding => return self.0 & 4 != 0,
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

/// The set of Base64 encoding options.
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
    /// A Base64 decode error.
    Decode(Decode_Error),
}

/// The standard Base64 encoding alphabet (RFC 4648 section 4).
pub const ENC_TABLE: [u8; 64] =
    *b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// The Base64url encoding alphabet (RFC 4648 section 5).
pub const ENC_URL_TABLE: [u8; 64] =
    *b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// The Base64 padding byte.
pub const PADDING: u8 = b'=';

/// The standard Base64 decoding table.
pub const DEC_TABLE: [i8; 256] = [
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 62, -1, -1, -1, 63,
    52, 53, 54, 55, 56, 57, 58, 59, 60, 61, -1, -1, -1, -1, -1, -1, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8,
    9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, -1, -1, -1, -1, -1, -1, 26,
    27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50,
    51, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
];

/// The Base64url decoding table.
pub const DEC_URL_TABLE: [i8; 256] = [
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 62, -1, -1,
    52, 53, 54, 55, 56, 57, 58, 59, 60, 61, -1, -1, -1, -1, -1, -1, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8,
    9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, -1, -1, -1, -1, 63, -1, 26,
    27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50,
    51, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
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
    if length > usize::MAX / 4 * 3 {
        return usize::MAX;
    }

    let mut n = length / 3 * 4;
    match length % 3 {
        1 => {
            if options.contains(Encode_Option::No_Padding) {
                n += 2;
            } else {
                n += 4;
            }
        }
        2 => {
            if options.contains(Encode_Option::No_Padding) {
                n += 3;
            } else {
                n += 4;
            }
        }
        _ => {}
    }
    return n;
}

fn encode_impl(dst: &mut [u8], data: &[u8], enc_tbl: &[u8; 64], options: Encode_Options) {
    let length = data.len();
    let mut pos: usize = 0;
    let mut i: usize = 0;
    while i < length {
        // c0, c1, c2 are the group's input bytes; -1 marks a missing byte, which is how a partial (final) group is identified.
        let c0: i32 = data[i] as i32;
        let mut c1: i32 = -1;
        let mut c2: i32 = -1;

        if i + 1 < length {
            c1 = data[i + 1] as i32;
        }
        if i + 2 < length {
            c2 = data[i + 2] as i32;
        }

        // Pack the group into a 24-bit value, most significant input byte first; missing bytes contribute zero bits, as RFC 4648 section 4 requires.
        let block = (c0 << 16) | (c1.max(0) << 8) | c2.max(0);

        // Characters the final block carries once padding is dropped.
        let mut emit = 4usize;
        if c1 == -1 {
            emit = 2;
        } else if c2 == -1 {
            emit = 3;
        }

        // Padded output still writes a full four-character block.
        let mut write = emit;
        if !options.contains(Encode_Option::No_Padding) {
            write = 4;
        }

        dst[pos] = enc_tbl[((block >> 18) & 63) as usize];
        dst[pos + 1] = enc_tbl[((block >> 12) & 63) as usize];
        if write > 2 {
            if c1 == -1 {
                dst[pos + 2] = PADDING;
            } else {
                dst[pos + 2] = enc_tbl[((block >> 6) & 63) as usize];
            }
            if write > 3 {
                if c2 == -1 {
                    dst[pos + 3] = PADDING;
                } else {
                    dst[pos + 3] = enc_tbl[(block & 63) as usize];
                }
            }
        }
        pos += write;
        i += 3;
    }
}

/// Encodes `data` into a newly allocated byte vector.
/// `enc_tbl` is normally [`ENC_TABLE`] or [`ENC_URL_TABLE`]; `options` controls padding.
pub fn encode(data: &[u8], enc_tbl: &[u8; 64], options: Encode_Options) -> Vec<u8> {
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
    enc_tbl: &[u8; 64],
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
    enc_tbl: &[u8; 64],
    options: Encode_Options,
) -> Result<(), Error> {
    let mut buf = [0u8; 1024];
    let mut offset: usize = 0;
    while offset < data.len() {
        let mut n = data.len() - offset;
        let limit = buf.len() / 4 * 3;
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

    let n = data.len();
    if n == 0 {
        return Decode_Error::None;
    }

    let mut si = n;
    let mut pad: usize = 0;
    if options.contains(Decode_Option::No_Padding) {
        let mut i: usize = 0;
        while i < n {
            if data[i] == PADDING {
                return Decode_Error::Invalid_Padding;
            }
            i += 1;
        }
    } else {
        while si > 0 && data[si - 1] == PADDING {
            si -= 1;
            pad += 1;
        }
        let mut j: usize = 0;
        while j < si {
            if data[j] == PADDING {
                // Interior padding, e.g. QQ=Q.
                return Decode_Error::Invalid_Padding;
            }
            j += 1;
        }
    }

    // `si` is the amount of meaningful data, excluding trailing padding.
    let rem = si % 4;
    if rem == 1 {
        // "QUJDQ" or "QUJDQ===" is unsalvageable.
        return Decode_Error::Malformed_Quantum;
    }

    if options.contains(Decode_Option::Strict) {
        let optional_pad = options.contains(Decode_Option::Optional_Padding) && pad == 0;
        if !options.contains(Decode_Option::No_Padding) && !optional_pad {
            if n % 4 != 0 {
                return Decode_Error::Invalid_Padding;
            }
            if rem == 0 {
                if pad != 0 {
                    return Decode_Error::Invalid_Padding;
                }
            } else if rem == 2 {
                if pad != 2 {
                    return Decode_Error::Invalid_Padding;
                }
            } else if rem == 3 {
                if pad != 1 {
                    return Decode_Error::Invalid_Padding;
                }
            }
        }

        if rem == 2 {
            let c = dec_tbl[data[si - 1] as usize];
            if c < 0 {
                return Decode_Error::Invalid_Character;
            }
            if (c & 0x0f) != 0 {
                return Decode_Error::Non_Canonical;
            }
        } else if rem == 3 {
            let c = dec_tbl[data[si - 1] as usize];
            if c < 0 {
                return Decode_Error::Invalid_Character;
            }
            if (c & 0x03) != 0 {
                return Decode_Error::Non_Canonical;
            }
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

    // Calculate trimmed input length based on stripped trailing padding.
    let mut length_in = data.len();
    while length_in > 0 && data[length_in - 1] == PADDING {
        length_in -= 1;
    }

    let quanta = length_in >> 2;
    let rem_in = length_in & 3;
    let rem_out: usize;
    match rem_in {
        0 => rem_out = 0,
        1 => {
            return (
                Decode_Info {
                    out_length: 0,
                    trimmed_in: &data[..0],
                },
                Decode_Error::Malformed_Quantum,
            );
        }
        2 => rem_out = 1,
        _ => rem_out = 2,
    }

    let info = Decode_Info {
        out_length: quanta * 3 + rem_out,
        trimmed_in: &data[..length_in],
    };
    return (info, Decode_Error::None);
}

fn decode_impl(dst: &mut [u8], data: &[u8], dec_tbl: &[i8; 256]) -> (usize, Decode_Error) {
    let mut dst_cursor: usize = 0;
    let mut i: usize = 0;

    // Note: decode_analyze handles removing padding.
    while i + 4 <= data.len() {
        let d0 = dec_tbl[data[i] as usize];
        let d1 = dec_tbl[data[i + 1] as usize];
        let d2 = dec_tbl[data[i + 2] as usize];
        let d3 = dec_tbl[data[i + 3] as usize];

        if (d0 | d1 | d2 | d3) & !0x3f_i8 != 0 {
            // To be consistent with validate_strict_decode, return Invalid_Padding if invalid padding characters appear in an otherwise valid element.
            if (data[i] == PADDING || d0 & !0x3f_i8 == 0)
                && (data[i + 1] == PADDING || d1 & !0x3f_i8 == 0)
                && (data[i + 2] == PADDING || d2 & !0x3f_i8 == 0)
                && (data[i + 3] == PADDING || d3 & !0x3f_i8 == 0)
            {
                return (0, Decode_Error::Invalid_Padding);
            }
            return (0, Decode_Error::Invalid_Character);
        }

        let c0 = d0 as i32;
        let c1 = d1 as i32;
        let c2 = d2 as i32;
        let c3 = d3 as i32;

        let b0 = (c0 << 2) | (c1 >> 4);
        let b1 = (c1 << 4) | (c2 >> 2);
        let b2 = (c2 << 6) | c3;

        dst[dst_cursor] = b0 as u8;
        dst[dst_cursor + 1] = b1 as u8;
        dst[dst_cursor + 2] = b2 as u8;
        dst_cursor += 3;
        i += 4;
    }

    let rest_in = data.len() - i;
    if rest_in > 0 {
        let d0 = dec_tbl[data[i] as usize];
        let d1 = dec_tbl[data[i + 1] as usize];
        let d2: i8 = if rest_in >= 3 {
            dec_tbl[data[i + 2] as usize]
        } else {
            0
        };

        if (d0 | d1 | d2) & !0x3f_i8 != 0 {
            let ok2 = rest_in < 3 || data[i + 2] == PADDING || d2 & !0x3f_i8 == 0;
            if (data[i] == PADDING || d0 & !0x3f_i8 == 0)
                && (data[i + 1] == PADDING || d1 & !0x3f_i8 == 0)
                && ok2
            {
                return (0, Decode_Error::Invalid_Padding);
            }
            return (0, Decode_Error::Invalid_Character);
        }

        let c0 = d0 as i32;
        let c1 = d1 as i32;
        let c2 = d2 as i32;

        let b0 = (c0 << 2) | (c1 >> 4);
        let b1 = (c1 << 4) | (c2 >> 2);

        if rest_in == 2 {
            dst[dst_cursor] = b0 as u8;
            dst_cursor += 1;
        } else if rest_in == 3 {
            dst[dst_cursor] = b0 as u8;
            dst[dst_cursor + 1] = b1 as u8;
            dst_cursor += 2;
        }
    }

    return (dst_cursor, Decode_Error::None);
}

/// Decodes Base64 text into a newly allocated byte vector.
/// `dec_tbl` is normally [`DEC_TABLE`] or [`DEC_URL_TABLE`]; `options` selects lenient or strict validation.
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

/// Decodes Base64 text into a caller-provided buffer.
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

/// Decodes Base64 text and streams the decoded bytes to a writer.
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
        let limit = buf.len() / 3 * 4;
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
/// Not every character is checked, so this can succeed where `decode` fails: `"!!!!"` gives 3.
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
mod base64_test;
