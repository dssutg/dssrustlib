// `#hash("abc", "adler32")`) are compiler features, not package procedures. Their vector assertions are already covered by the direct calls above them; the `fnv32`/`fnv64` alias checks are kept as explicit calls to those alias procedures. - Random data and seeds in the length/copy tests came from core:math/rand's default generator. Safe Rust cannot alias a `&mut [u8]` and a `&[u8]`, so the overlapping cases call `crc32_copy_within`, which performs the same CRC-then-memmove sequence on one buffer and offsets.

use crate::*;

struct V16 {
    s: &'static [u8],
    h: u16,
}

struct V32 {
    s: &'static [u8],
    h: u32,
}

struct V64 {
    s: &'static [u8],
    h: u64,
}

fn test_rng_next_u64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e3779b97f4a7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    return z ^ (z >> 31);
}

fn test_rng_next_u32(state: &mut u64) -> u32 {
    let v = test_rng_next_u64(state);
    return (v >> 32) as u32;
}

#[test]
fn test_adler32_vectors() {
    let vectors: [V32; 6] = [
        V32 {
            s: b"",
            h: 0x00000001,
        },
        V32 {
            s: b"a",
            h: 0x00620062,
        },
        V32 {
            s: b"abc",
            h: 0x024d0127,
        },
        V32 {
            s: b"Hello",
            h: 0x058c01f5,
        },
        V32 {
            s: b"world",
            h: 0x06a60229,
        },
        V32 {
            s: b"Hello, world!",
            h: 0x205e048a,
        },
    ];

    for i in 0..vectors.len() {
        let adler = adler32(vectors[i].s, 1);
        assert!(
            adler == vectors[i].h,
            "[ADLER-32({:?})] expected 0x{:08x}, got 0x{:08x}",
            vectors[i].s,
            vectors[i].h,
            adler
        );
    }
    return;
}

fn adler32_reference(data: &[u8], seed: u32) -> u32 {
    let mut a: u64 = (seed & 0xFFFF) as u64;
    let mut b: u64 = (seed >> 16) as u64;
    for i in 0..data.len() {
        a = (a + data[i] as u64) % 65521;
        b = (b + a) % 65521;
    }
    return ((b as u32) << 16) | (a as u32);
}

#[test]
fn test_adler32_lengths() {
    let mut state: u64 = 0x9e3779b97f4a7c15;
    let mut data = vec![0u8; 3 * 65536 + 64];
    for i in 0..data.len() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        data[i] = (state >> 32) as u8;
    }

    for n in 0..600 {
        for offset in 0..3 {
            let chunk = &data[offset..offset + n];
            assert!(
                adler32(chunk, 1) == adler32_reference(chunk, 1),
                "adler32 of {} bytes at offset {}",
                n,
                offset
            );
        }
    }

    let seeds: [u32; 3] = [1, 0x12345678, 0xfff0fff0];
    let lengths: [usize; 10] = [
        5551,
        5552,
        5553,
        65535,
        65536,
        65537,
        65551,
        65552,
        2 * 65536 + 7,
        data.len(),
    ];
    for l in 0..lengths.len() {
        let n = lengths[l];
        for s in 0..seeds.len() {
            let seed = seeds[s];
            assert!(
                adler32(&data[..n], seed) == adler32_reference(&data[..n], seed),
                "adler32 of {} bytes with seed 0x{:08x}",
                n,
                seed
            );
        }
    }

    let mut ones = vec![0u8; 3 * 65536 + 5];
    ones.fill(0xff);
    for s in 0..seeds.len() {
        let seed = seeds[s];
        assert!(
            adler32(&ones, seed) == adler32_reference(&ones, seed),
            "adler32 of {} 0xFF bytes with seed 0x{:08x}",
            ones.len(),
            seed
        );
    }
    return;
}

#[test]
fn test_djb2_vectors() {
    let vectors: [V32; 6] = [
        V32 { s: b"", h: 5381 },
        V32 {
            s: b"a",
            h: 0x0002b606,
        },
        V32 {
            s: b"abc",
            h: 0x0b885c8b,
        },
        V32 {
            s: b"Hello",
            h: 0x0d4f2079,
        },
        V32 {
            s: b"world",
            h: 0x10a7356d,
        },
        V32 {
            s: b"Hello, world!",
            h: 0xe18796ae,
        },
    ];

    for i in 0..vectors.len() {
        let got = djb2(vectors[i].s, 5381);
        assert!(
            got == vectors[i].h,
            "[DJB-2({:?})] expected 0x{:08x}, got 0x{:08x}",
            vectors[i].s,
            vectors[i].h,
            got
        );
    }
    return;
}

#[test]
fn test_fnv32_vectors() {
    let vectors: [V32; 6] = [
        V32 {
            s: b"",
            h: 0x811c9dc5,
        },
        V32 {
            s: b"a",
            h: 0x050c5d7e,
        },
        V32 {
            s: b"abc",
            h: 0x439c2f4b,
        },
        V32 {
            s: b"Hello",
            h: 0x3726bd47,
        },
        V32 {
            s: b"world",
            h: 0x9b8e862f,
        },
        V32 {
            s: b"Hello, world!",
            h: 0xe84ead66,
        },
    ];

    for i in 0..vectors.len() {
        let fnv = fnv32_no_a(vectors[i].s, 0x811c9dc5);
        assert!(
            fnv == vectors[i].h,
            "[FNV-32({:?})] expected 0x{:08x}, got 0x{:08x}",
            vectors[i].s,
            vectors[i].h,
            fnv
        );
        let alias = fnv32(vectors[i].s, 0x811c9dc5);
        assert!(
            alias == vectors[i].h,
            "[FNV-32 alias({:?})] expected 0x{:08x}, got 0x{:08x}",
            vectors[i].s,
            vectors[i].h,
            alias
        );
    }
    return;
}

#[test]
fn test_fnv64_vectors() {
    let vectors: [V64; 6] = [
        V64 {
            s: b"",
            h: 0xcbf29ce484222325,
        },
        V64 {
            s: b"a",
            h: 0xaf63bd4c8601b7be,
        },
        V64 {
            s: b"abc",
            h: 0xd8dcca186bafadcb,
        },
        V64 {
            s: b"Hello",
            h: 0xfa365282a44c0ba7,
        },
        V64 {
            s: b"world",
            h: 0x3ec0cf0cc4a6540f,
        },
        V64 {
            s: b"Hello, world!",
            h: 0x6519bd6389aaa166,
        },
    ];

    for i in 0..vectors.len() {
        let fnv = fnv64_no_a(vectors[i].s, 0xcbf29ce484222325);
        assert!(
            fnv == vectors[i].h,
            "[FNV-64({:?})] expected 0x{:016x}, got 0x{:016x}",
            vectors[i].s,
            vectors[i].h,
            fnv
        );
        let alias = fnv64(vectors[i].s, 0xcbf29ce484222325);
        assert!(
            alias == vectors[i].h,
            "[FNV-64 alias({:?})] expected 0x{:016x}, got 0x{:016x}",
            vectors[i].s,
            vectors[i].h,
            alias
        );
    }
    return;
}

#[test]
fn test_fnv32a_vectors() {
    let vectors: [V32; 6] = [
        V32 {
            s: b"",
            h: 0x811c9dc5,
        },
        V32 {
            s: b"a",
            h: 0xe40c292c,
        },
        V32 {
            s: b"abc",
            h: 0x1a47e90b,
        },
        V32 {
            s: b"Hello",
            h: 0xf55c314b,
        },
        V32 {
            s: b"world",
            h: 0x37a3e893,
        },
        V32 {
            s: b"Hello, world!",
            h: 0xed90f094,
        },
    ];

    for i in 0..vectors.len() {
        let fnv = fnv32a(vectors[i].s, 0x811c9dc5);
        assert!(
            fnv == vectors[i].h,
            "[FNV-32a({:?})] expected 0x{:08x}, got 0x{:08x}",
            vectors[i].s,
            vectors[i].h,
            fnv
        );
    }
    return;
}

#[test]
fn test_fnv64a_vectors() {
    let vectors: [V64; 6] = [
        V64 {
            s: b"",
            h: 0xcbf29ce484222325,
        },
        V64 {
            s: b"a",
            h: 0xaf63dc4c8601ec8c,
        },
        V64 {
            s: b"abc",
            h: 0xe71fa2190541574b,
        },
        V64 {
            s: b"Hello",
            h: 0x63f0bfacf2c00f6b,
        },
        V64 {
            s: b"world",
            h: 0x4f59ff5e730c8af3,
        },
        V64 {
            s: b"Hello, world!",
            h: 0x38d1334144987bf4,
        },
    ];

    for i in 0..vectors.len() {
        let fnv = fnv64a(vectors[i].s, 0xcbf29ce484222325);
        assert!(
            fnv == vectors[i].h,
            "[FNV-64a({:?})] expected 0x{:016x}, got 0x{:016x}",
            vectors[i].s,
            vectors[i].h,
            fnv
        );
    }
    return;
}

#[test]
fn test_crc32_vectors() {
    let vectors: [V32; 6] = [
        V32 {
            s: b"",
            h: 0x00000000,
        },
        V32 {
            s: b"a",
            h: 0xe8b7be43,
        },
        V32 {
            s: b"abc",
            h: 0x352441c2,
        },
        V32 {
            s: b"Hello",
            h: 0xf7d18982,
        },
        V32 {
            s: b"world",
            h: 0x3a771143,
        },
        V32 {
            s: b"Hello, world!",
            h: 0xebe6c6e6,
        },
    ];

    for i in 0..vectors.len() {
        let crc = crc32(vectors[i].s, 0);
        assert!(
            crc == vectors[i].h,
            "[CRC-32({:?})] expected 0x{:08x}, got 0x{:08x}",
            vectors[i].s,
            vectors[i].h,
            crc
        );
    }
    return;
}

fn crc32_bitwise(data: &[u8], seed: u32) -> u32 {
    let mut crc = !seed;
    for i in 0..data.len() {
        crc ^= data[i] as u32;
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xedb88320;
            } else {
                crc >>= 1;
            }
        }
    }
    return !crc;
}

#[test]
fn test_crc32_lengths() {
    let mut rng: u64 = 0x123456789abcdef0;
    let mut data = vec![0u8; 4096 + 16];
    for i in 0..data.len() {
        data[i] = test_rng_next_u32(&mut rng) as u8;
    }

    for length in 0..=1100 {
        for offset in 0..16 {
            let seed = if offset & 1 != 0 {
                test_rng_next_u32(&mut rng)
            } else {
                0
            };
            let input = &data[offset..offset + length];
            let got = crc32(input, seed);
            let want = crc32_bitwise(input, seed);
            assert!(
                got == want,
                "CRC-32 length {}, offset {}, seed 0x{:08x}: expected 0x{:08x}, got 0x{:08x}",
                length,
                offset,
                seed,
                want,
                got
            );
        }
    }

    let whole = crc32(&data, 0);
    assert!(
        whole == crc32_bitwise(&data, 0),
        "CRC-32 whole expected 0x{:08x}, got 0x{:08x}",
        crc32_bitwise(&data, 0),
        whole
    );
    let prefix = crc32(&data[..1234], 0);
    assert!(
        crc32(&data[1234..], prefix) == whole,
        "CRC-32 incremental expected 0x{:08x}, got 0x{:08x}",
        whole,
        crc32(&data[1234..], prefix)
    );
    return;
}

#[test]
fn test_crc32_combine() {
    let mut rng: u64 = 0x23456789abcdef01;
    let mut data = vec![0u8; 3000];
    for i in 0..data.len() {
        data[i] = test_rng_next_u32(&mut rng) as u8;
    }

    let whole = crc32(&data, 0);
    let splits: [usize; 10] = [0, 1, 15, 16, 17, 64, 255, 1024, 2999, 3000];
    for i in 0..splits.len() {
        let split = splits[i];
        let a = crc32(&data[..split], 0);
        let b = crc32(&data[split..], 0);
        let got = crc32_combine(a, b, (data.len() - split) as i64);
        assert!(
            got == whole,
            "crc32_combine at split {}: expected 0x{:08x}, got 0x{:08x}",
            split,
            whole,
            got
        );
    }
    assert!(
        crc32_combine(0x352441c2, 0, 0) == 0x352441c2,
        "crc32_combine identity failed"
    );
    return;
}

#[test]
fn test_crc32_copy() {
    let mut rng: u64 = 0x3456789abcdef012;
    let mut src = vec![0u8; 4096 + 16];
    let mut dst = vec![0u8; 4096 + 32];
    for i in 0..src.len() {
        src[i] = test_rng_next_u32(&mut rng) as u8;
    }

    for length in 0..=1100 {
        for offset in 0..16 {
            let seed = if offset & 1 != 0 {
                test_rng_next_u32(&mut rng)
            } else {
                0
            };
            for extra in -1i32..=1 {
                let signed_size = length as i32 + extra;
                let size: usize = if signed_size > 0 {
                    signed_size as usize
                } else {
                    0
                };
                let start = (offset * 5) % 16;
                let n = if size < length { size } else { length };
                for j in 0..start + size + 1 {
                    dst[j] = 0xa5;
                }
                let got: u32;
                {
                    let output = &mut dst[start..start + size];
                    let input = &src[offset..offset + length];
                    got = crc32_copy(output, input, seed);
                }
                let want = crc32(&src[offset..offset + n], seed);
                assert!(
                    got == want,
                    "crc32_copy length {}, offset {}, size {}: expected 0x{:08x}, got 0x{:08x}",
                    length,
                    offset,
                    size,
                    want,
                    got
                );
                for j in 0..n {
                    assert!(
                        dst[start + j] == src[offset + j],
                        "crc32_copy length {}, offset {}, size {}: data differs at {}",
                        length,
                        offset,
                        size,
                        j
                    );
                }
                assert!(
                    dst[start + n] == 0xa5,
                    "crc32_copy length {}, offset {}, size {}: wrote past the copy",
                    length,
                    offset,
                    size
                );
            }
        }
    }

    let mut running: u32 = 0;
    let mut p = 0;
    while p < src.len() {
        let mut remaining = src.len() - p;
        if remaining > 777 {
            remaining = 777;
        }
        running = crc32_copy(&mut dst[p..p + remaining], &src[p..p + remaining], running);
        p += 777;
    }
    assert!(
        running == crc32(&src, 0),
        "crc32_copy running expected 0x{:08x}, got 0x{:08x}",
        crc32(&src, 0),
        running
    );
    assert!(
        dst[..src.len()] == src[..],
        "crc32_copy running: destination data differs"
    );

    let mut buf = vec![0u8; 3000];
    let shifts: [isize; 9] = [-1000, -999, -17, -1, 0, 1, 17, 999, 1000];
    for s in 0..shifts.len() {
        let shift = shifts[s];
        let buf_len = buf.len();
        buf.copy_from_slice(&src[..buf_len]);
        let dst_start = (1000 + shift) as usize;
        let got = crc32_copy_within(&mut buf, dst_start, 1000, 1000, 0);
        let want = crc32(&src[1000..2000], 0);
        assert!(
            got == want,
            "crc32_copy overlap shift {}: expected 0x{:08x}, got 0x{:08x}",
            shift,
            want,
            got
        );
        for j in 0..1000 {
            assert!(
                buf[dst_start + j] == src[1000 + j],
                "crc32_copy overlap shift {}: data differs at {}",
                shift,
                j
            );
        }
    }
    return;
}

#[test]
fn test_crc64_vectors() {
    struct V64_4 {
        s: &'static [u8],
        h: [u64; 4],
    }
    let vectors: [V64_4; 2] = [
        V64_4 {
            s: b"123456789",
            h: [
                0x6c40df5f0b497347,
                0x995dc9bbdf1939fa,
                0x46a5a9388a5beffe,
                0xb90956c775a41001,
            ],
        },
        V64_4 {
            s: b"This is a test of the emergency broadcast system.",
            h: [
                0x344fe1d09c983d13,
                0x27db187fc15bbc72,
                0x187184d744afc49e,
                0xe7fcf1006b503b61,
            ],
        },
    ];

    for i in 0..vectors.len() {
        let b = vectors[i].s;
        let ecma = crc64_ecma_182(b, 0);
        let xz = crc64_xz(b, 0);
        let iso = crc64_iso_3306(b, 0);
        let iso2 = crc64_iso_3306_inverse(b, 0);
        assert!(
            ecma == vectors[i].h[0],
            "[CRC-64 ECMA] expected 0x{:016x}, got 0x{:016x}",
            vectors[i].h[0],
            ecma
        );
        assert!(
            xz == vectors[i].h[1],
            "[CRC-64 XZ] expected 0x{:016x}, got 0x{:016x}",
            vectors[i].h[1],
            xz
        );
        assert!(
            iso == vectors[i].h[2],
            "[CRC-64 ISO 3306] expected 0x{:016x}, got 0x{:016x}",
            vectors[i].h[2],
            iso
        );
        assert!(
            iso2 == vectors[i].h[3],
            "[~CRC-64 ISO 3306] expected 0x{:016x}, got 0x{:016x}",
            vectors[i].h[3],
            iso2
        );
    }
    return;
}

fn crc64_xz_bitwise(data: &[u8], seed: u64) -> u64 {
    let mut crc = !seed;
    for i in 0..data.len() {
        crc ^= data[i] as u64;
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xc96c5795d7870f42;
            } else {
                crc >>= 1;
            }
        }
    }
    return !crc;
}

#[test]
fn test_crc64_xz_lengths() {
    let mut rng: u64 = 0x456789abcdef0123;
    let mut data = vec![0u8; 4096 + 16];
    for i in 0..data.len() {
        data[i] = test_rng_next_u32(&mut rng) as u8;
    }

    for length in 0..=1100 {
        for offset in 0..16 {
            let seed = if offset & 1 != 0 {
                test_rng_next_u64(&mut rng)
            } else {
                0
            };
            let input = &data[offset..offset + length];
            let got = crc64_xz(input, seed);
            let want = crc64_xz_bitwise(input, seed);
            assert!(
                got == want,
                "CRC-64/XZ length {}, offset {}, seed 0x{:016x}: expected 0x{:016x}, got 0x{:016x}",
                length,
                offset,
                seed,
                want,
                got
            );
        }
    }

    let whole = crc64_xz(&data, 0);
    assert!(
        whole == crc64_xz_bitwise(&data, 0),
        "CRC-64/XZ whole expected 0x{:016x}, got 0x{:016x}",
        crc64_xz_bitwise(&data, 0),
        whole
    );
    let prefix = crc64_xz(&data[..1234], 0);
    assert!(
        crc64_xz(&data[1234..], prefix) == whole,
        "CRC-64/XZ incremental expected 0x{:016x}, got 0x{:016x}",
        whole,
        crc64_xz(&data[1234..], prefix)
    );
    return;
}

#[test]
fn test_murmur32_vectors() {
    let vectors: [V32; 6] = [
        V32 {
            s: b"",
            h: 0xebb6c228,
        },
        V32 {
            s: b"a",
            h: 0x7fa09ea6,
        },
        V32 {
            s: b"abc",
            h: 0xc84a62dd,
        },
        V32 {
            s: b"Hello",
            h: 0xec73fdbe,
        },
        V32 {
            s: b"world",
            h: 0xd7f8a5f2,
        },
        V32 {
            s: b"Hello, world!",
            h: 0x24884cba,
        },
    ];

    for i in 0..vectors.len() {
        let got = murmur32(vectors[i].s, 0x9747b28c);
        assert!(
            got == vectors[i].h,
            "[MURMUR-32({:?})] expected 0x{:08x}, got 0x{:08x}",
            vectors[i].s,
            vectors[i].h,
            got
        );
    }
    return;
}

#[test]
fn test_murmur64_vectors() {
    let vectors: [V64; 6] = [
        V64 {
            s: b"",
            h: 0x8397626cd6895052,
        },
        V64 {
            s: b"a",
            h: 0xe96b6245652273ae,
        },
        V64 {
            s: b"abc",
            h: 0xa9316c8740c81414,
        },
        V64 {
            s: b"Hello",
            h: 0x89cc3a85a7045a4f,
        },
        V64 {
            s: b"world",
            h: 0xf030e222b1f740f6,
        },
        V64 {
            s: b"Hello, world!",
            h: 0x710583fa7f802a84,
        },
    ];

    for i in 0..vectors.len() {
        let got = murmur64a(vectors[i].s, 0x9747b28c);
        assert!(
            got == vectors[i].h,
            "[MURMUR-64({:?})] expected 0x{:016x}, got 0x{:016x}",
            vectors[i].s,
            vectors[i].h,
            got
        );
    }
    return;
}

#[test]
fn test_crc16_ccitt_0x1021_vectors() {
    let vectors: [V16; 6] = [
        V16 { s: b"", h: 0x0000 },
        V16 {
            s: b"abc",
            h: 0x9dd6,
        },
        V16 {
            s: b"Hello",
            h: 0xcbd6,
        },
        V16 {
            s: b"world",
            h: 0x2363,
        },
        V16 {
            s: b"Hello, world!",
            h: 0x7ade,
        },
        V16 {
            s: &[0x70, 0x6a, 0x77],
            h: 0x3299,
        },
    ];

    for i in 0..vectors.len() {
        let got = crc16_ccitt_0x1021(vectors[i].s, 0);
        assert!(
            got == vectors[i].h,
            "[CCITT CRC-16({:?})] expected 0x{:04x}, got 0x{:04x}",
            vectors[i].s,
            vectors[i].h,
            got
        );
    }
    return;
}

struct MM3_32 {
    s: &'static [u8],
    seed: u32,
    h: u32,
}

struct MM3_128 {
    s: &'static [u8],
    seed: u32,
    h: u128,
}

#[test]
fn test_murmur3_x86_32() {
    let vectors: [MM3_32; 9] = [
        MM3_32 {
            s: b"",
            seed: 0x0,
            h: 0x00000000,
        },
        MM3_32 {
            s: b"",
            seed: 0x1,
            h: 0x514e28b7,
        },
        MM3_32 {
            s: b"",
            seed: 0xffffffff,
            h: 0x81f16f39,
        },
        MM3_32 {
            s: b"test",
            seed: 0x0,
            h: 0xba6bd213,
        },
        MM3_32 {
            s: b"test",
            seed: 0x9747b28c,
            h: 0x704b81dc,
        },
        MM3_32 {
            s: b"Hello, world!",
            seed: 0x0,
            h: 0xc0363e43,
        },
        MM3_32 {
            s: b"Hello, world!",
            seed: 0x9747b28c,
            h: 0x24884cba,
        },
        MM3_32 {
            s: b"The quick brown fox jumps over the lazy dog",
            seed: 0x0,
            h: 0x2e4ff723,
        },
        MM3_32 {
            s: b"The quick brown fox jumps over the lazy dog",
            seed: 0x9747b28c,
            h: 0x2fa826cd,
        },
    ];

    for i in 0..vectors.len() {
        let got = murmur3_x86_32(vectors[i].s, vectors[i].seed);
        assert!(
            got == vectors[i].h,
            "[MURMUR3-X86-32({:?})] expected 0x{:08x}, got 0x{:08x}",
            vectors[i].s,
            vectors[i].h,
            got
        );
    }
    return;
}

#[test]
fn test_murmur3_x86_128() {
    let vectors: [MM3_128; 9] = [
        MM3_128 {
            s: b"",
            seed: 0x0,
            h: 0x0,
        },
        MM3_128 {
            s: b"",
            seed: 0x1,
            h: 0x88c4adec54d201b954d201b954d201b9,
        },
        MM3_128 {
            s: b"",
            seed: 0xffffffff,
            h: 0x051e08a9989d49f7989d49f7989d49f7,
        },
        MM3_128 {
            s: b"test",
            seed: 0x0,
            h: 0x6f02ef30550c7d68550c7d68550c7d68,
        },
        MM3_128 {
            s: b"test",
            seed: 0x9747b28c,
            h: 0x0bcc5d99d98130f9d98130f9d98130f9,
        },
        MM3_128 {
            s: b"Hello, world!",
            seed: 0x0,
            h: 0x26acdba7f0638dfc402b42630afdd4c3,
        },
        MM3_128 {
            s: b"Hello, world!",
            seed: 0x9747b28c,
            h: 0x756d5460bb872216b7d48b7c53c8c636,
        },
        MM3_128 {
            s: b"The quick brown fox jumps over the lazy dog",
            seed: 0x0,
            h: 0x2f1583c3ecee2c675d7bf66ce5e91d2c,
        },
        MM3_128 {
            s: b"The quick brown fox jumps over the lazy dog",
            seed: 0x9747b28c,
            h: 0x8ad4d55e4cb861718ea73a9ccdb6793e,
        },
    ];

    for i in 0..vectors.len() {
        let got = murmur3_x86_128(vectors[i].s, vectors[i].seed);
        assert!(
            got == vectors[i].h,
            "[MURMUR3-X86-128({:?})] expected 0x{:032x}, got 0x{:032x}",
            vectors[i].s,
            vectors[i].h,
            got
        );
    }
    return;
}

#[test]
fn test_murmur3_x64_128() {
    let vectors: [MM3_128; 9] = [
        MM3_128 {
            s: b"",
            seed: 0x0,
            h: 0x0,
        },
        MM3_128 {
            s: b"",
            seed: 0x1,
            h: 0x4610abe56eff5cb551622daa78f83583,
        },
        MM3_128 {
            s: b"",
            seed: 0xffffffff,
            h: 0x6af1df4d9d3bc9ec857421121ee6446b,
        },
        MM3_128 {
            s: b"test",
            seed: 0x0,
            h: 0xac7d28cc74bde19d9a128231f9bd4d82,
        },
        MM3_128 {
            s: b"test",
            seed: 0x9747b28c,
            h: 0xa066a6b76c55301864a6e65666d07937,
        },
        MM3_128 {
            s: b"Hello, world!",
            seed: 0x0,
            h: 0xf1512dd1d2d665df2c326650a8f3c564,
        },
        MM3_128 {
            s: b"Hello, world!",
            seed: 0x9747b28c,
            h: 0xedc485d662a8392ef85e7e7631d576ba,
        },
        MM3_128 {
            s: b"The quick brown fox jumps over the lazy dog",
            seed: 0x0,
            h: 0xe34bbc7bbc071b6c7a433ca9c49a9347,
        },
        MM3_128 {
            s: b"The quick brown fox jumps over the lazy dog",
            seed: 0x9747b28c,
            h: 0x738a7f3bd2633121f94573727ec016e5,
        },
    ];

    for i in 0..vectors.len() {
        let got = murmur3_x64_128(vectors[i].s, vectors[i].seed);
        assert!(
            got == vectors[i].h,
            "[MURMUR3-X64-128({:?})] expected 0x{:032x}, got 0x{:032x}",
            vectors[i].s,
            vectors[i].h,
            got
        );
    }
    return;
}
