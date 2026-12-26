//! The standalone crate inlines the subset the deflate family needs: limits and options, progress reporting, the shared error enums, and the `Context` byte-slice/stream reader. Allocators are replaced by Rust ownership.

use std::vec::Vec;

/// The default cap on in-memory output allocation (4 GiB on 64-bit, 512 MiB on 32-bit).
#[cfg(target_pointer_width = "64")]
pub const COMPRESS_OUTPUT_ALLOCATE_MAX: isize = 1isize << 32;
/// The default cap on in-memory output allocation on 32-bit targets.
#[cfg(not(target_pointer_width = "64"))]
pub const COMPRESS_OUTPUT_ALLOCATE_MAX: isize = 1isize << 29;

/// The output reserved up front when neither output nor input size is known.
pub const COMPRESS_RESERVE_DEFAULT: isize = 64 * 1024;
/// The most output reserved up front.
pub const COMPRESS_INITIAL_RESERVATION: isize = 16 * 1024 * 1024;
/// With only the input size known, the output reserved up front is this many times that size, 1 to 4.
pub const COMPRESS_INITIAL_RESERVATION_RATIO: isize = 4;
/// The least an output buffer grows by.
pub const COMPRESS_GROWTH_MIN: isize = 4 * 1024;
/// An output buffer doubles until this size, then grows by a quarter, but at least this much.
pub const COMPRESS_GROWTH_STEP: isize = 16 * 1024 * 1024;
/// The default cap on a decoder's working memory.
pub const COMPRESS_MEMORY_MAX: isize = COMPRESS_OUTPUT_ALLOCATE_MAX;
/// The default bytes between in-memory progress calls.
pub const PROGRESS_INTERVAL_DEFAULT: isize = 1 << 20;
/// The most output Raw Deflate can produce per input byte.
pub const DEFLATE_EXPANSION_MAX: isize = 1032;
/// The most output Raw Deflate64 can produce per input byte.
pub const DEFLATE64_EXPANSION_MAX: isize = 29128;
/// The size of the read buffer `init_context_from_stream` allocates.
pub const CONTEXT_WINDOW_SIZE: usize = 64 * 1024;
/// How many bytes already read a stream's `Context` keeps for `rewind`.
pub const CONTEXT_HISTORY: usize = 16;

/// General_Error is the set of errors shared by all codecs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum General_Error {
    /// No error.
    None = 0,
    /// A file could not be found.
    File_Not_Found,
    /// A file could not be opened.
    Cannot_Open_File,
    /// A fixed header was cut short.
    File_Too_Short,
    /// The input ended early.
    Stream_Too_Short,
    /// The output would exceed `max_output_size` or the caller's slice.
    Output_Too_Short,
    /// The output's size differs from the one expected or declared.
    Size_Mismatch,
    /// An unknown method in a header, or an invalid model.
    Unknown_Compression_Method,
    /// A checksum did not match.
    Checksum_Failed,
    /// An argument or `Options` field is out of range, or they conflict.
    Incompatible_Options,
    /// The operation is not implemented.
    Unimplemented,
    /// The progress callback returned `true`.
    Canceled,
    /// An allocation failed.
    Allocation_Failed,
    /// The working memory would exceed `max_memory`.
    Memory_Limit_Exceeded,
}

/// GZIP_Error is the set of gzip-specific errors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GZIP_Error {
    /// No error.
    None = 0,
    /// The ID1/ID2 magic did not match.
    Invalid_GZIP_Signature,
    /// One of FLG's reserved bits was set.
    Reserved_Flag_Set,
    /// An extra field was malformed or cut short.
    Invalid_Extra_Data,
    /// The file name was longer than `GZIP_STRING_MAX`.
    Original_Name_Too_Long,
    /// The comment was longer than `GZIP_STRING_MAX`.
    Comment_Too_Long,
    /// The header CRC-16 did not match.
    Header_CRC_Invalid,
    /// The trailer's uncompressed size did not match.
    Payload_Length_Invalid,
    /// The trailer's CRC-32 did not match.
    Payload_CRC_Invalid,
}

/// Deflate_Error is the set of raw Deflate decoding errors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deflate_Error {
    /// No error.
    None = 0,
    /// A dynamic block declared too many or too few codes.
    Huffman_Bad_Sizes,
    /// A dynamic block's code lengths were malformed.
    Huffman_Bad_Code_Lengths,
    /// A match referenced data before the start of the output.
    Bad_Distance,
    /// A Huffman code was invalid or a reserved length code appeared.
    Bad_Huffman_Code,
    /// A stored block's LEN/NLEN pair did not match.
    Len_Nlen_Mismatch,
    /// A block header used the reserved block type 3.
    BType_3,
}

/// ZLIB_Error is the set of zlib header errors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZLIB_Error {
    /// No error.
    None = 0,
    /// The header's window size bits exceeded 7.
    Unsupported_Window_Size,
    /// A preset dictionary was requested.
    FDICT_Unsupported,
    /// The header check bits were wrong.
    Code_Buffer_Malformed,
}

/// IoError mirrors the subset of `core:io.Error` the codecs handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IoError {
    /// No error.
    None = 0,
    /// Permission was denied.
    Permission_Denied,
    /// End of input.
    EOF,
    /// Input ended in the middle of an item.
    Unexpected_EOF,
    /// The buffer was too short for the request.
    Short_Buffer,
    /// The context's backing buffer was full or too small.
    Buffer_Full,
    /// The stream kept returning no progress.
    No_Progress,
    /// The requested operation is unsupported.
    Unsupported,
    /// A seek offset was invalid.
    Invalid_Offset,
    /// A seek origin was invalid.
    Invalid_Whence,
    /// A write wrote fewer bytes than requested.
    Short_Write,
    /// The stream or writer is closed.
    Closed,
    /// An unclassified I/O error.
    Unknown,
}

/// Error unites every error codec functions can return.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// A `General_Error`.
    General(General_Error),
    /// A `Deflate_Error`.
    Deflate(Deflate_Error),
    /// A `ZLIB_Error`.
    ZLIB(ZLIB_Error),
    /// A `GZIP_Error`.
    GZIP(GZIP_Error),
    /// An `IoError`.
    Io(IoError),
}

impl Error {
    /// general wraps a General_Error into Error.
    pub fn general(value: General_Error) -> Error {
        return Error::General(value);
    }
    /// deflate_error wraps a Deflate_Error into Error.
    pub fn deflate_error(value: Deflate_Error) -> Error {
        return Error::Deflate(value);
    }
    /// zlib_error wraps a ZLIB_Error into Error.
    pub fn zlib_error(value: ZLIB_Error) -> Error {
        return Error::ZLIB(value);
    }
    /// gzip_error wraps a GZIP_Error into Error.
    pub fn gzip_error(value: GZIP_Error) -> Error {
        return Error::GZIP(value);
    }
    /// io_error wraps an IoError into Error.
    pub fn io_error(value: IoError) -> Error {
        return Error::Io(value);
    }
}

/// Progress is what a progress callback is told; -1 means unknown.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    /// Read and written so far.
    pub bytes_in: i64,
    /// Written so far.
    pub bytes_out: i64,
    /// The total input expected, or -1.
    pub total_in: i64,
    /// The total output expected, or -1.
    pub total_out: i64,
    /// The member's path.
    pub member: String,
    /// The member's index, or -1.
    pub member_index: isize,
    /// The number of members, or -1.
    pub member_count: isize,
    /// The archive read so far.
    pub archive_in: i64,
    /// The archive's size, or -1.
    pub archive_total_in: i64,
}

/// Progress_Proc is the boundary callback invoked as work proceeds. Returning true cancels the call with `.Canceled`.
pub trait Progress_Proc {
    /// Called as the work goes on.
    fn progress(&mut self, progress: &Progress) -> bool;
}

/// Options holds per-call limits and progress reporting; a zero field means the default.
pub struct Options<'a> {
    /// In memory 0 means `COMPRESS_OUTPUT_ALLOCATE_MAX`; a reader's 0 means no limit; writers ignore it.
    pub max_output_size: isize,
    /// Working memory: history window and model state; 0 means `COMPRESS_MEMORY_MAX`.
    pub max_memory: isize,
    /// Output a streaming decoder produces per step, or a writer buffers.
    pub chunk_size: isize,
    /// Caller memory for a streaming decoder or writer to use instead.
    pub buffer: Vec<u8>,
    /// Called as the work goes on; returning true cancels.
    pub progress: Option<&'a mut dyn Progress_Proc>,
    /// Bytes between in-memory progress calls; 0 means `PROGRESS_INTERVAL_DEFAULT`.
    pub progress_interval: isize,
}

impl<'a> Default for Options<'a> {
    fn default() -> Options<'a> {
        return Options {
            max_output_size: 0,
            max_memory: 0,
            chunk_size: 0,
            buffer: Vec::new(),
            progress: None,
            progress_interval: 0,
        };
    }
}

impl<'a> Options<'a> {
    /// same_settings reports whether two option sets have the same limits (excluding progress callback; used internally for error checks).
    pub fn has_progress(&self) -> bool {
        return self.progress.is_some();
    }
}

/// Seek_From is a seek origin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seek_From {
    /// From the start of the stream.
    Start,
    /// From the current position.
    Current,
    /// From the end of the stream.
    End,
}

/// Stream_Mode names a stream capability or operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stream_Mode {
    /// Read data.
    Read = 1,
    /// Write data.
    Write = 2,
    /// Read at an offset.
    Read_At = 4,
    /// Seek.
    Seek = 8,
    /// Report size.
    Size = 16,
    /// Flush buffered data.
    Flush = 32,
    /// Close/finish.
    Close = 64,
    /// Destroy the stream.
    Destroy = 128,
    /// Query capabilities.
    Query = 256,
}

/// Stream_Mode_Set is a set of stream modes; bit order is internal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stream_Mode_Set(pub u16);

impl Stream_Mode_Set {
    /// contains reports whether `mode` is in the set.
    pub fn contains(&self, mode: Stream_Mode) -> bool {
        return self.0 & (mode as u16) != 0;
    }
    /// insert adds `mode` to the set.
    pub fn insert(&mut self, mode: Stream_Mode) {
        self.0 |= mode as u16;
        return;
    }
}

/// Stream is the input/output boundary used by `Context`, `Writer`, and `Reader`.
pub trait Stream {
    /// read fills `p` with up to `p.len()` bytes.
    fn read(&mut self, p: &mut [u8]) -> (usize, IoError);
    /// write consumes up to `p.len()` bytes from `p`.
    fn write(&mut self, p: &[u8]) -> (usize, IoError);
    /// seek moves the stream cursor and returns the new position.
    fn seek(&mut self, offset: i64, whence: Seek_From) -> (i64, IoError);
    /// size returns the total stream size.
    fn size(&mut self) -> (i64, IoError);
    /// query returns the supported modes.
    fn query(&mut self) -> Stream_Mode_Set;
}

/// Slice_Stream is a seekable stream over a byte slice, mirroring `bytes.Reader`.
pub struct Slice_Stream<'a> {
    /// The bytes being read.
    pub data: &'a [u8],
    /// The current cursor.
    pub position: usize,
}

impl<'a> Slice_Stream<'a> {
    /// new wraps a byte slice at position 0.
    pub fn new(data: &'a [u8]) -> Slice_Stream<'a> {
        return Slice_Stream {
            data: data,
            position: 0,
        };
    }
}

impl<'a> Stream for Slice_Stream<'a> {
    fn read(&mut self, p: &mut [u8]) -> (usize, IoError) {
        if p.is_empty() {
            return (0, IoError::None);
        }
        if self.position >= self.data.len() {
            return (0, IoError::EOF);
        }
        let mut count = p.len();
        let left = self.data.len() - self.position;
        if count > left {
            count = left;
        }
        let mut i = 0;
        while i < count {
            p[i] = self.data[self.position + i];
            i += 1;
        }
        self.position += count;
        return (count, IoError::None);
    }

    fn write(&mut self, _p: &[u8]) -> (usize, IoError) {
        return (0, IoError::Unsupported);
    }

    fn seek(&mut self, offset: i64, whence: Seek_From) -> (i64, IoError) {
        let base: i64;
        match whence {
            Seek_From::Start => base = 0,
            Seek_From::Current => base = self.position as i64,
            Seek_From::End => base = self.data.len() as i64,
        }
        let target = base + offset;
        if target < 0 {
            return (0, IoError::Invalid_Offset);
        }
        if target > self.data.len() as i64 {
            self.position = self.data.len();
        } else {
            self.position = target as usize;
        }
        return (target, IoError::None);
    }

    fn size(&mut self) -> (i64, IoError) {
        return (self.data.len() as i64, IoError::None);
    }

    fn query(&mut self) -> Stream_Mode_Set {
        let mut modes = Stream_Mode_Set(0);
        modes.insert(Stream_Mode::Read);
        modes.insert(Stream_Mode::Seek);
        modes.insert(Stream_Mode::Size);
        modes.insert(Stream_Mode::Query);
        return modes;
    }
}

/// Context is a codec's input, read from a byte slice or a `Stream`, and its in-memory output.
pub struct Context {
    /// The input stream; `None` for an in-memory context.
    pub input: Option<Box<dyn Stream>>,
    /// Whether the context reads from copied in-memory bytes.
    pub is_memory: bool,
    /// The output buffer, or `None` when not set.
    pub output: Option<Vec<u8>>,
    ///
    pub code_buffer: u64,
    /// Bytes written so far.
    pub bytes_written: i64,
    ///
    pub num_bits: u64,
    /// Backing bytes: the copied input for memory contexts, or the stream window storage (history + unread bytes).
    pub buffer: Vec<u8>,
    /// Start of the unread window in `buffer`.
    pub window_start: usize,
    /// End of the unread window in `buffer`.
    pub window_end: usize,
    /// Size of the backing stream buffer, zero for memory contexts.
    pub backing_capacity: usize,
    /// Whether the backing buffer was allocated by the context.
    pub owns_backing: bool,
}

impl Context {
    /// window returns the unread bytes currently available.
    pub fn window(&self) -> &[u8] {
        return &self.buffer[self.window_start..self.window_end];
    }

    /// window_len returns how many unread bytes are buffered.
    pub fn window_len(&self) -> usize {
        return self.window_end - self.window_start;
    }

    /// output_bytes returns the output buffer contents.
    pub fn output_bytes(&self) -> &[u8] {
        match &self.output {
            Some(buffer) => return buffer.as_slice(),
            None => return &[],
        }
    }
}

/// init_context_from_slice sets up a Context that reads a copy of a byte slice.
pub fn init_context_from_slice(data: &[u8]) -> Context {
    let mut buffer = Vec::with_capacity(data.len());
    buffer.extend_from_slice(data);
    let end = buffer.len();
    return Context {
        input: None,
        is_memory: true,
        output: Some(Vec::new()),
        code_buffer: 0,
        bytes_written: 0,
        num_bits: 0,
        buffer: buffer,
        window_start: 0,
        window_end: end,
        backing_capacity: 0,
        owns_backing: false,
    };
}

/// init_context_from_stream sets up a Context that reads a Stream in blocks.
/// `buffer` is the caller's read buffer; when empty a `CONTEXT_WINDOW_SIZE` buffer is allocated.
pub fn init_context_from_stream(stream: Box<dyn Stream>, buffer: Vec<u8>) -> Context {
    let mut backing = buffer;
    let mut owned = false;
    if backing.is_empty() {
        backing = vec![0u8; CONTEXT_WINDOW_SIZE];
        owned = true;
    }
    let capacity = backing.len();
    return Context {
        input: Some(stream),
        is_memory: false,
        output: Some(Vec::new()),
        code_buffer: 0,
        bytes_written: 0,
        num_bits: 0,
        buffer: backing,
        window_start: 0,
        window_end: 0,
        backing_capacity: capacity,
        owns_backing: owned,
    };
}

/// destroy_context frees a Context's read buffer; its input stream is left alone.
pub fn destroy_context(z: &mut Context) {
    z.buffer.clear();
    z.window_start = 0;
    z.window_end = 0;
    z.backing_capacity = 0;
    z.owns_backing = false;
    return;
}

/// is_memory_context reports whether the Context was initialized with the full input in memory.
pub fn is_memory_context(z: &Context) -> bool {
    return z.is_memory;
}

/// refill_window makes at least `need` bytes available in the window, reading more from a stream as required.
pub fn refill_window(z: &mut Context, need: usize) -> IoError {
    if z.window_len() >= need {
        return IoError::None;
    }
    if z.is_memory {
        if z.window_len() == 0 {
            return IoError::EOF;
        }
        return IoError::Short_Buffer;
    }
    if z.input.is_none() {
        return IoError::Buffer_Full;
    }
    if need > z.backing_capacity - CONTEXT_HISTORY {
        if z.window_len() == 0 {
            return IoError::EOF;
        }
        return IoError::Short_Buffer;
    }

    let offset = z.window_start;
    let mut keep = offset;
    if keep > CONTEXT_HISTORY {
        keep = CONTEXT_HISTORY;
    }
    let unread = z.window_end - z.window_start;
    let copy_len = keep + unread;
    let src_base = offset - keep;
    // Move the kept history and still-unread window bytes to the front of the backing store.
    let mut i = 0;
    while i < copy_len {
        z.buffer[i] = z.buffer[src_base + i];
        i += 1;
    }
    let mut filled = copy_len;
    let mut stalled = 0;
    let mut err = IoError::None;
    while filled - keep < need {
        let n: usize;
        let read_err: IoError;
        if filled < z.backing_capacity {
            let input = match z.input.as_mut() {
                Some(stream) => stream,
                None => return IoError::Buffer_Full,
            };
            let room = z.backing_capacity - filled;
            let dest = &mut z.buffer[filled..filled + room];
            let result = input.read(dest);
            n = result.0;
            read_err = result.1;
            filled += n;
        } else {
            n = 0;
            read_err = IoError::EOF;
        }
        if read_err != IoError::None && read_err != IoError::EOF {
            err = read_err;
            break;
        }
        if n == 0 {
            if read_err == IoError::EOF {
                if filled == keep {
                    err = IoError::EOF;
                } else {
                    err = IoError::Short_Buffer;
                }
                break;
            }
            stalled += 1;
            if stalled > 100 {
                err = IoError::No_Progress;
                break;
            }
        } else {
            stalled = 0;
        }
    }
    z.buffer.truncate(z.backing_capacity);
    z.window_start = keep;
    z.window_end = filled;
    return err;
}

/// rewind steps back over bytes already read, returning false (and leaving the context unchanged) if fewer than `n` bytes are kept.
pub fn rewind(z: &mut Context, n: usize) -> bool {
    let offset = z.window_start;
    if n > offset {
        return false;
    }
    z.window_start = offset - n;
    return true;
}

/// size returns how much input is left to read, buffered bytes included.
pub fn size(z: &mut Context) -> (i64, IoError) {
    if z.is_memory {
        return (z.window_len() as i64, IoError::None);
    }
    let total = match &mut z.input {
        Some(stream) => {
            let (n, err) = stream.size();
            if err != IoError::None {
                return (0, err);
            }
            n
        }
        None => return (0, IoError::Unsupported),
    };
    let position = match &mut z.input {
        Some(stream) => {
            let (n, err) = stream.seek(0, Seek_From::Current);
            if err != IoError::None {
                return (0, err);
            }
            n
        }
        None => return (0, IoError::Unsupported),
    };
    if total <= 0 {
        return (0, IoError::Unsupported);
    }
    if position > total {
        return (0, IoError::Invalid_Offset);
    }
    return (total - position + z.window_len() as i64, IoError::None);
}

/// input_size returns `size`, or -1 if it is unknown or doesn't fit in an `isize`.
pub fn input_size(z: &mut Context) -> isize {
    let (n, err) = size(z);
    if err != IoError::None || n > isize::MAX as i64 {
        return -1;
    }
    return n as isize;
}

/// declared_size returns the output size to expect: the caller's size if known, else the format's if it fits in an `isize`, else -1.
pub fn declared_size(expected_output_size: isize, format_size: i64) -> isize {
    if expected_output_size >= 0 {
        return expected_output_size;
    }
    if format_size >= 0 && format_size <= isize::MAX as i64 {
        return format_size as isize;
    }
    return -1;
}

/// output_reservation returns how much output to reserve up front.
pub fn output_reservation(declared: isize, bound: isize, input_size: isize) -> isize {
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

/// output_grow_capacity returns an output buffer's next capacity, at least `need` and at most `limit`.
pub fn output_grow_capacity(capacity: isize, need: isize, limit: isize) -> isize {
    let mut step: isize;
    if capacity < COMPRESS_GROWTH_STEP {
        step = capacity;
        if step < COMPRESS_GROWTH_MIN {
            step = COMPRESS_GROWTH_MIN;
        }
    } else {
        step = COMPRESS_GROWTH_STEP;
        let quarter = capacity / 4;
        if quarter > step {
            step = quarter;
        }
    }
    let mut next = capacity + step;
    if next < need {
        next = need;
    }
    if next > limit {
        next = limit;
    }
    return next;
}

/// output_limit returns `options.max_output_size`, or `COMPRESS_OUTPUT_ALLOCATE_MAX` if it is zero.
pub fn output_limit(options: &Options) -> isize {
    if options.max_output_size == 0 {
        return COMPRESS_OUTPUT_ALLOCATE_MAX;
    }
    return options.max_output_size;
}

/// memory_limit returns `options.max_memory`, or `COMPRESS_MEMORY_MAX` if it is zero.
pub fn memory_limit(options: &Options) -> isize {
    if options.max_memory == 0 {
        return COMPRESS_MEMORY_MAX;
    }
    return options.max_memory;
}

/// progress_interval returns `options.progress_interval`, or `PROGRESS_INTERVAL_DEFAULT` if it is zero.
pub fn progress_interval(options: &Options) -> isize {
    if options.progress_interval == 0 {
        return PROGRESS_INTERVAL_DEFAULT;
    }
    return options.progress_interval;
}

/// report_progress calls `options.progress`, if set, for work outside an archive.
pub fn report_progress(
    options: &mut Options,
    bytes_in: i64,
    bytes_out: i64,
    total_in: i64,
    total_out: i64,
) -> Result<(), Error> {
    match options.progress.as_mut() {
        None => return Ok(()),
        Some(callback) => {
            let progress = Progress {
                bytes_in: bytes_in,
                bytes_out: bytes_out,
                total_in: total_in,
                total_out: total_out,
                member: String::new(),
                member_index: -1,
                member_count: -1,
                archive_in: 0,
                archive_total_in: -1,
            };
            if callback.progress(&progress) {
                return Err(Error::General(General_Error::Canceled));
            }
            return Ok(());
        }
    }
}

/// read_u8 reads one byte; errors as `refill_window`.
pub fn read_u8(z: &mut Context) -> Result<u8, IoError> {
    if z.window_len() < 1 {
        let err = refill_window(z, 1);
        if err != IoError::None {
            return Err(err);
        }
    }
    let value = z.buffer[z.window_start];
    z.window_start += 1;
    return Ok(value);
}

/// read_u16_le reads a little-endian 16-bit value; errors as `refill_window`.
pub fn read_u16_le(z: &mut Context) -> Result<u16, IoError> {
    if z.window_len() < 2 {
        let err = refill_window(z, 2);
        if err != IoError::None {
            return Err(err);
        }
    }
    let lo = z.buffer[z.window_start] as u16;
    let hi = z.buffer[z.window_start + 1] as u16;
    z.window_start += 2;
    return Ok(lo | (hi << 8));
}

/// read_u32_le reads a little-endian 32-bit value; errors as `refill_window`.
pub fn read_u32_le(z: &mut Context) -> Result<u32, IoError> {
    if z.window_len() < 4 {
        let err = refill_window(z, 4);
        if err != IoError::None {
            return Err(err);
        }
    }
    let b0 = z.buffer[z.window_start] as u32;
    let b1 = z.buffer[z.window_start + 1] as u32;
    let b2 = z.buffer[z.window_start + 2] as u32;
    let b3 = z.buffer[z.window_start + 3] as u32;
    z.window_start += 4;
    return Ok(b0 | (b1 << 8) | (b2 << 16) | (b3 << 24));
}

/// read_u32_be reads a big-endian 32-bit value; errors as `refill_window`.
pub fn read_u32_be(z: &mut Context) -> Result<u32, IoError> {
    if z.window_len() < 4 {
        let err = refill_window(z, 4);
        if err != IoError::None {
            return Err(err);
        }
    }
    let b0 = z.buffer[z.window_start] as u32;
    let b1 = z.buffer[z.window_start + 1] as u32;
    let b2 = z.buffer[z.window_start + 2] as u32;
    let b3 = z.buffer[z.window_start + 3] as u32;
    z.window_start += 4;
    return Ok((b0 << 24) | (b1 << 16) | (b2 << 8) | b3);
}

/// peek_u16_le peeks a little-endian 16-bit value at the cursor without consuming it.
pub fn peek_u16_le(z: &mut Context) -> Result<u16, IoError> {
    if z.window_len() < 2 {
        let err = refill_window(z, 2);
        if err != IoError::None {
            return Err(err);
        }
    }
    let lo = z.buffer[z.window_start] as u16;
    let hi = z.buffer[z.window_start + 1] as u16;
    return Ok(lo | (hi << 8));
}

/// peek_u16_le_at peeks a little-endian 16-bit value `offset` bytes after the cursor.
pub fn peek_u16_le_at(z: &mut Context, offset: usize) -> Result<u16, IoError> {
    if z.window_len() < 2 + offset {
        let err = refill_window(z, 2 + offset);
        if err != IoError::None {
            return Err(err);
        }
    }
    let lo = z.buffer[z.window_start + offset] as u16;
    let hi = z.buffer[z.window_start + offset + 1] as u16;
    return Ok(lo | (hi << 8));
}

/// peek_u32_le_at peeks a little-endian 32-bit value `offset` bytes after the cursor.
pub fn peek_u32_le_at(z: &mut Context, offset: usize) -> Result<u32, IoError> {
    if z.window_len() < 4 + offset {
        let err = refill_window(z, 4 + offset);
        if err != IoError::None {
            return Err(err);
        }
    }
    let base = z.window_start + offset;
    let b0 = z.buffer[base] as u32;
    let b1 = z.buffer[base + 1] as u32;
    let b2 = z.buffer[base + 2] as u32;
    let b3 = z.buffer[base + 3] as u32;
    return Ok(b0 | (b1 << 8) | (b2 << 16) | (b3 << 24));
}

/// read_slice fills `buf` from the input.
pub fn read_slice(z: &mut Context, buf: &mut [u8]) -> IoError {
    let need = buf.len();
    if z.window_len() >= need {
        let mut i = 0;
        while i < need {
            buf[i] = z.buffer[z.window_start + i];
            i += 1;
        }
        z.window_start += need;
        return IoError::None;
    }
    if z.is_memory {
        return IoError::Short_Buffer;
    }
    let available = z.window_len();
    let mut i = 0;
    while i < available {
        buf[i] = z.buffer[z.window_start + i];
        i += 1;
    }
    z.window_start += available;
    let rest_len = need - available;
    if rest_len == 0 {
        return IoError::None;
    }
    if rest_len <= z.backing_capacity - CONTEXT_HISTORY {
        let err = refill_window(z, rest_len);
        if err != IoError::None {
            if err == IoError::EOF {
                return IoError::Short_Buffer;
            }
            return err;
        }
        let mut j = 0;
        while j < rest_len {
            buf[available + j] = z.buffer[z.window_start + j];
            j += 1;
        }
        z.window_start += rest_len;
        return IoError::None;
    }

    // Too large for the read window; read the remainder directly in chunks.
    let mut filled = available;
    while filled < need {
        let mut chunk = vec![0u8; need - filled];
        let (n, read_err) = match &mut z.input {
            Some(stream) => stream.read(&mut chunk),
            None => (0, IoError::Unsupported),
        };
        let mut j = 0;
        while j < n {
            buf[filled + j] = chunk[j];
            j += 1;
        }
        filled += n;
        if read_err == IoError::EOF || read_err == IoError::Unexpected_EOF {
            return IoError::Short_Buffer;
        }
        if read_err != IoError::None {
            return read_err;
        }
        if n == 0 {
            return IoError::No_Progress;
        }
    }
    // Keep the last CONTEXT_HISTORY bytes for rewind.
    let mut kept = CONTEXT_HISTORY;
    if kept > need {
        kept = need;
    }
    let mut k = 0;
    while k < kept {
        z.buffer[k] = buf[need - kept + k];
        k += 1;
    }
    z.window_start = kept;
    z.window_end = kept;
    return IoError::None;
}

/// skip skips over input.
pub fn skip(z: &mut Context, offset: i64) -> IoError {
    if offset < 0 {
        return IoError::Short_Buffer;
    }
    if z.window_len() as i64 >= offset {
        z.window_start += offset as usize;
        return IoError::None;
    }
    if z.is_memory {
        return IoError::Short_Buffer;
    }
    let mut remaining = offset - z.window_len() as i64;
    z.window_start = z.window_end;
    // Try seeking directly when the stream supports it.
    let seek_result = match &mut z.input {
        Some(stream) => stream.seek(remaining, Seek_From::Current),
        None => (0, IoError::Unsupported),
    };
    if seek_result.1 == IoError::None {
        let position = seek_result.0;
        z.window_start = 0;
        z.window_end = 0;
        if let Some(stream) = z.input.as_mut() {
            let (total, size_err) = stream.size();
            if size_err == IoError::None && position > total {
                return IoError::Short_Buffer;
            }
        }
        return IoError::None;
    }
    while remaining > 0 {
        let max_step = z.backing_capacity - CONTEXT_HISTORY;
        let mut want = max_step;
        if (remaining as usize) < want {
            want = remaining as usize;
        }
        if want == 0 {
            want = 1;
        }
        let err = refill_window(z, want);
        if err != IoError::None {
            return err;
        }
        let mut n = z.window_len() as i64;
        if n > remaining {
            n = remaining;
        }
        z.window_start += n as usize;
        remaining -= n;
    }
    return IoError::None;
}

/// read_remaining reads the rest of the input into a new vector.
pub fn read_remaining(z: &mut Context) -> (Vec<u8>, IoError) {
    let mut data = Vec::new();
    data.extend_from_slice(z.window());
    z.window_start = z.window_end;
    if z.is_memory {
        return (data, IoError::None);
    }
    let mut stalled = 0;
    loop {
        let mut chunk = vec![0u8; CONTEXT_WINDOW_SIZE];
        let (n, read_err) = match &mut z.input {
            Some(stream) => stream.read(&mut chunk),
            None => (0, IoError::Unsupported),
        };
        if read_err == IoError::EOF {
            return (data, IoError::None);
        }
        if read_err != IoError::None {
            return (data, read_err);
        }
        if n > 0 {
            data.extend_from_slice(&chunk[..n]);
            stalled = 0;
        } else {
            stalled += 1;
            if stalled > 100 {
                return (data, IoError::No_Progress);
            }
        }
    }
}
