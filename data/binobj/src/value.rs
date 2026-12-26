use crate::varint::{bytes_equal, clone_bytes, clone_string};

// Nil_Value is the `Value` variant that stands for an absent or nil value. It is also the zero variant of a union, so a `Value` that was never written reads back as this.
pub type Nil_Value = ();

// Bool_Value is a decoded `bool`.

// Int_Value is a decoded signed integer.

// Uint_Value is a decoded unsigned integer, a `rune`, or a `rawptr` address. Which one it was is not recoverable: an enum and a `bit_set` also arrive here.

// Float_Value is a decoded float.

// Complex_Value is a decoded complex number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Complex_Value {
    pub re: f64,
    pub im: f64,
}

// Quat_Value is a decoded quaternion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat_Value {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
}

// String_Value is a decoded `string` or `cstring`. A stream carrying non-UTF-8 string bytes is coerced at decode (see `varint::clone_string`'s note) — the one non-bit-faithful corner.

// Bytes_Value is a decoded `[]u8`.

// Struct_Value is a decoded struct.
#[derive(Clone, Debug)]
pub struct Struct_Value {
    pub names: Vec<String>,
    pub values: Vec<Value>,
}

// Map_Entry is one key/value pair of a decoded map.
#[derive(Clone, Debug)]
pub struct Map_Entry {
    pub key: String,
    pub value: Value,
}

// Variant_Value is a decoded union. `index` is the position of the active variant in the union's declaration, or -1 when the union was nil.
#[derive(Clone, Debug)]
pub struct Variant_Value {
    pub index: isize,
    pub value: Option<Box<Value>>,
    pub is_nil: bool,
}

// Value is a decoded value whose type is described by the stream rather than by the caller. It is what `unmarshal_value` returns, and it is the fully memory-managed decode path: `destroy_value` releases the whole tree.
// The variants are declared as separate types because this compiler has no `Name: Type` union syntax. Note also that a `Value` must never be built with a compound literal -- `Value{...}` does not compile -- so assign the inner value to a `Value`-typed variable instead, and build any struct variant in a local first.
// })` directly.
// Note that `Pointer`, unlike every other variant, is a *reference to* a value: decoding into it is what makes a nil pointer expressible, and cloning one clones through the box (see `clone_value`).
#[derive(Clone, Debug)]
pub enum Value {
    Nil_Value,
    Bool_Value(bool),
    Int_Value(i64),
    Uint_Value(u64),
    Float_Value(f64),
    Complex_Value(Complex_Value),
    Quat_Value(Quat_Value),
    String_Value(String),
    Bytes_Value(Vec<u8>),
    List(Vec<Value>),
    Names(Vec<String>),
    Struct_Value(Struct_Value),
    Entries(Vec<Map_Entry>),
    Pointer(Option<Box<Value>>),
    Variant_Value(Variant_Value),
}

// value_kind is a stable, printable identity for a `Value` variant. It is an enum rather than a union index so that it stays meaningful if variants are added.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Value_Kind {
    Nil = 0,
    Bool = 1,
    Int = 2,
    Uint = 3,
    Float = 4,
    Complex = 5,
    Quaternion = 6,
    String = 7,
    Bytes = 8,
    List = 9,
    Names = 10,
    Struct = 11,
    Entries = 12,
    Pointer = 13,
    Variant = 14,
}

// kind returns the variant identity of a `Value`.
pub fn value_kind(v: &Value) -> Value_Kind {
    match v {
        Value::Nil_Value => Value_Kind::Nil,
        Value::Bool_Value(_) => Value_Kind::Bool,
        Value::Int_Value(_) => Value_Kind::Int,
        Value::Uint_Value(_) => Value_Kind::Uint,
        Value::Float_Value(_) => Value_Kind::Float,
        Value::Complex_Value(_) => Value_Kind::Complex,
        Value::Quat_Value(_) => Value_Kind::Quaternion,
        Value::String_Value(_) => Value_Kind::String,
        Value::Bytes_Value(_) => Value_Kind::Bytes,
        Value::List(_) => Value_Kind::List,
        Value::Names(_) => Value_Kind::Names,
        Value::Struct_Value(_) => Value_Kind::Struct,
        Value::Entries(_) => Value_Kind::Entries,
        Value::Pointer(_) => Value_Kind::Pointer,
        Value::Variant_Value(_) => Value_Kind::Variant,
    }
}

// is_nil reports whether a `Value` is the nil variant, which is how a decoded nil pointer, a nil map entry value and a nil `Maybe` all present themselves.
pub fn value_is_nil(v: &Value) -> bool {
    value_kind(v) == Value_Kind::Nil
}

// destroy_value releases every allocation a decoded `Value` tree owns, then clears v so that a second call is harmless.
// Rust ownership collapses that whole switch: dropping the old variant releases the tree — a `String_Value` its String, a `Bytes_Value` its Vec, list/name/struct children recursively, the `Entries` list its keys and values, and pointer and variant boxes their `Box`es — and replacing it with `Nil_Value` keeps the "second call is harmless" contract. The allocator parameter is gone with the allocator itself.
pub fn destroy_value(v: &mut Value) {
    *v = Value::Nil_Value;
}

// clone_value deep copies a `Value` tree into allocator.
pub fn clone_value(v: &Value) -> Value {
    match v {
        Value::String_Value(s) => Value::String_Value(clone_string(s)),

        Value::Bytes_Value(b) => Value::Bytes_Value(clone_bytes(b)),

        // The lists below are allocated at exactly their final length and filled by index. That is what lets `destroy_value` release them through the runtime, which frees a slice by its length: a list whose capacity exceeded its length could not be released at all.
        Value::List(items) => {
            let mut copied = Vec::with_capacity(items.len());
            for item in items {
                copied.push(clone_value(item));
            }
            Value::List(copied)
        }

        Value::Names(names) => {
            let mut copied = Vec::with_capacity(names.len());
            for item in names {
                copied.push(clone_string(item));
            }
            Value::Names(copied)
        }

        Value::Struct_Value(x) => {
            let names = x
                .names
                .iter()
                .map(|name| clone_string(name))
                .collect::<Vec<_>>();
            let fields = x.values.iter().map(clone_value).collect::<Vec<_>>();
            Value::Struct_Value(Struct_Value {
                names,
                values: fields,
            })
        }

        Value::Entries(entries) => {
            let mut copied = Vec::with_capacity(entries.len());
            for entry in entries {
                let pair = Map_Entry {
                    key: clone_string(&entry.key),
                    value: clone_value(&entry.value),
                };
                copied.push(pair);
            }
            // The union's map variant is the dynamic array itself, not a slice over it, so the array is handed over directly.
            Value::Entries(copied)
        }

        Value::Pointer(x) => match x {
            None => Value::Nil_Value,
            Some(inner) => Value::Pointer(Some(Box::new(clone_value(inner)))),
        },

        Value::Variant_Value(x) => {
            let mut copied = Variant_Value {
                index: x.index,
                is_nil: x.is_nil,
                value: None,
            };
            if let Some(inner) = &x.value {
                copied.value = Some(Box::new(clone_value(inner)));
            }
            Value::Variant_Value(copied)
        }

        _ => v.clone(),
    }
}

// value_equal compares two decoded values structurally. Two values are equal when they have the same variant and equal contents; unlike a Go style comparison this walks the whole tree rather than stopping at the first difference in a deep structure.
pub fn value_equal(a: &Value, b: &Value) -> bool {
    if value_kind(a) != value_kind(b) {
        return false;
    }
    match (a, b) {
        (Value::Nil_Value, Value::Nil_Value) => true,
        (Value::Bool_Value(left), Value::Bool_Value(right)) => left == right,
        (Value::Int_Value(left), Value::Int_Value(right)) => left == right,
        (Value::Uint_Value(left), Value::Uint_Value(right)) => left == right,
        (Value::Float_Value(left), Value::Float_Value(right)) => left == right,
        (Value::Complex_Value(left), Value::Complex_Value(right)) => left == right,
        (Value::Quat_Value(left), Value::Quat_Value(right)) => left == right,
        (Value::String_Value(left), Value::String_Value(right)) => left == right,
        (Value::Bytes_Value(left), Value::Bytes_Value(right)) => bytes_equal(left, right),
        (Value::List(left), Value::List(right)) => {
            if left.len() != right.len() {
                return false;
            }
            for index in 0..left.len() {
                if !value_equal(&left[index], &right[index]) {
                    return false;
                }
            }
            true
        }
        (Value::Names(left), Value::Names(right)) => {
            if left.len() != right.len() {
                return false;
            }
            for index in 0..left.len() {
                if left[index] != right[index] {
                    return false;
                }
            }
            true
        }
        (Value::Struct_Value(left), Value::Struct_Value(right)) => {
            if left.names.len() != right.names.len() || left.values.len() != right.values.len() {
                return false;
            }
            for index in 0..left.names.len() {
                if left.names[index] != right.names[index] {
                    return false;
                }
                if !value_equal(&left.values[index], &right.values[index]) {
                    return false;
                }
            }
            true
        }
        (Value::Entries(left), Value::Entries(right)) => {
            if left.len() != right.len() {
                return false;
            }
            // A map's order is unspecified, so entries are matched by key rather than by position.
            for entry in left {
                let mut found = false;
                for other in right {
                    if entry.key == other.key {
                        found = true;
                        if !value_equal(&entry.value, &other.value) {
                            return false;
                        }
                        break;
                    }
                }
                if !found {
                    return false;
                }
            }
            true
        }
        (Value::Pointer(left), Value::Pointer(right)) => {
            if left.is_none() || right.is_none() {
                return left.is_none() && right.is_none();
            }
            value_equal(left.as_ref().unwrap(), right.as_ref().unwrap())
        }
        (Value::Variant_Value(left), Value::Variant_Value(right)) => {
            if left.index != right.index || left.is_nil != right.is_nil {
                return false;
            }
            if left.is_nil {
                return true;
            }
            value_equal(left.value.as_ref().unwrap(), right.value.as_ref().unwrap())
        }
        _ => false,
    }
}

// value_to_string renders a decoded value for logging and for test failures. It is not a serializer: it is lossy on purpose, and exists so a failure message can show what was actually in the stream.
pub fn value_to_string(v: &Value) -> String {
    match v {
        Value::Nil_Value => "nil".to_string(),
        Value::Bool_Value(x) => format!("{}", x),
        Value::Int_Value(x) => format!("{}", x),
        Value::Uint_Value(x) => format!("{}", x),
        Value::Float_Value(x) => format!("{}", x),
        Value::Complex_Value(x) => format!("{}{:+}i", x.re, x.im),
        Value::Quat_Value(x) => format!("{}{:+}i{:+}j{:+}k", x.w, x.x, x.y, x.z),
        Value::String_Value(x) => format!("{:?}", x),
        Value::Bytes_Value(x) => format!("bytes[{}]", x.len()),
        Value::List(x) => {
            let parts = x.iter().map(value_to_string).collect::<Vec<String>>();
            format!("[{}]", join(&parts))
        }
        Value::Names(x) => format!("names[{}]", x.len()),
        Value::Struct_Value(x) => {
            // The braces are spelled with `%c`: `fmt` reads `{` and `}` as format delimiters, so no verb-led format string can carry a literal brace.
            format!("struct{{{} fields}}", x.names.len())
        }
        Value::Entries(x) => format!("map[{}]", x.len()),
        Value::Pointer(x) => match x {
            None => "nil".to_string(),
            Some(inner) => format!("&{}", value_to_string(inner)),
        },
        Value::Variant_Value(x) => {
            if x.is_nil {
                return "variant(nil)".to_string();
            }
            format!(
                "variant[{}]={}",
                x.index,
                value_to_string(x.value.as_ref().unwrap())
            )
        }
    }
}

// join renders a list of rendered values as a comma separated list, kept local so this package does not pull in a string helper for one call.
pub(crate) fn join(parts: &[String]) -> String {
    let mut out = String::new();
    for (index, part) in parts.iter().enumerate() {
        if index > 0 {
            out.push_str(", ");
        }
        out.push_str(part);
    }
    out
}
