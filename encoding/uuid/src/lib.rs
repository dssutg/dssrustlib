//! Universally Unique Identifiers (UUIDs) according to RFC 4122, with the additions from RFC 9562.
//! UUIDs are represented in memory as [`Identifier`], a 16-byte big-endian array, and are textually represented in the 8-4-4-4-12 format: `00000000-0000-v000-V000-000000000000`. `v` contains the version bits and `V` contains the variant bits; the meaning of the other bits is version-dependent.
//! The crate provides: - version 1, 4, 6 and 7 generation in [`generate_v1`], [`generate_v4`], [`generate_v6`], [`generate_v7_basic`] and [`generate_v7_with_counter`]; - version 3 and 5 (legacy MD5/SHA-1) name-based generation in the [`legacy`] module; - version 8 hashing and arbitrary-data stamping in [`generate_v8_hash_bytes`], [`generate_v8_hash_string`], [`stamp_v8_int`], [`stamp_v8_array`] and [`stamp_v8_slice`]; - parsing, formatting, and timestamp/clock-sequence/node accessors in [`read`], [`to_string_allocated`], [`to_string_buffer`], [`raw_time_v1`], [`raw_time_v6`], [`raw_time_v7`], [`time_v1`], [`time_v6`], [`time_v7`] and [`counter_v7`].
//! Random generation uses `/dev/urandom` on Unix and `BCryptGenRandom` on Windows. On other targets it falls back to a portable mixing source built on the standard library's OS-seeded `RandomState`; see the crate's private random helper for details.
//! - Rust has no default arguments, so optional `Maybe(T)` parameters become `Option<T>` and callers pass `None` explicitly. The named members (`generate_v7_basic`, `generate_v7_with_counter`, `generate_v8_hash_bytes`, `generate_v8_hash_string`, `stamp_v8_int`, `stamp_v8_array`, `stamp_v8_slice`, `to_string_allocated`, `to_string_buffer`, and the legacy `*_bytes`/`*_string` functions) keep their names; bare aliases are provided for the common string/slice/allocating forms. - Allocator parameters disappear.
#![allow(non_camel_case_types, non_upper_case_globals)]
// Orthodox Rust requires explicit trailing returns, which standard clippy flags as needless_return.
#![allow(clippy::needless_return)]
#![warn(missing_docs)]

mod common;
mod generation;
#[allow(dead_code)]
mod hash;
pub mod io;
pub mod legacy;
mod reading;
mod stamping;
pub mod time;
mod writing;

pub use common::*;
pub use generation::*;
pub use hash::Algorithm;
pub use reading::*;
pub use stamping::*;
pub use writing::*;

#[cfg(test)]
mod uuid_test;
