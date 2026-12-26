//! UTF-8 decoding/encoding helpers and grapheme-cluster segmentation.
//! Multi-code-point grapheme rules follow Unicode TR 29 Revision 43 (Unicode 15.1.0); display widths use the normalized East Asian width predicate from `core:unicode`.

pub use crate::{
    is_combining, is_control, is_emoji_extended_pictographic, is_gcb_extend_class,
    is_gcb_prepend_class, is_graphic, is_hangul_syllable_leading, is_hangul_syllable_lv,
    is_hangul_syllable_lvt, is_hangul_syllable_trailing, is_hangul_syllable_vowel,
    is_indic_conjunct_break_consonant, is_indic_conjunct_break_extend,
    is_indic_conjunct_break_linker, is_printable, is_regional_indicator, is_spacing_mark,
    normalized_east_asian_width, ZERO_WIDTH_JOINER,
};
pub use crate::{MAX_RUNE, REPLACEMENT_CHAR, RUNE_ERROR};

use crate::letter::rune;

/// First byte value that is not a single-byte ASCII rune (`0x80`).
pub const RUNE_SELF: rune = 0x80;
/// Byte order mark code point (`U+FEFF`).
pub const RUNE_BOM: rune = 0xFEFF;
/// End-of-file sentinel rune (`-1`).
pub const RUNE_EOF: rune = -1;
/// Maximum number of bytes in a UTF-8 encoding.
pub const UTF_MAX: isize = 4;
/// Minimum UTF-16 surrogate code unit.
pub const SURROGATE_MIN: rune = 0xD800;
/// Maximum UTF-16 surrogate code unit.
pub const SURROGATE_MAX: rune = 0xDFFF;
/// Maximum high/leading surrogate code unit.
pub const SURROGATE_HIGH_MAX: rune = 0xDBFF;
/// Minimum low/trailing surrogate code unit.
pub const SURROGATE_LOW_MIN: rune = 0xDC00;
/// First byte prefix for a 1-byte sequence (`0b0000_0000`).
pub const T1: u8 = 0b0000_0000;
/// Continuation byte prefix (`0b1000_0000`).
pub const TX: u8 = 0b1000_0000;
/// First byte prefix for a 2-byte sequence (`0b1100_0000`).
pub const T2: u8 = 0b1100_0000;
/// First byte prefix for a 3-byte sequence (`0b1110_0000`).
pub const T3: u8 = 0b1110_0000;
/// First byte prefix for a 4-byte sequence (`0b1111_0000`).
pub const T4: u8 = 0b1111_0000;
/// First byte prefix for a 5-byte sequence (`0b1111_1000`).
pub const T5: u8 = 0b1111_1000;
/// Mask for continuation payload bits (`0b0011_1111`).
pub const MASKX: u8 = 0b0011_1111;
/// Mask for the payload bits of a 2-byte lead byte.
pub const MASK2: u8 = 0b0001_1111;
/// Mask for the payload bits of a 3-byte lead byte.
pub const MASK3: u8 = 0b0000_1111;
/// Mask for the payload bits of a 4-byte lead byte.
pub const MASK4: u8 = 0b0000_0111;
/// Maximum code point representable in 1 UTF-8 byte.
pub const RUNE1_MAX: rune = (1 << 7) - 1;
/// Maximum code point representable in 2 UTF-8 bytes.
pub const RUNE2_MAX: rune = (1 << 11) - 1;
/// Maximum code point representable in 3 UTF-8 bytes.
pub const RUNE3_MAX: rune = (1 << 16) - 1;
/// Default lowest continuation byte.
pub const LOCB: u8 = 0b1000_0000;
/// Default highest continuation byte.
pub const HICB: u8 = 0b1011_1111;

/// Inclusive byte range accepted for the next continuation byte.
struct Accept_Range {
    lo: u8,
    hi: u8,
}

/// Accepted continuation byte ranges indexed by a lead byte's table nibble.
const accept_ranges: [Accept_Range; 5] = [
    Accept_Range { lo: 0x80, hi: 0xBF },
    Accept_Range { lo: 0xA0, hi: 0xBF },
    Accept_Range { lo: 0x80, hi: 0x9F },
    Accept_Range { lo: 0x90, hi: 0xBF },
    Accept_Range { lo: 0x80, hi: 0x8F },
];

/// Lead-byte decode/accept table: low 3 bits hold size and high nibble indexes [`accept_ranges`]; values `>= 0xF0` mark ASCII or invalid lead bytes.
#[rustfmt::skip]
const accept_sizes: [u8; 256] = [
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

/// Encodes a rune as UTF-8, returning a 4-byte buffer and the used width.
/// Invalid code points and UTF-16 surrogates are replaced with [`RUNE_ERROR`] and encoded as the 3-byte replacement character.
pub fn encode_rune(c: rune) -> ([u8; 4], isize) {
    let mut r = c;
    let mut buf: [u8; 4] = [0; 4];
    let mut i = c as u32;
    let mask: u8 = 0x3F;

    if i < (1 << 7) {
        buf[0] = r as u8;
        return (buf, 1);
    }
    if i < (1 << 11) {
        buf[0] = 0xC0 | ((r >> 6) as u8);
        buf[1] = 0x80 | ((r as u8) & mask);
        return (buf, 2);
    }

    // Invalid or surrogate range.
    if i > 0x0010FFFF || (0xD800..=0xDFFF).contains(&i) {
        r = RUNE_ERROR;
        i = r as u32;
    }

    if i < (1 << 16) {
        buf[0] = 0xE0 | ((r >> 12) as u8);
        buf[1] = 0x80 | (((r >> 6) as u8) & mask);
        buf[2] = 0x80 | ((r as u8) & mask);
        return (buf, 3);
    }

    buf[0] = 0xF0 | ((r >> 18) as u8);
    buf[1] = 0x80 | (((r >> 12) as u8) & mask);
    buf[2] = 0x80 | (((r >> 6) as u8) & mask);
    buf[3] = 0x80 | ((r as u8) & mask);
    return (buf, 4);
}

/// Decodes the next UTF-8 rune from the beginning of a string.
/// On success returns the decoded rune and number of decoded bytes. An empty input returns `(RUNE_ERROR, 0)`; malformed input returns `(RUNE_ERROR, 1)`.
pub fn decode_rune(s: &str) -> (rune, isize) {
    return decode_rune_in_string(s);
}

/// Decodes the next UTF-8 rune from the beginning of a string.
pub fn decode_rune_in_string(s: &str) -> (rune, isize) {
    return decode_rune_in_bytes(s.as_bytes());
}

/// Decodes the next UTF-8 rune from the beginning of a byte buffer.
/// On success returns the decoded rune and number of decoded bytes. An empty input returns `(RUNE_ERROR, 0)`; malformed input returns `(RUNE_ERROR, 1)`.
pub fn decode_rune_in_bytes(s: &[u8]) -> (rune, isize) {
    let n = s.len() as isize;
    if n < 1 {
        return (RUNE_ERROR, 0);
    }
    let s0 = s[0];
    let x = accept_sizes[s0 as usize];
    if x >= 0xF0 {
        // NOTE(bill): Create 0x0000 or 0xffff mask from the high bit.
        let mask = ((x as i32) << 31) >> 31;
        return (((s[0] as i32) & !mask) | (RUNE_ERROR & mask), 1);
    }
    let sz = (x & 7) as isize;
    let accept = &accept_ranges[(x >> 4) as usize];
    if n < sz {
        return (RUNE_ERROR, 1);
    }
    let b1 = s[1];
    if b1 < accept.lo || accept.hi < b1 {
        return (RUNE_ERROR, 1);
    }
    if sz == 2 {
        return ((((s0 & MASK2) as i32) << 6) | ((b1 & MASKX) as i32), 2);
    }
    let b2 = s[2];
    if !(LOCB..=HICB).contains(&b2) {
        return (RUNE_ERROR, 1);
    }
    if sz == 3 {
        return (
            (((s0 & MASK3) as i32) << 12) | (((b1 & MASKX) as i32) << 6) | ((b2 & MASKX) as i32),
            3,
        );
    }
    let b3 = s[3];
    if !(LOCB..=HICB).contains(&b3) {
        return (RUNE_ERROR, 1);
    }
    return (
        (((s0 & MASK4) as i32) << 18)
            | (((b1 & MASKX) as i32) << 12)
            | (((b2 & MASKX) as i32) << 6)
            | ((b3 & MASKX) as i32),
        4,
    );
}

/// Converts a string to its runes.
pub fn string_to_runes(s: &str) -> Vec<rune> {
    let n = rune_count_in_string(s);
    let mut runes: Vec<rune> = Vec::with_capacity(n as usize);
    let mut offset: usize = 0;
    while offset < s.len() {
        let decoded = decode_rune_in_string(&s[offset..]);
        runes.push(decoded.0);
        offset += decoded.1 as usize;
    }
    return runes;
}

/// Converts runes to a UTF-8 string.
pub fn runes_to_string(runes: &[rune]) -> String {
    let mut byte_count: usize = 0;
    let mut i: usize = 0;
    while i < runes.len() {
        let encoded = encode_rune(runes[i]);
        byte_count += encoded.1 as usize;
        i += 1;
    }

    let mut bytes: Vec<u8> = Vec::with_capacity(byte_count);
    i = 0;
    while i < runes.len() {
        let encoded = encode_rune(runes[i]);
        let buf = encoded.0;
        let width = encoded.1 as usize;
        let mut j: usize = 0;
        while j < width {
            bytes.push(buf[j]);
            j += 1;
        }
        i += 1;
    }

    let s = match String::from_utf8(bytes) {
        Ok(value) => value,
        Err(_) => panic!("encoded runes must produce valid UTF-8"),
    };
    return s;
}

/// Decodes the last UTF-8 rune of a string.
/// Returns `(RUNE_ERROR, 0)` for an empty string and `(RUNE_ERROR, 1)` when the trailing bytes do not form one complete rune.
pub fn decode_last_rune(s: &str) -> (rune, isize) {
    return decode_last_rune_in_string(s);
}

/// Decodes the last UTF-8 rune of a string.
pub fn decode_last_rune_in_string(s: &str) -> (rune, isize) {
    return decode_last_rune_in_bytes(s.as_bytes());
}

/// Decodes the last UTF-8 rune of a byte buffer.
pub fn decode_last_rune_in_bytes(s: &[u8]) -> (rune, isize) {
    let end = s.len() as isize;
    let mut start: isize;
    if end == 0 {
        return (RUNE_ERROR, 0);
    }
    start = end - 1;
    let r0 = s[start as usize] as rune;
    if r0 < RUNE_SELF {
        return (r0, 1);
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
    let decoded = decode_rune_in_bytes(&s[start as usize..end as usize]);
    let r = decoded.0;
    let size = decoded.1;
    if start + size != end {
        return (RUNE_ERROR, 1);
    }
    return (r, size);
}

/// Returns the rune at code-point position `pos` in `s`, or [`RUNE_ERROR`].
pub fn rune_at_pos(s: &str, pos: isize) -> rune {
    if pos < 0 {
        return RUNE_ERROR;
    }

    let bytes = s.as_bytes();
    let mut i: isize = 0;
    let mut offset: usize = 0;
    while offset < bytes.len() {
        let decoded = decode_rune_in_bytes(&bytes[offset..]);
        if i == pos {
            return decoded.0;
        }
        i += 1;
        offset += decoded.1 as usize;
    }
    return RUNE_ERROR;
}

/// Returns the substring for the rune at code-point position `pos` in `s`.
/// Returns an empty string when `pos < 0` or out of range.
pub fn rune_string_at_pos(s: &str, pos: isize) -> &str {
    if pos < 0 {
        return "";
    }

    let bytes = s.as_bytes();
    let mut i: isize = 0;
    let mut offset: usize = 0;
    while offset < bytes.len() {
        let decoded = decode_rune_in_bytes(&bytes[offset..]);
        if i == pos {
            let width = rune_size(decoded.0) as usize;
            return &s[offset..offset + width];
        }
        i += 1;
        offset += decoded.1 as usize;
    }
    return "";
}

/// Returns the rune beginning at byte offset `byte_index` in `s`.
pub fn rune_at(s: &str, byte_index: isize) -> rune {
    let decoded = decode_rune_in_string(&s[byte_index as usize..]);
    return decoded.0;
}

/// Returns the byte position of the rune at code-point position `pos` in `s[start..]`, or `-1` if it runs out of the string.
pub fn rune_offset(s: &str, pos: isize, start: isize) -> isize {
    if pos < 0 {
        return -1;
    }

    let bytes = s.as_bytes();
    let slice = &bytes[start as usize..];
    let mut i: isize = 0;
    let mut offset: usize = 0;
    while offset < slice.len() {
        if i == pos {
            return offset as isize + start;
        }
        let decoded = decode_rune_in_bytes(&slice[offset..]);
        i += 1;
        offset += decoded.1 as usize;
    }
    return -1;
}

/// Reports whether `r` is a valid Unicode scalar value.
pub fn valid_rune(r: rune) -> bool {
    if r < 0 {
        return false;
    }
    if (SURROGATE_MIN..=SURROGATE_MAX).contains(&r) {
        return false;
    }
    if r > MAX_RUNE {
        return false;
    }
    return true;
}

/// Reports whether `s` is valid UTF-8.
pub fn valid_string(s: &str) -> bool {
    return valid_string_in_bytes(s.as_bytes());
}

/// Reports whether the byte slice `s` is valid UTF-8.
pub fn valid_string_in_bytes(s: &[u8]) -> bool {
    let n = s.len();
    let mut i: usize = 0;
    while i < n {
        let si = s[i];
        if si < 0x80 {
            // ASCII.
            i += 1;
            continue;
        }
        let x = accept_sizes[si as usize];
        if x == 0xF1 {
            return false;
        }
        let size = (x & 7) as usize;
        if i + size > n {
            return false;
        }
        let ar = &accept_ranges[(x >> 4) as usize];
        let b = s[i + 1];
        if b < ar.lo || ar.hi < b {
            return false;
        } else if size == 2 {
            // Okay.
        } else {
            let c = s[i + 2];
            if !(0x80..=0xBF).contains(&c) {
                return false;
            } else if size == 3 {
                // Okay.
            } else {
                let d = s[i + 3];
                if !(0x80..=0xBF).contains(&d) {
                    return false;
                }
            }
        }
        i += size;
    }
    return true;
}

/// Reports whether `b` starts a UTF-8 rune (is not a continuation byte).
pub fn rune_start(b: u8) -> bool {
    return b & 0xC0 != 0x80;
}

/// Counts runes in a string.
pub fn rune_count(s: &str) -> isize {
    return rune_count_in_string(s);
}

/// Counts runes in a string.
pub fn rune_count_in_string(s: &str) -> isize {
    return rune_count_in_bytes(s.as_bytes());
}

/// Counts runes in a byte buffer, counting each malformed byte as one rune.
pub fn rune_count_in_bytes(s: &[u8]) -> isize {
    let mut count: isize = 0;
    let n = s.len();
    let mut i: usize = 0;

    while i < n {
        let si = s[i];
        if si < 0x80 {
            // ASCII.
            i += 1;
            count += 1;
            continue;
        }
        let x = accept_sizes[si as usize];
        if x == 0xF1 {
            i += 1;
            count += 1;
            continue;
        }
        let mut size = (x & 7) as usize;
        if i + size > n {
            i += 1;
            count += 1;
            continue;
        }
        let ar = &accept_ranges[(x >> 4) as usize];
        let b = s[i + 1];
        if b < ar.lo || ar.hi < b {
            size = 1;
        } else if size == 2 {
            // Okay.
        } else {
            let c = s[i + 2];
            if !(0x80..=0xBF).contains(&c) {
                size = 1;
            } else if size == 3 {
                // Okay.
            } else {
                let d = s[i + 3];
                if !(0x80..=0xBF).contains(&d) {
                    size = 1;
                }
            }
        }
        i += size;
        count += 1;
    }
    return count;
}

/// Returns the UTF-8 byte width of a rune, or `-1` if it is invalid.
/// Surrogates, negative values, and values above [`MAX_RUNE`] return `-1`.
pub fn rune_size(r: rune) -> isize {
    if r < 0 {
        return -1;
    }
    if r < (1 << 7) {
        return 1;
    }
    if r < (1 << 11) {
        return 2;
    }
    if (SURROGATE_MIN..=SURROGATE_MAX).contains(&r) {
        return -1;
    }
    if r < (1 << 16) {
        return 3;
    }
    if r <= MAX_RUNE {
        return 4;
    }
    return -1;
}

/// Reports whether `b` starts with a complete UTF-8 rune or an invalid byte.
pub fn full_rune(s: &str) -> bool {
    return full_rune_in_string(s);
}

/// Reports whether the bytes in `b` begin with a full UTF-8 rune.
/// An invalid encoding counts as a full rune because it converts to a one-byte error rune.
pub fn full_rune_in_bytes(b: &[u8]) -> bool {
    let n = b.len();
    if n == 0 {
        return false;
    }
    let x = accept_sizes[b[0] as usize];
    if n >= (x & 7) as usize {
        return true;
    }
    let accept = &accept_ranges[(x >> 4) as usize];
    if (n > 1 && (b[1] < accept.lo || accept.hi < b[1]))
        || (n > 2 && !(LOCB..=HICB).contains(&b[2]))
    {
        return true;
    }
    return false;
}

/// Reports whether the bytes in `s` begin with a full UTF-8 rune.
/// An invalid encoding counts as a full rune because it converts to a one-byte error rune.
pub fn full_rune_in_string(s: &str) -> bool {
    return full_rune_in_bytes(s.as_bytes());
}

/// One decoded grapheme cluster, borrowing its text slice from the source.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Grapheme<'a> {
    /// The text of the grapheme, a slice of the string it was decoded from.
    pub text: &'a str,
    /// Byte offset of the first rune in the source string.
    pub byte_index: isize,
    /// Rune offset of the first rune in the source string.
    pub rune_index: isize,
    /// Display width of this grapheme in monospace cells.
    pub width: isize,
}

/// The active grapheme-cluster rule sequence tracked by the iterator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grapheme_Cluster_Sequence {
    /// No special multi-rune sequence is active.
    None,
    /// An Indic conjunct-break sequence (GB9c) is active.
    Indic,
    /// An emoji ZWJ/pictographic sequence (GB11) is active.
    Emoji,
    /// A regional-indicator flag sequence (GB12/GB13) is active.
    Regional,
}

/// Stateful grapheme-cluster iterator over a UTF-8 string.
/// Construct it with [`decode_grapheme_iterator_make`] and step it with [`decode_grapheme_iterate`].
#[derive(Clone, Debug)]
pub struct Grapheme_Iterator<'a> {
    /// The complete input string being iterated.
    pub str: &'a str,
    /// Current byte offset in `str`.
    pub curr_offset: isize,
    /// Number of graphemes emitted so far.
    pub grapheme_count: isize,
    /// Number of runes consumed so far.
    pub rune_count: isize,
    /// Total display width of emitted graphemes in monospace cells.
    pub width: isize,
    /// The previously consumed rune.
    pub last_rune: rune,
    /// Whether the previous control rune forces a break before this rune.
    pub last_rune_breaks_forward: bool,
    /// Last grapheme count already opened into `current_grapheme`.
    pub last_grapheme_count: isize,
    /// Whether the next rune bypasses normal rule processing.
    pub bypass_next_rune: bool,
    /// Count of consecutive regional indicators in the current sequence.
    pub regional_indicator_counter: isize,
    /// Current grapheme rule sequence state.
    pub current_sequence: Grapheme_Cluster_Sequence,
    /// Whether the current rune continues the active rule sequence.
    pub continue_sequence: bool,
    /// The grapheme cluster currently being accumulated.
    pub current_grapheme: Grapheme<'a>,
    /// Whether `current_grapheme` has started and awaits flushing.
    pub continue_grapheme: bool,
    /// Accumulated display width of the current cluster (maximum rune width).
    pub current_cluster_width: isize,
    /// Number of regional indicators in the current cluster.
    pub current_cluster_ri_count: isize,
}

/// Counts graphemes, runes, and total display width in a UTF-8 string.
/// Returns `(graphemes, runes, width)`, where `width` is measured in monospace cells.
pub fn grapheme_count(str: &str) -> (isize, isize, isize) {
    let mut it = decode_grapheme_iterator_make(str);
    loop {
        let result = decode_grapheme_iterate(&mut it);
        if !result.2 {
            break;
        }
    }
    let graphemes = it.grapheme_count;
    let runes = it.rune_count;
    let width = it.width;
    return (graphemes, runes, width);
}

/// Returns `(graphemes, grapheme_count, rune_count, width)`.
pub fn decode_grapheme_clusters(str: &str) -> (Vec<Grapheme<'_>>, isize, isize, isize) {
    return decode_grapheme_clusters_tracked(str, true);
}

/// Decodes all grapheme clusters in a UTF-8 string with optional per-cluster tracking.
/// Returns `(graphemes, grapheme_count, rune_count, width)`.
pub fn decode_grapheme_clusters_tracked(
    str: &str,
    track_graphemes: bool,
) -> (Vec<Grapheme<'_>>, isize, isize, isize) {
    // Every grapheme consumes at least one byte, so the input byte length is a safe upper bound when tracking is enabled.
    let mut graphemes: Vec<Grapheme> = if track_graphemes {
        Vec::with_capacity(str.len())
    } else {
        Vec::new()
    };

    let mut it = decode_grapheme_iterator_make(str);
    loop {
        let result = decode_grapheme_iterate(&mut it);
        let grapheme = result.1;
        let ok = result.2;
        if !ok {
            break;
        }
        if track_graphemes {
            graphemes.push(grapheme);
        }
    }

    return (graphemes, it.grapheme_count, it.rune_count, it.width);
}

/// Creates a grapheme-cluster iterator for `str`.
pub fn decode_grapheme_iterator_make(str: &str) -> Grapheme_Iterator<'_> {
    return Grapheme_Iterator {
        str,
        curr_offset: 0,
        grapheme_count: 0,
        rune_count: 0,
        width: 0,
        last_rune: 0,
        last_rune_breaks_forward: false,
        last_grapheme_count: 0,
        bypass_next_rune: false,
        regional_indicator_counter: 0,
        current_sequence: Grapheme_Cluster_Sequence::None,
        continue_sequence: false,
        current_grapheme: Grapheme {
            text: "",
            byte_index: 0,
            rune_index: 0,
            width: 0,
        },
        continue_grapheme: false,
        current_cluster_width: 0,
        current_cluster_ri_count: 0,
    };
}

/// Applies the forward grapheme-boundary rules for one decoded rune.
fn grapheme_process_rune(it: &mut Grapheme_Iterator<'_>, this_rune: rune) {
    // "Do not break between a CR and LF. Otherwise, break before and after controls."
    // GB3:                 CR   x   LF GB4: (Control | CR | LF)  / GB5:                      /  (Control | CR | LF)
    if this_rune == 0x0A && it.last_rune == 0x0D {
        it.last_rune_breaks_forward = false;
        it.bypass_next_rune = false;
        return;
    }

    if is_control(this_rune) {
        it.grapheme_count += 1;
        it.last_rune_breaks_forward = true;
        it.bypass_next_rune = true;
        return;
    }

    // (This check is for rules that work forwards, instead of backwards.)
    if it.bypass_next_rune {
        if it.last_rune_breaks_forward {
            it.grapheme_count += 1;
            it.last_rune_breaks_forward = false;
        }

        it.bypass_next_rune = false;
        return;
    }

    // (Optimization 1: Prevent low runes from proceeding further.)
    // * 0xA9 and 0xAE are in the Extended_Pictographic range, which is checked later in GB11.
    if this_rune != 0xA9 && this_rune != 0xAE && this_rune <= 0x2FF {
        it.grapheme_count += 1;
        return;
    }

    // (Optimization 2: Check if the rune is in the Hangul space before getting specific.)
    if (0x1100..=0xD7FB).contains(&this_rune) {
        // "Do not break Hangul syllable sequences."
        // GB6:        L   x  (L | V | LV | LVT) GB7:  (LV | V)  x  (V | T) GB8: (LVT | T)  x   T
        if is_hangul_syllable_leading(this_rune)
            || is_hangul_syllable_lv(this_rune)
            || is_hangul_syllable_lvt(this_rune)
        {
            if !is_hangul_syllable_leading(it.last_rune) {
                it.grapheme_count += 1;
            }
            return;
        }

        if is_hangul_syllable_vowel(this_rune) {
            if is_hangul_syllable_leading(it.last_rune)
                || is_hangul_syllable_vowel(it.last_rune)
                || is_hangul_syllable_lv(it.last_rune)
            {
                return;
            }
            it.grapheme_count += 1;
            return;
        }

        if is_hangul_syllable_trailing(this_rune) {
            if is_hangul_syllable_trailing(it.last_rune)
                || is_hangul_syllable_lvt(it.last_rune)
                || is_hangul_syllable_lv(it.last_rune)
                || is_hangul_syllable_vowel(it.last_rune)
            {
                return;
            }
            it.grapheme_count += 1;
            return;
        }
    }

    // "Do not break before extending characters or ZWJ."
    // GB9:         x (Extend | ZWJ)
    if this_rune == ZERO_WIDTH_JOINER {
        it.continue_sequence = true;
        return;
    }

    if is_gcb_extend_class(this_rune) {
        // (Support for GB9c.)
        if it.current_sequence == Grapheme_Cluster_Sequence::Indic {
            if is_indic_conjunct_break_extend(this_rune)
                && (is_indic_conjunct_break_linker(it.last_rune)
                    || is_indic_conjunct_break_consonant(it.last_rune))
            {
                it.continue_sequence = true;
                return;
            }

            if is_indic_conjunct_break_linker(this_rune)
                && (is_indic_conjunct_break_linker(it.last_rune)
                    || is_indic_conjunct_break_extend(it.last_rune)
                    || is_indic_conjunct_break_consonant(it.last_rune))
            {
                it.continue_sequence = true;
                return;
            }

            return;
        }

        // (Support for GB11.)
        if it.current_sequence == Grapheme_Cluster_Sequence::Emoji
            && (is_gcb_extend_class(it.last_rune) || is_emoji_extended_pictographic(it.last_rune))
        {
            it.continue_sequence = true;
        }

        return;
    }

    // _The GB9a and GB9b rules only apply to extended grapheme clusters:_ "Do not break before SpacingMarks, or after Prepend characters."
    // GB9a:          x  SpacingMark GB9b: Prepend  x
    if is_spacing_mark(this_rune) {
        return;
    }

    if is_gcb_prepend_class(this_rune) {
        it.grapheme_count += 1;
        it.bypass_next_rune = true;
        return;
    }

    // _The GB9c rule only applies to extended grapheme clusters:_ "Do not break within certain combinations with Indic_Conjunct_Break (InCB)=Linker."
    // GB9c: \p{InCB=Consonant} [ \p{InCB=Extend} \p{InCB=Linker} ]* \p{InCB=Linker} [ \p{InCB=Extend} \p{InCB=Linker} ]*  x  \p{InCB=Consonant}
    if is_indic_conjunct_break_consonant(this_rune) {
        if it.current_sequence == Grapheme_Cluster_Sequence::Indic {
            if it.last_rune == ZERO_WIDTH_JOINER || is_indic_conjunct_break_linker(it.last_rune) {
                it.continue_sequence = true;
            } else {
                it.grapheme_count += 1;
            }
        } else {
            it.grapheme_count += 1;
            it.current_sequence = Grapheme_Cluster_Sequence::Indic;
            it.continue_sequence = true;
        }
        return;
    }

    if is_indic_conjunct_break_extend(this_rune) {
        if it.current_sequence == Grapheme_Cluster_Sequence::Indic {
            if is_indic_conjunct_break_consonant(it.last_rune)
                || is_indic_conjunct_break_linker(it.last_rune)
            {
                it.continue_sequence = true;
            } else {
                it.grapheme_count += 1;
            }
        }
        return;
    }

    if is_indic_conjunct_break_linker(this_rune) {
        if it.current_sequence == Grapheme_Cluster_Sequence::Indic {
            if is_indic_conjunct_break_extend(it.last_rune)
                || is_indic_conjunct_break_linker(it.last_rune)
            {
                it.continue_sequence = true;
            } else {
                it.grapheme_count += 1;
            }
        }
        return;
    }

    // (Curiously, there is no GB10.)

    // "Do not break within emoji modifier sequences or emoji zwj sequences."
    // GB11: \p{Extended_Pictographic} Extend* ZWJ  x  \p{Extended_Pictographic}
    if is_emoji_extended_pictographic(this_rune) {
        if it.current_sequence != Grapheme_Cluster_Sequence::Emoji
            || it.last_rune != ZERO_WIDTH_JOINER
        {
            it.grapheme_count += 1;
        }
        it.current_sequence = Grapheme_Cluster_Sequence::Emoji;
        it.continue_sequence = true;
        return;
    }

    // "Do not break within emoji flag sequences. That is, do not break between regional indicator (RI) symbols if there is an odd number of RI characters before the break point."
    // GB12:   sot (RI RI)* RI  x  RI GB13: [^RI] (RI RI)* RI  x  RI
    if is_regional_indicator(this_rune) {
        if (it.regional_indicator_counter & 1) == 0 {
            it.grapheme_count += 1;
        }

        it.current_sequence = Grapheme_Cluster_Sequence::Regional;
        it.continue_sequence = true;
        it.regional_indicator_counter += 1;
        return;
    }

    // "Otherwise, break everywhere."
    // GB999: Any / Any
    it.grapheme_count += 1;
    return;
}

/// Returns the next `(text, grapheme, ok)` triple from a grapheme iterator.
/// Yields one grapheme per call while `ok` is `true`. When the iterator is exhausted, returns `("", default_grapheme, false)`.
pub fn decode_grapheme_iterate<'a>(
    it: &mut Grapheme_Iterator<'a>,
) -> (&'a str, Grapheme<'a>, bool) {
    let source: &'a str = it.str;
    let mut text: &'a str = "";
    let mut grapheme: Grapheme<'a> = Grapheme {
        text: "",
        byte_index: 0,
        rune_index: 0,
        width: 0,
    };
    let mut ok = false;

    while it.curr_offset < source.len() as isize {
        if ok {
            return (text, grapheme, ok);
        }

        let slice = &source[it.curr_offset as usize..];
        let decoded = decode_rune_in_string(slice);
        let this_rune = decoded.0;
        let this_rune_width = decoded.1;
        let byte_index = it.curr_offset;
        it.curr_offset += this_rune_width;

        grapheme_process_rune(it, this_rune);

        if it.rune_count == 0 && it.grapheme_count == 0 {
            it.grapheme_count += 1;
        }

        let normalized_width = normalized_east_asian_width(this_rune);

        if it.grapheme_count > it.last_grapheme_count {
            // New cluster is starting: close out the previous one first.
            if it.continue_grapheme {
                // Completed regional indicator pair rendered as one 2-cell flag in terminals, even though each RI letter is individually EAW Neutral.
                if it.current_cluster_ri_count == 2 && it.current_cluster_width < 2 {
                    it.current_cluster_width = 2;
                }
                it.width += it.current_cluster_width;
                let mut flushed = it.current_grapheme;
                flushed.text =
                    &source[it.current_grapheme.byte_index as usize..byte_index as usize];
                flushed.width = it.current_cluster_width;
                grapheme = flushed;
                text = flushed.text;
                ok = true;
            }

            it.current_grapheme = Grapheme {
                text: "",
                byte_index,
                rune_index: it.rune_count,
                width: 0,
            };
            it.continue_grapheme = true;
            it.last_grapheme_count = it.grapheme_count;

            it.current_cluster_width = normalized_width;
            it.current_cluster_ri_count = if is_regional_indicator(this_rune) {
                1
            } else {
                0
            };
        } else {
            // Continuation rune: fold its width in instead of dropping it.
            if normalized_width > it.current_cluster_width {
                it.current_cluster_width = normalized_width;
            }
            if is_regional_indicator(this_rune) {
                it.current_cluster_ri_count += 1;
            }
        }

        it.last_rune = this_rune;
        it.rune_count += 1;

        if !it.continue_sequence {
            it.current_sequence = Grapheme_Cluster_Sequence::None;
            it.regional_indicator_counter = 0;
        }
        it.continue_sequence = false;
    }

    // Flush the remaining grapheme - the loop only flushes when a new grapheme is encountered.
    if !ok && it.continue_grapheme {
        if it.current_cluster_ri_count == 2 && it.current_cluster_width < 2 {
            it.current_cluster_width = 2;
        }
        it.width += it.current_cluster_width;
        let mut flushed = it.current_grapheme;
        flushed.text = &source[it.current_grapheme.byte_index as usize..];
        flushed.width = it.current_cluster_width;
        grapheme = flushed;
        text = flushed.text;
        ok = true;
        it.continue_grapheme = false;
    }

    return (text, grapheme, ok);
}
