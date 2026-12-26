//! Typed unmarshalling.
//! Structs implement the same trait directly, calling the helpers exported below for map structure and header decoding.

use crate::coding::{
    bytes_to_text, decode_bytes_for_tag, decode_from_decoder_with_header, decode_header,
    decode_len_container, decode_uint_as_u64, Decoder, Decoder_Flag, Decoder_Flags,
};
use crate::float16::{f16, f32_to_f64_exact, f64_to_f32};
use crate::tags::TAG_OBJECT_TYPE;
use crate::value::{
    decode_to_unmarshal_err, header_split, Add, Allocator_Error, Bytes, Decode_Data_Error,
    Decode_Error, Header, Io_Error, Major, Map, Negative_U16, Negative_U32, Negative_U64,
    Negative_U8, Nil, Simple, Tag, Undefined, Unmarshal_Data_Error, Unmarshal_Error,
    Unsupported_Type_Error, Value, DEFAULT_MAX_PRE_ALLOC, MAX_DEPTH,
};
use std::any::TypeId;
use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;

/// A type that can be unmarshalled from one CBOR item.
/// The method receives the decoder positioned after the item's first header byte and the already-split header.
pub trait Cbor_Unmarshal: Sized + 'static {
    /// Reads the CBOR item whose header is `header` into `self`.
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error>;
}

/// Builds an unsupported-type error for type `T`.
pub(crate) fn unsupported<T: 'static>(hdr: Header, add: Add) -> Unmarshal_Error {
    return Unmarshal_Error::Unsupported(Unsupported_Type_Error {
        id: TypeId::of::<T>(),
        hdr,
        add,
    });
}

/// Maps a low-level decode error to an unmarshal error.
fn map_decode_error(err: Decode_Error) -> Unmarshal_Error {
    return decode_to_unmarshal_err(err);
}

/// Maps an I/O error to an unmarshal error.
fn map_io_error(err: Io_Error) -> Unmarshal_Error {
    return Unmarshal_Error::Io(err);
}

/// Reads one header byte while unmarshalling.
pub fn unmarshal_next_header(decoder: &mut Decoder<'_>) -> Result<Header, Unmarshal_Error> {
    let result = decode_header(decoder);
    match result {
        Ok(hdr) => return Ok(hdr),
        Err(err) => return Err(map_decode_error(err)),
    }
}

/// Decodes a container length (and preallocation hint) while unmarshalling.
pub fn unmarshal_container_len(
    decoder: &mut Decoder<'_>,
    add: Add,
    elem_size: usize,
) -> Result<(isize, usize), Unmarshal_Error> {
    let result = decode_len_container(decoder, add, elem_size);
    match result {
        Ok(value) => return Ok(value),
        Err(err) => return Err(map_decode_error(err)),
    }
}

/// Skips one CBOR value whose header is already known.
pub fn unmarshal_skip(
    decoder: &mut Decoder<'_>,
    header: Header,
    depth: usize,
) -> Result<(), Unmarshal_Error> {
    let result = decode_from_decoder_with_header(decoder, Some(header), depth);
    match result {
        Ok(_) => return Ok(()),
        Err(err) => return Err(map_decode_error(err)),
    }
}

/// Reads and skips one complete CBOR value.
pub fn unmarshal_skip_next(decoder: &mut Decoder<'_>, depth: usize) -> Result<(), Unmarshal_Error> {
    let hdr = match unmarshal_next_header(decoder) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    return unmarshal_skip(decoder, hdr, depth);
}

///
pub fn unmarshal_map_key(
    decoder: &mut Decoder<'_>,
    key_hdr: Header,
) -> Result<String, Unmarshal_Error> {
    let split = header_split(key_hdr);
    let maj = split.0;
    let add = split.1;
    if maj != Major::Text && maj != Major::Bytes {
        return Err(unsupported::<String>(key_hdr, add));
    }
    let result = decode_bytes_for_tag(decoder, add, maj);
    let bytes = match result {
        Ok(value) => value,
        Err(err) => return Err(map_decode_error(err)),
    };
    return Ok(bytes_to_text(bytes));
}

pub(crate) fn discard_tag<T: Cbor_Unmarshal>(
    target: &mut T,
    decoder: &mut Decoder<'_>,
    hdr: Header,
    add: Add,
    depth: usize,
) -> Result<(), Unmarshal_Error> {
    if depth >= MAX_DEPTH {
        return Err(Unmarshal_Error::Decode_Data(
            Decode_Data_Error::Max_Depth_Exceeded,
        ));
    }
    let nr_result = decode_uint_as_u64(decoder, add);
    let nr = match nr_result {
        Ok(value) => value,
        Err(err) => return Err(map_decode_error(err)),
    };
    if nr == TAG_OBJECT_TYPE {
        return Err(unsupported::<T>(hdr, add));
    }
    let next = match unmarshal_next_header(decoder) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    return target.cbor_unmarshal(decoder, next, depth + 1);
}

/// Reproduces the scalar decode side effects/errors before reporting that a scalar CBOR item cannot be assigned to a non-scalar/Rust target type.
pub(crate) fn scalar_unsupported<T: 'static>(
    decoder: &mut Decoder<'_>,
    header: Header,
) -> Result<(), Unmarshal_Error> {
    let split = header_split(header);
    let maj = split.0;
    let add = split.1;
    match maj {
        Major::Unsigned => {
            let n_result = decode_uint_as_u64(decoder, add);
            match n_result {
                Ok(_) => return Err(unsupported::<T>(header, add)),
                Err(err) => return Err(map_decode_error(err)),
            }
        }
        Major::Negative => {
            let n_result = decode_uint_as_u64(decoder, add);
            match n_result {
                Ok(_) => return Err(unsupported::<T>(header, add)),
                Err(err) => return Err(map_decode_error(err)),
            }
        }
        Major::Other => match add.0 {
            20 | 21 => return Err(unsupported::<T>(header, add)),
            22 | 23 => return Err(unsupported::<T>(header, add)),
            24 => {
                let bytes = match decoder.reader.read_exact(1) {
                    Ok(v) => v,
                    Err(err) => return Err(map_io_error(err)),
                };
                if bytes[0] < 32 {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Bad_Argument,
                    ));
                }
                return Err(unsupported::<T>(header, add));
            }
            25 | 26 | 27 => {
                let width: usize = match add.0 {
                    25 => 2,
                    26 => 4,
                    _ => 8,
                };
                let result = decoder.reader.read_exact(width);
                match result {
                    Ok(_) => {}
                    Err(err) => return Err(map_io_error(err)),
                }
                return Err(unsupported::<T>(header, add));
            }
            31 => {
                return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
            }
            28 | 29 | 30 => {
                return Err(Unmarshal_Error::Decode_Data(
                    Decode_Data_Error::Bad_Argument,
                ));
            }
            _ => return Err(unsupported::<T>(header, add)),
        },
        Major::Bytes => return Err(unsupported::<T>(header, add)),
        Major::Text => return Err(unsupported::<T>(header, add)),
        Major::Array => return Err(unsupported::<T>(header, add)),
        Major::Map => return Err(unsupported::<T>(header, add)),
        Major::Tag => return Err(unsupported::<T>(header, add)),
    }
}

pub(crate) fn is_nil_header(hdr: Header) -> bool {
    let split = header_split(hdr);
    if split.0 != Major::Other {
        return false;
    }
    return split.1 == Add::Nil || split.1 == Add::Undefined;
}

pub(crate) fn read_float_header_as_f64(
    decoder: &mut Decoder<'_>,
    add: Add,
) -> Result<f64, Unmarshal_Error> {
    match add.0 {
        25 => {
            let bytes = match decoder.reader.read_exact(2) {
                Ok(value) => value,
                Err(err) => return Err(map_io_error(err)),
            };
            let bits = u16::from_be_bytes([bytes[0], bytes[1]]);
            return Ok(f16::from_bits(bits).to_f64());
        }
        26 => {
            let bytes = match decoder.reader.read_exact(4) {
                Ok(value) => value,
                Err(err) => return Err(map_io_error(err)),
            };
            let bits = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
            return Ok(f32_to_f64_exact(f32::from_bits(bits)));
        }
        27 => {
            let bytes = match decoder.reader.read_exact(8) {
                Ok(value) => value,
                Err(err) => return Err(map_io_error(err)),
            };
            let bits = u64::from_be_bytes([
                bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
            ]);
            return Ok(f64::from_bits(bits));
        }
        _ => {
            return Err(Unmarshal_Error::Decode_Data(
                Decode_Data_Error::Bad_Argument,
            ))
        }
    }
}

#[derive(Clone, Copy)]
enum Numeric_Kind {
    Signed(u32),
    Unsigned(u32),
    Negative(u32),
}

fn assign_int_bits<T: 'static>(
    kind: Numeric_Kind,
    value_i128: i128,
    value_bits: u128,
    fits_only: bool,
    is_negative: bool,
    hdr: Header,
    add: Add,
) -> Result<u128, Unmarshal_Error> {
    match kind {
        Numeric_Kind::Signed(bits) => {
            if fits_only && bits < 128 {
                let bits_i = bits as i32;
                let upper: i128 = 1i128 << (bits_i - 1);
                let lower: i128 = -upper;
                if value_i128 < lower || value_i128 >= upper {
                    return Err(unsupported::<T>(hdr, add));
                }
            }
            if bits == 128 {
                return Ok(value_bits);
            }
            let mask: u128 = (1u128 << bits) - 1;
            return Ok(value_bits & mask);
        }
        Numeric_Kind::Unsigned(bits) => {
            if is_negative {
                return Err(unsupported::<T>(hdr, add));
            }
            if fits_only && bits < 128 {
                let upper: i128 = 1i128 << bits;
                if value_i128 < 0 || value_i128 >= upper {
                    return Err(unsupported::<T>(hdr, add));
                }
            }
            if bits == 128 {
                return Ok(value_bits);
            }
            let mask: u128 = (1u128 << bits) - 1;
            return Ok(value_bits & mask);
        }
        Numeric_Kind::Negative(bits) => {
            // A Negative_U* destination accepts unsigned integers through the normal wrapping/fits rules when the input is major type 0.
            if is_negative {
                return Err(unsupported::<T>(hdr, add));
            }
            if fits_only && bits < 128 {
                let upper: i128 = 1i128 << bits;
                if value_i128 < 0 || value_i128 >= upper {
                    return Err(unsupported::<T>(hdr, add));
                }
            }
            if bits == 128 {
                return Ok(value_bits);
            }
            let mask: u128 = (1u128 << bits) - 1;
            return Ok(value_bits & mask);
        }
    }
}

fn unmarshal_numeric_bits<T: 'static>(
    kind: Numeric_Kind,
    decoder: &mut Decoder<'_>,
    header: Header,
    depth: usize,
) -> Result<u128, Unmarshal_Error> {
    let fits_only = decoder.flags.contains(Decoder_Flag::Disallow_Integer_Wrap);
    let mut hdr = header;
    let mut cur_depth = depth;
    loop {
        let split = header_split(hdr);
        let maj = split.0;
        let add = split.1;
        match maj {
            Major::Tag => {
                if cur_depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let nr_result = decode_uint_as_u64(decoder, add);
                let nr = match nr_result {
                    Ok(value) => value,
                    Err(err) => return Err(map_decode_error(err)),
                };
                if nr == TAG_OBJECT_TYPE {
                    return Err(unsupported::<T>(hdr, add));
                }
                let next = match unmarshal_next_header(decoder) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                hdr = next;
                cur_depth += 1;
                continue;
            }
            Major::Unsigned => {
                let n_result = decode_uint_as_u64(decoder, add);
                let n = match n_result {
                    Ok(value) => value,
                    Err(err) => return Err(map_decode_error(err)),
                };
                return assign_int_bits::<T>(
                    kind, n as i128, n as u128, fits_only, false, hdr, add,
                );
            }
            Major::Negative => {
                let n_result = decode_uint_as_u64(decoder, add);
                let n = match n_result {
                    Ok(value) => value,
                    Err(err) => return Err(map_decode_error(err)),
                };
                match kind {
                    Numeric_Kind::Negative(bits) => {
                        let max: u64 = if bits >= 64 {
                            u64::MAX
                        } else {
                            (1u64 << bits) - 1
                        };
                        if n > max {
                            return Err(unsupported::<T>(hdr, add));
                        }
                        return Ok(n as u128);
                    }
                    Numeric_Kind::Unsigned(_) => {
                        return Err(unsupported::<T>(hdr, add));
                    }
                    Numeric_Kind::Signed(_) => {
                        let value_i128: i128 = -1 - n as i128;
                        let value_bits: u128 = value_i128 as u128;
                        return assign_int_bits::<T>(
                            kind, value_i128, value_bits, fits_only, true, hdr, add,
                        );
                    }
                }
            }
            Major::Other => match add.0 {
                20 | 21 => return Err(unsupported::<T>(hdr, add)),
                22 | 23 => return Ok(0),
                24 => {
                    let bytes = match decoder.reader.read_exact(1) {
                        Ok(value) => value,
                        Err(err) => return Err(map_io_error(err)),
                    };
                    if bytes[0] < 32 {
                        return Err(Unmarshal_Error::Decode_Data(
                            Decode_Data_Error::Bad_Argument,
                        ));
                    }
                    return Err(unsupported::<T>(hdr, add));
                }
                25 | 26 | 27 => {
                    let width: usize = match add.0 {
                        25 => 2,
                        26 => 4,
                        _ => 8,
                    };
                    let read_result = decoder.reader.read_exact(width);
                    match read_result {
                        Ok(_) => {}
                        Err(err) => return Err(map_io_error(err)),
                    }
                    return Err(unsupported::<T>(hdr, add));
                }
                31 => {
                    return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
                }
                28 | 29 | 30 => {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Bad_Argument,
                    ));
                }
                _ => return Err(unsupported::<T>(hdr, add)),
            },
            Major::Bytes => return Err(unsupported::<T>(hdr, add)),
            Major::Text => return Err(unsupported::<T>(hdr, add)),
            Major::Array => return Err(unsupported::<T>(hdr, add)),
            Major::Map => return Err(unsupported::<T>(hdr, add)),
        }
    }
}

fn unmarshal_u8(
    target: &mut u8,
    d: &mut Decoder<'_>,
    hdr: Header,
    depth: usize,
) -> Result<(), Unmarshal_Error> {
    let bits = match unmarshal_numeric_bits::<u8>(Numeric_Kind::Unsigned(8), d, hdr, depth) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    *target = bits as u8;
    return Ok(());
}

fn unmarshal_u16(
    target: &mut u16,
    d: &mut Decoder<'_>,
    hdr: Header,
    depth: usize,
) -> Result<(), Unmarshal_Error> {
    let bits = match unmarshal_numeric_bits::<u16>(Numeric_Kind::Unsigned(16), d, hdr, depth) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    *target = bits as u16;
    return Ok(());
}

fn unmarshal_u32(
    target: &mut u32,
    d: &mut Decoder<'_>,
    hdr: Header,
    depth: usize,
) -> Result<(), Unmarshal_Error> {
    let bits = match unmarshal_numeric_bits::<u32>(Numeric_Kind::Unsigned(32), d, hdr, depth) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    *target = bits as u32;
    return Ok(());
}

fn unmarshal_u64(
    target: &mut u64,
    d: &mut Decoder<'_>,
    hdr: Header,
    depth: usize,
) -> Result<(), Unmarshal_Error> {
    let bits = match unmarshal_numeric_bits::<u64>(Numeric_Kind::Unsigned(64), d, hdr, depth) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    *target = bits as u64;
    return Ok(());
}

fn unmarshal_u128(
    target: &mut u128,
    d: &mut Decoder<'_>,
    hdr: Header,
    depth: usize,
) -> Result<(), Unmarshal_Error> {
    let bits = match unmarshal_numeric_bits::<u128>(Numeric_Kind::Unsigned(128), d, hdr, depth) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    *target = bits;
    return Ok(());
}

fn unmarshal_i8(
    target: &mut i8,
    d: &mut Decoder<'_>,
    hdr: Header,
    depth: usize,
) -> Result<(), Unmarshal_Error> {
    let bits = match unmarshal_numeric_bits::<i8>(Numeric_Kind::Signed(8), d, hdr, depth) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    *target = (bits as u8) as i8;
    return Ok(());
}

fn unmarshal_i16(
    target: &mut i16,
    d: &mut Decoder<'_>,
    hdr: Header,
    depth: usize,
) -> Result<(), Unmarshal_Error> {
    let bits = match unmarshal_numeric_bits::<i16>(Numeric_Kind::Signed(16), d, hdr, depth) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    *target = (bits as u16) as i16;
    return Ok(());
}

fn unmarshal_i32(
    target: &mut i32,
    d: &mut Decoder<'_>,
    hdr: Header,
    depth: usize,
) -> Result<(), Unmarshal_Error> {
    let bits = match unmarshal_numeric_bits::<i32>(Numeric_Kind::Signed(32), d, hdr, depth) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    *target = (bits as u32) as i32;
    return Ok(());
}

fn unmarshal_i64(
    target: &mut i64,
    d: &mut Decoder<'_>,
    hdr: Header,
    depth: usize,
) -> Result<(), Unmarshal_Error> {
    let bits = match unmarshal_numeric_bits::<i64>(Numeric_Kind::Signed(64), d, hdr, depth) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    *target = (bits as u64) as i64;
    return Ok(());
}

fn unmarshal_i128(
    target: &mut i128,
    d: &mut Decoder<'_>,
    hdr: Header,
    depth: usize,
) -> Result<(), Unmarshal_Error> {
    let bits = match unmarshal_numeric_bits::<i128>(Numeric_Kind::Signed(128), d, hdr, depth) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    *target = bits as i128;
    return Ok(());
}

impl Cbor_Unmarshal for u8 {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        return unmarshal_u8(self, decoder, header, depth);
    }
}
impl Cbor_Unmarshal for u16 {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        return unmarshal_u16(self, decoder, header, depth);
    }
}
impl Cbor_Unmarshal for u32 {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        return unmarshal_u32(self, decoder, header, depth);
    }
}
impl Cbor_Unmarshal for u64 {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        return unmarshal_u64(self, decoder, header, depth);
    }
}
impl Cbor_Unmarshal for u128 {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        return unmarshal_u128(self, decoder, header, depth);
    }
}
impl Cbor_Unmarshal for usize {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        let mut tmp: u64 = 0;
        let r = unmarshal_u64(&mut tmp, decoder, header, depth);
        match r {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        *self = tmp as usize;
        return Ok(());
    }
}
impl Cbor_Unmarshal for i8 {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        return unmarshal_i8(self, decoder, header, depth);
    }
}
impl Cbor_Unmarshal for i16 {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        return unmarshal_i16(self, decoder, header, depth);
    }
}
impl Cbor_Unmarshal for i32 {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        return unmarshal_i32(self, decoder, header, depth);
    }
}
impl Cbor_Unmarshal for i64 {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        return unmarshal_i64(self, decoder, header, depth);
    }
}
impl Cbor_Unmarshal for i128 {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        return unmarshal_i128(self, decoder, header, depth);
    }
}
impl Cbor_Unmarshal for isize {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        let mut tmp: i64 = 0;
        let r = unmarshal_i64(&mut tmp, decoder, header, depth);
        match r {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        *self = tmp as isize;
        return Ok(());
    }
}

fn unmarshal_negative_u8(
    target: &mut Negative_U8,
    d: &mut Decoder<'_>,
    hdr: Header,
    depth: usize,
) -> Result<(), Unmarshal_Error> {
    let bits = match unmarshal_numeric_bits::<Negative_U8>(Numeric_Kind::Negative(8), d, hdr, depth)
    {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    target.0 = bits as u8;
    return Ok(());
}
fn unmarshal_negative_u16(
    target: &mut Negative_U16,
    d: &mut Decoder<'_>,
    hdr: Header,
    depth: usize,
) -> Result<(), Unmarshal_Error> {
    let bits =
        match unmarshal_numeric_bits::<Negative_U16>(Numeric_Kind::Negative(16), d, hdr, depth) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
    target.0 = bits as u16;
    return Ok(());
}
fn unmarshal_negative_u32(
    target: &mut Negative_U32,
    d: &mut Decoder<'_>,
    hdr: Header,
    depth: usize,
) -> Result<(), Unmarshal_Error> {
    let bits =
        match unmarshal_numeric_bits::<Negative_U32>(Numeric_Kind::Negative(32), d, hdr, depth) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
    target.0 = bits as u32;
    return Ok(());
}
fn unmarshal_negative_u64(
    target: &mut Negative_U64,
    d: &mut Decoder<'_>,
    hdr: Header,
    depth: usize,
) -> Result<(), Unmarshal_Error> {
    let bits =
        match unmarshal_numeric_bits::<Negative_U64>(Numeric_Kind::Negative(64), d, hdr, depth) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
    target.0 = bits as u64;
    return Ok(());
}

impl Cbor_Unmarshal for Negative_U8 {
    fn cbor_unmarshal(
        &mut self,
        d: &mut Decoder<'_>,
        hdr: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        return unmarshal_negative_u8(self, d, hdr, depth);
    }
}
impl Cbor_Unmarshal for Negative_U16 {
    fn cbor_unmarshal(
        &mut self,
        d: &mut Decoder<'_>,
        hdr: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        return unmarshal_negative_u16(self, d, hdr, depth);
    }
}
impl Cbor_Unmarshal for Negative_U32 {
    fn cbor_unmarshal(
        &mut self,
        d: &mut Decoder<'_>,
        hdr: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        return unmarshal_negative_u32(self, d, hdr, depth);
    }
}
impl Cbor_Unmarshal for Negative_U64 {
    fn cbor_unmarshal(
        &mut self,
        d: &mut Decoder<'_>,
        hdr: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        return unmarshal_negative_u64(self, d, hdr, depth);
    }
}

#[derive(Clone, Copy)]
enum Scalar_Float {
    Half(f16),
    Single(f32),
    Double(f64),
    Zero,
}

fn unmarshal_float_scalar<T: 'static>(
    decoder: &mut Decoder<'_>,
    header: Header,
    depth: usize,
) -> Result<Scalar_Float, Unmarshal_Error> {
    let mut hdr = header;
    let mut cur_depth = depth;
    loop {
        let split = header_split(hdr);
        let maj = split.0;
        let add = split.1;
        match maj {
            Major::Tag => {
                if cur_depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let nr_result = decode_uint_as_u64(decoder, add);
                let nr = match nr_result {
                    Ok(value) => value,
                    Err(err) => return Err(map_decode_error(err)),
                };
                if nr == TAG_OBJECT_TYPE {
                    return Err(unsupported::<T>(hdr, add));
                }
                let next = match unmarshal_next_header(decoder) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                hdr = next;
                cur_depth += 1;
                continue;
            }
            Major::Other => match add.0 {
                20 | 21 => return Err(unsupported::<T>(hdr, add)),
                22 | 23 => return Ok(Scalar_Float::Zero),
                24 => {
                    let bytes = match decoder.reader.read_exact(1) {
                        Ok(value) => value,
                        Err(err) => return Err(map_io_error(err)),
                    };
                    if bytes[0] < 32 {
                        return Err(Unmarshal_Error::Decode_Data(
                            Decode_Data_Error::Bad_Argument,
                        ));
                    }
                    return Err(unsupported::<T>(hdr, add));
                }
                25 => {
                    let bytes = match decoder.reader.read_exact(2) {
                        Ok(value) => value,
                        Err(err) => return Err(map_io_error(err)),
                    };
                    let bits = u16::from_be_bytes([bytes[0], bytes[1]]);
                    return Ok(Scalar_Float::Half(f16::from_bits(bits)));
                }
                26 => {
                    let bytes = match decoder.reader.read_exact(4) {
                        Ok(value) => value,
                        Err(err) => return Err(map_io_error(err)),
                    };
                    let bits = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
                    return Ok(Scalar_Float::Single(f32::from_bits(bits)));
                }
                27 => {
                    let bytes = match decoder.reader.read_exact(8) {
                        Ok(value) => value,
                        Err(err) => return Err(map_io_error(err)),
                    };
                    let bits = u64::from_be_bytes([
                        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6],
                        bytes[7],
                    ]);
                    return Ok(Scalar_Float::Double(f64::from_bits(bits)));
                }
                31 => {
                    return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
                }
                28 | 29 | 30 => {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Bad_Argument,
                    ));
                }
                _ => return Err(unsupported::<T>(hdr, add)),
            },
            Major::Unsigned => return Err(unsupported::<T>(hdr, add)),
            Major::Negative => return Err(unsupported::<T>(hdr, add)),
            Major::Bytes => return Err(unsupported::<T>(hdr, add)),
            Major::Text => return Err(unsupported::<T>(hdr, add)),
            Major::Array => return Err(unsupported::<T>(hdr, add)),
            Major::Map => return Err(unsupported::<T>(hdr, add)),
        }
    }
}

impl Cbor_Unmarshal for f16 {
    fn cbor_unmarshal(
        &mut self,
        d: &mut Decoder<'_>,
        hdr: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        let v = match unmarshal_float_scalar::<f16>(d, hdr, depth) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        match v {
            Scalar_Float::Half(x) => {
                *self = x;
                return Ok(());
            }
            Scalar_Float::Single(x) => {
                *self = f16::from_f32(x);
                return Ok(());
            }
            Scalar_Float::Double(x) => {
                *self = f16::from_f64(x);
                return Ok(());
            }
            Scalar_Float::Zero => {
                *self = f16(0);
                return Ok(());
            }
        }
    }
}

impl Cbor_Unmarshal for f32 {
    fn cbor_unmarshal(
        &mut self,
        d: &mut Decoder<'_>,
        hdr: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        let v = match unmarshal_float_scalar::<f32>(d, hdr, depth) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        match v {
            Scalar_Float::Half(x) => {
                *self = x.to_f32();
                return Ok(());
            }
            Scalar_Float::Single(x) => {
                *self = x;
                return Ok(());
            }
            Scalar_Float::Double(x) => {
                *self = f64_to_f32(x);
                return Ok(());
            }
            Scalar_Float::Zero => {
                *self = 0.0;
                return Ok(());
            }
        }
    }
}

impl Cbor_Unmarshal for f64 {
    fn cbor_unmarshal(
        &mut self,
        d: &mut Decoder<'_>,
        hdr: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        let v = match unmarshal_float_scalar::<f64>(d, hdr, depth) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        match v {
            Scalar_Float::Half(x) => {
                *self = x.to_f64();
                return Ok(());
            }
            Scalar_Float::Single(x) => {
                *self = f32_to_f64_exact(x);
                return Ok(());
            }
            Scalar_Float::Double(x) => {
                *self = x;
                return Ok(());
            }
            Scalar_Float::Zero => {
                *self = 0.0;
                return Ok(());
            }
        }
    }
}

impl Cbor_Unmarshal for bool {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        let split = header_split(header);
        let maj = split.0;
        let add = split.1;
        match maj {
            Major::Tag => return discard_tag(self, decoder, header, add, depth),
            Major::Other => match add.0 {
                20 => {
                    *self = false;
                    return Ok(());
                }
                21 => {
                    *self = true;
                    return Ok(());
                }
                22 | 23 => {
                    *self = false;
                    return Ok(());
                }
                24 => {
                    let bytes = match decoder.reader.read_exact(1) {
                        Ok(value) => value,
                        Err(err) => return Err(map_io_error(err)),
                    };
                    if bytes[0] < 32 {
                        return Err(Unmarshal_Error::Decode_Data(
                            Decode_Data_Error::Bad_Argument,
                        ));
                    }
                    return Err(unsupported::<bool>(header, add));
                }
                25 | 26 | 27 => {
                    let width: usize = match add.0 {
                        25 => 2,
                        26 => 4,
                        _ => 8,
                    };
                    let r = decoder.reader.read_exact(width);
                    match r {
                        Ok(_) => {}
                        Err(err) => return Err(map_io_error(err)),
                    }
                    return Err(unsupported::<bool>(header, add));
                }
                31 => {
                    return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
                }
                28 | 29 | 30 => {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Bad_Argument,
                    ));
                }
                _ => return Err(unsupported::<bool>(header, add)),
            },
            Major::Unsigned => return Err(unsupported::<bool>(header, add)),
            Major::Negative => return Err(unsupported::<bool>(header, add)),
            Major::Bytes => return Err(unsupported::<bool>(header, add)),
            Major::Text => return Err(unsupported::<bool>(header, add)),
            Major::Array => return Err(unsupported::<bool>(header, add)),
            Major::Map => return Err(unsupported::<bool>(header, add)),
        }
    }
}

impl Cbor_Unmarshal for Simple {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        let split = header_split(header);
        let maj = split.0;
        let add = split.1;
        match maj {
            Major::Tag => return discard_tag(self, decoder, header, add, depth),
            Major::Other => {
                if add.0 < 20 {
                    self.0 = add.0;
                    return Ok(());
                }
                if add.0 == 22 || add.0 == 23 {
                    self.0 = 0;
                    return Ok(());
                }
                if add.0 == 24 {
                    let bytes = match decoder.reader.read_exact(1) {
                        Ok(value) => value,
                        Err(err) => return Err(map_io_error(err)),
                    };
                    if bytes[0] < 32 {
                        return Err(Unmarshal_Error::Decode_Data(
                            Decode_Data_Error::Bad_Argument,
                        ));
                    }
                    self.0 = bytes[0];
                    return Ok(());
                }
                if add.0 == 25 || add.0 == 26 || add.0 == 27 {
                    let width: usize = match add.0 {
                        25 => 2,
                        26 => 4,
                        _ => 8,
                    };
                    let r = decoder.reader.read_exact(width);
                    match r {
                        Ok(_) => {}
                        Err(err) => return Err(map_io_error(err)),
                    }
                    return Err(unsupported::<Simple>(header, add));
                }
                if add.0 == 31 {
                    return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
                }
                if add.0 == 28 || add.0 == 29 || add.0 == 30 {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Bad_Argument,
                    ));
                }
                return Err(unsupported::<Simple>(header, add));
            }
            Major::Unsigned => return Err(unsupported::<Simple>(header, add)),
            Major::Negative => return Err(unsupported::<Simple>(header, add)),
            Major::Bytes => return Err(unsupported::<Simple>(header, add)),
            Major::Text => return Err(unsupported::<Simple>(header, add)),
            Major::Array => return Err(unsupported::<Simple>(header, add)),
            Major::Map => return Err(unsupported::<Simple>(header, add)),
        }
    }
}

impl Cbor_Unmarshal for char {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        let split = header_split(header);
        let maj = split.0;
        let add = split.1;
        match maj {
            Major::Tag => return discard_tag(self, decoder, header, add, depth),
            Major::Text => {
                let result = decode_bytes_for_tag(decoder, add, Major::Text);
                let bytes = match result {
                    Ok(value) => value,
                    Err(err) => return Err(map_decode_error(err)),
                };
                let text = match std::str::from_utf8(&bytes) {
                    Ok(value) => value,
                    Err(_) => return Err(unsupported::<char>(header, add)),
                };
                let mut chars = text.chars();
                let first = match chars.next() {
                    Some(value) => value,
                    None => return Err(unsupported::<char>(header, add)),
                };
                if chars.next().is_some() {
                    return Err(unsupported::<char>(header, add));
                }
                *self = first;
                return Ok(());
            }
            Major::Other => {
                if add == Add::Nil || add == Add::Undefined {
                    *self = '\0';
                    return Ok(());
                }
                if add == Add::Break {
                    return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
                }
                return Err(unsupported::<char>(header, add));
            }
            Major::Unsigned => return Err(unsupported::<char>(header, add)),
            Major::Negative => return Err(unsupported::<char>(header, add)),
            Major::Bytes => return Err(unsupported::<char>(header, add)),
            Major::Array => return Err(unsupported::<char>(header, add)),
            Major::Map => return Err(unsupported::<char>(header, add)),
        }
    }
}

impl Cbor_Unmarshal for String {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        let split = header_split(header);
        let maj = split.0;
        let add = split.1;
        match maj {
            Major::Tag => return discard_tag(self, decoder, header, add, depth),
            Major::Bytes => {
                let result = decode_bytes_for_tag(decoder, add, Major::Bytes);
                let bytes = match result {
                    Ok(value) => value,
                    Err(err) => return Err(map_decode_error(err)),
                };
                *self = bytes_to_text(bytes);
                return Ok(());
            }
            Major::Text => {
                let result = decode_bytes_for_tag(decoder, add, Major::Text);
                let bytes = match result {
                    Ok(value) => value,
                    Err(err) => return Err(map_decode_error(err)),
                };
                *self = bytes_to_text(bytes);
                return Ok(());
            }
            Major::Other => {
                if add == Add::Nil || add == Add::Undefined {
                    self.clear();
                    return Ok(());
                }
                return scalar_unsupported::<String>(decoder, header);
            }
            Major::Unsigned => return scalar_unsupported::<String>(decoder, header),
            Major::Negative => return scalar_unsupported::<String>(decoder, header),
            Major::Array => return scalar_unsupported::<String>(decoder, header),
            Major::Map => return scalar_unsupported::<String>(decoder, header),
        }
    }
}

impl Cbor_Unmarshal for Bytes {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        let split = header_split(header);
        let maj = split.0;
        let add = split.1;
        match maj {
            Major::Tag => return discard_tag(self, decoder, header, add, depth),
            Major::Bytes => {
                let result = decode_bytes_for_tag(decoder, add, Major::Bytes);
                let bytes = match result {
                    Ok(value) => value,
                    Err(err) => return Err(map_decode_error(err)),
                };
                self.data = bytes;
                return Ok(());
            }
            Major::Other => {
                if add == Add::Nil || add == Add::Undefined {
                    self.data.clear();
                    return Ok(());
                }
                return scalar_unsupported::<Bytes>(decoder, header);
            }
            Major::Unsigned => return scalar_unsupported::<Bytes>(decoder, header),
            Major::Negative => return scalar_unsupported::<Bytes>(decoder, header),
            Major::Text => return scalar_unsupported::<Bytes>(decoder, header),
            Major::Array => return scalar_unsupported::<Bytes>(decoder, header),
            Major::Map => return scalar_unsupported::<Bytes>(decoder, header),
        }
    }
}

impl<T: Cbor_Unmarshal + Default + 'static> Cbor_Unmarshal for Vec<T> {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        if header == Header::Break {
            return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
        }
        if is_nil_header(header) {
            self.clear();
            return Ok(());
        }
        let split = header_split(header);
        let maj = split.0;
        let add = split.1;
        match maj {
            Major::Tag => return discard_tag(self, decoder, header, add, depth),
            Major::Array => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let len_result = unmarshal_container_len(decoder, add, std::mem::size_of::<T>());
                let len_info = match len_result {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                let n = len_info.0;
                let scap = len_info.1;
                self.clear();
                if scap > 0 {
                    match self.try_reserve(scap) {
                        Ok(()) => {}
                        Err(_) => {
                            return Err(Unmarshal_Error::Allocator(Allocator_Error::Out_Of_Memory))
                        }
                    }
                }
                let mut idx: isize = 0;
                while n == -1 || idx < n {
                    let elem_hdr = match unmarshal_next_header(decoder) {
                        Ok(value) => value,
                        Err(err) => return Err(err),
                    };
                    if n == -1 && elem_hdr == Header::Break {
                        break;
                    }
                    self.push(T::default());
                    let last_index = self.len() - 1;
                    let r = self[last_index].cbor_unmarshal(decoder, elem_hdr, depth + 1);
                    match r {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                    idx += 1;
                }
                if decoder.flags.contains(Decoder_Flag::Shrink_Excess) {
                    self.shrink_to_fit();
                }
                return Ok(());
            }
            Major::Unsigned => return Err(unsupported::<Vec<T>>(header, add)),
            Major::Negative => return Err(unsupported::<Vec<T>>(header, add)),
            Major::Bytes => return Err(unsupported::<Vec<T>>(header, add)),
            Major::Text => return Err(unsupported::<Vec<T>>(header, add)),
            Major::Map => return Err(unsupported::<Vec<T>>(header, add)),
            Major::Other => return Err(unsupported::<Vec<T>>(header, add)),
        }
    }
}

impl<T: Cbor_Unmarshal + Default, const N: usize> Cbor_Unmarshal for [T; N] {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        if header == Header::Break {
            return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
        }
        if is_nil_header(header) {
            let mut i: usize = 0;
            while i < N {
                self[i] = T::default();
                i += 1;
            }
            return Ok(());
        }
        let split = header_split(header);
        let maj = split.0;
        let add = split.1;
        match maj {
            Major::Tag => return discard_tag(self, decoder, header, add, depth),
            Major::Array => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let len_result = unmarshal_container_len(decoder, add, std::mem::size_of::<T>());
                let len_info = match len_result {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                let n = len_info.0;
                if n > N as isize {
                    return Err(unsupported::<[T; N]>(header, Add(0)));
                }
                let mut reset: usize = 0;
                while reset < N {
                    self[reset] = T::default();
                    reset += 1;
                }
                let mut idx: isize = 0;
                while n == -1 || idx < n {
                    let elem_hdr = match unmarshal_next_header(decoder) {
                        Ok(value) => value,
                        Err(err) => return Err(err),
                    };
                    if n == -1 && elem_hdr == Header::Break {
                        break;
                    }
                    if idx >= N as isize {
                        return Err(unsupported::<[T; N]>(header, Add(0)));
                    }
                    let r = self[idx as usize].cbor_unmarshal(decoder, elem_hdr, depth + 1);
                    match r {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                    idx += 1;
                }
                return Ok(());
            }
            Major::Unsigned => return Err(unsupported::<[T; N]>(header, add)),
            Major::Negative => return Err(unsupported::<[T; N]>(header, add)),
            Major::Bytes => return Err(unsupported::<[T; N]>(header, add)),
            Major::Text => return Err(unsupported::<[T; N]>(header, add)),
            Major::Map => return Err(unsupported::<[T; N]>(header, add)),
            Major::Other => return Err(unsupported::<[T; N]>(header, add)),
        }
    }
}

impl<T: Cbor_Unmarshal + Default + 'static> Cbor_Unmarshal for Option<T> {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        if header == Header::Break {
            return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
        }
        if is_nil_header(header) {
            *self = None;
            return Ok(());
        }
        let split = header_split(header);
        let maj = split.0;
        let add = split.1;
        if maj == Major::Tag {
            return discard_tag(self, decoder, header, add, depth);
        }
        if self.is_none() {
            *self = Some(T::default());
        }
        let inner = match self {
            Some(value) => value,
            None => {
                return Err(Unmarshal_Error::Unmarshal_Data(
                    Unmarshal_Data_Error::Invalid_Parameter,
                ))
            }
        };
        return inner.cbor_unmarshal(decoder, header, depth);
    }
}

impl Cbor_Unmarshal for Nil {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        if header == Header::Break {
            return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
        }
        let split = header_split(header);
        if split.0 == Major::Tag {
            return discard_tag(self, decoder, header, split.1, depth);
        }
        if split.0 == Major::Other && (split.1 == Add::Nil || split.1 == Add::Undefined) {
            *self = Nil;
            return Ok(());
        }
        return Err(unsupported::<Nil>(header, split.1));
    }
}

impl Cbor_Unmarshal for Undefined {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        if header == Header::Break {
            return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
        }
        let split = header_split(header);
        if split.0 == Major::Tag {
            return discard_tag(self, decoder, header, split.1, depth);
        }
        if split.0 == Major::Other && (split.1 == Add::Nil || split.1 == Add::Undefined) {
            *self = Undefined;
            return Ok(());
        }
        return Err(unsupported::<Undefined>(header, split.1));
    }
}

impl Cbor_Unmarshal for Value {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        let result = decode_from_decoder_with_header(decoder, Some(header), depth);
        let value = match result {
            Ok(value) => value,
            Err(err) => return Err(map_decode_error(err)),
        };
        *self = value;
        return Ok(());
    }
}

impl Cbor_Unmarshal for Map {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        if header == Header::Break {
            return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
        }
        if is_nil_header(header) {
            self.entries.clear();
            return Ok(());
        }
        let split = header_split(header);
        let maj = split.0;
        let add = split.1;
        match maj {
            Major::Tag => return discard_tag(self, decoder, header, add, depth),
            Major::Map => {
                let result = decode_from_decoder_with_header(decoder, Some(header), depth);
                let value = match result {
                    Ok(value) => value,
                    Err(err) => return Err(map_decode_error(err)),
                };
                match value {
                    Value::Map(map) => {
                        *self = map;
                        return Ok(());
                    }
                    Value::U8(_) => return Err(unsupported::<Map>(header, add)),
                    Value::U16(_) => return Err(unsupported::<Map>(header, add)),
                    Value::U32(_) => return Err(unsupported::<Map>(header, add)),
                    Value::U64(_) => return Err(unsupported::<Map>(header, add)),
                    Value::Negative_U8(_) => return Err(unsupported::<Map>(header, add)),
                    Value::Negative_U16(_) => return Err(unsupported::<Map>(header, add)),
                    Value::Negative_U32(_) => return Err(unsupported::<Map>(header, add)),
                    Value::Negative_U64(_) => return Err(unsupported::<Map>(header, add)),
                    Value::Bytes(_) => return Err(unsupported::<Map>(header, add)),
                    Value::Text(_) => return Err(unsupported::<Map>(header, add)),
                    Value::Array(_) => return Err(unsupported::<Map>(header, add)),
                    Value::Tag(_) => return Err(unsupported::<Map>(header, add)),
                    Value::Simple(_) => return Err(unsupported::<Map>(header, add)),
                    Value::F16(_) => return Err(unsupported::<Map>(header, add)),
                    Value::F32(_) => return Err(unsupported::<Map>(header, add)),
                    Value::F64(_) => return Err(unsupported::<Map>(header, add)),
                    Value::Bool(_) => return Err(unsupported::<Map>(header, add)),
                    Value::Undefined(_) => return Err(unsupported::<Map>(header, add)),
                    Value::Nil(_) => return Err(unsupported::<Map>(header, add)),
                }
            }
            Major::Unsigned => return Err(unsupported::<Map>(header, add)),
            Major::Negative => return Err(unsupported::<Map>(header, add)),
            Major::Bytes => return Err(unsupported::<Map>(header, add)),
            Major::Text => return Err(unsupported::<Map>(header, add)),
            Major::Array => return Err(unsupported::<Map>(header, add)),
            Major::Other => return Err(unsupported::<Map>(header, add)),
        }
    }
}

fn unmarshal_generic_map<K, V>(
    target: &mut HashMap<K, V>,
    decoder: &mut Decoder<'_>,
    header: Header,
    depth: usize,
) -> Result<(), Unmarshal_Error>
where
    K: Cbor_Unmarshal + Default + Clone + Eq + Hash + 'static,
    V: Cbor_Unmarshal + Default + 'static,
{
    if header == Header::Break {
        return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
    }
    if is_nil_header(header) {
        target.clear();
        return Ok(());
    }
    let split = header_split(header);
    let maj = split.0;
    let add = split.1;
    match maj {
        Major::Tag => return discard_tag(target, decoder, header, add, depth),
        Major::Map => {
            if depth >= MAX_DEPTH {
                return Err(Unmarshal_Error::Decode_Data(
                    Decode_Data_Error::Max_Depth_Exceeded,
                ));
            }
            let elem_size = std::mem::size_of::<K>() + std::mem::size_of::<V>();
            let len_result = unmarshal_container_len(decoder, add, elem_size);
            let len_info = match len_result {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            let n = len_info.0;
            let scap = len_info.1;
            if scap > 0 {
                match target.try_reserve(scap) {
                    Ok(()) => {}
                    Err(_) => {
                        return Err(Unmarshal_Error::Allocator(Allocator_Error::Out_Of_Memory))
                    }
                }
            }
            let allow_dup = decoder.flags.contains(Decoder_Flag::Allow_Duplicate_Fields);
            let mut seen: Vec<K> = Vec::new();
            let mut idx: isize = 0;
            while n == -1 || idx < n {
                let key_hdr = match unmarshal_next_header(decoder) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                if n == -1 && key_hdr == Header::Break {
                    break;
                }
                let mut key = K::default();
                let kr = key.cbor_unmarshal(decoder, key_hdr, depth + 1);
                match kr {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
                let mut duplicate = false;
                for prev in &seen {
                    if *prev == key {
                        duplicate = true;
                        break;
                    }
                }
                if duplicate {
                    if !allow_dup {
                        return Err(Unmarshal_Error::Unmarshal_Data(
                            Unmarshal_Data_Error::Multiple_Use_Field,
                        ));
                    }
                    let skip_result = unmarshal_skip_next(decoder, depth + 1);
                    match skip_result {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                    idx += 1;
                    continue;
                }
                seen.push(key.clone());
                if !target.contains_key(&key) {
                    target.insert(key.clone(), V::default());
                }
                let entry = match target.get_mut(&key) {
                    Some(value) => value,
                    None => {
                        return Err(Unmarshal_Error::Unmarshal_Data(
                            Unmarshal_Data_Error::Invalid_Parameter,
                        ))
                    }
                };
                let value_hdr = match unmarshal_next_header(decoder) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };
                let vr = entry.cbor_unmarshal(decoder, value_hdr, depth + 1);
                match vr {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
                idx += 1;
            }
            return Ok(());
        }
        Major::Unsigned => return Err(unsupported::<HashMap<K, V>>(header, add)),
        Major::Negative => return Err(unsupported::<HashMap<K, V>>(header, add)),
        Major::Bytes => return Err(unsupported::<HashMap<K, V>>(header, add)),
        Major::Text => return Err(unsupported::<HashMap<K, V>>(header, add)),
        Major::Array => return Err(unsupported::<HashMap<K, V>>(header, add)),
        Major::Other => return Err(unsupported::<HashMap<K, V>>(header, add)),
    }
}

impl<K, V> Cbor_Unmarshal for HashMap<K, V>
where
    K: Cbor_Unmarshal + Default + Clone + Eq + Hash + 'static,
    V: Cbor_Unmarshal + Default + 'static,
{
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        return unmarshal_generic_map(self, decoder, header, depth);
    }
}

impl<K, V> Cbor_Unmarshal for BTreeMap<K, V>
where
    K: Cbor_Unmarshal + Default + Clone + Ord + 'static,
    V: Cbor_Unmarshal + Default + 'static,
{
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        if header == Header::Break {
            return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
        }
        if is_nil_header(header) {
            self.clear();
            return Ok(());
        }
        let split = header_split(header);
        let maj = split.0;
        let add = split.1;
        if maj == Major::Tag {
            return discard_tag(self, decoder, header, add, depth);
        }
        if maj != Major::Map {
            return Err(unsupported::<BTreeMap<K, V>>(header, add));
        }
        if depth >= MAX_DEPTH {
            return Err(Unmarshal_Error::Decode_Data(
                Decode_Data_Error::Max_Depth_Exceeded,
            ));
        }
        let elem_size = std::mem::size_of::<K>() + std::mem::size_of::<V>();
        let len_result = unmarshal_container_len(decoder, add, elem_size);
        let len_info = match len_result {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let n = len_info.0;
        let allow_dup = decoder.flags.contains(Decoder_Flag::Allow_Duplicate_Fields);
        let mut seen: Vec<K> = Vec::new();
        let mut idx: isize = 0;
        while n == -1 || idx < n {
            let key_hdr = match unmarshal_next_header(decoder) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            if n == -1 && key_hdr == Header::Break {
                break;
            }
            let mut key = K::default();
            let kr = key.cbor_unmarshal(decoder, key_hdr, depth + 1);
            match kr {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            let mut duplicate = false;
            for prev in &seen {
                if *prev == key {
                    duplicate = true;
                    break;
                }
            }
            if duplicate {
                if !allow_dup {
                    return Err(Unmarshal_Error::Unmarshal_Data(
                        Unmarshal_Data_Error::Multiple_Use_Field,
                    ));
                }
                let skip_result = unmarshal_skip_next(decoder, depth + 1);
                match skip_result {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
                idx += 1;
                continue;
            }
            seen.push(key.clone());
            if !self.contains_key(&key) {
                self.insert(key.clone(), V::default());
            }
            let entry = match self.get_mut(&key) {
                Some(value) => value,
                None => {
                    return Err(Unmarshal_Error::Unmarshal_Data(
                        Unmarshal_Data_Error::Invalid_Parameter,
                    ))
                }
            };
            let value_hdr = match unmarshal_next_header(decoder) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            let vr = entry.cbor_unmarshal(decoder, value_hdr, depth + 1);
            match vr {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            idx += 1;
        }
        return Ok(());
    }
}

impl<T: Cbor_Unmarshal + Default + 'static> Cbor_Unmarshal for Box<T> {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        return (**self).cbor_unmarshal(decoder, header, depth);
    }
}

impl Cbor_Unmarshal for Tag {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        if header == Header::Break {
            return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
        }
        if is_nil_header(header) {
            *self = Tag::default();
            return Ok(());
        }
        let split = header_split(header);
        let maj = split.0;
        let add = split.1;
        if maj != Major::Tag {
            return Err(unsupported::<Tag>(header, add));
        }
        let tag = match unmarshal_tag_struct(decoder, add, depth) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        *self = tag;
        return Ok(());
    }
}

fn unmarshal_tag_struct(
    decoder: &mut Decoder<'_>,
    add: Add,
    depth: usize,
) -> Result<Tag, Unmarshal_Error> {
    if depth >= MAX_DEPTH {
        return Err(Unmarshal_Error::Decode_Data(
            Decode_Data_Error::Max_Depth_Exceeded,
        ));
    }
    let nr_result = decode_uint_as_u64(decoder, add);
    let number = match nr_result {
        Ok(value) => value,
        Err(err) => return Err(map_decode_error(err)),
    };
    if number == crate::tags::TAG_SELF_DESCRIBED_CBOR {
        let inner_result = decode_from_decoder_with_header(decoder, None, depth + 1);
        match inner_result {
            Ok(_) => {}
            Err(err) => return Err(map_decode_error(err)),
        }
        return Err(Unmarshal_Error::Decode_Data(
            Decode_Data_Error::Bad_Tag_Value,
        ));
    }
    let value_result = decode_from_decoder_with_header(decoder, None, depth + 1);
    let value = match value_result {
        Ok(v) => v,
        Err(err) => return Err(map_decode_error(err)),
    };
    return Ok(Tag { number, value });
}

/// Unmarshals from bytes into `target`.
pub fn unmarshal_from_bytes<T: Cbor_Unmarshal>(
    data: &[u8],
    target: &mut T,
    flags: Decoder_Flags,
) -> Result<(), Unmarshal_Error> {
    let d = Decoder {
        max_pre_alloc: DEFAULT_MAX_PRE_ALLOC,
        flags,
        reader: crate::coding::Reader::new(data),
    };
    return unmarshal_from_decoder(d, target);
}

/// Unmarshals from a UTF-8 string's bytes into `target`.
pub fn unmarshal_from_string<T: Cbor_Unmarshal>(
    s: &str,
    target: &mut T,
    flags: Decoder_Flags,
) -> Result<(), Unmarshal_Error> {
    return unmarshal_from_bytes(s.as_bytes(), target, flags);
}

/// Alias of [`unmarshal_from_bytes`].
pub fn unmarshal<T: Cbor_Unmarshal>(
    data: &[u8],
    target: &mut T,
    flags: Decoder_Flags,
) -> Result<(), Unmarshal_Error> {
    return unmarshal_from_bytes(data, target, flags);
}

/// Unmarshals from a [`crate::coding::Reader`] cursor into `target`.
pub fn unmarshal_from_reader<T: Cbor_Unmarshal>(
    reader: crate::coding::Reader<'_>,
    target: &mut T,
    flags: Decoder_Flags,
) -> Result<(), Unmarshal_Error> {
    let d = Decoder {
        max_pre_alloc: DEFAULT_MAX_PRE_ALLOC,
        flags,
        reader,
    };
    return unmarshal_from_decoder(d, target);
}

/// Unmarshals from an existing [`Decoder`] into `target`.
pub fn unmarshal_from_decoder<T: Cbor_Unmarshal>(
    mut d: Decoder<'_>,
    target: &mut T,
) -> Result<(), Unmarshal_Error> {
    if d.max_pre_alloc <= 0 {
        d.max_pre_alloc = DEFAULT_MAX_PRE_ALLOC;
    }
    let hdr = match unmarshal_next_header(&mut d) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    return target.cbor_unmarshal(&mut d, hdr, 0);
}
