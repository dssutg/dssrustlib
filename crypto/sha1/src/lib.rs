//! SHA1 hash algorithm.
//! WARNING: The SHA1 algorithm is known to be insecure and should only be used for interoperating with legacy applications.
//! See: - <https://eprint.iacr.org/2017/190> - <https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.180-4.pdf> - <https://datatracker.ietf.org/doc/html/rfc3174>
//! - Wrapping arithmetic is explicit because unsigned overflow panics in debug builds in Rust.
#![allow(non_camel_case_types, non_upper_case_globals)]

pub mod sha1;

pub use sha1::*;

#[cfg(test)]
mod sha1_test;
