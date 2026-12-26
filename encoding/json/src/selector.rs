//! Path selector: extract a value from a parsed JSON tree by a path expression, like `.a.b[3].c` or `.'quoted key'[12]`.
//! A path consists of `.`-separated object field names and `[index]` array elements. Field names may contain C-like escape sequences (`\\n`, `\\xNN`, `\\ooo`, `\\uXXXX` with surrogate pairs) and may be quoted with either single or double quotes; unquoted names are read as identifiers.

/* Copyright (C) 2019-2021 Daniil Stepanov.
 *
 * This file is part of Tinyjson.
 *
 * Use of this source code is governed by the MIT
 * license that can be found in the LICENSE file.
 */

use crate::error::ErrorCode;
use crate::utf8;
use crate::value::Value;

/// A lexical token of the path expression.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PathTok {
        /// end of path
    Eof,
        /// identifier or quoted string; the content is in the lexeme buffer
    Str,
        /// array index; the number is in `token_idx`
    Int,
        /// a single rune: `.`, `[`, `]`
    Char(char),
}

/// State of the path lexer.
struct PathState<'p> {
        /// the path being lexed
    path: &'p str,
        /// byte offset of the next rune
    pos: usize,
        /// lexeme buffer of the current string token
    lexbuf: String,
        /// the index of the current integer token
    token_idx: usize,
}

impl<'p> PathState<'p> {
    fn new(path: &'p str) -> PathState<'p> {
        PathState {
            path,
            pos: 0,
            lexbuf: String::new(),
            token_idx: 0,
        }
    }

        /// The next rune without consuming it.
    fn peek_char(&self) -> Option<char> {
        self.path[self.pos..].chars().next()
    }

        /// The next rune, consuming it.
    fn next_char(&mut self) -> Option<char> {
        let ch = self.peek_char()?;
        self.pos += ch.len_utf8();
        Some(ch)
    }

        /// The current lexeme as an owned string; the buffer is reused for the next token.
    fn take_lexeme(&mut self) -> String {
        std::mem::take(&mut self.lexbuf)
    }

        /// Read `ndigits` hexadecimal digits (2 or 4).
    fn read_xdigits(&mut self, ndigits: usize) -> Result<u32, ErrorCode> {
        let mut val: u32 = 0;
        for _ in 0..ndigits {
            let ch = self.next_char().ok_or(ErrorCode::XDigit)?;
            let digitval = utf8::xdigit2val(ch).ok_or(ErrorCode::XDigit)?;
            let joined = (val << 4) | digitval;
            val = joined;
        }
        Ok(val)
    }

        /// Octal escape body: the first digit (0-7) has been read already. One or two more digits follow, as long as the value stays within a byte.
    fn read_octal_escape(&mut self, first: char) -> char {
        let mut c = utf8::octdigit2val(first).unwrap();
                // try to get the next octal digit
        if let Some(digitval) = self.peek_char().and_then(utf8::octdigit2val) {
            self.next_char();
            c = (c << 3) | digitval;
                        // the 3rd digit is taken only when it doesn't overflow
            let third = self.peek_char().and_then(utf8::octdigit2val);
            if let Some(d) = third {
                let candidate = (c << 3) | d;
                if candidate <= 255 {
                    self.next_char();
                    c = candidate;
                }
            }
        }
        char::from_u32(c).unwrap()
    }

    fn lex(&mut self) -> Result<PathTok, ErrorCode> {
        loop {
                        // skip whitespace
            match self.peek_char() {
                Some(ch) if utf8::rune_isspace(ch) => {
                    self.next_char();
                }
                _ => break,
            }
        }

        let c = match self.peek_char() {
            None => return Ok(PathTok::Eof),
            Some('\0') => return Ok(PathTok::Eof),
            Some(ch) => ch,
        };

        if utf8::is_ident_start(c) {
                        // identifier?
            self.lexbuf.clear();
            let mut c = c;
            loop {
                self.lexbuf.push(c);
                self.next_char();
                match self.peek_char().filter(|&ch| utf8::is_ident_char(ch)) {
                    Some(ch) => c = ch,
                    None => return Ok(PathTok::Str),
                }
            }
        }

        if c == '"' || c == '\'' {
                        // string?
            let delim = c;
            self.next_char(); // skip " or '
            self.lexbuf.clear();
            loop {
                let ch = match self.next_char() {
                    Some(ch) if ch == delim => break,
                    Some(ch) => ch,
                    None => return Err(ErrorCode::SNotTerm),
                };
                if ch == '\0' {
                    return Err(ErrorCode::SNotTerm);
                }
                let value = if ch == '\\' {
                    match self.next_char().ok_or(ErrorCode::SNotTerm)? {
                        'n' => '\n',
                        't' => '\t',
                        'b' => '\u{0008}',
                        'r' => '\r',
                        'f' => '\u{000C}',
                        'a' => '\u{0007}',
                        'v' => '\u{000B}',
                        'e' => '\u{001B}',
                        d @ '0'..='7' => self.read_octal_escape(d),
                        'x' => char::from_u32(self.read_xdigits(2)?).unwrap(),
                        'u' => self.read_unicode_escape()?,
                                                // unknown escapes stand for themselves
                        esc => esc,
                    }
                } else {
                    ch
                };
                self.lexbuf.push(value);
            }
            return Ok(PathTok::Str);
        }

        if c.is_ascii_digit() {
                        // array index?
            let mut sidx: usize = (c as usize) - ('0' as usize);
            self.next_char(); // consume the first digit
            loop {
                match self.peek_char() {
                    Some(ch) if ch.is_ascii_digit() => {
                        let digitval = (ch as usize) - ('0' as usize);
                        match sidx.checked_mul(10).and_then(|v| v.checked_add(digitval)) {
                            Some(sum) => {
                                sidx = sum;
                                self.next_char();
                            }
                            None => return Err(ErrorCode::BigNum), // overflow
                        }
                    }
                    _ => break,
                }
            }
            self.token_idx = sidx;
            return Ok(PathTok::Int);
        }

        if c as u32 >= 128 {
                        // not ascii
            return Err(ErrorCode::UnexpChar);
        }

        self.next_char();
        Ok(PathTok::Char(c))
    }

        /// Read the `\uXXXX` escape, joining a following surrogate pair escape when the first half is a surrogate. The combined codepoint is validated: surrogates and noncharacters are not valid runes.
    fn read_unicode_escape(&mut self) -> Result<char, ErrorCode> {
        let mut c: i64 = i64::from(self.read_xdigits(4)?);

                // Is the rune within one UTF-16 octet?
        if (utf8::LOW_SURROGATE..=utf8::HIGH_SURROGATE).contains(&(c as u32)) {
            match self.peek_char() {
                Some('\\') => {
                    self.next_char();
                }
                _ => return Err(ErrorCode::UEsc2),
            }
            match self.peek_char() {
                Some('u') => {
                    self.next_char();
                }
                _ => return Err(ErrorCode::UEsc2),
            }
            let c1 = i64::from(self.read_xdigits(4).map_err(|_| ErrorCode::UEsc2)?);
            c = (c - i64::from(utf8::LOW_SURROGATE)) << 10;
            c |= c1 - i64::from(utf8::LOW_SURROGATE + 0x3FF + 1);
            c += 0x10000;
        }

        if !utf8::is_valid_rune_value(c) {
            return Err(ErrorCode::BadRune);
        }

        Ok(char::from_u32(c as u32).unwrap())
    }
}

/// Select the value at `path` inside the JSON tree `root`.
/// Fields are accessed with `.name`, array elements with `[index]`; an empty path yields the root value itself.
pub fn pathval<'a>(root: &'a Value, path: &str) -> Result<&'a Value, ErrorCode> {
    let mut state = PathState::new(path);
    let mut dst = root;

    let mut token = state.lex()?;

    if token == PathTok::Eof {
                // empty? Just get root value
        return Ok(root);
    }

    loop {
                // NOTE: the next value is computed as the match's result and assigned once at the end, which keeps every arm an expression
        let next = match token {
            PathTok::Char('.') => {
                                // get field?
                token = state.lex()?;
                if token != PathTok::Str {
                    return Err(ErrorCode::Str);
                }
                let fieldname = state.take_lexeme();
                match dst {
                    Value::Object(obj) => match obj.find_pair(fieldname.as_ref()) {
                        Some(pair) => &pair.value,
                        None => return Err(ErrorCode::ObjNoEnt),
                    },
                    _ => return Err(ErrorCode::FieldType),
                }
            }
            PathTok::Char('[') => {
                                // index an array?
                token = state.lex()?;
                if token != PathTok::Int {
                    return Err(ErrorCode::Int);
                }
                token = state.lex()?;
                if token != PathTok::Char(']') {
                    return Err(ErrorCode::RBrak);
                }
                                // get the indexed value
                match dst {
                    Value::Array(vals) => {
                        let idx = state.token_idx;
                        if idx >= vals.len() {
                            return Err(ErrorCode::BadIdx);
                        }
                        &vals[idx]
                    }
                    _ => return Err(ErrorCode::IndexType),
                }
            }
            _ => return Err(ErrorCode::DotLBrak),
        };
        dst = next;

        token = state.lex()?;
        if token == PathTok::Eof {
            break;
        }
    }

    Ok(dst)
}
