//! Yann Collet's xxHash (`core/hash/xxhash`): XXH32, XXH64, and XXH3 (64-bit and 128-bit, one-shot and streaming).

#![allow(non_camel_case_types, non_upper_case_globals)]

pub mod common;
mod streaming;
mod xxhash_3;
mod xxhash_32;
mod xxhash_64;

pub use common::*;
pub use streaming::*;
pub use xxhash_3::*;
pub use xxhash_32::*;
pub use xxhash_64::*;
