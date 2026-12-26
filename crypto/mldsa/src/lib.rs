//! ML-DSA (Module-Lattice-Based Digital Signature Algorithm).
//! See: <https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.204.pdf>
#![allow(non_camel_case_types, non_upper_case_globals)]

#[allow(dead_code)]
mod _mldsa;
#[allow(dead_code)]
mod _sha3;
mod crypto;
mod mldsa;
mod shake;

pub use mldsa::*;

#[cfg(test)]
mod mldsa_test;
