//! # zlib
//! Allocators are replaced by Rust ownership.
#![allow(non_camel_case_types, non_upper_case_globals)]

#[allow(dead_code)]
mod checksum;
#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod compress;
#[allow(dead_code)]
mod gzip;
#[allow(dead_code)]
mod inflate;

pub use compress::{
    destroy_context, init_context_from_slice, init_context_from_stream, Context, Deflate_Error,
    Error, General_Error, IoError, Options, Seek_From, Stream, Stream_Mode, Stream_Mode_Set,
    ZLIB_Error,
};

/// inflate_from_context decompresses a zlib stream or raw Deflate from a Context into its output vector.
pub fn inflate_from_context(
    ctx: &mut Context,
    raw: bool,
    expected_output_size: isize,
) -> Result<(), Error> {
    if raw {
        return inflate::decompress_raw_from_context(ctx, expected_output_size, Options::default());
    }
    return inflate::decompress_zlib_from_context(ctx, expected_output_size, Options::default());
}

/// inflate_raw decompresses raw Deflate from a Context into its output vector.
pub fn inflate_raw(z: &mut Context, expected_output_size: isize) -> Result<(), Error> {
    return inflate::decompress_raw_from_context(z, expected_output_size, Options::default());
}

/// inflate_from_byte_array decompresses a zlib stream or raw Deflate from a byte slice into a dynamic vector.
pub fn inflate_from_byte_array(
    data: &[u8],
    output: &mut Vec<u8>,
    raw: bool,
    expected_output_size: isize,
) -> Result<(), Error> {
    if raw {
        return inflate::decompress_raw_from_bytes(
            output,
            data,
            expected_output_size,
            Options::default(),
        );
    }
    return inflate::decompress_zlib_from_bytes(
        output,
        data,
        expected_output_size,
        Options::default(),
    );
}

/// inflate_from_byte_array_raw decompresses raw Deflate from a byte slice into a dynamic vector.
pub fn inflate_from_byte_array_raw(
    data: &[u8],
    output: &mut Vec<u8>,
    expected_output_size: isize,
) -> Result<(), Error> {
    return inflate::decompress_raw_from_bytes(
        output,
        data,
        expected_output_size,
        Options::default(),
    );
}

///
pub fn inflate(
    data: &[u8],
    output: &mut Vec<u8>,
    raw: bool,
    expected_output_size: isize,
) -> Result<(), Error> {
    return inflate_from_byte_array(data, output, raw, expected_output_size);
}

#[cfg(test)]
mod zlib_test;
