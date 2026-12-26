//! Shared constants, format properties and small helpers for LZMA, LZMA2 and lzip.
//! Internal constants are crate-visible so the encoder, decoder, lzip and stream modules can share them.

use crate::xz_codec::lzma::errors::{
    general_error, io_error, Error, General_Error, Io_Error, LZMA_Error,
};

/// Output a `Reader` decodes per step on top of its dictionary when `Options.chunk_size` is zero; at least a quarter of the dictionary is used.
pub const CHUNK_SIZE: usize = 256 * 1024;

/// The lzip format's header size: magic, version and coded dictionary size.
pub const LZIP_HEADER_SIZE: usize = 6;
/// The size of the lzip trailer.
pub const LZIP_TRAILER_SIZE: usize = 20;
/// The lzip format version this package writes.
pub const LZIP_VERSION: u8 = 1;
/// The largest lzip dictionary size (512 MiB).
pub const LZIP_DICT_SIZE_MAX: u32 = 1 << 29;
/// The fixed LZMA properties of an lzip member.
pub const LZIP_PROPERTIES: Properties = Properties {
    lc: 3,
    lp: 0,
    pb: 2,
    dict_size: 0,
};
/// lc + lp of the fixed lzip properties.
pub const LZIP_LC_LP: usize = 3;

/// The magic bytes that start an lzip member.
pub const LZIP_MAGIC: [u8; 4] = [b'L', b'Z', b'I', b'P'];

/// The trailer that ends each lzip member.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Lzip_Trailer {
    /// CRC32 of the member's uncompressed data.
    pub crc32: u32,
    /// Uncompressed data size.
    pub data_size: u64,
    /// The whole member's size, header and trailer included.
    pub member_size: u64,
}

impl Lzip_Trailer {
    /// Decodes a 20-byte little-endian trailer.
    pub fn from_bytes(bytes: &[u8; LZIP_TRAILER_SIZE]) -> Lzip_Trailer {
        let crc = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        let data = u64::from_le_bytes([
            bytes[4], bytes[5], bytes[6], bytes[7], bytes[8], bytes[9], bytes[10], bytes[11],
        ]);
        let member = u64::from_le_bytes([
            bytes[12], bytes[13], bytes[14], bytes[15], bytes[16], bytes[17], bytes[18], bytes[19],
        ]);
        return Lzip_Trailer {
            crc32: crc,
            data_size: data,
            member_size: member,
        };
    }

    /// Encodes the trailer as 20 little-endian bytes.
    pub fn to_bytes(&self) -> [u8; LZIP_TRAILER_SIZE] {
        let crc = self.crc32.to_le_bytes();
        let data = self.data_size.to_le_bytes();
        let member = self.member_size.to_le_bytes();
        let mut out = [0u8; LZIP_TRAILER_SIZE];
        out[0] = crc[0];
        out[1] = crc[1];
        out[2] = crc[2];
        out[3] = crc[3];
        out[4] = data[0];
        out[5] = data[1];
        out[6] = data[2];
        out[7] = data[3];
        out[8] = data[4];
        out[9] = data[5];
        out[10] = data[6];
        out[11] = data[7];
        out[12] = member[0];
        out[13] = member[1];
        out[14] = member[2];
        out[15] = member[3];
        out[16] = member[4];
        out[17] = member[5];
        out[18] = member[6];
        out[19] = member[7];
        return out;
    }
}

/// An LZMA stream's parameters, as its five properties bytes store them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Properties {
    /// Literal context bits, up to `LC_MAX`.
    pub lc: u8,
    /// Literal position bits, up to `LP_MAX`.
    pub lp: u8,
    /// Position bits, up to `PB_MAX`.
    pub pb: u8,
    /// Dictionary size in bytes.
    pub dict_size: u32,
}

/// lc 3, lp 0, pb 2 and an 8 MiB dictionary.
pub const DEFAULT_PROPERTIES: Properties = Properties {
    lc: 3,
    lp: 0,
    pb: 2,
    dict_size: 8 << 20,
};

/// Size of the lc/lp/pb byte and dictionary size.
pub const PROPERTIES_SIZE: usize = 5;
/// Size of a `.lzma` header: properties and uncompressed size.
pub const HEADER_SIZE: usize = PROPERTIES_SIZE + 8;
/// A `.lzma` header's uncompressed size when not known.
pub const UNKNOWN_SIZE: u64 = u64::MAX;
/// Smaller dictionaries are raised to this.
pub const DICT_SIZE_MIN: u32 = 1 << 12;
/// Maximum literal context bits.
pub const LC_MAX: u8 = 8;
/// Maximum literal position bits.
pub const LP_MAX: u8 = 4;
/// Maximum position bits.
pub const PB_MAX: u8 = 4;
/// LZMA2's limit on lc + lp.
pub const LZMA2_LCLP_MAX: u8 = 4;
/// The largest LZMA2 dictionary byte, for 4 GiB - 1.
pub const LZMA2_DICT_PROP_MAX: u8 = 40;

/// The encoder's match finder: hash chains or binary trees, hashing 2 to 5 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Match_Finder_Kind {
    /// Hash chain over 4-byte hashes.
    HC4 = 0,
    /// Hash chain over 5-byte hashes.
    HC5 = 1,
    /// Binary tree over 2-byte hashes.
    BT2 = 2,
    /// Binary tree over 3-byte hashes.
    BT3 = 3,
    /// Binary tree over 4-byte hashes.
    BT4 = 4,
    /// Binary tree over 5-byte hashes.
    BT5 = 5,
    ///
    Invalid = 0xFF,
}

/// The encoder's settings; `level_options` gives a level's defaults.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    /// Literal context bits; lc + lp is at most 4 for LZMA2.
    pub lc: u8,
    /// Literal position bits.
    pub lp: u8,
    /// Position bits.
    pub pb: u8,
    /// Cut to the input size, but not below `DICT_SIZE_MIN`.
    pub dict_size: u32,
    /// The SDK's fast parser instead of its optimal one.
    pub fast: bool,
    /// A match this long ends the search; clamped to 5..=273.
    pub nice_len: u32,
    /// Match finder search depth; 0 picks one from `nice_len`.
    pub depth: u32,
    /// Match finder kind.
    pub match_finder: Match_Finder_Kind,
    /// End with an end marker; ignored for LZMA2.
    pub end_marker: bool,
}

impl Default for Options {
    fn default() -> Self {
        return Options {
            lc: 0,
            lp: 0,
            pb: 0,
            dict_size: 0,
            fast: false,
            nice_len: 0,
            depth: 0,
            match_finder: Match_Finder_Kind::HC4,
            end_marker: false,
        };
    }
}

/// A preset as in xz, from 0 (fastest) to 9 (best).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i32)]
pub enum Level {
    /// Fastest preset.
    Level_0 = 0,
    /// Preset 1.
    Level_1 = 1,
    /// Preset 2.
    Level_2 = 2,
    /// Preset 3.
    Level_3 = 3,
    /// Preset 4.
    Level_4 = 4,
    /// Preset 5.
    Level_5 = 5,
    /// Default preset.
    Level_6 = 6,
    /// Preset 7.
    Level_7 = 7,
    /// Preset 8.
    Level_8 = 8,
    /// Best preset.
    Level_9 = 9,
}

impl Level {
    /// Fastest preset alias.
    pub const Fastest: Level = Level::Level_0;
    /// Default preset alias.
    pub const Default: Level = Level::Level_6;
    /// Best preset alias.
    pub const Best: Level = Level::Level_9;
}

impl Default for Level {
    fn default() -> Self {
        return Level::Level_6;
    }
}

const LEVEL_DICT_POW2: [u8; 10] = [18, 20, 21, 22, 22, 23, 23, 24, 25, 26];
const LEVEL_NICE_LEN: [u32; 10] = [128, 128, 273, 273, 16, 32, 64, 64, 64, 64];
const LEVEL_DEPTH: [u32; 10] = [4, 8, 24, 48, 0, 0, 0, 0, 0, 0];

const LITERAL_NEXT_STATES: [u8; NUM_STATES] = [0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 4, 5];
const MATCH_NEXT_STATES: [u8; NUM_STATES] = [7, 7, 7, 7, 7, 7, 7, 10, 10, 10, 10, 10];
const REP_NEXT_STATES: [u8; NUM_STATES] = [8, 8, 8, 8, 8, 8, 8, 11, 11, 11, 11, 11];
const SHORT_REP_NEXT_STATES: [u8; NUM_STATES] = [9, 9, 9, 9, 9, 9, 9, 11, 11, 11, 11, 11];

/// Number of bits in a bit model total.
pub const NUM_BIT_MODEL_TOTAL_BITS: u32 = 11;
/// Total weight of a binary probability model.
pub const BIT_MODEL_TOTAL: u32 = 1 << NUM_BIT_MODEL_TOTAL_BITS;
/// Probability adaptation shift per coded bit.
pub const NUM_MOVE_BITS: u32 = 5;
/// Range coder normalization threshold.
pub const TOP_VALUE: u32 = 1 << 24;
/// Initial probability for every binary model.
pub const PROB_INIT: u16 = (BIT_MODEL_TOTAL >> 1) as u16;
/// Bytes consumed when initializing the range decoder.
pub const RC_INIT_SIZE: usize = 5;
/// Maximum input lookahead required by one range-coder step.
pub const REQUIRED_INPUT_MAX: usize = 20;

/// Maximum number of position bits (pb).
pub const NUM_POS_BITS_MAX: u32 = 4;
/// Maximum number of position states for pb = 4.
pub const NUM_POS_STATES_MAX: usize = 1 << NUM_POS_BITS_MAX;
/// Bits in the low length coder tree.
pub const LEN_NUM_LOW_BITS: u32 = 3;
/// Symbols in each low length coder tree.
pub const LEN_NUM_LOW_SYMBOLS: usize = 1 << LEN_NUM_LOW_BITS;
/// Bits in the high length coder tree.
pub const LEN_NUM_HIGH_BITS: u32 = 8;
/// Symbols in the high length coder tree.
pub const LEN_NUM_HIGH_SYMBOLS: usize = 1 << LEN_NUM_HIGH_BITS;
/// Offset of the low length coder tree in the probability table.
pub const LEN_LOW: usize = 0;
/// Offset of the high length coder tree in the probability table.
pub const LEN_HIGH: usize = LEN_LOW + 2 * (NUM_POS_STATES_MAX << LEN_NUM_LOW_BITS);
/// Number of probabilities used by the length coders.
pub const NUM_LEN_PROBS: usize = LEN_HIGH + LEN_NUM_HIGH_SYMBOLS;
/// First choice bit of the length coder.
pub const LEN_CHOICE: usize = LEN_LOW;
/// Second choice bit of the length coder.
pub const LEN_CHOICE2: usize = LEN_LOW + LEN_NUM_LOW_SYMBOLS;

/// Number of LZMA literal/match state values.
pub const NUM_STATES: usize = 12;
/// Padded state count used by state-indexed tables.
pub const NUM_STATES2: usize = 16;
/// Number of states used by literal contexts.
pub const NUM_LIT_STATES: usize = 7;

/// First position slot encoded with a reverse bit tree.
pub const START_POS_MODEL_INDEX: usize = 4;
/// First position slot encoded with direct bits.
pub const END_POS_MODEL_INDEX: usize = 14;
/// Number of distance slots using the full reverse bit tree.
pub const NUM_FULL_DISTANCES: usize = 1 << (END_POS_MODEL_INDEX >> 1);
/// Bits in a position slot symbol.
pub const NUM_POS_SLOT_BITS: usize = 6;
/// Number of length-to-position state groups.
pub const NUM_LEN_TO_POS_STATES: usize = 4;
/// Bits in the reverse alignment bit tree.
pub const NUM_ALIGN_BITS: u32 = 4;
/// Number of probabilities in the alignment bit tree.
pub const ALIGN_TABLE_SIZE: usize = 1 << NUM_ALIGN_BITS;

/// Shortest match length.
pub const MATCH_MIN_LEN: u32 = 2;
/// Longest match length (273).
pub const MATCH_MAX_LEN: u32 =
    MATCH_MIN_LEN + (LEN_NUM_LOW_SYMBOLS * 2 + LEN_NUM_HIGH_SYMBOLS - 1) as u32;

/// Offset of the special-position probabilities.
pub const SPEC_POS: usize = 0;
/// Offset of the long rep0 probabilities.
pub const IS_REP0_LONG: usize = SPEC_POS + NUM_FULL_DISTANCES;
/// Offset of the rep-match length coder probabilities.
pub const REP_LEN_CODER: usize = IS_REP0_LONG + (NUM_STATES2 << NUM_POS_BITS_MAX as usize);
/// Offset of the normal match length coder probabilities.
pub const LEN_CODER: usize = REP_LEN_CODER + NUM_LEN_PROBS;
/// Offset of the is-match probabilities.
pub const IS_MATCH: usize = LEN_CODER + NUM_LEN_PROBS;
/// Offset of the alignment probabilities.
pub const ALIGN: usize = IS_MATCH + (NUM_STATES2 << NUM_POS_BITS_MAX as usize);
/// Offset of the is-rep probabilities.
pub const IS_REP: usize = ALIGN + ALIGN_TABLE_SIZE;
/// Offset of rep0 selection probabilities.
pub const IS_REP_G0: usize = IS_REP + NUM_STATES;
/// Offset of rep1 selection probabilities.
pub const IS_REP_G1: usize = IS_REP_G0 + NUM_STATES;
/// Offset of rep2 selection probabilities.
pub const IS_REP_G2: usize = IS_REP_G1 + NUM_STATES;
/// Offset of the position slot probabilities.
pub const POS_SLOT: usize = IS_REP_G2 + NUM_STATES;
/// Offset of the literal coder probabilities.
pub const LITERAL: usize = POS_SLOT + (NUM_LEN_TO_POS_STATES << NUM_POS_SLOT_BITS);
/// Fixed number of probabilities before literal and rep0long arrays.
pub const NUM_BASE_PROBS: usize = LITERAL;
/// Number of probabilities in one literal coder tree.
pub const LITERAL_CODER_SIZE: usize = 0x300;

/// Number of recent distances kept by the LZMA state.
pub const NUM_REPS: usize = 4;
/// Total number of length symbols (low, mid, high).
pub const LEN_NUM_SYMBOLS_TOTAL: usize = LEN_NUM_LOW_SYMBOLS * 2 + LEN_NUM_HIGH_SYMBOLS;
/// Bits shifted out when computing move prices.
pub const NUM_MOVE_REDUCING_BITS: u32 = 4;
/// Fractional bits used by bit price tables.
pub const NUM_BIT_PRICE_SHIFT_BITS: u32 = 4;
/// Maximum number of consecutive rep-match lengths.
pub const REP_LEN_COUNT: i32 = 64;
/// Size of the optimal parser match array.
pub const NUM_OPTS: usize = 1 << 11;
/// Maximum header reserve bytes in the range encoder output.
pub const PACK_RESERVE: usize = NUM_OPTS * 8;
/// Maximum dictionary log2 size used by distance tables.
pub const DIC_LOG_SIZE_MAX: u32 = 32;
/// Maximum size of the distance slot table.
pub const DIST_TABLE_SIZE_MAX: usize = (DIC_LOG_SIZE_MAX as usize) * 2;
/// Mask for the alignment bit tree index.
pub const ALIGN_MASK: usize = ALIGN_TABLE_SIZE - 1;
/// Sentinel price representing an unreachable parse state.
pub const INFINITY_PRICE: u32 = 1 << 30;
/// Marker stored in the optimal parse table for literal steps.
pub const MARK_LIT: u32 = 0xFFFF_FFFF;
/// Largest history size accepted by the match finder.
pub const MAX_HISTORY_SIZE: u32 = 15 << 28;
/// Literal state following a match.
pub const STATE_LIT_AFTER_MATCH: u32 = 4;
/// Literal state following a repeated match.
pub const STATE_LIT_AFTER_REP: u32 = 5;
/// Match state following a literal.
pub const STATE_MATCH_AFTER_LIT: u32 = 7;
/// Rep-match state following a literal.
pub const STATE_REP_AFTER_LIT: u32 = 8;
/// Minimum allowed nice-match length.
pub const NICE_LEN_MIN: u32 = 5;
/// Extra bytes added to compression bounds for headers.
pub const COMPRESS_BOUND_SLACK: usize = 1024;
/// Dictionary bytes preserved between streaming LZMA2 chunks.
pub const LZMA2_KEEP_WINDOW_SIZE: usize = LZMA2_UNPACK_CHUNK_MAX;
/// Target uncompressed block size used by the streaming encoder.
pub const CODE_BLOCK_UNPACK: usize = 1 << 17;
/// Lookahead bytes retained by the streaming writer.
pub const WRITER_LOOKAHEAD: usize = 4 * NUM_OPTS;
/// Alignment for moving the match-finder block.
pub const BLOCK_MOVE_ALIGN: usize = 1 << 7;
/// Alignment of block-size limits.
pub const BLOCK_SIZE_ALIGN: usize = 1 << 16;
/// Largest block size representable by the streaming driver.
pub const BLOCK_SIZE_MAX: u64 = 0xFFFF_FFFFu64 - BLOCK_SIZE_ALIGN as u64 + 1;

/// Size of the 2-byte match-finder hash table.
pub const MF_HASH2_SIZE: u32 = 1 << 10;
/// Size of the 3-byte match-finder hash table.
pub const MF_HASH3_SIZE: u32 = 1 << 16;
/// Alias for the fixed 3-byte hash table size.
pub const MF_FIX3_HASH_SIZE: u32 = MF_HASH2_SIZE;
/// Start of the 4/5-byte match-finder hash table.
pub const MF_FIX4_HASH_SIZE: u32 = MF_HASH2_SIZE + MF_HASH3_SIZE;
/// CRC hash shift for the third byte.
pub const MF_CRC_SHIFT_1: u32 = 5;
/// CRC hash shift for the fifth byte.
pub const MF_CRC_SHIFT_2: u32 = 10;
/// CRC polynomial used by the match finder.
pub const MF_CRC_POLY: u32 = 0xEDB8_8320;
/// Empty match-finder hash entry.
pub const MF_EMPTY_HASH: u32 = 0;
/// Normalization threshold used when advancing hash positions.
pub const MF_MAX_VAL_FOR_NORMALIZE: u32 = 0;
/// Invalid rep-match code sentinel.
pub const BAD_REP_CODE: u32 = 0xC000_0000 - 0x400;

/// LZMA2 chunk control: copy bytes and reset the dictionary.
pub const LZMA2_CONTROL_COPY_RESET_DICT: u8 = 1;
/// LZMA2 chunk control: copy bytes without reset.
pub const LZMA2_CONTROL_COPY: u8 = 2;
/// LZMA2 chunk control: LZMA-coded data.
pub const LZMA2_CONTROL_LZMA: u8 = 0x80;
/// LZMA2 chunk control: LZMA data with state reset.
pub const LZMA2_CONTROL_RESET_STATE: u8 = 0xA0;
/// LZMA2 chunk control: set properties.
pub const LZMA2_CONTROL_SET_PROPS: u8 = 0xC0;
/// LZMA2 chunk control: reset dictionary.
pub const LZMA2_CONTROL_RESET_DICT: u8 = 0xE0;
/// Maximum uncompressed bytes in one LZMA2 chunk.
pub const LZMA2_UNPACK_CHUNK_MAX: usize = 1 << 21;
/// Maximum compressed bytes in one LZMA2 chunk.
pub const LZMA2_PACK_CHUNK_MAX: usize = 1 << 16;
/// Maximum bytes in an LZMA2 uncompressed copy chunk.
pub const LZMA2_COPY_CHUNK_MAX: usize = 1 << 16;

/// Returns the encoder settings for a level after xz's presets, clamping it to 0 through 9 and leaving out the end marker.
pub fn level_options(level: Level) -> Options {
    let mut index: usize = level as usize;
    if index > 9 {
        index = 9;
    }
    let mut options = Options::default();
    options.lc = DEFAULT_PROPERTIES.lc;
    options.lp = DEFAULT_PROPERTIES.lp;
    options.pb = DEFAULT_PROPERTIES.pb;
    options.dict_size = 1u32 << LEVEL_DICT_POW2[index];
    options.fast = index <= 3;
    options.nice_len = LEVEL_NICE_LEN[index];
    options.depth = LEVEL_DEPTH[index];
    if index <= 3 {
        options.match_finder = Match_Finder_Kind::HC4;
    } else {
        options.match_finder = Match_Finder_Kind::BT4;
    }
    return options;
}

/// Decodes an LZMA stream's five properties bytes.
pub fn decode_properties(data: &[u8]) -> Result<Properties, Error> {
    if data.len() < PROPERTIES_SIZE {
        return Err(general_error(General_Error::Stream_Too_Short));
    }
    let mut d = data[0];
    if d >= 9 * 5 * 5 {
        return Err(crate::xz_codec::lzma::errors::lzma_error(
            LZMA_Error::Invalid_Properties,
        ));
    }
    let mut props = Properties::default();
    props.lc = d % 9;
    d /= 9;
    props.pb = d / 5;
    props.lp = d % 5;
    props.dict_size = (data[1] as u32)
        | ((data[2] as u32) << 8)
        | ((data[3] as u32) << 16)
        | ((data[4] as u32) << 24);
    return Ok(props);
}

/// Encodes properties as an LZMA stream's five properties bytes.
pub fn encode_properties(props: Properties) -> [u8; PROPERTIES_SIZE] {
    let mut data = [0u8; PROPERTIES_SIZE];
    data[0] = (props.pb * 5 + props.lp) * 9 + props.lc;
    data[1] = props.dict_size as u8;
    data[2] = (props.dict_size >> 8) as u8;
    data[3] = (props.dict_size >> 16) as u8;
    data[4] = (props.dict_size >> 24) as u8;
    return data;
}

/// Decodes an LZMA2 dictionary byte.
pub fn lzma2_dict_size(prop: u8) -> Result<u32, Error> {
    if prop > LZMA2_DICT_PROP_MAX {
        return Err(crate::xz_codec::lzma::errors::lzma_error(
            LZMA_Error::Invalid_Properties,
        ));
    }
    if prop == LZMA2_DICT_PROP_MAX {
        return Ok(u32::MAX);
    }
    let size = (2 | (prop as u32 & 1)) << (prop / 2 + 11);
    return Ok(size);
}

/// Returns the smallest LZMA2 dictionary byte whose size holds `dict_size`.
pub fn lzma2_dict_prop(dict_size: u32) -> u8 {
    let mut prop: u8 = 0;
    while prop < LZMA2_DICT_PROP_MAX {
        let size_result = lzma2_dict_size(prop);
        let size = match size_result {
            Ok(size) => size,
            Err(_) => 0,
        };
        if size >= dict_size {
            return prop;
        }
        prop += 1;
    }
    return LZMA2_DICT_PROP_MAX;
}

/// Returns the probability table size for the given literal context bits.
pub fn num_probs(lc: u8, lp: u8) -> usize {
    return NUM_BASE_PROBS + (LITERAL_CODER_SIZE << (lc as usize + lp as usize));
}

/// Returns whether the literal, position and property bits are in range.
pub fn valid_properties(props: Properties) -> bool {
    return props.lc <= LC_MAX && props.lp <= LP_MAX && props.pb <= PB_MAX;
}

/// Validates negative option limits before a codec call.
pub fn check_options(options: &crate::xz_codec::lzma::io::Compress_Options) -> Result<(), Error> {
    if options.max_output_size < 0
        || options.max_memory < 0
        || options.chunk_size < 0
        || options.progress_interval < 0
    {
        return Err(general_error(General_Error::Incompatible_Options));
    }
    return Ok(());
}

/// Returns whether an I/O error indicates exhausted input.
pub fn input_ended(err: Io_Error) -> bool {
    return err == Io_Error::EOF
        || err == Io_Error::Unexpected_EOF
        || err == Io_Error::Short_Buffer;
}

/// Maps an input I/O error to a general stream error or I/O error.
pub fn input_error(err: Io_Error) -> Error {
    if input_ended(err) {
        return general_error(General_Error::Stream_Too_Short);
    }
    return io_error(err);
}

/// Returns the next LZMA state after coding a literal.
pub fn literal_next_state(state: usize) -> usize {
    return LITERAL_NEXT_STATES[state] as usize;
}

/// Returns the next LZMA state after coding a match.
pub fn match_next_state(state: usize) -> usize {
    return MATCH_NEXT_STATES[state] as usize;
}

/// Returns the next LZMA state after coding a rep match.
pub fn rep_next_state(state: usize) -> usize {
    return REP_NEXT_STATES[state] as usize;
}

/// Returns the next LZMA state after coding a short rep match.
pub fn short_rep_next_state(state: usize) -> usize {
    return SHORT_REP_NEXT_STATES[state] as usize;
}

/// Returns the hash width in bytes for a match finder.
pub fn mf_hash_bytes(kind: Match_Finder_Kind) -> Result<u32, Error> {
    match kind {
        Match_Finder_Kind::HC4 => return Ok(4),
        Match_Finder_Kind::HC5 => return Ok(5),
        Match_Finder_Kind::BT2 => return Ok(2),
        Match_Finder_Kind::BT3 => return Ok(3),
        Match_Finder_Kind::BT4 => return Ok(4),
        Match_Finder_Kind::BT5 => return Ok(5),
        Match_Finder_Kind::Invalid => {
            return Err(crate::xz_codec::lzma::errors::lzma_error(
                LZMA_Error::Invalid_Properties,
            ))
        }
    }
}

const fn make_crc32_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i: usize = 0;
    while i < 256 {
        let mut r = i as u32;
        let mut bit = 0;
        while bit < 8 {
            if (r & 1) != 0 {
                r = (r >> 1) ^ 0xEDB8_8320;
            } else {
                r >>= 1;
            }
            bit += 1;
        }
        table[i] = r;
        i += 1;
    }
    return table;
}

const CRC32_TABLE: [u32; 256] = make_crc32_table();

/// Computes the standard CRC32 (reflected, polynomial 0xEDB88320).
pub fn crc32(data: &[u8], seed: u32) -> u32 {
    let mut crc = !seed;
    let mut i: usize = 0;
    while i < data.len() {
        let index = ((crc ^ data[i] as u32) & 0xFF) as usize;
        crc = (crc >> 8) ^ CRC32_TABLE[index];
        i += 1;
    }
    return !crc;
}
