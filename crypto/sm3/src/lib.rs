//! SM3 hash algorithm.
//! See: - <https://datatracker.ietf.org/doc/html/draft-sca-cfrg-sm3-02>
//! - Wrapping arithmetic is explicit because unsigned overflow panics in debug builds in Rust.
#![allow(non_camel_case_types, non_upper_case_globals)]

pub mod sm3;

pub use sm3::*;

#[cfg(test)]
mod sm3_test;
