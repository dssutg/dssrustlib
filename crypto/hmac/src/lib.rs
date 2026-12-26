//! Package hmac implements the HMAC keyed-hash message authentication code with a selectable hash algorithm.
//! `final` is a reserved word in Rust and is exposed as `r#final`.
//! There is no dependency on any sibling crate.
#![allow(non_camel_case_types, non_upper_case_globals)]

mod hash;
mod hmac;

pub use hash::Algorithm;
pub use hmac::*;

#[cfg(test)]
mod hash_test;
#[cfg(test)]
mod hmac_test;
