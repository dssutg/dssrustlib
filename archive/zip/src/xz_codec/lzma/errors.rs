//! Error types shared by the inlined LZMA modules and the xz package.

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

/// Errors specific to the xz container.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XZ_Error {
    /// No error.
    None = 0,
    /// A stream, footer, or index magic did not match.
    Invalid_Magic,
    /// A header, footer, or index CRC did not match.
    Header_Checksum_Failed,
    /// A reserved bit was set.
    Reserved_Bit_Set,
    /// A block names a filter this package does not implement.
    Unsupported_Filter,
    /// A block's filter chain is malformed.
    Invalid_Filter_Chain,
    /// A block header is malformed.
    Invalid_Block_Header,
    /// Block or stream padding is not zero or not a multiple of four.
    Invalid_Padding,
    /// A block's integrity check did not match.
    Block_Checksum_Failed,
    /// An index is malformed.
    Invalid_Index,
    /// An index disagrees with decoded data or the footer.
    Index_Mismatch,
    /// Stream header and footer flags disagree.
    Footer_Mismatch,
    /// Neither padding nor another stream follows a stream.
    Data_After_End,
    /// The input or its index is too large for xz's sizes.
    Input_Too_Large,
}

/// Any error this package returns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// A general compression error.
    General(General_Error),
    /// An LZMA-specific error.
    LZMA(LZMA_Error),
    /// An lzip-specific error.
    LZIP(LZIP_Error),
    /// An xz-specific error.
    XZ(XZ_Error),
    /// An I/O error.
    Io(Io_Error),
}

impl PartialEq<General_Error> for Error {
    fn eq(&self, other: &General_Error) -> bool {
        match self {
            Error::General(inner) => return inner == other,
            Error::LZMA(_) => return false,
            Error::LZIP(_) => return false,
            Error::XZ(_) => return false,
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
            Error::XZ(_) => return false,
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
            Error::XZ(_) => return false,
            Error::Io(_) => return false,
        }
    }
}

impl PartialEq<XZ_Error> for Error {
    fn eq(&self, other: &XZ_Error) -> bool {
        match self {
            Error::General(_) => return false,
            Error::LZMA(_) => return false,
            Error::LZIP(_) => return false,
            Error::XZ(inner) => return inner == other,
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
            Error::XZ(_) => return false,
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

/// Converts an xz error into the package error type.
pub fn xz_error(err: XZ_Error) -> Error {
    return Error::XZ(err);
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
            Error::XZ(err) => return write!(f, "{err:?}"),
            Error::Io(err) => return write!(f, "{err:?}"),
        }
    }
}

impl std::error::Error for Error {}
