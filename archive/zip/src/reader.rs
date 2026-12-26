//! ZIP archive reader, member iterator and extraction.

use crate::cipher::{self, Cipher, Cipher_Kind};
use crate::codec::{self, Decode_Sink, Legacy_Method};
use crate::common::*;
use crate::crypto;
use crate::error::{
    compress_error, compress_general, general_error, io_error, zip_error, Compress_General_Error,
    Error, General_Error, Io_Error, Zip_Error,
};
use crate::format::*;
use crate::io::{write_full, Seek_From, Stream, Stream_Mode, Stream_Mode_Set};
use crate::store::Store;
use std::sync::Arc;

/// Maximum bytes searched from the end for the end-of-central-directory record.
const END_SEARCH_MAX: usize = END_RECORD_SIZE + 0xFFFF + ZIP64_LOCATOR_SIZE;
/// Size of one copy chunk for stored members.
const COPY_CHUNK_SIZE: usize = 64 * 1024;
/// AES-256 key size in bytes.
const AES_KEY_SIZE_256: usize = 32;
/// AES salt size for AES-256.
const AES_SALT_SIZE: usize = AES_KEY_SIZE_256 / 2;
/// AES verifier size.
const AES_VERIFIER_SIZE: usize = 2;
/// AES authentication MAC size.
const AES_MAC_SIZE: usize = 10;
/// AES extra field data size.
const AES_EXTRA_SIZE: usize = 7;
/// Number of PBKDF2 iterations for WinZip AES.
const AES_ITERATIONS: usize = 1000;
/// ZipCrypto encryption header size.
const ZIPCRYPTO_HEADER_SIZE: usize = 12;
/// Local header zip64 extra field size limit.
const LOCAL_HEADER_SIZE_FIXED: usize = LOCAL_HEADER_SIZE;

/// The section of a member's stored data, after any encryption header.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Section {
    pub offset: i64,
    pub end: i64,
}

/// A parsed ZIP reader.
pub struct Reader {
    pub(crate) store: Store,
    /// Decoder limits and progress callback.
    pub options: Compress_Options,
    pub(crate) directory: Vec<u8>,
    pub(crate) records: Vec<Record>,
    pub(crate) order: Vec<usize>,
    pub(crate) names: Vec<u8>,
    pub(crate) index: Vec<Name_Index>,
    /// Decoded archive comment.
    pub comment: String,
    /// Raw comment bytes.
    pub raw_comment: Vec<u8>,
    /// Offset adjustment for prepended data.
    pub base: i64,
    pub(crate) dir_start: i64,
    /// Whether a zip64 end record was used.
    pub zip64: bool,
    /// Handle generation.
    pub generation: u32,
    /// Timezone used for DOS timestamps.
    pub zone: Option<Zone>,
}

impl Default for Reader {
    fn default() -> Reader {
        return Reader {
            store: Store::from_slice(&[]),
            options: Compress_Options::default(),
            directory: Vec::new(),
            records: Vec::new(),
            order: Vec::new(),
            names: Vec::new(),
            index: Vec::new(),
            comment: String::new(),
            raw_comment: Vec::new(),
            base: 0,
            dir_start: 0,
            zip64: false,
            generation: 0,
            zone: None,
        };
    }
}

/// A member's unwrapped member reader, returned by `open_member` or `open_current`.
pub struct Member<'a> {
    reader: &'a Reader,
    index: usize,
    data_offset: i64,
    password: String,
    data: Vec<u8>,
    position: usize,
    loaded: bool,
    size: i64,
    failed: Option<Error>,
}

impl<'a> Member<'a> {
    /// Returns the member's declared uncompressed size.
    pub fn size(&self) -> i64 {
        return self.size;
    }

    /// Reads up to `p.len()` decompressed bytes.
    pub fn read(&mut self, p: &mut [u8]) -> (usize, Io_Error) {
        if !self.loaded {
            self.loaded = true;
            let mut out = Vec::new();
            let mut options = Read_Options::default();
            options.password = self.password.clone();
            match self.reader.extract_index_to_dynamic(
                self.index,
                self.data_offset,
                &mut out,
                &options,
            ) {
                Ok(()) => {
                    self.data = out;
                }
                Err(err) => {
                    self.failed = Some(err);
                    return (0, error_to_io(err));
                }
            }
        }
        if let Some(err) = self.failed {
            return (0, error_to_io(err));
        }
        if p.is_empty() {
            return (0, Io_Error::None);
        }
        if self.position >= self.data.len() {
            return (0, Io_Error::EOF);
        }
        let mut n = p.len();
        if n > self.data.len() - self.position {
            n = self.data.len() - self.position;
        }
        p[..n].copy_from_slice(&self.data[self.position..self.position + n]);
        self.position += n;
        return (n, Io_Error::None);
    }
}

fn error_to_io(err: Error) -> Io_Error {
    return match err {
        Error::Io(e) => e,
        Error::Zip(Zip_Error::Truncated) => Io_Error::Unexpected_EOF,
        _ => Io_Error::Unknown,
    };
}

impl<'a> Stream for Member<'a> {
    fn query(&mut self) -> Stream_Mode_Set {
        let mut set = Stream_Mode_Set::empty();
        set.insert(Stream_Mode::Read);
        set.insert(Stream_Mode::Size);
        set.insert(Stream_Mode::Query);
        return set;
    }
    fn read(&mut self, p: &mut [u8]) -> (usize, Io_Error) {
        return Member::read(self, p);
    }
    fn size(&mut self) -> (i64, Io_Error) {
        return (self.size, Io_Error::None);
    }
}

/// Walks a reader's members in storage order.
pub struct Iterator<'a> {
    reader: &'a Reader,
    position: isize,
    index: i32,
    pub(crate) entry: Entry,
    has_entry: bool,
}

impl Reader {
    /// Opens an archive from a byte slice.
    pub fn open_from_bytes(data: &[u8], options: Compress_Options) -> Result<Reader, Error> {
        let mut reader = Reader {
            store: Store::from_slice(data),
            options,
            ..Reader::default()
        };
        match reader.load() {
            Ok(()) => return Ok(reader),
            Err(err) => return Err(err),
        }
    }

    /// Opens an archive from an owned byte vector.
    pub fn open_from_vec(data: Vec<u8>, options: Compress_Options) -> Result<Reader, Error> {
        let mut reader = Reader {
            store: Store::from_vec(data),
            options,
            ..Reader::default()
        };
        match reader.load() {
            Ok(()) => return Ok(reader),
            Err(err) => return Err(err),
        }
    }

    /// Opens an archive from a seekable stream.
    pub fn open_from_stream(
        stream: Box<dyn Stream>,
        options: Compress_Options,
    ) -> Result<Reader, Error> {
        let mut s = stream;
        let modes = s.query();
        if !(modes.contains(Stream_Mode::Read_At)
            || (modes.contains(Stream_Mode::Seek) && modes.contains(Stream_Mode::Read)))
        {
            return Err(general_error(General_Error::Not_Seekable));
        }
        let size_result = s.size();
        if size_result.1 != Io_Error::None {
            return Err(general_error(General_Error::Not_Seekable));
        }
        let mut reader = Reader {
            store: Store::from_stream(s, size_result.0),
            options,
            ..Reader::default()
        };
        match reader.load() {
            Ok(()) => return Ok(reader),
            Err(err) => return Err(err),
        }
    }

    /// Opens an archive from a filesystem path.
    pub fn open_from_path(path: &str, options: Compress_Options) -> Result<Reader, Error> {
        let data = match std::fs::read(path) {
            Ok(d) => d,
            Err(_) => return Err(Error::Io(Io_Error::Unknown)),
        };
        return Reader::open_from_vec(data, options);
    }

    /// Closes the reader (a no-op in Rust; provided for API parity).
    pub fn close(&mut self) {
        return;
    }

    /// Returns an archive summary.
    pub fn info(&self) -> Archive_Info {
        return Archive_Info {
            format: Format::Zip,
            member_count: self.records.len() as i32,
            comment: self.comment.clone(),
            compression: Method::Unknown,
        };
    }

    fn load(&mut self) -> Result<(), Error> {
        if self.options.progress_interval < 0 {
            return Err(general_error(General_Error::Incompatible_Options));
        }
        let end = match self.read_end() {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        self.zip64 = end.zip64;
        let mut central_start = end.central_offset + self.base;
        if end.central_size > 0
            && self.base != 0
            && !match self.signature_at(central_start, SIG_CENTRAL) {
                Ok(value) => value,
                Err(err) => return Err(err),
            }
            && match self.signature_at(end.central_offset, SIG_CENTRAL) {
                Ok(value) => value,
                Err(err) => return Err(err),
            }
        {
            self.base = 0;
            central_start = end.central_offset;
        }
        if end.central_size > i64::MAX / 2 {
            return Err(Error::Io(Io_Error::Unknown));
        }
        self.dir_start = central_start;
        if self.store.memory {
            let data = match self.store.bytes() {
                Some(d) => d,
                None => return Err(zip_error(Zip_Error::Truncated)),
            };
            if central_start < 0 || central_start as usize > data.len() {
                return Err(zip_error(Zip_Error::Truncated));
            }
            let start = central_start as usize;
            let size = end.central_size as usize;
            if size > data.len() - start {
                return Err(zip_error(Zip_Error::Truncated));
            }
            self.directory = data[start..start + size].to_vec();
        } else {
            if end.central_size < 0 || end.central_size > i64::MAX / 2 {
                return Err(Error::Io(Io_Error::Unknown));
            }
            self.directory = vec![0u8; end.central_size as usize];
            let dir = self.directory.clone();
            let mut directory = dir;
            match self.store.read(&mut directory, central_start) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            self.directory = directory;
        }
        match self.parse_directory(end) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let mut comment = Vec::new();
        let is_utf8 = std::str::from_utf8(&self.raw_comment).is_ok();
        append_text(&mut comment, &self.raw_comment, is_utf8);
        self.comment = String::from_utf8_lossy(&comment).into_owned();
        self.generation = 1;
        return Ok(());
    }

    fn read_end(&mut self) -> Result<Directory_End, Error> {
        let size = self.store.size;
        if size < END_RECORD_SIZE as i64 {
            return Err(zip_error(Zip_Error::End_Not_Found));
        }
        let tail_size = if size < END_SEARCH_MAX as i64 {
            size
        } else {
            END_SEARCH_MAX as i64
        };
        let tail_start = size - tail_size;
        let tail = if self.store.memory {
            let data = match self.store.bytes() {
                Some(d) => d,
                None => return Err(zip_error(Zip_Error::End_Not_Found)),
            };
            data[tail_start as usize..].to_vec()
        } else {
            let mut buf = vec![0u8; tail_size as usize];
            match self.store.read(&mut buf, tail_start) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            buf
        };
        let pos = match find_end(&tail) {
            Some(p) => p,
            None => return Err(zip_error(Zip_Error::End_Not_Found)),
        };
        let record = match parse_end(&tail[pos..]) {
            Some(r) => r,
            None => return Err(zip_error(Zip_Error::End_Not_Found)),
        };
        let comment_len = {
            let max = tail.len() - pos - END_RECORD_SIZE;
            let wanted = record.comment_length as usize;
            if wanted > max {
                max
            } else {
                wanted
            }
        };
        self.raw_comment =
            tail[pos + END_RECORD_SIZE..pos + END_RECORD_SIZE + comment_len].to_vec();
        let mut end = Directory_End {
            end_offset: tail_start + pos as i64,
            records_offset: 0,
            central_offset: record.central_offset as i64,
            central_size: record.central_size as i64,
            entry_count: record.entries_total as i64,
            zip64: false,
        };
        let mut directory_end = end.end_offset;
        let mut has_locator = false;
        let mut locator = Zip64_Locator::default();
        if pos >= ZIP64_LOCATOR_SIZE {
            if let Some(l) = parse_zip64_locator(&tail[pos - ZIP64_LOCATOR_SIZE..pos]) {
                locator = l;
                has_locator = true;
            }
        }
        if has_locator {
            if locator.disk != 0 || locator.total_disks > 1 {
                return Err(zip_error(Zip_Error::Split_Archive));
            }
            let (zip64, zip64_offset) = match self.read_zip64_end(
                locator.end_offset as i64,
                end.end_offset - ZIP64_LOCATOR_SIZE as i64,
            ) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            if zip64.disk != 0 || zip64.central_disk != 0 {
                return Err(zip_error(Zip_Error::Split_Archive));
            }
            if zip64.entries_total > i64::MAX as u64
                || zip64.central_size > i64::MAX as u64
                || zip64.central_offset > i64::MAX as u64
            {
                return Err(zip_error(Zip_Error::Invalid_Zip64_End));
            }
            end.entry_count = zip64.entries_total as i64;
            end.central_size = zip64.central_size as i64;
            end.central_offset = zip64.central_offset as i64;
            end.zip64 = true;
            directory_end = zip64_offset;
        } else {
            if record.disk != 0 || record.central_disk != 0 {
                return Err(zip_error(Zip_Error::Split_Archive));
            }
            if record.central_offset == 0xFFFF_FFFF {
                end.central_offset = directory_end - end.central_size;
            }
        }
        if end.central_size > directory_end || end.central_offset < 0 {
            return Err(zip_error(Zip_Error::Invalid_End));
        }
        self.base = directory_end - end.central_size - end.central_offset;
        if self.base < 0 {
            return Err(zip_error(Zip_Error::Invalid_End));
        }
        end.records_offset = directory_end;
        return Ok(end);
    }

    fn read_zip64_end(
        &self,
        offset: i64,
        locator_offset: i64,
    ) -> Result<(Zip64_End_Record, i64), Error> {
        let candidates = [offset, locator_offset - ZIP64_END_RECORD_SIZE as i64];
        let mut k: usize = 0;
        while k < candidates.len() {
            let candidate = candidates[k];
            if candidate < 0 || candidate + ZIP64_END_RECORD_SIZE as i64 > locator_offset {
                k += 1;
                continue;
            }
            let mut buf = [0u8; ZIP64_END_RECORD_SIZE];
            if self.store.read(&mut buf, candidate).is_err() {
                k += 1;
                continue;
            }
            if let Some(found) = parse_zip64_end(&buf) {
                return Ok((found, candidate));
            }
            k += 1;
        }
        return Err(zip_error(Zip_Error::Invalid_Zip64_End));
    }

    fn parse_directory(&mut self, end: Directory_End) -> Result<(), Error> {
        let mut records: Vec<Record> = Vec::new();
        let mut names: Vec<u8> = Vec::new();
        let mut offset: usize = 0;
        while offset < self.directory.len() {
            let (header, name, extra, comment, next) = match parse_central(&self.directory, offset)
            {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            let mut size = header.uncompressed_size as i64;
            let mut compressed = header.compressed_size as i64;
            let mut local = header.local_header_offset as i64;
            let mut disk = header.start_disk as u32;
            if size == 0xFFFF_FFFF
                || compressed == 0xFFFF_FFFF
                || local == 0xFFFF_FFFF
                || disk == 0xFFFF
            {
                match find_extra(extra, Extra_ID::Zip64) {
                    Some(data) => {
                        if !apply_zip64(data, &mut size, &mut compressed, &mut local, &mut disk) {
                            return Err(zip_error(Zip_Error::Invalid_Extra_Field));
                        }
                    }
                    None => return Err(zip_error(Zip_Error::Invalid_Extra_Field)),
                }
            }
            if disk != 0 {
                return Err(zip_error(Zip_Error::Split_Archive));
            }
            let mut rec = Record {
                central: offset,
                local_offset: local + self.base,
                compressed_size: compressed,
                size,
                path: names.len(),
                path_length: 0,
                comment: 0,
                comment_length: 0,
                end: end.records_offset,
            };
            match decode_name(&mut names, name, header.flags, header.made_by_host, extra) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            rec.path_length = names.len() - rec.path;
            rec.comment = names.len();
            let comment_utf8 = std::str::from_utf8(comment).is_ok();
            append_text(&mut names, comment, comment_utf8);
            rec.comment_length = names.len() - rec.comment;
            records.push(rec);
            offset = next;
        }
        let count = records.len() as i64;
        if count != end.entry_count
            && (end.zip64 || ((count & 0xFFFF) != end.entry_count && end.entry_count != 0xFFFF))
        {
            return Err(zip_error(Zip_Error::Invalid_Central_Directory));
        }
        let order = member_ends(&mut records, end, self.base);
        let mut index: Vec<Name_Index> = Vec::with_capacity(records.len());
        let mut position: usize = 0;
        while position < order.len() {
            let rec = &records[order[position]];
            let path_bytes = &names[rec.path..rec.path + rec.path_length];
            let path = String::from_utf8_lossy(path_bytes).into_owned();
            index.push(Name_Index {
                path: clean_member_path(&path),
                position,
            });
            position += 1;
        }
        index.sort_by(cmp_name_index);
        self.records = records;
        self.order = order;
        self.names = names;
        self.index = index;
        return Ok(());
    }

    fn signature_at(&self, offset: i64, signature: u32) -> Result<bool, Error> {
        let mut buf = [0u8; 4];
        match self.store.read(&mut buf, offset) {
            Ok(()) => {}
            Err(_) => return Ok(false),
        }
        return Ok(u32_at(&buf, 0) == signature);
    }

    pub(crate) fn central(
        &self,
        index: usize,
    ) -> Result<(Central_Header, &[u8], &[u8], &[u8]), Error> {
        let rec = &self.records[index];
        let (header, name, extra, comment, _) = match parse_central(&self.directory, rec.central) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        return Ok((header, name, extra, comment));
    }

    pub(crate) fn local(
        &self,
        rec: &Record,
        name: &[u8],
        header: &Central_Header,
    ) -> Result<(Local_Header, Vec<u8>, i64), Error> {
        let mut fixed = [0u8; LOCAL_HEADER_SIZE_FIXED];
        match self.store.read(&mut fixed, rec.local_offset) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let local = match parse_local(&fixed) {
            Some(h) => h,
            None => return Err(zip_error(Zip_Error::Invalid_Local_Header)),
        };
        if local.method != header.method
            || (local.flags.0 & ENCRYPTED_FLAGS.0) != (header.flags.0 & ENCRYPTED_FLAGS.0)
        {
            return Err(zip_error(Zip_Error::Local_Header_Mismatch));
        }
        let masked = header.flags.contains(Flags::Masked_Headers);
        if !masked {
            if local.name_length as usize != name.len() {
                return Err(zip_error(Zip_Error::Local_Header_Mismatch));
            }
            if !local.flags.contains(Flags::Data_Descriptor) {
                if local.crc32 != 0 && local.crc32 != header.crc32 {
                    return Err(zip_error(Zip_Error::Local_Header_Mismatch));
                }
                if !local_size_matches(local.compressed_size, rec.compressed_size)
                    || !local_size_matches(local.uncompressed_size, rec.size)
                {
                    return Err(zip_error(Zip_Error::Local_Header_Mismatch));
                }
            }
        }
        let n = local.name_length as i64;
        let m = local.extra_length as i64;
        let data_offset = rec.local_offset + LOCAL_HEADER_SIZE as i64 + n + m;
        if data_offset > self.store.size || rec.compressed_size > self.store.size - data_offset {
            return Err(zip_error(Zip_Error::Truncated));
        }
        if data_offset > rec.end || rec.compressed_size > rec.end - data_offset {
            return Err(zip_error(Zip_Error::Overlapping_Member));
        }
        if !masked {
            let name_offset = rec.local_offset + LOCAL_HEADER_SIZE as i64;
            let mut stored_name = vec![0u8; name.len()];
            match self.store.read(&mut stored_name, name_offset) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            if stored_name != name {
                return Err(zip_error(Zip_Error::Local_Header_Mismatch));
            }
        }
        let mut local_extra = Vec::new();
        if m > 0 {
            local_extra.resize(m as usize, 0);
            match self.store.read(
                &mut local_extra,
                rec.local_offset + LOCAL_HEADER_SIZE as i64 + n,
            ) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
        }
        return Ok((local, local_extra, data_offset));
    }

    /// Finds a member by path, ignoring a leading `./` or trailing `/`.
    pub fn find(&self, path: &str) -> Result<File_Info, Error> {
        let want = clean_member_path(path);
        let mut lo: usize = 0;
        let mut hi: usize = self.index.len();
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if self.index[mid].path.as_str() < want.as_str() {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        if lo >= self.index.len() || self.index[lo].path != want {
            return Err(general_error(General_Error::Not_Found));
        }
        let index = self.order[self.index[lo].position];
        let mut entry = Entry::default();
        let info = match self.entry_info(index, &mut entry) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        return Ok(info);
    }

    pub(crate) fn entry_info(&self, index: usize, entry: &mut Entry) -> Result<File_Info, Error> {
        let rec = &self.records[index];
        let (central, name, extra, comment) = match self.central(index) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        *entry = Entry::default();
        entry.name = name.to_vec();
        entry.central_extra = extra.to_vec();
        entry.comment = comment.to_vec();
        entry.flags = central.flags;
        entry.method = zip_method_from_u16(central.method);
        entry.host = central.made_by_host;
        entry.header_offset = rec.local_offset;
        entry.data_offset = -1;
        let local_result = self.local(rec, name, &central);
        let mut local_extra = Vec::new();
        match local_result {
            Ok((_local, lextra, data_offset)) => {
                entry.has_local = true;
                local_extra = lextra;
                entry.local_extra = local_extra.clone();
                entry.data_offset = data_offset;
            }
            Err(_) => {}
        }
        let path_bytes = &self.names[rec.path..rec.path + rec.path_length];
        let raw_path = entry.name.clone();
        let path_string = String::from_utf8_lossy(path_bytes).into_owned();
        let comment_bytes = &self.names[rec.comment..rec.comment + rec.comment_length];
        let mut fi = File_Info::default();
        fi.path = clean_member_path(&path_string);
        fi.raw_path = raw_path;
        fi.comment = String::from_utf8_lossy(comment_bytes).into_owned();
        fi.size = rec.size;
        fi.compressed_size = rec.compressed_size;
        let zone = self.zone.as_ref();
        fill_info(&mut fi, &central, name, extra, &local_extra, zone);
        fi.extended_metadata = !extra.is_empty() || !local_extra.is_empty() || !comment.is_empty();
        fi.handle = Handle {
            index: index as i32,
            generation: self.generation,
        };
        return Ok(fi);
    }

    /// Creates an iterator over the archive's members.
    pub fn iterator_create(&self) -> Iterator<'_> {
        return Iterator {
            reader: self,
            position: -1,
            index: -1,
            entry: Entry::default(),
            has_entry: false,
        };
    }

    /// Returns the current member's format details.
    pub fn current_entry<'a>(&self, it: &'a Iterator<'_>) -> Option<&'a Entry> {
        if !it.has_entry {
            return None;
        }
        return Some(&it.entry);
    }

    fn member_payload(
        &self,
        rec: &Record,
        header: &Central_Header,
        extra: &[u8],
        data_offset: i64,
        password: &str,
        cipher: &mut Cipher,
    ) -> Result<(Method, Section, bool), Error> {
        let mut method_number = header.method;
        let mut check_crc = true;
        let mut section = Section {
            offset: data_offset,
            end: data_offset + rec.compressed_size,
        };
        if header
            .flags
            .contains(Flags(Flags::Strong_Encryption.0 | Flags::Masked_Headers.0))
        {
            return Err(general_error(General_Error::Unsupported_Method));
        }
        let mut strength: usize = 0;
        if header.method == 99 {
            let data = match find_extra(extra, Extra_ID::AES) {
                Some(d) if d.len() >= AES_EXTRA_SIZE && d[2] == b'A' && d[3] == b'E' => d,
                _ => return Err(zip_error(Zip_Error::Invalid_Extra_Field)),
            };
            let version = u16_at(data, 0);
            strength = data[4] as usize;
            if version < 1 || version > 2 || strength < 1 || strength > 3 {
                return Err(zip_error(Zip_Error::Invalid_Extra_Field));
            }
            method_number = u16_at(data, 5);
            check_crc = version == 1;
        }
        let method = zip_method_from_u16(method_number);
        if !method_supported(method) {
            return Err(general_error(General_Error::Unsupported_Method));
        }
        if strength == 0 && !header.flags.contains(Flags::Encrypted) {
            return Ok((method, section, check_crc));
        }
        if password.is_empty() {
            return Err(general_error(General_Error::Encrypted));
        }
        if strength > 0 {
            let key_size = 8 + 8 * strength;
            let salt_size = key_size / 2;
            if section.end - section.offset < (salt_size + AES_VERIFIER_SIZE + AES_MAC_SIZE) as i64
            {
                return Err(zip_error(Zip_Error::Truncated));
            }
            let mut head = vec![0u8; salt_size + AES_VERIFIER_SIZE];
            let head_for_store = head.clone();
            match self.store.read(&mut head, section.offset) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            let _ = head_for_store;
            let mut derived = vec![0u8; 2 * key_size + AES_VERIFIER_SIZE];
            cipher::derive_aes_keys(password.as_bytes(), &head[..salt_size], &mut derived);
            if !crypto::compare_constant_time(
                &derived[2 * key_size..2 * key_size + AES_VERIFIER_SIZE],
                &head[salt_size..salt_size + AES_VERIFIER_SIZE],
            ) {
                crypto::zero_bytes(&mut derived);
                return Err(general_error(General_Error::Wrong_Password));
            }
            cipher.init_aes(&derived[..2 * key_size], key_size);
            crypto::zero_bytes(&mut derived);
            section.offset += (salt_size + AES_VERIFIER_SIZE) as i64;
            section.end -= AES_MAC_SIZE as i64;
            cipher.tag = section.end;
            return Ok((method, section, check_crc));
        }
        if section.end - section.offset < ZIPCRYPTO_HEADER_SIZE as i64 {
            return Err(zip_error(Zip_Error::Truncated));
        }
        let mut head = [0u8; ZIPCRYPTO_HEADER_SIZE];
        match self.store.read(&mut head, section.offset) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        match cipher.init_zipcrypto(
            password,
            &mut head,
            header.crc32,
            header.dos_time,
            header.flags,
        ) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        section.offset += ZIPCRYPTO_HEADER_SIZE as i64;
        return Ok((method, section, check_crc));
    }

    pub(crate) fn extract_index_to_dynamic(
        &self,
        index: usize,
        data_offset: i64,
        output: &mut Vec<u8>,
        options: &Read_Options,
    ) -> Result<(), Error> {
        let mut stream = crate::io::Vec_Stream::new();
        let result = self.extract_payload_to_stream(index, data_offset, &mut stream, options);
        match result {
            Ok(()) => {
                *output = stream.data;
                return Ok(());
            }
            Err(err) => {
                output.clear();
                return Err(err);
            }
        }
    }

    fn extract_payload_to_stream(
        &self,
        index: usize,
        data_offset: i64,
        w: &mut dyn Stream,
        options: &Read_Options,
    ) -> Result<(), Error> {
        let rec = &self.records[index];
        let (header, _name, extra, _comment) = match self.central(index) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let mut cipher = Cipher::default();
        let payload = self.member_payload(
            rec,
            &header,
            extra,
            data_offset,
            &options.password,
            &mut cipher,
        );
        let (method, mut section, check_crc) = match payload {
            Ok(v) => v,
            Err(err) => {
                cipher.destroy();
                return Err(err);
            }
        };
        let result = self.extract_section(
            index,
            data_offset,
            method,
            &header,
            rec,
            &mut section,
            check_crc,
            &mut cipher,
            w,
        );
        cipher.destroy();
        return result;
    }

    #[allow(clippy::too_many_arguments)]
    fn extract_section(
        &self,
        index: usize,
        data_offset: i64,
        method: Method,
        header: &Central_Header,
        rec: &Record,
        section: &mut Section,
        check_crc: bool,
        cipher: &mut Cipher,
        w: &mut dyn Stream,
    ) -> Result<(), Error> {
        let member_bytes = &self.names[rec.path..rec.path + rec.path_length];
        let member_name = String::from_utf8_lossy(member_bytes).into_owned();
        let mut cw = Check_Writer::new(
            w,
            rec.size,
            &self.options,
            rec.compressed_size,
            data_offset,
            member_name,
            index as i32,
            self.records.len() as i32,
            self.store.size,
        );
        if method == Method::Store {
            if section.end - section.offset != rec.size {
                return Err(zip_error(Zip_Error::Size_Mismatch));
            }
            if self.options.max_output_size > 0 && rec.size > self.options.max_output_size {
                return Err(compress_error(compress_general(
                    Compress_General_Error::Output_Too_Short,
                )));
            }
            let mut offset = section.offset;
            while offset < section.end {
                let mut n = section.end - offset;
                if n > COPY_CHUNK_SIZE as i64 {
                    n = COPY_CHUNK_SIZE as i64;
                }
                let mut buf = vec![0u8; n as usize];
                match self.store.read(&mut buf, offset) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                offset += n;
                cipher.decrypt(&mut buf);
                match cw.write_decoded(&buf) {
                    Ok(()) => {}
                    Err(err) => {
                        if cw.over {
                            return Err(zip_error(Zip_Error::Size_Mismatch));
                        }
                        return Err(err);
                    }
                }
            }
            section.offset = section.end;
            if let Err(err) = finish_cipher(&self.store, section, cipher) {
                return Err(err);
            }
            if cw.count != rec.size {
                return Err(zip_error(Zip_Error::Size_Mismatch));
            }
            if check_crc {
                if let Some(expected) = Some(header.crc32) {
                    if cw.crc != expected {
                        return Err(zip_error(Zip_Error::CRC_Mismatch));
                    }
                }
            }
            return Ok(());
        }
        let mut compressed = Vec::new();
        let remaining = section.end - section.offset;
        if remaining < 0 {
            return Err(zip_error(Zip_Error::Truncated));
        }
        compressed.resize(remaining as usize, 0);
        match self.store.read(&mut compressed, section.offset) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        section.offset = section.end;
        cipher.decrypt(&mut compressed);
        if let Err(err) = finish_cipher(&self.store, section, cipher) {
            return Err(err);
        }
        let decode_result: Result<usize, Error> = match method {
            Method::Deflate => {
                codec::decompress_deflate(&compressed, false, rec.size, &self.options, &mut cw)
            }
            Method::Deflate64 => {
                codec::decompress_deflate(&compressed, true, rec.size, &self.options, &mut cw)
            }
            Method::BZip2 => codec::decompress_bzip2(&compressed, rec.size, &self.options, &mut cw),
            Method::PPMd_I => {
                if compressed.len() < 2 {
                    Err(zip_error(Zip_Error::Truncated))
                } else {
                    let props_result = crate::ppmd_codec::decode_properties_zip(&compressed[..2]);
                    match props_result {
                        Ok(p) => codec::decompress_ppmd(
                            &compressed[2..],
                            p,
                            rec.size,
                            &self.options,
                            &mut cw,
                        ),
                        Err(err) => Err(error_from_ppmd(err)),
                    }
                }
            }
            Method::LZMA => {
                if compressed.len() < 4 {
                    Err(zip_error(Zip_Error::Truncated))
                } else {
                    let props_size = u16_at(&compressed, 2) as usize;
                    if props_size < 5 || props_size > 64 || 4 + props_size > compressed.len() {
                        Err(zip_error(Zip_Error::Truncated))
                    } else {
                        let props_result =
                            crate::xz_codec::lzma::common::decode_properties(&compressed[4..4 + 5]);
                        match props_result {
                            Ok(p) => codec::decompress_lzma(
                                &compressed[4 + props_size..],
                                p,
                                rec.size,
                                &self.options,
                                &mut cw,
                            ),
                            Err(err) => Err(error_from_lzma(err)),
                        }
                    }
                }
            }
            Method::XZ => codec::decompress_xz(&compressed, rec.size, &self.options, &mut cw),
            Method::Shrink => codec::decompress_legacy(
                &compressed,
                Legacy_Method::Shrink,
                rec.size,
                &self.options,
                &mut cw,
            ),
            Method::Reduce => {
                let actual_factor = header.method.saturating_sub(1) as i32;
                codec::decompress_legacy(
                    &compressed,
                    Legacy_Method::Reduce(actual_factor),
                    rec.size,
                    &self.options,
                    &mut cw,
                )
            }
            Method::Implode => {
                let mut opts = crate::pkzip_legacy_codec::Implode_Options(0);
                if header.flags.contains(Flags::Option_1) {
                    opts = opts.union(crate::pkzip_legacy_codec::Implode_Options::Large_Window);
                }
                if header.flags.contains(Flags::Option_2) {
                    opts = opts.union(crate::pkzip_legacy_codec::Implode_Options::Literal_Tree);
                }
                codec::decompress_legacy(
                    &compressed,
                    Legacy_Method::Implode(opts),
                    rec.size,
                    &self.options,
                    &mut cw,
                )
            }
            _ => Err(general_error(General_Error::Unsupported_Method)),
        };
        let unread = match decode_result {
            Ok(n) => n,
            Err(err) => {
                if cw.over {
                    return Err(zip_error(Zip_Error::Size_Mismatch));
                }
                if err == compress_error(compress_general(Compress_General_Error::Size_Mismatch)) {
                    return Err(zip_error(Zip_Error::Size_Mismatch));
                }
                return Err(match cw.error.take() {
                    Some(e) => e,
                    None => err,
                });
            }
        };
        if unread != 0 {
            return Err(zip_error(Zip_Error::Size_Mismatch));
        }
        if cw.count != rec.size {
            return Err(zip_error(Zip_Error::Size_Mismatch));
        }
        if check_crc {
            if cw.crc != header.crc32 {
                return Err(zip_error(Zip_Error::CRC_Mismatch));
            }
        }
        return Ok(());
    }

    /// Extracts a member by handle to a writer.
    pub fn extract_to_writer(
        &self,
        handle: Handle,
        w: &mut dyn Stream,
        options: &Read_Options,
    ) -> Result<(), Error> {
        let index = match self.handle_index(handle) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let rec = &self.records[index];
        let (header, name, _extra, _comment) = match self.central(index) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let (_, _, data_offset) = match self.local(rec, name, &header) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        return self.extract_payload_to_stream(index, data_offset, w, options);
    }

    /// Extracts a member by handle into a dynamic buffer.
    pub fn extract_to_dynamic(
        &self,
        handle: Handle,
        output: &mut Vec<u8>,
        options: &Read_Options,
    ) -> Result<(), Error> {
        let index = match self.handle_index(handle) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let rec = &self.records[index];
        let (header, name, _extra, _comment) = match self.central(index) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let (_, _, data_offset) = match self.local(rec, name, &header) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        return self.extract_index_to_dynamic(index, data_offset, output, options);
    }

    fn handle_index(&self, handle: Handle) -> Result<usize, Error> {
        if handle.generation != self.generation
            || handle.index < 0
            || handle.index as usize >= self.records.len()
        {
            return Err(general_error(General_Error::Not_Found));
        }
        return Ok(handle.index as usize);
    }

    /// Opens a member by handle as a streaming reader.
    pub fn open_member(&self, handle: Handle, options: &Read_Options) -> Result<Member<'_>, Error> {
        let index = match self.handle_index(handle) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let rec = &self.records[index];
        let (header, name, _extra, _comment) = match self.central(index) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let (_, _, data_offset) = match self.local(rec, name, &header) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        return Ok(Member {
            reader: self,
            index,
            data_offset,
            password: options.password.clone(),
            data: Vec::new(),
            position: 0,
            loaded: false,
            size: rec.size,
            failed: None,
        });
    }

    /// Reads a symlink member's target.
    pub fn read_link(&self, index: usize, password: &str) -> Result<String, Error> {
        let rec = &self.records[index];
        let (header, name, extra, _comment) = match self.central(index) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let mut fi = File_Info::default();
        fill_info(&mut fi, &header, name, extra, &[], self.zone.as_ref());
        if fi.r#type != Entry_Type::Symlink {
            return Ok(String::new());
        }
        if rec.size > LINK_TARGET_MAX as i64 {
            return Err(general_error(General_Error::Limit_Exceeded));
        }
        let (_, _, data_offset) = match self.local(rec, name, &header) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let mut out = Vec::new();
        let mut options = Read_Options::default();
        options.password = password.to_string();
        match self.extract_index_to_dynamic(index, data_offset, &mut out, &options) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        return Ok(String::from_utf8_lossy(&out).into_owned());
    }

    pub(crate) fn ensure_current(&self, it: &Iterator<'_>) -> Result<usize, Error> {
        if !it.has_entry || it.index < 0 || it.index as usize >= self.records.len() {
            return Err(general_error(General_Error::No_Current_Member));
        }
        return Ok(it.index as usize);
    }

    pub(crate) fn current_data_offset(
        &self,
        it: &Iterator<'_>,
        index: usize,
    ) -> Result<i64, Error> {
        if it.entry.has_local {
            return Ok(it.entry.data_offset);
        }
        let rec = &self.records[index];
        let (header, name, _extra, _comment) = match self.central(index) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let (_, _, data_offset) = match self.local(rec, name, &header) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        return Ok(data_offset);
    }
}

fn cmp_name_index(a: &Name_Index, b: &Name_Index) -> std::cmp::Ordering {
    let c = a.path.cmp(&b.path);
    if c != std::cmp::Ordering::Equal {
        return c;
    }
    return a.position.cmp(&b.position);
}

fn cmp_member_span(a: &Member_Span, b: &Member_Span) -> std::cmp::Ordering {
    let c = a.offset.cmp(&b.offset);
    if c != std::cmp::Ordering::Equal {
        return c;
    }
    return a.index.cmp(&b.index);
}

fn member_ends(records: &mut [Record], end: Directory_End, base: i64) -> Vec<usize> {
    let mut spans: Vec<Member_Span> = Vec::with_capacity(records.len());
    let mut i: usize = 0;
    while i < records.len() {
        spans.push(Member_Span {
            offset: records[i].local_offset,
            index: i,
        });
        i += 1;
    }
    spans.sort_by(cmp_member_span);
    let central_start = end.central_offset + base;
    let central_end = central_start + end.central_size;
    let mut k: usize = 0;
    while k < spans.len() {
        let span = &spans[k];
        let mut boundary = end.records_offset;
        if span.offset < central_start {
            if central_start < boundary {
                boundary = central_start;
            }
        } else if span.offset < central_end {
            boundary = span.offset;
        }
        if k + 1 < spans.len() && spans[k + 1].offset < boundary {
            boundary = spans[k + 1].offset;
        }
        if k > 0 && spans[k - 1].offset == span.offset {
            boundary = span.offset;
        }
        records[span.index].end = boundary;
        k += 1;
    }
    let mut order = vec![0usize; spans.len()];
    k = 0;
    while k < spans.len() {
        order[k] = spans[k].index;
        k += 1;
    }
    return order;
}

fn local_size_matches(local: u32, size: i64) -> bool {
    return local == 0 || local == 0xFFFF_FFFF || local as i64 == size;
}

fn finish_cipher(store: &Store, section: &mut Section, cipher: &mut Cipher) -> Result<(), Error> {
    if cipher.kind != Cipher_Kind::AES {
        return Ok(());
    }
    let mut offset = section.offset;
    let mut chunk = [0u8; 4096];
    while offset < section.end {
        let mut n = section.end - offset;
        if n > chunk.len() as i64 {
            n = chunk.len() as i64;
        }
        match store.read(&mut chunk[..n as usize], offset) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        cipher.mac_update(&chunk[..n as usize]);
        offset += n;
    }
    section.offset = section.end;
    let mut tag = [0u8; AES_MAC_SIZE];
    match store.read(&mut tag, cipher.tag) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    return cipher.finish_aes(&tag);
}

fn error_from_ppmd(err: crate::ppmd_codec::Error) -> Error {
    return Error::Compress(crate::error::Compress_Error::Codec);
}

fn error_from_lzma(err: crate::xz_codec::lzma::errors::Error) -> Error {
    return Error::Compress(crate::error::Compress_Error::Codec);
}

/// Output writer that enforces limits, computes CRC-32 and reports progress.
pub(crate) struct Check_Writer<'a> {
    w: &'a mut dyn Stream,
    pub crc: u32,
    pub count: i64,
    limit: i64,
    pub over: bool,
    pub error: Option<Error>,
    progress: Option<Arc<dyn Progress_Handler>>,
    progress_interval: i64,
    next_report: i64,
    total_in: i64,
    total_out: i64,
    data_offset: i64,
    member_index: i32,
    member_count: i32,
    archive_total_in: i64,
    member: String,
}

impl<'a> Check_Writer<'a> {
    #[allow(clippy::too_many_arguments)]
    fn new(
        w: &'a mut dyn Stream,
        limit: i64,
        options: &Compress_Options,
        total_in: i64,
        data_offset: i64,
        member: String,
        member_index: i32,
        member_count: i32,
        archive_total_in: i64,
    ) -> Check_Writer<'a> {
        let interval = options.progress_interval();
        return Check_Writer {
            w,
            crc: 0,
            count: 0,
            limit,
            over: false,
            error: None,
            progress: options.progress.clone(),
            progress_interval: interval,
            next_report: interval,
            total_in,
            total_out: limit,
            data_offset,
            member_index,
            member_count,
            archive_total_in,
            member,
        };
    }
}

impl<'a> Decode_Sink for Check_Writer<'a> {
    fn write_decoded(&mut self, data: &[u8]) -> Result<(), Error> {
        if data.len() as i64 > self.limit - self.count {
            self.over = true;
            return Err(Error::Io(Io_Error::Short_Write));
        }
        let mut done: usize = 0;
        let step = if self.progress.is_some() && self.progress_interval > 0 {
            self.progress_interval as usize
        } else {
            data.len()
        };
        while done < data.len() {
            let mut n = data.len() - done;
            if step > 0 && n > step {
                n = step;
            }
            let slice = &data[done..done + n];
            match write_full(self.w, slice) {
                Ok(()) => {}
                Err(err) => {
                    let wrapped = Error::Io(err);
                    self.error = Some(wrapped);
                    return Err(wrapped);
                }
            }
            self.crc = crypto::crc32(slice, self.crc);
            self.count += n as i64;
            done += n;
            if self.progress.is_some() && self.total_out > 0 {
                if self.count >= self.next_report || self.count == self.total_out {
                    let bytes_in = if self.count >= self.total_out {
                        self.total_in
                    } else {
                        ((self.count as i128 * self.total_in as i128) / self.total_out as i128)
                            as i64
                    };
                    let progress = Progress {
                        bytes_in,
                        bytes_out: self.count,
                        total_in: self.total_in,
                        total_out: self.total_out,
                        member: self.member.clone(),
                        member_index: self.member_index,
                        member_count: self.member_count,
                        archive_in: self.data_offset + bytes_in,
                        archive_total_in: self.archive_total_in,
                    };
                    let cancel = match self.progress.as_ref() {
                        Some(h) => h.progress(&progress),
                        None => false,
                    };
                    if cancel {
                        let wrapped =
                            compress_error(compress_general(Compress_General_Error::Canceled));
                        self.error = Some(wrapped);
                        return Err(wrapped);
                    }
                    if self.count >= self.total_out {
                        self.next_report = i64::MAX;
                    } else {
                        self.next_report = self.count.saturating_add(self.progress_interval);
                    }
                }
            }
        }
        return Ok(());
    }
}

/// Iterates to the next member.
pub fn iterate(it: &mut Iterator<'_>) -> (File_Info, i32, bool) {
    let reader = it.reader;
    if it.position + 1 >= reader.order.len() as isize {
        it.position = reader.order.len() as isize;
        it.index = reader.records.len() as i32;
        it.entry = Entry::default();
        it.has_entry = false;
        return (File_Info::default(), -1, false);
    }
    it.position += 1;
    let index = reader.order[it.position as usize];
    it.index = index as i32;
    let mut entry = Entry::default();
    let info = match reader.entry_info(index, &mut entry) {
        Ok(fi) => fi,
        Err(_) => File_Info::default(),
    };
    it.entry = entry;
    it.has_entry = true;
    return (info, index as i32, true);
}

/// Returns the iteration error (zip always succeeds).
pub fn iterator_error(_it: &Iterator<'_>) -> (String, Error) {
    let _ = 0;
    return (String::new(), Error::Zip(Zip_Error::None));
}

/// Returns the current member's entry details.
pub fn current_entry<'a>(it: &'a Iterator<'_>) -> Option<&'a Entry> {
    if !it.has_entry {
        return None;
    }
    return Some(&it.entry);
}

/// Extracts the iterator's current member to a writer.
pub fn extract_current_to_writer(
    it: &Iterator<'_>,
    w: &mut dyn Stream,
    options: &Read_Options,
) -> Result<(), Error> {
    let reader = it.reader;
    let index = match reader.ensure_current(it) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let data_offset = match reader.current_data_offset(it, index) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    return reader.extract_payload_to_stream(index, data_offset, w, options);
}

/// Extracts the iterator's current member into a dynamic buffer.
pub fn extract_current_to_dynamic(
    it: &Iterator<'_>,
    output: &mut Vec<u8>,
    options: &Read_Options,
) -> Result<(), Error> {
    let reader = it.reader;
    let index = match reader.ensure_current(it) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let data_offset = match reader.current_data_offset(it, index) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    return reader.extract_index_to_dynamic(index, data_offset, output, options);
}

/// Opens the iterator's current member as a reader.
pub fn open_current<'a>(it: &'a Iterator<'_>, options: &Read_Options) -> Result<Member<'a>, Error> {
    let reader = it.reader;
    let index = match reader.ensure_current(it) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let data_offset = match reader.current_data_offset(it, index) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    return Ok(Member {
        reader,
        index,
        data_offset,
        password: options.password.clone(),
        data: Vec::new(),
        position: 0,
        loaded: false,
        size: reader.records[index].size,
        failed: None,
    });
}

/// Reads the current member's link target.
pub fn read_link(it: &Iterator<'_>, options: &Read_Options) -> Result<String, Error> {
    let reader = it.reader;
    let index = match reader.ensure_current(it) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    return reader.read_link(index, &options.password);
}
