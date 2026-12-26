//!

use crate::util::{read_le_u32, read_le_u64};

/// Rotates a 32-bit value left by `r` bits.
pub fn rotl32(x: u32, r: u8) -> u32 {
    return x.rotate_left(r as u32);
}

/// Rotates a 64-bit value left by `r` bits.
pub fn rotl64(x: u64, r: u8) -> u64 {
    return x.rotate_left(r as u32);
}

/// MurmurHash3 32-bit finalization mixer.
pub fn fmix32(h: u32) -> u32 {
    let mut h = h;
    h ^= h >> 16;
    h = h.wrapping_mul(0x85ebca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2ae35);
    h ^= h >> 16;
    return h;
}

/// MurmurHash3 64-bit finalization mixer.
pub fn fmix64(h: u64) -> u64 {
    let mut h = h;
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51afd7ed558ccd);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc4ceb9fe1a85ec53);
    h ^= h >> 33;
    return h;
}

/// MurmurHash3 x86 32-bit variant.
/// Blocks are read little-endian.
pub fn murmur3_x86_32(data: &[u8], seed: u32) -> u32 {
    const C1: u32 = 0xcc9e2d51;
    const C2: u32 = 0x1b873593;

    let len = data.len();
    let nblocks = len / 4;
    let mut h1 = seed;

    for i in 0..nblocks {
        let mut k1 = read_le_u32(&data[i * 4..]);
        k1 = k1.wrapping_mul(C1);
        k1 = rotl32(k1, 15);
        k1 = k1.wrapping_mul(C2);

        h1 ^= k1;
        h1 = rotl32(h1, 13);
        h1 = h1.wrapping_mul(5).wrapping_add(0xe6546b64);
    }

    let base = nblocks * 4;
    let mut k1: u32 = 0;
    let rem = len & 3;
    if rem >= 3 {
        k1 ^= (data[base + 2] as u32) << 16;
    }
    if rem >= 2 {
        k1 ^= (data[base + 1] as u32) << 8;
    }
    if rem >= 1 {
        k1 ^= data[base] as u32;
        k1 = k1.wrapping_mul(C1);
        k1 = rotl32(k1, 15);
        k1 = k1.wrapping_mul(C2);
        h1 ^= k1;
    }

    h1 ^= len as u32;
    h1 = fmix32(h1);
    return h1;
}

/// MurmurHash3 x86 128-bit variant, returned as a little-endian 128-bit integer (h1 in the high 32 bits, h4 in the low 32 bits).
pub fn murmur3_x86_128(data: &[u8], seed: u32) -> u128 {
    const C1: u32 = 0x239b961b;
    const C2: u32 = 0xab0e9789;
    const C3: u32 = 0x38b34ae5;
    const C4: u32 = 0xa1e38b93;

    let len = data.len();
    let nblocks = len / 16;
    let mut h1 = seed;
    let mut h2 = seed;
    let mut h3 = seed;
    let mut h4 = seed;

    for i in 0..nblocks {
        let base = i * 16;
        let mut k1 = read_le_u32(&data[base..]);
        let mut k2 = read_le_u32(&data[base + 4..]);
        let mut k3 = read_le_u32(&data[base + 8..]);
        let mut k4 = read_le_u32(&data[base + 12..]);

        k1 = k1.wrapping_mul(C1);
        k1 = rotl32(k1, 15);
        k1 = k1.wrapping_mul(C2);
        h1 ^= k1;
        h1 = rotl32(h1, 19);
        h1 = h1.wrapping_add(h2);
        h1 = h1.wrapping_mul(5).wrapping_add(0x561ccd1b);

        k2 = k2.wrapping_mul(C2);
        k2 = rotl32(k2, 16);
        k2 = k2.wrapping_mul(C3);
        h2 ^= k2;
        h2 = rotl32(h2, 17);
        h2 = h2.wrapping_add(h3);
        h2 = h2.wrapping_mul(5).wrapping_add(0x0bcaa747);

        k3 = k3.wrapping_mul(C3);
        k3 = rotl32(k3, 17);
        k3 = k3.wrapping_mul(C4);
        h3 ^= k3;
        h3 = rotl32(h3, 15);
        h3 = h3.wrapping_add(h4);
        h3 = h3.wrapping_mul(5).wrapping_add(0x96cd1c35);

        k4 = k4.wrapping_mul(C4);
        k4 = rotl32(k4, 18);
        k4 = k4.wrapping_mul(C1);
        h4 ^= k4;
        h4 = rotl32(h4, 13);
        h4 = h4.wrapping_add(h1);
        h4 = h4.wrapping_mul(5).wrapping_add(0x32ac3b17);
    }

    let base = nblocks * 16;
    let rem = len & 15;
    let mut k1: u32 = 0;
    let mut k2: u32 = 0;
    let mut k3: u32 = 0;
    let mut k4: u32 = 0;

    if rem >= 13 {
        if rem >= 15 {
            k4 ^= (data[base + 14] as u32) << 16;
        }
        if rem >= 14 {
            k4 ^= (data[base + 13] as u32) << 8;
        }
        k4 ^= data[base + 12] as u32;
        k4 = k4.wrapping_mul(C4);
        k4 = rotl32(k4, 18);
        k4 = k4.wrapping_mul(C1);
        h4 ^= k4;
    }

    if rem >= 9 {
        if rem >= 12 {
            k3 ^= (data[base + 11] as u32) << 24;
        }
        if rem >= 11 {
            k3 ^= (data[base + 10] as u32) << 16;
        }
        if rem >= 10 {
            k3 ^= (data[base + 9] as u32) << 8;
        }
        k3 ^= data[base + 8] as u32;
        k3 = k3.wrapping_mul(C3);
        k3 = rotl32(k3, 17);
        k3 = k3.wrapping_mul(C4);
        h3 ^= k3;
    }

    if rem >= 5 {
        if rem >= 8 {
            k2 ^= (data[base + 7] as u32) << 24;
        }
        if rem >= 7 {
            k2 ^= (data[base + 6] as u32) << 16;
        }
        if rem >= 6 {
            k2 ^= (data[base + 5] as u32) << 8;
        }
        k2 ^= data[base + 4] as u32;
        k2 = k2.wrapping_mul(C2);
        k2 = rotl32(k2, 16);
        k2 = k2.wrapping_mul(C3);
        h2 ^= k2;
    }

    if rem >= 1 {
        if rem >= 4 {
            k1 ^= (data[base + 3] as u32) << 24;
        }
        if rem >= 3 {
            k1 ^= (data[base + 2] as u32) << 16;
        }
        if rem >= 2 {
            k1 ^= (data[base + 1] as u32) << 8;
        }
        k1 ^= data[base] as u32;
        k1 = k1.wrapping_mul(C1);
        k1 = rotl32(k1, 15);
        k1 = k1.wrapping_mul(C2);
        h1 ^= k1;
    }

    let len32 = len as u32;
    h1 ^= len32;
    h2 ^= len32;
    h3 ^= len32;
    h4 ^= len32;

    h1 = h1.wrapping_add(h2);
    h1 = h1.wrapping_add(h3);
    h1 = h1.wrapping_add(h4);
    h2 = h2.wrapping_add(h1);
    h3 = h3.wrapping_add(h1);
    h4 = h4.wrapping_add(h1);

    h1 = fmix32(h1);
    h2 = fmix32(h2);
    h3 = fmix32(h3);
    h4 = fmix32(h4);

    h1 = h1.wrapping_add(h2);
    h1 = h1.wrapping_add(h3);
    h1 = h1.wrapping_add(h4);
    h2 = h2.wrapping_add(h1);
    h3 = h3.wrapping_add(h1);
    h4 = h4.wrapping_add(h1);

    return ((h1 as u128) << 96) | ((h2 as u128) << 64) | ((h3 as u128) << 32) | (h4 as u128);
}

/// MurmurHash3 x64 128-bit variant, returned as h1 in the high 64 bits and h2 in the low 64 bits.
pub fn murmur3_x64_128(data: &[u8], seed: u32) -> u128 {
    const C1: u64 = 0x87c37b91114253d5;
    const C2: u64 = 0x4cf5ad432745937f;

    let len = data.len();
    let nblocks = len / 16;
    let mut h1 = seed as u64;
    let mut h2 = seed as u64;

    for i in 0..nblocks {
        let base = i * 16;
        let mut k1 = read_le_u64(&data[base..]);
        let mut k2 = read_le_u64(&data[base + 8..]);

        k1 = k1.wrapping_mul(C1);
        k1 = rotl64(k1, 31);
        k1 = k1.wrapping_mul(C2);
        h1 ^= k1;
        h1 = rotl64(h1, 27);
        h1 = h1.wrapping_add(h2);
        h1 = h1.wrapping_mul(5).wrapping_add(0x52dce729);

        k2 = k2.wrapping_mul(C2);
        k2 = rotl64(k2, 33);
        k2 = k2.wrapping_mul(C1);
        h2 ^= k2;
        h2 = rotl64(h2, 31);
        h2 = h2.wrapping_add(h1);
        h2 = h2.wrapping_mul(5).wrapping_add(0x38495ab5);
    }

    let base = nblocks * 16;
    let rem = len & 15;
    let mut k1: u64 = 0;
    let mut k2: u64 = 0;

    if rem >= 9 {
        if rem >= 15 {
            k2 ^= (data[base + 14] as u64) << 48;
        }
        if rem >= 14 {
            k2 ^= (data[base + 13] as u64) << 40;
        }
        if rem >= 13 {
            k2 ^= (data[base + 12] as u64) << 32;
        }
        if rem >= 12 {
            k2 ^= (data[base + 11] as u64) << 24;
        }
        if rem >= 11 {
            k2 ^= (data[base + 10] as u64) << 16;
        }
        if rem >= 10 {
            k2 ^= (data[base + 9] as u64) << 8;
        }
        k2 ^= data[base + 8] as u64;
        k2 = k2.wrapping_mul(C2);
        k2 = rotl64(k2, 33);
        k2 = k2.wrapping_mul(C1);
        h2 ^= k2;
    }

    if rem >= 1 {
        if rem >= 8 {
            k1 ^= (data[base + 7] as u64) << 56;
        }
        if rem >= 7 {
            k1 ^= (data[base + 6] as u64) << 48;
        }
        if rem >= 6 {
            k1 ^= (data[base + 5] as u64) << 40;
        }
        if rem >= 5 {
            k1 ^= (data[base + 4] as u64) << 32;
        }
        if rem >= 4 {
            k1 ^= (data[base + 3] as u64) << 24;
        }
        if rem >= 3 {
            k1 ^= (data[base + 2] as u64) << 16;
        }
        if rem >= 2 {
            k1 ^= (data[base + 1] as u64) << 8;
        }
        k1 ^= data[base] as u64;
        k1 = k1.wrapping_mul(C1);
        k1 = rotl64(k1, 31);
        k1 = k1.wrapping_mul(C2);
        h1 ^= k1;
    }

    h1 ^= len as u64;
    h2 ^= len as u64;

    h1 = h1.wrapping_add(h2);
    h2 = h2.wrapping_add(h1);

    h1 = fmix64(h1);
    h2 = fmix64(h2);

    h1 = h1.wrapping_add(h2);
    h2 = h2.wrapping_add(h1);

    return ((h1 as u128) << 64) | (h2 as u128);
}
