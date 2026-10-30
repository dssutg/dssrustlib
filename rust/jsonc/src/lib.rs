// Package jsonc removes comments from JSON. This allows parsing JSON files
// with Go-like single-line and multi-line comments.
//
// Port of `jsonc.odin`. The `core:encoding/json` subset the Odin package
// depends on lives in [`json`].
#![allow(non_camel_case_types)]

use std::borrow::Cow;

mod json;

#[cfg(test)]
mod jsonc_test;

/// Invalid_UTF8_Error is returned by sanitize if the data is not valid UTF-8.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Invalid_UTF8_Error {
    Invalid_UTF8,
}

/// Error is the error type returned by the functions of this package. It is
/// either an Invalid_UTF8_Error, an Unsupported_Type_Error, or an error
/// reported by the underlying JSON parser.
#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    Invalid_UTF8_Error(Invalid_UTF8_Error),
    // Odin's union members `json.Error`, `json.Unmarshal_Data_Error` and
    // `json.Unsupported_Type_Error`; the dotted names are transliterated
    // with underscores.
    json_Error(json::Error),
    json_Unmarshal_Data_Error(json::Unmarshal_Data_Error),
    json_Unsupported_Type_Error(json::Unsupported_Type_Error),
}

// State machine flags.
//
// (Odin: `@(private) Flag :: enum u8`; the has_comment_runes variant is part
// of the mirrored enum even though nothing sets it.)
#[allow(dead_code)]
#[derive(Clone, Copy)]
enum Flag {
    has_comment_runes,
    is_string,
    is_comment_line,
    is_comment_block,
    check_next,
}

// Odin's `bit_set[Flag;u8]`.
#[derive(Clone, Copy, Default)]
struct Flag_Set(u8);

impl Flag_Set {
    // `state & {.flag} != {}`
    fn contains(self, flag: Flag) -> bool {
        self.0 & (1 << (flag as u32)) != 0
    }

    // `state & {.a, .b} == {}` / `!= {}`
    fn contains_any(self, flags: &[Flag]) -> bool {
        flags.iter().any(|&flag| self.contains(flag))
    }

    // `state += {.flag}`
    fn add(&mut self, flag: Flag) {
        self.0 |= 1 << (flag as u32);
    }

    // `state -= {.flag}`
    fn remove(&mut self, flag: Flag) {
        self.0 &= !(1 << (flag as u32));
    }
}

/// sanitize removes all comments from JSONC data but does not validate the
/// data. It returns an Invalid_UTF8_Error if the data is not valid UTF-8.
///
/// The returned string is allocated with the provided allocator and must be
/// freed by the caller. (Rust port: the caller owns the returned string; the
/// allocator argument is dropped.)
#[allow(unused_assignments)]
pub fn sanitize(data: &[u8]) -> Result<String, Error> {
    // utf8.valid_string
    if !json::utf8::valid_string(data) {
        return Err(Error::Invalid_UTF8_Error(Invalid_UTF8_Error::Invalid_UTF8));
    }
    if !has_comment_runes(data) {
        // strings.clone(string(data), allocator)
        return Ok(String::from_utf8(data.to_vec()).unwrap());
    }

    // strings.builder_make_len_cap(0, len(data), allocator)
    let mut sb: Vec<u8> = Vec::with_capacity(data.len());

    let mut state: Flag_Set = Flag_Set::default();
    let mut should_check_next = false;
    for &b in data {
        should_check_next = state.contains(Flag::check_next);
        state.remove(Flag::check_next);

        match b {
            b'\n' => {
                state.remove(Flag::is_comment_line);
            }
            b'\\' => {
                if state.contains(Flag::is_string) {
                    state.add(Flag::check_next);
                }
            }
            b'"' => {
                if state.contains(Flag::is_string) {
                    if should_check_next {
                        // escaped quote
                        // fall through to write the rune
                    } else {
                        state.remove(Flag::is_string);
                    }
                } else if !state.contains_any(&[Flag::is_comment_line, Flag::is_comment_block]) {
                    state.add(Flag::is_string);
                }
            }
            b'/' => {
                let mut skip = false;
                if state.contains(Flag::is_string) {
                    // fall through to write the rune
                } else if state.contains(Flag::is_comment_block) {
                    if should_check_next {
                        state.remove(Flag::is_comment_block);
                    } else {
                        state.add(Flag::is_comment_line);
                    }
                    skip = true;
                } else {
                    if should_check_next {
                        state.add(Flag::is_comment_line);
                    } else {
                        state.add(Flag::check_next);
                    }
                    skip = true;
                }
                if skip {
                    continue; // skip this rune
                }
            }
            b'*' => {
                let mut skip = false;
                if state.contains(Flag::is_string) {
                    // fall through to write the rune
                } else if should_check_next {
                    state.add(Flag::is_comment_block);
                    skip = true;
                } else if state.contains(Flag::is_comment_block) {
                    state.add(Flag::check_next);
                    skip = true;
                }
                if skip {
                    continue; // skip this rune
                }
            }
            _ => {}
        }

        if state.contains_any(&[Flag::is_comment_line, Flag::is_comment_block]) {
            continue; // skip this rune
        }

        sb.push(b); // strings.write_byte(&sb, b)
    }

    // strings.clone(strings.to_string(sb), allocator); the buffer echoes
    // already-validated UTF-8 input byte for byte.
    Ok(String::from_utf8(sb).unwrap())
}

/// unmarshal parses the JSONC-encoded data and stores the result in the value
/// pointed to by v, removing all comments from the data (if any).
///
/// It uses has_comment_runes to check whether the data contains any comment.
/// If no comments are found, the data is assumed to be valid JSON and the
/// UTF-8 validity is not checked.
///
/// Any parse error is reported from the underlying json package as is.
pub fn unmarshal<T: json::FromJson>(data: &[u8], v: &mut T) -> Result<(), Error> {
    let json_data: Cow<[u8]> = if has_comment_runes(data) {
        // clean, e := sanitize(data, allocator); if e != nil { return e }
        let clean = match sanitize(data) {
            Ok(clean) => clean,
            Err(err) => return Err(err),
        };
        // (Odin: `defer delete(clean, allocator)` and `transmute([]byte)clean`.)
        Cow::Owned(clean.into_bytes())
    } else {
        Cow::Borrowed(data)
    };

    if let Err(jerr) = json::unmarshal(&json_data, v) {
        return Err(error_from_unmarshal(jerr));
    }
    Ok(())
}

/// has_comment_runes returns true if the data contains any comment rune.
/// It checks whether the data contains any '/' character, and if so, it looks
/// whether the previous one is a '/' or the next one is a '/' or a '*'.
/// If not, it returns false.
///
/// Caveat: if the data contains a string that looks like a comment as
/// '{"url": "//"}', has_comment_runes returns true.
pub fn has_comment_runes(data: &[u8]) -> bool {
    let mut rest = data;
    loop {
        // bytes.index_byte(rest, '/')
        let idx = match rest.iter().position(|&b| b == b'/') {
            Some(idx) => idx,
            None => return false, // idx < 0
        };
        if idx + 1 >= rest.len() {
            return false;
        }
        let lookahead = rest[idx + 1];
        if lookahead == b'/' || lookahead == b'*' {
            return true;
        }
        rest = &rest[idx + 2..];
    }
}

fn error_from_unmarshal(e: json::Unmarshal_Error) -> Error {
    match e {
        json::Unmarshal_Error::Error(v) => Error::json_Error(v),
        json::Unmarshal_Error::Unmarshal_Data_Error(v) => Error::json_Unmarshal_Data_Error(v),
        json::Unmarshal_Error::Unsupported_Type_Error(v) => Error::json_Unsupported_Type_Error(v),
    }
    // (Odin's `return nil` after the switch is unreachable: the Rust match
    // covers every variant of the union.)
}
