//! AEAD_CHACHA20_POLY1305 and AEAD_XCHACHA20_POLY1305 algorithms.
//! The ChaCha20 and Poly1305 implementations it used from sibling packages are inlined as private modules so this crate is standalone with no dependencies.
//! Where AEAD stands for Authenticated Encryption with Additional Data.
//! See: - <https://www.rfc-editor.org/rfc/rfc8439> - <https://datatracker.ietf.org/doc/html/draft-arciszewski-xchacha-03>

#![allow(non_camel_case_types, non_upper_case_globals)]

#[allow(dead_code)]
mod chacha20;
mod chacha20_impl;
mod chacha20_ref;
#[allow(dead_code)]
mod field_poly1305;
#[allow(dead_code)]
mod poly1305;

mod chacha20poly1305;

pub use chacha20::{Implementation, DEFAULT_IMPLEMENTATION};
pub use chacha20poly1305::*;

#[cfg(test)]
mod chacha20poly1305_test;
