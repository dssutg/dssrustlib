//! Shared types, constants, `Context`, and option helpers for the PKZIP legacy decoders (Shrink, Reduce and Implode).

use crate::pkzip_legacy_codec::io;

///
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum General_Error {
    /// No error.
    None,
    /// A requested file was not found.
    File_Not_Found,
    /// A file could not be opened.
    Cannot_Open_File,
    /// A file was too short to contain its header.
    File_Too_Short,
    /// The input stream ended before the codec could finish.
    Stream_Too_Short,
    /// The output would exceed the configured limit.
    Output_Too_Short,
    /// The output size differs from the expected or declared size.
    Size_Mismatch,
    /// A header names an unknown compression method.
    Unknown_Compression_Method,
    /// A checksum did not match.
    Checksum_Failed,
    /// An argument or option field is out of range or conflicts with another.
    Incompatible_Options,
    /// The requested operation is not implemented.
    Unimplemented,
    /// A progress callback cancelled the operation.
    Canceled,
    /// An allocation failed.
    Allocation_Failed,
    /// Working memory would exceed the configured limit.
    Memory_Limit_Exceeded,
}

/// The errors of PKZIP's Shrink, Reduce and Implode decoders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PKZIP_Legacy_Error {
    /// No error.
    None,
    /// Shrink's first code was not a literal byte.
    Invalid_First_Code,
    /// Shrink's control code was neither increase-size nor clear.
    Invalid_Control_Code,
    /// Shrink tried to grow the code size past 13 bits.
    Code_Size_Too_Large,
    /// Shrink encountered an invalid or self-referential code.
    Invalid_Code,
    /// A Reduce follower set declared more than 32 followers.
    Invalid_Follower_Set,
    /// A Reduce follower index was out of range.
    Invalid_Follower_Index,
    /// An Implode Huffman tree was malformed.
    Invalid_Tree,
}

/// Any error a legacy decoder can return.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// A general compression error.
    General(General_Error),
    /// A PKZIP legacy codec error.
    PKZIP_Legacy(PKZIP_Legacy_Error),
    /// An I/O stream error.
    IO(io::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::General(err) => return write!(f, "{err:?}"),
            Error::PKZIP_Legacy(err) => return write!(f, "{err:?}"),
            Error::IO(err) => return write!(f, "{err:?}"),
        }
    }
}

impl std::error::Error for Error {}

/// One progress report, matching `compress.Progress`.
#[derive(Clone, Debug, Default)]
pub struct Progress {
    /// Bytes read so far.
    pub bytes_in: i64,
    /// Bytes written so far.
    pub bytes_out: i64,
    /// Expected total input, or -1 if unknown.
    pub total_in: i64,
    /// Expected total output, or -1 if unknown.
    pub total_out: i64,
    /// Member path inside an archive, empty outside one.
    pub member: String,
    /// Member index inside an archive, -1 outside one.
    pub member_index: i64,
    /// Member count inside an archive, -1 outside one.
    pub member_count: i64,
    /// Archive bytes read so far.
    pub archive_in: i64,
    /// Archive total bytes, or -1 if unknown.
    pub archive_total_in: i64,
}

/// Callback interface receiving progress reports; returning `true` cancels the operation with `General_Error::Canceled`.
pub trait Progress_Sink {
    /// Record one progress update; return `true` to cancel.
    fn progress(&mut self, progress: &Progress) -> bool;
}

/// Per-call limits and progress reporting; a zero field means the default.
pub struct Options<'a> {
    /// In-memory output limit; zero means `COMPRESS_OUTPUT_ALLOCATE_MAX`.
    pub max_output_size: isize,
    /// Working memory cap; zero means `COMPRESS_MEMORY_MAX`.
    pub max_memory: isize,
    /// Streaming chunk size, or writer buffer size.
    pub chunk_size: isize,
    /// Caller-owned scratch buffer instead of an allocation.
    pub buffer: Option<Vec<u8>>,
    /// Optional progress sink.
    pub progress: Option<&'a mut dyn Progress_Sink>,
    /// Bytes between progress calls in memory mode; zero means the default.
    pub progress_interval: isize,
}

impl<'a> Default for Options<'a> {
    fn default() -> Self {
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

/// The maximum in-memory output buffer size.
#[cfg(target_pointer_width = "64")]
pub const COMPRESS_OUTPUT_ALLOCATE_MAX: usize = 1 << 32;
/// The maximum in-memory output buffer size.
#[cfg(not(target_pointer_width = "64"))]
pub const COMPRESS_OUTPUT_ALLOCATE_MAX: usize = 1 << 29;

/// Output reserved up front when neither output nor input size is known.
pub const COMPRESS_RESERVE_DEFAULT: usize = 64 * 1024;
/// The largest output reserved up front.
pub const COMPRESS_INITIAL_RESERVATION: usize = 16 * 1024 * 1024;
/// Reservation multiplier when the input size is known.
pub const COMPRESS_INITIAL_RESERVATION_RATIO: usize = 4;
/// Minimum output growth step.
pub const COMPRESS_GROWTH_MIN: usize = 4 * 1024;
/// Output growth switches from doubling to quarter growth at this size.
pub const COMPRESS_GROWTH_STEP: usize = 16 * 1024 * 1024;

/// Default cap on a decoder's working memory.
#[cfg(target_pointer_width = "64")]
pub const COMPRESS_MEMORY_MAX: usize = COMPRESS_OUTPUT_ALLOCATE_MAX;
/// Default cap on a decoder's working memory.
#[cfg(not(target_pointer_width = "64"))]
pub const COMPRESS_MEMORY_MAX: usize = COMPRESS_OUTPUT_ALLOCATE_MAX;

/// Default bytes between in-memory progress calls.
pub const PROGRESS_INTERVAL_DEFAULT: usize = 1 << 20;

/// The most output Shrink can produce per input byte.
pub const SHRINK_EXPANSION_MAX: usize = 8192;
/// The most output Reduce can produce per input byte.
pub const REDUCE_EXPANSION_MAX: usize = 512;
/// The most output Implode can produce per input byte.
pub const IMPLODE_EXPANSION_MAX: usize = 256;

/// The input buffer size a stream `Context` allocates.
pub const CONTEXT_WINDOW_SIZE: usize = 64 * 1024;
/// Bytes of already-read history a stream `Context` keeps for `rewind`.
pub const CONTEXT_HISTORY: usize = 16;
const READ_STALLS_MAX: u32 = 100;

enum Input_State<'a> {
    Memory {
        data: &'a [u8],
        position: usize,
    },
    Stream {
        reader: &'a mut dyn io::Reader,
        backing: Vec<u8>,
        filled: usize,
        window_start: usize,
    },
}

/// A codec's input, read from a byte slice or an I/O stream, and its in-memory output buffer.
/// The `*_from_bytes` entry points swap a caller's `Vec` in and out around the context call so their capacity and pointer are preserved.
pub struct Context<'a> {
    input: Input_State<'a>,
    /// The decompressed output buffer.
    pub output: Vec<u8>,
    /// The packed bit buffer shared with the bit reader.
    pub code_buffer: u64,
    /// Bits currently held in `code_buffer`.
    pub num_bits: u64,
    /// Bytes written to `output` by the last decoder call.
    pub bytes_written: i64,
}

/// Sets up a `Context` that reads a byte slice in place.
pub fn init_context_from_slice(data: &[u8]) -> Context<'_> {
    return Context {
        input: Input_State::Memory { data, position: 0 },
        output: Vec::new(),
        code_buffer: 0,
        num_bits: 0,
        bytes_written: 0,
    };
}

/// Sets up a `Context` that reads an I/O stream in blocks.
/// The reader must stay open while the context is used.
pub fn init_context_from_stream(reader: &mut dyn io::Reader) -> Context<'_> {
    return Context {
        input: Input_State::Stream {
            reader,
            backing: vec![0; CONTEXT_WINDOW_SIZE],
            filled: 0,
            window_start: 0,
        },
        output: Vec::new(),
        code_buffer: 0,
        num_bits: 0,
        bytes_written: 0,
    };
}

impl<'a> Context<'a> {
    /// Returns the number of unread input bytes in this context.
    pub fn unread_len(&self) -> usize {
        match &self.input {
            Input_State::Memory { data, position } => return data.len() - *position,
            Input_State::Stream {
                filled,
                window_start,
                ..
            } => return filled - *window_start,
        }
    }

    /// Whether this context was initialized with the full input in memory.
    pub fn is_memory_context(&self) -> bool {
        match self.input {
            Input_State::Memory { .. } => return true,
            Input_State::Stream { .. } => return false,
        }
    }

    /// Returns the currently unread bytes.
    pub fn window(&self) -> &[u8] {
        match &self.input {
            Input_State::Memory { data, position } => return &data[*position..],
            Input_State::Stream {
                backing,
                filled,
                window_start,
                ..
            } => return &backing[*window_start..*filled],
        }
    }

    /// Returns the number of currently unread bytes.
    pub fn window_len(&self) -> usize {
        return self.window().len();
    }

    /// Consumes `n` bytes from the current window.
    pub fn consume(&mut self, n: usize) {
        match &mut self.input {
            Input_State::Memory { position, .. } => {
                *position += n;
            }
            Input_State::Stream { window_start, .. } => {
                *window_start += n;
            }
        }
        return;
    }

    /// Steps back over bytes already read, returning `false` if fewer than `n` bytes are available in the current history.
    pub fn rewind(&mut self, n: usize) -> bool {
        match &mut self.input {
            Input_State::Memory { position, .. } => {
                if n > *position {
                    return false;
                }
                *position -= n;
                return true;
            }
            Input_State::Stream { window_start, .. } => {
                if n > *window_start {
                    return false;
                }
                *window_start -= n;
                return true;
            }
        }
    }

    /// Makes at least `need` bytes available in the window, reading from the stream when necessary.
    pub fn refill_window(&mut self, need: usize) -> Result<(), io::Error> {
        match &mut self.input {
            Input_State::Memory { data, position } => {
                let avail = data.len() - *position;
                if avail >= need {
                    return Ok(());
                }
                if avail == 0 {
                    return Err(io::Error::EOF);
                }
                return Err(io::Error::Short_Buffer);
            }
            Input_State::Stream {
                reader,
                backing,
                filled,
                window_start,
            } => {
                let avail = *filled - *window_start;
                if avail >= need {
                    return Ok(());
                }
                if need > backing.len() - CONTEXT_HISTORY {
                    if backing.len() == 0 {
                        return Err(io::Error::Buffer_Full);
                    }
                    if avail == 0 {
                        return Err(io::Error::EOF);
                    }
                    return Err(io::Error::Short_Buffer);
                }
                let offset = *window_start;
                let keep = usize::min(offset, CONTEXT_HISTORY);
                let mut k: usize = 0;
                while k < keep {
                    backing[k] = backing[offset - keep + k];
                    k += 1;
                }
                *filled = keep;
                let mut stalled: u32 = 0;
                let mut status: Result<(), io::Error> = Ok(());
                while *filled - keep < need {
                    let result = {
                        let dst = &mut backing[*filled..];
                        reader.read(dst)
                    };
                    *filled += result.0;
                    let got = result.0;
                    match result.1 {
                        Err(err) => {
                            if err != io::Error::EOF {
                                status = Err(err);
                                break;
                            }
                            if got == 0 {
                                if *filled == keep {
                                    status = Err(io::Error::EOF);
                                } else {
                                    status = Err(io::Error::Short_Buffer);
                                }
                                break;
                            }
                            stalled = 0;
                        }
                        Ok(()) => {
                            if got == 0 {
                                stalled += 1;
                                if stalled > READ_STALLS_MAX {
                                    status = Err(io::Error::No_Progress);
                                    break;
                                }
                            } else {
                                stalled = 0;
                            }
                        }
                    }
                }
                *window_start = keep;
                return status;
            }
        }
    }

    /// Reads `buf.len()` bytes, returning `.Short_Buffer` when the input runs out first.
    pub fn read_slice(&mut self, buf: &mut [u8]) -> Result<(), io::Error> {
        let mut done: usize = 0;
        while done < buf.len() {
            let avail = self.window_len();
            if avail > 0 {
                let take = usize::min(avail, buf.len() - done);
                let mut i: usize = 0;
                {
                    let window = self.window();
                    while i < take {
                        buf[done + i] = window[i];
                        i += 1;
                    }
                }
                self.consume(take);
                done += take;
                continue;
            }
            if self.is_memory_context() {
                return Err(io::Error::Short_Buffer);
            }
            match self.refill_window(1) {
                Ok(()) => {}
                Err(io::Error::EOF) => return Err(io::Error::Short_Buffer),
                Err(err) => return Err(err),
            }
        }
        return Ok(());
    }

    /// Returns how many input bytes remain, or `.Unsupported` if the stream cannot report its size.
    pub fn size(&mut self) -> Result<i64, io::Error> {
        match &mut self.input {
            Input_State::Memory { data, position } => {
                return Ok((data.len() - *position) as i64);
            }
            Input_State::Stream {
                reader,
                filled,
                window_start,
                ..
            } => {
                let total = match reader.size() {
                    Ok(total) => total,
                    Err(err) => return Err(err),
                };
                let position = match reader.seek(0, io::Seek_From::Current) {
                    Ok(position) => position,
                    Err(err) => return Err(err),
                };
                if total <= 0 {
                    return Err(io::Error::Unsupported);
                }
                if position > total {
                    return Err(io::Error::Invalid_Offset);
                }
                return Ok(total - position + (*filled - *window_start) as i64);
            }
        }
    }

    /// Returns the remaining input size, or -1 if unknown.
    pub fn input_size(&mut self) -> isize {
        match self.size() {
            Ok(size) => {
                if size > isize::MAX as i64 {
                    return -1;
                }
                return size as isize;
            }
            Err(_) => return -1,
        }
    }
}

/// The declared output size: the caller's size if non-negative, otherwise -1.
pub(crate) fn declared_size(expected_output_size: isize) -> isize {
    if expected_output_size >= 0 {
        return expected_output_size;
    }
    return -1;
}

/// Returns the configured output limit, or the default when zero.
pub(crate) fn output_limit(options: &Options) -> usize {
    if options.max_output_size == 0 {
        return COMPRESS_OUTPUT_ALLOCATE_MAX;
    }
    return options.max_output_size as usize;
}

/// Returns the configured memory limit, or the default when zero.
pub(crate) fn memory_limit(options: &Options) -> usize {
    if options.max_memory == 0 {
        return COMPRESS_MEMORY_MAX;
    }
    return options.max_memory as usize;
}

/// Returns the configured progress interval, or the default when zero.
pub(crate) fn progress_interval(options: &Options) -> usize {
    if options.progress_interval == 0 {
        return PROGRESS_INTERVAL_DEFAULT;
    }
    return options.progress_interval as usize;
}

/// Checks that no option field is negative.
pub(crate) fn check_options(options: &Options) -> Result<(), Error> {
    if options.max_output_size < 0
        || options.max_memory < 0
        || options.chunk_size < 0
        || options.progress_interval < 0
    {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    return Ok(());
}

/// How much output to reserve up front.
pub(crate) fn output_reservation(declared: isize, bound: isize, input_size: isize) -> usize {
    let mut size: isize = declared;
    if declared < 0 {
        size = COMPRESS_RESERVE_DEFAULT as isize;
        if input_size >= 0 {
            size = COMPRESS_INITIAL_RESERVATION as isize;
            if input_size
                <= (COMPRESS_INITIAL_RESERVATION / COMPRESS_INITIAL_RESERVATION_RATIO) as isize
            {
                size = input_size * COMPRESS_INITIAL_RESERVATION_RATIO as isize;
            }
        }
    }
    if size > COMPRESS_INITIAL_RESERVATION as isize {
        size = COMPRESS_INITIAL_RESERVATION as isize;
    }
    if bound >= 0 && size > bound {
        size = bound;
    }
    if size < 0 {
        size = 0;
    }
    return size as usize;
}

/// Returns an output buffer's next capacity, at least `need` and at most `limit`.
pub(crate) fn output_grow_capacity(capacity: usize, need: usize, limit: usize) -> usize {
    let step: usize;
    if capacity < COMPRESS_GROWTH_STEP {
        step = usize::max(capacity, COMPRESS_GROWTH_MIN);
    } else {
        step = usize::max(COMPRESS_GROWTH_STEP, capacity / 4);
    }
    let grown = usize::max(capacity + step, need);
    return usize::min(grown, limit);
}

/// Reports one progress update to a sink.
pub(crate) fn report_to_sink(
    sink: &mut dyn Progress_Sink,
    bytes_in: i64,
    bytes_out: i64,
    total_in: i64,
    total_out: i64,
) -> Result<(), Error> {
    let mut report = Progress::default();
    report.bytes_in = bytes_in;
    report.bytes_out = bytes_out;
    report.total_in = total_in;
    report.total_out = total_out;
    report.member_index = -1;
    report.member_count = -1;
    report.archive_total_in = -1;
    if sink.progress(&report) {
        return Err(Error::General(General_Error::Canceled));
    }
    return Ok(());
}

/// Reports one progress update to the configured sink.
pub(crate) fn report_progress(
    options: &mut Options,
    bytes_in: i64,
    bytes_out: i64,
    total_in: i64,
    total_out: i64,
) -> Result<(), Error> {
    match &mut options.progress {
        None => {
            return Ok(());
        }
        Some(sink) => {
            return report_to_sink(*sink, bytes_in, bytes_out, total_in, total_out);
        }
    }
}

/// Progress bookkeeping for the one-shot decoders.
pub(crate) struct Output_Progress {
    pub(crate) base: i64,
    pub(crate) pulled: i64,
    pub(crate) total_in: i64,
    pub(crate) total_out: i64,
    pub(crate) interval: usize,
    pub(crate) mark: usize,
}

/// Initializes progress bookkeeping for a call.
pub(crate) fn progress_begin(
    z: &mut Context,
    expected: usize,
    options: &Options,
) -> Output_Progress {
    let mut p = Output_Progress {
        base: 0,
        pulled: 0,
        total_in: -1,
        total_out: expected as i64,
        interval: 0,
        mark: usize::MAX,
    };
    if options.progress.is_none() {
        return p;
    }
    p.total_in = z.input_size() as i64;
    p.interval = progress_interval(options);
    p.mark = p.interval;
    p.base = z.window_len() as i64 + (z.num_bits / 8) as i64;
    return p;
}

/// Reports progress from a one-shot decoder.
pub(crate) fn progress_report(
    p: &mut Output_Progress,
    z: &Context,
    options: &mut Options,
    written: usize,
    bits: u64,
) -> Result<(), Error> {
    if p.interval < usize::MAX - written {
        p.mark = written + p.interval;
    } else {
        p.mark = usize::MAX;
    }
    let consumed = p.base + p.pulled - z.window_len() as i64 - (bits / 8) as i64;
    return report_progress(options, consumed, written as i64, p.total_in, p.total_out);
}

/// An Implode stream option bit, matching the zip general-purpose flags.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Implode_Option {
    /// Use an 8 KiB window instead of 4 KiB.
    Large_Window = 1,
    /// Huffman-code literals and use 3-byte minimum matches.
    Literal_Tree = 2,
}

/// An Implode stream's option bits, from bits 1 and 2 of its zip entry flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Implode_Options(pub u8);

impl Implode_Options {
    /// Use an 8 KiB window instead of 4 KiB.
    pub const Large_Window: Implode_Options = Implode_Options(1);
    /// Huffman-code literals and use 3-byte minimum matches.
    pub const Literal_Tree: Implode_Options = Implode_Options(2);

    /// Returns whether `option`'s bit is set.
    pub fn contains(self, option: Implode_Option) -> bool {
        return (self.0 & (option as u8)) != 0;
    }

    /// Returns the union of two option sets.
    pub fn union(self, other: Implode_Options) -> Implode_Options {
        return Implode_Options(self.0 | other.0);
    }
}

/// The smallest Shrink code size, in bits.
pub const SHRINK_MIN_CODE_SIZE: u64 = 9;
/// The largest Shrink code size, in bits.
pub const SHRINK_MAX_CODE_SIZE: u64 = 13;
/// The size of Shrink's code table.
pub const SHRINK_TABLE_SIZE: usize = 1 << SHRINK_MAX_CODE_SIZE;
/// Shrink's escape code for a control command.
pub const SHRINK_CONTROL_CODE: usize = 256;
/// The first code Shrink assigns to a string.
pub const SHRINK_FIRST_FREE_CODE: usize = 257;
/// Shrink's command growing the code size by one bit.
pub const SHRINK_INCREASE_CODE_SIZE: u64 = 1;
/// Shrink's command freeing unreferenced leaf strings.
pub const SHRINK_PARTIAL_CLEAR: u64 = 2;
/// Ends Shrink's list of leaf codes.
pub const SHRINK_LEAF_END: u16 = 0xFFFF;

/// The byte that escapes a Reduce match; followed by 0 it stands for itself.
pub const REDUCE_DLE: u8 = 144;
/// The most followers a Reduce follower set holds.
pub const REDUCE_MAX_FOLLOWERS: usize = 32;
/// The shortest Reduce match.
pub const REDUCE_MIN_MATCH: usize = 3;

/// The bits Implode's first-level decoding table looks up.
pub const IMPLODE_PRIMARY_BITS: usize = 9;
/// The longest Implode Huffman code, in bits.
pub const IMPLODE_MAX_CODE_LENGTH: usize = 16;
/// The symbols in Implode's literal tree.
pub const IMPLODE_LITERAL_SYMBOLS: usize = 256;
/// The symbols in Implode's length tree.
pub const IMPLODE_LENGTH_SYMBOLS: usize = 64;
/// The symbols in Implode's distance tree.
pub const IMPLODE_DISTANCE_SYMBOLS: usize = 64;
/// The length symbol followed by an extra length byte.
pub const IMPLODE_EXTRA_LENGTH: usize = 63;
/// The bits of an Implode distance below its Huffman-coded part with `Large_Window`; 6 without.
pub const IMPLODE_DISTANCE_BITS_MAX: u64 = 7;

/// A `Reader`'s default window: history plus the output of one step.
pub const READER_WINDOW_SIZE: usize = 64 * 1024;
/// The output a `Reader` keeps for matches, Implode's largest distance.
pub const READER_HISTORY: usize = 8192;
/// The most output one `Reader` step can produce.
pub const READER_STEP_MAX: usize = SHRINK_TABLE_SIZE + 1;
