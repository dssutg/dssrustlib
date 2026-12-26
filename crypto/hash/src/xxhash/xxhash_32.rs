//! 32-bit xxHash (XXH32) one-shot and streaming implementation.

use super::common::*;

/// Result type of the 32-bit xxHash functions.
pub type XXH32_hash = u32;
/// Unsigned 32-bit lane type used by xxHash.
pub type xxh_u32 = u32;
/// Default seed for XXH32.
pub const XXH32_DEFAULT_SEED: XXH32_hash = 0;

/// Streaming state for XXH32.
#[derive(Clone, Copy, Debug, Default)]
pub struct XXH32_state {
    /// Total bytes hashed modulo 2^32.
    pub total_len_32: XXH32_hash,
    /// Nonzero once the hashed length has reached 16 bytes.
    pub large_len: XXH32_hash,
    /// First accumulator lane.
    pub v1: XXH32_hash,
    /// Second accumulator lane.
    pub v2: XXH32_hash,
    /// Third accumulator lane.
    pub v3: XXH32_hash,
    /// Fourth accumulator lane.
    pub v4: XXH32_hash,
    /// Internal 16-byte partial-block buffer, treated as four words.
    pub mem32: [XXH32_hash; 4],
    /// Number of valid bytes in `mem32`.
    pub memsize: XXH32_hash,
    /// Reserved field; do not read or write except to preserve it.
    pub reserved: XXH32_hash,
}

/// Canonical big-endian 4-byte representation of an XXH32 digest.
#[derive(Clone, Copy, Debug, Default)]
pub struct XXH32_canonical {
    /// Canonical digest bytes (big-endian).
    pub digest: [u8; 4],
}

/// First xxHash32 prime.
pub const XXH_PRIME32_1: u32 = 0x9E3779B1;
/// Second xxHash32 prime.
pub const XXH_PRIME32_2: u32 = 0x85EBCA77;
/// Third xxHash32 prime.
pub const XXH_PRIME32_3: u32 = 0xC2B2AE3D;
/// Fourth xxHash32 prime.
pub const XXH_PRIME32_4: u32 = 0x27D4EB2F;
/// Fifth xxHash32 prime.
pub const XXH_PRIME32_5: u32 = 0x165667B1;

/// One XXH32 accumulator round.
pub fn XXH32_round(seed: XXH32_hash, input: XXH32_hash) -> XXH32_hash {
    let mut seed = seed;
    seed = seed.wrapping_add(input.wrapping_mul(XXH_PRIME32_2));
    seed = XXH_rotl32(seed, 13);
    seed = seed.wrapping_mul(XXH_PRIME32_1);
    return seed;
}

/// Avalanches an XXH32 accumulator value (mixes all bits).
pub fn XXH32_avalanche(h32: u32) -> u32 {
    let mut h = h32;
    h ^= h >> 15;
    h = h.wrapping_mul(XXH_PRIME32_2);
    h ^= h >> 13;
    h = h.wrapping_mul(XXH_PRIME32_3);
    h ^= h >> 16;
    return h;
}

fn xxh32_process_1(h32: u32, byte: u8) -> u32 {
    let mut h = h32;
    h = h.wrapping_add((byte as u32).wrapping_mul(XXH_PRIME32_5));
    h = XXH_rotl32(h, 11).wrapping_mul(XXH_PRIME32_1);
    return h;
}

fn xxh32_process_4(h32: u32, buf: &[u8], alignment: Alignment) -> u32 {
    let b = XXH32_read32(buf, alignment);
    let mut h = h32;
    h = h.wrapping_add(b.wrapping_mul(XXH_PRIME32_3));
    h = XXH_rotl32(h, 17).wrapping_mul(XXH_PRIME32_4);
    return h;
}

/// Finalizes the remaining 0..15 bytes and the accumulator.
pub fn XXH32_finalize(h32: u32, buf: &[u8], alignment: Alignment) -> u32 {
    let mut h = h32;
    let rem = buf.len() & 15;
    let words = rem / 4;
    let mut offset = 0;

    for _ in 0..words {
        h = xxh32_process_4(h, &buf[offset..], alignment);
        offset += 4;
    }

    let bytes = rem & 3;
    for _ in 0..bytes {
        h = xxh32_process_1(h, buf[offset]);
        offset += 1;
    }

    return XXH32_avalanche(h);
}

/// Processes as many complete 16-byte stripes from `buf` as possible and returns the four updated accumulators plus the unconsumed tail.
pub fn XXH32_stripes(v: [u32; 4], buf: &[u8], alignment: Alignment) -> ([u32; 4], &[u8]) {
    let mut res = v;
    let mut offset = 0;
    while buf.len() - offset >= 16 {
        res[0] = XXH32_round(res[0], XXH32_read32(&buf[offset..], alignment));
        res[1] = XXH32_round(res[1], XXH32_read32(&buf[offset + 4..], alignment));
        res[2] = XXH32_round(res[2], XXH32_read32(&buf[offset + 8..], alignment));
        res[3] = XXH32_round(res[3], XXH32_read32(&buf[offset + 12..], alignment));
        offset += 16;
    }
    return (res, &buf[offset..]);
}

/// One-shot XXH32 over `input` with the given seed and read alignment.
pub fn XXH32_endian_align(input: &[u8], seed: u32, alignment: Alignment) -> XXH32_hash {
    let length = input.len();
    let mut res: u32;
    let mut offset = 0;

    if length >= 16 {
        let mut v = [
            seed.wrapping_add(XXH_PRIME32_1).wrapping_add(XXH_PRIME32_2),
            seed.wrapping_add(XXH_PRIME32_2),
            seed,
            seed.wrapping_sub(XXH_PRIME32_1),
        ];
        let (stripes, rest) = XXH32_stripes(v, input, alignment);
        v = stripes;
        offset = length - rest.len();

        res = XXH_rotl32(v[0], 1)
            .wrapping_add(XXH_rotl32(v[1], 7))
            .wrapping_add(XXH_rotl32(v[2], 12))
            .wrapping_add(XXH_rotl32(v[3], 18));
    } else {
        res = seed.wrapping_add(XXH_PRIME32_5);
    }

    res = res.wrapping_add(length as u32);
    return XXH32_finalize(res, &input[offset..], alignment);
}

/// Computes the one-shot XXH32 digest of `input` seeded with `seed`.
pub fn XXH32(input: &[u8], seed: u32) -> XXH32_hash {
    return XXH32_endian_align(input, seed, Alignment::Unaligned);
}

/// Creates a new initialized XXH32 streaming state.
pub fn XXH32_create_state() -> (XXH32_state, Error) {
    let mut state = XXH32_state::default();
    let _ = XXH32_reset_state(&mut state, XXH32_DEFAULT_SEED);
    return (state, Error::None);
}

/// Destroys an XXH32 streaming state.
pub fn XXH32_destroy_state(_state: &mut XXH32_state) -> Error {
    return Error::None;
}

/// Copies `src` over `dest`.
pub fn XXH32_copy_state(dest: &mut XXH32_state, src: &XXH32_state) {
    *dest = *src;
    return;
}

/// Resets an XXH32 streaming state for a new message with `seed`.
pub fn XXH32_reset_state(state_ptr: &mut XXH32_state, seed: u32) -> Error {
    let reserved = state_ptr.reserved;
    state_ptr.total_len_32 = 0;
    state_ptr.large_len = 0;
    state_ptr.v1 = seed.wrapping_add(XXH_PRIME32_1).wrapping_add(XXH_PRIME32_2);
    state_ptr.v2 = seed.wrapping_add(XXH_PRIME32_2);
    state_ptr.v3 = seed;
    state_ptr.v4 = seed.wrapping_sub(XXH_PRIME32_1);
    state_ptr.mem32 = [0; 4];
    state_ptr.memsize = 0;
    state_ptr.reserved = reserved;
    return Error::None;
}

fn xxh32_store_mem_byte(state: &mut XXH32_state, pos: usize, value: u8) {
    let word_index = pos / 4;
    let byte_index = pos % 4;
    let shift = (byte_index * 8) as u32;
    let mask = !(0xffu32 << shift);
    state.mem32[word_index] = (state.mem32[word_index] & mask) | ((value as u32) << shift);
    return;
}

fn xxh32_load_mem_bytes(state: &XXH32_state, out: &mut [u8; 16]) {
    for i in 0..4 {
        let bytes = state.mem32[i].to_le_bytes();
        for j in 0..4 {
            out[i * 4 + j] = bytes[j];
        }
    }
    return;
}

/// Updates a streaming XXH32 state with `input`.
pub fn XXH32_update(state: &mut XXH32_state, input: &[u8]) -> Error {
    let length = input.len();
    state.total_len_32 = state.total_len_32.wrapping_add(length as u32);
    if length >= 16 || state.total_len_32 >= 16 {
        state.large_len |= 1;
    }

    if (state.memsize as usize) + length < 16 {
        let start = state.memsize as usize;
        for i in 0..length {
            xxh32_store_mem_byte(state, start + i, input[i]);
        }
        state.memsize = state.memsize.wrapping_add(length as u32);
        return Error::None;
    }

    let mut offset = 0;
    if state.memsize > 0 {
        let fill = 16 - state.memsize as usize;
        let start = state.memsize as usize;
        for i in 0..fill {
            xxh32_store_mem_byte(state, start + i, input[i]);
        }
        state.v1 = XXH32_round(state.v1, state.mem32[0]);
        state.v2 = XXH32_round(state.v2, state.mem32[1]);
        state.v3 = XXH32_round(state.v3, state.mem32[2]);
        state.v4 = XXH32_round(state.v4, state.mem32[3]);
        offset = fill;
        state.memsize = 0;
    }

    if input.len() - offset >= 16 {
        let v = [state.v1, state.v2, state.v3, state.v4];
        let (stripes, rest) = XXH32_stripes(v, &input[offset..], Alignment::Unaligned);
        let consumed = (input.len() - offset) - rest.len();
        state.v1 = stripes[0];
        state.v2 = stripes[1];
        state.v3 = stripes[2];
        state.v4 = stripes[3];
        offset += consumed;
    }

    let remaining = input.len() - offset;
    if remaining > 0 {
        for i in 0..remaining {
            xxh32_store_mem_byte(state, i, input[offset + i]);
        }
        state.memsize = remaining as u32;
    }
    return Error::None;
}

/// Finalizes a streaming XXH32 state without modifying it.
pub fn XXH32_digest(state: &XXH32_state) -> XXH32_hash {
    let mut res: u32;
    if state.large_len > 0 {
        res = XXH_rotl32(state.v1, 1)
            .wrapping_add(XXH_rotl32(state.v2, 7))
            .wrapping_add(XXH_rotl32(state.v3, 12))
            .wrapping_add(XXH_rotl32(state.v4, 18));
    } else {
        res = state.v3.wrapping_add(XXH_PRIME32_5);
    }
    res = res.wrapping_add(state.total_len_32);

    let mut buffer = [0u8; 16];
    xxh32_load_mem_bytes(state, &mut buffer);
    return XXH32_finalize(res, &buffer[..state.memsize as usize], Alignment::Unaligned);
}

/// Converts an XXH32 hash value to its big-endian canonical byte form.
pub fn XXH32_canonical_from_hash(hash: XXH32_hash) -> XXH32_canonical {
    return XXH32_canonical {
        digest: hash.to_be_bytes(),
    };
}

/// Reads an XXH32 hash value from its big-endian canonical byte form.
pub fn XXH32_hash_from_canonical(canonical: &XXH32_canonical) -> XXH32_hash {
    return u32::from_be_bytes(canonical.digest);
}
