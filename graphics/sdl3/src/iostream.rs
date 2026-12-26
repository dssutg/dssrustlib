#![allow(missing_docs)]
//! Safe SDL3 IO stream wrapper.

use crate::error::{get_error, Error};
use std::ffi::CString;
use std::io;
use std::marker::PhantomData;
use std::path::Path;
use std::ptr::NonNull;

/// The status of an IO stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IOStatus {
    Ready,
    Error,
    EOF,
    NotReady,
    ReadOnly,
    WriteOnly,
}

impl TryFrom<crate::sdl3_iostream::IOStatus> for IOStatus {
    type Error = ();
    fn try_from(value: crate::sdl3_iostream::IOStatus) -> Result<IOStatus, ()> {
        return match value {
            crate::sdl3_iostream::IOStatus::READY => Ok(IOStatus::Ready),
            crate::sdl3_iostream::IOStatus::ERROR => Ok(IOStatus::Error),
            crate::sdl3_iostream::IOStatus::EOF => Ok(IOStatus::EOF),
            crate::sdl3_iostream::IOStatus::NOT_READY => Ok(IOStatus::NotReady),
            crate::sdl3_iostream::IOStatus::READONLY => Ok(IOStatus::ReadOnly),
            crate::sdl3_iostream::IOStatus::WRITEONLY => Ok(IOStatus::WriteOnly),
        };
    }
}

impl From<IOStatus> for crate::sdl3_iostream::IOStatus {
    fn from(value: IOStatus) -> crate::sdl3_iostream::IOStatus {
        return match value {
            IOStatus::Ready => crate::sdl3_iostream::IOStatus::READY,
            IOStatus::Error => crate::sdl3_iostream::IOStatus::ERROR,
            IOStatus::EOF => crate::sdl3_iostream::IOStatus::EOF,
            IOStatus::NotReady => crate::sdl3_iostream::IOStatus::NOT_READY,
            IOStatus::ReadOnly => crate::sdl3_iostream::IOStatus::READONLY,
            IOStatus::WriteOnly => crate::sdl3_iostream::IOStatus::WRITEONLY,
        };
    }
}

/// An abstract SDL IO stream.
pub struct IOStream<'a> {
    raw: NonNull<crate::sdl3_iostream::IOStream>,
    buf: Option<Vec<u8>>,
    _marker: PhantomData<&'a ()>,
}

impl<'a> IOStream<'a> {
    /// Returns the raw SDL stream pointer.
    pub fn raw(&self) -> *mut crate::sdl3_iostream::IOStream {
        return self.raw.as_ptr();
    }

    /// Returns the raw SDL stream pointer as a non-null pointer.
    pub fn raw_non_null(&self) -> NonNull<crate::sdl3_iostream::IOStream> {
        return self.raw;
    }

    /// Wraps a raw SDL stream pointer.
    ///
    /// # Safety
    /// `raw` must be a valid SDL_IOStream pointer and ownership is transferred.
    pub unsafe fn from_ll<'b>(raw: *mut crate::sdl3_iostream::IOStream) -> IOStream<'b> {
        return IOStream {
            raw: unsafe { NonNull::new_unchecked(raw) },
            buf: None,
            _marker: PhantomData,
        };
    }

    /// Wraps a raw SDL stream pointer or returns the current SDL error.
    ///
    /// # Safety
    /// `raw` must be null or a valid SDL_IOStream pointer and ownership is transferred.
    pub unsafe fn from_ll_or_error<'b>(
        raw: *mut crate::sdl3_iostream::IOStream,
    ) -> Result<IOStream<'b>, Error> {
        match NonNull::new(raw) {
            Some(ptr) => {
                return Ok(IOStream {
                    raw: ptr,
                    buf: None,
                    _marker: PhantomData,
                });
            }
            None => return Err(get_error()),
        }
    }

    /// Creates an SDL file stream.
    #[doc(alias = "SDL_IOFromFile")]
    pub fn from_file<P: AsRef<Path>>(path: P, mode: &str) -> Result<IOStream<'static>, Error> {
        let path_str = match path.as_ref().to_str() {
            Some(value) => value,
            None => return Err(Error("path is not valid UTF-8".to_owned())),
        };
        let path_c = match CString::new(path_str) {
            Ok(value) => value,
            Err(_) => return Err(Error("path contains a nul byte".to_owned())),
        };
        let mode_c = match CString::new(mode) {
            Ok(value) => value,
            Err(_) => return Err(Error("mode contains a nul byte".to_owned())),
        };
        let raw = unsafe { crate::sdl3_iostream::IOFromFile(path_c.as_ptr(), mode_c.as_ptr()) };
        return unsafe { IOStream::from_ll_or_error(raw) };
    }

    /// Creates a read-only memory stream from a byte slice.
    #[doc(alias = "SDL_IOFromConstMem")]
    pub fn from_bytes(buf: &'a [u8]) -> Result<IOStream<'a>, Error> {
        if buf.is_empty() {
            return Err(Error("buffer must not be empty".to_owned()));
        }
        let raw = unsafe {
            crate::sdl3_iostream::IOFromConstMem(buf.as_ptr() as *mut crate::c_void, buf.len())
        };
        return unsafe { IOStream::from_ll_or_error(raw) };
    }

    /// Creates a read-only memory stream that owns a vector of bytes.
    pub fn from_vec(buf: Vec<u8>) -> Result<IOStream<'static>, Error> {
        if buf.is_empty() {
            return Err(Error("buffer must not be empty".to_owned()));
        }
        let raw = unsafe {
            crate::sdl3_iostream::IOFromConstMem(buf.as_ptr() as *mut crate::c_void, buf.len())
        };
        match NonNull::new(raw) {
            Some(ptr) => {
                return Ok(IOStream {
                    raw: ptr,
                    buf: Some(buf),
                    _marker: PhantomData,
                });
            }
            None => return Err(get_error()),
        }
    }

    /// Reads a `Read` object into a buffer and returns a memory stream.
    pub fn from_read<T>(r: &mut T, buffer: &'a mut Vec<u8>) -> Result<IOStream<'a>, Error>
    where
        T: io::Read + Sized,
    {
        match r.read_to_end(buffer) {
            Ok(_size) => {}
            Err(error) => {
                return Err(Error(format!("IO error: {error}")));
            }
        }
        return IOStream::from_bytes(buffer.as_slice());
    }

    /// Creates a read-write memory stream from a mutable byte slice.
    #[doc(alias = "SDL_IOFromMem")]
    pub fn from_bytes_mut(buf: &'a mut [u8]) -> Result<IOStream<'a>, Error> {
        if buf.is_empty() {
            return Err(Error("buffer must not be empty".to_owned()));
        }
        let raw = unsafe {
            crate::sdl3_iostream::IOFromMem(buf.as_mut_ptr() as *mut crate::c_void, buf.len())
        };
        return unsafe { IOStream::from_ll_or_error(raw) };
    }

    /// Returns the stream size in bytes when known.
    pub fn len(&self) -> Option<usize> {
        let result = unsafe { crate::sdl3_iostream::GetIOSize(self.raw()) };
        if result < 0 {
            return None;
        }
        return Some(result as usize);
    }

    /// Returns whether the stream is empty when its length is known.
    pub fn is_empty(&self) -> Option<bool> {
        match self.len() {
            Some(length) => return Some(length == 0),
            None => return None,
        }
    }

    /// Returns the stream status.
    pub fn status(&self) -> IOStatus {
        let raw = unsafe { crate::sdl3_iostream::GetIOStatus(self.raw()) };
        return match IOStatus::try_from(raw) {
            Ok(status) => status,
            Err(_) => panic!("SDL_GetIOStatus returned an invalid status"),
        };
    }
}

impl Drop for IOStream<'_> {
    fn drop(&mut self) {
        let ok = unsafe { crate::sdl3_iostream::CloseIO(self.raw.as_ptr()) };
        if !ok {
            let error = get_error();
            if !error.is_empty() {
                panic!("{}", error);
            }
        }
        return;
    }
}

impl io::Read for IOStream<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let ret = unsafe {
            crate::sdl3_iostream::ReadIO(
                self.raw(),
                buf.as_mut_ptr() as *mut crate::c_void,
                buf.len(),
            )
        };
        return Ok(ret);
    }
}

impl io::Write for IOStream<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let ret = unsafe {
            crate::sdl3_iostream::WriteIO(self.raw(), buf.as_ptr() as *mut crate::c_void, buf.len())
        };
        if ret != buf.len() && self.status() == IOStatus::Error {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                get_error().to_string(),
            ));
        }
        return Ok(ret);
    }

    fn flush(&mut self) -> io::Result<()> {
        let ret = unsafe { crate::sdl3_iostream::FlushIO(self.raw()) };
        if !ret {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                get_error().to_string(),
            ));
        }
        return Ok(());
    }
}

impl io::Seek for IOStream<'_> {
    fn seek(&mut self, pos: io::SeekFrom) -> io::Result<u64> {
        let (whence, offset) = match pos {
            io::SeekFrom::Start(value) => (crate::sdl3_iostream::IO_SEEK_SET, value as i64),
            io::SeekFrom::End(value) => (crate::sdl3_iostream::IO_SEEK_END, value),
            io::SeekFrom::Current(value) => (crate::sdl3_iostream::IO_SEEK_CUR, value),
        };
        let ret = unsafe { crate::sdl3_iostream::SeekIO(self.raw(), offset, whence) };
        if ret == -1 {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                get_error().to_string(),
            ));
        }
        return Ok(ret as u64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn io_status_conversions() {
        assert_eq!(
            IOStatus::try_from(crate::sdl3_iostream::IOStatus::READY),
            Ok(IOStatus::Ready),
            "ready status"
        );
        assert_eq!(
            IOStatus::try_from(crate::sdl3_iostream::IOStatus::EOF),
            Ok(IOStatus::EOF),
            "eof status"
        );
        assert_eq!(
            crate::sdl3_iostream::IOStatus::from(IOStatus::WriteOnly),
            crate::sdl3_iostream::IOStatus::WRITEONLY,
            "write only conversion"
        );
    }
}
