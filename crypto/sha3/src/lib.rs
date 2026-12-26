//! Package sha3 implements the SHA3 family of cryptographic hash functions: SHA3-224, SHA3-256, SHA3-384, and SHA3-512.
//! The private `_sha3` package is included as a private module (`_sha3.rs`), with the Keccak-f permutation and sponge absorb/finalize core.
//! This is portable and avoids `unsafe`.
#![allow(non_camel_case_types, non_upper_case_globals)]

mod _sha3;
mod sha3;

pub use sha3::*;

#[cfg(test)]
mod sha3_test;
