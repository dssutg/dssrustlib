// Package jsonc removes comments from JSON. This allows parsing JSON files
// with Go-like single-line and multi-line comments.
package jsonc

import "core:encoding/json"
import "core:strings"
import "core:unicode/utf8"

// Invalid_UTF8_Error is returned by sanitize if the data is not valid UTF-8.
Invalid_UTF8_Error :: enum {
	Invalid_UTF8,
}

// Unsupported_Type_Error is returned by unmarshal when the target type is not
// supported by the underlying JSON parser.
Unsupported_Type_Error :: enum {
	Unsupported_Type,
}

// Error is the error type returned by the functions of this package. It is
// either an Invalid_UTF8_Error, an Unsupported_Type_Error, or an error
// reported by the underlying JSON parser.
Error :: union {
	Invalid_UTF8_Error,
	json.Error,
	json.Unmarshal_Data_Error,
	Unsupported_Type_Error,
}

// State machine flags.
@(private)
Flag :: enum u8 {
	has_comment_runes,
	is_string,
	is_comment_line,
	is_comment_block,
	check_next,
}

// sanitize removes all comments from JSONC data but does not validate the
// data. It returns an Invalid_UTF8_Error if the data is not valid UTF-8.
//
// The returned string is allocated with the provided allocator and must be
// freed by the caller.
sanitize :: proc(data: []byte, allocator := context.allocator) -> (out: string, err: Error) {
	if !utf8.valid_string(string(data)) {
		return "", Invalid_UTF8_Error.Invalid_UTF8
	}
	if !has_comment_runes(data) {
		return strings.clone(string(data), allocator), nil
	}

	sb := strings.builder_make_len_cap(0, len(data), allocator)
	defer strings.builder_destroy(&sb)

	state: bit_set[Flag;u8]
	should_check_next := false
	for b in data {
		should_check_next = state & {.check_next} != {}
		state -= {.check_next}

		switch b {
		case '\n':
			state -= {.is_comment_line}
		case '\\':
			if state & {.is_string} != {} {
				state += {.check_next}
			}
		case '"':
			if state & {.is_string} != {} {
				if should_check_next { 	// escaped quote
					// fall through to write the rune
				} else {
					state -= {.is_string}
				}
			} else if state & {.is_comment_line, .is_comment_block} == {} {
				state += {.is_string}
			}
		case '/':
			skip := false
			if state & {.is_string} != {} {
				// fall through to write the rune
			} else if state & {.is_comment_block} != {} {
				if should_check_next {
					state -= {.is_comment_block}
				} else {
					state += {.is_comment_line}
				}
				skip = true
			} else {
				if should_check_next {
					state += {.is_comment_line}
				} else {
					state += {.check_next}
				}
				skip = true
			}
			if skip {
				continue // skip this rune
			}
		case '*':
			skip := false
			if state & {.is_string} != {} {
				// fall through to write the rune
			} else if should_check_next {
				state += {.is_comment_block}
				skip = true
			} else if state & {.is_comment_block} != {} {
				state += {.check_next}
				skip = true
			}
			if skip {
				continue // skip this rune
			}
		}

		if state & {.is_comment_line, .is_comment_block} != {} {
			continue // skip this rune
		}

		strings.write_byte(&sb, b)
	}

	return strings.clone(strings.to_string(sb), allocator), nil
}

// unmarshal parses the JSONC-encoded data and stores the result in the value
// pointed to by v, removing all comments from the data (if any).
//
// It uses has_comment_runes to check whether the data contains any comment.
// If no comments are found, the data is assumed to be valid JSON and the
// UTF-8 validity is not checked.
//
// Any parse error is reported from the underlying json package as is.
unmarshal :: proc(data: []byte, v: ^$T, allocator := context.allocator) -> (err: Error) {
	json_data := data
	if has_comment_runes(data) {
		clean, e := sanitize(data, allocator)
		if e != nil {
			return e
		}
		defer delete(clean, allocator)
		json_data = transmute([]byte)clean
	}

	if jerr := json.unmarshal(json_data, v, allocator = allocator); jerr != nil {
		return error_from_unmarshal(jerr)
	}
	return nil
}

// has_comment_runes returns true if the data contains any comment rune.
// It checks whether the data contains any '/' character, and if so, it looks
// whether the previous one is a '/' or the next one is a '/' or a '*'.
// If not, it returns false.
//
// Caveat: if the data contains a string that looks like a comment as
// '{"url": "//"}', has_comment_runes returns true.
has_comment_runes :: proc(data: []byte) -> bool {
	state: bit_set[Flag;u8]
	for b in data {
		if state & {.check_next} != {} {
			if b == '/' || b == '*' {
				state += {.has_comment_runes}
				return true
			}
			state -= {.check_next}
		}
		if b == '/' {
			state += {.check_next}
		}
	}
	return state & {.has_comment_runes} != {}
}

@(private)
error_from_unmarshal :: proc(e: json.Unmarshal_Error) -> Error {
	switch v in e {
	case json.Error:
		return v
	case json.Unmarshal_Data_Error:
		return v
	case json.Unsupported_Type_Error:
		return Unsupported_Type_Error.Unsupported_Type
	}
	return nil
}
