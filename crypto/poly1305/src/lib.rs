//! Poly1305 one-time MAC algorithm.
//! The private fiat-crypto field backend from `core:crypto/_fiat/field_poly1305` is inlined as a private module so this crate is standalone with no dependencies.
//! See: - <https://datatracker.ietf.org/doc/html/rfc8439>

#![allow(non_camel_case_types, non_upper_case_globals)]

#[allow(dead_code)]
mod field_poly1305;
mod poly1305;

pub use poly1305::*;

#[cfg(test)]
mod poly1305_test;
