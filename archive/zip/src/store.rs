//! Backing storage for a zip reader: immutable bytes or a seekable stream.

use crate::error::{zip_error, Error, Io_Error, Zip_Error};
use crate::io::{Seek_From, Stream, Stream_Mode};
use std::sync::Mutex;

/// The archive's bytes, either in memory or behind a stream.
pub(crate) struct Store {
    data: Option<Vec<u8>>,
    stream: Mutex<Option<Box<dyn Stream>>>,
    pub size: i64,
    pub memory: bool,
}

impl Store {
    /// Builds a memory store from borrowed bytes.
    pub fn from_slice(data: &[u8]) -> Store {
        return Store {
            data: Some(data.to_vec()),
            stream: Mutex::new(None),
            size: data.len() as i64,
            memory: true,
        };
    }

    /// Builds a memory store taking ownership of bytes.
    pub fn from_vec(data: Vec<u8>) -> Store {
        let size = data.len() as i64;
        return Store {
            data: Some(data),
            stream: Mutex::new(None),
            size,
            memory: true,
        };
    }

    /// Builds a stream store with a known total size.
    pub fn from_stream(stream: Box<dyn Stream>, size: i64) -> Store {
        return Store {
            data: None,
            stream: Mutex::new(Some(stream)),
            size,
            memory: false,
        };
    }

    /// Returns the in-memory bytes, if any.
    pub fn bytes(&self) -> Option<&[u8]> {
        return match &self.data {
            Some(data) => Some(data.as_slice()),
            None => None,
        };
    }

    /// Reads exactly `p.len()` bytes at `offset`, mapping EOF to Truncated.
    pub fn read(&self, p: &mut [u8], offset: i64) -> Result<(), Error> {
        if offset < 0 || offset > self.size || p.len() as i64 > self.size - offset {
            return Err(zip_error(Zip_Error::Truncated));
        }
        if p.is_empty() {
            return Ok(());
        }
        if self.memory {
            match &self.data {
                Some(data) => {
                    let start = offset as usize;
                    p.copy_from_slice(&data[start..start + p.len()]);
                    return Ok(());
                }
                None => return Err(zip_error(Zip_Error::Truncated)),
            }
        }
        return self.stream_read_full(p, offset);
    }

    fn stream_read_full(&self, p: &mut [u8], offset: i64) -> Result<(), Error> {
        let mut guard = match self.stream.lock() {
            Ok(g) => g,
            Err(_) => return Err(Error::Io(Io_Error::Unknown)),
        };
        let stream = match guard.as_mut() {
            Some(s) => s,
            None => return Err(zip_error(Zip_Error::Truncated)),
        };
        let has_read_at = stream.query().contains(Stream_Mode::Read_At);
        if has_read_at {
            let mut done: usize = 0;
            let mut stalls: u32 = 0;
            while done < p.len() {
                let result = stream.read_at(&mut p[done..], offset + done as i64);
                let n = result.0;
                let err = result.1;
                if n > p.len() - done {
                    return Err(Error::Io(Io_Error::Unknown));
                }
                if n > 0 {
                    done += n;
                    stalls = 0;
                }
                match err {
                    Io_Error::None => {
                        if n == 0 {
                            stalls += 1;
                            if stalls > 100 {
                                return Err(Error::Io(Io_Error::No_Progress));
                            }
                        }
                    }
                    Io_Error::EOF | Io_Error::Unexpected_EOF => {
                        return Err(zip_error(Zip_Error::Truncated));
                    }
                    Io_Error::Unsupported => break,
                    other => return Err(Error::Io(other)),
                }
            }
            if done == p.len() {
                return Ok(());
            }
            // Fall back to seek + read for the remaining bytes.
            return self.stream_seek_read(stream, &mut p[done..], offset + done as i64);
        }
        let modes = stream.query();
        if !modes.contains(Stream_Mode::Seek) || !modes.contains(Stream_Mode::Read) {
            return Err(Error::Io(Io_Error::Unsupported));
        }
        return self.stream_seek_read(stream, p, offset);
    }

    fn stream_seek_read(
        &self,
        stream: &mut Box<dyn Stream>,
        p: &mut [u8],
        offset: i64,
    ) -> Result<(), Error> {
        let seek_result = stream.seek(offset, Seek_From::Start);
        if seek_result.1 != Io_Error::None {
            return Err(Error::Io(seek_result.1));
        }
        let mut done: usize = 0;
        let mut stalls: u32 = 0;
        while done < p.len() {
            let result = stream.read(&mut p[done..]);
            let n = result.0;
            let err = result.1;
            if n > p.len() - done {
                return Err(Error::Io(Io_Error::Unknown));
            }
            if n > 0 {
                done += n;
                stalls = 0;
            }
            match err {
                Io_Error::None => {
                    if n == 0 {
                        stalls += 1;
                        if stalls > 100 {
                            return Err(Error::Io(Io_Error::No_Progress));
                        }
                    }
                }
                Io_Error::EOF | Io_Error::Unexpected_EOF => {
                    return Err(zip_error(Zip_Error::Truncated));
                }
                other => return Err(Error::Io(other)),
            }
        }
        return Ok(());
    }
}
