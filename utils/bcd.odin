package utils

// string_to_bcd_slice_be converts the decimal digits in s into packed Binary
// Coded Digits (BCD) stored in arr that is assumed to have enough length. Each
// digit is encoded sequentially as a 4-bit BCD nibble in Big Endian order
// (first digit in the high nibble, second - low). Non-digits are ignored. The
// BCD stream is terminated by writing the low 4 bits of end as the final
// nibble. The terminator should be greater than 9.
string_to_bcd_slice_be :: proc(arr: []byte, s: string, end: byte = 0xa) {
	b := make_nibble_array_builder(arr)
	for c in s {
		if c >= '0' && c <= '9' {
			write_nibble_be(&b, byte(c) - '0')
		}
	}
	write_nibble_be(&b, end & 0xF) // terminate BCD
}

// string_to_bcd_slice_le converts the decimal digits in s into packed Binary
// Coded Digits (BCD) stored in arr that is assumed to have enough length. Each
// digit is encoded sequentially as a 4-bit BCD nibble in Little Endian order
// (first digit in the low nibble, second - high). Non-digits are ignored. The
// BCD stream is terminated by writing the low 4 bits of end as the final
// nibble. The terminator should be greater than 9.
string_to_bcd_slice_le :: proc(arr: []byte, s: string, end: byte = 0xa) {
	b := make_nibble_array_builder(arr)
	for c in s {
		if c >= '0' && c <= '9' {
			write_nibble_le(&b, byte(c) - '0')
		}
	}
	write_nibble_le(&b, end & 0xF) // terminate BCD
}

// bcd_to_string_be returns the string representation of the Binary Encoded
// Digit (BCD) byte stream. The function stops decoding once it encounters the
// first nibble that is greater than 9. The order of nibbles is Big Endian
// (first digit in the MSB nibble, second - LSB).
// The returned string is allocated with allocator, so the caller must delete it.
bcd_to_string_be :: proc(bcd: []byte, allocator := context.allocator) -> string {
	out := make([]byte, len(bcd) * 2, allocator = allocator)
	out_len := 0

	for d in bcd {
		high, low := d >> 4, d & 0xF

		// Decode high.
		if high > 9 do break
		out[out_len] = high + '0'
		out_len += 1

		// Decode low.
		if low > 9 do break
		out[out_len] = low + '0'
		out_len += 1
	}

	return string(out[:out_len])
}

// bcd_to_bytes_be converts the BCD byte stream to a slice of bytes, each
// representing a single digit. The function stops decoding once it encounters
// the first nibble that is greater than 9. The order of nibbles is Big Endian
// (first digit in the MSB nibble, second - LSB).
// The returned slice is allocated with allocator, so the caller must delete it.
bcd_to_bytes_be :: proc(bcd: []byte, allocator := context.allocator) -> []byte {
	out := make([dynamic]byte, len(bcd) * 2, allocator = allocator)
	out_len := 0

	for d in bcd {
		high, low := d >> 4, d & 0xF

		// Decode high.
		if high > 9 do break
		out[out_len] = high + '0'
		out_len += 1

		// Decode low.
		if low > 9 do break
		out[out_len] = low + '0'
		out_len += 1
	}

	return out[:out_len]
}

// bcd_to_string_le returns the string representation of the Binary Encoded
// Digit (BCD) byte stream. The function stops decoding once it encounters the
// first nibble that is greater than 9. The order of nibbles is Little Endian
// (first digit in the LSB nibble, second - MSB).
// The returned string is allocated with allocator, so the caller must delete it.
bcd_to_string_le :: proc(bcd: []byte, allocator := context.allocator) -> string {
	out := make([]byte, len(bcd) * 2, allocator = allocator)
	out_len := 0

	for d in bcd {
		low, high := d >> 4, d & 0xF

		// Decode high.
		if high > 9 do break
		out[out_len] = high + '0'
		out_len += 1

		// Decode low.
		if low > 9 do break
		out[out_len] = low + '0'
		out_len += 1
	}

	return string(out[:out_len])
}

// bcd_to_bytes_le converts the BCD byte stream to a slice of bytes, each
// representing a single digit. The function stops decoding once it encounters
// the first nibble that is greater than 9. The order of nibbles is Little
// Endian (first digit in the LSB nibble, second - MSB).
// The returned slice is allocated with allocator, so the caller must delete it.
bcd_to_bytes_le :: proc(bcd: []byte, allocator := context.allocator) -> []byte {
	out := make([]byte, len(bcd) * 2, allocator = allocator)
	out_len := 0

	for d in bcd {
		low, high := d >> 4, d & 0xF

		// Decode high.
		if high > 9 do break
		out[out_len] = high + '0'
		out_len += 1

		// Decode low.
		if low > 9 do break
		out[out_len] = low + '0'
		out_len += 1
	}

	return out[:out_len]
}
