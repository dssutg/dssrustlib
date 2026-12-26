//! Package sha2 implements the SHA-2 family of cryptographic hash functions: SHA-224, SHA-256, SHA-384, SHA-512, and SHA-512/256.
#![allow(non_camel_case_types, non_upper_case_globals)]

mod sha2;

pub use sha2::*;

#[cfg(test)]
mod sha2_test;
