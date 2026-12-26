//! AES block cipher and the ECB, CTR and GCM modes.
//! The portable bitsliced backend from `core:crypto/_aes/ct64` is inlined as a private module so this crate has no dependencies; the hardware-accelerated AES-NI/NEON/VAES variants are intentionally omitted and the `Hardware` implementation selector falls back to the portable path.
//! See: - <https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.197-upd1.pdf> - <https://nvlpubs.nist.gov/nistpubs/Legacy/SP/nistspecialpublication800-38a.pdf> - <https://nvlpubs.nist.gov/nistpubs/Legacy/SP/nistspecialpublication800-38d.pdf>

#![allow(non_camel_case_types, non_upper_case_globals)]

mod aes;
mod ct64;

pub use aes::*;

#[cfg(test)]
mod aes_test;
