//! Package siphash implements the SipHash keyed hash function family (SipHash-1-3, SipHash-2-4, and SipHash-4-8).
//! `final` is a reserved word in Rust and is exposed as `r#final`.
//! Rust has no overloading, so every typed member keeps its suffixed name (`sum_string_*`, `sum_bytes_*`, `sum*_to_buffer_*`, `verify_u64_*`, `verify_bytes_*`). The bare group names are also provided for the byte-slice returning-u64 / byte-slice verify forms; the string, buffer, and u64-tag forms remain available under their explicit names.
#![allow(non_camel_case_types, non_upper_case_globals)]

mod siphash;

pub use siphash::*;

#[cfg(test)]
mod siphash_test;
