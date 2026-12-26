//! Errors reported by the parser, the printer and the path selector.

/* Copyright (C) 2019-2021 Daniil Stepanov.
 *
 * This file is part of Tinyjson.
 *
 * Use of this source code is governed by the MIT
 * license that can be found in the LICENSE file.
 */

use std::fmt;

/// An error code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ErrorCode {
        /// Invalid rune.
    BadRune,
        /// Expected `:`.
    Colon,
        /// Unexpected identifier.
    Ident,
        /// Unexpected EOF in a multi-line comment.
    MlComEof,
        /// Unexpected character.
    UnexpChar,
        /// Expected decimal digit.
    NumDigit,
        /// Expected hex digit after 0x.
    NumXDigit,
        /// Expected end of file.
    Eof,
        /// Expected `}`.
    RBrace,
        /// Expected `]`.
    RBrak,
        /// Expected string literal.
    Str,
        /// Invalid code point in escape.
    UBadC,
        /// Invalid \\uXXXX\\uXXXX surrogate pair escape.
    UEsc2,
        /// Expected value.
    Val,
        /// Expected hex digit after \\x.
    XDigit,
        /// End of file in string literal.
    EofInStr,
        /// String literal not terminated.
    SNotTerm,
        /// Expected integer.
    Int,
        /// Expected `.` or `[`.
    DotLBrak,
        /// Numeric too big.
    BigNum,
        /// Attempt to index non-array.
    IndexType,
        /// Index out of bounds.
    BadIdx,
        /// Attempt to get field in non-object.
    FieldType,
        /// Key not found.
    ObjNoEnt,
}

impl ErrorCode {
        /// Human readable error message.
    pub fn message(self) -> &'static str {
        match self {
            ErrorCode::BadRune => "invalid rune",
            ErrorCode::Colon => "expected `:'",
            ErrorCode::Ident => "unexpected identifier",
            ErrorCode::MlComEof => "unexpected EOF in multi-line comment",
            ErrorCode::UnexpChar => "unexpected character",
            ErrorCode::NumDigit => "expected decimal digit",
            ErrorCode::NumXDigit => "expected hex digit after 0x",
            ErrorCode::Eof => "expected end of file",
            ErrorCode::RBrace => "expected `}'",
            ErrorCode::RBrak => "expected `]'",
            ErrorCode::Str => "expected string literal",
            ErrorCode::UBadC => "invalid code point in escape",
            ErrorCode::UEsc2 => "invalid \\uXXXX\\uXXXX surrogate pair escape",
            ErrorCode::Val => "expected value",
            ErrorCode::XDigit => "expected hex digit after \\x",
            ErrorCode::EofInStr => "end of file in string literal",
            ErrorCode::SNotTerm => "string literal not terminated",
            ErrorCode::Int => "expected integer",
            ErrorCode::DotLBrak => "expected `.' or `['",
            ErrorCode::BigNum => "numeric too big",
            ErrorCode::IndexType => "attempt to index non-array",
            ErrorCode::BadIdx => "index out of bounds",
            ErrorCode::FieldType => "attempt to get field in non-object",
            ErrorCode::ObjNoEnt => "key not found",
        }
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message())
    }
}

/// An error: the code plus the input position it was detected at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Error {
        /// the error code
    pub code: ErrorCode,
        /// line counter value at the moment of error
    pub line: u64,
        /// column counter value at the moment of error
    pub column: u64,
}

impl Error {
        /// Build an error, clamping zero counters to one (an input position of zero means the very beginning of the input).
    pub fn new(code: ErrorCode, line: u64, column: u64) -> Error {
        let mut line = line;
        let mut column = column;
        if line == 0 {
            line = 1;
        }
        if column == 0 {
            column = 1;
        }
        Error { code, line, column }
    }

        /// The error code.
    pub fn code(&self) -> ErrorCode {
        self.code
    }
}

impl fmt::Display for Error {
        /// The text is assembled by hand instead of `write!`: the macro's format-argument sub-regions register as separate uncovered code under llvm-cov even though they run.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut text = String::new();
        text.push_str(self.code.message());
        text.push_str(" near line ");
        text.push_str(&self.line.to_string());
        text.push_str(", column ");
        text.push_str(&self.column.to_string());
        f.write_str(&text)
    }
}

impl std::error::Error for Error {}
