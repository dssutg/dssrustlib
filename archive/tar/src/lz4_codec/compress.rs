//! LZ4 block and frame compression.
//! The encoder follows the LZ4 block and frame specifications (<https://github.com/lz4/lz4/blob/dev/doc/lz4_Block_format.md> and `lz4_Frame_format.md`).

use crate::lz4_codec::common::*;
use crate::lz4_codec::xxhash::{xxh32, XXH32_State};

/// The LZ4 compression levels.
/// 1 and 2 are fast hash-table parsers, 3 to 9 lazy hash-chain parsers, and 10 to 12 optimal parsers.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Fast single-table parser.
    Level_1 = 1,
    /// Double-long/short hash-table parser.
    Level_2 = 2,
    /// Lazy hash-chain parser, chain depth 4.
    Level_3 = 3,
    /// Lazy hash-chain parser, chain depth 8.
    Level_4 = 4,
    /// Lazy hash-chain parser, chain depth 16.
    Level_5 = 5,
    /// Lazy hash-chain parser, chain depth 32.
    Level_6 = 6,
    /// Lazy hash-chain parser, chain depth 64.
    Level_7 = 7,
    /// Lazy hash-chain parser, chain depth 128.
    Level_8 = 8,
    /// Lazy hash-chain parser, chain depth 256.
    Level_9 = 9,
    /// Optimal parser, chain depth 96.
    Level_10 = 10,
    /// Optimal parser, chain depth 256.
    Level_11 = 11,
    /// Optimal parser, chain depth 1024.
    Level_12 = 12,
}

impl Level {
    /// Alias for [Level::Level_1].
    pub const Fastest: Level = Level::Level_1;
    /// Alias for [Level::Level_1].
    pub const Default: Level = Level::Level_1;
    /// Alias for [Level::Level_12].
    pub const Best: Level = Level::Level_12;
}

/// Converts a numeric level, clamping outside 1..=12 to the nearest end.
pub fn level_from_i32(value: i32) -> Level {
    if value <= 1 {
        return Level::Level_1;
    }
    if value >= 12 {
        return Level::Level_12;
    }
    return match value {
        1 => Level::Level_1,
        2 => Level::Level_2,
        3 => Level::Level_3,
        4 => Level::Level_4,
        5 => Level::Level_5,
        6 => Level::Level_6,
        7 => Level::Level_7,
        8 => Level::Level_8,
        9 => Level::Level_9,
        10 => Level::Level_10,
        11 => Level::Level_11,
        12 => Level::Level_12,
        _ => Level::Level_1,
    };
}

/// The largest block a frame holds; the zero value is 4 MiB.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Block_Max_Size {
    /// 4 MiB blocks.
    #[default]
    Max_4MiB = 0,
    /// 1 MiB blocks.
    Max_1MiB = 1,
    /// 256 KiB blocks.
    Max_256KiB = 2,
    /// 64 KiB blocks.
    Max_64KiB = 3,
}

/// A frame's optional features, at their bit positions in the frame descriptor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Frame_Flag {
    /// An xxHash-32 of the content after the last block.
    Content_Checksum = 2,
    /// The content size in the header.
    Content_Size = 3,
    /// An xxHash-32 after each block.
    Block_Checksum = 4,
    /// Blocks don't refer back to earlier blocks.
    Independent_Blocks = 5,
}

/// A set of [Frame_Flag] bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Frame_Flags {
    /// The raw descriptor flag bits.
    pub bits: u8,
}

impl Frame_Flags {
    /// No flags set.
    pub const EMPTY: Frame_Flags = Frame_Flags { bits: 0 };

    /// Tests whether `flag` is set.
    pub fn has(self, flag: Frame_Flag) -> bool {
        return (self.bits & (1u8 << flag as u8)) != 0;
    }

    /// Returns a copy with `flag` set.
    pub fn with(self, flag: Frame_Flag) -> Frame_Flags {
        return Frame_Flags {
            bits: self.bits | (1u8 << flag as u8),
        };
    }

    /// Returns a copy with `flag` cleared.
    pub fn without(self, flag: Frame_Flag) -> Frame_Flags {
        return Frame_Flags {
            bits: self.bits & !(1u8 << flag as u8),
        };
    }

    /// Returns the union of two flag sets.
    pub fn union(self, other: Frame_Flags) -> Frame_Flags {
        return Frame_Flags {
            bits: self.bits | other.bits,
        };
    }
}

/// The flags frames get by default: content checksum and content size.
pub const DEFAULT_FRAME_FLAGS: Frame_Flags = Frame_Flags {
    bits: (1u8 << Frame_Flag::Content_Checksum as u8) | (1u8 << Frame_Flag::Content_Size as u8),
};

/// How to lay out a frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Frame_Options {
    /// Maximum block size stored in the frame header.
    pub block_max_size: Block_Max_Size,
    /// Optional checksums, content size, and block independence.
    pub flags: Frame_Flags,
    /// A dictionary id for the header; decoding then needs a dictionary.
    pub dictionary_id: Option<u32>,
}

/// The compressor's match-finder tables (400 KiB of state).
pub struct LZ4 {
    head: Vec<u32>,
    chain: Vec<u16>,
    fast: Vec<u32>,
}

/// The in-memory footprint of [LZ4], used for `options.max_memory` checks.
pub const LZ4_STATE_SIZE: usize =
    (LZ4_HASH_SIZE * 4) + (LZ4_WINDOW_SIZE * 2) + (LZ4_FAST_HASH_SIZE * 4);

impl LZ4 {
    /// Creates an empty compressor state.
    pub fn new() -> LZ4 {
        return LZ4 {
            head: vec![0; LZ4_HASH_SIZE],
            chain: vec![0; LZ4_WINDOW_SIZE],
            fast: vec![0; LZ4_FAST_HASH_SIZE],
        };
    }
}

impl Default for LZ4 {
    fn default() -> LZ4 {
        return LZ4::new();
    }
}

/// The magic number that starts an LZ4 frame.
pub const FRAME_MAGIC: u32 = 0x184D2204;
/// The smallest skippable-frame magic number.
pub const SKIPPABLE_MAGIC_MIN: u32 = 0x184D2A50;
/// The largest skippable-frame magic number.
pub const SKIPPABLE_MAGIC_MAX: u32 = 0x184D2A5F;
/// The magic number that starts a legacy frame.
pub const LEGACY_MAGIC: u32 = 0x184C2102;
/// The uncompressed block size of a legacy frame.
pub const LEGACY_BLOCK_SIZE: isize = 8 << 20;
/// The largest frame header (magic, descriptor, content size, checksum).
pub const FRAME_HEADER_MAX: usize = 4 + 2 + 8 + 4 + 1;
/// The largest frame descriptor without magic and checksum.
pub const FRAME_DESCRIPTOR_MAX: usize = 2 + 8 + 4;
/// The largest frame footer (end mark plus content checksum).
pub const FRAME_FOOTER_MAX: usize = 4 + 4;
/// Default output a `Frame_Reader` decodes per step above its history.
pub const CHUNK_SIZE: isize = 256 * 1024;
/// Input a `Frame_Writer` buffers beyond its history and a block by default.
pub const WRITER_CHUNK_SIZE: isize = 1024 * 1024;

pub(crate) const LZ4_MIN_MATCH: isize = 4;
const LZ4_LAST_LITERALS: isize = 5;
const LZ4_MATCH_START_LIMIT: isize = 12;
const LZ4_MAX_OFFSET: isize = 65535;
pub(crate) const LZ4_WINDOW_SIZE: usize = 1 << 16;
const LZ4_HASH_LOG: u32 = 16;
const LZ4_HASH_SIZE: usize = 1 << LZ4_HASH_LOG;
const LZ4_FAST_HASH_LOG: u32 = 12;
const LZ4_FAST_HASH_SIZE: usize = 1 << LZ4_FAST_HASH_LOG;
const LZ4_INPUT_MAX: isize = (u32::MAX >> 1) as isize;

const LZ4_DOUBLE_HASH_LOG: u32 = 15;
const LZ4_OPTIMAL_WINDOW: isize = 4096;
const LZ4_SKIP_TRIGGER: u32 = 6;

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum LZ4_Strategy {
    Fast,
    Double,
    Greedy,
    Lazy,
    Optimal,
}

struct LZ4_Level_Parameters {
    chain_depth: i32,
    nice_length: i32,
    strategy: LZ4_Strategy,
}

static LZ4_LEVELS: [LZ4_Level_Parameters; 12] = [
    LZ4_Level_Parameters {
        chain_depth: 0,
        nice_length: 0,
        strategy: LZ4_Strategy::Fast,
    },
    LZ4_Level_Parameters {
        chain_depth: 0,
        nice_length: 0,
        strategy: LZ4_Strategy::Double,
    },
    LZ4_Level_Parameters {
        chain_depth: 4,
        nice_length: 16,
        strategy: LZ4_Strategy::Lazy,
    },
    LZ4_Level_Parameters {
        chain_depth: 8,
        nice_length: 64,
        strategy: LZ4_Strategy::Lazy,
    },
    LZ4_Level_Parameters {
        chain_depth: 16,
        nice_length: 128,
        strategy: LZ4_Strategy::Lazy,
    },
    LZ4_Level_Parameters {
        chain_depth: 32,
        nice_length: 256,
        strategy: LZ4_Strategy::Lazy,
    },
    LZ4_Level_Parameters {
        chain_depth: 64,
        nice_length: 512,
        strategy: LZ4_Strategy::Lazy,
    },
    LZ4_Level_Parameters {
        chain_depth: 128,
        nice_length: 1024,
        strategy: LZ4_Strategy::Lazy,
    },
    LZ4_Level_Parameters {
        chain_depth: 256,
        nice_length: 4096,
        strategy: LZ4_Strategy::Lazy,
    },
    LZ4_Level_Parameters {
        chain_depth: 96,
        nice_length: 128,
        strategy: LZ4_Strategy::Optimal,
    },
    LZ4_Level_Parameters {
        chain_depth: 256,
        nice_length: 512,
        strategy: LZ4_Strategy::Optimal,
    },
    LZ4_Level_Parameters {
        chain_depth: 1024,
        nice_length: 1024,
        strategy: LZ4_Strategy::Optimal,
    },
];

fn block_max_bytes(size: Block_Max_Size) -> isize {
    return match size {
        Block_Max_Size::Max_4MiB => 4 << 20,
        Block_Max_Size::Max_1MiB => 1 << 20,
        Block_Max_Size::Max_256KiB => 256 << 10,
        Block_Max_Size::Max_64KiB => 64 << 10,
    };
}

fn block_max_code(size: Block_Max_Size) -> u8 {
    return match size {
        Block_Max_Size::Max_4MiB => 7,
        Block_Max_Size::Max_1MiB => 6,
        Block_Max_Size::Max_256KiB => 5,
        Block_Max_Size::Max_64KiB => 4,
    };
}

fn level_parameters(level: Level) -> &'static LZ4_Level_Parameters {
    let idx = level as usize - 1;
    return &LZ4_LEVELS[idx];
}

fn load_u32(data: &[u8], pos: usize) -> u32 {
    return u32::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]);
}

fn load_u64(data: &[u8], pos: usize) -> u64 {
    return u64::from_le_bytes([
        data[pos],
        data[pos + 1],
        data[pos + 2],
        data[pos + 3],
        data[pos + 4],
        data[pos + 5],
        data[pos + 6],
        data[pos + 7],
    ]);
}

fn store_u16(data: &mut [u8], pos: usize, value: u16) {
    let bytes = value.to_le_bytes();
    data[pos] = bytes[0];
    data[pos + 1] = bytes[1];
    return;
}

fn store_u32(data: &mut [u8], pos: usize, value: u32) {
    let bytes = value.to_le_bytes();
    data[pos] = bytes[0];
    data[pos + 1] = bytes[1];
    data[pos + 2] = bytes[2];
    data[pos + 3] = bytes[3];
    return;
}

fn store_u64(data: &mut [u8], pos: usize, value: u64) {
    let bytes = value.to_le_bytes();
    let mut i: usize = 0;
    while i < 8 {
        data[pos + i] = bytes[i];
        i += 1;
    }
    return;
}

/// Returns the most bytes a block can take for an input size, or -1 if the size is out of range.
pub fn compress_block_bound(length: isize) -> isize {
    if length < 0 || length > LZ4_INPUT_MAX {
        return -1;
    }
    return length + length / 255 + 16;
}

/// Returns the most bytes a frame can take for an input size, or -1 if the size is out of range.
pub fn compress_frame_bound(length: isize, frame_options: &Frame_Options) -> isize {
    if length < 0 || length > LZ4_INPUT_MAX {
        return -1;
    }
    let block_max = block_max_bytes(frame_options.block_max_size);
    let blocks = (length + block_max - 1) / block_max;
    return FRAME_HEADER_MAX as isize
        + FRAME_FOOTER_MAX as isize
        + 4
        + blocks * 8
        + length
        + block_max / 255
        + 16;
}

fn check_options(options: &Options<'_>) -> Result<(), Error> {
    if options.max_output_size < 0 || options.max_memory < 0 || options.progress_interval < 0 {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    return Ok(());
}

fn lz4_output_size(size: usize, options: &Options<'_>) -> usize {
    if options.max_output_size > 0 {
        let max = options.max_output_size as usize;
        if max < size {
            return max;
        }
    }
    return size;
}

struct LZ4_Check<'p> {
    progress: Option<&'p mut dyn Progress_Proc>,
    interval: isize,
    mark: isize,
    total_in: i64,
    total_out: i64,
    limit: usize,
    err: Option<Error>,
}

fn lz4_progress_init<'p>(
    progress: Option<&'p mut dyn Progress_Proc>,
    interval: isize,
    origin: isize,
    total_in: i64,
    total_out: i64,
) -> LZ4_Check<'p> {
    let has_progress = match &progress {
        Some(_) => true,
        None => false,
    };
    let mut mark = isize::MAX;
    if has_progress {
        if interval < isize::MAX - origin {
            mark = origin + interval;
        }
    }
    return LZ4_Check {
        progress,
        interval,
        mark,
        total_in,
        total_out,
        limit: isize::MAX as usize,
        err: None,
    };
}

fn lz4_progress_report(
    check: &mut LZ4_Check<'_>,
    position: isize,
    bytes_in: i64,
    bytes_out: i64,
) -> bool {
    let report = report_progress(
        &mut check.progress,
        bytes_in,
        bytes_out,
        check.total_in,
        check.total_out,
    );
    match report {
        Ok(()) => {
            check.err = None;
        }
        Err(err) => {
            check.err = Some(err);
        }
    }
    if check.interval < isize::MAX - position {
        check.mark = position + check.interval;
    } else {
        check.mark = isize::MAX;
    }
    match &check.err {
        Some(_) => {
            return true;
        }
        None => {
            return false;
        }
    }
}

fn sequence_overflows(
    check: &mut LZ4_Check<'_>,
    op: usize,
    literals: usize,
    length: usize,
) -> bool {
    let needed =
        op + literals + (literals + 240) / 255 + (length - LZ4_MIN_MATCH as usize + 240) / 255 + 9;
    if needed <= check.limit {
        return false;
    }
    check.err = Some(Error::General(General_Error::Output_Too_Short));
    return true;
}

fn last_overflows(check: &mut LZ4_Check<'_>, op: usize, literals: usize) -> bool {
    let needed = op + 1 + literals + (literals + 240) / 255;
    if needed <= check.limit {
        return false;
    }
    check.err = Some(Error::General(General_Error::Output_Too_Short));
    return true;
}

fn lz4_reset(s: &mut LZ4, level: Level) {
    if level_parameters(level).strategy == LZ4_Strategy::Fast {
        let mut i: usize = 0;
        while i < s.fast.len() {
            s.fast[i] = 0;
            i += 1;
        }
    } else {
        let mut i: usize = 0;
        while i < s.head.len() {
            s.head[i] = 0;
            i += 1;
        }
    }
    return;
}

fn lz4_hash_fast(sequence: u64) -> usize {
    let h = sequence.wrapping_shl(24).wrapping_mul(889523592379u64) >> (64 - LZ4_FAST_HASH_LOG);
    return h as usize;
}

fn lz4_hash(sequence: u32) -> usize {
    let h = sequence.wrapping_mul(2654435761u32) >> (32 - LZ4_HASH_LOG);
    return h as usize;
}

fn lz4_count(src: &[u8], current: isize, candidate: isize, limit: isize) -> isize {
    let mut p = current;
    let mut q = candidate;
    while p + 8 <= limit {
        let x = load_u64(src, p as usize) ^ load_u64(src, q as usize);
        if x != 0 {
            return p - current + (x.trailing_zeros() >> 3) as isize;
        }
        p += 8;
        q += 8;
    }
    while p < limit && src[p as usize] == src[q as usize] {
        p += 1;
        q += 1;
    }
    return p - current;
}

fn lz4_emit_sequence(
    output: &mut [u8],
    data: &[u8],
    op_in: usize,
    anchor: isize,
    literals: usize,
    offset: usize,
    length: isize,
) -> usize {
    let mut op = op_in;
    let token = op;
    op += 1;
    let match_len = (length - LZ4_MIN_MATCH) as usize;
    let lit_nibble = if literals < 15 { literals } else { 15 };
    let match_nibble = if match_len < 15 { match_len } else { 15 };
    output[token] = ((lit_nibble << 4) | match_nibble) as u8;
    if literals >= 15 {
        let mut n = literals - 15;
        while n >= 255 {
            output[op] = 255;
            op += 1;
            n -= 255;
        }
        output[op] = n as u8;
        op += 1;
    }
    let anchor_usize = anchor as usize;
    output[op..op + literals].copy_from_slice(&data[anchor_usize..anchor_usize + literals]);
    op += literals;
    store_u16(output, op, offset as u16);
    op += 2;
    if match_len >= 15 {
        let mut n = match_len - 15;
        while n >= 255 {
            output[op] = 255;
            op += 1;
            n -= 255;
        }
        output[op] = n as u8;
        op += 1;
    }
    return op;
}

fn lz4_emit_last(output: &mut [u8], data: &[u8], op_in: usize, anchor: isize, end: isize) -> usize {
    let mut op = op_in;
    let literals = (end - anchor) as usize;
    let lit_nibble = if literals < 15 { literals } else { 15 };
    output[op] = (lit_nibble << 4) as u8;
    op += 1;
    if literals >= 15 {
        let mut n = literals - 15;
        while n >= 255 {
            output[op] = 255;
            op += 1;
            n -= 255;
        }
        output[op] = n as u8;
        op += 1;
    }
    let anchor_usize = anchor as usize;
    output[op..op + literals].copy_from_slice(&data[anchor_usize..anchor_usize + literals]);
    return op + literals;
}

fn lz4_index(s: &mut LZ4, data: &[u8], from: isize, to: isize, level: Level) {
    let len = data.len() as isize;
    let last = if to < len - 4 { to } else { len - 4 };
    match level_parameters(level).strategy {
        LZ4_Strategy::Fast => {
            let stop_a = to.min(len - 8);
            let mut p = from;
            while p < stop_a {
                let h = lz4_hash_fast(load_u64(data, p as usize));
                s.fast[h] = p as u32;
                p += 1;
            }
        }
        LZ4_Strategy::Double => {
            let stop_a = to.min(len - 8);
            let mut p = from;
            while p < stop_a {
                lz4_double_insert(s, data, p);
                p += 1;
            }
        }
        LZ4_Strategy::Greedy => {
            let mut next = from;
            lz4_insert(s, data, &mut next, last);
        }
        LZ4_Strategy::Lazy => {
            let mut next = from;
            lz4_insert(s, data, &mut next, last);
        }
        LZ4_Strategy::Optimal => {
            let mut next = from;
            lz4_insert(s, data, &mut next, last);
        }
    }
    return;
}

fn lz4_compress_range(
    s: &mut LZ4,
    output: &mut [u8],
    data: &[u8],
    start: isize,
    end: isize,
    low: isize,
    level: Level,
    checked: bool,
    check: &mut LZ4_Check<'_>,
) -> usize {
    let params = level_parameters(level);
    return match params.strategy {
        LZ4_Strategy::Fast => lz4_compress_fast(s, output, data, start, end, low, checked, check),
        LZ4_Strategy::Double => {
            lz4_compress_double(s, output, data, start, end, low, checked, check)
        }
        LZ4_Strategy::Greedy => lz4_compress_chain(
            s,
            output,
            data,
            start,
            end,
            low,
            params.chain_depth,
            params.nice_length,
            false,
            checked,
            check,
        ),
        LZ4_Strategy::Lazy => lz4_compress_chain(
            s,
            output,
            data,
            start,
            end,
            low,
            params.chain_depth,
            params.nice_length,
            true,
            checked,
            check,
        ),
        LZ4_Strategy::Optimal => lz4_compress_optimal(
            s,
            output,
            data,
            start,
            end,
            low,
            params.chain_depth,
            params.nice_length,
            checked,
            check,
        ),
    };
}

fn lz4_compress_fast(
    s: &mut LZ4,
    output: &mut [u8],
    data: &[u8],
    start: isize,
    end: isize,
    low: isize,
    checked: bool,
    check: &mut LZ4_Check<'_>,
) -> usize {
    let mut op: usize = 0;
    let mut anchor = start;

    if end - start <= LZ4_MATCH_START_LIMIT {
        if checked {
            if last_overflows(check, op, (end - anchor) as usize) {
                return op;
            }
        }
        return lz4_emit_last(output, data, op, anchor, end);
    }
    let match_limit = end - LZ4_MATCH_START_LIMIT;
    let length_limit = end - LZ4_LAST_LITERALS;
    let mut ip = start;
    let mut search: usize = 1 << LZ4_SKIP_TRIGGER;

    'outer: while ip <= match_limit {
        if checked {
            if ip >= check.mark && lz4_progress_report(check, ip, (ip - start) as i64, op as i64) {
                return op;
            }
        }
        let mut candidate: isize;
        loop {
            let sequence = load_u64(data, ip as usize);
            let h = lz4_hash_fast(sequence);
            candidate = s.fast[h] as isize;
            s.fast[h] = ip as u32;
            if candidate >= low
                && candidate < ip
                && (ip - candidate - 1) < LZ4_MAX_OFFSET
                && load_u32(data, candidate as usize) == sequence as u32
            {
                break;
            }
            ip += (search >> LZ4_SKIP_TRIGGER) as isize;
            search += 1;
            if ip > match_limit {
                break 'outer;
            }
            if checked {
                if ip >= check.mark
                    && lz4_progress_report(check, ip, (ip - start) as i64, op as i64)
                {
                    return op;
                }
            }
        }

        while ip > anchor
            && candidate > low
            && data[(ip - 1) as usize] == data[(candidate - 1) as usize]
        {
            ip -= 1;
            candidate -= 1;
        }

        let length = LZ4_MIN_MATCH
            + lz4_count(
                data,
                ip + LZ4_MIN_MATCH,
                candidate + LZ4_MIN_MATCH,
                length_limit,
            );
        if checked {
            if sequence_overflows(check, op, (ip - anchor) as usize, length as usize) {
                return op;
            }
        }
        op = lz4_emit_sequence(
            output,
            data,
            op,
            anchor,
            (ip - anchor) as usize,
            (ip - candidate) as usize,
            length,
        );
        ip += length;
        anchor = ip;
        if ip > match_limit {
            break;
        }
        let h2 = lz4_hash_fast(load_u64(data, (ip - 2) as usize));
        s.fast[h2] = (ip - 2) as u32;
    }
    if checked {
        if last_overflows(check, op, (end - anchor) as usize) {
            return op;
        }
    }
    return lz4_emit_last(output, data, op, anchor, end);
}

fn lz4_double_insert(s: &mut LZ4, src: &[u8], p: isize) {
    let sequence = load_u64(src, p as usize);
    let h8 = (sequence.wrapping_mul(0x9E3779B185EBCA87u64) >> (64 - LZ4_DOUBLE_HASH_LOG)) as usize;
    let h4 = (1usize << LZ4_DOUBLE_HASH_LOG)
        + ((sequence as u32).wrapping_mul(2654435761u32) >> (32 - LZ4_DOUBLE_HASH_LOG)) as usize;
    s.head[h8] = p as u32;
    s.head[h4] = p as u32;
    return;
}

fn lz4_compress_double(
    s: &mut LZ4,
    output: &mut [u8],
    data: &[u8],
    start: isize,
    end: isize,
    low: isize,
    checked: bool,
    check: &mut LZ4_Check<'_>,
) -> usize {
    let mut op: usize = 0;
    let mut anchor = start;

    if end - start <= LZ4_MATCH_START_LIMIT {
        if checked {
            if last_overflows(check, op, (end - anchor) as usize) {
                return op;
            }
        }
        return lz4_emit_last(output, data, op, anchor, end);
    }
    let match_limit = end - LZ4_MATCH_START_LIMIT;
    let length_limit = end - LZ4_LAST_LITERALS;
    let mut ip = start;
    let mut search: usize = 1 << LZ4_SKIP_TRIGGER;

    while ip <= match_limit {
        if checked {
            if ip >= check.mark && lz4_progress_report(check, ip, (ip - start) as i64, op as i64) {
                return op;
            }
        }
        let sequence = load_u64(data, ip as usize);
        let h8 =
            (sequence.wrapping_mul(0x9E3779B185EBCA87u64) >> (64 - LZ4_DOUBLE_HASH_LOG)) as usize;
        let h4 = (sequence as u32).wrapping_mul(2654435761u32) >> (32 - LZ4_DOUBLE_HASH_LOG);
        let long_table_base = 0usize;
        let short_table_base = 1usize << LZ4_DOUBLE_HASH_LOG;
        let long_candidate = s.head[long_table_base + h8] as isize;
        let short_candidate = s.head[short_table_base + h4 as usize] as isize;
        s.head[long_table_base + h8] = ip as u32;
        s.head[short_table_base + h4 as usize] = ip as u32;

        let mut length: isize = 0;
        let mut candidate: isize = 0;
        if long_candidate >= low
            && long_candidate < ip
            && (ip - long_candidate - 1) < LZ4_MAX_OFFSET
            && load_u32(data, long_candidate as usize) == sequence as u32
        {
            length = LZ4_MIN_MATCH
                + lz4_count(
                    data,
                    ip + LZ4_MIN_MATCH,
                    long_candidate + LZ4_MIN_MATCH,
                    length_limit,
                );
            candidate = long_candidate;
        }
        if length < 8
            && short_candidate != long_candidate
            && short_candidate >= low
            && short_candidate < ip
            && (ip - short_candidate - 1) < LZ4_MAX_OFFSET
            && load_u32(data, short_candidate as usize) == sequence as u32
        {
            let short_length = LZ4_MIN_MATCH
                + lz4_count(
                    data,
                    ip + LZ4_MIN_MATCH,
                    short_candidate + LZ4_MIN_MATCH,
                    length_limit,
                );
            if short_length > length {
                length = short_length;
                candidate = short_candidate;
            }
        }
        if length == 0 {
            ip += (search >> LZ4_SKIP_TRIGGER) as isize;
            search += 1;
            continue;
        }
        search = 1 << LZ4_SKIP_TRIGGER;

        while ip > anchor
            && candidate > low
            && data[(ip - 1) as usize] == data[(candidate - 1) as usize]
        {
            ip -= 1;
            candidate -= 1;
            length += 1;
        }

        let match_start = ip;
        if checked {
            if sequence_overflows(check, op, (ip - anchor) as usize, length as usize) {
                return op;
            }
        }
        op = lz4_emit_sequence(
            output,
            data,
            op,
            anchor,
            (ip - anchor) as usize,
            (ip - candidate) as usize,
            length,
        );
        ip += length;
        anchor = ip;
        if ip > match_limit {
            break;
        }
        lz4_double_insert(s, data, match_start + 1);
        lz4_double_insert(s, data, ip - 2);
        lz4_double_insert(s, data, ip - 1);
    }
    if checked {
        if last_overflows(check, op, (end - anchor) as usize) {
            return op;
        }
    }
    return lz4_emit_last(output, data, op, anchor, end);
}

fn lz4_insert(s: &mut LZ4, src: &[u8], next: &mut isize, target: isize) {
    let mut p = *next;
    while p < target {
        let h = lz4_hash(load_u32(src, p as usize));
        let delta = p - s.head[h] as isize;
        s.chain[p as usize & (LZ4_WINDOW_SIZE - 1)] = if delta > 0 && delta <= LZ4_MAX_OFFSET {
            delta as u16
        } else {
            0
        };
        s.head[h] = p as u32;
        p += 1;
    }
    if target > *next {
        *next = target;
    }
    return;
}

fn lz4_find(
    s: &LZ4,
    src: &[u8],
    ip: isize,
    low: isize,
    length_limit: isize,
    depth_in: i32,
    nice: i32,
) -> (isize, isize) {
    let sequence = load_u32(src, ip as usize);
    let mut candidate = s.head[lz4_hash(sequence)] as isize;
    if candidate >= ip {
        return (0, 0);
    }
    let mut best_length = LZ4_MIN_MATCH - 1;
    let mut best_offset: isize = 0;
    let max_length = length_limit - ip;
    let floor = if low > ip - LZ4_MAX_OFFSET {
        low
    } else {
        ip - LZ4_MAX_OFFSET
    };
    let mut target = src[(ip + best_length) as usize];
    let mut depth = depth_in;
    while depth > 0 && candidate >= floor {
        if src[(candidate + best_length) as usize] == target
            && load_u32(src, candidate as usize) == sequence
        {
            let length = LZ4_MIN_MATCH
                + lz4_count(
                    src,
                    ip + LZ4_MIN_MATCH,
                    candidate + LZ4_MIN_MATCH,
                    length_limit,
                );
            if length > best_length {
                best_length = length;
                best_offset = ip - candidate;
                if length >= nice as isize || length >= max_length {
                    break;
                }
                target = src[(ip + best_length) as usize];
            }
        }
        let delta = s.chain[candidate as usize & (LZ4_WINDOW_SIZE - 1)] as isize;
        if delta == 0 {
            break;
        }
        candidate -= delta;
        depth -= 1;
    }
    if best_length < LZ4_MIN_MATCH {
        return (0, 0);
    }
    return (best_length, best_offset);
}

fn lz4_compress_chain(
    s: &mut LZ4,
    output: &mut [u8],
    data: &[u8],
    start: isize,
    end: isize,
    low: isize,
    depth: i32,
    nice: i32,
    lazy: bool,
    checked: bool,
    check: &mut LZ4_Check<'_>,
) -> usize {
    let mut op: usize = 0;
    let mut anchor = start;
    let mut next = start;
    let insert_limit = data.len() as isize - 4;

    if end - start <= LZ4_MATCH_START_LIMIT {
        lz4_insert(s, data, &mut next, end.min(insert_limit));
        if checked {
            if last_overflows(check, op, (end - anchor) as usize) {
                return op;
            }
        }
        return lz4_emit_last(output, data, op, anchor, end);
    }
    let match_limit = end - LZ4_MATCH_START_LIMIT;
    let length_limit = end - LZ4_LAST_LITERALS;
    let mut ip = start;

    while ip <= match_limit {
        if checked {
            if ip >= check.mark && lz4_progress_report(check, ip, (ip - start) as i64, op as i64) {
                return op;
            }
        }
        lz4_insert(s, data, &mut next, ip);
        let found = lz4_find(s, data, ip, low, length_limit, depth, nice);
        let mut length = found.0;
        let mut offset = found.1;
        if length == 0 {
            ip += 1;
            continue;
        }
        if lazy {
            while ip + 1 <= match_limit && length < nice as isize {
                lz4_insert(s, data, &mut next, ip + 1);
                let next_found = lz4_find(s, data, ip + 1, low, length_limit, depth, nice);
                if next_found.0 <= length {
                    break;
                }
                ip += 1;
                length = next_found.0;
                offset = next_found.1;
            }
        }
        if checked {
            if sequence_overflows(check, op, (ip - anchor) as usize, length as usize) {
                return op;
            }
        }
        op = lz4_emit_sequence(
            output,
            data,
            op,
            anchor,
            (ip - anchor) as usize,
            offset as usize,
            length,
        );
        ip += length;
        anchor = ip;
    }
    lz4_insert(s, data, &mut next, end.min(insert_limit));
    if checked {
        if last_overflows(check, op, (end - anchor) as usize) {
            return op;
        }
    }
    return lz4_emit_last(output, data, op, anchor, end);
}

#[derive(Clone, Copy, Default)]
struct LZ4_Optimal_Node {
    cost: i32,
    tokens: i32,
    literals: i32,
    previous: i32,
    length: i32,
    offset: i32,
}

#[derive(Clone, Copy, Default)]
struct Match {
    length: isize,
    offset: isize,
}

fn lz4_length_extra(n: isize) -> isize {
    if n < 15 {
        return 0;
    }
    return 1 + (n - 15) / 255;
}

fn lz4_compress_optimal(
    s: &mut LZ4,
    output: &mut [u8],
    data: &[u8],
    start: isize,
    end: isize,
    low: isize,
    depth: i32,
    nice: i32,
    checked: bool,
    check: &mut LZ4_Check<'_>,
) -> usize {
    let mut op: usize = 0;
    let mut anchor = start;
    let mut next = start;
    let insert_limit = data.len() as isize - 4;

    if end - start <= LZ4_MATCH_START_LIMIT {
        lz4_insert(s, data, &mut next, end.min(insert_limit));
        if checked {
            if last_overflows(check, op, (end - anchor) as usize) {
                return op;
            }
        }
        return lz4_emit_last(output, data, op, anchor, end);
    }
    let match_limit = end - LZ4_MATCH_START_LIMIT;
    let length_limit = end - LZ4_LAST_LITERALS;

    // Safe Rust Vec allocation does not return an allocator error, so the fallback branch is unreachable here.
    let node_count = LZ4_OPTIMAL_WINDOW as usize + 1;
    let mut nodes: Vec<LZ4_Optimal_Node> = vec![LZ4_Optimal_Node::default(); node_count];
    let mut chain_buffer: Vec<i32> = vec![0; node_count];

    let mut matches: [Match; 64] = [Match::default(); 64];
    let mut pending_start: isize = 0;
    let mut pending_offset: isize = 0;
    let mut pending_length: isize = 0;
    let mut p = start;

    while p <= match_limit {
        if checked {
            if check.err.is_some()
                || (p >= check.mark && lz4_progress_report(check, p, (p - start) as i64, op as i64))
            {
                return op;
            }
        }
        let window = LZ4_OPTIMAL_WINDOW.min(match_limit + 1 - p);
        let mut k: isize = 0;
        while k <= window {
            nodes[k as usize].cost = i32::MAX;
            k += 1;
        }
        let base_anchor = if anchor > pending_start + pending_length {
            anchor
        } else {
            pending_start + pending_length
        };
        nodes[0] = LZ4_Optimal_Node {
            cost: 0,
            tokens: 0,
            literals: (p - base_anchor) as i32,
            previous: -1,
            length: 0,
            offset: 0,
        };

        let mut finish = window;
        let mut forced_length: isize = 0;
        let mut forced_offset: isize = 0;
        let mut skip_until: isize = 0;

        k = 0;
        while k < window {
            let node = nodes[k as usize];
            if node.cost == i32::MAX {
                k += 1;
                continue;
            }
            let i = p + k;

            let literals = node.literals as isize + 1;
            let literal_cost = node.cost
                + 1
                + (lz4_length_extra(literals) - lz4_length_extra(literals - 1)) as i32;
            if literal_cost < nodes[(k + 1) as usize].cost
                || (literal_cost == nodes[(k + 1) as usize].cost
                    && node.tokens < nodes[(k + 1) as usize].tokens)
            {
                nodes[(k + 1) as usize] = LZ4_Optimal_Node {
                    cost: literal_cost,
                    tokens: node.tokens,
                    literals: literals as i32,
                    previous: k as i32,
                    length: 0,
                    offset: 0,
                };
            }

            if nodes[(k + 1) as usize].cost <= node.cost
                && k + LZ4_MIN_MATCH <= window
                && nodes[(k + LZ4_MIN_MATCH) as usize].cost <= node.cost + 3
            {
                k += 1;
                continue;
            }
            if k < skip_until {
                k += 1;
                continue;
            }
            lz4_insert(s, data, &mut next, i);
            let count = lz4_gather(s, data, i, low, length_limit, depth, nice, &mut matches);
            if count == 0 {
                k += 1;
                continue;
            }
            let longest = matches[(count - 1) as usize];
            if longest.length >= nice as isize {
                finish = k;
                forced_length = longest.length;
                forced_offset = longest.offset;
                break;
            }
            if longest.length >= 64 {
                skip_until = k + longest.length - 32;
            }
            let base = node.cost + 1 + 2;
            let mut length: isize = LZ4_MIN_MATCH;
            let limit = window - k;
            let mut m: isize = 0;
            while m < count {
                let top = matches[m as usize].length.min(limit);
                while length <= top {
                    let cost = base + lz4_length_extra(length - LZ4_MIN_MATCH) as i32;
                    let target = k + length;
                    if cost < nodes[target as usize].cost
                        || (cost == nodes[target as usize].cost
                            && node.tokens + 1 < nodes[target as usize].tokens)
                    {
                        nodes[target as usize] = LZ4_Optimal_Node {
                            cost,
                            tokens: node.tokens + 1,
                            literals: 0,
                            previous: k as i32,
                            length: length as i32,
                            offset: matches[m as usize].offset as i32,
                        };
                    }
                    length += 1;
                }
                m += 1;
            }
            k += 1;
        }

        let mut path_end = finish;
        while path_end > 0 && nodes[path_end as usize].cost == i32::MAX {
            path_end -= 1;
        }

        let mut steps: usize = 0;
        let mut kk = path_end;
        while kk > 0 {
            steps += 1;
            kk = nodes[kk as usize].previous as isize;
        }
        let mut idx = steps;
        kk = path_end;
        while kk > 0 {
            idx -= 1;
            chain_buffer[idx] = kk as i32;
            kk = nodes[kk as usize].previous as isize;
        }
        let mut ci: usize = 0;
        while ci < steps {
            let node = nodes[chain_buffer[ci] as usize];
            if node.length != 0 {
                let match_start = p + node.previous as isize;
                op = lz4_emit_pending(
                    output,
                    data,
                    op,
                    &mut anchor,
                    &mut pending_start,
                    &mut pending_offset,
                    &mut pending_length,
                    match_start,
                    node.offset as isize,
                    node.length as isize,
                    checked,
                    check,
                );
            }
            ci += 1;
        }
        p += path_end;

        if forced_length > 0 {
            op = lz4_emit_pending(
                output,
                data,
                op,
                &mut anchor,
                &mut pending_start,
                &mut pending_offset,
                &mut pending_length,
                p,
                forced_offset,
                forced_length,
                checked,
                check,
            );
            p += forced_length;
        }
        if path_end == 0 && forced_length == 0 {
            p += 1;
        }
    }
    if pending_length > 0 {
        if checked {
            if sequence_overflows(
                check,
                op,
                (pending_start - anchor) as usize,
                pending_length as usize,
            ) {
                return op;
            }
        }
        op = lz4_emit_sequence(
            output,
            data,
            op,
            anchor,
            (pending_start - anchor) as usize,
            pending_offset as usize,
            pending_length,
        );
        anchor = pending_start + pending_length;
    }
    lz4_insert(s, data, &mut next, end.min(insert_limit));
    if checked {
        if last_overflows(check, op, (end - anchor) as usize) {
            return op;
        }
    }
    return lz4_emit_last(output, data, op, anchor, end);
}

fn lz4_emit_pending(
    output: &mut [u8],
    data: &[u8],
    op_in: usize,
    anchor: &mut isize,
    pending_start: &mut isize,
    pending_offset: &mut isize,
    pending_length: &mut isize,
    start: isize,
    offset: isize,
    length: isize,
    checked: bool,
    check: &mut LZ4_Check<'_>,
) -> usize {
    let mut op = op_in;
    if *pending_length > 0
        && start == *pending_start + *pending_length
        && lz4_count(data, start, start - *pending_offset, start + length) == length
    {
        *pending_length += length;
        return op;
    }
    if *pending_length > 0 {
        if checked {
            if sequence_overflows(
                check,
                op,
                (*pending_start - *anchor) as usize,
                *pending_length as usize,
            ) {
                return op;
            }
        }
        op = lz4_emit_sequence(
            output,
            data,
            op,
            *anchor,
            (*pending_start - *anchor) as usize,
            *pending_offset as usize,
            *pending_length,
        );
        *anchor = *pending_start + *pending_length;
    }
    *pending_start = start;
    *pending_offset = offset;
    *pending_length = length;
    return op;
}

fn lz4_gather(
    s: &LZ4,
    src: &[u8],
    ip: isize,
    low: isize,
    length_limit: isize,
    depth_in: i32,
    nice: i32,
    matches: &mut [Match; 64],
) -> isize {
    let sequence = load_u32(src, ip as usize);
    let mut candidate = s.head[lz4_hash(sequence)] as isize;
    if candidate >= ip {
        return 0;
    }
    let mut best_length = LZ4_MIN_MATCH - 1;
    let max_length = length_limit - ip;
    let floor = if low > ip - LZ4_MAX_OFFSET {
        low
    } else {
        ip - LZ4_MAX_OFFSET
    };
    let mut target = src[(ip + best_length) as usize];
    let mut depth = depth_in;
    let mut count: isize = 0;
    while depth > 0 && candidate >= floor {
        if src[(candidate + best_length) as usize] == target
            && load_u32(src, candidate as usize) == sequence
        {
            let length = LZ4_MIN_MATCH
                + lz4_count(
                    src,
                    ip + LZ4_MIN_MATCH,
                    candidate + LZ4_MIN_MATCH,
                    length_limit,
                );
            if length > best_length {
                best_length = length;
                if count as usize == matches.len() {
                    count -= 1;
                }
                matches[count as usize] = Match {
                    length,
                    offset: ip - candidate,
                };
                count += 1;
                if length >= nice as isize || length >= max_length {
                    break;
                }
                target = src[(ip + best_length) as usize];
            }
        }
        let delta = s.chain[candidate as usize & (LZ4_WINDOW_SIZE - 1)] as isize;
        if delta == 0 {
            break;
        }
        candidate -= delta;
        depth -= 1;
    }
    return count;
}

fn lz4_prefix_dictionary(dictionary: &[u8], input: &[u8]) -> Result<(Vec<u8>, isize), Error> {
    let start = if dictionary.len() > LZ4_MAX_OFFSET as usize {
        dictionary.len() - LZ4_MAX_OFFSET as usize
    } else {
        0
    };
    let tail = &dictionary[start..];
    if tail.len() as isize + input.len() as isize > LZ4_INPUT_MAX {
        return Err(Error::LZ4(LZ4_Error::Input_Too_Large));
    }
    let mut data: Vec<u8> = vec![0; tail.len() + input.len()];
    data[..tail.len()].copy_from_slice(tail);
    data[tail.len()..].copy_from_slice(input);
    let history = tail.len() as isize;
    return Ok((data, history));
}

fn lz4_write_frame_header(output: &mut [u8], options: &Frame_Options, content_size: u64) -> usize {
    store_u32(output, 0, FRAME_MAGIC);
    let mut flg = options.flags.bits | (1u8 << 6);
    let has_dictionary_id = match options.dictionary_id {
        Some(_) => true,
        None => false,
    };
    if has_dictionary_id {
        flg |= 1u8 << 0;
    }
    output[4] = flg;
    output[5] = block_max_code(options.block_max_size) << 4;
    let mut op: usize = 6;
    if options.flags.has(Frame_Flag::Content_Size) {
        store_u64(output, op, content_size);
        op += 8;
    }
    if has_dictionary_id {
        match options.dictionary_id {
            Some(id) => {
                store_u32(output, op, id);
            }
            None => {}
        }
        op += 4;
    }
    output[op] = (xxh32(&output[4..op]) >> 8) as u8;
    return op + 1;
}

fn lz4_encode_block(
    s: &mut LZ4,
    output: &mut [u8],
    data: &[u8],
    start: isize,
    end: isize,
    level: Level,
    flags: Frame_Flags,
    dictionary: &[u8],
) -> Result<usize, Error> {
    let size = (end - start) as usize;
    let checksum_room = if flags.has(Frame_Flag::Block_Checksum) {
        4
    } else {
        0
    };
    if output.len() < 4 + checksum_room {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    let room = output.len() - 4 - checksum_room;
    if room < 1 {
        return Err(Error::General(General_Error::Output_Too_Short));
    }

    let mut block_storage: Vec<u8> = Vec::new();
    let mut from = start;
    let mut to = end;
    let mut low = if start - LZ4_MAX_OFFSET > 0 {
        start - LZ4_MAX_OFFSET
    } else {
        0
    };
    let mut uses_storage = false;
    if !dictionary.is_empty() && flags.has(Frame_Flag::Independent_Blocks) {
        let input = &data[start as usize..end as usize];
        let packed = match lz4_prefix_dictionary(dictionary, input) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        block_storage = packed.0;
        let block_history = packed.1;
        lz4_reset(s, level);
        lz4_index(s, &block_storage, 0, block_history, level);
        from = block_history;
        to = block_storage.len() as isize;
        low = 0;
        uses_storage = true;
    } else if flags.has(Frame_Flag::Independent_Blocks) {
        low = start;
    }
    let block: &[u8] = if uses_storage { &block_storage } else { data };

    let mut compressed: usize;
    if room >= compress_block_bound(size as isize) as usize {
        let mut dummy_check = LZ4_Check {
            progress: None,
            interval: 0,
            mark: isize::MAX,
            total_in: -1,
            total_out: -1,
            limit: isize::MAX as usize,
            err: None,
        };
        compressed = lz4_compress_range(
            s,
            &mut output[4..],
            block,
            from,
            to,
            low,
            level,
            false,
            &mut dummy_check,
        );
    } else {
        let limit = if room < size - 1 { room } else { size - 1 };
        let mut check = LZ4_Check {
            progress: None,
            interval: 0,
            mark: isize::MAX,
            total_in: -1,
            total_out: -1,
            limit,
            err: None,
        };
        compressed = lz4_compress_range(
            s,
            &mut output[4..],
            block,
            from,
            to,
            low,
            level,
            true,
            &mut check,
        );
        if check.err.is_some() {
            compressed = size;
        }
    }

    if compressed >= size {
        if size > room {
            return Err(Error::General(General_Error::Output_Too_Short));
        }
        output[4..4 + size].copy_from_slice(&data[start as usize..end as usize]);
        store_u32(output, 0, (size as u32) | 0x8000_0000);
        compressed = size;
    } else {
        store_u32(output, 0, compressed as u32);
    }
    if flags.has(Frame_Flag::Block_Checksum) {
        let checksum = xxh32(&output[4..4 + compressed]);
        store_u32(output, 4 + compressed, checksum);
        compressed += 4;
    }
    return Ok(4 + compressed);
}

/// Compresses a byte slice to a raw LZ4 block into a caller-supplied slice.
/// An `output` of at least `compress_block_bound(input.len())` bytes always fits.
pub fn compress_block_to_slice(
    s: Option<&mut LZ4>,
    output: &mut [u8],
    input: &[u8],
    level: Level,
    options: Options<'_>,
    dictionary: &[u8],
) -> Result<usize, Error> {
    if let Err(err) = check_options(&options) {
        return Err(err);
    }
    let bound = compress_block_bound(input.len() as isize);
    let state = match s {
        Some(state) => state,
        None => {
            return Err(Error::General(General_Error::Incompatible_Options));
        }
    };
    if bound < 0 {
        return Err(Error::LZ4(LZ4_Error::Input_Too_Large));
    }
    let limit = lz4_output_size(output.len(), &options);
    lz4_reset(state, level);

    let mut prefix_storage: Option<Vec<u8>> = None;
    let mut history: isize = 0;
    if dictionary.len() > 0 {
        let packed = match lz4_prefix_dictionary(dictionary, input) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        history = packed.1;
        lz4_index(state, &packed.0, 0, history, level);
        prefix_storage = Some(packed.0);
    }
    let data: &[u8] = match &prefix_storage {
        Some(storage) => &storage[..],
        None => input,
    };

    let interval = progress_interval(&options);
    let has_progress = match &options.progress {
        Some(_) => true,
        None => false,
    };
    if !has_progress && limit >= bound as usize {
        let mut dummy_check = LZ4_Check {
            progress: None,
            interval: 0,
            mark: isize::MAX,
            total_in: -1,
            total_out: -1,
            limit: isize::MAX as usize,
            err: None,
        };
        let written = lz4_compress_range(
            state,
            output,
            data,
            history,
            data.len() as isize,
            0,
            level,
            false,
            &mut dummy_check,
        );
        return Ok(written);
    }

    let progress = options.progress;
    let mut check = lz4_progress_init(progress, interval, history, input.len() as i64, -1);
    check.limit = limit;
    let written = lz4_compress_range(
        state,
        output,
        data,
        history,
        data.len() as isize,
        0,
        level,
        true,
        &mut check,
    );
    if let Some(err) = check.err {
        return Err(err);
    }
    match report_progress(
        &mut check.progress,
        input.len() as i64,
        written as i64,
        input.len() as i64,
        -1,
    ) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let _ = interval;
    return Ok(written);
}

/// Compresses a byte slice to a raw LZ4 block into a dynamic byte vector.
/// The destination is replaced with the compressed bytes; on error it is emptied. A compressor state is allocated internally unless the caller has no need to reuse one.
pub fn compress_block_to_dynamic(
    output: &mut Vec<u8>,
    input: &[u8],
    level: Level,
    options: Options<'_>,
    dictionary: &[u8],
) -> Result<(), Error> {
    return lz4_to_dynamic(
        output,
        input,
        compress_block_bound(input.len() as isize),
        level,
        Frame_Options::default(),
        options,
        dictionary,
        false,
    );
}

/// Compresses a byte slice to an LZ4 frame into a caller-supplied slice.
pub fn compress_frame_to_slice(
    s: Option<&mut LZ4>,
    output: &mut [u8],
    input: &[u8],
    level: Level,
    frame_options: Frame_Options,
    options: Options<'_>,
    dictionary: &[u8],
) -> Result<usize, Error> {
    if let Err(err) = check_options(&options) {
        return Err(err);
    }
    let bound = compress_frame_bound(input.len() as isize, &frame_options);
    let state = match s {
        Some(state) => state,
        None => {
            return Err(Error::General(General_Error::Incompatible_Options));
        }
    };
    if bound < 0 {
        return Err(Error::LZ4(LZ4_Error::Input_Too_Large));
    }
    let limit = lz4_output_size(output.len(), &options);
    lz4_reset(state, level);

    let block_max = block_max_bytes(frame_options.block_max_size);
    let mut header: [u8; FRAME_HEADER_MAX] = [0; FRAME_HEADER_MAX];
    let mut op = lz4_write_frame_header(&mut header, &frame_options, input.len() as u64);
    if op > limit {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    output[..op].copy_from_slice(&header[..op]);

    let mut prefix_storage: Option<Vec<u8>> = None;
    let mut history: isize = 0;
    if dictionary.len() > 0 && !frame_options.flags.has(Frame_Flag::Independent_Blocks) {
        let packed = match lz4_prefix_dictionary(dictionary, input) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        history = packed.1;
        lz4_index(state, &packed.0, 0, history, level);
        prefix_storage = Some(packed.0);
    }
    let data: &[u8] = match &prefix_storage {
        Some(storage) => &storage[..],
        None => input,
    };

    let interval = progress_interval(&options);
    let progress = options.progress;
    let mut check = lz4_progress_init(progress, interval, 0, input.len() as i64, -1);
    let mut offset: isize = 0;
    while offset < input.len() as isize {
        let block_end = if offset + block_max < input.len() as isize {
            offset + block_max
        } else {
            input.len() as isize
        };
        let encoded = lz4_encode_block(
            state,
            &mut output[op..limit],
            data,
            history + offset,
            history + block_end,
            level,
            frame_options.flags,
            dictionary,
        );
        let n = match encoded {
            Ok(n) => n,
            Err(err) => return Err(err),
        };
        op += n;
        if block_end >= check.mark && block_end < input.len() as isize {
            if lz4_progress_report(&mut check, block_end, block_end as i64, op as i64) {
                match check.err {
                    Some(err) => return Err(err),
                    None => {
                        return Err(Error::General(General_Error::Canceled));
                    }
                }
            }
        }
        offset += block_max;
    }

    let checksum_bytes = if frame_options.flags.has(Frame_Flag::Content_Checksum) {
        8
    } else {
        4
    };
    if checksum_bytes > limit - op {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    store_u32(output, op, 0);
    op += 4;
    if frame_options.flags.has(Frame_Flag::Content_Checksum) {
        store_u32(output, op, xxh32(input));
        op += 4;
    }
    match report_progress(
        &mut check.progress,
        input.len() as i64,
        op as i64,
        input.len() as i64,
        -1,
    ) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    return Ok(op);
}

/// Compresses a byte slice to an LZ4 frame into a dynamic byte vector.
pub fn compress_frame_to_dynamic(
    output: &mut Vec<u8>,
    input: &[u8],
    level: Level,
    frame_options: Frame_Options,
    options: Options<'_>,
    dictionary: &[u8],
) -> Result<(), Error> {
    return lz4_to_dynamic(
        output,
        input,
        compress_frame_bound(input.len() as isize, &frame_options),
        level,
        frame_options,
        options,
        dictionary,
        true,
    );
}

fn lz4_to_dynamic(
    output: &mut Vec<u8>,
    input: &[u8],
    bound: isize,
    level: Level,
    frame_options: Frame_Options,
    options: Options<'_>,
    dictionary: &[u8],
    frame: bool,
) -> Result<(), Error> {
    if let Err(err) = check_options(&options) {
        return Err(err);
    }
    if bound < 0 {
        return Err(Error::LZ4(LZ4_Error::Input_Too_Large));
    }
    if LZ4_STATE_SIZE as isize > memory_limit(&options) {
        return Err(Error::General(General_Error::Memory_Limit_Exceeded));
    }
    let mut state = Box::new(LZ4::new());
    let mut limit = output_limit(&options);
    if limit < 0 {
        limit = 0;
    }
    if bound < limit {
        limit = bound;
    }
    let mut work: Vec<u8> = vec![0; limit as usize];
    let result;
    if frame {
        result = compress_frame_to_slice(
            Some(&mut state),
            &mut work,
            input,
            level,
            frame_options,
            options,
            dictionary,
        );
    } else {
        result = compress_block_to_slice(
            Some(&mut state),
            &mut work,
            input,
            level,
            options,
            dictionary,
        );
    }
    match result {
        Ok(written) => {
            work.truncate(written);
            *output = work;
            return Ok(());
        }
        Err(err) => {
            output.clear();
            return Err(err);
        }
    }
}

/// A streaming encoder of one LZ4 frame to a [Write_Stream].
/// Set up with [frame_writer_init]; `frame_writer_finish` ends the frame.
pub struct Frame_Writer<'w, 'p, 'd> {
    w: Option<&'w mut dyn Write_Stream>,
    state: Option<Box<LZ4>>,
    window: Vec<u8>,
    out: Vec<u8>,
    dictionary: Option<&'d [u8]>,
    filled: isize,
    start: isize,
    history: isize,
    out_len: usize,
    block_max: isize,
    total: i64,
    flushed: i64,
    input_size: i64,
    digest: XXH32_State,
    pub(crate) err: Option<Error>,
    progress: Option<&'p mut dyn Progress_Proc>,
    progress_interval: isize,
    level: Level,
    frame_options: Frame_Options,
    flags: Frame_Flags,
    needs_index: bool,
    finished: bool,
}

impl<'w, 'p, 'd> Default for Frame_Writer<'w, 'p, 'd> {
    fn default() -> Frame_Writer<'w, 'p, 'd> {
        return Frame_Writer {
            w: None,
            state: None,
            window: Vec::new(),
            out: Vec::new(),
            dictionary: None,
            filled: 0,
            start: 0,
            history: 0,
            out_len: 0,
            block_max: 0,
            total: 0,
            flushed: 0,
            input_size: -1,
            digest: XXH32_State::new(),
            err: None,
            progress: None,
            progress_interval: 0,
            level: Level::Level_1,
            frame_options: Frame_Options::default(),
            flags: Frame_Flags::EMPTY,
            needs_index: false,
            finished: false,
        };
    }
}

/// Sets up a `Frame_Writer` that compresses to one LZ4 frame on a writer.
/// The header goes out with the first block. Without an input size the header leaves out the content size. The writer holds compressor state, an output buffer for a block, and an input window of 128 KiB of history plus a block, plus `chunk_size` or `WRITER_CHUNK_SIZE` as `max_memory` allows.
pub fn frame_writer_init<'w, 'p, 'd>(
    fw: &mut Frame_Writer<'w, 'p, 'd>,
    w: &'w mut dyn Write_Stream,
    level: Level,
    frame_options: Frame_Options,
    input_size: i64,
    options: Options<'p>,
    dictionary: &'d [u8],
) -> Result<(), Error> {
    let result =
        frame_writer_init_inner(fw, w, level, frame_options, input_size, options, dictionary);
    match result {
        Err(err) => {
            fw.err = Some(err);
        }
        Ok(()) => {}
    }
    return result;
}

fn frame_writer_init_inner<'w, 'p, 'd>(
    fw: &mut Frame_Writer<'w, 'p, 'd>,
    w: &'w mut dyn Write_Stream,
    level: Level,
    frame_options: Frame_Options,
    input_size: i64,
    options: Options<'p>,
    dictionary: &'d [u8],
) -> Result<(), Error> {
    *fw = Frame_Writer::default();
    let max_output_size = options.max_output_size;
    let max_memory_raw = options.max_memory;
    let chunk_size = options.chunk_size;
    let progress_interval_value = options.progress_interval;
    let buffer_len = match &options.buffer {
        Some(buffer) => Some(buffer.len()),
        None => None,
    };
    fw.level = level;
    fw.frame_options = frame_options;
    fw.dictionary = Some(dictionary);
    fw.progress_interval = progress_interval_value;
    fw.block_max = block_max_bytes(frame_options.block_max_size);

    if max_output_size < 0
        || max_memory_raw < 0
        || chunk_size < 0
        || progress_interval_value < 0
        || input_size < -1
    {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    let max_memory = if max_memory_raw == 0 {
        COMPRESS_MEMORY_MAX
    } else {
        max_memory_raw
    };

    let minimum = 2 * LZ4_WINDOW_SIZE as isize + fw.block_max + 4;
    let block_bound = compress_block_bound(fw.block_max);
    if block_bound < 0 {
        return Err(Error::LZ4(LZ4_Error::Input_Too_Large));
    }
    let out_size = FRAME_HEADER_MAX + block_bound as usize + 8 + FRAME_FOOTER_MAX;
    let available = max_memory - LZ4_STATE_SIZE as isize - out_size as isize;
    let has_buffer = match buffer_len {
        Some(_) => true,
        None => false,
    };
    let buffer_size = match buffer_len {
        Some(n) => n,
        None => 0,
    };
    if has_buffer && (buffer_size as isize) < minimum {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    let required_available = if has_buffer { 0 } else { minimum };
    if available < required_available {
        return Err(Error::General(General_Error::Memory_Limit_Exceeded));
    }
    if has_buffer {
        fw.window = vec![0; buffer_size];
    } else {
        let mut size = minimum;
        let extra = if chunk_size > 0 {
            chunk_size
        } else {
            WRITER_CHUNK_SIZE
        };
        size += extra;
        if size > available {
            size = available;
        }
        fw.window = vec![0; size as usize];
    }
    fw.progress = options.progress;

    fw.state = Some(Box::new(LZ4::new()));
    fw.out = vec![0; out_size];
    lz4_writer_start(fw, w, input_size);
    return Ok(());
}

fn lz4_writer_start<'w>(
    fw: &mut Frame_Writer<'w, '_, '_>,
    w: &'w mut dyn Write_Stream,
    input_size: i64,
) {
    fw.w = Some(w);
    fw.input_size = input_size;
    fw.filled = 0;
    fw.start = 0;
    fw.history = 0;
    fw.total = 0;
    fw.flushed = 0;
    fw.needs_index = false;
    fw.finished = false;
    let mut header_options = fw.frame_options;
    if input_size < 0 {
        header_options.flags = header_options.flags.without(Frame_Flag::Content_Size);
    }
    fw.flags = header_options.flags;
    let content_size = if input_size > 0 { input_size as u64 } else { 0 };
    fw.out_len = lz4_write_frame_header(&mut fw.out, &header_options, content_size);
    if let Some(state) = &mut fw.state {
        lz4_reset(state, fw.level);
    }
    let dictionary = match fw.dictionary {
        Some(dict) => dict,
        None => &[],
    };
    if dictionary.len() > 0 && !fw.flags.has(Frame_Flag::Independent_Blocks) {
        let start = if dictionary.len() > LZ4_MAX_OFFSET as usize {
            dictionary.len() - LZ4_MAX_OFFSET as usize
        } else {
            0
        };
        let tail = &dictionary[start..];
        let n = tail.len();
        fw.window[..n].copy_from_slice(tail);
        fw.filled = n as isize;
        fw.start = n as isize;
        fw.history = n as isize;
        fw.needs_index = true;
    }
    if fw.flags.has(Frame_Flag::Content_Checksum) {
        fw.digest.reset();
    }
    return;
}

/// Starts a new frame on a `Frame_Writer`, keeping its buffers, level, frame options and dictionary, and clears an earlier error.
pub fn frame_writer_reset<'w, 'p, 'd>(
    fw: &mut Frame_Writer<'w, 'p, 'd>,
    w: &'w mut dyn Write_Stream,
    input_size: i64,
) -> Result<(), Error> {
    fw.err = None;
    let has_state = match &fw.state {
        Some(_) => true,
        None => false,
    };
    if !has_state || fw.out.is_empty() || fw.window.is_empty() || input_size < -1 {
        let err = Error::General(General_Error::Incompatible_Options);
        fw.err = Some(err);
        return Err(err);
    }
    lz4_writer_start(fw, w, input_size);
    return Ok(());
}

/// Starts a new frame on a `Frame_Writer` using its current sink, keeping its buffers, level, frame options and dictionary, and clears an earlier error.
/// Use [frame_writer_reset] when switching to a different sink.
pub fn frame_writer_reset_same<'w, 'p, 'd>(
    fw: &mut Frame_Writer<'w, 'p, 'd>,
    input_size: i64,
) -> Result<(), Error> {
    fw.err = None;
    let has_state = match &fw.state {
        Some(_) => true,
        None => false,
    };
    let has_writer = match fw.w {
        Some(_) => true,
        None => false,
    };
    if !has_state || !has_writer || fw.out.is_empty() || fw.window.is_empty() || input_size < -1 {
        let err = Error::General(General_Error::Incompatible_Options);
        fw.err = Some(err);
        return Err(err);
    }
    let w = match fw.w.take() {
        Some(w) => w,
        None => {
            let err = Error::General(General_Error::Incompatible_Options);
            fw.err = Some(err);
            return Err(err);
        }
    };
    lz4_writer_start(fw, w, input_size);
    return Ok(());
}

/// Compresses data into a `Frame_Writer`, writing blocks out as they fill.
pub fn frame_writer_write(fw: &mut Frame_Writer<'_, '_, '_>, p: &[u8]) -> Result<usize, Error> {
    if let Some(err) = fw.err {
        return Err(err);
    }
    if fw.finished {
        return Err(Error::IO(IO_Error::Closed));
    }
    if fw.input_size >= 0 && p.len() as i64 > fw.input_size - fw.total {
        fw.err = Some(Error::General(General_Error::Size_Mismatch));
        return Err(Error::General(General_Error::Size_Mismatch));
    }
    let mut n: usize = 0;
    while n < p.len() {
        if fw.filled == fw.window.len() as isize {
            lz4_writer_slide(fw);
        }
        let room = fw.window.len() as isize - fw.filled;
        let take = if ((p.len() - n) as isize) < room {
            p.len() - n
        } else {
            room as usize
        };
        let start = fw.filled as usize;
        fw.window[start..start + take].copy_from_slice(&p[n..n + take]);
        if fw.flags.has(Frame_Flag::Content_Checksum) {
            fw.digest.update(&p[n..n + take]);
        }
        fw.filled += take as isize;
        fw.total += take as i64;
        n += take;
        while fw.filled - fw.start >= fw.block_max + 4 {
            match lz4_writer_block(fw, fw.block_max) {
                Ok(()) => {}
                Err(err) => {
                    fw.err = Some(err);
                    return Err(err);
                }
            }
            let flushed = fw.flushed;
            let total = fw.total;
            let input_size = fw.input_size;
            match report_progress(&mut fw.progress, total, flushed, input_size, -1) {
                Ok(()) => {}
                Err(err) => {
                    fw.err = Some(err);
                    return Err(err);
                }
            }
        }
    }
    return Ok(n);
}

/// Compresses what a `Frame_Writer` still holds and ends the frame.
pub fn frame_writer_finish(fw: &mut Frame_Writer<'_, '_, '_>) -> Result<(), Error> {
    if let Some(err) = fw.err {
        return Err(err);
    }
    if fw.finished {
        return Ok(());
    }
    if fw.input_size >= 0 && fw.total != fw.input_size {
        fw.err = Some(Error::General(General_Error::Size_Mismatch));
        return Err(Error::General(General_Error::Size_Mismatch));
    }
    while fw.start < fw.filled {
        let remaining = fw.filled - fw.start;
        let size = if remaining < fw.block_max {
            remaining
        } else {
            fw.block_max
        };
        match lz4_writer_block(fw, size) {
            Ok(()) => {}
            Err(err) => {
                fw.err = Some(err);
                return Err(err);
            }
        }
    }
    if 4 + if fw.flags.has(Frame_Flag::Content_Checksum) {
        4
    } else {
        0
    } > fw.out.len() - fw.out_len
    {
        let err = Error::General(General_Error::Output_Too_Short);
        fw.err = Some(err);
        return Err(err);
    }
    store_u32(&mut fw.out, fw.out_len, 0);
    fw.out_len += 4;
    if fw.flags.has(Frame_Flag::Content_Checksum) {
        let digest = fw.digest.digest();
        store_u32(&mut fw.out, fw.out_len, digest);
        fw.out_len += 4;
    }
    match lz4_writer_flush(fw) {
        Ok(()) => {}
        Err(err) => {
            fw.err = Some(err);
            return Err(err);
        }
    }
    fw.finished = true;
    let flushed = fw.flushed;
    let total = fw.total;
    let input_size = fw.input_size;
    match report_progress(&mut fw.progress, total, flushed, input_size, -1) {
        Ok(()) => {}
        Err(err) => {
            fw.err = Some(err);
            return Err(err);
        }
    }
    return Ok(());
}

/// Frees a `Frame_Writer`'s state and buffers without finishing it.
pub fn frame_writer_destroy<'w, 'p, 'd>(fw: &mut Frame_Writer<'w, 'p, 'd>) {
    fw.state = None;
    fw.window = Vec::new();
    fw.out = Vec::new();
    fw.w = None;
    fw.progress = None;
    fw.finished = false;
    return;
}

fn lz4_writer_block(fw: &mut Frame_Writer<'_, '_, '_>, size: isize) -> Result<(), Error> {
    if fw.needs_index {
        let history = fw.history;
        let level = fw.level;
        if let Some(state) = &mut fw.state {
            lz4_index(state, &fw.window[..fw.filled as usize], 0, history, level);
        }
        fw.needs_index = false;
    }
    let dictionary = match fw.dictionary {
        Some(dict) => dict,
        None => &[],
    };
    let start = fw.start;
    let end = fw.start + size;
    let level = fw.level;
    let flags = fw.flags;
    let out_len = fw.out_len;
    let encoded;
    match &mut fw.state {
        Some(state) => {
            let out_slice = &mut fw.out[out_len..];
            let window_slice = &fw.window[..fw.filled as usize];
            match lz4_encode_block(
                state,
                out_slice,
                window_slice,
                start,
                end,
                level,
                flags,
                dictionary,
            ) {
                Ok(n) => {
                    encoded = n;
                }
                Err(err) => return Err(err),
            }
        }
        None => {
            return Err(Error::General(General_Error::Incompatible_Options));
        }
    }
    fw.out_len += encoded;
    fw.start += size;
    return lz4_writer_flush(fw);
}

fn lz4_writer_flush(fw: &mut Frame_Writer<'_, '_, '_>) -> Result<(), Error> {
    if fw.out_len > 0 {
        let w = match &mut fw.w {
            Some(w) => w,
            None => {
                return Err(Error::General(General_Error::Incompatible_Options));
            }
        };
        match write_full(&mut **w, &fw.out[..fw.out_len]) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        fw.flushed += fw.out_len as i64;
        fw.out_len = 0;
    }
    return Ok(());
}

fn lz4_writer_slide(fw: &mut Frame_Writer<'_, '_, '_>) {
    let shift = (fw.start - LZ4_WINDOW_SIZE as isize) & !(LZ4_WINDOW_SIZE as isize - 1);
    if shift > 0 {
        let shift_usize = shift as usize;
        let filled_usize = fw.filled as usize;
        fw.window.copy_within(shift_usize..filled_usize, 0);
        fw.filled -= shift;
        fw.start -= shift;
        if let Some(state) = &mut fw.state {
            let fast = level_parameters(fw.level).strategy == LZ4_Strategy::Fast;
            if fast {
                let mut i: usize = 0;
                while i < state.fast.len() {
                    let pos = state.fast[i] as isize;
                    if pos >= shift {
                        state.fast[i] = (pos - shift) as u32;
                    } else {
                        state.fast[i] = 0;
                    }
                    i += 1;
                }
            } else {
                let mut i: usize = 0;
                while i < state.head.len() {
                    let pos = state.head[i] as isize;
                    if pos >= shift {
                        state.head[i] = (pos - shift) as u32;
                    } else {
                        state.head[i] = 0;
                    }
                    i += 1;
                }
            }
        }
    }
    return;
}
