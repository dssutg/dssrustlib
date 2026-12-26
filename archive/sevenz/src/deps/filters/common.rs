//! Shared filter constants, state, error and option types.

use crate::deps::filters::io;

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

/// The BCJ2 filter's error codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BCJ2_Error {
    /// No error.
    None,
    /// The BCJ2 stream pair is inconsistent or damaged.
    Corrupt_Data,
}

/// Any error a filter can return: a general codec error, a BCJ2 error, or an I/O error from a caller's stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// A general compression error.
    General(General_Error),
    /// A BCJ2-specific error.
    BCJ2(BCJ2_Error),
    /// An I/O stream error.
    IO(io::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::General(err) => return write!(f, "{err:?}"),
            Error::BCJ2(err) => return write!(f, "{err:?}"),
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

/// Returns the configured memory limit, or the default when zero.
pub(crate) fn memory_limit(options: &Options) -> usize {
    if options.max_memory == 0 {
        return COMPRESS_MEMORY_MAX;
    }
    return options.max_memory as usize;
}

/// The instruction set a branch converter handles.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Branch_Arch {
    /// x86 (32-bit) call/jump targets.
    X86 = 0,
    /// PowerPC branch-and-link targets.
    PowerPC = 1,
    /// IA-64 `br.call` targets.
    IA64 = 2,
    /// ARM BL targets.
    ARM = 3,
    /// ARM Thumb BL/BLX targets.
    ARM_Thumb = 4,
    /// SPARC CALL targets.
    SPARC = 5,
    /// ARM64 BL targets.
    ARM64 = 6,
    /// RISC-V call/auipc targets.
    RISCV = 7,
}

impl Branch_Arch {
    ///
    pub fn from_u8(value: u8) -> Option<Branch_Arch> {
        match value {
            0 => return Some(Branch_Arch::X86),
            1 => return Some(Branch_Arch::PowerPC),
            2 => return Some(Branch_Arch::IA64),
            3 => return Some(Branch_Arch::ARM),
            4 => return Some(Branch_Arch::ARM_Thumb),
            5 => return Some(Branch_Arch::SPARC),
            6 => return Some(Branch_Arch::ARM64),
            7 => return Some(Branch_Arch::RISCV),
            _ => return None,
        }
    }
}

/// The alignment of each architecture's first instruction.
pub const BRANCH_ALIGNMENT: [u32; 8] = [1, 4, 16, 4, 2, 4, 4, 2];

/// A branch converter's state between calls; set it up with `branch_init`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Branch_State {
    /// The instruction set being converted.
    pub arch: Branch_Arch,
    /// The stream offset of the next call's first byte.
    pub pc: u32,
    /// The x86 converter's state carried over from the previous call.
    pub x86_mask: u32,
}

impl Default for Branch_Arch {
    fn default() -> Self {
        return Branch_Arch::X86;
    }
}

/// The range of a Delta filter's distance in bytes.
pub const DELTA_DISTANCE_MIN: isize = 1;
/// The range of a Delta filter's distance in bytes.
pub const DELTA_DISTANCE_MAX: isize = 256;

/// A Delta filter's state between calls; set it up with `delta_init`.
#[derive(Clone, Copy, Debug)]
pub struct Delta_State {
    /// The distance in bytes, from `DELTA_DISTANCE_MIN` to `DELTA_DISTANCE_MAX`.
    pub distance: isize,
    /// The last `distance` bytes seen.
    pub history: [u8; DELTA_DISTANCE_MAX as usize],
}

impl Default for Delta_State {
    fn default() -> Self {
        return Delta_State {
            distance: 0,
            history: [0; DELTA_DISTANCE_MAX as usize],
        };
    }
}

/// The default largest relative target the BCJ2 encoder converts.
pub const BCJ2_RELAT_LIMIT_DEFAULT: u32 = 0x0F00_0000;
/// The largest `relat_limit` the BCJ2 encoder accepts.
pub const BCJ2_RELAT_LIMIT_MAX: u32 = 1u32 << 31;

/// The four streams `bcj2_encode` splits its input into.
#[derive(Clone, Debug, Default)]
pub struct Bcj2_Streams {
    /// Input without converted call and jump targets.
    pub main: Vec<u8>,
    /// Converted `E8` call targets as big-endian absolute addresses.
    pub call: Vec<u8>,
    /// Converted `E9` and `0F 8x` jump targets as big-endian absolute addresses.
    pub jump: Vec<u8>,
    /// Range-coded flags saying which calls and jumps were converted.
    pub rc: Vec<u8>,
}

/// The buffer a filter `Reader` or `Writer` allocates when `chunk_size` is 0.
pub const FILTER_CHUNK_SIZE: usize = 64 * 1024;
/// The smallest caller buffer a filter `Reader` or `Writer` accepts.
pub const FILTER_BUFFER_MIN: usize = 16;
/// The most buffer the BCJ2 reader and writer give each side stream.
pub const BCJ2_SIDE_BUFFER_SIZE: usize = 4 * 1024;
/// The smallest caller buffer a `Bcj2_Reader` or `Bcj2_Writer` accepts.
pub const BCJ2_BUFFER_MIN: usize = 64;

/// Whether a stream filter undoes a filter or applies it.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Undo the filter.
    Decode = 0,
    /// Apply the filter.
    Encode = 1,
}

impl Direction {
    /// Converts a raw discriminant, returning `None` for an unknown direction.
    pub fn from_u8(value: u8) -> Option<Direction> {
        match value {
            0 => return Some(Direction::Decode),
            1 => return Some(Direction::Encode),
            _ => return None,
        }
    }
}

/// A branch converter configuration for `Filter`.
#[derive(Clone, Copy, Debug)]
pub struct Branch_Filter {
    /// The instruction set to convert.
    pub arch: Branch_Arch,
    /// The stream offset of the first byte; a multiple of the arch alignment.
    pub start_offset: u32,
}

/// A Delta filter configuration for `Filter`.
#[derive(Clone, Copy, Debug)]
pub struct Delta_Filter {
    /// The distance in bytes, from `DELTA_DISTANCE_MIN` to `DELTA_DISTANCE_MAX`.
    pub distance: isize,
}

/// A byte-swap filter; it is its own inverse.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swap_Filter {
    /// Swap each 2-byte word.
    Swap2 = 0,
    /// Reverse each 4-byte word.
    Swap4 = 1,
}

impl Swap_Filter {
    /// Converts a raw discriminant, returning `None` for an unknown filter.
    pub fn from_u8(value: u8) -> Option<Swap_Filter> {
        match value {
            0 => return Some(Swap_Filter::Swap2),
            1 => return Some(Swap_Filter::Swap4),
            _ => return None,
        }
    }
}

/// A filter a stream `Reader` or `Writer` runs.
#[derive(Clone, Copy, Debug)]
pub enum Filter {
    /// A branch converter.
    Branch(Branch_Filter),
    /// A delta filter.
    Delta(Delta_Filter),
    /// A byte-swap filter.
    Swap(Swap_Filter),
}

/// Constants shared by the branch, delta and swap filters.
pub(crate) const READ_STALLS_MAX: u32 = 100;

/// Reads a little-endian 16-bit integer from `data[i..i+2]`.
pub(crate) fn get_le16(data: &[u8], i: usize) -> u32 {
    return (data[i] as u32) | ((data[i + 1] as u32) << 8);
}

/// Reads a little-endian 32-bit integer from `data[i..i+4]`.
pub(crate) fn get_le32(data: &[u8], i: usize) -> u32 {
    return (data[i] as u32)
        | ((data[i + 1] as u32) << 8)
        | ((data[i + 2] as u32) << 16)
        | ((data[i + 3] as u32) << 24);
}

/// Reads a big-endian 32-bit integer from `data[i..i+4]`.
pub(crate) fn get_be32(data: &[u8], i: usize) -> u32 {
    return ((data[i] as u32) << 24)
        | ((data[i + 1] as u32) << 16)
        | ((data[i + 2] as u32) << 8)
        | (data[i + 3] as u32);
}

/// Writes a little-endian 16-bit integer to `data[i..i+2]`.
pub(crate) fn put_le16(data: &mut [u8], i: usize, value: u32) {
    data[i] = value as u8;
    data[i + 1] = (value >> 8) as u8;
    return;
}

/// Writes a little-endian 32-bit integer to `data[i..i+4]`.
pub(crate) fn put_le32(data: &mut [u8], i: usize, value: u32) {
    data[i] = value as u8;
    data[i + 1] = (value >> 8) as u8;
    data[i + 2] = (value >> 16) as u8;
    data[i + 3] = (value >> 24) as u8;
    return;
}

/// Writes a big-endian 32-bit integer to `data[i..i+4]`.
pub(crate) fn put_be32(data: &mut [u8], i: usize, value: u32) {
    data[i] = (value >> 24) as u8;
    data[i + 1] = (value >> 16) as u8;
    data[i + 2] = (value >> 8) as u8;
    data[i + 3] = value as u8;
    return;
}
