//! Shoco short-string compression and decompression.
//! Shoco encodes short English strings by packing frequent character runs into one, two, or four bytes. Bytes the model does not pack are emitted literally; non-ASCII bytes get a zero sentinel byte first so a compressed stream remains self-delimiting.
//! Functions that returned a freshly allocated string or byte slice return an owned [`Vec<u8>`] instead, and allocation-failure paths are therefore absent. Compression takes `&[u8]` and the allocating decompressor returns `Vec<u8>`, so arbitrary non-UTF-8 payloads still round-trip. - The default model is a `static` rather than a procedure default argument; callers pass `&DEFAULT_MODEL` explicitly.

#![allow(non_camel_case_types, non_upper_case_globals)]
// ORTHODOX-RUST requires explicit trailing returns; standard clippy prefers the opposite, so the style lint is silenced at the crate boundary.
#![allow(clippy::needless_return, clippy::question_mark)]

pub mod model;
pub mod shoco;

#[cfg(test)]
mod shoco_test;

pub use model::*;
pub use shoco::*;
