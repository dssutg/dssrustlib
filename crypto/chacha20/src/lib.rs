//! ChaCha20 and XChaCha20 stream ciphers.
//! The private `core:crypto/_chacha20` reference implementation is inlined as private modules so this crate is standalone with no dependencies.
//! See: - <https://datatracker.ietf.org/doc/html/rfc8439> - <https://datatracker.ietf.org/doc/draft-irtf-cfrg-xchacha/03/>

#![allow(non_camel_case_types, non_upper_case_globals)]

mod chacha20;
mod chacha20_impl;
mod chacha20_ref;

pub use chacha20::*;

#[cfg(test)]
mod chacha20_test;
