//! Shared xxHash constants, configuration flags, endian-safe reads, and rotation helpers.

#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::util::{read_le_u32, read_le_u64, write_le_u64};

/// xxHash major version number.
pub const XXH_VERSION_MAJOR: u32 = 0;
/// xxHash minor version number.
pub const XXH_VERSION_MINOR: u32 = 8;
/// xxHash release number.
pub const XXH_VERSION_RELEASE: u32 = 1;
/// Numeric xxHash version: major * 10000 + minor * 100 + release.
pub const XXH_VERSION_NUMBER: u32 =
    XXH_VERSION_MAJOR * 100 * 100 + XXH_VERSION_MINOR * 100 + XXH_VERSION_RELEASE;

/// Kept as a parity constant; Rust reads bytes safely regardless.
pub const XXH_FORCE_MEMORY_ACCESS: u32 = 2;
/// Whether xxHash performs the pointer-alignment check. Kept as a parity constant; Rust slice reads do not need alignment checks.
pub const XXH_FORCE_ALIGN_CHECK: bool = false;
///
pub const XXH_DISABLE_PREFETCH: bool = true;

/// Alignment expectation for a buffer passed to the low-level read helpers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Alignment {
    /// Buffer is aligned for the corresponding integer type.
    Aligned,
    /// Buffer has no alignment guarantee.
    Unaligned,
}

/// Error result used by the streaming state entry points.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error {
    /// No error.
    None = 0,
    /// Generic allocation, null-state, or invalid-secret error.
    Error = 1,
}

/// Rotates a 32-bit value left by `r` bits.
pub fn XXH_rotl32(x: u32, r: u32) -> u32 {
    return x.rotate_left(r);
}

/// Rotates a 64-bit value left by `r` bits.
pub fn XXH_rotl64(x: u64, r: u64) -> u64 {
    return x.rotate_left(r as u32);
}

/// Reads a little-endian 32-bit value from the start of `buf`.
/// The `alignment` argument is retained for API parity; safe Rust reads do not distinguish aligned and unaligned slices.
pub fn XXH32_read32(buf: &[u8], alignment: Alignment) -> u32 {
    let _ = alignment;
    return read_le_u32(buf);
}

/// Reads a little-endian 64-bit value from the start of `buf`.
/// The `alignment` argument is retained for API parity.
pub fn XXH64_read64(buf: &[u8], alignment: Alignment) -> u64 {
    let _ = alignment;
    return read_le_u64(buf);
}

/// Reads `W` consecutive little-endian 64-bit values into an array.
pub fn XXH64_read64_simd<const W: usize>(buf: &[u8], alignment: Alignment) -> [u64; W] {
    let _ = alignment;
    let mut res = [0u64; W];
    for i in 0..W {
        res[i] = read_le_u64(&buf[8 * i..]);
    }
    return res;
}

/// Writes `W` consecutive `u64` values as little-endian bytes into `buf`.
pub fn XXH64_write64_simd<const W: usize>(buf: &mut [u8], value: [u64; W], alignment: Alignment) {
    let _ = alignment;
    for i in 0..W {
        write_le_u64(&mut buf[8 * i..], value[i]);
    }
    return;
}
