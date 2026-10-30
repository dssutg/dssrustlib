// String manipulation routines.
//
// Port of `utils/string.odin`. Port adaptations:
// - Odin string slicing (byte windows over possibly invalid UTF-8) maps onto
//   `str` slicing; windows that would split a character can never be
//   case-fold-equal to a valid substring, so boundary checks stand in for the
//   invalid-rune handling of `core:utf8`.
// - `unicode.to_upper`/`to_lower`/`simple_fold` are mirrored below with the
//   one-rune simple case mappings of `core:unicode` (multi-rune expansions map
//   the rune to itself, exactly like Go's `unicode.ToUpper`/`ToLower`).
// - The case-folding equivalence of two runes is decided by folding both to
//   their orbit pivot, which reproduces `core:unicode.simple_fold` cycling.
// - `capitalized` results are returned as owned `String`; the trimming/folding
//   helpers returning Odin substrings return `&str` views.

// capitalize_string returns the string with the first character in uppercase.
// If the string is empty, it returns the empty string.
// The returned string must be deleted with delete() by the caller.
pub fn capitalize_string(s: &str) -> String {
    change_first_rune_in_string(s, rune_to_upper)
}

// uncapitalize_string returns the string with the first character in lowercase.
// If the string is empty, it returns the empty string.
// The returned string must be deleted with delete() by the caller.
pub fn uncapitalize_string(s: &str) -> String {
    change_first_rune_in_string(s, rune_to_lower)
}

// string_has_leading_whitespace reports whether s begins with a Unicode whitespace rune.
pub fn string_has_leading_whitespace(s: &str) -> bool {
    string_has_leading_rune_proc(s, |r| r.is_whitespace())
}

// string_has_trailing_whitespace reports whether s ends with a Unicode whitespace rune.
pub fn string_has_trailing_whitespace(s: &str) -> bool {
    string_has_trailing_rune_proc(s, |r| r.is_whitespace())
}

// string_has_whitespace reports whether s has a Unicode whitespace rune.
pub fn string_has_whitespace(s: &str) -> bool {
    string_has_any_rune_proc(s, |r| r.is_whitespace())
}

pub fn change_first_rune_in_string(s: &str, f: impl Fn(char) -> char) -> String {
    let n = s.len();

    if n == 0 {
        return String::new();
    }

    let (first_rune, first_rune_len) = decode_rune_in_string(s);
    let new_rune = f(first_rune);
    let rest = &s[first_rune_len..];

    let mut new_s = String::with_capacity(new_rune.len_utf8() + rest.len());
    new_s.push(new_rune);
    new_s.push_str(rest);

    new_s
}

pub fn string_has_leading_rune_proc(s: &str, f: impl Fn(char) -> bool) -> bool {
    if s == "" {
        return false;
    }
    let (r, _) = decode_rune_in_string(s);
    f(r)
}

pub fn string_has_trailing_rune_proc(s: &str, f: impl Fn(char) -> bool) -> bool {
    if s == "" {
        return false;
    }
    let (r, _) = decode_last_rune_in_string(s);
    f(r)
}

pub fn string_has_any_rune_proc(s: &str, f: impl Fn(char) -> bool) -> bool {
    for r in s.chars() {
        if f(r) {
            return true;
        }
    }
    false
}

// string_contains_fold reports whether substr is within s ignoring
// case-sensitivity. Both s and substr are interpreted as UTF-8 strings.
// Characters are equal under simple Unicode case-folding, which is a
// more general form of case-insensitivity.
pub fn string_contains_fold(s: &str, substr: &str) -> bool {
    if substr == "" {
        return true;
    }
    let (n, m) = (s.len(), substr.len());
    if n < m {
        return false;
    }
    for i in 0..=n - m {
        // Byte windows that split a character cannot equal a valid substring
        // under simple folding, so only boundary-aligned windows are compared.
        if s.is_char_boundary(i) && s.is_char_boundary(i + m) && equal_fold(&s[i..i + m], substr) {
            return true;
        }
    }
    false
}

// core:strings.equal_fold: compares rune by rune, treating runes as equal when
// they belong to the same simple case-fold orbit.
pub fn equal_fold(u: &str, v: &str) -> bool {
    let mut s = u.chars();
    let mut t = v.chars();
    loop {
        let (sr, tr) = match (s.next(), t.next()) {
            (Some(sr), Some(tr)) => (sr, tr),
            (None, None) => return true,
            _ => return false, // one string exhausted before the other
        };

        if tr == sr {
            // easy case
            continue;
        }

        // fold_pivot maps both runes to the lowercase member of their
        // orbit, which decides orbit membership like core:unicode.simple_fold.
        if fold_pivot(sr) != fold_pivot(tr) {
            return false;
        }
        continue;
    }
}

// fold_pivot returns the pivot rune of the rune's simple case-fold orbit: the
// lowercase form of the (single-rune) uppercase equivalent. Every orbit
// contains exactly one lowercase rune; runes without one-rune case mappings
// (like 'ß') are their own pivot, matching core:unicode.simple_fold.
fn fold_pivot(c: char) -> char {
    rune_to_lower(rune_to_upper(c))
}

// rune_to_upper mirrors core:unicode.to_upper: the one-rune simple uppercase
// mapping; characters whose uppercase is a multi-rune expansion (e.g. 'ß')
// map to themselves, as in Go's unicode.ToUpper.
pub fn rune_to_upper(c: char) -> char {
    let mut it = c.to_uppercase();
    let first = it.next().unwrap_or(c);
    if it.next().is_none() {
        first
    } else {
        c
    }
}

// rune_to_lower mirrors core:unicode.to_lower, including its single-rune
// lowercasing of 'İ' (U+0130) to 'i' as in Go's unicode.ToLower.
pub fn rune_to_lower(c: char) -> char {
    if c == '\u{0130}' {
        return 'i';
    }
    let mut it = c.to_lowercase();
    let first = it.next().unwrap_or(c);
    if it.next().is_none() {
        first
    } else {
        c
    }
}

// RUNE_SELF mirrors utf8.RUNE_SELF: bytes below it are ASCII.
const RUNE_SELF: u32 = 0x80;

// decode_rune_in_string decodes the first UTF-8 rune of s; on a valid `str`
// this always succeeds.
fn decode_rune_in_string(s: &str) -> (char, usize) {
    let r = s.chars().next().unwrap_or('\u{FFFD}');
    (r, r.len_utf8())
}

// decode_last_rune_in_string decodes the last UTF-8 rune of s.
fn decode_last_rune_in_string(s: &str) -> (char, usize) {
    let n = s.len();
    if n == 0 {
        return ('\u{FFFD}', 0);
    }
    // Back up over the continuation bytes of the last rune.
    let mut i = n - 1;
    while !s.is_char_boundary(i) {
        i -= 1;
    }
    let r = s[i..].chars().next().unwrap_or('\u{FFFD}');
    (r, n - i)
}

// unicode_to_1251_partial maps a Unicode code point to its Windows-1251 byte.
// Zero values denote characters that have no Windows-1251 representation.
//
// The Odin sparse array literal is kept as the verbatim (index, byte) pair
// table below; all other entries are the zero value.
const UNICODE_TO_1251_PAIRS: [(u32, u8); 127] = [
    (0x00A0, 160),
    (0x00A4, 164),
    (0x00A6, 166),
    (0x00A7, 167),
    (0x00A9, 169),
    (0x00AB, 171),
    (0x00AC, 172),
    (0x00AD, 173),
    (0x00AE, 174),
    (0x00B0, 176),
    (0x00B1, 177),
    (0x00B5, 181),
    (0x00B6, 182),
    (0x00B7, 183),
    (0x00BB, 187),
    (0x0401, 168),
    (0x0402, 128),
    (0x0403, 129),
    (0x0404, 170),
    (0x0405, 189),
    (0x0406, 178),
    (0x0407, 175),
    (0x0408, 163),
    (0x0409, 138),
    (0x040A, 140),
    (0x040B, 142),
    (0x040C, 141),
    (0x040E, 161),
    (0x040F, 143),
    (0x0410, 192),
    (0x0411, 193),
    (0x0412, 194),
    (0x0413, 195),
    (0x0414, 196),
    (0x0415, 197),
    (0x0416, 198),
    (0x0417, 199),
    (0x0418, 200),
    (0x0419, 201),
    (0x041A, 202),
    (0x041B, 203),
    (0x041C, 204),
    (0x041D, 205),
    (0x041E, 206),
    (0x041F, 207),
    (0x0420, 208),
    (0x0421, 209),
    (0x0422, 210),
    (0x0423, 211),
    (0x0424, 212),
    (0x0425, 213),
    (0x0426, 214),
    (0x0427, 215),
    (0x0428, 216),
    (0x0429, 217),
    (0x042A, 218),
    (0x042B, 219),
    (0x042C, 220),
    (0x042D, 221),
    (0x042E, 222),
    (0x042F, 223),
    (0x0430, 224),
    (0x0431, 225),
    (0x0432, 226),
    (0x0433, 227),
    (0x0434, 228),
    (0x0435, 229),
    (0x0436, 230),
    (0x0437, 231),
    (0x0438, 232),
    (0x0439, 233),
    (0x043A, 234),
    (0x043B, 235),
    (0x043C, 236),
    (0x043D, 237),
    (0x043E, 238),
    (0x043F, 239),
    (0x0440, 240),
    (0x0441, 241),
    (0x0442, 242),
    (0x0443, 243),
    (0x0444, 244),
    (0x0445, 245),
    (0x0446, 246),
    (0x0447, 247),
    (0x0448, 248),
    (0x0449, 249),
    (0x044A, 250),
    (0x044B, 251),
    (0x044C, 252),
    (0x044D, 253),
    (0x044E, 254),
    (0x044F, 255),
    (0x0451, 184),
    (0x0452, 144),
    (0x0453, 131),
    (0x0454, 186),
    (0x0455, 190),
    (0x0456, 179),
    (0x0457, 191),
    (0x0458, 188),
    (0x0459, 154),
    (0x045A, 156),
    (0x045B, 158),
    (0x045C, 157),
    (0x045E, 162),
    (0x045F, 159),
    (0x0490, 165),
    (0x0491, 180),
    (0x2013, 150),
    (0x2014, 151),
    (0x2018, 145),
    (0x2019, 146),
    (0x201A, 130),
    (0x201C, 147),
    (0x201D, 148),
    (0x201E, 132),
    (0x2020, 134),
    (0x2021, 135),
    (0x2022, 149),
    (0x2026, 133),
    (0x2030, 137),
    (0x2039, 139),
    (0x203A, 155),
    (0x20AC, 136),
    (0x2116, 185),
    (0x2122, 153),
];

// The expanded table form of UNICODE_TO_1251_PAIRS ([0x2122 + 1]byte).
const UNICODE_TO_1251_PARTIAL: [u8; 0x2122 + 1] = build_unicode_to_1251_partial();

const fn build_unicode_to_1251_partial() -> [u8; 0x2122 + 1] {
    let mut table = [0u8; 0x2122 + 1];
    let mut i = 0;
    while i < UNICODE_TO_1251_PAIRS.len() {
        table[UNICODE_TO_1251_PAIRS[i].0 as usize] = UNICODE_TO_1251_PAIRS[i].1;
        i += 1;
    }
    table
}

// win_1251_to_unicode maps a Windows-1251 byte offset (byte - 128) to its
// Unicode code point.
const WIN_1251_TO_UNICODE: [u16; 128] = [
    0x0402, 0x0403, 0x201A, 0x0453, 0x201E, 0x2026, 0x2020, 0x2021, 0x20AC, 0x2030, 0x0409, 0x2039,
    0x040A, 0x040C, 0x040B, 0x040F, 0x0452, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014,
    0x0000, 0x2122, 0x0459, 0x203A, 0x045A, 0x045C, 0x045B, 0x045F, 0x00A0, 0x040E, 0x045E, 0x0408,
    0x00A4, 0x0490, 0x00A6, 0x00A7, 0x0401, 0x00A9, 0x0404, 0x00AB, 0x00AC, 0x00AD, 0x00AE, 0x0407,
    0x00B0, 0x00B1, 0x0406, 0x0456, 0x0491, 0x00B5, 0x00B6, 0x00B7, 0x0451, 0x2116, 0x0454, 0x00BB,
    0x0458, 0x0405, 0x0455, 0x0457, 0x0410, 0x0411, 0x0412, 0x0413, 0x0414, 0x0415, 0x0416, 0x0417,
    0x0418, 0x0419, 0x041A, 0x041B, 0x041C, 0x041D, 0x041E, 0x041F, 0x0420, 0x0421, 0x0422, 0x0423,
    0x0424, 0x0425, 0x0426, 0x0427, 0x0428, 0x0429, 0x042A, 0x042B, 0x042C, 0x042D, 0x042E, 0x042F,
    0x0430, 0x0431, 0x0432, 0x0433, 0x0434, 0x0435, 0x0436, 0x0437, 0x0438, 0x0439, 0x043A, 0x043B,
    0x043C, 0x043D, 0x043E, 0x043F, 0x0440, 0x0441, 0x0442, 0x0443, 0x0444, 0x0445, 0x0446, 0x0447,
    0x0448, 0x0449, 0x044A, 0x044B, 0x044C, 0x044D, 0x044E, 0x044F,
];

// utf8_to_win1251_soft returns the slice of bytes in Windows-1251 encoding
// converted from UTF-8 string. Invalid characters are ignored and not
// added to the result bytes.
// The returned slice must be deleted with delete() by the caller.
pub fn utf8_to_win1251_soft(s: &str) -> Vec<u8> {
    // Windows-1251 always takes less bytes than UTF-8 so
    // we can preallocate the buffer to the max possible size.
    let mut b: Vec<u8> = Vec::with_capacity(s.len());

    for c in s.chars() {
        // Ignore invalid runes.
        if (c as i32) < 0 {
            continue;
        }

        // Fast path for ASCII.
        if (c as u32) <= 127 {
            b.push(c as u8);
            continue;
        }

        // If greater than the maximum character in the table.
        if (c as u32) >= UNICODE_TO_1251_PARTIAL.len() as u32 {
            continue;
        }

        // Look up the value in the table.
        let c1251 = UNICODE_TO_1251_PARTIAL[c as usize];
        if c1251 != 0 {
            b.push(c1251);
        }
    }

    b
}

// win1251_to_string_soft returns the UTF-8 encoded string converted from
// NUL-terminated slice of bytes in Windows-1251 encoding. Invalid
// characters are ignored and not added to the result bytes.
// The returned string must be deleted with delete() by the caller.
pub fn win1251_to_string_soft(b: &[u8]) -> String {
    // Preallocate for UCS-2 (BMP characters).
    let mut sb = String::with_capacity(b.len() * 2);

    for &c in b {
        if c == 0 {
            break; // NUL terminator
        }
        if c < 128 {
            sb.push(c as char); // ASCII
        } else if c == 152 {
            // Ignore non-existent codepoint in Windows-1251
        } else {
            // Look up in table
            sb.push(char::from_u32(WIN_1251_TO_UNICODE[(c - 128) as usize] as u32).unwrap());
        }
    }

    sb
}

// trim_string_to_rune_count returns s limited to at most max_runes.
// If the max_runes is less than or equal to zero, an empty string
// is returned. String does not have to be valid UTF-8.
// This function does not allocate.
pub fn trim_string_to_rune_count(s: &str, max_runes: i64) -> &str {
    // Fast path: zero or negative rune count.
    if max_runes <= 0 {
        return "";
    }

    // Fast path: if length in runes is <= max_runes,
    // return original string.
    if s.chars().count() as i64 <= max_runes {
        return s;
    }

    // Find byte index of the max-th rune.
    let mut i: usize = 0;
    let mut r: i64 = 0;
    while r < max_runes && i < s.len() {
        let (_, size) = decode_rune_in_string(&s[i..]);
        i += size;
        r += 1;
    }

    // Slice to the max-th rune.
    &s[..i]
}

// string_collapse_spaces removes both leading and trailing whitespace from s,
// and replaces any consecutive whitespace with a single ASCII space (0x20). It
// preserves the original byte sequence (including invalid UTF-8). If the
// string already contains only non-consecutive ASCII spaces, the original
// string without leading and trailing whitespace is returned.
// A new allocation is done only if cleaning is needed and cannot be done
// by slicing the string.
pub fn string_collapse_spaces(s: &str) -> String {
    // Remove leading and trailing whitespace.
    // No allocation, only slicing.
    let str_ = s.trim();
    if str_ == "" {
        return String::new();
    }

    // Count the final length.
    let mut final_len: usize = 0;
    let mut part_count: usize = 0;
    {
        let mut rest = str_;
        while let Some(part) = fields_iterator(&mut rest) {
            final_len += part.len();
            part_count += 1;
        }
    }
    let delim_count = part_count - 1;
    final_len += delim_count;

    let mut dst = String::with_capacity(final_len);

    let mut first = true;
    let mut rest = str_;
    while let Some(part) = fields_iterator(&mut rest) {
        if !first {
            dst.push(' ');
        }
        first = false;
        dst.push_str(part);
    }

    dst
}

// core:strings.fields_iterator: yields the next whitespace-separated field,
// modifying the string that is pointed to during the search.
fn fields_iterator<'a>(rest: &mut &'a str) -> Option<&'a str> {
    let mut start: i64 = -1;
    let mut end: i64 = -1;
    for (offset, r) in rest.char_indices() {
        end = offset as i64;
        if r.is_whitespace() {
            if start >= 0 {
                let field = &rest[start as usize..end as usize];
                *rest = &rest[end as usize..];
                return Some(field);
            }
        } else if start < 0 {
            start = end;
        }
    }

    // if either of these are true, the string did not contain any characters
    if end < 0 || start < 0 {
        return None;
    }

    let field = &rest[start as usize..];
    *rest = &rest[rest.len()..];
    Some(field)
}

// string_has_only_non_consecutive_ascii_spaces reports whether s contains only
// ASCII non-consecutive spaces (0x20). Returns false if any other whitespace
// (ASCII or non-ASCII) or consecutive spaces are present.
// Returns true if s does not have whitespace.
pub fn string_has_only_non_consecutive_ascii_spaces(s: &str) -> bool {
    let n = s.len();
    let bytes = s.as_bytes();
    let mut i: usize = 0;
    while i < n {
        // iterate by bytes to avoid UTF-8 decoding
        let c = bytes[i];
        match c {
            b' ' => {
                if i != n - 1 && bytes[i + 1] == b' ' {
                    return false; // consecutive ASCII space
                }
                i += 1;
            }
            b'\t' | b'\n' | 0x0B | 0x0C | b'\r' => {
                return false; // other ASCII whitespace
            }
            _ => {
                if (c as u32) < RUNE_SELF {
                    // ASCII non-space byte
                    i += 1;
                    continue;
                }
                let (r, size) = decode_rune_in_string(&s[i..]);
                if r.is_whitespace() {
                    return false; // non-ASCII whitespace rune
                }
                i += size; // skip rune
            }
        }
    }
    true
}

// truncate_string_bytes returns the string of at most max_bytes bytes long.
// If the rune at the end of the string becomes invalid after slicing
// the string bytes, the trailing invalid bytes are dropped.
pub fn truncate_string_bytes(s: &str, max_bytes: i64) -> &str {
    let mut str_ = s;

    if max_bytes <= 0 {
        return ""; // limit allows for only empty string
    }

    if str_.len() as i64 <= max_bytes {
        return str_; // already within the limit
    }

    // Take first max_bytes bytes, then back up to valid UTF-8 boundary.
    let mut end = max_bytes as usize;
    while !str_.is_char_boundary(end) {
        end -= 1;
    }
    str_ = &str_[..end];

    str_
}

// is_ascii_control reports whether the provided character
// is ASCII control character.
pub fn is_ascii_control<T: Control_Char>(c: T) -> bool {
    c <= T::CTL_0X1F || c == T::CTL_0X7F
}

// Control_Char provides the rune bounds used by is_ascii_control for the
// generic (integer) character parameter.
pub trait Control_Char: Copy + PartialOrd {
    const CTL_0X1F: Self;
    const CTL_0X7F: Self;
}

macro_rules! impl_control_char {
    ($($t:ty),*) => {
        $(
            impl Control_Char for $t {
                const CTL_0X1F: Self = 0x1F as Self;
                const CTL_0X7F: Self = 0x7F as Self;
            }
        )*
    };
}

impl_control_char!(u8, u16, u32, u64, usize, i8, i16, i32, i64, isize, char);

// core:strings._split_iterator: yields the next substring separated by sep,
// modifying the string that is pointed to during the search. An empty sep
// splits into single runes; a trailing empty part is never yielded.
fn split_iterator<'a>(rest: &mut &'a str, sep: &str) -> Option<&'a str> {
    let m: i64;

    if sep == "" {
        if rest.is_empty() {
            m = -1;
        } else {
            let (_, w) = decode_rune_in_string(rest);
            m = w as i64;
        }
    } else {
        m = rest.find(sep).map(|i| i as i64).unwrap_or(-1);
    }

    if m < 0 {
        // not found
        let res = *rest;
        let ok = res != "";
        *rest = &rest[rest.len()..];
        if ok {
            return Some(res);
        }
        return None;
    }

    let res = &rest[..m as usize];
    *rest = &rest[m as usize + sep.len()..];
    Some(res)
}

// split_to_slice splits s to substrings separated by sep to parts slice.
// This function does not allocate memory because the result is put to the
// provided parts slice. The parts that cannot fit in the slice are
// discarded. The total number of split parts including discarded ones
// is returned.
pub fn split_to_slice<'a>(parts: &mut [&'a str], s: &'a str, sep: &str) -> usize {
    let mut n: usize = 0;
    let mut rest = s;
    while let Some(part) = split_iterator(&mut rest, sep) {
        if n < parts.len() {
            parts[n] = part;
        }
        n += 1;
    }
    n
}

// get_split_part splits s to substrings separated by sep.
// It returns the first part whose index is the part_idx and
// whether the part is found. If part not found, empty string is returned.
// This function does not allocate memory.
pub fn get_split_part<'a>(s: &'a str, sep: &str, part_idx: i64) -> Option<&'a str> {
    let mut i: i64 = 0;
    let mut rest = s;
    while let Some(part) = split_iterator(&mut rest, sep) {
        if part_idx == i {
            return Some(part);
        }
        i += 1;
    }
    None
}

// string_has_prefix_fold reports whether the string s begins with prefix.
// Strings are considered equal under simple Unicode case-folding, which is a
// more general form of case-insensitivity.
pub fn string_has_prefix_fold(s: &str, prefix: &str) -> bool {
    s.len() >= prefix.len()
        && s.is_char_boundary(prefix.len())
        && equal_fold(&s[..prefix.len()], prefix)
}

// string_has_suffix_fold reports whether the string s ends with suffix.
// Strings are considered equal under simple Unicode case-folding, which is a
// more general form of case-insensitivity.
pub fn string_has_suffix_fold(s: &str, suffix: &str) -> bool {
    s.len() >= suffix.len()
        && s.is_char_boundary(s.len() - suffix.len())
        && equal_fold(&s[s.len() - suffix.len()..], suffix)
}

// string_trim_prefix_fold returns s without the provided leading prefix string.
// If s doesn't start with prefix, s is returned unchanged.
// Strings are considered equal under simple Unicode case-folding, which is a
// more general form of case-insensitivity.
pub fn string_trim_prefix_fold<'a>(s: &'a str, prefix: &str) -> &'a str {
    if string_has_prefix_fold(s, prefix) {
        &s[prefix.len()..]
    } else {
        &s[..]
    }
}

// string_trim_suffix_fold returns s without the provided trailing suffix string
// If s doesn't end with suffix, s is returned unchanged.
// Strings are considered equal under simple Unicode case-folding, which is a
// more general form of case-insensitivity.
pub fn string_trim_suffix_fold<'a>(s: &'a str, suffix: &str) -> &'a str {
    if string_has_suffix_fold(s, suffix) {
        &s[..s.len() - suffix.len()]
    } else {
        &s[..]
    }
}
