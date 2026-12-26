//! Streaming LZMA/LZMA2/lzip readers and writers.

use crate::xz_codec::lzma::common::*;
use crate::xz_codec::lzma::compress::{
    compress_lzma2_bound, normalize_options, options_properties, write_header,
};
use crate::xz_codec::lzma::decompress::{
    decode_segment, decoder_init, decoder_reset_state, lzma2_fill, lzma_finish, progress_begin,
    rc_init, Decoder, LZMA2_State, Output, Output_Progress,
};
use crate::xz_codec::lzma::encoder::{
    code_one_block, encoder_create, encoder_history, encoder_memory, lzma2_chunk,
    lzma2_chunker_init, mf_avail_pub, mf_move_block, mf_room, Encoder, LZMA2_Chunker,
    Range_Encoder,
};
use crate::xz_codec::lzma::errors::{general_error, io_error, Error, General_Error, Io_Error};
use crate::xz_codec::lzma::io::{
    declared_size, memory_limit, output_reservation, report_progress, write_full, Compress_Options,
    Context, Output_Stream, LZMA_EXPANSION_MAX,
};
use crate::xz_codec::lzma::lzip::{
    lzip_member_begin, lzip_member_end, lzip_trailer, lzip_write_header, Lzip_Member,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stream_Kind {
    Alone,
    Raw,
    LZMA2,
    Lzip,
}

/// The output state of a streaming `Reader`.
pub struct Reader_Out {
    /// Number of bytes written into the reader window.
    pub written: usize,
    /// Capacity of the reader window.
    pub limit: usize,
    /// Total output bytes before the current window.
    pub base: usize,
    /// Target output end.
    pub end: usize,
}

/// A streaming decoder of `.lzma`, raw LZMA, LZMA2 or lzip.
pub struct Reader {
    pub(crate) z: Context,
    pub(crate) decoder: Decoder,
    pub(crate) lzma2: LZMA2_State,
    /// The reader's output/dictionary window.
    pub window: Vec<u8>,
    /// Output bookkeeping for the window.
    pub out: Reader_Out,
    /// Index into `window` of the next byte to return to the caller.
    pub flushed: usize,
    pub(crate) keep: usize,
    pub(crate) size: i64,
    pub(crate) kind: Stream_Kind,
    /// Whether all input has been decoded.
    pub done: bool,
    pub(crate) options: Compress_Options,
    pub(crate) total_in: i64,
    pub(crate) lzip: Lzip_Member,
    pub(crate) progress: Option<Output_Progress>,
    /// Sticky error, if any.
    pub err: Option<Error>,
}

impl Default for Reader {
    fn default() -> Self {
        return Reader {
            z: Context::init_context_from_slice(&[]),
            decoder: Decoder::default(),
            lzma2: LZMA2_State::default(),
            window: Vec::new(),
            out: Reader_Out {
                written: 0,
                limit: 0,
                base: 0,
                end: 0,
            },
            flushed: 0,
            keep: 0,
            size: -1,
            kind: Stream_Kind::Alone,
            done: false,
            options: Compress_Options::default(),
            total_in: -1,
            lzip: Lzip_Member::default(),
            progress: None,
            err: None,
        };
    }
}

struct Writer_State {
    encoder: Encoder,
}

/// A streaming encoder to an `Output_Stream`.
pub struct Writer<W: Output_Stream> {
    pub(crate) w: Option<W>,
    state: Option<Writer_State>,
    chunker: LZMA2_Chunker,
    threshold: u32,
    kind: Stream_Kind,
    pub input_size: i64,
    pub total_in: i64,
    pub flushed: i64,
    options: Compress_Options,
    crc32: u32,
    /// Sticky error, if any.
    pub err: Option<Error>,
    /// Whether `writer_finish` has completed.
    pub finished: bool,
}

impl<W: Output_Stream> Default for Writer<W> {
    fn default() -> Self {
        return Writer {
            w: None,
            state: None,
            chunker: LZMA2_Chunker {
                src_pos: 0,
                props_byte: 0,
                need_init_state: false,
                need_init_prop: false,
            },
            threshold: 0,
            kind: Stream_Kind::Alone,
            input_size: -1,
            total_in: 0,
            flushed: 0,
            options: Compress_Options::default(),
            crc32: 0,
            err: None,
            finished: false,
        };
    }
}

/// Decompresses a `.lzma` file from a context to an output stream.
pub fn decompress_to_writer<W: Output_Stream>(
    w: &mut W,
    z: Context,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    let mut r = Reader::default();
    let init = stream_init(
        &mut r,
        z,
        Stream_Kind::Alone,
        Properties::default(),
        expected_output_size,
        options,
    );
    match init {
        Ok(()) => {}
        Err(err) => {
            reader_destroy(&mut r);
            return Err(err);
        }
    }
    let result = stream_to_writer(&mut r, w);
    reader_destroy(&mut r);
    return result;
}

/// Decompresses a raw LZMA stream from a context to an output stream.
pub fn decompress_raw_to_writer<W: Output_Stream>(
    w: &mut W,
    z: Context,
    props: Properties,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    let mut r = Reader::default();
    let init = stream_init(
        &mut r,
        z,
        Stream_Kind::Raw,
        props,
        expected_output_size,
        options,
    );
    match init {
        Ok(()) => {}
        Err(err) => {
            reader_destroy(&mut r);
            return Err(err);
        }
    }
    let result = stream_to_writer(&mut r, w);
    reader_destroy(&mut r);
    return result;
}

/// Decompresses a raw LZMA stream and returns the number of unread input bytes.
pub fn decompress_raw_to_writer_unread<W: Output_Stream>(
    w: &mut W,
    z: Context,
    props: Properties,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<usize, Error> {
    let mut r = Reader::default();
    let init = stream_init(
        &mut r,
        z,
        Stream_Kind::Raw,
        props,
        expected_output_size,
        options,
    );
    match init {
        Ok(()) => {}
        Err(err) => {
            reader_destroy(&mut r);
            return Err(err);
        }
    }
    let result = stream_to_writer(&mut r, w);
    let unread = r.z.window_len();
    reader_destroy(&mut r);
    match result {
        Ok(()) => return Ok(unread),
        Err(err) => return Err(err),
    }
}

/// Decompresses a raw LZMA2 stream from a context to an output stream.
pub fn decompress_lzma2_to_writer<W: Output_Stream>(
    w: &mut W,
    z: Context,
    dict_size: u32,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    let mut r = Reader::default();
    let props = Properties {
        lc: 0,
        lp: 0,
        pb: 0,
        dict_size,
    };
    let init = stream_init(
        &mut r,
        z,
        Stream_Kind::LZMA2,
        props,
        expected_output_size,
        options,
    );
    match init {
        Ok(()) => {}
        Err(err) => {
            reader_destroy(&mut r);
            return Err(err);
        }
    }
    let result = stream_to_writer(&mut r, w);
    reader_destroy(&mut r);
    return result;
}

/// Decompresses an lzip file from a context to an output stream.
pub fn decompress_lzip_to_writer<W: Output_Stream>(
    w: &mut W,
    z: Context,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    let mut r = Reader::default();
    let init = stream_init(
        &mut r,
        z,
        Stream_Kind::Lzip,
        Properties::default(),
        expected_output_size,
        options,
    );
    match init {
        Ok(()) => {}
        Err(err) => {
            reader_destroy(&mut r);
            return Err(err);
        }
    }
    let result = stream_to_writer(&mut r, w);
    reader_destroy(&mut r);
    return result;
}

/// Sets up a `Reader` that decompresses a `.lzma` file from a context.
pub fn reader_init(
    r: &mut Reader,
    z: Context,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    let res = stream_init(
        r,
        z,
        Stream_Kind::Alone,
        Properties::default(),
        expected_output_size,
        options,
    );
    match res {
        Ok(()) => {
            r.err = None;
            return Ok(());
        }
        Err(err) => {
            r.err = Some(err);
            return Err(err);
        }
    }
}

/// Sets up a `Reader` that decompresses a raw LZMA stream from a context.
pub fn reader_init_raw(
    r: &mut Reader,
    z: Context,
    props: Properties,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    let res = stream_init(r, z, Stream_Kind::Raw, props, expected_output_size, options);
    match res {
        Ok(()) => {
            r.err = None;
            return Ok(());
        }
        Err(err) => {
            r.err = Some(err);
            return Err(err);
        }
    }
}

/// Sets up a `Reader` that decompresses a raw LZMA2 stream from a context.
pub fn reader_init_lzma2(
    r: &mut Reader,
    z: Context,
    dict_size: u32,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    let props = Properties {
        lc: 0,
        lp: 0,
        pb: 0,
        dict_size,
    };
    let res = stream_init(
        r,
        z,
        Stream_Kind::LZMA2,
        props,
        expected_output_size,
        options,
    );
    match res {
        Ok(()) => {
            r.err = None;
            return Ok(());
        }
        Err(err) => {
            r.err = Some(err);
            return Err(err);
        }
    }
}

/// Sets up a `Reader` that decompresses an lzip file from a context.
pub fn reader_init_lzip(
    r: &mut Reader,
    z: Context,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    let res = stream_init(
        r,
        z,
        Stream_Kind::Lzip,
        Properties::default(),
        expected_output_size,
        options,
    );
    match res {
        Ok(()) => {
            r.err = None;
            return Ok(());
        }
        Err(err) => {
            r.err = Some(err);
            return Err(err);
        }
    }
}

/// Reads decompressed data from a `Reader`, decoding more as needed.
pub fn reader_read(r: &mut Reader, p: &mut [u8]) -> Result<usize, Error> {
    let was_done = r.done;
    let mut n: usize = 0;
    while n < p.len() {
        if r.flushed < r.out.written {
            let mut avail = r.out.written - r.flushed;
            if avail > p.len() - n {
                avail = p.len() - n;
            }
            let mut i: usize = 0;
            while i < avail {
                p[n + i] = r.window[r.flushed + i];
                i += 1;
            }
            r.flushed += avail;
            n += avail;
        } else if r.done || r.err.is_some() {
            break;
        } else {
            let fill = stream_fill(r);
            match fill {
                Ok(()) => {}
                Err(err) => {
                    r.err = Some(err);
                }
            }
        }
    }
    if (n > 0 || (r.done && !was_done)) && r.err.is_none() {
        let prog = stream_progress(r);
        match prog {
            Ok(()) => {}
            Err(err) => {
                r.err = Some(err);
                r.flushed = r.out.written;
            }
        }
    }
    if n > 0 || r.flushed < r.out.written {
        return Ok(n);
    }
    if let Some(err) = r.err {
        return Err(err);
    }
    if !p.is_empty() && r.done {
        return Err(io_error(Io_Error::EOF));
    }
    return Ok(0);
}

/// Frees a `Reader`'s decoder and window; the context is left alone.
pub fn reader_destroy(r: &mut Reader) {
    r.decoder.probs = Vec::new();
    r.window = Vec::new();
    r.flushed = 0;
    r.out.written = 0;
    r.out.limit = 0;
    r.out.base = 0;
    r.out.end = 0;
    r.progress = None;
    r.done = true;
    return;
}

/// A wrapper that reads through a `Reader` as an `Input_Stream`-like adapter.
pub struct Reader_Stream<'a> {
    pub reader: &'a mut Reader,
}

impl<'a> Reader_Stream<'a> {
    /// Reads decompressed bytes; EOF is reported as an I/O error.
    pub fn read(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
        return reader_read(self.reader, buf);
    }

    /// Destroys the underlying reader.
    pub fn destroy(&mut self) {
        reader_destroy(self.reader);
        return;
    }
}

/// Wraps a `Reader` as a stream adapter.
pub fn reader_to_stream(r: &mut Reader) -> Reader_Stream<'_> {
    return Reader_Stream { reader: r };
}

/// Sets up a `Writer` that compresses to a `.lzma` file on an output stream.
pub fn writer_init<W: Output_Stream>(
    lw: &mut Writer<W>,
    w: W,
    level: Level,
    input_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    let props = writer_create(
        lw,
        w,
        Stream_Kind::Alone,
        level_options(level),
        input_size,
        options,
    );
    match props {
        Ok(_) => return Ok(()),
        Err(err) => return Err(err),
    }
}

/// Sets up a `Writer` that compresses to a raw LZMA stream on an output stream.
pub fn writer_init_raw<W: Output_Stream>(
    lw: &mut Writer<W>,
    w: W,
    lzma_options: Options,
    input_size: i64,
    options: Compress_Options,
) -> Result<Properties, Error> {
    return writer_create(lw, w, Stream_Kind::Raw, lzma_options, input_size, options);
}

/// Sets up a raw LZMA `Writer` and writes zip's 4-byte header and 5-byte properties before any compressed payload.
pub fn writer_init_raw_with_zip_header<W: Output_Stream>(
    lw: &mut Writer<W>,
    w: W,
    lzma_options: Options,
    input_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    let props = writer_create(lw, w, Stream_Kind::Raw, lzma_options, input_size, options)?;
    let encoded = encode_properties(props);
    let mut head = [0u8; 9];
    head[0] = 19;
    head[1] = 0;
    head[2] = PROPERTIES_SIZE as u8;
    head[3] = 0;
    let mut i: usize = 0;
    while i < PROPERTIES_SIZE {
        head[4 + i] = encoded[i];
        i += 1;
    }
    match writer_put(lw, &head) {
        Ok(()) => return Ok(()),
        Err(err) => {
            writer_destroy(lw);
            return Err(err);
        }
    }
}

/// Sets up a `Writer` that compresses to a raw LZMA2 stream on an output stream.
pub fn writer_init_lzma2<W: Output_Stream>(
    lw: &mut Writer<W>,
    w: W,
    lzma_options: Options,
    input_size: i64,
    options: Compress_Options,
) -> Result<Properties, Error> {
    return writer_create(lw, w, Stream_Kind::LZMA2, lzma_options, input_size, options);
}

/// Sets up a `Writer` that compresses to a single-member lzip file.
pub fn writer_init_lzip<W: Output_Stream>(
    lw: &mut Writer<W>,
    w: W,
    level: Level,
    input_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    let props = writer_create(
        lw,
        w,
        Stream_Kind::Lzip,
        level_options(level),
        input_size,
        options,
    );
    match props {
        Ok(_) => return Ok(()),
        Err(err) => return Err(err),
    }
}

/// Compresses data into a `Writer`, writing compressed blocks out as they fill.
pub fn writer_write<W: Output_Stream>(lw: &mut Writer<W>, p: &[u8]) -> Result<usize, Error> {
    if let Some(err) = lw.err {
        return Err(err);
    }
    if lw.finished {
        return Err(io_error(Io_Error::Closed));
    }
    let result = writer_write_body(lw, p);
    match result {
        Ok(n) => return Ok(n),
        Err(err) => {
            lw.err = Some(err);
            return Err(err);
        }
    }
}

fn writer_write_body<W: Output_Stream>(lw: &mut Writer<W>, p: &[u8]) -> Result<usize, Error> {
    if lw.input_size >= 0 && p.len() as i64 > lw.input_size - lw.total_in {
        return Err(general_error(General_Error::Size_Mismatch));
    }
    if lw.kind == Stream_Kind::Lzip {
        lw.crc32 = crc32(p, lw.crc32);
    }
    let mut n: usize = 0;
    while n < p.len() {
        let room;
        {
            let state = match lw.state.as_mut() {
                Some(state) => state,
                None => return Err(general_error(General_Error::Incompatible_Options)),
            };
            let mf = &mut state.encoder.mf;
            if mf_room(mf) == 0 {
                mf_move_block(mf);
            }
            room = mf_room(mf);
        }
        if room == 0 {
            return Err(general_error(General_Error::Output_Too_Short));
        }
        let mut k = room;
        if k > p.len() - n {
            k = p.len() - n;
        }
        {
            let state = match lw.state.as_mut() {
                Some(state) => state,
                None => return Err(general_error(General_Error::Incompatible_Options)),
            };
            let mf = &mut state.encoder.mf;
            let avail = mf_avail_pub(mf) as usize;
            let dst = mf.buf_pos + avail;
            let mut i: usize = 0;
            while i < k {
                mf.buf[dst + i] = p[n + i];
                i += 1;
            }
            mf.stream_pos = mf.stream_pos.wrapping_add(k as u32);
        }
        lw.total_in += k as i64;
        n += k;
        loop {
            let avail;
            {
                let state = match lw.state.as_ref() {
                    Some(state) => state,
                    None => return Err(general_error(General_Error::Incompatible_Options)),
                };
                avail = mf_avail_pub(&state.encoder.mf);
            }
            if avail < lw.threshold {
                break;
            }
            let step = writer_step(lw);
            match step {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
    }
    return Ok(n);
}

/// Compresses what a `Writer` still holds and ends the stream.
pub fn writer_finish<W: Output_Stream>(lw: &mut Writer<W>) -> Result<(), Error> {
    if let Some(err) = lw.err {
        return Err(err);
    }
    if lw.finished {
        return Ok(());
    }
    let result = writer_finish_body(lw);
    match result {
        Ok(()) => return Ok(()),
        Err(err) => {
            lw.err = Some(err);
            return Err(err);
        }
    }
}

fn writer_finish_body<W: Output_Stream>(lw: &mut Writer<W>) -> Result<(), Error> {
    if lw.input_size >= 0 && lw.total_in != lw.input_size {
        return Err(general_error(General_Error::Size_Mismatch));
    }
    if lw.kind == Stream_Kind::LZMA2 {
        loop {
            let src_pos;
            {
                let state = match lw.state.as_ref() {
                    Some(state) => state,
                    None => return Err(general_error(General_Error::Incompatible_Options)),
                };
                let _ = state;
                src_pos = lw.chunker.src_pos;
            }
            if src_pos >= lw.total_in {
                break;
            }
            let step = writer_step(lw);
            match step {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
        let end = [0u8; 1];
        let put_res = writer_put(lw, &end[..]);
        match put_res {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    } else {
        loop {
            let finished;
            {
                let state = match lw.state.as_ref() {
                    Some(state) => state,
                    None => return Err(general_error(General_Error::Incompatible_Options)),
                };
                finished = state.encoder.finished;
            }
            if finished {
                break;
            }
            let step = writer_step(lw);
            match step {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
    }
    if lw.kind == Stream_Kind::Lzip {
        let trailer = lzip_trailer(lw.crc32, lw.total_in, lw.flushed + LZIP_TRAILER_SIZE as i64);
        let put_res = writer_put(lw, &trailer[..]);
        match put_res {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    lw.finished = true;
    return report_progress(
        &lw.options,
        lw.total_in,
        lw.flushed,
        lw.total_in,
        lw.flushed,
    );
}

/// Frees a `Writer`'s encoder state without finishing the file.
pub fn writer_destroy<W: Output_Stream>(lw: &mut Writer<W>) {
    lw.state = None;
    lw.w = None;
    lw.err = None;
    lw.finished = false;
    lw.total_in = 0;
    lw.flushed = 0;
    lw.input_size = -1;
    return;
}

/// A wrapper that writes through a `Writer`.
pub struct Writer_Stream<'a, W: Output_Stream> {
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

/// Wraps a `Writer` as a stream adapter.
pub fn writer_to_stream<W: Output_Stream>(lw: &mut Writer<W>) -> Writer_Stream<'_, W> {
    return Writer_Stream { writer: lw };
}

fn stream_init(
    r: &mut Reader,
    z: Context,
    kind: Stream_Kind,
    mut props: Properties,
    expected_output_size: i64,
    options: Compress_Options,
) -> Result<(), Error> {
    *r = Reader::default();
    r.z = z;
    r.kind = kind;
    r.options = options;
    r.total_in = -1;
    let check = crate::xz_codec::lzma::common::check_options(&r.options);
    match check {
        Ok(()) => {}
        Err(err) => {
            reader_destroy(r);
            return Err(err);
        }
    }
    if r.options.progress.is_some() {
        r.total_in = r.z.input_size();
    }
    let mut size = declared_size(expected_output_size, -1);
    if r.options.max_output_size > 0 && size > r.options.max_output_size {
        reader_destroy(r);
        return Err(general_error(General_Error::Output_Too_Short));
    }
    match kind {
        Stream_Kind::Alone => {
            let header = match r.z.read_array::<HEADER_SIZE>() {
                Ok(h) => h,
                Err(err) => {
                    reader_destroy(r);
                    return Err(input_error(err));
                }
            };
            r.decoder.consumed = HEADER_SIZE as i64;
            let decoded = match decode_properties(&header[..PROPERTIES_SIZE]) {
                Ok(p) => p,
                Err(err) => {
                    reader_destroy(r);
                    return Err(err);
                }
            };
            props = decoded;
            let mut declared: u64 = 0;
            let mut i: usize = 0;
            while i < 8 {
                declared |= (header[PROPERTIES_SIZE + i] as u64) << (8 * i as u32);
                i += 1;
            }
            if declared != UNKNOWN_SIZE {
                if size >= 0 && size as u64 != declared {
                    reader_destroy(r);
                    return Err(general_error(General_Error::Size_Mismatch));
                }
                if declared > i64::MAX as u64 {
                    reader_destroy(r);
                    return Err(general_error(General_Error::Output_Too_Short));
                }
                size = declared as i64;
            }
        }
        Stream_Kind::Raw => {
            if !valid_properties(props) {
                reader_destroy(r);
                return Err(crate::xz_codec::lzma::errors::lzma_error(
                    crate::xz_codec::lzma::errors::LZMA_Error::Invalid_Properties,
                ));
            }
        }
        Stream_Kind::LZMA2 => {}
        Stream_Kind::Lzip => {
            let init = decoder_init(&mut r.decoder, LZIP_PROPERTIES, LZIP_LC_LP);
            match init {
                Ok(()) => {}
                Err(err) => {
                    reader_destroy(r);
                    return Err(err);
                }
            }
            let begin = lzip_member_begin(&mut r.decoder, &mut r.z, &mut r.lzip, 0);
            match begin {
                Ok(()) => {}
                Err(err) => {
                    reader_destroy(r);
                    return Err(err);
                }
            }
            props.dict_size = r.decoder.dict_size;
        }
    }
    if r.options.max_output_size > 0 && size > r.options.max_output_size {
        reader_destroy(r);
        return Err(general_error(General_Error::Output_Too_Short));
    }
    r.size = size;
    let plan = window_plan(r, props.dict_size);
    match plan {
        Ok(()) => {}
        Err(err) => {
            reader_destroy(r);
            return Err(err);
        }
    }
    if let Some(buffer) = r.options.buffer.take() {
        r.window = buffer;
        r.window.clear();
    } else {
        r.window = Vec::new();
    }
    r.out.base = 0;
    r.out.written = 0;
    if size >= 0 {
        r.out.end = size as usize;
    } else if r.options.max_output_size > 0 {
        r.out.end = r.options.max_output_size as usize;
    } else {
        r.out.end = usize::MAX;
    }
    let input_size = r.z.input_size();
    let mut bound: i64 = -1;
    if input_size >= 0 && input_size < i64::MAX / LZMA_EXPANSION_MAX as i64 {
        bound = input_size * LZMA_EXPANSION_MAX as i64;
    }
    let reservation = output_reservation(size, bound, input_size);
    let mut res = reservation;
    if res > r.out.limit {
        res = r.out.limit;
    }
    if res > 0 {
        if res > r.window.capacity() {
            r.window.reserve(res - r.window.len());
        }
        r.window.resize(res, 0);
    }
    r.progress = if r.options.progress.is_some() {
        progress_begin(&r.options, r.total_in, 0, size, 0)
    } else {
        None
    };
    match kind {
        Stream_Kind::Alone | Stream_Kind::Raw => {
            let c = rc_init(&mut r.decoder, &mut r.z);
            match c {
                Ok(()) => {}
                Err(err) => {
                    reader_destroy(r);
                    return Err(err);
                }
            }
            let lc_lp = props.lc as usize + props.lp as usize;
            let d = decoder_init(&mut r.decoder, props, lc_lp);
            match d {
                Ok(()) => {}
                Err(err) => {
                    reader_destroy(r);
                    return Err(err);
                }
            }
            decoder_reset_state(&mut r.decoder);
        }
        Stream_Kind::LZMA2 => {
            let dprops = Properties {
                lc: 4,
                lp: 0,
                pb: 0,
                dict_size: props.dict_size,
            };
            let d = decoder_init(&mut r.decoder, dprops, 4);
            match d {
                Ok(()) => {}
                Err(err) => {
                    reader_destroy(r);
                    return Err(err);
                }
            }
            r.lzma2.need_init = LZMA2_CONTROL_RESET_DICT;
        }
        Stream_Kind::Lzip => {}
    }
    return Ok(());
}

pub(crate) fn window_plan(r: &mut Reader, dict_size: u32) -> Result<(), Error> {
    let mut dict = dict_size as u64;
    if dict < DICT_SIZE_MIN as u64 {
        dict = DICT_SIZE_MIN as u64;
    }
    let max_half = (i64::MAX / 2) as u64;
    if dict > max_half {
        dict = max_half;
    }
    let dict_usize = dict as usize;
    let mut keep = dict_usize;
    let mut capacity: usize;
    if r.size >= 0 && r.size as u64 <= dict {
        keep = r.size as usize;
        capacity = r.size as usize;
    } else {
        let mut step: usize;
        if r.options.chunk_size > 0 {
            step = r.options.chunk_size as usize;
        } else {
            step = CHUNK_SIZE;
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
    if let Some(buffer) = &r.options.buffer {
        let blen = buffer.len();
        if blen < capacity && (capacity == keep || blen <= keep) {
            return Err(general_error(General_Error::Memory_Limit_Exceeded));
        }
        if capacity > blen {
            capacity = blen;
        }
    } else if capacity > memory_limit(&r.options) {
        return Err(general_error(General_Error::Memory_Limit_Exceeded));
    }
    r.keep = keep;
    r.out.limit = capacity;
    return Ok(());
}

fn stream_fill(r: &mut Reader) -> Result<(), Error> {
    if r.out.written >= r.out.limit && r.flushed == r.out.written && r.out.written > r.keep {
        let shift = r.out.written - r.keep;
        r.window.copy_within(shift..r.out.written, 0);
        r.out.written = r.keep;
        r.flushed = r.keep;
        r.out.base += shift;
    }
    let out_pos = r.out.base + r.out.written;
    let consumed_before = r.decoder.consumed;
    match r.kind {
        Stream_Kind::LZMA2 => {
            let result;
            {
                let mut out = Output {
                    buf: &mut r.window,
                    written: r.out.written,
                    limit: r.out.limit,
                    base: r.out.base,
                    end: r.out.end,
                    progress: r.progress.take(),
                };
                result = lzma2_fill(&mut r.decoder, &mut r.z, &mut out, &mut r.lzma2, r.size);
                r.out.written = out.written;
                r.progress = out.progress;
            }
            match result {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            r.done = r.lzma2.done;
            if !r.done
                && (r.out.written < r.out.limit
                    || (r.out.base + r.out.written == out_pos
                        && r.decoder.consumed == consumed_before))
            {
                if r.size >= 0 {
                    return Err(general_error(General_Error::Size_Mismatch));
                }
                return Err(general_error(General_Error::Output_Too_Short));
            }
            return Ok(());
        }
        Stream_Kind::Alone | Stream_Kind::Raw | Stream_Kind::Lzip => {
            let target: usize;
            if r.size >= 0 {
                target = r.size as usize;
            } else {
                target = r.out.end;
            }
            let mut packed: i64 = -1;
            let start = r.out.written;
            let eos: bool;
            let seg_result: Result<bool, Error>;
            {
                let mut out = Output {
                    buf: &mut r.window,
                    written: r.out.written,
                    limit: r.out.limit,
                    base: r.out.base,
                    end: r.out.end,
                    progress: r.progress.take(),
                };
                seg_result =
                    decode_segment(&mut r.decoder, &mut r.z, &mut out, target, &mut packed);
                r.out.written = out.written;
                r.progress = out.progress;
            }
            match seg_result {
                Ok(value) => eos = value,
                Err(err) => return Err(err),
            }
            if r.kind == Stream_Kind::Lzip {
                r.lzip.crc32 = crc32(&r.window[start..r.out.written], r.lzip.crc32);
            }
            if !eos && r.out.base + r.out.written < target && r.out.written >= r.out.limit {
                if r.out.base + r.out.written == out_pos && r.decoder.consumed == consumed_before {
                    if r.size >= 0 {
                        return Err(general_error(General_Error::Size_Mismatch));
                    }
                    return Err(general_error(General_Error::Output_Too_Short));
                }
                return Ok(());
            }
            if r.kind == Stream_Kind::Lzip {
                return lzip_stream_next(r, eos);
            }
            r.done = true;
            let mut out = Output {
                buf: &mut r.window,
                written: r.out.written,
                limit: r.out.limit,
                base: r.out.base,
                end: r.out.end,
                progress: r.progress.take(),
            };
            let fin = lzma_finish(&mut r.decoder, &mut r.z, &mut out, r.size, eos, false);
            r.out.written = out.written;
            r.progress = out.progress;
            return fin;
        }
    }
}

fn stream_to_writer<W: Output_Stream>(r: &mut Reader, w: &mut W) -> Result<(), Error> {
    while !r.done {
        let fill = stream_fill(r);
        let produced = r.out.written > r.flushed;
        if produced {
            let slice = &r.window[r.flushed..r.out.written];
            let write_res = write_full(w, slice);
            match write_res {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            r.flushed = r.out.written;
        }
        match fill {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        if produced || r.done {
            let prog = stream_progress(r);
            match prog {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
    }
    return Ok(());
}

fn stream_progress(r: &mut Reader) -> Result<(), Error> {
    return report_progress(
        &r.options,
        r.decoder.consumed,
        (r.out.base + r.flushed) as i64,
        r.total_in,
        r.size,
    );
}

fn writer_create<W: Output_Stream>(
    lw: &mut Writer<W>,
    w: W,
    kind: Stream_Kind,
    lzma_options: Options,
    input_size_in: i64,
    mut options: Compress_Options,
) -> Result<Properties, Error> {
    *lw = Writer::default();
    lw.w = Some(w);
    lw.kind = kind;
    if input_size_in < -1 {
        lw.input_size = -1;
    } else {
        lw.input_size = input_size_in;
    }
    let buffer_opt = options.buffer.take();
    lw.options = options;
    let result = writer_create_body(lw, kind, lzma_options, input_size_in, buffer_opt);
    match result {
        Ok(props) => return Ok(props),
        Err(err) => {
            lw.err = Some(err);
            writer_destroy(lw);
            return Err(err);
        }
    }
}

fn writer_create_body<W: Output_Stream>(
    lw: &mut Writer<W>,
    kind: Stream_Kind,
    lzma_options: Options,
    input_size_in: i64,
    buffer_opt: Option<Vec<u8>>,
) -> Result<Properties, Error> {
    let check = crate::xz_codec::lzma::common::check_options(&lw.options);
    match check {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let lzma2 = kind == Stream_Kind::LZMA2;
    let mut size: i64 = -1;
    let mut expected: u64 = UNKNOWN_SIZE;
    if input_size_in >= 0 {
        size = input_size_in;
        expected = input_size_in as u64;
    }
    let mut opts = match normalize_options(lzma_options, size, lzma2) {
        Ok(opts) => opts,
        Err(err) => return Err(err),
    };
    if kind == Stream_Kind::Lzip || (kind == Stream_Kind::Alone && input_size_in < 0) {
        opts.end_marker = true;
    }
    let threshold: u64 = if lzma2 {
        LZMA2_UNPACK_CHUNK_MAX as u64
    } else {
        CODE_BLOCK_UNPACK as u64
    } + WRITER_LOOKAHEAD as u64;
    let out_size_i64 = compress_lzma2_bound(threshold as i64) + HEADER_SIZE as i64;
    let out_size = out_size_i64 as u64;
    let limit = memory_limit(&lw.options) as u64;
    let mut keep_before: u64;
    let mut block_size: u64;
    loop {
        keep_before = encoder_history(opts.dict_size) as u64 + NUM_OPTS as u64 + 1;
        let need = keep_before + threshold + BLOCK_MOVE_ALIGN as u64;
        let extra = if need < (1u64 << 30) {
            need >> 1
        } else {
            need >> 2
        };
        block_size = (need + extra + BLOCK_SIZE_ALIGN as u64 - 1) & !(BLOCK_SIZE_ALIGN as u64 - 1);
        if block_size > BLOCK_SIZE_MAX {
            block_size = BLOCK_SIZE_MAX;
        }
        let mut memory = std::mem::size_of::<Writer_State>() as u64
            + encoder_memory(opts, expected, lzma2)
            + out_size;
        let mut short = false;
        if let Some(buffer) = &buffer_opt {
            short = (buffer.len() as u64) < need;
        } else {
            memory += block_size;
        }
        if need <= BLOCK_SIZE_MAX && !short && memory <= limit {
            break;
        }
        if opts.dict_size <= DICT_SIZE_MIN {
            if short {
                return Err(general_error(General_Error::Incompatible_Options));
            }
            return Err(general_error(General_Error::Memory_Limit_Exceeded));
        }
        let prop = lzma2_dict_prop(opts.dict_size);
        if prop == 0 {
            if short {
                return Err(general_error(General_Error::Incompatible_Options));
            }
            return Err(general_error(General_Error::Memory_Limit_Exceeded));
        }
        let new_prop = prop - 1;
        opts.dict_size = match lzma2_dict_size(new_prop) {
            Ok(s) => s,
            Err(_) => DICT_SIZE_MIN,
        };
    }
    let props = options_properties(opts);
    let block: Vec<u8>;
    if let Some(mut buffer) = buffer_opt {
        let max_len = BLOCK_SIZE_MAX as usize;
        if buffer.len() > max_len {
            buffer.truncate(max_len);
        }
        block = buffer;
    } else {
        block = vec![0u8; block_size as usize];
    }
    let block_len = block.len();
    let mut state = Writer_State {
        encoder: Encoder::default(),
    };
    {
        let e = &mut state.encoder;
        e.rc = Range_Encoder::default();
        e.rc.cap = usize::MAX;
        e.rc.limit = usize::MAX;
        e.rc.range_ = 0xFFFF_FFFF;
        match kind {
            Stream_Kind::Alone => {
                e.rc.buf = vec![0u8; HEADER_SIZE];
                e.rc.pos = HEADER_SIZE;
                write_header(&mut e.rc.buf[..], props, expected);
            }
            Stream_Kind::Lzip => {
                e.rc.buf = vec![0u8; LZIP_HEADER_SIZE];
                e.rc.pos = LZIP_HEADER_SIZE;
                lzip_write_header(&mut e.rc.buf[..], props.dict_size);
            }
            Stream_Kind::Raw | Stream_Kind::LZMA2 => {
                e.rc.buf = Vec::new();
                e.rc.pos = 0;
            }
        }
        e.rc.start = e.rc.pos;
        let create = encoder_create(e, opts, expected, lzma2);
        match create {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        let mf = &mut e.mf;
        mf.streaming = true;
        mf.buf = block;
        mf.buf_pos = 0;
        mf.block_size = block_len;
        mf.keep_before = keep_before as u32;
        mf.pos = 1;
        mf.stream_pos = 1;
    }
    lw.state = Some(state);
    lw.threshold = threshold as u32;
    if lzma2 {
        lw.chunker = lzma2_chunker_init(opts);
    }
    return Ok(props);
}

fn writer_put<W: Output_Stream>(lw: &mut Writer<W>, data: &[u8]) -> Result<(), Error> {
    let len = data.len() as i64;
    let res;
    {
        let w = match lw.w.as_mut() {
            Some(w) => w,
            None => return Err(general_error(General_Error::Incompatible_Options)),
        };
        res = write_full(w, data);
    }
    match res {
        Ok(()) => {
            lw.flushed += len;
            return Ok(());
        }
        Err(err) => return Err(err),
    }
}

fn writer_step<W: Output_Stream>(lw: &mut Writer<W>) -> Result<(), Error> {
    let now_pos;
    {
        let state = match lw.state.as_mut() {
            Some(state) => state,
            None => return Err(general_error(General_Error::Incompatible_Options)),
        };
        let e = &mut state.encoder;
        now_pos = e.now_pos64;
        if lw.kind == Stream_Kind::LZMA2 {
            let chunk_res = lzma2_chunk(e, &mut lw.chunker);
            match chunk_res {
                Ok(_) => {}
                Err(err) => return Err(err),
            }
        } else {
            code_one_block(e, 0, 0);
            if let Some(err) = e.rc.grow_err {
                return Err(err);
            }
        }
        if e.now_pos64 == now_pos && mf_avail_pub(&e.mf) > 0 {
            return Err(general_error(General_Error::Output_Too_Short));
        }
    }
    {
        let state = match lw.state.as_mut() {
            Some(state) => state,
            None => return Err(general_error(General_Error::Incompatible_Options)),
        };
        let e = &mut state.encoder;
        if e.rc.pos > 0 {
            let pos = e.rc.pos;
            let res;
            {
                let w = match lw.w.as_mut() {
                    Some(w) => w,
                    None => return Err(general_error(General_Error::Incompatible_Options)),
                };
                res = write_full(w, &e.rc.buf[..pos]);
            }
            match res {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            lw.flushed += pos as i64;
            e.rc.pos = 0;
            e.rc.start = 0;
            e.rc.buf.clear();
        }
    }
    let position;
    {
        let state = match lw.state.as_ref() {
            Some(state) => state,
            None => return Err(general_error(General_Error::Incompatible_Options)),
        };
        position = state.encoder.now_pos64;
    }
    return report_progress(&lw.options, position as i64, lw.flushed, lw.input_size, -1);
}

pub(crate) fn lzip_stream_next(r: &mut Reader, eos: bool) -> Result<(), Error> {
    let mut out = Output {
        buf: &mut r.window,
        written: r.out.written,
        limit: r.out.limit,
        base: r.out.base,
        end: r.out.end,
        progress: r.progress.take(),
    };
    let more = lzip_member_end(&mut r.decoder, &mut r.z, &mut out, &mut r.lzip, eos, r.size);
    r.out.written = out.written;
    r.progress = out.progress;
    let more = match more {
        Ok(more) => more,
        Err(err) => return Err(err),
    };
    if !more {
        r.done = true;
        return Ok(());
    }
    let begin = lzip_member_begin(
        &mut r.decoder,
        &mut r.z,
        &mut r.lzip,
        r.out.base + r.out.written,
    );
    match begin {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    if r.decoder.dict_size as usize > r.keep {
        return window_plan(r, r.decoder.dict_size);
    }
    return Ok(());
}
