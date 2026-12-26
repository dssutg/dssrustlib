//! Implode (zip method 6) decoder.
//! Implode uses Huffman-coded length and distance trees, optional literals tree, an optional 8 KiB window and matches of at least 2 (or 3 with a literal tree) bytes. The decoder buffers into a small primary table for short codes and falls back to a bit-by-bit decode for long codes.

use crate::pkzip_legacy_codec::bits::{
    bits_hand_back, bits_read, bits_refill, read_bits_required, Bits,
};
use crate::pkzip_legacy_codec::common::{
    progress_begin, progress_report, Context, Error, General_Error, Implode_Option,
    Implode_Options, Options, Output_Progress, PKZIP_Legacy_Error, IMPLODE_DISTANCE_BITS_MAX,
    IMPLODE_DISTANCE_SYMBOLS, IMPLODE_EXPANSION_MAX, IMPLODE_EXTRA_LENGTH, IMPLODE_LENGTH_SYMBOLS,
    IMPLODE_LITERAL_SYMBOLS, IMPLODE_MAX_CODE_LENGTH, IMPLODE_PRIMARY_BITS,
};
use crate::pkzip_legacy_codec::init_context_from_slice;
use crate::pkzip_legacy_codec::output::{out_literal, out_match, output_limit};

/// One decoding Huffman tree with its primary lookup table.
pub(crate) struct Implode_Tree {
    pub(crate) table: [u16; 1 << IMPLODE_PRIMARY_BITS],
    pub(crate) first: [isize; IMPLODE_MAX_CODE_LENGTH + 1],
    pub(crate) count: [usize; IMPLODE_MAX_CODE_LENGTH + 1],
    pub(crate) offset: [usize; IMPLODE_MAX_CODE_LENGTH + 1],
    pub(crate) symbols: [u8; IMPLODE_LITERAL_SYMBOLS],
}

impl Implode_Tree {
    pub(crate) fn new() -> Implode_Tree {
        return Implode_Tree {
            table: [0; 1 << IMPLODE_PRIMARY_BITS],
            first: [0; IMPLODE_MAX_CODE_LENGTH + 1],
            count: [0; IMPLODE_MAX_CODE_LENGTH + 1],
            offset: [0; IMPLODE_MAX_CODE_LENGTH + 1],
            symbols: [0; IMPLODE_LITERAL_SYMBOLS],
        };
    }
}

/// Decompresses Implode from a byte slice into `output`.
pub fn explode_from_bytes(
    output: &mut Vec<u8>,
    input: &[u8],
    implode_options: Implode_Options,
    expected_output_size: isize,
    options: Options,
) -> Result<(), Error> {
    let mut ctx = init_context_from_slice(input);
    core::mem::swap(&mut ctx.output, output);
    let result = explode_from_context(&mut ctx, implode_options, expected_output_size, options);
    core::mem::swap(&mut ctx.output, output);
    return result;
}

/// Decompresses Implode from a `Context` into its output buffer.
/// `implode_options` carries the window size and literal-tree flags from the zip entry. Matches reaching before the start of the output copy zeros.
pub fn explode_from_context(
    z: &mut Context,
    implode_options: Implode_Options,
    expected_output_size: isize,
    options: Options,
) -> Result<(), Error> {
    let result = explode_decode_context(z, implode_options, expected_output_size, options);
    z.bytes_written = z.output.len() as i64;
    return result;
}

fn explode_decode_context(
    z: &mut Context,
    implode_options: Implode_Options,
    expected_output_size: isize,
    mut options: Options,
) -> Result<(), Error> {
    let expected = match output_limit(z, expected_output_size, &options, IMPLODE_EXPANSION_MAX, 0) {
        Ok(size) => size,
        Err(err) => return Err(err),
    };
    if expected == 0 {
        return Ok(());
    }

    let mut p = progress_begin(z, expected, &options);
    let literal_tree = implode_options.contains(Implode_Option::Literal_Tree);
    let mut literals = Implode_Tree::new();
    let mut lengths = Implode_Tree::new();
    let mut distances = Implode_Tree::new();
    if literal_tree {
        match explode_read_tree(z, &mut p.pulled, &mut literals, IMPLODE_LITERAL_SYMBOLS) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    match explode_read_tree(z, &mut p.pulled, &mut lengths, IMPLODE_LENGTH_SYMBOLS) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    match explode_read_tree(z, &mut p.pulled, &mut distances, IMPLODE_DISTANCE_SYMBOLS) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }

    let distance_bits: u64 = if implode_options.contains(Implode_Option::Large_Window) {
        IMPLODE_DISTANCE_BITS_MAX
    } else {
        IMPLODE_DISTANCE_BITS_MAX - 1
    };
    let min_match = if literal_tree { 3 } else { 2 };
    let mut b = Bits {
        buffer: z.code_buffer,
        count: z.num_bits,
    };
    let result = explode_decode_loop(
        z,
        &mut p,
        &mut options,
        &literals,
        &lengths,
        &distances,
        &mut b,
        literal_tree,
        distance_bits,
        min_match,
        expected,
    );
    bits_hand_back(z, &b);
    return result;
}

#[allow(clippy::too_many_arguments)]
fn explode_decode_loop(
    z: &mut Context,
    p: &mut Output_Progress,
    options: &mut Options,
    literals: &Implode_Tree,
    lengths: &Implode_Tree,
    distances: &Implode_Tree,
    b: &mut Bits,
    literal_tree: bool,
    distance_bits: u64,
    min_match: usize,
    expected: usize,
) -> Result<(), Error> {
    while z.output.len() < expected {
        if z.output.len() >= p.mark {
            match progress_report(p, z, options, z.output.len(), b.count) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
        let flag = match bits_read(z, &mut p.pulled, b, 1) {
            Ok(pair) => pair,
            Err(err) => return Err(err),
        };
        if !flag.1 {
            break;
        }
        if flag.0 == 1 {
            let symbol: usize;
            if literal_tree {
                let result = explode_decode_bits(z, &mut p.pulled, b, literals);
                match result {
                    Ok(pair) => {
                        if !pair.1 {
                            break;
                        }
                        symbol = pair.0;
                    }
                    Err(err) => return Err(err),
                }
            } else {
                let result = bits_read(z, &mut p.pulled, b, 8);
                match result {
                    Ok(pair) => {
                        if !pair.1 {
                            break;
                        }
                        symbol = pair.0 as usize;
                    }
                    Err(err) => return Err(err),
                }
            }
            match out_literal(z, expected, symbol as u8) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
            continue;
        }

        let low = match bits_read(z, &mut p.pulled, b, distance_bits) {
            Ok(pair) => {
                if !pair.1 {
                    break;
                }
                pair.0
            }
            Err(err) => return Err(err),
        };
        let high = match explode_decode_bits(z, &mut p.pulled, b, distances) {
            Ok(pair) => {
                if !pair.1 {
                    break;
                }
                pair.0
            }
            Err(err) => return Err(err),
        };
        let length = match explode_decode_bits(z, &mut p.pulled, b, lengths) {
            Ok(pair) => {
                if !pair.1 {
                    break;
                }
                pair.0
            }
            Err(err) => return Err(err),
        };
        let mut extra: usize = 0;
        if length == IMPLODE_EXTRA_LENGTH {
            match bits_read(z, &mut p.pulled, b, 8) {
                Ok(pair) => {
                    if !pair.1 {
                        break;
                    }
                    extra = pair.0 as usize;
                }
                Err(err) => return Err(err),
            }
        }
        let distance = ((high as usize) << distance_bits) + (low as usize) + 1;
        match out_match(z, expected, distance, length + extra + min_match) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    if z.output.len() != expected {
        return Err(Error::General(General_Error::Stream_Too_Short));
    }
    if z.output.len() >= p.mark {
        return progress_report(p, z, options, z.output.len(), b.count);
    }
    return Ok(());
}

pub(crate) fn explode_read_tree(
    z: &mut Context,
    pulled: &mut i64,
    t: &mut Implode_Tree,
    symbol_count: usize,
) -> Result<(), Error> {
    let mut lengths = [0u8; IMPLODE_LITERAL_SYMBOLS];
    let entries = match read_bits_required(z, pulled, 8) {
        Ok(value) => value as usize + 1,
        Err(err) => return Err(err),
    };
    let mut k: usize = 0;
    let mut e: usize = 0;
    while e < entries {
        let b = match read_bits_required(z, pulled, 8) {
            Ok(value) => value as u8,
            Err(err) => return Err(err),
        };
        let bits = (b & 0x0F) + 1;
        let run = ((b >> 4) + 1) as usize;
        if k + run > symbol_count {
            return Err(Error::PKZIP_Legacy(PKZIP_Legacy_Error::Invalid_Tree));
        }
        let mut r: usize = 0;
        while r < run {
            lengths[k] = bits;
            k += 1;
            r += 1;
        }
        e += 1;
    }
    if k != symbol_count {
        return Err(Error::PKZIP_Legacy(PKZIP_Legacy_Error::Invalid_Tree));
    }

    let mut i: usize = 0;
    while i < symbol_count {
        let len = lengths[i] as usize;
        if len == 0 || len > IMPLODE_MAX_CODE_LENGTH {
            return Err(Error::PKZIP_Legacy(PKZIP_Legacy_Error::Invalid_Tree));
        }
        t.count[len] += 1;
        i += 1;
    }

    let mut index: usize = 0;
    let mut code: u64 = 0;
    let mut length: usize = IMPLODE_MAX_CODE_LENGTH;
    while length >= 1 {
        t.offset[length] = index;
        t.first[length] = (code >> (IMPLODE_MAX_CODE_LENGTH - length)) as isize;
        code += (t.count[length] as u64) << (IMPLODE_MAX_CODE_LENGTH - length);
        let mut symbol = symbol_count;
        while symbol > 0 {
            symbol -= 1;
            if lengths[symbol] as usize == length {
                t.symbols[index] = symbol as u8;
                index += 1;
            }
        }
        length -= 1;
    }
    if code != 1u64 << IMPLODE_MAX_CODE_LENGTH {
        return Err(Error::PKZIP_Legacy(PKZIP_Legacy_Error::Invalid_Tree));
    }

    let mut length: usize = IMPLODE_PRIMARY_BITS;
    while length >= 1 {
        let mut i: usize = 0;
        while i < t.count[length] {
            let value = t.first[length] as usize + i;
            let mut reversed: usize = 0;
            let mut bit: usize = 0;
            while bit < length {
                reversed |= ((value >> bit) & 1) << (length - 1 - bit);
                bit += 1;
            }
            let entry = (t.symbols[t.offset[length] + i] as u16) | ((length as u16) << 8);
            let mut fill = reversed;
            while fill < (1usize << IMPLODE_PRIMARY_BITS) {
                t.table[fill] = entry;
                fill += 1usize << length;
            }
            i += 1;
        }
        length -= 1;
    }
    return Ok(());
}

pub(crate) fn explode_decode(
    z: &mut Context,
    pulled: &mut i64,
    t: &Implode_Tree,
) -> Result<(usize, bool), Error> {
    if z.num_bits < IMPLODE_MAX_CODE_LENGTH as u64 {
        match crate::pkzip_legacy_codec::bits::refill_bits(z, pulled) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    let entry = t.table[(z.code_buffer & ((1usize << IMPLODE_PRIMARY_BITS) - 1) as u64) as usize];
    let length = (entry >> 8) as u64;
    if length == 0 {
        return explode_decode_slow(z, t);
    }
    if length > z.num_bits {
        return Ok((0, false));
    }
    z.code_buffer >>= length;
    z.num_bits -= length;
    return Ok(((entry & 0xFF) as usize, true));
}

pub(crate) fn explode_decode_bits(
    z: &mut Context,
    pulled: &mut i64,
    b: &mut Bits,
    t: &Implode_Tree,
) -> Result<(usize, bool), Error> {
    if b.count < IMPLODE_MAX_CODE_LENGTH as u64 {
        match bits_refill(z, pulled, b) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    let entry = t.table[(b.buffer & ((1u64 << IMPLODE_PRIMARY_BITS) - 1)) as usize];
    let length = (entry >> 8) as u64;
    if length == 0 {
        z.code_buffer = b.buffer;
        z.num_bits = b.count;
        let result = explode_decode_slow(z, t);
        b.buffer = z.code_buffer;
        b.count = z.num_bits;
        return result;
    }
    if length > b.count {
        return Ok((0, false));
    }
    b.buffer >>= length;
    b.count -= length;
    return Ok(((entry & 0xFF) as usize, true));
}

pub(crate) fn explode_decode_slow(
    z: &mut Context,
    t: &Implode_Tree,
) -> Result<(usize, bool), Error> {
    let mut code: isize = 0;
    let mut length: usize = 1;
    while length <= IMPLODE_MAX_CODE_LENGTH {
        if length as u64 > z.num_bits {
            return Ok((0, false));
        }
        code = (code << 1) | (((z.code_buffer >> ((length - 1) as u32)) & 1) as isize);
        let i = code - t.first[length];
        if i >= 0 && (i as usize) < t.count[length] {
            z.code_buffer >>= length as u32;
            z.num_bits -= length as u64;
            let symbol = t.symbols[t.offset[length] + i as usize] as usize;
            return Ok((symbol, true));
        }
        length += 1;
    }
    return Err(Error::PKZIP_Legacy(PKZIP_Legacy_Error::Invalid_Code));
}
