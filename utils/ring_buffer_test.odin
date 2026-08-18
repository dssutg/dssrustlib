package utils

import "core:testing"

@(test)
test_ring_buffer :: proc(t: ^testing.T) {
	buf: Ring_Buffer(i32)
	ring_buffer_init(&buf, 3)
	defer ring_buffer_destroy(&buf)

	for i in 0 ..< 3 {
		ring_buffer_append(&buf, i32(i))
	}
	testing.expect(t, ring_buffer_length(&buf) == 3, "length after filling")

	ring_buffer_append(&buf, 10)
	testing.expect(t, ring_buffer_length(&buf) == 3, "length stays full")
	testing.expect(t, buf.data[0] == 10, "oldest overwritten")
	testing.expect(t, buf.data[1] == 1, "rest preserved")
	testing.expect(t, ring_buffer_at(&buf, 0)^ == 1, "logical index 0")
	testing.expect(t, ring_buffer_at(&buf, 1)^ == 2, "logical index 1")
	testing.expect(t, ring_buffer_at(&buf, 2)^ == 10, "logical index 2")
	testing.expect(t, ring_buffer_raw_at(&buf, -1)^ == 2, "negative raw index wraps")
}
