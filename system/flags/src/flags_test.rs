//! The test vectors, inputs, and assertions are preserved; allocator plumbing is replaced by Rust ownership.

use crate::*;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Write};

static T_BOOL: Field_Type = Field_Type::Bool;
static T_B8: Field_Type = Field_Type::B8;
static T_B16: Field_Type = Field_Type::B16;
static T_B32: Field_Type = Field_Type::B32;
static T_B64: Field_Type = Field_Type::B64;
static T_I8: Field_Type = Field_Type::I8;
static T_I16: Field_Type = Field_Type::I16;
static T_I32: Field_Type = Field_Type::I32;
static T_I64: Field_Type = Field_Type::I64;
static T_I128: Field_Type = Field_Type::I128;
static T_INT: Field_Type = Field_Type::Int;
static T_U8: Field_Type = Field_Type::U8;
static T_U16: Field_Type = Field_Type::U16;
static T_U32: Field_Type = Field_Type::U32;
static T_U64: Field_Type = Field_Type::U64;
static T_U128: Field_Type = Field_Type::U128;
static T_F16: Field_Type = Field_Type::F16;
static T_F32: Field_Type = Field_Type::F32;
static T_F64: Field_Type = Field_Type::F64;
static T_RUNE: Field_Type = Field_Type::Rune;
static T_STRING: Field_Type = Field_Type::String;
static T_CSTRING: Field_Type = Field_Type::CString;
static T_COLOR_MODE: Field_Type = Field_Type::Color_Mode;
static T_FILE: Field_Type = Field_Type::File;
static T_COMPLEX32: Field_Type = Field_Type::Complex32;
static T_COMPLEX64: Field_Type = Field_Type::Complex64;
static T_COMPLEX128: Field_Type = Field_Type::Complex128;
static T_QUATERNION64: Field_Type = Field_Type::Quaternion64;
static T_QUATERNION128: Field_Type = Field_Type::Quaternion128;
static T_QUATERNION256: Field_Type = Field_Type::Quaternion256;
static T_DATETIME: Field_Type = Field_Type::DateTime;
static T_HOST_OR_ENDPOINT: Field_Type = Field_Type::Host_Or_Endpoint;

static T_ARR_STRING: Field_Type = Field_Type::Dynamic_Array(&T_STRING);
static T_ARR_INT: Field_Type = Field_Type::Dynamic_Array(&T_INT);
static T_ARR_RUNE: Field_Type = Field_Type::Dynamic_Array(&T_RUNE);
static T_ARR_CSTRING: Field_Type = Field_Type::Dynamic_Array(&T_CSTRING);

static MAP_STRING_STRING: Map_Descriptor = Map_Descriptor {
    key: &T_STRING,
    value: &T_STRING,
};
static T_MAP_STRING_STRING: Field_Type = Field_Type::Map(&MAP_STRING_STRING);
static MAP_STRING_INT: Map_Descriptor = Map_Descriptor {
    key: &T_STRING,
    value: &T_INT,
};
static T_MAP_STRING_INT: Field_Type = Field_Type::Map(&MAP_STRING_INT);
static MAP_CSTRING_CSTRING: Map_Descriptor = Map_Descriptor {
    key: &T_CSTRING,
    value: &T_CSTRING,
};
static T_MAP_CSTRING_CSTRING: Field_Type = Field_Type::Map(&MAP_CSTRING_CSTRING);
static MAP_STRING_ARR_INT: Map_Descriptor = Map_Descriptor {
    key: &T_STRING,
    value: &T_ARR_INT,
};
static T_MAP_STRING_ARR_INT: Field_Type = Field_Type::Map(&MAP_STRING_ARR_INT);
static MAP_CSTRING_U8: Map_Descriptor = Map_Descriptor {
    key: &T_CSTRING,
    value: &T_U8,
};
static T_MAP_CSTRING_U8: Field_Type = Field_Type::Map(&MAP_CSTRING_U8);

static DISTINCT_I: Distinct_Descriptor = Distinct_Descriptor {
    name: "I",
    base: &T_INT,
};
static T_DISTINCT_I: Field_Type = Field_Type::Distinct(&DISTINCT_I);
static DISTINCT_CUSTOM_BOOL: Distinct_Descriptor = Distinct_Descriptor {
    name: "Custom_Bool",
    base: &T_BOOL,
};
static T_DISTINCT_CUSTOM_BOOL: Field_Type = Field_Type::Distinct(&DISTINCT_CUSTOM_BOOL);

static ENUM_NAMELESS: Enum_Descriptor = Enum_Descriptor {
    name: "enum { C, D }",
    named: false,
    variants: &[
        Enum_Variant {
            name: "C",
            value: 0,
        },
        Enum_Variant {
            name: "D",
            value: 1,
        },
    ],
};
static ENUM_E: Enum_Descriptor = Enum_Descriptor {
    name: "E",
    named: true,
    variants: &[
        Enum_Variant {
            name: "A",
            value: 0,
        },
        Enum_Variant {
            name: "B",
            value: 1,
        },
    ],
};
static ENUM_BIT_E: Enum_Descriptor = Enum_Descriptor {
    name: "E",
    named: true,
    variants: &[
        Enum_Variant {
            name: "Option_A",
            value: 0,
        },
        Enum_Variant {
            name: "Option_B",
            value: 1,
        },
    ],
};
static ENUM_E2: Enum_Descriptor = Enum_Descriptor {
    name: "E2",
    named: true,
    variants: &[
        Enum_Variant {
            name: "Option_A",
            value: 5,
        },
        Enum_Variant {
            name: "Option_B",
            value: 6,
        },
        Enum_Variant {
            name: "Option_C",
            value: 3,
        },
        Enum_Variant {
            name: "Option_D",
            value: 4,
        },
    ],
};
static ENUM_CUSTOM: Enum_Descriptor = Enum_Descriptor {
    name: "Custom_Enum",
    named: true,
    variants: &[
        Enum_Variant {
            name: "Alpha",
            value: 0,
        },
        Enum_Variant {
            name: "Omega",
            value: 1,
        },
    ],
};

static T_ENUM_NAMELESS: Field_Type = Field_Type::Enum(&ENUM_NAMELESS);
static T_ENUM_E: Field_Type = Field_Type::Enum(&ENUM_E);
static T_ENUM_CUSTOM: Field_Type = Field_Type::Enum(&ENUM_CUSTOM);

static BS_A: Bit_Set_Descriptor = Bit_Set_Descriptor {
    lower: 0,
    upper: 7,
    elem: Bit_Set_Elem::Range,
};
static BS_B: Bit_Set_Descriptor = Bit_Set_Descriptor {
    lower: 0,
    upper: 15,
    elem: Bit_Set_Elem::Range,
};
static BS_C: Bit_Set_Descriptor = Bit_Set_Descriptor {
    lower: 16,
    upper: 17,
    elem: Bit_Set_Elem::Range,
};
static BS_D: Bit_Set_Descriptor = Bit_Set_Descriptor {
    lower: 0,
    upper: 0,
    elem: Bit_Set_Elem::Range,
};
static BS_E: Bit_Set_Descriptor = Bit_Set_Descriptor {
    lower: 0,
    upper: 127,
    elem: Bit_Set_Elem::Range,
};
static BS_F: Bit_Set_Descriptor = Bit_Set_Descriptor {
    lower: -32,
    upper: 31,
    elem: Bit_Set_Elem::Range,
};
static BS_G: Bit_Set_Descriptor = Bit_Set_Descriptor {
    lower: 0,
    upper: 1,
    elem: Bit_Set_Elem::Enum(&ENUM_BIT_E),
};
static BS_I: Bit_Set_Descriptor = Bit_Set_Descriptor {
    lower: 0,
    upper: 1,
    elem: Bit_Set_Elem::Enum(&ENUM_BIT_E),
};
static BS_E2: Bit_Set_Descriptor = Bit_Set_Descriptor {
    lower: 3,
    upper: 6,
    elem: Bit_Set_Elem::Enum(&ENUM_E2),
};

static T_BS_A: Field_Type = Field_Type::Bit_Set(&BS_A);
static T_BS_B: Field_Type = Field_Type::Bit_Set(&BS_B);
static T_BS_C: Field_Type = Field_Type::Bit_Set(&BS_C);
static T_BS_D: Field_Type = Field_Type::Bit_Set(&BS_D);
static T_BS_E: Field_Type = Field_Type::Bit_Set(&BS_E);
static T_BS_F: Field_Type = Field_Type::Bit_Set(&BS_F);
static T_BS_G: Field_Type = Field_Type::Bit_Set(&BS_G);
static T_BS_I: Field_Type = Field_Type::Bit_Set(&BS_I);
static T_BS_E2: Field_Type = Field_Type::Bit_Set(&BS_E2);

static CUSTOM_DATA_DESC: Custom_Type_Descriptor = Custom_Type_Descriptor {
    type_name: "Custom_Data",
};
static T_CUSTOM_DATA: Field_Type = Field_Type::Custom(&CUSTOM_DATA_DESC);

fn args_from(items: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(items.len());
    let mut i: usize = 0;
    while i < items.len() {
        out.push(items[i].to_string());
        i += 1;
    }
    return out;
}

fn expect_parse_error(result: Result<(), Error>, want: Parse_Error_Reason, context: &str) {
    match result {
        Ok(()) => panic!("{}: expected parse error, got ok", context),
        Err(value) => match value {
            Error::Parse_Error(error) => {
                assert!(
                    error.reason == want,
                    "{}: got reason {:?}, want {:?}",
                    context,
                    error.reason,
                    want
                );
            }
            Error::Open_File_Error(error) => {
                panic!("{}: unexpected open file error {:?}", context, error);
            }
            Error::Help_Request(help) => {
                panic!("{}: unexpected help request {:?}", context, help);
            }
            Error::Validation_Error(error) => {
                panic!("{}: unexpected validation error {:?}", context, error);
            }
        },
    }
    return;
}

fn expect_validation_error(result: Result<(), Error>, context: &str) {
    match result {
        Ok(()) => panic!("{}: expected validation error, got ok", context),
        Err(value) => match value {
            Error::Validation_Error(_) => {}
            Error::Parse_Error(error) => {
                panic!("{}: unexpected parse error {:?}", context, error);
            }
            Error::Open_File_Error(error) => {
                panic!("{}: unexpected open file error {:?}", context, error);
            }
            Error::Help_Request(help) => {
                panic!("{}: unexpected help request {:?}", context, help);
            }
        },
    }
    return;
}

fn expect_help(result: Result<(), Error>, context: &str) {
    match result {
        Ok(()) => panic!("{}: expected help request, got ok", context),
        Err(value) => match value {
            Error::Help_Request(help) => {
                let _ = help;
            }
            Error::Parse_Error(error) => {
                panic!("{}: unexpected parse error {:?}", context, error);
            }
            Error::Open_File_Error(error) => {
                panic!("{}: unexpected open file error {:?}", context, error);
            }
            Error::Validation_Error(error) => {
                panic!("{}: unexpected validation error {:?}", context, error);
            }
        },
    }
    return;
}

fn expect_ok(result: Result<(), Error>, context: &str) {
    match result {
        Ok(()) => {}
        Err(value) => match value {
            Error::Parse_Error(error) => {
                panic!("{}: unexpected parse error {:?}", context, error);
            }
            Error::Open_File_Error(error) => {
                panic!("{}: unexpected open file error {:?}", context, error);
            }
            Error::Help_Request(help) => {
                panic!("{}: unexpected help request {:?}", context, help);
            }
            Error::Validation_Error(error) => {
                panic!("{}: unexpected validation error {:?}", context, error);
            }
        },
    }
    return;
}

// --- enums ---

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Nameless_Enum {
    C,
    D,
}

impl Flag_Enum for Nameless_Enum {
    fn to_i128(&self) -> i128 {
        match self {
            Nameless_Enum::C => return 0,
            Nameless_Enum::D => return 1,
        }
    }

    fn assign_i128(&mut self, value: i128) -> bool {
        match value {
            0 => {
                *self = Nameless_Enum::C;
                return true;
            }
            1 => {
                *self = Nameless_Enum::D;
                return true;
            }
            _ => return false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum E {
    A,
    B,
}

impl Flag_Enum for E {
    fn to_i128(&self) -> i128 {
        match self {
            E::A => return 0,
            E::B => return 1,
        }
    }

    fn assign_i128(&mut self, value: i128) -> bool {
        match value {
            0 => {
                *self = E::A;
                return true;
            }
            1 => {
                *self = E::B;
                return true;
            }
            _ => return false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Custom_Enum {
    Alpha,
    Omega,
}

impl Flag_Enum for Custom_Enum {
    fn to_i128(&self) -> i128 {
        match self {
            Custom_Enum::Alpha => return 0,
            Custom_Enum::Omega => return 1,
        }
    }

    fn assign_i128(&mut self, value: i128) -> bool {
        match value {
            0 => {
                *self = Custom_Enum::Alpha;
                return true;
            }
            1 => {
                *self = Custom_Enum::Omega;
                return true;
            }
            _ => return false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Custom_Data {
    a: i64,
}

// --- simple models ---

struct S_A_String {
    a: String,
}

static SCHEMA_A_STRING: Schema = Schema {
    type_name: "S",
    fields: &[Field_Descriptor::new("a", &T_STRING)],
};

impl Flags_Model for S_A_String {
    fn schema() -> &'static Schema {
        return &SCHEMA_A_STRING;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::String(&mut self.a),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Two_Flags {
    i: String,
    o: String,
}

static SCHEMA_TWO_FLAGS: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor::new("i", &T_STRING),
        Field_Descriptor::new("o", &T_STRING),
    ],
};

impl Flags_Model for S_Two_Flags {
    fn schema() -> &'static Schema {
        return &SCHEMA_TWO_FLAGS;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::String(&mut self.i),
            1 => return Field_Value::String(&mut self.o),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Assignment {
    s: String,
}

static SCHEMA_ASSIGNMENT: Schema = Schema {
    type_name: "S",
    fields: &[Field_Descriptor::new("s", &T_STRING)],
};

impl Flags_Model for S_Assignment {
    fn schema() -> &'static Schema {
        return &SCHEMA_ASSIGNMENT;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::String(&mut self.s),
            _ => panic!("bad field index"),
        }
    }
}

struct S_N_Int {
    n: i64,
}

static SCHEMA_N_INT: Schema = Schema {
    type_name: "S",
    fields: &[Field_Descriptor::new("n", &T_INT)],
};

impl Flags_Model for S_N_Int {
    fn schema() -> &'static Schema {
        return &SCHEMA_N_INT;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Int(&mut self.n),
            _ => panic!("bad field index"),
        }
    }
}

struct S_B_Bool {
    b: bool,
}

static SCHEMA_B_BOOL: Schema = Schema {
    type_name: "S",
    fields: &[Field_Descriptor::new("b", &T_BOOL)],
};

impl Flags_Model for S_B_Bool {
    fn schema() -> &'static Schema {
        return &SCHEMA_B_BOOL;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Bool(&mut self.b),
            _ => panic!("bad field index"),
        }
    }
}

struct S_All_Bools {
    a: bool,
    b: bool,
    c: bool,
    d: bool,
    e: bool,
}

static SCHEMA_ALL_BOOLS: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor::new("a", &T_BOOL),
        Field_Descriptor::new("b", &T_B8),
        Field_Descriptor::new("c", &T_B16),
        Field_Descriptor::new("d", &T_B32),
        Field_Descriptor::new("e", &T_B64),
    ],
};

impl Flags_Model for S_All_Bools {
    fn schema() -> &'static Schema {
        return &SCHEMA_ALL_BOOLS;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Bool(&mut self.a),
            1 => return Field_Value::Bool(&mut self.b),
            2 => return Field_Value::Bool(&mut self.c),
            3 => return Field_Value::Bool(&mut self.d),
            4 => return Field_Value::Bool(&mut self.e),
            _ => panic!("bad field index"),
        }
    }
}

struct S_All_Ints {
    a: u8,
    b: i8,
    c: u16,
    d: i16,
    e: u32,
    f: i32,
    g: u64,
    i: i64,
    j: u128,
    k: i128,
}

static SCHEMA_ALL_INTS: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor::new("a", &T_U8),
        Field_Descriptor::new("b", &T_I8),
        Field_Descriptor::new("c", &T_U16),
        Field_Descriptor::new("d", &T_I16),
        Field_Descriptor::new("e", &T_U32),
        Field_Descriptor::new("f", &T_I32),
        Field_Descriptor::new("g", &T_U64),
        Field_Descriptor::new("i", &T_I64),
        Field_Descriptor::new("j", &T_U128),
        Field_Descriptor::new("k", &T_I128),
    ],
};

impl Flags_Model for S_All_Ints {
    fn schema() -> &'static Schema {
        return &SCHEMA_ALL_INTS;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::U8(&mut self.a),
            1 => return Field_Value::I8(&mut self.b),
            2 => return Field_Value::U16(&mut self.c),
            3 => return Field_Value::I16(&mut self.d),
            4 => return Field_Value::U32(&mut self.e),
            5 => return Field_Value::I32(&mut self.f),
            6 => return Field_Value::U64(&mut self.g),
            7 => return Field_Value::I64(&mut self.i),
            8 => return Field_Value::U128(&mut self.j),
            9 => return Field_Value::I128(&mut self.k),
            _ => panic!("bad field index"),
        }
    }
}

struct S_All_Floats {
    a: f16,
    b: f32,
    c: f64,
    d: f64,
    e: f64,
}

static SCHEMA_ALL_FLOATS: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor::new("a", &T_F16),
        Field_Descriptor::new("b", &T_F32),
        Field_Descriptor::new("c", &T_F64),
        Field_Descriptor::new("d", &T_F64),
        Field_Descriptor::new("e", &T_F64),
    ],
};

impl Flags_Model for S_All_Floats {
    fn schema() -> &'static Schema {
        return &SCHEMA_ALL_FLOATS;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::F16(&mut self.a),
            1 => return Field_Value::F32(&mut self.b),
            2 => return Field_Value::F64(&mut self.c),
            3 => return Field_Value::F64(&mut self.d),
            4 => return Field_Value::F64(&mut self.e),
            _ => panic!("bad field index"),
        }
    }
}

struct S_All_Enums {
    nameless: Nameless_Enum,
    named: E,
}

static SCHEMA_ALL_ENUMS: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor::new("nameless", &T_ENUM_NAMELESS),
        Field_Descriptor::new("named", &T_ENUM_E),
    ],
};

impl Flags_Model for S_All_Enums {
    fn schema() -> &'static Schema {
        return &SCHEMA_ALL_ENUMS;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => {
                return Field_Value::Enum(Enum_Access {
                    value: &mut self.nameless,
                })
            }
            1 => {
                return Field_Value::Enum(Enum_Access {
                    value: &mut self.named,
                })
            }
            _ => panic!("bad field index"),
        }
    }
}

struct S_All_Complex {
    a: complex32,
    b: complex64,
    c: complex128,
}

static SCHEMA_ALL_COMPLEX: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor::new("a", &T_COMPLEX32),
        Field_Descriptor::new("b", &T_COMPLEX64),
        Field_Descriptor::new("c", &T_COMPLEX128),
    ],
};

impl Flags_Model for S_All_Complex {
    fn schema() -> &'static Schema {
        return &SCHEMA_ALL_COMPLEX;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Complex32(&mut self.a),
            1 => return Field_Value::Complex64(&mut self.b),
            2 => return Field_Value::Complex128(&mut self.c),
            _ => panic!("bad field index"),
        }
    }
}

struct S_All_Quaternion {
    a: quaternion64,
    b: quaternion128,
    c: quaternion256,
}

static SCHEMA_ALL_QUATERNION: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor::new("a", &T_QUATERNION64),
        Field_Descriptor::new("b", &T_QUATERNION128),
        Field_Descriptor::new("c", &T_QUATERNION256),
    ],
};

impl Flags_Model for S_All_Quaternion {
    fn schema() -> &'static Schema {
        return &SCHEMA_ALL_QUATERNION;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Quaternion64(&mut self.a),
            1 => return Field_Value::Quaternion128(&mut self.b),
            2 => return Field_Value::Quaternion256(&mut self.c),
            _ => panic!("bad field index"),
        }
    }
}

struct S_All_Bit_Sets {
    a: u8,
    b: u16,
    c: u32,
    d: i8,
    e: u128,
    f: u64,
    g: u8,
    i: u8,
}

static SCHEMA_ALL_BIT_SETS: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor::new("a", &T_BS_A),
        Field_Descriptor::new("b", &T_BS_B),
        Field_Descriptor::new("c", &T_BS_C),
        Field_Descriptor::new("d", &T_BS_D),
        Field_Descriptor::new("e", &T_BS_E),
        Field_Descriptor::new("f", &T_BS_F),
        Field_Descriptor::new("g", &T_BS_G),
        Field_Descriptor::new("i", &T_BS_I),
    ],
};

impl Flags_Model for S_All_Bit_Sets {
    fn schema() -> &'static Schema {
        return &SCHEMA_ALL_BIT_SETS;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::U8(&mut self.a),
            1 => return Field_Value::U16(&mut self.b),
            2 => return Field_Value::U32(&mut self.c),
            3 => return Field_Value::I8(&mut self.d),
            4 => return Field_Value::U128(&mut self.e),
            5 => return Field_Value::U64(&mut self.f),
            6 => return Field_Value::U8(&mut self.g),
            7 => return Field_Value::U8(&mut self.i),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Bit_Set_E2 {
    a: u8,
}

static SCHEMA_BIT_SET_E2: Schema = Schema {
    type_name: "R",
    fields: &[Field_Descriptor::new("a", &T_BS_E2)],
};

impl Flags_Model for S_Bit_Set_E2 {
    fn schema() -> &'static Schema {
        return &SCHEMA_BIT_SET_E2;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::U8(&mut self.a),
            _ => panic!("bad field index"),
        }
    }
}

struct S_All_Strings {
    a: String,
    b: String,
    c: String,
    d: String,
}

static SCHEMA_ALL_STRINGS: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor::new("a", &T_STRING),
        Field_Descriptor::new("b", &T_STRING),
        Field_Descriptor::new("c", &T_STRING),
        Field_Descriptor::new("d", &T_CSTRING),
    ],
};

impl Flags_Model for S_All_Strings {
    fn schema() -> &'static Schema {
        return &SCHEMA_ALL_STRINGS;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::String(&mut self.a),
            1 => return Field_Value::String(&mut self.b),
            2 => return Field_Value::String(&mut self.c),
            3 => return Field_Value::CString(&mut self.d),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Runes {
    a: char,
    b: char,
    c: char,
}

static SCHEMA_RUNES: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor::new("a", &T_RUNE),
        Field_Descriptor::new("b", &T_RUNE),
        Field_Descriptor::new("c", &T_RUNE),
    ],
};

impl Flags_Model for S_Runes {
    fn schema() -> &'static Schema {
        return &SCHEMA_RUNES;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Rune(&mut self.a),
            1 => return Field_Value::Rune(&mut self.b),
            2 => return Field_Value::Rune(&mut self.c),
            _ => panic!("bad field index"),
        }
    }
}

struct S_No_Value {
    a: char,
}

static SCHEMA_NO_VALUE: Schema = Schema {
    type_name: "S",
    fields: &[Field_Descriptor::new("a", &T_RUNE)],
};

impl Flags_Model for S_No_Value {
    fn schema() -> &'static Schema {
        return &SCHEMA_NO_VALUE;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Rune(&mut self.a),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Overflow_U8 {
    a: u8,
}

static SCHEMA_OVERFLOW_U8: Schema = Schema {
    type_name: "S",
    fields: &[Field_Descriptor::new("a", &T_U8)],
};

impl Flags_Model for S_Overflow_U8 {
    fn schema() -> &'static Schema {
        return &SCHEMA_OVERFLOW_U8;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::U8(&mut self.a),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Underflow_I8 {
    a: i8,
}

static SCHEMA_UNDERFLOW_I8: Schema = Schema {
    type_name: "S",
    fields: &[Field_Descriptor::new("a", &T_I8)],
};

impl Flags_Model for S_Underflow_I8 {
    fn schema() -> &'static Schema {
        return &SCHEMA_UNDERFLOW_I8;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::I8(&mut self.a),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Arrays {
    a: Vec<String>,
    b: Vec<i64>,
}

static SCHEMA_ARRAYS: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor::new("a", &T_ARR_STRING),
        Field_Descriptor::new("b", &T_ARR_INT),
    ],
};

impl Flags_Model for S_Arrays {
    fn schema() -> &'static Schema {
        return &SCHEMA_ARRAYS;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => {
                return Field_Value::Array(Array_Access::String(&mut self.a));
            }
            1 => {
                return Field_Value::Array(Array_Access::I64(&mut self.b));
            }
            _ => panic!("bad field index"),
        }
    }
}

struct S_Varargs {
    overflow: Vec<String>,
}

static SCHEMA_VARARGS: Schema = Schema {
    type_name: "S",
    fields: &[Field_Descriptor::new("overflow", &T_ARR_STRING)],
};

impl Flags_Model for S_Varargs {
    fn schema() -> &'static Schema {
        return &SCHEMA_VARARGS;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => {
                return Field_Value::Array(Array_Access::String(&mut self.overflow));
            }
            _ => panic!("bad field index"),
        }
    }
}

struct S_Mixed_Varargs {
    input: String,
    overflow: Vec<String>,
}

static SCHEMA_MIXED_VARARGS: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor {
            pos: Some(0),
            ..Field_Descriptor::new("input", &T_STRING)
        },
        Field_Descriptor::new("overflow", &T_ARR_STRING),
    ],
};

impl Flags_Model for S_Mixed_Varargs {
    fn schema() -> &'static Schema {
        return &SCHEMA_MIXED_VARARGS;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::String(&mut self.input),
            1 => {
                return Field_Value::Array(Array_Access::String(&mut self.overflow));
            }
            _ => panic!("bad field index"),
        }
    }
}

struct S_Maps {
    a: BTreeMap<String, String>,
    b: BTreeMap<String, i64>,
}

static SCHEMA_MAPS: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor::new("a", &T_MAP_STRING_STRING),
        Field_Descriptor::new("b", &T_MAP_STRING_INT),
    ],
};

impl Flags_Model for S_Maps {
    fn schema() -> &'static Schema {
        return &SCHEMA_MAPS;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => {
                return Field_Value::Map(Map_Access::String(&mut self.a));
            }
            1 => {
                return Field_Value::Map(Map_Access::I64(&mut self.b));
            }
            _ => panic!("bad field index"),
        }
    }
}

struct S_Invalid_Map_Syntax {
    a: BTreeMap<String, String>,
}

static SCHEMA_INVALID_MAP_SYNTAX: Schema = Schema {
    type_name: "S",
    fields: &[Field_Descriptor::new("a", &T_MAP_STRING_STRING)],
};

impl Flags_Model for S_Invalid_Map_Syntax {
    fn schema() -> &'static Schema {
        return &SCHEMA_INVALID_MAP_SYNTAX;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => {
                return Field_Value::Map(Map_Access::String(&mut self.a));
            }
            _ => panic!("bad field index"),
        }
    }
}

struct S_Underline {
    a_b: i64,
}

static SCHEMA_UNDERLINE: Schema = Schema {
    type_name: "S",
    fields: &[Field_Descriptor::new("a_b", &T_INT)],
};

impl Flags_Model for S_Underline {
    fn schema() -> &'static Schema {
        return &SCHEMA_UNDERLINE;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Int(&mut self.a_b),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Tags_Pos {
    b: i64,
    a: i64,
}

static SCHEMA_TAGS_POS: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor {
            pos: Some(1),
            ..Field_Descriptor::new("b", &T_INT)
        },
        Field_Descriptor {
            pos: Some(0),
            ..Field_Descriptor::new("a", &T_INT)
        },
    ],
};

impl Flags_Model for S_Tags_Pos {
    fn schema() -> &'static Schema {
        return &SCHEMA_TAGS_POS;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Int(&mut self.b),
            1 => return Field_Value::Int(&mut self.a),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Tags_Name {
    a: i64,
    b: i64,
}

static SCHEMA_TAGS_NAME: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor {
            name: Some("alice"),
            ..Field_Descriptor::new("a", &T_INT)
        },
        Field_Descriptor {
            name: Some("bill"),
            ..Field_Descriptor::new("b", &T_INT)
        },
    ],
};

impl Flags_Model for S_Tags_Name {
    fn schema() -> &'static Schema {
        return &SCHEMA_TAGS_NAME;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Int(&mut self.a),
            1 => return Field_Value::Int(&mut self.b),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Tags_Required {
    a: i64,
    b: i64,
}

static SCHEMA_TAGS_REQUIRED: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor::new("a", &T_INT),
        Field_Descriptor {
            required: Some(""),
            ..Field_Descriptor::new("b", &T_INT)
        },
    ],
};

impl Flags_Model for S_Tags_Required {
    fn schema() -> &'static Schema {
        return &SCHEMA_TAGS_REQUIRED;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Int(&mut self.a),
            1 => return Field_Value::Int(&mut self.b),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Tags_Required_Pos {
    a: i64,
    b: i64,
}

static SCHEMA_TAGS_REQUIRED_POS: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor {
            pos: Some(0),
            required: Some(""),
            ..Field_Descriptor::new("a", &T_INT)
        },
        Field_Descriptor {
            pos: Some(1),
            ..Field_Descriptor::new("b", &T_INT)
        },
    ],
};

impl Flags_Model for S_Tags_Required_Pos {
    fn schema() -> &'static Schema {
        return &SCHEMA_TAGS_REQUIRED_POS;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Int(&mut self.a),
            1 => return Field_Value::Int(&mut self.b),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Tags_Required_Limit_Min {
    n: Vec<i64>,
}

static SCHEMA_TAGS_REQUIRED_LIMIT_MIN: Schema = Schema {
    type_name: "S",
    fields: &[Field_Descriptor {
        required: Some("3"),
        ..Field_Descriptor::new("n", &T_ARR_INT)
    }],
};

impl Flags_Model for S_Tags_Required_Limit_Min {
    fn schema() -> &'static Schema {
        return &SCHEMA_TAGS_REQUIRED_LIMIT_MIN;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => {
                return Field_Value::Array(Array_Access::I64(&mut self.n));
            }
            _ => panic!("bad field index"),
        }
    }
}

struct S_Tags_Required_Limit_Min_Max {
    n: Vec<i64>,
}

static SCHEMA_TAGS_REQUIRED_LIMIT_MIN_MAX: Schema = Schema {
    type_name: "S",
    fields: &[Field_Descriptor {
        required: Some("2<4"),
        ..Field_Descriptor::new("n", &T_ARR_INT)
    }],
};

impl Flags_Model for S_Tags_Required_Limit_Min_Max {
    fn schema() -> &'static Schema {
        return &SCHEMA_TAGS_REQUIRED_LIMIT_MIN_MAX;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => {
                return Field_Value::Array(Array_Access::I64(&mut self.n));
            }
            _ => panic!("bad field index"),
        }
    }
}

struct S_Tags_Required_Limit_Max {
    n: Vec<i64>,
}

static SCHEMA_TAGS_REQUIRED_LIMIT_MAX: Schema = Schema {
    type_name: "S",
    fields: &[Field_Descriptor {
        required: Some("<4"),
        ..Field_Descriptor::new("n", &T_ARR_INT)
    }],
};

impl Flags_Model for S_Tags_Required_Limit_Max {
    fn schema() -> &'static Schema {
        return &SCHEMA_TAGS_REQUIRED_LIMIT_MAX;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => {
                return Field_Value::Array(Array_Access::I64(&mut self.n));
            }
            _ => panic!("bad field index"),
        }
    }
}

struct S_Tags_Pos_Out_Of_Order {
    a: i64,
    overflow: Vec<i64>,
}

static SCHEMA_TAGS_POS_OUT_OF_ORDER: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor {
            pos: Some(2),
            ..Field_Descriptor::new("a", &T_INT)
        },
        Field_Descriptor::new("overflow", &T_ARR_INT),
    ],
};

impl Flags_Model for S_Tags_Pos_Out_Of_Order {
    fn schema() -> &'static Schema {
        return &SCHEMA_TAGS_POS_OUT_OF_ORDER;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Int(&mut self.a),
            1 => {
                return Field_Value::Array(Array_Access::I64(&mut self.overflow));
            }
            _ => panic!("bad field index"),
        }
    }
}

struct S_Missing_Flag {
    a: i64,
}

static SCHEMA_MISSING_FLAG: Schema = Schema {
    type_name: "S",
    fields: &[Field_Descriptor::new("a", &T_INT)],
};

impl Flags_Model for S_Missing_Flag {
    fn schema() -> &'static Schema {
        return &SCHEMA_MISSING_FLAG;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Int(&mut self.a),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Alt_Syntax {
    a: i64,
}

static SCHEMA_ALT_SYNTAX: Schema = Schema {
    type_name: "S",
    fields: &[Field_Descriptor::new("a", &T_INT)],
};

impl Flags_Model for S_Alt_Syntax {
    fn schema() -> &'static Schema {
        return &SCHEMA_ALT_SYNTAX;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Int(&mut self.a),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Strict {
    b: i64,
    c: i64,
}

static SCHEMA_STRICT: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor::new("b", &T_INT),
        Field_Descriptor::new("c", &T_INT),
    ],
};

impl Flags_Model for S_Strict {
    fn schema() -> &'static Schema {
        return &SCHEMA_STRICT;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Int(&mut self.b),
            1 => return Field_Value::Int(&mut self.c),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Non_Strict {
    a: i64,
    b: i64,
}

static SCHEMA_NON_STRICT: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor::new("a", &T_INT),
        Field_Descriptor::new("b", &T_INT),
    ],
};

impl Flags_Model for S_Non_Strict {
    fn schema() -> &'static Schema {
        return &SCHEMA_NON_STRICT;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Int(&mut self.a),
            1 => return Field_Value::Int(&mut self.b),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Map_Overwrite {
    m: BTreeMap<String, i64>,
}

static SCHEMA_MAP_OVERWRITE: Schema = Schema {
    type_name: "S",
    fields: &[Field_Descriptor::new("m", &T_MAP_STRING_INT)],
};

impl Flags_Model for S_Map_Overwrite {
    fn schema() -> &'static Schema {
        return &SCHEMA_MAP_OVERWRITE;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => {
                return Field_Value::Map(Map_Access::I64(&mut self.m));
            }
            _ => panic!("bad field index"),
        }
    }
}

struct S_Maps_Of_Arrays {
    m: BTreeMap<String, Vec<i64>>,
}

static SCHEMA_MAPS_OF_ARRAYS: Schema = Schema {
    type_name: "S",
    fields: &[Field_Descriptor::new("m", &T_MAP_STRING_ARR_INT)],
};

impl Flags_Model for S_Maps_Of_Arrays {
    fn schema() -> &'static Schema {
        return &SCHEMA_MAPS_OF_ARRAYS;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => {
                return Field_Value::Map(Map_Access::Array_I64(&mut self.m));
            }
            _ => panic!("bad field index"),
        }
    }
}

struct S_Empty {}

static SCHEMA_EMPTY: Schema = Schema {
    type_name: "S",
    fields: &[],
};

impl Flags_Model for S_Empty {
    fn schema() -> &'static Schema {
        return &SCHEMA_EMPTY;
    }

    fn field_value(&mut self, _index: usize) -> Field_Value<'_> {
        panic!("empty model has no fields");
    }
}

struct S_Pos_Nonoverlap {
    a: i64,
    b: i64,
}

static SCHEMA_POS_NONOVERLAP: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor {
            pos: Some(0),
            ..Field_Descriptor::new("a", &T_INT)
        },
        Field_Descriptor {
            pos: Some(1),
            ..Field_Descriptor::new("b", &T_INT)
        },
    ],
};

impl Flags_Model for S_Pos_Nonoverlap {
    fn schema() -> &'static Schema {
        return &SCHEMA_POS_NONOVERLAP;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Int(&mut self.a),
            1 => return Field_Value::Int(&mut self.b),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Pos_Many_Args {
    overflow: Vec<i64>,
    a: i64,
    b: i64,
    c: i64,
    d: i64,
}

static SCHEMA_POS_MANY_ARGS: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor::new("overflow", &T_ARR_INT),
        Field_Descriptor {
            pos: Some(0),
            required: Some(""),
            ..Field_Descriptor::new("a", &T_INT)
        },
        Field_Descriptor {
            pos: Some(64),
            required: Some(""),
            ..Field_Descriptor::new("b", &T_INT)
        },
        Field_Descriptor {
            pos: Some(66),
            required: Some(""),
            ..Field_Descriptor::new("c", &T_INT)
        },
        Field_Descriptor {
            pos: Some(129),
            required: Some(""),
            ..Field_Descriptor::new("d", &T_INT)
        },
    ],
};

impl Flags_Model for S_Pos_Many_Args {
    fn schema() -> &'static Schema {
        return &SCHEMA_POS_MANY_ARGS;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => {
                return Field_Value::Array(Array_Access::I64(&mut self.overflow));
            }
            1 => return Field_Value::Int(&mut self.a),
            2 => return Field_Value::Int(&mut self.b),
            3 => return Field_Value::Int(&mut self.c),
            4 => return Field_Value::Int(&mut self.d),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Unix_Rejects {
    a: String,
    output: String,
}

static SCHEMA_UNIX_REJECTS: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor::new("a", &T_STRING),
        Field_Descriptor::new("output", &T_STRING),
    ],
};

impl Flags_Model for S_Unix_Rejects {
    fn schema() -> &'static Schema {
        return &SCHEMA_UNIX_REJECTS;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::String(&mut self.a),
            1 => return Field_Value::String(&mut self.output),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Unix_Short {
    output: String,
    verbose: bool,
}

static SCHEMA_UNIX_SHORT: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor {
            short: Some("o"),
            ..Field_Descriptor::new("output", &T_STRING)
        },
        Field_Descriptor {
            short: Some("v"),
            ..Field_Descriptor::new("verbose", &T_BOOL)
        },
    ],
};

impl Flags_Model for S_Unix_Short {
    fn schema() -> &'static Schema {
        return &SCHEMA_UNIX_SHORT;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::String(&mut self.output),
            1 => return Field_Value::Bool(&mut self.verbose),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Unix_Short_Unicode {
    accent: bool,
    output: String,
}

static SCHEMA_UNIX_SHORT_UNICODE: Schema = Schema {
    type_name: "U",
    fields: &[
        Field_Descriptor {
            short: Some("é"),
            ..Field_Descriptor::new("accent", &T_BOOL)
        },
        Field_Descriptor {
            short: Some("ø"),
            ..Field_Descriptor::new("output", &T_STRING)
        },
    ],
};

impl Flags_Model for S_Unix_Short_Unicode {
    fn schema() -> &'static Schema {
        return &SCHEMA_UNIX_SHORT_UNICODE;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Bool(&mut self.accent),
            1 => return Field_Value::String(&mut self.output),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Unix_Short_Bundle {
    alpha: bool,
    beta: bool,
    charlie: bool,
    output: String,
}

static SCHEMA_UNIX_SHORT_BUNDLE: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor {
            short: Some("a"),
            ..Field_Descriptor::new("alpha", &T_BOOL)
        },
        Field_Descriptor {
            short: Some("b"),
            ..Field_Descriptor::new("beta", &T_BOOL)
        },
        Field_Descriptor {
            short: Some("c"),
            ..Field_Descriptor::new("charlie", &T_BOOL)
        },
        Field_Descriptor {
            short: Some("o"),
            ..Field_Descriptor::new("output", &T_STRING)
        },
    ],
};

impl Flags_Model for S_Unix_Short_Bundle {
    fn schema() -> &'static Schema {
        return &SCHEMA_UNIX_SHORT_BUNDLE;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Bool(&mut self.alpha),
            1 => return Field_Value::Bool(&mut self.beta),
            2 => return Field_Value::Bool(&mut self.charlie),
            3 => return Field_Value::String(&mut self.output),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Unix_Manifold {
    a: Vec<i64>,
}

static SCHEMA_UNIX_MANIFOLD: Schema = Schema {
    type_name: "S",
    fields: &[Field_Descriptor {
        manifold: Some(""),
        ..Field_Descriptor::new("a", &T_ARR_INT)
    }],
};

impl Flags_Model for S_Unix_Manifold {
    fn schema() -> &'static Schema {
        return &SCHEMA_UNIX_MANIFOLD;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => {
                return Field_Value::Array(Array_Access::I64(&mut self.a));
            }
            _ => panic!("bad field index"),
        }
    }
}

struct S_Unix_Manifold_Limited {
    a: Vec<i64>,
    b: i64,
}

static SCHEMA_UNIX_MANIFOLD_LIMITED: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor {
            manifold: Some("2"),
            ..Field_Descriptor::new("a", &T_ARR_INT)
        },
        Field_Descriptor::new("b", &T_INT),
    ],
};

impl Flags_Model for S_Unix_Manifold_Limited {
    fn schema() -> &'static Schema {
        return &SCHEMA_UNIX_MANIFOLD_LIMITED;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => {
                return Field_Value::Array(Array_Access::I64(&mut self.a));
            }
            1 => return Field_Value::Int(&mut self.b),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Unix_Two_Manifold_Limited {
    a: Vec<i64>,
    b: Vec<i64>,
    c: i64,
}

static SCHEMA_UNIX_TWO_MANIFOLD_LIMITED: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor {
            manifold: Some("2"),
            ..Field_Descriptor::new("a", &T_ARR_INT)
        },
        Field_Descriptor {
            manifold: Some("2"),
            ..Field_Descriptor::new("b", &T_ARR_INT)
        },
        Field_Descriptor::new("c", &T_INT),
    ],
};

impl Flags_Model for S_Unix_Two_Manifold_Limited {
    fn schema() -> &'static Schema {
        return &SCHEMA_UNIX_TWO_MANIFOLD_LIMITED;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => {
                return Field_Value::Array(Array_Access::I64(&mut self.a));
            }
            1 => {
                return Field_Value::Array(Array_Access::I64(&mut self.b));
            }
            2 => return Field_Value::Int(&mut self.c),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Unix_Two_Manifold_String {
    a: Vec<String>,
    b: Vec<String>,
    c: i64,
}

static SCHEMA_UNIX_TWO_MANIFOLD_STRING: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor {
            manifold: Some(""),
            ..Field_Descriptor::new("a", &T_ARR_STRING)
        },
        Field_Descriptor {
            manifold: Some(""),
            ..Field_Descriptor::new("b", &T_ARR_STRING)
        },
        Field_Descriptor::new("c", &T_INT),
    ],
};

impl Flags_Model for S_Unix_Two_Manifold_String {
    fn schema() -> &'static Schema {
        return &SCHEMA_UNIX_TWO_MANIFOLD_STRING;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => {
                return Field_Value::Array(Array_Access::String(&mut self.a));
            }
            1 => {
                return Field_Value::Array(Array_Access::String(&mut self.b));
            }
            2 => return Field_Value::Int(&mut self.c),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Unix_Two_Manifold_Int {
    a: Vec<i64>,
    b: Vec<i64>,
    c: i64,
}

static SCHEMA_UNIX_TWO_MANIFOLD_INT: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor {
            manifold: Some(""),
            ..Field_Descriptor::new("a", &T_ARR_INT)
        },
        Field_Descriptor {
            manifold: Some(""),
            ..Field_Descriptor::new("b", &T_ARR_INT)
        },
        Field_Descriptor::new("c", &T_INT),
    ],
};

impl Flags_Model for S_Unix_Two_Manifold_Int {
    fn schema() -> &'static Schema {
        return &SCHEMA_UNIX_TWO_MANIFOLD_INT;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => {
                return Field_Value::Array(Array_Access::I64(&mut self.a));
            }
            1 => {
                return Field_Value::Array(Array_Access::I64(&mut self.b));
            }
            2 => return Field_Value::Int(&mut self.c),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Unix_Positional {
    a: i64,
    b: i64,
}

static SCHEMA_UNIX_POSITIONAL: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor {
            pos: Some(1),
            ..Field_Descriptor::new("a", &T_INT)
        },
        Field_Descriptor {
            pos: Some(0),
            ..Field_Descriptor::new("b", &T_INT)
        },
    ],
};

impl Flags_Model for S_Unix_Positional {
    fn schema() -> &'static Schema {
        return &SCHEMA_UNIX_POSITIONAL;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Int(&mut self.a),
            1 => return Field_Value::Int(&mut self.b),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Unix_Lone_Dash {
    first: String,
    second: String,
    output: String,
}

static SCHEMA_UNIX_LONE_DASH: Schema = Schema {
    type_name: "Options",
    fields: &[
        Field_Descriptor {
            pos: Some(0),
            ..Field_Descriptor::new("first", &T_STRING)
        },
        Field_Descriptor {
            pos: Some(1),
            ..Field_Descriptor::new("second", &T_STRING)
        },
        Field_Descriptor {
            short: Some("o"),
            ..Field_Descriptor::new("output", &T_STRING)
        },
    ],
};

impl Flags_Model for S_Unix_Lone_Dash {
    fn schema() -> &'static Schema {
        return &SCHEMA_UNIX_LONE_DASH;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::String(&mut self.first),
            1 => return Field_Value::String(&mut self.second),
            2 => return Field_Value::String(&mut self.output),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Unix_Positional_Manifold {
    overflow: Vec<i64>,
    v: Vec<i64>,
}

static SCHEMA_UNIX_POSITIONAL_MANIFOLD: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor::new("overflow", &T_ARR_INT),
        Field_Descriptor {
            manifold: Some(""),
            ..Field_Descriptor::new("v", &T_ARR_INT)
        },
    ],
};

impl Flags_Model for S_Unix_Positional_Manifold {
    fn schema() -> &'static Schema {
        return &SCHEMA_UNIX_POSITIONAL_MANIFOLD;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => {
                return Field_Value::Array(Array_Access::I64(&mut self.overflow));
            }
            1 => {
                return Field_Value::Array(Array_Access::I64(&mut self.v));
            }
            _ => panic!("bad field index"),
        }
    }
}

struct S_Unix_Double_Dash {
    overflow: Vec<String>,
    i: i64,
}

static SCHEMA_UNIX_DOUBLE_DASH: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor::new("overflow", &T_ARR_STRING),
        Field_Descriptor::new("i", &T_INT),
    ],
};

impl Flags_Model for S_Unix_Double_Dash {
    fn schema() -> &'static Schema {
        return &SCHEMA_UNIX_DOUBLE_DASH;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => {
                return Field_Value::Array(Array_Access::String(&mut self.overflow));
            }
            1 => return Field_Value::Int(&mut self.i),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Unix_No_Value {
    i: i64,
}

static SCHEMA_UNIX_NO_VALUE: Schema = Schema {
    type_name: "S",
    fields: &[Field_Descriptor::new("i", &T_INT)],
};

impl Flags_Model for S_Unix_No_Value {
    fn schema() -> &'static Schema {
        return &SCHEMA_UNIX_NO_VALUE;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Int(&mut self.i),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Dynamic_Cstrings {
    overflow: Vec<String>,
}

static SCHEMA_DYNAMIC_CSTRINGS: Schema = Schema {
    type_name: "S",
    fields: &[Field_Descriptor::new("overflow", &T_ARR_CSTRING)],
};

impl Flags_Model for S_Dynamic_Cstrings {
    fn schema() -> &'static Schema {
        return &SCHEMA_DYNAMIC_CSTRINGS;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => {
                return Field_Value::Array(Array_Access::String(&mut self.overflow));
            }
            _ => panic!("bad field index"),
        }
    }
}

struct S_Map_Cstrings {
    m: BTreeMap<String, String>,
}

static SCHEMA_MAP_CSTRINGS: Schema = Schema {
    type_name: "S",
    fields: &[Field_Descriptor::new("m", &T_MAP_CSTRING_CSTRING)],
};

impl Flags_Model for S_Map_Cstrings {
    fn schema() -> &'static Schema {
        return &SCHEMA_MAP_CSTRINGS;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => {
                return Field_Value::Map(Map_Access::String(&mut self.m));
            }
            _ => panic!("bad field index"),
        }
    }
}

struct S_Os_Handle_W {
    outf: Option<File>,
}

static SCHEMA_OS_HANDLE_W: Schema = Schema {
    type_name: "W",
    fields: &[Field_Descriptor {
        file: Some("cw"),
        ..Field_Descriptor::new("outf", &T_FILE)
    }],
};

impl Flags_Model for S_Os_Handle_W {
    fn schema() -> &'static Schema {
        return &SCHEMA_OS_HANDLE_W;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::File(&mut self.outf),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Os_Handle_R {
    inf: Option<File>,
}

static SCHEMA_OS_HANDLE_R: Schema = Schema {
    type_name: "R",
    fields: &[Field_Descriptor {
        file: Some("r"),
        ..Field_Descriptor::new("inf", &T_FILE)
    }],
};

impl Flags_Model for S_Os_Handle_R {
    fn schema() -> &'static Schema {
        return &SCHEMA_OS_HANDLE_R;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::File(&mut self.inf),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Distinct_Types {
    base_i: i64,
    unmodified_i: i64,
}

static SCHEMA_DISTINCT_TYPES: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor {
            indistinct: true,
            ..Field_Descriptor::new("base_i", &T_DISTINCT_I)
        },
        Field_Descriptor::new("unmodified_i", &T_DISTINCT_I),
    ],
};

impl Flags_Model for S_Distinct_Types {
    fn schema() -> &'static Schema {
        return &SCHEMA_DISTINCT_TYPES;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Int(&mut self.base_i),
            1 => return Field_Value::Int(&mut self.unmodified_i),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Datetime {
    t: DateTime,
}

static SCHEMA_DATETIME: Schema = Schema {
    type_name: "W",
    fields: &[Field_Descriptor::new("t", &T_DATETIME)],
};

impl Flags_Model for S_Datetime {
    fn schema() -> &'static Schema {
        return &SCHEMA_DATETIME;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::DateTime(&mut self.t),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Net {
    addr: Host_Or_Endpoint,
}

static SCHEMA_NET: Schema = Schema {
    type_name: "W",
    fields: &[Field_Descriptor::new("addr", &T_HOST_OR_ENDPOINT)],
};

impl Flags_Model for S_Net {
    fn schema() -> &'static Schema {
        return &SCHEMA_NET;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Host_Or_Endpoint(&mut self.addr),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Custom_Setter {
    a: Custom_Data,
    b: bool,
}

static SCHEMA_CUSTOM_SETTER: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor::new("a", &T_CUSTOM_DATA),
        Field_Descriptor {
            indistinct: true,
            ..Field_Descriptor::new("b", &T_DISTINCT_CUSTOM_BOOL)
        },
    ],
};

impl Flags_Model for S_Custom_Setter {
    fn schema() -> &'static Schema {
        return &SCHEMA_CUSTOM_SETTER;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => {
                return Field_Value::Custom(Custom_Access {
                    data: &mut self.a,
                    type_name: "Custom_Data",
                })
            }
            1 => return Field_Value::Bool(&mut self.b),
            _ => panic!("bad field index"),
        }
    }
}

struct S_Usage_Colon {
    required_number: i64,
    number: i64,
    name: String,
    c: u8,
    greek: Custom_Enum,
    array: Vec<char>,
    map_type: BTreeMap<String, u8>,
    gadgets: Vec<String>,
    widgets: Vec<String>,
    foos: Vec<String>,
    bars: Vec<String>,
    bots: Vec<String>,
    debug: bool,
    verbose: bool,
    overflow: Vec<String>,
}

static SCHEMA_USAGE_COLON: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor {
            pos: Some(0),
            required: Some(""),
            usage: Some("some number"),
            ..Field_Descriptor::new("required_number", &T_INT)
        },
        Field_Descriptor {
            pos: Some(1),
            usage: Some("some other number"),
            ..Field_Descriptor::new("number", &T_INT)
        },
        Field_Descriptor {
            pos: Some(2),
            usage: Some("\n\tMulti-line documentation\n\t\tgets formatted\nvery nicely.\n\n"),
            ..Field_Descriptor::new("name", &T_STRING)
        },
        Field_Descriptor {
            name: Some("count"),
            ..Field_Descriptor::new("c", &T_U8)
        },
        Field_Descriptor::new("greek", &T_ENUM_CUSTOM),
        Field_Descriptor::new("array", &T_ARR_RUNE),
        Field_Descriptor::new("map_type", &T_MAP_CSTRING_U8),
        Field_Descriptor {
            required: Some("1"),
            ..Field_Descriptor::new("gadgets", &T_ARR_STRING)
        },
        Field_Descriptor {
            required: Some("<3"),
            ..Field_Descriptor::new("widgets", &T_ARR_STRING)
        },
        Field_Descriptor {
            required: Some("2<4"),
            ..Field_Descriptor::new("foos", &T_ARR_STRING)
        },
        Field_Descriptor {
            required: Some("3<4"),
            ..Field_Descriptor::new("bars", &T_ARR_STRING)
        },
        Field_Descriptor {
            required: Some(""),
            ..Field_Descriptor::new("bots", &T_ARR_STRING)
        },
        Field_Descriptor {
            hidden: true,
            usage: Some("print debug info"),
            ..Field_Descriptor::new("debug", &T_BOOL)
        },
        Field_Descriptor::new("verbose", &T_BOOL),
        Field_Descriptor::new("overflow", &T_ARR_STRING),
    ],
};

impl Flags_Model for S_Usage_Colon {
    fn schema() -> &'static Schema {
        return &SCHEMA_USAGE_COLON;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Int(&mut self.required_number),
            1 => return Field_Value::Int(&mut self.number),
            2 => return Field_Value::String(&mut self.name),
            3 => return Field_Value::U8(&mut self.c),
            4 => {
                return Field_Value::Enum(Enum_Access {
                    value: &mut self.greek,
                })
            }
            5 => {
                return Field_Value::Array(Array_Access::Rune(&mut self.array));
            }
            6 => {
                return Field_Value::Map(Map_Access::U8(&mut self.map_type));
            }
            7 => {
                return Field_Value::Array(Array_Access::String(&mut self.gadgets));
            }
            8 => {
                return Field_Value::Array(Array_Access::String(&mut self.widgets));
            }
            9 => {
                return Field_Value::Array(Array_Access::String(&mut self.foos));
            }
            10 => {
                return Field_Value::Array(Array_Access::String(&mut self.bars));
            }
            11 => {
                return Field_Value::Array(Array_Access::String(&mut self.bots));
            }
            12 => return Field_Value::Bool(&mut self.debug),
            13 => return Field_Value::Bool(&mut self.verbose),
            14 => {
                return Field_Value::Array(Array_Access::String(&mut self.overflow));
            }
            _ => panic!("bad field index"),
        }
    }
}

struct S_Usage_Unix {
    required_number: i64,
    number: i64,
    name: String,
    c: u8,
    greek: Custom_Enum,
    array: Vec<char>,
    manifold_flag: Vec<i64>,
    gadgets: Vec<String>,
    widgets: Vec<String>,
    foos: Vec<String>,
    bars: Vec<String>,
    bots: Vec<String>,
    debug: bool,
    verbose: bool,
    overflow: Vec<String>,
}

static SCHEMA_USAGE_UNIX: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor {
            pos: Some(0),
            required: Some(""),
            usage: Some("some number"),
            ..Field_Descriptor::new("required_number", &T_INT)
        },
        Field_Descriptor {
            pos: Some(1),
            usage: Some("some other number"),
            ..Field_Descriptor::new("number", &T_INT)
        },
        Field_Descriptor {
            pos: Some(2),
            usage: Some("\n\tMulti-line documentation\n\t\tgets formatted\nvery nicely.\n\n"),
            ..Field_Descriptor::new("name", &T_STRING)
        },
        Field_Descriptor {
            name: Some("count"),
            short: Some("c"),
            ..Field_Descriptor::new("c", &T_U8)
        },
        Field_Descriptor::new("greek", &T_ENUM_CUSTOM),
        Field_Descriptor::new("array", &T_ARR_RUNE),
        Field_Descriptor {
            manifold: Some(""),
            required: Some("2"),
            ..Field_Descriptor::new("manifold_flag", &T_ARR_INT)
        },
        Field_Descriptor {
            required: Some("1"),
            ..Field_Descriptor::new("gadgets", &T_ARR_STRING)
        },
        Field_Descriptor {
            required: Some("<3"),
            ..Field_Descriptor::new("widgets", &T_ARR_STRING)
        },
        Field_Descriptor {
            required: Some("2<4"),
            ..Field_Descriptor::new("foos", &T_ARR_STRING)
        },
        Field_Descriptor {
            required: Some("3<4"),
            ..Field_Descriptor::new("bars", &T_ARR_STRING)
        },
        Field_Descriptor {
            required: Some(""),
            ..Field_Descriptor::new("bots", &T_ARR_STRING)
        },
        Field_Descriptor {
            hidden: true,
            usage: Some("print debug info"),
            ..Field_Descriptor::new("debug", &T_BOOL)
        },
        Field_Descriptor {
            short: Some("v"),
            ..Field_Descriptor::new("verbose", &T_BOOL)
        },
        Field_Descriptor::new("overflow", &T_ARR_STRING),
    ],
};

impl Flags_Model for S_Usage_Unix {
    fn schema() -> &'static Schema {
        return &SCHEMA_USAGE_UNIX;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Int(&mut self.required_number),
            1 => return Field_Value::Int(&mut self.number),
            2 => return Field_Value::String(&mut self.name),
            3 => return Field_Value::U8(&mut self.c),
            4 => {
                return Field_Value::Enum(Enum_Access {
                    value: &mut self.greek,
                })
            }
            5 => {
                return Field_Value::Array(Array_Access::Rune(&mut self.array));
            }
            6 => {
                return Field_Value::Array(Array_Access::I64(&mut self.manifold_flag));
            }
            7 => {
                return Field_Value::Array(Array_Access::String(&mut self.gadgets));
            }
            8 => {
                return Field_Value::Array(Array_Access::String(&mut self.widgets));
            }
            9 => {
                return Field_Value::Array(Array_Access::String(&mut self.foos));
            }
            10 => {
                return Field_Value::Array(Array_Access::String(&mut self.bars));
            }
            11 => {
                return Field_Value::Array(Array_Access::String(&mut self.bots));
            }
            12 => return Field_Value::Bool(&mut self.debug),
            13 => return Field_Value::Bool(&mut self.verbose),
            14 => {
                return Field_Value::Array(Array_Access::String(&mut self.overflow));
            }
            _ => panic!("bad field index"),
        }
    }
}

struct S_Usage_Color {
    count: i64,
    overflow: Vec<String>,
}

static SCHEMA_USAGE_COLOR: Schema = Schema {
    type_name: "S",
    fields: &[
        Field_Descriptor {
            required: Some(""),
            usage: Some("Number of items."),
            ..Field_Descriptor::new("count", &T_INT)
        },
        Field_Descriptor::new("overflow", &T_ARR_STRING),
    ],
};

impl Flags_Model for S_Usage_Color {
    fn schema() -> &'static Schema {
        return &SCHEMA_USAGE_COLOR;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Int(&mut self.count),
            1 => {
                return Field_Value::Array(Array_Access::String(&mut self.overflow));
            }
            _ => panic!("bad field index"),
        }
    }
}

struct S_Color_Tag {
    color: Color_Mode,
}

static SCHEMA_COLOR_TAG: Schema = Schema {
    type_name: "S",
    fields: &[Field_Descriptor {
        color: true,
        ..Field_Descriptor::new("color", &T_COLOR_MODE)
    }],
};

impl Flags_Model for S_Color_Tag {
    fn schema() -> &'static Schema {
        return &SCHEMA_COLOR_TAG;
    }

    fn field_value(&mut self, index: usize) -> Field_Value<'_> {
        match index {
            0 => return Field_Value::Color_Mode(&mut self.color),
            _ => panic!("bad field index"),
        }
    }
}

// --- tests ---

#[test]
fn test_no_args() {
    let mut s = S_A_String { a: String::new() };
    let args: Vec<String> = Vec::new();
    let result = parse(&mut s, &args);
    expect_ok(result, "test_no_args");
    return;
}

#[test]
fn test_two_flags() {
    let mut s = S_Two_Flags {
        i: String::new(),
        o: String::new(),
    };
    let args = args_from(&["-i:hellope", "-o:world"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_two_flags");
    assert!(s.i == "hellope", "s.i: got {:?}, want hellope", s.i);
    assert!(s.o == "world", "s.o: got {:?}, want world", s.o);
    return;
}

#[test]
fn test_extra_arg() {
    let mut s = S_A_String { a: String::new() };
    let args = args_from(&["-a:hellope", "world"]);
    let result = parse(&mut s, &args);
    expect_parse_error(
        result,
        Parse_Error_Reason::Extra_Positional,
        "test_extra_arg",
    );
    return;
}

#[test]
fn test_assignment_oddities() {
    let mut s = S_Assignment { s: String::new() };
    let args1 = args_from(&["-s:="]);
    let result1 = parse(&mut s, &args1);
    expect_ok(result1, "test_assignment_oddities :=");
    assert!(s.s == "=", "s.s: got {:?}, want =", s.s);

    let args2 = args_from(&["-s=:"]);
    let result2 = parse(&mut s, &args2);
    expect_ok(result2, "test_assignment_oddities =:");
    assert!(s.s == ":", "s.s: got {:?}, want :", s.s);

    let args3 = args_from(&["-"]);
    let result3 = parse(&mut s, &args3);
    expect_parse_error(
        result3,
        Parse_Error_Reason::No_Flag,
        "test_assignment_oddities -",
    );
    return;
}

#[test]
fn test_string_into_int() {
    let mut s = S_N_Int { n: 0 };
    let args = args_from(&["-n:hellope"]);
    let result = parse(&mut s, &args);
    expect_parse_error(
        result,
        Parse_Error_Reason::Bad_Value,
        "test_string_into_int",
    );
    return;
}

#[test]
fn test_string_into_bool() {
    let mut s = S_B_Bool { b: false };
    let args = args_from(&["-b:hellope"]);
    let result = parse(&mut s, &args);
    expect_parse_error(
        result,
        Parse_Error_Reason::Bad_Value,
        "test_string_into_bool",
    );
    return;
}

#[test]
fn test_all_bools() {
    let mut s = S_All_Bools {
        a: true,
        b: false,
        c: true,
        d: false,
        e: false,
    };
    let args = args_from(&["-a:false", "-b:true", "-c:0", "-d", "-e:1"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_all_bools");
    assert!(!s.a, "s.a: got {}, want false", s.a);
    assert!(s.b, "s.b: got {}, want true", s.b);
    assert!(!s.c, "s.c: got {}, want false", s.c);
    assert!(s.d, "s.d: got {}, want true", s.d);
    assert!(s.e, "s.e: got {}, want true", s.e);
    return;
}

#[test]
fn test_all_ints() {
    let mut s = S_All_Ints {
        a: 0,
        b: 0,
        c: 0,
        d: 0,
        e: 0,
        f: 0,
        g: 0,
        i: 0,
        j: 0,
        k: 0,
    };
    let mut args: Vec<String> = Vec::with_capacity(10);
    args.push(format!("-a:{}", u8::MAX));
    args.push(format!("-b:{}", i8::MIN));
    args.push(format!("-c:{}", u16::MAX));
    args.push(format!("-d:{}", i16::MIN));
    args.push(format!("-e:{}", u32::MAX));
    args.push(format!("-f:{}", i32::MIN));
    args.push(format!("-g:{}", u64::MAX));
    args.push(format!("-i:{}", i64::MIN));
    args.push(format!("-j:{}", u128::MAX));
    args.push(format!("-k:{}", i128::MIN));
    let result = parse(&mut s, &args);
    expect_ok(result, "test_all_ints");
    assert!(s.a == u8::MAX, "s.a: got {}, want {}", s.a, u8::MAX);
    assert!(s.b == i8::MIN, "s.b: got {}, want {}", s.b, i8::MIN);
    assert!(s.c == u16::MAX, "s.c: got {}, want {}", s.c, u16::MAX);
    assert!(s.d == i16::MIN, "s.d: got {}, want {}", s.d, i16::MIN);
    assert!(s.e == u32::MAX, "s.e: got {}, want {}", s.e, u32::MAX);
    assert!(s.f == i32::MIN, "s.f: got {}, want {}", s.f, i32::MIN);
    assert!(s.g == u64::MAX, "s.g: got {}, want {}", s.g, u64::MAX);
    assert!(s.i == i64::MIN, "s.i: got {}, want {}", s.i, i64::MIN);
    assert!(s.j == u128::MAX, "s.j: got {}, want {}", s.j, u128::MAX);
    assert!(s.k == i128::MIN, "s.k: got {}, want {}", s.k, i128::MIN);
    return;
}

#[test]
#[allow(clippy::approx_constant)]
fn test_all_floats() {
    let mut s = S_All_Floats {
        a: f16::default(),
        b: 0.0,
        c: 0.0,
        d: 0.0,
        e: 0.0,
    };
    let args = args_from(&["-a:100", "-b:3.14", "-c:-123.456", "-d:nan", "-e:inf"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_all_floats");
    assert!(s.a.to_f64() == 100.0, "s.a: got {}, want 100", s.a.to_f64());
    assert!(s.b == 3.14, "s.b: got {}, want 3.14", s.b);
    assert!(s.c == -123.456, "s.c: got {}, want -123.456", s.c);
    assert!(s.d.is_nan(), "s.d: expected NaN, got {}", s.d);
    assert!(s.e == f64::INFINITY, "s.e: expected +Inf, got {}", s.e);
    return;
}

#[test]
fn test_all_enums() {
    let mut s = S_All_Enums {
        nameless: Nameless_Enum::C,
        named: E::A,
    };
    let args = args_from(&["-nameless:D", "-named:B"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_all_enums");
    assert!(
        s.nameless.to_i128() == 1,
        "nameless: got {}, want 1",
        s.nameless.to_i128()
    );
    assert!(s.named == E::B, "named: got {:?}, want B", s.named);
    return;
}

#[test]
fn test_all_complex() {
    let mut s = S_All_Complex {
        a: complex32::default(),
        b: complex64::default(),
        c: complex128::default(),
    };
    let args = args_from(&["-a:1+0i", "-b:3+7i", "-c:NaNNaNi"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_all_complex");
    assert!(
        s.a.real.to_f64() == 1.0,
        "s.a.real: got {}",
        s.a.real.to_f64()
    );
    assert!(
        s.a.imag.to_f64() == 0.0,
        "s.a.imag: got {}",
        s.a.imag.to_f64()
    );
    assert!(s.b.real == 3.0, "s.b.real: got {}", s.b.real);
    assert!(s.b.imag == 7.0, "s.b.imag: got {}", s.b.imag);
    assert!(
        s.c.real.is_nan(),
        "s.c.real: expected NaN, got {}",
        s.c.real
    );
    assert!(
        s.c.imag.is_nan(),
        "s.c.imag: expected NaN, got {}",
        s.c.imag
    );
    return;
}

#[test]
fn test_all_quaternion() {
    let mut s = S_All_Quaternion {
        a: quaternion64::default(),
        b: quaternion128::default(),
        c: quaternion256::default(),
    };
    let args = args_from(&["-a:1+0i+1j+0k", "-b:3+7i+5j-3k", "-c:NaNNaNi+Infj-Infk"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_all_quaternion");
    assert!(
        s.a.real.to_f64() == 1.0,
        "raw_a.real: got {}",
        s.a.real.to_f64()
    );
    assert!(
        s.a.imag.to_f64() == 0.0,
        "raw_a.imag: got {}",
        s.a.imag.to_f64()
    );
    assert!(
        s.a.jmag.to_f64() == 1.0,
        "raw_a.jmag: got {}",
        s.a.jmag.to_f64()
    );
    assert!(
        s.a.kmag.to_f64() == 0.0,
        "raw_a.kmag: got {}",
        s.a.kmag.to_f64()
    );
    assert!(s.b.real == 3.0, "raw_b.real: got {}", s.b.real);
    assert!(s.b.imag == 7.0, "raw_b.imag: got {}", s.b.imag);
    assert!(s.b.jmag == 5.0, "raw_b.jmag: got {}", s.b.jmag);
    assert!(s.b.kmag == -3.0, "raw_b.kmag: got {}", s.b.kmag);
    assert!(
        s.c.real.is_nan(),
        "raw_c.real: expected NaN, got {}",
        s.c.real
    );
    assert!(
        s.c.imag.is_nan(),
        "raw_c.imag: expected NaN, got {}",
        s.c.imag
    );
    assert!(
        s.c.jmag == f64::INFINITY,
        "raw_c.jmag: expected +Inf, got {}",
        s.c.jmag
    );
    assert!(
        s.c.kmag == f64::NEG_INFINITY,
        "raw_c.kmag: expected -Inf, got {}",
        s.c.kmag
    );
    return;
}

#[test]
fn test_all_bit_sets() {
    let mut s = S_All_Bit_Sets {
        a: 0,
        b: 0,
        c: 0,
        d: 0,
        e: 0,
        f: 0,
        g: 0,
        i: 0,
    };
    let args = args_from(&[
        "-a:10101",
        "-b:0000_0000_0000_0001",
        "-c:11",
        "-d:1",
        "-e:00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001",
        "-f:1",
        "-g:01",
        "-i:1",
    ]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_all_bit_sets");
    assert!(s.a == 0b10101, "s.a: got {}, want 21", s.a);
    assert!(s.b == (1u16 << 15), "s.b: got {}, want 32768", s.b);
    assert!(s.c == 3, "s.c: got {}, want 3", s.c);
    assert!(s.d == 1, "s.d: got {}, want 1", s.d);
    assert!(s.e == (1u128 << 127), "s.e: got {}, want 1<<127", s.e);
    assert!(s.f == 1, "s.f: got {}, want 1", s.f);
    assert!(s.g == 2, "s.g: got {}, want 2 (Option_B)", s.g);
    assert!(s.i == 1, "s.i: got {}, want 1 (Option_A)", s.i);

    let args2 = args_from(&["-d:11"]);
    let result2 = parse(&mut s, &args2);
    expect_parse_error(
        result2,
        Parse_Error_Reason::Bad_Value,
        "test_all_bit_sets d:11",
    );

    let args3 = args_from(&["-d:_1"]);
    let result3 = parse(&mut s, &args3);
    expect_parse_error(
        result3,
        Parse_Error_Reason::Bad_Value,
        "test_all_bit_sets d:_1",
    );

    let mut r = S_Bit_Set_E2 { a: 0 };
    let args4 = args_from(&["-a:Option_A,Option_D"]);
    let result4 = parse(&mut r, &args4);
    expect_ok(result4, "test_all_bit_sets E2 names");
    assert!(r.a == 6, "r.a: got {}, want 6 (Option_A,Option_D)", r.a);

    let args5 = args_from(&["-a:Option_Non_Existent"]);
    let result5 = parse(&mut r, &args5);
    expect_parse_error(
        result5,
        Parse_Error_Reason::Bad_Value,
        "test_all_bit_sets nonexistent",
    );

    let args6 = args_from(&["-a:Option_A, Option_B"]);
    let result6 = parse(&mut r, &args6);
    expect_parse_error(
        result6,
        Parse_Error_Reason::Bad_Value,
        "test_all_bit_sets space",
    );

    let args7 = args_from(&["-a:Option_A,Option_B,"]);
    let result7 = parse(&mut r, &args7);
    expect_parse_error(
        result7,
        Parse_Error_Reason::Bad_Value,
        "test_all_bit_sets trailing comma",
    );
    return;
}

#[test]
fn test_all_strings() {
    let mut s = S_All_Strings {
        a: String::new(),
        b: String::new(),
        c: String::new(),
        d: String::new(),
    };
    let args = args_from(&[
        "-a:hi",
        "-b:hellope",
        "-c:spaced out",
        "-d:cstr",
        "-d:cstr-overwrite",
    ]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_all_strings");
    assert!(s.a == "hi", "s.a: got {:?}, want hi", s.a);
    assert!(s.b == "hellope", "s.b: got {:?}, want hellope", s.b);
    assert!(s.c == "spaced out", "s.c: got {:?}, want spaced out", s.c);
    assert!(
        s.d == "cstr-overwrite",
        "s.d: got {:?}, want cstr-overwrite",
        s.d
    );
    return;
}

#[test]
fn test_runes() {
    let mut s = S_Runes {
        a: '\0',
        b: '\0',
        c: '\0',
    };
    let args = args_from(&["-a:a", "-b:ツ", "-c:\u{10FFFF}"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_runes");
    assert!(s.a == 'a', "s.a: got {:?}, want a", s.a);
    assert!(s.b == 'ツ', "s.b: got {:?}, want ツ", s.b);
    assert!(s.c == '\u{10FFFF}', "s.c: got {:?}, want U+10FFFF", s.c);
    return;
}

#[test]
fn test_no_value() {
    let mut s = S_No_Value { a: '\0' };
    let args1 = args_from(&["-a:"]);
    let result1 = parse(&mut s, &args1);
    expect_parse_error(result1, Parse_Error_Reason::No_Value, "test_no_value colon");
    let args2 = args_from(&["-a="]);
    let result2 = parse(&mut s, &args2);
    expect_parse_error(
        result2,
        Parse_Error_Reason::No_Value,
        "test_no_value equals",
    );
    return;
}

#[test]
fn test_overflow() {
    let mut s = S_Overflow_U8 { a: 0 };
    let args = args_from(&["-a:256"]);
    let result = parse(&mut s, &args);
    expect_parse_error(result, Parse_Error_Reason::Bad_Value, "test_overflow");
    return;
}

#[test]
fn test_underflow() {
    let mut s = S_Underflow_I8 { a: 0 };
    let args = args_from(&["-a:-129"]);
    let result = parse(&mut s, &args);
    expect_parse_error(result, Parse_Error_Reason::Bad_Value, "test_underflow");
    return;
}

#[test]
fn test_arrays() {
    let mut s = S_Arrays {
        a: Vec::new(),
        b: Vec::new(),
    };
    let args = args_from(&["-a:abc", "-b:1", "-a:foo", "-b:3"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_arrays");
    assert!(s.a.len() == 2, "len(s.a): got {}, want 2", s.a.len());
    assert!(s.b.len() == 2, "len(s.b): got {}, want 2", s.b.len());
    if s.a.len() < 2 || s.b.len() < 2 {
        return;
    }
    assert!(s.a[0] == "abc", "s.a[0]: got {:?}, want abc", s.a[0]);
    assert!(s.a[1] == "foo", "s.a[1]: got {:?}, want foo", s.a[1]);
    assert!(s.b[0] == 1, "s.b[0]: got {}, want 1", s.b[0]);
    assert!(s.b[1] == 3, "s.b[1]: got {}, want 3", s.b[1]);
    return;
}

#[test]
fn test_varargs() {
    let mut s = S_Varargs {
        overflow: Vec::new(),
    };
    let args = args_from(&["abc", "foo", "bar"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_varargs");
    assert!(
        s.overflow.len() == 3,
        "len(s.overflow): got {}, want 3",
        s.overflow.len()
    );
    if s.overflow.len() < 3 {
        return;
    }
    assert!(
        s.overflow[0] == "abc",
        "s.overflow[0]: got {:?}",
        s.overflow[0]
    );
    assert!(
        s.overflow[1] == "foo",
        "s.overflow[1]: got {:?}",
        s.overflow[1]
    );
    assert!(
        s.overflow[2] == "bar",
        "s.overflow[2]: got {:?}",
        s.overflow[2]
    );
    return;
}

#[test]
fn test_mixed_varargs() {
    let mut s = S_Mixed_Varargs {
        input: String::new(),
        overflow: Vec::new(),
    };
    let args = args_from(&["abc", "foo", "bar"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_mixed_varargs");
    assert!(
        s.overflow.len() == 2,
        "len(s.overflow): got {}, want 2",
        s.overflow.len()
    );
    if s.overflow.len() < 2 {
        return;
    }
    assert!(s.input == "abc", "s.input: got {:?}, want abc", s.input);
    assert!(
        s.overflow[0] == "foo",
        "s.overflow[0]: got {:?}",
        s.overflow[0]
    );
    assert!(
        s.overflow[1] == "bar",
        "s.overflow[1]: got {:?}",
        s.overflow[1]
    );
    return;
}

#[test]
fn test_maps() {
    let mut s = S_Maps {
        a: BTreeMap::new(),
        b: BTreeMap::new(),
    };
    let args = args_from(&["-a:abc=foo", "-b:bar=42"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_maps");
    assert!(s.a.len() == 1, "len(s.a): got {}, want 1", s.a.len());
    assert!(s.b.len() == 1, "len(s.b): got {}, want 1", s.b.len());
    if s.a.len() < 1 || s.b.len() < 1 {
        return;
    }
    let abc = match s.a.get("abc") {
        Some(value) => value,
        None => panic!("expected map to have `abc` key set"),
    };
    let bar = match s.b.get("bar") {
        Some(value) => value,
        None => panic!("expected map to have `bar` key set"),
    };
    assert!(abc == "foo", "abc: got {:?}, want foo", abc);
    assert!(*bar == 42, "bar: got {}, want 42", bar);
    return;
}

#[test]
fn test_invalid_map_syntax() {
    let mut s = S_Invalid_Map_Syntax { a: BTreeMap::new() };
    let args = args_from(&["-a:foo:42"]);
    let result = parse(&mut s, &args);
    expect_parse_error(
        result,
        Parse_Error_Reason::No_Value,
        "test_invalid_map_syntax",
    );
    return;
}

#[test]
fn test_underline_name_to_dash() {
    let mut s = S_Underline { a_b: 0 };
    let args = args_from(&["-a-b:3"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_underline_name_to_dash");
    assert!(s.a_b == 3, "s.a_b: got {}, want 3", s.a_b);
    return;
}

#[test]
fn test_tags_pos() {
    let mut s = S_Tags_Pos { b: 0, a: 0 };
    let args = args_from(&["42", "99"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_tags_pos");
    assert!(s.a == 42, "s.a: got {}, want 42", s.a);
    assert!(s.b == 99, "s.b: got {}, want 99", s.b);
    return;
}

#[test]
fn test_tags_name() {
    let mut s = S_Tags_Name { a: 0, b: 0 };
    let args = args_from(&["-alice:1", "-bill:2"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_tags_name");
    assert!(s.a == 1, "s.a: got {}, want 1", s.a);
    assert!(s.b == 2, "s.b: got {}, want 2", s.b);
    return;
}

#[test]
fn test_tags_required() {
    let mut s = S_Tags_Required { a: 0, b: 0 };
    let args = args_from(&["-a:1"]);
    let result = parse(&mut s, &args);
    expect_validation_error(result, "test_tags_required");
    return;
}

#[test]
fn test_tags_required_pos() {
    let mut s = S_Tags_Required_Pos { a: 0, b: 0 };
    let args = args_from(&["-b:5"]);
    let result = parse(&mut s, &args);
    expect_validation_error(result, "test_tags_required_pos");
    return;
}

#[test]
fn test_tags_required_limit_min() {
    let mut s = S_Tags_Required_Limit_Min { n: Vec::new() };
    let args1 = args_from(&["-n:1"]);
    let result1 = parse(&mut s, &args1);
    expect_validation_error(result1, "test_tags_required_limit_min one");

    let mut s2 = S_Tags_Required_Limit_Min { n: Vec::new() };
    let args2 = args_from(&["-n:3", "-n:5", "-n:7"]);
    let result2 = parse(&mut s2, &args2);
    expect_ok(result2, "test_tags_required_limit_min three");
    assert!(s2.n.len() == 3, "len(s.n): got {}, want 3", s2.n.len());
    if s2.n.len() == 3 {
        assert!(s2.n[0] == 3, "s.n[0]: got {}, want 3", s2.n[0]);
        assert!(s2.n[1] == 5, "s.n[1]: got {}, want 5", s2.n[1]);
        assert!(s2.n[2] == 7, "s.n[2]: got {}, want 7", s2.n[2]);
    }
    return;
}

#[test]
fn test_tags_required_limit_min_max() {
    let mut s1 = S_Tags_Required_Limit_Min_Max { n: Vec::new() };
    let args1 = args_from(&["-n:1"]);
    let result1 = parse(&mut s1, &args1);
    expect_validation_error(result1, "test_tags_required_limit_min_max one");

    let mut s2 = S_Tags_Required_Limit_Min_Max { n: Vec::new() };
    let args2 = args_from(&["-n:1", "-n:2", "-n:3", "-n:4"]);
    let result2 = parse(&mut s2, &args2);
    expect_validation_error(result2, "test_tags_required_limit_min_max four");

    let mut s3 = S_Tags_Required_Limit_Min_Max { n: Vec::new() };
    let args3 = args_from(&["-n:3", "-n:5", "-n:7"]);
    let result3 = parse(&mut s3, &args3);
    expect_ok(result3, "test_tags_required_limit_min_max three");
    assert!(s3.n.len() == 3, "len(s.n): got {}, want 3", s3.n.len());
    if s3.n.len() == 3 {
        assert!(s3.n[0] == 3, "s.n[0]: got {}, want 3", s3.n[0]);
        assert!(s3.n[1] == 5, "s.n[1]: got {}, want 5", s3.n[1]);
        assert!(s3.n[2] == 7, "s.n[2]: got {}, want 7", s3.n[2]);
    }
    return;
}

#[test]
fn test_tags_required_limit_max() {
    let mut s1 = S_Tags_Required_Limit_Max { n: Vec::new() };
    let args1: Vec<String> = Vec::new();
    let result1 = parse(&mut s1, &args1);
    expect_ok(result1, "test_tags_required_limit_max empty");

    let mut s2 = S_Tags_Required_Limit_Max { n: Vec::new() };
    let args2 = args_from(&["-n:1", "-n:2", "-n:3", "-n:4"]);
    let result2 = parse(&mut s2, &args2);
    expect_validation_error(result2, "test_tags_required_limit_max four");

    let mut s3 = S_Tags_Required_Limit_Max { n: Vec::new() };
    let args3 = args_from(&["-n:3", "-n:5", "-n:7"]);
    let result3 = parse(&mut s3, &args3);
    expect_ok(result3, "test_tags_required_limit_max three");
    assert!(s3.n.len() == 3, "len(s.n): got {}, want 3", s3.n.len());
    if s3.n.len() == 3 {
        assert!(s3.n[0] == 3, "s.n[0]: got {}, want 3", s3.n[0]);
        assert!(s3.n[1] == 5, "s.n[1]: got {}, want 5", s3.n[1]);
        assert!(s3.n[2] == 7, "s.n[2]: got {}, want 7", s3.n[2]);
    }
    return;
}

#[test]
fn test_tags_pos_out_of_order() {
    let mut s = S_Tags_Pos_Out_Of_Order {
        a: 0,
        overflow: Vec::new(),
    };
    let args = args_from(&["1", "2", "3", "4"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_tags_pos_out_of_order");
    assert!(
        s.overflow.len() == 3,
        "len(s.overflow): got {}, want 3",
        s.overflow.len()
    );
    if s.overflow.len() < 3 {
        return;
    }
    assert!(s.a == 3, "s.a: got {}, want 3", s.a);
    assert!(
        s.overflow[0] == 1,
        "s.overflow[0]: got {}, want 1",
        s.overflow[0]
    );
    assert!(
        s.overflow[1] == 2,
        "s.overflow[1]: got {}, want 2",
        s.overflow[1]
    );
    assert!(
        s.overflow[2] == 4,
        "s.overflow[2]: got {}, want 4",
        s.overflow[2]
    );
    return;
}

#[test]
fn test_missing_flag() {
    let mut s = S_Missing_Flag { a: 0 };
    let args = args_from(&["-b"]);
    let result = parse(&mut s, &args);
    expect_parse_error(
        result,
        Parse_Error_Reason::Missing_Flag,
        "test_missing_flag",
    );
    return;
}

#[test]
fn test_alt_syntax() {
    let mut s = S_Alt_Syntax { a: 0 };
    let args = args_from(&["-a=3"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_alt_syntax");
    assert!(s.a == 3, "s.a: got {}, want 3", s.a);
    return;
}

#[test]
fn test_strict_returns_first_error() {
    let mut s = S_Strict { b: 0, c: 0 };
    let args = args_from(&["-a=3", "-b=3"]);
    let result = parse_with_options(&mut s, &args, Parsing_Style::Colon, true, true);
    assert!(s.b == 0, "s.b: got {}, want 0", s.b);
    expect_parse_error(
        result,
        Parse_Error_Reason::Missing_Flag,
        "test_strict_returns_first_error",
    );
    return;
}

#[test]
fn test_non_strict_returns_last_error() {
    let mut s = S_Non_Strict { a: 0, b: 0 };
    let args = args_from(&["-a=foo", "-b=2", "-c=3"]);
    let result = parse_with_options(&mut s, &args, Parsing_Style::Colon, true, false);
    assert!(s.b == 2, "s.b: got {}, want 2", s.b);
    expect_parse_error(
        result,
        Parse_Error_Reason::Missing_Flag,
        "test_non_strict_returns_last_error",
    );
    return;
}

#[test]
fn test_map_overwrite() {
    let mut s = S_Map_Overwrite { m: BTreeMap::new() };
    let args = args_from(&["-m:foo=3", "-m:foo=5"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_map_overwrite");
    assert!(s.m.len() == 1, "len(s.m): got {}, want 1", s.m.len());
    let foo = match s.m.get("foo") {
        Some(value) => value,
        None => panic!("expected map to have `foo` key set"),
    };
    assert!(*foo == 5, "foo: got {}, want 5", foo);
    return;
}

#[test]
fn test_maps_of_arrays() {
    let mut s = S_Maps_Of_Arrays { m: BTreeMap::new() };
    let args = args_from(&["-m:foo=1", "-m:foo=2", "-m:bar=3"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_maps_of_arrays");
    assert!(s.m.len() == 2, "len(s.m): got {}, want 2", s.m.len());
    if s.m.len() != 2 {
        return;
    }
    let foo = match s.m.get("foo") {
        Some(value) => value,
        None => panic!("expected map to have `foo` key set"),
    };
    let bar = match s.m.get("bar") {
        Some(value) => value,
        None => panic!("expected map to have `bar` key set"),
    };
    assert!(foo.len() == 2, "len(foo): got {}, want 2", foo.len());
    if foo.len() == 2 {
        assert!(foo[0] == 1, "foo[0]: got {}, want 1", foo[0]);
        assert!(foo[1] == 2, "foo[1]: got {}, want 2", foo[1]);
    }
    assert!(bar.len() == 1, "len(bar): got {}, want 1", bar.len());
    if bar.len() == 1 {
        assert!(bar[0] == 3, "bar[0]: got {}, want 3", bar[0]);
    }
    return;
}

#[test]
fn test_builtin_help_flag() {
    let mut s = S_Empty {};
    let args_short = args_from(&["-h"]);
    let args_normal = args_from(&["-help"]);
    let result1 = parse(&mut s, &args_short);
    expect_help(result1, "test_builtin_help_flag -h");
    let result2 = parse(&mut s, &args_normal);
    expect_help(result2, "test_builtin_help_flag -help");
    let args_unix_short = args_from(&["-h"]);
    let args_unix_normal = args_from(&["--help"]);
    let result3 = parse_with_options(&mut s, &args_unix_short, Parsing_Style::Unix, true, true);
    expect_help(result3, "test_builtin_help_flag unix -h");
    let result4 = parse_with_options(&mut s, &args_unix_normal, Parsing_Style::Unix, true, true);
    expect_help(result4, "test_builtin_help_flag unix --help");
    return;
}

#[test]
fn test_pos_nonoverlap() {
    let mut s = S_Pos_Nonoverlap { a: 0, b: 0 };
    let args = args_from(&["-a:3", "5"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_pos_nonoverlap");
    assert!(s.a == 3, "s.a: got {}, want 3", s.a);
    assert!(s.b == 5, "s.b: got {}, want 5", s.b);
    return;
}

#[test]
fn test_pos_many_args() {
    let mut s = S_Pos_Many_Args {
        overflow: Vec::new(),
        a: 0,
        b: 0,
        c: 0,
        d: 0,
    };
    let mut args: Vec<String> = Vec::with_capacity(130);
    let mut i: usize = 0;
    while i < 130 {
        args.push(format!("{}", 1 + i));
        i += 1;
    }
    let result = parse(&mut s, &args);
    expect_ok(result, "test_pos_many_args");
    assert!(s.a == 1, "s.a: got {}, want 1", s.a);
    let mut j: usize = 1;
    while j < 63 {
        assert!(
            s.overflow[j] == (2 + j) as i64,
            "s.overflow[{}]: got {}, want {}",
            j,
            s.overflow[j],
            2 + j
        );
        j += 1;
    }
    assert!(s.b == 65, "s.b: got {}, want 65", s.b);
    assert!(
        s.overflow[63] == 66,
        "s.overflow[63]: got {}, want 66",
        s.overflow[63]
    );
    assert!(s.c == 67, "s.c: got {}, want 67", s.c);
    assert!(
        s.overflow[64] == 68,
        "s.overflow[64]: got {}, want 68",
        s.overflow[64]
    );
    assert!(
        s.overflow[65] == 69,
        "s.overflow[65]: got {}, want 69",
        s.overflow[65]
    );
    assert!(
        s.overflow[66] == 70,
        "s.overflow[66]: got {}, want 70",
        s.overflow[66]
    );
    j = 67;
    while j < 126 {
        assert!(
            s.overflow[j] == (4 + j) as i64,
            "s.overflow[{}]: got {}, want {}",
            j,
            s.overflow[j],
            4 + j
        );
        j += 1;
    }
    assert!(s.d == 130, "s.d: got {}, want 130", s.d);
    return;
}

#[test]
fn test_unix() {
    let mut s1 = S_A_String { a: String::new() };
    let args1 = args_from(&["--a", "hellope"]);
    let result1 = parse_with_options(&mut s1, &args1, Parsing_Style::Unix, true, true);
    expect_ok(result1, "test_unix separate");
    assert!(s1.a == "hellope", "s.a: got {:?}, want hellope", s1.a);

    let mut s2 = S_A_String { a: String::new() };
    let args2 = args_from(&["--a=world"]);
    let result2 = parse_with_options(&mut s2, &args2, Parsing_Style::Unix, true, true);
    expect_ok(result2, "test_unix equals");
    assert!(s2.a == "world", "s.a: got {:?}, want world", s2.a);
    return;
}

#[test]
fn test_unix_rejects_undeclared_short() {
    let mut s1 = S_Unix_Rejects {
        a: String::new(),
        output: String::new(),
    };
    let args1 = args_from(&["-a", "hellope"]);
    let result1 = parse_with_options(&mut s1, &args1, Parsing_Style::Unix, true, true);
    expect_parse_error(
        result1,
        Parse_Error_Reason::Missing_Flag,
        "test_unix_rejects -a",
    );
    assert!(s1.a == "", "s.a: got {:?}, want empty", s1.a);

    let mut s2 = S_Unix_Rejects {
        a: String::new(),
        output: String::new(),
    };
    let args2 = args_from(&["-a=hellope"]);
    let result2 = parse_with_options(&mut s2, &args2, Parsing_Style::Unix, true, true);
    expect_parse_error(
        result2,
        Parse_Error_Reason::Missing_Flag,
        "test_unix_rejects -a=hellope",
    );
    assert!(s2.a == "", "s.a: got {:?}, want empty", s2.a);

    let mut s3 = S_Unix_Rejects {
        a: String::new(),
        output: String::new(),
    };
    let args3 = args_from(&["-output", "hellope"]);
    let result3 = parse_with_options(&mut s3, &args3, Parsing_Style::Unix, true, true);
    expect_parse_error(
        result3,
        Parse_Error_Reason::Missing_Flag,
        "test_unix_rejects -output",
    );
    assert!(s3.output == "", "s.output: got {:?}, want empty", s3.output);

    let mut s4 = S_Unix_Rejects {
        a: String::new(),
        output: String::new(),
    };
    let args4 = args_from(&["-é"]);
    let result4 = parse_with_options(&mut s4, &args4, Parsing_Style::Unix, true, true);
    match result4 {
        Ok(()) => panic!("expected parse error, got ok"),
        Err(value) => match value {
            Error::Parse_Error(error) => {
                assert!(
                    error.reason == Parse_Error_Reason::Missing_Flag,
                    "reason: got {:?}, want Missing_Flag",
                    error.reason
                );
                assert!(
                    error.message == "Unable to find any short flag named `é`.",
                    "message: got {:?}, want short flag message",
                    error.message
                );
            }
            Error::Open_File_Error(error) => panic!("unexpected open file error {:?}", error),
            Error::Help_Request(help) => panic!("unexpected help request {:?}", help),
            Error::Validation_Error(error) => panic!("unexpected validation error {:?}", error),
        },
    }
    return;
}

#[test]
fn test_unix_short() {
    let mut s1 = S_Unix_Short {
        output: String::new(),
        verbose: false,
    };
    let args1 = args_from(&["-o", "short", "-v"]);
    let result1 = parse_with_options(&mut s1, &args1, Parsing_Style::Unix, true, true);
    expect_ok(result1, "test_unix_short separate");
    assert!(
        s1.output == "short",
        "s.output: got {:?}, want short",
        s1.output
    );
    assert!(s1.verbose, "s.verbose: got {}, want true", s1.verbose);

    let mut s2 = S_Unix_Short {
        output: String::new(),
        verbose: false,
    };
    let args2 = args_from(&["-oequals"]);
    let result2 = parse_with_options(&mut s2, &args2, Parsing_Style::Unix, true, true);
    expect_ok(result2, "test_unix_short attached");
    assert!(
        s2.output == "equals",
        "s.output: got {:?}, want equals",
        s2.output
    );

    let mut s3 = S_Unix_Short {
        output: String::new(),
        verbose: false,
    };
    let args3 = args_from(&["-o=equals"]);
    let result3 = parse_with_options(&mut s3, &args3, Parsing_Style::Unix, true, true);
    expect_ok(result3, "test_unix_short =");
    assert!(
        s3.output == "=equals",
        "s.output: got {:?}, want =equals",
        s3.output
    );

    let mut s4 = S_Unix_Short {
        output: String::new(),
        verbose: false,
    };
    let args4 = args_from(&["--output", "long"]);
    let result4 = parse_with_options(&mut s4, &args4, Parsing_Style::Unix, true, true);
    expect_ok(result4, "test_unix_short long");
    assert!(
        s4.output == "long",
        "s.output: got {:?}, want long",
        s4.output
    );

    let mut s5 = S_Unix_Short {
        output: String::new(),
        verbose: false,
    };
    let args5 = args_from(&["-output"]);
    let result5 = parse_with_options(&mut s5, &args5, Parsing_Style::Unix, true, true);
    expect_ok(result5, "test_unix_short -output");
    assert!(
        s5.output == "utput",
        "s.output: got {:?}, want utput",
        s5.output
    );

    let mut u = S_Unix_Short_Unicode {
        accent: false,
        output: String::new(),
    };
    let args6 = args_from(&["-éøvalue"]);
    let result6 = parse_with_options(&mut u, &args6, Parsing_Style::Unix, true, true);
    expect_ok(result6, "test_unix_short unicode");
    assert!(u.accent, "u.accent: got {}, want true", u.accent);
    assert!(
        u.output == "value",
        "u.output: got {:?}, want value",
        u.output
    );
    return;
}

#[test]
fn test_unix_short_bundle() {
    let bundles1: [&[&str]; 2] = [&["-abc"], &["-a", "-b", "-c"]];
    let mut i: usize = 0;
    while i < bundles1.len() {
        let mut s = S_Unix_Short_Bundle {
            alpha: false,
            beta: false,
            charlie: false,
            output: String::new(),
        };
        let args = args_from(bundles1[i]);
        let result = parse_with_options(&mut s, &args, Parsing_Style::Unix, true, true);
        expect_ok(result, "test_unix_short_bundle bools");
        assert!(s.alpha, "s.alpha: got {}, want true", s.alpha);
        assert!(s.beta, "s.beta: got {}, want true", s.beta);
        assert!(s.charlie, "s.charlie: got {}, want true", s.charlie);
        i += 1;
    }

    let bundles2: [&[&str]; 2] = [&["-abo", "file.txt"], &["-a", "-b", "-o", "file.txt"]];
    i = 0;
    while i < bundles2.len() {
        let mut s = S_Unix_Short_Bundle {
            alpha: false,
            beta: false,
            charlie: false,
            output: String::new(),
        };
        let args = args_from(bundles2[i]);
        let result = parse_with_options(&mut s, &args, Parsing_Style::Unix, true, true);
        expect_ok(result, "test_unix_short_bundle value");
        assert!(s.alpha, "s.alpha: got {}, want true", s.alpha);
        assert!(s.beta, "s.beta: got {}, want true", s.beta);
        assert!(
            s.output == "file.txt",
            "s.output: got {:?}, want file.txt",
            s.output
        );
        i += 1;
    }

    let mut s3 = S_Unix_Short_Bundle {
        alpha: false,
        beta: false,
        charlie: false,
        output: String::new(),
    };
    let args3 = args_from(&["-aboattached.txt"]);
    let result3 = parse_with_options(&mut s3, &args3, Parsing_Style::Unix, true, true);
    expect_ok(result3, "test_unix_short_bundle attached");
    assert!(s3.alpha, "s.alpha: got {}, want true", s3.alpha);
    assert!(s3.beta, "s.beta: got {}, want true", s3.beta);
    assert!(
        s3.output == "attached.txt",
        "s.output: got {:?}, want attached.txt",
        s3.output
    );

    let mut s4 = S_Unix_Short_Bundle {
        alpha: false,
        beta: false,
        charlie: false,
        output: String::new(),
    };
    let args4 = args_from(&["-aob"]);
    let result4 = parse_with_options(&mut s4, &args4, Parsing_Style::Unix, true, true);
    expect_ok(result4, "test_unix_short_bundle -aob");
    assert!(s4.alpha, "s.alpha: got {}, want true", s4.alpha);
    assert!(!s4.beta, "s.beta: got {}, want false", s4.beta);
    assert!(s4.output == "b", "s.output: got {:?}, want b", s4.output);
    return;
}

#[test]
fn test_unix_manifold() {
    let mut s = S_Unix_Manifold { a: Vec::new() };
    let args = args_from(&["--a", "7", "32", "11"]);
    let result = parse_with_options(&mut s, &args, Parsing_Style::Unix, true, true);
    expect_ok(result, "test_unix_manifold");
    assert!(s.a.len() == 3, "len(s.a): got {}, want 3", s.a.len());
    if s.a.len() < 3 {
        return;
    }
    assert!(s.a[0] == 7, "s.a[0]: got {}, want 7", s.a[0]);
    assert!(s.a[1] == 32, "s.a[1]: got {}, want 32", s.a[1]);
    assert!(s.a[2] == 11, "s.a[2]: got {}, want 11", s.a[2]);
    return;
}

#[test]
fn test_unix_manifold_limited() {
    let mut s = S_Unix_Manifold_Limited {
        a: Vec::new(),
        b: 0,
    };
    let args = args_from(&["--a", "11", "101", "--b", "3"]);
    let result = parse_with_options(&mut s, &args, Parsing_Style::Unix, true, true);
    expect_ok(result, "test_unix_manifold_limited");
    assert!(s.a.len() == 2, "len(s.a): got {}, want 2", s.a.len());
    if s.a.len() < 2 {
        return;
    }
    assert!(s.a[0] == 11, "s.a[0]: got {}, want 11", s.a[0]);
    assert!(s.a[1] == 101, "s.a[1]: got {}, want 101", s.a[1]);
    assert!(s.b == 3, "s.b: got {}, want 3", s.b);
    return;
}

#[test]
fn test_unix_two_manifold_limited() {
    let mut s = S_Unix_Two_Manifold_Limited {
        a: Vec::new(),
        b: Vec::new(),
        c: 0,
    };
    let args = args_from(&["--a", "11", "101", "--b", "3", "7", "--c", "9"]);
    let result = parse_with_options(&mut s, &args, Parsing_Style::Unix, true, true);
    expect_ok(result, "test_unix_two_manifold_limited");
    assert!(s.a.len() == 2, "len(s.a): got {}, want 2", s.a.len());
    assert!(s.b.len() == 2, "len(s.b): got {}, want 2", s.b.len());
    if s.a.len() < 2 || s.b.len() < 2 {
        return;
    }
    assert!(s.a[0] == 11, "s.a[0]: got {}, want 11", s.a[0]);
    assert!(s.a[1] == 101, "s.a[1]: got {}, want 101", s.a[1]);
    assert!(s.b[0] == 3, "s.b[0]: got {}, want 3", s.b[0]);
    assert!(s.b[1] == 7, "s.b[1]: got {}, want 7", s.b[1]);
    assert!(s.c == 9, "s.c: got {}, want 9", s.c);
    return;
}

#[test]
fn test_unix_two_manifold_string() {
    let mut s = S_Unix_Two_Manifold_String {
        a: Vec::new(),
        b: Vec::new(),
        c: 0,
    };
    let args = args_from(&["--a", "11", "101", "--b", "3", "7", "--c", "9"]);
    let result = parse_with_options(&mut s, &args, Parsing_Style::Unix, true, true);
    expect_ok(result, "test_unix_two_manifold_string");
    assert!(s.a.len() == 7, "len(s.a): got {}, want 7", s.a.len());
    assert!(s.b.len() == 0, "len(s.b): got {}, want 0", s.b.len());
    if s.a.len() != 7 {
        return;
    }
    assert!(s.a[0] == "11", "s.a[0]: got {:?}, want 11", s.a[0]);
    assert!(s.a[1] == "101", "s.a[1]: got {:?}, want 101", s.a[1]);
    assert!(s.a[2] == "--b", "s.a[2]: got {:?}, want --b", s.a[2]);
    assert!(s.a[3] == "3", "s.a[3]: got {:?}, want 3", s.a[3]);
    assert!(s.a[4] == "7", "s.a[4]: got {:?}, want 7", s.a[4]);
    assert!(s.a[5] == "--c", "s.a[5]: got {:?}, want --c", s.a[5]);
    assert!(s.a[6] == "9", "s.a[6]: got {:?}, want 9", s.a[6]);
    return;
}

#[test]
fn test_unix_two_manifold_int() {
    let mut s = S_Unix_Two_Manifold_Int {
        a: Vec::new(),
        b: Vec::new(),
        c: 0,
    };
    let args = args_from(&["--a", "11", "101", "--b", "3", "7", "--c", "9"]);
    let result = parse_with_options(&mut s, &args, Parsing_Style::Unix, true, true);
    expect_parse_error(
        result,
        Parse_Error_Reason::Bad_Value,
        "test_unix_two_manifold_int",
    );
    assert!(s.a.len() == 2, "len(s.a): got {}, want 2", s.a.len());
    assert!(s.b.len() == 0, "len(s.b): got {}, want 0", s.b.len());
    if s.a.len() != 2 {
        return;
    }
    assert!(s.a[0] == 11, "s.a[0]: got {}, want 11", s.a[0]);
    assert!(s.a[1] == 101, "s.a[1]: got {}, want 101", s.a[1]);
    return;
}

#[test]
fn test_unix_positional() {
    let mut s = S_Unix_Positional { a: 0, b: 0 };
    let args = args_from(&["--b", "17", "11"]);
    let result = parse_with_options(&mut s, &args, Parsing_Style::Unix, true, true);
    expect_ok(result, "test_unix_positional");
    assert!(s.a == 11, "s.a: got {}, want 11", s.a);
    assert!(s.b == 17, "s.b: got {}, want 17", s.b);
    return;
}

#[test]
fn test_unix_lone_dash() {
    let mut opts1 = S_Unix_Lone_Dash {
        first: String::new(),
        second: String::new(),
        output: String::new(),
    };
    let args1 = args_from(&["-"]);
    let result1 = parse_with_options(&mut opts1, &args1, Parsing_Style::Unix, true, true);
    expect_ok(result1, "test_unix_lone_dash -");
    assert!(
        opts1.first == "-",
        "opts.first: got {:?}, want -",
        opts1.first
    );

    let mut opts2 = S_Unix_Lone_Dash {
        first: String::new(),
        second: String::new(),
        output: String::new(),
    };
    let args2 = args_from(&["hellope"]);
    let result2 = parse_with_options(&mut opts2, &args2, Parsing_Style::Unix, true, true);
    expect_ok(result2, "test_unix_lone_dash hellope");
    assert!(
        opts2.first == "hellope",
        "opts.first: got {:?}, want hellope",
        opts2.first
    );
    assert!(
        opts2.second == "",
        "opts.second: got {:?}, want empty",
        opts2.second
    );

    let mut opts3 = S_Unix_Lone_Dash {
        first: String::new(),
        second: String::new(),
        output: String::new(),
    };
    let args3 = args_from(&["hellope", "-"]);
    let result3 = parse_with_options(&mut opts3, &args3, Parsing_Style::Unix, true, true);
    expect_ok(result3, "test_unix_lone_dash second");
    assert!(
        opts3.first == "hellope",
        "opts.first: got {:?}, want hellope",
        opts3.first
    );
    assert!(
        opts3.second == "-",
        "opts.second: got {:?}, want -",
        opts3.second
    );

    let mut opts4 = S_Unix_Lone_Dash {
        first: String::new(),
        second: String::new(),
        output: String::new(),
    };
    let args4 = args_from(&["-o", "-", "input"]);
    let result4 = parse_with_options(&mut opts4, &args4, Parsing_Style::Unix, true, true);
    expect_ok(result4, "test_unix_lone_dash value");
    assert!(
        opts4.output == "-",
        "opts.output: got {:?}, want -",
        opts4.output
    );
    assert!(
        opts4.first == "input",
        "opts.first: got {:?}, want input",
        opts4.first
    );
    return;
}

#[test]
fn test_unix_positional_with_manifold() {
    let mut s = S_Unix_Positional_Manifold {
        overflow: Vec::new(),
        v: Vec::new(),
    };
    let args = args_from(&["35", "--v", "17", "11"]);
    let result = parse_with_options(&mut s, &args, Parsing_Style::Unix, true, true);
    expect_ok(result, "test_unix_positional_with_manifold");
    assert!(
        s.overflow.len() == 1,
        "len(s.overflow): got {}, want 1",
        s.overflow.len()
    );
    assert!(s.v.len() == 2, "len(s.v): got {}, want 2", s.v.len());
    return;
}

#[test]
fn test_unix_double_dash_varargs() {
    let mut s = S_Unix_Double_Dash {
        overflow: Vec::new(),
        i: 0,
    };
    let args = args_from(&["--i", "3", "--", "hellope", "-i", "5"]);
    let result = parse_with_options(&mut s, &args, Parsing_Style::Unix, true, true);
    expect_ok(result, "test_unix_double_dash_varargs");
    assert!(
        s.overflow.len() == 3,
        "len(s.overflow): got {}, want 3",
        s.overflow.len()
    );
    assert!(s.i == 3, "s.i: got {}, want 3", s.i);
    if s.overflow.len() != 3 {
        return;
    }
    assert!(
        s.overflow[0] == "hellope",
        "s.overflow[0]: got {:?}",
        s.overflow[0]
    );
    assert!(
        s.overflow[1] == "-i",
        "s.overflow[1]: got {:?}",
        s.overflow[1]
    );
    assert!(
        s.overflow[2] == "5",
        "s.overflow[2]: got {:?}",
        s.overflow[2]
    );
    return;
}

#[test]
fn test_unix_no_value() {
    let mut s = S_Unix_No_Value { i: 0 };
    let args = args_from(&["--i"]);
    let result = parse_with_options(&mut s, &args, Parsing_Style::Unix, true, true);
    expect_parse_error(result, Parse_Error_Reason::No_Value, "test_unix_no_value");
    return;
}

#[test]
fn test_if_dynamic_cstrings_get_freed() {
    let mut s = S_Dynamic_Cstrings {
        overflow: Vec::new(),
    };
    let args = args_from(&["Hellope", "world!"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_if_dynamic_cstrings_get_freed");
    return;
}

#[test]
fn test_if_map_cstrings_get_freed() {
    let mut s = S_Map_Cstrings { m: BTreeMap::new() };
    let args = args_from(&["-m:hellope=world", "-m:hellope=bar", "-m:hellope=foo"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_if_map_cstrings_get_freed");
    let value = match s.m.get("hellope") {
        Some(text) => text,
        None => panic!("expected map to have `hellope` key set"),
    };
    assert!(value == "foo", "s.m[hellope]: got {:?}, want foo", value);
    return;
}

#[test]
fn test_os_handle() {
    let mut filename = std::env::temp_dir();
    let mut name = String::new();
    name.push_str("test_core_flags_write_test_output_data_");
    name.push_str(&format!("{}", std::process::id()));
    filename.push(name);
    let filename_text = match filename.to_str() {
        Some(value) => value.to_string(),
        None => panic!("temporary filename is not UTF-8"),
    };
    let _ = std::fs::remove_file(&filename_text);
    let test_data = "Hellope!";

    let mut w = S_Os_Handle_W { outf: None };
    let mut args_w: Vec<String> = Vec::with_capacity(1);
    args_w.push(format!("-outf:{}", filename_text));
    let result_w = parse(&mut w, &args_w);
    expect_ok(result_w, "test_os_handle write parse");
    let mut out_file = match w.outf.take() {
        Some(file) => file,
        None => panic!("expected output file to be opened"),
    };
    match out_file.write_all(test_data.as_bytes()) {
        Ok(()) => {}
        Err(error) => panic!("write failed: {:?}", error),
    }
    drop(out_file);

    let mut r = S_Os_Handle_R { inf: None };
    let mut args_r: Vec<String> = Vec::with_capacity(1);
    args_r.push(format!("-inf:{}", filename_text));
    let result_r = parse(&mut r, &args_r);
    expect_ok(result_r, "test_os_handle read parse");
    let mut in_file = match r.inf.take() {
        Some(file) => file,
        None => panic!("expected input file to be opened"),
    };
    let mut contents = String::new();
    match in_file.read_to_string(&mut contents) {
        Ok(_) => {}
        Err(error) => panic!("read failed: {:?}", error),
    }
    drop(in_file);
    let removed = std::fs::remove_file(&filename_text);
    match removed {
        Ok(()) => {}
        Err(error) => panic!("remove failed: {:?}", error),
    }
    assert!(
        contents == test_data,
        "expected file contents to be the same, got {:?}",
        contents
    );
    return;
}

#[test]
fn test_distinct_types() {
    let mut s = S_Distinct_Types {
        base_i: 0,
        unmodified_i: 0,
    };
    let args1 = args_from(&["-base-i:1"]);
    let result1 = parse(&mut s, &args1);
    expect_ok(result1, "test_distinct_types base");
    assert!(s.base_i == 1, "s.base_i: got {}, want 1", s.base_i);

    let args2 = args_from(&["-unmodified-i:1"]);
    let result2 = parse(&mut s, &args2);
    expect_parse_error(
        result2,
        Parse_Error_Reason::Unsupported_Type,
        "test_distinct_types unmodified",
    );
    return;
}

#[test]
fn test_datetime() {
    let mut w = S_Datetime {
        t: DateTime::default(),
    };
    let args = args_from(&["-t:2024-06-04T12:34:56Z"]);
    let result = parse(&mut w, &args);
    expect_ok(result, "test_datetime");
    assert!(
        w.t.date.year == 2024,
        "year: got {}, want 2024",
        w.t.date.year
    );
    assert!(w.t.date.month == 6, "month: got {}, want 6", w.t.date.month);
    assert!(w.t.date.day == 4, "day: got {}, want 4", w.t.date.day);
    return;
}

#[test]
fn test_net() {
    let mut w = S_Net {
        addr: Host_Or_Endpoint::Host(Host::default()),
    };
    let args = args_from(&["-addr:\x6fdin-lang.org:80"]);
    let result = parse(&mut w, &args);
    expect_ok(result, "test_net");
    match w.addr {
        Host_Or_Endpoint::Host(host) => {
            assert!(
                host.hostname == "\x6fdin-lang.org",
                "hostname: got {:?}",
                host.hostname
            );
            assert!(host.port == 80, "port: got {}, want 80", host.port);
        }
        Host_Or_Endpoint::Endpoint(endpoint) => {
            panic!("expected Host, got Endpoint {:?}", endpoint);
        }
    }
    return;
}

fn test_type_setter(
    data: &mut Field_Value<'_>,
    type_name: &str,
    unparsed_value: &str,
    args_tag: &str,
) -> (String, bool) {
    let _ = args_tag;
    if type_name == "Custom_Data" {
        if let Field_Value::Custom(access) = data {
            match access.data.downcast_mut::<Custom_Data>() {
                Some(value) => {
                    value.a = 32;
                    return (String::new(), true);
                }
                None => {}
            }
        }
        return (String::new(), false);
    }
    if type_name == "Leak_Setter_CString" && unparsed_value == "lit" {
        if let Field_Value::String(target) = data {
            **target = "lit".to_string();
            return (String::new(), true);
        }
        if let Field_Value::CString(target) = data {
            **target = "lit".to_string();
            return (String::new(), true);
        }
        return (String::new(), false);
    }
    return (String::new(), false);
}

#[test]
fn test_custom_type_setter() {
    let guard = match crate::SETTER_LOCK.lock() {
        Ok(value) => value,
        Err(poisoned) => poisoned.into_inner(),
    };
    register_type_setter(Some(test_type_setter));
    let mut s = S_Custom_Setter {
        a: Custom_Data::default(),
        b: false,
    };
    let args = args_from(&["-a:hellope", "-b:true"]);
    let result = parse(&mut s, &args);
    register_type_setter(None);
    drop(guard);
    expect_ok(result, "test_custom_type_setter");
    assert!(s.a.a == 32, "s.a.a: got {}, want 32", s.a.a);
    assert!(s.b, "s.b: got {}, want true", s.b);
    return;
}

#[test]
fn test_usage_write_colon() {
    let expected = r#"Usage:
	varg required-number [number] [name] -bars -bots -foos -gadgets -widgets [-array] [-count] [-greek] [-map-type] [-verbose] ...
Flags:
	-required-number:<int>, required  | some number
	-number:<int>                     | some other number
	-name:<string>
		Multi-line documentation
		gets formatted
		very nicely.
	-bars:<string>, exactly 3         | <This flag has not been documented yet.>
	-bots:<string>, at least 1        | <This flag has not been documented yet.>
	-foos:<string>, between 2 and 3   | <This flag has not been documented yet.>
	-gadgets:<string>, at least 1     | <This flag has not been documented yet.>
	-widgets:<string>, at most 2      | <This flag has not been documented yet.>
	                                  |
	-array:<rune>, multiple           | <This flag has not been documented yet.>
	-count:<u8>                       | <This flag has not been documented yet.>
	-greek:<Custom_Enum>              | <This flag has not been documented yet.>
	-map-type:<cstring>=<u8>          | <This flag has not been documented yet.>
	-verbose                          | <This flag has not been documented yet.>
	<string, ...>                     | <This flag has not been documented yet.>
"#;
    let mut builder: Vec<u8> = Vec::new();
    write_usage::<S_Usage_Colon>(
        &mut builder,
        "varg",
        Parsing_Style::Colon,
        Color_Mode::Never,
        &DEFAULT_COLOR_PALETTE,
    );
    let output = match String::from_utf8(builder) {
        Ok(value) => value,
        Err(error) => panic!("usage output is not UTF-8: {:?}", error),
    };
    assert!(
        output == expected,
        "usage output mismatch:\ngot:\n{}\nwant:\n{}",
        output,
        expected
    );
    return;
}

#[test]
fn test_usage_write_unix() {
    let expected = r#"Usage:
	overflow required-number [number] [name] --bars --bots --foos --gadgets --manifold-flag --widgets [--array] [--count] [--greek] [--verbose] ...
Flags:
	--required-number <int>, required       | some number
	--number <int>                          | some other number
	--name <string>
		Multi-line documentation
		gets formatted
		very nicely.
	--bars <string>, exactly 3              | <This flag has not been documented yet.>
	--bots <string>, at least 1             | <This flag has not been documented yet.>
	--foos <string>, between 2 and 3        | <This flag has not been documented yet.>
	--gadgets <string>, at least 1          | <This flag has not been documented yet.>
	--manifold-flag <int, ...>, at least 2  | <This flag has not been documented yet.>
	--widgets <string>, at most 2           | <This flag has not been documented yet.>
	                                        |
	--array <rune>, multiple                | <This flag has not been documented yet.>
	-c, --count <u8>                        | <This flag has not been documented yet.>
	--greek <Custom_Enum>                   | <This flag has not been documented yet.>
	-v, --verbose                           | <This flag has not been documented yet.>
	<string, ...>                           | <This flag has not been documented yet.>
"#;
    let mut builder: Vec<u8> = Vec::new();
    write_usage::<S_Usage_Unix>(
        &mut builder,
        "overflow",
        Parsing_Style::Unix,
        Color_Mode::Never,
        &DEFAULT_COLOR_PALETTE,
    );
    let output = match String::from_utf8(builder) {
        Ok(value) => value,
        Err(error) => panic!("usage output is not UTF-8: {:?}", error),
    };
    assert!(
        output == expected,
        "usage output mismatch:\ngot:\n{}\nwant:\n{}",
        output,
        expected
    );
    return;
}

fn palette_text_for_test<'a>(value: &'a std::borrow::Cow<'static, str>) -> &'a str {
    match value {
        std::borrow::Cow::Borrowed(text) => return text,
        std::borrow::Cow::Owned(text) => return text.as_str(),
    }
}

#[test]
fn test_usage_color_modes() {
    let mut never_builder: Vec<u8> = Vec::new();
    write_usage::<S_Usage_Color>(
        &mut never_builder,
        "tool",
        Parsing_Style::Colon,
        Color_Mode::Never,
        &DEFAULT_COLOR_PALETTE,
    );
    let never_output = match String::from_utf8(never_builder) {
        Ok(value) => value,
        Err(error) => panic!("never output is not UTF-8: {:?}", error),
    };
    assert!(
        !never_output.contains(crate::ansi_support::ESC),
        "Never mode emitted ANSI codes"
    );

    let mut auto_builder: Vec<u8> = Vec::new();
    write_usage::<S_Usage_Color>(
        &mut auto_builder,
        "tool",
        Parsing_Style::Colon,
        Color_Mode::Auto,
        &DEFAULT_COLOR_PALETTE,
    );
    let auto_output = match String::from_utf8(auto_builder) {
        Ok(value) => value,
        Err(error) => panic!("auto output is not UTF-8: {:?}", error),
    };
    assert!(
        auto_output == never_output,
        "Auto mode colored a custom writer"
    );
    assert!(
        !auto_output.contains(crate::ansi_support::ESC),
        "Auto mode colored a custom writer"
    );

    let mut always_builder: Vec<u8> = Vec::new();
    write_usage::<S_Usage_Color>(
        &mut always_builder,
        "tool",
        Parsing_Style::Colon,
        Color_Mode::Always,
        &DEFAULT_COLOR_PALETTE,
    );
    let always_output = match String::from_utf8(always_builder) {
        Ok(value) => value,
        Err(error) => panic!("always output is not UTF-8: {:?}", error),
    };

    let reset = crate::ansi_support::sgr_alloc(palette_text_for_test(&DEFAULT_COLOR_PALETTE.reset));
    let heading =
        crate::ansi_support::sgr_alloc(palette_text_for_test(&DEFAULT_COLOR_PALETTE.heading));
    let identifier =
        crate::ansi_support::sgr_alloc(palette_text_for_test(&DEFAULT_COLOR_PALETTE.identifier));
    let placeholder =
        crate::ansi_support::sgr_alloc(palette_text_for_test(&DEFAULT_COLOR_PALETTE.placeholder));
    let secondary =
        crate::ansi_support::sgr_alloc(palette_text_for_test(&DEFAULT_COLOR_PALETTE.secondary));
    assert!(
        always_output.contains(&format!("{}Usage:{}", heading, reset)),
        "Usage heading was not styled"
    );
    assert!(
        always_output.contains(&format!("{}tool{}", identifier, reset)),
        "Program name was not styled"
    );
    assert!(
        always_output.contains(&format!("{}-{}", identifier, reset)),
        "Flag prefix was not styled"
    );
    assert!(
        always_output.contains(&format!("{}count{}", identifier, reset)),
        "Flag name was not styled"
    );
    assert!(
        always_output.contains(&format!("{}<int>{}", placeholder, reset)),
        "Type placeholder was not styled"
    );
    assert!(
        always_output.contains(&format!("{}<string, ...>{}", placeholder, reset)),
        "Comma-containing placeholder was not styled"
    );
    assert!(
        always_output.contains(&format!("{}, required{}", secondary, reset)),
        "Metadata was not styled"
    );

    let custom_palette = Color_Palette {
        reset: std::borrow::Cow::Borrowed(crate::ansi_support::RESET),
        heading: std::borrow::Cow::Owned(color_code(
            crate::ansi_support::FG_YELLOW,
            Color_Style::Bold,
        )),
        identifier: std::borrow::Cow::Owned(color_code(
            crate::ansi_support::FG_MAGENTA,
            Color_Style::Bold,
        )),
        placeholder: std::borrow::Cow::Borrowed(crate::ansi_support::FG_GREEN),
        secondary: std::borrow::Cow::Borrowed(crate::ansi_support::ITALIC),
        error: std::borrow::Cow::Owned(color_code(crate::ansi_support::FG_BLUE, Color_Style::Bold)),
    };
    let mut custom_builder: Vec<u8> = Vec::new();
    write_usage::<S_Usage_Color>(
        &mut custom_builder,
        "tool",
        Parsing_Style::Colon,
        Color_Mode::Always,
        &custom_palette,
    );
    let custom_output = match String::from_utf8(custom_builder) {
        Ok(value) => value,
        Err(error) => panic!("custom output is not UTF-8: {:?}", error),
    };
    let custom_heading =
        crate::ansi_support::sgr_alloc(palette_text_for_test(&custom_palette.heading));
    assert!(
        custom_output.contains(&format!("{}Usage:{}", custom_heading, reset)),
        "Custom heading palette was not applied"
    );
    assert!(
        color_code(crate::ansi_support::FG_BLUE, Color_Style::Bold)
            == format!(
                "{};{}",
                crate::ansi_support::BOLD,
                crate::ansi_support::FG_BLUE
            ),
        "color_code bold mismatch"
    );
    assert!(
        color_code(crate::ansi_support::FG_BLUE, Color_Style::Normal)
            == crate::ansi_support::FG_BLUE,
        "color_code normal mismatch"
    );
    return;
}

#[test]
fn test_color_tag_parsing() {
    let mut s = S_Color_Tag {
        color: Color_Mode::Never,
    };
    let args = args_from(&["-color:always"]);
    let result = parse(&mut s, &args);
    expect_ok(result, "test_color_tag_parsing \x6fdin");
    assert!(
        s.color == Color_Mode::Always,
        "s.color: got {:?}, want Always",
        s.color
    );

    let mut u = S_Color_Tag {
        color: Color_Mode::Never,
    };
    let unix_args = args_from(&["--color", "Auto"]);
    let result2 = parse_with_options(&mut u, &unix_args, Parsing_Style::Unix, true, true);
    expect_ok(result2, "test_color_tag_parsing unix");
    assert!(
        u.color == Color_Mode::Auto,
        "u.color: got {:?}, want Auto",
        u.color
    );
    return;
}
