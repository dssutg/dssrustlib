//! Decoders for PKZIP's legacy compression methods: Shrink (1), Reduce (2-5) and Implode (6).
//! Each method has a one-shot slice/context decoder, a dynamic output decoder and a streaming `Reader` plus `*_to_writer` helpers.
//! `Context` owns its output `Vec` rather than pointing at a caller's dynamic array; the `*_from_bytes` functions swap the caller's buffer in and out so capacity and reuse behaviour are preserved.
#![allow(non_camel_case_types, non_upper_case_globals)]
// Orthodox Rust requires every named function to end with an explicit return.
#![allow(clippy::needless_return)]

pub mod common;
pub mod io;

mod bits;
pub mod expand;
pub mod explode;
mod output;
pub mod stream;
#[cfg(test)]
pub(crate) mod test_support;
pub mod unshrink;

pub use expand::*;
pub use explode::*;
pub use stream::*;
pub use unshrink::*;

#[cfg(test)]
mod explode_test;
#[cfg(test)]
mod legacy_limits_test;
#[cfg(test)]
mod legacy_stream_test;
#[cfg(test)]
mod reduce_test;
#[cfg(test)]
mod shrink_test;

pub use common::*;
