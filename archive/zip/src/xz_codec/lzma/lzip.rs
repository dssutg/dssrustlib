//! The lzip container: single-member compression and multi-member streaming decompression.

use crate::xz_codec::lzma::common::*;
use crate::xz_codec::lzma::compress::{compress_raw_bound, encode_to_dynamic, encode_to_slice};
use crate::xz_codec::lzma::decompress::{
    decode_segment, decoder_init, decoder_reset_state, lzma_finish, output_begin, output_end,
    probs_memory, progress_begin, progress_finish, progress_total_in, rc_init, Decoder, Output,
};
use crate::xz_codec::lzma::errors::{general_error, lzip_error, Error, General_Error, LZIP_Error};
use crate::xz_codec::lzma::io::{
    declared_size, memory_limit, output_limit, Compress_Options, Context,
};

pub(crate) struct Lzip_Member {
    pub crc32: u32,
    pub data_start: usize,
    pub start_in: i64,
    pub count: usize,
    pub empty: bool,
}

impl Default for Lzip_Member {
    fn default() -> Self {
        return Lzip_Member {
            crc32: 0,
            data_start: 0,
            start_in: 0,
            count: 0,
            empty: false,
        };
    }
}

/// Decompresses an lzip file from a byte slice into a dynamic array.
pub fn decompress_lzip_from_bytes(
    output: &mut Vec<u8>,
    input: &[u8],
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    let mut ctx = Context::init_context_from_slice(input);
    return decompress_lzip_from_context(&mut ctx, output, expected_output_size, options);
}

/// Decompresses an lzip file from a context into `output`.
pub fn decompress_lzip_from_context(
    z: &mut Context,
    output: &mut Vec<u8>,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    let check = crate::xz_codec::lzma::common::check_options(&options);
    match check {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let expected = declared_size(expected_output_size, -1);
    let max_output = output_limit(&options);
    if expected > max_output as i64 {
        return Err(general_error(General_Error::Output_Too_Short));
    }
    if probs_memory(LZIP_LC_LP) > memory_limit(&options) {
        return Err(general_error(General_Error::Memory_Limit_Exceeded));
    }
    let total_in = progress_total_in(z, &options);
    let mut d = Decoder::default();
    let init = decoder_init(&mut d, LZIP_PROPERTIES, LZIP_LC_LP);
    match init {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let mut o = output_begin(z, output, expected, max_output);
    o.progress = progress_begin(&options, total_in, 0, expected, 0);
    let mut result: Result<(), Error> = Ok(());
    let target: usize;
    if expected >= 0 {
        target = expected as usize;
    } else {
        target = o.end;
    }
    let mut m = Lzip_Member::default();
    let mut more = true;
    while more {
        let begin = lzip_member_begin(&mut d, z, &mut m, o.base + o.written);
        match begin {
            Ok(()) => {}
            Err(err) => {
                result = Err(err);
                break;
            }
        }
        let mut packed: i64 = -1;
        let seg = decode_segment(&mut d, z, &mut o, target, &mut packed);
        let eos = match seg {
            Ok(eos) => eos,
            Err(err) => {
                result = Err(err);
                break;
            }
        };
        m.crc32 = crc32(&o.buf[m.data_start..o.written], 0);
        let next = lzip_member_end(&mut d, z, &mut o, &mut m, eos, expected);
        match next {
            Ok(value) => {
                more = value;
            }
            Err(err) => {
                result = Err(err);
                break;
            }
        }
    }
    if result.is_ok() {
        let prog = progress_finish(&mut d, &mut o);
        match prog {
            Ok(()) => {}
            Err(err) => result = Err(err),
        }
    }
    let written = o.written;
    output_end(&mut o);
    drop(o);
    z.bytes_written = written as i64;
    return result;
}

/// Returns the most bytes a single-member lzip file can take for an input size, or -1 if it is out of range.
pub fn compress_lzip_bound(length: i64) -> i64 {
    let bound = compress_raw_bound(length);
    if bound < 0 {
        return -1;
    }
    if bound > i64::MAX - LZIP_HEADER_SIZE as i64 - LZIP_TRAILER_SIZE as i64 {
        return -1;
    }
    return bound + LZIP_HEADER_SIZE as i64 + LZIP_TRAILER_SIZE as i64;
}

/// Compresses a byte slice to a single-member lzip file into a slice.
pub fn compress_lzip_to_slice(
    output: &mut [u8],
    input: &[u8],
    level: Level,
    options: Compress_Options,
) -> Result<usize, Error> {
    let codec = match lzip_codec_options(&options) {
        Ok(codec) => codec,
        Err(err) => return Err(err),
    };
    let prefix_len: usize;
    if output.len() > LZIP_TRAILER_SIZE {
        prefix_len = output.len() - LZIP_TRAILER_SIZE;
    } else {
        prefix_len = 0;
    }
    let res = encode_to_slice(
        &mut output[..prefix_len],
        input,
        lzip_options(level),
        LZIP_HEADER_SIZE,
        false,
        &codec,
    );
    let pair = match res {
        Ok(pair) => pair,
        Err(err) => return Err(err),
    };
    let written = pair.0;
    let props = pair.1;
    lzip_write_header(&mut output[..], props.dict_size);
    let trailer = lzip_trailer(
        crc32(input, 0),
        input.len() as i64,
        (written + LZIP_TRAILER_SIZE) as i64,
    );
    let mut i: usize = 0;
    while i < LZIP_TRAILER_SIZE {
        output[written + i] = trailer[i];
        i += 1;
    }
    return Ok(written + LZIP_TRAILER_SIZE);
}

/// Compresses a byte slice to a single-member lzip file into a dynamic array.
pub fn compress_lzip_to_dynamic(
    output: &mut Vec<u8>,
    input: &[u8],
    level: Level,
    options: Compress_Options,
) -> Result<(), Error> {
    let codec = match lzip_codec_options(&options) {
        Ok(codec) => codec,
        Err(err) => return Err(err),
    };
    let res = encode_to_dynamic(
        output,
        input,
        lzip_options(level),
        LZIP_HEADER_SIZE,
        false,
        &codec,
    );
    let props = match res {
        Ok(props) => props,
        Err(err) => {
            output.clear();
            return Err(err);
        }
    };
    let written = output.len();
    output.resize(written + LZIP_TRAILER_SIZE, 0);
    lzip_write_header(&mut output[..], props.dict_size);
    let trailer = lzip_trailer(crc32(input, 0), input.len() as i64, output.len() as i64);
    let mut i: usize = 0;
    while i < LZIP_TRAILER_SIZE {
        output[written + i] = trailer[i];
        i += 1;
    }
    return Ok(());
}

/// Alias of `compress_lzip_to_dynamic`.
pub fn compress_lzip(
    output: &mut Vec<u8>,
    input: &[u8],
    level: Level,
    options: Compress_Options,
) -> Result<(), Error> {
    return compress_lzip_to_dynamic(output, input, level, options);
}

/// Alias of `decompress_lzip_from_bytes`.
pub fn decompress_lzip(
    output: &mut Vec<u8>,
    input: &[u8],
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    return decompress_lzip_from_bytes(output, input, expected_output_size, options);
}

fn lzip_options(level: Level) -> Options {
    let mut options = level_options(level);
    options.end_marker = true;
    return options;
}

fn lzip_codec_options(options: &Compress_Options) -> Result<Compress_Options, Error> {
    let mut codec = options.clone();
    if codec.max_output_size >= 0 {
        let limit = output_limit(options);
        if limit <= LZIP_TRAILER_SIZE {
            return Err(general_error(General_Error::Output_Too_Short));
        }
        codec.max_output_size = (limit - LZIP_TRAILER_SIZE) as i64;
    }
    return Ok(codec);
}

pub(crate) fn lzip_write_header(output: &mut [u8], dict_size: u32) {
    let exponent: u32 = 32 - (dict_size - 1).leading_zeros();
    let base: u32 = 1u32 << (exponent & 31);
    let fraction: u32 = (base - dict_size) / (base / 16);
    let mut i: usize = 0;
    while i < 4 {
        output[i] = LZIP_MAGIC[i];
        i += 1;
    }
    output[4] = LZIP_VERSION;
    output[5] = (exponent | (fraction << 5)) as u8;
    return;
}

pub(crate) fn lzip_trailer(crc: u32, data_size: i64, member_size: i64) -> [u8; LZIP_TRAILER_SIZE] {
    let t = Lzip_Trailer {
        crc32: crc,
        data_size: data_size as u64,
        member_size: member_size as u64,
    };
    return t.to_bytes();
}

pub(crate) fn lzip_member_begin(
    d: &mut Decoder,
    z: &mut Context,
    m: &mut Lzip_Member,
    data_start: usize,
) -> Result<(), Error> {
    let header = match z.read_array::<LZIP_HEADER_SIZE>() {
        Ok(header) => header,
        Err(err) => return Err(input_error(err)),
    };
    if header[0] != LZIP_MAGIC[0]
        || header[1] != LZIP_MAGIC[1]
        || header[2] != LZIP_MAGIC[2]
        || header[3] != LZIP_MAGIC[3]
    {
        return Err(lzip_error(LZIP_Error::Invalid_Magic));
    }
    if header[4] != LZIP_VERSION {
        return Err(lzip_error(LZIP_Error::Unsupported_Version));
    }
    let mut dict_size = 1u32 << (header[5] & 0x1F);
    if dict_size > DICT_SIZE_MIN {
        dict_size -= (dict_size / 16) * (header[5] >> 5) as u32;
    }
    if dict_size < DICT_SIZE_MIN || dict_size > LZIP_DICT_SIZE_MAX {
        return Err(lzip_error(LZIP_Error::Invalid_Dictionary_Size));
    }
    m.crc32 = 0;
    m.data_start = data_start;
    m.start_in = d.consumed;
    d.consumed += LZIP_HEADER_SIZE as i64;
    d.dict_size = dict_size;
    d.processed = 0;
    d.check_dict = 0;
    decoder_reset_state(d);
    return rc_init(d, z);
}

pub(crate) fn lzip_member_end(
    d: &mut Decoder,
    z: &mut Context,
    o: &mut Output<'_>,
    m: &mut Lzip_Member,
    eos: bool,
    size: i64,
) -> Result<bool, Error> {
    let fin = lzma_finish(d, z, o, -1, eos, true);
    match fin {
        Ok(()) => {}
        Err(err) => {
            if size >= 0 && err == General_Error::Output_Too_Short {
                return Err(general_error(General_Error::Size_Mismatch));
            }
            return Err(err);
        }
    }
    if d.marker != 0 {
        return Err(lzip_error(LZIP_Error::Invalid_Marker));
    }
    let raw = match z.read_array::<LZIP_TRAILER_SIZE>() {
        Ok(raw) => raw,
        Err(err) => return Err(input_error(err)),
    };
    let trailer = Lzip_Trailer::from_bytes(&raw);
    d.consumed += LZIP_TRAILER_SIZE as i64;
    let data_size = o.base + o.written - m.data_start;
    if trailer.crc32 != m.crc32 {
        return Err(lzip_error(LZIP_Error::Data_CRC_Invalid));
    }
    if trailer.data_size != data_size as u64 {
        return Err(lzip_error(LZIP_Error::Data_Size_Invalid));
    }
    if trailer.member_size as i64 != d.consumed - m.start_in {
        return Err(lzip_error(LZIP_Error::Member_Size_Invalid));
    }
    m.count += 1;
    if data_size == 0 {
        m.empty = true;
    }
    let more = match lzip_next(z) {
        Ok(more) => more,
        Err(err) => return Err(err),
    };
    if m.empty && (more || m.count > 1) {
        return Err(lzip_error(LZIP_Error::Empty_Member));
    }
    if !more && size >= 0 && (o.base + o.written) as i64 != size {
        return Err(general_error(General_Error::Size_Mismatch));
    }
    return Ok(more);
}

pub(crate) fn lzip_next(z: &mut Context) -> Result<bool, Error> {
    let refill = z.refill_window(LZIP_HEADER_SIZE + 1);
    match refill {
        Ok(()) => {}
        Err(err) => {
            if !input_ended(err) {
                return Err(crate::xz_codec::lzma::errors::io_error(err));
            }
        }
    }
    let window = z.window_slice();
    let mut head_len = window.len();
    if head_len > LZIP_MAGIC.len() {
        head_len = LZIP_MAGIC.len();
    }
    let mut matches: usize = 0;
    let mut i: usize = 0;
    while i < head_len {
        if window[i] == LZIP_MAGIC[i] {
            matches += 1;
        }
        i += 1;
    }
    if head_len == 0 {
        return Ok(false);
    }
    if matches == LZIP_MAGIC.len() {
        return Ok(true);
    }
    if matches == head_len {
        return Err(general_error(General_Error::Stream_Too_Short));
    }
    if window.len() > LZIP_HEADER_SIZE && matches > 1 {
        return Err(lzip_error(LZIP_Error::Invalid_Magic));
    }
    return Ok(false);
}
