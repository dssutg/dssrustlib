//! Package pbkdf2 implements the PBKDF2 password-based key derivation function.
//! Because workspace crates are independent, this crate inlines both implementations as private `hash` and `hmac` modules and re-exports the hash `Algorithm` enum at the crate root. No sibling crate is referenced.
#![allow(non_camel_case_types, non_upper_case_globals)]

// The inlined hash/hmac implementations are supersets of what PBKDF2 calls.
#[allow(dead_code)]
mod hash;
#[allow(dead_code)]
mod hmac;
mod pbkdf2;

pub use hash::Algorithm;
pub use pbkdf2::*;

#[cfg(test)]
mod pbkdf2_test;
