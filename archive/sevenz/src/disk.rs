//! Filesystem backing, journal sidecars and whole-file path operations.

use std::cell::RefCell;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::rc::Rc;

use crate::common::{Error, Io_Error, Os_Error, Range, JOURNAL_SUFFIX, TEMP_SUFFIX};
use crate::crypto::{get_u32, get_u64, put_u32, put_u64};
use crate::deps::hash::crc32;
use crate::io as crate_io;
use crate::io::{read_full_at, write_full, Seek_From, Shared_Stream, Stream};
use crate::writer::{Writer, Writer_Mode};

/// Size of the fixed journal header before the range table.
pub const JOURNAL_FIXED_SIZE: usize = 36;
/// Size of one journal range record.
pub const JOURNAL_RANGE_SIZE: usize = 20;
/// Maximum number of journal ranges.
pub const JOURNAL_RANGES_MAX: usize = 4;
/// Largest tail CRC window.
pub const JOURNAL_TAIL_MAX: i64 = 64 * 1024;
/// Journal magic bytes.
pub const JOURNAL_MAGIC: &[u8; 8] = b"ARCJOURN";

/// A file-backed byte stream with absolute read-at support.
pub struct File_Stream {
    file: File,
}

impl File_Stream {
    fn new(file: File) -> File_Stream {
        return File_Stream { file };
    }
}

fn map_std_io(err: std::io::Error) -> Io_Error {
    match err.kind() {
        std::io::ErrorKind::UnexpectedEof => return Io_Error::Unexpected_EOF,
        std::io::ErrorKind::PermissionDenied => return Io_Error::Permission_Denied,
        std::io::ErrorKind::InvalidInput => return Io_Error::Invalid_Offset,
        std::io::ErrorKind::WouldBlock => return Io_Error::No_Progress,
        _ => return Io_Error::Unknown,
    }
}

fn map_os_error(err: std::io::Error) -> Error {
    match err.kind() {
        std::io::ErrorKind::NotFound => return Error::Os(Os_Error::Not_Exist),
        std::io::ErrorKind::AlreadyExists => return Error::Os(Os_Error::Already_Exists),
        std::io::ErrorKind::PermissionDenied => return Error::Os(Os_Error::Permission_Denied),
        _ => return Error::Os(Os_Error::Other),
    }
}

impl Stream for File_Stream {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Io_Error> {
        match self.file.read(buf) {
            Ok(0) => return Err(Io_Error::EOF),
            Ok(n) => return Ok(n),
            Err(err) => return Err(map_std_io(err)),
        }
    }

    fn write(&mut self, data: &[u8]) -> Result<usize, Io_Error> {
        match self.file.write(data) {
            Ok(n) => return Ok(n),
            Err(err) => return Err(map_std_io(err)),
        }
    }

    fn seek(&mut self, offset: i64, whence: Seek_From) -> Result<i64, Io_Error> {
        let from = match whence {
            Seek_From::Start => SeekFrom::Start(offset as u64),
            Seek_From::Current => SeekFrom::Current(offset),
            Seek_From::End => SeekFrom::End(offset),
        };
        match self.file.seek(from) {
            Ok(pos) => return Ok(pos as i64),
            Err(err) => return Err(map_std_io(err)),
        }
    }

    fn size(&mut self) -> Result<i64, Io_Error> {
        match self.file.metadata() {
            Ok(meta) => return Ok(meta.len() as i64),
            Err(err) => return Err(map_std_io(err)),
        }
    }

    fn flush(&mut self) -> Result<(), Io_Error> {
        match self.file.flush() {
            Ok(()) => return Ok(()),
            Err(err) => return Err(map_std_io(err)),
        }
    }

    fn truncate(&mut self, length: i64) -> Result<(), Io_Error> {
        if length < 0 {
            return Err(Io_Error::Invalid_Offset);
        }
        match self.file.set_len(length as u64) {
            Ok(()) => return Ok(()),
            Err(err) => return Err(map_std_io(err)),
        }
    }

    fn read_at(&mut self, buf: &mut [u8], offset: i64) -> Result<usize, Io_Error> {
        if offset < 0 {
            return Err(Io_Error::Invalid_Offset);
        }
        let saved = match self.seek(0, Seek_From::Current) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        match self.seek(offset, Seek_From::Start) {
            Ok(_) => {}
            Err(err) => return Err(err),
        }
        let mut done: usize = 0;
        while done < buf.len() {
            match self.file.read(&mut buf[done..]) {
                Ok(0) => {
                    if done == 0 {
                        let _ = self.seek(saved, Seek_From::Start);
                        return Err(Io_Error::EOF);
                    }
                    break;
                }
                Ok(n) => {
                    done += n;
                }
                Err(err) => {
                    let _ = self.seek(saved, Seek_From::Start);
                    return Err(map_std_io(err));
                }
            }
        }
        let _ = self.seek(saved, Seek_From::Start);
        return Ok(done);
    }
}

/// Path-backed file state associated with a writer.
pub struct Disk {
    /// Final archive path.
    pub path: String,
    /// Temporary rewrite path.
    pub temp_path: String,
    /// Journal sidecar path.
    pub journal_path: String,
    /// Target archive stream (for updates).
    pub target: Option<Shared_Stream>,
    /// Temporary file stream.
    pub temp: Option<Shared_Stream>,
    /// Whether syncing is skipped.
    pub no_sync: bool,
}

fn disk_paths(path: &str) -> (String, String, String) {
    let temp_path = format!("{}{}", path, TEMP_SUFFIX);
    let journal_path = format!("{}{}", path, JOURNAL_SUFFIX);
    return (path.to_string(), temp_path, journal_path);
}

fn open_rw(path: &str, create: bool, truncate: bool) -> Result<File, Error> {
    let mut opts = OpenOptions::new();
    opts.read(true).write(true);
    if create {
        opts.create(true);
    }
    if truncate {
        opts.truncate(true);
    }
    match opts.open(path) {
        Ok(file) => return Ok(file),
        Err(err) => return Err(map_os_error(err)),
    }
}

fn open_read(path: &str) -> Result<File, Error> {
    match File::open(path) {
        Ok(file) => return Ok(file),
        Err(err) => return Err(map_os_error(err)),
    }
}

/// Opens a path reader stream, applying a valid crash journal as an overlay.
pub fn open_view(path: &str) -> Result<(Shared_Stream, i64, Vec<Range>), Error> {
    let file = match open_read(path) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let mut shared = Shared_Stream::new(Box::new(File_Stream::new(file)));
    let mut length = match shared.size() {
        Ok(v) => v,
        Err(err) => return Err(Error::Io(err)),
    };
    let (_, _, journal_path) = disk_paths(path);
    let check = match journal_check(&journal_path, &mut shared, length) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let mut ranges: Vec<Range> = Vec::new();
    if check.1 && check.2 {
        if let Some(journal) = check.0 {
            length = journal.old_length;
            ranges = match journal_ranges(&journal_path, &journal) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
        }
    }
    return Ok((shared, length, ranges));
}

/// Starts a path create in a temp sidecar file.
pub fn disk_create(sw: &mut Writer, path: &str, no_sync: bool) -> Result<Shared_Stream, Error> {
    let (p, temp_path, journal_path) = disk_paths(path);
    let file = match open_rw(&temp_path, true, true) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let shared = Shared_Stream::new(Box::new(File_Stream::new(file)));
    sw.disk = Some(Disk {
        path: p,
        temp_path,
        journal_path,
        target: None,
        temp: Some(shared.clone_handle()),
        no_sync,
    });
    return Ok(shared);
}

/// Opens a path update target, recovers its journal and clears stale temps.
pub fn disk_update(sw: &mut Writer, path: &str) -> Result<Shared_Stream, Error> {
    let (p, temp_path, journal_path) = disk_paths(path);
    let file = match open_rw(&path, false, false) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let mut shared = Shared_Stream::new(Box::new(File_Stream::new(file)));
    let size = match shared.size() {
        Ok(v) => v,
        Err(err) => return Err(Error::Io(err)),
    };
    match recover(&mut shared, &journal_path, size) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    match fs::remove_file(&temp_path) {
        Ok(()) => {}
        Err(err) => {
            if err.kind() != std::io::ErrorKind::NotFound {
                return Err(map_os_error(err));
            }
        }
    }
    sw.disk = Some(Disk {
        path: p,
        temp_path,
        journal_path,
        target: Some(shared.clone_handle()),
        temp: None,
        no_sync: false,
    });
    return Ok(shared);
}

/// Creates or truncates the rewrite temp file and returns its stream.
pub fn disk_rewrite(sw: &mut Writer) -> Result<Shared_Stream, Error> {
    let disk = match sw.disk.as_mut() {
        Some(value) => value,
        None => return Err(Error::Os(Os_Error::Other)),
    };
    let file = match open_rw(&disk.temp_path, true, true) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let shared = Shared_Stream::new(Box::new(File_Stream::new(file)));
    disk.temp = Some(shared.clone_handle());
    return Ok(shared);
}

/// Publishes a temp file over its target path.
pub fn disk_publish(sw: &mut Writer) -> Result<(), Error> {
    let disk = match sw.disk.as_mut() {
        Some(value) => value,
        None => return Ok(()),
    };
    if disk.temp.is_none() {
        return Ok(());
    }
    if !disk.no_sync {
        let _ = disk.temp.as_mut().unwrap().flush();
    }
    match replace_file(&disk.temp_path, &disk.path) {
        Ok(()) => {
            disk.temp = None;
            return Ok(());
        }
        Err(err) => return Err(map_os_error(err)),
    }
}

#[cfg(not(windows))]
fn replace_file(temp: &str, target: &str) -> std::io::Result<()> {
    return fs::rename(temp, target);
}

#[cfg(windows)]
fn replace_file(temp: &str, target: &str) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;

    const MOVEFILE_REPLACE_EXISTING: u32 = 0x0000_0001;
    const MOVEFILE_WRITE_THROUGH: u32 = 0x0000_0008;

    #[link(name = "kernel32")]
    extern "system" {
        fn MoveFileExW(
            lp_existing_file_name: *const u16,
            lp_new_file_name: *const u16,
            dw_flags: u32,
        ) -> i32;
    }

    let mut from_wide: Vec<u16> = Vec::with_capacity(temp.len() + 1);
    for unit in std::ffi::OsStr::new(temp).encode_wide() {
        from_wide.push(unit);
    }
    from_wide.push(0);
    let mut to_wide: Vec<u16> = Vec::with_capacity(target.len() + 1);
    for unit in std::ffi::OsStr::new(target).encode_wide() {
        to_wide.push(unit);
    }
    to_wide.push(0);
    let ok = unsafe {
        MoveFileExW(
            from_wide.as_ptr(),
            to_wide.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if ok == 0 {
        return Err(std::io::Error::last_os_error());
    }
    return Ok(());
}

/// Closes path state, removing an unpublished temp file.
pub fn disk_close(sw: &mut Writer) {
    if let Some(disk) = sw.disk.take() {
        if disk.temp.is_some() {
            let _ = fs::remove_file(&disk.temp_path);
        }
        drop(disk.temp);
        drop(disk.target);
    }
    return;
}

/// Truncates the temp file (rewrite) or target file (in-place update).
pub fn disk_truncate(sw: &mut Writer, length: i64) -> Result<(), Error> {
    let disk = match sw.disk.as_mut() {
        Some(value) => value,
        None => return Ok(()),
    };
    let stream = if disk.temp.is_some() {
        disk.temp.as_mut()
    } else {
        disk.target.as_mut()
    };
    match stream {
        Some(value) => match value.truncate(length) {
            Ok(()) => {
                if !disk.no_sync {
                    let _ = value.flush();
                }
                return Ok(());
            }
            Err(err) => return Err(Error::Io(err)),
        },
        None => return Ok(()),
    }
}

/// Syncs the target and removes the journal after an in-place commit.
pub fn disk_settle(sw: &mut Writer) -> Result<(), Error> {
    let disk = match sw.disk.as_mut() {
        Some(value) => value,
        None => return Ok(()),
    };
    if let Some(target) = disk.target.as_mut() {
        let _ = target.flush();
    }
    match fs::remove_file(&disk.journal_path) {
        Ok(()) => {}
        Err(err) => {
            if err.kind() != std::io::ErrorKind::NotFound {
                return Err(map_os_error(err));
            }
        }
    }
    return Ok(());
}

///
pub fn disk_restore(sw: &mut Writer, old_length: i64, ranges: &[Range]) -> Result<(), Error> {
    let disk = match sw.disk.as_mut() {
        Some(value) => value,
        None => return Ok(()),
    };
    let mut target = match disk.target.clone() {
        Some(value) => value,
        None => return Ok(()),
    };
    match restore_ranges(&mut target, old_length, ranges) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    match fs::remove_file(&disk.journal_path) {
        Ok(()) => {}
        Err(err) => {
            if err.kind() != std::io::ErrorKind::NotFound {
                return Err(map_os_error(err));
            }
        }
    }
    return Ok(());
}

fn restore_ranges(
    target: &mut Shared_Stream,
    old_length: i64,
    ranges: &[Range],
) -> Result<(), Error> {
    let size = match target.size() {
        Ok(v) => v,
        Err(err) => return Err(Error::Io(err)),
    };
    if size != old_length {
        match target.truncate(old_length) {
            Ok(()) => {}
            Err(err) => return Err(Error::Io(err)),
        }
    }
    let mut i: usize = 0;
    while i < ranges.len() {
        let r = &ranges[i];
        match target.seek(r.offset, Seek_From::Start) {
            Ok(_) => {}
            Err(err) => return Err(Error::Io(err)),
        }
        match write_full(target, &r.data) {
            Ok(_) => {}
            Err(err) => return Err(Error::Io(err)),
        }
        i += 1;
    }
    let _ = target.flush();
    return Ok(());
}

/// Writes the crash journal sidecar for a path update.
pub fn disk_journal(
    sw: &mut Writer,
    old_length: i64,
    check_end: i64,
    ranges: &[Range],
) -> Result<(), Error> {
    if ranges.len() > JOURNAL_RANGES_MAX || check_end < 0 || check_end > old_length {
        return Err(Error::General(
            crate::common::General_Error::Incompatible_Options,
        ));
    }
    let disk = match sw.disk.as_ref() {
        Some(value) => value,
        None => return Err(Error::Os(Os_Error::Other)),
    };
    let journal_path = disk.journal_path.clone();
    let mut target = match disk.target.clone() {
        Some(value) => value,
        None => return Err(Error::Os(Os_Error::Other)),
    };
    let mut floor: i64 = 0;
    let mut i: usize = 0;
    while i < ranges.len() {
        let r = &ranges[i];
        if r.offset < 0 || r.data.len() as i64 > old_length - r.offset {
            return Err(Error::General(
                crate::common::General_Error::Incompatible_Options,
            ));
        }
        if r.offset < check_end {
            let mut end = r.offset + r.data.len() as i64;
            if end > check_end {
                end = check_end;
            }
            if end > floor {
                floor = end;
            }
        }
        i += 1;
    }
    let mut tail = check_end - floor;
    if tail > JOURNAL_TAIL_MAX {
        tail = JOURNAL_TAIL_MAX;
    }
    let tail_crc = match file_crc(&mut target, check_end - tail, tail) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let mut record: Vec<u8> = Vec::new();
    record.extend_from_slice(JOURNAL_MAGIC);
    put_u64(&mut record, old_length as u64);
    put_u64(&mut record, check_end as u64);
    put_u32(&mut record, tail as u32);
    put_u32(&mut record, tail_crc);
    put_u32(&mut record, ranges.len() as u32);
    i = 0;
    while i < ranges.len() {
        put_u64(&mut record, ranges[i].offset as u64);
        put_u64(&mut record, ranges[i].data.len() as u64);
        put_u32(&mut record, crc32::crc32(&ranges[i].data, 0));
        i += 1;
    }
    let table_crc = crc32::crc32(&record, 0);
    put_u32(&mut record, table_crc);
    i = 0;
    while i < ranges.len() {
        record.extend_from_slice(&ranges[i].data);
        i += 1;
    }
    let mut file = match OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(&journal_path)
    {
        Ok(value) => value,
        Err(err) => return Err(map_os_error(err)),
    };
    match file.write_all(&record) {
        Ok(()) => {}
        Err(err) => {
            let _ = fs::remove_file(&journal_path);
            return Err(map_os_error(err));
        }
    }
    match file.flush() {
        Ok(()) => {}
        Err(err) => {
            let _ = fs::remove_file(&journal_path);
            return Err(map_os_error(err));
        }
    }
    return Ok(());
}

struct Journal_Range {
    offset: i64,
    length: i64,
    crc: u32,
    position: usize,
}

struct Journal {
    old_length: i64,
    check_end: i64,
    ranges: Vec<Journal_Range>,
}

fn journal_check(
    path: &str,
    target: &mut Shared_Stream,
    size: i64,
) -> Result<(Option<Journal>, bool, bool), Error> {
    let data = match fs::read(path) {
        Ok(value) => value,
        Err(err) => {
            if err.kind() == std::io::ErrorKind::NotFound {
                return Ok((None, false, false));
            }
            return Err(map_os_error(err));
        }
    };
    let journal_size = data.len() as i64;
    if journal_size < (JOURNAL_FIXED_SIZE + 4) as i64 {
        return Ok((None, true, false));
    }
    let mut magic_ok = true;
    let mut i: usize = 0;
    while i < 8 {
        if data[i] != JOURNAL_MAGIC[i] {
            magic_ok = false;
            break;
        }
        i += 1;
    }
    if !magic_ok {
        return Ok((None, true, false));
    }
    let count = get_u32(&data, 32) as usize;
    if count > JOURNAL_RANGES_MAX {
        return Ok((None, true, false));
    }
    let table = JOURNAL_FIXED_SIZE + count * JOURNAL_RANGE_SIZE;
    if journal_size < (table + 4) as i64 {
        return Ok((None, true, false));
    }
    if get_u32(&data, table) != crc32::crc32(&data[..table], 0) {
        return Ok((None, true, false));
    }
    let old_length = get_u64(&data, 8);
    let check_end = get_u64(&data, 16);
    let tail = get_u32(&data, 24) as i64;
    if old_length > i64::MAX as u64
        || check_end > old_length
        || check_end > size as u64
        || tail > check_end as i64
        || tail > JOURNAL_TAIL_MAX
    {
        return Ok((None, true, false));
    }
    let mut journal = Journal {
        old_length: old_length as i64,
        check_end: check_end as i64,
        ranges: Vec::new(),
    };
    let mut position = (table + 4) as i64;
    let mut k: usize = 0;
    while k < count {
        let at = JOURNAL_FIXED_SIZE + k * JOURNAL_RANGE_SIZE;
        let offset = get_u64(&data, at);
        let length = get_u64(&data, at + 8);
        let crc = get_u32(&data, at + 16);
        if offset > old_length || length > old_length - offset {
            return Ok((None, true, false));
        }
        let range = Journal_Range {
            offset: offset as i64,
            length: length as i64,
            crc,
            position: position as usize,
        };
        if range.offset < journal.check_end
            && range.offset + range.length > journal.check_end - tail
        {
            return Ok((None, true, false));
        }
        if range.length > journal_size - position {
            return Ok((None, true, false));
        }
        position += range.length;
        journal.ranges.push(range);
        k += 1;
    }
    if position != journal_size {
        return Ok((None, true, false));
    }
    let tail_crc = match file_crc(target, journal.check_end as i64 - tail, tail) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    if tail_crc != get_u32(&data, 28) {
        return Ok((Some(journal), true, false));
    }
    let mut j: usize = 0;
    while j < journal.ranges.len() {
        let r = &journal.ranges[j];
        let start = r.position;
        let end = start + r.length as usize;
        if end > data.len() {
            return Ok((Some(journal), true, false));
        }
        let value = crc32::crc32(&data[start..end], 0);
        if value != r.crc {
            return Ok((Some(journal), true, false));
        }
        j += 1;
    }
    return Ok((Some(journal), true, true));
}

fn journal_ranges(path: &str, journal: &Journal) -> Result<Vec<Range>, Error> {
    if journal.ranges.is_empty() {
        return Ok(Vec::new());
    }
    let data = match fs::read(path) {
        Ok(value) => value,
        Err(err) => return Err(map_os_error(err)),
    };
    let mut ranges: Vec<Range> = Vec::new();
    let mut i: usize = 0;
    while i < journal.ranges.len() {
        let r = &journal.ranges[i];
        let start = r.position;
        let end = start + r.length as usize;
        if end > data.len() {
            return Err(Error::Io(Io_Error::Unexpected_EOF));
        }
        let bytes = data[start..end].to_vec();
        if crc32::crc32(&bytes, 0) != r.crc {
            return Err(Error::Io(Io_Error::Unexpected_EOF));
        }
        ranges.push(Range {
            offset: r.offset,
            data: bytes,
        });
        i += 1;
    }
    return Ok(ranges);
}

fn recover(target: &mut Shared_Stream, journal_path: &str, size: i64) -> Result<(), Error> {
    let check = match journal_check(journal_path, target, size) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    if !check.1 {
        return Ok(());
    }
    if check.2 {
        if let Some(journal) = check.0 {
            if !journal.ranges.is_empty() || journal.old_length < size {
                let ranges = match journal_ranges(journal_path, &journal) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                match restore_ranges(target, journal.old_length, &ranges) {
                    Ok(_) => {}
                    Err(err) => return Err(err),
                };
            }
        }
    }
    match fs::remove_file(journal_path) {
        Ok(()) => {}
        Err(err) => {
            if err.kind() != std::io::ErrorKind::NotFound {
                return Err(map_os_error(err));
            }
        }
    }
    return Ok(());
}

fn file_crc(target: &mut Shared_Stream, offset: i64, length: i64) -> Result<u32, Error> {
    let mut crc: u32 = 0;
    let mut done: i64 = 0;
    let mut buf = [0u8; 4096];
    while done < length {
        let mut n = length - done;
        if n > buf.len() as i64 {
            n = buf.len() as i64;
        }
        match read_full_at(target, &mut buf[..n as usize], offset + done) {
            Ok(()) => {}
            Err(err) => return Err(Error::Io(err)),
        }
        crc = crc32::crc32(&buf[..n as usize], crc);
        done += n;
    }
    return Ok(crc);
}
