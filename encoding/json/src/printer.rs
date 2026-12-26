//! JSON printer/serializer.
//! The printer writes a [`Value`] back as JSON text. Indentation (`None` for compact output), nesting level and fine-grained escaping rules are controlled with [`PrintFlags`].

/* Copyright (C) 2019-2021 Daniil Stepanov.
 *
 * This file is part of Tinyjson.
 *
 * Use of this source code is governed by the MIT
 * license that can be found in the LICENSE file.
 */

use std::io::{self, Write};

use crate::flags::PrintFlags;
use crate::utf8;
use crate::value::{Object, Pair, Value};

fn putc<W: Write>(out: &mut W, c: char) -> io::Result<()> {
    let mut buf = [0u8; 4];
    out.write_all(c.encode_utf8(&mut buf).as_bytes())
}

fn puts<W: Write>(out: &mut W, s: &str) -> io::Result<()> {
    out.write_all(s.as_bytes())
}

/// Escape one control character either with a short escape or with `\xNN` (lowercase or uppercase hexadecimal digits).
fn print_escbyte<W: Write>(out: &mut W, c: char, upperhex: bool) -> io::Result<()> {
    let esc = match c {
        '\n' => "\\n".to_string(),
        '\t' => "\\t".to_string(),
        '\u{0008}' => "\\b".to_string(),
        '\r' => "\\r".to_string(),
        '\u{000C}' => "\\f".to_string(),
        '\u{0007}' => "\\a".to_string(),
        '\u{000B}' => "\\v".to_string(),
        '\u{001B}' => "\\e".to_string(),
        _ => {
                        // the byte value of the control character
            if upperhex {
                format!("\\x{:02X}", c as u8)
            } else {
                format!("\\x{:02x}", c as u8)
            }
        }
    };
    puts(out, &esc)
}

/// Escape one non-ASCII rune with `\u` using UTF-16 code units (a surrogate pair takes two escapes).
fn print_utf16esc<W: Write>(out: &mut W, rune: char, upperhex: bool) -> io::Result<()> {
    for unit in utf8::rune_to_utf16(rune) {
        if upperhex {
            puts(out, &format!("\\u{:04X}", unit))?;
        } else {
            puts(out, &format!("\\u{:04x}", unit))?;
        }
    }
    Ok(())
}

/// Print the string content `s` (without the quotes), applying the escape flags.
/// `\\` and `"` are always escaped. Non-ASCII is escaped with `\uXXXX` escapings when [`PrintFlags::ESCNASCII`] is set; control characters with short or `\xNN` escapes when [`PrintFlags::ESCCTRL`] is set.
pub fn print_str<W: Write>(out: &mut W, s: &str, flags: PrintFlags) -> io::Result<()> {
    let upperhex = flags.contains(PrintFlags::ESCUPPER);
    for c in s.chars() {
        if c == '\\' || c == '"' {
            putc(out, '\\')?;
            putc(out, c)?;
            continue;
        }

        if flags.contains(PrintFlags::ESCNASCII) && !c.is_ascii() {
                        // Escape non-ASCII using UTF-16 code units
            print_utf16esc(out, c, upperhex)?;
        } else if flags.contains(PrintFlags::ESCCTRL) && utf8::is_ctrl(c) {
                        // escape control character
            print_escbyte(out, c, upperhex)?;
        } else {
            putc(out, c)?; // just print the UTF-8 rune
        }
    }
    Ok(())
}

/// Print a string as a literal: with quotes, or without them when [`PrintFlags::OPTIMIZE_STRS`] is set and the string is a valid identifier.
pub fn print_strliteral<W: Write>(out: &mut W, s: &str, flags: PrintFlags) -> io::Result<()> {
    let isident = flags.contains(PrintFlags::OPTIMIZE_STRS) && utf8::str_is_ident(s);
    if isident {
        print_str(out, s, flags)
    } else {
        putc(out, '"')?;
        print_str(out, s, flags)?;
        putc(out, '"')
    }
}

fn print_indent<W: Write>(out: &mut W, level: u64, indent: Option<&str>) -> io::Result<()> {
    if let Some(indent) = indent {
        for _ in 0..level {
            puts(out, indent)?;
        }
    }
    Ok(())
}

fn printarr<W: Write>(
    out: &mut W,
    vals: &[Value],
    level: u64,
    indent: Option<&str>,
    flags: PrintFlags,
) -> io::Result<()> {
    putc(out, '[')?;

    if !vals.is_empty() {
        if indent.is_some() {
            putc(out, '\n')?;
        }

        for (i, val) in vals.iter().enumerate() {
            print_indent(out, level + 1, indent)?;
            printval(out, val, level + 1, indent, flags)?;

            if flags.contains(PrintFlags::ARRNOCOMMAS) {
                if indent.is_none() {
                    putc(out, ' ')?;
                }
            } else if flags.contains(PrintFlags::ARROPTCOMMAS) || i != vals.len() - 1 {
                putc(out, ',')?;
            }

            if indent.is_some() {
                putc(out, '\n')?;
            }
        }

        print_indent(out, level, indent)?;
    }

    putc(out, ']')
}

/// Value is a non-empty container?
fn value_is_nonempty_container(val: &Value) -> bool {
    match val {
        Value::Array(vals) => !vals.is_empty(),
        Value::Object(obj) => !obj.pairs.is_empty(),
        _ => false,
    }
}

fn printobj<W: Write>(
    out: &mut W,
    obj: &Object,
    level: u64,
    indent: Option<&str>,
    flags: PrintFlags,
) -> io::Result<()> {
    if obj.pairs.is_empty() {
        putc(out, '{')?;
        putc(out, '}')?;
        return Ok(());
    }

    putc(out, '{')?;

    if indent.is_some() {
        putc(out, '\n')?;
    }

    for (i, Pair { key, value }) in obj.pairs.iter().enumerate() {
        print_indent(out, level + 1, indent)?;
        print_strliteral(out, key, flags)?;
        if flags.contains(PrintFlags::OPTCOLONS) {
            if indent.is_none() {
                putc(out, ' ')?;
            }
        } else {
            putc(out, ':')?;
        }

        if indent.is_some() {
            if flags.contains(PrintFlags::ALLMAN) && value_is_nonempty_container(value) {
                                // Allman style: the value goes to a line of its own
                putc(out, '\n')?;
                print_indent(out, level + 1, indent)?;
            } else {
                putc(out, ' ')?;
            }
        }

        printval(out, value, level + 1, indent, flags)?;

        if flags.contains(PrintFlags::OBJNOCOMMAS) {
            if indent.is_none() {
                putc(out, ' ')?;
            }
        } else if flags.contains(PrintFlags::OBJOPTCOMMAS) || i != obj.pairs.len() - 1 {
            putc(out, ',')?;
        }

        if indent.is_some() {
            putc(out, '\n')?;
        }
    }

    print_indent(out, level, indent)?;
    putc(out, '}')?;
    Ok(())
}

fn printval<W: Write>(
    out: &mut W,
    value: &Value,
    level: u64,
    indent: Option<&str>,
    flags: PrintFlags,
) -> io::Result<()> {
    match value {
        Value::Array(vals) => printarr(out, vals, level, indent, flags),
        Value::Bool(b) => puts(out, if *b { "true" } else { "false" }),
        Value::Null => puts(out, "null"),
                // numbers carry their literal text, it is printed as written
        Value::Int(s) | Value::Flt(s) => print_str(out, s, flags),
        Value::Object(obj) => printobj(out, obj, level, indent, flags),
        Value::Str(s) => print_strliteral(out, s, flags),
    }
}

/// Print the value with the given indentation string (`None` for compact output) and flags. A trailing newline is printed when indenting.
pub fn print_value<W: Write>(
    out: &mut W,
    value: &Value,
    level: u64,
    indent: Option<&str>,
    flags: PrintFlags,
) -> io::Result<()> {
    printval(out, value, level, indent, flags)?;
    if indent.is_some() {
        putc(out, '\n')?;
    }
    Ok(())
}

/// Print the value into a `String`.
pub fn print_value_to_string(value: &Value, indent: Option<&str>, flags: PrintFlags) -> String {
    let mut buf = Vec::new();
    print_value(&mut buf, value, 0, indent, flags).expect("writing to memory cannot fail");
    String::from_utf8(buf).expect("the printer only writes valid UTF-8")
}
