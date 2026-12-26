//! Value conversion from command-line text into model fields.

use std::fs::OpenOptions;

use crate::color::Color_Mode;
use crate::errors::{Error, File, File_Flags, Open_File_Error, Parse_Error, Parse_Error_Reason};
use crate::parsing::get_subtag;
use crate::scalar::{
    complex128, complex32, complex64, f16, parse_bool_value, parse_complex128, parse_datetime,
    parse_f64_full, parse_host_or_endpoint, parse_i128_value, parse_quaternion256,
    parse_rune_value, parse_time, parse_u128_value, quaternion128, quaternion256, quaternion64,
    DateTime, Host_Or_Endpoint, Time,
};
use crate::schema::{
    get_custom_type_setter, Array_Access, Bit_Set_Descriptor, Bit_Set_Elem, Enum_Descriptor,
    Field_Type, Field_Value, Map_Access,
};
use crate::{SUBTAG_FILE, SUBTAG_PERMS};

const GENERIC_RFC_3339_ERROR: &str =
    "Invalid RFC 3339 string. Try this format: `yyyy-mm-ddThh:mm:ssZ`, for example `2024-02-29T16:30:00Z`.";

enum Scalar_Value {
    Bool(bool),
    I128(i128),
    U128(u128),
    F64(f64),
    Rune(char),
    String(String),
    Color_Mode(Color_Mode),
    File(Option<File>),
    Complex128(complex128),
    Quaternion256(quaternion256),
    Time(Time),
    DateTime(DateTime),
    Host_Or_Endpoint(Host_Or_Endpoint),
    Enum(i128),
}

enum Setter_Outcome {
    Not_Handled,
    Handled,
    Failed(String),
}

fn parse_error(reason: Parse_Error_Reason, message: &str) -> Error {
    return Error::Parse_Error(Parse_Error {
        reason,
        message: message.to_string(),
    });
}

fn parse_error_string(reason: Parse_Error_Reason, message: String) -> Error {
    return Error::Parse_Error(Parse_Error { reason, message });
}

fn try_custom_type_setter(
    field: &mut Field_Value<'_>,
    type_name: &str,
    value: &str,
    args_tag: &str,
) -> Setter_Outcome {
    let setter = match get_custom_type_setter() {
        Some(callback) => callback,
        None => return Setter_Outcome::Not_Handled,
    };
    let result = setter(field, type_name, value, args_tag);
    let message = result.0;
    let handled = result.1;
    if !handled {
        return Setter_Outcome::Not_Handled;
    }
    if !message.is_empty() {
        return Setter_Outcome::Failed(message);
    }
    return Setter_Outcome::Handled;
}

fn enum_names_text(descriptor: &Enum_Descriptor) -> String {
    let mut text = String::new();
    text.push('[');
    let mut i: usize = 0;
    while i < descriptor.variants.len() {
        if i > 0 {
            text.push_str(", ");
        }
        text.push_str(descriptor.variants[i].name);
        i += 1;
    }
    text.push(']');
    return text;
}

fn parse_enum_value(descriptor: &Enum_Descriptor, value: &str) -> Option<i128> {
    let mut i: usize = 0;
    while i < descriptor.variants.len() {
        if descriptor.variants[i].name == value {
            return Some(descriptor.variants[i].value);
        }
        i += 1;
    }
    return None;
}

fn parse_bit_set_value(descriptor: &Bit_Set_Descriptor, value: &str) -> Result<u128, String> {
    let bytes = value.as_bytes();
    if bytes.is_empty() {
        return Err(String::new());
    }
    if bytes[0] == b'0' || bytes[0] == b'1' {
        let mut underscores: u128 = 0;
        let mut i: usize = 0;
        while i < bytes.len() {
            if bytes[i] == b'_' {
                underscores += 1;
            }
            i += 1;
        }
        let width = descriptor.upper - descriptor.lower + 1;
        if width <= 0 || width > 128 {
            return Err(String::new());
        }
        let bit_index_limit = width as u128 + underscores;
        let mut bit_index: u128 = 0;
        let mut result: u128 = 0;
        i = 0;
        while i < bytes.len() {
            if bit_index == bit_index_limit {
                return Err(String::new());
            }
            match bytes[i] {
                b'1' => {
                    if bit_index >= 128 {
                        return Err(String::new());
                    }
                    result |= 1u128 << (bit_index as u32);
                    bit_index += 1;
                }
                b'0' => {
                    bit_index += 1;
                }
                b'_' => {}
                _ => return Err(String::new()),
            }
            i += 1;
        }
        return Ok(result);
    }

    match descriptor.elem {
        Bit_Set_Elem::Range => return Err(String::new()),
        Bit_Set_Elem::Enum(enum_descriptor) => {
            let mut result: u128 = 0;
            let mut start: usize = 0;
            loop {
                let mut end = start;
                while end < bytes.len() && bytes[end] != b',' {
                    end += 1;
                }
                let name = &value[start..end];
                match parse_enum_value(enum_descriptor, name) {
                    Some(enum_value) => {
                        let shift = enum_value - descriptor.lower;
                        if shift < 0 || shift >= 128 {
                            return Err(String::new());
                        }
                        result |= 1u128 << (shift as u32);
                    }
                    None => {
                        return Err(format!(
                            "Invalid value name: `{}`. Valid names are: {}",
                            name,
                            enum_names_text(enum_descriptor)
                        ));
                    }
                }
                if end == bytes.len() {
                    break;
                }
                start = end + 1;
            }
            return Ok(result);
        }
    }
}

fn assign_scalar(field: &mut Field_Value<'_>, scalar: &mut Scalar_Value) -> bool {
    match field {
        Field_Value::Bool(target) => {
            if let Scalar_Value::Bool(value) = scalar {
                **target = *value;
                return true;
            }
            return false;
        }
        Field_Value::I8(target) => {
            if let Scalar_Value::I128(value) = scalar {
                if *value >= i8::MIN as i128 && *value <= i8::MAX as i128 {
                    **target = *value as i8;
                    return true;
                }
                return false;
            }
            if let Scalar_Value::U128(value) = scalar {
                if *value <= i8::MAX as u128 {
                    **target = *value as i8;
                    return true;
                }
                return false;
            }
            return false;
        }
        Field_Value::I16(target) => {
            if let Scalar_Value::I128(value) = scalar {
                if *value >= i16::MIN as i128 && *value <= i16::MAX as i128 {
                    **target = *value as i16;
                    return true;
                }
                return false;
            }
            if let Scalar_Value::U128(value) = scalar {
                if *value <= i16::MAX as u128 {
                    **target = *value as i16;
                    return true;
                }
                return false;
            }
            return false;
        }
        Field_Value::I32(target) => {
            if let Scalar_Value::I128(value) = scalar {
                if *value >= i32::MIN as i128 && *value <= i32::MAX as i128 {
                    **target = *value as i32;
                    return true;
                }
                return false;
            }
            if let Scalar_Value::U128(value) = scalar {
                if *value <= i32::MAX as u128 {
                    **target = *value as i32;
                    return true;
                }
                return false;
            }
            return false;
        }
        Field_Value::I64(target) => {
            if let Scalar_Value::I128(value) = scalar {
                if *value >= i64::MIN as i128 && *value <= i64::MAX as i128 {
                    **target = *value as i64;
                    return true;
                }
                return false;
            }
            if let Scalar_Value::U128(value) = scalar {
                if *value <= i64::MAX as u128 {
                    **target = *value as i64;
                    return true;
                }
                return false;
            }
            return false;
        }
        Field_Value::I128(target) => {
            if let Scalar_Value::I128(value) = scalar {
                **target = *value;
                return true;
            }
            if let Scalar_Value::U128(value) = scalar {
                if *value <= i128::MAX as u128 {
                    **target = *value as i128;
                    return true;
                }
                return false;
            }
            return false;
        }
        Field_Value::Int(target) => {
            if let Scalar_Value::I128(value) = scalar {
                if *value >= i64::MIN as i128 && *value <= i64::MAX as i128 {
                    **target = *value as i64;
                    return true;
                }
                return false;
            }
            if let Scalar_Value::U128(value) = scalar {
                if *value <= i64::MAX as u128 {
                    **target = *value as i64;
                    return true;
                }
                return false;
            }
            return false;
        }
        Field_Value::U8(target) => {
            if let Scalar_Value::U128(value) = scalar {
                if *value <= u8::MAX as u128 {
                    **target = *value as u8;
                    return true;
                }
                return false;
            }
            if let Scalar_Value::I128(value) = scalar {
                if *value >= 0 && *value <= u8::MAX as i128 {
                    **target = *value as u8;
                    return true;
                }
                return false;
            }
            return false;
        }
        Field_Value::U16(target) => {
            if let Scalar_Value::U128(value) = scalar {
                if *value <= u16::MAX as u128 {
                    **target = *value as u16;
                    return true;
                }
                return false;
            }
            if let Scalar_Value::I128(value) = scalar {
                if *value >= 0 && *value <= u16::MAX as i128 {
                    **target = *value as u16;
                    return true;
                }
                return false;
            }
            return false;
        }
        Field_Value::U32(target) => {
            if let Scalar_Value::U128(value) = scalar {
                if *value <= u32::MAX as u128 {
                    **target = *value as u32;
                    return true;
                }
                return false;
            }
            if let Scalar_Value::I128(value) = scalar {
                if *value >= 0 && *value <= u32::MAX as i128 {
                    **target = *value as u32;
                    return true;
                }
                return false;
            }
            return false;
        }
        Field_Value::U64(target) => {
            if let Scalar_Value::U128(value) = scalar {
                if *value <= u64::MAX as u128 {
                    **target = *value as u64;
                    return true;
                }
                return false;
            }
            if let Scalar_Value::I128(value) = scalar {
                if *value >= 0 && *value <= u64::MAX as i128 {
                    **target = *value as u64;
                    return true;
                }
                return false;
            }
            return false;
        }
        Field_Value::U128(target) => {
            if let Scalar_Value::U128(value) = scalar {
                **target = *value;
                return true;
            }
            if let Scalar_Value::I128(value) = scalar {
                if *value >= 0 {
                    **target = *value as u128;
                    return true;
                }
                return false;
            }
            return false;
        }
        Field_Value::Uint(target) => {
            if let Scalar_Value::U128(value) = scalar {
                if *value <= u64::MAX as u128 {
                    **target = *value as u64;
                    return true;
                }
                return false;
            }
            if let Scalar_Value::I128(value) = scalar {
                if *value >= 0 && *value <= u64::MAX as i128 {
                    **target = *value as u64;
                    return true;
                }
                return false;
            }
            return false;
        }
        Field_Value::Uintptr(target) => {
            if let Scalar_Value::U128(value) = scalar {
                if *value <= usize::MAX as u128 {
                    **target = *value as usize;
                    return true;
                }
                return false;
            }
            if let Scalar_Value::I128(value) = scalar {
                if *value >= 0 && *value <= usize::MAX as i128 {
                    **target = *value as usize;
                    return true;
                }
                return false;
            }
            return false;
        }
        Field_Value::F16(target) => {
            if let Scalar_Value::F64(value) = scalar {
                **target = f16::from_f64(*value);
                return true;
            }
            return false;
        }
        Field_Value::F32(target) => {
            if let Scalar_Value::F64(value) = scalar {
                **target = *value as f32;
                return true;
            }
            return false;
        }
        Field_Value::F64(target) => {
            if let Scalar_Value::F64(value) = scalar {
                **target = *value;
                return true;
            }
            return false;
        }
        Field_Value::Rune(target) => {
            if let Scalar_Value::Rune(value) = scalar {
                **target = *value;
                return true;
            }
            return false;
        }
        Field_Value::String(target) => {
            if let Scalar_Value::String(value) = scalar {
                **target = value.clone();
                return true;
            }
            return false;
        }
        Field_Value::CString(target) => {
            if let Scalar_Value::String(value) = scalar {
                **target = value.clone();
                return true;
            }
            return false;
        }
        Field_Value::Color_Mode(target) => {
            if let Scalar_Value::Color_Mode(value) = scalar {
                **target = *value;
                return true;
            }
            return false;
        }
        Field_Value::File(target) => {
            if let Scalar_Value::File(slot) = scalar {
                match slot.take() {
                    Some(file) => {
                        **target = Some(file);
                        return true;
                    }
                    None => return false,
                }
            }
            return false;
        }
        Field_Value::Complex32(target) => {
            if let Scalar_Value::Complex128(value) = scalar {
                **target = complex32 {
                    real: f16::from_f64(value.real),
                    imag: f16::from_f64(value.imag),
                };
                return true;
            }
            return false;
        }
        Field_Value::Complex64(target) => {
            if let Scalar_Value::Complex128(value) = scalar {
                **target = complex64 {
                    real: value.real as f32,
                    imag: value.imag as f32,
                };
                return true;
            }
            return false;
        }
        Field_Value::Complex128(target) => {
            if let Scalar_Value::Complex128(value) = scalar {
                **target = *value;
                return true;
            }
            return false;
        }
        Field_Value::Quaternion64(target) => {
            if let Scalar_Value::Quaternion256(value) = scalar {
                **target = quaternion64 {
                    real: f16::from_f64(value.real),
                    imag: f16::from_f64(value.imag),
                    jmag: f16::from_f64(value.jmag),
                    kmag: f16::from_f64(value.kmag),
                };
                return true;
            }
            return false;
        }
        Field_Value::Quaternion128(target) => {
            if let Scalar_Value::Quaternion256(value) = scalar {
                **target = quaternion128 {
                    real: value.real as f32,
                    imag: value.imag as f32,
                    jmag: value.jmag as f32,
                    kmag: value.kmag as f32,
                };
                return true;
            }
            return false;
        }
        Field_Value::Quaternion256(target) => {
            if let Scalar_Value::Quaternion256(value) = scalar {
                **target = *value;
                return true;
            }
            return false;
        }
        Field_Value::Enum(access) => {
            if let Scalar_Value::Enum(value) = scalar {
                return access.value.assign_i128(*value);
            }
            return false;
        }
        Field_Value::Array(_) => return false,
        Field_Value::Map(_) => return false,
        Field_Value::Custom(_) => return false,
        Field_Value::Time(target) => {
            if let Scalar_Value::Time(value) = scalar {
                **target = *value;
                return true;
            }
            return false;
        }
        Field_Value::DateTime(target) => {
            if let Scalar_Value::DateTime(value) = scalar {
                **target = *value;
                return true;
            }
            return false;
        }
        Field_Value::Host_Or_Endpoint(target) => {
            if let Scalar_Value::Host_Or_Endpoint(value) = scalar {
                **target = value.clone();
                return true;
            }
            return false;
        }
    }
}

fn parse_enum_field(
    field: &mut Field_Value<'_>,
    value: &str,
    descriptor: &Enum_Descriptor,
) -> Result<(), Error> {
    match parse_enum_value(descriptor, value) {
        Some(enum_value) => {
            let mut scalar = Scalar_Value::Enum(enum_value);
            if assign_scalar(field, &mut scalar) {
                return Ok(());
            }
            return Err(parse_error(Parse_Error_Reason::Unsupported_Type, ""));
        }
        None => {
            return Err(parse_error_string(
                Parse_Error_Reason::Bad_Value,
                format!(
                    "Invalid value name. Valid names are: {}",
                    enum_names_text(descriptor)
                ),
            ));
        }
    }
}

fn open_file_for_flag(filename: &str, args_tag: &str) -> Result<File, Error> {
    let mut flags = File_Flags::default();
    let file_subtag = get_subtag(args_tag, SUBTAG_FILE);
    if file_subtag.1 {
        let bytes = file_subtag.0.as_bytes();
        let mut i: usize = 0;
        while i < bytes.len() {
            match bytes[i] {
                b'r' => flags.read = true,
                b'w' => flags.write = true,
                b'c' => flags.create = true,
                b'a' => flags.append = true,
                b't' => flags.trunc = true,
                _ => {}
            }
            i += 1;
        }
    }
    let mut octal_perms: u32 = 0o444;
    if flags.write {
        octal_perms |= 0o200;
    } else {
        flags.read = true;
    }
    let perms_subtag = get_subtag(args_tag, SUBTAG_PERMS);
    if perms_subtag.1 {
        match crate::scalar::parse_u64_base(perms_subtag.0, 8) {
            Some(value) => octal_perms = value as u32,
            None => {}
        }
    }
    let perms = octal_perms;
    let mut options = OpenOptions::new();
    options.read(flags.read);
    options.write(flags.write);
    options.create(flags.create);
    options.append(flags.append);
    options.truncate(flags.trunc);
    if flags.append {
        options.write(true);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(perms);
    }
    match options.open(filename) {
        Ok(file) => return Ok(file),
        Err(error) => {
            let errno = match error.raw_os_error() {
                Some(code) => code,
                None => 0,
            };
            return Err(Error::Open_File_Error(Open_File_Error {
                filename: filename.to_string(),
                errno,
                flags,
                perms,
            }));
        }
    }
}

fn dynamic_array_elem(field_type: &Field_Type) -> Option<&'static Field_Type> {
    match field_type {
        Field_Type::Dynamic_Array(elem) => return Some(*elem),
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
        | Field_Type::File
        | Field_Type::Complex32
        | Field_Type::Complex64
        | Field_Type::Complex128
        | Field_Type::Quaternion64
        | Field_Type::Quaternion128
        | Field_Type::Quaternion256
        | Field_Type::Enum(_)
        | Field_Type::Bit_Set(_)
        | Field_Type::Map(_)
        | Field_Type::Distinct(_)
        | Field_Type::Time
        | Field_Type::DateTime
        | Field_Type::Host_Or_Endpoint
        | Field_Type::Custom(_) => return None,
    }
}

fn parse_array_element(
    array: &mut Array_Access<'_>,
    value: &str,
    elem_type: &Field_Type,
    args_tag: &str,
    indistinct: bool,
) -> Result<(), Error> {
    match array {
        Array_Access::Bool(vec) => {
            let mut temp = false;
            {
                let mut field = Field_Value::Bool(&mut temp);
                match parse_and_set_field(&mut field, value, elem_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            vec.push(temp);
            return Ok(());
        }
        Array_Access::I8(vec) => {
            let mut temp: i8 = 0;
            {
                let mut field = Field_Value::I8(&mut temp);
                match parse_and_set_field(&mut field, value, elem_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            vec.push(temp);
            return Ok(());
        }
        Array_Access::I16(vec) => {
            let mut temp: i16 = 0;
            {
                let mut field = Field_Value::I16(&mut temp);
                match parse_and_set_field(&mut field, value, elem_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            vec.push(temp);
            return Ok(());
        }
        Array_Access::I32(vec) => {
            let mut temp: i32 = 0;
            {
                let mut field = Field_Value::I32(&mut temp);
                match parse_and_set_field(&mut field, value, elem_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            vec.push(temp);
            return Ok(());
        }
        Array_Access::I64(vec) => {
            let mut temp: i64 = 0;
            {
                let mut field = Field_Value::I64(&mut temp);
                match parse_and_set_field(&mut field, value, elem_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            vec.push(temp);
            return Ok(());
        }
        Array_Access::I128(vec) => {
            let mut temp: i128 = 0;
            {
                let mut field = Field_Value::I128(&mut temp);
                match parse_and_set_field(&mut field, value, elem_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            vec.push(temp);
            return Ok(());
        }
        Array_Access::U8(vec) => {
            let mut temp: u8 = 0;
            {
                let mut field = Field_Value::U8(&mut temp);
                match parse_and_set_field(&mut field, value, elem_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            vec.push(temp);
            return Ok(());
        }
        Array_Access::U16(vec) => {
            let mut temp: u16 = 0;
            {
                let mut field = Field_Value::U16(&mut temp);
                match parse_and_set_field(&mut field, value, elem_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            vec.push(temp);
            return Ok(());
        }
        Array_Access::U32(vec) => {
            let mut temp: u32 = 0;
            {
                let mut field = Field_Value::U32(&mut temp);
                match parse_and_set_field(&mut field, value, elem_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            vec.push(temp);
            return Ok(());
        }
        Array_Access::U64(vec) => {
            let mut temp: u64 = 0;
            {
                let mut field = Field_Value::U64(&mut temp);
                match parse_and_set_field(&mut field, value, elem_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            vec.push(temp);
            return Ok(());
        }
        Array_Access::U128(vec) => {
            let mut temp: u128 = 0;
            {
                let mut field = Field_Value::U128(&mut temp);
                match parse_and_set_field(&mut field, value, elem_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            vec.push(temp);
            return Ok(());
        }
        Array_Access::Usize(vec) => {
            let mut temp: usize = 0;
            {
                let mut field = Field_Value::Uintptr(&mut temp);
                match parse_and_set_field(&mut field, value, elem_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            vec.push(temp);
            return Ok(());
        }
        Array_Access::F16(vec) => {
            let mut temp = f16::default();
            {
                let mut field = Field_Value::F16(&mut temp);
                match parse_and_set_field(&mut field, value, elem_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            vec.push(temp);
            return Ok(());
        }
        Array_Access::F32(vec) => {
            let mut temp: f32 = 0.0;
            {
                let mut field = Field_Value::F32(&mut temp);
                match parse_and_set_field(&mut field, value, elem_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            vec.push(temp);
            return Ok(());
        }
        Array_Access::F64(vec) => {
            let mut temp: f64 = 0.0;
            {
                let mut field = Field_Value::F64(&mut temp);
                match parse_and_set_field(&mut field, value, elem_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            vec.push(temp);
            return Ok(());
        }
        Array_Access::Rune(vec) => {
            let mut temp: char = '\0';
            {
                let mut field = Field_Value::Rune(&mut temp);
                match parse_and_set_field(&mut field, value, elem_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            vec.push(temp);
            return Ok(());
        }
        Array_Access::String(vec) => {
            let mut temp = String::new();
            {
                let mut field = Field_Value::String(&mut temp);
                match parse_and_set_field(&mut field, value, elem_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            vec.push(temp);
            return Ok(());
        }
    }
}

fn parse_map_value(
    map: &mut Map_Access<'_>,
    key: &str,
    value: &str,
    value_type: &Field_Type,
    args_tag: &str,
    indistinct: bool,
) -> Result<(), Error> {
    match map {
        Map_Access::String(map_ref) => {
            let mut temp = String::new();
            {
                let mut field = Field_Value::String(&mut temp);
                match parse_and_set_field(&mut field, value, value_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            map_ref.insert(key.to_string(), temp);
            return Ok(());
        }
        Map_Access::I8(map_ref) => {
            let mut temp: i8 = 0;
            {
                let mut field = Field_Value::I8(&mut temp);
                match parse_and_set_field(&mut field, value, value_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            map_ref.insert(key.to_string(), temp);
            return Ok(());
        }
        Map_Access::I16(map_ref) => {
            let mut temp: i16 = 0;
            {
                let mut field = Field_Value::I16(&mut temp);
                match parse_and_set_field(&mut field, value, value_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            map_ref.insert(key.to_string(), temp);
            return Ok(());
        }
        Map_Access::I32(map_ref) => {
            let mut temp: i32 = 0;
            {
                let mut field = Field_Value::I32(&mut temp);
                match parse_and_set_field(&mut field, value, value_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            map_ref.insert(key.to_string(), temp);
            return Ok(());
        }
        Map_Access::I64(map_ref) => {
            let mut temp: i64 = 0;
            {
                let mut field = Field_Value::I64(&mut temp);
                match parse_and_set_field(&mut field, value, value_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            map_ref.insert(key.to_string(), temp);
            return Ok(());
        }
        Map_Access::I128(map_ref) => {
            let mut temp: i128 = 0;
            {
                let mut field = Field_Value::I128(&mut temp);
                match parse_and_set_field(&mut field, value, value_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            map_ref.insert(key.to_string(), temp);
            return Ok(());
        }
        Map_Access::U8(map_ref) => {
            let mut temp: u8 = 0;
            {
                let mut field = Field_Value::U8(&mut temp);
                match parse_and_set_field(&mut field, value, value_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            map_ref.insert(key.to_string(), temp);
            return Ok(());
        }
        Map_Access::U16(map_ref) => {
            let mut temp: u16 = 0;
            {
                let mut field = Field_Value::U16(&mut temp);
                match parse_and_set_field(&mut field, value, value_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            map_ref.insert(key.to_string(), temp);
            return Ok(());
        }
        Map_Access::U32(map_ref) => {
            let mut temp: u32 = 0;
            {
                let mut field = Field_Value::U32(&mut temp);
                match parse_and_set_field(&mut field, value, value_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            map_ref.insert(key.to_string(), temp);
            return Ok(());
        }
        Map_Access::U64(map_ref) => {
            let mut temp: u64 = 0;
            {
                let mut field = Field_Value::U64(&mut temp);
                match parse_and_set_field(&mut field, value, value_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            map_ref.insert(key.to_string(), temp);
            return Ok(());
        }
        Map_Access::U128(map_ref) => {
            let mut temp: u128 = 0;
            {
                let mut field = Field_Value::U128(&mut temp);
                match parse_and_set_field(&mut field, value, value_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            map_ref.insert(key.to_string(), temp);
            return Ok(());
        }
        Map_Access::Usize(map_ref) => {
            let mut temp: usize = 0;
            {
                let mut field = Field_Value::Uintptr(&mut temp);
                match parse_and_set_field(&mut field, value, value_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            map_ref.insert(key.to_string(), temp);
            return Ok(());
        }
        Map_Access::Bool(map_ref) => {
            let mut temp = false;
            {
                let mut field = Field_Value::Bool(&mut temp);
                match parse_and_set_field(&mut field, value, value_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            map_ref.insert(key.to_string(), temp);
            return Ok(());
        }
        Map_Access::F16(map_ref) => {
            let mut temp = f16::default();
            {
                let mut field = Field_Value::F16(&mut temp);
                match parse_and_set_field(&mut field, value, value_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            map_ref.insert(key.to_string(), temp);
            return Ok(());
        }
        Map_Access::F32(map_ref) => {
            let mut temp: f32 = 0.0;
            {
                let mut field = Field_Value::F32(&mut temp);
                match parse_and_set_field(&mut field, value, value_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            map_ref.insert(key.to_string(), temp);
            return Ok(());
        }
        Map_Access::F64(map_ref) => {
            let mut temp: f64 = 0.0;
            {
                let mut field = Field_Value::F64(&mut temp);
                match parse_and_set_field(&mut field, value, value_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            map_ref.insert(key.to_string(), temp);
            return Ok(());
        }
        Map_Access::Rune(map_ref) => {
            let mut temp: char = '\0';
            {
                let mut field = Field_Value::Rune(&mut temp);
                match parse_and_set_field(&mut field, value, value_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            map_ref.insert(key.to_string(), temp);
            return Ok(());
        }
        Map_Access::Array_I64(map_ref) => {
            let elem_type = match dynamic_array_elem(value_type) {
                Some(value_type_ref) => value_type_ref,
                None => return Err(parse_error(Parse_Error_Reason::Unsupported_Type, "")),
            };
            let mut temp: i64 = 0;
            {
                let mut field = Field_Value::I64(&mut temp);
                match parse_and_set_field(&mut field, value, elem_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            let key_string = key.to_string();
            if !map_ref.contains_key(&key_string) {
                map_ref.insert(key_string.clone(), Vec::new());
            }
            match map_ref.get_mut(&key_string) {
                Some(vec) => {
                    vec.push(temp);
                    return Ok(());
                }
                None => return Err(parse_error(Parse_Error_Reason::Unsupported_Type, "")),
            }
        }
        Map_Access::Array_String(map_ref) => {
            let elem_type = match dynamic_array_elem(value_type) {
                Some(value_type_ref) => value_type_ref,
                None => return Err(parse_error(Parse_Error_Reason::Unsupported_Type, "")),
            };
            let mut temp = String::new();
            {
                let mut field = Field_Value::String(&mut temp);
                match parse_and_set_field(&mut field, value, elem_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            let key_string = key.to_string();
            if !map_ref.contains_key(&key_string) {
                map_ref.insert(key_string.clone(), Vec::new());
            }
            match map_ref.get_mut(&key_string) {
                Some(vec) => {
                    vec.push(temp);
                    return Ok(());
                }
                None => return Err(parse_error(Parse_Error_Reason::Unsupported_Type, "")),
            }
        }
        Map_Access::Array_Rune(map_ref) => {
            let elem_type = match dynamic_array_elem(value_type) {
                Some(value_type_ref) => value_type_ref,
                None => return Err(parse_error(Parse_Error_Reason::Unsupported_Type, "")),
            };
            let mut temp: char = '\0';
            {
                let mut field = Field_Value::Rune(&mut temp);
                match parse_and_set_field(&mut field, value, elem_type, args_tag, indistinct) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            let key_string = key.to_string();
            if !map_ref.contains_key(&key_string) {
                map_ref.insert(key_string.clone(), Vec::new());
            }
            match map_ref.get_mut(&key_string) {
                Some(vec) => {
                    vec.push(temp);
                    return Ok(());
                }
                None => return Err(parse_error(Parse_Error_Reason::Unsupported_Type, "")),
            }
        }
    }
}

pub(crate) fn parse_and_set_field(
    field: &mut Field_Value<'_>,
    value: &str,
    field_type: &Field_Type,
    args_tag: &str,
    indistinct: bool,
) -> Result<(), Error> {
    match field_type {
        Field_Type::Bool | Field_Type::B8 | Field_Type::B16 | Field_Type::B32 | Field_Type::B64 => {
            let parsed = match parse_bool_value(value) {
                Some(result) => result,
                None => return Err(parse_error(Parse_Error_Reason::Bad_Value, "")),
            };
            let mut scalar = Scalar_Value::Bool(parsed);
            if assign_scalar(field, &mut scalar) {
                return Ok(());
            }
            return Err(parse_error(Parse_Error_Reason::Unsupported_Type, ""));
        }
        Field_Type::I8
        | Field_Type::I16
        | Field_Type::I32
        | Field_Type::I64
        | Field_Type::I128
        | Field_Type::Int => {
            let parsed = match parse_i128_value(value) {
                Some(result) => result,
                None => return Err(parse_error(Parse_Error_Reason::Bad_Value, "")),
            };
            let mut scalar = Scalar_Value::I128(parsed);
            if assign_scalar(field, &mut scalar) {
                return Ok(());
            }
            return Err(parse_error(Parse_Error_Reason::Bad_Value, ""));
        }
        Field_Type::U8
        | Field_Type::U16
        | Field_Type::U32
        | Field_Type::U64
        | Field_Type::U128
        | Field_Type::Uint
        | Field_Type::Uintptr => {
            let parsed = match parse_u128_value(value) {
                Some(result) => result,
                None => return Err(parse_error(Parse_Error_Reason::Bad_Value, "")),
            };
            let mut scalar = Scalar_Value::U128(parsed);
            if assign_scalar(field, &mut scalar) {
                return Ok(());
            }
            return Err(parse_error(Parse_Error_Reason::Bad_Value, ""));
        }
        Field_Type::F16 | Field_Type::F32 | Field_Type::F64 => {
            let parsed = match parse_f64_full(value) {
                Some(result) => result,
                None => return Err(parse_error(Parse_Error_Reason::Bad_Value, "")),
            };
            let mut scalar = Scalar_Value::F64(parsed);
            if assign_scalar(field, &mut scalar) {
                return Ok(());
            }
            return Err(parse_error(Parse_Error_Reason::Unsupported_Type, ""));
        }
        Field_Type::Rune => {
            let parsed = match parse_rune_value(value) {
                Some(result) => result,
                None => return Err(parse_error(Parse_Error_Reason::Bad_Value, "")),
            };
            let mut scalar = Scalar_Value::Rune(parsed);
            if assign_scalar(field, &mut scalar) {
                return Ok(());
            }
            return Err(parse_error(Parse_Error_Reason::Unsupported_Type, ""));
        }
        Field_Type::String | Field_Type::CString => {
            let mut scalar = Scalar_Value::String(value.to_string());
            if assign_scalar(field, &mut scalar) {
                return Ok(());
            }
            return Err(parse_error(Parse_Error_Reason::Unsupported_Type, ""));
        }
        Field_Type::Color_Mode => {
            match try_custom_type_setter(field, "Color_Mode", value, args_tag) {
                Setter_Outcome::Handled => return Ok(()),
                Setter_Outcome::Failed(message) => {
                    return Err(parse_error_string(Parse_Error_Reason::Bad_Value, message));
                }
                Setter_Outcome::Not_Handled => {}
            }
            let mode = match value {
                "never" | "Never" | "false" => Color_Mode::Never,
                "auto" | "Auto" | "true" => Color_Mode::Auto,
                "always" | "Always" => Color_Mode::Always,
                _ => {
                    return Err(parse_error(
                        Parse_Error_Reason::Bad_Value,
                        "Invalid color mode. Valid names are: never, auto, always.",
                    ));
                }
            };
            let mut scalar = Scalar_Value::Color_Mode(mode);
            if assign_scalar(field, &mut scalar) {
                return Ok(());
            }
            return Err(parse_error(Parse_Error_Reason::Unsupported_Type, ""));
        }
        Field_Type::File => {
            let file = match open_file_for_flag(value, args_tag) {
                Ok(result) => result,
                Err(error) => return Err(error),
            };
            let mut scalar = Scalar_Value::File(Some(file));
            if assign_scalar(field, &mut scalar) {
                return Ok(());
            }
            return Err(parse_error(Parse_Error_Reason::Unsupported_Type, ""));
        }
        Field_Type::Complex32 | Field_Type::Complex64 | Field_Type::Complex128 => {
            let parsed = match parse_complex128(value) {
                Some(result) => result,
                None => return Err(parse_error(Parse_Error_Reason::Bad_Value, "")),
            };
            let mut scalar = Scalar_Value::Complex128(parsed);
            if assign_scalar(field, &mut scalar) {
                return Ok(());
            }
            return Err(parse_error(Parse_Error_Reason::Unsupported_Type, ""));
        }
        Field_Type::Quaternion64 | Field_Type::Quaternion128 | Field_Type::Quaternion256 => {
            let parsed = match parse_quaternion256(value) {
                Some(result) => result,
                None => return Err(parse_error(Parse_Error_Reason::Bad_Value, "")),
            };
            let mut scalar = Scalar_Value::Quaternion256(parsed);
            if assign_scalar(field, &mut scalar) {
                return Ok(());
            }
            return Err(parse_error(Parse_Error_Reason::Unsupported_Type, ""));
        }
        Field_Type::Enum(descriptor) => {
            if descriptor.named {
                match try_custom_type_setter(field, descriptor.name, value, args_tag) {
                    Setter_Outcome::Handled => return Ok(()),
                    Setter_Outcome::Failed(message) => {
                        return Err(parse_error_string(Parse_Error_Reason::Bad_Value, message));
                    }
                    Setter_Outcome::Not_Handled => {}
                }
            }
            return parse_enum_field(field, value, descriptor);
        }
        Field_Type::Bit_Set(descriptor) => {
            let parsed = match parse_bit_set_value(descriptor, value) {
                Ok(result) => result,
                Err(message) => {
                    return Err(parse_error_string(Parse_Error_Reason::Bad_Value, message));
                }
            };
            let mut scalar = Scalar_Value::U128(parsed);
            if assign_scalar(field, &mut scalar) {
                return Ok(());
            }
            return Err(parse_error(Parse_Error_Reason::Bad_Value, ""));
        }
        Field_Type::Dynamic_Array(elem_type) => {
            if let Field_Value::Array(access) = field {
                return parse_array_element(access, value, elem_type, args_tag, indistinct);
            }
            return Err(parse_error(Parse_Error_Reason::Unsupported_Type, ""));
        }
        Field_Type::Map(_) => {
            return Err(parse_error(Parse_Error_Reason::Unsupported_Type, ""));
        }
        Field_Type::Distinct(descriptor) => {
            let name = descriptor.name;
            let base = descriptor.base;
            match try_custom_type_setter(field, name, value, args_tag) {
                Setter_Outcome::Handled => return Ok(()),
                Setter_Outcome::Failed(message) => {
                    return Err(parse_error_string(Parse_Error_Reason::Bad_Value, message));
                }
                Setter_Outcome::Not_Handled => {}
            }
            if let Field_Type::Enum(descriptor) = base {
                return parse_enum_field(field, value, descriptor);
            }
            if indistinct {
                return parse_and_set_field(field, value, base, args_tag, indistinct);
            }
            return Err(parse_error(Parse_Error_Reason::Unsupported_Type, ""));
        }
        Field_Type::Time => {
            match try_custom_type_setter(field, "time.Time", value, args_tag) {
                Setter_Outcome::Handled => return Ok(()),
                Setter_Outcome::Failed(message) => {
                    return Err(parse_error_string(Parse_Error_Reason::Bad_Value, message));
                }
                Setter_Outcome::Not_Handled => {}
            }
            let parsed = match parse_time(value) {
                Some(result) => result,
                None => {
                    return Err(parse_error(
                        Parse_Error_Reason::Bad_Value,
                        GENERIC_RFC_3339_ERROR,
                    ));
                }
            };
            let mut scalar = Scalar_Value::Time(parsed);
            if assign_scalar(field, &mut scalar) {
                return Ok(());
            }
            return Err(parse_error(Parse_Error_Reason::Unsupported_Type, ""));
        }
        Field_Type::DateTime => {
            match try_custom_type_setter(field, "datetime.DateTime", value, args_tag) {
                Setter_Outcome::Handled => return Ok(()),
                Setter_Outcome::Failed(message) => {
                    return Err(parse_error_string(Parse_Error_Reason::Bad_Value, message));
                }
                Setter_Outcome::Not_Handled => {}
            }
            let parsed = match parse_datetime(value) {
                Some(result) => result,
                None => {
                    return Err(parse_error(
                        Parse_Error_Reason::Bad_Value,
                        GENERIC_RFC_3339_ERROR,
                    ));
                }
            };
            let mut scalar = Scalar_Value::DateTime(parsed);
            if assign_scalar(field, &mut scalar) {
                return Ok(());
            }
            return Err(parse_error(Parse_Error_Reason::Unsupported_Type, ""));
        }
        Field_Type::Host_Or_Endpoint => {
            match try_custom_type_setter(field, "net.Host_Or_Endpoint", value, args_tag) {
                Setter_Outcome::Handled => return Ok(()),
                Setter_Outcome::Failed(message) => {
                    return Err(parse_error_string(Parse_Error_Reason::Bad_Value, message));
                }
                Setter_Outcome::Not_Handled => {}
            }
            let parsed = match parse_host_or_endpoint(value) {
                Some(result) => result,
                None => {
                    return Err(parse_error(
                        Parse_Error_Reason::Bad_Value,
                        "Invalid Host/Endpoint.",
                    ));
                }
            };
            let mut scalar = Scalar_Value::Host_Or_Endpoint(parsed);
            if assign_scalar(field, &mut scalar) {
                return Ok(());
            }
            return Err(parse_error(Parse_Error_Reason::Unsupported_Type, ""));
        }
        Field_Type::Custom(descriptor) => {
            match try_custom_type_setter(field, descriptor.type_name, value, args_tag) {
                Setter_Outcome::Handled => return Ok(()),
                Setter_Outcome::Failed(message) => {
                    return Err(parse_error_string(Parse_Error_Reason::Bad_Value, message));
                }
                Setter_Outcome::Not_Handled => {
                    return Err(parse_error(Parse_Error_Reason::Unsupported_Type, ""));
                }
            }
        }
    }
}

pub(crate) fn parse_map_entry(
    map: &mut Map_Access<'_>,
    key: &str,
    value: &str,
    value_type: &Field_Type,
    args_tag: &str,
    indistinct: bool,
) -> Result<(), Error> {
    return parse_map_value(map, key, value, value_type, args_tag, indistinct);
}

pub(crate) fn array_len(access: &Array_Access<'_>) -> usize {
    match access {
        Array_Access::Bool(vec) => return vec.len(),
        Array_Access::I8(vec) => return vec.len(),
        Array_Access::I16(vec) => return vec.len(),
        Array_Access::I32(vec) => return vec.len(),
        Array_Access::I64(vec) => return vec.len(),
        Array_Access::I128(vec) => return vec.len(),
        Array_Access::U8(vec) => return vec.len(),
        Array_Access::U16(vec) => return vec.len(),
        Array_Access::U32(vec) => return vec.len(),
        Array_Access::U64(vec) => return vec.len(),
        Array_Access::U128(vec) => return vec.len(),
        Array_Access::Usize(vec) => return vec.len(),
        Array_Access::F16(vec) => return vec.len(),
        Array_Access::F32(vec) => return vec.len(),
        Array_Access::F64(vec) => return vec.len(),
        Array_Access::Rune(vec) => return vec.len(),
        Array_Access::String(vec) => return vec.len(),
    }
}

pub(crate) fn field_array_len(field: &Field_Value<'_>) -> Option<usize> {
    if let Field_Value::Array(access) = field {
        return Some(array_len(access));
    }
    return None;
}
