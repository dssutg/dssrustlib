//! Public compression entry points and the LZMA/LZMA2 one-shot drivers.

use crate::deps::lzma::common::*;
use crate::deps::lzma::encoder::*;
use crate::deps::lzma::errors::{general_error, lzma_error, Error, General_Error, LZMA_Error};
use crate::deps::lzma::io::{
    memory_limit, output_limit, progress_interval, report_progress, Compress_Options,
};

/// Returns the most bytes a `.lzma` file can take for an input size, or -1 if it is out of range.
pub fn compress_bound(length: i64) -> i64 {
    let slack = COMPRESS_BOUND_SLACK as i64;
    let header = HEADER_SIZE as i64;
    if length < 0 || length > (i64::MAX - header - slack) / 2 {
        return -1;
    }
    return header + length * 2 + slack;
}

/// Returns the most bytes a raw LZMA stream can take for an input size, or -1 if it is out of range.
pub fn compress_raw_bound(length: i64) -> i64 {
    let slack = COMPRESS_BOUND_SLACK as i64;
    if length < 0 || length > (i64::MAX - slack) / 2 {
        return -1;
    }
    return length * 2 + slack;
}

/// Returns the most bytes a raw LZMA2 stream can take for an input size, or -1 if it is out of range.
pub fn compress_lzma2_bound(length: i64) -> i64 {
    let slack = COMPRESS_BOUND_SLACK as i64;
    if length < 0 {
        return -1;
    }
    if length > i64::MAX - length / 4096 - slack {
        return -1;
    }
    return length + length / 4096 + slack;
}

pub(crate) fn write_header(output: &mut [u8], props: Properties, size: u64) {
    let header = encode_properties(props);
    let mut i: usize = 0;
    while i < PROPERTIES_SIZE {
        output[i] = header[i];
        i += 1;
    }
    i = 0;
    while i < 8 {
        output[PROPERTIES_SIZE + i] = (size >> (8 * i as u32)) as u8;
        i += 1;
    }
    return;
}

pub(crate) fn options_properties(options: Options) -> Properties {
    let mut props = Properties::default();
    props.lc = options.lc;
    props.lp = options.lp;
    props.pb = options.pb;
    let prop = lzma2_dict_prop(options.dict_size);
    match lzma2_dict_size(prop) {
        Ok(size) => props.dict_size = size,
        Err(_) => props.dict_size = u32::MAX,
    }
    return props;
}

pub(crate) fn normalize_options(
    options: Options,
    input_size: i64,
    lzma2: bool,
) -> Result<Options, Error> {
    let mut opts = options;
    let mf_valid = match opts.match_finder {
        Match_Finder_Kind::HC4 => true,
        Match_Finder_Kind::HC5 => true,
        Match_Finder_Kind::BT2 => true,
        Match_Finder_Kind::BT3 => true,
        Match_Finder_Kind::BT4 => true,
        Match_Finder_Kind::BT5 => true,
        Match_Finder_Kind::Invalid => false,
    };
    if opts.lc > LC_MAX || opts.lp > LP_MAX || opts.pb > PB_MAX || !mf_valid {
        return Err(lzma_error(LZMA_Error::Invalid_Properties));
    }
    if lzma2 && (opts.lc as u32 + opts.lp as u32) > LZMA2_LCLP_MAX as u32 {
        return Err(lzma_error(LZMA_Error::Invalid_Properties));
    }
    if input_size >= 0 && opts.dict_size as u64 > input_size as u64 {
        let mut upper = input_size as u32;
        if input_size > u32::MAX as i64 {
            upper = u32::MAX;
        }
        if upper < DICT_SIZE_MIN {
            upper = DICT_SIZE_MIN;
        }
        if opts.dict_size > upper {
            opts.dict_size = upper;
        }
    }
    if opts.dict_size < DICT_SIZE_MIN {
        opts.dict_size = DICT_SIZE_MIN;
    }
    if opts.dict_size > MAX_HISTORY_SIZE {
        opts.dict_size = MAX_HISTORY_SIZE;
    }
    if opts.nice_len < NICE_LEN_MIN {
        opts.nice_len = NICE_LEN_MIN;
    }
    if opts.nice_len > MATCH_MAX_LEN {
        opts.nice_len = MATCH_MAX_LEN;
    }
    if opts.depth == 0 {
        let bt = match opts.match_finder {
            Match_Finder_Kind::HC4 => false,
            Match_Finder_Kind::HC5 => false,
            Match_Finder_Kind::BT2 => true,
            Match_Finder_Kind::BT3 => true,
            Match_Finder_Kind::BT4 => true,
            Match_Finder_Kind::BT5 => true,
            Match_Finder_Kind::Invalid => false,
        };
        if bt {
            opts.depth = (16 + (opts.nice_len >> 1)) >> 0;
        } else {
            opts.depth = (16 + (opts.nice_len >> 1)) >> 1;
        }
    }
    if lzma2 {
        opts.end_marker = false;
    }
    return Ok(opts);
}

fn encoder_check_memory(
    opts: Options,
    input_size: i64,
    lzma2: bool,
    options: &Compress_Options,
) -> Result<(), Error> {
    let estimated = std::mem::size_of::<Encoder>() as u64
        + encoder_memory(opts, input_size.max(0) as u64, lzma2);
    if estimated > memory_limit(options) as u64 {
        return Err(general_error(General_Error::Memory_Limit_Exceeded));
    }
    return Ok(());
}

fn encoder_progress(
    e: &Encoder,
    options: &Compress_Options,
    mark: &mut i64,
    total_in: usize,
) -> Result<(), Error> {
    let position = e.now_pos64 as i64;
    if position < *mark {
        return Ok(());
    }
    let interval = progress_interval(options);
    if interval > 0 && interval <= i64::MAX - position {
        *mark = position + interval;
    } else {
        *mark = i64::MAX;
    }
    return report_progress(options, position, e.rc.pos as i64, total_in as i64, -1);
}

fn encoder_progress_mark(options: &Compress_Options) -> i64 {
    if options.progress.is_none() {
        return i64::MAX;
    }
    return progress_interval(options);
}

pub(crate) struct Range_Outcome {
    rc: Range_Encoder,
    written: usize,
    result: Result<(), Error>,
}

pub(crate) fn encode_lzma(
    rc_in: Range_Encoder,
    input: &[u8],
    opts: Options,
    options: &Compress_Options,
) -> Range_Outcome {
    let mut e = Encoder::default();
    e.rc = rc_in;
    e.input = input.to_vec();
    let create = encoder_create(&mut e, opts, input.len() as u64, false);
    match create {
        Ok(()) => {}
        Err(err) => {
            return Range_Outcome {
                rc: e.rc,
                written: 0,
                result: Err(err),
            };
        }
    }
    let mut mark = encoder_progress_mark(options);
    let mut result: Result<(), Error> = Ok(());
    while !e.finished && e.rc.grow_err.is_none() && e.rc.pos <= e.rc.cap {
        code_one_block(&mut e, 0, 0);
        if !e.finished && e.rc.grow_err.is_none() && e.rc.pos <= e.rc.cap {
            let prog = encoder_progress(&e, options, &mut mark, input.len());
            match prog {
                Ok(()) => {}
                Err(err) => {
                    result = Err(err);
                    break;
                }
            }
        }
    }
    if let Some(err) = e.rc.grow_err {
        return Range_Outcome {
            rc: e.rc,
            written: 0,
            result: Err(err),
        };
    }
    let mut rc = e.rc;
    let written = rc.pos - rc.start;
    if result.is_ok() {
        if rc.pos > rc.cap {
            result = Err(general_error(General_Error::Output_Too_Short));
        } else if e.now_pos64 != input.len() as u64 {
            result = Err(general_error(General_Error::Output_Too_Short));
        } else {
            let progress = report_progress(
                options,
                input.len() as i64,
                rc.pos as i64,
                input.len() as i64,
                -1,
            );
            match progress {
                Ok(()) => {}
                Err(err) => result = Err(err),
            }
        }
    }
    rc.grow_err = None;
    return Range_Outcome {
        rc,
        written,
        result,
    };
}

pub(crate) fn encode_lzma2(
    rc_in: Range_Encoder,
    input: &[u8],
    opts: Options,
    options: &Compress_Options,
) -> Range_Outcome {
    let mut e = Encoder::default();
    e.rc = rc_in;
    e.input = input.to_vec();
    let create = encoder_create(&mut e, opts, input.len() as u64, true);
    match create {
        Ok(()) => {}
        Err(err) => {
            return Range_Outcome {
                rc: e.rc,
                written: 0,
                result: Err(err),
            };
        }
    }
    let out_start = e.rc.pos;
    let mut chunker = lzma2_chunker_init(opts);
    let mut mark = encoder_progress_mark(options);
    let mut result: Result<(), Error> = Ok(());
    let total_in = input.len() as i64;
    while chunker.src_pos < total_in {
        let chunk_res = lzma2_chunk(&mut e, &mut chunker);
        let unpack_size = match chunk_res {
            Ok(n) => n,
            Err(err) => {
                if let Some(grow_err) = e.rc.grow_err {
                    result = Err(grow_err);
                } else {
                    result = Err(err);
                }
                break;
            }
        };
        if unpack_size == 0 {
            break;
        }
        if chunker.src_pos < total_in {
            let prog = encoder_progress(&e, options, &mut mark, input.len());
            match prog {
                Ok(()) => {}
                Err(err) => {
                    result = Err(err);
                    break;
                }
            }
        }
    }
    if result.is_ok() && chunker.src_pos != total_in {
        result = Err(general_error(General_Error::Output_Too_Short));
    }
    if result.is_ok() {
        let rc_pos = e.rc.pos;
        let rc_limit = e.rc.limit;
        if rc_pos >= rc_limit || !re_reserve(&mut e.rc, rc_pos + 1) {
            if let Some(grow_err) = e.rc.grow_err {
                result = Err(grow_err);
            } else {
                result = Err(general_error(General_Error::Output_Too_Short));
            }
        } else {
            if e.rc.buf.len() < e.rc.pos + 1 {
                let new_len = crate::deps::lzma::io::output_grow_capacity(
                    e.rc.buf.len(),
                    e.rc.pos + 1,
                    e.rc.cap,
                );
                e.rc.buf.resize(new_len, 0);
            }
            e.rc.buf[e.rc.pos] = 0;
            e.rc.pos += 1;
        }
    }
    if result.is_ok() {
        let progress = report_progress(options, total_in, e.rc.pos as i64, total_in, -1);
        match progress {
            Ok(()) => {}
            Err(err) => result = Err(err),
        }
    }
    let written = e.rc.pos - out_start;
    let mut rc = e.rc;
    rc.grow_err = None;
    return Range_Outcome {
        rc,
        written,
        result,
    };
}

pub(crate) fn encode_to_slice(
    output: &mut [u8],
    input: &[u8],
    lzma_options: Options,
    prefix: usize,
    lzma2: bool,
    options: &Compress_Options,
) -> Result<(usize, Properties), Error> {
    let check = crate::deps::lzma::common::check_options(options);
    match check {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let opts = match normalize_options(lzma_options, input.len() as i64, lzma2) {
        Ok(opts) => opts,
        Err(err) => return Err(err),
    };
    let mut limit = output.len();
    if options.max_output_size > 0 && (options.max_output_size as usize) < limit {
        limit = options.max_output_size as usize;
    }
    if limit < prefix {
        return Err(general_error(General_Error::Output_Too_Short));
    }
    let mem = encoder_check_memory(opts, input.len() as i64, lzma2, options);
    match mem {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let mut rc = Range_Encoder::default();
    rc.buf = vec![0u8; prefix];
    rc.pos = prefix;
    rc.start = prefix;
    rc.cap = limit;
    rc.limit = limit;
    let outcome: Range_Outcome;
    if lzma2 {
        outcome = encode_lzma2(rc, input, opts, options);
    } else {
        outcome = encode_lzma(rc, input, opts, options);
    }
    match outcome.result {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let total = prefix + outcome.written;
    if total > limit {
        return Err(general_error(General_Error::Output_Too_Short));
    }
    if total > output.len() {
        return Err(general_error(General_Error::Output_Too_Short));
    }
    let mut i: usize = 0;
    while i < total {
        output[i] = outcome.rc.buf[i];
        i += 1;
    }
    return Ok((total, options_properties(opts)));
}

pub(crate) fn encode_to_dynamic(
    output: &mut Vec<u8>,
    input: &[u8],
    lzma_options: Options,
    prefix: usize,
    lzma2: bool,
    options: &Compress_Options,
) -> Result<Properties, Error> {
    let check = crate::deps::lzma::common::check_options(options);
    match check {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let opts = match normalize_options(lzma_options, input.len() as i64, lzma2) {
        Ok(opts) => opts,
        Err(err) => return Err(err),
    };
    let bound: i64;
    if lzma2 {
        bound = compress_lzma2_bound(input.len() as i64);
    } else {
        bound = compress_raw_bound(input.len() as i64);
    }
    if bound < 0 {
        return Err(lzma_error(LZMA_Error::Input_Too_Large));
    }
    let limit = output_limit(options);
    if prefix > limit {
        return Err(general_error(General_Error::Output_Too_Short));
    }
    let mem = encoder_check_memory(opts, input.len() as i64, lzma2, options);
    match mem {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let mut prefix_bytes = vec![0u8; prefix];
    if prefix > 0 && output.len() >= prefix {
        let mut i: usize = 0;
        while i < prefix {
            prefix_bytes[i] = output[i];
            i += 1;
        }
    }
    let mut rc = Range_Encoder::default();
    rc.buf = prefix_bytes;
    rc.pos = prefix;
    rc.start = prefix;
    rc.cap = limit;
    rc.limit = limit;
    let outcome: Range_Outcome;
    if lzma2 {
        outcome = encode_lzma2(rc, input, opts, options);
    } else {
        outcome = encode_lzma(rc, input, opts, options);
    }
    match outcome.result {
        Ok(()) => {}
        Err(err) => {
            if output.len() > prefix {
                output.truncate(prefix);
            }
            return Err(err);
        }
    }
    let total = prefix + outcome.written;
    if total > limit {
        if output.len() > prefix {
            output.truncate(prefix);
        }
        return Err(general_error(General_Error::Output_Too_Short));
    }
    if output.len() > prefix {
        output.truncate(prefix);
    } else if output.len() < prefix {
        output.resize(prefix, 0);
    }
    let mut i: usize = prefix;
    while i < total {
        output.push(outcome.rc.buf[i]);
        i += 1;
    }
    return Ok(options_properties(opts));
}

/// Compresses a byte slice to a `.lzma` file into a dynamic array.
pub fn compress_to_dynamic(
    output: &mut Vec<u8>,
    input: &[u8],
    level: Level,
    options: Compress_Options,
) -> Result<(), Error> {
    let opts = level_options(level);
    let props_res = encode_to_dynamic(output, input, opts, HEADER_SIZE, false, &options);
    let props = match props_res {
        Ok(props) => props,
        Err(err) => {
            output.clear();
            return Err(err);
        }
    };
    write_header(&mut output[..], props, input.len() as u64);
    return Ok(());
}

/// Compresses a byte slice to a `.lzma` file into a slice.
pub fn compress_to_slice(
    output: &mut [u8],
    input: &[u8],
    level: Level,
    options: Compress_Options,
) -> Result<usize, Error> {
    let opts = level_options(level);
    let res = encode_to_slice(output, input, opts, HEADER_SIZE, false, &options);
    let pair = match res {
        Ok(pair) => pair,
        Err(err) => return Err(err),
    };
    let written = pair.0;
    let props = pair.1;
    write_header(&mut output[..], props, input.len() as u64);
    return Ok(written);
}

/// Compresses a byte slice to a raw LZMA stream into a dynamic array.
pub fn compress_raw_to_dynamic(
    output: &mut Vec<u8>,
    input: &[u8],
    lzma_options: Options,
    options: Compress_Options,
) -> Result<Properties, Error> {
    return encode_to_dynamic(output, input, lzma_options, 0, false, &options);
}

/// Compresses a byte slice to a raw LZMA stream into a slice.
pub fn compress_raw_to_slice(
    output: &mut [u8],
    input: &[u8],
    lzma_options: Options,
    options: Compress_Options,
) -> Result<(usize, Properties), Error> {
    return encode_to_slice(output, input, lzma_options, 0, false, &options);
}

/// Compresses a byte slice to a raw LZMA2 stream into a dynamic array.
pub fn compress_lzma2_to_dynamic(
    output: &mut Vec<u8>,
    input: &[u8],
    lzma_options: Options,
    options: Compress_Options,
) -> Result<Properties, Error> {
    return encode_to_dynamic(output, input, lzma_options, 0, true, &options);
}

/// Compresses a byte slice to a raw LZMA2 stream into a slice.
pub fn compress_lzma2_to_slice(
    output: &mut [u8],
    input: &[u8],
    lzma_options: Options,
    options: Compress_Options,
) -> Result<(usize, Properties), Error> {
    return encode_to_slice(output, input, lzma_options, 0, true, &options);
}

/// Compresses a byte slice to a raw LZMA2 stream appended to a dynamic array.
pub fn compress_lzma2_append(
    output: &mut Vec<u8>,
    input: &[u8],
    lzma_options: Options,
    options: Compress_Options,
) -> Result<Properties, Error> {
    let prefix = output.len();
    return encode_to_dynamic(output, input, lzma_options, prefix, true, &options);
}

/// Compresses a byte slice to a `.lzma` file (dynamic output alias).
pub fn compress(
    output: &mut Vec<u8>,
    input: &[u8],
    level: Level,
    options: Compress_Options,
) -> Result<(), Error> {
    return compress_to_dynamic(output, input, level, options);
}

/// Compresses a byte slice to a raw LZMA stream (dynamic output alias).
pub fn compress_raw(
    output: &mut Vec<u8>,
    input: &[u8],
    lzma_options: Options,
    options: Compress_Options,
) -> Result<Properties, Error> {
    return compress_raw_to_dynamic(output, input, lzma_options, options);
}

/// Compresses a byte slice to a raw LZMA2 stream (dynamic output alias).
pub fn compress_lzma2(
    output: &mut Vec<u8>,
    input: &[u8],
    lzma_options: Options,
    options: Compress_Options,
) -> Result<Properties, Error> {
    return compress_lzma2_to_dynamic(output, input, lzma_options, options);
}
