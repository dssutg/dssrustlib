//! KMAC message authentication code (MAC) algorithm (NIST SP 800-185).
//! See: - <https://nvlpubs.nist.gov/nistpubs/specialpublications/nist.sp.800-185.pdf>
//! - `verify` has no allocator parameter in Rust; it allocates its derived-tag `Vec` internally.
#![allow(non_camel_case_types, non_upper_case_globals)]

mod _sha3;

pub mod kmac;

pub use kmac::*;

#[cfg(test)]
mod kmac_test;
