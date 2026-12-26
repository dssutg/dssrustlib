//! Encodes and decodes PEM formatted data.
//! `decode` accepts the strict format of RFC 7468 (Figure 3): the base64 text is split into lines of exactly 64 characters, except the last, which may be shorter. Padding may only end the last line, and trailing bits must be zero. Inside a block, blank lines, whitespace other than line endings, and RFC 1421 headers are rejected. Labels must follow the RFC 7468 grammar, and the END label must match the BEGIN label. Lines may end in CRLF, CR or LF, and the newline after the END line is optional. Text before a block is skipped.
//! The Base64 encoder/decoder needed internally is inlined privately so this crate has no dependency on the workspace's `base64` crate.
//! It overwrites and clears the payload rather than freeing it; Rust ownership drops the storage normally.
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
    clippy::needless_late_init,
    clippy::assertions_on_constants
)]

/// A block of PEM-encoded data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    /// The block label from the BEGIN/END boundary lines.
    pub label: String,
    /// The decoded payload bytes.
    pub data: Vec<u8>,
}

/// The error code returned by PEM decoding and encoding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decode_Error {
    /// No error.
    None,
    /// Invalid boundary line.
    Bad_Boundary,
    /// Invalid label in a BEGIN/END boundary line.
    Bad_Label,
    /// Invalid Base64 data.
    Bad_Data,
    /// The label in the END boundary line does not match the BEGIN label.
    Label_Mismatch,
    /// End of data without an END boundary.
    Missing_End_Boundary,
}

/// The package error type.
pub type Error = Decode_Error;

/// The PEM label for X.509 certificates (RFC 5280).
pub const LABEL_CERTIFICATE: &str = "CERTIFICATE";
/// The PEM label for X.509 CRLs (RFC 5280).
pub const LABEL_X509_CRL: &str = "X509 CRL";
/// The PEM label for certificate requests (RFC 2986).
pub const LABEL_CERTIFICATE_REQUEST: &str = "CERTIFICATE REQUEST";
/// The PEM label for PKCS#7 data (RFC 2315).
pub const LABEL_PKCS7: &str = "PKCS7";
/// The PEM label for CMS data (RFC 5652).
pub const LABEL_CMS: &str = "CMS";
/// The PEM label for PKCS#8 private keys (RFC 5208 / RFC 5958).
pub const LABEL_PRIVATE_KEY: &str = "PRIVATE KEY";
/// The PEM label for encrypted PKCS#8 private keys (RFC 5958).
pub const LABEL_ENCRYPTED_PRIVATE_KEY: &str = "ENCRYPTED PRIVATE KEY";
/// The PEM label for attribute certificates (RFC 5755).
pub const LABEL_ATTRIBUTE_CERTIFICATE: &str = "ATTRIBUTE CERTIFICATE";
/// The PEM label for public keys (RFC 5280).
pub const LABEL_PUBLIC_KEY: &str = "PUBLIC KEY";

const BASE64_FULL_LINE_LENGTH: usize = 64;
const BASE64_FULL_LINE_BYTES: usize = (BASE64_FULL_LINE_LENGTH / 4) * 3;
const PREFIX_BEGIN: &str = "-----BEGIN ";
const PREFIX_END: &str = "-----END ";
const SUFFIX: &str = "-----";
const LF: &str = "\n";
const PREEB_OVERHEAD: usize = 11 + 5 + 1;
const POSTEB_OVERHEAD: usize = 9 + 5;

const B64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn b64_value(c: u8) -> i8 {
    if c >= b'A' && c <= b'Z' {
        return (c - b'A') as i8;
    }
    if c >= b'a' && c <= b'z' {
        return (c - b'a' + 26) as i8;
    }
    if c >= b'0' && c <= b'9' {
        return (c - b'0' + 52) as i8;
    }
    if c == b'+' {
        return 62;
    }
    if c == b'/' {
        return 63;
    }
    return -1;
}

/// Decodes one strict-padded Base64 line into `dst`, returning `(count, ok)`.
/// The caller has already enforced that `src` is non-empty and a multiple of four bytes. This is the strict decoder the PEM format requires: exact padding and zero trailing bits (RFC 7468).
fn base64_decode_strict_line(dst: &mut [u8], src: &[u8]) -> (usize, bool) {
    if src.len() == 0 || src.len() % 4 != 0 {
        return (0, false);
    }

    let mut pad: usize = 0;
    if src[src.len() - 1] == b'=' {
        if src.len() >= 2 && src[src.len() - 2] == b'=' {
            pad = 2;
        } else {
            pad = 1;
        }
    }
    let si = src.len() - pad;

    let rem = si % 4;
    if rem == 1 {
        return (0, false);
    }
    if (rem == 0 && pad != 0) || (rem == 2 && pad != 2) || (rem == 3 && pad != 1) {
        return (0, false);
    }

    let mut i: usize = 0;
    while i < si {
        if src[i] == b'=' {
            return (0, false);
        }
        if b64_value(src[i]) < 0 {
            return (0, false);
        }
        i += 1;
    }

    if rem == 2 {
        let c = b64_value(src[si - 1]);
        if (c & 0x0f) != 0 {
            return (0, false);
        }
    } else if rem == 3 {
        let c = b64_value(src[si - 1]);
        if (c & 0x03) != 0 {
            return (0, false);
        }
    }

    let out_len = si / 4 * 3
        + if rem == 2 {
            1
        } else if rem == 3 {
            2
        } else {
            0
        };
    if dst.len() < out_len {
        return (0, false);
    }

    let mut pos: usize = 0;
    i = 0;
    while i + 4 <= si {
        let c0 = b64_value(src[i]) as i32;
        let c1 = b64_value(src[i + 1]) as i32;
        let c2 = b64_value(src[i + 2]) as i32;
        let c3 = b64_value(src[i + 3]) as i32;
        dst[pos] = (((c0 << 2) | (c1 >> 4)) & 0xff) as u8;
        dst[pos + 1] = (((c1 << 4) | (c2 >> 2)) & 0xff) as u8;
        dst[pos + 2] = (((c2 << 6) | c3) & 0xff) as u8;
        pos += 3;
        i += 4;
    }
    if rem == 2 {
        let c0 = b64_value(src[i]) as i32;
        let c1 = b64_value(src[i + 1]) as i32;
        dst[pos] = (((c0 << 2) | (c1 >> 4)) & 0xff) as u8;
        pos += 1;
    } else if rem == 3 {
        let c0 = b64_value(src[i]) as i32;
        let c1 = b64_value(src[i + 1]) as i32;
        let c2 = b64_value(src[i + 2]) as i32;
        dst[pos] = (((c0 << 2) | (c1 >> 4)) & 0xff) as u8;
        dst[pos + 1] = (((c1 << 4) | (c2 >> 2)) & 0xff) as u8;
        pos += 2;
    }
    return (pos, true);
}

/// Encodes `src` as standard padded Base64 into `dst`, returning the count.
fn base64_encode_into(dst: &mut [u8], src: &[u8]) -> usize {
    let mut pos: usize = 0;
    let mut i: usize = 0;
    while i < src.len() {
        let c0: i32 = src[i] as i32;
        let mut c1: i32 = -1;
        let mut c2: i32 = -1;
        if i + 1 < src.len() {
            c1 = src[i + 1] as i32;
        }
        if i + 2 < src.len() {
            c2 = src[i + 2] as i32;
        }
        let block = (c0 << 16) | (c1.max(0) << 8) | c2.max(0);
        dst[pos] = B64_TABLE[((block >> 18) & 63) as usize];
        dst[pos + 1] = B64_TABLE[((block >> 12) & 63) as usize];
        if c1 == -1 {
            dst[pos + 2] = b'=';
            dst[pos + 3] = b'=';
        } else if c2 == -1 {
            dst[pos + 2] = B64_TABLE[((block >> 6) & 63) as usize];
            dst[pos + 3] = b'=';
        } else {
            dst[pos + 2] = B64_TABLE[((block >> 6) & 63) as usize];
            dst[pos + 3] = B64_TABLE[(block & 63) as usize];
        }
        pos += 4;
        i += 3;
    }
    return pos;
}

/// Splits the next line from `data`, honoring LF, CRLF and bare CR endings.
fn get_line(data: &[u8]) -> (&[u8], &[u8]) {
    let mut i: usize = 0;
    while i < data.len() {
        let b = data[i];
        if b == b'\n' {
            return (&data[..i], &data[i + 1..]);
        }
        if b == b'\r' {
            if i + 1 < data.len() && data[i + 1] == b'\n' {
                return (&data[..i], &data[i + 2..]);
            }
            return (&data[..i], &data[i + 1..]);
        }
        i += 1;
    }
    return (data, &data[data.len()..]);
}

/// Checks the RFC 7468 label grammar (empty is valid).
fn valid_label(label: &[u8]) -> bool {
    let mut i: usize = 0;
    while i < label.len() {
        let b = label[i];
        if b == b'-' || b == b' ' {
            if i == 0 || i == label.len() - 1 || label[i - 1] == b'-' || label[i - 1] == b' ' {
                return false;
            }
        } else if b < 0x21 || b > 0x7e {
            return false;
        }
        i += 1;
    }
    return true;
}

/// Parses a BEGIN or END boundary line, returning `(label, found, error)`.
fn parse_eb(line: &[u8], is_pre: bool) -> (String, bool, Decode_Error) {
    let prefix: &[u8] = if is_pre {
        PREFIX_BEGIN.as_bytes()
    } else {
        PREFIX_END.as_bytes()
    };
    if line.len() < prefix.len() || &line[..prefix.len()] != prefix {
        return (String::new(), false, Decode_Error::None);
    }
    let mut rest = &line[prefix.len()..];

    if rest.len() < SUFFIX.len() || &rest[rest.len() - SUFFIX.len()..] != SUFFIX.as_bytes() {
        return (String::new(), false, Decode_Error::Bad_Boundary);
    }
    rest = &rest[..rest.len() - SUFFIX.len()];

    if !valid_label(rest) {
        return (String::new(), false, Decode_Error::Bad_Label);
    }

    // valid_label guarantees printable ASCII, so building the String one byte at a time is lossless and safe.
    let mut label = String::with_capacity(rest.len());
    let mut i: usize = 0;
    while i < rest.len() {
        label.push(rest[i] as char);
        i += 1;
    }
    return (label, true, Decode_Error::None);
}

/// Decodes the first encountered PEM block.
/// Returns the resulting block, the remaining data, and an error code. Lines before the block that start with `"-----BEGIN "` but are not a valid boundary are skipped; if no valid block follows, the error from the first such line is returned. No PEM blocks at all is not an error: `#` `(None, &[], Decode_Error::None)` is returned. On any error the block is `None` and the remaining slice is empty.
pub fn decode(data: &[u8]) -> (Option<Block>, &[u8], Decode_Error) {
    let mut rest = data;
    let mut label = String::new();
    let mut found = false; // Label is allowed to be empty.
    let mut err = Decode_Error::None;

    // Search for the first `preeb`.
    while rest.len() > 0 {
        let pair = get_line(rest);
        let line = pair.0;
        rest = pair.1;

        let parsed = parse_eb(line, true);
        if parsed.1 {
            label = parsed.0;
            found = true;
            break;
        }
        if err == Decode_Error::None {
            err = parsed.2;
        }
    }
    if !found {
        return (None, &data[..0], err);
    }

    // RFC 1421: Parse header block. RFC 7468 (lax): Skip whitespace.

    // Parse the `strictbase64text`.
    let mut body = rest;
    let mut out_len: usize = 0;
    let post_line: &[u8];
    loop {
        if rest.len() == 0 {
            return (None, &data[..0], Decode_Error::Missing_End_Boundary);
        }
        let body_end = body.len() - rest.len();
        let pair = get_line(rest);
        let line = pair.0;
        rest = pair.1;
        let l = line.len();
        if l == 0 {
            return (None, &data[..0], Decode_Error::Bad_Data);
        }
        if line[0] == b'-' {
            // Looks like we hit the `posteb`.
            body = &body[..body_end];
            post_line = line;
            break;
        }
        if l > BASE64_FULL_LINE_LENGTH || l & 3 != 0 {
            // Padding is mandatory, so line length is always a multiple of 4.
            return (None, &data[..0], Decode_Error::Bad_Data);
        }

        let mut padding: usize = 0;
        if line[l - 1] == b'=' {
            if line[l - 2] == b'=' {
                padding = 2;
            } else {
                padding = 1;
            }
        }
        out_len += l / 4 * 3 - padding;

        // A line shorter than a full line, or ending in padding, must be the final body line. Grab what should be the `posteb` and break.
        if l < BASE64_FULL_LINE_LENGTH || padding > 0 {
            body = &body[..body.len() - rest.len()];
            let p2 = get_line(rest);
            post_line = p2.0;
            rest = p2.1;
            break;
        }
    }

    // Validate the `posteb`.
    let parsed_post = parse_eb(post_line, false);
    let post_label = parsed_post.0;
    let post_found = parsed_post.1;
    err = parsed_post.2;
    if err == Decode_Error::None {
        if !post_found {
            err = Decode_Error::Missing_End_Boundary;
        } else if label != post_label {
            err = Decode_Error::Label_Mismatch;
        }
    }
    if err != Decode_Error::None {
        return (None, &data[..0], err);
    }

    let mut decoded: Vec<u8> = vec![0u8; out_len];
    let mut dst_pos: usize = 0;
    let mut body_rest = body;
    while body_rest.len() > 0 {
        let pair = get_line(body_rest);
        let line = pair.0;
        body_rest = pair.1;
        let result = base64_decode_strict_line(&mut decoded[dst_pos..], line);
        if !result.1 {
            return (None, &data[..0], Decode_Error::Bad_Data);
        }
        dst_pos += result.0;
    }

    let blk = Block {
        label,
        data: decoded,
    };
    return (Some(blk), rest, Decode_Error::None);
}

/// Encodes a label and payload into PEM format, returning the bytes on success and `Error::Bad_Label` if the label does not follow the RFC 7468 grammar.
/// With `newline` set, the output ends with a newline after the END line, as the strict format requires.
pub fn encode(label: &str, data: &[u8], newline: bool) -> Result<Vec<u8>, Error> {
    return encode_bytes(label.as_bytes(), data, newline);
}

/// Encodes raw label bytes and a payload into PEM format.
/// `encode` delegates here for `&str` labels.
pub fn encode_bytes(label: &[u8], data: &[u8], newline: bool) -> Result<Vec<u8>, Error> {
    let full_lines = data.len() / BASE64_FULL_LINE_BYTES;
    let tail = data.len() % BASE64_FULL_LINE_BYTES;
    let full_line_stride = BASE64_FULL_LINE_LENGTH + LF.len();
    let full_body = match full_lines.checked_mul(full_line_stride) {
        Some(v) => v,
        None => return Err(Decode_Error::Bad_Label),
    };
    let mut body_len = full_body;
    if tail > 0 {
        let tail_len = match tail.checked_add(2) {
            Some(v) => v / 3 * 4 + LF.len(),
            None => return Err(Decode_Error::Bad_Label),
        };
        body_len = match body_len.checked_add(tail_len) {
            Some(v) => v,
            None => return Err(Decode_Error::Bad_Label),
        };
    }
    let overhead = PREEB_OVERHEAD + POSTEB_OVERHEAD + LF.len();
    let remaining = match usize::MAX.checked_sub(overhead) {
        Some(v) => v,
        None => return Err(Decode_Error::Bad_Label),
    };
    let remaining = match remaining.checked_sub(body_len) {
        Some(v) => v,
        None => return Err(Decode_Error::Bad_Label),
    };
    if label.len() > remaining / 2 {
        return Err(Decode_Error::Bad_Label);
    }
    let label_twice = match label.len().checked_mul(2) {
        Some(v) => v,
        None => return Err(Decode_Error::Bad_Label),
    };
    let mut out_len = match PREEB_OVERHEAD.checked_add(POSTEB_OVERHEAD) {
        Some(v) => v,
        None => return Err(Decode_Error::Bad_Label),
    };
    out_len = match out_len.checked_add(label_twice) {
        Some(v) => v,
        None => return Err(Decode_Error::Bad_Label),
    };
    out_len = match out_len.checked_add(body_len) {
        Some(v) => v,
        None => return Err(Decode_Error::Bad_Label),
    };
    if newline {
        out_len = match out_len.checked_add(LF.len()) {
            Some(v) => v,
            None => return Err(Decode_Error::Bad_Label),
        };
    }

    if !valid_label(label) {
        return Err(Decode_Error::Bad_Label);
    }

    let mut res: Vec<u8> = Vec::with_capacity(out_len);

    // Write `preeb`.
    res.extend_from_slice(PREFIX_BEGIN.as_bytes());
    res.extend_from_slice(label);
    res.extend_from_slice(SUFFIX.as_bytes());
    res.extend_from_slice(LF.as_bytes());

    // RFC 1421: Write header block.

    // Write `base64text`.
    let mut d = data;
    while d.len() > 0 {
        let mut chunk_len = d.len();
        if chunk_len > BASE64_FULL_LINE_BYTES {
            chunk_len = BASE64_FULL_LINE_BYTES;
        }
        let mut line = [0u8; BASE64_FULL_LINE_LENGTH];
        let n = base64_encode_into(&mut line, &d[..chunk_len]);
        res.extend_from_slice(&line[..n]);
        res.extend_from_slice(LF.as_bytes());
        d = &d[chunk_len..];
    }

    // Write `posteb`.
    res.extend_from_slice(PREFIX_END.as_bytes());
    res.extend_from_slice(label);
    res.extend_from_slice(SUFFIX.as_bytes());
    if newline {
        res.extend_from_slice(LF.as_bytes());
    }
    assert!(
        res.len() == out_len,
        "encoded PEM length mismatch: {} vs {}",
        res.len(),
        out_len
    );

    return Ok(res);
}

/// Returns a slice to the block's decoded payload.
pub fn block_bytes(blk: &Block) -> &[u8] {
    return &blk.data[..];
}

/// Clears a block returned from `decode` and overwrites its payload.
/// Rust ownership drops the storage normally; this helper keeps the name and zeroes the payload before clearing it.
pub fn block_delete(blk: Option<&mut Block>) {
    match blk {
        Some(b) => {
            let mut i: usize = 0;
            while i < b.data.len() {
                b.data[i] = 0;
                i += 1;
            }
            b.data.clear();
            b.label.clear();
        }
        None => {}
    }
    return;
}

#[cfg(test)]
mod pem_test;
