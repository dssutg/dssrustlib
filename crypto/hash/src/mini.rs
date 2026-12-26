//!

/// Single-byte Ginger hash 8.
pub fn ginger_hash8(x: u8) -> u8 {
    let mut h = x.wrapping_mul(251);
    h = h.wrapping_add(!(x << 3));
    h ^= x >> 1;
    h = h.wrapping_add(!(x << 7));
    h ^= x >> 6;
    h = h.wrapping_add(x << 2);
    return h;
}

/// Single-`u16` Ginger hash 16.
pub fn ginger_hash16(x: u16) -> u16 {
    let z = x.rotate_right(8);
    let mut h = z;
    h = h.wrapping_add(!(z << 5));
    h ^= z >> 2;
    h = h.wrapping_add(!(z << 13));
    h ^= z >> 10;
    h = h.wrapping_add(!(z << 4));
    h = (h << 10) | (h >> 10);
    return h;
}

/// Streams `data` through the 8-bit Ginger hash.
pub fn ginger8(data: &[u8]) -> u8 {
    let mut h = ginger_hash8(0);
    for i in 0..data.len() {
        h ^= ginger_hash8(data[i]);
    }
    return h;
}

/// Streams `data` through the 16-bit Ginger hash.
pub fn ginger16(data: &[u8]) -> u16 {
    let mut h = ginger_hash16(0);
    for i in 0..data.len() {
        h ^= ginger_hash16(data[i] as u16);
    }
    return h;
}
