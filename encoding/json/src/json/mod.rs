//! A JSON-compatible layer over the tinyjson parser and printer.
//!
//! It provides a JSON [`Value`] tree with the usual accessors and indexing,
//! [`json!`] construction, compact and pretty serialization, parsing, and
//! conversions from the serialization-compatible [`Serialize`](crate::serialization::Serialize)
//! and [`Deserialize`](crate::serialization::Deserialize) traits.

mod error;
mod json_impls;
mod value;

use std::fmt::Display;

pub use error::Error;
pub use value::{Map, Number, Value};

use crate::flags::ParseFlags;
use crate::serialization::de::DeserializeOwned;
use crate::serialization::ser::Serialize;

/// A result with the JSON [`Error`] type.
pub type Result<T> = std::result::Result<T, Error>;

pub use crate::json;

/// Serialize a value into a [`Value`] tree.
pub fn to_value<T: Serialize>(value: T) -> Result<Value> {
    json_impls::serialize_to_value(&value)
}

/// Serialize a value into compact JSON text.
pub fn to_string<T: ?Sized + Serialize>(value: &T) -> Result<String> {
    let tree = json_impls::serialize_to_value(value)?;
    let mut text = String::new();
    tree.write_compact(&mut text);
    Ok(text)
}

/// Serialize a value into compact JSON bytes.
pub fn to_vec<T: ?Sized + Serialize>(value: &T) -> Result<Vec<u8>> {
    {
        let text = to_string(value)?;
        Ok(text.into_bytes())
    }
}

/// Serialize a value into pretty-printed JSON bytes with two-space indentation.
pub fn to_vec_pretty<T: ?Sized + Serialize>(value: &T) -> Result<Vec<u8>> {
    let tree = json_impls::serialize_to_value(value)?;
    let mut text = String::new();
    tree.write_pretty(&mut text, 0);
    Ok(text.into_bytes())
}

/// Parse JSON text into a [`Value`], converting parser errors with their position.
pub fn from_str_impl(text: &str) -> Result<Value> {
    let parsed = match crate::parse_str(text, ParseFlags::EMPTY) {
        Ok(Some(value)) => value,
        Ok(None) => return Err(Error::new("EOF while parsing a value", 1, 1)),
        Err(error) => return Err(Error::from(error)),
    };
    Ok(Value::from(parsed))
}

/// Parse JSON text into a value implementing [`DeserializeOwned`].
pub fn from_str<T: DeserializeOwned>(text: &str) -> Result<T> {
    let tree = from_str_impl(text)?;
    T::deserialize(tree)
}

/// Parse UTF-8 JSON bytes into a value implementing [`DeserializeOwned`].
pub fn from_slice<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => {
            return Err(Error::new(
                "invalid UTF-8 sequence",
                1,
                error.valid_up_to() + 1,
            ))
        }
    };
    from_str(text)
}

/// Deserialize a value from a [`Value`] tree.
pub fn from_value<T: DeserializeOwned>(tree: Value) -> Result<T> {
    T::deserialize(tree)
}

/// Format a message for panic-free error construction.
pub fn error_message<T: Display>(value: T) -> String {
    value.to_string()
}

/// Build a JSON object value from keys and values.
#[macro_export]
#[doc(hidden)]
macro_rules! __tinyjson_key {
    ($key:literal) => {
        ::std::string::String::from($key)
    };
    ($key:ident) => {
        ::std::string::String::from(::std::stringify!($key))
    };
}

/// Construct a [`Value`] from JSON literal syntax, with arbitrary Rust expressions as values.
#[macro_export]
macro_rules! json {
    (@object $map:ident,) => {};
    (@object $map:ident, $key:tt : $value:tt, $($rest:tt)*) => {
        $map.insert($crate::__tinyjson_key!($key), $crate::json!($value));
        $crate::json!(@object $map, $($rest)*);
    };
    (@object $map:ident, $key:tt : $value:tt) => {
        $map.insert($crate::__tinyjson_key!($key), $crate::json!($value));
    };
    (@object $map:ident, $key:tt : $value:expr, $($rest:tt)*) => {
        $map.insert($crate::__tinyjson_key!($key), $crate::json!($value));
        $crate::json!(@object $map, $($rest)*);
    };
    (@object $map:ident, $key:tt : $value:expr) => {
        $map.insert($crate::__tinyjson_key!($key), $crate::json!($value));
    };
    (@array $array:ident,) => {};
    (@array $array:ident, $value:tt, $($rest:tt)*) => {
        $array.push($crate::json!($value));
        $crate::json!(@array $array, $($rest)*);
    };
    (@array $array:ident, $value:tt) => {
        $array.push($crate::json!($value));
    };
    (@array $array:ident, $value:expr, $($rest:tt)*) => {
        $array.push($crate::json!($value));
        $crate::json!(@array $array, $($rest)*);
    };
    (@array $array:ident, $value:expr) => {
        $array.push($crate::json!($value));
    };
    ({ $($tt:tt)* }) => {{
        let mut __json_map = $crate::json::Map::new();
        $crate::json!(@object __json_map, $($tt)*);
        $crate::json::Value::Object(__json_map)
    }};
    ([ $($tt:tt)* ]) => {{
        let mut __json_array: ::std::vec::Vec<$crate::json::Value> = ::std::vec::Vec::new();
        $crate::json!(@array __json_array, $($tt)*);
        $crate::json::Value::Array(__json_array)
    }};
    (null) => {
        $crate::json::Value::Null
    };
    ($other:expr) => {
        match $crate::json::to_value(&$other) {
            ::std::result::Result::Ok(__json_value) => __json_value,
            ::std::result::Result::Err(__json_error) => {
                ::std::panic!("json! failed: {}", __json_error)
            }
        }
    };
}
