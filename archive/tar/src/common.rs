//! Public types, metadata and time helpers for the tar package.

use crate::error::General_Error;
use std::sync::Arc;

/// Tar block size in bytes.
pub const BLOCK_SIZE: usize = 512;
/// Most bytes of pax records, long names and sparse maps one member may carry.
pub const HEADER_RECORD_MAX: usize = 1 << 20;
/// Unix type mask.
pub const UNIX_TYPE_MASK: u32 = 0o170000;
/// Unix named pipe type.
pub const UNIX_NAMED_PIPE: u32 = 0o010000;
/// Unix character device type.
pub const UNIX_CHARACTER_DEVICE: u32 = 0o020000;
/// Unix directory type.
pub const UNIX_DIRECTORY: u32 = 0o040000;
/// Unix block device type.
pub const UNIX_BLOCK_DEVICE: u32 = 0o060000;
/// Unix regular file type.
pub const UNIX_REGULAR: u32 = 0o100000;
/// Unix symlink type.
pub const UNIX_SYMLINK: u32 = 0o120000;
/// Unix permission mask.
pub const UNIX_PERMISSION_MASK: u32 = 0o7777;
/// DOS read-only attribute.
pub const DOS_READ_ONLY: u32 = 0x01;
/// DOS directory attribute.
pub const DOS_DIRECTORY: u32 = 0x10;
/// DOS archive attribute.
pub const DOS_ARCHIVE: u32 = 0x20;

/// Archive format tag.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Format {
    /// Unknown format.
    #[default]
    Unknown,
    /// Tar.
    Tar,
    /// Zip.
    Zip,
    /// 7z.
    SevenZ,
}

/// What kind of filesystem object a member is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Entry_Type {
    /// A type this package doesn't know.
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
    /// A 7z anti-item.
    Anti,
}

/// A compression method, named the same across archive formats.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Method {
    /// Unknown or format default.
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
    /// Deflate (gzip framing for tar).
    Deflate,
    /// Deflate64.
    Deflate64,
    /// BZip2.
    BZip2,
    /// LZMA.
    LZMA,
    /// LZMA2.
    LZMA2,
    /// XZ.
    XZ,
    /// PPMd variant H.
    PPMd_H,
    /// PPMd variant I revision 1.
    PPMd_I,
    /// LZ4.
    LZ4,
    /// Lzip.
    Lzip,
}

/// Identifies a member for extract functions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Handle {
    /// Member index in storage order.
    pub index: i32,
    /// Reader generation for stale-handle checks.
    pub generation: u32,
}

/// A member's metadata.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct File_Info {
    /// Path in UTF-8, without a leading `./` or trailing `/`.
    pub path: String,
    /// Path bytes as stored.
    pub raw_path: Vec<u8>,
    /// Link target.
    pub link_target: String,
    /// Member comment.
    pub comment: String,
    /// Filesystem object kind.
    pub r#type: Entry_Type,
    /// Uncompressed size; writers accept -1 for unknown-size readers.
    pub size: i64,
    /// Stored size, or -1 if unknown.
    pub compressed_size: i64,
    /// Compression method.
    pub method: Method,
    /// Format-specific method number.
    pub method_id: u64,
    /// Filters (7z).
    pub filters: u32,
    /// Whether the member is encrypted.
    pub encrypted: bool,
    /// Whether this package can read the member.
    pub supported: bool,
    /// Whether the member has extra metadata (pax records or comment).
    pub extended_metadata: bool,
    /// Stored CRC-32, if any.
    pub crc32: Option<u32>,
    /// Unix mode bits.
    pub unix_mode: u32,
    /// DOS attributes.
    pub dos_attributes: u32,
    /// User id.
    pub uid: i64,
    /// Group id.
    pub gid: i64,
    /// User name.
    pub user: String,
    /// Group name.
    pub group: String,
    /// Device major and minor numbers.
    pub device: [u32; 2],
    /// Modification time in Unix nanoseconds.
    pub modification_time: i64,
    /// Creation time in Unix nanoseconds.
    pub creation_time: i64,
    /// Access time in Unix nanoseconds.
    pub access_time: i64,
    /// Handle for extract functions.
    pub handle: Handle,
}

/// The header layout a writer produces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Write_Format {
    /// Ustar with pax records where needed (default).
    Pax,
    /// Plain ustar; unsupported fields are errors.
    Ustar,
    /// GNU tar headers with long-name extra members.
    GNU,
}

impl Default for Write_Format {
    fn default() -> Write_Format {
        return Write_Format::Pax;
    }
}

/// A header block's layout, told by its magic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Header_Format {
    /// No magic: Unix V7.
    V7,
    /// POSIX ustar / pax.
    Ustar,
    /// GNU tar.
    GNU,
    /// Schily star.
    Star,
}

impl Default for Header_Format {
    fn default() -> Header_Format {
        return Header_Format::V7;
    }
}

/// A member's raw header, from `current_entry`.
#[derive(Clone, Debug)]
pub struct Entry {
    /// The header block as stored.
    pub block: [u8; BLOCK_SIZE],
    /// The block's layout.
    pub format: Header_Format,
    /// Type flag byte, as in `block[156]`.
    pub typeflag: u8,
    /// Pax global records stored just before the member.
    pub global_records: Vec<u8>,
    /// The member's own pax records.
    pub local_records: Vec<u8>,
}

impl Default for Entry {
    fn default() -> Entry {
        return Entry {
            block: [0u8; BLOCK_SIZE],
            format: Header_Format::V7,
            typeflag: 0,
            global_records: Vec::new(),
            local_records: Vec::new(),
        };
    }
}

/// A writer's settings.
#[derive(Clone)]
pub struct Writer_Options {
    /// Whole-archive compression; `Unknown` means Store.
    pub compression: Method,
    /// Compression level; `None` uses the method's default.
    pub level: Option<i32>,
    /// Header layout.
    pub format: Write_Format,
    /// Write reproducible archives.
    pub deterministic: bool,
    /// Skip syncs to disk.
    pub no_sync: bool,
    /// Limits and progress callback for encoders.
    pub options: Compress_Options,
}

impl Default for Writer_Options {
    fn default() -> Writer_Options {
        return Writer_Options {
            compression: Method::Unknown,
            level: None,
            format: Write_Format::Pax,
            deterministic: false,
            no_sync: false,
            options: Compress_Options::default(),
        };
    }
}

/// A regular file's data for `write_entry`.
pub enum Entry_Data<'a> {
    /// No data.
    None,
    /// Borrowed byte slice.
    Bytes(&'a [u8]),
    /// Streaming reader.
    Reader(&'a mut dyn crate::io::Stream),
}

/// Progress snapshot passed to a `Progress_Handler`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    /// Input bytes consumed.
    pub bytes_in: i64,
    /// Output bytes produced.
    pub bytes_out: i64,
    /// Expected total input, or -1.
    pub total_in: i64,
    /// Expected total output, or -1.
    pub total_out: i64,
    /// Member path.
    pub member: String,
    /// Member index.
    pub member_index: i32,
    /// Member count, or -1.
    pub member_count: i32,
    /// Archive bytes read/written so far.
    pub archive_in: i64,
    /// Archive total size, or -1.
    pub archive_total_in: i64,
}

/// Callback boundary for progress reporting; return true to cancel.
pub trait Progress_Handler: Send + Sync {
    /// Receives a progress snapshot; returning `true` cancels the operation.
    fn progress(&self, progress: &Progress) -> bool;
}

/// Limits and progress reporting for decoders and encoders.
#[derive(Clone, Default)]
pub struct Compress_Options {
    /// Maximum output size in bytes; zero means default/no limit.
    pub max_output_size: i64,
    /// Maximum working memory; zero means default.
    pub max_memory: i64,
    /// Streaming chunk size; zero means default.
    pub chunk_size: i64,
    /// Progress callback.
    pub progress: Option<Arc<dyn Progress_Handler>>,
    /// Bytes between in-memory progress calls; zero means default.
    pub progress_interval: i64,
}

impl Compress_Options {
    /// Returns the progress interval, substituting the default of 1 MiB.
    pub fn progress_interval(&self) -> i64 {
        if self.progress_interval == 0 {
            return 1024 * 1024;
        }
        return self.progress_interval;
    }

    /// Returns the memory limit, substituting the standard 4 GiB default.
    pub fn memory_limit(&self) -> i64 {
        if self.max_memory == 0 {
            return 4_294_967_296;
        }
        return self.max_memory;
    }

    /// Returns the output limit, substituting the standard 4 GiB default.
    pub fn output_limit(&self) -> i64 {
        if self.max_output_size == 0 {
            return 4_294_967_296;
        }
        return self.max_output_size;
    }
}

/// Options for reading members.
#[derive(Clone, Debug, Default)]
pub struct Read_Options {
    /// Password for encrypted members.
    pub password: String,
    /// 7z key-derivation cap; ignored by tar.
    pub max_key_derivations: i32,
}

/// An archive summary.
#[derive(Clone, Debug, Default)]
pub struct Archive_Info {
    /// Archive format.
    pub format: Format,
    /// Number of members, or -1 until a read reaches the end.
    pub member_count: i32,
    /// Volume label.
    pub comment: String,
    /// Archive-wide compression.
    pub compression: Method,
}

/// Converts Unix nanoseconds to seconds/nanoseconds safely.
pub fn unix_nanos(seconds: i64, nanoseconds: i64) -> i64 {
    if seconds > i64::MAX / 1_000_000_000 {
        return i64::MAX;
    }
    if seconds < i64::MIN / 1_000_000_000 {
        return i64::MIN;
    }
    let whole = seconds * 1_000_000_000;
    if nanoseconds > 0 && whole > i64::MAX - nanoseconds {
        return i64::MAX;
    }
    if nanoseconds < 0 && whole < i64::MIN - nanoseconds {
        return i64::MIN;
    }
    return whole + nanoseconds;
}

/// Floors Unix nanoseconds to whole seconds.
pub fn floor_seconds(nanos: i64) -> i64 {
    let mut seconds = nanos / 1_000_000_000;
    if nanos % 1_000_000_000 < 0 {
        seconds -= 1;
    }
    return seconds;
}

/// Cleans a member path: removes leading `./` and trailing `/`.
pub fn clean_member_path(path: &str) -> String {
    let bytes = path.as_bytes();
    let mut start: usize = 0;
    loop {
        if start + 1 < bytes.len() && bytes[start] == b'.' && bytes[start + 1] == b'/' {
            start += 2;
            while start < bytes.len() && bytes[start] == b'/' {
                start += 1;
            }
        } else {
            break;
        }
    }
    let mut end = bytes.len();
    while end > start + 1 && bytes[end - 1] == b'/' {
        end -= 1;
    }
    return String::from_utf8_lossy(&bytes[start..end]).into_owned();
}

pub(crate) fn unix_type_bits(kind: Entry_Type) -> u32 {
    return match kind {
        Entry_Type::Regular | Entry_Type::Hard_Link => UNIX_REGULAR,
        Entry_Type::Directory => UNIX_DIRECTORY,
        Entry_Type::Symlink => UNIX_SYMLINK,
        Entry_Type::Named_Pipe => UNIX_NAMED_PIPE,
        Entry_Type::Character_Device => UNIX_CHARACTER_DEVICE,
        Entry_Type::Block_Device => UNIX_BLOCK_DEVICE,
        Entry_Type::Anti | Entry_Type::Unknown => 0,
    };
}

pub(crate) fn dos_attributes_from_unix(mode: u32, kind: Entry_Type) -> u32 {
    let mut attributes: u32 = 0;
    if kind == Entry_Type::Directory {
        attributes |= DOS_DIRECTORY;
    } else {
        attributes |= DOS_ARCHIVE;
    }
    if mode & 0o222 == 0 {
        attributes |= DOS_READ_ONLY;
    }
    return attributes;
}
