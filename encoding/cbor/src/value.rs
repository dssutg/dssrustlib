//! CBOR value model, headers, numeric wrappers and error types.

use crate::float16::f16;
use std::any::TypeId;

/// Initial capacity hint when decoding a streamed array or map.
pub const INITIAL_STREAMED_CONTAINER_CAPACITY: usize = 8;

/// Initial capacity hint when decoding streamed bytes or text.
pub const INITIAL_STREAMED_BYTES_CAPACITY: usize = 16;

/// Default maximum number of bytes preallocated for an untrusted length.
pub const DEFAULT_MAX_PRE_ALLOC: isize = 1024;

/// Maximum nesting of arrays, maps and tags while decoding or unmarshalling.
pub const MAX_DEPTH: usize = 128;

/// A CBOR tag number.
pub type Tag_Number = u64;

/// A byte string value.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bytes {
    /// The raw bytes.
    pub data: Vec<u8>,
}

impl Bytes {
    /// Creates a byte string from a vector.
    pub fn new(data: Vec<u8>) -> Self {
        return Bytes { data };
    }

    /// Returns the raw bytes as a slice.
    pub fn as_slice(&self) -> &[u8] {
        return &self.data;
    }

    /// Returns the number of bytes.
    pub fn len(&self) -> usize {
        return self.data.len();
    }

    /// Returns true when the byte string is empty.
    pub fn is_empty(&self) -> bool {
        return self.data.len() == 0;
    }
}

/// A text string value.
pub type Text = String;

/// An array of CBOR values.
pub type Array = Vec<Value>;

/// A CBOR map, stored as its ordered list of entries.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Map {
    /// The map entries in decoded/insertion order.
    pub entries: Vec<Map_Entry>,
}

impl Map {
    /// Creates a map from its entries.
    pub fn new(entries: Vec<Map_Entry>) -> Self {
        return Map { entries };
    }

    /// Returns the number of entries.
    pub fn len(&self) -> usize {
        return self.entries.len();
    }

    /// Returns true when the map has no entries.
    pub fn is_empty(&self) -> bool {
        return self.entries.len() == 0;
    }

    /// Returns the entries as a slice.
    pub fn as_slice(&self) -> &[Map_Entry] {
        return &self.entries;
    }
}

/// One key/value entry in a CBOR [`Map`].
#[derive(Clone, Debug, PartialEq)]
pub struct Map_Entry {
    /// The map key.
    pub key: Value,
    /// The map value.
    pub value: Value,
}

/// A tagged CBOR value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tag {
    /// The tag number.
    pub number: Tag_Number,
    /// The value carrying the tag.
    pub value: Value,
}

/// The CBOR `nil` (null) value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Nil;

/// The CBOR `undefined` value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Undefined;

/// A CBOR simple value in `0..=19` or `32..=255`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Simple(pub u8);

///
pub type Atom = Simple;

/// A CBOR negative integer's unsigned argument (`actual = -1 - n`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Negative_U8(pub u8);

/// A CBOR negative integer's unsigned argument (`actual = -1 - n`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Negative_U16(pub u16);

/// A CBOR negative integer's unsigned argument (`actual = -1 - n`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Negative_U32(pub u32);

/// A CBOR negative integer's unsigned argument (`actual = -1 - n`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Negative_U64(pub u64);

/// Converts a `Negative_U8` argument into its signed value.
pub fn negative_u8_to_int(u: Negative_U8) -> i16 {
    return -1 - (u.0 as i16);
}

/// Converts a `Negative_U16` argument into its signed value.
pub fn negative_u16_to_int(u: Negative_U16) -> i32 {
    return -1 - (u.0 as i32);
}

/// Converts a `Negative_U32` argument into its signed value.
pub fn negative_u32_to_int(u: Negative_U32) -> i64 {
    return -1 - (u.0 as i64);
}

/// Converts a `Negative_U64` argument into its signed value.
pub fn negative_u64_to_int(u: Negative_U64) -> i128 {
    return -1 - (u.0 as i128);
}

/// A decoded CBOR value.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// Unsigned integer stored in a one-byte argument.
    U8(u8),
    /// Unsigned integer stored in a two-byte argument.
    U16(u16),
    /// Unsigned integer stored in a four-byte argument.
    U32(u32),
    /// Unsigned integer stored in an eight-byte argument.
    U64(u64),
    /// Negative integer stored in a one-byte argument.
    Negative_U8(Negative_U8),
    /// Negative integer stored in a two-byte argument.
    Negative_U16(Negative_U16),
    /// Negative integer stored in a four-byte argument.
    Negative_U32(Negative_U32),
    /// Negative integer stored in an eight-byte argument.
    Negative_U64(Negative_U64),
    /// Byte string.
    Bytes(Bytes),
    /// Text string.
    Text(Text),
    /// Array.
    Array(Array),
    /// Map.
    Map(Map),
    /// Tagged value.
    Tag(Box<Tag>),
    /// Simple value.
    Simple(Simple),
    /// Half-precision float.
    F16(f16),
    /// Single-precision float.
    F32(f32),
    /// Double-precision float.
    F64(f64),
    /// Boolean.
    Bool(bool),
    /// Undefined.
    Undefined(Undefined),
    /// Nil.
    Nil(Nil),
}

impl Default for Value {
    fn default() -> Self {
        return Value::Nil(Nil);
    }
}

/// A known or arbitrary CBOR header byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header(pub u8);

impl Header {
    /// Major type 0 with a one-byte argument.
    pub const U8: Header = Header(0x18);
    /// Major type 0 with a two-byte argument.
    pub const U16: Header = Header(0x19);
    /// Major type 0 with a four-byte argument.
    pub const U32: Header = Header(0x1a);
    /// Major type 0 with an eight-byte argument.
    pub const U64: Header = Header(0x1b);

    /// Major type 1 with a one-byte argument.
    pub const Neg_U8: Header = Header(0x38);
    /// Major type 1 with a two-byte argument.
    pub const Neg_U16: Header = Header(0x39);
    /// Major type 1 with a four-byte argument.
    pub const Neg_U32: Header = Header(0x3a);
    /// Major type 1 with an eight-byte argument.
    pub const Neg_U64: Header = Header(0x3b);

    /// Boolean false.
    pub const False: Header = Header(0xf4);
    /// Boolean true.
    pub const True: Header = Header(0xf5);

    /// Nil / null.
    pub const Nil: Header = Header(0xf6);
    /// Undefined.
    pub const Undefined: Header = Header(0xf7);
    /// Simple value with a one-byte argument.
    pub const Simple: Header = Header(0xf8);

    /// Half-precision float.
    pub const F16: Header = Header(0xf9);
    /// Single-precision float.
    pub const F32: Header = Header(0xfa);
    /// Double-precision float.
    pub const F64: Header = Header(0xfb);

    /// Break stop code.
    pub const Break: Header = Header(0xff);
}

/// The upper three bits of a CBOR header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Major {
    /// Unsigned integer.
    Unsigned = 0,
    /// Negative integer.
    Negative = 1,
    /// Byte string.
    Bytes = 2,
    /// Text string.
    Text = 3,
    /// Array.
    Array = 4,
    /// Map.
    Map = 5,
    /// Tag.
    Tag = 6,
    /// Other (simple values and floats).
    Other = 7,
}

/// The lower five bits of a CBOR header.
/// Values `0..=19` appear on tiny unsigned/negative/simple headers, so this is a transparent wrapper rather than a closed enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Add(pub u8);

impl Add {
    /// Boolean false / simple value 20.
    pub const False: Add = Add(20);
    /// Boolean true / simple value 21.
    pub const True: Add = Add(21);
    /// Nil / simple value 22.
    pub const Nil: Add = Add(22);
    /// Undefined / simple value 23.
    pub const Undefined: Add = Add(23);
    /// One-byte argument.
    pub const One_Byte: Add = Add(24);
    /// Two-byte argument.
    pub const Two_Bytes: Add = Add(25);
    /// Four-byte argument.
    pub const Four_Bytes: Add = Add(26);
    /// Eight-byte argument.
    pub const Eight_Bytes: Add = Add(27);
    /// Indefinite length.
    pub const Length_Unknown: Add = Add(31);
    /// Break code.
    pub const Break: Add = Add(31);
}

/// Splits a header byte into its major type and additional information.
pub fn header_split(hdr: Header) -> (Major, Add) {
    let major_bits = hdr.0 >> 5;
    let major = match major_bits {
        0 => Major::Unsigned,
        1 => Major::Negative,
        2 => Major::Bytes,
        3 => Major::Text,
        4 => Major::Array,
        5 => Major::Map,
        6 => Major::Tag,
        7 => Major::Other,
        _ => Major::Other,
    };
    return (major, Add(hdr.0 & 0x1f));
}

/// An I/O error mirroring the relevant `core:io` errors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Io_Error {
    /// End of input.
    EOF,
    /// End of input in the middle of an item.
    Unexpected_EOF,
    /// Output could not accept all bytes.
    Short_Write,
    /// Unclassified I/O error.
    Unknown,
}

///
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Allocator_Error {
    /// Allocation failed.
    Out_Of_Memory,
    /// Invalid allocation request.
    Invalid_Argument,
}

/// Errors produced while decoding CBOR values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decode_Data_Error {
    ///
    None,
    /// Invalid major type.
    Bad_Major,
    /// Unexpected argument or additional info.
    Bad_Argument,
    /// Tag value has the wrong type.
    Bad_Tag_Value,
    /// An indefinite-length string chunk was itself indefinite.
    Nested_Indefinite_Length,
    /// Container length does not fit in `isize`.
    Length_Too_Big,
    /// A streamed header appeared while streaming is disallowed.
    Disallowed_Streaming,
    /// A break stop code occurred without an enclosing indefinite item.
    Break,
    /// Arrays, maps or tags nested past [`MAX_DEPTH`].
    Max_Depth_Exceeded,
}

/// Errors produced while encoding CBOR values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encode_Data_Error {
    ///
    None,
    /// Simple value is outside `0..=19` and `32..=255`.
    Invalid_Simple,
    /// Integer does not fit in `u64` or `-1 - u64::MAX`.
    Int_Too_Big,
    /// Value type is not valid for the tag.
    Bad_Tag_Value,
}

/// Errors produced while unmarshalling into a Rust type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unmarshal_Data_Error {
    ///
    None,
    /// The destination parameter is invalid.
    Invalid_Parameter,
    /// The destination parameter is not a pointer.
    Non_Pointer_Parameter,
    /// A map key or struct field occurred twice.
    Multiple_Use_Field,
}

/// Errors produced while marshalling a Rust value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marshal_Data_Error {
    ///
    None,
    /// The requested CBOR tag is not registered or numeric.
    Invalid_CBOR_Tag,
}

/// Information about a value that a marshal/unmarshal operation cannot handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unsupported_Type_Error {
    /// Rust type id of the unsupported value.
    pub id: TypeId,
    /// Header of the CBOR item involved, or `Header(0)` when not applicable.
    pub hdr: Header,
    /// Additional info of the CBOR item involved, or `Add(0)` when not applicable.
    pub add: Add,
}

/// Error type for decoding into a [`Value`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decode_Error {
    /// An I/O error occurred.
    Io(Io_Error),
    /// An allocation failed.
    Allocator(Allocator_Error),
    /// A CBOR data error occurred.
    Data(Decode_Data_Error),
}

/// Error type for encoding from a [`Value`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Encode_Error {
    /// An I/O error occurred.
    Io(Io_Error),
    /// An allocation failed.
    Allocator(Allocator_Error),
    /// A CBOR data error occurred.
    Data(Encode_Data_Error),
}

/// Error type for marshalling a typed Rust value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Marshal_Error {
    /// An I/O error occurred.
    Io(Io_Error),
    /// An allocation failed.
    Allocator(Allocator_Error),
    /// A CBOR encoding data error occurred.
    Encode_Data(Encode_Data_Error),
    /// A marshalling data error occurred.
    Marshal_Data(Marshal_Data_Error),
    /// The value's type cannot be marshalled.
    Unsupported(Unsupported_Type_Error),
}

/// Error type for unmarshalling into a typed Rust value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unmarshal_Error {
    /// An I/O error occurred.
    Io(Io_Error),
    /// An allocation failed.
    Allocator(Allocator_Error),
    /// A CBOR decoding data error occurred.
    Decode_Data(Decode_Data_Error),
    /// An unmarshalling data error occurred.
    Unmarshal_Data(Unmarshal_Data_Error),
    /// The destination type cannot represent the CBOR item.
    Unsupported(Unsupported_Type_Error),
}

/// Converts an [`Encode_Error`] into a [`Marshal_Error`].
pub fn encode_to_marshal_err(err: Encode_Error) -> Marshal_Error {
    match err {
        Encode_Error::Io(e) => return Marshal_Error::Io(e),
        Encode_Error::Allocator(e) => return Marshal_Error::Allocator(e),
        Encode_Error::Data(e) => return Marshal_Error::Encode_Data(e),
    }
}

/// Converts a [`Decode_Error`] into an [`Unmarshal_Error`].
pub fn decode_to_unmarshal_err(err: Decode_Error) -> Unmarshal_Error {
    match err {
        Decode_Error::Io(e) => return Unmarshal_Error::Io(e),
        Decode_Error::Allocator(e) => return Unmarshal_Error::Allocator(e),
        Decode_Error::Data(e) => return Unmarshal_Error::Decode_Data(e),
    }
}

/// Releases a decoded value.
pub fn destroy(_val: Value) {
    return;
}
