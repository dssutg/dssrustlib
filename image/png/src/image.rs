//! The standalone PNG crate keeps the types private to itself and stores pixels in an owned `Vec<u8>`.

use std::vec::Vec;

/// Maximum number of pixels in one image (8192 * 8192 = 64 megapixels).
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
pub enum Which_File_Type {
    /// Format not recognised.
    #[default]
    Unknown,
    /// JPEG.
    JPEG,
    /// Portable Network Graphics.
    PNG,
}

/// A decoded image with owned pixel bytes.
#[derive(Clone, Debug, Default)]
pub struct Image {
    /// Width in pixels.
    pub width: i32,
    /// Height in pixels.
    pub height: i32,
    /// Number of interleaved channels.
    pub channels: i32,
    /// Bits per channel (8 or 16 for decoded PNG output).
    pub depth: i32,
    /// Native-endian interleaved pixel data.
    pub pixels: Vec<u8>,
    /// Optional 16-bit canonical background colour.
    pub background: Option<RGB_Pixel_16>,
    /// Optional PNG metadata, populated when metadata was requested.
    pub metadata: Option<PNG_Info>,
    /// Format the image came from.
    pub which: Which_File_Type,
}

/// Byte order of an Exif payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exif_Byte_Order {
    /// Intel byte order (`II`).
    little_endian,
    /// Motorola byte order (`MM`).
    big_endian,
}

/// An `eXIf` chunk payload and its byte order marker.
#[derive(Clone, Debug, Default)]
pub struct Exif {
    /// Byte order declared by the TIFF header.
    pub byte_order: Exif_Byte_Order,
    /// Raw Exif bytes.
    pub data: Vec<u8>,
}

impl Default for Exif_Byte_Order {
    fn default() -> Exif_Byte_Order {
        return Exif_Byte_Order::big_endian;
    }
}

///
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum General_Image_Error {
    /// No error.
    None = 0,
    /// An option is not supported for this operation.
    Unsupported_Option,
    /// A file could not be read.
    Unable_To_Read_File,
    /// A file could not be written.
    Unable_To_Write_File,
    /// The format is not supported.
    Unsupported_Format,
    /// A file signature did not match.
    Invalid_Signature,
    /// The caller supplied an invalid image.
    Invalid_Input_Image,
    /// The dimensions exceed the configured pixel limit.
    Image_Dimensions_Too_Large,
    /// Width or height is zero, negative, or out of range.
    Invalid_Image_Dimensions,
    /// The channel count is outside 1..=4.
    Invalid_Number_Of_Channels,
    /// The input does not adhere to its format specification.
    Image_Does_Not_Adhere_to_Spec,
    /// The image depth is unsupported.
    Invalid_Image_Depth,
    /// The bit depth is unsupported.
    Invalid_Bit_Depth,
    /// The colour space is unsupported.
    Invalid_Color_Space,
    /// The data is corrupt or has more bytes than expected.
    Corrupt,
    /// The output buffer has the wrong size.
    Invalid_Output,
    /// Allocation or resize failed.
    Unable_To_Allocate_Or_Resize,
}

/// PNG-specific error codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PNG_Error {
    /// No error.
    None = 0,
    /// `IHDR` was not the first chunk.
    IHDR_Not_First_Chunk,
    /// `IHDR` is incomplete or invalid.
    IHDR_Corrupt,
    /// No `IDAT` chunk was present.
    IDAT_Missing,
    /// `IDAT` chunks were not contiguous.
    IDAT_Must_Be_Contiguous,
    /// The decompressed `IDAT` data is corrupt.
    IDAT_Corrupt,
    /// The `IDAT` payload exceeds the configured limit.
    IDAT_Size_Too_Large,
    /// `PLTE` appeared somewhere it is not allowed.
    PLTE_Encountered_Unexpectedly,
    /// `PLTE` has an invalid length or entry count.
    PLTE_Invalid_Length,
    /// A paletted image has no `PLTE` chunk.
    PLTE_Missing,
    /// `tRNS` appeared on an image that already has alpha.
    TRNS_Encountered_Unexpectedly,
    /// `tRNS` has an invalid length.
    TNRS_Invalid_Length,
    /// `bKGD` has an invalid length.
    BKGD_Invalid_Length,
    /// The colour type is not one of the PNG values.
    Unknown_Color_Type,
    /// The colour type and bit depth combination is invalid.
    Invalid_Color_Bit_Depth_Combo,
    /// The filter method is not zero.
    Unknown_Filter_Method,
    /// The interlace method is not zero or one.
    Unknown_Interlace_Method,
    /// A requested channel is not present in the image.
    Requested_Channel_Not_Present,
    /// A post-processing step failed.
    Post_Processing_Error,
    /// A chunk length is invalid for its type or the configured limit.
    Invalid_Chunk_Length,
    /// A critical chunk with an unknown type was encountered.
    Unknown_Critical_Chunk,
    /// A non-repeatable chunk appeared twice.
    Duplicate_Chunk,
    /// A chunk appeared outside its permitted position.
    Chunk_Out_Of_Order,
    /// The chunk payload is malformed.
    Invalid_Chunk_Data,
    /// A palette index is outside the palette.
    Invalid_Palette_Index,
    /// Bytes followed the `IEND` chunk.
    Data_After_IEND,
}

/// PNG interlacing method.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct PNG_Interlace_Method(pub u8);

impl PNG_Interlace_Method {
    /// No interlacing.
    pub const None: PNG_Interlace_Method = PNG_Interlace_Method(0);
    /// Adam7 seven-pass interlacing.
    pub const Adam7: PNG_Interlace_Method = PNG_Interlace_Method(1);

    /// Returns the raw interlace byte.
    pub fn value(self) -> u8 {
        return self.0;
    }
}

/// PNG colour type bitset (the standard 0/2/3/4/6 byte encoding).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct PNG_Color_Type(pub u8);

impl PNG_Color_Type {
    /// No bits set (grayscale, color type 0).
    pub const EMPTY: PNG_Color_Type = PNG_Color_Type(0);
    /// Palette bit.
    pub const Paletted: PNG_Color_Type = PNG_Color_Type(1);
    /// Colour bit.
    pub const Color: PNG_Color_Type = PNG_Color_Type(2);
    /// Alpha bit.
    pub const Alpha: PNG_Color_Type = PNG_Color_Type(4);

    /// Returns true when all bits of `flag` are present.
    pub fn contains(self, flag: PNG_Color_Type) -> bool {
        return self.0 & flag.0 == flag.0;
    }

    /// Returns the union of two colour-type bitsets.
    pub fn union(self, flag: PNG_Color_Type) -> PNG_Color_Type {
        return PNG_Color_Type(self.0 | flag.0);
    }

    /// Returns the raw colour-type byte.
    pub fn value(self) -> u8 {
        return self.0;
    }
}

/// PNG chunk type as a four-byte ASCII code in file order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct PNG_Chunk_Type(pub u32);

/// Builds a chunk type value from four ASCII bytes.
pub const fn chunk_type(a: u8, b: u8, c: u8, d: u8) -> PNG_Chunk_Type {
    return PNG_Chunk_Type(
        ((a as u32) << 24) | ((b as u32) << 16) | ((c as u32) << 8) | (d as u32),
    );
}

impl PNG_Chunk_Type {
    /// Image header chunk.
    pub const IHDR: PNG_Chunk_Type = chunk_type(b'I', b'H', b'D', b'R');
    /// Palette chunk.
    pub const PLTE: PNG_Chunk_Type = chunk_type(b'P', b'L', b'T', b'E');
    /// Background colour chunk.
    pub const bKGD: PNG_Chunk_Type = chunk_type(b'b', b'K', b'G', b'D');
    /// Transparency chunk.
    pub const tRNS: PNG_Chunk_Type = chunk_type(b't', b'R', b'N', b'S');
    /// Image data chunk.
    pub const IDAT: PNG_Chunk_Type = chunk_type(b'I', b'D', b'A', b'T');
    /// International textual data chunk.
    pub const iTXt: PNG_Chunk_Type = chunk_type(b'i', b'T', b'X', b't');
    /// Textual data chunk.
    pub const tEXt: PNG_Chunk_Type = chunk_type(b't', b'E', b'X', b't');
    /// Compressed textual data chunk.
    pub const zTXt: PNG_Chunk_Type = chunk_type(b'z', b'T', b'X', b't');
    /// Embedded ICC profile chunk.
    pub const iCCP: PNG_Chunk_Type = chunk_type(b'i', b'C', b'C', b'P');
    /// Physical pixel dimensions chunk.
    pub const pHYs: PNG_Chunk_Type = chunk_type(b'p', b'H', b'Y', b's');
    /// Image gamma chunk.
    pub const gAMA: PNG_Chunk_Type = chunk_type(b'g', b'A', b'M', b'A');
    /// Modification time chunk.
    pub const tIME: PNG_Chunk_Type = chunk_type(b't', b'I', b'M', b'E');
    /// Suggested palette chunk.
    pub const sPLT: PNG_Chunk_Type = chunk_type(b's', b'P', b'L', b'T');
    /// Standard RGB colour space chunk.
    pub const sRGB: PNG_Chunk_Type = chunk_type(b's', b'R', b'G', b'B');
    /// Palette histogram chunk.
    pub const hIST: PNG_Chunk_Type = chunk_type(b'h', b'I', b'S', b'T');
    /// Primary chromaticities chunk.
    pub const cHRM: PNG_Chunk_Type = chunk_type(b'c', b'H', b'R', b'M');
    /// Significant bits chunk.
    pub const sBIT: PNG_Chunk_Type = chunk_type(b's', b'B', b'I', b'T');
    /// Coding-independent code points chunk.
    pub const cICP: PNG_Chunk_Type = chunk_type(b'c', b'I', b'C', b'P');
    /// Mastering display colour volume chunk.
    pub const mDCV: PNG_Chunk_Type = chunk_type(b'm', b'D', b'C', b'V');
    /// Content light level information chunk.
    pub const cLLI: PNG_Chunk_Type = chunk_type(b'c', b'L', b'L', b'I');
    /// APNG animation control chunk.
    pub const acTL: PNG_Chunk_Type = chunk_type(b'a', b'c', b'T', b'L');
    /// APNG frame control chunk.
    pub const fcTL: PNG_Chunk_Type = chunk_type(b'f', b'c', b'T', b'L');
    /// APNG frame data chunk.
    pub const fdAT: PNG_Chunk_Type = chunk_type(b'f', b'd', b'A', b'T');
    /// Digital signature chunk.
    pub const dSIG: PNG_Chunk_Type = chunk_type(b'd', b'S', b'I', b'G');
    /// Exif metadata chunk.
    pub const eXIf: PNG_Chunk_Type = chunk_type(b'e', b'X', b'I', b'f');
    /// Image end chunk.
    pub const IEND: PNG_Chunk_Type = chunk_type(b'I', b'E', b'N', b'D');
    /// Apple iDOT chunk.
    pub const iDOT: PNG_Chunk_Type = chunk_type(b'i', b'D', b'O', b'T');
    /// Apple CgBI non-standard chunk.
    pub const CgBI: PNG_Chunk_Type = chunk_type(b'C', b'g', b'B', b'I');

    /// Returns the four type bytes in file order.
    pub fn bytes(self) -> [u8; 4] {
        return [
            ((self.0 >> 24) & 0xff) as u8,
            ((self.0 >> 16) & 0xff) as u8,
            ((self.0 >> 8) & 0xff) as u8,
            (self.0 & 0xff) as u8,
        ];
    }

    /// Builds a chunk type from its four file-order bytes.
    pub fn from_bytes(bytes: [u8; 4]) -> PNG_Chunk_Type {
        return chunk_type(bytes[0], bytes[1], bytes[2], bytes[3]);
    }

    /// Returns the four-character chunk name.
    pub fn name(self) -> String {
        let b = self.bytes();
        let mut out = String::with_capacity(4);
        out.push(b[0] as char);
        out.push(b[1] as char);
        out.push(b[2] as char);
        out.push(b[3] as char);
        return out;
    }
}

/// A PNG chunk header.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PNG_Chunk_Header {
    /// Payload length in bytes.
    pub length: u32,
    /// Four-byte chunk type.
    pub r#type: PNG_Chunk_Type,
}

/// A PNG chunk with owned payload bytes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PNG_Chunk {
    /// Chunk length and type.
    pub header: PNG_Chunk_Header,
    /// Chunk payload.
    pub data: Vec<u8>,
    /// Stored CRC-32.
    pub crc: u32,
}

///
pub type Chunk = PNG_Chunk;

/// The PNG image header (`IHDR`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PNG_IHDR {
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// Bits per sample.
    pub bit_depth: u8,
    /// Colour type bitset.
    pub color_type: PNG_Color_Type,
    /// Compression method (must be zero).
    pub compression_method: u8,
    /// Filter method (must be zero).
    pub filter_method: u8,
    /// Interlace method.
    pub interlace_method: PNG_Interlace_Method,
}

/// Size of the `IHDR` payload in bytes.
pub const PNG_IHDR_SIZE: usize = 13;

/// Parsed PNG metadata.
#[derive(Clone, Debug, Default)]
pub struct PNG_Info {
    /// Parsed `IHDR`.
    pub header: PNG_IHDR,
    /// Ancillary chunks retained in file order.
    pub chunks: Vec<PNG_Chunk>,
    /// Number of chunks before the first `IDAT`.
    pub pre_idat_chunk_count: usize,
    /// Total `IDAT` payload size.
    pub idat_size: u64,
    /// Number of `IDAT` chunks.
    pub idat_chunk_count: usize,
}

/// Image loading and post-processing options.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Options(pub u32);

impl Options {
    /// No options.
    pub const NONE: Options = Options(0);
    /// Gather dimensions/metadata without decompressing pixels.
    pub const info: Options = Options(1 << 0);
    /// Skip decompression and filtering.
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
    /// Blend transparent pixels against `bKGD`.
    pub const blend_background: Options = Options(1 << 7);
    /// Leave grayscale images as one or two channels.
    pub const do_not_expand_grayscale: Options = Options(1 << 8);
    /// Leave paletted images as indices.
    pub const do_not_expand_indexed: Options = Options(1 << 9);
    /// Apply both no-expansion options.
    pub const do_not_expand_channels: Options = Options(1 << 10);
    /// Ignore duplicate ancillary chunks the way libpng does.
    pub const ignore_duplicate_chunks: Options = Options(1 << 11);
    /// Skip ancillary chunks whose CRC fails.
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

/// Alpha key used when adding alpha to a keyed image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alpha_Key {
    /// No key.
    None,
    /// 8-bit grayscale key with transparent alpha value.
    GA8(GA_Pixel),
    /// 8-bit RGB key with transparent alpha value.
    RGBA8(RGBA_Pixel),
    /// 16-bit grayscale key with transparent alpha value.
    GA16(GA_Pixel_16),
    /// 16-bit RGB key with transparent alpha value.
    RGBA16(RGBA_Pixel_16),
}

impl Default for Alpha_Key {
    fn default() -> Alpha_Key {
        return Alpha_Key::None;
    }
}

/// Computes the byte size of an image buffer, optionally with extra bytes per row.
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

/// Reports whether the pixel count or dimension exceeds `MAX_DIMENSIONS`.
pub fn dimensions_too_large(width: i32, height: i32) -> bool {
    if width < 0 || height < 0 {
        return true;
    }
    let w = width as u64;
    let h = height as u64;
    return w > MAX_DIMENSIONS || h > MAX_DIMENSIONS || w * h > MAX_DIMENSIONS;
}

/// Normalises option combinations.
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

/// Returns true when the image has 1 or 2 channels and a valid 8/16-bit buffer.
pub fn is_valid_grayscale_image(img: &Image) -> bool {
    if img.channels != 1 && img.channels != 2 {
        return false;
    }
    if img.depth != 8 && img.depth != 16 {
        return false;
    }
    if img.width <= 0 || img.height <= 0 || dimensions_too_large(img.width, img.height) {
        return false;
    }
    let expected = compute_buffer_size(img.width, img.height, img.channels, img.depth, 0);
    if expected <= 0 || expected as usize != img.pixels.len() {
        return false;
    }
    return true;
}

/// Returns true when the image has 3 or 4 channels and a valid 8/16-bit buffer.
pub fn is_valid_color_image(img: &Image) -> bool {
    if img.channels != 3 && img.channels != 4 {
        return false;
    }
    if img.depth != 8 && img.depth != 16 {
        return false;
    }
    if img.width <= 0 || img.height <= 0 || dimensions_too_large(img.width, img.height) {
        return false;
    }
    let expected = compute_buffer_size(img.width, img.height, img.channels, img.depth, 0);
    if expected <= 0 || expected as usize != img.pixels.len() {
        return false;
    }
    return true;
}

/// Returns true when the image is either a valid grayscale or colour image.
pub fn is_valid_image(img: &Image) -> bool {
    return is_valid_color_image(img) || is_valid_grayscale_image(img);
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

/// Blends an 8-bit colour pixel over an 8-bit background using `alpha`.
pub fn blend_pixel_u8(fg: [u8; 3], alpha: u8, bg: [u8; 3]) -> [u8; 3] {
    return [
        blend_single_u8(fg[0], alpha, bg[0]),
        blend_single_u8(fg[1], alpha, bg[1]),
        blend_single_u8(fg[2], alpha, bg[2]),
    ];
}

/// Adds an alpha channel to an image if it has none.
pub fn alpha_add_if_missing(img: &mut Image, alpha_key: Alpha_Key) -> bool {
    if !is_valid_image(img) {
        return false;
    }
    if img.channels == 2 || img.channels == 4 {
        return true;
    }
    let new_channels = img.channels + 1;
    let bytes_wanted = compute_buffer_size(img.width, img.height, new_channels, img.depth, 0);
    if bytes_wanted < 0 {
        return false;
    }
    let old = img.pixels.clone();
    let mut out = vec![0u8; bytes_wanted as usize];
    let pixels = (img.width as usize) * (img.height as usize);
    if img.depth == 8 {
        if new_channels == 2 {
            let mut i = 0usize;
            while i < pixels {
                let v = old[i];
                let alpha: u8;
                match alpha_key {
                    Alpha_Key::GA8(key) => {
                        if v == key[0] {
                            out[i * 2] = 0;
                            out[i * 2 + 1] = key[1];
                            i += 1;
                            continue;
                        }
                        alpha = 255;
                    }
                    Alpha_Key::None => alpha = 255,
                    _ => alpha = 255,
                }
                out[i * 2] = v;
                out[i * 2 + 1] = alpha;
                i += 1;
            }
        } else {
            let mut i = 0usize;
            while i < pixels {
                let r = old[i * 3];
                let g = old[i * 3 + 1];
                let b = old[i * 3 + 2];
                let a: u8;
                match alpha_key {
                    Alpha_Key::RGBA8(key) => {
                        if r == key[0] && g == key[1] && b == key[2] {
                            out[i * 4] = 0;
                            out[i * 4 + 1] = 0;
                            out[i * 4 + 2] = 0;
                            out[i * 4 + 3] = key[3];
                            i += 1;
                            continue;
                        }
                        a = 255;
                    }
                    Alpha_Key::None => a = 255,
                    _ => a = 255,
                }
                out[i * 4] = r;
                out[i * 4 + 1] = g;
                out[i * 4 + 2] = b;
                out[i * 4 + 3] = a;
                i += 1;
            }
        }
    } else if img.depth == 16 {
        if new_channels == 2 {
            let mut i = 0usize;
            while i < pixels {
                let v = read_u16_sample(&old, i);
                let a: u16;
                match alpha_key {
                    Alpha_Key::GA16(key) => {
                        if v == key[0] {
                            write_u16_sample(&mut out, i * 2, 0);
                            write_u16_sample(&mut out, i * 2 + 1, key[1]);
                            i += 1;
                            continue;
                        }
                        a = 65535;
                    }
                    Alpha_Key::None => a = 65535,
                    _ => a = 65535,
                }
                write_u16_sample(&mut out, i * 2, v);
                write_u16_sample(&mut out, i * 2 + 1, a);
                i += 1;
            }
        } else {
            let mut i = 0usize;
            while i < pixels {
                let r = read_u16_sample(&old, i * 3);
                let g = read_u16_sample(&old, i * 3 + 1);
                let b = read_u16_sample(&old, i * 3 + 2);
                let a: u16;
                match alpha_key {
                    Alpha_Key::RGBA16(key) => {
                        if r == key[0] && g == key[1] && b == key[2] {
                            write_u16_sample(&mut out, i * 4, 0);
                            write_u16_sample(&mut out, i * 4 + 1, 0);
                            write_u16_sample(&mut out, i * 4 + 2, 0);
                            write_u16_sample(&mut out, i * 4 + 3, key[3]);
                            i += 1;
                            continue;
                        }
                        a = 65535;
                    }
                    Alpha_Key::None => a = 65535,
                    _ => a = 65535,
                }
                write_u16_sample(&mut out, i * 4, r);
                write_u16_sample(&mut out, i * 4 + 1, g);
                write_u16_sample(&mut out, i * 4 + 2, b);
                write_u16_sample(&mut out, i * 4 + 3, a);
                i += 1;
            }
        }
    } else {
        return false;
    }
    img.pixels = out;
    img.channels = new_channels;
    return true;
}

/// Drops the alpha channel if present, optionally premultiplying or blending.
pub fn alpha_drop_if_present(img: &mut Image, options: Options, alpha_key: Alpha_Key) -> bool {
    if !is_valid_image(img) {
        return false;
    }
    let mut will_it_blend = false;
    let bg16: [u16; 3];
    match img.background {
        Some(bg) => {
            bg16 = bg;
            will_it_blend = options.contains(Options::blend_background);
        }
        None => bg16 = [0, 0, 0],
    }
    let keyed: bool;
    match alpha_key {
        Alpha_Key::GA8(_) => keyed = img.channels == 1 && img.depth == 8,
        Alpha_Key::RGBA8(_) => keyed = img.channels == 3 && img.depth == 8,
        Alpha_Key::GA16(_) => keyed = img.channels == 1 && img.depth == 16,
        Alpha_Key::RGBA16(_) => keyed = img.channels == 3 && img.depth == 16,
        Alpha_Key::None => keyed = false,
    }
    if img.channels == 1 || img.channels == 3 {
        if !(will_it_blend && keyed) {
            return true;
        }
    }
    let channels: i32 = if img.channels < 3 { 1 } else { 3 };
    let bytes_wanted = compute_buffer_size(img.width, img.height, channels, img.depth, 0);
    if bytes_wanted < 0 {
        return false;
    }
    let pixels = (img.width as usize) * (img.height as usize);
    let premultiply = options.contains(Options::alpha_premultiply);
    let old = img.pixels.clone();
    let mut out = vec![0u8; bytes_wanted as usize];
    if img.depth == 8 {
        let bg8 = [
            (bg16[0] >> 8) as u8,
            (bg16[1] >> 8) as u8,
            (bg16[2] >> 8) as u8,
        ];
        if img.channels == 1 {
            let key = match alpha_key {
                Alpha_Key::GA8(v) => v[0],
                _ => 0,
            };
            let mut i = 0usize;
            while i < pixels {
                out[i] = if old[i] == key { bg8[0] } else { old[i] };
                i += 1;
            }
        } else if img.channels == 2 {
            let mut i = 0usize;
            while i < pixels {
                let r = old[i * 2];
                let a = old[i * 2 + 1];
                if will_it_blend {
                    out[i] = blend_single_u8(r, a, bg8[0]);
                } else if premultiply {
                    out[i] = blend_single_u8(r, a, 0);
                } else {
                    out[i] = r;
                }
                i += 1;
            }
        } else if img.channels == 3 {
            let key = match alpha_key {
                Alpha_Key::RGBA8(v) => [v[0], v[1], v[2]],
                _ => [0, 0, 0],
            };
            let mut i = 0usize;
            while i < pixels {
                let r = old[i * 3];
                let g = old[i * 3 + 1];
                let b = old[i * 3 + 2];
                if r == key[0] && g == key[1] && b == key[2] {
                    out[i * 3] = bg8[0];
                    out[i * 3 + 1] = bg8[1];
                    out[i * 3 + 2] = bg8[2];
                } else {
                    out[i * 3] = r;
                    out[i * 3 + 1] = g;
                    out[i * 3 + 2] = b;
                }
                i += 1;
            }
        } else {
            let mut i = 0usize;
            while i < pixels {
                let r = old[i * 4];
                let g = old[i * 4 + 1];
                let b = old[i * 4 + 2];
                let a = old[i * 4 + 3];
                if will_it_blend {
                    out[i * 3] = blend_single_u8(r, a, bg8[0]);
                    out[i * 3 + 1] = blend_single_u8(g, a, bg8[1]);
                    out[i * 3 + 2] = blend_single_u8(b, a, bg8[2]);
                } else if premultiply {
                    out[i * 3] = blend_single_u8(r, a, 0);
                    out[i * 3 + 1] = blend_single_u8(g, a, 0);
                    out[i * 3 + 2] = blend_single_u8(b, a, 0);
                } else {
                    out[i * 3] = r;
                    out[i * 3 + 1] = g;
                    out[i * 3 + 2] = b;
                }
                i += 1;
            }
        }
    } else if img.depth == 16 {
        if img.channels == 1 {
            let key = match alpha_key {
                Alpha_Key::GA16(v) => v[0],
                _ => 0,
            };
            let mut i = 0usize;
            while i < pixels {
                let v = read_u16_sample(&old, i);
                write_u16_sample(&mut out, i, if v == key { bg16[0] } else { v });
                i += 1;
            }
        } else if img.channels == 2 {
            let mut i = 0usize;
            while i < pixels {
                let g = read_u16_sample(&old, i * 2);
                let a = read_u16_sample(&old, i * 2 + 1);
                let value: u16;
                if will_it_blend {
                    value = blend_single_u16(g, a, bg16[0]);
                } else if premultiply {
                    value = blend_single_u16(g, a, 0);
                } else {
                    value = g;
                }
                write_u16_sample(&mut out, i, value);
                i += 1;
            }
        } else if img.channels == 3 {
            let key = match alpha_key {
                Alpha_Key::RGBA16(v) => [v[0], v[1], v[2]],
                _ => [0, 0, 0],
            };
            let mut i = 0usize;
            while i < pixels {
                let r = read_u16_sample(&old, i * 3);
                let g = read_u16_sample(&old, i * 3 + 1);
                let b = read_u16_sample(&old, i * 3 + 2);
                if r == key[0] && g == key[1] && b == key[2] {
                    write_u16_sample(&mut out, i * 3, bg16[0]);
                    write_u16_sample(&mut out, i * 3 + 1, bg16[1]);
                    write_u16_sample(&mut out, i * 3 + 2, bg16[2]);
                } else {
                    write_u16_sample(&mut out, i * 3, r);
                    write_u16_sample(&mut out, i * 3 + 1, g);
                    write_u16_sample(&mut out, i * 3 + 2, b);
                }
                i += 1;
            }
        } else {
            let mut i = 0usize;
            while i < pixels {
                let r = read_u16_sample(&old, i * 4);
                let g = read_u16_sample(&old, i * 4 + 1);
                let b = read_u16_sample(&old, i * 4 + 2);
                let a = read_u16_sample(&old, i * 4 + 3);
                if will_it_blend {
                    write_u16_sample(&mut out, i * 3, blend_single_u16(r, a, bg16[0]));
                    write_u16_sample(&mut out, i * 3 + 1, blend_single_u16(g, a, bg16[1]));
                    write_u16_sample(&mut out, i * 3 + 2, blend_single_u16(b, a, bg16[2]));
                } else if premultiply {
                    write_u16_sample(&mut out, i * 3, blend_single_u16(r, a, 0));
                    write_u16_sample(&mut out, i * 3 + 1, blend_single_u16(g, a, 0));
                    write_u16_sample(&mut out, i * 3 + 2, blend_single_u16(b, a, 0));
                } else {
                    write_u16_sample(&mut out, i * 3, r);
                    write_u16_sample(&mut out, i * 3 + 1, g);
                    write_u16_sample(&mut out, i * 3 + 2, b);
                }
                i += 1;
            }
        }
    } else {
        return false;
    }
    img.pixels = out;
    img.channels = channels;
    return true;
}

/// Blends the image against its background colour and makes pixels opaque.
pub fn blend_background(img: &mut Image, alpha_key: Alpha_Key) -> bool {
    if !is_valid_image(img) {
        return false;
    }
    let bg16 = match img.background {
        Some(bg) => bg,
        None => return true,
    };
    let pixels = (img.width as usize) * (img.height as usize);
    if img.depth == 8 {
        let bg8 = [
            (bg16[0] >> 8) as u8,
            (bg16[1] >> 8) as u8,
            (bg16[2] >> 8) as u8,
        ];
        if img.channels == 1 {
            if let Alpha_Key::GA8(key) = alpha_key {
                let mut i = 0usize;
                while i < pixels {
                    if img.pixels[i] == key[0] {
                        img.pixels[i] = bg8[0];
                    }
                    i += 1;
                }
            }
        } else if img.channels == 2 {
            let mut i = 0usize;
            while i < pixels {
                let r = img.pixels[i * 2];
                let a = img.pixels[i * 2 + 1];
                img.pixels[i * 2] = blend_single_u8(r, a, bg8[0]);
                img.pixels[i * 2 + 1] = 255;
                i += 1;
            }
        } else if img.channels == 3 {
            if let Alpha_Key::RGBA8(key) = alpha_key {
                let mut i = 0usize;
                while i < pixels {
                    if img.pixels[i * 3] == key[0]
                        && img.pixels[i * 3 + 1] == key[1]
                        && img.pixels[i * 3 + 2] == key[2]
                    {
                        img.pixels[i * 3] = bg8[0];
                        img.pixels[i * 3 + 1] = bg8[1];
                        img.pixels[i * 3 + 2] = bg8[2];
                    }
                    i += 1;
                }
            }
        } else if img.channels == 4 {
            let mut i = 0usize;
            while i < pixels {
                let r = img.pixels[i * 4];
                let g = img.pixels[i * 4 + 1];
                let b = img.pixels[i * 4 + 2];
                let a = img.pixels[i * 4 + 3];
                img.pixels[i * 4] = blend_single_u8(r, a, bg8[0]);
                img.pixels[i * 4 + 1] = blend_single_u8(g, a, bg8[1]);
                img.pixels[i * 4 + 2] = blend_single_u8(b, a, bg8[2]);
                img.pixels[i * 4 + 3] = 255;
                i += 1;
            }
        }
    } else if img.depth == 16 {
        if img.channels == 1 {
            if let Alpha_Key::GA16(key) = alpha_key {
                let mut i = 0usize;
                while i < pixels {
                    let v = read_u16_sample(&img.pixels, i);
                    if v == key[0] {
                        write_u16_sample(&mut img.pixels, i, bg16[0]);
                    }
                    i += 1;
                }
            }
        } else if img.channels == 2 {
            let mut i = 0usize;
            while i < pixels {
                let g = read_u16_sample(&img.pixels, i * 2);
                let a = read_u16_sample(&img.pixels, i * 2 + 1);
                let value = blend_single_u16(g, a, bg16[0]);
                write_u16_sample(&mut img.pixels, i * 2, value);
                write_u16_sample(&mut img.pixels, i * 2 + 1, 65535);
                i += 1;
            }
        } else if img.channels == 3 {
            if let Alpha_Key::RGBA16(key) = alpha_key {
                let mut i = 0usize;
                while i < pixels {
                    let r = read_u16_sample(&img.pixels, i * 3);
                    let g = read_u16_sample(&img.pixels, i * 3 + 1);
                    let b = read_u16_sample(&img.pixels, i * 3 + 2);
                    if r == key[0] && g == key[1] && b == key[2] {
                        write_u16_sample(&mut img.pixels, i * 3, bg16[0]);
                        write_u16_sample(&mut img.pixels, i * 3 + 1, bg16[1]);
                        write_u16_sample(&mut img.pixels, i * 3 + 2, bg16[2]);
                    }
                    i += 1;
                }
            }
        } else if img.channels == 4 {
            let mut i = 0usize;
            while i < pixels {
                let r = read_u16_sample(&img.pixels, i * 4);
                let g = read_u16_sample(&img.pixels, i * 4 + 1);
                let b = read_u16_sample(&img.pixels, i * 4 + 2);
                let a = read_u16_sample(&img.pixels, i * 4 + 3);
                let nr = blend_single_u16(r, a, bg16[0]);
                let ng = blend_single_u16(g, a, bg16[1]);
                let nb = blend_single_u16(b, a, bg16[2]);
                write_u16_sample(&mut img.pixels, i * 4, nr);
                write_u16_sample(&mut img.pixels, i * 4 + 1, ng);
                write_u16_sample(&mut img.pixels, i * 4 + 2, nb);
                write_u16_sample(&mut img.pixels, i * 4 + 3, 65535);
                i += 1;
            }
        }
    }
    return true;
}

/// Multiplies grayscale or colour channels by alpha in place.
pub fn premultiply_alpha(img: &mut Image) -> bool {
    if !is_valid_image(img) {
        return false;
    }
    let pixels = (img.width as usize) * (img.height as usize);
    if img.channels == 2 && img.depth == 8 {
        let mut i = 0usize;
        while i < pixels {
            let g = img.pixels[i * 2];
            let a = img.pixels[i * 2 + 1];
            img.pixels[i * 2] = blend_single_u8(g, a, 0);
            i += 1;
        }
        return true;
    }
    if img.channels == 2 && img.depth == 16 {
        let mut i = 0usize;
        while i < pixels {
            let g = read_u16_sample(&img.pixels, i * 2);
            let a = read_u16_sample(&img.pixels, i * 2 + 1);
            write_u16_sample(&mut img.pixels, i * 2, blend_single_u16(g, a, 0));
            i += 1;
        }
        return true;
    }
    if img.channels == 4 && img.depth == 8 {
        let mut i = 0usize;
        while i < pixels {
            let r = img.pixels[i * 4];
            let g = img.pixels[i * 4 + 1];
            let b = img.pixels[i * 4 + 2];
            let a = img.pixels[i * 4 + 3];
            img.pixels[i * 4] = blend_single_u8(r, a, 0);
            img.pixels[i * 4 + 1] = blend_single_u8(g, a, 0);
            img.pixels[i * 4 + 2] = blend_single_u8(b, a, 0);
            i += 1;
        }
        return true;
    }
    if img.channels == 4 && img.depth == 16 {
        let mut i = 0usize;
        while i < pixels {
            let r = read_u16_sample(&img.pixels, i * 4);
            let g = read_u16_sample(&img.pixels, i * 4 + 1);
            let b = read_u16_sample(&img.pixels, i * 4 + 2);
            let a = read_u16_sample(&img.pixels, i * 4 + 3);
            write_u16_sample(&mut img.pixels, i * 4, blend_single_u16(r, a, 0));
            write_u16_sample(&mut img.pixels, i * 4 + 1, blend_single_u16(g, a, 0));
            write_u16_sample(&mut img.pixels, i * 4 + 2, blend_single_u16(b, a, 0));
            i += 1;
        }
        return true;
    }
    return false;
}

/// Expands a grayscale image into RGB or RGBA channels.
pub fn expand_grayscale(img: &mut Image) -> bool {
    if !is_valid_grayscale_image(img) {
        return false;
    }
    let old_channels = img.channels;
    let new_channels = old_channels + 2;
    let bytes_wanted = compute_buffer_size(img.width, img.height, new_channels, img.depth, 0);
    if bytes_wanted < 0 {
        return false;
    }
    let pixels = (img.width as usize) * (img.height as usize);
    let old = img.pixels.clone();
    let mut out = vec![0u8; bytes_wanted as usize];
    if img.depth == 8 {
        if old_channels == 1 {
            let mut i = 0usize;
            while i < pixels {
                let v = old[i];
                out[i * 3] = v;
                out[i * 3 + 1] = v;
                out[i * 3 + 2] = v;
                i += 1;
            }
        } else {
            let mut i = 0usize;
            while i < pixels {
                let g = old[i * 2];
                let a = old[i * 2 + 1];
                out[i * 4] = g;
                out[i * 4 + 1] = g;
                out[i * 4 + 2] = g;
                out[i * 4 + 3] = a;
                i += 1;
            }
        }
    } else if img.depth == 16 {
        if old_channels == 1 {
            let mut i = 0usize;
            while i < pixels {
                let v = read_u16_sample(&old, i);
                write_u16_sample(&mut out, i * 3, v);
                write_u16_sample(&mut out, i * 3 + 1, v);
                write_u16_sample(&mut out, i * 3 + 2, v);
                i += 1;
            }
        } else {
            let mut i = 0usize;
            while i < pixels {
                let g = read_u16_sample(&old, i * 2);
                let a = read_u16_sample(&old, i * 2 + 1);
                write_u16_sample(&mut out, i * 4, g);
                write_u16_sample(&mut out, i * 4 + 1, g);
                write_u16_sample(&mut out, i * 4 + 2, g);
                write_u16_sample(&mut out, i * 4 + 3, a);
                i += 1;
            }
        }
    } else {
        return false;
    }
    img.pixels = out;
    img.channels = new_channels;
    return true;
}

/// Returns a copied vector of 8-bit grayscale pixels if the image matches.
pub fn to_gray(img: &Image) -> Option<Vec<[u8; 1]>> {
    if img.channels != 1 || img.depth != 8 || !is_valid_grayscale_image(img) {
        return None;
    }
    let mut out = Vec::with_capacity(img.width as usize * img.height as usize);
    for value in &img.pixels {
        out.push([*value]);
    }
    return Some(out);
}

/// Returns a copied vector of 8-bit grayscale+alpha pixels if the image matches.
pub fn to_ga(img: &Image) -> Option<Vec<[u8; 2]>> {
    if img.channels != 2 || img.depth != 8 || !is_valid_grayscale_image(img) {
        return None;
    }
    let mut out = Vec::with_capacity(img.width as usize * img.height as usize);
    let mut i = 0usize;
    while i + 1 < img.pixels.len() {
        out.push([img.pixels[i], img.pixels[i + 1]]);
        i += 2;
    }
    return Some(out);
}

/// Returns a copied vector of 8-bit RGB pixels if the image matches.
pub fn to_rgb(img: &Image) -> Option<Vec<[u8; 3]>> {
    if img.channels != 3 || img.depth != 8 || !is_valid_color_image(img) {
        return None;
    }
    let mut out = Vec::with_capacity(img.width as usize * img.height as usize);
    let mut i = 0usize;
    while i + 2 < img.pixels.len() {
        out.push([img.pixels[i], img.pixels[i + 1], img.pixels[i + 2]]);
        i += 3;
    }
    return Some(out);
}

/// Returns a copied vector of 8-bit RGBA pixels if the image matches.
pub fn to_rgba(img: &Image) -> Option<Vec<[u8; 4]>> {
    if img.channels != 4 || img.depth != 8 || !is_valid_color_image(img) {
        return None;
    }
    let mut out = Vec::with_capacity(img.width as usize * img.height as usize);
    let mut i = 0usize;
    while i + 3 < img.pixels.len() {
        out.push([
            img.pixels[i],
            img.pixels[i + 1],
            img.pixels[i + 2],
            img.pixels[i + 3],
        ]);
        i += 4;
    }
    return Some(out);
}

/// Returns a copied vector of 16-bit grayscale pixels if the image matches.
pub fn to_gray16(img: &Image) -> Option<Vec<[u16; 1]>> {
    if img.channels != 1 || img.depth != 16 || !is_valid_grayscale_image(img) {
        return None;
    }
    let mut out = Vec::with_capacity(img.width as usize * img.height as usize);
    let mut i = 0usize;
    while i < img.pixels.len() / 2 {
        out.push([read_u16_sample(&img.pixels, i)]);
        i += 1;
    }
    return Some(out);
}

/// Returns a copied vector of 16-bit grayscale+alpha pixels if the image matches.
pub fn to_ga16(img: &Image) -> Option<Vec<[u16; 2]>> {
    if img.channels != 2 || img.depth != 16 || !is_valid_grayscale_image(img) {
        return None;
    }
    let n = img.pixels.len() / 4;
    let mut out = Vec::with_capacity(n);
    let mut i = 0usize;
    while i < n {
        out.push([
            read_u16_sample(&img.pixels, i * 2),
            read_u16_sample(&img.pixels, i * 2 + 1),
        ]);
        i += 1;
    }
    return Some(out);
}

/// Returns a copied vector of 16-bit RGB pixels if the image matches.
pub fn to_rgb16(img: &Image) -> Option<Vec<[u16; 3]>> {
    if img.channels != 3 || img.depth != 16 || !is_valid_color_image(img) {
        return None;
    }
    let n = img.pixels.len() / 6;
    let mut out = Vec::with_capacity(n);
    let mut i = 0usize;
    while i < n {
        out.push([
            read_u16_sample(&img.pixels, i * 3),
            read_u16_sample(&img.pixels, i * 3 + 1),
            read_u16_sample(&img.pixels, i * 3 + 2),
        ]);
        i += 1;
    }
    return Some(out);
}

/// Returns a copied vector of 16-bit RGBA pixels if the image matches.
pub fn to_rgba16(img: &Image) -> Option<Vec<[u16; 4]>> {
    if img.channels != 4 || img.depth != 16 || !is_valid_color_image(img) {
        return None;
    }
    let n = img.pixels.len() / 8;
    let mut out = Vec::with_capacity(n);
    let mut i = 0usize;
    while i < n {
        out.push([
            read_u16_sample(&img.pixels, i * 4),
            read_u16_sample(&img.pixels, i * 4 + 1),
            read_u16_sample(&img.pixels, i * 4 + 2),
            read_u16_sample(&img.pixels, i * 4 + 3),
        ]);
        i += 1;
    }
    return Some(out);
}
