//! Legacy Keccak hash algorithm family.
//! During the SHA-3 standardization process, the padding scheme was changed, so Keccak and SHA-3 produce different outputs. Most users should use SHA-3 and/or SHAKE instead; this legacy family is provided for backward compatibility.
#![allow(non_camel_case_types, non_upper_case_globals)]

mod _sha3;

pub mod keccak;

pub use keccak::*;

#[cfg(test)]
mod keccak_test;
