//! Tinyjson -- a tiny JSON parser, printer and path selector.
//! The crate assumes the input stream uses UTF-8 (if it is not so, you need to convert the input encoding to UTF-8 before calling the library).
//! # Modules
//! * [`value`] -- the JSON document model. * [`parser`] -- the JSON parser. * [`printer`] -- the JSON printer/serializer. * [`selector`] -- extraction of values by path expressions. * [`stream`] -- the UTF-8 stream reader used by the parser. * [`error`] -- error codes and reported errors. * [`flags`] -- parser and printer option flags. * [`utf8`] -- rune level UTF-8 helpers.//! # Example
//! ``` use tinyjson::{print_value_to_string, ParseFlags, PrintFlags};
//! let src = r#"{"name": "bob", "petnames": ["first", "second"]}"#; let val = tinyjson::parse_str(src, ParseFlags::EMPTY) .expect("valid JSON") .expect("nonempty input");
//! let printed = print_value_to_string(&val, Some("  "), PrintFlags::OPTIMIZE_STRS); assert_eq!( printed, "{\n  name: bob,\n  petnames: [\n    first,\n    second\n  ]\n}\n" ); # let _: tinyjson::Error = tinyjson::parse_str("{\"a\": .}", ParseFlags::EMPTY).unwrap_err(); ```

/* Copyright (C) 2019-2021 Daniil Stepanov.
 *
 * This file is part of Tinyjson.
 *
 * Use of this source code is governed by the MIT
 * license that can be found in the LICENSE file.
 */

#![forbid(unsafe_code)]
#![warn(missing_docs)]
// The coverage attribute (`#[coverage(off)]`, see AGENTS.md, Coverage) needs the nightly compiler; on stable this crate attribute is inert.
#![cfg_attr(coverage_nightly, feature(coverage_attribute))]

pub mod error;
pub mod flags;
mod lexer;
pub mod parser;
pub mod printer;
pub mod selector;
pub mod serialization;
pub mod json;
pub mod stream;
pub mod utf8;
pub mod value;

pub use error::Error;
pub use flags::{ParseFlags, PrintFlags};
pub use parser::Parser;
pub use printer::{print_str, print_strliteral, print_value, print_value_to_string};
pub use selector::pathval;
pub use value::{Object, Pair, SharedStr, Value};
pub use serialization::{de, ser, Deserialize, DeserializeOwned, Serialize};
pub use json::{from_slice, from_str, from_value, to_string, to_value, to_vec, to_vec_pretty};

/// Implementation details used by the derive macros.
#[doc(hidden)]
pub mod __private {
    pub use crate::serialization::*;
}

use std::io::Read;

/// Parse the given string as a single JSON value.
/// Shorthand for [`parser::Parser::parse`] over the bytes of `src`. Returns `None` for an empty input.
pub fn parse_str(src: &str, flags: ParseFlags) -> Result<Option<Value>, Error> {
    parser::Parser::new(src.as_bytes()).parse(flags)
}

/// Parse the given reader as a single JSON value.
/// Returns `None` for an empty input.
pub fn parse_reader<R: Read>(src: R, flags: ParseFlags) -> Result<Option<Value>, Error> {
    parser::Parser::new(src).parse(flags)
}
