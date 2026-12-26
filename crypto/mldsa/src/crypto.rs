use std::fs::File;
use std::io::Read;

// HAS_RAND_BYTES is true when the runtime provides a cryptographic entropy source.
pub(crate) const HAS_RAND_BYTES: bool = cfg!(unix);

// zero_explicit_bytes overwrites every byte of buf with zero.
pub(crate) fn zero_explicit_bytes(buf: &mut [u8]) {
    let mut i = 0usize;
    while i < buf.len() {
        buf[i] = 0;
        i += 1;
    }
    std::hint::black_box(buf);
    return;
}

// zero_explicit_u32 overwrites every u32 in buf with zero.
pub(crate) fn zero_explicit_u32(buf: &mut [u32]) {
    let mut i = 0usize;
    while i < buf.len() {
        buf[i] = 0;
        i += 1;
    }
    std::hint::black_box(buf);
    return;
}

// rand_bytes fills dst from the system entropy source and panics on failure.
pub(crate) fn rand_bytes(dst: &mut [u8]) {
    if !HAS_RAND_BYTES {
        panic!("crypto: entropy source unavailable");
    }
    zero_explicit_bytes(dst);

    let mut file = match File::open("/dev/urandom") {
        Ok(f) => f,
        Err(_) => panic!("crypto: unable to open entropy source"),
    };

    let mut off = 0usize;
    while off < dst.len() {
        let result = file.read(&mut dst[off..]);
        match result {
            Ok(0) => panic!("crypto: entropy source returned no bytes"),
            Ok(n) => off += n,
            Err(e) => {
                if e.kind() == std::io::ErrorKind::Interrupted {
                    // Retry an interrupted read.
                } else {
                    panic!("crypto: entropy source read failed");
                }
            }
        }
    }
    return;
}

// compare_constant_time returns true if and only if a and b are equal, in constant time for equal-length inputs.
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
