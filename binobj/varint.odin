package binobj

import "base:runtime"
import "core:mem"

// MAX_VARINT_BYTES is the largest number of bytes a u64 varint can occupy.
// A correctly encoded u64 needs at most 10, so a longer run is malformed.
@(private)
MAX_VARINT_BYTES :: 10

// MAX_COUNT bounds any length read from the wire. A varint can encode a value
// far larger than an `int` can hold, so a length is rejected rather than
// truncated; the bound is checked against the bytes left in the stream as well.
MAX_COUNT :: 0x7FFF_FFFF

// put_uvarint appends the LEB128 encoding of value to the Writer.
@(private)
put_uvarint :: proc(w: ^Writer, value: u64) {
	rest := value
	for rest >= 0x80 {
		append(&w.data, u8(rest) | 0x80)
		rest >>= 7
	}
	append(&w.data, u8(rest))
}

// put_svarint appends the zig-zag then LEB128 encoding of value. Zig-zag
// maps small magnitudes onto small unsigned values, so small negative numbers
// stay short instead of costing a full 10 bytes.
@(private)
put_svarint :: proc(w: ^Writer, value: i64) {
	put_uvarint(w, u64(value << 1) ~ u64(value >> 63))
}

// put_bool appends a single byte, 1 for true and 0 for false.
@(private)
put_bool :: proc(w: ^Writer, value: bool) {
	append(&w.data, 1 if value else 0)
}

// uvarint_size returns how many bytes put_uvarint would append.
@(private)
uvarint_size :: proc(value: u64) -> int {
	size := 1
	rest := value
	for rest >= 0x80 {
		rest >>= 7
		size += 1
	}
	return size
}

// put_raw appends bytes verbatim. This compiler has no `append(s, ..)`, so the
// copy is explicit.
@(private)
put_raw :: proc(w: ^Writer, bytes: []u8) {
	for byte in bytes {
		append(&w.data, byte)
	}
}

// put_string appends value as a varint byte count followed by its bytes.
@(private)
put_string :: proc(w: ^Writer, value: string) {
	put_uvarint(w, u64(len(value)))
	put_raw(w, transmute([]u8)value)
}

// byte_swap reverses the byte order of an integer, which is how a `_be` Odin
// integer is normalized onto the always-little-endian wire.
@(private)
byte_swap :: proc(value: $T) -> T {
	size := size_of(T)
	raw := transmute([size]u8)value
	out: [size]u8
	for i in 0 ..< size {
		out[i] = raw[size - 1 - i]
	}
	return transmute(T)out
}

// to_wire_bytes writes an integer component in the wire byte order: the value
// arrives in host order, and is reversed only when the source type was `_be`.
@(private)
to_wire_bytes :: proc(w: ^Writer, value: $T, big_endian: bool) -> bool {
	raw := transmute([]u8)value
	if big_endian {
		raw = transmute([]u8)byte_swap(value)
	}
	put_raw(w, raw)
	return true
}

// bytes_equal reports whether two byte runs are equal. It is written out rather
// than taken from `core:bytes` so the package keeps its imports to `mem` and
// `fmt`.
@(private)
bytes_equal :: proc(a, b: []u8) -> bool {
	if len(a) != len(b) {
		return false
	}
	for index in 0 ..< len(a) {
		if a[index] != b[index] {
			return false
		}
	}
	return true
}

// clone_string copies a string into allocator, with the same reasoning as
// `clone_bytes`.
@(private)
clone_string :: proc(a: mem.Allocator, value: string) -> string {
	return string(clone_bytes(a, transmute([]u8)value))
}

// string_data returns the block a string owns. It is the counterpart of
// `clone_bytes` for freeing: a string is a `{data, len}` pair whose first word
// is the block `clone_bytes` allocated, so a caller that owns the string can
// release it with that block and the allocator it was cloned with.
@(private)
string_data :: proc(value: string) -> rawptr {
	// A procedure parameter is not addressable, so the header is read through a
	// local copy; only the pointer is taken, and it refers to the original.
	local := value
	raw := transmute(runtime.Raw_String)(local)
	return raw.data
}

// clone_bytes copies bytes into allocator. `mem` in this compiler has no
// `copy_bytes`, and the copy is required: the reader's buffer belongs to whoever
// called `unmarshal`, while the decoded value must survive on its own.
@(private)
clone_bytes :: proc(a: mem.Allocator, bytes: []u8) -> []u8 {
	if len(bytes) == 0 {
		return nil
	}
	out, alloc_err := mem.alloc_bytes(len(bytes), allocator = a)
	if alloc_err != nil {
		return nil
	}
	copy_slice(out, bytes)
	return out
}

// read_uvarint consumes a LEB128 varint from *r.
@(private)
read_uvarint :: proc(r: ^Reader) -> (value: u64, err: Error) {
	value = 0
	shift: u32 = 0

	for i in 0 ..< MAX_VARINT_BYTES {
		b, read_err := read_byte(r)
		if read_err != nil {
			return 0, read_err
		}
		// On the last legal byte only bit 63 can still be set, so anything
		// above 1 overflows u64.
		if i == MAX_VARINT_BYTES - 1 && b > 1 {
			return 0, Invalid_Format_Error.Invalid_Format
		}
		value |= u64(b & 0x7F) << shift
		if b & 0x80 == 0 {
			return value, nil
		}
		shift += 7
	}
	return 0, Invalid_Format_Error.Invalid_Format
}

// read_svarint consumes a zig-zag varint from *r.
@(private)
read_svarint :: proc(r: ^Reader) -> (value: i64, err: Error) {
	raw, raw_err := read_uvarint(r)
	if raw_err != nil {
		return 0, raw_err
	}
	// Reinterpret the low bits as signed, then shift the sign back down. This
	// is the exact inverse of put_svarint without relying on signed overflow.
	return i64(raw >> 1) ~ -i64(raw & 1), nil
}

// read_bool consumes a single presence byte.
@(private)
read_bool :: proc(r: ^Reader) -> (value: bool, err: Error) {
	b, read_err := read_byte(r)
	if read_err != nil {
		return false, read_err
	}
	return b != 0, nil
}

// read_raw consumes exactly n bytes and returns them as a subslice of the
// reader's buffer, valid only until the buffer is compacted. Callers that need
// the bytes to outlive the buffer must copy them.
@(private)
read_raw :: proc(r: ^Reader, n: int) -> (bytes: []u8, err: Error) {
	if n < 0 {
		return nil, Invalid_Format_Error.Invalid_Format
	}
	if r.pos + n > len(r.data) {
		return nil, Unexpected_EOF_Error{needed = n, have = len(r.data) - r.pos}
	}
	bytes = r.data[r.pos:r.pos + n]
	r.pos += n
	return bytes, nil
}

// read_string consumes a varint-prefixed string, copying it into a.
@(private)
read_string :: proc(r: ^Reader, a: mem.Allocator) -> (value: string, err: Error) {
	length, length_err := read_uvarint(r)
	if length_err != nil {
		return "", length_err
	}
	if length > u64(MAX_COUNT) {
		return "", Invalid_Format_Error.Invalid_Format
	}
	bytes, bytes_err := read_raw(r, int(length))
	if bytes_err != nil {
		return "", bytes_err
	}
	value = string(clone_bytes(a, bytes))
	return value, nil
}

// read_count consumes a varint length and validates it against the bytes left in
// the stream, which is what stops a corrupt length from provoking a huge
// allocation.
@(private)
read_count :: proc(r: ^Reader, elem_size: int) -> (count: int, err: Error) {
	raw, raw_err := read_uvarint(r)
	if raw_err != nil {
		return 0, raw_err
	}
	bytes_left := remaining(r)
	if elem_size > 0 && raw > u64(bytes_left / elem_size) {
		return 0, Unexpected_EOF_Error {
			needed = raw <= u64(MAX_COUNT) ? int(raw) : MAX_COUNT,
			have = bytes_left,
		}
	}
	if raw > u64(MAX_COUNT) {
		return 0, Invalid_Format_Error.Invalid_Format
	}
	return int(raw), nil
}
