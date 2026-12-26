/// DER encoding helper: write a minimal DER length.
fn append_length(out: &mut Vec<u8>, len: usize) {
    if len < 0x80 {
        out.push(len as u8);
        return;
    }
    let mut tmp = [0u8; 4];
    let mut n: usize = 0;
    let mut v = len;
    while v > 0 {
        tmp[3 - n] = (v & 0xff) as u8;
        v >>= 8;
        n += 1;
    }
    out.push(0x80 | (n as u8));
    let mut i: usize = 0;
    while i < n {
        out.push(tmp[4 - n + i]);
        i += 1;
    }
    return;
}

/// Encode an unsigned big-endian magnitude as a minimal DER INTEGER value (without tag/length), stripping leading zero octets and adding a sign octet when the top bit is set.
fn integer_unsigned_content(magnitude: &[u8]) -> Vec<u8> {
    let mut off: usize = 0;
    while off < magnitude.len() && magnitude[off] == 0 {
        off += 1;
    }
    let trimmed = &magnitude[off..];
    if trimmed.is_empty() {
        return vec![0x00];
    }
    let extra: usize = if (trimmed[0] & 0x80) != 0 { 1 } else { 0 };
    let mut out = Vec::with_capacity(trimmed.len() + extra);
    if extra != 0 {
        out.push(0x00);
    }
    out.extend_from_slice(trimmed);
    return out;
}

/// generate_asn1_sig encodes the fixed-size r and s scalar bytes as the DER SEQUENCE { r INTEGER, s INTEGER } signature.
pub(crate) fn generate_asn1_sig(r_bytes: &[u8], s_bytes: &[u8]) -> Vec<u8> {
    let r_content = integer_unsigned_content(r_bytes);
    let s_content = integer_unsigned_content(s_bytes);
    let mut body = Vec::with_capacity(r_content.len() + s_content.len() + 8);
    body.push(0x02);
    append_length(&mut body, r_content.len());
    body.extend_from_slice(&r_content);
    body.push(0x02);
    append_length(&mut body, s_content.len());
    body.extend_from_slice(&s_content);

    let mut out = Vec::with_capacity(body.len() + 6);
    out.push(0x30);
    append_length(&mut out, body.len());
    out.extend_from_slice(&body);
    return out;
}

struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

fn cursor_init(data: &[u8]) -> Cursor<'_> {
    return Cursor { data, pos: 0 };
}

fn cursor_done(r: &Cursor<'_>) -> bool {
    return r.pos >= r.data.len();
}

fn remaining(r: &Cursor<'_>) -> usize {
    return r.data.len() - r.pos;
}

fn read_tlv<'a>(r: &mut Cursor<'a>) -> Option<(u8, &'a [u8])> {
    if cursor_done(r) {
        return None;
    }
    let tag = r.data[r.pos];
    r.pos += 1;
    if (tag & 0x1f) == 0x1f {
        return None;
    }
    if cursor_done(r) {
        return None;
    }
    let first = r.data[r.pos];
    r.pos += 1;
    let length: usize = if (first & 0x80) == 0 {
        first as usize
    } else {
        let n = (first & 0x7f) as usize;
        if n == 0 || n > 4 {
            return None;
        }
        if remaining(r) < n {
            return None;
        }
        let mut value: u32 = 0;
        let mut i: usize = 0;
        while i < n {
            value = (value << 8) | (r.data[r.pos + i] as u32);
            i += 1;
        }
        r.pos += n;
        if r.data[r.pos - n] == 0 || value < 0x80 {
            return None;
        }
        value as usize
    };
    if length > remaining(r) {
        return None;
    }
    let content = &r.data[r.pos..r.pos + length];
    r.pos += length;
    return Some((tag, content));
}

fn read_sequence<'a>(r: &mut Cursor<'a>) -> Option<Cursor<'a>> {
    let tlv = if let Some(t) = read_tlv(r) {
        t
    } else {
        return None;
    };
    if tlv.0 != 0x30 {
        return None;
    }
    let seq = cursor_init(tlv.1);
    return Some(seq);
}

fn read_unsigned_integer_bytes<'a>(r: &mut Cursor<'a>) -> Option<&'a [u8]> {
    let tlv = if let Some(t) = read_tlv(r) {
        t
    } else {
        return None;
    };
    if tlv.0 != 0x02 {
        return None;
    }
    let content = tlv.1;
    if content.is_empty() {
        return None;
    }
    if content.len() > 1 {
        if content[0] == 0x00 && (content[1] & 0x80) == 0 {
            return None;
        }
        if content[0] == 0xff && (content[1] & 0x80) != 0 {
            return None;
        }
    }
    if (content[0] & 0x80) != 0 {
        return None;
    }
    if content.len() > 1 && content[0] == 0x00 {
        return Some(&content[1..]);
    }
    return Some(content);
}

/// parse_asn1_sig parses and validates the DER SEQUENCE { r INTEGER, s INTEGER } signature, returning views of the unsigned magnitude bytes.
pub(crate) fn parse_asn1_sig(sig: &[u8]) -> Option<(&[u8], &[u8])> {
    let mut cur = cursor_init(sig);
    let mut seq = if let Some(s) = read_sequence(&mut cur) {
        s
    } else {
        return None;
    };
    if !cursor_done(&cur) {
        return None;
    }
    let r = if let Some(v) = read_unsigned_integer_bytes(&mut seq) {
        v
    } else {
        return None;
    };
    let s = if let Some(v) = read_unsigned_integer_bytes(&mut seq) {
        v
    } else {
        return None;
    };
    if !cursor_done(&seq) {
        return None;
    }
    return Some((r, s));
}
