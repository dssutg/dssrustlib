//!

/// The replacement character returned for malformed UTF-8.
pub(crate) const RUNE_ERROR: i32 = 0xFFFD;

/// The first code point that needs more than one UTF-8 byte.
pub(crate) const RUNE_SELF: i32 = 0x80;

/// Decodes the first rune of `s`.
/// The second value is the number of bytes consumed.
pub(crate) fn decode_rune_in_string(s: &[u8]) -> (i32, usize) {
    let n: usize = s.len();
    if n < 1 {
        return (RUNE_ERROR, 0);
    }
    let c0: u8 = s[0];
    if (c0 as i32) < RUNE_SELF {
        return (c0 as i32, 1);
    }

    let size: usize;
    let low: u8;
    let high: u8;
    match c0 {
        0xC2..=0xDF => {
            size = 2;
            low = 0x80;
            high = 0xBF;
        }
        0xE0 => {
            size = 3;
            low = 0xA0;
            high = 0xBF;
        }
        0xE1..=0xEC => {
            size = 3;
            low = 0x80;
            high = 0xBF;
        }
        0xED => {
            size = 3;
            low = 0x80;
            high = 0x9F;
        }
        0xEE..=0xEF => {
            size = 3;
            low = 0x80;
            high = 0xBF;
        }
        0xF0 => {
            size = 4;
            low = 0x90;
            high = 0xBF;
        }
        0xF1..=0xF3 => {
            size = 4;
            low = 0x80;
            high = 0xBF;
        }
        0xF4 => {
            size = 4;
            low = 0x80;
            high = 0x8F;
        }
        _ => {
            return (RUNE_ERROR, 1);
        }
    }
    if n < size {
        return (RUNE_ERROR, 1);
    }
    let c1: u8 = s[1];
    if c1 < low || c1 > high {
        return (RUNE_ERROR, 1);
    }
    if size == 2 {
        let cp: i32 = ((((c0 & 0x1F) as u32) << 6) | ((c1 & 0x3F) as u32)) as i32;
        return (cp, 2);
    }
    let c2: u8 = s[2];
    if !(0x80..=0xBF).contains(&c2) {
        return (RUNE_ERROR, 1);
    }
    if size == 3 {
        let cp: i32 = ((((c0 & 0x0F) as u32) << 12)
            | (((c1 as u32) & 0x3F) << 6)
            | ((c2 as u32) & 0x3F)) as i32;
        return (cp, 3);
    }
    let c3: u8 = s[3];
    if !(0x80..=0xBF).contains(&c3) {
        return (RUNE_ERROR, 1);
    }
    let cp: i32 = ((((c0 & 0x07) as u32) << 18)
        | (((c1 as u32) & 0x3F) << 12)
        | (((c2 as u32) & 0x3F) << 6)
        | ((c3 as u32) & 0x3F)) as i32;
    return (cp, 4);
}

/// Encodes a rune into its UTF-8 byte sequence.
/// The returned tuple is the four-byte buffer and the number of valid bytes in it.
pub(crate) fn encode_rune(rune_value: i32) -> ([u8; 4], usize) {
    let mut r: i32 = rune_value;
    let mut i: u32 = r as u32;
    let mut buf: [u8; 4] = [0, 0, 0, 0];
    if i < (1 << 7) {
        buf[0] = r as u8;
        return (buf, 1);
    }
    if i < (1 << 11) {
        buf[0] = 0xC0 | ((r >> 6) as u8);
        buf[1] = 0x80 | ((r as u8) & 0x3F);
        return (buf, 2);
    }

    // Invalid or surrogate range.
    if i > 0x0010FFFF || (0xD800..=0xDFFF).contains(&i) {
        r = RUNE_ERROR;
        i = r as u32;
    }

    if i < (1 << 16) {
        buf[0] = 0xE0 | ((r >> 12) as u8);
        buf[1] = 0x80 | (((r >> 6) as u8) & 0x3F);
        buf[2] = 0x80 | ((r as u8) & 0x3F);
        return (buf, 3);
    }

    buf[0] = 0xF0 | ((r >> 18) as u8);
    buf[1] = 0x80 | (((r >> 12) as u8) & 0x3F);
    buf[2] = 0x80 | (((r >> 6) as u8) & 0x3F);
    buf[3] = 0x80 | ((r as u8) & 0x3F);
    return (buf, 4);
}
