//! CBOR binary encoder and decoder for [`Value`].
//! All allocation failures that would come from attacker-controlled lengths are caught with `Vec::try_reserve` and reported as [`Allocator_Error::Out_Of_Memory`].

use crate::float16::{f16, f32_to_f64_exact, f64_to_f32};
use crate::tags::TAG_SELF_DESCRIBED_CBOR;
use crate::value::{
    header_split, Add, Allocator_Error, Bytes, Decode_Data_Error, Decode_Error, Encode_Data_Error,
    Encode_Error, Header, Io_Error, Major, Map, Map_Entry, Negative_U16, Negative_U32,
    Negative_U64, Negative_U8, Nil, Simple, Tag, Undefined, Value, DEFAULT_MAX_PRE_ALLOC,
    INITIAL_STREAMED_BYTES_CAPACITY, INITIAL_STREAMED_CONTAINER_CAPACITY, MAX_DEPTH,
};

/// One flag controlling encoding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoder_Flag {
    /// Prepend the self-described CBOR tag (55799).
    Self_Described_CBOR,
    /// Encode integers in the smallest type that fits.
    Deterministic_Int_Size,
    /// Encode floats in the smallest type that round-trips.
    Deterministic_Float_Size,
    /// Sort map keys by their encoded byte order.
    Deterministic_Map_Sorting,
}

/// A set of [`Encoder_Flag`] bits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Encoder_Flags {
    bits: u8,
}

impl Encoder_Flags {
    /// The empty flag set.
    pub const EMPTY: Encoder_Flags = Encoder_Flags { bits: 0 };
    /// Flag for self-described CBOR output.
    pub const Self_Described_CBOR: Encoder_Flags = Encoder_Flags { bits: 1 << 0 };
    /// Flag for deterministic minimal integer widths.
    pub const Deterministic_Int_Size: Encoder_Flags = Encoder_Flags { bits: 1 << 1 };
    /// Flag for deterministic minimal float widths.
    pub const Deterministic_Float_Size: Encoder_Flags = Encoder_Flags { bits: 1 << 2 };
    /// Flag for deterministic map sorting.
    pub const Deterministic_Map_Sorting: Encoder_Flags = Encoder_Flags { bits: 1 << 3 };

    /// Creates an empty flag set.
    pub fn new() -> Self {
        return Encoder_Flags { bits: 0 };
    }

    /// Returns true when `flag` is in this set.
    pub fn contains(self, flag: Encoder_Flag) -> bool {
        let bit = match flag {
            Encoder_Flag::Self_Described_CBOR => 1u8 << 0,
            Encoder_Flag::Deterministic_Int_Size => 1u8 << 1,
            Encoder_Flag::Deterministic_Float_Size => 1u8 << 2,
            Encoder_Flag::Deterministic_Map_Sorting => 1u8 << 3,
        };
        return (self.bits & bit) != 0;
    }

    /// Adds `flag` to this set.
    pub fn insert(&mut self, flag: Encoder_Flag) {
        let bit = match flag {
            Encoder_Flag::Self_Described_CBOR => 1u8 << 0,
            Encoder_Flag::Deterministic_Int_Size => 1u8 << 1,
            Encoder_Flag::Deterministic_Float_Size => 1u8 << 2,
            Encoder_Flag::Deterministic_Map_Sorting => 1u8 << 3,
        };
        self.bits |= bit;
        return;
    }

    /// Removes `flag` from this set.
    pub fn remove(&mut self, flag: Encoder_Flag) {
        let bit = match flag {
            Encoder_Flag::Self_Described_CBOR => 1u8 << 0,
            Encoder_Flag::Deterministic_Int_Size => 1u8 << 1,
            Encoder_Flag::Deterministic_Float_Size => 1u8 << 2,
            Encoder_Flag::Deterministic_Map_Sorting => 1u8 << 3,
        };
        self.bits &= !bit;
        return;
    }

    /// Returns the union of two flag sets.
    pub const fn union(self, other: Encoder_Flags) -> Encoder_Flags {
        return Encoder_Flags {
            bits: self.bits | other.bits,
        };
    }
}

impl std::ops::BitOr for Encoder_Flags {
    type Output = Encoder_Flags;

    fn bitor(self, rhs: Encoder_Flags) -> Encoder_Flags {
        return self.union(rhs);
    }
}

impl std::ops::BitOrAssign for Encoder_Flags {
    fn bitor_assign(&mut self, rhs: Encoder_Flags) {
        self.bits |= rhs.bits;
        return;
    }
}

/// Flags for the smallest non-sorted encoding.
pub const ENCODE_SMALL: Encoder_Flags =
    Encoder_Flags::Deterministic_Int_Size.union(Encoder_Flags::Deterministic_Float_Size);

/// Flags for fully deterministic encoding (requires definite-length input).
pub const ENCODE_FULLY_DETERMINISTIC: Encoder_Flags =
    ENCODE_SMALL.union(Encoder_Flags::Deterministic_Map_Sorting);

/// Encoding state: flags plus the destination byte buffer.
pub struct Encoder<'a> {
    /// Flags controlling deterministic output.
    pub flags: Encoder_Flags,
    /// Destination byte buffer.
    pub writer: &'a mut Vec<u8>,
}

/// One flag controlling decoding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decoder_Flag {
    /// Reject indefinite-length items with `Disallowed_Streaming`.
    Disallow_Streaming,
    /// Trust lengths in headers and preallocate up to them.
    Trusted_Input,
    /// Shrink buffers/containers after decoding.
    Shrink_Excess,
    /// Keep the first duplicate map key/struct field instead of erroring.
    Allow_Duplicate_Fields,
    /// Reject integers that do not fit the destination type.
    Disallow_Integer_Wrap,
}

/// A set of [`Decoder_Flag`] bits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Decoder_Flags {
    bits: u8,
}

impl Decoder_Flags {
    /// The empty flag set.
    pub const EMPTY: Decoder_Flags = Decoder_Flags { bits: 0 };
    /// Flag to reject streaming headers.
    pub const Disallow_Streaming: Decoder_Flags = Decoder_Flags { bits: 1 << 0 };
    /// Flag to trust lengths in headers.
    pub const Trusted_Input: Decoder_Flags = Decoder_Flags { bits: 1 << 1 };
    /// Flag to shrink excess container capacity.
    pub const Shrink_Excess: Decoder_Flags = Decoder_Flags { bits: 1 << 2 };
    /// Flag to allow duplicate struct fields and map keys.
    pub const Allow_Duplicate_Fields: Decoder_Flags = Decoder_Flags { bits: 1 << 3 };
    /// Flag to reject integer wrapping conversions.
    pub const Disallow_Integer_Wrap: Decoder_Flags = Decoder_Flags { bits: 1 << 4 };

    /// Creates an empty flag set.
    pub fn new() -> Self {
        return Decoder_Flags { bits: 0 };
    }

    /// Returns true when `flag` is in this set.
    pub fn contains(self, flag: Decoder_Flag) -> bool {
        let bit = match flag {
            Decoder_Flag::Disallow_Streaming => 1u8 << 0,
            Decoder_Flag::Trusted_Input => 1u8 << 1,
            Decoder_Flag::Shrink_Excess => 1u8 << 2,
            Decoder_Flag::Allow_Duplicate_Fields => 1u8 << 3,
            Decoder_Flag::Disallow_Integer_Wrap => 1u8 << 4,
        };
        return (self.bits & bit) != 0;
    }

    /// Adds `flag` to this set.
    pub fn insert(&mut self, flag: Decoder_Flag) {
        let bit = match flag {
            Decoder_Flag::Disallow_Streaming => 1u8 << 0,
            Decoder_Flag::Trusted_Input => 1u8 << 1,
            Decoder_Flag::Shrink_Excess => 1u8 << 2,
            Decoder_Flag::Allow_Duplicate_Fields => 1u8 << 3,
            Decoder_Flag::Disallow_Integer_Wrap => 1u8 << 4,
        };
        self.bits |= bit;
        return;
    }

    /// Removes `flag` from this set.
    pub fn remove(&mut self, flag: Decoder_Flag) {
        let bit = match flag {
            Decoder_Flag::Disallow_Streaming => 1u8 << 0,
            Decoder_Flag::Trusted_Input => 1u8 << 1,
            Decoder_Flag::Shrink_Excess => 1u8 << 2,
            Decoder_Flag::Allow_Duplicate_Fields => 1u8 << 3,
            Decoder_Flag::Disallow_Integer_Wrap => 1u8 << 4,
        };
        self.bits &= !bit;
        return;
    }

    /// Returns the union of two flag sets.
    pub const fn union(self, other: Decoder_Flags) -> Decoder_Flags {
        return Decoder_Flags {
            bits: self.bits | other.bits,
        };
    }
}

impl std::ops::BitOr for Decoder_Flags {
    type Output = Decoder_Flags;

    fn bitor(self, rhs: Decoder_Flags) -> Decoder_Flags {
        return self.union(rhs);
    }
}

impl std::ops::BitOrAssign for Decoder_Flags {
    fn bitor_assign(&mut self, rhs: Decoder_Flags) {
        self.bits |= rhs.bits;
        return;
    }
}

/// A slice-backed input cursor.
#[derive(Clone, Copy, Debug)]
pub struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    /// Creates a reader over the given input bytes.
    pub fn new(data: &'a [u8]) -> Self {
        return Reader { data, pos: 0 };
    }

    /// Returns the number of unread bytes.
    pub fn remaining(&self) -> usize {
        return self.data.len() - self.pos;
    }

    /// Returns the current byte offset.
    pub fn position(&self) -> usize {
        return self.pos;
    }

    /// Reads exactly `n` bytes, failing with `Unexpected_EOF` if the input is shorter than requested.
    pub fn read_exact(&mut self, n: usize) -> Result<&'a [u8], Io_Error> {
        if n > self.remaining() {
            return Err(Io_Error::Unexpected_EOF);
        }
        let start = self.pos;
        self.pos += n;
        return Ok(&self.data[start..self.pos]);
    }

    fn read_u8(&mut self) -> Result<u8, Io_Error> {
        if self.remaining() < 1 {
            return Err(Io_Error::Unexpected_EOF);
        }
        let value = self.data[self.pos];
        self.pos += 1;
        return Ok(value);
    }

    fn read_u16_be(&mut self) -> Result<u16, Io_Error> {
        let bytes = match self.read_exact(2) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        return Ok(u16::from_be_bytes([bytes[0], bytes[1]]));
    }

    fn read_u32_be(&mut self) -> Result<u32, Io_Error> {
        let bytes = match self.read_exact(4) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        return Ok(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]));
    }

    fn read_u64_be(&mut self) -> Result<u64, Io_Error> {
        let bytes = match self.read_exact(8) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        return Ok(u64::from_be_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]));
    }
}

/// CBOR decoding state.
pub struct Decoder<'a> {
    /// Maximum bytes (roughly) to preallocate for an untrusted length.
    pub max_pre_alloc: isize,
    /// Decoder flags.
    pub flags: Decoder_Flags,
    /// Input cursor.
    pub reader: Reader<'a>,
}

fn io_to_decode(err: Io_Error) -> Decode_Error {
    return Decode_Error::Io(err);
}

fn io_to_encode(err: Io_Error) -> Encode_Error {
    return Encode_Error::Io(err);
}

/// Decodes a CBOR value from a UTF-8 string's bytes.
pub fn decode_from_string(s: &str, flags: Decoder_Flags) -> Result<Value, Decode_Error> {
    return decode_from_bytes(s.as_bytes(), flags);
}

/// Decodes a CBOR value from bytes.
pub fn decode_from_bytes(data: &[u8], flags: Decoder_Flags) -> Result<Value, Decode_Error> {
    let d = Decoder {
        max_pre_alloc: DEFAULT_MAX_PRE_ALLOC,
        flags,
        reader: Reader::new(data),
    };
    return decode_from_decoder(d);
}

/// Decodes a CBOR value from bytes; alias of [`decode_from_bytes`].
pub fn decode(data: &[u8], flags: Decoder_Flags) -> Result<Value, Decode_Error> {
    return decode_from_bytes(data, flags);
}

/// Decodes a CBOR value from a [`Reader`] cursor.
pub fn decode_from_reader(reader: Reader<'_>, flags: Decoder_Flags) -> Result<Value, Decode_Error> {
    let d = Decoder {
        max_pre_alloc: DEFAULT_MAX_PRE_ALLOC,
        flags,
        reader,
    };
    return decode_from_decoder(d);
}

/// Decodes a CBOR value from an existing [`Decoder`].
pub fn decode_from_decoder(mut d: Decoder<'_>) -> Result<Value, Decode_Error> {
    if d.max_pre_alloc <= 0 {
        d.max_pre_alloc = DEFAULT_MAX_PRE_ALLOC;
    }
    let result = decode_from_decoder_inner(&mut d, None, 0);
    match result {
        Ok(value) => return Ok(value),
        Err(err) => {
            let mapped = match err {
                Decode_Error::Io(Io_Error::EOF) => Decode_Error::Io(Io_Error::Unexpected_EOF),
                other => other,
            };
            return Err(mapped);
        }
    }
}

/// Decodes one value when its header has already been consumed.
pub(crate) fn decode_from_decoder_with_header(
    d: &mut Decoder<'_>,
    header: Option<Header>,
    depth: usize,
) -> Result<Value, Decode_Error> {
    return decode_from_decoder_inner(d, header, depth);
}

fn decode_from_decoder_inner(
    d: &mut Decoder<'_>,
    header: Option<Header>,
    depth: usize,
) -> Result<Value, Decode_Error> {
    let hdr = match header {
        Some(value) => value,
        None => match decode_header(d) {
            Ok(value) => value,
            Err(err) => return Err(err),
        },
    };
    let split = header_split(hdr);
    let maj = split.0;
    let add = split.1;
    match maj {
        Major::Array => {
            let array = match decode_array(d, add, depth) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            return Ok(Value::Array(array));
        }
        Major::Map => {
            let map = match decode_map(d, add, depth) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            return Ok(Value::Map(map));
        }
        Major::Tag => return decode_tag_value(d, add, depth),
        Major::Unsigned => return decode_scalar_value(d, hdr),
        Major::Negative => return decode_scalar_value(d, hdr),
        Major::Bytes => return decode_scalar_value(d, hdr),
        Major::Text => return decode_scalar_value(d, hdr),
        Major::Other => return decode_scalar_value(d, hdr),
    }
}

fn decode_scalar_value(d: &mut Decoder<'_>, hdr: Header) -> Result<Value, Decode_Error> {
    let raw = hdr.0;
    match raw {
        0x18 => {
            let v = match decode_u8(d) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            return Ok(Value::U8(v));
        }
        0x19 => {
            let v = match decode_u16(d) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            return Ok(Value::U16(v));
        }
        0x1a => {
            let v = match decode_u32(d) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            return Ok(Value::U32(v));
        }
        0x1b => {
            let v = match decode_u64(d) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            return Ok(Value::U64(v));
        }
        0x38 => {
            let v = match decode_u8(d) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            return Ok(Value::Negative_U8(Negative_U8(v)));
        }
        0x39 => {
            let v = match decode_u16(d) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            return Ok(Value::Negative_U16(Negative_U16(v)));
        }
        0x3a => {
            let v = match decode_u32(d) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            return Ok(Value::Negative_U32(Negative_U32(v)));
        }
        0x3b => {
            let v = match decode_u64(d) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            return Ok(Value::Negative_U64(Negative_U64(v)));
        }
        0xf8 => {
            let v = match decode_simple(d) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            return Ok(Value::Simple(v));
        }
        0xf9 => {
            let bytes = match d.reader.read_exact(2) {
                Ok(value) => value,
                Err(err) => return Err(io_to_decode(err)),
            };
            let bits = u16::from_be_bytes([bytes[0], bytes[1]]);
            return Ok(Value::F16(f16::from_bits(bits)));
        }
        0xfa => {
            let bits = match d.reader.read_u32_be() {
                Ok(value) => value,
                Err(err) => return Err(io_to_decode(err)),
            };
            return Ok(Value::F32(f32::from_bits(bits)));
        }
        0xfb => {
            let bits = match d.reader.read_u64_be() {
                Ok(value) => value,
                Err(err) => return Err(io_to_decode(err)),
            };
            return Ok(Value::F64(f64::from_bits(bits)));
        }
        0xf5 => return Ok(Value::Bool(true)),
        0xf4 => return Ok(Value::Bool(false)),
        0xf6 => return Ok(Value::Nil(Nil)),
        0xf7 => return Ok(Value::Undefined(Undefined)),
        0xff => return Err(Decode_Error::Data(Decode_Data_Error::Break)),
        _ => {}
    }

    let split = header_split(hdr);
    let maj = split.0;
    let add = split.1;
    match maj {
        Major::Unsigned => {
            let v = match decode_tiny_u8(add) {
                Ok(value) => value,
                Err(err) => return Err(Decode_Error::Data(err)),
            };
            return Ok(Value::U8(v));
        }
        Major::Negative => {
            let v = match decode_tiny_u8(add) {
                Ok(value) => value,
                Err(err) => return Err(Decode_Error::Data(err)),
            };
            return Ok(Value::Negative_U8(Negative_U8(v)));
        }
        Major::Bytes => {
            let bytes = match decode_bytes_data(d, add, Major::Bytes) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            return Ok(Value::Bytes(Bytes::new(bytes)));
        }
        Major::Text => {
            let bytes = match decode_bytes_data(d, add, Major::Text) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            return Ok(Value::Text(bytes_to_text(bytes)));
        }
        Major::Other => {
            let v = match decode_tiny_simple(add) {
                Ok(value) => value,
                Err(err) => return Err(Decode_Error::Data(err)),
            };
            return Ok(Value::Simple(v));
        }
        Major::Array => return Err(Decode_Error::Data(Decode_Data_Error::Bad_Major)),
        Major::Map => return Err(Decode_Error::Data(Decode_Data_Error::Bad_Major)),
        Major::Tag => return Err(Decode_Error::Data(Decode_Data_Error::Bad_Major)),
    }
}

fn decode_tag_value(d: &mut Decoder<'_>, add: Add, depth: usize) -> Result<Value, Decode_Error> {
    if depth >= MAX_DEPTH {
        return Err(Decode_Error::Data(Decode_Data_Error::Max_Depth_Exceeded));
    }
    let number = match decode_uint_as_u64(d, add) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    if number == TAG_SELF_DESCRIBED_CBOR {
        return decode_from_decoder_inner(d, None, depth + 1);
    }
    let value = match decode_from_decoder_inner(d, None, depth + 1) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let tag = Tag { number, value };
    return Ok(Value::Tag(Box::new(tag)));
}

fn decode_array(d: &mut Decoder<'_>, add: Add, depth: usize) -> Result<Vec<Value>, Decode_Error> {
    if depth >= MAX_DEPTH {
        return Err(Decode_Error::Data(Decode_Data_Error::Max_Depth_Exceeded));
    }
    let len_result = decode_len_container(d, add, std::mem::size_of::<Value>());
    let len_info = match len_result {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let n = len_info.0;
    let scap = len_info.1;
    let mut array: Vec<Value> = Vec::new();
    if scap > 0 {
        match array.try_reserve(scap) {
            Ok(()) => {}
            Err(_) => return Err(Decode_Error::Allocator(Allocator_Error::Out_Of_Memory)),
        }
    }
    let mut idx: isize = 0;
    while n == -1 || idx < n {
        let hdr = match decode_header(d) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if n == -1 && hdr == Header::Break {
            break;
        }
        let val = match decode_from_decoder_inner(d, Some(hdr), depth + 1) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        array.push(val);
        idx += 1;
    }
    if d.flags.contains(Decoder_Flag::Shrink_Excess) {
        array.shrink_to_fit();
    }
    return Ok(array);
}

fn decode_map(d: &mut Decoder<'_>, add: Add, depth: usize) -> Result<Map, Decode_Error> {
    if depth >= MAX_DEPTH {
        return Err(Decode_Error::Data(Decode_Data_Error::Max_Depth_Exceeded));
    }
    let len_result = decode_len_container(d, add, std::mem::size_of::<Value>());
    let len_info = match len_result {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let n = len_info.0;
    let scap = len_info.1;
    let mut items: Vec<Map_Entry> = Vec::new();
    if scap > 0 {
        match items.try_reserve(scap) {
            Ok(()) => {}
            Err(_) => return Err(Decode_Error::Allocator(Allocator_Error::Out_Of_Memory)),
        }
    }
    let mut idx: isize = 0;
    while n == -1 || idx < n {
        let key_hdr = match decode_header(d) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if n == -1 && key_hdr == Header::Break {
            break;
        }
        let key = match decode_from_decoder_inner(d, Some(key_hdr), depth + 1) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let value = match decode_from_decoder_inner(d, None, depth + 1) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        items.push(Map_Entry { key, value });
        idx += 1;
    }
    if d.flags.contains(Decoder_Flag::Shrink_Excess) {
        items.shrink_to_fit();
    }
    return Ok(Map::new(items));
}

/// Decodes one header byte.
pub(crate) fn decode_header(d: &mut Decoder<'_>) -> Result<Header, Decode_Error> {
    let byte = match decode_u8(d) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    return Ok(Header(byte));
}

fn decode_u8(d: &mut Decoder<'_>) -> Result<u8, Decode_Error> {
    let value = match d.reader.read_u8() {
        Ok(v) => v,
        Err(err) => return Err(io_to_decode(err)),
    };
    return Ok(value);
}

fn decode_u16(d: &mut Decoder<'_>) -> Result<u16, Decode_Error> {
    let value = match d.reader.read_u16_be() {
        Ok(v) => v,
        Err(err) => return Err(io_to_decode(err)),
    };
    return Ok(value);
}

fn decode_u32(d: &mut Decoder<'_>) -> Result<u32, Decode_Error> {
    let value = match d.reader.read_u32_be() {
        Ok(v) => v,
        Err(err) => return Err(io_to_decode(err)),
    };
    return Ok(value);
}

fn decode_u64(d: &mut Decoder<'_>) -> Result<u64, Decode_Error> {
    let value = match d.reader.read_u64_be() {
        Ok(v) => v,
        Err(err) => return Err(io_to_decode(err)),
    };
    return Ok(value);
}

fn decode_tiny_u8(add: Add) -> Result<u8, Decode_Data_Error> {
    if add.0 < Add::One_Byte.0 {
        return Ok(add.0);
    }
    return Err(Decode_Data_Error::Bad_Argument);
}

fn decode_tiny_simple(add: Add) -> Result<Simple, Decode_Data_Error> {
    if add.0 < Add::False.0 {
        return Ok(Simple(add.0));
    }
    return Err(Decode_Data_Error::Bad_Argument);
}

fn decode_simple(d: &mut Decoder<'_>) -> Result<Simple, Decode_Error> {
    let byte = match decode_u8(d) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    if byte < 32 {
        return Err(Decode_Error::Data(Decode_Data_Error::Bad_Argument));
    }
    return Ok(Simple(byte));
}

/// Decodes an unsigned argument for an already-consumed header.
pub(crate) fn decode_uint_as_u64(d: &mut Decoder<'_>, add: Add) -> Result<u64, Decode_Error> {
    match add.0 {
        24 => {
            let v = match decode_u8(d) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            return Ok(v as u64);
        }
        25 => {
            let v = match decode_u16(d) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            return Ok(v as u64);
        }
        26 => {
            let v = match decode_u32(d) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            return Ok(v as u64);
        }
        27 => return decode_u64(d),
        _ => {
            let v = match decode_tiny_u8(add) {
                Ok(value) => value,
                Err(err) => return Err(Decode_Error::Data(err)),
            };
            return Ok(v as u64);
        }
    }
}

fn decode_len_str(d: &mut Decoder<'_>, add: Add) -> Result<(isize, usize), Decode_Error> {
    if add == Add::Length_Unknown {
        if d.flags.contains(Decoder_Flag::Disallow_Streaming) {
            return Err(Decode_Error::Data(Decode_Data_Error::Disallowed_Streaming));
        }
        return Ok((-1, INITIAL_STREAMED_BYTES_CAPACITY));
    }
    let raw = match decode_uint_as_u64(d, add) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    if raw > isize::MAX as u64 {
        return Err(Decode_Error::Data(Decode_Data_Error::Length_Too_Big));
    }
    let n = raw as isize;
    let mut scap: usize = if n == isize::MAX {
        n as usize
    } else {
        (n + 1) as usize
    };
    if !d.flags.contains(Decoder_Flag::Trusted_Input) {
        let max_pre = if d.max_pre_alloc <= 0 {
            DEFAULT_MAX_PRE_ALLOC as usize
        } else {
            d.max_pre_alloc as usize
        };
        if scap > max_pre {
            scap = max_pre;
        }
    }
    return Ok((n, scap));
}

/// Decodes a container length and its safe preallocation hint.
pub(crate) fn decode_len_container(
    d: &mut Decoder<'_>,
    add: Add,
    elem_size: usize,
) -> Result<(isize, usize), Decode_Error> {
    if add == Add::Length_Unknown {
        if d.flags.contains(Decoder_Flag::Disallow_Streaming) {
            return Err(Decode_Error::Data(Decode_Data_Error::Disallowed_Streaming));
        }
        return Ok((-1, INITIAL_STREAMED_CONTAINER_CAPACITY));
    }
    let raw = match decode_uint_as_u64(d, add) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    if raw > isize::MAX as u64 {
        return Err(Decode_Error::Data(Decode_Data_Error::Length_Too_Big));
    }
    let n = raw as isize;
    let mut scap: usize = n as usize;
    if !d.flags.contains(Decoder_Flag::Trusted_Input) {
        let max_pre = if d.max_pre_alloc <= 0 {
            DEFAULT_MAX_PRE_ALLOC as usize
        } else {
            d.max_pre_alloc as usize
        };
        let size = if elem_size == 0 { 1 } else { elem_size };
        let limit = max_pre / size;
        if scap > limit {
            scap = limit;
        }
    }
    return Ok((n, scap));
}

fn copy_bytes_into(d: &mut Decoder<'_>, out: &mut Vec<u8>, n: isize) -> Result<(), Decode_Error> {
    let count = n as usize;
    if count > d.reader.remaining() {
        return Err(Decode_Error::Io(Io_Error::Unexpected_EOF));
    }
    let slice = match d.reader.read_exact(count) {
        Ok(value) => value,
        Err(err) => return Err(io_to_decode(err)),
    };
    out.extend_from_slice(slice);
    return Ok(());
}

fn decode_bytes_data(d: &mut Decoder<'_>, add: Add, major: Major) -> Result<Vec<u8>, Decode_Error> {
    let len_result = decode_len_str(d, add);
    let len_info = match len_result {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let n = len_info.0;
    let scap = len_info.1;
    let mut buf: Vec<u8> = Vec::new();
    if scap > 0 {
        match buf.try_reserve(scap) {
            Ok(()) => {}
            Err(_) => return Err(Decode_Error::Allocator(Allocator_Error::Out_Of_Memory)),
        }
    }
    if n == -1 {
        loop {
            let hdr = match decode_header(d) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            let split = header_split(hdr);
            let chunk_maj = split.0;
            let chunk_add = split.1;
            if chunk_maj == major {
                let chunk_len_result = decode_len_str(d, chunk_add);
                let len_info = match chunk_len_result {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                let iter_n = len_info.0;
                let iter_cap = len_info.1;
                if iter_n == -1 {
                    return Err(Decode_Error::Data(
                        Decode_Data_Error::Nested_Indefinite_Length,
                    ));
                }
                let need = match buf.len().checked_add(iter_n as usize) {
                    Some(value) => value,
                    None => return Err(Decode_Error::Allocator(Allocator_Error::Out_Of_Memory)),
                };
                if need > buf.capacity() {
                    let want = if iter_cap > need { iter_cap } else { need };
                    match buf.try_reserve(want.saturating_sub(buf.len())) {
                        Ok(()) => {}
                        Err(_) => {
                            return Err(Decode_Error::Allocator(Allocator_Error::Out_Of_Memory))
                        }
                    }
                }
                match copy_bytes_into(d, &mut buf, iter_n) {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
            } else if chunk_maj == Major::Other {
                if chunk_add != Add::Break {
                    return Err(Decode_Error::Data(Decode_Data_Error::Bad_Argument));
                }
                break;
            } else {
                return Err(Decode_Error::Data(Decode_Data_Error::Bad_Major));
            }
        }
    } else {
        match copy_bytes_into(d, &mut buf, n) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    if d.flags.contains(Decoder_Flag::Shrink_Excess) {
        buf.shrink_to_fit();
    }
    return Ok(buf);
}

/// Decodes a CBOR byte or text string after its header; used by tag handlers.
pub(crate) fn decode_bytes_for_tag(
    d: &mut Decoder<'_>,
    add: Add,
    major: Major,
) -> Result<Vec<u8>, Decode_Error> {
    return decode_bytes_data(d, add, major);
}

///
pub(crate) fn bytes_to_text(bytes: Vec<u8>) -> String {
    match String::from_utf8(bytes) {
        Ok(s) => return s,
        Err(err) => {
            let bytes_back = err.into_bytes();
            let lossy = String::from_utf8_lossy(&bytes_back);
            return lossy.to_string();
        }
    }
}

/// Encodes a CBOR header plus tiny/one-byte argument.
pub fn encode_u8(writer: &mut Vec<u8>, v: u8, major: Major) -> Result<(), Io_Error> {
    let base = (major as u8) << 5;
    if v < Add::One_Byte.0 {
        writer.push(base | v);
        return Ok(());
    }
    writer.push(base | Add::One_Byte.0);
    writer.push(v);
    return Ok(());
}

fn encode_u16_exact(writer: &mut Vec<u8>, v: u16, major: Major) -> Result<(), Io_Error> {
    let bytes = v.to_be_bytes();
    writer.push(((major as u8) << 5) | Add::Two_Bytes.0);
    writer.push(bytes[0]);
    writer.push(bytes[1]);
    return Ok(());
}

fn encode_u32_exact(writer: &mut Vec<u8>, v: u32, major: Major) -> Result<(), Io_Error> {
    let bytes = v.to_be_bytes();
    writer.push(((major as u8) << 5) | Add::Four_Bytes.0);
    writer.push(bytes[0]);
    writer.push(bytes[1]);
    writer.push(bytes[2]);
    writer.push(bytes[3]);
    return Ok(());
}

fn encode_u64_exact(writer: &mut Vec<u8>, v: u64, major: Major) -> Result<(), Io_Error> {
    let bytes = v.to_be_bytes();
    writer.push(((major as u8) << 5) | Add::Eight_Bytes.0);
    let mut i: usize = 0;
    while i < 8 {
        writer.push(bytes[i]);
        i += 1;
    }
    return Ok(());
}

fn encode_uint_u16(
    flags: Encoder_Flags,
    writer: &mut Vec<u8>,
    v: u16,
    major: Major,
) -> Result<(), Io_Error> {
    if flags.contains(Encoder_Flag::Deterministic_Int_Size) {
        if v <= u8::MAX as u16 {
            return encode_u8(writer, v as u8, major);
        }
        return encode_u16_exact(writer, v, major);
    }
    return encode_u16_exact(writer, v, major);
}

fn encode_uint_u32(
    flags: Encoder_Flags,
    writer: &mut Vec<u8>,
    v: u32,
    major: Major,
) -> Result<(), Io_Error> {
    if flags.contains(Encoder_Flag::Deterministic_Int_Size) {
        if v <= u8::MAX as u32 {
            return encode_u8(writer, v as u8, major);
        }
        if v <= u16::MAX as u32 {
            return encode_u16_exact(writer, v as u16, major);
        }
        return encode_u32_exact(writer, v, major);
    }
    return encode_u32_exact(writer, v, major);
}

fn encode_uint_u64(
    flags: Encoder_Flags,
    writer: &mut Vec<u8>,
    v: u64,
    major: Major,
) -> Result<(), Io_Error> {
    if flags.contains(Encoder_Flag::Deterministic_Int_Size) {
        if v <= u8::MAX as u64 {
            return encode_u8(writer, v as u8, major);
        }
        if v <= u16::MAX as u64 {
            return encode_u16_exact(writer, v as u16, major);
        }
        if v <= u32::MAX as u64 {
            return encode_u32_exact(writer, v as u32, major);
        }
        return encode_u64_exact(writer, v, major);
    }
    return encode_u64_exact(writer, v, major);
}

fn encode_f16_exact(writer: &mut Vec<u8>, v: f16) -> Result<(), Io_Error> {
    let bytes = v.0.to_be_bytes();
    writer.push(Header::F16.0);
    writer.push(bytes[0]);
    writer.push(bytes[1]);
    return Ok(());
}

fn encode_f32_exact(writer: &mut Vec<u8>, v: f32) -> Result<(), Io_Error> {
    let bytes = v.to_bits().to_be_bytes();
    writer.push(Header::F32.0);
    let mut i: usize = 0;
    while i < 4 {
        writer.push(bytes[i]);
        i += 1;
    }
    return Ok(());
}

fn encode_f64_exact(writer: &mut Vec<u8>, v: f64) -> Result<(), Io_Error> {
    let bytes = v.to_bits().to_be_bytes();
    writer.push(Header::F64.0);
    let mut i: usize = 0;
    while i < 8 {
        writer.push(bytes[i]);
        i += 1;
    }
    return Ok(());
}

fn encode_f32(flags: Encoder_Flags, writer: &mut Vec<u8>, v: f32) -> Result<(), Io_Error> {
    if flags.contains(Encoder_Flag::Deterministic_Float_Size) {
        let half = f16::from_f32(v);
        if half.to_f32().to_bits() == v.to_bits() {
            return encode_f16_exact(writer, half);
        }
        return encode_f32_exact(writer, v);
    }
    return encode_f32_exact(writer, v);
}

fn encode_f64(flags: Encoder_Flags, writer: &mut Vec<u8>, v: f64) -> Result<(), Io_Error> {
    if flags.contains(Encoder_Flag::Deterministic_Float_Size) {
        let half = f16::from_f64(v);
        if half.to_f64().to_bits() == v.to_bits() {
            return encode_f16_exact(writer, half);
        }
        let single = f64_to_f32(v);
        if f32_to_f64_exact(single).to_bits() == v.to_bits() {
            return encode_f32_exact(writer, single);
        }
        return encode_f64_exact(writer, v);
    }
    return encode_f64_exact(writer, v);
}

fn encode_bytes_value(
    flags: Encoder_Flags,
    writer: &mut Vec<u8>,
    bytes: &[u8],
    major: Major,
) -> Result<(), Encode_Error> {
    let len_result = encode_uint_u64(flags, writer, bytes.len() as u64, major);
    match len_result {
        Ok(()) => {}
        Err(err) => return Err(io_to_encode(err)),
    }
    writer.extend_from_slice(bytes);
    return Ok(());
}

fn encode_simple_value(writer: &mut Vec<u8>, v: Simple) -> Result<(), Encode_Error> {
    let base = (Major::Other as u8) << 5;
    if v.0 < Add::False.0 {
        writer.push(base | v.0);
        return Ok(());
    }
    if v.0 <= Add::Break.0 {
        return Err(Encode_Error::Data(Encode_Data_Error::Invalid_Simple));
    }
    writer.push(base | Add::One_Byte.0);
    writer.push(v.0);
    return Ok(());
}

/// Writes the self-described CBOR marker (tag 55799).
fn encode_self_described(writer: &mut Vec<u8>) -> Result<(), Io_Error> {
    writer.push(0xd9);
    writer.push(0xd9);
    writer.push(0xf7);
    return Ok(());
}

struct Encoded_Key {
    bytes: Vec<u8>,
    index: usize,
}

fn compare_encoded_key(a: &Encoded_Key, b: &Encoded_Key) -> std::cmp::Ordering {
    return compare_bytes(&a.bytes, &b.bytes);
}

fn compare_bytes(a: &[u8], b: &[u8]) -> std::cmp::Ordering {
    let mut i: usize = 0;
    let limit = if a.len() < b.len() { a.len() } else { b.len() };
    while i < limit {
        if a[i] < b[i] {
            return std::cmp::Ordering::Less;
        }
        if a[i] > b[i] {
            return std::cmp::Ordering::Greater;
        }
        i += 1;
    }
    if a.len() < b.len() {
        return std::cmp::Ordering::Less;
    }
    if a.len() > b.len() {
        return std::cmp::Ordering::Greater;
    }
    return std::cmp::Ordering::Equal;
}

fn encode_map_value(
    flags: Encoder_Flags,
    writer: &mut Vec<u8>,
    map: &Map,
) -> Result<(), Encode_Error> {
    let len_result = encode_uint_u64(flags, writer, map.entries.len() as u64, Major::Map);
    match len_result {
        Ok(()) => {}
        Err(err) => return Err(io_to_encode(err)),
    }
    if !flags.contains(Encoder_Flag::Deterministic_Map_Sorting) {
        for entry in &map.entries {
            let k = encode_value_internal(flags, writer, &entry.key);
            match k {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            let v = encode_value_internal(flags, writer, &entry.value);
            match v {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
        return Ok(());
    }

    let mut keys: Vec<Encoded_Key> = Vec::new();
    match keys.try_reserve(map.entries.len()) {
        Ok(()) => {}
        Err(_) => return Err(Encode_Error::Allocator(Allocator_Error::Out_Of_Memory)),
    }
    let mut idx: usize = 0;
    while idx < map.entries.len() {
        let mut key_buf: Vec<u8> = Vec::new();
        let entry = &map.entries[idx];
        let enc_result = encode_value_internal(flags, &mut key_buf, &entry.key);
        match enc_result {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        keys.push(Encoded_Key {
            bytes: key_buf,
            index: idx,
        });
        idx += 1;
    }
    keys.sort_by(compare_encoded_key);
    for encoded in &keys {
        writer.extend_from_slice(&encoded.bytes);
        let entry = &map.entries[encoded.index];
        let v = encode_value_internal(flags, writer, &entry.value);
        match v {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    return Ok(());
}

fn encode_value_internal(
    flags: Encoder_Flags,
    writer: &mut Vec<u8>,
    value: &Value,
) -> Result<(), Encode_Error> {
    match value {
        Value::U8(v) => {
            let r = encode_u8(writer, *v, Major::Unsigned);
            match r {
                Ok(()) => return Ok(()),
                Err(err) => return Err(io_to_encode(err)),
            }
        }
        Value::U16(v) => {
            let r = encode_uint_u16(flags, writer, *v, Major::Unsigned);
            match r {
                Ok(()) => return Ok(()),
                Err(err) => return Err(io_to_encode(err)),
            }
        }
        Value::U32(v) => {
            let r = encode_uint_u32(flags, writer, *v, Major::Unsigned);
            match r {
                Ok(()) => return Ok(()),
                Err(err) => return Err(io_to_encode(err)),
            }
        }
        Value::U64(v) => {
            let r = encode_uint_u64(flags, writer, *v, Major::Unsigned);
            match r {
                Ok(()) => return Ok(()),
                Err(err) => return Err(io_to_encode(err)),
            }
        }
        Value::Negative_U8(v) => {
            let r = encode_u8(writer, v.0, Major::Negative);
            match r {
                Ok(()) => return Ok(()),
                Err(err) => return Err(io_to_encode(err)),
            }
        }
        Value::Negative_U16(v) => {
            let r = encode_uint_u16(flags, writer, v.0, Major::Negative);
            match r {
                Ok(()) => return Ok(()),
                Err(err) => return Err(io_to_encode(err)),
            }
        }
        Value::Negative_U32(v) => {
            let r = encode_uint_u32(flags, writer, v.0, Major::Negative);
            match r {
                Ok(()) => return Ok(()),
                Err(err) => return Err(io_to_encode(err)),
            }
        }
        Value::Negative_U64(v) => {
            let r = encode_uint_u64(flags, writer, v.0, Major::Negative);
            match r {
                Ok(()) => return Ok(()),
                Err(err) => return Err(io_to_encode(err)),
            }
        }
        Value::Bytes(bytes) => {
            return encode_bytes_value(flags, writer, bytes.as_slice(), Major::Bytes);
        }
        Value::Text(text) => {
            return encode_bytes_value(flags, writer, text.as_bytes(), Major::Text);
        }
        Value::Array(array) => {
            let len_result = encode_uint_u64(flags, writer, array.len() as u64, Major::Array);
            match len_result {
                Ok(()) => {}
                Err(err) => return Err(io_to_encode(err)),
            }
            for item in array {
                let r = encode_value_internal(flags, writer, item);
                match r {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
            }
            return Ok(());
        }
        Value::Map(map) => return encode_map_value(flags, writer, map),
        Value::Tag(tag) => {
            let num_result = encode_uint_u64(flags, writer, tag.number, Major::Tag);
            match num_result {
                Ok(()) => {}
                Err(err) => return Err(io_to_encode(err)),
            }
            return encode_value_internal(flags, writer, &tag.value);
        }
        Value::Simple(simple) => return encode_simple_value(writer, *simple),
        Value::F16(v) => {
            let r = encode_f16_exact(writer, *v);
            match r {
                Ok(()) => return Ok(()),
                Err(err) => return Err(io_to_encode(err)),
            }
        }
        Value::F32(v) => {
            let r = encode_f32(flags, writer, *v);
            match r {
                Ok(()) => return Ok(()),
                Err(err) => return Err(io_to_encode(err)),
            }
        }
        Value::F64(v) => {
            let r = encode_f64(flags, writer, *v);
            match r {
                Ok(()) => return Ok(()),
                Err(err) => return Err(io_to_encode(err)),
            }
        }
        Value::Bool(v) => {
            writer.push(if *v { Header::True.0 } else { Header::False.0 });
            return Ok(());
        }
        Value::Nil(_) => {
            writer.push(Header::Nil.0);
            return Ok(());
        }
        Value::Undefined(_) => {
            writer.push(Header::Undefined.0);
            return Ok(());
        }
    }
}

/// Encodes a CBOR value into a newly allocated byte vector.
pub fn encode_into_bytes(value: &Value, flags: Encoder_Flags) -> Result<Vec<u8>, Encode_Error> {
    let mut out: Vec<u8> = Vec::new();
    let result = encode_into_vec(&mut out, value, flags);
    match result {
        Ok(()) => return Ok(out),
        Err(err) => return Err(err),
    }
}

/// Encodes a CBOR value into the supplied byte vector.
pub fn encode_into_vec(
    out: &mut Vec<u8>,
    value: &Value,
    flags: Encoder_Flags,
) -> Result<(), Encode_Error> {
    let mut e = Encoder { flags, writer: out };
    return encode_into_encoder(&mut e, value);
}

/// Encodes a CBOR value into a byte vector writer (writer/stream alias).
pub fn encode_into_writer(
    writer: &mut Vec<u8>,
    value: &Value,
    flags: Encoder_Flags,
) -> Result<(), Encode_Error> {
    return encode_into_vec(writer, value, flags);
}

/// Encodes a CBOR value into a byte vector builder (builder alias).
pub fn encode_into_builder(
    builder: &mut Vec<u8>,
    value: &Value,
    flags: Encoder_Flags,
) -> Result<(), Encode_Error> {
    return encode_into_vec(builder, value, flags);
}

/// Encodes a CBOR value using an existing [`Encoder`].
pub fn encode_into_encoder(encoder: &mut Encoder<'_>, value: &Value) -> Result<(), Encode_Error> {
    let mut flags = encoder.flags;
    if flags.contains(Encoder_Flag::Self_Described_CBOR) {
        match encode_self_described(encoder.writer) {
            Ok(()) => {}
            Err(err) => return Err(io_to_encode(err)),
        }
        flags.remove(Encoder_Flag::Self_Described_CBOR);
    }
    return encode_value_internal(flags, encoder.writer, value);
}

/// Alias of [`encode_into_bytes`].
pub fn encode(value: &Value, flags: Encoder_Flags) -> Result<Vec<u8>, Encode_Error> {
    return encode_into_bytes(value, flags);
}

/// Writes a streaming begin header for an indefinite byte/text/array/map item.
pub fn encode_stream_begin(writer: &mut Vec<u8>, major: Major) -> Result<(), Io_Error> {
    let raw = major as u8;
    if raw < Major::Bytes as u8 || raw > Major::Map as u8 {
        return Err(Io_Error::Unknown);
    }
    writer.push((raw << 5) | Add::Length_Unknown.0);
    return Ok(());
}

/// Writes a streaming break stop code.
pub fn encode_stream_end(writer: &mut Vec<u8>) -> Result<(), Io_Error> {
    writer.push(((Major::Other as u8) << 5) | Add::Break.0);
    return Ok(());
}

/// Encodes a definite byte-string chunk for streaming.
pub fn encode_stream_bytes(encoder: &mut Encoder<'_>, val: &[u8]) -> Result<(), Encode_Error> {
    return encode_bytes_value(encoder.flags, encoder.writer, val, Major::Bytes);
}

/// Encodes a definite text-string chunk for streaming.
pub fn encode_stream_text(encoder: &mut Encoder<'_>, val: &str) -> Result<(), Encode_Error> {
    return encode_bytes_value(encoder.flags, encoder.writer, val.as_bytes(), Major::Text);
}

/// Encodes one array item for streaming.
pub fn encode_stream_array_item(
    encoder: &mut Encoder<'_>,
    val: &Value,
) -> Result<(), Encode_Error> {
    return encode_into_encoder(encoder, val);
}

/// Encodes one map key/value pair for streaming.
pub fn encode_stream_map_entry(
    encoder: &mut Encoder<'_>,
    key: &Value,
    val: &Value,
) -> Result<(), Encode_Error> {
    let k = encode_into_encoder(encoder, key);
    match k {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    return encode_into_encoder(encoder, val);
}
