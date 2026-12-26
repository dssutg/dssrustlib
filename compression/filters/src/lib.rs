//! Reversible filters that make executables and other data compress better.
//! Branch converters (BCJ) for x86, PowerPC, IA-64, ARM, ARM Thumb, SPARC, ARM64 and RISC-V, Delta, Swap2/Swap4, and 7-Zip's four-stream BCJ2, as used by xz (and zip method 95) and 7z. Each filter runs in place over a buffer (BCJ2 one-shot between whole buffers), or streams through [`Reader`] and [`Writer`] (and [`Bcj2_Reader`] / [`Bcj2_Writer`] for BCJ2).
//! * `C/Bra.c`, `C/Bra86.c`, `C/BraIA64.c`: branch converters * `C/Delta.c`: Delta * `C/SwapBytes.c`: Swap2 and Swap4 * `C/Bcj2.c`, `C/Bcj2Enc.c`: BCJ2 decoder and encoder
//! The output is byte-identical to the SDK's.
#![allow(non_camel_case_types, non_upper_case_globals)]
// Orthodox Rust requires every named function to end with an explicit return.
#![allow(clippy::needless_return)]

pub mod bcj2;
pub mod branch;
pub mod common;
pub mod delta;
pub mod io;
pub mod stream;
pub mod swap;

pub use bcj2::*;
pub use branch::*;
pub use common::*;
pub use delta::*;
pub use stream::*;
pub use swap::*;

#[cfg(test)]
mod filters_test;

#[cfg(test)]
mod filters_stream_test;
