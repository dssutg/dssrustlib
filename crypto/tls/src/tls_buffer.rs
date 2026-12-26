//!

use crate::tls_api::Error;
use std::io::ErrorKind;

/// Buffer is a growable/overwriting TLS wire buffer.
#[derive(Default, Clone, Debug)]
pub(crate) struct Buffer {
    /// b is the backing storage.
    pub b: Vec<u8>,
    /// off is the written length.
    pub off: usize,
    /// idx is the read offset.
    pub idx: usize,
}

/// buffer_init_len initializes a buffer with `n` zeroed bytes.
pub(crate) fn buffer_init_len(buf: &mut Buffer, n: usize, pre_filled: bool) {
    buf.b = vec![0u8; n];
    buf.off = if pre_filled { n } else { 0 };
    buf.idx = 0;
    return;
}

/// buffer_make allocates a zeroed buffer of `n` bytes.
pub(crate) fn buffer_make(buf: &mut Buffer, n: usize) -> Error {
    buffer_clear(buf);
    buf.b = vec![0u8; n];
    return Error::None;
}

/// buffer_delete clears the buffer storage.
pub(crate) fn buffer_delete(buf: &mut Buffer) {
    buf.b = Vec::new();
    buffer_clear(buf);
    return;
}

/// buffer_clear resets read/write offsets.
pub(crate) fn buffer_clear(buf: &mut Buffer) {
    buf.off = 0;
    buf.idx = 0;
    return;
}

/// buffer_sanitize zeroes and clears the buffer.
pub(crate) fn buffer_sanitize(buf: &mut Buffer) {
    let mut i = 0usize;
    while i < buf.b.len() {
        buf.b[i] = 0;
        i += 1;
    }
    buffer_clear(buf);
    return;
}

/// buffer_len returns the written length.
pub(crate) fn buffer_len(buf: &Buffer) -> usize {
    return buf.off;
}

/// buffer_unread_len returns the number of unread bytes.
pub(crate) fn buffer_unread_len(buf: &Buffer) -> usize {
    return buf.off - buf.idx;
}

/// buffer_available returns remaining writable capacity.
pub(crate) fn buffer_available(buf: &Buffer) -> usize {
    return buf.b.len() - buf.off;
}

/// buffer_bytes returns the written bytes.
pub(crate) fn buffer_bytes(buf: &Buffer) -> &[u8] {
    return &buf.b[..buf.off];
}

/// buffer_unread_bytes returns the unread bytes.
pub(crate) fn buffer_unread_bytes(buf: &Buffer) -> &[u8] {
    return &buf.b[buf.idx..buf.off];
}

/// buffer_bytes_at returns bytes from `idx` to the written end.
pub(crate) fn buffer_bytes_at(buf: &Buffer, idx: usize) -> &[u8] {
    assert!(idx < buf.off, "tls: out-of-bounds read");
    return &buf.b[idx..buf.off];
}

/// buffer_trim trims `n` bytes from the written end.
pub(crate) fn buffer_trim(buf: &mut Buffer, n: usize) -> Error {
    if buf.off < n {
        return Error::IO(ErrorKind::InvalidInput);
    }
    buf.off -= n;
    if buf.idx > buf.off {
        buf.idx = buf.off;
    }
    return Error::None;
}

/// buffer_trim_read moves unread data to the front and clears offsets.
pub(crate) fn buffer_trim_read(buf: &mut Buffer) {
    if buf.off == buf.idx {
        buffer_clear(buf);
        return;
    }
    let unread_len = buf.off - buf.idx;
    let mut i = 0usize;
    while i < unread_len {
        buf.b[i] = buf.b[buf.idx + i];
        i += 1;
    }
    buf.off = unread_len;
    buf.idx = 0;
    return;
}

/// buffer_check_write verifies `sz` writable bytes are available.
pub(crate) fn buffer_check_write(buf: &Buffer, sz: usize) -> Error {
    if buf.b.len() < buf.off + sz {
        return Error::IO(ErrorKind::UnexpectedEof);
    }
    return Error::None;
}

/// buffer_unchecked_write_u8 writes one byte.
pub(crate) fn buffer_unchecked_write_u8(buf: &mut Buffer, i: u8) {
    buf.b[buf.off] = i;
    buf.off += 1;
    return;
}

/// buffer_unchecked_write_u16 writes a big-endian u16.
pub(crate) fn buffer_unchecked_write_u16(buf: &mut Buffer, i: u16) {
    buf.b[buf.off] = (i >> 8) as u8;
    buf.b[buf.off + 1] = i as u8;
    buf.off += 2;
    return;
}

/// buffer_unchecked_write_u24 writes a big-endian 24-bit value.
pub(crate) fn buffer_unchecked_write_u24(buf: &mut Buffer, i: usize) {
    buf.b[buf.off] = (i >> 16) as u8;
    buf.b[buf.off + 1] = (i >> 8) as u8;
    buf.b[buf.off + 2] = i as u8;
    buf.off += 3;
    return;
}

/// buffer_unchecked_write_u32 writes a big-endian u32.
pub(crate) fn buffer_unchecked_write_u32(buf: &mut Buffer, i: u32) {
    buf.b[buf.off] = (i >> 24) as u8;
    buf.b[buf.off + 1] = (i >> 16) as u8;
    buf.b[buf.off + 2] = (i >> 8) as u8;
    buf.b[buf.off + 3] = i as u8;
    buf.off += 4;
    return;
}

/// buffer_unchecked_write_bytes copies bytes into the buffer.
pub(crate) fn buffer_unchecked_write_bytes(buf: &mut Buffer, b: &[u8]) {
    let remaining = buf.b.len() - buf.off;
    let n = std::cmp::min(b.len(), remaining);
    let mut i = 0usize;
    while i < n {
        buf.b[buf.off + i] = b[i];
        i += 1;
    }
    buf.off += n;
    return;
}

/// buffer_write_u8 writes one checked byte.
pub(crate) fn buffer_write_u8(buf: &mut Buffer, i: u8) -> Error {
    let e = buffer_check_write(buf, 1);
    if e != Error::None {
        return e;
    }
    buffer_unchecked_write_u8(buf, i);
    return Error::None;
}

/// buffer_write_u16 writes a checked big-endian u16.
pub(crate) fn buffer_write_u16(buf: &mut Buffer, i: u16) -> Error {
    let e = buffer_check_write(buf, 2);
    if e != Error::None {
        return e;
    }
    buffer_unchecked_write_u16(buf, i);
    return Error::None;
}

/// buffer_write_u24 writes a checked big-endian 24-bit value.
pub(crate) fn buffer_write_u24(buf: &mut Buffer, i: usize) -> Error {
    let e = buffer_check_write(buf, 3);
    if e != Error::None {
        return e;
    }
    if i >= 1 << 24 {
        return Error::IO(ErrorKind::InvalidInput);
    }
    buffer_unchecked_write_u24(buf, i);
    return Error::None;
}

/// buffer_write_u32 writes a checked big-endian u32.
pub(crate) fn buffer_write_u32(buf: &mut Buffer, i: u32) -> Error {
    let e = buffer_check_write(buf, 4);
    if e != Error::None {
        return e;
    }
    buffer_unchecked_write_u32(buf, i);
    return Error::None;
}

/// buffer_write_zeroes writes `n` zero bytes.
pub(crate) fn buffer_write_zeroes(buf: &mut Buffer, n: usize) -> Error {
    let e = buffer_check_write(buf, n);
    if e != Error::None {
        return e;
    }
    let mut i = 0usize;
    while i < n {
        buf.b[buf.off + i] = 0;
        i += 1;
    }
    buf.off += n;
    return Error::None;
}

/// buffer_write_bytes copies bytes into the buffer.
pub(crate) fn buffer_write_bytes(buf: &mut Buffer, b: &[u8]) -> Error {
    let e = buffer_check_write(buf, b.len());
    if e != Error::None {
        return e;
    }
    let mut i = 0usize;
    while i < b.len() {
        buf.b[buf.off + i] = b[i];
        i += 1;
    }
    buf.off += b.len();
    return Error::None;
}

/// buffer_write_opaque_bytes writes a length-prefixed byte vector.
pub(crate) fn buffer_write_opaque_bytes(buf: &mut Buffer, b: &[u8], len_bytes: usize) -> Error {
    let n = b.len();
    let e = buffer_check_write(buf, len_bytes + n);
    if e != Error::None {
        return e;
    }
    match len_bytes {
        1 => {
            if n > u8::MAX as usize {
                return Error::IO(ErrorKind::InvalidInput);
            }
            let we = buffer_write_u8(buf, n as u8);
            if we != Error::None {
                return we;
            }
        }
        2 => {
            if n > u16::MAX as usize {
                return Error::IO(ErrorKind::InvalidInput);
            }
            let we = buffer_write_u16(buf, n as u16);
            if we != Error::None {
                return we;
            }
        }
        _ => return Error::IO(ErrorKind::InvalidInput),
    }
    let mut i = 0usize;
    while i < n {
        buf.b[buf.off + i] = b[i];
        i += 1;
    }
    buf.off += n;
    return Error::None;
}

/// buffer_write_opaque_u16s writes a length-prefixed list of big-endian u16s.
pub(crate) fn buffer_write_opaque_u16s(buf: &mut Buffer, d: &[u16], len_bytes: usize) -> Error {
    let n = d.len() * 2;
    let e = buffer_check_write(buf, len_bytes + n);
    if e != Error::None {
        return e;
    }
    match len_bytes {
        1 => {
            if n > u8::MAX as usize {
                return Error::IO(ErrorKind::InvalidInput);
            }
            let we = buffer_write_u8(buf, n as u8);
            if we != Error::None {
                return we;
            }
        }
        2 => {
            if n > u16::MAX as usize {
                return Error::IO(ErrorKind::InvalidInput);
            }
            let we = buffer_write_u16(buf, n as u16);
            if we != Error::None {
                return we;
            }
        }
        _ => return Error::IO(ErrorKind::InvalidInput),
    }
    let mut i = 0usize;
    while i < d.len() {
        buffer_unchecked_write_u16(buf, d[i]);
        i += 1;
    }
    return Error::None;
}

/// buffer_pullup appends all unread bytes from `src` to `buf`.
pub(crate) fn buffer_pullup(buf: &mut Buffer, src: &Buffer) -> Error {
    let unread = &src.b[src.idx..src.off];
    return buffer_write_bytes(buf, unread);
}

/// buffer_unchecked_read_u8 reads one byte.
pub(crate) fn buffer_unchecked_read_u8(buf: &mut Buffer) -> u8 {
    let v = buf.b[buf.idx];
    buf.idx += 1;
    return v;
}

/// buffer_unchecked_read_u16 reads a big-endian u16.
pub(crate) fn buffer_unchecked_read_u16(buf: &mut Buffer) -> u16 {
    let v = ((buf.b[buf.idx] as u16) << 8) | (buf.b[buf.idx + 1] as u16);
    buf.idx += 2;
    return v;
}

/// buffer_unchecked_read_u24 reads a big-endian 24-bit value.
pub(crate) fn buffer_unchecked_read_u24(buf: &mut Buffer) -> usize {
    let start = buf.idx;
    let v = ((buf.b[start] as usize) << 16)
        | ((buf.b[start + 1] as usize) << 8)
        | (buf.b[start + 2] as usize);
    buf.idx += 3;
    return v;
}

/// buffer_unchecked_read_bytes copies bytes out of the buffer.
pub(crate) fn buffer_unchecked_read_bytes(buf: &mut Buffer, dst: &mut [u8]) {
    let l = dst.len();
    let mut i = 0usize;
    while i < l {
        dst[i] = buf.b[buf.idx + i];
        i += 1;
    }
    buf.idx += l;
    return;
}

/// buffer_unchecked_read_skip returns a borrowed slice and advances idx.
pub(crate) fn buffer_unchecked_read_skip<'a>(buf: &'a mut Buffer, n: usize) -> &'a [u8] {
    let start = buf.idx;
    buf.idx += n;
    return &buf.b[start..start + n];
}

fn buffer_check_read(buf: &Buffer, sz: usize) -> Error {
    if buf.idx + sz > buf.off {
        return Error::IO(ErrorKind::UnexpectedEof);
    }
    return Error::None;
}

/// buffer_read_u8 reads a checked byte.
pub(crate) fn buffer_read_u8(buf: &mut Buffer) -> Result<u8, Error> {
    let e = buffer_check_read(buf, 1);
    if e != Error::None {
        return Err(e);
    }
    return Ok(buffer_unchecked_read_u8(buf));
}

/// buffer_read_u16 reads a checked big-endian u16.
pub(crate) fn buffer_read_u16(buf: &mut Buffer) -> Result<u16, Error> {
    let e = buffer_check_read(buf, 2);
    if e != Error::None {
        return Err(e);
    }
    return Ok(buffer_unchecked_read_u16(buf));
}

/// buffer_read_u24 reads a checked big-endian 24-bit value.
pub(crate) fn buffer_read_u24(buf: &mut Buffer) -> Result<usize, Error> {
    let e = buffer_check_read(buf, 3);
    if e != Error::None {
        return Err(e);
    }
    return Ok(buffer_unchecked_read_u24(buf));
}

/// buffer_read_opaque_bytes reads a length-prefixed byte vector.
pub(crate) fn buffer_read_opaque_bytes(
    buf: &mut Buffer,
    len_bytes: usize,
) -> Result<Vec<u8>, Error> {
    let e = buffer_check_read(buf, len_bytes);
    if e != Error::None {
        return Err(e);
    }
    let l: usize;
    match len_bytes {
        1 => l = buffer_unchecked_read_u8(buf) as usize,
        2 => l = buffer_unchecked_read_u16(buf) as usize,
        3 => l = buffer_unchecked_read_u24(buf),
        _ => return Err(Error::IO(ErrorKind::InvalidInput)),
    }
    let e2 = buffer_check_read(buf, l);
    if e2 != Error::None {
        return Err(e2);
    }
    let start = buf.idx;
    buf.idx += l;
    return Ok(buf.b[start..start + l].to_vec());
}
