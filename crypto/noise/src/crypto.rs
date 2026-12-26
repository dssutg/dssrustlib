// Private crypto helpers shared by the inlined primitives: explicit zeroing, constant-time comparisons and the OS entropy source.

/// zero_explicit overwrites a byte buffer with zeros.
/// Safe portable Rust cannot promise the compiler keeps a dead zeroing store, so this performs an ordinary overwrite and passes the buffer through `black_box`.
pub(crate) fn zero_explicit(data: &mut [u8]) {
    let mut i = 0usize;
    while i < data.len() {
        data[i] = 0;
        i += 1;
    }
    std::hint::black_box(data);
    return;
}

/// compare_constant_time returns true if and only if `a` and `b` are equal, accumulating XOR differences without an early exit on content.
pub(crate) fn compare_constant_time(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut v = 0u8;
    let mut i = 0usize;
    while i < a.len() {
        v |= a[i] ^ b[i];
        i += 1;
    }
    let eq = ((v as u32).wrapping_sub(1) >> 31) & 1;
    return eq == 1;
}

/// is_zero_constant_time returns true if and only if every byte of `a` is zero, without an early exit on content.
pub(crate) fn is_zero_constant_time(a: &[u8]) -> bool {
    let mut v = 0u8;
    let mut i = 0usize;
    while i < a.len() {
        v |= a[i];
        i += 1;
    }
    let is_zero = ((v as u32).wrapping_sub(1) >> 31) & 1;
    return is_zero == 1;
}

/// rand_bytes fills `buf` from the operating system entropy source.
pub(crate) fn rand_bytes(buf: &mut [u8]) -> bool {
    use std::fs::File;
    use std::io::Read;

    if buf.is_empty() {
        return true;
    }
    let mut file = match File::open("/dev/urandom") {
        Ok(f) => f,
        Err(_) => {
            return false;
        }
    };
    let mut off = 0usize;
    while off < buf.len() {
        match file.read(&mut buf[off..]) {
            Ok(0) => {
                return false;
            }
            Ok(n) => {
                off += n;
            }
            Err(e) => {
                if e.kind() == std::io::ErrorKind::Interrupted {
                    continue;
                }
                return false;
            }
        }
    }
    return true;
}

/// put_u64be writes a big-endian u64 to eight bytes.
pub(crate) fn put_u64be(data: &mut [u8], v: u64) {
    let mut i = 0usize;
    while i < 8 {
        let shift = (7 - i) * 8;
        data[i] = (v >> shift) as u8;
        i += 1;
    }
    return;
}

/// put_u64le writes a little-endian u64 to eight bytes.
pub(crate) fn put_u64le(data: &mut [u8], v: u64) {
    let mut i = 0usize;
    while i < 8 {
        data[i] = (v >> (i * 8)) as u8;
        i += 1;
    }
    return;
}
