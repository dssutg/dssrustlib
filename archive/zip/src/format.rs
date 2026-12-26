//! ZIP record parsing, extra fields, names, times and member metadata.

use crate::common::*;
use crate::crypto::crc32;
use crate::error::{Error, Zip_Error};

/// Size of a local file header.
pub(crate) const LOCAL_HEADER_SIZE: usize = 30;
/// Size of a central directory file header.
pub(crate) const CENTRAL_HEADER_SIZE: usize = 46;
/// Size of the end of central directory record.
pub(crate) const END_RECORD_SIZE: usize = 22;
/// Size of a zip64 end of central directory record without extensible data.
pub(crate) const ZIP64_END_RECORD_SIZE: usize = 56;
/// Size of a zip64 end of central directory locator.
pub(crate) const ZIP64_LOCATOR_SIZE: usize = 20;

/// Signature values in little-endian order.
pub(crate) const SIG_LOCAL: u32 = 0x0403_4b50;
pub(crate) const SIG_CENTRAL: u32 = 0x0201_4b50;
pub(crate) const SIG_END: u32 = 0x0605_4b50;
pub(crate) const SIG_ZIP64_END: u32 = 0x0606_4b50;
pub(crate) const SIG_ZIP64_LOCATOR: u32 = 0x0706_4b50;
pub(crate) const SIG_DESCRIPTOR: u32 = 0x0807_4b50;
pub(crate) const SIG_SPANNED: u32 = 0x3030_4b50;

/// Little-endian u16 at `offset`.
pub(crate) fn u16_at(b: &[u8], offset: usize) -> u16 {
    return u16::from_le_bytes([b[offset], b[offset + 1]]);
}

/// Little-endian u32 at `offset`.
pub(crate) fn u32_at(b: &[u8], offset: usize) -> u32 {
    return u32::from_le_bytes([b[offset], b[offset + 1], b[offset + 2], b[offset + 3]]);
}

/// Little-endian u64 at `offset`.
pub(crate) fn u64_at(b: &[u8], offset: usize) -> u64 {
    return u64::from_le_bytes([
        b[offset],
        b[offset + 1],
        b[offset + 2],
        b[offset + 3],
        b[offset + 4],
        b[offset + 5],
        b[offset + 6],
        b[offset + 7],
    ]);
}

/// The parsed local file header fields.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Local_Header {
    pub signature: u32,
    pub version_needed: u16,
    pub flags: Flags,
    pub method: u16,
    pub dos_time: u16,
    pub dos_date: u16,
    pub crc32: u32,
    pub compressed_size: u32,
    pub uncompressed_size: u32,
    pub name_length: u16,
    pub extra_length: u16,
}

/// The parsed central directory header fields.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Central_Header {
    pub signature: u32,
    pub made_by_version: u8,
    pub made_by_host: Host,
    pub version_needed: u16,
    pub flags: Flags,
    pub method: u16,
    pub dos_time: u16,
    pub dos_date: u16,
    pub crc32: u32,
    pub compressed_size: u32,
    pub uncompressed_size: u32,
    pub name_length: u16,
    pub extra_length: u16,
    pub comment_length: u16,
    pub start_disk: u16,
    pub internal_attributes: u16,
    pub external_attributes: u32,
    pub local_header_offset: u32,
}

/// The parsed end of central directory record.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct End_Record {
    pub signature: u32,
    pub disk: u16,
    pub central_disk: u16,
    pub entries_this_disk: u16,
    pub entries_total: u16,
    pub central_size: u32,
    pub central_offset: u32,
    pub comment_length: u16,
}

/// The parsed zip64 end of central directory record.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Zip64_End_Record {
    pub signature: u32,
    pub record_size: u64,
    pub made_by_version: u8,
    pub made_by_host: Host,
    pub version_needed: u16,
    pub disk: u32,
    pub central_disk: u32,
    pub entries_this_disk: u64,
    pub entries_total: u64,
    pub central_size: u64,
    pub central_offset: u64,
}

/// The parsed zip64 locator.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Zip64_Locator {
    pub signature: u32,
    pub disk: u32,
    pub end_offset: u64,
    pub total_disks: u32,
}

/// Parsed end-directory location information.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Directory_End {
    pub end_offset: i64,
    pub records_offset: i64,
    pub central_offset: i64,
    pub central_size: i64,
    pub entry_count: i64,
    pub zip64: bool,
}

/// Central directory record metadata.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Record {
    pub central: usize,
    pub local_offset: i64,
    pub compressed_size: i64,
    pub size: i64,
    pub path: usize,
    pub path_length: usize,
    pub comment: usize,
    pub comment_length: usize,
    pub end: i64,
}

/// One sorted member span.
pub(crate) struct Member_Span {
    pub offset: i64,
    pub index: usize,
}

/// Index entry for binary search by path.
#[derive(Clone, Debug)]
pub(crate) struct Name_Index {
    pub path: String,
    pub position: usize,
}

/// Splits the next extra field off `extra`, advancing it past the field.
/// Returns `(id, data, ok)`; `ok` is false at the end or when the field is cut short.
pub fn next_extra<'a>(extra: &mut &'a [u8]) -> (Extra_ID, &'a [u8], bool) {
    let e = *extra;
    if e.len() < 4 {
        return (Extra_ID::Other, &[], false);
    }
    let id = Extra_ID::from_u16(u16_at(e, 0));
    let size = u16_at(e, 2) as usize;
    if 4 + size > e.len() {
        return (id, &[], false);
    }
    *extra = &e[4 + size..];
    return (id, &e[4..4 + size], true);
}

/// Finds an extra field by ID.
pub(crate) fn find_extra(extra: &[u8], want: Extra_ID) -> Option<&[u8]> {
    let mut rest = extra;
    loop {
        let (id, data, ok) = next_extra(&mut rest);
        if !ok {
            return None;
        }
        if id == want {
            return Some(data);
        }
    }
}

/// Finds the end of central directory record in a tail buffer.
pub(crate) fn find_end(tail: &[u8]) -> Option<usize> {
    if tail.len() < END_RECORD_SIZE {
        return None;
    }
    let mut i = tail.len() - END_RECORD_SIZE;
    loop {
        let sig = u32_at(tail, i);
        if sig == SIG_END && i + END_RECORD_SIZE + u16_at(tail, i + 20) as usize == tail.len() {
            return Some(i);
        }
        if i == 0 {
            break;
        }
        i -= 1;
    }
    let mut i = tail.len() - END_RECORD_SIZE;
    loop {
        let sig = u32_at(tail, i);
        if sig == SIG_END && i + END_RECORD_SIZE + u16_at(tail, i + 20) as usize <= tail.len() {
            return Some(i);
        }
        if i == 0 {
            break;
        }
        i -= 1;
    }
    return None;
}

/// Parses an end record from its fixed 22 bytes.
pub(crate) fn parse_end(b: &[u8]) -> Option<End_Record> {
    if b.len() < END_RECORD_SIZE || u32_at(b, 0) != SIG_END {
        return None;
    }
    return Some(End_Record {
        signature: u32_at(b, 0),
        disk: u16_at(b, 4),
        central_disk: u16_at(b, 6),
        entries_this_disk: u16_at(b, 8),
        entries_total: u16_at(b, 10),
        central_size: u32_at(b, 12),
        central_offset: u32_at(b, 16),
        comment_length: u16_at(b, 20),
    });
}

/// Parses a zip64 locator.
pub(crate) fn parse_zip64_locator(b: &[u8]) -> Option<Zip64_Locator> {
    if b.len() < ZIP64_LOCATOR_SIZE || u32_at(b, 0) != SIG_ZIP64_LOCATOR {
        return None;
    }
    return Some(Zip64_Locator {
        signature: u32_at(b, 0),
        disk: u32_at(b, 4),
        end_offset: u64_at(b, 8),
        total_disks: u32_at(b, 16),
    });
}

/// Parses a zip64 end record.
pub(crate) fn parse_zip64_end(b: &[u8]) -> Option<Zip64_End_Record> {
    if b.len() < ZIP64_END_RECORD_SIZE || u32_at(b, 0) != SIG_ZIP64_END {
        return None;
    }
    return Some(Zip64_End_Record {
        signature: u32_at(b, 0),
        record_size: u64_at(b, 4),
        made_by_version: b[12],
        made_by_host: Host::from_u8(b[13]),
        version_needed: u16_at(b, 14),
        disk: u32_at(b, 16),
        central_disk: u32_at(b, 20),
        entries_this_disk: u64_at(b, 24),
        entries_total: u64_at(b, 32),
        central_size: u64_at(b, 40),
        central_offset: u64_at(b, 48),
    });
}

/// Parses a local file header from fixed bytes.
pub(crate) fn parse_local(b: &[u8]) -> Option<Local_Header> {
    if b.len() < LOCAL_HEADER_SIZE || u32_at(b, 0) != SIG_LOCAL {
        return None;
    }
    return Some(Local_Header {
        signature: u32_at(b, 0),
        version_needed: u16_at(b, 4),
        flags: Flags(u16_at(b, 6)),
        method: u16_at(b, 8),
        dos_time: u16_at(b, 10),
        dos_date: u16_at(b, 12),
        crc32: u32_at(b, 14),
        compressed_size: u32_at(b, 18),
        uncompressed_size: u32_at(b, 22),
        name_length: u16_at(b, 26),
        extra_length: u16_at(b, 28),
    });
}

/// Parses a central header and its name, extra and comment slices.
pub(crate) fn parse_central(
    directory: &[u8],
    offset: usize,
) -> Result<(Central_Header, &[u8], &[u8], &[u8], usize), Error> {
    if offset > directory.len() || directory.len() - offset < CENTRAL_HEADER_SIZE {
        return Err(Error::Zip(Zip_Error::Invalid_Central_Directory));
    }
    if u32_at(directory, offset) != SIG_CENTRAL {
        return Err(Error::Zip(Zip_Error::Invalid_Central_Directory));
    }
    let b = &directory[offset..];
    let header = Central_Header {
        signature: u32_at(b, 0),
        made_by_version: b[4],
        made_by_host: Host::from_u8(b[5]),
        version_needed: u16_at(b, 6),
        flags: Flags(u16_at(b, 8)),
        method: u16_at(b, 10),
        dos_time: u16_at(b, 12),
        dos_date: u16_at(b, 14),
        crc32: u32_at(b, 16),
        compressed_size: u32_at(b, 20),
        uncompressed_size: u32_at(b, 24),
        name_length: u16_at(b, 28),
        extra_length: u16_at(b, 30),
        comment_length: u16_at(b, 32),
        start_disk: u16_at(b, 34),
        internal_attributes: u16_at(b, 36),
        external_attributes: u32_at(b, 38),
        local_header_offset: u32_at(b, 42),
    };
    let n = header.name_length as usize;
    let m = header.extra_length as usize;
    let k = header.comment_length as usize;
    let start = offset + CENTRAL_HEADER_SIZE;
    let next = start + n + m + k;
    if next > directory.len() {
        return Err(Error::Zip(Zip_Error::Invalid_Central_Directory));
    }
    return Ok((
        header,
        &directory[start..start + n],
        &directory[start + n..start + n + m],
        &directory[start + n + m..next],
        next,
    ));
}

/// Applies zip64 extended information values for sizes, offset and disk.
pub(crate) fn apply_zip64(
    data: &[u8],
    size: &mut i64,
    compressed_size: &mut i64,
    offset: &mut i64,
    disk: &mut u32,
) -> bool {
    let mut pos: usize = 0;
    if *size == 0xFFFF_FFFF {
        if pos + 8 > data.len() {
            return false;
        }
        let value = u64_at(data, pos);
        if value > i64::MAX as u64 {
            return false;
        }
        *size = value as i64;
        pos += 8;
    }
    if *compressed_size == 0xFFFF_FFFF {
        if pos + 8 > data.len() {
            return false;
        }
        let value = u64_at(data, pos);
        if value > i64::MAX as u64 {
            return false;
        }
        *compressed_size = value as i64;
        pos += 8;
    }
    if *offset == 0xFFFF_FFFF {
        if pos + 8 > data.len() {
            return false;
        }
        let value = u64_at(data, pos);
        if value > i64::MAX as u64 {
            return false;
        }
        *offset = value as i64;
        pos += 8;
    }
    if *disk == 0xFFFF {
        if pos + 4 > data.len() {
            return false;
        }
        *disk = u32_at(data, pos);
    }
    return true;
}

fn name_is_utf8(raw: &[u8], flags: Flags, host: Host) -> bool {
    if flags.contains(Flags::UTF8) {
        return true;
    }
    if host == Host::Unix || host == Host::Darwin {
        return std::str::from_utf8(raw).is_ok();
    }
    return false;
}

pub(crate) fn append_text(dst: &mut Vec<u8>, raw: &[u8], is_utf8: bool) {
    if is_utf8 {
        dst.extend_from_slice(raw);
        return;
    }
    let mut i: usize = 0;
    while i < raw.len() {
        let c = raw[i];
        if c < 0x80 {
            dst.push(c);
        } else {
            let ch = CP437_HIGH[(c - 0x80) as usize] as u32;
            let mut buf = [0u8; 4];
            let decoded_char = match char::from_u32(ch) {
                Some(c) => c,
                None => '\u{FFFD}',
            };
            let encoded = decoded_char.encode_utf8(&mut buf);
            dst.extend_from_slice(encoded.as_bytes());
        }
        i += 1;
    }
    return;
}

fn dos_host(host: Host) -> bool {
    return match host {
        Host::MS_DOS | Host::OS2_HPFS | Host::NTFS | Host::VFAT => true,
        _ => false,
    };
}

fn dos_separators(name: &mut [u8], host: Host) {
    if !dos_host(host) {
        return;
    }
    let mut i: usize = 0;
    while i < name.len() {
        if name[i] == b'\\' {
            name[i] = b'/';
        }
        i += 1;
    }
}

/// Decodes a stored name to UTF-8 bytes, honoring the Unicode Path extra field.
pub(crate) fn decode_name(
    dst: &mut Vec<u8>,
    raw: &[u8],
    flags: Flags,
    host: Host,
    extra: &[u8],
) -> Result<(), Error> {
    let start = dst.len();
    if !flags.contains(Flags::UTF8) {
        if let Some(data) = find_extra(extra, Extra_ID::Unicode_Path) {
            if data.len() >= 5 && data[0] == 1 && u32_at(data, 1) == crc32(raw, 0) {
                append_text(dst, &data[5..], true);
                dos_separators(&mut dst[start..], host);
                return Ok(());
            }
        }
    }
    append_text(dst, raw, name_is_utf8(raw, flags, host));
    dos_separators(&mut dst[start..], host);
    return Ok(());
}

fn unix_type_from_mode(mode: u32) -> Entry_Type {
    return match mode & UNIX_TYPE_MASK {
        UNIX_REGULAR => Entry_Type::Regular,
        UNIX_DIRECTORY => Entry_Type::Directory,
        UNIX_SYMLINK => Entry_Type::Symlink,
        UNIX_NAMED_PIPE => Entry_Type::Named_Pipe,
        UNIX_CHARACTER_DEVICE => Entry_Type::Character_Device,
        UNIX_BLOCK_DEVICE => Entry_Type::Block_Device,
        _ => Entry_Type::Unknown,
    };
}

fn var_le(b: &[u8]) -> i64 {
    let mut v: u64 = 0;
    let mut i: usize = 0;
    while i < b.len() {
        v |= (b[i] as u64) << (8 * i as u32);
        i += 1;
    }
    return v as i64;
}

/// Converts a DOS date/time pair to Unix nanoseconds, using `zone` as local time.
pub(crate) fn dos_time(dos_time_value: u16, dos_date: u16, zone: Option<&Zone>) -> i64 {
    if dos_date == 0 {
        return 0;
    }
    let year = 1980 + ((dos_date >> 9) as i32);
    let month = ((dos_date >> 5) & 15) as i32;
    let day = (dos_date & 31) as i32;
    let hour = (dos_time_value >> 11) as i32;
    let minute = ((dos_time_value >> 5) & 63) as i32;
    let mut second = (dos_time_value & 31) as i32 * 2;
    if second > 59 {
        second = 59;
    }
    if month < 1 || month > 12 || day < 1 || day > 31 || hour > 23 || minute > 59 {
        return 0;
    }
    let local_seconds = days_from_civil(year, month, day) * 86400
        + hour as i64 * 3600
        + minute as i64 * 60
        + second as i64;
    let utc_seconds = match zone {
        Some(z) => {
            let mut offset = z.offset_for_utc(local_seconds);
            let guess = local_seconds - offset;
            offset = z.offset_for_utc(guess);
            local_seconds - offset
        }
        None => local_seconds,
    };
    return unix_nanos(utc_seconds, 0);
}

/// Converts a Unix-nanosecond time to DOS date and time in `zone` local time.
pub(crate) fn dos_time_from_unix(t: i64, zone: Option<&Zone>) -> (u16, u16) {
    let utc_seconds = floor_seconds(t);
    let local_seconds = match zone {
        Some(z) => utc_seconds + z.offset_for_utc(utc_seconds),
        None => utc_seconds,
    };
    let (year, month, day, hour, minute, second) = utc_parts(local_seconds);
    if year < 1980 {
        return (0, (1 << 5) | 1);
    }
    if year > 2107 {
        return ((23 << 11) | (59 << 5) | 29, (127 << 9) | (12 << 5) | 31);
    }
    let dos_date = (((year - 1980) as u16) << 9) | ((month as u16) << 5) | (day as u16);
    let dos_time_value = ((hour as u16) << 11) | ((minute as u16) << 5) | ((second as u16) / 2);
    return (dos_time_value, dos_date);
}

fn ntfs_time(filetime: u64) -> Option<i64> {
    if filetime == 0 || filetime > i64::MAX as u64 {
        return None;
    }
    let delta = filetime as i64 - 116_444_736_000_000_000;
    if delta > i64::MAX / 100 || delta < i64::MIN / 100 {
        return None;
    }
    return Some(delta * 100);
}

fn find_times(data: &[u8], id: Extra_ID, times: &mut [i64; 3], found: &mut [bool; 3]) {
    if id == Extra_ID::Unix {
        return;
    }
    match id {
        Extra_ID::NTFS => {
            let mut pos: usize = 4;
            while pos + 4 <= data.len() {
                let tag = u16_at(data, pos);
                let size = u16_at(data, pos + 2) as usize;
                pos += 4;
                if pos + size > data.len() {
                    break;
                }
                if tag == 1 && size >= 24 {
                    let mut field: usize = 0;
                    while field < 3 {
                        if let Some(t) = ntfs_time(u64_at(data, pos + 8 * field)) {
                            times[field] = t;
                            found[field] = true;
                        }
                        field += 1;
                    }
                }
                pos += size;
            }
        }
        Extra_ID::Timestamp => {
            if data.is_empty() {
                return;
            }
            let flags = data[0];
            let mut pos: usize = 1;
            let mut field: usize = 0;
            while field < 3 {
                if flags & (1 << field) == 0 {
                    field += 1;
                    continue;
                }
                if pos + 4 > data.len() {
                    break;
                }
                times[field] = unix_nanos(u32_at(data, pos) as i32 as i64, 0);
                found[field] = true;
                pos += 4;
                field += 1;
            }
        }
        Extra_ID::Infozip_Unix => {
            if data.len() < 8 {
                return;
            }
            times[1] = unix_nanos(u32_at(data, 0) as i32 as i64, 0);
            times[0] = unix_nanos(u32_at(data, 4) as i32 as i64, 0);
            found[1] = true;
            found[0] = true;
        }
        _ => {}
    }
    return;
}

fn fill_times(
    fi: &mut File_Info,
    header: &Central_Header,
    central_extra: &[u8],
    local_extra: &[u8],
    zone: Option<&Zone>,
) {
    let mut times = [0i64; 3];
    let mut set = [false; 3];
    let ids = [Extra_ID::NTFS, Extra_ID::Timestamp, Extra_ID::Infozip_Unix];
    let mut idi: usize = 0;
    while idi < ids.len() {
        let mut k: usize = 0;
        let extras = [central_extra, local_extra];
        while k < 2 {
            if let Some(data) = find_extra(extras[k], ids[idi]) {
                let mut found = [false; 3];
                find_times(data, ids[idi], &mut times, &mut found);
                let mut field: usize = 0;
                while field < 3 {
                    if found[field] && !set[field] {
                        set[field] = true;
                    }
                    field += 1;
                }
            }
            k += 1;
        }
        idi += 1;
    }
    fi.modification_time = if set[0] {
        times[0]
    } else {
        dos_time(header.dos_time, header.dos_date, zone)
    };
    fi.access_time = if set[1] { times[1] } else { 0 };
    fi.creation_time = if set[2] { times[2] } else { 0 };
    return;
}

fn fill_owner(fi: &mut File_Info, central_extra: &[u8], local_extra: &[u8]) {
    let extras = [central_extra, local_extra];
    let mut k: usize = 0;
    while k < 2 {
        if let Some(data) = find_extra(extras[k], Extra_ID::Unix) {
            if data.len() >= 3 && data[0] == 1 {
                let n = data[1] as usize;
                if n <= 8 && 3 + n <= data.len() {
                    let m = data[2 + n] as usize;
                    if m <= 8 && 3 + n + m <= data.len() {
                        fi.uid = var_le(&data[2..2 + n]);
                        fi.gid = var_le(&data[3 + n..3 + n + m]);
                        return;
                    }
                }
            }
        }
        k += 1;
    }
    if let Some(data) = find_extra(local_extra, Extra_ID::Infozip_Unix) {
        if data.len() >= 12 {
            fi.uid = u16_at(data, 8) as i64;
            fi.gid = u16_at(data, 10) as i64;
        }
    }
    return;
}

/// Fills the metadata fields of `File_Info` from a central header.
pub(crate) fn fill_info(
    fi: &mut File_Info,
    header: &Central_Header,
    name: &[u8],
    central_extra: &[u8],
    local_extra: &[u8],
    zone: Option<&Zone>,
) {
    let mut method_number = header.method;
    let mut aes_version: u16 = 0;
    if header.method == 99 {
        if let Some(data) = find_extra(central_extra, Extra_ID::AES) {
            if data.len() >= 7 {
                aes_version = u16_at(data, 0);
                method_number = u16_at(data, 5);
            }
        }
    }
    fi.method_id = method_number as u64;
    fi.method = zip_method_from_u16(method_number);
    fi.encrypted = header.flags.0 & ENCRYPTED_FLAGS.0 != 0 || header.method == 99;
    fi.supported = method_supported(fi.method)
        && !header
            .flags
            .contains(Flags(Flags::Strong_Encryption.0 | Flags::Masked_Headers.0));
    if aes_version != 2 {
        fi.crc32 = Some(header.crc32);
    }
    let host = header.made_by_host;
    let external = header.external_attributes;
    let mode = external >> 16;
    let unix = host == Host::Unix || host == Host::Darwin;
    let last = if name.is_empty() {
        0
    } else {
        name[name.len() - 1]
    };
    fi.r#type = Entry_Type::Regular;
    if last == b'/' || (dos_host(host) && last == b'\\') {
        fi.r#type = Entry_Type::Directory;
    } else if unix && mode & UNIX_TYPE_MASK != 0 {
        fi.r#type = unix_type_from_mode(mode);
    } else if external & DOS_DIRECTORY != 0 {
        fi.r#type = Entry_Type::Directory;
    }
    fi.dos_attributes = external & 0xFFFF;
    if unix && mode != 0 {
        fi.unix_mode = mode;
        if mode & UNIX_TYPE_MASK == 0 {
            fi.unix_mode |= unix_type_bits(fi.r#type);
        }
        if fi.dos_attributes == 0 {
            fi.dos_attributes = dos_attributes_from_unix(fi.unix_mode, fi.r#type);
        }
    } else {
        let mut attributes = external & 0xFF;
        if fi.r#type == Entry_Type::Directory {
            attributes |= DOS_DIRECTORY;
        }
        fi.unix_mode = unix_mode_from_dos(attributes);
    }
    fill_times(fi, header, central_extra, local_extra, zone);
    fill_owner(fi, central_extra, local_extra);
    return;
}
