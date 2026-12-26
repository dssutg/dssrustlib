//! LEB128 variable-length integer encoding and decoding, as used by DWARF and DEX files.
#![allow(non_camel_case_types, non_upper_case_globals)]
// Orthodox Rust requires explicit returns; clippy prefers the opposite.
#![allow(clippy::needless_return, clippy::question_mark)]

mod leb128;

pub use leb128::*;

#[cfg(test)]
mod varint_test;
