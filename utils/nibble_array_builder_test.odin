package utils

import "core:fmt"
import "core:testing"

@(test)
test_write_nibble_be :: proc(t: ^testing.T) {
	buf: [4]byte

	b := make_nibble_array_builder(buf[:])
	write_nibble_be(&b, 0xAA)
	write_nibble_be(&b, 0xBB)
	write_nibble_be(&b, 0xCC)
	write_nibble_be(&b, 0xDD)

	want := [4]byte{0xab, 0xcd, 0x00, 0x00}

	testing.expect(t, buf == want, fmt.tprintf("buf: %v; want: %v", buf, want))
}

@(test)
test_write_nibble_le :: proc(t: ^testing.T) {
	buf: [4]byte

	b := make_nibble_array_builder(buf[:])
	write_nibble_le(&b, 0xAA)
	write_nibble_le(&b, 0xBB)
	write_nibble_le(&b, 0xCC)
	write_nibble_le(&b, 0xDD)

	want := [4]byte{0xba, 0xdc, 0x00, 0x00}

	testing.expect(t, buf == want, fmt.tprintf("buf: %v; want: %v", buf, want))
}
