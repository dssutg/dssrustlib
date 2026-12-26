//! # png
//! Reader and writer for Portable Network Graphics (PNG) images, supporting the W3C PNG Third Edition specification (excluding APNG animation frames).
//! It inlines privately the deflate/zlib compressor/decompressor and image pixel helpers so it has no dependencies, including on workspace crates. Allocator arguments and borrowed slices become owned `Vec`/`String` values, and packed raw records are encoded/decoded explicitly without `unsafe`.
#![allow(non_camel_case_types, non_upper_case_globals)]

#[allow(dead_code)]
mod checksum;
#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod compress;
#[allow(dead_code)]
mod deflate;
#[allow(dead_code)]
mod gzip;
#[allow(dead_code)]
mod inflate;

pub mod image;
mod png_common;
mod png_helpers;
mod png_read;
mod png_save;

pub use common::{Deflate, Deflate_Level, Strategy};
pub use compress::{
    destroy_context, init_context_from_slice, init_context_from_stream, Context, IoError,
    Seek_From, Stream, Stream_Mode, Stream_Mode_Set,
};
pub use image::{
    Alpha_Key, Chunk, Exif, Exif_Byte_Order, GA_Pixel, GA_Pixel_16, G_Pixel, G_Pixel_16,
    General_Image_Error, Image, Options, PNG_Chunk, PNG_Chunk_Header, PNG_Chunk_Type,
    PNG_Color_Type, PNG_Error, PNG_Info, PNG_Interlace_Method, RGBA_Pixel, RGBA_Pixel_16,
    RGB_Pixel, RGB_Pixel_16, Which_File_Type, PNG_IHDR, PNG_IHDR_SIZE,
};
pub use png_common::*;
pub use png_helpers::*;
pub use png_read::*;
pub use png_save::*;

///
pub enum Load_Input<'a> {
    /// Complete PNG bytes.
    Bytes(&'a [u8]),
    /// Path to a PNG file.
    File(&'a str),
    /// A compression context positioned at the signature.
    Context(&'a mut Context),
}

/// Loads a PNG image from bytes, a file, or a compression context.
pub fn load(input: Load_Input<'_>, options: Options) -> Result<Image, Error> {
    match input {
        Load_Input::Bytes(data) => return load_from_bytes(data, options),
        Load_Input::File(path) => return load_from_file(path, options),
        Load_Input::Context(ctx) => return load_from_context(ctx, options),
    }
}

/// Destroys a PNG image; ownership makes this a no-op.
pub fn destroy_image(img: Image) {
    drop(img);
    return;
}

#[cfg(test)]
mod png_test;
