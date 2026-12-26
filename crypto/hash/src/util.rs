//! Small little-endian load/store helpers shared by the hash procedures.

/// Reads a little-endian `u32` from the first four bytes of `buf`.
pub(crate) fn read_le_u32(buf: &[u8]) -> u32 {
    let bytes = [buf[0], buf[1], buf[2], buf[3]];
    return u32::from_le_bytes(bytes);
}

/// Reads a little-endian `u64` from the first eight bytes of `buf`.
pub(crate) fn read_le_u64(buf: &[u8]) -> u64 {
    let bytes = [
        buf[0], buf[1], buf[2], buf[3], buf[4], buf[5], buf[6], buf[7],
    ];
    return u64::from_le_bytes(bytes);
}

/// Writes a `u64` as eight little-endian bytes into the start of `dst`.
pub(crate) fn write_le_u64(dst: &mut [u8], value: u64) {
    let bytes = value.to_le_bytes();
    dst[..8].copy_from_slice(&bytes);
    return;
}
