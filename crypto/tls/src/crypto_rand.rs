//!

/// rand_bytes fills `dst` with random bytes, returning false on RNG failure.
#[cfg(unix)]
pub(crate) fn rand_bytes(dst: &mut [u8]) -> bool {
    use std::io::Read;

    let mut f = match std::fs::File::open("/dev/urandom") {
        Ok(v) => v,
        Err(_) => return false,
    };
    match f.read_exact(dst) {
        Ok(_) => return true,
        Err(_) => return false,
    }
}

/// rand_bytes fills `dst` with random bytes, returning false on RNG failure.
#[cfg(windows)]
pub(crate) fn rand_bytes(dst: &mut [u8]) -> bool {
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
            return false;
        }
        offset += chunk as usize;
    }
    return true;
}

/// rand_bytes fills `dst` with random bytes, returning false on RNG failure.
#[cfg(not(any(unix, windows)))]
pub(crate) fn rand_bytes(_dst: &mut [u8]) -> bool {
    return false;
}
