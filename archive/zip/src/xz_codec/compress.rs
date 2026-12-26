//! .xz encoding: stream header, blocks with optional filters, index and footer.
#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::xz_codec::common::*;
use crate::xz_codec::crc::{crc32, crc64_xz};
use crate::xz_codec::filters::*;
use crate::xz_codec::lzma::common as lzma_common;
use crate::xz_codec::lzma::compress as lzma_compress;
use crate::xz_codec::lzma::errors::*;
use crate::xz_codec::lzma::io as lzma_io;
use crate::xz_codec::lzma::io::Compress_Options;
use crate::xz_codec::sha256::Sha256;
use std::cell::Cell;
use std::sync::Arc;

const BLOCK_HEADER_GAP: usize = 64;

/// Returns a level's encoder settings, with a CRC64 check, no filters and the default block size.
pub fn level_options(level: Level) -> Options {
    let mut options = Options::default();
    options.lzma2 = lzma_common::level_options(level);
    options.check = Some(Check::CRC64);
    return options;
}

/// Returns the most bytes `compress` can produce for an input, or -1 if `length` is negative, the settings are invalid or the bound overflows.
pub fn compress_bound(length: i64, level: Level, xz_options: Options) -> i64 {
    if length < 0 {
        return -1;
    }
    let opts = match resolve_options(level, xz_options) {
        Ok(opts) => opts,
        Err(_) => return -1,
    };
    let mut block = length;
    if opts.block_size > 0 && opts.block_size < length {
        block = opts.block_size;
    }
    let blocks: i64;
    if length > 0 {
        blocks = (length - 1) / block + 1;
    } else {
        blocks = 0;
    }
    let per_block_base = lzma_compress::compress_lzma2_bound(block);
    if per_block_base < 0 {
        return -1;
    }
    let per_block = per_block_base + BLOCK_HEADER_GAP as i64 + 3 + 64 + INDEX_RECORD_MAX as i64;
    let overhead = HEADER_SIZE as i64 + FOOTER_SIZE as i64 + 1 + VLI_BYTES_MAX as i64 + 3 + 4;
    if blocks > 0 && per_block > (i64::MAX - overhead) / blocks {
        return -1;
    }
    return blocks * per_block + overhead;
}

struct Sink<'a> {
    dynamic: Option<&'a mut Vec<u8>>,
    slice: &'a mut [u8],
    pos: usize,
    limit: usize,
}

impl<'a> Sink<'a> {
    fn pos(&self) -> usize {
        return self.pos;
    }

    fn range(&self, start: usize, end: usize) -> &[u8] {
        match &self.dynamic {
            Some(v) => return &v[start..end],
            None => return &self.slice[start..end],
        }
    }

    fn take_bytes(&mut self, data: &[u8]) -> Result<(), Error> {
        if data.len() > self.limit - self.pos {
            return Err(general_error(General_Error::Output_Too_Short));
        }
        match &mut self.dynamic {
            Some(v) => {
                v.extend_from_slice(data);
            }
            None => {
                let start = self.pos;
                let mut i: usize = 0;
                while i < data.len() {
                    self.slice[start + i] = data[i];
                    i += 1;
                }
            }
        }
        self.pos += data.len();
        return Ok(());
    }
}

fn put_vli_sink(sink: &mut Sink<'_>, value: u64) -> Result<(), Error> {
    let mut buf = [0u8; VLI_BYTES_MAX];
    let n = write_vli(&mut buf[..], value);
    return sink.take_bytes(&buf[..n]);
}

/// Compresses a buffer as a .xz file into a dynamic array.
pub fn compress_to_dynamic(
    output: &mut Vec<u8>,
    input: &[u8],
    level: Level,
    xz_options: Options,
    options: Compress_Options,
) -> Result<(), Error> {
    let check = check_options(&options);
    match check {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let opts = match resolve_options(level, xz_options) {
        Ok(opts) => opts,
        Err(err) => return Err(err),
    };
    output.clear();
    let limit = lzma_io::output_limit(&options);
    let result;
    {
        let mut sink = Sink {
            dynamic: Some(output),
            slice: &mut [],
            pos: 0,
            limit,
        };
        result = encode(&mut sink, input, opts, &options);
    }
    match result {
        Ok(()) => return Ok(()),
        Err(err) => {
            output.clear();
            return Err(err);
        }
    }
}

/// Compresses a buffer as a .xz file into a slice.
pub fn compress_to_slice(
    output: &mut [u8],
    input: &[u8],
    level: Level,
    xz_options: Options,
    options: Compress_Options,
) -> Result<usize, Error> {
    let check = check_options(&options);
    match check {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let opts = match resolve_options(level, xz_options) {
        Ok(opts) => opts,
        Err(err) => return Err(err),
    };
    let mut limit = output.len();
    if options.max_output_size > 0 && (options.max_output_size as usize) < limit {
        limit = options.max_output_size as usize;
    }
    let mut sink = Sink {
        dynamic: None,
        slice: output,
        pos: 0,
        limit,
    };
    let result = encode(&mut sink, input, opts, &options);
    match result {
        Ok(()) => return Ok(sink.pos),
        Err(err) => return Err(err),
    }
}

/// Compresses a buffer as a .xz file (dynamic output alias).
pub fn compress(
    output: &mut Vec<u8>,
    input: &[u8],
    level: Level,
    xz_options: Options,
    options: Compress_Options,
) -> Result<(), Error> {
    return compress_to_dynamic(output, input, level, xz_options, options);
}

pub(crate) fn resolve_options(level: Level, options: Options) -> Result<Options, Error> {
    let mut opts = options;
    if opts.lzma2.dict_size == 0 {
        opts.lzma2 = lzma_common::level_options(level);
    }
    let check = match opts.check {
        Some(c) => c,
        None => Check::CRC64,
    };
    match check {
        Check::None => {}
        Check::CRC32 => {}
        Check::CRC64 => {}
        Check::SHA256 => {}
        Check::Invalid => {
            return Err(general_error(General_Error::Incompatible_Options));
        }
    }
    opts.check = Some(check);
    if opts.block_size == 0 {
        let mut block: i64 = 3 * (opts.lzma2.dict_size as i64);
        if block < BLOCK_SIZE_MIN as i64 {
            block = BLOCK_SIZE_MIN as i64;
        }
        opts.block_size = block;
    } else if opts.block_size < 0 {
        opts.block_size = -1;
    }
    if opts.filter_count < 0 || opts.filter_count > (FILTERS_MAX - 1) as i64 {
        return Err(xz_error(XZ_Error::Invalid_Filter_Chain));
    }
    let mut i: usize = 0;
    while i < opts.filter_count as usize {
        let f = opts.filters[i];
        match f.id {
            Filter_ID::Delta => {
                let mut state = Delta_State::default();
                if f.delta_distance < 1 || f.delta_distance > 256 {
                    return Err(xz_error(XZ_Error::Invalid_Filter_Chain));
                }
                if !delta_init(&mut state, f.delta_distance as usize) {
                    return Err(xz_error(XZ_Error::Invalid_Filter_Chain));
                }
            }
            Filter_ID::X86
            | Filter_ID::PowerPC
            | Filter_ID::IA64
            | Filter_ID::ARM
            | Filter_ID::ARM_Thumb
            | Filter_ID::SPARC
            | Filter_ID::ARM64
            | Filter_ID::RISCV => {
                let mut state = Branch_State::default();
                if !branch_init(&mut state, branch_arch(f.id), f.start_offset) {
                    return Err(xz_error(XZ_Error::Invalid_Filter_Chain));
                }
            }
            Filter_ID::None | Filter_ID::LZMA2 => {
                return Err(xz_error(XZ_Error::Invalid_Filter_Chain));
            }
        }
        i += 1;
    }
    return Ok(opts);
}

pub(crate) fn branch_arch(id: Filter_ID) -> Branch_Arch {
    match id {
        Filter_ID::PowerPC => return Branch_Arch::PowerPC,
        Filter_ID::IA64 => return Branch_Arch::IA64,
        Filter_ID::ARM => return Branch_Arch::ARM,
        Filter_ID::ARM_Thumb => return Branch_Arch::ARM_Thumb,
        Filter_ID::SPARC => return Branch_Arch::SPARC,
        Filter_ID::ARM64 => return Branch_Arch::ARM64,
        Filter_ID::RISCV => return Branch_Arch::RISCV,
        Filter_ID::X86 => return Branch_Arch::X86,
        Filter_ID::Delta => return Branch_Arch::X86,
        Filter_ID::LZMA2 => return Branch_Arch::X86,
        Filter_ID::None => return Branch_Arch::X86,
    }
}

struct Encode_Progress_Handler {
    options: Compress_Options,
    base_in: i64,
    base_out: i64,
    total_in: i64,
    mark: Cell<i64>,
    interval: i64,
}

impl Encode_Progress_Handler {
    fn report(&self, bytes_in: i64, bytes_out: i64) -> Result<(), Error> {
        let mut mark = bytes_in + self.interval;
        if self.interval > i64::MAX - bytes_in {
            mark = i64::MAX;
        }
        self.mark.set(mark);
        return lzma_io::report_progress(&self.options, bytes_in, bytes_out, self.total_in, -1);
    }
}

impl lzma_io::Progress_Handler for Encode_Progress_Handler {
    fn progress(&self, progress: &lzma_io::Progress) -> bool {
        let bytes_in = self.base_in + progress.bytes_in;
        if bytes_in < self.mark.get() || bytes_in >= self.total_in {
            return false;
        }
        let res = self.report(bytes_in, self.base_out + progress.bytes_out);
        match res {
            Ok(()) => return false,
            Err(_) => return true,
        }
    }
}

fn encode(
    sink: &mut Sink<'_>,
    input: &[u8],
    opts: Options,
    options: &Compress_Options,
) -> Result<(), Error> {
    let check = match opts.check {
        Some(c) => c,
        None => Check::CRC64,
    };
    let check_size = CHECK_SIZES[check as u8 as usize];
    let flags = [0u8, check as u8];

    let mut block_size = input.len();
    if opts.block_size > 0 && (opts.block_size as usize) < input.len() {
        block_size = opts.block_size as usize;
    }
    let scratch_size: usize;
    if opts.filter_count > 0 && !input.is_empty() {
        scratch_size = block_size;
    } else {
        scratch_size = 0;
    }
    let memory = lzma_io::memory_limit(options);
    if scratch_size > memory {
        return Err(general_error(General_Error::Memory_Limit_Exceeded));
    }
    let total_in = input.len() as i64;
    let interval = lzma_io::progress_interval(options);
    let mut inner = Compress_Options::default();
    inner.max_memory = if memory > scratch_size {
        (memory - scratch_size) as i64
    } else {
        1
    };
    if options.progress.is_some() {
        inner.progress_interval = options.progress_interval;
    }

    let mut header = [0u8; HEADER_SIZE];
    let mut i: usize = 0;
    while i < HEADER_MAGIC.len() {
        header[i] = HEADER_MAGIC[i];
        i += 1;
    }
    header[6] = flags[0];
    header[7] = flags[1];
    let hcrc = crc32(&flags[..], 0);
    put_u32_le(&mut header[8..12], hcrc);
    let take_res = sink.take_bytes(&header[..]);
    match take_res {
        Ok(()) => {}
        Err(err) => return Err(err),
    }

    let mut scratch = Vec::new();
    if scratch_size > 0 {
        scratch.resize(scratch_size, 0);
    }
    let mut records: Vec<[u64; 2]> = Vec::new();
    let mut offset: usize = 0;
    while offset < input.len() {
        let mut plain_len = input.len() - offset;
        if plain_len > block_size {
            plain_len = block_size;
        }
        let plain = &input[offset..offset + plain_len];
        let data: &[u8];
        if opts.filter_count > 0 {
            let mut k: usize = 0;
            while k < plain_len {
                scratch[k] = plain[k];
                k += 1;
            }
            let mut fi: usize = 0;
            while fi < opts.filter_count as usize {
                let f = opts.filters[fi];
                if f.id == Filter_ID::Delta {
                    let mut state = Delta_State::default();
                    delta_init(&mut state, f.delta_distance as usize);
                    delta_encode(&mut state, &mut scratch[..plain_len]);
                } else {
                    let mut state = Branch_State::default();
                    branch_init(&mut state, branch_arch(f.id), f.start_offset);
                    branch_encode(&mut state, &mut scratch[..plain_len]);
                }
                fi += 1;
            }
            data = &scratch[..plain_len];
        } else {
            data = plain;
        }

        let block_start = sink.pos;
        let mut packed = Vec::new();
        let mut block_inner = inner.clone();
        let handler_arc;
        if options.progress.is_some() {
            let h = Encode_Progress_Handler {
                options: options.clone(),
                base_in: offset as i64,
                base_out: sink.pos as i64,
                total_in,
                mark: Cell::new(interval),
                interval,
            };
            handler_arc = Arc::new(h);
            let dyn_arc: Arc<dyn lzma_io::Progress_Handler> = handler_arc;
            block_inner.progress = Some(dyn_arc);
        }
        let props = match lzma_compress::compress_lzma2_to_dynamic(
            &mut packed,
            data,
            opts.lzma2,
            block_inner,
        ) {
            Ok(props) => props,
            Err(err) => return Err(err),
        };

        let mut block_header = [0u8; BLOCK_HEADER_GAP];
        let header_len = block_header_bytes(
            &mut block_header[..],
            opts,
            props,
            packed.len() as u64,
            plain_len as u64,
            true,
        );
        let take_header = sink.take_bytes(&block_header[..header_len]);
        match take_header {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        let take_packed = sink.take_bytes(&packed[..]);
        match take_packed {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        let rest = (sink.pos - block_start) % 4;
        if rest != 0 {
            let zeros = [0u8; 4];
            let take_pad = sink.take_bytes(&zeros[..4 - rest]);
            match take_pad {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }

        let mut check_buf = [0u8; 64];
        match check {
            Check::None => {}
            Check::CRC32 => {
                put_u32_le(&mut check_buf[..4], crc32(plain, 0));
            }
            Check::CRC64 => {
                put_u64_le(&mut check_buf[..8], crc64_xz(plain, 0));
            }
            Check::SHA256 => {
                let mut hasher = Sha256::new();
                hasher.update(plain);
                let mut digest = [0u8; 32];
                hasher.finalize(&mut digest[..]);
                let mut k: usize = 0;
                while k < 32 {
                    check_buf[k] = digest[k];
                    k += 1;
                }
            }
            Check::Invalid => {}
        }
        let take_check = sink.take_bytes(&check_buf[..check_size]);
        match take_check {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        records.push([
            (header_len + packed.len() + check_size) as u64,
            plain_len as u64,
        ]);
        let end = (offset + plain_len) as i64;
        if options.progress.is_some() && end < total_in && end >= interval {
            // The inner handler already reports at each lzma chunk/block end; this branch is intentionally left to the handler.
        }
        offset += plain_len;
    }

    let index_start = sink.pos();
    let take_marker = sink.take_bytes(&[0u8]);
    match take_marker {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let vli_count = put_vli_sink(sink, records.len() as u64);
    match vli_count {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let mut ri: usize = 0;
    while ri < records.len() {
        let vli_a = put_vli_sink(sink, records[ri][0]);
        match vli_a {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        let vli_b = put_vli_sink(sink, records[ri][1]);
        match vli_b {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        ri += 1;
    }
    let rest = (sink.pos() - index_start) % 4;
    if rest != 0 {
        let zeros = [0u8; 4];
        let take_index_pad = sink.take_bytes(&zeros[..4 - rest]);
        match take_index_pad {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    let index_end = sink.pos();
    let index_crc = crc32(sink.range(index_start, index_end), 0);
    let mut crc_buf = [0u8; 4];
    put_u32_le(&mut crc_buf, index_crc);
    let take_crc = sink.take_bytes(&crc_buf);
    match take_crc {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let index_size = sink.pos() - index_start;

    let mut footer = [0u8; FOOTER_SIZE];
    put_u32_le(&mut footer[4..8], (index_size / 4 - 1) as u32);
    footer[8] = flags[0];
    footer[9] = flags[1];
    footer[10] = FOOTER_MAGIC[0];
    footer[11] = FOOTER_MAGIC[1];
    let fcrc = crc32(&footer[4..10], 0);
    put_u32_le(&mut footer[0..4], fcrc);
    let take_footer = sink.take_bytes(&footer[..]);
    match take_footer {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    return lzma_io::report_progress(
        options,
        input.len() as i64,
        sink.pos() as i64,
        input.len() as i64,
        -1,
    );
}

fn put_u32_le(dst: &mut [u8], v: u32) {
    dst[0] = v as u8;
    dst[1] = (v >> 8) as u8;
    dst[2] = (v >> 16) as u8;
    dst[3] = (v >> 24) as u8;
    return;
}

fn put_u64_le(dst: &mut [u8], v: u64) {
    put_u32_le(&mut dst[0..4], v as u32);
    put_u32_le(&mut dst[4..8], (v >> 32) as u32);
    return;
}

pub(crate) fn block_header_bytes(
    b: &mut [u8],
    opts: Options,
    props: Properties,
    packed: u64,
    size: u64,
    sizes: bool,
) -> usize {
    b[1] = opts.filter_count as u8;
    let mut n: usize = 2;
    if sizes {
        b[1] |= 0x40 | 0x80;
        n += write_vli(&mut b[n..], packed);
        n += write_vli(&mut b[n..], size);
    }
    let mut fi: usize = 0;
    while fi < opts.filter_count as usize {
        let f = opts.filters[fi];
        n += write_vli(&mut b[n..], f.id as u64);
        if f.id == Filter_ID::Delta {
            b[n] = 1;
            b[n + 1] = (f.delta_distance - 1) as u8;
            n += 2;
        } else if f.start_offset != 0 {
            b[n] = 4;
            put_u32_le(&mut b[n + 1..n + 5], f.start_offset);
            n += 5;
        } else {
            b[n] = 0;
            n += 1;
        }
        fi += 1;
    }
    b[n] = Filter_ID::LZMA2 as u8;
    b[n + 1] = 1;
    b[n + 2] = lzma_common::lzma2_dict_prop(props.dict_size);
    n += 3;
    while (n + 4) % 4 != 0 {
        b[n] = 0;
        n += 1;
    }
    b[0] = ((n + 4) / 4 - 1) as u8;
    let crc = crc32(&b[..n], 0);
    put_u32_le(&mut b[n..n + 4], crc);
    return n + 4;
}
