//! Lexical analyzer: turns the rune stream into tokens.
//! The lexeme of the current token (identifier, number literal or string content) is kept in the parser's lexeme buffer as UTF-8 escaped data.

/* Copyright (C) 2019-2021 Daniil Stepanov.
 *
 * This file is part of Tinyjson.
 *
 * Use of this source code is governed by the MIT
 * license that can be found in the LICENSE file.
 */

use std::io;

use crate::error::ErrorCode;
use crate::flags::ParseFlags;
use crate::parser::{PResult, Parser};
use crate::utf8::{self, Rune};

/// A lexical token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Token {
        /// end of input
    Eof,
        /// `true` keyword
    True,
        /// `false` keyword
    False,
        /// `null` keyword
    Null,
        /// integer number; the lexeme is in the lexeme buffer
    Int,
        /// floating-point number; the lexeme is in the lexeme buffer
    Flt,
        /// string literal; the decoded content is in the lexeme buffer
    Str,
        /// a non-ASCII rune standing on its own (not a valid value by itself)
    Unicode,
        /// any other single rune: `{`, `}`, `[`, `]`, `,`, `:`, `#`, `/` and so on
    Char(char),
}

/// Result of reading hex digits off the stream: the value, or `None` when the next rune was not a hex digit (or the input ended).
/// NOTE: stream errors are reported through the surrounding `Err` instead: `getrunep` never returns `Rune::Bad` as `Ok` (see its note), so no separate broken case exists here.
pub(crate) type XDigits = Option<u32>;

impl<R: io::Read> Parser<R> {
        /// Append the rune `c` to the lexeme buffer.
    fn lexbuf_addc(&mut self, c: char) {
                // NOTE: the rune may be \0 too; a `String` tracks its byte length, so embedded NULs need no special care.
        self.lexbuf.push(c);
    }

        /// Take the current lexeme as an owned reference-counted string. The buffer is reused for the next token.
    pub(crate) fn take_lexeme(&mut self) -> std::rc::Rc<str> {
        std::rc::Rc::from(self.lexbuf.as_str())
    }

        /// Read a hex, binary or octal number after the leading `0`.
    /// Returns whether a prefixed number was read into the lexeme buffer; when no prefixed number follows, the lookahead rune is returned to the stream (it may start a floating-point number or just be another token).
    fn try_read_octhex(&mut self) -> PResult<bool> {
        let mut c = self.getrunep()?;

        match c {
            Rune::Ch('x' | 'X') => {
                                // hex?
                c = self.getrunep()?;
                let mut digitval = match c.ch().and_then(utf8::xdigit2val) {
                    Some(d) => d,
                    None => {
                        self.errorat(ErrorCode::NumXDigit, false);
                        return Err(());
                    }
                };
                self.lexbuf.push('0');
                self.lexbuf.push('x');
                loop {
                                        // "0123456789abcdef"[digitval]: the digits are normalized to lower case
                    self.lexbuf.push(char::from_digit(digitval, 16).unwrap());
                    c = self.getrunep()?;
                    match c.ch().and_then(utf8::xdigit2val) {
                        Some(d) => digitval = d,
                        None => break,
                    }
                }
            }
            Rune::Ch('b' | 'B') => {
                                // bin?
                c = self.getrunep()?;
                if !matches!(c, Rune::Ch('0' | '1')) {
                    self.errorat(ErrorCode::NumXDigit, false);
                    return Err(());
                }
                self.lexbuf.push('0');
                self.lexbuf.push('b');
                while let Rune::Ch(digit) = c {
                    if !matches!(digit, '0' | '1') {
                        break;
                    }
                    self.lexbuf.push(digit);
                    c = self.getrunep()?;
                }
            }
            Rune::Ch(d @ '0'..='7') => {
                                // oct?
                self.lexbuf.push('0');
                c = Rune::Ch(d);
                loop {
                    self.lexbuf.push(c.ch().unwrap());
                    c = self.getrunep()?;
                    if !c.ch().and_then(utf8::octdigit2val).is_some() {
                        break;
                    }
                }
            }
            _ => {
                                // Maybe floating point or just a zero? Anyway, give back the just read lookahead rune.
                self.src.ungetrune(c);
                return Ok(false);
            }
        }

        self.src.ungetrune(c);
        Ok(true)
    }

        /// Read the fractional and/or exponent part of a number.
    /// `musthavedigits` requires at least one digit after `.`; `first` must be one of `.`, `e`, `E`.
    fn read_floatpart(&mut self, musthavedigits: bool, first: char) -> PResult<()> {
        debug_assert!(first == '.' || first == 'e' || first == 'E');
        let mut c = Rune::Ch(first);

        if c == Rune::Ch('.') {
            self.lexbuf.push('.');
            c = self.getrunep()?; // skip '.'
                                                                    // the first rune after `.` must be a digit when required
            if musthavedigits && !c.ch().is_some_and(|d| d.is_ascii_digit()) {
                self.errorat(ErrorCode::NumDigit, false);
                return Err(());
            }
            while let Rune::Ch(digit) = c {
                if !digit.is_ascii_digit() {
                    break;
                }
                self.lexbuf.push(digit);
                c = self.getrunep()?;
            }
        }

        if matches!(c, Rune::Ch('e' | 'E')) {
                        // the exponent marker is normalized to lower case
            self.lexbuf.push('e');
            c = self.getrunep()?; // skip 'e' or 'E'
            if c == Rune::Ch('+') {
                c = self.getrunep()?; // skip "+" (it is dropped from the lexeme)
            } else if c == Rune::Ch('-') {
                self.lexbuf.push('-');
                c = self.getrunep()?; // skip "-"
            }
            if !c.ch().is_some_and(|d| d.is_ascii_digit()) {
                self.errorat(ErrorCode::NumDigit, false);
                return Err(());
            }
            while let Rune::Ch(digit) = c {
                if !digit.is_ascii_digit() {
                    break;
                }
                self.lexbuf.push(digit);
                c = self.getrunep()?;
            }
        }

        self.src.ungetrune(c);
        Ok(())
    }

        /// Read a number token; `first` is its already read first rune.
    /// Leading `+` is silently dropped and the exponent `+` as well, so the lexeme normalizes `+5` and `1e+6` to `5` and `1e6`.
    fn read_numeric(&mut self, first: char) -> PResult<Token> {
        debug_assert!(first.is_ascii_digit() || first == '.' || first == '+' || first == '-');
        self.lexbuf.clear();
        let mut c = Rune::Ch(first);

        if c == Rune::Ch('+') {
            c = self.getrunep()?; // skip "+"
        } else if c == Rune::Ch('-') {
                        // the number is negative?
            self.lexbuf.push('-');
            c = self.getrunep()?; // skip "-"
        }

        if c == Rune::Ch('.') {
            self.read_floatpart(true, '.')?;
            return Ok(Token::Flt);
        }

        if c == Rune::Ch('0') && self.try_read_octhex()? {
                        // hex, binary or oct?
            return Ok(Token::Int);
        }
                // just zero or floating point?

                // the integer part: the first digit is already in `c`
        while let Rune::Ch(digit) = c {
            if !digit.is_ascii_digit() {
                break;
            }
            self.lexbuf.push(digit);
            c = self.getrunep()?;
        }

        match c.ch() {
                        // floating point?
            Some(d @ ('.' | 'e' | 'E')) => {
                self.read_floatpart(false, d)?;
                Ok(Token::Flt)
            }
            _ => {
                self.src.ungetrune(c);
                Ok(Token::Int)
            }
        }
    }

        /// Read `ndigits` hex digits (at most 4, i.e. at most a 16-bit number).
    fn read_xdigits(&mut self, ndigits: usize) -> PResult<XDigits> {
        debug_assert!(ndigits <= 4);
        let mut val: u32 = 0;

        for _ in 0..ndigits {
            let c = self.getrunep()?;
            match c.ch() {
                Some(ch) => match utf8::xdigit2val(ch) {
                    Some(digitval) => val = (val << 4) | digitval,
                    None => return Ok(None),
                },
                None => return Ok(None), // end of input
            }
        }

        Ok(Some(val))
    }

    fn uesc2(&mut self) -> PResult<char> {
        self.errorat(ErrorCode::UEsc2, false);
        Err(())
    }

        /// Read the `\uXXXX` escape, joining a following surrogate pair escape if the first half is a surrogate.
    fn read_utf16esc(&mut self) -> PResult<char> {
        let mut c: i64 = match self.read_xdigits(4)? {
            Some(v) => i64::from(v),
            None => {
                self.errorat(ErrorCode::XDigit, false);
                return Err(());
            }
        };

                // Is the rune within one UTF-16 octet?
        if (c as u32) >= utf8::LOW_SURROGATE && (c as u32) <= utf8::HIGH_SURROGATE {
            let mut c1 = self.getrunep()?;
            if c1 != Rune::Ch('\\') {
                return self.uesc2();
            }
            c1 = self.getrunep()?;
            if c1 != Rune::Ch('u') {
                return self.uesc2();
            }
            let c1: u32 = match self.read_xdigits(4)? {
                Some(v) => v,
                None => return self.uesc2(),
            };
                        // the arithmetic goes through temporaries so that the assignment target is not also read on the right-hand side (llvm-cov splits such lines into regions it counts oddly)
            let high: i64 = c - i64::from(utf8::LOW_SURROGATE);
            let low: i64 = i64::from(c1) - i64::from(utf8::LOW_SURROGATE + 0x3FF + 1);
            c = ((high << 10) | low) + 0x10000;
        }

        if !utf8::is_valid_rune_value(c) {
            self.errorat(ErrorCode::UBadC, false);
            return Err(());
        }

        Ok(char::from_u32(c as u32).unwrap())
    }

        /// Read the octal escape body: the first digit (0-7) has been read already and is passed here. One or two more digits follow, as long as the value stays within a byte.
    fn read_octal_escape(&mut self, first: char) -> PResult<char> {
        let mut c = utf8::octdigit2val(first).unwrap();

        let c1 = self.getrunep()?;
                // NOTE: a broken rune cannot arrive through `getrunep` (see its note), so only chars and end of input occur here.
        match c1.ch().and_then(utf8::octdigit2val) {
            None => {
                                // only one octal digit: give the rune back
                self.src.ungetrune(c1);
            }
            Some(digitval) => {
                                // see the temporaries note above: no self-referencing assignments
                let joined = (c << 3) | digitval;
                c = joined;
                let c1 = self.getrunep()?;
                                // we have 3rd oct digit and it doesn't overflow?
                let third = c1.ch().and_then(utf8::octdigit2val);
                match third {
                    Some(third_digit) => {
                        let candidate = (c << 3) | third_digit;
                        if candidate <= 255 {
                            c = candidate;
                        } else {
                            self.src.ungetrune(c1);
                        }
                    }
                    None => {
                        self.src.ungetrune(c1);
                    }
                }
            }
        }

        Ok(char::from_u32(c).unwrap())
    }

        /// Read a string literal closed by the `startch` quote, storing the decoded content in the lexeme buffer.
    fn read_string(&mut self, startch: char) -> PResult<Token> {
        self.lexbuf.clear();
        loop {
            let c = self.getrunep()?;
                        // NOTE: a broken rune cannot arrive through `getrunep` (see its note), so `None` is always the end of input here.
            match c.ch() {
                None => {
                    self.errorat(ErrorCode::EofInStr, false);
                    return Err(());
                }
                Some(ch) if ch == startch => break,
                Some(ch) => {
                    let value = if ch != '\\' {
                        ch
                    } else {
                        let c = self.getrunep()?;
                        match c.ch() {
                            None => {
                                self.errorat(ErrorCode::EofInStr, false);
                                return Err(());
                            }
                            Some(esc) => match esc {
                                'n' => '\n',
                                't' => '\t',
                                'b' => '\u{0008}',
                                'r' => '\r',
                                'f' => '\u{000C}',
                                'a' => '\u{0007}',
                                'v' => '\u{000B}',
                                'e' => '\u{001B}',
                                '0'..='7' => self.read_octal_escape(esc)?,
                                'x' => match self.read_xdigits(2)? {
                                    Some(v) => char::from_u32(v).unwrap(),
                                    None => {
                                        self.errorat(ErrorCode::XDigit, false);
                                        return Err(());
                                    }
                                },
                                'u' => self.read_utf16esc()?,
                                                                // unknown escapes stand for themselves
                                esc => esc,
                            },
                        }
                    };

                    self.lexbuf_addc(value);
                }
            }
        }

        Ok(Token::Str)
    }

        /// Read an identifier (letters, digits and underscores) into the lexeme buffer, leaving the terminating rune in the stream.
    fn read_ident(&mut self) -> PResult<()> {
        self.lexbuf.clear();
        loop {
            let c = self.getrunep()?;
            match c.ch().filter(|&ch| utf8::is_ident_char(ch)) {
                Some(ch) => self.lexbuf_addc(ch),
                None => {
                    self.src.ungetrune(c);
                    return Ok(());
                }
            }
        }
    }

        /// Read a keyword or, failing that, an identifier token.
    /// `first` is the already read identifier start rune: it is returned to the stream and read again by [`Parser::read_ident`].
    fn read_keyword(&mut self, first: char) -> PResult<Token> {
        self.src.ungetrune(Rune::Ch(first));

        self.read_ident()?;

        match self.lexbuf.as_str() {
            "true" => Ok(Token::True),
            "false" => Ok(Token::False),
            "null" => Ok(Token::Null),
            _ => {
                                // Not a keyword? May we use this identifier as string literal?
                if self.flags.contains(ParseFlags::IDENTSTR) {
                                        // use this identifier as string literal
                    Ok(Token::Str)
                } else {
                    self.errorat(ErrorCode::Ident, true); // not allowed
                    Err(())
                }
            }
        }
    }

    fn skip_single_line_comment(&mut self) -> PResult<()> {
        loop {
            match self.getrunep()?.ch() {
                None => return Ok(()), // end of input
                Some(ch) if utf8::rune_isnewline(ch) => return Ok(()),
                Some(_) => {}
            }
        }
    }

    fn skip_multi_line_comment(&mut self) -> PResult<()> {
        loop {
            let mut c = self.getrunep()?;
            if c == Rune::Ch('*') {
                loop {
                    c = self.getrunep()?;
                    if c != Rune::Ch('*') {
                        break;
                    }
                }
                if c == Rune::Ch('/') {
                    return Ok(());
                }
            }
            if c == Rune::Eof {
                self.errorat(ErrorCode::MlComEof, false);
                return Err(());
            }
        }
    }

        /// Fetch the next token, skipping whitespace and comments as requested.
    pub(crate) fn lex(&mut self) -> PResult<Token> {
        'again: loop {
                        // skip whitespace
            let c = loop {
                let c = self.getrunep()?;
                match c.ch() {
                    Some('\0') => continue, // skip NUL bytes too
                    Some(ch) if utf8::rune_isspace(ch) => continue,
                    _ => break c,
                }
            };

            self.lexline = self.src.lineno();
            self.lexcol = self.src.colno();

                        // NOTE: a broken rune cannot arrive through `getrunep` (see its note), so `None` is always the end of input here.
            match c.ch() {
                None => return Ok(Token::Eof),
                Some(first_digit @ ('0'..='9' | '.' | '+' | '-')) => {
                    return self.read_numeric(first_digit); // numeric
                }
                Some('"') => return self.read_string('"'), // string
                Some('\'') => {
                    if self.flags.contains(ParseFlags::SQSTRINGS) {
                        return self.read_string('\''); // string
                    }
                    return Ok(Token::Char('\''));
                }
                Some('#') => {
                                        // single-line comment?
                    if !self.flags.contains(ParseFlags::COMMENTS) {
                        return Ok(Token::Char('#'));
                    }
                    self.skip_single_line_comment()?;
                    continue 'again; // try to get token for parser
                }
                Some('/') => {
                    if !self.flags.contains(ParseFlags::COMMENTS) {
                        return Ok(Token::Char('/'));
                    }
                    let c = self.getrunep()?;
                    match c.ch() {
                        Some('/') => {
                                                        // single-line comment
                            self.skip_single_line_comment()?;
                        }
                        Some('*') => {
                                                        // multi-line comment
                            self.skip_multi_line_comment()?;
                        }
                        _ => {
                                                        // not a comment
                            self.src.ungetrune(c);
                            return Ok(Token::Char('/'));
                        }
                    }
                                        // The comment has been ignored. Try to get token for parser.
                    continue 'again;
                }
                Some(ch) => {
                    if utf8::is_ident_start(ch) {
                        return self.read_keyword(ch);
                    }
                    if (ch as u32) > 127 {
                        return Ok(Token::Unicode); // not ascii
                    }
                    return Ok(Token::Char(ch));
                }
            }
        }
    }

        /// [`Parser::lex`] plus storing the fetched token.
    pub(crate) fn next_token(&mut self) -> PResult<Token> {
        let t = self.lex()?;
        self.token = t;
        Ok(t)
    }
}
