//! Optimal (dynamic-programming) Deflate compressor.

use std::vec::Vec;

use crate::deflate_codec::checksum::{adler32, crc32};
use crate::deflate_codec::common::*;
use crate::deflate_codec::compress::*;
use crate::deflate_codec::deflate::{
    compress_gzip_bound, compress_raw_bound, compress_zlib_bound, deflate_align,
    deflate_block_costs, deflate_count_sequence, deflate_emit_fixed, deflate_first_difference,
    deflate_fixed_cost, deflate_frequency_range, deflate_gzip_header, deflate_huffman,
    deflate_load_u32, deflate_load_u64, deflate_precode, deflate_precode_count, deflate_put_bits,
    deflate_put_sequences, deflate_store, gzip_header_bytes, Out_Cursor,
};

const OPTIMAL_MASTER_BLOCK_SIZE: usize = 2 * 1024 * 1024;
const OPTIMAL_HASH3_BITS: u32 = 15;
const OPTIMAL_HASH3_SIZE: usize = 1 << OPTIMAL_HASH3_BITS;
const OPTIMAL_HASH4_BITS: u32 = 16;
const OPTIMAL_HASH4_SIZE: usize = 1 << OPTIMAL_HASH4_BITS;
const OPTIMAL_MAX_CHAIN3: usize = 64;
const OPTIMAL_MAX_CHAIN4: usize = 2048;
const OPTIMAL_COST_SHIFT: u32 = 8;
const OPTIMAL_COST_ONE: u32 = 1 << OPTIMAL_COST_SHIFT;
const OPTIMAL_SPLIT_MIN_BYTES: usize = 1024;
const OPTIMAL_SPLIT_BUCKETS: usize = 512;
const OPTIMAL_MAX_SPLITS_CAP: usize = 64;

/// compress_raw_optimal compresses a byte slice to raw Deflate using the optimal (DP) block encoder.
pub fn compress_raw_optimal<'a>(
    output: &mut Vec<u8>,
    input: &[u8],
    optimal_options: Optimal_Options,
    options: Options<'a>,
) -> Result<(), Error> {
    return optimal_compress_framed(output, input, Format::Raw, optimal_options, options);
}

/// compress_zlib_optimal compresses a byte slice to a zlib stream using the optimal (DP) block encoder.
pub fn compress_zlib_optimal<'a>(
    output: &mut Vec<u8>,
    input: &[u8],
    optimal_options: Optimal_Options,
    options: Options<'a>,
) -> Result<(), Error> {
    return optimal_compress_framed(output, input, Format::Zlib, optimal_options, options);
}

/// compress_gzip_optimal compresses a byte slice to a single-member gzip file using the optimal (DP) block encoder.
pub fn compress_gzip_optimal<'a>(
    output: &mut Vec<u8>,
    input: &[u8],
    optimal_options: Optimal_Options,
    options: Options<'a>,
) -> Result<(), Error> {
    return optimal_compress_framed(output, input, Format::Gzip, optimal_options, options);
}

#[derive(Clone, Copy)]
struct Optimal_Cost_Model {
    literal: [u32; 256],
    length: [u32; DEFLATE_MATCH_MAX as usize + 1],
    distance: [u32; 30],
}

impl Default for Optimal_Cost_Model {
    fn default() -> Optimal_Cost_Model {
        return Optimal_Cost_Model {
            literal: [0; 256],
            length: [0; DEFLATE_MATCH_MAX as usize + 1],
            distance: [0; 30],
        };
    }
}

struct Optimal_Cache {
    offsets: Vec<u32>,
    matches: Vec<u32>,
}

impl Default for Optimal_Cache {
    fn default() -> Optimal_Cache {
        return Optimal_Cache {
            offsets: Vec::new(),
            matches: Vec::new(),
        };
    }
}

#[derive(Default)]
struct Optimal_Parse {
    sequences: Vec<Deflate_Sequence>,
    frequencies: Deflate_Frequency,
    cost: i64,
    block_start: usize,
    block_end: usize,
}

#[derive(Default)]
struct Optimal_DP_Scratch {
    costs: Vec<u32>,
    best_len: Vec<u16>,
    best_dist: Vec<u16>,
    reversed: Vec<Deflate_Sequence>,
}

struct Optimal_Progress<'a> {
    options: Options<'a>,
    input_len: usize,
    bytes_out: usize,
    master_start: usize,
    master_end: usize,
}

fn optimal_compress_framed<'a>(
    output: &mut Vec<u8>,
    input: &[u8],
    format: Format,
    optimal_options: Optimal_Options,
    options: Options<'a>,
) -> Result<(), Error> {
    if optimal_options.iterations < 0
        || optimal_options.max_block_splits < 0
        || options.max_output_size < 0
        || options.max_memory < 0
        || options.progress_interval < 0
    {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    let bound: isize;
    match format {
        Format::Raw => bound = compress_raw_bound(input.len() as isize),
        Format::Zlib => bound = compress_zlib_bound(input.len() as isize),
        Format::Gzip => bound = compress_gzip_bound(input.len() as isize),
        Format::Raw64 => return Err(Error::General(General_Error::Incompatible_Options)),
    }
    if bound < 0 {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    let iterations: usize = if optimal_options.iterations > 0 {
        optimal_options.iterations as usize
    } else {
        OPTIMAL_DEFAULT_ITERATIONS as usize
    };
    let mut max_splits: usize = if optimal_options.max_block_splits > 0 {
        optimal_options.max_block_splits as usize
    } else {
        OPTIMAL_DEFAULT_MAX_SPLITS as usize
    };
    if max_splits > OPTIMAL_MAX_SPLITS_CAP {
        max_splits = OPTIMAL_MAX_SPLITS_CAP;
    }
    let mut output_limit = bound;
    let opt_limit = output_limit_from_options(&options);
    if opt_limit < output_limit {
        output_limit = opt_limit;
    }
    let header_size: usize = if format == Format::Zlib {
        ZLIB_HEADER_SIZE
    } else if format == Format::Gzip {
        GZIP_HEADER_SIZE
    } else {
        0
    };
    let trailer_size: usize = if format == Format::Zlib {
        4
    } else if format == Format::Gzip {
        GZIP_TRAILER_SIZE
    } else {
        0
    };
    if output_limit < (header_size + trailer_size) as isize {
        output.clear();
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    let mut chunk_limit = input.len();
    if chunk_limit > OPTIMAL_MASTER_BLOCK_SIZE {
        chunk_limit = OPTIMAL_MASTER_BLOCK_SIZE;
    }
    let memory_limit_value = memory_limit(&options) as i64;
    let hash_bytes: i64 =
        (OPTIMAL_HASH3_SIZE + OPTIMAL_HASH4_SIZE + 2 * DEFLATE_WINDOW_SIZE as usize) as i64 * 4;
    if chunk_limit > 0 {
        let min_workspace = hash_bytes + chunk_limit as i64 * 16;
        if min_workspace > memory_limit_value {
            let adjusted = (memory_limit_value - hash_bytes) / 16;
            if adjusted < DEFLATE_WINDOW_SIZE as i64 {
                output.clear();
                return Err(Error::General(General_Error::Memory_Limit_Exceeded));
            }
            if adjusted < chunk_limit as i64 {
                chunk_limit = adjusted as usize;
            }
        }
    }
    let cap_guess = input.len() + header_size + trailer_size + 64;
    let mut cap = if cap_guess > 256 { cap_guess } else { 256 };
    if (cap as isize) > output_limit {
        cap = output_limit as usize;
    }
    let mut out_buf: Vec<u8> = Vec::with_capacity(cap);
    let mut writer = Deflate_State::default();
    match format {
        Format::Raw => {}
        Format::Zlib => {
            let header = crate::deflate_codec::deflate::deflate_zlib_header(Deflate_Level::Best);
            out_buf.push(header[0]);
            out_buf.push(header[1]);
        }
        Format::Gzip => {
            let header = deflate_gzip_header(Deflate_Level::Best);
            let bytes = gzip_header_bytes(&header);
            let mut i = 0;
            while i < bytes.len() {
                out_buf.push(bytes[i]);
                i += 1;
            }
        }
        Format::Raw64 => {}
    }
    if input.len() == 0 {
        let mut block_buf = [0u8; 16];
        let mut q = Out_Cursor::new(&mut block_buf);
        deflate_store(&mut q, &mut writer, true, input, 0, 0);
        deflate_align(&mut q, &mut writer);
        let written = q.pos;
        if out_buf.len() + written + trailer_size > output_limit as usize {
            output.clear();
            return Err(Error::General(General_Error::Output_Too_Short));
        }
        out_buf.extend_from_slice(&block_buf[..written]);
    } else {
        let mut hash3_head = vec![-1i32; OPTIMAL_HASH3_SIZE];
        let mut hash3_prev = vec![-1i32; DEFLATE_WINDOW_SIZE as usize];
        let mut hash4_head = vec![-1i32; OPTIMAL_HASH4_SIZE];
        let mut hash4_prev = vec![-1i32; DEFLATE_WINDOW_SIZE as usize];
        let mut cache = Optimal_Cache::default();
        let mut dp_scratch = Optimal_DP_Scratch::default();
        let mut block_scratch: Vec<u8> = Vec::new();
        let mut progress = Optimal_Progress {
            options: options,
            input_len: input.len(),
            bytes_out: out_buf.len(),
            master_start: 0,
            master_end: 0,
        };
        let mut pos: usize = 0;
        while pos < input.len() {
            let mut master_end = pos + chunk_limit;
            if master_end > input.len() {
                master_end = input.len();
            }
            let is_final_master = master_end == input.len();
            progress.bytes_out = out_buf.len();
            progress.master_start = pos;
            progress.master_end = master_end;

            match optimal_build_match_cache(
                &mut cache,
                input,
                pos,
                master_end,
                &mut hash3_head,
                &mut hash3_prev,
                &mut hash4_head,
                &mut hash4_prev,
                &mut progress,
            ) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }

            let mut split_bounds = [0usize; OPTIMAL_MAX_SPLITS_CAP + 2];
            let block_count = match optimal_split_master_block(
                &mut split_bounds,
                &cache,
                &mut dp_scratch,
                input,
                pos,
                master_end,
                max_splits,
            ) {
                Ok(count) => count,
                Err(err) => return Err(err),
            };
            match optimal_report_progress(&mut progress, master_end, false) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }

            let mut parses: Vec<Optimal_Parse> = Vec::new();
            let mut pi = 0;
            while pi < block_count {
                parses.push(Optimal_Parse::default());
                pi += 1;
            }
            let mut b: usize = 0;
            while b < block_count {
                let b_start = split_bounds[b];
                let b_end = split_bounds[b + 1];
                match optimal_refine_block(
                    &mut parses[b],
                    &cache,
                    &mut dp_scratch,
                    input,
                    pos,
                    b_start,
                    b_end,
                    iterations,
                    &mut progress,
                ) {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
                match optimal_report_progress(&mut progress, b_end, true) {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
                b += 1;
            }

            let merged_count = match optimal_merge_adjacent_blocks(&mut parses[..block_count]) {
                Ok(count) => count,
                Err(err) => return Err(err),
            };

            b = 0;
            while b < merged_count {
                let is_last = is_final_master && (b + 1 == merged_count);
                let block_len = parses[b].block_end - parses[b].block_start;
                let needed = (compress_raw_bound(block_len as isize) + 16) as usize;
                if block_scratch.len() < needed {
                    block_scratch.resize(needed, 0);
                }
                let mut q = Out_Cursor::new(&mut block_scratch);
                optimal_emit_block(&mut q, &mut writer, is_last, input, &parses[b]);
                if is_last {
                    deflate_align(&mut q, &mut writer);
                }
                if q.overflow {
                    output.clear();
                    return Err(Error::General(General_Error::Output_Too_Short));
                }
                let written = q.pos;
                if out_buf.len() + written + trailer_size > output_limit as usize {
                    output.clear();
                    return Err(Error::General(General_Error::Output_Too_Short));
                }
                out_buf.extend_from_slice(&block_scratch[..written]);
                b += 1;
            }
            pos = master_end;
            match report_progress(
                &mut progress.options,
                pos as i64,
                out_buf.len() as i64,
                input.len() as i64,
                -1,
            ) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
    }
    match format {
        Format::Raw => {}
        Format::Zlib => {
            let checksum = adler32(input, 1);
            out_buf.push(((checksum >> 24) & 0xff) as u8);
            out_buf.push(((checksum >> 16) & 0xff) as u8);
            out_buf.push(((checksum >> 8) & 0xff) as u8);
            out_buf.push((checksum & 0xff) as u8);
        }
        Format::Gzip => {
            let checksum = crc32(input, 0);
            let size = input.len() as u32;
            out_buf.push((checksum & 0xff) as u8);
            out_buf.push(((checksum >> 8) & 0xff) as u8);
            out_buf.push(((checksum >> 16) & 0xff) as u8);
            out_buf.push(((checksum >> 24) & 0xff) as u8);
            out_buf.push((size & 0xff) as u8);
            out_buf.push(((size >> 8) & 0xff) as u8);
            out_buf.push(((size >> 16) & 0xff) as u8);
            out_buf.push(((size >> 24) & 0xff) as u8);
        }
        Format::Raw64 => {}
    }
    if out_buf.len() > output_limit as usize {
        output.clear();
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    output.clear();
    output.extend_from_slice(&out_buf);
    return Ok(());
}

// output_limit_from_options mirrors compress.Options' max_output_size default.
fn output_limit_from_options(options: &Options) -> isize {
    return output_limit(options);
}

fn optimal_hash24(b: &[u8]) -> u32 {
    let n = (b[0] as u32) | ((b[1] as u32) << 8) | ((b[2] as u32) << 16);
    return n.wrapping_mul(0x9E37_7989) >> (32 - OPTIMAL_HASH3_BITS);
}

fn optimal_hash32(b: &[u8]) -> u32 {
    let n = deflate_load_u32(b);
    return n.wrapping_mul(0x9E37_7989) >> (32 - OPTIMAL_HASH4_BITS);
}

fn optimal_hash_run(b: u8, run_len: usize) -> u32 {
    let n = (b as u32) | ((run_len as u32) << 8) | 0x8000_0000;
    return n.wrapping_mul(0x9E37_7989) >> (32 - OPTIMAL_HASH4_BITS);
}

fn optimal_report_progress<'a>(
    progress: &mut Optimal_Progress<'a>,
    position: usize,
    refining: bool,
) -> Result<(), Error> {
    if progress.options.progress.is_none() {
        return Ok(());
    }
    let length = progress.master_end - progress.master_start;
    let mut done = position - progress.master_start;
    if refining {
        done += length;
    }
    done /= 2;
    return report_progress(
        &mut progress.options,
        (progress.master_start + done) as i64,
        progress.bytes_out as i64,
        progress.input_len as i64,
        -1,
    );
}

fn optimal_fill_i32(values: &mut [i32], value: i32) {
    let mut i = 0;
    while i < values.len() {
        values[i] = value;
        i += 1;
    }
    return;
}

#[allow(clippy::too_many_arguments)]
fn optimal_build_match_cache<'a>(
    cache: &mut Optimal_Cache,
    input: &[u8],
    master_start: usize,
    master_end: usize,
    hash3_head: &mut [i32],
    hash3_prev: &mut [i32],
    hash4_head: &mut [i32],
    hash4_prev: &mut [i32],
    progress: &mut Optimal_Progress<'a>,
) -> Result<(), Error> {
    let block_len = master_end - master_start;
    if cache.offsets.len() < block_len + 1 {
        cache.offsets.resize(block_len + 1, 0);
    }
    cache.matches.clear();
    if cache.matches.capacity() < block_len * 3 {
        cache.matches.reserve(block_len * 3 - cache.matches.len());
    }
    optimal_fill_i32(hash3_head, -1);
    optimal_fill_i32(hash3_prev, -1);
    optimal_fill_i32(hash4_head, -1);
    optimal_fill_i32(hash4_prev, -1);
    let history_start: usize = if master_start > DEFLATE_WINDOW_SIZE as usize {
        master_start - DEFLATE_WINDOW_SIZE as usize
    } else {
        0
    };
    let window_len = master_end - history_start;
    let mut same = vec![0u16; window_len];
    if window_len > 0 {
        same[window_len - 1] = 1;
        let mut idx = window_len as isize - 2;
        while idx >= 0 {
            let i = idx as usize;
            if input[history_start + i] == input[history_start + i + 1] {
                let mut v = same[i + 1] as usize + 1;
                if v > DEFLATE_MATCH_MAX as usize {
                    v = DEFLATE_MATCH_MAX as usize;
                }
                same[i] = v as u16;
            } else {
                same[i] = 1;
            }
            idx -= 1;
        }
    }
    let mut seed_end3 = master_start;
    if master_end >= 2 && master_end - 2 < seed_end3 {
        seed_end3 = master_end - 2;
    }
    let mut seed_end4 = master_start;
    if master_end >= 3 && master_end - 3 < seed_end4 {
        seed_end4 = master_end - 3;
    }
    let mut p = history_start;
    while p < seed_end3 {
        let run_len = same[p - history_start] as usize;
        if run_len >= DEFLATE_MATCH_MAX as usize && p > history_start && input[p] == input[p - 1] {
            p += 1;
            continue;
        }
        let h3 = optimal_hash24(&input[p..]) as usize;
        hash3_prev[p & DEFLATE_WINDOW_MASK as usize] = hash3_head[h3];
        hash3_head[h3] = p as i32;
        if p < seed_end4 {
            let h4 = if run_len >= DEFLATE_MATCH_MIN as usize {
                optimal_hash_run(input[p], run_len) as usize
            } else {
                optimal_hash32(&input[p..]) as usize
            };
            hash4_prev[p & DEFLATE_WINDOW_MASK as usize] = hash4_head[h4];
            hash4_head[h4] = p as i32;
        }
        p += 1;
    }
    let interval = progress_interval(&progress.options);
    let mut next_report = master_start as isize + interval;
    p = master_start;
    while p < master_end {
        if p as isize >= next_report {
            match optimal_report_progress(progress, p, false) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            next_report += interval;
        }
        let rel = p - master_start;
        cache.offsets[rel] = cache.matches.len() as u32;
        let remaining = master_end - p;
        if remaining < DEFLATE_MATCH3_MIN as usize {
            p += 1;
            continue;
        }
        let mut max_match = remaining;
        if max_match > DEFLATE_MATCH_MAX as usize {
            max_match = DEFLATE_MATCH_MAX as usize;
        }
        let mut run_len = same[p - history_start] as usize;
        if run_len > max_match {
            run_len = max_match;
        }
        let mut best_len = DEFLATE_MATCH3_MIN as usize - 1;
        if p > history_start && input[p] == input[p - 1] && run_len >= DEFLATE_MATCH3_MIN as usize {
            best_len = run_len;
            cache.matches.push((run_len as u32) | (1u32 << 16));
            if best_len == max_match {
                p += 1;
                continue;
            }
        }
        let h3 = optimal_hash24(&input[p..]) as usize;
        let mut cand3 = hash3_head[h3];
        hash3_prev[p & DEFLATE_WINDOW_MASK as usize] = cand3;
        hash3_head[h3] = p as i32;
        let mut cand4: i32 = -1;
        if remaining >= DEFLATE_MATCH_MIN as usize {
            let h4 = if run_len >= DEFLATE_MATCH_MIN as usize {
                optimal_hash_run(input[p], run_len) as usize
            } else {
                optimal_hash32(&input[p..]) as usize
            };
            cand4 = hash4_head[h4];
            hash4_prev[p & DEFLATE_WINDOW_MASK as usize] = cand4;
            hash4_head[h4] = p as i32;
        }
        let mut limit: usize = 0;
        if p > DEFLATE_WINDOW_SIZE as usize {
            limit = p - DEFLATE_WINDOW_SIZE as usize;
        }
        if limit < history_start {
            limit = history_start;
        }
        let b0 = input[p];
        let b1 = input[p + 1];
        let b2 = input[p + 2];
        if best_len < DEFLATE_MATCH3_MIN as usize {
            let mut steps = OPTIMAL_MAX_CHAIN3;
            while cand3 >= limit as i32 && steps > 0 {
                steps -= 1;
                let c_pos = cand3 as usize;
                if input[c_pos] == b0 && input[c_pos + 1] == b1 && input[c_pos + 2] == b2 {
                    let mut n = 3usize;
                    while n < max_match && input[c_pos + n] == input[p + n] {
                        n += 1;
                    }
                    best_len = n;
                    let dist = p - c_pos;
                    cache.matches.push((n as u32) | ((dist as u32) << 16));
                    break;
                }
                let next_cand = hash3_prev[c_pos & DEFLATE_WINDOW_MASK as usize];
                if next_cand >= cand3 {
                    break;
                }
                cand3 = next_cand;
            }
        }
        if remaining >= DEFLATE_MATCH_MIN as usize && best_len < max_match {
            let mut min_cand_dist: usize = 0;
            if best_len >= DEFLATE_MATCH3_MIN as usize && !cache.matches.is_empty() {
                min_cand_dist = (cache.matches[cache.matches.len() - 1] >> 16) as usize;
            }
            let scan_start = deflate_load_u32(&input[p..]);
            let mut scan_end: u64 = 0;
            if best_len >= 8 {
                scan_end = deflate_load_u64(&input[p + best_len - 7..]);
            }
            let mut steps = OPTIMAL_MAX_CHAIN4;
            while cand4 >= limit as i32 && steps > 0 {
                steps -= 1;
                let c_pos = cand4 as usize;
                if p - c_pos > min_cand_dist {
                    let mut end_ok = true;
                    if best_len >= 8 {
                        end_ok = deflate_load_u64(&input[c_pos + best_len - 7..]) == scan_end;
                    } else if best_len >= 4 {
                        end_ok = input[c_pos + best_len] == input[p + best_len];
                    }
                    if end_ok && deflate_load_u32(&input[c_pos..]) == scan_start {
                        let mut n = 4usize;
                        while n + 8 <= max_match {
                            let x = deflate_load_u64(&input[c_pos + n..])
                                ^ deflate_load_u64(&input[p + n..]);
                            if x != 0 {
                                n += deflate_first_difference(x) as usize;
                                break;
                            }
                            n += 8;
                        }
                        while n < max_match && input[c_pos + n] == input[p + n] {
                            n += 1;
                        }
                        if n > best_len {
                            best_len = n;
                            let dist = p - c_pos;
                            cache.matches.push((n as u32) | ((dist as u32) << 16));
                            if best_len == max_match {
                                break;
                            }
                            if best_len >= 8 {
                                scan_end = deflate_load_u64(&input[p + best_len - 7..]);
                            }
                        }
                    }
                }
                let next_cand = hash4_prev[c_pos & DEFLATE_WINDOW_MASK as usize];
                if next_cand >= cand4 {
                    break;
                }
                cand4 = next_cand;
            }
        }
        p += 1;
    }
    cache.offsets[block_len] = cache.matches.len() as u32;
    return Ok(());
}

fn optimal_distance_code(distance: usize) -> usize {
    let d = distance as u32;
    if d <= 4 {
        return (d - 1) as usize;
    }
    let extra = 30 - (d - 1).leading_zeros();
    return (((extra + 1) << 1) + (((d - 1) >> extra) & 1)) as usize;
}

fn optimal_init_fixed_model(model: &mut Optimal_Cost_Model) {
    let mut s = 0;
    while s < 256 {
        model.literal[s] = (DEFLATE_FIXED_LITERAL_LENGTH[s] as u32) << OPTIMAL_COST_SHIFT;
        s += 1;
    }
    let mut l = DEFLATE_MATCH3_MIN as usize;
    while l <= DEFLATE_MATCH_MAX as usize {
        let slot = DEFLATE_LENGTH_SLOT[l] as usize;
        let bits = DEFLATE_FIXED_LITERAL_LENGTH[257 + slot] as u32
            + DEFLATE_LENGTH_EXTRA_BITS[slot] as u32;
        model.length[l] = bits << OPTIMAL_COST_SHIFT;
        l += 1;
    }
    let mut d = 0;
    while d < 30 {
        let bits = 5u32 + DEFLATE_DISTANCE_EXTRA_BITS[d] as u32;
        model.distance[d] = bits << OPTIMAL_COST_SHIFT;
        d += 1;
    }
    return;
}

fn clamp_f64(value: f64, lo: f64, hi: f64) -> f64 {
    if value < lo {
        return lo;
    }
    if value > hi {
        return hi;
    }
    return value;
}

fn optimal_init_entropy_model(model: &mut Optimal_Cost_Model, frequencies: &Deflate_Frequency) {
    let mut lit_total: u64 = 1;
    let mut s = 0;
    while s < 286 {
        lit_total += frequencies.literal[s] as u64;
        s += 1;
    }
    let mut dist_total: u64 = 0;
    let mut d = 0;
    while d < 30 {
        dist_total += frequencies.distance[d] as u64;
        d += 1;
    }
    let lit_log_total = (lit_total as f64).log2();
    let mut dist_arg = dist_total;
    if dist_arg < 1 {
        dist_arg = 1;
    }
    let dist_log_total = (dist_arg as f64).log2();
    let mut lit_cap = lit_log_total;
    if lit_cap > 15.0 {
        lit_cap = 15.0;
    }
    let lit_missing = (lit_cap * OPTIMAL_COST_ONE as f64) as u32;
    let mut dist_cap = dist_log_total;
    if dist_cap > 15.0 {
        dist_cap = 15.0;
    }
    let dist_missing = (dist_cap * OPTIMAL_COST_ONE as f64) as u32;
    s = 0;
    while s < 256 {
        let f = frequencies.literal[s];
        if f > 0 {
            let bits = clamp_f64(lit_log_total - (f as f64).log2(), 1.0, 15.0);
            model.literal[s] = (bits * OPTIMAL_COST_ONE as f64) as u32;
        } else {
            model.literal[s] = lit_missing;
        }
        s += 1;
    }
    let mut l = DEFLATE_MATCH3_MIN as usize;
    while l <= DEFLATE_MATCH_MAX as usize {
        let slot = DEFLATE_LENGTH_SLOT[l] as usize;
        let f = frequencies.literal[257 + slot];
        let extra = (DEFLATE_LENGTH_EXTRA_BITS[slot] as u32) << OPTIMAL_COST_SHIFT;
        if f > 0 {
            let bits = clamp_f64(lit_log_total - (f as f64).log2(), 1.0, 15.0);
            model.length[l] = (bits * OPTIMAL_COST_ONE as f64) as u32 + extra;
        } else {
            model.length[l] = lit_missing + extra;
        }
        l += 1;
    }
    d = 0;
    while d < 30 {
        let f = frequencies.distance[d];
        let extra = (DEFLATE_DISTANCE_EXTRA_BITS[d] as u32) << OPTIMAL_COST_SHIFT;
        if f > 0 {
            let bits = clamp_f64(dist_log_total - (f as f64).log2(), 1.0, 15.0);
            model.distance[d] = (bits * OPTIMAL_COST_ONE as f64) as u32 + extra;
        } else {
            model.distance[d] = dist_missing + extra;
        }
        d += 1;
    }
    return;
}

fn optimal_init_huffman_model(model: &mut Optimal_Cost_Model, frequencies: &Deflate_Frequency) {
    let mut block_frequencies = *frequencies;
    block_frequencies.literal[DEFLATE_END_OF_BLOCK] += 1;
    let mut codes = Deflate_Codes::default();
    deflate_huffman(
        &mut codes.lengths.literal,
        &mut codes.words.literal,
        &block_frequencies.literal,
        DEFLATE_LITERAL_MAX_CODE_LENGTH,
    );
    deflate_huffman(
        &mut codes.lengths.distance,
        &mut codes.words.distance,
        &block_frequencies.distance,
        DEFLATE_DISTANCE_MAX_CODE_LENGTH,
    );
    let mut max_lit: u32 = 1;
    let mut s = 0;
    while s < 286 {
        if codes.lengths.literal[s] as u32 > max_lit {
            max_lit = codes.lengths.literal[s] as u32;
        }
        s += 1;
    }
    let mut max_dist: u32 = 1;
    let mut d = 0;
    while d < 30 {
        if codes.lengths.distance[d] as u32 > max_dist {
            max_dist = codes.lengths.distance[d] as u32;
        }
        d += 1;
    }
    let mut lit_missing_bits = max_lit + 1;
    if lit_missing_bits > 15 {
        lit_missing_bits = 15;
    }
    let lit_missing = lit_missing_bits << OPTIMAL_COST_SHIFT;
    let mut dist_missing_bits = max_dist + 1;
    if dist_missing_bits > 15 {
        dist_missing_bits = 15;
    }
    let dist_missing = dist_missing_bits << OPTIMAL_COST_SHIFT;
    s = 0;
    while s < 256 {
        let l = codes.lengths.literal[s] as u32;
        if l > 0 {
            model.literal[s] = l << OPTIMAL_COST_SHIFT;
        } else {
            model.literal[s] = lit_missing;
        }
        s += 1;
    }
    let mut len = DEFLATE_MATCH3_MIN as usize;
    while len <= DEFLATE_MATCH_MAX as usize {
        let slot = DEFLATE_LENGTH_SLOT[len] as usize;
        let cl = codes.lengths.literal[257 + slot] as u32;
        let extra = (DEFLATE_LENGTH_EXTRA_BITS[slot] as u32) << OPTIMAL_COST_SHIFT;
        if cl > 0 {
            model.length[len] = (cl << OPTIMAL_COST_SHIFT) + extra;
        } else {
            model.length[len] = lit_missing + extra;
        }
        len += 1;
    }
    d = 0;
    while d < 30 {
        let cl = codes.lengths.distance[d] as u32;
        let extra = (DEFLATE_DISTANCE_EXTRA_BITS[d] as u32) << OPTIMAL_COST_SHIFT;
        if cl > 0 {
            model.distance[d] = (cl << OPTIMAL_COST_SHIFT) + extra;
        } else {
            model.distance[d] = dist_missing + extra;
        }
        d += 1;
    }
    return;
}

fn optimal_dp_parse(
    parse: &mut Optimal_Parse,
    cache: &Optimal_Cache,
    scratch: &mut Optimal_DP_Scratch,
    input: &[u8],
    master_start: usize,
    block_start: usize,
    block_end: usize,
    model: &Optimal_Cost_Model,
) -> Result<(), Error> {
    let n = block_end - block_start;
    if scratch.costs.len() < n + 1 {
        scratch.costs.resize(n + 1, 0);
        scratch.best_len.resize(n + 1, 0);
        scratch.best_dist.resize(n + 1, 0);
    }
    let costs = &mut scratch.costs[..n + 1];
    let best_len = &mut scratch.best_len[..n + 1];
    let best_dist = &mut scratch.best_dist[..n + 1];
    let mut i = 0;
    while i <= n {
        costs[i] = u32::MAX;
        best_len[i] = 0;
        best_dist[i] = 0;
        i += 1;
    }
    costs[0] = 0;
    let cache_base = block_start - master_start;
    let matches = &cache.matches;
    i = 0;
    while i < n {
        let base_cost = costs[i];
        let lit_cost = base_cost + model.literal[input[block_start + i] as usize];
        if lit_cost < costs[i + 1] {
            costs[i + 1] = lit_cost;
            best_len[i + 1] = 1;
            best_dist[i + 1] = 0;
        }
        let mut max_len = n - i;
        if max_len > DEFLATE_MATCH_MAX as usize {
            max_len = DEFLATE_MATCH_MAX as usize;
        }
        if max_len < DEFLATE_MATCH3_MIN as usize {
            i += 1;
            continue;
        }
        let m_start = cache.offsets[cache_base + i] as usize;
        let m_end = cache.offsets[cache_base + i + 1] as usize;
        let mut prev_l = DEFLATE_MATCH3_MIN as usize - 1;
        let mut m_idx = m_start;
        while m_idx < m_end {
            let packed = matches[m_idx];
            let mut m_len = (packed & 0xFFFF) as usize;
            if m_len > max_len {
                m_len = max_len;
            }
            if m_len <= prev_l {
                m_idx += 1;
                continue;
            }
            let m_dist = (packed >> 16) as usize;
            let d_cost = base_cost + model.distance[optimal_distance_code(m_dist)];
            let mut l = prev_l + 1;
            while l <= m_len {
                let cand_cost = d_cost + model.length[l];
                if cand_cost < costs[i + l] {
                    costs[i + l] = cand_cost;
                    best_len[i + l] = l as u16;
                    best_dist[i + l] = m_dist as u16;
                }
                l += 1;
            }
            prev_l = m_len;
            if prev_l == max_len {
                break;
            }
            m_idx += 1;
        }
        i += 1;
    }
    scratch.reversed.clear();
    let mut pos = n;
    while pos > 0 {
        let l = best_len[pos] as usize;
        let d = best_dist[pos] as usize;
        if d == 0 {
            let run_end = pos;
            while pos > 0 && best_dist[pos] == 0 {
                pos -= 1;
            }
            scratch.reversed.push(Deflate_Sequence {
                distance: (block_start + pos) as i32,
                length: (run_end - pos) as i32,
            });
        } else {
            pos -= l;
            scratch.reversed.push(Deflate_Sequence {
                distance: -(d as i32),
                length: l as i32,
            });
        }
    }
    parse.sequences.clear();
    parse.frequencies = Deflate_Frequency::default();
    parse.block_start = block_start;
    parse.block_end = block_end;
    let mut idx = scratch.reversed.len();
    while idx > 0 {
        idx -= 1;
        let seq = scratch.reversed[idx];
        parse.sequences.push(seq);
        deflate_count_sequence(&mut parse.frequencies, input, seq, false);
    }
    parse.cost = optimal_block_cost(&parse.frequencies, n as i32) as i64;
    return Ok(());
}

fn optimal_block_cost(frequencies: &Deflate_Frequency, block_length: i32) -> i32 {
    let mut block_frequencies = *frequencies;
    block_frequencies.literal[DEFLATE_END_OF_BLOCK] += 1;
    let mut codes = Deflate_Codes::default();
    let mut symbol_count = Deflate_Symbol_Count::default();
    let mut precode_codes = [0u32; DEFLATE_PRECODE_SYMBOLS];
    let mut precode_lengths = [0u8; DEFLATE_PRECODE_SYMBOLS];
    let mut precode_frequencies = [0u32; DEFLATE_PRECODE_SYMBOLS];
    let mut items = [0u32; DEFLATE_LITERAL_SYMBOLS + DEFLATE_DISTANCE_SYMBOLS];
    deflate_huffman(
        &mut codes.lengths.literal,
        &mut codes.words.literal,
        &block_frequencies.literal,
        DEFLATE_LITERAL_MAX_CODE_LENGTH,
    );
    deflate_huffman(
        &mut codes.lengths.distance,
        &mut codes.words.distance,
        &block_frequencies.distance,
        DEFLATE_DISTANCE_MAX_CODE_LENGTH,
    );
    deflate_precode(
        &mut symbol_count,
        &mut precode_frequencies,
        &mut items,
        &codes.lengths.literal,
        &codes.lengths.distance,
    );
    deflate_huffman(
        &mut precode_lengths,
        &mut precode_codes,
        &precode_frequencies,
        DEFLATE_PRECODE_MAX_CODE_LENGTH,
    );
    let precode_count = deflate_precode_count(&precode_lengths);
    let costs = deflate_block_costs(
        &block_frequencies,
        &codes.lengths,
        block_length,
        precode_count,
        &precode_frequencies,
        &precode_lengths,
        false,
    );
    let fixed_cost = deflate_fixed_cost(&block_frequencies, false);
    let mut best = costs.0;
    if costs.1 < best {
        best = costs.1;
    }
    if fixed_cost < best {
        best = fixed_cost;
    }
    return 3 + best;
}

#[allow(clippy::too_many_arguments)]
fn optimal_refine_block<'a>(
    best: &mut Optimal_Parse,
    cache: &Optimal_Cache,
    scratch: &mut Optimal_DP_Scratch,
    input: &[u8],
    master_start: usize,
    block_start: usize,
    block_end: usize,
    iterations: usize,
    progress: &mut Optimal_Progress<'a>,
) -> Result<(), Error> {
    let mut model = Optimal_Cost_Model::default();
    optimal_init_fixed_model(&mut model);
    let mut trial = Optimal_Parse::default();
    match optimal_dp_parse(
        best,
        cache,
        scratch,
        input,
        master_start,
        block_start,
        block_end,
        &model,
    ) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    if iterations <= 1 {
        return Ok(());
    }
    let mut prev_frequencies = best.frequencies;
    let mut blended = best.frequencies;
    let discrete_start: usize = if (iterations + 1) / 2 > 2 {
        (iterations + 1) / 2
    } else {
        2
    };
    let mut iter = 1usize;
    while iter < iterations {
        let pos = block_start + (block_end - block_start) * iter / iterations;
        match optimal_report_progress(progress, pos, true) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        if iter == discrete_start {
            blended = best.frequencies;
            prev_frequencies = Deflate_Frequency::default();
        }
        if iter >= discrete_start {
            optimal_init_huffman_model(&mut model, &blended);
        } else {
            optimal_init_entropy_model(&mut model, &blended);
        }
        match optimal_dp_parse(
            &mut trial,
            cache,
            scratch,
            input,
            master_start,
            block_start,
            block_end,
            &model,
        ) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        if trial.cost < best.cost {
            best.cost = trial.cost;
            best.frequencies = trial.frequencies;
            best.sequences.clear();
            best.sequences.extend_from_slice(&trial.sequences);
        }
        if trial.frequencies == prev_frequencies {
            if iter < discrete_start {
                let iter_next = discrete_start - 1;
                if iter < iter_next {
                    blended = best.frequencies;
                    optimal_init_huffman_model(&mut model, &blended);
                    match optimal_dp_parse(
                        &mut trial,
                        cache,
                        scratch,
                        input,
                        master_start,
                        block_start,
                        block_end,
                        &model,
                    ) {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                    if trial.cost < best.cost {
                        best.cost = trial.cost;
                        best.frequencies = trial.frequencies;
                        best.sequences.clear();
                        best.sequences.extend_from_slice(&trial.sequences);
                    }
                    break;
                }
            }
            break;
        }
        prev_frequencies = trial.frequencies;
        if iter % 3 == 0 {
            let mut s = 0;
            while s < DEFLATE_LITERAL_SYMBOLS {
                blended.literal[s] = (blended.literal[s] + trial.frequencies.literal[s] + 1) >> 1;
                s += 1;
            }
            let mut d = 0;
            while d < DEFLATE_DISTANCE_SYMBOLS {
                blended.distance[d] =
                    (blended.distance[d] + trial.frequencies.distance[d] + 1) >> 1;
                d += 1;
            }
        } else {
            blended = trial.frequencies;
        }
        iter += 1;
    }
    return Ok(());
}

#[derive(Clone, Copy, Default)]
struct Split_Range {
    lo: usize,
    hi: usize,
}

fn optimal_split_master_block(
    bounds: &mut [usize],
    cache: &Optimal_Cache,
    scratch: &mut Optimal_DP_Scratch,
    input: &[u8],
    master_start: usize,
    master_end: usize,
    max_splits: usize,
) -> Result<usize, Error> {
    bounds[0] = master_start;
    bounds[1] = master_end;
    let mut block_count: usize = 1;
    let master_len = master_end - master_start;
    if max_splits == 0 || master_len < OPTIMAL_SPLIT_MIN_BYTES * 2 {
        return Ok(block_count);
    }
    let mut model = Optimal_Cost_Model::default();
    optimal_init_fixed_model(&mut model);
    let mut initial = Optimal_Parse::default();
    match optimal_dp_parse(
        &mut initial,
        cache,
        scratch,
        input,
        master_start,
        master_start,
        master_end,
        &model,
    ) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let mut bucket_count = OPTIMAL_SPLIT_BUCKETS;
    let max_buckets = master_len / (OPTIMAL_SPLIT_MIN_BYTES / 2);
    if bucket_count > max_buckets {
        bucket_count = max_buckets;
    }
    if bucket_count < 2 {
        return Ok(block_count);
    }
    let mut prefix = vec![Deflate_Frequency::default(); bucket_count + 1];
    let mut positions = vec![0usize; bucket_count + 1];
    let mut bucket: usize = 0;
    let mut pos = master_start;
    positions[0] = master_start;
    let mut target = master_start + master_len / bucket_count;
    let mut seq_idx = 0;
    while seq_idx < initial.sequences.len() {
        let seq = initial.sequences[seq_idx];
        seq_idx += 1;
        if seq.distance >= 0 {
            let mut lit_pos = seq.distance as usize;
            let lit_end = lit_pos + seq.length as usize;
            while lit_pos < lit_end {
                if pos >= target && bucket + 1 < bucket_count {
                    bucket += 1;
                    positions[bucket] = pos;
                    prefix[bucket + 1] = prefix[bucket];
                    target = master_start + (master_len * (bucket + 1)) / bucket_count;
                }
                let mut step_end = lit_end;
                if bucket + 1 < bucket_count && target > pos {
                    let limit = lit_pos + (target - pos);
                    if limit < step_end {
                        step_end = limit;
                    }
                }
                let mut i = lit_pos;
                while i < step_end {
                    let b = input[i] as usize;
                    prefix[bucket + 1].literal[b] += 1;
                    i += 1;
                }
                let adv = step_end - lit_pos;
                lit_pos += adv;
                pos += adv;
            }
        } else {
            if pos >= target && bucket + 1 < bucket_count {
                bucket += 1;
                positions[bucket] = pos;
                prefix[bucket + 1] = prefix[bucket];
                target = master_start + (master_len * (bucket + 1)) / bucket_count;
            }
            deflate_count_sequence(&mut prefix[bucket + 1], input, seq, false);
            pos += seq.length as usize;
        }
    }
    let actual_buckets = bucket + 1;
    positions[actual_buckets] = master_end;
    if actual_buckets < 2 {
        return Ok(block_count);
    }
    let mut ranges = [Split_Range::default(); OPTIMAL_MAX_SPLITS_CAP + 1];
    ranges[0] = Split_Range {
        lo: 0,
        hi: actual_buckets,
    };
    let mut range_count: usize = 1;
    while range_count <= max_splits {
        let mut best_gain: i64 = 0;
        let mut best_range: isize = -1;
        let mut best_mid: isize = -1;
        let mut r = 0;
        while r < range_count {
            let lo = ranges[r].lo;
            let hi = ranges[r].hi;
            if hi - lo < 2 || positions[hi] - positions[lo] < OPTIMAL_SPLIT_MIN_BYTES * 2 {
                r += 1;
                continue;
            }
            let result = optimal_find_best_split(
                &prefix[..actual_buckets + 1],
                &positions[..actual_buckets + 1],
                lo,
                hi,
            );
            let mid = result.0;
            let gain = result.1;
            if gain > best_gain {
                best_gain = gain;
                best_range = r as isize;
                best_mid = mid;
            }
            r += 1;
        }
        if best_range < 0 {
            break;
        }
        let br = best_range as usize;
        let mut rr = range_count;
        while rr > br + 1 {
            ranges[rr] = ranges[rr - 1];
            rr -= 1;
        }
        let old_hi = ranges[br].hi;
        ranges[br].hi = best_mid as usize;
        ranges[br + 1] = Split_Range {
            lo: best_mid as usize,
            hi: old_hi,
        };
        range_count += 1;
    }
    block_count = range_count;
    let mut r = 0;
    while r < range_count {
        bounds[r] = positions[ranges[r].lo];
        r += 1;
    }
    bounds[range_count] = master_end;
    if block_count > 1 {
        optimal_refine_split_boundaries(
            &mut bounds[..block_count + 1],
            &initial.sequences,
            input,
            master_start,
        );
    }
    return Ok(block_count);
}

fn optimal_refine_split_boundaries(
    bounds: &mut [usize],
    sequences: &[Deflate_Sequence],
    input: &[u8],
    master_start: usize,
) {
    const FINE_BUCKETS: usize = 32;
    let block_count = bounds.len() - 1;
    let mut b = 1;
    while b < block_count {
        let left_start = bounds[b - 1];
        let mid_pos = bounds[b];
        let right_end = bounds[b + 1];
        let mut win_lo = left_start + OPTIMAL_SPLIT_MIN_BYTES;
        if mid_pos > 4096 && mid_pos - 4096 > win_lo {
            win_lo = mid_pos - 4096;
        }
        let mut win_hi = right_end - OPTIMAL_SPLIT_MIN_BYTES;
        if mid_pos + 4096 < win_hi {
            win_hi = mid_pos + 4096;
        }
        if win_hi <= win_lo {
            b += 1;
            continue;
        }
        let win_len = win_hi - win_lo;
        if win_len < 256 {
            b += 1;
            continue;
        }
        let mut left_base = Deflate_Frequency::default();
        let mut right_tail = Deflate_Frequency::default();
        let mut sub_freq = [Deflate_Frequency::default(); FINE_BUCKETS + 1];
        let mut sub_pos = [0usize; FINE_BUCKETS + 1];
        let mut sub_bucket: usize = 0;
        sub_pos[0] = win_lo;
        let mut target = win_lo + win_len / FINE_BUCKETS;
        let mut pos = master_start;
        let mut seq_idx = 0;
        while seq_idx < sequences.len() {
            let seq = sequences[seq_idx];
            seq_idx += 1;
            let seq_len = seq.length as usize;
            let seq_end = pos + seq_len;
            if seq_end <= left_start {
                pos = seq_end;
                continue;
            }
            if pos >= right_end {
                break;
            }
            if seq.distance >= 0 {
                let mut lit_pos = seq.distance as usize;
                let mut lit_end = lit_pos + seq_len;
                if pos < left_start {
                    let skip = left_start - pos;
                    lit_pos += skip;
                    pos = left_start;
                }
                if seq_end > right_end {
                    lit_end -= seq_end - right_end;
                }
                while lit_pos < lit_end {
                    if pos < win_lo {
                        let mut step = lit_end - lit_pos;
                        if win_lo - pos < step {
                            step = win_lo - pos;
                        }
                        let mut i = lit_pos;
                        while i < lit_pos + step {
                            let c = input[i] as usize;
                            left_base.literal[c] += 1;
                            i += 1;
                        }
                        lit_pos += step;
                        pos += step;
                    } else if pos >= win_hi {
                        let step = lit_end - lit_pos;
                        let mut i = lit_pos;
                        while i < lit_pos + step {
                            let c = input[i] as usize;
                            right_tail.literal[c] += 1;
                            i += 1;
                        }
                        lit_pos += step;
                        pos += step;
                    } else {
                        if pos >= target && sub_bucket + 1 < FINE_BUCKETS {
                            sub_bucket += 1;
                            sub_pos[sub_bucket] = pos;
                            sub_freq[sub_bucket + 1] = sub_freq[sub_bucket];
                            target = win_lo + (win_len * (sub_bucket + 1)) / FINE_BUCKETS;
                        }
                        let mut step_end = lit_end;
                        if lit_pos + (win_hi - pos) < step_end {
                            step_end = lit_pos + (win_hi - pos);
                        }
                        if sub_bucket + 1 < FINE_BUCKETS && target > pos {
                            let limit = lit_pos + (target - pos);
                            if limit < step_end {
                                step_end = limit;
                            }
                        }
                        let mut i = lit_pos;
                        while i < step_end {
                            let c = input[i] as usize;
                            sub_freq[sub_bucket + 1].literal[c] += 1;
                            i += 1;
                        }
                        let adv = step_end - lit_pos;
                        lit_pos += adv;
                        pos += adv;
                    }
                }
            } else {
                if pos < win_lo {
                    deflate_count_sequence(&mut left_base, input, seq, false);
                } else if pos >= win_hi {
                    deflate_count_sequence(&mut right_tail, input, seq, false);
                } else {
                    if pos >= target && sub_bucket + 1 < FINE_BUCKETS {
                        sub_bucket += 1;
                        sub_pos[sub_bucket] = pos;
                        sub_freq[sub_bucket + 1] = sub_freq[sub_bucket];
                        target = win_lo + (win_len * (sub_bucket + 1)) / FINE_BUCKETS;
                    }
                    deflate_count_sequence(&mut sub_freq[sub_bucket + 1], input, seq, false);
                }
                pos = seq_end;
            }
        }
        let actual_sub = sub_bucket + 1;
        sub_pos[actual_sub] = win_hi;
        if actual_sub < 2 {
            b += 1;
            continue;
        }
        let mut best_cost = i64::MAX;
        let mut best_pos = mid_pos;
        let mut left_f = Deflate_Frequency::default();
        let mut right_f = Deflate_Frequency::default();
        let mut s = 0;
        while s <= actual_sub {
            let cand_pos = sub_pos[s];
            let mut k = 0;
            while k < DEFLATE_LITERAL_SYMBOLS {
                left_f.literal[k] = left_base.literal[k] + sub_freq[s].literal[k];
                right_f.literal[k] = right_tail.literal[k]
                    + (sub_freq[actual_sub].literal[k] - sub_freq[s].literal[k]);
                k += 1;
            }
            k = 0;
            while k < DEFLATE_DISTANCE_SYMBOLS {
                left_f.distance[k] = left_base.distance[k] + sub_freq[s].distance[k];
                right_f.distance[k] = right_tail.distance[k]
                    + (sub_freq[actual_sub].distance[k] - sub_freq[s].distance[k]);
                k += 1;
            }
            let cost = optimal_block_cost(&left_f, (cand_pos - left_start) as i32) as i64
                + optimal_block_cost(&right_f, (right_end - cand_pos) as i32) as i64;
            if cost < best_cost {
                best_cost = cost;
                best_pos = cand_pos;
            }
            s += 1;
        }
        bounds[b] = best_pos;
        b += 1;
    }
    return;
}

fn optimal_find_best_split(
    prefix: &[Deflate_Frequency],
    positions: &[usize],
    lo: usize,
    hi: usize,
) -> (isize, i64) {
    let mut whole = Deflate_Frequency::default();
    deflate_frequency_range(&mut whole, &prefix[lo], &prefix[hi]);
    let whole_cost = optimal_block_cost(&whole, (positions[hi] - positions[lo]) as i32) as i64;
    let mut left_freq = Deflate_Frequency::default();
    let mut right_freq = Deflate_Frequency::default();
    let mut best_cost = whole_cost;
    let mut best_mid: isize = -1;
    let mut mid = lo + 1;
    while mid < hi {
        let left_len = positions[mid] - positions[lo];
        let right_len = positions[hi] - positions[mid];
        if left_len < OPTIMAL_SPLIT_MIN_BYTES || right_len < OPTIMAL_SPLIT_MIN_BYTES {
            mid += 1;
            continue;
        }
        deflate_frequency_range(&mut left_freq, &prefix[lo], &prefix[mid]);
        deflate_frequency_range(&mut right_freq, &prefix[mid], &prefix[hi]);
        let cost = optimal_block_cost(&left_freq, left_len as i32) as i64
            + optimal_block_cost(&right_freq, right_len as i32) as i64;
        if cost < best_cost {
            best_cost = cost;
            best_mid = mid as isize;
        }
        mid += 1;
    }
    let mut best_gain: i64 = 0;
    if best_mid >= 0 {
        best_gain = whole_cost - best_cost;
    }
    return (best_mid, best_gain);
}

fn optimal_merge_adjacent_blocks(parses: &mut [Optimal_Parse]) -> Result<usize, Error> {
    if parses.len() <= 1 {
        return Ok(parses.len());
    }
    let mut count = parses.len();
    let mut i: usize = 0;
    while i + 1 < count {
        let mut combined = Deflate_Frequency::default();
        let mut s = 0;
        while s < DEFLATE_LITERAL_SYMBOLS {
            combined.literal[s] =
                parses[i].frequencies.literal[s] + parses[i + 1].frequencies.literal[s];
            s += 1;
        }
        let mut d = 0;
        while d < DEFLATE_DISTANCE_SYMBOLS {
            combined.distance[d] =
                parses[i].frequencies.distance[d] + parses[i + 1].frequencies.distance[d];
            d += 1;
        }
        let merged_len = (parses[i + 1].block_end - parses[i].block_start) as i32;
        let merged_cost = optimal_block_cost(&combined, merged_len) as i64;
        if merged_cost <= parses[i].cost + parses[i + 1].cost {
            let moved = std::mem::take(&mut parses[i + 1].sequences);
            parses[i].sequences.extend_from_slice(&moved);
            parses[i].frequencies = combined;
            parses[i].block_end = parses[i + 1].block_end;
            parses[i].cost = merged_cost;
            parses[i + 1].sequences.clear();
            let mut j = i + 1;
            while j + 1 < count {
                let next = std::mem::take(&mut parses[j + 1]);
                parses[j] = next;
                j += 1;
            }
            parses[count - 1] = Optimal_Parse::default();
            count -= 1;
        } else {
            i += 1;
        }
    }
    return Ok(count);
}

fn optimal_emit_block(
    destination: &mut Out_Cursor,
    writer: &mut Deflate_State,
    is_last: bool,
    input: &[u8],
    parse: &Optimal_Parse,
) {
    let block_length = (parse.block_end - parse.block_start) as i32;
    let mut frequencies = parse.frequencies;
    frequencies.literal[DEFLATE_END_OF_BLOCK] += 1;
    let mut symbol_count = Deflate_Symbol_Count::default();
    let mut precode_codes = [0u32; DEFLATE_PRECODE_SYMBOLS];
    let mut precode_lengths = [0u8; DEFLATE_PRECODE_SYMBOLS];
    let mut precode_frequencies = [0u32; DEFLATE_PRECODE_SYMBOLS];
    let mut items = [0u32; DEFLATE_LITERAL_SYMBOLS + DEFLATE_DISTANCE_SYMBOLS];
    deflate_huffman(
        &mut writer.codes.lengths.literal,
        &mut writer.codes.words.literal,
        &frequencies.literal,
        DEFLATE_LITERAL_MAX_CODE_LENGTH,
    );
    deflate_huffman(
        &mut writer.codes.lengths.distance,
        &mut writer.codes.words.distance,
        &frequencies.distance,
        DEFLATE_DISTANCE_MAX_CODE_LENGTH,
    );
    deflate_precode(
        &mut symbol_count,
        &mut precode_frequencies,
        &mut items,
        &writer.codes.lengths.literal,
        &writer.codes.lengths.distance,
    );
    deflate_huffman(
        &mut precode_lengths,
        &mut precode_codes,
        &precode_frequencies,
        DEFLATE_PRECODE_MAX_CODE_LENGTH,
    );
    let precode_count = deflate_precode_count(&precode_lengths);
    let costs = deflate_block_costs(
        &frequencies,
        &writer.codes.lengths,
        block_length,
        precode_count,
        &precode_frequencies,
        &precode_lengths,
        false,
    );
    let fixed_cost = deflate_fixed_cost(&frequencies, false);
    if costs.1 <= costs.0 && costs.1 <= fixed_cost {
        deflate_store(
            destination,
            writer,
            is_last,
            input,
            parse.block_start as i32,
            parse.block_end as i32,
        );
        return;
    }
    if fixed_cost <= costs.0 {
        deflate_emit_fixed(destination, writer, is_last, input, &parse.sequences, false);
        return;
    }
    deflate_put_bits(destination, writer, if is_last { 1 } else { 0 }, 1);
    deflate_put_bits(destination, writer, 0x02, 2);
    deflate_put_bits(destination, writer, symbol_count.literals - 257, 5);
    deflate_put_bits(destination, writer, symbol_count.distances - 1, 5);
    deflate_put_bits(destination, writer, precode_count - 4, 4);
    let mut i: i32 = 0;
    while i < precode_count {
        deflate_put_bits(
            destination,
            writer,
            precode_lengths[DEFLATE_PRECODE_ORDER[i as usize] as usize] as i32,
            3,
        );
        i += 1;
    }
    i = 0;
    while i < symbol_count.items {
        let symbol = items[i as usize] & 0x1F;
        deflate_put_bits(
            destination,
            writer,
            precode_codes[symbol as usize] as i32,
            precode_lengths[symbol as usize] as i32,
        );
        if symbol < 16 {
            i += 1;
            continue;
        }
        if symbol == 16 {
            deflate_put_bits(destination, writer, (items[i as usize] >> 5) as i32, 2);
        } else if symbol == 17 {
            deflate_put_bits(destination, writer, (items[i as usize] >> 5) as i32, 3);
        } else {
            deflate_put_bits(destination, writer, (items[i as usize] >> 5) as i32, 7);
        }
        i += 1;
    }
    deflate_put_sequences(destination, writer, input, &parse.sequences, false);
    return;
}
