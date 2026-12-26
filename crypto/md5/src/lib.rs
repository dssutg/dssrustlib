//! MD5 hash algorithm.
//! WARNING: The MD5 algorithm is known to be insecure and should only be used for interoperating with legacy applications.
//! See: - <https://eprint.iacr.org/2005/075> - <https://datatracker.ietf.org/doc/html/rfc1321>
#![allow(non_camel_case_types, non_upper_case_globals)]

pub mod md5;

pub use md5::*;

#[cfg(test)]
mod md5_test;
