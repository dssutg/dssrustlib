//! # deflate
//! Deflate compression and decompression, following RFC 1950 (zlib), RFC 1951 (DEFLATE) and RFC 1952 (gzip), plus raw Deflate64.
//! - [`compress_raw`], [`compress_zlib`], [`compress_gzip`] and [`compress_raw64`] compress a byte slice into a dynamic vector; [`Deflate_Level`] trades speed for size. - [`writer_init`] sets up a [`Writer`] that compresses to a [`Stream`] as data is written. - [`decompress_raw`], [`decompress_zlib`], [`decompress_gzip`] and [`decompress_raw64`] decompress into memory; the `_to_writer` functions stream the output to a [`Stream`] instead. - [`reader_init`] sets up a [`Reader`] that decompresses as it is read. - A gzip file's members are decompressed one after another. - [`compress::Options`] caps the output size and working memory, and reports progress.
#![allow(non_camel_case_types, non_upper_case_globals)]

pub mod checksum;
pub mod common;
pub mod compress;
pub mod deflate;
pub mod gzip;
pub mod inflate;
pub mod optimal;
pub mod writer;

pub use common::*;
pub use compress::{
    Error, GZIP_Error, General_Error, IoError, Options, Progress, Progress_Proc, Seek_From, Stream,
    Stream_Mode, Stream_Mode_Set, ZLIB_Error,
};
pub use deflate::*;
pub use gzip::*;
pub use inflate::*;
pub use optimal::*;
pub use writer::*;

#[cfg(test)]
mod declared_size_test;
#[cfg(test)]
mod deflate64_test;
#[cfg(test)]
mod deflate_test;
#[cfg(test)]
mod gzip_test;
#[cfg(test)]
mod inflate_test;
#[cfg(test)]
mod input_errors_test;
#[cfg(test)]
mod optimal_test;
#[cfg(test)]
mod progress_test;
#[cfg(test)]
mod reader_edges_test;
#[cfg(test)]
mod strategies_test;
#[cfg(test)]
mod writer_test;
