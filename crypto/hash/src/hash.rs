//! Every procedure takes `&[u8]` and returns the integer hash.

use crate::util::{read_le_u32, read_le_u64};

/// Computes Adler-32 of `data`.
pub fn adler32(data: &[u8], seed: u32) -> u32 {
    const ADLER_CONST: u64 = 65521;
    if data.is_empty() {
        return seed;
    }

    let mut a = (seed & 0xFFFF) as u64;
    let mut b = (seed >> 16) as u64;
    let mut offset = 0;

    // Keep the sums bounded.
    const CHUNK: usize = 65536;
    while offset < data.len() {
        let mut end = offset + CHUNK;
        if end > data.len() {
            end = data.len();
        }
        while offset < end {
            a += data[offset] as u64;
            b += a;
            offset += 1;
        }
        a %= ADLER_CONST;
        b %= ADLER_CONST;
    }
    return ((b as u32) << 16) | (a as u32);
}

/// DJB2 hash: `hash = hash * 33 + byte`.
pub fn djb2(data: &[u8], seed: u32) -> u32 {
    let mut hash = seed;
    for i in 0..data.len() {
        hash = (hash << 5).wrapping_add(hash).wrapping_add(data[i] as u32);
    }
    return hash;
}

/// Four-lane DJB2 variant (DJBX33A), returning the four 32-bit lanes little-endian in a 16-byte array.
pub fn djbx33a(data: &[u8], seed: u32) -> [u8; 16] {
    let mut state: [u32; 4] = [seed, seed, seed, seed];
    let mut result: [u8; 16] = [0; 16];
    let mut s: usize = 0;
    for i in 0..data.len() {
        state[s] = (state[s] << 5)
            .wrapping_add(state[s])
            .wrapping_add(data[i] as u32);
        s = (s + 1) & 3;
    }
    for lane in 0..4 {
        let bytes = state[lane].to_le_bytes();
        for j in 0..4 {
            result[lane * 4 + j] = bytes[j];
        }
    }
    return result;
}

/// FNV-1 32-bit hash (multiply then xor).
/// Prefer [`fnv32a`] when choosing a variant.
pub fn fnv32_no_a(data: &[u8], seed: u32) -> u32 {
    let mut h = seed;
    for i in 0..data.len() {
        h = h.wrapping_mul(0x01000193) ^ (data[i] as u32);
    }
    return h;
}

///
pub fn fnv32(data: &[u8], seed: u32) -> u32 {
    return fnv32_no_a(data, seed);
}

///
pub fn fnv64(data: &[u8], seed: u64) -> u64 {
    return fnv64_no_a(data, seed);
}

/// FNV-1 64-bit hash (multiply then xor).
/// Prefer [`fnv64a`] when choosing a variant.
pub fn fnv64_no_a(data: &[u8], seed: u64) -> u64 {
    let mut h = seed;
    for i in 0..data.len() {
        h = h.wrapping_mul(0x100000001b3) ^ (data[i] as u64);
    }
    return h;
}

/// FNV-1a 32-bit hash (xor then multiply).
pub fn fnv32a(data: &[u8], seed: u32) -> u32 {
    let mut h = seed;
    for i in 0..data.len() {
        h = (h ^ (data[i] as u32)).wrapping_mul(0x01000193);
    }
    return h;
}

/// FNV-1a 64-bit hash (xor then multiply).
pub fn fnv64a(data: &[u8], seed: u64) -> u64 {
    let mut h = seed;
    for i in 0..data.len() {
        h = (h ^ (data[i] as u64)).wrapping_mul(0x100000001b3);
    }
    return h;
}

/// Jenkins one-at-a-time hash.
pub fn jenkins(data: &[u8], seed: u32) -> u32 {
    let mut hash = seed;
    for i in 0..data.len() {
        hash = hash.wrapping_add(data[i] as u32);
        hash = hash.wrapping_add(hash << 10);
        hash ^= hash >> 6;
    }
    hash = hash.wrapping_add(hash << 3);
    hash ^= hash >> 11;
    hash = hash.wrapping_add(hash << 15);
    return hash;
}

/// MurmurHash2 (32-bit) hash.
/// Input blocks are read little-endian as in the reference C implementation.
pub fn murmur32(data: &[u8], seed: u32) -> u32 {
    const C1_32: u32 = 0xcc9e2d51;
    const C2_32: u32 = 0x1b873593;

    let mut h1 = seed;
    let nblocks = data.len() / 4;
    for i in 0..nblocks {
        let mut k1 = read_le_u32(&data[i * 4..]);
        k1 = k1.wrapping_mul(C1_32);
        k1 = k1.rotate_left(15);
        k1 = k1.wrapping_mul(C2_32);

        h1 ^= k1;
        h1 = h1.rotate_left(13);
        h1 = h1.wrapping_mul(5).wrapping_add(0xe6546b64);
    }

    let tail = &data[nblocks * 4..];
    let mut k1: u32 = 0;
    let rem = data.len() & 3;
    if rem >= 3 {
        k1 ^= (tail[2] as u32) << 16;
    }
    if rem >= 2 {
        k1 ^= (tail[1] as u32) << 8;
    }
    if rem >= 1 {
        k1 ^= tail[0] as u32;
        k1 = k1.wrapping_mul(C1_32);
        k1 = k1.rotate_left(15);
        k1 = k1.wrapping_mul(C2_32);
        h1 ^= k1;
    }

    h1 ^= data.len() as u32;
    h1 ^= h1 >> 16;
    h1 = h1.wrapping_mul(0x85ebca6b);
    h1 ^= h1 >> 13;
    h1 = h1.wrapping_mul(0xc2b2ae35);
    h1 ^= h1 >> 16;
    return h1;
}

/// MurmurHash2 64-bit variant A (`MurmurHash64A`).
pub fn murmur64a(data: &[u8], seed: u64) -> u64 {
    const M: u64 = 0xc6a4a7935bd1e995;
    const R: u32 = 47;

    let mut h = seed ^ (data.len() as u64).wrapping_mul(M);
    let nblocks = data.len() / 8;
    for i in 0..nblocks {
        let mut k = read_le_u64(&data[i * 8..]);
        k = k.wrapping_mul(M);
        k ^= k >> R;
        k = k.wrapping_mul(M);
        h ^= k;
        h = h.wrapping_mul(M);
    }

    let offset = nblocks * 8;
    let rem = data.len() & 7;
    if rem > 0 {
        if rem >= 7 {
            h ^= (data[offset + 6] as u64) << 48;
        }
        if rem >= 6 {
            h ^= (data[offset + 5] as u64) << 40;
        }
        if rem >= 5 {
            h ^= (data[offset + 4] as u64) << 32;
        }
        if rem >= 4 {
            h ^= (data[offset + 3] as u64) << 24;
        }
        if rem >= 3 {
            h ^= (data[offset + 2] as u64) << 16;
        }
        if rem >= 2 {
            h ^= (data[offset + 1] as u64) << 8;
        }
        h ^= data[offset] as u64;
        h = h.wrapping_mul(M);
    }

    h ^= h >> R;
    h = h.wrapping_mul(M);
    h ^= h >> R;
    return h;
}

/// MurmurHash2 64-bit variant B (`MurmurHash64B`).
pub fn murmur64b(data: &[u8], seed: u64) -> u64 {
    const M: u32 = 0x5bd1e995;
    const R: u32 = 24;

    let mut h1: u32 = (seed as u32) ^ (data.len() as u32);
    let mut h2: u32 = (seed >> 32) as u32;

    let mut remaining = data.len();
    let mut word_index = 0usize;

    while remaining >= 8 {
        let mut k1 = read_le_u32(&data[word_index * 4..]);
        word_index += 1;
        k1 = k1.wrapping_mul(M);
        k1 ^= k1 >> R;
        k1 = k1.wrapping_mul(M);
        h1 = h1.wrapping_mul(M);
        h1 ^= k1;
        remaining -= 4;

        let mut k2 = read_le_u32(&data[word_index * 4..]);
        word_index += 1;
        k2 = k2.wrapping_mul(M);
        k2 ^= k2 >> R;
        k2 = k2.wrapping_mul(M);
        h2 = h2.wrapping_mul(M);
        h2 ^= k2;
        remaining -= 4;
    }

    if remaining >= 4 {
        let mut k1 = read_le_u32(&data[word_index * 4..]);
        word_index += 1;
        k1 = k1.wrapping_mul(M);
        k1 ^= k1 >> R;
        k1 = k1.wrapping_mul(M);
        h1 = h1.wrapping_mul(M);
        h1 ^= k1;
        remaining -= 4;
    }

    let tail_offset = word_index * 4;
    if remaining == 3 {
        h2 ^= (data[tail_offset + 2] as u32) << 16;
        h2 ^= (data[tail_offset + 1] as u32) << 8;
        h2 ^= data[tail_offset] as u32;
        h2 = h2.wrapping_mul(M);
    } else if remaining == 2 {
        h2 ^= (data[tail_offset + 1] as u32) << 8;
        h2 ^= data[tail_offset] as u32;
        h2 = h2.wrapping_mul(M);
    } else if remaining == 1 {
        h2 ^= data[tail_offset] as u32;
        h2 = h2.wrapping_mul(M);
    }

    h1 ^= h2 >> 18;
    h1 = h1.wrapping_mul(M);
    h2 ^= h1 >> 22;
    h2 = h2.wrapping_mul(M);
    h1 ^= h2 >> 17;
    h1 = h1.wrapping_mul(M);
    h2 ^= h1 >> 19;
    h2 = h2.wrapping_mul(M);

    return ((h1 as u64) << 32) | (h2 as u64);
}

/// SDBM hash.
pub fn sdbm(data: &[u8], seed: u32) -> u32 {
    let mut hash = seed;
    for i in 0..data.len() {
        hash = (data[i] as u32)
            .wrapping_add(hash << 6)
            .wrapping_add(hash << 16)
            .wrapping_sub(hash);
    }
    return hash;
}
