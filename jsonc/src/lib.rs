// Package jsonc removes comments from JSON. This allows parsing JSON files
// with Go-like single-line and multi-line comments.
//
// Port of the original jsonc package. The JSON parser subset this crate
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
    // The original's union members; the dotted names are transliterated with
    // underscores as `json_Error`, `json_Unmarshal_Data_Error` and
    // `json_Unsupported_Type_Error`.
    json_Error(json::Error),
    json_Unmarshal_Data_Error(json::Unmarshal_Data_Error),
    json_Unsupported_Type_Error(json::Unsupported_Type_Error),
}

// State machine flags.
//
// (Kept private to this module; the has_comment_runes variant is part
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

// A set of Flag bits packed in one byte.
#[derive(Clone, Copy, Default)]
struct Flag_Set(u8);

impl Flag_Set {
    // true when the flag's bit is set in the state word
    fn contains(self, flag: Flag) -> bool {
        self.0 & (1 << (flag as u32)) != 0
    }

    // true when any of the given flags is set in the state word
    fn contains_any(self, flags: &[Flag]) -> bool {
        flags.iter().any(|&flag| self.contains(flag))
    }

    // sets the flag's bit in the state word
    fn add(&mut self, flag: Flag) {
        self.0 |= 1 << (flag as u32);
    }

    // clears the flag's bit in the state word
    fn remove(&mut self, flag: Flag) {
        self.0 &= !(1 << (flag as u32));
    }
}

/// sanitize removes all comments from JSONC data but does not validate the
/// data. It returns an Invalid_UTF8_Error if the data is not valid UTF-8.
///
/// The caller owns the returned string.
#[allow(unused_assignments)]
pub fn sanitize(data: &[u8]) -> Result<String, Error> {
    // the data must be valid UTF-8
    if !json::utf8::valid_string(data) {
        return Err(Error::Invalid_UTF8_Error(Invalid_UTF8_Error::Invalid_UTF8));
    }
    if !has_comment_runes(data) {
        // no comments: the input is copied unchanged
        return Ok(String::from_utf8(data.to_vec()).unwrap());
    }

    // cleaned byte buffer sized to the input length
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
                        // fall through to write the byte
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
                    // fall through to write the byte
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
                    continue; // skip this byte
                }
            }
            b'*' => {
                let mut skip = false;
                if state.contains(Flag::is_string) {
                    // fall through to write the byte
                } else if should_check_next {
                    state.add(Flag::is_comment_block);
                    skip = true;
                } else if state.contains(Flag::is_comment_block) {
                    state.add(Flag::check_next);
                    skip = true;
                }
                if skip {
                    continue; // skip this byte
                }
            }
            _ => {}
        }

        if state.contains_any(&[Flag::is_comment_line, Flag::is_comment_block]) {
            continue; // skip this byte
        }

        sb.push(b); // write the byte into the cleaned buffer
    }

    // finish the cleaned buffer; it echoes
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
        // sanitize first, propagating any error
        let clean = match sanitize(data) {
            Ok(clean) => clean,
            Err(err) => return Err(err),
        };
        // the cleaned copy is consumed as owned bytes (freed on drop).
        Cow::Owned(clean.into_bytes())
    } else {
        Cow::Borrowed(data)
    };

    if let Err(jerr) = json::unmarshal(&json_data, v) {
        return Err(error_from_unmarshal(jerr));
    }
    Ok(())
}

/// has_comment_runes returns true if the data contains a comment.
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
    // The original's fall-through return after the switch is unreachable: the
    // Rust match covers every variant.
}
