//! Raw Deflate/zlib/gzip/Deflate64 decompression.

use std::vec::Vec;

use crate::deflate_codec::checksum::{adler32, crc32};
use crate::deflate_codec::common::*;
use crate::deflate_codec::compress::*;
use crate::deflate_codec::gzip::inflate_gzip_header;

/// inflate_zlib_header reads and validates a zlib CMF/FLG pair.
pub(crate) fn inflate_zlib_header(z: &mut Context) -> Result<(), Error> {
    let mut header = [0u8; ZLIB_HEADER_SIZE];
    let err = read_slice(z, &mut header);
    if err != IoError::None {
        return Err(inflate_input_error(err));
    }
    let cmf = header[0] as u32;
    let flg = header[1] as u32;
    if (cmf & 0x0f) != 8 {
        return Err(Error::General(General_Error::Unknown_Compression_Method));
    }
    if (cmf >> 4) > 7 {
        return Err(Error::ZLIB(ZLIB_Error::Unsupported_Window_Size));
    }
    if (flg & 0x20) != 0 {
        return Err(Error::ZLIB(ZLIB_Error::FDICT_Unsupported));
    }
    if ((cmf << 8) | flg) % 31 != 0 {
        return Err(Error::ZLIB(ZLIB_Error::Code_Buffer_Malformed));
    }
    return Ok(());
}

pub(crate) fn inflate_progress_init<'a>(
    p: &mut Inflate_Progress<'a>,
    z: &mut Context,
    expected_output_size: isize,
    options: Options<'a>,
) -> Result<(), Error> {
    p.options = options;
    p.bytes_in = 0;
    p.start = 0;
    p.total_in = -1;
    p.total_out = -1;
    p.next = i64::MAX;
    if p.options.progress_interval < 0 {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    if p.options.progress.is_none() {
        return Ok(());
    }
    p.total_in = input_size(z) as i64;
    p.total_out = declared_size(expected_output_size, -1) as i64;
    p.next = progress_interval(&p.options) as i64;
    return Ok(());
}

pub(crate) fn inflate_progress_step(
    p: &mut Inflate_Progress,
    bytes_in: i64,
    bytes_out: i64,
) -> Result<(), Error> {
    if bytes_out < p.next {
        return Ok(());
    }
    match report_progress(&mut p.options, bytes_in, bytes_out, p.total_in, p.total_out) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let interval = progress_interval(&p.options) as i64;
    if interval < i64::MAX - bytes_out {
        p.next = bytes_out + interval;
    } else {
        p.next = i64::MAX;
    }
    return Ok(());
}

fn inflate_progress_mark(p: &Inflate_Progress) -> isize {
    let diff = p.next - p.start;
    if diff < 0 {
        return 0;
    }
    if diff > isize::MAX as i64 {
        return isize::MAX;
    }
    return diff as isize;
}

fn inflate_progress_block(
    d: &mut Inflate_Decoder,
    p: &mut Inflate_Progress,
    consumed: i64,
    written_rel: usize,
) -> Result<(), Error> {
    let bytes_in = p.bytes_in + consumed;
    let bytes_out = p.start + written_rel as i64;
    match inflate_progress_step(p, bytes_in, bytes_out) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    d.mark = inflate_progress_mark(p);
    return Ok(());
}

fn inflate_reader_progress<'o>(r: &mut Reader<'o>) -> Result<(), Error> {
    let mut bytes_in = r.progress.bytes_in;
    if r.decoder.state != Inflate_State::Done {
        bytes_in += inflate_consumed(&r.decoder.s);
    }
    let bytes_out = r.total - (r.written - r.flushed) as i64;
    return report_progress(
        &mut r.progress.options,
        bytes_in,
        bytes_out,
        r.progress.total_in,
        r.progress.total_out,
    );
}

pub(crate) fn inflate_consumed(s: &Inflate) -> i64 {
    let mut consumed = s.position - (s.bit_count >> 3) as isize;
    if consumed > s.input.len() as isize {
        consumed = s.input.len() as isize;
    }
    return s.base + consumed as i64;
}

fn inflate_load_u64(b: &[u8]) -> u64 {
    let mut value: u64 = 0;
    let mut i = 0;
    while i < 8 {
        value |= (b[i] as u64) << (i * 8);
        i += 1;
    }
    return value;
}

fn inflate_overrun(s: &Inflate) -> bool {
    return (s.position - s.input.len() as isize) * 8 > s.bit_count as isize;
}

fn inflate_peek(s: &Inflate, count: i32) -> i32 {
    if count <= 0 {
        return 0;
    }
    let mask = (1u64 << (count as u32)) - 1;
    return (s.bit_buffer & mask) as i32;
}

fn inflate_consume(s: &mut Inflate, count: i32) {
    if count <= 0 {
        return;
    }
    s.bit_buffer >>= count as u32;
    s.bit_count -= count;
    return;
}

fn inflate_get_no_refill(s: &mut Inflate, count: i32) -> i32 {
    let result = inflate_peek(s, count);
    inflate_consume(s, count);
    return result;
}

fn inflate_skip(s: &mut Inflate, entry: u32) {
    let count = entry & 63;
    s.bit_buffer >>= count;
    s.bit_count -= (entry & 63) as i32;
    return;
}

fn inflate_skip_code(s: &mut Inflate, entry: u32) {
    let count = (entry >> 8) & 0xf;
    s.bit_buffer >>= count;
    s.bit_count -= count as i32;
    return;
}

fn inflate_take_extra(s: &mut Inflate, entry: u32) -> usize {
    let bits = s.bit_buffer;
    let code_len = (entry >> 8) & 0xf;
    let count = (entry & 63) - code_len;
    s.bit_buffer >>= count;
    s.bit_count -= count as i32;
    let mask = if count >= 64 {
        u64::MAX
    } else {
        (1u64 << count) - 1
    };
    return (entry >> 16) as usize + (bits & mask) as usize;
}

fn inflate_take(s: &mut Inflate, entry: u32) -> usize {
    let bits = s.bit_buffer;
    let count = entry & 63;
    s.bit_buffer >>= count;
    s.bit_count -= count as i32;
    let mask = if count >= 64 {
        u64::MAX
    } else {
        (1u64 << count) - 1
    };
    let shift = (entry >> 8) & 0xf;
    return (entry >> 16) as usize + ((bits & mask) >> shift) as usize;
}

fn inflate_entry(s: &mut Inflate, table: &[u32], bits: u32) -> u32 {
    let mask = (1u64 << bits) - 1;
    let index = (s.bit_buffer & mask) as usize;
    if index >= table.len() {
        return INFLATE_ENTRY_EXCEPTIONAL;
    }
    let entry = table[index];
    if entry & INFLATE_ENTRY_SUBTABLE != 0 {
        return inflate_sub_entry(s, table, entry, bits);
    }
    return entry;
}

fn inflate_sub_entry(s: &mut Inflate, table: &[u32], entry: u32, bits: u32) -> u32 {
    s.bit_buffer >>= bits;
    s.bit_count -= bits as i32;
    let sub_bits = (entry >> 8) & 0xf;
    let index = (entry >> 16) as usize + (s.bit_buffer & ((1u64 << sub_bits) - 1)) as usize;
    if index >= table.len() {
        return INFLATE_ENTRY_EXCEPTIONAL;
    }
    return table[index];
}

fn inflate_decode(s: &mut Inflate, table: &[u32], bits: u32) -> i32 {
    let entry = inflate_entry(s, table, bits);
    inflate_skip(s, entry);
    return (entry >> 16) as i32;
}

fn inflate_count_lengths(counts: &mut [i32; 16], lengths: &[u8]) {
    let mut i: usize = 0;
    while i < 16 {
        counts[i] = 0;
        i += 1;
    }
    let mut k: usize = 0;
    while k < lengths.len() {
        let l = lengths[k] as usize;
        if l < 16 {
            counts[l] += 1;
        }
        k += 1;
    }
    return;
}

fn inflate_symbol_entry(kind: Inflate_Table_Kind, symbol: i32) -> u32 {
    match kind {
        Inflate_Table_Kind::Precode => {
            return (symbol as u32) << 16;
        }
        Inflate_Table_Kind::Literal | Inflate_Table_Kind::Literal64 => {
            if symbol < 256 {
                return INFLATE_ENTRY_LITERAL | ((symbol as u32) << 16);
            }
            if symbol == 256 {
                return INFLATE_ENTRY_EXCEPTIONAL | INFLATE_ENTRY_END;
            }
            if symbol >= 286 {
                return INFLATE_ENTRY_EXCEPTIONAL;
            }
            let slot = (symbol - 257) as usize;
            if kind == Inflate_Table_Kind::Literal64 {
                if DEFLATE64_LENGTH_EXTRA_BITS[slot] > 5 {
                    return INFLATE_ENTRY_EXCEPTIONAL
                        | INFLATE_ENTRY_LONG
                        | ((DEFLATE64_LENGTH_BASE[slot] as u32) << 16);
                }
                return ((DEFLATE64_LENGTH_BASE[slot] as u32) << 16)
                    | DEFLATE64_LENGTH_EXTRA_BITS[slot] as u32;
            }
            return ((DEFLATE_LENGTH_BASE[slot] as u32) << 16)
                | DEFLATE_LENGTH_EXTRA_BITS[slot] as u32;
        }
        Inflate_Table_Kind::Distance | Inflate_Table_Kind::Distance64 => {
            let limit = if kind == Inflate_Table_Kind::Distance64 {
                32
            } else {
                30
            };
            if symbol >= limit {
                return INFLATE_ENTRY_EXCEPTIONAL;
            }
            return ((DEFLATE_DISTANCE_BASE[symbol as usize] as u32) << 16)
                | DEFLATE_DISTANCE_EXTRA_BITS[symbol as usize] as u32;
        }
    }
}

fn inflate_build_table(
    builder: &mut Inflate_Table_Builder,
    table: &mut [u32],
    table_bits: i32,
    counts: &[i32; 16],
    kind: Inflate_Table_Kind,
) -> i32 {
    loop {
        if builder.length as usize >= counts.len() {
            return 0;
        }
        builder.count = counts[builder.length as usize];
        if builder.count != 0 {
            break;
        }
        builder.length += 1;
    }
    let mut table_end: i32 = 1 << (builder.length as u32);
    while builder.length <= table_bits {
        loop {
            if builder.sorted_index >= builder.sorted.len() {
                return 0;
            }
            let symbol = builder.sorted[builder.sorted_index] as i32;
            builder.sorted_index += 1;
            if builder.word >= 0 && (builder.word as usize) < table.len() {
                table[builder.word as usize] =
                    inflate_symbol_entry(kind, symbol) + (builder.length as u32) * 0x101;
            }
            if builder.word == table_end - 1 {
                while builder.length < table_bits {
                    let end = table_end as usize;
                    if end < table.len() && end * 2 <= table.len() {
                        let mut j = 0;
                        while j < end {
                            table[end + j] = table[j];
                            j += 1;
                        }
                    }
                    table_end <<= 1;
                    builder.length += 1;
                }
                return 1;
            }
            let bit = 1u32 << log2((builder.word as u32) ^ ((table_end - 1) as u32));
            builder.word = ((builder.word as u32) & (bit - 1)) as i32;
            builder.word |= bit as i32;
            builder.count -= 1;
            if builder.count == 0 {
                break;
            }
        }
        loop {
            builder.length += 1;
            if builder.length <= table_bits {
                let end = table_end as usize;
                if end < table.len() && end * 2 <= table.len() {
                    let mut j = 0;
                    while j < end {
                        table[end + j] = table[j];
                        j += 1;
                    }
                }
                table_end <<= 1;
            }
            if builder.length as usize >= counts.len() {
                return 0;
            }
            builder.count = counts[builder.length as usize];
            if builder.count != 0 {
                break;
            }
        }
    }
    return 0;
}

fn inflate_build_sub_table(
    builder: &mut Inflate_Table_Builder,
    table: &mut [u32],
    table_bits: i32,
    counts: &[i32; 16],
    kind: Inflate_Table_Kind,
) {
    let mut sub_bits: i32;
    let mut sub_start: i32 = 0;
    let mut sub_prefix: i32 = -1;
    let mut table_end: i32 = 1 << (table_bits as u32);
    let prefix_mask: i32 = (1 << (table_bits as u32)) - 1;
    loop {
        if (builder.word & prefix_mask) != sub_prefix {
            let mut used: i32;
            sub_prefix = builder.word & prefix_mask;
            sub_start = table_end;
            sub_bits = builder.length - table_bits;
            used = builder.count;
            while used < (1 << (sub_bits as u32)) {
                sub_bits += 1;
                let cidx = (table_bits + sub_bits) as usize;
                let add = if cidx < counts.len() { counts[cidx] } else { 0 };
                used = (used << 1) + add;
            }
            table_end = sub_start + (1 << (sub_bits as u32));
            if sub_prefix >= 0 && (sub_prefix as usize) < table.len() {
                table[sub_prefix as usize] = INFLATE_ENTRY_EXCEPTIONAL
                    | INFLATE_ENTRY_SUBTABLE
                    | ((sub_start as u32) << 16)
                    | ((sub_bits as u32) << 8)
                    | table_bits as u32;
            }
        }
        if builder.sorted_index >= builder.sorted.len() {
            return;
        }
        let symbol = builder.sorted[builder.sorted_index] as i32;
        builder.sorted_index += 1;
        let entry =
            inflate_symbol_entry(kind, symbol) + ((builder.length - table_bits) as u32) * 0x101;
        let mut i = sub_start + (builder.word >> (table_bits as u32));
        let stride = 1 << ((builder.length - table_bits) as u32);
        loop {
            if i >= 0 && (i as usize) < table.len() {
                table[i as usize] = entry;
            }
            i += stride;
            if i >= table_end {
                break;
            }
        }
        if builder.word == (1 << (builder.length as u32)) - 1 {
            return;
        }
        let bit = 1i32 << log2((builder.word as u32) ^ ((1u32 << (builder.length as u32)) - 1));
        builder.word &= bit - 1;
        builder.word |= bit;
        builder.count -= 1;
        while builder.count == 0 {
            builder.length += 1;
            if builder.length as usize >= counts.len() {
                return;
            }
            builder.count = counts[builder.length as usize];
        }
    }
}

fn inflate_build(
    table: &mut [u32],
    lengths: &[u8],
    table_bits: i32,
    maxlen: i32,
    bad_symbol: i32,
    kind: Inflate_Table_Kind,
) -> bool {
    let mut counts = [0i32; 16];
    let mut offsets = [0i32; 16];
    let mut sorted = [-1i16; 288];
    let mut builder = Inflate_Table_Builder {
        length: 1,
        count: 0,
        word: 0,
        code: 0,
        sorted: Vec::new(),
        sorted_index: 0,
    };
    let symbol_count = lengths.len() as i32;
    inflate_count_lengths(&mut counts, lengths);
    offsets[1] = counts[0];
    let mut i: i32 = 1;
    let mut used: i32 = 0;
    while i < maxlen {
        offsets[(i + 1) as usize] = offsets[i as usize] + counts[i as usize];
        used = (used << 1) + counts[i as usize];
        i += 1;
    }
    used = (used << 1) + counts[i as usize];
    i = 0;
    while i < symbol_count {
        let len = lengths[i as usize] as usize;
        let idx = offsets[len] as usize;
        if idx < sorted.len() {
            sorted[idx] = i as i16;
        }
        offsets[len] += 1;
        i += 1;
    }
    let start = offsets[0] as usize;
    if start <= sorted.len() {
        builder.sorted = sorted[start..sorted.len()].to_vec();
    } else {
        builder.sorted = Vec::new();
    }
    if used > (1 << (maxlen as u32)) {
        return false;
    }
    if used < (1 << (maxlen as u32)) {
        if bad_symbol < 0 {
            return false;
        }
        if used != 0 && !(counts[1] == 1 && used == (1 << ((maxlen - 1) as u32))) {
            return false;
        }
        let mut only = bad_symbol;
        if used != 0 {
            if builder.sorted_index < builder.sorted.len() {
                only = builder.sorted[builder.sorted_index] as i32;
            }
        }
        let table_size = 1usize << (table_bits as u32);
        i = 0;
        while i < table_size as i32 {
            let symbol = if (i & 1) == 0 { only } else { bad_symbol };
            if (i as usize) < table.len() {
                table[i as usize] = inflate_symbol_entry(kind, symbol) + 0x101;
            }
            i += 1;
        }
        return true;
    }
    if inflate_build_table(&mut builder, table, table_bits, &counts, kind) == 0 {
        inflate_build_sub_table(&mut builder, table, table_bits, &counts, kind);
    }
    return true;
}

fn inflate_fill(ctx: &mut Context, s: &mut Inflate, need: usize) -> (bool, Option<IoError>) {
    if s.eof || s.position > s.input.len() as isize {
        s.eof = true;
        return (true, None);
    }
    let mut pos = s.position;
    if pos < 0 {
        pos = 0;
    }
    let advance = pos as usize;
    if advance > ctx.window_len() {
        return (true, Some(IoError::Short_Buffer));
    }
    ctx.window_start += advance;
    let refill_err = refill_window(ctx, need);
    let fill_err = if refill_err != IoError::None && !inflate_input_ended(refill_err) {
        Some(refill_err)
    } else {
        None
    };
    s.input = ctx.window().to_vec();
    s.position = 0;
    s.base += pos as i64;
    s.eof = refill_err != IoError::None;
    return (s.eof, fill_err);
}

fn inflate_refill_stream(ctx: &mut Context, s: &mut Inflate) -> Option<IoError> {
    let mut fill_err: Option<IoError> = None;
    if !s.eof {
        let result = inflate_fill(ctx, s, 8);
        fill_err = result.1;
        if s.input.len() as isize - s.position >= 8 {
            let pos = s.position as usize;
            let value = inflate_load_u64(&s.input[pos..]);
            s.bit_buffer |= value << ((s.bit_count & 63) as u32);
            s.position += ((63 - s.bit_count) >> 3) as isize;
            s.bit_count |= 56;
            return fill_err;
        }
    }
    while s.bit_count < 56 {
        let mut b: u64 = 0;
        if s.position >= 0 && (s.position as usize) < s.input.len() {
            b = s.input[s.position as usize] as u64;
        }
        s.bit_buffer |= b << (s.bit_count as u32);
        s.position += 1;
        s.bit_count += 8;
    }
    return fill_err;
}

fn inflate_refill(s: &mut Inflate, ctx: &mut Context, written_abs: usize, stream: bool) -> bool {
    if s.input.len() as isize - s.position >= 8 {
        let pos = s.position as usize;
        let value = inflate_load_u64(&s.input[pos..]);
        s.bit_buffer |= value << ((s.bit_count & 63) as u32);
        s.position += ((63 - s.bit_count) >> 3) as isize;
        s.bit_count |= 56;
        return false;
    }
    if stream {
        match inflate_refill_stream(ctx, s) {
            Some(err) => {
                s.input_err = Some(err);
            }
            None => {}
        }
    } else {
        while s.bit_count < 56 {
            let mut b: u64 = 0;
            if s.position >= 0 && (s.position as usize) < s.input.len() {
                b = s.input[s.position as usize] as u64;
            }
            s.bit_buffer |= b << (s.bit_count as u32);
            s.position += 1;
            s.bit_count += 8;
        }
    }
    let overrun = inflate_overrun(s);
    if !overrun {
        s.checkpoint = written_abs as isize;
    }
    return overrun;
}

fn inflate_get(
    s: &mut Inflate,
    ctx: &mut Context,
    written_abs: usize,
    count: i32,
    stream: bool,
) -> i32 {
    inflate_refill(s, ctx, written_abs, stream);
    return inflate_get_no_refill(s, count);
}

fn inflate_rewind(ctx: &mut Context, s: &mut Inflate) {
    if s.position >= 0 {
        return;
    }
    let back = (-s.position) as usize;
    if rewind(ctx, back) {
        s.input = ctx.window().to_vec();
        s.base -= back as i64;
        s.position = 0;
    } else {
        s.position = 0;
    }
    return;
}

fn inflate_finish_context(ctx: &mut Context, s: &Inflate) {
    let consumed = s.position - (s.bit_count >> 3) as isize;
    if consumed >= 0 {
        let mut advance = consumed as usize;
        if advance > s.input.len() {
            advance = s.input.len();
        }
        if advance > ctx.window_len() {
            advance = ctx.window_len();
        }
        ctx.window_start += advance;
    } else {
        let back = (-consumed) as usize;
        rewind(ctx, back);
    }
    ctx.code_buffer = 0;
    ctx.num_bits = 0;
    return;
}

fn inflate_decoder_init(d: &mut Inflate_Decoder, ctx: &Context) {
    d.s = Inflate::default();
    d.s.input = ctx.window().to_vec();
    d.s.eof = is_memory_context(ctx);
    d.s.position = 0;
    d.s.checkpoint = 0;
    d.s.base = 0;
    d.stored = 0;
    d.last = 0;
    d.state = Inflate_State::Header;
    d.fixed_loaded = false;
    d.mark = 0;
    return;
}

// inflate_is_general reports whether err is a General_Error equal to target.
fn inflate_is_general(err: Option<Error>, target: General_Error) -> bool {
    match err {
        None => return false,
        Some(value) => match value {
            Error::General(general) => return general == target,
            Error::Deflate(_) => return false,
            Error::ZLIB(_) => return false,
            Error::GZIP(_) => return false,
            Error::Io(_) => return false,
        },
    }
}

fn inflate_update_checksum(checksum: Inflate_Checksum, digest: &mut u32, data: &[u8]) {
    match checksum {
        Inflate_Checksum::None => {}
        Inflate_Checksum::Adler32 => *digest = adler32(data, *digest),
        Inflate_Checksum::CRC32 => *digest = crc32(data, *digest),
    }
    return;
}

fn inflate_grow_output(
    output: &mut Vec<u8>,
    origin_abs: usize,
    capacity: &mut usize,
    need_abs: usize,
    limit_abs: usize,
    growable: bool,
) -> Result<(), Error> {
    if need_abs <= *capacity {
        return Ok(());
    }
    if !growable || need_abs > limit_abs {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    let current_rel = (*capacity - origin_abs) as isize;
    let need_rel = (need_abs - origin_abs) as isize;
    let limit_rel = (limit_abs - origin_abs) as isize;
    let new_rel = output_grow_capacity(current_rel, need_rel, limit_rel);
    if new_rel < need_rel {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    let new_capacity = origin_abs + new_rel as usize;
    if output.capacity() < new_capacity {
        output.reserve_exact(new_capacity - output.len());
    }
    if output.len() < new_capacity {
        output.resize(new_capacity, 0);
    }
    *capacity = new_capacity;
    return Ok(());
}

// inflate_decompress decodes one Deflate/Deflate64 stream into `output`.
// `origin_abs` is the absolute output index at which the current member or slice begins (used for distance bounds and progress marks); `written` starts at `from_abs`. For growable outputs `output.len() == capacity` and bytes are added with `resize`; for fixed windows `capacity` is the usable prefix length of `output`.
#[allow(clippy::too_many_arguments)]
fn inflate_decompress(
    d: &mut Inflate_Decoder,
    ctx: &mut Context,
    output: &mut Vec<u8>,
    origin_abs: usize,
    capacity_initial: usize,
    limit_abs: usize,
    from_abs: usize,
    high_water_abs: usize,
    checksum: Inflate_Checksum,
    digest: &mut u32,
    stream: bool,
    d64: bool,
    windowed: bool,
    growable: bool,
    progress: &mut Inflate_Progress,
) -> (usize, Option<Error>) {
    let distance_symbols: i32 = if d64 { 32 } else { 30 };
    let bad_distance: i32 = if d64 {
        INFLATE64_BAD_DISTANCE
    } else {
        INFLATE_BAD_DISTANCE
    };
    let literal_kind = if d64 {
        Inflate_Table_Kind::Literal64
    } else {
        Inflate_Table_Kind::Literal
    };
    let distance_kind = if d64 {
        Inflate_Table_Kind::Distance64
    } else {
        Inflate_Table_Kind::Distance
    };

    let mut capacity = capacity_initial;
    let mut written = from_abs;
    let mut checked = from_abs;

    let mut s = std::mem::take(&mut d.s);
    s.checkpoint = from_abs as isize;
    let mut state = d.state;
    let mut last = d.last;
    let mut stored = d.stored;
    let mut fixed_loaded = d.fixed_loaded;
    let mut literals = d.literals;
    let mut distances = d.distances;

    let outcome: (usize, Option<Error>) = 'decode: {
        loop {
            match state {
                Inflate_State::Header => {
                    if checked < written {
                        inflate_update_checksum(checksum, digest, &output[checked..written]);
                    }
                    checked = written;
                    if !windowed {
                        let written_rel = written - origin_abs;
                        if written_rel as isize >= d.mark {
                            let consumed = inflate_consumed(&s);
                            match inflate_progress_block(d, progress, consumed, written_rel) {
                                Ok(()) => {}
                                Err(err) => break 'decode (written, Some(err)),
                            }
                        }
                    }
                    if inflate_refill(&mut s, ctx, written, stream) {
                        break 'decode (
                            written,
                            Some(Error::General(General_Error::Stream_Too_Short)),
                        );
                    }
                    last = inflate_get_no_refill(&mut s, 1);
                    let block_type = inflate_get_no_refill(&mut s, 2);
                    match block_type {
                        0x00 => state = Inflate_State::Stored,
                        0x01 => state = Inflate_State::Fixed,
                        0x02 => state = Inflate_State::Dynamic,
                        _ => break 'decode (written, Some(Error::Deflate(Deflate_Error::BType_3))),
                    }
                }
                Inflate_State::Stored => {
                    let align = s.bit_count & 7;
                    inflate_get_no_refill(&mut s, align);
                    let len = inflate_get_no_refill(&mut s, 16) as u16;
                    let inverted = inflate_get_no_refill(&mut s, 16) as u16;
                    s.position -= (s.bit_count / 8) as isize;
                    s.bit_buffer = 0;
                    s.bit_count = 0;
                    if stream {
                        inflate_rewind(ctx, &mut s);
                    }
                    if len != !inverted {
                        break 'decode (
                            written,
                            Some(Error::Deflate(Deflate_Error::Len_Nlen_Mismatch)),
                        );
                    }
                    if s.position > s.input.len() as isize {
                        break 'decode (
                            written,
                            Some(Error::General(General_Error::Stream_Too_Short)),
                        );
                    }
                    stored = len as isize;
                    state = Inflate_State::Copy;
                }
                Inflate_State::Copy => {
                    if stream {
                        while stored > 0 {
                            if windowed && written >= high_water_abs {
                                break 'decode (written, None);
                            }
                            if s.position as usize == s.input.len() {
                                let result = inflate_fill(ctx, &mut s, 1);
                                if let Some(err) = result.1 {
                                    s.input_err = Some(err);
                                }
                                if s.position == s.input.len() as isize {
                                    break 'decode (
                                        written,
                                        Some(Error::General(General_Error::Stream_Too_Short)),
                                    );
                                }
                            }
                            let mut n = stored;
                            let left = s.input.len() as isize - s.position;
                            if n > left {
                                n = left;
                            }
                            if windowed {
                                let room = high_water_abs as isize - written as isize;
                                if n > room {
                                    n = room;
                                }
                            }
                            if n > 0 {
                                let need = written + n as usize;
                                match inflate_grow_output(
                                    output,
                                    origin_abs,
                                    &mut capacity,
                                    need,
                                    limit_abs,
                                    growable,
                                ) {
                                    Ok(()) => {}
                                    Err(err) => break 'decode (written, Some(err)),
                                }
                                let src = s.position as usize;
                                let mut j = 0;
                                while j < n as usize {
                                    output[written + j] = s.input[src + j];
                                    j += 1;
                                }
                                s.position += n;
                                written += n as usize;
                                stored -= n;
                            } else if !windowed {
                                break;
                            } else {
                                break;
                            }
                        }
                    } else if windowed {
                        while stored > 0 {
                            if written >= high_water_abs {
                                break 'decode (written, None);
                            }
                            if s.position as usize == s.input.len() {
                                break 'decode (
                                    written,
                                    Some(Error::General(General_Error::Stream_Too_Short)),
                                );
                            }
                            let mut n = stored;
                            let room = high_water_abs as isize - written as isize;
                            if n > room {
                                n = room;
                            }
                            let left = s.input.len() as isize - s.position;
                            if n > left {
                                n = left;
                            }
                            if n > 0 {
                                let need = written + n as usize;
                                match inflate_grow_output(
                                    output,
                                    origin_abs,
                                    &mut capacity,
                                    need,
                                    limit_abs,
                                    growable,
                                ) {
                                    Ok(()) => {}
                                    Err(err) => break 'decode (written, Some(err)),
                                }
                                let src = s.position as usize;
                                let mut j = 0;
                                while j < n as usize {
                                    output[written + j] = s.input[src + j];
                                    j += 1;
                                }
                                s.position += n;
                                written += n as usize;
                                stored -= n;
                            } else {
                                break;
                            }
                        }
                    } else {
                        let mut n = stored;
                        let left = s.input.len() as isize - s.position;
                        if n > left {
                            n = left;
                        }
                        if n > 0 {
                            let need = written + n as usize;
                            match inflate_grow_output(
                                output,
                                origin_abs,
                                &mut capacity,
                                need,
                                limit_abs,
                                growable,
                            ) {
                                Ok(()) => {}
                                Err(err) => break 'decode (written, Some(err)),
                            }
                            let src = s.position as usize;
                            let mut j = 0;
                            while j < n as usize {
                                output[written + j] = s.input[src + j];
                                j += 1;
                            }
                            s.position += n;
                            written += n as usize;
                            stored -= n;
                        }
                        if stored > 0 {
                            break 'decode (
                                written,
                                Some(Error::General(General_Error::Stream_Too_Short)),
                            );
                        }
                    }
                    if last != 0 {
                        state = Inflate_State::Done;
                        break 'decode (written, None);
                    }
                    state = Inflate_State::Header;
                }
                Inflate_State::Fixed => {
                    if !fixed_loaded {
                        if d64 {
                            let mut i = 0;
                            while i < INFLATE64_FIXED_LITERAL_ENTRIES.len() {
                                literals[i] = INFLATE64_FIXED_LITERAL_ENTRIES[i];
                                i += 1;
                            }
                            i = 0;
                            while i < INFLATE64_FIXED_DISTANCE_ENTRIES.len() {
                                distances[i] = INFLATE64_FIXED_DISTANCE_ENTRIES[i];
                                i += 1;
                            }
                        } else {
                            let mut i = 0;
                            while i < INFLATE_FIXED_LITERAL_ENTRIES.len() {
                                literals[i] = INFLATE_FIXED_LITERAL_ENTRIES[i];
                                i += 1;
                            }
                            i = 0;
                            while i < INFLATE_FIXED_DISTANCE_ENTRIES.len() {
                                distances[i] = INFLATE_FIXED_DISTANCE_ENTRIES[i];
                                i += 1;
                            }
                        }
                        fixed_loaded = true;
                    }
                    state = Inflate_State::Block;
                }
                Inflate_State::Dynamic => {
                    let mut precode_table = [0u32; INFLATE_PRECODE_TABLE_SIZE];
                    let mut precode_lengths = [0u8; 19];
                    let mut lengths = [0u8; 288 + 32];
                    inflate_refill(&mut s, ctx, written, stream);
                    let literal_count = 257 + inflate_get_no_refill(&mut s, 5);
                    let distance_count = 1 + inflate_get_no_refill(&mut s, 5);
                    let precode_count = 4 + inflate_get_no_refill(&mut s, 4);
                    if literal_count > 286 || distance_count > distance_symbols {
                        break 'decode (
                            written,
                            Some(Error::Deflate(Deflate_Error::Huffman_Bad_Sizes)),
                        );
                    }
                    let mut n: i32 = 0;
                    while n < precode_count {
                        let idx = DEFLATE_PRECODE_ORDER[n as usize] as usize;
                        precode_lengths[idx] = inflate_get(&mut s, ctx, written, 3, stream) as u8;
                        n += 1;
                    }
                    if !inflate_build(
                        &mut precode_table,
                        &precode_lengths,
                        7,
                        7,
                        -1,
                        Inflate_Table_Kind::Precode,
                    ) {
                        break 'decode (
                            written,
                            Some(Error::Deflate(Deflate_Error::Huffman_Bad_Code_Lengths)),
                        );
                    }
                    n = 0;
                    while n < literal_count + distance_count {
                        inflate_refill(&mut s, ctx, written, stream);
                        let symbol = inflate_decode(&mut s, &precode_table, 7);
                        match symbol {
                            16 => {
                                let count = 3 + inflate_get(&mut s, ctx, written, 2, stream);
                                if n == 0 || n + count > literal_count + distance_count {
                                    break 'decode (
                                        written,
                                        Some(Error::Deflate(
                                            Deflate_Error::Huffman_Bad_Code_Lengths,
                                        )),
                                    );
                                }
                                let mut i = count;
                                while i != 0 {
                                    lengths[n as usize] = lengths[(n - 1) as usize];
                                    i -= 1;
                                    n += 1;
                                }
                            }
                            17 => {
                                let count = 3 + inflate_get(&mut s, ctx, written, 3, stream);
                                if n + count > literal_count + distance_count {
                                    break 'decode (
                                        written,
                                        Some(Error::Deflate(
                                            Deflate_Error::Huffman_Bad_Code_Lengths,
                                        )),
                                    );
                                }
                                let mut i = count;
                                while i != 0 {
                                    lengths[n as usize] = 0;
                                    i -= 1;
                                    n += 1;
                                }
                            }
                            18 => {
                                let count = 11 + inflate_get(&mut s, ctx, written, 7, stream);
                                if n + count > literal_count + distance_count {
                                    break 'decode (
                                        written,
                                        Some(Error::Deflate(
                                            Deflate_Error::Huffman_Bad_Code_Lengths,
                                        )),
                                    );
                                }
                                let mut i = count;
                                while i != 0 {
                                    lengths[n as usize] = 0;
                                    i -= 1;
                                    n += 1;
                                }
                            }
                            _ => {
                                if symbol < 0 || symbol > 15 {
                                    break 'decode (
                                        written,
                                        Some(Error::Deflate(
                                            Deflate_Error::Huffman_Bad_Code_Lengths,
                                        )),
                                    );
                                }
                                lengths[n as usize] = symbol as u8;
                                n += 1;
                            }
                        }
                    }
                    if lengths[256] == 0 {
                        break 'decode (
                            written,
                            Some(Error::Deflate(Deflate_Error::Huffman_Bad_Code_Lengths)),
                        );
                    }
                    if !inflate_build(
                        &mut literals,
                        &lengths[..literal_count as usize],
                        10,
                        15,
                        INFLATE_BAD_LITERAL,
                        literal_kind,
                    ) {
                        break 'decode (
                            written,
                            Some(Error::Deflate(Deflate_Error::Huffman_Bad_Code_Lengths)),
                        );
                    }
                    if !inflate_build(
                        &mut distances,
                        &lengths[literal_count as usize..(literal_count + distance_count) as usize],
                        8,
                        15,
                        bad_distance,
                        distance_kind,
                    ) {
                        break 'decode (
                            written,
                            Some(Error::Deflate(Deflate_Error::Huffman_Bad_Code_Lengths)),
                        );
                    }
                    fixed_loaded = false;
                    state = Inflate_State::Block;
                }
                Inflate_State::Block => {
                    'block_loop: loop {
                        if windowed && written >= high_water_abs {
                            break 'decode (written, None);
                        }
                        if inflate_refill(&mut s, ctx, written, stream) {
                            break 'decode (
                                written,
                                Some(Error::General(General_Error::Stream_Too_Short)),
                            );
                        }
                        let mut entry = inflate_entry(&mut s, &literals, 10);
                        let mut length: usize = 0;
                        if (entry as i32) < 0 {
                            // Literal
                            inflate_skip(&mut s, entry);
                            let need = written + 1;
                            match inflate_grow_output(
                                output,
                                origin_abs,
                                &mut capacity,
                                need,
                                limit_abs,
                                growable,
                            ) {
                                Ok(()) => {}
                                Err(err) => break 'decode (written, Some(err)),
                            }
                            if written < capacity && written < output.len() {
                                output[written] = (entry >> 16) as u8;
                                written += 1;
                            } else {
                                break 'decode (
                                    written,
                                    Some(Error::General(General_Error::Output_Too_Short)),
                                );
                            }
                            entry = inflate_entry(&mut s, &literals, 10);
                            if (entry as i32) < 0 {
                                inflate_skip(&mut s, entry);
                                let need2 = written + 1;
                                match inflate_grow_output(
                                    output,
                                    origin_abs,
                                    &mut capacity,
                                    need2,
                                    limit_abs,
                                    growable,
                                ) {
                                    Ok(()) => {}
                                    Err(err) => break 'decode (written, Some(err)),
                                }
                                if written < capacity && written < output.len() {
                                    output[written] = (entry >> 16) as u8;
                                    written += 1;
                                } else {
                                    break 'decode (
                                        written,
                                        Some(Error::General(General_Error::Output_Too_Short)),
                                    );
                                }
                                continue 'block_loop;
                            }
                            inflate_skip_code(&mut s, entry);
                            if inflate_refill(&mut s, ctx, written, stream) {
                                break 'decode (
                                    written,
                                    Some(Error::General(General_Error::Stream_Too_Short)),
                                );
                            }
                            if entry & INFLATE_ENTRY_EXCEPTIONAL == 0 {
                                length = inflate_take_extra(&mut s, entry);
                            }
                        } else if entry & INFLATE_ENTRY_EXCEPTIONAL == 0 {
                            length = inflate_take(&mut s, entry);
                        } else {
                            inflate_skip(&mut s, entry);
                        }
                        if entry & INFLATE_ENTRY_EXCEPTIONAL != 0 {
                            s.bit_count &= 63;
                            if entry & INFLATE_ENTRY_END != 0 {
                                if last != 0 {
                                    if inflate_overrun(&s) {
                                        break 'decode (
                                            written,
                                            Some(Error::General(General_Error::Stream_Too_Short)),
                                        );
                                    }
                                    state = Inflate_State::Done;
                                    break 'decode (written, None);
                                }
                                state = Inflate_State::Header;
                                break 'block_loop;
                            }
                            if d64 {
                                if entry & INFLATE_ENTRY_LONG == 0 {
                                    break 'decode (
                                        written,
                                        Some(Error::Deflate(Deflate_Error::Bad_Huffman_Code)),
                                    );
                                }
                                length = (entry >> 16) as usize
                                    + inflate_get_no_refill(&mut s, 16) as usize;
                                if inflate_refill(&mut s, ctx, written, stream) {
                                    break 'decode (
                                        written,
                                        Some(Error::General(General_Error::Stream_Too_Short)),
                                    );
                                }
                            } else {
                                break 'decode (
                                    written,
                                    Some(Error::Deflate(Deflate_Error::Bad_Huffman_Code)),
                                );
                            }
                        }
                        // Distance
                        let distance_entry = inflate_entry(&mut s, &distances, 8);
                        if distance_entry & INFLATE_ENTRY_EXCEPTIONAL != 0 {
                            let mut tmp = s.bit_buffer;
                            tmp >>= distance_entry & 63;
                            s.bit_buffer = tmp;
                            s.bit_count -= (distance_entry & 63) as i32;
                            break 'decode (
                                written,
                                Some(Error::Deflate(Deflate_Error::Bad_Huffman_Code)),
                            );
                        }
                        let distance = inflate_take(&mut s, distance_entry);
                        let relative_written = written - origin_abs;
                        if distance > relative_written {
                            break 'decode (
                                written,
                                Some(Error::Deflate(Deflate_Error::Bad_Distance)),
                            );
                        }
                        let match_end = written + length;
                        match inflate_grow_output(
                            output,
                            origin_abs,
                            &mut capacity,
                            match_end,
                            limit_abs,
                            growable,
                        ) {
                            Ok(()) => {}
                            Err(err) => break 'decode (written, Some(err)),
                        }
                        if match_end > capacity || match_end > output.len() {
                            break 'decode (
                                written,
                                Some(Error::General(General_Error::Output_Too_Short)),
                            );
                        }
                        let mut j: usize = 0;
                        while j < length {
                            let src = written - distance + j;
                            output[written + j] = output[src];
                            j += 1;
                        }
                        written = match_end;
                    }
                }
                Inflate_State::Done => {
                    break 'decode (written, None);
                }
            }
        }
    };

    let (final_written, mut err) = outcome;
    s.bit_count &= 63;
    let finished = err.is_some() || state == Inflate_State::Done || !windowed;
    if err.is_none() {
        if checked < final_written {
            inflate_update_checksum(checksum, digest, &output[checked..final_written]);
        }
    }
    if finished {
        inflate_finish_context(ctx, &s);
    }
    d.s = s;
    d.state = state;
    d.last = last;
    d.stored = stored;
    d.fixed_loaded = fixed_loaded;
    d.literals = literals;
    d.distances = distances;
    return (final_written, err.take());
}

fn inflate_initial_size(size_hint: isize, input_size: isize, expansion_max: isize) -> isize {
    let mut bound: isize = -1;
    if input_size >= 0 && input_size < isize::MAX / expansion_max {
        bound = expansion_max * input_size;
    }
    let reserved = output_reservation(size_hint, bound, input_size);
    if reserved < INFLATE_INITIAL_SIZE_MIN {
        return INFLATE_INITIAL_SIZE_MIN;
    }
    return reserved;
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn inflate_to_buffer<'a>(
    z: &mut Context,
    expected_output_size: isize,
    p: &mut Inflate_Progress<'a>,
    start: usize,
    size_hint: isize,
    checksum: Inflate_Checksum,
    digest: &mut u32,
    d64: bool,
) -> (usize, Option<Error>) {
    if z.output.is_none() {
        return (
            start,
            Some(Error::General(General_Error::Incompatible_Options)),
        );
    }
    let expected = declared_size(expected_output_size, -1);
    let mut limit = output_limit(&p.options);
    let mut hint: isize = if size_hint > start as isize {
        size_hint - start as isize
    } else {
        -1
    };
    if expected >= 0 {
        if expected > limit {
            return (start, Some(Error::General(General_Error::Output_Too_Short)));
        }
        limit = expected;
        hint = expected - start as isize;
    }
    limit -= start as isize;
    if limit < 0 {
        return (start, Some(Error::General(General_Error::Output_Too_Short)));
    }
    let input_size_value = input_size(z);
    let expansion_max = if d64 {
        DEFLATE64_EXPANSION_MAX
    } else {
        DEFLATE_EXPANSION_MAX
    };
    let mut initial = inflate_initial_size(hint, input_size_value, expansion_max);
    if initial > limit {
        initial = limit;
    }
    if initial < 0 {
        initial = 0;
    }
    let mut buffer = match z.output.take() {
        Some(buffer) => buffer,
        None => Vec::new(),
    };
    let target_len = start + initial as usize;
    if buffer.capacity() < target_len {
        buffer.reserve_exact(target_len - buffer.len());
    }
    buffer.resize(target_len, 0);
    let limit_abs = start + limit as usize;

    let mut d = Inflate_Decoder {
        literals: [0u32; INFLATE_LITERAL_TABLE_SIZE],
        distances: [0u32; INFLATE_DISTANCE_TABLE_SIZE],
        s: Inflate::default(),
        stored: 0,
        mark: 0,
        last: 0,
        state: Inflate_State::Header,
        fixed_loaded: false,
    };
    inflate_decoder_init(&mut d, z);
    p.start = start as i64;
    d.mark = inflate_progress_mark(p);
    let memory = is_memory_context(z);
    let capacity_initial = buffer.len();
    let (mut written, mut err) = inflate_decompress(
        &mut d,
        z,
        &mut buffer,
        start,
        capacity_initial,
        limit_abs,
        start,
        isize::MAX as usize,
        checksum,
        digest,
        !memory,
        d64,
        false,
        true,
        p,
    );
    p.bytes_in += inflate_consumed(&d.s);
    if err.is_some() && inflate_overrun(&d.s) {
        err = Some(Error::General(General_Error::Stream_Too_Short));
        if d.s.checkpoint >= 0 && (d.s.checkpoint as usize) < written {
            written = d.s.checkpoint as usize;
        }
    }
    if inflate_is_general(err, General_Error::Stream_Too_Short) {
        if let Some(input_err) = d.s.input_err {
            err = Some(Error::Io(input_err));
        }
    }
    if inflate_is_general(err, General_Error::Output_Too_Short) {
        if expected >= 0 {
            err = Some(Error::General(General_Error::Size_Mismatch));
        }
    }
    buffer.resize(written, 0);
    z.bytes_written = written as i64;
    z.output = Some(buffer);
    return (written, err);
}

/// decompress_raw_from_context decompresses raw Deflate from a Context into its output vector.
pub fn decompress_raw_from_context<'a>(
    z: &mut Context,
    expected_output_size: isize,
    options: Options<'a>,
) -> Result<(), Error> {
    let mut p = Inflate_Progress {
        options: Options::default(),
        bytes_in: 0,
        start: 0,
        total_in: -1,
        total_out: -1,
        next: i64::MAX,
    };
    match inflate_progress_init(&mut p, z, expected_output_size, options) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let mut digest: u32 = 1;
    let (written, err) = inflate_to_buffer(
        z,
        expected_output_size,
        &mut p,
        0,
        -1,
        Inflate_Checksum::None,
        &mut digest,
        false,
    );
    if let Some(err) = err {
        return Err(err);
    }
    let expected = declared_size(expected_output_size, -1);
    if expected >= 0 && written != expected as usize {
        return Err(Error::General(General_Error::Size_Mismatch));
    }
    let bytes_in = p.bytes_in;
    return inflate_progress_step(&mut p, bytes_in, written as i64);
}

/// decompress_raw decompresses raw Deflate from a byte slice into a dynamic vector.
pub fn decompress_raw<'a>(
    output: &mut Vec<u8>,
    input: &[u8],
    expected_output_size: isize,
    options: Options<'a>,
) -> Result<(), Error> {
    let mut z = init_context_from_slice(input);
    let old = std::mem::take(output);
    z.output = Some(old);
    let result = decompress_raw_from_context(&mut z, expected_output_size, options);
    match z.output.take() {
        Some(buffer) => {
            *output = buffer;
        }
        None => {
            output.clear();
        }
    }
    return result;
}

/// decompress_zlib_from_context decompresses a zlib stream from a Context into its output vector.
pub fn decompress_zlib_from_context<'a>(
    z: &mut Context,
    expected_output_size: isize,
    options: Options<'a>,
) -> Result<(), Error> {
    let mut p = Inflate_Progress {
        options: Options::default(),
        bytes_in: 0,
        start: 0,
        total_in: -1,
        total_out: -1,
        next: i64::MAX,
    };
    match inflate_progress_init(&mut p, z, expected_output_size, options) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    match inflate_zlib_header(z) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    p.bytes_in = ZLIB_HEADER_SIZE as i64;
    let mut digest: u32 = 1;
    let (written, err) = inflate_to_buffer(
        z,
        expected_output_size,
        &mut p,
        0,
        -1,
        Inflate_Checksum::Adler32,
        &mut digest,
        false,
    );
    if let Some(err) = err {
        return Err(err);
    }
    let adler = match read_u32_be(z) {
        Ok(value) => value,
        Err(io_err) => return Err(inflate_input_error(io_err)),
    };
    p.bytes_in += 4;
    if digest != adler {
        return Err(Error::General(General_Error::Checksum_Failed));
    }
    let expected = declared_size(expected_output_size, -1);
    if expected >= 0 && written != expected as usize {
        return Err(Error::General(General_Error::Size_Mismatch));
    }
    let bytes_in = p.bytes_in;
    return inflate_progress_step(&mut p, bytes_in, written as i64);
}

/// decompress_zlib decompresses a zlib stream from a byte slice into a dynamic vector.
pub fn decompress_zlib<'a>(
    output: &mut Vec<u8>,
    input: &[u8],
    expected_output_size: isize,
    options: Options<'a>,
) -> Result<(), Error> {
    let mut z = init_context_from_slice(input);
    let old = std::mem::take(output);
    z.output = Some(old);
    let result = decompress_zlib_from_context(&mut z, expected_output_size, options);
    match z.output.take() {
        Some(buffer) => {
            *output = buffer;
        }
        None => {
            output.clear();
        }
    }
    return result;
}

/// decompress_raw64_from_context decompresses raw Deflate64 from a Context into its output vector.
pub fn decompress_raw64_from_context<'a>(
    z: &mut Context,
    expected_output_size: isize,
    options: Options<'a>,
) -> Result<(), Error> {
    let mut p = Inflate_Progress {
        options: Options::default(),
        bytes_in: 0,
        start: 0,
        total_in: -1,
        total_out: -1,
        next: i64::MAX,
    };
    match inflate_progress_init(&mut p, z, expected_output_size, options) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let mut digest: u32 = 0;
    let (written, err) = inflate_to_buffer(
        z,
        expected_output_size,
        &mut p,
        0,
        -1,
        Inflate_Checksum::None,
        &mut digest,
        true,
    );
    if let Some(err) = err {
        return Err(err);
    }
    let expected = declared_size(expected_output_size, -1);
    if expected >= 0 && written != expected as usize {
        return Err(Error::General(General_Error::Size_Mismatch));
    }
    let bytes_in = p.bytes_in;
    return inflate_progress_step(&mut p, bytes_in, written as i64);
}

/// decompress_raw64 decompresses raw Deflate64 from a byte slice into a dynamic vector.
pub fn decompress_raw64<'a>(
    output: &mut Vec<u8>,
    input: &[u8],
    expected_output_size: isize,
    options: Options<'a>,
) -> Result<(), Error> {
    let mut z = init_context_from_slice(input);
    let old = std::mem::take(output);
    z.output = Some(old);
    let result = decompress_raw64_from_context(&mut z, expected_output_size, options);
    match z.output.take() {
        Some(buffer) => {
            *output = buffer;
        }
        None => {
            output.clear();
        }
    }
    return result;
}

/// Reader decompresses as it is read; set one up with `reader_init`.
pub struct Reader<'o> {
    /// The decoder tables and state.
    pub decoder: Inflate_Decoder,
    /// The input context (owned so the reader can be stored in a decoder enum).
    pub z: Context,
    /// Output, with the history before it.
    pub window: Vec<u8>,
    /// Bytes decoded into `window`.
    pub written: usize,
    /// Bytes of `window` already read.
    pub flushed: usize,
    /// `window` slides once `written` reaches this.
    pub high_water: usize,
    /// History size.
    pub history: usize,
    /// The most output allowed, or -1.
    pub limit: i64,
    /// The expected output size, or -1.
    pub declared: i64,
    /// Bytes decoded.
    pub total: i64,
    /// Bytes decoded in the current gzip member.
    pub member: i64,
    /// Progress reporting.
    pub progress: Inflate_Progress<'o>,
    /// The first error, returned by every later read.
    pub err: Option<Error>,
    /// The zlib or gzip checksum so far.
    pub digest: u32,
    /// Stream format.
    pub format: Format,
    /// Whether the whole stream finished.
    pub done: bool,
    /// Whether `window` was allocated by the reader.
    pub owns_window: bool,
}

/// reader_init sets up a Reader that decompresses from a Context as it is read. It reads the zlib or gzip header now.
pub fn reader_init<'o>(
    mut z: Context,
    format: Format,
    expected_output_size: isize,
    options: Options<'o>,
) -> Result<Reader<'o>, Error> {
    if options.max_output_size < 0 {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    if options.max_memory < 0 || options.chunk_size < 0 || options.progress_interval < 0 {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    let expected = declared_size(expected_output_size, -1) as i64;
    let mut limit: i64 = -1;
    if options.max_output_size > 0 {
        limit = options.max_output_size as i64;
    }
    let declared = expected;
    if expected >= 0 {
        if limit >= 0 && expected > limit {
            return Err(Error::General(General_Error::Output_Too_Short));
        }
        limit = expected;
    }
    let progress_interval_value = progress_interval(&options) as i64;
    let mut progress = Inflate_Progress {
        options: options,
        bytes_in: 0,
        start: 0,
        total_in: -1,
        total_out: -1,
        next: i64::MAX,
    };
    if progress.options.progress.is_some() {
        progress.total_in = input_size(&mut z) as i64;
        progress.total_out = declared_size(expected_output_size, -1) as i64;
        progress.next = progress_interval_value;
    }
    let mut digest: u32 = 0;
    match format {
        Format::Raw | Format::Raw64 => {}
        Format::Zlib => {
            match inflate_zlib_header(&mut z) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            digest = 1;
            progress.bytes_in = ZLIB_HEADER_SIZE as i64;
        }
        Format::Gzip => match inflate_gzip_header(&mut z) {
            Ok(result) => {
                let (_header, header_size) = result;
                progress.bytes_in = header_size as i64;
            }
            Err(err) => return Err(err),
        },
    }
    let mut decoder = Inflate_Decoder {
        literals: [0u32; INFLATE_LITERAL_TABLE_SIZE],
        distances: [0u32; INFLATE_DISTANCE_TABLE_SIZE],
        s: Inflate::default(),
        stored: 0,
        mark: 0,
        last: 0,
        state: Inflate_State::Header,
        fixed_loaded: false,
    };
    inflate_decoder_init(&mut decoder, &mut z);

    let d64 = format == Format::Raw64;
    let history: i64 = if d64 {
        DEFLATE64_WINDOW_SIZE as i64
    } else {
        DEFLATE_WINDOW_SIZE as i64
    };
    let slack: i64 = if d64 {
        DEFLATE64_MATCH_MAX as i64
    } else {
        DEFLATE_MATCH_MAX as i64
    } + INFLATE_COPY_MARGIN as i64;
    let chunk: i64 = if progress.options.chunk_size > 0 {
        progress.options.chunk_size as i64
    } else {
        INFLATE_CHUNK_SIZE as i64
    };
    let mut size = history + chunk + slack;
    let mut sliding = true;
    if limit >= 0 && limit <= size {
        size = limit;
        sliding = false;
    }
    let provided = std::mem::take(&mut progress.options.buffer);
    let had_buffer = !provided.is_empty();
    let mut window: Vec<u8> = Vec::new();
    let mut owns_window = false;
    if had_buffer {
        if sliding || (provided.len() as i64) < size {
            size = provided.len() as i64;
            sliding = true;
        }
        window = provided;
        if (window.len() as i64) > size {
            window.truncate(size as usize);
        }
    } else if size > memory_limit(&progress.options) as i64 {
        size = memory_limit(&progress.options) as i64;
        sliding = true;
    }
    let high_water: usize;
    if sliding {
        if size - slack <= history {
            if had_buffer {
                return Err(Error::General(General_Error::Incompatible_Options));
            }
            return Err(Error::General(General_Error::Memory_Limit_Exceeded));
        }
        high_water = (size - slack) as usize;
    } else {
        high_water = isize::MAX as usize;
    }
    if !had_buffer {
        if size < 0 {
            return Err(Error::General(General_Error::Memory_Limit_Exceeded));
        }
        window = vec![0u8; size as usize];
        owns_window = true;
    }
    let reader = Reader {
        decoder: decoder,
        z: z,
        window: window,
        written: 0,
        flushed: 0,
        high_water: high_water,
        history: history as usize,
        limit: limit,
        declared: declared,
        total: 0,
        member: 0,
        progress: progress,
        err: None,
        digest: digest,
        format: format,
        done: false,
        owns_window: owns_window,
    };
    return Ok(reader);
}

/// reader_destroy frees a Reader's window, unless it came from `options.buffer`; the context is left alone.
pub fn reader_destroy<'o>(r: &mut Reader<'o>) {
    if r.owns_window {
        r.window.clear();
    }
    r.window = Vec::new();
    r.written = 0;
    r.flushed = 0;
    r.owns_window = false;
    return;
}

fn inflate_stream_fill<'o>(r: &mut Reader<'o>) -> Result<(), Error> {
    if r.decoder.state == Inflate_State::Done {
        match inflate_gzip_header(&mut r.z) {
            Ok(result) => {
                let (_header, header_size) = result;
                r.progress.bytes_in += header_size as i64;
            }
            Err(err) => return Err(err),
        }
        inflate_decoder_init(&mut r.decoder, &mut r.z);
        r.written = 0;
        r.flushed = 0;
        r.member = 0;
        r.digest = 0;
    } else if r.written >= r.high_water && r.high_water != usize::MAX {
        let mut keep = r.written;
        if keep > r.history {
            keep = r.history;
        }
        let start = r.written - keep;
        let mut i = 0;
        while i < keep {
            r.window[i] = r.window[start + i];
            i += 1;
        }
        r.written = keep;
        r.flushed = keep;
    }

    let from = r.written;
    let mut capacity = r.window.len();
    if r.limit >= 0 {
        let remaining = r.limit - r.total;
        if remaining < (capacity - from) as i64 {
            capacity = from + remaining as usize;
        }
    }
    let checksum = match r.format {
        Format::Raw | Format::Raw64 => Inflate_Checksum::None,
        Format::Zlib => Inflate_Checksum::Adler32,
        Format::Gzip => Inflate_Checksum::CRC32,
    };
    let d64 = r.format == Format::Raw64;
    let memory = is_memory_context(&r.z);
    let windowed = true;
    let (mut written, mut err) = inflate_decompress(
        &mut r.decoder,
        &mut r.z,
        &mut r.window,
        0,
        capacity,
        usize::MAX,
        from,
        r.high_water,
        checksum,
        &mut r.digest,
        !memory,
        d64,
        windowed,
        false,
        &mut r.progress,
    );
    if inflate_overrun(&r.decoder.s) {
        err = Some(Error::General(General_Error::Stream_Too_Short));
        if r.decoder.s.checkpoint >= 0 && (r.decoder.s.checkpoint as usize) < written {
            written = r.decoder.s.checkpoint as usize;
        }
    }
    if inflate_is_general(err, General_Error::Stream_Too_Short) {
        if let Some(input_err) = r.decoder.s.input_err {
            err = Some(Error::Io(input_err));
        }
    }
    if inflate_is_general(err, General_Error::Output_Too_Short) {
        if r.declared >= 0 {
            err = Some(Error::General(General_Error::Size_Mismatch));
        }
    }
    r.written = written;
    r.total += (written - from) as i64;
    r.member += (written - from) as i64;
    r.z.bytes_written = r.total;
    if err.is_some() || r.decoder.state != Inflate_State::Done {
        if let Some(err) = err {
            return Err(err);
        }
        return Ok(());
    }
    r.progress.bytes_in += inflate_consumed(&r.decoder.s);
    match r.format {
        Format::Raw | Format::Raw64 => {
            r.done = true;
        }
        Format::Zlib => {
            let adler = match read_u32_be(&mut r.z) {
                Ok(value) => value,
                Err(io_err) => return Err(inflate_input_error(io_err)),
            };
            r.progress.bytes_in += 4;
            if r.digest != adler {
                return Err(Error::General(General_Error::Checksum_Failed));
            }
            r.done = true;
        }
        Format::Gzip => {
            let crc = match read_u32_le(&mut r.z) {
                Ok(value) => value,
                Err(io_err) => return Err(inflate_input_error(io_err)),
            };
            let size = match read_u32_le(&mut r.z) {
                Ok(value) => value,
                Err(io_err) => return Err(inflate_input_error(io_err)),
            };
            r.progress.bytes_in += GZIP_TRAILER_SIZE as i64;
            if r.digest != crc {
                return Err(Error::GZIP(GZIP_Error::Payload_CRC_Invalid));
            }
            if r.member as u32 != size {
                return Err(Error::GZIP(GZIP_Error::Payload_Length_Invalid));
            }
            let magic_result = peek_u16_le(&mut r.z);
            let done_flag;
            match magic_result {
                Ok(magic) => {
                    done_flag = magic != Gzip_Magic::GZIP as u16;
                }
                Err(io_err) => {
                    if !inflate_input_ended(io_err) {
                        return Err(Error::Io(io_err));
                    }
                    done_flag = true;
                }
            }
            r.done = done_flag;
        }
    }
    if r.done && r.declared >= 0 && r.total != r.declared {
        return Err(Error::General(General_Error::Size_Mismatch));
    }
    return Ok(());
}

/// reader_read reads decompressed data from a Reader. Data decoded before an error is returned first, the error after it.
pub fn reader_read<'o>(r: &mut Reader<'o>, p: &mut [u8]) -> (usize, Option<Error>) {
    let was_done = r.done;
    let mut n: usize = 0;
    while n < p.len() {
        if r.flushed < r.written {
            let mut count = r.written - r.flushed;
            if count > p.len() - n {
                count = p.len() - n;
            }
            let mut i = 0;
            while i < count {
                p[n + i] = r.window[r.flushed + i];
                i += 1;
            }
            r.flushed += count;
            n += count;
        } else if r.done || r.err.is_some() {
            break;
        } else {
            match inflate_stream_fill(r) {
                Ok(()) => {
                    r.err = None;
                }
                Err(err) => {
                    r.err = Some(err);
                }
            }
        }
    }
    if (n > 0 || (r.done && !was_done)) && r.err.is_none() {
        match inflate_reader_progress(r) {
            Ok(()) => {}
            Err(err) => {
                r.err = Some(err);
                r.flushed = r.written;
            }
        }
    }
    if n > 0 || r.flushed < r.written {
        return (n, None);
    }
    if let Some(err) = r.err {
        return (0, Some(err));
    }
    if p.len() > 0 && r.done {
        return (0, Some(Error::Io(IoError::EOF)));
    }
    return (0, None);
}

/// reader_to_stream returns a Stream wrapper over a Reader.
pub fn reader_to_stream<'a, 'o>(r: &'a mut Reader<'o>) -> Reader_Stream<'a, 'o> {
    return Reader_Stream { reader: r };
}

/// Reader_Stream adapts a Reader to the Stream boundary.
pub struct Reader_Stream<'a, 'o> {
    /// The wrapped reader.
    pub reader: &'a mut Reader<'o>,
}

impl<'a, 'o> Reader_Stream<'a, 'o> {
    /// read decompresses into `p`.
    pub fn read(&mut self, p: &mut [u8]) -> (usize, IoError) {
        let result = reader_read(self.reader, p);
        let n = result.0;
        match result.1 {
            None => return (n, IoError::None),
            Some(value) => match value {
                Error::Io(io_err) => return (n, io_err),
                Error::General(_) => return (n, IoError::Unknown),
                Error::Deflate(_) => return (n, IoError::Unknown),
                Error::ZLIB(_) => return (n, IoError::Unknown),
                Error::GZIP(_) => return (n, IoError::Unknown),
            },
        }
    }
    /// destroy frees the reader.
    pub fn destroy(&mut self) {
        reader_destroy(self.reader);
        return;
    }
}

impl<'a, 'o> Stream for Reader_Stream<'a, 'o> {
    fn read(&mut self, p: &mut [u8]) -> (usize, IoError) {
        return Reader_Stream::read(self, p);
    }
    fn write(&mut self, _p: &[u8]) -> (usize, IoError) {
        return (0, IoError::Unsupported);
    }
    fn seek(&mut self, _offset: i64, _whence: Seek_From) -> (i64, IoError) {
        return (0, IoError::Unsupported);
    }
    fn size(&mut self) -> (i64, IoError) {
        return (0, IoError::Unsupported);
    }
    fn query(&mut self) -> Stream_Mode_Set {
        let mut modes = Stream_Mode_Set(0);
        modes.insert(Stream_Mode::Read);
        modes.insert(Stream_Mode::Destroy);
        modes.insert(Stream_Mode::Query);
        return modes;
    }
}

pub(crate) fn inflate_stream_to_writer<'a>(
    w: &mut dyn Stream,
    z: Context,
    format: Format,
    expected_output_size: isize,
    options: Options<'a>,
) -> Result<usize, Error> {
    let mut r = match reader_init(z, format, expected_output_size, options) {
        Ok(reader) => reader,
        Err(err) => return Err(err),
    };
    loop {
        if r.done {
            break;
        }
        let fill_result = inflate_stream_fill(&mut r);
        let produced = r.written > r.flushed;
        if produced {
            let (written, io_err) = w.write(&r.window[r.flushed..r.written]);
            if io_err != IoError::None {
                reader_destroy(&mut r);
                return Err(Error::Io(io_err));
            }
            if written != r.written - r.flushed {
                reader_destroy(&mut r);
                return Err(Error::Io(IoError::Short_Write));
            }
            r.flushed = r.written;
        }
        match fill_result {
            Ok(()) => {}
            Err(err) => {
                reader_destroy(&mut r);
                return Err(err);
            }
        }
        if produced || r.done {
            match inflate_reader_progress(&mut r) {
                Ok(()) => {}
                Err(err) => {
                    reader_destroy(&mut r);
                    return Err(err);
                }
            }
        }
    }
    let unread = r.z.window().len();
    reader_destroy(&mut r);
    return Ok(unread);
}

/// decompress_raw_to_writer decompresses raw Deflate from a Context to a Stream.
pub fn decompress_raw_to_writer<'a>(
    w: &mut dyn Stream,
    z: Context,
    expected_output_size: isize,
    options: Options<'a>,
) -> Result<(), Error> {
    let result = inflate_stream_to_writer(w, z, Format::Raw, expected_output_size, options);
    match result {
        Ok(_) => return Ok(()),
        Err(err) => return Err(err),
    }
}

/// Decompresses raw Deflate and returns the number of unread input bytes.
pub fn decompress_raw_to_writer_unread<'a>(
    w: &mut dyn Stream,
    z: Context,
    expected_output_size: isize,
    options: Options<'a>,
) -> Result<usize, Error> {
    return inflate_stream_to_writer(w, z, Format::Raw, expected_output_size, options);
}

/// decompress_zlib_to_writer decompresses a zlib stream from a Context to a Stream.
pub fn decompress_zlib_to_writer<'a>(
    w: &mut dyn Stream,
    z: Context,
    expected_output_size: isize,
    options: Options<'a>,
) -> Result<(), Error> {
    let result = inflate_stream_to_writer(w, z, Format::Zlib, expected_output_size, options);
    match result {
        Ok(_) => return Ok(()),
        Err(err) => return Err(err),
    }
}

/// decompress_raw64_to_writer decompresses raw Deflate64 from a Context to a Stream.
pub fn decompress_raw64_to_writer<'a>(
    w: &mut dyn Stream,
    z: Context,
    expected_output_size: isize,
    options: Options<'a>,
) -> Result<(), Error> {
    let result = inflate_stream_to_writer(w, z, Format::Raw64, expected_output_size, options);
    match result {
        Ok(_) => return Ok(()),
        Err(err) => return Err(err),
    }
}

/// Decompresses raw Deflate64 and returns the number of unread input bytes.
pub fn decompress_raw64_to_writer_unread<'a>(
    w: &mut dyn Stream,
    z: Context,
    expected_output_size: isize,
    options: Options<'a>,
) -> Result<usize, Error> {
    return inflate_stream_to_writer(w, z, Format::Raw64, expected_output_size, options);
}

///
pub fn decompress_raw_from_bytes<'a>(
    output: &mut Vec<u8>,
    input: &[u8],
    expected_output_size: isize,
    options: Options<'a>,
) -> Result<(), Error> {
    return decompress_raw(output, input, expected_output_size, options);
}

/// decompress_zlib_from_bytes decompresses a zlib stream from a byte slice into a dynamic vector.
pub fn decompress_zlib_from_bytes<'a>(
    output: &mut Vec<u8>,
    input: &[u8],
    expected_output_size: isize,
    options: Options<'a>,
) -> Result<(), Error> {
    return decompress_zlib(output, input, expected_output_size, options);
}

/// decompress_raw64_from_bytes decompresses raw Deflate64 from a byte slice into a dynamic vector.
pub fn decompress_raw64_from_bytes<'a>(
    output: &mut Vec<u8>,
    input: &[u8],
    expected_output_size: isize,
    options: Options<'a>,
) -> Result<(), Error> {
    return decompress_raw64(output, input, expected_output_size, options);
}
