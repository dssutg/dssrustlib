//!

/// Error from base64 decoding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Base64_Error {
    Invalid,
}

const STANDARD_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const URL_ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn encode_with_alphabet(bytes: &[u8], alphabet: &[u8; 64], pad: bool) -> String {
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len().div_ceil(3) * 4);
    let mut i: usize = 0;
    while i + 3 <= bytes.len() {
        let b0 = bytes[i];
        let b1 = bytes[i + 1];
        let b2 = bytes[i + 2];
        out.push(alphabet[(b0 >> 2) as usize]);
        out.push(alphabet[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize]);
        out.push(alphabet[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize]);
        out.push(alphabet[(b2 & 0x3f) as usize]);
        i += 3;
    }
    let rem = bytes.len() - i;
    if rem == 1 {
        let b0 = bytes[i];
        out.push(alphabet[(b0 >> 2) as usize]);
        out.push(alphabet[((b0 & 0x03) << 4) as usize]);
        if pad {
            out.push(b'=');
            out.push(b'=');
        }
    } else if rem == 2 {
        let b0 = bytes[i];
        let b1 = bytes[i + 1];
        out.push(alphabet[(b0 >> 2) as usize]);
        out.push(alphabet[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize]);
        out.push(alphabet[((b1 & 0x0f) << 2) as usize]);
        if pad {
            out.push(b'=');
        }
    }
    match String::from_utf8(out) {
        Ok(text) => return text,
        Err(_) => return String::new(),
    }
}

///
pub(crate) fn base64_encode(bytes: &[u8]) -> String {
    return encode_with_alphabet(bytes, STANDARD_ALPHABET, true);
}

/// Encodes bytes as base64url without padding (used by `to_json`).
pub(crate) fn base64url_encode_no_pad(bytes: &[u8]) -> String {
    return encode_with_alphabet(bytes, URL_ALPHABET, false);
}

fn decode_value(ch: u8) -> Option<u8> {
    if ch >= b'A' && ch <= b'Z' {
        return Some(ch - b'A');
    }
    if ch >= b'a' && ch <= b'z' {
        return Some(ch - b'a' + 26);
    }
    if ch >= b'0' && ch <= b'9' {
        return Some(ch - b'0' + 52);
    }
    if ch == b'+' {
        return Some(62);
    }
    if ch == b'/' {
        return Some(63);
    }
    return None;
}

/// Decodes standard base64, accepting optional padding.
pub(crate) fn base64_decode(text: &str) -> Result<Vec<u8>, Base64_Error> {
    let bytes = text.as_bytes();
    if bytes.len() % 4 == 1 {
        return Err(Base64_Error::Invalid);
    }
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len() / 4 * 3 + 2);
    let mut vals: [u8; 4] = [0; 4];
    let mut count: usize = 0;
    let mut i: usize = 0;
    while i < bytes.len() {
        let ch = bytes[i];
        if ch == b'=' {
            // Padding must finish the input and fill the group.
            if i + 1 < bytes.len() {
                // Only a second '=' may follow one '='.
                if bytes[i + 1] != b'=' || i + 2 != bytes.len() {
                    return Err(Base64_Error::Invalid);
                }
            }
            if count == 2 {
                out.push((vals[0] << 2) | (vals[1] >> 4));
                return Ok(out);
            }
            if count == 3 {
                out.push((vals[0] << 2) | (vals[1] >> 4));
                out.push((vals[1] << 4) | (vals[2] >> 2));
                return Ok(out);
            }
            return Err(Base64_Error::Invalid);
        }
        let value = match decode_value(ch) {
            Some(v) => v,
            None => return Err(Base64_Error::Invalid),
        };
        vals[count] = value;
        count += 1;
        if count == 4 {
            out.push((vals[0] << 2) | (vals[1] >> 4));
            out.push((vals[1] << 4) | (vals[2] >> 2));
            out.push((vals[2] << 6) | vals[3]);
            count = 0;
        }
        i += 1;
    }
    if count == 0 {
        return Ok(out);
    }
    if count == 1 {
        return Err(Base64_Error::Invalid);
    }
    if count == 2 {
        out.push((vals[0] << 2) | (vals[1] >> 4));
        return Ok(out);
    }
    out.push((vals[0] << 2) | (vals[1] >> 4));
    out.push((vals[1] << 4) | (vals[2] >> 2));
    return Ok(out);
}

fn encode_hex_case(bytes: &[u8], upper: bool) -> String {
    let alphabet: &[u8; 16] = if upper {
        b"0123456789ABCDEF"
    } else {
        b"0123456789abcdef"
    };
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push(alphabet[(b >> 4) as usize]);
        out.push(alphabet[(b & 0x0f) as usize]);
    }
    match String::from_utf8(out) {
        Ok(text) => return text,
        Err(_) => return String::new(),
    }
}

/// Encodes bytes as lowercase hex (diagnostic notation).
pub(crate) fn hex_encode_lower(bytes: &[u8]) -> String {
    return encode_hex_case(bytes, false);
}

///
pub(crate) fn hex_encode_upper(bytes: &[u8]) -> String {
    return encode_hex_case(bytes, true);
}
