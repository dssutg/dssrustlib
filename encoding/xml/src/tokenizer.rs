//!

use crate::{bytes_to_string, Error, Error_Handler, Pos, Silent_Handler, RUNE_ERROR, RUNE_SELF};
use std::format;
use std::string::String;

/// CDATA start delimiter.
pub const CDATA_START: &[u8] = b"<![CDATA[";
/// CDATA end delimiter.
pub const CDATA_END: &[u8] = b"]]>";
/// Comment start delimiter.
pub const COMMENT_START: &[u8] = b"<!--";
/// Comment end delimiter.
pub const COMMENT_END: &[u8] = b"-->";

/// Kind of lexical token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token_Kind {
    /// Invalid or unrecognized token.
    Invalid,
    /// Name/identifier.
    Ident,
    /// Literal token.
    Literal,
    /// Rune token.
    Rune,
    /// String token.
    String,
    /// Double quote.
    Double_Quote,
    /// Single quote.
    Single_Quote,
    /// Colon.
    Colon,
    /// Equals sign.
    Eq,
    /// Less-than sign.
    Lt,
    /// Greater-than sign.
    Gt,
    /// Exclamation mark.
    Exclaim,
    /// Question mark.
    Question,
    /// Hash sign.
    Hash,
    /// Slash.
    Slash,
    /// Dash.
    Dash,
    /// Open bracket.
    Open_Bracket,
    /// Close bracket.
    Close_Bracket,
    /// End of input.
    EOF,
}

/// A lexical token with its source position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    /// Token kind.
    pub kind: Token_Kind,
    /// Token text.
    pub text: String,
    /// Starting position.
    pub pos: Pos,
}

/// Streaming-tolerant XML tokenizer.
pub struct Tokenizer<'s, 'e> {
    /// Source path reported in positions.
    pub path: String,
    /// Input bytes.
    pub src: &'s [u8],
    /// Diagnostic callback.
    pub err: &'e mut dyn Error_Handler,
    /// Current rune, or -1 at end.
    pub ch: i32,
    /// Byte offset of the current rune.
    pub offset: usize,
    /// Byte offset of the next unread rune.
    pub read_offset: usize,
    /// Byte offset of the current line start.
    pub line_offset: usize,
    /// Current line number, starting at 1.
    pub line_count: i32,
    /// Number of reported errors.
    pub error_count: i32,
}

/// Decodes one UTF-8 rune from `b`.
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
        return (RUNE_ERROR, 1);
    }
    return (cp as i32, need + 1);
}

/// Counts occurrences of byte `c` in `s`.
fn count_byte(s: &[u8], c: u8) -> usize {
    let mut count = 0usize;
    let mut i = 0usize;
    while i < s.len() {
        if s[i] == c {
            count += 1;
        }
        i += 1;
    }
    return count;
}

/// Finds the last occurrence of byte `c` in `s`, or -1.
fn last_index_byte(s: &[u8], c: u8) -> i32 {
    let mut i = s.len();
    while i > 0 {
        i -= 1;
        if s[i] == c {
            return i as i32;
        }
    }
    return -1;
}

/// Finds the first occurrence of byte `c` in `s`, or -1.
pub(crate) fn index_byte(s: &[u8], c: u8) -> i32 {
    let mut i = 0usize;
    while i < s.len() {
        if s[i] == c {
            return i as i32;
        }
        i += 1;
    }
    return -1;
}

/// Finds the first occurrence of byte `c` in `s` at or after `from`.
pub(crate) fn index_byte_from(s: &[u8], from: usize, c: u8) -> i32 {
    let mut i = from;
    while i < s.len() {
        if s[i] == c {
            return i as i32;
        }
        i += 1;
    }
    return -1;
}

/// Reports whether `s` starts with `prefix`.
pub(crate) fn starts_with(s: &[u8], prefix: &[u8]) -> bool {
    if s.len() < prefix.len() {
        return false;
    }
    let mut i = 0usize;
    while i < prefix.len() {
        if s[i] != prefix[i] {
            return false;
        }
        i += 1;
    }
    return true;
}

/// Finds the first occurrence of `needle` in `haystack` starting at `from`.
pub(crate) fn index_sub(haystack: &[u8], from: usize, needle: &[u8]) -> i32 {
    if needle.is_empty() || from > haystack.len() || haystack.len() - from < needle.len() {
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

/// Converts a byte offset into a source position.
pub fn offset_to_pos(t: &Tokenizer<'_, '_>, offset: usize) -> Pos {
    let mut line = t.line_count;
    let mut line_offset = t.line_offset;
    if offset < line_offset {
        line -= count_byte(&t.src[offset..line_offset], b'\n') as i32;
        let nl = last_index_byte(&t.src[..offset], b'\n');
        line_offset = (nl + 1) as usize;
    }
    let column = offset as i32 - line_offset as i32 + 1;
    return Pos {
        file: t.path.clone(),
        offset: offset as i32,
        line: line,
        column: column,
    };
}

/// Creates and initializes a tokenizer over `src`.
pub fn new<'s, 'e>(src: &'s [u8], path: &str, err: &'e mut dyn Error_Handler) -> Tokenizer<'s, 'e> {
    let mut t = Tokenizer {
        path: path.to_string(),
        src: src,
        err: err,
        ch: b' ' as i32,
        offset: 0,
        read_offset: 0,
        line_offset: 0,
        line_count: if src.is_empty() { 0 } else { 1 },
        error_count: 0,
    };
    advance_rune(&mut t);
    if t.ch == 0xfeff {
        advance_rune(&mut t);
    }
    return t;
}

/// Initializes a tokenizer over `src`.
pub fn init<'s, 'e>(
    t: &mut Tokenizer<'s, 'e>,
    src: &'s [u8],
    path: &str,
    err: &'e mut dyn Error_Handler,
) {
    t.path = path.to_string();
    t.src = src;
    t.err = err;
    t.ch = b' ' as i32;
    t.offset = 0;
    t.read_offset = 0;
    t.line_offset = 0;
    if src.is_empty() {
        t.line_count = 0;
    } else {
        t.line_count = 1;
    }
    t.error_count = 0;
    advance_rune(t);
    if t.ch == 0xfeff {
        advance_rune(t);
    }
    return;
}

/// Reports an error at `offset`.
pub fn error(t: &mut Tokenizer<'_, '_>, offset: usize, msg: &str) {
    let pos = offset_to_pos(t, offset);
    t.err.handle(pos, msg);
    t.error_count += 1;
    return;
}

/// Advances to the next rune.
pub fn advance_rune(t: &mut Tokenizer<'_, '_>) {
    if t.read_offset < t.src.len() {
        t.offset = t.read_offset;
        if t.ch == b'\n' as i32 {
            t.line_offset = t.offset;
            t.line_count += 1;
        }
        let r0 = t.src[t.read_offset] as i32;
        if r0 == 0 {
            let off = t.offset;
            error(t, off, "illegal character NUL");
        }
        if r0 >= RUNE_SELF as i32 {
            let dec = decode_rune(&t.src[t.read_offset..]);
            let r = dec.0;
            let w = dec.1;
            if r == RUNE_ERROR && w == 1 {
                let off = t.offset;
                error(t, off, "illegal UTF-8 encoding");
            }
            t.read_offset += w;
            t.ch = r;
        } else {
            t.read_offset += 1;
            t.ch = r0;
        }
    } else {
        t.offset = t.src.len();
        if t.ch == b'\n' as i32 {
            t.line_offset = t.offset;
            t.line_count += 1;
        }
        t.ch = -1;
    }
    return;
}

/// Jumps the tokenizer to a byte offset, updating line counters.
pub(crate) fn jump_to(t: &mut Tokenizer<'_, '_>, offset: usize) {
    let start = t.offset;
    if start <= offset && offset <= t.src.len() {
        let skipped = &t.src[start..offset];
        let lines = count_byte(skipped, b'\n');
        if lines > 0 {
            t.line_count += lines as i32;
            let nl = last_index_byte(skipped, b'\n');
            t.line_offset = start + (nl + 1) as usize;
        }
    }
    t.read_offset = offset;
    t.ch = 0;
    advance_rune(t);
    return;
}

/// Peeks a byte relative to `read_offset`; returns 0 out of bounds.
pub fn peek_byte(t: &Tokenizer<'_, '_>, offset: usize) -> u8 {
    if t.read_offset + offset < t.src.len() {
        return t.src[t.read_offset + offset];
    }
    return 0;
}

/// Reports whether `r` is XML whitespace.
pub(crate) fn is_space(r: i32) -> bool {
    return r == b' ' as i32 || r == b'\t' as i32 || r == b'\n' as i32 || r == b'\r' as i32;
}

/// Reports whether `t.ch` is not whitespace.
pub(crate) fn expect_no_space(t: &mut Tokenizer<'_, '_>) -> Error {
    if is_space(t.ch) {
        let off = t.offset;
        error(t, off, "Unexpected whitespace\n");
        return Error::Unexpected_Token;
    }
    return Error::None;
}

/// Skips XML whitespace.
pub fn skip_whitespace(t: &mut Tokenizer<'_, '_>) {
    loop {
        let ch = t.ch;
        if ch == b' ' as i32 || ch == b'\t' as i32 || ch == b'\r' as i32 || ch == b'\n' as i32 {
            advance_rune(t);
            continue;
        }
        return;
    }
}

/// Reports whether `r` is an XML name start letter.
pub fn is_letter(r: i32) -> bool {
    if r < RUNE_SELF as i32 {
        if (r >= b'A' as i32 && r <= b'Z' as i32) || (r >= b'a' as i32 && r <= b'z' as i32) {
            return true;
        }
        return r == b'_' as i32 || r == b':' as i32;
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

/// Reports whether `r` may continue an identifier.
pub fn is_valid_identifier_rune(r: i32) -> bool {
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
    return is_letter(r);
}

/// Scans an XML identifier at the current position.
pub fn scan_identifier(t: &mut Tokenizer<'_, '_>) -> String {
    let offset = t.offset;
    while is_valid_identifier_rune(t.ch) {
        advance_rune(t);
    }
    return bytes_to_string(&t.src[offset..t.offset]);
}

/// Scans the body of a comment, expecting the closing `-->`.
pub fn scan_comment(t: &mut Tokenizer<'_, '_>) -> (String, Error) {
    let offset = t.offset;
    loop {
        advance_rune(t);
        let ch = t.ch;
        if ch < 0 {
            error(t, offset, "[parse] Comment was not terminated\n");
            return (String::new(), Error::Unclosed_Comment);
        }
        let off = t.offset;
        if off >= 1 && off < t.src.len() && t.src[off - 1] == b'-' && t.src[off] == b'-' {
            if peek_byte(t, 0) == b'>' {
                break;
            }
            error(t, off - 1, "Invalid -- sequence in comment.\n");
            return (String::new(), Error::Invalid_Sequence_In_Comment);
        }
    }
    let (_dash, e1) = expect(t, Token_Kind::Dash, false);
    if e1 != Error::None {
        return (String::new(), e1);
    }
    let (_gt, e2) = expect(t, Token_Kind::Gt, false);
    if e2 != Error::None {
        return (String::new(), e2);
    }
    if t.offset < 3 {
        return (String::new(), Error::None);
    }
    let end = t.offset - 3;
    if offset > end {
        return (String::new(), Error::None);
    }
    return (bytes_to_string(&t.src[offset..end]), Error::None);
}

/// Skips a `<![CDATA[...]]>` section if present at the current position.
pub fn skip_cdata(t: &mut Tokenizer<'_, '_>) -> Error {
    if !starts_with(&t.src[t.offset..], CDATA_START) {
        return Error::None;
    }
    let offset = t.offset;
    let start = offset + CDATA_START.len();
    let end = index_sub(&t.src[..], start, CDATA_END);
    if end < 0 {
        error(t, offset, "[skip_cdata] CDATA was not terminated\n");
        return Error::Premature_EOF;
    }
    jump_to(t, end as usize + CDATA_END.len());
    return Error::None;
}

/// Scans a quoted string or body until `close`.
pub fn scan_string(
    t: &mut Tokenizer<'_, '_>,
    offset: usize,
    close: i32,
    consume_close: bool,
    multiline: bool,
    stop_at_comments: bool,
) -> (String, Error) {
    let mut err = Error::None;
    loop {
        let ch = t.ch;
        if ch < 0 {
            let off = t.offset;
            error(t, off, "[scan_string] Premature end of file.\n");
            return (String::new(), Error::Premature_EOF);
        }
        if ch == b'<' as i32 {
            if starts_with(&t.src[t.offset..], CDATA_START) {
                let e = skip_cdata(t);
                if e != Error::None {
                    return (String::new(), e);
                }
                continue;
            } else if !stop_at_comments && starts_with(&t.src[t.offset..], COMMENT_START) {
                let target = t.offset + COMMENT_START.len();
                jump_to(t, target);
                let (_c, e) = scan_comment(t);
                if e != Error::None {
                    return (String::new(), e);
                }
                continue;
            }
        } else if ch == b']' as i32 {
            if close == b'<' as i32 && starts_with(&t.src[t.offset..], CDATA_END) {
                let off = t.offset;
                error(t, off, "[scan_string] `]]>` is not allowed in text\n");
                return (String::new(), Error::Unexpected_Token);
            }
        } else if ch == b'\n' as i32 {
            if !multiline {
                let text = bytes_to_string(&t.src[offset..t.offset]);
                error(
                    t,
                    offset,
                    format!("[scan_string] Not terminated: {:?}\n", text).as_str(),
                );
                err = Error::Invalid_Tag_Value;
                break;
            }
        }
        if t.ch == close {
            break;
        }
        advance_rune(t);
    }
    let mut lit = bytes_to_string(&t.src[offset..t.offset]);
    let mut end = lit.len();
    while end > 0 {
        let b = lit.as_bytes()[end - 1];
        if b == b' ' || b == b'\t' || b == b'\r' || b == b'\n' {
            end -= 1;
        } else {
            break;
        }
    }
    if end < lit.len() {
        lit.truncate(end);
    }
    if consume_close {
        advance_rune(t);
    }
    return (lit, err);
}

/// Peeks the next token without mutating this tokenizer.
pub fn peek<'s, 'e>(t: &Tokenizer<'s, 'e>) -> Token {
    let mut silent = Silent_Handler;
    let mut tmp = Tokenizer {
        path: t.path.clone(),
        src: t.src,
        err: &mut silent,
        ch: t.ch,
        offset: t.offset,
        read_offset: t.read_offset,
        line_offset: t.line_offset,
        line_count: t.line_count,
        error_count: t.error_count,
    };
    return scan(&mut tmp, false);
}

/// Scans the next token.
pub fn scan(t: &mut Tokenizer<'_, '_>, multiline_string: bool) -> Token {
    skip_whitespace(t);
    let offset = t.offset;
    let pos = offset_to_pos(t, offset);
    let mut kind = Token_Kind::Invalid;
    let mut lit: String = String::new();
    let ch = t.ch;
    if is_letter(ch) {
        lit = scan_identifier(t);
        kind = Token_Kind::Ident;
    } else {
        advance_rune(t);
        if ch == -1 {
            kind = Token_Kind::EOF;
        } else if ch == b'<' as i32 {
            kind = Token_Kind::Lt;
        } else if ch == b'>' as i32 {
            kind = Token_Kind::Gt;
        } else if ch == b'!' as i32 {
            kind = Token_Kind::Exclaim;
        } else if ch == b'?' as i32 {
            kind = Token_Kind::Question;
        } else if ch == b'=' as i32 {
            kind = Token_Kind::Eq;
        } else if ch == b'#' as i32 {
            kind = Token_Kind::Hash;
        } else if ch == b'/' as i32 {
            kind = Token_Kind::Slash;
        } else if ch == b'-' as i32 {
            kind = Token_Kind::Dash;
        } else if ch == b':' as i32 {
            kind = Token_Kind::Colon;
        } else if ch == b'[' as i32 {
            kind = Token_Kind::Open_Bracket;
        } else if ch == b']' as i32 {
            kind = Token_Kind::Close_Bracket;
        } else if ch == b'"' as i32 || ch == b'\'' as i32 {
            kind = Token_Kind::Invalid;
            let start = t.offset;
            let res = scan_string(t, start, ch, true, multiline_string, false);
            lit = res.0;
            if res.1 == Error::None {
                kind = Token_Kind::String;
            }
        } else if ch == b'\n' as i32 {
            lit = String::from("\n");
        } else {
            kind = Token_Kind::Invalid;
        }
    }
    if kind != Token_Kind::String && lit.is_empty() {
        lit = bytes_to_string(&t.src[offset..t.offset]);
    }
    return Token {
        kind: kind,
        text: lit,
        pos: pos,
    };
}

/// Scans expecting a particular token kind.
pub fn expect(
    t: &mut Tokenizer<'_, '_>,
    kind: Token_Kind,
    multiline_string: bool,
) -> (Token, Error) {
    let tok = scan(t, multiline_string);
    if tok.kind == kind {
        return (tok, Error::None);
    }
    let off = t.offset;
    error(
        t,
        off,
        format!("Expected {:?}, got {:?}.", kind, tok.kind).as_str(),
    );
    return (tok, Error::Unexpected_Token);
}
