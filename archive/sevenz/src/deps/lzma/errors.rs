//! Error types for the LZMA, LZMA2 and lzip codecs.
//! This crate is standalone, so it defines the same error enums and a small `Error` wrapper that plays the union's role.

/// I/O errors that the codec can pass through or synthesise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Io_Error {
    /// The input ended at a clean boundary.
    EOF,
    /// The input ended in the middle of a structure.
    Unexpected_EOF,
    /// The input had fewer bytes than requested.
    Short_Buffer,
    /// A stream has no backing buffer large enough for the request.
    Buffer_Full,
    /// The destination accepted fewer bytes than requested.
    Short_Write,
    /// The stream has already been closed.
    Closed,
    /// Repeated reads returned no progress.
    No_Progress,
    /// The stream does not support the operation.
    Unsupported,
    /// A seek target was outside the stream.
    Invalid_Offset,
    /// The stream denied permission for the operation.
    Permission_Denied,
    /// Any other stream failure.
    Unknown,
}

///
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum General_Error {
    /// No error.
    None = 0,
    /// A referenced file was not found.
    File_Not_Found,
    /// A file could not be opened.
    Cannot_Open_File,
    /// A file was shorter than its framing requires.
    File_Too_Short,
    /// The input ended early.
    Stream_Too_Short,
    /// The output would exceed `max_output_size` or the caller's slice.
    Output_Too_Short,
    /// The output's size differs from the expected or declared size.
    Size_Mismatch,
    /// An unknown compression method or model was named.
    Unknown_Compression_Method,
    /// A checksum did not match.
    Checksum_Failed,
    /// An argument or option field is out of range or conflicting.
    Incompatible_Options,
    /// The requested operation is not implemented.
    Unimplemented,
    /// The progress callback requested cancellation.
    Canceled,
    /// An allocation failed.
    Allocation_Failed,
    /// Working memory would exceed `max_memory`, or a caller buffer is too small.
    Memory_Limit_Exceeded,
}

/// Errors specific to LZMA and LZMA2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LZMA_Error {
    /// No error.
    None = 0,
    /// The properties bytes are out of range or invalid.
    Invalid_Properties,
    /// A header is malformed.
    Invalid_Header,
    /// The range coder has an invalid initial code or trailing state.
    Corrupt_Range_Coder,
    /// A match points before the start of the dictionary.
    Invalid_Distance,
    /// An LZMA2 chunk control or length is invalid.
    Invalid_Chunk,
    /// The input is too large to compress.
    Input_Too_Large,
}

/// Errors specific to the lzip container.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LZIP_Error {
    /// No error.
    None = 0,
    /// The `LZIP` magic bytes did not match.
    Invalid_Magic,
    /// The version byte is not supported.
    Unsupported_Version,
    /// The coded dictionary size is out of range.
    Invalid_Dictionary_Size,
    /// A flush marker appeared where only the end-of-stream marker is allowed.
    Invalid_Marker,
    /// An empty member appeared in a file with more than one member.
    Empty_Member,
    /// The member data CRC32 did not match.
    Data_CRC_Invalid,
    /// The member data size did not match.
    Data_Size_Invalid,
    /// The member size did not match.
    Member_Size_Invalid,
}

/// Any error this package returns.
/// Cross-type equality lets tests and callers compare against a single error enum without wrapping it in `Error::General` first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// A general compression error.
    General(General_Error),
    /// An LZMA-specific error.
    LZMA(LZMA_Error),
    /// An lzip-specific error.
    LZIP(LZIP_Error),
    /// An I/O error.
    Io(Io_Error),
}

impl PartialEq<General_Error> for Error {
    fn eq(&self, other: &General_Error) -> bool {
        match self {
            Error::General(inner) => return inner == other,
            Error::LZMA(_) => return false,
            Error::LZIP(_) => return false,
            Error::Io(_) => return false,
        }
    }
}

impl PartialEq<LZMA_Error> for Error {
    fn eq(&self, other: &LZMA_Error) -> bool {
        match self {
            Error::General(_) => return false,
            Error::LZMA(inner) => return inner == other,
            Error::LZIP(_) => return false,
            Error::Io(_) => return false,
        }
    }
}

impl PartialEq<LZIP_Error> for Error {
    fn eq(&self, other: &LZIP_Error) -> bool {
        match self {
            Error::General(_) => return false,
            Error::LZMA(_) => return false,
            Error::LZIP(inner) => return inner == other,
            Error::Io(_) => return false,
        }
    }
}

impl PartialEq<Io_Error> for Error {
    fn eq(&self, other: &Io_Error) -> bool {
        match self {
            Error::General(_) => return false,
            Error::LZMA(_) => return false,
            Error::LZIP(_) => return false,
            Error::Io(inner) => return inner == other,
        }
    }
}

/// Converts a general error into the package error type.
pub fn general_error(err: General_Error) -> Error {
    return Error::General(err);
}

/// Converts an LZMA error into the package error type.
pub fn lzma_error(err: LZMA_Error) -> Error {
    return Error::LZMA(err);
}

/// Converts an lzip error into the package error type.
pub fn lzip_error(err: LZIP_Error) -> Error {
    return Error::LZIP(err);
}

/// Converts an I/O error into the package error type.
pub fn io_error(err: Io_Error) -> Error {
    return Error::Io(err);
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::General(err) => return write!(f, "{err:?}"),
            Error::LZMA(err) => return write!(f, "{err:?}"),
            Error::LZIP(err) => return write!(f, "{err:?}"),
            Error::Io(err) => return write!(f, "{err:?}"),
        }
    }
}

impl std::error::Error for Error {}
