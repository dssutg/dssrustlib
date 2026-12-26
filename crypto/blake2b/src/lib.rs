//! Package blake2b implements the BLAKE2b cryptographic hash function.
//! The arithmetic and message schedule are identical.
#![allow(non_camel_case_types, non_upper_case_globals)]

mod _blake2;
mod blake2b;

pub use blake2b::*;

#[cfg(test)]
mod blake2b_test;
