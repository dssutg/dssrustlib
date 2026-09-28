package binobj

import "core:mem"

// Reader is a bounds-checked cursor over a byte slice. Every read in this
// package goes through it, so a truncated or hostile stream produces an
// `Unexpected_EOF_Error` instead of an out-of-bounds access.
Reader :: struct {
	// data is the whole buffer. It is borrowed, never copied.
	data:      []u8,
	// pos is the read cursor into data.
	pos:       int,
	// allocator is used for the temporaries that decoding needs, such as
	// length-checked scratch space. Result values are allocated with the
	// allocator the caller passed to the decode entry point instead.
	allocator: mem.Allocator,
}

// reader_init returns a Reader positioned at the start of data.
reader_init :: proc(data: []u8, allocator: mem.Allocator) -> Reader {
	return Reader{data = data, pos = 0, allocator = allocator}
}

// remaining returns how many unread bytes are left.
@(private)
remaining :: proc(r: ^Reader) -> int {
	return len(r.data) - r.pos
}

// eof reports whether the cursor is at or past the end of the buffer.
@(private)
eof :: proc(r: ^Reader) -> bool {
	return r.pos >= len(r.data)
}

// read_byte consumes a single byte.
@(private)
read_byte :: proc(r: ^Reader) -> (value: u8, err: Error) {
	if r.pos >= len(r.data) {
		return 0, Unexpected_EOF_Error{needed = 1, have = 0}
	}
	value = r.data[r.pos]
	r.pos += 1
	return value, nil
}

// Writer is an append-only byte buffer. It is the sink for every write in this
// package, and it owns the buffer it hands back to the caller.
Writer :: struct {
	// data is the accumulated output. It is appended to in place, so holding
	// on to a slice of it across writes is not safe.
	data:      [dynamic]u8,
	// allocator backs the buffer's growth.
	allocator: mem.Allocator,
}

// writer_init returns an empty Writer.
writer_init :: proc(allocator: mem.Allocator) -> Writer {
	return Writer{data = make([dynamic]u8, 0, 256), allocator = allocator}
}

// take_data hands the accumulated bytes to the caller and resets the Writer,
// so the returned slice is owned by the caller and the Writer can be reused.
@(private)
take_data :: proc(w: ^Writer) -> []u8 {
	out := w.data[:]
	w.data = make([dynamic]u8, 0, 256)
	return out
}

// destroy_writer releases the Writer's buffer without handing it to anyone.
@(private)
destroy_writer :: proc(w: ^Writer) {
	delete(w.data)
	w.data = nil
}

// writer_len returns the number of bytes written so far.
@(private)
writer_len :: proc(w: ^Writer) -> int {
	return len(w.data)
}
