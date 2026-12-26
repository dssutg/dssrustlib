//! The two traits are boundary abstractions: the library never cares what concrete source or sink sits behind them.

/// The error codes returned by stream operations.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// No error.
    None = 0,
    /// The stream ended and no more input is available.
    EOF = 1,
    /// End of input in the middle of a fixed-size read.
    Unexpected_EOF = 2,
    /// A write accepted fewer bytes than requested without an error.
    Short_Write = 3,
    /// A write reported an impossible byte count.
    Invalid_Write = 4,
    /// A buffer was shorter than the operation required.
    Short_Buffer = 5,
    /// A stream repeatedly returned no bytes and no error.
    No_Progress = 6,
    /// An invalid seek origin was supplied.
    Invalid_Whence = 7,
    /// An invalid seek offset was supplied.
    Invalid_Offset = 8,
    /// An invalid unread operation was requested.
    Invalid_Unread = 9,
    /// A read reported a negative count.
    Negative_Read = 10,
    /// A write reported a negative count.
    Negative_Write = 11,
    /// A count was negative.
    Negative_Count = 12,
    /// A fixed buffer was full.
    Buffer_Full = 13,
    /// An unclassified error occurred.
    Unknown = 14,
    /// The stream does not expose a size.
    No_Size = 15,
    /// Permission was denied.
    Permission_Denied = 16,
    /// The stream is closed.
    Closed = 17,
    /// The operation is not supported by this stream.
    Unsupported = -1,
}

/// Seek origin values, matching `io.Seek_From`.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seek_From {
    /// Seek relative to the start of the stream.
    Start = 0,
    /// Seek relative to the current position.
    Current = 1,
    /// Seek relative to the end of the stream.
    End = 2,
}

/// A source of bytes.
/// `read` returns `(n, status)`; when both `n > 0` and an error are returned the bytes are valid and the error takes effect on the next call.
pub trait Reader {
    /// Read up to `buf.len()` bytes into `buf`.
    fn read(&mut self, buf: &mut [u8]) -> (usize, Result<(), Error>);
    /// Move the stream cursor. Unsupported streams return `Unsupported`.
    fn seek(&mut self, offset: i64, whence: Seek_From) -> Result<i64, Error>;
    /// Return the total stream length. Unsupported streams return `Unsupported`.
    fn size(&mut self) -> Result<i64, Error>;
}

/// A sink for bytes.
pub trait Writer {
    /// Write up to `data.len()` bytes and return how many were consumed.
    fn write(&mut self, data: &[u8]) -> (usize, Result<(), Error>);
}

/// Reads until `min` bytes are in `buf`, returning the count and status.
/// `.Short_Buffer` is returned when `buf.len() < min`; `.Unexpected_EOF` is returned when EOF arrives after some but fewer than `min` bytes.
pub fn read_at_least(
    reader: &mut dyn Reader,
    buf: &mut [u8],
    min: usize,
) -> (usize, Result<(), Error>) {
    if buf.len() < min {
        return (0, Err(Error::Short_Buffer));
    }
    let mut n: usize = 0;
    let mut status: Result<(), Error> = Ok(());
    let mut stalled: u32 = 0;
    while n < min {
        match status {
            Ok(()) => {}
            Err(_) => {
                break;
            }
        }
        let got;
        let read_status;
        {
            let slice = &mut buf[n..];
            let result = reader.read(slice);
            got = result.0;
            read_status = result.1;
        }
        n += got;
        match read_status {
            Ok(()) => {
                if got == 0 {
                    stalled += 1;
                    if stalled > 100 {
                        status = Err(Error::No_Progress);
                    }
                } else {
                    stalled = 0;
                }
            }
            Err(err) => {
                status = Err(err);
            }
        }
    }
    if n >= min {
        status = Ok(());
    } else {
        match status {
            Err(Error::EOF) => {
                if n > 0 {
                    status = Err(Error::Unexpected_EOF);
                }
            }
            _ => {}
        }
    }
    return (n, status);
}

/// Reads exactly `buf.len()` bytes, or reports the first error.
pub fn read_full(reader: &mut dyn Reader, buf: &mut [u8]) -> (usize, Result<(), Error>) {
    let result = read_at_least(reader, buf, buf.len());
    return result;
}

/// Writes until `min` bytes of `buf` are accepted.
pub fn write_at_least(
    writer: &mut dyn Writer,
    buf: &[u8],
    min: usize,
) -> (usize, Result<(), Error>) {
    if buf.len() < min {
        return (0, Err(Error::Short_Buffer));
    }
    let mut n: usize = 0;
    let mut status: Result<(), Error> = Ok(());
    while n < min {
        match status {
            Ok(()) => {}
            Err(_) => {
                break;
            }
        }
        let got;
        let write_status;
        {
            let slice = &buf[n..];
            let result = writer.write(slice);
            got = result.0;
            write_status = result.1;
        }
        n += got;
        match write_status {
            Ok(()) => {
                if got == 0 {
                    status = Err(Error::Short_Write);
                }
            }
            Err(err) => {
                status = Err(err);
            }
        }
    }
    return (n, status);
}

/// Writes all of `buf`, or reports the first error.
pub fn write_full(writer: &mut dyn Writer, buf: &[u8]) -> (usize, Result<(), Error>) {
    let result = write_at_least(writer, buf, buf.len());
    return result;
}
