// Package binary_builder provides a growable byte buffer for serializing
// binary game resources — headers, strings, little-endian numbers, raw
// structs, booleans — and writing the result to a file. Every append/reserve
// proc returns the byte offset it wrote at, so a fixed-size header can be
// reserved first and patched in place afterwards with the copy_*_at procs.
// All offset-returning procs report the offset *before* the write (the
// builder's length at call time).
package binary_builder

import "base:intrinsics"
import "core:mem"
import "core:os"
import "core:slice"

// Binary_Builder is a growable byte buffer. The backing dynamic array stores
// the allocator it was made with, so `destroy` pairs correctly even for
// builders created with a non-default allocator (e.g. an arena).
Binary_Builder :: struct {
	data: [dynamic]byte,
}

// binary_builder_create returns an empty builder backed by the given
// allocator (defaults to `context.allocator`).
binary_builder_create :: proc(allocator := context.allocator) -> Binary_Builder {
	return Binary_Builder{data = make([dynamic]byte, allocator = allocator)}
}

// binary_builder_create_with_header returns a builder pre-loaded with the raw
// bytes of a struct header. `T` must be a struct so its size and byte layout
// are well-defined; use a `[packed]` definition or a documented fixed size if
// you rely on byte offsets into the header.
binary_builder_create_with_header :: proc(
	header: ^$T,
	allocator := context.allocator,
) -> Binary_Builder where intrinsics.type_is_struct(T) {
	b := binary_builder_create(allocator)
	binary_builder_append_struct(&b, header)
	return b
}

// binary_builder_destroy frees the backing buffer using the allocator the
// builder was created with, then zeroes `b`.
binary_builder_destroy :: proc(b: ^Binary_Builder) {
	// `[dynamic]` stores the allocator it was made with, so `delete` pairs
	// correctly by itself even when the caller used a non-default allocator
	// (e.g. pack_sprites builds these from a per-atlas arena).
	delete(b.data)
	b^ = {}
}

// binary_builder_clear truncates the builder to empty, keeping the backing
// buffer and its allocator so it can be reused without reallocating.
binary_builder_clear :: proc(b: ^Binary_Builder) {
	// Truncate to empty, keeping the backing buffer and its allocator so the
	// next build reuses the already-reserved capacity.
	resize(&b.data, 0)
}

// binary_builder_offset returns the current length of the buffer — the offset
// the next append will write at.
binary_builder_offset :: proc(b: ^Binary_Builder) -> int {
	return len(b.data)
}

// binary_builder_append_struct appends the raw bytes of a struct value.
binary_builder_append_struct :: proc(
	b: ^Binary_Builder,
	s: ^$T,
) where intrinsics.type_is_struct(T) {
	append(&b.data, ..mem.any_to_bytes(s^))
}

// binary_builder_append_string_with_nil appends a string plus a trailing NUL
// byte and returns the offset the string started at. Prefer this for
// fixed-size, C-string-style fields.
binary_builder_append_string_with_nil :: proc(b: ^Binary_Builder, s: string) -> int {
	offset := len(b.data)
	append(&b.data, s)
	append(&b.data, 0)
	return offset
}

// binary_builder_append_string appends a string with no terminator and returns
// the offset it started at.
binary_builder_append_string :: proc(b: ^Binary_Builder, s: string) -> int {
	offset := len(b.data)
	append(&b.data, s)
	return offset
}

// binary_builder_append_cstring appends a cstring's bytes, stopping at its NUL
// terminator (no terminator is emitted), and returns the offset it started at.
binary_builder_append_cstring :: proc(b: ^Binary_Builder, s: cstring) -> int {
	return binary_builder_append_string(b, string(s))
}

// binary_builder_append_cstring_with_nil appends a cstring's bytes, stopping
// at its NUL terminator, plus a trailing NUL byte, and returns the offset it
// started at.
binary_builder_append_cstring_with_nil :: proc(b: ^Binary_Builder, s: cstring) -> int {
	return binary_builder_append_string_with_nil(b, string(s))
}

// binary_builder_append_bytes appends a raw byte buffer and returns the offset
// it started at.
binary_builder_append_bytes :: proc(b: ^Binary_Builder, bytes: []byte) -> int {
	offset := len(b.data)
	append(&b.data, ..bytes)
	return offset
}

// binary_builder_append_slice appends the raw bytes of a slice of any element
// type (the append-side mirror of `reserve_slice`) and returns the offset it
// started at.
binary_builder_append_slice :: proc(b: ^Binary_Builder, s: $E/[]$T) -> int {
	offset := len(b.data)
	append(&b.data, ..slice.to_bytes(s))
	return offset
}

// binary_builder_append_u64le appends an 8-byte little-endian value and
// returns its offset. Take a `u64le` (not `u64`) so the bytes are little-endian
// regardless of host endianness.
binary_builder_append_u64le :: proc(b: ^Binary_Builder, x: u64le) -> int {
	offset := len(b.data)
	raw_bytes := transmute([8]byte)x
	append(&b.data, ..raw_bytes[:])
	return offset
}

// binary_builder_append_u32le appends a 4-byte little-endian value and returns
// its offset. Take a `u32le` (not `u32`) so the bytes are little-endian
// regardless of host endianness.
binary_builder_append_u32le :: proc(b: ^Binary_Builder, x: u32le) -> int {
	offset := len(b.data)
	raw_bytes := transmute([4]byte)x
	append(&b.data, ..raw_bytes[:])
	return offset
}

// binary_builder_append_u8 appends a single byte and returns its offset.
binary_builder_append_u8 :: proc(b: ^Binary_Builder, x: u8) -> int {
	offset := len(b.data)
	append(&b.data, x)
	return offset
}

// binary_builder_append_i8 appends a single signed byte and returns its offset.
binary_builder_append_i8 :: proc(b: ^Binary_Builder, x: i8) -> int {
	offset := len(b.data)
	append(&b.data, u8(x))
	return offset
}

// binary_builder_append_u16le appends a 2-byte little-endian value and returns
// its offset. Take a `u16le` so the bytes are little-endian regardless of host
// endianness.
binary_builder_append_u16le :: proc(b: ^Binary_Builder, x: u16le) -> int {
	offset := len(b.data)
	raw_bytes := transmute([2]byte)x
	append(&b.data, ..raw_bytes[:])
	return offset
}

// binary_builder_append_i16le appends a signed 2-byte little-endian value and
// returns its offset. Take an `i16le` so the bytes are little-endian
// regardless of host endianness.
binary_builder_append_i16le :: proc(b: ^Binary_Builder, x: i16le) -> int {
	offset := len(b.data)
	raw_bytes := transmute([2]byte)x
	append(&b.data, ..raw_bytes[:])
	return offset
}

// binary_builder_append_i32le appends a signed 4-byte little-endian value and
// returns its offset. Take an `i32le` so the bytes are little-endian
// regardless of host endianness.
binary_builder_append_i32le :: proc(b: ^Binary_Builder, x: i32le) -> int {
	offset := len(b.data)
	raw_bytes := transmute([4]byte)x
	append(&b.data, ..raw_bytes[:])
	return offset
}

// binary_builder_append_i64le appends a signed 8-byte little-endian value and
// returns its offset. Take an `i64le` so the bytes are little-endian
// regardless of host endianness.
binary_builder_append_i64le :: proc(b: ^Binary_Builder, x: i64le) -> int {
	offset := len(b.data)
	raw_bytes := transmute([8]byte)x
	append(&b.data, ..raw_bytes[:])
	return offset
}

// binary_builder_append_f32le appends a 4-byte little-endian IEEE-754 float
// and returns its offset. Take an `f32le` so the bytes are little-endian
// regardless of host endianness.
binary_builder_append_f32le :: proc(b: ^Binary_Builder, x: f32le) -> int {
	offset := len(b.data)
	raw_bytes := transmute([4]byte)x
	append(&b.data, ..raw_bytes[:])
	return offset
}

// binary_builder_append_f64le appends an 8-byte little-endian IEEE-754 float
// and returns its offset. Take an `f64le` so the bytes are little-endian
// regardless of host endianness.
binary_builder_append_f64le :: proc(b: ^Binary_Builder, x: f64le) -> int {
	offset := len(b.data)
	raw_bytes := transmute([8]byte)x
	append(&b.data, ..raw_bytes[:])
	return offset
}

// binary_builder_append_bool appends a bool as a single byte (1 for true, 0
// for false) and returns its offset.
binary_builder_append_bool :: proc(b: ^Binary_Builder, x: bool) -> int {
	offset := len(b.data)
	append(&b.data, x ? u8(1) : u8(0))
	return offset
}

// binary_builder_copy_slice_at overwrites the buffer in place at `offset` with
// the raw bytes of a slice. It uses `copy`, so it truncates silently if
// `offset + len(s)` exceeds the current length — reserve enough room first.
binary_builder_copy_slice_at :: proc(b: ^Binary_Builder, s: $E/[]$T, offset: int) {
	copy(b.data[offset:], slice.to_bytes(s))
}

// binary_builder_copy_string_at is `copy_slice_at` for strings: overwrites the
// buffer in place at `offset`, truncating silently if the string overflows —
// reserve enough room first.
binary_builder_copy_string_at :: proc(b: ^Binary_Builder, s: string, offset: int) {
	copy(b.data[offset:], s)
}

// binary_builder_copy_cstring_at is `copy_string_at` for cstrings: overwrites
// the buffer in place at `offset` with the cstring's bytes up to (not
// including) its NUL terminator, truncating silently if it overflows — reserve
// enough room first.
binary_builder_copy_cstring_at :: proc(b: ^Binary_Builder, s: cstring, offset: int) {
	binary_builder_copy_string_at(b, string(s), offset)
}

// binary_builder_reserve_bytes grows the buffer by `byte_count` zeroed bytes
// and returns the offset of the reserved region.
binary_builder_reserve_bytes :: proc(b: ^Binary_Builder, byte_count: int) -> int {
	offset := len(b.data)
	resize(&b.data, len(b.data) + byte_count)
	return offset
}

// binary_builder_reserve_slice grows the buffer by the byte length of a slice
// (zeroed) and returns the offset of the reserved region — the reserve-side
// mirror of `append_slice`.
binary_builder_reserve_slice :: proc(b: ^Binary_Builder, s: $E/[]$T) -> int {
	offset := len(b.data)
	resize(&b.data, len(b.data) + len(slice.to_bytes(s)))
	return offset
}

// binary_builder_write_to_file writes the buffer's contents to `filename`
// with the given permissions (default: read-all plus user-write).
binary_builder_write_to_file :: proc(
	b: ^Binary_Builder,
	filename: string,
	perm := os.Permissions_Read_All + {.Write_User},
) -> os.Error {
	return os.write_entire_file(filename, b.data[:])
}