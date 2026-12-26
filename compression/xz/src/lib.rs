//! Implementation of the .xz file format.
//! Concatenated streams and stream padding decode as one, and checks of other types are skipped unverified. `read_index`, `find_block` and `decompress_block` seek through a file's index and decode single blocks.
//! The format follows The .xz File Format 1.2.1 by Lasse Collin and Igor Pavlov; the LZMA SDK's C/XzDec.c and C/XzEnc.c served as references. The required LZMA/LZMA2 implementation is inlined as a private module (`lzma`) so this crate remains standalone with no dependency on the workspace's `lzma` crate.
#![allow(non_camel_case_types, non_upper_case_globals)]

mod lzma;

pub mod common;
pub mod compress;
pub mod crc;
pub mod decompress;
pub mod filters;
pub mod index;
pub mod sha256;
pub mod stream;

pub use common::*;
pub use compress::*;
pub use decompress::*;
pub use index::*;
pub use lzma::errors::*;
pub use stream::*;

pub use crate::lzma::io::{
    Compress_Options, Context, Input_Stream, Output_Stream, Progress, Progress_Handler, Seek_From,
};

#[cfg(test)]
mod xz_test;

#[cfg(test)]
mod xz_hostile_test;

#[cfg(test)]
mod xz_index_test;

#[cfg(test)]
mod xz_stream_test;

#[cfg(test)]
mod xz_options_test;

#[cfg(test)]
mod xz_edge_test;
