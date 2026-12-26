// Small helpers mirroring `core:crypto` routines used by the RSA package.

/// compare_constant_time returns 1 if and only if a and b have equal length and equal bytes, 0 otherwise.
pub(crate) fn compare_constant_time(a: &[u8], b: &[u8]) -> i32 {
    let n = a.len();
    if n != b.len() {
        return 0;
    }
    let mut v: u8 = 0;
    let mut i: usize = 0;
    while i < n {
        v |= a[i] ^ b[i];
        i += 1;
    }
    // v == 0 iff equal; the subtraction underflows to set the sign bit.
    let eq = ((((v as u32).wrapping_sub(1)) >> 31) & 1) as i32;
    return eq;
}

/// zero_explicit overwrites a byte slice with zeroes.
pub(crate) fn zero_explicit_bytes(data: &mut [u8]) {
    let mut i: usize = 0;
    while i < data.len() {
        data[i] = 0;
        i += 1;
    }
    std::hint::black_box(data);
    return;
}

/// read_u64_be reads a big-endian u64 from the first eight bytes.
pub(crate) fn read_u64_be(data: &[u8]) -> u64 {
    let mut v: u64 = 0;
    let mut i: usize = 0;
    while i < 8 {
        v = (v << 8) | (data[i] as u64);
        i += 1;
    }
    return v;
}

/// read_u32_be reads a big-endian u32 from the first four bytes.
pub(crate) fn read_u32_be(data: &[u8]) -> u32 {
    let mut v: u32 = 0;
    let mut i: usize = 0;
    while i < 4 {
        v = (v << 8) | (data[i] as u32);
        i += 1;
    }
    return v;
}

/// write_u32_be writes a u32 big-endian into the first four bytes.
pub(crate) fn write_u32_be(dst: &mut [u8], v: u32) {
    dst[0] = ((v >> 24) & 0xff) as u8;
    dst[1] = ((v >> 16) & 0xff) as u8;
    dst[2] = ((v >> 8) & 0xff) as u8;
    dst[3] = (v & 0xff) as u8;
    return;
}

/// write_u64_be writes a u64 big-endian into the first eight bytes.
pub(crate) fn write_u64_be(dst: &mut [u8], v: u64) {
    dst[0] = ((v >> 56) & 0xff) as u8;
    dst[1] = ((v >> 48) & 0xff) as u8;
    dst[2] = ((v >> 40) & 0xff) as u8;
    dst[3] = ((v >> 32) & 0xff) as u8;
    dst[4] = ((v >> 24) & 0xff) as u8;
    dst[5] = ((v >> 16) & 0xff) as u8;
    dst[6] = ((v >> 8) & 0xff) as u8;
    dst[7] = (v & 0xff) as u8;
    return;
}
