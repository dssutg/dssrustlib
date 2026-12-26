//! AEGIS-128L and AEGIS-256 Authenticated Encryption with Additional Data (AEAD) algorithms.
//! The private bitsliced AES round implementation from `core:crypto/_aes/ct64` is inlined as a private module so this crate is standalone with no dependencies.
//! This standalone crate defines the equivalent [Implementation] selector itself and re-exports it here. The hardware-accelerated AES-NI/NEON paths are omitted; `Hardware` falls back to the portable implementation, which is byte-identical.
//! See: - <https://www.rfc-editor.org/rfc/rfc10032>

#![allow(non_camel_case_types, non_upper_case_globals)]

mod aegis;
#[allow(dead_code)]
mod ct64;

pub use aegis::*;

#[cfg(test)]
mod aegis_test;
