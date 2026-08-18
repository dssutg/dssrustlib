package utils

import "base:intrinsics"

// is_hex_digit reports whether c is a hexadecimal digit: 0-9, a-f, A-F.
is_hex_digit :: proc(
	c: $T,
) -> bool where intrinsics.type_is_integer(T) &&
	(size_of(T) == 1 || size_of(T) == 4) {
	return (c >= '0' && c <= '9') || (c >= 'a' && c <= 'f') || (c >= 'A' && c <= 'F')
}

// is_upper_hex_digit reports whether c is an uppercase hexadecimal digit: 0-9, A-F.
is_upper_hex_digit :: proc(
	c: $T,
) -> bool where intrinsics.type_is_integer(T) &&
	(size_of(T) == 1 || size_of(T) == 4) {
	return (c >= '0' && c <= '9') || (c >= 'A' && c <= 'F')
}

// is_lower_hex_digit reports whether c is a lowercase hexadecimal digit: 0-9, a-f.
is_lower_hex_digit :: proc(
	c: $T,
) -> bool where intrinsics.type_is_integer(T) &&
	(size_of(T) == 1 || size_of(T) == 4) {
	return (c >= '0' && c <= '9') || (c >= 'a' && c <= 'f')
}
