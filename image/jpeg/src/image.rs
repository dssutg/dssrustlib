//! This standalone JPEG crate owns pixel/metadata vectors and keeps 16-bit samples in native-endian byte order.

use std::string::String;
use std::vec::Vec;

/// Maximum number of pixels in one image (8192 * 8192).
pub const MAX_DIMENSIONS: u64 = 8192 * 8192;

/// An 8-bit grayscale pixel.
pub type G_Pixel = [u8; 1];
/// An 8-bit grayscale-plus-alpha pixel.
pub type GA_Pixel = [u8; 2];
/// An 8-bit RGB pixel.
pub type RGB_Pixel = [u8; 3];
/// An 8-bit RGBA pixel.
pub type RGBA_Pixel = [u8; 4];
/// A 16-bit grayscale pixel.
pub type G_Pixel_16 = [u16; 1];
/// A 16-bit grayscale-plus-alpha pixel.
pub type GA_Pixel_16 = [u16; 2];
/// A 16-bit RGB pixel.
pub type RGB_Pixel_16 = [u16; 3];
/// A 16-bit RGBA pixel.
pub type RGBA_Pixel_16 = [u16; 4];

///
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Options(pub u32);

impl Options {
    /// No options.
    pub const NONE: Options = Options(0);
    /// Gather dimensions/metadata without decompressing pixels.
    pub const info: Options = Options(1 << 0);
    /// Skip pixel decompression.
    pub const do_not_decompress_image: Options = Options(1 << 1);
    /// Return the format-specific header in metadata.
    pub const return_header: Options = Options(1 << 2);
    /// Return metadata chunks.
    pub const return_metadata: Options = Options(1 << 3);
    /// Add an opaque alpha channel if missing.
    pub const alpha_add_if_missing: Options = Options(1 << 4);
    /// Drop an existing alpha channel.
    pub const alpha_drop_if_present: Options = Options(1 << 5);
    /// Multiply colour channels by alpha.
    pub const alpha_premultiply: Options = Options(1 << 6);
    /// Blend transparent pixels against background.
    pub const blend_background: Options = Options(1 << 7);
    /// Leave grayscale images as one or two channels.
    pub const do_not_expand_grayscale: Options = Options(1 << 8);
    /// Leave paletted images as indices.
    pub const do_not_expand_indexed: Options = Options(1 << 9);
    /// Apply both no-expansion options.
    pub const do_not_expand_channels: Options = Options(1 << 10);
    /// Ignore duplicate ancillary chunks.
    pub const ignore_duplicate_chunks: Options = Options(1 << 11);
    /// Skip ancillary chunks with bad CRC.
    pub const skip_corrupt_ancillary: Options = Options(1 << 12);

    /// Returns true when every bit of `other` is set.
    pub const fn contains(self, other: Options) -> bool {
        return self.0 & other.0 == other.0;
    }

    /// Returns the union of two option sets.
    pub const fn with(self, other: Options) -> Options {
        return Options(self.0 | other.0);
    }

    /// Returns the difference of two option sets.
    pub const fn without(self, other: Options) -> Options {
        return Options(self.0 & !other.0);
    }
}

/// Image format tag.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Which_File_Type {
    /// Unknown format.
    #[default]
    Unknown,
    /// JPEG.
    JPEG,
    /// PNG (shared tag only).
    PNG,
}

/// Byte order of an Exif payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Exif_Byte_Order {
    /// Intel byte order (`II`).
    little_endian,
    /// Motorola byte order (`MM`).
    #[default]
    big_endian,
}

/// Raw Exif payload with byte-order marker.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Exif {
    /// Byte order declared by the TIFF header.
    pub byte_order: Exif_Byte_Order,
    /// Raw Exif bytes.
    pub data: Vec<u8>,
}

/// JFIF density units.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct JFIF_Unit(pub u8);

impl JFIF_Unit {
    /// Unit not specified.
    pub const None: JFIF_Unit = JFIF_Unit(0);
    /// Dots per inch.
    pub const Dots_Per_Inch: JFIF_Unit = JFIF_Unit(1);
    /// Dots per centimetre.
    pub const Dots_Per_Centimeter: JFIF_Unit = JFIF_Unit(2);

    /// Returns the raw unit byte.
    pub fn value(self) -> u8 {
        return self.0;
    }
}

/// JFIF APP0 segment metadata.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JFIF_APP0 {
    /// JFIF version.
    pub version: u16,
    /// Horizontal density.
    pub x_density: u16,
    /// Vertical density.
    pub y_density: u16,
    /// Density unit.
    pub units: JFIF_Unit,
    /// Thumbnail width.
    pub x_thumbnail: u8,
    /// Thumbnail height.
    pub y_thumbnail: u8,
    /// Thumbnail is grayscale.
    pub greyscale_thumbnail: bool,
    /// Thumbnail bytes.
    pub thumbnail: Vec<u8>,
}

/// JFXX extension code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct JFXX_Extension_Code(pub u8);

impl JFXX_Extension_Code {
    /// JPEG-compressed thumbnail.
    pub const Thumbnail_JPEG: JFXX_Extension_Code = JFXX_Extension_Code(0x10);
    /// One-byte palette thumbnail.
    pub const Thumbnail_1_Byte_Palette: JFXX_Extension_Code = JFXX_Extension_Code(0x11);
    /// Three-byte RGB thumbnail.
    pub const Thumbnail_3_Byte_RGB: JFXX_Extension_Code = JFXX_Extension_Code(0x13);

    /// Returns the raw extension code byte.
    pub fn value(self) -> u8 {
        return self.0;
    }
}

/// JFXX APP0 extension metadata.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JFXX_APP0 {
    /// Extension code.
    pub extension_code: JFXX_Extension_Code,
    /// Thumbnail width.
    pub x_thumbnail: u8,
    /// Thumbnail height.
    pub y_thumbnail: u8,
    /// Thumbnail bytes.
    pub thumbnail: Vec<u8>,
}

/// JPEG marker code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct JPEG_Marker(pub u8);

/// Builds a JPEG marker from its code byte.
pub const fn jpeg_marker(value: u8) -> JPEG_Marker {
    return JPEG_Marker(value);
}

impl JPEG_Marker {
    /// Baseline sequential DCT.
    pub const SOF0: JPEG_Marker = JPEG_Marker(0xC0);
    /// Extended sequential DCT.
    pub const SOF1: JPEG_Marker = JPEG_Marker(0xC1);
    /// Progressive DCT.
    pub const SOF2: JPEG_Marker = JPEG_Marker(0xC2);
    /// Lossless sequential.
    pub const SOF3: JPEG_Marker = JPEG_Marker(0xC3);
    /// Differential sequential DCT.
    pub const SOF5: JPEG_Marker = JPEG_Marker(0xC5);
    /// Differential progressive DCT.
    pub const SOF6: JPEG_Marker = JPEG_Marker(0xC6);
    /// Differential lossless.
    pub const SOF7: JPEG_Marker = JPEG_Marker(0xC7);
    /// Extended sequential DCT arithmetic.
    pub const SOF9: JPEG_Marker = JPEG_Marker(0xC9);
    /// Progressive DCT arithmetic.
    pub const SOF10: JPEG_Marker = JPEG_Marker(0xCA);
    /// Lossless arithmetic.
    pub const SOF11: JPEG_Marker = JPEG_Marker(0xCB);
    /// Differential sequential DCT arithmetic.
    pub const SOF13: JPEG_Marker = JPEG_Marker(0xCD);
    /// Differential progressive DCT arithmetic.
    pub const SOF14: JPEG_Marker = JPEG_Marker(0xCE);
    /// Differential lossless arithmetic.
    pub const SOF15: JPEG_Marker = JPEG_Marker(0xCF);
    /// Define Huffman table.
    pub const DHT: JPEG_Marker = JPEG_Marker(0xC4);
    /// Reserved JPG marker.
    pub const JPG: JPEG_Marker = JPEG_Marker(0xC8);
    /// Define arithmetic conditioning.
    pub const DAC: JPEG_Marker = JPEG_Marker(0xCC);
    /// Restart marker 0.
    pub const RST0: JPEG_Marker = JPEG_Marker(0xD0);
    /// Restart marker 1.
    pub const RST1: JPEG_Marker = JPEG_Marker(0xD1);
    /// Restart marker 2.
    pub const RST2: JPEG_Marker = JPEG_Marker(0xD2);
    /// Restart marker 3.
    pub const RST3: JPEG_Marker = JPEG_Marker(0xD3);
    /// Restart marker 4.
    pub const RST4: JPEG_Marker = JPEG_Marker(0xD4);
    /// Restart marker 5.
    pub const RST5: JPEG_Marker = JPEG_Marker(0xD5);
    /// Restart marker 6.
    pub const RST6: JPEG_Marker = JPEG_Marker(0xD6);
    /// Restart marker 7.
    pub const RST7: JPEG_Marker = JPEG_Marker(0xD7);
    /// Start of image.
    pub const SOI: JPEG_Marker = JPEG_Marker(0xD8);
    /// End of image.
    pub const EOI: JPEG_Marker = JPEG_Marker(0xD9);
    /// Start of scan.
    pub const SOS: JPEG_Marker = JPEG_Marker(0xDA);
    /// Define quantization table.
    pub const DQT: JPEG_Marker = JPEG_Marker(0xDB);
    /// Define number of lines.
    pub const DNL: JPEG_Marker = JPEG_Marker(0xDC);
    /// Define restart interval.
    pub const DRI: JPEG_Marker = JPEG_Marker(0xDD);
    /// Define hierarchical progression.
    pub const DHP: JPEG_Marker = JPEG_Marker(0xDE);
    /// Expand reference components.
    pub const EXP: JPEG_Marker = JPEG_Marker(0xDF);
    /// Application segment 0.
    pub const APP0: JPEG_Marker = JPEG_Marker(0xE0);
    /// Application segment 1.
    pub const APP1: JPEG_Marker = JPEG_Marker(0xE1);
    /// Application segment 2.
    pub const APP2: JPEG_Marker = JPEG_Marker(0xE2);
    /// Application segment 3.
    pub const APP3: JPEG_Marker = JPEG_Marker(0xE3);
    /// Application segment 4.
    pub const APP4: JPEG_Marker = JPEG_Marker(0xE4);
    /// Application segment 5.
    pub const APP5: JPEG_Marker = JPEG_Marker(0xE5);
    /// Application segment 6.
    pub const APP6: JPEG_Marker = JPEG_Marker(0xE6);
    /// Application segment 7.
    pub const APP7: JPEG_Marker = JPEG_Marker(0xE7);
    /// Application segment 8.
    pub const APP8: JPEG_Marker = JPEG_Marker(0xE8);
    /// Application segment 9.
    pub const APP9: JPEG_Marker = JPEG_Marker(0xE9);
    /// Application segment 10.
    pub const APP10: JPEG_Marker = JPEG_Marker(0xEA);
    /// Application segment 11.
    pub const APP11: JPEG_Marker = JPEG_Marker(0xEB);
    /// Application segment 12.
    pub const APP12: JPEG_Marker = JPEG_Marker(0xEC);
    /// Application segment 13.
    pub const APP13: JPEG_Marker = JPEG_Marker(0xED);
    /// Application segment 14.
    pub const APP14: JPEG_Marker = JPEG_Marker(0xEE);
    /// Application segment 15.
    pub const APP15: JPEG_Marker = JPEG_Marker(0xEF);
    /// JPG extension 0.
    pub const JPG0: JPEG_Marker = JPEG_Marker(0xF0);
    /// JPG extension 1.
    pub const JPG1: JPEG_Marker = JPEG_Marker(0xF1);
    /// JPG extension 2.
    pub const JPG2: JPEG_Marker = JPEG_Marker(0xF2);
    /// JPG extension 3.
    pub const JPG3: JPEG_Marker = JPEG_Marker(0xF3);
    /// JPG extension 4.
    pub const JPG4: JPEG_Marker = JPEG_Marker(0xF4);
    /// JPG extension 5.
    pub const JPG5: JPEG_Marker = JPEG_Marker(0xF5);
    /// JPG extension 6.
    pub const JPG6: JPEG_Marker = JPEG_Marker(0xF6);
    /// JPG extension 7.
    pub const JPG7: JPEG_Marker = JPEG_Marker(0xF7);
    /// JPG extension 8.
    pub const JPG8: JPEG_Marker = JPEG_Marker(0xF8);
    /// JPG extension 9.
    pub const JPG9: JPEG_Marker = JPEG_Marker(0xF9);
    /// JPG extension 10.
    pub const JPG10: JPEG_Marker = JPEG_Marker(0xFA);
    /// JPG extension 11.
    pub const JPG11: JPEG_Marker = JPEG_Marker(0xFB);
    /// JPG extension 12.
    pub const JPG12: JPEG_Marker = JPEG_Marker(0xFC);
    /// JPG extension 13.
    pub const JPG13: JPEG_Marker = JPEG_Marker(0xFD);
    /// Comment.
    pub const COM: JPEG_Marker = JPEG_Marker(0xFE);
    /// Temporary marker.
    pub const TEM: JPEG_Marker = JPEG_Marker(0x01);

    /// Returns the raw marker byte.
    pub fn value(self) -> u8 {
        return self.0;
    }
}

/// JPEG colour space.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct JPEG_Color_Space(pub u8);

impl JPEG_Color_Space {
    /// Grayscale.
    pub const Gray: JPEG_Color_Space = JPEG_Color_Space(0);
    /// Two-component grayscale plus alpha.
    pub const Gray_Alpha: JPEG_Color_Space = JPEG_Color_Space(1);
    /// YCbCr.
    pub const YCbCr: JPEG_Color_Space = JPEG_Color_Space(2);
    /// RGB.
    pub const RGB: JPEG_Color_Space = JPEG_Color_Space(3);
    /// CMYK.
    pub const CMYK: JPEG_Color_Space = JPEG_Color_Space(4);
    /// YCCK.
    pub const YCCK: JPEG_Color_Space = JPEG_Color_Space(5);

    /// Returns the raw colour-space byte.
    pub fn value(self) -> u8 {
        return self.0;
    }
}

/// JPEG chroma subsampling.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct JPEG_Subsampling(pub u8);

impl JPEG_Subsampling {
    /// 4:4:4.
    pub const S444: JPEG_Subsampling = JPEG_Subsampling(0);
    /// 4:2:2.
    pub const S422: JPEG_Subsampling = JPEG_Subsampling(1);
    /// 4:2:0.
    pub const S420: JPEG_Subsampling = JPEG_Subsampling(2);

    /// Returns the raw subsampling byte.
    pub fn value(self) -> u8 {
        return self.0;
    }
}

/// JPEG encoding profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct JPEG_Profile(pub u8);

impl JPEG_Profile {
    /// Baseline sequential.
    pub const Baseline: JPEG_Profile = JPEG_Profile(0);
    /// Extended sequential.
    pub const Extended: JPEG_Profile = JPEG_Profile(1);
    /// Progressive.
    pub const Progressive: JPEG_Profile = JPEG_Profile(2);
    /// Lossless.
    pub const Lossless: JPEG_Profile = JPEG_Profile(3);

    /// Returns the raw profile byte.
    pub fn value(self) -> u8 {
        return self.0;
    }
}

/// JPEG entropy coding choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct JPEG_Entropy_Coding(pub u8);

impl JPEG_Entropy_Coding {
    /// Standard Huffman tables.
    pub const Huffman: JPEG_Entropy_Coding = JPEG_Entropy_Coding(0);
    /// Optimized Huffman tables.
    pub const Huffman_Optimized: JPEG_Entropy_Coding = JPEG_Entropy_Coding(1);
    /// Arithmetic coding.
    pub const Arithmetic: JPEG_Entropy_Coding = JPEG_Entropy_Coding(2);

    /// Returns the raw entropy-coding byte.
    pub fn value(self) -> u8 {
        return self.0;
    }
}

/// JPEG lossless predictor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct JPEG_Lossless_Predictor(pub u8);

impl JPEG_Lossless_Predictor {
    /// Predictor 1 (left).
    pub const Left: JPEG_Lossless_Predictor = JPEG_Lossless_Predictor(0);
    /// Predictor 2 (above).
    pub const Above: JPEG_Lossless_Predictor = JPEG_Lossless_Predictor(1);
    /// Predictor 3 (above-left).
    pub const Above_Left: JPEG_Lossless_Predictor = JPEG_Lossless_Predictor(2);
    /// Predictor 4 (planar).
    pub const Planar: JPEG_Lossless_Predictor = JPEG_Lossless_Predictor(3);
    /// Predictor 5.
    pub const Left_Planar: JPEG_Lossless_Predictor = JPEG_Lossless_Predictor(4);
    /// Predictor 6.
    pub const Above_Planar: JPEG_Lossless_Predictor = JPEG_Lossless_Predictor(5);
    /// Predictor 7 (average).
    pub const Average: JPEG_Lossless_Predictor = JPEG_Lossless_Predictor(6);
    /// Choose the best predictor per image.
    pub const Best: JPEG_Lossless_Predictor = JPEG_Lossless_Predictor(7);

    /// Returns the raw predictor byte.
    pub fn value(self) -> u8 {
        return self.0;
    }
}

/// A JPEG segment marker and owned payload.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JPEG_Segment {
    /// Segment marker.
    pub marker: JPEG_Marker,
    /// Segment payload bytes (length field excluded).
    pub payload: Vec<u8>,
}

/// Options passed to the JPEG encoder.
#[derive(Clone, Copy, Debug)]
pub struct JPEG_Save_Options<'a> {
    /// Entropy coding choice.
    pub entropy_coding: JPEG_Entropy_Coding,
    /// Lossless predictor.
    pub lossless_predictor: JPEG_Lossless_Predictor,
    /// Restart interval in rows, or zero for none.
    pub restart_interval_rows: u16,
    /// Optional colour space override.
    pub color_space: Option<JPEG_Color_Space>,
    /// Extra APP/COM segments to emit after metadata.
    pub extra_segments: &'a [JPEG_Segment],
}

impl<'a> Default for JPEG_Save_Options<'a> {
    fn default() -> JPEG_Save_Options<'a> {
        return JPEG_Save_Options {
            entropy_coding: JPEG_Entropy_Coding::Huffman,
            lossless_predictor: JPEG_Lossless_Predictor::Left,
            restart_interval_rows: 0,
            color_space: None,
            extra_segments: &[],
        };
    }
}

/// JPEG metadata parsed with `return_metadata`.
#[derive(Clone, Debug, Default)]
pub struct JPEG_Info {
    /// JFIF APP0 metadata, if present.
    pub jfif_app0: Option<JFIF_APP0>,
    /// JFXX APP0 metadata, if present.
    pub jfxx_app0: Option<JFXX_APP0>,
    /// COM comment strings.
    pub comments: Vec<String>,
    /// APP1 Exif payloads.
    pub exif: Vec<Exif>,
    /// Frame marker.
    pub frame_type: JPEG_Marker,
    /// Resolved colour space.
    pub color_space: JPEG_Color_Space,
}

/// Magic bytes identifying JFIF.
pub const JFIF_MAGIC: [u8; 4] = [0x4A, 0x46, 0x49, 0x46];
/// Magic bytes identifying JFXX.
pub const JFXX_MAGIC: [u8; 4] = [0x4A, 0x46, 0x58, 0x58];
/// Magic bytes identifying Exif.
pub const EXIF_MAGIC: [u8; 4] = [0x45, 0x78, 0x69, 0x66];

/// A decoded image with owned pixel bytes.
#[derive(Clone, Debug, Default)]
pub struct Image {
    /// Width in pixels.
    pub width: i32,
    /// Height in pixels.
    pub height: i32,
    /// Number of interleaved channels.
    pub channels: i32,
    /// Bits per channel.
    pub depth: i32,
    /// Native-endian interleaved pixel bytes.
    pub pixels: Vec<u8>,
    /// Optional canonical background colour.
    pub background: Option<RGB_Pixel_16>,
    /// Optional JPEG metadata.
    pub metadata: Option<JPEG_Info>,
    /// Source format tag.
    pub which: Which_File_Type,
}

/// Computes the byte size of an image buffer.
pub fn compute_buffer_size(
    width: i32,
    height: i32,
    channels: i32,
    depth: i32,
    extra_row_bytes: i32,
) -> i64 {
    let row_bits = (channels as i64) * (width as i64) * (depth as i64);
    let row_bytes = ((row_bits + 7) >> 3) + extra_row_bytes as i64;
    return row_bytes * (height as i64);
}

/// Reports whether the dimensions exceed `MAX_DIMENSIONS`.
pub fn dimensions_too_large(width: i32, height: i32) -> bool {
    if width < 0 || height < 0 {
        return true;
    }
    let w = width as u64;
    let h = height as u64;
    return w > MAX_DIMENSIONS || h > MAX_DIMENSIONS || w * h > MAX_DIMENSIONS;
}

/// Normalises load options.
pub fn normalize_options(options: Options) -> Result<Options, crate::Error> {
    if options.contains(Options::alpha_add_if_missing)
        && options.contains(Options::alpha_drop_if_present)
    {
        return Err(crate::Error::Incompatible_Options);
    }
    let mut normalized = options;
    if normalized.contains(Options::info) {
        normalized = normalized
            .with(Options::return_metadata)
            .with(Options::do_not_decompress_image)
            .without(Options::info);
    }
    if normalized.contains(Options::return_header) && normalized.contains(Options::return_metadata)
    {
        normalized = normalized.without(Options::return_header);
    }
    if normalized.contains(Options::do_not_expand_channels) {
        normalized = normalized
            .with(Options::do_not_expand_grayscale)
            .with(Options::do_not_expand_indexed);
    }
    return Ok(normalized);
}

/// Blends one channel of `fg` over `bg` using `alpha`.
pub fn blend_single_u8(fg: u8, alpha: u8, bg: u8) -> u8 {
    let t: u32 = (fg as u32) * (alpha as u32) + (bg as u32) * (255u32 - alpha as u32) + 128u32;
    return ((t + (t >> 8)) >> 8) as u8;
}

/// Blends one 16-bit channel of `fg` over `bg` using `alpha`.
pub fn blend_single_u16(fg: u16, alpha: u16, bg: u16) -> u16 {
    let t: u64 = (fg as u64) * (alpha as u64) + (bg as u64) * (65535u64 - alpha as u64) + 32768u64;
    return ((t + (t >> 16)) >> 16) as u16;
}

/// Reads a native-endian 16-bit sample from a pixel buffer.
pub fn read_u16_sample(pixels: &[u8], index: usize) -> u16 {
    let off = index * 2;
    let bytes = [pixels[off], pixels[off + 1]];
    return u16::from_ne_bytes(bytes);
}

/// Writes a native-endian 16-bit sample into a pixel buffer.
pub fn write_u16_sample(pixels: &mut [u8], index: usize, value: u16) {
    let off = index * 2;
    let bytes = value.to_ne_bytes();
    pixels[off] = bytes[0];
    pixels[off + 1] = bytes[1];
    return;
}
