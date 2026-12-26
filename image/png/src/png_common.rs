//! PNG constants, types and chunk validation shared by the reader and writer.

use std::string::String;
use std::vec::Vec;

use crate::common::{Deflate_Level, Strategy};
use crate::compress;
use crate::image::{
    self, Chunk, PNG_Chunk_Type, PNG_Color_Type, PNG_Interlace_Method, PNG_IHDR, PNG_IHDR_SIZE,
};

/// Default maximum `IDAT` payload size: 8k x 8k x 16-bit plus filter bytes.
pub const MAX_IDAT_DEFAULT: usize = (8192 * 8192 * 2) + 8192;
/// Largest PNG `IDAT` supported by the format: 65535 x 65535 x 2 + filter bytes.
pub const MAX_IDAT_LIMIT: usize = (65535 * 65535 * 2) + 65535;
/// Configured maximum `IDAT` payload size.
pub const MAX_IDAT_SIZE: usize = if MAX_IDAT_DEFAULT < MAX_IDAT_LIMIT {
    MAX_IDAT_DEFAULT
} else {
    MAX_IDAT_LIMIT
};
/// Default maximum variable ancillary chunk size (16 MiB).
pub const MAX_CHUNK_SIZE: usize = 16_777_216;
/// Default Deflate compression level used when saving PNG files.
pub const DEFAULT_LEVEL: Deflate_Level = Deflate_Level::Level_5;
/// Offset of the colour-space signature inside an ICC profile.
pub(crate) const ICC_COLOR_SPACE_OFFSET: usize = 16;
/// Conversion factor from pixels per metre to dots per inch.
pub const INCHES_PER_METER: f32 = 1000.0 / 25.4;

/// The PNG 8-byte signature.
pub const PNG_SIGNATURE_BYTES: [u8; 8] = [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n'];

///
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signature {
    /// The standard PNG signature.
    PNG,
}

impl Signature {
    /// Returns the eight signature bytes.
    pub fn bytes(self) -> [u8; 8] {
        return PNG_SIGNATURE_BYTES;
    }
}

/// Unified error type for this standalone PNG crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// No error.
    None,
    /// An option is not supported.
    Unsupported_Option,
    /// A file could not be read.
    Unable_To_Read_File,
    /// A file could not be written.
    Unable_To_Write_File,
    /// The format is unsupported.
    Unsupported_Format,
    /// The file signature did not match.
    Invalid_Signature,
    /// The caller supplied an invalid image.
    Invalid_Input_Image,
    /// The dimensions exceed the pixel limit.
    Image_Dimensions_Too_Large,
    /// The dimensions are zero, negative, or too large.
    Invalid_Image_Dimensions,
    /// The channel count is outside 1..=4.
    Invalid_Number_Of_Channels,
    /// The input does not adhere to the specification.
    Image_Does_Not_Adhere_to_Spec,
    /// The image depth is unsupported.
    Invalid_Image_Depth,
    /// The bit depth is unsupported.
    Invalid_Bit_Depth,
    /// The colour space is unsupported.
    Invalid_Color_Space,
    /// The data is corrupt.
    Corrupt,
    /// The output buffer has the wrong size.
    Invalid_Output,
    /// Allocation or resize failed.
    Unable_To_Allocate_Or_Resize,
    /// `IHDR` was not first.
    IHDR_Not_First_Chunk,
    /// `IHDR` is corrupt.
    IHDR_Corrupt,
    /// An `IDAT` chunk is missing.
    IDAT_Missing,
    /// `IDAT` chunks are not contiguous.
    IDAT_Must_Be_Contiguous,
    /// The decompressed image data is corrupt.
    IDAT_Corrupt,
    /// The `IDAT` payload exceeds the limit.
    IDAT_Size_Too_Large,
    /// `PLTE` appeared unexpectedly.
    PLTE_Encountered_Unexpectedly,
    /// `PLTE` has an invalid length.
    PLTE_Invalid_Length,
    /// A paletted image lacks `PLTE`.
    PLTE_Missing,
    /// `tRNS` appeared on an image with alpha.
    TRNS_Encountered_Unexpectedly,
    /// `tRNS` has an invalid length.
    TNRS_Invalid_Length,
    /// `bKGD` has an invalid length.
    BKGD_Invalid_Length,
    /// The color type is unknown.
    Unknown_Color_Type,
    /// The color type and bit depth do not combine.
    Invalid_Color_Bit_Depth_Combo,
    /// The filter method is unknown.
    Unknown_Filter_Method,
    /// The interlace method is unknown.
    Unknown_Interlace_Method,
    /// A requested channel is not present.
    Requested_Channel_Not_Present,
    /// Post-processing failed.
    Post_Processing_Error,
    /// A chunk length is invalid.
    Invalid_Chunk_Length,
    /// An unknown critical chunk was found.
    Unknown_Critical_Chunk,
    /// A duplicate chunk was found.
    Duplicate_Chunk,
    /// A chunk appeared out of order.
    Chunk_Out_Of_Order,
    /// A chunk contains invalid data.
    Invalid_Chunk_Data,
    /// A palette index is out of range.
    Invalid_Palette_Index,
    /// Data appeared after `IEND`.
    Data_After_IEND,
    /// A referenced file was not found.
    File_Not_Found,
    /// A file could not be opened.
    Cannot_Open_File,
    /// A fixed header was cut short.
    File_Too_Short,
    /// The input ended early.
    Stream_Too_Short,
    /// The output would exceed its limit.
    Output_Too_Short,
    /// The output size differs from the expected size.
    Size_Mismatch,
    /// An unknown compression method was named.
    Unknown_Compression_Method,
    /// A checksum did not match.
    Checksum_Failed,
    /// Options conflict or are invalid.
    Incompatible_Options,
    /// The operation is not implemented.
    Unimplemented,
    /// Progress was cancelled.
    Canceled,
    /// Allocation failed.
    Allocation_Failed,
    /// Working memory exceeded its limit.
    Memory_Limit_Exceeded,
    /// The zlib window size is unsupported.
    Unsupported_Window_Size,
    /// A zlib preset dictionary is unsupported.
    FDICT_Unsupported,
    /// The zlib header check bits are invalid.
    Code_Buffer_Malformed,
    /// A dynamic Huffman block declared bad sizes.
    Huffman_Bad_Sizes,
    /// A dynamic block's code lengths were malformed.
    Huffman_Bad_Code_Lengths,
    /// A match referenced data before the output start.
    Bad_Distance,
    /// A Huffman code was invalid.
    Bad_Huffman_Code,
    /// A stored block's length pair did not match.
    Len_Nlen_Mismatch,
    /// A reserved block type 3 appeared.
    BType_3,
    /// Clean end of input.
    EOF,
    /// Unexpected end of input.
    Unexpected_EOF,
    /// The input had fewer bytes than requested.
    Short_Buffer,
    /// The backing buffer was full.
    Buffer_Full,
    /// A stream stopped making progress.
    No_Progress,
    /// A seek target was invalid.
    Invalid_Offset,
    /// A seek origin was invalid.
    Invalid_Whence,
    /// A write wrote fewer bytes than requested.
    Short_Write,
    /// The stream is closed.
    Closed,
    /// The operation is unsupported.
    Unsupported,
    /// Permission was denied.
    Permission_Denied,
    /// An unclassified I/O error.
    Unknown,
    /// Out of memory.
    Out_Of_Memory,
}

/// Maps an internal compression error into the flattened public error type.
pub(crate) fn map_compress_error(err: compress::Error) -> Error {
    match err {
        compress::Error::General(value) => return map_general_error(value),
        compress::Error::Deflate(value) => return map_deflate_error(value),
        compress::Error::ZLIB(value) => return map_zlib_error(value),
        compress::Error::GZIP(_) => return Error::Unsupported_Format,
        compress::Error::Io(value) => return map_io_error(value),
    }
}

fn map_general_error(value: compress::General_Error) -> Error {
    match value {
        compress::General_Error::None => return Error::None,
        compress::General_Error::File_Not_Found => return Error::File_Not_Found,
        compress::General_Error::Cannot_Open_File => return Error::Cannot_Open_File,
        compress::General_Error::File_Too_Short => return Error::File_Too_Short,
        compress::General_Error::Stream_Too_Short => return Error::Stream_Too_Short,
        compress::General_Error::Output_Too_Short => return Error::Output_Too_Short,
        compress::General_Error::Size_Mismatch => return Error::Size_Mismatch,
        compress::General_Error::Unknown_Compression_Method => {
            return Error::Unknown_Compression_Method
        }
        compress::General_Error::Checksum_Failed => return Error::Checksum_Failed,
        compress::General_Error::Incompatible_Options => return Error::Incompatible_Options,
        compress::General_Error::Unimplemented => return Error::Unimplemented,
        compress::General_Error::Canceled => return Error::Canceled,
        compress::General_Error::Allocation_Failed => return Error::Allocation_Failed,
        compress::General_Error::Memory_Limit_Exceeded => return Error::Memory_Limit_Exceeded,
    }
}

fn map_deflate_error(value: compress::Deflate_Error) -> Error {
    match value {
        compress::Deflate_Error::None => return Error::None,
        compress::Deflate_Error::Huffman_Bad_Sizes => return Error::Huffman_Bad_Sizes,
        compress::Deflate_Error::Huffman_Bad_Code_Lengths => {
            return Error::Huffman_Bad_Code_Lengths
        }
        compress::Deflate_Error::Bad_Distance => return Error::Bad_Distance,
        compress::Deflate_Error::Bad_Huffman_Code => return Error::Bad_Huffman_Code,
        compress::Deflate_Error::Len_Nlen_Mismatch => return Error::Len_Nlen_Mismatch,
        compress::Deflate_Error::BType_3 => return Error::BType_3,
    }
}

fn map_zlib_error(value: compress::ZLIB_Error) -> Error {
    match value {
        compress::ZLIB_Error::None => return Error::None,
        compress::ZLIB_Error::Unsupported_Window_Size => return Error::Unsupported_Window_Size,
        compress::ZLIB_Error::FDICT_Unsupported => return Error::FDICT_Unsupported,
        compress::ZLIB_Error::Code_Buffer_Malformed => return Error::Code_Buffer_Malformed,
    }
}

pub(crate) fn map_io_error(value: compress::IoError) -> Error {
    match value {
        compress::IoError::None => return Error::None,
        compress::IoError::Permission_Denied => return Error::Permission_Denied,
        compress::IoError::EOF => return Error::EOF,
        compress::IoError::Unexpected_EOF => return Error::Unexpected_EOF,
        compress::IoError::Short_Buffer => return Error::Short_Buffer,
        compress::IoError::Buffer_Full => return Error::Buffer_Full,
        compress::IoError::No_Progress => return Error::No_Progress,
        compress::IoError::Unsupported => return Error::Unsupported,
        compress::IoError::Invalid_Offset => return Error::Invalid_Offset,
        compress::IoError::Invalid_Whence => return Error::Invalid_Whence,
        compress::IoError::Short_Write => return Error::Short_Write,
        compress::IoError::Closed => return Error::Closed,
        compress::IoError::Unknown => return Error::Unknown,
    }
}

/// Per-row PNG scanline filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Row_Filter(pub u8);

impl Row_Filter {
    /// No prediction.
    pub const None: Row_Filter = Row_Filter(0);
    /// Predict from the byte to the left.
    pub const Sub: Row_Filter = Row_Filter(1);
    /// Predict from the byte above.
    pub const Up: Row_Filter = Row_Filter(2);
    /// Predict from the average of left and above.
    pub const Average: Row_Filter = Row_Filter(3);
    /// Predict with the Paeth predictor.
    pub const Paeth: Row_Filter = Row_Filter(4);

    /// Returns the raw filter byte.
    pub fn value(self) -> u8 {
        return self.0;
    }

    /// Returns true for filters 0 through 4.
    pub fn is_valid(self) -> bool {
        return self.0 <= 4;
    }
}

/// Converts a raw filter byte into a `Row_Filter`.
pub fn row_filter_from_u8(value: u8) -> Option<Row_Filter> {
    if value <= 4 {
        return Some(Row_Filter(value));
    }
    return None;
}

/// Per-row PNG scanline filter choice used when encoding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Filter_Strategy(pub u8);

impl Filter_Strategy {
    /// Always filter 0 (None).
    pub const None: Filter_Strategy = Filter_Strategy(0);
    /// Always filter 1 (Sub).
    pub const Sub: Filter_Strategy = Filter_Strategy(1);
    /// Always filter 2 (Up).
    pub const Up: Filter_Strategy = Filter_Strategy(2);
    /// Always filter 3 (Average).
    pub const Average: Filter_Strategy = Filter_Strategy(3);
    /// Always filter 4 (Paeth).
    pub const Paeth: Filter_Strategy = Filter_Strategy(4);
    /// Pick the lowest-magnitude filter per row.
    pub const Adaptive: Filter_Strategy = Filter_Strategy(5);

    /// Returns the raw strategy byte.
    pub fn value(self) -> u8 {
        return self.0;
    }

    /// Returns true when the strategy is Adaptive.
    pub fn is_adaptive(self) -> bool {
        return self.0 == 5;
    }

    /// Returns true when the strategy is a valid encoding choice.
    pub fn is_valid(self) -> bool {
        return self.0 <= 5;
    }
}

impl Default for Filter_Strategy {
    fn default() -> Filter_Strategy {
        return Filter_Strategy::Adaptive;
    }
}

/// Optional PNG encoder settings.
#[derive(Clone, Copy, Debug)]
pub struct Save_Options<'a> {
    /// Deflate compression strategy.
    pub strategy: Strategy,
    /// Interlacing method.
    pub interlace: PNG_Interlace_Method,
    /// Target bit depth; zero uses the image depth.
    pub bit_depth: u8,
    /// Extra chunks, ordered automatically.
    pub chunks: &'a [Chunk],
}

impl<'a> Default for Save_Options<'a> {
    fn default() -> Save_Options<'a> {
        return Save_Options {
            strategy: Strategy::Default,
            interlace: PNG_Interlace_Method::None,
            bit_depth: 0,
            chunks: &[],
        };
    }
}

/// Parameters for the low-level defilter routines.
pub struct Filter_Params<'a> {
    /// Filtered source scanlines.
    pub src: &'a [u8],
    /// Destination pixel buffer.
    pub dest: &'a mut [u8],
    /// Width in pixels.
    pub width: i32,
    /// Height in pixels.
    pub height: i32,
    /// Bit depth.
    pub depth: i32,
    /// Channel count.
    pub channels: i32,
    /// Rescale sub-8-bit samples to 0..=255.
    pub rescale: bool,
}

/// A palette entry.
pub type PLTE_Entry = image::RGB_Pixel;

/// Decoded palette chunk.
#[derive(Clone, Copy, Debug)]
pub struct PLTE {
    /// Palette entries.
    pub entries: [PLTE_Entry; 256],
    /// Number of valid entries.
    pub used: u16,
}

impl Default for PLTE {
    fn default() -> PLTE {
        return PLTE {
            entries: [[0, 0, 0]; 256],
            used: 0,
        };
    }
}

/// Decoded palette histogram.
#[derive(Clone, Copy, Debug)]
pub struct hIST {
    /// Per-entry frequencies.
    pub entries: [u16; 256],
    /// Number of valid entries.
    pub used: u16,
}

impl Default for hIST {
    fn default() -> hIST {
        return hIST {
            entries: [0; 256],
            used: 0,
        };
    }
}

/// One 8-bit suggested-palette entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct sPLT_Entry_8 {
    /// RGBA colour.
    pub color: image::RGBA_Pixel,
    /// Usage frequency.
    pub frequency: u16,
}

/// One 16-bit suggested-palette entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct sPLT_Entry_16 {
    /// 16-bit RGBA colour.
    pub color: [u16; 4],
    /// Usage frequency.
    pub frequency: u16,
}

/// Decoded suggested palette entries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum sPLT_Entries {
    /// Eight-bit entry list.
    List_8(Vec<sPLT_Entry_8>),
    /// Sixteen-bit entry list.
    List_16(Vec<sPLT_Entry_16>),
}

impl Default for sPLT_Entries {
    fn default() -> sPLT_Entries {
        return sPLT_Entries::List_8(Vec::new());
    }
}

impl sPLT_Entries {
    /// Creates an 8-bit entry list.
    pub fn list_8(entries: Vec<sPLT_Entry_8>) -> sPLT_Entries {
        return sPLT_Entries::List_8(entries);
    }

    /// Creates a 16-bit entry list.
    pub fn list_16(entries: Vec<sPLT_Entry_16>) -> sPLT_Entries {
        return sPLT_Entries::List_16(entries);
    }
}

/// Decoded suggested-palette chunk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct sPLT {
    /// Palette name.
    pub name: String,
    /// Entry depth (8 or 16).
    pub depth: u8,
    /// Entries.
    pub entries: sPLT_Entries,
    /// Number of entries.
    pub used: u16,
}

impl Default for sPLT {
    fn default() -> sPLT {
        return sPLT {
            name: String::new(),
            depth: 0,
            entries: sPLT_Entries::List_8(Vec::new()),
            used: 0,
        };
    }
}

/// Decoded modification time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct tIME {
    /// UTC year.
    pub year: u16,
    /// UTC month (1..=12).
    pub month: u8,
    /// UTC day (1..=31).
    pub day: u8,
    /// UTC hour (0..=23).
    pub hour: u8,
    /// UTC minute (0..=59).
    pub minute: u8,
    /// UTC second (0..=60).
    pub second: u8,
}

/// Raw CIE 1931 chromaticity coordinates scaled by 100,000.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CIE_1931_Raw {
    /// x coordinate.
    pub x: u32,
    /// y coordinate.
    pub y: u32,
}

/// CIE 1931 chromaticity coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CIE_1931 {
    /// x coordinate.
    pub x: f32,
    /// y coordinate.
    pub y: f32,
}

/// Raw `cHRM` fields.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct cHRM_Raw {
    /// White point.
    pub w: CIE_1931_Raw,
    /// Red primary.
    pub r: CIE_1931_Raw,
    /// Green primary.
    pub g: CIE_1931_Raw,
    /// Blue primary.
    pub b: CIE_1931_Raw,
}

/// Decoded `cHRM` chromaticities.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct cHRM {
    /// White point.
    pub w: CIE_1931,
    /// Red primary.
    pub r: CIE_1931,
    /// Green primary.
    pub g: CIE_1931,
    /// Blue primary.
    pub b: CIE_1931,
}

/// Raw `gAMA` value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct gAMA {
    /// Gamma multiplied by 100,000.
    pub gamma_100k: u32,
}

/// Pixel density unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct pHYs_Unit(pub u8);

impl pHYs_Unit {
    /// Unknown unit.
    pub const Unknown: pHYs_Unit = pHYs_Unit(0);
    /// Pixels per metre.
    pub const Meter: pHYs_Unit = pHYs_Unit(1);

    /// Returns the raw unit byte.
    pub fn value(self) -> u8 {
        return self.0;
    }
}

/// Decoded `pHYs` chunk.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct pHYs {
    /// Horizontal pixels per unit.
    pub ppu_x: u32,
    /// Vertical pixels per unit.
    pub ppu_y: u32,
    /// Unit specifier.
    pub unit: pHYs_Unit,
}

/// Decoded text chunk contents.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Text {
    /// Keyword.
    pub keyword: String,
    /// Localised keyword.
    pub keyword_localized: String,
    /// BCP 47 language tag.
    pub language: String,
    /// Text payload.
    pub text: String,
}

/// Decoded ICC profile chunk.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct iCCP {
    /// Profile name.
    pub name: String,
    /// Uncompressed ICC profile bytes.
    pub profile: Vec<u8>,
}

/// sRGB rendering intent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct sRGB_Rendering_Intent(pub u8);

impl sRGB_Rendering_Intent {
    /// Perceptual intent.
    pub const Perceptual: sRGB_Rendering_Intent = sRGB_Rendering_Intent(0);
    /// Relative colorimetric intent.
    pub const Relative_colorimetric: sRGB_Rendering_Intent = sRGB_Rendering_Intent(1);
    /// Saturation intent.
    pub const Saturation: sRGB_Rendering_Intent = sRGB_Rendering_Intent(2);
    /// Absolute colorimetric intent.
    pub const Absolute_colorimetric: sRGB_Rendering_Intent = sRGB_Rendering_Intent(3);

    /// Returns the raw intent byte.
    pub fn value(self) -> u8 {
        return self.0;
    }
}

/// Decoded `sRGB` chunk.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct sRGB {
    /// Rendering intent.
    pub intent: sRGB_Rendering_Intent,
}

/// Decoded `cICP` coding-independent code points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct cICP {
    /// Colour primaries code.
    pub color_primaries: u8,
    /// Transfer characteristics code.
    pub transfer_characteristics: u8,
    /// Matrix coefficients code.
    pub matrix_coefficients: u8,
    /// Video full range flag.
    pub video_full_range_flag: u8,
}

/// Raw 16-bit CIE coordinate scaled by 50,000.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CIE_1931_16_Raw {
    /// x coordinate.
    pub x: u16,
    /// y coordinate.
    pub y: u16,
}

/// Raw `mDCV` fields.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct mDCV_Raw {
    /// Red primary.
    pub r: CIE_1931_16_Raw,
    /// Green primary.
    pub g: CIE_1931_16_Raw,
    /// Blue primary.
    pub b: CIE_1931_16_Raw,
    /// White point.
    pub w: CIE_1931_16_Raw,
    /// Maximum luminance scaled by 10,000.
    pub max_luminance: u32,
    /// Minimum luminance scaled by 10,000.
    pub min_luminance: u32,
}

/// Decoded `mDCV` mastering display colour volume.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct mDCV {
    /// Red primary.
    pub r: CIE_1931,
    /// Green primary.
    pub g: CIE_1931,
    /// Blue primary.
    pub b: CIE_1931,
    /// White point.
    pub w: CIE_1931,
    /// Maximum luminance in cd/m^2.
    pub max_luminance: f32,
    /// Minimum luminance in cd/m^2.
    pub min_luminance: f32,
}

/// Raw `cLLI` fields.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct cLLI_Raw {
    /// Maximum content light level scaled by 10,000.
    pub max_content_light_level: u32,
    /// Maximum frame-average light level scaled by 10,000.
    pub max_frame_average_light_level: u32,
}

/// Decoded `cLLI` content light level information.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct cLLI {
    /// Maximum content light level in cd/m^2.
    pub max_content_light_level: f32,
    /// Maximum frame-average light level in cd/m^2.
    pub max_frame_average_light_level: f32,
}

/// Chromaticity and gamma colour-space description.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color_Chromaticity_Gamma {
    /// Optional chromaticities.
    pub chrm: Option<cHRM>,
    /// Optional gamma.
    pub gamma: Option<f32>,
}

/// Resolved PNG colour space.
#[derive(Clone, Debug, PartialEq)]
pub enum Color_Space {
    /// CICP description.
    CICP(cICP),
    /// ICC profile.
    ICCP(iCCP),
    /// sRGB description.
    SRGB(sRGB),
    /// Chromaticities plus gamma.
    Color_Chromaticity_Gamma(Color_Chromaticity_Gamma),
}

/// Resolved colour-space and HDR metadata.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Color_Info {
    /// Selected colour space.
    pub space: Option<Color_Space>,
    /// Mastering display volume, if present.
    pub mdcv: Option<mDCV>,
    /// Content light level information, if present.
    pub clli: Option<cLLI>,
}

/// Adam7 x origin per pass.
pub const ADAM7_X_ORIG: [usize; 7] = [0, 4, 0, 2, 0, 1, 0];
/// Adam7 y origin per pass.
pub const ADAM7_Y_ORIG: [usize; 7] = [0, 0, 4, 0, 2, 0, 1];
/// Adam7 x spacing per pass.
pub const ADAM7_X_SPACING: [usize; 7] = [8, 8, 4, 4, 2, 2, 1];
/// Adam7 y spacing per pass.
pub const ADAM7_Y_SPACING: [usize; 7] = [8, 8, 8, 4, 4, 2, 2];
/// Scale factors for sub-8-bit samples expanded to 8 bits.
pub const depth_scale_table: [u8; 9] = [0, 0xff, 0x55, 0, 0x11, 0, 0, 0, 0x01];

/// Internal chunk slots used for ordering and duplicate checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Seen_Chunk {
    IHDR,
    PLTE,
    IDAT,
    IEND,
    tRNS,
    bKGD,
    hIST,
    cHRM,
    cICP,
    gAMA,
    iCCP,
    mDCV,
    cLLI,
    sBIT,
    sRGB,
    eXIf,
    pHYs,
    sPLT,
    tIME,
    acTL,
}

/// Bitset of `Seen_Chunk` values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Seen_Chunks(pub u32);

impl Seen_Chunks {
    /// Empty set.
    pub const EMPTY: Seen_Chunks = Seen_Chunks(0);

    /// Inserts a slot.
    pub fn insert(&mut self, slot: Seen_Chunk) {
        self.0 |= 1u32 << (slot as u32);
        return;
    }

    /// Returns true when the slot is present.
    pub fn contains(&self, slot: Seen_Chunk) -> bool {
        return self.0 & (1u32 << (slot as u32)) != 0;
    }

    /// Returns true when any bit of `other` is present.
    pub fn intersects(&self, other: Seen_Chunks) -> bool {
        return self.0 & other.0 != 0;
    }

    /// Returns the union of two sets.
    pub fn union(&self, other: Seen_Chunks) -> Seen_Chunks {
        return Seen_Chunks(self.0 | other.0);
    }

    /// Returns the difference `self - other`.
    pub fn difference(&self, other: Seen_Chunks) -> Seen_Chunks {
        return Seen_Chunks(self.0 & !other.0);
    }

    /// Returns true when the set is empty.
    pub fn is_empty(&self) -> bool {
        return self.0 == 0;
    }
}

/// Helper macro-like const constructor for `Seen_Chunks`.
pub(crate) const fn seen_mask(
    a: Option<Seen_Chunk>,
    b: Option<Seen_Chunk>,
    c: Option<Seen_Chunk>,
) -> Seen_Chunks {
    let mut bits: u32 = 0;
    match a {
        Some(v) => bits |= 1u32 << (v as u32),
        None => {}
    }
    match b {
        Some(v) => bits |= 1u32 << (v as u32),
        None => {}
    }
    match c {
        Some(v) => bits |= 1u32 << (v as u32),
        None => {}
    }
    return Seen_Chunks(bits);
}

#[derive(Clone, Copy)]
pub(crate) struct Chunk_Rule {
    pub before: Seen_Chunks,
    pub after: Seen_Chunks,
    pub after_paletted: Seen_Chunks,
    pub repeatable: bool,
}

pub(crate) fn chunk_rule(slot: Seen_Chunk) -> Chunk_Rule {
    let none = Seen_Chunks::EMPTY;
    let before_idat = seen_mask(Some(Seen_Chunk::IDAT), None, None);
    let before_plte_idat = seen_mask(Some(Seen_Chunk::PLTE), Some(Seen_Chunk::IDAT), None);
    match slot {
        Seen_Chunk::tRNS => {
            return Chunk_Rule {
                before: before_idat,
                after: none,
                after_paletted: seen_mask(Some(Seen_Chunk::PLTE), None, None),
                repeatable: false,
            }
        }
        Seen_Chunk::bKGD => {
            return Chunk_Rule {
                before: before_idat,
                after: none,
                after_paletted: seen_mask(Some(Seen_Chunk::PLTE), None, None),
                repeatable: false,
            }
        }
        Seen_Chunk::hIST => {
            return Chunk_Rule {
                before: before_idat,
                after: seen_mask(Some(Seen_Chunk::PLTE), None, None),
                after_paletted: none,
                repeatable: false,
            }
        }
        Seen_Chunk::cHRM => {
            return Chunk_Rule {
                before: before_plte_idat,
                after: none,
                after_paletted: none,
                repeatable: false,
            }
        }
        Seen_Chunk::cICP => {
            return Chunk_Rule {
                before: before_plte_idat,
                after: none,
                after_paletted: none,
                repeatable: false,
            }
        }
        Seen_Chunk::gAMA => {
            return Chunk_Rule {
                before: before_plte_idat,
                after: none,
                after_paletted: none,
                repeatable: false,
            }
        }
        Seen_Chunk::iCCP => {
            return Chunk_Rule {
                before: before_plte_idat,
                after: none,
                after_paletted: none,
                repeatable: false,
            }
        }
        Seen_Chunk::mDCV => {
            return Chunk_Rule {
                before: before_plte_idat,
                after: none,
                after_paletted: none,
                repeatable: false,
            }
        }
        Seen_Chunk::cLLI => {
            return Chunk_Rule {
                before: before_plte_idat,
                after: none,
                after_paletted: none,
                repeatable: false,
            }
        }
        Seen_Chunk::sBIT => {
            return Chunk_Rule {
                before: before_plte_idat,
                after: none,
                after_paletted: none,
                repeatable: false,
            }
        }
        Seen_Chunk::sRGB => {
            return Chunk_Rule {
                before: before_plte_idat,
                after: none,
                after_paletted: none,
                repeatable: false,
            }
        }
        Seen_Chunk::eXIf => {
            return Chunk_Rule {
                before: before_idat,
                after: none,
                after_paletted: none,
                repeatable: false,
            }
        }
        Seen_Chunk::pHYs => {
            return Chunk_Rule {
                before: before_idat,
                after: none,
                after_paletted: none,
                repeatable: false,
            }
        }
        Seen_Chunk::acTL => {
            return Chunk_Rule {
                before: before_idat,
                after: none,
                after_paletted: none,
                repeatable: false,
            }
        }
        Seen_Chunk::sPLT => {
            return Chunk_Rule {
                before: before_idat,
                after: none,
                after_paletted: none,
                repeatable: true,
            }
        }
        Seen_Chunk::tIME => {
            return Chunk_Rule {
                before: none,
                after: none,
                after_paletted: none,
                repeatable: false,
            }
        }
        _ => {
            return Chunk_Rule {
                before: none,
                after: none,
                after_paletted: none,
                repeatable: false,
            }
        }
    }
}

const IRREGULAR_LANGUAGE_TAGS: [&str; 17] = [
    "en-GB-oed",
    "i-ami",
    "i-bnn",
    "i-default",
    "i-enochian",
    "i-hak",
    "i-klingon",
    "i-lux",
    "i-mingo",
    "i-navajo",
    "i-pwn",
    "i-tao",
    "i-tay",
    "i-tsu",
    "sgn-BE-FR",
    "sgn-BE-NL",
    "sgn-CH-DE",
];

/// Returns the slot for a tracked chunk type.
pub(crate) fn chunk_slot(chunk_type: PNG_Chunk_Type) -> Option<Seen_Chunk> {
    if chunk_type == PNG_Chunk_Type::tRNS {
        return Some(Seen_Chunk::tRNS);
    }
    if chunk_type == PNG_Chunk_Type::bKGD {
        return Some(Seen_Chunk::bKGD);
    }
    if chunk_type == PNG_Chunk_Type::hIST {
        return Some(Seen_Chunk::hIST);
    }
    if chunk_type == PNG_Chunk_Type::cHRM {
        return Some(Seen_Chunk::cHRM);
    }
    if chunk_type == PNG_Chunk_Type::cICP {
        return Some(Seen_Chunk::cICP);
    }
    if chunk_type == PNG_Chunk_Type::gAMA {
        return Some(Seen_Chunk::gAMA);
    }
    if chunk_type == PNG_Chunk_Type::iCCP {
        return Some(Seen_Chunk::iCCP);
    }
    if chunk_type == PNG_Chunk_Type::mDCV {
        return Some(Seen_Chunk::mDCV);
    }
    if chunk_type == PNG_Chunk_Type::cLLI {
        return Some(Seen_Chunk::cLLI);
    }
    if chunk_type == PNG_Chunk_Type::sBIT {
        return Some(Seen_Chunk::sBIT);
    }
    if chunk_type == PNG_Chunk_Type::sRGB {
        return Some(Seen_Chunk::sRGB);
    }
    if chunk_type == PNG_Chunk_Type::eXIf {
        return Some(Seen_Chunk::eXIf);
    }
    if chunk_type == PNG_Chunk_Type::pHYs {
        return Some(Seen_Chunk::pHYs);
    }
    if chunk_type == PNG_Chunk_Type::sPLT {
        return Some(Seen_Chunk::sPLT);
    }
    if chunk_type == PNG_Chunk_Type::tIME {
        return Some(Seen_Chunk::tIME);
    }
    if chunk_type == PNG_Chunk_Type::acTL {
        return Some(Seen_Chunk::acTL);
    }
    return None;
}

/// Validates a chunk's placement against the chunks already seen.
pub(crate) fn check_chunk_placement(slot: Seen_Chunk, seen: Seen_Chunks, paletted: bool) -> Error {
    let rule = chunk_rule(slot);
    let mut after = rule.after;
    if paletted {
        after = after.union(rule.after_paletted);
    }
    if seen.contains(slot) && !rule.repeatable {
        return Error::Duplicate_Chunk;
    }
    if seen.intersects(rule.before) || !after.difference(seen).is_empty() {
        return Error::Chunk_Out_Of_Order;
    }
    return Error::None;
}

/// Validates chunk data against the image header.
pub(crate) fn check_against_header(
    slot: Seen_Chunk,
    data: &[u8],
    channels: i32,
    depth: i32,
    paletted: bool,
    plte_entries: usize,
) -> Error {
    let sample_size: usize = if channels <= 2 { 2 } else { 6 };
    match slot {
        Seen_Chunk::tRNS => {
            if channels == 2 || channels == 4 {
                return Error::TRNS_Encountered_Unexpectedly;
            }
            if paletted {
                if data.len() > plte_entries {
                    return Error::TNRS_Invalid_Length;
                }
            } else if data.len() != sample_size {
                return Error::TNRS_Invalid_Length;
            }
        }
        Seen_Chunk::bKGD => {
            let expected = if paletted { 1 } else { sample_size };
            if data.len() != expected {
                return Error::BKGD_Invalid_Length;
            }
            if paletted && (data[0] as usize) >= plte_entries {
                return Error::Invalid_Chunk_Data;
            }
        }
        Seen_Chunk::sBIT => {
            let expected = if paletted { 3 } else { channels as usize };
            if data.len() != expected {
                return Error::Invalid_Chunk_Length;
            }
            let limit = if paletted { 8 } else { depth };
            let mut i = 0usize;
            while i < data.len() {
                if data[i] == 0 || (data[i] as i32) > limit {
                    return Error::Invalid_Chunk_Data;
                }
                i += 1;
            }
        }
        Seen_Chunk::hIST => {
            if data.len() != plte_entries * 2 {
                return Error::Invalid_Chunk_Length;
            }
        }
        _ => {}
    }
    return Error::None;
}

/// Returns true when all four chunk type bytes are ASCII letters and the reserved bit (bit 5 of the third byte) is zero.
pub(crate) fn is_valid_chunk_type(chunk_type: PNG_Chunk_Type) -> bool {
    let letters = chunk_type.bytes();
    let mut i = 0usize;
    while i < 4 {
        let b = letters[i];
        let upper = b & !0x20;
        if upper < b'A' || upper > b'Z' {
            return false;
        }
        i += 1;
    }
    return letters[2] & 0x20 == 0;
}

/// Returns true when the chunk type is valid and writable (ancillary or PLTE).
pub(crate) fn is_writable_chunk_type(chunk_type: PNG_Chunk_Type) -> bool {
    let ancillary = chunk_type.bytes()[0] & 0x20 != 0;
    return is_valid_chunk_type(chunk_type) && (ancillary || chunk_type == PNG_Chunk_Type::PLTE);
}

/// Returns true when every 32-bit field in `data` has its high bit clear.
pub(crate) fn are_png_u32s(data: &[u8]) -> bool {
    let mut i = 0usize;
    while i < data.len() {
        if data[i] & 0x80 != 0 {
            return false;
        }
        i += 4;
    }
    return true;
}

/// Returns true when the chunk payload is structurally valid for its type.
pub(crate) fn is_valid_chunk_data(chunk: &Chunk) -> bool {
    let data = &chunk.data;
    let t = chunk.header.r#type;
    if t == PNG_Chunk_Type::cHRM {
        return data.len() == 32 && are_png_u32s(data);
    }
    if t == PNG_Chunk_Type::gAMA {
        if data.len() != 4 || !are_png_u32s(data) {
            return false;
        }
        return gama_from_bytes(data).gamma_100k != 0;
    }
    if t == PNG_Chunk_Type::mDCV {
        return data.len() == 24 && are_png_u32s(&data[16..]);
    }
    if t == PNG_Chunk_Type::cLLI {
        return data.len() == 8 && are_png_u32s(data);
    }
    if t == PNG_Chunk_Type::acTL {
        if data.len() != 8 || !are_png_u32s(data) {
            return false;
        }
        return actl_frames(data) != 0;
    }
    if t == PNG_Chunk_Type::fdAT {
        return data.len() >= 4 && are_png_u32s(&data[..4]);
    }
    if t == PNG_Chunk_Type::fcTL {
        if data.len() != 26 || !are_png_u32s(&data[..16]) {
            return false;
        }
        let width = read_u32be(data, 4);
        let height = read_u32be(data, 8);
        let dispose = data[24];
        let blend = data[25];
        return width != 0 && height != 0 && dispose <= 2 && blend <= 1;
    }
    if t == PNG_Chunk_Type::pHYs {
        return data.len() == 9 && are_png_u32s(&data[..8]) && data[8] <= pHYs_Unit::Meter.value();
    }
    if t == PNG_Chunk_Type::sRGB {
        return data.len() == 1 && data[0] <= 3;
    }
    if t == PNG_Chunk_Type::cICP {
        return data.len() == 4 && data[2] == 0 && data[3] <= 1;
    }
    if t == PNG_Chunk_Type::eXIf {
        if data.len() < 4 {
            return false;
        }
        return (data[0] == b'M' && data[1] == b'M' && data[2] == 0 && data[3] == 42)
            || (data[0] == b'I' && data[1] == b'I' && data[2] == 42 && data[3] == 0);
    }
    if t == PNG_Chunk_Type::tIME {
        if data.len() != 7 {
            return false;
        }
        let tm = time_from_bytes(data);
        return tm.month >= 1
            && tm.month <= 12
            && tm.day >= 1
            && tm.day <= 31
            && tm.hour <= 23
            && tm.minute <= 59
            && tm.second <= 60;
    }
    if t == PNG_Chunk_Type::iCCP || t == PNG_Chunk_Type::zTXt {
        let keyword_split = split_keyword(data);
        match keyword_split {
            Some(value) => {
                let rest = value.1;
                return rest.len() > 1 && rest[0] == 0;
            }
            None => return false,
        }
    }
    if t == PNG_Chunk_Type::tEXt {
        match split_keyword(data) {
            Some(value) => return is_valid_latin1_text(value.1),
            None => return false,
        }
    }
    if t == PNG_Chunk_Type::iTXt {
        let split = split_keyword(data);
        let rest: &[u8];
        match split {
            Some(value) => {
                rest = value.1;
            }
            None => return false,
        }
        if rest.len() < 2 || rest[0] > 1 || rest[1] != 0 {
            return false;
        }
        let fields = &rest[2..];
        let language_end = index_byte(fields, 0);
        let language_end_usize = match language_end {
            Some(v) => v,
            None => return false,
        };
        let language_bytes = &fields[..language_end_usize];
        let language = match std::str::from_utf8(language_bytes) {
            Ok(v) => v,
            Err(_) => return false,
        };
        let after_language = &fields[language_end_usize + 1..];
        let translated_end = index_byte(after_language, 0);
        let translated_end_usize = match translated_end {
            Some(v) => v,
            None => return false,
        };
        let translated_bytes = &after_language[..translated_end_usize];
        let text_bytes = &after_language[translated_end_usize + 1..];
        if !is_valid_language_tag(language) {
            return false;
        }
        if !is_valid_utf8_bytes(translated_bytes) {
            return false;
        }
        if rest[0] == 1 {
            return true;
        }
        return is_valid_utf8_bytes(text_bytes);
    }
    if t == PNG_Chunk_Type::sPLT {
        let split = split_keyword(data);
        let rest: &[u8];
        match split {
            Some(value) => {
                rest = value.1;
            }
            None => return false,
        }
        if rest.len() < 1 {
            return false;
        }
        let entry_size: usize;
        if rest[0] == 8 {
            entry_size = 6;
        } else if rest[0] == 16 {
            entry_size = 10;
        } else {
            return false;
        }
        let entries = &rest[1..];
        if entries.len() % entry_size != 0 || entries.len() / entry_size > 65535 {
            return false;
        }
        let mut previous: u16 = 65535;
        let mut end = entry_size;
        while end <= entries.len() {
            let frequency = ((entries[end - 2] as u16) << 8) | (entries[end - 1] as u16);
            if frequency > previous {
                return false;
            }
            previous = frequency;
            end += entry_size;
        }
    }
    if t == PNG_Chunk_Type::bKGD {
        return data.len() == 1 || data.len() == 2 || data.len() == 6;
    }
    if t == PNG_Chunk_Type::tRNS {
        return data.len() <= 256;
    }
    if t == PNG_Chunk_Type::PLTE {
        return data.len() >= 3 && data.len() <= 768 && data.len() % 3 == 0;
    }
    if t == PNG_Chunk_Type::hIST {
        return data.len() >= 2 && data.len() <= 512 && data.len() % 2 == 0;
    }
    if t == PNG_Chunk_Type::sBIT {
        if data.len() < 1 || data.len() > 4 {
            return false;
        }
        let mut i = 0usize;
        while i < data.len() {
            if data[i] < 1 || data[i] > 16 {
                return false;
            }
            i += 1;
        }
    }
    return true;
}

/// Reads a big-endian 32-bit integer from `data` at `offset`.
pub(crate) fn read_u32be(data: &[u8], offset: usize) -> u32 {
    return ((data[offset] as u32) << 24)
        | ((data[offset + 1] as u32) << 16)
        | ((data[offset + 2] as u32) << 8)
        | (data[offset + 3] as u32);
}

/// Reads a big-endian 16-bit integer from `data` at `offset`.
pub(crate) fn read_u16be(data: &[u8], offset: usize) -> u16 {
    return ((data[offset] as u16) << 8) | (data[offset + 1] as u16);
}

/// Writes a big-endian 16-bit integer to `out`.
pub(crate) fn write_u16be(out: &mut Vec<u8>, value: u16) {
    out.push(((value >> 8) & 0xff) as u8);
    out.push((value & 0xff) as u8);
    return;
}

/// Writes a big-endian 32-bit integer to `out`.
pub(crate) fn write_u32be(out: &mut Vec<u8>, value: u32) {
    out.push(((value >> 24) & 0xff) as u8);
    out.push(((value >> 16) & 0xff) as u8);
    out.push(((value >> 8) & 0xff) as u8);
    out.push((value & 0xff) as u8);
    return;
}

/// Decodes a big-endian `gAMA` payload.
pub(crate) fn gama_from_bytes(data: &[u8]) -> gAMA {
    return gAMA {
        gamma_100k: read_u32be(data, 0),
    };
}

/// Encodes a `gAMA` payload.
pub(crate) fn gama_to_bytes(value: gAMA) -> Vec<u8> {
    let mut out = Vec::with_capacity(4);
    write_u32be(&mut out, value.gamma_100k);
    return out;
}

/// Decodes a big-endian `pHYs` payload.
pub(crate) fn phys_from_bytes(data: &[u8]) -> pHYs {
    let unit = if data[8] == 1 {
        pHYs_Unit::Meter
    } else {
        pHYs_Unit::Unknown
    };
    return pHYs {
        ppu_x: read_u32be(data, 0),
        ppu_y: read_u32be(data, 4),
        unit: unit,
    };
}

/// Encodes a `pHYs` payload.
pub(crate) fn phys_to_bytes(value: pHYs) -> Vec<u8> {
    let mut out = Vec::with_capacity(9);
    write_u32be(&mut out, value.ppu_x);
    write_u32be(&mut out, value.ppu_y);
    out.push(value.unit.value());
    return out;
}

/// Decodes a `tIME` payload.
pub(crate) fn time_from_bytes(data: &[u8]) -> tIME {
    return tIME {
        year: read_u16be(data, 0),
        month: data[2],
        day: data[3],
        hour: data[4],
        minute: data[5],
        second: data[6],
    };
}

/// Encodes a `tIME` payload.
pub(crate) fn time_to_bytes(value: tIME) -> Vec<u8> {
    let mut out = Vec::with_capacity(7);
    write_u16be(&mut out, value.year);
    out.push(value.month);
    out.push(value.day);
    out.push(value.hour);
    out.push(value.minute);
    out.push(value.second);
    return out;
}

/// Decodes a `cHRM` payload.
pub(crate) fn chrm_raw_from_bytes(data: &[u8]) -> cHRM_Raw {
    let mut off = 0usize;
    let w = CIE_1931_Raw {
        x: read_u32be(data, off),
        y: read_u32be(data, off + 4),
    };
    off += 8;
    let r = CIE_1931_Raw {
        x: read_u32be(data, off),
        y: read_u32be(data, off + 4),
    };
    off += 8;
    let g = CIE_1931_Raw {
        x: read_u32be(data, off),
        y: read_u32be(data, off + 4),
    };
    off += 8;
    let b = CIE_1931_Raw {
        x: read_u32be(data, off),
        y: read_u32be(data, off + 4),
    };
    return cHRM_Raw { w, r, g, b };
}

/// Encodes a `cHRM_Raw` payload.
pub(crate) fn chrm_raw_to_bytes(value: cHRM_Raw) -> Vec<u8> {
    let mut out = Vec::with_capacity(32);
    write_u32be(&mut out, value.w.x);
    write_u32be(&mut out, value.w.y);
    write_u32be(&mut out, value.r.x);
    write_u32be(&mut out, value.r.y);
    write_u32be(&mut out, value.g.x);
    write_u32be(&mut out, value.g.y);
    write_u32be(&mut out, value.b.x);
    write_u32be(&mut out, value.b.y);
    return out;
}

/// Decodes an `mDCV_Raw` payload.
pub(crate) fn mdcv_raw_from_bytes(data: &[u8]) -> mDCV_Raw {
    let r = CIE_1931_16_Raw {
        x: read_u16be(data, 0),
        y: read_u16be(data, 2),
    };
    let g = CIE_1931_16_Raw {
        x: read_u16be(data, 4),
        y: read_u16be(data, 6),
    };
    let b = CIE_1931_16_Raw {
        x: read_u16be(data, 8),
        y: read_u16be(data, 10),
    };
    let w = CIE_1931_16_Raw {
        x: read_u16be(data, 12),
        y: read_u16be(data, 14),
    };
    return mDCV_Raw {
        r,
        g,
        b,
        w,
        max_luminance: read_u32be(data, 16),
        min_luminance: read_u32be(data, 20),
    };
}

/// Encodes an `mDCV_Raw` payload.
pub(crate) fn mdcv_raw_to_bytes(value: mDCV_Raw) -> Vec<u8> {
    let mut out = Vec::with_capacity(24);
    write_u16be(&mut out, value.r.x);
    write_u16be(&mut out, value.r.y);
    write_u16be(&mut out, value.g.x);
    write_u16be(&mut out, value.g.y);
    write_u16be(&mut out, value.b.x);
    write_u16be(&mut out, value.b.y);
    write_u16be(&mut out, value.w.x);
    write_u16be(&mut out, value.w.y);
    write_u32be(&mut out, value.max_luminance);
    write_u32be(&mut out, value.min_luminance);
    return out;
}

/// Decodes a `cLLI_Raw` payload.
pub(crate) fn clli_raw_from_bytes(data: &[u8]) -> cLLI_Raw {
    return cLLI_Raw {
        max_content_light_level: read_u32be(data, 0),
        max_frame_average_light_level: read_u32be(data, 4),
    };
}

/// Encodes a `cLLI_Raw` payload.
pub(crate) fn clli_raw_to_bytes(value: cLLI_Raw) -> Vec<u8> {
    let mut out = Vec::with_capacity(8);
    write_u32be(&mut out, value.max_content_light_level);
    write_u32be(&mut out, value.max_frame_average_light_level);
    return out;
}

/// Decodes the APNG `acTL` frame count.
pub(crate) fn actl_frames(data: &[u8]) -> u32 {
    return read_u32be(data, 0);
}

/// Fields of an APNG `fcTL` payload used by validation.
pub(crate) struct fcTL {
    pub width: u32,
    pub height: u32,
    pub x_offset: u32,
    pub y_offset: u32,
}

/// Decodes an `fcTL` payload.
pub(crate) fn fctl_from_bytes(data: &[u8]) -> fcTL {
    return fcTL {
        width: read_u32be(data, 4),
        height: read_u32be(data, 8),
        x_offset: read_u32be(data, 12),
        y_offset: read_u32be(data, 16),
    };
}

/// APNG animation validation state.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Animation {
    pub frames: u32,
    pub fctl_count: u32,
    pub next_seq: u32,
    pub in_frame: bool,
    pub frame_data: bool,
}

/// Validates an APNG animation chunk.
pub(crate) fn check_animation_chunk(
    anim: &mut Animation,
    chunk: &Chunk,
    width: u32,
    height: u32,
    after_idat: bool,
) -> Error {
    let t = chunk.header.r#type;
    if t == PNG_Chunk_Type::acTL {
        anim.frames = actl_frames(&chunk.data);
        return Error::None;
    }
    if t != PNG_Chunk_Type::fcTL && t != PNG_Chunk_Type::fdAT {
        return Error::None;
    }
    if anim.frames == 0 || read_u32be(&chunk.data, 0) != anim.next_seq {
        return Error::Chunk_Out_Of_Order;
    }
    anim.next_seq += 1;
    if t == PNG_Chunk_Type::fdAT {
        if !anim.in_frame {
            return Error::Chunk_Out_Of_Order;
        }
        anim.frame_data = true;
        return Error::None;
    }
    let f = fctl_from_bytes(&chunk.data);
    if (anim.in_frame && !anim.frame_data) || anim.fctl_count == anim.frames {
        return Error::Invalid_Chunk_Data;
    }
    if !after_idat && anim.fctl_count != 0 {
        return Error::Duplicate_Chunk;
    }
    if !after_idat && (f.x_offset != 0 || f.y_offset != 0 || f.width != width || f.height != height)
    {
        return Error::Invalid_Chunk_Data;
    }
    if (f.x_offset as u64) + (f.width as u64) > width as u64
        || (f.y_offset as u64) + (f.height as u64) > height as u64
    {
        return Error::Invalid_Chunk_Data;
    }
    anim.fctl_count += 1;
    anim.in_frame = after_idat;
    anim.frame_data = false;
    return Error::None;
}

/// Validates the end of an APNG animation.
pub(crate) fn check_animation_end(anim: Animation) -> Error {
    if anim.fctl_count != anim.frames || (anim.in_frame && !anim.frame_data) {
        return Error::Invalid_Chunk_Data;
    }
    return Error::None;
}

/// Returns true when the seen chunks contain conflicting colour chunks.
pub(crate) fn has_conflicting_chunks(seen: Seen_Chunks) -> bool {
    if seen.contains(Seen_Chunk::mDCV) && !seen.contains(Seen_Chunk::cICP) {
        return true;
    }
    return seen.contains(Seen_Chunk::sRGB) && seen.contains(Seen_Chunk::iCCP);
}

/// Returns true when a byte is printable Latin-1 (plus newline in text).
pub(crate) fn is_printable_latin1(b: u8) -> bool {
    return (b >= 0x20 && b <= 0x7e) || b >= 0xa1;
}

/// Returns true when all bytes are printable Latin-1 or line feed.
pub(crate) fn is_valid_latin1_text(data: &[u8]) -> bool {
    let mut i = 0usize;
    while i < data.len() {
        if data[i] != b'\n' && !is_printable_latin1(data[i]) {
            return false;
        }
        i += 1;
    }
    return true;
}

/// Returns true when `data` contains valid UTF-8 and no NUL byte.
pub(crate) fn is_valid_utf8_bytes(data: &[u8]) -> bool {
    if index_byte(data, 0).is_some() {
        return false;
    }
    return std::str::from_utf8(data).is_ok();
}

/// Finds the first occurrence of `needle` in `data`.
pub(crate) fn index_byte(data: &[u8], needle: u8) -> Option<usize> {
    let mut i = 0usize;
    while i < data.len() {
        if data[i] == needle {
            return Some(i);
        }
        i += 1;
    }
    return None;
}

/// Returns true when two ASCII strings are equal ignoring case.
pub(crate) fn equal_fold(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut i = 0usize;
    while i < ab.len() {
        let mut ca = ab[i];
        let mut cb = bb[i];
        if ca >= b'A' && ca <= b'Z' {
            ca |= 0x20;
        }
        if cb >= b'A' && cb <= b'Z' {
            cb |= 0x20;
        }
        if ca != cb {
            return false;
        }
        i += 1;
    }
    return true;
}

/// Character class of an ASCII subtag.
pub(crate) fn ascii_class(s: &[u8]) -> (bool, bool, bool) {
    let mut alpha = true;
    let mut digit = true;
    let mut alnum = true;
    let mut i = 0usize;
    while i < s.len() {
        let c = s[i];
        let lower = c | 0x20;
        let is_alpha = lower >= b'a' && lower <= b'z';
        let is_digit = c >= b'0' && c <= b'9';
        alpha = alpha && is_alpha;
        digit = digit && is_digit;
        alnum = alnum && (is_alpha || is_digit);
        i += 1;
    }
    return (alpha, digit, alnum);
}

///
pub(crate) fn is_valid_language_tag(tag: &str) -> bool {
    if tag.is_empty() {
        return true;
    }
    let bytes = tag.as_bytes();
    if bytes[bytes.len() - 1] == b'-' {
        return false;
    }
    let mut idx = 0usize;
    while idx < IRREGULAR_LANGUAGE_TAGS.len() {
        if equal_fold(tag, IRREGULAR_LANGUAGE_TAGS[idx]) {
            return true;
        }
        idx += 1;
    }
    #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    enum Part {
        Language,
        Extlang,
        Script,
        Region,
        Variant,
        Extension,
        Private,
    }
    let mut part = Part::Language;
    let mut extlangs = 0i32;
    let mut needed = false;
    let mut first = true;
    let mut start = 0usize;
    while start <= bytes.len() {
        let mut end = start;
        while end < bytes.len() && bytes[end] != b'-' {
            end += 1;
        }
        let subtag = &bytes[start..end];
        let n = subtag.len();
        let classes = ascii_class(subtag);
        let alpha = classes.0;
        let digit = classes.1;
        let alnum = classes.2;
        let singleton = n == 1 && alnum;
        let private = singleton && (subtag[0] | 0x20) == b'x';
        if n == 0 || n > 8 || !alnum {
            return false;
        }
        if first {
            if private {
                part = Part::Private;
                needed = true;
            } else if alpha && n >= 2 {
                extlangs = if n <= 3 { 0 } else { 3 };
            } else {
                return false;
            }
            first = false;
        } else if part == Part::Private {
            needed = false;
        } else if singleton {
            if private {
                part = Part::Private;
            } else {
                part = Part::Extension;
            }
            needed = true;
        } else if part == Part::Extension {
            if n < 2 {
                return false;
            }
            needed = false;
        } else if alpha && n == 3 && part <= Part::Extlang && extlangs < 3 {
            part = Part::Extlang;
            extlangs += 1;
        } else if alpha && n == 4 && part < Part::Script {
            part = Part::Script;
        } else if ((alpha && n == 2) || (digit && n == 3)) && part < Part::Region {
            part = Part::Region;
        } else if (n >= 5 || (n == 4 && subtag[0] >= b'0' && subtag[0] <= b'9'))
            && part <= Part::Variant
        {
            part = Part::Variant;
        } else {
            return false;
        }
        if end == bytes.len() {
            break;
        }
        start = end + 1;
    }
    return !needed;
}

/// Splits a chunk keyword at its NUL terminator and validates the keyword.
pub(crate) fn split_keyword(data: &[u8]) -> Option<(String, &[u8])> {
    let end = index_byte(data, 0);
    let end_usize = match end {
        Some(v) => v,
        None => return None,
    };
    let keyword_bytes = &data[..end_usize];
    let keyword = match std::str::from_utf8(keyword_bytes) {
        Ok(v) => v,
        Err(_) => return None,
    };
    if !is_valid_png_keyword(keyword) {
        return None;
    }
    return Some((keyword.to_string(), &data[end_usize + 1..]));
}

/// Validates a PNG keyword (1..=79 printable Latin-1 bytes, no leading, trailing, or consecutive spaces).
pub(crate) fn is_valid_png_keyword(keyword: &str) -> bool {
    let bytes = keyword.as_bytes();
    if bytes.len() < 1 || bytes.len() > 79 {
        return false;
    }
    if bytes[0] == b' ' || bytes[bytes.len() - 1] == b' ' {
        return false;
    }
    let mut prev_space = false;
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if !is_printable_latin1(b) {
            return false;
        }
        if b == b' ' && prev_space {
            return false;
        }
        prev_space = b == b' ';
        i += 1;
    }
    return true;
}

/// Returns true when `profile` has an RGB or GRAY ICC colour signature.
pub(crate) fn is_valid_icc_profile(profile: &[u8]) -> bool {
    if profile.len() < ICC_COLOR_SPACE_OFFSET + 4 {
        return false;
    }
    let s = &profile[ICC_COLOR_SPACE_OFFSET..ICC_COLOR_SPACE_OFFSET + 4];
    return s == b"RGB " || s == b"GRAY";
}

/// Inflates a zlib chunk payload with the configured chunk size cap.
pub(crate) fn inflate_chunk_payload(input: &[u8]) -> Result<Vec<u8>, Error> {
    let mut output = Vec::new();
    let mut options = crate::compress::Options::default();
    options.max_output_size = MAX_CHUNK_SIZE as isize;
    let result = crate::inflate::decompress_zlib(&mut output, input, -1, options);
    match result {
        Ok(()) => return Ok(output),
        Err(err) => {
            let mapped = map_compress_error(err);
            if mapped == Error::Output_Too_Short {
                return Err(Error::Incompatible_Options);
            }
            if mapped == Error::Size_Mismatch || mapped == Error::Stream_Too_Short {
                return Err(Error::Incompatible_Options);
            }
            return Err(mapped);
        }
    }
}

/// Reads and validates an ICC profile's colour-space signature.
pub(crate) fn read_icc_space(chunk: &Chunk) -> Result<[u8; 4], Error> {
    let split = split_keyword(&chunk.data);
    let rest: &[u8];
    match split {
        Some(value) => rest = value.1,
        None => return Err(Error::Incompatible_Options),
    }
    let profile = match inflate_chunk_payload(&rest[1..]) {
        Ok(v) => v,
        Err(err) => {
            if err == Error::Allocation_Failed || err == Error::Out_Of_Memory {
                return Err(err);
            }
            return Err(Error::Incompatible_Options);
        }
    };
    if !is_valid_icc_profile(&profile) {
        return Err(Error::Incompatible_Options);
    }
    let mut space = [0u8; 4];
    space[0] = profile[ICC_COLOR_SPACE_OFFSET];
    space[1] = profile[ICC_COLOR_SPACE_OFFSET + 1];
    space[2] = profile[ICC_COLOR_SPACE_OFFSET + 2];
    space[3] = profile[ICC_COLOR_SPACE_OFFSET + 3];
    return Ok(space);
}

/// Validates compressed text payloads and ICC profile colour space.
pub(crate) fn check_compressed_payload(chunk: &Chunk, color: bool) -> Result<(), Error> {
    let chunk_type = chunk.header.r#type;
    if chunk_type == PNG_Chunk_Type::iCCP {
        let space = match read_icc_space(chunk) {
            Ok(v) => v,
            Err(err) => {
                if err == Error::Allocation_Failed || err == Error::Out_Of_Memory {
                    return Err(err);
                }
                return Err(Error::Invalid_Chunk_Data);
            }
        };
        let expected: &[u8; 4] = if color { b"RGB " } else { b"GRAY" };
        if space != *expected {
            return Err(Error::Invalid_Chunk_Data);
        }
        return Ok(());
    }
    if chunk_type != PNG_Chunk_Type::iTXt && chunk_type != PNG_Chunk_Type::zTXt {
        return Ok(());
    }
    let split = split_keyword(&chunk.data);
    let rest: &[u8];
    match split {
        Some(value) => rest = value.1,
        None => return Err(Error::Invalid_Chunk_Data),
    }
    let payload: &[u8];
    if chunk_type == PNG_Chunk_Type::iTXt {
        if rest[0] == 0 {
            return Ok(());
        }
        let fields = &rest[2..];
        let lang_end = match index_byte(fields, 0) {
            Some(v) => v,
            None => return Err(Error::Invalid_Chunk_Data),
        };
        let after_lang = &fields[lang_end + 1..];
        let trans_end = match index_byte(after_lang, 0) {
            Some(v) => v,
            None => return Err(Error::Invalid_Chunk_Data),
        };
        payload = &after_lang[trans_end + 1..];
    } else if chunk_type == PNG_Chunk_Type::zTXt {
        if rest.len() < 2 {
            return Err(Error::Invalid_Chunk_Data);
        }
        payload = &rest[1..];
    } else {
        return Ok(());
    }
    let text = match inflate_chunk_payload(payload) {
        Ok(v) => v,
        Err(err) => {
            if err == Error::Allocation_Failed || err == Error::Out_Of_Memory {
                return Err(err);
            }
            return Err(Error::Invalid_Chunk_Data);
        }
    };
    let valid: bool;
    if chunk_type == PNG_Chunk_Type::zTXt {
        valid = is_valid_latin1_text(&text);
    } else {
        valid = is_valid_utf8_bytes(&text);
    }
    if !valid {
        return Err(Error::Invalid_Chunk_Data);
    }
    return Ok(());
}

/// Returns true when two chunks share a suggested-palette name.
pub(crate) fn has_duplicate_palette_names(chunks: &[Chunk]) -> bool {
    let mut i = 0usize;
    while i < chunks.len() {
        if chunks[i].header.r#type == PNG_Chunk_Type::sPLT
            && has_palette_named(&chunks[i + 1..], &chunks[i])
        {
            return true;
        }
        i += 1;
    }
    return false;
}

fn has_palette_named(chunks: &[Chunk], palette: &Chunk) -> bool {
    let palette_name = match split_keyword(&palette.data) {
        Some(v) => v.0,
        None => return false,
    };
    let mut i = 0usize;
    while i < chunks.len() {
        if chunks[i].header.r#type == PNG_Chunk_Type::sPLT {
            match split_keyword(&chunks[i].data) {
                Some(v) => {
                    if v.0 == palette_name {
                        return true;
                    }
                }
                None => {}
            }
        }
        i += 1;
    }
    return false;
}

/// Validates an `IHDR` header.
pub(crate) fn validate_ihdr(header: PNG_IHDR) -> Error {
    let max_dim: u32 = 0x7fff_ffff;
    if header.width == 0 || header.height == 0 || header.width > max_dim || header.height > max_dim
    {
        return Error::Invalid_Image_Dimensions;
    }
    if (header.width as u128) * (header.height as u128) > image::MAX_DIMENSIONS as u128 {
        return Error::Image_Dimensions_Too_Large;
    }
    if header.compression_method != 0 {
        return Error::Unknown_Compression_Method;
    }
    if header.filter_method != 0 {
        return Error::Unknown_Filter_Method;
    }
    if header.interlace_method != PNG_Interlace_Method::None
        && header.interlace_method != PNG_Interlace_Method::Adam7
    {
        return Error::Unknown_Interlace_Method;
    }
    let ct = header.color_type.value();
    let allowed: &[u8];
    match ct {
        0 => allowed = &[1, 2, 4, 8, 16],
        2 | 4 | 6 => allowed = &[8, 16],
        3 => allowed = &[1, 2, 4, 8],
        _ => return Error::Unknown_Color_Type,
    }
    let mut ok = false;
    let mut i = 0usize;
    while i < allowed.len() {
        if header.bit_depth == allowed[i] {
            ok = true;
        }
        i += 1;
    }
    if header.bit_depth as i32 > 16 || !ok {
        return Error::Invalid_Color_Bit_Depth_Combo;
    }
    return Error::None;
}

/// Maximum payload size for a chunk type.
pub(crate) fn max_chunk_payload(chunk_type: PNG_Chunk_Type) -> u64 {
    let limit: u64 = if chunk_type == PNG_Chunk_Type::IDAT {
        MAX_IDAT_SIZE as u64
    } else {
        MAX_CHUNK_SIZE as u64
    };
    let cap: u64 = 0x7fff_ffff;
    if limit < cap {
        return limit;
    }
    return cap;
}

/// Packs an `IHDR` into its 13-byte big-endian payload.
pub(crate) fn ihdr_to_bytes(header: PNG_IHDR) -> [u8; PNG_IHDR_SIZE] {
    let mut out = [0u8; PNG_IHDR_SIZE];
    out[0] = ((header.width >> 24) & 0xff) as u8;
    out[1] = ((header.width >> 16) & 0xff) as u8;
    out[2] = ((header.width >> 8) & 0xff) as u8;
    out[3] = (header.width & 0xff) as u8;
    out[4] = ((header.height >> 24) & 0xff) as u8;
    out[5] = ((header.height >> 16) & 0xff) as u8;
    out[6] = ((header.height >> 8) & 0xff) as u8;
    out[7] = (header.height & 0xff) as u8;
    out[8] = header.bit_depth;
    out[9] = header.color_type.value();
    out[10] = header.compression_method;
    out[11] = header.filter_method;
    out[12] = header.interlace_method.value();
    return out;
}

/// Unpacks a 13-byte big-endian `IHDR` payload.
pub(crate) fn ihdr_from_bytes(data: &[u8]) -> PNG_IHDR {
    let interlace = PNG_Interlace_Method(data[12]);
    return PNG_IHDR {
        width: read_u32be(data, 0),
        height: read_u32be(data, 4),
        bit_depth: data[8],
        color_type: PNG_Color_Type(data[9]),
        compression_method: data[10],
        filter_method: data[11],
        interlace_method: interlace,
    };
}
