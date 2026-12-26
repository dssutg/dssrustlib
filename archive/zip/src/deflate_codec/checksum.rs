//! CRC-32 (IEEE) and Adler-32 checksums used by gzip and zlib.
//! These mirror `core:hash`'s `crc32` and `adler32`; the SIMD hardware paths are replaced by the equivalent scalar algorithms.

/// adler32 updates the Adler-32 checksum `seed` with `data`.
pub fn adler32(data: &[u8], seed: u32) -> u32 {
    const ADLER_CONST: u64 = 65521;
    let mut a: u64 = (seed as u64) & 0xFFFF;
    let mut b: u64 = (seed as u64) >> 16;
    for value in data {
        a += *value as u64;
        b += a;
    }
    a %= ADLER_CONST;
    b %= ADLER_CONST;
    return ((b as u32) << 16) | a as u32;
}

// crc32_table builds the reflected IEEE CRC-32 table once.
fn crc32_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i: u32 = 0;
    while i < 256 {
        let mut c: u32 = i;
        let mut k = 0;
        while k < 8 {
            if c & 1 != 0 {
                c = 0xEDB8_8320 ^ (c >> 1);
            } else {
                c >>= 1;
            }
            k += 1;
        }
        table[i as usize] = c;
        i += 1;
    }
    return table;
}

/// crc32 updates the IEEE CRC-32 checksum `seed` with `data`.
pub fn crc32(data: &[u8], seed: u32) -> u32 {
    let table = crc32_table();
    let mut crc = seed ^ 0xFFFF_FFFF;
    for value in data {
        let index = ((crc ^ *value as u32) & 0xFF) as usize;
        crc = table[index] ^ (crc >> 8);
    }
    return crc ^ 0xFFFF_FFFF;
}
