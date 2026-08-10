package utils

import "core:slice"
import "core:strings"

// string_to_bcd_slice_be converts the decimal digits in s into packed Binary
// Coded Digits (BCD) stored in arr that is assumed to have enough length. Each
// digit is encoded sequentially as a 4-bit BCD nibble in Big Endian order
// (first digit in the high nibble, second - low). Non-digits are ignored. The
// BCD stream is terminated by writing the low 4 bits of end as the final
// nibble. The terminator should be greater than 9.
string_to_bcd_slice_be :: proc(arr: []byte, s: string, end: byte) {
	b := make_nibble_array_builder(arr)

	for i in 0..<len(s) {
		c := s[i]
		if c < '0' || c > '9' {
			continue // ignore non-digit
		}
		write_nibble_be(&b, c - '0')
	}
	write_nibble_be(&b, end & 0xF) // terminate BCD
}

// string_to_bcd_slice_le converts the decimal digits in s into packed Binary
// Coded Digits (BCD) stored in arr that is assumed to have enough length. Each
// digit is encoded sequentially as a 4-bit BCD nibble in Little Endian order
// (first digit in the low nibble, second - high). Non-digits are ignored. The
// BCD stream is terminated by writing the low 4 bits of end as the final
// nibble. The terminator should be greater than 9.
string_to_bcd_slice_le :: proc(arr: []byte, s: string, end: byte) {
	b := make_nibble_array_builder(arr)

	for i in 0..<len(s) {
		c := s[i]
		if c < '0' || c > '9' {
			continue // ignore non-digit
		}
		write_nibble_le(&b, c - '0')
	}
	write_nibble_le(&b, end & 0xF) // terminate BCD
}

// bcd_to_string_be returns the string representation of the Binary Encoded
// Digit (BCD) byte stream. The function stops decoding once it encounters the
// first nibble that is greater than 9. The order of nibbles is Big Endian
// (first digit in the MSB nibble, second - LSB).
// The returned string is allocated with allocator, so the caller must delete it.
bcd_to_string_be :: proc(bcd: []byte, allocator := context.allocator) -> string {
	b := strings.builder_make_len_cap(0, len(bcd) * 2, allocator)
	defer strings.builder_destroy(&b)

	for d in bcd {
		hi := d >> 4
		lo := d & 0xF
		if hi > 9 {
			break
		}
		strings.write_byte(&b, byte('0') + hi)
		if lo > 9 {
			break
		}
		strings.write_byte(&b, byte('0') + lo)
	}
	return strings.clone(strings.to_string(b), allocator)
}

// bcd_to_bytes_be converts the BCD byte stream to a slice of bytes, each
// representing a single digit. The function stops decoding once it encounters
// the first nibble that is greater than 9. The order of nibbles is Big Endian
// (first digit in the MSB nibble, second - LSB).
// The returned slice is allocated with allocator, so the caller must delete it.
bcd_to_bytes_be :: proc(bcd: []byte, allocator := context.allocator) -> []byte {
	b := make([dynamic]byte, 0, len(bcd) * 2, allocator)

	for d in bcd {
		hi := d >> 4
		lo := d & 0xF
		if hi > 9 {
			break
		}
		append(&b, hi)
		if lo > 9 {
			break
		}
		append(&b, lo)
	}
	res := slice.clone(b[:], allocator)
	delete(b)
	return res
}

// bcd_to_string_le returns the string representation of the Binary Encoded
// Digit (BCD) byte stream. The function stops decoding once it encounters the
// first nibble that is greater than 9. The order of nibbles is Little Endian
// (first digit in the LSB nibble, second - MSB).
// The returned string is allocated with allocator, so the caller must delete it.
bcd_to_string_le :: proc(bcd: []byte, allocator := context.allocator) -> string {
	b := strings.builder_make_len_cap(0, len(bcd) * 2, allocator)
	defer strings.builder_destroy(&b)

	for d in bcd {
		if d & 0xF > 9 {
			break
		}
		strings.write_byte(&b, byte('0') + (d & 0xF))
		if d >> 4 > 9 {
			break
		}
		strings.write_byte(&b, byte('0') + (d >> 4))
	}
	return strings.clone(strings.to_string(b), allocator)
}

// bcd_to_bytes_le converts the BCD byte stream to a slice of bytes, each
// representing a single digit. The function stops decoding once it encounters
// the first nibble that is greater than 9. The order of nibbles is Little
// Endian (first digit in the LSB nibble, second - MSB).
// The returned slice is allocated with allocator, so the caller must delete it.
bcd_to_bytes_le :: proc(bcd: []byte, allocator := context.allocator) -> []byte {
	b := make([dynamic]byte, 0, len(bcd) * 2, allocator)

	for d in bcd {
		if d & 0xF > 9 {
			break
		}
		append(&b, d & 0xF)
		if d >> 4 > 9 {
			break
		}
		append(&b, d >> 4)
	}
	res := slice.clone(b[:], allocator)
	delete(b)
	return res
}
