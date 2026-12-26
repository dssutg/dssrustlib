//! Typed marshalling.
//! Here [`Cbor_Marshal`] is the concrete boundary: each type produces a [`Value`], and the normal encoder writes it with the requested flags (including deterministic map sorting). This keeps the observable encoding identical for all encoded values while replacing runtime reflection with explicit trait impls.

use crate::coding::Encoder_Flags;
use crate::coding::{encode_into_bytes, encode_into_encoder, Encoder};
use crate::float16::f16;
use crate::value::{
    encode_to_marshal_err, Add, Bytes, Encode_Data_Error, Encode_Error, Header, Map, Map_Entry,
    Marshal_Error, Negative_U16, Negative_U32, Negative_U64, Negative_U8, Nil, Simple, Tag,
    Undefined, Unsupported_Type_Error, Value,
};
use std::any::TypeId;
use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;

/// A type that can be marshalled to a CBOR [`Value`].
pub trait Cbor_Marshal {
    /// Builds the CBOR value representation of `self`.
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error>;
}

impl Cbor_Marshal for Value {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Ok(self.clone());
    }
}

impl Cbor_Marshal for Tag {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Ok(Value::Tag(Box::new(self.clone())));
    }
}

impl<T: Cbor_Marshal + ?Sized> Cbor_Marshal for Box<T> {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return (**self).cbor_marshal();
    }
}

impl<T: 'static> Cbor_Marshal for *const T {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Err(Marshal_Error::Unsupported(Unsupported_Type_Error {
            id: TypeId::of::<Self>(),
            hdr: Header(0),
            add: Add(0),
        }));
    }
}

impl<T: 'static> Cbor_Marshal for *mut T {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Err(Marshal_Error::Unsupported(Unsupported_Type_Error {
            id: TypeId::of::<Self>(),
            hdr: Header(0),
            add: Add(0),
        }));
    }
}

impl Cbor_Marshal for u8 {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Ok(Value::U8(*self));
    }
}
impl Cbor_Marshal for u16 {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Ok(Value::U16(*self));
    }
}
impl Cbor_Marshal for u32 {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Ok(Value::U32(*self));
    }
}
impl Cbor_Marshal for u64 {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Ok(Value::U64(*self));
    }
}
impl Cbor_Marshal for u128 {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        if *self > (u64::MAX as u128) {
            return Err(Marshal_Error::Encode_Data(Encode_Data_Error::Int_Too_Big));
        }
        return Ok(Value::U64(*self as u64));
    }
}
impl Cbor_Marshal for usize {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Ok(Value::U64(*self as u64));
    }
}
impl Cbor_Marshal for i8 {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        if *self < 0 {
            return Ok(Value::Negative_U8(Negative_U8((!*self) as u8)));
        }
        return Ok(Value::U8(*self as u8));
    }
}
impl Cbor_Marshal for i16 {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        if *self < 0 {
            return Ok(Value::Negative_U16(Negative_U16((!*self) as u16)));
        }
        return Ok(Value::U16(*self as u16));
    }
}
impl Cbor_Marshal for i32 {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        if *self < 0 {
            return Ok(Value::Negative_U32(Negative_U32((!*self) as u32)));
        }
        return Ok(Value::U32(*self as u32));
    }
}
impl Cbor_Marshal for i64 {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        if *self < 0 {
            return Ok(Value::Negative_U64(Negative_U64((!*self) as u64)));
        }
        return Ok(Value::U64(*self as u64));
    }
}
impl Cbor_Marshal for isize {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        let v = *self as i64;
        if v < 0 {
            return Ok(Value::Negative_U64(Negative_U64((!v) as u64)));
        }
        return Ok(Value::U64(v as u64));
    }
}
impl Cbor_Marshal for i128 {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        if *self < 0 {
            let unsigned = (!*self) as u128;
            if unsigned > (u64::MAX as u128) {
                return Err(Marshal_Error::Encode_Data(Encode_Data_Error::Int_Too_Big));
            }
            return Ok(Value::Negative_U64(Negative_U64(unsigned as u64)));
        }
        if *self as u128 > (u64::MAX as u128) {
            return Err(Marshal_Error::Encode_Data(Encode_Data_Error::Int_Too_Big));
        }
        return Ok(Value::U64(*self as u64));
    }
}
impl Cbor_Marshal for Negative_U8 {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Ok(Value::Negative_U8(*self));
    }
}
impl Cbor_Marshal for Negative_U16 {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Ok(Value::Negative_U16(*self));
    }
}
impl Cbor_Marshal for Negative_U32 {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Ok(Value::Negative_U32(*self));
    }
}
impl Cbor_Marshal for Negative_U64 {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Ok(Value::Negative_U64(*self));
    }
}

impl Cbor_Marshal for f16 {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Ok(Value::F16(*self));
    }
}
impl Cbor_Marshal for f32 {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Ok(Value::F32(*self));
    }
}
impl Cbor_Marshal for f64 {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Ok(Value::F64(*self));
    }
}
impl Cbor_Marshal for bool {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Ok(Value::Bool(*self));
    }
}
impl Cbor_Marshal for Simple {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Ok(Value::Simple(*self));
    }
}
impl Cbor_Marshal for char {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Ok(Value::Text((*self).to_string()));
    }
}
impl Cbor_Marshal for str {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Ok(Value::Text(self.to_string()));
    }
}
impl Cbor_Marshal for String {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Ok(Value::Text(self.clone()));
    }
}
impl Cbor_Marshal for Bytes {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Ok(Value::Bytes(self.clone()));
    }
}
impl Cbor_Marshal for Map {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Ok(Value::Map(self.clone()));
    }
}
impl Cbor_Marshal for Nil {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Ok(Value::Nil(Nil));
    }
}
impl Cbor_Marshal for Undefined {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        return Ok(Value::Undefined(Undefined));
    }
}

impl<T: Cbor_Marshal> Cbor_Marshal for Vec<T> {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        let mut items: Vec<Value> = Vec::new();
        match items.try_reserve(self.len()) {
            Ok(()) => {}
            Err(_) => {
                return Err(Marshal_Error::Allocator(
                    crate::value::Allocator_Error::Out_Of_Memory,
                ))
            }
        }
        for item in self {
            let value = match item.cbor_marshal() {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            items.push(value);
        }
        return Ok(Value::Array(items));
    }
}

impl<T: Cbor_Marshal, const N: usize> Cbor_Marshal for [T; N] {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        let mut items: Vec<Value> = Vec::new();
        match items.try_reserve(N) {
            Ok(()) => {}
            Err(_) => {
                return Err(Marshal_Error::Allocator(
                    crate::value::Allocator_Error::Out_Of_Memory,
                ))
            }
        }
        for item in self {
            let value = match item.cbor_marshal() {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            items.push(value);
        }
        return Ok(Value::Array(items));
    }
}

impl<K, V> Cbor_Marshal for HashMap<K, V>
where
    K: Cbor_Marshal + Eq + Hash,
    V: Cbor_Marshal,
{
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        let mut entries: Vec<Map_Entry> = Vec::new();
        match entries.try_reserve(self.len()) {
            Ok(()) => {}
            Err(_) => {
                return Err(Marshal_Error::Allocator(
                    crate::value::Allocator_Error::Out_Of_Memory,
                ))
            }
        }
        for key in self.keys() {
            let value = match self.get(key) {
                Some(v) => v,
                None => continue,
            };
            let cbor_key = match key.cbor_marshal() {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            let cbor_value = match value.cbor_marshal() {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            entries.push(Map_Entry {
                key: cbor_key,
                value: cbor_value,
            });
        }
        return Ok(Value::Map(Map::new(entries)));
    }
}

impl<K, V> Cbor_Marshal for BTreeMap<K, V>
where
    K: Cbor_Marshal + Ord,
    V: Cbor_Marshal,
{
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        let mut entries: Vec<Map_Entry> = Vec::new();
        match entries.try_reserve(self.len()) {
            Ok(()) => {}
            Err(_) => {
                return Err(Marshal_Error::Allocator(
                    crate::value::Allocator_Error::Out_Of_Memory,
                ))
            }
        }
        for key in self.keys() {
            let value = match self.get(key) {
                Some(v) => v,
                None => continue,
            };
            let cbor_key = match key.cbor_marshal() {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            let cbor_value = match value.cbor_marshal() {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            entries.push(Map_Entry {
                key: cbor_key,
                value: cbor_value,
            });
        }
        return Ok(Value::Map(Map::new(entries)));
    }
}

impl<T: Cbor_Marshal> Cbor_Marshal for Option<T> {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        match self {
            Some(value) => return value.cbor_marshal(),
            None => return Ok(Value::Nil(Nil)),
        }
    }
}

/// Marshals a typed value into a newly allocated CBOR byte vector.
pub fn marshal<T: Cbor_Marshal + ?Sized>(
    value: &T,
    flags: Encoder_Flags,
) -> Result<Vec<u8>, Marshal_Error> {
    let cbor_value = match value.cbor_marshal() {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let result = encode_into_bytes(&cbor_value, flags);
    match result {
        Ok(bytes) => return Ok(bytes),
        Err(err) => return Err(encode_to_marshal_err(err)),
    }
}

///
pub fn marshal_into_bytes<T: Cbor_Marshal + ?Sized>(
    value: &T,
    flags: Encoder_Flags,
) -> Result<Vec<u8>, Marshal_Error> {
    return marshal(value, flags);
}

/// Marshals a typed value into an existing byte vector.
pub fn marshal_into_vec<T: Cbor_Marshal + ?Sized>(
    out: &mut Vec<u8>,
    value: &T,
    flags: Encoder_Flags,
) -> Result<(), Marshal_Error> {
    let cbor_value = match value.cbor_marshal() {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let result = crate::coding::encode_into_vec(out, &cbor_value, flags);
    match result {
        Ok(()) => return Ok(()),
        Err(err) => return Err(encode_to_marshal_err(err)),
    }
}

/// Marshals a typed value into a byte vector writer (writer/stream alias).
pub fn marshal_into_writer<T: Cbor_Marshal + ?Sized>(
    writer: &mut Vec<u8>,
    value: &T,
    flags: Encoder_Flags,
) -> Result<(), Marshal_Error> {
    return marshal_into_vec(writer, value, flags);
}

/// Marshals a typed value into a byte vector builder (builder alias).
pub fn marshal_into_builder<T: Cbor_Marshal + ?Sized>(
    builder: &mut Vec<u8>,
    value: &T,
    flags: Encoder_Flags,
) -> Result<(), Marshal_Error> {
    return marshal_into_vec(builder, value, flags);
}

/// Marshals a typed value using an existing [`Encoder`].
pub fn marshal_into_encoder<T: Cbor_Marshal + ?Sized>(
    encoder: &mut Encoder<'_>,
    value: &T,
) -> Result<(), Marshal_Error> {
    let cbor_value = match value.cbor_marshal() {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let result = encode_into_encoder(encoder, &cbor_value);
    match result {
        Ok(()) => return Ok(()),
        Err(err) => return Err(encode_to_marshal_err(err)),
    }
}

/// Ensures `encode_to_marshal_err` remains linked in documentation builds.
pub fn encode_error_to_marshal(err: Encode_Error) -> Marshal_Error {
    return encode_to_marshal_err(err);
}
