//! A single trait describes readable, writable and seekable streams, with default implementations reporting `Unsupported` for capabilities a stream does not offer.

use crate::error::Io_Error;

/// Seek origin for [`Stream::seek`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seek_From {
    /// From the start of the stream.
    Start,
    /// From the current position.
    Current,
    /// From the end of the stream.
    End,
}

/// A stream capability or operation bit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Stream_Mode {
    /// Read sequentially.
    Read = 1,
    /// Write sequentially.
    Write = 2,
    /// Read at an absolute offset.
    Read_At = 4,
    /// Seek.
    Seek = 8,
    /// Report total size.
    Size = 16,
    /// Flush buffered output.
    Flush = 32,
    /// Close the stream.
    Close = 64,
    /// Destroy the stream.
    Destroy = 128,
    /// Query capabilities.
    Query = 256,
}

/// A set of [`Stream_Mode`] capabilities.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stream_Mode_Set(pub u32);

impl Stream_Mode_Set {
    /// Creates an empty capability set.
    pub fn empty() -> Stream_Mode_Set {
        return Stream_Mode_Set(0);
    }

    /// Adds a mode to the set.
    pub fn insert(&mut self, mode: Stream_Mode) {
        self.0 |= mode as u32;
        return;
    }

    /// Reports whether the set includes a mode.
    pub fn contains(&self, mode: Stream_Mode) -> bool {
        return self.0 & (mode as u32) != 0;
    }
}

/// A readable, writable and seekable byte stream boundary.
/// The default implementations return `Unsupported` / no bytes, so a mock only overrides the operations it supports and advertises them in `query`.
pub trait Stream {
    /// Queries which operations the stream supports.
    fn query(&mut self) -> Stream_Mode_Set {
        return Stream_Mode_Set::empty();
    }

    /// Reads up to `p.len()` bytes.
    fn read(&mut self, _p: &mut [u8]) -> (usize, Io_Error) {
        return (0, Io_Error::Unsupported);
    }

    /// Writes up to `p.len()` bytes.
    fn write(&mut self, _p: &[u8]) -> (usize, Io_Error) {
        return (0, Io_Error::Unsupported);
    }

    /// Reads up to `p.len()` bytes starting at absolute `offset`.
    fn read_at(&mut self, _p: &mut [u8], _offset: i64) -> (usize, Io_Error) {
        return (0, Io_Error::Unsupported);
    }

    /// Moves the stream cursor.
    fn seek(&mut self, _offset: i64, _whence: Seek_From) -> (i64, Io_Error) {
        return (0, Io_Error::Unsupported);
    }

    /// Returns the stream's total size.
    fn size(&mut self) -> (i64, Io_Error) {
        return (0, Io_Error::Unsupported);
    }

    /// Flushes buffered output.
    fn flush(&mut self) -> Io_Error {
        return Io_Error::None;
    }

    /// Closes the stream.
    fn close(&mut self) -> Io_Error {
        return Io_Error::None;
    }
}

/// A seekable stream over a borrowed or owned byte slice.
pub struct Slice_Stream<'a> {
    /// The bytes exposed by the stream.
    pub data: &'a [u8],
    /// The current read cursor.
    pub position: i64,
}

impl<'a> Slice_Stream<'a> {
    /// Creates a slice stream positioned at the start.
    pub fn new(data: &'a [u8]) -> Slice_Stream<'a> {
        return Slice_Stream { data, position: 0 };
    }
}

impl<'a> Stream for Slice_Stream<'a> {
    fn query(&mut self) -> Stream_Mode_Set {
        let mut set = Stream_Mode_Set::empty();
        set.insert(Stream_Mode::Read);
        set.insert(Stream_Mode::Read_At);
        set.insert(Stream_Mode::Seek);
        set.insert(Stream_Mode::Size);
        set.insert(Stream_Mode::Query);
        return set;
    }

    fn read(&mut self, p: &mut [u8]) -> (usize, Io_Error) {
        if p.is_empty() {
            return (0, Io_Error::None);
        }
        if self.position < 0 || self.position as usize >= self.data.len() {
            return (0, Io_Error::EOF);
        }
        let start = self.position as usize;
        let mut n = p.len();
        if n > self.data.len() - start {
            n = self.data.len() - start;
        }
        p[..n].copy_from_slice(&self.data[start..start + n]);
        self.position += n as i64;
        return (n, Io_Error::None);
    }

    fn read_at(&mut self, p: &mut [u8], offset: i64) -> (usize, Io_Error) {
        if offset < 0 {
            return (0, Io_Error::Invalid_Offset);
        }
        if p.is_empty() {
            return (0, Io_Error::None);
        }
        if offset as usize >= self.data.len() {
            return (0, Io_Error::EOF);
        }
        let start = offset as usize;
        let mut n = p.len();
        if n > self.data.len() - start {
            n = self.data.len() - start;
        }
        p[..n].copy_from_slice(&self.data[start..start + n]);
        return (n, Io_Error::None);
    }

    fn seek(&mut self, offset: i64, whence: Seek_From) -> (i64, Io_Error) {
        let base = match whence {
            Seek_From::Start => 0,
            Seek_From::Current => self.position,
            Seek_From::End => self.data.len() as i64,
        };
        let target = base + offset;
        if target < 0 {
            return (0, Io_Error::Invalid_Offset);
        }
        self.position = target;
        return (target, Io_Error::None);
    }

    fn size(&mut self) -> (i64, Io_Error) {
        return (self.data.len() as i64, Io_Error::None);
    }
}

/// Growable in-memory writable stream, useful for tests and one-shot writers.
#[derive(Default)]
pub struct Vec_Stream {
    /// Bytes written so far.
    pub data: Vec<u8>,
    /// Current write cursor.
    pub position: usize,
}

impl Vec_Stream {
    /// Creates an empty writable stream.
    pub fn new() -> Vec_Stream {
        return Vec_Stream {
            data: Vec::new(),
            position: 0,
        };
    }
}

impl Stream for Vec_Stream {
    fn query(&mut self) -> Stream_Mode_Set {
        let mut set = Stream_Mode_Set::empty();
        set.insert(Stream_Mode::Read);
        set.insert(Stream_Mode::Read_At);
        set.insert(Stream_Mode::Write);
        set.insert(Stream_Mode::Seek);
        set.insert(Stream_Mode::Size);
        set.insert(Stream_Mode::Flush);
        set.insert(Stream_Mode::Query);
        return set;
    }

    fn read(&mut self, p: &mut [u8]) -> (usize, Io_Error) {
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

    fn read_at(&mut self, p: &mut [u8], offset: i64) -> (usize, Io_Error) {
        if offset < 0 {
            return (0, Io_Error::Invalid_Offset);
        }
        let start = offset as usize;
        if start >= self.data.len() {
            return (0, Io_Error::EOF);
        }
        let mut n = p.len();
        if n > self.data.len() - start {
            n = self.data.len() - start;
        }
        p[..n].copy_from_slice(&self.data[start..start + n]);
        return (n, Io_Error::None);
    }

    fn write(&mut self, p: &[u8]) -> (usize, Io_Error) {
        let end = self.position + p.len();
        if end > self.data.len() {
            self.data.resize(end, 0);
        }
        self.data[self.position..end].copy_from_slice(p);
        self.position = end;
        return (p.len(), Io_Error::None);
    }

    fn seek(&mut self, offset: i64, whence: Seek_From) -> (i64, Io_Error) {
        let base = match whence {
            Seek_From::Start => 0,
            Seek_From::Current => self.position as i64,
            Seek_From::End => self.data.len() as i64,
        };
        let target = base + offset;
        if target < 0 {
            return (0, Io_Error::Invalid_Offset);
        }
        self.position = target as usize;
        return (target, Io_Error::None);
    }

    fn size(&mut self) -> (i64, Io_Error) {
        return (self.data.len() as i64, Io_Error::None);
    }
}

/// Writes every byte of `p`, returning the first stream error.
pub fn write_full<S: Stream + ?Sized>(s: &mut S, p: &[u8]) -> Result<(), Io_Error> {
    let mut done: usize = 0;
    let mut stalls: u32 = 0;
    while done < p.len() {
        let result = s.write(&p[done..]);
        let n = result.0;
        let err = result.1;
        if n > p.len() - done {
            return Err(Io_Error::Unknown);
        }
        done += n;
        if err != Io_Error::None {
            return Err(err);
        }
        if n == 0 {
            stalls += 1;
            if stalls > 100 {
                return Err(Io_Error::No_Progress);
            }
        } else {
            stalls = 0;
        }
    }
    return Ok(());
}

/// Reads up to `p.len()` bytes, retrying zero-length stalls.
pub fn read_some<S: Stream + ?Sized>(s: &mut S, p: &mut [u8]) -> (usize, Io_Error) {
    let mut stalls: u32 = 0;
    loop {
        let result = s.read(p);
        let n = result.0;
        let err = result.1;
        if n > 0 || err != Io_Error::None {
            return (n, err);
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
