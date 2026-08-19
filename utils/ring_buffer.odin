package utils

import "base:runtime"

// Ring_Buffer is a fixed-size circular buffer backed by a contiguous array.
// When the buffer is full, new elements overwrite the oldest ones.
Ring_Buffer :: struct($T: typeid) {
	data: [dynamic]T,
	head: int,
	full: bool,
}

// ring_buffer_init initializes the ring buffer with the given capacity.
// The backing array is allocated with allocator; the caller must delete
// buffer.data when the buffer is no longer needed.
ring_buffer_init :: proc(buffer: ^Ring_Buffer($T), size: int, allocator := context.allocator) {
	if size <= 0 {
		panic("ring buffer size cannot be negative or zero")
	}
	buffer.data = make([dynamic]T, size, allocator)
}

// ring_buffer_destroy frees the backing array and resets the buffer to zero.
ring_buffer_destroy :: proc(buffer: ^Ring_Buffer($T)) {
	delete(buffer.data)
	buffer^ = {}
}

// ring_buffer_append appends element to the buffer, overwriting the oldest
// element when the buffer is full.
ring_buffer_append :: proc(buffer: ^Ring_Buffer($T), element: T) {
	buffer.data[buffer.head] = element
	buffer.head += 1
	if buffer.head >= len(buffer.data) {
		buffer.head = 0
		buffer.full = true
	}
}

// ring_buffer_append_with_cleanup appends element to the buffer. When the
// buffer is full, cleanup is called with a pointer to the oldest element
// before it is overwritten.
ring_buffer_append_with_cleanup :: proc(
	buffer: ^Ring_Buffer($T),
	element: T,
	cleanup: proc(old_element: ^T),
) {
	if buffer.full {
		cleanup(&buffer.data[buffer.head])
	}
	ring_buffer_append(buffer, element)
}

// ring_buffer_length returns the number of elements currently stored in the buffer.
ring_buffer_length :: proc(buffer: ^Ring_Buffer($T)) -> int {
	return buffer.full ? len(buffer.data) : buffer.head
}

// ring_buffer_raw_at returns a pointer to the element at the raw backing-array
// index. The index is taken modulo the buffer capacity.
ring_buffer_raw_at :: proc(buffer: ^Ring_Buffer($T), index: int) -> ^T {
	return &buffer.data[index %% len(buffer.data)]
}

// ring_buffer_at returns a pointer to the logical element at the given index,
// where index 0 is the oldest element in the buffer.
ring_buffer_at :: proc(buffer: ^Ring_Buffer($T), index: int) -> ^T {
	if buffer.full {
		return &buffer.data[(buffer.head + index) % len(buffer.data)]
	}
	return &buffer.data[index]
}
