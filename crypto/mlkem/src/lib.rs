//! ML-KEM (Module-Lattice-Based Key-Encapsulation Mechanism).
//! See: <https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.203.pdf>
#![allow(non_camel_case_types, non_upper_case_globals)]

#[allow(dead_code)]
mod _mlkem;
#[allow(dead_code)]
mod _sha3;
mod crypto;
mod mlkem;
mod sha3;
mod shake;

pub use mlkem::*;

#[cfg(test)]
mod mlkem_test;
