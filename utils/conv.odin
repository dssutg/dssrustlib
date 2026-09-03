package utils

import "core:strconv"
import "core:strings"

// bool_to_string converts boolean to its lowercase string representation.
bool_to_string :: proc(b: bool) -> string {return b ? "true" : "false"}

// string_to_bool converts common string representations to bool.
// Returns true for: "1", "t", "true", "y", "yes", "on" (case-insensitive).
// Any other value returns false.
string_to_bool :: proc(s: string) -> bool {
	switch len(s) {
	case 1:
		// "t", "y", or "1"
		switch s[0] {
		case 'T', 't', 'Y', 'y', '1':
			return true
		}
		return false
	case 2:
		// "on"
		return (s[0] == 'O' || s[0] == 'o') && (s[1] == 'N' || s[1] == 'n')
	case 3:
		// "yes"
		return(
			(s[0] == 'Y' || s[0] == 'y') &&
			(s[1] == 'E' || s[1] == 'e') &&
			(s[2] == 'S' || s[2] == 's') \
		)
	case 4:
		// "true"
		return(
			(s[0] == 'T' || s[0] == 't') &&
			(s[1] == 'R' || s[1] == 'r') &&
			(s[2] == 'U' || s[2] == 'u') &&
			(s[3] == 'E' || s[3] == 'e') \
		)
	case:
		return false
	}
}

// parse_decimal_uint8 is a type-safe wrapper around strconv.parse_u64_of_base
// with the bit-size range check.
parse_decimal_uint8 :: proc(s: string) -> (u8, bool) {
	x, ok := strconv.parse_u64_of_base(s, 10)
	if !ok || x > u64(max(u8)) {
		return 0, false
	}
	return u8(x), ok
}

// parse_decimal_int8 is a type-safe wrapper around strconv.parse_i64_of_base
// with the bit-size range check.
parse_decimal_int8 :: proc(s: string) -> (i8, bool) {
	x, ok := strconv.parse_i64_of_base(s, 10)
	if !ok || x < i64(min(i8)) || x > i64(max(i8)) {
		return 0, false
	}
	return i8(x), ok
}

// parse_decimal_uint16 is a type-safe wrapper around strconv.parse_u64_of_base
// with the bit-size range check.
parse_decimal_uint16 :: proc(s: string) -> (u16, bool) {
	x, ok := strconv.parse_u64_of_base(s, 10)
	if !ok || x > u64(max(u16)) {
		return 0, false
	}
	return u16(x), ok
}

// parse_decimal_int16 is a type-safe wrapper around strconv.parse_i64_of_base
// with the bit-size range check.
parse_decimal_int16 :: proc(s: string) -> (i16, bool) {
	x, ok := strconv.parse_i64_of_base(s, 10)
	if !ok || x < i64(min(i16)) || x > i64(max(i16)) {
		return 0, false
	}
	return i16(x), ok
}

// parse_decimal_uint32 is a type-safe wrapper around strconv.parse_u64_of_base
// with the bit-size range check.
parse_decimal_uint32 :: proc(s: string) -> (u32, bool) {
	x, ok := strconv.parse_u64_of_base(s, 10)
	if !ok || x > u64(max(u32)) {
		return 0, false
	}
	return u32(x), ok
}

// parse_decimal_int32 is a type-safe wrapper around strconv.parse_i64_of_base
// with the bit-size range check.
parse_decimal_int32 :: proc(s: string) -> (i32, bool) {
	x, ok := strconv.parse_i64_of_base(s, 10)
	if !ok || x < i64(min(i32)) || x > i64(max(i32)) {
		return 0, false
	}
	return i32(x), ok
}

// format_float32 is a type-safe wrapper around strconv.write_float
// with the 'f' format, shortest representation, and 32-bit size.
// The returned string is allocated with allocator, so the caller must delete it.
format_float32 :: proc(x: f32, allocator := context.allocator) -> string {
	buf: [40]byte
	return strings.clone(strconv.write_float(buf[:], f64(x), 'f', -1, 32), allocator)
}

// format_float64 is a type-safe wrapper around strconv.write_float
// with the 'f' format, shortest representation, and 64-bit size.
// The returned string is allocated with allocator, so the caller must delete it.
format_float64 :: proc(x: f64, allocator := context.allocator) -> string {
	buf: [40]byte
	return strings.clone(strconv.write_float(buf[:], x, 'f', -1, 64), allocator)
}

// format_hms_time returns the textual HH:MM:SS representation of the
// provided time in seconds.
// The returned string is allocated with allocator, so the caller must delete it.
format_hms_time :: proc(seconds: u64, allocator := context.allocator) -> string {
	// Buffer enough to hold the worst case when
	// seconds is 2^64-1, which is "5124095576030431:00:15".
	buf: [22]byte

	// Convert total seconds to hours (hh), minutes (mm), and seconds (ss).
	// Both mm and ss are always within 0..59 range, but hh maybe be larger.
	ss := seconds
	mm := ss / 60
	ss %= 60
	hh := mm / 60
	mm %= 60

	// Fast path for the two-digit hour.
	if hh <= 99 {
		buf[0] = byte(hh / 10) + '0'
		buf[1] = byte(hh % 10) + '0'
		buf[2] = ':'
		buf[3] = byte(mm / 10) + '0'
		buf[4] = byte(mm % 10) + '0'
		buf[5] = ':'
		buf[6] = byte(ss / 10) + '0'
		buf[7] = byte(ss % 10) + '0'
		return strings.clone(string(buf[:8]), allocator)
	}

	// Slower path for larger hours.
	// Build the string in reverse.
	i := len(buf)

	// Format MM:SS:.
	buf[i - 1] = byte(ss % 10) + '0'
	buf[i - 2] = byte(ss / 10) + '0'
	buf[i - 3] = ':'
	buf[i - 4] = byte(mm % 10) + '0'
	buf[i - 5] = byte(mm / 10) + '0'
	buf[i - 6] = ':'

	// Format HH.
	i -= 7
	for hh != 0 {
		buf[i] = byte(hh % 10) + '0'
		hh /= 10
		i -= 1
	}

	// i is behind the first hour digit in the string, so add 1 to it.
	return strings.clone(string(buf[i + 1:]), allocator)
}

// format_hm_time returns the textual HH:MM representation of the
// provided time in seconds.
// The returned string is allocated with allocator, so the caller must delete it.
format_hm_time :: proc(seconds: u64, allocator := context.allocator) -> string {
	// Buffer enough to hold the worst case when
	// seconds is 2^64-1, which is "5124095576030431:00".
	buf: [19]byte

	// Convert total seconds to hours (hh), minutes (mm), and seconds (ss).
	// Both mm and ss are always within 0..59 range, but hh maybe be larger.
	mm := seconds / 60
	hh := mm / 60
	mm %= 60

	// Fast path for the two-digit hour.
	if hh <= 99 {
		buf[0] = byte(hh / 10) + '0'
		buf[1] = byte(hh % 10) + '0'
		buf[2] = ':'
		buf[3] = byte(mm / 10) + '0'
		buf[4] = byte(mm % 10) + '0'
		return strings.clone(string(buf[:5]), allocator)
	}

	// Slower path for larger hours.
	// Build the string in reverse.
	i := len(buf)

	// Format MM:.
	buf[i - 1] = byte(mm % 10) + '0'
	buf[i - 2] = byte(mm / 10) + '0'
	buf[i - 3] = ':'

	// Format HH.
	i -= 4
	for hh != 0 {
		buf[i] = byte(hh % 10) + '0'
		hh /= 10
		i -= 1
	}

	// i is behind the first hour digit in the string, so add 1 to it.
	return strings.clone(string(buf[i + 1:]), allocator)
}

// format_ipv4_octets returns the string representation of an IP address
// provided as 4 octets. The format is a.b.c.d (e.g., 127.0.0.1).
// The returned string is allocated with allocator, so the caller must delete it.
format_ipv4_octets :: proc(a, b, c, d: byte, allocator := context.allocator) -> string {
	sb := strings.builder_make_len_cap(0, 15, allocator) // enough to hold xxx.xxx.xxx.xxx

	strings.write_uint(&sb, uint(a))
	strings.write_byte(&sb, '.')
	strings.write_uint(&sb, uint(b))
	strings.write_byte(&sb, '.')
	strings.write_uint(&sb, uint(c))
	strings.write_byte(&sb, '.')
	strings.write_uint(&sb, uint(d))

	return strings.to_string(sb)
}

// format_ipv4_octet_slice returns the string representation of an IP address
// provided as octets in the byte slice. The format is a.b.c.d (e.g., 127.0.0.1).
// The minimum slice length is assumed to be 4, or this function will panic.
// The returned string is allocated with allocator, so the caller must delete it.
format_ipv4_octet_slice :: proc(octets: []byte, allocator := context.allocator) -> string {
	sb := strings.builder_make_len_cap(0, 15, allocator) // enough to hold xxx.xxx.xxx.xxx

	strings.write_uint(&sb, uint(octets[0]))
	strings.write_byte(&sb, '.')
	strings.write_uint(&sb, uint(octets[1]))
	strings.write_byte(&sb, '.')
	strings.write_uint(&sb, uint(octets[2]))
	strings.write_byte(&sb, '.')
	strings.write_uint(&sb, uint(octets[3]))

	return strings.to_string(sb)
}
