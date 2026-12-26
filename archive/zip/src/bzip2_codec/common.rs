//! Standalone crates may not depend on one another, so this module carries the subset LZ4 needs.

/// The largest buffer an in-memory decompressor grows on 64-bit targets.
#[cfg(target_pointer_width = "32")]
pub const COMPRESS_OUTPUT_ALLOCATE_MAX: isize = 1 << 29;
/// The largest buffer an in-memory decompressor grows on targets wider than 32 bits (4 GiB, matching GZIP/PKZIP's payload limit).
#[cfg(not(target_pointer_width = "32"))]
pub const COMPRESS_OUTPUT_ALLOCATE_MAX: isize = 1 << 32;

/// Output reserved up front when neither output nor input size is known.
pub const COMPRESS_RESERVE_DEFAULT: isize = 64 * 1024;
/// The most output reserved up front.
pub const COMPRESS_INITIAL_RESERVATION: isize = 16 * 1024 * 1024;
/// With only the input size known, output reservation is this many times it.
pub const COMPRESS_INITIAL_RESERVATION_RATIO: isize = 4;
/// The least an output buffer grows by.
pub const COMPRESS_GROWTH_MIN: isize = 4 * 1024;
/// An output buffer doubles below this size, then grows by at least this much.
pub const COMPRESS_GROWTH_STEP: isize = 16 * 1024 * 1024;
/// The default cap on a decoder's working memory.
pub const COMPRESS_MEMORY_MAX: isize = COMPRESS_OUTPUT_ALLOCATE_MAX;
/// The default bytes between in-memory progress calls.
pub const PROGRESS_INTERVAL_DEFAULT: isize = 1 << 20;
/// The most output a bzip2 block can produce per input byte.
pub const BZIP2_EXPANSION_MAX: isize = 2_331_000;

///
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum General_Error {
    /// A requested file was not found.
    File_Not_Found,
    /// A file could not be opened.
    Cannot_Open_File,
    /// A file was shorter than its format requires.
    File_Too_Short,
    /// The input ended early.
    Stream_Too_Short,
    /// The output would exceed `max_output_size` or the caller's slice.
    Output_Too_Short,
    /// The output's size differs from the one expected or declared.
    Size_Mismatch,
    /// An unknown method in a header, or an invalid shoco model.
    Unknown_Compression_Method,
    /// A checksum did not match.
    Checksum_Failed,
    /// An argument or option is out of range, or they conflict.
    Incompatible_Options,
    /// The requested operation is not implemented.
    Unimplemented,
    /// The progress callback returned `true`.
    Canceled,
    /// An allocation failed.
    Allocation_Failed,
    /// The working memory would exceed `max_memory`, or `buffer` is too small.
    Memory_Limit_Exceeded,
}

///
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BZip2_Error {
    /// The stream header is not `BZh[1-9]`.
    Invalid_Magic,
    /// A block did not start with the block magic.
    Invalid_Block_Magic,
    ///
    Invalid_Original_Pointer,
    /// The block contains no symbol bytes.
    No_Symbols_In_Use,
    /// The group count is outside 2..=6.
    Invalid_Group_Count,
    /// The selector count is below one.
    Invalid_Selector_Count,
    /// A selector index is past the group count.
    Invalid_Selector,
    /// A Huffman code length is outside 1..=20.
    Invalid_Code_Length,
    /// A Huffman table is over- or under-subscribed, or a symbol code is invalid.
    Invalid_Huffman_Code,
    /// The selectors ran out while decoding a block.
    Selectors_Exhausted,
    /// A run-length code represents too many repeated bytes.
    Run_Too_Long,
    /// The decoded block or its run exceeds the block maximum.
    Block_Too_Large,
    /// A block's CRC did not match.
    Block_Checksum_Failed,
    /// The stream's combined CRC did not match.
    Stream_Checksum_Failed,
    /// The input is too large to compress.
    Input_Too_Large,
}

///
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IO_Error {
    /// End of input.
    EOF,
    /// End of input in the middle of a requested read.
    Unexpected_EOF,
    /// Fewer bytes were available than requested.
    Short_Buffer,
    /// A stream's read buffer is missing or too small.
    Buffer_Full,
    /// The stream made no progress for too many reads.
    No_Progress,
    /// The stream does not support the requested operation.
    Unsupported,
    /// The stream or writer is closed.
    Closed,
    /// A write could not accept all bytes.
    Short_Write,
    /// Permission was denied.
    Permission_Denied,
    /// Any other I/O error.
    Unknown,
    /// A seek offset was invalid.
    Invalid_Offset,
    /// A seek `whence` was invalid.
    Invalid_Whence,
}

/// Any error a bzip2 routine returns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// A general compression error.
    General(General_Error),
    /// A bzip2 format or block error.
    BZip2(BZip2_Error),
    /// An input or output stream error.
    IO(IO_Error),
}

/// Which base a relative seek uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seek_From {
    /// From the start of the stream.
    Start,
    /// From the current position.
    Current,
    /// From the end of the stream.
    End,
}

/// What a progress callback is told. `-1` means unknown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Progress {
    /// Read and written so far.
    pub bytes_in: i64,
    /// Written so far.
    pub bytes_out: i64,
    /// Totals expected, or -1 when unknown.
    pub total_in: i64,
    /// Total output expected, or -1 when unknown.
    pub total_out: i64,
    /// The member's path (empty outside an archive).
    pub member: &'static str,
    /// The member index, or -1 outside an archive.
    pub member_index: isize,
    /// The member count, or -1 outside an archive.
    pub member_count: isize,
    /// Archive bytes read so far.
    pub archive_in: i64,
    /// Archive total input size, or -1.
    pub archive_total_in: i64,
}

/// Progress receiver boundary.
pub trait Progress_Proc {
    /// Receives progress; returns `true` to cancel the call.
    fn progress(&mut self, progress: &Progress) -> bool;
}

/// Per-call limits and progress reporting; zero fields select defaults.
pub struct Options<'a> {
    /// In-memory results treat 0 as `COMPRESS_OUTPUT_ALLOCATE_MAX`; readers treat 0 as no limit.
    pub max_output_size: isize,
    /// Working memory cap; 0 means `COMPRESS_MEMORY_MAX`.
    pub max_memory: isize,
    /// Output per streaming step, or writer buffer target; 0 uses defaults.
    pub chunk_size: isize,
    ///
    pub buffer: Option<&'a mut [u8]>,
    /// Called as work progresses; returning `true` cancels with `Canceled`.
    pub progress: Option<&'a mut dyn Progress_Proc>,
    /// Bytes between in-memory progress calls; 0 means the default.
    pub progress_interval: isize,
}

impl<'a> Default for Options<'a> {
    fn default() -> Options<'a> {
        return Options {
            max_output_size: 0,
            max_memory: 0,
            chunk_size: 0,
            buffer: None,
            progress: None,
            progress_interval: 0,
        };
    }
}

/// A readable input stream boundary.
pub trait Read_Stream {
    /// Reads up to `p.len()` bytes; `Ok(0)` means a temporary stall unless the implementation returns `Err(IO_Error::EOF)`.
    fn read(&mut self, p: &mut [u8]) -> Result<usize, IO_Error>;
    /// Seeks the stream; unsupported streams return `Err(Unsupported)`.
    fn seek(&mut self, offset: i64, whence: Seek_From) -> Result<i64, IO_Error> {
        let _ = offset;
        let _ = whence;
        return Err(IO_Error::Unsupported);
    }
    /// Returns the total stream length; unsupported streams return `Err(Unsupported)`.
    fn size(&mut self) -> Result<i64, IO_Error> {
        return Err(IO_Error::Unsupported);
    }
}

/// A writable output stream boundary.
pub trait Write_Stream {
    /// Writes all of `data`, or reports an error/short write.
    fn write(&mut self, data: &[u8]) -> Result<usize, IO_Error>;
}

/// The size of the read buffer a stream `Context` allocates.
pub const CONTEXT_WINDOW_SIZE: usize = 64 * 1024;
/// How many bytes already read a stream `Context` keeps for `rewind`.
pub const CONTEXT_HISTORY: usize = 16;

/// A codec's input, read from a byte slice or a borrowed stream.
pub struct Context<'a> {
    input: Option<Input<'a>>,
    /// Bytes written by the most recent decode through this context.
    pub bytes_written: i64,
}

enum Input<'a> {
    Slice(Slice_State<'a>),
    Stream(Stream_State<'a>),
}

struct Slice_State<'a> {
    data: &'a [u8],
    pos: usize,
}

struct Stream_State<'a> {
    stream: Box<dyn Read_Stream + 'a>,
    backing: Vec<u8>,
    buffer_len: usize,
    window_start: usize,
}

struct Borrowed_Read_Stream<'a> {
    inner: &'a mut dyn Read_Stream,
}

impl<'a> Read_Stream for Borrowed_Read_Stream<'a> {
    fn read(&mut self, p: &mut [u8]) -> Result<usize, IO_Error> {
        return self.inner.read(p);
    }
    fn seek(&mut self, offset: i64, whence: Seek_From) -> Result<i64, IO_Error> {
        return self.inner.seek(offset, whence);
    }
    fn size(&mut self) -> Result<i64, IO_Error> {
        return self.inner.size();
    }
}

/// Sets up a `Context` that reads a byte slice in place.
pub fn init_context_from_slice(data: &[u8]) -> Context<'_> {
    return Context {
        input: Some(Input::Slice(Slice_State { data, pos: 0 })),
        bytes_written: 0,
    };
}

/// Sets up a `Context` that reads a stream in blocks.
pub fn init_context_from_stream(stream: &mut dyn Read_Stream) -> Context<'_> {
    return Context {
        input: Some(Input::Stream(Stream_State {
            stream: Box::new(Borrowed_Read_Stream { inner: stream }),
            backing: vec![0u8; CONTEXT_WINDOW_SIZE],
            buffer_len: 0,
            window_start: 0,
        })),
        bytes_written: 0,
    };
}

/// Sets up a `Context` that owns its input stream in blocks.
pub fn init_context_from_owned_stream(stream: Box<dyn Read_Stream>) -> Context<'static> {
    return Context {
        input: Some(Input::Stream(Stream_State {
            stream,
            backing: vec![0u8; CONTEXT_WINDOW_SIZE],
            buffer_len: 0,
            window_start: 0,
        })),
        bytes_written: 0,
    };
}

/// Frees a `Context`'s read buffer; the input stream is left open.
pub fn destroy_context(z: &mut Context<'_>) {
    z.input = None;
    return;
}

/// Tests whether the `Context` was initialized with the full input in memory.
pub fn is_memory_context(z: &Context<'_>) -> bool {
    return match &z.input {
        Some(input) => match input {
            Input::Slice(_) => true,
            Input::Stream(_) => false,
        },
        None => false,
    };
}

/// Returns a view of the currently unread window.
pub fn window<'a>(z: &'a Context<'_>) -> &'a [u8] {
    match &z.input {
        Some(input) => match input {
            Input::Slice(state) => {
                return &state.data[state.pos..];
            }
            Input::Stream(state) => {
                return &state.backing[state.window_start..state.buffer_len];
            }
        },
        None => {
            return &[];
        }
    }
}

/// Consumes `n` bytes from the unread window.
pub(crate) fn consume(z: &mut Context<'_>, n: usize) {
    match &mut z.input {
        Some(input) => match input {
            Input::Slice(state) => {
                state.pos += n;
            }
            Input::Stream(state) => {
                state.window_start += n;
            }
        },
        None => {}
    }
    return;
}

fn stream_backing_len(z: &Context<'_>) -> usize {
    match &z.input {
        Some(input) => match input {
            Input::Slice(_) => {
                return 0;
            }
            Input::Stream(state) => {
                return state.backing.len();
            }
        },
        None => {
            return 0;
        }
    }
}

/// Makes at least `need` bytes available in the window, reading from a stream.
pub(crate) fn refill_window(z: &mut Context<'_>, need: usize) -> Result<(), IO_Error> {
    if window(z).len() >= need {
        return Ok(());
    }

    let state = match &mut z.input {
        Some(input) => match input {
            Input::Slice(state) => {
                let len = state.data.len() - state.pos;
                if len == 0 {
                    return Err(IO_Error::EOF);
                }
                return Err(IO_Error::Short_Buffer);
            }
            Input::Stream(state) => state,
        },
        None => {
            return Err(IO_Error::EOF);
        }
    };

    let backing_len = state.backing.len();
    if backing_len == 0 {
        return Err(IO_Error::Buffer_Full);
    }
    if need > backing_len - CONTEXT_HISTORY {
        let window_empty = state.buffer_len == state.window_start;
        if window_empty {
            return Err(IO_Error::EOF);
        }
        return Err(IO_Error::Short_Buffer);
    }

    // Keep up to CONTEXT_HISTORY bytes immediately before the unread window, then place all of it at the front of the backing buffer.
    let keep = state.window_start.min(CONTEXT_HISTORY);
    let source_start = state.window_start - keep;
    let source_len = state.buffer_len - source_start;
    state.backing.copy_within(source_start..state.buffer_len, 0);
    let mut filled = source_len;

    let backing = &mut state.backing;
    let stream = &mut state.stream;
    let mut stalled: usize = 0;
    let mut result: Result<(), IO_Error> = Ok(());
    while filled - keep < need {
        match stream.read(&mut backing[filled..]) {
            Ok(n) => {
                filled += n;
                if n == 0 {
                    stalled += 1;
                    if stalled > 100 {
                        result = Err(IO_Error::No_Progress);
                        break;
                    }
                } else {
                    stalled = 0;
                }
            }
            Err(err) => {
                if err == IO_Error::EOF {
                    if filled == keep {
                        result = Err(IO_Error::EOF);
                    } else {
                        result = Err(IO_Error::Short_Buffer);
                    }
                } else {
                    result = Err(err);
                }
                break;
            }
        }
    }
    state.buffer_len = filled;
    state.window_start = keep;
    return result;
}

/// Fills a slice from the input, reading past the context's window if needed.
pub fn read_slice(z: &mut Context<'_>, buf: &mut [u8]) -> Result<(), IO_Error> {
    if buf.len() == 0 {
        return Ok(());
    }
    if window(z).len() >= buf.len() {
        let n = buf.len();
        buf.copy_from_slice(&window(z)[..n]);
        consume(z, n);
        return Ok(());
    }
    if is_memory_context(z) {
        return Err(IO_Error::Short_Buffer);
    }

    let n = window(z).len();
    buf[..n].copy_from_slice(&window(z)[..n]);
    consume(z, n);
    let rest_len = buf.len() - n;

    let backing_len = stream_backing_len(z);
    if rest_len <= backing_len - CONTEXT_HISTORY {
        match refill_window(z, rest_len) {
            Ok(()) => {}
            Err(err) => {
                if err == IO_Error::EOF {
                    return Err(IO_Error::Short_Buffer);
                }
                return Err(err);
            }
        }
        let rest = &mut buf[n..];
        rest.copy_from_slice(&window(z)[..rest_len]);
        consume(z, rest_len);
        return Ok(());
    }

    // A read larger than the stream window bypasses the backing buffer.
    let state = match &mut z.input {
        Some(input) => match input {
            Input::Slice(_) => {
                return Err(IO_Error::Short_Buffer);
            }
            Input::Stream(state) => state,
        },
        None => {
            return Err(IO_Error::EOF);
        }
    };
    let rest = &mut buf[n..];
    let mut filled: usize = 0;
    let mut stalled: usize = 0;
    while filled < rest.len() {
        match state.stream.read(&mut rest[filled..]) {
            Ok(count) => {
                filled += count;
                if count == 0 {
                    stalled += 1;
                    if stalled > 100 {
                        return Err(IO_Error::No_Progress);
                    }
                } else {
                    stalled = 0;
                }
            }
            Err(err) => {
                if err == IO_Error::EOF || err == IO_Error::Unexpected_EOF {
                    return Err(IO_Error::Short_Buffer);
                }
                return Err(err);
            }
        }
    }
    let keep_start = if rest.len() > CONTEXT_HISTORY {
        rest.len() - CONTEXT_HISTORY
    } else {
        0
    };
    let kept = rest.len() - keep_start;
    state.backing[..kept].copy_from_slice(&rest[keep_start..]);
    state.buffer_len = kept;
    state.window_start = kept;
    return Ok(());
}

/// Reads one byte; errors as `refill_window`.
#[allow(dead_code)]
pub(crate) fn read_u8(z: &mut Context<'_>) -> Result<u8, IO_Error> {
    if window(z).len() < 1 {
        match refill_window(z, 1) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    let value = window(z)[0];
    consume(z, 1);
    return Ok(value);
}

/// Reads exactly `out.len()` bytes from the contiguous window.
#[allow(dead_code)]
pub(crate) fn read_exact_window(z: &mut Context<'_>, out: &mut [u8]) -> Result<(), IO_Error> {
    if window(z).len() < out.len() {
        match refill_window(z, out.len()) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    out.copy_from_slice(&window(z)[..out.len()]);
    consume(z, out.len());
    return Ok(());
}

/// Reads a little-endian 32-bit value from the input.
#[allow(dead_code)]
pub(crate) fn read_u32_le(z: &mut Context<'_>) -> Result<u32, IO_Error> {
    let mut bytes: [u8; 4] = [0; 4];
    match read_exact_window(z, &mut bytes) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    return Ok(u32::from_le_bytes(bytes));
}

/// Peeks a little-endian 32-bit value at the cursor without consuming it.
#[allow(dead_code)]
pub(crate) fn peek_u32_le(z: &mut Context<'_>) -> Result<u32, IO_Error> {
    if window(z).len() < 4 {
        match refill_window(z, 4) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    let w = window(z);
    return Ok(u32::from_le_bytes([w[0], w[1], w[2], w[3]]));
}

/// Peeks one byte at the cursor without consuming it.
#[allow(dead_code)]
pub(crate) fn peek_u8(z: &mut Context<'_>) -> Result<u8, IO_Error> {
    if window(z).len() < 1 {
        match refill_window(z, 1) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    return Ok(window(z)[0]);
}

/// Reads bytes at an offset ahead of the cursor, without consuming anything.
#[allow(dead_code)]
pub(crate) fn peek_data_at_offset(
    z: &mut Context<'_>,
    offset: i64,
    out: &mut [u8],
) -> Result<(), IO_Error> {
    if offset < 0 {
        return Err(IO_Error::Short_Buffer);
    }
    let offset_usize = offset as usize;
    let needed = offset_usize + out.len();
    if window(z).len() < needed {
        if !is_memory_context(z) {
            let backing_len = stream_backing_len(z);
            if needed > backing_len - CONTEXT_HISTORY {
                // Far peeks on a stream require seek; delegate.
                return peek_input_at(z, out, offset);
            }
        }
        match refill_window(z, needed) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    out.copy_from_slice(&window(z)[offset_usize..offset_usize + out.len()]);
    return Ok(());
}

/// Reads a stream's bytes at an offset from the cursor, then seeks back.
#[allow(dead_code)]
pub(crate) fn peek_input_at(
    z: &mut Context<'_>,
    buf: &mut [u8],
    offset: i64,
) -> Result<(), IO_Error> {
    let state = match &mut z.input {
        Some(input) => match input {
            Input::Slice(_) => {
                return Err(IO_Error::Unsupported);
            }
            Input::Stream(state) => state,
        },
        None => {
            return Err(IO_Error::EOF);
        }
    };
    let position = match state.stream.seek(0, Seek_From::Current) {
        Ok(p) => p,
        Err(err) => return Err(err),
    };
    let window_len = (state.buffer_len - state.window_start) as i64;
    let target = position - window_len + offset;
    match state.stream.seek(target, Seek_From::Start) {
        Ok(_) => {}
        Err(err) => return Err(err),
    }
    let mut filled: usize = 0;
    let mut read_error: Option<IO_Error> = None;
    while filled < buf.len() {
        match state.stream.read(&mut buf[filled..]) {
            Ok(0) => {
                read_error = Some(IO_Error::Short_Buffer);
                break;
            }
            Ok(n) => {
                filled += n;
            }
            Err(err) => {
                read_error = Some(err);
                break;
            }
        }
    }
    match state.stream.seek(position, Seek_From::Start) {
        Ok(_) => {}
        Err(err) => {
            if read_error.is_none() {
                return Err(err);
            }
        }
    }
    match read_error {
        Some(err) => {
            return Err(err);
        }
        None => {}
    }
    return Ok(());
}

/// Steps back over bytes already read, up to the kept history.
#[allow(dead_code)]
pub(crate) fn rewind(z: &mut Context<'_>, n: isize) -> bool {
    if n < 0 {
        return false;
    }
    match &mut z.input {
        Some(input) => match input {
            Input::Slice(state) => {
                if n as usize > state.pos {
                    return false;
                }
                state.pos -= n as usize;
                return true;
            }
            Input::Stream(state) => {
                if n as usize > state.window_start {
                    return false;
                }
                state.window_start -= n as usize;
                return true;
            }
        },
        None => {
            return false;
        }
    }
}

/// Skips over input, seeking the stream when it can.
#[allow(dead_code)]
pub(crate) fn skip(z: &mut Context<'_>, offset: i64) -> Result<(), IO_Error> {
    if offset < 0 {
        return Err(IO_Error::Short_Buffer);
    }
    if window(z).len() as i64 >= offset {
        consume(z, offset as usize);
        return Ok(());
    }
    if is_memory_context(z) {
        return Err(IO_Error::Short_Buffer);
    }

    let window_len = window(z).len() as i64;
    let mut remaining = offset - window_len;
    consume(z, window_len as usize);

    let mut seeked = false;
    let mut seek_past_end = false;
    match &mut z.input {
        Some(input) => match input {
            Input::Slice(_) => {
                return Err(IO_Error::Short_Buffer);
            }
            Input::Stream(state) => match state.stream.seek(remaining, Seek_From::Current) {
                Ok(position) => {
                    state.buffer_len = 0;
                    state.window_start = 0;
                    match state.stream.size() {
                        Ok(size) => {
                            if position > size {
                                seek_past_end = true;
                            }
                        }
                        Err(_) => {}
                    }
                    seeked = true;
                }
                Err(_) => {}
            },
        },
        None => {
            return Err(IO_Error::EOF);
        }
    }
    if seek_past_end {
        return Err(IO_Error::Short_Buffer);
    }
    if seeked {
        return Ok(());
    }

    while remaining > 0 {
        let backing_len = stream_backing_len(z);
        let max_need = backing_len - CONTEXT_HISTORY;
        let need = if remaining > max_need as i64 {
            max_need
        } else {
            remaining as usize
        };
        let need = if need < 1 { 1 } else { need };
        match refill_window(z, need) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        let available = window(z).len() as i64;
        let take = if available < remaining {
            available
        } else {
            remaining
        };
        consume(z, take as usize);
        remaining -= take;
    }
    return Ok(());
}

/// Reads the rest of the input into a newly allocated byte vector.
pub fn read_remaining(z: &mut Context<'_>) -> Result<Vec<u8>, IO_Error> {
    let mut data: Vec<u8> = Vec::new();
    let window_len = window(z).len();
    data.extend_from_slice(&window(z)[..window_len]);
    consume(z, window_len);
    if is_memory_context(z) {
        return Ok(data);
    }

    let state = match &mut z.input {
        Some(input) => match input {
            Input::Slice(_) => {
                return Ok(data);
            }
            Input::Stream(state) => state,
        },
        None => {
            return Ok(data);
        }
    };
    let mut chunk: [u8; CONTEXT_WINDOW_SIZE] = [0; CONTEXT_WINDOW_SIZE];
    let mut stalled: usize = 0;
    loop {
        if data.len() + CONTEXT_WINDOW_SIZE > COMPRESS_OUTPUT_ALLOCATE_MAX as usize {
            return Err(IO_Error::Buffer_Full);
        }
        match state.stream.read(&mut chunk) {
            Ok(0) => {
                stalled += 1;
                if stalled > 100 {
                    return Err(IO_Error::No_Progress);
                }
            }
            Ok(n) => {
                stalled = 0;
                data.extend_from_slice(&chunk[..n]);
            }
            Err(err) => {
                if err == IO_Error::EOF {
                    return Ok(data);
                }
                return Err(err);
            }
        }
    }
}

/// Returns how much input is left, buffered bytes included.
pub fn size(z: &mut Context<'_>) -> Result<i64, IO_Error> {
    if is_memory_context(z) {
        return Ok(window(z).len() as i64);
    }
    let state = match &mut z.input {
        Some(input) => match input {
            Input::Slice(_) => {
                return Ok(0);
            }
            Input::Stream(state) => state,
        },
        None => {
            return Ok(0);
        }
    };
    let total = match state.stream.size() {
        Ok(total) => total,
        Err(err) => return Err(err),
    };
    let position = match state.stream.seek(0, Seek_From::Current) {
        Ok(position) => position,
        Err(err) => return Err(err),
    };
    if total <= 0 {
        return Err(IO_Error::Unsupported);
    }
    if position > total {
        return Err(IO_Error::Invalid_Offset);
    }
    let buffered = (state.buffer_len - state.window_start) as i64;
    return Ok(total - position + buffered);
}

/// Returns the input size, or -1 if unknown or not representable in `isize`.
pub(crate) fn input_size(z: &mut Context<'_>) -> isize {
    match size(z) {
        Ok(n) => {
            if n > isize::MAX as i64 {
                return -1;
            }
            return n as isize;
        }
        Err(_) => {
            return -1;
        }
    }
}

/// Returns the output size to expect.
pub(crate) fn declared_size(expected_output_size: isize, format_size: i64) -> isize {
    if expected_output_size >= 0 {
        return expected_output_size;
    }
    if format_size >= 0 && format_size <= isize::MAX as i64 {
        return format_size as isize;
    }
    return -1;
}

/// Returns how much output to reserve up front.
pub(crate) fn output_reservation(declared: isize, bound: isize, input_size: isize) -> isize {
    let mut size = declared;
    if declared < 0 {
        size = COMPRESS_RESERVE_DEFAULT;
        if input_size >= 0 {
            size = COMPRESS_INITIAL_RESERVATION;
            if input_size <= COMPRESS_INITIAL_RESERVATION / COMPRESS_INITIAL_RESERVATION_RATIO {
                size = input_size * COMPRESS_INITIAL_RESERVATION_RATIO;
            }
        }
    }
    if size > COMPRESS_INITIAL_RESERVATION {
        size = COMPRESS_INITIAL_RESERVATION;
    }
    if bound >= 0 && size > bound {
        size = bound;
    }
    return size;
}

/// Returns an output buffer's next capacity, at least `need` and at most `limit`.
pub(crate) fn output_grow_capacity(capacity: isize, need: isize, limit: isize) -> isize {
    let step: isize;
    if capacity < COMPRESS_GROWTH_STEP {
        step = if capacity > COMPRESS_GROWTH_MIN {
            capacity
        } else {
            COMPRESS_GROWTH_MIN
        };
    } else {
        let quarter = capacity / 4;
        step = if quarter > COMPRESS_GROWTH_STEP {
            quarter
        } else {
            COMPRESS_GROWTH_STEP
        };
    }
    let mut out = capacity + step;
    if out < need {
        out = need;
    }
    if out > limit {
        out = limit;
    }
    return out;
}

/// Returns `options.max_output_size`, or the default cap when zero.
pub(crate) fn output_limit(options: &Options<'_>) -> isize {
    if options.max_output_size == 0 {
        return COMPRESS_OUTPUT_ALLOCATE_MAX;
    }
    return options.max_output_size;
}

/// Returns `options.max_memory`, or the default cap when zero.
#[allow(dead_code)]
pub(crate) fn memory_limit(options: &Options<'_>) -> isize {
    if options.max_memory == 0 {
        return COMPRESS_MEMORY_MAX;
    }
    return options.max_memory;
}

/// Returns `options.progress_interval`, or the default when zero.
pub(crate) fn progress_interval(options: &Options<'_>) -> isize {
    if options.progress_interval == 0 {
        return PROGRESS_INTERVAL_DEFAULT;
    }
    return options.progress_interval;
}

/// Calls the options' progress handler, if set.
pub(crate) fn report_progress(
    progress: &mut Option<&mut dyn Progress_Proc>,
    bytes_in: i64,
    bytes_out: i64,
    total_in: i64,
    total_out: i64,
) -> Result<(), Error> {
    match progress {
        Some(handler) => {
            let p = Progress {
                bytes_in,
                bytes_out,
                total_in,
                total_out,
                member: "",
                member_index: -1,
                member_count: -1,
                archive_in: 0,
                archive_total_in: -1,
            };
            if handler.progress(&p) {
                return Err(Error::General(General_Error::Canceled));
            }
            return Ok(());
        }
        None => {
            return Ok(());
        }
    }
}

/// Writes all of `data` to a writer boundary.
pub(crate) fn write_full(w: &mut dyn Write_Stream, data: &[u8]) -> Result<(), Error> {
    if data.len() == 0 {
        return Ok(());
    }
    match w.write(data) {
        Ok(n) => {
            if n != data.len() {
                return Err(Error::IO(IO_Error::Short_Write));
            }
            return Ok(());
        }
        Err(err) => {
            return Err(Error::IO(err));
        }
    }
}
