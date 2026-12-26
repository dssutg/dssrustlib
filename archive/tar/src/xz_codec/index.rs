//! xz random access: read a stream's index, find blocks, and decode one block.
#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::xz_codec::common::*;
use crate::xz_codec::crc::crc32;
use crate::xz_codec::decompress::{decode_block, get_u32_le, Decoder};
use crate::xz_codec::lzma::decompress as lzma_decompress;
use crate::xz_codec::lzma::errors::*;
use crate::xz_codec::lzma::io as lzma_io;
use crate::xz_codec::lzma::io::{Compress_Options, Input_Stream, Seek_From};

/// Reads a .xz file's index from a byte slice.
pub fn read_index_from_bytes(input: &[u8]) -> Result<Index, Error> {
    let mut src = Index_Source {
        bytes: input.to_vec(),
        stream: None,
        is_stream: false,
        size: input.len() as i64,
        buffer: Vec::new(),
    };
    return read_index_source(&mut src);
}

/// Reads a .xz file's index from a seekable stream.
pub fn read_index_from_stream(input: &mut dyn Input_Stream) -> Result<Index, Error> {
    let size = match input.size() {
        Ok(n) => n,
        Err(err) => return Err(io_error(err)),
    };
    let mut src = Index_Source {
        bytes: Vec::new(),
        stream: Some(input),
        is_stream: true,
        size,
        buffer: Vec::new(),
    };
    return read_index_source(&mut src);
}

/// Alias of `read_index_from_bytes`.
pub fn read_index(input: &[u8]) -> Result<Index, Error> {
    return read_index_from_bytes(input);
}

/// Frees an index and clears it.
pub fn index_destroy(index: &mut Index) {
    index.streams = Vec::new();
    index.blocks = Vec::new();
    index.compressed_size = 0;
    index.uncompressed_size = 0;
    return;
}

/// Finds the block that holds an uncompressed offset.
pub fn find_block(index: &Index, uncompressed_offset: i64) -> (i64, bool) {
    if uncompressed_offset < 0 || uncompressed_offset >= index.uncompressed_size {
        return (0, false);
    }
    let mut lo: i64 = 0;
    let mut hi: i64 = index.blocks.len() as i64;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if index.blocks[mid as usize].uncompressed_offset <= uncompressed_offset {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    if lo == 0 {
        return (0, false);
    }
    return (lo - 1, true);
}

/// Decompresses one block of a .xz file held in memory.
pub fn decompress_block_from_bytes(
    output: &mut Vec<u8>,
    input: &[u8],
    index: &Index,
    block: i64,
    flags: Decode_Flags,
    options: Compress_Options,
) -> Result<(), Error> {
    let info_res = index_block(output, index, block, &options);
    let info = match info_res {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let b = info.0;
    let check_id = info.1;
    let padded = padded_size(b.unpadded_size);
    if b.compressed_offset > input.len() as i64 || padded > input.len() as i64 - b.compressed_offset
    {
        return Err(general_error(General_Error::Stream_Too_Short));
    }
    let start = b.compressed_offset as usize;
    let end = start + padded as usize;
    let max_mem = lzma_io::memory_limit(&options) as i64;
    return decode_indexed_block(
        output,
        &input[start..end],
        b,
        check_id,
        flags,
        options,
        max_mem,
    );
}

/// Alias of `decompress_block_from_bytes`.
pub fn decompress_block(
    output: &mut Vec<u8>,
    input: &[u8],
    index: &Index,
    block: i64,
    flags: Decode_Flags,
    options: Compress_Options,
) -> Result<(), Error> {
    return decompress_block_from_bytes(output, input, index, block, flags, options);
}

/// Decompresses one block of a .xz file from a seekable stream.
pub fn decompress_block_from_stream(
    output: &mut Vec<u8>,
    input: &mut dyn Input_Stream,
    index: &Index,
    block: i64,
    flags: Decode_Flags,
    options: Compress_Options,
) -> Result<(), Error> {
    let info_res = index_block(output, index, block, &options);
    let info = match info_res {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let b = info.0;
    let check_id = info.1;
    let padded = padded_size(b.unpadded_size);
    let size = match input.size() {
        Ok(n) => n,
        Err(err) => return Err(io_error(err)),
    };
    if b.compressed_offset > size || padded > size - b.compressed_offset {
        return Err(general_error(General_Error::Stream_Too_Short));
    }
    let limit = lzma_io::memory_limit(&options) as i64;
    if padded > limit {
        return Err(general_error(General_Error::Memory_Limit_Exceeded));
    }
    let mut data = vec![0u8; padded as usize];
    let read_res = read_full_at(input, &mut data[..], b.compressed_offset);
    match read_res {
        Ok(()) => {}
        Err(err) => {
            if err == Io_Error::EOF || err == Io_Error::Unexpected_EOF {
                return Err(general_error(General_Error::Stream_Too_Short));
            }
            return Err(io_error(err));
        }
    }
    let mut remain = limit - padded;
    if remain < 1 {
        remain = 1;
    }
    return decode_indexed_block(output, &data[..], b, check_id, flags, options, remain);
}

struct Index_Source<'a> {
    bytes: Vec<u8>,
    stream: Option<&'a mut dyn Input_Stream>,
    is_stream: bool,
    size: i64,
    buffer: Vec<u8>,
}

fn read_index_source(src: &mut Index_Source<'_>) -> Result<Index, Error> {
    let mut index = Index::default();
    let result = read_index_inner(src, &mut index);
    match result {
        Ok(()) => return Ok(index),
        Err(err) => {
            index_destroy(&mut index);
            return Err(err);
        }
    }
}

fn read_index_inner(src: &mut Index_Source<'_>, index: &mut Index) -> Result<(), Error> {
    let mut locations: Vec<Index_Location> = Vec::new();
    if src.size <= 0 {
        return Err(general_error(General_Error::Stream_Too_Short));
    }
    let mut pos = src.size;
    while pos > 0 {
        let end = pos;
        let skip_res = skip_padding(src, end);
        pos = match skip_res {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        if (end - pos) % 4 != 0 {
            return Err(xz_error(XZ_Error::Invalid_Padding));
        }
        if pos == 0 {
            return Err(xz_error(XZ_Error::Invalid_Magic));
        }
        if pos < FOOTER_SIZE as i64 {
            return Err(general_error(General_Error::Stream_Too_Short));
        }
        let footer_res = source_read(src, pos - FOOTER_SIZE as i64, FOOTER_SIZE);
        let footer = match footer_res {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        if footer[10] != FOOTER_MAGIC[0] || footer[11] != FOOTER_MAGIC[1] {
            return Err(xz_error(XZ_Error::Invalid_Magic));
        }
        if crc32(&footer[4..10], 0) != get_u32_le(&footer[0..4]) {
            return Err(xz_error(XZ_Error::Header_Checksum_Failed));
        }
        let flags = [footer[8], footer[9]];
        if flags[0] != 0 || (flags[1] & 0xF0) != 0 {
            return Err(xz_error(XZ_Error::Reserved_Bit_Set));
        }
        let index_size: i64 = ((get_u32_le(&footer[4..8]) as i64) + 1) * 4;
        let index_end = pos - FOOTER_SIZE as i64;
        if index_end < HEADER_SIZE as i64 || index_size > index_end - HEADER_SIZE as i64 {
            return Err(xz_error(XZ_Error::Invalid_Index));
        }
        let index_start = index_end - index_size;
        let data_res = source_read(src, index_start, index_size as usize);
        let data = match data_res {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        let summary_res = parse_index(&data, None);
        let summary = match summary_res {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        if summary.padded > index_start - HEADER_SIZE as i64 {
            return Err(xz_error(XZ_Error::Invalid_Index));
        }
        if summary.count > i64::MAX as u64 {
            return Err(xz_error(XZ_Error::Input_Too_Large));
        }
        let stream_start = index_start - summary.padded - HEADER_SIZE as i64;
        let header_res = source_read(src, stream_start, HEADER_SIZE);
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
        if crc32(&header[6..8], 0) != get_u32_le(&header[8..12]) {
            return Err(xz_error(XZ_Error::Header_Checksum_Failed));
        }
        if header[6] != 0 || (header[7] & 0xF0) != 0 {
            return Err(xz_error(XZ_Error::Reserved_Bit_Set));
        }
        if header[6] != flags[0] || header[7] != flags[1] {
            return Err(xz_error(XZ_Error::Footer_Mismatch));
        }
        index.streams.push(Stream_Info {
            check_id: flags[1] & 0x0F,
            compressed_offset: stream_start,
            compressed_size: pos - stream_start,
            uncompressed_offset: 0,
            uncompressed_size: summary.uncompressed,
            padding: end - pos,
            first_block: 0,
            block_count: summary.count as i64,
        });
        locations.push(Index_Location {
            offset: index_start,
            size: index_size,
            padded: summary.padded,
        });
        pos = stream_start;
    }
    let stream_count = index.streams.len();
    let mut i: usize = 0;
    while i < stream_count / 2 {
        let j = stream_count - 1 - i;
        let tmp_stream = index.streams[i];
        index.streams[i] = index.streams[j];
        index.streams[j] = tmp_stream;
        let tmp_loc = locations[i];
        locations[i] = locations[j];
        locations[j] = tmp_loc;
        i += 1;
    }
    let mut block_count: i64 = 0;
    let mut uncompressed: i64 = 0;
    i = 0;
    while i < index.streams.len() {
        let usize_size = index.streams[i].uncompressed_size;
        let bcount = index.streams[i].block_count;
        if usize_size > i64::MAX - uncompressed || bcount > i64::MAX - block_count {
            return Err(xz_error(XZ_Error::Input_Too_Large));
        }
        index.streams[i].uncompressed_offset = uncompressed;
        index.streams[i].first_block = block_count;
        uncompressed += usize_size;
        block_count += bcount;
        i += 1;
    }
    index.blocks = vec![Block_Info::default(); block_count as usize];
    i = 0;
    while i < index.streams.len() {
        let loc = Index_Location {
            offset: locations[i].offset,
            size: locations[i].size,
            padded: locations[i].padded,
        };
        let data_res = source_read(src, loc.offset, loc.size as usize);
        let data = match data_res {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        let first = index.streams[i].first_block as usize;
        let count = index.streams[i].block_count as usize;
        let summary;
        {
            let blocks = &mut index.blocks[first..first + count];
            let parse_res = parse_index(&data, Some(blocks));
            summary = match parse_res {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
        }
        if summary.count != index.streams[i].block_count as u64
            || summary.padded != loc.padded
            || summary.uncompressed != index.streams[i].uncompressed_size
        {
            return Err(xz_error(XZ_Error::Index_Mismatch));
        }
        let mut compressed = index.streams[i].compressed_offset + HEADER_SIZE as i64;
        let mut offset = index.streams[i].uncompressed_offset;
        let mut j: usize = 0;
        while j < count {
            let bi = first + j;
            index.blocks[bi].stream = i as i64;
            index.blocks[bi].compressed_offset = compressed;
            index.blocks[bi].uncompressed_offset = offset;
            let us = index.blocks[bi].unpadded_size;
            compressed += padded_size(us);
            offset += index.blocks[bi].uncompressed_size;
            j += 1;
        }
        i += 1;
    }
    index.compressed_size = src.size;
    index.uncompressed_size = uncompressed;
    return Ok(());
}

fn parse_index(data: &[u8], mut blocks: Option<&mut [Block_Info]>) -> Result<Index_Summary, Error> {
    if data.len() < 8 || data[0] != 0 {
        return Err(xz_error(XZ_Error::Invalid_Index));
    }
    let body = &data[..data.len() - 4];
    let crc_data = &data[data.len() - 4..];
    if crc32(body, 0) != get_u32_le(crc_data) {
        return Err(xz_error(XZ_Error::Header_Checksum_Failed));
    }
    let mut p: usize = 1;
    let count_res = read_vli(body, &mut p);
    let count = count_res.0;
    if !count_res.1 || count > ((body.len() - p) / 2) as u64 {
        return Err(xz_error(XZ_Error::Invalid_Index));
    }
    match &blocks {
        Some(b) => {
            if b.len() as u64 != count {
                return Err(xz_error(XZ_Error::Index_Mismatch));
            }
        }
        None => {}
    }
    let mut padded: u64 = 0;
    let mut uncompressed: u64 = 0;
    let mut i: u64 = 0;
    while i < count {
        let u_res = read_vli(body, &mut p);
        let s_res = read_vli(body, &mut p);
        if !u_res.1 || !s_res.1 || u_res.0 < UNPADDED_SIZE_MIN || u_res.0 > UNPADDED_SIZE_MAX {
            return Err(xz_error(XZ_Error::Invalid_Index));
        }
        let unpadded = u_res.0;
        let size = s_res.0;
        let block_padded = (unpadded + 3) & !3u64;
        if block_padded > VLI_MAX - padded || size > VLI_MAX - uncompressed {
            return Err(xz_error(XZ_Error::Invalid_Index));
        }
        padded += block_padded;
        uncompressed += size;
        if let Some(b) = &mut blocks {
            b[i as usize].unpadded_size = unpadded as i64;
            b[i as usize].uncompressed_size = size as i64;
        }
        i += 1;
    }
    if body.len() - p >= 4 {
        return Err(xz_error(XZ_Error::Invalid_Index));
    }
    let mut k = p;
    while k < body.len() {
        if body[k] != 0 {
            return Err(xz_error(XZ_Error::Invalid_Index));
        }
        k += 1;
    }
    return Ok(Index_Summary {
        count,
        padded: padded as i64,
        uncompressed: uncompressed as i64,
    });
}

fn index_block(
    _output: &mut Vec<u8>,
    index: &Index,
    block: i64,
    options: &Compress_Options,
) -> Result<(Block_Info, u8), Error> {
    if block < 0 || block >= index.blocks.len() as i64 {
        return Err(general_error(General_Error::Incompatible_Options));
    }
    let check = check_options(options);
    match check {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let b = index.blocks[block as usize];
    if b.stream < 0
        || b.stream >= index.streams.len() as i64
        || b.compressed_offset < 0
        || b.uncompressed_size < 0
        || b.unpadded_size < UNPADDED_SIZE_MIN as i64
        || (b.unpadded_size as u64) > UNPADDED_SIZE_MAX
    {
        return Err(xz_error(XZ_Error::Invalid_Index));
    }
    if b.uncompressed_size > lzma_io::output_limit(options) as i64 {
        return Err(general_error(General_Error::Output_Too_Short));
    }
    return Ok((b, index.streams[b.stream as usize].check_id & 0x0F));
}

fn decode_indexed_block(
    output: &mut Vec<u8>,
    data: &[u8],
    b: Block_Info,
    check_id: u8,
    flags: Decode_Flags,
    options: Compress_Options,
    max_memory: i64,
) -> Result<(), Error> {
    output.clear();
    if data.is_empty() || data[0] == 0 {
        return Err(xz_error(XZ_Error::Index_Mismatch));
    }
    let mut d = Decoder::new(
        data.to_vec(),
        flags,
        b.uncompressed_size,
        max_memory,
        b.uncompressed_size,
        options,
        check_id,
    );
    lzma_decompress::lzma2_decoder_init(&mut d.lzma2);
    let block_err = decode_block(&mut d, output);
    lzma_decompress::lzma2_decoder_destroy(&mut d.lzma2);
    let decoded = match block_err {
        Ok(pair) => pair,
        Err(err) => {
            if err == General_Error::Output_Too_Short || err == General_Error::Stream_Too_Short {
                return Err(xz_error(XZ_Error::Index_Mismatch));
            }
            return Err(err);
        }
    };
    if decoded.0 != b.unpadded_size as u64 || decoded.1 != b.uncompressed_size as u64 {
        return Err(xz_error(XZ_Error::Index_Mismatch));
    }
    return Ok(());
}

fn skip_padding(src: &mut Index_Source<'_>, end: i64) -> Result<i64, Error> {
    let mut pos = end;
    while pos > 0 {
        let mut chunk = pos;
        if chunk > INDEX_SCAN_CHUNK as i64 {
            chunk = INDEX_SCAN_CHUNK as i64;
        }
        let data_res = source_read(src, pos - chunk, chunk as usize);
        let data = match data_res {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        let mut i = data.len();
        while i > 0 && data[i - 1] == 0 {
            i -= 1;
        }
        pos -= (data.len() - i) as i64;
        if i > 0 {
            break;
        }
    }
    return Ok(pos);
}

fn source_read(src: &mut Index_Source<'_>, offset: i64, n: usize) -> Result<Vec<u8>, Error> {
    if !src.is_stream {
        if offset < 0 || offset as usize > src.bytes.len() || n > src.bytes.len() - offset as usize
        {
            return Err(general_error(General_Error::Stream_Too_Short));
        }
        let start = offset as usize;
        return Ok(src.bytes[start..start + n].to_vec());
    }
    src.buffer = vec![0u8; n];
    let stream = match src.stream.as_mut() {
        Some(stream) => stream,
        None => return Err(general_error(General_Error::Incompatible_Options)),
    };
    let res = read_full_at(*stream, &mut src.buffer[..], offset);
    match res {
        Ok(()) => return Ok(src.buffer.clone()),
        Err(err) => {
            if err == Io_Error::EOF || err == Io_Error::Unexpected_EOF {
                return Err(general_error(General_Error::Stream_Too_Short));
            }
            return Err(io_error(err));
        }
    }
}

fn read_full_at(
    stream: &mut dyn Input_Stream,
    buf: &mut [u8],
    offset: i64,
) -> Result<(), Io_Error> {
    let mut got: usize = 0;
    let mut stalls: usize = 0;
    let mut use_read_at = true;
    while got < buf.len() {
        if use_read_at {
            let res = stream.read_at(&mut buf[got..], offset + got as i64);
            match res {
                Ok(n) => {
                    if n == 0 {
                        stalls += 1;
                        if stalls > 100 {
                            return Err(Io_Error::No_Progress);
                        }
                    } else {
                        stalls = 0;
                        got += n;
                    }
                }
                Err(err) => {
                    if err == Io_Error::Unsupported {
                        use_read_at = false;
                        let seek_res = stream.seek(offset + got as i64, Seek_From::Start);
                        match seek_res {
                            Ok(_) => {}
                            Err(seek_err) => return Err(seek_err),
                        }
                        continue;
                    }
                    return Err(err);
                }
            }
        } else {
            let res = stream.read(&mut buf[got..]);
            match res {
                Ok(n) => {
                    if n == 0 {
                        stalls += 1;
                        if stalls > 100 {
                            return Err(Io_Error::No_Progress);
                        }
                    } else {
                        stalls = 0;
                        got += n;
                    }
                }
                Err(err) => return Err(err),
            }
        }
    }
    return Ok(());
}

fn padded_size(unpadded: i64) -> i64 {
    return (unpadded + 3) & !3;
}
