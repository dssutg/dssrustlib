//! CRC32 and CRC64-XZ helpers used by xz headers, indices and block checks.
#![allow(non_camel_case_types, non_upper_case_globals)]

const fn make_crc64_table() -> [u64; 256] {
    let poly: u64 = 0xC96C_5795_D787_0F42;
    let mut table = [0u64; 256];
    let mut i: usize = 0;
    while i < 256 {
        let mut r = i as u64;
        let mut bit: usize = 0;
        while bit < 8 {
            if (r & 1) != 0 {
                r = (r >> 1) ^ poly;
            } else {
                r >>= 1;
            }
            bit += 1;
        }
        table[i] = r;
        i += 1;
    }
    return table;
}

const CRC64_XZ_TABLE: [u64; 256] = make_crc64_table();

const fn make_crc32_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i: usize = 0;
    while i < 256 {
        let mut r = i as u32;
        let mut bit: usize = 0;
        while bit < 8 {
            if (r & 1) != 0 {
                r = (r >> 1) ^ 0xEDB8_8320;
            } else {
                r >>= 1;
            }
            bit += 1;
        }
        table[i] = r;
        i += 1;
    }
    return table;
}

const CRC32_TABLE: [u32; 256] = make_crc32_table();

/// Standard CRC32 (reflected polynomial 0xEDB88320).
pub fn crc32(data: &[u8], seed: u32) -> u32 {
    let mut crc = !seed;
    let mut i: usize = 0;
    while i < data.len() {
        let index = ((crc ^ data[i] as u32) & 0xFF) as usize;
        crc = (crc >> 8) ^ CRC32_TABLE[index];
        i += 1;
    }
    return !crc;
}

/// CRC64-XZ, the reflected ECMA-182 CRC used by xz.
pub fn crc64_xz(data: &[u8], seed: u64) -> u64 {
    let mut crc = !seed;
    let mut i: usize = 0;
    while i < data.len() {
        let index = ((crc ^ data[i] as u64) & 0xFF) as usize;
        crc = (crc >> 8) ^ CRC64_XZ_TABLE[index];
        i += 1;
    }
    return !crc;
}
