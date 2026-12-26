//! BZip2 decompression.

use crate::deps::bzip2::common::*;
use crate::deps::bzip2::compress::{BLOCK_MAGIC, END_MAGIC};
use crate::deps::bzip2::tables::BZIP2_RAND_TABLE;

const BZIP2_BLOCK_UNIT: isize = 100_000;
const BZIP2_INTERLEAVE: usize = 4;
const BZIP2_DECODER_SIZE: usize = 35_936;
const BZIP2_STREAM_OVERHEAD: isize = 4 + 6 + 4;
const BZIP2_RUNB: usize = 1;
const BZIP2_RUN_MAX: isize = 2 * 1024 * 1024;
const BZIP2_MIN_GROUPS: isize = 2;
const BZIP2_MAX_GROUPS: usize = 6;
const BZIP2_GROUP_SIZE: usize = 50;
const BZIP2_MAX_ALPHA_SIZE: usize = 258;
const BZIP2_MAX_CODE_LEN: usize = 20;
const BZIP2_MAX_SELECTORS: usize = 2 + 900_000 / BZIP2_GROUP_SIZE;
const BZIP2_FAST_BITS: u32 = 10;
const CHUNK_SIZE: isize = 256 * 1024;

fn gen_err(e: General_Error) -> Error {
    return Error::General(e);
}

fn bz_err(e: BZip2_Error) -> Error {
    return Error::BZip2(e);
}

fn bzip2_decompress_bound(input_size: isize) -> isize {
    let mut payload = input_size - BZIP2_STREAM_OVERHEAD;
    if payload < 0 {
        payload = 0;
    }
    if payload > isize::MAX / BZIP2_EXPANSION_MAX {
        return isize::MAX;
    }
    return BZIP2_EXPANSION_MAX * payload;
}

fn bzip2_grow(output: &mut Vec<u8>, need: usize, limit: isize) -> Result<(), Error> {
    if need > limit as usize {
        return Err(gen_err(General_Error::Output_Too_Short));
    }
    if need > output.capacity() {
        let new_cap = output_grow_capacity(output.capacity() as isize, need as isize, limit);
        if new_cap < need as isize {
            return Err(gen_err(General_Error::Output_Too_Short));
        }
        output.reserve_exact(new_cap as usize - output.len());
    }
    let cap = output.capacity();
    if output.len() < cap {
        output.resize(cap, 0);
    }
    return Ok(());
}

fn bzip2_overflow(
    output: &mut Vec<u8>,
    pos: usize,
    limit: usize,
    c: u8,
    grow_err: Error,
) -> (usize, Result<(), Error>) {
    if grow_err != gen_err(General_Error::Output_Too_Short) || pos >= limit {
        return (pos, Err(grow_err));
    }
    match bzip2_grow(output, limit, limit as isize) {
        Ok(()) => {}
        Err(err) => return (pos, Err(err)),
    }
    let mut i = pos;
    while i < limit {
        output[i] = c;
        i += 1;
    }
    return (limit, Err(gen_err(General_Error::Output_Too_Short)));
}

// --------------------------------------------------------------------------- Bit reader over a Context window. ---------------------------------------------------------------------------

struct BZip2_Bit_Reader<'a, 'b> {
    z: &'a mut Context<'b>,
    is_stream: bool,
    pos: usize,
    bits: u64,
    count: u32,
    consumed: i64,
    eof: bool,
    input_err: Option<IO_Error>,
    data_len: usize,
}

impl<'a, 'b> BZip2_Bit_Reader<'a, 'b> {
    fn new(z: &'a mut Context<'b>, is_stream: bool) -> BZip2_Bit_Reader<'a, 'b> {
        let data_len = window(z).len();
        return BZip2_Bit_Reader {
            z,
            is_stream,
            pos: 0,
            bits: 0,
            count: 0,
            consumed: 0,
            eof: false,
            input_err: None,
            data_len,
        };
    }
}

fn br_window_len(br: &BZip2_Bit_Reader<'_, '_>) -> usize {
    return br.data_len;
}

fn br_context_window_len(br: &BZip2_Bit_Reader<'_, '_>) -> usize {
    return window(br.z).len();
}

fn br_byte(br: &BZip2_Bit_Reader<'_, '_>, pos: usize) -> Option<u8> {
    let w = window(br.z);
    return match w.get(pos) {
        Some(b) => Some(*b),
        None => None,
    };
}

fn br_load_u64_be(br: &BZip2_Bit_Reader<'_, '_>, pos: usize) -> u64 {
    let w = window(br.z);
    return u64::from_be_bytes([
        w[pos],
        w[pos + 1],
        w[pos + 2],
        w[pos + 3],
        w[pos + 4],
        w[pos + 5],
        w[pos + 6],
        w[pos + 7],
    ]);
}

fn bzip2_fill(br: &mut BZip2_Bit_Reader<'_, '_>, need: usize) {
    br.consumed += br.pos as i64;
    let take = br.pos.min(br_context_window_len(br));
    consume(br.z, take);
    match refill_window(br.z, need) {
        Ok(()) => {}
        Err(err) => {
            br.eof = true;
            if err != IO_Error::EOF
                && err != IO_Error::Unexpected_EOF
                && err != IO_Error::Short_Buffer
            {
                br.input_err = Some(err);
            }
        }
    }
    br.data_len = br_context_window_len(br);
    br.pos = 0;
    return;
}

fn bzip2_refill(br: &mut BZip2_Bit_Reader<'_, '_>) {
    if br.pos + 8 <= br_window_len(br) {
        let v = br_load_u64_be(br, br.pos);
        br.bits |= v >> br.count;
        br.pos += ((63 - br.count) >> 3) as usize;
        br.count |= 56;
        return;
    }
    bzip2_refill_slow(br);
    return;
}

fn bzip2_refill_slow(br: &mut BZip2_Bit_Reader<'_, '_>) {
    if br.is_stream && !br.eof && br.pos <= br_window_len(br) {
        bzip2_fill(br, 8);
        if br.pos + 8 <= br_window_len(br) {
            bzip2_refill(br);
            return;
        }
    }
    while br.count <= 56 {
        let mut b: u64 = 0;
        if br.pos < br_window_len(br) {
            match br_byte(br, br.pos) {
                Some(v) => {
                    b = v as u64;
                }
                None => {}
            }
        }
        br.bits |= b << (56 - br.count);
        br.pos += 1;
        br.count += 8;
    }
    return;
}

fn bzip2_bits(br: &mut BZip2_Bit_Reader<'_, '_>, n: u32) -> u32 {
    if n == 0 {
        return 0;
    }
    if br.count < n {
        bzip2_refill(br);
    }
    let v = (br.bits >> (64 - n)) as u32;
    br.bits <<= n;
    br.count -= n;
    return v;
}

fn bzip2_bytes_in(br: &BZip2_Bit_Reader<'_, '_>) -> i64 {
    let len = br_window_len(br) as isize;
    let a = br.pos as isize - (br.count >> 3) as isize;
    let m = a.min(len);
    return br.consumed + m as i64;
}

fn bzip2_check_overrun(br: &BZip2_Bit_Reader<'_, '_>) -> Result<(), Error> {
    let len = br_window_len(br) as isize;
    if br.pos as isize * 8 - br.count as isize > len * 8 {
        match br.input_err {
            Some(err) => return Err(Error::IO(err)),
            None => {}
        }
        return Err(gen_err(General_Error::Stream_Too_Short));
    }
    return Ok(());
}

fn bzip2_stream_header(
    br: &mut BZip2_Bit_Reader<'_, '_>,
    streams: isize,
) -> Result<(usize, bool), Error> {
    if br.is_stream && !br.eof && br_window_len(br).saturating_sub(br.pos) < 4 {
        bzip2_fill(br, 4);
    }
    match br.input_err {
        Some(err) => return Err(Error::IO(err)),
        None => {}
    }
    let avail = br_window_len(br).saturating_sub(br.pos);
    let mut header: [u8; 4] = [0; 4];
    let mut got: usize = 0;
    while got < 4 && got < avail {
        match br_byte(br, br.pos + got) {
            Some(b) => header[got] = b,
            None => break,
        }
        got += 1;
    }
    let valid = got == 4
        && header[0] == b'B'
        && header[1] == b'Z'
        && header[2] == b'h'
        && header[3] >= b'1'
        && header[3] <= b'9';
    if !valid {
        if streams > 0 {
            return Ok((0, true));
        }
        if got < 4 {
            return Err(gen_err(General_Error::Stream_Too_Short));
        }
        return Err(bz_err(BZip2_Error::Invalid_Magic));
    }
    br.pos += 4;
    br.bits = 0;
    br.count = 0;
    let nblock_max = (header[3] - b'0') as usize * BZIP2_BLOCK_UNIT as usize;
    return Ok((nblock_max, false));
}

fn bzip2_stream_end(br: &mut BZip2_Bit_Reader<'_, '_>) -> Result<(), Error> {
    let mut next = br.pos as isize - (br.count / 8) as isize;
    br.bits = 0;
    br.count = 0;
    if next < 0 {
        if !rewind(br.z, -next) {
            return Err(gen_err(General_Error::Stream_Too_Short));
        }
        br.consumed += next as i64;
        next = 0;
    }
    br.pos = next as usize;
    return Ok(());
}

// --------------------------------------------------------------------------- Huffman tables and block decoding. ---------------------------------------------------------------------------

struct BZip2_Huffman {
    fast: [u16; 1 << BZIP2_FAST_BITS],
    limit: [u32; BZIP2_MAX_CODE_LEN + 1],
    delta: [i32; BZIP2_MAX_CODE_LEN + 1],
    symbols: [u16; BZIP2_MAX_ALPHA_SIZE],
}

impl Default for BZip2_Huffman {
    fn default() -> BZip2_Huffman {
        return BZip2_Huffman {
            fast: [0; 1 << BZIP2_FAST_BITS],
            limit: [0; BZIP2_MAX_CODE_LEN + 1],
            delta: [0; BZIP2_MAX_CODE_LEN + 1],
            symbols: [0; BZIP2_MAX_ALPHA_SIZE],
        };
    }
}

struct BZip2_Decoder {
    tables: Vec<BZip2_Huffman>,
    selectors: [u8; BZIP2_MAX_SELECTORS],
    lengths: [u8; BZIP2_MAX_ALPHA_SIZE],
    mtf: [u8; 256],
    counts: [u32; 256],
}

impl Default for BZip2_Decoder {
    fn default() -> BZip2_Decoder {
        let mut tables: Vec<BZip2_Huffman> = Vec::with_capacity(BZIP2_MAX_GROUPS);
        let mut i: usize = 0;
        while i < BZIP2_MAX_GROUPS {
            tables.push(BZip2_Huffman::default());
            i += 1;
        }
        return BZip2_Decoder {
            tables,
            selectors: [0; BZIP2_MAX_SELECTORS],
            lengths: [0; BZIP2_MAX_ALPHA_SIZE],
            mtf: [0; 256],
            counts: [0; 256],
        };
    }
}

fn bzip2_build_table(h: &mut BZip2_Huffman, lengths: &[u8]) -> Result<(), Error> {
    let mut count: [u32; BZIP2_MAX_CODE_LEN + 1] = [0; BZIP2_MAX_CODE_LEN + 1];
    let mut offset: [u32; BZIP2_MAX_CODE_LEN + 2] = [0; BZIP2_MAX_CODE_LEN + 2];
    offset[1] = 0;
    let mut i: usize = 0;
    while i < lengths.len() {
        let l = lengths[i] as usize;
        if l > BZIP2_MAX_CODE_LEN {
            return Err(bz_err(BZip2_Error::Invalid_Code_Length));
        }
        count[l] += 1;
        i += 1;
    }
    let mut left: i32 = 1;
    let mut l: usize = 1;
    while l <= BZIP2_MAX_CODE_LEN {
        left <<= 1;
        left -= count[l] as i32;
        if left < 0 {
            return Err(bz_err(BZip2_Error::Invalid_Huffman_Code));
        }
        l += 1;
    }
    l = 1;
    while l <= BZIP2_MAX_CODE_LEN {
        offset[l + 1] = offset[l] + count[l];
        l += 1;
    }
    let mut next = offset;
    i = 0;
    while i < lengths.len() {
        let ll = lengths[i] as usize;
        if ll == 0 {
            // A zero length symbol is invalid; the decoder validates lengths before building, but keep the table write safe.
            return Err(bz_err(BZip2_Error::Invalid_Code_Length));
        }
        h.symbols[next[ll] as usize] = i as u16;
        next[ll] += 1;
        i += 1;
    }
    h.fast = [0; 1 << BZIP2_FAST_BITS];
    let mut code: u32 = 0;
    l = 1;
    while l <= BZIP2_MAX_CODE_LEN {
        h.limit[l] = code + count[l];
        h.delta[l] = offset[l] as i32 - code as i32;
        if l <= BZIP2_FAST_BITS as usize {
            let fill = 1u32 << (BZIP2_FAST_BITS as usize - l);
            let mut k: u32 = 0;
            while k < count[l] {
                let entry = (h.symbols[(offset[l] + k) as usize] << 5) | l as u16;
                let first = (code + k) << (BZIP2_FAST_BITS as usize - l);
                let mut f = first;
                while f < first + fill {
                    h.fast[f as usize] = entry;
                    f += 1;
                }
                k += 1;
            }
        }
        code = (code + count[l]) << 1;
        l += 1;
    }
    return Ok(());
}

fn bzip2_decode_symbol(br: &mut BZip2_Bit_Reader<'_, '_>, h: &BZip2_Huffman) -> Result<u32, Error> {
    if br.count < BZIP2_MAX_CODE_LEN as u32 {
        bzip2_refill(br);
    }
    let entry = h.fast[(br.bits >> (64 - BZIP2_FAST_BITS as u32)) as usize];
    if entry != 0 {
        let n = (entry & 31) as u32;
        br.bits <<= n;
        br.count -= n;
        return Ok((entry >> 5) as u32);
    }
    let mut l: u32 = BZIP2_FAST_BITS + 1;
    while l <= BZIP2_MAX_CODE_LEN as u32 {
        let code = (br.bits >> (64 - l)) as u32;
        if code < h.limit[l as usize] {
            br.bits <<= l;
            br.count -= l;
            let idx = (code as i32 + h.delta[l as usize]) as usize;
            return Ok(h.symbols[idx] as u32);
        }
        l += 1;
    }
    return Err(bz_err(BZip2_Error::Invalid_Huffman_Code));
}

fn bz_next_symbol(
    d: &BZip2_Decoder,
    br: &mut BZip2_Bit_Reader<'_, '_>,
    table: &mut usize,
    group_no: &mut isize,
    group_pos: &mut isize,
    n_selectors: isize,
) -> Result<u32, Error> {
    if *group_pos == 0 {
        *group_no += 1;
        if *group_no >= n_selectors {
            return Err(bz_err(BZip2_Error::Selectors_Exhausted));
        }
        *group_pos = BZIP2_GROUP_SIZE as isize;
        *table = d.selectors[*group_no as usize] as usize;
    }
    *group_pos -= 1;
    return bzip2_decode_symbol(br, &d.tables[*table]);
}

fn bzip2_decode_block(
    d: &mut BZip2_Decoder,
    br: &mut BZip2_Bit_Reader<'_, '_>,
    tt: &mut [u32],
) -> Result<(usize, usize, bool), Error> {
    let randomised = bzip2_bits(br, 1) == 1;
    let orig_ptr = bzip2_bits(br, 24) as usize;

    let mut n_in_use: usize = 0;
    let used = bzip2_bits(br, 16);
    let mut i: usize = 0;
    while i < 16 {
        if (used & (0x8000 >> i)) != 0 {
            let bitmap = bzip2_bits(br, 16);
            let mut j: usize = 0;
            while j < 16 {
                if (bitmap & (0x8000 >> j)) != 0 {
                    d.mtf[n_in_use] = (i * 16 + j) as u8;
                    n_in_use += 1;
                }
                j += 1;
            }
        }
        i += 1;
    }
    if n_in_use == 0 {
        return Err(bz_err(BZip2_Error::No_Symbols_In_Use));
    }
    let alpha_size = n_in_use + 2;

    let n_groups = bzip2_bits(br, 3) as isize;
    if n_groups < BZIP2_MIN_GROUPS || n_groups > BZIP2_MAX_GROUPS as isize {
        return Err(bz_err(BZip2_Error::Invalid_Group_Count));
    }
    let mut n_selectors = bzip2_bits(br, 15) as isize;
    if n_selectors < 1 {
        return Err(bz_err(BZip2_Error::Invalid_Selector_Count));
    }

    let mut group_mtf: [u8; BZIP2_MAX_GROUPS] = [0, 1, 2, 3, 4, 5];
    let mut sel_i: usize = 0;
    while (sel_i as isize) < n_selectors {
        let mut j: usize = 0;
        while bzip2_bits(br, 1) == 1 {
            j += 1;
            if j as isize >= n_groups {
                return Err(bz_err(BZip2_Error::Invalid_Selector));
            }
        }
        if sel_i < BZIP2_MAX_SELECTORS {
            let v = group_mtf[j];
            let mut k = j;
            while k > 0 {
                group_mtf[k] = group_mtf[k - 1];
                k -= 1;
            }
            group_mtf[0] = v;
            d.selectors[sel_i] = v;
        }
        sel_i += 1;
    }
    if n_selectors > BZIP2_MAX_SELECTORS as isize {
        n_selectors = BZIP2_MAX_SELECTORS as isize;
    }
    bzip2_check_overrun(br)?;

    let mut t: usize = 0;
    while t < n_groups as usize {
        let mut curr = bzip2_bits(br, 5) as i32;
        let mut s: usize = 0;
        while s < alpha_size {
            loop {
                if curr < 1 || curr > BZIP2_MAX_CODE_LEN as i32 {
                    return Err(bz_err(BZip2_Error::Invalid_Code_Length));
                }
                if bzip2_bits(br, 1) == 0 {
                    break;
                }
                if bzip2_bits(br, 1) == 0 {
                    curr += 1;
                } else {
                    curr -= 1;
                }
            }
            d.lengths[s] = curr as u8;
            s += 1;
        }
        let lengths_slice = d.lengths[..alpha_size].to_vec();
        bzip2_build_table(&mut d.tables[t], &lengths_slice)?;
        t += 1;
    }
    bzip2_check_overrun(br)?;

    d.counts = [0; 256];
    let eob = (alpha_size - 1) as u32;
    let nblock_max = tt.len();
    let mut nblock: usize = 0;
    let mut group_no: isize = -1;
    let mut group_pos: isize = 0;
    let mut table_index: usize = 0;
    let mut sym = bz_next_symbol(
        d,
        br,
        &mut table_index,
        &mut group_no,
        &mut group_pos,
        n_selectors,
    )?;
    while sym != eob {
        if sym <= BZIP2_RUNB as u32 {
            let mut run: usize = 0;
            let mut n: usize = 1;
            while sym <= BZIP2_RUNB as u32 {
                if n as isize >= BZIP2_RUN_MAX {
                    return Err(bz_err(BZip2_Error::Run_Too_Long));
                }
                run += (sym as usize + 1) * n;
                n <<= 1;
                sym = bz_next_symbol(
                    d,
                    br,
                    &mut table_index,
                    &mut group_no,
                    &mut group_pos,
                    n_selectors,
                )?;
            }
            if run > nblock_max - nblock {
                return Err(bz_err(BZip2_Error::Block_Too_Large));
            }
            let uc = d.mtf[0];
            d.counts[uc as usize] += run as u32;
            let mut k = nblock;
            while k < nblock + run {
                tt[k] = uc as u32;
                k += 1;
            }
            nblock += run;
            continue;
        }
        if nblock >= nblock_max {
            return Err(bz_err(BZip2_Error::Block_Too_Large));
        }
        let nn = (sym - 1) as usize;
        let uc = d.mtf[nn];
        let mut k = nn;
        while k > 0 {
            d.mtf[k] = d.mtf[k - 1];
            k -= 1;
        }
        d.mtf[0] = uc;
        d.counts[uc as usize] += 1;
        tt[nblock] = uc as u32;
        nblock += 1;
        sym = bz_next_symbol(
            d,
            br,
            &mut table_index,
            &mut group_no,
            &mut group_pos,
            n_selectors,
        )?;
    }
    bzip2_check_overrun(br)?;

    if orig_ptr >= nblock {
        return Err(bz_err(BZip2_Error::Invalid_Original_Pointer));
    }
    let mut cftab: [u32; 256] = [0; 256];
    let mut sum: u32 = 0;
    let mut c: usize = 0;
    while c < 256 {
        cftab[c] = sum;
        sum = sum.wrapping_add(d.counts[c]);
        c += 1;
    }
    i = 0;
    while i < nblock {
        let uc = (tt[i] & 0xff) as usize;
        tt[cftab[uc] as usize] |= (i as u32) << 8;
        cftab[uc] += 1;
        i += 1;
    }
    return Ok((nblock, orig_ptr, randomised));
}

// --------------------------------------------------------------------------- Block output and the one-shot decoder. ---------------------------------------------------------------------------

struct BZip2_Pending {
    nblock: usize,
    orig_ptr: usize,
    crc: u32,
}

impl Default for BZip2_Pending {
    fn default() -> BZip2_Pending {
        return BZip2_Pending {
            nblock: 0,
            orig_ptr: 0,
            crc: 0,
        };
    }
}

fn bzip2_emit_block(
    output: &mut Vec<u8>,
    written: usize,
    limit: usize,
    tt: &[u32],
    orig_ptr: usize,
    randomised: bool,
) -> (usize, Result<(), Error>) {
    let mut pos = written;
    let mut t = tt[orig_ptr] >> 8;
    let mut prev: u32 = 256;
    let mut run: usize = 0;
    let mut r_to_go: isize = 0;
    let mut r_pos: usize = 0;
    let mut i: usize = 0;
    while i < tt.len() {
        t = tt[t as usize];
        let mut c = (t & 0xff) as u8;
        t >>= 8;
        i += 1;
        if randomised {
            if r_to_go == 0 {
                r_to_go = BZIP2_RAND_TABLE[r_pos] as isize;
                r_pos = (r_pos + 1) & 511;
            }
            r_to_go -= 1;
            if r_to_go == 1 {
                c ^= 1;
            }
        }
        if pos >= output.len() {
            match bzip2_grow(output, pos + 1, limit as isize) {
                Ok(()) => {}
                Err(err) => return (pos, Err(err)),
            }
        }
        output[pos] = c;
        pos += 1;

        if c as u32 != prev {
            prev = c as u32;
            run = 1;
            continue;
        }
        run += 1;
        if run < 4 {
            continue;
        }
        if i == tt.len() {
            break;
        }
        t = tt[t as usize];
        let mut n = (t & 0xff) as isize;
        t >>= 8;
        i += 1;
        if randomised {
            if r_to_go == 0 {
                r_to_go = BZIP2_RAND_TABLE[r_pos] as isize;
                r_pos = (r_pos + 1) & 511;
            }
            r_to_go -= 1;
            if r_to_go == 1 {
                n ^= 1;
            }
        }
        let n_usize = n as usize;
        if pos + n_usize > output.len() {
            match bzip2_grow(output, pos + n_usize, limit as isize) {
                Ok(()) => {}
                Err(err) => {
                    return bzip2_overflow(output, pos, limit, prev as u8, err);
                }
            }
        }
        let mut k = pos;
        while k < pos + n_usize {
            output[k] = prev as u8;
            k += 1;
        }
        pos += n_usize;
        prev = 256;
        run = 0;
    }
    return (pos, Ok(()));
}

fn bzip2_walk(tts: &[Vec<u32>], scratch: &mut [Vec<u8>], pend: &[BZip2_Pending], k_count: usize) {
    let mut t: [u32; 4] = [0; 4];
    let mut n: usize = usize::MAX;
    let mut k: usize = 0;
    while k < k_count {
        t[k] = tts[k][pend[k].orig_ptr] >> 8;
        if pend[k].nblock < n {
            n = pend[k].nblock;
        }
        k += 1;
    }
    let mut i: usize = 0;
    while i < n {
        k = 0;
        while k < k_count {
            let idx = t[k] as usize;
            t[k] = tts[k][idx];
            scratch[k][i] = (t[k] & 0xff) as u8;
            t[k] >>= 8;
            k += 1;
        }
        i += 1;
    }
    k = 0;
    while k < k_count {
        let mut ii = n;
        while ii < pend[k].nblock {
            let idx = t[k] as usize;
            t[k] = tts[k][idx];
            scratch[k][ii] = (t[k] & 0xff) as u8;
            t[k] >>= 8;
            ii += 1;
        }
        k += 1;
    }
    return;
}

fn bzip2_unrle(
    output: &mut Vec<u8>,
    written: usize,
    limit: usize,
    s: &[u8],
) -> (usize, Result<(), Error>) {
    let mut pos = written;
    if pos + s.len() > output.len() {
        let need = if pos + s.len() < limit {
            pos + s.len()
        } else {
            limit
        };
        match bzip2_grow(output, need, limit as isize) {
            Ok(()) => {}
            Err(err) => return (pos, Err(err)),
        }
    }
    let mut i: usize = 0;
    while i < s.len() {
        let c = s[i];
        if i + 3 < s.len() && s[i + 1] == c && s[i + 2] == c && s[i + 3] == c {
            let mut n: usize = 4;
            if i + 4 < s.len() {
                n += s[i + 4] as usize;
            }
            if pos + n > output.len() {
                match bzip2_grow(output, pos + n, limit as isize) {
                    Ok(()) => {}
                    Err(err) => {
                        return bzip2_overflow(output, pos, limit, c, err);
                    }
                }
            }
            let mut k = pos;
            while k < pos + n {
                output[k] = c;
                k += 1;
            }
            pos += n;
            i += 5;
            continue;
        }
        if pos >= output.len() {
            match bzip2_grow(output, pos + 1, limit as isize) {
                Ok(()) => {}
                Err(err) => return (pos, Err(err)),
            }
        }
        output[pos] = c;
        pos += 1;
        i += 1;
    }
    return (pos, Ok(()));
}

fn bzip2_flush(
    output: &mut Vec<u8>,
    written: usize,
    limit: usize,
    tts: &mut [Vec<u32>],
    scratch: &mut [Vec<u8>],
    pend: &[BZip2_Pending],
    combined: &mut u32,
) -> (usize, Result<(), Error>) {
    let mut pos = written;
    match pend.len() {
        0 => return (pos, Ok(())),
        1 => {
            let result = bzip2_emit_block(
                output,
                pos,
                limit,
                &tts[0][..pend[0].nblock],
                pend[0].orig_ptr,
                false,
            );
            pos = result.0;
            match result.1 {
                Ok(()) => {}
                Err(err) => return (pos, Err(err)),
            }
            let block_crc = !bzip2_crc(0xffff_ffff, &output[written..pos]);
            if block_crc != pend[0].crc {
                return (pos, Err(bz_err(BZip2_Error::Block_Checksum_Failed)));
            }
            *combined = combined.rotate_left(1) ^ block_crc;
            return (pos, Ok(()));
        }
        _ => {}
    }

    let mut k: usize = 0;
    while k < pend.len() {
        if scratch[k].len() < pend[k].nblock {
            scratch[k] = vec![0; tts[k].len()];
        }
        k += 1;
    }
    bzip2_walk(tts, scratch, pend, pend.len());

    k = 0;
    while k < pend.len() {
        let start = pos;
        let p = &pend[k];
        let result = bzip2_unrle(output, pos, limit, &scratch[k][..p.nblock]);
        pos = result.0;
        match result.1 {
            Ok(()) => {}
            Err(err) => return (pos, Err(err)),
        }
        let block_crc = !bzip2_crc(0xffff_ffff, &output[start..pos]);
        if block_crc != p.crc {
            return (pos, Err(bz_err(BZip2_Error::Block_Checksum_Failed)));
        }
        *combined = combined.rotate_left(1) ^ block_crc;
        k += 1;
    }
    return (pos, Ok(()));
}

fn bzip2_crc(crc_in: u32, data: &[u8]) -> u32 {
    let mut crc = crc_in;
    let mut i: usize = 0;
    while i < data.len() {
        let idx = ((crc >> 24) ^ data[i] as u32) as usize;
        crc = (crc << 8) ^ crate::deps::bzip2::tables::BZIP2_CRC_TABLE[0][idx];
        i += 1;
    }
    return crc;
}

fn bzip2_decompress_inner(
    output: &mut Vec<u8>,
    z: &mut Context<'_>,
    limit: usize,
    _expected: isize,
    input_size_value: isize,
    memory_limit_value: isize,
    mut progress: Option<&mut dyn Progress_Proc>,
    interval: isize,
    total_out: i64,
    mark_in: isize,
) -> (usize, Option<Error>) {
    let memory = is_memory_context(z);
    let mut br = BZip2_Bit_Reader::new(z, !memory);
    let mut tts: [Vec<u32>; BZIP2_INTERLEAVE] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    let mut scratch: [Vec<u8>; BZIP2_INTERLEAVE] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    let mut pending: [BZip2_Pending; BZIP2_INTERLEAVE] = [
        BZip2_Pending::default(),
        BZip2_Pending::default(),
        BZip2_Pending::default(),
        BZip2_Pending::default(),
    ];
    let mut d = BZip2_Decoder::default();
    let mut written: usize = 0;
    let mut streams: isize = 0;
    let mut mark = mark_in;
    let mut error: Option<Error> = None;
    let mut total_out_opt = total_out;

    'stream_loop: loop {
        let header_res = bzip2_stream_header(&mut br, streams);
        let (nblock_max, at_end) = match header_res {
            Ok(v) => v,
            Err(err) => {
                error = Some(err);
                break;
            }
        };
        if at_end {
            break;
        }
        let mut interleave_v = memory_limit_value / (5 * nblock_max as isize);
        if interleave_v > BZIP2_INTERLEAVE as isize {
            interleave_v = BZIP2_INTERLEAVE as isize;
        }
        if interleave_v <= 0 {
            error = Some(gen_err(General_Error::Memory_Limit_Exceeded));
            break;
        }
        let interleave = interleave_v as usize;
        let mut j = interleave;
        while j < BZIP2_INTERLEAVE {
            tts[j] = Vec::new();
            scratch[j] = Vec::new();
            j += 1;
        }

        let mut combined: u32 = 0;
        let mut np: usize = 0;
        let mut block_err: Option<Error> = None;
        loop {
            if written as isize >= mark {
                let bytes_in = bzip2_bytes_in(&br);
                match report_progress(
                    &mut progress,
                    bytes_in,
                    written as i64,
                    input_size_value as i64,
                    total_out_opt,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        error = Some(err);
                        break 'stream_loop;
                    }
                }
                if interval < isize::MAX - written as isize {
                    mark = written as isize + interval;
                } else {
                    mark = isize::MAX;
                }
            }
            let magic_hi = bzip2_bits(&mut br, 24) as u64;
            let magic_lo = bzip2_bits(&mut br, 24) as u64;
            let magic = (magic_hi << 24) | magic_lo;
            let stored_crc = bzip2_bits(&mut br, 32);
            match bzip2_check_overrun(&br) {
                Ok(()) => {}
                Err(err) => {
                    block_err = Some(err);
                    break;
                }
            }
            if magic == END_MAGIC {
                let result = bzip2_flush(
                    output,
                    written,
                    limit,
                    &mut tts,
                    &mut scratch,
                    &pending[..np],
                    &mut combined,
                );
                written = result.0;
                match result.1 {
                    Ok(()) => {}
                    Err(err) => {
                        error = Some(err);
                        break 'stream_loop;
                    }
                }
                if stored_crc != combined {
                    error = Some(bz_err(BZip2_Error::Stream_Checksum_Failed));
                    break 'stream_loop;
                }
                if written as isize >= mark {
                    let bytes_in = bzip2_bytes_in(&br);
                    match report_progress(
                        &mut progress,
                        bytes_in,
                        written as i64,
                        input_size_value as i64,
                        total_out_opt,
                    ) {
                        Ok(()) => {}
                        Err(err) => {
                            error = Some(err);
                            break 'stream_loop;
                        }
                    }
                    if interval < isize::MAX - written as isize {
                        mark = written as isize + interval;
                    } else {
                        mark = isize::MAX;
                    }
                }
                break;
            }
            if magic != BLOCK_MAGIC {
                block_err = Some(bz_err(BZip2_Error::Invalid_Block_Magic));
                break;
            }
            if tts[np].len() < nblock_max {
                tts[np] = vec![0; nblock_max];
            }
            let decoded = bzip2_decode_block(&mut d, &mut br, &mut tts[np][..nblock_max]);
            let (nblock, orig_ptr, randomised) = match decoded {
                Ok(v) => v,
                Err(mut be) => {
                    match bzip2_check_overrun(&br) {
                        Ok(()) => {}
                        Err(oe) => be = oe,
                    }
                    block_err = Some(be);
                    break;
                }
            };
            if randomised {
                let result = bzip2_flush(
                    output,
                    written,
                    limit,
                    &mut tts,
                    &mut scratch,
                    &pending[..np],
                    &mut combined,
                );
                written = result.0;
                match result.1 {
                    Ok(()) => {}
                    Err(err) => {
                        error = Some(err);
                        break 'stream_loop;
                    }
                }
                let start = written;
                let emitted =
                    bzip2_emit_block(output, written, limit, &tts[np][..nblock], orig_ptr, true);
                written = emitted.0;
                match emitted.1 {
                    Ok(()) => {}
                    Err(err) => {
                        error = Some(err);
                        break 'stream_loop;
                    }
                }
                let block_crc = !bzip2_crc(0xffff_ffff, &output[start..written]);
                if block_crc != stored_crc {
                    error = Some(bz_err(BZip2_Error::Block_Checksum_Failed));
                    break 'stream_loop;
                }
                combined = combined.rotate_left(1) ^ block_crc;
                np = 0;
                continue;
            }
            pending[np] = BZip2_Pending {
                nblock,
                orig_ptr,
                crc: stored_crc,
            };
            np += 1;
            if np == interleave {
                let result = bzip2_flush(
                    output,
                    written,
                    limit,
                    &mut tts,
                    &mut scratch,
                    &pending[..np],
                    &mut combined,
                );
                written = result.0;
                match result.1 {
                    Ok(()) => {}
                    Err(err) => {
                        error = Some(err);
                        break 'stream_loop;
                    }
                }
                np = 0;
            }
        }
        if let Some(be) = block_err {
            let result = bzip2_flush(
                output,
                written,
                limit,
                &mut tts,
                &mut scratch,
                &pending[..np],
                &mut combined,
            );
            written = result.0;
            match result.1 {
                Ok(()) => {
                    error = Some(be);
                }
                Err(err) => {
                    error = Some(err);
                }
            }
            break 'stream_loop;
        }
        match bzip2_stream_end(&mut br) {
            Ok(()) => {}
            Err(err) => {
                error = Some(err);
                break;
            }
        }
        streams += 1;
    }

    let wlen = br_window_len(&br);
    let take = br.pos.min(wlen);
    consume(br.z, take);
    let _ = &mut total_out_opt;
    return (written, error);
}

/// Decompresses a bzip2 stream from a byte slice into a dynamic array.
pub fn decompress_from_bytes(
    output: &mut Vec<u8>,
    input: &[u8],
    expected_output_size: isize,
    options: Options<'_>,
) -> Result<(), Error> {
    let mut z = init_context_from_slice(input);
    let result = decompress_from_context(output, &mut z, expected_output_size, options);
    destroy_context(&mut z);
    return result;
}

/// Decompresses a bzip2 stream from a context into a dynamic array.
/// Concatenated streams are decoded as one; anything after them that does not start with a bzip2 header is left unread in the context.
pub fn decompress_from_context(
    output: &mut Vec<u8>,
    z: &mut Context<'_>,
    expected_output_size: isize,
    options: Options<'_>,
) -> Result<(), Error> {
    if options.max_output_size < 0 || options.max_memory < 0 || options.progress_interval < 0 {
        return Err(gen_err(General_Error::Incompatible_Options));
    }
    let expected = declared_size(expected_output_size, -1);
    let mut limit = output_limit(&options);
    if expected >= 0 {
        if expected > limit {
            return Err(gen_err(General_Error::Output_Too_Short));
        }
        limit = expected;
    }
    let memory = is_memory_context(z);
    let input_size_value = if memory {
        window(z).len() as isize
    } else {
        input_size(z)
    };
    let bound = if input_size_value >= 0 {
        bzip2_decompress_bound(input_size_value)
    } else {
        -1
    };
    let reservation = output_reservation(expected, bound, input_size_value);
    let mut reserve_target = reservation;
    if reserve_target > limit {
        reserve_target = limit;
    }
    if reserve_target > 0 && output.capacity() < reserve_target as usize {
        output.reserve_exact(reserve_target as usize - output.len());
    }
    let memory_limit_value = final_memory_limit(&options);
    let interval = progress_interval(&options);
    let has_progress = match &options.progress {
        Some(_) => true,
        None => false,
    };
    let mark = if has_progress { interval } else { isize::MAX };
    let total_out = expected as i64;
    let (written, error) = bzip2_decompress_inner(
        output,
        z,
        limit as usize,
        expected,
        input_size_value,
        memory_limit_value,
        options.progress,
        interval,
        total_out,
        mark,
    );
    if output.len() > written {
        output.truncate(written);
    }
    z.bytes_written = written as i64;
    let mut final_error = error;
    if expected >= 0 {
        let mismatch = match &final_error {
            Some(Error::General(General_Error::Output_Too_Short)) => true,
            Some(_) => false,
            None => written != expected as usize,
        };
        if mismatch {
            final_error = Some(gen_err(General_Error::Size_Mismatch));
        }
    }
    match final_error {
        Some(err) => return Err(err),
        None => return Ok(()),
    }
}

fn final_memory_limit(options: &Options<'_>) -> isize {
    if options.max_memory == 0 {
        return COMPRESS_MEMORY_MAX;
    }
    return options.max_memory;
}

// --------------------------------------------------------------------------- Streaming reader. ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum BZip2_Stream_State {
    Header,
    Block,
    Emit,
    Trailer,
    Done,
}

/// A streaming bzip2 decoder, set up by [reader_init].
pub struct Reader<'z, 'c, 'p> {
    br: Option<BZip2_Bit_Reader<'z, 'c>>,
    window: Vec<u8>,
    /// Number of bytes currently produced in the window.
    pub written: isize,
    /// Number of bytes of the window already delivered to the caller.
    pub flushed: isize,
    limit: i64,
    total: i64,
    total_in: i64,
    total_out: i64,
    decoder: Option<Box<BZip2_Decoder>>,
    tts: [Vec<u32>; BZIP2_INTERLEAVE],
    scratch: [Vec<u8>; BZIP2_INTERLEAVE],
    pending: [BZip2_Pending; BZIP2_INTERLEAVE],
    count: usize,
    interleave: usize,
    nblock_max: usize,
    emit: isize,
    emit_pos: usize,
    run: isize,
    memory_max: isize,
    streams: isize,
    crc: u32,
    combined: u32,
    stream_crc: u32,
    deferred: Option<Error>,
    /// Sticky decoder error, if any.
    pub err: Option<Error>,
    progress: Option<&'p mut dyn Progress_Proc>,
    progress_interval: isize,
    state: BZip2_Stream_State,
    after: BZip2_Stream_State,
    run_byte: u8,
    walked: bool,
    randomised: bool,
    /// Whether all streams have been consumed.
    pub done: bool,
    owns_window: bool,
}

impl<'z, 'c, 'p> Default for Reader<'z, 'c, 'p> {
    fn default() -> Reader<'z, 'c, 'p> {
        return Reader {
            br: None,
            window: Vec::new(),
            written: 0,
            flushed: 0,
            limit: -1,
            total: 0,
            total_in: -1,
            total_out: -1,
            decoder: None,
            tts: [Vec::new(), Vec::new(), Vec::new(), Vec::new()],
            scratch: [Vec::new(), Vec::new(), Vec::new(), Vec::new()],
            pending: [
                BZip2_Pending::default(),
                BZip2_Pending::default(),
                BZip2_Pending::default(),
                BZip2_Pending::default(),
            ],
            count: 0,
            interleave: 0,
            nblock_max: 0,
            emit: 0,
            emit_pos: 0,
            run: 0,
            memory_max: 0,
            streams: 0,
            crc: 0xffff_ffff,
            combined: 0,
            stream_crc: 0,
            deferred: None,
            err: None,
            progress: None,
            progress_interval: 0,
            state: BZip2_Stream_State::Header,
            after: BZip2_Stream_State::Header,
            run_byte: 0,
            walked: false,
            randomised: false,
            done: false,
            owns_window: false,
        };
    }
}

/// Sets up a `Reader` that decompresses a bzip2 stream from a context.
pub fn reader_init<'z, 'c, 'p>(
    r: &mut Reader<'z, 'c, 'p>,
    z: &'z mut Context<'c>,
    expected_output_size: isize,
    options: Options<'p>,
) -> Result<(), Error> {
    let result = reader_init_inner(r, z, expected_output_size, options);
    match result {
        Err(err) => {
            r.err = Some(err);
        }
        Ok(()) => {}
    }
    return result;
}

fn reader_init_inner<'z, 'c, 'p>(
    r: &mut Reader<'z, 'c, 'p>,
    z: &'z mut Context<'c>,
    expected_output_size: isize,
    options: Options<'p>,
) -> Result<(), Error> {
    *r = Reader::default();
    r.limit = -1;
    r.crc = 0xffff_ffff;
    r.total_in = -1;
    r.total_out = -1;
    let max_output_size = options.max_output_size;
    let max_memory_raw = options.max_memory;
    let chunk_size = options.chunk_size;
    let progress_interval_value = options.progress_interval;
    let buffer_len = match &options.buffer {
        Some(buffer) => Some(buffer.len()),
        None => None,
    };
    r.memory_max = if max_memory_raw == 0 {
        COMPRESS_MEMORY_MAX
    } else {
        max_memory_raw
    };
    r.progress_interval = progress_interval_value;
    if max_output_size < 0 || max_memory_raw < 0 || chunk_size < 0 || progress_interval_value < 0 {
        return Err(gen_err(General_Error::Incompatible_Options));
    }
    let expected = declared_size(expected_output_size, -1) as i64;
    r.total_out = expected;
    let has_progress = match &options.progress {
        Some(_) => true,
        None => false,
    };
    if has_progress {
        r.total_in = input_size(z) as i64;
    }
    if max_output_size > 0 {
        r.limit = max_output_size as i64;
    }
    if expected >= 0 {
        if r.limit >= 0 && expected > r.limit {
            return Err(gen_err(General_Error::Output_Too_Short));
        }
        r.limit = expected;
    }
    let memory = is_memory_context(z);
    match buffer_len {
        Some(blen) => {
            if blen == 0 {
                return Err(gen_err(General_Error::Incompatible_Options));
            }
            r.window = vec![0; blen];
            r.owns_window = false;
        }
        None => {
            let mut size = if chunk_size > 0 {
                chunk_size as usize
            } else {
                CHUNK_SIZE as usize
            };
            if r.limit >= 0 && (r.limit as usize) < size {
                size = r.limit as usize;
            }
            if size as isize > r.memory_max - BZIP2_DECODER_SIZE as isize {
                return Err(gen_err(General_Error::Memory_Limit_Exceeded));
            }
            r.window = vec![0; size];
            r.owns_window = true;
        }
    }
    r.decoder = Some(Box::new(BZip2_Decoder::default()));
    r.progress = options.progress;
    r.br = Some(BZip2_Bit_Reader::new(z, !memory));
    r.err = None;
    return Ok(());
}

fn bzip2_stream_reserve(r: &mut Reader<'_, '_, '_>, nblock_max: usize) -> Result<(), Error> {
    let mut fixed = BZIP2_DECODER_SIZE as isize;
    if r.owns_window {
        fixed += r.window.len() as isize;
    }
    if fixed + 5 * nblock_max as isize > r.memory_max {
        return Err(gen_err(General_Error::Memory_Limit_Exceeded));
    }
    let mut k: usize = BZIP2_INTERLEAVE;
    while k > 1 && fixed + k as isize * 5 * nblock_max as isize > r.memory_max {
        k -= 1;
    }
    let mut j = k;
    while j < BZIP2_INTERLEAVE {
        r.tts[j] = Vec::new();
        r.scratch[j] = Vec::new();
        j += 1;
    }
    r.interleave = k;
    r.nblock_max = nblock_max;
    return Ok(());
}

fn bzip2_walk_randomised(tt: &[u32], s: &mut [u8], nblock: usize, orig_ptr: usize) {
    let mut t = tt[orig_ptr] >> 8;
    let mut r_to_go: isize = 0;
    let mut r_pos: usize = 0;
    let mut i: usize = 0;
    while i < nblock {
        t = tt[t as usize];
        let mut c = (t & 0xff) as u8;
        t >>= 8;
        if r_to_go == 0 {
            r_to_go = BZIP2_RAND_TABLE[r_pos] as isize;
            r_pos = (r_pos + 1) & 511;
        }
        r_to_go -= 1;
        if r_to_go == 1 {
            c ^= 1;
        }
        s[i] = c;
        i += 1;
    }
    return;
}

fn bzip2_stream_walk(r: &mut Reader<'_, '_, '_>) -> Result<(), Error> {
    let mut k: usize = 0;
    while k < r.count {
        let need = r.pending[k].nblock;
        if r.scratch[k].len() < need {
            let len = r.tts[k].len();
            r.scratch[k] = vec![0; len];
        }
        k += 1;
    }
    let n = if r.randomised { r.count - 1 } else { r.count };
    if n > 0 {
        bzip2_walk(&r.tts, &mut r.scratch, &r.pending[..n], n);
    }
    if r.randomised {
        let p_nblock = r.pending[n].nblock;
        let p_orig = r.pending[n].orig_ptr;
        let tt = &r.tts[n];
        let scratch = &mut r.scratch[n];
        bzip2_walk_randomised(tt, scratch, p_nblock, p_orig);
    }
    return Ok(());
}

fn bzip2_unrle_window(r: &mut Reader<'_, '_, '_>, emit_index: usize, capacity: usize) -> bool {
    let mut pos = r.written as usize;
    let mut run = r.run;
    let run_byte = r.run_byte;
    let emit_pos = r.emit_pos;
    if run > 0 {
        let avail = capacity.saturating_sub(pos);
        let k = if (run as usize) < avail {
            run as usize
        } else {
            avail
        };
        let mut i = pos;
        while i < pos + k {
            r.window[i] = run_byte;
            i += 1;
        }
        pos += k;
        run -= k as isize;
        if run > 0 {
            r.written = pos as isize;
            r.run = run;
            return false;
        }
    }
    let nblock = r.pending[emit_index].nblock;
    let mut i = emit_pos;
    while i < nblock {
        let c = r.scratch[emit_index][i];
        if i + 3 < nblock
            && r.scratch[emit_index][i + 1] == c
            && r.scratch[emit_index][i + 2] == c
            && r.scratch[emit_index][i + 3] == c
        {
            let mut n: usize = 4;
            if i + 4 < nblock {
                n += r.scratch[emit_index][i + 4] as usize;
            }
            i += 5;
            let avail = capacity.saturating_sub(pos);
            let k = if n < avail { n } else { avail };
            let mut j = pos;
            while j < pos + k {
                r.window[j] = c;
                j += 1;
            }
            pos += k;
            if k < n {
                r.run = (n - k) as isize;
                r.run_byte = c;
                r.emit_pos = i;
                r.written = pos as isize;
                return false;
            }
            continue;
        }
        if pos >= capacity {
            r.emit_pos = i;
            r.written = pos as isize;
            return false;
        }
        r.window[pos] = c;
        pos += 1;
        i += 1;
    }
    r.emit_pos = i;
    r.written = pos as isize;
    return true;
}

fn bzip2_reader_progress(r: &mut Reader<'_, '_, '_>) -> Result<(), Error> {
    let bytes_in = match &r.br {
        Some(br) => bzip2_bytes_in(br),
        None => 0,
    };
    let bytes_out = r.total - (r.written - r.flushed) as i64;
    let total_in = r.total_in;
    let total_out = r.total_out;
    return report_progress(&mut r.progress, bytes_in, bytes_out, total_in, total_out);
}

fn bzip2_stream_fill(r: &mut Reader<'_, '_, '_>) -> Result<(), Error> {
    let result = bzip2_stream_fill_inner(r);
    let total = r.total;
    let state = r.state;
    match &mut r.br {
        Some(br) => {
            br.z.bytes_written = total;
            if result.is_err() || state == BZip2_Stream_State::Done {
                let wlen = br_window_len(br);
                let take = br.pos.min(wlen);
                consume(br.z, take);
            }
        }
        None => {}
    }
    return result;
}

fn bzip2_stream_fill_inner(r: &mut Reader<'_, '_, '_>) -> Result<(), Error> {
    if r.flushed == r.written {
        r.written = 0;
        r.flushed = 0;
    }
    loop {
        match r.state {
            BZip2_Stream_State::Done => {
                r.done = true;
                if r.total_out >= 0 && r.total != r.total_out {
                    return Err(gen_err(General_Error::Size_Mismatch));
                }
                return Ok(());
            }
            BZip2_Stream_State::Header => {
                let header_res = match &mut r.br {
                    Some(br) => bzip2_stream_header(br, r.streams),
                    None => Err(gen_err(General_Error::Incompatible_Options)),
                };
                let (nblock_max, at_end) = header_res?;
                if at_end {
                    r.state = BZip2_Stream_State::Done;
                    continue;
                }
                bzip2_stream_reserve(r, nblock_max)?;
                r.combined = 0;
                r.count = 0;
                r.state = BZip2_Stream_State::Block;
                continue;
            }
            BZip2_Stream_State::Block => {
                let mut block_err: Option<Error> = None;
                let magic_hi;
                let magic_lo;
                let stored_crc;
                let overrun;
                match &mut r.br {
                    Some(br) => {
                        magic_hi = bzip2_bits(br, 24) as u64;
                        magic_lo = bzip2_bits(br, 24) as u64;
                        stored_crc = bzip2_bits(br, 32);
                        overrun = bzip2_check_overrun(br);
                    }
                    None => {
                        return Err(gen_err(General_Error::Incompatible_Options));
                    }
                }
                let magic = (magic_hi << 24) | magic_lo;
                match overrun {
                    Err(err) => {
                        block_err = Some(err);
                    }
                    Ok(()) => {
                        if magic == END_MAGIC {
                            r.stream_crc = stored_crc;
                            r.after = BZip2_Stream_State::Trailer;
                            r.state = if r.count > 0 {
                                BZip2_Stream_State::Emit
                            } else {
                                BZip2_Stream_State::Trailer
                            };
                        } else if magic != BLOCK_MAGIC {
                            block_err = Some(bz_err(BZip2_Error::Invalid_Block_Magic));
                        } else {
                            if r.tts[r.count].len() < r.nblock_max {
                                r.tts[r.count] = vec![0; r.nblock_max];
                            }
                            let decoded: Result<(usize, usize, bool), Error> = match &mut r.br {
                                Some(br) => match &mut r.decoder {
                                    Some(decoder) => bzip2_decode_block(
                                        decoder,
                                        br,
                                        &mut r.tts[r.count][..r.nblock_max],
                                    ),
                                    None => Err(gen_err(General_Error::Incompatible_Options)),
                                },
                                None => Err(gen_err(General_Error::Incompatible_Options)),
                            };
                            match decoded {
                                Ok((nblock, orig_ptr, randomised)) => {
                                    r.pending[r.count] = BZip2_Pending {
                                        nblock,
                                        orig_ptr,
                                        crc: stored_crc,
                                    };
                                    r.count += 1;
                                    r.randomised = randomised;
                                    if randomised || r.count == r.interleave {
                                        r.after = BZip2_Stream_State::Block;
                                        r.state = BZip2_Stream_State::Emit;
                                    }
                                }
                                Err(mut be) => {
                                    match &mut r.br {
                                        Some(br) => match bzip2_check_overrun(br) {
                                            Ok(()) => {}
                                            Err(oe) => be = oe,
                                        },
                                        None => {}
                                    }
                                    block_err = Some(be);
                                }
                            }
                        }
                    }
                }
                if let Some(be) = block_err {
                    if r.count == 0 {
                        return Err(be);
                    }
                    r.randomised = false;
                    r.deferred = Some(be);
                    r.state = BZip2_Stream_State::Emit;
                }
            }
            BZip2_Stream_State::Emit => {
                if !r.walked {
                    match bzip2_stream_walk(r) {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                    r.walked = true;
                }
                while (r.emit as usize) < r.count {
                    let emit_index = r.emit as usize;
                    let mut capacity = r.window.len();
                    if r.limit >= 0 && r.limit - r.total < capacity as i64 - r.written as i64 {
                        capacity = (r.written + (r.limit - r.total) as isize) as usize;
                    }
                    let start = r.written as usize;
                    let finished = bzip2_unrle_window(r, emit_index, capacity);
                    let end = r.written as usize;
                    r.crc = bzip2_crc(r.crc, &r.window[start..end]);
                    r.total += (end - start) as i64;
                    if !finished {
                        if r.limit >= 0 && r.total >= r.limit {
                            if r.total_out >= 0 {
                                return Err(gen_err(General_Error::Size_Mismatch));
                            }
                            return Err(gen_err(General_Error::Output_Too_Short));
                        }
                        return Ok(());
                    }
                    let block_crc = !r.crc;
                    if block_crc != r.pending[emit_index].crc {
                        return Err(bz_err(BZip2_Error::Block_Checksum_Failed));
                    }
                    r.combined = r.combined.rotate_left(1) ^ block_crc;
                    r.emit += 1;
                    r.emit_pos = 0;
                    r.run = 0;
                    r.crc = 0xffff_ffff;
                }
                r.count = 0;
                r.emit = 0;
                r.walked = false;
                if let Some(deferred) = r.deferred.take() {
                    return Err(deferred);
                }
                r.state = r.after;
                continue;
            }
            BZip2_Stream_State::Trailer => {
                if r.stream_crc != r.combined {
                    return Err(bz_err(BZip2_Error::Stream_Checksum_Failed));
                }
                let end_res = match &mut r.br {
                    Some(br) => bzip2_stream_end(br),
                    None => Err(gen_err(General_Error::Incompatible_Options)),
                };
                end_res?;
                r.streams += 1;
                r.state = BZip2_Stream_State::Header;
                continue;
            }
        }
    }
}

/// Reads decompressed data from a `Reader`, decoding more as needed.
pub fn reader_read(r: &mut Reader<'_, '_, '_>, p: &mut [u8]) -> Result<usize, Error> {
    let was_done = r.done;
    let mut n: usize = 0;
    while n < p.len() {
        if r.flushed < r.written {
            let available = (r.written - r.flushed) as usize;
            let take = if available < p.len() - n {
                available
            } else {
                p.len() - n
            };
            let start = r.flushed as usize;
            p[n..n + take].copy_from_slice(&r.window[start..start + take]);
            r.flushed += take as isize;
            n += take;
        } else if r.done || r.err.is_some() {
            break;
        } else {
            match bzip2_stream_fill(r) {
                Ok(()) => {}
                Err(err) => {
                    r.err = Some(err);
                }
            }
        }
    }
    if (n > 0 || (r.done && !was_done)) && r.err.is_none() {
        match bzip2_reader_progress(r) {
            Ok(()) => {}
            Err(err) => {
                r.err = Some(err);
                r.flushed = r.written;
            }
        }
    }
    if n > 0 || r.flushed < r.written {
        return Ok(n);
    }
    match r.err {
        Some(err) => return Err(err),
        None => {}
    }
    if p.len() > 0 && r.done {
        return Err(Error::IO(IO_Error::EOF));
    }
    return Ok(0);
}

/// Frees a `Reader`'s decoder, blocks and window; its context is left alone.
pub fn reader_destroy<'z, 'c, 'p>(r: &mut Reader<'z, 'c, 'p>) {
    r.window = Vec::new();
    let mut k: usize = 0;
    while k < BZIP2_INTERLEAVE {
        r.tts[k] = Vec::new();
        r.scratch[k] = Vec::new();
        k += 1;
    }
    r.decoder = None;
    r.br = None;
    r.progress = None;
    r.written = 0;
    r.flushed = 0;
    r.owns_window = false;
    return;
}

impl<'z, 'c, 'p> Read_Stream for Reader<'z, 'c, 'p> {
    fn read(&mut self, p: &mut [u8]) -> Result<usize, IO_Error> {
        match reader_read(self, p) {
            Ok(n) => return Ok(n),
            Err(err) => {
                return Err(match err {
                    Error::IO(e) => e,
                    Error::General(_) => IO_Error::Unknown,
                    Error::BZip2(_) => IO_Error::Unknown,
                });
            }
        }
    }
}

/// Decompresses a bzip2 stream from a context to a writer.
pub fn decompress_to_writer(
    w: &mut dyn Write_Stream,
    z: &mut Context<'_>,
    expected_output_size: isize,
    options: Options<'_>,
) -> Result<(), Error> {
    let mut r: Reader<'_, '_, '_> = Reader::default();
    match reader_init(&mut r, z, expected_output_size, options) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let result = decompress_with_reader(w, &mut r);
    reader_destroy(&mut r);
    return result;
}

fn decompress_with_reader(
    w: &mut dyn Write_Stream,
    r: &mut Reader<'_, '_, '_>,
) -> Result<(), Error> {
    while !r.done {
        let fill_err = bzip2_stream_fill(r);
        let produced = r.written > r.flushed;
        if produced {
            let start = r.flushed as usize;
            let end = r.written as usize;
            match write_full(w, &r.window[start..end]) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            r.flushed = r.written;
        }
        match fill_err {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        if produced || r.done {
            match bzip2_reader_progress(r) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
    }
    return Ok(());
}
