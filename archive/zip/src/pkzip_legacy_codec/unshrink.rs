//! Shrink (zip method 1) decoder.
//! Shrink assigns strings to codes as they are first extended, like LZW, with escape-code commands that grow the code size and partially clear the table. The one-shot decoder caches resolved strings and positions for fast matches; the streaming decoder resolves each string directly into a stack.

use crate::pkzip_legacy_codec::bits::{bits_hand_back, bits_read, read_bits, Bits};
use crate::pkzip_legacy_codec::common::{progress_begin, progress_report};
use crate::pkzip_legacy_codec::common::{
    Context, Error, General_Error, Options, Output_Progress, PKZIP_Legacy_Error,
    SHRINK_CONTROL_CODE, SHRINK_EXPANSION_MAX, SHRINK_FIRST_FREE_CODE, SHRINK_INCREASE_CODE_SIZE,
    SHRINK_LEAF_END, SHRINK_MAX_CODE_SIZE, SHRINK_MIN_CODE_SIZE, SHRINK_PARTIAL_CLEAR,
    SHRINK_TABLE_SIZE,
};
use crate::pkzip_legacy_codec::init_context_from_slice;
use crate::pkzip_legacy_codec::output::{out_bytes, out_literal, out_match, output_limit};

/// The Shrink decoder's string table.
pub(crate) struct Unshrink {
    pub(crate) parent: [u16; SHRINK_TABLE_SIZE],
    pub(crate) value: [u8; SHRINK_TABLE_SIZE],
    pub(crate) used: [bool; SHRINK_TABLE_SIZE],
    pub(crate) children: [u16; SHRINK_TABLE_SIZE],
    pub(crate) leaf_next: [u16; SHRINK_TABLE_SIZE],
    pub(crate) free: [u64; SHRINK_TABLE_SIZE / 64],
    pub(crate) leaf_head: u16,
    pub(crate) stack: [u8; SHRINK_TABLE_SIZE + 1],
}

impl Unshrink {
    pub(crate) fn new() -> Unshrink {
        return Unshrink {
            parent: [0; SHRINK_TABLE_SIZE],
            value: [0; SHRINK_TABLE_SIZE],
            used: [false; SHRINK_TABLE_SIZE],
            children: [0; SHRINK_TABLE_SIZE],
            leaf_next: [0; SHRINK_TABLE_SIZE],
            free: [0; SHRINK_TABLE_SIZE / 64],
            leaf_head: SHRINK_LEAF_END,
            stack: [0; SHRINK_TABLE_SIZE + 1],
        };
    }
}

pub(crate) struct Unshrink_Cache {
    pub(crate) position: [usize; SHRINK_TABLE_SIZE],
    pub(crate) length: [u16; SHRINK_TABLE_SIZE],
}

impl Unshrink_Cache {
    fn new() -> Unshrink_Cache {
        return Unshrink_Cache {
            position: [0; SHRINK_TABLE_SIZE],
            length: [0; SHRINK_TABLE_SIZE],
        };
    }
}

/// Decompresses Shrink from a byte slice into `output`.
pub fn unshrink_from_bytes(
    output: &mut Vec<u8>,
    input: &[u8],
    expected_output_size: isize,
    options: Options,
) -> Result<(), Error> {
    let mut ctx = init_context_from_slice(input);
    core::mem::swap(&mut ctx.output, output);
    let result = unshrink_from_context(&mut ctx, expected_output_size, options);
    core::mem::swap(&mut ctx.output, output);
    return result;
}

/// Decompresses Shrink from a `Context` into its output buffer.
/// The output buffer is cleared first. On success it holds exactly `expected_output_size` bytes; on an error it holds the bytes produced before the failure.
pub fn unshrink_from_context(
    z: &mut Context,
    expected_output_size: isize,
    options: Options,
) -> Result<(), Error> {
    let result = unshrink_decode(z, expected_output_size, options);
    z.bytes_written = z.output.len() as i64;
    return result;
}

fn unshrink_decode(
    z: &mut Context,
    expected_output_size: isize,
    mut options: Options,
) -> Result<(), Error> {
    let memory = core::mem::size_of::<Unshrink>() + core::mem::size_of::<Unshrink_Cache>();
    let expected = match output_limit(
        z,
        expected_output_size,
        &options,
        SHRINK_EXPANSION_MAX,
        memory,
    ) {
        Ok(size) => size,
        Err(err) => return Err(err),
    };
    if expected == 0 {
        return Ok(());
    }

    let mut p = progress_begin(z, expected, &options);
    let mut s = Box::new(Unshrink::new());
    unshrink_init(&mut s);
    let mut c = Box::new(Unshrink_Cache::new());

    let mut code_size: u64 = SHRINK_MIN_CODE_SIZE;
    let mut next_free: usize = SHRINK_FIRST_FREE_CODE;
    let mut b = Bits {
        buffer: z.code_buffer,
        count: z.num_bits,
    };
    let result = unshrink_decode_loop(
        z,
        &mut p,
        &mut options,
        &mut s,
        &mut c,
        &mut b,
        &mut code_size,
        &mut next_free,
        expected,
    );
    bits_hand_back(z, &b);
    return result;
}

fn unshrink_decode_loop(
    z: &mut Context,
    p: &mut Output_Progress,
    options: &mut Options,
    s: &mut Unshrink,
    c: &mut Unshrink_Cache,
    b: &mut Bits,
    code_size: &mut u64,
    next_free: &mut usize,
    expected: usize,
) -> Result<(), Error> {
    let first = match unshrink_read_code_bits(z, &mut p.pulled, b, s, code_size, next_free) {
        Ok(pair) => pair,
        Err(err) => return Err(err),
    };
    let mut previous = first.0;
    let mut available = first.1;
    if available {
        if previous > 255 {
            return Err(Error::PKZIP_Legacy(PKZIP_Legacy_Error::Invalid_First_Code));
        }
        match out_literal(z, expected, previous as u8) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    let mut first_byte = previous as u8;
    let mut previous_at: usize = 0;
    let mut previous_length: usize = 1;

    while available && z.output.len() < expected {
        if z.output.len() >= p.mark {
            match progress_report(p, z, options, z.output.len(), b.count) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
        let code_result = unshrink_read_code_bits(z, &mut p.pulled, b, s, code_size, next_free);
        let code = match code_result {
            Ok(pair) => {
                available = pair.1;
                pair.0
            }
            Err(err) => return Err(err),
        };
        if !available {
            break;
        }
        let at = z.output.len();
        let mut length = c.length[code] as usize;
        let cached = length > 0 && s.used[code];
        let mut sp = s.stack.len();
        if cached {
            first_byte = z.output[c.position[code]];
        } else {
            let mut current = code;
            let mut substituted = false;
            while current > 255 {
                if current == SHRINK_CONTROL_CODE {
                    return Err(Error::PKZIP_Legacy(PKZIP_Legacy_Error::Invalid_Code));
                }
                if !s.used[current] {
                    if current != *next_free || substituted || sp <= 1 {
                        return Err(Error::PKZIP_Legacy(PKZIP_Legacy_Error::Invalid_Code));
                    }
                    substituted = true;
                    sp -= 1;
                    s.stack[sp] = first_byte;
                    current = previous;
                    continue;
                }
                if sp <= 1 || s.parent[current] as usize == current {
                    return Err(Error::PKZIP_Legacy(PKZIP_Legacy_Error::Invalid_Code));
                }
                sp -= 1;
                s.stack[sp] = s.value[current];
                current = s.parent[current] as usize;
            }
            sp -= 1;
            s.stack[sp] = current as u8;
            first_byte = current as u8;
            length = s.stack.len() - sp;
        }

        if *next_free < SHRINK_TABLE_SIZE {
            let parent_used = s.used[previous];
            unshrink_add(s, *next_free, previous, first_byte);
            c.length[*next_free] = if parent_used {
                (previous_length + 1) as u16
            } else {
                0
            };
            c.position[*next_free] = previous_at;
            *next_free = unshrink_next_free(s, *next_free + 1);
        }

        if cached {
            let distance = at - c.position[code];
            match out_match(z, expected, distance, length) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        } else {
            match out_bytes(z, expected, &s.stack[sp..]) {
                Ok(()) => {}
                Err(err) => return Err(err),
            }
        }
        if code > 255 {
            c.length[code] = length as u16;
            c.position[code] = at;
        }
        previous = code;
        previous_at = at;
        previous_length = length;
    }

    if z.output.len() != expected {
        return Err(Error::General(General_Error::Stream_Too_Short));
    }
    if z.output.len() >= p.mark {
        return progress_report(p, z, options, z.output.len(), b.count);
    }
    return Ok(());
}

pub(crate) fn unshrink_init(s: &mut Unshrink) {
    s.used = [false; SHRINK_TABLE_SIZE];
    s.children = [0; SHRINK_TABLE_SIZE];
    s.leaf_next = [0; SHRINK_TABLE_SIZE];
    s.free = [0; SHRINK_TABLE_SIZE / 64];
    s.leaf_head = SHRINK_LEAF_END;
    let mut i: usize = 0;
    while i < 256 {
        s.used[i] = true;
        s.value[i] = i as u8;
        s.parent[i] = i as u16;
        i += 1;
    }
    s.used[SHRINK_CONTROL_CODE] = true;
    let mut w = SHRINK_FIRST_FREE_CODE >> 6;
    while w < s.free.len() {
        s.free[w] = !0u64;
        w += 1;
    }
    s.free[SHRINK_FIRST_FREE_CODE >> 6] &= !((1u64 << (SHRINK_FIRST_FREE_CODE & 63)) - 1);
    return;
}

pub(crate) fn unshrink_read_code(
    z: &mut Context,
    pulled: &mut i64,
    s: &mut Unshrink,
    code_size: &mut u64,
    next_free: &mut usize,
) -> Result<(usize, bool), Error> {
    loop {
        let read = match read_bits(z, pulled, *code_size) {
            Ok(pair) => pair,
            Err(err) => return Err(err),
        };
        let code = read.0 as usize;
        let mut available = read.1;
        if !available || code != SHRINK_CONTROL_CODE {
            return Ok((code, available));
        }
        let cmd = match read_bits(z, pulled, *code_size) {
            Ok(pair) => pair,
            Err(err) => return Err(err),
        };
        if !cmd.1 {
            return Err(Error::General(General_Error::Stream_Too_Short));
        }
        if cmd.0 == SHRINK_INCREASE_CODE_SIZE {
            if *code_size >= SHRINK_MAX_CODE_SIZE {
                return Err(Error::PKZIP_Legacy(PKZIP_Legacy_Error::Code_Size_Too_Large));
            }
            *code_size += 1;
        } else if cmd.0 == SHRINK_PARTIAL_CLEAR {
            unshrink_partial_clear(s);
            *next_free = unshrink_next_free(s, SHRINK_FIRST_FREE_CODE);
        } else {
            return Err(Error::PKZIP_Legacy(
                PKZIP_Legacy_Error::Invalid_Control_Code,
            ));
        }
        available = true;
        let _ = available;
    }
}

pub(crate) fn unshrink_read_code_bits(
    z: &mut Context,
    pulled: &mut i64,
    b: &mut Bits,
    s: &mut Unshrink,
    code_size: &mut u64,
    next_free: &mut usize,
) -> Result<(usize, bool), Error> {
    let read = match bits_read(z, pulled, b, *code_size) {
        Ok(pair) => pair,
        Err(err) => return Err(err),
    };
    let mut code = read.0 as usize;
    let mut available = read.1;
    if available && code == SHRINK_CONTROL_CODE {
        z.code_buffer = b.buffer;
        z.num_bits = b.count;
        let size = *code_size;
        let free = *next_free;
        let result = unshrink_control(z, pulled, s, size, free);
        match result {
            Ok(value) => {
                code = value.0;
                available = value.1;
                *code_size = value.2;
                *next_free = value.3;
            }
            Err(err) => return Err(err),
        }
        b.buffer = z.code_buffer;
        b.count = z.num_bits;
    }
    return Ok((code, available));
}

fn unshrink_control(
    z: &mut Context,
    pulled: &mut i64,
    s: &mut Unshrink,
    code_size: u64,
    next_free: usize,
) -> Result<(usize, bool, u64, usize), Error> {
    let mut size = code_size;
    let mut free = next_free;
    let mut code: usize = SHRINK_CONTROL_CODE;
    let mut available: bool = true;
    while code == SHRINK_CONTROL_CODE {
        let cmd = match read_bits(z, pulled, size) {
            Ok(pair) => pair,
            Err(err) => return Err(err),
        };
        if !cmd.1 {
            return Err(Error::General(General_Error::Stream_Too_Short));
        }
        if cmd.0 == SHRINK_INCREASE_CODE_SIZE {
            if size >= SHRINK_MAX_CODE_SIZE {
                return Err(Error::PKZIP_Legacy(PKZIP_Legacy_Error::Code_Size_Too_Large));
            }
            size += 1;
        } else if cmd.0 == SHRINK_PARTIAL_CLEAR {
            unshrink_partial_clear(s);
            free = unshrink_next_free(s, SHRINK_FIRST_FREE_CODE);
        } else {
            return Err(Error::PKZIP_Legacy(
                PKZIP_Legacy_Error::Invalid_Control_Code,
            ));
        }
        let next = match read_bits(z, pulled, size) {
            Ok(pair) => pair,
            Err(err) => return Err(err),
        };
        code = next.0 as usize;
        available = next.1;
        if !available {
            return Ok((code, available, size, free));
        }
    }
    return Ok((code, available, size, free));
}

pub(crate) fn unshrink_add(s: &mut Unshrink, code: usize, parent: usize, value: u8) {
    s.used[code] = true;
    s.parent[code] = parent as u16;
    s.value[code] = value;
    s.free[code >> 6] &= !(1u64 << (code & 63));
    s.children[parent] = s.children[parent].wrapping_add(1);
    if s.children[code] == 0 {
        s.leaf_next[code] = s.leaf_head;
        s.leaf_head = code as u16;
    }
    return;
}

pub(crate) fn unshrink_push_leaf(s: &mut Unshrink, code: usize) {
    if s.leaf_next[code] == 0 {
        s.leaf_next[code] = s.leaf_head;
        s.leaf_head = code as u16;
    }
    return;
}

pub(crate) fn unshrink_partial_clear(s: &mut Unshrink) {
    let mut doomed: u16 = SHRINK_LEAF_END;
    let mut node = s.leaf_head;
    s.leaf_head = SHRINK_LEAF_END;
    while node != SHRINK_LEAF_END {
        let next = s.leaf_next[node as usize];
        s.leaf_next[node as usize] = 0;
        if s.used[node as usize] && s.children[node as usize] == 0 {
            s.leaf_next[node as usize] = doomed;
            doomed = node;
        }
        node = next;
    }
    while doomed != SHRINK_LEAF_END {
        let code = doomed as usize;
        doomed = s.leaf_next[code];
        s.leaf_next[code] = 0;
        s.used[code] = false;
        s.free[code >> 6] |= 1u64 << (code & 63);
        let parent = s.parent[code] as usize;
        s.children[parent] = s.children[parent].wrapping_sub(1);
        if parent >= SHRINK_FIRST_FREE_CODE && s.used[parent] && s.children[parent] == 0 {
            unshrink_push_leaf(s, parent);
        }
    }
    return;
}

pub(crate) fn unshrink_next_free(s: &Unshrink, from: usize) -> usize {
    if from >= SHRINK_TABLE_SIZE {
        return SHRINK_TABLE_SIZE;
    }
    if !s.used[from] {
        return from;
    }
    let mut word = from >> 6;
    let mut bits = s.free[word] & (!0u64 << (from & 63));
    loop {
        if bits != 0 {
            return word * 64 + bits.trailing_zeros() as usize;
        }
        word += 1;
        if word >= s.free.len() {
            return SHRINK_TABLE_SIZE;
        }
        bits = s.free[word];
    }
}
