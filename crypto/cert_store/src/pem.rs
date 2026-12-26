//!

/// Decode_Error is a PEM decode failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decode_Error {
    /// None is success.
    None,
    /// Invalid boundary line.
    Bad_Boundary,
    /// Invalid label in BEGIN/END boundary.
    Bad_Label,
    /// Invalid base64 data.
    Bad_Data,
    /// END label does not match BEGIN label.
    Label_Mismatch,
    /// End of data without an END boundary.
    Missing_End_Boundary,
}

/// LABEL_CERTIFICATE is the PEM label for X.509 certificates.
pub const LABEL_CERTIFICATE: &str = "CERTIFICATE";
/// LABEL_PRIVATE_KEY is the PEM label for PKCS#8 private keys.
pub const LABEL_PRIVATE_KEY: &str = "PRIVATE KEY";

/// Block is a decoded PEM block.
#[derive(Clone, Debug)]
pub struct Block {
    /// label is the block label.
    pub label: String,
    /// data is the decoded payload bytes.
    pub data: Vec<u8>,
}

fn get_line(data: &[u8]) -> (&[u8], &[u8]) {
    let mut i = 0usize;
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

fn valid_label(label: &[u8]) -> bool {
    let mut i = 0usize;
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

fn parse_eb(line: &[u8], is_pre: bool) -> Result<(String, bool), Decode_Error> {
    let prefix: &[u8] = if is_pre { b"-----BEGIN " } else { b"-----END " };
    if line.len() < prefix.len() || &line[..prefix.len()] != prefix {
        return Ok((String::new(), false));
    }
    let mut rest = &line[prefix.len()..];
    if rest.len() < 5 || &rest[rest.len() - 5..] != b"-----" {
        return Err(Decode_Error::Bad_Boundary);
    }
    rest = &rest[..rest.len() - 5];
    if !valid_label(rest) {
        return Err(Decode_Error::Bad_Label);
    }
    let label = match std::str::from_utf8(rest) {
        Ok(v) => v.to_string(),
        Err(_) => return Err(Decode_Error::Bad_Label),
    };
    return Ok((label, true));
}

fn b64_val(c: u8) -> Option<u8> {
    if c >= b'A' && c <= b'Z' {
        return Some(c - b'A');
    }
    if c >= b'a' && c <= b'z' {
        return Some(c - b'a' + 26);
    }
    if c >= b'0' && c <= b'9' {
        return Some(c - b'0' + 52);
    }
    if c == b'+' {
        return Some(62);
    }
    if c == b'/' {
        return Some(63);
    }
    return None;
}

fn b64_decode_line(line: &[u8], out: &mut Vec<u8>) -> bool {
    if line.len() == 0 || (line.len() & 3) != 0 {
        return false;
    }
    let mut i = 0usize;
    while i < line.len() {
        let c0 = line[i];
        let c1 = line[i + 1];
        let c2 = line[i + 2];
        let c3 = line[i + 3];
        let v0 = match b64_val(c0) {
            Some(v) => v,
            None => return false,
        };
        let v1 = match b64_val(c1) {
            Some(v) => v,
            None => return false,
        };
        let last = i + 4 == line.len();
        if c2 == b'=' {
            if c3 != b'=' || !last {
                return false;
            }
            out.push((v0 << 2) | (v1 >> 4));
        } else if c3 == b'=' {
            if !last {
                return false;
            }
            let v2 = match b64_val(c2) {
                Some(v) => v,
                None => return false,
            };
            out.push((v0 << 2) | (v1 >> 4));
            out.push((v1 << 4) | (v2 >> 2));
        } else {
            let v2 = match b64_val(c2) {
                Some(v) => v,
                None => return false,
            };
            let v3 = match b64_val(c3) {
                Some(v) => v,
                None => return false,
            };
            out.push((v0 << 2) | (v1 >> 4));
            out.push((v1 << 4) | (v2 >> 2));
            out.push((v2 << 6) | v3);
        }
        i += 4;
    }
    return true;
}

/// decode decodes the first PEM block in `data`, returning the block and the remaining bytes, or None when no PEM block is present.
pub fn decode(data: &[u8]) -> (Option<Block>, &[u8], Decode_Error) {
    let mut rest = data;
    let mut label = String::new();
    let mut found = false;
    let mut first_err = Decode_Error::None;
    while rest.len() > 0 {
        let pair = get_line(rest);
        let line = pair.0;
        rest = pair.1;
        let res = parse_eb(line, true);
        match res {
            Ok(v) => {
                if v.1 {
                    label = v.0;
                    found = true;
                    break;
                }
            }
            Err(e) => {
                if first_err == Decode_Error::None {
                    first_err = e;
                }
            }
        }
    }
    if !found {
        if first_err != Decode_Error::None {
            return (None, &data[0..0], first_err);
        }
        return (None, &data[data.len()..], Decode_Error::None);
    }
    let mut body_lines: Vec<Vec<u8>> = Vec::new();
    let post_line: Vec<u8>;
    loop {
        if rest.len() == 0 {
            return (None, &data[0..0], Decode_Error::Missing_End_Boundary);
        }
        let pair = get_line(rest);
        let line = pair.0;
        let next = pair.1;
        let line_len = line.len();
        rest = next;
        if line_len == 0 {
            return (None, &data[0..0], Decode_Error::Bad_Data);
        }
        if line[0] == b'-' {
            post_line = line.to_vec();
            break;
        }
        if line_len > 64 || (line_len & 3) != 0 {
            return (None, &data[0..0], Decode_Error::Bad_Data);
        }
        let mut padding = 0usize;
        if line[line_len - 1] == b'=' {
            if line_len >= 2 && line[line_len - 2] == b'=' {
                padding = 2;
            } else {
                padding = 1;
            }
        }
        body_lines.push(line.to_vec());
        if line_len < 64 || padding > 0 {
            if rest.len() == 0 {
                return (None, &data[0..0], Decode_Error::Missing_End_Boundary);
            }
            let p2 = get_line(rest);
            post_line = p2.0.to_vec();
            rest = p2.1;
            break;
        }
    }
    let post_res = parse_eb(&post_line, false);
    let post_label;
    match post_res {
        Ok(v) => {
            if !v.1 {
                return (None, &data[0..0], Decode_Error::Missing_End_Boundary);
            }
            post_label = v.0;
        }
        Err(e) => return (None, &data[0..0], e),
    }
    if post_label != label {
        return (None, &data[0..0], Decode_Error::Label_Mismatch);
    }
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0usize;
    while i < body_lines.len() {
        if !b64_decode_line(&body_lines[i], &mut out) {
            return (None, &data[0..0], Decode_Error::Bad_Data);
        }
        i += 1;
    }
    let blk = Block { label, data: out };
    return (Some(blk), rest, Decode_Error::None);
}

fn b64_encode_chunk(src: &[u8], out: &mut Vec<u8>) {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut i = 0usize;
    while i + 3 <= src.len() {
        let n = ((src[i] as u32) << 16) | ((src[i + 1] as u32) << 8) | (src[i + 2] as u32);
        out.push(TABLE[((n >> 18) & 63) as usize]);
        out.push(TABLE[((n >> 12) & 63) as usize]);
        out.push(TABLE[((n >> 6) & 63) as usize]);
        out.push(TABLE[(n & 63) as usize]);
        i += 3;
    }
    if i < src.len() {
        let a = src[i] as u32;
        if i + 1 < src.len() {
            let b = src[i + 1] as u32;
            let n = (a << 16) | (b << 8);
            out.push(TABLE[((n >> 18) & 63) as usize]);
            out.push(TABLE[((n >> 12) & 63) as usize]);
            out.push(TABLE[((n >> 6) & 63) as usize]);
            out.push(b'=');
        } else {
            let n = a << 16;
            out.push(TABLE[((n >> 18) & 63) as usize]);
            out.push(TABLE[((n >> 12) & 63) as usize]);
            out.push(b'=');
            out.push(b'=');
        }
    }
    return;
}

/// encode encodes `data` with the given PEM label.
pub fn encode(label: &str, data: &[u8]) -> Result<Vec<u8>, Decode_Error> {
    if !valid_label(label.as_bytes()) {
        return Err(Decode_Error::Bad_Label);
    }
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(b"-----BEGIN ");
    out.extend_from_slice(label.as_bytes());
    out.extend_from_slice(b"-----\n");
    let mut off = 0usize;
    while off < data.len() {
        let mut end = off + 48;
        if end > data.len() {
            end = data.len();
        }
        b64_encode_chunk(&data[off..end], &mut out);
        out.push(b'\n');
        off = end;
    }
    out.extend_from_slice(b"-----END ");
    out.extend_from_slice(label.as_bytes());
    out.extend_from_slice(b"-----\n");
    return Ok(out);
}
