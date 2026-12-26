//! LZ4 block and frame decompression.
//! Frame decoding supports linked and independent blocks, content and block checksums, content size, dictionaries, skippable frames, legacy frames, and concatenated frames.

use crate::common::*;
use crate::compress::{
    CHUNK_SIZE, FRAME_DESCRIPTOR_MAX, FRAME_MAGIC, LEGACY_BLOCK_SIZE, LEGACY_MAGIC,
    LZ4_WINDOW_SIZE, SKIPPABLE_MAGIC_MAX, SKIPPABLE_MAGIC_MIN,
};
use crate::xxhash::{xxh32, XXH32_State};

struct LZ4_Check<'p> {
    progress: Option<&'p mut dyn Progress_Proc>,
    interval: isize,
    mark: isize,
    consumed: i64,
    total_in: i64,
    total_out: i64,
    err: Option<Error>,
}

fn lz4_check_options(options: &Options<'_>) -> Result<(), Error> {
    if options.max_output_size < 0 || options.max_memory < 0 || options.progress_interval < 0 {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    return Ok(());
}

fn lz4_output_size(size: usize, options: &Options<'_>) -> usize {
    if options.max_output_size > 0 {
        let max = options.max_output_size as usize;
        if max < size {
            return max;
        }
    }
    return size;
}

fn lz4_progress_init<'p>(
    progress: Option<&'p mut dyn Progress_Proc>,
    interval: isize,
    origin: isize,
    total_in: i64,
    total_out: i64,
) -> LZ4_Check<'p> {
    let has_progress = match &progress {
        Some(_) => true,
        None => false,
    };
    let mut mark = isize::MAX;
    if has_progress {
        if interval < isize::MAX - origin {
            mark = origin + interval;
        }
    }
    return LZ4_Check {
        progress,
        interval,
        mark,
        consumed: 0,
        total_in,
        total_out,
        err: None,
    };
}

fn lz4_progress_report(
    check: &mut LZ4_Check<'_>,
    position: isize,
    bytes_in: i64,
    bytes_out: i64,
) -> bool {
    match report_progress(
        &mut check.progress,
        bytes_in,
        bytes_out,
        check.total_in,
        check.total_out,
    ) {
        Ok(()) => {}
        Err(err) => {
            check.err = Some(err);
        }
    }
    if check.interval < isize::MAX - position {
        check.mark = position + check.interval;
    } else {
        check.mark = isize::MAX;
    }
    match &check.err {
        Some(_) => {
            return true;
        }
        None => {
            return false;
        }
    }
}

fn lz4_input_ended(err: IO_Error) -> bool {
    return err == IO_Error::EOF
        || err == IO_Error::Unexpected_EOF
        || err == IO_Error::Short_Buffer;
}

fn lz4_input_error(err: IO_Error) -> Error {
    if lz4_input_ended(err) {
        return Error::General(General_Error::Stream_Too_Short);
    }
    return Error::IO(err);
}

fn lz4_is_magic(magic: u32) -> bool {
    return magic == FRAME_MAGIC
        || magic == LEGACY_MAGIC
        || (magic >= SKIPPABLE_MAGIC_MIN && magic <= SKIPPABLE_MAGIC_MAX);
}

fn lz4_decompress_bound(input_size: isize) -> isize {
    if input_size > isize::MAX / LZ4_EXPANSION_MAX {
        return isize::MAX;
    }
    return LZ4_EXPANSION_MAX * input_size;
}

fn lz4_initial_size(size: isize, input_size: isize) -> isize {
    let bound = if input_size >= 0 {
        lz4_decompress_bound(input_size)
    } else {
        -1
    };
    return output_reservation(size, bound, input_size);
}

fn lz4_grow(output: &mut Vec<u8>, need: usize, limit: usize) -> Result<(), Error> {
    if need > limit {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    if need > output.len() {
        if need > output.capacity() {
            let new_cap =
                output_grow_capacity(output.capacity() as isize, need as isize, limit as isize)
                    as usize;
            if new_cap < need {
                return Err(Error::General(General_Error::Output_Too_Short));
            }
            output.reserve_exact(new_cap - output.len());
        }
        output.resize(need, 0);
    }
    return Ok(());
}

fn lz4_reserve_cap(output: &mut Vec<u8>, target: usize, limit: usize) -> Result<(), Error> {
    if target > limit {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    if output.capacity() < target {
        if target > output.len() {
            output.reserve_exact(target - output.len());
        }
        if output.capacity() < target {
            let extra = target - output.capacity();
            output.reserve_exact(extra);
        }
    }
    return Ok(());
}

struct LZ4_Frame_Header {
    block_max: isize,
    size: isize,
    content_size: i64,
    independent: bool,
    block_checksum: bool,
    content_checksum: bool,
}

fn lz4_read_block_bytes(z: &mut Context<'_>, n: usize) -> Result<Vec<u8>, Error> {
    if is_memory_context(z) {
        if window(z).len() < n {
            return Err(Error::General(General_Error::Stream_Too_Short));
        }
        let mut data: Vec<u8> = vec![0; n];
        data.copy_from_slice(&window(z)[..n]);
        consume(z, n);
        return Ok(data);
    }
    let mut data: Vec<u8> = vec![0; n];
    match read_slice(z, &mut data) {
        Ok(()) => {}
        Err(err) => return Err(lz4_input_error(err)),
    }
    return Ok(data);
}

fn lz4_at_end(z: &mut Context<'_>) -> Result<bool, Error> {
    if is_memory_context(z) {
        return Ok(window(z).is_empty());
    }
    match peek_u8(z) {
        Ok(_) => {
            return Ok(false);
        }
        Err(err) => {
            if lz4_input_ended(err) {
                return Ok(true);
            }
            return Err(Error::IO(err));
        }
    }
}

fn lz4_frame_header(z: &mut Context<'_>, dictionary: &[u8]) -> Result<LZ4_Frame_Header, Error> {
    let mut descriptor: [u8; FRAME_DESCRIPTOR_MAX] = [0; FRAME_DESCRIPTOR_MAX];
    let mut flags: [u8; 2] = [0; 2];
    match read_exact_window(z, &mut flags) {
        Ok(()) => {}
        Err(err) => return Err(lz4_input_error(err)),
    }
    descriptor[0] = flags[0];
    descriptor[1] = flags[1];
    let mut descriptor_len: usize = 2;

    let version_bits = descriptor[0] & ((1u8 << 6) | (1u8 << 7));
    if version_bits != (1u8 << 6) {
        return Err(Error::LZ4(LZ4_Error::Unsupported_Version));
    }
    if (descriptor[0] & (1u8 << 1)) != 0 || (descriptor[1] & 0x8f) != 0 {
        return Err(Error::LZ4(LZ4_Error::Reserved_Bit_Set));
    }
    let code = descriptor[1] >> 4;
    if code < 4 {
        return Err(Error::LZ4(LZ4_Error::Invalid_Block_Max_Size));
    }
    let block_max = 1isize << (8 + 2 * code as isize);
    let independent = (descriptor[0] & (1u8 << 5)) != 0;
    let block_checksum = (descriptor[0] & (1u8 << 4)) != 0;
    let content_checksum = (descriptor[0] & (1u8 << 2)) != 0;
    let has_content_size = (descriptor[0] & (1u8 << 3)) != 0;
    let has_dictionary_id = (descriptor[0] & 1u8) != 0;
    let mut content_size: i64 = -1;

    if has_content_size {
        let mut bytes: [u8; 8] = [0; 8];
        match read_exact_window(z, &mut bytes) {
            Ok(()) => {}
            Err(err) => return Err(lz4_input_error(err)),
        }
        descriptor[descriptor_len..descriptor_len + 8].copy_from_slice(&bytes);
        descriptor_len += 8;
        let size = u64::from_le_bytes(bytes);
        let max_i64 = i64::MAX as u64;
        if size > max_i64 {
            content_size = i64::MAX;
        } else {
            content_size = size as i64;
        }
    }
    if has_dictionary_id {
        let mut bytes: [u8; 4] = [0; 4];
        match read_exact_window(z, &mut bytes) {
            Ok(()) => {}
            Err(err) => return Err(lz4_input_error(err)),
        }
        descriptor[descriptor_len..descriptor_len + 4].copy_from_slice(&bytes);
        descriptor_len += 4;
        if dictionary.len() == 0 {
            return Err(Error::LZ4(LZ4_Error::Dictionary_Required));
        }
    }
    let header_checksum: u8;
    match read_u8(z) {
        Ok(v) => header_checksum = v,
        Err(err) => return Err(lz4_input_error(err)),
    }
    if ((xxh32(&descriptor[..descriptor_len]) >> 8) as u8) != header_checksum {
        return Err(Error::LZ4(LZ4_Error::Header_Checksum_Failed));
    }
    return Ok(LZ4_Frame_Header {
        block_max,
        size: descriptor_len as isize + 1,
        content_size,
        independent,
        block_checksum,
        content_checksum,
    });
}

fn lz4_decode(
    output: &mut [u8],
    op_start: usize,
    history_start: usize,
    input: &[u8],
    dictionary: &[u8],
    mut progress: Option<&mut LZ4_Check<'_>>,
) -> (usize, Result<(), Error>) {
    let in_len = input.len();
    let out_len = output.len();
    let dict_len = dictionary.len();
    let mut ip: usize = 0;
    let mut op: usize = op_start;

    loop {
        match &mut progress {
            Some(check) => {
                if (op as isize) >= check.mark
                    && lz4_progress_report(*check, op as isize, ip as i64, (op - op_start) as i64)
                {
                    let err = match check.err {
                        Some(e) => e,
                        None => Error::General(General_Error::Canceled),
                    };
                    return (op, Err(err));
                }
            }
            None => {}
        }
        if ip >= in_len {
            return (op, Err(Error::General(General_Error::Stream_Too_Short)));
        }
        let token = input[ip] as usize;
        ip += 1;
        let mut literals = token >> 4;
        if literals == 15 {
            loop {
                if ip >= in_len {
                    return (op, Err(Error::General(General_Error::Stream_Too_Short)));
                }
                let b = input[ip] as usize;
                ip += 1;
                match literals.checked_add(b) {
                    Some(v) => {
                        literals = v;
                    }
                    None => {
                        return (op, Err(Error::LZ4(LZ4_Error::Literal_Overrun)));
                    }
                }
                if b != 255 {
                    break;
                }
                if literals > in_len {
                    return (op, Err(Error::LZ4(LZ4_Error::Literal_Overrun)));
                }
            }
        }
        if literals > in_len - ip {
            return (op, Err(Error::LZ4(LZ4_Error::Literal_Overrun)));
        }
        if literals > out_len - op {
            return (op, Err(Error::General(General_Error::Output_Too_Short)));
        }
        output[op..op + literals].copy_from_slice(&input[ip..ip + literals]);
        op += literals;
        ip += literals;

        if ip == in_len {
            return (op, Ok(()));
        }
        if in_len - ip < 2 {
            return (op, Err(Error::General(General_Error::Stream_Too_Short)));
        }
        let offset = u16::from_le_bytes([input[ip], input[ip + 1]]) as usize;
        ip += 2;

        let mut length = token & 15;
        if length == 15 {
            loop {
                if ip >= in_len {
                    return (op, Err(Error::General(General_Error::Stream_Too_Short)));
                }
                let b = input[ip] as usize;
                ip += 1;
                match length.checked_add(b) {
                    Some(v) => {
                        length = v;
                    }
                    None => {
                        return (op, Err(Error::General(General_Error::Output_Too_Short)));
                    }
                }
                if b != 255 {
                    break;
                }
                if length > out_len {
                    return (op, Err(Error::General(General_Error::Output_Too_Short)));
                }
            }
        }
        length += 4;

        if offset == 0 {
            return (op, Err(Error::LZ4(LZ4_Error::Invalid_Offset)));
        }
        if length > out_len - op {
            return (op, Err(Error::General(General_Error::Output_Too_Short)));
        }

        let history = op - history_start;
        if offset > history {
            if offset > history + dict_len {
                return (op, Err(Error::LZ4(LZ4_Error::Offset_Out_Of_Range)));
            }
            let from_dict = if offset - history < length {
                offset - history
            } else {
                length
            };
            let d = dict_len - (offset - history);
            output[op..op + from_dict].copy_from_slice(&dictionary[d..d + from_dict]);
            let mut i = from_dict;
            while i < length {
                output[op + i] = output[history_start + i - from_dict];
                i += 1;
            }
            op += length;
            continue;
        }

        let m = op - offset;
        let mut i: usize = 0;
        while i < length {
            output[op + i] = output[m + i];
            i += 1;
        }
        op += length;
    }
}

fn lz4_decode_block(
    output: &mut [u8],
    input: &[u8],
    options: &mut Options<'_>,
    dictionary: &[u8],
    total_out: i64,
) -> (usize, Result<(), Error>) {
    let has_progress = match &options.progress {
        Some(_) => true,
        None => false,
    };
    if !has_progress {
        return lz4_decode(output, 0, 0, input, dictionary, None);
    }
    let interval = progress_interval(options);
    match &mut options.progress {
        Some(p) => {
            let handler: &mut dyn Progress_Proc = &mut **p;
            let mut check =
                lz4_progress_init(Some(handler), interval, 0, input.len() as i64, total_out);
            return lz4_decode(output, 0, 0, input, dictionary, Some(&mut check));
        }
        None => {
            return lz4_decode(output, 0, 0, input, dictionary, None);
        }
    }
}

/// Decompresses a raw LZ4 block into a caller-supplied slice.
pub fn decompress_block_to_slice(
    output: &mut [u8],
    input: &[u8],
    mut options: Options<'_>,
    dictionary: &[u8],
) -> Result<usize, Error> {
    if let Err(err) = lz4_check_options(&options) {
        return Err(err);
    }
    let limit = lz4_output_size(output.len(), &options);
    let out_slice = &mut output[..limit];
    let result = lz4_decode_block(out_slice, input, &mut options, dictionary, -1);
    match result.1 {
        Ok(()) => {
            return Ok(result.0);
        }
        Err(err) => {
            return Err(err);
        }
    }
}

/// Decompresses a raw LZ4 block from a byte slice into a dynamic array.
pub fn decompress_block_from_bytes(
    output: &mut Vec<u8>,
    input: &[u8],
    expected_output_size: isize,
    mut options: Options<'_>,
    dictionary: &[u8],
) -> Result<(), Error> {
    if let Err(err) = lz4_check_options(&options) {
        return Err(err);
    }
    let expected = declared_size(expected_output_size, -1);
    let limit = output_limit(&options);
    if expected > limit {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    let bound = lz4_decompress_bound(input.len() as isize);
    let mut size = if limit < bound { limit } else { bound };
    if expected >= 0 && expected < size {
        size = expected;
    }
    if size < 0 {
        size = 0;
    }
    let mut work: Vec<u8> = vec![0; size as usize];
    let decoded = lz4_decode_block(&mut work, input, &mut options, dictionary, expected as i64);
    let written = decoded.0;
    let mut final_result = decoded.1;
    if expected >= 0 {
        let mismatch = match &final_result {
            Ok(()) => written != expected as usize,
            Err(Error::General(General_Error::Output_Too_Short)) => true,
            Err(_) => false,
        };
        if mismatch {
            final_result = Err(Error::General(General_Error::Size_Mismatch));
        }
    }
    work.truncate(written);
    *output = work;
    match final_result {
        Ok(()) => {
            return Ok(());
        }
        Err(err) => {
            return Err(err);
        }
    }
}

/// Decompresses a raw LZ4 block, the rest of a context's input, into a dynamic array.
pub fn decompress_block_from_context(
    output: &mut Vec<u8>,
    z: &mut Context<'_>,
    expected_output_size: isize,
    options: Options<'_>,
    dictionary: &[u8],
) -> Result<(), Error> {
    if let Err(err) = lz4_check_options(&options) {
        return Err(err);
    }
    let expected = declared_size(expected_output_size, -1);
    let limit = output_limit(&options);
    if expected > limit {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    let input: Vec<u8>;
    if is_memory_context(z) {
        let mut data: Vec<u8> = vec![0; window(z).len()];
        data.copy_from_slice(window(z));
        let len = window(z).len();
        consume(z, len);
        input = data;
    } else {
        match read_remaining(z) {
            Ok(data) => {
                input = data;
            }
            Err(err) => {
                return Err(Error::IO(err));
            }
        }
    }
    let result =
        decompress_block_from_bytes(output, &input, expected_output_size, options, dictionary);
    z.bytes_written = output.len() as i64;
    return result;
}

fn lz4_decode_frame(
    output: &mut Vec<u8>,
    z: &mut Context<'_>,
    start: usize,
    limit: usize,
    input_size: isize,
    dictionary: &[u8],
    progress: &mut LZ4_Check<'_>,
) -> (usize, Result<(), Error>) {
    let header = match lz4_frame_header(z, dictionary) {
        Ok(h) => h,
        Err(err) => return (start, Err(err)),
    };
    progress.consumed += header.size as i64;
    let block_max = header.block_max;
    let independent = header.independent;
    let block_checksum = header.block_checksum;
    let content_checksum = header.content_checksum;
    let has_content_size = header.content_size >= 0;
    let content_size = if has_content_size {
        header.content_size as u64
    } else {
        0
    };

    let mut frame_limit = limit as isize;
    let mut overflow = Error::General(General_Error::Output_Too_Short);
    if has_content_size {
        if content_size > (limit - start) as u64 {
            return (start, Err(Error::General(General_Error::Output_Too_Short)));
        }
        frame_limit = start as isize + content_size as isize;
        overflow = Error::General(General_Error::Size_Mismatch);
        let reserve_size = start as isize + lz4_initial_size(content_size as isize, input_size);
        if reserve_size > output.capacity() as isize {
            if reserve_size < 0 {
                return (start, Err(Error::General(General_Error::Output_Too_Short)));
            }
            if let Err(err) = lz4_reserve_cap(output, reserve_size as usize, limit) {
                return (start, Err(err));
            }
        }
    } else if start == 0 {
        let mut reservation = lz4_initial_size(-1, input_size);
        if reservation > limit as isize {
            reservation = limit as isize;
        }
        if reservation > output.capacity() as isize {
            if let Err(err) = lz4_reserve_cap(output, reservation as usize, limit) {
                return (start, Err(err));
            }
        }
    }

    let mut written = start;
    loop {
        if (written as isize) >= progress.mark
            && lz4_progress_report(
                progress,
                written as isize,
                progress.consumed,
                written as i64,
            )
        {
            let err = match progress.err {
                Some(e) => e,
                None => Error::General(General_Error::Canceled),
            };
            return (written, Err(err));
        }
        let header_word: u32;
        match read_u32_le(z) {
            Ok(v) => header_word = v,
            Err(err) => return (written, Err(lz4_input_error(err))),
        }
        progress.consumed += 4;
        if header_word == 0 {
            break;
        }
        let stored = (header_word & 0x8000_0000) != 0;
        let size = (header_word & 0x7fff_ffff) as usize;
        if size as isize > block_max {
            return (written, Err(Error::LZ4(LZ4_Error::Block_Too_Large)));
        }
        let data = match lz4_read_block_bytes(z, size) {
            Ok(data) => data,
            Err(err) => return (written, Err(err)),
        };
        progress.consumed += size as i64;
        if block_checksum {
            let expected_word: u32;
            match read_u32_le(z) {
                Ok(v) => expected_word = v,
                Err(err) => return (written, Err(lz4_input_error(err))),
            }
            progress.consumed += 4;
            if xxh32(&data) != expected_word {
                return (written, Err(Error::LZ4(LZ4_Error::Block_Checksum_Failed)));
            }
        }
        if stored {
            if size as isize > frame_limit - written as isize {
                return (written, Err(overflow));
            }
            match lz4_grow(output, written + size, frame_limit as usize) {
                Ok(()) => {}
                Err(err) => return (written, Err(err)),
            }
            output[written..written + size].copy_from_slice(&data);
            written += size;
            continue;
        }
        let room = frame_limit - written as isize;
        let window_bytes = if block_max < room { block_max } else { room };
        if window_bytes < 0 {
            return (written, Err(overflow));
        }
        let window_usize = window_bytes as usize;
        match lz4_grow(output, written + window_usize, frame_limit as usize) {
            Ok(()) => {}
            Err(err) => return (written, Err(err)),
        }
        let history = if !independent { start } else { written };
        let decoded = lz4_decode(
            &mut output[..written + window_usize],
            written,
            history,
            &data,
            dictionary,
            None,
        );
        match decoded.1 {
            Ok(()) => {
                written = decoded.0;
            }
            Err(err) => {
                if err == Error::General(General_Error::Output_Too_Short) {
                    if window_bytes < block_max {
                        return (written, Err(overflow));
                    }
                    return (written, Err(Error::LZ4(LZ4_Error::Block_Too_Large)));
                }
                return (written, Err(err));
            }
        }
    }

    if content_checksum {
        let expected_word: u32;
        match read_u32_le(z) {
            Ok(v) => expected_word = v,
            Err(err) => return (written, Err(lz4_input_error(err))),
        }
        progress.consumed += 4;
        if xxh32(&output[start..written]) != expected_word {
            return (written, Err(Error::LZ4(LZ4_Error::Content_Checksum_Failed)));
        }
    }
    if has_content_size && (written - start) as u64 != content_size {
        return (written, Err(Error::General(General_Error::Size_Mismatch)));
    }
    return (written, Ok(()));
}

fn lz4_decode_legacy(
    output: &mut Vec<u8>,
    z: &mut Context<'_>,
    start: usize,
    limit: usize,
    progress: &mut LZ4_Check<'_>,
) -> (usize, Result<(), Error>) {
    let mut written = start;
    loop {
        if (written as isize) >= progress.mark
            && lz4_progress_report(
                progress,
                written as isize,
                progress.consumed,
                written as i64,
            )
        {
            let err = match progress.err {
                Some(e) => e,
                None => Error::General(General_Error::Canceled),
            };
            return (written, Err(err));
        }
        let at_end = match lz4_at_end(z) {
            Ok(v) => v,
            Err(err) => return (written, Err(err)),
        };
        if at_end {
            return (written, Ok(()));
        }
        let size_le: u32;
        match peek_u32_le(z) {
            Ok(v) => size_le = v,
            Err(err) => return (written, Err(lz4_input_error(err))),
        }
        if lz4_is_magic(size_le) {
            return (written, Ok(()));
        }
        match read_u32_le(z) {
            Ok(_) => {}
            Err(err) => return (written, Err(Error::IO(err))),
        }
        let max_legacy = LEGACY_BLOCK_SIZE + LEGACY_BLOCK_SIZE / 255 + 16;
        if size_le as isize > max_legacy {
            return (written, Err(Error::LZ4(LZ4_Error::Block_Too_Large)));
        }
        let size = size_le as usize;
        let data = match lz4_read_block_bytes(z, size) {
            Ok(data) => data,
            Err(err) => return (written, Err(err)),
        };
        progress.consumed += 4 + size as i64;
        let room = limit as isize - written as isize;
        let window_bytes = if LEGACY_BLOCK_SIZE < room {
            LEGACY_BLOCK_SIZE
        } else {
            room
        };
        if window_bytes < 0 {
            return (
                written,
                Err(Error::General(General_Error::Output_Too_Short)),
            );
        }
        let window_usize = window_bytes as usize;
        match lz4_grow(output, written + window_usize, limit) {
            Ok(()) => {}
            Err(err) => return (written, Err(err)),
        }
        let decoded = lz4_decode(
            &mut output[..written + window_usize],
            written,
            written,
            &data,
            &[],
            None,
        );
        match decoded.1 {
            Ok(()) => {
                written = decoded.0;
            }
            Err(err) => {
                if err == Error::General(General_Error::Output_Too_Short) {
                    if window_bytes < LEGACY_BLOCK_SIZE {
                        return (
                            written,
                            Err(Error::General(General_Error::Output_Too_Short)),
                        );
                    }
                    return (written, Err(Error::LZ4(LZ4_Error::Block_Too_Large)));
                }
                return (written, Err(err));
            }
        }
    }
}

fn lz4_decompress_frames_inner(
    output: &mut Vec<u8>,
    z: &mut Context<'_>,
    limit: usize,
    input_size: isize,
    dictionary: &[u8],
    progress: &mut LZ4_Check<'_>,
) -> (usize, Result<(), Error>) {
    let mut written: usize = 0;
    let mut frames: usize = 0;
    loop {
        if frames > 0 {
            let peek = peek_u32_le(z);
            match peek {
                Ok(next) => {
                    if !lz4_is_magic(next) {
                        break;
                    }
                }
                Err(err) => {
                    if !lz4_input_ended(err) {
                        return (written, Err(Error::IO(err)));
                    }
                    break;
                }
            }
        }
        let magic: u32;
        match read_u32_le(z) {
            Ok(v) => magic = v,
            Err(err) => return (written, Err(lz4_input_error(err))),
        }
        progress.consumed += 4;
        if magic == FRAME_MAGIC {
            let result =
                lz4_decode_frame(output, z, written, limit, input_size, dictionary, progress);
            written = result.0;
            match result.1 {
                Ok(()) => {}
                Err(err) => {
                    return (written, Err(err));
                }
            }
        } else if magic >= SKIPPABLE_MAGIC_MIN && magic <= SKIPPABLE_MAGIC_MAX {
            let size: u32;
            match read_u32_le(z) {
                Ok(v) => size = v,
                Err(err) => return (written, Err(lz4_input_error(err))),
            }
            match skip(z, size as i64) {
                Ok(()) => {}
                Err(err) => return (written, Err(lz4_input_error(err))),
            }
            progress.consumed += 4 + size as i64;
        } else if magic == LEGACY_MAGIC {
            let result = lz4_decode_legacy(output, z, written, limit, progress);
            written = result.0;
            match result.1 {
                Ok(()) => {}
                Err(err) => {
                    return (written, Err(err));
                }
            }
        } else {
            return (written, Err(Error::LZ4(LZ4_Error::Invalid_Magic)));
        }
        frames += 1;
    }
    return (written, Ok(()));
}

/// Decompresses LZ4 frames from a byte slice into a dynamic array.
pub fn decompress_frame_from_bytes(
    output: &mut Vec<u8>,
    input: &[u8],
    expected_output_size: isize,
    options: Options<'_>,
    dictionary: &[u8],
) -> Result<(), Error> {
    let mut z = init_context_from_slice(input);
    let result =
        decompress_frame_from_context(output, &mut z, expected_output_size, options, dictionary);
    destroy_context(&mut z);
    return result;
}

/// Decompresses LZ4 frames from a context into a dynamic array.
pub fn decompress_frame_from_context(
    output: &mut Vec<u8>,
    z: &mut Context<'_>,
    expected_output_size: isize,
    options: Options<'_>,
    dictionary: &[u8],
) -> Result<(), Error> {
    if let Err(err) = lz4_check_options(&options) {
        return Err(err);
    }
    let expected = declared_size(expected_output_size, -1);
    let mut limit = output_limit(&options);
    if expected >= 0 {
        if expected > limit {
            return Err(Error::General(General_Error::Output_Too_Short));
        }
        limit = expected;
    }
    let input_size_value = input_size(z);
    if expected >= 0 {
        let reserve_size = lz4_initial_size(expected, input_size_value);
        if let Err(err) = lz4_reserve_cap(output, reserve_size as usize, limit as usize) {
            return Err(err);
        }
    }
    let interval = progress_interval(&options);
    let mut options_mut = options;
    let progress_ref = match &mut options_mut.progress {
        Some(p) => Some(&mut **p as &mut dyn Progress_Proc),
        None => None,
    };
    let mut progress = lz4_progress_init(
        progress_ref,
        interval,
        0,
        input_size_value as i64,
        expected as i64,
    );
    let result = lz4_decompress_frames_inner(
        output,
        z,
        limit as usize,
        input_size_value,
        dictionary,
        &mut progress,
    );
    let written = result.0;
    let mut final_result = result.1;
    if expected >= 0 {
        let mismatch = match &final_result {
            Ok(()) => written != expected as usize,
            Err(Error::General(General_Error::Output_Too_Short)) => true,
            Err(_) => false,
        };
        if mismatch {
            final_result = Err(Error::General(General_Error::Size_Mismatch));
        }
    }
    if output.len() > written {
        output.truncate(written);
    }
    z.bytes_written = written as i64;
    match final_result {
        Ok(()) => {
            return Ok(());
        }
        Err(err) => {
            return Err(err);
        }
    }
}

/// A streaming decoder of LZ4 frames, set up by [frame_reader_init].
pub struct Frame_Reader<'z, 'c, 'p, 'd> {
    z: Option<&'z mut Context<'c>>,
    window: Vec<u8>,
    buffer_len: Option<usize>,
    dictionary: Option<&'d [u8]>,
    chunk: isize,
    memory_max: isize,
    limit: i64,
    total: i64,
    total_in: i64,
    total_out: i64,
    frame_limit: i64,
    frame_start: i64,
    content_size: i64,
    consumed: i64,
    frames: isize,
    digest: XXH32_State,
    /// Sticky decoder error, if any.
    pub err: Option<Error>,
    progress: Option<&'p mut dyn Progress_Proc>,
    progress_interval: isize,
    state: LZ4_Stream_State,
    independent: bool,
    checksummed: bool,
    content_hash: bool,
    /// Whether all frames have been consumed.
    pub done: bool,
    owns_window: bool,
    block_max: isize,
    history: isize,
    base: isize,
    /// Number of bytes currently produced in the window.
    pub written: isize,
    /// Number of bytes of the window already delivered to the caller.
    pub flushed: isize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LZ4_Stream_State {
    Magic,
    Frame,
    Legacy,
    Done,
}

impl<'z, 'c, 'p, 'd> Default for Frame_Reader<'z, 'c, 'p, 'd> {
    fn default() -> Frame_Reader<'z, 'c, 'p, 'd> {
        return Frame_Reader {
            z: None,
            window: Vec::new(),
            buffer_len: None,
            dictionary: None,
            chunk: 0,
            memory_max: 0,
            limit: -1,
            total: 0,
            total_in: -1,
            total_out: -1,
            frame_limit: -1,
            frame_start: 0,
            content_size: -1,
            consumed: 0,
            frames: 0,
            digest: XXH32_State::new(),
            err: None,
            progress: None,
            progress_interval: 0,
            state: LZ4_Stream_State::Magic,
            independent: false,
            checksummed: false,
            content_hash: false,
            done: false,
            owns_window: false,
            block_max: 0,
            history: 0,
            base: 0,
            written: 0,
            flushed: 0,
        };
    }
}

/// Sets up a `Frame_Reader` that decompresses LZ4 frames from a context.
pub fn frame_reader_init<'z, 'c, 'p, 'd>(
    r: &mut Frame_Reader<'z, 'c, 'p, 'd>,
    z: &'z mut Context<'c>,
    expected_output_size: isize,
    options: Options<'p>,
    dictionary: &'d [u8],
) -> Result<(), Error> {
    *r = Frame_Reader::default();
    r.dictionary = Some(dictionary);
    r.limit = -1;
    r.frame_limit = -1;
    r.content_size = -1;
    r.total_in = -1;
    r.total_out = -1;
    r.chunk = if options.chunk_size > 0 {
        options.chunk_size
    } else {
        CHUNK_SIZE
    };
    r.memory_max = memory_limit(&options);
    r.progress_interval = options.progress_interval;
    let has_progress = match &options.progress {
        Some(_) => true,
        None => false,
    };
    if options.max_output_size < 0
        || options.max_memory < 0
        || options.chunk_size < 0
        || options.progress_interval < 0
    {
        r.err = Some(Error::General(General_Error::Incompatible_Options));
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    let expected = declared_size(expected_output_size, -1) as i64;
    r.total_out = expected;
    if has_progress {
        r.total_in = input_size(z) as i64;
    }
    if options.max_output_size > 0 {
        r.limit = options.max_output_size as i64;
    }
    if expected >= 0 {
        if r.limit >= 0 && expected > r.limit {
            let err = Error::General(General_Error::Output_Too_Short);
            r.err = Some(err);
            return Err(err);
        }
        r.limit = expected;
    }
    r.buffer_len = match &options.buffer {
        Some(buffer) => Some(buffer.len()),
        None => None,
    };
    r.progress = options.progress;
    r.z = Some(z);
    r.err = None;
    return Ok(());
}

fn lz4_stream_reserve(
    r: &mut Frame_Reader<'_, '_, '_, '_>,
    history: isize,
    need: isize,
    room: i64,
) -> Result<(), Error> {
    let mut required = history + need;
    if room >= 0 && required as i64 > room {
        required = room as isize;
    }
    if r.window.len() as isize >= required {
        return Ok(());
    }
    if let Some(buffer_len) = r.buffer_len {
        if (buffer_len as isize) < required {
            return Err(Error::General(General_Error::Incompatible_Options));
        }
        r.window = vec![0; buffer_len];
        return Ok(());
    }
    let is_mem = match &r.z {
        Some(z) => is_memory_context(z),
        None => false,
    };
    let scratch = if is_mem { 0 } else { need };
    if required > r.memory_max - scratch {
        return Err(Error::General(General_Error::Memory_Limit_Exceeded));
    }
    let extra = if need > r.chunk { need } else { r.chunk };
    let mut size = history + extra;
    if room >= 0 && size as i64 > room {
        size = room as isize;
    }
    if size < required {
        size = required;
    }
    if size > r.memory_max - scratch {
        size = r.memory_max - scratch;
    }
    let mut window: Vec<u8> = vec![0; size as usize];
    let pending = (r.written - r.flushed) as usize;
    if pending > 0 {
        let flushed = r.flushed as usize;
        let written = r.written as usize;
        window[..pending].copy_from_slice(&r.window[flushed..written]);
    }
    r.base = if r.base > r.flushed {
        r.base - r.flushed
    } else {
        0
    };
    r.written = pending as isize;
    r.flushed = 0;
    r.window = window;
    r.owns_window = true;
    return Ok(());
}

fn lz4_stream_room(r: &mut Frame_Reader<'_, '_, '_, '_>, need: isize, produced: bool) -> bool {
    if r.window.len() as isize - r.written >= need {
        return true;
    }
    if produced || r.flushed < r.written {
        return false;
    }
    let keep: isize = {
        let from_base = r.written - r.base;
        if from_base < r.history {
            from_base
        } else {
            r.history
        }
    };
    let shift = r.written - keep;
    if shift > 0 {
        let s = shift as usize;
        let w = r.written as usize;
        r.window.copy_within(s..w, 0);
    }
    r.written = keep;
    r.flushed = keep;
    r.base = if r.base > shift { r.base - shift } else { 0 };
    return r.window.len() as isize - r.written >= need;
}

fn lz4_reader_progress(r: &mut Frame_Reader<'_, '_, '_, '_>) -> Result<(), Error> {
    let bytes_out = r.total - (r.written - r.flushed) as i64;
    let consumed = r.consumed;
    let total_in = r.total_in;
    let total_out = r.total_out;
    return report_progress(&mut r.progress, consumed, bytes_out, total_in, total_out);
}

fn lz4_digest_update(r: &mut Frame_Reader<'_, '_, '_, '_>, start: usize, end: usize) {
    if end > start {
        let digest = &mut r.digest;
        let window = &r.window;
        digest.update(&window[start..end]);
    }
    return;
}

fn lz4_stream_fill(r: &mut Frame_Reader<'_, '_, '_, '_>) -> Result<(), Error> {
    let result = lz4_stream_fill_inner(r);
    let total = r.total;
    match &mut r.z {
        Some(z) => {
            (**z).bytes_written = total;
        }
        None => {}
    }
    return result;
}

fn lz4_stream_fill_inner(r: &mut Frame_Reader<'_, '_, '_, '_>) -> Result<(), Error> {
    let mut produced = false;
    loop {
        let state = r.state;
        if state == LZ4_Stream_State::Done {
            r.done = true;
            if r.total_out >= 0 && r.total != r.total_out {
                return Err(Error::General(General_Error::Size_Mismatch));
            }
            return Ok(());
        }
        if state == LZ4_Stream_State::Magic {
            if r.frames > 0 {
                let peek = match &mut r.z {
                    Some(z) => peek_u32_le(&mut **z),
                    None => Err(IO_Error::EOF),
                };
                match peek {
                    Ok(next) => {
                        if !lz4_is_magic(next) {
                            r.state = LZ4_Stream_State::Done;
                            continue;
                        }
                    }
                    Err(err) => {
                        if !lz4_input_ended(err) {
                            return Err(Error::IO(err));
                        }
                        r.state = LZ4_Stream_State::Done;
                        continue;
                    }
                }
            }
            let magic_res = match &mut r.z {
                Some(z) => read_u32_le(&mut **z),
                None => Err(IO_Error::EOF),
            };
            let magic: u32;
            match magic_res {
                Ok(v) => magic = v,
                Err(err) => return Err(lz4_input_error(err)),
            }
            r.consumed += 4;
            if magic == FRAME_MAGIC {
                let dict = match r.dictionary {
                    Some(d) => d,
                    None => &[],
                };
                let header_res = match &mut r.z {
                    Some(z) => lz4_frame_header(&mut **z, dict),
                    None => Err(Error::General(General_Error::Stream_Too_Short)),
                };
                let header = match header_res {
                    Ok(h) => h,
                    Err(err) => return Err(err),
                };
                r.consumed += header.size as i64;
                let room = if r.limit >= 0 { r.limit - r.total } else { -1 };
                r.frame_limit = r.limit;
                r.content_size = header.content_size;
                let mut room_now = room;
                if header.content_size >= 0 {
                    if room >= 0 && header.content_size > room {
                        if r.total_out >= 0 {
                            return Err(Error::General(General_Error::Size_Mismatch));
                        }
                        return Err(Error::General(General_Error::Output_Too_Short));
                    }
                    room_now = header.content_size;
                    r.frame_limit = r.total + header.content_size;
                }
                r.block_max = header.block_max;
                r.independent = header.independent;
                r.checksummed = header.block_checksum;
                r.content_hash = header.content_checksum;
                r.history = if header.independent {
                    0
                } else {
                    LZ4_WINDOW_SIZE as isize
                };
                r.frame_start = r.total;
                let mut need = header.block_max;
                if room_now >= 0 && need as i64 > room_now {
                    need = room_now as isize;
                }
                match lz4_stream_reserve(r, r.history, need, room_now) {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
                r.base = r.written;
                if header.content_checksum {
                    r.digest.reset();
                }
                r.state = LZ4_Stream_State::Frame;
                continue;
            }
            if magic >= SKIPPABLE_MAGIC_MIN && magic <= SKIPPABLE_MAGIC_MAX {
                let size_res = match &mut r.z {
                    Some(z) => read_u32_le(&mut **z),
                    None => Err(IO_Error::EOF),
                };
                let size: u32;
                match size_res {
                    Ok(v) => size = v,
                    Err(err) => return Err(lz4_input_error(err)),
                }
                let skip_res = match &mut r.z {
                    Some(z) => skip(&mut **z, size as i64),
                    None => Err(IO_Error::EOF),
                };
                match skip_res {
                    Ok(()) => {}
                    Err(err) => return Err(lz4_input_error(err)),
                }
                r.consumed += 4 + size as i64;
                r.frames += 1;
                continue;
            }
            if magic == LEGACY_MAGIC {
                let room = if r.limit >= 0 { r.limit - r.total } else { -1 };
                let mut need = LEGACY_BLOCK_SIZE;
                if room >= 0 && need as i64 > room {
                    need = room as isize;
                }
                r.history = 0;
                r.frame_limit = r.limit;
                match lz4_stream_reserve(r, 0, need, room) {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
                r.base = r.written;
                r.state = LZ4_Stream_State::Legacy;
                continue;
            }
            return Err(Error::LZ4(LZ4_Error::Invalid_Magic));
        }
        if state == LZ4_Stream_State::Frame {
            let room = if r.frame_limit >= 0 {
                r.frame_limit - r.total
            } else {
                isize::MAX as i64
            };
            let need = if (r.block_max as i64) < room {
                r.block_max
            } else {
                room as isize
            };
            if !lz4_stream_room(r, need, produced) {
                return Ok(());
            }
            let header_res = match &mut r.z {
                Some(z) => read_u32_le(&mut **z),
                None => Err(IO_Error::EOF),
            };
            let header_word: u32;
            match header_res {
                Ok(v) => header_word = v,
                Err(err) => return Err(lz4_input_error(err)),
            }
            r.consumed += 4;
            if header_word == 0 {
                if r.content_hash {
                    let expected_res = match &mut r.z {
                        Some(z) => read_u32_le(&mut **z),
                        None => Err(IO_Error::EOF),
                    };
                    let expected_word: u32;
                    match expected_res {
                        Ok(v) => expected_word = v,
                        Err(err) => return Err(lz4_input_error(err)),
                    }
                    r.consumed += 4;
                    if r.digest.digest() != expected_word {
                        return Err(Error::LZ4(LZ4_Error::Content_Checksum_Failed));
                    }
                }
                if r.content_size >= 0 && r.total - r.frame_start != r.content_size {
                    return Err(Error::General(General_Error::Size_Mismatch));
                }
                r.frames += 1;
                r.state = LZ4_Stream_State::Magic;
                continue;
            }
            let stored = (header_word & 0x8000_0000) != 0;
            let size = (header_word & 0x7fff_ffff) as usize;
            if size as isize > r.block_max {
                return Err(Error::LZ4(LZ4_Error::Block_Too_Large));
            }
            let data_res = match &mut r.z {
                Some(z) => lz4_read_block_bytes(&mut **z, size),
                None => Err(Error::General(General_Error::Stream_Too_Short)),
            };
            let data = match data_res {
                Ok(data) => data,
                Err(err) => return Err(err),
            };
            r.consumed += size as i64;
            if r.checksummed {
                let expected_res = match &mut r.z {
                    Some(z) => read_u32_le(&mut **z),
                    None => Err(IO_Error::EOF),
                };
                let expected_word: u32;
                match expected_res {
                    Ok(v) => expected_word = v,
                    Err(err) => return Err(lz4_input_error(err)),
                }
                r.consumed += 4;
                if xxh32(&data) != expected_word {
                    return Err(Error::LZ4(LZ4_Error::Block_Checksum_Failed));
                }
            }
            let overflow = if r.content_size >= 0 || r.total_out >= 0 {
                Error::General(General_Error::Size_Mismatch)
            } else {
                Error::General(General_Error::Output_Too_Short)
            };
            let start = r.written;
            if r.independent {
                r.base = start;
            }
            if stored {
                if size as i64 > room {
                    return Err(overflow);
                }
                let s = start as usize;
                r.window[s..s + size].copy_from_slice(&data);
                r.written = start + size as isize;
            } else {
                let dict = match r.dictionary {
                    Some(d) => d,
                    None => &[],
                };
                let out_end = (start + need) as usize;
                let decoded = lz4_decode(
                    &mut r.window[..out_end],
                    start as usize,
                    r.base as usize,
                    &data,
                    dict,
                    None,
                );
                match decoded.1 {
                    Ok(()) => {
                        r.written = decoded.0 as isize;
                    }
                    Err(err) => {
                        if err == Error::General(General_Error::Output_Too_Short) {
                            if need < r.block_max {
                                return Err(overflow);
                            }
                            return Err(Error::LZ4(LZ4_Error::Block_Too_Large));
                        }
                        return Err(err);
                    }
                }
            }
            if r.content_hash {
                lz4_digest_update(r, start as usize, r.written as usize);
            }
            let delta = r.written - start;
            r.total += delta as i64;
            produced = true;
            continue;
        }
        if state == LZ4_Stream_State::Legacy {
            let at_end = match &mut r.z {
                Some(z) => lz4_at_end(&mut **z),
                None => Ok(true),
            };
            let end = match at_end {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            if end {
                r.frames += 1;
                r.state = LZ4_Stream_State::Magic;
                continue;
            }
            let size_peek = match &mut r.z {
                Some(z) => peek_u32_le(&mut **z),
                None => Err(IO_Error::EOF),
            };
            let size_le: u32;
            match size_peek {
                Ok(v) => size_le = v,
                Err(err) => return Err(lz4_input_error(err)),
            }
            if lz4_is_magic(size_le) {
                r.frames += 1;
                r.state = LZ4_Stream_State::Magic;
                continue;
            }
            let room = if r.limit >= 0 {
                r.limit - r.total
            } else {
                isize::MAX as i64
            };
            let need = if (LEGACY_BLOCK_SIZE as i64) < room {
                LEGACY_BLOCK_SIZE
            } else {
                room as isize
            };
            if !lz4_stream_room(r, need, produced) {
                return Ok(());
            }
            let read_res = match &mut r.z {
                Some(z) => read_u32_le(&mut **z),
                None => Err(IO_Error::EOF),
            };
            match read_res {
                Ok(_) => {}
                Err(err) => return Err(Error::IO(err)),
            }
            let max_legacy = LEGACY_BLOCK_SIZE + LEGACY_BLOCK_SIZE / 255 + 16;
            if size_le as isize > max_legacy {
                return Err(Error::LZ4(LZ4_Error::Block_Too_Large));
            }
            let data_res = match &mut r.z {
                Some(z) => lz4_read_block_bytes(&mut **z, size_le as usize),
                None => Err(Error::General(General_Error::Stream_Too_Short)),
            };
            let data = match data_res {
                Ok(data) => data,
                Err(err) => return Err(err),
            };
            r.consumed += 4 + size_le as i64;
            let start = r.written;
            r.base = start;
            let out_end = (start + need) as usize;
            let decoded = lz4_decode(
                &mut r.window[..out_end],
                start as usize,
                start as usize,
                &data,
                &[],
                None,
            );
            match decoded.1 {
                Ok(()) => {
                    r.written = decoded.0 as isize;
                }
                Err(err) => {
                    if err == Error::General(General_Error::Output_Too_Short) {
                        if need >= LEGACY_BLOCK_SIZE {
                            return Err(Error::LZ4(LZ4_Error::Block_Too_Large));
                        }
                        if r.total_out >= 0 {
                            return Err(Error::General(General_Error::Size_Mismatch));
                        }
                        return Err(Error::General(General_Error::Output_Too_Short));
                    }
                    return Err(err);
                }
            }
            r.total += (r.written - start) as i64;
            produced = true;
            continue;
        }
    }
}

/// Reads decompressed data from a `Frame_Reader`, decoding more as needed.
pub fn frame_reader_read(
    r: &mut Frame_Reader<'_, '_, '_, '_>,
    p: &mut [u8],
) -> Result<usize, Error> {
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
            let fill = lz4_stream_fill(r);
            match fill {
                Ok(()) => {}
                Err(err) => {
                    r.err = Some(err);
                }
            }
        }
    }
    if (n > 0 || (r.done && !was_done)) && r.err.is_none() {
        let report = lz4_reader_progress(r);
        match report {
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
        Some(err) => {
            return Err(err);
        }
        None => {}
    }
    if p.len() > 0 && r.done {
        return Err(Error::IO(IO_Error::EOF));
    }
    return Ok(0);
}

/// Frees a `Frame_Reader`'s window; its context is left alone.
pub fn frame_reader_destroy<'z, 'c, 'p, 'd>(r: &mut Frame_Reader<'z, 'c, 'p, 'd>) {
    r.window = Vec::new();
    r.written = 0;
    r.flushed = 0;
    r.owns_window = false;
    r.z = None;
    return;
}

impl<'z, 'c, 'p, 'd> Read_Stream for Frame_Reader<'z, 'c, 'p, 'd> {
    fn read(&mut self, p: &mut [u8]) -> Result<usize, IO_Error> {
        match frame_reader_read(self, p) {
            Ok(n) => return Ok(n),
            Err(err) => {
                return Err(match err {
                    Error::IO(e) => e,
                    Error::General(_) => IO_Error::Unknown,
                    Error::LZ4(_) => IO_Error::Unknown,
                });
            }
        }
    }
}

/// Decompresses LZ4 frames from a context to a writer.
pub fn decompress_frame_to_writer(
    w: &mut dyn Write_Stream,
    z: &mut Context<'_>,
    expected_output_size: isize,
    options: Options<'_>,
    dictionary: &[u8],
) -> Result<(), Error> {
    let mut r: Frame_Reader<'_, '_, '_, '_> = Frame_Reader::default();
    match frame_reader_init(&mut r, z, expected_output_size, options, dictionary) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let result = decompress_frame_with_reader(w, &mut r);
    frame_reader_destroy(&mut r);
    return result;
}

fn decompress_frame_with_reader(
    w: &mut dyn Write_Stream,
    r: &mut Frame_Reader<'_, '_, '_, '_>,
) -> Result<(), Error> {
    while !r.done {
        let fill_err = lz4_stream_fill(r);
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
            match lz4_reader_progress(r) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
    }
    return Ok(());
}
