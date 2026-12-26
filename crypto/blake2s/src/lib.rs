//! Package blake2s implements the BLAKE2s cryptographic hash function.
//! The arithmetic and message schedule are identical.
#![allow(non_camel_case_types, non_upper_case_globals)]

mod _blake2;
mod blake2s;

pub use blake2s::*;

#[cfg(test)]
mod blake2s_test;
