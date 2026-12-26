//! An implementation of the PPMd compression methods.
//! Reads and writes raw PPMd var.H streams as stored in 7z (method 03 04 01), and raw PPMd var.I rev.1 streams as stored in zip (method 98).
//! * `C/Ppmd7.c`, `C/Ppmd.h`, `C/Ppmd7Enc.c`, `C/Ppmd7Dec.c`: var.H model, sub-allocator, encoder and decoder * `C/Ppmd8.c`, `C/Ppmd8Dec.c`, `C/Ppmd8Enc.c`: var.I rev.1 model, sub-allocator, restore methods, encoder and decoder
//! Safe Rust cannot form those aliasing pointers, so the arena is a `Vec<u8>` addressed by the same byte offsets with explicit little-endian field accessors. The observable encoded/decoded bytes, model restarts and memory limits are unchanged. `Context` owns its output `Vec`, and the `*_from_bytes` entry points swap a caller's buffer in and out to preserve its capacity and pointer reuse. Allocator failure injection tests are omitted because Rust's global allocator is not injectable; memory-limit pre-checks and all round-trip assertions remain.
#![allow(non_camel_case_types, non_upper_case_globals)]
// Orthodox Rust requires every named function to end with an explicit return.
#![allow(clippy::needless_return)]

pub mod common;
pub mod io;

mod decoder;
mod encoder;
mod model_common;
mod model_h;
mod model_i;

pub use common::*;
pub use encoder::{
    compress_to_dynamic, compress_to_slice, writer_destroy, writer_finish, writer_init,
    writer_write, Writer,
};
#[cfg(test)]
pub(crate) mod test_support;

pub use decoder::{
    decompress_from_bytes, decompress_from_context, decompress_to_writer, reader_destroy,
    reader_init, reader_read, Reader,
};

#[cfg(test)]
mod ppmd_stream_test;
#[cfg(test)]
mod ppmd_test;
