//! # Attribution
//! - Copyright 2016 Ginger Bill. - Copyright 2021-2026 Jeroen van Rijn <nom@duclavier.com>. - Contributors: Ginger Bill (initial CRC-32, DJB2, FNV, Jenkins, Murmur, sdbm, ginger16, first Adler-32); Jeroen van Rijn (CRC-16/64, hardware CRC-32, `crc32_combine`, Adler-32 rewrites); Manuel (MurmurHash3). - `crc64_xz` is based on Mark Adler's v1.4 implementation in C, under the zlib license. - `xxhash` is based on Yann Collet's reference xxHash implementation.
//! - All functions take ordinary Rust slices. - Hardware-accelerated CRC-32/CRC-64/Adler-32 and SIMD xxHash paths are deliberately omitted; the portable table/scalar algorithms compute the same results. The `*_simd_generic` parity helpers delegate to scalar code.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case)]
// Orthodox Rust requires explicit returns and indexed loops; those two Clippy lints suggest the opposite (iterator adapters / implicit tail expressions).
#![allow(clippy::needless_return, clippy::needless_range_loop)]

mod crc;
mod crc32;
mod hash;
mod mini;
mod murmur3;
mod util;

pub mod xxhash;

pub use crc::*;
pub use crc32::*;
pub use hash::*;
pub use mini::*;
pub use murmur3::*;

#[cfg(test)]
mod hash_test;
#[cfg(test)]
mod xxhash_test;
