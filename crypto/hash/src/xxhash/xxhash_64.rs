//! 64-bit xxHash (XXH64) one-shot and streaming implementation.

use super::common::*;
use super::xxhash_32::XXH32_hash;

/// Result type of the 64-bit xxHash functions.
pub type XXH64_hash = u64;
/// Unsigned 64-bit lane type used by xxHash.
pub type xxh_u64 = u64;
/// Default seed for XXH64.
pub const XXH64_DEFAULT_SEED: XXH64_hash = 0;

/// Streaming state for XXH64.
#[derive(Clone, Copy, Debug, Default)]
pub struct XXH64_state {
    /// Total bytes hashed; always 64-bit.
    pub total_len: XXH64_hash,
    /// First accumulator lane.
    pub v1: XXH64_hash,
    /// Second accumulator lane.
    pub v2: XXH64_hash,
    /// Third accumulator lane.
    pub v3: XXH64_hash,
    /// Fourth accumulator lane.
    pub v4: XXH64_hash,
    /// Internal 32-byte partial-block buffer, treated as four words.
    pub mem64: [XXH64_hash; 4],
    /// Number of valid bytes in `mem64`.
    pub memsize: XXH32_hash,
    /// Reserved field needed for padding.
    pub reserved32: XXH32_hash,
    /// Reserved field; do not read or write.
    pub reserved64: XXH64_hash,
}

/// Canonical big-endian 8-byte representation of an XXH64 digest.
#[derive(Clone, Copy, Debug, Default)]
pub struct XXH64_canonical {
    /// Canonical digest bytes (big-endian).
    pub digest: [u8; 8],
}

/// First xxHash64 prime.
pub const XXH_PRIME64_1: u64 = 0x9E3779B185EBCA87;
/// Second xxHash64 prime.
pub const XXH_PRIME64_2: u64 = 0xC2B2AE3D27D4EB4F;
/// Third xxHash64 prime.
pub const XXH_PRIME64_3: u64 = 0x165667B19E3779F9;
/// Fourth xxHash64 prime.
pub const XXH_PRIME64_4: u64 = 0x85EBCA77C2B2AE63;
/// Fifth xxHash64 prime.
pub const XXH_PRIME64_5: u64 = 0x27D4EB2F165667C5;

/// One XXH64 accumulator round.
pub fn XXH64_round(acc: xxh_u64, input: xxh_u64) -> xxh_u64 {
    let mut acc = acc;
    acc = acc.wrapping_add(input.wrapping_mul(XXH_PRIME64_2));
    acc = XXH_rotl64(acc, 31);
    acc = acc.wrapping_mul(XXH_PRIME64_1);
    return acc;
}

/// Merges one accumulator lane into the final XXH64 value.
pub fn XXH64_mergeRound(acc: xxh_u64, val: xxh_u64) -> xxh_u64 {
    let mut res = acc ^ XXH64_round(0, val);
    res = res.wrapping_mul(XXH_PRIME64_1).wrapping_add(XXH_PRIME64_4);
    return res;
}

/// Avalanches an XXH64 accumulator value (mixes all bits).
pub fn XXH64_avalanche(h64: xxh_u64) -> xxh_u64 {
    let mut res = h64;
    res ^= res >> 33;
    res = res.wrapping_mul(XXH_PRIME64_2);
    res ^= res >> 29;
    res = res.wrapping_mul(XXH_PRIME64_3);
    res ^= res >> 32;
    return res;
}

/// Finalizes the remaining 0..31 bytes and the accumulator.
pub fn XXH64_finalize(h64: xxh_u64, buf: &[u8], alignment: Alignment) -> xxh_u64 {
    let mut length = buf.len() & 31;
    let mut res = h64;
    let mut offset = 0;

    while length >= 8 {
        let b = XXH64_read64(&buf[offset..], alignment);
        let k1 = XXH64_round(0, b);
        res ^= k1;
        res = XXH_rotl64(res, 27)
            .wrapping_mul(XXH_PRIME64_1)
            .wrapping_add(XXH_PRIME64_4);
        offset += 8;
        length -= 8;
    }

    if length >= 4 {
        res ^= (XXH32_read32(&buf[offset..], alignment) as u64).wrapping_mul(XXH_PRIME64_1);
        offset += 4;
        res = XXH_rotl64(res, 23)
            .wrapping_mul(XXH_PRIME64_2)
            .wrapping_add(XXH_PRIME64_3);
        length -= 4;
    }

    while length > 0 {
        let b = buf[offset] as u64;
        res ^= b.wrapping_mul(XXH_PRIME64_5);
        res = XXH_rotl64(res, 11).wrapping_mul(XXH_PRIME64_1);
        offset += 1;
        length -= 1;
    }
    return XXH64_avalanche(res);
}

/// One-shot XXH64 over `input` with the given seed and read alignment.
pub fn XXH64_endian_align(input: &[u8], seed: u64, alignment: Alignment) -> xxh_u64 {
    let length = input.len();
    let mut res: u64;
    let mut offset = 0;

    if length >= 32 {
        let mut v1 = seed.wrapping_add(XXH_PRIME64_1).wrapping_add(XXH_PRIME64_2);
        let mut v2 = seed.wrapping_add(XXH_PRIME64_2);
        let mut v3 = seed;
        let mut v4 = seed.wrapping_sub(XXH_PRIME64_1);

        while input.len() - offset >= 32 {
            v1 = XXH64_round(v1, XXH64_read64(&input[offset..], alignment));
            v2 = XXH64_round(v2, XXH64_read64(&input[offset + 8..], alignment));
            v3 = XXH64_round(v3, XXH64_read64(&input[offset + 16..], alignment));
            v4 = XXH64_round(v4, XXH64_read64(&input[offset + 24..], alignment));
            offset += 32;
        }

        res = XXH_rotl64(v1, 1)
            .wrapping_add(XXH_rotl64(v2, 7))
            .wrapping_add(XXH_rotl64(v3, 12))
            .wrapping_add(XXH_rotl64(v4, 18));
        res = XXH64_mergeRound(res, v1);
        res = XXH64_mergeRound(res, v2);
        res = XXH64_mergeRound(res, v3);
        res = XXH64_mergeRound(res, v4);
    } else {
        res = seed.wrapping_add(XXH_PRIME64_5);
    }
    res = res.wrapping_add(length as u64);
    return XXH64_finalize(res, &input[offset..], alignment);
}

/// Computes the one-shot XXH64 digest of `input` seeded with `seed`.
pub fn XXH64(input: &[u8], seed: u64) -> XXH64_hash {
    return XXH64_endian_align(input, seed, Alignment::Unaligned);
}

/// Creates a new initialized XXH64 streaming state.
pub fn XXH64_create_state() -> (XXH64_state, Error) {
    let mut state = XXH64_state::default();
    let _ = XXH64_reset_state(&mut state, XXH64_DEFAULT_SEED);
    return (state, Error::None);
}

/// Destroys an XXH64 streaming state.
pub fn XXH64_destroy_state(_state: &mut XXH64_state) -> Error {
    return Error::None;
}

/// Copies `src` over `dest`.
pub fn XXH64_copy_state(dest: &mut XXH64_state, src: &XXH64_state) {
    *dest = *src;
    return;
}

/// Resets an XXH64 streaming state for a new message with `seed`.
pub fn XXH64_reset_state(state_ptr: &mut XXH64_state, seed: u64) -> Error {
    let reserved64 = state_ptr.reserved64;
    state_ptr.total_len = 0;
    state_ptr.v1 = seed.wrapping_add(XXH_PRIME64_1).wrapping_add(XXH_PRIME64_2);
    state_ptr.v2 = seed.wrapping_add(XXH_PRIME64_2);
    state_ptr.v3 = seed;
    state_ptr.v4 = seed.wrapping_sub(XXH_PRIME64_1);
    state_ptr.mem64 = [0; 4];
    state_ptr.memsize = 0;
    state_ptr.reserved32 = 0;
    state_ptr.reserved64 = reserved64;
    return Error::None;
}

fn xxh64_store_mem_byte(state: &mut XXH64_state, pos: usize, value: u8) {
    let word_index = pos / 8;
    let byte_index = pos % 8;
    let shift = (byte_index * 8) as u32;
    let mask = !(0xffu64 << shift);
    state.mem64[word_index] = (state.mem64[word_index] & mask) | ((value as u64) << shift);
    return;
}

fn xxh64_load_mem_bytes(state: &XXH64_state, out: &mut [u8; 32]) {
    for i in 0..4 {
        let bytes = state.mem64[i].to_le_bytes();
        for j in 0..8 {
            out[i * 8 + j] = bytes[j];
        }
    }
    return;
}

/// Updates a streaming XXH64 state with `input`.
pub fn XXH64_update(state: &mut XXH64_state, input: &[u8]) -> Error {
    let length = input.len();
    state.total_len = state.total_len.wrapping_add(length as u64);

    if (state.memsize as usize) + length < 32 {
        let start = state.memsize as usize;
        for i in 0..length {
            xxh64_store_mem_byte(state, start + i, input[i]);
        }
        state.memsize = state.memsize.wrapping_add(length as u32);
        return Error::None;
    }

    let mut offset = 0;
    if state.memsize > 0 {
        let fill = 32 - state.memsize as usize;
        let start = state.memsize as usize;
        for i in 0..fill {
            xxh64_store_mem_byte(state, start + i, input[i]);
        }
        state.v1 = XXH64_round(state.v1, state.mem64[0]);
        state.v2 = XXH64_round(state.v2, state.mem64[1]);
        state.v3 = XXH64_round(state.v3, state.mem64[2]);
        state.v4 = XXH64_round(state.v4, state.mem64[3]);
        offset = fill;
        state.memsize = 0;
    }

    if input.len() - offset >= 32 {
        let mut v1 = state.v1;
        let mut v2 = state.v2;
        let mut v3 = state.v3;
        let mut v4 = state.v4;

        while input.len() - offset >= 32 {
            v1 = XXH64_round(v1, XXH64_read64(&input[offset..], Alignment::Unaligned));
            v2 = XXH64_round(v2, XXH64_read64(&input[offset + 8..], Alignment::Unaligned));
            v3 = XXH64_round(
                v3,
                XXH64_read64(&input[offset + 16..], Alignment::Unaligned),
            );
            v4 = XXH64_round(
                v4,
                XXH64_read64(&input[offset + 24..], Alignment::Unaligned),
            );
            offset += 32;
        }

        state.v1 = v1;
        state.v2 = v2;
        state.v3 = v3;
        state.v4 = v4;
    }

    let remaining = input.len() - offset;
    if remaining > 0 {
        for i in 0..remaining {
            xxh64_store_mem_byte(state, i, input[offset + i]);
        }
        state.memsize = remaining as u32;
    }
    return Error::None;
}

/// Finalizes a streaming XXH64 state without modifying it.
pub fn XXH64_digest(state: &XXH64_state) -> XXH64_hash {
    let mut res: u64;
    if state.total_len >= 32 {
        let v1 = state.v1;
        let v2 = state.v2;
        let v3 = state.v3;
        let v4 = state.v4;

        res = XXH_rotl64(v1, 1)
            .wrapping_add(XXH_rotl64(v2, 7))
            .wrapping_add(XXH_rotl64(v3, 12))
            .wrapping_add(XXH_rotl64(v4, 18));
        res = XXH64_mergeRound(res, v1);
        res = XXH64_mergeRound(res, v2);
        res = XXH64_mergeRound(res, v3);
        res = XXH64_mergeRound(res, v4);
    } else {
        res = state.v3.wrapping_add(XXH_PRIME64_5);
    }
    res = res.wrapping_add(state.total_len);

    let mut buffer = [0u8; 32];
    xxh64_load_mem_bytes(state, &mut buffer);
    return XXH64_finalize(res, &buffer[..state.memsize as usize], Alignment::Unaligned);
}

/// Converts an XXH64 hash value to its big-endian canonical byte form.
pub fn XXH64_canonical_from_hash(hash: XXH64_hash) -> XXH64_canonical {
    return XXH64_canonical {
        digest: hash.to_be_bytes(),
    };
}

/// Reads an XXH64 hash value from its big-endian canonical byte form.
pub fn XXH64_hash_from_canonical(canonical: &XXH64_canonical) -> XXH64_hash {
    return u64::from_be_bytes(canonical.digest);
}
