//! BZip2 compression.

use crate::bzip2_codec::common::*;
use crate::bzip2_codec::tables::BZIP2_CRC_TABLE;

/// The block size, in steps of 100 kB as in bzip2's `-1` to `-9`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Level(pub i32);

impl Level {
    /// Block size 100 kB.
    pub const Level_1: Level = Level(1);
    /// Block size 200 kB.
    pub const Level_2: Level = Level(2);
    /// Block size 300 kB.
    pub const Level_3: Level = Level(3);
    /// Block size 400 kB.
    pub const Level_4: Level = Level(4);
    /// Block size 500 kB.
    pub const Level_5: Level = Level(5);
    /// Block size 600 kB.
    pub const Level_6: Level = Level(6);
    /// Block size 700 kB.
    pub const Level_7: Level = Level(7);
    /// Block size 800 kB.
    pub const Level_8: Level = Level(8);
    /// Block size 900 kB.
    pub const Level_9: Level = Level(9);
    /// Alias for [Level::Level_1].
    pub const Fastest: Level = Level::Level_1;
    /// Alias for [Level::Level_9].
    pub const Default: Level = Level::Level_9;
    /// Alias for [Level::Level_9].
    pub const Best: Level = Level::Level_9;
}

/// The 48-bit marker that starts a block.
pub const BLOCK_MAGIC: u64 = 0x314159265359;
/// The 48-bit marker that ends a stream.
pub const END_MAGIC: u64 = 0x177245385090;

const BZIP2_BLOCK_UNIT: isize = 100_000;
const BZIP2_BLOCK_MAX: usize = 900_000;

const BZIP2_RUNA: usize = 0;
const BZIP2_RUNB: usize = 1;
const BZIP2_MAX_GROUPS: usize = 6;
const BZIP2_GROUP_SIZE: usize = 50;
const BZIP2_MAX_ALPHA_SIZE: usize = 258;
const BZIP2_MAX_SELECTORS: usize = 2 + BZIP2_BLOCK_MAX / BZIP2_GROUP_SIZE;

const BZIP2_N_RADIX: usize = 2;
const BZIP2_N_QSORT: usize = 12;
const BZIP2_N_SHELL: usize = 18;
const BZIP2_N_OVERSHOOT: usize = BZIP2_N_RADIX + BZIP2_N_QSORT + BZIP2_N_SHELL + 2;
const BZIP2_N_ITERS: usize = 4;
const BZIP2_ENCODE_MAX_LEN: usize = 17;
const BZIP2_WORK_FACTOR: isize = 30;
const BZIP2_LESSER_ICOST: u8 = 0;
const BZIP2_GREATER_ICOST: u8 = 15;
const BZIP2_BLOCK_STORAGE: usize = BZIP2_BLOCK_MAX + BZIP2_N_OVERSHOOT;
const BZIP2_MTFV_LEN: usize = BZIP2_BLOCK_MAX * 2;

/// The in-memory footprint of [BZip2], used for `options.max_memory` checks.
pub const BZIP2_STATE_SIZE: usize = BZIP2_BLOCK_STORAGE
    + BZIP2_BLOCK_MAX * 4
    + BZIP2_BLOCK_STORAGE * 4
    + 65537 * 4
    + BZIP2_BLOCK_STORAGE * 2
    + BZIP2_MTFV_LEN * 2
    + 64 * 1024;

///
pub struct BZip2 {
    block: Vec<u8>,
    ptr: Vec<u32>,
    work: Vec<u32>,
    ftab: Vec<u32>,
    quadrant: Vec<u16>,
    mtfv: Vec<u16>,

    nblock: usize,
    nblock_max: isize,
    orig_ptr: usize,
    n_in_use: usize,
    n_mtf: usize,
    in_ch: u32,
    in_len: usize,

    in_use: [bool; 256],
    unseq_to_seq: [u8; 256],
    mtf_freq: [i32; BZIP2_MAX_ALPHA_SIZE],
    lengths: [[u8; BZIP2_MAX_ALPHA_SIZE]; BZIP2_MAX_GROUPS],
    codes: [[u32; BZIP2_MAX_ALPHA_SIZE]; BZIP2_MAX_GROUPS],
    rfreq: [[i32; BZIP2_MAX_ALPHA_SIZE]; BZIP2_MAX_GROUPS],
    len_pack: [[u32; 3]; BZIP2_MAX_ALPHA_SIZE],
    selector: [u8; BZIP2_MAX_SELECTORS],
    selector_mtf: [u8; BZIP2_MAX_SELECTORS],
}

impl BZip2 {
    /// Creates an empty compressor state.
    pub fn new() -> BZip2 {
        return BZip2 {
            block: vec![0; BZIP2_BLOCK_STORAGE],
            ptr: vec![0; BZIP2_BLOCK_MAX],
            work: vec![0; BZIP2_BLOCK_STORAGE],
            ftab: vec![0; 65537],
            quadrant: vec![0; BZIP2_BLOCK_STORAGE],
            mtfv: vec![0; BZIP2_MTFV_LEN],
            nblock: 0,
            nblock_max: 0,
            orig_ptr: 0,
            n_in_use: 0,
            n_mtf: 0,
            in_ch: 256,
            in_len: 0,
            in_use: [false; 256],
            unseq_to_seq: [0; 256],
            mtf_freq: [0; BZIP2_MAX_ALPHA_SIZE],
            lengths: [[0; BZIP2_MAX_ALPHA_SIZE]; BZIP2_MAX_GROUPS],
            codes: [[0; BZIP2_MAX_ALPHA_SIZE]; BZIP2_MAX_GROUPS],
            rfreq: [[0; BZIP2_MAX_ALPHA_SIZE]; BZIP2_MAX_GROUPS],
            len_pack: [[0; 3]; BZIP2_MAX_ALPHA_SIZE],
            selector: [0; BZIP2_MAX_SELECTORS],
            selector_mtf: [0; BZIP2_MAX_SELECTORS],
        };
    }
}

impl Default for BZip2 {
    fn default() -> BZip2 {
        return BZip2::new();
    }
}

/// Returns the most bytes a bzip2 stream can take for an input size, or -1 if the size is out of range.
pub fn compress_bound(length: isize) -> isize {
    if length < 0 || length > (isize::MAX - 600) / 101 * 100 {
        return -1;
    }
    return length + length / 100 + 600;
}

/// Returns the bytes `options.buffer` needs for a `Writer` at a level, or -1 if the level is out of range.
pub fn writer_buffer_size(level: Level) -> isize {
    if level < Level::Level_1 || level > Level::Level_9 {
        return -1;
    }
    return bzip2_block_bound(bzip2_level_block(level));
}

fn bzip2_level_block(level: Level) -> isize {
    return level.0 as isize * BZIP2_BLOCK_UNIT - 19;
}

fn bzip2_block_bound(nblock_max: isize) -> isize {
    return (BZIP2_ENCODE_MAX_LEN as isize * (nblock_max + 64) + 7) / 8 + 32 * 1024;
}

fn bzip2_crc(crc_in: u32, data: &[u8]) -> u32 {
    let mut crc = crc_in;
    let mut i: usize = 0;
    while i < data.len() {
        let idx = ((crc >> 24) ^ data[i] as u32) as usize;
        crc = (crc << 8) ^ BZIP2_CRC_TABLE[0][idx];
        i += 1;
    }
    return crc;
}

fn load_u32_le(data: &[u8], pos: usize) -> u32 {
    return u32::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]);
}

fn load_u64_le(data: &[u8], pos: usize) -> u64 {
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

fn load_q_u64(data: &[u16], pos: usize) -> u64 {
    return data[pos] as u64
        | ((data[pos + 1] as u64) << 16)
        | ((data[pos + 2] as u64) << 32)
        | ((data[pos + 3] as u64) << 48);
}

struct Bit_Writer<'a> {
    out: &'a mut [u8],
    out_pos: usize,
    bits: u64,
    live: u32,
}

impl<'a> Bit_Writer<'a> {
    fn new(out: &'a mut [u8]) -> Bit_Writer<'a> {
        return Bit_Writer {
            out,
            out_pos: 0,
            bits: 0,
            live: 0,
        };
    }

    fn put_bits(&mut self, n: u32, v: u32) {
        if n == 0 {
            return;
        }
        let shift = 64 - self.live - n;
        self.bits |= (v as u64) << shift;
        self.live += n;
        if self.live >= 32 {
            let bytes = ((self.bits >> 32) as u32).to_be_bytes();
            self.out[self.out_pos] = bytes[0];
            self.out[self.out_pos + 1] = bytes[1];
            self.out[self.out_pos + 2] = bytes[2];
            self.out[self.out_pos + 3] = bytes[3];
            self.out_pos += 4;
            self.bits <<= 32;
            self.live -= 32;
        }
        return;
    }

    fn put_u32(&mut self, v: u32) {
        self.put_bits(16, v >> 16);
        self.put_bits(16, v & 0xffff);
        return;
    }

    fn end(&mut self, combined: u32) {
        self.put_bits(24, (END_MAGIC >> 24) as u32);
        self.put_bits(24, (END_MAGIC & 0xff_ffff) as u32);
        self.put_u32(combined);
        while self.live > 0 {
            self.out[self.out_pos] = (self.bits >> 56) as u8;
            self.out_pos += 1;
            self.bits <<= 8;
            self.live = if self.live > 8 { self.live - 8 } else { 0 };
        }
        return;
    }
}

fn bzip2_begin_state(e: &mut BZip2) {
    e.in_ch = 256;
    e.in_len = 0;
    return;
}

fn bzip2_put_header(bw: &mut Bit_Writer<'_>, level: Level) {
    bw.put_bits(8, b'B' as u32);
    bw.put_bits(8, b'Z' as u32);
    bw.put_bits(8, b'h' as u32);
    bw.put_bits(8, b'0' as u32 + level.0 as u32);
    return;
}

/// Compresses a byte slice to a bzip2 stream into a caller-supplied slice.
/// An `output` of at least `compress_bound(input.len())` bytes always fits.
pub fn compress_to_slice(
    s: Option<&mut BZip2>,
    output: &mut [u8],
    input: &[u8],
    level: Level,
    options: Options<'_>,
) -> Result<usize, Error> {
    if level < Level::Level_1
        || level > Level::Level_9
        || options.max_output_size < 0
        || options.max_memory < 0
        || options.progress_interval < 0
    {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    if compress_bound(input.len() as isize) < 0 {
        return Err(Error::BZip2(BZip2_Error::Input_Too_Large));
    }
    let state = match s {
        Some(state) => state,
        None => {
            return Err(Error::General(General_Error::Incompatible_Options));
        }
    };
    let mut limit = output.len();
    if options.max_output_size > 0 {
        let max = options.max_output_size as usize;
        if max < limit {
            limit = max;
        }
    }
    state.nblock_max = bzip2_level_block(level);
    return bzip2_compress(state, &mut output[..limit], input, level, options);
}

/// Compresses a byte slice to a bzip2 stream into a dynamic byte vector.
/// The destination is replaced with the compressed bytes; on error it is emptied.
pub fn compress_to_dynamic(
    output: &mut Vec<u8>,
    input: &[u8],
    level: Level,
    options: Options<'_>,
) -> Result<(), Error> {
    if options.max_output_size < 0 || options.max_memory < 0 || options.progress_interval < 0 {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    let bound = compress_bound(input.len() as isize);
    if bound < 0 {
        return Err(Error::BZip2(BZip2_Error::Input_Too_Large));
    }
    let max_output_size = options.max_output_size;
    let max_memory = if options.max_memory == 0 {
        COMPRESS_MEMORY_MAX
    } else {
        options.max_memory
    };
    if BZIP2_STATE_SIZE as isize > max_memory {
        return Err(Error::General(General_Error::Memory_Limit_Exceeded));
    }
    let mut state = Box::new(BZip2::new());
    let mut limit = if max_output_size == 0 {
        COMPRESS_OUTPUT_ALLOCATE_MAX
    } else {
        max_output_size
    };
    if limit > bound {
        limit = bound;
    }
    if limit < 0 {
        limit = 0;
    }
    let mut work: Vec<u8> = vec![0; limit as usize];
    let result = compress_to_slice(Some(&mut state), &mut work, input, level, options);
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

fn bzip2_compress(
    e: &mut BZip2,
    output: &mut [u8],
    input: &[u8],
    level: Level,
    options: Options<'_>,
) -> Result<usize, Error> {
    if output.len() < 4 {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    bzip2_begin_state(e);
    let mut bw = Bit_Writer::new(output);
    bzip2_put_header(&mut bw, level);

    let interval = progress_interval(&options);
    let has_progress = match &options.progress {
        Some(_) => true,
        None => false,
    };
    let mut mark: isize = isize::MAX;
    if has_progress {
        mark = interval;
    }
    let mut progress = options.progress;
    let mut combined: u32 = 0;
    let mut in_pos: usize = 0;
    let mut start: usize = 0;
    loop {
        e.nblock = 0;
        e.in_use = [false; 256];
        while e.nblock < e.nblock_max as usize && in_pos < input.len() {
            bzip2_add_char(e, input[in_pos]);
            in_pos += 1;
        }
        let last = in_pos == input.len();
        if last && e.in_ch < 256 {
            bzip2_add_run(e);
            e.in_ch = 256;
            e.in_len = 0;
        }
        if e.nblock > 0 {
            let mut end = in_pos;
            if e.in_ch < 256 {
                end -= e.in_len;
            }
            let block_crc = !bzip2_crc(0xffff_ffff, &input[start..end]);
            start = end;
            combined = combined.rotate_left(1) ^ block_crc;
            match bzip2_encode_block_limited(e, &mut bw, block_crc) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
        if last {
            break;
        }
        if in_pos as isize >= mark {
            match report_progress(
                &mut progress,
                in_pos as i64,
                bw.out_pos as i64,
                input.len() as i64,
                -1,
            ) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            if interval < isize::MAX - in_pos as isize {
                mark = in_pos as isize + interval;
            } else {
                mark = isize::MAX;
            }
        }
    }

    let needed = (bw.live as isize + 80 + 7) / 8;
    if needed > bw.out.len() as isize - bw.out_pos as isize {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    bw.end(combined);
    let written = bw.out_pos;
    match report_progress(
        &mut progress,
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

fn bzip2_add_run(e: &mut BZip2) {
    let ch = e.in_ch as u8;
    e.in_use[ch as usize] = true;
    match e.in_len {
        1 => {
            e.block[e.nblock] = ch;
            e.nblock += 1;
        }
        2 => {
            e.block[e.nblock] = ch;
            e.block[e.nblock + 1] = ch;
            e.nblock += 2;
        }
        3 => {
            e.block[e.nblock] = ch;
            e.block[e.nblock + 1] = ch;
            e.block[e.nblock + 2] = ch;
            e.nblock += 3;
        }
        _ => {
            e.in_use[(e.in_len - 4) as usize] = true;
            e.block[e.nblock] = ch;
            e.block[e.nblock + 1] = ch;
            e.block[e.nblock + 2] = ch;
            e.block[e.nblock + 3] = ch;
            e.block[e.nblock + 4] = (e.in_len - 4) as u8;
            e.nblock += 5;
        }
    }
    return;
}

fn bzip2_add_char(e: &mut BZip2, c: u8) {
    let ch = c as u32;
    if ch != e.in_ch && e.in_len == 1 {
        e.in_use[e.in_ch as usize] = true;
        e.block[e.nblock] = e.in_ch as u8;
        e.nblock += 1;
        e.in_ch = ch;
    } else if ch != e.in_ch || e.in_len == 255 {
        if e.in_ch < 256 {
            bzip2_add_run(e);
        }
        e.in_ch = ch;
        e.in_len = 1;
    } else {
        e.in_len += 1;
    }
    return;
}

fn bzip2_encode_block(e: &mut BZip2, bw: &mut Bit_Writer<'_>, block_crc: u32) {
    bzip2_block_sort(e);
    bw.put_bits(24, (BLOCK_MAGIC >> 24) as u32);
    bw.put_bits(24, (BLOCK_MAGIC & 0xff_ffff) as u32);
    bw.put_u32(block_crc);
    bw.put_bits(1, 0);
    bw.put_bits(24, e.orig_ptr as u32);
    bzip2_generate_mtf_values(e);
    bzip2_send_mtf_values(e, bw);
    return;
}

fn bzip2_encode_block_limited(
    e: &mut BZip2,
    bw: &mut Bit_Writer<'_>,
    block_crc: u32,
) -> Result<(), Error> {
    if bzip2_block_bound(e.nblock as isize) <= bw.out.len() as isize - bw.out_pos as isize {
        bzip2_encode_block(e, bw, block_crc);
        return Ok(());
    }
    let capacity = bzip2_block_bound(e.nblock as isize) as usize;
    let mut scratch: Vec<u8> = vec![0; capacity];
    let mut scratch_bw = Bit_Writer {
        out: &mut scratch,
        out_pos: 0,
        bits: bw.bits,
        live: bw.live,
    };
    bzip2_encode_block(e, &mut scratch_bw, block_crc);
    let n = scratch_bw.out_pos;
    bw.bits = scratch_bw.bits;
    bw.live = scratch_bw.live;
    if n > bw.out.len() - bw.out_pos {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    bw.out[bw.out_pos..bw.out_pos + n].copy_from_slice(&scratch[..n]);
    bw.out_pos += n;
    return Ok(());
}

// --------------------------------------------------------------------------- Block sorting (libbzip2's fallback sort and main sort). ---------------------------------------------------------------------------

fn bzip2_block_sort(e: &mut BZip2) {
    let nblock = e.nblock;
    if nblock < 10000 {
        bzip2_fallback_sort(
            &mut e.ptr[..],
            &mut e.work[..],
            &mut e.ftab[..],
            &mut e.block[..],
            nblock,
        );
    } else {
        let mut budget: isize = nblock as isize * ((BZIP2_WORK_FACTOR - 1) / 3);
        bzip2_main_sort(
            &mut e.ptr[..],
            &mut e.block[..],
            &mut e.quadrant[..],
            &mut e.ftab[..],
            nblock,
            &mut budget,
        );
        if budget < 0 {
            bzip2_fallback_sort(
                &mut e.ptr[..],
                &mut e.work[..],
                &mut e.ftab[..],
                &mut e.block[..],
                nblock,
            );
        }
    }
    let mut orig_ptr: isize = -1;
    let mut i: usize = 0;
    while i < nblock {
        if e.ptr[i] == 0 {
            orig_ptr = i as isize;
            break;
        }
        i += 1;
    }
    if orig_ptr == -1 {
        panic!("bzip2: sorted block has no original pointer");
    }
    e.orig_ptr = orig_ptr as usize;
    return;
}

fn bzip2_vswap(p: &mut [u32], p1: usize, p2: usize, n: usize) {
    let mut i: usize = 0;
    while i < n {
        let tmp = p[p1 + i];
        p[p1 + i] = p[p2 + i];
        p[p2 + i] = tmp;
        i += 1;
    }
    return;
}

fn bhtab_set(b: &mut [u32], z: usize) {
    b[z >> 5] |= 1u32 << (z & 31);
    return;
}

fn bhtab_clear(b: &mut [u32], z: usize) {
    b[z >> 5] &= !(1u32 << (z & 31));
    return;
}

fn bhtab_isset(b: &[u32], z: usize) -> bool {
    return (b[z >> 5] & (1u32 << (z & 31))) != 0;
}

fn bzip2_fallback_simple_sort(fmap: &mut [u32], eclass: &[u32], lo: usize, hi: usize) {
    if lo == hi {
        return;
    }
    if hi > lo && hi - lo > 3 {
        let mut i: isize = hi as isize - 4;
        while i >= lo as isize {
            let tmp = fmap[i as usize];
            let ec_tmp = eclass[tmp as usize];
            let mut j = i + 4;
            while j <= hi as isize && ec_tmp > eclass[fmap[j as usize] as usize] {
                fmap[(j - 4) as usize] = fmap[j as usize];
                j += 4;
            }
            fmap[(j - 4) as usize] = tmp;
            i -= 1;
        }
    }
    let mut i: isize = hi as isize - 1;
    while i >= lo as isize {
        let tmp = fmap[i as usize];
        let ec_tmp = eclass[tmp as usize];
        let mut j = i + 1;
        while j <= hi as isize && ec_tmp > eclass[fmap[j as usize] as usize] {
            fmap[(j - 1) as usize] = fmap[j as usize];
            j += 1;
        }
        fmap[(j - 1) as usize] = tmp;
        i -= 1;
    }
    return;
}

fn bzip2_fallback_qsort3(fmap: &mut [u32], eclass: &[u32], lo_st: isize, hi_st: isize) {
    const SMALL_THRESH: isize = 10;
    const STACK_SIZE: usize = 100;
    let mut stack_lo: [isize; STACK_SIZE] = [0; STACK_SIZE];
    let mut stack_hi: [isize; STACK_SIZE] = [0; STACK_SIZE];
    let mut r: u32 = 0;
    let mut sp: usize = 0;
    stack_lo[sp] = lo_st;
    stack_hi[sp] = hi_st;
    sp += 1;

    while sp > 0 {
        sp -= 1;
        let lo = stack_lo[sp];
        let hi = stack_hi[sp];
        if hi - lo < SMALL_THRESH {
            bzip2_fallback_simple_sort(fmap, eclass, lo as usize, hi as usize);
            continue;
        }
        r = (r * 7621 + 1) % 32768;
        let med: u32;
        match r % 3 {
            0 => med = eclass[fmap[lo as usize] as usize],
            1 => med = eclass[fmap[((lo + hi) >> 1) as usize] as usize],
            _ => med = eclass[fmap[hi as usize] as usize],
        }

        let mut un_lo = lo;
        let mut lt_lo = lo;
        let mut un_hi = hi;
        let mut gt_hi = hi;
        loop {
            while un_lo <= un_hi {
                let n = eclass[fmap[un_lo as usize] as usize] as i64 - med as i64;
                if n == 0 {
                    let tmp = fmap[un_lo as usize];
                    fmap[un_lo as usize] = fmap[lt_lo as usize];
                    fmap[lt_lo as usize] = tmp;
                    lt_lo += 1;
                    un_lo += 1;
                    continue;
                }
                if n > 0 {
                    break;
                }
                un_lo += 1;
            }
            while un_lo <= un_hi {
                let n = eclass[fmap[un_hi as usize] as usize] as i64 - med as i64;
                if n == 0 {
                    let tmp = fmap[un_hi as usize];
                    fmap[un_hi as usize] = fmap[gt_hi as usize];
                    fmap[gt_hi as usize] = tmp;
                    gt_hi -= 1;
                    un_hi -= 1;
                    continue;
                }
                if n < 0 {
                    break;
                }
                un_hi -= 1;
            }
            if un_lo > un_hi {
                break;
            }
            let tmp = fmap[un_lo as usize];
            fmap[un_lo as usize] = fmap[un_hi as usize];
            fmap[un_hi as usize] = tmp;
            un_lo += 1;
            un_hi -= 1;
        }

        if gt_hi < lt_lo {
            continue;
        }
        let n = (lt_lo - lo).min(un_lo - lt_lo);
        bzip2_vswap(fmap, lo as usize, (un_lo - n) as usize, n as usize);
        let m = (hi - gt_hi).min(gt_hi - un_hi);
        bzip2_vswap(fmap, un_lo as usize, (hi - m + 1) as usize, m as usize);

        let n2 = lo + un_lo - lt_lo - 1;
        let m2 = hi - (gt_hi - un_hi) + 1;

        if n2 - lo > hi - m2 {
            stack_lo[sp] = lo;
            stack_hi[sp] = n2;
            sp += 1;
            stack_lo[sp] = m2;
            stack_hi[sp] = hi;
            sp += 1;
        } else {
            stack_lo[sp] = m2;
            stack_hi[sp] = hi;
            sp += 1;
            stack_lo[sp] = lo;
            stack_hi[sp] = n2;
            sp += 1;
        }
    }
    return;
}

fn bzip2_fallback_sort(
    fmap: &mut [u32],
    eclass: &mut [u32],
    bhtab: &mut [u32],
    block: &[u8],
    nblock: usize,
) {
    let mut ftab: [usize; 257] = [0; 257];
    let mut i: usize = 0;
    while i < nblock {
        ftab[block[i] as usize] += 1;
        i += 1;
    }
    i = 1;
    while i < 257 {
        ftab[i] += ftab[i - 1];
        i += 1;
    }
    i = 0;
    while i < nblock {
        let j = block[i] as usize;
        let k = ftab[j] - 1;
        ftab[j] = k;
        fmap[k] = i as u32;
        i += 1;
    }

    let n_bhtab = 2 + nblock / 32;
    i = 0;
    while i < n_bhtab {
        bhtab[i] = 0;
        i += 1;
    }
    i = 0;
    while i < 256 {
        bhtab_set(bhtab, ftab[i]);
        i += 1;
    }
    i = 0;
    while i < 32 {
        bhtab_set(bhtab, nblock + 2 * i);
        bhtab_clear(bhtab, nblock + 2 * i + 1);
        i += 1;
    }

    let mut h: usize = 1;
    loop {
        let mut j: usize = 0;
        i = 0;
        while i < nblock {
            if bhtab_isset(bhtab, i) {
                j = i;
            }
            let mut k = fmap[i] as isize - h as isize;
            if k < 0 {
                k += nblock as isize;
            }
            eclass[k as usize] = j as u32;
            i += 1;
        }

        let mut n_not_done: usize = 0;
        let mut r: isize = -1;
        loop {
            let mut k = (r + 1) as usize;
            while bhtab_isset(bhtab, k) && (k & 31) != 0 {
                k += 1;
            }
            if bhtab_isset(bhtab, k) {
                while bhtab[k >> 5] == 0xffff_ffff {
                    k += 32;
                }
                while bhtab_isset(bhtab, k) {
                    k += 1;
                }
            }
            let l = k as isize - 1;
            if l >= nblock as isize {
                break;
            }
            let mut k2 = k;
            while !bhtab_isset(bhtab, k2) && (k2 & 31) != 0 {
                k2 += 1;
            }
            if !bhtab_isset(bhtab, k2) {
                while bhtab[k2 >> 5] == 0 {
                    k2 += 32;
                }
                while !bhtab_isset(bhtab, k2) {
                    k2 += 1;
                }
            }
            r = k2 as isize - 1;
            if r >= nblock as isize {
                break;
            }
            if r > l {
                n_not_done += (r - l + 1) as usize;
                bzip2_fallback_qsort3(fmap, eclass, l, r);
                let mut cc: i64 = -1;
                let mut ii = l as usize;
                while ii <= r as usize {
                    let cc1 = eclass[fmap[ii] as usize] as i64;
                    if cc != cc1 {
                        bhtab_set(bhtab, ii);
                        cc = cc1;
                    }
                    ii += 1;
                }
            }
        }

        h *= 2;
        if h > nblock || n_not_done == 0 {
            break;
        }
    }
    return;
}

fn bzip2_main_gtu(
    i1_in: isize,
    i2_in: isize,
    block: &[u8],
    quadrant: &[u16],
    nblock: usize,
    budget: &mut isize,
) -> bool {
    let mut i1 = i1_in;
    let mut i2 = i2_in;
    let x = load_u64_le(block, i1 as usize) ^ load_u64_le(block, i2 as usize);
    if x != 0 {
        let n = (x.trailing_zeros() >> 3) as isize;
        return block[(i1 + n) as usize] > block[(i2 + n) as usize];
    }
    let y = load_u32_le(block, (i1 + 8) as usize) ^ load_u32_le(block, (i2 + 8) as usize);
    if y != 0 {
        let n = 8 + (y.trailing_zeros() >> 3) as isize;
        return block[(i1 + n) as usize] > block[(i2 + n) as usize];
    }
    i1 += 12;
    i2 += 12;

    let mut k: isize = nblock as isize + 8;
    loop {
        let bx = load_u64_le(block, i1 as usize) ^ load_u64_le(block, i2 as usize);
        let q0 = load_q_u64(quadrant, i1 as usize) ^ load_q_u64(quadrant, i2 as usize);
        let q1 = load_q_u64(quadrant, (i1 + 4) as usize) ^ load_q_u64(quadrant, (i2 + 4) as usize);
        if (bx | q0 | q1) != 0 {
            let nb = (bx.trailing_zeros() >> 3) as isize;
            let nq: isize;
            if q0 != 0 {
                nq = (q0.trailing_zeros() >> 4) as isize;
            } else {
                nq = 4 + (q1.trailing_zeros() >> 4) as isize;
            }
            if nb <= nq {
                return block[(i1 + nb) as usize] > block[(i2 + nb) as usize];
            }
            return quadrant[(i1 + nq) as usize] > quadrant[(i2 + nq) as usize];
        }
        i1 += 8;
        i2 += 8;
        if i1 >= nblock as isize {
            i1 -= nblock as isize;
        }
        if i2 >= nblock as isize {
            i2 -= nblock as isize;
        }
        k -= 8;
        *budget -= 1;
        if k < 0 {
            break;
        }
    }
    return false;
}

static BZIP2_INCS: [usize; 14] = [
    1, 4, 13, 40, 121, 364, 1093, 3280, 9841, 29524, 88573, 265720, 797161, 2391484,
];

fn bzip2_main_simple_sort(
    ptr: &mut [u32],
    block: &[u8],
    quadrant: &[u16],
    nblock: usize,
    lo: isize,
    hi: isize,
    d: isize,
    budget: &mut isize,
) {
    let big_n = hi - lo + 1;
    if big_n < 2 {
        return;
    }
    let mut hp: usize = 0;
    while (BZIP2_INCS[hp] as isize) < big_n {
        hp += 1;
    }
    hp -= 1;
    let mut hp_i: isize = hp as isize;
    while hp_i >= 0 {
        let h = BZIP2_INCS[hp_i as usize] as isize;
        let mut i = lo + h;
        'outer: loop {
            let mut rep: usize = 0;
            while rep < 3 {
                if i > hi {
                    break 'outer;
                }
                let v = ptr[i as usize];
                let mut j = i;
                while bzip2_main_gtu(
                    ptr[(j - h) as usize] as isize + d,
                    v as isize + d,
                    block,
                    quadrant,
                    nblock,
                    budget,
                ) {
                    ptr[j as usize] = ptr[(j - h) as usize];
                    j -= h;
                    if j <= lo + h - 1 {
                        break;
                    }
                }
                ptr[j as usize] = v;
                i += 1;
                rep += 1;
            }
            if *budget < 0 {
                return;
            }
        }
        hp_i -= 1;
    }
    return;
}

fn bzip2_mmed3(a_in: u8, b_in: u8, c: u8) -> u8 {
    let mut a = a_in;
    let mut b = b_in;
    if a > b {
        let tmp = a;
        a = b;
        b = tmp;
    }
    if b > c {
        b = c;
        if a > b {
            b = a;
        }
    }
    return b;
}

fn bzip2_main_qsort3(
    ptr: &mut [u32],
    block: &[u8],
    quadrant: &[u16],
    nblock: usize,
    lo_st: isize,
    hi_st: isize,
    d_st: isize,
    budget: &mut isize,
) {
    const SMALL_THRESH: isize = 20;
    const DEPTH_THRESH: isize = (BZIP2_N_RADIX + BZIP2_N_QSORT) as isize;
    const STACK_SIZE: usize = 100;
    let mut stack_lo: [isize; STACK_SIZE] = [0; STACK_SIZE];
    let mut stack_hi: [isize; STACK_SIZE] = [0; STACK_SIZE];
    let mut stack_d: [isize; STACK_SIZE] = [0; STACK_SIZE];
    let mut next_lo: [isize; 3] = [0; 3];
    let mut next_hi: [isize; 3] = [0; 3];
    let mut next_d: [isize; 3] = [0; 3];
    let mut sp: usize = 0;
    stack_lo[sp] = lo_st;
    stack_hi[sp] = hi_st;
    stack_d[sp] = d_st;
    sp += 1;

    while sp > 0 {
        sp -= 1;
        let lo = stack_lo[sp];
        let hi = stack_hi[sp];
        let d = stack_d[sp];
        if hi - lo < SMALL_THRESH || d > DEPTH_THRESH {
            bzip2_main_simple_sort(ptr, block, quadrant, nblock, lo, hi, d, budget);
            if *budget < 0 {
                return;
            }
            continue;
        }
        let med = bzip2_mmed3(
            block[(ptr[lo as usize] as isize + d) as usize],
            block[(ptr[hi as usize] as isize + d) as usize],
            block[(ptr[((lo + hi) >> 1) as usize] as isize + d) as usize],
        ) as i32;

        let mut un_lo = lo;
        let mut lt_lo = lo;
        let mut un_hi = hi;
        let mut gt_hi = hi;
        loop {
            while un_lo <= un_hi {
                let n = block[(ptr[un_lo as usize] as isize + d) as usize] as i32 - med;
                if n == 0 {
                    let tmp = ptr[un_lo as usize];
                    ptr[un_lo as usize] = ptr[lt_lo as usize];
                    ptr[lt_lo as usize] = tmp;
                    lt_lo += 1;
                    un_lo += 1;
                    continue;
                }
                if n > 0 {
                    break;
                }
                un_lo += 1;
            }
            while un_lo <= un_hi {
                let n = block[(ptr[un_hi as usize] as isize + d) as usize] as i32 - med;
                if n == 0 {
                    let tmp = ptr[un_hi as usize];
                    ptr[un_hi as usize] = ptr[gt_hi as usize];
                    ptr[gt_hi as usize] = tmp;
                    gt_hi -= 1;
                    un_hi -= 1;
                    continue;
                }
                if n < 0 {
                    break;
                }
                un_hi -= 1;
            }
            if un_lo > un_hi {
                break;
            }
            let tmp = ptr[un_lo as usize];
            ptr[un_lo as usize] = ptr[un_hi as usize];
            ptr[un_hi as usize] = tmp;
            un_lo += 1;
            un_hi -= 1;
        }
        if gt_hi < lt_lo {
            stack_lo[sp] = lo;
            stack_hi[sp] = hi;
            stack_d[sp] = d + 1;
            sp += 1;
            continue;
        }
        let n = (lt_lo - lo).min(un_lo - lt_lo);
        bzip2_vswap(ptr, lo as usize, (un_lo - n) as usize, n as usize);
        let m = (hi - gt_hi).min(gt_hi - un_hi);
        bzip2_vswap(ptr, un_lo as usize, (hi - m + 1) as usize, m as usize);

        let n2 = lo + un_lo - lt_lo - 1;
        let m2 = hi - (gt_hi - un_hi) + 1;

        next_lo[0] = lo;
        next_hi[0] = n2;
        next_d[0] = d;
        next_lo[1] = m2;
        next_hi[1] = hi;
        next_d[1] = d;
        next_lo[2] = n2 + 1;
        next_hi[2] = m2 - 1;
        next_d[2] = d + 1;

        if next_hi[0] - next_lo[0] < next_hi[1] - next_lo[1] {
            let tmp = next_lo[0];
            next_lo[0] = next_lo[1];
            next_lo[1] = tmp;
            let tmp = next_hi[0];
            next_hi[0] = next_hi[1];
            next_hi[1] = tmp;
            let tmp = next_d[0];
            next_d[0] = next_d[1];
            next_d[1] = tmp;
        }
        if next_hi[1] - next_lo[1] < next_hi[2] - next_lo[2] {
            let tmp = next_lo[1];
            next_lo[1] = next_lo[2];
            next_lo[2] = tmp;
            let tmp = next_hi[1];
            next_hi[1] = next_hi[2];
            next_hi[2] = tmp;
            let tmp = next_d[1];
            next_d[1] = next_d[2];
            next_d[2] = tmp;
        }
        if next_hi[0] - next_lo[0] < next_hi[1] - next_lo[1] {
            let tmp = next_lo[0];
            next_lo[0] = next_lo[1];
            next_lo[1] = tmp;
            let tmp = next_hi[0];
            next_hi[0] = next_hi[1];
            next_hi[1] = tmp;
            let tmp = next_d[0];
            next_d[0] = next_d[1];
            next_d[1] = tmp;
        }

        let mut i: usize = 0;
        while i < 3 {
            stack_lo[sp] = next_lo[i];
            stack_hi[sp] = next_hi[i];
            stack_d[sp] = next_d[i];
            sp += 1;
            i += 1;
        }
    }
    return;
}

fn big_freq(ftab: &[u32], b: usize) -> u32 {
    return ftab[(b + 1) << 8] - ftab[b << 8];
}

fn bzip2_main_sort(
    ptr: &mut [u32],
    block: &mut [u8],
    quadrant: &mut [u16],
    ftab: &mut [u32],
    nblock: usize,
    budget: &mut isize,
) {
    let setmask: u32 = 1u32 << 21;
    let clearmask: u32 = !setmask;
    let mut running_order: [usize; 256] = [0; 256];
    let mut big_done: [bool; 256] = [false; 256];
    let mut copy_start: [usize; 256] = [0; 256];
    let mut copy_end: [isize; 256] = [0; 256];

    let mut i: usize = 0;
    while i <= 65536 {
        ftab[i] = 0;
        i += 1;
    }
    let mut j: usize = (block[0] as usize) << 8;
    let mut ii: isize = nblock as isize - 1;
    while ii >= 0 {
        let idx = ii as usize;
        quadrant[idx] = 0;
        j = (j >> 8) | ((block[idx] as usize) << 8);
        ftab[j] += 1;
        ii -= 1;
    }
    let mut oi: usize = 0;
    while oi < BZIP2_N_OVERSHOOT {
        block[nblock + oi] = block[oi];
        quadrant[nblock + oi] = 0;
        oi += 1;
    }
    i = 1;
    while i <= 65536 {
        ftab[i] += ftab[i - 1];
        i += 1;
    }
    let mut s: usize = (block[0] as usize) << 8;
    ii = nblock as isize - 1;
    while ii >= 0 {
        let idx = ii as usize;
        s = (s >> 8) | ((block[idx] as usize) << 8);
        let k = ftab[s] - 1;
        ftab[s] = k;
        ptr[k as usize] = idx as u32;
        ii -= 1;
    }

    i = 0;
    while i < 256 {
        big_done[i] = false;
        running_order[i] = i;
        i += 1;
    }
    {
        let mut h: usize = 1;
        loop {
            h = 3 * h + 1;
            if h > 256 {
                break;
            }
        }
        loop {
            h = h / 3;
            let mut r_i = h;
            while r_i <= 255 {
                let vv = running_order[r_i];
                let mut jj = r_i;
                while big_freq(ftab, running_order[jj - h]) > big_freq(ftab, vv) {
                    running_order[jj] = running_order[jj - h];
                    jj -= h;
                    if jj <= h - 1 {
                        break;
                    }
                }
                running_order[jj] = vv;
                r_i += 1;
            }
            if h == 1 {
                break;
            }
        }
    }

    i = 0;
    while i <= 255 {
        let ss = running_order[i];
        let mut jj: usize = 0;
        while jj <= 255 {
            if jj != ss {
                let sb = (ss << 8) + jj;
                if (ftab[sb] & setmask) == 0 {
                    let lo = (ftab[sb] & clearmask) as usize;
                    let hi = (ftab[sb + 1] & clearmask) as usize;
                    if hi > lo + 1 {
                        bzip2_main_qsort3(
                            ptr,
                            block,
                            quadrant,
                            nblock,
                            lo as isize,
                            hi as isize - 1,
                            BZIP2_N_RADIX as isize,
                            budget,
                        );
                        if *budget < 0 {
                            return;
                        }
                    }
                }
                ftab[sb] |= setmask;
            }
            jj += 1;
        }

        jj = 0;
        while jj <= 255 {
            copy_start[jj] = (ftab[(jj << 8) + ss] & clearmask) as usize;
            copy_end[jj] = (ftab[(jj << 8) + ss + 1] & clearmask) as isize - 1;
            jj += 1;
        }
        let mut j_start = (ftab[ss << 8] & clearmask) as usize;
        while j_start < copy_start[ss] {
            let mut k = ptr[j_start] as isize - 1;
            if k < 0 {
                k += nblock as isize;
            }
            let c1 = block[k as usize] as usize;
            if !big_done[c1] {
                ptr[copy_start[c1]] = k as u32;
                copy_start[c1] += 1;
            }
            j_start += 1;
        }
        let mut j_hi = (ftab[(ss + 1) << 8] & clearmask) as isize - 1;
        while j_hi > copy_end[ss] {
            let mut k = ptr[j_hi as usize] as isize - 1;
            if k < 0 {
                k += nblock as isize;
            }
            let c1 = block[k as usize] as usize;
            if !big_done[c1] {
                ptr[copy_end[c1] as usize] = k as u32;
                copy_end[c1] -= 1;
            }
            j_hi -= 1;
        }

        jj = 0;
        while jj <= 255 {
            ftab[(jj << 8) + ss] |= setmask;
            jj += 1;
        }
        big_done[ss] = true;
        if i < 255 {
            let bb_start = (ftab[ss << 8] & clearmask) as usize;
            let bb_size = (ftab[(ss + 1) << 8] & clearmask) as usize - bb_start;
            let mut shifts: u32 = 0;
            while (bb_size >> shifts) > 65534 {
                shifts += 1;
            }
            let mut jj2: isize = bb_size as isize - 1;
            while jj2 >= 0 {
                let a2update = ptr[bb_start + jj2 as usize] as usize;
                let q_val = (jj2 as usize >> shifts) as u16;
                quadrant[a2update] = q_val;
                if a2update < BZIP2_N_OVERSHOOT {
                    quadrant[a2update + nblock] = q_val;
                }
                jj2 -= 1;
            }
        }
        i += 1;
    }
    return;
}

// --------------------------------------------------------------------------- MTF transform, Huffman code lengths, and bitstream emission. ---------------------------------------------------------------------------

fn bzip2_flush_runs(e: &mut BZip2, z_pend: usize, wr: &mut usize) {
    let mut z = z_pend as isize - 1;
    loop {
        if (z & 1) != 0 {
            e.mtfv[*wr] = BZIP2_RUNB as u16;
            e.mtf_freq[BZIP2_RUNB] += 1;
        } else {
            e.mtfv[*wr] = BZIP2_RUNA as u16;
            e.mtf_freq[BZIP2_RUNA] += 1;
        }
        *wr += 1;
        if z < 2 {
            break;
        }
        z = (z - 2) / 2;
    }
    return;
}

fn bzip2_generate_mtf_values(e: &mut BZip2) {
    e.n_in_use = 0;
    let mut i: usize = 0;
    while i < 256 {
        if e.in_use[i] {
            e.unseq_to_seq[i] = e.n_in_use as u8;
            e.n_in_use += 1;
        }
        i += 1;
    }
    let eob = e.n_in_use + 1;
    i = 0;
    while i <= eob {
        e.mtf_freq[i] = 0;
        i += 1;
    }
    let mut yy: [u8; 256] = [0; 256];
    i = 0;
    while i < e.n_in_use {
        yy[i] = i as u8;
        i += 1;
    }
    let mut wr: usize = 0;
    let mut z_pend: usize = 0;
    let nblock = e.nblock;
    i = 0;
    while i < nblock {
        let mut j = e.ptr[i] as isize - 1;
        if j < 0 {
            j += nblock as isize;
        }
        let ll_i = e.unseq_to_seq[e.block[j as usize] as usize];
        if yy[0] == ll_i {
            z_pend += 1;
            i += 1;
            continue;
        }
        if z_pend > 0 {
            bzip2_flush_runs(e, z_pend, &mut wr);
            z_pend = 0;
        }
        let mut rtmp = yy[1];
        yy[1] = yy[0];
        let mut k: usize = 1;
        while ll_i != rtmp {
            k += 1;
            let rtmp2 = rtmp;
            rtmp = yy[k];
            yy[k] = rtmp2;
        }
        yy[0] = rtmp;
        e.mtfv[wr] = (k + 1) as u16;
        wr += 1;
        e.mtf_freq[k + 1] += 1;
        i += 1;
    }
    if z_pend > 0 {
        bzip2_flush_runs(e, z_pend, &mut wr);
    }
    e.mtfv[wr] = eob as u16;
    wr += 1;
    e.mtf_freq[eob] += 1;
    e.n_mtf = wr;
    return;
}

fn bzip2_downheap(heap: &mut [usize], weight: &[isize], n_heap: usize) {
    let mut zz: usize = 1;
    let tmp = heap[zz];
    loop {
        let mut yy = zz << 1;
        if yy > n_heap {
            break;
        }
        if yy < n_heap && weight[heap[yy + 1]] < weight[heap[yy]] {
            yy += 1;
        }
        if weight[tmp] < weight[heap[yy]] {
            break;
        }
        heap[zz] = heap[yy];
        zz = yy;
    }
    heap[zz] = tmp;
    return;
}

fn bzip2_make_code_lengths(lengths: &mut [u8], freq: &[i32], alpha_size: usize, max_len: usize) {
    let mut heap: [usize; BZIP2_MAX_ALPHA_SIZE + 2] = [0; BZIP2_MAX_ALPHA_SIZE + 2];
    let mut weight: [isize; BZIP2_MAX_ALPHA_SIZE * 2] = [0; BZIP2_MAX_ALPHA_SIZE * 2];
    let mut parent: [isize; BZIP2_MAX_ALPHA_SIZE * 2] = [0; BZIP2_MAX_ALPHA_SIZE * 2];

    let mut i: usize = 0;
    while i < alpha_size {
        let w = if freq[i] == 0 { 1 } else { freq[i] as isize };
        weight[i + 1] = w << 8;
        i += 1;
    }

    loop {
        let mut n_nodes = alpha_size;
        let mut n_heap: usize = 0;
        heap[0] = 0;
        weight[0] = 0;
        parent[0] = -2;

        i = 1;
        while i <= alpha_size {
            parent[i] = -1;
            n_heap += 1;
            heap[n_heap] = i;
            let mut zz = n_heap;
            let tmp = heap[zz];
            while weight[tmp] < weight[heap[zz >> 1]] {
                heap[zz] = heap[zz >> 1];
                zz >>= 1;
            }
            heap[zz] = tmp;
            i += 1;
        }

        while n_heap > 1 {
            let n1 = heap[1];
            heap[1] = heap[n_heap];
            n_heap -= 1;
            bzip2_downheap(&mut heap, &weight, n_heap);
            let n2 = heap[1];
            heap[1] = heap[n_heap];
            n_heap -= 1;
            bzip2_downheap(&mut heap, &weight, n_heap);

            n_nodes += 1;
            parent[n1] = n_nodes as isize;
            parent[n2] = n_nodes as isize;
            let w1 = weight[n1];
            let w2 = weight[n2];
            let merged = ((w1 & !0xff) + (w2 & !0xff)) | (1 + ((w1 & 0xff).max(w2 & 0xff)));
            weight[n_nodes] = merged;
            parent[n_nodes] = -1;

            n_heap += 1;
            heap[n_heap] = n_nodes;
            let mut zz = n_heap;
            let tmp = heap[zz];
            while weight[tmp] < weight[heap[zz >> 1]] {
                heap[zz] = heap[zz >> 1];
                zz >>= 1;
            }
            heap[zz] = tmp;
        }

        let mut too_long = false;
        i = 1;
        while i <= alpha_size {
            let mut j: usize = 0;
            let mut k = i as isize;
            while parent[k as usize] >= 0 {
                k = parent[k as usize];
                j += 1;
            }
            lengths[i - 1] = j as u8;
            if j > max_len {
                too_long = true;
            }
            i += 1;
        }
        if !too_long {
            break;
        }

        i = 1;
        while i <= alpha_size {
            let mut j = weight[i] >> 8;
            j = 1 + j / 2;
            weight[i] = j << 8;
            i += 1;
        }
    }
    return;
}

fn bzip2_send_mtf_values(e: &mut BZip2, bw: &mut Bit_Writer<'_>) {
    let alpha_size = e.n_in_use + 2;
    let mut t: usize = 0;
    while t < BZIP2_MAX_GROUPS {
        let mut v: usize = 0;
        while v < alpha_size {
            e.lengths[t][v] = BZIP2_GREATER_ICOST;
            v += 1;
        }
        t += 1;
    }

    let n_mtf = e.n_mtf;
    let n_groups: usize;
    if n_mtf < 200 {
        n_groups = 2;
    } else if n_mtf < 600 {
        n_groups = 3;
    } else if n_mtf < 1200 {
        n_groups = 4;
    } else if n_mtf < 2400 {
        n_groups = 5;
    } else {
        n_groups = 6;
    }

    {
        let mut n_part = n_groups as isize;
        let mut rem_f = n_mtf as isize;
        let mut gs: isize = 0;
        while n_part > 0 {
            let t_freq = rem_f / n_part;
            let mut ge = gs - 1;
            let mut a_freq: isize = 0;
            while a_freq < t_freq && ge < alpha_size as isize - 1 {
                ge += 1;
                a_freq += e.mtf_freq[ge as usize] as isize;
            }
            if ge > gs
                && n_part != n_groups as isize
                && n_part != 1
                && (n_groups as isize - n_part) % 2 == 1
            {
                a_freq -= e.mtf_freq[ge as usize] as isize;
                ge -= 1;
            }
            let mut v: usize = 0;
            while v < alpha_size {
                e.lengths[n_part as usize - 1][v] = if v as isize >= gs && v as isize <= ge {
                    BZIP2_LESSER_ICOST
                } else {
                    BZIP2_GREATER_ICOST
                };
                v += 1;
            }
            n_part -= 1;
            gs = ge + 1;
            rem_f -= a_freq;
        }
    }

    let mut n_selectors: usize = 0;
    let mut cost: [u16; BZIP2_MAX_GROUPS] = [0; BZIP2_MAX_GROUPS];
    let mut iter: usize = 0;
    while iter < BZIP2_N_ITERS {
        t = 0;
        while t < n_groups {
            let mut v: usize = 0;
            while v < alpha_size {
                e.rfreq[t][v] = 0;
                v += 1;
            }
            t += 1;
        }
        if n_groups == 6 {
            let mut v: usize = 0;
            while v < alpha_size {
                e.len_pack[v][0] = ((e.lengths[1][v] as u32) << 16) | e.lengths[0][v] as u32;
                e.len_pack[v][1] = ((e.lengths[3][v] as u32) << 16) | e.lengths[2][v] as u32;
                e.len_pack[v][2] = ((e.lengths[5][v] as u32) << 16) | e.lengths[4][v] as u32;
                v += 1;
            }
        }

        n_selectors = 0;
        let mut gs: usize = 0;
        while gs < n_mtf {
            let ge = (gs + BZIP2_GROUP_SIZE - 1).min(n_mtf - 1);
            if n_groups == 6 && ge - gs + 1 == BZIP2_GROUP_SIZE {
                let mut cost01: u32 = 0;
                let mut cost23: u32 = 0;
                let mut cost45: u32 = 0;
                let mut i = gs;
                while i <= ge {
                    let icv = e.mtfv[i] as usize;
                    cost01 += e.len_pack[icv][0];
                    cost23 += e.len_pack[icv][1];
                    cost45 += e.len_pack[icv][2];
                    i += 1;
                }
                cost[0] = (cost01 & 0xffff) as u16;
                cost[1] = (cost01 >> 16) as u16;
                cost[2] = (cost23 & 0xffff) as u16;
                cost[3] = (cost23 >> 16) as u16;
                cost[4] = (cost45 & 0xffff) as u16;
                cost[5] = (cost45 >> 16) as u16;
            } else {
                cost = [0; BZIP2_MAX_GROUPS];
                let mut i = gs;
                while i <= ge {
                    let icv = e.mtfv[i] as usize;
                    let mut tt: usize = 0;
                    while tt < n_groups {
                        cost[tt] += e.lengths[tt][icv] as u16;
                        tt += 1;
                    }
                    i += 1;
                }
            }
            let mut bc: usize = 999_999_999;
            let mut bt: usize = 0;
            t = 0;
            while t < n_groups {
                let c = cost[t] as usize;
                if c < bc {
                    bc = c;
                    bt = t;
                }
                t += 1;
            }
            e.selector[n_selectors] = bt as u8;
            n_selectors += 1;
            let mut i = gs;
            while i <= ge {
                let icv = e.mtfv[i] as usize;
                e.rfreq[bt][icv] += 1;
                i += 1;
            }
            gs += BZIP2_GROUP_SIZE;
        }

        t = 0;
        while t < n_groups {
            let freq = e.rfreq[t];
            let mut lengths = e.lengths[t];
            bzip2_make_code_lengths(
                &mut lengths[..alpha_size],
                &freq[..alpha_size],
                alpha_size,
                BZIP2_ENCODE_MAX_LEN,
            );
            e.lengths[t] = lengths;
            t += 1;
        }
        iter += 1;
    }

    {
        let mut pos: [u8; BZIP2_MAX_GROUPS] = [0; BZIP2_MAX_GROUPS];
        let mut i: usize = 0;
        while i < n_groups {
            pos[i] = i as u8;
            i += 1;
        }
        i = 0;
        while i < n_selectors {
            let ll_i = e.selector[i];
            let mut j: usize = 0;
            let mut tmp = pos[j];
            while ll_i != tmp {
                j += 1;
                let tmp2 = tmp;
                tmp = pos[j];
                pos[j] = tmp2;
            }
            pos[0] = tmp;
            e.selector_mtf[i] = j as u8;
            i += 1;
        }
    }

    t = 0;
    while t < n_groups {
        let mut min_len: u32 = 32;
        let mut max_len: u32 = 0;
        let mut i: usize = 0;
        while i < alpha_size {
            let l = e.lengths[t][i] as u32;
            if l > max_len {
                max_len = l;
            }
            if l < min_len {
                min_len = l;
            }
            i += 1;
        }
        let mut vec: u32 = 0;
        let mut n = min_len;
        while n <= max_len {
            i = 0;
            while i < alpha_size {
                if e.lengths[t][i] as u32 == n {
                    e.codes[t][i] = vec;
                    vec += 1;
                }
                i += 1;
            }
            vec <<= 1;
            n += 1;
        }
        t += 1;
    }

    {
        let mut in_use16: [bool; 16] = [false; 16];
        let mut i: usize = 0;
        while i < 16 {
            let mut j: usize = 0;
            while j < 16 {
                if e.in_use[i * 16 + j] {
                    in_use16[i] = true;
                }
                j += 1;
            }
            i += 1;
        }
        i = 0;
        while i < 16 {
            bw.put_bits(1, if in_use16[i] { 1 } else { 0 });
            i += 1;
        }
        i = 0;
        while i < 16 {
            if in_use16[i] {
                let mut j: usize = 0;
                while j < 16 {
                    bw.put_bits(1, if e.in_use[i * 16 + j] { 1 } else { 0 });
                    j += 1;
                }
            }
            i += 1;
        }
    }

    bw.put_bits(3, n_groups as u32);
    bw.put_bits(15, n_selectors as u32);
    let mut i: usize = 0;
    while i < n_selectors {
        let mut k: u8 = 0;
        while k < e.selector_mtf[i] {
            bw.put_bits(1, 1);
            k += 1;
        }
        bw.put_bits(1, 0);
        i += 1;
    }

    t = 0;
    while t < n_groups {
        let mut curr = e.lengths[t][0] as i32;
        bw.put_bits(5, curr as u32);
        let mut s: usize = 0;
        while s < alpha_size {
            let target = e.lengths[t][s] as i32;
            while curr < target {
                bw.put_bits(2, 2);
                curr += 1;
            }
            while curr > target {
                bw.put_bits(2, 3);
                curr -= 1;
            }
            bw.put_bits(1, 0);
            s += 1;
        }
        t += 1;
    }

    let mut sel_ctr: usize = 0;
    let mut gs: usize = 0;
    while gs < n_mtf {
        let ge = (gs + BZIP2_GROUP_SIZE - 1).min(n_mtf - 1);
        let sel = e.selector[sel_ctr] as usize;
        let mut idx = gs;
        while idx <= ge {
            let v = e.mtfv[idx] as usize;
            bw.put_bits(e.lengths[sel][v] as u32, e.codes[sel][v]);
            idx += 1;
        }
        sel_ctr += 1;
        gs += BZIP2_GROUP_SIZE;
    }
    return;
}

// --------------------------------------------------------------------------- Streaming writer. ---------------------------------------------------------------------------

/// A streaming bzip2 encoder to a [Write_Stream].
/// Set up with [writer_init]; [writer_write] consumes input and [writer_finish] ends the stream.
pub struct Writer<'w, 'p> {
    w: Option<&'w mut dyn Write_Stream>,
    state: Option<Box<BZip2>>,
    out: Vec<u8>,
    out_pos: usize,
    bits: u64,
    live: u32,
    total: i64,
    done: i64,
    flushed: i64,
    crc: u32,
    combined: u32,
    /// Sticky writer error, if any.
    pub err: Option<Error>,
    progress: Option<&'p mut dyn Progress_Proc>,
    progress_interval: isize,
    carried: u8,
    finished: bool,
    owns_out: bool,
}

impl<'w, 'p> Default for Writer<'w, 'p> {
    fn default() -> Writer<'w, 'p> {
        return Writer {
            w: None,
            state: None,
            out: Vec::new(),
            out_pos: 0,
            bits: 0,
            live: 0,
            total: 0,
            done: 0,
            flushed: 0,
            crc: 0xffff_ffff,
            combined: 0,
            err: None,
            progress: None,
            progress_interval: 0,
            carried: 0,
            finished: false,
            owns_out: false,
        };
    }
}

/// Sets up a `Writer` that compresses to a bzip2 stream on a writer.
pub fn writer_init<'w, 'p>(
    bw: &mut Writer<'w, 'p>,
    w: &'w mut dyn Write_Stream,
    level: Level,
    options: Options<'p>,
) -> Result<(), Error> {
    let result = writer_init_inner(bw, w, level, options);
    match result {
        Err(err) => {
            bw.err = Some(err);
        }
        Ok(()) => {}
    }
    return result;
}

fn writer_init_inner<'w, 'p>(
    bw: &mut Writer<'w, 'p>,
    w: &'w mut dyn Write_Stream,
    level: Level,
    options: Options<'p>,
) -> Result<(), Error> {
    *bw = Writer::default();
    let max_output_size = options.max_output_size;
    let max_memory_raw = options.max_memory;
    let chunk_size = options.chunk_size;
    let progress_interval_value = options.progress_interval;
    let buffer_len = match &options.buffer {
        Some(buffer) => Some(buffer.len()),
        None => None,
    };
    bw.progress_interval = progress_interval_value;
    bw.crc = 0xffff_ffff;
    if level < Level::Level_1
        || level > Level::Level_9
        || max_output_size < 0
        || max_memory_raw < 0
        || chunk_size < 0
        || progress_interval_value < 0
    {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    let out_size = writer_buffer_size(level);
    if out_size < 0 {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    let max_memory = if max_memory_raw == 0 {
        COMPRESS_MEMORY_MAX
    } else {
        max_memory_raw
    };
    let mut memory = BZIP2_STATE_SIZE as isize;
    let has_buffer = match buffer_len {
        Some(_) => true,
        None => false,
    };
    if has_buffer {
        let blen = match buffer_len {
            Some(n) => n as isize,
            None => 0,
        };
        if blen < out_size {
            return Err(Error::General(General_Error::Incompatible_Options));
        }
        bw.out = vec![0; blen as usize];
        bw.owns_out = false;
    } else {
        memory += out_size;
    }
    if memory > max_memory {
        return Err(Error::General(General_Error::Memory_Limit_Exceeded));
    }
    let mut state = Box::new(BZip2::new());
    if !has_buffer {
        bw.out = vec![0; out_size as usize];
        bw.owns_out = true;
    }
    state.nblock_max = bzip2_level_block(level);
    state.nblock = 0;
    state.in_use = [false; 256];
    bzip2_begin_state(&mut state);
    {
        let mut bit_writer = Bit_Writer::new(&mut bw.out);
        bzip2_put_header(&mut bit_writer, level);
        bw.out_pos = bit_writer.out_pos;
        bw.bits = bit_writer.bits;
        bw.live = bit_writer.live;
    }
    bw.state = Some(state);
    bw.w = Some(w);
    bw.progress = options.progress;
    bw.total = 0;
    bw.done = 0;
    bw.flushed = 0;
    bw.combined = 0;
    bw.carried = 0;
    bw.finished = false;
    return Ok(());
}

fn bzip2_writer_crc(bw: &mut Writer<'_, '_>, p: &[u8], start: i64, target: i64) {
    if bw.done < start {
        let mut run: [u8; 255] = [0; 255];
        let k = (target.min(start) - bw.done) as usize;
        let mut i: usize = 0;
        while i < k {
            run[i] = bw.carried;
            i += 1;
        }
        bw.crc = bzip2_crc(bw.crc, &run[..k]);
        bw.done += k as i64;
    }
    if target > bw.done {
        let from = (bw.done - start) as usize;
        let to = (target - start) as usize;
        bw.crc = bzip2_crc(bw.crc, &p[from..to]);
        bw.done = target;
    }
    return;
}

fn bzip2_writer_block(bw: &mut Writer<'_, '_>) -> Result<(), Error> {
    let block_crc = !bw.crc;
    bw.crc = 0xffff_ffff;
    bw.combined = bw.combined.rotate_left(1) ^ block_crc;
    let out_pos = bw.out_pos;
    let bits = bw.bits;
    let live = bw.live;
    {
        let state = match &mut bw.state {
            Some(s) => s,
            None => {
                return Err(Error::General(General_Error::Incompatible_Options));
            }
        };
        let mut bit_writer = Bit_Writer {
            out: &mut bw.out,
            out_pos,
            bits,
            live,
        };
        bzip2_encode_block(state, &mut bit_writer, block_crc);
        bw.out_pos = bit_writer.out_pos;
        bw.bits = bit_writer.bits;
        bw.live = bit_writer.live;
    }
    match &mut bw.state {
        Some(state) => {
            state.nblock = 0;
            state.in_use = [false; 256];
        }
        None => {}
    }
    return bzip2_writer_flush(bw);
}

fn bzip2_writer_flush(bw: &mut Writer<'_, '_>) -> Result<(), Error> {
    if bw.out_pos > 0 {
        let out_len = bw.out_pos;
        let w = match &mut bw.w {
            Some(w) => w,
            None => {
                return Err(Error::General(General_Error::Incompatible_Options));
            }
        };
        match write_full(&mut **w, &bw.out[..out_len]) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        bw.flushed += out_len as i64;
        bw.out_pos = 0;
    }
    return Ok(());
}

/// Compresses data into a `Writer`, writing each block out as it fills.
pub fn writer_write(bw: &mut Writer<'_, '_>, p: &[u8]) -> Result<usize, Error> {
    if let Some(err) = bw.err {
        return Err(err);
    }
    if bw.finished {
        return Err(Error::IO(IO_Error::Closed));
    }
    let start = bw.total;
    let mut i: usize = 0;
    while i < p.len() {
        let full = match &bw.state {
            Some(s) => s.nblock >= s.nblock_max as usize,
            None => {
                return Err(Error::General(General_Error::Incompatible_Options));
            }
        };
        if full {
            let in_len = match &bw.state {
                Some(s) => s.in_len,
                None => 0,
            };
            let target = start + i as i64 - in_len as i64;
            bzip2_writer_crc(bw, p, start, target);
            match bzip2_writer_block(bw) {
                Ok(()) => {}
                Err(err) => {
                    bw.err = Some(err);
                    return Err(err);
                }
            }
            let flushed = bw.flushed;
            let in_pos = start + i as i64;
            match report_progress(&mut bw.progress, in_pos, flushed, -1, -1) {
                Ok(()) => {}
                Err(err) => {
                    bw.err = Some(err);
                    return Err(err);
                }
            }
        }
        let c = p[i];
        match &mut bw.state {
            Some(s) => bzip2_add_char(s, c),
            None => {}
        }
        i += 1;
    }
    bw.total += p.len() as i64;
    let in_len = match &bw.state {
        Some(s) => s.in_len,
        None => 0,
    };
    bzip2_writer_crc(bw, p, start, bw.total - in_len as i64);
    if let Some(s) = &bw.state {
        if s.in_ch < 256 {
            bw.carried = s.in_ch as u8;
        }
    }
    return Ok(p.len());
}

/// Compresses what a `Writer` still holds and ends the stream.
pub fn writer_finish(bw: &mut Writer<'_, '_>) -> Result<(), Error> {
    if let Some(err) = bw.err {
        return Err(err);
    }
    if bw.finished {
        return Ok(());
    }
    {
        let state = match &mut bw.state {
            Some(s) => s,
            None => {
                let err = Error::General(General_Error::Incompatible_Options);
                bw.err = Some(err);
                return Err(err);
            }
        };
        if state.in_ch < 256 {
            bzip2_add_run(state);
            state.in_ch = 256;
            state.in_len = 0;
        }
    }
    let total = bw.total;
    bzip2_writer_crc(bw, &[], total, total);
    let nblock = match &bw.state {
        Some(s) => s.nblock,
        None => 0,
    };
    if nblock > 0 {
        match bzip2_writer_block(bw) {
            Ok(()) => {}
            Err(err) => {
                bw.err = Some(err);
                return Err(err);
            }
        }
    }
    {
        let combined = bw.combined;
        let out_pos = bw.out_pos;
        let bits = bw.bits;
        let live = bw.live;
        let mut bit_writer = Bit_Writer {
            out: &mut bw.out,
            out_pos,
            bits,
            live,
        };
        bit_writer.end(combined);
        bw.out_pos = bit_writer.out_pos;
        bw.bits = bit_writer.bits;
        bw.live = bit_writer.live;
    }
    match bzip2_writer_flush(bw) {
        Ok(()) => {}
        Err(err) => {
            bw.err = Some(err);
            return Err(err);
        }
    }
    bw.finished = true;
    let flushed = bw.flushed;
    let total = bw.total;
    match report_progress(&mut bw.progress, total, flushed, -1, -1) {
        Ok(()) => {}
        Err(err) => {
            bw.err = Some(err);
            return Err(err);
        }
    }
    return Ok(());
}

/// Frees a `Writer`'s state and block buffer without finishing it.
pub fn writer_destroy<'w, 'p>(bw: &mut Writer<'w, 'p>) {
    bw.state = None;
    bw.out = Vec::new();
    bw.w = None;
    bw.progress = None;
    bw.owns_out = false;
    bw.finished = false;
    return;
}
