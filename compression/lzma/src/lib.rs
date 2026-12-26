//! Implementation of the LZMA and LZMA2 compression methods, plus the `.lzma`, raw LZMA/LZMA2 and lzip container formats.
//! - C/LzmaDec.c, C/Lzma2Dec.c: decoder - C/LzmaEnc.c, C/Lzma2Enc.c: encoder - C/LzFind.c, C/LzHash.h: match finders - DOC/lzma-specification.txt: format
//! Level presets and `.lzma` dictionary-size rounding follow xz by Lasse Collin. The lzip format follows the lzip manual by Antonio Diaz Diaz.
#![allow(non_camel_case_types, non_upper_case_globals)]

pub mod common;
pub mod compress;
pub mod decompress;
pub mod encoder;
pub mod errors;
pub mod io;
pub mod lzip;
pub mod stream;

pub use common::*;
pub use compress::*;
pub use decompress::*;
pub use errors::*;
pub use io::*;
pub use lzip::*;
pub use stream::*;

#[cfg(test)]
mod context_test_helpers;

#[cfg(test)]
mod lzma_test;

#[cfg(test)]
mod lzip_test;

#[cfg(test)]
mod lzma_stream_test;

#[cfg(test)]
mod lzma_writer_test;

#[cfg(test)]
mod lzma_options_test;

#[cfg(test)]
mod lzma_edge_test;
