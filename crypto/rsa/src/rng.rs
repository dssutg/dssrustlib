// System entropy source for the standalone crypto crates.

/// HAS_RAND_BYTES is true if and only if the system entropy source is available.
#[cfg(unix)]
pub(crate) const HAS_RAND_BYTES: bool = true;
/// HAS_RAND_BYTES is true if and only if the system entropy source is available.
#[cfg(not(unix))]
pub(crate) const HAS_RAND_BYTES: bool = false;

/// rand_bytes fills dst with bytes from the system entropy source.
#[cfg(unix)]
pub(crate) fn rand_bytes(dst: &mut [u8]) {
    use std::io::Read;

    let mut i: usize = 0;
    while i < dst.len() {
        dst[i] = 0;
        i += 1;
    }
    let file_res = std::fs::File::open("/dev/urandom");
    let mut file = match file_res {
        Ok(file) => file,
        Err(_) => panic!("crypto: system entropy source unavailable"),
    };
    let read_res = file.read_exact(dst);
    match read_res {
        Ok(_) => {}
        Err(_) => panic!("crypto: system entropy source read failed"),
    }
    return;
}

/// rand_bytes fills dst with bytes from the system entropy source.
#[cfg(not(unix))]
pub(crate) fn rand_bytes(_dst: &mut [u8]) {
    panic!("crypto: system entropy source unavailable");
}
