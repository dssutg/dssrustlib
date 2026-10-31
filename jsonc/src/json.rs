// Subset port of the original JSON parser, mirroring exactly the surface
// jsonc and its tests reach: `Value`, `Error`, `Unmarshal_Data_Error`,
// `Unsupported_Type_Error`, `Unmarshal_Error`, `destroy_value`, `parse`
// and `unmarshal`.
//
// Notes on the port:
// - The `Specification` variants mirror the original's enum; the jsonc crate
//   always uses `DEFAULT_SPECIFICATION` (JSON5), so the JSON5 branches are the
//   ones the ported call sites observe.
// - Token positions (`Pos`) are not tracked; they are only reported through
//   `Unsupported_Type_Error{token}`, whose port stores a kind name instead.
// - Explicit allocator plumbing is dropped: the port allocates through std.
// - Reflection-based unmarshalling is expressed as the `FromJson` trait below;
//   the original value-conversion table is mirrored in its impls.
// - `unparse`, `marshal` and `match` have no jsonc-side callers and are not
//   ported.

use std::collections::HashMap;

/// Specification variants: JSON, JSON5, or SJSON (Bitsquid = MJSON = SJSON are aliases).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Specification {
    JSON,
    JSON5,
    SJSON,
}

// DEFAULT_SPECIFICATION is Specification::JSON5
pub const DEFAULT_SPECIFICATION: Specification = Specification::JSON5;

/// Value mirrors the original's variant set: null, integer (i64), float
/// (f64), boolean, string, a dynamic array of Values, and an unordered map
/// of string keys to Values.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Integer(i64),
    Float(f64),
    Boolean(bool),
    String(String),
    Array(Vec<Value>),
    // The original's Object is an unordered map; iteration order is unspecified there too.
    Object(HashMap<String, Value>),
}

/// Error, from the original's types section, kept in source order with its comments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    None,

    EOF, // Not necessarily an error

    // Tokenizing Errors
    Illegal_Character,
    Invalid_Number,
    String_Not_Terminated,
    Invalid_String,
    Invalid_Rune,

    // Parsing Errors
    Unexpected_Token,
    Expected_String_For_Object_Key,
    Duplicate_Object_Key,
    Expected_Colon_After_Key,

    // Allocating Errors
    Invalid_Allocator,
    Out_Of_Memory,
}

/// Unmarshal_Data_Error, from the original's unmarshal layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unmarshal_Data_Error {
    Invalid_Data,
    Invalid_Parameter,
    Non_Pointer_Parameter,
    Multiple_Use_Field,
}

/// Unsupported_Type_Error originally carries a type id and a token; the port
/// stores the type name and a token-kind description as strings, since raw
/// tokens/positions are not carried into the Value layer.
#[derive(Clone, Debug, PartialEq)]
pub struct Unsupported_Type_Error {
    pub id: String,
    pub token: String,
}

/// Unmarshal_Error: one of Error, Unmarshal_Data_Error, or Unsupported_Type_Error.
#[derive(Clone, Debug, PartialEq)]
pub enum Unmarshal_Error {
    Error(Error),
    Unmarshal_Data_Error(Unmarshal_Data_Error),
    Unsupported_Type_Error(Unsupported_Type_Error),
}

/// destroy_value frees the dynamic parts of a Value in the original
/// implementation (Object keys and values, Array elements, Strings). Rust
/// ownership makes it a no-op; it is kept so ported call sites read the same.
#[allow(dead_code)]
pub fn destroy_value(_value: Value) {}

/// UTF-8 constants and code-point primitives (mirroring Go's utf8 package,
/// which the original implementation also mirrored).
pub mod utf8 {
    pub const RUNE_ERROR: i32 = 0xFFFD;
    pub const RUNE_SELF: i32 = 0x80;
    pub const RUNE_BOM: i32 = 0xFEFF;
    pub const RUNE_EOF: i32 = -1;

    pub const SURROGATE_MIN: i32 = 0xD800;
    pub const SURROGATE_MAX: i32 = 0xDFFF;
    // A high/leading surrogate is in range SURROGATE_MIN..SURROGATE_HIGH_MAX,
    // A low/trailing surrogate is in range SURROGATE_LOW_MIN..SURROGATE_MAX.
    pub const SURROGATE_HIGH_MAX: i32 = 0xDBFF;
    pub const SURROGATE_LOW_MIN: i32 = 0xDC00;

    // Port of `utf8::valid_string`: true if the whole input is valid UTF-8.
    pub fn valid_string(data: &[u8]) -> bool {
        std::str::from_utf8(data).is_ok()
    }

    // Port of `utf8::decode_rune_in_string` (mirroring Go's DecodeRuneInString
    // acceptance rules): a malformed sequence yields (RUNE_ERROR, 1) and an
    // empty input yields (RUNE_ERROR, 0).
    pub fn decode_rune_in_string(s: &[u8]) -> (i32, usize) {
        let n = s.len();
        if n < 1 {
            return (RUNE_ERROR, 0);
        }
        let c0 = s[0];
        if (c0 as i32) < RUNE_SELF {
            return (c0 as i32, 1);
        }
        // (size, first continuation byte range) per leading byte
        let (size, lo, hi): (usize, u8, u8) = match c0 {
            0xC2..=0xDF => (2, 0x80, 0xBF),
            0xE0 => (3, 0xA0, 0xBF),
            0xE1..=0xEC => (3, 0x80, 0xBF),
            0xED => (3, 0x80, 0x9F),
            0xEE..=0xEF => (3, 0x80, 0xBF),
            0xF0 => (4, 0x90, 0xBF),
            0xF1..=0xF3 => (4, 0x80, 0xBF),
            0xF4 => (4, 0x80, 0x8F),
            _ => return (RUNE_ERROR, 1),
        };
        if n < size {
            return (RUNE_ERROR, 1);
        }
        let c1 = s[1];
        if !(lo..=hi).contains(&c1) {
            return (RUNE_ERROR, 1);
        }
        if size == 2 {
            // 110xxxxx 10xxxxxx
            let cp = ((((c0 & 0x1F) as u32) << 6) | ((c1 & 0x3F) as u32)) as i32;
            return (cp, 2);
        }
        let c2 = s[2];
        if !(0x80..=0xBF).contains(&c2) {
            return (RUNE_ERROR, 1);
        }
        if size == 3 {
            // 1110xxxx 10xxxxxx 10xxxxxx
            let cp = ((((c0 & 0x0F) as u32) << 12)
                | (((c1 as u32) & 0x3F) << 6)
                | ((c2 as u32) & 0x3F)) as i32;
            return (cp, 3);
        }
        let c3 = s[3];
        if !(0x80..=0xBF).contains(&c3) {
            return (RUNE_ERROR, 1);
        }
        // 11110xxx 10xxxxxx 10xxxxxx 10xxxxxx
        let cp = ((((c0 & 0x07) as u32) << 18)
            | (((c1 as u32) & 0x3F) << 12)
            | (((c2 as u32) & 0x3F) << 6)
            | ((c3 as u32) & 0x3F)) as i32;
        (cp, 4)
    }

    // Port of `utf8::encode_rune`: invalid code points are encoded as RUNE_ERROR.
    pub fn encode_rune(r: i32) -> ([u8; 4], usize) {
        let mut r = r;
        let mut buf: [u8; 4] = [0, 0, 0, 0];
        let i = r as u32;
        const MASK: u8 = 0x3f;
        if i <= (1 << 7) - 1 {
            buf[0] = i as u8;
            return (buf, 1);
        }
        if i <= (1 << 11) - 1 {
            buf[0] = 0xc0 | ((r >> 6) as u8);
            buf[1] = 0x80 | ((r as u8) & MASK);
            return (buf, 2);
        }

        // Invalid or Surrogate range
        if i > 0x0010ffff || (0xd800..=0xdfff).contains(&i) {
            r = 0xfffd;
        }

        if i <= (1 << 16) - 1 {
            buf[0] = 0xe0 | ((r >> 12) as u8);
            buf[1] = 0x80 | (((r >> 6) as u8) & MASK);
            buf[2] = 0x80 | ((r as u8) & MASK);
            return (buf, 3);
        }

        buf[0] = 0xf0 | ((r >> 18) as u8);
        buf[1] = 0x80 | (((r >> 12) as u8) & MASK);
        buf[2] = 0x80 | (((r >> 6) as u8) & MASK);
        buf[3] = 0x80 | ((r as u8) & MASK);
        (buf, 4)
    }
}

/// `decode_surrogate_pair`: combines a UTF-16 surrogate pair into a code point.
pub mod utf16 {
    use super::utf8;

    pub fn decode_surrogate_pair(r1: i32, r2: i32) -> i32 {
        if utf8::SURROGATE_MIN <= r1
            && r1 < utf8::SURROGATE_LOW_MIN
            && utf8::SURROGATE_LOW_MIN <= r2
            && r2 <= utf8::SURROGATE_MAX
        {
            return ((r1 - utf8::SURROGATE_MIN) << 10) | ((r2 - utf8::SURROGATE_LOW_MIN) + 0x10000);
        }
        utf8::RUNE_ERROR
    }
}

// The string/number conversion helpers the token layer needs.

// Port of the prefix-tolerant i128 integer parser (the i64 twin shares the
// same loop, byte-for-byte). Mirror shape: the loop stops
// at the first byte whose digit value is out of the base, so a malformed tail
// still yields the partial accumulator, which callers that ignore the ok
// boolean (parse_value, the Integer conversion arm) use; callers that
// check ok reject it. The wrapping accumulation
// matches the original's silent wrap.
//
// Port of the digit-value helper: non-digit bytes yield 16, which no supported base
// accepts except the base-16 digits themselves.
fn digit_value(c: u8) -> i128 {
    match c {
        b'0'..=b'9' => (c - b'0') as i128,
        b'a'..=b'z' => (c - b'a' + 10) as i128,
        b'A'..=b'Z' => (c - b'A' + 10) as i128,
        _ => 16,
    }
}

fn parse_prefixed_i128(str_: &[u8]) -> (i128, bool) {
    let mut s = str_;
    let mut value: i128 = 0;
    if s.is_empty() {
        return (0, false);
    }

    let mut neg = false;
    if s.len() > 1 {
        match s[0] {
            b'-' => {
                neg = true;
                s = &s[1..];
            }
            b'+' => {
                s = &s[1..];
            }
            _ => {}
        }
    }

    let mut base: i128 = 10;
    if s.len() > 2 && s[0] == b'0' {
        match s[1] {
            b'b' => {
                base = 2;
                s = &s[2..];
            }
            b'o' => {
                base = 8;
                s = &s[2..];
            }
            b'd' => {
                base = 10;
                s = &s[2..];
            }
            b'z' => {
                base = 12;
                s = &s[2..];
            }
            b'x' => {
                base = 16;
                s = &s[2..];
            }
            _ => {}
        }
    }

    let mut i: usize = 0;
    while i < s.len() {
        // (the original iterates over code points; only ASCII characters carry digit values, so a
        // byte loop behaves identically)
        let c = s[i];
        if c == b'_' {
            i += 1;
            continue;
        }
        let v = digit_value(c);
        if v >= base {
            break;
        }
        value = value.wrapping_mul(base).wrapping_add(v);
        i += 1;
    }
    let leftover = &s[i..];

    if neg {
        value = -value;
    }
    (value, leftover.is_empty())
}

// parse_i64 (the two-width overload group resolves to the prefixed parser
// here). The
// i64 twin truncates the same accumulator to the low 64 bits, wrapping like
// the original's i64 arithmetic; every caller in the port drops the ok boolean.
fn strconv_parse_i64(s: &[u8]) -> i64 {
    parse_prefixed_i128(s).0 as i64
}

// Port of the original's f64 parser (decimal only; malformed tokens become 0.0 with
// the boolean failure callers ignore — e.g. hexadecimal tokens become 0).
fn strconv_parse_f64(s: &[u8]) -> f64 {
    std::str::from_utf8(s)
        .ok()
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0)
}

/// Token_Kind, from the original's tokenizer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token_Kind {
    Invalid,
    EOF,

    Null,
    False,
    True,

    Infinity,
    NaN,

    Ident,

    Integer,
    Float,
    String,

    Colon,
    Comma,

    Open_Brace,
    Close_Brace,

    Open_Bracket,
    Close_Bracket,
}

/// Token, from the original's tokenizer (the position it packed into each
/// token is not tracked by the port).
#[derive(Clone, Copy, Debug)]
struct Token<'a> {
    kind: Token_Kind,
    text: &'a [u8],
}

impl<'a> Token<'a> {
    fn invalid() -> Token<'a> {
        Token {
            kind: Token_Kind::Invalid,
            text: &[],
        }
    }
}

/// Tokenizer, from the original's tokenizer (the position bookkeeping is dropped; the port
/// keeps only the byte offset).
struct Tokenizer<'a> {
    data: &'a [u8],
    offset: usize,
    r: i32,   // current code point (or -1 at EOF)
    w: usize, // current code point's width in bytes
    spec: Specification,
    parse_integers: bool,
    insert_comma: bool,
}

// Port of make_tokenizer: advances past the first code point and a leading BOM.
fn make_tokenizer(data: &[u8], spec: Specification, parse_integers: bool) -> Tokenizer<'_> {
    let mut t = Tokenizer {
        data,
        offset: 0,
        r: utf8::RUNE_EOF,
        w: 0,
        spec,
        parse_integers,
        insert_comma: false,
    };
    next_rune(&mut t);
    if t.r == utf8::RUNE_BOM {
        next_rune(&mut t);
    }
    t
}

// Port of next_rune.
fn next_rune(t: &mut Tokenizer<'_>) -> i32 {
    if t.offset >= t.data.len() {
        t.r = utf8::RUNE_EOF;
    } else {
        t.offset += t.w;
        let (r, w) = utf8::decode_rune_in_string(&t.data[t.offset..]);
        t.r = r;
        t.w = w;
        // (the original's column bookkeeping lives here)
        if t.offset >= t.data.len() {
            t.r = utf8::RUNE_EOF;
        }
    }
    t.r
}

// Port of the nested helpers of get_token.

fn skip_digits(t: &mut Tokenizer<'_>) {
    while t.offset < t.data.len() {
        if '0' as i32 <= t.r && t.r <= '9' as i32 {
            // Okay
        } else {
            return;
        }
        next_rune(t);
    }
}

fn skip_hex_digits(t: &mut Tokenizer<'_>) {
    while t.offset < t.data.len() {
        next_rune(t);
        let r = t.r;
        if !(('0' as i32..=('9') as i32).contains(&r)
            || ('a' as i32..=('f') as i32).contains(&r)
            || ('A' as i32..=('F') as i32).contains(&r))
        {
            return;
        }
    }
}

fn scan_escape(t: &mut Tokenizer<'_>) -> bool {
    let r = t.r;
    if r == '"' as i32
        || r == '\'' as i32
        || r == '\\' as i32
        || r == '/' as i32
        || r == 'b' as i32
        || r == 'n' as i32
        || r == 'r' as i32
        || r == 't' as i32
        || r == 'f' as i32
    {
        next_rune(t);
        return true;
    }
    if r == 'u' as i32 {
        // Expect 4 hexadecimal digits
        for _ in 0..4 {
            let r = next_rune(t);
            if !(('0' as i32..=('9') as i32).contains(&r)
                || ('a' as i32..=('f') as i32).contains(&r)
                || ('A' as i32..=('F') as i32).contains(&r))
            {
                return false;
            }
        }
        return true;
    }
    // Ignore the next code point regardless
    next_rune(t);
    false
}

// skip_whitespace (under Specification::JSON the extra space code points are excluded).
fn skip_whitespace(t: &mut Tokenizer<'_>, on_newline: bool) {
    'ws_loop: while t.offset < t.data.len() {
        match t.r {
            // ' ', '\t', '\v', '\f', '\r'
            0x20 | 0x09 | 0x0B | 0x0C | 0x0D => {
                next_rune(t);
            }
            0x0A => {
                if on_newline {
                    break 'ws_loop;
                }
                // (line/column bookkeeping lives here in the original)
                next_rune(t);
            }
            _ => {
                if t.spec != Specification::JSON {
                    // 0x2028, 0x2029, 0xFEFF
                    if t.r == 0x2028 || t.r == 0x2029 || t.r == 0xFEFF {
                        next_rune(t);
                        continue 'ws_loop;
                    }
                }
                break 'ws_loop;
            }
        }
    }
}

fn skip_to_next_line(t: &mut Tokenizer<'_>) {
    while t.offset < t.data.len() {
        let r = next_rune(t);
        if r == 0x0A {
            return;
        }
    }
}

fn skip_alphanum(t: &mut Tokenizer<'_>) {
    while t.offset < t.data.len() {
        if ('A' as i32..=('Z') as i32).contains(&t.r)
            || ('a' as i32..=('z') as i32).contains(&t.r)
            || ('0' as i32..=('9') as i32).contains(&t.r)
            || t.r == '_' as i32
        {
            next_rune(t);
            continue;
        }

        return;
    }
}

const UPPER_A: i32 = 0x41;
const UPPER_Z: i32 = 0x5A;
const LOWER_A: i32 = 0x61;
const LOWER_Z: i32 = 0x7A;
const DIGIT_0: i32 = 0x30;
const DIGIT_9: i32 = 0x39;

// Port of the number-classification body of get_token (the validity
// bookkeeping, which no parser call site reads, is omitted).
fn scan_number_kind(t: &mut Tokenizer<'_>, start: usize, curr_rune: i32) -> Token_Kind {
    let mut kind = if t.parse_integers {
        Token_Kind::Integer
    } else {
        Token_Kind::Float
    };
    if t.spec != Specification::JSON {
        // Hexadecimal Numbers
        if curr_rune == '0' as i32 && (t.r == 'x' as i32 || t.r == 'X' as i32) {
            next_rune(t);
            skip_hex_digits(t);
            return kind;
        }
    }

    skip_digits(t);

    if t.r == '.' as i32 {
        kind = Token_Kind::Float;
        next_rune(t);
        skip_digits(t);
    }
    if t.r == 'e' as i32 || t.r == 'E' as i32 {
        kind = Token_Kind::Float;
        let r = next_rune(t);
        if r == '+' as i32 || r == '-' as i32 {
            next_rune(t);
        }
        skip_digits(t);
    }

    let _ = &t.data[start..t.offset];
    kind
}

// Port of the string-scan body of get_token.
fn scan_string_kind(t: &mut Tokenizer<'_>, quote: i32, err: &mut Error) -> Token_Kind {
    let kind = Token_Kind::String;
    while t.offset < t.data.len() {
        let r = t.r;
        if r == 0x0A || r < 0 {
            *err = Error::String_Not_Terminated;
            break;
        }
        next_rune(t);
        if r == quote {
            break;
        }
        if r == '\\' as i32 {
            let _ = scan_escape(t);
        }
    }
    kind
}

// Port of get_token (token-level errors that every parser call site
// discards are still produced here; only token kinds drive the parse).
fn get_token<'a>(t: &mut Tokenizer<'a>) -> (Token<'a>, Error) {
    skip_whitespace(t, t.insert_comma);

    let start = t.offset; // (the original also records the token's position here)
    let mut token = Token::invalid();
    let mut err = Error::None;

    let curr_rune = t.r;
    next_rune(t);

    'block: {
        if curr_rune == utf8::RUNE_ERROR {
            err = Error::Illegal_Character;
        } else if curr_rune == utf8::RUNE_EOF || curr_rune == 0 {
            token.kind = Token_Kind::EOF;
            err = Error::EOF;
        } else if curr_rune == 0x0A {
            t.insert_comma = false;
            token.kind = Token_Kind::Comma;
            token.text = b",";
            return (token, err);
        } else if (UPPER_A..=UPPER_Z).contains(&curr_rune)
            || (LOWER_A..=LOWER_Z).contains(&curr_rune)
            || curr_rune == '_' as i32
        {
            token.kind = Token_Kind::Ident;

            skip_alphanum(t);

            // (the original switches on the scanned text)
            let str_ = &t.data[start..t.offset];
            if str_ == b"null" {
                token.kind = Token_Kind::Null;
            } else if str_ == b"false" {
                token.kind = Token_Kind::False;
            } else if str_ == b"true" {
                token.kind = Token_Kind::True;
            } else if t.spec != Specification::JSON {
                if str_ == b"Infinity" {
                    token.kind = Token_Kind::Infinity;
                } else if str_ == b"NaN" {
                    token.kind = Token_Kind::NaN;
                }
            }
        } else if curr_rune == '+' as i32 || curr_rune == '-' as i32 {
            // (the '+' case sets the error and falls through into the '-' case
            // for every specification except strict JSON)
            if curr_rune == '+' as i32 {
                err = Error::Illegal_Character;
                if t.spec == Specification::JSON {
                    break 'block;
                }
            }

            if ('0' as i32..=('9') as i32).contains(&t.r) {
                // Okay
            } else {
                // Illegal use of +/-
                err = Error::Illegal_Character;

                if t.spec != Specification::JSON {
                    if t.r == 'I' as i32 || t.r == 'N' as i32 {
                        skip_alphanum(t);
                    }
                    let str_ = &t.data[start..t.offset];
                    if str_ == b"-Infinity" {
                        token.kind = Token_Kind::Infinity;
                    } else if str_ == b"-NaN" {
                        token.kind = Token_Kind::NaN;
                    }
                }
                break 'block;
            }
            token.kind = scan_number_kind(t, start, curr_rune);
        } else if (DIGIT_0..=DIGIT_9).contains(&curr_rune) {
            token.kind = scan_number_kind(t, start, curr_rune);
        } else if curr_rune == '.' as i32 {
            err = Error::Illegal_Character;
            if t.spec != Specification::JSON {
                // Allow leading decimal point
                skip_digits(t);
                if t.r == 'e' as i32 || t.r == 'E' as i32 {
                    let r = next_rune(t);
                    if r == '+' as i32 || r == '-' as i32 {
                        next_rune(t);
                    }
                    skip_digits(t);
                }
                // (the original would raise Invalid_Number here but its
                // parser discards this error unconditionally, so it is omitted)
            }
        } else if curr_rune == '\'' as i32 {
            err = Error::Illegal_Character;
            if t.spec == Specification::JSON {
                break 'block;
            }
            // (fallthrough into the '"' handling)
            token.kind = scan_string_kind(t, curr_rune, &mut err);
        } else if curr_rune == '"' as i32 {
            token.kind = scan_string_kind(t, curr_rune, &mut err);
        } else if curr_rune == ',' as i32 {
            token.kind = Token_Kind::Comma;
            t.insert_comma = false;
        } else if curr_rune == ':' as i32 {
            token.kind = Token_Kind::Colon;
        } else if curr_rune == '{' as i32 {
            token.kind = Token_Kind::Open_Brace;
        } else if curr_rune == '}' as i32 {
            token.kind = Token_Kind::Close_Brace;
        } else if curr_rune == '[' as i32 {
            token.kind = Token_Kind::Open_Bracket;
        } else if curr_rune == ']' as i32 {
            token.kind = Token_Kind::Close_Bracket;
        } else if curr_rune == '=' as i32 {
            // (MJSON only; MJSON is an alias of SJSON)
            if t.spec == Specification::SJSON {
                token.kind = Token_Kind::Colon;
            } else {
                err = Error::Illegal_Character;
            }
        } else if curr_rune == '/' as i32 {
            err = Error::Illegal_Character;
            if t.spec != Specification::JSON {
                if t.r == '/' as i32 {
                    // Single-line comments
                    skip_to_next_line(t);
                    return get_token(t);
                } else if t.r == '*' as i32 {
                    // None-nested multi-line comments
                    while t.offset < t.data.len() {
                        if next_rune(t) == '*' as i32 {
                            if next_rune(t) == '/' as i32 {
                                next_rune(t);
                                return get_token(t);
                            }
                        }
                    }
                    err = Error::EOF;
                }
            }
        } else {
            err = Error::Illegal_Character;
        }
    }

    token.text = &t.data[start..t.offset];

    if t.spec == Specification::SJSON {
        // (MJSON comma-insertion bookkeeping in the original; unreachable for the
        // JSON5 specification the jsonc crate uses)
        match token.kind {
            Token_Kind::Invalid => {}
            Token_Kind::EOF => t.insert_comma = false,
            Token_Kind::Colon
            | Token_Kind::Comma
            | Token_Kind::Open_Brace
            | Token_Kind::Open_Bracket => t.insert_comma = false,
            _ => t.insert_comma = true,
        }
    }

    (token, err)
}

/// Parser, from the original's parser (the allocator field is dropped; the port
/// allocates through std).
struct Parser<'a> {
    tok: Tokenizer<'a>,
    prev_token: Token<'a>,
    curr_token: Token<'a>,
    spec: Specification,
    // (shim-only: parse/parse_object_body duplicate-keys behaviour; `parse`
    // checks like the original's default path, `unmarshal` tolerates and keeps
    // the last value like its struct/map unmarshal loops)
    check_duplicates: bool,
}

// make_parser (the original's two entry points share one body: bytes and
// strings are the same UTF-8 bytes in the port).
fn make_parser(data: &[u8], spec: Specification, parse_integers: bool) -> Parser<'_> {
    make_parser_checked(data, spec, parse_integers, true)
}

fn make_parser_checked(
    data: &[u8],
    spec: Specification,
    parse_integers: bool,
    check_duplicates: bool,
) -> Parser<'_> {
    let mut p = Parser {
        tok: make_tokenizer(data, spec, parse_integers),
        prev_token: Token::invalid(),
        curr_token: Token::invalid(),
        spec,
        check_duplicates,
    };
    let _ = advance_token(&mut p);
    p
}

// Port of advance_token (the original returns the previous token and the tokenizer
// error; every call site in the ported subset discards both).
fn advance_token<'a>(p: &mut Parser<'a>) -> (Token<'a>, Error) {
    p.prev_token = p.curr_token;
    let (curr, err) = get_token(&mut p.tok);
    p.curr_token = curr;
    (p.prev_token, err)
}

// Port of allow_token.
fn allow_token(p: &mut Parser<'_>, kind: Token_Kind) -> bool {
    if p.curr_token.kind == kind {
        let _ = advance_token(p);
        return true;
    }
    false
}

// Port of expect_token.
fn expect_token(p: &mut Parser<'_>, kind: Token_Kind) -> Error {
    let prev = p.curr_token;
    let _ = advance_token(p);
    if prev.kind == kind {
        return Error::None;
    }
    Error::Unexpected_Token
}

// Port of parse_colon.
fn parse_colon(p: &mut Parser<'_>) -> Error {
    let colon_err = expect_token(p, Token_Kind::Colon);
    if colon_err == Error::None {
        return Error::None;
    }
    Error::Expected_Colon_After_Key
}

// Port of parse_comma.
fn parse_comma(p: &mut Parser<'_>) -> bool {
    match p.spec {
        Specification::JSON5 | Specification::SJSON => {
            if allow_token(p, Token_Kind::Comma) {
                return false;
            }
            false
        }
        Specification::JSON => {
            if !allow_token(p, Token_Kind::Comma) {
                return true;
            }
            false
        }
    }
}

// Port of parse_value; the nil-with-error return is expressed as Value::Null.
fn parse_value(p: &mut Parser<'_>) -> (Value, Error) {
    let token = p.curr_token;
    match token.kind {
        Token_Kind::Null => {
            let _ = advance_token(p);
            return (Value::Null, Error::None);
        }
        Token_Kind::False => {
            let _ = advance_token(p);
            return (Value::Boolean(false), Error::None);
        }
        Token_Kind::True => {
            let _ = advance_token(p);
            return (Value::Boolean(true), Error::None);
        }

        Token_Kind::Integer => {
            let _ = advance_token(p);
            let i = strconv_parse_i64(token.text);
            return (Value::Integer(i), Error::None);
        }
        Token_Kind::Float => {
            let _ = advance_token(p);
            let f = strconv_parse_f64(token.text);
            return (Value::Float(f), Error::None);
        }

        Token_Kind::Ident => {
            if p.spec == Specification::SJSON {
                let _ = advance_token(p);
                return (Value::String(clone_string(token.text)), Error::None);
            }
        }

        Token_Kind::String => {
            let _ = advance_token(p);
            return (
                Value::String(unquote_string(token.text, p.spec)),
                Error::None,
            );
        }

        Token_Kind::Open_Brace => {
            return parse_object(p);
        }

        Token_Kind::Open_Bracket => {
            return parse_array(p);
        }

        _ => {}
    }

    if p.spec != Specification::JSON {
        if p.curr_token.kind == Token_Kind::Infinity {
            let _ = allow_token(p, Token_Kind::Infinity);
            // NOTE: 0x7ff0000000000000
            let inf: u64 = if token.text[0] == b'-' {
                0xfff0000000000000
            } else {
                0x7ff0000000000000
            };
            return (Value::Float(f64::from_bits(inf)), Error::None);
        }
        if p.curr_token.kind == Token_Kind::NaN {
            let _ = allow_token(p, Token_Kind::NaN);
            // NOTE: 0x7ff7ffffffffffff
            let nan: u64 = if token.text[0] == b'-' {
                0xfff7ffffffffffff
            } else {
                0x7ff7ffffffffffff
            };
            return (Value::Float(f64::from_bits(nan)), Error::None);
        }
    }

    let _ = advance_token(p);
    (Value::Null, Error::Unexpected_Token)
}

// Port of parse_array.
fn parse_array(p: &mut Parser<'_>) -> (Value, Error) {
    let open_err = expect_token(p, Token_Kind::Open_Bracket);
    if open_err != Error::None {
        return (Value::Null, open_err);
    }

    let mut array: Vec<Value> = Vec::new();

    while p.curr_token.kind != Token_Kind::Close_Bracket {
        let (elem, err) = parse_value(p);
        if err != Error::None {
            // (the original's error-path defer destroys the partial array; the Vec drop
            // provides the same ownership semantics here)
            return (Value::Null, err);
        }
        array.push(elem);

        if parse_comma(p) {
            break;
        }
    }

    let close_err = expect_token(p, Token_Kind::Close_Bracket);
    if close_err != Error::None {
        return (Value::Null, close_err);
    }
    (Value::Array(array), Error::None)
}

// Port of clone_string (the original appends a NUL terminator for C-string
// conversions, which nothing here relies on).
fn clone_string(s: &[u8]) -> String {
    String::from_utf8(s.to_vec()).unwrap()
}

// Port of parse_object_key.
fn parse_object_key(p: &mut Parser<'_>) -> (String, Error) {
    let tok = p.curr_token;
    if p.spec != Specification::JSON {
        if allow_token(p, Token_Kind::Ident) {
            return (clone_string(tok.text), Error::None);
        }
    }
    let tok_err = expect_token(p, Token_Kind::String);
    if tok_err != Error::None {
        return (String::new(), Error::Expected_String_For_Object_Key);
    }
    (unquote_string(tok.text, p.spec), Error::None)
}

// Port of parse_object_body.
fn parse_object_body(p: &mut Parser<'_>, end_token: Token_Kind) -> (HashMap<String, Value>, Error) {
    let mut obj: HashMap<String, Value> = HashMap::new();

    while p.curr_token.kind != end_token {
        let (key, key_err) = parse_object_key(p);
        if key_err != Error::None {
            // (the original's defer-based bookkeeping frees a key that was not
            // stored; the String drop provides the same ownership
            // semantics here)
            return (obj, key_err);
        }

        let colon_err = parse_colon(p);
        if colon_err != Error::None {
            return (obj, colon_err);
        }
        let (elem, elem_err) = parse_value(p);
        if elem_err != Error::None {
            return (obj, elem_err);
        }

        if p.check_duplicates && obj.contains_key(&key) {
            return (obj, Error::Duplicate_Object_Key);
        }

        // NOTE(gonz): There are code paths for which this traversal ends up
        // inserting empty key/values into the object and for those we do not
        // want to allocate anything
        if !key.is_empty() {
            obj.insert(key, elem);
        }

        if parse_comma(p) {
            break;
        }
    }
    (obj, Error::None)
}

// Port of parse_object.
fn parse_object(p: &mut Parser<'_>) -> (Value, Error) {
    let open_err = expect_token(p, Token_Kind::Open_Brace);
    if open_err != Error::None {
        return (Value::Null, open_err);
    }
    let (obj, body_err) = parse_object_body(p, Token_Kind::Close_Brace);
    if body_err != Error::None {
        return (Value::Null, body_err);
    }
    let close_err = expect_token(p, Token_Kind::Close_Brace);
    if close_err != Error::None {
        return (Value::Null, close_err);
    }
    (Value::Object(obj), Error::None)
}

// IMPORTANT NOTE(bill): unquote_string assumes a mostly valid string
fn unquote_string(token: &[u8], spec: Specification) -> String {
    // get_u2_rune
    fn get_u2_rune(s: &[u8]) -> i32 {
        if s.len() < 4 || s[0] != b'\\' || s[1] != b'x' {
            return -1;
        }

        let mut r: i32 = 0;
        for &c in &s[2..4] {
            let x: i32 = match c {
                b'0'..=b'9' => (c - b'0') as i32,
                b'a'..=b'f' => (c - b'a' + 10) as i32,
                b'A'..=b'F' => (c - b'A' + 10) as i32,
                _ => return -1,
            };
            r = r * 16 + x;
        }
        r
    }
    // get_u4_rune
    fn get_u4_rune(s: &[u8]) -> i32 {
        if s.len() < 6 || s[0] != b'\\' || s[1] != b'u' {
            return -1;
        }

        let mut r: i32 = 0;
        for &c in &s[2..6] {
            let x: i32 = match c {
                b'0'..=b'9' => (c - b'0') as i32,
                b'a'..=b'f' => (c - b'a' + 10) as i32,
                b'A'..=b'F' => (c - b'A' + 10) as i32,
                _ => return -1,
            };
            r = r * 16 + x;
        }
        r
    }

    let len = token.len();
    if len <= 2 {
        return String::new();
    }
    let quote = token[0];
    if token[0] != token[len - 1] {
        // Invalid string
        return String::new();
    }
    let s = &token[1..len - 1];

    let mut i: usize = 0;
    while i < s.len() {
        let c = s[i];
        if c == b'\\' || c == quote || c < b' ' {
            break;
        }
        if (c as i32) < utf8::RUNE_SELF {
            i += 1;
            continue;
        }
        let (r, w) = utf8::decode_rune_in_string(&s[i..]);
        if r == utf8::RUNE_ERROR && w == 1 {
            break;
        }
        i += w;
    }
    if i == s.len() {
        return clone_string(s);
    }

    // A byte that is not valid UTF-8 is replaced by utf8.RUNE_ERROR, which encodes
    // wider than the single byte it stands in for, so a string holding several of
    // them unquotes to more bytes than it was quoted in. Nothing else in the loop
    // below grows its input: a two-byte escape like \n writes one byte, \xXX writes
    // at most two for four, \uXXXX at most three for six, and a surrogate pair four
    // for twelve.
    let mut b: Vec<u8> = Vec::new();
    b.extend_from_slice(&s[0..i]);

    'ws_loop: while i < s.len() {
        let c = s[i];
        if c == b'\\' {
            i += 1;
            if i >= s.len() {
                break 'ws_loop;
            }
            match s[i] {
                b'"' | b'\'' | b'\\' | b'/' => {
                    b.push(s[i]);
                    i += 1;
                }

                b'b' => {
                    b.push(0x08);
                    i += 1;
                }
                b'f' => {
                    b.push(0x0C);
                    i += 1;
                }
                b'r' => {
                    b.push(0x0D);
                    i += 1;
                }
                b't' => {
                    b.push(0x09);
                    i += 1;
                }
                b'n' => {
                    b.push(0x0A);
                    i += 1;
                }
                b'u' => {
                    i -= 1; // Include the \u in the check for sanity sake
                    let mut r = get_u4_rune(&s[i..]);
                    if r < 0 {
                        break 'ws_loop;
                    }
                    i += 6;

                    // If this is a surrogate pair, decode as such by taking the next code point too.
                    if r >= utf8::SURROGATE_MIN
                        && r <= utf8::SURROGATE_HIGH_MAX
                        && s.len() > i + 2
                        && &s[i..i + 2] == b"\\u"
                    {
                        let r2 = get_u4_rune(&s[i..]);
                        if r2 >= utf8::SURROGATE_LOW_MIN && r2 <= utf8::SURROGATE_MAX {
                            i += 6;
                            r = utf16::decode_surrogate_pair(r, r2);
                        }
                    }

                    let (buf, buf_width) = utf8::encode_rune(r);
                    b.extend_from_slice(&buf[..buf_width]);
                }
                b'0' => {
                    if spec != Specification::JSON {
                        b.push(0x00);
                        i += 1;
                    } else {
                        break 'ws_loop;
                    }
                }
                b'v' => {
                    if spec != Specification::JSON {
                        b.push(0x0B);
                        i += 1;
                    } else {
                        break 'ws_loop;
                    }
                }

                b'x' => {
                    if spec != Specification::JSON {
                        i -= 1; // Include the \x in the check for sanity sake
                        let r = get_u2_rune(&s[i..]);
                        if r < 0 {
                            break 'ws_loop;
                        }
                        i += 4;

                        let (buf, buf_width) = utf8::encode_rune(r);
                        b.extend_from_slice(&buf[..buf_width]);
                    } else {
                        break 'ws_loop;
                    }
                }
                _ => break 'ws_loop,
            }
        } else if c == quote || c < b' ' {
            break 'ws_loop;
        } else if (c as i32) < utf8::RUNE_SELF {
            b.push(c);
            i += 1;
        } else {
            let (r, width) = utf8::decode_rune_in_string(&s[i..]);
            i += width;

            let (buf, buf_width) = utf8::encode_rune(r);
            // If we have an invalid utf8 character, width can be smaller than the width of RUNE_ERROR
            b.extend_from_slice(&buf[..buf_width]);
        }
    }

    // The port only writes valid UTF-8 bytes (mirroring `utf8::encode_rune`),
    // so the unquoted result is itself valid UTF-8.
    String::from_utf8(b).unwrap()
}

// Validator section.

// NOTE(bill): is_valid will not check for duplicate keys
fn is_valid(data: &[u8], spec: Specification, parse_integers: bool) -> bool {
    let mut p = make_parser(data, spec, parse_integers);

    match p.spec {
        Specification::JSON => validate_value(&mut p),
        Specification::JSON5 => validate_value(&mut p),
        Specification::SJSON => {
            if p.curr_token.kind == Token_Kind::Ident || p.curr_token.kind == Token_Kind::String {
                return validate_object_body(&mut p, Token_Kind::EOF);
            }
            validate_value(&mut p)
        }
    }
}

fn validate_object_key(p: &mut Parser<'_>) -> bool {
    if p.spec != Specification::JSON {
        if allow_token(p, Token_Kind::Ident) {
            return true;
        }
    }
    let err = expect_token(p, Token_Kind::String);
    err == Error::None
}

fn validate_object_body(p: &mut Parser<'_>, end_token: Token_Kind) -> bool {
    while p.curr_token.kind != end_token {
        if !validate_object_key(p) {
            return false;
        }
        if parse_colon(p) != Error::None {
            return false;
        }
        if !validate_value(p) {
            return false;
        }

        if parse_comma(p) {
            break;
        }
    }
    true
}

fn validate_object(p: &mut Parser<'_>) -> bool {
    if expect_token(p, Token_Kind::Open_Brace) != Error::None {
        return false;
    }

    if !validate_object_body(p, Token_Kind::Close_Brace) {
        return false;
    }

    if expect_token(p, Token_Kind::Close_Brace) != Error::None {
        return false;
    }
    true
}

fn validate_array(p: &mut Parser<'_>) -> bool {
    if expect_token(p, Token_Kind::Open_Bracket) != Error::None {
        return false;
    }

    while p.curr_token.kind != Token_Kind::Close_Bracket {
        if !validate_value(p) {
            return false;
        }

        if parse_comma(p) {
            break;
        }
    }

    if expect_token(p, Token_Kind::Close_Bracket) != Error::None {
        return false;
    }

    true
}

fn validate_value(p: &mut Parser<'_>) -> bool {
    let token = p.curr_token;

    match token.kind {
        Token_Kind::Null | Token_Kind::False | Token_Kind::True => {
            let _ = advance_token(p);
            true
        }
        Token_Kind::Integer | Token_Kind::Float => {
            let _ = advance_token(p);
            true
        }
        Token_Kind::String => {
            let _ = advance_token(p);
            is_valid_string_literal(token.text, p.spec)
        }

        Token_Kind::Open_Brace => validate_object(p),

        Token_Kind::Open_Bracket => validate_array(p),

        Token_Kind::Ident => {
            if p.spec == Specification::SJSON {
                let _ = advance_token(p);
                return true;
            }
            false
        }

        _ => {
            if p.spec != Specification::JSON {
                // Infinity/NaN are valid under the relaxed specifications.
                if p.curr_token.kind == Token_Kind::Infinity || p.curr_token.kind == Token_Kind::NaN
                {
                    let _ = advance_token(p);
                    return true;
                }
            }
            false
        }
    }
}

fn is_valid_string_literal(str_: &[u8], spec: Specification) -> bool {
    let mut s = str_;
    if s.len() < 2 {
        return false;
    }
    let quote = s[0];
    if s[0] != s[s.len() - 1] {
        return false;
    }
    match quote {
        b'"' => {
            // okay
        }
        b'\'' => {
            if spec == Specification::JSON {
                return false;
            }
            // okay
        }
        _ => return false,
    }
    s = &s[1..s.len() - 1];

    let mut i: usize = 0;
    while i < s.len() {
        let c = s[i];
        if c == b'\\' {
            i += 1;
            if i >= s.len() {
                return false;
            }
            match s[i] {
                b'"' | b'\'' | b'\\' | b'/' | b'b' | b'n' | b'r' | b't' | b'f' => {
                    i += 1;
                }
                b'\r' => {
                    if spec != Specification::JSON && i + 1 < s.len() && s[i + 1] == b'\n' {
                        i += 2;
                    } else {
                        return false;
                    }
                }
                b'\n' => {
                    if spec != Specification::JSON {
                        i += 1;
                    } else {
                        return false;
                    }
                }
                b'u' => {
                    if i >= s.len() {
                        return false;
                    }
                    let hex = &s[i + 1..];
                    if hex.len() < 4 {
                        return false;
                    }
                    let hex = &hex[..4];
                    i += 5;

                    for &c2 in hex {
                        if !((b'0'..=b'9').contains(&c2)
                            || (b'a'..=b'z').contains(&c2)
                            || (b'A'..=b'Z').contains(&c2))
                        {
                            return false;
                        }
                    }
                }
                _ => return false,
            }
        } else if c == quote || c < b' ' {
            return false;
        } else if (c as i32) < utf8::RUNE_SELF {
            i += 1;
        } else {
            let (r, width) = utf8::decode_rune_in_string(&s[i..]);
            if r == utf8::RUNE_ERROR && width == 1 {
                return false;
            }
            i += width;
        }
    }
    if i == s.len() {
        return true;
    }
    true
}

// Unmarshal section.

/// FromJson converts a parsed Value into a typed result, mirroring the part of
/// the original implementation's reflection-based unmarshalling the jsonc
/// package exercises. The
/// unsupported-type error carries the type name and the offending value kind.
pub trait FromJson: Sized {
    fn from_json(value: &Value) -> Result<Self, Unmarshal_Error>;
}

// The original builds its unsupported-type error from the type id and the
// raw tokenizer token; the
// port records the value kind in place of the raw tokenizer token.
pub fn unsupported_type(id: &str, value: &Value) -> Unmarshal_Error {
    Unmarshal_Error::Unsupported_Type_Error(Unsupported_Type_Error {
        id: id.to_string(),
        token: value_token_name(value).to_string(),
    })
}

fn value_token_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "Null",
        Value::Integer(_) => "Integer",
        Value::Float(_) => "Float",
        Value::Boolean(true) => "True",
        Value::Boolean(false) => "False",
        Value::String(_) => "String",
        Value::Array(_) => "Open_Bracket",
        Value::Object(_) => "Open_Brace",
    }
}

// The original's string-token conversion: a String token unquotes into any
// string-typed destination.
impl FromJson for String {
    fn from_json(value: &Value) -> Result<Self, Unmarshal_Error> {
        match value {
            Value::Null => Ok(String::new()), // (the original zeroes the destination)
            Value::String(s) => Ok(s.clone()),
            _ => Err(unsupported_type("string", value)),
        }
    }
}

// The Integer/Float conversion arms: assign-casts for integers, and a Float
// with a zero fractional part converts through an exact truncating split
// exactly like the original.
macro_rules! impl_from_json_int {
    ($($t:ty),* $(,)?) => {
        $(
            impl FromJson for $t {
                fn from_json(value: &Value) -> Result<Self, Unmarshal_Error> {
                    match value {
                        Value::Null => Ok(0), // (the original zeroes the destination)
                        Value::Integer(i) => Ok(*i as $t), // wide parse, then the original's assign cast
                        // (the original's fractional-part split yields NaN for non-finite
                        // Floats, so they never satisfy fract == 0)
                        Value::Float(f) => {
                            if f.is_finite() && f.trunc() == *f {
                                Ok(*f as $t)
                            } else {
                                Err(unsupported_type(&odin_type_id_of(stringify!($t)), value))
                            }
                        }
                        // string values convert through the wide prefixed parser;
                        // a string that does not fully parse in the base is
                        // rejected here (the original returns failure)
                        Value::String(s) => {
                            let (i, ok) = parse_prefixed_i128(s.as_bytes());
                            if ok {
                                Ok(i as $t)
                            } else {
                                Err(unsupported_type(&odin_type_id_of(stringify!($t)), value))
                            }
                        }
                        _ => Err(unsupported_type(&odin_type_id_of(stringify!($t)), value)),
                    }
                }
            }
        )*
    };
}

// The original implementation's type-id spellings for the shared widths (int/uint are 8-byte there).
fn odin_type_id_of(rust_name: &str) -> String {
    match rust_name {
        "i64" | "isize" => "int".to_string(),
        "u64" | "usize" => "uint".to_string(),
        _ => rust_name.to_string(),
    }
}

impl_from_json_int!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);

macro_rules! impl_from_json_float {
    ($($t:ty),* $(,)?) => {
        $(
            impl FromJson for $t {
                fn from_json(value: &Value) -> Result<Self, Unmarshal_Error> {
                    match value {
                        Value::Null => Ok(0.0), // (the original zeroes the destination)
                        Value::Integer(i) => Ok(*i as $t),
                        Value::Float(f) => Ok(*f as $t),
                        // unmarshal_string_token parses float-typed strings (parse_f64)
                        Value::String(s) => {
                            let f = strconv_parse_f64(s.as_bytes());
                            if std::str::from_utf8(s.as_bytes())
                                .ok()
                                .and_then(|x| x.parse::<f64>().ok())
                                .is_some()
                            {
                                Ok(f as $t)
                            } else {
                                Err(unsupported_type(stringify!($t), value))
                            }
                        }
                        _ => Err(unsupported_type(stringify!($t), value)),
                    }
                }
            }
        )*
    };
}

impl_from_json_float!(f32, f64);

impl FromJson for bool {
    fn from_json(value: &Value) -> Result<Self, Unmarshal_Error> {
        match value {
            Value::Null => Ok(false), // (the original zeroes the destination)
            Value::Boolean(b) => Ok(*b),
            _ => Err(unsupported_type("bool", value)),
        }
    }
}

// unmarshal_value's `case Value: dst = parse_value(p)`.
impl FromJson for Value {
    fn from_json(value: &Value) -> Result<Self, Unmarshal_Error> {
        Ok(value.clone())
    }
}

// Array conversion into a dynamic Value array.
impl FromJson for Vec<Value> {
    fn from_json(value: &Value) -> Result<Self, Unmarshal_Error> {
        match value {
            Value::Null => Ok(Vec::new()), // (the original zeroes the destination)
            Value::Array(a) => Ok(a.clone()),
            _ => Err(unsupported_type("[dynamic]Value", value)),
        }
    }
}

// Object conversion into a string-keyed map.
impl FromJson for HashMap<String, Value> {
    fn from_json(value: &Value) -> Result<Self, Unmarshal_Error> {
        match value {
            Value::Null => Ok(HashMap::new()), // (the original zeroes the destination)
            Value::Object(m) => Ok(m.clone()),
            _ => Err(unsupported_type("map[?Value]", value)),
        }
    }
}

// PARSE_INTEGERS is always true: the unmarshal path lexes plain integers as Token_Kind::Integer tokens.
const PARSE_INTEGERS: bool = true;

/// unmarshal validates the data first (an invalid input reports
/// Invalid_Data), then parses
/// and converts through FromJson. The original's struct-level behaviours that need
/// raw token streams are expressed at the Value layer: its struct loop
/// zeroes its used-field bitmap per key, so a repeated key
/// silently overwrites the field, and its map loop sets keys without a
/// duplicate check either — the port's `unmarshal` therefore parses with the
/// duplicate check disabled (last value wins), while `parse` keeps it.
/// `.Invalid_Parameter`/`.Non_Pointer_Parameter` have no Rust counterpart: a
/// `&mut T` target cannot be invalid.
pub fn unmarshal<T: FromJson>(data: &[u8], ptr: &mut T) -> Result<(), Unmarshal_Error> {
    if !is_valid(data, DEFAULT_SPECIFICATION, PARSE_INTEGERS) {
        return Err(Unmarshal_Error::Unmarshal_Data_Error(
            Unmarshal_Data_Error::Invalid_Data,
        ));
    }

    let (value, err) = parse_with_duplicates(data, DEFAULT_SPECIFICATION, PARSE_INTEGERS, false);
    if err != Error::None {
        return Err(Unmarshal_Error::Error(err));
    }

    *ptr = T::from_json(&value)?;
    Ok(())
}

// Port of parse (the original's bytes/string entry points share one body; the
// SJSON default-at-root handling is included).
fn parse_with(data: &[u8], spec: Specification, parse_integers: bool) -> (Value, Error) {
    parse_with_duplicates(data, spec, parse_integers, true)
}

fn parse_with_duplicates(
    data: &[u8],
    spec: Specification,
    parse_integers: bool,
    check_duplicates: bool,
) -> (Value, Error) {
    let mut p = make_parser_checked(data, spec, parse_integers, check_duplicates);

    match p.spec {
        Specification::JSON => return parse_value(&mut p),
        Specification::JSON5 => return parse_value(&mut p),
        Specification::SJSON => {
            // (default-level MJSON/SJSON: key:value pairs at the root)
            if p.curr_token.kind == Token_Kind::Ident || p.curr_token.kind == Token_Kind::String {
                let (obj, err) = parse_object_body(&mut p, Token_Kind::EOF);
                if err != Error::None {
                    return (Value::Null, err);
                }
                return (Value::Object(obj), Error::None);
            }
            return parse_value(&mut p);
        }
    }
}

/// The default-specification entry point the
/// ported jsonc call sites and tests use.
#[allow(dead_code)]
pub fn parse(data: &[u8]) -> (Value, Error) {
    parse_with(data, DEFAULT_SPECIFICATION, false)
}
