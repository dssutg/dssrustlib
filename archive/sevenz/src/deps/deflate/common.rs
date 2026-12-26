//! Types and constants shared by the Deflate/Inflate implementation.

use crate::deps::deflate::compress::*;

/// Improves compression on inputs smaller than about 1kiB at the cost of compression speed, so it is not enabled by default.
pub const SMALL_INPUT_OPTIMIZATION: bool = false;

/// The largest stored block's payload.
pub const DEFLATE_RAW_BLOCK_SIZE: i32 = 65535;
/// The most input bytes one compressed block covers.
pub const DEFLATE_BLOCK_MAX: i32 = DEFLATE_RAW_BLOCK_SIZE;
/// The largest input size `compress_raw_bound` accepts.
pub const DEFLATE_INPUT_MAX: isize = isize::MAX - (isize::MAX >> 8);
/// The in-memory compressors move their window forward once their position reaches this.
pub const DEFLATE_SLIDE_SIZE: i32 = 1 << 30;
/// The input past a block's end a `Writer` waits for before compressing the block, unless flushed.
pub const DEFLATE_LOOKAHEAD: i32 = DEFLATE_MATCH_MIN + 1;
/// The input a `Writer` buffers on top of its history when `Options.chunk_size` is zero.
pub const DEFLATE_CHUNK_SIZE: isize = 256 * 1024;

/// Deflate's farthest match distance, and the history window it implies.
pub const DEFLATE_DISTANCE_MAX: i32 = 1 << 15;
/// The history window size.
pub const DEFLATE_WINDOW_SIZE: i32 = DEFLATE_DISTANCE_MAX;
/// The window mask.
pub const DEFLATE_WINDOW_MASK: i32 = DEFLATE_WINDOW_SIZE - 1;

/// The match finder's hash table, and how far its 16-bit positions shift back once they reach `DEFLATE_HASH_SLIDE_AT` past the hash base.
pub const DEFLATE_HASH_BITS: u32 = 15;
/// The hash table size.
pub const DEFLATE_HASH_SIZE: usize = 1 << DEFLATE_HASH_BITS;
/// The hash mask.
pub const DEFLATE_HASH_MASK: u32 = (DEFLATE_HASH_SIZE as u32) - 1;
/// How far positions slide.
pub const DEFLATE_HASH_SLIDE: i32 = 32000;
/// When positions slide.
pub const DEFLATE_HASH_SLIDE_AT: i32 = DEFLATE_WINDOW_SIZE - 1 + DEFLATE_HASH_SLIDE;

/// The shortest match the hash match finder takes.
pub const DEFLATE_MATCH_MIN: i32 = 4;
/// The shortest match `.Level_10` takes with the 3-byte finder.
pub const DEFLATE_MATCH3_MIN: i32 = 3;
/// The shortest match `.Filtered` takes.
pub const DEFLATE_FILTERED_MATCH_MIN: i32 = 6;
/// The most literal runs and matches one block can hold.
pub const DEFLATE_SEQUENCE_SIZE: usize =
    (2 * DEFLATE_BLOCK_MAX as usize) / (DEFLATE_MATCH3_MIN as usize + 1) + 3;

/// `.Level_10`'s 3-byte match finder hash bits.
pub const DEFLATE_HASH3_BITS: u32 = 12;
/// `.Level_10`'s 3-byte hash table size.
pub const DEFLATE_HASH3_SIZE: usize = 1 << DEFLATE_HASH3_BITS;
/// The farthest 3-byte match `.Level_10` takes.
pub const DEFLATE_MATCH3_DISTANCE: i32 = 4096;
/// The margin a 3-byte match must save over its literals.
pub const DEFLATE_MATCH3_MARGIN: i32 = 2;

/// The most pieces `.Level_10` considers splitting a block into.
pub const DEFLATE_SPLIT_SEGMENTS: usize = 16;

/// Deflate64's distance maximum.
pub const DEFLATE64_DISTANCE_MAX: i32 = 1 << 16;
/// Deflate64's window size.
pub const DEFLATE64_WINDOW_SIZE: i32 = DEFLATE64_DISTANCE_MAX;
/// Deflate64's window mask.
pub const DEFLATE64_WINDOW_MASK: i32 = DEFLATE64_WINDOW_SIZE - 1;
/// Deflate64's longest match.
pub const DEFLATE64_MATCH_MAX: i32 = 65538;
/// Deflate64 takes the long-length code above this length.
pub const DEFLATE64_LONG_MATCH: i32 = 258;
/// Deflate64's distance limit for match acceptance.
pub const DEFLATE64_DISTANCE_LIMIT: i32 = DEFLATE64_DISTANCE_MAX + 1;
/// Deflate64's hash bits.
pub const DEFLATE64_HASH_BITS: u32 = 16;
/// Deflate64's hash table size.
pub const DEFLATE64_HASH_SIZE: usize = 1 << DEFLATE64_HASH_BITS;
/// Deflate64's hash slide distance.
pub const DEFLATE64_HASH_SLIDE: i32 = 1 << 30;
/// Deflate64's hash slide threshold.
pub const DEFLATE64_HASH_SLIDE_AT: i32 = DEFLATE64_WINDOW_SIZE - 1 + DEFLATE64_HASH_SLIDE;

/// The size of the literal/length alphabet.
pub const DEFLATE_LITERAL_SYMBOLS: usize = 288;
/// The size of the distance alphabet.
pub const DEFLATE_DISTANCE_SYMBOLS: usize = 32;
/// The size of the code-length alphabet.
pub const DEFLATE_PRECODE_SYMBOLS: usize = 19;

/// A compression level; out of range values are clamped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i32)]
pub enum Deflate_Level {
    /// Stored blocks only.
    Stored = 0,
    /// Greedy, one hash candidate per position.
    Level_1 = 1,
    /// Level 2.
    Level_2 = 2,
    /// Level 3.
    Level_3 = 3,
    /// Level 4.
    Level_4 = 4,
    /// Level 5.
    Level_5 = 5,
    /// The first lazy matching level.
    Level_6 = 6,
    /// Level 7.
    Level_7 = 7,
    /// Level 8.
    Level_8 = 8,
    /// Level 9.
    Level_9 = 9,
    /// Adds 3-byte matches and splits blocks.
    Level_10 = 10,
}

impl Deflate_Level {
    /// Fastest is the fastest level (Level_1).
    pub const Fastest: Deflate_Level = Deflate_Level::Level_1;
    /// Default is the default level (Level_6).
    pub const Default: Deflate_Level = Deflate_Level::Level_6;
    /// Best is the best level (Level_10).
    pub const Best: Deflate_Level = Deflate_Level::Level_10;
}

/// deflate_level_from_i32 converts an integer level, clamping to 0..10.
pub fn deflate_level_from_i32(value: i32) -> Deflate_Level {
    let mut v = value;
    if v < 0 {
        v = 0;
    }
    if v > 10 {
        v = 10;
    }
    return match v {
        0 => Deflate_Level::Stored,
        1 => Deflate_Level::Level_1,
        2 => Deflate_Level::Level_2,
        3 => Deflate_Level::Level_3,
        4 => Deflate_Level::Level_4,
        5 => Deflate_Level::Level_5,
        6 => Deflate_Level::Level_6,
        7 => Deflate_Level::Level_7,
        8 => Deflate_Level::Level_8,
        9 => Deflate_Level::Level_9,
        10 => Deflate_Level::Level_10,
        _ => Deflate_Level::Level_6,
    };
}

/// clamp_level clamps a level to Stored through Best.
pub fn clamp_level(level: Deflate_Level) -> Deflate_Level {
    return deflate_level_from_i32(level as i32);
}

/// The lowest level that tries a match at the next position before taking one.
pub const DEFLATE_LEVEL_LAZY: Deflate_Level = Deflate_Level::Level_6;

/// Tunes LZ77 matching and Huffman coding for specific data shapes; ignored when `level` is `.Stored`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Strategy(pub u8);

impl Strategy {
    /// General-purpose data.
    pub const Default: Strategy = Strategy(0);
    /// Predicted/filtered data (e.g. PNG scanlines): only matches of length 6 or more.
    pub const Filtered: Strategy = Strategy(1);
    /// Entropy coding only, no string matching.
    pub const Huffman_Only: Strategy = Strategy(2);
    /// Distance-1 runs only (length 3+).
    pub const RLE: Strategy = Strategy(3);
    /// Fixed Huffman codes only, no dynamic trees.
    pub const Fixed: Strategy = Strategy(4);
}

/// Default iteration count for the optimal compressor.
pub const OPTIMAL_DEFAULT_ITERATIONS: isize = 15;
/// Default maximum block splits for the optimal compressor.
pub const OPTIMAL_DEFAULT_MAX_SPLITS: isize = 31;

/// Optimal_Options configures the optimal (DP) compressor.
#[derive(Clone, Copy, Debug, Default)]
pub struct Optimal_Options {
    /// Number of refinement iterations; 0 uses `OPTIMAL_DEFAULT_ITERATIONS`.
    pub iterations: isize,
    /// Maximum block splits; 0 uses `OPTIMAL_DEFAULT_MAX_SPLITS`.
    pub max_block_splits: isize,
}

/// How often each symbol occurs in a block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deflate_Frequency {
    /// Literal/length symbol frequencies.
    pub literal: [u32; DEFLATE_LITERAL_SYMBOLS],
    /// Distance symbol frequencies.
    pub distance: [u32; DEFLATE_DISTANCE_SYMBOLS],
}

/// Each symbol's Huffman code, bit-reversed for output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deflate_Code_Words {
    /// Literal/length code words.
    pub literal: [u32; DEFLATE_LITERAL_SYMBOLS],
    /// Distance code words.
    pub distance: [u32; DEFLATE_DISTANCE_SYMBOLS],
}

/// Each symbol's Huffman code length, 0 if unused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deflate_Lengths {
    /// Literal/length code lengths.
    pub literal: [u8; DEFLATE_LITERAL_SYMBOLS],
    /// Distance code lengths.
    pub distance: [u8; DEFLATE_DISTANCE_SYMBOLS],
}

/// A block's Huffman codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deflate_Codes {
    /// Code words.
    pub words: Deflate_Code_Words,
    /// Code lengths.
    pub lengths: Deflate_Lengths,
}

impl Default for Deflate_Frequency {
    fn default() -> Deflate_Frequency {
        return Deflate_Frequency {
            literal: [0; DEFLATE_LITERAL_SYMBOLS],
            distance: [0; DEFLATE_DISTANCE_SYMBOLS],
        };
    }
}

impl Default for Deflate_Code_Words {
    fn default() -> Deflate_Code_Words {
        return Deflate_Code_Words {
            literal: [0; DEFLATE_LITERAL_SYMBOLS],
            distance: [0; DEFLATE_DISTANCE_SYMBOLS],
        };
    }
}

impl Default for Deflate_Lengths {
    fn default() -> Deflate_Lengths {
        return Deflate_Lengths {
            literal: [0; DEFLATE_LITERAL_SYMBOLS],
            distance: [0; DEFLATE_DISTANCE_SYMBOLS],
        };
    }
}

impl Default for Deflate_Codes {
    fn default() -> Deflate_Codes {
        return Deflate_Codes {
            words: Deflate_Code_Words::default(),
            lengths: Deflate_Lengths::default(),
        };
    }
}

/// A literal run, with its start position in `distance`, or a match, with its distance negated.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Deflate_Sequence {
    /// Literal run start or negated match distance.
    pub distance: i32,
    /// Run length or match length.
    pub length: i32,
}

/// Deflate is the Deflate slice compressor's state.
/// Public behavior is unchanged.
pub type Deflate = Deflate_State;
/// Deflate64 is the Deflate64 slice compressor's state.
pub type Deflate64 = Deflate_State;

/// Deflate_State is the shared state behind `Deflate` and `Deflate64`.
#[derive(Clone, Debug, Default)]
pub struct Deflate_State {
    /// Output bit accumulator.
    pub bit_buffer: u64,
    /// Number of bits in the accumulator.
    pub bit_count: i32,
    /// Current position in the input window.
    pub position: i32,
    /// Base offset of the hash positions.
    pub hash_base: i32,
    /// The most recent match distance.
    pub last_distance: i32,
    /// Hash head table.
    pub hash_head: Vec<u32>,
    /// Hash chain table.
    pub hash_chain: Vec<u32>,
    /// Number of queued sequences.
    pub sequence_count: i32,
    /// Queued sequences.
    pub sequences: Vec<Deflate_Sequence>,
    /// Current block symbol frequencies.
    pub frequencies: Deflate_Frequency,
    /// Current block codes.
    pub codes: Deflate_Codes,
    /// 3-byte match hash head table.
    pub hash3_head: Vec<u32>,
}

/// The match finder's empty hash entry.
pub const DEFLATE_NO_POSITION: i32 = -1;
/// Deflate's longest match.
pub const DEFLATE_MATCH_MAX: i32 = 258;
/// From `.Level_9`, a match this long cuts the lazy search's chain to a quarter.
pub const DEFLATE_GOOD_MATCH: i32 = 32;
/// The longest code length Deflate allows.
pub const DEFLATE_CODE_LENGTH_MAX: usize = 15;
/// The Huffman builder packs a symbol in the low bits, a count above them.
pub const DEFLATE_SYMBOL_BITS: u32 = 10;
/// Mask for the packed symbol field.
pub const DEFLATE_SYMBOL_MASK: u32 = (1u32 << DEFLATE_SYMBOL_BITS) - 1;
/// The longest code lengths the compressor gives each alphabet.
pub const DEFLATE_LITERAL_MAX_CODE_LENGTH: u32 = 14;
/// The maximum distance code length.
pub const DEFLATE_DISTANCE_MAX_CODE_LENGTH: u32 = 15;
/// The maximum precode length.
pub const DEFLATE_PRECODE_MAX_CODE_LENGTH: u32 = 7;
/// The end-of-block symbol.
pub const DEFLATE_END_OF_BLOCK: usize = 256;

/// The buckets the Huffman builder's counting sort uses for the largest alphabet.
pub const DEFLATE_COUNT_MAX: usize = (((DEFLATE_LITERAL_SYMBOLS + 3) / 4) + 3) & !3;

/// What a dynamic block's header sends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Deflate_Symbol_Count {
    /// Entries in the run-length coded code lengths.
    pub items: i32,
    /// Literal/length code lengths, HLIT + 257.
    pub literals: i32,
    /// Distance code lengths, HDIST + 1.
    pub distances: i32,
}

/// A match's length and distance symbols.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Deflate_Match_Codes {
    /// Length symbol minus 257.
    pub length_slot: i32,
    /// The length symbol.
    pub length_code: i32,
    /// The distance symbol.
    pub distance_code: i32,
    /// The distance extra bit count.
    pub distance_extra: i32,
}

/// A compressed block's type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deflate_Block_Type {
    /// Stored block.
    Stored,
    /// Dynamic Huffman block.
    Dynamic,
    /// Fixed Huffman block.
    Fixed,
}

/// A match the match finder found.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Deflate_Match {
    /// Match distance.
    pub distance: i32,
    /// Match length.
    pub length: i32,
}

/// The stream a `Writer` writes or a `Reader` reads: raw Deflate, zlib, gzip or raw Deflate64.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// Raw DEFLATE (RFC 1951).
    Raw,
    /// zlib stream (RFC 1950).
    Zlib,
    /// gzip member (RFC 1952).
    Gzip,
    /// Raw Deflate64.
    Raw64,
}

/// The signature of `compress_raw_to_slice`, `compress_zlib_to_slice` and `compress_gzip_to_slice`.
pub type Deflate_To_Slice = fn(
    &mut Deflate,
    &mut [u8],
    &[u8],
    Deflate_Level,
    &mut Options,
    Strategy,
) -> (usize, Result<(), Error>);
/// The signature of `compress_raw64_to_slice`.
pub type Deflate64_To_Slice = fn(
    &mut Deflate64,
    &mut [u8],
    &[u8],
    Deflate_Level,
    &mut Options,
    Strategy,
) -> (usize, Result<(), Error>);

/// Decode table sizes: a 7-bit precode table, and 10-bit literal/length and 8-bit distance tables with their sub-tables.
pub const INFLATE_PRECODE_TABLE_SIZE: usize = 128;
/// Literal/length decode table size.
pub const INFLATE_LITERAL_TABLE_SIZE: usize = 1334;
/// Distance decode table size.
pub const INFLATE_DISTANCE_TABLE_SIZE: usize = 402;
/// The BAD literal symbol.
pub const INFLATE_BAD_LITERAL: i32 = 286;
/// The BAD distance symbol.
pub const INFLATE_BAD_DISTANCE: i32 = 31;
/// The BAD Deflate64 distance symbol.
pub const INFLATE64_BAD_DISTANCE: i32 = 32;

/// Flags in a decode table entry.
pub const INFLATE_ENTRY_LITERAL: u32 = 1u32 << 31;
/// Entry flag for end of block.
pub const INFLATE_ENTRY_END: u32 = 1u32 << 15;
/// Entry flag for a Deflate64 length with 16 extra bits.
pub const INFLATE_ENTRY_LONG: u32 = 1u32 << 14;
/// Entry flag for exceptional symbols.
pub const INFLATE_ENTRY_EXCEPTIONAL: u32 = 1u32 << 7;
/// Entry flag for a sub-table.
pub const INFLATE_ENTRY_SUBTABLE: u32 = 1u32 << 6;

/// The alphabet a decode table is built for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inflate_Table_Kind {
    /// Precode alphabet.
    Precode,
    /// Literal/length alphabet.
    Literal,
    /// Deflate64 literal/length alphabet.
    Literal64,
    /// Distance alphabet.
    Distance,
    /// Deflate64 distance alphabet.
    Distance64,
}

/// The smallest output reserved up front, and the cap on a gzip trailer's size taken as a hint.
pub const INFLATE_INITIAL_SIZE_MIN: isize = 256;
/// The maximum initial output reservation taken from a gzip trailer hint.
pub const INFLATE_INITIAL_SIZE_MAX: isize = 16 * 1024 * 1024;
/// For match distances 2 to 7, how far each 8-byte store of the repeated pattern advances.
pub const INFLATE_PATTERN_STRIDE: [u8; 8] = [0, 8, 8, 6, 8, 5, 6, 7];
/// The output room the fast decoding loop needs, plus copy margin.
pub const INFLATE_FAST_MARGIN: isize = 2 + DEFLATE_MATCH_MAX as isize + 16 * 3;
/// The wide copy margin.
pub const INFLATE_COPY_MARGIN: isize = 16 * 3;
/// The output a streaming decoder produces per step when `Options.chunk_size` is zero.
pub const INFLATE_CHUNK_SIZE: isize = 256 * 1024;

/// The size of a zlib header, CMF and FLG.
pub const ZLIB_HEADER_SIZE: usize = 2;

/// The checksum a decoder keeps over its output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inflate_Checksum {
    /// No checksum.
    None,
    /// Adler-32.
    Adler32,
    /// CRC-32.
    CRC32,
}

/// A decoder's bit reader.
#[derive(Default)]
pub struct Inflate {
    /// The current input slice (window).
    pub input: Vec<u8>,
    /// Current read position in `input`.
    pub position: isize,
    /// The output position at the last refill that didn't overrun.
    pub checkpoint: isize,
    /// The stream offset of `input[0]`.
    pub base: i64,
    /// Bit accumulator.
    pub bit_buffer: u64,
    /// Bits in the accumulator.
    pub bit_count: i32,
    /// The input stream's error, reported if data runs short.
    pub input_err: Option<IoError>,
    /// End of input reached.
    pub eof: bool,
}

/// Where a decoder stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inflate_State {
    /// Reading a block header.
    Header,
    /// Reading a stored block's LEN/NLEN.
    Stored,
    /// Copying a stored block's bytes.
    Copy,
    /// Fixed Huffman block.
    Fixed,
    /// Dynamic Huffman block.
    Dynamic,
    /// Decoding block symbols.
    Block,
    /// Done.
    Done,
}

/// A decoder's progress reporting.
pub struct Inflate_Progress<'a> {
    /// The call's options.
    pub options: Options<'a>,
    /// Input consumed before the current decoder.
    pub bytes_in: i64,
    /// The current member's output offset.
    pub start: i64,
    /// Total input expected.
    pub total_in: i64,
    /// Total output expected.
    pub total_out: i64,
    /// The output position of the next progress call.
    pub next: i64,
}

/// A decoder's tables and state, kept between steps when streaming.
pub struct Inflate_Decoder {
    /// Literal/length decode table.
    pub literals: [u32; INFLATE_LITERAL_TABLE_SIZE],
    /// Distance decode table.
    pub distances: [u32; INFLATE_DISTANCE_TABLE_SIZE],
    /// Bit reader and input state.
    pub s: Inflate,
    /// Bytes left in a stored block.
    pub stored: isize,
    /// The output position of the next progress call.
    pub mark: isize,
    /// The current block is the last.
    pub last: i32,
    /// Decoder state.
    pub state: Inflate_State,
    /// The fixed code's tables are loaded.
    pub fixed_loaded: bool,
}

/// The state of a decode table being built.
pub struct Inflate_Table_Builder {
    /// The code length being placed.
    pub length: i32,
    /// Codes left of that length.
    pub count: i32,
    /// The next code, bit-reversed, as a table index.
    pub word: i32,
    /// The next code, left-aligned (kept for architecture parity).
    pub code: u32,
    /// Symbols left to place, by code length.
    pub sorted: Vec<i16>,
    /// Index into `sorted`.
    pub sorted_index: usize,
}

/// A gzip member's ID1 and ID2 bytes, read as a little-endian u16.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Gzip_Magic {
    /// The bytes `0x1f 0x8b`.
    GZIP = 0x8b1f,
}

/// A gzip member's fixed 10-byte header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gzip_Header {
    /// The gzip magic.
    pub magic: Gzip_Magic,
    /// Compression method.
    pub compression_method: Gzip_Compression,
    /// FLG flags.
    pub flags: Gzip_Header_Flags,
    /// Unix modification time, 0 if unknown.
    pub modification_time: u32,
    /// XFL byte.
    pub xfl: Gzip_Compression_Flags,
    /// OS byte.
    pub os: Gzip_OS,
}

/// A gzip member's trailer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Gzip_Trailer {
    /// The uncompressed data's CRC-32.
    pub crc32: u32,
    /// The uncompressed size modulo 2^32.
    pub size: u32,
}

/// A gzip header's FLG bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gzip_Header_Flag {
    /// The data is probably text.
    text = 0,
    /// The header ends with its CRC-32's low 16 bits.
    header_crc = 1,
    /// An extra field follows the fixed header.
    extra = 2,
    /// A zero-terminated file name follows.
    name = 3,
    /// A zero-terminated comment follows.
    comment = 4,
    /// Reserved bit 5.
    reserved_1 = 5,
    /// Reserved bit 6.
    reserved_2 = 6,
    /// Reserved bit 7.
    reserved_3 = 7,
}

/// A gzip header's FLG byte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Gzip_Header_Flags(pub u8);

impl Gzip_Header_Flags {
    /// has reports whether `flag` is set.
    pub fn has(&self, flag: Gzip_Header_Flag) -> bool {
        return self.0 & (1u8 << (flag as u8)) != 0;
    }
    /// reserved reports whether any reserved flag bit is set.
    pub fn has_reserved(&self) -> bool {
        return self.0 & 0xE0 != 0;
    }
    /// header_crc reports whether the header CRC flag is set.
    pub fn header_crc(&self) -> bool {
        return self.has(Gzip_Header_Flag::header_crc);
    }
    /// extra reports whether the extra field flag is set.
    pub fn extra(&self) -> bool {
        return self.has(Gzip_Header_Flag::extra);
    }
    /// name reports whether the file name flag is set.
    pub fn name(&self) -> bool {
        return self.has(Gzip_Header_Flag::name);
    }
    /// comment reports whether the comment flag is set.
    pub fn comment(&self) -> bool {
        return self.has(Gzip_Header_Flag::comment);
    }
}

/// The file system a gzip member was made on; values from `_Unknown` up read as `Unknown`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Gzip_OS {
    /// FAT filesystem.
    FAT = 0,
    /// Amiga.
    Amiga = 1,
    /// VMS.
    VMS = 2,
    /// Unix.
    Unix = 3,
    /// VM/CMS.
    VM_CMS = 4,
    /// Atari TOS.
    Atari_TOS = 5,
    /// HPFS.
    HPFS = 6,
    /// Macintosh.
    Macintosh = 7,
    /// Z-System.
    Z_System = 8,
    /// CP/M.
    CP_M = 9,
    /// TOPS-20.
    TOPS_20 = 10,
    /// NTFS.
    NTFS = 11,
    /// QDOS.
    QDOS = 12,
    /// Acorn RISC OS.
    Acorn_RISCOS = 13,
    /// The unknown marker value 14.
    _Unknown = 14,
    /// Unknown filesystem.
    Unknown = 255,
}

/// gzip_os_from_u8 maps a raw OS byte to `Gzip_OS`, mapping values 14..254 to `_Unknown` (and 255 to `Unknown`).
pub fn gzip_os_from_u8(value: u8) -> Gzip_OS {
    return match value {
        0 => Gzip_OS::FAT,
        1 => Gzip_OS::Amiga,
        2 => Gzip_OS::VMS,
        3 => Gzip_OS::Unix,
        4 => Gzip_OS::VM_CMS,
        5 => Gzip_OS::Atari_TOS,
        6 => Gzip_OS::HPFS,
        7 => Gzip_OS::Macintosh,
        8 => Gzip_OS::Z_System,
        9 => Gzip_OS::CP_M,
        10 => Gzip_OS::TOPS_20,
        11 => Gzip_OS::NTFS,
        12 => Gzip_OS::QDOS,
        13 => Gzip_OS::Acorn_RISCOS,
        255 => Gzip_OS::Unknown,
        _ => Gzip_OS::_Unknown,
    };
}

/// gzip_os_name returns a readable name for each `Gzip_OS`.
pub fn gzip_os_name(os: Gzip_OS) -> &'static str {
    return match os {
        Gzip_OS::FAT => "FAT",
        Gzip_OS::Amiga => "Amiga",
        Gzip_OS::VMS => "VMS/OpenVMS",
        Gzip_OS::Unix => "Unix",
        Gzip_OS::VM_CMS => "VM/CMS",
        Gzip_OS::Atari_TOS => "Atari TOS",
        Gzip_OS::HPFS => "HPFS",
        Gzip_OS::Macintosh => "Macintosh",
        Gzip_OS::Z_System => "Z-System",
        Gzip_OS::CP_M => "CP/M",
        Gzip_OS::TOPS_20 => "TOPS-20",
        Gzip_OS::NTFS => "NTFS",
        Gzip_OS::QDOS => "QDOS",
        Gzip_OS::Acorn_RISCOS => "Acorn RISCOS",
        Gzip_OS::_Unknown => "",
        Gzip_OS::Unknown => "Unknown",
    };
}

/// A gzip header's compression method, CM.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Gzip_Compression {
    /// Deflate compression.
    DEFLATE = 8,
}

/// A gzip header's XFL byte; the compressor sets it from its level.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Gzip_Compression_Flags(pub u8);

impl Gzip_Compression_Flags {
    /// Maximum_Compression is the XFL value 2.
    pub const Maximum_Compression: Gzip_Compression_Flags = Gzip_Compression_Flags(2);
    /// Fastest_Compression is the XFL value 4.
    pub const Fastest_Compression: Gzip_Compression_Flags = Gzip_Compression_Flags(4);
}

/// The gzip compression method byte for Deflate.
pub const GZIP_COMPRESSION_DEFLATE: u8 = 8;

/// The largest size a gzip trailer can record.
pub const GZIP_MAX_PAYLOAD_SIZE: i64 = u32::MAX as i64;
/// The longest gzip file name or comment the decoder reads, its terminating zero included.
pub const GZIP_STRING_MAX: usize = 1024;
/// The size of a gzip fixed header.
pub const GZIP_HEADER_SIZE: usize = 10;
/// The size of a gzip trailer.
pub const GZIP_TRAILER_SIZE: usize = 8;

///
pub const DEFLATE_PRECODE_ORDER: [u8; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

///
pub const DEFLATE_PRECODE_EXTRA_BITS: [u8; 19] =
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 3, 7];

///
pub const DEFLATE_LENGTH_BASE: [i16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];

///
pub const DEFLATE_LENGTH_EXTRA_BITS: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];

///
pub const DEFLATE64_LENGTH_BASE: [i16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 3,
];

///
pub const DEFLATE64_LENGTH_EXTRA_BITS: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 16,
];

///
pub const DEFLATE_DISTANCE_BASE: [u16; 32] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577, 32769, 49153,
];

///
pub const DEFLATE_DISTANCE_EXTRA_BITS: [u8; 32] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13, 14, 14,
];

///
pub const DEFLATE_DISTANCE_EXTRA_MAX: [u16; 15] = [
    0, 6, 12, 24, 48, 96, 192, 384, 768, 1536, 3072, 6144, 12288, 24576, 49152,
];

///
pub const DEFLATE_LENGTH_SLOT: [u8; 259] = [
    0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 12, 12, 13, 13, 13, 13,
    14, 14, 14, 14, 15, 15, 15, 15, 16, 16, 16, 16, 16, 16, 16, 16, 17, 17, 17, 17, 17, 17, 17, 17,
    18, 18, 18, 18, 18, 18, 18, 18, 19, 19, 19, 19, 19, 19, 19, 19, 20, 20, 20, 20, 20, 20, 20, 20,
    20, 20, 20, 20, 20, 20, 20, 20, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21,
    22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 23, 23, 23, 23, 23, 23, 23, 23,
    23, 23, 23, 23, 23, 23, 23, 23, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24,
    24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 25, 25, 25, 25, 25, 25, 25, 25,
    25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25,
    26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26, 26,
    26, 26, 26, 26, 26, 26, 26, 26, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27,
    27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 28,
];

///
pub const DEFLATE_LEVEL_NICE: [u16; 11] = [0, 8, 10, 14, 24, 30, 48, 65, 96, 130, 258];

///
pub const DEFLATE_FIXED_LITERAL_CODE: [u16; 288] = [
    0x00c, 0x08c, 0x04c, 0x0cc, 0x02c, 0x0ac, 0x06c, 0x0ec, 0x01c, 0x09c, 0x05c, 0x0dc, 0x03c,
    0x0bc, 0x07c, 0x0fc, 0x002, 0x082, 0x042, 0x0c2, 0x022, 0x0a2, 0x062, 0x0e2, 0x012, 0x092,
    0x052, 0x0d2, 0x032, 0x0b2, 0x072, 0x0f2, 0x00a, 0x08a, 0x04a, 0x0ca, 0x02a, 0x0aa, 0x06a,
    0x0ea, 0x01a, 0x09a, 0x05a, 0x0da, 0x03a, 0x0ba, 0x07a, 0x0fa, 0x006, 0x086, 0x046, 0x0c6,
    0x026, 0x0a6, 0x066, 0x0e6, 0x016, 0x096, 0x056, 0x0d6, 0x036, 0x0b6, 0x076, 0x0f6, 0x00e,
    0x08e, 0x04e, 0x0ce, 0x02e, 0x0ae, 0x06e, 0x0ee, 0x01e, 0x09e, 0x05e, 0x0de, 0x03e, 0x0be,
    0x07e, 0x0fe, 0x001, 0x081, 0x041, 0x0c1, 0x021, 0x0a1, 0x061, 0x0e1, 0x011, 0x091, 0x051,
    0x0d1, 0x031, 0x0b1, 0x071, 0x0f1, 0x009, 0x089, 0x049, 0x0c9, 0x029, 0x0a9, 0x069, 0x0e9,
    0x019, 0x099, 0x059, 0x0d9, 0x039, 0x0b9, 0x079, 0x0f9, 0x005, 0x085, 0x045, 0x0c5, 0x025,
    0x0a5, 0x065, 0x0e5, 0x015, 0x095, 0x055, 0x0d5, 0x035, 0x0b5, 0x075, 0x0f5, 0x00d, 0x08d,
    0x04d, 0x0cd, 0x02d, 0x0ad, 0x06d, 0x0ed, 0x01d, 0x09d, 0x05d, 0x0dd, 0x03d, 0x0bd, 0x07d,
    0x0fd, 0x013, 0x113, 0x093, 0x193, 0x053, 0x153, 0x0d3, 0x1d3, 0x033, 0x133, 0x0b3, 0x1b3,
    0x073, 0x173, 0x0f3, 0x1f3, 0x00b, 0x10b, 0x08b, 0x18b, 0x04b, 0x14b, 0x0cb, 0x1cb, 0x02b,
    0x12b, 0x0ab, 0x1ab, 0x06b, 0x16b, 0x0eb, 0x1eb, 0x01b, 0x11b, 0x09b, 0x19b, 0x05b, 0x15b,
    0x0db, 0x1db, 0x03b, 0x13b, 0x0bb, 0x1bb, 0x07b, 0x17b, 0x0fb, 0x1fb, 0x007, 0x107, 0x087,
    0x187, 0x047, 0x147, 0x0c7, 0x1c7, 0x027, 0x127, 0x0a7, 0x1a7, 0x067, 0x167, 0x0e7, 0x1e7,
    0x017, 0x117, 0x097, 0x197, 0x057, 0x157, 0x0d7, 0x1d7, 0x037, 0x137, 0x0b7, 0x1b7, 0x077,
    0x177, 0x0f7, 0x1f7, 0x00f, 0x10f, 0x08f, 0x18f, 0x04f, 0x14f, 0x0cf, 0x1cf, 0x02f, 0x12f,
    0x0af, 0x1af, 0x06f, 0x16f, 0x0ef, 0x1ef, 0x01f, 0x11f, 0x09f, 0x19f, 0x05f, 0x15f, 0x0df,
    0x1df, 0x03f, 0x13f, 0x0bf, 0x1bf, 0x07f, 0x17f, 0x0ff, 0x1ff, 0x000, 0x040, 0x020, 0x060,
    0x010, 0x050, 0x030, 0x070, 0x008, 0x048, 0x028, 0x068, 0x018, 0x058, 0x038, 0x078, 0x004,
    0x044, 0x024, 0x064, 0x014, 0x054, 0x034, 0x074, 0x003, 0x083, 0x043, 0x0c3, 0x023, 0x0a3,
    0x063, 0x0e3,
];

///
pub const DEFLATE_FIXED_LITERAL_LENGTH: [u8; 288] = [
    8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8,
    8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8,
    8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8,
    8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8,
    8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9,
    9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9,
    9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9,
    9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9,
    7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 8, 8, 8, 8, 8, 8, 8, 8,
];

///
pub const DEFLATE_FIXED_DISTANCE_CODE: [u16; 32] = [
    0x00, 0x10, 0x08, 0x18, 0x04, 0x14, 0x0c, 0x1c, 0x02, 0x12, 0x0a, 0x1a, 0x06, 0x16, 0x0e, 0x1e,
    0x01, 0x11, 0x09, 0x19, 0x05, 0x15, 0x0d, 0x1d, 0x03, 0x13, 0x0b, 0x1b, 0x07, 0x17, 0x0f, 0x1f,
];

///
pub const INFLATE_FIXED_LITERAL_ENTRIES: [u32; 1024] = [
    0x00008787, 0x80500808, 0x80100808, 0x0073080c, 0x001f0709, 0x80700808, 0x80300808, 0x80c00909,
    0x000a0707, 0x80600808, 0x80200808, 0x80a00909, 0x80000808, 0x80800808, 0x80400808, 0x80e00909,
    0x00060707, 0x80580808, 0x80180808, 0x80900909, 0x003b070a, 0x80780808, 0x80380808, 0x80d00909,
    0x00110708, 0x80680808, 0x80280808, 0x80b00909, 0x80080808, 0x80880808, 0x80480808, 0x80f00909,
    0x00040707, 0x80540808, 0x80140808, 0x00e3080d, 0x002b070a, 0x80740808, 0x80340808, 0x80c80909,
    0x000d0708, 0x80640808, 0x80240808, 0x80a80909, 0x80040808, 0x80840808, 0x80440808, 0x80e80909,
    0x00080707, 0x805c0808, 0x801c0808, 0x80980909, 0x0053070b, 0x807c0808, 0x803c0808, 0x80d80909,
    0x00170709, 0x806c0808, 0x802c0808, 0x80b80909, 0x800c0808, 0x808c0808, 0x804c0808, 0x80f80909,
    0x00030707, 0x80520808, 0x80120808, 0x00a3080d, 0x0023070a, 0x80720808, 0x80320808, 0x80c40909,
    0x000b0708, 0x80620808, 0x80220808, 0x80a40909, 0x80020808, 0x80820808, 0x80420808, 0x80e40909,
    0x00070707, 0x805a0808, 0x801a0808, 0x80940909, 0x0043070b, 0x807a0808, 0x803a0808, 0x80d40909,
    0x00130709, 0x806a0808, 0x802a0808, 0x80b40909, 0x800a0808, 0x808a0808, 0x804a0808, 0x80f40909,
    0x00050707, 0x80560808, 0x80160808, 0x00000888, 0x0033070a, 0x80760808, 0x80360808, 0x80cc0909,
    0x000f0708, 0x80660808, 0x80260808, 0x80ac0909, 0x80060808, 0x80860808, 0x80460808, 0x80ec0909,
    0x00090707, 0x805e0808, 0x801e0808, 0x809c0909, 0x0063070b, 0x807e0808, 0x803e0808, 0x80dc0909,
    0x001b0709, 0x806e0808, 0x802e0808, 0x80bc0909, 0x800e0808, 0x808e0808, 0x804e0808, 0x80fc0909,
    0x00008787, 0x80510808, 0x80110808, 0x0083080d, 0x001f0709, 0x80710808, 0x80310808, 0x80c20909,
    0x000a0707, 0x80610808, 0x80210808, 0x80a20909, 0x80010808, 0x80810808, 0x80410808, 0x80e20909,
    0x00060707, 0x80590808, 0x80190808, 0x80920909, 0x003b070a, 0x80790808, 0x80390808, 0x80d20909,
    0x00110708, 0x80690808, 0x80290808, 0x80b20909, 0x80090808, 0x80890808, 0x80490808, 0x80f20909,
    0x00040707, 0x80550808, 0x80150808, 0x01020808, 0x002b070a, 0x80750808, 0x80350808, 0x80ca0909,
    0x000d0708, 0x80650808, 0x80250808, 0x80aa0909, 0x80050808, 0x80850808, 0x80450808, 0x80ea0909,
    0x00080707, 0x805d0808, 0x801d0808, 0x809a0909, 0x0053070b, 0x807d0808, 0x803d0808, 0x80da0909,
    0x00170709, 0x806d0808, 0x802d0808, 0x80ba0909, 0x800d0808, 0x808d0808, 0x804d0808, 0x80fa0909,
    0x00030707, 0x80530808, 0x80130808, 0x00c3080d, 0x0023070a, 0x80730808, 0x80330808, 0x80c60909,
    0x000b0708, 0x80630808, 0x80230808, 0x80a60909, 0x80030808, 0x80830808, 0x80430808, 0x80e60909,
    0x00070707, 0x805b0808, 0x801b0808, 0x80960909, 0x0043070b, 0x807b0808, 0x803b0808, 0x80d60909,
    0x00130709, 0x806b0808, 0x802b0808, 0x80b60909, 0x800b0808, 0x808b0808, 0x804b0808, 0x80f60909,
    0x00050707, 0x80570808, 0x80170808, 0x00000888, 0x0033070a, 0x80770808, 0x80370808, 0x80ce0909,
    0x000f0708, 0x80670808, 0x80270808, 0x80ae0909, 0x80070808, 0x80870808, 0x80470808, 0x80ee0909,
    0x00090707, 0x805f0808, 0x801f0808, 0x809e0909, 0x0063070b, 0x807f0808, 0x803f0808, 0x80de0909,
    0x001b0709, 0x806f0808, 0x802f0808, 0x80be0909, 0x800f0808, 0x808f0808, 0x804f0808, 0x80fe0909,
    0x00008787, 0x80500808, 0x80100808, 0x0073080c, 0x001f0709, 0x80700808, 0x80300808, 0x80c10909,
    0x000a0707, 0x80600808, 0x80200808, 0x80a10909, 0x80000808, 0x80800808, 0x80400808, 0x80e10909,
    0x00060707, 0x80580808, 0x80180808, 0x80910909, 0x003b070a, 0x80780808, 0x80380808, 0x80d10909,
    0x00110708, 0x80680808, 0x80280808, 0x80b10909, 0x80080808, 0x80880808, 0x80480808, 0x80f10909,
    0x00040707, 0x80540808, 0x80140808, 0x00e3080d, 0x002b070a, 0x80740808, 0x80340808, 0x80c90909,
    0x000d0708, 0x80640808, 0x80240808, 0x80a90909, 0x80040808, 0x80840808, 0x80440808, 0x80e90909,
    0x00080707, 0x805c0808, 0x801c0808, 0x80990909, 0x0053070b, 0x807c0808, 0x803c0808, 0x80d90909,
    0x00170709, 0x806c0808, 0x802c0808, 0x80b90909, 0x800c0808, 0x808c0808, 0x804c0808, 0x80f90909,
    0x00030707, 0x80520808, 0x80120808, 0x00a3080d, 0x0023070a, 0x80720808, 0x80320808, 0x80c50909,
    0x000b0708, 0x80620808, 0x80220808, 0x80a50909, 0x80020808, 0x80820808, 0x80420808, 0x80e50909,
    0x00070707, 0x805a0808, 0x801a0808, 0x80950909, 0x0043070b, 0x807a0808, 0x803a0808, 0x80d50909,
    0x00130709, 0x806a0808, 0x802a0808, 0x80b50909, 0x800a0808, 0x808a0808, 0x804a0808, 0x80f50909,
    0x00050707, 0x80560808, 0x80160808, 0x00000888, 0x0033070a, 0x80760808, 0x80360808, 0x80cd0909,
    0x000f0708, 0x80660808, 0x80260808, 0x80ad0909, 0x80060808, 0x80860808, 0x80460808, 0x80ed0909,
    0x00090707, 0x805e0808, 0x801e0808, 0x809d0909, 0x0063070b, 0x807e0808, 0x803e0808, 0x80dd0909,
    0x001b0709, 0x806e0808, 0x802e0808, 0x80bd0909, 0x800e0808, 0x808e0808, 0x804e0808, 0x80fd0909,
    0x00008787, 0x80510808, 0x80110808, 0x0083080d, 0x001f0709, 0x80710808, 0x80310808, 0x80c30909,
    0x000a0707, 0x80610808, 0x80210808, 0x80a30909, 0x80010808, 0x80810808, 0x80410808, 0x80e30909,
    0x00060707, 0x80590808, 0x80190808, 0x80930909, 0x003b070a, 0x80790808, 0x80390808, 0x80d30909,
    0x00110708, 0x80690808, 0x80290808, 0x80b30909, 0x80090808, 0x80890808, 0x80490808, 0x80f30909,
    0x00040707, 0x80550808, 0x80150808, 0x01020808, 0x002b070a, 0x80750808, 0x80350808, 0x80cb0909,
    0x000d0708, 0x80650808, 0x80250808, 0x80ab0909, 0x80050808, 0x80850808, 0x80450808, 0x80eb0909,
    0x00080707, 0x805d0808, 0x801d0808, 0x809b0909, 0x0053070b, 0x807d0808, 0x803d0808, 0x80db0909,
    0x00170709, 0x806d0808, 0x802d0808, 0x80bb0909, 0x800d0808, 0x808d0808, 0x804d0808, 0x80fb0909,
    0x00030707, 0x80530808, 0x80130808, 0x00c3080d, 0x0023070a, 0x80730808, 0x80330808, 0x80c70909,
    0x000b0708, 0x80630808, 0x80230808, 0x80a70909, 0x80030808, 0x80830808, 0x80430808, 0x80e70909,
    0x00070707, 0x805b0808, 0x801b0808, 0x80970909, 0x0043070b, 0x807b0808, 0x803b0808, 0x80d70909,
    0x00130709, 0x806b0808, 0x802b0808, 0x80b70909, 0x800b0808, 0x808b0808, 0x804b0808, 0x80f70909,
    0x00050707, 0x80570808, 0x80170808, 0x00000888, 0x0033070a, 0x80770808, 0x80370808, 0x80cf0909,
    0x000f0708, 0x80670808, 0x80270808, 0x80af0909, 0x80070808, 0x80870808, 0x80470808, 0x80ef0909,
    0x00090707, 0x805f0808, 0x801f0808, 0x809f0909, 0x0063070b, 0x807f0808, 0x803f0808, 0x80df0909,
    0x001b0709, 0x806f0808, 0x802f0808, 0x80bf0909, 0x800f0808, 0x808f0808, 0x804f0808, 0x80ff0909,
    0x00008787, 0x80500808, 0x80100808, 0x0073080c, 0x001f0709, 0x80700808, 0x80300808, 0x80c00909,
    0x000a0707, 0x80600808, 0x80200808, 0x80a00909, 0x80000808, 0x80800808, 0x80400808, 0x80e00909,
    0x00060707, 0x80580808, 0x80180808, 0x80900909, 0x003b070a, 0x80780808, 0x80380808, 0x80d00909,
    0x00110708, 0x80680808, 0x80280808, 0x80b00909, 0x80080808, 0x80880808, 0x80480808, 0x80f00909,
    0x00040707, 0x80540808, 0x80140808, 0x00e3080d, 0x002b070a, 0x80740808, 0x80340808, 0x80c80909,
    0x000d0708, 0x80640808, 0x80240808, 0x80a80909, 0x80040808, 0x80840808, 0x80440808, 0x80e80909,
    0x00080707, 0x805c0808, 0x801c0808, 0x80980909, 0x0053070b, 0x807c0808, 0x803c0808, 0x80d80909,
    0x00170709, 0x806c0808, 0x802c0808, 0x80b80909, 0x800c0808, 0x808c0808, 0x804c0808, 0x80f80909,
    0x00030707, 0x80520808, 0x80120808, 0x00a3080d, 0x0023070a, 0x80720808, 0x80320808, 0x80c40909,
    0x000b0708, 0x80620808, 0x80220808, 0x80a40909, 0x80020808, 0x80820808, 0x80420808, 0x80e40909,
    0x00070707, 0x805a0808, 0x801a0808, 0x80940909, 0x0043070b, 0x807a0808, 0x803a0808, 0x80d40909,
    0x00130709, 0x806a0808, 0x802a0808, 0x80b40909, 0x800a0808, 0x808a0808, 0x804a0808, 0x80f40909,
    0x00050707, 0x80560808, 0x80160808, 0x00000888, 0x0033070a, 0x80760808, 0x80360808, 0x80cc0909,
    0x000f0708, 0x80660808, 0x80260808, 0x80ac0909, 0x80060808, 0x80860808, 0x80460808, 0x80ec0909,
    0x00090707, 0x805e0808, 0x801e0808, 0x809c0909, 0x0063070b, 0x807e0808, 0x803e0808, 0x80dc0909,
    0x001b0709, 0x806e0808, 0x802e0808, 0x80bc0909, 0x800e0808, 0x808e0808, 0x804e0808, 0x80fc0909,
    0x00008787, 0x80510808, 0x80110808, 0x0083080d, 0x001f0709, 0x80710808, 0x80310808, 0x80c20909,
    0x000a0707, 0x80610808, 0x80210808, 0x80a20909, 0x80010808, 0x80810808, 0x80410808, 0x80e20909,
    0x00060707, 0x80590808, 0x80190808, 0x80920909, 0x003b070a, 0x80790808, 0x80390808, 0x80d20909,
    0x00110708, 0x80690808, 0x80290808, 0x80b20909, 0x80090808, 0x80890808, 0x80490808, 0x80f20909,
    0x00040707, 0x80550808, 0x80150808, 0x01020808, 0x002b070a, 0x80750808, 0x80350808, 0x80ca0909,
    0x000d0708, 0x80650808, 0x80250808, 0x80aa0909, 0x80050808, 0x80850808, 0x80450808, 0x80ea0909,
    0x00080707, 0x805d0808, 0x801d0808, 0x809a0909, 0x0053070b, 0x807d0808, 0x803d0808, 0x80da0909,
    0x00170709, 0x806d0808, 0x802d0808, 0x80ba0909, 0x800d0808, 0x808d0808, 0x804d0808, 0x80fa0909,
    0x00030707, 0x80530808, 0x80130808, 0x00c3080d, 0x0023070a, 0x80730808, 0x80330808, 0x80c60909,
    0x000b0708, 0x80630808, 0x80230808, 0x80a60909, 0x80030808, 0x80830808, 0x80430808, 0x80e60909,
    0x00070707, 0x805b0808, 0x801b0808, 0x80960909, 0x0043070b, 0x807b0808, 0x803b0808, 0x80d60909,
    0x00130709, 0x806b0808, 0x802b0808, 0x80b60909, 0x800b0808, 0x808b0808, 0x804b0808, 0x80f60909,
    0x00050707, 0x80570808, 0x80170808, 0x00000888, 0x0033070a, 0x80770808, 0x80370808, 0x80ce0909,
    0x000f0708, 0x80670808, 0x80270808, 0x80ae0909, 0x80070808, 0x80870808, 0x80470808, 0x80ee0909,
    0x00090707, 0x805f0808, 0x801f0808, 0x809e0909, 0x0063070b, 0x807f0808, 0x803f0808, 0x80de0909,
    0x001b0709, 0x806f0808, 0x802f0808, 0x80be0909, 0x800f0808, 0x808f0808, 0x804f0808, 0x80fe0909,
    0x00008787, 0x80500808, 0x80100808, 0x0073080c, 0x001f0709, 0x80700808, 0x80300808, 0x80c10909,
    0x000a0707, 0x80600808, 0x80200808, 0x80a10909, 0x80000808, 0x80800808, 0x80400808, 0x80e10909,
    0x00060707, 0x80580808, 0x80180808, 0x80910909, 0x003b070a, 0x80780808, 0x80380808, 0x80d10909,
    0x00110708, 0x80680808, 0x80280808, 0x80b10909, 0x80080808, 0x80880808, 0x80480808, 0x80f10909,
    0x00040707, 0x80540808, 0x80140808, 0x00e3080d, 0x002b070a, 0x80740808, 0x80340808, 0x80c90909,
    0x000d0708, 0x80640808, 0x80240808, 0x80a90909, 0x80040808, 0x80840808, 0x80440808, 0x80e90909,
    0x00080707, 0x805c0808, 0x801c0808, 0x80990909, 0x0053070b, 0x807c0808, 0x803c0808, 0x80d90909,
    0x00170709, 0x806c0808, 0x802c0808, 0x80b90909, 0x800c0808, 0x808c0808, 0x804c0808, 0x80f90909,
    0x00030707, 0x80520808, 0x80120808, 0x00a3080d, 0x0023070a, 0x80720808, 0x80320808, 0x80c50909,
    0x000b0708, 0x80620808, 0x80220808, 0x80a50909, 0x80020808, 0x80820808, 0x80420808, 0x80e50909,
    0x00070707, 0x805a0808, 0x801a0808, 0x80950909, 0x0043070b, 0x807a0808, 0x803a0808, 0x80d50909,
    0x00130709, 0x806a0808, 0x802a0808, 0x80b50909, 0x800a0808, 0x808a0808, 0x804a0808, 0x80f50909,
    0x00050707, 0x80560808, 0x80160808, 0x00000888, 0x0033070a, 0x80760808, 0x80360808, 0x80cd0909,
    0x000f0708, 0x80660808, 0x80260808, 0x80ad0909, 0x80060808, 0x80860808, 0x80460808, 0x80ed0909,
    0x00090707, 0x805e0808, 0x801e0808, 0x809d0909, 0x0063070b, 0x807e0808, 0x803e0808, 0x80dd0909,
    0x001b0709, 0x806e0808, 0x802e0808, 0x80bd0909, 0x800e0808, 0x808e0808, 0x804e0808, 0x80fd0909,
    0x00008787, 0x80510808, 0x80110808, 0x0083080d, 0x001f0709, 0x80710808, 0x80310808, 0x80c30909,
    0x000a0707, 0x80610808, 0x80210808, 0x80a30909, 0x80010808, 0x80810808, 0x80410808, 0x80e30909,
    0x00060707, 0x80590808, 0x80190808, 0x80930909, 0x003b070a, 0x80790808, 0x80390808, 0x80d30909,
    0x00110708, 0x80690808, 0x80290808, 0x80b30909, 0x80090808, 0x80890808, 0x80490808, 0x80f30909,
    0x00040707, 0x80550808, 0x80150808, 0x01020808, 0x002b070a, 0x80750808, 0x80350808, 0x80cb0909,
    0x000d0708, 0x80650808, 0x80250808, 0x80ab0909, 0x80050808, 0x80850808, 0x80450808, 0x80eb0909,
    0x00080707, 0x805d0808, 0x801d0808, 0x809b0909, 0x0053070b, 0x807d0808, 0x803d0808, 0x80db0909,
    0x00170709, 0x806d0808, 0x802d0808, 0x80bb0909, 0x800d0808, 0x808d0808, 0x804d0808, 0x80fb0909,
    0x00030707, 0x80530808, 0x80130808, 0x00c3080d, 0x0023070a, 0x80730808, 0x80330808, 0x80c70909,
    0x000b0708, 0x80630808, 0x80230808, 0x80a70909, 0x80030808, 0x80830808, 0x80430808, 0x80e70909,
    0x00070707, 0x805b0808, 0x801b0808, 0x80970909, 0x0043070b, 0x807b0808, 0x803b0808, 0x80d70909,
    0x00130709, 0x806b0808, 0x802b0808, 0x80b70909, 0x800b0808, 0x808b0808, 0x804b0808, 0x80f70909,
    0x00050707, 0x80570808, 0x80170808, 0x00000888, 0x0033070a, 0x80770808, 0x80370808, 0x80cf0909,
    0x000f0708, 0x80670808, 0x80270808, 0x80af0909, 0x80070808, 0x80870808, 0x80470808, 0x80ef0909,
    0x00090707, 0x805f0808, 0x801f0808, 0x809f0909, 0x0063070b, 0x807f0808, 0x803f0808, 0x80df0909,
    0x001b0709, 0x806f0808, 0x802f0808, 0x80bf0909, 0x800f0808, 0x808f0808, 0x804f0808, 0x80ff0909,
];

///
pub const INFLATE_FIXED_DISTANCE_ENTRIES: [u32; 256] = [
    0x00010505, 0x0101050c, 0x00110508, 0x10010510, 0x00050506, 0x0401050e, 0x0041050a, 0x40010512,
    0x00030505, 0x0201050d, 0x00210509, 0x20010511, 0x00090507, 0x0801050f, 0x0081050b, 0x00000585,
    0x00020505, 0x0181050c, 0x00190508, 0x18010510, 0x00070506, 0x0601050e, 0x0061050a, 0x60010512,
    0x00040505, 0x0301050d, 0x00310509, 0x30010511, 0x000d0507, 0x0c01050f, 0x00c1050b, 0x00000585,
    0x00010505, 0x0101050c, 0x00110508, 0x10010510, 0x00050506, 0x0401050e, 0x0041050a, 0x40010512,
    0x00030505, 0x0201050d, 0x00210509, 0x20010511, 0x00090507, 0x0801050f, 0x0081050b, 0x00000585,
    0x00020505, 0x0181050c, 0x00190508, 0x18010510, 0x00070506, 0x0601050e, 0x0061050a, 0x60010512,
    0x00040505, 0x0301050d, 0x00310509, 0x30010511, 0x000d0507, 0x0c01050f, 0x00c1050b, 0x00000585,
    0x00010505, 0x0101050c, 0x00110508, 0x10010510, 0x00050506, 0x0401050e, 0x0041050a, 0x40010512,
    0x00030505, 0x0201050d, 0x00210509, 0x20010511, 0x00090507, 0x0801050f, 0x0081050b, 0x00000585,
    0x00020505, 0x0181050c, 0x00190508, 0x18010510, 0x00070506, 0x0601050e, 0x0061050a, 0x60010512,
    0x00040505, 0x0301050d, 0x00310509, 0x30010511, 0x000d0507, 0x0c01050f, 0x00c1050b, 0x00000585,
    0x00010505, 0x0101050c, 0x00110508, 0x10010510, 0x00050506, 0x0401050e, 0x0041050a, 0x40010512,
    0x00030505, 0x0201050d, 0x00210509, 0x20010511, 0x00090507, 0x0801050f, 0x0081050b, 0x00000585,
    0x00020505, 0x0181050c, 0x00190508, 0x18010510, 0x00070506, 0x0601050e, 0x0061050a, 0x60010512,
    0x00040505, 0x0301050d, 0x00310509, 0x30010511, 0x000d0507, 0x0c01050f, 0x00c1050b, 0x00000585,
    0x00010505, 0x0101050c, 0x00110508, 0x10010510, 0x00050506, 0x0401050e, 0x0041050a, 0x40010512,
    0x00030505, 0x0201050d, 0x00210509, 0x20010511, 0x00090507, 0x0801050f, 0x0081050b, 0x00000585,
    0x00020505, 0x0181050c, 0x00190508, 0x18010510, 0x00070506, 0x0601050e, 0x0061050a, 0x60010512,
    0x00040505, 0x0301050d, 0x00310509, 0x30010511, 0x000d0507, 0x0c01050f, 0x00c1050b, 0x00000585,
    0x00010505, 0x0101050c, 0x00110508, 0x10010510, 0x00050506, 0x0401050e, 0x0041050a, 0x40010512,
    0x00030505, 0x0201050d, 0x00210509, 0x20010511, 0x00090507, 0x0801050f, 0x0081050b, 0x00000585,
    0x00020505, 0x0181050c, 0x00190508, 0x18010510, 0x00070506, 0x0601050e, 0x0061050a, 0x60010512,
    0x00040505, 0x0301050d, 0x00310509, 0x30010511, 0x000d0507, 0x0c01050f, 0x00c1050b, 0x00000585,
    0x00010505, 0x0101050c, 0x00110508, 0x10010510, 0x00050506, 0x0401050e, 0x0041050a, 0x40010512,
    0x00030505, 0x0201050d, 0x00210509, 0x20010511, 0x00090507, 0x0801050f, 0x0081050b, 0x00000585,
    0x00020505, 0x0181050c, 0x00190508, 0x18010510, 0x00070506, 0x0601050e, 0x0061050a, 0x60010512,
    0x00040505, 0x0301050d, 0x00310509, 0x30010511, 0x000d0507, 0x0c01050f, 0x00c1050b, 0x00000585,
    0x00010505, 0x0101050c, 0x00110508, 0x10010510, 0x00050506, 0x0401050e, 0x0041050a, 0x40010512,
    0x00030505, 0x0201050d, 0x00210509, 0x20010511, 0x00090507, 0x0801050f, 0x0081050b, 0x00000585,
    0x00020505, 0x0181050c, 0x00190508, 0x18010510, 0x00070506, 0x0601050e, 0x0061050a, 0x60010512,
    0x00040505, 0x0301050d, 0x00310509, 0x30010511, 0x000d0507, 0x0c01050f, 0x00c1050b, 0x00000585,
];

///
pub const INFLATE64_FIXED_LITERAL_ENTRIES: [u32; 1024] = [
    0x00008787, 0x80500808, 0x80100808, 0x0073080c, 0x001f0709, 0x80700808, 0x80300808, 0x80c00909,
    0x000a0707, 0x80600808, 0x80200808, 0x80a00909, 0x80000808, 0x80800808, 0x80400808, 0x80e00909,
    0x00060707, 0x80580808, 0x80180808, 0x80900909, 0x003b070a, 0x80780808, 0x80380808, 0x80d00909,
    0x00110708, 0x80680808, 0x80280808, 0x80b00909, 0x80080808, 0x80880808, 0x80480808, 0x80f00909,
    0x00040707, 0x80540808, 0x80140808, 0x00e3080d, 0x002b070a, 0x80740808, 0x80340808, 0x80c80909,
    0x000d0708, 0x80640808, 0x80240808, 0x80a80909, 0x80040808, 0x80840808, 0x80440808, 0x80e80909,
    0x00080707, 0x805c0808, 0x801c0808, 0x80980909, 0x0053070b, 0x807c0808, 0x803c0808, 0x80d80909,
    0x00170709, 0x806c0808, 0x802c0808, 0x80b80909, 0x800c0808, 0x808c0808, 0x804c0808, 0x80f80909,
    0x00030707, 0x80520808, 0x80120808, 0x00a3080d, 0x0023070a, 0x80720808, 0x80320808, 0x80c40909,
    0x000b0708, 0x80620808, 0x80220808, 0x80a40909, 0x80020808, 0x80820808, 0x80420808, 0x80e40909,
    0x00070707, 0x805a0808, 0x801a0808, 0x80940909, 0x0043070b, 0x807a0808, 0x803a0808, 0x80d40909,
    0x00130709, 0x806a0808, 0x802a0808, 0x80b40909, 0x800a0808, 0x808a0808, 0x804a0808, 0x80f40909,
    0x00050707, 0x80560808, 0x80160808, 0x00000888, 0x0033070a, 0x80760808, 0x80360808, 0x80cc0909,
    0x000f0708, 0x80660808, 0x80260808, 0x80ac0909, 0x80060808, 0x80860808, 0x80460808, 0x80ec0909,
    0x00090707, 0x805e0808, 0x801e0808, 0x809c0909, 0x0063070b, 0x807e0808, 0x803e0808, 0x80dc0909,
    0x001b0709, 0x806e0808, 0x802e0808, 0x80bc0909, 0x800e0808, 0x808e0808, 0x804e0808, 0x80fc0909,
    0x00008787, 0x80510808, 0x80110808, 0x0083080d, 0x001f0709, 0x80710808, 0x80310808, 0x80c20909,
    0x000a0707, 0x80610808, 0x80210808, 0x80a20909, 0x80010808, 0x80810808, 0x80410808, 0x80e20909,
    0x00060707, 0x80590808, 0x80190808, 0x80920909, 0x003b070a, 0x80790808, 0x80390808, 0x80d20909,
    0x00110708, 0x80690808, 0x80290808, 0x80b20909, 0x80090808, 0x80890808, 0x80490808, 0x80f20909,
    0x00040707, 0x80550808, 0x80150808, 0x00034888, 0x002b070a, 0x80750808, 0x80350808, 0x80ca0909,
    0x000d0708, 0x80650808, 0x80250808, 0x80aa0909, 0x80050808, 0x80850808, 0x80450808, 0x80ea0909,
    0x00080707, 0x805d0808, 0x801d0808, 0x809a0909, 0x0053070b, 0x807d0808, 0x803d0808, 0x80da0909,
    0x00170709, 0x806d0808, 0x802d0808, 0x80ba0909, 0x800d0808, 0x808d0808, 0x804d0808, 0x80fa0909,
    0x00030707, 0x80530808, 0x80130808, 0x00c3080d, 0x0023070a, 0x80730808, 0x80330808, 0x80c60909,
    0x000b0708, 0x80630808, 0x80230808, 0x80a60909, 0x80030808, 0x80830808, 0x80430808, 0x80e60909,
    0x00070707, 0x805b0808, 0x801b0808, 0x80960909, 0x0043070b, 0x807b0808, 0x803b0808, 0x80d60909,
    0x00130709, 0x806b0808, 0x802b0808, 0x80b60909, 0x800b0808, 0x808b0808, 0x804b0808, 0x80f60909,
    0x00050707, 0x80570808, 0x80170808, 0x00000888, 0x0033070a, 0x80770808, 0x80370808, 0x80ce0909,
    0x000f0708, 0x80670808, 0x80270808, 0x80ae0909, 0x80070808, 0x80870808, 0x80470808, 0x80ee0909,
    0x00090707, 0x805f0808, 0x801f0808, 0x809e0909, 0x0063070b, 0x807f0808, 0x803f0808, 0x80de0909,
    0x001b0709, 0x806f0808, 0x802f0808, 0x80be0909, 0x800f0808, 0x808f0808, 0x804f0808, 0x80fe0909,
    0x00008787, 0x80500808, 0x80100808, 0x0073080c, 0x001f0709, 0x80700808, 0x80300808, 0x80c10909,
    0x000a0707, 0x80600808, 0x80200808, 0x80a10909, 0x80000808, 0x80800808, 0x80400808, 0x80e10909,
    0x00060707, 0x80580808, 0x80180808, 0x80910909, 0x003b070a, 0x80780808, 0x80380808, 0x80d10909,
    0x00110708, 0x80680808, 0x80280808, 0x80b10909, 0x80080808, 0x80880808, 0x80480808, 0x80f10909,
    0x00040707, 0x80540808, 0x80140808, 0x00e3080d, 0x002b070a, 0x80740808, 0x80340808, 0x80c90909,
    0x000d0708, 0x80640808, 0x80240808, 0x80a90909, 0x80040808, 0x80840808, 0x80440808, 0x80e90909,
    0x00080707, 0x805c0808, 0x801c0808, 0x80990909, 0x0053070b, 0x807c0808, 0x803c0808, 0x80d90909,
    0x00170709, 0x806c0808, 0x802c0808, 0x80b90909, 0x800c0808, 0x808c0808, 0x804c0808, 0x80f90909,
    0x00030707, 0x80520808, 0x80120808, 0x00a3080d, 0x0023070a, 0x80720808, 0x80320808, 0x80c50909,
    0x000b0708, 0x80620808, 0x80220808, 0x80a50909, 0x80020808, 0x80820808, 0x80420808, 0x80e50909,
    0x00070707, 0x805a0808, 0x801a0808, 0x80950909, 0x0043070b, 0x807a0808, 0x803a0808, 0x80d50909,
    0x00130709, 0x806a0808, 0x802a0808, 0x80b50909, 0x800a0808, 0x808a0808, 0x804a0808, 0x80f50909,
    0x00050707, 0x80560808, 0x80160808, 0x00000888, 0x0033070a, 0x80760808, 0x80360808, 0x80cd0909,
    0x000f0708, 0x80660808, 0x80260808, 0x80ad0909, 0x80060808, 0x80860808, 0x80460808, 0x80ed0909,
    0x00090707, 0x805e0808, 0x801e0808, 0x809d0909, 0x0063070b, 0x807e0808, 0x803e0808, 0x80dd0909,
    0x001b0709, 0x806e0808, 0x802e0808, 0x80bd0909, 0x800e0808, 0x808e0808, 0x804e0808, 0x80fd0909,
    0x00008787, 0x80510808, 0x80110808, 0x0083080d, 0x001f0709, 0x80710808, 0x80310808, 0x80c30909,
    0x000a0707, 0x80610808, 0x80210808, 0x80a30909, 0x80010808, 0x80810808, 0x80410808, 0x80e30909,
    0x00060707, 0x80590808, 0x80190808, 0x80930909, 0x003b070a, 0x80790808, 0x80390808, 0x80d30909,
    0x00110708, 0x80690808, 0x80290808, 0x80b30909, 0x80090808, 0x80890808, 0x80490808, 0x80f30909,
    0x00040707, 0x80550808, 0x80150808, 0x00034888, 0x002b070a, 0x80750808, 0x80350808, 0x80cb0909,
    0x000d0708, 0x80650808, 0x80250808, 0x80ab0909, 0x80050808, 0x80850808, 0x80450808, 0x80eb0909,
    0x00080707, 0x805d0808, 0x801d0808, 0x809b0909, 0x0053070b, 0x807d0808, 0x803d0808, 0x80db0909,
    0x00170709, 0x806d0808, 0x802d0808, 0x80bb0909, 0x800d0808, 0x808d0808, 0x804d0808, 0x80fb0909,
    0x00030707, 0x80530808, 0x80130808, 0x00c3080d, 0x0023070a, 0x80730808, 0x80330808, 0x80c70909,
    0x000b0708, 0x80630808, 0x80230808, 0x80a70909, 0x80030808, 0x80830808, 0x80430808, 0x80e70909,
    0x00070707, 0x805b0808, 0x801b0808, 0x80970909, 0x0043070b, 0x807b0808, 0x803b0808, 0x80d70909,
    0x00130709, 0x806b0808, 0x802b0808, 0x80b70909, 0x800b0808, 0x808b0808, 0x804b0808, 0x80f70909,
    0x00050707, 0x80570808, 0x80170808, 0x00000888, 0x0033070a, 0x80770808, 0x80370808, 0x80cf0909,
    0x000f0708, 0x80670808, 0x80270808, 0x80af0909, 0x80070808, 0x80870808, 0x80470808, 0x80ef0909,
    0x00090707, 0x805f0808, 0x801f0808, 0x809f0909, 0x0063070b, 0x807f0808, 0x803f0808, 0x80df0909,
    0x001b0709, 0x806f0808, 0x802f0808, 0x80bf0909, 0x800f0808, 0x808f0808, 0x804f0808, 0x80ff0909,
    0x00008787, 0x80500808, 0x80100808, 0x0073080c, 0x001f0709, 0x80700808, 0x80300808, 0x80c00909,
    0x000a0707, 0x80600808, 0x80200808, 0x80a00909, 0x80000808, 0x80800808, 0x80400808, 0x80e00909,
    0x00060707, 0x80580808, 0x80180808, 0x80900909, 0x003b070a, 0x80780808, 0x80380808, 0x80d00909,
    0x00110708, 0x80680808, 0x80280808, 0x80b00909, 0x80080808, 0x80880808, 0x80480808, 0x80f00909,
    0x00040707, 0x80540808, 0x80140808, 0x00e3080d, 0x002b070a, 0x80740808, 0x80340808, 0x80c80909,
    0x000d0708, 0x80640808, 0x80240808, 0x80a80909, 0x80040808, 0x80840808, 0x80440808, 0x80e80909,
    0x00080707, 0x805c0808, 0x801c0808, 0x80980909, 0x0053070b, 0x807c0808, 0x803c0808, 0x80d80909,
    0x00170709, 0x806c0808, 0x802c0808, 0x80b80909, 0x800c0808, 0x808c0808, 0x804c0808, 0x80f80909,
    0x00030707, 0x80520808, 0x80120808, 0x00a3080d, 0x0023070a, 0x80720808, 0x80320808, 0x80c40909,
    0x000b0708, 0x80620808, 0x80220808, 0x80a40909, 0x80020808, 0x80820808, 0x80420808, 0x80e40909,
    0x00070707, 0x805a0808, 0x801a0808, 0x80940909, 0x0043070b, 0x807a0808, 0x803a0808, 0x80d40909,
    0x00130709, 0x806a0808, 0x802a0808, 0x80b40909, 0x800a0808, 0x808a0808, 0x804a0808, 0x80f40909,
    0x00050707, 0x80560808, 0x80160808, 0x00000888, 0x0033070a, 0x80760808, 0x80360808, 0x80cc0909,
    0x000f0708, 0x80660808, 0x80260808, 0x80ac0909, 0x80060808, 0x80860808, 0x80460808, 0x80ec0909,
    0x00090707, 0x805e0808, 0x801e0808, 0x809c0909, 0x0063070b, 0x807e0808, 0x803e0808, 0x80dc0909,
    0x001b0709, 0x806e0808, 0x802e0808, 0x80bc0909, 0x800e0808, 0x808e0808, 0x804e0808, 0x80fc0909,
    0x00008787, 0x80510808, 0x80110808, 0x0083080d, 0x001f0709, 0x80710808, 0x80310808, 0x80c20909,
    0x000a0707, 0x80610808, 0x80210808, 0x80a20909, 0x80010808, 0x80810808, 0x80410808, 0x80e20909,
    0x00060707, 0x80590808, 0x80190808, 0x80920909, 0x003b070a, 0x80790808, 0x80390808, 0x80d20909,
    0x00110708, 0x80690808, 0x80290808, 0x80b20909, 0x80090808, 0x80890808, 0x80490808, 0x80f20909,
    0x00040707, 0x80550808, 0x80150808, 0x00034888, 0x002b070a, 0x80750808, 0x80350808, 0x80ca0909,
    0x000d0708, 0x80650808, 0x80250808, 0x80aa0909, 0x80050808, 0x80850808, 0x80450808, 0x80ea0909,
    0x00080707, 0x805d0808, 0x801d0808, 0x809a0909, 0x0053070b, 0x807d0808, 0x803d0808, 0x80da0909,
    0x00170709, 0x806d0808, 0x802d0808, 0x80ba0909, 0x800d0808, 0x808d0808, 0x804d0808, 0x80fa0909,
    0x00030707, 0x80530808, 0x80130808, 0x00c3080d, 0x0023070a, 0x80730808, 0x80330808, 0x80c60909,
    0x000b0708, 0x80630808, 0x80230808, 0x80a60909, 0x80030808, 0x80830808, 0x80430808, 0x80e60909,
    0x00070707, 0x805b0808, 0x801b0808, 0x80960909, 0x0043070b, 0x807b0808, 0x803b0808, 0x80d60909,
    0x00130709, 0x806b0808, 0x802b0808, 0x80b60909, 0x800b0808, 0x808b0808, 0x804b0808, 0x80f60909,
    0x00050707, 0x80570808, 0x80170808, 0x00000888, 0x0033070a, 0x80770808, 0x80370808, 0x80ce0909,
    0x000f0708, 0x80670808, 0x80270808, 0x80ae0909, 0x80070808, 0x80870808, 0x80470808, 0x80ee0909,
    0x00090707, 0x805f0808, 0x801f0808, 0x809e0909, 0x0063070b, 0x807f0808, 0x803f0808, 0x80de0909,
    0x001b0709, 0x806f0808, 0x802f0808, 0x80be0909, 0x800f0808, 0x808f0808, 0x804f0808, 0x80fe0909,
    0x00008787, 0x80500808, 0x80100808, 0x0073080c, 0x001f0709, 0x80700808, 0x80300808, 0x80c10909,
    0x000a0707, 0x80600808, 0x80200808, 0x80a10909, 0x80000808, 0x80800808, 0x80400808, 0x80e10909,
    0x00060707, 0x80580808, 0x80180808, 0x80910909, 0x003b070a, 0x80780808, 0x80380808, 0x80d10909,
    0x00110708, 0x80680808, 0x80280808, 0x80b10909, 0x80080808, 0x80880808, 0x80480808, 0x80f10909,
    0x00040707, 0x80540808, 0x80140808, 0x00e3080d, 0x002b070a, 0x80740808, 0x80340808, 0x80c90909,
    0x000d0708, 0x80640808, 0x80240808, 0x80a90909, 0x80040808, 0x80840808, 0x80440808, 0x80e90909,
    0x00080707, 0x805c0808, 0x801c0808, 0x80990909, 0x0053070b, 0x807c0808, 0x803c0808, 0x80d90909,
    0x00170709, 0x806c0808, 0x802c0808, 0x80b90909, 0x800c0808, 0x808c0808, 0x804c0808, 0x80f90909,
    0x00030707, 0x80520808, 0x80120808, 0x00a3080d, 0x0023070a, 0x80720808, 0x80320808, 0x80c50909,
    0x000b0708, 0x80620808, 0x80220808, 0x80a50909, 0x80020808, 0x80820808, 0x80420808, 0x80e50909,
    0x00070707, 0x805a0808, 0x801a0808, 0x80950909, 0x0043070b, 0x807a0808, 0x803a0808, 0x80d50909,
    0x00130709, 0x806a0808, 0x802a0808, 0x80b50909, 0x800a0808, 0x808a0808, 0x804a0808, 0x80f50909,
    0x00050707, 0x80560808, 0x80160808, 0x00000888, 0x0033070a, 0x80760808, 0x80360808, 0x80cd0909,
    0x000f0708, 0x80660808, 0x80260808, 0x80ad0909, 0x80060808, 0x80860808, 0x80460808, 0x80ed0909,
    0x00090707, 0x805e0808, 0x801e0808, 0x809d0909, 0x0063070b, 0x807e0808, 0x803e0808, 0x80dd0909,
    0x001b0709, 0x806e0808, 0x802e0808, 0x80bd0909, 0x800e0808, 0x808e0808, 0x804e0808, 0x80fd0909,
    0x00008787, 0x80510808, 0x80110808, 0x0083080d, 0x001f0709, 0x80710808, 0x80310808, 0x80c30909,
    0x000a0707, 0x80610808, 0x80210808, 0x80a30909, 0x80010808, 0x80810808, 0x80410808, 0x80e30909,
    0x00060707, 0x80590808, 0x80190808, 0x80930909, 0x003b070a, 0x80790808, 0x80390808, 0x80d30909,
    0x00110708, 0x80690808, 0x80290808, 0x80b30909, 0x80090808, 0x80890808, 0x80490808, 0x80f30909,
    0x00040707, 0x80550808, 0x80150808, 0x00034888, 0x002b070a, 0x80750808, 0x80350808, 0x80cb0909,
    0x000d0708, 0x80650808, 0x80250808, 0x80ab0909, 0x80050808, 0x80850808, 0x80450808, 0x80eb0909,
    0x00080707, 0x805d0808, 0x801d0808, 0x809b0909, 0x0053070b, 0x807d0808, 0x803d0808, 0x80db0909,
    0x00170709, 0x806d0808, 0x802d0808, 0x80bb0909, 0x800d0808, 0x808d0808, 0x804d0808, 0x80fb0909,
    0x00030707, 0x80530808, 0x80130808, 0x00c3080d, 0x0023070a, 0x80730808, 0x80330808, 0x80c70909,
    0x000b0708, 0x80630808, 0x80230808, 0x80a70909, 0x80030808, 0x80830808, 0x80430808, 0x80e70909,
    0x00070707, 0x805b0808, 0x801b0808, 0x80970909, 0x0043070b, 0x807b0808, 0x803b0808, 0x80d70909,
    0x00130709, 0x806b0808, 0x802b0808, 0x80b70909, 0x800b0808, 0x808b0808, 0x804b0808, 0x80f70909,
    0x00050707, 0x80570808, 0x80170808, 0x00000888, 0x0033070a, 0x80770808, 0x80370808, 0x80cf0909,
    0x000f0708, 0x80670808, 0x80270808, 0x80af0909, 0x80070808, 0x80870808, 0x80470808, 0x80ef0909,
    0x00090707, 0x805f0808, 0x801f0808, 0x809f0909, 0x0063070b, 0x807f0808, 0x803f0808, 0x80df0909,
    0x001b0709, 0x806f0808, 0x802f0808, 0x80bf0909, 0x800f0808, 0x808f0808, 0x804f0808, 0x80ff0909,
];

///
pub const INFLATE64_FIXED_DISTANCE_ENTRIES: [u32; 256] = [
    0x00010505, 0x0101050c, 0x00110508, 0x10010510, 0x00050506, 0x0401050e, 0x0041050a, 0x40010512,
    0x00030505, 0x0201050d, 0x00210509, 0x20010511, 0x00090507, 0x0801050f, 0x0081050b, 0x80010513,
    0x00020505, 0x0181050c, 0x00190508, 0x18010510, 0x00070506, 0x0601050e, 0x0061050a, 0x60010512,
    0x00040505, 0x0301050d, 0x00310509, 0x30010511, 0x000d0507, 0x0c01050f, 0x00c1050b, 0xc0010513,
    0x00010505, 0x0101050c, 0x00110508, 0x10010510, 0x00050506, 0x0401050e, 0x0041050a, 0x40010512,
    0x00030505, 0x0201050d, 0x00210509, 0x20010511, 0x00090507, 0x0801050f, 0x0081050b, 0x80010513,
    0x00020505, 0x0181050c, 0x00190508, 0x18010510, 0x00070506, 0x0601050e, 0x0061050a, 0x60010512,
    0x00040505, 0x0301050d, 0x00310509, 0x30010511, 0x000d0507, 0x0c01050f, 0x00c1050b, 0xc0010513,
    0x00010505, 0x0101050c, 0x00110508, 0x10010510, 0x00050506, 0x0401050e, 0x0041050a, 0x40010512,
    0x00030505, 0x0201050d, 0x00210509, 0x20010511, 0x00090507, 0x0801050f, 0x0081050b, 0x80010513,
    0x00020505, 0x0181050c, 0x00190508, 0x18010510, 0x00070506, 0x0601050e, 0x0061050a, 0x60010512,
    0x00040505, 0x0301050d, 0x00310509, 0x30010511, 0x000d0507, 0x0c01050f, 0x00c1050b, 0xc0010513,
    0x00010505, 0x0101050c, 0x00110508, 0x10010510, 0x00050506, 0x0401050e, 0x0041050a, 0x40010512,
    0x00030505, 0x0201050d, 0x00210509, 0x20010511, 0x00090507, 0x0801050f, 0x0081050b, 0x80010513,
    0x00020505, 0x0181050c, 0x00190508, 0x18010510, 0x00070506, 0x0601050e, 0x0061050a, 0x60010512,
    0x00040505, 0x0301050d, 0x00310509, 0x30010511, 0x000d0507, 0x0c01050f, 0x00c1050b, 0xc0010513,
    0x00010505, 0x0101050c, 0x00110508, 0x10010510, 0x00050506, 0x0401050e, 0x0041050a, 0x40010512,
    0x00030505, 0x0201050d, 0x00210509, 0x20010511, 0x00090507, 0x0801050f, 0x0081050b, 0x80010513,
    0x00020505, 0x0181050c, 0x00190508, 0x18010510, 0x00070506, 0x0601050e, 0x0061050a, 0x60010512,
    0x00040505, 0x0301050d, 0x00310509, 0x30010511, 0x000d0507, 0x0c01050f, 0x00c1050b, 0xc0010513,
    0x00010505, 0x0101050c, 0x00110508, 0x10010510, 0x00050506, 0x0401050e, 0x0041050a, 0x40010512,
    0x00030505, 0x0201050d, 0x00210509, 0x20010511, 0x00090507, 0x0801050f, 0x0081050b, 0x80010513,
    0x00020505, 0x0181050c, 0x00190508, 0x18010510, 0x00070506, 0x0601050e, 0x0061050a, 0x60010512,
    0x00040505, 0x0301050d, 0x00310509, 0x30010511, 0x000d0507, 0x0c01050f, 0x00c1050b, 0xc0010513,
    0x00010505, 0x0101050c, 0x00110508, 0x10010510, 0x00050506, 0x0401050e, 0x0041050a, 0x40010512,
    0x00030505, 0x0201050d, 0x00210509, 0x20010511, 0x00090507, 0x0801050f, 0x0081050b, 0x80010513,
    0x00020505, 0x0181050c, 0x00190508, 0x18010510, 0x00070506, 0x0601050e, 0x0061050a, 0x60010512,
    0x00040505, 0x0301050d, 0x00310509, 0x30010511, 0x000d0507, 0x0c01050f, 0x00c1050b, 0xc0010513,
    0x00010505, 0x0101050c, 0x00110508, 0x10010510, 0x00050506, 0x0401050e, 0x0041050a, 0x40010512,
    0x00030505, 0x0201050d, 0x00210509, 0x20010511, 0x00090507, 0x0801050f, 0x0081050b, 0x80010513,
    0x00020505, 0x0181050c, 0x00190508, 0x18010510, 0x00070506, 0x0601050e, 0x0061050a, 0x60010512,
    0x00040505, 0x0301050d, 0x00310509, 0x30010511, 0x000d0507, 0x0c01050f, 0x00c1050b, 0xc0010513,
];

///
pub const INFLATE_ONE_HOT: [u8; 32] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

/// log2 returns the floor of the base-2 logarithm of `n`, or 0 for 0.
pub fn log2(n: u32) -> u32 {
    if n == 0 {
        return 0;
    }
    return 31 - n.leading_zeros();
}

/// deflate_round_up_divide divides `n` by `d`, rounding up.
pub fn deflate_round_up_divide(n: i32, d: i32) -> i32 {
    return (n + (d - 1)) / d;
}

/// inflate_input_ended reports whether an I/O error means the input ended.
pub fn inflate_input_ended(err: IoError) -> bool {
    return err == IoError::EOF || err == IoError::Unexpected_EOF || err == IoError::Short_Buffer;
}

/// inflate_input_error maps an I/O error to the codec Error, turning input endings into `.Stream_Too_Short`.
pub fn inflate_input_error(err: IoError) -> Error {
    if inflate_input_ended(err) {
        return Error::General(General_Error::Stream_Too_Short);
    }
    return Error::Io(err);
}
