//!

use std::vec::Vec;

use crate::deps::deflate::checksum::{adler32, crc32};
use crate::deps::deflate::common::*;
use crate::deps::deflate::compress::*;
use crate::deps::deflate::deflate::{
    compress_gzip_bound, deflate_begin, deflate_block, deflate_gzip_header, deflate_state_memory,
    deflate_store, deflate_zlib_header, gzip_header_bytes, Out_Cursor,
};

/// Writer compresses to a `Stream` as data comes in; set one up with `writer_init`.
pub struct Writer<'s, 'o> {
    /// The destination stream.
    pub w: &'s mut dyn Stream,
    /// Compressor state.
    pub state: Deflate_State,
    /// Input, with the history before it.
    pub window: Vec<u8>,
    /// Compressed output not yet written.
    pub out: Vec<u8>,
    /// Bytes used in `window`.
    pub filled: isize,
    /// Bytes used in `out`.
    pub out_len: usize,
    /// Input bytes taken.
    pub total: i64,
    /// Output bytes written.
    pub flushed: i64,
    /// The zlib or gzip checksum so far.
    pub digest: u32,
    /// The first error, returned by every later call.
    pub err: Option<Error>,
    /// Per-call options.
    pub options: Options<'o>,
    /// Compression level.
    pub level: Deflate_Level,
    /// Stream format.
    pub format: Format,
    /// Matching strategy.
    pub strategy: Strategy,
    /// Whether `writer_finish` has run.
    pub finished: bool,
    /// Whether `window` was allocated by the writer.
    pub owns_window: bool,
}

impl<'s, 'o> Writer<'s, 'o> {
    /// history_size returns the history window size for the writer's format.
    pub fn history_size(&self) -> isize {
        if self.format == Format::Raw64 {
            return DEFLATE64_WINDOW_SIZE as isize;
        }
        return DEFLATE_WINDOW_SIZE as isize;
    }
}

/// writer_init sets up a Writer that compresses to a Stream.
/// The window holds twice the history plus a block and its lookahead, and `options.chunk_size` (default `DEFLATE_CHUNK_SIZE`) more, within `options.max_memory`; `options.buffer` replaces it.
pub fn writer_init<'s, 'o>(
    w: &'s mut dyn Stream,
    format: Format,
    level: Deflate_Level,
    mut options: Options<'o>,
    strategy: Strategy,
) -> Result<Writer<'s, 'o>, Error> {
    if strategy.0 > Strategy::Fixed.0
        || options.max_output_size < 0
        || options.max_memory < 0
        || options.chunk_size < 0
        || options.progress_interval < 0
    {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    let d64 = format == Format::Raw64;
    let history: isize = if d64 {
        DEFLATE64_WINDOW_SIZE as isize
    } else {
        DEFLATE_WINDOW_SIZE as isize
    };
    let state_size = deflate_state_memory(d64);
    let minimum: isize = 2 * history + DEFLATE_BLOCK_MAX as isize + DEFLATE_LOOKAHEAD as isize;
    let out_size = compress_gzip_bound(DEFLATE_BLOCK_MAX as isize) as usize;
    let available = memory_limit(&options) - state_size - out_size as isize;
    let provided = std::mem::take(&mut options.buffer);
    let mut window: Vec<u8> = Vec::new();
    let mut owns_window = false;
    if !provided.is_empty() {
        if (provided.len() as isize) < minimum {
            return Err(Error::General(General_Error::Incompatible_Options));
        }
        window = provided;
    } else if available < minimum {
        return Err(Error::General(General_Error::Memory_Limit_Exceeded));
    }

    if window.is_empty() {
        let chunk = if options.chunk_size > 0 {
            options.chunk_size
        } else {
            DEFLATE_CHUNK_SIZE
        };
        let mut size = minimum + chunk;
        if size > available {
            size = available;
        }
        if size < minimum {
            return Err(Error::General(General_Error::Memory_Limit_Exceeded));
        }
        window = vec![0u8; size as usize];
        owns_window = true;
    }

    let clamped = clamp_level(level);
    let mut writer = Writer {
        w: w,
        state: Deflate_State::default(),
        window: window,
        out: vec![0u8; out_size],
        filled: 0,
        out_len: 0,
        total: 0,
        flushed: 0,
        digest: 0,
        err: None,
        options: options,
        level: clamped,
        format: format,
        strategy: strategy,
        finished: false,
        owns_window: owns_window,
    };
    deflate_writer_start(&mut writer);
    return Ok(writer);
}

/// writer_write compresses data into a Writer, writing whole blocks out as they fill.
pub fn writer_write<'s, 'o>(dw: &mut Writer<'s, 'o>, data: &[u8]) -> Result<usize, Error> {
    if let Some(err) = dw.err {
        return Err(err);
    }
    if dw.finished {
        return Err(Error::Io(IoError::Closed));
    }
    let mut n: usize = 0;
    while n < data.len() {
        if dw.filled as usize == dw.window.len() {
            writer_slide(dw);
        }
        let room = dw.window.len() - dw.filled as usize;
        let mut k = data.len() - n;
        if k > room {
            k = room;
        }
        let mut i = 0;
        while i < k {
            dw.window[dw.filled as usize + i] = data[n + i];
            i += 1;
        }
        writer_digest(dw, &data[n..n + k]);
        dw.filled += k as isize;
        dw.total += k as i64;
        n += k;
        match writer_blocks(dw) {
            Ok(()) => {}
            Err(err) => {
                dw.err = Some(err);
                return Err(err);
            }
        }
    }
    return Ok(n);
}

/// writer_flush compresses everything a Writer holds and ends it with an empty stored block, so a decoder can produce all of it.
pub fn writer_flush<'s, 'o>(dw: &mut Writer<'s, 'o>) -> Result<(), Error> {
    if let Some(err) = dw.err {
        return Err(err);
    }
    if dw.finished {
        return Err(Error::Io(IoError::Closed));
    }
    let result = writer_sync(dw);
    match result {
        Ok(()) => return Ok(()),
        Err(err) => {
            dw.err = Some(err);
            return Err(err);
        }
    }
}

/// writer_finish compresses the rest of a Writer's data and writes the final block and the zlib or gzip trailer.
pub fn writer_finish<'s, 'o>(dw: &mut Writer<'s, 'o>) -> Result<(), Error> {
    if let Some(err) = dw.err {
        return Err(err);
    }
    if dw.finished {
        return Ok(());
    }
    match writer_end(dw) {
        Ok(()) => {
            dw.finished = true;
            return Ok(());
        }
        Err(err) => {
            dw.err = Some(err);
            return Err(err);
        }
    }
}

/// writer_destroy frees a Writer's state and buffers, but not a buffer from `options.buffer`; it doesn't finish it.
pub fn writer_destroy<'s, 'o>(dw: &mut Writer<'s, 'o>) {
    if dw.owns_window {
        dw.window.clear();
    }
    dw.window = Vec::new();
    dw.out = Vec::new();
    dw.owns_window = false;
    return;
}

/// writer_to_stream returns a Stream wrapper over a Writer.
pub fn writer_to_stream<'a, 's, 'o>(dw: &'a mut Writer<'s, 'o>) -> Writer_Stream<'a, 's, 'o> {
    return Writer_Stream { writer: dw };
}

// deflate_writer_start writes the framing header and resets compressor state.
fn deflate_writer_start<'s, 'o>(dw: &mut Writer<'s, 'o>) {
    dw.filled = 0;
    dw.out_len = 0;
    dw.total = 0;
    dw.flushed = 0;
    dw.finished = false;
    match dw.format {
        Format::Raw | Format::Raw64 => {
            dw.digest = 0;
        }
        Format::Zlib => {
            let header = deflate_zlib_header(dw.level);
            dw.out[0] = header[0];
            dw.out[1] = header[1];
            dw.out_len = 2;
            dw.digest = 1;
        }
        Format::Gzip => {
            let header = deflate_gzip_header(dw.level);
            let bytes = gzip_header_bytes(&header);
            let mut i = 0;
            while i < GZIP_HEADER_SIZE {
                dw.out[i] = bytes[i];
                i += 1;
            }
            dw.out_len = GZIP_HEADER_SIZE;
            dw.digest = 0;
        }
    }
    deflate_writer_reset_state(dw);
    return;
}

fn deflate_writer_reset_state<'s, 'o>(dw: &mut Writer<'s, 'o>) {
    dw.state.bit_buffer = 0;
    dw.state.bit_count = 0;
    deflate_begin(
        &mut dw.state,
        dw.level,
        dw.strategy,
        dw.format == Format::Raw64,
    );
    return;
}

fn writer_digest<'s, 'o>(dw: &mut Writer<'s, 'o>, data: &[u8]) {
    match dw.format {
        Format::Zlib => dw.digest = adler32(data, dw.digest),
        Format::Gzip => dw.digest = crc32(data, dw.digest),
        Format::Raw | Format::Raw64 => {}
    }
    return;
}

fn writer_slide<'s, 'o>(dw: &mut Writer<'s, 'o>) {
    let window_size = dw.history_size();
    let window_mask: isize = if dw.format == Format::Raw64 {
        DEFLATE64_WINDOW_MASK as isize
    } else {
        DEFLATE_WINDOW_MASK as isize
    };
    let mut delta = (dw.state.position as isize - window_size) & !window_mask;
    if delta < 0 {
        delta = 0;
    }
    let start = delta as usize;
    let end = dw.filled as usize;
    let mut i = 0;
    while start + i < end {
        dw.window[i] = dw.window[start + i];
        i += 1;
    }
    dw.filled -= delta as isize;
    dw.state.position -= delta as i32;
    dw.state.hash_base -= delta as i32;
    return;
}

fn writer_blocks<'s, 'o>(dw: &mut Writer<'s, 'o>) -> Result<(), Error> {
    while dw.filled - dw.state.position as isize
        >= DEFLATE_BLOCK_MAX as isize + DEFLATE_LOOKAHEAD as isize
    {
        let start = dw.out_len;
        let mut cursor = Out_Cursor::new(&mut dw.out[start..]);
        deflate_block(
            &mut dw.state,
            &mut cursor,
            &dw.window[..dw.filled as usize],
            false,
            dw.level,
            dw.strategy,
            dw.format == Format::Raw64,
        );
        if cursor.overflow {
            return Err(Error::General(General_Error::Output_Too_Short));
        }
        dw.out_len = start + cursor.pos;
        match writer_output(dw) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        match writer_progress(dw) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    return Ok(());
}

fn writer_sync<'s, 'o>(dw: &mut Writer<'s, 'o>) -> Result<(), Error> {
    while (dw.state.position as isize) < dw.filled {
        let start = dw.out_len;
        let mut cursor = Out_Cursor::new(&mut dw.out[start..]);
        deflate_block(
            &mut dw.state,
            &mut cursor,
            &dw.window[..dw.filled as usize],
            false,
            dw.level,
            dw.strategy,
            dw.format == Format::Raw64,
        );
        if cursor.overflow {
            return Err(Error::General(General_Error::Output_Too_Short));
        }
        dw.out_len = start + cursor.pos;
        match writer_output(dw) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        match writer_progress(dw) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    let start = dw.out_len;
    let mut cursor = Out_Cursor::new(&mut dw.out[start..]);
    deflate_store(&mut cursor, &mut dw.state, false, &dw.window, 0, 0);
    if cursor.overflow {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    dw.out_len = start + cursor.pos;
    match writer_output(dw) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    return writer_progress(dw);
}

fn writer_end<'s, 'o>(dw: &mut Writer<'s, 'o>) -> Result<(), Error> {
    loop {
        let start = dw.out_len;
        let mut cursor = Out_Cursor::new(&mut dw.out[start..]);
        let is_last = crate::deps::deflate::deflate::deflate_block(
            &mut dw.state,
            &mut cursor,
            &dw.window[..dw.filled as usize],
            true,
            dw.level,
            dw.strategy,
            dw.format == Format::Raw64,
        );
        if cursor.overflow {
            return Err(Error::General(General_Error::Output_Too_Short));
        }
        dw.out_len = start + cursor.pos;
        if is_last {
            break;
        }
        match writer_output(dw) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        match writer_progress(dw) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    let start = dw.out_len;
    {
        let mut cursor = Out_Cursor::new(&mut dw.out[start..]);
        crate::deps::deflate::deflate::deflate_align(&mut cursor, &mut dw.state);
        if cursor.overflow {
            return Err(Error::General(General_Error::Output_Too_Short));
        }
        dw.out_len = start + cursor.pos;
    }
    match dw.format {
        Format::Zlib => {
            let mut cursor = Out_Cursor::new(&mut dw.out[dw.out_len..]);
            cursor.write_u32_be(dw.digest);
            if cursor.overflow {
                return Err(Error::General(General_Error::Output_Too_Short));
            }
            dw.out_len += 4;
        }
        Format::Gzip => {
            let mut cursor = Out_Cursor::new(&mut dw.out[dw.out_len..]);
            cursor.write_u32_le(dw.digest);
            cursor.write_u32_le(dw.total as u32);
            if cursor.overflow {
                return Err(Error::General(General_Error::Output_Too_Short));
            }
            dw.out_len += GZIP_TRAILER_SIZE;
        }
        Format::Raw | Format::Raw64 => {}
    }
    match writer_output(dw) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    match writer_progress(dw) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    return Ok(());
}

fn writer_output<'s, 'o>(dw: &mut Writer<'s, 'o>) -> Result<(), Error> {
    if dw.out_len > 0 {
        let (written, err) = dw.w.write(&dw.out[..dw.out_len]);
        if err != IoError::None {
            return Err(Error::Io(err));
        }
        if written != dw.out_len {
            return Err(Error::Io(IoError::Short_Write));
        }
        dw.flushed += dw.out_len as i64;
        dw.out_len = 0;
    }
    return Ok(());
}

fn writer_progress<'s, 'o>(dw: &mut Writer<'s, 'o>) -> Result<(), Error> {
    let bytes_in = dw.total - (dw.filled - dw.state.position as isize) as i64;
    return report_progress(&mut dw.options, bytes_in, dw.flushed, -1, -1);
}

/// Writer_Stream adapts a Writer to the Stream boundary.
pub struct Writer_Stream<'a, 's, 'o> {
    /// The wrapped writer.
    pub writer: &'a mut Writer<'s, 'o>,
}

impl<'a, 's, 'o> Writer_Stream<'a, 's, 'o> {
    /// write compresses bytes into the stream.
    pub fn write(&mut self, data: &[u8]) -> (usize, IoError) {
        match writer_write(self.writer, data) {
            Ok(n) => return (n, IoError::None),
            Err(err) => {
                return (0, error_to_io(err));
            }
        }
    }
    /// flush flushes the stream.
    pub fn flush(&mut self) -> IoError {
        match writer_flush(self.writer) {
            Ok(()) => return IoError::None,
            Err(err) => return error_to_io(err),
        }
    }
    /// close finishes the stream.
    pub fn close(&mut self) -> IoError {
        match writer_finish(self.writer) {
            Ok(()) => return IoError::None,
            Err(err) => return error_to_io(err),
        }
    }
    /// destroy frees the writer.
    pub fn destroy(&mut self) {
        writer_destroy(self.writer);
        return;
    }
}

impl<'a, 's, 'o> Stream for Writer_Stream<'a, 's, 'o> {
    fn read(&mut self, _p: &mut [u8]) -> (usize, IoError) {
        return (0, IoError::Unsupported);
    }
    fn write(&mut self, p: &[u8]) -> (usize, IoError) {
        return Writer_Stream::write(self, p);
    }
    fn seek(&mut self, _offset: i64, _whence: Seek_From) -> (i64, IoError) {
        return (0, IoError::Unsupported);
    }
    fn size(&mut self) -> (i64, IoError) {
        return (0, IoError::Unsupported);
    }
    fn query(&mut self) -> Stream_Mode_Set {
        let mut modes = Stream_Mode_Set(0);
        modes.insert(Stream_Mode::Write);
        modes.insert(Stream_Mode::Flush);
        modes.insert(Stream_Mode::Close);
        modes.insert(Stream_Mode::Destroy);
        modes.insert(Stream_Mode::Query);
        return modes;
    }
}

fn error_to_io(err: Error) -> IoError {
    match err {
        Error::Io(io_err) => return io_err,
        Error::General(_) | Error::Deflate(_) | Error::ZLIB(_) | Error::GZIP(_) => {
            return IoError::Unknown
        }
    }
}
