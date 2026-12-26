//! .xz decoding: concatenated streams, block filters, checks, and index.
#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::xz_codec::common::*;
use crate::xz_codec::compress::branch_arch;
use crate::xz_codec::crc::{crc32, crc64_xz};
use crate::xz_codec::filters::*;
use crate::xz_codec::lzma::common as lzma_common;
use crate::xz_codec::lzma::decompress as lzma_decompress;
use crate::xz_codec::lzma::errors::*;
use crate::xz_codec::lzma::io as lzma_io;
use crate::xz_codec::lzma::io::Compress_Options;
use crate::xz_codec::sha256::Sha256;
use std::sync::Arc;

struct Decode_Progress_Handler {
    options: Compress_Options,
    data_start: usize,
    total_out: i64,
    input_len: usize,
}

impl lzma_io::Progress_Handler for Decode_Progress_Handler {
    fn progress(&self, progress: &lzma_io::Progress) -> bool {
        let res = lzma_io::report_progress(
            &self.options,
            self.data_start as i64 + progress.bytes_in,
            progress.bytes_out,
            self.input_len as i64,
            self.total_out,
        );
        match res {
            Ok(()) => return false,
            Err(_) => return true,
        }
    }
}

pub(crate) struct Decoder {
    pub input: Vec<u8>,
    pub pos: usize,
    pub flags: Decode_Flags,
    pub max_output_size: i64,
    pub max_memory: i64,
    pub total_out: i64,
    pub options: Compress_Options,
    pub lzma2: lzma_decompress::LZMA2_Decoder,
    pub check_id: u8,
    pub stream_flags: [u8; 2],
    pub records: u64,
    pub unpadded_sum: u64,
    pub uncompressed_sum: u64,
    pub index_hash: Sha256,
}

impl Decoder {
    pub(crate) fn new(
        input: Vec<u8>,
        flags: Decode_Flags,
        max_output_size: i64,
        max_memory: i64,
        total_out: i64,
        options: Compress_Options,
        check_id: u8,
    ) -> Decoder {
        return Decoder {
            input,
            pos: 0,
            flags,
            max_output_size,
            max_memory,
            total_out,
            options,
            lzma2: lzma_decompress::LZMA2_Decoder::default(),
            check_id,
            stream_flags: [0, 0],
            records: 0,
            unpadded_sum: 0,
            uncompressed_sum: 0,
            index_hash: Sha256::new(),
        };
    }
}

/// Decompresses a .xz file held in memory into a dynamic array.
pub fn decompress_from_bytes(
    output: &mut Vec<u8>,
    input: &[u8],
    flags: Decode_Flags,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    let check = check_options(&options);
    match check {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let max_output_size = lzma_io::output_limit(&options) as i64;
    let expected = lzma_io::declared_size(expected_output_size, -1);
    if expected > max_output_size {
        return Err(general_error(General_Error::Output_Too_Short));
    }
    let decode_limit: i64;
    if expected >= 0 {
        decode_limit = expected;
    } else {
        decode_limit = max_output_size;
    }
    let mut d = Decoder::new(
        input.to_vec(),
        flags,
        decode_limit,
        lzma_io::memory_limit(&options) as i64,
        expected,
        options,
        0,
    );
    lzma_decompress::lzma2_decoder_init(&mut d.lzma2);
    output.clear();
    if expected > 0 {
        let reserve_limit = expected as usize;
        let mut reserve = lzma_io::COMPRESS_INITIAL_RESERVATION;
        if reserve > reserve_limit {
            reserve = reserve_limit;
        }
        output.reserve(reserve);
    }
    let mut result = decode_all(&mut d, output);
    lzma_decompress::lzma2_decoder_destroy(&mut d.lzma2);
    if expected >= 0 {
        match result {
            Err(err) => {
                if err == General_Error::Output_Too_Short {
                    result = Err(general_error(General_Error::Size_Mismatch));
                }
            }
            Ok(()) => {
                if output.len() as i64 != expected {
                    result = Err(general_error(General_Error::Size_Mismatch));
                }
            }
        }
    }
    return result;
}

/// Decompresses a .xz file from a context into `output`.
pub fn decompress_from_context(
    z: &mut lzma_io::Context,
    output: &mut Vec<u8>,
    flags: Decode_Flags,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    if z.is_memory_context() {
        let input = z.window_slice().to_vec();
        z.clear_window();
        let result = decompress_from_bytes(output, &input, flags, expected_output_size, options);
        z.bytes_written = output.len() as i64;
        return result;
    }
    let check = check_options(&options);
    match check {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let expected = lzma_io::declared_size(expected_output_size, -1);
    if expected > lzma_io::output_limit(&options) as i64 {
        return Err(general_error(General_Error::Output_Too_Short));
    }
    let limit = lzma_io::memory_limit(&options);
    if z.window_len() > limit {
        return Err(general_error(General_Error::Memory_Limit_Exceeded));
    }
    let mut buffer: Vec<u8> = Vec::with_capacity(z.window_len());
    buffer.extend_from_slice(z.window_slice());
    z.clear_window();
    let mut chunk = [0u8; 64 * 1024];
    let mut stalled: usize = 0;
    loop {
        let read_res = z.read_raw_input(&mut chunk[..]);
        let mut n: usize = 0;
        let mut eof = false;
        let mut err: Option<Io_Error> = None;
        match read_res {
            Ok(count) => {
                n = count;
            }
            Err(e) => {
                if e == Io_Error::EOF {
                    eof = true;
                } else {
                    err = Some(e);
                }
            }
        }
        if n > limit - buffer.len() {
            return Err(general_error(General_Error::Memory_Limit_Exceeded));
        }
        buffer.extend_from_slice(&chunk[..n]);
        if eof {
            break;
        }
        if let Some(e) = err {
            return Err(io_error(e));
        }
        if n > 0 {
            stalled = 0;
        } else {
            stalled += 1;
            if stalled > 100 {
                return Err(io_error(Io_Error::No_Progress));
            }
        }
    }
    let mut inner = options.clone();
    let mut remaining = limit - buffer.len();
    if remaining < 1 {
        remaining = 1;
    }
    inner.max_memory = remaining as i64;
    let result = decompress_from_bytes(output, &buffer, flags, expected_output_size, inner);
    z.bytes_written = output.len() as i64;
    return result;
}

/// Decompresses a .xz file from a byte slice (dynamic output alias).
pub fn decompress(
    output: &mut Vec<u8>,
    input: &[u8],
    flags: Decode_Flags,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    return decompress_from_bytes(output, input, flags, expected_output_size, options);
}

fn decode_all(d: &mut Decoder, output: &mut Vec<u8>) -> Result<(), Error> {
    if d.input.is_empty() {
        return Err(general_error(General_Error::Stream_Too_Short));
    }
    let first = decode_stream(d, output);
    match first {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    while d.pos < d.input.len() {
        let padding_start = d.pos;
        while d.pos < d.input.len() && d.input[d.pos] == 0 {
            d.pos += 1;
        }
        let padding = d.pos - padding_start;
        if d.pos == d.input.len() {
            if padding % 4 != 0 {
                return Err(xz_error(XZ_Error::Invalid_Padding));
            }
            break;
        }
        let left = d.input.len() - d.pos;
        if left < HEADER_MAGIC.len() {
            let mut prefix_ok = true;
            let mut i: usize = 0;
            while i < left {
                if d.input[d.pos + i] != HEADER_MAGIC[i] {
                    prefix_ok = false;
                    break;
                }
                i += 1;
            }
            if prefix_ok {
                return Err(general_error(General_Error::Stream_Too_Short));
            }
            return Err(xz_error(XZ_Error::Data_After_End));
        }
        let mut magic_ok = true;
        let mut i: usize = 0;
        while i < HEADER_MAGIC.len() {
            if d.input[d.pos + i] != HEADER_MAGIC[i] {
                magic_ok = false;
                break;
            }
            i += 1;
        }
        if !magic_ok {
            return Err(xz_error(XZ_Error::Data_After_End));
        }
        if padding % 4 != 0 {
            return Err(xz_error(XZ_Error::Invalid_Padding));
        }
        let next = decode_stream(d, output);
        match next {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    return Ok(());
}

fn decode_stream(d: &mut Decoder, output: &mut Vec<u8>) -> Result<(), Error> {
    let header_res = take_owned(d, HEADER_SIZE);
    let header = match header_res {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let mut magic_ok = true;
    let mut i: usize = 0;
    while i < HEADER_MAGIC.len() {
        if header[i] != HEADER_MAGIC[i] {
            magic_ok = false;
            break;
        }
        i += 1;
    }
    if !magic_ok {
        return Err(xz_error(XZ_Error::Invalid_Magic));
    }
    let flag_crc = crc32(&header[6..8], 0);
    if flag_crc != get_u32_le(&header[8..12]) {
        return Err(xz_error(XZ_Error::Header_Checksum_Failed));
    }
    if header[6] != 0 || (header[7] & 0xF0) != 0 {
        return Err(xz_error(XZ_Error::Reserved_Bit_Set));
    }
    d.stream_flags = [header[6], header[7]];
    d.check_id = header[7] & 0x0F;
    d.records = 0;
    d.unpadded_sum = 0;
    d.uncompressed_sum = 0;
    d.index_hash = Sha256::new();
    loop {
        if d.pos >= d.input.len() {
            return Err(general_error(General_Error::Stream_Too_Short));
        }
        if d.input[d.pos] == 0 {
            break;
        }
        let decoded = decode_block(d, output);
        let unpadded: u64;
        let uncompressed: u64;
        match decoded {
            Ok(pair) => {
                unpadded = pair.0;
                uncompressed = pair.1;
            }
            Err(err) => return Err(err),
        }
        let add_res = index_add(d, unpadded, uncompressed);
        match add_res {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    let index_res = decode_index(d);
    let index_size = match index_res {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let footer_res = take_owned(d, FOOTER_SIZE);
    let footer = match footer_res {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let footer_crc = crc32(&footer[4..10], 0);
    if footer_crc != get_u32_le(&footer[0..4]) {
        return Err(xz_error(XZ_Error::Header_Checksum_Failed));
    }
    if footer[10] != FOOTER_MAGIC[0] || footer[11] != FOOTER_MAGIC[1] {
        return Err(xz_error(XZ_Error::Invalid_Magic));
    }
    if footer[8] != d.stream_flags[0] || footer[9] != d.stream_flags[1] {
        return Err(xz_error(XZ_Error::Footer_Mismatch));
    }
    let backward = ((get_u32_le(&footer[4..8]) as u64) + 1) * 4;
    if backward != index_size as u64 {
        return Err(xz_error(XZ_Error::Index_Mismatch));
    }
    return Ok(());
}

fn default_block_filter() -> Block_Filter {
    return Block_Filter {
        id: Filter_ID::None,
        branch: Branch_State::default(),
        delta: Delta_State::default(),
    };
}

pub(crate) fn decode_block(d: &mut Decoder, output: &mut Vec<u8>) -> Result<(u64, u64), Error> {
    let block_start = d.pos;
    let header_size = ((d.input[d.pos] as usize) + 1) * 4;
    let header_res = take_owned(d, header_size);
    let header_owned = match header_res {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let header = &header_owned[..];
    let header_crc = crc32(&header[..header_size - 4], 0);
    if header_crc != get_u32_le(&header[header_size - 4..]) {
        return Err(xz_error(XZ_Error::Header_Checksum_Failed));
    }
    let block_flags = header[1];
    if (block_flags & 0x3C) != 0 {
        return Err(xz_error(XZ_Error::Reserved_Bit_Set));
    }
    let body = &header[..header_size - 4];
    let mut p: usize = 2;
    let mut compressed: u64 = 0;
    let mut uncompressed: u64 = 0;
    let has_compressed = (block_flags & 0x40) != 0;
    let has_uncompressed = (block_flags & 0x80) != 0;
    if has_compressed {
        let r = read_vli(body, &mut p);
        if !r.1 || r.0 == 0 {
            return Err(xz_error(XZ_Error::Invalid_Block_Header));
        }
        compressed = r.0;
    }
    if has_uncompressed {
        let r = read_vli(body, &mut p);
        if !r.1 {
            return Err(xz_error(XZ_Error::Invalid_Block_Header));
        }
        uncompressed = r.0;
    }
    let mut chain: [Block_Filter; FILTERS_MAX] = [
        default_block_filter(),
        default_block_filter(),
        default_block_filter(),
        default_block_filter(),
    ];
    let count = (block_flags & 0x03) as usize + 1;
    let mut dict_size: u32 = 0;
    let mut ci: usize = 0;
    while ci < count {
        let id_res = read_vli(body, &mut p);
        let props_res = read_vli(body, &mut p);
        if !id_res.1 || !props_res.1 || props_res.0 > (body.len() - p) as u64 {
            return Err(xz_error(XZ_Error::Invalid_Block_Header));
        }
        let props_size = props_res.0 as usize;
        let id = id_res.0;
        let props = &body[p..p + props_size];
        p += props_size;
        let last = ci == count - 1;
        if id == Filter_ID::LZMA2 as u64 {
            if !last || props.len() != 1 {
                return Err(xz_error(XZ_Error::Invalid_Filter_Chain));
            }
            let size_res = lzma_common::lzma2_dict_size(props[0]);
            match size_res {
                Ok(size) => dict_size = size,
                Err(_) => return Err(xz_error(XZ_Error::Invalid_Filter_Chain)),
            }
        } else if id == Filter_ID::Delta as u64 {
            if last || props.len() != 1 {
                return Err(xz_error(XZ_Error::Invalid_Filter_Chain));
            }
            if !delta_init(&mut chain[ci].delta, props[0] as usize + 1) {
                return Err(xz_error(XZ_Error::Invalid_Filter_Chain));
            }
        } else if id >= Filter_ID::X86 as u64 && id <= Filter_ID::RISCV as u64 {
            if last || (props.len() != 0 && props.len() != 4) {
                return Err(xz_error(XZ_Error::Invalid_Filter_Chain));
            }
            let mut start: u32 = 0;
            if props.len() == 4 {
                start = get_u32_le(props);
            }
            let arch = branch_arch(raw_filter_id(id));
            if !branch_init(&mut chain[ci].branch, arch, start) {
                return Err(xz_error(XZ_Error::Invalid_Filter_Chain));
            }
        } else {
            return Err(xz_error(XZ_Error::Unsupported_Filter));
        }
        chain[ci].id = raw_filter_id(id);
        ci += 1;
    }
    let mut i = p;
    while i < body.len() {
        if body[i] != 0 {
            return Err(xz_error(XZ_Error::Reserved_Bit_Set));
        }
        i += 1;
    }
    let data_start = d.pos;
    let available = d.input.len() - data_start;
    let data_len: usize;
    if has_compressed {
        if compressed > available as u64 {
            return Err(general_error(General_Error::Stream_Too_Short));
        }
        data_len = compressed as usize;
    } else {
        data_len = available;
    }
    let start = output.len();
    let room = d.max_output_size - start as i64;
    let expected: i64;
    if has_uncompressed {
        if room < 0 || uncompressed > room as u64 {
            return Err(general_error(General_Error::Output_Too_Short));
        }
        expected = uncompressed as i64;
    } else if room == 0 {
        expected = 0;
    } else {
        expected = -1;
    }
    let mut inner = Compress_Options::default();
    inner.max_output_size = d.max_output_size;
    inner.max_memory = d.max_memory;
    if d.options.progress.is_some() {
        inner.progress_interval = d.options.progress_interval;
        let handler = Arc::new(Decode_Progress_Handler {
            options: d.options.clone(),
            data_start,
            total_out: d.total_out,
            input_len: d.input.len(),
        });
        let dyn_handler: Arc<dyn lzma_io::Progress_Handler> = handler;
        inner.progress = Some(dyn_handler);
    }
    let data = &d.input[data_start..data_start + data_len];
    let appended = lzma_decompress::decompress_lzma2_append(
        &mut d.lzma2,
        output,
        data,
        dict_size,
        expected,
        inner,
    );
    let consumed = match appended {
        Ok(n) => n,
        Err(err) => {
            if has_uncompressed && err == General_Error::Output_Too_Short {
                return Err(general_error(General_Error::Size_Mismatch));
            }
            if !has_uncompressed && expected == 0 && err == General_Error::Size_Mismatch {
                return Err(general_error(General_Error::Output_Too_Short));
            }
            if has_compressed && err == General_Error::Stream_Too_Short {
                return Err(general_error(General_Error::Size_Mismatch));
            }
            return Err(err);
        }
    };
    if has_compressed && consumed as u64 != compressed {
        return Err(general_error(General_Error::Size_Mismatch));
    }
    d.pos = data_start + consumed;
    {
        let out = &mut output[start..];
        let mut fi = count - 1;
        while fi > 0 {
            fi -= 1;
            if chain[fi].id == Filter_ID::Delta {
                delta_decode(&mut chain[fi].delta, out);
            } else {
                branch_decode(&mut chain[fi].branch, out);
            }
        }
    }
    while (d.pos - block_start) % 4 != 0 {
        let pad_res = take_owned(d, 1);
        let pad = match pad_res {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        if pad[0] != 0 {
            return Err(xz_error(XZ_Error::Invalid_Padding));
        }
    }
    let check_size = CHECK_SIZES[d.check_id as usize];
    let check_res = take_owned(d, check_size);
    let check = match check_res {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    if !d.flags.ignore_check {
        let verify = verify_check(d.check_id, &output[start..], &check);
        match verify {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    return Ok((
        (header_size + consumed + check_size) as u64,
        (output.len() - start) as u64,
    ));
}

fn raw_filter_id(id: u64) -> Filter_ID {
    match id {
        0x03 => return Filter_ID::Delta,
        0x04 => return Filter_ID::X86,
        0x05 => return Filter_ID::PowerPC,
        0x06 => return Filter_ID::IA64,
        0x07 => return Filter_ID::ARM,
        0x08 => return Filter_ID::ARM_Thumb,
        0x09 => return Filter_ID::SPARC,
        0x0A => return Filter_ID::ARM64,
        0x0B => return Filter_ID::RISCV,
        0x21 => return Filter_ID::LZMA2,
        _ => return Filter_ID::None,
    }
}

fn verify_check(check_id: u8, data: &[u8], check: &[u8]) -> Result<(), Error> {
    match check_id {
        0 => {}
        1 => {
            if crc32(data, 0) != get_u32_le(check) {
                return Err(xz_error(XZ_Error::Block_Checksum_Failed));
            }
        }
        4 => {
            if crc64_xz(data, 0) != get_u64_le(check) {
                return Err(xz_error(XZ_Error::Block_Checksum_Failed));
            }
        }
        10 => {
            let mut hasher = Sha256::new();
            hasher.update(data);
            let mut digest = [0u8; 32];
            hasher.finalize(&mut digest[..]);
            let mut i: usize = 0;
            while i < 32 {
                if digest[i] != check[i] {
                    return Err(xz_error(XZ_Error::Block_Checksum_Failed));
                }
                i += 1;
            }
        }
        _ => {}
    }
    return Ok(());
}

fn index_add(d: &mut Decoder, unpadded: u64, uncompressed: u64) -> Result<(), Error> {
    if unpadded > VLI_MAX - d.unpadded_sum || uncompressed > VLI_MAX - d.uncompressed_sum {
        return Err(xz_error(XZ_Error::Input_Too_Large));
    }
    d.records += 1;
    d.unpadded_sum += unpadded;
    d.uncompressed_sum += uncompressed;
    hash_record(&mut d.index_hash, unpadded, uncompressed);
    return Ok(());
}

fn hash_record(ctx: &mut Sha256, unpadded: u64, uncompressed: u64) {
    let mut buf = [0u8; 2 * VLI_BYTES_MAX];
    let mut n = write_vli(&mut buf[..], unpadded);
    n += write_vli(&mut buf[n..], uncompressed);
    ctx.update(&buf[..n]);
    return;
}

fn decode_index(d: &mut Decoder) -> Result<usize, Error> {
    let index_start = d.pos;
    d.pos += 1;
    let avail = d.input.len() - index_start;
    let mut capped = avail as u64;
    if capped > INDEX_SIZE_MAX {
        capped = INDEX_SIZE_MAX;
    }
    let rest_len = index_start + capped as usize;
    let count_start = d.pos;
    let count_res = read_vli(&d.input[..rest_len], &mut d.pos);
    if !count_res.1 {
        return Err(short_or(d, rest_len, count_start, XZ_Error::Invalid_Index));
    }
    let count = count_res.0;
    if count != d.records {
        return Err(xz_error(XZ_Error::Index_Mismatch));
    }
    let mut verify = Sha256::new();
    let mut unpadded_sum: u64 = 0;
    let mut uncompressed_sum: u64 = 0;
    let mut i: u64 = 0;
    while i < count {
        let unpadded_start = d.pos;
        let unpadded_res = read_vli(&d.input[..rest_len], &mut d.pos);
        if !unpadded_res.1 {
            return Err(short_or(
                d,
                rest_len,
                unpadded_start,
                XZ_Error::Invalid_Index,
            ));
        }
        let unpadded = unpadded_res.0;
        let uncompressed_start = d.pos;
        let uncompressed_res = read_vli(&d.input[..rest_len], &mut d.pos);
        if !uncompressed_res.1 {
            return Err(short_or(
                d,
                rest_len,
                uncompressed_start,
                XZ_Error::Invalid_Index,
            ));
        }
        let uncompressed = uncompressed_res.0;
        if unpadded < UNPADDED_SIZE_MIN
            || unpadded > VLI_MAX - unpadded_sum
            || uncompressed > VLI_MAX - uncompressed_sum
        {
            return Err(xz_error(XZ_Error::Invalid_Index));
        }
        unpadded_sum += unpadded;
        uncompressed_sum += uncompressed;
        hash_record(&mut verify, unpadded, uncompressed);
        i += 1;
    }
    while (d.pos - index_start) % 4 != 0 {
        let pad_res = take_owned(d, 1);
        let pad = match pad_res {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        if pad[0] != 0 {
            return Err(xz_error(XZ_Error::Invalid_Index));
        }
    }
    let crc_res = take_owned(d, 4);
    let crc = match crc_res {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let crc_computed = crc32(&d.input[index_start..d.pos - 4], 0);
    if crc_computed != get_u32_le(&crc) {
        return Err(xz_error(XZ_Error::Header_Checksum_Failed));
    }
    if unpadded_sum != d.unpadded_sum || uncompressed_sum != d.uncompressed_sum {
        return Err(xz_error(XZ_Error::Index_Mismatch));
    }
    let mut want = [0u8; 32];
    let mut got = [0u8; 32];
    d.index_hash.finalize(&mut want[..]);
    verify.finalize(&mut got[..]);
    let mut k: usize = 0;
    while k < 32 {
        if want[k] != got[k] {
            return Err(xz_error(XZ_Error::Index_Mismatch));
        }
        k += 1;
    }
    return Ok(d.pos - index_start);
}

fn short_or(d: &Decoder, rest_len: usize, start: usize, err: XZ_Error) -> Error {
    let read = d.pos - start;
    if d.pos >= rest_len
        && rest_len == d.input.len()
        && read < VLI_BYTES_MAX
        && (read == 0 || (d.input[d.pos - 1] & 0x80) != 0)
    {
        return general_error(General_Error::Stream_Too_Short);
    }
    return xz_error(err);
}

fn take_owned(d: &mut Decoder, n: usize) -> Result<Vec<u8>, Error> {
    if n > d.input.len() - d.pos {
        return Err(general_error(General_Error::Stream_Too_Short));
    }
    let data = d.input[d.pos..d.pos + n].to_vec();
    d.pos += n;
    return Ok(data);
}

pub(crate) fn get_u32_le(data: &[u8]) -> u32 {
    return (data[0] as u32)
        | ((data[1] as u32) << 8)
        | ((data[2] as u32) << 16)
        | ((data[3] as u32) << 24);
}

pub(crate) fn get_u64_le(data: &[u8]) -> u64 {
    return (get_u32_le(&data[0..4]) as u64) | ((get_u32_le(&data[4..8]) as u64) << 32);
}
