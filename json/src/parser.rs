//! Recursive descent JSON parser.
//!
//! [`Parser`] lexes the input through [`crate::stream::RuneSource`] and builds
//! a [`Value`] tree.

/* Copyright (C) 2019-2021 Daniil Stepanov.
 *
 * This file is part of Tinyjson.
 *
 * Use of this source code is governed by the MIT
 * license that can be found in the LICENSE file.
 */

use std::io;

use crate::error::{Error, ErrorCode};
use crate::flags::ParseFlags;
use crate::stream::RuneSource;
use crate::utf8::Rune;
use crate::value::{Object, Value};

/// Result of an internal parse step: the error code and position were
/// recorded by [`Parser::errorat`] before the failure is propagated.
pub(crate) type PResult<T> = Result<T, ()>;

/// JSON parser over any [`io::Read`] input.
pub struct Parser<R: io::Read> {
    pub(crate) src: RuneSource<R>,

    /// the current token
    pub(crate) token: crate::lexer::Token,
    /// lexeme buffer: the current token's text (identifier, number literal
    /// or decoded string content)
    pub(crate) lexbuf: String,
    /// lexer start position of the current token
    pub(crate) lexline: u64,
    pub(crate) lexcol: u64,

    /// the recorded error, if any
    pub(crate) err: Option<Error>,
    pub(crate) flags: ParseFlags,
}

impl<R: io::Read> Parser<R> {
    /// Create a parser reading from `src`.
    pub fn new(src: R) -> Parser<R> {
        Parser {
            src: RuneSource::new(src),
            token: crate::lexer::Token::Eof,
            lexbuf: String::new(),
            lexline: 0,
            lexcol: 0,
            err: None,
            flags: ParseFlags::EMPTY,
        }
    }

    /// Record an error at the lexer ("true") or current ("false") position.
    ///
    /// Position counters are clamped to one: zero counters mean the very
    /// beginning of the input (before the first newline is consumed, the
    /// line counter stays zero).
    pub(crate) fn errorat(&mut self, code: ErrorCode, lexstart: bool) {
        let (line, col) = if lexstart {
            (self.lexline, self.lexcol)
        } else {
            (self.src.lineno(), self.src.colno())
        };
        self.err = Some(Error::new(code, line, col));
    }

    /// Read the next rune, reporting a broken UTF-8 sequence as an invalid
    /// rune error.
    pub(crate) fn getrunep(&mut self) -> PResult<Rune> {
        let r = self.src.getrune();
        if r == Rune::Bad {
            self.errorat(ErrorCode::BadRune, false);
            return Err(());
        }
        Ok(r)
    }

    /// The recorded error; internal steps always record one before failing.
    fn take_error(&mut self) -> Error {
        self.err
            .take()
            .expect("a failing parse step always records an error")
    }

    /// Parse the input as a single JSON value.
    ///
    /// Returns `None` for an empty input. After trailing content a
    /// "expected end of file" error is reported.
    pub fn parse(&mut self, flags: ParseFlags) -> Result<Option<Value>, Error> {
        self.flags = flags;
        self.src
            .set_replacement(flags.contains(ParseFlags::USEREPCHR));

        if self.next_token().is_err() {
            // read very first token
            return Err(self.take_error());
        }
        if self.token == crate::lexer::Token::Eof {
            // empty stream
            return Ok(None);
        }

        match self.parse_value() {
            Ok(val) => {
                if self.token != crate::lexer::Token::Eof {
                    self.errorat(ErrorCode::Eof, true);
                    return Err(self.take_error());
                }
                Ok(Some(val))
            }
            Err(()) => Err(self.take_error()),
        }
    }

    /// Init a value from the lexeme of the current string/number token and
    /// read the following token.
    fn init_svalue(&mut self, val: Value) -> PResult<Value> {
        self.next_token()?;
        Ok(val)
    }

    fn parse_value(&mut self) -> PResult<Value> {
        match self.token {
            crate::lexer::Token::Str => {
                let s = self.take_lexeme();
                self.init_svalue(Value::Str(s))
            }
            crate::lexer::Token::Int => {
                let s = self.take_lexeme();
                self.init_svalue(Value::Int(s))
            }
            crate::lexer::Token::Flt => {
                let s = self.take_lexeme();
                self.init_svalue(Value::Flt(s))
            }
            crate::lexer::Token::Char('{') => self.parse_object(),
            crate::lexer::Token::Char('[') => self.parse_array(),
            crate::lexer::Token::True => self.init_svalue(Value::Bool(true)),
            crate::lexer::Token::False => self.init_svalue(Value::Bool(false)),
            crate::lexer::Token::Null => self.init_svalue(Value::Null),
            _ => {
                self.errorat(ErrorCode::Val, true);
                Err(())
            }
        }
    }

    /// What separates list elements? Returns whether one more element is
    /// expected: `Ok(false)` ends the list.
    ///
    /// With comma restrictions the list continues only after a comma; with
    /// the very restricted mode the optional trailing comma is not allowed.
    /// Without restrictions a comma is not required at all (it is still
    /// accepted), so `"a" "b"` parses as two elements.
    fn list_sep(&mut self, closing_token: crate::lexer::Token) -> PResult<bool> {
        if self
            .flags
            .intersects(ParseFlags::VERY_RESTRICTED_COMMAS | ParseFlags::RESTRICTED_COMMAS)
        {
            if self.token != crate::lexer::Token::Char(',') {
                return Ok(false);
            }
        } else if self.token == closing_token {
            return Ok(false);
        }

        if self.token == crate::lexer::Token::Char(',') {
            self.next_token()?; // skip ','
            if !self.flags.contains(ParseFlags::VERY_RESTRICTED_COMMAS)
                && self.token == closing_token
            {
                return Ok(false); // optional ','
            }
        }

        Ok(true)
    }

    fn parse_elems(&mut self, vals: &mut Vec<Value>) -> PResult<()> {
        vals.push(self.parse_value()?);

        while self.list_sep(crate::lexer::Token::Char(']'))? {
            vals.push(self.parse_value()?);
        }

        Ok(())
    }

    fn parse_array(&mut self) -> PResult<Value> {
        debug_assert!(self.token == crate::lexer::Token::Char('['));

        self.next_token()?; // skip '['

        let mut vals: Vec<Value> = Vec::new();
        if self.token != crate::lexer::Token::Char(']') {
            // not empty array
            self.parse_elems(&mut vals)?;
            if self.token != crate::lexer::Token::Char(']') {
                self.errorat(ErrorCode::RBrak, true);
                return Err(());
            }
        }

        self.next_token()?; // skip ']'
        Ok(Value::Array(vals))
    }

    fn parse_pair(&mut self, obj: &mut Object) -> PResult<()> {
        let uniqfields = !self.flags.contains(ParseFlags::OBJNOUNIF);

        if self.token != crate::lexer::Token::Str {
            self.errorat(ErrorCode::Str, true);
            return Err(());
        }

        let key = self.take_lexeme();
        self.next_token()?; // skip string literal

        if self.token == crate::lexer::Token::Char(':') {
            self.next_token()?; // skip ':'
        } else if !self.flags.contains(ParseFlags::OPTCOLON) {
            self.errorat(ErrorCode::Colon, true);
            return Err(());
        }

        let val = self.parse_value()?;
        obj.add_pair(key, val, uniqfields);

        Ok(())
    }

    fn parse_members(&mut self, obj: &mut Object) -> PResult<()> {
        self.parse_pair(obj)?;

        while self.list_sep(crate::lexer::Token::Char('}'))? {
            self.parse_pair(obj)?;
        }

        Ok(())
    }

    fn parse_object(&mut self) -> PResult<Value> {
        debug_assert!(self.token == crate::lexer::Token::Char('{'));

        self.next_token()?; // skip '{'

        let mut obj = Object::default();
        if self.token != crate::lexer::Token::Char('}') {
            // not empty object
            self.parse_members(&mut obj)?;
            if self.token != crate::lexer::Token::Char('}') {
                self.errorat(ErrorCode::RBrace, true);
                return Err(());
            }
        }

        self.next_token()?; // skip '}'
        Ok(Value::Object(obj))
    }
}
