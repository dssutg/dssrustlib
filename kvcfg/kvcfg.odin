// Package kvcfg implements the parser for the kv-format.
//
// The kv-format is a simple key-value file format like this:
//
//	# Player properties
//	name = John
//	age  = 23
//
//	# Navigation
//	KEY_UP    = moveUp
//	KEY_DOWN  = moveDown
//	KEY_LEFT  = moveLeft
//	KEY_RIGHT = moveRight
//	KEY_SPACE = shoot
//
//	...
//
// Each line contains a key-value pair separated by the equals (=) sign. Leading
// and trailing spaces in each line are ignored, as well as the spaces around
// the equals sign. Blank lines and comments are ignored. Comments start with
// the hash (#) sign, and can have any characters until the end of line.
// Comments can only be alone on a separate line.
//
// The semantics of both the key and value are not defined because it is meant
// to be up to the user of this package.
//
// The origin and one of the applications of this format is to store
// the localization strings. This is so common that the handy parse_to_map
// procedure is written exactly for that.
package kvcfg

import "core:strings"

ParseErrorMessage :: enum {
	Expected_Key_Value_Pair, // expected key-value pair separated by equals
	Cannot_Handle_Key_Value_Pair, // callback failed to handle the key-value pair
}

// ParseError is the error returned by the kv-parser.
ParseError :: struct {
	msg:     ParseErrorMessage,
	line_no: int, // line number in the key-value input with the error
}

// HandlerError is the error returned by the user-defined handler.
HandlerError :: struct($HandlerError: typeid) {
	msg:     HandlerError,
	line_no: int, // line number in the key-value input with the error
}

// Error is the error returned by the kv-parser or the user-defiend handler.
Error :: union($E: typeid) {
	ParseError,
	HandlerError(E),
}

// parse_to_map returns the parsed key-value map parsed from the provided data
// in kv-format, or an error, if any. The semantics of the both key and value
// are not defined, i.e., the procedure simply fills the result map with the
// key-value pairs. This can be useful for localization strings.
//
// The returned map and its key/value strings borrow from the provided data,
// so the data must stay alive for as long as the map is used. Free the map
// with delete once done.
parse_to_map :: proc(
	data: []byte,
	allocator := context.allocator,
) -> (
	out: map[string]string,
	err: Error(int),
) {
	result := make(map[string]string, allocator)

	parse_err := parse_with_callback(
		data,
		int,
		proc(key, value: string, user_data: rawptr) -> int {
			result_ptr := cast(^map[string]string)user_data
			result_ptr^[key] = value
			return 0
		},
		&result,
	)

	return result, parse_err
}

// parse_with_callback parses the data in the kv-format, and calls handle_pair
// to handle each parsed pair. If the handler callback returns false, the
// parser stops and returns a ParseError with the line number in the data
// where the error occurred.
//
// user_data is passed to handle_pair on every call. The key and value passed
// to handle_pair borrow from the provided data.
parse_with_callback :: proc(
	data: []byte,
	$E: typeid,
	handle_pair: proc(key, value: string, user_data: rawptr) -> E,
	user_data: rawptr,
) -> Error(E) {
	line_no := 1
	content := string(data)
	for line in strings.split_lines_iterator(&content) {
		defer line_no += 1

		// Ignore leading and trailing whitespace.
		line := strings.trim_space(line)

		// Ignore empty line or comments.
		if line == "" || strings.has_prefix(line, "#") {
			continue
		}

		// Parse at most 2 =-separated parts in this line.
		eq := strings.index_byte(line, '=')
		if eq < 0 {
			// Only key value pairs expected.
			return ParseError{line_no = line_no, msg = .Expected_Key_Value_Pair}
		}

		// Ignore spaces around the equal sign in both key and value.
		key := strings.trim_space(line[:eq])
		value := strings.trim_space(line[eq + 1:])

		// Call the handler callback with the parsed key-value pair.
		zero: E
		if msg := handle_pair(key, value, user_data); msg != zero {
			return HandlerError(E){line_no = line_no, msg = msg}
		}
	}

	return nil
}
