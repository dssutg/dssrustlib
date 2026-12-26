//! Argument parsing, assignment, and validation.

use crate::convert::{field_array_len, parse_and_set_field, parse_map_entry};
use crate::errors::{Error, Help_Request, Parse_Error, Parse_Error_Reason, Validation_Error};
use crate::scalar::parse_u64_base;
use crate::schema::{
    get_custom_flag_checker, Field_Descriptor, Field_Type, Field_Value, Flags_Model, Schema,
};
use crate::{
    INTERNAL_OVERFLOW_FLAG, RESERVED_HELP_FLAG, RESERVED_HELP_FLAG_SHORT, SUBTAG_COLOR,
    SUBTAG_FILE, SUBTAG_HIDDEN, SUBTAG_INDISTINCT, SUBTAG_MANIFOLD, SUBTAG_NAME, SUBTAG_PERMS,
    SUBTAG_POS, SUBTAG_REQUIRED, SUBTAG_SHORT,
};

/// The argument parsing style.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parsing_Style {
    ///
    Colon,
    /// UNIX-style: `-f`, bundled shorts (`-abc`), `--flag`, `--flag=argument`, `--flag argument`.
    Unix,
}

/// Returns the value for a subtag inside an `args` tag string.
/// This is useful for custom type setters and custom flag checkers that need to inspect the raw `args` tag.
pub fn get_subtag<'a>(tag: &'a str, id: &str) -> (&'a str, bool) {
    if tag.is_empty() {
        return ("", false);
    }
    let bytes = tag.as_bytes();
    let mut start: usize = 0;
    loop {
        let mut end = start;
        while end < bytes.len() && bytes[end] != b',' {
            end += 1;
        }
        let subtag = &tag[start..end];
        let subtag_bytes = subtag.as_bytes();
        let mut equals: Option<usize> = None;
        let mut i: usize = 0;
        while i < subtag_bytes.len() {
            if subtag_bytes[i] == b'=' {
                equals = Some(i);
                break;
            }
            i += 1;
        }
        match equals {
            Some(index) => {
                if &subtag[..index] == id {
                    return (&subtag[index + 1..], true);
                }
            }
            None => {
                if subtag == id {
                    return ("", true);
                }
            }
        }
        if end == bytes.len() {
            break;
        }
        start = end + 1;
    }
    return ("", false);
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

fn field_args_tag(descriptor: &Field_Descriptor) -> String {
    match descriptor.args_tag {
        Some(tag) => return tag.to_string(),
        None => {}
    }
    let mut tag = String::new();
    let mut first = true;
    if let Some(name) = descriptor.name {
        if !first {
            tag.push(',');
        }
        first = false;
        tag.push_str(SUBTAG_NAME);
        tag.push('=');
        tag.push_str(name);
    }
    if let Some(short) = descriptor.short {
        if !first {
            tag.push(',');
        }
        first = false;
        tag.push_str(SUBTAG_SHORT);
        tag.push('=');
        tag.push_str(short);
    }
    if let Some(pos) = descriptor.pos {
        if !first {
            tag.push(',');
        }
        first = false;
        tag.push_str(SUBTAG_POS);
        tag.push('=');
        tag.push_str(&format!("{}", pos));
    }
    if let Some(required) = descriptor.required {
        if !first {
            tag.push(',');
        }
        first = false;
        tag.push_str(SUBTAG_REQUIRED);
        if !required.is_empty() {
            tag.push('=');
            tag.push_str(required);
        }
    }
    if descriptor.hidden {
        if !first {
            tag.push(',');
        }
        first = false;
        tag.push_str(SUBTAG_HIDDEN);
    }
    if let Some(manifold) = descriptor.manifold {
        if !first {
            tag.push(',');
        }
        first = false;
        tag.push_str(SUBTAG_MANIFOLD);
        if !manifold.is_empty() {
            tag.push('=');
            tag.push_str(manifold);
        }
    }
    if let Some(file) = descriptor.file {
        if !first {
            tag.push(',');
        }
        first = false;
        tag.push_str(SUBTAG_FILE);
        tag.push('=');
        tag.push_str(file);
    }
    if let Some(perms) = descriptor.perms {
        if !first {
            tag.push(',');
        }
        first = false;
        tag.push_str(SUBTAG_PERMS);
        tag.push('=');
        tag.push_str(perms);
    }
    if descriptor.indistinct {
        if !first {
            tag.push(',');
        }
        first = false;
        tag.push_str(SUBTAG_INDISTINCT);
    }
    if descriptor.color {
        if !first {
            tag.push(',');
        }
        tag.push_str(SUBTAG_COLOR);
    }
    return tag;
}

pub(crate) fn get_field_name(descriptor: &Field_Descriptor) -> String {
    match descriptor.name {
        Some(name) => return name.to_string(),
        None => return descriptor.field_name.replace('_', "-"),
    }
}

pub(crate) fn get_field_short(descriptor: &Field_Descriptor) -> Option<&'static str> {
    return descriptor.short;
}

pub(crate) fn get_field_pos(descriptor: &Field_Descriptor) -> Option<usize> {
    return descriptor.pos;
}

fn get_field_by_name(schema: &Schema, name: &str) -> Result<usize, Error> {
    let mut i: usize = 0;
    while i < schema.fields.len() {
        let field_name = get_field_name(&schema.fields[i]);
        if field_name == name {
            return Ok(i);
        }
        i += 1;
    }
    return Err(parse_error_string(
        Parse_Error_Reason::Missing_Flag,
        format!("Unable to find any flag named `{}`.", name),
    ));
}

fn get_field_by_short(schema: &Schema, name: &str) -> Option<usize> {
    let mut i: usize = 0;
    while i < schema.fields.len() {
        match get_field_short(&schema.fields[i]) {
            Some(short) => {
                if short == name {
                    return Some(i);
                }
            }
            None => {}
        }
        i += 1;
    }
    return None;
}

fn get_field_by_pos(schema: &Schema, pos: usize) -> Option<usize> {
    let mut i: usize = 0;
    while i < schema.fields.len() {
        match get_field_pos(&schema.fields[i]) {
            Some(field_pos) => {
                if field_pos == pos {
                    return Some(i);
                }
            }
            None => {}
        }
        i += 1;
    }
    return None;
}

fn map_types(field_type: &Field_Type) -> Option<(&'static Field_Type, &'static Field_Type)> {
    match field_type {
        Field_Type::Map(descriptor) => return Some((descriptor.key, descriptor.value)),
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
        | Field_Type::Dynamic_Array(_)
        | Field_Type::Distinct(_)
        | Field_Type::Time
        | Field_Type::DateTime
        | Field_Type::Host_Or_Endpoint
        | Field_Type::Custom(_) => return None,
    }
}

fn parse_requirements(str: &str) -> (usize, usize, bool) {
    if str.is_empty() {
        return (1, usize::MAX, true);
    }
    let bytes = str.as_bytes();
    let mut less_than: Option<usize> = None;
    let mut i: usize = 0;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            less_than = Some(i);
            break;
        }
        i += 1;
    }
    match less_than {
        Some(index) => {
            if str.len() == 1 {
                return (0, 0, false);
            }
            let left = &str[..index];
            let right = &str[index + 1..];
            let mut minimum: usize = 0;
            let maximum: usize;
            if !left.is_empty() {
                match parse_u64_base(left, 10) {
                    Some(value) => minimum = value as usize,
                    None => return (0, 0, false),
                }
            }
            if !right.is_empty() {
                match parse_u64_base(right, 10) {
                    Some(value) => maximum = value as usize,
                    None => return (0, 0, false),
                }
            } else {
                maximum = usize::MAX;
            }
            return (minimum, maximum, true);
        }
        None => match parse_u64_base(str, 10) {
            Some(value) => return (value as usize, usize::MAX, true),
            None => return (0, 0, false),
        },
    }
}

fn first_rune_width(s: &str) -> usize {
    let mut chars = s.chars();
    match chars.next() {
        Some(value) => return value.len_utf8(),
        None => return 0,
    }
}

fn bit_get(bits: &Vec<bool>, index: usize) -> bool {
    if index < bits.len() {
        return bits[index];
    }
    return false;
}

fn bit_set(bits: &mut Vec<bool>, index: usize, value: bool) {
    while bits.len() <= index {
        bits.push(false);
    }
    bits[index] = value;
    return;
}

struct Parser {
    fields_set: Vec<bool>,
    filled_pos: Vec<bool>,
}

fn validate_structure(schema: &Schema, style: Parsing_Style) {
    let mut field_index: usize = 0;
    while field_index < schema.fields.len() {
        let descriptor = &schema.fields[field_index];
        let field_type = descriptor.field_type;

        if style == Parsing_Style::Unix && matches!(field_type, Field_Type::Map(_)) {
            panic!(
                "{}.{} is a map type, and these are not supported in UNIX-style parsing mode.",
                schema.type_name, descriptor.field_name
            );
        }

        if descriptor.field_name == RESERVED_HELP_FLAG
            || descriptor.field_name == RESERVED_HELP_FLAG_SHORT
        {
            panic!(
                "{}.{} is using a reserved name.",
                schema.type_name, descriptor.field_name
            );
        }

        if descriptor.color && !matches!(field_type, Field_Type::Color_Mode) {
            panic!(
                "{}.{} has `{}` defined, but it must be a `flags.Color_Mode` field.",
                schema.type_name, descriptor.field_name, SUBTAG_COLOR
            );
        }

        match descriptor.name {
            Some(name) => {
                if name.is_empty() {
                    panic!(
                        "{}.{} has a zero-length `{}`.",
                        schema.type_name, descriptor.field_name, SUBTAG_NAME
                    );
                }
                if name.contains(' ') {
                    panic!(
                        "{}.{} has a `{}` with spaces in it.",
                        schema.type_name, descriptor.field_name, SUBTAG_NAME
                    );
                }
                if name == RESERVED_HELP_FLAG || name == RESERVED_HELP_FLAG_SHORT {
                    panic!(
                        "{}.{} is using a reserved name.",
                        schema.type_name, descriptor.field_name
                    );
                }
            }
            None => {}
        }

        if style == Parsing_Style::Unix {
            match descriptor.short {
                Some(short) => {
                    if short.chars().count() != 1 {
                        panic!(
                            "{}.{} has `{}` defined as {:?}, but it must contain exactly one character.",
                            schema.type_name, descriptor.field_name, SUBTAG_SHORT, short
                        );
                    }
                    if short == RESERVED_HELP_FLAG_SHORT {
                        panic!(
                            "{}.{} has `{}` defined as {:?}, but that short name is reserved.",
                            schema.type_name, descriptor.field_name, SUBTAG_SHORT, short
                        );
                    }
                    let mut other_index: usize = 0;
                    while other_index < field_index {
                        match get_field_short(&schema.fields[other_index]) {
                            Some(other_short) => {
                                if other_short == short {
                                    panic!(
                                        "{}.{} has `{}` defined as {:?}, but that short name has already been assigned to another flag.",
                                        schema.type_name, descriptor.field_name, SUBTAG_SHORT, short
                                    );
                                }
                            }
                            None => {}
                        }
                        other_index += 1;
                    }
                }
                None => {}
            }
        }

        match descriptor.pos {
            Some(pos_value) => {
                if matches!(field_type, Field_Type::Map(_)) {
                    panic!(
                        "{}.{} has `{}` defined, and this does not make sense on a map type.",
                        schema.type_name, descriptor.field_name, SUBTAG_POS
                    );
                }
                let mut other_index: usize = 0;
                while other_index < field_index {
                    match get_field_pos(&schema.fields[other_index]) {
                        Some(other_pos) => {
                            if other_pos == pos_value {
                                panic!(
                                    "{}.{} has `{}` set to #{}, but that position has already been assigned to another flag.",
                                    schema.type_name, descriptor.field_name, SUBTAG_POS, pos_value
                                );
                            }
                        }
                        None => {}
                    }
                    other_index += 1;
                }
            }
            None => {}
        }

        match descriptor.required {
            Some(requirement) => {
                if field_type.is_boolean() {
                    panic!(
                        "{}.{} is a required boolean. This is disallowed.",
                        schema.type_name, descriptor.field_name
                    );
                }
                if descriptor.field_name == INTERNAL_OVERFLOW_FLAG {
                    panic!(
                        "{}.{} is defined as required. This is disallowed.",
                        schema.type_name, descriptor.field_name
                    );
                }
                if !requirement.is_empty() {
                    let result = parse_requirements(requirement);
                    let required_min = result.0;
                    let required_max = result.1;
                    let ok = result.2;
                    if !ok {
                        panic!(
                            "{}.{} has `{}` defined as {:?}, but it cannot be parsed as a valid range.",
                            schema.type_name, descriptor.field_name, SUBTAG_REQUIRED, requirement
                        );
                    }
                    if matches!(field_type, Field_Type::Dynamic_Array(_)) {
                        if required_min == required_max {
                            panic!(
                                "{}.{} has `{}` defined as {:?}, but the minimum and maximum are the same. Increase the maximum by 1 for an exact number of arguments: ({}<{})",
                                schema.type_name,
                                descriptor.field_name,
                                SUBTAG_REQUIRED,
                                requirement,
                                required_min,
                                1 + required_max
                            );
                        }
                        if required_min > required_max {
                            panic!(
                                "{}.{} has `{}` defined as {:?}, but the minimum and maximum are swapped.",
                                schema.type_name, descriptor.field_name, SUBTAG_REQUIRED, requirement
                            );
                        }
                    } else {
                        panic!(
                            "{}.{} has `{}` defined as {:?}, but ranges are only supported on dynamic arrays.",
                            schema.type_name, descriptor.field_name, SUBTAG_REQUIRED, requirement
                        );
                    }
                }
            }
            None => {}
        }

        match descriptor.manifold {
            Some(length) => {
                if descriptor.pos.is_some() {
                    panic!(
                        "{}.{} has both `{}` and `{}` defined. This is disallowed.\n\tSuggestion: Use a dynamic array field named `{}` to accept unspecified positional arguments.",
                        schema.type_name,
                        descriptor.field_name,
                        SUBTAG_POS,
                        SUBTAG_MANIFOLD,
                        INTERNAL_OVERFLOW_FLAG
                    );
                }
                if !length.is_empty() {
                    match parse_u64_base(length, 10) {
                        Some(value) => {
                            if value == 0 {
                                panic!(
                                    "{}.{} has `{}` set to {}. It must be greater than zero.",
                                    schema.type_name, descriptor.field_name, SUBTAG_MANIFOLD, value
                                );
                            }
                            if value == 1 {
                                panic!(
                                    "{}.{} has `{}` set to 1. This is equivalent to not defining `{}`.",
                                    schema.type_name,
                                    descriptor.field_name,
                                    SUBTAG_MANIFOLD,
                                    SUBTAG_MANIFOLD
                                );
                            }
                        }
                        None => {}
                    }
                }
                if !matches!(field_type, Field_Type::Dynamic_Array(_)) {
                    panic!(
                        "{}.{} has `{}` defined, but this only makes sense on dynamic arrays.",
                        schema.type_name, descriptor.field_name, SUBTAG_MANIFOLD
                    );
                }
                if style == Parsing_Style::Colon {
                    panic!(
                        "{}.{} has `{}` defined, but this only makes sense in UNIX-style parsing mode.",
                        schema.type_name, descriptor.field_name, SUBTAG_MANIFOLD
                    );
                }
            }
            None => {}
        }

        if descriptor.file.is_some() && !field_type.contains_file() {
            panic!(
                "{}.{} has `{}` defined, but it is not nor does it contain an `^os.File` type.",
                schema.type_name, descriptor.field_name, SUBTAG_FILE
            );
        }
        if descriptor.perms.is_some() && !field_type.contains_file() {
            panic!(
                "{}.{} has `{}` defined, but it is not nor does it contain an `^os.File` type.",
                schema.type_name, descriptor.field_name, SUBTAG_PERMS
            );
        }

        match map_types(field_type) {
            Some(types) => {
                if !types.0.is_string() {
                    panic!(
                        "{}.{} is defined as a map[{}]. Only string types are currently supported as map keys.",
                        schema.type_name,
                        descriptor.field_name,
                        types.0.type_name()
                    );
                }
            }
            None => {}
        }

        field_index += 1;
    }
    return;
}

///
pub fn parse<M: Flags_Model>(model: &mut M, args: &[String]) -> Result<(), Error> {
    return parse_with_options(model, args, Parsing_Style::Colon, true, true);
}

/// Parses a slice of command-line arguments into an annotated model with explicit style, validation, and strictness options.
pub fn parse_with_options<M: Flags_Model>(
    model: &mut M,
    args: &[String],
    style: Parsing_Style,
    validate_args: bool,
    strict: bool,
) -> Result<(), Error> {
    let schema = M::schema();
    validate_structure(schema, style);
    let mut parser = Parser {
        fields_set: Vec::new(),
        filled_pos: Vec::new(),
    };
    let mut error: Option<Error> = None;

    match style {
        Parsing_Style::Colon => {
            let mut i: usize = 0;
            while i < args.len() {
                let result = parse_one_style_arg(model, schema, &mut parser, &args[i]);
                match result {
                    Ok(()) => {}
                    Err(value) => {
                        if strict {
                            return Err(value);
                        }
                        error = Some(value);
                    }
                }
                i += 1;
            }
        }
        Parsing_Style::Unix => {
            let mut i: usize = 0;
            while i < args.len() {
                let result = parse_one_unix_arg(model, schema, &mut parser, &args[i]);
                let mut future_args: usize = result.0;
                let current_flag = result.1;
                match result.2 {
                    Ok(()) => {}
                    Err(value) => {
                        if strict {
                            return Err(value);
                        }
                        error = Some(value);
                    }
                }
                let starting_future_args = future_args;
                while future_args > 0 {
                    i += 1;
                    if i == args.len() {
                        if future_args == starting_future_args {
                            return Err(parse_error_string(
                                Parse_Error_Reason::No_Value,
                                format!(
                                    "Expected a value for `{}` but none was given.",
                                    current_flag
                                ),
                            ));
                        }
                        break;
                    }
                    let set_result =
                        set_option(model, schema, &mut parser, &current_flag, &args[i]);
                    match set_result {
                        Ok(()) => {}
                        Err(value) => {
                            if strict {
                                return Err(value);
                            }
                            error = Some(value);
                        }
                    }
                    future_args -= 1;
                }
                i += 1;
            }
        }
    }

    match error {
        Some(value) => return Err(value),
        None => {}
    }
    if validate_args {
        return validate_arguments(model, schema, &parser);
    }
    return Ok(());
}

enum Assignment {
    Colon,
    Equals,
}

fn parse_one_style_arg<M: Flags_Model>(
    model: &mut M,
    schema: &'static Schema,
    parser: &mut Parser,
    arg: &str,
) -> Result<(), Error> {
    if arg.starts_with('-') {
        let mut rest = &arg[1..];
        let mut flag: &str = "";
        let mut assignment: Option<Assignment> = None;
        let bytes = rest.as_bytes();
        let mut i: usize = 0;
        while i < bytes.len() {
            let byte = bytes[i];
            if byte == b':' || byte == b'=' {
                flag = &rest[..i];
                rest = &rest[i + 1..];
                if byte == b':' {
                    assignment = Some(Assignment::Colon);
                } else {
                    assignment = Some(Assignment::Equals);
                }
                break;
            }
            i += 1;
        }
        match assignment {
            None => {
                if rest.is_empty() {
                    return Err(parse_error(
                        Parse_Error_Reason::No_Flag,
                        "No flag was given.",
                    ));
                }
                return set_style_flag(model, schema, parser, rest);
            }
            Some(Assignment::Colon) => {
                let result = set_option(model, schema, parser, flag, rest);
                match result {
                    Ok(()) => return Ok(()),
                    Err(value) => {
                        let rest_bytes = rest.as_bytes();
                        let mut equals: Option<usize> = None;
                        let mut j: usize = 0;
                        while j < rest_bytes.len() {
                            if rest_bytes[j] == b'=' {
                                equals = Some(j);
                                break;
                            }
                            j += 1;
                        }
                        match equals {
                            Some(index) => {
                                let key = &rest[..index];
                                let map_value = &rest[index + 1..];
                                return set_key_value(model, schema, parser, flag, key, map_value);
                            }
                            None => return Err(value),
                        }
                    }
                }
            }
            Some(Assignment::Equals) => {
                return set_option(model, schema, parser, flag, rest);
            }
        }
    }
    return push_positional(model, schema, parser, arg);
}

fn parse_one_unix_arg<M: Flags_Model>(
    model: &mut M,
    schema: &'static Schema,
    parser: &mut Parser,
    arg: &str,
) -> (usize, String, Result<(), Error>) {
    if arg.len() > 1 && arg.starts_with('-') {
        let mut rest = &arg[1..];
        let mut is_short = true;
        if rest.starts_with('-') {
            rest = &rest[1..];
            is_short = false;
            if rest.is_empty() {
                return (usize::MAX, INTERNAL_OVERFLOW_FLAG.to_string(), Ok(()));
            }
        }
        if is_short {
            return parse_unix_short_arg(model, schema, parser, rest);
        }
        let bytes = rest.as_bytes();
        let mut equals: Option<usize> = None;
        let mut i: usize = 0;
        while i < bytes.len() {
            if bytes[i] == b'=' {
                equals = Some(i);
                break;
            }
            i += 1;
        }
        match equals {
            Some(index) => {
                let flag = &rest[..index];
                let value = &rest[index + 1..];
                let result = set_option(model, schema, parser, flag, value);
                return (0, flag.to_string(), result);
            }
            None => {
                let current = rest.to_string();
                let result = set_unix_flag(model, schema, parser, rest);
                match result {
                    Ok(future) => return (future, current, Ok(())),
                    Err(value) => return (0, current, Err(value)),
                }
            }
        }
    }
    let result = push_positional(model, schema, parser, arg);
    return (0, String::new(), result);
}

fn parse_unix_short_arg<M: Flags_Model>(
    model: &mut M,
    schema: &'static Schema,
    parser: &mut Parser,
    arg: &str,
) -> (usize, String, Result<(), Error>) {
    let mut remaining = arg;
    let mut current_flag: String;
    while !remaining.is_empty() {
        let width = first_rune_width(remaining);
        let short = &remaining[..width];
        remaining = &remaining[width..];

        if short == RESERVED_HELP_FLAG_SHORT {
            return (
                0,
                short.to_string(),
                Err(Error::Help_Request(Help_Request { value: true })),
            );
        }

        let index = match get_field_by_short(schema, short) {
            Some(value) => value,
            None => {
                return (
                    0,
                    String::new(),
                    Err(parse_error_string(
                        Parse_Error_Reason::Missing_Flag,
                        format!("Unable to find any short flag named `{}`.", short),
                    )),
                );
            }
        };
        let descriptor = &schema.fields[index];
        current_flag = get_field_name(descriptor);
        if !remaining.is_empty() && !descriptor.field_type.is_boolean() {
            let result = set_option(model, schema, parser, &current_flag, remaining);
            return (0, current_flag, result);
        }
        let result = set_unix_flag(model, schema, parser, &current_flag);
        let future = match result {
            Ok(value) => value,
            Err(value) => return (0, current_flag, Err(value)),
        };
        if remaining.is_empty() {
            return (future, current_flag, Ok(()));
        }
    }
    return (
        0,
        String::new(),
        Err(parse_error(
            Parse_Error_Reason::Missing_Flag,
            "No short flag was given.",
        )),
    );
}

fn register_field(parser: &mut Parser, descriptor: &Field_Descriptor, index: usize) {
    match descriptor.pos {
        Some(pos) => bit_set(&mut parser.filled_pos, pos, true),
        None => {}
    }
    bit_set(&mut parser.fields_set, index, true);
    return;
}

fn push_positional<M: Flags_Model>(
    model: &mut M,
    schema: &'static Schema,
    parser: &mut Parser,
    arg: &str,
) -> Result<(), Error> {
    let len = parser.filled_pos.len();
    let last_set = if len == 0 {
        true
    } else {
        parser.filled_pos[len - 1]
    };
    if last_set {
        bit_set(&mut parser.filled_pos, len, false);
    }
    let mut pos: usize = 0;
    loop {
        if pos >= parser.filled_pos.len() {
            bit_set(&mut parser.filled_pos, pos, false);
        }
        if !parser.filled_pos[pos] {
            break;
        }
        pos += 1;
    }

    let mut field_index: Option<usize> = get_field_by_pos(schema, pos);
    match field_index {
        Some(_) => {}
        None => {
            let mut i: usize = 0;
            while i < schema.fields.len() {
                if schema.fields[i].field_name == INTERNAL_OVERFLOW_FLAG {
                    field_index = Some(i);
                    break;
                }
                i += 1;
            }
            if field_index.is_none() {
                return Err(parse_error_string(
                    Parse_Error_Reason::Extra_Positional,
                    format!(
                        "Got extra positional argument `{}` with nowhere to store it.",
                        arg
                    ),
                ));
            }
        }
    }
    let index = match field_index {
        Some(value) => value,
        None => return Err(parse_error(Parse_Error_Reason::Extra_Positional, "")),
    };
    let descriptor = &schema.fields[index];
    let field_name = get_field_name(descriptor);
    let args_tag = field_args_tag(descriptor);
    let result = {
        let mut field = model.field_value(index);
        parse_and_set_field(
            &mut field,
            arg,
            descriptor.field_type,
            &args_tag,
            descriptor.indistinct,
        )
    };
    match result {
        Ok(()) => {
            bit_set(&mut parser.filled_pos, pos, true);
            bit_set(&mut parser.fields_set, index, true);
            return Ok(());
        }
        Err(value) => match value {
            Error::Parse_Error(mut specific) => {
                let separator = if specific.message.is_empty() { "" } else { " " };
                specific.message = format!(
                    "Unable to set positional #{} ({}) of type {} to `{}`.{}{}",
                    pos,
                    field_name,
                    descriptor.field_type.type_name(),
                    arg,
                    separator,
                    specific.message
                );
                return Err(Error::Parse_Error(specific));
            }
            Error::Open_File_Error(error) => return Err(Error::Open_File_Error(error)),
            Error::Help_Request(help) => return Err(Error::Help_Request(help)),
            Error::Validation_Error(validation) => {
                return Err(Error::Validation_Error(validation));
            }
        },
    }
}

fn set_style_flag<M: Flags_Model>(
    model: &mut M,
    schema: &'static Schema,
    parser: &mut Parser,
    name: &str,
) -> Result<(), Error> {
    if name == RESERVED_HELP_FLAG || name == RESERVED_HELP_FLAG_SHORT {
        return Err(Error::Help_Request(Help_Request { value: true }));
    }
    let index = match get_field_by_name(schema, name) {
        Ok(value) => value,
        Err(value) => return Err(value),
    };
    let descriptor = &schema.fields[index];
    if !descriptor.field_type.is_boolean() {
        return Err(parse_error_string(
            Parse_Error_Reason::Bad_Value,
            format!(
                "Unable to set `{}` of type {} to true.",
                name,
                descriptor.field_type.type_name()
            ),
        ));
    }
    {
        let mut field = model.field_value(index);
        match &mut field {
            Field_Value::Bool(target) => {
                **target = true;
            }
            Field_Value::I8(_)
            | Field_Value::I16(_)
            | Field_Value::I32(_)
            | Field_Value::I64(_)
            | Field_Value::I128(_)
            | Field_Value::Int(_)
            | Field_Value::U8(_)
            | Field_Value::U16(_)
            | Field_Value::U32(_)
            | Field_Value::U64(_)
            | Field_Value::U128(_)
            | Field_Value::Uint(_)
            | Field_Value::Uintptr(_)
            | Field_Value::F16(_)
            | Field_Value::F32(_)
            | Field_Value::F64(_)
            | Field_Value::Rune(_)
            | Field_Value::String(_)
            | Field_Value::CString(_)
            | Field_Value::Color_Mode(_)
            | Field_Value::File(_)
            | Field_Value::Complex32(_)
            | Field_Value::Complex64(_)
            | Field_Value::Complex128(_)
            | Field_Value::Quaternion64(_)
            | Field_Value::Quaternion128(_)
            | Field_Value::Quaternion256(_)
            | Field_Value::Enum(_)
            | Field_Value::Array(_)
            | Field_Value::Map(_)
            | Field_Value::Custom(_)
            | Field_Value::Time(_)
            | Field_Value::DateTime(_)
            | Field_Value::Host_Or_Endpoint(_) => {
                return Err(parse_error_string(
                    Parse_Error_Reason::Bad_Value,
                    format!(
                        "Unable to set `{}` of type {} to true.",
                        name,
                        descriptor.field_type.type_name()
                    ),
                ));
            }
        }
    }
    register_field(parser, descriptor, index);
    return Ok(());
}

fn set_unix_flag<M: Flags_Model>(
    model: &mut M,
    schema: &'static Schema,
    parser: &mut Parser,
    name: &str,
) -> Result<usize, Error> {
    if name == RESERVED_HELP_FLAG || name == RESERVED_HELP_FLAG_SHORT {
        return Err(Error::Help_Request(Help_Request { value: true }));
    }
    let index = match get_field_by_name(schema, name) {
        Ok(value) => value,
        Err(value) => return Err(value),
    };
    let descriptor = &schema.fields[index];
    let future_args: usize;
    if descriptor.field_type.is_boolean() {
        let mut field = model.field_value(index);
        match &mut field {
            Field_Value::Bool(target) => {
                **target = true;
            }
            Field_Value::I8(_)
            | Field_Value::I16(_)
            | Field_Value::I32(_)
            | Field_Value::I64(_)
            | Field_Value::I128(_)
            | Field_Value::Int(_)
            | Field_Value::U8(_)
            | Field_Value::U16(_)
            | Field_Value::U32(_)
            | Field_Value::U64(_)
            | Field_Value::U128(_)
            | Field_Value::Uint(_)
            | Field_Value::Uintptr(_)
            | Field_Value::F16(_)
            | Field_Value::F32(_)
            | Field_Value::F64(_)
            | Field_Value::Rune(_)
            | Field_Value::String(_)
            | Field_Value::CString(_)
            | Field_Value::Color_Mode(_)
            | Field_Value::File(_)
            | Field_Value::Complex32(_)
            | Field_Value::Complex64(_)
            | Field_Value::Complex128(_)
            | Field_Value::Quaternion64(_)
            | Field_Value::Quaternion128(_)
            | Field_Value::Quaternion256(_)
            | Field_Value::Enum(_)
            | Field_Value::Array(_)
            | Field_Value::Map(_)
            | Field_Value::Custom(_)
            | Field_Value::Time(_)
            | Field_Value::DateTime(_)
            | Field_Value::Host_Or_Endpoint(_) => {
                return Err(parse_error_string(
                    Parse_Error_Reason::Bad_Value,
                    format!(
                        "Unable to set `{}` of type {} to true.",
                        name,
                        descriptor.field_type.type_name()
                    ),
                ));
            }
        }
        future_args = 0;
    } else if matches!(descriptor.field_type, Field_Type::Dynamic_Array(_)) {
        match descriptor.manifold {
            Some(length) => match parse_u64_base(length, 10) {
                Some(value) => future_args = value as usize,
                None => future_args = usize::MAX,
            },
            None => future_args = 1,
        }
    } else {
        future_args = 1;
    }
    register_field(parser, descriptor, index);
    return Ok(future_args);
}

fn set_option<M: Flags_Model>(
    model: &mut M,
    schema: &'static Schema,
    parser: &mut Parser,
    name: &str,
    option: &str,
) -> Result<(), Error> {
    let index = match get_field_by_name(schema, name) {
        Ok(value) => value,
        Err(value) => return Err(value),
    };
    if option.is_empty() {
        return Err(parse_error_string(
            Parse_Error_Reason::No_Value,
            format!("Setting `{}` to an empty value is meaningless.", name),
        ));
    }
    let descriptor = &schema.fields[index];
    if matches!(descriptor.field_type, Field_Type::Map(_)) {
        return Err(parse_error_string(
            Parse_Error_Reason::No_Value,
            format!(
                "Unable to set `{}` of type {} to `{}`. Are you missing an `=`? The correct format is `map:key=value`.",
                name,
                descriptor.field_type.type_name(),
                option
            ),
        ));
    }
    let args_tag = field_args_tag(descriptor);
    let result = {
        let mut field = model.field_value(index);
        parse_and_set_field(
            &mut field,
            option,
            descriptor.field_type,
            &args_tag,
            descriptor.indistinct,
        )
    };
    match result {
        Ok(()) => {
            register_field(parser, descriptor, index);
            return Ok(());
        }
        Err(value) => match value {
            Error::Parse_Error(mut specific) => {
                let separator = if specific.message.is_empty() { "" } else { " " };
                specific.message = format!(
                    "Unable to set `{}` of type {} to `{}`.{}{}",
                    name,
                    descriptor.field_type.type_name(),
                    option,
                    separator,
                    specific.message
                );
                return Err(Error::Parse_Error(specific));
            }
            Error::Open_File_Error(error) => return Err(Error::Open_File_Error(error)),
            Error::Help_Request(help) => return Err(Error::Help_Request(help)),
            Error::Validation_Error(validation) => {
                return Err(Error::Validation_Error(validation));
            }
        },
    }
}

fn set_key_value<M: Flags_Model>(
    model: &mut M,
    schema: &'static Schema,
    parser: &mut Parser,
    name: &str,
    key: &str,
    value: &str,
) -> Result<(), Error> {
    let index = match get_field_by_name(schema, name) {
        Ok(result) => result,
        Err(error) => return Err(error),
    };
    let descriptor = &schema.fields[index];
    let types = match map_types(descriptor.field_type) {
        Some(result) => result,
        None => {
            return Err(parse_error_string(
                Parse_Error_Reason::Bad_Value,
                format!(
                    "Unable to set `{}` of type {} with key=value: `{}`=`{}`.",
                    name,
                    descriptor.field_type.type_name(),
                    key,
                    value
                ),
            ));
        }
    };
    let value_type = types.1;
    let args_tag = field_args_tag(descriptor);
    let result = {
        let mut field = model.field_value(index);
        match &mut field {
            Field_Value::Map(map_access) => parse_map_entry(
                map_access,
                key,
                value,
                value_type,
                &args_tag,
                descriptor.indistinct,
            ),
            Field_Value::Bool(_)
            | Field_Value::I8(_)
            | Field_Value::I16(_)
            | Field_Value::I32(_)
            | Field_Value::I64(_)
            | Field_Value::I128(_)
            | Field_Value::Int(_)
            | Field_Value::U8(_)
            | Field_Value::U16(_)
            | Field_Value::U32(_)
            | Field_Value::U64(_)
            | Field_Value::U128(_)
            | Field_Value::Uint(_)
            | Field_Value::Uintptr(_)
            | Field_Value::F16(_)
            | Field_Value::F32(_)
            | Field_Value::F64(_)
            | Field_Value::Rune(_)
            | Field_Value::String(_)
            | Field_Value::CString(_)
            | Field_Value::Color_Mode(_)
            | Field_Value::File(_)
            | Field_Value::Complex32(_)
            | Field_Value::Complex64(_)
            | Field_Value::Complex128(_)
            | Field_Value::Quaternion64(_)
            | Field_Value::Quaternion128(_)
            | Field_Value::Quaternion256(_)
            | Field_Value::Enum(_)
            | Field_Value::Array(_)
            | Field_Value::Custom(_)
            | Field_Value::Time(_)
            | Field_Value::DateTime(_)
            | Field_Value::Host_Or_Endpoint(_) => {
                return Err(parse_error(Parse_Error_Reason::Unsupported_Type, ""));
            }
        }
    };
    match result {
        Ok(()) => {
            register_field(parser, descriptor, index);
            return Ok(());
        }
        Err(error_value) => match error_value {
            Error::Parse_Error(mut specific) => {
                let separator = if specific.message.is_empty() { "" } else { " " };
                specific.message = format!(
                    "Unable to set `{}` of type {} with key=value: `{}`=`{}`.{}{}",
                    name,
                    descriptor.field_type.type_name(),
                    key,
                    value,
                    separator,
                    specific.message
                );
                return Err(Error::Parse_Error(specific));
            }
            Error::Open_File_Error(error) => return Err(Error::Open_File_Error(error)),
            Error::Help_Request(help) => return Err(Error::Help_Request(help)),
            Error::Validation_Error(validation) => {
                return Err(Error::Validation_Error(validation));
            }
        },
    }
}

fn validate_arguments<M: Flags_Model>(
    model: &mut M,
    schema: &'static Schema,
    parser: &Parser,
) -> Result<(), Error> {
    let mut index: usize = 0;
    while index < schema.fields.len() {
        let descriptor = &schema.fields[index];
        let was_set = bit_get(&parser.fields_set, index);
        let field_name = get_field_name(descriptor);
        let args_tag = field_args_tag(descriptor);

        let mut is_required = false;
        let mut required_min: usize = 0;
        let mut required_max: usize = 0;
        let mut has_requirements = false;
        match descriptor.required {
            Some(requirement) => {
                is_required = true;
                let result = parse_requirements(requirement);
                required_min = result.0;
                required_max = result.1;
                has_requirements = result.2;
            }
            None => {}
        }
        if has_requirements && required_min == 0 {
            is_required = false;
        }

        if matches!(descriptor.field_type, Field_Type::Dynamic_Array(_)) && has_requirements {
            let len = {
                let field = model.field_value(index);
                match field_array_len(&field) {
                    Some(value) => value,
                    None => 0,
                }
            };
            if required_min == required_max - 1 && len != required_min {
                let plural = if len == 1 { "" } else { "s" };
                return Err(Error::Validation_Error(Validation_Error {
                    message: format!(
                        "The flag `{}` had {} option{} set, but it requires exactly {}.",
                        field_name, len, plural, required_min
                    ),
                }));
            } else if required_min > len || len >= required_max {
                let plural = if len == 1 { "" } else { "s" };
                if required_max == usize::MAX {
                    return Err(Error::Validation_Error(Validation_Error {
                        message: format!(
                            "The flag `{}` had {} option{} set, but it requires at least {}.",
                            field_name, len, plural, required_min
                        ),
                    }));
                }
                return Err(Error::Validation_Error(Validation_Error {
                    message: format!(
                        "The flag `{}` had {} option{} set, but it requires at least {} and at most {}.",
                        field_name,
                        len,
                        plural,
                        required_min,
                        required_max - 1
                    ),
                }));
            }
        } else if !was_set {
            if is_required {
                return Err(Error::Validation_Error(Validation_Error {
                    message: format!("The required flag `{}` was not set.", field_name),
                }));
            }
            index += 1;
            continue;
        }

        match get_custom_flag_checker() {
            Some(checker) => {
                let field = model.field_value(index);
                let message = checker(&field_name, &field, &args_tag);
                if !message.is_empty() {
                    return Err(Error::Validation_Error(Validation_Error { message }));
                }
            }
            None => {}
        }

        index += 1;
    }
    return Ok(());
}

pub(crate) fn parse_requirements_for_usage(str: &str) -> (usize, usize, bool) {
    return parse_requirements(str);
}
