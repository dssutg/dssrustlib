//! TurboSHAKE extendable-output function (XOF) family (RFC 9861).
//! Rust has no default arguments, so `init_128`/`init_256` use the default and `init_128_with_domain_sep`/`init_256_with_domain_sep` accept an explicit byte.
//! See: - <https://www.rfc-editor.org/rfc/rfc9861>
#![allow(non_camel_case_types, non_upper_case_globals)]

mod _sha3;

pub mod turboshake;

pub use turboshake::*;

#[cfg(test)]
mod turboshake_test;
