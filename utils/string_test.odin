package utils

import "core:fmt"
import "core:slice"
import "core:testing"

@(test)
test_capitalize_string :: proc(t: ^testing.T) {
	got := capitalize_string("hello")
	defer delete(got)
	testing.expect(t, got == "Hello", fmt.tprintf("got %q", got))

	got2 := capitalize_string("")
	defer delete(got2)
	testing.expect(t, got2 == "", "empty string")
}

@(test)
test_uncapitalize_string :: proc(t: ^testing.T) {
	got := uncapitalize_string("Hello")
	defer delete(got)
	testing.expect(t, got == "hello", fmt.tprintf("got %q", got))
}

@(test)
test_string_whitespace_checks :: proc(t: ^testing.T) {
	testing.expect(t, string_has_leading_whitespace("  x"), "leading ws")
	testing.expect(t, !string_has_leading_whitespace("x "), "no leading ws")
	testing.expect(t, !string_has_leading_whitespace(""), "empty")

	testing.expect(t, string_has_trailing_whitespace("x "), "trailing ws")
	testing.expect(t, !string_has_trailing_whitespace(" x"), "no trailing ws")

	testing.expect(t, string_has_whitespace("a b"), "has ws")
	testing.expect(t, !string_has_whitespace("ab"), "no ws")
}

@(test)
test_string_contains_fold :: proc(t: ^testing.T) {
	testing.expect(t, string_contains_fold("Hello World", "WORLD"), "fold contains")
	testing.expect(t, string_contains_fold("Hello", ""), "empty substr")
	testing.expect(t, !string_contains_fold("hello", "world"), "no match")
}

@(test)
test_win1251_round_trip :: proc(t: ^testing.T) {
	// UTF-8 "Привет" -> Windows-1251 bytes.
	got := utf8_to_win1251_soft("Привет")
	defer delete(got)
	want := []byte{0xCF, 0xF0, 0xE8, 0xE2, 0xE5, 0xF2}
	testing.expect(t, slice.equal(got, want), fmt.tprintf("got %v, want %v", got, want))

	// ASCII passes through.
	ascii := utf8_to_win1251_soft("Hello")
	defer delete(ascii)
	testing.expect(t, slice.equal(ascii, []byte{'H', 'e', 'l', 'l', 'o'}), fmt.tprintf("got %v", ascii))

	// Characters without a mapping are ignored.
	ignored := utf8_to_win1251_soft("日本語")
	defer delete(ignored)
	testing.expect(t, len(ignored) == 0, fmt.tprintf("got %v", ignored))

	// Round trip.
	back := win1251_to_string_soft(got)
	defer delete(back)
	testing.expect(t, back == "Привет", fmt.tprintf("got %q", back))

	// NUL-terminated input stops at the first NUL.
	terminated := win1251_to_string_soft([]byte{'A', 'B', 0, 0xCF})
	defer delete(terminated)
	testing.expect(t, terminated == "AB", fmt.tprintf("got %q", terminated))
}

@(test)
test_trim_string_to_rune_count :: proc(t: ^testing.T) {
	testing.expect(t, trim_string_to_rune_count("Привет мир", 4) == "Прив", "rune truncation")
	testing.expect(t, trim_string_to_rune_count("hello", 10) == "hello", "no truncation")
	testing.expect(t, trim_string_to_rune_count("hello", 0) == "", "zero limit")
	testing.expect(t, trim_string_to_rune_count("hello", -1) == "", "negative limit")
}

@(test)
test_string_collapse_spaces :: proc(t: ^testing.T) {
	got := string_collapse_spaces("  a  b   c ")
	defer delete(got)
	testing.expect(t, got == "a b c", fmt.tprintf("got %q", got))

	// Already clean: no allocation, the original slice is returned.
	s := "a b c"
	got2 := string_collapse_spaces(s)
	defer delete(got2)
	testing.expect(t, got2 == "a b c", fmt.tprintf("got %q", got2))
}

@(test)
test_string_has_only_non_consecutive_ascii_spaces :: proc(t: ^testing.T) {
	testing.expect(t, string_has_only_non_consecutive_ascii_spaces("a b"), "single spaces ok")
	testing.expect(t, string_has_only_non_consecutive_ascii_spaces("ab"), "no whitespace ok")
	testing.expect(t, !string_has_only_non_consecutive_ascii_spaces("a  b"), "consecutive spaces")
	testing.expect(t, !string_has_only_non_consecutive_ascii_spaces("a\tb"), "tab")
}

@(test)
test_truncate_string_bytes :: proc(t: ^testing.T) {
	// "Привет" is 6 bytes: П(2) р(2) и(2) ... 5 bytes cuts inside a rune.
	got := truncate_string_bytes("Привет", 5)
	testing.expect(t, got == "Пр", fmt.tprintf("got %q", got))

	testing.expect(t, truncate_string_bytes("hello", 10) == "hello", "within limit")
	testing.expect(t, truncate_string_bytes("hello", 0) == "", "zero limit")
}

@(test)
test_is_ascii_control :: proc(t: ^testing.T) {
	testing.expect(t, is_ascii_control(u8(0x1F)), "0x1F is control")
	testing.expect(t, is_ascii_control(u8(0x7F)), "0x7F is control")
	testing.expect(t, !is_ascii_control(u8('A')), "'A' is not control")
	testing.expect(t, is_ascii_control(rune('\n')), "'\\n' is control")
	testing.expect(t, !is_ascii_control(rune('z')), "'z' is not control")
}

@(test)
test_split_to_slice :: proc(t: ^testing.T) {
	parts := make([]string, 3)
	defer delete(parts)
	n := split_to_slice(parts, "a,b,c,d", ",")
	testing.expect(t, n == 4, fmt.tprintf("n = %d, want 4", n))
	testing.expect(t, parts[0] == "a" && parts[1] == "b" && parts[2] == "c", fmt.tprintf("parts = %v", parts))
}

@(test)
test_get_split_part :: proc(t: ^testing.T) {
	part, ok := get_split_part("a,b,c", ",", 1)
	testing.expect(t, ok && part == "b", fmt.tprintf("got (%q, %v)", part, ok))

	part2, ok2 := get_split_part("a,b,c", ",", 5)
	testing.expect(t, !ok2 && part2 == "", fmt.tprintf("got (%q, %v)", part2, ok2))
}

@(test)
test_string_prefix_suffix_fold :: proc(t: ^testing.T) {
	testing.expect(t, string_has_prefix_fold("HelloWorld", "hello"), "prefix fold")
	testing.expect(t, string_has_suffix_fold("HelloWorld", "WORLD"), "suffix fold")

	testing.expect(t, string_trim_prefix_fold("HelloWorld", "hello") == "World", "trim prefix fold")
	testing.expect(t, string_trim_suffix_fold("HelloWorld", "world") == "Hello", "trim suffix fold")
	testing.expect(t, string_trim_prefix_fold("Hello", "zzz") == "Hello", "no trim")
}
