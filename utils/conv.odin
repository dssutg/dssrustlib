package utils

import "base:intrinsics"
import "core:fmt"
import "core:strconv"
import "core:strings"

// bool_to_string converts boolean to its lowercase string representation.
bool_to_string :: proc(b: bool) -> string {
	if b {
		return "true"
	}
	return "false"
}

// string_to_bool converts common string representations to bool.
// Returns true for: "1", "t", "true", "y", "yes", "on" (case-insensitive).
// Any other value returns false.
string_to_bool :: proc(s: string) -> bool {
	switch len(s) {
	case 1: // "t", "y", or "1"
		switch s[0] {
		case 'T', 't', 'Y', 'y', '1':
			return true
		case:
			return false
		}
	case 2: // "on"
		return (s[0] == 'O' || s[0] == 'o') && (s[1] == 'N' || s[1] == 'n')
	case 3: // "yes"
		return (s[0] == 'Y' || s[0] == 'y') &&
			(s[1] == 'E' || s[1] == 'e') &&
			(s[2] == 'S' || s[2] == 's')
	case 4: // "true"
		return (s[0] == 'T' || s[0] == 't') && (s[1] == 'R' || s[1] == 'r') &&
			(s[2] == 'U' || s[2] == 'u') && (s[3] == 'E' || s[3] == 'e')
	case:
		return false
	}
}

// itoa converts any integer type to its base-10 string representation.
// The returned string is allocated with allocator, so the caller must delete it.
itoa :: proc(v: $T, allocator := context.allocator) -> string where intrinsics.type_is_integer(T) {
	buf: [40]byte
	when intrinsics.type_is_unsigned(T) {
		return strings.clone(strconv.write_uint(buf[:], u64(v), 10), allocator)
	} else {
		return strings.clone(strconv.write_int(buf[:], i64(v), 10), allocator)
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

// parse_decimal_uint64 is a type-safe wrapper around strconv.parse_u64_of_base.
parse_decimal_uint64 :: proc(s: string) -> (u64, bool) {
	return strconv.parse_u64_of_base(s, 10)
}

// parse_decimal_int64 is a type-safe wrapper around strconv.parse_i64_of_base.
parse_decimal_int64 :: proc(s: string) -> (i64, bool) {
	return strconv.parse_i64_of_base(s, 10)
}

// parse_float32 is a type-safe wrapper around strconv.parse_f32.
parse_float32 :: proc(s: string) -> (f32, bool) {
	return strconv.parse_f32(s)
}

// parse_float64 is a type-safe wrapper around strconv.parse_f64.
parse_float64 :: proc(s: string) -> (f64, bool) {
	return strconv.parse_f64(s)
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

// byte_to_bool returns the boolean representation of the provided byte value.
byte_to_bool :: proc(b: byte) -> bool {
	return b != 0
}

// bool_to_byte returns the byte representation of the provided boolean value.
bool_to_byte :: proc(b: bool) -> byte {
	if b {
		return 1
	}
	return 0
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
	defer strings.builder_destroy(&sb)

	builder_write_uint(&sb, u64(a), 10)
	strings.write_byte(&sb, '.')
	builder_write_uint(&sb, u64(b), 10)
	strings.write_byte(&sb, '.')
	builder_write_uint(&sb, u64(c), 10)
	strings.write_byte(&sb, '.')
	builder_write_uint(&sb, u64(d), 10)

	return strings.clone(strings.to_string(sb), allocator)
}

// format_ipv4_octet_slice returns the string representation of an IP address
// provided as octets in the byte slice. The format is a.b.c.d (e.g., 127.0.0.1).
// The minimum slice length is assumed to be 4, or this function will panic.
// The returned string is allocated with allocator, so the caller must delete it.
format_ipv4_octet_slice :: proc(octets: []byte, allocator := context.allocator) -> string {
	sb := strings.builder_make_len_cap(0, 15, allocator) // enough to hold xxx.xxx.xxx.xxx
	defer strings.builder_destroy(&sb)

	builder_write_uint(&sb, u64(octets[0]), 10)
	strings.write_byte(&sb, '.')
	builder_write_uint(&sb, u64(octets[1]), 10)
	strings.write_byte(&sb, '.')
	builder_write_uint(&sb, u64(octets[2]), 10)
	strings.write_byte(&sb, '.')
	builder_write_uint(&sb, u64(octets[3]), 10)

	return strings.clone(strings.to_string(sb), allocator)
}

// to_string converts v to string as defined by fmt.tprint.
// The returned string is allocated with allocator, so the caller must delete it.
to_string :: proc(v: $T, allocator := context.allocator) -> string {
	return strings.clone(fmt.tprint(v), allocator)
}

// builder_write_uint writes the base representation of u into the builder.
builder_write_uint :: proc(b: ^strings.Builder, u: u64, base: int) {
	buf: [40]byte
	strings.write_string(b, strconv.write_uint(buf[:], u, base))
}

// builder_write_int writes the base representation of i into the builder.
builder_write_int :: proc(b: ^strings.Builder, i: i64, base: int) {
	buf: [40]byte
	strings.write_string(b, strconv.write_int(buf[:], i, base))
}
