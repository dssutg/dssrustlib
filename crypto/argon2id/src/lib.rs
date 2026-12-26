//! Package argon2id implements the Argon2id password hashing algorithm.
//! See: <https://datatracker.ietf.org/doc/html/rfc9106/>
#![allow(non_camel_case_types, non_upper_case_globals)]

#[allow(dead_code)]
mod _blake2;
mod argon2id;
#[allow(dead_code)]
mod blake2b;

pub use argon2id::*;

#[cfg(test)]
mod argon2id_test;
