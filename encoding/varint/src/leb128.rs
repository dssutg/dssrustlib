//! LEB128 encoder and decoder bodies.

/// The largest LEB128 encoding this implementation accepts or produces.
/// 18 * 7 bits = 126, leaving the possible 19th byte at most `0b0000_0011` for unsigned values; varints longer than this are treated as corrupted input.
pub const LEB128_MAX_BYTES: usize = 19;

/// The result code returned by the LEB128 routines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The value was decoded or encoded successfully.
    None,
    /// The input ended before the varint terminated, or the destination buffer was too small.
    Buffer_Too_Small,
    /// The varint was longer than [`LEB128_MAX_BYTES`] or its value did not fit the requested integer width.
    Value_Too_Large,
}

/// Decodes a slice of bytes encoding an unsigned LEB128 integer into its value, the number of bytes used, and an error code.
/// Bytes after the varint are ignored. An empty slice, or one that ends before the varint does, returns `(0, 0, Error::Buffer_Too_Small)`. A varint longer than [`LEB128_MAX_BYTES`], or a value that does not fit a `u128`, returns `(0, 0, Error::Value_Too_Large)`.
pub fn decode_uleb128_buffer(buf: &[u8]) -> (u128, usize, Error) {
    if buf.is_empty() {
        return (0, 0, Error::Buffer_Too_Small);
    }

    let mut val: u128 = 0;
    let mut size: usize = 0;
    let mut err: Error = Error::Buffer_Too_Small;
    let mut i: usize = 0;
    while i < buf.len() {
        let byte = buf[i];
        let result = decode_uleb128_byte(byte, size, val);
        val = result.0;
        size = result.1;
        err = result.2;
        if err != Error::Buffer_Too_Small {
            return (val, size, err);
        }
        i += 1;
    }

    if err == Error::Buffer_Too_Small {
        val = 0;
        size = 0;
    }
    return (val, size, err);
}

/// Decodes an unsigned LEB128 integer one byte at a time.
/// Pass `offset` and `accumulator` as 0 for the first byte, then the `size` and `val` returned for the previous one. Returns `Error::None` when the value is decoded and `Error::Buffer_Too_Small` while more bytes are needed. A value that does not fit a `u128`, or a varint longer than [`LEB128_MAX_BYTES`], returns `(0, 0, Error::Value_Too_Large)`.
pub fn decode_uleb128_byte(input: u8, offset: usize, accumulator: u128) -> (u128, usize, Error) {
    let size = offset + 1;

    // 18 * 7 bits = 126, which means a possible 19th byte may at most be 0b0000_0011.
    if size > LEB128_MAX_BYTES || (size == LEB128_MAX_BYTES && input > 0b0000_0011) {
        return (0, 0, Error::Value_Too_Large);
    }

    let shift = offset * 7;
    let val = accumulator | (((input & 0x7f) as u128) << shift);

    if input < 128 {
        return (val, size, Error::None);
    }

    // If the buffer runs out before the number ends, return an error.
    return (val, size, Error::Buffer_Too_Small);
}

/// Decodes a slice of bytes encoding a signed LEB128 integer into its value, the number of bytes used, and an error code.
/// Bytes after the varint are ignored. An empty slice, or one that ends before the varint does, returns `(0, 0, Error::Buffer_Too_Small)`. A varint longer than [`LEB128_MAX_BYTES`], or a value that does not fit an `i128`, returns `(0, 0, Error::Value_Too_Large)`.
pub fn decode_ileb128_buffer(buf: &[u8]) -> (i128, usize, Error) {
    if buf.is_empty() {
        return (0, 0, Error::Buffer_Too_Small);
    }

    let mut val: i128 = 0;
    let mut size: usize = 0;
    let mut err: Error = Error::Buffer_Too_Small;
    let mut i: usize = 0;
    while i < buf.len() {
        let byte = buf[i];
        let result = decode_ileb128_byte(byte, size, val);
        val = result.0;
        size = result.1;
        err = result.2;
        if err != Error::Buffer_Too_Small {
            return (val, size, err);
        }
        i += 1;
    }

    if err == Error::Buffer_Too_Small {
        val = 0;
        size = 0;
    }
    return (val, size, err);
}

/// Decodes a signed LEB128 integer one byte at a time.
/// Pass `offset` and `accumulator` as 0 for the first byte, then the `size` and `val` returned for the previous one. Returns `Error::None` when the value is decoded and `Error::Buffer_Too_Small` while more bytes are needed. A value that does not fit an `i128`, or a varint longer than [`LEB128_MAX_BYTES`], returns `(0, 0, Error::Value_Too_Large)`.
pub fn decode_ileb128_byte(input: u8, offset: usize, accumulator: i128) -> (i128, usize, Error) {
    let size = offset + 1;
    let shift = offset * 7;

    // 18 * 7 bits = 126, so the 19th byte holds bits 126 to 132. Bits 127 to 132 must all equal the sign, which leaves 0x00, 0x01, 0x7e and 0x7f.
    if size > LEB128_MAX_BYTES
        || (size == LEB128_MAX_BYTES
            && input != 0x00
            && input != 0x01
            && input != 0x7e
            && input != 0x7f)
    {
        return (0, 0, Error::Value_Too_Large);
    }

    let mut val = accumulator | (((input & 0x7f) as i128) << shift);

    if input < 128 {
        if input & 0x40 == 0x40 {
            // Sign-extend the final byte.
            if shift + 7 < 128 {
                val |= i128::MAX << (shift + 7);
            }
        }
        return (val, size, Error::None);
    }
    return (val, size, Error::Buffer_Too_Small);
}

/// Encodes `val` into `buf` as an unsigned LEB128 series of bytes and returns the number of bytes written.
/// A buffer of [`LEB128_MAX_BYTES`] bytes always suffices. A shorter buffer that cannot hold the encoding returns `(0, Error::Buffer_Too_Small)` after overwriting the bytes it could write.
pub fn encode_uleb128(buf: &mut [u8], val: u128) -> (usize, Error) {
    let mut value = val;
    let mut size: usize = 0;

    loop {
        size += 1;

        if size > buf.len() {
            return (0, Error::Buffer_Too_Small);
        }

        let mut low = (value & 0x7f) as u8;
        value >>= 7;

        if value > 0 {
            low |= 0x80; // more bytes to follow
        }
        buf[size - 1] = low;

        if value == 0 {
            break;
        }
    }
    return (size, Error::None);
}

/// Encodes `val` into `buf` as a signed LEB128 series of bytes and returns the number of bytes written.
/// A buffer of [`LEB128_MAX_BYTES`] bytes always suffices. A shorter buffer that cannot hold the encoding returns `(0, Error::Buffer_Too_Small)` after overwriting the bytes it could write.
pub fn encode_ileb128(buf: &mut [u8], val: i128) -> (usize, Error) {
    let mut value = val;
    let mut more = true;
    let mut size: usize = 0;

    while more {
        size += 1;

        if size > buf.len() {
            return (0, Error::Buffer_Too_Small);
        }

        let mut low = (value & 0x7f) as u8;
        value >>= 7;

        if (value == 0 && low & 0x40 != 0x40) || (value == -1 && low & 0x40 == 0x40) {
            more = false;
        } else {
            low |= 0x80;
        }

        buf[size - 1] = low;
    }
    return (size, Error::None);
}
