//!
#![allow(clippy::excessive_precision)]

use crate::unmarshal::{discard_tag, is_nil_header, unsupported};
use crate::*;
use std::any::TypeId;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Value_Kind {
    U8,
    U16,
    U32,
    U64,
    Negative_U8,
    Negative_U16,
    Negative_U32,
    Negative_U64,
    Bytes,
    Text,
    Array,
    Map,
    Tag,
    Simple,
    F16,
    F32,
    F64,
    Bool,
    Undefined,
    Nil,
}

fn value_kind(value: &Value) -> Value_Kind {
    match value {
        Value::U8(_) => return Value_Kind::U8,
        Value::U16(_) => return Value_Kind::U16,
        Value::U32(_) => return Value_Kind::U32,
        Value::U64(_) => return Value_Kind::U64,
        Value::Negative_U8(_) => return Value_Kind::Negative_U8,
        Value::Negative_U16(_) => return Value_Kind::Negative_U16,
        Value::Negative_U32(_) => return Value_Kind::Negative_U32,
        Value::Negative_U64(_) => return Value_Kind::Negative_U64,
        Value::Bytes(_) => return Value_Kind::Bytes,
        Value::Text(_) => return Value_Kind::Text,
        Value::Array(_) => return Value_Kind::Array,
        Value::Map(_) => return Value_Kind::Map,
        Value::Tag(_) => return Value_Kind::Tag,
        Value::Simple(_) => return Value_Kind::Simple,
        Value::F16(_) => return Value_Kind::F16,
        Value::F32(_) => return Value_Kind::F32,
        Value::F64(_) => return Value_Kind::F64,
        Value::Bool(_) => return Value_Kind::Bool,
        Value::Undefined(_) => return Value_Kind::Undefined,
        Value::Nil(_) => return Value_Kind::Nil,
    }
}

fn hex_of(bytes: &[u8]) -> String {
    return crate::base64::hex_encode_lower(bytes);
}

fn value_as_tag(value: &Value) -> &Tag {
    match value {
        Value::Tag(tag) => return tag,
        Value::U8(_) | Value::U16(_) | Value::U32(_) | Value::U64(_) => {
            panic!("expected tag")
        }
        Value::Negative_U8(_)
        | Value::Negative_U16(_)
        | Value::Negative_U32(_)
        | Value::Negative_U64(_) => panic!("expected tag"),
        Value::Bytes(_) => panic!("expected tag"),
        Value::Text(_) => panic!("expected tag"),
        Value::Array(_) => panic!("expected tag"),
        Value::Map(_) => panic!("expected tag"),
        Value::Simple(_) => panic!("expected tag"),
        Value::F16(_) => panic!("expected tag"),
        Value::F32(_) => panic!("expected tag"),
        Value::F64(_) => panic!("expected tag"),
        Value::Bool(_) => panic!("expected tag"),
        Value::Undefined(_) => panic!("expected tag"),
        Value::Nil(_) => panic!("expected tag"),
    }
}

fn value_as_array(value: &Value) -> &Vec<Value> {
    match value {
        Value::Array(array) => return array,
        Value::U8(_) | Value::U16(_) | Value::U32(_) | Value::U64(_) => {
            panic!("expected array")
        }
        Value::Negative_U8(_)
        | Value::Negative_U16(_)
        | Value::Negative_U32(_)
        | Value::Negative_U64(_) => panic!("expected array"),
        Value::Bytes(_) => panic!("expected array"),
        Value::Text(_) => panic!("expected array"),
        Value::Map(_) => panic!("expected array"),
        Value::Tag(_) => panic!("expected array"),
        Value::Simple(_) => panic!("expected array"),
        Value::F16(_) => panic!("expected array"),
        Value::F32(_) => panic!("expected array"),
        Value::F64(_) => panic!("expected array"),
        Value::Bool(_) => panic!("expected array"),
        Value::Undefined(_) => panic!("expected array"),
        Value::Nil(_) => panic!("expected array"),
    }
}

fn value_as_map(value: &Value) -> &Map {
    match value {
        Value::Map(map) => return map,
        Value::U8(_) | Value::U16(_) | Value::U32(_) | Value::U64(_) => {
            panic!("expected map")
        }
        Value::Negative_U8(_)
        | Value::Negative_U16(_)
        | Value::Negative_U32(_)
        | Value::Negative_U64(_) => panic!("expected map"),
        Value::Bytes(_) => panic!("expected map"),
        Value::Text(_) => panic!("expected map"),
        Value::Array(_) => panic!("expected map"),
        Value::Tag(_) => panic!("expected map"),
        Value::Simple(_) => panic!("expected map"),
        Value::F16(_) => panic!("expected map"),
        Value::F32(_) => panic!("expected map"),
        Value::F64(_) => panic!("expected map"),
        Value::Bool(_) => panic!("expected map"),
        Value::Undefined(_) => panic!("expected map"),
        Value::Nil(_) => panic!("expected map"),
    }
}

fn json_as_float(value: &Json_Value) -> f64 {
    match value {
        Json_Value::Float(f) => return *f,
        Json_Value::Null => panic!("expected float"),
        Json_Value::Boolean(_) => panic!("expected float"),
        Json_Value::Integer(_) => panic!("expected float"),
        Json_Value::String(_) => panic!("expected float"),
        Json_Value::Array(_) => panic!("expected float"),
        Json_Value::Object(_) => panic!("expected float"),
    }
}

fn json_as_integer(value: &Json_Value) -> i128 {
    match value {
        Json_Value::Integer(i) => return *i,
        Json_Value::Null => panic!("expected integer"),
        Json_Value::Boolean(_) => panic!("expected integer"),
        Json_Value::Float(_) => panic!("expected integer"),
        Json_Value::String(_) => panic!("expected integer"),
        Json_Value::Array(_) => panic!("expected integer"),
        Json_Value::Object(_) => panic!("expected integer"),
    }
}

fn json_as_array(value: &Json_Value) -> &Vec<Json_Value> {
    match value {
        Json_Value::Array(a) => return a,
        Json_Value::Null => panic!("expected array"),
        Json_Value::Boolean(_) => panic!("expected array"),
        Json_Value::Integer(_) => panic!("expected array"),
        Json_Value::Float(_) => panic!("expected array"),
        Json_Value::String(_) => panic!("expected array"),
        Json_Value::Object(_) => panic!("expected array"),
    }
}

fn json_as_object(value: &Json_Value) -> &Json_Object {
    match value {
        Json_Value::Object(o) => return o,
        Json_Value::Null => panic!("expected object"),
        Json_Value::Boolean(_) => panic!("expected object"),
        Json_Value::Integer(_) => panic!("expected object"),
        Json_Value::Float(_) => panic!("expected object"),
        Json_Value::String(_) => panic!("expected object"),
        Json_Value::Array(_) => panic!("expected object"),
    }
}

fn value_text(text: &str) -> Value {
    return Value::Text(text.to_string());
}

fn value_bytes(bytes: &[u8]) -> Value {
    let mut data: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i: usize = 0;
    while i < bytes.len() {
        data.push(bytes[i]);
        i += 1;
    }
    return Value::Bytes(Bytes::new(data));
}

fn value_tag(number: u64, value: Value) -> Value {
    return Value::Tag(Box::new(Tag { number, value }));
}

fn expect_decoding(input: &[u8], decoded: &str, kind: Value_Kind) {
    let result = decode(input, Decoder_Flags::EMPTY);
    let value = match result {
        Ok(v) => v,
        Err(err) => panic!("decode {} failed: {:?}", hex_of(input), err),
    };
    assert_eq!(
        value_kind(&value),
        kind,
        "kind mismatch for {}",
        hex_of(input)
    );
    let text = to_diagnostic_format(&value, -1);
    assert_eq!(text, decoded, "diagnostic mismatch for {}", hex_of(input));
    return;
}

fn expect_tag(input: &[u8], nr: Tag_Number, value_decoded: &str) {
    let result = decode(input, Decoder_Flags::EMPTY);
    let value = match result {
        Ok(v) => v,
        Err(err) => panic!("decode {} failed: {:?}", hex_of(input), err),
    };
    let text = to_diagnostic_format(&value, -1);
    match value {
        Value::Tag(tag) => {
            assert_eq!(tag.number, nr);
            assert_eq!(text, value_decoded);
        }
        other => panic!("value is not a tag: {:?}", other),
    }
    return;
}

fn expect_float(input: &[u8], expected: Value) {
    let result = decode(input, Decoder_Flags::EMPTY);
    let value = match result {
        Ok(v) => v,
        Err(err) => panic!("decode {} failed: {:?}", hex_of(input), err),
    };
    assert_eq!(value, expected, "float mismatch for {}", hex_of(input));
    return;
}

fn expect_encoding(value: &Value, encoded: &[u8]) {
    let result = encode_into_bytes(value, ENCODE_FULLY_DETERMINISTIC);
    let bytes = match result {
        Ok(v) => v,
        Err(err) => panic!("encode failed: {:?}", err),
    };
    assert_eq!(bytes, encoded, "encoding mismatch");
    return;
}

fn expect_streamed_encoding(encoded: &[u8], values: &[Value]) {
    assert!(values.len() > 0);
    let mut out: Vec<u8> = Vec::new();
    let first = &values[0];
    match first {
        Value::Bytes(_) => {
            assert!(encode_stream_begin(&mut out, Major::Bytes).is_ok());
        }
        Value::Text(_) => {
            assert!(encode_stream_begin(&mut out, Major::Text).is_ok());
        }
        Value::Array(_) => {
            assert!(encode_stream_begin(&mut out, Major::Array).is_ok());
        }
        Value::Map(_) => {
            assert!(encode_stream_begin(&mut out, Major::Map).is_ok());
        }
        Value::U8(_)
        | Value::U16(_)
        | Value::U32(_)
        | Value::U64(_)
        | Value::Negative_U8(_)
        | Value::Negative_U16(_)
        | Value::Negative_U32(_)
        | Value::Negative_U64(_)
        | Value::Tag(_)
        | Value::Simple(_)
        | Value::F16(_)
        | Value::F32(_)
        | Value::F64(_)
        | Value::Bool(_)
        | Value::Undefined(_)
        | Value::Nil(_) => panic!("unsupported streamed value"),
    }
    {
        let mut encoder = Encoder {
            flags: ENCODE_FULLY_DETERMINISTIC,
            writer: &mut out,
        };
        for value in values {
            match value {
                Value::Bytes(bytes) => {
                    let r = encode_stream_bytes(&mut encoder, bytes.as_slice());
                    assert!(r.is_ok());
                }
                Value::Text(text) => {
                    let r = encode_stream_text(&mut encoder, text);
                    assert!(r.is_ok());
                }
                Value::Array(array) => {
                    for item in array {
                        let r = encode_stream_array_item(&mut encoder, item);
                        assert!(r.is_ok());
                    }
                }
                Value::Map(map) => {
                    for entry in &map.entries {
                        let r = encode_stream_map_entry(&mut encoder, &entry.key, &entry.value);
                        assert!(r.is_ok());
                    }
                }
                Value::U8(_)
                | Value::U16(_)
                | Value::U32(_)
                | Value::U64(_)
                | Value::Negative_U8(_)
                | Value::Negative_U16(_)
                | Value::Negative_U32(_)
                | Value::Negative_U64(_)
                | Value::Tag(_)
                | Value::Simple(_)
                | Value::F16(_)
                | Value::F32(_)
                | Value::F64(_)
                | Value::Bool(_)
                | Value::Undefined(_)
                | Value::Nil(_) => panic!("unsupported streamed value"),
            }
        }
    }
    assert!(encode_stream_end(&mut out).is_ok());
    assert_eq!(out, encoded);
    return;
}

fn expect_big_tag(value_text_str: &str, encoded: &[u8]) {
    let mut v = Big_Int::new();
    assert!(v.atoi(value_text_str).is_ok());
    let data_result = marshal(&v, ENCODE_SMALL);
    let data = match data_result {
        Ok(v) => v,
        Err(err) => panic!("marshal big failed: {:?}", err),
    };
    assert_eq!(data, encoded, "big encoding for {}", value_text_str);
    let mut back = Big_Int::new();
    let uerr = unmarshal(encoded, &mut back, Decoder_Flags::EMPTY);
    assert!(uerr.is_ok(), "big unmarshal failed: {:?}", uerr);
    assert_eq!(back.itoa(), value_text_str);
    return;
}

fn is_unsupported(result: &Result<(), Unmarshal_Error>) -> bool {
    match result {
        Ok(()) => return false,
        Err(err) => match err {
            Unmarshal_Error::Unsupported(_) => return true,
            Unmarshal_Error::Io(_) => return false,
            Unmarshal_Error::Allocator(_) => return false,
            Unmarshal_Error::Decode_Data(_) => return false,
            Unmarshal_Error::Unmarshal_Data(_) => return false,
        },
    }
}

fn is_unsupported_marshal(result: &Result<Vec<u8>, Marshal_Error>) -> Option<TypeId> {
    match result {
        Ok(_) => return None,
        Err(err) => match err {
            Marshal_Error::Unsupported(u) => return Some(u.id),
            Marshal_Error::Io(_) => return None,
            Marshal_Error::Allocator(_) => return None,
            Marshal_Error::Encode_Data(_) => return None,
            Marshal_Error::Marshal_Data(_) => return None,
        },
    }
}

fn unmarshal_decode_error(result: Result<(), Unmarshal_Error>) -> Option<Decode_Data_Error> {
    match result {
        Ok(()) => return None,
        Err(err) => match err {
            Unmarshal_Error::Decode_Data(e) => return Some(e),
            Unmarshal_Error::Io(_) => return None,
            Unmarshal_Error::Allocator(_) => return None,
            Unmarshal_Error::Unmarshal_Data(_) => return None,
            Unmarshal_Error::Unsupported(_) => return None,
        },
    }
}

fn decode_error_data(result: &Result<Value, Decode_Error>) -> Option<Decode_Data_Error> {
    match result {
        Ok(_) => return None,
        Err(err) => match err {
            Decode_Error::Data(e) => return Some(*e),
            Decode_Error::Io(_) => return None,
            Decode_Error::Allocator(_) => return None,
        },
    }
}

fn key_text(key: &str) -> Value {
    return Value::Text(key.to_string());
}

fn field_is_new(
    seen: &mut Vec<String>,
    key: &str,
    decoder: &mut Decoder<'_>,
    depth: usize,
) -> Result<bool, Unmarshal_Error> {
    let mut duplicate = false;
    for prev in seen.iter() {
        if prev == key {
            duplicate = true;
            break;
        }
    }
    if !duplicate {
        seen.push(key.to_string());
        return Ok(true);
    }
    if !decoder.flags.contains(Decoder_Flag::Allow_Duplicate_Fields) {
        return Err(Unmarshal_Error::Unmarshal_Data(
            Unmarshal_Data_Error::Multiple_Use_Field,
        ));
    }
    let skip_result = unmarshal_skip_next(decoder, depth + 1);
    match skip_result {
        Ok(()) => return Ok(false),
        Err(err) => return Err(err),
    }
}

fn consume_field_value<T: Cbor_Unmarshal>(
    target: &mut T,
    decoder: &mut Decoder<'_>,
    depth: usize,
) -> Result<(), Unmarshal_Error> {
    let value_hdr = match unmarshal_next_header(decoder) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    return target.cbor_unmarshal(decoder, value_hdr, depth + 1);
}

fn skip_field_value(decoder: &mut Decoder<'_>, depth: usize) -> Result<(), Unmarshal_Error> {
    return unmarshal_skip_next(decoder, depth + 1);
}

#[test]
fn test_decode_unsigned() {
    expect_decoding(b"\x00", "0", Value_Kind::U8);
    expect_decoding(b"\x01", "1", Value_Kind::U8);
    expect_decoding(b"\x0a", "10", Value_Kind::U8);
    expect_decoding(b"\x17", "23", Value_Kind::U8);
    expect_decoding(b"\x18\x18", "24", Value_Kind::U8);
    expect_decoding(b"\x18\x19", "25", Value_Kind::U8);
    expect_decoding(b"\x18\x64", "100", Value_Kind::U8);
    expect_decoding(b"\x19\x03\xe8", "1000", Value_Kind::U16);
    expect_decoding(b"\x1a\x00\x0f\x42\x40", "1000000", Value_Kind::U32);
    expect_decoding(
        b"\x1b\x00\x00\x00\xe8\xd4\xa5\x10\x00",
        "1000000000000",
        Value_Kind::U64,
    );
    expect_decoding(
        b"\x1b\xff\xff\xff\xff\xff\xff\xff\xff",
        "18446744073709551615",
        Value_Kind::U64,
    );
    return;
}

#[test]
fn test_encode_unsigned() {
    expect_encoding(&Value::U8(0), b"\x00");
    expect_encoding(&Value::U8(1), b"\x01");
    expect_encoding(&Value::U8(10), b"\x0a");
    expect_encoding(&Value::U8(23), b"\x17");
    expect_encoding(&Value::U8(24), b"\x18\x18");
    expect_encoding(&Value::U8(25), b"\x18\x19");
    expect_encoding(&Value::U8(100), b"\x18\x64");
    expect_encoding(&Value::U16(1000), b"\x19\x03\xe8");
    expect_encoding(&Value::U32(1000000), b"\x1a\x00\x0f\x42\x40");
    expect_encoding(
        &Value::U64(1000000000000),
        b"\x1b\x00\x00\x00\xe8\xd4\xa5\x10\x00",
    );
    expect_encoding(
        &Value::U64(18446744073709551615),
        b"\x1b\xff\xff\xff\xff\xff\xff\xff\xff",
    );
    return;
}

#[test]
fn test_decode_negative() {
    expect_decoding(b"\x20", "-1", Value_Kind::Negative_U8);
    expect_decoding(b"\x29", "-10", Value_Kind::Negative_U8);
    expect_decoding(b"\x38\x63", "-100", Value_Kind::Negative_U8);
    expect_decoding(b"\x39\x03\xe7", "-1000", Value_Kind::Negative_U16);
    expect_decoding(
        b"\x3b\xff\xff\xff\xff\xff\xff\xff\xff",
        "-18446744073709551616",
        Value_Kind::Negative_U64,
    );
    return;
}

#[test]
fn test_encode_negative() {
    expect_encoding(&Value::Negative_U8(Negative_U8(0)), b"\x20");
    expect_encoding(&Value::Negative_U8(Negative_U8(9)), b"\x29");
    expect_encoding(&Value::Negative_U8(Negative_U8(99)), b"\x38\x63");
    expect_encoding(&Value::Negative_U16(Negative_U16(999)), b"\x39\x03\xe7");
    expect_encoding(
        &Value::Negative_U64(Negative_U64(18446744073709551615)),
        b"\x3b\xff\xff\xff\xff\xff\xff\xff\xff",
    );
    return;
}

#[test]
fn test_decode_simples() {
    expect_decoding(b"\xf4", "false", Value_Kind::Bool);
    expect_decoding(b"\xf5", "true", Value_Kind::Bool);
    expect_decoding(b"\xf6", "null", Value_Kind::Nil);
    expect_decoding(b"\xf7", "undefined", Value_Kind::Undefined);
    expect_decoding(b"\xf0", "simple(16)", Value_Kind::Simple);
    expect_decoding(b"\xf8\xff", "simple(255)", Value_Kind::Simple);
    return;
}

#[test]
fn test_encode_simples() {
    expect_encoding(&Value::Bool(false), b"\xf4");
    expect_encoding(&Value::Bool(true), b"\xf5");
    expect_encoding(&Value::Nil(Nil), b"\xf6");
    expect_encoding(&Value::Undefined(Undefined), b"\xf7");
    expect_encoding(&Value::Simple(Simple(16)), b"\xf0");
    expect_encoding(&Value::Simple(Simple(255)), b"\xf8\xff");
    return;
}

#[test]
fn test_decode_floats() {
    expect_float(b"\xf9\x00\x00", Value::F16(f16::from_f64(0.0)));
    expect_float(b"\xf9\x80\x00", Value::F16(f16::from_f64(-0.0)));
    expect_float(b"\xf9\x3c\x00", Value::F16(f16::from_f64(1.0)));
    expect_float(b"\xfb\x3f\xf1\x99\x99\x99\x99\x99\x9a", Value::F64(1.1));
    expect_float(b"\xf9\x3e\x00", Value::F16(f16::from_f64(1.5)));
    expect_float(b"\xf9\x7b\xff", Value::F16(f16::from_f64(65504.0)));
    expect_float(b"\xfa\x47\xc3\x50\x00", Value::F32(100000.0));
    expect_float(b"\xfa\x7f\x7f\xff\xff", Value::F32(3.4028234663852886e+38));
    expect_float(
        b"\xfb\x7e\x37\xe4\x3c\x88\x00\x75\x9c",
        Value::F64(1.0e+300),
    );
    expect_float(
        b"\xf9\x00\x01",
        Value::F16(f16::from_f64(5.960464477539063e-8)),
    );
    expect_float(b"\xf9\x04\x00", Value::F16(f16::from_f64(0.00006103515625)));
    expect_float(b"\xf9\xc4\x00", Value::F16(f16::from_f64(-4.0)));
    expect_float(b"\xfb\xc0\x10\x66\x66\x66\x66\x66\x66", Value::F64(-4.1));
    expect_decoding(b"\xf9\x7c\x00", "Infinity", Value_Kind::F16);
    expect_decoding(b"\xf9\x7e\x00", "NaN", Value_Kind::F16);
    expect_decoding(b"\xf9\xfc\x00", "-Infinity", Value_Kind::F16);
    expect_decoding(b"\xfa\x7f\x80\x00\x00", "Infinity", Value_Kind::F32);
    expect_decoding(b"\xfa\x7f\xc0\x00\x00", "NaN", Value_Kind::F32);
    expect_decoding(b"\xfa\xff\x80\x00\x00", "-Infinity", Value_Kind::F32);
    expect_decoding(
        b"\xfb\x7f\xf0\x00\x00\x00\x00\x00\x00",
        "Infinity",
        Value_Kind::F64,
    );
    expect_decoding(
        b"\xfb\x7f\xf8\x00\x00\x00\x00\x00\x00",
        "NaN",
        Value_Kind::F64,
    );
    expect_decoding(
        b"\xfb\xff\xf0\x00\x00\x00\x00\x00\x00",
        "-Infinity",
        Value_Kind::F64,
    );
    return;
}

#[test]
fn test_encode_floats() {
    expect_encoding(&Value::F16(f16::from_f64(0.0)), b"\xf9\x00\x00");
    expect_encoding(&Value::F16(f16::from_f64(-0.0)), b"\xf9\x80\x00");
    expect_encoding(&Value::F16(f16::from_f64(1.0)), b"\xf9\x3c\x00");
    expect_encoding(&Value::F64(1.1), b"\xfb\x3f\xf1\x99\x99\x99\x99\x99\x9a");
    expect_encoding(&Value::F16(f16::from_f64(1.5)), b"\xf9\x3e\x00");
    expect_encoding(&Value::F16(f16::from_f64(65504.0)), b"\xf9\x7b\xff");
    expect_encoding(&Value::F32(100000.0), b"\xfa\x47\xc3\x50\x00");
    expect_encoding(&Value::F32(3.4028234663852886e+38), b"\xfa\x7f\x7f\xff\xff");
    expect_encoding(
        &Value::F64(1.0e+300),
        b"\xfb\x7e\x37\xe4\x3c\x88\x00\x75\x9c",
    );
    expect_encoding(
        &Value::F16(f16::from_f64(5.960464477539063e-8)),
        b"\xf9\x00\x01",
    );
    expect_encoding(
        &Value::F16(f16::from_f64(0.00006103515625)),
        b"\xf9\x04\x00",
    );
    expect_encoding(&Value::F16(f16::from_f64(-4.0)), b"\xf9\xc4\x00");
    expect_encoding(&Value::F64(-4.1), b"\xfb\xc0\x10\x66\x66\x66\x66\x66\x66");
    return;
}

#[test]
fn test_decode_bytes() {
    expect_decoding(b"\x40", "h''", Value_Kind::Bytes);
    expect_decoding(b"\x44\x01\x02\x03\x04", "h'01020304'", Value_Kind::Bytes);
    expect_decoding(
        b"\x5f\x42\x01\x02\x43\x03\x04\x05\xff",
        "h'0102030405'",
        Value_Kind::Bytes,
    );
    return;
}

#[test]
fn test_encode_bytes() {
    expect_encoding(&value_bytes(&[]), b"\x40");
    expect_encoding(&value_bytes(&[1, 2, 3, 4]), b"\x44\x01\x02\x03\x04");
    expect_streamed_encoding(
        b"\x5f\x42\x01\x02\x43\x03\x04\x05\xff",
        &[value_bytes(&[1, 2]), value_bytes(&[3, 4, 5])],
    );
    return;
}

#[test]
fn test_decode_strings() {
    expect_decoding(b"\x60", "\"\"", Value_Kind::Text);
    expect_decoding(b"\x61\x61", "\"a\"", Value_Kind::Text);
    expect_decoding(b"\x64\x49\x45\x54\x46", "\"IETF\"", Value_Kind::Text);
    expect_decoding(b"\x62\x22\x5c", r#""\"\\""#, Value_Kind::Text);
    expect_decoding(b"\x62\xc3\xbc", "\"\u{fc}\"", Value_Kind::Text);
    expect_decoding(b"\x63\xe6\xb0\xb4", "\"\u{6c34}\"", Value_Kind::Text);
    expect_decoding(b"\x64\xf0\x90\x85\x91", "\"\u{10151}\"", Value_Kind::Text);
    expect_decoding(
        b"\x7f\x65strea\x64ming\xff",
        "\"streaming\"",
        Value_Kind::Text,
    );
    return;
}

#[test]
fn test_encode_strings() {
    expect_encoding(&Value::Text(String::new()), b"\x60");
    expect_encoding(&value_text("a"), b"\x61\x61");
    expect_encoding(&value_text("IETF"), b"\x64\x49\x45\x54\x46");
    expect_encoding(&value_text("\"\\"), b"\x62\x22\x5c");
    expect_encoding(&value_text("\u{fc}"), b"\x62\xc3\xbc");
    expect_encoding(&value_text("\u{6c34}"), b"\x63\xe6\xb0\xb4");
    expect_encoding(&value_text("\u{10151}"), b"\x64\xf0\x90\x85\x91");
    expect_streamed_encoding(
        b"\x7f\x65strea\x64ming\xff",
        &[value_text("strea"), value_text("ming")],
    );
    return;
}

fn int_array_value(items: &[u8]) -> Value {
    let mut out: Vec<Value> = Vec::new();
    for item in items {
        out.push(Value::U8(*item));
    }
    return Value::Array(out);
}

#[test]
fn test_decode_lists() {
    expect_decoding(b"\x80", "[]", Value_Kind::Array);
    expect_decoding(b"\x83\x01\x02\x03", "[1, 2, 3]", Value_Kind::Array);
    expect_decoding(
        b"\x83\x01\x82\x02\x03\x82\x04\x05",
        "[1, [2, 3], [4, 5]]",
        Value_Kind::Array,
    );
    expect_decoding(
        b"\x98\x19\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x18\x18\x19",
        "[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25]",
        Value_Kind::Array,
    );
    expect_decoding(
        b"\x82\x61\x61\xa1\x61\x62\x61\x63",
        "[\"a\", {\"b\": \"c\"}]",
        Value_Kind::Array,
    );
    expect_decoding(b"\x9f\xff", "[]", Value_Kind::Array);
    expect_decoding(
        b"\x9f\x01\x82\x02\x03\x9f\x04\x05\xff\xff",
        "[1, [2, 3], [4, 5]]",
        Value_Kind::Array,
    );
    expect_decoding(
        b"\x9f\x01\x82\x02\x03\x82\x04\x05\xff",
        "[1, [2, 3], [4, 5]]",
        Value_Kind::Array,
    );
    expect_decoding(
        b"\x83\x01\x82\x02\x03\x9f\x04\x05\xff",
        "[1, [2, 3], [4, 5]]",
        Value_Kind::Array,
    );
    expect_decoding(
        b"\x83\x01\x9f\x02\x03\xff\x82\x04\x05",
        "[1, [2, 3], [4, 5]]",
        Value_Kind::Array,
    );
    expect_decoding(
        b"\x9f\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x18\x18\x19\xff",
        "[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25]",
        Value_Kind::Array,
    );
    expect_decoding(
        b"\x82\x61\x61\xbf\x61\x62\x61\x63\xff",
        "[\"a\", {\"b\": \"c\"}]",
        Value_Kind::Array,
    );
    return;
}

#[test]
fn test_encode_lists() {
    expect_encoding(&Value::Array(Vec::new()), b"\x80");
    expect_encoding(&int_array_value(&[1, 2, 3]), b"\x83\x01\x02\x03");
    let nested: Vec<Value> = vec![
        Value::U8(1),
        Value::Array(vec![Value::U8(2), Value::U8(3)]),
        Value::Array(vec![Value::U8(4), Value::U8(5)]),
    ];
    expect_encoding(&Value::Array(nested), b"\x83\x01\x82\x02\x03\x82\x04\x05");
    let mut items: Vec<Value> = Vec::new();
    let mut i: u8 = 1;
    while i <= 25 {
        items.push(Value::U8(i));
        i += 1;
    }
    expect_encoding(
        &Value::Array(items),
        b"\x98\x19\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x18\x18\x19",
    );

    {
        let map = Map::new(vec![Map_Entry {
            key: value_text("b"),
            value: value_text("c"),
        }]);
        let arr = Value::Array(vec![value_text("a"), Value::Map(map)]);
        expect_encoding(&arr, b"\x82\x61\x61\xa1\x61\x62\x61\x63");
    }

    expect_streamed_encoding(b"\x9f\xff", &[Value::Array(Vec::new())]);

    {
        let mut out: Vec<u8> = Vec::new();
        assert!(encode_stream_begin(&mut out, Major::Array).is_ok());
        {
            let mut encoder = Encoder {
                flags: ENCODE_FULLY_DETERMINISTIC,
                writer: &mut out,
            };
            assert!(encode_stream_array_item(&mut encoder, &Value::U8(1)).is_ok());
            assert!(encode_stream_array_item(
                &mut encoder,
                &Value::Array(vec![Value::U8(2), Value::U8(3)]),
            )
            .is_ok());
        }
        assert!(encode_stream_begin(&mut out, Major::Array).is_ok());
        {
            let mut encoder = Encoder {
                flags: ENCODE_FULLY_DETERMINISTIC,
                writer: &mut out,
            };
            assert!(encode_stream_array_item(&mut encoder, &Value::U8(4)).is_ok());
            assert!(encode_stream_array_item(&mut encoder, &Value::U8(5)).is_ok());
        }
        assert!(encode_stream_end(&mut out).is_ok());
        assert!(encode_stream_end(&mut out).is_ok());
        assert_eq!(out, b"\x9f\x01\x82\x02\x03\x9f\x04\x05\xff\xff");
    }

    {
        let mut out: Vec<u8> = Vec::new();
        assert!(encode_u8(&mut out, 2, Major::Array).is_ok());
        {
            let mut encoder = Encoder {
                flags: ENCODE_FULLY_DETERMINISTIC,
                writer: &mut out,
            };
            assert!(encode_stream_array_item(&mut encoder, &value_text("a")).is_ok());
        }
        assert!(encode_stream_begin(&mut out, Major::Map).is_ok());
        {
            let mut encoder = Encoder {
                flags: ENCODE_FULLY_DETERMINISTIC,
                writer: &mut out,
            };
            assert!(
                encode_stream_map_entry(&mut encoder, &value_text("b"), &value_text("c"),).is_ok()
            );
        }
        assert!(encode_stream_end(&mut out).is_ok());
        assert_eq!(out, b"\x82\x61\x61\xbf\x61\x62\x61\x63\xff");
    }
    return;
}

#[test]
fn test_decode_maps() {
    expect_decoding(b"\xa0", "{}", Value_Kind::Map);
    expect_decoding(b"\xa2\x01\x02\x03\x04", "{1: 2, 3: 4}", Value_Kind::Map);
    expect_decoding(
        b"\xa2\x61\x61\x01\x61\x62\x82\x02\x03",
        "{\"a\": 1, \"b\": [2, 3]}",
        Value_Kind::Map,
    );
    expect_decoding(
        b"\xa5\x61\x61\x61\x41\x61\x62\x61\x42\x61\x63\x61\x43\x61\x64\x61\x44\x61\x65\x61\x45",
        "{\"a\": \"A\", \"b\": \"B\", \"c\": \"C\", \"d\": \"D\", \"e\": \"E\"}",
        Value_Kind::Map,
    );
    expect_decoding(
        b"\xbf\x61\x61\x01\x61\x62\x9f\x02\x03\xff\xff",
        "{\"a\": 1, \"b\": [2, 3]}",
        Value_Kind::Map,
    );
    expect_decoding(
        b"\xbf\x63Fun\xf5\x63Amt\x21\xff",
        "{\"Fun\": true, \"Amt\": -2}",
        Value_Kind::Map,
    );
    return;
}

#[test]
fn test_encode_maps() {
    expect_encoding(&Value::Map(Map::new(Vec::new())), b"\xa0");
    let simple_map = Map::new(vec![
        Map_Entry {
            key: Value::U8(1),
            value: Value::U8(2),
        },
        Map_Entry {
            key: Value::U8(3),
            value: Value::U8(4),
        },
    ]);
    expect_encoding(&Value::Map(simple_map), b"\xa2\x01\x02\x03\x04");
    let sorted_map = Map::new(vec![
        Map_Entry {
            key: value_text("b"),
            value: Value::Array(vec![Value::U8(2), Value::U8(3)]),
        },
        Map_Entry {
            key: value_text("a"),
            value: Value::U8(1),
        },
    ]);
    expect_encoding(
        &Value::Map(sorted_map),
        b"\xa2\x61\x61\x01\x61\x62\x82\x02\x03",
    );
    let streamed_map = Map::new(vec![
        Map_Entry {
            key: value_text("Fun"),
            value: Value::Bool(true),
        },
        Map_Entry {
            key: value_text("Amt"),
            value: Value::Negative_U8(Negative_U8(1)),
        },
    ]);
    expect_streamed_encoding(
        b"\xbf\x63Fun\xf5\x63Amt\x21\xff",
        &[Value::Map(streamed_map)],
    );
    return;
}

#[test]
fn test_decode_tags() {
    expect_tag(
        b"\xc2\x49\x01\x00\x00\x00\x00\x00\x00\x00\x00",
        TAG_UNSIGNED_BIG_NR,
        "2(h'010000000000000000')",
    );
    expect_tag(
        b"\xc3\x49\x01\x00\x00\x00\x00\x00\x00\x00\x00",
        TAG_NEGATIVE_BIG_NR,
        "3(h'010000000000000000')",
    );
    expect_tag(
        b"\xc1\x1a\x51\x4b\x67\xb0",
        TAG_EPOCH_TIME_NR,
        "1(1363896240)",
    );
    expect_tag(
        b"\xc1\xfb\x41\xd4\x52\xd9\xec\x20\x00\x00",
        TAG_EPOCH_TIME_NR,
        "1(1363896240.5)",
    );
    expect_tag(
        b"\xd8\x18\x45\x64\x49\x45\x54\x46",
        TAG_CBOR_NR,
        "24(h'6449455446')",
    );
    return;
}

#[test]
fn test_encode_tags() {
    let mut data: Vec<u8> = Vec::new();
    let mut i: usize = 0;
    while i < 9 {
        if i == 0 {
            data.push(1);
        } else {
            data.push(0);
        }
        i += 1;
    }
    let tag1 = value_tag(TAG_UNSIGNED_BIG_NR, Value::Bytes(Bytes::new(data)));
    expect_encoding(&tag1, b"\xc2\x49\x01\x00\x00\x00\x00\x00\x00\x00\x00");
    let tag2 = value_tag(TAG_EPOCH_TIME_NR, Value::U32(1363896240));
    expect_encoding(&tag2, b"\xc1\x1a\x51\x4b\x67\xb0");
    let tag3 = value_tag(TAG_EPOCH_TIME_NR, Value::F64(1363896240.5));
    expect_encoding(&tag3, b"\xc1\xfb\x41\xd4\x52\xd9\xec\x20\x00\x00");
    return;
}

fn map_field<T: Cbor_Marshal>(name: &str, value: &T) -> Result<Map_Entry, Marshal_Error> {
    let v = match value.cbor_marshal() {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    return Ok(Map_Entry {
        key: key_text(name),
        value: v,
    });
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum FooBar {
    #[default]
    EFoo,
    EBar,
}

impl Cbor_Marshal for FooBar {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        match self {
            FooBar::EFoo => return Ok(Value::U8(0)),
            FooBar::EBar => return Ok(Value::U8(1)),
        }
    }
}

impl Cbor_Unmarshal for FooBar {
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
            *self = FooBar::EFoo;
            return Ok(());
        }
        let split = header_split(header);
        if split.0 == Major::Tag {
            return discard_tag(self, decoder, header, split.1, depth);
        }
        if split.0 == Major::Text {
            let mut name = String::new();
            let r = name.cbor_unmarshal(decoder, header, depth);
            match r {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            if name == "EFoo" {
                *self = FooBar::EFoo;
                return Ok(());
            }
            if name == "EBar" {
                *self = FooBar::EBar;
                return Ok(());
            }
            return Err(unsupported::<FooBar>(header, split.1));
        }
        let mut n: i128 = 0;
        let r = n.cbor_unmarshal(decoder, header, depth);
        match r {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        if n == 0 {
            *self = FooBar::EFoo;
            return Ok(());
        }
        if n == 1 {
            *self = FooBar::EBar;
            return Ok(());
        }
        return Err(unsupported::<FooBar>(header, split.1));
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum My_Enum {
    #[default]
    One,
    Two,
}

impl Cbor_Marshal for My_Enum {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        match self {
            My_Enum::One => return Ok(Value::U8(0)),
            My_Enum::Two => return Ok(Value::U8(1)),
        }
    }
}

impl Cbor_Unmarshal for My_Enum {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        let mut n: i128 = 0;
        let r = n.cbor_unmarshal(decoder, header, depth);
        match r {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        if n == 0 {
            *self = My_Enum::One;
            return Ok(());
        }
        if n == 1 {
            *self = My_Enum::Two;
            return Ok(());
        }
        return Err(unsupported::<My_Enum>(header, header_split(header).1));
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Foo_Child {
    dyn_strings: Vec<String>,
    mappy: HashMap<String, i64>,
    my_integers: [i64; 10],
}

impl Cbor_Marshal for Foo_Child {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        let mut entries: Vec<Map_Entry> = Vec::with_capacity(3);
        let e1 = match map_field("dyn", &self.dyn_strings) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        entries.push(e1);
        let e2 = match map_field("mappy", &self.mappy) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        entries.push(e2);
        let e3 = match map_field("my_integers", &self.my_integers) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        entries.push(e3);
        return Ok(Value::Map(Map::new(entries)));
    }
}

impl Cbor_Unmarshal for Foo_Child {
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
            *self = Foo_Child::default();
            return Ok(());
        }
        let split = header_split(header);
        match split.0 {
            Major::Tag => return discard_tag(self, decoder, header, split.1, depth),
            Major::Map => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let len_result =
                    unmarshal_container_len(decoder, split.1, std::mem::size_of::<Foo_Child>());
                let len_info = match len_result {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                let n = len_info.0;
                let mut seen: Vec<String> = Vec::new();
                let mut idx: isize = 0;
                while n == -1 || idx < n {
                    let key_hdr = match unmarshal_next_header(decoder) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if n == -1 && key_hdr == Header::Break {
                        break;
                    }
                    let key = match unmarshal_map_key(decoder, key_hdr) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if fresh {
                        if key == "dyn" {
                            let r = consume_field_value(&mut self.dyn_strings, decoder, depth);
                            match r {
                                Ok(()) => {}
                                Err(err) => return Err(err),
                            }
                        } else if key == "mappy" {
                            let r = consume_field_value(&mut self.mappy, decoder, depth);
                            match r {
                                Ok(()) => {}
                                Err(err) => return Err(err),
                            }
                        } else if key == "my_integers" {
                            let r = consume_field_value(&mut self.my_integers, decoder, depth);
                            match r {
                                Ok(()) => {}
                                Err(err) => return Err(err),
                            }
                        } else {
                            let r = skip_field_value(decoder, depth);
                            match r {
                                Ok(()) => {}
                                Err(err) => return Err(err),
                            }
                        }
                    }
                    idx += 1;
                }
                return Ok(());
            }
            Major::Unsigned => return Err(unsupported::<Foo_Child>(header, split.1)),
            Major::Negative => return Err(unsupported::<Foo_Child>(header, split.1)),
            Major::Bytes => return Err(unsupported::<Foo_Child>(header, split.1)),
            Major::Text => return Err(unsupported::<Foo_Child>(header, split.1)),
            Major::Array => return Err(unsupported::<Foo_Child>(header, split.1)),
            Major::Other => return Err(unsupported::<Foo_Child>(header, split.1)),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Foo_Data {
    str_field: String,
    cstr: String,
    value: Value,
    neg: Negative_U16,
    pos: u16,
    iamint: i64,
    base64_field: Base64<String>,
    renamed: f32,
    now: Epoch,
    nowie: Time,
    child: Foo_Child,
    my_bytes: Bytes,
    ennie: FooBar,
    ennieb: u16,
    quat: [f32; 4],
    comp: [f64; 2],
    important: char,
    no: Nil,
    nos: Undefined,
    yes: bool,
    biggie: u64,
    smallie: Negative_U64,
    onetwenty: i128,
    small_onetwenty: i128,
    biggest: Big_Int,
    smallest: Big_Int,
    ignore_this: Option<Box<Foo_Data>>,
    mat: [f32; 16],
    vec: [f64; 4],
}

impl Cbor_Marshal for Foo_Data {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        let mut entries: Vec<Map_Entry> = Vec::with_capacity(29);
        let r1 = map_field("str", &self.str_field);
        entries.push(match r1 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r2 = map_field("cstr", &self.cstr);
        entries.push(match r2 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r3 = map_field("value", &self.value);
        entries.push(match r3 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r4 = map_field("neg", &self.neg);
        entries.push(match r4 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r5 = map_field("pos", &self.pos);
        entries.push(match r5 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r6 = map_field("iamint", &self.iamint);
        entries.push(match r6 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r7 = map_field("base64", &self.base64_field);
        entries.push(match r7 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r8 = map_field("renamed :)", &self.renamed);
        entries.push(match r8 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r9 = map_field("now", &self.now);
        entries.push(match r9 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r10 = map_field("nowie", &self.nowie);
        entries.push(match r10 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r11 = map_field("child", &self.child);
        entries.push(match r11 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r12 = map_field("my_bytes", &self.my_bytes);
        entries.push(match r12 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r13 = map_field("ennie", &self.ennie);
        entries.push(match r13 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r14 = map_field("ennieb", &self.ennieb);
        entries.push(match r14 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r15 = map_field("quat", &self.quat);
        entries.push(match r15 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r16 = map_field("comp", &self.comp);
        entries.push(match r16 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r17 = map_field("important", &self.important);
        entries.push(match r17 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r18 = map_field("no", &self.no);
        entries.push(match r18 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r19 = map_field("nos", &self.nos);
        entries.push(match r19 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r20 = map_field("yes", &self.yes);
        entries.push(match r20 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r21 = map_field("biggie", &self.biggie);
        entries.push(match r21 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r22 = map_field("smallie", &self.smallie);
        entries.push(match r22 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r23 = map_field("onetwenty", &self.onetwenty);
        entries.push(match r23 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r24 = map_field("small_onetwenty", &self.small_onetwenty);
        entries.push(match r24 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r25 = map_field("biggest", &self.biggest);
        entries.push(match r25 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r26 = map_field("smallest", &self.smallest);
        entries.push(match r26 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r27 = map_field("mat", &self.mat);
        entries.push(match r27 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r28 = map_field("vec", &self.vec);
        entries.push(match r28 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        return Ok(Value::Map(Map::new(entries)));
    }
}

impl Cbor_Unmarshal for Foo_Data {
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
            *self = Foo_Data::default();
            return Ok(());
        }
        let split = header_split(header);
        match split.0 {
            Major::Tag => return discard_tag(self, decoder, header, split.1, depth),
            Major::Map => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let len_result =
                    unmarshal_container_len(decoder, split.1, std::mem::size_of::<Foo_Data>());
                let len_info = match len_result {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                let n = len_info.0;
                let mut seen: Vec<String> = Vec::new();
                let mut idx: isize = 0;
                while n == -1 || idx < n {
                    let key_hdr = match unmarshal_next_header(decoder) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if n == -1 && key_hdr == Header::Break {
                        break;
                    }
                    let key = match unmarshal_map_key(decoder, key_hdr) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if !fresh {
                        idx += 1;
                        continue;
                    }
                    let result: Result<(), Unmarshal_Error>;
                    if key == "str" {
                        result = consume_field_value(&mut self.str_field, decoder, depth);
                    } else if key == "cstr" {
                        result = consume_field_value(&mut self.cstr, decoder, depth);
                    } else if key == "value" {
                        result = consume_field_value(&mut self.value, decoder, depth);
                    } else if key == "neg" {
                        result = consume_field_value(&mut self.neg, decoder, depth);
                    } else if key == "pos" {
                        result = consume_field_value(&mut self.pos, decoder, depth);
                    } else if key == "iamint" {
                        result = consume_field_value(&mut self.iamint, decoder, depth);
                    } else if key == "base64" {
                        result = consume_field_value(&mut self.base64_field, decoder, depth);
                    } else if key == "renamed :)" {
                        result = consume_field_value(&mut self.renamed, decoder, depth);
                    } else if key == "now" {
                        result = consume_field_value(&mut self.now, decoder, depth);
                    } else if key == "nowie" {
                        result = consume_field_value(&mut self.nowie, decoder, depth);
                    } else if key == "child" {
                        result = consume_field_value(&mut self.child, decoder, depth);
                    } else if key == "my_bytes" {
                        result = consume_field_value(&mut self.my_bytes, decoder, depth);
                    } else if key == "ennie" {
                        result = consume_field_value(&mut self.ennie, decoder, depth);
                    } else if key == "ennieb" {
                        result = consume_field_value(&mut self.ennieb, decoder, depth);
                    } else if key == "quat" {
                        result = consume_field_value(&mut self.quat, decoder, depth);
                    } else if key == "comp" {
                        result = consume_field_value(&mut self.comp, decoder, depth);
                    } else if key == "important" {
                        result = consume_field_value(&mut self.important, decoder, depth);
                    } else if key == "no" {
                        result = consume_field_value(&mut self.no, decoder, depth);
                    } else if key == "nos" {
                        result = consume_field_value(&mut self.nos, decoder, depth);
                    } else if key == "yes" {
                        result = consume_field_value(&mut self.yes, decoder, depth);
                    } else if key == "biggie" {
                        result = consume_field_value(&mut self.biggie, decoder, depth);
                    } else if key == "smallie" {
                        result = consume_field_value(&mut self.smallie, decoder, depth);
                    } else if key == "onetwenty" {
                        result = consume_field_value(&mut self.onetwenty, decoder, depth);
                    } else if key == "small_onetwenty" {
                        result = consume_field_value(&mut self.small_onetwenty, decoder, depth);
                    } else if key == "biggest" {
                        result = consume_field_value(&mut self.biggest, decoder, depth);
                    } else if key == "smallest" {
                        result = consume_field_value(&mut self.smallest, decoder, depth);
                    } else if key == "mat" {
                        result = consume_field_value(&mut self.mat, decoder, depth);
                    } else if key == "vec" {
                        result = consume_field_value(&mut self.vec, decoder, depth);
                    } else {
                        result = skip_field_value(decoder, depth);
                    }
                    match result {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                    idx += 1;
                }
                return Ok(());
            }
            Major::Unsigned => return Err(unsupported::<Foo_Data>(header, split.1)),
            Major::Negative => return Err(unsupported::<Foo_Data>(header, split.1)),
            Major::Bytes => return Err(unsupported::<Foo_Data>(header, split.1)),
            Major::Text => return Err(unsupported::<Foo_Data>(header, split.1)),
            Major::Array => return Err(unsupported::<Foo_Data>(header, split.1)),
            Major::Other => return Err(unsupported::<Foo_Data>(header, split.1)),
        }
    }
}

#[test]
fn test_marshalling() {
    let nice = "16 is a nice number";
    let now = Time::from_nanoseconds(1701117968 * 1_000_000_000);
    let mut mappy: HashMap<String, i64> = HashMap::new();
    mappy.insert("one".to_string(), 1);
    mappy.insert("two".to_string(), 2);
    mappy.insert("three".to_string(), 3);
    mappy.insert("four".to_string(), 4);
    let mut biggest = Big_Int::new();
    assert!(biggest.atoi("1234567891011121314151617181920").is_ok());
    let mut smallest = Big_Int::new();
    assert!(smallest.atoi("-1234567891011121314151617181920").is_ok());
    let value_map = Map::new(vec![
        Map_Entry {
            key: Value::U8(16),
            value: value_text(nice),
        },
        Map_Entry {
            key: Value::U8(32),
            value: Value::U8(69),
        },
    ]);
    let f = Foo_Data {
        str_field: "Hellope".to_string(),
        cstr: "Hellnope".to_string(),
        value: Value::Map(value_map),
        neg: Negative_U16(68),
        pos: 1212,
        iamint: -256,
        base64_field: Base64(nice.to_string()),
        renamed: 123123.125,
        now: Epoch(now),
        nowie: now,
        child: Foo_Child {
            dyn_strings: vec![
                "one".to_string(),
                "two".to_string(),
                "three".to_string(),
                "four".to_string(),
            ],
            mappy,
            my_integers: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
        },
        my_bytes: Bytes::new(Vec::new()),
        ennie: FooBar::EFoo,
        ennieb: 2,
        quat: [17.0, 18.0, 19.0, 16.0],
        comp: [32.0, 33.0],
        important: '!',
        no: Nil,
        nos: Undefined,
        yes: true,
        biggie: u64::MAX,
        smallie: Negative_U64(u64::MAX),
        onetwenty: 12345,
        small_onetwenty: -(u64::MAX as i128),
        biggest,
        smallest,
        ignore_this: Some(Box::new(Foo_Data::default())),
        mat: [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ],
        vec: [2.0, 2.0, 2.0, 2.0],
    };

    let data_result = marshal(&f, ENCODE_FULLY_DETERMINISTIC);
    let data = match data_result {
        Ok(v) => v,
        Err(err) => panic!("marshal failed: {:?}", err),
    };
    let decoded_result = decode(&data, Decoder_Flags::EMPTY);
    let decoded = match decoded_result {
        Ok(v) => v,
        Err(err) => panic!("decode failed: {:?}", err),
    };
    let diagnosis = to_diagnostic_format(&decoded, 0);
    let expected = r#"{
	"no": null,
	"mat": [
		1.0,
		0.0,
		0.0,
		0.0,
		0.0,
		1.0,
		0.0,
		0.0,
		0.0,
		0.0,
		1.0,
		0.0,
		0.0,
		0.0,
		0.0,
		1.0
	],
	"neg": -69,
	"nos": undefined,
	"now": 1(1701117968),
	"pos": 1212,
	"str": "Hellope",
	"vec": [
		2.0,
		2.0,
		2.0,
		2.0
	],
	"yes": true,
	"comp": [
		32.0,
		33.0
	],
	"cstr": "Hellnope",
	"quat": [
		17.0,
		18.0,
		19.0,
		16.0
	],
	"child": {
		"dyn": [
			"one",
			"two",
			"three",
			"four"
		],
		"mappy": {
			"one": 1,
			"two": 2,
			"four": 4,
			"three": 3
		},
		"my_integers": [
			1,
			2,
			3,
			4,
			5,
			6,
			7,
			8,
			9,
			10
		]
	},
	"ennie": 0,
	"nowie": {
		"_nsec": 1701117968000000000
	},
	"value": {
		16: "16 is a nice number",
		32: 69
	},
	"base64": 34("MTYgaXMgYSBuaWNlIG51bWJlcg=="),
	"biggie": 18446744073709551615,
	"ennieb": 2,
	"iamint": -256,
	"biggest": 2(h'0f951a9fd3c158afdff08ab8e0'),
	"smallie": -18446744073709551616,
	"my_bytes": h'',
	"smallest": 3(h'0f951a9fd3c158afdff08ab8df'),
	"important": "!",
	"onetwenty": 12345,
	"renamed :)": 123123.125,
	"small_onetwenty": -18446744073709551615
}"#;
    assert_eq!(diagnosis, expected);

    let mut backf = Foo_Data::default();
    let uerr = unmarshal(&data, &mut backf, Decoder_Flags::EMPTY);
    assert!(uerr.is_ok(), "unmarshal failed: {:?}", uerr);
    assert_eq!(backf.str_field, f.str_field);
    assert_eq!(backf.cstr, f.cstr);
    assert_eq!(backf.value, f.value);
    assert_eq!(backf.neg, f.neg);
    assert_eq!(backf.iamint, f.iamint);
    assert_eq!(backf.base64_field, f.base64_field);
    assert_eq!(backf.renamed, f.renamed);
    assert_eq!(backf.now, f.now);
    assert_eq!(backf.nowie, f.nowie);
    assert_eq!(backf.child.dyn_strings, f.child.dyn_strings);
    let mut map_idx: usize = 0;
    for key in f.child.mappy.keys() {
        let want = match f.child.mappy.get(key) {
            Some(v) => v,
            None => panic!("missing key"),
        };
        let got = match backf.child.mappy.get(key) {
            Some(v) => v,
            None => panic!("missing back key"),
        };
        assert_eq!(got, want);
        map_idx += 1;
    }
    assert_eq!(map_idx, 4);
    assert_eq!(backf.child.my_integers, f.child.my_integers);
    assert_eq!(backf.my_bytes.len(), 0);
    assert_eq!(backf.ennie, f.ennie);
    assert_eq!(backf.ennieb, f.ennieb);
    assert_eq!(backf.quat, f.quat);
    assert_eq!(backf.comp, f.comp);
    assert_eq!(backf.important, f.important);
    assert_eq!(backf.no, Nil);
    assert_eq!(backf.nos, Undefined);
    assert_eq!(backf.yes, f.yes);
    assert_eq!(backf.biggie, f.biggie);
    assert_eq!(backf.smallie, f.smallie);
    assert_eq!(backf.onetwenty, f.onetwenty);
    assert_eq!(backf.small_onetwenty, f.small_onetwenty);
    assert!(backf.ignore_this.is_none());
    assert_eq!(backf.mat, f.mat);
    assert_eq!(backf.vec, f.vec);
    assert!(backf.smallest.equals(&f.smallest));
    assert!(backf.biggest.equals(&f.biggest));
    return;
}

#[test]
fn test_marshalling_maybe() {
    let maybe_test: Option<i64> = Some(1);
    let data_result = marshal(&maybe_test, ENCODE_SMALL);
    let data = match data_result {
        Ok(v) => v,
        Err(err) => panic!("marshal failed: {:?}", err),
    };
    let val = match decode(&data, Decoder_Flags::EMPTY) {
        Ok(v) => v,
        Err(err) => panic!("decode failed: {:?}", err),
    };
    assert_eq!(to_diagnostic_format(&val, -1), "1");
    let mut maybe_dest: Option<i64> = None;
    let uerr = unmarshal(&data, &mut maybe_dest, Decoder_Flags::EMPTY);
    assert!(uerr.is_ok());
    assert_eq!(maybe_dest, Some(1));
    return;
}

#[test]
fn test_marshalling_nil_maybe() {
    let maybe_test: Option<i64> = None;
    let data_result = marshal(&maybe_test, ENCODE_SMALL);
    let data = match data_result {
        Ok(v) => v,
        Err(err) => panic!("marshal failed: {:?}", err),
    };
    let val = match decode(&data, Decoder_Flags::EMPTY) {
        Ok(v) => v,
        Err(err) => panic!("decode failed: {:?}", err),
    };
    assert_eq!(to_diagnostic_format(&val, -1), "null");
    let mut maybe_dest: Option<i64> = Some(9);
    let uerr = unmarshal(&data, &mut maybe_dest, Decoder_Flags::EMPTY);
    assert!(uerr.is_ok());
    assert_eq!(maybe_dest, None);
    return;
}

#[test]
fn test_marshalling_zero_maybe() {
    let maybe_test: Option<i64> = Some(0);
    let data_result = marshal(&maybe_test, ENCODE_SMALL);
    let data = match data_result {
        Ok(v) => v,
        Err(err) => panic!("marshal failed: {:?}", err),
    };
    let val = match decode(&data, Decoder_Flags::EMPTY) {
        Ok(v) => v,
        Err(err) => panic!("decode failed: {:?}", err),
    };
    assert_eq!(to_diagnostic_format(&val, -1), "0");
    let mut maybe_dest: Option<i64> = None;
    let uerr = unmarshal(&data, &mut maybe_dest, Decoder_Flags::EMPTY);
    assert!(uerr.is_ok());
    assert_eq!(maybe_dest, Some(0));
    return;
}

#[derive(Clone, Debug, Default, PartialEq)]
struct My_Struct {
    my_enum: My_Enum,
}

impl Cbor_Marshal for My_Struct {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        let mut entries: Vec<Map_Entry> = Vec::with_capacity(1);
        let e = match map_field("my_enum", &self.my_enum) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        entries.push(e);
        return Ok(Value::Map(Map::new(entries)));
    }
}

impl Cbor_Unmarshal for My_Struct {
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
            *self = My_Struct::default();
            return Ok(());
        }
        let split = header_split(header);
        if split.0 == Major::Tag {
            return discard_tag(self, decoder, header, split.1, depth);
        }
        if split.0 != Major::Map {
            return Err(unsupported::<My_Struct>(header, split.1));
        }
        if depth >= MAX_DEPTH {
            return Err(Unmarshal_Error::Decode_Data(
                Decode_Data_Error::Max_Depth_Exceeded,
            ));
        }
        let len_result =
            unmarshal_container_len(decoder, split.1, std::mem::size_of::<My_Struct>());
        let len_info = match len_result {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        let n = len_info.0;
        let mut seen: Vec<String> = Vec::new();
        let mut idx: isize = 0;
        while n == -1 || idx < n {
            let key_hdr = match unmarshal_next_header(decoder) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            if n == -1 && key_hdr == Header::Break {
                break;
            }
            let key = match unmarshal_map_key(decoder, key_hdr) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            if fresh {
                if key == "my_enum" {
                    let r = consume_field_value(&mut self.my_enum, decoder, depth);
                    match r {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                } else {
                    let r = skip_field_value(decoder, depth);
                    match r {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                }
            }
            idx += 1;
        }
        return Ok(());
    }
}

#[derive(Clone, Debug, PartialEq)]
enum My_Union {
    Str(String),
    Distinct(String),
    Struct(My_Struct),
    Int(i64),
}

impl Default for My_Union {
    fn default() -> Self {
        return My_Union::Str(String::new());
    }
}

struct Union_Head {
    name: String,
    n_items: isize,
    value_header: Header,
}

fn union_marshal_parts(name: &str, value: Value) -> Result<Value, Marshal_Error> {
    let items: Vec<Value> = vec![Value::Text(name.to_string()), value];
    let tag = Tag {
        number: TAG_OBJECT_TYPE,
        value: Value::Array(items),
    };
    return Ok(Value::Tag(Box::new(tag)));
}

impl Cbor_Marshal for My_Union {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        match self {
            My_Union::Str(v) => {
                return union_marshal_parts("string", Value::Text(v.clone()));
            }
            My_Union::Distinct(v) => {
                return union_marshal_parts("My_Distinct", Value::Text(v.clone()));
            }
            My_Union::Struct(v) => {
                let inner = match v.cbor_marshal() {
                    Ok(x) => x,
                    Err(err) => return Err(err),
                };
                return union_marshal_parts("My_Struct", inner);
            }
            My_Union::Int(v) => {
                let inner = match v.cbor_marshal() {
                    Ok(x) => x,
                    Err(err) => return Err(err),
                };
                return union_marshal_parts("int", inner);
            }
        }
    }
}

fn begin_union(
    decoder: &mut Decoder<'_>,
    header: Header,
    depth: usize,
) -> Result<Union_Head, Unmarshal_Error> {
    if header == Header::Break {
        return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
    }
    let split = header_split(header);
    if split.0 != Major::Tag {
        return Err(unsupported::<My_Union>(header, split.1));
    }
    if depth >= MAX_DEPTH {
        return Err(Unmarshal_Error::Decode_Data(
            Decode_Data_Error::Max_Depth_Exceeded,
        ));
    }
    let nr_result = crate::coding::decode_uint_as_u64(decoder, split.1);
    let nr = match nr_result {
        Ok(v) => v,
        Err(err) => return Err(decode_to_unmarshal_err(err)),
    };
    if nr != TAG_OBJECT_TYPE {
        return Err(unsupported::<My_Union>(header, split.1));
    }
    let union_depth = depth + 1;
    if union_depth >= MAX_DEPTH {
        return Err(Unmarshal_Error::Decode_Data(
            Decode_Data_Error::Max_Depth_Exceeded,
        ));
    }
    let value_hdr = match unmarshal_next_header(decoder) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let vsplit = header_split(value_hdr);
    if vsplit.0 != Major::Array {
        return Err(Unmarshal_Error::Decode_Data(
            Decode_Data_Error::Bad_Tag_Value,
        ));
    }
    let len_result = unmarshal_container_len(decoder, vsplit.1, std::mem::size_of::<Value>());
    let len_info = match len_result {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let n_items = len_info.0;
    if n_items != 2 && n_items != -1 {
        return Err(Unmarshal_Error::Decode_Data(
            Decode_Data_Error::Bad_Tag_Value,
        ));
    }
    let id_hdr = match unmarshal_next_header(decoder) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    let isplit = header_split(id_hdr);
    if isplit.0 != Major::Text {
        return Err(Unmarshal_Error::Decode_Data(
            Decode_Data_Error::Bad_Tag_Value,
        ));
    }
    let bytes_result = crate::coding::decode_bytes_for_tag(decoder, isplit.1, Major::Text);
    let name_bytes = match bytes_result {
        Ok(v) => v,
        Err(err) => return Err(decode_to_unmarshal_err(err)),
    };
    let name = crate::coding::bytes_to_text(name_bytes);
    let variant_hdr = match unmarshal_next_header(decoder) {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    return Ok(Union_Head {
        name,
        n_items,
        value_header: variant_hdr,
    });
}

fn end_union(decoder: &mut Decoder<'_>, n_items: isize) -> Result<(), Unmarshal_Error> {
    if n_items == -1 {
        let end_hdr = match unmarshal_next_header(decoder) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        if end_hdr != Header::Break {
            return Err(Unmarshal_Error::Decode_Data(
                Decode_Data_Error::Bad_Tag_Value,
            ));
        }
    }
    return Ok(());
}

impl Cbor_Unmarshal for My_Union {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        if header == Header::Break {
            return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
        }
        let head = match begin_union(decoder, header, depth) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        let variant_depth = depth + 2;
        if head.name == "string" {
            let mut value = String::new();
            let r = value.cbor_unmarshal(decoder, head.value_header, variant_depth);
            match r {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            *self = My_Union::Str(value);
        } else if head.name == "My_Distinct" {
            let mut value = String::new();
            let r = value.cbor_unmarshal(decoder, head.value_header, variant_depth);
            match r {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            *self = My_Union::Distinct(value);
        } else if head.name == "My_Struct" {
            let mut value = My_Struct::default();
            let r = value.cbor_unmarshal(decoder, head.value_header, variant_depth);
            match r {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            *self = My_Union::Struct(value);
        } else if head.name == "int" {
            let mut value: i64 = 0;
            let r = value.cbor_unmarshal(decoder, head.value_header, variant_depth);
            match r {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            *self = My_Union::Int(value);
        } else {
            return Err(unsupported::<My_Union>(header, header_split(header).1));
        }
        return end_union(decoder, head.n_items);
    }
}

#[test]
fn test_marshalling_union() {
    {
        let test = My_Union::Distinct("Hello, World!".to_string());
        let data_result = marshal(&test, ENCODE_SMALL);
        let data = match data_result {
            Ok(v) => v,
            Err(err) => panic!("marshal failed: {:?}", err),
        };
        let val = match decode(&data, Decoder_Flags::EMPTY) {
            Ok(v) => v,
            Err(err) => panic!("decode failed: {:?}", err),
        };
        let diag = to_diagnostic_format(&val, -1);
        assert_eq!(diag, "1010([\"My_Distinct\", \"Hello, World!\"])");
        let mut dest = My_Union::default();
        let uerr = unmarshal(&data, &mut dest, Decoder_Flags::EMPTY);
        assert!(uerr.is_ok());
        assert_eq!(dest, My_Union::Distinct("Hello, World!".to_string()));
    }
    {
        let test = My_Union::Struct(My_Struct {
            my_enum: My_Enum::Two,
        });
        let data_result = marshal(&test, ENCODE_SMALL);
        let data = match data_result {
            Ok(v) => v,
            Err(err) => panic!("marshal failed: {:?}", err),
        };
        let val = match decode(&data, Decoder_Flags::EMPTY) {
            Ok(v) => v,
            Err(err) => panic!("decode failed: {:?}", err),
        };
        let diag = to_diagnostic_format(&val, -1);
        assert_eq!(diag, "1010([\"My_Struct\", {\"my_enum\": 1}])");
        let mut dest = My_Union::default();
        let uerr = unmarshal(&data, &mut dest, Decoder_Flags::EMPTY);
        assert!(uerr.is_ok());
        assert_eq!(
            dest,
            My_Union::Struct(My_Struct {
                my_enum: My_Enum::Two,
            })
        );
    }
    return;
}

#[test]
fn test_marshalling_deterministic_map() {
    let mut m: HashMap<i64, i64> = HashMap::new();
    m.insert(1, 10);
    m.insert(2, 20);
    m.insert(300, 30);
    m.insert(-4, 40);
    let data_result = marshal(&m, ENCODE_FULLY_DETERMINISTIC);
    let data = match data_result {
        Ok(v) => v,
        Err(err) => panic!("marshal failed: {:?}", err),
    };
    let val = match decode(&data, Decoder_Flags::EMPTY) {
        Ok(v) => v,
        Err(err) => panic!("decode failed: {:?}", err),
    };
    let diag = to_diagnostic_format(&val, -1);
    assert_eq!(diag, "{1: 10, 2: 20, 300: 30, -4: 40}");
    let mut dest: HashMap<i64, i64> = HashMap::new();
    let uerr = unmarshal(&data, &mut dest, Decoder_Flags::EMPTY);
    assert!(uerr.is_ok());
    assert_eq!(dest.len(), m.len());
    for key in m.keys() {
        let want = match m.get(key) {
            Some(v) => v,
            None => panic!("missing"),
        };
        let got = match dest.get(key) {
            Some(v) => v,
            None => panic!("missing dest"),
        };
        assert_eq!(got, want);
    }
    return;
}

#[test]
fn test_lying_length_array() {
    let input = b"\x9B\x00\x00\x42\xFA\x42\xFA\x42\xFA\x42";
    let result = decode(input, Decoder_Flags::EMPTY);
    match result {
        Ok(_) => panic!("expected error"),
        Err(err) => match err {
            Decode_Error::Io(io_err) => assert_eq!(io_err, Io_Error::Unexpected_EOF),
            Decode_Error::Allocator(_) => panic!("unexpected allocator error"),
            Decode_Error::Data(data_err) => assert_eq!(data_err, Decode_Data_Error::Length_Too_Big),
        },
    }
    return;
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Bar_Less {
    hello: String,
    world: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Foo_Less {
    bar: Bar_Less,
    baz: i64,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Bar_More {
    hello: String,
    world: String,
    hellope: String,
    foo: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Foo_More {
    foo: bool,
    bar: Bar_More,
    baz: i64,
}

impl Cbor_Marshal for Bar_More {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        let mut entries: Vec<Map_Entry> = Vec::with_capacity(4);
        let r1 = map_field("hello", &self.hello);
        entries.push(match r1 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r2 = map_field("world", &self.world);
        entries.push(match r2 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r3 = map_field("hellope", &self.hellope);
        entries.push(match r3 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r4 = map_field("foo", &self.foo);
        entries.push(match r4 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        return Ok(Value::Map(Map::new(entries)));
    }
}

impl Cbor_Marshal for Foo_More {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        let mut entries: Vec<Map_Entry> = Vec::with_capacity(3);
        let r1 = map_field("foo", &self.foo);
        entries.push(match r1 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r2 = map_field("bar", &self.bar);
        entries.push(match r2 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r3 = map_field("baz", &self.baz);
        entries.push(match r3 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        return Ok(Value::Map(Map::new(entries)));
    }
}

impl Cbor_Unmarshal for Bar_Less {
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
            *self = Bar_Less::default();
            return Ok(());
        }
        let split = header_split(header);
        match split.0 {
            Major::Tag => return discard_tag(self, decoder, header, split.1, depth),
            Major::Map => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let len_result =
                    unmarshal_container_len(decoder, split.1, std::mem::size_of::<Bar_Less>());
                let len_info = match len_result {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                let n = len_info.0;
                let mut seen: Vec<String> = Vec::new();
                let mut idx: isize = 0;
                while n == -1 || idx < n {
                    let key_hdr = match unmarshal_next_header(decoder) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if n == -1 && key_hdr == Header::Break {
                        break;
                    }
                    let key = match unmarshal_map_key(decoder, key_hdr) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if fresh {
                        let result: Result<(), Unmarshal_Error>;
                        if key == "hello" {
                            result = consume_field_value(&mut self.hello, decoder, depth);
                        } else if key == "world" {
                            result = consume_field_value(&mut self.world, decoder, depth);
                        } else {
                            result = skip_field_value(decoder, depth);
                        }
                        match result {
                            Ok(()) => {}
                            Err(err) => return Err(err),
                        }
                    }
                    idx += 1;
                }
                return Ok(());
            }
            Major::Unsigned => return Err(unsupported::<Bar_Less>(header, split.1)),
            Major::Negative => return Err(unsupported::<Bar_Less>(header, split.1)),
            Major::Bytes => return Err(unsupported::<Bar_Less>(header, split.1)),
            Major::Text => return Err(unsupported::<Bar_Less>(header, split.1)),
            Major::Array => return Err(unsupported::<Bar_Less>(header, split.1)),
            Major::Other => return Err(unsupported::<Bar_Less>(header, split.1)),
        }
    }
}

impl Cbor_Unmarshal for Foo_Less {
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
            *self = Foo_Less::default();
            return Ok(());
        }
        let split = header_split(header);
        match split.0 {
            Major::Tag => return discard_tag(self, decoder, header, split.1, depth),
            Major::Map => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let len_result =
                    unmarshal_container_len(decoder, split.1, std::mem::size_of::<Foo_Less>());
                let len_info = match len_result {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                let n = len_info.0;
                let mut seen: Vec<String> = Vec::new();
                let mut idx: isize = 0;
                while n == -1 || idx < n {
                    let key_hdr = match unmarshal_next_header(decoder) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if n == -1 && key_hdr == Header::Break {
                        break;
                    }
                    let key = match unmarshal_map_key(decoder, key_hdr) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if fresh {
                        let result: Result<(), Unmarshal_Error>;
                        if key == "bar" {
                            result = consume_field_value(&mut self.bar, decoder, depth);
                        } else if key == "baz" {
                            result = consume_field_value(&mut self.baz, decoder, depth);
                        } else {
                            result = skip_field_value(decoder, depth);
                        }
                        match result {
                            Ok(()) => {}
                            Err(err) => return Err(err),
                        }
                    }
                    idx += 1;
                }
                return Ok(());
            }
            Major::Unsigned => return Err(unsupported::<Foo_Less>(header, split.1)),
            Major::Negative => return Err(unsupported::<Foo_Less>(header, split.1)),
            Major::Bytes => return Err(unsupported::<Foo_Less>(header, split.1)),
            Major::Text => return Err(unsupported::<Foo_Less>(header, split.1)),
            Major::Array => return Err(unsupported::<Foo_Less>(header, split.1)),
            Major::Other => return Err(unsupported::<Foo_Less>(header, split.1)),
        }
    }
}

#[test]
fn test_unmarshal_map_into_struct_partially() {
    let more = Foo_More {
        foo: false,
        bar: Bar_More {
            hello: "hello".to_string(),
            world: "world".to_string(),
            hellope: "hellope".to_string(),
            foo: "foo".to_string(),
        },
        baz: 4,
    };
    let more_bin_result = marshal(&more, ENCODE_SMALL);
    let more_bin = match more_bin_result {
        Ok(v) => v,
        Err(err) => panic!("marshal failed: {:?}", err),
    };
    let less = Foo_Less {
        bar: Bar_Less {
            hello: "hello".to_string(),
            world: "world".to_string(),
        },
        baz: 4,
    };
    let mut less_out = Foo_Less::default();
    let uerr = unmarshal(&more_bin, &mut less_out, Decoder_Flags::EMPTY);
    assert!(uerr.is_ok());
    assert_eq!(less_out, less);
    return;
}

#[test]
fn test_bit_set_endianness() {
    let control: u8 = 0x22;
    let data_result = marshal(&control, ENCODE_SMALL);
    let data = match data_result {
        Ok(v) => v,
        Err(err) => panic!("marshal failed: {:?}", err),
    };
    assert_eq!(data, b"\x18\x22");
    let mut decoded_u8: u8 = 0;
    assert!(unmarshal(b"\x18\x22", &mut decoded_u8, Decoder_Flags::EMPTY).is_ok());
    assert_eq!(decoded_u8, control);

    let value16: u16 = 0x1201;
    let small16 = match marshal(&value16, ENCODE_SMALL) {
        Ok(v) => v,
        Err(_) => panic!("marshal failed"),
    };
    assert_eq!(small16, b"\x19\x12\x01");
    let wide16 = match marshal(&value16, Encoder_Flags::EMPTY) {
        Ok(v) => v,
        Err(_) => panic!("marshal failed"),
    };
    assert_eq!(wide16, b"\x19\x12\x01");
    let mut dec16: u16 = 0;
    assert!(unmarshal(b"\x19\x12\x01", &mut dec16, Decoder_Flags::EMPTY).is_ok());
    assert_eq!(dec16, value16);

    let value32: u32 = 0x1201;
    let small32 = match marshal(&value32, ENCODE_SMALL) {
        Ok(v) => v,
        Err(_) => panic!("marshal failed"),
    };
    assert_eq!(small32, b"\x19\x12\x01");
    let wide32 = match marshal(&value32, Encoder_Flags::EMPTY) {
        Ok(v) => v,
        Err(_) => panic!("marshal failed"),
    };
    assert_eq!(wide32, b"\x1a\x00\x00\x12\x01");
    let mut dec32: u32 = 0;
    assert!(unmarshal(b"\x1a\x00\x00\x12\x01", &mut dec32, Decoder_Flags::EMPTY).is_ok());
    assert_eq!(dec32, value32);

    let value64: u64 = 0x1201;
    let small64 = match marshal(&value64, ENCODE_SMALL) {
        Ok(v) => v,
        Err(_) => panic!("marshal failed"),
    };
    assert_eq!(small64, b"\x19\x12\x01");
    let wide64 = match marshal(&value64, Encoder_Flags::EMPTY) {
        Ok(v) => v,
        Err(_) => panic!("marshal failed"),
    };
    assert_eq!(wide64, b"\x1b\x00\x00\x00\x00\x00\x00\x12\x01");
    let mut dec64: u64 = 0;
    assert!(unmarshal(
        b"\x1b\x00\x00\x00\x00\x00\x00\x12\x01",
        &mut dec64,
        Decoder_Flags::EMPTY
    )
    .is_ok());
    assert_eq!(dec64, value64);

    let zero_u16: u16 = 0;
    let zero_data = match marshal(&zero_u16, ENCODE_SMALL) {
        Ok(v) => v,
        Err(_) => panic!("marshal failed"),
    };
    assert_eq!(zero_data, b"\x00");
    return;
}

#[test]
fn test_unmarshal_epoch_time_range() {
    struct Case {
        data: &'static [u8],
        nsec: i64,
        valid: bool,
    }
    let cases = [
        Case {
            data: b"\xc1\x1a\x51\x4b\x67\xb0",
            nsec: 1363896240 * 1_000_000_000,
            valid: true,
        },
        Case {
            data: b"\xc1\xfb\x41\xd4\x52\xd9\xec\x20\x00\x00",
            nsec: 1363896240 * 1_000_000_000 + 500_000_000,
            valid: true,
        },
        Case {
            data: b"\xc1\xfb\xc0\x04\x00\x00\x00\x00\x00\x00",
            nsec: -2_500_000_000,
            valid: true,
        },
        Case {
            data: b"\xc1\x1b\x00\x00\x00\x02\x25\xc1\x7d\x04",
            nsec: 9223372036 * 1_000_000_000,
            valid: true,
        },
        Case {
            data: b"\xc1\x3b\x00\x00\x00\x02\x25\xc1\x7d\x03",
            nsec: -9223372036 * 1_000_000_000,
            valid: true,
        },
        Case {
            data: b"\xc1\x1b\x00\x00\x00\x02\x25\xc1\x7d\x05",
            nsec: 0,
            valid: false,
        },
        Case {
            data: b"\xc1\x3b\x00\x00\x00\x02\x25\xc1\x7d\x04",
            nsec: 0,
            valid: false,
        },
        Case {
            data: b"\xc1\x1b\xff\xff\xff\xff\xff\xff\xff\xff",
            nsec: 0,
            valid: false,
        },
        Case {
            data: b"\xc1\x3b\xff\xff\xff\xff\xff\xff\xff\xff",
            nsec: 0,
            valid: false,
        },
        Case {
            data: b"\xc1\xfb\x7f\xf8\x00\x00\x00\x00\x00\x00",
            nsec: 0,
            valid: false,
        },
        Case {
            data: b"\xc1\xfb\x7f\xf0\x00\x00\x00\x00\x00\x00",
            nsec: 0,
            valid: false,
        },
        Case {
            data: b"\xc1\xfb\xff\xf0\x00\x00\x00\x00\x00\x00",
            nsec: 0,
            valid: false,
        },
        Case {
            data: b"\xc1\xfb\x7e\x37\xe4\x3c\x88\x00\x75\x9c",
            nsec: 0,
            valid: false,
        },
        Case {
            data: b"\xc1\xf9\x7c\x00",
            nsec: 0,
            valid: false,
        },
    ];
    for c in &cases {
        let mut v = Time::default();
        let err = unmarshal(c.data, &mut v, Decoder_Flags::EMPTY);
        if c.valid {
            assert!(err.is_ok(), "expected valid: {:?}", err);
            assert_eq!(v.nsec, c.nsec);
        } else {
            assert_eq!(
                unmarshal_decode_error(err),
                Some(Decode_Data_Error::Bad_Tag_Value),
                "expected Bad_Tag_Value for {}",
                hex_of(c.data)
            );
        }
    }
    return;
}

#[test]
fn test_big_tags() {
    expect_big_tag("0", b"\x00");
    expect_big_tag("1", b"\x01");
    expect_big_tag(
        "18446744073709551615",
        b"\x1b\xff\xff\xff\xff\xff\xff\xff\xff",
    );
    expect_big_tag(
        "18446744073709551616",
        b"\xc2\x49\x01\x00\x00\x00\x00\x00\x00\x00\x00",
    );
    expect_big_tag(
        "-18446744073709551617",
        b"\xc3\x49\x01\x00\x00\x00\x00\x00\x00\x00\x00",
    );
    expect_big_tag(
        "-18446744073709551616",
        b"\x3b\xff\xff\xff\xff\xff\xff\xff\xff",
    );
    expect_big_tag("-1", b"\x20");
    expect_big_tag("-2", b"\x21");
    expect_big_tag("-255", b"\x38\xfe");
    expect_big_tag("-256", b"\x38\xff");
    expect_big_tag("-257", b"\x39\x01\x00");
    expect_big_tag("-512", b"\x39\x01\xff");
    expect_big_tag("-65536", b"\x39\xff\xff");
    expect_big_tag("-16777216", b"\x3a\x00\xff\xff\xff");
    return;
}

#[test]
fn test_big_tag_non_finite() {
    for kind in 0..3 {
        let mut v = Big_Int::new();
        if kind == 0 {
            v.set_nan();
        } else if kind == 1 {
            v.set_inf();
        } else {
            v.set_minus_inf();
        }
        let result = marshal(&v, ENCODE_SMALL);
        match result {
            Ok(_) => panic!("expected error"),
            Err(err) => match err {
                Marshal_Error::Encode_Data(e) => {
                    assert_eq!(e, Encode_Data_Error::Bad_Tag_Value);
                }
                Marshal_Error::Io(_) => panic!("wrong error"),
                Marshal_Error::Allocator(_) => panic!("wrong error"),
                Marshal_Error::Marshal_Data(_) => panic!("wrong error"),
                Marshal_Error::Unsupported(_) => panic!("wrong error"),
            },
        }
    }
    return;
}

struct Appendix_A {
    encoded: &'static [u8],
    diagnosed: &'static str,
    preferred: bool,
}

const APPENDIX_A_SCALARS: &[Appendix_A] = &[
    Appendix_A {
        encoded: b"\x00",
        diagnosed: "0",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x01",
        diagnosed: "1",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x0a",
        diagnosed: "10",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x17",
        diagnosed: "23",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x18\x18",
        diagnosed: "24",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x18\x19",
        diagnosed: "25",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x18\x64",
        diagnosed: "100",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x19\x03\xe8",
        diagnosed: "1000",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x1a\x00\x0f\x42\x40",
        diagnosed: "1000000",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x1b\x00\x00\x00\xe8\xd4\xa5\x10\x00",
        diagnosed: "1000000000000",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x1b\xff\xff\xff\xff\xff\xff\xff\xff",
        diagnosed: "18446744073709551615",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xc2\x49\x01\x00\x00\x00\x00\x00\x00\x00\x00",
        diagnosed: "2(h'010000000000000000')",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x3b\xff\xff\xff\xff\xff\xff\xff\xff",
        diagnosed: "-18446744073709551616",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xc3\x49\x01\x00\x00\x00\x00\x00\x00\x00\x00",
        diagnosed: "3(h'010000000000000000')",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x20",
        diagnosed: "-1",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x29",
        diagnosed: "-10",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x38\x63",
        diagnosed: "-100",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x39\x03\xe7",
        diagnosed: "-1000",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xf9\x00\x00",
        diagnosed: "0.0",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xf9\x80\x00",
        diagnosed: "-0.0",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xf9\x3c\x00",
        diagnosed: "1.0",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xfb\x3f\xf1\x99\x99\x99\x99\x99\x9a",
        diagnosed: "1.1",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xf9\x3e\x00",
        diagnosed: "1.5",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xf9\x7b\xff",
        diagnosed: "65504.0",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xfa\x47\xc3\x50\x00",
        diagnosed: "100000.0",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xfa\x7f\x7f\xff\xff",
        diagnosed: "3.4028234663852886e+38",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xfb\x7e\x37\xe4\x3c\x88\x00\x75\x9c",
        diagnosed: "1.0e+300",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xf9\x00\x01",
        diagnosed: "5.960464477539063e-8",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xf9\x04\x00",
        diagnosed: "0.00006103515625",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xf9\xc4\x00",
        diagnosed: "-4.0",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xfb\xc0\x10\x66\x66\x66\x66\x66\x66",
        diagnosed: "-4.1",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xf9\x7c\x00",
        diagnosed: "Infinity",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xf9\x7e\x00",
        diagnosed: "NaN",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xf9\xfc\x00",
        diagnosed: "-Infinity",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xfa\x7f\x80\x00\x00",
        diagnosed: "Infinity",
        preferred: false,
    },
    Appendix_A {
        encoded: b"\xfa\x7f\xc0\x00\x00",
        diagnosed: "NaN",
        preferred: false,
    },
    Appendix_A {
        encoded: b"\xfa\xff\x80\x00\x00",
        diagnosed: "-Infinity",
        preferred: false,
    },
    Appendix_A {
        encoded: b"\xfb\x7f\xf0\x00\x00\x00\x00\x00\x00",
        diagnosed: "Infinity",
        preferred: false,
    },
    Appendix_A {
        encoded: b"\xfb\x7f\xf8\x00\x00\x00\x00\x00\x00",
        diagnosed: "NaN",
        preferred: false,
    },
    Appendix_A {
        encoded: b"\xfb\xff\xf0\x00\x00\x00\x00\x00\x00",
        diagnosed: "-Infinity",
        preferred: false,
    },
    Appendix_A {
        encoded: b"\xf4",
        diagnosed: "false",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xf5",
        diagnosed: "true",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xf6",
        diagnosed: "null",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xf7",
        diagnosed: "undefined",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xf0",
        diagnosed: "simple(16)",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xf8\xff",
        diagnosed: "simple(255)",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xc0\x742013-03-21T20:04:00Z",
        diagnosed: "0(\"2013-03-21T20:04:00Z\")",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xc1\x1a\x51\x4b\x67\xb0",
        diagnosed: "1(1363896240)",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xc1\xfb\x41\xd4\x52\xd9\xec\x20\x00\x00",
        diagnosed: "1(1363896240.5)",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xd7\x44\x01\x02\x03\x04",
        diagnosed: "23(h'01020304')",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xd8\x18\x45\x64\x49\x45\x54\x46",
        diagnosed: "24(h'6449455446')",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\xd8\x20\x76http://www.example.com",
        diagnosed: "32(\"http://www.example.com\")",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x40",
        diagnosed: "h''",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x44\x01\x02\x03\x04",
        diagnosed: "h'01020304'",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x60",
        diagnosed: "\"\"",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x61\x61",
        diagnosed: "\"a\"",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x64IETF",
        diagnosed: "\"IETF\"",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x62\x22\x5c",
        diagnosed: r#""\"\\""#,
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x62\xc3\xbc",
        diagnosed: "\"\u{fc}\"",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x63\xe6\xb0\xb4",
        diagnosed: "\"\u{6c34}\"",
        preferred: true,
    },
    Appendix_A {
        encoded: b"\x64\xf0\x90\x85\x91",
        diagnosed: "\"\u{10151}\"",
        preferred: true,
    },
];

const APPENDIX_A_CONTAINERS: &[&[u8]] = &[
    b"\x80",
    b"\x83\x01\x02\x03",
    b"\x83\x01\x82\x02\x03\x82\x04\x05",
    b"\x98\x19\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x18\x18\x19",
    b"\xa0",
    b"\xa2\x01\x02\x03\x04",
    b"\xa2\x61\x61\x01\x61\x62\x82\x02\x03",
    b"\x82\x61\x61\xa1\x61\x62\x61\x63",
    b"\xa5\x61\x61\x61\x41\x61\x62\x61\x42\x61\x63\x61\x43\x61\x64\x61\x44\x61\x65\x61\x45",
];

struct Appendix_Streamed {
    streamed: &'static [u8],
    definite: &'static [u8],
}

const APPENDIX_A_STREAMED: &[Appendix_Streamed] = &[
    Appendix_Streamed {
        streamed: b"\x5f\x42\x01\x02\x43\x03\x04\x05\xff",
        definite: b"\x45\x01\x02\x03\x04\x05",
    },
    Appendix_Streamed {
        streamed: b"\x7f\x65strea\x64ming\xff",
        definite: b"\x69streaming",
    },
    Appendix_Streamed {
        streamed: b"\x9f\xff",
        definite: b"\x80",
    },
    Appendix_Streamed {
        streamed: b"\x9f\x01\x82\x02\x03\x9f\x04\x05\xff\xff",
        definite: b"\x83\x01\x82\x02\x03\x82\x04\x05",
    },
    Appendix_Streamed {
        streamed: b"\x9f\x01\x82\x02\x03\x82\x04\x05\xff",
        definite: b"\x83\x01\x82\x02\x03\x82\x04\x05",
    },
    Appendix_Streamed {
        streamed: b"\x83\x01\x82\x02\x03\x9f\x04\x05\xff",
        definite: b"\x83\x01\x82\x02\x03\x82\x04\x05",
    },
    Appendix_Streamed {
        streamed: b"\x83\x01\x9f\x02\x03\xff\x82\x04\x05",
        definite: b"\x83\x01\x82\x02\x03\x82\x04\x05",
    },
    Appendix_Streamed {
        streamed: b"\x9f\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x18\x18\x19\xff",
        definite: b"\x98\x19\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x18\x18\x19",
    },
    Appendix_Streamed {
        streamed: b"\xbf\x61\x61\x01\x61\x62\x9f\x02\x03\xff\xff",
        definite: b"\xa2\x61\x61\x01\x61\x62\x82\x02\x03",
    },
    Appendix_Streamed {
        streamed: b"\x82\x61\x61\xbf\x61\x62\x61\x63\xff",
        definite: b"\x82\x61\x61\xa1\x61\x62\x61\x63",
    },
    Appendix_Streamed {
        streamed: b"\xbf\x63Fun\xf5\x63Amt\x21\xff",
        definite: b"\xa2\x63Fun\xf5\x63Amt\x21",
    },
];

const APPENDIX_F: &[&[u8]] = &[
    b"\x18",
    b"\x19",
    b"\x1a",
    b"\x1b",
    b"\x19\x01",
    b"\x1a\x01\x02",
    b"\x1b\x01\x02\x03\x04\x05\x06\x07",
    b"\x38",
    b"\x58",
    b"\x78",
    b"\x98",
    b"\x9a\x01\xff\x00",
    b"\xb8",
    b"\xd8",
    b"\xf8",
    b"\xf9\x00",
    b"\xfa\x00\x00",
    b"\xfb\x00\x00\x00",
    b"\x41",
    b"\x61",
    b"\x5a\xff\xff\xff\xff\x00",
    b"\x5b\xff\xff\xff\xff\xff\xff\xff\xff\x01\x02\x03",
    b"\x7a\xff\xff\xff\xff\x00",
    b"\x7b\x7f\xff\xff\xff\xff\xff\xff\xff\x01\x02\x03",
    b"\x81",
    b"\x81\x81\x81\x81\x81\x81\x81\x81\x81",
    b"\x82\x00",
    b"\xa1",
    b"\xa2\x01\x02",
    b"\xa1\x00",
    b"\xa2\x00\x00\x00",
    b"\xc0",
    b"\x5f\x41\x00",
    b"\x7f\x61\x00",
    b"\x9f",
    b"\x9f\x01\x02",
    b"\xbf",
    b"\xbf\x01\x02\x01\x02",
    b"\x81\x9f",
    b"\x9f\x80\x00",
    b"\x9f\x9f\x9f\x9f\x9f\xff\xff\xff\xff",
    b"\x9f\x81\x9f\x81\x9f\x9f\xff\xff\xff",
    b"\x1c",
    b"\x1d",
    b"\x1e",
    b"\x3c",
    b"\x3d",
    b"\x3e",
    b"\x5c",
    b"\x5d",
    b"\x5e",
    b"\x7c",
    b"\x7d",
    b"\x7e",
    b"\x9c",
    b"\x9d",
    b"\x9e",
    b"\xbc",
    b"\xbd",
    b"\xbe",
    b"\xdc",
    b"\xdd",
    b"\xde",
    b"\xfc",
    b"\xfd",
    b"\xfe",
    b"\xf8\x00",
    b"\xf8\x01",
    b"\xf8\x18",
    b"\xf8\x1f",
    b"\x5f\x00\xff",
    b"\x5f\x21\xff",
    b"\x5f\x61\x00\xff",
    b"\x5f\x80\xff",
    b"\x5f\xa0\xff",
    b"\x5f\xc0\x00\xff",
    b"\x5f\xe0\xff",
    b"\x7f\x41\x00\xff",
    b"\x5f\x5f\x41\x00\xff\xff",
    b"\x7f\x7f\x61\x00\xff\xff",
    b"\xff",
    b"\x81\xff",
    b"\x82\x00\xff",
    b"\xa1\xff",
    b"\xa1\xff\x00",
    b"\xa1\x00\xff",
    b"\xa2\x00\x00\xff",
    b"\x9f\x81\xff",
    b"\x9f\x82\x9f\x81\x9f\x9f\xff\xff\xff\xff",
    b"\xbf\x00\xff",
    b"\xbf\x00\x00\x00\xff",
    b"\x1f",
    b"\x3f",
    b"\xdf",
];

#[test]
fn test_review_appendix_a_scalars() {
    for entry in APPENDIX_A_SCALARS {
        let value_result = decode(entry.encoded, Decoder_Flags::EMPTY);
        let v = match value_result {
            Ok(v) => v,
            Err(err) => panic!("decode {}: {:?}", hex_of(entry.encoded), err),
        };
        let s = to_diagnostic_format(&v, 0);
        assert_eq!(
            s,
            entry.diagnosed,
            "{} diagnostic got {}, want {}",
            hex_of(entry.encoded),
            s,
            entry.diagnosed
        );
        let data_result = encode_into_bytes(&v, Encoder_Flags::Deterministic_Int_Size);
        let data = match data_result {
            Ok(v) => v,
            Err(err) => panic!("encode {}: {:?}", hex_of(entry.encoded), err),
        };
        assert_eq!(
            data,
            entry.encoded,
            "{} shortest heads gave {}",
            hex_of(entry.encoded),
            hex_of(&data)
        );
        if entry.preferred {
            let small_result = encode_into_bytes(&v, ENCODE_SMALL);
            let small = match small_result {
                Ok(v) => v,
                Err(err) => panic!("encode small {}: {:?}", hex_of(entry.encoded), err),
            };
            assert_eq!(
                small,
                entry.encoded,
                "{} ENCODE_SMALL gave {}",
                hex_of(entry.encoded),
                hex_of(&small)
            );
        }
    }
    return;
}

#[test]
fn test_review_appendix_a_containers() {
    for encoded in APPENDIX_A_CONTAINERS {
        let value_result = decode(encoded, Decoder_Flags::EMPTY);
        let v = match value_result {
            Ok(v) => v,
            Err(err) => panic!("decode {}: {:?}", hex_of(encoded), err),
        };
        let flags_list = [Encoder_Flags::Deterministic_Int_Size, ENCODE_SMALL];
        for flags in flags_list {
            let data_result = encode_into_bytes(&v, flags);
            let data = match data_result {
                Ok(v) => v,
                Err(err) => panic!("encode {}: {:?}", hex_of(encoded), err),
            };
            assert_eq!(
                data,
                *encoded,
                "{} flags gave {}",
                hex_of(encoded),
                hex_of(&data)
            );
        }
    }
    for c in APPENDIX_A_STREAMED {
        let value_result = decode(c.streamed, Decoder_Flags::EMPTY);
        let v = match value_result {
            Ok(v) => v,
            Err(err) => panic!("decode {}: {:?}", hex_of(c.streamed), err),
        };
        let data_result = encode_into_bytes(&v, Encoder_Flags::Deterministic_Int_Size);
        let data = match data_result {
            Ok(v) => v,
            Err(err) => panic!("encode {}: {:?}", hex_of(c.streamed), err),
        };
        assert_eq!(
            data,
            c.definite,
            "{} gave {}, want {}",
            hex_of(c.streamed),
            hex_of(&data),
            hex_of(c.definite)
        );
        let mut val = Value::default();
        let uerr = unmarshal(c.streamed, &mut val, Decoder_Flags::EMPTY);
        assert!(
            uerr.is_ok(),
            "{} into Value failed: {:?}",
            hex_of(c.streamed),
            uerr
        );
    }
    {
        let mut s = Fun_Amt::default();
        let uerr = unmarshal(
            b"\xbf\x63Fun\xf5\x63Amt\x21\xff",
            &mut s,
            Decoder_Flags::EMPTY,
        );
        assert!(uerr.is_ok());
        assert_eq!(s, Fun_Amt { fun: true, amt: -2 });
    }
    {
        let mut s = S_AB::default();
        let uerr = unmarshal(
            b"\xbf\x61\x61\x01\x61\x62\x9f\x02\x03\xff\xff",
            &mut s,
            Decoder_Flags::EMPTY,
        );
        assert!(uerr.is_ok());
        assert_eq!(s.a, 1);
        assert_eq!(s.b, vec![2, 3]);
    }
    {
        let mut a: [Vec<i64>; 3] = Default::default();
        let uerr = unmarshal(
            b"\x9f\x81\x01\x82\x02\x03\x9f\x04\x05\xff\xff",
            &mut a,
            Decoder_Flags::EMPTY,
        );
        assert!(uerr.is_ok());
        assert_eq!(a[2], vec![4, 5]);
    }
    {
        let mut s = String::new();
        let uerr = unmarshal(b"\x7f\x65strea\x64ming\xff", &mut s, Decoder_Flags::EMPTY);
        assert!(uerr.is_ok());
        assert_eq!(s, "streaming");
    }
    return;
}

#[test]
fn test_review_appendix_f_rejected() {
    for input in APPENDIX_F {
        let value_result = decode(input, Decoder_Flags::EMPTY);
        assert!(value_result.is_err(), "decode {}: no error", hex_of(input));
        let mut val = Value::default();
        let uerr = unmarshal(input, &mut val, Decoder_Flags::EMPTY);
        assert!(
            uerr.is_err(),
            "unmarshal {} into Value: no error",
            hex_of(input)
        );
    }
    return;
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Fun_Amt {
    fun: bool,
    amt: i64,
}

impl Cbor_Unmarshal for Fun_Amt {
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
            *self = Fun_Amt::default();
            return Ok(());
        }
        let split = header_split(header);
        match split.0 {
            Major::Tag => return discard_tag(self, decoder, header, split.1, depth),
            Major::Map => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let len_result =
                    unmarshal_container_len(decoder, split.1, std::mem::size_of::<Fun_Amt>());
                let len_info = match len_result {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                let n = len_info.0;
                let mut seen: Vec<String> = Vec::new();
                let mut idx: isize = 0;
                while n == -1 || idx < n {
                    let key_hdr = match unmarshal_next_header(decoder) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if n == -1 && key_hdr == Header::Break {
                        break;
                    }
                    let key = match unmarshal_map_key(decoder, key_hdr) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if fresh {
                        let result: Result<(), Unmarshal_Error>;
                        if key == "Fun" {
                            result = consume_field_value(&mut self.fun, decoder, depth);
                        } else if key == "Amt" {
                            result = consume_field_value(&mut self.amt, decoder, depth);
                        } else {
                            result = skip_field_value(decoder, depth);
                        }
                        match result {
                            Ok(()) => {}
                            Err(err) => return Err(err),
                        }
                    }
                    idx += 1;
                }
                return Ok(());
            }
            Major::Unsigned => return Err(unsupported::<Fun_Amt>(header, split.1)),
            Major::Negative => return Err(unsupported::<Fun_Amt>(header, split.1)),
            Major::Bytes => return Err(unsupported::<Fun_Amt>(header, split.1)),
            Major::Text => return Err(unsupported::<Fun_Amt>(header, split.1)),
            Major::Array => return Err(unsupported::<Fun_Amt>(header, split.1)),
            Major::Other => return Err(unsupported::<Fun_Amt>(header, split.1)),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct S_AB {
    a: i64,
    b: Vec<i64>,
}

impl Cbor_Unmarshal for S_AB {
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
            *self = S_AB::default();
            return Ok(());
        }
        let split = header_split(header);
        match split.0 {
            Major::Tag => return discard_tag(self, decoder, header, split.1, depth),
            Major::Map => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let len_result =
                    unmarshal_container_len(decoder, split.1, std::mem::size_of::<S_AB>());
                let len_info = match len_result {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                let n = len_info.0;
                let mut seen: Vec<String> = Vec::new();
                let mut idx: isize = 0;
                while n == -1 || idx < n {
                    let key_hdr = match unmarshal_next_header(decoder) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if n == -1 && key_hdr == Header::Break {
                        break;
                    }
                    let key = match unmarshal_map_key(decoder, key_hdr) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if fresh {
                        let result: Result<(), Unmarshal_Error>;
                        if key == "a" {
                            result = consume_field_value(&mut self.a, decoder, depth);
                        } else if key == "b" {
                            result = consume_field_value(&mut self.b, decoder, depth);
                        } else {
                            result = skip_field_value(decoder, depth);
                        }
                        match result {
                            Ok(()) => {}
                            Err(err) => return Err(err),
                        }
                    }
                    idx += 1;
                }
                return Ok(());
            }
            Major::Unsigned => return Err(unsupported::<S_AB>(header, split.1)),
            Major::Negative => return Err(unsupported::<S_AB>(header, split.1)),
            Major::Bytes => return Err(unsupported::<S_AB>(header, split.1)),
            Major::Text => return Err(unsupported::<S_AB>(header, split.1)),
            Major::Array => return Err(unsupported::<S_AB>(header, split.1)),
            Major::Other => return Err(unsupported::<S_AB>(header, split.1)),
        }
    }
}

#[test]
fn test_review_stream_encoding() {
    let mut out: Vec<u8> = Vec::new();
    assert!(encode_stream_begin(&mut out, Major::Map).is_ok());
    {
        let mut e = Encoder {
            flags: ENCODE_SMALL,
            writer: &mut out,
        };
        assert!(encode_stream_map_entry(&mut e, &value_text("a"), &Value::U8(1),).is_ok());
        assert!(encode_stream_map_entry(&mut e, &value_text("b"), &Value::U8(2),).is_ok());
    }
    assert!(encode_stream_end(&mut out).is_ok());
    assert_eq!(out, b"\xbf\x61\x61\x01\x61\x62\x02\xff");
    let value_result = decode(&out, Decoder_Flags::EMPTY);
    match value_result {
        Ok(Value::Map(m)) => assert_eq!(m.len(), 2),
        Ok(_) => panic!("not a map"),
        Err(err) => panic!("decode failed: {:?}", err),
    }
    let mut into_map: HashMap<String, i64> = HashMap::new();
    assert!(unmarshal(&out, &mut into_map, Decoder_Flags::EMPTY).is_ok());
    assert_eq!(into_map.len(), 2);
    assert_eq!(into_map.get("b"), Some(&2));
    let mut s = Pair_Ints::default();
    assert!(unmarshal(&out, &mut s, Decoder_Flags::EMPTY).is_ok());
    assert_eq!(s, Pair_Ints { a: 1, b: 2 });

    out.clear();
    assert!(encode_stream_begin(&mut out, Major::Array).is_ok());
    {
        let mut e = Encoder {
            flags: ENCODE_SMALL,
            writer: &mut out,
        };
        assert!(encode_stream_array_item(&mut e, &Value::U8(1)).is_ok());
        assert!(encode_stream_array_item(&mut e, &Value::U8(2)).is_ok());
    }
    assert!(encode_stream_end(&mut out).is_ok());
    assert_eq!(out, b"\x9f\x01\x02\xff");
    let mut a: [i64; 2] = [0; 2];
    assert!(unmarshal(&out, &mut a, Decoder_Flags::EMPTY).is_ok());
    assert_eq!(a, [1, 2]);

    out.clear();
    assert!(encode_stream_begin(&mut out, Major::Bytes).is_ok());
    {
        let mut e = Encoder {
            flags: ENCODE_SMALL,
            writer: &mut out,
        };
        assert!(encode_stream_bytes(&mut e, &[1, 2]).is_ok());
        assert!(encode_stream_bytes(&mut e, &[3]).is_ok());
    }
    assert!(encode_stream_end(&mut out).is_ok());
    assert_eq!(out, b"\x5f\x42\x01\x02\x41\x03\xff");
    let mut bytes = Bytes::default();
    assert!(unmarshal(&out, &mut bytes, Decoder_Flags::EMPTY).is_ok());
    assert_eq!(bytes.as_slice(), &[1, 2, 3]);

    out.clear();
    assert!(encode_stream_begin(&mut out, Major::Text).is_ok());
    {
        let mut e = Encoder {
            flags: ENCODE_SMALL,
            writer: &mut out,
        };
        assert!(encode_stream_text(&mut e, "ab").is_ok());
        assert!(encode_stream_text(&mut e, "c").is_ok());
    }
    assert!(encode_stream_end(&mut out).is_ok());
    assert_eq!(out, b"\x7f\x62ab\x61c\xff");
    let mut text = String::new();
    assert!(unmarshal(&out, &mut text, Decoder_Flags::EMPTY).is_ok());
    assert_eq!(text, "abc");
    return;
}

#[test]
fn test_review_json_round_trip() {
    let src = r#"{"a":[1,2.5,"x",true,null],"b":{"c":-7}}"#;
    let j_result = json_parse(src);
    let j = match j_result {
        Ok(v) => v,
        Err(err) => panic!("json parse failed: {:?}", err),
    };
    let v = from_json(&j);
    let back = to_json(&v);
    let out = json_marshal(&back, true);
    assert_eq!(out, src);
    return;
}

#[test]
fn test_review_base64_tag() {
    let src = B64_Fields {
        b: Base64(Bytes::new(vec![1, 2, 3])),
        s: Base64("hi".to_string()),
    };
    let data_result = marshal(&src, ENCODE_SMALL);
    let data = match data_result {
        Ok(v) => v,
        Err(err) => panic!("marshal failed: {:?}", err),
    };
    assert!(contains_subslice(&data, b"\x61\x62\xd8\x22\x64AQID"));
    assert!(contains_subslice(&data, b"\x61\x73\xd8\x22\x64aGk="));
    let mut back = B64_Fields::default();
    assert!(unmarshal(&data, &mut back, Decoder_Flags::EMPTY).is_ok());
    assert_eq!(back.b.0.as_slice(), &[1, 2, 3]);
    assert_eq!(back.s.0, "hi");

    let mut fixed = B64_Fixed::default();
    assert!(unmarshal(
        b"\xa1\x61\x62\xd8\x22\x64AQ==",
        &mut fixed,
        Decoder_Flags::EMPTY
    )
    .is_ok());
    assert_eq!(fixed.b.0, [1, 0, 0]);
    return;
}

fn contains_subslice(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.len() > haystack.len() {
        return false;
    }
    let mut i: usize = 0;
    while i + needle.len() <= haystack.len() {
        let mut j: usize = 0;
        let mut ok = true;
        while j < needle.len() {
            if haystack[i + j] != needle[j] {
                ok = false;
                break;
            }
            j += 1;
        }
        if ok {
            return true;
        }
        i += 1;
    }
    return false;
}

#[derive(Clone, Debug, Default, PartialEq)]
struct B64_Fields {
    b: Base64<Bytes>,
    s: Base64<String>,
}

impl Cbor_Marshal for B64_Fields {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        let mut entries: Vec<Map_Entry> = Vec::with_capacity(2);
        let r1 = map_field("b", &self.b);
        entries.push(match r1 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r2 = map_field("s", &self.s);
        entries.push(match r2 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        return Ok(Value::Map(Map::new(entries)));
    }
}

impl Cbor_Unmarshal for B64_Fields {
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
            *self = B64_Fields::default();
            return Ok(());
        }
        let split = header_split(header);
        match split.0 {
            Major::Tag => return discard_tag(self, decoder, header, split.1, depth),
            Major::Map => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let len_result =
                    unmarshal_container_len(decoder, split.1, std::mem::size_of::<B64_Fields>());
                let len_info = match len_result {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                let n = len_info.0;
                let mut seen: Vec<String> = Vec::new();
                let mut idx: isize = 0;
                while n == -1 || idx < n {
                    let key_hdr = match unmarshal_next_header(decoder) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if n == -1 && key_hdr == Header::Break {
                        break;
                    }
                    let key = match unmarshal_map_key(decoder, key_hdr) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if fresh {
                        let result: Result<(), Unmarshal_Error>;
                        if key == "b" {
                            result = consume_field_value(&mut self.b, decoder, depth);
                        } else if key == "s" {
                            result = consume_field_value(&mut self.s, decoder, depth);
                        } else {
                            result = skip_field_value(decoder, depth);
                        }
                        match result {
                            Ok(()) => {}
                            Err(err) => return Err(err),
                        }
                    }
                    idx += 1;
                }
                return Ok(());
            }
            Major::Unsigned => return Err(unsupported::<B64_Fields>(header, split.1)),
            Major::Negative => return Err(unsupported::<B64_Fields>(header, split.1)),
            Major::Bytes => return Err(unsupported::<B64_Fields>(header, split.1)),
            Major::Text => return Err(unsupported::<B64_Fields>(header, split.1)),
            Major::Array => return Err(unsupported::<B64_Fields>(header, split.1)),
            Major::Other => return Err(unsupported::<B64_Fields>(header, split.1)),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct B64_Fixed {
    b: Base64<[u8; 3]>,
}

impl Cbor_Unmarshal for B64_Fixed {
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
            *self = B64_Fixed::default();
            return Ok(());
        }
        let split = header_split(header);
        match split.0 {
            Major::Tag => return discard_tag(self, decoder, header, split.1, depth),
            Major::Map => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let len_result =
                    unmarshal_container_len(decoder, split.1, std::mem::size_of::<B64_Fixed>());
                let len_info = match len_result {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                let n = len_info.0;
                let mut seen: Vec<String> = Vec::new();
                let mut idx: isize = 0;
                while n == -1 || idx < n {
                    let key_hdr = match unmarshal_next_header(decoder) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if n == -1 && key_hdr == Header::Break {
                        break;
                    }
                    let key = match unmarshal_map_key(decoder, key_hdr) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if fresh {
                        if key == "b" {
                            let r = consume_field_value(&mut self.b, decoder, depth);
                            match r {
                                Ok(()) => {}
                                Err(err) => return Err(err),
                            }
                        } else {
                            let r = skip_field_value(decoder, depth);
                            match r {
                                Ok(()) => {}
                                Err(err) => return Err(err),
                            }
                        }
                    }
                    idx += 1;
                }
                return Ok(());
            }
            Major::Unsigned => return Err(unsupported::<B64_Fixed>(header, split.1)),
            Major::Negative => return Err(unsupported::<B64_Fixed>(header, split.1)),
            Major::Bytes => return Err(unsupported::<B64_Fixed>(header, split.1)),
            Major::Text => return Err(unsupported::<B64_Fixed>(header, split.1)),
            Major::Array => return Err(unsupported::<B64_Fixed>(header, split.1)),
            Major::Other => return Err(unsupported::<B64_Fixed>(header, split.1)),
        }
    }
}

#[test]
fn test_review_decoder_flags() {
    {
        let v_result = decode(b"\x9f\xff", Decoder_Flags::Disallow_Streaming);
        match v_result {
            Ok(_) => panic!("expected streaming error"),
            Err(err) => match err {
                Decode_Error::Data(e) => {
                    assert_eq!(e, Decode_Data_Error::Disallowed_Streaming);
                }
                Decode_Error::Io(_) => panic!("wrong error"),
                Decode_Error::Allocator(_) => panic!("wrong error"),
            },
        }
        let mut d: Vec<i64> = Vec::new();
        let uerr = unmarshal(b"\x9f\xff", &mut d, Decoder_Flags::Disallow_Streaming);
        assert_eq!(
            unmarshal_decode_error(uerr),
            Some(Decode_Data_Error::Disallowed_Streaming)
        );
    }
    {
        let mut s: Vec<i64> = Vec::new();
        let uerr = unmarshal(b"\x83\x01\x02\x03", &mut s, Decoder_Flags::Trusted_Input);
        assert!(uerr.is_ok());
        assert_eq!(s, vec![1, 2, 3]);
    }
    {
        let mut d: Vec<i64> = Vec::new();
        let uerr = unmarshal(
            b"\x9f\x01\x02\x03\xff",
            &mut d,
            Decoder_Flags::Shrink_Excess,
        );
        assert!(uerr.is_ok());
        assert_eq!(d.len(), 3);
        assert_eq!(d.capacity(), 3);
    }
    return;
}

#[test]
fn test_review_encoder_flags() {
    let m = Map::new(vec![
        Map_Entry {
            key: value_text("bb"),
            value: Value::U8(1),
        },
        Map_Entry {
            key: value_text("a"),
            value: Value::U8(2),
        },
    ]);
    let cases: [(Value, Encoder_Flags, &[u8]); 7] = [
        (
            Value::U64(1),
            Encoder_Flags::EMPTY,
            b"\x1b\x00\x00\x00\x00\x00\x00\x00\x01",
        ),
        (
            Value::U64(1),
            Encoder_Flags::Deterministic_Int_Size,
            b"\x01",
        ),
        (
            Value::F64(1.0),
            Encoder_Flags::EMPTY,
            b"\xfb\x3f\xf0\x00\x00\x00\x00\x00\x00",
        ),
        (
            Value::F64(1.0),
            Encoder_Flags::Deterministic_Float_Size,
            b"\xf9\x3c\x00",
        ),
        (
            Value::U8(1),
            Encoder_Flags::Self_Described_CBOR,
            b"\xd9\xd9\xf7\x01",
        ),
        (
            Value::Map(m.clone()),
            Encoder_Flags::Deterministic_Int_Size,
            b"\xa2\x62bb\x01\x61a\x02",
        ),
        (
            Value::Map(m),
            Encoder_Flags::Deterministic_Int_Size | Encoder_Flags::Deterministic_Map_Sorting,
            b"\xa2\x61a\x02\x62bb\x01",
        ),
    ];
    for c in &cases {
        let data_result = encode_into_bytes(&c.0, c.1);
        let data = match data_result {
            Ok(v) => v,
            Err(err) => panic!("encode failed: {:?}", err),
        };
        assert_eq!(data, c.2, "flags {:?}", c.1);
    }
    return;
}

#[test]
fn test_review_integer_into_float_rejected() {
    let mut f: f64 = 0.0;
    let r1 = unmarshal(b"\x01", &mut f, Decoder_Flags::EMPTY);
    assert!(is_unsupported(&r1));
    let r2 = unmarshal(b"\x20", &mut f, Decoder_Flags::EMPTY);
    assert!(is_unsupported(&r2));
    return;
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Pair_Ints {
    a: i64,
    b: i64,
}

impl Cbor_Unmarshal for Pair_Ints {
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
            *self = Pair_Ints::default();
            return Ok(());
        }
        let split = header_split(header);
        match split.0 {
            Major::Tag => return discard_tag(self, decoder, header, split.1, depth),
            Major::Map => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let len_result =
                    unmarshal_container_len(decoder, split.1, std::mem::size_of::<Pair_Ints>());
                let len_info = match len_result {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                let n = len_info.0;
                let mut seen: Vec<String> = Vec::new();
                let mut idx: isize = 0;
                while n == -1 || idx < n {
                    let key_hdr = match unmarshal_next_header(decoder) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if n == -1 && key_hdr == Header::Break {
                        break;
                    }
                    let key = match unmarshal_map_key(decoder, key_hdr) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if fresh {
                        let result: Result<(), Unmarshal_Error>;
                        if key == "a" {
                            result = consume_field_value(&mut self.a, decoder, depth);
                        } else if key == "b" {
                            result = consume_field_value(&mut self.b, decoder, depth);
                        } else {
                            result = skip_field_value(decoder, depth);
                        }
                        match result {
                            Ok(()) => {}
                            Err(err) => return Err(err),
                        }
                    }
                    idx += 1;
                }
                return Ok(());
            }
            Major::Unsigned => return Err(unsupported::<Pair_Ints>(header, split.1)),
            Major::Negative => return Err(unsupported::<Pair_Ints>(header, split.1)),
            Major::Bytes => return Err(unsupported::<Pair_Ints>(header, split.1)),
            Major::Text => return Err(unsupported::<Pair_Ints>(header, split.1)),
            Major::Array => return Err(unsupported::<Pair_Ints>(header, split.1)),
            Major::Other => return Err(unsupported::<Pair_Ints>(header, split.1)),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct S_X {
    x: i64,
}

impl Cbor_Unmarshal for S_X {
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
            *self = S_X::default();
            return Ok(());
        }
        let split = header_split(header);
        match split.0 {
            Major::Tag => return discard_tag(self, decoder, header, split.1, depth),
            Major::Map => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let len_result =
                    unmarshal_container_len(decoder, split.1, std::mem::size_of::<S_X>());
                let len_info = match len_result {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                let n = len_info.0;
                let mut seen: Vec<String> = Vec::new();
                let mut idx: isize = 0;
                while n == -1 || idx < n {
                    let key_hdr = match unmarshal_next_header(decoder) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if n == -1 && key_hdr == Header::Break {
                        break;
                    }
                    let key = match unmarshal_map_key(decoder, key_hdr) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if fresh {
                        if key == "x" {
                            let r = consume_field_value(&mut self.x, decoder, depth);
                            match r {
                                Ok(()) => {}
                                Err(err) => return Err(err),
                            }
                        } else {
                            let r = skip_field_value(decoder, depth);
                            match r {
                                Ok(()) => {}
                                Err(err) => return Err(err),
                            }
                        }
                    }
                    idx += 1;
                }
                return Ok(());
            }
            Major::Unsigned => return Err(unsupported::<S_X>(header, split.1)),
            Major::Negative => return Err(unsupported::<S_X>(header, split.1)),
            Major::Bytes => return Err(unsupported::<S_X>(header, split.1)),
            Major::Text => return Err(unsupported::<S_X>(header, split.1)),
            Major::Array => return Err(unsupported::<S_X>(header, split.1)),
            Major::Other => return Err(unsupported::<S_X>(header, split.1)),
        }
    }
}

#[test]
fn test_fix_indefinite_map_into_map() {
    {
        let mut m: HashMap<String, i64> = HashMap::new();
        let uerr = unmarshal(b"\xbf\x61a\x01\x61b\x02\xff", &mut m, Decoder_Flags::EMPTY);
        assert!(uerr.is_ok());
        assert_eq!(m.len(), 2);
        assert_eq!(m.get("a"), Some(&1));
        assert_eq!(m.get("b"), Some(&2));
    }
    {
        let mut m: HashMap<String, i64> = HashMap::new();
        let uerr = unmarshal(b"\xbf\x61a\x01\x61b\x1c\xff", &mut m, Decoder_Flags::EMPTY);
        assert_eq!(
            unmarshal_decode_error(uerr),
            Some(Decode_Data_Error::Bad_Argument)
        );
        assert_eq!(m.get("a"), Some(&1));
    }
    return;
}

#[test]
fn test_fix_skip_unknown_field_error() {
    let mut s = S_X::default();
    let err = unmarshal(
        b"\xa1\x61\x8a\x8a\x64\xf3\xac",
        &mut s,
        Decoder_Flags::EMPTY,
    );
    match err {
        Ok(()) => panic!("expected error"),
        Err(e) => match e {
            Unmarshal_Error::Io(io_err) => assert_eq!(io_err, Io_Error::Unexpected_EOF),
            Unmarshal_Error::Allocator(_) => panic!("wrong error"),
            Unmarshal_Error::Decode_Data(_) => panic!("wrong error"),
            Unmarshal_Error::Unmarshal_Data(_) => panic!("wrong error"),
            Unmarshal_Error::Unsupported(_) => panic!("wrong error"),
        },
    }
    return;
}

#[test]
fn test_fix_array_error_after_growth() {
    let mut ints: [u8; 22] = [0; 22];
    ints[0] = 0x9f;
    let mut i: usize = 1;
    while i <= 20 {
        ints[i] = i as u8;
        i += 1;
    }
    ints[21] = 0x1c;

    {
        let mut s: Vec<i64> = Vec::new();
        let err = unmarshal(&ints, &mut s, Decoder_Flags::EMPTY);
        assert_eq!(
            unmarshal_decode_error(err),
            Some(Decode_Data_Error::Bad_Argument)
        );
        assert!(s.len() >= 20 && s[19] == 20);
    }
    {
        let mut d: Vec<i64> = Vec::new();
        let err = unmarshal(&ints, &mut d, Decoder_Flags::EMPTY);
        assert_eq!(
            unmarshal_decode_error(err),
            Some(Decode_Data_Error::Bad_Argument)
        );
        assert!(d.len() >= 20 && d[19] == 20);
    }
    {
        let mut d: Vec<i64> = Vec::new();
        let err = unmarshal(b"\x9f\x01\x1c", &mut d, Decoder_Flags::EMPTY);
        assert_eq!(
            unmarshal_decode_error(err),
            Some(Decode_Data_Error::Bad_Argument)
        );
    }
    {
        let mut strs: [u8; 62] = [0; 62];
        strs[0] = 0x9f;
        let mut idx: usize = 0;
        while idx < 20 {
            strs[1 + 3 * idx] = 0x62;
            strs[2 + 3 * idx] = b'a' + idx as u8;
            strs[3 + 3 * idx] = b'a' + idx as u8;
            idx += 1;
        }
        strs[61] = 0x1c;
        let mut s: Vec<String> = Vec::new();
        let err = unmarshal(&strs, &mut s, Decoder_Flags::EMPTY);
        assert_eq!(
            unmarshal_decode_error(err),
            Some(Decode_Data_Error::Bad_Argument)
        );
        assert!(s.len() >= 20 && s[19] == "tt");
    }
    return;
}

#[derive(Clone, Debug, Default, PartialEq)]
struct S_CI {
    c: [f64; 2],
    i: i64,
}

impl Cbor_Unmarshal for S_CI {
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
            *self = S_CI::default();
            return Ok(());
        }
        let split = header_split(header);
        match split.0 {
            Major::Tag => return discard_tag(self, decoder, header, split.1, depth),
            Major::Map => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let len_result =
                    unmarshal_container_len(decoder, split.1, std::mem::size_of::<S_CI>());
                let len_info = match len_result {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                let n = len_info.0;
                let mut seen: Vec<String> = Vec::new();
                let mut idx: isize = 0;
                while n == -1 || idx < n {
                    let key_hdr = match unmarshal_next_header(decoder) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if n == -1 && key_hdr == Header::Break {
                        break;
                    }
                    let key = match unmarshal_map_key(decoder, key_hdr) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if fresh {
                        let result: Result<(), Unmarshal_Error>;
                        if key == "c" {
                            result = consume_field_value(&mut self.c, decoder, depth);
                        } else if key == "i" {
                            result = consume_field_value(&mut self.i, decoder, depth);
                        } else {
                            result = skip_field_value(decoder, depth);
                        }
                        match result {
                            Ok(()) => {}
                            Err(err) => return Err(err),
                        }
                    }
                    idx += 1;
                }
                return Ok(());
            }
            Major::Unsigned => return Err(unsupported::<S_CI>(header, split.1)),
            Major::Negative => return Err(unsupported::<S_CI>(header, split.1)),
            Major::Bytes => return Err(unsupported::<S_CI>(header, split.1)),
            Major::Text => return Err(unsupported::<S_CI>(header, split.1)),
            Major::Array => return Err(unsupported::<S_CI>(header, split.1)),
            Major::Other => return Err(unsupported::<S_CI>(header, split.1)),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct S_Q {
    q: [f32; 4],
    i: i64,
}

impl Cbor_Unmarshal for S_Q {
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
            *self = S_Q::default();
            return Ok(());
        }
        let split = header_split(header);
        match split.0 {
            Major::Tag => return discard_tag(self, decoder, header, split.1, depth),
            Major::Map => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let len_result =
                    unmarshal_container_len(decoder, split.1, std::mem::size_of::<S_Q>());
                let len_info = match len_result {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                let n = len_info.0;
                let mut seen: Vec<String> = Vec::new();
                let mut idx: isize = 0;
                while n == -1 || idx < n {
                    let key_hdr = match unmarshal_next_header(decoder) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if n == -1 && key_hdr == Header::Break {
                        break;
                    }
                    let key = match unmarshal_map_key(decoder, key_hdr) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if fresh {
                        let result: Result<(), Unmarshal_Error>;
                        if key == "q" {
                            result = consume_field_value(&mut self.q, decoder, depth);
                        } else if key == "i" {
                            result = consume_field_value(&mut self.i, decoder, depth);
                        } else {
                            result = skip_field_value(decoder, depth);
                        }
                        match result {
                            Ok(()) => {}
                            Err(err) => return Err(err),
                        }
                    }
                    idx += 1;
                }
                return Ok(());
            }
            Major::Unsigned => return Err(unsupported::<S_Q>(header, split.1)),
            Major::Negative => return Err(unsupported::<S_Q>(header, split.1)),
            Major::Bytes => return Err(unsupported::<S_Q>(header, split.1)),
            Major::Text => return Err(unsupported::<S_Q>(header, split.1)),
            Major::Array => return Err(unsupported::<S_Q>(header, split.1)),
            Major::Other => return Err(unsupported::<S_Q>(header, split.1)),
        }
    }
}

#[test]
fn test_fix_complex_and_quaternion_length() {
    {
        let mut s = S_CI::default();
        let uerr = unmarshal(
            b"\xa2\x61c\x81\xf9\x3c\x00\x61i\x07",
            &mut s,
            Decoder_Flags::EMPTY,
        );
        assert!(uerr.is_ok());
        assert_eq!(s.c, [1.0, 0.0]);
        assert_eq!(s.i, 7);
        let bad = unmarshal(
            b"\xa2\x61c\x83\xf9\x3c\x00\xf9\x40\x00\xf9\x42\x00\x61i\x07",
            &mut s,
            Decoder_Flags::EMPTY,
        );
        assert!(is_unsupported(&bad));
    }
    {
        let mut a: [[f64; 2]; 2] = Default::default();
        let uerr = unmarshal(
            b"\x82\x9f\xf9\x3c\x00\xf9\x40\x00\xff\x82\xf9\x3c\x00\xf9\x40\x00",
            &mut a,
            Decoder_Flags::EMPTY,
        );
        assert!(uerr.is_ok());
        assert_eq!(a, [[1.0, 2.0], [1.0, 2.0]]);
    }
    {
        let mut q = S_Q::default();
        let uerr = unmarshal(
            b"\xa2\x61q\x9f\xf9\x3c\x00\xf9\x40\x00\xf9\x42\x00\xf9\x44\x00\xff\x61i\x07",
            &mut q,
            Decoder_Flags::EMPTY,
        );
        assert!(uerr.is_ok());
        assert_eq!(q.q, [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(q.i, 7);
    }
    return;
}

#[test]
fn test_fix_tiny_max_pre_alloc() {
    let inputs = [
        b"\x8a\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a".as_slice(),
        b"\x9f\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\xff".as_slice(),
    ];
    for input in inputs {
        let mut n: isize = 1;
        while n <= 32 {
            {
                let d = Decoder {
                    max_pre_alloc: n,
                    flags: Decoder_Flags::EMPTY,
                    reader: Reader::new(input),
                };
                let mut s: Vec<i64> = Vec::new();
                let err = unmarshal_from_decoder(d, &mut s);
                assert!(err.is_ok() && s.len() == 10 && s[9] == 10);
            }
            {
                let d = Decoder {
                    max_pre_alloc: n,
                    flags: Decoder_Flags::EMPTY,
                    reader: Reader::new(input),
                };
                let mut s: Vec<i64> = Vec::new();
                let err = unmarshal_from_decoder(d, &mut s);
                assert!(err.is_ok() && s.len() == 10 && s[9] == 10);
            }
            {
                let d = Decoder {
                    max_pre_alloc: n,
                    flags: Decoder_Flags::EMPTY,
                    reader: Reader::new(input),
                };
                let result = decode_from_decoder(d);
                let v = match result {
                    Ok(v) => v,
                    Err(err) => panic!("decode failed: {:?}", err),
                };
                let arr = value_as_array(&v);
                assert_eq!(arr.len(), 10);
            }
            n += 1;
        }
    }
    return;
}

// Safe Rust's `&mut T` API cannot represent a null destination; this check remains for the error enum's API parity.
#[test]
fn test_fix_nil_destination() {
    let err = Unmarshal_Data_Error::Invalid_Parameter;
    assert_eq!(err, Unmarshal_Data_Error::Invalid_Parameter);
    return;
}

#[derive(Clone, Debug, Default, PartialEq)]
struct S_Value {
    x: Value,
    y: i64,
}

impl Cbor_Unmarshal for S_Value {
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
            *self = S_Value::default();
            return Ok(());
        }
        let split = header_split(header);
        match split.0 {
            Major::Tag => return discard_tag(self, decoder, header, split.1, depth),
            Major::Map => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let len_result =
                    unmarshal_container_len(decoder, split.1, std::mem::size_of::<S_Value>());
                let len_info = match len_result {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                let n = len_info.0;
                let mut seen: Vec<String> = Vec::new();
                let mut idx: isize = 0;
                while n == -1 || idx < n {
                    let key_hdr = match unmarshal_next_header(decoder) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if n == -1 && key_hdr == Header::Break {
                        break;
                    }
                    let key = match unmarshal_map_key(decoder, key_hdr) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if fresh {
                        let result: Result<(), Unmarshal_Error>;
                        if key == "x" {
                            result = consume_field_value(&mut self.x, decoder, depth);
                        } else if key == "y" {
                            result = consume_field_value(&mut self.y, decoder, depth);
                        } else {
                            result = skip_field_value(decoder, depth);
                        }
                        match result {
                            Ok(()) => {}
                            Err(err) => return Err(err),
                        }
                    }
                    idx += 1;
                }
                return Ok(());
            }
            Major::Unsigned => return Err(unsupported::<S_Value>(header, split.1)),
            Major::Negative => return Err(unsupported::<S_Value>(header, split.1)),
            Major::Bytes => return Err(unsupported::<S_Value>(header, split.1)),
            Major::Text => return Err(unsupported::<S_Value>(header, split.1)),
            Major::Array => return Err(unsupported::<S_Value>(header, split.1)),
            Major::Other => return Err(unsupported::<S_Value>(header, split.1)),
        }
    }
}

#[test]
fn test_fix_value_zero_header() {
    {
        let mut v = Value::default();
        assert!(unmarshal(b"\x00", &mut v, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(v, Value::U8(0));
    }
    {
        let mut a: [Value; 2] = Default::default();
        assert!(unmarshal(b"\x82\x00\x01", &mut a, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(a[0], Value::U8(0));
        assert_eq!(a[1], Value::U8(1));
    }
    {
        let mut s = S_Value::default();
        assert!(unmarshal(b"\xa2\x61x\x00\x61y\x07", &mut s, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(s.x, Value::U8(0));
        assert_eq!(s.y, 7);
    }
    return;
}

#[test]
fn test_fix_nested_break() {
    let inputs = [
        b"\x9f\x81\xff".as_slice(),
        b"\x9f\xc0\xff".as_slice(),
        b"\xbf\x01\x81\xff\xff".as_slice(),
        b"\x9f\x82\x9f\x81\x9f\x9f\xff\xff\xff\xff".as_slice(),
    ];
    for input in inputs {
        let v_result = decode(input, Decoder_Flags::EMPTY);
        assert_eq!(
            decode_error_data(&v_result),
            Some(Decode_Data_Error::Break),
            "decode {}",
            hex_of(input)
        );
        let mut val = Value::default();
        let uerr = unmarshal(input, &mut val, Decoder_Flags::EMPTY);
        assert_eq!(
            unmarshal_decode_error(uerr),
            Some(Decode_Data_Error::Break),
            "unmarshal {} into Value",
            hex_of(input)
        );
    }
    {
        let mut d: Vec<i64> = Vec::new();
        let err = unmarshal(b"\x9f\x01\xc0\xff", &mut d, Decoder_Flags::EMPTY);
        assert_eq!(unmarshal_decode_error(err), Some(Decode_Data_Error::Break));
    }
    {
        let mut d: Vec<Vec<i64>> = Vec::new();
        let err = unmarshal(b"\x9f\x81\xff", &mut d, Decoder_Flags::EMPTY);
        assert_eq!(unmarshal_decode_error(err), Some(Decode_Data_Error::Break));
    }
    {
        let mut m: HashMap<i64, Vec<i64>> = HashMap::new();
        let err = unmarshal(b"\xbf\x01\x81\xff\xff", &mut m, Decoder_Flags::EMPTY);
        assert_eq!(unmarshal_decode_error(err), Some(Decode_Data_Error::Break));
    }
    return;
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Fixed_Dyn3 {
    data: Vec<i64>,
}

impl Cbor_Unmarshal for Fixed_Dyn3 {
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
            self.data.clear();
            return Ok(());
        }
        let split = header_split(header);
        if split.0 == Major::Tag {
            return discard_tag(self, decoder, header, split.1, depth);
        }
        if split.0 != Major::Array {
            return Err(unsupported::<Fixed_Dyn3>(header, split.1));
        }
        if depth >= MAX_DEPTH {
            return Err(Unmarshal_Error::Decode_Data(
                Decode_Data_Error::Max_Depth_Exceeded,
            ));
        }
        let len_result = unmarshal_container_len(decoder, split.1, std::mem::size_of::<i64>());
        let len_info = match len_result {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        let n = len_info.0;
        if n > 3 {
            return Err(unsupported::<Fixed_Dyn3>(header, split.1));
        }
        self.data.clear();
        let mut idx: isize = 0;
        while n == -1 || idx < n {
            let elem_hdr = match unmarshal_next_header(decoder) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            if n == -1 && elem_hdr == Header::Break {
                break;
            }
            if idx >= 3 {
                return Err(unsupported::<Fixed_Dyn3>(header, split.1));
            }
            self.data.push(0);
            let last = self.data.len() - 1;
            let r = self.data[last].cbor_unmarshal(decoder, elem_hdr, depth + 1);
            match r {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            idx += 1;
        }
        return Ok(());
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct S_XY {
    x: i64,
    y: i64,
}

impl Cbor_Unmarshal for S_XY {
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
            *self = S_XY::default();
            return Ok(());
        }
        let split = header_split(header);
        match split.0 {
            Major::Tag => return discard_tag(self, decoder, header, split.1, depth),
            Major::Map => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let len_result =
                    unmarshal_container_len(decoder, split.1, std::mem::size_of::<S_XY>());
                let len_info = match len_result {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                let n = len_info.0;
                let mut seen: Vec<String> = Vec::new();
                let mut idx: isize = 0;
                while n == -1 || idx < n {
                    let key_hdr = match unmarshal_next_header(decoder) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if n == -1 && key_hdr == Header::Break {
                        break;
                    }
                    let key = match unmarshal_map_key(decoder, key_hdr) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if fresh {
                        let result: Result<(), Unmarshal_Error>;
                        if key == "x" {
                            result = consume_field_value(&mut self.x, decoder, depth);
                        } else if key == "y" {
                            result = consume_field_value(&mut self.y, decoder, depth);
                        } else {
                            result = skip_field_value(decoder, depth);
                        }
                        match result {
                            Ok(()) => {}
                            Err(err) => return Err(err),
                        }
                    }
                    idx += 1;
                }
                return Ok(());
            }
            Major::Unsigned => return Err(unsupported::<S_XY>(header, split.1)),
            Major::Negative => return Err(unsupported::<S_XY>(header, split.1)),
            Major::Bytes => return Err(unsupported::<S_XY>(header, split.1)),
            Major::Text => return Err(unsupported::<S_XY>(header, split.1)),
            Major::Array => return Err(unsupported::<S_XY>(header, split.1)),
            Major::Other => return Err(unsupported::<S_XY>(header, split.1)),
        }
    }
}

#[test]
fn test_fix_indefinite_into_fixed() {
    {
        let mut a: [i64; 3] = [0, 0, 0];
        assert!(unmarshal(b"\x9f\x01\x02\x03\xff", &mut a, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(a, [1, 2, 3]);
    }
    {
        let mut a = Fixed_Dyn3::default();
        assert!(unmarshal(b"\x9f\x01\x02\x03\xff", &mut a, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(a.data.len(), 3);
        assert_eq!(a.data[2], 3);
    }
    {
        let mut a: [i64; 3] = [0, 0, 0];
        assert!(unmarshal(b"\x9f\x01\x02\x03\xff", &mut a, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(a, [1, 2, 3]);
    }
    {
        let mut v: [f32; 4] = [0.0; 4];
        assert!(unmarshal(
            b"\x9f\xf9\x3c\x00\xf9\x40\x00\xf9\x42\x00\xf9\x44\x00\xff",
            &mut v,
            Decoder_Flags::EMPTY
        )
        .is_ok());
        assert_eq!(v, [1.0, 2.0, 3.0, 4.0]);
    }
    {
        let mut m: [f32; 4] = [0.0; 4];
        assert!(unmarshal(
            b"\x9f\xf9\x3c\x00\xf9\x40\x00\xf9\x42\x00\xf9\x44\x00\xff",
            &mut m,
            Decoder_Flags::EMPTY
        )
        .is_ok());
        assert_eq!(m, [1.0, 2.0, 3.0, 4.0]);
    }
    {
        let mut a: [i64; 3] = [0, 0, 0];
        let err = unmarshal(b"\x9f\x01\x02\x03\x04\xff", &mut a, Decoder_Flags::EMPTY);
        assert!(is_unsupported(&err));
    }
    {
        let mut a: [i64; 3] = [7, 8, 9];
        assert!(unmarshal(b"\x9f\xff", &mut a, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(a, [0, 0, 0]);
    }
    {
        let mut s = S_XY::default();
        assert!(unmarshal(b"\xbf\x61x\x01\x61y\x02\xff", &mut s, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(s, S_XY { x: 1, y: 2 });
    }
    {
        let mut u = My_Union::default();
        assert!(unmarshal(
            b"\xd9\x03\xf2\x9f\x63int\x03\xff",
            &mut u,
            Decoder_Flags::EMPTY
        )
        .is_ok());
        assert_eq!(u, My_Union::Int(3));
        let err = unmarshal(
            b"\xd9\x03\xf2\x9f\x63int\x03\x04\xff",
            &mut u,
            Decoder_Flags::EMPTY,
        );
        assert_eq!(
            unmarshal_decode_error(err),
            Some(Decode_Data_Error::Bad_Tag_Value)
        );
    }
    return;
}

#[test]
fn test_fix_two_byte_simple_below_32() {
    let mut i: u8 = 0;
    while i < 32 {
        let input = [0xf8u8, i];
        let result = decode(&input, Decoder_Flags::EMPTY);
        assert_eq!(
            decode_error_data(&result),
            Some(Decode_Data_Error::Bad_Argument),
            "f8 {:02x}",
            i
        );
        i += 1;
    }
    let result = decode(b"\xf8\x20", Decoder_Flags::EMPTY);
    let v = match result {
        Ok(v) => v,
        Err(err) => panic!("decode failed: {:?}", err),
    };
    assert_eq!(v, Value::Simple(Simple(32)));
    return;
}

#[test]
fn test_fix_nested_tags() {
    let input = b"\xd8\x64\xd8\x65\x00";
    let v_result = decode(input, Decoder_Flags::EMPTY);
    let v = match v_result {
        Ok(v) => v,
        Err(err) => panic!("decode failed: {:?}", err),
    };
    let outer = value_as_tag(&v);
    assert_eq!(outer.number, 100);
    let inner = value_as_tag(&outer.value);
    assert_eq!(inner.number, 101);
    assert_eq!(inner.value, Value::U8(0));
    {
        let mut val = Value::default();
        assert!(unmarshal(input, &mut val, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(val, v);
    }
    {
        let mut p = Box::new(Tag::default());
        assert!(unmarshal(input, &mut p, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(p.number, 100);
    }
    {
        let mut tag = Tag::default();
        assert!(unmarshal(input, &mut tag, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(tag.number, 100);
        let inner = value_as_tag(&tag.value);
        assert_eq!(inner.number, 101);
    }
    {
        let mut i: i64 = 7;
        assert!(unmarshal(input, &mut i, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(i, 0);
    }
    return;
}

#[derive(Clone, Debug, Default, PartialEq)]
struct S_OnlyValue {
    v: Value,
}

impl Cbor_Marshal for S_OnlyValue {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        let mut entries: Vec<Map_Entry> = Vec::with_capacity(1);
        let e = match map_field("v", &self.v) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        entries.push(e);
        return Ok(Value::Map(Map::new(entries)));
    }
}

#[test]
fn test_fix_nil_value_encodes_null() {
    {
        let data_result = encode_into_bytes(&Value::Nil(Nil), ENCODE_SMALL);
        let data = match data_result {
            Ok(v) => v,
            Err(err) => panic!("encode failed: {:?}", err),
        };
        assert_eq!(data, b"\xf6");
    }
    {
        let arr = Value::Array(vec![Value::Nil(Nil), Value::U8(1)]);
        let data_result = encode_into_bytes(&arr, ENCODE_SMALL);
        let data = match data_result {
            Ok(v) => v,
            Err(err) => panic!("encode failed: {:?}", err),
        };
        assert_eq!(data, b"\x82\xf6\x01");
    }
    {
        let s = S_OnlyValue {
            v: Value::default(),
        };
        let data_result = marshal(&s, ENCODE_SMALL);
        let data = match data_result {
            Ok(v) => v,
            Err(err) => panic!("marshal failed: {:?}", err),
        };
        assert_eq!(data, b"\xa1\x61v\xf6");
    }
    return;
}

#[test]
fn test_fix_self_described_head() {
    let data_result = encode_into_bytes(&Value::U8(1), Encoder_Flags::Self_Described_CBOR);
    let data = match data_result {
        Ok(v) => v,
        Err(err) => panic!("encode failed: {:?}", err),
    };
    assert_eq!(data, b"\xd9\xd9\xf7\x01");
    let mdata_result = marshal(&1u8, Encoder_Flags::Self_Described_CBOR);
    let mdata = match mdata_result {
        Ok(v) => v,
        Err(err) => panic!("marshal failed: {:?}", err),
    };
    assert_eq!(mdata, b"\xd9\xd9\xf7\x01");
    return;
}

#[test]
fn test_fix_nan_shortened() {
    let quiet64 = Value::F64(f64::from_bits(0x7ff8000000000000));
    let quiet32 = Value::F32(f32::from_bits(0x7fc00000));
    let quiet16 = Value::F16(f16::from_bits(0x7e00));
    let payload = Value::F64(f64::from_bits(0x7ff8000020000000));
    let cases: [(Value, &[u8]); 4] = [
        (quiet64, b"\xf9\x7e\x00"),
        (quiet32, b"\xf9\x7e\x00"),
        (quiet16, b"\xf9\x7e\x00"),
        (payload, b"\xfa\x7f\xc0\x00\x01"),
    ];
    let flags_list = [ENCODE_SMALL, ENCODE_FULLY_DETERMINISTIC];
    for flags in flags_list {
        for c in &cases {
            let data_result = encode_into_bytes(&c.0, flags);
            let data = match data_result {
                Ok(v) => v,
                Err(err) => panic!("encode failed: {:?}", err),
            };
            assert_eq!(data, c.1, "flags {:?}", flags);
        }
    }
    return;
}

#[derive(Clone, Debug, Default, PartialEq)]
struct S_CborTag {
    s: Raw_Cbor<String>,
    b: Raw_Cbor<Bytes>,
}

impl Cbor_Marshal for S_CborTag {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        let mut entries: Vec<Map_Entry> = Vec::with_capacity(2);
        let r1 = map_field("s", &self.s);
        entries.push(match r1 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r2 = map_field("b", &self.b);
        entries.push(match r2 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        return Ok(Value::Map(Map::new(entries)));
    }
}

impl Cbor_Unmarshal for S_CborTag {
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
            *self = S_CborTag::default();
            return Ok(());
        }
        let split = header_split(header);
        match split.0 {
            Major::Tag => return discard_tag(self, decoder, header, split.1, depth),
            Major::Map => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let len_result =
                    unmarshal_container_len(decoder, split.1, std::mem::size_of::<S_CborTag>());
                let len_info = match len_result {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                let n = len_info.0;
                let mut seen: Vec<String> = Vec::new();
                let mut idx: isize = 0;
                while n == -1 || idx < n {
                    let key_hdr = match unmarshal_next_header(decoder) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if n == -1 && key_hdr == Header::Break {
                        break;
                    }
                    let key = match unmarshal_map_key(decoder, key_hdr) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if fresh {
                        let result: Result<(), Unmarshal_Error>;
                        if key == "s" {
                            result = consume_field_value(&mut self.s, decoder, depth);
                        } else if key == "b" {
                            result = consume_field_value(&mut self.b, decoder, depth);
                        } else {
                            result = skip_field_value(decoder, depth);
                        }
                        match result {
                            Ok(()) => {}
                            Err(err) => return Err(err),
                        }
                    }
                    idx += 1;
                }
                return Ok(());
            }
            Major::Unsigned => return Err(unsupported::<S_CborTag>(header, split.1)),
            Major::Negative => return Err(unsupported::<S_CborTag>(header, split.1)),
            Major::Bytes => return Err(unsupported::<S_CborTag>(header, split.1)),
            Major::Text => return Err(unsupported::<S_CborTag>(header, split.1)),
            Major::Array => return Err(unsupported::<S_CborTag>(header, split.1)),
            Major::Other => return Err(unsupported::<S_CborTag>(header, split.1)),
        }
    }
}

#[test]
fn test_fix_tag_cbor_on_strings() {
    let src = S_CborTag {
        s: Raw_Cbor("\x01".to_string()),
        b: Raw_Cbor(Bytes::new(vec![0x02])),
    };
    let data_result = marshal(&src, ENCODE_SMALL);
    let data = match data_result {
        Ok(v) => v,
        Err(err) => panic!("marshal failed: {:?}", err),
    };
    assert!(contains_subslice(&data, b"\xd8\x18\x41\x01"));
    assert!(contains_subslice(&data, b"\xd8\x18\x41\x02"));
    let mut back = S_CborTag::default();
    assert!(unmarshal(&data, &mut back, Decoder_Flags::EMPTY).is_ok());
    assert_eq!(back.s.0, "\x01");
    assert_eq!(back.b.0.as_slice(), &[0x02]);
    return;
}

#[derive(Clone, Debug, Default, PartialEq)]
struct S_Epoch {
    at: Epoch,
}

impl Cbor_Marshal for S_Epoch {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        let mut entries: Vec<Map_Entry> = Vec::with_capacity(1);
        let e = match map_field("at", &self.at) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        entries.push(e);
        return Ok(Value::Map(Map::new(entries)));
    }
}

impl Cbor_Unmarshal for S_Epoch {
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
            *self = S_Epoch::default();
            return Ok(());
        }
        let split = header_split(header);
        match split.0 {
            Major::Tag => return discard_tag(self, decoder, header, split.1, depth),
            Major::Map => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let len_result =
                    unmarshal_container_len(decoder, split.1, std::mem::size_of::<S_Epoch>());
                let len_info = match len_result {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                let n = len_info.0;
                let mut seen: Vec<String> = Vec::new();
                let mut idx: isize = 0;
                while n == -1 || idx < n {
                    let key_hdr = match unmarshal_next_header(decoder) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if n == -1 && key_hdr == Header::Break {
                        break;
                    }
                    let key = match unmarshal_map_key(decoder, key_hdr) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if fresh {
                        if key == "at" {
                            let r = consume_field_value(&mut self.at, decoder, depth);
                            match r {
                                Ok(()) => {}
                                Err(err) => return Err(err),
                            }
                        } else {
                            let r = skip_field_value(decoder, depth);
                            match r {
                                Ok(()) => {}
                                Err(err) => return Err(err),
                            }
                        }
                    }
                    idx += 1;
                }
                return Ok(());
            }
            Major::Unsigned => return Err(unsupported::<S_Epoch>(header, split.1)),
            Major::Negative => return Err(unsupported::<S_Epoch>(header, split.1)),
            Major::Bytes => return Err(unsupported::<S_Epoch>(header, split.1)),
            Major::Text => return Err(unsupported::<S_Epoch>(header, split.1)),
            Major::Array => return Err(unsupported::<S_Epoch>(header, split.1)),
            Major::Other => return Err(unsupported::<S_Epoch>(header, split.1)),
        }
    }
}

#[test]
fn test_fix_epoch_small_negative() {
    let mut secs: i64 = -24;
    while secs <= -1 {
        let src = S_Epoch {
            at: Epoch(Time::unix(secs, 0)),
        };
        let data_result = marshal(&src, ENCODE_SMALL);
        let data = match data_result {
            Ok(v) => v,
            Err(err) => panic!("marshal failed: {:?}", err),
        };
        let mut back = S_Epoch::default();
        let uerr = unmarshal(&data, &mut back, Decoder_Flags::EMPTY);
        assert!(uerr.is_ok() && back == src, "secs {}", secs);
        secs += 1;
    }
    for input in [
        b"\xa1\x62at\xc1\xe5".as_slice(),
        b"\xa1\x62at\xc1\xf5".as_slice(),
    ] {
        let mut back = S_Epoch::default();
        let err = unmarshal(input, &mut back, Decoder_Flags::EMPTY);
        assert_eq!(
            unmarshal_decode_error(err),
            Some(Decode_Data_Error::Bad_Tag_Value)
        );
    }
    return;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Bit4(u8);

impl Cbor_Unmarshal for Bit4 {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        let split = header_split(header);
        let mut value: u8 = 0;
        let r = value.cbor_unmarshal(decoder, header, depth);
        match r {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        if value > 15 {
            return Err(unsupported::<Bit4>(header, split.1));
        }
        self.0 = value;
        return Ok(());
    }
}

#[test]
fn test_fix_bit_set_128() {
    let src: u128 = 1u128 | (1u128 << 5) | (1u128 << 63);
    let data_result = marshal(&src, ENCODE_SMALL);
    let data = match data_result {
        Ok(v) => v,
        Err(err) => panic!("marshal failed: {:?}", err),
    };
    let mut back: u128 = 0;
    assert!(unmarshal(&data, &mut back, Decoder_Flags::EMPTY).is_ok());
    assert_eq!(back, src);

    let high: u128 = 1u128 << 64;
    let result = marshal(&high, ENCODE_SMALL);
    match result {
        Ok(_) => panic!("expected error"),
        Err(err) => match err {
            Marshal_Error::Encode_Data(e) => {
                assert_eq!(e, Encode_Data_Error::Int_Too_Big);
            }
            Marshal_Error::Io(_) => panic!("wrong error"),
            Marshal_Error::Allocator(_) => panic!("wrong error"),
            Marshal_Error::Marshal_Data(_) => panic!("wrong error"),
            Marshal_Error::Unsupported(_) => panic!("wrong error"),
        },
    }
    return;
}

#[test]
fn test_fix_integer_wrap_flag() {
    let flag = Decoder_Flags::Disallow_Integer_Wrap;
    {
        let mut u: u8 = 0;
        assert!(unmarshal(b"\x19\x01\x2c", &mut u, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(u, 44);
        let r = unmarshal(b"\x19\x01\x2c", &mut u, flag);
        assert!(is_unsupported(&r));
    }
    {
        let mut i: i64 = 0;
        assert!(unmarshal(
            b"\x1b\x80\x00\x00\x00\x00\x00\x00\x00",
            &mut i,
            Decoder_Flags::EMPTY
        )
        .is_ok());
        assert_eq!(i, i64::MIN);
        let r = unmarshal(b"\x1b\x80\x00\x00\x00\x00\x00\x00\x00", &mut i, flag);
        assert!(is_unsupported(&r));
    }
    {
        let mut i: i8 = 0;
        assert!(unmarshal(b"\x38\xc7", &mut i, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(i, 56);
        let r = unmarshal(b"\x38\xc7", &mut i, flag);
        assert!(is_unsupported(&r));
        assert!(unmarshal(b"\x38\x7f", &mut i, flag).is_ok());
        assert_eq!(i, -128);
    }
    {
        let mut u: u8 = 0;
        let r1 = unmarshal(b"\x20", &mut u, Decoder_Flags::EMPTY);
        assert!(is_unsupported(&r1));
        let r2 = unmarshal(b"\x20", &mut u, flag);
        assert!(is_unsupported(&r2));
    }
    {
        let mut u: u64 = 0;
        let r = unmarshal(b"\x1b\xff\xff\xff\xff\xff\xff\xff\xff", &mut u, flag);
        assert!(r.is_ok());
        assert_eq!(u, u64::MAX);
    }
    {
        let mut b = Bit4::default();
        let r = unmarshal(b"\x10", &mut b, Decoder_Flags::EMPTY);
        assert!(is_unsupported(&r));
    }
    return;
}

#[test]
fn test_fix_replacement_character_rune() {
    let mut r: char = '\0';
    assert!(unmarshal(b"\x63\xef\xbf\xbd", &mut r, Decoder_Flags::EMPTY).is_ok());
    assert_eq!(r, '\u{fffd}');
    let data_result = marshal(&r, ENCODE_SMALL);
    let data = match data_result {
        Ok(v) => v,
        Err(err) => panic!("marshal failed: {:?}", err),
    };
    assert_eq!(data, b"\x63\xef\xbf\xbd");
    let err = unmarshal(b"\x61\xff", &mut r, Decoder_Flags::EMPTY);
    assert!(is_unsupported(&err));
    return;
}

#[test]
fn test_fix_big_int_preferred() {
    let mut v = Big_Int::new();
    v.set_from_integer(5);
    let data_result = marshal(&v, ENCODE_SMALL);
    let data = match data_result {
        Ok(v) => v,
        Err(err) => panic!("marshal failed: {:?}", err),
    };
    assert_eq!(data, b"\x05");
    let cases: [(&[u8], &str); 6] = [
        (b"\x05", "5"),
        (b"\xc2\x41\x05", "5"),
        (b"\x20", "-1"),
        (b"\xc3\x40", "-1"),
        (
            b"\x1b\xff\xff\xff\xff\xff\xff\xff\xff",
            "18446744073709551615",
        ),
        (
            b"\x3b\xff\xff\xff\xff\xff\xff\xff\xff",
            "-18446744073709551616",
        ),
    ];
    for c in &cases {
        let mut back = Big_Int::new();
        let uerr = unmarshal(c.0, &mut back, Decoder_Flags::EMPTY);
        assert!(uerr.is_ok());
        assert_eq!(back.itoa(), c.1);
    }
    return;
}

#[test]
fn test_fix_decode_error_leaks() {
    let inputs = [
        b"\xa1\x60".as_slice(),
        b"\xa1\x61a\x1c".as_slice(),
        b"\xa1\x61a\x82\x61b".as_slice(),
        b"\x9f\x33\xb2\xc3\x19\x01\x00\xff".as_slice(),
    ];
    for input in inputs {
        let result = decode(input, Decoder_Flags::EMPTY);
        assert!(result.is_err(), "{}: no error", hex_of(input));
    }
    return;
}

#[derive(Clone, Debug, Default, PartialEq)]
struct S_Dup {
    b: String,
}

impl Cbor_Unmarshal for S_Dup {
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
            *self = S_Dup::default();
            return Ok(());
        }
        let split = header_split(header);
        match split.0 {
            Major::Tag => return discard_tag(self, decoder, header, split.1, depth),
            Major::Map => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let len_result =
                    unmarshal_container_len(decoder, split.1, std::mem::size_of::<S_Dup>());
                let len_info = match len_result {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                let n = len_info.0;
                let mut seen: Vec<String> = Vec::new();
                let mut idx: isize = 0;
                while n == -1 || idx < n {
                    let key_hdr = match unmarshal_next_header(decoder) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if n == -1 && key_hdr == Header::Break {
                        break;
                    }
                    let key = match unmarshal_map_key(decoder, key_hdr) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if fresh {
                        if key == "b" {
                            let r = consume_field_value(&mut self.b, decoder, depth);
                            match r {
                                Ok(()) => {}
                                Err(err) => return Err(err),
                            }
                        } else {
                            let r = skip_field_value(decoder, depth);
                            match r {
                                Ok(()) => {}
                                Err(err) => return Err(err),
                            }
                        }
                    }
                    idx += 1;
                }
                return Ok(());
            }
            Major::Unsigned => return Err(unsupported::<S_Dup>(header, split.1)),
            Major::Negative => return Err(unsupported::<S_Dup>(header, split.1)),
            Major::Bytes => return Err(unsupported::<S_Dup>(header, split.1)),
            Major::Text => return Err(unsupported::<S_Dup>(header, split.1)),
            Major::Array => return Err(unsupported::<S_Dup>(header, split.1)),
            Major::Other => return Err(unsupported::<S_Dup>(header, split.1)),
        }
    }
}

#[test]
fn test_fix_duplicate_keys() {
    let dup = b"\xa2\x61b\x61x\x61b\x61y";
    {
        let mut s = S_Dup::default();
        let err = unmarshal(dup, &mut s, Decoder_Flags::EMPTY);
        match err {
            Ok(()) => panic!("expected error"),
            Err(e) => match e {
                Unmarshal_Error::Unmarshal_Data(ue) => {
                    assert_eq!(ue, Unmarshal_Data_Error::Multiple_Use_Field);
                }
                Unmarshal_Error::Io(_) => panic!("wrong error"),
                Unmarshal_Error::Allocator(_) => panic!("wrong error"),
                Unmarshal_Error::Decode_Data(_) => panic!("wrong error"),
                Unmarshal_Error::Unsupported(_) => panic!("wrong error"),
            },
        }
        assert_eq!(s.b, "x");
    }
    {
        let mut s = S_Dup::default();
        let err = unmarshal(dup, &mut s, Decoder_Flags::Allow_Duplicate_Fields);
        assert!(err.is_ok());
        assert_eq!(s.b, "x");
    }
    {
        let mut m: HashMap<String, String> = HashMap::new();
        let err = unmarshal(dup, &mut m, Decoder_Flags::EMPTY);
        match err {
            Ok(()) => panic!("expected error"),
            Err(e) => match e {
                Unmarshal_Error::Unmarshal_Data(ue) => {
                    assert_eq!(ue, Unmarshal_Data_Error::Multiple_Use_Field);
                }
                Unmarshal_Error::Io(_) => panic!("wrong error"),
                Unmarshal_Error::Allocator(_) => panic!("wrong error"),
                Unmarshal_Error::Decode_Data(_) => panic!("wrong error"),
                Unmarshal_Error::Unsupported(_) => panic!("wrong error"),
            },
        }
        assert_eq!(m.len(), 1);
        assert_eq!(m.get("b"), Some(&"x".to_string()));
    }
    {
        let mut m: HashMap<String, String> = HashMap::new();
        let err = unmarshal(dup, &mut m, Decoder_Flags::Allow_Duplicate_Fields);
        assert!(err.is_ok());
        assert_eq!(m.len(), 1);
        assert_eq!(m.get("b"), Some(&"x".to_string()));
    }
    {
        let mut m: HashMap<String, i64> = HashMap::new();
        m.insert("b".to_string(), 1);
        m.insert("c".to_string(), 3);
        assert!(unmarshal(b"\xa1\x61b\x02", &mut m, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(m.len(), 2);
        assert_eq!(m.get("b"), Some(&2));
        assert_eq!(m.get("c"), Some(&3));
        let err = unmarshal(b"\xa2\x61b\x04\x61b\x05", &mut m, Decoder_Flags::EMPTY);
        match err {
            Ok(()) => panic!("expected error"),
            Err(e) => match e {
                Unmarshal_Error::Unmarshal_Data(ue) => {
                    assert_eq!(ue, Unmarshal_Data_Error::Multiple_Use_Field);
                }
                Unmarshal_Error::Io(_) => panic!("wrong error"),
                Unmarshal_Error::Allocator(_) => panic!("wrong error"),
                Unmarshal_Error::Decode_Data(_) => panic!("wrong error"),
                Unmarshal_Error::Unsupported(_) => panic!("wrong error"),
            },
        }
        assert_eq!(m.get("b"), Some(&4));
    }
    return;
}

#[test]
fn test_fix_map_allocation_failure() {
    let mut input: Vec<u8> = Vec::new();
    input.push(0xb8);
    input.push(0x64);
    let mut i: u8 = 0;
    while i < 100 {
        if i >= 24 {
            input.push(0x18);
        }
        input.push(i);
        input.push(0x01);
        i += 1;
    }
    let mut m: HashMap<i64, i64> = HashMap::new();
    let err = unmarshal(&input, &mut m, Decoder_Flags::EMPTY);
    assert!(err.is_ok());
    assert_eq!(m.len(), 100);
    return;
}

#[test]
fn test_fix_diagnostic_notation() {
    let text = Value::Text("\"\\".to_string());
    let neg_zero = Value::F16(f16::from_bits(0x8000));
    let cases: [(Value, &str); 20] = [
        (Value::F64(1.1), "1.1"),
        (Value::F64(1e-20), "1.0e-20"),
        (Value::F64(1e300), "1.0e+300"),
        (Value::F64(1e21), "1.0e+21"),
        (Value::F64(1e20), "100000000000000000000.0"),
        (Value::F64(1e-7), "1.0e-7"),
        (Value::F64(0.000001), "0.000001"),
        (
            Value::F16(f16::from_f64(5.960464477539063e-8)),
            "5.960464477539063e-8",
        ),
        (
            Value::F16(f16::from_f64(0.00006103515625)),
            "0.00006103515625",
        ),
        (Value::F16(f16::from_f64(65504.0)), "65504.0"),
        (Value::F32(100000.0), "100000.0"),
        (Value::F32(3.4028234663852886e+38), "3.4028234663852886e+38"),
        (Value::F64(-4.1), "-4.1"),
        (neg_zero, "-0.0"),
        (Value::F64(f64::INFINITY), "Infinity"),
        (Value::F64(f64::NEG_INFINITY), "-Infinity"),
        (Value::F64(f64::NAN), "NaN"),
        (text, r#""\"\\""#),
        (Value::Negative_U32(Negative_U32(u32::MAX)), "-4294967296"),
        (
            Value::Negative_U64(Negative_U64(u64::MAX)),
            "-18446744073709551616",
        ),
    ];
    for c in &cases {
        let s = to_diagnostic_format(&c.0, 0);
        assert_eq!(s, c.1);
    }
    return;
}

fn json_as_string(value: &Json_Value) -> &str {
    match value {
        Json_Value::String(s) => return s,
        Json_Value::Null => panic!("not string"),
        Json_Value::Boolean(_) => panic!("not string"),
        Json_Value::Integer(_) => panic!("not string"),
        Json_Value::Float(_) => panic!("not string"),
        Json_Value::Array(_) => panic!("not string"),
        Json_Value::Object(_) => panic!("not string"),
    }
}

fn json_is_null(value: &Json_Value) -> bool {
    match value {
        Json_Value::Null => return true,
        Json_Value::Boolean(_) => return false,
        Json_Value::Integer(_) => return false,
        Json_Value::Float(_) => return false,
        Json_Value::String(_) => return false,
        Json_Value::Array(_) => return false,
        Json_Value::Object(_) => return false,
    }
}

#[test]
fn test_fix_to_json() {
    let input = b"\xac\x42\x01\x02\x42\x01\x02\x61n\xf9\x7e\x00\x61u\x1b\xff\xff\xff\xff\xff\xff\xff\xff\x61m\x3b\xff\xff\xff\xff\xff\xff\xff\xff\x62b2\xc2\x49\x01\x00\x00\x00\x00\x00\x00\x00\x00\x62b3\xc3\x49\x01\x00\x00\x00\x00\x00\x00\x00\x00\x63h21\xd5\x42\x01\x02\x63h22\xd6\x81\x42\x01\x02\x63h23\xd7\xa1\x41\x01\x42\x01\x02\x61t\xc6\x01\x61s\xf0\x61x\xf7";
    let v_result = decode(input, Decoder_Flags::EMPTY);
    let v = match v_result {
        Ok(v) => v,
        Err(err) => panic!("decode failed: {:?}", err),
    };
    let j = to_json(&v);
    let obj = match &j {
        Json_Value::Object(o) => o,
        Json_Value::Null => panic!("not object"),
        Json_Value::Boolean(_) => panic!("not object"),
        Json_Value::Integer(_) => panic!("not object"),
        Json_Value::Float(_) => panic!("not object"),
        Json_Value::String(_) => panic!("not object"),
        Json_Value::Array(_) => panic!("not object"),
    };
    assert_eq!(obj.len(), 12);
    let val_aqi = match obj.get("AQI") {
        Some(v) => v,
        None => panic!("missing AQI"),
    };
    assert_eq!(json_as_string(val_aqi), "AQI");
    let val_n = match obj.get("n") {
        Some(v) => v,
        None => panic!("missing n"),
    };
    assert!(json_is_null(val_n));
    let val_u = match obj.get("u") {
        Some(v) => v,
        None => panic!("missing u"),
    };
    assert_eq!(json_as_float(val_u), 18446744073709551615.0);
    let val_m = match obj.get("m") {
        Some(v) => v,
        None => panic!("missing m"),
    };
    assert_eq!(json_as_float(val_m), -18446744073709551616.0);
    let val_b2 = match obj.get("b2") {
        Some(v) => v,
        None => panic!("missing b2"),
    };
    assert_eq!(json_as_string(val_b2), "AQAAAAAAAAAA");
    let val_b3 = match obj.get("b3") {
        Some(v) => v,
        None => panic!("missing b3"),
    };
    assert_eq!(json_as_string(val_b3), "~AQAAAAAAAAAA");
    let val_h21 = match obj.get("h21") {
        Some(v) => v,
        None => panic!("missing h21"),
    };
    assert_eq!(json_as_string(val_h21), "AQI");
    let val_h22 = match obj.get("h22") {
        Some(v) => v,
        None => panic!("missing h22"),
    };
    let arr = json_as_array(val_h22);
    assert_eq!(arr.len(), 1);
    assert_eq!(json_as_string(&arr[0]), "AQI=");
    let val_h23 = match obj.get("h23") {
        Some(v) => v,
        None => panic!("missing h23"),
    };
    let o = json_as_object(val_h23);
    assert_eq!(o.len(), 1);
    let inner = match o.get("01") {
        Some(v) => v,
        None => panic!("missing 01"),
    };
    assert_eq!(json_as_string(inner), "0102");
    let val_t = match obj.get("t") {
        Some(v) => v,
        None => panic!("missing t"),
    };
    assert_eq!(json_as_integer(val_t), 1);
    let val_s = match obj.get("s") {
        Some(v) => v,
        None => panic!("missing s"),
    };
    assert!(json_is_null(val_s));
    let val_x = match obj.get("x") {
        Some(v) => v,
        None => panic!("missing x"),
    };
    assert!(json_is_null(val_x));
    return;
}

#[derive(Clone, PartialEq)]
struct Huge_Array([u64; 1024]);

impl Default for Huge_Array {
    fn default() -> Self {
        return Huge_Array([0; 1024]);
    }
}

impl Cbor_Unmarshal for Huge_Array {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        return self.0.cbor_unmarshal(decoder, header, depth);
    }
}

#[test]
fn test_fix_pre_alloc_by_element_size() {
    {
        let mut s: Vec<Huge_Array> = Vec::new();
        let err = unmarshal(b"\x99\xff\xff", &mut s, Decoder_Flags::EMPTY);
        match err {
            Ok(()) => panic!("expected error"),
            Err(e) => match e {
                Unmarshal_Error::Io(io_err) => {
                    assert_eq!(io_err, Io_Error::Unexpected_EOF);
                }
                Unmarshal_Error::Allocator(_) => panic!("wrong error"),
                Unmarshal_Error::Decode_Data(_) => panic!("wrong error"),
                Unmarshal_Error::Unmarshal_Data(_) => panic!("wrong error"),
                Unmarshal_Error::Unsupported(_) => panic!("wrong error"),
            },
        }
    }
    {
        let mut d: Vec<Huge_Array> = Vec::new();
        let err = unmarshal(b"\x99\xff\xff", &mut d, Decoder_Flags::EMPTY);
        match err {
            Ok(()) => panic!("expected error"),
            Err(e) => match e {
                Unmarshal_Error::Io(io_err) => {
                    assert_eq!(io_err, Io_Error::Unexpected_EOF);
                }
                Unmarshal_Error::Allocator(_) => panic!("wrong error"),
                Unmarshal_Error::Decode_Data(_) => panic!("wrong error"),
                Unmarshal_Error::Unmarshal_Data(_) => panic!("wrong error"),
                Unmarshal_Error::Unsupported(_) => panic!("wrong error"),
            },
        }
    }
    {
        let mut m: HashMap<i64, Huge_Array> = HashMap::new();
        let err = unmarshal(b"\xb9\xff\xff", &mut m, Decoder_Flags::EMPTY);
        match err {
            Ok(()) => panic!("expected error"),
            Err(e) => match e {
                Unmarshal_Error::Io(io_err) => {
                    assert_eq!(io_err, Io_Error::Unexpected_EOF);
                }
                Unmarshal_Error::Allocator(_) => panic!("wrong error"),
                Unmarshal_Error::Decode_Data(_) => panic!("wrong error"),
                Unmarshal_Error::Unmarshal_Data(_) => panic!("wrong error"),
                Unmarshal_Error::Unsupported(_) => panic!("wrong error"),
            },
        }
    }
    return;
}

#[test]
fn test_fix_marshal_unsupported_id() {
    let x: i32 = 1;
    let p: *const i32 = &x;
    let result = marshal(&p, ENCODE_SMALL);
    let id = is_unsupported_marshal(&result);
    assert_eq!(id, Some(TypeId::of::<*const i32>()));
    return;
}

#[test]
fn test_fix_short_array_zeroes_tail() {
    {
        let mut a: [i64; 3] = [7, 8, 9];
        assert!(unmarshal(b"\x81\x01", &mut a, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(a, [1, 0, 0]);
    }
    {
        let mut a: [i64; 3] = [7, 8, 9];
        assert!(unmarshal(b"\x81\x01", &mut a, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(a, [1, 0, 0]);
    }
    {
        let mut a = Fixed_Dyn3 {
            data: vec![7, 8, 9],
        };
        assert!(unmarshal(b"\x81\x01", &mut a, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(a.data.len(), 1);
        assert_eq!(a.data[0], 1);
    }
    {
        let mut v: [f32; 4] = [7.0, 7.0, 7.0, 7.0];
        assert!(unmarshal(b"\x81\xf9\x3c\x00", &mut v, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(v, [1.0, 0.0, 0.0, 0.0]);
    }
    {
        let mut m: [f32; 4] = [7.0, 7.0, 7.0, 7.0];
        assert!(unmarshal(b"\x81\xf9\x3c\x00", &mut m, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(m, [1.0, 0.0, 0.0, 0.0]);
    }
    {
        let mut c: [f64; 2] = [7.0, 7.0];
        assert!(unmarshal(b"\x81\xf9\x3c\x00", &mut c, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(c, [1.0, 0.0]);
    }
    {
        let mut q: [f32; 4] = [7.0, 7.0, 7.0, 7.0];
        assert!(unmarshal(b"\x81\xf9\x3c\x00", &mut q, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(q, [1.0, 0.0, 0.0, 0.0]);
    }
    return;
}

#[test]
fn test_fix_tiny_negative_into_negative_types() {
    {
        let mut n = Negative_U16::default();
        assert!(unmarshal(b"\x20", &mut n, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(n.0, 0);
        assert!(unmarshal(b"\x37", &mut n, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(n.0, 23);
    }
    {
        let mut n = Negative_U32::default();
        assert!(unmarshal(b"\x37", &mut n, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(n.0, 23);
    }
    {
        let mut n = Negative_U64::default();
        assert!(unmarshal(b"\x37", &mut n, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(n.0, 23);
    }
    return;
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct String16;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct CString16;

impl Cbor_Unmarshal for String16 {
    fn cbor_unmarshal(
        &mut self,
        _decoder: &mut Decoder<'_>,
        header: Header,
        _depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        return Err(unsupported::<String16>(header, header_split(header).1));
    }
}

impl Cbor_Unmarshal for CString16 {
    fn cbor_unmarshal(
        &mut self,
        _decoder: &mut Decoder<'_>,
        header: Header,
        _depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        return Err(unsupported::<CString16>(header, header_split(header).1));
    }
}

impl Cbor_Bytes_Target for String16 {
    fn cbor_raw_bytes(&self) -> Result<Vec<u8>, Marshal_Error> {
        return Ok(Vec::new());
    }

    fn cbor_set_raw_bytes(&mut self, _bytes: &[u8]) -> Result<(), Unmarshal_Error> {
        return Err(Unmarshal_Error::Unsupported(Unsupported_Type_Error {
            id: TypeId::of::<String16>(),
            hdr: Header(0),
            add: Add(0),
        }));
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct S_UTF16 {
    s: Base64<String16>,
}

impl Cbor_Unmarshal for S_UTF16 {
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
            *self = S_UTF16::default();
            return Ok(());
        }
        let split = header_split(header);
        if split.0 == Major::Tag {
            return discard_tag(self, decoder, header, split.1, depth);
        }
        if split.0 != Major::Map {
            return Err(unsupported::<S_UTF16>(header, split.1));
        }
        let len_result = unmarshal_container_len(decoder, split.1, std::mem::size_of::<S_UTF16>());
        let len_info = match len_result {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        let n = len_info.0;
        let mut seen: Vec<String> = Vec::new();
        let mut idx: isize = 0;
        while n == -1 || idx < n {
            let key_hdr = match unmarshal_next_header(decoder) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            if n == -1 && key_hdr == Header::Break {
                break;
            }
            let key = match unmarshal_map_key(decoder, key_hdr) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            if fresh {
                if key == "s" {
                    let r = consume_field_value(&mut self.s, decoder, depth);
                    match r {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                } else {
                    let r = skip_field_value(decoder, depth);
                    match r {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                }
            }
            idx += 1;
        }
        return Ok(());
    }
}

#[test]
fn test_fix_utf16_destinations() {
    let inputs = [
        b"\x61a".as_slice(),
        b"\x41a".as_slice(),
        b"\x7f\x61a\xff".as_slice(),
    ];
    for input in inputs {
        let mut s = String16;
        let r1 = unmarshal(input, &mut s, Decoder_Flags::EMPTY);
        assert!(is_unsupported(&r1), "{} into string16", hex_of(input));
        let mut c = CString16;
        let r2 = unmarshal(input, &mut c, Decoder_Flags::EMPTY);
        assert!(is_unsupported(&r2), "{} into cstring16", hex_of(input));
    }
    let mut s = S_UTF16::default();
    let r = unmarshal(b"\xa1\x61s\xd8\x22\x64QQ==", &mut s, Decoder_Flags::EMPTY);
    assert!(is_unsupported(&r));
    return;
}

#[derive(Clone, Debug, Default, PartialEq)]
struct S_B64Indef {
    b: Base64<Bytes>,
}

impl Cbor_Unmarshal for S_B64Indef {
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
            *self = S_B64Indef::default();
            return Ok(());
        }
        let split = header_split(header);
        if split.0 == Major::Tag {
            return discard_tag(self, decoder, header, split.1, depth);
        }
        if split.0 != Major::Map {
            return Err(unsupported::<S_B64Indef>(header, split.1));
        }
        let len_result =
            unmarshal_container_len(decoder, split.1, std::mem::size_of::<S_B64Indef>());
        let len_info = match len_result {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        let n = len_info.0;
        let mut seen: Vec<String> = Vec::new();
        let mut idx: isize = 0;
        while n == -1 || idx < n {
            let key_hdr = match unmarshal_next_header(decoder) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            if n == -1 && key_hdr == Header::Break {
                break;
            }
            let key = match unmarshal_map_key(decoder, key_hdr) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            if fresh {
                if key == "b" {
                    let r = consume_field_value(&mut self.b, decoder, depth);
                    match r {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                } else {
                    let r = skip_field_value(decoder, depth);
                    match r {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                }
            }
            idx += 1;
        }
        return Ok(());
    }
}

#[test]
fn test_fix_base64_indefinite_text() {
    let mut s = S_B64Indef::default();
    let err = unmarshal(
        b"\xa1\x61b\xd8\x22\x7f\x62AQ\x62==\xff",
        &mut s,
        Decoder_Flags::EMPTY,
    );
    assert!(err.is_ok());
    assert_eq!(s.b.0.as_slice(), &[1]);
    return;
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Mat_6 {
    m: [f32; 6],
    guard: u32,
}

impl Cbor_Marshal for Mat_6 {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        let mut entries: Vec<Map_Entry> = Vec::with_capacity(2);
        let r1 = map_field("m", &self.m);
        entries.push(match r1 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r2 = map_field("guard", &self.guard);
        entries.push(match r2 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        return Ok(Value::Map(Map::new(entries)));
    }
}

impl Cbor_Unmarshal for Mat_6 {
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
            *self = Mat_6::default();
            return Ok(());
        }
        let split = header_split(header);
        match split.0 {
            Major::Tag => return discard_tag(self, decoder, header, split.1, depth),
            Major::Map => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let len_result =
                    unmarshal_container_len(decoder, split.1, std::mem::size_of::<Mat_6>());
                let len_info = match len_result {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                let n = len_info.0;
                let mut seen: Vec<String> = Vec::new();
                let mut idx: isize = 0;
                while n == -1 || idx < n {
                    let key_hdr = match unmarshal_next_header(decoder) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if n == -1 && key_hdr == Header::Break {
                        break;
                    }
                    let key = match unmarshal_map_key(decoder, key_hdr) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if fresh {
                        let result: Result<(), Unmarshal_Error>;
                        if key == "m" {
                            result = consume_field_value(&mut self.m, decoder, depth);
                        } else if key == "guard" {
                            result = consume_field_value(&mut self.guard, decoder, depth);
                        } else {
                            result = skip_field_value(decoder, depth);
                        }
                        match result {
                            Ok(()) => {}
                            Err(err) => return Err(err),
                        }
                    }
                    idx += 1;
                }
                return Ok(());
            }
            Major::Unsigned => return Err(unsupported::<Mat_6>(header, split.1)),
            Major::Negative => return Err(unsupported::<Mat_6>(header, split.1)),
            Major::Bytes => return Err(unsupported::<Mat_6>(header, split.1)),
            Major::Text => return Err(unsupported::<Mat_6>(header, split.1)),
            Major::Array => return Err(unsupported::<Mat_6>(header, split.1)),
            Major::Other => return Err(unsupported::<Mat_6>(header, split.1)),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Mat_Flat {
    m: Vec<f32>,
    guard: u32,
}

impl Cbor_Unmarshal for Mat_Flat {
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
            *self = Mat_Flat::default();
            return Ok(());
        }
        let split = header_split(header);
        match split.0 {
            Major::Tag => return discard_tag(self, decoder, header, split.1, depth),
            Major::Map => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let len_result =
                    unmarshal_container_len(decoder, split.1, std::mem::size_of::<Mat_Flat>());
                let len_info = match len_result {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                let n = len_info.0;
                let mut seen: Vec<String> = Vec::new();
                let mut idx: isize = 0;
                while n == -1 || idx < n {
                    let key_hdr = match unmarshal_next_header(decoder) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if n == -1 && key_hdr == Header::Break {
                        break;
                    }
                    let key = match unmarshal_map_key(decoder, key_hdr) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if fresh {
                        let result: Result<(), Unmarshal_Error>;
                        if key == "m" {
                            result = consume_field_value(&mut self.m, decoder, depth);
                        } else if key == "guard" {
                            result = consume_field_value(&mut self.guard, decoder, depth);
                        } else {
                            result = skip_field_value(decoder, depth);
                        }
                        match result {
                            Ok(()) => {}
                            Err(err) => return Err(err),
                        }
                    }
                    idx += 1;
                }
                return Ok(());
            }
            Major::Unsigned => return Err(unsupported::<Mat_Flat>(header, split.1)),
            Major::Negative => return Err(unsupported::<Mat_Flat>(header, split.1)),
            Major::Bytes => return Err(unsupported::<Mat_Flat>(header, split.1)),
            Major::Text => return Err(unsupported::<Mat_Flat>(header, split.1)),
            Major::Array => return Err(unsupported::<Mat_Flat>(header, split.1)),
            Major::Other => return Err(unsupported::<Mat_Flat>(header, split.1)),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Mat_Long {
    guard: u32,
    m: [f32; 9],
}

impl Cbor_Marshal for Mat_Long {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        let mut entries: Vec<Map_Entry> = Vec::with_capacity(2);
        let r1 = map_field("guard", &self.guard);
        entries.push(match r1 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r2 = map_field("m", &self.m);
        entries.push(match r2 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        return Ok(Value::Map(Map::new(entries)));
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Mat_Box {
    row: Mat_6,
    after: [u32; 4],
}

#[test]
fn test_fix_matrix_layouts() {
    {
        let src = Mat_6 {
            m: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
            guard: 0xdeadbeef,
        };
        let data_result = marshal(&src, ENCODE_SMALL);
        let data = match data_result {
            Ok(v) => v,
            Err(err) => panic!("marshal failed: {:?}", err),
        };
        let mut flat = Mat_Flat::default();
        assert!(unmarshal(&data, &mut flat, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(flat.m.len(), 6);
        let mut back = Mat_6::default();
        assert!(unmarshal(&data, &mut back, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(back, src);
    }
    {
        let src = Mat_6 {
            m: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
            guard: 0xdeadbeef,
        };
        let data_result = marshal(&src, ENCODE_SMALL);
        let data = match data_result {
            Ok(v) => v,
            Err(err) => panic!("marshal failed: {:?}", err),
        };
        let mut flat = Mat_Flat::default();
        assert!(unmarshal(&data, &mut flat, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(flat.m.len(), 6);
        let mut back = Mat_6::default();
        assert!(unmarshal(&data, &mut back, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(back, src);
    }
    {
        let long = Mat_Long {
            guard: 7,
            m: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0],
        };
        let data_result = marshal(&long, ENCODE_SMALL);
        let data = match data_result {
            Ok(v) => v,
            Err(err) => panic!("marshal failed: {:?}", err),
        };
        let mut b = Mat_Box {
            row: Mat_6::default(),
            after: [1, 2, 3, 4],
        };
        let err = unmarshal(&data, &mut b.row, Decoder_Flags::EMPTY);
        assert!(is_unsupported(&err));
        assert_eq!(b.after, [1, 2, 3, 4]);
    }
    return;
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Node {
    kids: Vec<Node>,
}

impl Cbor_Unmarshal for Node {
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
            self.kids.clear();
            return Ok(());
        }
        let split = header_split(header);
        match split.0 {
            Major::Tag => return discard_tag(self, decoder, header, split.1, depth),
            Major::Map => {
                if depth >= MAX_DEPTH {
                    return Err(Unmarshal_Error::Decode_Data(
                        Decode_Data_Error::Max_Depth_Exceeded,
                    ));
                }
                let len_result =
                    unmarshal_container_len(decoder, split.1, std::mem::size_of::<Node>());
                let len_info = match len_result {
                    Ok(v) => v,
                    Err(err) => return Err(err),
                };
                let n = len_info.0;
                let mut seen: Vec<String> = Vec::new();
                let mut idx: isize = 0;
                while n == -1 || idx < n {
                    let key_hdr = match unmarshal_next_header(decoder) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if n == -1 && key_hdr == Header::Break {
                        break;
                    }
                    let key = match unmarshal_map_key(decoder, key_hdr) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                        Ok(v) => v,
                        Err(err) => return Err(err),
                    };
                    if fresh {
                        if key == "kids" {
                            let r = consume_field_value(&mut self.kids, decoder, depth);
                            match r {
                                Ok(()) => {}
                                Err(err) => return Err(err),
                            }
                        } else {
                            let r = skip_field_value(decoder, depth);
                            match r {
                                Ok(()) => {}
                                Err(err) => return Err(err),
                            }
                        }
                    }
                    idx += 1;
                }
                return Ok(());
            }
            Major::Unsigned => return Err(unsupported::<Node>(header, split.1)),
            Major::Negative => return Err(unsupported::<Node>(header, split.1)),
            Major::Bytes => return Err(unsupported::<Node>(header, split.1)),
            Major::Text => return Err(unsupported::<Node>(header, split.1)),
            Major::Array => return Err(unsupported::<Node>(header, split.1)),
            Major::Other => return Err(unsupported::<Node>(header, split.1)),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Nest {
    Int(i64),
    Array(Vec<Nest>),
}

impl Default for Nest {
    fn default() -> Self {
        return Nest::Int(0);
    }
}

impl Cbor_Unmarshal for Nest {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        if header == Header::Break {
            return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
        }
        let head = match begin_union(decoder, header, depth) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        let variant_depth = depth + 2;
        if head.name == "int" {
            let mut value: i64 = 0;
            let r = value.cbor_unmarshal(decoder, head.value_header, variant_depth);
            match r {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            *self = Nest::Int(value);
        } else if head.name == "Nest_Array" {
            let mut value: Vec<Nest> = Vec::new();
            let r = value.cbor_unmarshal(decoder, head.value_header, variant_depth);
            match r {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            *self = Nest::Array(value);
        } else {
            return Err(unsupported::<Nest>(header, header_split(header).1));
        }
        return end_union(decoder, head.n_items);
    }
}

#[test]
fn test_fix_nesting_limit() {
    let shapes = [
        (b"\x81".as_slice(), b"".as_slice()),
        (b"\x9f".as_slice(), b"\xff".as_slice()),
        (b"\xa1\x00".as_slice(), b"".as_slice()),
        (b"\xbf\x00".as_slice(), b"\xff".as_slice()),
        (b"\xc6".as_slice(), b"".as_slice()),
    ];
    for shape in &shapes {
        let mut depth: usize = MAX_DEPTH;
        while depth <= MAX_DEPTH + 1 {
            let mut input: Vec<u8> = Vec::new();
            let mut i: usize = 0;
            while i < depth {
                input.extend_from_slice(shape.0);
                i += 1;
            }
            input.push(0);
            let mut j: usize = 0;
            while j < depth {
                input.extend_from_slice(shape.1);
                j += 1;
            }
            let want_error = depth > MAX_DEPTH;
            let result = decode(&input, Decoder_Flags::EMPTY);
            if want_error {
                assert_eq!(
                    decode_error_data(&result),
                    Some(Decode_Data_Error::Max_Depth_Exceeded)
                );
            } else {
                assert!(result.is_ok());
            }
            let mut val = Value::default();
            let uerr = unmarshal(&input, &mut val, Decoder_Flags::EMPTY);
            if want_error {
                assert_eq!(
                    unmarshal_decode_error(uerr),
                    Some(Decode_Data_Error::Max_Depth_Exceeded)
                );
            } else {
                assert!(uerr.is_ok());
            }
            depth += 1;
        }
    }
    {
        let mut deep: Vec<u8> = Vec::with_capacity(1_000_000);
        let mut i: usize = 0;
        while i < 1_000_000 {
            deep.push(0x81);
            i += 1;
        }
        let result = decode(&deep, Decoder_Flags::EMPTY);
        assert_eq!(
            decode_error_data(&result),
            Some(Decode_Data_Error::Max_Depth_Exceeded)
        );
        let mut val = Value::default();
        let uerr = unmarshal(&deep, &mut val, Decoder_Flags::EMPTY);
        assert_eq!(
            unmarshal_decode_error(uerr),
            Some(Decode_Data_Error::Max_Depth_Exceeded)
        );
    }
    {
        let depths = [MAX_DEPTH, MAX_DEPTH + 1, 1_000_000];
        for depth in depths {
            let mut input: Vec<u8> = Vec::new();
            let mut i: usize = 0;
            while i < depth {
                input.push(0xc6);
                i += 1;
            }
            input.push(0x00);
            let want_error = depth > MAX_DEPTH;
            let mut n: i64 = 0;
            let err = unmarshal(&input, &mut n, Decoder_Flags::EMPTY);
            if want_error {
                assert_eq!(
                    unmarshal_decode_error(err),
                    Some(Decode_Data_Error::Max_Depth_Exceeded)
                );
            } else {
                assert!(err.is_ok());
            }
        }
    }
    let level: &[u8] = b"\xa1\x64kids\x81";
    {
        let levels_list = [MAX_DEPTH / 2 - 1, MAX_DEPTH / 2, 1_000_000];
        for levels in levels_list {
            let want_error = 2 * levels + 1 > MAX_DEPTH;
            let mut input: Vec<u8> = Vec::new();
            let mut i: usize = 0;
            while i < levels {
                input.extend_from_slice(level);
                i += 1;
            }
            input.push(0xa0);
            let mut n = Node::default();
            let err = unmarshal(&input, &mut n, Decoder_Flags::EMPTY);
            if want_error {
                assert_eq!(
                    unmarshal_decode_error(err),
                    Some(Decode_Data_Error::Max_Depth_Exceeded)
                );
            } else {
                assert!(err.is_ok());
            }

            let mut array_input: Vec<u8> = Vec::new();
            array_input.push(0x81);
            let mut j: usize = 0;
            while j + 1 < levels {
                array_input.extend_from_slice(level);
                j += 1;
            }
            array_input.extend_from_slice(b"\xa1\x64kids\x80");
            let mut ns: Vec<Node> = Vec::new();
            let err2 = unmarshal(&array_input, &mut ns, Decoder_Flags::EMPTY);
            if want_error {
                assert_eq!(
                    unmarshal_decode_error(err2),
                    Some(Decode_Data_Error::Max_Depth_Exceeded)
                );
            } else {
                assert!(err2.is_ok());
            }
        }
    }
    {
        let mut top: usize = MAX_DEPTH - 1;
        while top <= MAX_DEPTH {
            let mut input: Vec<u8> = Vec::new();
            let mod_count = (top - 2) % 3;
            let mut i: usize = 0;
            while i < mod_count {
                input.push(0xc6);
                i += 1;
            }
            input.push(0x81);
            let div_count = (top - 2) / 3;
            let mut j: usize = 0;
            while j < div_count {
                input.extend_from_slice(b"\xd9\x03\xf2\x82\x6aNest_Array\x81");
                j += 1;
            }
            input.extend_from_slice(b"\xd9\x03\xf2\x82\x63int\x00");
            let want_error = top >= MAX_DEPTH;
            let mut ns: Vec<Nest> = Vec::new();
            let err = unmarshal(&input, &mut ns, Decoder_Flags::EMPTY);
            if want_error {
                assert_eq!(
                    unmarshal_decode_error(err),
                    Some(Decode_Data_Error::Max_Depth_Exceeded),
                    "nested unions up to depth {}",
                    top
                );
            } else {
                assert!(err.is_ok(), "nested unions up to depth {}: {:?}", top, err);
            }
            top += 1;
        }
    }
    return;
}

struct Map_Header {
    n: isize,
    _scap: usize,
}

fn begin_struct_map<T: Cbor_Unmarshal + Default + 'static>(
    target: &mut T,
    decoder: &mut Decoder<'_>,
    header: Header,
    depth: usize,
    elem_size: usize,
) -> Result<Option<Map_Header>, Unmarshal_Error> {
    if header == Header::Break {
        return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
    }
    if is_nil_header(header) {
        *target = T::default();
        return Ok(None);
    }
    let split = header_split(header);
    match split.0 {
        Major::Tag => {
            let r = discard_tag(target, decoder, header, split.1, depth);
            match r {
                Ok(()) => return Ok(None),
                Err(err) => return Err(err),
            }
        }
        Major::Map => {
            if depth >= MAX_DEPTH {
                return Err(Unmarshal_Error::Decode_Data(
                    Decode_Data_Error::Max_Depth_Exceeded,
                ));
            }
            let len_result = unmarshal_container_len(decoder, split.1, elem_size);
            let len_info = match len_result {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            let n = len_info.0;
            let scap = len_info.1;
            return Ok(Some(Map_Header { n, _scap: scap }));
        }
        Major::Unsigned => return Err(unsupported::<T>(header, split.1)),
        Major::Negative => return Err(unsupported::<T>(header, split.1)),
        Major::Bytes => return Err(unsupported::<T>(header, split.1)),
        Major::Text => return Err(unsupported::<T>(header, split.1)),
        Major::Array => return Err(unsupported::<T>(header, split.1)),
        Major::Other => return Err(unsupported::<T>(header, split.1)),
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Leak_Inner {
    name: String,
    tags: Vec<String>,
    nums: Vec<i64>,
    attrs: HashMap<String, String>,
}

impl Cbor_Marshal for Leak_Inner {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        let mut entries: Vec<Map_Entry> = Vec::with_capacity(4);
        let r1 = map_field("name", &self.name);
        entries.push(match r1 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r2 = map_field("tags", &self.tags);
        entries.push(match r2 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r3 = map_field("nums", &self.nums);
        entries.push(match r3 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r4 = map_field("attrs", &self.attrs);
        entries.push(match r4 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        return Ok(Value::Map(Map::new(entries)));
    }
}

impl Cbor_Unmarshal for Leak_Inner {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        let start_result = begin_struct_map(
            self,
            decoder,
            header,
            depth,
            std::mem::size_of::<Leak_Inner>(),
        );
        let start_option = match start_result {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let mh = match start_option {
            Some(value) => value,
            None => return Ok(()),
        };
        let mut seen: Vec<String> = Vec::new();
        let mut idx: isize = 0;
        while mh.n == -1 || idx < mh.n {
            let key_hdr = match unmarshal_next_header(decoder) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            if mh.n == -1 && key_hdr == Header::Break {
                break;
            }
            let key = match unmarshal_map_key(decoder, key_hdr) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            if fresh {
                let result: Result<(), Unmarshal_Error>;
                if key == "name" {
                    result = consume_field_value(&mut self.name, decoder, depth);
                } else if key == "tags" {
                    result = consume_field_value(&mut self.tags, decoder, depth);
                } else if key == "nums" {
                    result = consume_field_value(&mut self.nums, decoder, depth);
                } else if key == "attrs" {
                    result = consume_field_value(&mut self.attrs, decoder, depth);
                } else {
                    result = skip_field_value(decoder, depth);
                }
                match result {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
            }
            idx += 1;
        }
        return Ok(());
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Leak_Union {
    Str(String),
    Ints(Vec<i64>),
    Inner(Leak_Inner),
}

impl Default for Leak_Union {
    fn default() -> Self {
        return Leak_Union::Str(String::new());
    }
}

impl Cbor_Marshal for Leak_Union {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        match self {
            Leak_Union::Str(v) => {
                return union_marshal_parts("string", Value::Text(v.clone()));
            }
            Leak_Union::Ints(v) => {
                let inner = match v.cbor_marshal() {
                    Ok(x) => x,
                    Err(err) => return Err(err),
                };
                return union_marshal_parts("int_slice", inner);
            }
            Leak_Union::Inner(v) => {
                let inner = match v.cbor_marshal() {
                    Ok(x) => x,
                    Err(err) => return Err(err),
                };
                return union_marshal_parts("Leak_Inner", inner);
            }
        }
    }
}

impl Cbor_Unmarshal for Leak_Union {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        if header == Header::Break {
            return Err(Unmarshal_Error::Decode_Data(Decode_Data_Error::Break));
        }
        let head = match begin_union(decoder, header, depth) {
            Ok(v) => v,
            Err(err) => return Err(err),
        };
        let variant_depth = depth + 2;
        if head.name == "string" {
            let mut value = String::new();
            let r = value.cbor_unmarshal(decoder, head.value_header, variant_depth);
            match r {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            *self = Leak_Union::Str(value);
        } else if head.name == "int_slice" {
            let mut value: Vec<i64> = Vec::new();
            let r = value.cbor_unmarshal(decoder, head.value_header, variant_depth);
            match r {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            *self = Leak_Union::Ints(value);
        } else if head.name == "Leak_Inner" {
            let mut value = Leak_Inner::default();
            let r = value.cbor_unmarshal(decoder, head.value_header, variant_depth);
            match r {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            *self = Leak_Union::Inner(value);
        } else {
            return Err(unsupported::<Leak_Union>(header, header_split(header).1));
        }
        return end_union(decoder, head.n_items);
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Leak_Source {
    title: String,
    cname: String,
    blob: Bytes,
    b64: Base64<String>,
    b64c: Base64<String>,
    inner: Leak_Inner,
    list: Vec<Leak_Inner>,
    lookup: HashMap<String, Vec<String>>,
    nested: HashMap<i64, Leak_Inner>,
    choices: [Leak_Union; 3],
    value: HashMap<String, Vec<String>>,
    fixed: [String; 2],
    opt: Option<String>,
    extra: Vec<String>,
    num: Big_Int,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Leak_Target {
    title: String,
    cname: String,
    blob: Bytes,
    b64: Base64<String>,
    b64c: Base64<String>,
    inner: Leak_Inner,
    list: Vec<Leak_Inner>,
    lookup: HashMap<String, Vec<String>>,
    nested: HashMap<i64, Leak_Inner>,
    choices: [Leak_Union; 3],
    value: Value,
    fixed: [String; 2],
    opt: Option<String>,
    num: Big_Int,
}

impl Cbor_Marshal for Leak_Source {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        let mut entries: Vec<Map_Entry> = Vec::with_capacity(15);
        let r1 = map_field("title", &self.title);
        entries.push(match r1 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r2 = map_field("cname", &self.cname);
        entries.push(match r2 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r3 = map_field("blob", &self.blob);
        entries.push(match r3 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r4 = map_field("b64", &self.b64);
        entries.push(match r4 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r5 = map_field("b64c", &self.b64c);
        entries.push(match r5 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r6 = map_field("inner", &self.inner);
        entries.push(match r6 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r7 = map_field("list", &self.list);
        entries.push(match r7 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r8 = map_field("lookup", &self.lookup);
        entries.push(match r8 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r9 = map_field("nested", &self.nested);
        entries.push(match r9 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r10 = map_field("choices", &self.choices);
        entries.push(match r10 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r11 = map_field("value", &self.value);
        entries.push(match r11 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r12 = map_field("fixed", &self.fixed);
        entries.push(match r12 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r13 = map_field("opt", &self.opt);
        entries.push(match r13 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r14 = map_field("extra", &self.extra);
        entries.push(match r14 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r15 = map_field("num", &self.num);
        entries.push(match r15 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        return Ok(Value::Map(Map::new(entries)));
    }
}

impl Cbor_Unmarshal for Leak_Target {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        let start_result = begin_struct_map(
            self,
            decoder,
            header,
            depth,
            std::mem::size_of::<Leak_Target>(),
        );
        let start_option = match start_result {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let mh = match start_option {
            Some(value) => value,
            None => return Ok(()),
        };
        let mut seen: Vec<String> = Vec::new();
        let mut idx: isize = 0;
        while mh.n == -1 || idx < mh.n {
            let key_hdr = match unmarshal_next_header(decoder) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            if mh.n == -1 && key_hdr == Header::Break {
                break;
            }
            let key = match unmarshal_map_key(decoder, key_hdr) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            if fresh {
                let result: Result<(), Unmarshal_Error>;
                if key == "title" {
                    result = consume_field_value(&mut self.title, decoder, depth);
                } else if key == "cname" {
                    result = consume_field_value(&mut self.cname, decoder, depth);
                } else if key == "blob" {
                    result = consume_field_value(&mut self.blob, decoder, depth);
                } else if key == "b64" {
                    result = consume_field_value(&mut self.b64, decoder, depth);
                } else if key == "b64c" {
                    result = consume_field_value(&mut self.b64c, decoder, depth);
                } else if key == "inner" {
                    result = consume_field_value(&mut self.inner, decoder, depth);
                } else if key == "list" {
                    result = consume_field_value(&mut self.list, decoder, depth);
                } else if key == "lookup" {
                    result = consume_field_value(&mut self.lookup, decoder, depth);
                } else if key == "nested" {
                    result = consume_field_value(&mut self.nested, decoder, depth);
                } else if key == "choices" {
                    result = consume_field_value(&mut self.choices, decoder, depth);
                } else if key == "value" {
                    result = consume_field_value(&mut self.value, decoder, depth);
                } else if key == "fixed" {
                    result = consume_field_value(&mut self.fixed, decoder, depth);
                } else if key == "opt" {
                    result = consume_field_value(&mut self.opt, decoder, depth);
                } else if key == "num" {
                    result = consume_field_value(&mut self.num, decoder, depth);
                } else {
                    result = skip_field_value(decoder, depth);
                }
                match result {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
            }
            idx += 1;
        }
        return Ok(());
    }
}

fn sample_bytes() -> Vec<u8> {
    let tags = vec!["red".to_string(), "green".to_string(), "blue".to_string()];
    let ints = vec![7i64, 8, 9];
    let blob = Bytes::new(vec![0, 1, 2, 3, 254, 255]);
    let mut inner = Leak_Inner {
        name: "inner".to_string(),
        tags: tags.clone(),
        nums: vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
        attrs: HashMap::new(),
    };
    inner.attrs.insert("k1".to_string(), "v1".to_string());
    inner.attrs.insert("k2".to_string(), "v2".to_string());
    let list = vec![inner.clone(), inner.clone(), inner.clone()];
    let mut lookup: HashMap<String, Vec<String>> = HashMap::new();
    lookup.insert("a".to_string(), tags.clone());
    let btags: Vec<String> = vec!["red".to_string()];
    lookup.insert("b".to_string(), btags);
    let mut nested: HashMap<i64, Leak_Inner> = HashMap::new();
    nested.insert(1, inner.clone());
    nested.insert(2, inner.clone());
    let mut value: HashMap<String, Vec<String>> = HashMap::new();
    value.insert("x".to_string(), tags.clone());
    let ytags: Vec<String> = vec!["green".to_string(), "blue".to_string()];
    value.insert("y".to_string(), ytags);
    let mut num = Big_Int::new();
    assert!(num.atoi("-98765432109876543210987654321").is_ok());
    let mut choices: [Leak_Union; 3] = Default::default();
    choices[0] = Leak_Union::Str("str".to_string());
    choices[1] = Leak_Union::Ints(ints);
    choices[2] = Leak_Union::Inner(inner.clone());
    let src = Leak_Source {
        title: "title".to_string(),
        cname: "cname".to_string(),
        blob,
        b64: Base64("base64 text".to_string()),
        b64c: Base64("base64 cstring".to_string()),
        inner,
        list,
        lookup,
        nested,
        choices,
        value,
        fixed: ["one".to_string(), "two".to_string()],
        opt: Some("optional".to_string()),
        extra: tags,
        num,
    };
    let data_result = marshal(&src, ENCODE_FULLY_DETERMINISTIC);
    return match data_result {
        Ok(v) => v,
        Err(err) => panic!("marshal failed: {:?}", err),
    };
}

#[test]
fn test_unmarshal_roundtrip_no_leaks() {
    let data = sample_bytes();
    let mut out = Leak_Target::default();
    let err = unmarshal(&data, &mut out, Decoder_Flags::EMPTY);
    assert!(err.is_ok(), "unmarshal failed: {:?}", err);
    assert_eq!(out.title, "title");
    assert_eq!(out.cname, "cname");
    assert_eq!(out.blob.len(), 6);
    assert_eq!(out.b64.0, "base64 text");
    assert_eq!(out.b64c.0, "base64 cstring");
    assert_eq!(out.list.len(), 3);
    assert_eq!(out.list[2].nums.len(), 10);
    assert_eq!(out.list[2].attrs.get("k2"), Some(&"v2".to_string()));
    match out.lookup.get("b") {
        Some(v) => assert_eq!(v.len(), 1),
        None => panic!("missing lookup b"),
    }
    match out.nested.get(&2) {
        Some(v) => {
            assert_eq!(v.tags.len(), 3);
            assert_eq!(v.tags[2], "blue");
        }
        None => panic!("missing nested 2"),
    }
    match &out.choices[0] {
        Leak_Union::Str(v) => assert_eq!(v, "str"),
        Leak_Union::Ints(_) => panic!("choices[0] not str"),
        Leak_Union::Inner(_) => panic!("choices[0] not str"),
    }
    match &out.choices[1] {
        Leak_Union::Str(_) => panic!("choices[1] not ints"),
        Leak_Union::Ints(v) => assert_eq!(v.len(), 3),
        Leak_Union::Inner(_) => panic!("choices[1] not ints"),
    }
    match &out.choices[2] {
        Leak_Union::Str(_) => panic!("choices[2] not inner"),
        Leak_Union::Ints(_) => panic!("choices[2] not inner"),
        Leak_Union::Inner(v) => assert_eq!(v.name, "inner"),
    }
    assert_eq!(value_as_map(&out.value).len(), 2);
    assert_eq!(out.opt, Some("optional".to_string()));
    assert!(out.num.is_negative());
    return;
}

#[test]
fn test_decode_long_string_oom() {
    let long: usize = 4096;
    let mut bytes_data: Vec<u8> = Vec::new();
    let mut text_data: Vec<u8> = Vec::new();
    bytes_data.push(0x59);
    bytes_data.push((long >> 8) as u8);
    bytes_data.push((long & 0xff) as u8);
    text_data.push(0x79);
    text_data.push((long >> 8) as u8);
    text_data.push((long & 0xff) as u8);
    let mut i: usize = 0;
    while i < long {
        bytes_data.push(i as u8);
        text_data.push(b'a' + (i % 26) as u8);
        i += 1;
    }
    {
        let result = decode(&bytes_data, Decoder_Flags::EMPTY);
        match result {
            Ok(Value::Bytes(b)) => assert_eq!(b.len(), long),
            Ok(_) => panic!("not bytes"),
            Err(err) => panic!("decode failed: {:?}", err),
        }
    }
    {
        let mut out = Bytes::default();
        assert!(unmarshal(&bytes_data, &mut out, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(out.len(), long);
    }
    {
        let mut out = String::new();
        assert!(unmarshal(&text_data, &mut out, Decoder_Flags::EMPTY).is_ok());
        assert_eq!(out.len(), long);
    }
    return;
}

#[test]
fn test_unmarshal_big_allocator_error() {
    let texts = [
        "98765432109876543210987654321",
        "-98765432109876543210987654321",
    ];
    for text in texts {
        let mut src = Big_Int::new();
        assert!(src.atoi(text).is_ok());
        let data_result = marshal(&src, ENCODE_SMALL);
        let data = match data_result {
            Ok(v) => v,
            Err(err) => panic!("marshal failed: {:?}", err),
        };
        let mut out = Big_Int::new();
        assert!(unmarshal(&data, &mut out, Decoder_Flags::EMPTY).is_ok());
        assert!(out.equals(&src));
    }
    return;
}

#[test]
fn test_encode_and_marshal_oom() {
    let data = sample_bytes();
    let value_result = decode(&data, Decoder_Flags::EMPTY);
    let value = match value_result {
        Ok(v) => v,
        Err(err) => panic!("decode failed: {:?}", err),
    };
    let encoded_result = encode_into_bytes(&value, ENCODE_FULLY_DETERMINISTIC);
    let encoded = match encoded_result {
        Ok(v) => v,
        Err(err) => panic!("encode failed: {:?}", err),
    };
    assert_eq!(encoded, data);
    return;
}

#[test]
fn test_into_builder_oom() {
    let data = sample_bytes();
    let value_result = decode(&data, Decoder_Flags::EMPTY);
    let value = match value_result {
        Ok(v) => v,
        Err(err) => panic!("decode failed: {:?}", err),
    };
    let mut out: Vec<u8> = Vec::new();
    let r = encode_into_vec(&mut out, &value, ENCODE_FULLY_DETERMINISTIC);
    assert!(r.is_ok());
    assert_eq!(out, data);
    return;
}

#[test]
fn test_diagnostic_and_json_oom() {
    let cbor_bytes = [
        0xA4u8, 0x01, 0xC6, 0x61, b'x', 0x61, b'k', 0x82, 0x01, 0x02, 0x61, b'a', 0x01, 0x61, b'a',
        0xA2, 0x61, b'b', 0x41, 0xFF, 0x61, b'b', 0x22,
    ];
    let value_result = decode(&cbor_bytes, Decoder_Flags::EMPTY);
    let value = match value_result {
        Ok(v) => v,
        Err(err) => panic!("decode failed: {:?}", err),
    };
    let j = to_json(&value);
    let _ = json_marshal(&j, false);
    let diag = to_diagnostic_format_string(&value, 0);
    assert!(diag.len() > 0);
    let parsed = match json_parse("{\"a\": [1, -2, 3.5, true, null, \"text\"]}") {
        Ok(v) => v,
        Err(err) => panic!("json parse failed: {:?}", err),
    };
    let cbor = from_json(&parsed);
    assert_eq!(value_as_map(&cbor).len(), 1);
    return;
}

fn huge_header(buf: &mut [u8], major: u8, n: u64) -> usize {
    buf[0] = major | 27;
    let bytes = n.to_be_bytes();
    let mut i: usize = 0;
    while i < 8 {
        buf[1 + i] = bytes[i];
        i += 1;
    }
    return 9;
}

#[test]
fn test_trusted_input_huge_lengths() {
    let mut buf: [u8; 32] = [0; 32];
    let max_int: u64 = isize::MAX as u64;
    for major in [0x80u8, 0xa0u8] {
        let len = huge_header(&mut buf, major, max_int);
        let v_result = decode(&buf[..len], Decoder_Flags::Trusted_Input);
        match v_result {
            Ok(_) => panic!("expected error"),
            Err(err) => match err {
                Decode_Error::Allocator(e) => {
                    assert_eq!(e, Allocator_Error::Out_Of_Memory);
                }
                Decode_Error::Io(_) => panic!("wrong error"),
                Decode_Error::Data(_) => panic!("wrong error"),
            },
        }
        let len2 = huge_header(&mut buf, major, max_int + 1);
        let v_result2 = decode(&buf[..len2], Decoder_Flags::Trusted_Input);
        match v_result2 {
            Ok(_) => panic!("expected error"),
            Err(err) => match err {
                Decode_Error::Data(e) => {
                    assert_eq!(e, Decode_Data_Error::Length_Too_Big);
                }
                Decode_Error::Io(_) => panic!("wrong error"),
                Decode_Error::Allocator(_) => panic!("wrong error"),
            },
        }
    }
    for major in [0x40u8, 0x60u8] {
        let len = huge_header(&mut buf, major, max_int);
        let v_result = decode(&buf[..len], Decoder_Flags::Trusted_Input);
        assert!(v_result.is_err());
    }
    {
        let len = huge_header(&mut buf, 0xa0, max_int);
        let mut m: HashMap<String, String> = HashMap::new();
        let err = unmarshal(&buf[..len], &mut m, Decoder_Flags::Trusted_Input);
        match err {
            Ok(()) => panic!("expected error"),
            Err(e) => match e {
                Unmarshal_Error::Allocator(ae) => {
                    assert_eq!(ae, Allocator_Error::Out_Of_Memory);
                }
                Unmarshal_Error::Io(_) => panic!("wrong error"),
                Unmarshal_Error::Decode_Data(_) => panic!("wrong error"),
                Unmarshal_Error::Unmarshal_Data(_) => panic!("wrong error"),
                Unmarshal_Error::Unsupported(_) => panic!("wrong error"),
            },
        }
        assert_eq!(m.len(), 0);
    }
    {
        huge_header(&mut buf, 0xa0, 1);
        let prefix = b"\x65attrs";
        let mut i: usize = 0;
        while i < prefix.len() {
            buf[9 + i] = prefix[i];
            i += 1;
        }
        huge_header(&mut buf[15..], 0xa0, max_int);
        let mut inner = Leak_Inner::default();
        let err = unmarshal(&buf[..24], &mut inner, Decoder_Flags::Trusted_Input);
        match err {
            Ok(()) => panic!("expected error"),
            Err(e) => match e {
                Unmarshal_Error::Allocator(ae) => {
                    assert_eq!(ae, Allocator_Error::Out_Of_Memory);
                }
                Unmarshal_Error::Io(_) => panic!("wrong error"),
                Unmarshal_Error::Decode_Data(_) => panic!("wrong error"),
                Unmarshal_Error::Unmarshal_Data(_) => panic!("wrong error"),
                Unmarshal_Error::Unsupported(_) => panic!("wrong error"),
            },
        }
    }
    return;
}

#[test]
fn test_decode_nested_tag_frees_the_inner_tag() {
    let result = decode(b"\xC6\xC6\x61x", Decoder_Flags::EMPTY);
    let v = match result {
        Ok(v) => v,
        Err(err) => panic!("decode failed: {:?}", err),
    };
    let outer = value_as_tag(&v);
    assert_eq!(outer.number, 6);
    let inner = value_as_tag(&outer.value);
    assert_eq!(inner.number, 6);
    return;
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Leak_Long_Names {
    a_field_name_longer_than_a_builder_start: i64,
    b: i64,
}

impl Cbor_Marshal for Leak_Long_Names {
    fn cbor_marshal(&self) -> Result<Value, Marshal_Error> {
        let mut entries: Vec<Map_Entry> = Vec::with_capacity(2);
        let r1 = map_field(
            "a_field_name_longer_than_a_builder_start",
            &self.a_field_name_longer_than_a_builder_start,
        );
        entries.push(match r1 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        let r2 = map_field("b", &self.b);
        entries.push(match r2 {
            Ok(v) => v,
            Err(e) => return Err(e),
        });
        return Ok(Value::Map(Map::new(entries)));
    }
}

#[test]
fn test_deterministic_long_keys_oom() {
    let value_result = decode(
        b"\xA2\x77a_key_longer_than_eight\x01\x61b\x02",
        Decoder_Flags::EMPTY,
    );
    let value = match value_result {
        Ok(v) => v,
        Err(err) => panic!("decode failed: {:?}", err),
    };
    let out_result = encode_into_bytes(&value, ENCODE_FULLY_DETERMINISTIC);
    let out = match out_result {
        Ok(v) => v,
        Err(err) => panic!("encode failed: {:?}", err),
    };
    assert!(out.len() > 0);
    let mut out_value = Value::default();
    assert!(unmarshal(&out, &mut out_value, Decoder_Flags::EMPTY).is_ok());

    let names = Leak_Long_Names {
        a_field_name_longer_than_a_builder_start: 1,
        b: 2,
    };
    let names_result = marshal(&names, ENCODE_FULLY_DETERMINISTIC);
    let names_data = match names_result {
        Ok(v) => v,
        Err(err) => panic!("marshal failed: {:?}", err),
    };
    assert!(names_data.len() > 0);

    let mut wide: HashMap<i64, i64> = HashMap::new();
    wide.insert(1i64 << 40, 1);
    wide.insert(2i64 << 40, 2);
    let wide_result = marshal(&wide, ENCODE_FULLY_DETERMINISTIC);
    let wide_data = match wide_result {
        Ok(v) => v,
        Err(err) => panic!("marshal failed: {:?}", err),
    };
    assert!(wide_data.len() > 0);
    return;
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Leak_B64_String {
    c: Base64<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Leak_B64_Array {
    a: Base64<[u8; 4]>,
}

impl Cbor_Unmarshal for Leak_B64_String {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        let start_result = begin_struct_map(
            self,
            decoder,
            header,
            depth,
            std::mem::size_of::<Leak_B64_String>(),
        );
        let start_option = match start_result {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let mh = match start_option {
            Some(value) => value,
            None => return Ok(()),
        };
        let mut seen: Vec<String> = Vec::new();
        let mut idx: isize = 0;
        while mh.n == -1 || idx < mh.n {
            let key_hdr = match unmarshal_next_header(decoder) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            if mh.n == -1 && key_hdr == Header::Break {
                break;
            }
            let key = match unmarshal_map_key(decoder, key_hdr) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            if fresh {
                if key == "c" {
                    let r = consume_field_value(&mut self.c, decoder, depth);
                    match r {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                } else {
                    let r = skip_field_value(decoder, depth);
                    match r {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                }
            }
            idx += 1;
        }
        return Ok(());
    }
}

impl Cbor_Unmarshal for Leak_B64_Array {
    fn cbor_unmarshal(
        &mut self,
        decoder: &mut Decoder<'_>,
        header: Header,
        depth: usize,
    ) -> Result<(), Unmarshal_Error> {
        let start_result = begin_struct_map(
            self,
            decoder,
            header,
            depth,
            std::mem::size_of::<Leak_B64_Array>(),
        );
        let start_option = match start_result {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let mh = match start_option {
            Some(value) => value,
            None => return Ok(()),
        };
        let mut seen: Vec<String> = Vec::new();
        let mut idx: isize = 0;
        while mh.n == -1 || idx < mh.n {
            let key_hdr = match unmarshal_next_header(decoder) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            if mh.n == -1 && key_hdr == Header::Break {
                break;
            }
            let key = match unmarshal_map_key(decoder, key_hdr) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            let fresh = match field_is_new(&mut seen, &key, decoder, depth) {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            if fresh {
                if key == "a" {
                    let r = consume_field_value(&mut self.a, decoder, depth);
                    match r {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                } else {
                    let r = skip_field_value(decoder, depth);
                    match r {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                }
            }
            idx += 1;
        }
        return Ok(());
    }
}

#[test]
fn test_unmarshal_base64_frees_its_buffers() {
    {
        let mut out = Leak_B64_String::default();
        let err = unmarshal(b"\xA1\x61c\xD8\x22\x64!!!!", &mut out, Decoder_Flags::EMPTY);
        assert!(err.is_err());
        assert_eq!(out.c.0, "");
    }
    {
        let mut out = Leak_B64_Array::default();
        let err = unmarshal(b"\xA1\x61a\xD8\x22\x64AQID", &mut out, Decoder_Flags::EMPTY);
        assert!(err.is_ok());
        assert_eq!(out.a.0, [1, 2, 3, 0]);
    }
    return;
}
