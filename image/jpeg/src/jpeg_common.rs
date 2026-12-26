//! Shared JPEG constants, state structures and error types.
//! SIMD types are replaced by ordinary arrays and scalar loops.

use std::vec::Vec;

use crate::compress;
use crate::image::{
    JPEG_Color_Space, JPEG_Entropy_Coding, JPEG_Lossless_Predictor, JPEG_Profile,
    JPEG_Save_Options, JPEG_Segment, JPEG_Subsampling, Options,
};

/// Default JPEG save quality.
pub const DEFAULT_QUALITY: i32 = 75;
/// Default chroma subsampling.
pub const DEFAULT_SUBSAMPLING: JPEG_Subsampling = JPEG_Subsampling::S420;
/// Default encoding profile.
pub const DEFAULT_PROFILE: JPEG_Profile = JPEG_Profile::Baseline;
/// Size of an APP0 RGB thumbnail palette.
pub const THUMBNAIL_PALETTE_SIZE: usize = 768;
/// DCT block edge length.
pub const BLOCK_SIZE: usize = 8;
/// Number of coefficients in one DCT block.
pub const COEFFICIENT_COUNT: usize = BLOCK_SIZE * BLOCK_SIZE;
/// Maximum JPEG segment payload (length minus two).
pub const SEGMENT_MAX_SIZE: usize = 65533;
/// Maximum number of image components.
pub const MAX_COMPONENTS: usize = 4;

///
pub type Color_Space = JPEG_Color_Space;
/// Public subsampling alias.
pub type Subsampling = JPEG_Subsampling;
/// Public profile alias.
pub type Profile = JPEG_Profile;
/// Public entropy-coding alias.
pub type Entropy_Coding = JPEG_Entropy_Coding;
/// Public lossless-predictor alias.
pub type Lossless_Predictor = JPEG_Lossless_Predictor;
/// Public save-options alias.
pub type Save_Options<'a> = JPEG_Save_Options<'a>;
/// Public segment alias.
pub type Segment = JPEG_Segment;
/// Public options alias.
pub type Image_Options = Options;

/// Unified error enum for this standalone JPEG crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// No error.
    None,
    /// Unsupported option.
    Unsupported_Option,
    /// Unable to read file.
    Unable_To_Read_File,
    /// Unable to write file.
    Unable_To_Write_File,
    /// Unsupported format.
    Unsupported_Format,
    /// Invalid signature.
    Invalid_Signature,
    /// Invalid input image.
    Invalid_Input_Image,
    /// Dimensions exceed the limit.
    Image_Dimensions_Too_Large,
    /// Invalid image dimensions.
    Invalid_Image_Dimensions,
    /// Invalid number of channels.
    Invalid_Number_Of_Channels,
    /// Image does not adhere to spec.
    Image_Does_Not_Adhere_to_Spec,
    /// Invalid image depth.
    Invalid_Image_Depth,
    /// Invalid bit depth.
    Invalid_Bit_Depth,
    /// Invalid colour space.
    Invalid_Color_Space,
    /// Corrupt input.
    Corrupt,
    /// Invalid output buffer.
    Invalid_Output,
    /// Allocation or resize failure.
    Unable_To_Allocate_Or_Resize,
    /// Duplicate SOI marker.
    Duplicate_SOI_Marker,
    /// Invalid JFXX extension code.
    Invalid_JFXX_Extension_Code,
    /// SOS before SOF.
    Encountered_SOS_Before_SOF,
    /// Invalid quantization table precision.
    Invalid_Quantization_Table_Precision,
    /// Invalid quantization table index.
    Invalid_Quantization_Table_Index,
    /// Invalid Huffman coefficient type.
    Invalid_Huffman_Coefficient_Type,
    /// Invalid Huffman table index.
    Invalid_Huffman_Table_Index,
    /// Unsupported frame type.
    Unsupported_Frame_Type,
    /// Invalid frame bit depth combo.
    Invalid_Frame_Bit_Depth_Combo,
    /// Invalid sampling factor.
    Invalid_Sampling_Factor,
    /// Unsupported 12-bit depth.
    Unsupported_12_Bit_Depth,
    /// Multiple SOS markers.
    Multiple_SOS_Markers,
    /// Encountered RST outside ECS.
    Encountered_RST_Marker_Outside_ECS,
    /// Extra data after SOS.
    Extra_Data_After_SOS,
    /// Invalid thumbnail size.
    Invalid_Thumbnail_Size,
    /// Too many Huffman symbols.
    Huffman_Symbols_Exceeds_Max,
    /// Invalid Huffman table.
    Invalid_Huffman_Table,
    /// Missing Huffman table.
    Missing_Huffman_Table,
    /// Missing quantization table.
    Missing_Quantization_Table,
    /// Invalid scan parameters.
    Invalid_Scan_Parameters,
    /// Invalid component.
    Invalid_Component,
    /// Missing image data.
    Missing_Image_Data,
    /// Missing DNL marker.
    Missing_DNL_Marker,
    /// DNL needs a seekable stream.
    DNL_Requires_Seekable_Stream,
    /// Incompatible options.
    Incompatible_Options,
    /// Clean end of input.
    EOF,
    /// Unexpected end of input.
    Unexpected_EOF,
    /// Short input buffer.
    Short_Buffer,
    /// Buffer full.
    Buffer_Full,
    /// No progress.
    No_Progress,
    /// Invalid offset.
    Invalid_Offset,
    /// Unsupported operation.
    Unsupported,
    /// Out of memory.
    Out_Of_Memory,
    /// Stream too short.
    Stream_Too_Short,
}

/// Maps an I/O error into the public JPEG error enum.
pub(crate) fn map_io_error(err: compress::IoError) -> Error {
    match err {
        compress::IoError::None => return Error::None,
        compress::IoError::EOF => return Error::EOF,
        compress::IoError::Unexpected_EOF => return Error::Unexpected_EOF,
        compress::IoError::Short_Buffer => return Error::Short_Buffer,
        compress::IoError::Buffer_Full => return Error::Buffer_Full,
        compress::IoError::No_Progress => return Error::No_Progress,
        compress::IoError::Unsupported => return Error::Unsupported,
        compress::IoError::Invalid_Offset => return Error::Invalid_Offset,
        compress::IoError::Permission_Denied => return Error::Unsupported,
        compress::IoError::Invalid_Whence => return Error::Invalid_Offset,
        compress::IoError::Short_Write => return Error::Invalid_Output,
        compress::IoError::Closed => return Error::EOF,
        compress::IoError::Unknown => return Error::Corrupt,
    }
}

/// DCT coefficient component used by `DCT_Image`.
#[derive(Clone, Debug)]
pub struct DCT_Component {
    /// Component identifier.
    pub id: u8,
    /// Horizontal sampling factor.
    pub h: i32,
    /// Vertical sampling factor.
    pub v: i32,
    /// Quantization table index.
    pub quant_index: u8,
    /// Blocks per row.
    pub blocks_w: i32,
    /// Block rows.
    pub blocks_h: i32,
    /// Allocated block stride.
    pub stride: i32,
    /// Allocated block rows.
    pub rows: i32,
    /// Zigzag-ordered coefficients.
    pub coefficients: Vec<i16>,
    /// Latched quantization table.
    pub quant: [u16; COEFFICIENT_COUNT],
}

impl Default for DCT_Component {
    fn default() -> DCT_Component {
        return DCT_Component {
            id: 0,
            h: 0,
            v: 0,
            quant_index: 0,
            blocks_w: 0,
            blocks_h: 0,
            stride: 0,
            rows: 0,
            coefficients: Vec::new(),
            quant: [0u16; COEFFICIENT_COUNT],
        };
    }
}

/// Decoded DCT coefficients and segments.
#[derive(Clone, Debug)]
pub struct DCT_Image {
    /// Image width.
    pub width: i32,
    /// Image height.
    pub height: i32,
    /// Sample precision.
    pub precision: i32,
    /// Resolved colour space.
    pub color_space: Color_Space,
    /// Number of components.
    pub component_count: i32,
    /// Maximum horizontal sampling factor.
    pub hmax: i32,
    /// Maximum vertical sampling factor.
    pub vmax: i32,
    /// MCU columns.
    pub mcux: i32,
    /// MCU rows.
    pub mcuy: i32,
    /// Component descriptors.
    pub components: [DCT_Component; MAX_COMPONENTS],
    /// Preserved APP/COM segments.
    pub segments: Vec<Segment>,
}

impl Default for DCT_Image {
    fn default() -> DCT_Image {
        return DCT_Image {
            width: 0,
            height: 0,
            precision: 0,
            color_space: JPEG_Color_Space::Gray,
            component_count: 0,
            hmax: 0,
            vmax: 0,
            mcux: 0,
            mcuy: 0,
            components: [
                DCT_Component::default(),
                DCT_Component::default(),
                DCT_Component::default(),
                DCT_Component::default(),
            ],
            segments: Vec::new(),
        };
    }
}

/// Huffman lookahead bits.
pub(crate) const HUFFMAN_LOOKAHEAD: u32 = 9;

/// Huffman decoding table.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Huffman_Table {
    pub lookup: [u16; 1 << HUFFMAN_LOOKAHEAD],
    pub max_code: [i32; 17],
    pub value_offset: [i32; 17],
    pub symbols: [u8; 256],
    pub defined: bool,
}

impl Default for Huffman_Table {
    fn default() -> Huffman_Table {
        return Huffman_Table {
            lookup: [0u16; 1 << HUFFMAN_LOOKAHEAD],
            max_code: [0i32; 17],
            value_offset: [0i32; 17],
            symbols: [0u8; 256],
            defined: false,
        };
    }
}

/// Per-component decoder state.
#[derive(Clone, Debug)]
pub(crate) struct Component {
    pub id: u8,
    pub h: i32,
    pub v: i32,
    pub quant_index: u8,
    pub dc_table: u8,
    pub ac_table: u8,
    pub width: i32,
    pub height: i32,
    pub blocks_w: i32,
    pub blocks_h: i32,
    pub stride: i32,
    pub rows: i32,
    pub coefficients: Vec<i16>,
    pub quant: [u16; COEFFICIENT_COUNT],
    pub quant_latched: bool,
    pub dc_pred: i32,
    pub dc_context: i32,
    pub plane: Vec<u8>,
    pub plane16: Vec<u16>,
    pub plane_stride: i32,
}

impl Default for Component {
    fn default() -> Component {
        return Component {
            id: 0,
            h: 0,
            v: 0,
            quant_index: 0,
            dc_table: 0,
            ac_table: 0,
            width: 0,
            height: 0,
            blocks_w: 0,
            blocks_h: 0,
            stride: 0,
            rows: 0,
            coefficients: Vec::new(),
            quant: [0u16; COEFFICIENT_COUNT],
            quant_latched: false,
            dc_pred: 0,
            dc_context: 0,
            plane: Vec::new(),
            plane16: Vec::new(),
            plane_stride: 0,
        };
    }
}

/// Hierarchical reference component state.
#[derive(Clone, Debug, Default)]
pub(crate) struct Reference {
    pub id: u8,
    pub h: i32,
    pub v: i32,
    pub plane: Vec<u16>,
    pub width: i32,
    pub height: i32,
    pub stride: i32,
    pub closed: bool,
}

/// Number of arithmetic DC statistics bins.
pub(crate) const ARITH_DC_BINS: usize = 158;
/// Number of arithmetic AC statistics bins.
pub(crate) const ARITH_AC_BINS: usize = 245;

/// Arithmetic probability state entry.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Arith_State {
    pub qe: u32,
    pub mps: u8,
    pub lps: u8,
}

/// Decoder state.
pub(crate) struct Decoder {
    /// Complete input bytes, owned so parsing stays safe and borrow-free.
    pub data: Vec<u8>,
    /// Current read position in `data`.
    pub pos: usize,
    ///
    pub seekable: bool,
    ///
    pub is_memory: bool,
    pub bits: u64,
    pub count: u32,
    pub stopped: bool,
    pub huffman: [[Huffman_Table; 4]; 2],
    pub quant: [[u16; COEFFICIENT_COUNT]; 4],
    pub quant_defined: [bool; 4],
    pub components: [Component; MAX_COMPONENTS],
    pub component_count: i32,
    pub hmax: i32,
    pub vmax: i32,
    pub mcux: i32,
    pub mcuy: i32,
    pub progressive: bool,
    pub lossless: bool,
    pub wide: bool,
    pub precision: i32,
    pub dc_limit: i32,
    pub height_from_dnl: bool,
    pub restart_interval: i32,
    pub eobrun: i32,
    pub jfif: bool,
    pub adobe: bool,
    pub adobe_transform: u8,
    pub scans: i32,
    pub keep_coefficients: bool,
    pub arithmetic: bool,
    pub arith_c: u64,
    pub arith_a: u32,
    pub arith_ct: u32,
    pub arith_l: [u8; 4],
    pub arith_u: [u8; 4],
    pub arith_kx: [u8; 4],
    pub dc_stats: [[u8; ARITH_DC_BINS]; 4],
    pub ac_stats: [[u8; ARITH_AC_BINS]; 4],
    pub hierarchical: bool,
    pub differential: bool,
    pub hier_lossless: bool,
    pub frame_open: bool,
    pub expand_h: bool,
    pub expand_v: bool,
    pub frame_expand_h: bool,
    pub frame_expand_v: bool,
    pub final_width: i32,
    pub final_height: i32,
    pub final_hmax: i32,
    pub final_vmax: i32,
    pub references: [Reference; MAX_COMPONENTS],
    pub reference_count: i32,
}

impl Default for Decoder {
    fn default() -> Decoder {
        return Decoder {
            data: Vec::new(),
            pos: 0,
            seekable: false,
            is_memory: false,
            bits: 0,
            count: 0,
            stopped: false,
            huffman: [[Huffman_Table::default(); 4]; 2],
            quant: [[0u16; COEFFICIENT_COUNT]; 4],
            quant_defined: [false; 4],
            components: [
                Component::default(),
                Component::default(),
                Component::default(),
                Component::default(),
            ],
            component_count: 0,
            hmax: 0,
            vmax: 0,
            mcux: 0,
            mcuy: 0,
            progressive: false,
            lossless: false,
            wide: false,
            precision: 0,
            dc_limit: 0,
            height_from_dnl: false,
            restart_interval: 0,
            eobrun: 0,
            jfif: false,
            adobe: false,
            adobe_transform: 0,
            scans: 0,
            keep_coefficients: false,
            arithmetic: false,
            arith_c: 0,
            arith_a: 0,
            arith_ct: 0,
            arith_l: [0u8; 4],
            arith_u: [0u8; 4],
            arith_kx: [0u8; 4],
            dc_stats: [[0u8; ARITH_DC_BINS]; 4],
            ac_stats: [[0u8; ARITH_AC_BINS]; 4],
            hierarchical: false,
            differential: false,
            hier_lossless: false,
            frame_open: false,
            expand_h: false,
            expand_v: false,
            frame_expand_h: false,
            frame_expand_v: false,
            final_width: 0,
            final_height: 0,
            final_hmax: 0,
            final_vmax: 0,
            references: [
                Reference::default(),
                Reference::default(),
                Reference::default(),
                Reference::default(),
            ],
            reference_count: 0,
        };
    }
}

/// Zigzag coefficient ordering.
pub(crate) const zigzag: [u8; COEFFICIENT_COUNT] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20,
    13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59,
    52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

/// Lossless difference sentinel.
pub(crate) const LOSSLESS_DIFFERENCE_32768: u32 = 16;
/// Lossless predictor row state.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Lossless_Rows {
    pub predictor: i32,
    pub pt: i32,
    pub initial: u16,
    pub maxval: u16,
    pub needs_scale: bool,
    pub differential: bool,
}

/// Encoder save component.
#[derive(Clone, Debug, Default)]
pub(crate) struct Save_Component {
    pub id: u8,
    pub h: i32,
    pub v: i32,
    pub quant_table: i32,
    pub table: i32,
    pub stride: i32,
    pub rows: i32,
    pub blocks_w: i32,
    pub blocks_h: i32,
    pub coefficients: Vec<i16>,
    pub dc_pred: i32,
    pub dc_context: i32,
}

/// Huffman table specification.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Huffman_Spec {
    pub bits: [u8; 16],
    pub values: [u8; 256],
    pub count: i32,
}

impl Default for Huffman_Spec {
    fn default() -> Huffman_Spec {
        return Huffman_Spec {
            bits: [0u8; 16],
            values: [0u8; 256],
            count: 0,
        };
    }
}

/// Encoder Huffman code table.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Huffman_Code {
    pub code: [u16; 256],
    pub size: [u8; 256],
}

impl Default for Huffman_Code {
    fn default() -> Huffman_Code {
        return Huffman_Code {
            code: [0u16; 256],
            size: [0u8; 256],
        };
    }
}

/// One JPEG scan description.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Scan {
    pub count: i32,
    pub components: [i32; MAX_COMPONENTS],
    pub ss: i32,
    pub se: i32,
    pub ah: i32,
    pub al: i32,
}

/// Encoder state.
#[derive(Clone, Debug)]
pub(crate) struct Encoder {
    pub output: Vec<u8>,
    pub pos: usize,
    pub failed: bool,
    pub progressive: bool,
    pub store: bool,
    pub lossless: bool,
    pub precision: i32,
    pub color_space: Color_Space,
    pub width: i32,
    pub height: i32,
    pub bits: u64,
    pub count: u32,
    pub components: [Save_Component; MAX_COMPONENTS],
    pub component_count: i32,
    pub table_count: i32,
    pub hmax: i32,
    pub vmax: i32,
    pub mcux: i32,
    pub mcuy: i32,
    pub restart_rows: i32,
    pub restart: i32,
    pub quant: [[u16; COEFFICIENT_COUNT]; MAX_COMPONENTS],
    pub divisors: [[f32; COEFFICIENT_COUNT]; 2],
    pub codes: [[Huffman_Code; MAX_COMPONENTS]; 2],
    pub frequencies: [[[u32; 257]; MAX_COMPONENTS]; 2],
    pub ac_table: i32,
    pub eobrun: i32,
    pub corrections: Vec<u8>,
    pub strip: Vec<f32>,
    pub arithmetic: bool,
    pub arith_c: u32,
    pub arith_a: u32,
    pub arith_ct: u32,
    pub arith_start: usize,
    pub dc_stats: [[u8; ARITH_DC_BINS]; MAX_COMPONENTS],
    pub ac_stats: [[u8; ARITH_AC_BINS]; MAX_COMPONENTS],
}

impl Default for Encoder {
    fn default() -> Encoder {
        return Encoder {
            output: Vec::new(),
            pos: 0,
            failed: false,
            progressive: false,
            store: false,
            lossless: false,
            precision: 0,
            color_space: JPEG_Color_Space::Gray,
            width: 0,
            height: 0,
            bits: 0,
            count: 0,
            components: [
                Save_Component::default(),
                Save_Component::default(),
                Save_Component::default(),
                Save_Component::default(),
            ],
            component_count: 0,
            table_count: 0,
            hmax: 0,
            vmax: 0,
            mcux: 0,
            mcuy: 0,
            restart_rows: 0,
            restart: 0,
            quant: [[0u16; COEFFICIENT_COUNT]; MAX_COMPONENTS],
            divisors: [[0.0f32; COEFFICIENT_COUNT]; 2],
            codes: [[Huffman_Code::default(); MAX_COMPONENTS]; 2],
            frequencies: [[[0u32; 257]; MAX_COMPONENTS]; 2],
            ac_table: 0,
            eobrun: 0,
            corrections: Vec::new(),
            strip: Vec::new(),
            arithmetic: false,
            arith_c: 0,
            arith_a: 0,
            arith_ct: 0,
            arith_start: 0,
            dc_stats: [[0u8; ARITH_DC_BINS]; MAX_COMPONENTS],
            ac_stats: [[0u8; ARITH_AC_BINS]; MAX_COMPONENTS],
        };
    }
}

/// Arithmetic encoder state snapshot.
pub(crate) const SAVE_ARITH_KX: usize = 5;
/// Maximum progressive scans the encoder emits.
pub(crate) const SAVE_MAX_SCANS: usize = 24;
/// EOB run maximum.
pub(crate) const EOBRUN_MAX: i32 = 0x7FFF;
/// Maximum JPEG image dimension.
pub(crate) const SAVE_MAX_DIMENSION: i32 = 65535;

/// Standard luma quantization table.
pub const QUANT_LUMA: [u16; COEFFICIENT_COUNT] = [
    16, 11, 10, 16, 24, 40, 51, 61, 12, 12, 14, 19, 26, 58, 60, 55, 14, 13, 16, 24, 40, 57, 69, 56,
    14, 17, 22, 29, 51, 87, 80, 62, 18, 22, 37, 56, 68, 109, 103, 77, 24, 35, 55, 64, 81, 104, 113,
    92, 49, 64, 78, 87, 103, 121, 120, 101, 72, 92, 95, 98, 112, 100, 103, 99,
];

/// Standard chroma quantization table.
pub const QUANT_CHROMA: [u16; COEFFICIENT_COUNT] = [
    17, 18, 24, 47, 99, 99, 99, 99, 18, 21, 26, 66, 99, 99, 99, 99, 24, 26, 56, 99, 99, 99, 99, 99,
    47, 66, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99,
    99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99,
];

pub(crate) const DC_LUMA_BITS: [u8; 16] = [0, 1, 5, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0];
pub(crate) const DC_CHROMA_BITS: [u8; 16] = [0, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0];
pub(crate) const DC_VALUES: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
pub(crate) const AC_LUMA_BITS: [u8; 16] = [0, 2, 1, 3, 3, 2, 4, 3, 5, 5, 4, 4, 0, 0, 1, 0x7D];
pub(crate) const AC_LUMA_VALUES: [u8; 162] = [
    0x01, 0x02, 0x03, 0x00, 0x04, 0x11, 0x05, 0x12, 0x21, 0x31, 0x41, 0x06, 0x13, 0x51, 0x61, 0x07,
    0x22, 0x71, 0x14, 0x32, 0x81, 0x91, 0xA1, 0x08, 0x23, 0x42, 0xB1, 0xC1, 0x15, 0x52, 0xD1, 0xF0,
    0x24, 0x33, 0x62, 0x72, 0x82, 0x09, 0x0A, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x25, 0x26, 0x27, 0x28,
    0x29, 0x2A, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3A, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49,
    0x4A, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5A, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69,
    0x6A, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7A, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89,
    0x8A, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9A, 0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA7,
    0xA8, 0xA9, 0xAA, 0xB2, 0xB3, 0xB4, 0xB5, 0xB6, 0xB7, 0xB8, 0xB9, 0xBA, 0xC2, 0xC3, 0xC4, 0xC5,
    0xC6, 0xC7, 0xC8, 0xC9, 0xCA, 0xD2, 0xD3, 0xD4, 0xD5, 0xD6, 0xD7, 0xD8, 0xD9, 0xDA, 0xE1, 0xE2,
    0xE3, 0xE4, 0xE5, 0xE6, 0xE7, 0xE8, 0xE9, 0xEA, 0xF1, 0xF2, 0xF3, 0xF4, 0xF5, 0xF6, 0xF7, 0xF8,
    0xF9, 0xFA,
];
pub(crate) const AC_CHROMA_BITS: [u8; 16] = [0, 2, 1, 2, 4, 4, 3, 4, 7, 5, 4, 4, 0, 1, 2, 0x77];
pub(crate) const AC_CHROMA_VALUES: [u8; 162] = [
    0x00, 0x01, 0x02, 0x03, 0x11, 0x04, 0x05, 0x21, 0x31, 0x06, 0x12, 0x41, 0x51, 0x07, 0x61, 0x71,
    0x13, 0x22, 0x32, 0x81, 0x08, 0x14, 0x42, 0x91, 0xA1, 0xB1, 0xC1, 0x09, 0x23, 0x33, 0x52, 0xF0,
    0x15, 0x62, 0x72, 0xD1, 0x0A, 0x16, 0x24, 0x34, 0xE1, 0x25, 0xF1, 0x17, 0x18, 0x19, 0x1A, 0x26,
    0x27, 0x28, 0x29, 0x2A, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3A, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48,
    0x49, 0x4A, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5A, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68,
    0x69, 0x6A, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7A, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87,
    0x88, 0x89, 0x8A, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9A, 0xA2, 0xA3, 0xA4, 0xA5,
    0xA6, 0xA7, 0xA8, 0xA9, 0xAA, 0xB2, 0xB3, 0xB4, 0xB5, 0xB6, 0xB7, 0xB8, 0xB9, 0xBA, 0xC2, 0xC3,
    0xC4, 0xC5, 0xC6, 0xC7, 0xC8, 0xC9, 0xCA, 0xD2, 0xD3, 0xD4, 0xD5, 0xD6, 0xD7, 0xD8, 0xD9, 0xDA,
    0xE2, 0xE3, 0xE4, 0xE5, 0xE6, 0xE7, 0xE8, 0xE9, 0xEA, 0xF2, 0xF3, 0xF4, 0xF5, 0xF6, 0xF7, 0xF8,
    0xF9, 0xFA,
];

/// Arithmetic probability state table (ISO 10918-1).
pub(crate) const ARITH_STATES: [Arith_State; 256] = [
    Arith_State {
        qe: 0x5A1D,
        mps: 0x01,
        lps: 0x81,
    },
    Arith_State {
        qe: 0x2586,
        mps: 0x02,
        lps: 0x0E,
    },
    Arith_State {
        qe: 0x1114,
        mps: 0x03,
        lps: 0x10,
    },
    Arith_State {
        qe: 0x080B,
        mps: 0x04,
        lps: 0x12,
    },
    Arith_State {
        qe: 0x03D8,
        mps: 0x05,
        lps: 0x14,
    },
    Arith_State {
        qe: 0x01DA,
        mps: 0x06,
        lps: 0x17,
    },
    Arith_State {
        qe: 0x00E5,
        mps: 0x07,
        lps: 0x19,
    },
    Arith_State {
        qe: 0x006F,
        mps: 0x08,
        lps: 0x1C,
    },
    Arith_State {
        qe: 0x0036,
        mps: 0x09,
        lps: 0x1E,
    },
    Arith_State {
        qe: 0x001A,
        mps: 0x0A,
        lps: 0x21,
    },
    Arith_State {
        qe: 0x000D,
        mps: 0x0B,
        lps: 0x23,
    },
    Arith_State {
        qe: 0x0006,
        mps: 0x0C,
        lps: 0x09,
    },
    Arith_State {
        qe: 0x0003,
        mps: 0x0D,
        lps: 0x0A,
    },
    Arith_State {
        qe: 0x0001,
        mps: 0x0D,
        lps: 0x0C,
    },
    Arith_State {
        qe: 0x5A7F,
        mps: 0x0F,
        lps: 0x8F,
    },
    Arith_State {
        qe: 0x3F25,
        mps: 0x10,
        lps: 0x24,
    },
    Arith_State {
        qe: 0x2CF2,
        mps: 0x11,
        lps: 0x26,
    },
    Arith_State {
        qe: 0x207C,
        mps: 0x12,
        lps: 0x27,
    },
    Arith_State {
        qe: 0x17B9,
        mps: 0x13,
        lps: 0x28,
    },
    Arith_State {
        qe: 0x1182,
        mps: 0x14,
        lps: 0x2A,
    },
    Arith_State {
        qe: 0x0CEF,
        mps: 0x15,
        lps: 0x2B,
    },
    Arith_State {
        qe: 0x09A1,
        mps: 0x16,
        lps: 0x2D,
    },
    Arith_State {
        qe: 0x072F,
        mps: 0x17,
        lps: 0x2E,
    },
    Arith_State {
        qe: 0x055C,
        mps: 0x18,
        lps: 0x30,
    },
    Arith_State {
        qe: 0x0406,
        mps: 0x19,
        lps: 0x31,
    },
    Arith_State {
        qe: 0x0303,
        mps: 0x1A,
        lps: 0x33,
    },
    Arith_State {
        qe: 0x0240,
        mps: 0x1B,
        lps: 0x34,
    },
    Arith_State {
        qe: 0x01B1,
        mps: 0x1C,
        lps: 0x36,
    },
    Arith_State {
        qe: 0x0144,
        mps: 0x1D,
        lps: 0x38,
    },
    Arith_State {
        qe: 0x00F5,
        mps: 0x1E,
        lps: 0x39,
    },
    Arith_State {
        qe: 0x00B7,
        mps: 0x1F,
        lps: 0x3B,
    },
    Arith_State {
        qe: 0x008A,
        mps: 0x20,
        lps: 0x3C,
    },
    Arith_State {
        qe: 0x0068,
        mps: 0x21,
        lps: 0x3E,
    },
    Arith_State {
        qe: 0x004E,
        mps: 0x22,
        lps: 0x3F,
    },
    Arith_State {
        qe: 0x003B,
        mps: 0x23,
        lps: 0x20,
    },
    Arith_State {
        qe: 0x002C,
        mps: 0x09,
        lps: 0x21,
    },
    Arith_State {
        qe: 0x5AE1,
        mps: 0x25,
        lps: 0xA5,
    },
    Arith_State {
        qe: 0x484C,
        mps: 0x26,
        lps: 0x40,
    },
    Arith_State {
        qe: 0x3A0D,
        mps: 0x27,
        lps: 0x41,
    },
    Arith_State {
        qe: 0x2EF1,
        mps: 0x28,
        lps: 0x43,
    },
    Arith_State {
        qe: 0x261F,
        mps: 0x29,
        lps: 0x44,
    },
    Arith_State {
        qe: 0x1F33,
        mps: 0x2A,
        lps: 0x45,
    },
    Arith_State {
        qe: 0x19A8,
        mps: 0x2B,
        lps: 0x46,
    },
    Arith_State {
        qe: 0x1518,
        mps: 0x2C,
        lps: 0x48,
    },
    Arith_State {
        qe: 0x1177,
        mps: 0x2D,
        lps: 0x49,
    },
    Arith_State {
        qe: 0x0E74,
        mps: 0x2E,
        lps: 0x4A,
    },
    Arith_State {
        qe: 0x0BFB,
        mps: 0x2F,
        lps: 0x4B,
    },
    Arith_State {
        qe: 0x09F8,
        mps: 0x30,
        lps: 0x4D,
    },
    Arith_State {
        qe: 0x0861,
        mps: 0x31,
        lps: 0x4E,
    },
    Arith_State {
        qe: 0x0706,
        mps: 0x32,
        lps: 0x4F,
    },
    Arith_State {
        qe: 0x05CD,
        mps: 0x33,
        lps: 0x30,
    },
    Arith_State {
        qe: 0x04DE,
        mps: 0x34,
        lps: 0x32,
    },
    Arith_State {
        qe: 0x040F,
        mps: 0x35,
        lps: 0x32,
    },
    Arith_State {
        qe: 0x0363,
        mps: 0x36,
        lps: 0x33,
    },
    Arith_State {
        qe: 0x02D4,
        mps: 0x37,
        lps: 0x34,
    },
    Arith_State {
        qe: 0x025C,
        mps: 0x38,
        lps: 0x35,
    },
    Arith_State {
        qe: 0x01F8,
        mps: 0x39,
        lps: 0x36,
    },
    Arith_State {
        qe: 0x01A4,
        mps: 0x3A,
        lps: 0x37,
    },
    Arith_State {
        qe: 0x0160,
        mps: 0x3B,
        lps: 0x38,
    },
    Arith_State {
        qe: 0x0125,
        mps: 0x3C,
        lps: 0x39,
    },
    Arith_State {
        qe: 0x00F6,
        mps: 0x3D,
        lps: 0x3A,
    },
    Arith_State {
        qe: 0x00CB,
        mps: 0x3E,
        lps: 0x3B,
    },
    Arith_State {
        qe: 0x00AB,
        mps: 0x3F,
        lps: 0x3D,
    },
    Arith_State {
        qe: 0x008F,
        mps: 0x20,
        lps: 0x3D,
    },
    Arith_State {
        qe: 0x5B12,
        mps: 0x41,
        lps: 0xC1,
    },
    Arith_State {
        qe: 0x4D04,
        mps: 0x42,
        lps: 0x50,
    },
    Arith_State {
        qe: 0x412C,
        mps: 0x43,
        lps: 0x51,
    },
    Arith_State {
        qe: 0x37D8,
        mps: 0x44,
        lps: 0x52,
    },
    Arith_State {
        qe: 0x2FE8,
        mps: 0x45,
        lps: 0x53,
    },
    Arith_State {
        qe: 0x293C,
        mps: 0x46,
        lps: 0x54,
    },
    Arith_State {
        qe: 0x2379,
        mps: 0x47,
        lps: 0x56,
    },
    Arith_State {
        qe: 0x1EDF,
        mps: 0x48,
        lps: 0x57,
    },
    Arith_State {
        qe: 0x1AA9,
        mps: 0x49,
        lps: 0x57,
    },
    Arith_State {
        qe: 0x174E,
        mps: 0x4A,
        lps: 0x48,
    },
    Arith_State {
        qe: 0x1424,
        mps: 0x4B,
        lps: 0x48,
    },
    Arith_State {
        qe: 0x119C,
        mps: 0x4C,
        lps: 0x4A,
    },
    Arith_State {
        qe: 0x0F6B,
        mps: 0x4D,
        lps: 0x4A,
    },
    Arith_State {
        qe: 0x0D51,
        mps: 0x4E,
        lps: 0x4B,
    },
    Arith_State {
        qe: 0x0BB6,
        mps: 0x4F,
        lps: 0x4D,
    },
    Arith_State {
        qe: 0x0A40,
        mps: 0x30,
        lps: 0x4D,
    },
    Arith_State {
        qe: 0x5832,
        mps: 0x51,
        lps: 0xD0,
    },
    Arith_State {
        qe: 0x4D1C,
        mps: 0x52,
        lps: 0x58,
    },
    Arith_State {
        qe: 0x438E,
        mps: 0x53,
        lps: 0x59,
    },
    Arith_State {
        qe: 0x3BDD,
        mps: 0x54,
        lps: 0x5A,
    },
    Arith_State {
        qe: 0x34EE,
        mps: 0x55,
        lps: 0x5B,
    },
    Arith_State {
        qe: 0x2EAE,
        mps: 0x56,
        lps: 0x5C,
    },
    Arith_State {
        qe: 0x299A,
        mps: 0x57,
        lps: 0x5D,
    },
    Arith_State {
        qe: 0x2516,
        mps: 0x47,
        lps: 0x56,
    },
    Arith_State {
        qe: 0x5570,
        mps: 0x59,
        lps: 0xD8,
    },
    Arith_State {
        qe: 0x4CA9,
        mps: 0x5A,
        lps: 0x5F,
    },
    Arith_State {
        qe: 0x44D9,
        mps: 0x5B,
        lps: 0x60,
    },
    Arith_State {
        qe: 0x3E22,
        mps: 0x5C,
        lps: 0x61,
    },
    Arith_State {
        qe: 0x3824,
        mps: 0x5D,
        lps: 0x63,
    },
    Arith_State {
        qe: 0x32B4,
        mps: 0x5E,
        lps: 0x63,
    },
    Arith_State {
        qe: 0x2E17,
        mps: 0x56,
        lps: 0x5D,
    },
    Arith_State {
        qe: 0x56A8,
        mps: 0x60,
        lps: 0xDF,
    },
    Arith_State {
        qe: 0x4F46,
        mps: 0x61,
        lps: 0x65,
    },
    Arith_State {
        qe: 0x47E5,
        mps: 0x62,
        lps: 0x66,
    },
    Arith_State {
        qe: 0x41CF,
        mps: 0x63,
        lps: 0x67,
    },
    Arith_State {
        qe: 0x3C3D,
        mps: 0x64,
        lps: 0x68,
    },
    Arith_State {
        qe: 0x375E,
        mps: 0x5D,
        lps: 0x63,
    },
    Arith_State {
        qe: 0x5231,
        mps: 0x66,
        lps: 0x69,
    },
    Arith_State {
        qe: 0x4C0F,
        mps: 0x67,
        lps: 0x6A,
    },
    Arith_State {
        qe: 0x4639,
        mps: 0x68,
        lps: 0x6B,
    },
    Arith_State {
        qe: 0x415E,
        mps: 0x63,
        lps: 0x67,
    },
    Arith_State {
        qe: 0x5627,
        mps: 0x6A,
        lps: 0xE9,
    },
    Arith_State {
        qe: 0x50E7,
        mps: 0x6B,
        lps: 0x6C,
    },
    Arith_State {
        qe: 0x4B85,
        mps: 0x67,
        lps: 0x6D,
    },
    Arith_State {
        qe: 0x5597,
        mps: 0x6D,
        lps: 0x6E,
    },
    Arith_State {
        qe: 0x504F,
        mps: 0x6B,
        lps: 0x6F,
    },
    Arith_State {
        qe: 0x5A10,
        mps: 0x6F,
        lps: 0xEE,
    },
    Arith_State {
        qe: 0x5522,
        mps: 0x6D,
        lps: 0x70,
    },
    Arith_State {
        qe: 0x59EB,
        mps: 0x6F,
        lps: 0xF0,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x5A1D,
        mps: 0x81,
        lps: 0x01,
    },
    Arith_State {
        qe: 0x2586,
        mps: 0x82,
        lps: 0x8E,
    },
    Arith_State {
        qe: 0x1114,
        mps: 0x83,
        lps: 0x90,
    },
    Arith_State {
        qe: 0x080B,
        mps: 0x84,
        lps: 0x92,
    },
    Arith_State {
        qe: 0x03D8,
        mps: 0x85,
        lps: 0x94,
    },
    Arith_State {
        qe: 0x01DA,
        mps: 0x86,
        lps: 0x97,
    },
    Arith_State {
        qe: 0x00E5,
        mps: 0x87,
        lps: 0x99,
    },
    Arith_State {
        qe: 0x006F,
        mps: 0x88,
        lps: 0x9C,
    },
    Arith_State {
        qe: 0x0036,
        mps: 0x89,
        lps: 0x9E,
    },
    Arith_State {
        qe: 0x001A,
        mps: 0x8A,
        lps: 0xA1,
    },
    Arith_State {
        qe: 0x000D,
        mps: 0x8B,
        lps: 0xA3,
    },
    Arith_State {
        qe: 0x0006,
        mps: 0x8C,
        lps: 0x89,
    },
    Arith_State {
        qe: 0x0003,
        mps: 0x8D,
        lps: 0x8A,
    },
    Arith_State {
        qe: 0x0001,
        mps: 0x8D,
        lps: 0x8C,
    },
    Arith_State {
        qe: 0x5A7F,
        mps: 0x8F,
        lps: 0x0F,
    },
    Arith_State {
        qe: 0x3F25,
        mps: 0x90,
        lps: 0xA4,
    },
    Arith_State {
        qe: 0x2CF2,
        mps: 0x91,
        lps: 0xA6,
    },
    Arith_State {
        qe: 0x207C,
        mps: 0x92,
        lps: 0xA7,
    },
    Arith_State {
        qe: 0x17B9,
        mps: 0x93,
        lps: 0xA8,
    },
    Arith_State {
        qe: 0x1182,
        mps: 0x94,
        lps: 0xAA,
    },
    Arith_State {
        qe: 0x0CEF,
        mps: 0x95,
        lps: 0xAB,
    },
    Arith_State {
        qe: 0x09A1,
        mps: 0x96,
        lps: 0xAD,
    },
    Arith_State {
        qe: 0x072F,
        mps: 0x97,
        lps: 0xAE,
    },
    Arith_State {
        qe: 0x055C,
        mps: 0x98,
        lps: 0xB0,
    },
    Arith_State {
        qe: 0x0406,
        mps: 0x99,
        lps: 0xB1,
    },
    Arith_State {
        qe: 0x0303,
        mps: 0x9A,
        lps: 0xB3,
    },
    Arith_State {
        qe: 0x0240,
        mps: 0x9B,
        lps: 0xB4,
    },
    Arith_State {
        qe: 0x01B1,
        mps: 0x9C,
        lps: 0xB6,
    },
    Arith_State {
        qe: 0x0144,
        mps: 0x9D,
        lps: 0xB8,
    },
    Arith_State {
        qe: 0x00F5,
        mps: 0x9E,
        lps: 0xB9,
    },
    Arith_State {
        qe: 0x00B7,
        mps: 0x9F,
        lps: 0xBB,
    },
    Arith_State {
        qe: 0x008A,
        mps: 0xA0,
        lps: 0xBC,
    },
    Arith_State {
        qe: 0x0068,
        mps: 0xA1,
        lps: 0xBE,
    },
    Arith_State {
        qe: 0x004E,
        mps: 0xA2,
        lps: 0xBF,
    },
    Arith_State {
        qe: 0x003B,
        mps: 0xA3,
        lps: 0xA0,
    },
    Arith_State {
        qe: 0x002C,
        mps: 0x89,
        lps: 0xA1,
    },
    Arith_State {
        qe: 0x5AE1,
        mps: 0xA5,
        lps: 0x25,
    },
    Arith_State {
        qe: 0x484C,
        mps: 0xA6,
        lps: 0xC0,
    },
    Arith_State {
        qe: 0x3A0D,
        mps: 0xA7,
        lps: 0xC1,
    },
    Arith_State {
        qe: 0x2EF1,
        mps: 0xA8,
        lps: 0xC3,
    },
    Arith_State {
        qe: 0x261F,
        mps: 0xA9,
        lps: 0xC4,
    },
    Arith_State {
        qe: 0x1F33,
        mps: 0xAA,
        lps: 0xC5,
    },
    Arith_State {
        qe: 0x19A8,
        mps: 0xAB,
        lps: 0xC6,
    },
    Arith_State {
        qe: 0x1518,
        mps: 0xAC,
        lps: 0xC8,
    },
    Arith_State {
        qe: 0x1177,
        mps: 0xAD,
        lps: 0xC9,
    },
    Arith_State {
        qe: 0x0E74,
        mps: 0xAE,
        lps: 0xCA,
    },
    Arith_State {
        qe: 0x0BFB,
        mps: 0xAF,
        lps: 0xCB,
    },
    Arith_State {
        qe: 0x09F8,
        mps: 0xB0,
        lps: 0xCD,
    },
    Arith_State {
        qe: 0x0861,
        mps: 0xB1,
        lps: 0xCE,
    },
    Arith_State {
        qe: 0x0706,
        mps: 0xB2,
        lps: 0xCF,
    },
    Arith_State {
        qe: 0x05CD,
        mps: 0xB3,
        lps: 0xB0,
    },
    Arith_State {
        qe: 0x04DE,
        mps: 0xB4,
        lps: 0xB2,
    },
    Arith_State {
        qe: 0x040F,
        mps: 0xB5,
        lps: 0xB2,
    },
    Arith_State {
        qe: 0x0363,
        mps: 0xB6,
        lps: 0xB3,
    },
    Arith_State {
        qe: 0x02D4,
        mps: 0xB7,
        lps: 0xB4,
    },
    Arith_State {
        qe: 0x025C,
        mps: 0xB8,
        lps: 0xB5,
    },
    Arith_State {
        qe: 0x01F8,
        mps: 0xB9,
        lps: 0xB6,
    },
    Arith_State {
        qe: 0x01A4,
        mps: 0xBA,
        lps: 0xB7,
    },
    Arith_State {
        qe: 0x0160,
        mps: 0xBB,
        lps: 0xB8,
    },
    Arith_State {
        qe: 0x0125,
        mps: 0xBC,
        lps: 0xB9,
    },
    Arith_State {
        qe: 0x00F6,
        mps: 0xBD,
        lps: 0xBA,
    },
    Arith_State {
        qe: 0x00CB,
        mps: 0xBE,
        lps: 0xBB,
    },
    Arith_State {
        qe: 0x00AB,
        mps: 0xBF,
        lps: 0xBD,
    },
    Arith_State {
        qe: 0x008F,
        mps: 0xA0,
        lps: 0xBD,
    },
    Arith_State {
        qe: 0x5B12,
        mps: 0xC1,
        lps: 0x41,
    },
    Arith_State {
        qe: 0x4D04,
        mps: 0xC2,
        lps: 0xD0,
    },
    Arith_State {
        qe: 0x412C,
        mps: 0xC3,
        lps: 0xD1,
    },
    Arith_State {
        qe: 0x37D8,
        mps: 0xC4,
        lps: 0xD2,
    },
    Arith_State {
        qe: 0x2FE8,
        mps: 0xC5,
        lps: 0xD3,
    },
    Arith_State {
        qe: 0x293C,
        mps: 0xC6,
        lps: 0xD4,
    },
    Arith_State {
        qe: 0x2379,
        mps: 0xC7,
        lps: 0xD6,
    },
    Arith_State {
        qe: 0x1EDF,
        mps: 0xC8,
        lps: 0xD7,
    },
    Arith_State {
        qe: 0x1AA9,
        mps: 0xC9,
        lps: 0xD7,
    },
    Arith_State {
        qe: 0x174E,
        mps: 0xCA,
        lps: 0xC8,
    },
    Arith_State {
        qe: 0x1424,
        mps: 0xCB,
        lps: 0xC8,
    },
    Arith_State {
        qe: 0x119C,
        mps: 0xCC,
        lps: 0xCA,
    },
    Arith_State {
        qe: 0x0F6B,
        mps: 0xCD,
        lps: 0xCA,
    },
    Arith_State {
        qe: 0x0D51,
        mps: 0xCE,
        lps: 0xCB,
    },
    Arith_State {
        qe: 0x0BB6,
        mps: 0xCF,
        lps: 0xCD,
    },
    Arith_State {
        qe: 0x0A40,
        mps: 0xB0,
        lps: 0xCD,
    },
    Arith_State {
        qe: 0x5832,
        mps: 0xD1,
        lps: 0x50,
    },
    Arith_State {
        qe: 0x4D1C,
        mps: 0xD2,
        lps: 0xD8,
    },
    Arith_State {
        qe: 0x438E,
        mps: 0xD3,
        lps: 0xD9,
    },
    Arith_State {
        qe: 0x3BDD,
        mps: 0xD4,
        lps: 0xDA,
    },
    Arith_State {
        qe: 0x34EE,
        mps: 0xD5,
        lps: 0xDB,
    },
    Arith_State {
        qe: 0x2EAE,
        mps: 0xD6,
        lps: 0xDC,
    },
    Arith_State {
        qe: 0x299A,
        mps: 0xD7,
        lps: 0xDD,
    },
    Arith_State {
        qe: 0x2516,
        mps: 0xC7,
        lps: 0xD6,
    },
    Arith_State {
        qe: 0x5570,
        mps: 0xD9,
        lps: 0x58,
    },
    Arith_State {
        qe: 0x4CA9,
        mps: 0xDA,
        lps: 0xDF,
    },
    Arith_State {
        qe: 0x44D9,
        mps: 0xDB,
        lps: 0xE0,
    },
    Arith_State {
        qe: 0x3E22,
        mps: 0xDC,
        lps: 0xE1,
    },
    Arith_State {
        qe: 0x3824,
        mps: 0xDD,
        lps: 0xE3,
    },
    Arith_State {
        qe: 0x32B4,
        mps: 0xDE,
        lps: 0xE3,
    },
    Arith_State {
        qe: 0x2E17,
        mps: 0xD6,
        lps: 0xDD,
    },
    Arith_State {
        qe: 0x56A8,
        mps: 0xE0,
        lps: 0x5F,
    },
    Arith_State {
        qe: 0x4F46,
        mps: 0xE1,
        lps: 0xE5,
    },
    Arith_State {
        qe: 0x47E5,
        mps: 0xE2,
        lps: 0xE6,
    },
    Arith_State {
        qe: 0x41CF,
        mps: 0xE3,
        lps: 0xE7,
    },
    Arith_State {
        qe: 0x3C3D,
        mps: 0xE4,
        lps: 0xE8,
    },
    Arith_State {
        qe: 0x375E,
        mps: 0xDD,
        lps: 0xE3,
    },
    Arith_State {
        qe: 0x5231,
        mps: 0xE6,
        lps: 0xE9,
    },
    Arith_State {
        qe: 0x4C0F,
        mps: 0xE7,
        lps: 0xEA,
    },
    Arith_State {
        qe: 0x4639,
        mps: 0xE8,
        lps: 0xEB,
    },
    Arith_State {
        qe: 0x415E,
        mps: 0xE3,
        lps: 0xE7,
    },
    Arith_State {
        qe: 0x5627,
        mps: 0xEA,
        lps: 0x69,
    },
    Arith_State {
        qe: 0x50E7,
        mps: 0xEB,
        lps: 0xEC,
    },
    Arith_State {
        qe: 0x4B85,
        mps: 0xE7,
        lps: 0xED,
    },
    Arith_State {
        qe: 0x5597,
        mps: 0xED,
        lps: 0xEE,
    },
    Arith_State {
        qe: 0x504F,
        mps: 0xEB,
        lps: 0xEF,
    },
    Arith_State {
        qe: 0x5A10,
        mps: 0xEF,
        lps: 0x6E,
    },
    Arith_State {
        qe: 0x5522,
        mps: 0xED,
        lps: 0xF0,
    },
    Arith_State {
        qe: 0x59EB,
        mps: 0xEF,
        lps: 0x70,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
    Arith_State {
        qe: 0x0000,
        mps: 0x00,
        lps: 0x00,
    },
];
