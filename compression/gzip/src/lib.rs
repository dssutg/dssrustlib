//! # gzip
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

pub use common::{
    Gzip_Compression as Compression, Gzip_Compression_Flags as Compression_Flags,
    Gzip_Header as Header, Gzip_Header_Flag as Header_Flag, Gzip_Header_Flags as Header_Flags,
    Gzip_Magic as Magic, Gzip_OS as OS, GZIP_MAX_PAYLOAD_SIZE,
};
pub use compress::{
    destroy_context, init_context_from_slice, init_context_from_stream, Context, Error, IoError,
    Options, Seek_From, Stream, Stream_Mode, Stream_Mode_Set,
};
pub use compress::{
    Deflate_Error as E_Deflate, GZIP_Error as E_GZIP, General_Error as E_General,
    ZLIB_Error as E_ZLIB,
};

///
#[allow(non_snake_case)]
pub fn OS_Name(os: OS) -> &'static str {
    return common::gzip_os_name(os);
}

/// Load_Input selects the source of a `load` call.
pub enum Load_Input<'a> {
    /// Read compressed bytes from a slice.
    Bytes(&'a [u8]),
    /// Read compressed bytes from a file.
    File(&'a str),
    /// Read compressed bytes from a codec context.
    Context(&'a mut Context),
}

///
pub fn load<'a>(
    input: Load_Input<'a>,
    output: &mut Vec<u8>,
    expected_output_size: isize,
) -> Result<(), Error> {
    match input {
        Load_Input::Bytes(data) => return load_from_bytes(data, output, expected_output_size),
        Load_Input::File(filename) => {
            return load_from_file(filename, output, expected_output_size)
        }
        Load_Input::Context(ctx) => return load_from_context(ctx, expected_output_size),
    }
}

/// load_from_file decompresses a gzip file read from disk into a dynamic vector.
pub fn load_from_file(
    filename: &str,
    output: &mut Vec<u8>,
    expected_output_size: isize,
) -> Result<(), Error> {
    let data = match std::fs::read(filename) {
        Ok(data) => data,
        Err(_) => return Err(Error::General(compress::General_Error::File_Not_Found)),
    };
    return load_from_bytes(&data, output, expected_output_size);
}

/// load_from_bytes decompresses a gzip file from a byte slice into a dynamic vector.
pub fn load_from_bytes(
    data: &[u8],
    output: &mut Vec<u8>,
    expected_output_size: isize,
) -> Result<(), Error> {
    return gzip::decompress_gzip_from_bytes(
        output,
        data,
        expected_output_size,
        Options::default(),
    );
}

/// load_from_context decompresses a gzip file from a Context into its output vector.
pub fn load_from_context(ctx: &mut Context, expected_output_size: isize) -> Result<(), Error> {
    return gzip::decompress_gzip_from_context(ctx, expected_output_size, Options::default());
}

#[cfg(test)]
mod gzip_test;
