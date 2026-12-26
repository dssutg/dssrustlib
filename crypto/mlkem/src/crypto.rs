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

// zero_explicit_u16 overwrites every u16 in buf with zero.
pub(crate) fn zero_explicit_u16(buf: &mut [u16]) {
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

// cmov_bytes copies src into dst if and only if ctrl is 1.
pub(crate) fn cmov_bytes(dst: &mut [u8], src: &[u8], ctrl: u8) {
    assert!(dst.len() == src.len(), "crypto: cmov length mismatch");
    let mask = 0u8.wrapping_sub(ctrl);
    let mut i = 0usize;
    while i < dst.len() {
        dst[i] ^= mask & (dst[i] ^ src[i]);
        i += 1;
    }
    return;
}

// csel_i16 returns a when ctrl is 0 and b when ctrl is 1, without branching.
pub(crate) fn csel_i16(a: i16, b: i16, ctrl: u16) -> i16 {
    let c = 0u16.wrapping_sub(ctrl);
    return a ^ ((c & ((a as u16) ^ (b as u16))) as i16);
}
