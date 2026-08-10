package filepos

import "core:testing"

@(test)
test_empty_data :: proc(t: ^testing.T) {
	p := byte_offset_to_line_position({}, 5)
	testing.expect(t, p.byte_offset == 5, "byte offset preserved")
	testing.expect(t, p.line_number == 1, "line number")
	testing.expect(t, p.column == 1, "column")
	testing.expect(t, p.line == "", "empty line")
}

@(test)
test_first_line :: proc(t: ^testing.T) {
	data := "hello\nworld\nfoo"
	p := byte_offset_to_line_position(transmute([]u8)data, 2)
	testing.expect(t, p.line_number == 1, "first line")
	testing.expect(t, p.column == 2, "column")
	testing.expect(t, p.line == "hello", "line content")
}

@(test)
test_second_line :: proc(t: ^testing.T) {
	data := "hello\nworld\nfoo"
	p := byte_offset_to_line_position(transmute([]u8)data, 9)
	testing.expect(t, p.line_number == 2, "second line")
	testing.expect(t, p.column == 3, "column inside second line")
	testing.expect(t, p.line == "world", "line content")
}

@(test)
test_offset_at_newline :: proc(t: ^testing.T) {
	data := "ab\ncd"
	p := byte_offset_to_line_position(transmute([]u8)data, 2)
	testing.expect(t, p.line_number == 1, "newline offset belongs to previous line")
	testing.expect(t, p.column == 2, "column")
	testing.expect(t, p.line == "ab", "line content")
}

@(test)
test_offset_out_of_range :: proc(t: ^testing.T) {
	data := "ab\ncd"
	p := byte_offset_to_line_position(transmute([]u8)data, -10)
	testing.expect(t, p.byte_offset == 0, "clamped to zero")

	p = byte_offset_to_line_position(transmute([]u8)data, 100)
	testing.expect(t, p.byte_offset == 4, "clamped to max")
	testing.expect(t, p.line_number == 2, "line number at max")
	testing.expect(t, p.column == 1, "column at max")
	testing.expect(t, p.line == "cd", "line content at max")
}

@(test)
test_last_line_without_newline :: proc(t: ^testing.T) {
	data := "a\nb"
	p := byte_offset_to_line_position(transmute([]u8)data, len(data) - 1)
	testing.expect(t, p.line_number == 2, "last line")
	testing.expect(t, p.line == "b", "line content")
}
