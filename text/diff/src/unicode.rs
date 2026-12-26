//! Private Unicode support for text tokenization and case folding.

use crate::unicode_tables::{
    EXTRA_DIGITS, LATIN1_LETTER, LL, LM, LO, LT, LU, ND, OTHER_LOWERCASE, OTHER_UPPERCASE,
    SPACE_RANGES, TO_LOWER_RANGES, TO_LOWER_SINGLETS, TO_UPPER_RANGES, TO_UPPER_SINGLETS,
};

///
pub(crate) struct Range {
    pub(crate) single_16: &'static [u16],
    pub(crate) ranges_16: &'static [u16],
    pub(crate) single_32: &'static [i32],
    pub(crate) ranges_32: &'static [i32],
}

///
fn binary_search_u16(c: u16, table: &[u16], length: isize, stride: isize) -> isize {
    let mut n = length;
    let mut t: isize = 0;
    while n > 1 {
        let m = n / 2;
        let p = t + m * stride;
        if c >= table[p as usize] {
            t = p;
            n -= m;
        } else {
            n = m;
        }
    }
    if n != 0 && c >= table[t as usize] {
        return t;
    }
    return -1;
}

///
fn binary_search_i32(c: i32, table: &[i32], length: isize, stride: isize) -> isize {
    let mut n = length;
    let mut t: isize = 0;
    while n > 1 {
        let m = n / 2;
        let p = t + m * stride;
        if c >= table[p as usize] {
            t = p;
            n -= m;
        } else {
            n = m;
        }
    }
    if n != 0 && c >= table[t as usize] {
        return t;
    }
    return -1;
}

///
fn in_range(r: i32, range: &Range) -> bool {
    if r <= 0xffff {
        let r16 = r as u16;
        let len = range.ranges_16.len() as isize;
        let mut index: isize = -1;
        if len > 0 {
            index = binary_search_u16(r16, range.ranges_16, len / 2, 2);
        }
        if index >= 0
            && range.ranges_16[index as usize] <= r16
            && r16 <= range.ranges_16[(index + 1) as usize]
        {
            return true;
        }
        let len = range.single_16.len() as isize;
        index = -1;
        if len > 0 {
            index = binary_search_u16(r16, range.single_16, len, 1);
        }
        if index >= 0 && range.single_16[index as usize] == r16 {
            return true;
        }
    }

    let len = range.ranges_32.len() as isize;
    let mut index: isize = -1;
    if len > 0 {
        index = binary_search_i32(r, range.ranges_32, len / 2, 2);
    }
    if index >= 0
        && range.ranges_32[index as usize] <= r
        && r <= range.ranges_32[(index + 1) as usize]
    {
        return true;
    }
    let len = range.single_32.len() as isize;
    index = -1;
    if len > 0 {
        index = binary_search_i32(r, range.single_32, len, 1);
    }
    if index >= 0 && range.single_32[index as usize] == r {
        return true;
    }
    return false;
}

/// Encoded form of an invalid scalar value.
pub(crate) const RUNE_ERROR: i32 = 0xfffd;
/// First byte value that is not a single-byte ASCII rune.
pub(crate) const RUNE_SELF: i32 = 0x80;
/// Highest valid Unicode scalar value.
const MAX_RUNE: i32 = 0x10ffff;
/// Maximum bytes in a UTF-8 rune.
const UTF_MAX: isize = 4;

/// Accept ranges for continuation bytes, indexed by the lead byte's table nibble.
struct Accept_Range {
    lo: u8,
    hi: u8,
}

const ACCEPT_RANGES: [Accept_Range; 5] = [
    Accept_Range { lo: 0x80, hi: 0xbf },
    Accept_Range { lo: 0xa0, hi: 0xbf },
    Accept_Range { lo: 0x80, hi: 0x9f },
    Accept_Range { lo: 0x90, hi: 0xbf },
    Accept_Range { lo: 0x80, hi: 0x8f },
];

const ACCEPT_SIZES: [u8; 256] = [
    0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0,
    0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0,
    0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0,
    0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0,
    0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0,
    0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0,
    0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0,
    0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0,
    0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1,
    0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1,
    0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1,
    0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1,
    0xf1, 0xf1, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02,
    0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x02,
    0x13, 0x03, 0x03, 0x03, 0x03, 0x03, 0x03, 0x03, 0x03, 0x03, 0x03, 0x03, 0x03, 0x23, 0x03, 0x03,
    0x34, 0x04, 0x04, 0x04, 0x44, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1, 0xf1,
];

/// Returns whether a byte starts a UTF-8 rune.
pub(crate) fn rune_start(b: u8) -> bool {
    return b & 0xc0 != 0x80;
}

/// Decodes the next UTF-8 rune, returning `(rune, width)`; invalid bytes are `RUNE_ERROR` with width 1.
pub(crate) fn decode_rune_in_bytes(s: &[u8]) -> (i32, isize) {
    let n = s.len() as isize;
    if n < 1 {
        return (RUNE_ERROR, 0);
    }
    let s0 = s[0];
    let x = ACCEPT_SIZES[s0 as usize];
    if x >= 0xf0 {
        let mask = (x as i32) << 31 >> 31;
        return (((s[0] as i32) & !mask) | (RUNE_ERROR & mask), 1);
    }
    let sz = (x & 7) as isize;
    let accept = &ACCEPT_RANGES[(x >> 4) as usize];
    if n < sz {
        return (RUNE_ERROR, 1);
    }
    let b1 = s[1];
    if b1 < accept.lo || accept.hi < b1 {
        return (RUNE_ERROR, 1);
    }
    if sz == 2 {
        return ((((s0 & 0x1f) as i32) << 6) | ((b1 & 0x3f) as i32), 2);
    }
    let b2 = s[2];
    if b2 < 0x80 || 0xbf < b2 {
        return (RUNE_ERROR, 1);
    }
    if sz == 3 {
        return (
            (((s0 & 0x0f) as i32) << 12) | (((b1 & 0x3f) as i32) << 6) | ((b2 & 0x3f) as i32),
            3,
        );
    }
    let b3 = s[3];
    if b3 < 0x80 || 0xbf < b3 {
        return (RUNE_ERROR, 1);
    }
    return (
        (((s0 & 0x07) as i32) << 18)
            | (((b1 & 0x3f) as i32) << 12)
            | (((b2 & 0x3f) as i32) << 6)
            | ((b3 & 0x3f) as i32),
        4,
    );
}

/// Decodes the last UTF-8 rune of `s`, returning `(rune, width)`.
pub(crate) fn decode_last_rune_in_bytes(s: &[u8]) -> (i32, isize) {
    let end = s.len() as isize;
    if end == 0 {
        return (RUNE_ERROR, 0);
    }
    let mut start = end - 1;
    let r = s[start as usize] as i32;
    if r < RUNE_SELF {
        return (r, 1);
    }
    let limit = std::cmp::max(end - UTF_MAX, 0);
    start -= 1;
    while start >= limit {
        if rune_start(s[start as usize]) {
            break;
        }
        start -= 1;
    }
    if start < 0 {
        start = 0;
    }
    let (decoded, size) = decode_rune_in_bytes(&s[start as usize..end as usize]);
    if start + size != end {
        return (RUNE_ERROR, 1);
    }
    return (decoded, size);
}

/// Counts runes in `s`, counting each byte of invalid UTF-8 as one rune.
pub(crate) fn rune_count_in_bytes(s: &[u8]) -> isize {
    let mut count: isize = 0;
    let mut i: isize = 0;
    let n = s.len() as isize;
    while i < n {
        let si = s[i as usize];
        if (si as i32) < RUNE_SELF {
            i += 1;
            count += 1;
            continue;
        }
        let x = ACCEPT_SIZES[si as usize];
        if x == 0xf1 {
            i += 1;
            count += 1;
            continue;
        }
        let mut size = (x & 7) as isize;
        if i + size > n {
            i += 1;
            count += 1;
            continue;
        }
        let ar = &ACCEPT_RANGES[(x >> 4) as usize];
        let b = s[(i + 1) as usize];
        if b < ar.lo || ar.hi < b {
            size = 1;
        } else if size == 2 {
            // Okay
        } else {
            let c = s[(i + 2) as usize];
            if c < 0x80 || 0xbf < c {
                size = 1;
            } else if size == 3 {
                // Okay
            } else {
                let d = s[(i + 3) as usize];
                if d < 0x80 || 0xbf < d {
                    size = 1;
                }
            }
        }
        i += size;
        count += 1;
    }
    return count;
}

///
fn is_lower(r: i32) -> bool {
    if r <= 0x7f {
        return r >= b'a' as i32 && r <= b'z' as i32;
    }
    return in_range(r, &LL) || in_range(r, &OTHER_LOWERCASE);
}

///
fn is_upper(r: i32) -> bool {
    if r <= 0x7f {
        return r >= b'A' as i32 && r <= b'Z' as i32;
    }
    return in_range(r, &LU) || in_range(r, &OTHER_UPPERCASE);
}

/// Returns whether `r` is a Unicode letter (general category L).
pub(crate) fn is_letter(r: i32) -> bool {
    if r < 0 {
        return false;
    }
    if r <= 0xff {
        return LATIN1_LETTER[r as usize] != 0;
    }
    if is_upper(r) || is_lower(r) {
        return true;
    }
    return in_range(r, &LL)
        || in_range(r, &LU)
        || in_range(r, &LO)
        || in_range(r, &LT)
        || in_range(r, &LM);
}

/// Returns whether `r` is a Unicode digit (Numeric_Type Digit or Decimal).
pub(crate) fn is_digit(r: i32) -> bool {
    if r < 0 {
        return false;
    }
    if r <= 0xff {
        return (r >= b'0' as i32 && r <= b'9' as i32) || r == 0xb9 || (r >= 0xb2 && r <= 0xb3);
    }
    if in_range(r, &ND) {
        return true;
    }
    if in_range(r, &EXTRA_DIGITS) {
        return true;
    }
    return false;
}

/// Returns whether `r` is Unicode whitespace.
pub(crate) fn is_space(r: i32) -> bool {
    if r < 0 {
        return false;
    }
    if r <= 0xff {
        return r == 0x09
            || r == 0x0a
            || r == 0x0b
            || r == 0x0c
            || r == 0x0d
            || r == 0x20
            || r == 0x85
            || r == 0xa0;
    }
    let len = SPACE_RANGES.len() as isize;
    let p = binary_search_i32(r, &SPACE_RANGES, len / 2, 2);
    if p >= 0 && SPACE_RANGES[p as usize] <= r && r <= SPACE_RANGES[(p + 1) as usize] {
        return true;
    }
    return false;
}

/// One simple-case-fold orbit pair.
struct Fold_Pair {
    from: i32,
    to: i32,
}

const CASE_ORBIT: [Fold_Pair; 88] = [
    Fold_Pair {
        from: 0x004B,
        to: 0x006B,
    },
    Fold_Pair {
        from: 0x0053,
        to: 0x0073,
    },
    Fold_Pair {
        from: 0x006B,
        to: 0x212A,
    },
    Fold_Pair {
        from: 0x0073,
        to: 0x017F,
    },
    Fold_Pair {
        from: 0x00B5,
        to: 0x039C,
    },
    Fold_Pair {
        from: 0x00C5,
        to: 0x00E5,
    },
    Fold_Pair {
        from: 0x00DF,
        to: 0x1E9E,
    },
    Fold_Pair {
        from: 0x00E5,
        to: 0x212B,
    },
    Fold_Pair {
        from: 0x0130,
        to: 0x0130,
    },
    Fold_Pair {
        from: 0x0131,
        to: 0x0131,
    },
    Fold_Pair {
        from: 0x017F,
        to: 0x0053,
    },
    Fold_Pair {
        from: 0x01C4,
        to: 0x01C5,
    },
    Fold_Pair {
        from: 0x01C5,
        to: 0x01C6,
    },
    Fold_Pair {
        from: 0x01C6,
        to: 0x01C4,
    },
    Fold_Pair {
        from: 0x01C7,
        to: 0x01C8,
    },
    Fold_Pair {
        from: 0x01C8,
        to: 0x01C9,
    },
    Fold_Pair {
        from: 0x01C9,
        to: 0x01C7,
    },
    Fold_Pair {
        from: 0x01CA,
        to: 0x01CB,
    },
    Fold_Pair {
        from: 0x01CB,
        to: 0x01CC,
    },
    Fold_Pair {
        from: 0x01CC,
        to: 0x01CA,
    },
    Fold_Pair {
        from: 0x01F1,
        to: 0x01F2,
    },
    Fold_Pair {
        from: 0x01F2,
        to: 0x01F3,
    },
    Fold_Pair {
        from: 0x01F3,
        to: 0x01F1,
    },
    Fold_Pair {
        from: 0x0345,
        to: 0x0399,
    },
    Fold_Pair {
        from: 0x0392,
        to: 0x03B2,
    },
    Fold_Pair {
        from: 0x0395,
        to: 0x03B5,
    },
    Fold_Pair {
        from: 0x0398,
        to: 0x03B8,
    },
    Fold_Pair {
        from: 0x0399,
        to: 0x03B9,
    },
    Fold_Pair {
        from: 0x039A,
        to: 0x03BA,
    },
    Fold_Pair {
        from: 0x039C,
        to: 0x03BC,
    },
    Fold_Pair {
        from: 0x03A0,
        to: 0x03C0,
    },
    Fold_Pair {
        from: 0x03A1,
        to: 0x03C1,
    },
    Fold_Pair {
        from: 0x03A3,
        to: 0x03C2,
    },
    Fold_Pair {
        from: 0x03A6,
        to: 0x03C6,
    },
    Fold_Pair {
        from: 0x03A9,
        to: 0x03C9,
    },
    Fold_Pair {
        from: 0x03B2,
        to: 0x03D0,
    },
    Fold_Pair {
        from: 0x03B5,
        to: 0x03F5,
    },
    Fold_Pair {
        from: 0x03B8,
        to: 0x03D1,
    },
    Fold_Pair {
        from: 0x03B9,
        to: 0x1FBE,
    },
    Fold_Pair {
        from: 0x03BA,
        to: 0x03F0,
    },
    Fold_Pair {
        from: 0x03BC,
        to: 0x00B5,
    },
    Fold_Pair {
        from: 0x03C0,
        to: 0x03D6,
    },
    Fold_Pair {
        from: 0x03C1,
        to: 0x03F1,
    },
    Fold_Pair {
        from: 0x03C2,
        to: 0x03C3,
    },
    Fold_Pair {
        from: 0x03C3,
        to: 0x03A3,
    },
    Fold_Pair {
        from: 0x03C6,
        to: 0x03D5,
    },
    Fold_Pair {
        from: 0x03C9,
        to: 0x2126,
    },
    Fold_Pair {
        from: 0x03D0,
        to: 0x0392,
    },
    Fold_Pair {
        from: 0x03D1,
        to: 0x03F4,
    },
    Fold_Pair {
        from: 0x03D5,
        to: 0x03A6,
    },
    Fold_Pair {
        from: 0x03D6,
        to: 0x03A0,
    },
    Fold_Pair {
        from: 0x03F0,
        to: 0x039A,
    },
    Fold_Pair {
        from: 0x03F1,
        to: 0x03A1,
    },
    Fold_Pair {
        from: 0x03F4,
        to: 0x0398,
    },
    Fold_Pair {
        from: 0x03F5,
        to: 0x0395,
    },
    Fold_Pair {
        from: 0x0412,
        to: 0x0432,
    },
    Fold_Pair {
        from: 0x0414,
        to: 0x0434,
    },
    Fold_Pair {
        from: 0x041E,
        to: 0x043E,
    },
    Fold_Pair {
        from: 0x0421,
        to: 0x0441,
    },
    Fold_Pair {
        from: 0x0422,
        to: 0x0442,
    },
    Fold_Pair {
        from: 0x042A,
        to: 0x044A,
    },
    Fold_Pair {
        from: 0x0432,
        to: 0x1C80,
    },
    Fold_Pair {
        from: 0x0434,
        to: 0x1C81,
    },
    Fold_Pair {
        from: 0x043E,
        to: 0x1C82,
    },
    Fold_Pair {
        from: 0x0441,
        to: 0x1C83,
    },
    Fold_Pair {
        from: 0x0442,
        to: 0x1C84,
    },
    Fold_Pair {
        from: 0x044A,
        to: 0x1C86,
    },
    Fold_Pair {
        from: 0x0462,
        to: 0x0463,
    },
    Fold_Pair {
        from: 0x0463,
        to: 0x1C87,
    },
    Fold_Pair {
        from: 0x1C80,
        to: 0x0412,
    },
    Fold_Pair {
        from: 0x1C81,
        to: 0x0414,
    },
    Fold_Pair {
        from: 0x1C82,
        to: 0x041E,
    },
    Fold_Pair {
        from: 0x1C83,
        to: 0x0421,
    },
    Fold_Pair {
        from: 0x1C84,
        to: 0x1C85,
    },
    Fold_Pair {
        from: 0x1C85,
        to: 0x0422,
    },
    Fold_Pair {
        from: 0x1C86,
        to: 0x042A,
    },
    Fold_Pair {
        from: 0x1C87,
        to: 0x0462,
    },
    Fold_Pair {
        from: 0x1C88,
        to: 0xA64A,
    },
    Fold_Pair {
        from: 0x1E60,
        to: 0x1E61,
    },
    Fold_Pair {
        from: 0x1E61,
        to: 0x1E9B,
    },
    Fold_Pair {
        from: 0x1E9B,
        to: 0x1E60,
    },
    Fold_Pair {
        from: 0x1E9E,
        to: 0x00DF,
    },
    Fold_Pair {
        from: 0x1FBE,
        to: 0x0345,
    },
    Fold_Pair {
        from: 0x2126,
        to: 0x03A9,
    },
    Fold_Pair {
        from: 0x212A,
        to: 0x004B,
    },
    Fold_Pair {
        from: 0x212B,
        to: 0x00C5,
    },
    Fold_Pair {
        from: 0xA64A,
        to: 0xA64B,
    },
    Fold_Pair {
        from: 0xA64B,
        to: 0x1C88,
    },
];

///
fn to_lower(r: i32) -> i32 {
    let len = TO_LOWER_RANGES.len() as isize;
    let p = binary_search_i32(r, &TO_LOWER_RANGES, len / 3, 3);
    if p >= 0 && TO_LOWER_RANGES[p as usize] <= r && r <= TO_LOWER_RANGES[(p + 1) as usize] {
        return r + TO_LOWER_RANGES[(p + 2) as usize];
    }
    let len = TO_LOWER_SINGLETS.len() as isize;
    let p = binary_search_i32(r, &TO_LOWER_SINGLETS, len / 2, 2);
    if p >= 0 && r == TO_LOWER_SINGLETS[p as usize] {
        return r + TO_LOWER_SINGLETS[(p + 1) as usize];
    }
    return r;
}

///
fn to_upper(r: i32) -> i32 {
    let len = TO_UPPER_RANGES.len() as isize;
    let p = binary_search_i32(r, &TO_UPPER_RANGES, len / 3, 3);
    if p >= 0 && TO_UPPER_RANGES[p as usize] <= r && r <= TO_UPPER_RANGES[(p + 1) as usize] {
        return r + TO_UPPER_RANGES[(p + 2) as usize];
    }
    let len = TO_UPPER_SINGLETS.len() as isize;
    let p = binary_search_i32(r, &TO_UPPER_SINGLETS, len / 2, 2);
    if p >= 0 && r == TO_UPPER_SINGLETS[p as usize] {
        return r + TO_UPPER_SINGLETS[(p + 1) as usize];
    }
    return r;
}

/// Iterates one step of the simple case-fold orbit of `r`.
pub(crate) fn simple_fold(r: i32) -> i32 {
    if r < 0 || r > MAX_RUNE {
        return r;
    }
    if r < 0x80 {
        if r >= b'a' as i32 && r <= b'z' as i32 {
            if r == b'k' as i32 {
                return 0x212a;
            }
            if r == b's' as i32 {
                return 0x017f;
            }
            return r - (b'a' as i32 - b'A' as i32);
        }
        if r >= b'A' as i32 && r <= b'Z' as i32 {
            return r + (b'a' as i32 - b'A' as i32);
        }
        return r;
    }
    let mut lo: usize = 0;
    let mut hi: usize = CASE_ORBIT.len();
    while lo < hi {
        let m = (lo + hi) >> 1;
        if CASE_ORBIT[m].from < r {
            lo = m + 1;
        } else {
            hi = m;
        }
    }
    if lo < CASE_ORBIT.len() && CASE_ORBIT[lo].from == r {
        return CASE_ORBIT[lo].to;
    }
    let l = to_lower(r);
    if l != r {
        return l;
    }
    return to_upper(r);
}

/// Folds `r` to the smallest rune in its simple case-fold orbit.
pub(crate) fn fold_rune(c: i32) -> i32 {
    if c < 0x80 {
        if c >= b'a' as i32 && c <= b'z' as i32 {
            return c - (b'a' as i32 - b'A' as i32);
        }
        return c;
    }
    let mut smallest = c;
    let mut f = simple_fold(c);
    while f != c {
        if f < smallest {
            smallest = f;
        }
        f = simple_fold(f);
    }
    return smallest;
}
