//! JSON value, number and map types for the JSON-compatible layer.

use std::borrow::Borrow;
use std::collections::BTreeMap;
use std::fmt;
use std::ops::{Index, IndexMut};
use std::str::FromStr;

use super::Error;

/// A JSON number stored in its canonical textual form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Number {
    raw: String,
}

fn format_f64(value: f64) -> String {
    if value.is_nan() || value.is_infinite() {
        return "null".to_string();
    }
    let text = format!("{}", value);
    if text.contains('.') || text.contains('e') || text.contains('E') {
        return text;
    }
    format!("{}.0", text)
}

impl Number {
    /// Build a number from a signed integer.
    pub fn from_i64(value: i64) -> Number {
        Number {
            raw: value.to_string(),
        }
    }

    /// Build a number from an unsigned integer.
    pub fn from_u64(value: u64) -> Number {
        Number {
            raw: value.to_string(),
        }
    }

    /// Build a number from a finite floating point value.
    pub fn from_f64(value: f64) -> Option<Number> {
        if !value.is_finite() {
            return None;
        }
        Some(Number {
            raw: format_f64(value),
        })
    }

    /// The number as a signed 64-bit integer, if it is an integer in range.
    pub fn as_i64(&self) -> Option<i64> {
        if self.raw.contains('.') || self.raw.contains('e') || self.raw.contains('E') {
            return None;
        }
        self.raw.parse::<i64>().ok()
    }

    /// The number as an unsigned 64-bit integer, if it is a nonnegative integer in range.
    pub fn as_u64(&self) -> Option<u64> {
        if self.raw.contains('.') || self.raw.contains('e') || self.raw.contains('E') {
            return None;
        }
        self.raw.parse::<u64>().ok()
    }

    /// The number as a floating point value.
    pub fn as_f64(&self) -> Option<f64> {
        self.raw.parse::<f64>().ok()
    }

    /// Whether this number is an integer representable as `i64`.
    pub fn is_i64(&self) -> bool {
        self.as_i64().is_some()
    }

    /// Whether this number is a nonnegative integer representable as `u64`.
    pub fn is_u64(&self) -> bool {
        self.as_u64().is_some()
    }

    /// Whether this number is a floating point value.
    pub fn is_f64(&self) -> bool {
        !self.is_i64() && !self.is_u64()
    }

    pub(crate) fn from_raw(raw: String) -> Number {
        Number { raw }
    }
}

impl fmt::Display for Number {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.raw)
    }
}

macro_rules! implement_number_from_int {
    ($($ty:ty),*) => {
        $(
            impl From<$ty> for Number {
                fn from(value: $ty) -> Number {
                    return Number::from_i64(value as i64);
                }
            }
        )*
    };
}

implement_number_from_int!(i8, i16, i32, i64, isize);
implement_number_from_int!(u8, u16, u32, usize);

impl From<u64> for Number {
    fn from(value: u64) -> Number {
        Number::from_u64(value)
    }
}

impl From<f64> for Number {
    fn from(value: f64) -> Number {
        match Number::from_f64(value) {
            Some(number) => number,
            None => Number::from_u64(0),
        }
    }
}

impl From<f32> for Number {
    fn from(value: f32) -> Number {
        Number::from(value as f64)
    }
}

/// A JSON object: a sorted map from string keys to values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Map<K = String, V = Value> {
    inner: BTreeMap<K, V>,
}

impl Default for Map<String, Value> {
    fn default() -> Map<String, Value> {
        Map::empty()
    }
}

impl Map<String, Value> {
    /// Build an empty map.
    pub fn new() -> Map<String, Value> {
        Map::empty()
    }

    /// Build an empty map with a capacity hint (accepted for API compatibility).
    pub fn with_capacity(capacity: usize) -> Map<String, Value> {
        let _ = capacity;
        Map::empty()
    }
}

impl<K: Ord, V> Map<K, V> {
    /// Build an empty map for an arbitrary key/value pair.
    pub(crate) fn empty() -> Map<K, V> {
        Map {
            inner: BTreeMap::new(),
        }
    }

    /// Insert a key/value pair, returning the old value if the key existed.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.inner.insert(key, value)
    }

    /// Remove an entry, returning its value if present.
    pub fn remove<Q: ?Sized + Ord>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
    {
        self.inner.remove(key)
    }

    /// Look up a value by key.
    pub fn get<Q: ?Sized + Ord>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
    {
        self.inner.get(key)
    }

    /// Look up a mutable value by key.
    pub fn get_mut<Q: ?Sized + Ord>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
    {
        self.inner.get_mut(key)
    }

    /// Whether the map contains the key.
    pub fn contains_key<Q: ?Sized + Ord>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
    {
        self.inner.contains_key(key)
    }

    /// Number of entries.
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    /// Whether the map is empty.
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// Remove all entries.
    pub fn clear(&mut self) {
        self.inner.clear();
    }

    /// Iterate over key/value pairs in key order.
    pub fn iter(&self) -> std::collections::btree_map::Iter<'_, K, V> {
        self.inner.iter()
    }

    /// Iterate mutably over key/value pairs in key order.
    pub fn iter_mut(&mut self) -> std::collections::btree_map::IterMut<'_, K, V> {
        self.inner.iter_mut()
    }

    /// Iterate over keys in order.
    pub fn keys(&self) -> std::collections::btree_map::Keys<'_, K, V> {
        self.inner.keys()
    }

    /// Iterate over values in key order.
    pub fn values(&self) -> std::collections::btree_map::Values<'_, K, V> {
        self.inner.values()
    }
}

impl<K: Ord, V> IntoIterator for Map<K, V> {
    type Item = (K, V);
    type IntoIter = std::collections::btree_map::IntoIter<K, V>;
    fn into_iter(self) -> Self::IntoIter {
        self.inner.into_iter()
    }
}

impl<'a, K: Ord, V> IntoIterator for &'a Map<K, V> {
    type Item = (&'a K, &'a V);
    type IntoIter = std::collections::btree_map::Iter<'a, K, V>;
    fn into_iter(self) -> Self::IntoIter {
        self.inner.iter()
    }
}

impl<K: Ord, V, Q: ?Sized + Ord> Index<&Q> for Map<K, V>
where
    K: Borrow<Q>,
{
    type Output = V;
    fn index(&self, key: &Q) -> &V {
        match self.inner.get(key) {
            Some(value) => value,
            None => panic!("no entry found for key"),
        }
    }
}

impl<K: Ord, V, Q: ?Sized + Ord> IndexMut<&Q> for Map<K, V>
where
    K: Borrow<Q>,
{
    fn index_mut(&mut self, key: &Q) -> &mut V {
        match self.inner.get_mut(key) {
            Some(value) => value,
            None => panic!("no entry found for key"),
        }
    }
}

/// A JSON value, shaped like the usual the usual JSON `Value`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Value {
    /// JSON null.
    #[default]
    Null,
    /// JSON boolean.
    Bool(bool),
    /// JSON number.
    Number(Number),
    /// JSON string.
    String(String),
    /// JSON array.
    Array(Vec<Value>),
    /// JSON object.
    Object(Map<String, Value>),
}

static NULL_VALUE: Value = Value::Null;

impl Value {
    /// Whether this is `null`.
    pub fn is_null(&self) -> bool {
        matches!(self, Value::Null)
    }

    /// Whether this is a boolean.
    pub fn is_boolean(&self) -> bool {
        matches!(self, Value::Bool(_))
    }

    /// Whether this is a number.
    pub fn is_number(&self) -> bool {
        matches!(self, Value::Number(_))
    }

    /// Whether this is a string.
    pub fn is_string(&self) -> bool {
        matches!(self, Value::String(_))
    }

    /// Whether this is an array.
    pub fn is_array(&self) -> bool {
        matches!(self, Value::Array(_))
    }

    /// Whether this is an object.
    pub fn is_object(&self) -> bool {
        matches!(self, Value::Object(_))
    }

    /// The boolean value, if this is a boolean.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(value) => Some(*value),
            _ => None,
        }
    }

    /// The signed integer value, if this is an integer representable as `i64`.
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Value::Number(number) => number.as_i64(),
            _ => None,
        }
    }

    /// The unsigned integer value, if this is a nonnegative integer representable as `u64`.
    pub fn as_u64(&self) -> Option<u64> {
        match self {
            Value::Number(number) => number.as_u64(),
            _ => None,
        }
    }

    /// The floating point value, if this is a number.
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Number(number) => number.as_f64(),
            _ => None,
        }
    }

    /// The string value, if this is a string.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::String(text) => Some(text.as_str()),
            _ => None,
        }
    }

    /// The array contents, if this is an array.
    pub fn as_array(&self) -> Option<&Vec<Value>> {
        match self {
            Value::Array(values) => Some(values),
            _ => None,
        }
    }

    /// The mutable array contents, if this is an array.
    pub fn as_array_mut(&mut self) -> Option<&mut Vec<Value>> {
        match self {
            Value::Array(values) => Some(values),
            _ => None,
        }
    }

    /// The object contents, if this is an object.
    pub fn as_object(&self) -> Option<&Map<String, Value>> {
        match self {
            Value::Object(map) => Some(map),
            _ => None,
        }
    }

    /// The mutable object contents, if this is an object.
    pub fn as_object_mut(&mut self) -> Option<&mut Map<String, Value>> {
        match self {
            Value::Object(map) => Some(map),
            _ => None,
        }
    }

    /// Look up an object field by key.
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Object(map) => map.get(key),
            _ => None,
        }
    }

    /// Look up an object field mutably by key.
    pub fn get_mut(&mut self, key: &str) -> Option<&mut Value> {
        match self {
            Value::Object(map) => map.get_mut(key),
            _ => None,
        }
    }

    /// Look up an array element by index.
    pub fn get_index(&self, index: usize) -> Option<&Value> {
        match self {
            Value::Array(values) => {
                let value = values.get(index)?;
                Some(value)
            }
            _ => None,
        }
    }

    /// Write compact JSON to a string buffer.
    pub(crate) fn write_compact(&self, out: &mut String) {
        match self {
            Value::Null => out.push_str("null"),
            Value::Bool(true) => out.push_str("true"),
            Value::Bool(false) => out.push_str("false"),
            Value::Number(number) => out.push_str(&number.to_string()),
            Value::String(text) => write_json_string(out, text),
            Value::Array(values) => {
                out.push('[');
                let mut index = 0usize;
                while index < values.len() {
                    if index > 0 {
                        out.push(',');
                    }
                    values[index].write_compact(out);
                    index += 1;
                }
                out.push(']');
            }
            Value::Object(map) => {
                out.push('{');
                let mut first = true;
                for (key, value) in map.iter() {
                    if !first {
                        out.push(',');
                    }
                    first = false;
                    write_json_string(out, key);
                    out.push(':');
                    value.write_compact(out);
                }
                out.push('}');
            }
        }
    }

    /// Write pretty-printed JSON with two-space indentation.
    pub(crate) fn write_pretty(&self, out: &mut String, level: usize) {
        match self {
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {
                self.write_compact(out);
            }
            Value::Array(values) => {
                if values.is_empty() {
                    out.push_str("[]");
                    return;
                }
                out.push_str("[\n");
                let mut index = 0usize;
                while index < values.len() {
                    write_indent(out, level + 1);
                    values[index].write_pretty(out, level + 1);
                    if index + 1 < values.len() {
                        out.push(',');
                    }
                    out.push('\n');
                    index += 1;
                }
                write_indent(out, level);
                out.push(']');
            }
            Value::Object(map) => {
                if map.is_empty() {
                    out.push_str("{}");
                    return;
                }
                out.push_str("{\n");
                let mut first = true;
                for (key, value) in map.iter() {
                    if !first {
                        out.push_str(",\n");
                    }
                    first = false;
                    write_indent(out, level + 1);
                    write_json_string(out, key);
                    out.push_str(": ");
                    value.write_pretty(out, level + 1);
                }
                out.push('\n');
                write_indent(out, level);
                out.push('}');
            }
        }
    }
}

fn write_indent(out: &mut String, level: usize) {
    let mut count = 0usize;
    while count < level * 2 {
        out.push(' ');
        count += 1;
    }
}

fn write_json_string(out: &mut String, text: &str) {
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000C}' => out.push_str("\\f"),
            other => {
                if (other as u32) < 0x20 {
                    out.push_str(&format!("\\u{:04x}", other as u32));
                } else {
                    out.push(other);
                }
            }
        }
    }
    out.push('"');
}

impl fmt::Display for Value {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut text = String::new();
        self.write_compact(&mut text);
        formatter.write_str(&text)
    }
}

impl FromStr for Value {
    type Err = Error;
    fn from_str(text: &str) -> Result<Value, Error> {
        super::from_str::<Value>(text)
    }
}

impl Index<&str> for Value {
    type Output = Value;
    fn index(&self, key: &str) -> &Value {
        match self {
            Value::Object(map) => match map.get(key) {
                Some(value) => value,
                None => &NULL_VALUE,
            },
            _ => &NULL_VALUE,
        }
    }
}

impl Index<String> for Value {
    type Output = Value;
    fn index(&self, key: String) -> &Value {
        Index::<&str>::index(self, key.as_str())
    }
}

impl Index<usize> for Value {
    type Output = Value;
    fn index(&self, index: usize) -> &Value {
        match self {
            Value::Array(values) => match values.get(index) {
                Some(value) => value,
                None => &NULL_VALUE,
            },
            _ => &NULL_VALUE,
        }
    }
}

impl IndexMut<&str> for Value {
    fn index_mut(&mut self, key: &str) -> &mut Value {
        if !self.is_object() {
            *self = Value::Object(Map::new());
        }
        match self {
            Value::Object(map) => {
                if !map.contains_key(key) {
                    map.insert(key.to_string(), Value::Null);
                }
                match map.get_mut(key) {
                    Some(value) => value,
                    None => panic!("inserted key disappeared"),
                }
            }
            _ => panic!("value is not an object"),
        }
    }
}

impl IndexMut<String> for Value {
    fn index_mut(&mut self, key: String) -> &mut Value {
        IndexMut::<&str>::index_mut(self, key.as_str())
    }
}

impl IndexMut<usize> for Value {
    fn index_mut(&mut self, index: usize) -> &mut Value {
        match self {
            Value::Array(values) => {
                if index >= values.len() {
                    values.resize(index + 1, Value::Null);
                }
                &mut values[index]
            }
            _ => panic!("value is not an array"),
        }
    }
}

impl From<bool> for Value {
    fn from(value: bool) -> Value {
        Value::Bool(value)
    }
}

impl From<&str> for Value {
    fn from(value: &str) -> Value {
        Value::String(value.to_string())
    }
}

impl From<String> for Value {
    fn from(value: String) -> Value {
        Value::String(value)
    }
}

impl From<&String> for Value {
    fn from(value: &String) -> Value {
        Value::String(value.clone())
    }
}

impl From<Number> for Value {
    fn from(value: Number) -> Value {
        Value::Number(value)
    }
}

macro_rules! implement_value_from_int {
    ($($ty:ty),*) => {
        $(
            impl From<$ty> for Value {
                fn from(value: $ty) -> Value {
                    return Value::Number(Number::from(value));
                }
            }
        )*
    };
}

implement_value_from_int!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);

impl From<i128> for Value {
    fn from(value: i128) -> Value {
        Value::Number(Number::from_raw(value.to_string()))
    }
}

impl From<u128> for Value {
    fn from(value: u128) -> Value {
        Value::Number(Number::from_raw(value.to_string()))
    }
}

impl From<f64> for Value {
    fn from(value: f64) -> Value {
        match Number::from_f64(value) {
            Some(number) => Value::Number(number),
            None => Value::Null,
        }
    }
}

impl From<f32> for Value {
    fn from(value: f32) -> Value {
        Value::from(value as f64)
    }
}

impl From<()> for Value {
    fn from(_value: ()) -> Value {
        Value::Null
    }
}

impl<T: Into<Value>> From<Option<T>> for Value {
    fn from(value: Option<T>) -> Value {
        match value {
            Some(inner) => inner.into(),
            None => Value::Null,
        }
    }
}

impl<T: Into<Value>> From<Vec<T>> for Value {
    fn from(value: Vec<T>) -> Value {
        let mut converted = Vec::with_capacity(value.len());
        for item in value {
            converted.push(item.into());
        }
        Value::Array(converted)
    }
}

impl From<Map<String, Value>> for Value {
    fn from(value: Map<String, Value>) -> Value {
        Value::Object(value)
    }
}

impl From<crate::Value> for Value {
    fn from(value: crate::Value) -> Value {
        match value {
            crate::Value::Null => Value::Null,
            crate::Value::Bool(flag) => Value::Bool(flag),
            crate::Value::Int(text) => {
                if let Ok(parsed) = text.parse::<i64>() {
                    return Value::Number(Number::from_i64(parsed));
                }
                if let Ok(parsed) = text.parse::<u64>() {
                    return Value::Number(Number::from_u64(parsed));
                }
                if is_decimal_integer(&text) {
                    return Value::Number(Number::from_raw(text.to_string()));
                }
                let temp = crate::Value::Int(text.clone());
                if let Some(parsed) = temp.as_i64() {
                    return Value::Number(Number::from_i64(parsed));
                }
                if let Some(parsed) = temp.as_f64() {
                    return Value::from(parsed);
                }
                Value::Number(Number::from_raw(text.to_string()))
            }
            crate::Value::Flt(text) => {
                if let Ok(parsed) = text.parse::<f64>() {
                    return Value::from(parsed);
                }
                Value::Number(Number::from_raw(text.to_string()))
            }
            crate::Value::Str(text) => Value::String(text.to_string()),
            crate::Value::Array(values) => {
                let mut converted = Vec::with_capacity(values.len());
                for item in values {
                    converted.push(Value::from(item));
                }
                Value::Array(converted)
            }
            crate::Value::Object(object) => {
                let mut map = Map::new();
                for pair in object.pairs {
                    let key = pair.key.to_string();
                    map.insert(key, Value::from(pair.value));
                }
                Value::Object(map)
            }
        }
    }
}

fn is_decimal_integer(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.is_empty() {
        return false;
    }
    let mut index = 0usize;
    if bytes[0] == b'-' || bytes[0] == b'+' {
        index = 1;
    }
    if index >= bytes.len() {
        return false;
    }
    while index < bytes.len() {
        if !bytes[index].is_ascii_digit() {
            return false;
        }
        index += 1;
    }
    true
}

impl From<Value> for crate::Value {
    fn from(value: Value) -> crate::Value {
        match value {
            Value::Null => crate::Value::Null,
            Value::Bool(flag) => crate::Value::Bool(flag),
            Value::Number(number) => {
                if let Some(integer) = number.as_i64() {
                    let shared: crate::SharedStr = crate::SharedStr::from(integer.to_string());
                    return crate::Value::Int(shared);
                }
                if let Some(integer) = number.as_u64() {
                    let shared: crate::SharedStr = crate::SharedStr::from(integer.to_string());
                    return crate::Value::Int(shared);
                }
                let shared: crate::SharedStr = crate::SharedStr::from(number.to_string());
                crate::Value::Flt(shared)
            }
            Value::String(text) => {
                let shared: crate::SharedStr = crate::SharedStr::from(text);
                crate::Value::Str(shared)
            }
            Value::Array(values) => {
                let mut converted = Vec::with_capacity(values.len());
                for item in values {
                    converted.push(crate::Value::from(item));
                }
                crate::Value::Array(converted)
            }
            Value::Object(map) => {
                let mut object = crate::Object::default();
                for (key, item) in map {
                    let shared: crate::SharedStr = crate::SharedStr::from(key);
                    object.add_pair(shared, crate::Value::from(item), false);
                }
                crate::Value::Object(object)
            }
        }
    }
}
