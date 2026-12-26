//! Shared archive types, errors and options for the sevenz crate.

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

/// The largest header a reader decodes, in bytes.
pub const HEADER_SIZE_MAX: i64 = 1 << 30;
/// The largest encoded-header nesting depth.
pub const HEADER_DEPTH_MAX: i32 = 4;
/// The largest self-extracting stub search window, in bytes.
pub const SFX_SEARCH_MAX: i64 = 4 << 20;
/// The attribute flag marking the upper 16 bits as a Unix mode.
pub const UNIX_EXTENSION: u32 = 0x8000;
/// The largest key-derivation power read or written.
pub const AES_POWER_MAX: i32 = 24;
/// The key-derivation power written when `kdf_power` is zero.
pub const AES_POWER_DEFAULT: i32 = 19;
/// The default cap on AES key derivations per reader.
pub const KDF_LIMIT_DEFAULT: i32 = 16;
/// An update at a path with a larger old header rewrites instead of appending.
pub const UPDATE_SAVED_MAX: i64 = 64 << 20;
/// The longest symlink target, in bytes, that 7z reads and writes.
pub const LINK_TARGET_MAX: usize = 4096;
/// The suffix of a path writer's temporary archive.
pub const TEMP_SUFFIX: &str = "-temp";
/// The suffix of a path update's journal file.
pub const JOURNAL_SUFFIX: &str = "-journal";
///
pub const FILE_LOCKS_SUPPORTED: bool = false;

/// Unix file type and permission bits, as stored in `File_Info.unix_mode`.
pub const UNIX_TYPE_MASK: u32 = 0o170000;
/// Unix named-pipe type bits.
pub const UNIX_NAMED_PIPE: u32 = 0o010000;
/// Unix character-device type bits.
pub const UNIX_CHARACTER_DEVICE: u32 = 0o020000;
/// Unix directory type bits.
pub const UNIX_DIRECTORY: u32 = 0o040000;
/// Unix block-device type bits.
pub const UNIX_BLOCK_DEVICE: u32 = 0o060000;
/// Unix regular-file type bits.
pub const UNIX_REGULAR: u32 = 0o100000;
/// Unix symlink type bits.
pub const UNIX_SYMLINK: u32 = 0o120000;
/// Permission bits within `unix_mode`.
pub const UNIX_PERMISSION_MASK: u32 = 0o7777;
/// DOS read-only attribute bit.
pub const DOS_READ_ONLY: u32 = 0x01;
/// DOS directory attribute bit.
pub const DOS_DIRECTORY: u32 = 0x10;
/// DOS archive attribute bit.
pub const DOS_ARCHIVE: u32 = 0x20;
/// Number of leading bytes used to detect an archive format.
pub const DETECT_HEAD_SIZE: usize = 1024;

/// An archive container format.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Format {
    /// No registered format recognized the data.
    #[default]
    Unknown,
    /// A tar archive.
    Tar,
    /// A zip archive.
    Zip,
    /// A 7z archive.
    SevenZ,
}

/// What kind of file system object an archive member is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Entry_Type {
    /// An unknown entry type.
    #[default]
    Unknown,
    /// A regular file.
    Regular,
    /// A directory.
    Directory,
    /// A symbolic link.
    Symlink,
    /// A hard link.
    Hard_Link,
    /// A named pipe.
    Named_Pipe,
    /// A character device.
    Character_Device,
    /// A block device.
    Block_Device,
    /// A 7z anti-item marking a path as deleted.
    Anti,
}

/// A compression method shared by archive formats.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Method {
    /// An unknown or writer-default method.
    #[default]
    Unknown,
    /// Stored without compression.
    Store,
    /// PKZIP Shrink.
    Shrink,
    /// PKZIP Reduce.
    Reduce,
    /// PKZIP Implode.
    Implode,
    /// Deflate.
    Deflate,
    /// Deflate64.
    Deflate64,
    /// bzip2.
    BZip2,
    /// LZMA.
    LZMA,
    /// LZMA2.
    LZMA2,
    /// xz.
    XZ,
    /// PPMd variant H.
    PPMd_H,
    /// PPMd variant I revision 1.
    PPMd_I,
    /// LZ4.
    LZ4,
    /// lzip.
    Lzip,
}

/// A reversible pre-compression filter used by 7z.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    /// Byte-wise delta.
    Delta,
    /// x86 branch converter.
    BCJ_X86,
    /// PowerPC branch converter.
    BCJ_PPC,
    /// IA-64 branch converter.
    BCJ_IA64,
    /// ARM branch converter.
    BCJ_ARM,
    /// ARM Thumb branch converter.
    BCJ_ARMT,
    /// SPARC branch converter.
    BCJ_SPARC,
    /// ARM64 branch converter.
    BCJ_ARM64,
    /// RISC-V branch converter.
    BCJ_RISCV,
    /// x86 four-stream BCJ2 converter.
    BCJ2,
    /// 16-bit byte swap.
    Swap2,
    /// 32-bit byte swap.
    Swap4,
}

/// A bit set of [`Filter`] values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Filters(pub u16);

impl Filters {
    /// An empty filter set.
    pub const NONE: Filters = Filters(0);
    /// Delta filter bit.
    pub const DELTA: Filters = Filters(1 << 0);
    /// x86 BCJ bit.
    pub const BCJ_X86: Filters = Filters(1 << 1);
    /// PowerPC BCJ bit.
    pub const BCJ_PPC: Filters = Filters(1 << 2);
    /// IA-64 BCJ bit.
    pub const BCJ_IA64: Filters = Filters(1 << 3);
    /// ARM BCJ bit.
    pub const BCJ_ARM: Filters = Filters(1 << 4);
    /// ARM Thumb BCJ bit.
    pub const BCJ_ARMT: Filters = Filters(1 << 5);
    /// SPARC BCJ bit.
    pub const BCJ_SPARC: Filters = Filters(1 << 6);
    /// ARM64 BCJ bit.
    pub const BCJ_ARM64: Filters = Filters(1 << 7);
    /// RISC-V BCJ bit.
    pub const BCJ_RISCV: Filters = Filters(1 << 8);
    /// BCJ2 bit.
    pub const BCJ2: Filters = Filters(1 << 9);
    /// Swap2 bit.
    pub const SWAP2: Filters = Filters(1 << 10);
    /// Swap4 bit.
    pub const SWAP4: Filters = Filters(1 << 11);

    /// Returns whether this set contains `filter`.
    pub fn contains(&self, filter: Filter) -> bool {
        let bit: u16;
        match filter {
            Filter::Delta => bit = 1 << 0,
            Filter::BCJ_X86 => bit = 1 << 1,
            Filter::BCJ_PPC => bit = 1 << 2,
            Filter::BCJ_IA64 => bit = 1 << 3,
            Filter::BCJ_ARM => bit = 1 << 4,
            Filter::BCJ_ARMT => bit = 1 << 5,
            Filter::BCJ_SPARC => bit = 1 << 6,
            Filter::BCJ_ARM64 => bit = 1 << 7,
            Filter::BCJ_RISCV => bit = 1 << 8,
            Filter::BCJ2 => bit = 1 << 9,
            Filter::Swap2 => bit = 1 << 10,
            Filter::Swap4 => bit = 1 << 11,
        }
        return self.0 & bit != 0;
    }

    /// Adds `filter` to the set.
    pub fn insert(&mut self, filter: Filter) {
        let bit: u16;
        match filter {
            Filter::Delta => bit = 1 << 0,
            Filter::BCJ_X86 => bit = 1 << 1,
            Filter::BCJ_PPC => bit = 1 << 2,
            Filter::BCJ_IA64 => bit = 1 << 3,
            Filter::BCJ_ARM => bit = 1 << 4,
            Filter::BCJ_ARMT => bit = 1 << 5,
            Filter::BCJ_SPARC => bit = 1 << 6,
            Filter::BCJ_ARM64 => bit = 1 << 7,
            Filter::BCJ_RISCV => bit = 1 << 8,
            Filter::BCJ2 => bit = 1 << 9,
            Filter::Swap2 => bit = 1 << 10,
            Filter::Swap4 => bit = 1 << 11,
        }
        self.0 |= bit;
        return;
    }

    /// Returns the number of filters in the set.
    pub fn count(&self) -> i32 {
        let mut n: i32 = 0;
        let mut bits = self.0;
        while bits != 0 {
            if bits & 1 != 0 {
                n += 1;
            }
            bits >>= 1;
        }
        return n;
    }
}

impl std::ops::BitOr for Filters {
    type Output = Filters;

    fn bitor(self, rhs: Filters) -> Filters {
        return Filters(self.0 | rhs.0);
    }
}

/// Identifies an archive member for extraction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Handle {
    /// The member's index in the reader.
    pub index: i64,
    /// The reader generation that produced the handle.
    pub generation: u32,
}

/// A point in time, stored as Unix nanoseconds since 1970.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Time {
    /// Nanoseconds since the Unix epoch; zero is the empty timestamp.
    pub unix_ns: i128,
}

impl Time {
    /// The empty timestamp.
    pub const ZERO: Time = Time { unix_ns: 0 };

    /// Builds a timestamp from Unix seconds and nanoseconds.
    pub fn unix(seconds: i64, nanoseconds: i64) -> Time {
        return Time {
            unix_ns: seconds as i128 * 1_000_000_000i128 + nanoseconds as i128,
        };
    }

    /// Returns the timestamp's whole Unix seconds.
    pub fn to_unix_seconds(&self) -> i64 {
        return self.unix_ns.div_euclid(1_000_000_000i128) as i64;
    }
}

/// A member's metadata, as iteration, lookup and writing use it.
#[derive(Clone, Debug, Default)]
pub struct File_Info {
    /// The member's UTF-8 path without leading `./` or trailing `/`.
    pub path: String,
    /// The stored path bytes (UTF-16LE for 7z).
    pub raw_path: Vec<u8>,
    /// The symlink target; 7z stores it as member data.
    pub link_target: String,
    /// The member's comment, if any.
    pub comment: String,
    /// The file system object type.
    pub r#type: Entry_Type,
    /// Uncompressed size, or -1 for an unknown-size writer input.
    pub size: i64,
    /// Stored size, or -1 when unknown (solid folders).
    pub compressed_size: i64,
    /// Compression method.
    pub method: Method,
    /// The format-specific method identifier.
    pub method_id: u64,
    /// Filters applied before compression.
    pub filters: Filters,
    /// Whether the member is encrypted.
    pub encrypted: bool,
    /// Whether this package can read the member.
    pub supported: bool,
    /// Whether extra metadata is present.
    pub extended_metadata: bool,
    /// The member's CRC-32, if stored.
    pub crc32: Option<u32>,
    /// Unix type and permission mode bits.
    pub unix_mode: u32,
    /// DOS attribute bits.
    pub dos_attributes: u32,
    /// Unix user id.
    pub uid: i64,
    /// Unix group id.
    pub gid: i64,
    /// User name.
    pub user: String,
    /// Group name.
    pub group: String,
    /// Device major/minor numbers.
    pub device: [u32; 2],
    /// Last modification time.
    pub modification_time: Time,
    /// Creation time.
    pub creation_time: Time,
    /// Last access time.
    pub access_time: Time,
    /// Handle identifying the member for extraction.
    pub handle: Handle,
}

/// Summary information about an opened archive.
#[derive(Clone, Debug, Default)]
pub struct Archive_Info {
    /// The archive format.
    pub format: Format,
    /// Number of members.
    pub member_count: i64,
    /// Archive comment or volume label.
    pub comment: String,
    /// The method all folders share, or `Unknown`.
    pub compression: Method,
}

/// Options for reading encrypted members and limiting key derivation.
#[derive(Clone, Debug, Default)]
pub struct Read_Options {
    /// Default password for encrypted members and headers.
    pub password: String,
    /// Maximum AES key derivations; zero means [`KDF_LIMIT_DEFAULT`].
    pub max_key_derivations: i32,
}

/// A patched byte range used by an in-progress update journal.
#[derive(Clone, Debug, Default)]
pub struct Range {
    /// Offset in the archive file.
    pub offset: i64,
    /// The saved bytes at `offset`.
    pub data: Vec<u8>,
}

/// Errors shared by all archive formats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum General_Error {
    /// No error.
    None,
    /// No registered format recognized the data.
    Unknown_Format,
    /// The stream cannot seek or report its size.
    Not_Seekable,
    /// A compression, filter or encryption method is unsupported.
    Unsupported_Method,
    /// An entry type is unsupported.
    Unsupported_Entry,
    /// The member is encrypted and no password was given.
    Encrypted,
    /// The password check failed.
    Wrong_Password,
    /// A MAC or authentication check failed.
    Authentication_Failed,
    /// A path is unsafe.
    Unsafe_Path,
    /// No member or handle was found.
    Not_Found,
    /// A path already exists.
    Exists,
    /// An entry type was skipped during extraction.
    Skipped_Entry_Type,
    /// Options are out of range or conflict.
    Incompatible_Options,
    /// The iterator is not on a member.
    No_Current_Member,
    /// A size, ratio, link or key-derivation limit was exceeded.
    Limit_Exceeded,
    /// Another process holds the archive's lock.
    Busy,
}

/// 7z-specific error codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SevenZ_Error {
    /// No error.
    None,
    /// No 7z signature header was found.
    Invalid_Signature,
    /// The major version is unsupported.
    Unsupported_Version,
    /// A start or next header CRC-32 did not match.
    Header_CRC_Mismatch,
    /// The header is malformed.
    Invalid_Header,
    /// The header exceeds its size or memory limit.
    Header_Too_Large,
    /// Encoded headers nest too deeply.
    Header_Too_Deep,
    /// A folder's coders, bindings or streams are malformed.
    Invalid_Folder,
    /// The archive ends inside a header or packed stream.
    Truncated,
    /// A packed or unpacked size does not match.
    Size_Mismatch,
    /// Extracted data CRC-32 did not match.
    CRC_Mismatch,
    /// A member name cannot be written.
    Invalid_Name,
}

/// General compression errors exposed by codec calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compress_General_Error {
    /// No error.
    None,
    /// A referenced file was not found.
    File_Not_Found,
    /// A file could not be opened.
    Cannot_Open_File,
    /// A file was too short.
    File_Too_Short,
    /// The input stream ended before the codec could finish.
    Stream_Too_Short,
    /// The output would exceed the configured limit.
    Output_Too_Short,
    /// The output size differs from the declared size.
    Size_Mismatch,
    /// An unknown compression method was named.
    Unknown_Compression_Method,
    /// A checksum did not match.
    Checksum_Failed,
    /// An option is out of range or conflicts.
    Incompatible_Options,
    /// The requested operation is not implemented.
    Unimplemented,
    /// A progress callback canceled the operation.
    Canceled,
    /// An allocation failed.
    Allocation_Failed,
    /// Working memory would exceed the configured limit.
    Memory_Limit_Exceeded,
}

/// BCJ2 filter error codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BCJ2_Error {
    /// No error.
    None,
    /// The BCJ2 stream pair is inconsistent or damaged.
    Corrupt_Data,
}

/// Errors produced by compression codecs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compress_Error {
    /// A general compression error.
    General(Compress_General_Error),
    /// A BCJ2-specific error.
    BCJ2(BCJ2_Error),
}

/// I/O error codes used by streams.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Io_Error {
    /// End of stream.
    EOF,
    /// End of input inside a fixed-size read.
    Unexpected_EOF,
    /// A buffer was shorter than required.
    Short_Buffer,
    /// A write reported a short count.
    Short_Write,
    /// A buffer is full.
    Buffer_Full,
    /// The stream is closed.
    Closed,
    /// Repeated reads made no progress.
    No_Progress,
    /// The stream does not support the operation.
    Unsupported,
    /// An invalid seek target.
    Invalid_Offset,
    /// An invalid seek origin.
    Invalid_Whence,
    /// An invalid unread count.
    Invalid_Unread,
    /// A read returned a negative count.
    Negative_Read,
    /// A write returned a negative count.
    Negative_Write,
    /// A count was negative.
    Negative_Count,
    /// An invalid write count.
    Invalid_Write,
    /// The stream does not expose a size.
    No_Size,
    /// Permission was denied.
    Permission_Denied,
    /// An unclassified error.
    Unknown,
}

/// Operating-system errors exposed at path boundaries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os_Error {
    /// The path does not exist.
    Not_Exist,
    /// The path already exists.
    Already_Exists,
    /// Permission was denied.
    Permission_Denied,
    /// Another operating-system error.
    Other,
}

/// Any error returned by this crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// An archive-common error.
    General(General_Error),
    /// A 7z-format error.
    SevenZ(SevenZ_Error),
    /// A compression codec error.
    Compress(Compress_Error),
    /// An I/O error.
    Io(Io_Error),
    /// An OS path error.
    Os(Os_Error),
}

impl Error {
    /// Builds a general codec error.
    pub fn compress(err: Compress_General_Error) -> Error {
        return Error::Compress(Compress_Error::General(err));
    }

    /// Builds a BCJ2 codec error.
    pub fn bcj2(err: BCJ2_Error) -> Error {
        return Error::Compress(Compress_Error::BCJ2(err));
    }

    /// Returns whether this error is EOF (directly or through a codec).
    pub fn is_eof(&self) -> bool {
        match self {
            Error::Io(err) => return *err == Io_Error::EOF,
            Error::General(_) => return false,
            Error::SevenZ(_) => return false,
            Error::Compress(_) => return false,
            Error::Os(_) => return false,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::General(err) => return write!(f, "{err:?}"),
            Error::SevenZ(err) => return write!(f, "{err:?}"),
            Error::Compress(err) => return write!(f, "{err:?}"),
            Error::Io(err) => return write!(f, "{err:?}"),
            Error::Os(err) => return write!(f, "{err:?}"),
        }
    }
}

impl std::error::Error for Error {}

impl PartialEq<General_Error> for Error {
    fn eq(&self, other: &General_Error) -> bool {
        match self {
            Error::General(inner) => return inner == other,
            Error::SevenZ(_) => return false,
            Error::Compress(_) => return false,
            Error::Io(_) => return false,
            Error::Os(_) => return false,
        }
    }
}

impl PartialEq<SevenZ_Error> for Error {
    fn eq(&self, other: &SevenZ_Error) -> bool {
        match self {
            Error::General(_) => return false,
            Error::SevenZ(inner) => return inner == other,
            Error::Compress(_) => return false,
            Error::Io(_) => return false,
            Error::Os(_) => return false,
        }
    }
}

impl PartialEq<Compress_Error> for Error {
    fn eq(&self, other: &Compress_Error) -> bool {
        match self {
            Error::General(_) => return false,
            Error::SevenZ(_) => return false,
            Error::Compress(inner) => return inner == other,
            Error::Io(_) => return false,
            Error::Os(_) => return false,
        }
    }
}

impl PartialEq<Io_Error> for Error {
    fn eq(&self, other: &Io_Error) -> bool {
        match self {
            Error::General(_) => return false,
            Error::SevenZ(_) => return false,
            Error::Compress(_) => return false,
            Error::Io(inner) => return inner == other,
            Error::Os(_) => return false,
        }
    }
}

/// One progress report.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    /// Bytes read so far.
    pub bytes_in: i64,
    /// Bytes written so far.
    pub bytes_out: i64,
    /// Expected total input, or -1 if unknown.
    pub total_in: i64,
    /// Expected total output, or -1 if unknown.
    pub total_out: i64,
    /// Member path.
    pub member: String,
    /// Member index.
    pub member_index: i64,
    /// Member count.
    pub member_count: i64,
    /// Archive bytes read so far.
    pub archive_in: i64,
    /// Archive total bytes, or -1 if unknown.
    pub archive_total_in: i64,
}

/// Progress callback boundary trait; returning `true` cancels the operation.
pub trait Progress_Sink {
    /// Receives one progress update; returns `true` to cancel.
    fn progress(&mut self, progress: &Progress) -> bool;
}

/// Per-call codec limits and progress reporting.
#[derive(Clone, Default)]
pub struct Compress_Options {
    /// In-memory output cap; zero means the default maximum.
    pub max_output_size: i64,
    /// Working-memory cap; zero means the default maximum.
    pub max_memory: i64,
    /// Streaming chunk size, or writer buffer size.
    pub chunk_size: i64,
    /// Optional caller-owned scratch buffer.
    pub buffer: Option<Vec<u8>>,
    /// Optional progress callback.
    pub progress: Option<Rc<RefCell<dyn Progress_Sink>>>,
    /// Bytes between in-memory progress reports.
    pub progress_interval: i64,
}

impl fmt::Debug for Compress_Options {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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

/// A filter applied before compression.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Filter_Choice {
    /// Pick from the data; x86 code may get BCJ2.
    #[default]
    Auto = 0,
    /// No filter.
    None = 1,
    /// Byte-wise delta.
    Delta = 2,
    /// x86 branch converter.
    BCJ_X86 = 3,
    /// PowerPC branch converter.
    BCJ_PPC = 4,
    /// IA-64 branch converter.
    BCJ_IA64 = 5,
    /// ARM branch converter.
    BCJ_ARM = 6,
    /// ARM Thumb branch converter.
    BCJ_ARMT = 7,
    /// SPARC branch converter.
    BCJ_SPARC = 8,
    /// ARM64 branch converter.
    BCJ_ARM64 = 9,
    /// RISC-V branch converter.
    BCJ_RISCV = 10,
    /// x86 BCJ2 with four streams.
    BCJ2 = 11,
    /// 16-bit byte swap.
    Swap2 = 12,
    /// 32-bit byte swap.
    Swap4 = 13,
}

impl Filter_Choice {
    /// Converts a raw discriminant to a filter choice, returning `None` if unknown.
    pub fn from_u8(value: u8) -> Option<Filter_Choice> {
        match value {
            0 => return Some(Filter_Choice::Auto),
            1 => return Some(Filter_Choice::None),
            2 => return Some(Filter_Choice::Delta),
            3 => return Some(Filter_Choice::BCJ_X86),
            4 => return Some(Filter_Choice::BCJ_PPC),
            5 => return Some(Filter_Choice::BCJ_IA64),
            6 => return Some(Filter_Choice::BCJ_ARM),
            7 => return Some(Filter_Choice::BCJ_ARMT),
            8 => return Some(Filter_Choice::BCJ_SPARC),
            9 => return Some(Filter_Choice::BCJ_ARM64),
            10 => return Some(Filter_Choice::BCJ_RISCV),
            11 => return Some(Filter_Choice::BCJ2),
            12 => return Some(Filter_Choice::Swap2),
            13 => return Some(Filter_Choice::Swap4),
            _ => return None,
        }
    }
}

/// How a solid directory write orders files after grouping by filter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Solid_Order {
    /// Order by path.
    #[default]
    Name,
    /// Order by extension kind, then by path.
    Extension,
}

use crate::deps::lzma::common::{Options as Lzma_Options, Properties as Lzma_Properties};
use crate::deps::ppmd::common::Properties as Ppmd_Properties;

/// A member's record in the archive header.
#[derive(Clone, Debug, Default)]
pub struct Entry {
    /// The member path converted to UTF-8.
    pub path: String,
    /// The exact decoded path bytes.
    pub path_bytes: Vec<u8>,
    /// The stored path's UTF-16LE bytes without the terminator.
    pub raw_path: Vec<u8>,
    /// The raw stored path bytes after clean-up? Kept in `path`.
    pub size: i64,
    /// The member data's CRC-32, if stored.
    pub crc: Option<u32>,
    /// The folder holding the member's data, or -1 without a stream.
    pub folder: i64,
    /// Where the member starts in its folder's decoded output.
    pub folder_offset: i64,
    /// Whether the member has data.
    pub has_stream: bool,
    /// Whether the member is a directory.
    pub is_directory: bool,
    /// Whether the member is an anti-item.
    pub is_anti: bool,
    /// DOS attributes or Unix mode extension.
    pub attributes: Option<u32>,
    /// Creation time in Windows FILETIME units.
    pub creation_time: Option<u64>,
    /// Last access time in Windows FILETIME units.
    pub access_time: Option<u64>,
    /// Modification time in Windows FILETIME units.
    pub modification_time: Option<u64>,
    /// Start position read from the header but not used.
    pub start_position: Option<u64>,
}

/// A regular file's data for writing.
pub enum Entry_Data<'a> {
    /// No data (directories, symlinks and empty entries).
    None,
    /// A byte slice.
    Bytes(&'a [u8]),
    /// A reader of unknown or known length.
    Reader(&'a mut dyn crate::io::Stream),
}

/// One member's settings overriding the writer defaults.
#[derive(Clone, Debug, Default)]
pub struct Entry_Options {
    /// Compression method; `Unknown` uses the writer's.
    pub method: Method,
    /// Compression level; `None` uses the method default or writer default.
    pub level: Option<i32>,
    /// Filter choice; `Auto` uses the writer's filter and distance.
    pub filter: Filter_Choice,
    /// Delta distance (1 to 256; zero means 1).
    pub delta_distance: i32,
    /// LZMA/LZMA2 settings overriding the level.
    pub lzma: Option<Lzma_Options>,
    /// PPMd settings overriding the level (variant H).
    pub ppmd: Option<Ppmd_Properties>,
    /// Member password; `None` uses the writer's, `Some("")` disables it.
    pub password: Option<String>,
    /// Whether to replace an existing member during an update.
    pub replace: bool,
}

/// A writer's settings.
#[derive(Clone, Debug)]
pub struct Writer_Options {
    /// Compression method; `Unknown` means LZMA2.
    pub method: Method,
    /// Compression level; `None` uses the method default.
    pub level: Option<i32>,
    /// Filter before compression.
    pub filter: Filter_Choice,
    /// Delta distance (1 to 256; zero means 1).
    pub delta_distance: i32,
    /// LZMA/LZMA2 settings overriding the level.
    pub lzma: Option<Lzma_Options>,
    /// PPMd settings overriding the level.
    pub ppmd: Option<Ppmd_Properties>,
    /// Compress grouped members in solid blocks.
    pub solid: bool,
    /// Maximum solid block uncompressed bytes; zero picks a default.
    pub solid_size: i64,
    /// Maximum members per solid block; zero means unlimited.
    pub solid_files: i32,
    /// How solid directory files are ordered.
    pub solid_order: Solid_Order,
    /// Store creation times.
    pub creation_time: bool,
    /// Store access times.
    pub access_time: bool,
    /// Leave the header uncompressed when not encrypted.
    pub plain_header: bool,
    /// Write reproducible archives.
    pub deterministic: bool,
    /// AES-256 password for members and the header.
    pub password: String,
    /// Key-derivation power; zero means `AES_POWER_DEFAULT`.
    pub kdf_power: i32,
    /// Keep the header's paths readable when encrypted.
    pub unencrypted_header: bool,
    /// Skip syncing writes.
    pub no_sync: bool,
    /// Limits and progress callback for encoders.
    pub options: Compress_Options,
}

impl Default for Writer_Options {
    fn default() -> Self {
        return Writer_Options {
            method: Method::Unknown,
            level: None,
            filter: Filter_Choice::Auto,
            delta_distance: 0,
            lzma: None,
            ppmd: None,
            solid: false,
            solid_size: 0,
            solid_files: 0,
            solid_order: Solid_Order::Name,
            creation_time: false,
            access_time: false,
            plain_header: false,
            deterministic: false,
            password: String::new(),
            kdf_power: 0,
            unencrypted_header: false,
            no_sync: false,
            options: Compress_Options::default(),
        };
    }
}

/// A member for `find`, carrying its info and handle.
pub type Find_Result = (File_Info, Option<Error>);

/// A view of a member returned by iteration.
pub type Iterate_Result = (File_Info, i64);

pub use crate::deps::lzma::common::{
    Options as SevenZ_Lzma_Options, Properties as SevenZ_Lzma_Properties,
};
pub use crate::deps::ppmd::common::Properties as SevenZ_Ppmd_Properties;

// Keep the aliases used above visible in docs.
/// Alias of the inlined LZMA options type used by writer options.
pub type Lzma_Option_Type = Lzma_Options;
/// Alias of the inlined LZMA properties type used by writer options.
pub type Lzma_Property_Type = Lzma_Properties;
/// Alias of the inlined PPMd properties type used by writer options.
pub type Ppmd_Property_Type = Ppmd_Properties;
