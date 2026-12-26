//! Deoxys-II-256 Authenticated Encryption with Additional Data (AEAD) algorithm.
//! The private bitsliced AES round implementation from `core:crypto/_aes/ct64` is inlined as a private module so this crate is standalone with no dependencies.
//! This standalone crate defines the equivalent [Implementation] selector itself and re-exports it here. The hardware-accelerated AES-NI/NEON paths are omitted; `Hardware` falls back to the portable implementation, which is byte-identical.
//! See: - <https://sites.google.com/view/deoxyscipher> - <https://thomaspeyrin.github.io/web/assets/docs/papers/Jean-etal-JoC2021.pdf>

#![allow(non_camel_case_types, non_upper_case_globals)]

#[allow(dead_code)]
mod ct64;
mod deoxysii;

pub use deoxysii::*;

#[cfg(test)]
mod deoxysii_test;
