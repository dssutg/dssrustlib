//! Shared types, constants, `Context`, and option helpers for the PPMd model and range coders.

use crate::ppmd_codec::io;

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

/// The errors PPMd returns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PPMd_Error {
    /// No error.
    None,
    /// PPMd properties are out of range or the wrong variant.
    Invalid_Properties,
    /// The compressed range-coded data is damaged.
    Corrupt_Data,
    /// Var.I restore method 2 (freeze) is not supported.
    Unsupported_Restore_Method,
}

/// Any error PPMd can return.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// A general compression error.
    General(General_Error),
    /// A PPMd codec error.
    PPMd(PPMd_Error),
    /// An I/O stream error.
    IO(io::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::General(err) => return write!(f, "{err:?}"),
            Error::PPMd(err) => return write!(f, "{err:?}"),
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

/// Model order minimum.
pub const ORDER_MIN: u8 = 2;
/// Maximum model order for var.H.
pub const H_ORDER_MAX: u8 = 64;
/// Maximum model order for var.I.
pub const I_ORDER_MAX: u8 = 16;
/// Minimum model memory size in bytes.
pub const MEM_SIZE_MIN: u32 = 1 << 11;
/// Maximum model memory size in bytes.
pub const MEM_SIZE_MAX: u32 = 0xFFFF_FFFF - 12 * 3;
/// Smallest memory size `.Cut_Off` accepts.
pub const CUT_OFF_MEM_SIZE_MIN: u32 = (1 + 256 / 2) * 12 * 4 / 3;
/// The size of 7z's properties: order, then the memory size as little-endian u32.
pub const PROPERTIES_7Z_SIZE: usize = 5;
/// The size of zip's properties: a little-endian u16.
pub const PROPERTIES_ZIP_SIZE: usize = 2;
/// The largest model memory size zip's properties hold.
pub const ZIP_MEM_SIZE_MAX: u32 = 256 << 20;
/// The default output buffer of `decompress_to_writer` and the `Writer`.
pub const CHUNK_SIZE: usize = 256 * 1024;
/// The largest model memory this package allocates.
#[cfg(target_pointer_width = "64")]
pub const MEMORY_MAX: usize = MEM_SIZE_MAX as usize;
/// The largest model memory this package allocates.
#[cfg(not(target_pointer_width = "64"))]
pub const MEMORY_MAX: usize = 1 << 29;

/// The PPMd variant: H as stored in 7z, I rev.1 as stored in zip.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    /// PPMd var.H, used by 7z.
    H = 0,
    /// PPMd var.I rev.1, used by zip method 98.
    I = 1,
}

/// What var.I does when the model's memory is full; var.H always restarts.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Restore_Method {
    /// Starts a new model.
    Restart = 0,
    /// Prunes the model, or restarts it while less than half memory is in use.
    Cut_Off = 1,
    /// Stops updating the model; not supported.
    Freeze = 2,
}

impl Restore_Method {
    /// Converts a raw discriminant, returning `None` outside 0..=2.
    pub fn from_u8(value: u8) -> Option<Restore_Method> {
        match value {
            0 => return Some(Restore_Method::Restart),
            1 => return Some(Restore_Method::Cut_Off),
            2 => return Some(Restore_Method::Freeze),
            _ => return None,
        }
    }
}

/// A PPMd stream's parameters; encoder and decoder must use the same ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Properties {
    /// The variant.
    pub variant: Variant,
    /// The model order, `ORDER_MIN` up to `H_ORDER_MAX` or `I_ORDER_MAX`.
    pub order: u8,
    /// The model's memory in bytes, `MEM_SIZE_MIN` to `MEM_SIZE_MAX`.
    pub mem_size: u32,
    /// `.Restart` for var.H.
    pub restore: Restore_Method,
}

impl Default for Properties {
    fn default() -> Self {
        return Properties {
            variant: Variant::H,
            order: 0,
            mem_size: 0,
            restore: Restore_Method::Restart,
        };
    }
}

/// The compression levels `level_properties` maps to model order and memory size; other values are clamped to 0 to 9.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// Level 0.
    Level_0 = 0,
    /// Level 1.
    Level_1 = 1,
    /// Level 2.
    Level_2 = 2,
    /// Level 3.
    Level_3 = 3,
    /// Level 4.
    Level_4 = 4,
    /// Level 5.
    Level_5 = 5,
    /// Level 6.
    Level_6 = 6,
    /// Level 7.
    Level_7 = 7,
    /// Level 8.
    Level_8 = 8,
    /// Level 9.
    Level_9 = 9,
}

impl Level {
    /// Fastest: level 0.
    pub const Fastest: Level = Level::Level_0;
    /// Default: level 5.
    pub const Default: Level = Level::Level_5;
    /// Best: level 9.
    pub const Best: Level = Level::Level_9;

    /// Converts a raw level value, returning `None` outside 0..=9.
    pub fn from_i32(value: i32) -> Option<Level> {
        match value {
            0 => return Some(Level::Level_0),
            1 => return Some(Level::Level_1),
            2 => return Some(Level::Level_2),
            3 => return Some(Level::Level_3),
            4 => return Some(Level::Level_4),
            5 => return Some(Level::Level_5),
            6 => return Some(Level::Level_6),
            7 => return Some(Level::Level_7),
            8 => return Some(Level::Level_8),
            9 => return Some(Level::Level_9),
            _ => return None,
        }
    }
}

/// The input buffer size a stream `Context` allocates.
pub const CONTEXT_WINDOW_SIZE: usize = 64 * 1024;
/// Bytes of already-read history a stream `Context` keeps for `rewind`.
pub const CONTEXT_HISTORY: usize = 16;
const READ_STALLS_MAX: u32 = 100;

pub(crate) enum Input_State<'a> {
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
    pub(crate) input: Input_State<'a>,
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

impl<'a> Input_State<'a> {
    /// Whether this context was initialized with the full input in memory.
    pub fn is_memory_context(&self) -> bool {
        match self {
            Input_State::Memory { .. } => return true,
            Input_State::Stream { .. } => return false,
        }
    }

    /// Returns the currently unread bytes.
    pub fn window(&self) -> &[u8] {
        match self {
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
        match self {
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
        match self {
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
        match self {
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
        match self {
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
        return self.input.is_memory_context();
    }

    /// Returns the currently unread bytes.
    pub fn window(&self) -> &[u8] {
        return self.input.window();
    }

    /// Returns the number of currently unread bytes.
    pub fn window_len(&self) -> usize {
        return self.input.window_len();
    }

    /// Consumes `n` bytes from the current window.
    pub fn consume(&mut self, n: usize) {
        self.input.consume(n);
        return;
    }

    /// Steps back over bytes already read, returning `false` if fewer than `n` bytes are available in the current history.
    pub fn rewind(&mut self, n: usize) -> bool {
        return self.input.rewind(n);
    }

    /// Makes at least `need` bytes available in the window, reading from the stream when necessary.
    pub fn refill_window(&mut self, need: usize) -> Result<(), io::Error> {
        return self.input.refill_window(need);
    }

    /// Reads `buf.len()` bytes, returning `.Short_Buffer` when the input runs out first.
    pub fn read_slice(&mut self, buf: &mut [u8]) -> Result<(), io::Error> {
        return self.input.read_slice(buf);
    }

    /// Returns how many input bytes remain, or `.Unsupported` if the stream cannot report its size.
    pub fn size(&mut self) -> Result<i64, io::Error> {
        return self.input.size();
    }

    /// Returns the remaining input size, or -1 if unknown.
    pub fn input_size(&mut self) -> isize {
        return self.input.input_size();
    }
}

/// The output reservation helper for PPMd output buffers.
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

const LEVEL_ORDER_H: [u8; 10] = [3, 4, 4, 5, 5, 6, 8, 16, 24, 32];

/// Returns the properties for a compression level.
/// Level `l` takes `1 << (19 + l)` bytes of memory, at least 1 MiB for var.I. var.H's order rises from 3 to 32, var.I's is `3 + l` and restores with `.Cut_Off` from level 7. `input_size` (or -1 if unknown) shrinks the memory to the power of two at or above 16 times it, at least 64 KiB or 1 MiB for var.I.
pub fn level_properties(variant: Variant, level: Level, input_size: isize) -> Properties {
    let mut l = level as i32;
    if l < 0 {
        l = 0;
    }
    if l > 9 {
        l = 9;
    }
    let idx = l as usize;
    let mut props = Properties::default();
    props.variant = variant;
    props.mem_size = 1u32 << (19 + idx);
    if variant == Variant::H {
        props.order = LEVEL_ORDER_H[idx];
    } else {
        props.order = (3 + idx) as u8;
        if l >= 7 {
            props.restore = Restore_Method::Cut_Off;
        } else {
            props.restore = Restore_Method::Restart;
        }
        if props.mem_size < (1 << 20) {
            props.mem_size = 1 << 20;
        }
    }
    if input_size >= 0 {
        let mut reduced: u64 = 1 << 16;
        let target = 16u64.saturating_mul(input_size as u64);
        while reduced < target && reduced < props.mem_size as u64 {
            reduced <<= 1;
        }
        if variant == Variant::I && reduced < (1 << 20) {
            reduced = 1 << 20;
        }
        if reduced < props.mem_size as u64 {
            props.mem_size = reduced as u32;
        }
    }
    return props;
}

pub(crate) fn check_properties(props: Properties) -> Result<(), Error> {
    let order_max = if props.variant == Variant::H {
        H_ORDER_MAX
    } else {
        I_ORDER_MAX
    };
    if props.order < ORDER_MIN || props.order > order_max {
        return Err(Error::PPMd(PPMd_Error::Invalid_Properties));
    }
    if props.mem_size < MEM_SIZE_MIN || props.mem_size > MEM_SIZE_MAX {
        return Err(Error::PPMd(PPMd_Error::Invalid_Properties));
    }
    if props.variant == Variant::H {
        if props.restore == Restore_Method::Restart {
            return Ok(());
        }
        return Err(Error::PPMd(PPMd_Error::Invalid_Properties));
    }
    match props.restore {
        Restore_Method::Restart => {}
        Restore_Method::Cut_Off => {
            if props.mem_size < CUT_OFF_MEM_SIZE_MIN {
                return Err(Error::PPMd(PPMd_Error::Invalid_Properties));
            }
        }
        Restore_Method::Freeze => {
            return Err(Error::PPMd(PPMd_Error::Unsupported_Restore_Method));
        }
    }
    return Ok(());
}

/// Reads 7z's PPMd properties (order and little-endian u32 memory size).
pub fn decode_properties_7z(data: &[u8]) -> Result<Properties, Error> {
    if data.len() < PROPERTIES_7Z_SIZE {
        return Err(Error::PPMd(PPMd_Error::Invalid_Properties));
    }
    let mut props = Properties::default();
    props.variant = Variant::H;
    props.order = data[0];
    props.mem_size = (data[1] as u32)
        | ((data[2] as u32) << 8)
        | ((data[3] as u32) << 16)
        | ((data[4] as u32) << 24);
    match check_properties(props) {
        Ok(()) => return Ok(props),
        Err(err) => return Err(err),
    }
}

/// Writes PPMd properties as 7z stores them. Only var.H properties encode.
pub fn encode_properties_7z(props: Properties) -> Result<[u8; PROPERTIES_7Z_SIZE], Error> {
    if props.variant != Variant::H {
        return Err(Error::PPMd(PPMd_Error::Invalid_Properties));
    }
    match check_properties(props) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let mut data = [0u8; PROPERTIES_7Z_SIZE];
    data[0] = props.order;
    let mut i: usize = 0;
    while i < 4 {
        data[1 + i] = (props.mem_size >> (8 * i as u32)) as u8;
        i += 1;
    }
    return Ok(data);
}

/// Reads zip's PPMd properties, the first two bytes of a method 98 entry.
pub fn decode_properties_zip(data: &[u8]) -> Result<Properties, Error> {
    if data.len() < PROPERTIES_ZIP_SIZE {
        return Err(Error::PPMd(PPMd_Error::Invalid_Properties));
    }
    let w = (data[0] as u32) | ((data[1] as u32) << 8);
    let mut props = Properties::default();
    props.variant = Variant::I;
    props.order = (w & 0xF) as u8 + 1;
    props.mem_size = ((((w >> 4) & 0xFF) + 1) << 20) as u32;
    if (w >> 12) > Restore_Method::Freeze as u32 {
        return Err(Error::PPMd(PPMd_Error::Invalid_Properties));
    }
    match Restore_Method::from_u8((w >> 12) as u8) {
        Some(restore) => {
            props.restore = restore;
        }
        None => return Err(Error::PPMd(PPMd_Error::Invalid_Properties)),
    }
    match check_properties(props) {
        Ok(()) => return Ok(props),
        Err(err) => return Err(err),
    }
}

/// Writes PPMd properties as zip stores them ahead of the compressed data.
pub fn encode_properties_zip(props: Properties) -> Result<[u8; PROPERTIES_ZIP_SIZE], Error> {
    match check_properties(props) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    if props.variant != Variant::I
        || (props.mem_size & ((1 << 20) - 1)) != 0
        || props.mem_size > ZIP_MEM_SIZE_MAX
    {
        return Err(Error::PPMd(PPMd_Error::Invalid_Properties));
    }
    let w = ((props.order - 1) as u32)
        | ((((props.mem_size >> 20) - 1) as u32) << 4)
        | ((props.restore as u32) << 12);
    let mut data = [0u8; PROPERTIES_ZIP_SIZE];
    data[0] = w as u8;
    data[1] = (w >> 8) as u8;
    return Ok(data);
}
