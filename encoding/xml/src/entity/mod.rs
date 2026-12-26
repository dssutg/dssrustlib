//! The named entity data is Copyright David Carlisle 1999-2025 and is used under the W3C Software Notice and License; it is generated from `unicode.xml`. Only the XML decoding subset needed by the XML package is included here.

mod table;

use std::string::String;
use std::vec::Vec;

/// Maximum Unicode code point.
const MAX_RUNE_CODEPOINT: i32 = 0x10ffff;
/// Replacement rune returned by a failed UTF-8 decode.
const RUNE_ERROR: i32 = 0xfffd;
/// First byte that requires UTF-8 decoding.
const RUNE_SELF: u8 = 0x80;

/// CDATA opening delimiter.
const CDATA_START: &[u8] = b"<![CDATA[";
/// CDATA closing delimiter.
const CDATA_END: &[u8] = b"]]>";
/// Comment opening delimiter.
const COMMENT_START: &[u8] = b"<!--";
/// Comment closing delimiter.
const COMMENT_END: &[u8] = b"-->";

/// Errors produced while decoding XML entities and markup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Error {
    /// No error.
    None,
    /// Input contains an illegal NUL byte.
    Illegal_NUL_Character,
    /// Input contains invalid UTF-8.
    Illegal_UTF_Encoding,
    /// A CDATA section was not terminated.
    CDATA_Not_Terminated,
    /// A comment was not terminated.
    Comment_Not_Terminated,
    /// An entity reference is malformed.
    Invalid_Entity_Encoding,
    /// A named entity is unknown.
    Unknown_Entity,
}

/// Bit set of decoding options mirroring `entity.XML_Decode_Options`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) struct XML_Decode_Options(pub u8);

impl XML_Decode_Options {
    /// Keep comments in decoded output.
    pub(crate) const KEEP_COMMENTS: XML_Decode_Options = XML_Decode_Options(1 << 0);
    /// Turn tabs, LF and CR into spaces, leaving runs intact.
    pub(crate) const NORMALIZE_ATTRIBUTE: XML_Decode_Options = XML_Decode_Options(1 << 1);
    /// Normalize whitespace, collapse runs and trim.
    pub(crate) const COLLAPSE_WHITESPACE: XML_Decode_Options = XML_Decode_Options(1 << 2);
    /// Decode HTML/MathML/ISO entity names from the table.
    pub(crate) const HTML_ENTITIES: XML_Decode_Options = XML_Decode_Options(1 << 3);
    /// Keep unknown named references verbatim.
    pub(crate) const KEEP_UNKNOWN_ENTITIES: XML_Decode_Options = XML_Decode_Options(1 << 4);

    /// Reports whether `flag` is set.
    pub(crate) fn contains(&self, flag: XML_Decode_Options) -> bool {
        return (self.0 & flag.0) == flag.0;
    }

    /// Sets all bits from `flag`.
    pub(crate) fn insert(&mut self, flag: XML_Decode_Options) {
        self.0 |= flag.0;
        return;
    }
}

/// Decodes one UTF-8 rune from `b`, returning `(rune, width)`.
fn decode_rune(b: &[u8]) -> (i32, usize) {
    if b.is_empty() {
        return (RUNE_ERROR, 0);
    }
    let c0 = b[0];
    if c0 < 0x80 {
        return (c0 as i32, 1);
    }
    let need: usize;
    let cp_init: u32;
    if c0 >= 0xc2 && c0 <= 0xdf {
        need = 1;
        cp_init = (c0 & 0x1f) as u32;
    } else if c0 >= 0xe0 && c0 <= 0xef {
        need = 2;
        cp_init = (c0 & 0x0f) as u32;
    } else if c0 >= 0xf0 && c0 <= 0xf4 {
        need = 3;
        cp_init = (c0 & 0x07) as u32;
    } else {
        return (RUNE_ERROR, 1);
    }
    if b.len() < need + 1 {
        return (RUNE_ERROR, 1);
    }
    let mut cp: u32 = cp_init;
    let mut i = 1usize;
    while i <= need {
        let c = b[i];
        if c < 0x80 || c > 0xbf {
            return (RUNE_ERROR, 1);
        }
        cp = (cp << 6) | ((c & 0x3f) as u32);
        i += 1;
    }
    if need == 2 && cp < 0x800 {
        return (RUNE_ERROR, 1);
    }
    if need == 3 && cp < 0x10000 {
        return (RUNE_ERROR, 1);
    }
    if cp > 0x10ffff || (cp >= 0xd800 && cp <= 0xdfff) {
        return (rune_error_for_byte(c0), 1);
    }
    return (cp as i32, need + 1);
}

///
fn rune_error_for_byte(byte: u8) -> i32 {
    let _ = byte;
    return RUNE_ERROR;
}

/// Encodes `r` as UTF-8 into `out` and returns the byte count.
fn encode_rune(r: i32, out: &mut [u8; 4]) -> usize {
    if r < 0 || r > 0x10ffff || (r >= 0xd800 && r <= 0xdfff) {
        out[0] = 0xef;
        out[1] = 0xbf;
        out[2] = 0xbd;
        return 3;
    }
    let cp = r as u32;
    if cp < 0x80 {
        out[0] = cp as u8;
        return 1;
    }
    if cp < 0x800 {
        out[0] = (0xc0 | (cp >> 6)) as u8;
        out[1] = (0x80 | (cp & 0x3f)) as u8;
        return 2;
    }
    if cp < 0x10000 {
        out[0] = (0xe0 | (cp >> 12)) as u8;
        out[1] = (0x80 | ((cp >> 6) & 0x3f)) as u8;
        out[2] = (0x80 | (cp & 0x3f)) as u8;
        return 3;
    }
    out[0] = (0xf0 | (cp >> 18)) as u8;
    out[1] = (0x80 | ((cp >> 12) & 0x3f)) as u8;
    out[2] = (0x80 | ((cp >> 6) & 0x3f)) as u8;
    out[3] = (0x80 | (cp & 0x3f)) as u8;
    return 4;
}

/// Finds `needle` in `haystack` starting at `from`.
fn find_sub(haystack: &[u8], from: usize, needle: &[u8]) -> i32 {
    if needle.is_empty() || from > haystack.len() {
        return -1;
    }
    if haystack.len() - from < needle.len() {
        return -1;
    }
    let mut i = from;
    while i + needle.len() <= haystack.len() {
        let mut j = 0usize;
        let mut same = true;
        while j < needle.len() {
            if haystack[i + j] != needle[j] {
                same = false;
                break;
            }
            j += 1;
        }
        if same {
            return i as i32;
        }
        i += 1;
    }
    return -1;
}

/// Reports whether `b` starts with `prefix`.
fn starts_with(b: &[u8], prefix: &[u8]) -> bool {
    if b.len() < prefix.len() {
        return false;
    }
    let mut i = 0usize;
    while i < prefix.len() {
        if b[i] != prefix[i] {
            return false;
        }
        i += 1;
    }
    return true;
}

/// Reports whether `r` is a legal XML character.
fn is_xml_char(r: i32) -> bool {
    if r == 0x9 || r == 0xa || r == 0xd {
        return true;
    }
    if r >= 0x20 && r <= 0xd7ff {
        return true;
    }
    if r >= 0xe000 && r <= 0xfffd {
        return true;
    }
    if r >= 0x10000 && r <= 0x10ffff {
        return true;
    }
    return false;
}

/// Reports whether `r` may start an XML name.
fn is_name_start_char(r: i32) -> bool {
    if r >= b'A' as i32 && r <= b'Z' as i32 {
        return true;
    }
    if r >= b'a' as i32 && r <= b'z' as i32 {
        return true;
    }
    if r == b'_' as i32 || r == b':' as i32 {
        return true;
    }
    if r >= 0xc0 && r <= 0xd6 {
        return true;
    }
    if r >= 0xd8 && r <= 0xf6 {
        return true;
    }
    if r >= 0xf8 && r <= 0x2ff {
        return true;
    }
    if r >= 0x370 && r <= 0x37d {
        return true;
    }
    if r >= 0x37f && r <= 0x1fff {
        return true;
    }
    if r >= 0x200c && r <= 0x200d {
        return true;
    }
    if r >= 0x2070 && r <= 0x218f {
        return true;
    }
    if r >= 0x2c00 && r <= 0x2fef {
        return true;
    }
    if r >= 0x3001 && r <= 0xd7ff {
        return true;
    }
    if r >= 0xf900 && r <= 0xfdcf {
        return true;
    }
    if r >= 0xfdf0 && r <= 0xfffd {
        return true;
    }
    if r >= 0x10000 && r <= 0xeffff {
        return true;
    }
    return false;
}

/// Reports whether `r` may continue an XML name.
fn is_name_char(r: i32) -> bool {
    if r == b'-' as i32 || r == b'.' as i32 {
        return true;
    }
    if r >= b'0' as i32 && r <= b'9' as i32 {
        return true;
    }
    if r == 0xb7 {
        return true;
    }
    if r >= 0x300 && r <= 0x36f {
        return true;
    }
    if r >= 0x203f && r <= 0x2040 {
        return true;
    }
    return is_name_start_char(r);
}

/// Compares a byte slice to an ASCII table name.
fn cmp_name_bytes(a: &[u8], b: &str) -> i32 {
    let bb = b.as_bytes();
    let mut i = 0usize;
    while i < a.len() && i < bb.len() {
        if a[i] < bb[i] {
            return -1;
        }
        if a[i] > bb[i] {
            return 1;
        }
        i += 1;
    }
    if a.len() < bb.len() {
        return -1;
    }
    if a.len() > bb.len() {
        return 1;
    }
    return 0;
}

/// Looks up a named XML entity in the generated table.
pub(crate) fn named_xml_entity_to_rune(name: &[u8]) -> ([u32; 2], usize, bool) {
    if name.is_empty() || name.len() > 31 {
        return ([0, 0], 0, false);
    }
    let table = table::XML_NAME_TO_RUNE;
    let mut lo = 0usize;
    let mut hi = table.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let cmp = cmp_name_bytes(name, table[mid].0);
        if cmp == 0 {
            return (table[mid].1, table[mid].2 as usize, true);
        }
        if cmp < 0 {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    return ([0, 0], 0, false);
}

/// Decodes a numeric or named entity body (without `&` and `;`).
pub(crate) fn xml_decode_entity(entity: &[u8]) -> ([u32; 2], usize, bool) {
    if entity.is_empty() {
        return ([0, 0], 0, false);
    }
    if entity[0] == b'#' {
        let mut base = 10i32;
        let mut val = 0i32;
        let mut i = 1usize;
        if i < entity.len() && (entity[i] == b'x' || entity[i] == b'X') {
            base = 16;
            i += 1;
        }
        if i >= entity.len() {
            return ([0, 0], 0, false);
        }
        let start = i;
        while i < entity.len() {
            let r = entity[i];
            let digit: i32;
            if r >= b'0' && r <= b'9' {
                digit = (r - b'0') as i32;
            } else if r >= b'a' && r <= b'f' {
                if base == 10 {
                    return ([0, 0], 0, false);
                }
                digit = (r - b'a' + 10) as i32;
            } else if r >= b'A' && r <= b'F' {
                if base == 10 {
                    return ([0, 0], 0, false);
                }
                digit = (r - b'A' + 10) as i32;
            } else {
                return ([0, 0], 0, false);
            }
            val = val * base + digit;
            if val > MAX_RUNE_CODEPOINT {
                return ([0, 0], 0, false);
            }
            i += 1;
        }
        if i == start {
            return ([0, 0], 0, false);
        }
        if !is_xml_char(val) {
            return ([0, 0], 0, false);
        }
        return ([val as u32, 0], 1, true);
    }
    return named_xml_entity_to_rune(entity);
}

/// Decoder state accumulating decoded bytes and whitespace flags.
struct State {
    options: XML_Decode_Options,
    out: Vec<u8>,
    normalize: bool,
    collapse: bool,
    space: bool,
    started: bool,
    changed: bool,
    grew: bool,
    grow_offset: usize,
}

/// Appends raw bytes to the output.
fn emit(s: &mut State, text: &[u8]) {
    s.out.extend_from_slice(text);
    return;
}

/// Emits content bytes, applying collapse bookkeeping.
fn emit_content(s: &mut State, text: &[u8]) {
    if text.is_empty() {
        return;
    }
    if s.collapse {
        if s.space && s.started {
            emit(s, b" ");
        }
        s.space = false;
        s.started = true;
    }
    emit(s, text);
    return;
}

/// Emits normalized/collapsed whitespace.
fn emit_whitespace(s: &mut State, c: u8) {
    if s.collapse {
        s.space = true;
        s.changed = true;
        return;
    }
    if s.normalize {
        emit(s, b" ");
        if c != b' ' {
            s.changed = true;
        }
        return;
    }
    emit(s, b"\n");
    s.changed = true;
    return;
}

/// Parses one `&...;` reference at the start of `s`.
fn parse_reference(s: &[u8], options: XML_Decode_Options) -> ([u32; 2], usize, usize, Error) {
    let mut i = 1usize;
    if i < s.len() && s[i] == b'#' {
        i += 1;
        let hex = i < s.len() && s[i] == b'x';
        if hex {
            i += 1;
        }
        let digits = i;
        while i < s.len() {
            let c = s[i];
            if c >= b'0' && c <= b'9' {
                i += 1;
                continue;
            }
            if !hex {
                break;
            }
            if (c >= b'a' && c <= b'f') || (c >= b'A' && c <= b'F') {
                i += 1;
                continue;
            }
            break;
        }
        if i == digits || i >= s.len() || s[i] != b';' {
            return ([0, 0], 0, 0, Error::Invalid_Entity_Encoding);
        }
        let res = xml_decode_entity(&s[1..i]);
        if !res.2 {
            return ([0, 0], 0, 0, Error::Invalid_Entity_Encoding);
        }
        return (res.0, res.1, i + 1, Error::None);
    }
    let first = decode_rune(&s[i..]);
    let r = first.0;
    let w = first.1;
    if w == 0 || (r == RUNE_ERROR && w == 1) || !is_name_start_char(r) {
        return ([0, 0], 0, 0, Error::Invalid_Entity_Encoding);
    }
    i += w;
    while i < s.len() {
        let dec = decode_rune(&s[i..]);
        let rr = dec.0;
        let ww = dec.1;
        if (rr == RUNE_ERROR && ww == 1) || !is_name_char(rr) {
            break;
        }
        i += ww;
    }
    if i >= s.len() || s[i] != b';' {
        return ([0, 0], 0, 0, Error::Invalid_Entity_Encoding);
    }
    let length = i + 1;
    let name = &s[1..i];
    if name == b"lt" {
        return ([b'<' as u32, 0], 1, length, Error::None);
    }
    if name == b"gt" {
        return ([b'>' as u32, 0], 1, length, Error::None);
    }
    if name == b"amp" {
        return ([b'&' as u32, 0], 1, length, Error::None);
    }
    if name == b"apos" {
        return ([b'\'' as u32, 0], 1, length, Error::None);
    }
    if name == b"quot" {
        return ([b'"' as u32, 0], 1, length, Error::None);
    }
    if options.contains(XML_Decode_Options::HTML_ENTITIES) {
        let named = named_xml_entity_to_rune(name);
        if named.2 {
            return (named.0, named.1, length, Error::None);
        }
    }
    if options.contains(XML_Decode_Options::KEEP_UNKNOWN_ENTITIES) {
        return ([0, 0], 0, length, Error::None);
    }
    return ([0, 0], 0, 0, Error::Unknown_Entity);
}

/// Validates that a comment span has no NUL or invalid UTF-8.
fn validate_span(src: &[u8], from: usize, to: usize) -> (Error, usize) {
    let mut i = from;
    while i < to {
        let c = src[i];
        if c == 0 {
            return (Error::Illegal_NUL_Character, i);
        }
        if c >= RUNE_SELF {
            let dec = decode_rune(&src[i..to]);
            if dec.0 == RUNE_ERROR && dec.1 == 1 {
                return (Error::Illegal_UTF_Encoding, i);
            }
            i += dec.1;
            continue;
        }
        i += 1;
    }
    return (Error::None, 0);
}

/// Decodes a span, optionally treating it as XML markup.
fn decode_span(st: &mut State, src: &[u8], from: usize, to: usize, markup: bool) -> (Error, usize) {
    let mut i = from;
    let mut run = from;
    while i < to {
        let c = src[i];
        if c == b'&' {
            if !markup {
                i += 1;
                continue;
            }
            emit_content(st, &src[run..i]);
            let ref_res = parse_reference(&src[i..to], st.options);
            if ref_res.3 != Error::None {
                return (ref_res.3, i);
            }
            let count = ref_res.1;
            let length = ref_res.2;
            if count == 0 {
                emit_content(st, &src[i..i + length]);
            } else {
                st.changed = true;
                let mut written = 0usize;
                let mut k = 0usize;
                while k < count {
                    let r = ref_res.0[k] as i32;
                    if st.collapse && r == b' ' as i32 {
                        st.space = true;
                        k += 1;
                        continue;
                    }
                    let mut enc = [0u8; 4];
                    let n = encode_rune(r, &mut enc);
                    emit_content(st, &enc[..n]);
                    written += n;
                    k += 1;
                }
                if written > length && !st.grew {
                    st.grew = true;
                    st.grow_offset = i;
                }
            }
            i += length;
            run = i;
            continue;
        }
        if c == b'<' {
            if !markup {
                i += 1;
                continue;
            }
            let rest = &src[i..to];
            if starts_with(rest, CDATA_START) {
                emit_content(st, &src[run..i]);
                let start = i + CDATA_START.len();
                let end = find_sub(&src[..to], start, CDATA_END);
                if end < 0 {
                    return (Error::CDATA_Not_Terminated, i);
                }
                st.changed = true;
                let endu = end as usize;
                let res = decode_span(st, src, start, endu, false);
                if res.0 != Error::None {
                    return res;
                }
                i = endu + CDATA_END.len();
                run = i;
                continue;
            }
            if starts_with(rest, COMMENT_START) {
                emit_content(st, &src[run..i]);
                let end = find_sub(&src[..to], i + COMMENT_START.len(), COMMENT_END);
                if end < 0 {
                    return (Error::Comment_Not_Terminated, i);
                }
                let next = end as usize + COMMENT_END.len();
                if st.options.contains(XML_Decode_Options::KEEP_COMMENTS) {
                    let res = decode_span(st, src, i, next, false);
                    if res.0 != Error::None {
                        return res;
                    }
                } else {
                    st.changed = true;
                    let res = validate_span(src, i, next);
                    if res.0 != Error::None {
                        return res;
                    }
                }
                i = next;
                run = i;
                continue;
            }
            i += 1;
            continue;
        }
        if c == b'\r' {
            emit_content(st, &src[run..i]);
            st.changed = true;
            if i + 1 < to && src[i + 1] == b'\n' {
                i += 1;
                run = i;
                continue;
            }
            emit_whitespace(st, b'\n');
            i += 1;
            run = i;
            continue;
        }
        if c == b'\t' || c == b'\n' || c == b' ' {
            if !st.normalize || (c == b' ' && !st.collapse) {
                i += 1;
                continue;
            }
            emit_content(st, &src[run..i]);
            emit_whitespace(st, c);
            i += 1;
            run = i;
            continue;
        }
        if c == 0 {
            return (Error::Illegal_NUL_Character, i);
        }
        if c >= RUNE_SELF {
            let dec = decode_rune(&src[i..to]);
            if dec.0 == RUNE_ERROR && dec.1 == 1 {
                return (Error::Illegal_UTF_Encoding, i);
            }
            i += dec.1;
            continue;
        }
        i += 1;
    }
    emit_content(st, &src[run..to]);
    return (Error::None, 0);
}

/// Converts decoded bytes to a `String`; the decoder guarantees valid UTF-8.
fn bytes_to_string(bytes: &[u8]) -> String {
    let owned = bytes.to_vec();
    let res = String::from_utf8(owned);
    match res {
        Ok(s) => return s,
        Err(_) => return String::new(),
    }
}

/// Decodes XML entities/CDATA/comments in `input` and returns the error offset.
pub(crate) fn decode_xml_with_offset(
    input: &[u8],
    options: XML_Decode_Options,
) -> (String, Error, usize) {
    let mut st = State {
        options: options,
        out: Vec::new(),
        normalize: false,
        collapse: false,
        space: false,
        started: false,
        changed: false,
        grew: false,
        grow_offset: 0,
    };
    st.collapse = options.contains(XML_Decode_Options::COLLAPSE_WHITESPACE);
    st.normalize = st.collapse || options.contains(XML_Decode_Options::NORMALIZE_ATTRIBUTE);
    let res = decode_span(&mut st, input, 0, input.len(), true);
    if res.0 != Error::None {
        return (String::new(), res.0, res.1);
    }
    return (bytes_to_string(&st.out), Error::None, 0);
}

/// Decodes XML entities/CDATA/comments in `input` (used by tests).
#[cfg(test)]
pub(crate) fn decode_xml(input: &[u8], options: XML_Decode_Options) -> (String, Error) {
    let res = decode_xml_with_offset(input, options);
    return (res.0, res.1);
}
