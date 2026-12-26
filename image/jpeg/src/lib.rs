//! # jpeg
//! Loading supports baseline, extended sequential, progressive DCT, 12-bit DCT, lossless (SOF3), DNL, two-component grayscale plus alpha, arithmetic coding, and hierarchical mode decoded at full resolution. Saving supports 8-bit baseline/extended/progressive, 12-bit extended/progressive from 16-bit input, lossless 8/16-bit with all seven predictors, optimized Huffman tables, arithmetic coding, restart intervals, and Gray, Gray+Alpha, YCbCr, RGB, CMYK and YCCK colour spaces.
#![allow(non_camel_case_types, non_upper_case_globals)]

#[allow(dead_code)]
mod compress;
pub mod image;
mod jpeg_common;
mod jpeg_read;
mod jpeg_save;

pub use compress::{
    destroy_context, init_context_from_slice, init_context_from_stream, Context, IoError,
    Seek_From, Stream, Stream_Mode, Stream_Mode_Set,
};
pub use image::{
    Exif, Exif_Byte_Order, GA_Pixel, GA_Pixel_16, G_Pixel, G_Pixel_16, Image, JFIF_Unit,
    JFXX_Extension_Code, JPEG_Color_Space, JPEG_Entropy_Coding, JPEG_Info, JPEG_Lossless_Predictor,
    JPEG_Marker, JPEG_Profile, JPEG_Save_Options, JPEG_Segment, JPEG_Subsampling, Options,
    RGBA_Pixel, RGBA_Pixel_16, RGB_Pixel, RGB_Pixel_16, Which_File_Type, JFIF_APP0, JFXX_APP0,
};
pub use jpeg_common::*;
pub use jpeg_read::*;
pub use jpeg_save::*;

#[cfg(test)]
mod jpeg_test;
