//! Public types, flags, metadata and time helpers for the zip package.

use crate::error::General_Error;
use std::sync::Arc;

/// Members up to this size are compressed in one call.
pub const ONE_SHOT_MAX: i64 = 256 * 1024;
/// Longest WinZip AES password 7-Zip accepts, in bytes.
pub const AES_PASSWORD_MAX: usize = 99;
/// Unix type mask, as used by `File_Info.unix_mode`.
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
/// Seconds between the Unix epoch and the DOS epoch (1980-01-01 UTC).
pub const DOS_EPOCH: i64 = 315_532_800;
/// Longest symlink target, in bytes, that zip reads and writes.
pub const LINK_TARGET_MAX: usize = 4096;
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
    /// Deflate.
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

/// Identifies a member for `extract` and `open_member`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Handle {
    /// Index in the central directory.
    pub index: i32,
    /// Reader generation, so stale handles are rejected.
    pub generation: u32,
}

/// A member's metadata.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct File_Info {
    /// Path in UTF-8, without a leading `./` or trailing `/`.
    pub path: String,
    /// Path bytes as stored in the archive.
    pub raw_path: Vec<u8>,
    /// Link target, when set.
    pub link_target: String,
    /// Member comment (zip).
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
    /// Filters applied before compression (7z).
    pub filters: u32,
    /// Whether the member is encrypted.
    pub encrypted: bool,
    /// Whether this package can read the member.
    pub supported: bool,
    /// Whether the member has extra fields, records or a comment.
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

/// A member's format details from `current_entry`.
#[derive(Clone, Debug, Default)]
pub struct Entry {
    /// General purpose bit flags.
    pub flags: Flags,
    /// The method as stored; `Method::Unknown` maps to AES.
    pub method: Method,
    /// The host system in "version made by".
    pub host: Host,
    /// False if the local header could not be read or did not match.
    pub has_local: bool,
    /// The name's bytes as stored.
    pub name: Vec<u8>,
    /// Central header extra fields.
    pub central_extra: Vec<u8>,
    /// Local header extra fields; empty without `has_local`.
    pub local_extra: Vec<u8>,
    /// Comment bytes as stored.
    pub comment: Vec<u8>,
    /// Offset of the local header.
    pub header_offset: i64,
    /// Offset of member data, or -1 without `has_local`.
    pub data_offset: i64,
}

/// General purpose bit flag bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Flag {
    /// Bit 0: encrypted.
    Encrypted = 0,
    /// Bit 1: method-specific option 1.
    Option_1 = 1,
    /// Bit 2: method-specific option 2.
    Option_2 = 2,
    /// Bit 3: data descriptor follows the data.
    Data_Descriptor = 3,
    /// Bit 4: enhanced deflate.
    Enhanced_Deflate = 4,
    /// Bit 5: patched data.
    Patched = 5,
    /// Bit 6: strong encryption.
    Strong_Encryption = 6,
    /// Bit 11: UTF-8 names and comments.
    UTF8 = 11,
    /// Bit 12: enhanced compression.
    Enhanced_Compression = 12,
    /// Bit 13: masked header values.
    Masked_Headers = 13,
    /// Bit 14: reserved for alternate streams.
    Alternate_Streams = 14,
}

/// A set of general purpose flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flags(pub u16);

impl Flags {
    /// Encrypted flag bit.
    pub const Encrypted: Flags = Flags(1 << 0);
    /// Method option 1 bit.
    pub const Option_1: Flags = Flags(1 << 1);
    /// Method option 2 bit.
    pub const Option_2: Flags = Flags(1 << 2);
    /// Data descriptor bit.
    pub const Data_Descriptor: Flags = Flags(1 << 3);
    /// Enhanced deflate bit.
    pub const Enhanced_Deflate: Flags = Flags(1 << 4);
    /// Patched data bit.
    pub const Patched: Flags = Flags(1 << 5);
    /// Strong encryption bit.
    pub const Strong_Encryption: Flags = Flags(1 << 6);
    /// UTF-8 bit.
    pub const UTF8: Flags = Flags(1 << 11);
    /// Enhanced compression bit.
    pub const Enhanced_Compression: Flags = Flags(1 << 12);
    /// Masked headers bit.
    pub const Masked_Headers: Flags = Flags(1 << 13);
    /// Alternate streams bit.
    pub const Alternate_Streams: Flags = Flags(1 << 14);

    /// Reports whether every bit in `other` is set.
    pub fn contains(&self, other: Flags) -> bool {
        return self.0 & other.0 == other.0;
    }

    /// Adds bits from `other`.
    pub fn insert(&mut self, other: Flags) {
        self.0 |= other.0;
        return;
    }

    /// Removes bits in `other`.
    pub fn remove(&mut self, other: Flags) {
        self.0 &= !other.0;
        return;
    }

    /// Returns the raw 16-bit value.
    pub fn bits(&self) -> u16 {
        return self.0;
    }

    /// Creates a flag set from a raw value.
    pub fn from_bits(value: u16) -> Flags {
        return Flags(value);
    }
}

/// Flags that mark a member as encrypted or masked.
pub const ENCRYPTED_FLAGS: Flags =
    Flags(Flags::Encrypted.0 | Flags::Strong_Encryption.0 | Flags::Masked_Headers.0);

/// Extra field header IDs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Extra_ID {
    /// Zip64 extended information.
    Zip64 = 0x0001,
    /// NTFS timestamps.
    NTFS = 0x000a,
    /// Info-ZIP extended timestamp.
    Timestamp = 0x5455,
    /// Info-ZIP Unix fields.
    Infozip_Unix = 0x5855,
    /// Info-ZIP Unicode path.
    Unicode_Path = 0x7075,
    /// Info-ZIP Unix uid/gid.
    Unix = 0x7875,
    /// WinZip AES extra field.
    AES = 0x9901,
    /// Unrecognized ID.
    Other = 0xFFFF,
}

impl Extra_ID {
    /// Converts a raw extra field ID.
    pub fn from_u16(value: u16) -> Extra_ID {
        return match value {
            0x0001 => Extra_ID::Zip64,
            0x000a => Extra_ID::NTFS,
            0x5455 => Extra_ID::Timestamp,
            0x5855 => Extra_ID::Infozip_Unix,
            0x7075 => Extra_ID::Unicode_Path,
            0x7875 => Extra_ID::Unix,
            0x9901 => Extra_ID::AES,
            _ => Extra_ID::Other,
        };
    }
}

/// Hosts in "version made by".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Host {
    /// MS-DOS / FAT.
    #[default]
    MS_DOS = 0,
    /// Amiga.
    Amiga = 1,
    /// OpenVMS.
    OpenVMS = 2,
    /// Unix.
    Unix = 3,
    /// VM/CMS.
    VM_CMS = 4,
    /// Atari ST.
    Atari_ST = 5,
    /// OS/2 HPFS.
    OS2_HPFS = 6,
    /// Macintosh.
    Macintosh = 7,
    /// Z-System.
    Z_System = 8,
    /// CP/M.
    CPM = 9,
    /// Windows NTFS.
    NTFS = 10,
    /// MVS.
    MVS = 11,
    /// VSE.
    VSE = 12,
    /// Acorn RISC.
    Acorn_RISC = 13,
    /// VFAT.
    VFAT = 14,
    /// Alternate MVS.
    Alternate_MVS = 15,
    /// BeOS.
    BeOS = 16,
    /// Tandem.
    Tandem = 17,
    /// OS/400.
    OS400 = 18,
    /// Darwin.
    Darwin = 19,
    /// Unknown host.
    Other = 0xFF,
}

impl Host {
    /// Converts a raw host byte.
    pub fn from_u8(value: u8) -> Host {
        return match value {
            0 => Host::MS_DOS,
            1 => Host::Amiga,
            2 => Host::OpenVMS,
            3 => Host::Unix,
            4 => Host::VM_CMS,
            5 => Host::Atari_ST,
            6 => Host::OS2_HPFS,
            7 => Host::Macintosh,
            8 => Host::Z_System,
            9 => Host::CPM,
            10 => Host::NTFS,
            11 => Host::MVS,
            12 => Host::VSE,
            13 => Host::Acorn_RISC,
            14 => Host::VFAT,
            15 => Host::Alternate_MVS,
            16 => Host::BeOS,
            17 => Host::Tandem,
            18 => Host::OS400,
            19 => Host::Darwin,
            _ => Host::Other,
        };
    }
}

/// ZIP compression method numbers (APPNOTE 4.4.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Zip_Method {
    /// Stored.
    Store = 0,
    /// Shrink.
    Shrink = 1,
    /// Reduce factor 1.
    Reduce_1 = 2,
    /// Reduce factor 2.
    Reduce_2 = 3,
    /// Reduce factor 3.
    Reduce_3 = 4,
    /// Reduce factor 4.
    Reduce_4 = 5,
    /// Implode.
    Implode = 6,
    /// Tokenize.
    Tokenize = 7,
    /// Deflate.
    Deflate = 8,
    /// Deflate64.
    Deflate64 = 9,
    /// PKWARE DCL implode.
    DCL_Implode = 10,
    /// BZip2.
    BZip2 = 12,
    /// LZMA.
    LZMA = 14,
    /// IBM CMPSC.
    IBM_CMPSC = 16,
    /// IBM TERSE.
    IBM_TERSE = 18,
    /// IBM LZ77.
    IBM_LZ77 = 19,
    /// Deprecated Zstandard.
    Zstandard_Deprecated = 20,
    /// Zstandard.
    Zstandard = 93,
    /// MP3.
    MP3 = 94,
    /// XZ.
    XZ = 95,
    /// JPEG.
    JPEG = 96,
    /// WavPack.
    WavPack = 97,
    /// PPMd variant I revision 1.
    PPMd = 98,
    /// WinZip AES marker.
    AES = 99,
    /// Unknown method number.
    Other = 0xFFFF,
}

/// One member's settings for writing.
#[derive(Clone, Debug, Default)]
pub struct Entry_Options {
    /// Method; `Unknown` uses the writer's default.
    pub method: Method,
    /// Level; `None` uses the writer's default for the method.
    pub level: Option<i32>,
    /// Password; `None` uses the writer's default, `Some("")` means none.
    pub password: Option<String>,
    /// Replace an existing member during an update.
    pub replace: bool,
}

/// Settings for a writer.
#[derive(Clone)]
pub struct Writer_Options {
    /// Default method; `Unknown` means Deflate.
    pub method: Method,
    /// Default level; `None` uses the method's default.
    pub level: Option<i32>,
    /// Write reproducible archives.
    pub deterministic: bool,
    /// Archive comment, up to 65535 bytes.
    pub comment: String,
    /// Encrypt members with AES-256 AE-2; incompatible with deterministic.
    pub password: String,
    /// Skip syncs to disk.
    pub no_sync: bool,
    /// Limits and progress callback for encoders.
    pub options: Compress_Options,
}

impl Default for Writer_Options {
    fn default() -> Writer_Options {
        return Writer_Options {
            method: Method::Unknown,
            level: None,
            deterministic: false,
            comment: String::new(),
            password: String::new(),
            no_sync: false,
            options: Compress_Options::default(),
        };
    }
}

/// A regular file's data for `write_entry`.
pub enum Entry_Data<'a> {
    /// No data (directories, links, empty entries).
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
    /// Archive bytes read so far.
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

/// Options for reading members (password for encrypted entries).
#[derive(Clone, Debug, Default)]
pub struct Read_Options {
    /// Password for encrypted members.
    pub password: String,
    /// 7z key-derivation cap; ignored by zip.
    pub max_key_derivations: i32,
}

/// An archive summary.
#[derive(Clone, Debug, Default)]
pub struct Archive_Info {
    /// Archive format.
    pub format: Format,
    /// Number of members.
    pub member_count: i32,
    /// Archive comment.
    pub comment: String,
    /// Archive-wide compression method.
    pub compression: Method,
}

/// Fixed-offset timezone description used for DOS local timestamps.
#[derive(Clone, Debug, Default)]
pub struct Zone {
    /// Zone name.
    pub name: String,
    /// Standard offset east of UTC in seconds.
    pub std_offset: i64,
    /// Daylight offset east of UTC in seconds.
    pub dst_offset: i64,
    /// Whether daylight saving time applies.
    pub has_dst: bool,
}

impl Zone {
    /// Builds a zone with a fixed offset.
    pub fn fixed(name: &str, offset_seconds: i64) -> Zone {
        return Zone {
            name: name.to_string(),
            std_offset: offset_seconds,
            dst_offset: offset_seconds,
            has_dst: false,
        };
    }

    /// Builds a CET/CEST-like European zone with last-Sunday DST rules.
    pub fn cet() -> Zone {
        return Zone {
            name: "CET".to_string(),
            std_offset: 3600,
            dst_offset: 7200,
            has_dst: true,
        };
    }

    /// Returns the offset east of UTC for a UTC timestamp in seconds.
    pub fn offset_for_utc(&self, seconds: i64) -> i64 {
        if !self.has_dst {
            return self.std_offset;
        }
        let (year, month, day, hour, _minute, _second) = utc_parts(seconds);
        // EU rule: last Sunday in March 01:00 UTC until last Sunday in October 01:00 UTC.
        let start_day = last_sunday(year, 3);
        let end_day = last_sunday(year, 10);
        let start = days_from_civil(year, 3, start_day) * 86400 + 3600;
        let end = days_from_civil(year, 10, end_day) * 86400 + 3600;
        let _ = (month, day, hour);
        if seconds >= start && seconds < end {
            return self.dst_offset;
        }
        return self.std_offset;
    }
}

/// Returns the day-of-month of the last Sunday in a month.
pub fn last_sunday(year: i32, month: i32) -> i32 {
    let mut day = days_in_month(year, month);
    while day > 0 {
        let weekday = weekday_from_days(days_from_civil(year, month, day));
        if weekday == 0 {
            return day;
        }
        day -= 1;
    }
    return 1;
}

fn is_leap(year: i32) -> bool {
    return (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
}

fn days_in_month(year: i32, month: i32) -> i32 {
    return match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap(year) {
                29
            } else {
                28
            }
        }
        _ => 30,
    };
}

/// Converts a civil date to days since 1970-01-01.
pub fn days_from_civil(year: i32, month: i32, day: i32) -> i64 {
    let mut y = year as i64;
    let m = month as i64;
    if m <= 2 {
        y -= 1;
    }
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    return era * 146097 + doe - 719468;
}

/// Splits a UTC timestamp in seconds into date/time parts.
pub fn utc_parts(seconds: i64) -> (i32, i32, i32, i32, i32, i32) {
    let days = seconds.div_euclid(86400);
    let secs = seconds.rem_euclid(86400);
    let hour = (secs / 3600) as i32;
    let minute = ((secs % 3600) / 60) as i32;
    let second = (secs % 60) as i32;
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    if m <= 2 {
        y += 1;
    }
    return (y as i32, m as i32, d as i32, hour, minute, second);
}

/// Returns 0 for Sunday through 6 for Saturday for days since epoch.
pub fn weekday_from_days(days: i64) -> i32 {
    let w = (days + 4).rem_euclid(7);
    return w as i32;
}

/// Converts Unix nanoseconds to a Unix timestamp, clamping to i64 limits.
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

/// Floors a Unix-nanosecond time to whole seconds.
pub fn floor_seconds(nanos: i64) -> i64 {
    let mut seconds = nanos / 1_000_000_000;
    if nanos % 1_000_000_000 < 0 {
        seconds -= 1;
    }
    return seconds;
}

/// Cleans a member path: removes leading `./` and trailing `/` (except root).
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

pub(crate) fn unix_mode_from_dos(attributes: u32) -> u32 {
    let mut mode: u32;
    if attributes & DOS_DIRECTORY != 0 {
        mode = UNIX_DIRECTORY | 0o755;
    } else {
        mode = UNIX_REGULAR | 0o644;
    }
    if attributes & DOS_READ_ONLY != 0 {
        mode &= !0o222;
    }
    return mode;
}

pub(crate) fn zip_method_from_u16(value: u16) -> Method {
    return match value {
        0 => Method::Store,
        1 => Method::Shrink,
        2 | 3 | 4 | 5 => Method::Reduce,
        6 => Method::Implode,
        8 => Method::Deflate,
        9 => Method::Deflate64,
        12 => Method::BZip2,
        14 => Method::LZMA,
        95 => Method::XZ,
        98 => Method::PPMd_I,
        _ => Method::Unknown,
    };
}

pub(crate) fn method_supported(method: Method) -> bool {
    return match method {
        Method::Store
        | Method::Shrink
        | Method::Reduce
        | Method::Implode
        | Method::Deflate
        | Method::Deflate64
        | Method::BZip2
        | Method::LZMA
        | Method::PPMd_I
        | Method::XZ => true,
        _ => false,
    };
}

pub(crate) fn check_password(password: &str, deterministic: bool) -> Result<(), General_Error> {
    if password.is_empty() {
        return Ok(());
    }
    if deterministic {
        return Err(General_Error::Incompatible_Options);
    }
    return Ok(());
}

pub(crate) fn entry_password(
    entry: &Option<String>,
    password: &str,
    deterministic: bool,
) -> Result<String, General_Error> {
    let result = match entry {
        Some(value) => value.clone(),
        None => password.to_string(),
    };
    match check_password(&result, deterministic) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    return Ok(result);
}

pub(crate) fn check_aes_password(password: &str) -> Result<(), crate::error::Zip_Error> {
    if password.len() > AES_PASSWORD_MAX {
        return Err(crate::error::Zip_Error::Unsupported_Password);
    }
    let bytes = password.as_bytes();
    let mut i: usize = 0;
    while i < bytes.len() {
        if bytes[i] >= 0x80 {
            return Err(crate::error::Zip_Error::Unsupported_Password);
        }
        i += 1;
    }
    return Ok(());
}

pub(crate) fn strip_volume(path: &str) -> &str {
    return path;
}

/// The CP437 high-half to Unicode mapping used for legacy names.
pub(crate) const CP437_HIGH: [u16; 128] = [
    0x00C7, 0x00FC, 0x00E9, 0x00E2, 0x00E4, 0x00E0, 0x00E5, 0x00E7, 0x00EA, 0x00EB, 0x00E8, 0x00EF,
    0x00EE, 0x00EC, 0x00C4, 0x00C5, 0x00C9, 0x00E6, 0x00C6, 0x00F4, 0x00F6, 0x00F2, 0x00FB, 0x00F9,
    0x00FF, 0x00D6, 0x00DC, 0x00A2, 0x00A3, 0x00A5, 0x20A7, 0x0192, 0x00E1, 0x00ED, 0x00F3, 0x00FA,
    0x00F1, 0x00D1, 0x00AA, 0x00BA, 0x00BF, 0x2310, 0x00AC, 0x00BD, 0x00BC, 0x00A1, 0x00AB, 0x00BB,
    0x2591, 0x2592, 0x2593, 0x2502, 0x2524, 0x2561, 0x2562, 0x2556, 0x2555, 0x2563, 0x2551, 0x2557,
    0x255D, 0x255C, 0x255B, 0x2510, 0x2514, 0x2534, 0x252C, 0x251C, 0x2500, 0x253C, 0x255E, 0x255F,
    0x255A, 0x2554, 0x2569, 0x2566, 0x2560, 0x2550, 0x256C, 0x2567, 0x2568, 0x2564, 0x2565, 0x2559,
    0x2558, 0x2552, 0x2553, 0x256B, 0x256A, 0x2518, 0x250C, 0x2588, 0x2584, 0x258C, 0x2590, 0x2580,
    0x03B1, 0x00DF, 0x0393, 0x03C0, 0x03A3, 0x03C3, 0x00B5, 0x03C4, 0x03A6, 0x0398, 0x03A9, 0x03B4,
    0x221E, 0x03C6, 0x03B5, 0x2229, 0x2261, 0x00B1, 0x2265, 0x2264, 0x2320, 0x2321, 0x00F7, 0x2248,
    0x00B0, 0x2219, 0x00B7, 0x221A, 0x207F, 0x00B2, 0x25A0, 0x00A0,
];
