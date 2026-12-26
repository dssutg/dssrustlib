//! Streaming .xz reader and writer.
//! This keeps the standalone crate free of self-referential borrows and guarantees the same output/error semantics as the one-shot codec.
#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::xz_codec::common::*;
use crate::xz_codec::compress::{branch_arch, resolve_options};
use crate::xz_codec::crc::{crc32, crc64_xz};
use crate::xz_codec::decompress::decompress_from_bytes;
use crate::xz_codec::filters::*;
use crate::xz_codec::lzma::common as lzma_common;
use crate::xz_codec::lzma::compress as lzma_compress;
use crate::xz_codec::lzma::decompress as lzma_decompress;
use crate::xz_codec::lzma::encoder as lzma_encoder;
use crate::xz_codec::lzma::errors::*;
use crate::xz_codec::lzma::io as lzma_io;
use crate::xz_codec::lzma::io::{Compress_Options, Output_Stream};
use crate::xz_codec::lzma::stream as lzma_stream;
use crate::xz_codec::sha256::Sha256;

/// A streaming xz decoder.
pub struct Reader {
    z: lzma_io::Context,
    /// Decoder flags.
    pub flags: Decode_Flags,
    /// Per-call limits and progress reporting.
    pub options: Compress_Options,
    /// Expected uncompressed size, or -1.
    pub size: i64,
    /// Total input bytes when known.
    pub total_in: i64,
    /// Bytes consumed from the input.
    pub consumed: i64,
    /// Bytes produced so far.
    pub produced: i64,
    /// Whether decoding has completed.
    pub done: bool,
    /// Sticky error.
    pub err: Option<Error>,
    /// Whether a block is currently being served.
    pub in_block: bool,
    ///
    pub lzma: lzma_stream::Reader,
    header: [u8; HEADER_SIZE],
    header_read: bool,
    decoded: Vec<u8>,
    decoded_pos: usize,
    pending_err: Option<Error>,
    started: bool,
    next_report: i64,
}

impl Default for Reader {
    fn default() -> Self {
        return Reader {
            z: lzma_io::Context::init_context_from_slice(&[]),
            flags: Decode_Flags::default(),
            options: Compress_Options::default(),
            size: -1,
            total_in: -1,
            consumed: 0,
            produced: 0,
            done: false,
            err: None,
            in_block: false,
            lzma: lzma_stream::Reader::default(),
            header: [0u8; HEADER_SIZE],
            header_read: false,
            decoded: Vec::new(),
            decoded_pos: 0,
            pending_err: None,
            started: false,
            next_report: 0,
        };
    }
}

/// Sets up a `Reader` that decodes a .xz file from a context, reading its stream header now.
pub fn reader_init(
    r: &mut Reader,
    z: lzma_io::Context,
    flags: Decode_Flags,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    *r = Reader::default();
    r.z = z;
    r.flags = flags;
    r.options = options;
    r.size = lzma_io::declared_size(expected_output_size, -1);
    r.total_in = -1;
    let check = check_options(&r.options);
    match check {
        Ok(()) => {}
        Err(err) => {
            r.err = Some(err);
            reader_destroy(r);
            return Err(err);
        }
    }
    if r.options.max_output_size > 0 && r.size > r.options.max_output_size {
        let err = general_error(General_Error::Output_Too_Short);
        r.err = Some(err);
        reader_destroy(r);
        return Err(err);
    }
    if r.options.progress.is_some() {
        r.total_in = r.z.input_size();
    }
    r.next_report = lzma_io::progress_interval(&r.options);
    let header_res = r.z.read_array::<HEADER_SIZE>();
    let header = match header_res {
        Ok(header) => header,
        Err(err) => {
            let mapped = if err == Io_Error::EOF
                || err == Io_Error::Unexpected_EOF
                || err == Io_Error::Short_Buffer
            {
                general_error(General_Error::Stream_Too_Short)
            } else {
                io_error(err)
            };
            r.err = Some(mapped);
            reader_destroy(r);
            return Err(mapped);
        }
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
        let err = xz_error(XZ_Error::Invalid_Magic);
        r.err = Some(err);
        reader_destroy(r);
        return Err(err);
    }
    if crc32(&header[6..8], 0) != crate::xz_codec::decompress::get_u32_le(&header[8..12]) {
        let err = xz_error(XZ_Error::Header_Checksum_Failed);
        r.err = Some(err);
        reader_destroy(r);
        return Err(err);
    }
    if header[6] != 0 || (header[7] & 0xF0) != 0 {
        let err = xz_error(XZ_Error::Reserved_Bit_Set);
        r.err = Some(err);
        reader_destroy(r);
        return Err(err);
    }
    r.header = header;
    r.header_read = true;
    r.err = None;
    return Ok(());
}

/// Reads decompressed bytes into `p`.
pub fn reader_read(r: &mut Reader, p: &mut [u8]) -> Result<usize, Error> {
    match r.err {
        Some(err) => return Err(err),
        None => {}
    }
    if p.is_empty() {
        if r.done && r.decoded_pos >= r.decoded.len() {
            return Err(io_error(Io_Error::EOF));
        }
        return Ok(0);
    }
    if !r.started {
        r.started = true;
        let load = ensure_decoded(r);
        match load {
            Ok(()) => {}
            Err(err) => {
                r.err = Some(err);
                r.pending_err = None;
                r.done = true;
                return Err(err);
            }
        }
    }
    if r.decoded_pos < r.decoded.len() {
        let mut avail = r.decoded.len() - r.decoded_pos;
        if avail > p.len() {
            avail = p.len();
        }
        let mut i: usize = 0;
        while i < avail {
            p[i] = r.decoded[r.decoded_pos + i];
            i += 1;
        }
        r.decoded_pos += avail;
        r.produced += avail as i64;
        let report_interval = lzma_io::progress_interval(&r.options);
        if r.options.progress.is_some() && r.produced >= r.next_report {
            r.next_report = r.produced + report_interval;
            let prog =
                lzma_io::report_progress(&r.options, r.consumed, r.produced, r.total_in, r.size);
            match prog {
                Ok(()) => {}
                Err(err) => {
                    r.err = Some(err);
                }
            }
        }
        return Ok(avail);
    }
    if r.pending_err.is_some() {
        let err = r.pending_err.take();
        r.in_block = false;
        r.done = true;
        match err {
            Some(e) => {
                r.err = Some(e);
                return Err(e);
            }
            None => {}
        }
    }
    r.in_block = false;
    r.done = true;
    return Err(io_error(Io_Error::EOF));
}

fn ensure_decoded(r: &mut Reader) -> Result<(), Error> {
    let mut input = Vec::new();
    input.extend_from_slice(&r.header[..]);
    let rest_res = r.z.read_remaining();
    let rest = match rest_res {
        Ok(rest) => rest,
        Err(err) => {
            if err == Io_Error::EOF {
                Vec::new()
            } else {
                return Err(io_error(err));
            }
        }
    };
    input.extend_from_slice(&rest[..]);
    r.consumed = input.len() as i64;
    let dict = match first_block_dict_size(&input[..]) {
        Ok(d) => d,
        Err(err) => return Err(err),
    };
    let window_check = check_reader_window(&r.options, dict, r.size);
    match window_check {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let mut decoded = Vec::new();
    let mut opts = r.options.clone();
    opts.buffer = None;
    let result = decompress_from_bytes(&mut decoded, &input[..], r.flags, r.size, opts.clone());
    r.decoded = decoded;
    r.decoded_pos = 0;
    r.in_block = !r.decoded.is_empty();
    match result {
        Ok(()) => {
            r.pending_err = None;
            return Ok(());
        }
        Err(err) => {
            let mut mapped = err;
            if err == General_Error::Stream_Too_Short {
                match truncated_block_error(&input[..], &opts) {
                    Some(alt) => mapped = alt,
                    None => {}
                }
            }
            r.pending_err = Some(mapped);
            return Ok(());
        }
    }
}

fn truncated_block_error(input: &[u8], options: &Compress_Options) -> Option<Error> {
    if input.len() <= HEADER_SIZE {
        return None;
    }
    let header_size = ((input[HEADER_SIZE] as usize) + 1) * 4;
    if header_size < 8 || HEADER_SIZE + header_size > input.len() {
        return None;
    }
    let header = &input[HEADER_SIZE..HEADER_SIZE + header_size];
    let flags = header[1];
    let mut p: usize = 2;
    let mut compressed: u64 = 0;
    let mut uncompressed: u64 = 0;
    let has_compressed = (flags & 0x40) != 0;
    let has_uncompressed = (flags & 0x80) != 0;
    if has_compressed {
        let r = read_vli(header, &mut p);
        if !r.1 {
            return None;
        }
        compressed = r.0;
    }
    if has_uncompressed {
        let r = read_vli(header, &mut p);
        if !r.1 {
            return None;
        }
        uncompressed = r.0;
    }
    let count = (flags & 0x03) as usize + 1;
    let mut dict_size: u32 = 0;
    let mut ci: usize = 0;
    while ci < count {
        let id = read_vli(header, &mut p);
        let psize = read_vli(header, &mut p);
        if !id.1 || !psize.1 || psize.0 > (header.len() - p) as u64 {
            return None;
        }
        let plen = psize.0 as usize;
        let props = &header[p..p + plen];
        p += plen;
        if id.0 == Filter_ID::LZMA2 as u64 && props.len() == 1 {
            match lzma_common::lzma2_dict_size(props[0]) {
                Ok(s) => dict_size = s,
                Err(_) => return None,
            }
        }
        ci += 1;
    }
    if !has_compressed {
        return None;
    }
    let data_start = HEADER_SIZE + header_size;
    let available = input.len() - data_start;
    if compressed <= available as u64 {
        return None;
    }
    let expected: i64;
    if has_uncompressed {
        expected = uncompressed as i64;
    } else {
        expected = -1;
    }
    let data_slice = &input[data_start..];
    let mut first_unpacked: Option<usize> = None;
    let mut first_total: Option<usize> = None;
    if data_slice.len() >= 5 {
        let control = data_slice[0];
        if control < 0x80 {
            let n = ((data_slice[1] as usize) << 8 | data_slice[2] as usize) + 1;
            first_unpacked = Some(n);
            first_total = Some(3 + n);
        } else {
            let unpacked = (((control & 0x1F) as usize) << 16
                | ((data_slice[1] as usize) << 8)
                | data_slice[2] as usize)
                + 1;
            let header = 5 + if control >= 0xC0 { 1 } else { 0 };
            let packed_len = ((data_slice[3] as usize) << 8 | data_slice[4] as usize) + 1;
            first_unpacked = Some(unpacked);
            first_total = Some(header + packed_len);
        }
    }
    let mut dec = lzma_decompress::LZMA2_Decoder::default();
    lzma_decompress::lzma2_decoder_init(&mut dec);
    let mut out = Vec::new();
    let mut inner = Compress_Options::default();
    inner.max_output_size = options.max_output_size;
    inner.max_memory = options.max_memory;
    let res = lzma_decompress::decompress_lzma2_append(
        &mut dec,
        &mut out,
        &input[data_start..],
        dict_size,
        expected,
        inner,
    );
    lzma_decompress::lzma2_decoder_destroy(&mut dec);
    match res {
        Ok(_) => return None,
        Err(err) => {
            if has_uncompressed && err == General_Error::Output_Too_Short {
                return Some(general_error(General_Error::Size_Mismatch));
            }
            if err == General_Error::Size_Mismatch {
                return Some(err);
            }
            if err == General_Error::Stream_Too_Short {
                match first_total {
                    Some(total) => {
                        if total <= available {
                            match first_unpacked {
                                Some(unpacked) => {
                                    if out.len() < unpacked {
                                        return Some(general_error(General_Error::Size_Mismatch));
                                    }
                                }
                                None => {}
                            }
                        }
                    }
                    None => {}
                }
            }
            return None;
        }
    }
}

fn first_block_dict_size(input: &[u8]) -> Result<u32, Error> {
    if input.len() <= HEADER_SIZE {
        return Ok(0);
    }
    let header_size = ((input[HEADER_SIZE] as usize) + 1) * 4;
    if header_size < 8 || HEADER_SIZE + header_size > input.len() {
        return Ok(0);
    }
    let header = &input[HEADER_SIZE..HEADER_SIZE + header_size];
    let flags = header[1];
    let count = (flags & 0x03) as usize + 1;
    let mut p: usize = 2;
    if (flags & 0x40) != 0 {
        let r = read_vli(header, &mut p);
        if !r.1 {
            return Ok(0);
        }
    }
    if (flags & 0x80) != 0 {
        let r = read_vli(header, &mut p);
        if !r.1 {
            return Ok(0);
        }
    }
    let mut dict_size: u32 = 0;
    let mut i: usize = 0;
    while i < count {
        let id = read_vli(header, &mut p);
        let psize = read_vli(header, &mut p);
        if !id.1 || !psize.1 || psize.0 > (header.len() - p) as u64 {
            return Ok(0);
        }
        let plen = psize.0 as usize;
        let props = &header[p..p + plen];
        p += plen;
        if id.0 == Filter_ID::LZMA2 as u64 && props.len() == 1 {
            match lzma_common::lzma2_dict_size(props[0]) {
                Ok(size) => dict_size = size,
                Err(_) => return Ok(0),
            }
        }
        i += 1;
    }
    return Ok(dict_size);
}

fn check_reader_window(
    options: &Compress_Options,
    dict_size: u32,
    expected_size: i64,
) -> Result<(), Error> {
    if dict_size == 0 {
        return Ok(());
    }
    let mut dict = dict_size as u64;
    if dict < lzma_common::DICT_SIZE_MIN as u64 {
        dict = lzma_common::DICT_SIZE_MIN as u64;
    }
    let max_half = (i64::MAX / 2) as u64;
    if dict > max_half {
        dict = max_half;
    }
    let dict_usize = dict as usize;
    let mut keep = dict_usize;
    let capacity: usize;
    if expected_size >= 0 && expected_size as u64 <= dict {
        keep = expected_size as usize;
        capacity = expected_size as usize;
    } else {
        let mut step: usize;
        if options.chunk_size > 0 {
            step = options.chunk_size as usize;
        } else {
            step = lzma_common::CHUNK_SIZE;
        }
        let quarter = dict_usize / 4;
        if step < quarter {
            step = quarter;
        }
        let max_add = i64::MAX as usize - dict_usize;
        if step > max_add {
            step = max_add;
        }
        capacity = dict_usize + step;
    }
    if let Some(buffer) = &options.buffer {
        let blen = buffer.len();
        if blen < capacity && (capacity == keep || blen <= keep) {
            return Err(general_error(General_Error::Memory_Limit_Exceeded));
        }
    } else if capacity > lzma_io::memory_limit(options) {
        return Err(general_error(General_Error::Memory_Limit_Exceeded));
    }
    return Ok(());
}

/// Frees a `Reader`'s decoder state.
pub fn reader_destroy(r: &mut Reader) {
    r.decoded = Vec::new();
    r.decoded_pos = 0;
    r.header_read = false;
    r.done = true;
    r.in_block = false;
    return;
}

/// Wraps a `Reader` as a stream adapter.
pub struct Reader_Stream<'a> {
    /// The wrapped reader.
    pub reader: &'a mut Reader,
}

impl<'a> Reader_Stream<'a> {
    /// Reads decompressed bytes.
    pub fn read(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
        return reader_read(self.reader, buf);
    }

    /// Destroys the reader.
    pub fn destroy(&mut self) {
        reader_destroy(self.reader);
        return;
    }
}

/// Wraps a `Reader` in a stream adapter.
pub fn reader_to_stream(r: &mut Reader) -> Reader_Stream<'_> {
    return Reader_Stream { reader: r };
}

/// A streaming xz encoder.
pub struct Writer<W: Output_Stream> {
    w: Option<W>,
    opts: Options,
    options: Compress_Options,
    check: Check,
    props: Properties,
    /// Block size records `[unpadded, uncompressed]` for the stream index.
    pub records: Vec<[u64; 2]>,
    /// Total plaintext bytes written.
    pub total_in: i64,
    /// Total compressed bytes written.
    pub total_out: i64,
    next_report: i64,
    crc32: u32,
    crc64: u64,
    sha: Sha256,
    block_plain: Vec<u8>,
    block_in: u64,
    block_open: bool,
    /// Sticky error.
    pub err: Option<Error>,
    /// Whether `writer_finish` has completed.
    pub finished: bool,
}

impl<W: Output_Stream> Default for Writer<W> {
    fn default() -> Self {
        return Writer {
            w: None,
            opts: Options::default(),
            options: Compress_Options::default(),
            check: Check::CRC64,
            props: Properties::default(),
            records: Vec::new(),
            total_in: 0,
            total_out: 0,
            next_report: 0,
            crc32: 0,
            crc64: 0,
            sha: Sha256::new(),
            block_plain: Vec::new(),
            block_in: 0,
            block_open: false,
            err: None,
            finished: false,
        };
    }
}

/// Sets up a `Writer` that encodes what is written to it as a .xz file.
pub fn writer_init<W: Output_Stream>(
    xw: &mut Writer<W>,
    w: W,
    level: Level,
    xz_options: Options,
    options: Compress_Options,
) -> Result<(), Error> {
    *xw = Writer::default();
    xw.w = Some(w);
    xw.options = options.clone();
    let check = check_options(&options);
    match check {
        Ok(()) => {}
        Err(err) => {
            xw.err = Some(err);
            writer_destroy(xw);
            return Err(err);
        }
    }
    let opts = match resolve_options_xz(level, xz_options) {
        Ok(opts) => opts,
        Err(err) => {
            xw.err = Some(err);
            writer_destroy(xw);
            return Err(err);
        }
    };
    xw.opts = opts;
    xw.check = match opts.check {
        Some(c) => c,
        None => Check::CRC64,
    };
    xw.next_report = lzma_io::progress_interval(&options);
    let props_res = validate_writer_memory(opts, &options);
    let props = match props_res {
        Ok(props) => props,
        Err(err) => {
            xw.err = Some(err);
            writer_destroy(xw);
            return Err(err);
        }
    };
    xw.props = props;
    let mut header = [0u8; HEADER_SIZE];
    let mut i: usize = 0;
    while i < HEADER_MAGIC.len() {
        header[i] = HEADER_MAGIC[i];
        i += 1;
    }
    header[7] = xw.check as u8;
    let hcrc = crc32(&header[6..8], 0);
    put_u32_le_local(&mut header[8..12], hcrc);
    let put_res = writer_put(xw, &header[..]);
    match put_res {
        Ok(()) => {
            xw.err = None;
            return Ok(());
        }
        Err(err) => {
            xw.err = Some(err);
            writer_destroy(xw);
            return Err(err);
        }
    }
}

fn resolve_options_xz(level: Level, options: Options) -> Result<Options, Error> {
    return resolve_options(level, options);
}

fn validate_writer_memory(opts: Options, options: &Compress_Options) -> Result<Properties, Error> {
    let normalized = match lzma_compress::normalize_options(opts.lzma2, -1, true) {
        Ok(o) => o,
        Err(err) => return Err(err),
    };
    let mut dict = normalized.dict_size;
    if dict < lzma_common::DICT_SIZE_MIN {
        dict = lzma_common::DICT_SIZE_MIN;
    }
    let threshold: u64 =
        lzma_common::LZMA2_UNPACK_CHUNK_MAX as u64 + lzma_common::WRITER_LOOKAHEAD as u64;
    let out_size = (lzma_compress::compress_lzma2_bound(threshold as i64)
        + lzma_common::HEADER_SIZE as i64) as u64;
    let limit = lzma_io::memory_limit(options) as u64;
    loop {
        let keep_before =
            lzma_encoder::encoder_history(dict) as u64 + lzma_common::NUM_OPTS as u64 + 1;
        let need = keep_before + threshold + lzma_common::BLOCK_MOVE_ALIGN as u64;
        let extra = if need < (1u64 << 30) {
            need >> 1
        } else {
            need >> 2
        };
        let mut block_size = (need + extra + lzma_common::BLOCK_SIZE_ALIGN as u64 - 1)
            & !(lzma_common::BLOCK_SIZE_ALIGN as u64 - 1);
        if block_size > lzma_common::BLOCK_SIZE_MAX {
            block_size = lzma_common::BLOCK_SIZE_MAX;
        }
        let mut memory =
            256 * 1024 + lzma_encoder::encoder_memory(normalized, u64::MAX, true) + out_size;
        let mut short = false;
        if let Some(buffer) = &options.buffer {
            short = (buffer.len() as u64) < need;
        } else {
            memory += block_size;
        }
        if need <= lzma_common::BLOCK_SIZE_MAX && !short && memory <= limit {
            break;
        }
        if dict <= lzma_common::DICT_SIZE_MIN {
            if short {
                return Err(general_error(General_Error::Incompatible_Options));
            }
            return Err(general_error(General_Error::Memory_Limit_Exceeded));
        }
        let prop = lzma_common::lzma2_dict_prop(dict);
        if prop == 0 {
            if short {
                return Err(general_error(General_Error::Incompatible_Options));
            }
            return Err(general_error(General_Error::Memory_Limit_Exceeded));
        }
        dict = match lzma_common::lzma2_dict_size(prop - 1) {
            Ok(s) => s,
            Err(_) => lzma_common::DICT_SIZE_MIN,
        };
    }
    let mut opts_for_props = normalized;
    opts_for_props.dict_size = dict;
    return Ok(lzma_compress::options_properties(opts_for_props));
}

/// Compresses `p`, ending a block and starting the next each `block_size` bytes.
pub fn writer_write<W: Output_Stream>(xw: &mut Writer<W>, p: &[u8]) -> Result<usize, Error> {
    if let Some(err) = xw.err {
        return Err(err);
    }
    if xw.finished {
        let err = io_error(Io_Error::Closed);
        xw.err = Some(err);
        return Err(err);
    }
    let result = writer_write_body(xw, p);
    match result {
        Ok(n) => return Ok(n),
        Err(err) => {
            xw.err = Some(err);
            return Err(err);
        }
    }
}

fn writer_write_body<W: Output_Stream>(xw: &mut Writer<W>, p: &[u8]) -> Result<usize, Error> {
    let mut n: usize = 0;
    while n < p.len() {
        if !xw.block_open {
            xw.block_open = true;
            xw.block_plain.clear();
            xw.block_in = 0;
            xw.crc32 = 0;
            xw.crc64 = 0;
            xw.sha = Sha256::new();
        }
        let mut k = p.len() - n;
        if xw.opts.block_size > 0 {
            let remain = xw.opts.block_size - xw.block_in as i64;
            if remain < k as i64 {
                k = remain as usize;
            }
        }
        let chunk = &p[n..n + k];
        xw.block_plain.extend_from_slice(chunk);
        match xw.check {
            Check::None => {}
            Check::CRC32 => {
                xw.crc32 = crc32(chunk, xw.crc32);
            }
            Check::CRC64 => {
                xw.crc64 = crc64_xz(chunk, xw.crc64);
            }
            Check::SHA256 => {
                xw.sha.update(chunk);
            }
            Check::Invalid => {}
        }
        xw.block_in += k as u64;
        xw.total_in += k as i64;
        n += k;
        if xw.opts.block_size > 0 && xw.block_in == xw.opts.block_size as u64 {
            let end_res = end_block(xw);
            match end_res {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
        if xw.total_in >= xw.next_report {
            xw.next_report = xw.total_in + lzma_io::progress_interval(&xw.options);
            let prog = lzma_io::report_progress(&xw.options, xw.total_in, xw.total_out, -1, -1);
            match prog {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
    }
    return Ok(n);
}

fn end_block<W: Output_Stream>(xw: &mut Writer<W>) -> Result<(), Error> {
    if !xw.block_open {
        return Ok(());
    }
    let plain = std::mem::take(&mut xw.block_plain);
    let plain_len = plain.len();
    let mut data = plain;
    let mut fi: usize = 0;
    while fi < xw.opts.filter_count as usize {
        let f = xw.opts.filters[fi];
        if f.id == Filter_ID::Delta {
            let mut state = Delta_State::default();
            delta_init(&mut state, f.delta_distance as usize);
            delta_encode(&mut state, &mut data[..]);
        } else {
            let mut state = Branch_State::default();
            branch_init(&mut state, branch_arch(f.id), f.start_offset);
            branch_encode(&mut state, &mut data[..]);
        }
        fi += 1;
    }
    let mut packed = Vec::new();
    let mut inner = Compress_Options::default();
    inner.max_memory = xw.options.max_memory;
    let compress_res =
        lzma_compress::compress_lzma2_to_dynamic(&mut packed, &data[..], xw.opts.lzma2, inner);
    match compress_res {
        Ok(_) => {}
        Err(err) => return Err(err),
    }
    let mut header = [0u8; 64];
    let header_len = crate::xz_codec::compress::block_header_bytes(
        &mut header[..],
        xw.opts,
        xw.props,
        0,
        0,
        false,
    );
    let block_start = xw.total_out;
    let put_header = writer_put(xw, &header[..header_len]);
    match put_header {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let put_packed = writer_put(xw, &packed[..]);
    match put_packed {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let rest = (xw.total_out - block_start) % 4;
    if rest != 0 {
        let zeros = [0u8; 4];
        let put_pad = writer_put(xw, &zeros[..4 - rest as usize]);
        match put_pad {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    let mut check_buf = [0u8; 64];
    let check_size = CHECK_SIZES[xw.check as u8 as usize];
    match xw.check {
        Check::None => {}
        Check::CRC32 => {
            put_u32_le_local(&mut check_buf[..4], xw.crc32);
        }
        Check::CRC64 => {
            put_u64_le_local(&mut check_buf[..8], xw.crc64);
        }
        Check::SHA256 => {
            let mut digest = [0u8; 32];
            xw.sha.finalize(&mut digest[..]);
            let mut k: usize = 0;
            while k < 32 {
                check_buf[k] = digest[k];
                k += 1;
            }
        }
        Check::Invalid => {}
    }
    let put_check = writer_put(xw, &check_buf[..check_size]);
    match put_check {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    xw.records.push([
        (header_len + packed.len() + check_size) as u64,
        plain_len as u64,
    ]);
    xw.block_plain.clear();
    xw.block_in = 0;
    xw.block_open = false;
    xw.crc32 = 0;
    xw.crc64 = 0;
    xw.sha = Sha256::new();
    return Ok(());
}

/// Ends the last block and writes the index and stream footer.
pub fn writer_finish<W: Output_Stream>(xw: &mut Writer<W>) -> Result<(), Error> {
    if let Some(err) = xw.err {
        return Err(err);
    }
    if xw.finished {
        return Ok(());
    }
    let result = writer_finish_body(xw);
    match result {
        Ok(()) => return Ok(()),
        Err(err) => {
            xw.err = Some(err);
            return Err(err);
        }
    }
}

fn writer_finish_body<W: Output_Stream>(xw: &mut Writer<W>) -> Result<(), Error> {
    if xw.block_open {
        let end_res = end_block(xw);
        match end_res {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    let mut index = Vec::new();
    index.push(0u8);
    let mut vli = [0u8; VLI_BYTES_MAX];
    let n = write_vli(&mut vli[..], xw.records.len() as u64);
    index.extend_from_slice(&vli[..n]);
    let mut ri: usize = 0;
    while ri < xw.records.len() {
        let n1 = write_vli(&mut vli[..], xw.records[ri][0]);
        index.extend_from_slice(&vli[..n1]);
        let n2 = write_vli(&mut vli[..], xw.records[ri][1]);
        index.extend_from_slice(&vli[..n2]);
        ri += 1;
    }
    while index.len() % 4 != 0 {
        index.push(0);
    }
    let index_crc = crc32(&index[..], 0);
    put_u32_le_local(&mut vli[..4], index_crc);
    index.extend_from_slice(&vli[..4]);
    let index_size = index.len();
    let put_index = writer_put(xw, &index[..]);
    match put_index {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let mut footer = [0u8; FOOTER_SIZE];
    put_u32_le_local(&mut footer[4..8], (index_size / 4 - 1) as u32);
    footer[9] = xw.check as u8;
    footer[10] = FOOTER_MAGIC[0];
    footer[11] = FOOTER_MAGIC[1];
    let fcrc = crc32(&footer[4..10], 0);
    put_u32_le_local(&mut footer[0..4], fcrc);
    let put_footer = writer_put(xw, &footer[..]);
    match put_footer {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    xw.finished = true;
    return lzma_io::report_progress(
        &xw.options,
        xw.total_in,
        xw.total_out,
        xw.total_in,
        xw.total_out,
    );
}

/// Frees a `Writer`'s encoder state without finishing the file.
pub fn writer_destroy<W: Output_Stream>(xw: &mut Writer<W>) {
    xw.block_plain.clear();
    xw.records.clear();
    xw.sha = Sha256::new();
    xw.block_open = false;
    xw.w = None;
    xw.finished = false;
    xw.err = None;
    return;
}

/// Wraps a `Writer` as a stream adapter.
pub struct Writer_Stream<'a, W: Output_Stream> {
    /// The wrapped writer.
    pub writer: &'a mut Writer<W>,
}

impl<'a, W: Output_Stream> Writer_Stream<'a, W> {
    /// Writes bytes through the writer.
    pub fn write(&mut self, data: &[u8]) -> Result<usize, Error> {
        return writer_write(self.writer, data);
    }

    /// Finishes the writer.
    pub fn close(&mut self) -> Result<(), Error> {
        return writer_finish(self.writer);
    }

    /// Destroys the writer.
    pub fn destroy(&mut self) {
        writer_destroy(self.writer);
        return;
    }
}

/// Wraps a `Writer` in a stream adapter.
pub fn writer_to_stream<W: Output_Stream>(xw: &mut Writer<W>) -> Writer_Stream<'_, W> {
    return Writer_Stream { writer: xw };
}

/// Decompresses a .xz file from a context to an output stream.
pub fn decompress_to_writer<W: Output_Stream>(
    w: &mut W,
    z: lzma_io::Context,
    flags: Decode_Flags,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    let mut r = Reader::default();
    let init = reader_init(&mut r, z, flags, expected_output_size, options);
    match init {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let mut buf = [0u8; 64 * 1024];
    loop {
        let res = reader_read(&mut r, &mut buf[..]);
        match res {
            Ok(n) => {
                if n > 0 {
                    let wr = lzma_io::write_full(w, &buf[..n]);
                    match wr {
                        Ok(()) => {}
                        Err(err) => {
                            reader_destroy(&mut r);
                            return Err(err);
                        }
                    }
                }
            }
            Err(err) => {
                reader_destroy(&mut r);
                if err == Io_Error::EOF {
                    return Ok(());
                }
                return Err(err);
            }
        }
    }
}

/// Decompresses an xz stream to a writer and returns the unread input bytes.
pub fn decompress_to_writer_unread<W: Output_Stream>(
    w: &mut W,
    z: lzma_io::Context,
    flags: Decode_Flags,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<usize, Error> {
    let mut r = Reader::default();
    let init = reader_init(&mut r, z, flags, expected_output_size, options);
    match init {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let mut buf = [0u8; 64 * 1024];
    loop {
        let res = reader_read(&mut r, &mut buf[..]);
        match res {
            Ok(n) => {
                if n > 0 {
                    let wr = lzma_io::write_full(w, &buf[..n]);
                    match wr {
                        Ok(()) => {}
                        Err(err) => {
                            reader_destroy(&mut r);
                            return Err(err);
                        }
                    }
                }
            }
            Err(err) => {
                if err == Io_Error::EOF {
                    let unread = r.z.window_len();
                    reader_destroy(&mut r);
                    return Ok(unread);
                }
                reader_destroy(&mut r);
                return Err(err);
            }
        }
    }
}

fn writer_put<W: Output_Stream>(xw: &mut Writer<W>, data: &[u8]) -> Result<(), Error> {
    let res;
    {
        let w = match xw.w.as_mut() {
            Some(w) => w,
            None => return Err(general_error(General_Error::Incompatible_Options)),
        };
        res = lzma_io::write_full(w, data);
    }
    match res {
        Ok(()) => {
            xw.total_out += data.len() as i64;
            return Ok(());
        }
        Err(err) => return Err(err),
    }
}

fn put_u32_le_local(dst: &mut [u8], v: u32) {
    dst[0] = v as u8;
    dst[1] = (v >> 8) as u8;
    dst[2] = (v >> 16) as u8;
    dst[3] = (v >> 24) as u8;
    return;
}

fn put_u64_le_local(dst: &mut [u8], v: u64) {
    put_u32_le_local(&mut dst[0..4], v as u32);
    put_u32_le_local(&mut dst[4..8], (v >> 32) as u32);
    return;
}
