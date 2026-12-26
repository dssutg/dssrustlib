//! Error type for the JSON-compatible layer.

use std::fmt;

/// An error produced while parsing or converting JSON values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub(crate) msg: String,
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) code: Option<crate::error::ErrorCode>,
}

impl Error {
    /// Build an error with a message and optional source position.
    pub fn new(message: impl Into<String>, line: usize, column: usize) -> Error {
        Error {
            msg: message.into(),
            line,
            column,
            code: None,
        }
    }

    /// The 1-based line of a parse error, or zero for a data error.
    pub fn line(&self) -> usize {
        self.line
    }

    /// The 1-based column of a parse error, or zero for a data error.
    pub fn column(&self) -> usize {
        self.column
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.msg)?;
        if self.line != 0 || self.column != 0 {
            write!(formatter, " at line {} column {}", self.line, self.column)?;
        }
        Ok(())
    }
}

impl std::error::Error for Error {}

impl crate::serialization::ser::Error for Error {
    fn custom<T: fmt::Display>(msg: T) -> Self {
        Error {
            msg: msg.to_string(),
            line: 0,
            column: 0,
            code: None,
        }
    }
}

impl crate::serialization::de::Error for Error {
    fn custom<T: fmt::Display>(msg: T) -> Self {
        Error {
            msg: msg.to_string(),
            line: 0,
            column: 0,
            code: None,
        }
    }
}

impl From<crate::Error> for Error {
    fn from(error: crate::Error) -> Error {
        Error {
            msg: error.code.message().to_string(),
            line: error.line as usize,
            column: error.column as usize,
            code: Some(error.code),
        }
    }
}

impl From<Error> for crate::Error {
    fn from(error: Error) -> crate::Error {
        let code = match error.code {
            Some(code) => code,
            None => crate::error::ErrorCode::Val,
        };
        crate::Error::new(code, error.line as u64, error.column as u64)
    }
}
