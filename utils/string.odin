// String manipulation routines.
package utils

import "core:slice"
import "base:intrinsics"
import "core:strings"
import "core:unicode"
import "core:unicode/utf8"

// capitalize_string returns the string with the first character in uppercase.
// If the string is empty, it returns the empty string.
// The returned string must be deleted with delete() by the caller.
capitalize_string :: proc(s: string, allocator := context.allocator) -> string {
	return change_first_rune_in_string(s, unicode.to_upper, allocator)
}

// uncapitalize_string returns the string with the first character in lowercase.
// If the string is empty, it returns the empty string.
// The returned string must be deleted with delete() by the caller.
uncapitalize_string :: proc(s: string, allocator := context.allocator) -> string {
	return change_first_rune_in_string(s, unicode.to_lower, allocator)
}

// string_has_leading_whitespace reports whether s begins with a Unicode whitespace rune.
string_has_leading_whitespace :: proc(s: string) -> bool {
	return string_has_leading_rune_proc(s, unicode.is_space)
}

// string_has_trailing_whitespace reports whether s ends with a Unicode whitespace rune.
string_has_trailing_whitespace :: proc(s: string) -> bool {
	return string_has_trailing_rune_proc(s, unicode.is_space)
}

// string_has_whitespace reports whether s has a Unicode whitespace rune.
string_has_whitespace :: proc(s: string) -> bool {
	return string_has_any_rune_proc(s, unicode.is_space)
}

change_first_rune_in_string :: proc(
	s: string,
	f: proc(_: rune) -> rune,
	allocator := context.allocator,
) -> string {
	n := len(s)

	if n == 0 do return ""

	first_rune, first_rune_len := utf8.decode_rune_in_string(s)
	new_rune_buf, new_rune_len := utf8.encode_rune(f(first_rune))
	rest := s[first_rune_len:]

	new_s := make([]byte, new_rune_len + len(rest), allocator = allocator)
	copy(new_s, new_rune_buf[:new_rune_len])
	copy(new_s[new_rune_len:], rest)

	return string(new_s)
}

string_has_leading_rune_proc :: proc(s: string, f: proc(_: rune) -> bool) -> bool {
	if s == "" do return false
	r, _ := utf8.decode_rune_in_string(s)
	return f(r)
}

string_has_trailing_rune_proc :: proc(s: string, f: proc(_: rune) -> bool) -> bool {
	if s == "" do return false
	r, _ := utf8.decode_last_rune_in_string(s)
	return f(r)
}

string_has_any_rune_proc :: proc(s: string, f: proc(_: rune) -> bool) -> bool {
	for r in s {
		if f(r) do return true
	}
	return false
}

// string_contains_fold reports whether substr is within s ignoring
// case-sensitivity. Both s and substr are interpreted as UTF-8 strings.
// Characters are equal under simple Unicode case-folding, which is a
// more general form of case-insensitivity.
string_contains_fold :: proc(s, substr: string) -> bool {
	if substr == "" do return true
	n, m := len(s), len(substr)
	if n < m do return false
	for i in 0 ..= n - m {
		if strings.equal_fold(s[i:i + m], substr) do return true
	}
	return false
}

// unicode_to_1251_partial maps a Unicode code point to its Windows-1251 byte.
// Zero values denote characters that have no Windows-1251 representation.
unicode_to_1251_partial := [0x2122 + 1]byte {
	0x00A0 = 160, 0x00A4 = 164, 0x00A6 = 166, 0x00A7 = 167, 0x00A9 = 169, 0x00AB = 171, 0x00AC = 172,
	0x00AD = 173, 0x00AE = 174, 0x00B0 = 176, 0x00B1 = 177, 0x00B5 = 181, 0x00B6 = 182, 0x00B7 = 183,
	0x00BB = 187, 0x0401 = 168, 0x0402 = 128, 0x0403 = 129, 0x0404 = 170, 0x0405 = 189, 0x0406 = 178,
	0x0407 = 175, 0x0408 = 163, 0x0409 = 138, 0x040A = 140, 0x040B = 142, 0x040C = 141, 0x040E = 161,
	0x040F = 143, 0x0410 = 192, 0x0411 = 193, 0x0412 = 194, 0x0413 = 195, 0x0414 = 196, 0x0415 = 197,
	0x0416 = 198, 0x0417 = 199, 0x0418 = 200, 0x0419 = 201, 0x041A = 202, 0x041B = 203, 0x041C = 204,
	0x041D = 205, 0x041E = 206, 0x041F = 207, 0x0420 = 208, 0x0421 = 209, 0x0422 = 210, 0x0423 = 211,
	0x0424 = 212, 0x0425 = 213, 0x0426 = 214, 0x0427 = 215, 0x0428 = 216, 0x0429 = 217, 0x042A = 218,
	0x042B = 219, 0x042C = 220, 0x042D = 221, 0x042E = 222, 0x042F = 223, 0x0430 = 224, 0x0431 = 225,
	0x0432 = 226, 0x0433 = 227, 0x0434 = 228, 0x0435 = 229, 0x0436 = 230, 0x0437 = 231, 0x0438 = 232,
	0x0439 = 233, 0x043A = 234, 0x043B = 235, 0x043C = 236, 0x043D = 237, 0x043E = 238, 0x043F = 239,
	0x0440 = 240, 0x0441 = 241, 0x0442 = 242, 0x0443 = 243, 0x0444 = 244, 0x0445 = 245, 0x0446 = 246,
	0x0447 = 247, 0x0448 = 248, 0x0449 = 249, 0x044A = 250, 0x044B = 251, 0x044C = 252, 0x044D = 253,
	0x044E = 254, 0x044F = 255, 0x0451 = 184, 0x0452 = 144, 0x0453 = 131, 0x0454 = 186, 0x0455 = 190,
	0x0456 = 179, 0x0457 = 191, 0x0458 = 188, 0x0459 = 154, 0x045A = 156, 0x045B = 158, 0x045C = 157,
	0x045E = 162, 0x045F = 159, 0x0490 = 165, 0x0491 = 180, 0x2013 = 150, 0x2014 = 151, 0x2018 = 145,
	0x2019 = 146, 0x201A = 130, 0x201C = 147, 0x201D = 148, 0x201E = 132, 0x2020 = 134, 0x2021 = 135,
	0x2022 = 149, 0x2026 = 133, 0x2030 = 137, 0x2039 = 139, 0x203A = 155, 0x20AC = 136, 0x2116 = 185,
	0x2122 = 153,
}

// win_1251_to_unicode maps a Windows-1251 byte offset (byte - 128) to its
// Unicode code point.
win_1251_to_unicode := [128]u16 {
	0x0402, 0x0403, 0x201A, 0x0453, 0x201E, 0x2026, 0x2020, 0x2021, 0x20AC,
	0x2030, 0x0409, 0x2039, 0x040A, 0x040C, 0x040B, 0x040F, 0x0452, 0x2018,
	0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x0000, 0x2122, 0x0459,
	0x203A, 0x045A, 0x045C, 0x045B, 0x045F, 0x00A0, 0x040E, 0x045E, 0x0408,
	0x00A4, 0x0490, 0x00A6, 0x00A7, 0x0401, 0x00A9, 0x0404, 0x00AB, 0x00AC,
	0x00AD, 0x00AE, 0x0407, 0x00B0, 0x00B1, 0x0406, 0x0456, 0x0491, 0x00B5,
	0x00B6, 0x00B7, 0x0451, 0x2116, 0x0454, 0x00BB, 0x0458, 0x0405, 0x0455,
	0x0457, 0x0410, 0x0411, 0x0412, 0x0413, 0x0414, 0x0415, 0x0416, 0x0417,
	0x0418, 0x0419, 0x041A, 0x041B, 0x041C, 0x041D, 0x041E, 0x041F, 0x0420,
	0x0421, 0x0422, 0x0423, 0x0424, 0x0425, 0x0426, 0x0427, 0x0428, 0x0429,
	0x042A, 0x042B, 0x042C, 0x042D, 0x042E, 0x042F, 0x0430, 0x0431, 0x0432,
	0x0433, 0x0434, 0x0435, 0x0436, 0x0437, 0x0438, 0x0439, 0x043A, 0x043B,
	0x043C, 0x043D, 0x043E, 0x043F, 0x0440, 0x0441, 0x0442, 0x0443, 0x0444,
	0x0445, 0x0446, 0x0447, 0x0448, 0x0449, 0x044A, 0x044B, 0x044C, 0x044D,
	0x044E, 0x044F,
}

// utf8_to_win1251_soft returns the slice of bytes in Windows-1251 encoding
// converted from UTF-8 string. Invalid characters are ignored and not
// added to the result bytes.
// The returned slice must be deleted with delete() by the caller.
utf8_to_win1251_soft :: proc(s: string, allocator := context.allocator) -> []byte {
	// Windows-1251 always takes less bytes than UTF-8 so
	// we can preallocate the buffer to the max possible size.
	b := make([dynamic]byte, 0, len(s), allocator)

	for c in s {
		// Ignore invalid runes.
		if c < 0 do continue

		// Fast path for ASCII.
		if c <= 127 {
			append(&b, u8(c))
			continue
		}

		// If greater than the maximum character in the table.
		if c >= rune(len(unicode_to_1251_partial)) do continue

		// Look up the value in the table.
		if c1251 := unicode_to_1251_partial[c]; c1251 != 0 do append(&b, c1251)
	}

	return b[:]
}

// win1251_to_string_soft returns the UTF-8 encoded string converted from
// NUL-terminated slice of bytes in Windows-1251 encoding. Invalid
// characters are ignored and not added to the result bytes.
// The returned string must be deleted with delete() by the caller.
win1251_to_string_soft :: proc(b: []byte, allocator := context.allocator) -> string {
	// Preallocate for UCS-2 (BMP characters).
	sb := strings.builder_make_len_cap(0, len(b) * 2, allocator)

	for c in b {
		if c == 0 do break // NUL terminator
		switch {
		case c < 128:
			strings.write_byte(&sb, c) // ASCII
		case c == 152:
		// Ignore non-existent codepoint in Windows-1251
		case:
			strings.write_rune(&sb, rune(win_1251_to_unicode[c - 128])) // Look up in table
		}
	}

	return strings.to_string(sb)
}

// trim_string_to_rune_count returns s limited to at most max_runes.
// If the max_runes is less than or equal to zero, an empty string
// is returned. String does not have to be valid UTF-8.
// This function does not allocate.
trim_string_to_rune_count :: proc(s: string, max_runes: int) -> string {
	// Fast path: zero or negative rune count.
	if max_runes <= 0 do return ""

	// Fast path: if length in runes is <= max_runes,
	// return original string.
	if utf8.rune_count_in_string(s) <= max_runes do return s

	// Find byte index of the max-th rune.
	i := 0
	for r := 0; r < max_runes && i < len(s); r += 1 {
		_, size := utf8.decode_rune_in_string(s[i:])
		i += size
	}

	// Slice to the max-th rune.
	return s[:i]
}

// string_collapse_spaces removes both leading and trailing whitespace from s,
// and replaces any consecutive whitespace with a single ASCII space (0x20). It
// preserves the original byte sequence (including invalid UTF-8). If the
// string already contains only non-consecutive ASCII spaces, the original
// string without leading and trailing whitespace is returned.
// A new allocation is done only if cleaning is needed and cannot be done
// by slicing the string.
string_collapse_spaces :: proc(s: string, allocator := context.allocator) -> string {
	// Remove leading and trailing whitespace.
	// No allocation, only slicing.
	str := strings.trim_space(s)
	if str == "" do return ""

	// Count the final length.
	final_len := 0
	part_count := 0
	{
		rest := str
		for part in strings.fields_iterator(&rest) {
			final_len += len(part)
			part_count += 1
		}
	}
	delim_count := part_count - 1
	final_len += delim_count

	dst := make([]byte, final_len, allocator = allocator)

	first := true
	rest := str
	dst_idx := 0
	for part in strings.fields_iterator(&rest) {
		if !first {
			dst[dst_idx] = ' '
			dst_idx += 1
		}
		first = false
		copy(dst[dst_idx:], part)
		dst_idx += len(part)
	}

	return string(dst[:])
}

// string_has_only_non_consecutive_ascii_spaces reports whether s contains only
// ASCII non-consecutive spaces (0x20). Returns false if any other whitespace
// (ASCII or non-ASCII) or consecutive spaces are present.
// Returns true if s does not have whitespace.
string_has_only_non_consecutive_ascii_spaces :: proc(s: string) -> bool {
	n := len(s)
	i := 0
	for i < n { 	// iterate by bytes to avoid UTF-8 decoding
		c := s[i]
		switch c {
		case ' ':
			if i != n - 1 && s[i + 1] == ' ' {
				return false // consecutive ASCII space
			}
			i += 1
		case '\t', '\n', '\v', '\f', '\r':
			return false // other ASCII whitespace
		case:
			if c < utf8.RUNE_SELF { 	// ASCII non-space byte
				i += 1
				continue
			}
			r, size := utf8.decode_rune_in_string(s[i:])
			if unicode.is_space(r) {
				return false // non-ASCII whitespace rune
			}
			i += size // skip rune
		}
	}
	return true
}

// truncate_string_bytes returns the string of at most max_bytes bytes long.
// If the rune at the end of the string becomes invalid after slicing
// the string bytes, the trailing invalid bytes are dropped.
truncate_string_bytes :: proc(s: string, max_bytes: int) -> string {
	str := s

	if max_bytes <= 0 do return "" // limit allows for only empty string

	if len(str) <= max_bytes do return str // already within the limit

	// Take first max_bytes bytes, then back up to valid UTF-8 boundary.
	str = str[:max_bytes]
	for len(str) > 0 {
		if r, n := utf8.decode_last_rune_in_string(str); r != utf8.RUNE_ERROR || n != 1 {
			break // rune is valid, quit
		}
		str = str[:len(str) - 1] // drop invalid byte, until can decode the rune
	}

	return str
}

// is_ascii_control reports whether the provided character
// is ASCII control character.
is_ascii_control :: proc(c: $T) -> bool where intrinsics.type_is_integer(T) {
	return c <= 0x1F || c == 0x7F
}

// split_to_slice splits s to substrings separated by sep to parts slice.
// This function does not allocate memory because the result is put to the
// provided parts slice. The parts that cannot fit in the slice are
// discarded. The total number of split parts including discarded ones
// is returned.
split_to_slice :: proc(parts: []string, s, sep: string) -> int {
	n := 0
	rest := s
	for part in strings.split_iterator(&rest, sep) {
		if n < len(parts) do parts[n] = part
		n += 1
	}
	return n
}

// get_split_part splits s to substrings separated by sep.
// It returns the first part whose index is the part_idx and
// whether the part is found. If part not found, empty string is returned.
// This function does not allocate memory.
get_split_part :: proc(s, sep: string, part_idx: int) -> (string, bool) {
	i := 0
	rest := s
	for part in strings.split_iterator(&rest, sep) {
		if part_idx == i do return part, true
		i += 1
	}
	return "", false
}

// string_has_prefix_fold reports whether the string s begins with prefix.
// Strings are considered equal under simple Unicode case-folding, which is a
// more general form of case-insensitivity.
string_has_prefix_fold :: proc(s, prefix: string) -> bool {
	return len(s) >= len(prefix) && strings.equal_fold(s[:len(prefix)], prefix)
}

// string_has_suffix_fold reports whether the string s ends with suffix.
// Strings are considered equal under simple Unicode case-folding, which is a
// more general form of case-insensitivity.
string_has_suffix_fold :: proc(s, suffix: string) -> bool {
	return len(s) >= len(suffix) && strings.equal_fold(s[len(s) - len(suffix):], suffix)
}

// string_trim_prefix_fold returns s without the provided leading prefix string.
// If s doesn't start with prefix, s is returned unchanged.
// Strings are considered equal under simple Unicode case-folding, which is a
// more general form of case-insensitivity.
string_trim_prefix_fold :: proc(s, prefix: string) -> string {
	return string_has_prefix_fold(s, prefix) ? s[len(prefix):] : s
}

// string_trim_suffix_fold returns s without the provided trailing suffix string
// If s doesn't end with suffix, s is returned unchanged.
// Strings are considered equal under simple Unicode case-folding, which is a
// more general form of case-insensitivity.
string_trim_suffix_fold :: proc(s, suffix: string) -> string {
	return string_has_suffix_fold(s, suffix) ? s[:len(s) - len(suffix)] : s
}
