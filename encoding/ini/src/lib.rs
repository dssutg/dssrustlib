//! Reader and writer for a variant of the `.ini` file format with `key = value` entries in `[sections]`.
//! Allocator parameters and allocation-failure paths are replaced by Rust ownership.
#![allow(non_camel_case_types, non_upper_case_globals)]
#![warn(missing_docs)]

use std::collections::BTreeMap;
use std::format;
use std::vec::Vec;

/// Options controlling INI parsing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options<'a> {
    /// Prefix marking a full-line comment; empty disables comments.
    pub comment: &'a [u8],
    /// Lowercase keys after unquoting when loading a map.
    pub key_lower_case: bool,
    /// Keep sections that contain no key/value pairs.
    pub keep_empty_sections: bool,
}

/// Default options: `;` comments, case preserved, empty sections dropped.
pub const DEFAULT_OPTIONS: Options<'static> = Options {
    comment: b";",
    key_lower_case: false,
    keep_empty_sections: false,
};

/// Map of section name to map of key/value entries.
pub type Map = BTreeMap<Vec<u8>, BTreeMap<Vec<u8>, Vec<u8>>>;

/// Minimal I/O error set for the INI writer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IO_Error {
    /// No error.
    None,
    /// The writer accepted only part of the data.
    Short_Write,
    /// The stream does not support writing.
    Unsupported,
}

/// Errors produced by the INI writer itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Write_Error {
    /// No error.
    None,
    /// A section name contains `]`, CR/LF or surrounding whitespace.
    Invalid_Section_Name,
}

/// Combined INI write error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// I/O failure while writing.
    IO_Error(IO_Error),
    /// Invalid value supplied to the writer.
    Write_Error(Write_Error),
}

/// File-system error used by [`load_map_from_path`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OS_Error {
    /// The file does not exist.
    Not_Exist,
    /// Another open/read failure.
    Other,
}

///
pub trait Stream {
    /// Writes bytes, returning the number accepted and any error.
    fn write(&mut self, p: &[u8]) -> (usize, IO_Error);
}

/// Iterator state over an INI source string.
pub struct Iterator<'a> {
    /// Current trimmed section name, or empty for the global section.
    pub section: Vec<u8>,
    ///
    pub _src: &'a [u8],
    /// Options used while iterating.
    pub options: Options<'a>,
    /// Position of the next unread line in `_src`.
    pos: usize,
}

/// Creates an iterator over `src`.
pub fn iterator_from_string<'a>(src: &'a [u8], options: Options<'a>) -> Iterator<'a> {
    return Iterator {
        section: Vec::new(),
        _src: src,
        options: options,
        pos: 0,
    };
}

///
fn is_space_rune(r: i32) -> bool {
    if r < 0x2000 {
        match r {
            0x09 | 0x0a | 0x0b | 0x0c | 0x0d | 0x20 | 0x85 | 0xa0 | 0x1680 => return true,
            _ => return false,
        }
    }
    if r <= 0x200a {
        return true;
    }
    match r {
        0x2028 | 0x2029 | 0x202f | 0x205f | 0x3000 => return true,
        _ => return false,
    }
}

/// Decodes one UTF-8 rune from the start of `b`.
fn decode_rune(b: &[u8]) -> (i32, usize) {
    if b.is_empty() {
        return (0xfffd, 0);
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
        return (0xfffd, 1);
    }
    if b.len() < need + 1 {
        return (0xfffd, 1);
    }
    let mut cp: u32 = cp_init;
    let mut i = 1usize;
    while i <= need {
        let c = b[i];
        if c < 0x80 || c > 0xbf {
            return (0xfffd, 1);
        }
        cp = (cp << 6) | ((c & 0x3f) as u32);
        i += 1;
    }
    if need == 2 && cp < 0x800 {
        return (0xfffd, 1);
    }
    if need == 3 && cp < 0x10000 {
        return (0xfffd, 1);
    }
    if cp > 0x10ffff || (cp >= 0xd800 && cp <= 0xdfff) {
        return (0xfffd, 1);
    }
    return (cp as i32, need + 1);
}

/// Encodes a Unicode scalar into UTF-8 in `out`.
fn encode_scalar(cp: u32, out: &mut Vec<u8>) {
    if cp < 0x80 {
        out.push(cp as u8);
        return;
    }
    if cp < 0x800 {
        out.push((0xc0 | (cp >> 6)) as u8);
        out.push((0x80 | (cp & 0x3f)) as u8);
        return;
    }
    if cp < 0x10000 {
        out.push((0xe0 | (cp >> 12)) as u8);
        out.push((0x80 | ((cp >> 6) & 0x3f)) as u8);
        out.push((0x80 | (cp & 0x3f)) as u8);
        return;
    }
    out.push((0xf0 | (cp >> 18)) as u8);
    out.push((0x80 | ((cp >> 12) & 0x3f)) as u8);
    out.push((0x80 | ((cp >> 6) & 0x3f)) as u8);
    out.push((0x80 | (cp & 0x3f)) as u8);
    return;
}

///
fn trim_space(s: &[u8]) -> &[u8] {
    let mut start = 0usize;
    while start < s.len() {
        let (r, w) = decode_rune(&s[start..]);
        if w == 0 || !is_space_rune(r) {
            break;
        }
        start += w;
    }
    let mut end = s.len();
    while end > start {
        let mut p = end - 1;
        while p > start && (s[p] & 0xc0) == 0x80 {
            p -= 1;
        }
        let (r, w) = decode_rune(&s[p..end]);
        if w == 0 || p + w != end || !is_space_rune(r) {
            break;
        }
        end = p;
    }
    return &s[start..end];
}

///
fn trim_left_space(s: &[u8]) -> &[u8] {
    let mut start = 0usize;
    while start < s.len() {
        let (r, w) = decode_rune(&s[start..]);
        if w == 0 || !is_space_rune(r) {
            break;
        }
        start += w;
    }
    return &s[start..];
}

/// Finds the first occurrence of byte `c` in `s`.
fn index_byte(s: &[u8], c: u8) -> i32 {
    let mut i = 0usize;
    while i < s.len() {
        if s[i] == c {
            return i as i32;
        }
        i += 1;
    }
    return -1;
}

/// Finds the first occurrence of byte `c` starting at `from`.
fn index_byte_from(s: &[u8], from: usize, c: u8) -> i32 {
    let mut i = from;
    while i < s.len() {
        if s[i] == c {
            return i as i32;
        }
        i += 1;
    }
    return -1;
}

/// Finds the first occurrence of a byte from `chars` in `s`.
fn index_any_bytes(s: &[u8], chars: &[u8]) -> i32 {
    let mut i = 0usize;
    while i < s.len() {
        let mut j = 0usize;
        while j < chars.len() {
            if s[i] == chars[j] {
                return i as i32;
            }
            j += 1;
        }
        i += 1;
    }
    return -1;
}

/// Finds the two-byte sequence `needle` in `s`.
fn index_sub(s: &[u8], needle: &[u8]) -> i32 {
    if needle.is_empty() {
        return -1;
    }
    if s.len() < needle.len() {
        return -1;
    }
    let mut i = 0usize;
    while i + needle.len() <= s.len() {
        let mut j = 0usize;
        let mut same = true;
        while j < needle.len() {
            if s[i + j] != needle[j] {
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
fn has_prefix(b: &[u8], prefix: &[u8]) -> bool {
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

/// Returns whether the line's key begins with a quoted key ending at `=`.
fn quoted_key_end(line: &[u8]) -> i32 {
    if line.is_empty() || (line[0] != b'"' && line[0] != b'\'') {
        return -1;
    }
    let quote = line[0];
    let mut i = 1usize;
    while i < line.len() && line[i] != quote {
        if quote == b'"' && line[i] == b'\\' {
            i += 1;
        }
        i += 1;
    }
    if i >= line.len() {
        return -1;
    }
    if i + 1 > line.len() {
        return -1;
    }
    let rest = trim_left_space(&line[i + 1..]);
    if rest.is_empty() || rest[0] != b'=' {
        return -1;
    }
    return (line.len() - rest.len()) as i32;
}

/// Performs one internal iteration step, reporting raw pairs and sections.
fn iterate_internal(it: &mut Iterator, source_len: usize) -> (Vec<u8>, Vec<u8>, bool, bool) {
    while it.pos < source_len {
        let start = it.pos;
        let mut end = start;
        while end < source_len && it._src[end] != b'\n' {
            end += 1;
        }
        let mut next = end;
        if end < source_len && it._src[end] == b'\n' {
            next = end + 1;
        }
        it.pos = next;
        let mut line_end = end;
        if line_end > start && it._src[line_end - 1] == b'\r' {
            line_end -= 1;
        }
        let line = trim_space(&it._src[start..line_end]);
        if line.is_empty() {
            continue;
        }
        if line[0] == b'[' {
            let mut end_idx = index_byte(line, b']');
            if end_idx < 0 {
                end_idx = line.len() as i32;
            }
            it.section = trim_space(&line[1..end_idx as usize]).to_vec();
            return (Vec::new(), Vec::new(), true, true);
        }
        if !it.options.comment.is_empty() && has_prefix(line, it.options.comment) {
            continue;
        }
        let mut equal = quoted_key_end(line);
        if equal < 0 {
            equal = index_sub(line, b" =");
            let quote = index_any_bytes(line, b"\"'");
            if equal < 0 || (quote >= 0 && quote < equal) {
                equal = index_byte(line, b'=');
                if equal < 0 {
                    continue;
                }
            } else {
                equal += 1;
            }
        }
        let eq = equal as usize;
        let key = trim_space(&line[..eq]).to_vec();
        let value = trim_space(&line[eq + 1..]).to_vec();
        return (key, value, false, true);
    }
    it.section.clear();
    return (Vec::new(), Vec::new(), false, false);
}

/// Returns the next raw key/value pair, skipping section header lines.
/// Keys and values are returned as written, quotes included, with surrounding whitespace removed. The current section is in [`Iterator::section`].
pub fn iterate(it: &mut Iterator) -> (Vec<u8>, Vec<u8>, bool) {
    let source_len = it._src.len();
    loop {
        let (key, value, is_section, ok) = iterate_internal(it, source_len);
        if !ok || !is_section {
            return (key, value, ok);
        }
    }
}

/// Decodes a numeric escape (octal, hex, or Unicode) at `lit[start..]`.
fn unescape_char(lit: &[u8], start: usize, out: &mut Vec<u8>) -> bool {
    let mut i = start;
    if i >= lit.len() {
        return false;
    }
    let c = lit[i];
    i += 1;
    if c == b'a' {
        out.push(7);
        return true;
    }
    if c == b'b' {
        out.push(8);
        return true;
    }
    if c == b'e' {
        out.push(27);
        return true;
    }
    if c == b'f' {
        out.push(12);
        return true;
    }
    if c == b'n' {
        out.push(10);
        return true;
    }
    if c == b'r' {
        out.push(13);
        return true;
    }
    if c == b't' {
        out.push(9);
        return true;
    }
    if c == b'v' {
        out.push(11);
        return true;
    }
    if c == b'\\' {
        out.push(b'\\');
        return true;
    }
    if c == b'"' {
        out.push(b'"');
        return true;
    }
    if c == b'\'' {
        out.push(b'\'');
        return true;
    }
    if c >= b'0' && c <= b'7' {
        if i + 2 > lit.len() {
            return false;
        }
        let mut v = (c - b'0') as u32;
        let d0 = lit[i];
        let d1 = lit[i + 1];
        if d0 < b'0' || d0 > b'7' || d1 < b'0' || d1 > b'7' {
            return false;
        }
        v = (v << 3) | ((d0 - b'0') as u32);
        v = (v << 3) | ((d1 - b'0') as u32);
        if v > 0xff {
            return false;
        }
        out.push(v as u8);
        return true;
    }
    if c == b'x' || c == b'u' || c == b'U' {
        let count: usize;
        if c == b'x' {
            count = 2;
        } else if c == b'u' {
            count = 4;
        } else {
            count = 8;
        }
        if i + count > lit.len() {
            return false;
        }
        let mut value: u32 = 0;
        let mut k = 0usize;
        while k < count {
            let d = lit[i + k];
            let digit: u32;
            if d >= b'0' && d <= b'9' {
                digit = (d - b'0') as u32;
            } else if d >= b'a' && d <= b'f' {
                digit = (d - b'a' + 10) as u32;
            } else if d >= b'A' && d <= b'F' {
                digit = (d - b'A' + 10) as u32;
            } else {
                return false;
            }
            value = (value << 4) | digit;
            k += 1;
        }
        if c == b'x' {
            out.push(value as u8);
            return true;
        }
        if value > 0x10ffff || (value >= 0xd800 && value <= 0xdfff) {
            return false;
        }
        encode_scalar(value, out);
        return true;
    }
    return false;
}

///
fn unquote_double(lit: &[u8]) -> Option<Vec<u8>> {
    if lit.len() < 2 || lit[0] != b'"' {
        return None;
    }
    let mut out: Vec<u8> = Vec::new();
    let mut i = 1usize;
    while i < lit.len() {
        let c = lit[i];
        if c == b'"' {
            if i + 1 == lit.len() {
                return Some(out);
            }
            return None;
        }
        if c == b'\\' {
            if i + 1 >= lit.len() {
                return None;
            }
            let before = out.len();
            if !unescape_char(lit, i + 1, &mut out) {
                return None;
            }
            let escape_start = i + 1;
            let escaped = lit[escape_start];
            if escaped == b'x' {
                i = escape_start + 3;
            } else if escaped == b'u' {
                i = escape_start + 5;
            } else if escaped == b'U' {
                i = escape_start + 9;
            } else if escaped >= b'0' && escaped <= b'7' {
                i = escape_start + 3;
            } else {
                i = escape_start + 1;
            }
            if out.len() == before && escaped == b'\'' {
                // `\'` always emits one byte.
            }
            continue;
        }
        out.push(c);
        i += 1;
    }
    return None;
}

/// Unquotes one key or value the way `_load_map` does.
fn unquote_value(val: &[u8]) -> Vec<u8> {
    if val.len() >= 2
        && val[0] == b'\''
        && val[val.len() - 1] == b'\''
        && index_byte_from(&val[1..val.len() - 1], 0, b'\'') < 0
    {
        return val[1..val.len() - 1].to_vec();
    }
    if !val.is_empty() && val[0] == b'"' {
        match unquote_double(val) {
            Some(v) => return v,
            None => return val.to_vec(),
        }
    }
    return val.to_vec();
}

/// Converts a byte key to lowercase using Unicode rules when valid UTF-8.
fn to_lower(input: &[u8]) -> Vec<u8> {
    let text = match std::str::from_utf8(input) {
        Ok(s) => s,
        Err(_) => {
            let mut out: Vec<u8> = Vec::with_capacity(input.len());
            let mut i = 0usize;
            while i < input.len() {
                let b = input[i];
                if b >= b'A' && b <= b'Z' {
                    out.push(b + 32);
                } else {
                    out.push(b);
                }
                i += 1;
            }
            return out;
        }
    };
    let mut out: Vec<u8> = Vec::with_capacity(input.len());
    for ch in text.chars() {
        for lc in ch.to_lowercase() {
            encode_scalar(lc as u32, &mut out);
        }
    }
    return out;
}

/// Loads an INI source into a section/key map.
pub fn load_map_from_string(src: &[u8], options: Options) -> (Map, Option<Error>) {
    let mut m: Map = BTreeMap::new();
    let mut it = iterator_from_string(src, options);
    loop {
        let (key, value, is_section, ok) = iterate_internal(&mut it, src.len());
        if !ok {
            break;
        }
        if is_section && !options.keep_empty_sections {
            continue;
        }
        let section = it.section.clone();
        if !m.contains_key(&section) {
            m.insert(section.clone(), BTreeMap::new());
        }
        if is_section {
            continue;
        }
        let mut new_key = unquote_value(&key);
        if options.key_lower_case {
            new_key = to_lower(&new_key);
        }
        let new_value = unquote_value(&value);
        let pairs = match m.get_mut(&section) {
            Some(p) => p,
            None => continue,
        };
        pairs.insert(new_key, new_value);
    }
    return (m, None);
}

/// Loads an INI file from disk.
pub fn load_map_from_path(path: &str, options: Options) -> (Map, Option<OS_Error>) {
    let data = std::fs::read(path);
    let bytes: Vec<u8>;
    match data {
        Ok(v) => bytes = v,
        Err(e) => {
            if e.kind() == std::io::ErrorKind::NotFound {
                return (BTreeMap::new(), Some(OS_Error::Not_Exist));
            }
            return (BTreeMap::new(), Some(OS_Error::Other));
        }
    }
    let (m, _err) = load_map_from_string(&bytes, options);
    return (m, None);
}

/// Clears a map; retained for API parity, Rust drops it automatically.
pub fn delete_map(m: &mut Map) {
    m.clear();
    return;
}

/// Reports whether a section name can be written unquoted.
fn section_name_ok(name: &[u8]) -> bool {
    if index_any_bytes(name, b"]\r\n") >= 0 {
        return false;
    }
    return trim_space(name) == name;
}

/// Reports whether a key needs double quotes on output.
fn key_needs_quotes(key: &[u8]) -> bool {
    if key.is_empty() {
        return true;
    }
    if trim_space(key) != key {
        return true;
    }
    if key[0] == b'[' || key[0] == b'"' || key[0] == b'\'' {
        return true;
    }
    if index_any_bytes(key, b"\r\n") >= 0 {
        return true;
    }
    if index_sub(key, b" =") >= 0 {
        return true;
    }
    return index_any_bytes(key, b"\"'") >= 0 && index_byte(key, b'=') >= 0;
}

/// Reports whether a string value needs double quotes on output.
fn value_needs_quotes(value: &[u8]) -> bool {
    if value.is_empty() {
        return false;
    }
    if trim_space(value) != value {
        return true;
    }
    if value[0] == b'"' || value[0] == b'\'' {
        return true;
    }
    return index_any_bytes(value, b"\r\n") >= 0;
}

/// Writes bytes through the stream and returns `(written, error)`.
fn write_bytes(w: &mut dyn Stream, data: &[u8]) -> (usize, Option<Error>) {
    let (n, e) = w.write(data);
    match e {
        IO_Error::None => return (n, None),
        IO_Error::Short_Write => return (n, Some(Error::IO_Error(IO_Error::Short_Write))),
        IO_Error::Unsupported => return (n, Some(Error::IO_Error(IO_Error::Unsupported))),
    }
}

/// Writes bytes and adds the count to `n`, returning the first error.
fn write_counted(w: &mut dyn Stream, data: &[u8], n: &mut usize) -> Option<Error> {
    let (written, err) = write_bytes(w, data);
    *n += written;
    return err;
}

///
fn write_quoted_string(w: &mut dyn Stream, bytes: &[u8]) -> (usize, Option<Error>) {
    let mut n = 0usize;
    let e = write_counted(w, b"\"", &mut n);
    if e.is_some() {
        return (n, e);
    }
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' {
            let e = write_counted(w, b"\\\"", &mut n);
            if e.is_some() {
                return (n, e);
            }
        } else if b == b'\\' {
            let e = write_counted(w, b"\\\\", &mut n);
            if e.is_some() {
                return (n, e);
            }
        } else if b == b'\n' {
            let e = write_counted(w, b"\\n", &mut n);
            if e.is_some() {
                return (n, e);
            }
        } else if b == b'\r' {
            let e = write_counted(w, b"\\r", &mut n);
            if e.is_some() {
                return (n, e);
            }
        } else if b == b'\t' {
            let e = write_counted(w, b"\\t", &mut n);
            if e.is_some() {
                return (n, e);
            }
        } else if b < 0x20 || b == 0x7f || b >= 0x80 {
            let hex = b"0123456789abcdef";
            let esc = [b'\\', b'x', hex[(b >> 4) as usize], hex[(b & 0xf) as usize]];
            let e = write_counted(w, &esc, &mut n);
            if e.is_some() {
                return (n, e);
            }
        } else {
            let one = [b];
            let e = write_counted(w, &one, &mut n);
            if e.is_some() {
                return (n, e);
            }
        }
        i += 1;
    }
    let e = write_counted(w, b"\"", &mut n);
    if e.is_some() {
        return (n, e);
    }
    return (n, None);
}

/// Writes a string value with quoting when required.
fn write_string_value(w: &mut dyn Stream, value: &[u8]) -> (usize, Option<Error>) {
    if value_needs_quotes(value) {
        return write_quoted_string(w, value);
    }
    return write_bytes(w, value);
}

/// Trait implemented by value kinds accepted by [`write_pair`].
pub trait Ini_Value {
    /// Writes the value to a stream, returning bytes written and any error.
    fn write_value(&self, w: &mut dyn Stream) -> (usize, Option<Error>);
}

impl Ini_Value for &str {
    fn write_value(&self, w: &mut dyn Stream) -> (usize, Option<Error>) {
        return write_string_value(w, self.as_bytes());
    }
}

impl Ini_Value for &[u8] {
    fn write_value(&self, w: &mut dyn Stream) -> (usize, Option<Error>) {
        return write_string_value(w, self);
    }
}

impl<const N: usize> Ini_Value for &[u8; N] {
    fn write_value(&self, w: &mut dyn Stream) -> (usize, Option<Error>) {
        return write_string_value(w, &self[..]);
    }
}

impl Ini_Value for bool {
    fn write_value(&self, w: &mut dyn Stream) -> (usize, Option<Error>) {
        let s = format!("{}", self);
        return write_bytes(w, s.as_bytes());
    }
}

impl Ini_Value for i32 {
    fn write_value(&self, w: &mut dyn Stream) -> (usize, Option<Error>) {
        let s = format!("{}", self);
        return write_bytes(w, s.as_bytes());
    }
}

impl Ini_Value for i64 {
    fn write_value(&self, w: &mut dyn Stream) -> (usize, Option<Error>) {
        let s = format!("{}", self);
        return write_bytes(w, s.as_bytes());
    }
}

impl Ini_Value for isize {
    fn write_value(&self, w: &mut dyn Stream) -> (usize, Option<Error>) {
        let s = format!("{}", self);
        return write_bytes(w, s.as_bytes());
    }
}

impl Ini_Value for u32 {
    fn write_value(&self, w: &mut dyn Stream) -> (usize, Option<Error>) {
        let s = format!("{}", self);
        return write_bytes(w, s.as_bytes());
    }
}

impl Ini_Value for u64 {
    fn write_value(&self, w: &mut dyn Stream) -> (usize, Option<Error>) {
        let s = format!("{}", self);
        return write_bytes(w, s.as_bytes());
    }
}

impl Ini_Value for usize {
    fn write_value(&self, w: &mut dyn Stream) -> (usize, Option<Error>) {
        let s = format!("{}", self);
        return write_bytes(w, s.as_bytes());
    }
}

impl Ini_Value for f32 {
    fn write_value(&self, w: &mut dyn Stream) -> (usize, Option<Error>) {
        let s = format!("{}", self);
        return write_bytes(w, s.as_bytes());
    }
}

impl Ini_Value for f64 {
    fn write_value(&self, w: &mut dyn Stream) -> (usize, Option<Error>) {
        let s = format!("{}", self);
        return write_bytes(w, s.as_bytes());
    }
}

/// Writes a `[section]` header line, returning bytes written and error.
pub fn write_section(
    w: &mut dyn Stream,
    name: &[u8],
    n_written: Option<&mut usize>,
) -> (usize, Option<Error>) {
    let mut n = 0usize;
    let mut err: Option<Error>;
    if !section_name_ok(name) {
        err = Some(Error::Write_Error(Write_Error::Invalid_Section_Name));
    } else {
        err = write_counted(w, b"[", &mut n);
        if err.is_none() {
            err = write_counted(w, name, &mut n);
        }
        if err.is_none() {
            err = write_counted(w, b"]", &mut n);
        }
        if err.is_none() {
            err = write_counted(w, b"\n", &mut n);
        }
    }
    if let Some(counter) = n_written {
        *counter += n;
    }
    return (n, err);
}

/// Writes a `key = value` line, returning bytes written and error.
pub fn write_pair<T: Ini_Value>(
    w: &mut dyn Stream,
    key: &[u8],
    value: T,
    n_written: Option<&mut usize>,
) -> (usize, Option<Error>) {
    let mut n = 0usize;
    let mut err: Option<Error>;
    if key_needs_quotes(key) {
        let (wn, we) = write_quoted_string(w, key);
        n += wn;
        err = we;
    } else {
        err = write_counted(w, key, &mut n);
    }
    if err.is_none() {
        err = write_counted(w, b" = ", &mut n);
    }
    if err.is_none() {
        let (wn, we) = value.write_value(w);
        n += wn;
        err = we;
    }
    if err.is_none() {
        err = write_counted(w, b"\n", &mut n);
    }
    if let Some(counter) = n_written {
        *counter += n;
    }
    return (n, err);
}

/// Writes every section and pair in `m`, validating all section names first.
pub fn write_map(w: &mut dyn Stream, m: &Map) -> (usize, Option<Error>) {
    for section in m.keys() {
        if !section_name_ok(section) {
            return (
                0,
                Some(Error::Write_Error(Write_Error::Invalid_Section_Name)),
            );
        }
    }
    let mut n = 0usize;
    if let Some(pairs) = m.get(&b""[..]) {
        if pairs.is_empty() {
            let (wn, we) = write_section(w, b"", None);
            n += wn;
            if we.is_some() {
                return (n, we);
            }
        } else {
            let mut key_iter = pairs.keys();
            while let Some(key) = key_iter.next() {
                let value = &pairs[key];
                let (wn, we) = write_pair(w, key, value.as_slice(), None);
                n += wn;
                if we.is_some() {
                    return (n, we);
                }
            }
        }
    }
    let mut section_iter = m.keys();
    while let Some(section) = section_iter.next() {
        if section.is_empty() {
            continue;
        }
        let pairs = &m[section];
        let (wn, we) = write_section(w, section, None);
        n += wn;
        if we.is_some() {
            return (n, we);
        }
        let mut key_iter = pairs.keys();
        while let Some(key) = key_iter.next() {
            let value = &pairs[key];
            let (wn, we) = write_pair(w, key, value.as_slice(), None);
            n += wn;
            if we.is_some() {
                return (n, we);
            }
        }
    }
    return (n, None);
}

/// Serializes a map to an INI byte string.
pub fn save_map_to_string(m: &Map) -> Result<Vec<u8>, Error> {
    struct Buffer_Stream {
        data: Vec<u8>,
    }
    impl Stream for Buffer_Stream {
        fn write(&mut self, p: &[u8]) -> (usize, IO_Error) {
            self.data.extend_from_slice(p);
            return (p.len(), IO_Error::None);
        }
    }
    let mut stream = Buffer_Stream { data: Vec::new() };
    let (_n, err) = write_map(&mut stream, m);
    if let Some(e) = err {
        return Err(e);
    }
    return Ok(stream.data);
}

#[cfg(test)]
mod ini_test;
