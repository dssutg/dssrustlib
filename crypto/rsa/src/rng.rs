// System entropy source for the standalone crypto crates.

/// HAS_RAND_BYTES is true if and only if the system entropy source is available.
#[cfg(any(unix, windows))]
pub(crate) const HAS_RAND_BYTES: bool = true;
/// HAS_RAND_BYTES is true if and only if the system entropy source is available.
#[cfg(not(any(unix, windows)))]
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
#[cfg(windows)]
pub(crate) fn rand_bytes(dst: &mut [u8]) {
    const BCRYPT_USE_SYSTEM_PREFERRED_RNG: u32 = 0x0000_0002;

    #[link(name = "bcrypt")]
    extern "system" {
        fn BCryptGenRandom(
            h_algorithm: *mut std::ffi::c_void,
            pb_buffer: *mut u8,
            cb_buffer: u32,
            dw_flags: u32,
        ) -> i32;
    }

    let mut i: usize = 0;
    while i < dst.len() {
        dst[i] = 0;
        i += 1;
    }
    let mut offset = 0usize;
    while offset < dst.len() {
        let remaining = dst.len() - offset;
        let chunk = if remaining > u32::MAX as usize {
            u32::MAX
        } else {
            remaining as u32
        };
        let status = unsafe {
            BCryptGenRandom(
                std::ptr::null_mut(),
                dst[offset..].as_mut_ptr(),
                chunk,
                BCRYPT_USE_SYSTEM_PREFERRED_RNG,
            )
        };
        if status != 0 {
            panic!("crypto: system entropy source read failed");
        }
        offset += chunk as usize;
    }
    return;
}

/// rand_bytes fills dst with bytes from the system entropy source.
#[cfg(not(any(unix, windows)))]
pub(crate) fn rand_bytes(_dst: &mut [u8]) {
    panic!("crypto: system entropy source unavailable");
}
