// Package filepos provides the routines to work with file positions.
// It's useful to make parser error reporting richer and human-readable.
package filepos

import "core:bytes"

// LinePosition stores a human-readable position of a file offset.
LinePosition :: struct {
	byte_offset: int, // Data offset in bytes (0-based)
	line_number: int, // Number of \n-separated line of the offset (1-based)
	column:      int, // Byte offset inside the line (0-based)
	line:        string, // Line content at the offset
}

// byte_offset_to_line_position returns the line number (1-based), column
// (0-based), and the full line content at the given byte offset in data.
// If offset is out of range, the function returns the line position of the
// minimum (if negative) or maximum offset in the provided data. If the
// provided data is of zero length, the function returns line number and
// column equal to one, and an empty line.
byte_offset_to_line_position :: proc(data: []byte, offset: int) -> LinePosition {
	// Handle edge case when data length is zero.
	if len(data) == 0 {
		return {byte_offset = offset, line_number = 1, column = 1, line = ""}
	}

	// Make sure offset stays within the data bounds.
	off := clamp(offset, 0, len(data) - 1)

	// Scan bytes up to offset to count newlines and
	// locate the start of the line.
	line_num := 1
	line_start := 0
	rest := data[:off]
	for {
		idx := bytes.index_byte(rest, '\n')
		if idx < 0 {
			break
		}
		line_num += 1
		line_start += idx + 1
		rest = rest[idx + 1:]
	}

	// Column is byte offset minus the start-of-line index.
	column := off - line_start

	// Find the end of line (next '\n') after lineStart.
	idx := bytes.index_byte(data[line_start:], '\n')
	line_end := line_start
	if idx >= 0 {
		line_end = line_start + idx
	} else {
		line_end = len(data)
	}

	return {
		byte_offset = off,
		line_number = line_num,
		column = column,
		line = string(data[line_start:line_end]),
	}
}
