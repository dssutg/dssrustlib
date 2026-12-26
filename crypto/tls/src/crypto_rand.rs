//!

use std::io::Read;

/// rand_bytes fills `dst` with random bytes, returning false on RNG failure.
pub(crate) fn rand_bytes(dst: &mut [u8]) -> bool {
    let mut f = match std::fs::File::open("/dev/urandom") {
        Ok(v) => v,
        Err(_) => return false,
    };
    match f.read_exact(dst) {
        Ok(_) => return true,
        Err(_) => return false,
    }
}
