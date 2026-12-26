//! Minimal stream interfaces matching the `core:io` surface the UUID package uses for writing UUID text.

///
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// No error.
    None = 0,
    /// End of input.
    EOF = 1,
    /// End of input in the middle of a fixed-size read.
    Unexpected_EOF = 2,
    /// A write accepted fewer bytes than requested without an error.
    Short_Write = 3,
    /// A write returned an impossible byte count.
    Invalid_Write = 4,
    /// A buffer was shorter than the operation required.
    Short_Buffer = 5,
    /// A stream repeatedly made no progress.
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

impl Error {
    ///
    pub const Empty: Error = Error::Unsupported;
}

/// A sink for bytes.
pub trait Writer {
    /// Write up to `data.len()` bytes and return `(written, status)`.
    fn write(&mut self, data: &[u8]) -> (usize, Result<(), Error>);
}

// write_full writes all of `buf` to `writer`, retrying partial writes and returning the first error.
pub(crate) fn write_full(writer: &mut dyn Writer, buf: &[u8]) -> Result<(), Error> {
    let mut written: usize = 0;
    while written < buf.len() {
        let result = writer.write(&buf[written..]);
        let n = result.0;
        match result.1 {
            Err(err) => return Err(err),
            Ok(()) => {
                if n == 0 {
                    return Err(Error::Short_Write);
                }
                written += n;
            }
        }
    }
    return Ok(());
}
