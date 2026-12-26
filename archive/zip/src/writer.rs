//! ZIP archive writer, streaming encoder and updater.

use crate::cipher::{self, Cipher, Cipher_Kind};
use crate::codec;
use crate::common::*;
use crate::crypto;
use crate::error::{
    compress_error, compress_general, general_error, io_error, zip_error, Compress_General_Error,
    Error, General_Error, Io_Error, Zip_Error,
};
use crate::format::*;
use crate::io::{write_full, Seek_From, Stream, Stream_Mode, Stream_Mode_Set, Vec_Stream};
use crate::reader::{self, Reader};
use std::collections::HashMap;
use std::path::Path;

const WRITE_CHUNK_SIZE: usize = 256 * 1024;
const ZIP16_MAX: u64 = 0xFFFF;
const ZIP32_MAX: u64 = 0xFFFF_FFFF;
const ZIP64_LOCAL_LIMIT: i64 = 0xF000_0000;
const MADE_BY_VERSION: u8 = 63;
const AES_VERSION: u16 = 2;
const AES_STRENGTH: u8 = 3;
const AES_SALT_SIZE: usize = 16;
const AES_VERIFIER_SIZE: usize = 2;
const AES_MAC_SIZE: usize = 10;
const AES_OVERHEAD: i64 = 28;
const AES_VERSION_NEEDED: u16 = 51;
const CIPHER_BUFFER_SIZE: usize = 64 * 1024;
const AES_KEY_SIZE_256: usize = 32;
const LZMA_SDK_VERSION: [u8; 2] = [19, 0];
const NTFS_EPOCH_DELTA: u64 = 116_444_736_000_000_000;
const COPY_CHUNK_SIZE: usize = 64 * 1024;
const TEMP_SUFFIX: &str = "-temp";
const JOURNAL_SUFFIX: &str = "-journal";

/// How a writer is operating.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Writer_Mode {
    /// New archive on a stream.
    Stream,
    /// New archive at a path.
    CreatePath,
    /// Existing archive on a stream, appending.
    UpdateStream,
    /// Existing archive at a path, appending or rewriting.
    UpdatePath,
}

/// A slot for a member during an update.
#[derive(Clone, Debug, Default)]
pub(crate) struct Update_Slot {
    pub central: usize,
    pub record: i64,
    pub header: i64,
    pub data_end: i64,
    pub raw_name: Vec<u8>,
    pub name: String,
    pub next: i64,
    pub old: bool,
    pub renamed: bool,
    pub removed: bool,
    pub directory: bool,
}

/// Output destination for the writer.
pub(crate) enum Writer_Sink<'a> {
    /// Direct caller stream.
    Stream { stream: &'a mut dyn Stream },
    /// In-memory path buffer.
    Buffer {
        stream: Vec_Stream,
        temp: String,
        target: String,
    },
}

impl<'a> Stream for Writer_Sink<'a> {
    fn query(&mut self) -> Stream_Mode_Set {
        return match self {
            Writer_Sink::Stream { stream } => stream.query(),
            Writer_Sink::Buffer { stream, .. } => stream.query(),
        };
    }
    fn read(&mut self, p: &mut [u8]) -> (usize, Io_Error) {
        return match self {
            Writer_Sink::Stream { stream } => stream.read(p),
            Writer_Sink::Buffer { stream, .. } => stream.read(p),
        };
    }
    fn write(&mut self, p: &[u8]) -> (usize, Io_Error) {
        return match self {
            Writer_Sink::Stream { stream } => stream.write(p),
            Writer_Sink::Buffer { stream, .. } => stream.write(p),
        };
    }
    fn read_at(&mut self, p: &mut [u8], offset: i64) -> (usize, Io_Error) {
        return match self {
            Writer_Sink::Stream { stream } => stream.read_at(p, offset),
            Writer_Sink::Buffer { stream, .. } => stream.read_at(p, offset),
        };
    }
    fn seek(&mut self, offset: i64, whence: Seek_From) -> (i64, Io_Error) {
        return match self {
            Writer_Sink::Stream { stream } => stream.seek(offset, whence),
            Writer_Sink::Buffer { stream, .. } => stream.seek(offset, whence),
        };
    }
    fn size(&mut self) -> (i64, Io_Error) {
        return match self {
            Writer_Sink::Stream { stream } => stream.size(),
            Writer_Sink::Buffer { stream, .. } => stream.size(),
        };
    }
    fn flush(&mut self) -> Io_Error {
        return match self {
            Writer_Sink::Stream { stream } => stream.flush(),
            Writer_Sink::Buffer { stream, .. } => stream.flush(),
        };
    }
}

/// A parsed pending member while writing.
struct Pending_Entry {
    name: Vec<u8>,
    comment: String,
    link_target: String,
    r#type: Entry_Type,
    method: Method,
    level: i32,
    flags: Flags,
    utf8: bool,
    external: u32,
    dos_time: u16,
    dos_date: u16,
    unix_time: i32,
    has_unix_time: bool,
    ntfs: [u64; 3],
    has_ntfs: bool,
    uid: i64,
    gid: i64,
    has_owner: bool,
    crc: u32,
    size: i64,
    compressed: i64,
    header: i64,
    offset: i64,
    local_zip64: bool,
    final_: bool,
    password: String,
}

impl Pending_Entry {
    fn new() -> Pending_Entry {
        return Pending_Entry {
            name: Vec::new(),
            comment: String::new(),
            link_target: String::new(),
            r#type: Entry_Type::Regular,
            method: Method::Deflate,
            level: 6,
            flags: Flags(0),
            utf8: false,
            external: 0,
            dos_time: 0,
            dos_date: 0,
            unix_time: 0,
            has_unix_time: false,
            ntfs: [0; 3],
            has_ntfs: false,
            uid: 0,
            gid: 0,
            has_owner: false,
            crc: 0,
            size: 0,
            compressed: 0,
            header: 0,
            offset: 0,
            local_zip64: false,
            final_: false,
            password: String::new(),
        };
    }
}

/// A writer of a ZIP archive.
pub struct Writer<'a> {
    /// Writer options.
    pub options: Writer_Options,
    mode: Writer_Mode,
    sink: Writer_Sink<'a>,
    seekable: bool,
    offset: i64,
    end: i64,
    base: i64,
    count: i64,
    archive_in: i64,
    central: Vec<u8>,
    header: Vec<u8>,
    name: Vec<u8>,
    cipher_buffer: Vec<u8>,
    password: String,
    err: Option<Error>,
    committed: bool,
    active: bool,
    path_target: String,
    path_temp: String,
    old: Reader,
    old_bytes: Vec<u8>,
    old_length: i64,
    old_count: i64,
    old_comment: String,
    slots: Vec<Update_Slot>,
    heads: HashMap<String, usize>,
    journaled: bool,
    modified: bool,
    comment_set: bool,
    /// Timezone used for DOS local timestamps.
    pub zone: Option<Zone>,
}

/// Opens a new zip archive on a stream.
pub fn create_from_stream<'a>(
    stream: &'a mut dyn Stream,
    options: Writer_Options,
) -> Result<Writer<'a>, Error> {
    match check_options(&options) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let deterministic = options.deterministic;
    let writer_password = options.password.clone();
    let modes = stream.query();
    if !modes.contains(Stream_Mode::Write) {
        return Err(Error::Io(Io_Error::Unsupported));
    }
    let mut seekable = false;
    let mut offset: i64 = 0;
    if modes.contains(Stream_Mode::Seek) {
        let pos = stream.seek(0, Seek_From::Current);
        if pos.1 == Io_Error::None && pos.0 >= 0 {
            seekable = true;
            offset = pos.0;
        }
    }
    let zone = if options.deterministic {
        None
    } else {
        Some(Zone::cet())
    };
    return Ok(Writer {
        options,
        mode: Writer_Mode::Stream,
        sink: Writer_Sink::Stream { stream },
        seekable,
        offset,
        end: offset,
        base: 0,
        count: 0,
        archive_in: 0,
        central: Vec::new(),
        header: Vec::new(),
        name: Vec::new(),
        cipher_buffer: Vec::new(),
        password: writer_password,
        err: None,
        committed: false,
        active: true,
        path_target: String::new(),
        path_temp: String::new(),
        old: Reader::default(),
        old_bytes: Vec::new(),
        old_length: 0,
        old_count: 0,
        old_comment: String::new(),
        slots: Vec::new(),
        heads: HashMap::new(),
        journaled: false,
        modified: false,
        comment_set: false,
        zone: if deterministic {
            None
        } else {
            Some(Zone::cet())
        },
    });
}

/// Creates a new zip archive at `path`.
pub fn create_from_path(path: &str, options: Writer_Options) -> Result<Writer<'static>, Error> {
    match check_options(&options) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let deterministic = options.deterministic;
    let writer_password = options.password.clone();
    let temp = format!("{}{}", path, TEMP_SUFFIX);
    match std::fs::File::create(&temp) {
        Ok(_) => {}
        Err(_) => return Err(Error::Io(Io_Error::Unknown)),
    }
    let zone = if options.deterministic {
        None
    } else {
        Some(Zone::cet())
    };
    let _ = zone;
    return Ok(Writer {
        options,
        mode: Writer_Mode::CreatePath,
        sink: Writer_Sink::Buffer {
            stream: Vec_Stream::new(),
            temp: temp.clone(),
            target: path.to_string(),
        },
        seekable: true,
        offset: 0,
        end: 0,
        base: 0,
        count: 0,
        archive_in: 0,
        central: Vec::new(),
        header: Vec::new(),
        name: Vec::new(),
        cipher_buffer: Vec::new(),
        password: writer_password,
        err: None,
        committed: false,
        active: true,
        path_target: path.to_string(),
        path_temp: temp,
        old: Reader::default(),
        old_bytes: Vec::new(),
        old_length: 0,
        old_count: 0,
        old_comment: String::new(),
        slots: Vec::new(),
        heads: HashMap::new(),
        journaled: false,
        modified: false,
        comment_set: false,
        zone: if deterministic {
            None
        } else {
            Some(Zone::cet())
        },
    });
}

/// Opens an existing archive on a stream for appending.
pub fn update_from_stream<'a>(
    stream: &'a mut dyn Stream,
    options: Writer_Options,
) -> Result<Writer<'a>, Error> {
    match check_options(&options) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let modes = stream.query();
    if !modes.contains(Stream_Mode::Write)
        || !modes.contains(Stream_Mode::Seek)
        || !modes.contains(Stream_Mode::Read)
    {
        return Err(general_error(General_Error::Not_Seekable));
    }
    let size_res = stream.size();
    if size_res.1 != Io_Error::None {
        return Err(general_error(General_Error::Not_Seekable));
    }
    let size = size_res.0;
    let seek_res = stream.seek(0, Seek_From::Start);
    if seek_res.1 != Io_Error::None {
        return Err(general_error(General_Error::Not_Seekable));
    }
    let mut old_bytes = vec![0u8; size as usize];
    let mut done: usize = 0;
    let mut stalls: u32 = 0;
    while done < old_bytes.len() {
        let rr = stream.read(&mut old_bytes[done..]);
        if rr.0 > 0 {
            done += rr.0;
            stalls = 0;
        }
        if rr.1 == Io_Error::EOF || rr.1 == Io_Error::Unexpected_EOF {
            return Err(zip_error(Zip_Error::End_Not_Found));
        }
        if rr.1 != Io_Error::None {
            return Err(Error::Io(rr.1));
        }
        if rr.0 == 0 {
            stalls += 1;
            if stalls > 100 {
                return Err(Error::Io(Io_Error::No_Progress));
            }
        }
    }
    let old = match Reader::open_from_vec(old_bytes.clone(), options.options.clone()) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let old_comment = match std::str::from_utf8(&old.raw_comment) {
        Ok(s) => s.to_string(),
        Err(_) => String::from_utf8_lossy(&old.raw_comment).into_owned(),
    };
    let deterministic = options.deterministic;
    let writer_password = options.password.clone();
    let mut opts = options;
    if opts.comment.is_empty() {
        opts.comment = old_comment.clone();
    }
    let comment_set = opts.comment != old_comment;
    let old_length = old_bytes.len() as i64;
    let old_count = old.records.len() as i64;
    let old_dir = old.directory.clone();
    let old_order = old.order.clone();
    let mut writer = Writer {
        options: opts,
        mode: Writer_Mode::UpdateStream,
        sink: Writer_Sink::Stream { stream },
        seekable: true,
        offset: old_length,
        end: old_length,
        base: old.base,
        count: old_count,
        archive_in: 0,
        central: Vec::new(),
        header: Vec::new(),
        name: Vec::new(),
        cipher_buffer: Vec::new(),
        password: writer_password,
        err: None,
        committed: false,
        active: true,
        path_target: String::new(),
        path_temp: String::new(),
        old,
        old_bytes,
        old_length,
        old_count,
        old_comment,
        slots: Vec::new(),
        heads: HashMap::new(),
        journaled: false,
        modified: false,
        comment_set,
        zone: if deterministic {
            None
        } else {
            Some(Zone::cet())
        },
    };
    let _ = old_dir;
    match writer.init_slots_from_old(&old_order) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    // Position the stream at the append point.
    let seek = writer.sink.seek(old_length, Seek_From::Start);
    if seek.1 != Io_Error::None {
        return Err(general_error(General_Error::Not_Seekable));
    }
    return Ok(writer);
}

/// Opens an existing archive at `path` for appending or rewriting.
pub fn update_from_path(path: &str, options: Writer_Options) -> Result<Writer<'static>, Error> {
    match check_options(&options) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let old_bytes = match std::fs::read(path) {
        Ok(d) => d,
        Err(_) => return Err(Error::Io(Io_Error::Unknown)),
    };
    let mut old = match Reader::open_from_vec(old_bytes.clone(), options.options.clone()) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    old.zone = if options.deterministic {
        None
    } else {
        Some(Zone::cet())
    };
    let old_comment = old.comment.clone();
    let deterministic = options.deterministic;
    let writer_password = options.password.clone();
    let mut opts = options;
    if opts.comment.is_empty() {
        opts.comment = old_comment.clone();
    }
    let comment_set = opts.comment != old_comment;
    let old_length = old_bytes.len() as i64;
    let old_count = old.records.len() as i64;
    let old_order = old.order.clone();
    let base = old.base;
    let temp = format!("{}{}", path, TEMP_SUFFIX);
    let mut buf_stream = Vec_Stream::new();
    buf_stream.data = old_bytes.clone();
    buf_stream.position = old_bytes.len();
    let mut writer = Writer {
        options: opts,
        mode: Writer_Mode::UpdatePath,
        sink: Writer_Sink::Buffer {
            stream: buf_stream,
            temp: temp.clone(),
            target: path.to_string(),
        },
        seekable: true,
        offset: old_length,
        end: old_length,
        base,
        count: old_count,
        archive_in: 0,
        central: Vec::new(),
        header: Vec::new(),
        name: Vec::new(),
        cipher_buffer: Vec::new(),
        password: writer_password,
        err: None,
        committed: false,
        active: true,
        path_target: path.to_string(),
        path_temp: temp,
        old,
        old_bytes,
        old_length,
        old_count,
        old_comment,
        slots: Vec::new(),
        heads: HashMap::new(),
        journaled: false,
        modified: false,
        comment_set,
        zone: if deterministic {
            None
        } else {
            Some(Zone::cet())
        },
    };
    match writer.init_slots_from_old(&old_order) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    return Ok(writer);
}

fn check_options(options: &Writer_Options) -> Result<(), Error> {
    match resolve_method(
        options.method,
        options.level,
        Entry_Options {
            method: options.method,
            level: options.level,
            password: None,
            replace: false,
        },
    ) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    if options.comment.len() > 0xFFFF {
        return Err(zip_error(Zip_Error::Field_Too_Long));
    }
    if let Err(err) = check_password(&options.password, options.deterministic) {
        return Err(general_error(err));
    }
    if let Err(err) = check_aes_password(&options.password) {
        return Err(zip_error(err));
    }
    return Ok(());
}

fn resolve_method(
    default_method: Method,
    default_level: Option<i32>,
    entry: Entry_Options,
) -> Result<(Method, i32), Error> {
    let chosen = if default_method != Method::Unknown {
        default_method
    } else {
        Method::Deflate
    };
    let wanted = if entry.method != Method::Unknown {
        entry.method
    } else {
        chosen
    };
    let mut requested = entry.level;
    if requested.is_none() && wanted == chosen {
        requested = default_level;
    }
    return match wanted {
        Method::Store => Ok((Method::Store, 0)),
        Method::Deflate | Method::Deflate64 => {
            let level = match requested {
                Some(v) => v,
                None => 6,
            };
            let mut clamped = level;
            if clamped < 0 {
                clamped = 0;
            }
            if clamped > 10 {
                clamped = 10;
            }
            if wanted == Method::Deflate {
                Ok((Method::Deflate, clamped))
            } else {
                Ok((Method::Deflate64, clamped))
            }
        }
        Method::BZip2 => {
            let mut level = match requested {
                Some(v) => v,
                None => 9,
            };
            if level < 1 {
                level = 1;
            }
            if level > 9 {
                level = 9;
            }
            Ok((Method::BZip2, level))
        }
        Method::LZMA => {
            let mut level = match requested {
                Some(v) => v,
                None => 6,
            };
            if level < 0 {
                level = 0;
            }
            if level > 9 {
                level = 9;
            }
            Ok((Method::LZMA, level))
        }
        Method::XZ => {
            let mut level = match requested {
                Some(v) => v,
                None => 6,
            };
            if level < 0 {
                level = 0;
            }
            if level > 9 {
                level = 9;
            }
            Ok((Method::XZ, level))
        }
        Method::PPMd_I => {
            let mut level = match requested {
                Some(v) => v,
                None => 5,
            };
            if level < 0 {
                level = 0;
            }
            if level > 9 {
                level = 9;
            }
            Ok((Method::PPMd_I, level))
        }
        _ => Err(general_error(General_Error::Unsupported_Method)),
    };
}

fn method_number(method: Method) -> u16 {
    return match method {
        Method::Store => 0,
        Method::Deflate => 8,
        Method::Deflate64 => 9,
        Method::BZip2 => 12,
        Method::LZMA => 14,
        Method::XZ => 95,
        Method::PPMd_I => 98,
        _ => 0xFFFF,
    };
}

fn unix_mode_bits(kind: Entry_Type) -> u32 {
    return unix_type_bits(kind);
}

fn is_ascii_bytes(b: &[u8]) -> bool {
    let mut i: usize = 0;
    while i < b.len() {
        if b[i] >= 0x80 {
            return false;
        }
        i += 1;
    }
    return true;
}

fn put_u16(buf: &mut Vec<u8>, v: u16) {
    let b = v.to_le_bytes();
    buf.extend_from_slice(&b);
    return;
}

fn put_u32(buf: &mut Vec<u8>, v: u32) {
    let b = v.to_le_bytes();
    buf.extend_from_slice(&b);
    return;
}

fn put_u64(buf: &mut Vec<u8>, v: u64) {
    let b = v.to_le_bytes();
    buf.extend_from_slice(&b);
    return;
}

impl<'a> Writer<'a> {
    /// Returns whether the writer is active and not committed.
    fn ready(&self) -> Result<(), Error> {
        if !self.active || self.committed {
            return Err(Error::Io(Io_Error::Closed));
        }
        match self.err {
            Some(err) => return Err(err),
            None => return Ok(()),
        }
    }

    fn init_slots_from_old(&mut self, old_order: &[usize]) -> Result<(), Error> {
        let mut k: usize = 0;
        while k < old_order.len() {
            let rec_index = old_order[k];
            let rec = self.old.records[rec_index];
            let path_bytes = &self.old.names[rec.path..rec.path + rec.path_length];
            let raw = path_bytes.to_vec();
            let name = clean_member_path(&String::from_utf8_lossy(path_bytes));
            let central_res = self.old.central(rec_index);
            let (header_central, name_bytes, extra, _comment) = match central_res {
                Ok(v) => v,
                Err(_) => return Err(zip_error(Zip_Error::Invalid_Central_Directory)),
            };
            let mut fi = File_Info::default();
            fill_info(
                &mut fi,
                &header_central,
                name_bytes,
                extra,
                &[],
                self.old.zone.as_ref(),
            );
            let mut data_end = 0i64;
            if let Ok((_local, _lextra, data_offset)) =
                self.old.local(&rec, name_bytes, &header_central)
            {
                data_end = data_offset + rec.compressed_size;
                if header_central.flags.contains(Flags::Data_Descriptor) {
                    data_end += self.descriptor_length(rec_index, data_end);
                }
            }
            self.link_slot(Update_Slot {
                central: rec.central,
                record: rec_index as i64,
                header: rec.local_offset,
                data_end,
                raw_name: raw,
                name,
                next: -1,
                old: true,
                renamed: false,
                removed: false,
                directory: fi.r#type == Entry_Type::Directory,
            });
            k += 1;
        }
        return Ok(());
    }

    fn descriptor_length(&self, record_index: usize, data_end: i64) -> i64 {
        let rec = self.old.records[record_index];
        let mut avail = rec.end - data_end;
        if avail > 24 {
            avail = 24;
        }
        if avail <= 0 {
            return 0;
        }
        let mut buf = [0u8; 24];
        if self
            .old
            .store
            .read(&mut buf[..avail as usize], data_end)
            .is_err()
        {
            return 0;
        }
        let header = match self.old.central(record_index) {
            Ok((h, _n, _e, _c)) => h,
            Err(_) => return avail,
        };
        let layouts = [(true, false), (true, true), (false, false), (false, true)];
        let mut li: usize = 0;
        while li < layouts.len() {
            let signed = layouts[li].0;
            let wide = layouts[li].1;
            let start = if signed { 4usize } else { 0 };
            let size = start + 4 + if wide { 16 } else { 8 };
            if size as i64 > avail {
                li += 1;
                continue;
            }
            if signed && u32_at(&buf[..size], 0) != SIG_DESCRIPTOR {
                li += 1;
                continue;
            }
            if u32_at(&buf[..size], start) != header.crc32 {
                li += 1;
                continue;
            }
            let compressed: u64;
            let uncompressed: u64;
            if wide {
                compressed = u64_at(&buf[..size], start + 4);
                uncompressed = u64_at(&buf[..size], start + 12);
            } else {
                compressed = u32_at(&buf[..size], start + 4) as u64;
                uncompressed = u32_at(&buf[..size], start + 8) as u64;
            }
            if compressed == rec.compressed_size as u64 && uncompressed == rec.size as u64 {
                return size as i64;
            }
            li += 1;
        }
        return avail;
    }

    fn link_slot(&mut self, mut slot: Update_Slot) {
        let index = self.slots.len() as i64;
        if let Some(head) = self.heads.get(&slot.name) {
            slot.next = *head as i64;
        }
        self.slots.push(slot);
        let name = self.slots[index as usize].name.clone();
        self.heads.insert(name, index as usize);
        return;
    }

    fn entry_name(&mut self, path: &str, directory: bool) -> Result<(), Error> {
        self.name.clear();
        let stripped = strip_volume(path);
        self.name.extend_from_slice(stripped.as_bytes());
        let bytes = self.name.clone();
        let mut start: usize = 0;
        loop {
            if start < bytes.len() && bytes[start] == b'/' {
                start += 1;
            } else if start + 1 < bytes.len() && bytes[start] == b'.' && bytes[start + 1] == b'/' {
                start += 2;
            } else {
                break;
            }
        }
        let mut stop = bytes.len();
        while stop > start && bytes[stop - 1] == b'/' {
            stop -= 1;
        }
        let cleaned = &bytes[start..stop];
        if cleaned.is_empty() || cleaned == b"." || cleaned.contains(&0) {
            return Err(zip_error(Zip_Error::Invalid_Name));
        }
        let text = match std::str::from_utf8(cleaned) {
            Ok(s) => s,
            Err(_) => return Err(zip_error(Zip_Error::Invalid_Name)),
        };
        let mut parts = text.split('/');
        loop {
            match parts.next() {
                Some(part) => {
                    if part == ".." {
                        return Err(general_error(General_Error::Unsafe_Path));
                    }
                }
                None => break,
            }
        }
        self.name.clear();
        self.name.extend_from_slice(cleaned);
        if directory {
            self.name.push(b'/');
        }
        if self.name.len() > 0xFFFF {
            return Err(zip_error(Zip_Error::Field_Too_Long));
        }
        return Ok(());
    }

    fn prepare(
        &mut self,
        p: &mut Pending_Entry,
        fi: &File_Info,
        data: &mut Entry_Data,
        options: &Entry_Options,
    ) -> Result<(), Error> {
        p.r#type = if fi.r#type == Entry_Type::Unknown {
            Entry_Type::Regular
        } else {
            fi.r#type
        };
        match p.r#type {
            Entry_Type::Regular | Entry_Type::Directory | Entry_Type::Symlink => {}
            _ => return Err(general_error(General_Error::Unsupported_Entry)),
        }
        match self.entry_name(&fi.path, p.r#type == Entry_Type::Directory) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        p.name = self.name.clone();
        if fi.comment.len() > 0xFFFF {
            return Err(zip_error(Zip_Error::Field_Too_Long));
        }
        p.comment = fi.comment.clone();
        let (method, level) =
            match resolve_method(self.options.method, self.options.level, options.clone()) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
        p.method = method;
        p.level = level;
        let derived_password_res = entry_password(
            &options.password,
            &self.password,
            self.options.deterministic,
        );
        let derived_password = match derived_password_res {
            Ok(v) => v,
            Err(e) => return Err(general_error(e)),
        };
        p.password = derived_password;
        if p.r#type == Entry_Type::Directory {
            p.password = String::new();
        }
        let aes_check = check_aes_password(&p.password);
        match aes_check {
            Ok(()) => {}
            Err(e) => return Err(zip_error(e)),
        }
        match data {
            Entry_Data::Bytes(bytes) => {
                if p.r#type != Entry_Type::Regular && !bytes.is_empty() {
                    return Err(general_error(General_Error::Incompatible_Options));
                }
                p.size = bytes.len() as i64;
            }
            Entry_Data::Reader(reader) => {
                if p.r#type != Entry_Type::Regular {
                    return Err(general_error(General_Error::Incompatible_Options));
                }
                p.size = fi.size;
                if p.size < 0 {
                    let r: &mut &mut dyn Stream = reader;
                    let size_res = r.size();
                    if size_res.1 == Io_Error::None && size_res.0 >= 0 {
                        p.size = size_res.0;
                    } else {
                        p.size = -1;
                    }
                }
            }
            Entry_Data::None => {}
        }
        if p.r#type == Entry_Type::Symlink {
            if fi.link_target.is_empty() {
                return Err(general_error(General_Error::Incompatible_Options));
            }
            if fi.link_target.len() > LINK_TARGET_MAX {
                return Err(general_error(General_Error::Limit_Exceeded));
            }
            p.link_target = fi.link_target.clone();
            p.size = fi.link_target.len() as i64;
        }
        if p.r#type != Entry_Type::Regular || p.size == 0 {
            p.method = Method::Store;
            p.level = 0;
        }
        let mut mode = fi.unix_mode;
        if mode == 0 {
            if fi.dos_attributes != 0 {
                let mut attr = fi.dos_attributes;
                if p.r#type == Entry_Type::Directory {
                    attr |= DOS_DIRECTORY;
                }
                mode = unix_mode_from_dos(attr);
            } else if p.r#type == Entry_Type::Directory {
                mode = 0o755;
            } else if p.r#type == Entry_Type::Symlink {
                mode = 0o777;
            } else {
                mode = 0o644;
            }
        }
        mode = (mode & UNIX_PERMISSION_MASK) | unix_mode_bits(p.r#type);
        let mut attributes = fi.dos_attributes & 0xFF;
        if attributes == 0 {
            attributes = dos_attributes_from_unix(mode, p.r#type);
        }
        if p.r#type == Entry_Type::Directory {
            attributes |= DOS_DIRECTORY;
        }
        p.external = (mode << 16) | attributes;
        let mut mtime = fi.modification_time;
        let mut atime = fi.access_time;
        let mut ctime = fi.creation_time;
        if self.options.deterministic {
            mtime = unix_nanos(DOS_EPOCH, 0);
            atime = 0;
            ctime = 0;
        }
        let zone = if self.options.deterministic {
            None
        } else {
            self.zone.clone()
        };
        let dos = dos_time_from_unix(mtime, zone.as_ref());
        p.dos_time = dos.0;
        p.dos_date = dos.1;
        let seconds = floor_seconds(mtime);
        if seconds >= i32::MIN as i64 && seconds <= i32::MAX as i64 {
            p.unix_time = seconds as i32;
            p.has_unix_time = true;
        }
        if atime != 0 && ctime != 0 {
            p.ntfs = [
                filetime_from_unix(mtime),
                filetime_from_unix(atime),
                filetime_from_unix(ctime),
            ];
            p.has_ntfs = p.ntfs[0] != 0 && p.ntfs[1] != 0 && p.ntfs[2] != 0;
        }
        if !self.options.deterministic && fi.uid >= 0 && fi.gid >= 0 && (fi.uid > 0 || fi.gid > 0) {
            p.uid = fi.uid;
            p.gid = fi.gid;
            p.has_owner = true;
        }
        p.utf8 = !is_ascii_bytes(&p.name) || !is_ascii_bytes(p.comment.as_bytes());
        return Ok(());
    }

    /// Adds a regular file by name.
    pub fn write_entry(
        &mut self,
        name: &str,
        mut data: Entry_Data,
        options: Entry_Options,
    ) -> Result<(), Error> {
        let mut fi = File_Info::default();
        fi.path = name.to_string();
        fi.r#type = Entry_Type::Regular;
        fi.modification_time = current_time_nanos();
        match &mut data {
            Entry_Data::Bytes(bytes) => fi.size = bytes.len() as i64,
            Entry_Data::Reader(reader) => {
                fi.size = -1;
                let r: &mut &mut dyn Stream = reader;
                let s = r.size();
                if s.1 == Io_Error::None && s.0 >= 0 {
                    fi.size = s.0;
                }
            }
            Entry_Data::None => fi.size = 0,
        }
        return self.write_entry_with_info(&fi, data, options);
    }

    /// Adds a member described by `fi`.
    pub fn write_entry_with_info(
        &mut self,
        fi: &File_Info,
        mut data: Entry_Data,
        options: Entry_Options,
    ) -> Result<(), Error> {
        match self.ready() {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let mut p = Pending_Entry::new();
        match self.prepare(&mut p, fi, &mut data, &options) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if self.mode != Writer_Mode::UpdatePath && self.mode != Writer_Mode::UpdateStream {
            let start = self.offset;
            let result = self.write_member(&mut p, data);
            match result {
                Ok(()) => return Ok(()),
                Err(err) => {
                    if self.offset != start {
                        self.err = Some(err);
                    }
                    return Err(err);
                }
            }
        }
        // Update modes: reserve a slot first.
        let name_clean = clean_member_path(&String::from_utf8_lossy(&p.name));
        if let Some(head) = self.heads.get(&name_clean).copied() {
            if !options.replace {
                return Err(general_error(General_Error::Exists));
            }
            if self.mode != Writer_Mode::UpdatePath {
                return Err(general_error(General_Error::Incompatible_Options));
            }
            let mut i = head as i64;
            while i >= 0 {
                let slot = &self.slots[i as usize];
                if !slot.old {
                    return Err(general_error(General_Error::Exists));
                }
                i = slot.next;
            }
        }
        let raw_name = p.name.clone();
        let directory = p.r#type == Entry_Type::Directory;
        let new_slot_index = self.slots.len();
        self.slots.push(Update_Slot {
            raw_name,
            name: name_clean.clone(),
            record: -1,
            next: -1,
            old: false,
            directory,
            ..Update_Slot::default()
        });
        match self.journal_begin() {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let start = self.offset;
        // Record where this member's central record will begin.
        let central_start = self.central.len();
        let result = self.write_member(&mut p, data);
        match result {
            Ok(()) => {}
            Err(err) => {
                self.slots.pop();
                if self.offset != start {
                    self.err = Some(err);
                }
                return Err(err);
            }
        }
        self.slots[new_slot_index].central = central_start;
        self.slots[new_slot_index].header = p.header;
        self.slots[new_slot_index].data_end = self.offset;
        if let Some(head) = self.heads.get(&name_clean).copied() {
            let mut i = head as i64;
            while i >= 0 {
                let next = self.slots[i as usize].next;
                self.slots[i as usize].removed = true;
                i = next;
            }
            self.heads.remove(&name_clean);
            self.modified = true;
        }
        let slot = self.slots.remove(new_slot_index);
        self.link_slot(slot);
        return Ok(());
    }

    fn write_member(&mut self, p: &mut Pending_Entry, mut data: Entry_Data) -> Result<(), Error> {
        if p.r#type == Entry_Type::Symlink {
            let target = p.link_target.clone();
            return self.write_one_shot(p, target.as_bytes());
        }
        let mut store_large = false;
        match &mut data {
            Entry_Data::Bytes(bytes) => {
                if p.method == Method::Store || p.size <= ONE_SHOT_MAX {
                    return self.write_one_shot(p, bytes);
                }
            }
            Entry_Data::Reader(reader) => {
                if p.size >= 0 && p.size <= ONE_SHOT_MAX {
                    let mut buffer = Vec::new();
                    let r: &mut &mut dyn Stream = reader;
                    match self.read_all_sized(*r, p.size, &mut buffer) {
                        Ok(value) => value,
                        Err(err) => return Err(err),
                    };
                    return self.write_one_shot(p, &buffer);
                }
                store_large = true;
            }
            Entry_Data::None => {
                return self.write_one_shot(p, &[]);
            }
        }
        let _ = store_large;
        return self.write_streamed(p, data);
    }

    fn read_all_sized(
        &mut self,
        reader: &mut dyn Stream,
        size: i64,
        out: &mut Vec<u8>,
    ) -> Result<(), Error> {
        if size > i64::MAX / 2 {
            return Err(Error::Io(Io_Error::Unknown));
        }
        let mut source = Source::Reader {
            reader,
            start: 0,
            rewindable: false,
        };
        let mut data = vec![0u8; size as usize];
        let mut done: usize = 0;
        while done < data.len() {
            let rr = source.read(&mut data[done..]);
            if rr.0 > 0 {
                done += rr.0;
            }
            if rr.1 == Io_Error::EOF || rr.1 == Io_Error::Unexpected_EOF {
                return Err(zip_error(Zip_Error::Size_Mismatch));
            }
            if rr.1 != Io_Error::None {
                return Err(Error::Io(rr.1));
            }
            if done == data.len() {
                break;
            }
        }
        let mut probe = [0u8; 1];
        let pr = source.read(&mut probe);
        if pr.0 > 0 {
            return Err(zip_error(Zip_Error::Size_Mismatch));
        }
        if pr.1 != Io_Error::EOF && pr.1 != Io_Error::None {
            return Err(Error::Io(pr.1));
        }
        *out = data;
        return Ok(());
    }

    fn write_one_shot(&mut self, p: &mut Pending_Entry, input: &[u8]) -> Result<(), Error> {
        p.size = input.len() as i64;
        p.crc = crypto::crc32(input, 0);
        let mut head: Vec<u8> = Vec::new();
        let mut packed: Vec<u8> = Vec::new();
        let mut payload: &[u8] = input;
        if p.method != Method::Store {
            match self.compress_oneshot(p, input, &mut packed, &mut head) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            if ((head.len() + packed.len()) as i64) < p.size {
                payload = &packed;
            } else {
                head.clear();
                p.method = Method::Store;
                p.level = 0;
            }
        }
        p.compressed = (head.len() + payload.len()) as i64;
        if !p.password.is_empty() {
            p.compressed += AES_OVERHEAD;
        }
        p.header = self.offset;
        p.offset = self.offset - self.base;
        p.local_zip64 = p.size >= ZIP32_MAX as i64 || p.compressed >= ZIP32_MAX as i64;
        p.final_ = true;
        set_flags(p);
        match self.local_header(p) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let header_bytes = self.header.clone();
        match self.emit(&header_bytes) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let mut cipher = Cipher::default();
        let result = self.write_one_shot_body(p, &mut cipher, &head, payload);
        cipher.destroy();
        match result {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        match self.progress(p, p.size, p.compressed) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        return self.add_central(p);
    }

    fn write_one_shot_body(
        &mut self,
        p: &mut Pending_Entry,
        cipher: &mut Cipher,
        head: &[u8],
        payload: &[u8],
    ) -> Result<(), Error> {
        match self.encrypt_begin(cipher, &p.password) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if cipher.kind == Cipher_Kind::AES {
            match self.encrypt_emit(cipher, head) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            match self.encrypt_emit(cipher, payload) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
        } else {
            match self.emit(head) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            match self.emit(payload) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
        }
        match self.encrypt_end(cipher) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        return Ok(());
    }

    fn compress_oneshot(
        &mut self,
        p: &mut Pending_Entry,
        input: &[u8],
        packed: &mut Vec<u8>,
        head: &mut Vec<u8>,
    ) -> Result<(), Error> {
        let options = self.options.options.clone();
        match p.method {
            Method::Deflate => codec::compress_deflate(input, p.level, false, &options, packed),
            Method::Deflate64 => codec::compress_deflate(input, p.level, true, &options, packed),
            Method::BZip2 => codec::compress_bzip2(input, p.level, &options, packed),
            Method::LZMA => {
                let props = match codec::compress_lzma(input, p.level, &options, packed) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                head.extend_from_slice(&LZMA_SDK_VERSION);
                head.push(5);
                head.push(0);
                head.extend_from_slice(&props);
                Ok(())
            }
            Method::XZ => codec::compress_xz(input, p.level, &options, packed),
            Method::PPMd_I => {
                let props = match codec::compress_ppmd(input, p.level, &options, packed) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                head.extend_from_slice(&props);
                Ok(())
            }
            _ => Err(general_error(General_Error::Unsupported_Method)),
        }
    }

    fn write_streamed(&mut self, p: &mut Pending_Entry, mut data: Entry_Data) -> Result<(), Error> {
        let mut source = match &mut data {
            Entry_Data::Bytes(bytes) => Source::Bytes {
                data: bytes,
                pos: 0,
            },
            Entry_Data::Reader(reader) => {
                let r: &mut &mut dyn Stream = reader;
                let mut start = 0i64;
                let mut rewindable = false;
                let q = r.query();
                if q.contains(Stream_Mode::Seek) {
                    let pos = r.seek(0, Seek_From::Current);
                    if pos.1 == Io_Error::None && pos.0 >= 0 {
                        start = pos.0;
                        rewindable = true;
                    }
                }
                Source::Reader {
                    reader: &mut **r,
                    start,
                    rewindable,
                }
            }
            Entry_Data::None => Source::Bytes { data: &[], pos: 0 },
        };
        let expected = p.size;
        p.header = self.offset;
        p.offset = self.offset - self.base;
        p.local_zip64 = expected < 0 || expected >= ZIP64_LOCAL_LIMIT;
        if !self.seekable {
            p.flags.insert(Flags::Data_Descriptor);
        }
        set_flags(p);
        match self.local_header(p) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let header_bytes = self.header.clone();
        match self.emit(&header_bytes) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let data_start = self.offset;
        let mut cipher = Cipher::default();
        let result = self.stream_encoded_member(p, &mut source, &mut cipher, expected, data_start);
        cipher.destroy();
        match result {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        return Ok(());
    }

    fn stream_encoded_member(
        &mut self,
        p: &mut Pending_Entry,
        source: &mut Source,
        cipher: &mut Cipher,
        expected: i64,
        data_start: i64,
    ) -> Result<(), Error> {
        let options = self.options.options.clone();
        let interval = options.progress_interval();
        let mut chunk = vec![0u8; WRITE_CHUNK_SIZE];
        let mut crc: u32 = 0;
        let mut total: i64 = 0;
        let mut reported: i64 = 0;
        let mut mid_reports: usize = 0;
        match self.encrypt_begin(cipher, &p.password) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let compressed_so_far: i64;
        let encode_result: Result<(), Error>;
        {
            let mut sink = Member_Sink {
                sink: &mut self.sink,
                cipher,
                offset: &mut self.offset,
                end: &mut self.end,
                buffer: &mut self.cipher_buffer,
                count: 0,
                error: None,
            };
            encode_result = match p.method {
                Method::Store => encode_store_stream(
                    source,
                    &mut chunk,
                    &mut crc,
                    &mut total,
                    expected,
                    &mut sink,
                    interval,
                    &mut reported,
                    &mut mid_reports,
                ),
                Method::Deflate | Method::Deflate64 => {
                    let raw64 = p.method == Method::Deflate64;
                    encode_deflate_stream(
                        source,
                        &mut chunk,
                        &mut crc,
                        &mut total,
                        expected,
                        &mut sink,
                        raw64,
                        p.level,
                        &options,
                        interval,
                        &mut reported,
                        &mut mid_reports,
                    )
                }
                Method::BZip2 => encode_bzip2_stream(
                    source,
                    &mut chunk,
                    &mut crc,
                    &mut total,
                    expected,
                    &mut sink,
                    p.level,
                    &options,
                    interval,
                    &mut reported,
                    &mut mid_reports,
                ),
                Method::LZMA => encode_lzma_stream(
                    source,
                    &mut chunk,
                    &mut crc,
                    &mut total,
                    expected,
                    &mut sink,
                    p.level,
                    &options,
                    p.size,
                    interval,
                    &mut reported,
                    &mut mid_reports,
                ),
                Method::XZ => encode_xz_stream(
                    source,
                    &mut chunk,
                    &mut crc,
                    &mut total,
                    expected,
                    &mut sink,
                    p.level,
                    &options,
                    interval,
                    &mut reported,
                    &mut mid_reports,
                ),
                Method::PPMd_I => encode_ppmd_stream(
                    source,
                    &mut chunk,
                    &mut crc,
                    &mut total,
                    expected,
                    &mut sink,
                    p.level,
                    &options,
                    p.size,
                    interval,
                    &mut reported,
                    &mut mid_reports,
                ),
                _ => Err(general_error(General_Error::Unsupported_Method)),
            };
            compressed_so_far = sink.count;
            let sink_err = sink.error.take();
            drop(sink);
            match sink_err {
                Some(err) => return Err(err),
                None => {}
            }
        }
        match encode_result {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        p.size = total;
        p.crc = crc;
        if p.method != Method::Store
            && compressed_so_far >= total
            && self.seekable
            && source.is_rewindable()
        {
            match self.rewrite_stored(
                p, source, data_start, &mut chunk, cipher, &mut crc, &mut total,
            ) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            crc = p.crc;
            total = p.size;
            mid_reports = 0;
        } else {
            p.compressed = compressed_so_far;
        }
        if expected >= 0 && total != expected {
            return Err(zip_error(Zip_Error::Size_Mismatch));
        }
        p.size = total;
        p.crc = crc;
        if !p.password.is_empty() {
            match self.encrypt_end(cipher) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            p.compressed += AES_OVERHEAD;
        }
        if !p.local_zip64 && (p.size >= ZIP32_MAX as i64 || p.compressed >= ZIP32_MAX as i64) {
            return Err(zip_error(Zip_Error::Too_Large));
        }
        p.final_ = true;
        set_flags(p);
        if self.seekable {
            match self.patch_local(p) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
        } else {
            match self.write_descriptor(p) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
        }
        let mut k: usize = 0;
        while k < mid_reports {
            match self.progress(p, p.size, p.compressed) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            k += 1;
        }
        match self.progress(p, p.size, p.compressed) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        return self.add_central(p);
    }

    fn rewrite_stored(
        &mut self,
        p: &mut Pending_Entry,
        source: &mut Source,
        data_start: i64,
        chunk: &mut [u8],
        cipher: &mut Cipher,
        crc_out: &mut u32,
        total_out: &mut i64,
    ) -> Result<(), Error> {
        let seek = self.sink.seek(data_start, Seek_From::Start);
        if seek.1 != Io_Error::None {
            return Err(Error::Io(seek.1));
        }
        self.offset = data_start;
        self.end = self.offset;
        match self.encrypt_begin(cipher, &p.password) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if let Source::Reader { reader, start, .. } = source {
            let sk = reader.seek(*start, Seek_From::Start);
            if sk.1 != Io_Error::None {
                return Err(Error::Io(sk.1));
            }
        }
        if let Source::Bytes { pos, .. } = source {
            *pos = 0;
        }
        let mut crc: u32 = 0;
        let mut total: i64 = 0;
        loop {
            let rr = source.read(chunk);
            if rr.0 > 0 {
                let sl = &chunk[..rr.0];
                crc = crypto::crc32(sl, crc);
                total += rr.0 as i64;
                if total > p.size {
                    return Err(zip_error(Zip_Error::Size_Mismatch));
                }
                if cipher.kind == Cipher_Kind::AES {
                    match self.encrypt_emit(cipher, sl) {
                        Ok(value) => value,
                        Err(err) => return Err(err),
                    };
                } else {
                    match self.emit(sl) {
                        Ok(value) => value,
                        Err(err) => return Err(err),
                    };
                }
            }
            if rr.1 == Io_Error::EOF {
                break;
            }
            if rr.1 != Io_Error::None {
                return Err(Error::Io(rr.1));
            }
        }
        if total != p.size {
            return Err(zip_error(Zip_Error::Size_Mismatch));
        }
        if crc != p.crc {
            return Err(zip_error(Zip_Error::CRC_Mismatch));
        }
        p.method = Method::Store;
        p.level = 0;
        p.compressed = p.size;
        *crc_out = crc;
        *total_out = total;
        return Ok(());
    }

    fn patch_local(&mut self, p: &mut Pending_Entry) -> Result<(), Error> {
        match self.local_header(p) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let header = self.header.clone();
        let sk = self.sink.seek(p.header, Seek_From::Start);
        if sk.1 != Io_Error::None {
            return Err(Error::Io(sk.1));
        }
        match self.emit(&header) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let sk2 = self.sink.seek(self.offset, Seek_From::Start);
        if sk2.1 != Io_Error::None {
            return Err(Error::Io(sk2.1));
        }
        return Ok(());
    }

    fn write_descriptor(&mut self, p: &mut Pending_Entry) -> Result<(), Error> {
        let mut buf = Vec::new();
        put_u32(&mut buf, SIG_DESCRIPTOR);
        put_u32(&mut buf, header_crc(p));
        if p.local_zip64 {
            put_u64(&mut buf, p.compressed as u64);
            put_u64(&mut buf, p.size as u64);
        } else {
            put_u32(&mut buf, p.compressed as u32);
            put_u32(&mut buf, p.size as u32);
        }
        return self.emit(&buf);
    }

    fn local_header(&mut self, p: &Pending_Entry) -> Result<(), Error> {
        let mut extra_len: usize = 0;
        if p.local_zip64 {
            extra_len += 20;
        }
        if p.has_unix_time {
            extra_len += 9;
        }
        if p.has_owner {
            extra_len += 4 + owner_size(p);
        }
        if !p.password.is_empty() {
            extra_len += 4 + 7;
        }
        self.header.clear();
        let known = p.final_ && !p.flags.contains(Flags::Data_Descriptor);
        put_u32(&mut self.header, SIG_LOCAL);
        put_u16(&mut self.header, version_needed(p));
        put_u16(&mut self.header, p.flags.bits());
        put_u16(
            &mut self.header,
            if p.password.is_empty() {
                method_number(p.method)
            } else {
                99
            },
        );
        put_u16(&mut self.header, p.dos_time);
        put_u16(&mut self.header, p.dos_date);
        if known {
            put_u32(&mut self.header, header_crc(p));
            if !p.local_zip64 {
                put_u32(&mut self.header, p.compressed as u32);
                put_u32(&mut self.header, p.size as u32);
            } else {
                put_u32(&mut self.header, 0xFFFF_FFFF);
                put_u32(&mut self.header, 0xFFFF_FFFF);
            }
        } else if p.local_zip64 {
            put_u32(&mut self.header, 0);
            put_u32(&mut self.header, 0xFFFF_FFFF);
            put_u32(&mut self.header, 0xFFFF_FFFF);
        } else {
            put_u32(&mut self.header, 0);
            put_u32(&mut self.header, 0);
            put_u32(&mut self.header, 0);
        }
        put_u16(&mut self.header, p.name.len() as u16);
        put_u16(&mut self.header, extra_len as u16);
        self.header.extend_from_slice(&p.name);
        if p.local_zip64 {
            put_u16(&mut self.header, Extra_ID::Zip64 as u16);
            put_u16(&mut self.header, 16);
            put_u64(&mut self.header, if known { p.size as u64 } else { 0 });
            put_u64(
                &mut self.header,
                if known { p.compressed as u64 } else { 0 },
            );
        }
        if p.has_unix_time {
            put_u16(&mut self.header, Extra_ID::Timestamp as u16);
            put_u16(&mut self.header, 5);
            self.header.push(1);
            put_u32(&mut self.header, p.unix_time as u32);
        }
        if p.has_owner {
            put_owner(&mut self.header, p);
        }
        if !p.password.is_empty() {
            put_aes_extra(&mut self.header, p);
        }
        return Ok(());
    }

    fn add_central(&mut self, p: &Pending_Entry) -> Result<(), Error> {
        let mut zip64_len: usize = 0;
        if p.size >= ZIP32_MAX as i64 {
            zip64_len += 8;
        }
        if p.compressed >= ZIP32_MAX as i64 {
            zip64_len += 8;
        }
        if p.offset >= ZIP32_MAX as i64 {
            zip64_len += 8;
        }
        let mut extra_len: usize = 0;
        if zip64_len > 0 {
            extra_len += 4 + zip64_len;
        }
        if p.has_unix_time {
            extra_len += 9;
        }
        if p.has_ntfs {
            extra_len += 36;
        }
        if p.has_owner {
            extra_len += 4 + owner_size(p);
        }
        if !p.password.is_empty() {
            extra_len += 11;
        }
        put_u32(&mut self.central, SIG_CENTRAL);
        self.central.push(MADE_BY_VERSION);
        self.central.push(Host::Unix as u8);
        put_u16(&mut self.central, version_needed(p));
        put_u16(&mut self.central, p.flags.bits());
        put_u16(
            &mut self.central,
            if p.password.is_empty() {
                method_number(p.method)
            } else {
                99
            },
        );
        put_u16(&mut self.central, p.dos_time);
        put_u16(&mut self.central, p.dos_date);
        put_u32(&mut self.central, header_crc(p));
        put_u32(&mut self.central, p.compressed.min(ZIP32_MAX as i64) as u32);
        put_u32(&mut self.central, p.size.min(ZIP32_MAX as i64) as u32);
        put_u16(&mut self.central, p.name.len() as u16);
        put_u16(&mut self.central, extra_len as u16);
        put_u16(&mut self.central, p.comment.len() as u16);
        put_u16(&mut self.central, 0);
        put_u16(&mut self.central, 0);
        put_u32(&mut self.central, p.external);
        put_u32(&mut self.central, p.offset.min(ZIP32_MAX as i64) as u32);
        self.central.extend_from_slice(&p.name);
        if zip64_len > 0 {
            put_u16(&mut self.central, Extra_ID::Zip64 as u16);
            put_u16(&mut self.central, zip64_len as u16);
            if p.size >= ZIP32_MAX as i64 {
                put_u64(&mut self.central, p.size as u64);
            }
            if p.compressed >= ZIP32_MAX as i64 {
                put_u64(&mut self.central, p.compressed as u64);
            }
            if p.offset >= ZIP32_MAX as i64 {
                put_u64(&mut self.central, p.offset as u64);
            }
        }
        if p.has_unix_time {
            put_u16(&mut self.central, Extra_ID::Timestamp as u16);
            put_u16(&mut self.central, 5);
            self.central.push(1);
            put_u32(&mut self.central, p.unix_time as u32);
        }
        if p.has_ntfs {
            put_u16(&mut self.central, Extra_ID::NTFS as u16);
            put_u16(&mut self.central, 32);
            put_u32(&mut self.central, 0);
            put_u16(&mut self.central, 1);
            put_u16(&mut self.central, 24);
            let mut k: usize = 0;
            while k < 3 {
                put_u64(&mut self.central, p.ntfs[k]);
                k += 1;
            }
        }
        if p.has_owner {
            put_owner(&mut self.central, p);
        }
        if !p.password.is_empty() {
            put_aes_extra(&mut self.central, p);
        }
        self.central.extend_from_slice(p.comment.as_bytes());
        self.count += 1;
        self.archive_in += p.size;
        return Ok(());
    }

    fn encrypt_begin(&mut self, cipher: &mut Cipher, password: &str) -> Result<(), Error> {
        cipher.destroy();
        if password.is_empty() {
            return Ok(());
        }
        if self.cipher_buffer.len() < CIPHER_BUFFER_SIZE {
            self.cipher_buffer.resize(CIPHER_BUFFER_SIZE, 0);
        }
        let mut head = [0u8; AES_SALT_SIZE + AES_VERIFIER_SIZE];
        crypto::rand_bytes(&mut head[..AES_SALT_SIZE]);
        let mut derived = vec![0u8; 2 * AES_KEY_SIZE_256 + AES_VERIFIER_SIZE];
        cipher::derive_aes_keys(password.as_bytes(), &head[..AES_SALT_SIZE], &mut derived);
        head[AES_SALT_SIZE..].copy_from_slice(&derived[2 * AES_KEY_SIZE_256..]);
        cipher.init_aes(&derived[..2 * AES_KEY_SIZE_256], AES_KEY_SIZE_256);
        crypto::zero_bytes(&mut derived);
        let head_copy = head;
        match self.emit(&head_copy) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        return Ok(());
    }

    fn encrypt_emit(&mut self, cipher: &mut Cipher, p: &[u8]) -> Result<(), Error> {
        if cipher.kind != Cipher_Kind::AES {
            return self.emit(p);
        }
        let mut done: usize = 0;
        while done < p.len() {
            let mut n = p.len() - done;
            if n > self.cipher_buffer.len() {
                n = self.cipher_buffer.len();
            }
            self.cipher_buffer[..n].copy_from_slice(&p[done..done + n]);
            let mut chunk = self.cipher_buffer[..n].to_vec();
            cipher.encrypt(&mut chunk);
            match self.emit(&chunk) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            done += n;
        }
        return Ok(());
    }

    fn encrypt_end(&mut self, cipher: &mut Cipher) -> Result<(), Error> {
        if cipher.kind != Cipher_Kind::AES {
            return Ok(());
        }
        let mut mac = [0u8; 20];
        match cipher.finish_aes_mac(&mut mac) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        let tag = mac[..AES_MAC_SIZE].to_vec();
        return self.emit(&tag);
    }

    fn emit(&mut self, p: &[u8]) -> Result<(), Error> {
        match write_full(&mut self.sink, p) {
            Ok(()) => {}
            Err(err) => {
                let wrapped = Error::Io(err);
                self.err = Some(wrapped);
                return Err(wrapped);
            }
        }
        self.offset += p.len() as i64;
        if self.offset > self.end {
            self.end = self.offset;
        }
        return Ok(());
    }

    fn progress(&mut self, p: &Pending_Entry, bytes_in: i64, bytes_out: i64) -> Result<(), Error> {
        let options = self.options.options.clone();
        let handler = match options.progress {
            Some(h) => h,
            None => return Ok(()),
        };
        let progress = Progress {
            bytes_in,
            bytes_out,
            total_in: p.size,
            total_out: if p.final_ { p.compressed } else { -1 },
            member: String::from_utf8_lossy(&p.name).into_owned(),
            member_index: self.count as i32,
            member_count: -1,
            archive_in: self.archive_in + bytes_in,
            archive_total_in: -1,
        };
        if handler.progress(&progress) {
            return Err(compress_error(compress_general(
                Compress_General_Error::Canceled,
            )));
        }
        return Ok(());
    }

    /// Finishes the archive.
    pub fn commit(&mut self) -> Result<(), Error> {
        if self.committed {
            return Ok(());
        }
        match self.ready() {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let result = self.commit_inner();
        match result {
            Ok(()) => {
                self.committed = true;
                return Ok(());
            }
            Err(err) => {
                self.err = Some(err);
                return Err(err);
            }
        }
    }

    fn commit_inner(&mut self) -> Result<(), Error> {
        match self.mode {
            Writer_Mode::Stream | Writer_Mode::CreatePath => {
                match self.commit_archive(&[]) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                if self.mode == Writer_Mode::CreatePath {
                    match self.publish_path() {
                        Ok(value) => value,
                        Err(err) => return Err(err),
                    };
                }
                return Ok(());
            }
            Writer_Mode::UpdateStream | Writer_Mode::UpdatePath => {
                return self.commit_update();
            }
        }
    }

    fn commit_update(&mut self) -> Result<(), Error> {
        if self.modified {
            return self.commit_rewrite();
        }
        if self.count != self.old_count || self.comment_set {
            match self.check_old_extents() {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            match self.journal_begin() {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            let old_directory = self.old.directory.clone();
            match self.commit_archive(&old_directory) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            if self.mode == Writer_Mode::UpdatePath {
                match self.publish_path() {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
            }
        }
        if self.journaled {
            self.journal_remove();
            self.journaled = false;
        }
        return Ok(());
    }

    fn journal_begin(&mut self) -> Result<(), Error> {
        if self.mode != Writer_Mode::UpdatePath || self.journaled {
            return Ok(());
        }
        let journal_path = format!("{}{}", self.path_target, JOURNAL_SUFFIX);
        let mut record = [0u8; 40];
        record[..8].copy_from_slice(b"ARCJOURN");
        put_u64_le(&mut record[8..16], self.old_length as u64);
        put_u64_le(&mut record[16..24], self.old_length as u64);
        let tail_len = self.old_length.min(64 * 1024);
        put_u32_le(&mut record[24..28], tail_len as u32);
        let tail_start = self.old_length - tail_len;
        let tail = &self.old_bytes[tail_start as usize..];
        put_u32_le(&mut record[28..32], crypto::crc32(tail, 0));
        put_u32_le(&mut record[32..36], 0);
        let sum = crypto::crc32(&record[..36], 0);
        put_u32_le(&mut record[36..40], sum);
        match std::fs::write(&journal_path, &record) {
            Ok(()) => {}
            Err(_) => return Err(Error::Io(Io_Error::Unknown)),
        }
        self.journaled = true;
        return Ok(());
    }

    fn journal_remove(&mut self) {
        let journal_path = format!("{}{}", self.path_target, JOURNAL_SUFFIX);
        let _ = std::fs::remove_file(journal_path);
        return;
    }

    fn check_old_extents(&self) -> Result<(), Error> {
        let size = self.old.store.size;
        let slack = LOCAL_HEADER_SIZE as i64 + 2 * 0xFFFF;
        let mut i: usize = 0;
        while i < self.old.records.len() {
            let rec = self.old.records[i];
            if rec.local_offset <= size - slack
                && rec.compressed_size <= size - slack - rec.local_offset
            {
                i += 1;
                continue;
            }
            let mut fixed = [0u8; LOCAL_HEADER_SIZE];
            if self.old.store.read(&mut fixed, rec.local_offset).is_err() {
                i += 1;
                continue;
            }
            let header = match parse_local(&fixed) {
                Some(h) => h,
                None => {
                    i += 1;
                    continue;
                }
            };
            let data_offset = rec.local_offset
                + LOCAL_HEADER_SIZE as i64
                + header.name_length as i64
                + header.extra_length as i64;
            if data_offset > size || rec.compressed_size > size - data_offset {
                return Err(zip_error(Zip_Error::Truncated));
            }
            i += 1;
        }
        return Ok(());
    }

    fn commit_archive(&mut self, prefix: &[u8]) -> Result<(), Error> {
        let on_disk = self.mode == Writer_Mode::CreatePath || self.mode == Writer_Mode::UpdatePath;
        if self.offset < self.end && !on_disk {
            let sk = self.sink.seek(self.end, Seek_From::Start);
            if sk.1 != Io_Error::None {
                return Err(Error::Io(sk.1));
            }
            self.offset = self.end;
        }
        let central_offset = self.offset;
        let central_size = prefix.len() as i64 + self.central.len() as i64;
        match self.emit(prefix) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let central_copy = self.central.clone();
        match self.emit(&central_copy) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        self.header.clear();
        let comment = self.options.comment.clone();
        match put_end(
            &mut self.header,
            self.count,
            central_offset - self.base,
            central_size,
            self.offset - self.base,
            &comment,
        ) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let header_copy = self.header.clone();
        match self.emit(&header_copy) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        return Ok(());
    }

    fn publish_path(&mut self) -> Result<(), Error> {
        let (data, temp, target) = match &mut self.sink {
            Writer_Sink::Buffer {
                stream,
                temp,
                target,
            } => (stream.data.clone(), temp.clone(), target.clone()),
            _ => return Ok(()),
        };
        let old_perms = match std::fs::metadata(&target) {
            Ok(meta) => Some(meta.permissions()),
            Err(_) => None,
        };
        match std::fs::write(&temp, &data) {
            Ok(()) => {}
            Err(_) => return Err(Error::Io(Io_Error::Unknown)),
        }
        if let Some(perms) = old_perms {
            let _ = std::fs::set_permissions(&temp, perms);
        }
        match move_replace(&temp, &target) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        self.path_temp = temp;
        return Ok(());
    }

    fn commit_rewrite(&mut self) -> Result<(), Error> {
        let old = self.old_bytes.clone();
        let old_len = self.old_length;
        let prefix = self.rewrite_prefix();
        let mut out: Vec<u8> = Vec::new();
        if prefix > 0 {
            out.extend_from_slice(&old[..prefix as usize]);
        }
        let mut central: Vec<u8> = Vec::new();
        let mut count: i64 = 0;
        let mut position: i64 = prefix;
        let new_base = if self.base > 0 { self.base } else { 0 };
        let mut slot_i: usize = 0;
        while slot_i < self.slots.len() {
            let slot = self.slots[slot_i].clone();
            if slot.removed {
                slot_i += 1;
                continue;
            }
            let (header, name, extra, comment, size, compressed) = match self.slot_central(&slot) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            let written = match self.copy_member(&slot, &old, &mut out) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            let offset = position - new_base;
            match put_moved_central(
                &mut central,
                &header,
                &slot,
                &name,
                &extra,
                &comment,
                size,
                compressed,
                offset,
            ) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            position += written;
            count += 1;
            slot_i += 1;
        }
        let central_offset = position - new_base;
        let central_size = central.len() as i64;
        let mut end_buf = Vec::new();
        match put_end(
            &mut end_buf,
            count,
            central_offset,
            central_size,
            position + central_size - new_base,
            &self.options.comment,
        ) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        out.extend_from_slice(&central);
        out.extend_from_slice(&end_buf);
        let old_perms = match std::fs::metadata(&self.path_target) {
            Ok(meta) => Some(meta.permissions()),
            Err(_) => None,
        };
        let temp = format!("{}{}", self.path_target, TEMP_SUFFIX);
        match std::fs::write(&temp, &out) {
            Ok(()) => {}
            Err(_) => return Err(Error::Io(Io_Error::Unknown)),
        }
        if let Some(perms) = old_perms {
            let _ = std::fs::set_permissions(&temp, perms);
        }
        match move_replace(&temp, &self.path_target) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if self.journaled {
            self.journal_remove();
            self.journaled = false;
        }
        let _ = old_len;
        return Ok(());
    }

    fn rewrite_prefix(&self) -> i64 {
        if self.base > 0 {
            return self.base;
        }
        let mut prefix = self.old.dir_start;
        let mut i: usize = 0;
        while i < self.old.records.len() {
            if self.old.records[i].local_offset < prefix {
                prefix = self.old.records[i].local_offset;
            }
            i += 1;
        }
        if prefix < 0 {
            prefix = 0;
        }
        if prefix > self.old_length {
            prefix = self.old_length;
        }
        return prefix;
    }

    fn slot_central(
        &self,
        slot: &Update_Slot,
    ) -> Result<(Central_Header, Vec<u8>, Vec<u8>, Vec<u8>, i64, i64), Error> {
        let directory = if slot.old {
            &self.old.directory
        } else {
            &self.central
        };
        let (header, name, extra, comment, _) = match parse_central(directory, slot.central) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if slot.old {
            let rec = self.old.records[slot.record as usize];
            return Ok((
                header,
                name.to_vec(),
                extra.to_vec(),
                comment.to_vec(),
                rec.size,
                rec.compressed_size,
            ));
        }
        let mut size = header.uncompressed_size as i64;
        let mut compressed = header.compressed_size as i64;
        let mut offset = header.local_header_offset as i64;
        let mut disk = header.start_disk as u32;
        if size == 0xFFFF_FFFF
            || compressed == 0xFFFF_FFFF
            || offset == 0xFFFF_FFFF
            || disk == 0xFFFF
        {
            match find_extra(extra, Extra_ID::Zip64) {
                Some(data) => {
                    if !apply_zip64(data, &mut size, &mut compressed, &mut offset, &mut disk) {
                        return Err(zip_error(Zip_Error::Invalid_Extra_Field));
                    }
                }
                None => return Err(zip_error(Zip_Error::Invalid_Extra_Field)),
            }
        }
        return Ok((
            header,
            name.to_vec(),
            extra.to_vec(),
            comment.to_vec(),
            size,
            compressed,
        ));
    }

    fn copy_member(&self, slot: &Update_Slot, old: &[u8], out: &mut Vec<u8>) -> Result<i64, Error> {
        let source = match &self.sink {
            Writer_Sink::Buffer { stream, .. } => stream.data.as_slice(),
            Writer_Sink::Stream { .. } => old,
        };
        if !slot.old {
            let start = slot.header as usize;
            let end = slot.data_end as usize;
            if start > source.len() || end > source.len() || end < start {
                return Err(zip_error(Zip_Error::Truncated));
            }
            out.extend_from_slice(&source[start..end]);
            return Ok((end - start) as i64);
        }
        if !slot.renamed {
            let start = slot.header as usize;
            let end = slot.data_end as usize;
            if start > old.len() || end > old.len() || end < start {
                return Err(zip_error(Zip_Error::Truncated));
            }
            out.extend_from_slice(&old[start..end]);
            return Ok((end - start) as i64);
        }
        let rec = self.old.records[slot.record as usize];
        let mut fixed = [0u8; LOCAL_HEADER_SIZE];
        if self.old.store.read(&mut fixed, slot.header).is_err() {
            return Err(zip_error(Zip_Error::Invalid_Local_Header));
        }
        let local = match parse_local(&fixed) {
            Some(h) => h,
            None => return Err(zip_error(Zip_Error::Invalid_Local_Header)),
        };
        let n = local.name_length as i64;
        let m = local.extra_length as i64;
        let data_offset = slot.header + LOCAL_HEADER_SIZE as i64 + n + m;
        let mut extra = vec![0u8; m as usize];
        match self
            .old
            .store
            .read(&mut extra, slot.header + LOCAL_HEADER_SIZE as i64 + n)
        {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let mut header_bytes = Vec::new();
        let version = if !is_ascii_bytes(&slot.raw_name) {
            local.version_needed
        } else {
            local.version_needed
        };
        let mut flags = local.flags;
        if !is_ascii_bytes(&slot.raw_name) {
            flags.insert(Flags::UTF8);
        }
        put_u32(&mut header_bytes, SIG_LOCAL);
        put_u16(&mut header_bytes, version);
        put_u16(&mut header_bytes, flags.bits());
        put_u16(&mut header_bytes, local.method);
        put_u16(&mut header_bytes, local.dos_time);
        put_u16(&mut header_bytes, local.dos_date);
        put_u32(&mut header_bytes, local.crc32);
        put_u32(&mut header_bytes, local.compressed_size);
        put_u32(&mut header_bytes, local.uncompressed_size);
        put_u16(&mut header_bytes, slot.raw_name.len() as u16);
        let mut kept_extra = Vec::new();
        let mut rest = extra.as_slice();
        loop {
            let (id, data, ok) = next_extra(&mut rest);
            if !ok {
                break;
            }
            if id == Extra_ID::Unicode_Path {
                continue;
            }
            put_u16(&mut kept_extra, id as u16);
            put_u16(&mut kept_extra, data.len() as u16);
            kept_extra.extend_from_slice(data);
        }
        kept_extra.extend_from_slice(rest);
        put_u16(&mut header_bytes, kept_extra.len() as u16);
        header_bytes.extend_from_slice(&slot.raw_name);
        header_bytes.extend_from_slice(&kept_extra);
        out.extend_from_slice(&header_bytes);
        let data_end = slot.data_end;
        if data_offset <= data_end {
            let mut pos = data_offset;
            while pos < data_end {
                let mut n = data_end - pos;
                if n > COPY_CHUNK_SIZE as i64 {
                    n = COPY_CHUNK_SIZE as i64;
                }
                let mut buf = vec![0u8; n as usize];
                match self.old.store.read(&mut buf, pos) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                out.extend_from_slice(&buf);
                pos += n;
            }
        }
        let _ = rec;
        return Ok(header_bytes.len() as i64 + data_end - data_offset);
    }

    /// Removes a member from an updated archive at a path.
    pub fn remove_entry(&mut self, path: &str) -> Result<(), Error> {
        match self.ready() {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if self.mode != Writer_Mode::UpdatePath {
            return Err(general_error(General_Error::Incompatible_Options));
        }
        let want = clean_member_path(path);
        let head = match self.heads.get(&want) {
            Some(h) => *h,
            None => return Err(general_error(General_Error::Not_Found)),
        };
        self.heads.remove(&want);
        let mut i = head as i64;
        while i >= 0 {
            let next = self.slots[i as usize].next;
            self.slots[i as usize].removed = true;
            i = next;
        }
        self.modified = true;
        return Ok(());
    }

    /// Renames a member in an updated archive at a path.
    pub fn rename_entry(&mut self, old_path: &str, new_path: &str) -> Result<(), Error> {
        match self.ready() {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if self.mode != Writer_Mode::UpdatePath {
            return Err(general_error(General_Error::Incompatible_Options));
        }
        let want = clean_member_path(old_path);
        let head = match self.heads.get(&want) {
            Some(h) => *h,
            None => return Err(general_error(General_Error::Not_Found)),
        };
        match self.entry_name(new_path, false) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let target = clean_member_path(&String::from_utf8_lossy(&self.name));
        if target == want {
            return Ok(());
        }
        if self.heads.contains_key(&target) {
            return Err(general_error(General_Error::Exists));
        }
        let mut count: usize = 0;
        let mut i = head as i64;
        while i >= 0 {
            count += 1;
            i = self.slots[i as usize].next;
        }
        let mut names: Vec<Vec<u8>> = Vec::with_capacity(count);
        let mut cur = head as i64;
        while cur >= 0 {
            let dir = self.slots[cur as usize].directory;
            match self.entry_name(new_path, dir) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            names.push(self.name.clone());
            cur = self.slots[cur as usize].next;
        }
        self.heads.remove(&want);
        let mut k: usize = 0;
        let mut i2 = head as i64;
        while i2 >= 0 {
            let next = self.slots[i2 as usize].next;
            self.slots[i2 as usize].raw_name = names[k].clone();
            self.slots[i2 as usize].name = clean_member_path(&String::from_utf8_lossy(&names[k]));
            self.slots[i2 as usize].renamed = true;
            k += 1;
            i2 = next;
        }
        let new_name = self.slots[head].name.clone();
        self.heads.insert(new_name, head);
        self.modified = true;
        return Ok(());
    }

    /// Adds a directory tree.
    pub fn write_directory(
        &mut self,
        dir: &str,
        prefix: &str,
        options: Entry_Options,
    ) -> Result<(), Error> {
        match self.ready() {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let password_res = entry_password(
            &options.password,
            &self.password,
            self.options.deterministic,
        );
        let password = match password_res {
            Ok(v) => v,
            Err(e) => return Err(general_error(e)),
        };
        let aes_check = check_aes_password(&password);
        match aes_check {
            Ok(()) => {}
            Err(e) => return Err(zip_error(e)),
        }
        let root = Path::new(dir);
        let mut entries: Vec<String> = Vec::new();
        match walk_paths(root, &mut entries) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if self.options.deterministic {
            entries.sort();
        }
        if !prefix.is_empty() {
            let mut fi = File_Info::default();
            fi.path = prefix.to_string();
            fi.r#type = Entry_Type::Directory;
            if let Ok(meta) = std::fs::metadata(root) {
                let _ = meta;
            }
            match self.write_entry_with_info(&fi, Entry_Data::None, options.clone()) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
        }
        let mut i: usize = 0;
        while i < entries.len() {
            let rel = &entries[i];
            let full = root.join(rel);
            let mut name = String::new();
            if !prefix.is_empty() {
                name.push_str(prefix);
                if !name.ends_with('/') {
                    name.push('/');
                }
            }
            name.push_str(rel);
            let meta = match std::fs::symlink_metadata(&full) {
                Ok(m) => m,
                Err(_) => return Err(Error::Io(Io_Error::Unknown)),
            };
            let file_type = meta.file_type();
            let mut fi = File_Info::default();
            fi.path = name;
            fi.modification_time = metadata_time(&meta);
            fi.access_time = metadata_time(&meta);
            fi.creation_time = metadata_time(&meta);
            if file_type.is_dir() {
                fi.r#type = Entry_Type::Directory;
                match self.write_entry_with_info(&fi, Entry_Data::None, options.clone()) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
            } else if file_type.is_symlink() {
                let target = match std::fs::read_link(&full) {
                    Ok(t) => t.to_string_lossy().into_owned(),
                    Err(_) => return Err(Error::Io(Io_Error::Unknown)),
                };
                fi.r#type = Entry_Type::Symlink;
                fi.link_target = target;
                match self.write_entry_with_info(&fi, Entry_Data::None, options.clone()) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
            } else if file_type.is_file() {
                let data = match std::fs::read(&full) {
                    Ok(d) => d,
                    Err(_) => return Err(Error::Io(Io_Error::Unknown)),
                };
                fi.r#type = Entry_Type::Regular;
                fi.size = data.len() as i64;
                match self.write_entry_with_info(&fi, Entry_Data::Bytes(&data), options.clone()) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
            }
            i += 1;
        }
        return Ok(());
    }

    /// Closes the writer.
    pub fn close(&mut self) {
        if self.committed {
            return;
        }
        match self.mode {
            Writer_Mode::CreatePath => {
                let _ = std::fs::remove_file(&self.path_temp);
            }
            Writer_Mode::UpdatePath => {
                self.journal_remove();
                let _ = std::fs::remove_file(format!("{}{}", self.path_target, TEMP_SUFFIX));
            }
            Writer_Mode::UpdateStream => {
                if self.end > self.old_length {
                    let old_directory = self.old.directory.clone();
                    let old_count = self.old_count;
                    let saved_count = self.count;
                    let saved_comment = self.options.comment.clone();
                    self.count = old_count;
                    self.options.comment = self.old_comment.clone();
                    let sk = self.sink.seek(self.end, Seek_From::Start);
                    if sk.1 == Io_Error::None {
                        self.offset = self.end;
                        let _ = self.commit_archive(&old_directory);
                    }
                    self.count = saved_count;
                    self.options.comment = saved_comment;
                }
            }
            Writer_Mode::Stream => {}
        }
        self.active = false;
        return;
    }
}

/// Closes a writer; equivalent to [`Writer::close`].
pub fn close_writer(writer: &mut Writer<'_>) {
    writer.close();
    return;
}

/// A source of member bytes for streaming writes.
enum Source<'a> {
    Bytes {
        data: &'a [u8],
        pos: usize,
    },
    Reader {
        reader: &'a mut dyn Stream,
        start: i64,
        rewindable: bool,
    },
}

impl<'a> Source<'a> {
    fn is_rewindable(&self) -> bool {
        return match self {
            Source::Bytes { .. } => true,
            Source::Reader { rewindable, .. } => *rewindable,
        };
    }

    fn read(&mut self, p: &mut [u8]) -> (usize, Io_Error) {
        match self {
            Source::Bytes { data, pos } => {
                if *pos >= data.len() {
                    return (0, Io_Error::EOF);
                }
                let mut n = p.len();
                if n > data.len() - *pos {
                    n = data.len() - *pos;
                }
                p[..n].copy_from_slice(&data[*pos..*pos + n]);
                *pos += n;
                return (n, Io_Error::None);
            }
            Source::Reader { reader, .. } => {
                let mut stalls: u32 = 0;
                loop {
                    let rr = reader.read(p);
                    if rr.0 > 0 || rr.1 != Io_Error::None {
                        return rr;
                    }
                    if p.is_empty() {
                        return (0, Io_Error::None);
                    }
                    stalls += 1;
                    if stalls > 100 {
                        return (0, Io_Error::No_Progress);
                    }
                }
            }
        }
    }
}

/// Output adapter passed to streaming codecs.
struct Member_Sink<'a> {
    sink: &'a mut dyn Stream,
    cipher: &'a mut Cipher,
    offset: &'a mut i64,
    end: &'a mut i64,
    buffer: &'a mut Vec<u8>,
    count: i64,
    error: Option<Error>,
}

impl<'a> Member_Sink<'a> {
    fn write_data(&mut self, data: &[u8]) -> Result<(), Error> {
        let mut done: usize = 0;
        while done < data.len() {
            let n: usize;
            if self.cipher.kind == Cipher_Kind::AES {
                if self.buffer.len() < CIPHER_BUFFER_SIZE {
                    self.buffer.resize(CIPHER_BUFFER_SIZE, 0);
                }
                n = (data.len() - done).min(self.buffer.len());
                self.buffer[..n].copy_from_slice(&data[done..done + n]);
                self.cipher.encrypt(&mut self.buffer[..n]);
                match write_full(self.sink, &self.buffer[..n]) {
                    Ok(()) => {}
                    Err(err) => {
                        let wrapped = Error::Io(err);
                        self.error = Some(wrapped);
                        return Err(wrapped);
                    }
                }
            } else {
                n = data.len() - done;
                match write_full(self.sink, &data[done..done + n]) {
                    Ok(()) => {}
                    Err(err) => {
                        let wrapped = Error::Io(err);
                        self.error = Some(wrapped);
                        return Err(wrapped);
                    }
                }
            }
            *self.offset += n as i64;
            if *self.offset > *self.end {
                *self.end = *self.offset;
            }
            self.count += n as i64;
            done += n;
        }
        return Ok(());
    }
}

impl<'a> crate::deflate_codec::Stream for Member_Sink<'a> {
    fn read(&mut self, _p: &mut [u8]) -> (usize, crate::deflate_codec::IoError) {
        return (0, crate::deflate_codec::IoError::Unsupported);
    }
    fn write(&mut self, p: &[u8]) -> (usize, crate::deflate_codec::IoError) {
        match self.write_data(p) {
            Ok(()) => return (p.len(), crate::deflate_codec::IoError::None),
            Err(_) => return (0, crate::deflate_codec::IoError::Unknown),
        }
    }
    fn seek(
        &mut self,
        _o: i64,
        _w: crate::deflate_codec::Seek_From,
    ) -> (i64, crate::deflate_codec::IoError) {
        return (0, crate::deflate_codec::IoError::Unsupported);
    }
    fn size(&mut self) -> (i64, crate::deflate_codec::IoError) {
        return (0, crate::deflate_codec::IoError::Unsupported);
    }
    fn query(&mut self) -> crate::deflate_codec::Stream_Mode_Set {
        let mut set = crate::deflate_codec::Stream_Mode_Set(0);
        set.insert(crate::deflate_codec::Stream_Mode::Write);
        set.insert(crate::deflate_codec::Stream_Mode::Flush);
        set.insert(crate::deflate_codec::Stream_Mode::Query);
        return set;
    }
}

impl<'a> crate::bzip2_codec::Write_Stream for Member_Sink<'a> {
    fn write(&mut self, data: &[u8]) -> Result<usize, crate::bzip2_codec::IO_Error> {
        match self.write_data(data) {
            Ok(()) => return Ok(data.len()),
            Err(_) => return Err(crate::bzip2_codec::IO_Error::Unknown),
        }
    }
}

impl<'a> crate::ppmd_codec::io::Writer for Member_Sink<'a> {
    fn write(&mut self, data: &[u8]) -> (usize, Result<(), crate::ppmd_codec::io::Error>) {
        match self.write_data(data) {
            Ok(()) => return (data.len(), Ok(())),
            Err(_) => return (0, Err(crate::ppmd_codec::io::Error::Unknown)),
        }
    }
}

impl<'a> crate::xz_codec::lzma::io::Output_Stream for Member_Sink<'a> {
    fn write(&mut self, data: &[u8]) -> Result<usize, crate::xz_codec::lzma::errors::Io_Error> {
        match self.write_data(data) {
            Ok(()) => return Ok(data.len()),
            Err(_) => return Err(crate::xz_codec::lzma::errors::Io_Error::Unknown),
        }
    }
}

fn source_next(
    source: &mut Source,
    chunk: &mut [u8],
    crc: &mut u32,
    total: &mut i64,
    expected: i64,
    interval: i64,
    reported: &mut i64,
    mid_reports: &mut usize,
) -> Result<(usize, bool), Error> {
    let rr = source.read(chunk);
    let n = rr.0;
    if n > 0 {
        *crc = crypto::crc32(&chunk[..n], *crc);
        *total += n as i64;
        if expected >= 0 && *total > expected {
            return Err(zip_error(Zip_Error::Size_Mismatch));
        }
        if interval > 0 && *total - *reported >= interval {
            *mid_reports += 1;
            *reported = *total;
        }
    }
    if rr.1 == Io_Error::EOF {
        return Ok((n, true));
    }
    if rr.1 != Io_Error::None {
        return Err(Error::Io(rr.1));
    }
    return Ok((n, false));
}

fn check_stream_expected(total: i64, expected: i64) -> Result<(), Error> {
    if expected >= 0 && total != expected {
        return Err(zip_error(Zip_Error::Size_Mismatch));
    }
    return Ok(());
}

#[allow(clippy::too_many_arguments)]
fn encode_store_stream(
    source: &mut Source,
    chunk: &mut [u8],
    crc: &mut u32,
    total: &mut i64,
    expected: i64,
    sink: &mut Member_Sink<'_>,
    interval: i64,
    reported: &mut i64,
    mid_reports: &mut usize,
) -> Result<(), Error> {
    loop {
        let (n, eof) = match source_next(
            source,
            chunk,
            crc,
            total,
            expected,
            interval,
            reported,
            mid_reports,
        ) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if n > 0 {
            match sink.write_data(&chunk[..n]) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
        }
        if eof {
            break;
        }
    }
    return check_stream_expected(*total, expected);
}

#[allow(clippy::too_many_arguments)]
fn encode_deflate_stream(
    source: &mut Source,
    chunk: &mut [u8],
    crc: &mut u32,
    total: &mut i64,
    expected: i64,
    sink: &mut Member_Sink<'_>,
    raw64: bool,
    level: i32,
    options: &Compress_Options,
    interval: i64,
    reported: &mut i64,
    mid_reports: &mut usize,
) -> Result<(), Error> {
    let format = if raw64 {
        crate::deflate_codec::Format::Raw64
    } else {
        crate::deflate_codec::Format::Raw
    };
    let opts = codec::deflate_options(options);
    let mut writer = match crate::deflate_codec::writer_init(
        sink,
        format,
        codec::deflate_level(level),
        opts,
        crate::deflate_codec::Strategy::Default,
    ) {
        Ok(w) => w,
        Err(err) => return Err(codec::map_deflate_error(err)),
    };
    loop {
        let (n, eof) = match source_next(
            source,
            chunk,
            crc,
            total,
            expected,
            interval,
            reported,
            mid_reports,
        ) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if n > 0 {
            if let Err(err) = crate::deflate_codec::writer_write(&mut writer, &chunk[..n]) {
                crate::deflate_codec::writer_destroy(&mut writer);
                return Err(codec::map_deflate_error(err));
            }
        }
        if eof {
            break;
        }
    }
    let finish = crate::deflate_codec::writer_finish(&mut writer);
    crate::deflate_codec::writer_destroy(&mut writer);
    match finish {
        Ok(()) => {}
        Err(err) => return Err(codec::map_deflate_error(err)),
    }
    return check_stream_expected(*total, expected);
}

#[allow(clippy::too_many_arguments)]
fn encode_bzip2_stream(
    source: &mut Source,
    chunk: &mut [u8],
    crc: &mut u32,
    total: &mut i64,
    expected: i64,
    sink: &mut Member_Sink<'_>,
    level: i32,
    options: &Compress_Options,
    interval: i64,
    reported: &mut i64,
    mid_reports: &mut usize,
) -> Result<(), Error> {
    let opts = codec::bzip2_options(options);
    let mut writer = crate::bzip2_codec::Writer::default();
    match crate::bzip2_codec::writer_init(&mut writer, sink, codec::bzip2_level(level), opts) {
        Ok(()) => {}
        Err(err) => return Err(codec::map_bzip2_error(err)),
    }
    loop {
        let (n, eof) = match source_next(
            source,
            chunk,
            crc,
            total,
            expected,
            interval,
            reported,
            mid_reports,
        ) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if n > 0 {
            if let Err(err) = crate::bzip2_codec::writer_write(&mut writer, &chunk[..n]) {
                crate::bzip2_codec::writer_destroy(&mut writer);
                return Err(codec::map_bzip2_error(err));
            }
        }
        if eof {
            break;
        }
    }
    let finish = crate::bzip2_codec::writer_finish(&mut writer);
    crate::bzip2_codec::writer_destroy(&mut writer);
    match finish {
        Ok(()) => {}
        Err(err) => return Err(codec::map_bzip2_error(err)),
    }
    return check_stream_expected(*total, expected);
}

#[allow(clippy::too_many_arguments)]
fn encode_lzma_stream(
    source: &mut Source,
    chunk: &mut [u8],
    crc: &mut u32,
    total: &mut i64,
    expected: i64,
    sink: &mut Member_Sink<'_>,
    level: i32,
    options: &Compress_Options,
    size: i64,
    interval: i64,
    reported: &mut i64,
    mid_reports: &mut usize,
) -> Result<(), Error> {
    let mut lzma_opts = crate::xz_codec::lzma::common::level_options(codec::lzma_level(level));
    lzma_opts.end_marker = true;
    let mut writer = crate::xz_codec::lzma::stream::Writer::default();
    match crate::xz_codec::lzma::stream::writer_init_raw_with_zip_header(
        &mut writer,
        sink,
        lzma_opts,
        size,
        codec::lzma_options(options),
    ) {
        Ok(()) => {}
        Err(err) => return Err(codec::map_lzma_error(err)),
    }
    loop {
        let (n, eof) = match source_next(
            source,
            chunk,
            crc,
            total,
            expected,
            interval,
            reported,
            mid_reports,
        ) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if n > 0 {
            if let Err(err) = crate::xz_codec::lzma::stream::writer_write(&mut writer, &chunk[..n])
            {
                crate::xz_codec::lzma::stream::writer_destroy(&mut writer);
                return Err(codec::map_lzma_error(err));
            }
        }
        if eof {
            break;
        }
    }
    let finish = crate::xz_codec::lzma::stream::writer_finish(&mut writer);
    crate::xz_codec::lzma::stream::writer_destroy(&mut writer);
    match finish {
        Ok(()) => {}
        Err(err) => return Err(codec::map_lzma_error(err)),
    }
    return check_stream_expected(*total, expected);
}

#[allow(clippy::too_many_arguments)]
fn encode_xz_stream(
    source: &mut Source,
    chunk: &mut [u8],
    crc: &mut u32,
    total: &mut i64,
    expected: i64,
    sink: &mut Member_Sink<'_>,
    level: i32,
    options: &Compress_Options,
    interval: i64,
    reported: &mut i64,
    mid_reports: &mut usize,
) -> Result<(), Error> {
    let mut writer = crate::xz_codec::stream::Writer::default();
    match crate::xz_codec::stream::writer_init(
        &mut writer,
        sink,
        codec::xz_level(level),
        crate::xz_codec::common::Options::default(),
        codec::lzma_options(options),
    ) {
        Ok(()) => {}
        Err(err) => return Err(codec::map_lzma_error(err)),
    }
    loop {
        let (n, eof) = match source_next(
            source,
            chunk,
            crc,
            total,
            expected,
            interval,
            reported,
            mid_reports,
        ) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if n > 0 {
            if let Err(err) = crate::xz_codec::stream::writer_write(&mut writer, &chunk[..n]) {
                crate::xz_codec::stream::writer_destroy(&mut writer);
                return Err(codec::map_lzma_error(err));
            }
        }
        if eof {
            break;
        }
    }
    let finish = crate::xz_codec::stream::writer_finish(&mut writer);
    crate::xz_codec::stream::writer_destroy(&mut writer);
    match finish {
        Ok(()) => {}
        Err(err) => return Err(codec::map_lzma_error(err)),
    }
    return check_stream_expected(*total, expected);
}

#[allow(clippy::too_many_arguments)]
fn encode_ppmd_stream(
    source: &mut Source,
    chunk: &mut [u8],
    crc: &mut u32,
    total: &mut i64,
    expected: i64,
    sink: &mut Member_Sink<'_>,
    level: i32,
    options: &Compress_Options,
    size: i64,
    interval: i64,
    reported: &mut i64,
    mid_reports: &mut usize,
) -> Result<(), Error> {
    let props = crate::ppmd_codec::level_properties(
        crate::ppmd_codec::Variant::I,
        codec::ppmd_level(level),
        if size >= 0 { size as isize } else { -1 },
    );
    let encoded = match crate::ppmd_codec::encode_properties_zip(props) {
        Ok(e) => e,
        Err(err) => return Err(codec::map_ppmd_error(err)),
    };
    match sink.write_data(&encoded) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let mut writer = crate::ppmd_codec::Writer::default();
    match crate::ppmd_codec::writer_init(
        &mut writer,
        sink,
        props,
        true,
        codec::ppmd_options(options),
    ) {
        Ok(()) => {}
        Err(err) => return Err(codec::map_ppmd_error(err)),
    }
    loop {
        let (n, eof) = match source_next(
            source,
            chunk,
            crc,
            total,
            expected,
            interval,
            reported,
            mid_reports,
        ) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if n > 0 {
            if let Err(err) = crate::ppmd_codec::writer_write(&mut writer, &chunk[..n]) {
                crate::ppmd_codec::writer_destroy(&mut writer);
                return Err(codec::map_ppmd_error(err));
            }
        }
        if eof {
            break;
        }
    }
    let finish = crate::ppmd_codec::writer_finish(&mut writer);
    crate::ppmd_codec::writer_destroy(&mut writer);
    match finish {
        Ok(()) => {}
        Err(err) => return Err(codec::map_ppmd_error(err)),
    }
    return check_stream_expected(*total, expected);
}

fn filetime_from_unix(nanos: i64) -> u64 {
    let ticks = nanos / 100 + NTFS_EPOCH_DELTA as i64;
    if ticks > 0 {
        return ticks as u64;
    }
    return 0;
}

fn current_time_nanos() -> i64 {
    return match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => d.as_nanos() as i64,
        Err(e) => -(e.duration().as_nanos() as i64),
    };
}

fn metadata_time(meta: &std::fs::Metadata) -> i64 {
    match meta.modified() {
        Ok(t) => match t.duration_since(std::time::UNIX_EPOCH) {
            Ok(d) => d.as_nanos() as i64,
            Err(e) => -(e.duration().as_nanos() as i64),
        },
        Err(_) => 0,
    }
}

fn walk_paths(root: &Path, out: &mut Vec<String>) -> Result<(), Error> {
    let mut dirs: Vec<std::path::PathBuf> = Vec::new();
    dirs.push(root.to_path_buf());
    let mut index: usize = 0;
    while index < dirs.len() {
        let dir = dirs[index].clone();
        index += 1;
        let rd = match std::fs::read_dir(&dir) {
            Ok(r) => r,
            Err(_) => return Err(Error::Io(Io_Error::Unknown)),
        };
        let mut entries: Vec<std::path::PathBuf> = Vec::new();
        for item in rd {
            let entry = match item {
                Ok(e) => e,
                Err(_) => return Err(Error::Io(Io_Error::Unknown)),
            };
            entries.push(entry.path());
        }
        entries.sort();
        let mut k: usize = 0;
        while k < entries.len() {
            let full = entries[k].clone();
            let rel = match full.strip_prefix(root) {
                Ok(r) => r.to_string_lossy().replace('\\', "/"),
                Err(_) => {
                    k += 1;
                    continue;
                }
            };
            let meta = match std::fs::symlink_metadata(&full) {
                Ok(m) => m,
                Err(_) => return Err(Error::Io(Io_Error::Unknown)),
            };
            if !out.contains(&rel) {
                out.push(rel);
            }
            if meta.file_type().is_dir() {
                dirs.push(full);
            }
            k += 1;
        }
    }
    return Ok(());
}

fn move_replace(temp: &str, target: &str) -> Result<(), Error> {
    match replace_file(temp, target) {
        Ok(()) => return Ok(()),
        Err(_) => return Err(Error::Io(Io_Error::Unknown)),
    }
}

#[cfg(not(windows))]
fn replace_file(temp: &str, target: &str) -> std::io::Result<()> {
    return std::fs::rename(temp, target);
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

fn header_crc(p: &Pending_Entry) -> u32 {
    if p.password.is_empty() {
        return p.crc;
    }
    return 0;
}

fn version_needed(p: &Pending_Entry) -> u16 {
    let mut version: u16 = 10;
    if p.r#type == Entry_Type::Directory {
        version = 20;
    }
    match p.method {
        Method::Deflate => {
            if version < 20 {
                version = 20;
            }
        }
        Method::Deflate64 => {
            if version < 21 {
                version = 21;
            }
        }
        Method::BZip2 => {
            if version < 46 {
                version = 46;
            }
        }
        Method::LZMA | Method::PPMd_I | Method::XZ => {
            if version < 63 {
                version = 63;
            }
        }
        _ => {}
    }
    if p.local_zip64
        || p.offset >= ZIP32_MAX as i64
        || p.size >= ZIP32_MAX as i64
        || p.compressed >= ZIP32_MAX as i64
    {
        if version < 45 {
            version = 45;
        }
    }
    if !p.password.is_empty() && version < AES_VERSION_NEEDED {
        version = AES_VERSION_NEEDED;
    }
    return version;
}

fn owner_size(p: &Pending_Entry) -> usize {
    let uid_size = if (p.uid as u64) <= u32::MAX as u64 {
        4
    } else {
        8
    };
    let gid_size = if (p.gid as u64) <= u32::MAX as u64 {
        4
    } else {
        8
    };
    return 3 + uid_size + gid_size;
}

fn put_owner(buf: &mut Vec<u8>, p: &Pending_Entry) {
    put_u16(buf, Extra_ID::Unix as u16);
    put_u16(buf, owner_size(p) as u16);
    buf.push(1);
    let ids = [p.uid, p.gid];
    let mut k: usize = 0;
    while k < 2 {
        let id = ids[k];
        let size = if (id as u64) <= u32::MAX as u64 { 4 } else { 8 };
        buf.push(size as u8);
        let mut i: usize = 0;
        while i < size {
            buf.push((id as u64 >> (8 * i as u32)) as u8);
            i += 1;
        }
        k += 1;
    }
    return;
}

fn put_aes_extra(buf: &mut Vec<u8>, p: &Pending_Entry) {
    put_u16(buf, Extra_ID::AES as u16);
    put_u16(buf, 7);
    put_u16(buf, AES_VERSION);
    buf.push(b'A');
    buf.push(b'E');
    buf.push(AES_STRENGTH);
    put_u16(buf, method_number(p.method));
    return;
}

fn set_flags(p: &mut Pending_Entry) {
    p.flags.remove(Flags(
        Flags::Option_1.0 | Flags::Option_2.0 | Flags::UTF8.0 | Flags::Encrypted.0,
    ));
    if p.utf8 {
        p.flags.insert(Flags::UTF8);
    }
    if !p.password.is_empty() {
        p.flags.insert(Flags::Encrypted);
    }
    match p.method {
        Method::Deflate | Method::Deflate64 => {
            if p.level >= 9 {
                p.flags.insert(Flags::Option_1);
            } else if p.level == 2 {
                p.flags.insert(Flags::Option_2);
            } else if p.level <= 1 {
                p.flags.insert(Flags::Option_1);
                p.flags.insert(Flags::Option_2);
            }
        }
        Method::LZMA => {
            p.flags.insert(Flags::Option_1);
        }
        _ => {}
    }
    return;
}

fn put_end(
    buf: &mut Vec<u8>,
    count: i64,
    central_offset: i64,
    central_size: i64,
    end_offset: i64,
    comment: &str,
) -> Result<(), Error> {
    if comment.len() > 0xFFFF {
        return Err(zip_error(Zip_Error::Field_Too_Long));
    }
    let mut zip64 = false;
    if count >= ZIP16_MAX as i64
        || central_size >= ZIP32_MAX as i64
        || central_offset >= ZIP32_MAX as i64
    {
        zip64 = true;
    }
    if zip64 {
        let record_off = end_offset;
        put_u32(buf, SIG_ZIP64_END);
        put_u64(buf, (ZIP64_END_RECORD_SIZE - 12) as u64);
        buf.push(MADE_BY_VERSION);
        buf.push(Host::Unix as u8);
        put_u16(buf, 45);
        put_u32(buf, 0);
        put_u32(buf, 0);
        put_u64(buf, count as u64);
        put_u64(buf, count as u64);
        put_u64(buf, central_size as u64);
        put_u64(buf, central_offset as u64);
        put_u32(buf, SIG_ZIP64_LOCATOR);
        put_u32(buf, 0);
        put_u64(buf, record_off as u64);
        put_u32(buf, 1);
    }
    put_u32(buf, SIG_END);
    put_u16(buf, 0);
    put_u16(buf, 0);
    let entries: u16 = if count > ZIP16_MAX as i64 {
        ZIP16_MAX as u16
    } else {
        count as u16
    };
    put_u16(buf, entries);
    put_u16(buf, entries);
    put_u32(
        buf,
        if central_size > ZIP32_MAX as i64 {
            0xFFFF_FFFF
        } else {
            central_size as u32
        },
    );
    put_u32(
        buf,
        if central_offset > ZIP32_MAX as i64 {
            0xFFFF_FFFF
        } else {
            central_offset as u32
        },
    );
    put_u16(buf, comment.len() as u16);
    buf.extend_from_slice(comment.as_bytes());
    return Ok(());
}

#[allow(clippy::too_many_arguments)]
fn put_moved_central(
    buf: &mut Vec<u8>,
    header: &Central_Header,
    slot: &Update_Slot,
    name: &[u8],
    extra: &[u8],
    comment: &[u8],
    size: i64,
    compressed: i64,
    offset: i64,
) -> Result<(), Error> {
    let mut moved = *header;
    let stored_name: Vec<u8> = if slot.renamed {
        slot.raw_name.clone()
    } else {
        name.to_vec()
    };
    let stored_text = comment.to_vec();
    if slot.renamed && !is_ascii_bytes(&stored_name) && !moved.flags.contains(Flags::UTF8) {
        moved.flags.insert(Flags::UTF8);
    }
    let mut zip64_len: usize = 0;
    if size >= ZIP32_MAX as i64 {
        zip64_len += 8;
    }
    if compressed >= ZIP32_MAX as i64 {
        zip64_len += 8;
    }
    if offset >= ZIP32_MAX as i64 {
        zip64_len += 8;
    }
    let mut kept_extra: Vec<u8> = Vec::new();
    let mut rest = extra;
    loop {
        let (id, data, ok) = next_extra(&mut rest);
        if !ok {
            break;
        }
        if id != Extra_ID::Zip64 && !(slot.renamed && id == Extra_ID::Unicode_Path) {
            put_u16(&mut kept_extra, id as u16);
            put_u16(&mut kept_extra, data.len() as u16);
            kept_extra.extend_from_slice(data);
        }
    }
    kept_extra.extend_from_slice(rest);
    let extra_length = kept_extra.len() + if zip64_len > 0 { 4 + zip64_len } else { 0 };
    if extra_length > 0xFFFF || stored_text.len() > 0xFFFF {
        return Err(zip_error(Zip_Error::Field_Too_Long));
    }
    moved.name_length = stored_name.len() as u16;
    moved.extra_length = extra_length as u16;
    moved.comment_length = stored_text.len() as u16;
    moved.compressed_size = compressed.min(ZIP32_MAX as i64) as u32;
    moved.uncompressed_size = size.min(ZIP32_MAX as i64) as u32;
    moved.local_header_offset = offset.min(ZIP32_MAX as i64) as u32;
    moved.start_disk = 0;
    if zip64_len > 0 && moved.version_needed < 45 {
        moved.version_needed = 45;
    }
    put_u32(buf, SIG_CENTRAL);
    buf.push(moved.made_by_version);
    buf.push(moved.made_by_host as u8);
    put_u16(buf, moved.version_needed);
    put_u16(buf, moved.flags.bits());
    put_u16(buf, moved.method);
    put_u16(buf, moved.dos_time);
    put_u16(buf, moved.dos_date);
    put_u32(buf, moved.crc32);
    put_u32(buf, moved.compressed_size);
    put_u32(buf, moved.uncompressed_size);
    put_u16(buf, moved.name_length);
    put_u16(buf, moved.extra_length);
    put_u16(buf, moved.comment_length);
    put_u16(buf, moved.start_disk);
    put_u16(buf, moved.internal_attributes);
    put_u32(buf, moved.external_attributes);
    put_u32(buf, moved.local_header_offset);
    buf.extend_from_slice(&stored_name);
    if zip64_len > 0 {
        put_u16(buf, Extra_ID::Zip64 as u16);
        put_u16(buf, zip64_len as u16);
        if size >= ZIP32_MAX as i64 {
            put_u64(buf, size as u64);
        }
        if compressed >= ZIP32_MAX as i64 {
            put_u64(buf, compressed as u64);
        }
        if offset >= ZIP32_MAX as i64 {
            put_u64(buf, offset as u64);
        }
    }
    buf.extend_from_slice(&kept_extra);
    buf.extend_from_slice(&stored_text);
    return Ok(());
}

fn put_u32_le(dst: &mut [u8], v: u32) {
    let b = v.to_le_bytes();
    dst.copy_from_slice(&b);
    return;
}

fn put_u64_le(dst: &mut [u8], v: u64) {
    let b = v.to_le_bytes();
    dst.copy_from_slice(&b);
    return;
}
