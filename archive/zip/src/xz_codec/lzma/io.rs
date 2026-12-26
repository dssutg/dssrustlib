//! Input contexts, output streams and per-call options.

use crate::xz_codec::lzma::errors::{general_error, io_error, Error, General_Error, Io_Error};
use std::sync::Arc;

/// Maximum output a buffer grows to when no limit is given (4 GiB, 64-bit).
pub const COMPRESS_OUTPUT_ALLOCATE_MAX: usize = 1_usize << 32;
/// Default cap on decoder working memory (4 GiB, 64-bit).
pub const COMPRESS_MEMORY_MAX: usize = COMPRESS_OUTPUT_ALLOCATE_MAX;
/// Output reserved up front when neither output nor input size is known.
pub const COMPRESS_RESERVE_DEFAULT: usize = 64 * 1024;
/// Most output reserved up front.
pub const COMPRESS_INITIAL_RESERVATION: usize = 16 * 1024 * 1024;
/// With only the input size known, reserve this multiple of it.
pub const COMPRESS_INITIAL_RESERVATION_RATIO: usize = 4;
/// Least an output buffer grows by.
pub const COMPRESS_GROWTH_MIN: usize = 4 * 1024;
/// After this size, grow by a quarter rather than doubling.
pub const COMPRESS_GROWTH_STEP: usize = 16 * 1024 * 1024;
/// Default bytes between in-memory progress calls.
pub const PROGRESS_INTERVAL_DEFAULT: i64 = 1 << 20;
/// Most output each LZMA input byte can produce.
pub const LZMA_EXPANSION_MAX: usize = 7168;
/// Size of the read buffer a stream context allocates.
pub const CONTEXT_WINDOW_SIZE: usize = 64 * 1024;
/// How many bytes a stream context keeps for rewind.
pub const CONTEXT_HISTORY: usize = 16;

/// Where a stream seek starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seek_From {
    /// From the start of the stream.
    Start,
    /// From the current position.
    Current,
    /// From the end of the stream.
    End,
}

/// Boundary trait for an input stream.
/// `Ok(0)` means no progress; return `Err(Io_Error::EOF)` at end of stream.
pub trait Input_Stream {
    /// Reads up to `buf.len()` bytes; `Err(EOF)` means end of stream.
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Io_Error>;
    /// Seeks and returns the new absolute position.
    fn seek(&mut self, offset: i64, whence: Seek_From) -> Result<i64, Io_Error>;
    /// Returns the total stream size.
    fn size(&mut self) -> Result<i64, Io_Error>;
    /// Reads at an absolute offset; optional, returns `Unsupported` by default.
    fn read_at(&mut self, _buf: &mut [u8], _offset: i64) -> Result<usize, Io_Error> {
        return Err(Io_Error::Unsupported);
    }
}

/// Boundary trait for an output stream.
pub trait Output_Stream {
    /// Writes up to `data.len()` bytes and returns the count accepted.
    fn write(&mut self, data: &[u8]) -> Result<usize, Io_Error>;
}

impl Output_Stream for Vec<u8> {
    fn write(&mut self, data: &[u8]) -> Result<usize, Io_Error> {
        self.extend_from_slice(data);
        return Ok(data.len());
    }
}

impl<T: Output_Stream + ?Sized> Output_Stream for &mut T {
    fn write(&mut self, data: &[u8]) -> Result<usize, Io_Error> {
        return (**self).write(data);
    }
}

/// Writes all of `data` to `w`, reporting a short write as `Short_Write`.
pub fn write_full<W: Output_Stream + ?Sized>(w: &mut W, data: &[u8]) -> Result<(), Error> {
    let mut pos: usize = 0;
    while pos < data.len() {
        let rest = &data[pos..];
        let n = match w.write(rest) {
            Ok(n) => n,
            Err(err) => return Err(io_error(err)),
        };
        if n == 0 {
            return Err(io_error(Io_Error::Short_Write));
        }
        if n > rest.len() {
            return Err(io_error(Io_Error::Unknown));
        }
        pos += n;
        if n < rest.len() {
            return Err(io_error(Io_Error::Short_Write));
        }
    }
    return Ok(());
}

/// One progress report, mirroring `core:compress.Progress`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Progress {
    /// Bytes read so far.
    pub bytes_in: i64,
    /// Bytes written so far.
    pub bytes_out: i64,
    /// Input total, or -1 when unknown.
    pub total_in: i64,
    /// Output total, or -1 when unknown.
    pub total_out: i64,
    /// The member's path.
    pub member: String,
    /// The member's index.
    pub member_index: i32,
    /// The member count.
    pub member_count: i32,
    /// The archive bytes read so far.
    pub archive_in: i64,
    /// The archive total input size.
    pub archive_total_in: i64,
}

/// Boundary callback for progress reporting.
/// Returning `true` cancels the operation with `General_Error::Canceled`.
pub trait Progress_Handler {
    /// Receives a progress snapshot.
    fn progress(&self, progress: &Progress) -> bool;
}

/// Per-call limits, caller buffers and progress reporting.
#[derive(Clone)]
pub struct Compress_Options {
    /// Output cap; zero means `COMPRESS_OUTPUT_ALLOCATE_MAX` (or no limit for readers).
    pub max_output_size: i64,
    /// Working memory cap; zero means `COMPRESS_MEMORY_MAX`.
    pub max_memory: i64,
    /// Streaming output chunk size; zero means the codec default.
    pub chunk_size: i64,
    /// Caller-owned buffer for streaming decoders or writers.
    pub buffer: Option<Vec<u8>>,
    /// Progress callback.
    pub progress: Option<Arc<dyn Progress_Handler>>,
    /// Bytes between in-memory progress calls; zero means `PROGRESS_INTERVAL_DEFAULT`.
    pub progress_interval: i64,
}

impl Default for Compress_Options {
    fn default() -> Self {
        return Compress_Options {
            max_output_size: 0,
            max_memory: 0,
            chunk_size: 0,
            buffer: None,
            progress: None,
            progress_interval: 0,
        };
    }
}

impl std::fmt::Debug for Compress_Options {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return f
            .debug_struct("Compress_Options")
            .field("max_output_size", &self.max_output_size)
            .field("max_memory", &self.max_memory)
            .field("chunk_size", &self.chunk_size)
            .field("buffer", &self.buffer)
            .field("has_progress", &self.progress.is_some())
            .field("progress_interval", &self.progress_interval)
            .finish();
    }
}

/// Returns `options.max_output_size`, or the default allocation cap when zero.
pub fn output_limit(options: &Compress_Options) -> usize {
    if options.max_output_size == 0 {
        return COMPRESS_OUTPUT_ALLOCATE_MAX;
    }
    return options.max_output_size as usize;
}

/// Returns `options.max_memory`, or the default memory cap when zero.
pub fn memory_limit(options: &Compress_Options) -> usize {
    if options.max_memory == 0 {
        return COMPRESS_MEMORY_MAX;
    }
    return options.max_memory as usize;
}

/// Returns `options.progress_interval`, or the default interval when zero.
pub fn progress_interval(options: &Compress_Options) -> i64 {
    if options.progress_interval == 0 {
        return PROGRESS_INTERVAL_DEFAULT;
    }
    return options.progress_interval;
}

/// Returns the declared output size from an explicit value or format size.
pub fn declared_size(expected_output_size: i64, format_size: i64) -> i64 {
    if expected_output_size >= 0 {
        return expected_output_size;
    }
    if format_size >= 0 {
        return format_size;
    }
    return -1;
}

/// How much output to reserve up front.
pub fn output_reservation(declared: i64, bound: i64, input_size: i64) -> usize {
    let mut size: i64 = declared;
    if declared < 0 {
        size = COMPRESS_RESERVE_DEFAULT as i64;
        if input_size >= 0 {
            size = COMPRESS_INITIAL_RESERVATION as i64;
            let threshold =
                (COMPRESS_INITIAL_RESERVATION / COMPRESS_INITIAL_RESERVATION_RATIO) as i64;
            if input_size <= threshold {
                size = input_size * COMPRESS_INITIAL_RESERVATION_RATIO as i64;
            }
        }
    }
    if size > COMPRESS_INITIAL_RESERVATION as i64 {
        size = COMPRESS_INITIAL_RESERVATION as i64;
    }
    if bound >= 0 && size > bound {
        size = bound;
    }
    if size < 0 {
        size = 0;
    }
    return size as usize;
}

/// Next capacity for a growing output buffer, at least `need` and at most `limit`.
pub fn output_grow_capacity(capacity: usize, need: usize, limit: usize) -> usize {
    let step: usize;
    if capacity < COMPRESS_GROWTH_STEP {
        if capacity > COMPRESS_GROWTH_MIN {
            step = capacity;
        } else {
            step = COMPRESS_GROWTH_MIN;
        }
    } else {
        let quarter = capacity / 4;
        if quarter > COMPRESS_GROWTH_STEP {
            step = quarter;
        } else {
            step = COMPRESS_GROWTH_STEP;
        }
    }
    let mut want = capacity + step;
    if want < need {
        want = need;
    }
    if want > limit {
        want = limit;
    }
    return want;
}

/// Calls the progress handler, if any, for work outside an archive.
pub fn report_progress(
    options: &Compress_Options,
    bytes_in: i64,
    bytes_out: i64,
    total_in: i64,
    total_out: i64,
) -> Result<(), Error> {
    let handler = match &options.progress {
        Some(handler) => handler,
        None => return Ok(()),
    };
    let progress = Progress {
        bytes_in,
        bytes_out,
        total_in,
        total_out,
        member: String::new(),
        member_index: -1,
        member_count: -1,
        archive_in: 0,
        archive_total_in: -1,
    };
    if handler.progress(&progress) {
        return Err(general_error(General_Error::Canceled));
    }
    return Ok(());
}

enum Context_Input {
    Memory,
    Stream(Box<dyn Input_Stream>),
}

/// A codec's input, read from a byte slice or an input stream.
/// Unread bytes are exposed through [`Context::window_slice`] and consumed by the `read_*` helpers.
pub struct Context {
    input: Context_Input,
    window: Vec<u8>,
    window_pos: usize,
    backing_len: usize,
    scratch: Vec<u8>,
    /// Number of bytes written by the last in-memory decode.
    pub bytes_written: i64,
}

impl Context {
    /// Creates a context that reads a byte slice in place.
    pub fn init_context_from_slice(data: &[u8]) -> Context {
        let mut window = Vec::with_capacity(data.len());
        window.extend_from_slice(data);
        return Context {
            input: Context_Input::Memory,
            window,
            window_pos: 0,
            backing_len: 0,
            scratch: Vec::new(),
            bytes_written: 0,
        };
    }

    /// Creates a context that reads from a stream in 64 KiB blocks.
    pub fn init_context_from_stream(stream: Box<dyn Input_Stream>) -> Context {
        return Context {
            input: Context_Input::Stream(stream),
            window: Vec::with_capacity(CONTEXT_WINDOW_SIZE),
            window_pos: 0,
            backing_len: CONTEXT_WINDOW_SIZE,
            scratch: vec![0u8; CONTEXT_WINDOW_SIZE],
            bytes_written: 0,
        };
    }

    /// Creates a context reading a stream into a caller-provided backing buffer.
    pub fn init_context_from_stream_with_buffer(
        stream: Box<dyn Input_Stream>,
        buffer: Vec<u8>,
    ) -> Context {
        let cap = buffer.len();
        return Context {
            input: Context_Input::Stream(stream),
            window: Vec::with_capacity(cap),
            window_pos: 0,
            backing_len: cap,
            scratch: vec![0u8; cap],
            bytes_written: 0,
        };
    }

    /// Creates a context that reads a byte slice in place (alias of `init_context_from_slice`).
    pub fn init_context(data: &[u8]) -> Context {
        return Context::init_context_from_slice(data);
    }

    /// Returns whether the context was initialized from an in-memory slice.
    pub fn is_memory_context(&self) -> bool {
        match &self.input {
            Context_Input::Memory => return true,
            Context_Input::Stream(_) => return false,
        }
    }

    /// Returns the unread bytes currently in the window.
    pub fn window_slice(&self) -> &[u8] {
        return &self.window[self.window_pos..];
    }

    /// Returns the number of unread bytes in the window.
    pub fn window_len(&self) -> usize {
        return self.window.len() - self.window_pos;
    }

    /// Consumes `n` bytes from the front of the window.
    pub fn consume_window(&mut self, n: usize) {
        self.window_pos += n;
        if self.window_pos == self.window.len() {
            self.window.clear();
            self.window_pos = 0;
        }
        return;
    }

    /// Removes all buffered unread bytes from the window.
    pub fn clear_window(&mut self) {
        self.window.clear();
        self.window_pos = 0;
        return;
    }

    /// Makes at least `need` bytes available in the window, reading more from a stream.
    pub fn refill_window(&mut self, need: usize) -> Result<(), Io_Error> {
        if self.window_len() >= need {
            return Ok(());
        }
        let is_memory = self.is_memory_context();
        if is_memory || need > self.backing_len.saturating_sub(CONTEXT_HISTORY) {
            if !is_memory && self.backing_len == 0 {
                return Err(Io_Error::Buffer_Full);
            }
            if self.window_len() == 0 {
                return Err(Io_Error::EOF);
            }
            return Err(Io_Error::Short_Buffer);
        }
        if self.window_pos > 0 {
            self.window.copy_within(self.window_pos.., 0);
            let remaining = self.window.len() - self.window_pos;
            self.window.truncate(remaining);
            self.window_pos = 0;
        }
        let mut stalls: i32 = 0;
        while self.window_len() < need {
            let have = self.window.len();
            if have >= self.backing_len {
                break;
            }
            let want = self.backing_len - have;
            let result = read_stream(&mut self.input, &mut self.scratch[..want]);
            let n = match result {
                Ok(n) => n,
                Err(err) => {
                    if err == Io_Error::EOF {
                        if self.window_len() == 0 {
                            return Err(Io_Error::EOF);
                        }
                        return Err(Io_Error::Short_Buffer);
                    }
                    return Err(err);
                }
            };
            if n > want {
                return Err(Io_Error::Unknown);
            }
            self.window.extend_from_slice(&self.scratch[..n]);
            if n == 0 {
                stalls += 1;
                if stalls > 100 {
                    return Err(Io_Error::No_Progress);
                }
            } else {
                stalls = 0;
            }
        }
        if self.window_len() < need {
            if self.window_len() == 0 {
                return Err(Io_Error::EOF);
            }
            return Err(Io_Error::Short_Buffer);
        }
        return Ok(());
    }

    /// Reads exactly `buf.len()` bytes into `buf`.
    pub fn read_slice(&mut self, buf: &mut [u8]) -> Result<(), Io_Error> {
        if self.window_len() >= buf.len() {
            let start = self.window_pos;
            let end = start + buf.len();
            buf.copy_from_slice(&self.window[start..end]);
            self.consume_window(buf.len());
            return Ok(());
        }
        if self.is_memory_context() {
            return Err(Io_Error::Short_Buffer);
        }
        let have = self.window_len();
        if have > 0 {
            let start = self.window_pos;
            let end = start + have;
            buf[..have].copy_from_slice(&self.window[start..end]);
            self.consume_window(have);
        }
        let rest_len = buf.len() - have;
        if rest_len <= self.backing_len.saturating_sub(CONTEXT_HISTORY) {
            let refill = self.refill_window(rest_len);
            match refill {
                Ok(()) => {}
                Err(err) => {
                    if err == Io_Error::EOF {
                        return Err(Io_Error::Short_Buffer);
                    }
                    return Err(err);
                }
            }
            let start = self.window_pos;
            let end = start + rest_len;
            buf[have..].copy_from_slice(&self.window[start..end]);
            self.consume_window(rest_len);
            return Ok(());
        }
        let mut got: usize = 0;
        let mut stalls: i32 = 0;
        while got < rest_len {
            let result = read_stream(&mut self.input, &mut buf[have + got..have + rest_len]);
            let n = match result {
                Ok(n) => n,
                Err(err) => {
                    if err == Io_Error::EOF || err == Io_Error::Unexpected_EOF {
                        return Err(Io_Error::Short_Buffer);
                    }
                    return Err(err);
                }
            };
            if n == 0 {
                stalls += 1;
                if stalls > 100 {
                    return Err(Io_Error::No_Progress);
                }
                continue;
            }
            stalls = 0;
            got += n;
        }
        self.clear_window();
        return Ok(());
    }

    /// Reads one byte from the input.
    pub fn read_u8(&mut self) -> Result<u8, Io_Error> {
        if self.window_len() < 1 {
            let result = self.refill_window(1);
            match result {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
        let value = self.window[self.window_pos];
        self.consume_window(1);
        return Ok(value);
    }

    /// Reads `n` bytes into a new vector.
    pub fn read_exact_vec(&mut self, n: usize) -> Result<Vec<u8>, Io_Error> {
        let mut out = Vec::with_capacity(n);
        out.resize(n, 0);
        let result = self.read_slice(&mut out[..]);
        match result {
            Ok(()) => return Ok(out),
            Err(err) => return Err(err),
        }
    }

    /// Reads a fixed-size array.
    pub fn read_array<const N: usize>(&mut self) -> Result<[u8; N], Io_Error> {
        let mut out = [0u8; N];
        let result = self.read_slice(&mut out[..]);
        match result {
            Ok(()) => return Ok(out),
            Err(err) => return Err(err),
        }
    }

    /// Returns the remaining input size, or an error if unsupported.
    pub fn size(&mut self) -> Result<i64, Io_Error> {
        if self.is_memory_context() {
            return Ok(self.window_len() as i64);
        }
        let total: i64;
        let position: i64;
        match &mut self.input {
            Context_Input::Memory => return Ok(self.window_len() as i64),
            Context_Input::Stream(stream) => {
                total = match stream.size() {
                    Ok(n) => n,
                    Err(err) => return Err(err),
                };
                position = match stream.seek(0, Seek_From::Current) {
                    Ok(n) => n,
                    Err(err) => return Err(err),
                };
            }
        }
        if total <= 0 {
            return Err(Io_Error::Unsupported);
        }
        if position > total {
            return Err(Io_Error::Invalid_Offset);
        }
        return Ok(total - position + self.window_len() as i64);
    }

    /// Returns the remaining input size, or -1 when unknown or too large.
    pub fn input_size(&mut self) -> i64 {
        let result = self.size();
        match result {
            Ok(n) => return n,
            Err(_) => return -1,
        }
    }

    /// Reads the rest of the input into a new vector.
    pub fn read_remaining(&mut self) -> Result<Vec<u8>, Io_Error> {
        let mut out = Vec::new();
        out.extend_from_slice(self.window_slice());
        self.clear_window();
        if self.is_memory_context() {
            return Ok(out);
        }
        let mut stalls: i32 = 0;
        loop {
            let start = out.len();
            out.resize(start + CONTEXT_WINDOW_SIZE, 0);
            let result = read_stream(
                &mut self.input,
                &mut out[start..start + CONTEXT_WINDOW_SIZE],
            );
            let n = match result {
                Ok(n) => n,
                Err(err) => {
                    out.truncate(start);
                    if err == Io_Error::EOF {
                        return Ok(out);
                    }
                    return Err(err);
                }
            };
            out.truncate(start + n);
            if n == 0 {
                stalls += 1;
                if stalls > 100 {
                    return Err(Io_Error::No_Progress);
                }
            } else {
                stalls = 0;
            }
        }
    }

    /// Reads directly from the underlying stream, bypassing the window.
    pub(crate) fn read_raw_input(&mut self, dst: &mut [u8]) -> Result<usize, Io_Error> {
        return read_stream(&mut self.input, dst);
    }

    /// Rewinds up to `n` bytes already consumed from the window.
    pub fn rewind(&mut self, n: usize) -> bool {
        if n > self.window_pos {
            return false;
        }
        self.window_pos -= n;
        return true;
    }
}

fn read_stream(input: &mut Context_Input, dst: &mut [u8]) -> Result<usize, Io_Error> {
    match input {
        Context_Input::Memory => return Err(Io_Error::EOF),
        Context_Input::Stream(stream) => return stream.read(dst),
    }
}
