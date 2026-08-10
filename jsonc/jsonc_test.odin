package jsonc

import "core:testing"
import "core:encoding/json"

@(test)
test_sanitize_line_comments :: proc(t: ^testing.T) {
	input := `{"name": "John", // comment
"age": 23}`
	clean, err := sanitize(transmute([]u8)input)
	defer delete(clean)
	testing.expect(t, err == nil, "no error")
	expected := "{\"name\": \"John\", \n\"age\": 23}"
	testing.expect(t, clean == expected, "line comment removed")
}

@(test)
test_sanitize_block_comments :: proc(t: ^testing.T) {
	input := `{/* block
comment */"name": "John"}`
	clean, err := sanitize(transmute([]u8)input)
	defer delete(clean)
	testing.expect(t, err == nil, "no error")
	expected := `{"name": "John"}`
	testing.expect(t, clean == expected, "block comment removed")
}

@(test)
test_sanitize_keeps_strings :: proc(t: ^testing.T) {
	input := `{"url": "http://example.com/path", "path": "a//b", "star": "*/"}`
	clean, err := sanitize(transmute([]u8)input)
	defer delete(clean)
	testing.expect(t, err == nil, "no error")
	expected := `{"url": "http://example.com/path", "path": "a//b", "star": "*/"}`
	testing.expect(t, clean == expected, "strings preserved")
}

@(test)
test_sanitize_invalid_utf8 :: proc(t: ^testing.T) {
	bad := []byte{0x7b, 0xff, 0x7d}
	_, err := sanitize(bad)
	testing.expect(t, err != nil, "invalid utf-8 error")
	_, is_invalid := err.(Invalid_UTF8_Error)
	testing.expect(t, is_invalid, "Invalid_UTF8_Error type")
}

@(test)
test_has_comment_runes :: proc(t: ^testing.T) {
	with_line := `{"a": 1} // c`
	testing.expect(t, has_comment_runes(transmute([]u8)with_line), "line comment detected")

	with_block := `{"a": 1} /* c */`
	testing.expect(t, has_comment_runes(transmute([]u8)with_block), "block comment detected")

	plain := `{"a": 1}`
	testing.expect(t, !has_comment_runes(transmute([]u8)plain), "no comments")
}

@(test)
test_unmarshal_into_struct :: proc(t: ^testing.T) {
	Config :: struct {
		name: string `json:"name"`,
		age:  int    `json:"age"`,
	}

	data := `{ "name": "John", // the name
"age": 23 }`
	cfg: Config
	err := unmarshal(transmute([]u8)data, &cfg)
	testing.expect(t, err == nil, "no error")
	testing.expect(t, cfg.name == "John", "name field")
	testing.expect(t, cfg.age == 23, "age field")
}

@(test)
test_unmarshal_parse_error :: proc(t: ^testing.T) {
	Config :: struct {
		name: string `json:"name"`,
	}

	data := `{ "name": }`
	cfg: Config
	err := unmarshal(transmute([]u8)data, &cfg)
	testing.expect(t, err != nil, "parse error reported")
}

@(test)
test_unmarshal_valid_json_without_comments :: proc(t: ^testing.T) {
	Config :: struct {
		age: int `json:"age"`,
	}

	data := `{ "age": 42 }`
	cfg: Config
	err := unmarshal(transmute([]u8)data, &cfg)
	testing.expect(t, err == nil, "no error")
	testing.expect(t, cfg.age == 42, "age field")
}

@(test)
test_sanitize_then_parse :: proc(t: ^testing.T) {
	input := `{ "a": 1, "b": "x" } // comment`
	clean, serr := sanitize(transmute([]u8)input)
	defer delete(clean)
	testing.expect(t, serr == nil, "sanitize ok")
	parsed, perr := json.parse(transmute([]u8)clean)
	defer json.destroy_value(parsed)
	testing.expect(t, perr == .None, "parse ok")
}
