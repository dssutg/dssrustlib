package utils

// Nibble_Array_Builder is a builder to conveniently construct an array of nibbles.
Nibble_Array_Builder :: struct {
	arr:    []byte, // underlying array
	idx:    int,    // current index in the array
	second: bool,   // whether the next nibble is second or first in the byte
}

// make_nibble_array_builder returns a properly initialized nibble array builder.
make_nibble_array_builder :: proc(arr: []byte) -> Nibble_Array_Builder {
	return Nibble_Array_Builder{arr = arr}
}

// write_nibble_be appends a nibble to the array. The order is Big Endian, i.e.,
// the first nibble is in the most significant 4 bits of byte, the second is in
// the least significant ones.
write_nibble_be :: proc(b: ^Nibble_Array_Builder, n: byte) {
	nn := n & 0xF // ensure valid range

	// First nibble in byte.
	if !b.second {
		b.arr[b.idx] = nn << 4
		b.second = true
		return
	}
	// Second nibble in byte.
	b.arr[b.idx] |= nn
	b.idx += 1 // advance to next byte
	b.second = false
}

// write_nibble_le appends a nibble to the array. The order is Little Endian,
// i.e., the first nibble is in the least significant 4 bits of byte, the second
// is in the most significant ones.
write_nibble_le :: proc(b: ^Nibble_Array_Builder, n: byte) {
	nn := n & 0xF // ensure valid range

	// First nibble in byte.
	if !b.second {
		b.arr[b.idx] = nn
		b.second = true
		return
	}
	// Second nibble in byte.
	b.arr[b.idx] |= nn << 4
	b.idx += 1 // advance to next byte
	b.second = false
}
