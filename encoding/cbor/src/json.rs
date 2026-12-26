//! Inlined concrete JSON value, parser and compact printer.
//! This crate has no dependency on another workspace crate, so the small JSON surface needed by `from_json`/`to_json` and the tests is implemented here.

use crate::base64::{base64_encode, base64url_encode_no_pad, hex_encode_upper};
use crate::diagnostic::write_quoted_json_string;
use crate::float16::f32_to_f64_exact;
use crate::tags::{TAG_NEGATIVE_BIG_NR, TAG_UNSIGNED_BIG_NR};
use crate::value::{
    negative_u16_to_int, negative_u32_to_int, negative_u64_to_int, negative_u8_to_int, Map,
    Map_Entry, Negative_U64, Nil, Value,
};

/// A JSON value.
#[derive(Clone, Debug, PartialEq)]
pub enum Json_Value {
    /// JSON null.
    Null,
    /// JSON boolean.
    Boolean(bool),
    /// JSON integer.
    Integer(i128),
    /// JSON floating-point number.
    Float(f64),
    /// JSON string.
    String(String),
    /// JSON array.
    Array(Vec<Json_Value>),
    /// JSON object.
    Object(Json_Object),
}

/// One key/value pair of a [`Json_Object`].
#[derive(Clone, Debug, PartialEq)]
pub struct Json_Key_Value {
    /// Entry key.
    pub key: String,
    /// Entry value.
    pub value: Json_Value,
}

/// A JSON object, preserving insertion order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Json_Object {
    /// Object entries in insertion order.
    pub entries: Vec<Json_Key_Value>,
}

impl Json_Object {
    /// Creates an empty object.
    pub fn new() -> Self {
        return Json_Object {
            entries: Vec::new(),
        };
    }

    /// Returns the number of entries.
    pub fn len(&self) -> usize {
        return self.entries.len();
    }

    /// Returns true when the object has no entries.
    pub fn is_empty(&self) -> bool {
        return self.entries.len() == 0;
    }

    /// Looks up a key's value.
    pub fn get(&self, key: &str) -> Option<&Json_Value> {
        let mut i: usize = 0;
        while i < self.entries.len() {
            if self.entries[i].key == key {
                return Some(&self.entries[i].value);
            }
            i += 1;
        }
        return None;
    }

    /// Inserts or replaces a key/value pair.
    pub fn insert(&mut self, key: String, value: Json_Value) {
        let mut i: usize = 0;
        while i < self.entries.len() {
            if self.entries[i].key == key {
                self.entries[i].value = value;
                return;
            }
            i += 1;
        }
        self.entries.push(Json_Key_Value { key, value });
        return;
    }
}

/// Error from JSON parsing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Json_Error {
    /// The input is not valid JSON.
    Invalid,
}

struct Json_Parser<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Json_Parser<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.data.len() {
            let b = self.data[self.pos];
            if b == b' ' || b == b'\t' || b == b'\n' || b == b'\r' {
                self.pos += 1;
                continue;
            }
            break;
        }
        return;
    }

    fn parse_string(&mut self) -> Result<String, Json_Error> {
        if self.pos >= self.data.len() || self.data[self.pos] != b'"' {
            return Err(Json_Error::Invalid);
        }
        self.pos += 1;
        let mut out: Vec<u8> = Vec::new();
        while self.pos < self.data.len() {
            let b = self.data[self.pos];
            self.pos += 1;
            if b == b'"' {
                let text = match String::from_utf8(out) {
                    Ok(v) => v,
                    Err(_) => return Err(Json_Error::Invalid),
                };
                return Ok(text);
            }
            if b == b'\\' {
                if self.pos >= self.data.len() {
                    return Err(Json_Error::Invalid);
                }
                let esc = self.data[self.pos];
                self.pos += 1;
                match esc {
                    b'"' => out.push(b'"'),
                    b'\\' => out.push(b'\\'),
                    b'/' => out.push(b'/'),
                    b'b' => out.push(8),
                    b'f' => out.push(12),
                    b'n' => out.push(b'\n'),
                    b'r' => out.push(b'\r'),
                    b't' => out.push(b'\t'),
                    b'u' => {
                        if self.pos + 4 > self.data.len() {
                            return Err(Json_Error::Invalid);
                        }
                        let mut code: u32 = 0;
                        let mut k: usize = 0;
                        while k < 4 {
                            let c = self.data[self.pos + k];
                            let digit: u32;
                            if c >= b'0' && c <= b'9' {
                                digit = (c - b'0') as u32;
                            } else if c >= b'a' && c <= b'f' {
                                digit = (c - b'a' + 10) as u32;
                            } else if c >= b'A' && c <= b'F' {
                                digit = (c - b'A' + 10) as u32;
                            } else {
                                return Err(Json_Error::Invalid);
                            }
                            code = (code << 4) | digit;
                            k += 1;
                        }
                        self.pos += 4;
                        let ch = match char::from_u32(code) {
                            Some(v) => v,
                            None => return Err(Json_Error::Invalid),
                        };
                        let mut buf: [u8; 4] = [0; 4];
                        let encoded = ch.encode_utf8(&mut buf);
                        out.extend_from_slice(encoded.as_bytes());
                    }
                    _ => return Err(Json_Error::Invalid),
                }
                continue;
            }
            out.push(b);
        }
        return Err(Json_Error::Invalid);
    }

    fn parse_value(&mut self) -> Result<Json_Value, Json_Error> {
        self.skip_ws();
        if self.pos >= self.data.len() {
            return Err(Json_Error::Invalid);
        }
        let b = self.data[self.pos];
        if b == b'{' {
            return self.parse_object();
        }
        if b == b'[' {
            return self.parse_array();
        }
        if b == b'"' {
            let s = match self.parse_string() {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            return Ok(Json_Value::String(s));
        }
        if b == b't' {
            if self.pos + 4 <= self.data.len() && &self.data[self.pos..self.pos + 4] == b"true" {
                self.pos += 4;
                return Ok(Json_Value::Boolean(true));
            }
            return Err(Json_Error::Invalid);
        }
        if b == b'f' {
            if self.pos + 5 <= self.data.len() && &self.data[self.pos..self.pos + 5] == b"false" {
                self.pos += 5;
                return Ok(Json_Value::Boolean(false));
            }
            return Err(Json_Error::Invalid);
        }
        if b == b'n' {
            if self.pos + 4 <= self.data.len() && &self.data[self.pos..self.pos + 4] == b"null" {
                self.pos += 4;
                return Ok(Json_Value::Null);
            }
            return Err(Json_Error::Invalid);
        }
        return self.parse_number();
    }

    fn parse_array(&mut self) -> Result<Json_Value, Json_Error> {
        self.pos += 1;
        self.skip_ws();
        let mut items: Vec<Json_Value> = Vec::new();
        if self.pos < self.data.len() && self.data[self.pos] == b']' {
            self.pos += 1;
            return Ok(Json_Value::Array(items));
        }
        loop {
            let value = match self.parse_value() {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            items.push(value);
            self.skip_ws();
            if self.pos >= self.data.len() {
                return Err(Json_Error::Invalid);
            }
            let sep = self.data[self.pos];
            if sep == b',' {
                self.pos += 1;
                continue;
            }
            if sep == b']' {
                self.pos += 1;
                return Ok(Json_Value::Array(items));
            }
            return Err(Json_Error::Invalid);
        }
    }

    fn parse_object(&mut self) -> Result<Json_Value, Json_Error> {
        self.pos += 1;
        self.skip_ws();
        let mut obj = Json_Object::new();
        if self.pos < self.data.len() && self.data[self.pos] == b'}' {
            self.pos += 1;
            return Ok(Json_Value::Object(obj));
        }
        loop {
            self.skip_ws();
            let key = match self.parse_string() {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            self.skip_ws();
            if self.pos >= self.data.len() || self.data[self.pos] != b':' {
                return Err(Json_Error::Invalid);
            }
            self.pos += 1;
            let value = match self.parse_value() {
                Ok(v) => v,
                Err(err) => return Err(err),
            };
            obj.insert(key, value);
            self.skip_ws();
            if self.pos >= self.data.len() {
                return Err(Json_Error::Invalid);
            }
            let sep = self.data[self.pos];
            if sep == b',' {
                self.pos += 1;
                continue;
            }
            if sep == b'}' {
                self.pos += 1;
                return Ok(Json_Value::Object(obj));
            }
            return Err(Json_Error::Invalid);
        }
    }

    fn parse_number(&mut self) -> Result<Json_Value, Json_Error> {
        let start = self.pos;
        let mut is_float = false;
        while self.pos < self.data.len() {
            let b = self.data[self.pos];
            if b == b'-' || b == b'+' || (b >= b'0' && b <= b'9') {
                self.pos += 1;
                continue;
            }
            if b == b'.' || b == b'e' || b == b'E' {
                is_float = true;
                self.pos += 1;
                continue;
            }
            break;
        }
        if self.pos == start {
            return Err(Json_Error::Invalid);
        }
        let text = match std::str::from_utf8(&self.data[start..self.pos]) {
            Ok(v) => v,
            Err(_) => return Err(Json_Error::Invalid),
        };
        if is_float {
            let f = match text.parse::<f64>() {
                Ok(v) => v,
                Err(_) => return Err(Json_Error::Invalid),
            };
            return Ok(Json_Value::Float(f));
        }
        let i = match text.parse::<i128>() {
            Ok(v) => v,
            Err(_) => return Err(Json_Error::Invalid),
        };
        return Ok(Json_Value::Integer(i));
    }
}

/// Parses a complete JSON text into a [`Json_Value`].
pub fn json_parse(text: &str) -> Result<Json_Value, Json_Error> {
    let mut parser = Json_Parser {
        data: text.as_bytes(),
        pos: 0,
    };
    let value = match parser.parse_value() {
        Ok(v) => v,
        Err(err) => return Err(err),
    };
    parser.skip_ws();
    if parser.pos != parser.data.len() {
        return Err(Json_Error::Invalid);
    }
    return Ok(value);
}

fn compare_json_entry_key(a: &Json_Key_Value, b: &Json_Key_Value) -> std::cmp::Ordering {
    let ab = a.key.as_bytes();
    let bb = b.key.as_bytes();
    let mut i: usize = 0;
    let limit = if ab.len() < bb.len() {
        ab.len()
    } else {
        bb.len()
    };
    while i < limit {
        if ab[i] < bb[i] {
            return std::cmp::Ordering::Less;
        }
        if ab[i] > bb[i] {
            return std::cmp::Ordering::Greater;
        }
        i += 1;
    }
    if ab.len() < bb.len() {
        return std::cmp::Ordering::Less;
    }
    if ab.len() > bb.len() {
        return std::cmp::Ordering::Greater;
    }
    return std::cmp::Ordering::Equal;
}

fn write_json(out: &mut String, value: &Json_Value, sort_maps: bool) {
    match value {
        Json_Value::Null => out.push_str("null"),
        Json_Value::Boolean(v) => {
            if *v {
                out.push_str("true");
            } else {
                out.push_str("false");
            }
        }
        Json_Value::Integer(v) => out.push_str(&v.to_string()),
        Json_Value::Float(v) => {
            if v.is_finite() {
                out.push_str(&format!("{}", v));
            } else {
                out.push_str("null");
            }
        }
        Json_Value::String(v) => write_quoted_json_string(out, v),
        Json_Value::Array(items) => {
            out.push('[');
            let mut i: usize = 0;
            while i < items.len() {
                if i > 0 {
                    out.push(',');
                }
                write_json(out, &items[i], sort_maps);
                i += 1;
            }
            out.push(']');
        }
        Json_Value::Object(obj) => {
            out.push('{');
            let mut entries: Vec<Json_Key_Value> = obj.entries.clone();
            if sort_maps {
                entries.sort_by(compare_json_entry_key);
            }
            let mut i: usize = 0;
            while i < entries.len() {
                if i > 0 {
                    out.push(',');
                }
                write_quoted_json_string(out, &entries[i].key);
                out.push(':');
                write_json(out, &entries[i].value, sort_maps);
                i += 1;
            }
            out.push('}');
        }
    }
    return;
}

/// Serializes a [`Json_Value`] in compact JSON (mirrors `json.marshal`).
pub fn json_marshal(value: &Json_Value, sort_maps_by_key: bool) -> String {
    let mut out = String::new();
    write_json(&mut out, value, sort_maps_by_key);
    return out;
}

/// Converts a JSON value into a CBOR [`Value`].
pub fn from_json(value: &Json_Value) -> Value {
    match value {
        Json_Value::Null => return Value::Nil(Nil),
        Json_Value::Boolean(v) => return Value::Bool(*v),
        Json_Value::Float(v) => return Value::F64(*v),
        Json_Value::Integer(v) => {
            if *v < 0 {
                let n: u128 = (!*v) as u128;
                if n <= (u64::MAX as u128) {
                    return Value::Negative_U64(Negative_U64(n as u64));
                }
                return Value::F64(*v as f64);
            }
            if *v as u128 <= (u64::MAX as u128) {
                return Value::U64(*v as u64);
            }
            return Value::F64(*v as f64);
        }
        Json_Value::String(v) => return Value::Text(v.clone()),
        Json_Value::Array(items) => {
            let mut out: Vec<Value> = Vec::new();
            for item in items {
                out.push(from_json(item));
            }
            return Value::Array(out);
        }
        Json_Value::Object(obj) => {
            let mut entries: Vec<Map_Entry> = Vec::new();
            for entry in &obj.entries {
                entries.push(Map_Entry {
                    key: Value::Text(entry.key.clone()),
                    value: from_json(&entry.value),
                });
            }
            return Value::Map(Map::new(entries));
        }
    }
}

fn encode_bytes_hint(bytes: &[u8], hint: u64) -> String {
    if hint == 22 {
        return base64_encode(bytes);
    }
    if hint == 23 {
        return hex_encode_upper(bytes);
    }
    return base64url_encode_no_pad(bytes);
}

fn number_to_json(f: f64) -> Json_Value {
    if f.is_nan() || f.is_infinite() {
        return Json_Value::Null;
    }
    return Json_Value::Float(f);
}

fn keys_all_strings(map: &Map) -> bool {
    for entry in &map.entries {
        match &entry.key {
            Value::Bytes(_) => {}
            Value::Text(_) => {}
            Value::U8(_) => return false,
            Value::U16(_) => return false,
            Value::U32(_) => return false,
            Value::U64(_) => return false,
            Value::Negative_U8(_) => return false,
            Value::Negative_U16(_) => return false,
            Value::Negative_U32(_) => return false,
            Value::Negative_U64(_) => return false,
            Value::Array(_) => return false,
            Value::Map(_) => return false,
            Value::Tag(_) => return false,
            Value::Simple(_) => return false,
            Value::F16(_) => return false,
            Value::F32(_) => return false,
            Value::F64(_) => return false,
            Value::Bool(_) => return false,
            Value::Undefined(_) => return false,
            Value::Nil(_) => return false,
        }
    }
    return true;
}

fn to_json_internal(value: &Value, hint: u64) -> Json_Value {
    match value {
        Value::U8(v) => return Json_Value::Integer(*v as i128),
        Value::U16(v) => return Json_Value::Integer(*v as i128),
        Value::U32(v) => return Json_Value::Integer(*v as i128),
        Value::U64(v) => {
            if *v <= i64::MAX as u64 {
                return Json_Value::Integer(*v as i128);
            }
            return Json_Value::Float(*v as f64);
        }
        Value::Negative_U8(v) => {
            return Json_Value::Integer(negative_u8_to_int(*v) as i128);
        }
        Value::Negative_U16(v) => {
            return Json_Value::Integer(negative_u16_to_int(*v) as i128);
        }
        Value::Negative_U32(v) => {
            return Json_Value::Integer(negative_u32_to_int(*v) as i128);
        }
        Value::Negative_U64(v) => {
            let i = negative_u64_to_int(*v);
            if i >= i64::MIN as i128 {
                return Json_Value::Integer(i);
            }
            return Json_Value::Float(i as f64);
        }
        Value::F16(v) => return number_to_json(v.to_f64()),
        Value::F32(v) => return number_to_json(f32_to_f64_exact(*v)),
        Value::F64(v) => return number_to_json(*v),
        Value::Bool(v) => return Json_Value::Boolean(*v),
        Value::Simple(_) => return Json_Value::Null,
        Value::Undefined(_) => return Json_Value::Null,
        Value::Nil(_) => return Json_Value::Null,
        Value::Bytes(bytes) => {
            return Json_Value::String(encode_bytes_hint(bytes.as_slice(), hint));
        }
        Value::Text(text) => return Json_Value::String(text.clone()),
        Value::Map(map) => {
            if keys_all_strings(map) {
                let mut obj = Json_Object::new();
                for entry in &map.entries {
                    let key: String;
                    match &entry.key {
                        Value::Bytes(bytes) => {
                            key = encode_bytes_hint(bytes.as_slice(), hint);
                        }
                        Value::Text(text) => {
                            key = text.clone();
                        }
                        Value::U8(_) => key = String::new(),
                        Value::U16(_) => key = String::new(),
                        Value::U32(_) => key = String::new(),
                        Value::U64(_) => key = String::new(),
                        Value::Negative_U8(_) => key = String::new(),
                        Value::Negative_U16(_) => key = String::new(),
                        Value::Negative_U32(_) => key = String::new(),
                        Value::Negative_U64(_) => key = String::new(),
                        Value::Array(_) => key = String::new(),
                        Value::Map(_) => key = String::new(),
                        Value::Tag(_) => key = String::new(),
                        Value::Simple(_) => key = String::new(),
                        Value::F16(_) => key = String::new(),
                        Value::F32(_) => key = String::new(),
                        Value::F64(_) => key = String::new(),
                        Value::Bool(_) => key = String::new(),
                        Value::Undefined(_) => key = String::new(),
                        Value::Nil(_) => key = String::new(),
                    }
                    let val = to_json_internal(&entry.value, hint);
                    obj.insert(key, val);
                }
                return Json_Value::Object(obj);
            }
            let mut tuples: Vec<Json_Value> = Vec::new();
            for entry in &map.entries {
                let first = to_json_internal(&entry.key, hint);
                let second = to_json_internal(&entry.value, hint);
                tuples.push(Json_Value::Array(vec![first, second]));
            }
            return Json_Value::Array(tuples);
        }
        Value::Array(array) => {
            let mut items: Vec<Json_Value> = Vec::new();
            for entry in array {
                items.push(to_json_internal(entry, hint));
            }
            return Json_Value::Array(items);
        }
        Value::Tag(tag) => {
            let is_big = tag.number == TAG_UNSIGNED_BIG_NR || tag.number == TAG_NEGATIVE_BIG_NR;
            match &tag.value {
                Value::Bytes(bytes) => {
                    if is_big {
                        let mut text = String::new();
                        if tag.number == TAG_NEGATIVE_BIG_NR {
                            text.push('~');
                        }
                        text.push_str(&base64url_encode_no_pad(bytes.as_slice()));
                        return Json_Value::String(text);
                    }
                }
                Value::U8(_) => {}
                Value::U16(_) => {}
                Value::U32(_) => {}
                Value::U64(_) => {}
                Value::Negative_U8(_) => {}
                Value::Negative_U16(_) => {}
                Value::Negative_U32(_) => {}
                Value::Negative_U64(_) => {}
                Value::Text(_) => {}
                Value::Array(_) => {}
                Value::Map(_) => {}
                Value::Tag(_) => {}
                Value::Simple(_) => {}
                Value::F16(_) => {}
                Value::F32(_) => {}
                Value::F64(_) => {}
                Value::Bool(_) => {}
                Value::Undefined(_) => {}
                Value::Nil(_) => {}
            }
            if tag.number >= 21 && tag.number <= 23 {
                return to_json_internal(&tag.value, tag.number);
            }
            return to_json_internal(&tag.value, hint);
        }
    }
}

/// Converts a CBOR [`Value`] into a JSON value as RFC 8949 section 6.1 advises.
pub fn to_json(value: &Value) -> Json_Value {
    return to_json_internal(value, 21);
}
