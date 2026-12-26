//! Reduce (zip methods 2 to 5) decoder.
//! Reduce is an LZ77 variant whose literal and match bytes are coded with per-symbol follower sets and a 144-byte data-link-escape. The decoder reads 256 follower sets up front, then interprets the symbol stream with a small four-state machine (literal, escaped, extended length, distance).

use crate::pkzip_legacy_codec::bits::{
    bits_hand_back, bits_refill, read_bits, read_bits_required, Bits,
};
use crate::pkzip_legacy_codec::common::{
    progress_begin, progress_report, Context, Error, General_Error, Options, Output_Progress,
    PKZIP_Legacy_Error, REDUCE_DLE, REDUCE_EXPANSION_MAX, REDUCE_MAX_FOLLOWERS, REDUCE_MIN_MATCH,
};
use crate::pkzip_legacy_codec::init_context_from_slice;
use crate::pkzip_legacy_codec::output::{out_literal, out_match, output_limit};

pub(crate) struct Expand {
    pub(crate) followers: [[u8; REDUCE_MAX_FOLLOWERS]; 256],
    pub(crate) counts: [u8; 256],
    pub(crate) index_bits: [u8; 256],
}

impl Expand {
    pub(crate) fn new() -> Expand {
        return Expand {
            followers: [[0; REDUCE_MAX_FOLLOWERS]; 256],
            counts: [0; 256],
            index_bits: [0; 256],
        };
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Expand_State {
    Literal,
    DLE,
    Length,
    Distance,
}

/// Decompresses Reduce from a byte slice into `output`.
pub fn expand_from_bytes(
    output: &mut Vec<u8>,
    input: &[u8],
    factor: isize,
    expected_output_size: isize,
    options: Options,
) -> Result<(), Error> {
    let mut ctx = init_context_from_slice(input);
    core::mem::swap(&mut ctx.output, output);
    let result = expand_from_context(&mut ctx, factor, expected_output_size, options);
    core::mem::swap(&mut ctx.output, output);
    return result;
}

/// Decompresses Reduce from a `Context` into its output buffer.
/// `factor` is 1 to 4 for zip methods 2 to 5. Matches reaching before the start of the output copy zeros. The output buffer must hold exactly `expected_output_size` bytes on success.
pub fn expand_from_context(
    z: &mut Context,
    factor: isize,
    expected_output_size: isize,
    options: Options,
) -> Result<(), Error> {
    let result = expand_decode(z, factor, expected_output_size, options);
    z.bytes_written = z.output.len() as i64;
    return result;
}

fn expand_decode(
    z: &mut Context,
    factor: isize,
    expected_output_size: isize,
    mut options: Options,
) -> Result<(), Error> {
    if factor < 1 || factor > 4 {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    let expected = match output_limit(z, expected_output_size, &options, REDUCE_EXPANSION_MAX, 0) {
        Ok(size) => size,
        Err(err) => return Err(err),
    };
    if expected == 0 {
        return Ok(());
    }

    let mut p = progress_begin(z, expected, &options);
    let mut e = Expand::new();
    match expand_read_followers(z, &mut p.pulled, &mut e) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let length_bits = (8 - factor) as u32;
    let length_max: usize = (1usize << length_bits) - 1;
    let distance_mask: usize = (1usize << factor) - 1;

    let mut state = Expand_State::Literal;
    let mut last: usize = 0;
    let mut v: usize = 0;
    let mut length: usize = 0;
    let mut b = Bits {
        buffer: z.code_buffer,
        count: z.num_bits,
    };
    let result = expand_decode_loop(
        z,
        &mut p,
        &mut options,
        &e,
        &mut b,
        &mut state,
        &mut last,
        &mut v,
        &mut length,
        length_bits,
        length_max,
        distance_mask,
        expected,
    );
    bits_hand_back(z, &b);
    return result;
}

#[allow(clippy::too_many_arguments)]
fn expand_decode_loop(
    z: &mut Context,
    p: &mut Output_Progress,
    options: &mut Options,
    e: &Expand,
    b: &mut Bits,
    state: &mut Expand_State,
    last: &mut usize,
    v: &mut usize,
    length: &mut usize,
    length_bits: u32,
    length_max: usize,
    distance_mask: usize,
    expected: usize,
) -> Result<(), Error> {
    while z.output.len() < expected {
        if z.output.len() >= p.mark {
            match progress_report(p, z, options, z.output.len(), b.count) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
        let sym_result = expand_symbol_bits(z, &mut p.pulled, b, e, *last);
        let symbol = match sym_result {
            Ok(pair) => {
                if !pair.1 {
                    break;
                }
                pair.0
            }
            Err(err) => return Err(err),
        };
        match *state {
            Expand_State::Literal => {
                if symbol == REDUCE_DLE as usize {
                    *state = Expand_State::DLE;
                } else {
                    match out_literal(z, expected, symbol as u8) {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                }
            }
            Expand_State::DLE => {
                if symbol == 0 {
                    match out_literal(z, expected, REDUCE_DLE) {
                        Ok(()) => {}
                        Err(err) => return Err(err),
                    }
                    *state = Expand_State::Literal;
                } else {
                    *v = symbol;
                    *length = *v & length_max;
                    if *length == length_max {
                        *state = Expand_State::Length;
                    } else {
                        *state = Expand_State::Distance;
                    }
                }
            }
            Expand_State::Length => {
                *length += symbol;
                *state = Expand_State::Distance;
            }
            Expand_State::Distance => {
                let high = (*v >> length_bits) & distance_mask;
                let distance = (high << 8) + symbol + 1;
                match out_match(z, expected, distance, *length + REDUCE_MIN_MATCH) {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
                *state = Expand_State::Literal;
            }
        }
        *last = symbol;
    }
    if z.output.len() != expected {
        return Err(Error::General(General_Error::Stream_Too_Short));
    }
    if z.output.len() >= p.mark {
        return progress_report(p, z, options, z.output.len(), b.count);
    }
    return Ok(());
}

pub(crate) fn expand_read_followers(
    z: &mut Context,
    pulled: &mut i64,
    e: &mut Expand,
) -> Result<(), Error> {
    let mut i: isize = 255;
    while i >= 0 {
        let idx = i as usize;
        let count = match read_bits_required(z, pulled, 6) {
            Ok(value) => value as usize,
            Err(err) => return Err(err),
        };
        if count > REDUCE_MAX_FOLLOWERS {
            return Err(Error::PKZIP_Legacy(
                PKZIP_Legacy_Error::Invalid_Follower_Set,
            ));
        }
        e.counts[idx] = count as u8;
        let mut bits: u32 = 1;
        while (1u32 << bits) < count as u32 {
            bits += 1;
        }
        e.index_bits[idx] = bits as u8;
        let mut j: usize = 0;
        while j < count {
            let value = match read_bits_required(z, pulled, 8) {
                Ok(value) => value as u8,
                Err(err) => return Err(err),
            };
            e.followers[idx][j] = value;
            j += 1;
        }
        i -= 1;
    }
    return Ok(());
}

fn mask_bits(count: u64) -> u64 {
    if count >= 64 {
        return u64::MAX;
    }
    return (1u64 << count) - 1;
}

pub(crate) fn expand_symbol(
    z: &mut Context,
    pulled: &mut i64,
    e: &Expand,
    last: usize,
) -> Result<(usize, bool), Error> {
    if z.num_bits < 9 {
        match crate::pkzip_legacy_codec::bits::refill_bits(z, pulled) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        if z.num_bits < 9 {
            return expand_symbol_slow(z, pulled, e, last);
        }
    }
    let count = e.counts[last] as usize;
    if count > 0 {
        if (z.code_buffer & 1) == 0 {
            let bits = e.index_bits[last] as u64;
            let index = ((z.code_buffer >> 1) & mask_bits(bits)) as usize;
            z.code_buffer >>= bits + 1;
            z.num_bits -= bits + 1;
            if index >= count {
                return Err(Error::PKZIP_Legacy(
                    PKZIP_Legacy_Error::Invalid_Follower_Index,
                ));
            }
            return Ok((e.followers[last][index] as usize, true));
        }
        z.code_buffer >>= 1;
        z.num_bits -= 1;
    }
    let symbol = (z.code_buffer & 0xFF) as usize;
    z.code_buffer >>= 8;
    z.num_bits -= 8;
    return Ok((symbol, true));
}

pub(crate) fn expand_symbol_bits(
    z: &mut Context,
    pulled: &mut i64,
    b: &mut Bits,
    e: &Expand,
    last: usize,
) -> Result<(usize, bool), Error> {
    if b.count < 9 {
        match bits_refill(z, pulled, b) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        if b.count < 9 {
            z.code_buffer = b.buffer;
            z.num_bits = b.count;
            let result = expand_symbol_slow(z, pulled, e, last);
            b.buffer = z.code_buffer;
            b.count = z.num_bits;
            return result;
        }
    }
    let count = e.counts[last] as usize;
    if count > 0 {
        if (b.buffer & 1) == 0 {
            let bits = e.index_bits[last] as u64;
            let index = ((b.buffer >> 1) & mask_bits(bits)) as usize;
            b.buffer >>= bits + 1;
            b.count -= bits + 1;
            if index >= count {
                return Err(Error::PKZIP_Legacy(
                    PKZIP_Legacy_Error::Invalid_Follower_Index,
                ));
            }
            return Ok((e.followers[last][index] as usize, true));
        }
        b.buffer >>= 1;
        b.count -= 1;
    }
    let symbol = (b.buffer & 0xFF) as usize;
    b.buffer >>= 8;
    b.count -= 8;
    return Ok((symbol, true));
}

pub(crate) fn expand_symbol_slow(
    z: &mut Context,
    pulled: &mut i64,
    e: &Expand,
    last: usize,
) -> Result<(usize, bool), Error> {
    let count = e.counts[last] as usize;
    if count > 0 {
        let literal = match read_bits(z, pulled, 1) {
            Ok(pair) => pair,
            Err(err) => return Err(err),
        };
        if !literal.1 {
            return Ok((0, false));
        }
        if literal.0 == 0 {
            let index_result = read_bits(z, pulled, e.index_bits[last] as u64);
            let index = match index_result {
                Ok(pair) => {
                    if !pair.1 {
                        return Ok((0, false));
                    }
                    pair.0 as usize
                }
                Err(err) => return Err(err),
            };
            if index >= count {
                return Err(Error::PKZIP_Legacy(
                    PKZIP_Legacy_Error::Invalid_Follower_Index,
                ));
            }
            return Ok((e.followers[last][index] as usize, true));
        }
    }
    let symbol = match read_bits(z, pulled, 8) {
        Ok(pair) => pair,
        Err(err) => return Err(err),
    };
    return Ok((symbol.0 as usize, symbol.1));
}
