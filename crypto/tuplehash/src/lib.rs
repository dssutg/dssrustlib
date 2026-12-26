//! TupleHash and TupleHashXOF algorithms (NIST SP 800-185).
//! See: - <https://nvlpubs.nist.gov/nistpubs/specialpublications/nist.sp.800-185.pdf>
#![allow(non_camel_case_types, non_upper_case_globals)]

mod _sha3;

pub mod tuplehash;

pub use tuplehash::*;

#[cfg(test)]
mod tuplehash_test;
