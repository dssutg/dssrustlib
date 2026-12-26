//! The jsonfmt engine: a fast one-pass JSON formatter.
//! Input values are read one after another from the stream and printed back immediately, without building the whole tree in memory. The dialect is a lenient JSON: comments, optional commas, single quoted strings, bare identifiers and prefixed numbers (`0x`, `0b`, octal) are accepted unless explicitly restricted. Extra closing braces and brackets are ignored by default.

/* Copyright (C) 2019-2021 Daniil Stepanov.
 *
 * This file is part of Tinyjson.
 *
 * Use of this source code is governed by the MIT
 * license that can be found in the LICENSE file.
 */

use std::io::{self, Write};
use std::process;

use tinyjson::stream::RuneSource;
use tinyjson::utf8::{self, Rune};

/// A lexical token of the formatter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token {
        /// end of input
    Eof,
        /// a keyword (`true`, `false`, `null`) or a number: printed without quotes
    Word,
        /// a string or bare word: printed with quotes
    Str,
        /// a bad token (a broken rune or a non-ASCII rune outside strings)
    Err,
        /// any other single rune
    Char(char),
}

/// The formatter state.
pub struct Formatter<W: Write> {
    src: RuneSource<io::Stdin>,
    out: W,

        /// the current token
    token: Token,
        /// lexeme buffer of the current token
    lexbuf: String,
        /// lexer start position of the current token
    lexline: u64,
    lexcol: u64,

        /// comments not allowed
    pub comments_not_allowed: bool,
        /// `:` is required after every key
    pub restricted_colons: bool,
        /// extra closing braces/brackets are not skipped
    pub no_extra_closing_braces: bool,
        /// single-quoted strings not allowed
    pub restricted_strings: bool,
        /// all restrictions on commas: no optional commas
    pub very_restricted_commas: bool,
        /// only optional commas: no missing commas
    pub restricted_commas: bool,
        /// escape ascii control characters
    pub print_escctrl: bool,
        /// escape all non-ascii characters
    pub print_escnascii: bool,
        /// escape with uppercase hex digits
    pub print_escupper: bool,

        /// the indentation string; `None` prints without newlines
    pub indent: Option<String>,
        /// current indentation level
    level: u64,
        /// braces nesting level, to skip extra closing braces
    bracelvl: u64,
        /// brackets nesting level, to skip extra closing bracket
    braklvl: u64,
}

impl<W: Write> Formatter<W> {
    pub fn new(src: io::Stdin, out: W) -> Formatter<W> {
        Formatter {
            src: RuneSource::new(src),
            out,
            token: Token::Char('\0'),
            lexbuf: String::new(),
            lexline: 0,
            lexcol: 0,
            comments_not_allowed: false,
            restricted_colons: false,
            no_extra_closing_braces: false,
            restricted_strings: false,
            very_restricted_commas: false,
            restricted_commas: false,
            print_escctrl: false,
            print_escnascii: false,
            print_escupper: false,
            indent: Some("\t".to_string()),
            level: 0,
            bracelvl: 0,
            braklvl: 0,
        }
    }

        /// Report a syntax error and exit.
    /// The position is the lexer start of the current token when `atlexpos` is set, otherwise the current reader position.
    fn syntaxerror(&mut self, atlexpos: bool, msg: &str) -> ! {
        let (mut line, mut col) = if atlexpos {
            (self.lexline, self.lexcol)
        } else {
            (self.src.lineno(), self.src.colno())
        };
        if line == 0 {
            line = 1;
        }
        if col == 0 {
            col = 1;
        }
        let _ = self.out.flush();
        eprintln!("jsonfmt:{}:{}: {}", line, col, msg);
        process::exit(1);
    }

    fn write_error(&mut self) -> ! {
        eprintln!("jsonfmt: output error");
        process::exit(1);
    }

    fn puts(&mut self, s: &str) {
        if self.out.write_all(s.as_bytes()).is_err() {
            self.write_error();
        }
    }

    fn putc(&mut self, c: char) {
        let mut buf = [0u8; 4];
        self.puts(c.encode_utf8(&mut buf))
    }

        /// Read the next rune: `None` marks the end of input.
    /// A freshly broken rune is a fatal "bad rune" error. NOTE: no broken rune can survive past this point. The formatter does not enable the replacement mode of the reader, so broken sequences never produce a rune, and the lookahead path (see `RuneSource`) can only replay bytes read under replacement mode, which leaves the buffer empty. Every `Option` below is therefore either a rune or end of input.
    fn getrune(&mut self) -> Option<char> {
        let r = self.src.getrune();
        if r == Rune::Bad {
            self.syntaxerror(false, "bad rune");
        }
        r.ch()
    }

        /// cancel ONLY one rune. End of input is ignored.
    fn ungetrune(&mut self, r: Option<char>) {
        self.src.ungetrune(match r {
            Some(c) => Rune::Ch(c),
            None => Rune::Eof,
        });
    }

    fn readnum(&mut self, first: char) -> Token {
        let mut c = Some(first);
        self.lexbuf.clear();
        if c == Some('+') {
            c = self.getrune(); // skip "+"
        } else if c == Some('-') {
            self.lexbuf.push('-');
            c = self.getrune();
        }
        if c == Some('.') {
            self.readfraction(true, '.');
            return Token::Word;
        }
        if c == Some('0') {
                        // hex, bin or oct after the leading zero?
            let mut prefixed = true;
            c = self.getrune();
            match c {
                Some('x' | 'X') => {
                                        // hex
                    c = self.getrune();
                    let mut digitval = match c.and_then(utf8::xdigit2val) {
                        Some(d) => d,
                        None => self.syntaxerror(false, "expected hex digit after 0x or 0X"),
                    };
                    self.lexbuf.push('0');
                    self.lexbuf.push('x');
                    loop {
                        self.lexbuf.push(char::from_digit(digitval, 16).unwrap());
                        c = self.getrune();
                        match c.and_then(utf8::xdigit2val) {
                            Some(d) => digitval = d,
                            None => break,
                        }
                    }
                    let _ = &digitval;
                }
                Some('b' | 'B') => {
                                        // bin
                    c = self.getrune();
                    if !matches!(c, Some('0' | '1')) {
                        self.syntaxerror(false, "expected binary digit after 0b or 0B");
                    }
                    self.lexbuf.push('0');
                    self.lexbuf.push('b');
                    while let Some(digit) = c.filter(|&d| matches!(d, '0' | '1')) {
                        self.lexbuf.push(digit);
                        c = self.getrune();
                    }
                }
                Some(d @ '0'..='7') => {
                                        // oct
                    self.lexbuf.push('0');
                    c = Some(d);
                    while let Some(digit) = c.filter(|&d| utf8::octdigit2val(d).is_some()) {
                        self.lexbuf.push(digit);
                        c = self.getrune();
                    }
                }
                None | Some(_) => {
                                        // float or zero
                    prefixed = false;
                    self.ungetrune(c);
                    c = Some('0');
                }
            }
            if prefixed {
                                // hex, bin or oct
                self.ungetrune(c);
                return Token::Word;
            }
        }
                // the integer part: the first digit is already in `c`
        while let Some(digit) = c.filter(|&d| d.is_ascii_digit()) {
            self.lexbuf.push(digit);
            c = self.getrune();
        }
        if !matches!(c, Some('.' | 'e' | 'E')) {
            self.ungetrune(c);
            return Token::Word;
        }
        self.readfraction(false, c.unwrap());
        Token::Word
    }

    fn readfraction(&mut self, musthavedigits: bool, first: char) {
        let mut c = Some(first);
        if c == Some('.') {
            self.lexbuf.push('.');
            c = self.getrune();
                        // the first rune after `.` must be a digit when required
            if musthavedigits && !c.is_some_and(|d| d.is_ascii_digit()) {
                self.syntaxerror(false, "expected decimal digit");
            }
            while let Some(digit) = c.filter(|&d| d.is_ascii_digit()) {
                self.lexbuf.push(digit);
                c = self.getrune();
            }
        }
        if matches!(c, Some('e' | 'E')) {
            self.lexbuf.push('e');
            c = self.getrune();
            if c == Some('+') {
                c = self.getrune(); // the "+" is dropped from the lexeme
            } else if c == Some('-') {
                self.lexbuf.push('-');
                c = self.getrune();
            }
            if !c.is_some_and(|d| d.is_ascii_digit()) {
                self.syntaxerror(false, "expected decimal digit");
            }
            while let Some(digit) = c.filter(|&d| d.is_ascii_digit()) {
                self.lexbuf.push(digit);
                c = self.getrune();
            }
        }
        self.ungetrune(c);
    }

        /// Read `ndigits` hex digits; any other rune or the end of input is a fatal error.
    fn readxdigits(&mut self, ndigits: usize) -> u32 {
        let mut val: u32 = 0;
        for _ in 0..ndigits {
            let digitval = self.getrune().and_then(utf8::xdigit2val);
            let digitval = match digitval {
                Some(d) => d,
                None => self.syntaxerror(false, "expected hex digit after \\x"),
            };
                        // see the temporaries note in the library lexer: assignments whose right-hand side also reads the target split into coverage regions counted oddly
            let joined = (val << 4) | digitval;
            val = joined;
        }
        val
    }

    fn readstr(&mut self, startch: char) -> Token {
        self.lexbuf.clear();
        loop {
            let c = self.getrune();
            if c == Some(startch) {
                break;
            }
            if c.is_none() {
                self.syntaxerror(false, "eof in string");
            }
            let value = match c.unwrap() {
                '\\' => {
                    let esc = self.getrune();
                    match esc {
                        Some('n') => '\n',
                        Some('t') => '\t',
                        Some('b') => '\u{0008}',
                        Some('r') => '\r',
                        Some('f') => '\u{000C}',
                        Some('a') => '\u{0007}',
                        Some('v') => '\u{000B}',
                        Some('e') => '\u{001B}',
                        Some('x') => {
                            let val = self.readxdigits(2);
                            char::from_u32(val).unwrap()
                        }
                        Some('u') => {
                            let mut c: i64 = i64::from(self.readxdigits(4));
                            if (utf8::LOW_SURROGATE..=utf8::HIGH_SURROGATE).contains(&(c as u32)) {
                                if self.getrune() != Some('\\') {
                                    self.syntaxerror(false, "invalid \\uXXXX\\uXXXX");
                                }
                                if self.getrune() != Some('u') {
                                    self.syntaxerror(false, "invalid \\uXXXX\\uXXXX");
                                }
                                let c1 = i64::from(self.readxdigits(4));
                                let high: i64 = c - i64::from(utf8::LOW_SURROGATE);
                                let low: i64 = c1 - i64::from(utf8::LOW_SURROGATE + 0x3FF + 1);
                                c = ((high << 10) | low) + 0x10000;
                            }
                            if !utf8::is_valid_rune_value(c) {
                                self.syntaxerror(false, "invalid code point in escape");
                            }
                            char::from_u32(c as u32).unwrap()
                        }
                                                // the escape stands for itself
                        Some(other) => other,
                                                // end of the input right after the backslash
                        None => self.syntaxerror(false, "eof in string"),
                    }
                }
                ch => ch,
            };
            self.lexbuf.push(value);
        }
        Token::Str
    }

        /// Fetch the next token.
    pub fn lex(&mut self) -> Token {
        'again: loop {
                        // skip whitespace
            let c = loop {
                let c = self.getrune();
                match c {
                    Some('\0') => continue, // skip NUL bytes too
                    Some(ch) if utf8::rune_isspace(ch) => continue,
                    _ => break c,
                }
            };

            self.lexline = self.src.lineno();
            self.lexcol = self.src.colno();

            if let Some(ch) = c {
                if utf8::is_ident_start(ch) {
                                        // identifier?
                    self.lexbuf.clear();
                    let mut c = Some(ch);
                    loop {
                        self.lexbuf.push(c.unwrap());
                        c = self.getrune();
                        match c.filter(|&ch| utf8::is_ident_char(ch)) {
                            Some(ch) => {
                                c = Some(ch);
                                continue;
                            }
                            None => {
                                self.ungetrune(c);
                                if matches!(self.lexbuf.as_str(), "true" | "false" | "null") {
                                    return Token::Word;
                                }
                                return Token::Str;
                            }
                        }
                    }
                }
            }

                        // NOTE: a broken rune never survives `getrune` (see its note), so `None` is always the end of input here.
            match c {
                None => return Token::Eof,
                Some('{') => {
                    if self.no_extra_closing_braces {
                        return Token::Char('{');
                    }
                    self.bracelvl += 1;
                    return Token::Char('{');
                }
                Some('}') => {
                    if self.no_extra_closing_braces {
                        return Token::Char('}');
                    }
                    if self.bracelvl == 0 {
                        continue 'again; // ignore extra `}'
                    }
                    self.bracelvl -= 1;
                    return Token::Char('}');
                }
                Some('[') => {
                    if self.no_extra_closing_braces {
                        return Token::Char('[');
                    }
                    self.braklvl += 1;
                    return Token::Char('[');
                }
                Some(']') => {
                    if self.no_extra_closing_braces {
                        return Token::Char(']');
                    }
                    if self.braklvl == 0 {
                        continue 'again; // ignore extra `]'
                    }
                    self.braklvl -= 1;
                    return Token::Char(']');
                }
                Some('0'..='9' | '.' | '+' | '-') => {
                    return self.readnum(c.unwrap());
                }
                Some('"') => return self.readstr('"'), // string
                Some('\'') => {
                                        // string
                    if self.restricted_strings {
                        self.syntaxerror(false, "single-quoted strings not allowed");
                    }
                    return self.readstr('\'');
                }
                Some('#') => {
                                        // #-like comment
                    if self.comments_not_allowed {
                        self.syntaxerror(false, "comments not allowed");
                    }
                    self.skip_single_line_comment();
                    continue 'again;
                }
                Some('/') => {
                    if self.comments_not_allowed {
                        self.syntaxerror(false, "comments not allowed");
                    }
                    let c = self.getrune();
                    match c {
                        Some('/') => {
                                                        // //-like comment
                            self.skip_single_line_comment();
                        }
                        Some('*') => {
                                                        // /*-like comment
                            self.skip_multi_line_comment();
                        }
                        _ => {
                                                        // not a comment
                            self.ungetrune(c);
                            return Token::Char('/');
                        }
                    }
                    continue 'again;
                }
                Some(ch) => {
                    if ch as u32 > 127 {
                        return Token::Err; // not ascii
                    }
                    return Token::Char(ch);
                }
            }
        }
    }

        /// Skip one line comment up to the end of input or a newline.
    fn skip_single_line_comment(&mut self) {
        loop {
            match self.getrune() {
                None => return, // end of input
                Some(ch) if utf8::rune_isnewline(ch) => return,
                Some(_) => {}
            }
        }
    }

        /// Skip one block comment; unterminated ones are fatal.
    fn skip_multi_line_comment(&mut self) {
        'comment: loop {
            let mut c = self.getrune();
            if c == Some('*') {
                loop {
                    c = self.getrune();
                    if c != Some('*') {
                        break;
                    }
                }
                if c == Some('/') {
                    break 'comment;
                }
            }
            if c.is_none() {
                self.syntaxerror(false, "unexpected EOF in /*-like comment");
            }
        }
    }

        /// Is one more list element expected after the current one?
    fn list_sep(&mut self, closing_token: Token) -> bool {
        if self.very_restricted_commas || self.restricted_commas {
            if self.token != Token::Char(',') {
                return false;
            }
        } else if self.token == closing_token {
            return false;
        }
        if self.token == Token::Char(',') {
            self.token = self.lex();
            if !self.very_restricted_commas && self.token == closing_token {
                return false; // optional comma
            }
        }
        true
    }

    fn printindent(&mut self) {
        if let Some(indent) = self.indent.clone() {
            for _ in 0..self.level {
                self.puts(&indent);
            }
        }
    }

    fn printnl(&mut self) {
        if self.indent.is_some() {
            self.putc('\n');
        }
    }

        /// Escape one non-ASCII rune with `\u`; a surrogate pair takes two escapings.
    fn utf16_escape(&self, rune: char) -> String {
        let mut out = String::new();
        for unit in tinyjson::utf8::rune_to_utf16(rune) {
            if self.print_escupper {
                out.push_str(&format!("\\u{:04X}", unit));
            } else {
                out.push_str(&format!("\\u{:04x}", unit));
            }
        }
        out
    }

        /// Escape one control character with a short escape or `\xNN`.
    fn ctrl_escape(c: char, upperhex: bool) -> String {
        match c {
            '\n' => "\\n".to_string(),
            '\t' => "\\t".to_string(),
            '\u{0008}' => "\\b".to_string(),
            '\r' => "\\r".to_string(),
            '\u{000C}' => "\\f".to_string(),
            '\u{0007}' => "\\a".to_string(),
            '\u{000B}' => "\\v".to_string(),
            '\u{001B}' => "\\e".to_string(),
            _ => {
                if upperhex {
                    format!("\\x{:02X}", c as u8)
                } else {
                    format!("\\x{:02x}", c as u8)
                }
            }
        }
    }

        /// Print the lexeme applying the escaping options.
    /// `\\` and `"` are always escaped.
    fn printstr(&mut self) {
        let mut out = String::new();
        let lexbuf = std::mem::take(&mut self.lexbuf);
        for c in lexbuf.chars() {
            if c == '\\' || c == '"' {
                out.push('\\');
                out.push(c);
                continue;
            }
            if self.print_escnascii && !c.is_ascii() {
                                // escape non-ASCII using UTF-16 code units
                let esc = self.utf16_escape(c);
                out.push_str(&esc);
            } else if self.print_escctrl && ((c as u32) < 32 || c as u32 == 127) {
                                // escape control character
                let esc = Self::ctrl_escape(c, self.print_escupper);
                out.push_str(&esc);
            } else {
                out.push(c); // print UTF-8 rune
            }
        }
        self.lexbuf = lexbuf;
        self.puts(&out);
    }

        /// Parse and print the next input value.
    pub fn parse(&mut self) {
        match self.token {
            Token::Word => {
                self.printstr();
                self.token = self.lex();
            }
            Token::Str => {
                self.putc('"');
                self.printstr();
                self.putc('"');
                self.token = self.lex();
            }
            Token::Char('{') => {
                self.putc('{');
                self.token = self.lex();
                if self.token == Token::Char('}') {
                                        // empty object
                    self.token = self.lex();
                } else {
                                        // not empty object
                    self.printnl();
                    self.level += 1;
                    loop {
                        if self.token != Token::Str {
                            self.syntaxerror(true, "expected string");
                        }
                        self.printindent();
                        self.putc('"');
                        self.printstr();
                        self.putc('"');
                        self.putc(':');
                        if self.indent.is_some() {
                            self.putc(' ');
                        }
                        self.token = self.lex(); // skip string
                        if self.token == Token::Char(':') {
                            self.token = self.lex();
                        } else if self.restricted_colons {
                            self.syntaxerror(true, "expected colon");
                        }
                        self.parse();
                        if !self.list_sep(Token::Char('}')) {
                            break;
                        }
                        self.putc(',');
                        self.printnl();
                    }
                    self.level -= 1;
                    if self.token != Token::Char('}') {
                        self.syntaxerror(true, "expected }");
                    }
                    self.token = self.lex();
                    self.printnl();
                    self.printindent();
                }
                self.putc('}');
            }
            Token::Char('[') => {
                self.putc('[');
                self.token = self.lex();
                if self.token == Token::Char(']') {
                                        // empty array
                    self.token = self.lex();
                } else {
                                        // not empty array
                    self.printnl();
                    self.level += 1;
                    self.printindent();
                    self.parse();
                    while self.list_sep(Token::Char(']')) {
                        self.putc(',');
                        self.printnl();
                        self.printindent();
                        self.parse();
                    }
                    self.printnl();
                    self.level -= 1;
                    if self.token != Token::Char(']') {
                        self.syntaxerror(true, "expected ]");
                    }
                    self.token = self.lex();
                    self.printindent();
                }
                self.putc(']');
            }
            _ => {
                self.syntaxerror(true, "expected value");
            }
        }
    }

        /// Format the whole input stream.
    pub fn run(&mut self) {
        self.token = self.lex();
        while self.token != Token::Eof {
            self.parse();
            self.printnl();
        }
        let _ = self.out.flush();
    }
}
