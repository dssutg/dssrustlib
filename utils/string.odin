// String manipulation routines.
package utils

import "base:intrinsics"
import "core:slice"
import "core:strings"
import "core:unicode"
import "core:unicode/utf8"

// capitalize_string returns the string with the first character in uppercase.
// If the string is empty, it returns the empty string.
// The returned string must be deleted with delete() by the caller.
capitalize_string :: proc(s: string, allocator := context.allocator) -> string {
	if s == "" {
		return ""
	}

	// Convert string to a slice of runes to properly handle Unicode characters.
	runes := utf8.string_to_runes(s, allocator)
	defer delete(runes, allocator)

	// Convert the first rune to uppercase.
	runes[0] = unicode.to_upper(runes[0])

	return utf8.runes_to_string(runes, allocator)
}

// uncapitalize_string returns the string with the first character in lowercase.
// If the string is empty, it returns the empty string.
// The returned string must be deleted with delete() by the caller.
uncapitalize_string :: proc(s: string, allocator := context.allocator) -> string {
	if s == "" {
		return ""
	}

	// Convert string to a slice of runes to properly handle Unicode characters.
	runes := utf8.string_to_runes(s, allocator)
	defer delete(runes, allocator)

	// Convert the first rune to lowercase.
	runes[0] = unicode.to_lower(runes[0])

	return utf8.runes_to_string(runes, allocator)
}

// string_has_leading_whitespace reports whether s begins with a Unicode whitespace rune.
string_has_leading_whitespace :: proc(s: string) -> bool {
	if s == "" {
		return false
	}
	r, _ := utf8.decode_rune_in_string(s)
	return unicode.is_space(r)
}

// string_has_trailing_whitespace reports whether s ends with a Unicode whitespace rune.
string_has_trailing_whitespace :: proc(s: string) -> bool {
	if s == "" {
		return false
	}
	r, _ := utf8.decode_last_rune_in_string(s)
	return unicode.is_space(r)
}

// string_has_whitespace reports whether s has a Unicode whitespace rune.
string_has_whitespace :: proc(s: string) -> bool {
	for r in s {
		if unicode.is_space(r) {
			return true
		}
	}
	return false
}

// string_contains_fold reports whether substr is within s ignoring
// case-sensitivity. Both s and substr are interpreted as UTF-8 strings.
// Characters are equal under simple Unicode case-folding, which is a
// more general form of case-insensitivity.
string_contains_fold :: proc(s, substr: string) -> bool {
	if substr == "" {
		return true
	}
	n, m := len(s), len(substr)
	if n < m {
		return false
	}
	for i in 0..=n - m {
		if strings.equal_fold(s[i:i + m], substr) {
			return true
		}
	}
	return false
}

// unicode_to_1251_partial maps a Unicode code point to its Windows-1251 byte.
// Zero values denote characters that have no Windows-1251 representation.
unicode_to_1251_partial: [0x2122 + 1]byte

@(init)
init_unicode_to_1251_partial :: proc "contextless" () {
	unicode_to_1251_partial[0x00A0] = 160
	unicode_to_1251_partial[0x00A4] = 164
	unicode_to_1251_partial[0x00A6] = 166
	unicode_to_1251_partial[0x00A7] = 167
	unicode_to_1251_partial[0x00A9] = 169
	unicode_to_1251_partial[0x00AB] = 171
	unicode_to_1251_partial[0x00AC] = 172
	unicode_to_1251_partial[0x00AD] = 173
	unicode_to_1251_partial[0x00AE] = 174
	unicode_to_1251_partial[0x00B0] = 176
	unicode_to_1251_partial[0x00B1] = 177
	unicode_to_1251_partial[0x00B5] = 181
	unicode_to_1251_partial[0x00B6] = 182
	unicode_to_1251_partial[0x00B7] = 183
	unicode_to_1251_partial[0x00BB] = 187
	unicode_to_1251_partial[0x0401] = 168
	unicode_to_1251_partial[0x0402] = 128
	unicode_to_1251_partial[0x0403] = 129
	unicode_to_1251_partial[0x0404] = 170
	unicode_to_1251_partial[0x0405] = 189
	unicode_to_1251_partial[0x0406] = 178
	unicode_to_1251_partial[0x0407] = 175
	unicode_to_1251_partial[0x0408] = 163
	unicode_to_1251_partial[0x0409] = 138
	unicode_to_1251_partial[0x040A] = 140
	unicode_to_1251_partial[0x040B] = 142
	unicode_to_1251_partial[0x040C] = 141
	unicode_to_1251_partial[0x040E] = 161
	unicode_to_1251_partial[0x040F] = 143
	for i in 0..<32 {
		unicode_to_1251_partial[0x0410 + i] = 192 + u8(i)
		unicode_to_1251_partial[0x0430 + i] = 224 + u8(i)
	}
	unicode_to_1251_partial[0x0451] = 184
	unicode_to_1251_partial[0x0452] = 144
	unicode_to_1251_partial[0x0453] = 131
	unicode_to_1251_partial[0x0454] = 186
	unicode_to_1251_partial[0x0455] = 190
	unicode_to_1251_partial[0x0456] = 179
	unicode_to_1251_partial[0x0457] = 191
	unicode_to_1251_partial[0x0458] = 188
	unicode_to_1251_partial[0x0459] = 154
	unicode_to_1251_partial[0x045A] = 156
	unicode_to_1251_partial[0x045B] = 158
	unicode_to_1251_partial[0x045C] = 157
	unicode_to_1251_partial[0x045E] = 162
	unicode_to_1251_partial[0x045F] = 159
	unicode_to_1251_partial[0x0490] = 165
	unicode_to_1251_partial[0x0491] = 180
	unicode_to_1251_partial[0x2013] = 150
	unicode_to_1251_partial[0x2014] = 151
	unicode_to_1251_partial[0x2018] = 145
	unicode_to_1251_partial[0x2019] = 146
	unicode_to_1251_partial[0x201A] = 130
	unicode_to_1251_partial[0x201C] = 147
	unicode_to_1251_partial[0x201D] = 148
	unicode_to_1251_partial[0x201E] = 132
	unicode_to_1251_partial[0x2020] = 134
	unicode_to_1251_partial[0x2021] = 135
	unicode_to_1251_partial[0x2022] = 149
	unicode_to_1251_partial[0x2026] = 133
	unicode_to_1251_partial[0x2030] = 137
	unicode_to_1251_partial[0x2039] = 139
	unicode_to_1251_partial[0x203A] = 155
	unicode_to_1251_partial[0x20AC] = 136
	unicode_to_1251_partial[0x2116] = 185
	unicode_to_1251_partial[0x2122] = 153
}

// win_1251_to_unicode maps a Windows-1251 byte offset (byte - 128) to its
// Unicode code point.
win_1251_to_unicode := [128]u16{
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
	defer delete(b)

	for c in s {
		// Ignore invalid runes.
		if c < 0 {
			continue
		}

		// Fast path for ASCII.
		if c <= 127 {
			append(&b, u8(c))
			continue
		}

		// If greater than the maximum character in the table.
		if c >= rune(len(unicode_to_1251_partial)) {
			continue
		}

		// Look up the value in the table.
		if c1251 := unicode_to_1251_partial[c]; c1251 != 0 {
			append(&b, c1251)
		}
	}

	return slice.clone(b[:], allocator)
}

// win1251_to_string_soft returns the UTF-8 encoded string converted from
// NUL-terminated slice of bytes in Windows-1251 encoding. Invalid
// characters are ignored and not added to the result bytes.
// The returned string must be deleted with delete() by the caller.
win1251_to_string_soft :: proc(b: []byte, allocator := context.allocator) -> string {
	// Preallocate for UCS-2 (BMP characters).
	sb := strings.builder_make_len_cap(0, len(b) * 2, allocator)
	defer strings.builder_destroy(&sb)

	for c in b {
		if c == 0 { // NUL terminator
			break
		}
		if c < 128 {
			strings.write_byte(&sb, c) // ASCII
		} else if c == 152 {
			// Ignore non-existent codepoint in Windows-1251
		} else {
			strings.write_rune(&sb, rune(win_1251_to_unicode[c - 128])) // Look up in table
		}
	}

	return strings.clone(strings.to_string(sb), allocator)
}

// trim_string_to_rune_count returns s limited to at most max_runes.
// If the max_runes is less than or equal to zero, an empty string
// is returned. String does not have to be valid UTF-8.
// This function does not allocate.
trim_string_to_rune_count :: proc(s: string, max_runes: int) -> string {
	// Fast path: zero or negative rune count.
	if max_runes <= 0 {
		return ""
	}

	// Fast path: if length in runes is <= max_runes,
	// return original string.
	if utf8.rune_count_in_string(s) <= max_runes {
		return s
	}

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
	str := s

	// Remove leading and trailing whitespace.
	// No allocation, only slicing.
	str = strings.trim_space(str)

	// Check if this string has already the proper format.
	// If so, no point to build it - return immediately.
	if string_has_only_non_consecutive_ascii_spaces(str) {
		return str
	}

	sb := strings.builder_make_len_cap(0, len(str), allocator) // preallocate to the max possible length
	defer strings.builder_destroy(&sb)

	first := true
	rest := str
	for {
		part, ok := strings.fields_iterator(&rest)
		if !ok {
			break
		}
		if !first {
			strings.write_byte(&sb, ' ')
		}
		first = false
		strings.write_string(&sb, part)
	}

	return strings.clone(strings.to_string(sb), allocator)
}

// string_has_only_non_consecutive_ascii_spaces reports whether s contains only
// ASCII non-consecutive spaces (0x20). Returns false if any other whitespace
// (ASCII or non-ASCII) or consecutive spaces are present.
// Returns true if s does not have whitespace.
string_has_only_non_consecutive_ascii_spaces :: proc(s: string) -> bool {
	n := len(s)
	i := 0
	for i < n { // iterate by bytes to avoid UTF-8 decoding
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
			if c < utf8.RUNE_SELF { // ASCII non-space byte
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

	if max_bytes <= 0 {
		return "" // limit allows for only empty string
	}

	if len(str) <= max_bytes {
		return str // already within the limit
	}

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
is_ascii_control :: proc(c: $T) -> bool where intrinsics.type_is_integer(T) && (size_of(T) == 1 || size_of(T) == 4) {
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
	for {
		part, ok := strings.split_iterator(&rest, sep)
		if !ok {
			break
		}
		if n < len(parts) {
			parts[n] = part
		}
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
	for {
		part, ok := strings.split_iterator(&rest, sep)
		if !ok {
			break
		}
		if part_idx == i {
			return part, true
		}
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
	if string_has_prefix_fold(s, prefix) {
		return s[len(prefix):]
	}
	return s
}

// string_trim_suffix_fold returns s without the provided trailing suffix string
// If s doesn't end with suffix, s is returned unchanged.
// Strings are considered equal under simple Unicode case-folding, which is a
// more general form of case-insensitivity.
string_trim_suffix_fold :: proc(s, suffix: string) -> string {
	if string_has_suffix_fold(s, suffix) {
		return s[:len(s) - len(suffix)]
	}
	return s
}
