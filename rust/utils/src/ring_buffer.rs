// Fixed-size circular buffer.
//
// Port of `utils/ring_buffer.odin`. The Odin `[dynamic]T` backing array is
// zero-initialized on `make` before use; in Rust the same is achieved by
// requiring `T: Default + Clone` and filling the `Vec` with the zero value.
// Odin's pointer-returning element accessors become `&mut T` borrows.

// Ring_Buffer is a fixed-size circular buffer backed by a contiguous array.
// When the buffer is full, new elements overwrite the oldest ones.
pub struct Ring_Buffer<T> {
    pub data: Vec<T>,
    pub head: usize,
    pub full: bool,
}

// ring_buffer_init initializes the ring buffer with the given capacity.
// The backing array is allocated with allocator; the caller must delete
// buffer.data when the buffer is no longer needed.
pub fn ring_buffer_init<T: Default + Clone>(buffer: &mut Ring_Buffer<T>, size: i64) {
    if size <= 0 {
        panic!("ring buffer size cannot be negative or zero");
    }
    buffer.data = vec![T::default(); size as usize];
}

// ring_buffer_destroy frees the backing array and resets the buffer to zero.
pub fn ring_buffer_destroy<T>(buffer: &mut Ring_Buffer<T>) {
    buffer.data = Vec::new(); // frees the backing array
    buffer.head = 0;
    buffer.full = false;
}

// ring_buffer_append appends element to the buffer, overwriting the oldest
// element when the buffer is full.
pub fn ring_buffer_append<T>(buffer: &mut Ring_Buffer<T>, element: T) {
    buffer.data[buffer.head] = element;
    buffer.head += 1;
    if buffer.head >= buffer.data.len() {
        buffer.head = 0;
        buffer.full = true;
    }
}

// ring_buffer_append_with_cleanup appends element to the buffer. When the
// buffer is full, cleanup is called with a pointer to the oldest element
// before it is overwritten.
pub fn ring_buffer_append_with_cleanup<T>(
    buffer: &mut Ring_Buffer<T>,
    element: T,
    cleanup: impl FnOnce(&mut T),
) {
    if buffer.full {
        cleanup(&mut buffer.data[buffer.head]);
    }
    ring_buffer_append(buffer, element);
}

// ring_buffer_length returns the number of elements currently stored in the buffer.
pub fn ring_buffer_length<T>(buffer: &Ring_Buffer<T>) -> usize {
    if buffer.full {
        buffer.data.len()
    } else {
        buffer.head
    }
}

// ring_buffer_raw_at returns a pointer to the element at the raw backing-array
// index. The index is taken modulo the buffer capacity.
pub fn ring_buffer_raw_at<T>(buffer: &mut Ring_Buffer<T>, index: i64) -> &mut T {
    // Odin `index %% len(buffer.data)` is the floored modulo.
    let idx = index.rem_euclid(buffer.data.len() as i64) as usize;
    &mut buffer.data[idx]
}

// ring_buffer_at returns a pointer to the logical element at the given index,
// where index 0 is the oldest element in the buffer.
pub fn ring_buffer_at<T>(buffer: &mut Ring_Buffer<T>, index: i64) -> &mut T {
    if buffer.full {
        // Odin `%` is the truncating remainder; the sum is non-negative.
        let idx = ((buffer.head as i64 + index) % buffer.data.len() as i64) as usize;
        &mut buffer.data[idx]
    } else {
        &mut buffer.data[index as usize]
    }
}
