//! A generic interface to Authenticated Encryption with Associated Data (AEAD) algorithms.
//! `dst` and plaintext/ciphertext cannot alias in safe Rust.
//! WARNING: Reusing the same key + iv to seal (encrypt) multiple messages results in catastrophic loss of security for most algorithms.

#![allow(non_camel_case_types, non_upper_case_globals)]

// Their modules stay private; only `aead`'s own public surface and the implementation selectors below are re-exported.
mod aegis;
#[allow(dead_code)]
mod aes;
#[allow(dead_code)]
mod chacha20;
mod chacha20_impl;
mod chacha20_ref;
#[allow(dead_code)]
mod chacha20poly1305;
mod ct64;
mod deoxysii;
#[allow(dead_code)]
mod field_poly1305;
#[allow(dead_code)]
mod poly1305;

mod aead;

pub use aead::*;

#[cfg(test)]
mod aead_test;
