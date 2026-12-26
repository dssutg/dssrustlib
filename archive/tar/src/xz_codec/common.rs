//! Shared xz format types, constants and public option records.
#![allow(non_camel_case_types, non_upper_case_globals)]

pub use crate::xz_codec::lzma::common::{
    Level, Match_Finder_Kind, Options as LZMA_Options, Properties,
};
use crate::xz_codec::lzma::io::Compress_Options;

/// Size of an xz stream header.
pub const HEADER_SIZE: usize = 12;
/// Size of an xz stream footer.
pub const FOOTER_SIZE: usize = 12;
/// Maximum size of a block header.
pub const BLOCK_HEADER_SIZE_MAX: usize = 1024;
/// Maximum filters per block, LZMA2 included.
pub const FILTERS_MAX: usize = 4;
/// Longest variable-length integer.
pub const VLI_BYTES_MAX: usize = 9;
/// Largest variable-length integer.
pub const VLI_MAX: u64 = i64::MAX as u64;
/// Largest index a footer can point back over.
pub const INDEX_SIZE_MAX: u64 = 1u64 << 34;
/// Minimum unpadded block size (header, data and check without padding).
pub const UNPADDED_SIZE_MIN: u64 = 5;
/// Maximum unpadded block size.
pub const UNPADDED_SIZE_MAX: u64 = VLI_MAX & !3u64;
/// Least default block size of the encoders.
pub const BLOCK_SIZE_MIN: usize = 1 << 20;
/// Longest index record.
pub const INDEX_RECORD_MAX: usize = 2 * VLI_BYTES_MAX;

/// The magic bytes that start a stream.
pub const HEADER_MAGIC: [u8; 6] = [0xFD, b'7', b'z', b'X', b'Z', 0x00];
/// The magic bytes that end a stream.
pub const FOOTER_MAGIC: [u8; 2] = [b'Y', b'Z'];
/// The size in bytes of each check type, by its ID.
pub const CHECK_SIZES: [usize; 16] = [0, 4, 4, 4, 8, 8, 8, 16, 16, 16, 32, 32, 32, 64, 64, 64];

/// The integrity check stored after each block's data.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
#[repr(u8)]
pub enum Check {
    /// No check.
    #[default]
    None = 0x00,
    /// CRC32.
    CRC32 = 0x01,
    /// CRC64-XZ.
    CRC64 = 0x04,
    /// SHA-256.
    SHA256 = 0x0A,
    ///
    Invalid = 0xFF,
}

/// A filter's ID in a block header.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u64)]
pub enum Filter_ID {
    /// Unset filter slot.
    #[default]
    None = 0x00,
    /// Delta filter.
    Delta = 0x03,
    /// x86 branch converter.
    X86 = 0x04,
    /// PowerPC branch converter.
    PowerPC = 0x05,
    /// IA-64 branch converter.
    IA64 = 0x06,
    /// ARM branch converter.
    ARM = 0x07,
    /// ARM Thumb branch converter.
    ARM_Thumb = 0x08,
    /// SPARC branch converter.
    SPARC = 0x09,
    /// ARM64 branch converter.
    ARM64 = 0x0A,
    /// RISC-V branch converter.
    RISCV = 0x0B,
    /// LZMA2 filter.
    LZMA2 = 0x21,
}

/// A filter the encoders run before LZMA2: Delta or a branch converter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    /// The filter ID; not `LZMA2`, which always comes last.
    pub id: Filter_ID,
    /// A branch converter's start offset.
    pub start_offset: u32,
    /// The Delta filter's distance, 1 to 256.
    pub delta_distance: i64,
}

/// Encoder settings; a zero field means the default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// LZMA2 encoder settings; a zero `dict_size` means the level's settings.
    pub lzma2: LZMA_Options,
    /// Integrity check; `None` means CRC64.
    pub check: Option<Check>,
    /// Block size: 0 = three times the dictionary, at least 1 MiB; < 0 = one block.
    pub block_size: i64,
    /// Filters run in order before LZMA2.
    pub filters: [Filter; FILTERS_MAX - 1],
    /// How many of `filters` are used.
    pub filter_count: i64,
}

/// A decoder option.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decode_Flag {
    /// Don't verify block checks; headers and index are still verified.
    Ignore_Check,
}

/// Decoder options.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Decode_Flags {
    /// Whether block checks are skipped.
    pub ignore_check: bool,
}

impl Decode_Flags {
    ///
    pub const Ignore_Check: Decode_Flags = Decode_Flags { ignore_check: true };
}

/// A block's place in a file, as `read_index` finds it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Block_Info {
    /// Its stream's position in `Index.streams`.
    pub stream: i64,
    /// Where its block header starts in the file.
    pub compressed_offset: i64,
    /// Its uncompressed offset.
    pub uncompressed_offset: i64,
    /// Block header, compressed data and check, without padding.
    pub unpadded_size: i64,
    /// Its uncompressed size.
    pub uncompressed_size: i64,
}

/// A stream's place in a file, as `read_index` finds it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stream_Info {
    /// Its `Check` type, which may be one this package doesn't know.
    pub check_id: u8,
    /// Where its stream header starts in the file.
    pub compressed_offset: i64,
    /// Header to footer, without the stream padding after it.
    pub compressed_size: i64,
    /// Its uncompressed offset.
    pub uncompressed_offset: i64,
    /// Its uncompressed size.
    pub uncompressed_size: i64,
    /// The stream padding after it.
    pub padding: i64,
    /// Its first block's position in `Index.blocks`.
    pub first_block: i64,
    /// Its block count.
    pub block_count: i64,
}

/// A file's streams and blocks, from `read_index`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Index {
    /// All streams, in file order.
    pub streams: Vec<Stream_Info>,
    /// All blocks, in file order.
    pub blocks: Vec<Block_Info>,
    /// The file's compressed size.
    pub compressed_size: i64,
    /// The file's uncompressed size.
    pub uncompressed_size: i64,
}

pub(crate) const INDEX_SCAN_CHUNK: usize = 4096;

#[derive(Clone, Copy)]
pub(crate) struct Index_Location {
    pub offset: i64,
    pub size: i64,
    pub padded: i64,
}

pub(crate) struct Index_Summary {
    pub count: u64,
    pub padded: i64,
    pub uncompressed: i64,
}

pub(crate) struct Block_Filter {
    pub id: Filter_ID,
    pub branch: crate::xz_codec::filters::Branch_State,
    pub delta: crate::xz_codec::filters::Delta_State,
}

pub(crate) fn check_options(
    options: &Compress_Options,
) -> Result<(), crate::xz_codec::lzma::errors::Error> {
    if options.max_output_size < 0
        || options.max_memory < 0
        || options.chunk_size < 0
        || options.progress_interval < 0
    {
        return Err(crate::xz_codec::lzma::errors::general_error(
            crate::xz_codec::lzma::errors::General_Error::Incompatible_Options,
        ));
    }
    return Ok(());
}

/// Reads an xz variable-length integer from `data` at `pos`.
pub(crate) fn read_vli(data: &[u8], pos: &mut usize) -> (u64, bool) {
    let mut value: u64 = 0;
    let mut i: usize = 0;
    while i < VLI_BYTES_MAX {
        if *pos >= data.len() {
            return (0, false);
        }
        let b = data[*pos];
        *pos += 1;
        value |= ((b & 0x7F) as u64) << (7 * i);
        if b & 0x80 == 0 {
            if i > 0 && b == 0 {
                return (0, false);
            }
            return (value, true);
        }
        i += 1;
    }
    return (0, false);
}

/// Writes an xz variable-length integer into `buf`.
pub(crate) fn write_vli(buf: &mut [u8], value: u64) -> usize {
    let mut v = value;
    let mut n: usize = 0;
    while v >= 0x80 {
        buf[n] = (v as u8) | 0x80;
        v >>= 7;
        n += 1;
    }
    buf[n] = v as u8;
    return n + 1;
}
