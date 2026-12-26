//! gzip member decoding (RFC 1952) layered on the raw Deflate inflater.

use std::vec::Vec;

use crate::deflate_codec::checksum::crc32;
use crate::deflate_codec::common::*;
use crate::deflate_codec::compress::*;
use crate::deflate_codec::inflate::{
    inflate_progress_init, inflate_progress_step, inflate_stream_to_writer, inflate_to_buffer,
};

fn inflate_gzip_skip_string(
    z: &mut Context,
    crc: &mut Option<u32>,
    too_long: GZIP_Error,
) -> Result<usize, Error> {
    let mut i: usize = 0;
    loop {
        if i >= GZIP_STRING_MAX {
            return Err(Error::GZIP(too_long));
        }
        let b = match read_u8(z) {
            Ok(v) => v,
            Err(io_err) => return Err(inflate_input_error(io_err)),
        };
        if let Some(value) = crc.as_mut() {
            *value = crc32(&[b], *value);
        }
        if b == 0 {
            return Ok(i + 1);
        }
        i += 1;
    }
}

fn inflate_gzip_skip_bytes(
    z: &mut Context,
    crc: &mut Option<u32>,
    count: usize,
) -> Result<(), Error> {
    match crc.as_mut() {
        None => {
            let err = skip(z, count as i64);
            if err != IoError::None {
                return Err(inflate_input_error(err));
            }
            return Ok(());
        }
        Some(_) => {
            let mut buffer = [0u8; 256];
            let mut remaining = count;
            while remaining > 0 {
                let mut chunk_len = remaining;
                if chunk_len > buffer.len() {
                    chunk_len = buffer.len();
                }
                let err = read_slice(z, &mut buffer[..chunk_len]);
                if err != IoError::None {
                    return Err(inflate_input_error(err));
                }
                if let Some(value) = crc.as_mut() {
                    *value = crc32(&buffer[..chunk_len], *value);
                }
                remaining -= chunk_len;
            }
            return Ok(());
        }
    }
}

/// inflate_gzip_header reads and validates a gzip member header.
pub(crate) fn inflate_gzip_header(z: &mut Context) -> Result<(Gzip_Header, usize), Error> {
    let mut raw = [0u8; GZIP_HEADER_SIZE];
    let read_err = read_slice(z, &mut raw);
    if read_err != IoError::None {
        if inflate_input_ended(read_err) {
            return Err(Error::General(General_Error::File_Too_Short));
        }
        return Err(Error::Io(read_err));
    }
    let mut size = GZIP_HEADER_SIZE;
    let magic_value = (raw[0] as u16) | ((raw[1] as u16) << 8);
    let magic = if magic_value == Gzip_Magic::GZIP as u16 {
        Gzip_Magic::GZIP
    } else {
        return Err(Error::GZIP(GZIP_Error::Invalid_GZIP_Signature));
    };
    if raw[2] != GZIP_COMPRESSION_DEFLATE {
        return Err(Error::General(General_Error::Unknown_Compression_Method));
    }
    let mut header = Gzip_Header {
        magic: magic,
        compression_method: Gzip_Compression::DEFLATE,
        flags: Gzip_Header_Flags(raw[3]),
        modification_time: (raw[4] as u32)
            | ((raw[5] as u32) << 8)
            | ((raw[6] as u32) << 16)
            | ((raw[7] as u32) << 24),
        xfl: Gzip_Compression_Flags(raw[8]),
        os: gzip_os_from_u8(raw[9]),
    };
    if header.os == Gzip_OS::_Unknown || header.os == Gzip_OS::Unknown {
        header.os = Gzip_OS::Unknown;
    }
    let flags = header.flags;
    if flags.has_reserved() {
        return Err(Error::GZIP(GZIP_Error::Reserved_Flag_Set));
    }
    let mut crc: Option<u32> = None;
    if flags.header_crc() {
        crc = Some(crc32(&raw, 0));
    }
    if flags.extra() {
        let mut xlen_bytes = [0u8; 2];
        let xlen_err = read_slice(z, &mut xlen_bytes);
        if xlen_err != IoError::None {
            return Err(inflate_input_error(xlen_err));
        }
        let xlen_value = (xlen_bytes[0] as u16) | ((xlen_bytes[1] as u16) << 8);
        size += 2 + xlen_value as usize;
        if let Some(value) = crc.as_mut() {
            *value = crc32(&xlen_bytes, *value);
        }
        let mut xlen = xlen_value as usize;
        while xlen > 0 {
            if xlen < 4 {
                return Err(Error::GZIP(GZIP_Error::Invalid_Extra_Data));
            }
            let mut field = [0u8; 4];
            let field_err = read_slice(z, &mut field);
            if field_err != IoError::None {
                return Err(inflate_input_error(field_err));
            }
            if let Some(value) = crc.as_mut() {
                *value = crc32(&field, *value);
            }
            xlen -= 4;
            let field_len = (field[2] as usize) | ((field[3] as usize) << 8);
            if field_len > xlen {
                return Err(Error::GZIP(GZIP_Error::Invalid_Extra_Data));
            }
            match inflate_gzip_skip_bytes(z, &mut crc, field_len) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            xlen -= field_len;
        }
    }
    if flags.name() {
        match inflate_gzip_skip_string(z, &mut crc, GZIP_Error::Original_Name_Too_Long) {
            Ok(n) => size += n,
            Err(err) => return Err(err),
        }
    }
    if flags.comment() {
        match inflate_gzip_skip_string(z, &mut crc, GZIP_Error::Comment_Too_Long) {
            Ok(n) => size += n,
            Err(err) => return Err(err),
        }
    }
    if flags.header_crc() {
        let header_crc = match read_u16_le(z) {
            Ok(value) => value,
            Err(io_err) => return Err(inflate_input_error(io_err)),
        };
        size += 2;
        let expected_crc = match crc {
            Some(value) => (value & 0xffff) as u16,
            None => 0,
        };
        if header_crc != expected_crc {
            return Err(Error::GZIP(GZIP_Error::Header_CRC_Invalid));
        }
    }
    return Ok((header, size));
}

/// decompress_gzip_from_context decompresses a gzip file from a Context into its output vector.
pub fn decompress_gzip_from_context<'a>(
    z: &mut Context,
    expected_output_size: isize,
    options: Options<'a>,
) -> Result<(), Error> {
    let expected = declared_size(expected_output_size, -1);
    if expected > output_limit(&options) {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    let mut isize_hint: i64 = -1;
    if is_memory_context(z) && z.window_len() >= GZIP_TRAILER_SIZE {
        let tail = z.window_end - 4;
        let hint = (z.buffer[tail] as i64)
            | ((z.buffer[tail + 1] as i64) << 8)
            | ((z.buffer[tail + 2] as i64) << 16)
            | ((z.buffer[tail + 3] as i64) << 24);
        isize_hint = hint;
        if isize_hint > INFLATE_INITIAL_SIZE_MAX as i64 {
            isize_hint = INFLATE_INITIAL_SIZE_MAX as i64;
        }
    }
    let size_hint = declared_size(expected, isize_hint);
    let mut p = Inflate_Progress {
        options: Options::default(),
        bytes_in: 0,
        start: 0,
        total_in: -1,
        total_out: -1,
        next: i64::MAX,
    };
    match inflate_progress_init(&mut p, z, expected, options) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let mut start: usize = 0;
    loop {
        let (_header, header_size) = match inflate_gzip_header(z) {
            Ok(result) => result,
            Err(err) => return Err(err),
        };
        p.bytes_in += header_size as i64;
        let mut digest: u32 = 0;
        let (end, err) = inflate_to_buffer(
            z,
            expected,
            &mut p,
            start,
            size_hint,
            Inflate_Checksum::CRC32,
            &mut digest,
            false,
        );
        if let Some(err) = err {
            return Err(err);
        }
        let member_len = end - start;
        let crc = match read_u32_le(z) {
            Ok(value) => value,
            Err(io_err) => return Err(inflate_input_error(io_err)),
        };
        let declared_size_value = match read_u32_le(z) {
            Ok(value) => value,
            Err(io_err) => return Err(inflate_input_error(io_err)),
        };
        p.bytes_in += GZIP_TRAILER_SIZE as i64;
        if digest != crc {
            return Err(Error::GZIP(GZIP_Error::Payload_CRC_Invalid));
        }
        if member_len as u32 != declared_size_value {
            return Err(Error::GZIP(GZIP_Error::Payload_Length_Invalid));
        }
        let bytes_in = p.bytes_in;
        match inflate_progress_step(&mut p, bytes_in, end as i64) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        start = end;
        let magic_result = peek_u16_le(z);
        match magic_result {
            Ok(magic) => {
                if magic != Gzip_Magic::GZIP as u16 {
                    if expected >= 0 && start != expected as usize {
                        return Err(Error::General(General_Error::Size_Mismatch));
                    }
                    return Ok(());
                }
            }
            Err(io_err) => {
                if !inflate_input_ended(io_err) {
                    return Err(Error::Io(io_err));
                }
                if expected >= 0 && start != expected as usize {
                    return Err(Error::General(General_Error::Size_Mismatch));
                }
                return Ok(());
            }
        }
    }
}

/// decompress_gzip decompresses a gzip file from a byte slice into a dynamic vector.
pub fn decompress_gzip<'a>(
    output: &mut Vec<u8>,
    input: &[u8],
    expected_output_size: isize,
    options: Options<'a>,
) -> Result<(), Error> {
    let mut z = init_context_from_slice(input);
    let old = std::mem::take(output);
    z.output = Some(old);
    let result = decompress_gzip_from_context(&mut z, expected_output_size, options);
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

/// decompress_gzip_to_writer decompresses gzip members from a Context to a Stream.
pub fn decompress_gzip_to_writer<'a>(
    w: &mut dyn Stream,
    z: Context,
    expected_output_size: isize,
    options: Options<'a>,
) -> Result<(), Error> {
    let result = inflate_stream_to_writer(w, z, Format::Gzip, expected_output_size, options);
    match result {
        Ok(_) => return Ok(()),
        Err(err) => return Err(err),
    }
}

/// decompress_gzip_from_bytes decompresses a gzip file from a byte slice into a dynamic vector.
pub fn decompress_gzip_from_bytes<'a>(
    output: &mut Vec<u8>,
    input: &[u8],
    expected_output_size: isize,
    options: Options<'a>,
) -> Result<(), Error> {
    return decompress_gzip(output, input, expected_output_size, options);
}
