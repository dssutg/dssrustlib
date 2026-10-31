// Packed 2-nibbles-per-byte writer.
//
// Port adaptation: the original's byte slice becomes the Rust `&'a mut [u8]`;
// the builder borrows the backing buffer for its lifetime, just like the
// original aliases it. `idx` is usize here (the same 64-bit width as the
// original's index type).

// Nibble_Array_Builder is a builder to conveniently construct an array of nibbles.
pub struct Nibble_Array_Builder<'a> {
    pub arr: &'a mut [u8], // underlying array
    pub idx: usize,        // current index in the array
    pub second: bool,      // whether the next nibble is second or first in the byte
}

// make_nibble_array_builder returns a properly initialized nibble array builder.
pub fn make_nibble_array_builder(arr: &mut [u8]) -> Nibble_Array_Builder<'_> {
    Nibble_Array_Builder {
        arr,
        idx: 0,
        second: false,
    }
}

// write_nibble_be appends a nibble to the array. The order is Big Endian, i.e.,
// the first nibble is in the most significant 4 bits of byte, the second is in
// the least significant ones.
pub fn write_nibble_be(b: &mut Nibble_Array_Builder, n: u8) {
    let nn = n & 0xF; // ensure valid range

    // First nibble in byte.
    if !b.second {
        b.arr[b.idx] = nn << 4;
        b.second = true;
        return;
    }
    // Second nibble in byte.
    b.arr[b.idx] |= nn;
    b.idx += 1; // advance to next byte
    b.second = false;
}

// write_nibble_le appends a nibble to the array. The order is Little Endian,
// i.e., the first nibble is in the least significant 4 bits of byte, the second
// is in the most significant ones.
pub fn write_nibble_le(b: &mut Nibble_Array_Builder, n: u8) {
    let nn = n & 0xF; // ensure valid range

    // First nibble in byte.
    if !b.second {
        b.arr[b.idx] = nn;
        b.second = true;
        return;
    }
    // Second nibble in byte.
    b.arr[b.idx] |= nn << 4;
    b.idx += 1; // advance to next byte
    b.second = false;
}
