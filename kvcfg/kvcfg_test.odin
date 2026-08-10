package kvcfg

import "core:testing"

@(test)
test_parse_to_map :: proc(t: ^testing.T) {
	data := `# Player properties
name = John
age  = 23

# Navigation
KEY_UP    = moveUp
KEY_DOWN  = moveDown
KEY_SPACE = shoot`
	m, err := parse_to_map(transmute([]u8)data)
	defer delete(m)
	testing.expect(t, err == nil, "no error")
	testing.expect(t, m["name"] == "John", "name")
	testing.expect(t, m["age"] == "23", "age")
	testing.expect(t, m["KEY_UP"] == "moveUp", "key up")
	testing.expect(t, m["KEY_DOWN"] == "moveDown", "key down")
	testing.expect(t, m["KEY_SPACE"] == "shoot", "key space")
	testing.expect(t, len(m) == 5, "all pairs parsed")
}

@(test)
test_parse_to_map_values_with_equals :: proc(t: ^testing.T) {
	data := "url = https://example.com/path?q=1"
	m, err := parse_to_map(transmute([]u8)data)
	defer delete(m)
	testing.expect(t, err == nil, "no error")
	testing.expect(t, m["url"] == "https://example.com/path?q=1", "value keeps equals")
}

@(test)
test_parse_to_map_rounds_whitespace :: proc(t: ^testing.T) {
	data := "  key  =  value with spaces  "
	m, err := parse_to_map(transmute([]u8)data)
	defer delete(m)
	testing.expect(t, err == nil, "no error")
	testing.expect(t, m["key"] == "value with spaces", "trimmed value")
}

@(test)
test_parse_error_missing_equals :: proc(t: ^testing.T) {
	data := "name = John\ninvalid line without equals"
	m, err := parse_to_map(transmute([]u8)data)
	defer delete(m)
	v := err.(ParseError)
	testing.expect(t, v.msg == .Expected_Key_Value_Pair, "error message")
	testing.expect(t, v.line_no == 2, "error line number")
}

@(test)
test_parse_error_callback :: proc(t: ^testing.T) {
	MyError :: enum {
		None,
		UnknownProperty,
	}

	data := "name = 1\nwhoisit = 2"
	err := parse_with_callback(transmute([]u8)data, MyError, proc(key, value: string, user_data: rawptr) -> MyError {
			if key != "name" do return .UnknownProperty
			return .None
		}, nil)
	testing.expect(t, err != nil, "callback failure reported")
	v := err.(HandlerError(MyError))
	testing.expect(t, v.line_no == 2, "error line number")
}

@(test)
test_parse_empty_data :: proc(t: ^testing.T) {
	m, err := parse_to_map({})
	defer delete(m)
	testing.expect(t, err == nil, "no error")
	testing.expect(t, len(m) == 0, "empty map")
}

@(test)
test_parse_to_map_overwrites :: proc(t: ^testing.T) {
	data := "a = 1\na = 2"
	m, err := parse_to_map(transmute([]u8)data)
	defer delete(m)
	testing.expect(t, err == nil, "no error")
	testing.expect(t, m["a"] == "2", "last value wins")
}

@(test)
test_marshal_string_map_sorted :: proc(t: ^testing.T) {
	m := make(map[string]string)
	defer delete(m)
	m["name"] = "John"
	m["age"] = "23"
	m["KEY"] = "moveUp"
	out := marshal_string_map(m)
	defer delete(out)
	expected := "KEY=moveUp\nage=23\nname=John\n"
	testing.expect(t, string(out) == expected, "sorted marshal output")
}

@(test)
test_marshal_parse_roundtrip :: proc(t: ^testing.T) {
	m := make(map[string]string)
	defer delete(m)
	m["color"] = "red"
	m["size"] = "large"
	out := marshal_string_map(m)
	defer delete(out)

	parsed, err := parse_to_map(out)
	defer delete(parsed)
	testing.expect(t, err == nil, "no error")
	testing.expect(t, parsed["color"] == "red", "color")
	testing.expect(t, parsed["size"] == "large", "size")
}
