//! SHAKE and cSHAKE extendable-output function (XOF) families.
//! The SHA3 hash algorithm can be found in `sha3`.
//! See: - <https://nvlpubs.nist.gov/nistpubs/fips/nist.fips.202.pdf> - <https://nvlpubs.nist.gov/nistpubs/specialpublications/nist.sp.800-185.pdf>
#![allow(non_camel_case_types, non_upper_case_globals)]

mod _sha3;

pub mod shake;

pub use shake::*;

#[cfg(test)]
mod shake_test;
