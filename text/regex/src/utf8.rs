//! Private UTF-8 and simple Unicode case helpers shared by the regex modules.

/// The Unicode replacement character, returned for malformed UTF-8.
pub const RUNE_ERROR: i32 = 0xFFFD;

/// First byte value that requires UTF-8 decoding in the tokenizer.
pub const RUNE_SELF: i32 = 0x80;

/// The byte order mark codepoint.
pub const RUNE_BOM: i32 = 0xFEFF;

/// Maximum valid Unicode codepoint.
pub const MAX_RUNE: i32 = 0x10FFFF;

const ACCEPT_RANGES: [[u8; 2]; 5] = [
    [0x80, 0xBF],
    [0xA0, 0xBF],
    [0x80, 0x9F],
    [0x90, 0xBF],
    [0x80, 0x8F],
];

fn accept_size(s0: u8) -> u8 {
    if s0 <= 0x7F {
        return 0xF0;
    }
    if s0 <= 0xC1 {
        return 0xF1;
    }
    if s0 <= 0xDF {
        return 0x02;
    }
    if s0 == 0xE0 {
        return 0x13;
    }
    if s0 <= 0xEC {
        return 0x03;
    }
    if s0 == 0xED {
        return 0x23;
    }
    if s0 <= 0xEF {
        return 0x03;
    }
    if s0 == 0xF0 {
        return 0x34;
    }
    if s0 <= 0xF3 {
        return 0x04;
    }
    if s0 == 0xF4 {
        return 0x44;
    }
    return 0xF1;
}

const MASKX: u8 = 0x3F;
const MASK2: u8 = 0x1F;
const MASK3: u8 = 0x0F;
const MASK4: u8 = 0x07;
const LOCB: u8 = 0x80;
const HICB: u8 = 0xBF;

/// Decodes one rune from the start of `s`, returning the rune and byte width.
/// An empty slice returns `(RUNE_ERROR, 0)` and malformed input returns `(RUNE_ERROR, 1)`.
pub fn decode_rune(s: &[u8]) -> (i32, usize) {
    if s.is_empty() {
        return (RUNE_ERROR, 0);
    }
    let s0 = s[0];
    let x = accept_size(s0);
    if x >= 0xF0 {
        if x == 0xF0 {
            return (s0 as i32, 1);
        }
        return (RUNE_ERROR, 1);
    }
    let sz = (x & 7) as usize;
    let accept = ACCEPT_RANGES[(x >> 4) as usize];
    if s.len() < sz {
        return (RUNE_ERROR, 1);
    }
    let b1 = s[1];
    if b1 < accept[0] || accept[1] < b1 {
        return (RUNE_ERROR, 1);
    }
    if sz == 2 {
        let r = ((s0 & MASK2) as i32) << 6 | ((b1 & MASKX) as i32);
        return (r, 2);
    }
    let b2 = s[2];
    if !(LOCB..=HICB).contains(&b2) {
        return (RUNE_ERROR, 1);
    }
    if sz == 3 {
        let r = ((s0 & MASK3) as i32) << 12 | ((b1 & MASKX) as i32) << 6 | ((b2 & MASKX) as i32);
        return (r, 3);
    }
    let b3 = s[3];
    if !(LOCB..=HICB).contains(&b3) {
        return (RUNE_ERROR, 1);
    }
    let r = ((s0 & MASK4) as i32) << 18
        | ((b1 & MASKX) as i32) << 12
        | ((b2 & MASKX) as i32) << 6
        | ((b3 & MASKX) as i32);
    return (r, 4);
}

/// Invalid codepoints and surrogates are replaced with `RUNE_ERROR`.
pub fn encode_rune(r: i32) -> ([u8; 4], usize) {
    let mut buf: [u8; 4] = [0; 4];
    let mut value = r;
    if value < 0 {
        value = RUNE_ERROR;
    }
    if value <= 0x7F {
        buf[0] = value as u8;
        return (buf, 1);
    }
    if value <= 0x7FF {
        buf[0] = 0xC0 | ((value >> 6) as u8);
        buf[1] = 0x80 | ((value as u8) & 0x3F);
        return (buf, 2);
    }
    if !(0..=0x10FFFF).contains(&value) || (0xD800..=0xDFFF).contains(&value) {
        value = RUNE_ERROR;
    }
    if value <= 0xFFFF {
        buf[0] = 0xE0 | ((value >> 12) as u8);
        buf[1] = 0x80 | (((value >> 6) as u8) & 0x3F);
        buf[2] = 0x80 | ((value as u8) & 0x3F);
        return (buf, 3);
    }
    buf[0] = 0xF0 | ((value >> 18) as u8);
    buf[1] = 0x80 | (((value >> 12) as u8) & 0x3F);
    buf[2] = 0x80 | (((value >> 6) as u8) & 0x3F);
    buf[3] = 0x80 | ((value as u8) & 0x3F);
    return (buf, 4);
}

/// Appends a rune's UTF-8 encoding to `out`.
pub fn append_rune(out: &mut Vec<u8>, r: i32) {
    let encoded = encode_rune(r);
    let bytes = encoded.0;
    let count = encoded.1;
    let mut i = 0usize;
    while i < count {
        out.push(bytes[i]);
        i += 1;
    }
    return;
}

/// Simple single-codepoint lowercase mapping used by case-insensitive flags.
/// Rust's `char::to_lowercase` provides the full mapping; taking the result only when it has a single codepoint keeps the simple mapping behavior. The Turkish capital dotted I is the one simple mapping whose full Rust form expands.
pub fn to_lower(r: i32) -> i32 {
    if r == 0x0130 {
        return 0x0069;
    }
    if !(0..=MAX_RUNE).contains(&r) {
        return r;
    }
    let ch = match char::from_u32(r as u32) {
        Some(value) => value,
        None => return r,
    };
    let mut iter = ch.to_lowercase();
    let first = match iter.next() {
        Some(value) => value,
        None => return r,
    };
    if iter.next().is_some() {
        return r;
    }
    return first as i32;
}

/// Simple single-codepoint uppercase mapping used by case-insensitive flags.
pub fn to_upper(r: i32) -> i32 {
    if !(0..=MAX_RUNE).contains(&r) {
        return r;
    }
    let ch = match char::from_u32(r as u32) {
        Some(value) => value,
        None => return r,
    };
    let mut iter = ch.to_uppercase();
    let first = match iter.next() {
        Some(value) => value,
        None => return r,
    };
    if iter.next().is_some() {
        return r;
    }
    return first as i32;
}
