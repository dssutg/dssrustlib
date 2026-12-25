//! UTF-8 rune support.
//!
//! The whole crate assumes the input stream uses UTF-8 (if it is not so, you
//! need to convert the input encoding to UTF-8 before calling the library).
//!
//! A *rune* is a single Unicode code point. On the stream level it is decoded
//! from one to four UTF-8 bytes; [`Rune`] models the result of such a decode.

/* Copyright (C) 2019-2021 Daniil Stepanov.
 *
 * This file is part of Tinyjson.
 *
 * Use of this source code is governed by the MIT
 * license that can be found in the LICENSE file.
 */

/// Maximum Unicode codepoint.
pub const UNICODE_MAX: u32 = 0x10FFFF;

/// Low surrogate range start, also the first half of a UTF-16
/// surrogate pair.
pub const LOW_SURROGATE: u32 = 0xD800;
/// High surrogate range end.
pub const HIGH_SURROGATE: u32 = 0xDFFF;

/// Unicode replacement character.
pub const REPLACEMENT_RUNE: char = '\u{FFFD}';

/// Result of decoding one rune off the stream.
///
/// [`Rune::Bad`] is returned when the byte sequence is not valid UTF-8 (and
/// replacement of broken sequences is not requested), [`Rune::Eof`] marks the
/// end of input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rune {
    /// A successfully decoded rune.
    Ch(char),
    /// Invalid rune.
    Bad,
    /// End of input.
    Eof,
}

impl Rune {
    /// Returns the code point if the rune is a successfully decoded one.
    pub fn ch(self) -> Option<char> {
        match self {
            Rune::Ch(c) => Some(c),
            _ => None,
        }
    }

    /// True if the rune is a successfully decoded one.
    pub fn is_ch(self) -> bool {
        matches!(self, Rune::Ch(_))
    }
}

/// Is `c` a valid rune?
///
/// Rust `char`s already exclude surrogate halves; this also rejects the
/// noncharacters U+FFFE and U+FFFF.
pub fn is_valid_rune(c: char) -> bool {
    let v = c as u32;
    v != 0xFFFE && v != 0xFFFF
}

/// Validate a signed runic value produced by escape arithmetic (e.g. joining
/// two `\uXXXX` surrogate halves). Mirrors the stream-level validity rules:
/// non-negative, below [`UNICODE_MAX`], not a surrogate half and not a
/// noncharacter.
pub fn is_valid_rune_value(v: i64) -> bool {
    v >= 0
        && v <= i64::from(UNICODE_MAX)
        && !(i64::from(LOW_SURROGATE)..=i64::from(HIGH_SURROGATE)).contains(&v)
        && v != 0xFFFE
        && v != 0xFFFF
}

/// Number of bytes the UTF-8 sequence starting with the lead byte `c` claims
/// to occupy, or `0` if `c` cannot start a UTF-8 sequence.
/// Number of bytes the UTF-8 sequence starting with the lead byte `c` claims
/// to occupy, or [`None`]-equivalent (`0`) when `c` cannot start a sequence.
pub fn len1(c: u8) -> usize {
    if c < 0x80 {
        // 0xxxxxxx
        1
    } else if (c & 0xe0) == 0xc0 {
        // 110XXXXx 10xxxxxx
        2
    } else if (c & 0xf0) == 0xe0 {
        // 1110XXXX 10Xxxxxx 10xxxxxx
        3
    } else if (c & 0xf8) == 0xf0 {
        // 11110XXX 10XXxxxx 10xxxxxx 10xxxxxx
        4
    } else {
        0
    }
}

/// Decode a complete UTF-8 sequence stored in `chbuf` (`clen` bytes).
///
/// The bytes are joined bit by bit, so overlong encodings decode to their
/// numeric value; surrogates and noncharacters are rejected.
/// Decode a complete UTF-8 sequence held in `chbuf` (the first `clen`
/// bytes); see [`len1`] for how `clen` is derived. `None` when the sequence
/// is not a valid rune.
pub fn decode_rune(chbuf: &[u8], clen: usize) -> Option<char> {
    let rune: i64 = match clen {
        1 => i64::from(chbuf[0]),
        2 => i64::from(chbuf[0] & 0x1f) << 6 | i64::from(chbuf[1] & 0x3f),
        3 => {
            i64::from(chbuf[0] & 0x0f) << 12
                | i64::from(chbuf[1] & 0x3f) << 6
                | i64::from(chbuf[2] & 0x3f)
        }
        4 => {
            i64::from(chbuf[0] & 0x07) << 18
                | i64::from(chbuf[1] & 0x3f) << 12
                | i64::from(chbuf[2] & 0x3f) << 6
                | i64::from(chbuf[3] & 0x3f)
        }
        _ => return None,
    };

    if is_valid_rune_value(rune) {
        char::from_u32(rune as u32)
    } else {
        None
    }
}

/// Convert a rune into its UTF-16 code units: one unit inside the Basic
/// Multilingual Plane, or a surrogate pair otherwise.
pub fn rune_to_utf16(c: char) -> Vec<u16> {
    let mut buf = [0u16; 2];
    c.encode_utf16(&mut buf).to_vec()
}

/// Is `c` a whitespace rune? The set is wider than the plain ASCII blanks:
/// it includes exotic Unicode spacing as well as some zero-width characters.
pub fn rune_isspace(c: char) -> bool {
    matches!(
        c,
        '\u{0009}'  // character tabulation: \t
        | '\u{000A}' // line feed: \n
        | '\u{000B}' // line tabulation: \v
        | '\u{000C}' // form feed: \f
        | '\u{000D}' // carriage return: \r
        | '\u{0020}' // space
        | '\u{0085}' // next line
        | '\u{00A0}' // no-break space
        | '\u{1680}' // ogham space mark
        | '\u{2000}' // en quad
        | '\u{2001}' // em quad
        | '\u{2002}' // en space
        | '\u{2003}' // em space
        | '\u{2004}' // three-per-em space
        | '\u{2005}' // four-per-em space
        | '\u{2006}' // six-per-em space
        | '\u{2007}' // figure space
        | '\u{2008}' // punctuation space
        | '\u{2009}' // thin space
        | '\u{200A}' // hair space
        | '\u{2028}' // line separator
        | '\u{2029}' // paragraph separator
        | '\u{202F}' // narrow no-break space
        | '\u{205F}' // medium mathematical space
        | '\u{3000}' // ideographic space
        | '\u{180E}' // mongolian vowel separator
        | '\u{200B}' // zero width space
        | '\u{200C}' // zero width non-joiner
        | '\u{200D}' // zero width joiner
        | '\u{2060}' // word joiner
        | '\u{FEFF}' // zero width non-breaking space
    )
}

/// Is `c` a newline rune? `\n`, `\r` and friends.
pub fn rune_isnewline(c: char) -> bool {
    matches!(
        c,
        '\u{000A}' // LF: Line Feed
        | '\u{000B}' // VT: Vertical Tab
        | '\u{000C}' // FF: Form Feed
        | '\u{000D}' // CR: Carriage Return
        | '\u{0085}' // NEL: Next Line
        | '\u{2028}' // LS: Line Separator
        | '\u{2029}' // PS: Paragraph Separator
    )
}

/// Is `c` an identifier character: letter, digit or underscore?
pub fn is_ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Is `c` an identifier start character: letter or underscore?
pub fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

/// Is the string a valid identifier (an identifier start character followed
/// by identifier characters)? Empty strings are not identifiers.
pub fn str_is_ident(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        None => false,
        Some(first) => {
            if !is_ident_start(first) {
                return false;
            }
            chars.all(is_ident_char)
        }
    }
}

/// Is `c` an ASCII control character (0x00..=0x1F or 0x7F)?
pub fn is_ctrl(c: char) -> bool {
    (c as u32) < 32 || c as u32 == 127
}

/// Value of a hexadecimal digit, or `None`.
pub fn xdigit2val(c: char) -> Option<u32> {
    c.to_digit(16)
}

/// Value of an octal digit, or `None`.
pub fn octdigit2val(c: char) -> Option<u32> {
    c.to_digit(8)
}
