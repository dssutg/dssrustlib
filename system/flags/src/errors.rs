//! Error and file-mode types for the flags parser.

///
pub type File = std::fs::File;

///
pub type Permissions = u32;

/// File open flags parsed from the `args:"file=..."` subtag.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct File_Flags {
    /// Open for reading (`r`).
    pub read: bool,
    /// Open for writing (`w`).
    pub write: bool,
    /// Create the file if it does not exist (`c`).
    pub create: bool,
    /// Append writes to the end of the file (`a`).
    pub append: bool,
    /// Truncate the file on open (`t`).
    pub trunc: bool,
}

/// The reason category of a parse error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parse_Error_Reason {
    /// No error.
    None,
    /// An extra positional argument was given, and there is no `overflow` field.
    Extra_Positional,
    /// The underlying type does not support the string value it is being set to.
    Bad_Value,
    /// No flag was given by the user.
    No_Flag,
    /// No value was given by the user.
    No_Value,
    /// The flag on the struct is missing.
    Missing_Flag,
    /// The type itself is not supported.
    Unsupported_Type,
}

/// Raised during parsing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parse_Error {
    /// The error reason category.
    pub reason: Parse_Error_Reason,
    /// The human-readable error message.
    pub message: String,
}

/// Raised during parsing when a file flag cannot be opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Open_File_Error {
    /// The filename that failed to open.
    pub filename: String,
    /// The raw OS error number, or 0 when unavailable.
    pub errno: i32,
    /// The file open flags requested.
    pub flags: File_Flags,
    /// The permissions requested.
    pub perms: Permissions,
}

/// Raised when the user requests help with `-h` or `-help`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Help_Request {
    /// The help-request marker value.
    pub value: bool,
}

/// Raised after parsing, during validation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Validation_Error {
    /// The validation failure message.
    pub message: String,
}

/// The union of errors returned by parsing and validation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A parse error.
    Parse_Error(Parse_Error),
    /// A file-open error.
    Open_File_Error(Open_File_Error),
    /// A help request.
    Help_Request(Help_Request),
    /// A validation error.
    Validation_Error(Validation_Error),
}
