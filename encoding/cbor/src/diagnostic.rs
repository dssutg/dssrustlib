//! RFC 8949 diagnostic notation.

use crate::base64::hex_encode_lower;
use crate::float16::f32_to_f64_exact;
use crate::value::{
    negative_u16_to_int, negative_u32_to_int, negative_u64_to_int, negative_u8_to_int, Io_Error,
    Value,
};

/// Appends a JSON-quoted string (also used by the inlined JSON printer).
pub(crate) fn write_quoted_json_string(out: &mut String, text: &str) {
    out.push('"');
    for ch in text.chars() {
        let code = ch as u32;
        if ch == '"' {
            out.push_str("\\\"");
        } else if ch == '\\' {
            out.push_str("\\\\");
        } else if ch == '\n' {
            out.push_str("\\n");
        } else if ch == '\r' {
            out.push_str("\\r");
        } else if ch == '\t' {
            out.push_str("\\t");
        } else if ch == '\u{08}' {
            out.push_str("\\b");
        } else if ch == '\u{0c}' {
            out.push_str("\\f");
        } else if code < 0x20 {
            let hex = b"0123456789abcdef";
            out.push_str("\\u00");
            out.push(hex[((code >> 4) & 0xf) as usize] as char);
            out.push(hex[(code & 0xf) as usize] as char);
        } else {
            out.push(ch);
        }
    }
    out.push('"');
    return;
}

fn write_diagnostic_float(out: &mut String, f: f64) {
    if f.is_nan() {
        out.push_str("NaN");
        return;
    }
    if f.is_infinite() {
        if f > 0.0 {
            out.push_str("Infinity");
        } else {
            out.push_str("-Infinity");
        }
        return;
    }
    let abs = f.abs();
    if abs != 0.0 && (abs < 1e-6 || abs >= 1e21) {
        let formatted = format!("{:e}", f);
        let bytes = formatted.as_bytes();
        let mut e_index: usize = 0;
        let mut i: usize = 0;
        while i < bytes.len() {
            if bytes[i] == b'e' {
                e_index = i;
                break;
            }
            i += 1;
        }
        let mantissa = &formatted[..e_index];
        let exponent = &formatted[e_index + 1..];
        out.push_str(mantissa);
        if !mantissa.contains('.') {
            out.push_str(".0");
        }
        out.push('e');
        if exponent.starts_with('-') {
            out.push_str(exponent);
        } else {
            out.push('+');
            let trimmed = exponent.trim_start_matches('0');
            if trimmed.len() == 0 {
                out.push('0');
            } else {
                out.push_str(trimmed);
            }
        }
        return;
    }
    let formatted = format!("{}", f);
    out.push_str(&formatted);
    if !formatted.contains('.') {
        out.push_str(".0");
    }
    return;
}

fn write_diagnostic_indent(padding: isize) -> isize {
    if padding != -1 {
        return padding + 1;
    }
    return padding;
}

fn write_diagnostic_dedent(padding: isize) -> isize {
    if padding != -1 {
        return padding - 1;
    }
    return padding;
}

fn write_diagnostic_comma(out: &mut String, padding: isize) {
    if padding == -1 {
        out.push_str(", ");
    } else {
        out.push(',');
    }
    return;
}

fn write_diagnostic_newline(out: &mut String, padding: isize) {
    if padding == -1 {
        return;
    }
    out.push('\n');
    let mut i: isize = 0;
    while i < padding {
        out.push('\t');
        i += 1;
    }
    return;
}

fn write_diagnostic_value(out: &mut String, value: &Value, padding: isize) {
    match value {
        Value::U8(v) => out.push_str(&v.to_string()),
        Value::U16(v) => out.push_str(&v.to_string()),
        Value::U32(v) => out.push_str(&v.to_string()),
        Value::U64(v) => out.push_str(&v.to_string()),
        Value::Negative_U8(v) => {
            out.push_str(&negative_u8_to_int(*v).to_string());
        }
        Value::Negative_U16(v) => {
            out.push_str(&negative_u16_to_int(*v).to_string());
        }
        Value::Negative_U32(v) => {
            out.push_str(&negative_u32_to_int(*v).to_string());
        }
        Value::Negative_U64(v) => {
            out.push_str(&negative_u64_to_int(*v).to_string());
        }
        Value::F16(v) => write_diagnostic_float(out, v.to_f64()),
        Value::F32(v) => write_diagnostic_float(out, f32_to_f64_exact(*v)),
        Value::F64(v) => write_diagnostic_float(out, *v),
        Value::Bool(v) => {
            if *v {
                out.push_str("true");
            } else {
                out.push_str("false");
            }
        }
        Value::Nil(_) => out.push_str("null"),
        Value::Undefined(_) => out.push_str("undefined"),
        Value::Bytes(bytes) => {
            out.push_str("h'");
            out.push_str(&hex_encode_lower(bytes.as_slice()));
            out.push('\'');
        }
        Value::Text(text) => write_quoted_json_string(out, text),
        Value::Array(array) => {
            if array.len() == 0 {
                out.push_str("[]");
                return;
            }
            out.push('[');
            let inner_padding = write_diagnostic_indent(padding);
            write_diagnostic_newline(out, inner_padding);
            let mut idx: usize = 0;
            while idx < array.len() {
                write_diagnostic_value(out, &array[idx], inner_padding);
                if idx != array.len() - 1 {
                    write_diagnostic_comma(out, inner_padding);
                    write_diagnostic_newline(out, inner_padding);
                }
                idx += 1;
            }
            let outer_padding = write_diagnostic_dedent(inner_padding);
            write_diagnostic_newline(out, outer_padding);
            out.push(']');
        }
        Value::Map(map) => {
            if map.entries.len() == 0 {
                out.push_str("{}");
                return;
            }
            out.push('{');
            let inner_padding = write_diagnostic_indent(padding);
            write_diagnostic_newline(out, inner_padding);
            let mut idx: usize = 0;
            while idx < map.entries.len() {
                let entry = &map.entries[idx];
                write_diagnostic_value(out, &entry.key, inner_padding);
                out.push_str(": ");
                write_diagnostic_value(out, &entry.value, inner_padding);
                if idx != map.entries.len() - 1 {
                    write_diagnostic_comma(out, inner_padding);
                    write_diagnostic_newline(out, inner_padding);
                }
                idx += 1;
            }
            let outer_padding = write_diagnostic_dedent(inner_padding);
            write_diagnostic_newline(out, outer_padding);
            out.push('}');
        }
        Value::Tag(tag) => {
            out.push_str(&tag.number.to_string());
            out.push('(');
            write_diagnostic_value(out, &tag.value, padding);
            out.push(')');
        }
        Value::Simple(simple) => {
            out.push_str("simple(");
            out.push_str(&simple.0.to_string());
            out.push(')');
        }
    }
    return;
}

/// Renders a CBOR value in RFC 8949 diagnostic notation.
/// `padding` is the initial indentation level; `-1` selects the compact one-line form used in tests.
pub fn to_diagnostic_format_string(value: &Value, padding: isize) -> String {
    let mut out = String::new();
    write_diagnostic_value(&mut out, value, padding);
    return out;
}

/// Alias of [`to_diagnostic_format_string`].
pub fn to_diagnostic_format(value: &Value, padding: isize) -> String {
    return to_diagnostic_format_string(value, padding);
}

/// Writes diagnostic notation into a byte vector.
pub fn to_diagnostic_format_writer(
    writer: &mut Vec<u8>,
    value: &Value,
    padding: isize,
) -> Result<(), Io_Error> {
    let text = to_diagnostic_format_string(value, padding);
    writer.extend_from_slice(text.as_bytes());
    return Ok(());
}
