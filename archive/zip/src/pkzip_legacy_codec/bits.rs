//! LSB-first bit reader shared by the one-shot decoders, with fast path refills from the context window.

use crate::pkzip_legacy_codec::common::{Context, Error, General_Error};
use crate::pkzip_legacy_codec::io;

/// A buffered bit reader for the fast paths.
pub(crate) struct Bits {
    pub(crate) buffer: u64,
    pub(crate) count: u64,
}

fn load_le64(data: &[u8]) -> u64 {
    let mut v: u64 = 0;
    let mut i: usize = 0;
    while i < 8 {
        v |= (data[i] as u64) << (8 * i);
        i += 1;
    }
    return v;
}

fn mask_bits(count: u64) -> u64 {
    if count >= 64 {
        return u64::MAX;
    }
    return (1u64 << count) - 1;
}

pub(crate) fn refill_bits(z: &mut Context, pulled: &mut i64) -> Result<(), Error> {
    while z.num_bits <= 56 {
        if z.window_len() == 0 {
            let result = z.refill_window(1);
            *pulled += z.window_len() as i64;
            match result {
                Ok(()) => {}
                Err(io::Error::EOF) => return Ok(()),
                Err(err) => return Err(Error::IO(err)),
            }
        }
        let b = z.window()[0];
        z.consume(1);
        z.code_buffer |= (b as u64) << z.num_bits;
        z.num_bits += 8;
    }
    return Ok(());
}

pub(crate) fn read_bits(
    z: &mut Context,
    pulled: &mut i64,
    count: u64,
) -> Result<(u64, bool), Error> {
    if z.num_bits < count {
        match refill_bits(z, pulled) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        if z.num_bits < count {
            return Ok((0, false));
        }
    }
    let value = z.code_buffer & mask_bits(count);
    z.code_buffer >>= count;
    z.num_bits -= count;
    return Ok((value, true));
}

pub(crate) fn read_bits_required(
    z: &mut Context,
    pulled: &mut i64,
    count: u64,
) -> Result<u64, Error> {
    let result = read_bits(z, pulled, count);
    match result {
        Ok(pair) => {
            if !pair.1 {
                return Err(Error::General(General_Error::Stream_Too_Short));
            }
            return Ok(pair.0);
        }
        Err(err) => return Err(err),
    }
}

pub(crate) fn bits_refill(z: &mut Context, pulled: &mut i64, b: &mut Bits) -> Result<(), Error> {
    if z.window_len() >= 8 && b.count <= 56 {
        let bytes = ((64 - b.count) >> 3) as usize;
        let total = b.count + (bytes as u64) * 8;
        let mut value = load_le64(z.window()) << b.count;
        if total < 64 {
            value &= mask_bits(total);
        }
        b.buffer |= value;
        b.count = total;
        z.consume(bytes);
        return Ok(());
    }
    z.code_buffer = b.buffer;
    z.num_bits = b.count;
    match refill_bits(z, pulled) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    b.buffer = z.code_buffer;
    b.count = z.num_bits;
    return Ok(());
}

pub(crate) fn bits_hand_back(z: &mut Context, b: &Bits) {
    let bytes = (b.count / 8) as usize;
    z.rewind(bytes);
    z.code_buffer = 0;
    z.num_bits = 0;
    return;
}

pub(crate) fn bits_read(
    z: &mut Context,
    pulled: &mut i64,
    b: &mut Bits,
    count: u64,
) -> Result<(u64, bool), Error> {
    if b.count < count {
        match bits_refill(z, pulled, b) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        if b.count < count {
            return Ok((0, false));
        }
    }
    let value = b.buffer & mask_bits(count);
    b.buffer >>= count;
    b.count -= count;
    return Ok((value, true));
}
