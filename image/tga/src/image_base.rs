//! Shared image types, format headers, error enums and pixel helpers.
//! The codec crates carry a private copy of this module so they remain standalone crates with no workspace dependencies.

#![allow(non_camel_case_types, non_upper_case_globals)]

/// Default maximum number of pixels accepted by the image loaders.
pub const MAX_DIMENSIONS: u64 = 8192 * 8192;

/// An 8-bit three-channel RGB pixel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RGB_Pixel {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
}

/// An 8-bit four-channel RGBA pixel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RGBA_Pixel {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
    /// Alpha channel.
    pub a: u8,
}

/// A 16-bit three-channel RGB pixel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RGB_Pixel_16 {
    /// Red channel.
    pub r: u16,
    /// Green channel.
    pub g: u16,
    /// Blue channel.
    pub b: u16,
}

/// A 16-bit four-channel RGBA pixel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RGBA_Pixel_16 {
    /// Red channel.
    pub r: u16,
    /// Green channel.
    pub g: u16,
    /// Blue channel.
    pub b: u16,
    /// Alpha channel.
    pub a: u16,
}

/// An 8-bit grayscale pixel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G_Pixel {
    /// Gray value.
    pub r: u8,
}

/// An 8-bit grayscale plus alpha pixel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GA_Pixel {
    /// Gray value.
    pub r: u8,
    /// Alpha value.
    pub g: u8,
}

/// A 16-bit grayscale pixel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G_Pixel_16 {
    /// Gray value.
    pub r: u16,
}

/// A 16-bit grayscale plus alpha pixel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GA_Pixel_16 {
    /// Gray value.
    pub r: u16,
    /// Alpha value.
    pub g: u16,
}

/// A decoded image.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Image {
    /// Image width in pixels.
    pub width: isize,
    /// Image height in pixels.
    pub height: isize,
    /// Number of channels per pixel.
    pub channels: isize,
    /// Channel depth in bits, typically 8 or 16.
    pub depth: isize,
    /// Raw pixel bytes; 16-bit samples are stored in native byte order.
    pub pixels: Vec<u8>,
    /// Optional 16-bit RGB background color reported by a loader.
    pub background: std::option::Option<RGB_Pixel_16>,
    /// Format-specific metadata.
    pub metadata: Image_Metadata,
    /// The detected file type.
    pub which: Which_File_Type,
}

/// The format-specific metadata union.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Image_Metadata {
    /// No metadata was requested or produced.
    #[default]
    None,
    /// BNG metadata.
    BNG(BNG_Info),
    /// Netpbm metadata.
    Netpbm(Netpbm_Info),
    /// PNG metadata.
    PNG(PNG_Info),
    /// QOI metadata.
    QOI(QOI_Info),
    /// TGA metadata.
    TGA(TGA_Info),
    /// BMP metadata.
    BMP(BMP_Info),
    /// JPEG metadata.
    JPEG(JPEG_Info),
}

/// An Exif payload reference.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Exif {
    /// Byte order of the Exif payload.
    pub byte_order: Exif_Byte_Order,
    /// Raw Exif bytes.
    pub data: Vec<u8>,
}

/// Byte order of an Exif payload.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Exif_Byte_Order {
    /// Little-endian Exif payload.
    #[default]
    little_endian,
    /// Big-endian Exif payload.
    big_endian,
}

/// Options accepted by image loaders and writers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// Gather dimensions and color information without decompressing pixels.
    pub info: bool,
    /// Skip decompression and defiltering.
    pub do_not_decompress_image: bool,
    /// Fill `img.metadata` with the format-specific header.
    pub return_header: bool,
    /// Return all metadata chunks in addition to the header.
    pub return_metadata: bool,
    /// Add an opaque alpha channel when the image has none.
    pub alpha_add_if_missing: bool,
    /// Drop the alpha channel when the image has one.
    pub alpha_drop_if_present: bool,
    /// Premultiply color components by alpha.
    pub alpha_premultiply: bool,
    /// Blend the image against its background color.
    pub blend_background: bool,
    /// Keep grayscale images as 1 or 2 channels.
    pub do_not_expand_grayscale: bool,
    /// Keep indexed images as a single palette-index channel.
    pub do_not_expand_indexed: bool,
    /// Apply both channel-expansion opt-outs and keep 12-bit samples.
    pub do_not_expand_channels: bool,
    /// Tolerate duplicate ancillary PNG chunks.
    pub ignore_duplicate_chunks: bool,
    /// Drop ancillary PNG chunks with bad CRCs.
    pub skip_corrupt_ancillary: bool,
    /// Mark QOI channels as linear instead of sRGB.
    pub qoi_all_channels_linear: bool,
}

/// Names of the individual image option flags.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Option {
    /// Gather dimensions and color information.
    info,
    /// Skip decompression.
    do_not_decompress_image,
    /// Return the format header.
    return_header,
    /// Return all metadata.
    return_metadata,
    /// Add an opaque alpha channel if missing.
    alpha_add_if_missing,
    /// Drop alpha if present.
    alpha_drop_if_present,
    /// Premultiply alpha.
    alpha_premultiply,
    /// Blend against the background color.
    blend_background,
    /// Keep grayscale channels unexpanded.
    do_not_expand_grayscale,
    /// Keep indexed channels unexpanded.
    do_not_expand_indexed,
    /// Apply both channel-expansion opt-outs.
    do_not_expand_channels,
    /// Ignore duplicate ancillary chunks.
    ignore_duplicate_chunks,
    /// Skip corrupt ancillary chunks.
    skip_corrupt_ancillary,
    /// Request linear QOI channel values.
    qoi_all_channels_linear,
}

/// Returns true when the named option flag is set.
pub fn option_is_set(options: &Options, option: Option) -> bool {
    return match option {
        Option::info => options.info,
        Option::do_not_decompress_image => options.do_not_decompress_image,
        Option::return_header => options.return_header,
        Option::return_metadata => options.return_metadata,
        Option::alpha_add_if_missing => options.alpha_add_if_missing,
        Option::alpha_drop_if_present => options.alpha_drop_if_present,
        Option::alpha_premultiply => options.alpha_premultiply,
        Option::blend_background => options.blend_background,
        Option::do_not_expand_grayscale => options.do_not_expand_grayscale,
        Option::do_not_expand_indexed => options.do_not_expand_indexed,
        Option::do_not_expand_channels => options.do_not_expand_channels,
        Option::ignore_duplicate_chunks => options.ignore_duplicate_chunks,
        Option::skip_corrupt_ancillary => options.skip_corrupt_ancillary,
        Option::qoi_all_channels_linear => options.qoi_all_channels_linear,
    };
}

/// Sets the named option flag.
pub fn option_set(options: &mut Options, option: Option) {
    match option {
        Option::info => options.info = true,
        Option::do_not_decompress_image => options.do_not_decompress_image = true,
        Option::return_header => options.return_header = true,
        Option::return_metadata => options.return_metadata = true,
        Option::alpha_add_if_missing => options.alpha_add_if_missing = true,
        Option::alpha_drop_if_present => options.alpha_drop_if_present = true,
        Option::alpha_premultiply => options.alpha_premultiply = true,
        Option::blend_background => options.blend_background = true,
        Option::do_not_expand_grayscale => options.do_not_expand_grayscale = true,
        Option::do_not_expand_indexed => options.do_not_expand_indexed = true,
        Option::do_not_expand_channels => options.do_not_expand_channels = true,
        Option::ignore_duplicate_chunks => options.ignore_duplicate_chunks = true,
        Option::skip_corrupt_ancillary => options.skip_corrupt_ancillary = true,
        Option::qoi_all_channels_linear => options.qoi_all_channels_linear = true,
    }
    return;
}

/// Clears the named option flag.
pub fn option_clear(options: &mut Options, option: Option) {
    match option {
        Option::info => options.info = false,
        Option::do_not_decompress_image => options.do_not_decompress_image = false,
        Option::return_header => options.return_header = false,
        Option::return_metadata => options.return_metadata = false,
        Option::alpha_add_if_missing => options.alpha_add_if_missing = false,
        Option::alpha_drop_if_present => options.alpha_drop_if_present = false,
        Option::alpha_premultiply => options.alpha_premultiply = false,
        Option::blend_background => options.blend_background = false,
        Option::do_not_expand_grayscale => options.do_not_expand_grayscale = false,
        Option::do_not_expand_indexed => options.do_not_expand_indexed = false,
        Option::do_not_expand_channels => options.do_not_expand_channels = false,
        Option::ignore_duplicate_chunks => options.ignore_duplicate_chunks = false,
        Option::skip_corrupt_ancillary => options.skip_corrupt_ancillary = false,
        Option::qoi_all_channels_linear => options.qoi_all_channels_linear = false,
    }
    return;
}

/// General image-loader errors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum General_Image_Error {
    /// No error.
    #[default]
    None = 0,
    /// The requested option is unsupported.
    Unsupported_Option,
    /// The input file could not be read.
    Unable_To_Read_File,
    /// The output file could not be written.
    Unable_To_Write_File,
    /// The format is not supported.
    Unsupported_Format,
    /// The file signature is invalid.
    Invalid_Signature,
    /// The input image is invalid.
    Invalid_Input_Image,
    /// The image dimensions exceed `MAX_DIMENSIONS`.
    Image_Dimensions_Too_Large,
    /// One or both image dimensions are zero or negative.
    Invalid_Image_Dimensions,
    /// The image has an invalid number of channels.
    Invalid_Number_Of_Channels,
    /// The image does not adhere to its format specification.
    Image_Does_Not_Adhere_to_Spec,
    /// The image depth is invalid.
    Invalid_Image_Depth,
    /// The bit depth is invalid.
    Invalid_Bit_Depth,
    /// The color space is invalid.
    Invalid_Color_Space,
    /// The input is corrupt.
    Corrupt,
    /// The output buffer has the wrong size.
    Invalid_Output,
    /// Memory could not be allocated or resized.
    Unable_To_Allocate_Or_Resize,
}

/// BMP-specific errors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BMP_Error {
    /// No error.
    #[default]
    None = 0,
    /// The declared file size is invalid.
    Invalid_File_Size,
    /// The BMP header version is unsupported.
    Unsupported_BMP_Version,
    /// OS/2 bitmap files are unsupported.
    Unsupported_OS2_File,
    /// The compression mode is unsupported.
    Unsupported_Compression,
    /// The bits-per-pixel value is unsupported.
    Unsupported_BPP,
    /// The row stride is invalid.
    Invalid_Stride,
    /// The palette color count is invalid.
    Invalid_Color_Count,
    /// The declared file size is implausible.
    Implausible_File_Size,
    /// Bit fields are unhandled for this BMP version.
    Bitfield_Version_Unhandled,
    /// The total bit-field mask bits exceed the bits per pixel.
    Bitfield_Sum_Exceeds_BPP,
    /// Two bit-field channel masks overlap.
    Bitfield_Overlapped,
}

/// BMP metadata.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMP_Info {
    /// Parsed BMP header.
    pub info: BMP_Header,
}

/// BMP magic values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMP_Magic(pub u16);

impl BMP_Magic {
    /// `BM` bitmap signature.
    pub const Bitmap: BMP_Magic = BMP_Magic(0x4d42);
    /// `BA` OS/2 bitmap array signature.
    pub const OS2_Bitmap_Array: BMP_Magic = BMP_Magic(0x4142);
    /// `IC` OS/2 icon signature.
    pub const OS2_Icon: BMP_Magic = BMP_Magic(0x4349);
    /// `CI` OS/2 color icon signature.
    pub const OS2_Color_Icon: BMP_Magic = BMP_Magic(0x4943);
    /// `PT` OS/2 pointer signature.
    pub const OS2_Pointer: BMP_Magic = BMP_Magic(0x5450);
    /// `CP` OS/2 color pointer signature.
    pub const OS2_Color_Pointer: BMP_Magic = BMP_Magic(0x5043);
}

/// BMP header version sizes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMP_Version(pub u32);

impl BMP_Version {
    /// OS/2 version 1, `BITMAPCOREHEADER`.
    pub const OS2_v1: BMP_Version = BMP_Version(12);
    /// OS/2 version 2, `BITMAPCOREHEADER2`.
    pub const OS2_v2: BMP_Version = BMP_Version(64);
    /// Windows version 3, `BITMAPINFOHEADER`.
    pub const V3: BMP_Version = BMP_Version(40);
    /// Windows version 4, `BITMAPV4HEADER`.
    pub const V4: BMP_Version = BMP_Version(108);
    /// Windows version 5, `BITMAPV5HEADER`.
    pub const V5: BMP_Version = BMP_Version(124);
    /// Abbreviated 16-byte header.
    pub const ABBR_16: BMP_Version = BMP_Version(16);
    /// Abbreviated 24-byte header.
    pub const ABBR_24: BMP_Version = BMP_Version(24);
    /// Abbreviated 48-byte header.
    pub const ABBR_48: BMP_Version = BMP_Version(48);
    /// Abbreviated 52-byte header.
    pub const ABBR_52: BMP_Version = BMP_Version(52);
    /// Abbreviated 56-byte header.
    pub const ABBR_56: BMP_Version = BMP_Version(56);
}

/// BMP compression modes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMP_Compression(pub u32);

impl BMP_Compression {
    /// Uncompressed RGB.
    pub const RGB: BMP_Compression = BMP_Compression(0x0000);
    /// 8-bit run-length encoding.
    pub const RLE8: BMP_Compression = BMP_Compression(0x0001);
    /// 4-bit run-length encoding.
    pub const RLE4: BMP_Compression = BMP_Compression(0x0002);
    /// Windows bit fields.
    pub const Bit_Fields: BMP_Compression = BMP_Compression(0x0003);
    /// OS/2 version 2 Huffman 1D.
    pub const Huffman1D: BMP_Compression = BMP_Compression(0x0003);
    /// Embedded JPEG (Windows).
    pub const JPEG: BMP_Compression = BMP_Compression(0x0004);
    /// OS/2 version 2 RLE24.
    pub const RLE24: BMP_Compression = BMP_Compression(0x0004);
    /// Embedded PNG.
    pub const PNG: BMP_Compression = BMP_Compression(0x0005);
    /// Alpha bit fields.
    pub const Alpha_Bit_Fields: BMP_Compression = BMP_Compression(0x0006);
    /// CMYK.
    pub const CMYK: BMP_Compression = BMP_Compression(0x000B);
    /// CMYK run-length 8-bit.
    pub const CMYK_RLE8: BMP_Compression = BMP_Compression(0x000C);
    /// CMYK run-length 4-bit.
    pub const CMYK_RLE4: BMP_Compression = BMP_Compression(0x000D);
}

/// BMP logical color spaces.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMP_Logical_Color_Space(pub u32);

impl BMP_Logical_Color_Space {
    /// Calibrated RGB.
    pub const CALIBRATED_RGB: BMP_Logical_Color_Space = BMP_Logical_Color_Space(0);
    /// sRGB color space.
    pub const sRGB: BMP_Logical_Color_Space = BMP_Logical_Color_Space(0x73524742);
    /// Windows color space.
    pub const WINDOWS_COLOR_SPACE: BMP_Logical_Color_Space = BMP_Logical_Color_Space(0x57696E20);
}

/// Fixed-point 2.30 BMP chromaticity coordinate.
pub type BMP_FXPT2DOT30 = u32;
/// BMP CIE XYZ triple.
pub type BMP_CIEXYZ = [BMP_FXPT2DOT30; 3];
/// BMP CIE XYZ triple for white, red, green and blue endpoints.
pub type BMP_CIEXYZTRIPLE = [BMP_CIEXYZ; 3];
/// A 16.16 BMP gamma pair.
pub type BMP_GAMMA16_16 = [u16; 2];

/// BMP gamut mapping intents.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMP_Gamut_Mapping_Intent(pub u32);

impl BMP_Gamut_Mapping_Intent {
    /// Not present or invalid.
    pub const INVALID: BMP_Gamut_Mapping_Intent = BMP_Gamut_Mapping_Intent(0);
    /// Absolute colorimetric.
    pub const ABS_COLORIMETRIC: BMP_Gamut_Mapping_Intent = BMP_Gamut_Mapping_Intent(0x00000008);
    /// Business graphics.
    pub const BUSINESS: BMP_Gamut_Mapping_Intent = BMP_Gamut_Mapping_Intent(0x00000001);
    /// Graphics.
    pub const GRAPHICS: BMP_Gamut_Mapping_Intent = BMP_Gamut_Mapping_Intent(0x00000002);
    /// Images.
    pub const IMAGES: BMP_Gamut_Mapping_Intent = BMP_Gamut_Mapping_Intent(0x00000004);
}

/// A BMP header in its in-memory decoded representation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMP_Header {
    /// File magic.
    pub magic: BMP_Magic,
    /// Declared file size in bytes.
    pub size: u32,
    /// Reserved field one.
    pub _res1: u16,
    /// Reserved field two.
    pub _res2: u16,
    /// Offset from the start of the file to pixel data.
    pub pixel_offset: u32,
    /// Header size or version.
    pub info_size: BMP_Version,
    /// Image width in pixels.
    pub width: i32,
    /// Image height; negative means top-down.
    pub height: i32,
    /// Number of color planes.
    pub planes: u16,
    /// Bits per pixel.
    pub bpp: u16,
    /// Compression mode.
    pub compression: BMP_Compression,
    /// Declared pixel data size.
    pub image_size: u32,
    /// Horizontal and vertical pixels per meter.
    pub pels_per_meter: [u32; 2],
    /// Number of palette colors used.
    pub colors_used: u32,
    /// Number of important colors.
    pub colors_important: u32,
    /// Channel bit masks.
    pub masks: [u32; 4],
    /// Logical color space.
    pub colorspace: BMP_Logical_Color_Space,
    /// CIE XYZ color endpoints.
    pub endpoints: BMP_CIEXYZTRIPLE,
    /// Gamma values.
    pub gamma: [BMP_GAMMA16_16; 3],
    /// Gamut mapping intent.
    pub intent: BMP_Gamut_Mapping_Intent,
    /// ICC profile data offset.
    pub profile_data: u32,
    /// ICC profile size.
    pub profile_size: u32,
    /// Reserved field.
    pub reserved: u32,
}

/// The OS/2 version 1 core header body, excluding the leading size field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OS2_Header {
    /// Image width.
    pub width: i16,
    /// Image height.
    pub height: i16,
    /// Number of color planes.
    pub planes: u16,
    /// Bits per pixel.
    pub bpp: u16,
}

/// Netpbm subformats.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Netpbm_Format {
    /// ASCII portable bitmap.
    #[default]
    P1,
    /// ASCII portable graymap.
    P2,
    /// ASCII portable pixmap.
    P3,
    /// Binary portable bitmap.
    P4,
    /// Binary portable graymap.
    P5,
    /// Binary portable pixmap.
    P6,
    /// Portable arbitrary map.
    P7,
    /// Portable float map, grayscale.
    Pf,
    /// Portable float map, color.
    PF,
}

/// Parsed Netpbm header.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Netpbm_Header {
    /// Subformat.
    pub format: Netpbm_Format,
    /// Image width.
    pub width: isize,
    /// Image height.
    pub height: isize,
    /// Number of channels per pixel.
    pub channels: isize,
    /// Bits per sample.
    pub depth: isize,
    /// Maximum sample value.
    pub maxval: isize,
    /// PAM tuple type string.
    pub tupltype: String,
    /// PFM scale factor.
    pub scale: f32,
    /// Whether PFM samples are little-endian.
    pub little_endian: bool,
}

/// Netpbm metadata.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Netpbm_Info {
    /// Parsed Netpbm header.
    pub header: Netpbm_Header,
}

/// Netpbm header and decoding errors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Netpbm_Error {
    /// No error.
    #[default]
    None = 0,
    /// A header byte was not a valid token character.
    Invalid_Header_Token_Character,
    /// The header ended before all fields were read.
    Incomplete_Header,
    /// A header field value was invalid.
    Invalid_Header_Value,
    /// A header field appeared more than once.
    Duplicate_Header_Field,
    /// The input buffer was too small for the declared image.
    Buffer_Too_Small,
    /// An ASCII sample token was invalid.
    Invalid_Buffer_ASCII_Token,
    /// An ASCII sample value was out of range.
    Invalid_Buffer_Value,
    /// The requested output format is invalid.
    Invalid_Format,
}

/// PNG-specific errors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PNG_Error {
    /// No error.
    #[default]
    None = 0,
    /// The first chunk was not IHDR.
    IHDR_Not_First_Chunk,
    /// The IHDR chunk was corrupt.
    IHDR_Corrupt,
    /// No IDAT chunk was present.
    IDAT_Missing,
    /// IDAT chunks were not contiguous.
    IDAT_Must_Be_Contiguous,
    /// An IDAT chunk was corrupt.
    IDAT_Corrupt,
    /// An IDAT chunk was too large.
    IDAT_Size_Too_Large,
    /// PLTE appeared unexpectedly.
    PLTE_Encountered_Unexpectedly,
    /// PLTE had an invalid length.
    PLTE_Invalid_Length,
    /// PLTE was missing for an indexed image.
    PLTE_Missing,
    /// tRNS appeared unexpectedly.
    TRNS_Encountered_Unexpectedly,
    /// tRNS had an invalid length.
    TNRS_Invalid_Length,
    /// bKGD had an invalid length.
    BKGD_Invalid_Length,
    /// The PNG color type was unknown.
    Unknown_Color_Type,
    /// The color type and bit depth combination was invalid.
    Invalid_Color_Bit_Depth_Combo,
    /// The filter method was unknown.
    Unknown_Filter_Method,
    /// The interlace method was unknown.
    Unknown_Interlace_Method,
    /// A requested channel is not present.
    Requested_Channel_Not_Present,
    /// Post-processing failed.
    Post_Processing_Error,
    /// A chunk length was invalid.
    Invalid_Chunk_Length,
    /// An unknown critical chunk was encountered.
    Unknown_Critical_Chunk,
    /// A chunk type that must be unique was duplicated.
    Duplicate_Chunk,
    /// A chunk appeared out of order.
    Chunk_Out_Of_Order,
    /// A chunk's data was invalid.
    Invalid_Chunk_Data,
    /// A palette index was out of range.
    Invalid_Palette_Index,
    /// Data followed the IEND chunk.
    Data_After_IEND,
}

/// A PNG chunk header.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PNG_Chunk_Header {
    /// Chunk data length.
    pub length: u32,
    /// Chunk type code.
    pub chunk_type: PNG_Chunk_Type,
}

/// A raw PNG chunk.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PNG_Chunk {
    /// Chunk header.
    pub header: PNG_Chunk_Header,
    /// Chunk payload bytes.
    pub data: Vec<u8>,
    /// Chunk CRC.
    pub crc: u32,
}

/// PNG chunk type codes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PNG_Chunk_Type(pub u32);

impl PNG_Chunk_Type {
    /// Image header chunk.
    pub const IHDR: PNG_Chunk_Type = PNG_Chunk_Type(0x49484452);
    /// Palette chunk.
    pub const PLTE: PNG_Chunk_Type = PNG_Chunk_Type(0x504C5445);
    /// Background color chunk.
    pub const bKGD: PNG_Chunk_Type = PNG_Chunk_Type(0x624B4744);
    /// Transparency chunk.
    pub const tRNS: PNG_Chunk_Type = PNG_Chunk_Type(0x74524E53);
    /// Image data chunk.
    pub const IDAT: PNG_Chunk_Type = PNG_Chunk_Type(0x49444154);
    /// International text chunk.
    pub const iTXt: PNG_Chunk_Type = PNG_Chunk_Type(0x69545874);
    /// Text chunk.
    pub const tEXt: PNG_Chunk_Type = PNG_Chunk_Type(0x74455874);
    /// Compressed text chunk.
    pub const zTXt: PNG_Chunk_Type = PNG_Chunk_Type(0x7A545874);
    /// ICC profile chunk.
    pub const iCCP: PNG_Chunk_Type = PNG_Chunk_Type(0x69434350);
    /// Physical pixel dimensions chunk.
    pub const pHYs: PNG_Chunk_Type = PNG_Chunk_Type(0x70485973);
    /// Gamma chunk.
    pub const gAMA: PNG_Chunk_Type = PNG_Chunk_Type(0x67414D41);
    /// Modification time chunk.
    pub const tIME: PNG_Chunk_Type = PNG_Chunk_Type(0x74494D45);
    /// Suggested palette chunk.
    pub const sPLT: PNG_Chunk_Type = PNG_Chunk_Type(0x73504C54);
    /// sRGB chunk.
    pub const sRGB: PNG_Chunk_Type = PNG_Chunk_Type(0x73524742);
    /// Image histogram chunk.
    pub const hIST: PNG_Chunk_Type = PNG_Chunk_Type(0x68495354);
    /// Primary chromaticities chunk.
    pub const cHRM: PNG_Chunk_Type = PNG_Chunk_Type(0x6348524D);
    /// Significant bits chunk.
    pub const sBIT: PNG_Chunk_Type = PNG_Chunk_Type(0x73424954);
    /// Coding-independent code points chunk.
    pub const cICP: PNG_Chunk_Type = PNG_Chunk_Type(0x63494350);
    /// Mastering display color volume chunk.
    pub const mDCV: PNG_Chunk_Type = PNG_Chunk_Type(0x6D444356);
    /// Content light level information chunk.
    pub const cLLI: PNG_Chunk_Type = PNG_Chunk_Type(0x634C4C49);
    /// APNG animation control chunk.
    pub const acTL: PNG_Chunk_Type = PNG_Chunk_Type(0x6163544C);
    /// APNG frame control chunk.
    pub const fcTL: PNG_Chunk_Type = PNG_Chunk_Type(0x6663544C);
    /// APNG frame data chunk.
    pub const fdAT: PNG_Chunk_Type = PNG_Chunk_Type(0x66644154);
    /// Digital signature chunk.
    pub const dSIG: PNG_Chunk_Type = PNG_Chunk_Type(0x64534947);
    /// Exif chunk.
    pub const eXIf: PNG_Chunk_Type = PNG_Chunk_Type(0x65584966);
    /// Image end chunk.
    pub const IEND: PNG_Chunk_Type = PNG_Chunk_Type(0x49454E44);
    /// Apple iDOT chunk.
    pub const iDOT: PNG_Chunk_Type = PNG_Chunk_Type(0x69444F54);
    /// Apple CgBI chunk.
    pub const CgBI: PNG_Chunk_Type = PNG_Chunk_Type(0x43674249);
}

/// PNG IHDR payload.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PNG_IHDR {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Bits per sample.
    pub bit_depth: u8,
    /// Color type flags.
    pub color_type: PNG_Color_Type,
    /// Compression method.
    pub compression_method: u8,
    /// Filter method.
    pub filter_method: u8,
    /// Interlace method.
    pub interlace_method: PNG_Interlace_Method,
}

/// Size of a PNG IHDR payload in bytes.
pub const PNG_IHDR_SIZE: usize = 13;

/// PNG color type bit values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PNG_Color_Value {
    /// Palette index.
    #[default]
    Paletted = 0,
    /// RGB color.
    Color = 1,
    /// Alpha channel.
    Alpha = 2,
}

/// PNG color type flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PNG_Color_Type(pub u8);

impl PNG_Color_Type {
    /// Palette bit.
    pub const PALETTED: PNG_Color_Type = PNG_Color_Type(1 << 0);
    /// Color bit.
    pub const COLOR: PNG_Color_Type = PNG_Color_Type(1 << 1);
    /// Alpha bit.
    pub const ALPHA: PNG_Color_Type = PNG_Color_Type(1 << 2);
}

/// PNG interlace methods.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PNG_Interlace_Method(pub u8);

impl PNG_Interlace_Method {
    /// No interlacing.
    pub const None: PNG_Interlace_Method = PNG_Interlace_Method(0);
    /// Adam7 interlacing.
    pub const Adam7: PNG_Interlace_Method = PNG_Interlace_Method(1);
}

/// PNG metadata.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PNG_Info {
    /// Parsed image header.
    pub header: PNG_IHDR,
    /// Chunks collected when metadata was requested.
    pub chunks: Vec<PNG_Chunk>,
    /// Number of chunks before the first IDAT.
    pub pre_idat_chunk_count: isize,
    /// Total compressed image data size.
    pub idat_size: u64,
    /// Number of IDAT chunks.
    pub idat_chunk_count: isize,
}

/// BNG-specific errors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BNG_Error {
    /// No error.
    #[default]
    None = 0,
    /// The BNG version is unsupported.
    Unsupported_Version,
    /// The declared body length exceeds the input.
    Body_Length_Exceeds_Input,
    /// A raw body has the wrong length.
    Invalid_Raw_Body_Length,
    /// A zero run is invalid.
    Invalid_Zero_Run,
    /// The compressed body ends too early.
    Body_Ends_Too_Early,
}

/// BNG file magic bytes.
pub const BNG_Magic: [u8; 7] = [0xFF, 0x0E, 0x38, 0x30, 0x2A, 0x1A, 0x18];
/// BNG format version.
pub const BNG_Version: u8 = 0x01;
/// Flag in `stream_byte_count` marking an uncompressed body.
pub const BNG_Raw_Flag: u32 = 0x8000_0000;

/// BNG header decoded into native fields.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BNG_Header {
    /// Seven magic bytes.
    pub magic: [u8; 7],
    /// Format version.
    pub version: u8,
    /// Image width.
    pub width: u32,
    /// Image height.
    pub height: u32,
    /// Encoded body length with the raw flag in bit 31.
    pub stream_byte_count: u32,
}

/// BNG metadata.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BNG_Info {
    /// Parsed BNG header.
    pub header: BNG_Header,
}

/// QOI-specific errors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QOI_Error {
    /// No error.
    #[default]
    None = 0,
    /// The QOI trailer was missing or corrupt.
    Missing_Or_Corrupt_Trailer,
}

/// QOI magic value (`"qoif"`).
pub const QOI_Magic: u32 = 0x716f6966;

/// QOI color spaces.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QOI_Color_Space(pub u8);

impl QOI_Color_Space {
    /// sRGB with linear alpha.
    pub const sRGB: QOI_Color_Space = QOI_Color_Space(0);
    /// All channels linear.
    pub const Linear: QOI_Color_Space = QOI_Color_Space(1);
}

/// QOI header decoded into native fields.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QOI_Header {
    /// Magic value.
    pub magic: u32,
    /// Image width.
    pub width: u32,
    /// Image height.
    pub height: u32,
    /// Channel count, 3 or 4.
    pub channels: u8,
    /// Color space.
    pub color_space: QOI_Color_Space,
}

/// QOI metadata.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QOI_Info {
    /// Parsed QOI header.
    pub header: QOI_Header,
}

/// TGA image data type codes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TGA_Data_Type(pub u8);

impl TGA_Data_Type {
    /// No image data.
    pub const No_Image_Data: TGA_Data_Type = TGA_Data_Type(0);
    /// Uncompressed color-mapped image.
    pub const Uncompressed_Color_Mapped: TGA_Data_Type = TGA_Data_Type(1);
    /// Uncompressed true-color image.
    pub const Uncompressed_RGB: TGA_Data_Type = TGA_Data_Type(2);
    /// Uncompressed grayscale image.
    pub const Uncompressed_Black_White: TGA_Data_Type = TGA_Data_Type(3);
    /// Run-length encoded color-mapped image.
    pub const Compressed_Color_Mapped: TGA_Data_Type = TGA_Data_Type(9);
    /// Run-length encoded true-color image.
    pub const Compressed_RGB: TGA_Data_Type = TGA_Data_Type(10);
    /// Run-length encoded grayscale image.
    pub const Compressed_Black_White: TGA_Data_Type = TGA_Data_Type(11);
}

/// A TGA file header.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TGA_Header {
    /// Length of the optional image ID field.
    pub id_length: u8,
    /// Color map type, 0 or 1.
    pub color_map_type: u8,
    /// Image data type code.
    pub data_type_code: TGA_Data_Type,
    /// First color-map entry index.
    pub color_map_origin: u16,
    /// Number of color-map entries.
    pub color_map_length: u16,
    /// Bits per color-map entry.
    pub color_map_depth: u8,
    /// Image origin x and y.
    pub origin: [u16; 2],
    /// Image width and height.
    pub dimensions: [u16; 2],
    /// Bits per pixel.
    pub bits_per_pixel: u8,
    /// Image descriptor flags.
    pub image_descriptor: u8,
}

/// Signature marking a TGA 2.0 footer.
pub const New_TGA_Signature: &[u8; 18] = b"TRUEVISION-XFILE.\0";

/// A TGA 2.0 footer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TGA_Footer {
    /// Offset of the extension area, or zero.
    pub extension_area_offset: u32,
    /// Offset of the developer directory, or zero.
    pub developer_directory_offset: u32,
    /// TGA 2.0 signature bytes.
    pub signature: [u8; 18],
}

/// A TGA 2.0 date and time record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TGA_DateTime {
    /// Month.
    pub month: u16,
    /// Day.
    pub day: u16,
    /// Year.
    pub year: u16,
    /// Hour.
    pub hour: u16,
    /// Minute.
    pub minute: u16,
    /// Second.
    pub second: u16,
}

/// A TGA 2.0 time record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TGA_Time {
    /// Hour.
    pub hour: u16,
    /// Minute.
    pub minute: u16,
    /// Second.
    pub second: u16,
}

/// TGA 2.0 software version record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TGA_Software_Version {
    /// Version number times one hundred.
    pub number: u16,
    /// Version letter, space when unused.
    pub letter: u8,
}

/// Alpha handling kind recorded in a TGA extension area.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TGA_Alpha_Kind(pub u8);

impl TGA_Alpha_Kind {
    /// No alpha data.
    pub const None: TGA_Alpha_Kind = TGA_Alpha_Kind(0);
    /// Undefined alpha, ignore.
    pub const Undefined_Ignore: TGA_Alpha_Kind = TGA_Alpha_Kind(1);
    /// Undefined alpha, retain.
    pub const Undefined_Retain: TGA_Alpha_Kind = TGA_Alpha_Kind(2);
    /// Useful alpha.
    pub const Useful: TGA_Alpha_Kind = TGA_Alpha_Kind(3);
    /// Premultiplied alpha.
    pub const Premultiplied: TGA_Alpha_Kind = TGA_Alpha_Kind(4);
}

/// A TGA 2.0 extension area.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TGA_Extension {
    /// Size of this structure, 495 for the supported version.
    pub extension_size: u16,
    /// Zero-terminated author name.
    pub author_name: [u8; 41],
    /// Zero-terminated author comments.
    pub author_comments: [u8; 324],
    /// Date and time record.
    pub datetime: TGA_DateTime,
    /// Zero-terminated job name.
    pub job_name: [u8; 41],
    /// Job time record.
    pub job_time: TGA_Time,
    /// Zero-terminated software ID.
    pub software_id: [u8; 41],
    /// Software version record.
    pub software_version: TGA_Software_Version,
    /// ARGB key color.
    pub key_color: [u8; 4],
    /// Aspect ratio numerator and denominator.
    pub aspect_ratio: [u16; 2],
    /// Gamma numerator and denominator.
    pub gamma: [u16; 2],
    /// Color correction area offset, or zero.
    pub color_correction_offset: u32,
    /// Postage stamp area offset, or zero.
    pub postage_stamp_offset: u32,
    /// Scanline table offset, or zero.
    pub scanline_offset: u32,
    /// Alpha handling kind.
    pub attributes: TGA_Alpha_Kind,
}

impl Default for TGA_Extension {
    fn default() -> Self {
        return TGA_Extension {
            extension_size: 0,
            author_name: [0; 41],
            author_comments: [0; 324],
            datetime: TGA_DateTime::default(),
            job_name: [0; 41],
            job_time: TGA_Time::default(),
            software_id: [0; 41],
            software_version: TGA_Software_Version::default(),
            key_color: [0; 4],
            aspect_ratio: [0; 2],
            gamma: [0; 2],
            color_correction_offset: 0,
            postage_stamp_offset: 0,
            scanline_offset: 0,
            attributes: TGA_Alpha_Kind::None,
        };
    }
}

/// TGA metadata.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TGA_Info {
    /// Parsed TGA header.
    pub header: TGA_Header,
    /// Optional image ID string.
    pub image_id: String,
    /// Optional TGA 2.0 footer.
    pub footer: std::option::Option<TGA_Footer>,
    /// Optional TGA 2.0 extension area.
    pub extension: std::option::Option<TGA_Extension>,
}

/// JPEG magic bytes for JFIF APP0 segments.
pub const JFIF_Magic: [u8; 4] = [0x4A, 0x46, 0x49, 0x46];
/// JPEG magic bytes for JFXX APP0 segments.
pub const JFXX_Magic: [u8; 4] = [0x4A, 0x46, 0x58, 0x58];
/// JPEG magic bytes for Exif APP1 segments.
pub const Exif_Magic: [u8; 4] = [0x45, 0x78, 0x69, 0x66];

/// JPEG-specific errors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum JPEG_Error {
    /// No error.
    #[default]
    None = 0,
    /// A second SOI marker was found.
    Duplicate_SOI_Marker,
    /// A JFXX extension code was invalid.
    Invalid_JFXX_Extension_Code,
    /// SOS appeared before SOF.
    Encountered_SOS_Before_SOF,
    /// A quantization table precision was invalid.
    Invalid_Quantization_Table_Precision,
    /// A quantization table index was invalid.
    Invalid_Quantization_Table_Index,
    /// A Huffman coefficient type was invalid.
    Invalid_Huffman_Coefficient_Type,
    /// A Huffman table index was invalid.
    Invalid_Huffman_Table_Index,
    /// The frame type is unsupported.
    Unsupported_Frame_Type,
    /// The frame bit depth combination is invalid.
    Invalid_Frame_Bit_Depth_Combo,
    /// A sampling factor was invalid.
    Invalid_Sampling_Factor,
    /// 12-bit JPEG depth is unsupported.
    Unsupported_12_Bit_Depth,
    /// Multiple SOS markers were found.
    Multiple_SOS_Markers,
    /// A restart marker appeared outside entropy-coded data.
    Encountered_RST_Marker_Outside_ECS,
    /// Extra data followed SOS.
    Extra_Data_After_SOS,
    /// A thumbnail size was invalid.
    Invalid_Thumbnail_Size,
    /// Huffman symbols exceeded the maximum.
    Huffman_Symbols_Exceeds_Max,
    /// A Huffman table was invalid.
    Invalid_Huffman_Table,
    /// A required Huffman table was missing.
    Missing_Huffman_Table,
    /// A required quantization table was missing.
    Missing_Quantization_Table,
    /// Scan parameters were invalid.
    Invalid_Scan_Parameters,
    /// A component was invalid.
    Invalid_Component,
    /// Image data was missing.
    Missing_Image_Data,
    /// The DNL marker was missing.
    Missing_DNL_Marker,
    /// DNL requires a seekable stream.
    DNL_Requires_Seekable_Stream,
}

/// JFIF density units.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JFIF_Unit(pub u8);

impl JFIF_Unit {
    /// No units.
    pub const None: JFIF_Unit = JFIF_Unit(0);
    /// Dots per inch.
    pub const Dots_Per_Inch: JFIF_Unit = JFIF_Unit(1);
    /// Dots per centimeter.
    pub const Dots_Per_Centimeter: JFIF_Unit = JFIF_Unit(2);
}

/// Parsed JFIF APP0 segment.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JFIF_APP0 {
    /// JFIF version.
    pub version: u16,
    /// Horizontal density.
    pub x_density: u16,
    /// Vertical density.
    pub y_density: u16,
    /// Density units.
    pub units: JFIF_Unit,
    /// Thumbnail width.
    pub x_thumbnail: u8,
    /// Thumbnail height.
    pub y_thumbnail: u8,
    /// Whether the thumbnail is grayscale.
    pub greyscale_thumbnail: bool,
    /// Thumbnail bytes.
    pub thumbnail: Vec<u8>,
}

/// Parsed JFXX APP0 segment.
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

/// JFXX extension codes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JFXX_Extension_Code(pub u8);

impl JFXX_Extension_Code {
    /// JPEG thumbnail.
    pub const Thumbnail_JPEG: JFXX_Extension_Code = JFXX_Extension_Code(0x10);
    /// One-byte palette thumbnail.
    pub const Thumbnail_1_Byte_Palette: JFXX_Extension_Code = JFXX_Extension_Code(0x11);
    /// Three-byte RGB thumbnail.
    pub const Thumbnail_3_Byte_RGB: JFXX_Extension_Code = JFXX_Extension_Code(0x13);
}

/// JPEG marker codes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JPEG_Marker(pub u8);

impl JPEG_Marker {
    /// Baseline sequential DCT frame.
    pub const SOF0: JPEG_Marker = JPEG_Marker(0xC0);
    /// Extended sequential DCT frame.
    pub const SOF1: JPEG_Marker = JPEG_Marker(0xC1);
    /// Progressive DCT frame.
    pub const SOF2: JPEG_Marker = JPEG_Marker(0xC2);
    /// Lossless sequential frame.
    pub const SOF3: JPEG_Marker = JPEG_Marker(0xC3);
    /// Differential sequential DCT frame.
    pub const SOF5: JPEG_Marker = JPEG_Marker(0xC5);
    /// Differential progressive DCT frame.
    pub const SOF6: JPEG_Marker = JPEG_Marker(0xC6);
    /// Differential lossless frame.
    pub const SOF7: JPEG_Marker = JPEG_Marker(0xC7);
    /// Extended sequential arithmetic frame.
    pub const SOF9: JPEG_Marker = JPEG_Marker(0xC9);
    /// Progressive arithmetic frame.
    pub const SOF10: JPEG_Marker = JPEG_Marker(0xCA);
    /// Lossless arithmetic frame.
    pub const SOF11: JPEG_Marker = JPEG_Marker(0xCB);
    /// Differential sequential arithmetic frame.
    pub const SOF13: JPEG_Marker = JPEG_Marker(0xCD);
    /// Differential progressive arithmetic frame.
    pub const SOF14: JPEG_Marker = JPEG_Marker(0xCE);
    /// Differential lossless arithmetic frame.
    pub const SOF15: JPEG_Marker = JPEG_Marker(0xCF);
    /// Define Huffman table.
    pub const DHT: JPEG_Marker = JPEG_Marker(0xC4);
    /// JPEG extensions.
    pub const JPG: JPEG_Marker = JPEG_Marker(0xC8);
    /// Define arithmetic coding conditioning.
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
    /// APP0 segment.
    pub const APP0: JPEG_Marker = JPEG_Marker(0xE0);
    /// APP1 segment.
    pub const APP1: JPEG_Marker = JPEG_Marker(0xE1);
    /// APP2 segment.
    pub const APP2: JPEG_Marker = JPEG_Marker(0xE2);
    /// APP3 segment.
    pub const APP3: JPEG_Marker = JPEG_Marker(0xE3);
    /// APP4 segment.
    pub const APP4: JPEG_Marker = JPEG_Marker(0xE4);
    /// APP5 segment.
    pub const APP5: JPEG_Marker = JPEG_Marker(0xE5);
    /// APP6 segment.
    pub const APP6: JPEG_Marker = JPEG_Marker(0xE6);
    /// APP7 segment.
    pub const APP7: JPEG_Marker = JPEG_Marker(0xE7);
    /// APP8 segment.
    pub const APP8: JPEG_Marker = JPEG_Marker(0xE8);
    /// APP9 segment.
    pub const APP9: JPEG_Marker = JPEG_Marker(0xE9);
    /// APP10 segment.
    pub const APP10: JPEG_Marker = JPEG_Marker(0xEA);
    /// APP11 segment.
    pub const APP11: JPEG_Marker = JPEG_Marker(0xEB);
    /// APP12 segment.
    pub const APP12: JPEG_Marker = JPEG_Marker(0xEC);
    /// APP13 segment.
    pub const APP13: JPEG_Marker = JPEG_Marker(0xED);
    /// APP14 segment.
    pub const APP14: JPEG_Marker = JPEG_Marker(0xEE);
    /// APP15 segment.
    pub const APP15: JPEG_Marker = JPEG_Marker(0xEF);
    /// JPG0 extension.
    pub const JPG0: JPEG_Marker = JPEG_Marker(0xF0);
    /// JPG1 extension.
    pub const JPG1: JPEG_Marker = JPEG_Marker(0xF1);
    /// JPG2 extension.
    pub const JPG2: JPEG_Marker = JPEG_Marker(0xF2);
    /// JPG3 extension.
    pub const JPG3: JPEG_Marker = JPEG_Marker(0xF3);
    /// JPG4 extension.
    pub const JPG4: JPEG_Marker = JPEG_Marker(0xF4);
    /// JPG5 extension.
    pub const JPG5: JPEG_Marker = JPEG_Marker(0xF5);
    /// JPG6 extension.
    pub const JPG6: JPEG_Marker = JPEG_Marker(0xF6);
    /// JPG7 extension.
    pub const JPG7: JPEG_Marker = JPEG_Marker(0xF7);
    /// JPG8 extension.
    pub const JPG8: JPEG_Marker = JPEG_Marker(0xF8);
    /// JPG9 extension.
    pub const JPG9: JPEG_Marker = JPEG_Marker(0xF9);
    /// JPG10 extension.
    pub const JPG10: JPEG_Marker = JPEG_Marker(0xFA);
    /// JPG11 extension.
    pub const JPG11: JPEG_Marker = JPEG_Marker(0xFB);
    /// JPG12 extension.
    pub const JPG12: JPEG_Marker = JPEG_Marker(0xFC);
    /// JPG13 extension.
    pub const JPG13: JPEG_Marker = JPEG_Marker(0xFD);
    /// Comment.
    pub const COM: JPEG_Marker = JPEG_Marker(0xFE);
    /// Temporary private use.
    pub const TEM: JPEG_Marker = JPEG_Marker(0x01);
}

/// JPEG metadata.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JPEG_Info {
    /// JFIF APP0 metadata.
    pub jfif_app0: std::option::Option<JFIF_APP0>,
    /// JFXX APP0 metadata.
    pub jfxx_app0: std::option::Option<JFXX_APP0>,
    /// Comment strings.
    pub comments: Vec<String>,
    /// Exif payloads.
    pub exif: Vec<Exif>,
    /// Frame marker type.
    pub frame_type: JPEG_Marker,
    /// JPEG color space.
    pub color_space: JPEG_Color_Space,
}

/// JPEG color spaces.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JPEG_Color_Space(pub u8);

impl JPEG_Color_Space {
    /// Grayscale.
    pub const Gray: JPEG_Color_Space = JPEG_Color_Space(0);
    /// Grayscale with alpha.
    pub const Gray_Alpha: JPEG_Color_Space = JPEG_Color_Space(1);
    /// YCbCr.
    pub const YCbCr: JPEG_Color_Space = JPEG_Color_Space(2);
    /// RGB.
    pub const RGB: JPEG_Color_Space = JPEG_Color_Space(3);
    /// CMYK.
    pub const CMYK: JPEG_Color_Space = JPEG_Color_Space(4);
    /// YCCK.
    pub const YCCK: JPEG_Color_Space = JPEG_Color_Space(5);
}

/// JPEG chroma subsampling modes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JPEG_Subsampling(pub u8);

impl JPEG_Subsampling {
    /// 4:4:4.
    pub const S444: JPEG_Subsampling = JPEG_Subsampling(0);
    /// 4:2:2.
    pub const S422: JPEG_Subsampling = JPEG_Subsampling(1);
    /// 4:2:0.
    pub const S420: JPEG_Subsampling = JPEG_Subsampling(2);
}

/// JPEG save profiles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JPEG_Profile(pub u8);

impl JPEG_Profile {
    /// Baseline profile.
    pub const Baseline: JPEG_Profile = JPEG_Profile(0);
    /// Extended profile.
    pub const Extended: JPEG_Profile = JPEG_Profile(1);
    /// Progressive profile.
    pub const Progressive: JPEG_Profile = JPEG_Profile(2);
    /// Lossless profile.
    pub const Lossless: JPEG_Profile = JPEG_Profile(3);
}

/// JPEG entropy coding modes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JPEG_Entropy_Coding(pub u8);

impl JPEG_Entropy_Coding {
    /// Huffman coding.
    pub const Huffman: JPEG_Entropy_Coding = JPEG_Entropy_Coding(0);
    /// Optimized Huffman coding.
    pub const Huffman_Optimized: JPEG_Entropy_Coding = JPEG_Entropy_Coding(1);
    /// Arithmetic coding.
    pub const Arithmetic: JPEG_Entropy_Coding = JPEG_Entropy_Coding(2);
}

/// JPEG lossless predictors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JPEG_Lossless_Predictor(pub u8);

impl JPEG_Lossless_Predictor {
    /// Left predictor.
    pub const Left: JPEG_Lossless_Predictor = JPEG_Lossless_Predictor(0);
    /// Above predictor.
    pub const Above: JPEG_Lossless_Predictor = JPEG_Lossless_Predictor(1);
    /// Above-left predictor.
    pub const Above_Left: JPEG_Lossless_Predictor = JPEG_Lossless_Predictor(2);
    /// Planar predictor.
    pub const Planar: JPEG_Lossless_Predictor = JPEG_Lossless_Predictor(3);
    /// Left planar predictor.
    pub const Left_Planar: JPEG_Lossless_Predictor = JPEG_Lossless_Predictor(4);
    /// Above planar predictor.
    pub const Above_Planar: JPEG_Lossless_Predictor = JPEG_Lossless_Predictor(5);
    /// Average predictor.
    pub const Average: JPEG_Lossless_Predictor = JPEG_Lossless_Predictor(6);
    /// Best predictor.
    pub const Best: JPEG_Lossless_Predictor = JPEG_Lossless_Predictor(7);
}

/// A JPEG segment.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JPEG_Segment {
    /// Marker code.
    pub marker: JPEG_Marker,
    /// Segment payload.
    pub payload: Vec<u8>,
}

/// Options controlling JPEG saving.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JPEG_Save_Options {
    /// Entropy coding mode.
    pub entropy_coding: JPEG_Entropy_Coding,
    /// Lossless predictor.
    pub lossless_predictor: JPEG_Lossless_Predictor,
    /// Restart interval measured in rows.
    pub restart_interval_rows: u16,
    /// Optional output color space.
    pub color_space: std::option::Option<JPEG_Color_Space>,
    /// Extra segments to write.
    pub extra_segments: Vec<JPEG_Segment>,
}

///
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Channel(pub u8);

impl Channel {
    /// Red channel.
    pub const R: Channel = Channel(1);
    /// Green channel.
    pub const G: Channel = Channel(2);
    /// Blue channel.
    pub const B: Channel = Channel(3);
    /// Alpha channel.
    pub const A: Channel = Channel(4);
}

///
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Alpha_Key {
    /// No keyed alpha.
    #[default]
    None,
    /// Key color for an 8-bit grayscale image.
    GA_Pixel(GA_Pixel),
    /// Key color for an 8-bit RGBA image.
    RGBA_Pixel(RGBA_Pixel),
    /// Key color for a 16-bit grayscale image.
    GA_Pixel_16(GA_Pixel_16),
    /// Key color for a 16-bit RGBA image.
    RGBA_Pixel_16(RGBA_Pixel_16),
}

/// Compression library general errors carried through the image error union.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Compress_General_Error {
    /// No error.
    #[default]
    None = 0,
    /// A referenced file was not found.
    File_Not_Found,
    /// A file could not be opened.
    Cannot_Open_File,
    /// A file was shorter than its framing requires.
    File_Too_Short,
    /// The input ended early.
    Stream_Too_Short,
    /// The output would exceed its limit.
    Output_Too_Short,
    /// The output size differs from the declared size.
    Size_Mismatch,
    /// An unknown compression method was named.
    Unknown_Compression_Method,
    /// A checksum did not match.
    Checksum_Failed,
    /// Options conflict or are out of range.
    Incompatible_Options,
    /// The operation is not implemented.
    Unimplemented,
    /// The operation was canceled.
    Canceled,
    /// An allocation failed.
    Allocation_Failed,
    /// A memory or buffer limit was exceeded.
    Memory_Limit_Exceeded,
}

/// I/O errors carried through the image error union.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Io_Error {
    /// No error.
    #[default]
    None = 0,
    /// The input ended at a clean boundary.
    EOF,
    /// The input ended in the middle of a structure.
    Unexpected_EOF,
    /// Fewer bytes were available than requested.
    Short_Buffer,
    /// A stream buffer was full.
    Buffer_Full,
    /// The destination accepted fewer bytes than requested.
    Short_Write,
    /// The stream was closed.
    Closed,
    /// Reads made no progress.
    No_Progress,
    /// The operation is unsupported.
    Unsupported,
    /// A seek target was out of range.
    Invalid_Offset,
    /// Permission was denied.
    Permission_Denied,
    /// Any other stream failure.
    Unknown,
}

/// Allocator errors carried through the image error union.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Allocator_Error {
    /// No error.
    #[default]
    None = 0,
    /// Out of memory.
    Out_Of_Memory,
    /// An invalid pointer was passed.
    Invalid_Pointer,
    /// An argument was invalid.
    Invalid_Argument,
    /// The operation is not implemented.
    Not_Implemented,
}

/// Any error an image loader or writer can return.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Error {
    /// No error.
    #[default]
    None,
    /// A general image error.
    General(General_Image_Error),
    /// A BMP-specific error.
    BMP(BMP_Error),
    /// A BNG-specific error.
    BNG(BNG_Error),
    /// A Netpbm-specific error.
    Netpbm(Netpbm_Error),
    /// A PNG-specific error.
    PNG(PNG_Error),
    /// A QOI-specific error.
    QOI(QOI_Error),
    /// A JPEG-specific error.
    JPEG(JPEG_Error),
    /// A compression general error.
    Compress_General(Compress_General_Error),
    /// An I/O error.
    Io(Io_Error),
    /// An allocator error.
    Allocator(Allocator_Error),
}

impl Error {
    /// Unsupported option.
    pub const Unsupported_Option: Error = Error::General(General_Image_Error::Unsupported_Option);
    /// Unable to read the input file.
    pub const Unable_To_Read_File: Error = Error::General(General_Image_Error::Unable_To_Read_File);
    /// Unable to write the output file.
    pub const Unable_To_Write_File: Error =
        Error::General(General_Image_Error::Unable_To_Write_File);
    /// Unsupported format.
    pub const Unsupported_Format: Error = Error::General(General_Image_Error::Unsupported_Format);
    /// Invalid signature.
    pub const Invalid_Signature: Error = Error::General(General_Image_Error::Invalid_Signature);
    /// Invalid input image.
    pub const Invalid_Input_Image: Error = Error::General(General_Image_Error::Invalid_Input_Image);
    /// Image dimensions are too large.
    pub const Image_Dimensions_Too_Large: Error =
        Error::General(General_Image_Error::Image_Dimensions_Too_Large);
    /// Invalid image dimensions.
    pub const Invalid_Image_Dimensions: Error =
        Error::General(General_Image_Error::Invalid_Image_Dimensions);
    /// Invalid number of channels.
    pub const Invalid_Number_Of_Channels: Error =
        Error::General(General_Image_Error::Invalid_Number_Of_Channels);
    /// Image does not adhere to the format specification.
    pub const Image_Does_Not_Adhere_to_Spec: Error =
        Error::General(General_Image_Error::Image_Does_Not_Adhere_to_Spec);
    /// Invalid image depth.
    pub const Invalid_Image_Depth: Error = Error::General(General_Image_Error::Invalid_Image_Depth);
    /// Invalid bit depth.
    pub const Invalid_Bit_Depth: Error = Error::General(General_Image_Error::Invalid_Bit_Depth);
    /// Invalid color space.
    pub const Invalid_Color_Space: Error = Error::General(General_Image_Error::Invalid_Color_Space);
    /// Corrupt input.
    pub const Corrupt: Error = Error::General(General_Image_Error::Corrupt);
    /// Invalid output buffer.
    pub const Invalid_Output: Error = Error::General(General_Image_Error::Invalid_Output);
    /// Allocation or resize failure.
    pub const Unable_To_Allocate_Or_Resize: Error =
        Error::General(General_Image_Error::Unable_To_Allocate_Or_Resize);
    /// Invalid BMP file size.
    pub const Invalid_File_Size: Error = Error::BMP(BMP_Error::Invalid_File_Size);
    /// Unsupported BMP version.
    pub const Unsupported_BMP_Version: Error = Error::BMP(BMP_Error::Unsupported_BMP_Version);
    /// Unsupported OS/2 bitmap file.
    pub const Unsupported_OS2_File: Error = Error::BMP(BMP_Error::Unsupported_OS2_File);
    /// Unsupported compression.
    pub const Unsupported_Compression: Error = Error::BMP(BMP_Error::Unsupported_Compression);
    /// Unsupported bits per pixel.
    pub const Unsupported_BPP: Error = Error::BMP(BMP_Error::Unsupported_BPP);
    /// Invalid stride.
    pub const Invalid_Stride: Error = Error::BMP(BMP_Error::Invalid_Stride);
    /// Invalid palette color count.
    pub const Invalid_Color_Count: Error = Error::BMP(BMP_Error::Invalid_Color_Count);
    /// Implausible file size.
    pub const Implausible_File_Size: Error = Error::BMP(BMP_Error::Implausible_File_Size);
    /// Unhandled bitfield version.
    pub const Bitfield_Version_Unhandled: Error = Error::BMP(BMP_Error::Bitfield_Version_Unhandled);
    /// Bitfield total bits exceed BPP.
    pub const Bitfield_Sum_Exceeds_BPP: Error = Error::BMP(BMP_Error::Bitfield_Sum_Exceeds_BPP);
    /// Bitfield masks overlap.
    pub const Bitfield_Overlapped: Error = Error::BMP(BMP_Error::Bitfield_Overlapped);
    /// Unsupported BNG version.
    pub const Unsupported_Version: Error = Error::BNG(BNG_Error::Unsupported_Version);
    /// BNG body length exceeds input.
    pub const Body_Length_Exceeds_Input: Error = Error::BNG(BNG_Error::Body_Length_Exceeds_Input);
    /// BNG raw body length invalid.
    pub const Invalid_Raw_Body_Length: Error = Error::BNG(BNG_Error::Invalid_Raw_Body_Length);
    /// BNG invalid zero run.
    pub const Invalid_Zero_Run: Error = Error::BNG(BNG_Error::Invalid_Zero_Run);
    /// BNG body ends too early.
    pub const Body_Ends_Too_Early: Error = Error::BNG(BNG_Error::Body_Ends_Too_Early);
    /// Invalid Netpbm header token character.
    pub const Invalid_Header_Token_Character: Error =
        Error::Netpbm(Netpbm_Error::Invalid_Header_Token_Character);
    /// Incomplete Netpbm header.
    pub const Incomplete_Header: Error = Error::Netpbm(Netpbm_Error::Incomplete_Header);
    /// Invalid Netpbm header value.
    pub const Invalid_Header_Value: Error = Error::Netpbm(Netpbm_Error::Invalid_Header_Value);
    /// Duplicate Netpbm header field.
    pub const Duplicate_Header_Field: Error = Error::Netpbm(Netpbm_Error::Duplicate_Header_Field);
    /// Netpbm buffer too small.
    pub const Buffer_Too_Small: Error = Error::Netpbm(Netpbm_Error::Buffer_Too_Small);
    /// Invalid Netpbm ASCII token.
    pub const Invalid_Buffer_ASCII_Token: Error =
        Error::Netpbm(Netpbm_Error::Invalid_Buffer_ASCII_Token);
    /// Invalid Netpbm buffer value.
    pub const Invalid_Buffer_Value: Error = Error::Netpbm(Netpbm_Error::Invalid_Buffer_Value);
    /// Invalid Netpbm format.
    pub const Invalid_Format: Error = Error::Netpbm(Netpbm_Error::Invalid_Format);
    /// Missing or corrupt QOI trailer.
    pub const Missing_Or_Corrupt_Trailer: Error = Error::QOI(QOI_Error::Missing_Or_Corrupt_Trailer);
    /// PNG post-processing error.
    pub const Post_Processing_Error: Error = Error::PNG(PNG_Error::Post_Processing_Error);
    /// Compression checksum failed.
    pub const Checksum_Failed: Error =
        Error::Compress_General(Compress_General_Error::Checksum_Failed);
    /// Incompatible compression or image options.
    pub const Incompatible_Options: Error =
        Error::Compress_General(Compress_General_Error::Incompatible_Options);
    /// Short read or write buffer.
    pub const Short_Buffer: Error = Error::Io(Io_Error::Short_Buffer);
    /// Unexpected end of input.
    pub const Unexpected_EOF: Error = Error::Io(Io_Error::Unexpected_EOF);
    /// Out of memory.
    pub const Out_Of_Memory: Error = Error::Allocator(Allocator_Error::Out_Of_Memory);
}

///
pub fn normalize_options(options: Options) -> Result<Options, Error> {
    if options.alpha_add_if_missing && options.alpha_drop_if_present {
        return Err(Error::Incompatible_Options);
    }
    let mut normalized = options;
    if normalized.info {
        normalized.return_metadata = true;
        normalized.do_not_decompress_image = true;
        normalized.info = false;
    }
    if normalized.return_header && normalized.return_metadata {
        normalized.return_header = false;
    }
    if normalized.do_not_expand_channels {
        normalized.do_not_expand_grayscale = true;
        normalized.do_not_expand_indexed = true;
    }
    return Ok(normalized);
}

/// Computes the byte size of an image buffer.
pub fn compute_buffer_size(
    width: isize,
    height: isize,
    channels: isize,
    depth: isize,
    extra_row_bytes: isize,
) -> isize {
    let row_bits = (channels as i64) * (width as i64) * (depth as i64);
    let row_bytes = ((row_bits + 7) >> 3) + (extra_row_bytes as i64);
    return (row_bytes * (height as i64)) as isize;
}

/// Returns true when dimensions are invalidly negative or exceed the limit.
pub fn dimensions_too_large(width: isize, height: isize) -> bool {
    let w = width as u64;
    let h = height as u64;
    return w > MAX_DIMENSIONS || h > MAX_DIMENSIONS || w.wrapping_mul(h) > MAX_DIMENSIONS;
}

/// Returns true when the image has 1 or 2 channels, depth 8 or 16, and a consistent pixel buffer.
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
    let bytes_expected = compute_buffer_size(img.width, img.height, img.channels, img.depth, 0);
    if bytes_expected == 0 || bytes_expected != img.pixels.len() as isize {
        return false;
    }
    return true;
}

/// Returns true when the image has 3 or 4 channels, depth 8 or 16, and a consistent pixel buffer.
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
    let bytes_expected = compute_buffer_size(img.width, img.height, img.channels, img.depth, 0);
    if bytes_expected == 0 || bytes_expected != img.pixels.len() as isize {
        return false;
    }
    return true;
}

/// Returns true when the image has 1..=4 channels, depth 8 or 16, and a consistent pixel buffer.
pub fn is_valid_image(img: &Image) -> bool {
    return is_valid_color_image(img) || is_valid_grayscale_image(img);
}

/// Blends one 8-bit channel: `(fg * alpha + bg * (255 - alpha) + 127) / 255`.
pub fn blend_single_channel_u8(fg: u8, alpha: u8, bg: u8) -> u8 {
    let t = (fg as u32) * (alpha as u32) + (bg as u32) * (255u32 - alpha as u32) + 128u32;
    return ((t + (t >> 8)) >> 8) as u8;
}

/// Blends one 16-bit channel: `(fg * alpha + bg * (65535 - alpha) + 32767) / 65535`.
pub fn blend_single_channel_u16(fg: u16, alpha: u16, bg: u16) -> u16 {
    let t = (fg as u64) * (alpha as u64) + (bg as u64) * (65535u64 - alpha as u64) + 32768u64;
    return ((t + (t >> 16)) >> 16) as u16;
}

/// Blends two 8-bit RGB pixels; the result keeps the foreground alpha.
pub fn blend_pixel_u8(fg: RGB_Pixel, alpha: u8, bg: RGB_Pixel) -> RGB_Pixel {
    return RGB_Pixel {
        r: blend_single_channel_u8(fg.r, alpha, bg.r),
        g: blend_single_channel_u8(fg.g, alpha, bg.g),
        b: blend_single_channel_u8(fg.b, alpha, bg.b),
    };
}

/// Blends two 8-bit RGBA pixels; the result keeps the foreground alpha.
pub fn blend_pixel_rgba_u8(fg: RGBA_Pixel, alpha: u8, bg: RGBA_Pixel) -> RGBA_Pixel {
    return RGBA_Pixel {
        r: blend_single_channel_u8(fg.r, alpha, bg.r),
        g: blend_single_channel_u8(fg.g, alpha, bg.g),
        b: blend_single_channel_u8(fg.b, alpha, bg.b),
        a: 255,
    };
}

/// Blends two 16-bit RGB pixels; the result keeps the foreground alpha.
pub fn blend_pixel_u16(fg: RGB_Pixel_16, alpha: u16, bg: RGB_Pixel_16) -> RGB_Pixel_16 {
    return RGB_Pixel_16 {
        r: blend_single_channel_u16(fg.r, alpha, bg.r),
        g: blend_single_channel_u16(fg.g, alpha, bg.g),
        b: blend_single_channel_u16(fg.b, alpha, bg.b),
    };
}

/// Blends two 16-bit RGBA pixels; the result keeps the foreground alpha.
pub fn blend_pixel_rgba_u16(fg: RGBA_Pixel_16, alpha: u16, bg: RGBA_Pixel_16) -> RGBA_Pixel_16 {
    return RGBA_Pixel_16 {
        r: blend_single_channel_u16(fg.r, alpha, bg.r),
        g: blend_single_channel_u16(fg.g, alpha, bg.g),
        b: blend_single_channel_u16(fg.b, alpha, bg.b),
        a: 65535,
    };
}

/// Reads a native-endian 16-bit sample from a byte buffer.
pub fn read_u16_ne(bytes: &[u8], offset: usize) -> u16 {
    return u16::from_ne_bytes([bytes[offset], bytes[offset + 1]]);
}

/// Writes a native-endian 16-bit sample into a byte buffer.
pub fn write_u16_ne(bytes: &mut [u8], offset: usize, value: u16) {
    let pair = value.to_ne_bytes();
    bytes[offset] = pair[0];
    bytes[offset + 1] = pair[1];
    return;
}

/// Adds an alpha channel if missing, in place.
pub fn alpha_add_if_missing(img: &mut Image, alpha_key: Alpha_Key) -> bool {
    if !is_valid_image(img) {
        return false;
    }
    if img.channels == 2 || img.channels == 4 {
        return true;
    }
    let channels = img.channels + 1;
    let bytes_wanted = compute_buffer_size(img.width, img.height, channels, img.depth, 0);
    if bytes_wanted < 0 {
        return false;
    }
    let mut out = vec![0u8; bytes_wanted as usize];
    let pixel_count = (img.width * img.height) as usize;
    if img.depth == 8 {
        if channels == 2 {
            match alpha_key {
                Alpha_Key::GA_Pixel(key) => {
                    for i in 0..pixel_count {
                        let r = img.pixels[i];
                        if r == key.r {
                            out[i * 2] = 0;
                            out[i * 2 + 1] = key.g;
                        } else {
                            out[i * 2] = r;
                            out[i * 2 + 1] = 255;
                        }
                    }
                }
                Alpha_Key::None
                | Alpha_Key::RGBA_Pixel(_)
                | Alpha_Key::GA_Pixel_16(_)
                | Alpha_Key::RGBA_Pixel_16(_) => {
                    for i in 0..pixel_count {
                        out[i * 2] = img.pixels[i];
                        out[i * 2 + 1] = 255;
                    }
                }
            }
        } else {
            match alpha_key {
                Alpha_Key::RGBA_Pixel(key) => {
                    for i in 0..pixel_count {
                        let r = img.pixels[i * 3];
                        let g = img.pixels[i * 3 + 1];
                        let b = img.pixels[i * 3 + 2];
                        if r == key.r && g == key.g && b == key.b {
                            out[i * 4] = 0;
                            out[i * 4 + 1] = 0;
                            out[i * 4 + 2] = 0;
                            out[i * 4 + 3] = key.a;
                        } else {
                            out[i * 4] = r;
                            out[i * 4 + 1] = g;
                            out[i * 4 + 2] = b;
                            out[i * 4 + 3] = 255;
                        }
                    }
                }
                Alpha_Key::None
                | Alpha_Key::GA_Pixel(_)
                | Alpha_Key::GA_Pixel_16(_)
                | Alpha_Key::RGBA_Pixel_16(_) => {
                    for i in 0..pixel_count {
                        out[i * 4] = img.pixels[i * 3];
                        out[i * 4 + 1] = img.pixels[i * 3 + 1];
                        out[i * 4 + 2] = img.pixels[i * 3 + 2];
                        out[i * 4 + 3] = 255;
                    }
                }
            }
        }
    } else {
        if channels == 2 {
            match alpha_key {
                Alpha_Key::GA_Pixel_16(key) => {
                    for i in 0..pixel_count {
                        let r = read_u16_ne(&img.pixels, i * 2);
                        if r == key.r {
                            write_u16_ne(&mut out, i * 4, 0);
                            write_u16_ne(&mut out, i * 4 + 2, key.g);
                        } else {
                            write_u16_ne(&mut out, i * 4, r);
                            write_u16_ne(&mut out, i * 4 + 2, 65535);
                        }
                    }
                }
                Alpha_Key::None
                | Alpha_Key::GA_Pixel(_)
                | Alpha_Key::RGBA_Pixel(_)
                | Alpha_Key::RGBA_Pixel_16(_) => {
                    for i in 0..pixel_count {
                        let r = read_u16_ne(&img.pixels, i * 2);
                        write_u16_ne(&mut out, i * 4, r);
                        write_u16_ne(&mut out, i * 4 + 2, 65535);
                    }
                }
            }
        } else {
            match alpha_key {
                Alpha_Key::RGBA_Pixel_16(key) => {
                    for i in 0..pixel_count {
                        let r = read_u16_ne(&img.pixels, i * 6);
                        let g = read_u16_ne(&img.pixels, i * 6 + 2);
                        let b = read_u16_ne(&img.pixels, i * 6 + 4);
                        if r == key.r && g == key.g && b == key.b {
                            write_u16_ne(&mut out, i * 8, 0);
                            write_u16_ne(&mut out, i * 8 + 2, 0);
                            write_u16_ne(&mut out, i * 8 + 4, 0);
                            write_u16_ne(&mut out, i * 8 + 6, key.a);
                        } else {
                            write_u16_ne(&mut out, i * 8, r);
                            write_u16_ne(&mut out, i * 8 + 2, g);
                            write_u16_ne(&mut out, i * 8 + 4, b);
                            write_u16_ne(&mut out, i * 8 + 6, 65535);
                        }
                    }
                }
                Alpha_Key::None
                | Alpha_Key::GA_Pixel(_)
                | Alpha_Key::GA_Pixel_16(_)
                | Alpha_Key::RGBA_Pixel(_) => {
                    for i in 0..pixel_count {
                        write_u16_ne(&mut out, i * 8, read_u16_ne(&img.pixels, i * 6));
                        write_u16_ne(&mut out, i * 8 + 2, read_u16_ne(&img.pixels, i * 6 + 2));
                        write_u16_ne(&mut out, i * 8 + 4, read_u16_ne(&img.pixels, i * 6 + 4));
                        write_u16_ne(&mut out, i * 8 + 6, 65535);
                    }
                }
            }
        }
    }
    img.pixels = out;
    img.channels = channels;
    return true;
}

///
pub fn alpha_apply_keyed_alpha(img: &mut Image, alpha_key: Alpha_Key) -> bool {
    return alpha_add_if_missing(img, alpha_key);
}

/// Drops the alpha channel if present, in place.
pub fn alpha_drop_if_present(img: &mut Image, options: Options, alpha_key: Alpha_Key) -> bool {
    if !is_valid_image(img) {
        return false;
    }
    let mut will_it_blend = false;
    let mut bg16 = RGB_Pixel_16::default();
    match img.background {
        Some(value) => {
            bg16 = value;
            will_it_blend = options.blend_background;
        }
        None => {}
    }
    let keyed = match alpha_key {
        Alpha_Key::GA_Pixel(_) => img.channels == 1 && img.depth == 8,
        Alpha_Key::RGBA_Pixel(_) => img.channels == 3 && img.depth == 8,
        Alpha_Key::GA_Pixel_16(_) => img.channels == 1 && img.depth == 16,
        Alpha_Key::RGBA_Pixel_16(_) => img.channels == 3 && img.depth == 16,
        Alpha_Key::None => false,
    };
    if img.channels == 1 || img.channels == 3 {
        if !(will_it_blend && keyed) {
            return true;
        }
    }
    let channels = if img.channels < 3 { 1 } else { 3 };
    let bytes_wanted = compute_buffer_size(img.width, img.height, channels, img.depth, 0);
    if bytes_wanted < 0 {
        return false;
    }
    let pixel_count = (img.width * img.height) as usize;
    let mut out = vec![0u8; bytes_wanted as usize];
    if img.depth == 8 {
        let bg8 = RGB_Pixel {
            r: (bg16.r >> 8) as u8,
            g: (bg16.g >> 8) as u8,
            b: (bg16.b >> 8) as u8,
        };
        if img.channels == 1 {
            match alpha_key {
                Alpha_Key::GA_Pixel(key) => {
                    for i in 0..pixel_count {
                        if img.pixels[i] == key.r {
                            img.pixels[i] = bg8.r;
                        }
                    }
                }
                Alpha_Key::None
                | Alpha_Key::RGBA_Pixel(_)
                | Alpha_Key::GA_Pixel_16(_)
                | Alpha_Key::RGBA_Pixel_16(_) => {}
            }
        } else if img.channels == 2 {
            for i in 0..pixel_count {
                let r = img.pixels[i * 2];
                let a = img.pixels[i * 2 + 1];
                if will_it_blend {
                    out[i] = blend_single_channel_u8(r, a, bg8.r);
                } else if options.alpha_premultiply {
                    out[i] = blend_single_channel_u8(r, a, 0);
                } else {
                    out[i] = r;
                }
            }
        } else if img.channels == 3 {
            match alpha_key {
                Alpha_Key::RGBA_Pixel(key) => {
                    for i in 0..pixel_count {
                        let r = img.pixels[i * 3];
                        let g = img.pixels[i * 3 + 1];
                        let b = img.pixels[i * 3 + 2];
                        if r == key.r && g == key.g && b == key.b {
                            img.pixels[i * 3] = bg8.r;
                            img.pixels[i * 3 + 1] = bg8.g;
                            img.pixels[i * 3 + 2] = bg8.b;
                        }
                    }
                }
                Alpha_Key::None
                | Alpha_Key::GA_Pixel(_)
                | Alpha_Key::GA_Pixel_16(_)
                | Alpha_Key::RGBA_Pixel_16(_) => {}
            }
        } else {
            for i in 0..pixel_count {
                let r = img.pixels[i * 4];
                let g = img.pixels[i * 4 + 1];
                let b = img.pixels[i * 4 + 2];
                let a = img.pixels[i * 4 + 3];
                if will_it_blend {
                    out[i * 3] = blend_single_channel_u8(r, a, bg8.r);
                    out[i * 3 + 1] = blend_single_channel_u8(g, a, bg8.g);
                    out[i * 3 + 2] = blend_single_channel_u8(b, a, bg8.b);
                } else if options.alpha_premultiply {
                    out[i * 3] = blend_single_channel_u8(r, a, 0);
                    out[i * 3 + 1] = blend_single_channel_u8(g, a, 0);
                    out[i * 3 + 2] = blend_single_channel_u8(b, a, 0);
                } else {
                    out[i * 3] = r;
                    out[i * 3 + 1] = g;
                    out[i * 3 + 2] = b;
                }
            }
        }
    } else if img.channels == 1 {
        match alpha_key {
            Alpha_Key::GA_Pixel_16(key) => {
                for i in 0..pixel_count {
                    let r = read_u16_ne(&img.pixels, i * 2);
                    if r == key.r {
                        write_u16_ne(&mut img.pixels, i * 2, bg16.r);
                    }
                }
            }
            Alpha_Key::None
            | Alpha_Key::GA_Pixel(_)
            | Alpha_Key::RGBA_Pixel(_)
            | Alpha_Key::RGBA_Pixel_16(_) => {}
        }
    } else if img.channels == 2 {
        for i in 0..pixel_count {
            let r = read_u16_ne(&img.pixels, i * 4);
            let a = read_u16_ne(&img.pixels, i * 4 + 2);
            let value;
            if will_it_blend {
                value = blend_single_channel_u16(r, a, bg16.r);
            } else if options.alpha_premultiply {
                value = blend_single_channel_u16(r, a, 0);
            } else {
                value = r;
            }
            write_u16_ne(&mut out, i * 2, value);
        }
    } else if img.channels == 3 {
        match alpha_key {
            Alpha_Key::RGBA_Pixel_16(key) => {
                for i in 0..pixel_count {
                    let r = read_u16_ne(&img.pixels, i * 6);
                    let g = read_u16_ne(&img.pixels, i * 6 + 2);
                    let b = read_u16_ne(&img.pixels, i * 6 + 4);
                    if r == key.r && g == key.g && b == key.b {
                        write_u16_ne(&mut img.pixels, i * 6, bg16.r);
                        write_u16_ne(&mut img.pixels, i * 6 + 2, bg16.g);
                        write_u16_ne(&mut img.pixels, i * 6 + 4, bg16.b);
                    }
                }
            }
            Alpha_Key::None
            | Alpha_Key::GA_Pixel(_)
            | Alpha_Key::GA_Pixel_16(_)
            | Alpha_Key::RGBA_Pixel(_) => {}
        }
    } else {
        for i in 0..pixel_count {
            let r = read_u16_ne(&img.pixels, i * 8);
            let g = read_u16_ne(&img.pixels, i * 8 + 2);
            let b = read_u16_ne(&img.pixels, i * 8 + 4);
            let a = read_u16_ne(&img.pixels, i * 8 + 6);
            if will_it_blend {
                write_u16_ne(&mut out, i * 6, blend_single_channel_u16(r, a, bg16.r));
                write_u16_ne(&mut out, i * 6 + 2, blend_single_channel_u16(g, a, bg16.g));
                write_u16_ne(&mut out, i * 6 + 4, blend_single_channel_u16(b, a, bg16.b));
            } else if options.alpha_premultiply {
                write_u16_ne(&mut out, i * 6, blend_single_channel_u16(r, a, 0));
                write_u16_ne(&mut out, i * 6 + 2, blend_single_channel_u16(g, a, 0));
                write_u16_ne(&mut out, i * 6 + 4, blend_single_channel_u16(b, a, 0));
            } else {
                write_u16_ne(&mut out, i * 6, r);
                write_u16_ne(&mut out, i * 6 + 2, g);
                write_u16_ne(&mut out, i * 6 + 4, b);
            }
        }
    }
    if channels != img.channels {
        let wanted = bytes_wanted as usize;
        img.pixels[0..wanted].copy_from_slice(&out[0..wanted]);
        img.pixels.truncate(wanted);
        img.channels = channels;
    }
    return true;
}

/// Blends the image against its stored background color.
pub fn blend_background(img: &mut Image, alpha_key: Alpha_Key) -> bool {
    if !is_valid_image(img) {
        return false;
    }
    let bg16 = match img.background {
        Some(value) => value,
        None => return true,
    };
    let pixel_count = (img.width * img.height) as usize;
    if img.depth == 8 {
        let bg8 = RGB_Pixel {
            r: (bg16.r >> 8) as u8,
            g: (bg16.g >> 8) as u8,
            b: (bg16.b >> 8) as u8,
        };
        if img.channels == 1 {
            match alpha_key {
                Alpha_Key::GA_Pixel(key) => {
                    for i in 0..pixel_count {
                        if img.pixels[i] == key.r {
                            img.pixels[i] = bg8.r;
                        }
                    }
                }
                Alpha_Key::None
                | Alpha_Key::RGBA_Pixel(_)
                | Alpha_Key::GA_Pixel_16(_)
                | Alpha_Key::RGBA_Pixel_16(_) => {}
            }
        } else if img.channels == 2 {
            for i in 0..pixel_count {
                let r = img.pixels[i * 2];
                let a = img.pixels[i * 2 + 1];
                img.pixels[i * 2] = blend_single_channel_u8(r, a, bg8.r);
                img.pixels[i * 2 + 1] = 255;
            }
        } else if img.channels == 3 {
            match alpha_key {
                Alpha_Key::RGBA_Pixel(key) => {
                    for i in 0..pixel_count {
                        let r = img.pixels[i * 3];
                        let g = img.pixels[i * 3 + 1];
                        let b = img.pixels[i * 3 + 2];
                        if r == key.r && g == key.g && b == key.b {
                            img.pixels[i * 3] = bg8.r;
                            img.pixels[i * 3 + 1] = bg8.g;
                            img.pixels[i * 3 + 2] = bg8.b;
                        }
                    }
                }
                Alpha_Key::None
                | Alpha_Key::GA_Pixel(_)
                | Alpha_Key::GA_Pixel_16(_)
                | Alpha_Key::RGBA_Pixel_16(_) => {}
            }
        } else {
            for i in 0..pixel_count {
                let r = img.pixels[i * 4];
                let g = img.pixels[i * 4 + 1];
                let b = img.pixels[i * 4 + 2];
                let a = img.pixels[i * 4 + 3];
                img.pixels[i * 4] = blend_single_channel_u8(r, a, bg8.r);
                img.pixels[i * 4 + 1] = blend_single_channel_u8(g, a, bg8.g);
                img.pixels[i * 4 + 2] = blend_single_channel_u8(b, a, bg8.b);
                img.pixels[i * 4 + 3] = 255;
            }
        }
    } else if img.channels == 1 {
        match alpha_key {
            Alpha_Key::GA_Pixel_16(key) => {
                for i in 0..pixel_count {
                    let r = read_u16_ne(&img.pixels, i * 2);
                    if r == key.r {
                        write_u16_ne(&mut img.pixels, i * 2, bg16.r);
                    }
                }
            }
            Alpha_Key::None
            | Alpha_Key::GA_Pixel(_)
            | Alpha_Key::RGBA_Pixel(_)
            | Alpha_Key::RGBA_Pixel_16(_) => {}
        }
    } else if img.channels == 2 {
        for i in 0..pixel_count {
            let r = read_u16_ne(&img.pixels, i * 4);
            let a = read_u16_ne(&img.pixels, i * 4 + 2);
            write_u16_ne(
                &mut img.pixels,
                i * 4,
                blend_single_channel_u16(r, a, bg16.r),
            );
            write_u16_ne(&mut img.pixels, i * 4 + 2, 65535);
        }
    } else if img.channels == 3 {
        match alpha_key {
            Alpha_Key::RGBA_Pixel_16(key) => {
                for i in 0..pixel_count {
                    let r = read_u16_ne(&img.pixels, i * 6);
                    let g = read_u16_ne(&img.pixels, i * 6 + 2);
                    let b = read_u16_ne(&img.pixels, i * 6 + 4);
                    if r == key.r && g == key.g && b == key.b {
                        write_u16_ne(&mut img.pixels, i * 6, bg16.r);
                        write_u16_ne(&mut img.pixels, i * 6 + 2, bg16.g);
                        write_u16_ne(&mut img.pixels, i * 6 + 4, bg16.b);
                    }
                }
            }
            Alpha_Key::None
            | Alpha_Key::GA_Pixel(_)
            | Alpha_Key::GA_Pixel_16(_)
            | Alpha_Key::RGBA_Pixel(_) => {}
        }
    } else {
        for i in 0..pixel_count {
            let r = read_u16_ne(&img.pixels, i * 8);
            let g = read_u16_ne(&img.pixels, i * 8 + 2);
            let b = read_u16_ne(&img.pixels, i * 8 + 4);
            let a = read_u16_ne(&img.pixels, i * 8 + 6);
            write_u16_ne(
                &mut img.pixels,
                i * 8,
                blend_single_channel_u16(r, a, bg16.r),
            );
            write_u16_ne(
                &mut img.pixels,
                i * 8 + 2,
                blend_single_channel_u16(g, a, bg16.g),
            );
            write_u16_ne(
                &mut img.pixels,
                i * 8 + 4,
                blend_single_channel_u16(b, a, bg16.b),
            );
            write_u16_ne(&mut img.pixels, i * 8 + 6, 65535);
        }
    }
    return true;
}

/// Multiplies the color channels of an image by its alpha channel.
pub fn premultiply_alpha(img: &mut Image) -> bool {
    if !is_valid_image(img) {
        return false;
    }
    let pixel_count = (img.width * img.height) as usize;
    if img.channels == 2 && img.depth == 8 {
        for i in 0..pixel_count {
            let r = img.pixels[i * 2];
            let a = img.pixels[i * 2 + 1];
            img.pixels[i * 2] = blend_single_channel_u8(r, a, 0);
        }
        return true;
    }
    if img.channels == 2 && img.depth == 16 {
        for i in 0..pixel_count {
            let r = read_u16_ne(&img.pixels, i * 4);
            let a = read_u16_ne(&img.pixels, i * 4 + 2);
            write_u16_ne(&mut img.pixels, i * 4, blend_single_channel_u16(r, a, 0));
        }
        return true;
    }
    if img.channels == 4 && img.depth == 8 {
        for i in 0..pixel_count {
            let r = img.pixels[i * 4];
            let g = img.pixels[i * 4 + 1];
            let b = img.pixels[i * 4 + 2];
            let a = img.pixels[i * 4 + 3];
            img.pixels[i * 4] = blend_single_channel_u8(r, a, 0);
            img.pixels[i * 4 + 1] = blend_single_channel_u8(g, a, 0);
            img.pixels[i * 4 + 2] = blend_single_channel_u8(b, a, 0);
        }
        return true;
    }
    if img.channels == 4 && img.depth == 16 {
        for i in 0..pixel_count {
            let r = read_u16_ne(&img.pixels, i * 8);
            let g = read_u16_ne(&img.pixels, i * 8 + 2);
            let b = read_u16_ne(&img.pixels, i * 8 + 4);
            let a = read_u16_ne(&img.pixels, i * 8 + 6);
            write_u16_ne(&mut img.pixels, i * 8, blend_single_channel_u16(r, a, 0));
            write_u16_ne(
                &mut img.pixels,
                i * 8 + 2,
                blend_single_channel_u16(g, a, 0),
            );
            write_u16_ne(
                &mut img.pixels,
                i * 8 + 4,
                blend_single_channel_u16(b, a, 0),
            );
        }
        return true;
    }
    return false;
}

/// Expands grayscale images to RGB or grayscale+alpha to RGBA.
pub fn expand_grayscale(img: &mut Image) -> bool {
    if !is_valid_grayscale_image(img) {
        return false;
    }
    let channels = img.channels + 2;
    let bytes_wanted = compute_buffer_size(img.width, img.height, channels, img.depth, 0);
    if bytes_wanted < 0 {
        return false;
    }
    let pixel_count = (img.width * img.height) as usize;
    let mut out = vec![0u8; bytes_wanted as usize];
    if img.depth == 8 {
        if img.channels == 1 {
            for i in 0..pixel_count {
                let v = img.pixels[i];
                out[i * 3] = v;
                out[i * 3 + 1] = v;
                out[i * 3 + 2] = v;
            }
        } else {
            for i in 0..pixel_count {
                let v = img.pixels[i * 2];
                let a = img.pixels[i * 2 + 1];
                out[i * 4] = v;
                out[i * 4 + 1] = v;
                out[i * 4 + 2] = v;
                out[i * 4 + 3] = a;
            }
        }
    } else if img.channels == 1 {
        for i in 0..pixel_count {
            let v = read_u16_ne(&img.pixels, i * 2);
            write_u16_ne(&mut out, i * 6, v);
            write_u16_ne(&mut out, i * 6 + 2, v);
            write_u16_ne(&mut out, i * 6 + 4, v);
        }
    } else {
        for i in 0..pixel_count {
            let v = read_u16_ne(&img.pixels, i * 4);
            let a = read_u16_ne(&img.pixels, i * 4 + 2);
            write_u16_ne(&mut out, i * 8, v);
            write_u16_ne(&mut out, i * 8 + 2, v);
            write_u16_ne(&mut out, i * 8 + 4, v);
            write_u16_ne(&mut out, i * 8 + 6, a);
        }
    }
    img.pixels = out;
    img.channels = channels;
    return true;
}

/// Applies an RGB palette to an 8-bit single-channel image in place.
pub fn apply_palette_rgb(img: &mut Image, palette: &[RGB_Pixel; 256]) -> bool {
    if img.channels != 1 || img.depth != 8 || !is_valid_grayscale_image(img) {
        return false;
    }
    let bytes_wanted = compute_buffer_size(img.width, img.height, 3, 8, 0);
    if bytes_wanted < 0 {
        return false;
    }
    let pixel_count = (img.width * img.height) as usize;
    let mut out = vec![0u8; bytes_wanted as usize];
    for i in 0..pixel_count {
        let p = palette[img.pixels[i] as usize];
        out[i * 3] = p.r;
        out[i * 3 + 1] = p.g;
        out[i * 3 + 2] = p.b;
    }
    img.pixels = out;
    img.channels = 3;
    return true;
}

/// Applies an RGBA palette to an 8-bit single-channel image in place.
pub fn apply_palette_rgba(img: &mut Image, palette: &[RGBA_Pixel; 256]) -> bool {
    if img.channels != 1 || img.depth != 8 || !is_valid_grayscale_image(img) {
        return false;
    }
    let bytes_wanted = compute_buffer_size(img.width, img.height, 4, 8, 0);
    if bytes_wanted < 0 {
        return false;
    }
    let pixel_count = (img.width * img.height) as usize;
    let mut out = vec![0u8; bytes_wanted as usize];
    for i in 0..pixel_count {
        let p = palette[img.pixels[i] as usize];
        out[i * 4] = p.r;
        out[i * 4 + 1] = p.g;
        out[i * 4 + 2] = p.b;
        out[i * 4 + 3] = p.a;
    }
    img.pixels = out;
    img.channels = 4;
    return true;
}

/// Image file types recognized by the library.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Which_File_Type {
    /// Unknown format.
    #[default]
    Unknown,
    /// Windows bitmap.
    BMP,
    /// BNG format.
    BNG,
    /// AT&T DjVu.
    DjVu,
    /// OpenEXR.
    EXR,
    /// FLIF.
    FLIF,
    /// GIF.
    GIF,
    /// Radiance RGBE HDR.
    HDR,
    /// Apple Icon Image.
    ICNS,
    /// JPEG.
    JPEG,
    /// JPEG 2000.
    JPEG_2000,
    /// JPEG XL.
    JPEG_XL,
    /// Netpbm family.
    NetPBM,
    /// Softimage PIC.
    PIC,
    /// PNG.
    PNG,
    /// Photoshop PSD.
    PSD,
    /// Quite OK Image.
    QOI,
    /// Silicon Graphics RGB.
    SGI_RGB,
    /// Sun raster.
    Sun_Rast,
    /// Targa.
    TGA,
    /// TIFF.
    TIFF,
    /// WebP.
    WebP,
    /// X bitmap.
    XBM,
}
