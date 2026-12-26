//! Package hkdf implements the HMAC-based Extract-and-Expand Key Derivation Function (HKDF).
//! Because workspace crates are independent, this crate inlines both implementations as private `hash` and `hmac` modules and re-exports the hash `Algorithm` enum at the crate root. No sibling crate is referenced.
#![allow(non_camel_case_types, non_upper_case_globals)]

// The inlined hash/hmac implementations are supersets of what HKDF calls.
#[allow(dead_code)]
mod hash;
mod hkdf;
#[allow(dead_code)]
mod hmac;

pub use hash::Algorithm;
pub use hkdf::*;

#[cfg(test)]
mod hkdf_test;
