//! XXH3 64-bit and 128-bit hashing, including short-key paths, long-key loops, secret generation, and the one-shot entry points.

use super::common::*;
use super::xxhash_32::*;
use super::xxhash_64::*;
use crate::util::{read_le_u32, read_le_u64, write_le_u64};

/// Default length of an XXH3 secret in bytes.
pub const XXH_SECRET_DEFAULT_SIZE: usize = 192;
/// Minimum acceptable XXH3 secret length in bytes.
pub const XXH3_SECRET_SIZE_MIN: usize = 136;
/// Required alignment of accumulator arrays.
pub const XXH_ACC_ALIGN: usize = 8;
///
pub const XXH_MAX_WIDTH: usize = 512 / 64;
///
pub const XXH_NATIVE_WIDTH: usize = 1;
/// Internal streaming buffer size in bytes.
pub const XXH3_INTERNAL_BUFFER_SIZE: usize = 256;

/// Default XXH3 secret bytes (`XXH3_kSecret` in the reference implementation).
pub const XXH3_kSecret: [u8; XXH_SECRET_DEFAULT_SIZE] = [
    0xb8, 0xfe, 0x6c, 0x39, 0x23, 0xa4, 0x4b, 0xbe, 0x7c, 0x01, 0x81, 0x2c, 0xf7, 0x21, 0xad, 0x1c,
    0xde, 0xd4, 0x6d, 0xe9, 0x83, 0x90, 0x97, 0xdb, 0x72, 0x40, 0xa4, 0xa4, 0xb7, 0xb3, 0x67, 0x1f,
    0xcb, 0x79, 0xe6, 0x4e, 0xcc, 0xc0, 0xe5, 0x78, 0x82, 0x5a, 0xd0, 0x7d, 0xcc, 0xff, 0x72, 0x21,
    0xb8, 0x08, 0x46, 0x74, 0xf7, 0x43, 0x24, 0x8e, 0xe0, 0x35, 0x90, 0xe6, 0x81, 0x3a, 0x26, 0x4c,
    0x3c, 0x28, 0x52, 0xbb, 0x91, 0xc3, 0x00, 0xcb, 0x88, 0xd0, 0x65, 0x8b, 0x1b, 0x53, 0x2e, 0xa3,
    0x71, 0x64, 0x48, 0x97, 0xa2, 0x0d, 0xf9, 0x4e, 0x38, 0x19, 0xef, 0x46, 0xa9, 0xde, 0xac, 0xd8,
    0xa8, 0xfa, 0x76, 0x3f, 0xe3, 0x9c, 0x34, 0x3f, 0xf9, 0xdc, 0xbb, 0xc7, 0xc7, 0x0b, 0x4f, 0x1d,
    0x8a, 0x51, 0xe0, 0x4b, 0xcd, 0xb4, 0x59, 0x31, 0xc8, 0x9f, 0x7e, 0xc9, 0xd9, 0x78, 0x73, 0x64,
    0xea, 0xc5, 0xac, 0x83, 0x34, 0xd3, 0xeb, 0xc3, 0xc5, 0x81, 0xa0, 0xff, 0xfa, 0x13, 0x63, 0xeb,
    0x17, 0x0d, 0xdd, 0x51, 0xb7, 0xf0, 0xda, 0x49, 0xd3, 0x16, 0x55, 0x26, 0x29, 0xd4, 0x68, 0x9e,
    0x2b, 0x16, 0xbe, 0x58, 0x7d, 0x47, 0xa1, 0xfc, 0x8f, 0xf8, 0xb8, 0xd1, 0x7a, 0xd0, 0x31, 0xce,
    0x45, 0xcb, 0x3a, 0x8f, 0x95, 0x16, 0x04, 0x28, 0xaf, 0xd7, 0xfb, 0xca, 0xbb, 0x4b, 0x40, 0x7e,
];

/// 128-bit hash value type (little-endian numeric value).
pub type xxh_u128 = u128;
/// XXH3 128-bit digest type.
pub type XXH3_128_hash = u128;

/// Streaming state for XXH3.
#[repr(align(64))]
#[derive(Clone)]
pub struct XXH3_state {
    /// Eight 64-bit accumulators.
    pub acc: [u64; 8],
    /// Locally generated secret when seeded streaming is used.
    pub custom_secret: [u8; XXH_SECRET_DEFAULT_SIZE],
    /// 256-byte internal input buffer.
    pub buffer: [u8; XXH3_INTERNAL_BUFFER_SIZE],
    /// Bytes currently buffered.
    pub buffered_size: u32,
    /// Reserved 32-bit field.
    pub reserved32: u32,
    /// Number of stripes consumed in the current block.
    pub stripes_so_far: usize,
    /// Total input length fed to the state.
    pub total_length: u64,
    /// Stripes per full secret block.
    pub stripes_per_block: usize,
    /// Secret length minus one stripe.
    pub secret_limit: usize,
    /// Seed used for this streaming session.
    pub seed: u64,
    /// Reserved 64-bit field.
    pub reserved64: u64,
    /// Owned copy of an external secret, empty when using `custom_secret`.
    pub external_secret: Vec<u8>,
}

/// Two 64-bit halves of an XXH3-128 hash.
#[derive(Clone, Copy, Debug, Default)]
pub struct XXH128_hash_t {
    /// Low 64 bits of the hash.
    pub low: XXH64_hash,
    /// High 64 bits of the hash.
    pub high: XXH64_hash,
    /// Combined 128-bit value.
    pub h: xxh_u128,
}

/// Canonical big-endian 16-byte representation of an XXH3-128 digest.
#[derive(Clone, Copy, Debug, Default)]
pub struct XXH128_canonical {
    /// Canonical digest bytes (big-endian).
    pub digest: [u8; 16],
}

fn h128_from_parts(low: u64, high: u64) -> XXH128_hash_t {
    return XXH128_hash_t {
        low,
        high,
        h: ((high as u128) << 64) | (low as u128),
    };
}

pub(crate) fn h128_from_u128(v: u128) -> XXH128_hash_t {
    return h128_from_parts(v as u64, (v >> 64) as u64);
}

/// Multiplies two 64-bit integers and folds the 128-bit product to 64 bits by xor-ing the high and low halves.
pub fn XXH_mul_64_to_128_fold_64(lhs: xxh_u64, rhs: xxh_u64) -> xxh_u64 {
    let t = (lhs as u128).wrapping_mul(rhs as u128);
    let low = t as u64;
    let high = (t >> 64) as u64;
    return low ^ high;
}

/// Computes `v ^ (v >> shift)`.
pub fn XXH_xorshift_64(v: xxh_u64, shift: u32) -> xxh_u64 {
    return v ^ (v >> shift);
}

/// Fast avalanche for already-partially-mixed values.
pub fn XXH3_avalanche(h64: xxh_u64) -> xxh_u64 {
    let mut res = XXH_xorshift_64(h64, 37);
    res = res.wrapping_mul(0x165667919E3779F9);
    res = XXH_xorshift_64(res, 32);
    return res;
}

/// Stronger rrmxmx-style avalanche used when input is not pre-mixed.
pub fn XXH3_rrmxmx(h64: xxh_u64, length: xxh_u64) -> xxh_u64 {
    let mut res = h64;
    res ^= XXH_rotl64(res, 49) ^ XXH_rotl64(res, 24);
    res = res.wrapping_mul(0x9FB21C651E98DF25);
    res ^= (res >> 35).wrapping_add(length);
    res = res.wrapping_mul(0x9FB21C651E98DF25);
    return XXH_xorshift_64(res, 28);
}

fn read32_at(buf: &[u8], offset: usize) -> u32 {
    return read_le_u32(&buf[offset..]);
}

fn read64_at(buf: &[u8], offset: usize) -> u64 {
    return read_le_u64(&buf[offset..]);
}

/// XXH3 128-bit short-key path for lengths 1..=3.
pub fn XXH3_len_1to3_128b(input: &[u8], secret: &[u8], seed: xxh_u64) -> xxh_u128 {
    let length = input.len();
    let c1 = input[0];
    let c2 = input[length >> 1];
    let c3 = input[length - 1];
    let combinedl =
        ((c1 as u32) << 16) | ((c2 as u32) << 24) | (c3 as u32) | ((length as u32) << 8);
    let combinedh = XXH_rotl32(combinedl.swap_bytes(), 13);
    let bitflipl = ((read32_at(secret, 0) ^ read32_at(secret, 4)) as u64).wrapping_add(seed);
    let bitfliph = ((read32_at(secret, 8) ^ read32_at(secret, 12)) as u64).wrapping_sub(seed);
    let keyed_lo = (combinedl as u64) ^ bitflipl;
    let keyed_hi = (combinedh as u64) ^ bitfliph;
    let lo = XXH64_avalanche(keyed_lo);
    let hi = XXH64_avalanche(keyed_hi);
    return ((hi as u128) << 64) | (lo as u128);
}

/// XXH3 128-bit short-key path for lengths 4..=8.
pub fn XXH3_len_4to8_128b(input: &[u8], secret: &[u8], seed: xxh_u64) -> xxh_u128 {
    let length = input.len();
    let mut seed = seed;
    seed ^= ((seed as u32).swap_bytes() as u64) << 32;

    let input_lo = read32_at(input, 0) as u64;
    let input_hi = read32_at(input, length - 4) as u64;
    let input_64 = input_lo.wrapping_add(input_hi << 32);
    let bitflip = (read64_at(secret, 16) ^ read64_at(secret, 24)).wrapping_add(seed);
    let keyed = input_64 ^ bitflip;

    let multiplier = (XXH_PRIME64_1 as u128).wrapping_add((length as u128) << 2);
    let product = (keyed as u128).wrapping_mul(multiplier);
    let mut low = product as u64;
    let mut high = (product >> 64) as u64;
    high = high.wrapping_add(low << 1);
    low ^= high >> 3;
    low = XXH_xorshift_64(low, 35);
    low = low.wrapping_mul(0x9FB21C651E98DF25);
    low = XXH_xorshift_64(low, 28);
    high = XXH3_avalanche(high);
    return ((high as u128) << 64) | (low as u128);
}

/// XXH3 128-bit short-key path for lengths 9..=16.
pub fn XXH3_len_9to16_128b(input: &[u8], secret: &[u8], seed: xxh_u64) -> xxh_u128 {
    let length = input.len() as u64;
    let bitflipl = (read64_at(secret, 32) ^ read64_at(secret, 40)).wrapping_sub(seed);
    let bitfliph = (read64_at(secret, 48) ^ read64_at(secret, 56)).wrapping_add(seed);
    let input_lo = read64_at(input, 0);
    let mut input_hi = read64_at(input, input.len() - 8);

    let product = (input_lo ^ input_hi ^ bitflipl) as u128;
    let product = product.wrapping_mul(XXH_PRIME64_1 as u128);
    let mut m_low = product as u64;
    let mut m_high = (product >> 64) as u64;
    m_low = m_low.wrapping_add((length - 1) << 54);
    input_hi ^= bitfliph;
    let high_add =
        input_hi.wrapping_add(((input_hi as u32) as u64).wrapping_mul((XXH_PRIME32_2 - 1) as u64));
    m_high = m_high.wrapping_add(high_add);
    m_low ^= m_high.swap_bytes();

    let h_product = (m_low as u128).wrapping_mul(XXH_PRIME64_2 as u128);
    let mut h_low = h_product as u64;
    let mut h_high = (h_product >> 64) as u64;
    h_high = h_high.wrapping_add(m_high.wrapping_mul(XXH_PRIME64_2));
    h_low = XXH3_avalanche(h_low);
    h_high = XXH3_avalanche(h_high);
    return ((h_high as u128) << 64) | (h_low as u128);
}

/// XXH3 128-bit path for lengths 0..=16.
pub fn XXH3_len_0to16_128b(input: &[u8], secret: &[u8], seed: xxh_u64) -> xxh_u128 {
    let length = input.len();
    if length > 8 {
        return XXH3_len_9to16_128b(input, secret, seed);
    }
    if length >= 4 {
        return XXH3_len_4to8_128b(input, secret, seed);
    }
    if length > 0 {
        return XXH3_len_1to3_128b(input, secret, seed);
    }
    let bitflipl = read64_at(secret, 64) ^ read64_at(secret, 72);
    let bitfliph = read64_at(secret, 80) ^ read64_at(secret, 88);
    let lo = XXH64_avalanche(seed ^ bitflipl);
    let hi = XXH64_avalanche(seed ^ bitfliph);
    return ((hi as u128) << 64) | (lo as u128);
}

/// Mixes two 16-byte inputs into a 128-bit accumulator.
pub fn XXH128_mix32B(
    acc: xxh_u128,
    input_1: &[u8],
    input_2: &[u8],
    secret: &[u8],
    seed: xxh_u64,
) -> xxh_u128 {
    let mut low = acc as u64;
    let mut high = (acc >> 64) as u64;
    low = low.wrapping_add(XXH3_mix16B(input_1, &secret[0..], seed));
    low ^= read64_at(input_2, 0).wrapping_add(read64_at(input_2, 8));
    high = high.wrapping_add(XXH3_mix16B(input_2, &secret[16..], seed));
    high ^= read64_at(input_1, 0).wrapping_add(read64_at(input_1, 8));
    return ((high as u128) << 64) | (low as u128);
}

/// XXH3 128-bit path for lengths 17..=128.
/// Uses `XXH128_mix32B` to mix 32-byte input chunks into both halves of the 128-bit accumulator, avoiding the 64-bit variant's seed-dependent multiply-by-zero multicollision weakness.
pub fn XXH3_len_17to128_128b(input: &[u8], secret: &[u8], seed: xxh_u64) -> xxh_u128 {
    let length = input.len();
    let mut acc = ((length as u64).wrapping_mul(XXH_PRIME64_1)) as u128;

    if length > 96 {
        acc = XXH128_mix32B(
            acc,
            &input[48..],
            &input[length - 64..],
            &secret[96..],
            seed,
        );
    }
    if length > 64 {
        acc = XXH128_mix32B(
            acc,
            &input[32..],
            &input[length - 48..],
            &secret[64..],
            seed,
        );
    }
    if length > 32 {
        acc = XXH128_mix32B(
            acc,
            &input[16..],
            &input[length - 32..],
            &secret[32..],
            seed,
        );
    }
    acc = XXH128_mix32B(acc, input, &input[length - 16..], secret, seed);

    let mut low = acc as u64;
    let mut high = (acc >> 64) as u64;
    let h_low = low.wrapping_add(high);
    let length_u = length as u64;
    let mut h_high = low
        .wrapping_mul(XXH_PRIME64_1)
        .wrapping_add(high.wrapping_mul(XXH_PRIME64_4))
        .wrapping_add(length_u.wrapping_sub(seed).wrapping_mul(XXH_PRIME64_2));
    low = XXH3_avalanche(h_low);
    high = 0u64.wrapping_sub(XXH3_avalanche(h_high));
    h_high = high;
    return ((h_high as u128) << 64) | (low as u128);
}

/// XXH3 128-bit path for lengths 129..=240.
pub fn XXH3_len_129to240_128b(input: &[u8], secret: &[u8], seed: xxh_u64) -> xxh_u128 {
    let length = input.len();
    let mut acc = ((length as u64).wrapping_mul(XXH_PRIME64_1)) as u128;
    let nb_rounds = length / 32;

    for i in 0..4 {
        acc = XXH128_mix32B(
            acc,
            &input[32 * i..],
            &input[32 * i + 16..],
            &secret[32 * i..],
            seed,
        );
    }
    let mut low = acc as u64;
    let mut high = (acc >> 64) as u64;
    low = XXH3_avalanche(low);
    high = XXH3_avalanche(high);
    acc = ((high as u128) << 64) | (low as u128);

    for i in 4..nb_rounds {
        acc = XXH128_mix32B(
            acc,
            &input[32 * i..],
            &input[32 * i + 16..],
            &secret[3 + 32 * (i - 4)..],
            seed,
        );
    }
    acc = XXH128_mix32B(
        acc,
        &input[length - 16..],
        &input[length - 32..],
        &secret[XXH3_SECRET_SIZE_MIN - XXH3_MIDSIZE_LASTOFFSET - 16..],
        0u64.wrapping_sub(seed),
    );

    low = acc as u64;
    high = (acc >> 64) as u64;
    let length_u = length as u64;
    let h_low = low.wrapping_add(high);
    let t1 = low.wrapping_mul(XXH_PRIME64_1) as u128;
    let t2 = high.wrapping_mul(XXH_PRIME64_4) as u128;
    let t3 = length_u.wrapping_sub(seed).wrapping_mul(XXH_PRIME64_2) as u128;
    let h_high = t1.wrapping_add(t2).wrapping_add(t3) as u64;
    let out_low = XXH3_avalanche(h_low);
    let out_high = 0u64.wrapping_sub(XXH3_avalanche(h_high));
    return ((out_high as u128) << 64) | (out_low as u128);
}

/// XXH3 initial accumulator values.
pub const XXH3_INIT_ACC: [xxh_u64; 8] = [
    XXH_PRIME32_3 as u64,
    XXH_PRIME64_1,
    XXH_PRIME64_2,
    XXH_PRIME64_3,
    XXH_PRIME64_4,
    XXH_PRIME32_2 as u64,
    XXH_PRIME64_5,
    XXH_PRIME32_1 as u64,
];

/// Offset into the secret where final accumulator merging begins.
pub const XXH_SECRET_MERGEACCS_START: usize = 11;

/// Long-input XXH3 128-bit path with direct scalar dispatch.
pub fn XXH3_hashLong_128b_internal(input: &[u8], secret: &[u8]) -> XXH3_128_hash {
    let mut acc = XXH3_INIT_ACC;
    XXH3_hashLong_internal_loop(&mut acc, input, secret);

    let length = input.len() as u64;
    let secret_size = secret.len();
    let low = XXH3_mergeAccs(
        &acc,
        &secret[XXH_SECRET_MERGEACCS_START..],
        length.wrapping_mul(XXH_PRIME64_1),
    );
    let high = XXH3_mergeAccs(
        &acc,
        &secret[secret_size - 64 - XXH_SECRET_MERGEACCS_START..],
        !(length.wrapping_mul(XXH_PRIME64_2)),
    );
    return ((high as u128) << 64) | (low as u128);
}

/// Long-input XXH3 128-bit path using the default secret.
pub fn XXH3_hashLong_128b_default(input: &[u8], _seed: xxh_u64, _secret: &[u8]) -> XXH3_128_hash {
    return XXH3_hashLong_128b_internal(input, &XXH3_kSecret);
}

/// Long-input XXH3 128-bit path using a caller-supplied secret.
pub fn XXH3_hashLong_128b_withSecret(input: &[u8], _seed: xxh_u64, secret: &[u8]) -> XXH3_128_hash {
    return XXH3_hashLong_128b_internal(input, secret);
}

/// Long-input XXH3 128-bit path with a seed, generating a custom secret when the seed is nonzero.
pub fn XXH3_hashLong_128b_withSeed_internal(
    input: &[u8],
    seed: xxh_u64,
    _secret: &[u8],
) -> XXH3_128_hash {
    if seed == 0 {
        return XXH3_hashLong_128b_internal(input, &XXH3_kSecret);
    }
    let mut secret = [0u8; XXH_SECRET_DEFAULT_SIZE];
    XXH3_init_custom_secret(&mut secret, seed);
    return XXH3_hashLong_128b_internal(input, &secret);
}

/// Long-input XXH3 128-bit path with a seed.
pub fn XXH3_hashLong_128b_withSeed(input: &[u8], seed: xxh_u64, secret: &[u8]) -> XXH3_128_hash {
    return XXH3_hashLong_128b_withSeed_internal(input, seed, secret);
}

/// Procedure type of the long-input 128-bit hash implementations.
pub type XXH3_hashLong128_f = fn(&[u8], xxh_u64, &[u8]) -> XXH3_128_hash;

/// Dispatches an XXH3 128-bit hash by input length between the short/midsize formulas and the supplied long-input procedure.
pub fn XXH3_128bits_internal(
    input: &[u8],
    seed: xxh_u64,
    secret: &[u8],
    f_hl128: XXH3_hashLong128_f,
) -> XXH3_128_hash {
    assert!(secret.len() >= XXH3_SECRET_SIZE_MIN);
    let length = input.len();
    if length <= 16 {
        return XXH3_len_0to16_128b(input, secret, seed);
    }
    if length <= 128 {
        return XXH3_len_17to128_128b(input, secret, seed);
    }
    if length <= XXH3_MIDSIZE_MAX {
        return XXH3_len_129to240_128b(input, secret, seed);
    }
    return f_hl128(input, seed, secret);
}

/// One-shot XXH3 128-bit hash with the default secret and seed 0.
pub fn XXH3_128_default(input: &[u8]) -> XXH3_128_hash {
    return XXH3_128bits_internal(input, 0, &XXH3_kSecret, XXH3_hashLong_128b_default);
}

/// One-shot XXH3 128-bit hash with a seed.
pub fn XXH3_128_with_seed(input: &[u8], seed: xxh_u64) -> XXH3_128_hash {
    return XXH3_128bits_internal(input, seed, &XXH3_kSecret, XXH3_hashLong_128b_withSeed);
}

/// One-shot XXH3 128-bit hash with a custom secret.
pub fn XXH3_128_with_secret(input: &[u8], secret: &[u8]) -> XXH3_128_hash {
    return XXH3_128bits_internal(input, 0, secret, XXH3_hashLong_128b_withSecret);
}

///
pub fn XXH3_128(input: &[u8]) -> XXH3_128_hash {
    return XXH3_128_default(input);
}

/// XXH3 64-bit short-key path for lengths 1..=3.
pub fn XXH3_len_1to3_64b(input: &[u8], secret: &[u8], seed: xxh_u64) -> xxh_u64 {
    let length = input.len() as u32;
    assert!(!input.is_empty());
    assert!((1..=3).contains(&length));
    assert!(!secret.is_empty());

    let c1 = input[0] as u32;
    let c2 = input[(length >> 1) as usize] as u32;
    let c3 = input[(length - 1) as usize] as u32;
    let combined = (c1 << 16) | (c2 << 24) | c3 | (length << 8);
    let bitflip = ((read32_at(secret, 0) ^ read32_at(secret, 4)) as u64).wrapping_add(seed);
    let keyed = (combined as u64) ^ bitflip;
    return XXH64_avalanche(keyed);
}

/// XXH3 64-bit short-key path for lengths 4..=8.
pub fn XXH3_len_4to8_64b(input: &[u8], secret: &[u8], seed: xxh_u64) -> xxh_u64 {
    let length = input.len() as u32;
    assert!(!input.is_empty());
    assert!((4..=8).contains(&length));
    assert!(!secret.is_empty());

    let mut seed = seed;
    seed ^= ((seed as u32).swap_bytes() as u64) << 32;

    let input1 = read32_at(input, 0);
    let input2 = read32_at(input, input.len() - 4);
    let bitflip = (read64_at(secret, 8) ^ read64_at(secret, 16)).wrapping_sub(seed);
    let input64 = (input2 as u64).wrapping_add((input1 as u64) << 32);
    let keyed = input64 ^ bitflip;
    return XXH3_rrmxmx(keyed, length as u64);
}

/// XXH3 64-bit short-key path for lengths 9..=16.
pub fn XXH3_len_9to16_64b(input: &[u8], secret: &[u8], seed: xxh_u64) -> xxh_u64 {
    let length = input.len() as u64;
    assert!(!input.is_empty());
    assert!((9..=16).contains(&length));
    assert!(!secret.is_empty());

    let bitflip1 = (read64_at(secret, 24) ^ read64_at(secret, 32)).wrapping_add(seed);
    let bitflip2 = (read64_at(secret, 40) ^ read64_at(secret, 48)).wrapping_sub(seed);
    let input_lo = read64_at(input, 0) ^ bitflip1;
    let input_hi = read64_at(input, input.len() - 8) ^ bitflip2;
    let acc = length
        .wrapping_add(input_lo.swap_bytes())
        .wrapping_add(input_hi)
        .wrapping_add(XXH_mul_64_to_128_fold_64(input_lo, input_hi));
    return XXH3_avalanche(acc);
}

/// XXH3 64-bit path for lengths 0..=16.
pub fn XXH3_len_0to16_64b(input: &[u8], secret: &[u8], seed: xxh_u64) -> xxh_u64 {
    let length = input.len() as u64;
    assert!(length <= 16);
    if length > 8 {
        return XXH3_len_9to16_64b(input, secret, seed);
    }
    if length >= 4 {
        return XXH3_len_4to8_64b(input, secret, seed);
    }
    if length > 0 {
        return XXH3_len_1to3_64b(input, secret, seed);
    }
    return XXH64_avalanche(seed ^ (read64_at(secret, 56) ^ read64_at(secret, 64)));
}

/// Mixes 16 input bytes with 16 secret bytes and folds the 128-bit product.
pub fn XXH3_mix16B(input: &[u8], secret: &[u8], seed: xxh_u64) -> xxh_u64 {
    let input_lo = read64_at(input, 0);
    let input_hi = read64_at(input, 8);
    let lo = input_lo ^ (read64_at(secret, 0).wrapping_add(seed));
    let hi = input_hi ^ (read64_at(secret, 8).wrapping_sub(seed));
    return XXH_mul_64_to_128_fold_64(lo, hi);
}

/// XXH3 64-bit path for lengths 17..=128.
/// A mid-range key uses a Mum-hash-like variant: each 16-byte input chunk is mixed with a secret chunk and its 128-bit product folded by XOR.
pub fn XXH3_len_17to128_64b(input: &[u8], secret: &[u8], seed: xxh_u64) -> xxh_u64 {
    assert!(secret.len() >= XXH3_SECRET_SIZE_MIN);
    let length = input.len();
    assert!(16 < length && length <= 128);

    let mut acc = (length as u64).wrapping_mul(XXH_PRIME64_1);
    if length > 96 {
        acc = acc.wrapping_add(XXH3_mix16B(&input[48..], &secret[96..], seed));
        acc = acc.wrapping_add(XXH3_mix16B(&input[length - 64..], &secret[112..], seed));
    }
    if length > 64 {
        acc = acc.wrapping_add(XXH3_mix16B(&input[32..], &secret[64..], seed));
        acc = acc.wrapping_add(XXH3_mix16B(&input[length - 48..], &secret[80..], seed));
    }
    if length > 32 {
        acc = acc.wrapping_add(XXH3_mix16B(&input[16..], &secret[32..], seed));
        acc = acc.wrapping_add(XXH3_mix16B(&input[length - 32..], &secret[48..], seed));
    }
    acc = acc.wrapping_add(XXH3_mix16B(input, secret, seed));
    acc = acc.wrapping_add(XXH3_mix16B(&input[length - 16..], &secret[16..], seed));
    return XXH3_avalanche(acc);
}

/// Maximum input length handled by the XXH3 midsize formulas.
pub const XXH3_MIDSIZE_MAX: usize = 240;
/// Secret offset for the first midsize round after the avalanche.
pub const XXH3_MIDSIZE_STARTOFFSET: usize = 3;
/// Secret offset used for the final midsize bytes.
pub const XXH3_MIDSIZE_LASTOFFSET: usize = 17;

/// XXH3 64-bit path for lengths 129..=240.
pub fn XXH3_len_129to240_64b(input: &[u8], secret: &[u8], seed: xxh_u64) -> xxh_u64 {
    assert!(secret.len() >= XXH3_SECRET_SIZE_MIN);
    let length = input.len();
    assert!(128 < length && length <= XXH3_MIDSIZE_MAX);

    let mut acc = (length as u64).wrapping_mul(XXH_PRIME64_1);
    let nb_rounds = length / 16;

    for i in 0..8 {
        acc = acc.wrapping_add(XXH3_mix16B(&input[16 * i..], &secret[16 * i..], seed));
    }
    acc = XXH3_avalanche(acc);
    assert!(nb_rounds >= 8);

    for i in 8..nb_rounds {
        acc = acc.wrapping_add(XXH3_mix16B(
            &input[16 * i..],
            &secret[16 * (i - 8) + XXH3_MIDSIZE_STARTOFFSET..],
            seed,
        ));
    }
    acc = acc.wrapping_add(XXH3_mix16B(
        &input[length - 16..],
        &secret[XXH3_SECRET_SIZE_MIN - XXH3_MIDSIZE_LASTOFFSET..],
        seed,
    ));
    return XXH3_avalanche(acc);
}

/// XXH3 stripe length in bytes.
pub const XXH_STRIPE_LEN: usize = 64;
/// Number of secret bytes consumed per stripe accumulation.
pub const XXH_SECRET_CONSUME_RATE: usize = 8;
/// Number of 64-bit accumulator lanes.
pub const XXH_ACC_NB: usize = XXH_STRIPE_LEN / 8;
/// Secret offset for the final stripe accumulation.
pub const XXH_SECRET_LASTACC_START: usize = 7;

/// Writes a 64-bit value in little-endian order at the start of `dst`.
pub fn XXH_writeLE64(dst: &mut [u8], v64: u64) {
    write_le_u64(dst, v64);
    return;
}

/// Procedure type for a stripe accumulation implementation.
pub type XXH3_accumulate_512_f = fn(&mut [u64], &[u8], &[u8]);
/// Procedure type for an accumulator scramble implementation.
pub type XXH3_scramble_accumulator_f = fn(&mut [u64], &[u8]);
/// Procedure type for a custom-secret initializer.
pub type XXH3_init_custom_secret_f = fn(&mut [u8], xxh_u64);

/// Scalar XXH3 stripe accumulation over 64 input bytes.
pub fn XXH3_accumulate_512_scalar(acc: &mut [u64], input: &[u8], secret: &[u8]) {
    assert!(acc.len() >= XXH_ACC_NB);
    for i in 0..XXH_ACC_NB {
        let data_val = read64_at(input, 8 * i);
        let sec = read64_at(secret, 8 * i);
        let data_key = data_val ^ sec;
        acc[i ^ 1] = acc[i ^ 1].wrapping_add(data_val);
        acc[i] = acc[i].wrapping_add(((data_key as u32) as u64).wrapping_mul(data_key >> 32));
    }
    return;
}

/// Scalar XXH3 accumulator scramble.
pub fn XXH3_scramble_accumulator_scalar(acc: &mut [u64], secret: &[u8]) {
    assert!(acc.len() >= XXH_ACC_NB);
    for i in 0..XXH_ACC_NB {
        let key64 = read64_at(secret, 8 * i);
        let mut acc64 = acc[i];
        acc64 = XXH_xorshift_64(acc64, 47);
        acc64 ^= key64;
        acc64 = acc64.wrapping_mul(XXH_PRIME32_1 as u64);
        acc[i] = acc64;
    }
    return;
}

/// Scalar generation of a seeded XXH3 secret from `XXH3_kSecret`.
pub fn XXH3_init_custom_secret_scalar(custom_secret: &mut [u8], seed64: xxh_u64) {
    let nb_rounds = XXH_SECRET_DEFAULT_SIZE / 16;
    for i in 0..nb_rounds {
        let lo = read64_at(&XXH3_kSecret, 16 * i).wrapping_add(seed64);
        let hi = read64_at(&XXH3_kSecret, 16 * i + 8).wrapping_sub(seed64);
        write_le_u64(&mut custom_secret[16 * i..], lo);
        write_le_u64(&mut custom_secret[16 * i + 8..], hi);
    }
    return;
}

///
pub fn XXH3_accumulate_512_simd_generic<const W: usize>(
    acc: &mut [u64],
    input: &[u8],
    secret: &[u8],
) {
    assert!(W == 2 || W == 4 || W == 8);
    XXH3_accumulate_512_scalar(acc, input, secret);
    return;
}

///
pub fn XXH3_scramble_accumulator_simd_generic<const W: usize>(acc: &mut [u64], secret: &[u8]) {
    assert!(W == 2 || W == 4 || W == 8);
    XXH3_scramble_accumulator_scalar(acc, secret);
    return;
}

///
pub fn XXH3_init_custom_secret_simd_generic<const W: usize>(
    custom_secret: &mut [u8],
    seed64: xxh_u64,
) {
    assert!(W == 2 || W == 4 || W == 8);
    XXH3_init_custom_secret_scalar(custom_secret, seed64);
    return;
}

/// Accumulates one stripe with the portable scalar implementation.
pub fn XXH3_accumulate_512(acc: &mut [u64], input: &[u8], secret: &[u8]) {
    XXH3_accumulate_512_scalar(acc, input, secret);
    return;
}

/// Scrambles accumulators with the portable scalar implementation.
pub fn XXH3_scramble_accumulator(acc: &mut [u64], secret: &[u8]) {
    XXH3_scramble_accumulator_scalar(acc, secret);
    return;
}

/// Generates a seeded custom secret with the portable scalar implementation.
pub fn XXH3_init_custom_secret(custom_secret: &mut [u8], seed64: xxh_u64) {
    XXH3_init_custom_secret_scalar(custom_secret, seed64);
    return;
}

///
pub const XXH_PREFETCH_DIST: usize = 320;

/// Accumulates `nb_stripes` consecutive stripes.
/// XXH3 walks the input in 64-byte stripes and consumes 8 secret bytes per stripe; `XXH3_accumulate_512` is the per-stripe mixer.
pub fn XXH3_accumulate(acc: &mut [u64], input: &[u8], secret: &[u8], nb_stripes: usize) {
    for n in 0..nb_stripes {
        XXH3_accumulate_512(
            acc,
            &input[n * XXH_STRIPE_LEN..],
            &secret[n * XXH_SECRET_CONSUME_RATE..],
        );
    }
    return;
}

/// Runs the long-input XXH3 stripe loop over the whole input.
/// Full blocks of `stripes_per_block` stripes apply one scramble between blocks; the final partial block is followed by the last-stripe accumulation using the secret offset by `XXH_SECRET_LASTACC_START`.
pub fn XXH3_hashLong_internal_loop(acc: &mut [u64], input: &[u8], secret: &[u8]) {
    let length = input.len();
    let secret_size = secret.len();
    let stripes_per_block = (secret_size - XXH_STRIPE_LEN) / XXH_SECRET_CONSUME_RATE;
    let block_len = XXH_STRIPE_LEN * stripes_per_block;
    let blocks = (length - 1) / block_len;

    for n in 0..blocks {
        XXH3_accumulate(acc, &input[n * block_len..], secret, stripes_per_block);
        XXH3_scramble_accumulator(acc, &secret[secret_size - XXH_STRIPE_LEN..]);
    }

    let stripes = ((length - 1) - (block_len * blocks)) / XXH_STRIPE_LEN;
    XXH3_accumulate(acc, &input[blocks * block_len..], secret, stripes);

    let p = &input[length - XXH_STRIPE_LEN..];
    XXH3_accumulate_512(
        acc,
        p,
        &secret[secret_size - XXH_STRIPE_LEN - XXH_SECRET_LASTACC_START..],
    );
    return;
}

/// Mixes two accumulator lanes with 16 secret bytes.
pub fn XXH3_mix2Accs(acc: &[u64], secret: &[u8]) -> xxh_u64 {
    return XXH_mul_64_to_128_fold_64(acc[0] ^ read64_at(secret, 0), acc[1] ^ read64_at(secret, 8));
}

/// Merges the eight accumulators into one 64-bit value.
pub fn XXH3_mergeAccs(acc: &[u64], secret: &[u8], start: xxh_u64) -> xxh_u64 {
    let mut result64 = start;
    for i in 0..4 {
        result64 = result64.wrapping_add(XXH3_mix2Accs(&acc[2 * i..], &secret[16 * i..]));
    }
    return XXH3_avalanche(result64);
}

/// Long-input XXH3 64-bit path with direct scalar dispatch.
pub fn XXH3_hashLong_64b_internal(input: &[u8], secret: &[u8]) -> xxh_u64 {
    let mut acc = XXH3_INIT_ACC;
    XXH3_hashLong_internal_loop(&mut acc, input, secret);
    assert!(secret.len() >= 64 + XXH_SECRET_MERGEACCS_START);
    return XXH3_mergeAccs(
        &acc,
        &secret[XXH_SECRET_MERGEACCS_START..],
        (input.len() as u64).wrapping_mul(XXH_PRIME64_1),
    );
}

/// Long-input XXH3 64-bit path using a caller-supplied secret.
pub fn XXH3_hashLong_64b_withSecret(input: &[u8], _seed64: xxh_u64, secret: &[u8]) -> xxh_u64 {
    return XXH3_hashLong_64b_internal(input, secret);
}

/// Long-input XXH3 64-bit path using the default secret.
pub fn XXH3_hashLong_64b_default(input: &[u8], _seed64: xxh_u64, _secret: &[u8]) -> xxh_u64 {
    return XXH3_hashLong_64b_internal(input, &XXH3_kSecret);
}

/// Long-input XXH3 64-bit path with a seed, generating a custom secret when the seed is nonzero.
pub fn XXH3_hashLong_64b_withSeed_internal(input: &[u8], seed: xxh_u64) -> xxh_u64 {
    if seed == 0 {
        return XXH3_hashLong_64b_internal(input, &XXH3_kSecret);
    }
    let mut secret = [0u8; XXH_SECRET_DEFAULT_SIZE];
    XXH3_init_custom_secret(&mut secret, seed);
    return XXH3_hashLong_64b_internal(input, &secret);
}

/// Long-input XXH3 64-bit path with a seed.
pub fn XXH3_hashLong_64b_withSeed(input: &[u8], seed: xxh_u64, _secret: &[u8]) -> xxh_u64 {
    return XXH3_hashLong_64b_withSeed_internal(input, seed);
}

/// Procedure type of the long-input 64-bit hash implementations.
pub type XXH3_hashLong64_f = fn(&[u8], xxh_u64, &[u8]) -> xxh_u64;

/// Dispatches an XXH3 64-bit hash by input length between the short/midsize formulas and the supplied long-input procedure.
pub fn XXH3_64bits_internal(
    input: &[u8],
    seed: xxh_u64,
    secret: &[u8],
    f_hash_long: XXH3_hashLong64_f,
) -> xxh_u64 {
    assert!(secret.len() >= XXH3_SECRET_SIZE_MIN);
    let length = input.len();
    if length <= 16 {
        return XXH3_len_0to16_64b(input, secret, seed);
    }
    if length <= 128 {
        return XXH3_len_17to128_64b(input, secret, seed);
    }
    if length <= XXH3_MIDSIZE_MAX {
        return XXH3_len_129to240_64b(input, secret, seed);
    }
    return f_hash_long(input, seed, secret);
}

/// One-shot XXH3 64-bit hash with the default secret and seed 0.
pub fn XXH3_64_default(input: &[u8]) -> xxh_u64 {
    return XXH3_64bits_internal(input, 0, &XXH3_kSecret, XXH3_hashLong_64b_default);
}

/// One-shot XXH3 64-bit hash with a seed.
pub fn XXH3_64_with_seed(input: &[u8], seed: xxh_u64) -> xxh_u64 {
    return XXH3_64bits_internal(input, seed, &XXH3_kSecret, XXH3_hashLong_64b_withSeed);
}

/// One-shot XXH3 64-bit hash with a custom secret.
pub fn XXH3_64_with_secret(input: &[u8], secret: &[u8]) -> xxh_u64 {
    return XXH3_64bits_internal(input, 0, secret, XXH3_hashLong_64b_withSecret);
}

///
pub fn XXH3_64(input: &[u8]) -> xxh_u64 {
    return XXH3_64_default(input);
}
