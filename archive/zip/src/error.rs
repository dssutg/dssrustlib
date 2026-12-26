//! Error types shared by the zip reader, writer and updater.
//! This standalone crate represents that union with concrete Rust enums; `Error` keeps the same categories and comparisons stay explicit.

/// Errors that every archive format can return.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum General_Error {
    ///
    None,
    /// No archive format recognized the input.
    Unknown_Format,
    /// The stream cannot seek or report its size.
    Not_Seekable,
    /// A compression, filter or encryption method is not supported.
    Unsupported_Method,
    /// An entry type the format or operation cannot handle.
    Unsupported_Entry,
    /// The member is encrypted and no password was supplied.
    Encrypted,
    /// The supplied password failed its check.
    Wrong_Password,
    /// Authenticated decryption failed its MAC check.
    Authentication_Failed,
    /// A path is absolute, contains `..`, or otherwise escapes the root.
    Unsafe_Path,
    /// No member has that path, or the handle is stale.
    Not_Found,
    /// The path is already occupied.
    Exists,
    /// Extraction skipped a member of a type it does not extract.
    Skipped_Entry_Type,
    /// An option is out of range or options conflict.
    Incompatible_Options,
    /// The iterator is not positioned on a member.
    No_Current_Member,
    /// A size, ratio, link-target or key-derivation limit was reached.
    Limit_Exceeded,
    /// Another process holds the archive's lock.
    Busy,
}

/// Errors specific to the ZIP container format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zip_Error {
    ///
    None,
    /// No end-of-central-directory record was found.
    End_Not_Found,
    /// The end-of-central-directory record is malformed.
    Invalid_End,
    /// A zip64 end record or locator is malformed.
    Invalid_Zip64_End,
    /// The central directory is malformed or its entry count is wrong.
    Invalid_Central_Directory,
    /// A local file header is malformed.
    Invalid_Local_Header,
    /// An extra field is malformed.
    Invalid_Extra_Field,
    /// The archive spans multiple disks.
    Split_Archive,
    /// Extracted data did not match its CRC-32.
    CRC_Mismatch,
    /// A compressed or uncompressed size disagrees with the header.
    Size_Mismatch,
    /// The archive ended inside a record or member.
    Truncated,
    /// A name that cannot be written.
    Invalid_Name,
    /// A name, comment or extra field is too long.
    Field_Too_Long,
    /// A member outgrew 4 GiB without a zip64 local header.
    Too_Large,
    /// A member's data overlaps another member or the central directory.
    Overlapping_Member,
    /// A local header disagrees with its central directory entry.
    Local_Header_Mismatch,
    /// A password WinZip AES writing cannot use.
    Unsupported_Password,
}

/// Errors shared by compression codecs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compress_General_Error {
    /// No error.
    None,
    /// A file was not found.
    File_Not_Found,
    /// A file could not be opened.
    Cannot_Open_File,
    /// A fixed header was cut short.
    File_Too_Short,
    /// The input ended early.
    Stream_Too_Short,
    /// Output exceeded its limit.
    Output_Too_Short,
    /// The output size differs from the declared size.
    Size_Mismatch,
    /// An unknown compression method was named.
    Unknown_Compression_Method,
    /// A checksum failed.
    Checksum_Failed,
    /// Options are invalid or conflict.
    Incompatible_Options,
    /// The operation is not implemented.
    Unimplemented,
    /// The progress callback cancelled the operation.
    Canceled,
    /// An allocation failed.
    Allocation_Failed,
    /// Working memory exceeded its limit.
    Memory_Limit_Exceeded,
}

/// Any codec error surfaced by the archive reader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compress_Error {
    /// A general compression error.
    General(Compress_General_Error),
    /// A codec-specific error not in the general set.
    Codec,
}

///
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Io_Error {
    /// No error.
    None,
    /// End of stream.
    EOF,
    /// End of stream in the middle of an item.
    Unexpected_EOF,
    /// A buffer was too small.
    Short_Buffer,
    /// A fixed buffer is full.
    Buffer_Full,
    /// The stream repeatedly made no progress.
    No_Progress,
    /// The operation is unsupported.
    Unsupported,
    /// Permission denied.
    Permission_Denied,
    /// A seek offset was invalid.
    Invalid_Offset,
    /// A seek origin was invalid.
    Invalid_Whence,
    /// A write accepted fewer bytes than requested.
    Short_Write,
    /// The stream is closed.
    Closed,
    /// An unclassified I/O error.
    Unknown,
}

/// Any error a zip operation can return.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// A general archive error.
    General(General_Error),
    /// A zip-specific error.
    Zip(Zip_Error),
    /// A compression codec error.
    Compress(Compress_Error),
    /// A stream error.
    Io(Io_Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::General(err) => return write!(f, "{err:?}"),
            Error::Zip(err) => return write!(f, "{err:?}"),
            Error::Compress(err) => return write!(f, "{err:?}"),
            Error::Io(err) => return write!(f, "{err:?}"),
        }
    }
}

impl std::error::Error for Error {}

/// Wraps a general error in [`Error`].
pub fn general_error(err: General_Error) -> Error {
    return Error::General(err);
}

/// Wraps a zip error in [`Error`].
pub fn zip_error(err: Zip_Error) -> Error {
    return Error::Zip(err);
}

/// Wraps a stream error in [`Error`].
pub fn io_error(err: Io_Error) -> Error {
    return Error::Io(err);
}

/// Wraps a compression error in [`Error`].
pub fn compress_error(err: Compress_Error) -> Error {
    return Error::Compress(err);
}

/// Wraps a general compression error in [`Compress_Error`].
pub fn compress_general(err: Compress_General_Error) -> Compress_Error {
    return Compress_Error::General(err);
}
