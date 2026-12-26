//! Tar archive reader, member iterator, sparse handling and extraction.

use crate::codec::{self, Shared_Input, Tar_Decoder};
use crate::common::*;
use crate::error::{
    compress_error, compress_general, general_error, io_error, tar_error, Compress_General_Error,
    Error, General_Error, Io_Error, Tar_Error,
};
use crate::io::{write_full, Seek_From, Stream, Stream_Mode, Stream_Mode_Set, Vec_Stream};
use std::cell::RefCell;
use std::rc::Rc;

const RECORD_SIZE: usize = 20 * BLOCK_SIZE;
const WRITE_CHUNK_SIZE: usize = 64 * 1024;
const USTAR_NAME_MAX: usize = 100;
const USTAR_PREFIX_MAX: usize = 155;
const USTAR_OWNER_MAX: usize = 32;
const USTAR_SIZE_MAX: i64 = 0o777_7777_7777;
const USTAR_ID_MAX: i64 = 0o777_7777;
const BUFFER_SIZE: usize = 64 * 1024;
const HEAD_SIZE: usize = 1024;
const MEMBER_SIZE_MAX: i64 = i64::MAX - BLOCK_SIZE as i64;
const GNU_MAGIC: &[u8] = b"ustar  \0";
const GNU_LONG_NAME: &str = "././@LongLink";
const GNU_BASE256_8_MAX: i64 = (1i64 << 56) - 1;
const SPARSE_IN_HEADER: usize = 4;
const SPARSE_IN_BLOCK: usize = 21;
const ZERO_CHUNK_SIZE: usize = 8 * 1024;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Sparse_Region {
    pub offset: i64,
    pub size: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Global_Key {
    Path,
    Link_Path,
    User,
    Group,
    Comment,
    Size,
    Uid,
    Gid,
    Modification_Time,
    Access_Time,
    Creation_Time,
}

const GLOBAL_KEYS: [&str; 11] = [
    "path",
    "linkpath",
    "uname",
    "gname",
    "comment",
    "size",
    "uid",
    "gid",
    "mtime",
    "atime",
    "LIBARCHIVE.creationtime",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Source_Kind {
    Memory,
    Stream,
    Decoder,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Long_Kind {
    Name,
    Link,
}

#[derive(Default)]
struct Pax_Sparse {
    major: String,
    minor: String,
    name: String,
    size: String,
    numblocks: String,
    sparse_map: String,
    has_map: bool,
    has_pairs: bool,
    has_keys: bool,
}

/// A tar archive reader.
pub struct Reader {
    /// Decoder limits and progress callback.
    pub options: Compress_Options,
    /// Detected archive compression.
    pub compression: Method,
    pub(crate) source: Source_Kind,
    input_data: Vec<u8>,
    shared: Option<Rc<RefCell<Shared_Input>>>,
    decoder: Option<Tar_Decoder>,
    input_start: i64,
    input_size: i64,
    seekable: bool,
    buf: Vec<u8>,
    pos: usize,
    end: usize,
    stream_active: bool,
    offset: i64,
    index: i32,
    remaining: i64,
    padding: i64,
    ended: bool,
    member_count: i32,
    header: Entry,
    local_buf: Vec<u8>,
    global_buf: Vec<u8>,
    globals: [Vec<u8>; 11],
    global_set: [bool; 11],
    gnu_sparse: bool,
    path_buf: Vec<u8>,
    long_name: Vec<u8>,
    long_link: Vec<u8>,
    has_long_name: bool,
    has_long_link: bool,
    label: Vec<u8>,
    has_label: bool,
    sparse: bool,
    sparse_map: Vec<Sparse_Region>,
    sparse_index: usize,
    sparse_pos: i64,
    data_size: i64,
    current: File_Info,
    has_current: bool,
    unsupported: Option<Error>,
    broken: Option<Error>,
    pending: Option<Error>,
    fail_path: Vec<u8>,
    generation: u32,
}

impl Default for Reader {
    fn default() -> Reader {
        let globals: [Vec<u8>; 11] = [
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ];
        return Reader {
            options: Compress_Options::default(),
            compression: Method::Store,
            source: Source_Kind::Memory,
            input_data: Vec::new(),
            shared: None,
            decoder: None,
            input_start: 0,
            input_size: 0,
            seekable: false,
            buf: Vec::new(),
            pos: 0,
            end: 0,
            stream_active: false,
            offset: 0,
            index: -1,
            remaining: 0,
            padding: 0,
            ended: false,
            member_count: 0,
            header: Entry::default(),
            local_buf: Vec::new(),
            global_buf: Vec::new(),
            globals,
            global_set: [false; 11],
            gnu_sparse: false,
            path_buf: Vec::new(),
            long_name: Vec::new(),
            long_link: Vec::new(),
            has_long_name: false,
            has_long_link: false,
            label: Vec::new(),
            has_label: false,
            sparse: false,
            sparse_map: Vec::new(),
            sparse_index: 0,
            sparse_pos: 0,
            data_size: 0,
            current: File_Info::default(),
            has_current: false,
            unsupported: None,
            broken: None,
            pending: None,
            fail_path: Vec::new(),
            generation: 0,
        };
    }
}

/// A streaming view of the current member's data.
pub struct Member<'a> {
    reader: &'a mut Reader,
    size: i64,
}

impl<'a> Member<'a> {
    /// Returns the member's uncompressed size.
    pub fn size(&self) -> i64 {
        return self.size;
    }

    /// Reads up to `p.len()` member bytes.
    pub fn read(&mut self, p: &mut [u8]) -> (usize, Io_Error) {
        match self.reader.read_member(p) {
            Ok(n) => return (n, Io_Error::None),
            Err(err) => return (0, error_to_io(err)),
        }
    }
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

fn error_to_io(err: Error) -> Io_Error {
    return match err {
        Error::Io(e) => e,
        Error::Tar(Tar_Error::Truncated) => Io_Error::Unexpected_EOF,
        _ => Io_Error::Unknown,
    };
}

/// Walks a reader's members in storage order.
pub struct Iterator<'a> {
    /// The reader whose position is shared by this iterator.
    pub reader: &'a mut Reader,
    /// Sticky iteration error.
    pub err: Option<Error>,
    /// Path associated with `err`.
    pub err_path: Vec<u8>,
}

impl<'a> Iterator<'a> {
    /// Returns the current member's header details.
    pub fn current_entry(&self) -> Option<&Entry> {
        if !self.reader.has_current {
            return None;
        }
        return Some(&self.reader.header);
    }
}

impl Reader {
    /// Opens a tar archive held in memory.
    pub fn open_from_bytes(data: &[u8], options: Compress_Options) -> Result<Reader, Error> {
        let mut r = Reader::default();
        r.options = options;
        r.generation = 1;
        r.input_data = data.to_vec();
        r.input_size = data.len() as i64;
        r.seekable = true;
        let sn = sniff(&data[..data.len().min(HEAD_SIZE)]);
        match sn {
            Sniffed::Unknown => return Err(general_error(General_Error::Unknown_Format)),
            Sniffed::Plain => {
                r.compression = Method::Store;
                r.source = Source_Kind::Memory;
            }
            Sniffed::Gzip => match r.start_decoder(Method::Deflate) {
                Ok(value) => value,
                Err(err) => return Err(err),
            },
            Sniffed::BZip2 => match r.start_decoder(Method::BZip2) {
                Ok(value) => value,
                Err(err) => return Err(err),
            },
            Sniffed::LZ4 => match r.start_decoder(Method::LZ4) {
                Ok(value) => value,
                Err(err) => return Err(err),
            },
            Sniffed::LZMA => match r.start_decoder(Method::LZMA) {
                Ok(value) => value,
                Err(err) => return Err(err),
            },
            Sniffed::XZ => match r.start_decoder(Method::XZ) {
                Ok(value) => value,
                Err(err) => return Err(err),
            },
            Sniffed::Lzip => match r.start_decoder(Method::Lzip) {
                Ok(value) => value,
                Err(err) => return Err(err),
            },
        }
        return Ok(r);
    }

    /// Opens a tar archive from a stream.
    pub fn open_from_stream(
        stream: Box<dyn Stream>,
        options: Compress_Options,
    ) -> Result<Reader, Error> {
        let mut r = Reader::default();
        r.options = options;
        r.generation = 1;
        let mut s = stream;
        let modes = s.query();
        let mut seekable = true;
        let mut input_start = 0i64;
        let mut input_size = -1i64;
        if modes.contains(Stream_Mode::Seek) {
            let cur = s.seek(0, Seek_From::Current);
            if cur.1 == Io_Error::None {
                input_start = cur.0;
                let sz = s.size();
                if sz.1 == Io_Error::None {
                    input_size = sz.0;
                }
            } else {
                seekable = false;
            }
        } else {
            seekable = false;
        }
        r.input_start = input_start;
        r.input_size = input_size;
        r.seekable = seekable;
        let mut head_buf = [0u8; HEAD_SIZE];
        let mut head_read: usize = 0;
        let mut stalls: u32 = 0;
        while head_read < head_buf.len() {
            let rr = s.read(&mut head_buf[head_read..]);
            if rr.0 > 0 {
                head_read += rr.0;
                stalls = 0;
            }
            if rr.1 == Io_Error::EOF || rr.1 == Io_Error::Unexpected_EOF {
                break;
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
        let sn = sniff(&head_buf[..head_read]);
        let prefix = head_buf[..head_read].to_vec();
        let shared = Shared_Input::from_stream(s, prefix, input_start, input_size);
        let rc = Rc::new(RefCell::new(shared));
        r.shared = Some(rc);
        r.stream_active = true;
        match sn {
            Sniffed::Unknown => return Err(general_error(General_Error::Unknown_Format)),
            Sniffed::Plain => {
                r.compression = Method::Store;
                r.source = Source_Kind::Stream;
                r.buf = head_buf[..head_read].to_vec();
                r.end = head_read;
                r.pos = 0;
                if let Some(shared) = r.shared.as_mut() {
                    if let Ok(mut g) = shared.try_borrow_mut() {
                        g.prefix_pos = g.prefix.len();
                    }
                }
            }
            Sniffed::Gzip => match r.start_decoder(Method::Deflate) {
                Ok(value) => value,
                Err(err) => return Err(err),
            },
            Sniffed::BZip2 => match r.start_decoder(Method::BZip2) {
                Ok(value) => value,
                Err(err) => return Err(err),
            },
            Sniffed::LZ4 => match r.start_decoder(Method::LZ4) {
                Ok(value) => value,
                Err(err) => return Err(err),
            },
            Sniffed::LZMA => match r.start_decoder(Method::LZMA) {
                Ok(value) => value,
                Err(err) => return Err(err),
            },
            Sniffed::XZ => match r.start_decoder(Method::XZ) {
                Ok(value) => value,
                Err(err) => return Err(err),
            },
            Sniffed::Lzip => match r.start_decoder(Method::Lzip) {
                Ok(value) => value,
                Err(err) => return Err(err),
            },
        }
        return Ok(r);
    }

    /// Opens a tar archive at a filesystem path.
    pub fn open_from_path(path: &str, options: Compress_Options) -> Result<Reader, Error> {
        let data = match std::fs::read(path) {
            Ok(d) => d,
            Err(_) => return Err(Error::Io(Io_Error::Unknown)),
        };
        return Reader::open_from_bytes(&data, options);
    }

    /// Creates an iterator and rewinds if needed.
    pub fn iterator_create(&mut self) -> Iterator<'_> {
        let mut err = None;
        if self.index >= 0 {
            err = self.rewind().err();
        }
        return Iterator {
            reader: self,
            err,
            err_path: Vec::new(),
        };
    }

    fn start_decoder(&mut self, method: Method) -> Result<(), Error> {
        let rc: Rc<RefCell<Shared_Input>>;
        if self.source != Source_Kind::Stream && self.shared.is_some() {
            // Reuse existing shared stream (rewind path).
            rc = match self.shared.clone() {
                Some(s) => s,
                None => Rc::new(RefCell::new(Shared_Input::from_bytes(
                    self.input_data.clone(),
                ))),
            };
        } else if self.source == Source_Kind::Stream {
            rc = match self.shared.clone() {
                Some(s) => s,
                None => return Err(general_error(General_Error::Not_Seekable)),
            };
        } else {
            rc = Rc::new(RefCell::new(Shared_Input::from_bytes(
                self.input_data.clone(),
            )));
            self.shared = Some(rc.clone());
        }
        let dec = match Tar_Decoder::new(method, rc, &self.options) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        self.decoder = Some(dec);
        self.compression = method;
        self.source = Source_Kind::Decoder;
        if self.buf.len() < BUFFER_SIZE {
            self.buf.resize(BUFFER_SIZE, 0);
        }
        self.pos = 0;
        self.end = 0;
        self.offset = 0;
        return Ok(());
    }

    fn destroy_decoder(&mut self) {
        if let Some(dec) = self.decoder.as_mut() {
            dec.destroy();
        }
        self.decoder = None;
        return;
    }

    /// Closes the reader.
    pub fn close(&mut self) {
        self.destroy_decoder();
        self.shared = None;
        self.buf.clear();
        self.local_buf.clear();
        self.global_buf.clear();
        self.path_buf.clear();
        self.long_name.clear();
        self.long_link.clear();
        self.label.clear();
        self.sparse_map.clear();
        self.fail_path.clear();
        return;
    }

    /// Returns a summary of the archive.
    pub fn info(&self) -> Archive_Info {
        return Archive_Info {
            format: Format::Tar,
            member_count: if self.ended { self.member_count } else { -1 },
            compression: self.compression,
            comment: String::from_utf8_lossy(&self.label).into_owned(),
        };
    }

    fn source_read(&mut self, p: &mut [u8]) -> Result<(usize, bool), Error> {
        if let Some(err) = self.pending.take() {
            return Err(err);
        }
        if p.is_empty() {
            return Ok((0, false));
        }
        let mut stalls: u32 = 0;
        loop {
            if self.source == Source_Kind::Decoder {
                let res = match self.decoder.as_mut() {
                    Some(d) => d.read(p),
                    None => return Err(general_error(General_Error::Unknown_Format)),
                };
                match res {
                    Ok(n) => {
                        if n > 0 {
                            return Ok((n, false));
                        }
                        return Err(Error::Io(Io_Error::No_Progress));
                    }
                    Err(err) => {
                        if err == Error::Io(Io_Error::EOF) {
                            return Ok((0, true));
                        }
                        return Err(err);
                    }
                }
            } else {
                let res = match self.shared.as_mut() {
                    Some(s) => {
                        let rr = match s.try_borrow_mut() {
                            Ok(mut g) => g.read(p),
                            Err(_) => return Err(Error::Io(Io_Error::Unknown)),
                        };
                        rr
                    }
                    None => return Ok((0, true)),
                };
                if res.1 == Io_Error::EOF || res.1 == Io_Error::Unexpected_EOF {
                    return Ok((res.0, true));
                }
                if res.1 != Io_Error::None {
                    return Err(Error::Io(res.1));
                }
                if res.0 > 0 {
                    return Ok((res.0, false));
                }
                if p.is_empty() {
                    return Ok((0, false));
                }
                stalls += 1;
                if stalls > 100 {
                    return Err(Error::Io(Io_Error::No_Progress));
                }
            }
        }
    }

    fn is_memory(&self) -> bool {
        return self.source == Source_Kind::Memory;
    }

    fn fill(&mut self, need: usize) -> Result<usize, Error> {
        if self.end - self.pos >= need {
            return Ok(self.end - self.pos);
        }
        if self.pos > 0 {
            self.buf.copy_within(self.pos..self.end, 0);
            self.end -= self.pos;
            self.pos = 0;
        }
        while self.end < need {
            let room = self.buf.len() - self.end;
            let mut tmp = vec![0u8; room];
            let rr = match self.source_read(&mut tmp) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            if rr.0 > 0 {
                self.buf[self.end..self.end + rr.0].copy_from_slice(&tmp[..rr.0]);
                self.end += rr.0;
            }
            if rr.1 {
                break;
            }
        }
        return Ok(self.end - self.pos);
    }

    fn next_block(&mut self) -> Result<Option<Vec<u8>>, Error> {
        if self.is_memory() {
            let left = self.input_data.len() as i64 - self.pos as i64;
            if left <= 0 {
                return Ok(None);
            }
            if left < BLOCK_SIZE as i64 {
                return Err(tar_error(Tar_Error::Truncated));
            }
            let block = self.input_data[self.pos..self.pos + BLOCK_SIZE].to_vec();
            self.pos += BLOCK_SIZE;
            return Ok(Some(block));
        }
        let available = match self.fill(BLOCK_SIZE) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if available == 0 {
            return Ok(None);
        }
        if available < BLOCK_SIZE {
            return Err(tar_error(Tar_Error::Truncated));
        }
        let block = self.buf[self.pos..self.pos + BLOCK_SIZE].to_vec();
        self.pos += BLOCK_SIZE;
        self.offset += BLOCK_SIZE as i64;
        return Ok(Some(block));
    }

    fn read_exact(&mut self, dst: &mut [u8]) -> Result<(), Error> {
        if self.is_memory() {
            if ((self.input_data.len() - self.pos) as i64) < dst.len() as i64 {
                return Err(tar_error(Tar_Error::Truncated));
            }
            dst.copy_from_slice(&self.input_data[self.pos..self.pos + dst.len()]);
            self.pos += dst.len();
            return Ok(());
        }
        let mut n: usize = 0;
        if self.pos < self.end {
            n = (self.end - self.pos).min(dst.len());
            dst[..n].copy_from_slice(&self.buf[self.pos..self.pos + n]);
            self.pos += n;
            self.offset += n as i64;
        }
        while n < dst.len() {
            let rr = match self.source_read(&mut dst[n..]) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            n += rr.0;
            self.offset += rr.0 as i64;
            if rr.1 && n < dst.len() {
                return Err(tar_error(Tar_Error::Truncated));
            }
        }
        return Ok(());
    }

    fn skip(&mut self, count: i64) -> Result<(), Error> {
        let mut left = count;
        if left <= 0 {
            return Ok(());
        }
        if self.is_memory() {
            if ((self.input_data.len() - self.pos) as i64) < left {
                return Err(tar_error(Tar_Error::Truncated));
            }
            self.pos += left as usize;
            return Ok(());
        }
        let buffered = left.min((self.end - self.pos) as i64);
        self.pos += buffered as usize;
        self.offset += buffered;
        left -= buffered;
        if left == 0 {
            return Ok(());
        }
        if self.source == Source_Kind::Stream && self.seekable {
            if left > i64::MAX - self.input_start - self.offset {
                return Err(tar_error(Tar_Error::Truncated));
            }
            if self.input_size >= 0 && left > self.input_size - self.input_start - self.offset {
                return Err(tar_error(Tar_Error::Truncated));
            }
            let target = self.offset + left;
            let seek_res = match self.shared.as_mut() {
                Some(s) => match s.try_borrow_mut() {
                    Ok(mut g) => match g.stream.as_mut() {
                        Some(st) => st.seek(self.input_start + target, Seek_From::Start),
                        None => (0, Io_Error::Unsupported),
                    },
                    Err(_) => (0, Io_Error::Unknown),
                },
                None => (0, Io_Error::Unsupported),
            };
            if seek_res.1 != Io_Error::None {
                return Err(Error::Io(seek_res.1));
            }
            if let Some(s) = self.shared.as_mut() {
                if let Ok(mut g) = s.try_borrow_mut() {
                    g.prefix_pos = g.prefix.len();
                }
            }
            self.offset = target;
            self.pos = 0;
            self.end = 0;
            return Ok(());
        }
        self.pos = 0;
        self.end = 0;
        while left > 0 {
            let want = if left < self.buf.len() as i64 {
                left as usize
            } else {
                self.buf.len()
            };
            let mut tmp = vec![0u8; want];
            let rr = match self.source_read(&mut tmp) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            if rr.0 > 0 {
                self.buf[..rr.0].copy_from_slice(&tmp[..rr.0]);
            }
            left -= rr.0 as i64;
            self.offset += rr.0 as i64;
            if rr.1 && left > 0 {
                return Err(tar_error(Tar_Error::Truncated));
            }
        }
        return Ok(());
    }

    fn rewind(&mut self) -> Result<(), Error> {
        match self.source {
            Source_Kind::Memory => {
                self.pos = 0;
            }
            Source_Kind::Stream => {
                if !self.seekable {
                    return Err(general_error(General_Error::Not_Seekable));
                }
                let target = self.input_start;
                let res = match self.shared.as_mut() {
                    Some(s) => match s.try_borrow_mut() {
                        Ok(mut g) => {
                            g.prefix_pos = g.prefix.len();
                            match g.stream.as_mut() {
                                Some(st) => st.seek(target, Seek_From::Start),
                                None => (0, Io_Error::Unsupported),
                            }
                        }
                        Err(_) => (0, Io_Error::Unknown),
                    },
                    None => (0, Io_Error::Unsupported),
                };
                if res.1 != Io_Error::None {
                    return Err(Error::Io(res.1));
                }
                self.pos = 0;
                self.end = 0;
                self.offset = 0;
            }
            Source_Kind::Decoder => {
                if self.stream_active && !self.seekable {
                    return Err(general_error(General_Error::Not_Seekable));
                }
                if self.stream_active {
                    if self.input_start != 0 {
                        // seek underlying stream to start
                    }
                    let res = match self.shared.as_mut() {
                        Some(s) => match s.try_borrow_mut() {
                            Ok(mut g) => {
                                g.prefix_pos = g.prefix.len();
                                g.prefix.clear();
                                match g.stream.as_mut() {
                                    Some(st) => st.seek(self.input_start, Seek_From::Start),
                                    None => (0, Io_Error::Unsupported),
                                }
                            }
                            Err(_) => (0, Io_Error::Unknown),
                        },
                        None => (0, Io_Error::Unsupported),
                    };
                    if res.1 != Io_Error::None {
                        return Err(Error::Io(res.1));
                    }
                } else {
                    if let Some(s) = self.shared.as_mut() {
                        if let Ok(mut g) = s.try_borrow_mut() {
                            *g = Shared_Input::from_bytes(self.input_data.clone());
                        }
                    }
                }
                self.destroy_decoder();
                let compression = self.compression;
                // start_decoder with source Decoder but shared already set
                let rc = match self.shared.clone() {
                    Some(s) => s,
                    None => Rc::new(RefCell::new(Shared_Input::from_bytes(
                        self.input_data.clone(),
                    ))),
                };
                let dec = match Tar_Decoder::new(compression, rc, &self.options) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                self.decoder = Some(dec);
                self.buf.resize(BUFFER_SIZE, 0);
                self.pos = 0;
                self.end = 0;
                self.offset = 0;
            }
        }
        self.index = -1;
        self.remaining = 0;
        self.padding = 0;
        self.ended = false;
        self.has_current = false;
        self.unsupported = None;
        self.broken = None;
        self.pending = None;
        self.clear_member();
        self.global_set = [false; 11];
        self.gnu_sparse = false;
        self.fail_path.clear();
        return Ok(());
    }

    fn clear_member(&mut self) {
        self.local_buf.clear();
        self.global_buf.clear();
        self.long_name.clear();
        self.long_link.clear();
        self.sparse_map.clear();
        self.has_long_name = false;
        self.has_long_link = false;
        self.sparse = false;
        self.sparse_index = 0;
        self.sparse_pos = 0;
        self.data_size = 0;
        return;
    }

    fn read_padding(&self, size: i64) -> i64 {
        return (BLOCK_SIZE as i64 - size % BLOCK_SIZE as i64) % BLOCK_SIZE as i64;
    }

    fn seek_member(&mut self, index: i32) -> Result<(), Error> {
        if index < 0 {
            return Err(general_error(General_Error::Not_Found));
        }
        if self.has_current
            && self.index == index
            && self.remaining == self.data_size
            && self.sparse_pos == 0
        {
            return Ok(());
        }
        if index <= self.index {
            match self.rewind() {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
        }
        while self.index < index {
            let res = match self.next_member() {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            if !res.1 {
                return Err(general_error(General_Error::Not_Found));
            }
        }
        return Ok(());
    }

    fn next(&mut self) -> Result<(File_Info, bool), Error> {
        if let Some(err) = self.broken {
            return Err(err);
        }
        match self.next_member() {
            Ok((fi, more)) => return Ok((fi, more)),
            Err(err) => {
                self.broken = Some(err);
                self.has_current = false;
                return Err(err);
            }
        }
    }

    fn next_member(&mut self) -> Result<(File_Info, bool), Error> {
        if self.ended {
            return Ok((File_Info::default(), false));
        }
        self.fail_path.clear();
        if self.has_current {
            let skip = self.remaining + self.padding;
            if let Err(err) = self.skip(skip) {
                self.fail_path
                    .extend_from_slice(self.current.path.as_bytes());
                return Err(err);
            }
            self.remaining = 0;
            self.padding = 0;
            self.has_current = false;
            self.unsupported = None;
        }
        self.clear_member();
        loop {
            let block_opt = match self.next_block() {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            let block = match block_opt {
                Some(b) => b,
                None => {
                    if self.source == Source_Kind::Decoder {
                        match self.drain() {
                            Ok(value) => value,
                            Err(err) => return Err(err),
                        };
                    }
                    self.ended = true;
                    self.member_count = self.index + 1;
                    return Ok((File_Info::default(), false));
                }
            };
            if all_zero(&block) {
                if self.source == Source_Kind::Decoder {
                    match self.drain() {
                        Ok(value) => value,
                        Err(err) => return Err(err),
                    };
                }
                self.ended = true;
                self.member_count = self.index + 1;
                return Ok((File_Info::default(), false));
            }
            self.header.block.copy_from_slice(&block);
            let h = self.header.block;
            if !checksum_ok(&h[..]) {
                return Err(tar_error(Tar_Error::Invalid_Checksum));
            }
            let name_field = field_bytes(&h[0..100]).to_vec();
            let typeflag = h[156];
            let size_res = parse_number(&h[124..136]);
            let size = match size_res {
                Ok(v) => v,
                Err(e) => {
                    self.fail_path.extend_from_slice(&name_field);
                    return Err(e);
                }
            };
            if size < 0 || size > MEMBER_SIZE_MAX {
                self.fail_path.extend_from_slice(&name_field);
                return Err(tar_error(Tar_Error::Invalid_Size));
            }
            if typeflag == b'x' || typeflag == b'g' {
                if let Err(err) = self.read_records(typeflag, size) {
                    return Err(err);
                }
                continue;
            }
            if typeflag == b'L' || typeflag == b'K' {
                if let Err(err) = self.read_long(typeflag, size) {
                    return Err(err);
                }
                continue;
            }
            if typeflag == b'V' {
                if let Err(err) = self.read_label(size) {
                    return Err(err);
                }
                continue;
            }
            let res = self.make_info(typeflag, size);
            match res {
                Ok(fi) => return Ok((fi, true)),
                Err(err) => {
                    let path = field_bytes(&h[0..100]).to_vec();
                    self.fail_path.extend_from_slice(&path);
                    return Err(err);
                }
            }
        }
    }

    fn drain(&mut self) -> Result<(), Error> {
        self.pos = 0;
        self.end = 0;
        let mut scratch = vec![0u8; 4096];
        loop {
            let rr = match self.source_read(&mut scratch) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            if rr.1 {
                return Ok(());
            }
        }
    }

    fn held(&self) -> i64 {
        let mut held = (self.local_buf.len()
            + self.global_buf.len()
            + self.long_name.len()
            + self.long_link.len()) as i64;
        held += (self.sparse_map.len() * std::mem::size_of::<Sparse_Region>()) as i64;
        return held;
    }

    fn record_limit(&self) -> i64 {
        let m = self.options.memory_limit();
        if m < HEADER_RECORD_MAX as i64 {
            return m;
        }
        return HEADER_RECORD_MAX as i64;
    }

    fn read_long(&mut self, typeflag: u8, size: i64) -> Result<(), Error> {
        let is_name = typeflag == b'L';
        let current_len = if is_name {
            self.long_name.len() as i64
        } else {
            self.long_link.len() as i64
        };
        if self.held() - current_len + size > self.record_limit() {
            return Err(tar_error(Tar_Error::Header_Too_Large));
        }
        let mut buf = vec![0u8; size as usize];
        match self.read_exact(&mut buf) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        match self.skip(self.read_padding(size)) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if is_name {
            self.long_name = buf;
            self.has_long_name = true;
        } else {
            self.long_link = buf;
            self.has_long_link = true;
        }
        return Ok(());
    }

    fn read_label(&mut self, size: i64) -> Result<(), Error> {
        if !self.has_label {
            let h = &self.header.block;
            self.label = field_bytes(&h[0..100]).to_vec();
            self.has_label = true;
        }
        let pad = self.read_padding(size);
        match self.skip(size + pad) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        return Ok(());
    }

    fn read_records(&mut self, typeflag: u8, size: i64) -> Result<(), Error> {
        if self.held() + size > self.record_limit() {
            return Err(tar_error(Tar_Error::Header_Too_Large));
        }
        let is_global = typeflag == b'g';
        let start = if is_global {
            if self.global_buf.len() as i64 + size > self.record_limit() {
                return Err(tar_error(Tar_Error::Header_Too_Large));
            }
            self.global_buf.len()
        } else {
            self.local_buf.len()
        };
        let mut buf = vec![0u8; size as usize];
        match self.read_exact(&mut buf) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let pad = self.read_padding(size);
        match self.skip(pad) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if let Err(err) = validate_records(&buf) {
            return Err(err);
        }
        if is_global {
            self.global_buf.extend_from_slice(&buf);
            match self.update_globals(&buf) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
        } else {
            self.local_buf.extend_from_slice(&buf);
        }
        let _ = start;
        return Ok(());
    }

    fn update_globals(&mut self, records: &[u8]) -> Result<(), Error> {
        let mut rest = records;
        while !rest.is_empty() && !all_zero(rest) {
            let (key, value, next, ok) = next_record_bytes(rest);
            rest = next;
            if !ok {
                break;
            }
            let key_str = String::from_utf8_lossy(key);
            if key_str.starts_with("GNU.sparse.") {
                self.gnu_sparse = true;
                continue;
            }
            let mut slot: usize = 0;
            while slot < GLOBAL_KEYS.len() {
                if GLOBAL_KEYS[slot] == key_str {
                    self.globals[slot].clear();
                    if value.is_empty() {
                        self.global_set[slot] = false;
                    } else {
                        self.globals[slot].extend_from_slice(value);
                        self.global_set[slot] = true;
                    }
                    break;
                }
                slot += 1;
            }
        }
        return Ok(());
    }

    fn make_info(&mut self, typeflag: u8, size: i64) -> Result<File_Info, Error> {
        let h = self.header.block;
        let format = header_format(&h);
        self.header.format = format;
        self.header.typeflag = typeflag;
        let mut path: String;
        if self.has_long_name {
            path = String::from_utf8_lossy(field_bytes(&self.long_name)).into_owned();
        } else {
            let name = field_bytes(&h[0..100]);
            let prefix: &[u8] = match format {
                Header_Format::Ustar => field_bytes(&h[345..500]),
                Header_Format::Star => field_bytes(&h[345..476]),
                _ => &[],
            };
            if !prefix.is_empty() {
                self.path_buf.clear();
                self.path_buf.extend_from_slice(prefix);
                self.path_buf.push(b'/');
                self.path_buf.extend_from_slice(name);
                path = String::from_utf8_lossy(&self.path_buf).into_owned();
            } else {
                path = String::from_utf8_lossy(name).into_owned();
            }
        }
        let mut link_target = String::from_utf8_lossy(field_bytes(&h[157..257])).into_owned();
        if self.has_long_link {
            link_target = String::from_utf8_lossy(field_bytes(&self.long_link)).into_owned();
        }
        let mode = match parse_number(&h[100..108]) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let mut uid = match parse_number(&h[108..116]) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let mut gid = match parse_number(&h[116..124]) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if mode < 0 || uid < 0 || gid < 0 {
            return Err(tar_error(Tar_Error::Invalid_Number));
        }
        let mtime = match parse_number(&h[136..148]) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let mut modification_time = unix_nanos(mtime, 0);
        let mut access_time: i64 = 0;
        let mut creation_time: i64 = 0;
        let mut user = String::new();
        let mut group = String::new();
        let mut device = [0u32; 2];
        if format != Header_Format::V7 {
            user = String::from_utf8_lossy(field_bytes(&h[265..297])).into_owned();
            group = String::from_utf8_lossy(field_bytes(&h[297..329])).into_owned();
            let major = match parse_number(&h[329..337]) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            let minor = match parse_number(&h[337..345]) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            if major < 0 || minor < 0 || major > u32::MAX as i64 || minor > u32::MAX as i64 {
                return Err(tar_error(Tar_Error::Invalid_Number));
            }
            device = [major as u32, minor as u32];
        }
        if format == Header_Format::GNU {
            if let Ok(atime) = parse_number(&h[345..357]) {
                if atime != 0 {
                    access_time = unix_nanos(atime, 0);
                }
            }
        }
        self.header.global_records = self.global_buf.clone();
        self.header.local_records = self.local_buf.clone();
        let mut data_size = size;
        let mut fi = File_Info::default();
        fi.path = path;
        fi.link_target = link_target;
        fi.uid = uid;
        fi.gid = gid;
        fi.modification_time = modification_time;
        fi.access_time = access_time;
        fi.creation_time = creation_time;
        fi.user = user;
        fi.group = group;
        fi.device = device;
        let base = fi.clone();
        let base_size = size;
        let mut slot: usize = 0;
        while slot < 11 {
            if self.global_set[slot] {
                let value = String::from_utf8_lossy(&self.globals[slot]).into_owned();
                apply_record(
                    &mut fi,
                    &mut data_size,
                    &base,
                    base_size,
                    GLOBAL_KEYS[slot],
                    &value,
                );
            }
            slot += 1;
        }
        let local_records = self.local_buf.clone();
        match apply_records(&mut fi, &mut data_size, &base, size, &local_records) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        fi.extended_metadata = !self.local_buf.is_empty() || !self.global_buf.is_empty();
        if data_size < 0 || data_size > MEMBER_SIZE_MAX {
            return Err(tar_error(Tar_Error::Invalid_Size));
        }
        match typeflag {
            b'0' | 0 | b'7' | b'S' | b'M' => {
                fi.r#type = Entry_Type::Regular;
                if (typeflag == b'0' || typeflag == 0) && fi.path.ends_with('/') {
                    fi.r#type = Entry_Type::Directory;
                }
            }
            b'1' => fi.r#type = Entry_Type::Hard_Link,
            b'2' => fi.r#type = Entry_Type::Symlink,
            b'3' => fi.r#type = Entry_Type::Character_Device,
            b'4' => fi.r#type = Entry_Type::Block_Device,
            b'5' | b'D' => fi.r#type = Entry_Type::Directory,
            b'6' => fi.r#type = Entry_Type::Named_Pipe,
            _ => fi.r#type = Entry_Type::Unknown,
        }
        let mut hidden: i64 = 0;
        match typeflag {
            b'1' | b'2' | b'3' | b'4' | b'5' | b'6' => data_size = 0,
            b'D' => {
                hidden = data_size;
                data_size = 0;
            }
            _ => {}
        }
        let stored = data_size;
        let mut physical = data_size;
        let mut sparse = false;
        let mut unsparsed = self.gnu_sparse;
        if typeflag == b'S' {
            let real_size = match self.gnu_sparse_read() {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            match self.check_sparse(real_size, physical) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            data_size = real_size;
            sparse = true;
        } else if fi.r#type == Entry_Type::Regular && !unsparsed {
            let local_for_sparse = self.local_buf.clone();
            let keys = Reader::pax_sparse_keys(&local_for_sparse);
            let version_1 = keys.major == "1" && keys.minor == "0";
            let version_0 = (keys.major.is_empty() && keys.minor.is_empty())
                || (keys.major == "0" && (keys.minor == "0" || keys.minor == "1"));
            let version_0 = version_0 && (keys.has_map || keys.has_pairs);
            if version_1 {
                let real_size = match sparse_number(&keys.size) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                let used = match self.read_sparse_map(stored) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                physical = stored - used;
                match self.check_sparse(real_size, physical) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                data_size = real_size;
            } else if version_0 {
                let real_size = match sparse_number(&keys.size) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                let blocks = match sparse_number(&keys.numblocks) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                if keys.has_map {
                    match self.parse_sparse_map(&keys.sparse_map) {
                        Ok(value) => value,
                        Err(err) => return Err(err),
                    };
                } else {
                    match self.collect_sparse_pairs() {
                        Ok(value) => value,
                        Err(err) => return Err(err),
                    };
                }
                if self.sparse_map.len() as i64 != blocks {
                    return Err(tar_error(Tar_Error::Invalid_Sparse_Map));
                }
                match self.check_sparse(real_size, physical) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                data_size = real_size;
            }
            if version_1 || version_0 {
                sparse = true;
                if !keys.name.is_empty() {
                    fi.path = keys.name;
                }
            } else if keys.has_keys {
                unsparsed = true;
            }
        }
        fi.raw_path = fi.path.as_bytes().to_vec();
        fi.path = clean_member_path(&fi.path);
        fi.size = data_size;
        fi.compressed_size = if self.compression == Method::Store {
            stored
        } else {
            -1
        };
        fi.method = Method::Store;
        fi.unix_mode = (mode as u32 & UNIX_PERMISSION_MASK) | unix_type_bits(fi.r#type);
        fi.dos_attributes = dos_attributes_from_unix(fi.unix_mode, fi.r#type);
        fi.supported = true;
        self.unsupported = None;
        if unsparsed || typeflag == b'M' {
            fi.supported = false;
            self.unsupported = Some(tar_error(Tar_Error::Unsupported_GNU_Extension));
        } else if fi.r#type == Entry_Type::Unknown {
            fi.supported = false;
            self.unsupported = Some(general_error(General_Error::Unsupported_Entry));
        }
        self.index += 1;
        fi.handle = Handle {
            index: self.index,
            generation: self.generation,
        };
        self.sparse = sparse;
        self.sparse_index = 0;
        self.sparse_pos = 0;
        self.remaining = physical;
        self.padding = self.read_padding(physical) + hidden + self.read_padding(hidden);
        self.data_size = physical;
        self.current = fi.clone();
        self.has_current = true;
        return Ok(fi);
    }

    fn gnu_sparse_read(&mut self) -> Result<i64, Error> {
        let h = self.header.block;
        match self.gnu_sparse_entries(&h[386..482], SPARSE_IN_HEADER) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let mut extended = h[482] != 0;
        let real_size = match parse_number(&h[483..495]) {
            Ok(v) => v,
            Err(_) => return Err(tar_error(Tar_Error::Invalid_Sparse_Map)),
        };
        while extended {
            let block = match match self.next_block() {
                Ok(value) => value,
                Err(err) => return Err(err),
            } {
                Some(b) => b,
                None => return Err(tar_error(Tar_Error::Truncated)),
            };
            match self.gnu_sparse_entries(&block[..SPARSE_IN_BLOCK * 24], SPARSE_IN_BLOCK) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            extended = block[SPARSE_IN_BLOCK * 24] != 0;
        }
        return Ok(real_size);
    }

    fn gnu_sparse_entries(&mut self, entries: &[u8], count: usize) -> Result<(), Error> {
        let mut i: usize = 0;
        while i < count {
            let entry = &entries[i * 24..i * 24 + 24];
            if entry[0] == 0 {
                break;
            }
            let offset = match parse_number(&entry[0..12]) {
                Ok(v) => v,
                Err(_) => return Err(tar_error(Tar_Error::Invalid_Sparse_Map)),
            };
            let size = match parse_number(&entry[12..24]) {
                Ok(v) => v,
                Err(_) => return Err(tar_error(Tar_Error::Invalid_Sparse_Map)),
            };
            match self.add_region(offset, size) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            i += 1;
        }
        return Ok(());
    }

    fn pax_sparse_keys(local_buf: &[u8]) -> Pax_Sparse {
        let mut keys = Pax_Sparse::default();
        let mut rest: &[u8] = local_buf;
        while !rest.is_empty() && !all_zero(rest) {
            let (k, v, next, ok) = next_record_bytes(rest);
            if !ok {
                break;
            }
            let key = String::from_utf8_lossy(k).into_owned();
            let value = String::from_utf8_lossy(v).into_owned();
            rest = next;
            if !key.starts_with("GNU.sparse.") {
                continue;
            }
            keys.has_keys = true;
            match &key["GNU.sparse.".len()..] {
                "major" => keys.major = value,
                "minor" => keys.minor = value,
                "name" => keys.name = value,
                "size" | "realsize" => keys.size = value,
                "numblocks" => keys.numblocks = value,
                "map" => {
                    keys.sparse_map = value;
                    keys.has_map = true;
                }
                "offset" | "numbytes" => keys.has_pairs = true,
                _ => {}
            }
        }
        return keys;
    }

    fn parse_sparse_map(&mut self, s: &str) -> Result<(), Error> {
        if s.is_empty() {
            return Ok(());
        }
        let mut rest = s;
        let mut count: usize = 0;
        let mut pending: i64 = 0;
        loop {
            let comma = rest.find(',');
            let part = match comma {
                Some(i) => &rest[..i],
                None => rest,
            };
            let value = match sparse_number(part) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            if count % 2 == 0 {
                pending = value;
            } else {
                match self.add_region(pending, value) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
            }
            count += 1;
            match comma {
                Some(i) => rest = &rest[i + 1..],
                None => break,
            }
        }
        if count % 2 != 0 {
            return Err(tar_error(Tar_Error::Invalid_Sparse_Map));
        }
        return Ok(());
    }

    fn collect_sparse_pairs(&mut self) -> Result<(), Error> {
        let local = self.local_buf.clone();
        let mut rest: &[u8] = &local;
        let mut offset = true;
        let mut pending: i64 = 0;
        while !rest.is_empty() && !all_zero(rest) {
            let (k, v, next, ok) = next_record_bytes(rest);
            if !ok {
                break;
            }
            rest = next;
            let key = String::from_utf8_lossy(k);
            let value = String::from_utf8_lossy(v);
            if key == "GNU.sparse.offset" {
                if !offset {
                    return Err(tar_error(Tar_Error::Invalid_Sparse_Map));
                }
                pending = match sparse_number(&value) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                offset = false;
            } else if key == "GNU.sparse.numbytes" {
                if offset {
                    return Err(tar_error(Tar_Error::Invalid_Sparse_Map));
                }
                let size = match sparse_number(&value) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                match self.add_region(pending, size) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                offset = true;
            }
        }
        if !offset {
            return Err(tar_error(Tar_Error::Invalid_Sparse_Map));
        }
        return Ok(());
    }

    fn read_sparse_map(&mut self, stored: i64) -> Result<i64, Error> {
        let mut block = [0u8; BLOCK_SIZE];
        let mut count: i64 = -1;
        let mut numbers: i64 = 0;
        let mut value: i64 = 0;
        let mut digits: usize = 0;
        let mut pending: i64 = 0;
        let mut used: i64 = 0;
        loop {
            if stored - used < BLOCK_SIZE as i64 {
                return Err(tar_error(Tar_Error::Invalid_Sparse_Map));
            }
            match self.read_exact(&mut block) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            used += BLOCK_SIZE as i64;
            let mut i: usize = 0;
            while i < BLOCK_SIZE {
                let c = block[i];
                if c >= b'0' && c <= b'9' {
                    if value > (i64::MAX - (c - b'0') as i64) / 10 {
                        return Err(tar_error(Tar_Error::Invalid_Sparse_Map));
                    }
                    value = value * 10 + (c - b'0') as i64;
                    digits += 1;
                } else if c == b'\n' {
                    if digits == 0 {
                        return Err(tar_error(Tar_Error::Invalid_Sparse_Map));
                    }
                    if count < 0 {
                        count = value;
                    } else if numbers % 2 == 0 {
                        pending = value;
                        numbers += 1;
                    } else {
                        match self.add_region(pending, value) {
                            Ok(value) => value,
                            Err(err) => return Err(err),
                        };
                        numbers += 1;
                    }
                    value = 0;
                    digits = 0;
                    if numbers % 2 == 0 && numbers / 2 == count {
                        return Ok(used);
                    }
                } else {
                    return Err(tar_error(Tar_Error::Invalid_Sparse_Map));
                }
                i += 1;
            }
        }
    }

    fn add_region(&mut self, offset: i64, size: i64) -> Result<(), Error> {
        if offset < 0 || size < 0 {
            return Err(tar_error(Tar_Error::Invalid_Sparse_Map));
        }
        if self.held() + std::mem::size_of::<Sparse_Region>() as i64 > self.record_limit() {
            return Err(tar_error(Tar_Error::Header_Too_Large));
        }
        self.sparse_map.push(Sparse_Region { offset, size });
        return Ok(());
    }

    fn check_sparse(&self, real_size: i64, physical: i64) -> Result<(), Error> {
        if real_size < 0 || real_size > MEMBER_SIZE_MAX {
            return Err(tar_error(Tar_Error::Invalid_Sparse_Map));
        }
        let mut end: i64 = 0;
        let mut total: i64 = 0;
        let mut i: usize = 0;
        while i < self.sparse_map.len() {
            let r = self.sparse_map[i];
            if r.offset < end || r.offset > real_size || r.size > real_size - r.offset {
                return Err(tar_error(Tar_Error::Invalid_Sparse_Map));
            }
            end = r.offset + r.size;
            total += r.size;
            i += 1;
        }
        if total != physical {
            return Err(tar_error(Tar_Error::Invalid_Sparse_Map));
        }
        return Ok(());
    }

    /// Finds a member by path, searching forward then wrapping.
    pub fn find(&mut self, path: &str) -> Result<File_Info, Error> {
        let want = clean_member_path(path);
        if self.has_current && self.current.path == want {
            return Ok(self.current.clone());
        }
        let start = self.index;
        let mut broken: Option<Error> = None;
        loop {
            match self.next() {
                Ok((info, more)) => {
                    if !more {
                        break;
                    }
                    if info.path == want {
                        return Ok(info);
                    }
                }
                Err(err) => {
                    broken = Some(err);
                    break;
                }
            }
        }
        if start >= 0 {
            match self.rewind() {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            while self.index < start {
                match self.next() {
                    Ok((info, more)) => {
                        if !more {
                            break;
                        }
                        if info.path == want {
                            return Ok(info);
                        }
                    }
                    Err(err) => {
                        if broken.is_none() {
                            broken = Some(err);
                        }
                        break;
                    }
                }
            }
        }
        match broken {
            Some(err) => return Err(err),
            None => return Err(general_error(General_Error::Not_Found)),
        }
    }

    /// Extracts a member by handle to a writer.
    pub fn extract_to_writer(&mut self, handle: Handle, w: &mut dyn Stream) -> Result<(), Error> {
        if handle.generation != self.generation && handle.generation != 0 {
            return Err(general_error(General_Error::Not_Found));
        }
        match self.seek_member(handle.index) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        return self.extract_current_to_writer(w);
    }

    /// Extracts the current member to a writer.
    pub fn extract_current_to_writer(&mut self, w: &mut dyn Stream) -> Result<(), Error> {
        if !self.has_current {
            return Err(general_error(General_Error::No_Current_Member));
        }
        if let Some(err) = self.unsupported {
            return Err(err);
        }
        if !self.sparse {
            let remaining = self.remaining;
            return self.extract_data(w, remaining);
        }
        while self.sparse_pos < self.current.size {
            let (in_data, until) = self.sparse_step();
            let count = until - self.sparse_pos;
            if in_data {
                match self.extract_data(w, count) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
            } else {
                match self.write_zeros(w, count) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
            }
            self.sparse_pos += count;
        }
        return Ok(());
    }

    fn extract_data(&mut self, w: &mut dyn Stream, count_in: i64) -> Result<(), Error> {
        let mut count = count_in;
        if self.is_memory() {
            let avail = (self.input_data.len() - self.pos) as i64;
            let n = count.min(avail);
            if n > 0 {
                let slice = self.input_data[self.pos..self.pos + n as usize].to_vec();
                match write_stream_full(w, &slice) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                self.pos += n as usize;
                self.remaining -= n;
                count -= n;
            }
            if count > 0 {
                return Err(tar_error(Tar_Error::Truncated));
            }
            return Ok(());
        }
        while count > 0 {
            if self.pos == self.end {
                if match self.fill(1) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                } == 0
                {
                    return Err(tar_error(Tar_Error::Truncated));
                }
            }
            let n = count.min((self.end - self.pos) as i64);
            let slice = self.buf[self.pos..self.pos + n as usize].to_vec();
            match write_stream_full(w, &slice) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            self.pos += n as usize;
            self.offset += n;
            self.remaining -= n;
            count -= n;
        }
        return Ok(());
    }

    fn write_zeros(&mut self, w: &mut dyn Stream, count_in: i64) -> Result<(), Error> {
        let zero = [0u8; ZERO_CHUNK_SIZE];
        let mut count = count_in;
        while count > 0 {
            let n = count.min(ZERO_CHUNK_SIZE as i64) as usize;
            match write_stream_full(w, &zero[..n]) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            count -= n as i64;
        }
        return Ok(());
    }

    fn sparse_step(&mut self) -> (bool, i64) {
        while self.sparse_index < self.sparse_map.len() {
            let r = self.sparse_map[self.sparse_index];
            if r.offset + r.size > self.sparse_pos {
                if r.offset <= self.sparse_pos {
                    return (true, r.offset + r.size);
                }
                return (false, r.offset);
            }
            self.sparse_index += 1;
        }
        return (false, self.current.size);
    }

    /// Extracts the current member into a buffer.
    pub fn extract_current_to_dynamic(&mut self, output: &mut Vec<u8>) -> Result<(), Error> {
        let mut stream = Vec_Stream::new();
        match self.extract_current_to_writer(&mut stream) {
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

    /// Extracts a member by handle into a buffer.
    pub fn extract_to_dynamic(
        &mut self,
        handle: Handle,
        output: &mut Vec<u8>,
    ) -> Result<(), Error> {
        let mut stream = Vec_Stream::new();
        match self.extract_to_writer(handle, &mut stream) {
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

    /// Opens the current member as a streaming reader.
    pub fn open_current(&mut self) -> Result<Member<'_>, Error> {
        if !self.has_current {
            return Err(general_error(General_Error::No_Current_Member));
        }
        if let Some(err) = self.unsupported {
            return Err(err);
        }
        let size = self.current.size;
        return Ok(Member { reader: self, size });
    }

    /// Opens a member by handle as a streaming reader.
    pub fn open_member(&mut self, handle: Handle) -> Result<Member<'_>, Error> {
        match self.seek_member(handle.index) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        return self.open_current();
    }

    fn read_member(&mut self, p: &mut [u8]) -> Result<usize, Error> {
        if !self.sparse {
            return self.read_data(p);
        }
        if self.sparse_pos >= self.current.size {
            return Err(Error::Io(Io_Error::EOF));
        }
        if p.is_empty() {
            return Ok(0);
        }
        let (in_data, until) = self.sparse_step();
        let count = (p.len() as i64).min(until - self.sparse_pos) as usize;
        let n: usize;
        if in_data {
            n = match self.read_data(&mut p[..count]) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
        } else {
            let mut i: usize = 0;
            while i < count {
                p[i] = 0;
                i += 1;
            }
            n = count;
        }
        self.sparse_pos += n as i64;
        return Ok(n);
    }

    fn read_data(&mut self, p: &mut [u8]) -> Result<usize, Error> {
        if self.remaining == 0 {
            return Err(Error::Io(Io_Error::EOF));
        }
        let want = (p.len() as i64).min(self.remaining) as usize;
        if self.is_memory() {
            let count = want.min(self.input_data.len() - self.pos);
            if count == 0 {
                return Err(tar_error(Tar_Error::Truncated));
            }
            p[..count].copy_from_slice(&self.input_data[self.pos..self.pos + count]);
            self.pos += count;
            self.remaining -= count as i64;
            return Ok(count);
        }
        if self.pos < self.end {
            let count = want.min(self.end - self.pos);
            p[..count].copy_from_slice(&self.buf[self.pos..self.pos + count]);
            self.pos += count;
            self.offset += count as i64;
            self.remaining -= count as i64;
            return Ok(count);
        }
        let rr = match self.source_read(&mut p[..want]) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if rr.0 == 0 && rr.1 {
            return Err(tar_error(Tar_Error::Truncated));
        }
        self.offset += rr.0 as i64;
        self.remaining -= rr.0 as i64;
        return Ok(rr.0);
    }

    /// Reads the current member's link target.
    pub fn read_link(&mut self) -> Result<String, Error> {
        if !self.has_current {
            return Err(general_error(General_Error::No_Current_Member));
        }
        return Ok(self.current.link_target.clone());
    }
}

fn write_stream_full(w: &mut dyn Stream, data: &[u8]) -> Result<(), Error> {
    return match write_full(w, data) {
        Ok(()) => Ok(()),
        Err(err) => Err(Error::Io(err)),
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sniffed {
    Unknown,
    Plain,
    Gzip,
    BZip2,
    LZ4,
    LZMA,
    XZ,
    Lzip,
}

fn sniff(head: &[u8]) -> Sniffed {
    if head.len() >= 2 && head[0] == 0x1f && head[1] == 0x8b {
        return Sniffed::Gzip;
    }
    if head.len() >= 4
        && head[0] == b'B'
        && head[1] == b'Z'
        && head[2] == b'h'
        && head[3] >= b'1'
        && head[3] <= b'9'
    {
        return Sniffed::BZip2;
    }
    if head.len() >= 4 && head[0] == 0x04 && head[1] == 0x22 && head[2] == 0x4d && head[3] == 0x18 {
        return Sniffed::LZ4;
    }
    if head.len() >= 6
        && head[0] == 0xfd
        && head[1] == b'7'
        && head[2] == b'z'
        && head[3] == b'X'
        && head[4] == b'Z'
        && head[5] == 0x00
    {
        return Sniffed::XZ;
    }
    if head.len() >= 6 && &head[..4] == b"LZIP" {
        return Sniffed::Lzip;
    }
    if head.len() >= 262 && &head[257..262] == b"ustar" {
        return Sniffed::Plain;
    }
    if head.len() >= BLOCK_SIZE {
        let block = &head[..BLOCK_SIZE];
        if all_zero(block) || checksum_ok(block) {
            return Sniffed::Plain;
        }
    }
    if is_lzma_alone(head) {
        return Sniffed::LZMA;
    }
    return Sniffed::Unknown;
}

fn is_lzma_alone(head: &[u8]) -> bool {
    if head.len() < 13 {
        return false;
    }
    let prop = head[0];
    if prop >= 9 * 5 * 5 {
        return false;
    }
    let dict = u32::from_le_bytes([head[1], head[2], head[3], head[4]]);
    if dict == 0 {
        return false;
    }
    if dict < 4096 || dict > 0x8000_0000 {
        return false;
    }
    if dict.is_power_of_two() {
        return true;
    }
    if dict % 3 == 0 && (dict / 3).is_power_of_two() {
        return true;
    }
    return false;
}

fn all_zero(block: &[u8]) -> bool {
    let mut i: usize = 0;
    while i < block.len() {
        if block[i] != 0 {
            return false;
        }
        i += 1;
    }
    return true;
}

fn checksum_ok(block: &[u8]) -> bool {
    if block.len() < BLOCK_SIZE {
        return false;
    }
    let stored = match parse_octal(&block[148..156]) {
        Ok(v) => v,
        Err(_) => return false,
    };
    let mut unsigned_sum: i64 = 0;
    let mut signed_sum: i64 = 0;
    let mut i: usize = 0;
    while i < BLOCK_SIZE {
        let c: u8;
        if i >= 148 && i < 156 {
            c = b' ';
        } else {
            c = block[i];
        }
        unsigned_sum += c as i64;
        signed_sum += (c as i8) as i64;
        i += 1;
    }
    return stored == unsigned_sum || stored == signed_sum;
}

pub(crate) fn parse_octal(field: &[u8]) -> Result<i64, Error> {
    let mut start: usize = 0;
    let mut end = field.len();
    while start < end && (field[start] == b' ' || field[start] == 0) {
        start += 1;
    }
    while end > start && (field[end - 1] == b' ' || field[end - 1] == 0) {
        end -= 1;
    }
    let mut value: i64 = 0;
    let mut i = start;
    while i < end {
        let c = field[i];
        if c < b'0' || c > b'7' {
            return Err(tar_error(Tar_Error::Invalid_Number));
        }
        if value > i64::MAX >> 3 {
            return Err(tar_error(Tar_Error::Invalid_Number));
        }
        value = (value << 3) | (c - b'0') as i64;
        i += 1;
    }
    return Ok(value);
}

fn parse_number(field: &[u8]) -> Result<i64, Error> {
    if !field.is_empty() && field[0] & 0x80 != 0 {
        match parse_base256(field) {
            Some(v) => return Ok(v),
            None => return Err(tar_error(Tar_Error::Invalid_Number)),
        }
    }
    return parse_octal(field);
}

fn parse_base256(field: &[u8]) -> Option<i64> {
    if field.is_empty() {
        return None;
    }
    let negative = field[0] & 0x40 != 0;
    let fill: u8 = if negative { 0xff } else { 0 };
    let first = (field[0] & 0x7f) | if negative { 0x80 } else { 0 };
    let extra: isize = field.len() as isize - 8;
    let mut bits: u64 = if extra < 0 && negative { u64::MAX } else { 0 };
    let mut i: usize = 0;
    while i < field.len() {
        let c = if i == 0 { first } else { field[i] };
        if (i as isize) < extra {
            if c != fill {
                return None;
            }
            i += 1;
            continue;
        }
        bits = (bits << 8) | c as u64;
        i += 1;
    }
    let value = bits as i64;
    if (value < 0) != negative {
        return None;
    }
    return Some(value);
}

fn parse_decimal(s: &str) -> Option<i64> {
    if s.is_empty() {
        return None;
    }
    let mut value: i64 = 0;
    let bytes = s.as_bytes();
    let mut i: usize = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if c < b'0' || c > b'9' {
            return None;
        }
        if value > (i64::MAX - (c - b'0') as i64) / 10 {
            return None;
        }
        value = value * 10 + (c - b'0') as i64;
        i += 1;
    }
    return Some(value);
}

fn parse_pax_time(s: &str) -> Option<i64> {
    let mut input = s;
    let mut negative = false;
    if input.starts_with('-') {
        negative = true;
        input = &input[1..];
    }
    let mut whole = input;
    let mut fraction = "";
    match input.find('.') {
        Some(i) => {
            whole = &input[..i];
            fraction = &input[i + 1..];
        }
        None => {}
    }
    let seconds_val = match parse_decimal(whole) {
        Some(value) => value,
        None => return None,
    };
    let mut nanoseconds: i64 = 0;
    let mut scale: i64 = 100_000_000;
    let bytes = fraction.as_bytes();
    let mut i: usize = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if c < b'0' || c > b'9' {
            return None;
        }
        nanoseconds += (c - b'0') as i64 * scale;
        scale /= 10;
        i += 1;
    }
    let seconds = if negative { -seconds_val } else { seconds_val };
    let nanos = if negative { -nanoseconds } else { nanoseconds };
    return Some(unix_nanos(seconds, nanos));
}

fn header_format(h: &[u8; BLOCK_SIZE]) -> Header_Format {
    let magic = &h[257..265];
    if magic == b"ustar  \0" {
        return Header_Format::GNU;
    }
    if &magic[..6] == b"ustar\0" {
        if &h[508..512] == b"tar\0" {
            return Header_Format::Star;
        }
        return Header_Format::Ustar;
    }
    return Header_Format::V7;
}

fn field_bytes(b: &[u8]) -> &[u8] {
    let mut i: usize = 0;
    while i < b.len() {
        if b[i] == 0 {
            return &b[..i];
        }
        i += 1;
    }
    return b;
}

fn validate_records(records: &[u8]) -> Result<(), Error> {
    let mut rest = records;
    while !rest.is_empty() && !all_zero(rest) {
        let (key, value, next, ok) = next_record_bytes(rest);
        if !ok {
            return Err(tar_error(Tar_Error::Invalid_Pax_Record));
        }
        rest = next;
        let key_str = String::from_utf8_lossy(key);
        let value_str = String::from_utf8_lossy(value);
        match key_str.as_ref() {
            "path" | "linkpath" | "uname" | "gname" | "GNU.sparse.name" => {
                if value.contains(&0) {
                    return Err(tar_error(Tar_Error::Invalid_Pax_Record));
                }
            }
            "size" | "uid" | "gid" => {
                if !value.is_empty() && parse_decimal(&value_str).is_none() {
                    return Err(tar_error(Tar_Error::Invalid_Pax_Record));
                }
            }
            "mtime" | "atime" | "ctime" => {
                if !value.is_empty() && parse_pax_time(&value_str).is_none() {
                    return Err(tar_error(Tar_Error::Invalid_Pax_Record));
                }
            }
            _ => {}
        }
    }
    return Ok(());
}

fn next_record_bytes<'a>(data: &'a [u8]) -> (&'a [u8], &'a [u8], &'a [u8], bool) {
    let mut length: usize = 0;
    let mut digits: usize = 0;
    while digits < data.len() && data[digits] >= b'0' && data[digits] <= b'9' {
        if length > (usize::MAX - 9) / 10 {
            return (&[], &[], data, false);
        }
        length = length * 10 + (data[digits] - b'0') as usize;
        digits += 1;
        if length > data.len() {
            return (&[], &[], data, false);
        }
    }
    if digits == 0
        || digits >= data.len()
        || data[digits] != b' '
        || length <= digits + 1
        || length > data.len()
    {
        return (&[], &[], data, false);
    }
    let record = &data[..length];
    if record[length - 1] != b'\n' {
        return (&[], &[], data, false);
    }
    let body = &record[digits + 1..length - 1];
    let mut equals: isize = -1;
    let mut i: usize = 0;
    while i < body.len() {
        if body[i] == b'=' {
            equals = i as isize;
            break;
        }
        i += 1;
    }
    if equals < 1 {
        return (&[], &[], data, false);
    }
    let eq = equals as usize;
    return (&body[..eq], &body[eq + 1..], &data[length..], true);
}

/// Splits the first pax record off `records`, advancing past it when valid.
pub fn next_record<'a>(records: &mut &'a [u8]) -> (&'a [u8], &'a [u8], bool) {
    if records.is_empty() || all_zero(records) {
        return (&[], &[], false);
    }
    let (key, value, rest, ok) = next_record_bytes(records);
    if ok {
        *records = rest;
    }
    return (key, value, ok);
}

fn apply_records(
    fi: &mut File_Info,
    size: &mut i64,
    base: &File_Info,
    base_size: i64,
    records: &[u8],
) -> Result<(), Error> {
    let mut rest = records;
    while !rest.is_empty() && !all_zero(rest) {
        let (key, value, next, ok) = next_record_bytes(rest);
        if !ok {
            return Err(tar_error(Tar_Error::Invalid_Pax_Record));
        }
        rest = next;
        let k = String::from_utf8_lossy(key);
        let v = String::from_utf8_lossy(value);
        apply_record(fi, size, base, base_size, &k, &v);
    }
    return Ok(());
}

fn apply_record(
    fi: &mut File_Info,
    size: &mut i64,
    base: &File_Info,
    base_size: i64,
    key: &str,
    value: &str,
) {
    match key {
        "path" => {
            fi.path = if value.is_empty() {
                base.path.clone()
            } else {
                value.to_string()
            };
        }
        "linkpath" => {
            fi.link_target = if value.is_empty() {
                base.link_target.clone()
            } else {
                value.to_string()
            };
        }
        "uname" => {
            fi.user = if value.is_empty() {
                base.user.clone()
            } else {
                value.to_string()
            };
        }
        "gname" => {
            fi.group = if value.is_empty() {
                base.group.clone()
            } else {
                value.to_string()
            };
        }
        "comment" => fi.comment = value.to_string(),
        "size" => {
            *size = base_size;
            if !value.is_empty() {
                if let Some(v) = parse_decimal(value) {
                    *size = v;
                }
            }
        }
        "uid" => {
            fi.uid = base.uid;
            if !value.is_empty() {
                if let Some(v) = parse_decimal(value) {
                    fi.uid = v;
                }
            }
        }
        "gid" => {
            fi.gid = base.gid;
            if !value.is_empty() {
                if let Some(v) = parse_decimal(value) {
                    fi.gid = v;
                }
            }
        }
        "mtime" => {
            fi.modification_time = base.modification_time;
            if !value.is_empty() {
                if let Some(t) = parse_pax_time(value) {
                    fi.modification_time = t;
                }
            }
        }
        "atime" => {
            if let Some(t) = parse_pax_time(value) {
                fi.access_time = t;
            }
        }
        "LIBARCHIVE.creationtime" => {
            if let Some(t) = parse_pax_time(value) {
                fi.creation_time = t;
            }
        }
        _ => {}
    }
    return;
}

fn sparse_number(s: &str) -> Result<i64, Error> {
    match parse_decimal(s) {
        Some(v) => return Ok(v),
        None => return Err(tar_error(Tar_Error::Invalid_Sparse_Map)),
    }
}

/// Iterates to the next member.
pub fn iterate(it: &mut Iterator<'_>) -> (File_Info, i32, bool) {
    if let Some(err) = it.err {
        return (File_Info::default(), -1, false);
    }
    let res = it.reader.next();
    match res {
        Ok((fi, more)) => {
            if !more {
                return (File_Info::default(), -1, false);
            }
            return (fi, it.reader.index, true);
        }
        Err(err) => {
            it.err = Some(err);
            it.err_path.clear();
            it.err_path.extend_from_slice(&it.reader.fail_path);
            return (File_Info::default(), -1, false);
        }
    }
}

/// Returns the iteration error path and error.
pub fn iterator_error(it: &Iterator<'_>) -> (String, Error) {
    let path = String::from_utf8_lossy(&it.err_path).into_owned();
    return match it.err {
        Some(err) => (path, err),
        None => (path, Error::Tar(Tar_Error::None)),
    };
}

/// Returns the current member's header details.
pub fn current_entry<'a>(it: &'a Iterator<'_>) -> Option<&'a Entry> {
    return it.current_entry();
}

/// Extracts the current member to a writer.
pub fn extract_current_to_writer(it: &mut Iterator<'_>, w: &mut dyn Stream) -> Result<(), Error> {
    return it.reader.extract_current_to_writer(w);
}

/// Extracts the current member into a buffer.
pub fn extract_current_to_dynamic(
    it: &mut Iterator<'_>,
    output: &mut Vec<u8>,
) -> Result<(), Error> {
    return it.reader.extract_current_to_dynamic(output);
}

/// Opens the current member as a reader.
pub fn open_current<'a>(it: &'a mut Iterator<'_>) -> Result<Member<'a>, Error> {
    let reader: &'a mut Reader = it.reader;
    return reader.open_current();
}

/// Reads the current member's link target.
pub fn read_link(it: &Iterator<'_>) -> Result<String, Error> {
    if !it.reader.has_current {
        return Err(general_error(General_Error::No_Current_Member));
    }
    return Ok(it.reader.current.link_target.clone());
}
