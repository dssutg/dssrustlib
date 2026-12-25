//! JSON values: the document model.

/* Copyright (C) 2019-2021 Daniil Stepanov.
 *
 * This file is part of Tinyjson.
 *
 * Use of this source code is governed by the MIT
 * license that can be found in the LICENSE file.
 */

use std::rc::Rc;

/// A shared, cheap to clone string.
///
/// Cloning a value shares its string data instead of copying it; strings are
/// never modified once a value is built.
pub type SharedStr = Rc<str>;

/// A single object key/value pair.
#[derive(Clone, Debug, PartialEq)]
pub struct Pair {
    /// the key
    pub key: SharedStr,
    /// the value of the pair
    pub value: Value,
}

/// A JSON object: an ordered list of key/value pairs.
///
/// Object field order is preserved. Duplicate keys may be unified on
/// insertion (see [`Object::add_pair`]) or kept, as requested.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Object {
    /// array of JSON pairs
    pub pairs: Vec<Pair>,
}

impl Object {
    /// Find the pair with the key `key`.
    pub fn find_pair(&self, key: &str) -> Option<&Pair> {
        self.pairs.iter().find(|p| p.key.as_ref() == key)
    }

    /// Find the pair with the key `key`, mutably.
    pub fn find_pair_mut(&mut self, key: &str) -> Option<&mut Pair> {
        self.pairs.iter_mut().find(|p| p.key.as_ref() == key)
    }

    /// Add a pair to the object.
    ///
    /// If `unifyfields` is set and the pair with the key already exists, the
    /// previous value of the pair is replaced by the new one. Otherwise a
    /// fresh pair is appended, keeping duplicate keys if any.
    pub fn add_pair(&mut self, key: SharedStr, value: Value, unifyfields: bool) {
        if unifyfields {
            if let Some(pair) = self.find_pair_mut(key.as_ref()) {
                pair.value = value; // value of the pair has been changed
                return;
            }
        }
        self.pairs.push(Pair { key, value });
    }

    /// Add a pair like [`Object::add_pair`], with the key built from `key`.
    pub fn add(&mut self, key: impl Into<SharedStr>, value: Value, unifyfields: bool) {
        self.add_pair(key.into(), value, unifyfields);
    }

    /// Add a pair whose value is a string literal (`stype` string).
    ///
    /// The text is stored as-is, so this can also be used for preformatted
    /// strings that should round-trip verbatim.
    pub fn add_str(&mut self, key: &str, val: &str, unifyfields: bool) {
        self.add(key, Value::Str(Rc::from(val)), unifyfields);
    }

    /// Add a pair whose value is an integer literal.
    pub fn add_int(&mut self, key: &str, val: &str, unifyfields: bool) {
        self.add(key, Value::Int(Rc::from(val)), unifyfields);
    }

    /// Add a pair whose value is a floating-point literal.
    pub fn add_flt(&mut self, key: &str, val: &str, unifyfields: bool) {
        self.add(key, Value::Flt(Rc::from(val)), unifyfields);
    }

    /// Remove the pair with the key `key` (only the first one when the key
    /// repeats). The other pairs keep their order.
    ///
    /// Returns whether the pair was found.
    pub fn remove(&mut self, key: &str) -> bool {
        match self.find_pair(key) {
            None => false, // pair with the key wasn't found
            Some(_) => {
                let idx = self
                    .pairs
                    .iter()
                    .position(|p| p.key.as_ref() == key)
                    .unwrap();
                self.pairs.remove(idx);
                true
            }
        }
    }
}

/// A JSON value.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// array
    Array(Vec<Value>),
    /// boolean
    Bool(bool),
    /// null
    Null,
    /// integer number; the literal text is kept as written, so unusual
    /// spellings (`0x1f`, `007`, `-0`, `+5`, `.5`) survive a parse
    Int(SharedStr),
    /// floating-point number; the literal text is kept as written
    Flt(SharedStr),
    /// object
    Object(Object),
    /// string
    Str(SharedStr),
}

impl Value {
    /// Build an empty object value.
    pub fn newobject() -> Value {
        Value::Object(Object::default())
    }

    /// Build an empty array value.
    pub fn newarray() -> Value {
        Value::Array(Vec::new())
    }

    /// Type-test helpers.
    pub fn is_null(&self) -> bool {
        matches!(self, Value::Null)
    }

    /// The string data of a string value.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    /// The boolean of a boolean value.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// The array contents of an array value.
    pub fn as_array(&self) -> Option<&[Value]> {
        match self {
            Value::Array(vals) => Some(vals),
            _ => None,
        }
    }

    /// The object of an object value.
    pub fn as_object(&self) -> Option<&Object> {
        match self {
            Value::Object(obj) => Some(obj),
            _ => None,
        }
    }

    /// The value of the pair `key` inside an object value.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.as_object()?.find_pair(key).map(|p| &p.value)
    }

    /// The literal text of an integer or floating-point number value.
    pub fn number_literal(&self) -> Option<&str> {
        match self {
            Value::Int(s) | Value::Flt(s) => Some(s),
            _ => None,
        }
    }

    /// Parse the number literal of an integer value into an `i64`.
    ///
    /// Decimal literals parse directly; a leading `0x`/`0X` is read as
    /// hexadecimal, `0b`/`0B` as binary and a leading extra zero as octal
    /// (matching the literals accepted by the parser). Non-integer
    /// spellings (`.5`, `5.`, `1e6`) yield `None`.
    pub fn as_i64(&self) -> Option<i64> {
        let text = self.number_literal()?;
        let (neg, text) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text.strip_prefix('+').unwrap_or(text)),
        };
        let value: i128 =
            if let Some(hex) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
                i128::from_str_radix(hex, 16).ok()?
            } else if let Some(bin) = text.strip_prefix("0b").or_else(|| text.strip_prefix("0B")) {
                i128::from_str_radix(bin, 2).ok()?
            } else if text.len() > 1 && text.starts_with('0') {
                i128::from_str_radix(&text[1..], 8).ok()?
            } else {
                text.parse::<i128>().ok()?
            };
        let signed: i128 = if neg { -value } else { value };
        i64::try_from(signed).ok()
    }

    /// Parse the number literal of a floating-point value into an `f64`.
    ///
    /// The literal text goes through plain `f64` parsing, so decimal
    /// spellings with leading zeros read as decimal numbers (`0077` is
    /// 77.0); `None` for everything `f64` cannot read.
    pub fn as_f64(&self) -> Option<f64> {
        let text = self.number_literal()?;
        text.parse::<f64>().ok()
    }

    /// Is the string value a valid identifier (see [`str_is_ident`])?
    pub fn is_ident(&self) -> bool {
        match self {
            Value::Str(s) => str_is_ident(s),
            _ => false,
        }
    }

    /// Remove the element `idx` of an array value.
    ///
    /// Returns whether the index was in bounds.
    pub fn remove_index(&mut self, idx: usize) -> bool {
        match self {
            Value::Array(vals) if idx < vals.len() => {
                vals.remove(idx);
                true
            }
            _ => false, // no such element
        }
    }

    /// Remove the first pair with the key `key` of an object value.
    ///
    /// Returns whether the pair was found.
    pub fn remove_field(&mut self, key: &str) -> bool {
        match self {
            Value::Object(obj) => obj.remove(key),
            _ => false,
        }
    }
}

/// Is the string a valid identifier (a letter/underscore followed by
/// letters, digits and underscores)? Empty strings are not identifiers.
pub fn str_is_ident(s: &str) -> bool {
    crate::utf8::str_is_ident(s)
}
