//! 7z archive reading, header parsing, member iteration and extraction.

use std::cell::RefCell;
use std::rc::Rc;

use crate::common::{
    Archive_Info, Compress_General_Error, Compress_Options, Entry, Entry_Type, Error, File_Info,
    Filter, Filters, Format, General_Error, Handle, Io_Error, Method, Progress, Read_Options,
    SevenZ_Error, Time, UNIX_EXTENSION,
};
use crate::common::{HEADER_DEPTH_MAX, HEADER_SIZE_MAX, SFX_SEARCH_MAX};
use crate::crypto::{get_u32, get_u64, zero_bytes, Key_Cache};
use crate::deps::hash::crc32;
use crate::deps::lzma::common as lz_common;
use crate::deps::ppmd::common as pp_common;
use crate::folder::{
    bcj2_chunk, decode_folder, folder_memory, memory_limit, store_read, Decode_Result,
};
use crate::format::{
    bit, branch_filter, coder_kind, kind_method, parse_bytes, parse_number, parse_u8,
    skip_property, u32, u64, Bind_Pair, Coder, Coder_Kind, Folder, Name_Index, Parser, Property_ID,
    Store, Streams, CODER_ID_SIZE_MAX, FOLDER_CODERS_MAX, FOLDER_STREAMS_MAX, SIGNATURE,
    SIGNATURE_HEADER_SIZE, VERSION_MAJOR,
};
use crate::io::{write_full, Seek_From, Shared_Stream, Stream};

/// The number of consecutive zero-progress reads tolerated in a filter.
pub const ZERO_READS_MAX: u32 = 100;

fn header_limit(options: &Compress_Options) -> i64 {
    let mem = memory_limit(options) as i64;
    if HEADER_SIZE_MAX < mem {
        return HEADER_SIZE_MAX;
    }
    return mem;
}

fn is_executable(head: &[u8]) -> bool {
    if head.len() < 2 {
        return false;
    }
    if head[0] == b'M' && head[1] == b'Z' {
        return true;
    }
    if head.len() < 4 {
        return false;
    }
    let value = u32(head, 0);
    return value == 0x464C457F
        || value == 0xFEEDFACE
        || value == 0xFEEDFACF
        || value == 0xCEFAEDFE
        || value == 0xCFFAEDFE
        || value == 0xBEBAFECA
        || value == 0xBFBAFECA;
}

/// A 7z archive reader opened with `open_from_path`, `open_from_bytes` or `open_from_stream`.
pub struct Reader {
    /// Decoder options.
    pub options: Compress_Options,
    /// Archive storage, either memory or a seekable stream.
    pub store: RefCell<Store>,
    /// SFX stub offset of the archive.
    pub base: i64,
    /// Journal patches overlaying the archive.
    pub journal: Vec<crate::common::Range>,
    /// Raw or decoded header bytes.
    pub header: Vec<u8>,
    /// Whether the reader owns `header`.
    pub owns_header: bool,
    /// File offset of the next header.
    pub header_start: i64,
    /// Parsed stream tables.
    pub streams: Streams,
    /// Parsed member entries.
    pub items: Vec<Entry>,
    /// Concatenated decoded member names.
    pub names: Vec<u8>,
    /// Sorted path index for lookup.
    pub index: Vec<Name_Index>,
    /// Reader generation used to validate handles.
    pub generation: u32,
    /// Default password supplied at open.
    pub password: String,
    /// AES key derivation cache.
    pub keys: RefCell<Key_Cache>,
    /// Owned data for path opens that read into memory.
    pub owned_data: Vec<u8>,
    /// Optional VFS root state exposed by `reader_to_file`.
    pub vfs: RefCell<Option<Rc<RefCell<crate::vfs::Vfs_State>>>>,
}

impl Default for Reader {
    fn default() -> Self {
        return Reader {
            options: Compress_Options::default(),
            store: RefCell::new(Store::default()),
            base: 0,
            journal: Vec::new(),
            header: Vec::new(),
            owns_header: false,
            header_start: 0,
            streams: Streams::default(),
            items: Vec::new(),
            names: Vec::new(),
            index: Vec::new(),
            generation: 0,
            password: String::new(),
            keys: RefCell::new(Key_Cache::default()),
            owned_data: Vec::new(),
            vfs: RefCell::new(None),
        };
    }
}

/// A cursor walking a reader's members in storage order.
pub struct Iterator<'a> {
    /// The reader being walked.
    pub reader: &'a Reader,
    /// Current member index, -1 before the first member.
    pub index: i64,
    /// Cached decoded folder index.
    pub cache_folder: i64,
    /// Cached decoded folder bytes.
    pub cache_data: Vec<u8>,
    /// Cached decoded folder error.
    pub cache_err: Option<Error>,
    /// Password the cached folder was decoded with.
    pub cache_password: String,
}

/// A streaming view of one member's decoded bytes.
pub struct Member_Stream {
    data: Vec<u8>,
    position: usize,
    size: i64,
    produced: i64,
    crc: u32,
    expected_crc: Option<u32>,
    decode_err: Option<Error>,
    pending_err: Option<Error>,
    finished: bool,
    next_progress: i64,
    progress_interval: i64,
    progress: Option<Rc<RefCell<dyn crate::common::Progress_Sink>>>,
    member_path: String,
    member_index: i64,
    member_count: i64,
    compressed_size: i64,
    archive_total_in: i64,
    folder_end: i64,
}

impl Member_Stream {
    fn read_raw(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
        if self.pending_err.is_some() {
            return Err(self.pending_err.unwrap());
        }
        if self.finished {
            return Err(Error::Io(Io_Error::EOF));
        }
        if self.produced >= self.size {
            if self.decode_err.is_some() {
                let err = self.decode_err.unwrap();
                self.pending_err = Some(err);
                return Err(err);
            }
            if let Some(expected) = self.expected_crc {
                if self.crc != expected {
                    let err = Error::SevenZ(SevenZ_Error::CRC_Mismatch);
                    self.pending_err = Some(err);
                    return Err(err);
                }
            }
            match self.report_progress() {
                Ok(()) => {}
                Err(err) => {
                    self.pending_err = Some(err);
                    return Err(err);
                }
            }
            self.finished = true;
            return Err(Error::Io(Io_Error::EOF));
        }
        if buf.is_empty() {
            return Ok(0);
        }
        let remaining = self.size - self.produced;
        let available = self.data.len() - self.position;
        if available == 0 {
            let err = if self.decode_err.is_some() {
                self.decode_err.unwrap()
            } else {
                Error::SevenZ(SevenZ_Error::Size_Mismatch)
            };
            self.pending_err = Some(err);
            return Err(err);
        }
        let mut want = buf.len() as i64;
        if want > remaining {
            want = remaining;
        }
        if want > available as i64 {
            want = available as i64;
        }
        let n = want as usize;
        let mut i: usize = 0;
        while i < n {
            buf[i] = self.data[self.position + i];
            i += 1;
        }
        self.position += n;
        self.produced += n as i64;
        self.crc = crc32::crc32(&buf[..n], self.crc);
        match self.report_progress() {
            Ok(()) => {}
            Err(err) => {
                self.pending_err = Some(err);
            }
        }
        return Ok(n);
    }

    fn report_progress(&mut self) -> Result<(), Error> {
        let sink_ref = match self.progress.as_ref() {
            Some(value) => value,
            None => return Ok(()),
        };
        let bytes_out = self.produced;
        if bytes_out < self.next_progress
            && (bytes_out != self.size || self.next_progress == i64::MAX)
        {
            return Ok(());
        }
        let interval = self.progress_interval;
        if bytes_out >= self.size {
            self.next_progress = i64::MAX;
        } else if interval < i64::MAX - bytes_out {
            self.next_progress = bytes_out + interval;
        } else {
            self.next_progress = i64::MAX;
        }
        let total_in = self.compressed_size;
        let mut bytes_in: i64 = 0;
        if total_in >= 0 {
            if bytes_out >= self.size {
                bytes_in = total_in;
            } else if self.size > 0 {
                bytes_in = total_in * bytes_out / self.size;
                if bytes_in > total_in {
                    bytes_in = total_in;
                }
            }
        }
        let archive_in = if bytes_out >= self.size {
            self.folder_end
        } else {
            0
        };
        let report = Progress {
            bytes_in,
            bytes_out,
            total_in,
            total_out: self.size,
            member: self.member_path.clone(),
            member_index: self.member_index,
            member_count: self.member_count,
            archive_in,
            archive_total_in: self.archive_total_in,
        };
        let cancelled = {
            let mut sink = sink_ref.borrow_mut();
            sink.progress(&report)
        };
        if cancelled {
            return Err(Error::compress(Compress_General_Error::Canceled));
        }
        return Ok(());
    }
}

impl Stream for Member_Stream {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Io_Error> {
        match self.read_raw(buf) {
            Ok(n) => return Ok(n),
            Err(err) => return Err(map_io_error(&err)),
        }
    }

    fn size(&mut self) -> Result<i64, Io_Error> {
        return Ok(self.size);
    }
}

/// Maps an archive or codec error to the public stream I/O error.
pub fn map_io_error(err: &Error) -> Io_Error {
    match err {
        Error::Io(inner) => return *inner,
        Error::SevenZ(inner) => {
            if *inner == SevenZ_Error::Truncated {
                return Io_Error::Unexpected_EOF;
            }
            return Io_Error::Unknown;
        }
        Error::General(_) => return Io_Error::Unknown,
        Error::Compress(_) => return Io_Error::Unknown,
        Error::Os(_) => return Io_Error::Unknown,
    }
}

fn init_reader(r: &mut Reader, options: Compress_Options) {
    *r = Reader::default();
    r.options = options;
    r.keys = RefCell::new(Key_Cache::new(crate::common::KDF_LIMIT_DEFAULT));
    return;
}

fn read_options_init(r: &mut Reader, read_options: &Read_Options) -> Result<(), Error> {
    if read_options.max_key_derivations < 0 {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    let limit = if read_options.max_key_derivations > 0 {
        read_options.max_key_derivations
    } else {
        crate::common::KDF_LIMIT_DEFAULT
    };
    r.keys = RefCell::new(Key_Cache::new(limit));
    r.password = read_options.password.clone();
    return Ok(());
}

/// Opens a 7z archive from an owned byte buffer.
pub fn open_from_bytes(
    r: &mut Reader,
    data: &[u8],
    options: Compress_Options,
    read_options: Read_Options,
) -> Result<(), Error> {
    init_reader(r, options);
    match read_options_init(r, &read_options) {
        Ok(()) => {}
        Err(err) => {
            close_reader(r);
            return Err(err);
        }
    }
    r.store = RefCell::new(Store {
        data: data.to_vec(),
        stream: None,
        size: data.len() as i64,
        memory: true,
        patches: Vec::new(),
    });
    let result = load(r);
    if result.is_err() {
        close_reader(r);
    }
    return result;
}

/// Opens a 7z archive from a seekable Stream.
pub fn open_from_stream(
    r: &mut Reader,
    stream: Box<dyn Stream>,
    options: Compress_Options,
    read_options: Read_Options,
) -> Result<(), Error> {
    init_reader(r, options);
    match read_options_init(r, &read_options) {
        Ok(()) => {}
        Err(err) => {
            close_reader(r);
            return Err(err);
        }
    }
    let mut shared = Shared_Stream::new(stream);
    let size = match shared.size() {
        Ok(value) => value,
        Err(_) => {
            close_reader(r);
            return Err(Error::General(General_Error::Not_Seekable));
        }
    };
    let _ = &mut shared;
    r.store = RefCell::new(Store {
        data: Vec::new(),
        stream: Some(shared),
        size,
        memory: false,
        patches: Vec::new(),
    });
    let result = load(r);
    if result.is_err() {
        close_reader(r);
    }
    return result;
}

/// Opens a 7z archive from a path, applying any crash journal overlay.
pub fn open_from_path(
    r: &mut Reader,
    path: &str,
    options: Compress_Options,
    read_options: Read_Options,
) -> Result<(), Error> {
    init_reader(r, options);
    match read_options_init(r, &read_options) {
        Ok(()) => {}
        Err(err) => {
            close_reader(r);
            return Err(err);
        }
    }
    let (stream, length, ranges) = match crate::disk::open_view(path) {
        Ok(value) => value,
        Err(err) => {
            close_reader(r);
            return Err(err);
        }
    };
    r.store = RefCell::new(Store {
        data: Vec::new(),
        stream: Some(stream),
        size: length,
        memory: false,
        patches: ranges.clone(),
    });
    r.journal = ranges;
    let result = load(r);
    if result.is_err() {
        close_reader(r);
    }
    return result;
}

/// Closes a reader and clears its state.
pub fn close_reader(r: &mut Reader) {
    crate::vfs::close_reader_vfs(r);
    zero_bytes(&mut r.header);
    zero_bytes(&mut r.password.as_bytes().to_vec());
    r.header.clear();
    r.items.clear();
    r.names.clear();
    r.index.clear();
    r.streams = Streams::default();
    r.store = RefCell::new(Store::default());
    r.keys.borrow_mut().destroy();
    r.password.clear();
    r.journal.clear();
    r.generation = 0;
    return;
}

/// Returns summary information about an open reader.
pub fn info(r: &Reader) -> Archive_Info {
    let mut out = Archive_Info::default();
    out.format = Format::SevenZ;
    out.member_count = r.items.len() as i64;
    out.compression = Method::Unknown;
    let mut i: usize = 0;
    while i < r.streams.folders.len() {
        let method = r.streams.folders[i].method;
        if i == 0 {
            out.compression = method;
        } else if method != out.compression {
            out.compression = Method::Unknown;
            break;
        }
        i += 1;
    }
    return out;
}

/// Creates an iterator over `r`'s members.
pub fn iterator_create<'a>(r: &'a Reader) -> Iterator<'a> {
    return Iterator {
        reader: r,
        index: -1,
        cache_folder: -1,
        cache_data: Vec::new(),
        cache_err: None,
        cache_password: String::new(),
    };
}

/// Destroys an iterator and drops its cached folder.
pub fn iterator_destroy(it: &mut Iterator<'_>) {
    zero_bytes(&mut it.cache_data);
    it.cache_data.clear();
    it.cache_folder = -1;
    it.cache_err = None;
    it.cache_password.clear();
    it.index = -1;
    return;
}

/// Advances to the next member, returning its info and index.
pub fn iterate(it: &mut Iterator<'_>) -> Option<(File_Info, i64)> {
    let r = it.reader;
    if it.index + 1 >= r.items.len() as i64 {
        it.index = r.items.len() as i64;
        return None;
    }
    it.index += 1;
    return Some((member_info(r, it.index as usize), it.index));
}

/// Returns iteration errors (none for a 7z reader, whose header is read at open).
pub fn iterator_error(it: &Iterator<'_>) -> (String, Option<Error>) {
    let _ = it;
    return (String::new(), None);
}

/// Returns the iterator's current raw header entry, if any.
pub fn current_entry<'a>(it: &'a Iterator<'_>) -> Option<&'a Entry> {
    if it.index < 0 {
        return None;
    }
    let r = it.reader;
    if it.index as usize >= r.items.len() {
        return None;
    }
    return Some(&r.items[it.index as usize]);
}

fn has_current(it: &Iterator<'_>) -> bool {
    if it.index < 0 {
        return false;
    }
    return (it.index as usize) < it.reader.items.len();
}

fn password_for(r: &Reader, options: &Read_Options) -> String {
    if !options.password.is_empty() {
        return options.password.clone();
    }
    return r.password.clone();
}

/// Builds the reader for the current member, decoding its folder into cache if necessary.
fn iterator_decode(
    it: &mut Iterator<'_>,
    password: &str,
) -> Result<(Vec<u8>, Option<Error>), Error> {
    let r = it.reader;
    let index = it.index as usize;
    let item = r.items[index].clone();
    if r.options.max_output_size > 0 && item.size > r.options.max_output_size {
        return Err(Error::compress(Compress_General_Error::Output_Too_Short));
    }
    if !item.has_stream {
        return Ok((Vec::new(), None));
    }
    let folder_index = item.folder;
    let folder = r.streams.folders[folder_index as usize].clone();
    if folder.encrypted && password.is_empty() {
        return Err(Error::General(General_Error::Encrypted));
    }
    match validate_folder(&r.streams, folder_index as usize, &r.options, password) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    let rekey = folder.encrypted && it.cache_password != password;
    if it.cache_folder != folder_index || rekey {
        let mut store = r.store.borrow_mut();
        let mut keys = r.keys.borrow_mut();
        let result = decode_folder(
            &mut store,
            &r.streams,
            folder_index as usize,
            &r.options,
            &mut keys,
            password,
        );
        it.cache_folder = folder_index;
        it.cache_data = result.data;
        it.cache_err = result.err;
        it.cache_password = password.to_string();
    }
    let start = item.folder_offset;
    let end = start + item.size;
    let mut member_data = Vec::new();
    if start < it.cache_data.len() as i64 {
        let mut stop = end;
        if stop > it.cache_data.len() as i64 {
            stop = it.cache_data.len() as i64;
        }
        if stop > start {
            member_data.extend_from_slice(&it.cache_data[start as usize..stop as usize]);
        }
    }
    return Ok((member_data, it.cache_err.clone()));
}

fn make_member_stream(
    r: &Reader,
    index: usize,
    data: Vec<u8>,
    decode_err: Option<Error>,
    options: &Compress_Options,
) -> Member_Stream {
    let item = &r.items[index];
    let mut crc = 0u32;
    let mut folder_end: i64 = 0;
    let mut compressed_size: i64 = 0;
    if item.has_stream {
        let folder = &r.streams.folders[item.folder as usize];
        if folder.stream_count == 1 {
            compressed_size = folder.pack_size;
        } else {
            compressed_size = -1;
        }
        let first_pack = folder.first_pack as usize;
        let mut p: usize = 0;
        let mut total: i64 = 0;
        while p < folder.packed_count as usize {
            if first_pack + p < r.streams.pack_sizes.len() {
                total += r.streams.pack_sizes[first_pack + p];
            }
            p += 1;
        }
        let base_offset = if first_pack < r.streams.pack_offsets.len() {
            r.streams.pack_offsets[first_pack]
        } else {
            0
        };
        folder_end = base_offset + total;
    }
    let interval = if options.progress_interval > 0 {
        options.progress_interval
    } else {
        1 << 20
    };
    let _ = &mut crc;
    return Member_Stream {
        data,
        position: 0,
        size: item.size,
        produced: 0,
        crc: 0,
        expected_crc: item.crc,
        decode_err,
        pending_err: None,
        finished: false,
        next_progress: interval,
        progress_interval: interval,
        progress: options.progress.clone(),
        member_path: item.path.clone(),
        member_index: index as i64,
        member_count: r.items.len() as i64,
        compressed_size,
        archive_total_in: r.store.borrow().size,
        folder_end,
    };
}

fn validate_coder(coder: &Coder, index: usize, folder: &Folder) -> Result<(), Error> {
    let _ = index;
    let _ = folder;
    match coder.kind {
        Coder_Kind::Copy
        | Coder_Kind::Deflate
        | Coder_Kind::Deflate64
        | Coder_Kind::BZip2
        | Coder_Kind::Swap2
        | Coder_Kind::Swap4
        | Coder_Kind::BCJ2 => {
            if !coder.properties.is_empty() {
                return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            }
        }
        Coder_Kind::LZMA => {
            if lz_common::decode_properties(&coder.properties).is_err() {
                return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            }
        }
        Coder_Kind::LZMA2 => {
            if coder.properties.len() != 1 {
                return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            }
            if lz_common::lzma2_dict_size(coder.properties[0]).is_err() {
                return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            }
        }
        Coder_Kind::PPMd => {
            if coder.properties.len() != pp_common::PROPERTIES_7Z_SIZE {
                return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            }
            if pp_common::decode_properties_7z(&coder.properties).is_err() {
                return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            }
        }
        Coder_Kind::Branch => {
            let arch = crate::format::branch_arch(coder.id);
            if !coder.properties.is_empty()
                && (coder.properties.len() != 4
                    || (arch != crate::deps::filters::common::Branch_Arch::ARM64
                        && arch != crate::deps::filters::common::Branch_Arch::RISCV))
            {
                return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            }
            if coder.properties.len() == 4 {
                let start = crate::crypto::get_u32(&coder.properties, 0);
                let align = crate::deps::filters::common::BRANCH_ALIGNMENT[arch as usize];
                if start % align != 0 {
                    return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
                }
            }
        }
        Coder_Kind::Delta => {
            if coder.properties.len() != 1 {
                return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            }
        }
        Coder_Kind::AES => {
            let mut power: i32 = 0;
            if !coder.properties.is_empty() {
                let b0 = coder.properties[0];
                power = (b0 & 0x3F) as i32;
                if b0 & 0xC0 == 0 {
                    if coder.properties.len() != 1 {
                        return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
                    }
                } else {
                    if coder.properties.len() < 2 {
                        return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
                    }
                    let b1 = coder.properties[1];
                    let salt_size = ((b0 >> 7) & 1) as usize + (b1 >> 4) as usize;
                    let iv_size = ((b0 >> 6) & 1) as usize + (b1 & 0x0F) as usize;
                    if coder.properties.len() != 2 + salt_size + iv_size {
                        return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
                    }
                }
            }
            if power > crate::common::AES_POWER_MAX && power != crate::crypto::AES_POWER_RAW {
                return Err(Error::General(General_Error::Limit_Exceeded));
            }
        }
        Coder_Kind::Unsupported => {
            return Err(Error::General(General_Error::Unsupported_Method));
        }
    }
    return Ok(());
}

fn validate_node(
    streams: &Streams,
    folder: &Folder,
    coder_index: i64,
    visiting: &mut Vec<bool>,
    built: &mut i64,
) -> Result<(), Error> {
    if coder_index < 0 || coder_index >= folder.coder_count {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
    }
    let ci = coder_index as usize;
    if visiting[ci] {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
    }
    visiting[ci] = true;
    let coder = &streams.coders[folder.first_coder as usize + ci];
    let want = if coder.kind == Coder_Kind::BCJ2 { 4 } else { 1 };
    if coder.in_streams != want {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
    }
    match validate_coder(coder, ci, folder) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    let mut k: i64 = 0;
    while k < coder.in_streams {
        let in_index = coder.first_in + k;
        let mut child: i64 = -1;
        let first_bind = folder.first_bind as usize;
        let mut b: usize = 0;
        while b < folder.bind_count as usize {
            if streams.bind_pairs[first_bind + b].in_index == in_index {
                child = streams.bind_pairs[first_bind + b].out_index;
                break;
            }
            b += 1;
        }
        if child >= 0 {
            match validate_node(streams, folder, child, visiting, built) {
                Ok(_) => {}
                Err(err) => return Err(err),
            };
        } else {
            let mut found = false;
            let first_packed = folder.first_packed as usize;
            let mut p: usize = 0;
            while p < folder.packed_count as usize {
                if streams.packed[first_packed + p] == in_index {
                    found = true;
                    break;
                }
                p += 1;
            }
            if !found {
                return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            }
        }
        k += 1;
    }
    visiting[ci] = false;
    *built += 1;
    return Ok(());
}

/// Validates a folder's graph and properties without reading packed bytes.
fn validate_folder(
    streams: &Streams,
    folder_index: usize,
    options: &Compress_Options,
    password: &str,
) -> Result<(), Error> {
    if folder_index >= streams.folders.len() {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
    }
    let folder = &streams.folders[folder_index];
    if !folder.supported {
        return Err(Error::General(General_Error::Unsupported_Method));
    }
    if folder.encrypted && password.is_empty() {
        return Err(Error::General(General_Error::Encrypted));
    }
    let first = folder.first_coder as usize;
    let mut i: usize = 0;
    while i < folder.coder_count as usize {
        if streams.coders[first + i].unpack_size < 0 {
            return Err(Error::SevenZ(SevenZ_Error::Size_Mismatch));
        }
        i += 1;
    }
    match folder_memory(streams, folder, options) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    let mut visiting = vec![false; folder.coder_count as usize];
    let mut built: i64 = 0;
    match validate_node(
        streams,
        folder,
        folder.unpack_coder,
        &mut visiting,
        &mut built,
    ) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    if built != folder.coder_count {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
    }
    let mut ci: i64 = 0;
    while ci < folder.coder_count {
        let coder = &streams.coders[first + ci as usize];
        if coder.kind == Coder_Kind::AES {
            let in_index = coder.first_in;
            let mut child: i64 = -1;
            let mut b: usize = 0;
            while b < folder.bind_count as usize {
                let bind = &streams.bind_pairs[folder.first_bind as usize + b];
                if bind.in_index == in_index {
                    child = bind.out_index;
                    break;
                }
                b += 1;
            }
            let mut input_size: i64 = 0;
            if child >= 0 {
                input_size = streams.coders[first + child as usize].unpack_size;
            } else {
                let mut p: usize = 0;
                let mut found = false;
                while p < folder.packed_count as usize {
                    if streams.packed[folder.first_packed as usize + p] == in_index {
                        input_size = streams.pack_sizes[folder.first_pack as usize + p];
                        found = true;
                        break;
                    }
                    p += 1;
                }
                if !found {
                    return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
                }
            }
            if input_size % 16 != 0 {
                return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            }
        }
        ci += 1;
    }
    return Ok(());
}

/// Extracts the current member's data into `w`.
pub fn extract_current_to_writer(
    it: &mut Iterator<'_>,
    w: &mut dyn Stream,
    options: Read_Options,
) -> Result<(), Error> {
    if !has_current(it) {
        return Err(Error::General(General_Error::No_Current_Member));
    }
    let r = it.reader;
    let password = password_for(r, &options);
    let (data, decode_err) = match iterator_decode(it, &password) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let index = it.index as usize;
    let mut member = make_member_stream(r, index, data, decode_err, &r.options);
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        match member.read_raw(&mut buf) {
            Ok(n) => {
                if n > 0 {
                    match write_full(w, &buf[..n]) {
                        Ok(_) => {}
                        Err(err) => return Err(Error::Io(err)),
                    }
                }
            }
            Err(err) => {
                if err.is_eof() {
                    return Ok(());
                }
                return Err(err);
            }
        }
    }
}

struct Vec_Sink<'a> {
    output: &'a mut Vec<u8>,
}

impl Stream for Vec_Sink<'_> {
    fn write(&mut self, data: &[u8]) -> Result<usize, Io_Error> {
        self.output.extend_from_slice(data);
        return Ok(data.len());
    }
}

/// Extracts the current member's data into `output`, clearing it on error.
pub fn extract_current_to_dynamic(
    it: &mut Iterator<'_>,
    output: &mut Vec<u8>,
    options: Read_Options,
) -> Result<(), Error> {
    output.clear();
    let mut sink = Vec_Sink { output };
    let result = extract_current_to_writer(it, &mut sink, options);
    if result.is_err() {
        output.clear();
    }
    return result;
}

/// Opens the current member's data as a streaming reader.
pub fn open_current(
    it: &mut Iterator<'_>,
    options: Read_Options,
) -> Result<Box<dyn Stream>, Error> {
    if !has_current(it) {
        return Err(Error::General(General_Error::No_Current_Member));
    }
    let r = it.reader;
    let password = password_for(r, &options);
    let (data, decode_err) = match iterator_decode(it, &password) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let index = it.index as usize;
    let member = make_member_stream(r, index, data, decode_err, &r.options);
    return Ok(Box::new(member));
}

/// Reads the current symlink member's target.
pub fn read_link(it: &mut Iterator<'_>, options: Read_Options) -> Result<String, Error> {
    if !has_current(it) {
        return Err(Error::General(General_Error::No_Current_Member));
    }
    let r = it.reader;
    let index = it.index as usize;
    let fi = member_info(r, index);
    if fi.r#type != Entry_Type::Symlink {
        return Ok(String::new());
    }
    if fi.size > crate::common::LINK_TARGET_MAX as i64 {
        return Err(Error::General(General_Error::Limit_Exceeded));
    }
    let mut data = Vec::new();
    match extract_current_to_dynamic(it, &mut data, options) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    let _ = index;
    return Ok(String::from_utf8_lossy(&data).into_owned());
}

/// Returns the index for a valid handle.
fn handle_index(r: &Reader, handle: Handle) -> Result<usize, Error> {
    if handle.generation != r.generation || handle.index < 0 || handle.index >= r.items.len() as i64
    {
        return Err(Error::General(General_Error::Not_Found));
    }
    return Ok(handle.index as usize);
}

/// Finds a member by path, returning its info and handle.
pub fn find(r: &Reader, path: &str) -> Result<File_Info, Error> {
    return find_bytes(r, path.as_bytes());
}

/// Finds a member by raw path bytes.
pub fn find_bytes(r: &Reader, path: &[u8]) -> Result<File_Info, Error> {
    let want = clean_path_bytes(path);
    let mut lo: usize = 0;
    let mut hi: usize = r.index.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if r.index[mid].path_bytes < want {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    if lo >= r.index.len() || r.index[lo].path_bytes != want {
        return Err(Error::General(General_Error::Not_Found));
    }
    return Ok(member_info(r, r.index[lo].position as usize));
}

/// Extracts a member identified by handle into a writer.
pub fn extract_to_writer(
    r: &Reader,
    handle: Handle,
    w: &mut dyn Stream,
    options: Read_Options,
) -> Result<(), Error> {
    let index = match handle_index(r, handle) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let password = password_for(r, &options);
    let opts = r.options.clone();
    return extract_index_to_writer(r, index, w, &password, &opts);
}

fn extract_index_to_writer(
    r: &Reader,
    index: usize,
    w: &mut dyn Stream,
    password: &str,
    options: &Compress_Options,
) -> Result<(), Error> {
    let item = r.items[index].clone();
    if options.max_output_size > 0 && item.size > options.max_output_size {
        return Err(Error::compress(Compress_General_Error::Output_Too_Short));
    }
    if !item.has_stream {
        if let Some(expected) = item.crc {
            let crc = 0u32;
            if crc != expected {
                return Err(Error::SevenZ(SevenZ_Error::CRC_Mismatch));
            }
        }
        return Ok(());
    }
    let folder_index = item.folder as usize;
    let folder = r.streams.folders[folder_index].clone();
    if folder.encrypted && password.is_empty() {
        return Err(Error::General(General_Error::Encrypted));
    }
    match validate_folder(&r.streams, folder_index, options, password) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    let decoded = {
        let mut store = r.store.borrow_mut();
        let mut keys = r.keys.borrow_mut();
        decode_folder(
            &mut store,
            &r.streams,
            folder_index,
            options,
            &mut keys,
            password,
        )
    };
    let start = item.folder_offset;
    let end = start + item.size;
    let mut member_data = Vec::new();
    if start < decoded.data.len() as i64 {
        let mut stop = end;
        if stop > decoded.data.len() as i64 {
            stop = decoded.data.len() as i64;
        }
        if stop > start {
            member_data.extend_from_slice(&decoded.data[start as usize..stop as usize]);
        }
    }
    let mut member = make_member_stream(r, index, member_data, decoded.err, options);
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        match member.read_raw(&mut buf) {
            Ok(n) => {
                if n > 0 {
                    match write_full(w, &buf[..n]) {
                        Ok(_) => {}
                        Err(err) => return Err(Error::Io(err)),
                    }
                }
            }
            Err(err) => {
                if err.is_eof() {
                    return Ok(());
                }
                return Err(err);
            }
        }
    }
}

/// Extracts a member into a dynamic buffer, clearing it on error.
pub fn extract_to_dynamic(
    r: &Reader,
    handle: Handle,
    output: &mut Vec<u8>,
    options: Read_Options,
) -> Result<(), Error> {
    output.clear();
    let mut sink = Vec_Sink { output };
    let result = extract_to_writer(r, handle, &mut sink, options);
    if result.is_err() {
        output.clear();
    }
    return result;
}

/// Opens a member identified by handle as a reader.
pub fn open_member(
    r: &Reader,
    handle: Handle,
    options: Read_Options,
) -> Result<Box<dyn Stream>, Error> {
    let index = match handle_index(r, handle) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let password = password_for(r, &options);
    let item = r.items[index].clone();
    if r.options.max_output_size > 0 && item.size > r.options.max_output_size {
        return Err(Error::compress(Compress_General_Error::Output_Too_Short));
    }
    if !item.has_stream {
        let member = make_member_stream(r, index, Vec::new(), None, &r.options);
        return Ok(Box::new(member));
    }
    let folder_index = item.folder as usize;
    let folder = r.streams.folders[folder_index].clone();
    if folder.encrypted && password.is_empty() {
        return Err(Error::General(General_Error::Encrypted));
    }
    match validate_folder(&r.streams, folder_index, &r.options, &password) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    let decoded = {
        let mut store = r.store.borrow_mut();
        let mut keys = r.keys.borrow_mut();
        decode_folder(
            &mut store,
            &r.streams,
            folder_index,
            &r.options,
            &mut keys,
            &password,
        )
    };
    let start = item.folder_offset;
    let end = start + item.size;
    let mut member_data = Vec::new();
    if start < decoded.data.len() as i64 {
        let mut stop = end;
        if stop > decoded.data.len() as i64 {
            stop = decoded.data.len() as i64;
        }
        if stop > start {
            member_data.extend_from_slice(&decoded.data[start as usize..stop as usize]);
        }
    }
    let member = make_member_stream(r, index, member_data, decoded.err, &r.options);
    return Ok(Box::new(member));
}

/// Closes a member reader returned by `open_member`.
pub fn close_member(reader: Box<dyn Stream>) {
    drop(reader);
    return;
}

fn load(r: &mut Reader) -> Result<(), Error> {
    let options = r.options.clone();
    if options.progress_interval < 0
        || options.max_memory < 0
        || options.max_output_size < 0
        || options.chunk_size < 0
    {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    let start = match find_start(r) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let next_offset = u64(&start, 12);
    let next_size = u64(&start, 20);
    let next_crc = u32(&start, 28);
    r.generation = 1;
    if next_size == 0 {
        return Ok(());
    }
    if next_size > header_limit(&options) as u64 {
        return Err(Error::SevenZ(SevenZ_Error::Header_Too_Large));
    }
    let offset = r.base + SIGNATURE_HEADER_SIZE + next_offset as i64;
    r.header_start = offset;
    let is_memory = r.store.borrow().memory;
    if is_memory {
        let store = r.store.borrow();
        if offset < 0 || next_size as i64 > store.size - offset {
            return Err(Error::SevenZ(SevenZ_Error::Truncated));
        }
        let start_usize = offset as usize;
        let bytes = store.data[start_usize..start_usize + next_size as usize].to_vec();
        drop(store);
        r.header = bytes;
    } else {
        r.header = vec![0u8; next_size as usize];
        let mut store = r.store.borrow_mut();
        match store_read(&mut store, &mut r.header, offset) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
    }
    r.owns_header = true;
    if crc32::crc32(&r.header, 0) != next_crc {
        return Err(Error::SevenZ(SevenZ_Error::Header_CRC_Mismatch));
    }
    let mut depth: i32 = 0;
    loop {
        let header_copy = r.header.clone();
        let mut p = Parser {
            data: header_copy,
            pos: 0,
        };
        let id = match parse_number(&mut p) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if id == Property_ID::Header as u64 {
            match parse_header(r, &mut p) {
                Ok(_) => {}
                Err(err) => return Err(err),
            };
            if p.pos != p.data.len() {
                return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
            }
            return build_index(r);
        }
        if id != Property_ID::Encoded_Header as u64 {
            return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
        }
        if depth >= crate::common::HEADER_DEPTH_MAX {
            return Err(Error::SevenZ(SevenZ_Error::Header_Too_Deep));
        }
        depth += 1;
        let decoded = match decode_header(r, &mut p) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        zero_bytes(&mut r.header);
        r.header = decoded;
        r.owns_header = true;
    }
}

fn find_start(r: &mut Reader) -> Result<[u8; 32], Error> {
    let mut start = [0u8; 32];
    let store_size = r.store.borrow().size;
    if store_size < SIGNATURE_HEADER_SIZE {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Signature));
    }
    {
        let mut store = r.store.borrow_mut();
        match store_read(&mut store, &mut start, 0) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
    }
    if archive_detect(&start) {
        match check_start(&start, store_size) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
        return Ok(start);
    }
    if !is_executable(&start) {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Signature));
    }
    let mut window =
        vec![0u8; (crate::format::SFX_CHUNK_SIZE + SIGNATURE_HEADER_SIZE - 1) as usize];
    let mut limit = store_size - SIGNATURE_HEADER_SIZE + 1;
    if limit > crate::common::SFX_SEARCH_MAX {
        limit = crate::common::SFX_SEARCH_MAX;
    }
    let mut chunk: i64 = 1;
    while chunk < limit {
        let mut count = crate::format::SFX_CHUNK_SIZE;
        if count > limit - chunk {
            count = limit - chunk;
        }
        let data_len = (count + SIGNATURE_HEADER_SIZE - 1) as usize;
        {
            let mut store = r.store.borrow_mut();
            match store_read(&mut store, &mut window[..data_len], chunk) {
                Ok(_) => {}
                Err(err) => return Err(err),
            };
        }
        let mut i: i64 = 0;
        while i < count {
            let start_idx = i as usize;
            if window[start_idx] == b'7' {
                let mut candidate = [0u8; 32];
                let mut k: usize = 0;
                while k < 32 {
                    candidate[k] = window[start_idx + k];
                    k += 1;
                }
                if archive_detect(&candidate)
                    && check_start(&candidate, store_size - chunk - i).is_ok()
                {
                    r.base = chunk + i;
                    return Ok(candidate);
                }
            }
            i += 1;
        }
        chunk += crate::format::SFX_CHUNK_SIZE;
    }
    return Err(Error::SevenZ(SevenZ_Error::Invalid_Signature));
}

fn archive_detect(head: &[u8]) -> bool {
    if head.len() < SIGNATURE.len() {
        return false;
    }
    let mut i: usize = 0;
    while i < SIGNATURE.len() {
        if head[i] != SIGNATURE[i] {
            return false;
        }
        i += 1;
    }
    return true;
}

fn check_start(start: &[u8], room: i64) -> Result<(), Error> {
    if start[6] != VERSION_MAJOR {
        return Err(Error::SevenZ(SevenZ_Error::Unsupported_Version));
    }
    if crc32::crc32(&start[12..], 0) != u32(start, 8) {
        return Err(Error::SevenZ(SevenZ_Error::Header_CRC_Mismatch));
    }
    let next_offset = u64(start, 12);
    let next_size = u64(start, 20);
    if next_size == 0 {
        if next_offset != 0 || u32(start, 28) != 0 {
            return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
        }
        return Ok(());
    }
    if room < SIGNATURE_HEADER_SIZE {
        return Err(Error::SevenZ(SevenZ_Error::Truncated));
    }
    let available = (room - SIGNATURE_HEADER_SIZE) as u64;
    if next_offset > available || next_size > available - next_offset {
        return Err(Error::SevenZ(SevenZ_Error::Truncated));
    }
    return Ok(());
}

fn decode_header(r: &mut Reader, p: &mut Parser) -> Result<Vec<u8>, Error> {
    let mut streams = Streams::default();
    let store_size = r.store.borrow().size;
    match parse_streams_info(store_size, r.base, r.header_start, p, &mut streams) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    if streams.folders.len() != 1 {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
    }
    let folder = streams.folders[0].clone();
    if folder.unpack_size as u64 > header_limit(&r.options) as u64 {
        return Err(Error::SevenZ(SevenZ_Error::Header_Too_Large));
    }
    if folder.unpack_size == 0 {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
    }
    match validate_folder(&streams, 0, &r.options, &r.password) {
        Ok(()) => {}
        Err(err) => match err {
            Error::General(kind) => {
                if kind == General_Error::Encrypted {
                    return Err(err);
                }
            }
            Error::SevenZ(_) => {}
            Error::Compress(_) => {}
            Error::Io(_) => {}
            Error::Os(_) => {}
        },
    }
    let mut store = r.store.borrow_mut();
    let mut keys = r.keys.borrow_mut();
    let result = decode_folder(&mut store, &streams, 0, &r.options, &mut keys, &r.password);
    if result.err.is_some() {
        return Err(result.err.unwrap());
    }
    return Ok(result.data);
}

fn parse_header(r: &mut Reader, p: &mut Parser) -> Result<(), Error> {
    let mut id = match parse_number(p) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    if id == Property_ID::Archive_Properties as u64 {
        loop {
            let kind = match parse_number(p) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            if kind == 0 {
                break;
            }
            match skip_property(p) {
                Ok(_) => {}
                Err(err) => return Err(err),
            };
        }
        id = match parse_number(p) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
    }
    if id == Property_ID::Additional_Streams as u64 {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
    }
    if id == Property_ID::Main_Streams as u64 {
        let store_size = r.store.borrow().size;
        let base = r.base;
        let header_start = r.header_start;
        let mut streams = std::mem::take(&mut r.streams);
        let result = parse_streams_info(store_size, base, header_start, p, &mut streams);
        r.streams = streams;
        match result {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
        id = match parse_number(p) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
    }
    if id == Property_ID::Files_Info as u64 {
        match parse_files(r, p) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
        loop {
            id = match parse_number(p) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            if id == Property_ID::End as u64 {
                break;
            }
            match skip_property(p) {
                Ok(_) => {}
                Err(err) => return Err(err),
            };
        }
    }
    if id != Property_ID::End as u64 {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
    }
    return assign_streams(r);
}

fn parse_streams_info(
    store_size: i64,
    base: i64,
    header_start: i64,
    p: &mut Parser,
    s: &mut Streams,
) -> Result<(), Error> {
    let mut id = match parse_number(p) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    if id == Property_ID::Pack_Info as u64 {
        match parse_pack_info(store_size, base, header_start, p, s) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
        id = match parse_number(p) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
    }
    if id == Property_ID::Unpack_Info as u64 {
        match parse_unpack_info(p, s) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
        id = match parse_number(p) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
    }
    match assign_packs(s) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    if id == Property_ID::Substreams_Info as u64 {
        match parse_substreams(p, s) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
        id = match parse_number(p) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
    } else {
        let mut i: usize = 0;
        while i < s.folders.len() {
            s.folders[i].stream_count = 1;
            let size = s.folders[i].unpack_size;
            let crc = s.folders[i].crc;
            s.sub_sizes.push(size);
            s.sub_crcs.push(crc);
            i += 1;
        }
    }
    if id != Property_ID::End as u64 {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
    }
    return Ok(());
}

fn parse_count(p: &mut Parser, limit: u64) -> Result<usize, Error> {
    let value = match parse_number(p) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let remaining = (p.data.len() - p.pos) as u64;
    let cap = if limit < remaining { limit } else { remaining };
    if value > cap {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
    }
    return Ok(value as usize);
}

fn parse_index(p: &mut Parser, limit: i64) -> Result<i64, Error> {
    let value = match parse_number(p) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    if value >= limit as u64 {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
    }
    return Ok(value as i64);
}

fn parse_size(p: &mut Parser) -> Result<i64, Error> {
    let value = match parse_number(p) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    if value > i64::MAX as u64 {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
    }
    return Ok(value as i64);
}

fn parse_pack_info(
    store_size: i64,
    base: i64,
    header_start: i64,
    p: &mut Parser,
    s: &mut Streams,
) -> Result<(), Error> {
    let pack_pos = match parse_number(p) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let count = match parse_count(p, u64::MAX) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    match wait_id(p, Property_ID::Size) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    if pack_pos > (store_size - base - SIGNATURE_HEADER_SIZE) as u64 {
        return Err(Error::SevenZ(SevenZ_Error::Truncated));
    }
    let mut position = base + SIGNATURE_HEADER_SIZE + pack_pos as i64;
    let mut i: usize = 0;
    while i < count {
        let size = match parse_size(p) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if size > store_size - position {
            return Err(Error::SevenZ(SevenZ_Error::Truncated));
        }
        s.pack_offsets.push(position);
        s.pack_sizes.push(size);
        position += size;
        i += 1;
    }
    if position > header_start {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
    }
    loop {
        let id = match parse_number(p) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if id == Property_ID::End as u64 {
            return Ok(());
        }
        if id == Property_ID::CRC as u64 {
            match parse_digests(p, count, None) {
                Ok(_) => {}
                Err(err) => return Err(err),
            };
        } else {
            match skip_property(p) {
                Ok(_) => {}
                Err(err) => return Err(err),
            };
        }
    }
}

fn parse_unpack_info(p: &mut Parser, s: &mut Streams) -> Result<(), Error> {
    match wait_id(p, Property_ID::Folder) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    let count = match parse_count(p, u64::MAX) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let external = match parse_u8(p) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    if external != 0 {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
    }
    let mut i: usize = 0;
    while i < count {
        match parse_folder(p, s) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
        i += 1;
    }
    match wait_id(p, Property_ID::Coders_Unpack_Size) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    let mut fi: usize = 0;
    while fi < s.folders.len() {
        let first_coder = s.folders[fi].first_coder as usize;
        let coder_count = s.folders[fi].coder_count as usize;
        let unpack_coder = s.folders[fi].unpack_coder;
        let mut k: usize = 0;
        while k < coder_count {
            let ci = first_coder + k;
            if k as i64 == unpack_coder {
                let value = match parse_size(p) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                s.coders[ci].unpack_size = value;
            } else {
                let value = match parse_number(p) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                if value <= i64::MAX as u64 {
                    s.coders[ci].unpack_size = value as i64;
                } else {
                    s.coders[ci].unpack_size = -1;
                }
            }
            k += 1;
        }
        let unpack_idx = first_coder + unpack_coder as usize;
        s.folders[fi].unpack_size = s.coders[unpack_idx].unpack_size;
        fi += 1;
    }
    let mut has_crcs = false;
    loop {
        let id = match parse_number(p) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if id == Property_ID::End as u64 {
            return Ok(());
        }
        if id == Property_ID::CRC as u64 {
            if has_crcs {
                return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
            }
            has_crcs = true;
            let mut crcs: Vec<Option<u32>> = Vec::new();
            match parse_digests(p, s.folders.len(), Some(&mut crcs)) {
                Ok(_) => {}
                Err(err) => return Err(err),
            };
            let mut i: usize = 0;
            while i < s.folders.len() {
                s.folders[i].crc = crcs[i];
                i += 1;
            }
        } else {
            match skip_property(p) {
                Ok(_) => {}
                Err(err) => return Err(err),
            };
        }
    }
}

fn parse_folder(p: &mut Parser, s: &mut Streams) -> Result<(), Error> {
    let mut f = Folder::default();
    f.first_coder = s.coders.len() as i64;
    f.first_bind = s.bind_pairs.len() as i64;
    f.first_packed = s.packed.len() as i64;
    f.unpack_coder = -1;
    let coder_count = match parse_count(p, FOLDER_CODERS_MAX as u64) {
        Ok(value) => value as i64,
        Err(err) => return Err(err),
    };
    if coder_count == 0 {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
    }
    let mut in_total: i64 = 0;
    let mut ci: i64 = 0;
    while ci < coder_count {
        let main_byte = match parse_u8(p) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if main_byte & 0xC0 != 0 || (main_byte & 0x0F) as i64 > CODER_ID_SIZE_MAX {
            return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
        }
        let mut id: u64 = 0;
        let id_len = (main_byte & 0x0F) as usize;
        let mut k: usize = 0;
        while k < id_len {
            let b = match parse_u8(p) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            id = (id << 8) | b as u64;
            k += 1;
        }
        let mut in_streams: i64 = 1;
        if main_byte & 0x10 != 0 {
            in_streams = match parse_index(p, FOLDER_STREAMS_MAX + 1) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            let out_streams = match parse_number(p) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            if out_streams != 1 {
                return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            }
        }
        let mut properties: Vec<u8> = Vec::new();
        if main_byte & 0x20 != 0 {
            let size = match parse_count(p, u64::MAX) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            properties = match parse_bytes(p, size) {
                Ok(value) => value.to_vec(),
                Err(err) => return Err(err),
            };
        }
        let coder = Coder {
            id,
            kind: coder_kind(id),
            in_streams,
            first_in: in_total,
            properties,
            unpack_size: 0,
        };
        s.coders.push(coder);
        in_total += in_streams;
        if in_total > FOLDER_STREAMS_MAX {
            return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
        }
        ci += 1;
    }
    let bind_count = coder_count - 1;
    if in_total < bind_count {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
    }
    let mut used_in = [false; FOLDER_STREAMS_MAX as usize];
    let mut used_out = [false; FOLDER_CODERS_MAX as usize];
    let mut b: i64 = 0;
    while b < bind_count {
        let in_index = match parse_index(p, in_total) {
            Ok(value) => value as usize,
            Err(err) => return Err(err),
        };
        let out_index = match parse_index(p, coder_count) {
            Ok(value) => value as usize,
            Err(err) => return Err(err),
        };
        if used_in[in_index] || used_out[out_index] {
            return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
        }
        used_in[in_index] = true;
        used_out[out_index] = true;
        s.bind_pairs.push(Bind_Pair {
            in_index: in_index as i64,
            out_index: out_index as i64,
        });
        b += 1;
    }
    let packed_count = in_total - bind_count;
    if packed_count == 1 {
        let mut i: i64 = 0;
        while i < in_total {
            if !used_in[i as usize] {
                s.packed.push(i);
                break;
            }
            i += 1;
        }
    } else {
        let mut i: i64 = 0;
        while i < packed_count {
            let index = match parse_index(p, in_total) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            if used_in[index as usize] {
                return Err(Error::SevenZ(SevenZ_Error::Invalid_Folder));
            }
            used_in[index as usize] = true;
            s.packed.push(index);
            i += 1;
        }
    }
    f.coder_count = coder_count;
    f.bind_count = bind_count;
    f.packed_count = packed_count;
    f.unpack_coder = -1;
    let mut i: i64 = 0;
    while i < coder_count {
        if !used_out[i as usize] {
            f.unpack_coder = i;
            break;
        }
        i += 1;
    }
    classify_folder(s, &mut f);
    if packed_count == 0 {
        f.supported = false;
    }
    s.folders.push(f);
    return Ok(());
}

fn classify_folder(s: &Streams, f: &mut Folder) {
    let first = f.first_coder as usize;
    let count = f.coder_count as usize;
    f.supported = true;
    let mut i: usize = 0;
    while i < count {
        let c = &s.coders[first + i];
        match c.kind {
            Coder_Kind::Unsupported => {
                f.supported = false;
            }
            Coder_Kind::AES => {
                f.encrypted = true;
            }
            Coder_Kind::Delta => {
                f.filters.insert(Filter::Delta);
            }
            Coder_Kind::Branch => {
                let filter = branch_filter(c.id);
                f.filters.insert(filter);
            }
            Coder_Kind::BCJ2 => {
                f.filters.insert(Filter::BCJ2);
            }
            Coder_Kind::Swap2 => {
                f.filters.insert(Filter::Swap2);
            }
            Coder_Kind::Swap4 => {
                f.filters.insert(Filter::Swap4);
            }
            Coder_Kind::Copy
            | Coder_Kind::LZMA
            | Coder_Kind::LZMA2
            | Coder_Kind::PPMd
            | Coder_Kind::Deflate
            | Coder_Kind::Deflate64
            | Coder_Kind::BZip2 => {}
        }
        i += 1;
    }
    f.method = Method::Store;
    let binds_first = f.first_bind as usize;
    let mut index = f.unpack_coder;
    let mut steps: usize = 0;
    while steps < count {
        let c = &s.coders[first + index as usize];
        match c.kind {
            Coder_Kind::Copy
            | Coder_Kind::LZMA
            | Coder_Kind::LZMA2
            | Coder_Kind::PPMd
            | Coder_Kind::Deflate
            | Coder_Kind::Deflate64
            | Coder_Kind::BZip2
            | Coder_Kind::Unsupported => {
                f.method = kind_method(c.kind);
                f.method_id = c.id;
                return;
            }
            Coder_Kind::Branch
            | Coder_Kind::Delta
            | Coder_Kind::Swap2
            | Coder_Kind::Swap4
            | Coder_Kind::BCJ2
            | Coder_Kind::AES => {}
        }
        let mut next: i64 = -1;
        let mut b: usize = 0;
        while b < f.bind_count as usize {
            if s.bind_pairs[binds_first + b].in_index == c.first_in {
                next = s.bind_pairs[binds_first + b].out_index;
                break;
            }
            b += 1;
        }
        if next < 0 {
            return;
        }
        index = next;
        steps += 1;
    }
    return;
}

fn assign_packs(s: &mut Streams) -> Result<(), Error> {
    let mut next: usize = 0;
    let mut fi: usize = 0;
    while fi < s.folders.len() {
        let packed_count = s.folders[fi].packed_count as usize;
        if packed_count > s.pack_sizes.len() - next {
            return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
        }
        s.folders[fi].first_pack = next as i64;
        let mut pack_size: i64 = 0;
        let mut k: usize = 0;
        while k < packed_count {
            pack_size += s.pack_sizes[next + k];
            k += 1;
        }
        s.folders[fi].pack_size = pack_size;
        next += packed_count;
        fi += 1;
    }
    return Ok(());
}

fn parse_substreams(p: &mut Parser, s: &mut Streams) -> Result<(), Error> {
    let mut fi: usize = 0;
    while fi < s.folders.len() {
        s.folders[fi].stream_count = 1;
        fi += 1;
    }
    let mut id = match parse_number(p) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    if id == Property_ID::Num_Unpack_Stream as u64 {
        let mut total: i64 = 0;
        let mut i: usize = 0;
        while i < s.folders.len() {
            let count = match parse_count(p, u64::MAX) {
                Ok(value) => value as i64,
                Err(err) => return Err(err),
            };
            s.folders[i].stream_count = count;
            total += count;
            if total > p.data.len() as i64 {
                return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
            }
            i += 1;
        }
        id = match parse_number(p) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
    }
    while id != Property_ID::Size as u64
        && id != Property_ID::CRC as u64
        && id != Property_ID::End as u64
    {
        match skip_property(p) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
        id = match parse_number(p) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
    }
    if id == Property_ID::Size as u64 {
        let mut i: usize = 0;
        while i < s.folders.len() {
            let stream_count = s.folders[i].stream_count;
            if stream_count == 0 {
                i += 1;
                continue;
            }
            let mut sum: i64 = 0;
            let mut k: i64 = 1;
            while k < stream_count {
                let size = match parse_size(p) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                if size > s.folders[i].unpack_size - sum {
                    return Err(Error::SevenZ(SevenZ_Error::Size_Mismatch));
                }
                sum += size;
                s.sub_sizes.push(size);
                k += 1;
            }
            s.sub_sizes.push(s.folders[i].unpack_size - sum);
            i += 1;
        }
        id = match parse_number(p) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
    } else {
        let mut i: usize = 0;
        while i < s.folders.len() {
            let stream_count = s.folders[i].stream_count;
            if stream_count > 1 {
                return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
            }
            if stream_count == 1 {
                s.sub_sizes.push(s.folders[i].unpack_size);
            }
            i += 1;
        }
    }
    let mut digest_count: usize = 0;
    let mut i: usize = 0;
    while i < s.folders.len() {
        if s.folders[i].stream_count != 1 || s.folders[i].crc.is_none() {
            digest_count += s.folders[i].stream_count as usize;
        }
        i += 1;
    }
    let mut crcs: Vec<Option<u32>> = Vec::new();
    while id != Property_ID::End as u64 {
        if id == Property_ID::CRC as u64 {
            crcs.clear();
            match parse_digests(p, digest_count, Some(&mut crcs)) {
                Ok(_) => {}
                Err(err) => return Err(err),
            };
        } else {
            match skip_property(p) {
                Ok(_) => {}
                Err(err) => return Err(err),
            };
        }
        id = match parse_number(p) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
    }
    let mut k: usize = 0;
    i = 0;
    while i < s.folders.len() {
        let f = &s.folders[i];
        if f.stream_count == 1 && f.crc.is_some() {
            s.sub_crcs.push(f.crc);
            i += 1;
            continue;
        }
        let mut j: i64 = 0;
        while j < f.stream_count {
            let crc = if k < crcs.len() { crcs[k] } else { None };
            k += 1;
            s.sub_crcs.push(crc);
            j += 1;
        }
        i += 1;
    }
    return Ok(());
}

fn parse_files(r: &mut Reader, p: &mut Parser) -> Result<(), Error> {
    let count = match parse_count(p, u64::MAX) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    r.items = vec![Entry::default(); count];
    let mut empty_stream: Option<Vec<u8>> = None;
    let mut empty_file: Option<Vec<u8>> = None;
    let mut anti: Option<Vec<u8>> = None;
    let mut names: Option<Vec<u8>> = None;
    let mut empty_count: i64 = 0;
    let mut seen_name = false;
    let mut seen_empty_stream = false;
    let mut seen_empty_file = false;
    let mut seen_creation = false;
    let mut seen_modification = false;
    let mut seen_attributes = false;
    loop {
        let kind = match parse_number(p) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if kind == 0 {
            break;
        }
        let size = match parse_count(p, u64::MAX) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let data = match parse_bytes(p, size) {
            Ok(value) => value.to_vec(),
            Err(err) => return Err(err),
        };
        if kind > Property_ID::Dummy as u64 {
            continue;
        }
        let id = property_from_u64(kind);
        let mut duplicate = false;
        match id {
            Property_ID::Empty_Stream => {
                duplicate = seen_empty_stream || seen_empty_file;
                seen_empty_stream = true;
            }
            Property_ID::Empty_File => {
                duplicate = seen_empty_file;
                seen_empty_file = true;
            }
            Property_ID::Name => {
                duplicate = seen_name;
                seen_name = true;
            }
            Property_ID::Creation_Time => {
                duplicate = seen_creation;
                seen_creation = true;
            }
            Property_ID::Modification_Time => {
                duplicate = seen_modification;
                seen_modification = true;
            }
            Property_ID::Attributes => {
                duplicate = seen_attributes;
                seen_attributes = true;
            }
            Property_ID::End
            | Property_ID::Header
            | Property_ID::Archive_Properties
            | Property_ID::Additional_Streams
            | Property_ID::Main_Streams
            | Property_ID::Files_Info
            | Property_ID::Pack_Info
            | Property_ID::Unpack_Info
            | Property_ID::Substreams_Info
            | Property_ID::Size
            | Property_ID::CRC
            | Property_ID::Folder
            | Property_ID::Coders_Unpack_Size
            | Property_ID::Num_Unpack_Stream
            | Property_ID::Access_Time
            | Property_ID::Start_Position
            | Property_ID::Anti
            | Property_ID::Comment
            | Property_ID::Encoded_Header
            | Property_ID::Dummy => {}
        }
        if duplicate {
            return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
        }
        match id {
            Property_ID::Empty_Stream => {
                let mut q = Parser { data, pos: 0 };
                let bits = match parse_bits_parser(&mut q, count) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                if q.pos != q.data.len() {
                    return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
                }
                let mut ec: i64 = 0;
                let mut i: usize = 0;
                while i < count {
                    if bit(&bits, i) {
                        ec += 1;
                    }
                    i += 1;
                }
                empty_count = ec;
                empty_stream = Some(bits);
                empty_file = None;
                anti = None;
            }
            Property_ID::Empty_File => {
                let mut q = Parser { data, pos: 0 };
                let bits = match parse_bits_parser(&mut q, empty_count as usize) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                if q.pos != q.data.len() {
                    return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
                }
                empty_file = Some(bits);
            }
            Property_ID::Anti => {
                let mut q = Parser { data, pos: 0 };
                let bits = match parse_bits_parser(&mut q, empty_count as usize) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                if q.pos != q.data.len() {
                    return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
                }
                anti = Some(bits);
            }
            Property_ID::Name => {
                let mut q = Parser { data, pos: 0 };
                let external = match parse_u8(&mut q) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                if external != 0 {
                    return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
                }
                names = Some(q.data[q.pos..].to_vec());
                q.pos = q.data.len();
            }
            Property_ID::Creation_Time
            | Property_ID::Modification_Time
            | Property_ID::Access_Time
            | Property_ID::Start_Position
            | Property_ID::Attributes => {
                let mut q = Parser { data, pos: 0 };
                match parse_item_values(&mut q, &mut r.items, id) {
                    Ok(_) => {}
                    Err(err) => return Err(err),
                };
                if q.pos != q.data.len() {
                    return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
                }
            }
            Property_ID::End
            | Property_ID::Header
            | Property_ID::Archive_Properties
            | Property_ID::Additional_Streams
            | Property_ID::Main_Streams
            | Property_ID::Files_Info
            | Property_ID::Pack_Info
            | Property_ID::Unpack_Info
            | Property_ID::Substreams_Info
            | Property_ID::Size
            | Property_ID::CRC
            | Property_ID::Folder
            | Property_ID::Coders_Unpack_Size
            | Property_ID::Num_Unpack_Stream
            | Property_ID::Comment
            | Property_ID::Encoded_Header
            | Property_ID::Dummy => {
                if !data.is_empty() {
                    return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
                }
            }
        }
    }
    let mut empty: usize = 0;
    let mut i: usize = 0;
    while i < r.items.len() {
        let item = &mut r.items[i];
        item.folder = -1;
        let is_empty = match &empty_stream {
            Some(bits) => bit(bits, i),
            None => false,
        };
        item.has_stream = !is_empty;
        if !item.has_stream {
            let is_dir = match &empty_file {
                Some(bits) => !bit(bits, empty),
                None => true,
            };
            item.is_directory = is_dir;
            let is_anti = match &anti {
                Some(bits) => bit(bits, empty),
                None => false,
            };
            item.is_anti = is_anti;
            empty += 1;
        }
        i += 1;
    }
    let raw_names = match names {
        Some(value) => value,
        None => Vec::new(),
    };
    return parse_names(r, &raw_names, seen_name);
}

fn property_from_u64(value: u64) -> Property_ID {
    if value == Property_ID::End as u64 {
        return Property_ID::End;
    }
    if value == Property_ID::Header as u64 {
        return Property_ID::Header;
    }
    if value == Property_ID::Archive_Properties as u64 {
        return Property_ID::Archive_Properties;
    }
    if value == Property_ID::Additional_Streams as u64 {
        return Property_ID::Additional_Streams;
    }
    if value == Property_ID::Main_Streams as u64 {
        return Property_ID::Main_Streams;
    }
    if value == Property_ID::Files_Info as u64 {
        return Property_ID::Files_Info;
    }
    if value == Property_ID::Pack_Info as u64 {
        return Property_ID::Pack_Info;
    }
    if value == Property_ID::Unpack_Info as u64 {
        return Property_ID::Unpack_Info;
    }
    if value == Property_ID::Substreams_Info as u64 {
        return Property_ID::Substreams_Info;
    }
    if value == Property_ID::Size as u64 {
        return Property_ID::Size;
    }
    if value == Property_ID::CRC as u64 {
        return Property_ID::CRC;
    }
    if value == Property_ID::Folder as u64 {
        return Property_ID::Folder;
    }
    if value == Property_ID::Coders_Unpack_Size as u64 {
        return Property_ID::Coders_Unpack_Size;
    }
    if value == Property_ID::Num_Unpack_Stream as u64 {
        return Property_ID::Num_Unpack_Stream;
    }
    if value == Property_ID::Empty_Stream as u64 {
        return Property_ID::Empty_Stream;
    }
    if value == Property_ID::Empty_File as u64 {
        return Property_ID::Empty_File;
    }
    if value == Property_ID::Anti as u64 {
        return Property_ID::Anti;
    }
    if value == Property_ID::Name as u64 {
        return Property_ID::Name;
    }
    if value == Property_ID::Creation_Time as u64 {
        return Property_ID::Creation_Time;
    }
    if value == Property_ID::Access_Time as u64 {
        return Property_ID::Access_Time;
    }
    if value == Property_ID::Modification_Time as u64 {
        return Property_ID::Modification_Time;
    }
    if value == Property_ID::Attributes as u64 {
        return Property_ID::Attributes;
    }
    if value == Property_ID::Comment as u64 {
        return Property_ID::Comment;
    }
    if value == Property_ID::Encoded_Header as u64 {
        return Property_ID::Encoded_Header;
    }
    if value == Property_ID::Start_Position as u64 {
        return Property_ID::Start_Position;
    }
    if value == Property_ID::Dummy as u64 {
        return Property_ID::Dummy;
    }
    return Property_ID::End;
}

fn parse_bits_parser(q: &mut Parser, count: usize) -> Result<Vec<u8>, Error> {
    let needed = (count + 7) / 8;
    let bytes = match parse_bytes(q, needed) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    return Ok(bytes.to_vec());
}

fn parse_item_values(q: &mut Parser, items: &mut [Entry], kind: Property_ID) -> Result<(), Error> {
    let all = match parse_u8(q) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let mut defined: Vec<u8> = Vec::new();
    if all == 0 {
        let n = (items.len() + 7) / 8;
        defined = match parse_bytes(q, n) {
            Ok(value) => value.to_vec(),
            Err(err) => return Err(err),
        };
    }
    let external = match parse_u8(q) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    if external != 0 {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
    }
    let mut i: usize = 0;
    while i < items.len() {
        if all == 0 && !bit(&defined, i) {
            match kind {
                Property_ID::Access_Time => items[i].access_time = None,
                Property_ID::Start_Position => items[i].start_position = None,
                Property_ID::End
                | Property_ID::Header
                | Property_ID::Archive_Properties
                | Property_ID::Additional_Streams
                | Property_ID::Main_Streams
                | Property_ID::Files_Info
                | Property_ID::Pack_Info
                | Property_ID::Unpack_Info
                | Property_ID::Substreams_Info
                | Property_ID::Size
                | Property_ID::CRC
                | Property_ID::Folder
                | Property_ID::Coders_Unpack_Size
                | Property_ID::Num_Unpack_Stream
                | Property_ID::Empty_Stream
                | Property_ID::Empty_File
                | Property_ID::Anti
                | Property_ID::Name
                | Property_ID::Creation_Time
                | Property_ID::Modification_Time
                | Property_ID::Attributes
                | Property_ID::Comment
                | Property_ID::Encoded_Header
                | Property_ID::Dummy => {}
            }
            i += 1;
            continue;
        }
        if kind == Property_ID::Attributes {
            let value = match parse_u32(q) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            items[i].attributes = Some(value);
            i += 1;
            continue;
        }
        let value = match parse_u64(q) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        match kind {
            Property_ID::Creation_Time => items[i].creation_time = Some(value),
            Property_ID::Access_Time => items[i].access_time = Some(value),
            Property_ID::Modification_Time => items[i].modification_time = Some(value),
            Property_ID::Start_Position => items[i].start_position = Some(value),
            Property_ID::End
            | Property_ID::Header
            | Property_ID::Archive_Properties
            | Property_ID::Additional_Streams
            | Property_ID::Main_Streams
            | Property_ID::Files_Info
            | Property_ID::Pack_Info
            | Property_ID::Unpack_Info
            | Property_ID::Substreams_Info
            | Property_ID::Size
            | Property_ID::CRC
            | Property_ID::Folder
            | Property_ID::Coders_Unpack_Size
            | Property_ID::Num_Unpack_Stream
            | Property_ID::Empty_Stream
            | Property_ID::Empty_File
            | Property_ID::Anti
            | Property_ID::Name
            | Property_ID::Attributes
            | Property_ID::Comment
            | Property_ID::Encoded_Header
            | Property_ID::Dummy => {}
        }
        i += 1;
    }
    return Ok(());
}

fn parse_u32(q: &mut Parser) -> Result<u32, Error> {
    let data = match parse_bytes(q, 4) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    return Ok(u32(data, 0));
}

fn parse_u64(q: &mut Parser) -> Result<u64, Error> {
    let data = match parse_bytes(q, 8) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    return Ok(u64(data, 0));
}

fn parse_digests(
    p: &mut Parser,
    count: usize,
    out: Option<&mut Vec<Option<u32>>>,
) -> Result<(), Error> {
    let all = match parse_u8(p) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let mut defined: Vec<u8> = Vec::new();
    if all == 0 {
        defined = match parse_bytes(p, (count + 7) / 8) {
            Ok(value) => value.to_vec(),
            Err(err) => return Err(err),
        };
    }
    let mut values: Vec<Option<u32>> = Vec::new();
    let mut i: usize = 0;
    while i < count {
        let mut crc: Option<u32> = None;
        if all != 0 || bit(&defined, i) {
            crc = match parse_u32(p) {
                Ok(value) => Some(value),
                Err(err) => return Err(err),
            };
        }
        if out.is_some() {
            values.push(crc);
        }
        i += 1;
    }
    if out.is_some() {
        let target = out.unwrap();
        let mut k: usize = 0;
        while k < values.len() {
            target.push(values[k]);
            k += 1;
        }
    }
    return Ok(());
}

fn parse_names(r: &mut Reader, raw: &[u8], present: bool) -> Result<(), Error> {
    if present && (raw.len() % 2 != 0 || (r.items.is_empty() && !raw.is_empty())) {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
    }
    let mut starts = vec![0usize; r.items.len() + 1];
    let mut names: Vec<u8> = Vec::new();
    let mut pos: usize = 0;
    let mut i: usize = 0;
    while i < r.items.len() {
        starts[i] = names.len();
        if present {
            let mut end = pos;
            while end + 1 < raw.len() && (raw[end] != 0 || raw[end + 1] != 0) {
                end += 2;
            }
            if end + 1 >= raw.len() {
                return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
            }
            r.items[i].raw_path = raw[pos..end].to_vec();
            append_utf16(&mut names, &raw[pos..end]);
            pos = end + 2;
        }
        i += 1;
    }
    if present && pos != raw.len() {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
    }
    starts[r.items.len()] = names.len();
    i = 0;
    while i < r.items.len() {
        let path_bytes = names[starts[i]..starts[i + 1]].to_vec();
        let path = String::from_utf8_lossy(&path_bytes).into_owned();
        r.items[i].path = path;
        r.items[i].path_bytes = path_bytes;
        i += 1;
    }
    r.names = names;
    return Ok(());
}

fn append_utf16(out: &mut Vec<u8>, raw: &[u8]) {
    let mut i: usize = 0;
    while i + 1 < raw.len() {
        let mut c = (raw[i] as u32) | ((raw[i + 1] as u32) << 8);
        i += 2;
        if c >= 0xD800 && c < 0xDC00 {
            let mut low: i64 = -1;
            if i + 1 < raw.len() {
                low = ((raw[i] as u32) | ((raw[i + 1] as u32) << 8)) as i64;
            }
            if low >= 0xDC00 && low < 0xE000 {
                c = 0x10000 + ((c - 0xD800) << 10) + (low as u32 - 0xDC00);
                i += 2;
            } else {
                c = 0xFFFD;
            }
        } else if c >= 0xDC00 && c < 0xE000 {
            c = 0xFFFD;
        } else if c >= crate::crypto::ESCAPE_FIRST && c <= crate::crypto::ESCAPE_LAST {
            out.push((c - crate::crypto::ESCAPE_BASE) as u8);
            continue;
        }
        encode_utf8(out, c);
    }
    return;
}

fn encode_utf8(out: &mut Vec<u8>, c: u32) {
    if c < 0x80 {
        out.push(c as u8);
    } else if c < 0x800 {
        out.push((0xC0 | (c >> 6)) as u8);
        out.push((0x80 | (c & 0x3F)) as u8);
    } else if c < 0x10000 {
        out.push((0xE0 | (c >> 12)) as u8);
        out.push((0x80 | ((c >> 6) & 0x3F)) as u8);
        out.push((0x80 | (c & 0x3F)) as u8);
    } else {
        out.push((0xF0 | (c >> 18)) as u8);
        out.push((0x80 | ((c >> 12) & 0x3F)) as u8);
        out.push((0x80 | ((c >> 6) & 0x3F)) as u8);
        out.push((0x80 | (c & 0x3F)) as u8);
    }
    return;
}

fn assign_streams(r: &mut Reader) -> Result<(), Error> {
    let mut next_folder: usize = 0;
    let mut current: i64 = -1;
    let mut left: i64 = 0;
    let mut stream: usize = 0;
    let mut offset: i64 = 0;
    let mut i: usize = 0;
    while i < r.items.len() {
        if !r.items[i].has_stream {
            i += 1;
            continue;
        }
        while left == 0 {
            if next_folder >= r.streams.folders.len() {
                return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
            }
            current = next_folder as i64;
            left = r.streams.folders[next_folder].stream_count;
            next_folder += 1;
            offset = 0;
        }
        if stream >= r.streams.sub_sizes.len() {
            return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
        }
        r.items[i].folder = current;
        r.items[i].folder_offset = offset;
        r.items[i].size = r.streams.sub_sizes[stream];
        if stream < r.streams.sub_crcs.len() {
            r.items[i].crc = r.streams.sub_crcs[stream];
        } else {
            r.items[i].crc = None;
        }
        offset += r.items[i].size;
        stream += 1;
        left -= 1;
        i += 1;
    }
    if stream != r.streams.sub_sizes.len() {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
    }
    return Ok(());
}

fn build_index(r: &mut Reader) -> Result<(), Error> {
    r.index = Vec::with_capacity(r.items.len());
    let mut i: usize = 0;
    while i < r.items.len() {
        let cleaned = clean_path_bytes(&r.items[i].path_bytes);
        let path = String::from_utf8_lossy(&cleaned).into_owned();
        let item = Name_Index {
            path,
            path_bytes: cleaned,
            position: i as i64,
        };
        r.index.push(item);
        i += 1;
    }
    // Insertion sort keeps equal paths in storage order.
    i = 1;
    while i < r.index.len() {
        let mut j = i;
        while j > 0 {
            let mut swap = false;
            if r.index[j - 1].path_bytes > r.index[j].path_bytes {
                swap = true;
            } else if r.index[j - 1].path_bytes == r.index[j].path_bytes
                && r.index[j - 1].position > r.index[j].position
            {
                swap = true;
            }
            if !swap {
                break;
            }
            r.index.swap(j - 1, j);
            j -= 1;
        }
        i += 1;
    }
    return Ok(());
}

fn wait_id(p: &mut Parser, id: Property_ID) -> Result<(), Error> {
    loop {
        let got = match parse_number(p) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if got == id as u64 {
            return Ok(());
        }
        if got == Property_ID::End as u64 {
            return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
        }
        match skip_property(p) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
    }
}

fn clean_path_bytes(path: &[u8]) -> Vec<u8> {
    let mut start: usize = 0;
    while start + 1 < path.len() && path[start] == b'.' && path[start + 1] == b'/' {
        start += 2;
        while start < path.len() && path[start] == b'/' {
            start += 1;
        }
    }
    let mut end = path.len();
    while end > start + 1 && path[end - 1] == b'/' {
        end -= 1;
    }
    return path[start..end].to_vec();
}

/// Strips a leading `./` and trailing `/` from a UTF-8 path.
pub fn clean_path(path: &str) -> String {
    let bytes = clean_path_bytes(path.as_bytes());
    return String::from_utf8_lossy(&bytes).into_owned();
}

fn unix_type_bits(kind: Entry_Type) -> u32 {
    match kind {
        Entry_Type::Regular | Entry_Type::Hard_Link => return crate::common::UNIX_REGULAR,
        Entry_Type::Directory => return crate::common::UNIX_DIRECTORY,
        Entry_Type::Symlink => return crate::common::UNIX_SYMLINK,
        Entry_Type::Named_Pipe => return crate::common::UNIX_NAMED_PIPE,
        Entry_Type::Character_Device => return crate::common::UNIX_CHARACTER_DEVICE,
        Entry_Type::Block_Device => return crate::common::UNIX_BLOCK_DEVICE,
        Entry_Type::Anti | Entry_Type::Unknown => return 0,
    }
}

fn dos_attributes_from_unix(unix_mode: u32, kind: Entry_Type) -> u32 {
    let mut attributes: u32 = 0;
    if kind == Entry_Type::Directory {
        attributes |= crate::common::DOS_DIRECTORY;
    } else {
        attributes |= crate::common::DOS_ARCHIVE;
    }
    if unix_mode & 0o222 == 0 {
        attributes |= crate::common::DOS_READ_ONLY;
    }
    return attributes;
}

fn unix_mode_from_dos(attributes: u32) -> u32 {
    let mut mode: u32;
    if attributes & crate::common::DOS_DIRECTORY != 0 {
        mode = crate::common::UNIX_DIRECTORY | 0o755;
    } else {
        mode = crate::common::UNIX_REGULAR | 0o644;
    }
    if attributes & crate::common::DOS_READ_ONLY != 0 {
        mode &= !0o222;
    }
    return mode;
}

fn time_from_filetime(filetime: Option<u64>) -> Time {
    let value = match filetime {
        Some(v) => v,
        None => return Time::ZERO,
    };
    if value == 0 || value > i64::MAX as u64 {
        return Time::ZERO;
    }
    let delta = value as i64 - crate::format::NTFS_EPOCH_DELTA;
    if delta > i64::MAX / 100 || delta < i64::MIN / 100 {
        return Time::ZERO;
    }
    return Time {
        unix_ns: (delta as i128) * 100i128,
    };
}

fn member_info(r: &Reader, index: usize) -> File_Info {
    let item = &r.items[index];
    let mut fi = File_Info::default();
    fi.path = clean_path(&String::from_utf8_lossy(&item.path_bytes));
    fi.raw_path = item.raw_path.clone();
    fi.size = item.size;
    fi.crc32 = item.crc;
    fi.method = Method::Store;
    fi.supported = true;
    if item.has_stream {
        let f = &r.streams.folders[item.folder as usize];
        fi.method = f.method;
        fi.method_id = f.method_id;
        fi.filters = f.filters;
        fi.encrypted = f.encrypted;
        fi.supported = f.supported;
        if f.stream_count == 1 {
            fi.compressed_size = f.pack_size;
        } else {
            fi.compressed_size = -1;
        }
    } else {
        fi.compressed_size = 0;
    }
    let has_attributes = item.attributes.is_some();
    let attributes = match item.attributes {
        Some(v) => v,
        None => 0,
    };
    let has_unix = has_attributes && attributes & UNIX_EXTENSION != 0;
    let unix = if has_unix { attributes >> 16 } else { 0 };
    fi.r#type = Entry_Type::Regular;
    if item.is_anti {
        fi.r#type = Entry_Type::Anti;
    } else if item.is_directory {
        fi.r#type = Entry_Type::Directory;
    } else if has_unix {
        match unix & crate::common::UNIX_TYPE_MASK {
            x if x == crate::common::UNIX_SYMLINK => fi.r#type = Entry_Type::Symlink,
            x if x == crate::common::UNIX_NAMED_PIPE => fi.r#type = Entry_Type::Named_Pipe,
            x if x == crate::common::UNIX_CHARACTER_DEVICE => {
                fi.r#type = Entry_Type::Character_Device
            }
            x if x == crate::common::UNIX_BLOCK_DEVICE => fi.r#type = Entry_Type::Block_Device,
            _ => {}
        }
    }
    if has_unix {
        fi.unix_mode = (unix & crate::common::UNIX_PERMISSION_MASK) | unix_type_bits(fi.r#type);
    } else {
        let mut dos = if has_attributes { attributes } else { 0 };
        if fi.r#type == Entry_Type::Directory {
            dos |= crate::common::DOS_DIRECTORY;
        } else {
            dos &= !crate::common::DOS_DIRECTORY;
        }
        fi.unix_mode = unix_mode_from_dos(dos);
    }
    if has_attributes {
        fi.dos_attributes = attributes & 0xFFFF & !UNIX_EXTENSION;
    } else {
        fi.dos_attributes = dos_attributes_from_unix(fi.unix_mode, fi.r#type);
    }
    fi.creation_time = time_from_filetime(item.creation_time);
    fi.access_time = time_from_filetime(item.access_time);
    fi.modification_time = time_from_filetime(item.modification_time);
    fi.handle = Handle {
        index: index as i64,
        generation: r.generation,
    };
    return fi;
}

/// Public wrapper used by the writer's attribute encoding.
pub fn unix_mode_from_dos_pub(attributes: u32) -> u32 {
    return unix_mode_from_dos(attributes);
}

/// Public wrapper used by the writer's attribute encoding.
pub fn unix_type_bits_pub(kind: Entry_Type) -> u32 {
    return unix_type_bits(kind);
}

/// Public wrapper used by the writer's attribute encoding.
pub fn dos_attributes_from_unix_pub(unix_mode: u32, kind: Entry_Type) -> u32 {
    return dos_attributes_from_unix(unix_mode, kind);
}

/// Internal access to member metadata for repacking.
pub(crate) fn entry_info_pub(r: &Reader, index: usize) -> File_Info {
    return member_info(r, index);
}
