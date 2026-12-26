//! Concrete schema descriptors and model access for the flags parser.
//! The parser walks those descriptors and never needs raw pointers or unsafe code.

use std::any::Any;
use std::collections::BTreeMap;
use std::fs::File;
use std::sync::Mutex;

use crate::scalar::{
    complex128, complex32, complex64, f16, quaternion128, quaternion256, quaternion64, DateTime,
    Host_Or_Endpoint, Time,
};
use crate::Color_Mode;

/// A named enum descriptor: the type name and its variant names/values.
#[derive(Clone, Copy, Debug)]
pub struct Enum_Descriptor {
    /// The enum type name used in usage and error messages.
    pub name: &'static str,
    ///
    pub named: bool,
    /// The enum variants in declaration order.
    pub variants: &'static [Enum_Variant],
}

/// One variant of an [`Enum_Descriptor`].
#[derive(Clone, Copy, Debug)]
pub struct Enum_Variant {
    /// The variant name accepted by the parser.
    pub name: &'static str,
    /// The integer value assigned to the variant.
    pub value: i128,
}

/// The element kind of a bit set descriptor.
#[derive(Clone, Copy, Debug)]
pub enum Bit_Set_Elem {
    /// A plain integer range (`bit_set[low..<high]`).
    Range,
    /// An enum-backed bit set (`bit_set[E]`).
    Enum(&'static Enum_Descriptor),
}

/// Describes a bit set's inclusive range and element kind.
#[derive(Clone, Copy, Debug)]
pub struct Bit_Set_Descriptor {
    /// The inclusive lower bit index.
    pub lower: i128,
    /// The inclusive upper bit index.
    pub upper: i128,
    /// The element kind used to parse comma-separated names.
    pub elem: Bit_Set_Elem,
}

/// Describes a program-defined custom type handled by a registered setter.
#[derive(Clone, Copy, Debug)]
pub struct Custom_Type_Descriptor {
    /// The type name passed to the custom setter.
    pub type_name: &'static str,
}

/// Describes a map's key and value types.
#[derive(Clone, Copy, Debug)]
pub struct Map_Descriptor {
    /// The map key type (must be a string type).
    pub key: &'static Field_Type,
    /// The map value type.
    pub value: &'static Field_Type,
}

/// Describes a distinct named type and its underlying base type.
#[derive(Clone, Copy, Debug)]
pub struct Distinct_Descriptor {
    /// The distinct type name.
    pub name: &'static str,
    /// The underlying base type.
    pub base: &'static Field_Type,
}

/// The concrete type of a flag field.
#[derive(Clone, Copy, Debug)]
pub enum Field_Type {
    /// Boolean (`bool`).
    Bool,
    /// 8-bit boolean (`b8`).
    B8,
    /// 16-bit boolean (`b16`).
    B16,
    /// 32-bit boolean (`b32`).
    B32,
    /// 64-bit boolean (`b64`).
    B64,
    /// Signed 8-bit integer.
    I8,
    /// Signed 16-bit integer.
    I16,
    /// Signed 32-bit integer.
    I32,
    /// Signed 64-bit integer.
    I64,
    /// Signed 128-bit integer.
    I128,
    ///
    Int,
    /// Unsigned 8-bit integer.
    U8,
    /// Unsigned 16-bit integer.
    U16,
    /// Unsigned 32-bit integer.
    U32,
    /// Unsigned 64-bit integer.
    U64,
    /// Unsigned 128-bit integer.
    U128,
    ///
    Uint,
    ///
    Uintptr,
    /// 16-bit float.
    F16,
    /// 32-bit float.
    F32,
    /// 64-bit float.
    F64,
    /// Unicode scalar (`rune`).
    Rune,
    /// Owned string (`string`).
    String,
    /// Owned string standing in for `cstring`.
    CString,
    /// `flags.Color_Mode`.
    Color_Mode,
    /// `^os.File` (mapped to `Option<std::fs::File>`).
    File,
    /// 32-bit complex number.
    Complex32,
    /// 64-bit complex number.
    Complex64,
    /// 128-bit complex number.
    Complex128,
    /// 64-bit quaternion.
    Quaternion64,
    /// 128-bit quaternion.
    Quaternion128,
    /// 256-bit quaternion.
    Quaternion256,
    /// Named enum.
    Enum(&'static Enum_Descriptor),
    /// Bit set backed by an integer field.
    Bit_Set(&'static Bit_Set_Descriptor),
    /// Dynamic array (`[dynamic]T`).
    Dynamic_Array(&'static Field_Type),
    /// Map with string/cstring keys and value type.
    Map(&'static Map_Descriptor),
    /// Distinct named type with its underlying base type.
    Distinct(&'static Distinct_Descriptor),
    /// `time.Time`.
    Time,
    /// `datetime.DateTime`.
    DateTime,
    /// `net.Host_Or_Endpoint`.
    Host_Or_Endpoint,
    /// Program-defined custom type.
    Custom(&'static Custom_Type_Descriptor),
}

impl Field_Type {
    /// Returns the display name used in usage output and error messages.
    pub fn type_name(&self) -> &'static str {
        match self {
            Field_Type::Bool => return "bool",
            Field_Type::B8 => return "b8",
            Field_Type::B16 => return "b16",
            Field_Type::B32 => return "b32",
            Field_Type::B64 => return "b64",
            Field_Type::I8 => return "i8",
            Field_Type::I16 => return "i16",
            Field_Type::I32 => return "i32",
            Field_Type::I64 => return "i64",
            Field_Type::I128 => return "i128",
            Field_Type::Int => return "int",
            Field_Type::U8 => return "u8",
            Field_Type::U16 => return "u16",
            Field_Type::U32 => return "u32",
            Field_Type::U64 => return "u64",
            Field_Type::U128 => return "u128",
            Field_Type::Uint => return "uint",
            Field_Type::Uintptr => return "uintptr",
            Field_Type::F16 => return "f16",
            Field_Type::F32 => return "f32",
            Field_Type::F64 => return "f64",
            Field_Type::Rune => return "rune",
            Field_Type::String => return "string",
            Field_Type::CString => return "cstring",
            Field_Type::Color_Mode => return "flags.Color_Mode",
            Field_Type::File => return "^os.File",
            Field_Type::Complex32 => return "complex32",
            Field_Type::Complex64 => return "complex64",
            Field_Type::Complex128 => return "complex128",
            Field_Type::Quaternion64 => return "quaternion64",
            Field_Type::Quaternion128 => return "quaternion128",
            Field_Type::Quaternion256 => return "quaternion256",
            Field_Type::Enum(descriptor) => return descriptor.name,
            Field_Type::Bit_Set(_) => return "bit_set",
            Field_Type::Dynamic_Array(_) => return "dynamic array",
            Field_Type::Map(_) => return "map",
            Field_Type::Distinct(descriptor) => return descriptor.name,
            Field_Type::Time => return "time.Time",
            Field_Type::DateTime => return "datetime.DateTime",
            Field_Type::Host_Or_Endpoint => return "net.Host_Or_Endpoint",
            Field_Type::Custom(descriptor) => return descriptor.type_name,
        }
    }

    /// Returns true for all boolean-backed types.
    pub fn is_boolean(&self) -> bool {
        match self {
            Field_Type::Bool => return true,
            Field_Type::B8 => return true,
            Field_Type::B16 => return true,
            Field_Type::B32 => return true,
            Field_Type::B64 => return true,
            Field_Type::I8
            | Field_Type::I16
            | Field_Type::I32
            | Field_Type::I64
            | Field_Type::I128
            | Field_Type::Int
            | Field_Type::U8
            | Field_Type::U16
            | Field_Type::U32
            | Field_Type::U64
            | Field_Type::U128
            | Field_Type::Uint
            | Field_Type::Uintptr
            | Field_Type::F16
            | Field_Type::F32
            | Field_Type::F64
            | Field_Type::Rune
            | Field_Type::String
            | Field_Type::CString
            | Field_Type::Color_Mode
            | Field_Type::File
            | Field_Type::Complex32
            | Field_Type::Complex64
            | Field_Type::Complex128
            | Field_Type::Quaternion64
            | Field_Type::Quaternion128
            | Field_Type::Quaternion256
            | Field_Type::Enum(_)
            | Field_Type::Bit_Set(_)
            | Field_Type::Dynamic_Array(_)
            | Field_Type::Map(_)
            | Field_Type::Distinct(_)
            | Field_Type::Time
            | Field_Type::DateTime
            | Field_Type::Host_Or_Endpoint
            | Field_Type::Custom(_) => return false,
        }
    }

    /// Returns true for string and cstring types (including distinct wrappers).
    pub fn is_string(&self) -> bool {
        match self {
            Field_Type::String => return true,
            Field_Type::CString => return true,
            Field_Type::Distinct(descriptor) => return descriptor.base.is_string(),
            Field_Type::Bool
            | Field_Type::B8
            | Field_Type::B16
            | Field_Type::B32
            | Field_Type::B64
            | Field_Type::I8
            | Field_Type::I16
            | Field_Type::I32
            | Field_Type::I64
            | Field_Type::I128
            | Field_Type::Int
            | Field_Type::U8
            | Field_Type::U16
            | Field_Type::U32
            | Field_Type::U64
            | Field_Type::U128
            | Field_Type::Uint
            | Field_Type::Uintptr
            | Field_Type::F16
            | Field_Type::F32
            | Field_Type::F64
            | Field_Type::Rune
            | Field_Type::Color_Mode
            | Field_Type::File
            | Field_Type::Complex32
            | Field_Type::Complex64
            | Field_Type::Complex128
            | Field_Type::Quaternion64
            | Field_Type::Quaternion128
            | Field_Type::Quaternion256
            | Field_Type::Enum(_)
            | Field_Type::Bit_Set(_)
            | Field_Type::Dynamic_Array(_)
            | Field_Type::Map(_)
            | Field_Type::Time
            | Field_Type::DateTime
            | Field_Type::Host_Or_Endpoint
            | Field_Type::Custom(_) => return false,
        }
    }

    /// Returns true if this type is or contains a `File` value.
    pub fn contains_file(&self) -> bool {
        match self {
            Field_Type::File => return true,
            Field_Type::Dynamic_Array(elem) => return elem.contains_file(),
            Field_Type::Map(descriptor) => return descriptor.value.contains_file(),
            Field_Type::Distinct(descriptor) => return descriptor.base.contains_file(),
            Field_Type::Bool
            | Field_Type::B8
            | Field_Type::B16
            | Field_Type::B32
            | Field_Type::B64
            | Field_Type::I8
            | Field_Type::I16
            | Field_Type::I32
            | Field_Type::I64
            | Field_Type::I128
            | Field_Type::Int
            | Field_Type::U8
            | Field_Type::U16
            | Field_Type::U32
            | Field_Type::U64
            | Field_Type::U128
            | Field_Type::Uint
            | Field_Type::Uintptr
            | Field_Type::F16
            | Field_Type::F32
            | Field_Type::F64
            | Field_Type::Rune
            | Field_Type::String
            | Field_Type::CString
            | Field_Type::Color_Mode
            | Field_Type::Complex32
            | Field_Type::Complex64
            | Field_Type::Complex128
            | Field_Type::Quaternion64
            | Field_Type::Quaternion128
            | Field_Type::Quaternion256
            | Field_Type::Enum(_)
            | Field_Type::Bit_Set(_)
            | Field_Type::Time
            | Field_Type::DateTime
            | Field_Type::Host_Or_Endpoint
            | Field_Type::Custom(_) => return false,
        }
    }
}

///
#[derive(Clone, Copy, Debug)]
pub struct Field_Descriptor {
    ///
    pub field_name: &'static str,
    /// The `args:"name=..."` override, if present.
    pub name: Option<&'static str>,
    /// The `args:"short=..."` one-character short name, if present.
    pub short: Option<&'static str>,
    /// The `args:"pos=N"` positional index, if present.
    pub pos: Option<usize>,
    /// The `args:"hidden"` flag.
    pub hidden: bool,
    /// The `args:"required[=range]"` value, if present (`Some("")` for bare `required`).
    pub required: Option<&'static str>,
    /// The `args:"manifold[=N]"` value, if present (`Some("")` for unlimited).
    pub manifold: Option<&'static str>,
    /// The `args:"file=..."` open-mode string, if present.
    pub file: Option<&'static str>,
    /// The `args:"perms=..."` octal permission string, if present.
    pub perms: Option<&'static str>,
    /// The `args:"indistinct"` flag.
    pub indistinct: bool,
    /// The `args:"color"` flag.
    pub color: bool,
    /// The `usage:"..."` documentation string, if present.
    pub usage: Option<&'static str>,
    /// The raw `args:"..."` tag text, if present, passed to custom setters and checkers.
    pub args_tag: Option<&'static str>,
    /// The field's concrete type descriptor.
    pub field_type: &'static Field_Type,
}

impl Field_Descriptor {
    /// Creates a field descriptor with only its field name and type set; all tag-derived options take their defaults.
    pub const fn new(
        field_name: &'static str,
        field_type: &'static Field_Type,
    ) -> Field_Descriptor {
        return Field_Descriptor {
            field_name,
            name: None,
            short: None,
            pos: None,
            hidden: false,
            required: None,
            manifold: None,
            file: None,
            perms: None,
            indistinct: false,
            color: false,
            usage: None,
            args_tag: None,
            field_type,
        };
    }
}

/// A model's static field schema.
#[derive(Clone, Copy, Debug)]
pub struct Schema {
    /// The model type name used in diagnostics.
    pub type_name: &'static str,
    /// The fields in declaration order.
    pub fields: &'static [Field_Descriptor],
}

/// Implemented by flag model structs to expose their schema and field borrows.
pub trait Flags_Model {
    /// Returns the model's static schema.
    fn schema() -> &'static Schema;

    /// Returns a mutable borrow of the field at `index`.
    fn field_value(&mut self, index: usize) -> Field_Value<'_>;
}

/// Conversion boundary for enum fields stored in a Rust enum type.
pub trait Flag_Enum {
    /// Returns the enum's integer value.
    fn to_i128(&self) -> i128;

    /// Assigns an integer value to the enum, returning false if no variant matches.
    fn assign_i128(&mut self, value: i128) -> bool;
}

/// Access to an enum field.
pub struct Enum_Access<'a> {
    /// The mutable enum value.
    pub value: &'a mut dyn Flag_Enum,
}

/// Access to a custom type field.
pub struct Custom_Access<'a> {
    /// The mutable custom value, downcast by the registered setter.
    pub data: &'a mut dyn Any,
    /// The custom type's descriptor name.
    pub type_name: &'static str,
}

/// Access to a dynamic array field.
pub enum Array_Access<'a> {
    /// `Vec<bool>`.
    Bool(&'a mut Vec<bool>),
    /// `Vec<i8>`.
    I8(&'a mut Vec<i8>),
    /// `Vec<i16>`.
    I16(&'a mut Vec<i16>),
    /// `Vec<i32>`.
    I32(&'a mut Vec<i32>),
    ///
    I64(&'a mut Vec<i64>),
    /// `Vec<i128>`.
    I128(&'a mut Vec<i128>),
    /// `Vec<u8>`.
    U8(&'a mut Vec<u8>),
    /// `Vec<u16>`.
    U16(&'a mut Vec<u16>),
    /// `Vec<u32>`.
    U32(&'a mut Vec<u32>),
    ///
    U64(&'a mut Vec<u64>),
    /// `Vec<u128>`.
    U128(&'a mut Vec<u128>),
    ///
    Usize(&'a mut Vec<usize>),
    /// `Vec<f16>`.
    F16(&'a mut Vec<f16>),
    /// `Vec<f32>`.
    F32(&'a mut Vec<f32>),
    /// `Vec<f64>`.
    F64(&'a mut Vec<f64>),
    ///
    Rune(&'a mut Vec<char>),
    /// `Vec<String>` (string/cstring).
    String(&'a mut Vec<String>),
}

/// Access to a map field keyed by owned strings.
pub enum Map_Access<'a> {
    /// `BTreeMap<String, String>`.
    String(&'a mut BTreeMap<String, String>),
    /// `BTreeMap<String, i8>`.
    I8(&'a mut BTreeMap<String, i8>),
    /// `BTreeMap<String, i16>`.
    I16(&'a mut BTreeMap<String, i16>),
    /// `BTreeMap<String, i32>`.
    I32(&'a mut BTreeMap<String, i32>),
    /// `BTreeMap<String, i64>`.
    I64(&'a mut BTreeMap<String, i64>),
    /// `BTreeMap<String, i128>`.
    I128(&'a mut BTreeMap<String, i128>),
    /// `BTreeMap<String, u8>`.
    U8(&'a mut BTreeMap<String, u8>),
    /// `BTreeMap<String, u16>`.
    U16(&'a mut BTreeMap<String, u16>),
    /// `BTreeMap<String, u32>`.
    U32(&'a mut BTreeMap<String, u32>),
    /// `BTreeMap<String, u64>`.
    U64(&'a mut BTreeMap<String, u64>),
    /// `BTreeMap<String, u128>`.
    U128(&'a mut BTreeMap<String, u128>),
    /// `BTreeMap<String, usize>`.
    Usize(&'a mut BTreeMap<String, usize>),
    /// `BTreeMap<String, bool>`.
    Bool(&'a mut BTreeMap<String, bool>),
    /// `BTreeMap<String, f16>`.
    F16(&'a mut BTreeMap<String, f16>),
    /// `BTreeMap<String, f32>`.
    F32(&'a mut BTreeMap<String, f32>),
    /// `BTreeMap<String, f64>`.
    F64(&'a mut BTreeMap<String, f64>),
    /// `BTreeMap<String, char>`.
    Rune(&'a mut BTreeMap<String, char>),
    /// `BTreeMap<String, Vec<i64>>`.
    Array_I64(&'a mut BTreeMap<String, Vec<i64>>),
    /// `BTreeMap<String, Vec<String>>`.
    Array_String(&'a mut BTreeMap<String, Vec<String>>),
    /// `BTreeMap<String, Vec<char>>`.
    Array_Rune(&'a mut BTreeMap<String, Vec<char>>),
}

/// A mutable borrow of one model field.
pub enum Field_Value<'a> {
    /// Boolean field.
    Bool(&'a mut bool),
    /// Signed 8-bit integer field.
    I8(&'a mut i8),
    /// Signed 16-bit integer field.
    I16(&'a mut i16),
    /// Signed 32-bit integer field.
    I32(&'a mut i32),
    /// Signed 64-bit integer field.
    I64(&'a mut i64),
    /// Signed 128-bit integer field.
    I128(&'a mut i128),
    ///
    Int(&'a mut i64),
    /// Unsigned 8-bit integer field.
    U8(&'a mut u8),
    /// Unsigned 16-bit integer field.
    U16(&'a mut u16),
    /// Unsigned 32-bit integer field.
    U32(&'a mut u32),
    /// Unsigned 64-bit integer field.
    U64(&'a mut u64),
    /// Unsigned 128-bit integer field.
    U128(&'a mut u128),
    ///
    Uint(&'a mut u64),
    ///
    Uintptr(&'a mut usize),
    /// 16-bit float field.
    F16(&'a mut f16),
    /// 32-bit float field.
    F32(&'a mut f32),
    /// 64-bit float field.
    F64(&'a mut f64),
    /// Unicode scalar field.
    Rune(&'a mut char),
    /// Owned string field.
    String(&'a mut String),
    /// Owned string standing in for a cstring field.
    CString(&'a mut String),
    /// Color mode field.
    Color_Mode(&'a mut Color_Mode),
    /// File handle field.
    File(&'a mut Option<File>),
    /// 32-bit complex field.
    Complex32(&'a mut complex32),
    /// 64-bit complex field.
    Complex64(&'a mut complex64),
    /// 128-bit complex field.
    Complex128(&'a mut complex128),
    /// 64-bit quaternion field.
    Quaternion64(&'a mut quaternion64),
    /// 128-bit quaternion field.
    Quaternion128(&'a mut quaternion128),
    /// 256-bit quaternion field.
    Quaternion256(&'a mut quaternion256),
    /// Enum field.
    Enum(Enum_Access<'a>),
    /// Dynamic array field.
    Array(Array_Access<'a>),
    /// Map field.
    Map(Map_Access<'a>),
    /// Custom type field.
    Custom(Custom_Access<'a>),
    /// `time.Time` field.
    Time(&'a mut Time),
    /// `datetime.DateTime` field.
    DateTime(&'a mut DateTime),
    /// `net.Host_Or_Endpoint` field.
    Host_Or_Endpoint(&'a mut Host_Or_Endpoint),
}

/// Program-supplied setter for custom and named types.
pub type Custom_Type_Setter = fn(
    data: &mut Field_Value<'_>,
    type_name: &str,
    unparsed_value: &str,
    args_tag: &str,
) -> (String, bool);

/// Program-supplied checker called after parsing during validation.
pub type Custom_Flag_Checker = fn(name: &str, value: &Field_Value<'_>, args_tag: &str) -> String;

static CUSTOM_TYPE_SETTER: Mutex<Option<Custom_Type_Setter>> = Mutex::new(None);
static CUSTOM_FLAG_CHECKER: Mutex<Option<Custom_Flag_Checker>> = Mutex::new(None);

/// Sets the global custom type setter.
/// Only one can be active at a time. Pass `None` to disable any previously set setter.
pub fn register_type_setter(setter: Option<Custom_Type_Setter>) {
    let mut guard = match CUSTOM_TYPE_SETTER.lock() {
        Ok(value) => value,
        Err(poisoned) => poisoned.into_inner(),
    };
    *guard = setter;
    return;
}

/// Sets the global custom flag checker.
/// Only one can be active at a time. Pass `None` to disable any previously set checker.
pub fn register_flag_checker(checker: Option<Custom_Flag_Checker>) {
    let mut guard = match CUSTOM_FLAG_CHECKER.lock() {
        Ok(value) => value,
        Err(poisoned) => poisoned.into_inner(),
    };
    *guard = checker;
    return;
}

pub(crate) fn get_custom_type_setter() -> Option<Custom_Type_Setter> {
    let guard = match CUSTOM_TYPE_SETTER.lock() {
        Ok(value) => value,
        Err(poisoned) => poisoned.into_inner(),
    };
    match *guard {
        Some(setter) => return Some(setter),
        None => return None,
    }
}

pub(crate) fn get_custom_flag_checker() -> Option<Custom_Flag_Checker> {
    let guard = match CUSTOM_FLAG_CHECKER.lock() {
        Ok(value) => value,
        Err(poisoned) => poisoned.into_inner(),
    };
    match *guard {
        Some(checker) => return Some(checker),
        None => return None,
    }
}
