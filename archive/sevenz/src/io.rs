//! Byte-stream boundary traits and helpers used by the sevenz reader/writer.
//! All methods have defaults returning `Unsupported` (or `Ok(())` for flush) so a stream implements only what it supports.

use std::cell::RefCell;
use std::rc::Rc;

use crate::common::Io_Error;

/// Where a seek starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seek_From {
    /// From the beginning of the stream.
    Start,
    /// From the current position.
    Current,
    /// From the end of the stream.
    End,
}

/// A readable, writable or seekable byte stream.
pub trait Stream {
    /// Reads up to `buf.len()` bytes; `EOF` marks the end of input, while `Ok(0)` means a call that made no progress.
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Io_Error> {
        let _ = buf;
        return Err(Io_Error::Unsupported);
    }

    /// Writes up to `data.len()` bytes and returns the bytes accepted.
    fn write(&mut self, data: &[u8]) -> Result<usize, Io_Error> {
        let _ = data;
        return Err(Io_Error::Unsupported);
    }

    /// Moves the stream cursor and returns the new absolute position.
    fn seek(&mut self, offset: i64, whence: Seek_From) -> Result<i64, Io_Error> {
        let _ = offset;
        let _ = whence;
        return Err(Io_Error::Unsupported);
    }

    /// Returns the total stream length.
    fn size(&mut self) -> Result<i64, Io_Error> {
        return Err(Io_Error::Unsupported);
    }

    /// Flushes buffered output.
    fn flush(&mut self) -> Result<(), Io_Error> {
        return Ok(());
    }

    /// Truncates or extends the stream to `length` bytes.
    fn truncate(&mut self, length: i64) -> Result<(), Io_Error> {
        let _ = length;
        return Err(Io_Error::Unsupported);
    }

    /// Reads at an absolute offset without disturbing the stream position.
    /// The default implementation saves the position with a seek, reads, and restores it; streams without seek support return `Unsupported`.
    fn read_at(&mut self, buf: &mut [u8], offset: i64) -> Result<usize, Io_Error> {
        let saved = match self.seek(0, Seek_From::Current) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        match self.seek(offset, Seek_From::Start) {
            Ok(_) => {}
            Err(err) => {
                let _ = self.seek(saved, Seek_From::Start);
                return Err(err);
            }
        }
        let mut done: usize = 0;
        let mut status: Result<usize, Io_Error> = Ok(0);
        while done < buf.len() {
            match self.read(&mut buf[done..]) {
                Ok(0) => {
                    break;
                }
                Ok(n) => {
                    done += n;
                }
                Err(err) => {
                    if done == 0 {
                        status = Err(err);
                    }
                    break;
                }
            }
        }
        let _ = self.seek(saved, Seek_From::Start);
        if done > 0 {
            return Ok(done);
        }
        return status;
    }
}

/// A cloned handle to one shared stream, used where a reader and writer both need the same archive file (updates).
#[derive(Clone)]
pub struct Shared_Stream {
    inner: Rc<RefCell<Box<dyn Stream>>>,
}

impl Shared_Stream {
    /// Wraps a trait-object stream in a shared handle.
    pub fn new(stream: Box<dyn Stream>) -> Shared_Stream {
        return Shared_Stream {
            inner: Rc::new(RefCell::new(stream)),
        };
    }

    /// Returns a new handle to the same underlying stream.
    pub fn clone_handle(&self) -> Shared_Stream {
        return Shared_Stream {
            inner: Rc::clone(&self.inner),
        };
    }
}

impl Stream for Shared_Stream {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Io_Error> {
        let mut inner = self.inner.borrow_mut();
        return inner.read(buf);
    }

    fn write(&mut self, data: &[u8]) -> Result<usize, Io_Error> {
        let mut inner = self.inner.borrow_mut();
        return inner.write(data);
    }

    fn seek(&mut self, offset: i64, whence: Seek_From) -> Result<i64, Io_Error> {
        let mut inner = self.inner.borrow_mut();
        return inner.seek(offset, whence);
    }

    fn size(&mut self) -> Result<i64, Io_Error> {
        let mut inner = self.inner.borrow_mut();
        return inner.size();
    }

    fn flush(&mut self) -> Result<(), Io_Error> {
        let mut inner = self.inner.borrow_mut();
        return inner.flush();
    }

    fn truncate(&mut self, length: i64) -> Result<(), Io_Error> {
        let mut inner = self.inner.borrow_mut();
        return inner.truncate(length);
    }

    fn read_at(&mut self, buf: &mut [u8], offset: i64) -> Result<usize, Io_Error> {
        let mut inner = self.inner.borrow_mut();
        return inner.read_at(buf, offset);
    }
}

/// Writes all of `data`, treating a zero write as `Short_Write`.
pub fn write_full(stream: &mut dyn Stream, data: &[u8]) -> Result<usize, Io_Error> {
    let mut done: usize = 0;
    while done < data.len() {
        let rest = &data[done..];
        let n = match stream.write(rest) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if n == 0 {
            return Err(Io_Error::Short_Write);
        }
        if n > rest.len() {
            return Err(Io_Error::Unknown);
        }
        done += n;
    }
    return Ok(done);
}

/// Reads at `offset` until `buf` is full.
/// If the stream does not implement `read_at`, it falls back to a seek/read/restore sequence.
pub fn read_full_at(stream: &mut dyn Stream, buf: &mut [u8], offset: i64) -> Result<(), Io_Error> {
    let mut done: usize = 0;
    let mut stalls: u32 = 0;
    while done < buf.len() {
        match stream.read_at(&mut buf[done..], offset + done as i64) {
            Ok(0) => {
                stalls += 1;
                if stalls > 100 {
                    return Err(Io_Error::No_Progress);
                }
            }
            Ok(n) => {
                if n > buf.len() - done {
                    return Err(Io_Error::Unknown);
                }
                stalls = 0;
                done += n;
            }
            Err(Io_Error::Unsupported) => {
                return read_full_at_via_seek(stream, buf, offset);
            }
            Err(err) => {
                if done == 0 {
                    return Err(err);
                }
                return Err(Io_Error::Unexpected_EOF);
            }
        }
    }
    return Ok(());
}

fn read_full_at_via_seek(
    stream: &mut dyn Stream,
    buf: &mut [u8],
    offset: i64,
) -> Result<(), Io_Error> {
    let saved = match stream.seek(0, Seek_From::Current) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    if stream.seek(offset, Seek_From::Start).is_err() {
        let _ = stream.seek(saved, Seek_From::Start);
        return Err(Io_Error::Unsupported);
    }
    let mut done: usize = 0;
    let mut stalls: u32 = 0;
    let mut failure: Option<Io_Error> = None;
    while done < buf.len() {
        match stream.read(&mut buf[done..]) {
            Ok(0) => {
                stalls += 1;
                if stalls > 100 {
                    failure = Some(Io_Error::No_Progress);
                    break;
                }
            }
            Ok(n) => {
                if n > buf.len() - done {
                    failure = Some(Io_Error::Unknown);
                    break;
                }
                stalls = 0;
                done += n;
            }
            Err(Io_Error::EOF) => {
                if done == 0 {
                    failure = Some(Io_Error::EOF);
                } else {
                    failure = Some(Io_Error::Unexpected_EOF);
                }
                break;
            }
            Err(err) => {
                failure = Some(err);
                break;
            }
        }
    }
    let _ = stream.seek(saved, Seek_From::Start);
    if failure.is_some() {
        return Err(failure.unwrap());
    }
    return Ok(());
}

/// Reads sequentially until `buf` is full.
/// Returns `EOF` if the first call sees the end and `Unexpected_EOF` when the stream ends partway through the request.
pub fn read_full(stream: &mut dyn Stream, buf: &mut [u8]) -> Result<(), Io_Error> {
    let mut done: usize = 0;
    let mut stalls: u32 = 0;
    while done < buf.len() {
        match stream.read(&mut buf[done..]) {
            Ok(0) => {
                stalls += 1;
                if stalls > 100 {
                    return Err(Io_Error::No_Progress);
                }
            }
            Ok(n) => {
                if n > buf.len() - done {
                    return Err(Io_Error::Unknown);
                }
                stalls = 0;
                done += n;
            }
            Err(Io_Error::EOF) => {
                if done == 0 {
                    return Err(Io_Error::EOF);
                }
                return Err(Io_Error::Unexpected_EOF);
            }
            Err(err) => return Err(err),
        }
    }
    return Ok(());
}
