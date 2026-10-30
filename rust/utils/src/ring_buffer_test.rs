// Rust port of utils/ring_buffer_test.odin: 1 test with the same name, inputs,
// and expected values as the Odin original. Odin `defer
// ring_buffer_destroy(&buf)` allocator-tracking is not portable to Rust
// (ownership frees deterministically) and is dropped; the destroy call itself
// is kept to mirror the deferred statement.

use crate::ring_buffer::{
    ring_buffer_append, ring_buffer_at, ring_buffer_destroy, ring_buffer_init, ring_buffer_length,
    ring_buffer_raw_at, Ring_Buffer,
};

#[test]
fn test_ring_buffer() {
    let mut buf: Ring_Buffer<i32> = Ring_Buffer {
        data: Vec::new(),
        head: 0,
        full: false,
    };
    ring_buffer_init(&mut buf, 3);

    for i in 0..3i32 {
        ring_buffer_append(&mut buf, i);
    }
    assert!(ring_buffer_length(&buf) == 3, "length after filling");

    ring_buffer_append(&mut buf, 10);
    assert!(ring_buffer_length(&buf) == 3, "length stays full");
    assert!(buf.data[0] == 10, "oldest overwritten");
    assert!(buf.data[1] == 1, "rest preserved");
    assert!(*ring_buffer_at(&mut buf, 0) == 1, "logical index 0");
    assert!(*ring_buffer_at(&mut buf, 1) == 2, "logical index 1");
    assert!(*ring_buffer_at(&mut buf, 2) == 10, "logical index 2");
    assert!(
        *ring_buffer_raw_at(&mut buf, -1) == 2,
        "negative raw index wraps"
    );

    ring_buffer_destroy(&mut buf);
}
