//! Raw Deflate, zlib and gzip compression (RFC 1951/1950/1952), plus raw Deflate64 compression.

use std::vec::Vec;

use crate::deflate_codec::checksum::{adler32, crc32};
use crate::deflate_codec::common::*;
use crate::deflate_codec::compress::*;

/// A slice cursor used for compressed output.
pub struct Out_Cursor<'a> {
    /// Destination bytes.
    pub data: &'a mut [u8],
    /// Bytes written so far.
    pub pos: usize,
    /// Set when a write would run past `data`.
    pub overflow: bool,
}

impl<'a> Out_Cursor<'a> {
    /// new creates a cursor at the start of `data`.
    pub fn new(data: &'a mut [u8]) -> Out_Cursor<'a> {
        return Out_Cursor {
            data: data,
            pos: 0,
            overflow: false,
        };
    }
    /// remaining returns bytes left.
    pub fn remaining(&self) -> usize {
        return self.data.len() - self.pos;
    }
    /// write_u8 writes one byte if there is room.
    pub fn write_u8(&mut self, value: u8) {
        if self.pos < self.data.len() {
            self.data[self.pos] = value;
            self.pos += 1;
        } else {
            self.overflow = true;
        }
        return;
    }
    /// write_u16_le writes a little-endian 16-bit value.
    pub fn write_u16_le(&mut self, value: u16) {
        self.write_u8((value & 0xff) as u8);
        self.write_u8((value >> 8) as u8);
        return;
    }
    /// write_u32_le writes a little-endian 32-bit value.
    pub fn write_u32_le(&mut self, value: u32) {
        self.write_u8((value & 0xff) as u8);
        self.write_u8(((value >> 8) & 0xff) as u8);
        self.write_u8(((value >> 16) & 0xff) as u8);
        self.write_u8(((value >> 24) & 0xff) as u8);
        return;
    }
    /// write_u32_be writes a big-endian 32-bit value.
    pub fn write_u32_be(&mut self, value: u32) {
        self.write_u8(((value >> 24) & 0xff) as u8);
        self.write_u8(((value >> 16) & 0xff) as u8);
        self.write_u8(((value >> 8) & 0xff) as u8);
        self.write_u8((value & 0xff) as u8);
        return;
    }
    /// write_slice writes all of `bytes`.
    pub fn write_slice(&mut self, bytes: &[u8]) {
        let mut i = 0;
        while i < bytes.len() {
            self.write_u8(bytes[i]);
            i += 1;
        }
        return;
    }
}

/// compress_raw_bound returns the most bytes raw Deflate output can take for an input size, at any level, or -1 if out of range.
pub fn compress_raw_bound(len: isize) -> isize {
    if len < 0 || len > DEFLATE_INPUT_MAX {
        return -1;
    }
    let raw_per_block: isize =
        deflate_round_up_divide(DEFLATE_BLOCK_MAX, DEFLATE_RAW_BLOCK_SIZE) as isize;
    let mut blocks: isize = (len + DEFLATE_BLOCK_MAX as isize - 1) / DEFLATE_BLOCK_MAX as isize;
    if blocks < 1 {
        blocks = 1;
    }
    return len + blocks * (5 * raw_per_block + 8) + 2 + 4 + 16;
}

/// compress_zlib_bound returns the most bytes a zlib stream can take for an input size, as `compress_raw_bound`.
pub fn compress_zlib_bound(len: isize) -> isize {
    return compress_raw_bound(len);
}

/// compress_gzip_bound returns the most bytes a gzip file can take for an input size, or -1 if it's out of range.
pub fn compress_gzip_bound(len: isize) -> isize {
    let bound = compress_raw_bound(len);
    if bound < 0 {
        return -1;
    }
    return bound + GZIP_HEADER_SIZE as isize + GZIP_TRAILER_SIZE as isize;
}

/// deflate_state_memory returns the compressor state memory charge used for `Options.max_memory` checks.
pub fn deflate_state_memory(d64: bool) -> isize {
    if d64 {
        return 807_000;
    }
    return 404_336;
}

// deflate_ensure_state allocates the state's vectors for the given state shape.
fn deflate_ensure_state(s: &mut Deflate_State, d64: bool) {
    let hash_size = if d64 {
        DEFLATE64_HASH_SIZE
    } else {
        DEFLATE_HASH_SIZE
    };
    let win_size = if d64 {
        DEFLATE64_WINDOW_SIZE as usize
    } else {
        DEFLATE_WINDOW_SIZE as usize
    };
    s.hash_head.resize(hash_size, 0);
    s.hash_chain.resize(win_size, 0);
    s.hash3_head.resize(DEFLATE_HASH3_SIZE, 0);
    s.sequences
        .resize(DEFLATE_SEQUENCE_SIZE, Deflate_Sequence::default());
    return;
}

// deflate_put_bits_fields appends `count` low bits of `code` in LSB-first order to the bit accumulator and flushes full bytes to `q`.
/// deflate_put_bits_fields appends `count` low bits of `code` into a bit accumulator and flushes full bytes to `q`.
pub fn deflate_put_bits_fields(
    q: &mut Out_Cursor,
    bit_buffer: &mut u64,
    bit_count: &mut i32,
    code: u64,
    count: i32,
) {
    *bit_buffer |= code << (*bit_count as u32);
    *bit_count += count;
    if q.remaining() >= 8 {
        let bytes = (*bit_count >> 3) as usize;
        let mut i = 0;
        while i < 8 {
            let byte = ((*bit_buffer >> (i * 8)) & 0xff) as u8;
            if q.pos + i < q.data.len() {
                q.data[q.pos + i] = byte;
            }
            i += 1;
        }
        // Only the bytes covered by bit_count are valid; advance by that many.
        q.pos += bytes;
        if q.pos > q.data.len() {
            q.overflow = true;
            q.pos = q.data.len();
        }
        *bit_buffer >>= (bytes as u32) << 3;
        *bit_count &= 7;
        return;
    }
    while *bit_count >= 8 {
        q.write_u8((*bit_buffer & 0xff) as u8);
        *bit_buffer >>= 8;
        *bit_count -= 8;
    }
    return;
}

// deflate_put_bits appends bits from the compressor state.
/// deflate_put_bits appends `bit_count` bits from `code` using the state's bit accumulator.
pub fn deflate_put_bits(q: &mut Out_Cursor, s: &mut Deflate_State, code: i32, bit_count: i32) {
    deflate_put_bits_fields(
        q,
        &mut s.bit_buffer,
        &mut s.bit_count,
        (code as u32) as u64,
        bit_count,
    );
    return;
}

fn deflate_heap_sift_down(heap: &mut [u32], len: u32, node: u32) {
    let mut p = node;
    let v = heap[node as usize];
    loop {
        let c = (p << 1) + 1;
        if !(c < len) {
            break;
        }
        let mut child = c;
        if c + 1 < len && heap[(c + 1) as usize] > heap[c as usize] {
            child = c + 1;
        }
        if v >= heap[child as usize] {
            break;
        }
        heap[p as usize] = heap[child as usize];
        p = child;
    }
    heap[p as usize] = v;
    return;
}

fn deflate_heap_array(heap: &mut [u32], len: u32) {
    let mut node = len >> 1;
    while node >= 1 {
        deflate_heap_sift_down(heap, len, node - 1);
        node -= 1;
    }
    return;
}

fn deflate_heap_sort(heap: &mut [u32]) {
    let mut n = heap.len() as u32;
    deflate_heap_array(heap, n);
    while n >= 2 {
        n -= 1;
        let swap = heap[n as usize];
        heap[n as usize] = heap[0];
        heap[0] = swap;
        deflate_heap_sift_down(heap, n, 0);
    }
    return;
}

fn deflate_sort_symbols(
    frequencies: &[u32],
    lengths: &mut [u8],
    sorted_symbols: &mut [u32],
) -> u32 {
    let symbol_count = frequencies.len() as u32;
    let count_max: u32 = (((symbol_count + 3) / 4) + 3) & !3;
    let mut counts = vec![0u32; count_max as usize];
    let mut used_symbols: u32 = 0;
    let mut symbol: u32 = 0;
    while symbol < symbol_count {
        let frequency = frequencies[symbol as usize];
        let index = if frequency < count_max - 1 {
            frequency
        } else {
            count_max - 1
        };
        counts[index as usize] += 1;
        symbol += 1;
    }
    let mut i: u32 = 1;
    while i < count_max {
        let count = counts[i as usize];
        counts[i as usize] = used_symbols;
        used_symbols += count;
        i += 1;
    }
    symbol = 0;
    while symbol < symbol_count {
        let frequency = frequencies[symbol as usize];
        if frequency != 0 {
            let index = if frequency < count_max - 1 {
                frequency
            } else {
                count_max - 1
            };
            let pos = counts[index as usize] as usize;
            sorted_symbols[pos] = symbol | (frequency << DEFLATE_SYMBOL_BITS);
            counts[index as usize] += 1;
        } else {
            lengths[symbol as usize] = 0;
        }
        symbol += 1;
    }
    let start = counts[(count_max - 2) as usize] as usize;
    let end = counts[(count_max - 1) as usize] as usize;
    deflate_heap_sort(&mut sorted_symbols[start..end]);
    return used_symbols;
}

fn deflate_build_tree(items: &mut [u32]) {
    let symbol_count = items.len() as u32;
    let mut i: u32 = 0;
    let mut b: u32 = 0;
    let mut e: u32 = 0;
    loop {
        let m: u32;
        let n: u32;
        let frequency_sum: u32;
        if i != symbol_count
            && (b == e
                || (items[i as usize] >> DEFLATE_SYMBOL_BITS)
                    <= (items[b as usize] >> DEFLATE_SYMBOL_BITS))
        {
            m = i;
            i += 1;
        } else {
            m = b;
            b += 1;
        }
        if i != symbol_count
            && (b == e
                || (items[i as usize] >> DEFLATE_SYMBOL_BITS)
                    <= (items[b as usize] >> DEFLATE_SYMBOL_BITS))
        {
            n = i;
            i += 1;
        } else {
            n = b;
            b += 1;
        }
        frequency_sum =
            (items[m as usize] & !DEFLATE_SYMBOL_MASK) + (items[n as usize] & !DEFLATE_SYMBOL_MASK);
        items[m as usize] = (items[m as usize] & DEFLATE_SYMBOL_MASK) | (e << DEFLATE_SYMBOL_BITS);
        items[n as usize] = (items[n as usize] & DEFLATE_SYMBOL_MASK) | (e << DEFLATE_SYMBOL_BITS);
        items[e as usize] = (items[e as usize] & DEFLATE_SYMBOL_MASK) | frequency_sum;
        e += 1;
        if !(symbol_count - e > 1) {
            break;
        }
    }
    return;
}

fn deflate_generate_length_counts(
    items: &mut [u32],
    root: u32,
    length_counts: &mut [u32],
    max_code_length: u32,
) {
    let mut i: u32 = 0;
    while i <= max_code_length {
        length_counts[i as usize] = 0;
        i += 1;
    }
    length_counts[1] = 2;
    items[root as usize] &= DEFLATE_SYMBOL_MASK;
    let mut n = root as i32 - 1;
    while n >= 0 {
        let p = items[n as usize] >> DEFLATE_SYMBOL_BITS;
        let pdepth = items[p as usize] >> DEFLATE_SYMBOL_BITS;
        let depth = pdepth + 1;
        let mut len = depth;
        items[n as usize] =
            (items[n as usize] & DEFLATE_SYMBOL_MASK) | (depth << DEFLATE_SYMBOL_BITS);
        if len >= max_code_length {
            len = max_code_length;
            loop {
                len -= 1;
                if length_counts[len as usize] != 0 {
                    break;
                }
            }
        }
        length_counts[len as usize] -= 1;
        length_counts[(len + 1) as usize] += 2;
        n -= 1;
    }
    return;
}

fn deflate_generate_codes(
    items: &mut [u32],
    lengths: &mut [u8],
    length_counts: &mut [u32],
    max_code_word_length: u32,
) {
    let symbol_count = lengths.len() as u32;
    let mut i: u32 = 0;
    let mut len = max_code_word_length;
    while len >= 1 {
        let mut count = length_counts[len as usize];
        while count != 0 {
            count -= 1;
            lengths[(items[i as usize] & DEFLATE_SYMBOL_MASK) as usize] = len as u8;
            i += 1;
        }
        len -= 1;
    }
    let mut next_code = [0u32; DEFLATE_CODE_LENGTH_MAX + 1];
    next_code[0] = 0;
    next_code[1] = 0;
    len = 2;
    while len <= max_code_word_length {
        next_code[len as usize] =
            (next_code[(len - 1) as usize] + length_counts[(len - 1) as usize]) << 1;
        len += 1;
    }
    let mut symbol: u32 = 0;
    while symbol < symbol_count {
        let l = lengths[symbol as usize] as usize;
        items[symbol as usize] = next_code[l];
        next_code[l] += 1;
        symbol += 1;
    }
    return;
}

/// deflate_reverse_bits reverses the low `n` bits of `code`.
pub fn deflate_reverse_bits(code: u32, n: u8) -> u32 {
    let mut c = code;
    c = ((c & 0x5555) << 1) | ((c & 0xAAAA) >> 1);
    c = ((c & 0x3333) << 2) | ((c & 0xCCCC) >> 2);
    c = ((c & 0x0F0F) << 4) | ((c & 0xF0F0) >> 4);
    c = ((c & 0x00FF) << 8) | ((c & 0xFF00) >> 8);
    return c >> (16 - n as u32);
}

/// deflate_huffman builds canonical Huffman lengths and reversed code words for the given symbol frequencies.
pub fn deflate_huffman(
    lengths: &mut [u8],
    codes: &mut [u32],
    frequencies: &[u32],
    max_code_length: u32,
) {
    let symbol_count = frequencies.len();
    let mut length_counts = [0u32; DEFLATE_CODE_LENGTH_MAX + 1];
    let used_symbols = deflate_sort_symbols(frequencies, lengths, codes);
    if used_symbols == 0 {
        codes[0] = 0;
        lengths[0] = 1;
        if codes.len() > 1 {
            codes[1] = 1;
            lengths[1] = 1;
        }
        return;
    }
    if used_symbols == 1 {
        let s = codes[0] & DEFLATE_SYMBOL_MASK;
        let i = if s != 0 { s as usize } else { 1 };
        codes[0] = 0;
        lengths[0] = 1;
        if i < codes.len() {
            codes[i] = 1;
            lengths[i] = 1;
        }
        return;
    }
    deflate_build_tree(&mut codes[..used_symbols as usize]);
    deflate_generate_length_counts(codes, used_symbols - 2, &mut length_counts, max_code_length);
    deflate_generate_codes(
        codes,
        &mut lengths[..symbol_count],
        &mut length_counts,
        max_code_length,
    );
    let mut c: usize = 0;
    while c < symbol_count {
        codes[c] = deflate_reverse_bits(codes[c], lengths[c]);
        c += 1;
    }
    return;
}

pub(crate) fn deflate_precode(
    count: &mut Deflate_Symbol_Count,
    frequencies: &mut [u32],
    items: &mut [u32],
    literal_lengths: &[u8],
    distance_lengths: &[u8],
) {
    let mut at: usize = 0;
    let mut run_start: usize = 0;
    let mut lengths = [0u8; DEFLATE_LITERAL_SYMBOLS + DEFLATE_DISTANCE_SYMBOLS];
    count.literals = DEFLATE_LITERAL_SYMBOLS as i32;
    while count.literals > 257 {
        if literal_lengths[(count.literals - 1) as usize] != 0 {
            break;
        }
        count.literals -= 1;
    }
    count.distances = DEFLATE_DISTANCE_SYMBOLS as i32;
    while count.distances > 1 {
        if distance_lengths[(count.distances - 1) as usize] != 0 {
            break;
        }
        count.distances -= 1;
    }
    let total = (count.literals + count.distances) as usize;
    let mut i = 0;
    while i < count.literals as usize {
        lengths[i] = literal_lengths[i];
        i += 1;
    }
    i = 0;
    while i < count.distances as usize {
        lengths[count.literals as usize + i] = distance_lengths[i];
        i += 1;
    }
    loop {
        let len = lengths[run_start] as u32;
        let mut run_end = run_start;
        loop {
            run_end += 1;
            if !(run_end != total && len == lengths[run_end] as u32) {
                break;
            }
        }
        if len == 0 {
            while (run_end - run_start) >= 11 {
                let n = (run_end - run_start) - 11;
                let extra_bits = if n < 0x7f { n } else { 0x7f };
                frequencies[18] += 1;
                items[at] = 18 | ((extra_bits as u32) << 5);
                at += 1;
                run_start += 11 + extra_bits;
            }
            if (run_end - run_start) >= 3 {
                let n = (run_end - run_start) - 3;
                let extra_bits = if n < 0x7 { n } else { 0x7 };
                frequencies[17] += 1;
                items[at] = 17 | ((extra_bits as u32) << 5);
                at += 1;
                run_start += 3 + extra_bits;
            }
        } else if (run_end - run_start) >= 4 {
            frequencies[len as usize] += 1;
            items[at] = len;
            at += 1;
            run_start += 1;
            loop {
                let mut extra_bits = (run_end - run_start) - 3;
                if extra_bits > 0x03 {
                    extra_bits = 0x03;
                }
                items[at] = 16 | ((extra_bits as u32) << 5);
                at += 1;
                run_start += 3 + extra_bits;
                frequencies[16] += 1;
                if !((run_end - run_start) >= 3) {
                    break;
                }
            }
        }
        while run_start != run_end {
            frequencies[len as usize] += 1;
            items[at] = len;
            at += 1;
            run_start += 1;
        }
        if run_start == total {
            break;
        }
    }
    count.items = at as i32;
    return;
}

/// deflate_match_codes resolves a match length and distance into their length, distance and extra-bit codes.
pub fn deflate_match_codes(
    match_codes: &mut Deflate_Match_Codes,
    distance: i32,
    len: i32,
    d64: bool,
) {
    if d64 {
        if len > DEFLATE64_LONG_MATCH {
            match_codes.length_slot = 28;
        } else if len == DEFLATE64_LONG_MATCH {
            match_codes.length_slot = 27;
        } else {
            match_codes.length_slot = DEFLATE_LENGTH_SLOT[len as usize] as i32;
        }
    } else {
        match_codes.length_slot = DEFLATE_LENGTH_SLOT[len as usize] as i32;
    }
    match_codes.length_code = 257 + match_codes.length_slot;
    match_codes.distance_extra = log2((deflate_next_power_of_two(distance) >> 2) as u32) as i32;
    if match_codes.distance_extra != 0 {
        let extra =
            if distance > DEFLATE_DISTANCE_EXTRA_MAX[match_codes.distance_extra as usize] as i32 {
                1
            } else {
                0
            };
        match_codes.distance_code = (((match_codes.distance_extra + 1) << 1) + extra) as i32;
    } else {
        match_codes.distance_code = distance - 1;
    }
    return;
}

fn deflate_next_power_of_two(n: i32) -> i32 {
    return 1i32 << (log2((n - 1) as u32) + 1);
}

/// deflate_block_type chooses the cheapest block representation for the current frequencies.
pub fn deflate_block_type(
    frequencies: &Deflate_Frequency,
    lengths: &Deflate_Lengths,
    block_length: i32,
    precode_count: i32,
    precode_frequencies: &[u32],
    precode_lengths: &[u8],
    d64: bool,
) -> Deflate_Block_Type {
    let costs = deflate_block_costs(
        frequencies,
        lengths,
        block_length,
        precode_count,
        precode_frequencies,
        precode_lengths,
        d64,
    );
    if SMALL_INPUT_OPTIMIZATION && costs.2 < costs.0 {
        if costs.2 < costs.1 {
            return Deflate_Block_Type::Fixed;
        }
        return Deflate_Block_Type::Stored;
    }
    if costs.0 < costs.1 {
        return Deflate_Block_Type::Dynamic;
    }
    return Deflate_Block_Type::Stored;
}

/// deflate_stored_cost returns the bit cost of storing a block.
pub fn deflate_stored_cost(block_length: i32) -> i32 {
    return 8
        * (5 * deflate_round_up_divide(block_length, DEFLATE_RAW_BLOCK_SIZE)
            + block_length
            + 1
            + 2);
}

/// deflate_fixed_cost returns the bit cost of encoding the block with the fixed Huffman codes.
pub fn deflate_fixed_cost(frequencies: &Deflate_Frequency, d64: bool) -> i32 {
    let distance_symbols = if d64 { 32 } else { 30 };
    let length_extra_bits: &[u8; 29] = if d64 {
        &DEFLATE64_LENGTH_EXTRA_BITS
    } else {
        &DEFLATE_LENGTH_EXTRA_BITS
    };
    let mut fixed_cost: i32 = DEFLATE_FIXED_LITERAL_LENGTH[DEFLATE_END_OF_BLOCK] as i32;
    let mut symbol: usize = 0;
    while symbol < 256 {
        fixed_cost +=
            frequencies.literal[symbol] as i32 * DEFLATE_FIXED_LITERAL_LENGTH[symbol] as i32;
        symbol += 1;
    }
    symbol = 257;
    while symbol < 286 {
        fixed_cost += frequencies.literal[symbol] as i32
            * (length_extra_bits[symbol - 257] as i32
                + DEFLATE_FIXED_LITERAL_LENGTH[symbol] as i32);
        symbol += 1;
    }
    symbol = 0;
    while symbol < distance_symbols {
        fixed_cost +=
            frequencies.distance[symbol] as i32 * (DEFLATE_DISTANCE_EXTRA_BITS[symbol] as i32 + 5);
        symbol += 1;
    }
    return fixed_cost;
}

/// deflate_block_costs returns the dynamic, stored and fixed bit costs for a block and its code lengths.
pub fn deflate_block_costs(
    frequencies: &Deflate_Frequency,
    lengths: &Deflate_Lengths,
    block_length: i32,
    precode_count: i32,
    precode_frequencies: &[u32],
    precode_lengths: &[u8],
    d64: bool,
) -> (i32, i32, i32) {
    let distance_symbols = if d64 { 32 } else { 30 };
    let length_extra_bits: &[u8; 29] = if d64 {
        &DEFLATE64_LENGTH_EXTRA_BITS
    } else {
        &DEFLATE_LENGTH_EXTRA_BITS
    };
    let mut dynamic_cost: i32 = 5 + 5 + 4 + (3 * precode_count);
    let mut symbol: usize = 0;
    while symbol < DEFLATE_PRECODE_SYMBOLS {
        dynamic_cost += precode_frequencies[symbol] as i32
            * (DEFLATE_PRECODE_EXTRA_BITS[symbol] as i32 + precode_lengths[symbol] as i32);
        symbol += 1;
    }
    symbol = 0;
    while symbol < 256 {
        dynamic_cost += frequencies.literal[symbol] as i32 * lengths.literal[symbol] as i32;
        symbol += 1;
    }
    dynamic_cost += lengths.literal[DEFLATE_END_OF_BLOCK] as i32;
    symbol = 257;
    while symbol < 286 {
        dynamic_cost += frequencies.literal[symbol] as i32
            * (length_extra_bits[symbol - 257] as i32 + lengths.literal[symbol] as i32);
        symbol += 1;
    }
    symbol = 0;
    while symbol < distance_symbols {
        dynamic_cost += frequencies.distance[symbol] as i32
            * (DEFLATE_DISTANCE_EXTRA_BITS[symbol] as i32 + lengths.distance[symbol] as i32);
        symbol += 1;
    }
    let stored_cost = deflate_stored_cost(block_length);
    let fixed_cost = if SMALL_INPUT_OPTIMIZATION {
        deflate_fixed_cost(frequencies, d64)
    } else {
        i32::MAX
    };
    return (dynamic_cost, stored_cost, fixed_cost);
}

/// deflate_put_u16 writes a little-endian 16-bit value to `q`.
pub fn deflate_put_u16(q: &mut Out_Cursor, x: u16) {
    q.write_u16_le(x);
    return;
}

fn deflate_match(s: &mut Deflate_State, distance: i32, len: i32, d64: bool) -> (u64, i32) {
    let length_base: &[i16; 29];
    let length_extra_bits: &[u8; 29];
    if d64 {
        length_base = &DEFLATE64_LENGTH_BASE;
        length_extra_bits = &DEFLATE64_LENGTH_EXTRA_BITS;
    } else {
        length_base = &DEFLATE_LENGTH_BASE;
        length_extra_bits = &DEFLATE_LENGTH_EXTRA_BITS;
    }
    let mut match_codes = Deflate_Match_Codes::default();
    deflate_match_codes(&mut match_codes, distance, len, d64);
    let mut bits = s.codes.words.literal[match_codes.length_code as usize] as u64;
    let mut count = s.codes.lengths.literal[match_codes.length_code as usize] as i32;
    bits |= ((len - length_base[match_codes.length_slot as usize] as i32) as u32 as u64)
        << (count as u32);
    count += length_extra_bits[match_codes.length_slot as usize] as i32;
    bits |= (s.codes.words.distance[match_codes.distance_code as usize] as u64) << (count as u32);
    count += s.codes.lengths.distance[match_codes.distance_code as usize] as i32;
    bits |= ((distance - DEFLATE_DISTANCE_BASE[match_codes.distance_code as usize] as i32) as u32
        as u64)
        << (count as u32);
    count += match_codes.distance_extra;
    return (bits, count);
}

/// deflate_store writes `input[block_begin..block_end]` as one or more stored blocks, splitting at `DEFLATE_RAW_BLOCK_SIZE`.
pub fn deflate_store(
    q: &mut Out_Cursor,
    s: &mut Deflate_State,
    is_last: bool,
    input: &[u8],
    block_begin: i32,
    block_end: i32,
) {
    let mut block_length = block_end - block_begin;
    let mut n = deflate_round_up_divide(block_length, DEFLATE_RAW_BLOCK_SIZE);
    if n < 1 {
        n = 1;
    }
    let mut i: i32 = 0;
    while i < n {
        let is_final = is_last && (i + 1 == n);
        let mut amount = block_length;
        if amount > DEFLATE_RAW_BLOCK_SIZE {
            amount = DEFLATE_RAW_BLOCK_SIZE;
        }
        deflate_put_bits(q, s, if is_final { 1 } else { 0 }, 1);
        deflate_put_bits(q, s, 0x00, 2);
        if s.bit_count != 0 {
            deflate_put_bits(q, s, 0x00, 8 - s.bit_count);
        }
        deflate_put_u16(q, amount as u16);
        deflate_put_u16(q, !(amount as u16));
        let start = (block_begin + i * DEFLATE_RAW_BLOCK_SIZE) as usize;
        let slice = &input[start..start + amount as usize];
        q.write_slice(slice);
        block_length -= amount;
        i += 1;
    }
    return;
}

pub(crate) fn deflate_put_sequences(
    q: &mut Out_Cursor,
    s: &mut Deflate_State,
    input: &[u8],
    sequences: &[Deflate_Sequence],
    d64: bool,
) {
    let mut bit_buffer = s.bit_buffer;
    let mut bit_count = s.bit_count;
    for index in 0..sequences.len() {
        let sequence = sequences[index];
        if sequence.distance >= 0 {
            let mut j: i32 = 0;
            while j < sequence.length {
                let c = input[(sequence.distance + j) as usize] as usize;
                deflate_put_bits_fields(
                    q,
                    &mut bit_buffer,
                    &mut bit_count,
                    s.codes.words.literal[c] as u64,
                    s.codes.lengths.literal[c] as i32,
                );
                j += 1;
            }
        } else {
            if d64 && sequence.length > DEFLATE64_LONG_MATCH {
                deflate64_put_long_match(
                    q,
                    &mut bit_buffer,
                    &mut bit_count,
                    s,
                    -sequence.distance,
                    sequence.length,
                );
                continue;
            }
            let (bits, count) = deflate_match(s, -sequence.distance, sequence.length, d64);
            deflate_put_bits_fields(q, &mut bit_buffer, &mut bit_count, bits, count);
        }
    }
    deflate_put_bits_fields(
        q,
        &mut bit_buffer,
        &mut bit_count,
        s.codes.words.literal[DEFLATE_END_OF_BLOCK] as u64,
        s.codes.lengths.literal[DEFLATE_END_OF_BLOCK] as i32,
    );
    s.bit_buffer = bit_buffer;
    s.bit_count = bit_count;
    return;
}

fn deflate64_put_long_match(
    q: &mut Out_Cursor,
    bit_buffer: &mut u64,
    bit_count: &mut i32,
    s: &mut Deflate_State,
    distance: i32,
    len: i32,
) {
    let mut match_codes = Deflate_Match_Codes::default();
    deflate_match_codes(&mut match_codes, distance, len, true);
    let mut bits = s.codes.words.literal[match_codes.length_code as usize] as u64;
    let mut count = s.codes.lengths.literal[match_codes.length_code as usize] as i32;
    bits |= ((len - DEFLATE64_LENGTH_BASE[match_codes.length_slot as usize] as i32) as u32 as u64)
        << (count as u32);
    count += DEFLATE64_LENGTH_EXTRA_BITS[match_codes.length_slot as usize] as i32;
    deflate_put_bits_fields(q, bit_buffer, bit_count, bits, count);
    bits = s.codes.words.distance[match_codes.distance_code as usize] as u64;
    count = s.codes.lengths.distance[match_codes.distance_code as usize] as i32;
    bits |= ((distance - DEFLATE_DISTANCE_BASE[match_codes.distance_code as usize] as i32) as u32
        as u64)
        << (count as u32);
    count += match_codes.distance_extra;
    deflate_put_bits_fields(q, bit_buffer, bit_count, bits, count);
    return;
}

/// deflate_precode_count returns how many precode lengths must be sent in the dynamic block header.
pub fn deflate_precode_count(lengths: &[u8]) -> i32 {
    let mut precode_count: i32 = DEFLATE_PRECODE_SYMBOLS as i32;
    while precode_count > 4 {
        if lengths[DEFLATE_PRECODE_ORDER[(precode_count - 1) as usize] as usize] != 0 {
            break;
        }
        precode_count -= 1;
    }
    return precode_count;
}

pub(crate) fn deflate_emit_fixed(
    q: &mut Out_Cursor,
    s: &mut Deflate_State,
    is_last: bool,
    input: &[u8],
    sequences: &[Deflate_Sequence],
    d64: bool,
) {
    let mut symbol: usize = 0;
    while symbol < DEFLATE_LITERAL_SYMBOLS {
        s.codes.words.literal[symbol] = DEFLATE_FIXED_LITERAL_CODE[symbol] as u32;
        s.codes.lengths.literal[symbol] = DEFLATE_FIXED_LITERAL_LENGTH[symbol];
        symbol += 1;
    }
    symbol = 0;
    while symbol < DEFLATE_DISTANCE_SYMBOLS {
        s.codes.words.distance[symbol] = DEFLATE_FIXED_DISTANCE_CODE[symbol] as u32;
        s.codes.lengths.distance[symbol] = 5;
        symbol += 1;
    }
    deflate_put_bits(q, s, if is_last { 1 } else { 0 }, 1);
    deflate_put_bits(q, s, 0x01, 2);
    deflate_put_sequences(q, s, input, sequences, d64);
    return;
}

/// deflate_flush Huffman-codes one block (`Stored`, `Dynamic` or `Fixed`) and clears its accumulated frequencies and sequences.
pub fn deflate_flush(
    q: &mut Out_Cursor,
    s: &mut Deflate_State,
    is_last: bool,
    input: &[u8],
    block_begin: i32,
    block_end: i32,
    sequences: &[Deflate_Sequence],
    d64: bool,
    strategy: Strategy,
) {
    let block_length = block_end - block_begin;
    if strategy == Strategy::Fixed {
        let fixed_cost = deflate_fixed_cost(&s.frequencies, d64);
        let stored_cost = deflate_stored_cost(block_length);
        if fixed_cost < stored_cost {
            deflate_emit_fixed(q, s, is_last, input, sequences, d64);
        } else {
            deflate_store(q, s, is_last, input, block_begin, block_end);
        }
        s.frequencies = Deflate_Frequency::default();
        s.sequence_count = 0;
        return;
    }

    let mut symbol_count = Deflate_Symbol_Count::default();
    let mut codes = [0u32; DEFLATE_PRECODE_SYMBOLS];
    let mut lengths = [0u8; DEFLATE_PRECODE_SYMBOLS];
    let mut frequencies = [0u32; DEFLATE_PRECODE_SYMBOLS];
    let mut items = [0u32; DEFLATE_LITERAL_SYMBOLS + DEFLATE_DISTANCE_SYMBOLS];

    s.frequencies.literal[DEFLATE_END_OF_BLOCK] += 1;
    if d64 {
        let mut empty = true;
        let mut d: usize = 0;
        while d < DEFLATE_DISTANCE_SYMBOLS {
            if s.frequencies.distance[d] != 0 {
                empty = false;
                break;
            }
            d += 1;
        }
        if empty {
            s.frequencies.distance[0] = 1;
        }
    }
    deflate_huffman(
        &mut s.codes.lengths.literal,
        &mut s.codes.words.literal,
        &s.frequencies.literal,
        DEFLATE_LITERAL_MAX_CODE_LENGTH,
    );
    deflate_huffman(
        &mut s.codes.lengths.distance,
        &mut s.codes.words.distance,
        &s.frequencies.distance,
        DEFLATE_DISTANCE_MAX_CODE_LENGTH,
    );
    deflate_precode(
        &mut symbol_count,
        &mut frequencies,
        &mut items,
        &s.codes.lengths.literal,
        &s.codes.lengths.distance,
    );
    deflate_huffman(
        &mut lengths,
        &mut codes,
        &frequencies,
        DEFLATE_PRECODE_MAX_CODE_LENGTH,
    );
    let precode_count = deflate_precode_count(&lengths);
    match deflate_block_type(
        &s.frequencies,
        &s.codes.lengths,
        block_length,
        precode_count,
        &frequencies,
        &lengths,
        d64,
    ) {
        Deflate_Block_Type::Stored => {
            deflate_store(q, s, is_last, input, block_begin, block_end);
        }
        Deflate_Block_Type::Dynamic => {
            deflate_put_bits(q, s, if is_last { 1 } else { 0 }, 1);
            deflate_put_bits(q, s, 0x02, 2);
            deflate_put_bits(q, s, symbol_count.literals - 257, 5);
            deflate_put_bits(q, s, symbol_count.distances - 1, 5);
            deflate_put_bits(q, s, precode_count - 4, 4);
            let mut i: i32 = 0;
            while i < precode_count {
                deflate_put_bits(
                    q,
                    s,
                    lengths[DEFLATE_PRECODE_ORDER[i as usize] as usize] as i32,
                    3,
                );
                i += 1;
            }
            i = 0;
            while i < symbol_count.items {
                let symbol = items[i as usize] & 0x1F;
                deflate_put_bits(
                    q,
                    s,
                    codes[symbol as usize] as i32,
                    lengths[symbol as usize] as i32,
                );
                if symbol < 16 {
                    i += 1;
                    continue;
                }
                if symbol == 16 {
                    deflate_put_bits(q, s, (items[i as usize] >> 5) as i32, 2);
                } else if symbol == 17 {
                    deflate_put_bits(q, s, (items[i as usize] >> 5) as i32, 3);
                } else {
                    deflate_put_bits(q, s, (items[i as usize] >> 5) as i32, 7);
                }
                i += 1;
            }
            deflate_put_sequences(q, s, input, sequences, d64);
        }
        Deflate_Block_Type::Fixed => {
            if SMALL_INPUT_OPTIMIZATION {
                deflate_emit_fixed(q, s, is_last, input, sequences, d64);
            }
        }
    }
    s.frequencies = Deflate_Frequency::default();
    s.sequence_count = 0;
    return;
}

fn deflate_add_sequence(s: &mut Deflate_State, count: &mut i32, distance: i32, length: i32) {
    s.sequences[*count as usize] = Deflate_Sequence {
        distance: distance,
        length: length,
    };
    *count += 1;
    return;
}

fn deflate_add_sequence_field(s: &mut Deflate_State, distance: i32, length: i32) {
    s.sequences[s.sequence_count as usize].distance = distance;
    s.sequences[s.sequence_count as usize].length = length;
    s.sequence_count += 1;
    return;
}

fn deflate_register_match(s: &mut Deflate_State, distance: i32, length: i32, d64: bool) {
    let mut match_codes = Deflate_Match_Codes::default();
    deflate_match_codes(&mut match_codes, distance, length, d64);
    s.frequencies.literal[match_codes.length_code as usize] += 1;
    s.frequencies.distance[match_codes.distance_code as usize] += 1;
    return;
}

/// deflate_block_cost returns the bit cost of a block including its 3-bit header.
pub fn deflate_block_cost(frequencies: &Deflate_Frequency, block_length: i32, d64: bool) -> i32 {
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
        d64,
    );
    let mut best = costs.0;
    if costs.1 < best {
        best = costs.1;
    }
    if costs.2 < best {
        best = costs.2;
    }
    return 3 + best;
}

/// deflate_count_sequence adds one literal run or match sequence to the symbol frequencies.
pub fn deflate_count_sequence(
    frequencies: &mut Deflate_Frequency,
    input: &[u8],
    sequence: Deflate_Sequence,
    d64: bool,
) {
    if sequence.distance >= 0 {
        let base = sequence.distance as usize;
        let mut i = 0;
        while i < sequence.length as usize {
            let c = input[base + i] as usize;
            frequencies.literal[c] += 1;
            i += 1;
        }
    } else {
        let mut match_codes = Deflate_Match_Codes::default();
        deflate_match_codes(&mut match_codes, -sequence.distance, sequence.length, d64);
        frequencies.literal[match_codes.length_code as usize] += 1;
        frequencies.distance[match_codes.distance_code as usize] += 1;
    }
    return;
}

/// deflate_frequency_range stores the symbol frequencies in `to - from`.
pub fn deflate_frequency_range(
    range: &mut Deflate_Frequency,
    from: &Deflate_Frequency,
    to: &Deflate_Frequency,
) {
    let mut c: usize = 0;
    while c < DEFLATE_LITERAL_SYMBOLS {
        range.literal[c] = to.literal[c] - from.literal[c];
        c += 1;
    }
    c = 0;
    while c < DEFLATE_DISTANCE_SYMBOLS {
        range.distance[c] = to.distance[c] - from.distance[c];
        c += 1;
    }
    return;
}

fn deflate_flush_split(
    q: &mut Out_Cursor,
    s: &mut Deflate_State,
    is_last: bool,
    input: &[u8],
    block_begin: i32,
    block_end: i32,
    d64: bool,
    strategy: Strategy,
) {
    let sequences = s.sequences[..s.sequence_count as usize].to_vec();
    let block_length = block_end - block_begin;
    let mut boundaries = [0i32; DEFLATE_SPLIT_SEGMENTS + 1];
    let mut positions = [0i32; DEFLATE_SPLIT_SEGMENTS + 1];
    let mut prefix = [Deflate_Frequency::default(); DEFLATE_SPLIT_SEGMENTS + 1];
    let mut segments: usize = 0;
    positions[0] = block_begin;
    let mut position = block_begin;
    let mut index: usize = 0;
    while index < sequences.len() {
        let sequence = sequences[index];
        let target = block_begin
            + ((block_length as i64 * (segments as i64 + 1)) / DEFLATE_SPLIT_SEGMENTS as i64)
                as i32;
        if position >= target && segments + 1 < DEFLATE_SPLIT_SEGMENTS {
            segments += 1;
            boundaries[segments] = index as i32;
            positions[segments] = position;
            prefix[segments + 1] = prefix[segments];
        }
        deflate_count_sequence(&mut prefix[segments + 1], input, sequence, d64);
        position += sequence.length;
        index += 1;
    }
    segments += 1;
    boundaries[segments] = sequences.len() as i32;
    positions[segments] = block_end;

    let mut best = [0i64; DEFLATE_SPLIT_SEGMENTS + 1];
    let mut previous = [0usize; DEFLATE_SPLIT_SEGMENTS + 1];
    let mut range = Deflate_Frequency::default();
    let mut j: usize = 1;
    while j <= segments {
        best[j] = i64::MAX;
        let mut i: usize = 0;
        while i < j {
            deflate_frequency_range(&mut range, &prefix[i], &prefix[j]);
            let cost =
                best[i] + deflate_block_cost(&range, positions[j] - positions[i], d64) as i64;
            if cost < best[j] {
                best[j] = cost;
                previous[j] = i;
            }
            i += 1;
        }
        j += 1;
    }
    let mut cuts = [0usize; DEFLATE_SPLIT_SEGMENTS + 1];
    let mut cut_count: usize = 0;
    let mut jj = segments;
    while jj > 0 {
        cuts[cut_count] = jj;
        cut_count += 1;
        jj = previous[jj];
    }
    let mut from: usize = 0;
    let mut c = cut_count;
    while c > 0 {
        c -= 1;
        let to = cuts[c];
        deflate_frequency_range(&mut s.frequencies, &prefix[from], &prefix[to]);
        let seq_start = boundaries[from] as usize;
        let seq_end = boundaries[to] as usize;
        deflate_flush(
            q,
            s,
            is_last && c == 0,
            input,
            positions[from],
            positions[to],
            &sequences[seq_start..seq_end],
            d64,
            strategy,
        );
        from = to;
    }
    return;
}

pub(crate) fn deflate_load_u32(b: &[u8]) -> u32 {
    return b[0] as u32 | ((b[1] as u32) << 8) | ((b[2] as u32) << 16) | ((b[3] as u32) << 24);
}

pub(crate) fn deflate_load_u64(b: &[u8]) -> u64 {
    let mut value: u64 = 0;
    let mut i = 0;
    while i < 8 {
        value |= (b[i] as u64) << (i * 8);
        i += 1;
    }
    return value;
}

pub(crate) fn deflate_first_difference(x: u64) -> i32 {
    if x == 0 {
        return 8;
    }
    return (x.trailing_zeros() >> 3) as i32;
}

fn deflate_hash32(b: &[u8], bits: u32) -> u32 {
    let n = deflate_load_u32(b);
    return (n.wrapping_mul(0x9E37_7989)) >> (32 - bits);
}

fn deflate_hash24(b: &[u8]) -> u32 {
    let n = (b[0] as u32) | ((b[1] as u32) << 8) | ((b[2] as u32) << 16);
    return (n.wrapping_mul(0x9E37_7989)) >> (32 - DEFLATE_HASH3_BITS);
}

fn deflate_unwrap_position(hash_base: i32, stored: u32) -> i32 {
    return hash_base + stored as i32 - 1;
}

fn deflate_find_match(
    m: &mut Deflate_Match,
    s: &mut Deflate_State,
    chain_length_in: i32,
    max_match: i32,
    input: &[u8],
    p: i32,
    hash_base: i32,
    d64: bool,
) {
    let window_mask = if d64 {
        DEFLATE64_WINDOW_MASK
    } else {
        DEFLATE_WINDOW_MASK
    };
    let distance_limit = if d64 {
        DEFLATE64_DISTANCE_LIMIT
    } else {
        DEFLATE_WINDOW_SIZE
    };
    let hash_bits = if d64 {
        DEFLATE64_HASH_BITS
    } else {
        DEFLATE_HASH_BITS
    };
    let mut chain_length = chain_length_in;
    let e = input.len() as i32;
    let h = deflate_hash32(&input[p as usize..], hash_bits) as usize;
    let mut i = deflate_unwrap_position(hash_base, s.hash_head[h]);
    let mut limit: i32 = DEFLATE_NO_POSITION;
    if p - distance_limit >= DEFLATE_NO_POSITION {
        limit = p - distance_limit;
    }
    let scan_start = deflate_load_u32(&input[p as usize..]);
    let mut scan_end: u64 = 0;
    if m.length >= 8 {
        scan_end = deflate_load_u64(&input[(p + m.length - 7) as usize..]);
    }
    while i > limit {
        let candidate: bool;
        if m.length >= 8 {
            candidate = deflate_load_u64(&input[(i + m.length - 7) as usize..]) == scan_end;
        } else {
            candidate = input[(i + m.length) as usize] == input[(p + m.length) as usize];
        }
        if candidate && deflate_load_u32(&input[i as usize..]) == scan_start {
            let mut n: i32 = DEFLATE_MATCH_MIN;
            while n + 8 <= max_match {
                let x = deflate_load_u64(&input[(i + n) as usize..])
                    ^ deflate_load_u64(&input[(p + n) as usize..]);
                if x != 0 {
                    n += deflate_first_difference(x);
                    break;
                }
                n += 8;
            }
            while n < max_match && input[(i + n) as usize] == input[(p + n) as usize] {
                if (i + n) >= e || (p + n) >= e {
                    break;
                }
                n += 1;
            }
            if n > m.length {
                m.length = n;
                m.distance = p - i;
                if n == max_match {
                    break;
                }
                if n >= 8 {
                    scan_end = deflate_load_u64(&input[(p + n - 7) as usize..]);
                }
            }
        }
        chain_length -= 1;
        if chain_length == 0 {
            break;
        }
        let slot = (i & window_mask) as usize;
        i = deflate_unwrap_position(hash_base, s.hash_chain[slot]);
    }
    return;
}

fn deflate_find_match3(
    m: &mut Deflate_Match,
    s: &mut Deflate_State,
    max_match: i32,
    input: &[u8],
    p: i32,
    hash_base: i32,
    d64: bool,
) {
    let h = deflate_hash24(&input[p as usize..]) as usize;
    let i = deflate_unwrap_position(hash_base, s.hash3_head[h]);
    if i <= DEFLATE_NO_POSITION || p - i > DEFLATE_MATCH3_DISTANCE {
        return;
    }
    let mut n: i32 = 0;
    while n < max_match && input[(i + n) as usize] == input[(p + n) as usize] {
        n += 1;
    }
    if n < DEFLATE_MATCH3_MIN || n <= m.length {
        return;
    }
    if n == DEFLATE_MATCH3_MIN {
        let match_cost: i32;
        let literal_cost: i32;
        let mut match_codes = Deflate_Match_Codes::default();
        deflate_match_codes(&mut match_codes, p - i, n, d64);
        let ll = s.codes.lengths.literal[match_codes.length_code as usize] as i32;
        let dl = s.codes.lengths.distance[match_codes.distance_code as usize] as i32;
        let code_l = if ll != 0 { ll } else { 12 };
        let code_d = if dl != 0 { dl } else { 12 };
        match_cost = code_l + code_d + match_codes.distance_extra;
        let l0 = s.codes.lengths.literal[input[p as usize] as usize] as i32;
        let l1 = s.codes.lengths.literal[input[(p + 1) as usize] as usize] as i32;
        let l2 = s.codes.lengths.literal[input[(p + 2) as usize] as usize] as i32;
        let c0 = if l0 != 0 { l0 } else { 12 };
        let c1 = if l1 != 0 { l1 } else { 12 };
        let c2 = if l2 != 0 { l2 } else { 12 };
        literal_cost = c0 + c1 + c2;
        if match_cost + DEFLATE_MATCH3_MARGIN >= literal_cost {
            return;
        }
    }
    m.length = n;
    m.distance = p - i;
    return;
}

fn deflate_block_huffman_only(
    s: &mut Deflate_State,
    q: &mut Out_Cursor,
    window: &[u8],
    final_block: bool,
    d64: bool,
) -> bool {
    let input_length = window.len() as i32;
    let block_begin = s.position;
    let mut block_end = block_begin + DEFLATE_BLOCK_MAX;
    if block_end > input_length {
        block_end = input_length;
    }
    let is_last = final_block && block_end == input_length;
    let block_length = block_end - block_begin;
    let mut i = block_begin as usize;
    while i < block_end as usize {
        let c = window[i] as usize;
        s.frequencies.literal[c] += 1;
        i += 1;
    }
    let mut sequence_count: i32 = 0;
    if block_length > 0 {
        deflate_add_sequence(s, &mut sequence_count, block_begin, block_length);
    }
    s.sequence_count = sequence_count;
    let sequences = s.sequences[..sequence_count as usize].to_vec();
    deflate_flush(
        q,
        s,
        is_last,
        window,
        block_begin,
        block_end,
        &sequences,
        d64,
        Strategy::Default,
    );
    s.position = block_end;
    return is_last;
}

fn deflate_block_rle(
    s: &mut Deflate_State,
    q: &mut Out_Cursor,
    window: &[u8],
    final_block: bool,
    level: Deflate_Level,
    d64: bool,
) -> bool {
    let match_max = if d64 {
        DEFLATE64_MATCH_MAX
    } else {
        DEFLATE_MATCH_MAX
    };
    let input_length = window.len() as i32;
    let mut i = s.position;
    let block_begin = i;
    let mut block_end = i + DEFLATE_BLOCK_MAX;
    if block_end > input_length {
        block_end = input_length;
    }
    let is_last = final_block && block_end == input_length;
    let mut literal_run: i32 = 0;
    let mut sequence_count: i32 = 0;
    while i < block_end {
        let left = block_end - i;
        let mut max_match = left;
        if max_match > match_max {
            max_match = match_max;
        }
        if i > 0 && max_match >= DEFLATE_MATCH3_MIN {
            let prev = window[(i - 1) as usize];
            if window[i as usize] == prev
                && window[(i + 1) as usize] == prev
                && window[(i + 2) as usize] == prev
            {
                let mut n: i32 = DEFLATE_MATCH3_MIN;
                let pattern = (prev as u64) * 0x0101_0101_0101_0101;
                while n + 8 <= max_match {
                    let x = deflate_load_u64(&window[(i + n) as usize..]) ^ pattern;
                    if x != 0 {
                        n += deflate_first_difference(x);
                        break;
                    }
                    n += 8;
                }
                while n < max_match && window[(i + n) as usize] == prev {
                    n += 1;
                }
                if literal_run != 0 {
                    deflate_add_sequence(s, &mut sequence_count, i - literal_run, literal_run);
                    literal_run = 0;
                }
                deflate_add_sequence(s, &mut sequence_count, -1, n);
                deflate_register_match(s, 1, n, d64);
                i += n;
                continue;
            }
        }
        s.frequencies.literal[window[i as usize] as usize] += 1;
        literal_run += 1;
        i += 1;
    }
    if literal_run != 0 {
        deflate_add_sequence(s, &mut sequence_count, i - literal_run, literal_run);
    }
    s.sequence_count = sequence_count;
    if level == Deflate_Level::Level_10 {
        deflate_flush_split(
            q,
            s,
            is_last,
            window,
            block_begin,
            block_end,
            d64,
            Strategy::RLE,
        );
    } else {
        let sequences = s.sequences[..sequence_count as usize].to_vec();
        deflate_flush(
            q,
            s,
            is_last,
            window,
            block_begin,
            block_end,
            &sequences,
            d64,
            Strategy::RLE,
        );
    }
    s.position = i;
    return is_last;
}

fn deflate_block_stored(
    s: &mut Deflate_State,
    q: &mut Out_Cursor,
    window: &[u8],
    final_block: bool,
) -> bool {
    let input_length = window.len() as i32;
    let block_begin = s.position;
    let mut block_end = block_begin + DEFLATE_BLOCK_MAX;
    if block_end > input_length {
        block_end = input_length;
    }
    let is_last = final_block && block_end == input_length;
    deflate_store(q, s, is_last, window, block_begin, block_end);
    s.position = block_end;
    return is_last;
}

fn deflate_block_quick(
    s: &mut Deflate_State,
    q: &mut Out_Cursor,
    window: &[u8],
    final_block: bool,
    strategy: Strategy,
    d64: bool,
) -> bool {
    let distance_limit = if d64 {
        DEFLATE64_DISTANCE_LIMIT
    } else {
        DEFLATE_WINDOW_SIZE
    };
    let hash_bits = if d64 {
        DEFLATE64_HASH_BITS
    } else {
        DEFLATE_HASH_BITS
    };
    let hash_slide = if d64 {
        DEFLATE64_HASH_SLIDE
    } else {
        DEFLATE_HASH_SLIDE
    };
    let hash_slide_at = if d64 {
        DEFLATE64_HASH_SLIDE_AT
    } else {
        DEFLATE_HASH_SLIDE_AT
    };
    let match_max = if d64 {
        DEFLATE64_MATCH_MAX
    } else {
        DEFLATE_MATCH_MAX
    };
    let match_min = if strategy == Strategy::Filtered {
        DEFLATE_FILTERED_MATCH_MIN
    } else {
        DEFLATE_MATCH_MIN
    };
    let input_length = window.len() as i32;
    let mut i = s.position;
    let mut hash_base = s.hash_base;
    let mut last_distance = s.last_distance;
    let mut literal_run: i32 = 0;
    let block_begin = i;
    let mut block_end = i + DEFLATE_BLOCK_MAX;
    if block_end > input_length {
        block_end = input_length;
    }
    let is_last = final_block && block_end == input_length;
    while i < block_end {
        if i - hash_base >= hash_slide_at {
            deflate_slide(s, false, d64);
            hash_base += hash_slide;
        }
        let left = block_end - i;
        if left > DEFLATE_MATCH_MIN {
            let h = deflate_hash32(&window[i as usize..], hash_bits) as usize;
            let mut candidate = deflate_unwrap_position(hash_base, s.hash_head[h]);
            s.hash_head[h] = (i - hash_base + 1) as u32;
            if last_distance != 0 {
                if deflate_load_u32(&window[(i - last_distance) as usize..])
                    == deflate_load_u32(&window[i as usize..])
                {
                    candidate = i - last_distance;
                }
            }
            if candidate >= 0
                && i - candidate < distance_limit
                && deflate_load_u32(&window[candidate as usize..])
                    == deflate_load_u32(&window[i as usize..])
            {
                let max_match: i32 = if left > match_max { match_max } else { left };
                let mut n: i32 = DEFLATE_MATCH_MIN;
                while n + 8 <= max_match {
                    let x = deflate_load_u64(&window[(candidate + n) as usize..])
                        ^ deflate_load_u64(&window[(i + n) as usize..]);
                    if x != 0 {
                        n += deflate_first_difference(x);
                        break;
                    }
                    n += 8;
                }
                while n < max_match && window[(candidate + n) as usize] == window[(i + n) as usize]
                {
                    n += 1;
                }
                if n >= match_min {
                    if literal_run != 0 {
                        deflate_add_sequence_field(s, i - literal_run, literal_run);
                        literal_run = 0;
                    }
                    deflate_add_sequence_field(s, candidate - i, n);
                    deflate_register_match(s, i - candidate, n, d64);
                    last_distance = i - candidate;
                    if d64 {
                        let mut k = i + DEFLATE64_LONG_MATCH;
                        while k + DEFLATE_MATCH_MIN < i + n {
                            let hk = deflate_hash32(&window[k as usize..], hash_bits) as usize;
                            s.hash_head[hk] = (k - hash_base + 1) as u32;
                            k += DEFLATE64_LONG_MATCH;
                        }
                    }
                    i += n;
                    continue;
                }
            }
        }
        s.frequencies.literal[window[i as usize] as usize] += 1;
        literal_run += 1;
        i += 1;
        last_distance = 0;
    }
    if literal_run != 0 {
        deflate_add_sequence_field(s, i - literal_run, literal_run);
    }
    let sequences = s.sequences[..s.sequence_count as usize].to_vec();
    deflate_flush(
        q,
        s,
        is_last,
        window,
        block_begin,
        block_end,
        &sequences,
        d64,
        strategy,
    );
    s.position = i;
    s.hash_base = hash_base;
    s.last_distance = last_distance;
    return is_last;
}

pub(crate) fn deflate_block_level(
    s: &mut Deflate_State,
    q: &mut Out_Cursor,
    window: &[u8],
    final_block: bool,
    level: Deflate_Level,
    strategy: Strategy,
    best: bool,
    d64: bool,
) -> bool {
    let window_mask = if d64 {
        DEFLATE64_WINDOW_MASK
    } else {
        DEFLATE_WINDOW_MASK
    };
    let hash_bits = if d64 {
        DEFLATE64_HASH_BITS
    } else {
        DEFLATE_HASH_BITS
    };
    let hash_slide = if d64 {
        DEFLATE64_HASH_SLIDE
    } else {
        DEFLATE_HASH_SLIDE
    };
    let hash_slide_at = if d64 {
        DEFLATE64_HASH_SLIDE_AT
    } else {
        DEFLATE_HASH_SLIDE_AT
    };
    let match_max = if d64 {
        DEFLATE64_MATCH_MAX
    } else {
        DEFLATE_MATCH_MAX
    };
    let input_length = window.len() as i32;
    let level_num = level as i32;
    let max_chain: i32;
    if level < Deflate_Level::Level_9 {
        max_chain = 1 << (level_num as u32);
    } else if level == Deflate_Level::Level_9 {
        max_chain = 1 << 12;
    } else {
        max_chain = 1 << 13;
    }
    let match_min: i32 = if strategy == Strategy::Filtered {
        DEFLATE_FILTERED_MATCH_MIN
    } else if best {
        DEFLATE_MATCH3_MIN
    } else {
        DEFLATE_MATCH_MIN
    };
    let use_match3 = best && strategy != Strategy::Filtered;
    let mut i = s.position;
    let mut hash_base = s.hash_base;
    let mut last_distance = s.last_distance;
    let mut literal_run: i32 = 0;
    let mut sequence_count: i32 = 0;
    let block_begin = i;
    let mut block_end = i + DEFLATE_BLOCK_MAX;
    if block_end > input_length {
        block_end = input_length;
    }
    let is_last = final_block && block_end == input_length;
    let mut next = Deflate_Match::default();
    let mut have_next = false;
    while i < block_end {
        if i - hash_base >= hash_slide_at {
            deflate_slide(s, best, d64);
            hash_base += hash_slide;
        }
        let mut m = Deflate_Match::default();
        let left = block_end - i;
        let max_match: i32 = if left > match_max { match_max } else { left };
        let mut nice_match: i32 = DEFLATE_LEVEL_NICE[level_num as usize] as i32;
        if nice_match > max_match {
            nice_match = max_match;
        }
        if d64 && level == Deflate_Level::Best {
            nice_match = max_match;
        }
        let mut run: i32 = 1;
        let mut step: i32 = 1;
        if have_next {
            m = next;
            have_next = false;
        } else if max_match > DEFLATE_MATCH_MIN {
            deflate_find_match(&mut m, s, max_chain, max_match, window, i, hash_base, d64);
            if last_distance != 0 && m.length < max_match {
                let candidate = i - last_distance;
                let mut n: i32 = 0;
                while n + 8 <= max_match {
                    let x = deflate_load_u64(&window[(candidate + n) as usize..])
                        ^ deflate_load_u64(&window[(i + n) as usize..]);
                    if x != 0 {
                        n += deflate_first_difference(x);
                        break;
                    }
                    n += 8;
                }
                if n + 8 > max_match {
                    while n < max_match
                        && window[(candidate + n) as usize] == window[(i + n) as usize]
                    {
                        n += 1;
                    }
                }
                if n > m.length && n >= match_min {
                    m.length = n;
                    m.distance = last_distance;
                }
            }
            if use_match3 && m.length < DEFLATE_MATCH_MIN {
                deflate_find_match3(&mut m, s, max_match, window, i, hash_base, d64);
            }
        }
        let next_max: i32 = if left - 1 > match_max {
            match_max
        } else {
            left - 1
        };
        if level >= DEFLATE_LEVEL_LAZY
            && m.length >= match_min
            && m.length + 1 < nice_match
            && next_max > DEFLATE_MATCH_MIN
        {
            let mut lazy_chain = max_chain;
            if level >= Deflate_Level::Level_9 && m.length >= DEFLATE_GOOD_MATCH {
                lazy_chain >>= 2;
            }
            next = Deflate_Match::default();
            deflate_find_match(
                &mut next,
                s,
                lazy_chain,
                next_max,
                window,
                i + 1,
                hash_base,
                d64,
            );
            if next.length > m.length {
                have_next = true;
                m.length = 0;
            }
        }
        if m.length >= match_min {
            if literal_run != 0 {
                deflate_add_sequence(s, &mut sequence_count, i - literal_run, literal_run);
                literal_run = 0;
            }
            deflate_add_sequence(s, &mut sequence_count, -m.distance, m.length);
            deflate_register_match(s, m.distance, m.length, d64);
            if level < Deflate_Level::Level_3 {
                last_distance = m.distance;
                if m.length >= nice_match {
                    step = m.length;
                    if d64 {
                        let mut k = i + DEFLATE64_LONG_MATCH;
                        while k + DEFLATE_MATCH_MIN < i + m.length {
                            let h = deflate_hash32(&window[k as usize..], hash_bits) as usize;
                            s.hash_chain[(k & window_mask) as usize] = s.hash_head[h];
                            s.hash_head[h] = (k - hash_base + 1) as u32;
                            k += DEFLATE64_LONG_MATCH;
                        }
                    }
                } else {
                    run = m.length;
                }
            } else {
                run = m.length;
            }
        } else {
            s.frequencies.literal[window[i as usize] as usize] += 1;
            literal_run += 1;
            last_distance = 0;
        }
        let advance: i32 = run * step;
        if use_match3 && input_length - (i + advance) > DEFLATE_MATCH_MIN {
            while run > 0 {
                run -= 1;
                let h = deflate_hash32(&window[i as usize..], hash_bits) as usize;
                s.hash_chain[(i & window_mask) as usize] = s.hash_head[h];
                s.hash_head[h] = (i - hash_base + 1) as u32;
                s.hash3_head[deflate_hash24(&window[i as usize..]) as usize] =
                    (i - hash_base + 1) as u32;
                i += step;
            }
        } else if input_length - (i + advance) > DEFLATE_MATCH_MIN {
            while run > 0 {
                run -= 1;
                let h = deflate_hash32(&window[i as usize..], hash_bits) as usize;
                s.hash_chain[(i & window_mask) as usize] = s.hash_head[h];
                s.hash_head[h] = (i - hash_base + 1) as u32;
                i += step;
            }
        } else {
            i += advance;
        }
    }
    if literal_run != 0 {
        deflate_add_sequence(s, &mut sequence_count, i - literal_run, literal_run);
    }
    s.sequence_count = sequence_count;
    if best && strategy != Strategy::Fixed {
        deflate_flush_split(q, s, is_last, window, block_begin, block_end, d64, strategy);
    } else {
        let sequences = s.sequences[..sequence_count as usize].to_vec();
        deflate_flush(
            q,
            s,
            is_last,
            window,
            block_begin,
            block_end,
            &sequences,
            d64,
            strategy,
        );
    }
    s.position = i;
    s.hash_base = hash_base;
    s.last_distance = last_distance;
    return is_last;
}

fn deflate_slide(s: &mut Deflate_State, best: bool, d64: bool) {
    let hash_slide = if d64 {
        DEFLATE64_HASH_SLIDE
    } else {
        DEFLATE_HASH_SLIDE
    };
    let mut i = 0;
    while i < s.hash_head.len() {
        let p = s.hash_head[i];
        if p > hash_slide as u32 {
            s.hash_head[i] = p - hash_slide as u32;
        } else {
            s.hash_head[i] = 0;
        }
        i += 1;
    }
    i = 0;
    while i < s.hash_chain.len() {
        let p = s.hash_chain[i];
        if p > hash_slide as u32 {
            s.hash_chain[i] = p - hash_slide as u32;
        } else {
            s.hash_chain[i] = 0;
        }
        i += 1;
    }
    if best {
        i = 0;
        while i < s.hash3_head.len() {
            let p = s.hash3_head[i];
            if p > hash_slide as u32 {
                s.hash3_head[i] = p - hash_slide as u32;
            } else {
                s.hash3_head[i] = 0;
            }
            i += 1;
        }
    }
    return;
}

fn deflate_check_arguments<'a>(
    s_present: bool,
    output: &mut [u8],
    bound: isize,
    options: &Options<'a>,
    strategy: Strategy,
) -> Result<usize, Error> {
    if bound < 0
        || !s_present
        || strategy.0 > Strategy::Fixed.0
        || options.max_output_size < 0
        || options.max_memory < 0
        || options.progress_interval < 0
    {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    let mut limited = output.len();
    if options.max_output_size > 0 && (options.max_output_size as usize) < limited {
        limited = options.max_output_size as usize;
    }
    if (limited as isize) < bound
        && compress_raw_bound(DEFLATE_BLOCK_MAX as isize) > memory_limit(options)
    {
        return Err(Error::General(General_Error::Memory_Limit_Exceeded));
    }
    return Ok(limited);
}

fn deflate_compress(
    s: &mut Deflate_State,
    output: &mut [u8],
    prefix: usize,
    input: &[u8],
    requested_level: Deflate_Level,
    options: &mut Options,
    strategy: Strategy,
    d64: bool,
) -> Result<usize, Error> {
    let window_size = if d64 {
        DEFLATE64_WINDOW_SIZE
    } else {
        DEFLATE_WINDOW_SIZE
    };
    let window_mask = if d64 {
        DEFLATE64_WINDOW_MASK
    } else {
        DEFLATE_WINDOW_MASK
    };
    let level = clamp_level(requested_level);
    let total = input.len() as isize;
    let mut base: isize = 0;
    let bound = compress_raw_bound(DEFLATE_BLOCK_MAX as isize) as usize;
    let interval = progress_interval(options) as i64;
    let mut mark: isize = isize::MAX;
    if options.has_progress() {
        mark = interval as isize;
    }
    let mut scratch: Vec<u8> = Vec::new();
    let mut out_pos: usize = prefix;

    deflate_begin(s, level, strategy, d64);
    loop {
        if s.position >= DEFLATE_SLIDE_SIZE {
            let delta = (s.position - window_size) & !window_mask;
            base += delta as isize;
            s.position -= delta;
            s.hash_base -= delta;
        }
        let max_window = (DEFLATE_SLIDE_SIZE + DEFLATE_BLOCK_MAX + DEFLATE_LOOKAHEAD) as usize;
        let avail = (total as usize) - base as usize;
        let take = if avail < max_window {
            avail
        } else {
            max_window
        };
        let window = &input[base as usize..base as usize + take];
        let final_block = base + take as isize == total;
        let is_last: bool;
        let remaining = output.len() - out_pos;
        if remaining >= bound {
            let mut cursor = Out_Cursor::new(&mut output[out_pos..]);
            is_last = deflate_block(s, &mut cursor, window, final_block, level, strategy, d64);
            if cursor.overflow {
                return Err(Error::General(General_Error::Output_Too_Short));
            }
            out_pos += cursor.pos;
        } else {
            if scratch.is_empty() {
                scratch = vec![0u8; bound];
            }
            let mut cursor = Out_Cursor::new(&mut scratch);
            is_last = deflate_block(s, &mut cursor, window, final_block, level, strategy, d64);
            let n = cursor.pos;
            if cursor.overflow || n > remaining {
                return Err(Error::General(General_Error::Output_Too_Short));
            }
            let mut i = 0;
            while i < n {
                output[out_pos + i] = scratch[i];
                i += 1;
            }
            out_pos += n;
        }
        if is_last {
            break;
        }
        let position = base + s.position as isize;
        if position >= mark {
            match report_progress(options, position as i64, out_pos as i64, total as i64, -1) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            if interval < isize::MAX as i64 - position as i64 {
                mark = position + interval as isize;
            } else {
                mark = isize::MAX;
            }
        }
    }
    if s.bit_count != 0 && out_pos == output.len() {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    let mut cursor = Out_Cursor::new(&mut output[out_pos..]);
    deflate_align(&mut cursor, s);
    if cursor.overflow {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    out_pos += cursor.pos;
    return Ok(out_pos);
}

pub(crate) fn deflate_begin(
    s: &mut Deflate_State,
    level: Deflate_Level,
    strategy: Strategy,
    d64: bool,
) {
    deflate_ensure_state(s, d64);
    s.position = 0;
    s.hash_base = 0;
    s.last_distance = 0;
    s.sequence_count = 0;
    s.frequencies = Deflate_Frequency::default();
    if level == Deflate_Level::Stored
        || strategy == Strategy::Huffman_Only
        || strategy == Strategy::RLE
    {
        return;
    }
    let mut i = 0;
    while i < s.hash_head.len() {
        s.hash_head[i] = 0;
        i += 1;
    }
    if level == Deflate_Level::Level_10 && strategy != Strategy::Filtered {
        i = 0;
        while i < s.hash3_head.len() {
            s.hash3_head[i] = 0;
            i += 1;
        }
        s.codes.lengths.literal = DEFLATE_FIXED_LITERAL_LENGTH;
        let mut d = 0;
        while d < DEFLATE_DISTANCE_SYMBOLS {
            s.codes.lengths.distance[d] = 5;
            d += 1;
        }
    }
    return;
}

/// deflate_align pads the bit stream to a byte boundary.
pub fn deflate_align(q: &mut Out_Cursor, s: &mut Deflate_State) {
    if s.bit_count != 0 {
        deflate_put_bits(q, s, 0x00, 8 - s.bit_count);
    }
    return;
}

pub(crate) fn deflate_block(
    s: &mut Deflate_State,
    q: &mut Out_Cursor,
    window: &[u8],
    final_block: bool,
    level: Deflate_Level,
    strategy: Strategy,
    d64: bool,
) -> bool {
    if level == Deflate_Level::Stored {
        return deflate_block_stored(s, q, window, final_block);
    }
    if strategy == Strategy::Huffman_Only {
        return deflate_block_huffman_only(s, q, window, final_block, d64);
    }
    if strategy == Strategy::RLE {
        return deflate_block_rle(s, q, window, final_block, level, d64);
    }
    if level == Deflate_Level::Level_1 {
        return deflate_block_quick(s, q, window, final_block, strategy, d64);
    }
    if level == Deflate_Level::Level_10 {
        return deflate_block_level(s, q, window, final_block, level, strategy, true, d64);
    }
    return deflate_block_level(s, q, window, final_block, level, strategy, false, d64);
}

pub(crate) fn deflate_zlib_header(level: Deflate_Level) -> [u8; 2] {
    let flevel: u16;
    if level < Deflate_Level::Level_2 {
        flevel = 0;
    } else if level < Deflate_Level::Level_6 {
        flevel = 1;
    } else if level == Deflate_Level::Level_6 {
        flevel = 2;
    } else {
        flevel = 3;
    }
    let mut cmf_flg: u16 = 0x7800 | (flevel << 6);
    cmf_flg += 31 - cmf_flg % 31;
    return [((cmf_flg >> 8) & 0xff) as u8, (cmf_flg & 0xff) as u8];
}

pub(crate) fn deflate_gzip_header(level: Deflate_Level) -> Gzip_Header {
    let mut header = Gzip_Header {
        magic: Gzip_Magic::GZIP,
        compression_method: Gzip_Compression::DEFLATE,
        flags: Gzip_Header_Flags(0),
        modification_time: 0,
        xfl: Gzip_Compression_Flags(0),
        os: Gzip_OS::Unknown,
    };
    let clamped = clamp_level(level);
    if clamped == Deflate_Level::Level_1 {
        header.xfl = Gzip_Compression_Flags::Fastest_Compression;
    } else if clamped == Deflate_Level::Level_9 || clamped == Deflate_Level::Level_10 {
        header.xfl = Gzip_Compression_Flags::Maximum_Compression;
    }
    return header;
}

pub(crate) fn gzip_header_bytes(header: &Gzip_Header) -> [u8; GZIP_HEADER_SIZE] {
    let mut bytes = [0u8; GZIP_HEADER_SIZE];
    bytes[0] = 0x1f;
    bytes[1] = 0x8b;
    bytes[2] = header.compression_method as u8;
    bytes[3] = header.flags.0;
    bytes[4] = (header.modification_time & 0xff) as u8;
    bytes[5] = ((header.modification_time >> 8) & 0xff) as u8;
    bytes[6] = ((header.modification_time >> 16) & 0xff) as u8;
    bytes[7] = ((header.modification_time >> 24) & 0xff) as u8;
    bytes[8] = header.xfl.0;
    bytes[9] = header.os as u8;
    return bytes;
}

fn deflate_finish_slice(
    written: usize,
    input: &[u8],
    options: &mut Options,
) -> Result<usize, Error> {
    match report_progress(
        options,
        input.len() as i64,
        written as i64,
        input.len() as i64,
        -1,
    ) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    return Ok(written);
}

/// compress_raw_to_dynamic compresses a byte slice to raw Deflate into a dynamic vector, emptying it on error.
pub fn compress_raw_to_dynamic<'a>(
    output: &mut Vec<u8>,
    input: &[u8],
    level: Deflate_Level,
    options: Options<'a>,
    strategy: Strategy,
) -> Result<(), Error> {
    let bound = compress_raw_bound(input.len() as isize);
    return deflate_to_dynamic(output, input, level, options, strategy, bound, Format::Raw);
}

/// compress_zlib_to_dynamic compresses a byte slice to a zlib stream into a dynamic vector, emptying it on error.
pub fn compress_zlib_to_dynamic<'a>(
    output: &mut Vec<u8>,
    input: &[u8],
    level: Deflate_Level,
    options: Options<'a>,
    strategy: Strategy,
) -> Result<(), Error> {
    let bound = compress_zlib_bound(input.len() as isize);
    return deflate_to_dynamic(output, input, level, options, strategy, bound, Format::Zlib);
}

/// compress_gzip_to_dynamic compresses a byte slice to a single-member gzip file into a dynamic vector, emptying it on error.
pub fn compress_gzip_to_dynamic<'a>(
    output: &mut Vec<u8>,
    input: &[u8],
    level: Deflate_Level,
    options: Options<'a>,
    strategy: Strategy,
) -> Result<(), Error> {
    let bound = compress_gzip_bound(input.len() as isize);
    return deflate_to_dynamic(output, input, level, options, strategy, bound, Format::Gzip);
}

/// compress_raw compresses a byte slice to raw Deflate into a dynamic vector.
pub fn compress_raw<'a>(
    output: &mut Vec<u8>,
    input: &[u8],
    level: Deflate_Level,
    options: Options<'a>,
    strategy: Strategy,
) -> Result<(), Error> {
    return compress_raw_to_dynamic(output, input, level, options, strategy);
}

/// compress_zlib compresses a byte slice to a zlib stream into a dynamic vector.
pub fn compress_zlib<'a>(
    output: &mut Vec<u8>,
    input: &[u8],
    level: Deflate_Level,
    options: Options<'a>,
    strategy: Strategy,
) -> Result<(), Error> {
    return compress_zlib_to_dynamic(output, input, level, options, strategy);
}

/// compress_gzip compresses a byte slice to a single-member gzip file into a dynamic vector.
pub fn compress_gzip<'a>(
    output: &mut Vec<u8>,
    input: &[u8],
    level: Deflate_Level,
    options: Options<'a>,
    strategy: Strategy,
) -> Result<(), Error> {
    return compress_gzip_to_dynamic(output, input, level, options, strategy);
}

fn deflate_to_dynamic<'a>(
    output: &mut Vec<u8>,
    input: &[u8],
    level: Deflate_Level,
    options: Options<'a>,
    strategy: Strategy,
    bound: isize,
    format: Format,
) -> Result<(), Error> {
    if bound < 0
        || strategy.0 > Strategy::Fixed.0
        || options.max_output_size < 0
        || options.max_memory < 0
        || options.progress_interval < 0
    {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    let mut size = bound;
    let limit = output_limit(&options);
    if size > limit {
        size = limit;
    }
    if size < 0 {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    let d64 = format == Format::Raw64;
    let mut memory = deflate_state_memory(d64);
    if size < bound {
        memory += compress_raw_bound(DEFLATE_BLOCK_MAX as isize);
    }
    if memory > memory_limit(&options) {
        return Err(Error::General(General_Error::Memory_Limit_Exceeded));
    }
    let mut state = Deflate_State::default();
    output.clear();
    output.resize(size as usize, 0);
    let result: Result<usize, Error>;
    match format {
        Format::Raw => {
            result = compress_raw_to_slice(&mut state, output, input, level, options, strategy);
        }
        Format::Zlib => {
            result = compress_zlib_to_slice(&mut state, output, input, level, options, strategy);
        }
        Format::Gzip => {
            result = compress_gzip_to_slice(&mut state, output, input, level, options, strategy);
        }
        Format::Raw64 => {
            result = compress_raw64_to_slice(&mut state, output, input, level, options, strategy);
        }
    }
    match result {
        Ok(written) => {
            output.truncate(written);
            return Ok(());
        }
        Err(err) => {
            output.clear();
            return Err(err);
        }
    }
}

/// compress_raw_to_slice compresses a byte slice to raw Deflate into a slice.
pub fn compress_raw_to_slice<'a>(
    s: &mut Deflate,
    output: &mut [u8],
    input: &[u8],
    level: Deflate_Level,
    mut options: Options<'a>,
    strategy: Strategy,
) -> Result<usize, Error> {
    let bound = compress_raw_bound(input.len() as isize);
    let limited = match deflate_check_arguments(true, output, bound, &options, strategy) {
        Ok(n) => n,
        Err(err) => return Err(err),
    };
    s.bit_buffer = 0;
    s.bit_count = 0;
    let written = match deflate_compress(
        s,
        &mut output[..limited],
        0,
        input,
        level,
        &mut options,
        strategy,
        false,
    ) {
        Ok(n) => n,
        Err(err) => return Err(err),
    };
    return deflate_finish_slice(written, input, &mut options);
}

/// compress_zlib_to_slice compresses a byte slice to a zlib stream into a slice.
pub fn compress_zlib_to_slice<'a>(
    s: &mut Deflate,
    output: &mut [u8],
    input: &[u8],
    level: Deflate_Level,
    mut options: Options<'a>,
    strategy: Strategy,
) -> Result<usize, Error> {
    let bound = compress_zlib_bound(input.len() as isize);
    let limited = match deflate_check_arguments(true, output, bound, &options, strategy) {
        Ok(n) => n,
        Err(err) => return Err(err),
    };
    if limited < ZLIB_HEADER_SIZE {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    let mut out_pos: usize = 0;
    s.bit_buffer = 0;
    s.bit_count = 0;
    let header = deflate_zlib_header(level);
    {
        let mut cursor = Out_Cursor::new(&mut output[..limited]);
        deflate_put_bits(&mut cursor, s, header[0] as i32, 8);
        deflate_put_bits(&mut cursor, s, header[1] as i32, 8);
        if cursor.overflow {
            return Err(Error::General(General_Error::Output_Too_Short));
        }
        out_pos += cursor.pos;
    }
    let written = match deflate_compress(
        s,
        &mut output[..limited],
        out_pos,
        input,
        level,
        &mut options,
        strategy,
        false,
    ) {
        Ok(n) => n,
        Err(err) => return Err(err),
    };
    out_pos = written;
    if limited - out_pos < 4 {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    let mut a = adler32(input, 1);
    let mut cursor = Out_Cursor::new(&mut output[out_pos..limited]);
    let mut p = 0;
    while p < 4 {
        deflate_put_bits(&mut cursor, s, ((a >> 24) & 0xFF) as i32, 8);
        a <<= 8;
        p += 1;
    }
    if cursor.overflow {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    out_pos += cursor.pos;
    return deflate_finish_slice(out_pos, input, &mut options);
}

/// compress_gzip_to_slice compresses a byte slice to a single-member gzip file into a slice.
pub fn compress_gzip_to_slice<'a>(
    s: &mut Deflate,
    output: &mut [u8],
    input: &[u8],
    level: Deflate_Level,
    mut options: Options<'a>,
    strategy: Strategy,
) -> Result<usize, Error> {
    let bound = compress_gzip_bound(input.len() as isize);
    let limited = match deflate_check_arguments(true, output, bound, &options, strategy) {
        Ok(n) => n,
        Err(err) => return Err(err),
    };
    if limited < GZIP_HEADER_SIZE {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    let header = deflate_gzip_header(level);
    let header_bytes = gzip_header_bytes(&header);
    {
        let mut i = 0;
        while i < GZIP_HEADER_SIZE {
            output[i] = header_bytes[i];
            i += 1;
        }
    }
    s.bit_buffer = 0;
    s.bit_count = 0;
    let mut out_pos = match deflate_compress(
        s,
        &mut output[..limited],
        GZIP_HEADER_SIZE,
        input,
        level,
        &mut options,
        strategy,
        false,
    ) {
        Ok(n) => n,
        Err(err) => return Err(err),
    };
    if limited - out_pos < GZIP_TRAILER_SIZE {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    let checksum = crc32(input, 0);
    let size = input.len() as u32;
    let mut trailer = Out_Cursor::new(&mut output[out_pos..limited]);
    trailer.write_u32_le(checksum);
    trailer.write_u32_le(size);
    if trailer.overflow {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    out_pos += GZIP_TRAILER_SIZE;
    return deflate_finish_slice(out_pos, input, &mut options);
}

/// compress_raw64_to_dynamic compresses a byte slice to raw Deflate64 into a dynamic vector, emptying it on error.
pub fn compress_raw64_to_dynamic<'a>(
    output: &mut Vec<u8>,
    input: &[u8],
    level: Deflate_Level,
    options: Options<'a>,
    strategy: Strategy,
) -> Result<(), Error> {
    let bound = compress_raw64_bound(input.len() as isize);
    return deflate_to_dynamic(
        output,
        input,
        level,
        options,
        strategy,
        bound,
        Format::Raw64,
    );
}

/// compress_raw64 compresses a byte slice to raw Deflate64 into a dynamic vector.
pub fn compress_raw64<'a>(
    output: &mut Vec<u8>,
    input: &[u8],
    level: Deflate_Level,
    options: Options<'a>,
    strategy: Strategy,
) -> Result<(), Error> {
    return compress_raw64_to_dynamic(output, input, level, options, strategy);
}

/// compress_raw64_bound returns the most bytes raw Deflate64 output can take for an input size.
pub fn compress_raw64_bound(len: isize) -> isize {
    return compress_raw_bound(len);
}

/// compress_raw64_to_slice compresses a byte slice to raw Deflate64 into a slice.
pub fn compress_raw64_to_slice<'a>(
    s: &mut Deflate64,
    output: &mut [u8],
    input: &[u8],
    level: Deflate_Level,
    mut options: Options<'a>,
    strategy: Strategy,
) -> Result<usize, Error> {
    let bound = compress_raw64_bound(input.len() as isize);
    let limited = match deflate_check_arguments(true, output, bound, &options, strategy) {
        Ok(n) => n,
        Err(err) => return Err(err),
    };
    s.bit_buffer = 0;
    s.bit_count = 0;
    let written = match deflate_compress(
        s,
        &mut output[..limited],
        0,
        input,
        level,
        &mut options,
        strategy,
        true,
    ) {
        Ok(n) => n,
        Err(err) => return Err(err),
    };
    return deflate_finish_slice(written, input, &mut options);
}
