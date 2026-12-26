//! Tar archive writer with pax, ustar and GNU headers.

use crate::codec::{self, Shared_Input};
use crate::common::*;
use crate::error::{
    compress_error, compress_general, general_error, tar_error, Compress_General_Error, Error,
    General_Error, Io_Error, Tar_Error,
};
use crate::io::{write_full, Seek_From, Stream, Stream_Mode, Stream_Mode_Set};
use std::path::Path;

const RECORD_SIZE: usize = 20 * BLOCK_SIZE;
const WRITE_CHUNK_SIZE: usize = 64 * 1024;
const USTAR_NAME_MAX: usize = 100;
const USTAR_PREFIX_MAX: usize = 155;
const USTAR_OWNER_MAX: usize = 32;
const USTAR_SIZE_MAX: i64 = 0o777_7777_7777;
const USTAR_ID_MAX: i64 = 0o777_7777;
const HEADER_RECORD_MAX: usize = 1 << 20;
const GNU_MAGIC: &[u8] = b"ustar  \0";
const GNU_LONG_NAME: &str = "././@LongLink";
const GNU_BASE256_8_MAX: i64 = (1i64 << 56) - 1;
const PEM_GS: [u8; 1] = [0];

struct Pending_Entry {
    name: Vec<u8>,
    r#type: Entry_Type,
    typeflag: u8,
    size: i64,
    long_name: bool,
    long_link: bool,
    next: i64,
    long: i64,
}

impl Pending_Entry {
    fn new() -> Pending_Entry {
        return Pending_Entry {
            name: Vec::new(),
            r#type: Entry_Type::Regular,
            typeflag: b'0',
            size: 0,
            long_name: false,
            long_link: false,
            next: 0,
            long: 0,
        };
    }
}

/// Destination for a tar writer.
enum Out<'a> {
    Stream(&'a mut dyn Stream),
    Path { temp: String, target: String },
}

/// A tar archive writer.
pub struct Writer<'a> {
    /// Writer settings.
    pub options: Writer_Options,
    out: Out<'a>,
    buffer: Vec<u8>,
    block: [u8; BLOCK_SIZE],
    records: Vec<u8>,
    name: Vec<u8>,
    chunk: Vec<u8>,
    written: i64,
    count: i64,
    archive_in: i64,
    err: Option<Error>,
    committed: bool,
    active: bool,
}

fn check_options(options: &Writer_Options) -> Result<(), Error> {
    if options.options.progress_interval < 0 {
        return Err(general_error(General_Error::Incompatible_Options));
    }
    let has_level = options.level.is_some();
    if let Some(level) = options.level {
        match options.compression {
            Method::Unknown | Method::Store => {
                let _ = level;
                return Err(general_error(General_Error::Incompatible_Options));
            }
            Method::Deflate => {
                if level < 0 || level > 10 {
                    return Err(general_error(General_Error::Incompatible_Options));
                }
            }
            Method::BZip2 => {
                if level < 1 || level > 9 {
                    return Err(general_error(General_Error::Incompatible_Options));
                }
            }
            Method::LZ4 => {
                if level < 1 || level > 12 {
                    return Err(general_error(General_Error::Incompatible_Options));
                }
            }
            Method::LZMA | Method::XZ | Method::Lzip => {
                if level < 0 || level > 9 {
                    return Err(general_error(General_Error::Incompatible_Options));
                }
            }
            _ => return Err(general_error(General_Error::Unsupported_Method)),
        }
    } else {
        match options.compression {
            Method::Unknown
            | Method::Store
            | Method::Deflate
            | Method::BZip2
            | Method::LZ4
            | Method::LZMA
            | Method::XZ
            | Method::Lzip => {}
            _ => return Err(general_error(General_Error::Unsupported_Method)),
        }
    }
    let _ = has_level;
    if options.compression != Method::Unknown && options.compression != Method::Store {
        let level = match options.level {
            Some(v) => v,
            None => default_level(options.compression),
        };
        return codec::validate_writer(options.compression, level, &options.options);
    }
    return Ok(());
}

fn default_level(method: Method) -> i32 {
    return match method {
        Method::Deflate => 6,
        Method::BZip2 => 9,
        Method::LZ4 => 1,
        Method::LZMA | Method::Lzip => 6,
        Method::XZ => 6,
        _ => 0,
    };
}

/// Starts a new tar archive on a stream.
pub fn create_from_stream<'a>(
    stream: &'a mut dyn Stream,
    options: Writer_Options,
) -> Result<Writer<'a>, Error> {
    match check_options(&options) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let modes = stream.query();
    if !modes.contains(Stream_Mode::Write) {
        return Err(Error::Io(Io_Error::Unsupported));
    }
    return Ok(Writer {
        options,
        out: Out::Stream(stream),
        buffer: Vec::new(),
        block: [0u8; BLOCK_SIZE],
        records: Vec::new(),
        name: Vec::new(),
        chunk: Vec::new(),
        written: 0,
        count: 0,
        archive_in: 0,
        err: None,
        committed: false,
        active: true,
    });
}

/// Starts a new tar archive at `path`.
pub fn create_from_path(path: &str, options: Writer_Options) -> Result<Writer<'static>, Error> {
    match check_options(&options) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let temp = format!("{}-temp", path);
    match std::fs::File::create(&temp) {
        Ok(_) => {}
        Err(_) => return Err(Error::Io(Io_Error::Unknown)),
    }
    return Ok(Writer {
        options,
        out: Out::Path {
            temp,
            target: path.to_string(),
        },
        buffer: Vec::new(),
        block: [0u8; BLOCK_SIZE],
        records: Vec::new(),
        name: Vec::new(),
        chunk: Vec::new(),
        written: 0,
        count: 0,
        archive_in: 0,
        err: None,
        committed: false,
        active: true,
    });
}

impl<'a> Writer<'a> {
    fn ready(&self) -> Result<(), Error> {
        if !self.active || self.committed {
            return Err(Error::Io(Io_Error::Closed));
        }
        match self.err {
            Some(err) => return Err(err),
            None => return Ok(()),
        }
    }

    fn emit(&mut self, p: &[u8]) -> Result<(), Error> {
        self.buffer.extend_from_slice(p);
        self.written += p.len() as i64;
        return Ok(());
    }

    fn pad(&mut self, size: i64) -> Result<(), Error> {
        let rest = size % BLOCK_SIZE as i64;
        if rest != 0 {
            let zero = [0u8; BLOCK_SIZE];
            return self.emit(&zero[..(BLOCK_SIZE as i64 - rest) as usize]);
        }
        return Ok(());
    }

    fn entry_name(&mut self, path: &str, directory: bool) -> Result<(), Error> {
        self.name.clear();
        self.name.extend_from_slice(path.as_bytes());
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
            return Err(tar_error(Tar_Error::Invalid_Name));
        }
        let text = match std::str::from_utf8(cleaned) {
            Ok(s) => s,
            Err(_) => return Err(tar_error(Tar_Error::Invalid_Name)),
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
        return Ok(());
    }

    fn progress_mut(&mut self, p: &mut Pending_Entry, done: i64) -> Result<(), Error> {
        let options = self.options.options.clone();
        if options.progress.is_none() {
            return Ok(());
        }
        if done < p.next && done != p.size {
            return Ok(());
        }
        let interval = options.progress_interval();
        if interval < i64::MAX - done {
            p.next = done + interval;
        } else {
            p.next = i64::MAX;
        }
        let handler = match options.progress.as_ref() {
            Some(h) => h,
            None => return Ok(()),
        };
        let progress = Progress {
            bytes_in: done,
            bytes_out: done,
            total_in: p.size,
            total_out: p.size,
            member: String::from_utf8_lossy(&p.name).into_owned(),
            member_index: self.count as i32,
            member_count: -1,
            archive_in: self.archive_in + done,
            archive_total_in: -1,
        };
        if handler.progress(&progress) {
            return Err(compress_error(compress_general(
                Compress_General_Error::Canceled,
            )));
        }
        return Ok(());
    }

    /// Adds a member described by `fi`.
    pub fn write_entry_with_info(
        &mut self,
        fi: &File_Info,
        mut data: Entry_Data,
    ) -> Result<(), Error> {
        match self.ready() {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let start = self.written;
        let result = self.write_member(fi, &mut data);
        match result {
            Ok(()) => return Ok(()),
            Err(err) => {
                if self.written != start {
                    self.err = Some(err);
                }
                return Err(err);
            }
        }
    }

    /// Adds a regular file by name.
    pub fn write_entry(&mut self, name: &str, data: Entry_Data) -> Result<(), Error> {
        let mut fi = File_Info::default();
        fi.path = name.to_string();
        fi.r#type = Entry_Type::Regular;
        fi.modification_time =
            match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
                Ok(d) => d.as_nanos() as i64,
                Err(_) => 0,
            };
        fi.size = -1;
        return self.write_entry_with_info(&fi, data);
    }

    fn write_member(&mut self, fi: &File_Info, data: &mut Entry_Data) -> Result<(), Error> {
        let mut p = Pending_Entry::new();
        p.r#type = if fi.r#type == Entry_Type::Unknown {
            Entry_Type::Regular
        } else {
            fi.r#type
        };
        p.typeflag = match p.r#type {
            Entry_Type::Regular => b'0',
            Entry_Type::Hard_Link => b'1',
            Entry_Type::Symlink => b'2',
            Entry_Type::Character_Device => b'3',
            Entry_Type::Block_Device => b'4',
            Entry_Type::Directory => b'5',
            Entry_Type::Named_Pipe => b'6',
            Entry_Type::Unknown | Entry_Type::Anti => {
                return Err(general_error(General_Error::Unsupported_Entry))
            }
        };
        if p.r#type == Entry_Type::Symlink || p.r#type == Entry_Type::Hard_Link {
            if fi.link_target.is_empty() {
                return Err(general_error(General_Error::Incompatible_Options));
            }
            if fi.link_target.as_bytes().contains(&0) {
                return Err(tar_error(Tar_Error::Invalid_Name));
            }
        }
        match self.entry_name(&fi.path, p.r#type == Entry_Type::Directory) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        p.name = self.name.clone();
        let mut input: Vec<u8> = Vec::new();
        let mut reader_ref: Option<&mut dyn Stream> = None;
        match data {
            Entry_Data::Bytes(bytes) => {
                if p.r#type != Entry_Type::Regular && !bytes.is_empty() {
                    return Err(general_error(General_Error::Incompatible_Options));
                }
                input = bytes.to_vec();
                p.size = input.len() as i64;
            }
            Entry_Data::Reader(reader) => {
                if p.r#type != Entry_Type::Regular {
                    return Err(general_error(General_Error::Incompatible_Options));
                }
                let r: &mut &mut dyn Stream = reader;
                p.size = fi.size;
                if p.size < 0 {
                    let sz = r.size();
                    if sz.1 == Io_Error::None && sz.0 >= 0 {
                        p.size = sz.0;
                    }
                }
                if p.size < 0 {
                    match self.read_unknown(*r, &mut input) {
                        Ok(value) => value,
                        Err(err) => return Err(err),
                    };
                    p.size = input.len() as i64;
                } else {
                    reader_ref = Some(&mut **r);
                }
            }
            Entry_Data::None => {
                p.size = 0;
            }
        }
        match self.build_header(&mut p, fi) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if p.long_name {
            let name = p.name.clone();
            match self.emit_long(b'L', &name) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
        }
        if p.long_link {
            match self.emit_long(b'K', fi.link_target.as_bytes()) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
        }
        if !self.records.is_empty() {
            match self.emit_records(&p) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
        }
        let block = self.block;
        match self.emit(&block) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        p.next = self.options.options.progress_interval();
        if let Some(reader) = reader_ref {
            match self.copy_reader(&mut p, reader) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
        } else {
            let mut step = WRITE_CHUNK_SIZE as i64;
            if self.options.options.progress.is_some() {
                let interval = self.options.options.progress_interval();
                step = interval.max(1).min(WRITE_CHUNK_SIZE as i64);
            }
            let mut done: i64 = 0;
            while done < input.len() as i64 {
                let n = ((input.len() as i64 - done).min(step)) as usize;
                match self.emit(&input[done as usize..done as usize + n]) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                done += n as i64;
                match self.progress_mut(&mut p, done) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
            }
        }
        match self.pad(p.size) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        self.archive_in += p.size;
        self.count += 1;
        return Ok(());
    }

    fn copy_reader(&mut self, p: &mut Pending_Entry, reader: &mut dyn Stream) -> Result<(), Error> {
        if self.chunk.is_empty() {
            self.chunk.resize(WRITE_CHUNK_SIZE, 0);
        }
        let mut done: i64 = 0;
        while done < p.size {
            let want = (p.size - done).min(self.chunk.len() as i64) as usize;
            let mut chunk = self.chunk.clone();
            let (n, err) = read_some_stream(reader, &mut chunk[..want]);
            if n > 0 {
                match self.emit(&chunk[..n]) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                done += n as i64;
                match self.progress_mut(p, done) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                continue;
            }
            if err == Io_Error::EOF || err == Io_Error::Unexpected_EOF {
                return Err(tar_error(Tar_Error::Size_Mismatch));
            }
            if err != Io_Error::None {
                return Err(Error::Io(err));
            }
        }
        let mut probe = [0u8; 1];
        let pr = reader.read(&mut probe);
        if pr.0 > 0 {
            return Err(tar_error(Tar_Error::Size_Mismatch));
        }
        if pr.1 != Io_Error::None && pr.1 != Io_Error::EOF {
            return Err(Error::Io(pr.1));
        }
        return Ok(());
    }

    fn read_unknown(&mut self, reader: &mut dyn Stream, out: &mut Vec<u8>) -> Result<(), Error> {
        let limit = self.options.options.max_memory;
        if self.chunk.is_empty() {
            self.chunk.resize(WRITE_CHUNK_SIZE, 0);
        }
        loop {
            let mut chunk = self.chunk.clone();
            let (n, err) = read_some_stream(reader, &mut chunk);
            if n > 0 {
                if limit > 0 && out.len() as i64 + n as i64 > limit {
                    return Err(compress_error(compress_general(
                        Compress_General_Error::Memory_Limit_Exceeded,
                    )));
                }
                out.extend_from_slice(&chunk[..n]);
            }
            if err == Io_Error::EOF {
                return Ok(());
            }
            if err != Io_Error::None {
                return Err(Error::Io(err));
            }
        }
    }

    fn build_header(&mut self, p: &mut Pending_Entry, fi: &File_Info) -> Result<(), Error> {
        if self.options.format == Write_Format::GNU {
            return self.build_gnu_header(p, fi);
        }
        self.records.clear();
        self.block = [0u8; BLOCK_SIZE];
        let uid = if fi.uid > 0 { fi.uid } else { 0 };
        let gid = if fi.gid > 0 { fi.gid } else { 0 };
        let mut user = fi.user.clone();
        let mut group = fi.group.clone();
        let mut mtime = fi.modification_time;
        let mut uid_mut = uid;
        let mut gid_mut = gid;
        if self.options.deterministic {
            uid_mut = 0;
            gid_mut = 0;
            user = String::new();
            group = String::new();
            mtime = 0;
        }
        let link = if p.r#type == Entry_Type::Symlink || p.r#type == Entry_Type::Hard_Link {
            fi.link_target.as_str()
        } else {
            ""
        };
        if std::str::from_utf8(&p.name).is_err()
            || std::str::from_utf8(link.as_bytes()).is_err()
            || std::str::from_utf8(user.as_bytes()).is_err()
            || std::str::from_utf8(group.as_bytes()).is_err()
        {
            match self.add_record("hdrcharset", "BINARY") {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
        }
        let name_str = String::from_utf8_lossy(&p.name).into_owned();
        if !is_ascii(&name_str) {
            match self.add_record("path", &name_str) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            put_sanitized(&mut self.block[0..USTAR_NAME_MAX], name_str.as_bytes());
        } else if name_str.len() <= USTAR_NAME_MAX {
            copy_into(&mut self.block[0..USTAR_NAME_MAX], name_str.as_bytes());
        } else if let Some(split) = ustar_split(&name_str) {
            copy_into(
                &mut self.block[345..345 + USTAR_PREFIX_MAX],
                &name_str.as_bytes()[..split],
            );
            copy_into(
                &mut self.block[0..USTAR_NAME_MAX],
                &name_str.as_bytes()[split + 1..],
            );
        } else {
            match self.add_record("path", &name_str) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            put_sanitized(&mut self.block[0..USTAR_NAME_MAX], name_str.as_bytes());
        }
        put_octal(&mut self.block[100..108], header_mode(p, fi));
        match self.put_id(108..116, "uid", uid_mut) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        match self.put_id(116..124, "gid", gid_mut) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if p.r#type == Entry_Type::Regular && p.size > USTAR_SIZE_MAX {
            match self.add_record("size", &p.size.to_string()) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
        } else if p.r#type == Entry_Type::Regular {
            put_octal(&mut self.block[124..136], p.size);
        } else {
            put_octal(&mut self.block[124..136], 0);
        }
        let nanos = mtime;
        let seconds = nanos / 1_000_000_000;
        if self.options.format == Write_Format::Ustar {
            let floored = floor_seconds(nanos);
            if floored < 0 || floored > USTAR_SIZE_MAX {
                return Err(general_error(General_Error::Incompatible_Options));
            }
            put_octal(&mut self.block[136..148], floored);
        } else if nanos % 1_000_000_000 != 0 || seconds < 0 || seconds > USTAR_SIZE_MAX {
            let pax = pax_time(nanos);
            match self.add_record("mtime", &pax) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            put_octal(
                &mut self.block[136..148],
                seconds.max(0).min(USTAR_SIZE_MAX),
            );
        } else {
            put_octal(&mut self.block[136..148], seconds);
        }
        self.block[156] = p.typeflag;
        if p.r#type == Entry_Type::Symlink || p.r#type == Entry_Type::Hard_Link {
            let target = fi.link_target.as_str();
            if is_ascii(target) && target.len() <= USTAR_NAME_MAX {
                copy_into(&mut self.block[157..257], target.as_bytes());
            } else {
                match self.add_record("linkpath", target) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                put_sanitized(&mut self.block[157..257], target.as_bytes());
            }
        }
        copy_into(&mut self.block[257..263], b"ustar\0");
        copy_into(&mut self.block[263..265], b"00");
        match self.put_owner(265..297, "uname", &user) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        match self.put_owner(297..329, "gname", &group) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if p.r#type == Entry_Type::Character_Device || p.r#type == Entry_Type::Block_Device {
            if fi.device[0] as i64 > USTAR_ID_MAX || fi.device[1] as i64 > USTAR_ID_MAX {
                return Err(general_error(General_Error::Incompatible_Options));
            }
            put_octal(&mut self.block[329..337], fi.device[0] as i64);
            put_octal(&mut self.block[337..345], fi.device[1] as i64);
        }
        put_checksum(&mut self.block);
        if self.records.len() > HEADER_RECORD_MAX {
            return Err(tar_error(Tar_Error::Header_Too_Large));
        }
        return Ok(());
    }

    fn build_gnu_header(&mut self, p: &mut Pending_Entry, fi: &File_Info) -> Result<(), Error> {
        self.records.clear();
        self.block = [0u8; BLOCK_SIZE];
        p.long_name = p.name.len() > USTAR_NAME_MAX;
        copy_into(&mut self.block[0..USTAR_NAME_MAX], &p.name);
        put_octal(&mut self.block[100..108], header_mode(p, fi));
        let mut uid = if fi.uid > 0 { fi.uid } else { 0 };
        let mut gid = if fi.gid > 0 { fi.gid } else { 0 };
        let mut user = fi.user.clone();
        let mut group = fi.group.clone();
        let mut mtime = fi.modification_time;
        let mut atime = fi.access_time;
        if self.options.deterministic {
            uid = 0;
            gid = 0;
            user = String::new();
            group = String::new();
            mtime = 0;
            atime = 0;
        }
        match put_gnu_number(&mut self.block[108..116], uid) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        match put_gnu_number(&mut self.block[116..124], gid) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        match put_gnu_number(
            &mut self.block[124..136],
            if p.r#type == Entry_Type::Regular {
                p.size
            } else {
                0
            },
        ) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        match put_gnu_number(&mut self.block[136..148], floor_seconds(mtime)) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        self.block[156] = p.typeflag;
        let mut long: i64 = if p.long_name {
            p.name.len() as i64 + 1
        } else {
            0
        };
        if p.r#type == Entry_Type::Symlink || p.r#type == Entry_Type::Hard_Link {
            let target = fi.link_target.as_str();
            p.long_link = target.len() > USTAR_NAME_MAX;
            copy_into(&mut self.block[157..257], target.as_bytes());
            if p.long_link {
                long += target.len() as i64 + 1;
            }
        }
        copy_into(&mut self.block[257..265], GNU_MAGIC);
        if user.len() > USTAR_OWNER_MAX || user.as_bytes().contains(&0) {
            return Err(general_error(General_Error::Incompatible_Options));
        }
        if group.len() > USTAR_OWNER_MAX || group.as_bytes().contains(&0) {
            return Err(general_error(General_Error::Incompatible_Options));
        }
        copy_into(&mut self.block[265..297], user.as_bytes());
        copy_into(&mut self.block[297..329], group.as_bytes());
        if p.r#type == Entry_Type::Character_Device || p.r#type == Entry_Type::Block_Device {
            match put_gnu_number(&mut self.block[329..337], fi.device[0] as i64) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            match put_gnu_number(&mut self.block[337..345], fi.device[1] as i64) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
        }
        if atime != 0 {
            match put_gnu_number(&mut self.block[345..357], floor_seconds(atime)) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
        }
        put_checksum(&mut self.block);
        if long > HEADER_RECORD_MAX as i64 {
            return Err(tar_error(Tar_Error::Header_Too_Large));
        }
        return Ok(());
    }

    fn add_record(&mut self, key: &str, value: &str) -> Result<(), Error> {
        if self.options.format == Write_Format::Ustar {
            return Err(general_error(General_Error::Incompatible_Options));
        }
        let body = key.len() + value.len() + 3;
        let mut digits = 1usize;
        let mut n = body;
        loop {
            n /= 10;
            if n == 0 {
                break;
            }
            digits += 1;
        }
        loop {
            let total = body + digits;
            let td = digits_of(total);
            if td == digits {
                break;
            }
            digits += 1;
        }
        let total = body + digits;
        self.records.extend_from_slice(total.to_string().as_bytes());
        self.records.push(b' ');
        self.records.extend_from_slice(key.as_bytes());
        self.records.push(b'=');
        self.records.extend_from_slice(value.as_bytes());
        self.records.push(b'\n');
        return Ok(());
    }

    fn put_id(&mut self, field: std::ops::Range<usize>, key: &str, id: i64) -> Result<(), Error> {
        if id > USTAR_ID_MAX {
            match self.add_record(key, &id.to_string()) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            put_octal(&mut self.block[field], 0);
            return Ok(());
        }
        put_octal(&mut self.block[field], id);
        return Ok(());
    }

    fn put_owner(
        &mut self,
        field: std::ops::Range<usize>,
        key: &str,
        name: &str,
    ) -> Result<(), Error> {
        if name.as_bytes().contains(&0) {
            return Err(general_error(General_Error::Incompatible_Options));
        }
        if is_ascii(name) && name.len() <= field.len() {
            copy_into(&mut self.block[field], name.as_bytes());
            return Ok(());
        }
        match self.add_record(key, name) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        put_sanitized(&mut self.block[field], name.as_bytes());
        return Ok(());
    }

    fn emit_long(&mut self, typeflag: u8, value: &[u8]) -> Result<(), Error> {
        let mut header = [0u8; BLOCK_SIZE];
        copy_into(&mut header[0..], GNU_LONG_NAME.as_bytes());
        put_octal(&mut header[100..108], 0o644);
        put_octal(&mut header[108..116], 0);
        put_octal(&mut header[116..124], 0);
        put_octal(&mut header[124..136], value.len() as i64 + 1);
        put_octal(&mut header[136..148], 0);
        header[156] = typeflag;
        copy_into(&mut header[257..265], GNU_MAGIC);
        copy_into(&mut header[265..297], b"root");
        copy_into(&mut header[297..329], b"root");
        put_checksum(&mut header);
        match self.emit(&header) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        match self.emit(value) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        match self.emit(&PEM_GS[..1]) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        return self.pad(value.len() as i64 + 1);
    }

    fn emit_records(&mut self, p: &Pending_Entry) -> Result<(), Error> {
        let mut header = [0u8; BLOCK_SIZE];
        let prefix = b"PaxHeaders/";
        copy_into(&mut header[0..], prefix);
        let name_str = String::from_utf8_lossy(&p.name).into_owned();
        let mut base = name_str.trim_end_matches('/').to_string();
        if let Some(pos) = base.rfind('/') {
            base = base[pos + 1..].to_string();
        }
        put_sanitized(&mut header[prefix.len()..USTAR_NAME_MAX], base.as_bytes());
        put_octal(&mut header[100..108], 0o644);
        put_octal(&mut header[108..116], 0);
        put_octal(&mut header[116..124], 0);
        put_octal(&mut header[124..136], self.records.len() as i64);
        copy_into(&mut header[136..148], &self.block[136..148]);
        header[156] = b'x';
        copy_into(&mut header[257..263], b"ustar\0");
        copy_into(&mut header[263..265], b"00");
        put_checksum(&mut header);
        match self.emit(&header) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let records = self.records.clone();
        match self.emit(&records) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        return self.pad(records.len() as i64);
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
        let zero = [0u8; BLOCK_SIZE];
        let mut k: usize = 0;
        while k < 2 {
            match self.emit(&zero) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            k += 1;
        }
        while self.written % RECORD_SIZE as i64 != 0 {
            match self.emit(&zero) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
        }
        let method = if self.options.compression == Method::Unknown {
            Method::Store
        } else {
            self.options.compression
        };
        let level = match self.options.level {
            Some(v) => v,
            None => default_level(method),
        };
        let mut packed = Vec::new();
        let plain = self.buffer.clone();
        match codec::compress_tar(method, &plain, level, &self.options.options, &mut packed) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        match &mut self.out {
            Out::Stream(stream) => match write_full(*stream, &packed) {
                Ok(()) => {}
                Err(err) => return Err(Error::Io(err)),
            },
            Out::Path { temp, target } => {
                let old_perms = match std::fs::metadata(&target) {
                    Ok(m) => Some(m.permissions()),
                    Err(_) => None,
                };
                match std::fs::write(&temp, &packed) {
                    Ok(()) => {}
                    Err(_) => return Err(Error::Io(Io_Error::Unknown)),
                }
                if let Some(perms) = old_perms {
                    let _ = std::fs::set_permissions(&temp, perms);
                }
                let temp_s = temp.clone();
                let target_s = target.clone();
                match replace_file(&temp_s, &target_s) {
                    Ok(()) => {}
                    Err(_) => return Err(Error::Io(Io_Error::Unknown)),
                }
            }
        }
        return Ok(());
    }

    /// Closes the writer.
    pub fn close(&mut self) {
        if !self.committed {
            if let Out::Path { temp, .. } = &self.out {
                let _ = std::fs::remove_file(temp);
            }
        }
        self.active = false;
        return;
    }

    /// Adds a directory tree.
    pub fn write_directory(&mut self, dir: &str, prefix: &str) -> Result<(), Error> {
        match self.ready() {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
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
                fi.modification_time = metadata_time(&meta);
                fi.unix_mode = metadata_mode(&meta);
            }
            match self.write_entry_with_info(&fi, Entry_Data::None) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
        }
        let mut i: usize = 0;
        while i < entries.len() {
            let rel = &entries[i];
            let full = root.join(rel);
            let meta = match std::fs::symlink_metadata(&full) {
                Ok(m) => m,
                Err(_) => return Err(Error::Io(Io_Error::Unknown)),
            };
            let ft = meta.file_type();
            let mut name = String::new();
            if !prefix.is_empty() {
                name.push_str(prefix);
                name.push('/');
            }
            name.push_str(rel);
            let mut fi = File_Info::default();
            fi.path = name;
            fi.modification_time = metadata_time(&meta);
            fi.unix_mode = metadata_mode(&meta);
            if ft.is_dir() {
                fi.r#type = Entry_Type::Directory;
                match self.write_entry_with_info(&fi, Entry_Data::None) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
            } else if ft.is_symlink() {
                let target = match std::fs::read_link(&full) {
                    Ok(t) => t.to_string_lossy().into_owned(),
                    Err(_) => return Err(Error::Io(Io_Error::Unknown)),
                };
                fi.r#type = Entry_Type::Symlink;
                fi.link_target = target;
                match self.write_entry_with_info(&fi, Entry_Data::None) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
            } else if ft.is_file() {
                let bytes = match std::fs::read(&full) {
                    Ok(b) => b,
                    Err(_) => return Err(Error::Io(Io_Error::Unknown)),
                };
                fi.r#type = Entry_Type::Regular;
                fi.size = bytes.len() as i64;
                match self.write_entry_with_info(&fi, Entry_Data::Bytes(&bytes)) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
            }
            i += 1;
        }
        return Ok(());
    }
}

/// Closes a writer.
pub fn close_writer(writer: &mut Writer<'_>) {
    writer.close();
    return;
}

fn read_some_stream(reader: &mut dyn Stream, p: &mut [u8]) -> (usize, Io_Error) {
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

fn digits_of(n: usize) -> usize {
    let mut x = n;
    let mut d = 1usize;
    loop {
        x /= 10;
        if x == 0 {
            return d;
        }
        d += 1;
    }
}

fn header_mode(p: &Pending_Entry, fi: &File_Info) -> i64 {
    let mut mode = fi.unix_mode & UNIX_PERMISSION_MASK;
    if mode == 0 {
        mode = match p.r#type {
            Entry_Type::Directory => 0o755,
            Entry_Type::Symlink => 0o777,
            _ => 0o644,
        };
    }
    return mode as i64;
}

fn ustar_split(name: &str) -> Option<usize> {
    let bytes = name.as_bytes();
    let mut i = USTAR_PREFIX_MAX.min(bytes.len().saturating_sub(1));
    while i > 0 {
        if bytes[i] == b'/' {
            let rest = bytes.len() - i - 1;
            if rest > USTAR_NAME_MAX {
                return None;
            }
            if rest > 0 {
                return Some(i);
            }
        }
        i -= 1;
    }
    return None;
}

fn pax_time(nanos: i64) -> String {
    let magnitude: u64 = if nanos >= 0 {
        nanos as u64
    } else {
        (-(nanos + 1)) as u64 + 1
    };
    let mut out = String::new();
    if nanos < 0 {
        out.push('-');
    }
    out.push_str(&(magnitude / 1_000_000_000).to_string());
    let mut fraction = magnitude % 1_000_000_000;
    if fraction != 0 {
        let mut digits = [0u8; 9];
        let mut i: isize = 8;
        while i >= 0 {
            digits[i as usize] = b'0' + (fraction % 10) as u8;
            fraction /= 10;
            i -= 1;
        }
        let mut end: usize = 9;
        while end > 0 && digits[end - 1] == b'0' {
            end -= 1;
        }
        out.push('.');
        out.push_str(&String::from_utf8_lossy(&digits[..end]));
    }
    return out;
}

fn put_octal(field: &mut [u8], value: i64) {
    let mut v = value as u64;
    let mut i = field.len() as isize - 2;
    while i >= 0 {
        field[i as usize] = b'0' + (v & 7) as u8;
        v >>= 3;
        i -= 1;
    }
    field[field.len() - 1] = 0;
    return;
}

fn put_gnu_number(field: &mut [u8], value: i64) -> Result<(), Error> {
    let digits = field.len() as u32 - 1;
    if value >= 0 && value < (1i64 << (3 * digits)) {
        put_octal(field, value);
        return Ok(());
    }
    if field.len() <= 8 && (value > GNU_BASE256_8_MAX || value < -GNU_BASE256_8_MAX - 1) {
        return Err(general_error(General_Error::Incompatible_Options));
    }
    let mut v = value;
    let mut i = field.len() as isize - 1;
    while i >= 0 {
        field[i as usize] = (v & 0xff) as u8;
        v >>= 8;
        i -= 1;
    }
    field[0] |= 0x80;
    return Ok(());
}

fn put_checksum(b: &mut [u8; BLOCK_SIZE]) {
    let mut i: usize = 148;
    while i < 156 {
        b[i] = b' ';
        i += 1;
    }
    let mut sum: i64 = 0;
    i = 0;
    while i < BLOCK_SIZE {
        sum += b[i] as i64;
        i += 1;
    }
    put_octal(&mut b[148..155], sum);
    b[155] = b' ';
    return;
}

fn put_sanitized(field: &mut [u8], s: &[u8]) {
    let n = field.len().min(s.len());
    let mut i: usize = 0;
    while i < n {
        let c = s[i];
        field[i] = if c >= 0x20 && c < 0x7f { c } else { b'_' };
        i += 1;
    }
    return;
}

fn copy_into(dst: &mut [u8], src: &[u8]) {
    let n = dst.len().min(src.len());
    dst[..n].copy_from_slice(&src[..n]);
    return;
}

fn is_ascii(s: &str) -> bool {
    let bytes = s.as_bytes();
    let mut i: usize = 0;
    while i < bytes.len() {
        if bytes[i] >= 0x80 || bytes[i] == 0 {
            return false;
        }
        i += 1;
    }
    return true;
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
            if !out.contains(&rel) {
                out.push(rel);
            }
            let meta = match std::fs::symlink_metadata(&full) {
                Ok(m) => m,
                Err(_) => return Err(Error::Io(Io_Error::Unknown)),
            };
            if meta.file_type().is_dir() {
                dirs.push(full);
            }
            k += 1;
        }
    }
    return Ok(());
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

fn metadata_mode(meta: &std::fs::Metadata) -> u32 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        return meta.permissions().mode() & UNIX_PERMISSION_MASK;
    }
    #[cfg(windows)]
    {
        if meta.is_dir() {
            if meta.permissions().readonly() {
                return 0o555;
            }
            return 0o755;
        }
        if meta.permissions().readonly() {
            return 0o444;
        }
        return 0o644;
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = meta;
        return 0;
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
