// Rust dispatches explicitly through XXH3_64_default / XXH3_64_with_seed / XXH3_64_with_secret (and the 128-bit equivalents); XXH3_64 and XXH3_128 remain the default-input entry points. - Streaming states are owned values instead of allocated pointers; the destroy calls remain as no-op parity calls. - All 3 seeded tables, both custom-secret tables, all pattern vectors and all zero-vector entries are preserved verbatim.

use crate::xxhash::*;

fn test_rng_next_u64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e3779b97f4a7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    return z ^ (z >> 31);
}

#[test]
fn test_xxhash_zero_fixed() {
    let many_zeroes = vec![0u8; 16 * 1024 * 1024];
    for z in 0..ZERO_VECTORS.len() {
        let length = ZERO_VECTORS[z].0;
        let v = ZERO_VECTORS[z].1;
        let b = &many_zeroes[..length];

        let xxh32 = XXH32(b, XXH32_DEFAULT_SEED);
        let xxh64 = XXH64(b, XXH64_DEFAULT_SEED);
        let xxh3_64 = XXH3_64_default(b);
        let xxh3_128 = XXH3_128_default(b);

        assert!(
            xxh32 == v.xxh_32,
            "[XXH32({:03})] expected {:08x}, got {:08x}",
            length,
            v.xxh_32,
            xxh32
        );
        assert!(
            xxh64 == v.xxh_64,
            "[XXH64({:03})] expected {:016x}, got {:016x}",
            length,
            v.xxh_64,
            xxh64
        );
        assert!(
            xxh3_64 == v.xxh3_64,
            "[XXH3_64({:03})] expected {:016x}, got {:016x}",
            length,
            v.xxh3_64,
            xxh3_64
        );
        assert!(
            xxh3_128 == v.xxh3_128,
            "[XXH3_128({:03})] expected {:032x}, got {:032x}",
            length,
            v.xxh3_128,
            xxh3_128
        );
    }
    return;
}

#[test]
fn test_xxhash_zero_streamed_random_updates() {
    let many_zeroes = vec![0u8; 16 * 1024 * 1024];
    for z in 0..ZERO_VECTORS.len() {
        let length = ZERO_VECTORS[z].0;
        let v = ZERO_VECTORS[z].1;

        let (mut xxh_32_state, err32) = XXH32_create_state();
        assert!(err32 == Error::None, "Problem initializing XXH_32 state");

        let (mut xxh_64_state, err64) = XXH64_create_state();
        assert!(err64 == Error::None, "Problem initializing XXH_64 state");

        let (mut xxh3_64_state, err3_64) = XXH3_create_state();
        assert!(err3_64 == Error::None, "Problem initializing XXH3_64 state");

        let (mut xxh3_128_state, err3_128) = XXH3_create_state();
        assert!(
            err3_128 == Error::None,
            "Problem initializing XXH3_128 state"
        );

        // Random chunk sizes, deterministic for this test.
        let mut rng: u64 = 0x9e3779b97f4a7c15;
        let mut offset: usize = 0;
        while offset < length {
            let mut update_size = (test_rng_next_u64(&mut rng) % 8191 + 1) as usize;
            let remaining = length - offset;
            if update_size > remaining {
                update_size = remaining;
            }
            if update_size > 4096 {
                update_size %= 73;
            }
            let chunk = &many_zeroes[offset..offset + update_size];
            XXH32_update(&mut xxh_32_state, chunk);
            XXH64_update(&mut xxh_64_state, chunk);
            XXH3_64_update(&mut xxh3_64_state, chunk);
            XXH3_128_update(&mut xxh3_128_state, chunk);
            offset += update_size;
        }

        let xxh32 = XXH32_digest(&xxh_32_state);
        let xxh64 = XXH64_digest(&xxh_64_state);
        let xxh3_64 = XXH3_64_digest(&xxh3_64_state);
        let xxh3_128 = XXH3_128_digest(&xxh3_128_state);

        assert!(
            xxh32 == v.xxh_32,
            "[XXH32({:03})] expected {:08x}, got {:08x}",
            length,
            v.xxh_32,
            xxh32
        );
        assert!(
            xxh64 == v.xxh_64,
            "[XXH64({:03})] expected {:016x}, got {:016x}",
            length,
            v.xxh_64,
            xxh64
        );
        assert!(
            xxh3_64 == v.xxh3_64,
            "[XXH3_64({:03})] expected {:016x}, got {:016x}",
            length,
            v.xxh3_64,
            xxh3_64
        );
        assert!(
            xxh3_128 == v.xxh3_128,
            "[XXH3_128({:03})] expected {:032x}, got {:032x}",
            length,
            v.xxh3_128,
            xxh3_128
        );

        XXH32_destroy_state(&mut xxh_32_state);
        XXH64_destroy_state(&mut xxh_64_state);
        XXH3_destroy_state(&mut xxh3_64_state);
        XXH3_destroy_state(&mut xxh3_128_state);
    }
    return;
}

#[test]
fn test_xxhash_seeded() {
    let buf = vec![0u8; 256];
    for e in 0..XXHASH_TEST_VECTOR_SEEDED.len() {
        let seed = XXHASH_TEST_VECTOR_SEEDED[e].0;
        let table = &XXHASH_TEST_VECTOR_SEEDED[e].1;
        for i in 0..257 {
            let v = table[i];
            let b = &buf[..i];

            let xxh32 = XXH32(b, seed as u32);
            let xxh64 = XXH64(b, seed);
            let xxh3_64 = XXH3_64_with_seed(b, seed);
            let xxh3_128 = XXH3_128_with_seed(b, seed);

            assert!(
                xxh32 == v.xxh_32,
                "[XXH32({:03})] expected {:08x}, got {:08x}",
                i,
                v.xxh_32,
                xxh32
            );
            assert!(
                xxh64 == v.xxh_64,
                "[XXH64({:03})] expected {:016x}, got {:016x}",
                i,
                v.xxh_64,
                xxh64
            );
            assert!(
                xxh3_64 == v.xxh3_64,
                "[XXH3_64({:03})] expected {:016x}, got {:016x}",
                i,
                v.xxh3_64,
                xxh3_64
            );
            assert!(
                xxh3_128 == v.xxh3_128,
                "[XXH3_128({:03})] expected {:032x}, got {:032x}",
                i,
                v.xxh3_128,
                xxh3_128
            );

            if b.len() > XXH3_MIDSIZE_MAX {
                let (mut state, err) = XXH3_create_state();
                assert!(err == Error::None, "Problem initializing XXH3 state");
                XXH3_64_reset_with_seed(&mut state, seed);
                XXH3_64_update(&mut state, b);
                let streamed = XXH3_64_digest(&state);
                XXH3_destroy_state(&mut state);
                assert!(
                    streamed == v.xxh3_64,
                    "[XXH3_64s({:03})] expected {:016x}, got {:016x}",
                    i,
                    v.xxh3_64,
                    streamed
                );

                let (mut state, err) = XXH3_create_state();
                assert!(err == Error::None, "Problem initializing XXH3 state");
                XXH3_128_reset_with_seed(&mut state, seed);
                XXH3_128_update(&mut state, b);
                let streamed_128 = XXH3_128_digest(&state);
                XXH3_destroy_state(&mut state);
                assert!(
                    streamed_128 == v.xxh3_128,
                    "[XXH3_128s({:03})] expected {:032x}, got {:032x}",
                    i,
                    v.xxh3_128,
                    streamed_128
                );
            }
        }
    }
    return;
}

#[test]
fn test_xxhash_secret() {
    let buf = vec![0u8; 256];
    for e in 0..XXHASH_TEST_VECTOR_SECRET.len() {
        let secret_bytes = XXHASH_TEST_VECTOR_SECRET[e].0;
        let table = &XXHASH_TEST_VECTOR_SECRET[e].1;
        for i in 0..257 {
            let v = table[i];
            let b = &buf[..i];
            let xxh3_64 = XXH3_64_with_secret(b, secret_bytes);
            let xxh3_128 = XXH3_128_with_secret(b, secret_bytes);
            assert!(
                xxh3_64 == v.xxh3_64_secret,
                "[XXH3_64({:03})] expected {:016x}, got {:016x}",
                i,
                v.xxh3_64_secret,
                xxh3_64
            );
            assert!(
                xxh3_128 == v.xxh3_128_secret,
                "[XXH3_128({:03})] expected {:032x}, got {:032x}",
                i,
                v.xxh3_128_secret,
                xxh3_128
            );
        }
    }
    return;
}

#[test]
fn test_xxhash_xxh3_streamed_vs_oneshot() {
    let mut buf = vec![0u8; 16 * 1024 + 64];
    xxh3_fill_pattern(&mut buf);

    let mut lengths: Vec<usize> = Vec::with_capacity(1112);
    for i in 0..=1100 {
        lengths.push(i);
    }
    let extra_lengths: [usize; 9] = [
        2047,
        2048,
        2049,
        4095,
        4096,
        4097,
        10000,
        10001,
        16 * 1024 + 63,
    ];
    for i in 0..extra_lengths.len() {
        lengths.push(extra_lengths[i]);
    }

    let chunk_sizes: [usize; 22] = [
        1, 3, 7, 63, 64, 65, 100, 191, 192, 193, 255, 256, 257, 300, 511, 512, 513, 1000, 1023,
        1024, 1025, 4096,
    ];

    let mut custom_secret = [0u8; 192];
    for i in 0..custom_secret.len() {
        custom_secret[i] = ((i * 7 + 3) & 0xff) as u8;
    }

    struct Mode<'a> {
        name: &'static str,
        seed: u64,
        secret: Option<&'a [u8]>,
    }
    let modes: [Mode; 3] = [
        Mode {
            name: "default",
            seed: 0,
            secret: None,
        },
        Mode {
            name: "seeded",
            seed: 0x9e3779b97f4a7c15,
            secret: None,
        },
        Mode {
            name: "custom secret",
            seed: 0,
            secret: Some(&custom_secret[..]),
        },
    ];

    let (mut state, state_err) = XXH3_create_state();
    assert!(state_err == Error::None, "Problem initializing XXH3 state");

    for m in 0..modes.len() {
        for c in 0..chunk_sizes.len() {
            let chunk_size = chunk_sizes[c];
            let mut failures: usize = 0;
            let mut first_failure: i64 = -1;
            for l in 0..lengths.len() {
                let length = lengths[l];
                let b = &buf[..length];
                let secret_opt = modes[m].secret;
                let expected_64: u64;
                let expected_128: u128;
                match secret_opt {
                    Some(sec) => {
                        expected_64 = XXH3_64_with_secret(b, sec);
                        expected_128 = XXH3_128_with_secret(b, sec);
                    }
                    None => {
                        expected_64 = XXH3_64_with_seed(b, modes[m].seed);
                        expected_128 = XXH3_128_with_seed(b, modes[m].seed);
                    }
                }

                let (h64, h128) =
                    xxh3_streamed(&mut state, b, chunk_size, modes[m].seed, secret_opt);
                if h64 != expected_64 || h128 != expected_128 {
                    if failures == 0 {
                        first_failure = length as i64;
                    }
                    failures += 1;
                }
            }
            assert!(
                failures == 0,
                "[XXH3 streamed, {}, {}-byte updates] {} lengths differ from one-shot, first at length {}",
                modes[m].name,
                chunk_size,
                failures,
                first_failure
            );
        }
    }
    XXH3_destroy_state(&mut state);
    return;
}

fn xxh3_fill_pattern(buf: &mut [u8]) {
    for i in 0..buf.len() {
        buf[i] = ((i * 31 + 7) & 0xff) as u8;
    }
    return;
}

fn xxh3_streamed(
    state: &mut XXH3_state,
    data: &[u8],
    chunk_size: usize,
    seed: u64,
    secret: Option<&[u8]>,
) -> (u64, u128) {
    match secret {
        Some(sec) => {
            let err = XXH3_128_reset_with_secret(state, sec);
            assert!(
                err == Error::None,
                "Problem resetting XXH3 state with secret"
            );
        }
        None => {
            let err = XXH3_128_reset_with_seed(state, seed);
            assert!(err == Error::None, "Problem resetting XXH3 state with seed");
        }
    }
    let mut offset = 0;
    while offset < data.len() {
        let mut n = chunk_size;
        let remaining = data.len() - offset;
        if remaining < n {
            n = remaining;
        }
        XXH3_128_update(state, &data[offset..offset + n]);
        offset += n;
    }
    return (XXH3_64_digest(state), XXH3_128_digest(state));
}

#[test]
fn test_xxhash_xxh3_streamed_known_answers() {
    let mut buf = vec![0u8; 65553];
    xxh3_fill_pattern(&mut buf);

    let (mut state, state_err) = XXH3_create_state();
    assert!(state_err == Error::None, "Problem initializing XXH3 state");

    let chunk_sizes: [usize; 6] = [1, 64, 256, 1000, 1024, 4096];
    for v_idx in 0..XXH3_PATTERN_VECTORS.len() {
        let v = &XXH3_PATTERN_VECTORS[v_idx];
        let b = &buf[..v.length];
        let xxh3_64 = XXH3_64_with_seed(b, v.seed);
        let xxh3_128 = XXH3_128_with_seed(b, v.seed);
        assert!(
            xxh3_64 == v.xxh3_64,
            "[XXH3_64({}, {:x})] expected {:016x}, got {:016x}",
            v.length,
            v.seed,
            v.xxh3_64,
            xxh3_64
        );
        assert!(
            xxh3_128 == v.xxh3_128,
            "[XXH3_128({}, {:x})] expected {:032x}, got {:032x}",
            v.length,
            v.seed,
            v.xxh3_128,
            xxh3_128
        );
        for c in 0..chunk_sizes.len() {
            let chunk_size = chunk_sizes[c];
            let (h64, h128) = xxh3_streamed(&mut state, b, chunk_size, v.seed, None);
            assert!(
                h64 == v.xxh3_64,
                "[XXH3_64s({}, {:x}, {})] expected {:016x}, got {:016x}",
                v.length,
                v.seed,
                chunk_size,
                v.xxh3_64,
                h64
            );
            assert!(
                h128 == v.xxh3_128,
                "[XXH3_128s({}, {:x}, {})] expected {:032x}, got {:032x}",
                v.length,
                v.seed,
                chunk_size,
                v.xxh3_128,
                h128
            );
        }
    }
    XXH3_destroy_state(&mut state);
    return;
}

#[derive(Clone, Copy)]
struct XXHASH_Test_Vectors {
    xxh_32: u32,
    xxh_64: u64,
    xxh3_64: u64,
    xxh3_128: u128,
}

#[derive(Clone, Copy)]
struct XXHASH_Test_Vectors_With_Secret {
    xxh3_64_secret: u64,
    xxh3_128_secret: u128,
}

struct XXH3_Pattern_Test_Vector {
    length: usize,
    seed: u64,
    xxh3_64: u64,
    xxh3_128: u128,
}

const ZERO_VECTORS: [(usize, XXHASH_Test_Vectors); 5] = [
    (
        1048576,
        XXHASH_Test_Vectors {
            xxh_32: 0x9430f97f,
            xxh_64: 0x87d2a1b6e1163ef1,
            xxh3_64: 0x918780b90550bf34,
            xxh3_128: 0xb6ef17a3448492b6918780b90550bf34,
        },
    ),
    (
        2097152,
        XXHASH_Test_Vectors {
            xxh_32: 0xeeb74ca1,
            xxh_64: 0xeb8a7322f88e23db,
            xxh3_64: 0x94e26d8e04364852,
            xxh3_128: 0x7b3e6abe1456fd0094e26d8e04364852,
        },
    ),
    (
        4194304,
        XXHASH_Test_Vectors {
            xxh_32: 0xa59010b8,
            xxh_64: 0x639f9e1a7cbc9d28,
            xxh3_64: 0x165f453a5f35c459,
            xxh3_128: 0x34001ae2f947e773165f453a5f35c459,
        },
    ),
    (
        8388608,
        XXHASH_Test_Vectors {
            xxh_32: 0xfed1d084,
            xxh_64: 0x86823cbc61f6df0f,
            xxh3_64: 0xe881a25e37e37b19,
            xxh3_128: 0x9d6bf1a4e92df02ce881a25e37e37b19,
        },
    ),
    (
        16777216,
        XXHASH_Test_Vectors {
            xxh_32: 0x0ee4ebf9,
            xxh_64: 0x412f1e415ee2d80b,
            xxh3_64: 0xc4979470a1b529a1,
            xxh3_128: 0x14d914cac1f4c1b1c4979470a1b529a1,
        },
    ),
];

static XXHASH_TEST_VECTOR_SEEDED: [(u64, [XXHASH_Test_Vectors; 257]); 3] = [
    (
        0x0,
        [
            XXHASH_Test_Vectors {
                xxh_32: 0x02cc5d05,
                xxh_64: 0xef46db3751d8e999,
                xxh3_64: 0x2d06800538d394c2,
                xxh3_128: 0x99aa06d3014798d86001c324468d497f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xcf65b03e,
                xxh_64: 0xe934a84adb052768,
                xxh3_64: 0xc44bdff4074eecdb,
                xxh3_128: 0xa6cd5e9392000f6ac44bdff4074eecdb,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb5aa6af5,
                xxh_64: 0x9aaba41ffa2da101,
                xxh3_64: 0x3325230e1f285505,
                xxh3_128: 0x4758ddac5f9ee9383325230e1f285505,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xfe8990bc,
                xxh_64: 0x31886f2e7daf8ca4,
                xxh3_64: 0xeb5d658bb22f286b,
                xxh3_128: 0xf21da334f2869f1beb5d658bb22f286b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x08d6d969,
                xxh_64: 0x3aefa6fd5cf2deb4,
                xxh3_64: 0x48b2c92616fc193d,
                xxh3_128: 0x2a33816ed7e0c373dbe563c737220b65,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1295514d,
                xxh_64: 0x00f4f72fb7a8c648,
                xxh3_64: 0xe864e5893a273242,
                xxh3_128: 0xc61571a9fa58278456b1430ea9e34626,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x5a8b29ae,
                xxh_64: 0xc0dcf27516acb324,
                xxh3_64: 0x06df73813892fde7,
                xxh3_128: 0xd549b1ebc4f70c3a3f4ece58ec0e5d0b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf690e79e,
                xxh_64: 0x694bb0caf1a4a679,
                xxh3_64: 0xa6918fec1ae65b70,
                xxh3_128: 0x10c3b38808feb67121630b6dfa675bc8,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xdeb39513,
                xxh_64: 0x34c96acdcadb1bbb,
                xxh3_64: 0xc77b3abb6f87acd9,
                xxh3_128: 0x2c0a8a99dc147d5445c3b49d035665b2,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xefd04b91,
                xxh_64: 0x5149774f0dcd2f3d,
                xxh3_64: 0x34499569f0391857,
                xxh3_128: 0xbe637bf2e7ab4aec17dbb924bfd111e6,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7dd9f4a7,
                xxh_64: 0xa86a71f0ad20261a,
                xxh3_64: 0x4a9ffcfb2837fbcc,
                xxh3_128: 0x6b7b76bcbcfa7c6bfd5485081f482dca,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x25ae4e0d,
                xxh_64: 0x6992ce3f48c82aaa,
                xxh3_64: 0xae432800a1609968,
                xxh3_128: 0x1a23c76f2d0158d8ab9c6caab332c468,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x31b8da82,
                xxh_64: 0xef6eb604187a17fa,
                xxh3_64: 0xc4998f9169c2a4f0,
                xxh3_128: 0xe6674c25262712b2faca856ad20a2da8,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf5ed7079,
                xxh_64: 0xa0537b08c36938b4,
                xxh3_64: 0xdaeff723917d5279,
                xxh3_128: 0x8804b1c74117dca722fb57a9a0a9ff6b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7974215b,
                xxh_64: 0x92e8d4a7f7f25fa1,
                xxh3_64: 0xf1465eb4188c41e7,
                xxh3_128: 0x0ad0aa4823cee1d60874238db4108b4f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x4e74a649,
                xxh_64: 0x00d320899107bed7,
                xxh3_64: 0xba5002d3c3ed6bc7,
                xxh3_128: 0x2b6b8e16c81bde412071580ae887f0c8,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8e022b3a,
                xxh_64: 0xaf09f71516247c32,
                xxh3_64: 0xd0a66a65c7528968,
                xxh3_128: 0xe5189a9599e3f86205ea23ef06e28b2d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb56f16ff,
                xxh_64: 0x9439ed185e5550fa,
                xxh3_64: 0xc2915ca0df7ad4c1,
                xxh3_128: 0xa3d7e4cef35b1f44c2915ca0df7ad4c1,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x4a1ba10a,
                xxh_64: 0x41b4d1c910c1a58d,
                xxh3_64: 0xff7821ddf836d020,
                xxh3_128: 0xc7f568b6986be940ff7821ddf836d020,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x3e4f38a4,
                xxh_64: 0xa16d44d762b22272,
                xxh3_64: 0x871128246eb452b8,
                xxh3_128: 0xd76aec6dd4f27d34871128246eb452b8,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x4f7af1bb,
                xxh_64: 0x5c41df61e8f6b241,
                xxh3_64: 0x16773ceb7fe497b1,
                xxh3_128: 0x9098098c9951f3d716773ceb7fe497b1,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x05236995,
                xxh_64: 0x787668eb63709dbc,
                xxh3_64: 0x179bf729d80ef336,
                xxh3_128: 0x5feaa38006f558d7179bf729d80ef336,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe7e83293,
                xxh_64: 0x697adbf510633d99,
                xxh3_64: 0x416655d91873f97a,
                xxh3_128: 0x9edfa049976b041c416655d91873f97a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x9ea069d2,
                xxh_64: 0x642be7d432193f12,
                xxh3_64: 0xaa7f1cb1d402d3ef,
                xxh3_128: 0xc022a675d8403513aa7f1cb1d402d3ef,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x417a81cb,
                xxh_64: 0xbb3302e8a9608868,
                xxh3_64: 0x743df94ee4c78a2a,
                xxh3_128: 0x10e45c7ce2292320743df94ee4c78a2a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb35af511,
                xxh_64: 0x07a318ba9cfa1a62,
                xxh3_64: 0x5f51d22ec7704ee3,
                xxh3_128: 0x2ffffbdfa6f2c4815f51d22ec7704ee3,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6029c1d7,
                xxh_64: 0x080bf51a321e7d45,
                xxh3_64: 0xeb71ed3c7b489882,
                xxh3_128: 0x14d8300472ada469eb71ed3c7b489882,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x38a03df1,
                xxh_64: 0x3a18105d958b005c,
                xxh3_64: 0x2b95da75314c046d,
                xxh3_128: 0x4029572cfc2a18452b95da75314c046d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x572dc7b1,
                xxh_64: 0x0f4c009c9804ec77,
                xxh3_64: 0xce61ca9d7b6f0bb2,
                xxh3_128: 0x68ea838a2dee7fefce61ca9d7b6f0bb2,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xdc4ae301,
                xxh_64: 0xc143871a3eb50079,
                xxh3_64: 0xec9ee2320b33b9e1,
                xxh3_128: 0x0fa8b0c4bb0c7aa5ec9ee2320b33b9e1,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x875e230f,
                xxh_64: 0xa76530f96ba6820d,
                xxh3_64: 0x793986593fa9f4a5,
                xxh3_128: 0x3fe570f468069182793986593fa9f4a5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0dafe948,
                xxh_64: 0xfaf43dd52deb083a,
                xxh3_64: 0x46968602e8f3e5e0,
                xxh3_128: 0x1836257ae1714c0c46968602e8f3e5e0,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x2ca90bd2,
                xxh_64: 0xf6e9be5d70632cf5,
                xxh3_64: 0xa057271c9071c99d,
                xxh3_128: 0x9a026d96b3c0f0fca057271c9071c99d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6d64bd7f,
                xxh_64: 0x1dcdf75a2320fb61,
                xxh3_64: 0xb04859b19481d612,
                xxh3_128: 0x94fd2298a3e11910b04859b19481d612,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6c15ede5,
                xxh_64: 0xb939324150a020e0,
                xxh3_64: 0xde25847822ca64cf,
                xxh3_128: 0xbc923c6eec2a52fede25847822ca64cf,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x637ce2a2,
                xxh_64: 0xe2e009843a88754c,
                xxh3_64: 0xdc5cadabf5713573,
                xxh3_128: 0xbe77ce8b0a064b1edc5cadabf5713573,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xba49aa46,
                xxh_64: 0x65b3a875a2520cd1,
                xxh3_64: 0xa2072842cc0b0784,
                xxh3_128: 0xde7d71112ba8a784a2072842cc0b0784,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x90cf9be1,
                xxh_64: 0x4a4623374a95327f,
                xxh3_64: 0xd02fa372aef37ad7,
                xxh3_128: 0x459c3747b68e30cad02fa372aef37ad7,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x58220018,
                xxh_64: 0xb838fe6493df494e,
                xxh3_64: 0x9e0b2c9421a55768,
                xxh3_128: 0xd55bd7225227c8a99e0b2c9421a55768,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa28c0e25,
                xxh_64: 0x483c0d7d8f0a0c35,
                xxh3_64: 0x85215de948375fbf,
                xxh3_128: 0x522a4ad80b50855685215de948375fbf,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x9a77cf33,
                xxh_64: 0xf628aee62df1d172,
                xxh3_64: 0x114ddfda264d5aa9,
                xxh3_128: 0xce62b44e257dbdc8114ddfda264d5aa9,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x2ce57620,
                xxh_64: 0x997f90e996d48321,
                xxh3_64: 0x7adbc8ba9ffaf49d,
                xxh3_128: 0xbcac8a17609a25937adbc8ba9ffaf49d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x3e02ab9c,
                xxh_64: 0x60b98e93296826a4,
                xxh3_64: 0xf4cb491eb3696e04,
                xxh3_128: 0x415598f1527c707af4cb491eb3696e04,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf2985cf9,
                xxh_64: 0xcb87e16dbdc8b7fd,
                xxh3_64: 0x55c2d27079d731f4,
                xxh3_128: 0xbe6472cbe5f5db5055c2d27079d731f4,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x831e8dda,
                xxh_64: 0x3e572f302424ea4e,
                xxh3_64: 0xf8ccce12b9b44227,
                xxh3_128: 0x54085206a438aa87f8ccce12b9b44227,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x2c8eae78,
                xxh_64: 0x3c67e0223671cbd4,
                xxh3_64: 0x60160973aa67f452,
                xxh3_128: 0x5922351d5386e86260160973aa67f452,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0fbd4ef4,
                xxh_64: 0x2c3a906e14ca47ed,
                xxh3_64: 0xa0cff001705f6231,
                xxh3_128: 0xe999bc7b456d2505a0cff001705f6231,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x349da64d,
                xxh_64: 0x8c086ccb15b0ebf9,
                xxh3_64: 0x09ea32bae18b89b0,
                xxh3_128: 0xfef20032bab2834a09ea32bae18b89b0,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb94691a7,
                xxh_64: 0x6417e2a002851674,
                xxh3_64: 0xe255222d4cbbadba,
                xxh3_128: 0x505cd4e066810498e255222d4cbbadba,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd3ac78a9,
                xxh_64: 0x4b96cd9a29fd1847,
                xxh3_64: 0xdadbdbba36be011e,
                xxh3_128: 0x8ad91a2b91ed3152dadbdbba36be011e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xdae401a1,
                xxh_64: 0xfe42daab5b49e8e3,
                xxh3_64: 0x34123513a8226af5,
                xxh3_128: 0xa997728a1e9d02fd34123513a8226af5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xaa7a302a,
                xxh_64: 0x4278e49e8e28a504,
                xxh3_64: 0xd27a9ef83c2beb31,
                xxh3_128: 0x130e637da5525e10d27a9ef83c2beb31,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe4da7644,
                xxh_64: 0xed247cafb7abe0c1,
                xxh3_64: 0x03f4e2387fe12749,
                xxh3_128: 0x509cdb4740ea882a03f4e2387fe12749,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x05e92415,
                xxh_64: 0x0eebb75605c963e6,
                xxh3_64: 0xb5498f8c58ccdf3a,
                xxh3_128: 0xaad46ceb440f2d9bb5498f8c58ccdf3a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x2636f802,
                xxh_64: 0x7e94f2d0c81ae7c2,
                xxh3_64: 0x89a5f3c8f994848c,
                xxh3_128: 0xe936394de8b0942189a5f3c8f994848c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x9b2ca6b9,
                xxh_64: 0xd1b1e0402c747a83,
                xxh3_64: 0xc1d3d99620cc3ad1,
                xxh3_128: 0xc3f6765f660b5d37c1d3d99620cc3ad1,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x475465a2,
                xxh_64: 0x980d0b8e72041fe5,
                xxh3_64: 0xa09fd01dacf4d826,
                xxh3_128: 0x09fcf90ff543876ba09fd01dacf4d826,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x68b79773,
                xxh_64: 0x4b4d61bb10aee480,
                xxh3_64: 0xc8a653c88b0afd80,
                xxh3_128: 0x4151153d9548d856c8a653c88b0afd80,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xec391d71,
                xxh_64: 0x60f2249f8b7a9a72,
                xxh3_64: 0x9ee195652fac565c,
                xxh3_128: 0x448103ce597a6fab9ee195652fac565c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf1850d79,
                xxh_64: 0x100b0cb03afaf4a6,
                xxh3_64: 0x3193ca9ff7a1073a,
                xxh3_128: 0xa8bc5741d90116223193ca9ff7a1073a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x745fc665,
                xxh_64: 0x1927c0b67f2f4a87,
                xxh3_64: 0x543396b68d640202,
                xxh3_128: 0x162f4563e5e15201543396b68d640202,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb790a626,
                xxh_64: 0x71d999e69dfa9118,
                xxh3_64: 0xef39e3b7ab6c4e95,
                xxh3_128: 0x94af216889420e38ef39e3b7ab6c4e95,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x369444de,
                xxh_64: 0x80c81b08d512ab4a,
                xxh3_64: 0x76a237b80bdeb0cf,
                xxh3_128: 0x94fb99d048a1438c76a237b80bdeb0cf,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0d1b416a,
                xxh_64: 0xd81772f2c42d7324,
                xxh3_64: 0x92f7676966fb0922,
                xxh3_128: 0x3ed179345c16a26492f7676966fb0922,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x56328790,
                xxh_64: 0x257b09a147b82a19,
                xxh3_64: 0x2ffb6918c12c256e,
                xxh3_128: 0xb388416ffd4823362ffb6918c12c256e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8cdac082,
                xxh_64: 0xd033cd270447f937,
                xxh3_64: 0x366a5eb034af8f31,
                xxh3_128: 0xf28016b3da3c2678366a5eb034af8f31,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8f89069d,
                xxh_64: 0x1f3015449a5a2480,
                xxh3_64: 0x8f21e531bcb46e31,
                xxh3_128: 0x115c167b9e97e17c8f21e531bcb46e31,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd5fa1152,
                xxh_64: 0xf8f20e020412c80a,
                xxh3_64: 0x66da31b516f8dfbf,
                xxh3_128: 0x98d52d2cf2554be166da31b516f8dfbf,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x29f14397,
                xxh_64: 0x0a679d6f6e1d084c,
                xxh3_64: 0xe083361f27eb4e08,
                xxh3_128: 0x4a0e35c850e440c1e083361f27eb4e08,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8deef591,
                xxh_64: 0x221b3e9c66ed049b,
                xxh3_64: 0x165f43a96bc5a87d,
                xxh3_128: 0x7bc4f46b77560b91165f43a96bc5a87d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x96de4f90,
                xxh_64: 0xcc19586bc6b6659e,
                xxh3_64: 0xc941a33c3ba07dca,
                xxh3_128: 0x7c3463f21e31dd36c941a33c3ba07dca,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x80027956,
                xxh_64: 0x462b2c1d5cc67d0d,
                xxh3_64: 0xe9edfd1707cc358e,
                xxh3_128: 0xd34f102dd6ab6c2fe9edfd1707cc358e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0c31a45d,
                xxh_64: 0xd2c15e19901d658e,
                xxh3_64: 0xd19b67b2d77d4003,
                xxh3_128: 0x0442236975e8eee0d19b67b2d77d4003,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc950dfa3,
                xxh_64: 0xbe88019ce5de71b6,
                xxh3_64: 0x5e6d2de403751e82,
                xxh3_128: 0x034dd917e57539e65e6d2de403751e82,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x5eea2d63,
                xxh_64: 0x122d7e563f7ebe53,
                xxh3_64: 0x0ef709990ca519ad,
                xxh3_128: 0xbaa9b60e6db0beb10ef709990ca519ad,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x42168423,
                xxh_64: 0xdfb1b23670a37f6b,
                xxh3_64: 0xa57cd051a6e3fcd6,
                xxh3_128: 0x8c1779031f464bfaa57cd051a6e3fcd6,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1fbd86ce,
                xxh_64: 0x6d4dc250a2d71dd8,
                xxh3_64: 0x8e694e45cd27d5ee,
                xxh3_128: 0x4a60c13c5297b3d28e694e45cd27d5ee,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x230d83c4,
                xxh_64: 0x767323aa514a4b3e,
                xxh3_64: 0x9788dabfa1d2ae77,
                xxh3_128: 0xb12256f9dd6658d19788dabfa1d2ae77,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x02ecfbb3,
                xxh_64: 0xd02a55fbcdd78515,
                xxh3_64: 0x4df4ad960b3e1b74,
                xxh3_128: 0x4dc89a9587b5ca614df4ad960b3e1b74,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0db8d5a2,
                xxh_64: 0x4b8cef055d638a36,
                xxh3_64: 0xfde0005d51d1cd18,
                xxh3_128: 0x3eef8814ff101e2dfde0005d51d1cd18,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x3a5d2533,
                xxh_64: 0xee6d208b78ba5eaa,
                xxh3_64: 0x86da9cd1ba60ecd5,
                xxh3_128: 0x7b86d8edc64b380a86da9cd1ba60ecd5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x16e839ff,
                xxh_64: 0x31e926817a39841b,
                xxh3_64: 0x639f20646a1ec336,
                xxh3_128: 0xb0aba49cb33917bd639f20646a1ec336,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x3527a7a1,
                xxh_64: 0x9ff396b3135b456c,
                xxh3_64: 0x7e0d4ea2f9b38895,
                xxh3_128: 0xcebcb909f4016fe67e0d4ea2f9b38895,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x845c1100,
                xxh_64: 0x5c0413dac1b3b939,
                xxh3_64: 0x9d8e9abea0346d85,
                xxh3_128: 0x7a1369ae3b804a729d8e9abea0346d85,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc8a40881,
                xxh_64: 0x1498e3f1d1af7e35,
                xxh3_64: 0xc7fe7f15eee279d3,
                xxh3_128: 0xbaff84a7692e0fbdc7fe7f15eee279d3,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8fa79421,
                xxh_64: 0x4e6fe85182d48a10,
                xxh3_64: 0x5a2fa3a17c1a89cd,
                xxh3_128: 0x25a39fbcef12385c5a2fa3a17c1a89cd,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc24bbaa3,
                xxh_64: 0x023314074cb17f3a,
                xxh3_64: 0xb09cfedc0bdceb69,
                xxh3_128: 0x9d41bac9f97f79ebb09cfedc0bdceb69,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x5da4a679,
                xxh_64: 0xa5fa1a57f86e2821,
                xxh3_64: 0xfe5cf9ae412dffaf,
                xxh3_128: 0xf786e12e374037f9fe5cf9ae412dffaf,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb24aae1d,
                xxh_64: 0x90544ddf7f0428eb,
                xxh3_64: 0xaf60304232a17df2,
                xxh3_128: 0xbba37fa61872a2b5af60304232a17df2,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xcf249009,
                xxh_64: 0xfad4f662b43ce68c,
                xxh3_64: 0x144a66b7de2cdc59,
                xxh3_128: 0x204b02d851f79e07144a66b7de2cdc59,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa1ef7a0a,
                xxh_64: 0xbfc627f903045881,
                xxh3_64: 0x5db99259fd39cf12,
                xxh3_128: 0xad2649ee51439ed05db99259fd39cf12,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8fbf5e70,
                xxh_64: 0x5f6042db52039ba9,
                xxh3_64: 0xb0625b71cf232b75,
                xxh3_128: 0x831f9afa91893af8b0625b71cf232b75,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0b18dce2,
                xxh_64: 0x4808152f82cfb223,
                xxh3_64: 0xa0d485ba4cedbbb0,
                xxh3_128: 0x98dd103807adc772a0d485ba4cedbbb0,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x48b77989,
                xxh_64: 0xf3d57b3fcfda5974,
                xxh3_64: 0x7416078bf3671262,
                xxh3_128: 0xc0802004b52546127416078bf3671262,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xde6d95c7,
                xxh_64: 0x5e2157cc7eabc1c6,
                xxh3_64: 0x68ca5c51b84de5a0,
                xxh3_128: 0x25138b7dd7abb12668ca5c51b84de5a0,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc8f599fc,
                xxh_64: 0x59f913c719e77988,
                xxh3_64: 0x1b70b9418b88feb3,
                xxh3_128: 0x5c4b7d2ed38ec22b1b70b9418b88feb3,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe5511959,
                xxh_64: 0xc088fb75504a22bf,
                xxh3_64: 0xea99cbf87674b914,
                xxh3_128: 0x656814aebcb78defea99cbf87674b914,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6ef1bc75,
                xxh_64: 0x2f3a12dcabb0f60b,
                xxh3_64: 0xf6cf4c7db61c3b63,
                xxh3_128: 0x076178843ca982daf6cf4c7db61c3b63,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x693455ee,
                xxh_64: 0x61073071c55be290,
                xxh3_64: 0x3a7c052469600378,
                xxh3_128: 0x5895e69f6a25a12f3a7c052469600378,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xbddcbdab,
                xxh_64: 0x64e2cf15c497f09e,
                xxh3_64: 0xceb184f52c2de55a,
                xxh3_128: 0x932c158155f9e6feceb184f52c2de55a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x85f6413c,
                xxh_64: 0x17bb1103c92c502f,
                xxh3_64: 0x801fedc74ccd608c,
                xxh3_128: 0x6ba30a4e9dffe1ff801fedc74ccd608c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x3e00a9e1,
                xxh_64: 0x94bae49d01dd6841,
                xxh3_64: 0xef45c44b8d2a4bb3,
                xxh3_128: 0x108d2290160fbde5ef45c44b8d2a4bb3,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd8cad2f2,
                xxh_64: 0xa522fdba04591c5c,
                xxh3_64: 0x43bad6ee7776646c,
                xxh3_128: 0x28add2814bf1b50a43bad6ee7776646c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x4351a054,
                xxh_64: 0x3eab95965ce6036d,
                xxh3_64: 0x160e9dd27b46707f,
                xxh3_128: 0xed3f08c043d31a4c160e9dd27b46707f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc6a6a0a5,
                xxh_64: 0x8a60bf2778472f62,
                xxh3_64: 0xd007001b1d5ce4ce,
                xxh3_128: 0x0da3ff04990e5c4cd007001b1d5ce4ce,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x21ee1809,
                xxh_64: 0x048b9ad1ef48d50d,
                xxh3_64: 0x1c2a810b353d37b9,
                xxh3_128: 0x6eb5f85a9c8517fa1c2a810b353d37b9,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x86267d98,
                xxh_64: 0x0c395a48888efdb0,
                xxh3_64: 0x86a91b0cf16b0853,
                xxh3_128: 0x30f09bbcb65dc2d386a91b0cf16b0853,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x4ed714f5,
                xxh_64: 0x88252a27a113aab2,
                xxh3_64: 0xbb2c7314b80b3b0f,
                xxh3_128: 0x8b0dc57213b412d1bb2c7314b80b3b0f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x9ccc5aaf,
                xxh_64: 0xab889e3f73b95815,
                xxh3_64: 0xb4464a4577a7703b,
                xxh3_128: 0xa61e8d8a9a1d28edb4464a4577a7703b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x4684267d,
                xxh_64: 0x0b96d1b371e8bcb6,
                xxh3_64: 0x5a3466ae106da1ea,
                xxh3_128: 0x5f17d6c38980d6ba5a3466ae106da1ea,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe4c13f18,
                xxh_64: 0x2ff4e87f8f22943e,
                xxh3_64: 0xb12c30cdf125e930,
                xxh3_128: 0x99b21434b5a7e572b12c30cdf125e930,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x2be83288,
                xxh_64: 0x51c55aadcba25168,
                xxh3_64: 0xf56cc9d314389a72,
                xxh3_128: 0x71ee1c0783a5a27ff56cc9d314389a72,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x48b87b5f,
                xxh_64: 0x8ff8fc9514e3a9c1,
                xxh3_64: 0x0fec69d5d3147a05,
                xxh3_128: 0x73eaf72901d9ed150fec69d5d3147a05,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xdd8dc5c6,
                xxh_64: 0xd0bde90e5fab3ff4,
                xxh3_64: 0x1ee2d5eb5af73a6d,
                xxh3_128: 0x2728daf56a27656e1ee2d5eb5af73a6d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc6bd3241,
                xxh_64: 0x93dafaad6b70ebb1,
                xxh3_64: 0xe12e6d65d01446ce,
                xxh3_128: 0xca83a46fc1952d34e12e6d65d01446ce,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x9c22d52e,
                xxh_64: 0x1efed4ee7669964d,
                xxh3_64: 0x9104fa7e8b91d4d9,
                xxh3_128: 0xfe60790f05e772a09104fa7e8b91d4d9,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x57dee509,
                xxh_64: 0x16d485a88b4bcf72,
                xxh3_64: 0x26b7693690da51cc,
                xxh3_128: 0xb6e5929dc61edeca26b7693690da51cc,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x439c6d5a,
                xxh_64: 0x1c56d46c22d26614,
                xxh3_64: 0x261681439278fa2a,
                xxh3_128: 0xaecc79bc239ddd8c261681439278fa2a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa4321463,
                xxh_64: 0x339bb5cb4eb37479,
                xxh3_64: 0x671401a2b5c11933,
                xxh3_128: 0x82f5a2a329f6bfc9671401a2b5c11933,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1c26c847,
                xxh_64: 0x75cb6763e096d06e,
                xxh3_64: 0xc186af0f7a16fd9d,
                xxh3_128: 0xa07445e6994d1bcac186af0f7a16fd9d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x57f83ca2,
                xxh_64: 0xebf658eac0cf337f,
                xxh3_64: 0xe9315d969bd33352,
                xxh3_128: 0x9cc448e2cb631f62e9315d969bd33352,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x690a6bfb,
                xxh_64: 0x7c96016aa0ca5a15,
                xxh3_64: 0x91981764e4e0c5e7,
                xxh3_128: 0x4683322ccd505f6391981764e4e0c5e7,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe95bee40,
                xxh_64: 0xe97713014ba86ea9,
                xxh3_64: 0xaf2cfaf73348f2e0,
                xxh3_128: 0xf87f9e621cbbbbe1af2cfaf73348f2e0,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6af94ee8,
                xxh_64: 0xbf684d98f7ebd23c,
                xxh3_64: 0x39c95d260b45f41e,
                xxh3_128: 0xaa9156bbd7e261fe39c95d260b45f41e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe0466841,
                xxh_64: 0xa3757598b527f803,
                xxh3_64: 0xf39844fd2d36922b,
                xxh3_128: 0xbea151339b866c53f39844fd2d36922b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xceb40858,
                xxh_64: 0x22ffc5db3a2ccbd7,
                xxh3_64: 0x36a8e231daa6c7d4,
                xxh3_128: 0x00c7eae03dc718c636a8e231daa6c7d4,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x5f9d1a2a,
                xxh_64: 0x3621681b87571af7,
                xxh3_64: 0x3133805e2401c842,
                xxh3_128: 0x76b10ca5f0f86cfd3133805e2401c842,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8ba2a3d9,
                xxh_64: 0x5108ad5e4adcded4,
                xxh3_64: 0x759eea08c3b77cae,
                xxh3_128: 0x9a73d42d33690e31759eea08c3b77cae,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x235fdcd9,
                xxh_64: 0x6f975641f69e7c17,
                xxh3_64: 0x093c29f27ecfcf21,
                xxh3_128: 0xd3c4f706d8fc547f093c29f27ecfcf21,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x59f76c57,
                xxh_64: 0xfe430696af65c43e,
                xxh3_64: 0x37f7943eb2f51359,
                xxh3_128: 0x5dc489d54b6d88d4dd4911635f2c7a91,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc9ea583d,
                xxh_64: 0xf04dc1c959ce843f,
                xxh3_64: 0x9cc8599ac6e3f7c5,
                xxh3_128: 0x685efa3543bffd48fc9462e7ccc9cefa,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6640897d,
                xxh_64: 0xa9ee72c422dbe72b,
                xxh3_64: 0x9a3ccf6f257eb24d,
                xxh3_128: 0x492e7e0b481f717edd73129e093b3062,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb5e4e488,
                xxh_64: 0xdbe11f0fda7406a3,
                xxh3_64: 0xd43b251ce340166a,
                xxh3_128: 0x037e8f34cc2427c9c38660776d2f2a1e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x19f684db,
                xxh_64: 0xc66fb07ffb558f1d,
                xxh3_64: 0xe1192a918d2cbadc,
                xxh3_128: 0x3997439fc9e0a5e7189aaf765938ad8d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa364ea55,
                xxh_64: 0x521efd4c7ffc6ca7,
                xxh3_64: 0x5b6bbbf1e2ac1115,
                xxh3_128: 0x99829ba0450827f24067ef3692490da3,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa8775ee5,
                xxh_64: 0x982ef4e1d405e4e3,
                xxh3_64: 0x0eaf9d6bd22b59b6,
                xxh3_128: 0xaa3c8c56db27785e515b2290fa18d964,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x418f5fd7,
                xxh_64: 0xf276d46ddc912f23,
                xxh3_64: 0xff7a5eeab4cc6be6,
                xxh3_128: 0x348a605c95181223ba2e184e1c95a85b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x486e2d96,
                xxh_64: 0x948c5282231737fb,
                xxh3_64: 0x78589a7934760291,
                xxh3_128: 0x26848cde8a45b91b614f8f1cc9c170f0,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xca62b27c,
                xxh_64: 0x17cc23cf0414188b,
                xxh3_64: 0x4fd1b759b0345b1c,
                xxh3_128: 0x0813b352081ce8afe0818f80a26baff6,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xab3c6d45,
                xxh_64: 0x89d9b42891eb44ec,
                xxh3_64: 0x856eb67dcdcf8b7e,
                xxh3_128: 0x180a4166130fbfe742f8c49be7888577,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x766bcb75,
                xxh_64: 0x8657aa6307fe0e6b,
                xxh3_64: 0x4a7595bca3bd79ea,
                xxh3_128: 0x4202ee9f9521cfb494160cc1f0e8254f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd6a053a2,
                xxh_64: 0x848e65140f707d90,
                xxh3_64: 0xc6cd66da7b5cecc4,
                xxh3_128: 0x256546379feb03cd2566f6009b0137b0,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb9758fac,
                xxh_64: 0xe8a4106b43ca97b8,
                xxh3_64: 0xa5076563459b7129,
                xxh3_128: 0x920e111d861ea535897f621196b6d067,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x64997737,
                xxh_64: 0x07cc592da6070013,
                xxh3_64: 0x9b98f7bc164ca797,
                xxh3_128: 0x5858ea26b15bd93c543052bb8343c1ee,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x9ff13c53,
                xxh_64: 0x3dd18e17e240d3b8,
                xxh3_64: 0xdf6dc0a536016fb1,
                xxh3_128: 0x4fd039d44b51c58f46fb2985ab4f9b8d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xeeaa2e51,
                xxh_64: 0x2d1db0a92e192d74,
                xxh3_64: 0x08b0d4724f9139bf,
                xxh3_128: 0x19cf3d17f101d28ad4c32ae653c1cdfe,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x664e49c8,
                xxh_64: 0x1fd61543daa9068e,
                xxh3_64: 0xfbbede8d95da165b,
                xxh3_128: 0x02a973ad8f137e00d9e686cf90cd44bd,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1440bea8,
                xxh_64: 0xb825bf1a2a3c5aa3,
                xxh3_64: 0x202cd7f5822c3311,
                xxh3_128: 0x5e71cbff35462786f1869e1a479b5bb6,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x362ed6b2,
                xxh_64: 0x54230965d949daea,
                xxh3_64: 0xb7767cab524fd1dd,
                xxh3_128: 0x1f15b8a68eee6ff861034f483573940b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x67df83a1,
                xxh_64: 0xbc54b7c7b40c25a3,
                xxh3_64: 0x4ef79c52cf3d61ca,
                xxh3_128: 0xd5e6e8e64efa93700f5c439849250ece,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xcdd29422,
                xxh_64: 0x33e158a6e41061c1,
                xxh3_64: 0x4aafee3be4f45b80,
                xxh3_128: 0xe0368389c444fc4a30e72389047a906f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1d92070b,
                xxh_64: 0x6c9894781e79ddf0,
                xxh3_64: 0x49cf7789996453c6,
                xxh3_128: 0x7362d99a43ffe8045a3fcfcc52f9f233,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x255d7630,
                xxh_64: 0xb78da64779210473,
                xxh3_64: 0x972387ed4da3493d,
                xxh3_128: 0xb3b98fbb4321709231ff55235bc2f4e0,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x86ae3314,
                xxh_64: 0x1cbd814fb4845932,
                xxh3_64: 0xe523a2ea621c206c,
                xxh3_128: 0xfa907959314e912fcaf905221c403772,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x720027fb,
                xxh_64: 0xd22b2245136d3385,
                xxh3_64: 0x2c5dd35f964b92d3,
                xxh3_128: 0x45ac0d9184c4b51753ce12fb6f47f2c2,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa370a549,
                xxh_64: 0x6016e983cc04af6c,
                xxh3_64: 0x8bfa291a67dac814,
                xxh3_128: 0x6d4deddb3bc3a7dce480621c78cc3490,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x35be5d22,
                xxh_64: 0xea1681fcaf34f7aa,
                xxh3_64: 0xb93c5cdbf77eb50f,
                xxh3_128: 0x4770c8f3d57e4d9d2b312bb4063a6598,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb356caf2,
                xxh_64: 0x346200640a0c81f4,
                xxh3_64: 0xe5fdb29db5aa9a93,
                xxh3_128: 0x87b64dd9308113df176d9ee6c34aafb3,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x693cc0e1,
                xxh_64: 0x8cb79b52d442024e,
                xxh3_64: 0xbbf2ecab82ab44e8,
                xxh3_128: 0xb42b8b5f55ae182b02c2aee1a42f7f40,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x824b222d,
                xxh_64: 0xff168981a9aa4770,
                xxh3_64: 0x540a0a29a74cb611,
                xxh3_128: 0x02cbb050925b1a9ecd9b2cce52d50761,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0c2e646f,
                xxh_64: 0xd43db9564ed0c199,
                xxh3_64: 0xa6b0123d94516d8c,
                xxh3_128: 0xf39c86283933549ed50766ead6050888,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x29932ed2,
                xxh_64: 0x09d0991aeff1d413,
                xxh3_64: 0xf49f44d598950087,
                xxh3_128: 0x568e539bd19499ec347f3757df70bab4,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x28e16fdf,
                xxh_64: 0x1c7648283ea2868b,
                xxh3_64: 0x2974e2208c2f4c60,
                xxh3_128: 0xfac1148d42715d243e070b64803b5d7d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x9c6a2562,
                xxh_64: 0xb3eb5f32000bc872,
                xxh3_64: 0xed4c15b25573fd4f,
                xxh3_128: 0xd3c9f99a59cd1ca6d76ce8832cdc6622,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf6364c80,
                xxh_64: 0xb76d3f5c3523c866,
                xxh3_64: 0xa86d7589aa75895b,
                xxh3_128: 0x30b103b976b26b610da758f8d2133544,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb9521150,
                xxh_64: 0x828472e7bca6c667,
                xxh3_64: 0x79ff666315d8f122,
                xxh3_128: 0x90600e08ca24529c3237ce3d750002e2,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xebbfb7c5,
                xxh_64: 0x5aff088b2cdc3347,
                xxh3_64: 0xe38cd371110c3749,
                xxh3_128: 0xeff5aeebddfbc858ee1343b4b7e86dfd,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xfd40bca6,
                xxh_64: 0x18367b1bc927605a,
                xxh3_64: 0xc6a09d95e32b6b08,
                xxh3_128: 0xb5b4a1a4a7250e89598c7d9700bc1198,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x4f58474d,
                xxh_64: 0xdb94a0b687d78f30,
                xxh3_64: 0xb2b3f4e0ad83707e,
                xxh3_128: 0x452065223af9d08f6fd7a8c78c6efbd5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6443ddbf,
                xxh_64: 0xa3e81bd48515a05e,
                xxh3_64: 0x0cb2f20c98ea8ea1,
                xxh3_128: 0xde8c94cb950bab1351c8f9c4e81b8d05,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7094738f,
                xxh_64: 0x91b8588ca9e83f59,
                xxh3_64: 0x6af99afba67c6696,
                xxh3_128: 0xc1ecf6f2ff00628e2725928f6ee87aa0,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x19c2b19d,
                xxh_64: 0x31f4b2ea4b320855,
                xxh3_64: 0x19e01472466d0a27,
                xxh3_128: 0x1d9c682e78aa17cb2991e06dfad5aa41,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6982dd14,
                xxh_64: 0xd34e15129de9271c,
                xxh3_64: 0x458d646bd40f53c3,
                xxh3_128: 0xdcf3bda13a881d93eb93ae4caa5a3200,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xba3136fb,
                xxh_64: 0x1cbaf30cbd795e74,
                xxh3_64: 0x9f5654a3e6948869,
                xxh3_128: 0xefaf5383d37d565a9d6e69126a0a1f85,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd64c43d8,
                xxh_64: 0x49ee8c514ed4319b,
                xxh3_64: 0x29eed3b9a5abcdf9,
                xxh3_128: 0x3a1da941621033566dd0cee17a995c65,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x31f6ea1f,
                xxh_64: 0xd3157d3a2e70cfc1,
                xxh3_64: 0xde9fd10b908d202d,
                xxh3_128: 0x30449046380779ee1d5a46a730ede8d3,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x491d6907,
                xxh_64: 0xb2641aba6475ed94,
                xxh3_64: 0x8e728904a8c91502,
                xxh3_128: 0xe3cc365a6e8693e11650803f9eb10781,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x2be8376f,
                xxh_64: 0xec93f856871c107f,
                xxh3_64: 0xdc90f00e0e22531a,
                xxh3_128: 0x9dfbcef74e95764509a62d325b115a18,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6bee79eb,
                xxh_64: 0xbc8eb3fb1f626529,
                xxh3_64: 0xea3e27f6fb361261,
                xxh3_128: 0x780439d1b75637a14546ff3519035989,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd4428de2,
                xxh_64: 0x7abc16b8449e4506,
                xxh3_64: 0x97c3ac10163e3a37,
                xxh3_128: 0xb2903f4a1df1ea81df11797953c2a268,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc88a2907,
                xxh_64: 0x25ce7f9579b49879,
                xxh3_64: 0xfcc5d76560909cc6,
                xxh3_128: 0xb8793440faac32a664408ab445559556,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xee75ccc6,
                xxh_64: 0x62f03803adc4bd62,
                xxh3_64: 0x3d4bd91bd52d0f4d,
                xxh3_128: 0x3c63b7838d63e63ce9503a772e7713fa,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf76aa653,
                xxh_64: 0xf45c3738849cdbee,
                xxh3_64: 0x0ad02f4187dfeb56,
                xxh3_128: 0x5642d82e5bb93ceb8f5f3c242c4b0423,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x372ed946,
                xxh_64: 0x31814a1b1d29ce5a,
                xxh3_64: 0x7a34e4ea4379ddb2,
                xxh3_128: 0xe1db34acf24105c6ff70fd535c565464,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb097c21f,
                xxh_64: 0xf682d5802dd2526e,
                xxh3_64: 0x1f9142eec9ed4ea9,
                xxh3_128: 0x195dc972500caa9597d9866930788fea,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x4b269bca,
                xxh_64: 0x72877a65da8e7bbe,
                xxh3_64: 0x3ae977674d620994,
                xxh3_128: 0x993c172fbdaae41db81ee5525a581b4f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x71bc74e8,
                xxh_64: 0x46a799a017193592,
                xxh3_64: 0x41e5198e1d0d6338,
                xxh3_128: 0x7db055a773db66c502ee25722586755b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xbe46eac0,
                xxh_64: 0x8bef915997ce75e2,
                xxh3_64: 0x2cae690655f49f3f,
                xxh3_128: 0x0ec81b9564ded5e4b6f796adc304c40f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x00a45d6d,
                xxh_64: 0x34579f22606353a9,
                xxh3_64: 0x4e953d2fbcef2703,
                xxh3_128: 0xe183be64bbfaa518bd8df0565849ef46,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb746cd7d,
                xxh_64: 0xdfc0ec0f1b3bc5ba,
                xxh3_64: 0x4a51ab4e9c1ba8fd,
                xxh3_128: 0xe5db22e7f7397ab463efe055dbd0dab8,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x57740dad,
                xxh_64: 0x18b4d98deb55fc20,
                xxh3_64: 0x9b94f71a594d317b,
                xxh3_128: 0x74001b00f295532370e1166ece7b1725,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x10159bd9,
                xxh_64: 0x67df6130ec09aaa9,
                xxh3_64: 0x6bf1c5c32ecda797,
                xxh3_128: 0xd82ffc88a95c94906b2b648432dc6293,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf56cd828,
                xxh_64: 0x415492578a3b319a,
                xxh3_64: 0x0c2722aa3370cd20,
                xxh3_128: 0x303ed8fdcd8320296b44b2a2390eb607,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1d986f5a,
                xxh_64: 0xaaa75cc8f4e4ae0c,
                xxh3_64: 0x6dde9658f4a427da,
                xxh3_128: 0x019920ab07be7820452b329b09eabe45,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xdc639c7f,
                xxh_64: 0x1ab6bd70b0eba55c,
                xxh3_64: 0xb23401b64be9f0be,
                xxh3_128: 0xed00f81f85bf8d6beeefa96fab666328,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd0799876,
                xxh_64: 0x75730cb18448b318,
                xxh3_64: 0x0a8c9bbfb9240751,
                xxh3_128: 0x95cea555f3f65343c3ed74f1434b27fc,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x21d39c42,
                xxh_64: 0x85d9ff76a0567cd7,
                xxh3_64: 0x4006c287eff05b6b,
                xxh3_128: 0xcb592c6ae71e5ac8456d1d73e774b536,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6fb568af,
                xxh_64: 0xc549dbc4f23af633,
                xxh3_64: 0x45ce71b2b709aa6b,
                xxh3_128: 0x57a65d0bcf7b43f63ac6211eb7b7caed,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x84a513ff,
                xxh_64: 0xf081af872f6eb389,
                xxh3_64: 0x066ff1e42b9a93e3,
                xxh3_128: 0xd4b5edd49354468cd5003be8e448de88,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa5c66eb7,
                xxh_64: 0xf309c6a6fe37dbdc,
                xxh3_64: 0xd305d146fe3e87c2,
                xxh3_128: 0x932ca0b640315fbd40e8d28f219892a0,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xdb1b4d23,
                xxh_64: 0x7d476f4500ea754f,
                xxh3_64: 0x8f8c9188233578c2,
                xxh3_128: 0x68ac297d87ba6fb2f24858a3a3e3018f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xcc446d03,
                xxh_64: 0x12d80b9b26155121,
                xxh3_64: 0x10fa64ba1a3b8d12,
                xxh3_128: 0x00bc071918c029441668ed92d73e17fa,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1da33a7d,
                xxh_64: 0xdb84bea0deded0ae,
                xxh3_64: 0x9292c47835f64621,
                xxh3_128: 0x4b9a15ab893a00c8fb585adaa3034110,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc3cb2f99,
                xxh_64: 0x343247d585dee2e6,
                xxh3_64: 0xf05df894b4d2f00c,
                xxh3_128: 0xdfa5126674643405eaa48dc3aabc9984,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xdc84a58b,
                xxh_64: 0xceed54572117eec5,
                xxh3_64: 0x828875b12ca82d02,
                xxh3_128: 0x9e7eff30d9121219b194f1fdf82b4a05,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7a1df45c,
                xxh_64: 0x13961d12f7b36b1c,
                xxh3_64: 0x8b5a0ed01f2b292a,
                xxh3_128: 0xe818524f817b929ddd08b1afcda0d812,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x84e914c6,
                xxh_64: 0x3672b5730978769e,
                xxh3_64: 0xd84c2e4f6b2a5dd7,
                xxh3_128: 0xd9a6123cec991231a5af87975aed3e1a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc1ec87e0,
                xxh_64: 0xa058bd322ae3ec97,
                xxh3_64: 0xd2c682e80d489879,
                xxh3_128: 0x71497b2c425aebd0a980d043f0d1deee,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8549f2ed,
                xxh_64: 0x884d6d31f0481bc3,
                xxh3_64: 0x1b9ae23269f7d0cd,
                xxh3_128: 0xc10a0c1e6c51ba1e11a68559cb1fa8b7,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x5c6557bd,
                xxh_64: 0x9f82565f540beb76,
                xxh3_64: 0xeb4f25dfa09e3606,
                xxh3_128: 0x78a37664c555d71d4ec40170e112959b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x145459d4,
                xxh_64: 0x5d30dbc4957ab5ad,
                xxh3_64: 0x745bf1d793a1ab9f,
                xxh3_128: 0x0a9841532aa89740f94f5eb9f0f74234,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x4d095bc4,
                xxh_64: 0x85bbe0cdd41de364,
                xxh3_64: 0x07d9b5c058b6db67,
                xxh3_128: 0x796e919c10a060e801d38e60bb859aba,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0e59f0cf,
                xxh_64: 0x2c4b4d67f3412e68,
                xxh3_64: 0x7d60343af4c0e5a1,
                xxh3_128: 0x4b8c1c65f7362be22eab64a5f2a6b136,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xba45f430,
                xxh_64: 0x58a3dc0500b8832e,
                xxh3_64: 0xecaf8b9695f202f2,
                xxh3_128: 0x44409e6b0d2c2d762184e68518172b89,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xcdcb2537,
                xxh_64: 0x71d6b794f1cf15c9,
                xxh3_64: 0x95043c8a342880ae,
                xxh3_128: 0x2092729564d825ce573fca7a752b7f08,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x3d0254f2,
                xxh_64: 0x0a7f6af44b806ff5,
                xxh3_64: 0x1dd7ae9ee7586262,
                xxh3_128: 0x941748a650a641217e888877ba5b5e9b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x95e95a10,
                xxh_64: 0xd24830a2f2dbbaad,
                xxh3_64: 0xe56d102869a881a2,
                xxh3_128: 0xabff4fcfb0bb0bf36fa8801d9a2cdbc2,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe3008db5,
                xxh_64: 0x0195afbbc367becb,
                xxh3_64: 0x356829409338e4e1,
                xxh3_128: 0x5f0e20e50c78aeeb48f9f1cee644fd15,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x37b1107f,
                xxh_64: 0x89194b6d11375f04,
                xxh3_64: 0x368213f675c22a3d,
                xxh3_128: 0xb482ccf5ef3188a5a0d32efa6425fedc,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xae5de4be,
                xxh_64: 0xd39594ba8baa92b7,
                xxh3_64: 0x47fbf3c8aafa311e,
                xxh3_128: 0xda7987d0d0292071aafb6550a8876863,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x56803cb3,
                xxh_64: 0x6a0de24b6a363331,
                xxh3_64: 0x324a7573b18eca79,
                xxh3_128: 0x19c6cb9ecf1dda6b1b22cd19eedb4cac,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x9fbd210f,
                xxh_64: 0xb5f7cce305406c09,
                xxh3_64: 0x31433cc8374fd416,
                xxh3_128: 0x4cfe6421a3d2c02b2749ad128e9a8482,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x78ba3030,
                xxh_64: 0x19e0506f21545893,
                xxh3_64: 0xcadeaed200dfe94a,
                xxh3_128: 0x2bdba227cfcec8f766f0940e2ac5faca,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7c7921cf,
                xxh_64: 0xc34990a514204fa8,
                xxh3_64: 0x122138e40292814d,
                xxh3_128: 0x57c09a3d33f27536921019f5108baebf,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x28e92fb1,
                xxh_64: 0x4f52b3010a211735,
                xxh3_64: 0xbbc9d216f3b3b942,
                xxh3_128: 0x979c04f3a93054cd10fcc2ba7467b6b8,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa9a1792a,
                xxh_64: 0xe49e0c434e7d62e9,
                xxh3_64: 0xcb805becabd35d43,
                xxh3_128: 0x6846c4bfc82b4b419484a80245c6b155,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8e9a2fe1,
                xxh_64: 0x5caa4df779bd7898,
                xxh3_64: 0xeda30f45ed222036,
                xxh3_128: 0x1cb438e3b8943071ba87433bc1663593,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x362a7827,
                xxh_64: 0xc256f7f6d16557b6,
                xxh3_64: 0x3bbd102d01e36483,
                xxh3_128: 0x70cc10b2a428cfdaf02428bfa3395809,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x2e914512,
                xxh_64: 0xf508eeb7c9a95c16,
                xxh3_64: 0xd9015c8201c7ee6a,
                xxh3_128: 0xc007a5ef48628809841dc869be520f30,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa079c84d,
                xxh_64: 0x1528d0e0e469b8f7,
                xxh3_64: 0xc0821653c307de87,
                xxh3_128: 0x2535291fea958636480180f20f99156e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xccd58159,
                xxh_64: 0x9872b892cdfe57e2,
                xxh3_64: 0x00f1b16f01dc32ea,
                xxh3_128: 0xbf5adda0dc7f7b8d496c2b2d6621b908,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7b6458e1,
                xxh_64: 0x437be5c842830c37,
                xxh3_64: 0x8fd3b255ddad7420,
                xxh3_128: 0x5c9cbc8ce202575644df2a469685ef7e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x357a8a04,
                xxh_64: 0x9068db7d256defd6,
                xxh3_64: 0xd214225a9e084f29,
                xxh3_128: 0xd5b7f074dc944f688e8dccf07db3c5f7,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe66ff742,
                xxh_64: 0x72d3c097a6674b4d,
                xxh3_64: 0x3d6c2fff713c11d6,
                xxh3_128: 0xa6276dc611338dd0b2610195e18c3e6c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0451906e,
                xxh_64: 0x8cd5f0ce9565ac98,
                xxh3_64: 0xfd28b043d8795c97,
                xxh3_128: 0xeaddd68ac8d1cfbeb62434d13c364be2,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xcebd0222,
                xxh_64: 0xd55723b69895a964,
                xxh3_64: 0x81f35c50bdabcf0f,
                xxh3_128: 0x5010a7296e627d300c5126bf5dfad88e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe27b0e0d,
                xxh_64: 0x5836388b7e96ab2c,
                xxh3_64: 0x282b4d244863533e,
                xxh3_128: 0xd055720adb60f81b9076ebc24597a4fc,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x9d66e6fb,
                xxh_64: 0xc3c554513a258a6f,
                xxh3_64: 0xa6b1815802a2e04e,
                xxh3_128: 0x1b22e24c292ec1bab7f7a5bcdd02ac7e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xcb44db74,
                xxh_64: 0x0c062fe9432310e6,
                xxh3_64: 0xb980bcafae826b6a,
                xxh3_128: 0xd165a0bf9e7c1ff0df5db0fc797b2e5a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc9e2caa3,
                xxh_64: 0xb5ea2ee9848886e1,
                xxh3_64: 0xf01bb3becb264837,
                xxh3_128: 0x236b41c213f15a8b7bb3f3aa81e3cf87,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x4adb057d,
                xxh_64: 0x3b2f9b86d7a3505d,
                xxh3_64: 0x053f07444f70da08,
                xxh3_128: 0x0550e1dd88b6c17ca499f0a80fd3850a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1ac49503,
                xxh_64: 0xce57013ff2e37492,
                xxh3_64: 0x5c5b5d5d40c59ce3,
                xxh3_128: 0xb9b45065a364c5b95c5b5d5d40c59ce3,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x9f1308d0,
                xxh_64: 0xd81331be4be9af89,
                xxh3_64: 0xd6197ac30eb7e67b,
                xxh3_128: 0x7c2427f7dd163d54d6197ac30eb7e67b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x343d523e,
                xxh_64: 0x85e6707782492f3d,
                xxh3_64: 0x6a043c8acf2edfe5,
                xxh3_128: 0xd3e478b2f3c7d4d86a043c8acf2edfe5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6b8b6dd5,
                xxh_64: 0x83fe8b87a7fb2c98,
                xxh3_64: 0x83cfeefc38e135af,
                xxh3_128: 0x0b9fe6c92758f31483cfeefc38e135af,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x979fde91,
                xxh_64: 0xe3af0e29b09f4f5d,
                xxh3_64: 0xefe82cfd0523d461,
                xxh3_128: 0x4ca024527dbcb172efe82cfd0523d461,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x2024f5b0,
                xxh_64: 0xe2de97f426ff9438,
                xxh3_64: 0xa6b5634825f07065,
                xxh3_128: 0xe7b8eb86fb978789a6b5634825f07065,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xfc605b7c,
                xxh_64: 0x04220be8458fc95b,
                xxh3_64: 0xc304c990dd8eaed1,
                xxh3_128: 0xe3f6b4c2291582b4c304c990dd8eaed1,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x5e18e4f4,
                xxh_64: 0x85df5e87c94c4652,
                xxh3_64: 0x7d332b897562bdc9,
                xxh3_128: 0x8f1e66cfe3dbcc8e7d332b897562bdc9,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7dcdb120,
                xxh_64: 0x9fee450153ce5498,
                xxh3_64: 0xaa11cf8277c09b38,
                xxh3_128: 0x0a439d5130ea3945aa11cf8277c09b38,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x00f67f93,
                xxh_64: 0x867470b86d5d035f,
                xxh3_64: 0xcee1243792d92228,
                xxh3_128: 0x91f72ad8f463333acee1243792d92228,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x360c5063,
                xxh_64: 0xe14ea3ccd8383691,
                xxh3_64: 0xaa0cce41abd3d89a,
                xxh3_128: 0x4441edea487e9271aa0cce41abd3d89a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x44b01a6d,
                xxh_64: 0x291504a9d94b9db4,
                xxh3_64: 0x8635a5bc4489c202,
                xxh3_128: 0x2a95959774e5d11b8635a5bc4489c202,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xec5d3ed9,
                xxh_64: 0x77c6f933875e932e,
                xxh3_64: 0xdeea51b5cdb93095,
                xxh3_128: 0xfa53878500f99304deea51b5cdb93095,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf7b6bc24,
                xxh_64: 0x71f6067ea032ad8f,
                xxh3_64: 0x3c71094b804016fa,
                xxh3_128: 0xd213563f26d5ffc13c71094b804016fa,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x769746c1,
                xxh_64: 0x5baf79c705ca1e7b,
                xxh3_64: 0xe2da45c7400ad882,
                xxh3_128: 0xeba01432c5dcf325e2da45c7400ad882,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xcea24005,
                xxh_64: 0x34c0d99cf5a71a60,
                xxh3_64: 0xa68dfbb1d75c6e8d,
                xxh3_128: 0xbb039d71e9630a91a68dfbb1d75c6e8d,
            },
        ],
    ),
    (
        0xbb40e64d,
        [
            XXHASH_Test_Vectors {
                xxh_32: 0xd0662733,
                xxh_64: 0x7ee7d7c7cc9ee068,
                xxh3_64: 0xbd5d93d868972a62,
                xxh3_128: 0x314ddd7592e905463990c03295b7d619,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb9ff02c8,
                xxh_64: 0x9df078bee384c353,
                xxh3_64: 0x772b22dc13a9e094,
                xxh3_128: 0x4bf7f623208cee98772b22dc13a9e094,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe0f4799e,
                xxh_64: 0x93650983e77c914c,
                xxh3_64: 0x9941578de1228b92,
                xxh3_128: 0x376fb36578c76fe19941578de1228b92,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8540682e,
                xxh_64: 0x8f402b748329e6ca,
                xxh3_64: 0x4deb00a4e754a1c2,
                xxh3_128: 0x1577fde195a9a8ac4deb00a4e754a1c2,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0a122f58,
                xxh_64: 0x658eb079f5c1cc09,
                xxh3_64: 0x12595fbc9995753b,
                xxh3_128: 0x31486e796487bcd8b201698358f9d391,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf061fda4,
                xxh_64: 0x038cc83168c09a03,
                xxh3_64: 0xb20b7c29fa2eac28,
                xxh3_128: 0x9703a3fa0489a0bfd6d5202b186cf69e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb77daada,
                xxh_64: 0x355ab054fa3e5575,
                xxh3_64: 0xd0860a117bf56879,
                xxh3_128: 0xe3f2040e040037e7cc8897de3ac569af,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6d75e1f3,
                xxh_64: 0x53dbcb2b4cf535e6,
                xxh3_64: 0x7038268691acc0fa,
                xxh3_128: 0x7f2a8d8423860859508eafc9ff670f90,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x300635d5,
                xxh_64: 0x98e03900f3c873de,
                xxh3_64: 0x9121d15b24791e57,
                xxh3_128: 0x7de0a5c23335befa08f508211c970763,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x19586528,
                xxh_64: 0x6e803f66d58d2e75,
                xxh3_64: 0xf1391a2dafa3b65d,
                xxh3_128: 0xf815dc670cda30e9322ca5d36a206a96,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x4d4ba74b,
                xxh_64: 0x6addd69e9ac9a4a9,
                xxh3_64: 0x343c50e20d7d4ab9,
                xxh3_128: 0xef57f655434535fb5087448885218bcd,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb101a0cd,
                xxh_64: 0xf4b91ffb75567a9b,
                xxh3_64: 0x1de5e95086ec4932,
                xxh3_128: 0xe47cbdabeac6c2fe1d4966d189b1a994,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x14119b78,
                xxh_64: 0xbb3344be765c5832,
                xxh3_64: 0xae35e3782dc1ddfd,
                xxh3_128: 0x29ca5b5611c658232a114427a5138b62,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x30f4f472,
                xxh_64: 0x500ba3305ac5fd7d,
                xxh3_64: 0x97df7be67263bf6a,
                xxh3_128: 0x721192d2338c5abbf6d36670b887a935,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa15a56ff,
                xxh_64: 0x335b82eb1cc44e1c,
                xxh3_64: 0xdae2b29b1a8180ec,
                xxh3_128: 0x82a85035bc912158ce9e3b083390f44d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb48ad52c,
                xxh_64: 0x3dc27127e2165c37,
                xxh3_64: 0xc48c4b0ae6a7f374,
                xxh3_128: 0x3dd7aee443e926959b605d5127009214,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x53b611ee,
                xxh_64: 0x64a20dea83ea56a8,
                xxh3_64: 0x54dc45325fca1393,
                xxh3_128: 0x9be88bf480c74d2ca37bbefd261171b8,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc3713e40,
                xxh_64: 0x8fade867bcb17c61,
                xxh3_64: 0x281a54564576b38f,
                xxh3_128: 0x838864c29688a6f9281a54564576b38f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc17da340,
                xxh_64: 0x28c3cfb925c439d2,
                xxh3_64: 0x4b13167c8d87e479,
                xxh3_128: 0x03b6456de6022cc14b13167c8d87e479,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xcef50c9a,
                xxh_64: 0xcd4497f41d597160,
                xxh3_64: 0xef5242b9f98a6165,
                xxh3_128: 0x40ea189c22e9b336ef5242b9f98a6165,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x142fdc42,
                xxh_64: 0x4cc4bdbf3b1d9437,
                xxh3_64: 0xba17d0c54903cfda,
                xxh3_128: 0xaad2a68d5c8e07b9ba17d0c54903cfda,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb42737cf,
                xxh_64: 0x8e6177e2379d93a7,
                xxh3_64: 0x653a6f391492318a,
                xxh3_128: 0x404b5b39de331702653a6f391492318a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe0563ad1,
                xxh_64: 0x7c2e32e15052f258,
                xxh3_64: 0x68aeef465d0cdb86,
                xxh3_128: 0x6d79447c48eba1d968aeef465d0cdb86,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x848dd2aa,
                xxh_64: 0xf7ba4039f6237dca,
                xxh3_64: 0x6361a9a1d0890d9b,
                xxh3_128: 0x46eb50895f47862a6361a9a1d0890d9b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x2c17dd5f,
                xxh_64: 0x822c995ea202c02c,
                xxh3_64: 0xe6f696623bab02cf,
                xxh3_128: 0xdc9538f4f2fba7d9e6f696623bab02cf,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x71605f13,
                xxh_64: 0x9bc47d731e0a6ec4,
                xxh3_64: 0xfe4df07dfb2bb628,
                xxh3_128: 0x63e58eb7bf8c4529fe4df07dfb2bb628,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf6295e9d,
                xxh_64: 0xfc78cdf54bc08915,
                xxh3_64: 0x16457687f81d901d,
                xxh3_128: 0x9d82121305e1b58916457687f81d901d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6d19b485,
                xxh_64: 0xe2ee2eaea55440e0,
                xxh3_64: 0x0af6385f17ced03f,
                xxh3_128: 0x83eb2b5982aedc7f0af6385f17ced03f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x50880f92,
                xxh_64: 0xf8af62124e2bd628,
                xxh3_64: 0x6c00d0c3e2748ea0,
                xxh3_128: 0x4749616449e7164f6c00d0c3e2748ea0,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1927b0e3,
                xxh_64: 0xcaa3487bbf6e6cf8,
                xxh3_64: 0xeb0dfe396346a54e,
                xxh3_128: 0xc009e323ac8ad1b6eb0dfe396346a54e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x697e37bb,
                xxh_64: 0xf755efe844788204,
                xxh3_64: 0x9a7cb37e6e62c48a,
                xxh3_128: 0x50d2feccbea2515f9a7cb37e6e62c48a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xcb51eb39,
                xxh_64: 0x95b43272f98eca69,
                xxh3_64: 0x25c1fb224653e13f,
                xxh3_128: 0xeecf064a9e39445525c1fb224653e13f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x22756ca5,
                xxh_64: 0x0bdeefdc057a332d,
                xxh3_64: 0x6f68cee2adec621b,
                xxh3_128: 0xf26f4eda4e006ffc6f68cee2adec621b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x3123367b,
                xxh_64: 0xa67f73999afca700,
                xxh3_64: 0xc3c12db57e4c85c8,
                xxh3_128: 0x16a72efc2b19aba6c3c12db57e4c85c8,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x4c1815e7,
                xxh_64: 0x6d1dacd13b0d5fc4,
                xxh3_64: 0x6eb9608c0d0bb088,
                xxh3_128: 0xf2dde07e1d63a5296eb9608c0d0bb088,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf7cbff80,
                xxh_64: 0x4ce8572f16d0aad6,
                xxh3_64: 0xe4aac9a6c463aaa8,
                xxh3_128: 0xbfb3556e0cf6ad35e4aac9a6c463aaa8,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7d0062b9,
                xxh_64: 0x12fc7dedc769878f,
                xxh3_64: 0xb8ca5a39efade7c2,
                xxh3_128: 0x973efd8281a08eddb8ca5a39efade7c2,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1b183613,
                xxh_64: 0x44b1c336296e5f4f,
                xxh3_64: 0x17afda1abbf4b285,
                xxh3_128: 0xca63f56e586cd1ed17afda1abbf4b285,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x37ca2593,
                xxh_64: 0x8368d54d307755d6,
                xxh3_64: 0x8861d24c7f596fbe,
                xxh3_128: 0x87a60d84394debfc8861d24c7f596fbe,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0d0b84b1,
                xxh_64: 0xbcb2c603148f85eb,
                xxh3_64: 0x8c876944dcc91fa8,
                xxh3_128: 0xee47d3db610e73598c876944dcc91fa8,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x98646553,
                xxh_64: 0x75c6db5ab2201d45,
                xxh3_64: 0x2cf4c3170d2386fa,
                xxh3_128: 0xa82efa33ecfca0b52cf4c3170d2386fa,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xdbd3a61a,
                xxh_64: 0x40d68769baaa022b,
                xxh3_64: 0xc753d2bab609cbd3,
                xxh3_128: 0x70f1a4931856a4f8c753d2bab609cbd3,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xdb9e97ab,
                xxh_64: 0xe005bba275ce5424,
                xxh3_64: 0x8d700e56eca7adbe,
                xxh3_128: 0xbc30278db5752ae68d700e56eca7adbe,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x58f84b53,
                xxh_64: 0xbd0270928cc56e0d,
                xxh3_64: 0xbfa4abe3640e2171,
                xxh3_128: 0x3c7a7645a37afa2abfa4abe3640e2171,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xad4f8adb,
                xxh_64: 0x8120627a3381eb88,
                xxh3_64: 0x836681335317ad9c,
                xxh3_128: 0xcf6cdd70d56e5fe1836681335317ad9c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x5ee86526,
                xxh_64: 0xb85cd92fb89ef101,
                xxh3_64: 0x9c33291ba6c644d7,
                xxh3_128: 0x52a427c79af6374b9c33291ba6c644d7,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6c8f0138,
                xxh_64: 0x571b1ea94ad8f01d,
                xxh3_64: 0xca649f729676b61c,
                xxh3_128: 0x08d4fa7ad2c300ecca649f729676b61c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0a6ab98a,
                xxh_64: 0x65a464c64aac84f3,
                xxh3_64: 0x9dda738999f9bbc8,
                xxh3_128: 0xee91c0b71a5f88239dda738999f9bbc8,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7896c513,
                xxh_64: 0xc80bc851e2dfb09b,
                xxh3_64: 0x453ecb71ecb32848,
                xxh3_128: 0x52e4851ac687ee69453ecb71ecb32848,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x25af57bd,
                xxh_64: 0x9ebeb4d31da14d0d,
                xxh3_64: 0xe8aaa26c00c91d42,
                xxh3_128: 0xd3fcea64be9ac813e8aaa26c00c91d42,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf9048566,
                xxh_64: 0x3d516d799596642c,
                xxh3_64: 0xce7a90312221795d,
                xxh3_128: 0x492be1eaf1d3d091ce7a90312221795d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x89bfe313,
                xxh_64: 0x894404f6ac1a0f35,
                xxh3_64: 0x7947fc4e65aeedb1,
                xxh3_128: 0x299757f4d461f78b7947fc4e65aeedb1,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xbd45e87c,
                xxh_64: 0xec01531e3a92e941,
                xxh3_64: 0xb5081bd75a74c854,
                xxh3_128: 0x71ab392b5c37a7b1b5081bd75a74c854,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf0c21e34,
                xxh_64: 0x9826c69fa8adc3d7,
                xxh3_64: 0x039a8c76415c2f96,
                xxh3_128: 0x1729078d70e53113039a8c76415c2f96,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x2878fc3e,
                xxh_64: 0x4ae9509d59164ca0,
                xxh3_64: 0xca0a0540e572a1aa,
                xxh3_128: 0x5371636c413ca5d0ca0a0540e572a1aa,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x434532ba,
                xxh_64: 0x552fb86765067610,
                xxh3_64: 0xdbe39e1e532d55b3,
                xxh3_128: 0xd0fc7ef3c5091f55dbe39e1e532d55b3,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x06758cf1,
                xxh_64: 0xd2d4bb7ff4d4e932,
                xxh3_64: 0x50577d8f1b82d923,
                xxh3_128: 0x2d7ad8fca47df57950577d8f1b82d923,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xcb24f946,
                xxh_64: 0xcbdece52650111dd,
                xxh3_64: 0xb6f0d9e82e25cd82,
                xxh3_128: 0x0d0cc51a576c3193b6f0d9e82e25cd82,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0db5d929,
                xxh_64: 0xe9ccb5366b96d54a,
                xxh3_64: 0x374b293c077d4b73,
                xxh3_128: 0x928e63cc3ab63241374b293c077d4b73,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x701b6a1b,
                xxh_64: 0x50f2c418f638b096,
                xxh3_64: 0xaa2d5b0750c74374,
                xxh3_128: 0x50f6822409424e8eaa2d5b0750c74374,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8d23c71b,
                xxh_64: 0xebe865cee0ca68ed,
                xxh3_64: 0xeba2b7524d55bf1c,
                xxh3_128: 0xb2539b168afb6bbceba2b7524d55bf1c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1592aac2,
                xxh_64: 0xa37f36d936cc5397,
                xxh3_64: 0x5135eb6a58fcc9de,
                xxh3_128: 0x4b86a985401811355135eb6a58fcc9de,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc45e492b,
                xxh_64: 0x76fb8495d2e5d087,
                xxh3_64: 0x0efe16303ac0288d,
                xxh3_128: 0x87c9c88266b77a380efe16303ac0288d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0831302e,
                xxh_64: 0xb50beca904c8e746,
                xxh3_64: 0xbaead226d92ab13f,
                xxh3_128: 0x5797c375a7fa73e8baead226d92ab13f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8aba9661,
                xxh_64: 0x1f2af4182f56e89b,
                xxh3_64: 0x03c1e36f98e32f47,
                xxh3_128: 0x3ff0ade7e59a667203c1e36f98e32f47,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x00597b45,
                xxh_64: 0x7c184e65a18047d8,
                xxh3_64: 0x049dc6c26c248cbf,
                xxh3_128: 0x64fd0bc41e980003049dc6c26c248cbf,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8ffd9072,
                xxh_64: 0x9555886fb86323f2,
                xxh3_64: 0x70a5f32f87b2091e,
                xxh3_128: 0x9548753f95e9fcf770a5f32f87b2091e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd2dd5676,
                xxh_64: 0xfc465ddc813066b2,
                xxh3_64: 0x1554bdf9f2eb5649,
                xxh3_128: 0xd2da1d9cc8c8913a1554bdf9f2eb5649,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf957dbee,
                xxh_64: 0x8e6d062418dbe449,
                xxh3_64: 0x9c840cc89569670b,
                xxh3_128: 0x3e74f67ef25970e09c840cc89569670b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x507266d3,
                xxh_64: 0xf477425289c67fe9,
                xxh3_64: 0x0d6eaf896e9aaf06,
                xxh3_128: 0x4fe417d8362490460d6eaf896e9aaf06,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe318b690,
                xxh_64: 0xa8b8329baea12daf,
                xxh3_64: 0x467607049c2c37a8,
                xxh3_128: 0xce2949abc8df1f0c467607049c2c37a8,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xac9d3a86,
                xxh_64: 0x071fd954c056a795,
                xxh3_64: 0x11793b7e40a3dc10,
                xxh3_128: 0x90d167d4ba2b716911793b7e40a3dc10,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x21e70939,
                xxh_64: 0xaab8ebc7b8a211c9,
                xxh3_64: 0x119a47a28efa17cb,
                xxh3_128: 0xa7bb1b6c4d6f54d5119a47a28efa17cb,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7f248ac7,
                xxh_64: 0x40e98bbbb71643f5,
                xxh3_64: 0xed254c44a328c7a5,
                xxh3_128: 0xd394b61feb0a2da5ed254c44a328c7a5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xdfeebcb1,
                xxh_64: 0x1d9ed49a8e55f70f,
                xxh3_64: 0xe8634c3cdd859912,
                xxh3_128: 0x8ca360fc6cb7186ce8634c3cdd859912,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa392eb03,
                xxh_64: 0x28d8a1343bcf56be,
                xxh3_64: 0x349bb3e543614a69,
                xxh3_128: 0x2f9bbd3013475ca4349bb3e543614a69,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7b484327,
                xxh_64: 0x02041b816b8f1758,
                xxh3_64: 0xd16b6f999b633766,
                xxh3_128: 0x7139f6f8d1996478d16b6f999b633766,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xbb8e8669,
                xxh_64: 0xa3f5763b7f065d69,
                xxh3_64: 0x75ec193b2f88be40,
                xxh3_128: 0xaf88b4a051360f3375ec193b2f88be40,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0460b6b1,
                xxh_64: 0xba4549c521867bc2,
                xxh3_64: 0x09f3a671b4434bf9,
                xxh3_128: 0x282c91c870729e6709f3a671b4434bf9,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x55896572,
                xxh_64: 0xde9bc0faf020018d,
                xxh3_64: 0xdd50edbd6d5966c4,
                xxh3_128: 0x9389678f55c93226dd50edbd6d5966c4,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x22c23046,
                xxh_64: 0x75e43f2d93554863,
                xxh3_64: 0xa6dffe1933ba5804,
                xxh3_128: 0x85be47eda4bdd641a6dffe1933ba5804,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x39483f1d,
                xxh_64: 0x53000d9dd8a6496c,
                xxh3_64: 0xdd804a93f234da3f,
                xxh3_128: 0xb15a174351334eebdd804a93f234da3f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc611e811,
                xxh_64: 0x5397258729a7f69c,
                xxh3_64: 0xf91b39511edea673,
                xxh3_128: 0x47cf03368fe11bb4f91b39511edea673,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x893cc86a,
                xxh_64: 0x3c2865e0ec560a92,
                xxh3_64: 0x62af216b5cade444,
                xxh3_128: 0x97f7592efb1044b062af216b5cade444,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xeb650d9a,
                xxh_64: 0xd699607171c125e4,
                xxh3_64: 0xdeeb1dbd03048176,
                xxh3_128: 0x7a2faf097a6cbf8edeeb1dbd03048176,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x22822fad,
                xxh_64: 0xcc5cb106d0f6a76f,
                xxh3_64: 0xd1c810f0c0241ebe,
                xxh3_128: 0x8707503712ff71b8d1c810f0c0241ebe,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x08ce32d0,
                xxh_64: 0x53464bbb5039be78,
                xxh3_64: 0x9ec5b4d33ec97527,
                xxh3_128: 0xec1068c59702c55a9ec5b4d33ec97527,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf05b7380,
                xxh_64: 0xc5ea308637febdd9,
                xxh3_64: 0x8ddeb237e6f8041a,
                xxh3_128: 0x9db5ecbf641605288ddeb237e6f8041a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc72ad960,
                xxh_64: 0x4c64c6c4af8d46c8,
                xxh3_64: 0x2ba538b3eeb018c2,
                xxh3_128: 0x8adcff45214102df2ba538b3eeb018c2,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8d1d9b0d,
                xxh_64: 0xc3282f4d852853c0,
                xxh3_64: 0x1c08f1cb453e9e8b,
                xxh3_128: 0x22996b42475e36361c08f1cb453e9e8b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x9146ecce,
                xxh_64: 0x7c7243657f28031c,
                xxh3_64: 0x5db6de24f6991f6b,
                xxh3_128: 0xee3985b4cd029bc85db6de24f6991f6b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x87072d36,
                xxh_64: 0xb6b1b000692fd6d8,
                xxh3_64: 0x771c49027e857199,
                xxh3_128: 0xd7c1691af45ee66d771c49027e857199,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x18b42f12,
                xxh_64: 0x6cf85d9033e12805,
                xxh3_64: 0x2cab705bdc835057,
                xxh3_128: 0x5de57fc633158bb52cab705bdc835057,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1f9ddffc,
                xxh_64: 0xac831e34a630ad5e,
                xxh3_64: 0xd2e0533e55d1f334,
                xxh3_128: 0xee60bf480bd560c7d2e0533e55d1f334,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x2b6eecfd,
                xxh_64: 0x9595009c15a91e2a,
                xxh3_64: 0x6d880b6e98cc9ef7,
                xxh3_128: 0x59e80b179f527c9e6d880b6e98cc9ef7,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6a65a2b3,
                xxh_64: 0x8c9699d1132cae80,
                xxh3_64: 0xa32327c8b18341e9,
                xxh3_128: 0x399f733919d0d4b5a32327c8b18341e9,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xcc3478f8,
                xxh_64: 0xa8b83622a8967321,
                xxh3_64: 0x5c8e93f3461d20b1,
                xxh3_128: 0x658256b06ff21f3a5c8e93f3461d20b1,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xab2ab5c0,
                xxh_64: 0xbd5c3cf32353a377,
                xxh3_64: 0x35c179c9774b18b8,
                xxh3_128: 0x6850970363a8fd8435c179c9774b18b8,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xfbef4371,
                xxh_64: 0x57089e7c2e0bbeca,
                xxh3_64: 0x75bcf65c02fb8f9c,
                xxh3_128: 0x6943c5fe315c7c7b75bcf65c02fb8f9c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x56991999,
                xxh_64: 0x73b30cbc0427d032,
                xxh3_64: 0xfae40391db8faec7,
                xxh3_128: 0x8beac2b7d7ccb040fae40391db8faec7,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa60dccff,
                xxh_64: 0xe092ff08fb6a68b4,
                xxh3_64: 0x15d848c9c18c6752,
                xxh3_128: 0x5e2c3dbb7327e23f15d848c9c18c6752,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x71f9b107,
                xxh_64: 0x3f78106aff66f5a2,
                xxh3_64: 0x6402ce6a3be9d71d,
                xxh3_128: 0xb0998a8c0fd35b266402ce6a3be9d71d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xfb00d123,
                xxh_64: 0x5b9ce8d2bd7c3a2d,
                xxh3_64: 0x78b1c5bd3c75e737,
                xxh3_128: 0x02ba1d32ada678a078b1c5bd3c75e737,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x592d878a,
                xxh_64: 0x772e5cd2d7badec1,
                xxh3_64: 0x26a2537f71bf49df,
                xxh3_128: 0x328186be2c0d0b3126a2537f71bf49df,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xec02b2c3,
                xxh_64: 0xb80feace1f3c95ac,
                xxh3_64: 0x112a1944e2048de5,
                xxh3_128: 0xd1d917baa2a83ec9112a1944e2048de5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb2af8701,
                xxh_64: 0xc59518271d0f4281,
                xxh3_64: 0x3d16b08e9111e2fb,
                xxh3_128: 0x2fde16d043ed1aa73d16b08e9111e2fb,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x00b24b18,
                xxh_64: 0x6dd7458b2d27c684,
                xxh3_64: 0x65fde69457430180,
                xxh3_128: 0x49bf83a0741d9cdb65fde69457430180,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf9e2cb08,
                xxh_64: 0x6ede8ae1ce4a22ca,
                xxh3_64: 0xa26ec1a76026f7d4,
                xxh3_128: 0x12c77ed800faa6b0a26ec1a76026f7d4,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6a685b04,
                xxh_64: 0x394a38cc24b3d018,
                xxh3_64: 0x20db1f929866ebb5,
                xxh3_128: 0x8ddf2a0c6daa939820db1f929866ebb5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x5441ebdd,
                xxh_64: 0x08a8703951f2f7c7,
                xxh3_64: 0xab9c4efded5ff0f5,
                xxh3_128: 0x0ff337bd61e71c23ab9c4efded5ff0f5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd7751ee0,
                xxh_64: 0x9ecd1d44328350d2,
                xxh3_64: 0xdf9c28e72f5608a1,
                xxh3_128: 0x5f2973272c16baa0df9c28e72f5608a1,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd803c6ab,
                xxh_64: 0x3e821436a14eb2ad,
                xxh3_64: 0x00aa1d1c2e4f8169,
                xxh3_128: 0x7af2adba6175b80700aa1d1c2e4f8169,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8c5b0df6,
                xxh_64: 0x1ebf44503080440e,
                xxh3_64: 0xe0ae740fc9a008ca,
                xxh3_128: 0xbef8dfdd5a90fa7ee0ae740fc9a008ca,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x42b8039a,
                xxh_64: 0x23bc90e7a4344663,
                xxh3_64: 0xd79907cf3fe2bc79,
                xxh3_128: 0x7317ea6bbc0ff4d0d79907cf3fe2bc79,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x837abc3d,
                xxh_64: 0xd723d74ec31d721a,
                xxh3_64: 0xe8bf4ddd852b3345,
                xxh3_128: 0xa0a9cf3f87213c9fe8bf4ddd852b3345,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x9f69ac40,
                xxh_64: 0x9dd0c7a85dcaa22b,
                xxh3_64: 0x7c6620f7ee605c40,
                xxh3_128: 0xaaecea33e4942e977c6620f7ee605c40,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1f84b67c,
                xxh_64: 0xb20f2ea2205f92a1,
                xxh3_64: 0x1dc9107482c86e5e,
                xxh3_128: 0xbb1747028b1e66cc1dc9107482c86e5e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xfaad474d,
                xxh_64: 0x812f9fd78f9c667b,
                xxh3_64: 0x62f3cb58ad9dd03c,
                xxh3_128: 0x2a492f88982a764662f3cb58ad9dd03c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe955223c,
                xxh_64: 0xe41a36c173ecf456,
                xxh3_64: 0x9c09d8cc65971b29,
                xxh3_128: 0xe0630f3bc3835d969c09d8cc65971b29,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x546bc62b,
                xxh_64: 0xdd899b20ca59a628,
                xxh3_64: 0x3e821fde137f0aef,
                xxh3_128: 0x011407529974e5c13e821fde137f0aef,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa5535f73,
                xxh_64: 0xe427bf0f9ebe1c37,
                xxh3_64: 0x857db46904538bb9,
                xxh3_128: 0xa6c23eb34a738f26857db46904538bb9,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb8c14749,
                xxh_64: 0x09cc2604618ccb99,
                xxh3_64: 0xc3ad4f17064bd74d,
                xxh3_128: 0xc14972650ee530f7c3ad4f17064bd74d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb8646312,
                xxh_64: 0x6cc5fc5de32433b5,
                xxh3_64: 0xc48e3b460ea98d41,
                xxh3_128: 0xf68bbbb6f2d62322c48e3b460ea98d41,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf0ce8d6f,
                xxh_64: 0x8402915ab87b130b,
                xxh3_64: 0x567e7649805bb542,
                xxh3_128: 0x060ea861808437db567e7649805bb542,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x081b04a4,
                xxh_64: 0x071f5673f1ac61a0,
                xxh3_64: 0x9033ec9907e59f7f,
                xxh3_128: 0xa92b3c21d1e1c19f9033ec9907e59f7f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa42ba302,
                xxh_64: 0x4d7bf7c79270ee5e,
                xxh3_64: 0x42e6a40c9d43717c,
                xxh3_128: 0xae97e6d4828e730d42e6a40c9d43717c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xfbe58c7b,
                xxh_64: 0xf3d3d6932ab131a9,
                xxh3_64: 0xe79e305f6df49f9e,
                xxh3_128: 0xdfa71cd15f98d00ee79e305f6df49f9e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x5f47db02,
                xxh_64: 0x4bde2617af717257,
                xxh3_64: 0x4a60b4ba191a45ac,
                xxh3_128: 0x11d2835ba59a999c4a60b4ba191a45ac,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xef37a9b4,
                xxh_64: 0x626234662e512ed4,
                xxh3_64: 0x3959f14b19fd542f,
                xxh3_128: 0x10bc7bbe12158c043959f14b19fd542f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc626fbf4,
                xxh_64: 0xcefa23c4908017de,
                xxh3_64: 0xa01e9702939d781e,
                xxh3_128: 0x691e6799f3cd53227c37fb453bbba0a4,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xfc763585,
                xxh_64: 0x28ab538427cc58ce,
                xxh3_64: 0xc0dfd6d468a9ff4d,
                xxh3_128: 0x9905494c9a3c8e4015f7f05ba7d1a7d2,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x997cdc98,
                xxh_64: 0x83f11ee3e87c8212,
                xxh3_64: 0xc1fcfbd87d151977,
                xxh3_128: 0xffc3ca7d08bc153e4bcf5b1fcbea11db,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x220b7dd3,
                xxh_64: 0x067f7cb7d6472baf,
                xxh3_64: 0xbc20dada1f44cd72,
                xxh3_128: 0x96d049842f1badcd0c7677c9ac4754c2,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x274a3c60,
                xxh_64: 0x16bc525d378ac776,
                xxh3_64: 0x54f111c0154e6c25,
                xxh3_128: 0x562a3393f34e8d64716a525d2f26a9e3,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x99d511b0,
                xxh_64: 0xba70461a977ccf74,
                xxh3_64: 0x63c39cae75fae2d7,
                xxh3_128: 0x93fdae14f6100b1d4f861585dc7f7e9c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb5b3f065,
                xxh_64: 0x0c3d3479d4bfcebb,
                xxh3_64: 0x02c0efa6119d1e14,
                xxh3_128: 0x708ab7d7b83cfee00833ecef6a286bb1,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x5f705833,
                xxh_64: 0x9829d3addcb02a18,
                xxh3_64: 0x4c2613013e8cca37,
                xxh3_128: 0xe313cfcf1338b49dd3965bb5d9b795f1,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd4efaef5,
                xxh_64: 0xb81dc64a12eadaf9,
                xxh3_64: 0xd924c434240b7b51,
                xxh3_128: 0xb07dbb071c00a2383181082c942e5c3c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x9fdb9c1d,
                xxh_64: 0x1d90a50d13ea4b22,
                xxh3_64: 0xf5c57baf3e440454,
                xxh3_128: 0x11fc0648874a269d7a8446ec9e39947e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa9e01c26,
                xxh_64: 0xe755db2a89d065b5,
                xxh3_64: 0x1850cbba77b8b5ff,
                xxh3_128: 0xfcf7511c79f31813ca1415ae01005e2e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x451f763e,
                xxh_64: 0x4baccb37e1a43d13,
                xxh3_64: 0xd16801b3337eec32,
                xxh3_128: 0x9e74cba0dc42d9dcbc983686efac8c0a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe881d4dd,
                xxh_64: 0x2195307a29c70693,
                xxh3_64: 0x6566f7a46d937421,
                xxh3_128: 0x26de7da1dad5219a58ffc4c99ec827e1,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x42490d35,
                xxh_64: 0xe0f4beb75a5ea6ff,
                xxh3_64: 0x9bc898cccfd16edd,
                xxh3_128: 0x766cf669b575ec91d4c7c3fca46b67ad,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb0a3c9ed,
                xxh_64: 0x37f02ca003975ee8,
                xxh3_64: 0x6a6565197a9cd093,
                xxh3_128: 0xb7ed511256d79024a18c4721dab53bc9,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x3ec82259,
                xxh_64: 0xb8fa228409b273d5,
                xxh3_64: 0x3595de70c4482eeb,
                xxh3_128: 0x3153f7af9533c032b2e5c4a607f42a85,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x63731ad3,
                xxh_64: 0x575992781d23a78a,
                xxh3_64: 0x735d304125753cea,
                xxh3_128: 0xd819ca703caebe2c71df744cc2455642,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xad4d500b,
                xxh_64: 0xaccef00d8fe005cd,
                xxh3_64: 0x4f89525bd31639ab,
                xxh3_128: 0x56769afe40a77f3cc52091e7ed1f182a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa6abc322,
                xxh_64: 0x46f5046dadbc7e3d,
                xxh3_64: 0x491bfd8524be00dc,
                xxh3_128: 0x96f94d138c91c1532557fa0a45f7e86e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe38b99da,
                xxh_64: 0x6c28c5cea1404d65,
                xxh3_64: 0xe5377bcb0638b2c1,
                xxh3_128: 0xa58f8e840872c00583f3ce6fadf26053,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x41205694,
                xxh_64: 0xfa387ad4dbcf2f88,
                xxh3_64: 0xb89fb560f9db7860,
                xxh3_128: 0xd848b28c247ece78f3ba6f27a653e702,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8d6bc5c2,
                xxh_64: 0xb94654eb7c9f985f,
                xxh3_64: 0xe32002430741dc56,
                xxh3_128: 0x44c9a9dc2d19216ae0be9ea2a6a8c264,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x2f7ed6a8,
                xxh_64: 0x8db7df98d8413ee6,
                xxh3_64: 0xdfa1035c9f3e5dc4,
                xxh3_128: 0x6152250fe5107db01da339cae0327e31,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x89781aba,
                xxh_64: 0x3f1c13332e91ffc7,
                xxh3_64: 0xa38dd464c7b840b7,
                xxh3_128: 0x13f18ad86dd8b2e3728a740eee7c4a5c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x3bd6106a,
                xxh_64: 0xf2563e4d5a5a6688,
                xxh3_64: 0x836481a9e3a82aa7,
                xxh3_128: 0xddab27e72e0adce2e1dfcec3be1258d5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb68b6da6,
                xxh_64: 0x11274f2c124b2d3e,
                xxh3_64: 0xc32a03e27a642ea8,
                xxh3_128: 0x30aa1976276b4ac8b5bbce69a8294383,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x21a10872,
                xxh_64: 0xcc4c0110b9249af8,
                xxh3_64: 0xb1e6ff1bf8b8b129,
                xxh3_128: 0xd023303fe65aa9a4ddd6cbc45ae65546,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x9321da86,
                xxh_64: 0x06005336f91b8bc9,
                xxh3_64: 0xfd3c4d3e101f7203,
                xxh3_128: 0x4e2fd48715156e9765e74d24efc59ff8,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xef752de5,
                xxh_64: 0x7d319a9d60c60fd4,
                xxh3_64: 0x227eb3a14dac0bdc,
                xxh3_128: 0xa1d4b36ca47fbee3b0562e972077864a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x44ec7592,
                xxh_64: 0x54d338d003f290cb,
                xxh3_64: 0xf5358681486acd18,
                xxh3_128: 0xcd9a60efd835758d5858249639320f22,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x68657c30,
                xxh_64: 0x4f82be4db6ba9b0c,
                xxh3_64: 0x319084c1e4466f7f,
                xxh3_128: 0x605fdbfbc1da2ce97fcf3be587650c86,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x190194db,
                xxh_64: 0x7e024b929891b237,
                xxh3_64: 0x321993643b8e4cac,
                xxh3_128: 0xe3d9f033976f30adcaf42f4c912553cd,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x41603a20,
                xxh_64: 0x29b60cf641fd7680,
                xxh3_64: 0x3370983ca01e0214,
                xxh3_128: 0xbc3b116a72bc10fd44acb18a49e219e8,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe17a20f0,
                xxh_64: 0xd0ab889f7899a46e,
                xxh3_64: 0x1f9932a0c0ea08c6,
                xxh3_128: 0xa612c786bcb5eaa68b1cd5c6a0f06334,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xdff5e3b3,
                xxh_64: 0x837be8d7f9e3dabb,
                xxh3_64: 0xae5016cef85b41ca,
                xxh3_128: 0x7ff862b0a750cde12154c4f560747fb3,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x180dd0e3,
                xxh_64: 0x76194eee4369f5df,
                xxh3_64: 0x776c221ebb411f6e,
                xxh3_128: 0xe23295f9995d9bb2378642f6eac5b86d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc755bed5,
                xxh_64: 0xbb66fb24f51f7ac2,
                xxh3_64: 0xd66fbd1370ac04b2,
                xxh3_128: 0x2a4f0cb6464c692edb78d24a92b6dd09,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xfd91b34c,
                xxh_64: 0x5e8ae5f87fce7039,
                xxh3_64: 0x460b1f2157dbe606,
                xxh3_128: 0xa79d87d62ec0f5e9989eac7b4694b502,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb4c00c29,
                xxh_64: 0xc5e0de88c153f80c,
                xxh3_64: 0x02d14820ef4bb399,
                xxh3_128: 0x1921778af5574a5e7c19931633687d1f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x996b43f0,
                xxh_64: 0x5b04ea36c5de4274,
                xxh3_64: 0xedb7160e1a1da2fd,
                xxh3_128: 0xf15cef7d5e593da5b8b5774e14089f0e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x263b114f,
                xxh_64: 0xcd83252f84a4530d,
                xxh3_64: 0xbcde7f15f93d1703,
                xxh3_128: 0x97540dac49aaa8cbfa6e202330927889,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x89165437,
                xxh_64: 0x4f6359e8ab012361,
                xxh3_64: 0x6569bc9b545b1e32,
                xxh3_128: 0x3fd852b1dff82c42588f1aac5ad9536e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf8c1d50c,
                xxh_64: 0xa16ceee492129071,
                xxh3_64: 0x9dd002549fd1708d,
                xxh3_128: 0xb45d42f3c02825ca070c5d8454b52aad,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf8bdbdd6,
                xxh_64: 0x28221b357cbea90a,
                xxh3_64: 0x77d8df4395a14d35,
                xxh3_128: 0xa23981e109cb16af733152187a766dc0,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd512018f,
                xxh_64: 0x7e60d5155c281f0f,
                xxh3_64: 0xb6bb18adbb9f65a2,
                xxh3_128: 0xded55a212a3410c854a75128738f7802,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6fd315d7,
                xxh_64: 0x3a057dadbd28eb6c,
                xxh3_64: 0x9f83bbf9aba0730f,
                xxh3_128: 0xfbe7d8840691a708c36b2b193b43857f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x18f1d651,
                xxh_64: 0x9e73e1c0b08a5b63,
                xxh3_64: 0xad3be1ba9dfcbff7,
                xxh3_128: 0x85949e4d7492280706e71fd2f00f025f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0ea98439,
                xxh_64: 0xd51c8450d24194c0,
                xxh3_64: 0xad869625149ac945,
                xxh3_128: 0xa668f0548de5783c04e33cbd26011186,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd2ae7eac,
                xxh_64: 0x2b345c5375646284,
                xxh3_64: 0xe0efd46f37fc4398,
                xxh3_128: 0x3a42444aa865c1382dcaf0bd6407080d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd248c92a,
                xxh_64: 0x3a03581771d045e9,
                xxh3_64: 0x18ff024dd9c1835e,
                xxh3_128: 0x0d1452cdfe38cfe80d07c71935e43038,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x5238ef55,
                xxh_64: 0xb42e771e8e3fb8ce,
                xxh3_64: 0x2190550a14c78b68,
                xxh3_128: 0xba6f545f7d99835c49dd7b27ec11e271,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd7eac3fa,
                xxh_64: 0xb755ec07d0c89015,
                xxh3_64: 0xddcedeba21afa86a,
                xxh3_128: 0x65a011936c2f4e767093deb27bb7c998,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7f1c15b4,
                xxh_64: 0x46da8a8c695ff0b8,
                xxh3_64: 0x73ad4ce4ec3c7be7,
                xxh3_128: 0x63bd10f7bc704844b96390c39e22bd98,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x304f72a7,
                xxh_64: 0x79a31e9a9ca830dc,
                xxh3_64: 0xf34327ba57faec8b,
                xxh3_128: 0x0ee674f1fde3f1f20d99a77f90794361,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6b1f3942,
                xxh_64: 0x92dc94c1b22f1c67,
                xxh3_64: 0xf10b70fbf19ddf74,
                xxh3_128: 0x6007cd6aff9ea796354ef5cce39947e5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x83ca365a,
                xxh_64: 0xa8d5e80f595786df,
                xxh3_64: 0x5006c9c8ca6ab7bc,
                xxh3_128: 0xd5512f514c3dadb7f2d2d15edfab0c79,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x3dd3a893,
                xxh_64: 0x5e377402e8596846,
                xxh3_64: 0x0bb7e04a4f68faf9,
                xxh3_128: 0xbe14cf262274942ab7d4ee231f38bb6f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xceb2bc25,
                xxh_64: 0xbd741cb95616e90f,
                xxh3_64: 0xc2d9ab3f5bf95a43,
                xxh3_128: 0xe34b746f4fe60b71644bf325fa720417,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf1adf576,
                xxh_64: 0x92b7fd4a4f1efc07,
                xxh3_64: 0x8f9b331723a2a876,
                xxh3_128: 0xa7885cc4750b700655c96f1703091254,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x4611e3e4,
                xxh_64: 0x917bd15f614bd598,
                xxh3_64: 0x8f02c68867383f5b,
                xxh3_128: 0xd2d2932780d94812b45b9d1098ebfb9e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x69893d38,
                xxh_64: 0x53d70c87c21ea266,
                xxh3_64: 0x50af887f9f291807,
                xxh3_128: 0x870ee56646a96a3aeef80899011a7ed5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x76ed2be5,
                xxh_64: 0x62aeb335bea6a750,
                xxh3_64: 0x77f3e6e5ef3324e8,
                xxh3_128: 0x663beb73333164f03a3a4d8fd834764b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xed4d1e51,
                xxh_64: 0x8bd377938cee9b9f,
                xxh3_64: 0x0fc369924d2359a8,
                xxh3_128: 0xb067f3a929c69173b0ce90178cb52ab4,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x431c60fc,
                xxh_64: 0x1599c64833c45573,
                xxh3_64: 0x77534d446540ec56,
                xxh3_128: 0xcf860f856e857c87f84e1570a199505c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x9a113e64,
                xxh_64: 0xe12a349c3553e899,
                xxh3_64: 0x710e746a7c267a4b,
                xxh3_128: 0x3a0c9fa7fbbccd8c8cb83e4dda9d3ba5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x20ca842e,
                xxh_64: 0xbc6ab8d43df158d9,
                xxh3_64: 0x3588c3243784b992,
                xxh3_128: 0x1d64bedd84f1cfc29452d24b3cafa235,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf0bc2ec7,
                xxh_64: 0x99fc76185ad13e5c,
                xxh3_64: 0xedb7203b5333800a,
                xxh3_128: 0xfd78e4453184cc22448d86094d59f2dd,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x9631a02e,
                xxh_64: 0x5127d3f6666700dc,
                xxh3_64: 0x83c3935a970942c1,
                xxh3_128: 0x531f576098410ed60ed5a48e165527e2,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7ec7c012,
                xxh_64: 0x98129e6384c00228,
                xxh3_64: 0x4708ba9df1195697,
                xxh3_128: 0xf1c693d16c984f27875f3d8d4ac529f9,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc78e7839,
                xxh_64: 0xf39ec6eb09e53622,
                xxh3_64: 0x7524f462f4b673e4,
                xxh3_128: 0xe2b38163efcb96a63a248e9db74acf89,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x14204026,
                xxh_64: 0x84d14e80285016b1,
                xxh3_64: 0xa4a70fecb2a3dddf,
                xxh3_128: 0x20e75ac9c77aa2411913574728f80f58,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7e48ad9f,
                xxh_64: 0x39339c12869b5540,
                xxh3_64: 0xd11d597419bce2de,
                xxh3_128: 0x5dea39eab3ca8247c66b60b9f777daf7,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8c57c9b7,
                xxh_64: 0xfabc1c55ea8e9a67,
                xxh3_64: 0xa5829192a96727a7,
                xxh3_128: 0xa71e1a7a066f8e008c5457c77a66acd0,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x9b73d18d,
                xxh_64: 0x46bb9f4eaede343b,
                xxh3_64: 0xc1107b50c3494e87,
                xxh3_128: 0x0f2ef9d941efc0e31963ea9a846c4bd1,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xfb1afed1,
                xxh_64: 0x95b7c475ae38df9a,
                xxh3_64: 0x2cf136f846af7d75,
                xxh3_128: 0xc9e76899659bea865596069ad926be4e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa1e5c1c9,
                xxh_64: 0x5126a4033cbce8ce,
                xxh3_64: 0x597a0728c370f9b0,
                xxh3_128: 0xee8dae8266ee2795b1b91fda24209b66,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xdac43fe3,
                xxh_64: 0x6b1a1d9144676415,
                xxh3_64: 0xa9280ea2c0e8fe9b,
                xxh3_128: 0xe6142427d3bf5fc3ae1b081b63f35560,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x66bed59c,
                xxh_64: 0x27ed8d143df5eaba,
                xxh3_64: 0x81917221d7c790ad,
                xxh3_128: 0x9cf0d53891f78fd23b5d7cac1cfb5cd5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x20df8e65,
                xxh_64: 0x1807aad58e73e89b,
                xxh3_64: 0x10a5894b0e35a082,
                xxh3_128: 0x1d151d0c20503c73a2387bea00befc90,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x5e4c3688,
                xxh_64: 0x7af6865a4a28be93,
                xxh3_64: 0x4c299015ec23abea,
                xxh3_128: 0xb1348d9e1a19e55879903c6f76a9eac7,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x95252a32,
                xxh_64: 0x482304b0c6e7b307,
                xxh3_64: 0x7e29e56eda83a2b1,
                xxh3_128: 0x03410543ffe98924e71f550ba6a183a2,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe3be66e5,
                xxh_64: 0x45436f478e77593e,
                xxh3_64: 0x9e75e3e50867119f,
                xxh3_128: 0xcca40800253262f58fc9fbe2ca03399a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x117f8061,
                xxh_64: 0x9334e891df39a314,
                xxh3_64: 0xc422222b47bd45a3,
                xxh3_128: 0x4b93a1e3ba4732dc160a78f304b8d9b3,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xbdfe57bb,
                xxh_64: 0xc73f326a9c3cf963,
                xxh3_64: 0x5d9dd64b59350ac5,
                xxh3_128: 0xc09869d45f0ff3a860b50e4309ee8566,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x79341782,
                xxh_64: 0x6fe34b03a35650aa,
                xxh3_64: 0x6c763a2c2196dce8,
                xxh3_128: 0xe797b37d1fb88ecb5cce0d844aa730b6,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6caa48af,
                xxh_64: 0xb33c75b4e2cbab36,
                xxh3_64: 0x7b70380330d6cdd9,
                xxh3_128: 0x5969e2a662a8d4fff0f278383c0f9818,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1e99d846,
                xxh_64: 0xa4d4797ef61501b7,
                xxh3_64: 0x345c3bc55e79bbe1,
                xxh3_128: 0xc7631c7f0f916c936bfc402afdd9e2c1,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0263fd34,
                xxh_64: 0xefab0fbf5d39b508,
                xxh3_64: 0x4b6f125af74f1a67,
                xxh3_128: 0x1100d1370b5b7264bf6117d0854e423c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x3edc77ff,
                xxh_64: 0x8bb702208ed23f0d,
                xxh3_64: 0xe08b780a7965532c,
                xxh3_128: 0x28362885ced8b565916c62f56c7c1bc6,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x42ba255b,
                xxh_64: 0x4db2a1271b75f567,
                xxh3_64: 0x57d201a7d59be241,
                xxh3_128: 0x2b58cf7da06bd705d18739c639e1ed30,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb91a08fb,
                xxh_64: 0x6df9d7b7a3b5f4ab,
                xxh3_64: 0xf68d0268496617cd,
                xxh3_128: 0xfb9a63890f0f44f6e4f50b04c0ed86af,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc9d8e64f,
                xxh_64: 0x52ed59dbd293af00,
                xxh3_64: 0xe8f023d5149c9804,
                xxh3_128: 0x9dee485a3d2a00bddedd2781eb917e69,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xdc20271f,
                xxh_64: 0xb6646da7158e8447,
                xxh3_64: 0xeb3d8745f106f197,
                xxh3_128: 0xb72166c3ae25423535f901720393aae3,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe3172005,
                xxh_64: 0x6e81cfbbe77c4f84,
                xxh3_64: 0x4f3d56e833fc3144,
                xxh3_128: 0xf4915d236a35fdf078636b83862ac194,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x2b1071cd,
                xxh_64: 0xf8d5623864ca3b76,
                xxh3_64: 0xf55c5d2e5615dbe9,
                xxh3_128: 0x7ca9651e58267164f6cb53fddccc9f3a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd314011c,
                xxh_64: 0x0a4aa9215981609d,
                xxh3_64: 0xb79d34db1272d130,
                xxh3_128: 0x88d5fe477b60f06cd91e29dfc01586c9,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xccdc4d9c,
                xxh_64: 0x4e1aead7957dae64,
                xxh3_64: 0x6678cd55ed885d27,
                xxh3_128: 0xfca1b23b83c31ae5db9d638aeeee4fec,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x70940a90,
                xxh_64: 0x4c059ea44aa7e9f5,
                xxh3_64: 0x528e2b04066a0406,
                xxh3_128: 0x52e914de53ad7136f24fc00513930920,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe4a78023,
                xxh_64: 0x04babaf3f489e33d,
                xxh3_64: 0xe19c6a2369a545be,
                xxh3_128: 0x9705ae04438038ac2449c2eb4dc35ec5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x2a282545,
                xxh_64: 0xe9623a2eb65fc20b,
                xxh3_64: 0xd763daa629bf7ed3,
                xxh3_128: 0xae69d9c569d3f10008da80cc13213338,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xdf95d142,
                xxh_64: 0x05d47b7b6b2c6304,
                xxh3_64: 0x1b4774f4312bb6d2,
                xxh3_128: 0xb971e02196f22c8144d0bd236f1af462,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1f23a862,
                xxh_64: 0xfc70ebddca2a31d9,
                xxh3_64: 0x535cb9a2f604fdaf,
                xxh3_128: 0x68dcadebe0e781ed74b69222b8b1ead2,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8f9405bc,
                xxh_64: 0x692872d50a9a4e14,
                xxh3_64: 0xd26c785b9020cece,
                xxh3_128: 0xca1529ffd62acb6c48afcbe350b1ce9c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd496108f,
                xxh_64: 0x7d470a8f04c96ed3,
                xxh3_64: 0x078ae9fc8b7b854d,
                xxh3_128: 0xf2cf580405dec6abf949049061144502,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x79a66883,
                xxh_64: 0x083082177f388c44,
                xxh3_64: 0x5e76ee9dc6adbf88,
                xxh3_128: 0x280039b7f113af5097d3efa0ee20f9ce,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe6541ad1,
                xxh_64: 0x1b77755ae1012716,
                xxh3_64: 0x758d56f05327828a,
                xxh3_128: 0x786e55915d5b53034005ee315b9f6433,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x203e799d,
                xxh_64: 0x1e609db7be71d29e,
                xxh3_64: 0x83891862f8fe33cb,
                xxh3_128: 0x1deab04f674533ac1588b267f346bc33,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xcc391a02,
                xxh_64: 0x2ba22790d89c2305,
                xxh3_64: 0x52f8529212a7e262,
                xxh3_128: 0xa86f297be37fabc33807975125cee050,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe1ff6626,
                xxh_64: 0x0f317a19af3e245d,
                xxh3_64: 0x2bbb092cb74ae70e,
                xxh3_128: 0x0e1a53a96d4c5e9bdcbfb982dc543f7c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb503d810,
                xxh_64: 0xc765232036719ba6,
                xxh3_64: 0xe16067da8000d10d,
                xxh3_128: 0x459f1c5f07faee68c995ac177ca68c2e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xcfb8516e,
                xxh_64: 0xba9886f0e099072f,
                xxh3_64: 0xa92f3ab3103fcad6,
                xxh3_128: 0x66be2dc9f2a2561db85da5166b2f90b2,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa35c9f04,
                xxh_64: 0x15e484dcae03a085,
                xxh3_64: 0x1a7b12b95fbe571d,
                xxh3_128: 0xbe7ddbfd547a439a14ca38e32297a5eb,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x01345f15,
                xxh_64: 0x8b30bec620cb5a5a,
                xxh3_64: 0x69291b770fadb95e,
                xxh3_128: 0xd4ed01a46cbb4b7469291b770fadb95e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc4eaca26,
                xxh_64: 0x888d306da8d8b45f,
                xxh3_64: 0x3af457bc3e4611e4,
                xxh3_128: 0xe9f98fba728efa5d3af457bc3e4611e4,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7abdf78b,
                xxh_64: 0x9ea07693f8cfeeda,
                xxh3_64: 0x8ab72b24e663b316,
                xxh3_128: 0xc72daabe0d1a80908ab72b24e663b316,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xceca8150,
                xxh_64: 0x5be0a266563cd3e6,
                xxh3_64: 0xeeffc60f03127440,
                xxh3_128: 0xb95631738642b922eeffc60f03127440,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xadad860d,
                xxh_64: 0x80c3bf84b1fbfd4a,
                xxh3_64: 0x1fda9b7c5d0b737f,
                xxh3_128: 0x5a620f04d53f9d781fda9b7c5d0b737f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x353ac2a6,
                xxh_64: 0x260c833f18a13839,
                xxh3_64: 0xa0459c904772a26e,
                xxh3_128: 0x88e89c410979e6caa0459c904772a26e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1bb16e22,
                xxh_64: 0xb8cfa2049b73df44,
                xxh3_64: 0x905332df6c80892e,
                xxh3_128: 0xe7194bb4393079c6905332df6c80892e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe738b56f,
                xxh_64: 0x460e6c1b1e0c911b,
                xxh3_64: 0x57407767ba6447be,
                xxh3_128: 0x49abc885559de8f857407767ba6447be,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd3ae5ac4,
                xxh_64: 0x7c6ae0eff22d759e,
                xxh3_64: 0x87ee530e398d81f0,
                xxh3_128: 0xc9f400be0bf7b72687ee530e398d81f0,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8c5461f1,
                xxh_64: 0xe3e99c8304666e99,
                xxh3_64: 0x03562540b9ae221c,
                xxh3_128: 0x667cf73d86b3326203562540b9ae221c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x716f989c,
                xxh_64: 0xf3075ea7525e0348,
                xxh3_64: 0xfb8df0ca69fa0915,
                xxh3_128: 0x7b30452b98deba74fb8df0ca69fa0915,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x85de91f2,
                xxh_64: 0xcf85f018011b7ad0,
                xxh3_64: 0xb17e01d859dcf82b,
                xxh3_128: 0xd976263f6243ffefb17e01d859dcf82b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xae2722e4,
                xxh_64: 0x1b9bac0760373983,
                xxh3_64: 0xf07bb18021c2cc80,
                xxh3_128: 0xa1aeceef561ba342f07bb18021c2cc80,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x3451f08c,
                xxh_64: 0xd88a3405b6b6c363,
                xxh3_64: 0xb09162bfd76f5bc5,
                xxh3_128: 0x4124c97b4a24ee41b09162bfd76f5bc5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1dec5ee9,
                xxh_64: 0x53598bcee06927e9,
                xxh3_64: 0x3390448889b2f665,
                xxh3_128: 0xaeba71169abdd4853390448889b2f665,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xaa0ed097,
                xxh_64: 0x0d9e7c9858a92786,
                xxh3_64: 0xa216e7f4b1ac08a1,
                xxh3_128: 0xf01d32eaebe09806a216e7f4b1ac08a1,
            },
        ],
    ),
    (
        0x2a,
        [
            XXHASH_Test_Vectors {
                xxh_32: 0xd5be6eb8,
                xxh_64: 0x98b1582b0977e704,
                xxh3_64: 0xb029411ff43d84d2,
                xxh3_128: 0x16c20acd33f7af2f3c1d09e9fe249164,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7d1f9bba,
                xxh_64: 0x83a7b47f8d92d727,
                xxh3_64: 0x5cf10f10bf2dd245,
                xxh3_128: 0xea04d3fd8852dd2a5cf10f10bf2dd245,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xbe51c789,
                xxh_64: 0x725cdd2ab637db9c,
                xxh3_64: 0xf7cde6d9396042b0,
                xxh3_128: 0xc2a7999eddc557ccf7cde6d9396042b0,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0bcdc729,
                xxh_64: 0x87555a3d7289893f,
                xxh3_64: 0xf7b52e1a5374e638,
                xxh3_128: 0x05c1ad8f281703c6f7b52e1a5374e638,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7f168140,
                xxh_64: 0x3229fbc4681e48f3,
                xxh3_64: 0xc6cdfefca8e389e5,
                xxh3_128: 0xe5703e4f92e590a19871214b43bdc0ac,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xacc086e0,
                xxh_64: 0x1c66448f3fc7ca7e,
                xxh3_64: 0x66801b538ad4f350,
                xxh3_128: 0x9aee00721bf1020e4d1770adaa01d195,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xdb19169a,
                xxh_64: 0xb86be2a776625df3,
                xxh3_64: 0x063237bb624d5e83,
                xxh3_128: 0xc244b5174a3e2cf0fbe9361f6429b4f0,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7ba9286b,
                xxh_64: 0x6da11601fb44cf55,
                xxh3_64: 0xa5e4542a7e42465a,
                xxh3_128: 0xbfba9cb456d2761a317190ed821e28df,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x40285dcf,
                xxh_64: 0xb71b47ebda15746c,
                xxh3_64: 0x4596708167f8eb2e,
                xxh3_128: 0x2cfa9c76b30022aed642fe262db8476f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe33e47b1,
                xxh_64: 0x5a6b1816035e2b3e,
                xxh3_64: 0x36f74a3007a50077,
                xxh3_128: 0xc7b062a7d04eb4efc8cad30749b89b94,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x4f81f5e9,
                xxh_64: 0x9c627722e59c2b44,
                xxh3_64: 0x20a0e29eb3ba32d0,
                xxh3_128: 0x863b4adbdedd505010325407e43a1c94,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x639fe68d,
                xxh_64: 0x972681a6118af4c8,
                xxh3_64: 0xfe3da03974743e90,
                xxh3_128: 0x88746a58517b776b4df5f717e603bf84,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x628607e7,
                xxh_64: 0x9311611dd8d44ee9,
                xxh3_64: 0xe7e738a70bf51c17,
                xxh3_128: 0xb3f94f0047d8c6c8a3f3078dc75f4f1e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xfd743805,
                xxh_64: 0x54d38e64ec5c6ea3,
                xxh3_64: 0x2aea6f5cec52fdc7,
                xxh3_128: 0xa15530f92a422da22cdc042f1d464cbc,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0089008f,
                xxh_64: 0xe26516295ad5eb7c,
                xxh3_64: 0x149407cb3c151f69,
                xxh3_128: 0x0701934d55e103feacf02a066ba06295,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc89086cd,
                xxh_64: 0xa67ec694e077f966,
                xxh3_64: 0x57973e8054b0b80d,
                xxh3_128: 0x7b49ab81d9bd8823a43aef2e3f04a7bd,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7cecf6ee,
                xxh_64: 0xcf492c84babef8b1,
                xxh3_64: 0x4140d6ee25b0da7a,
                xxh3_128: 0x492844e135b8d0a38729bb749cddf3e7,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x866be6b4,
                xxh_64: 0x1351a54a18d85efb,
                xxh3_64: 0x02e54d3ddb3cd686,
                xxh3_128: 0x154c0d3b2b6ab8da02e54d3ddb3cd686,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xcec9bbfb,
                xxh_64: 0x8c92adf6c8a03b46,
                xxh3_64: 0x8d6b12d6ca7a63a1,
                xxh3_128: 0x93e044e5b5ce678c8d6b12d6ca7a63a1,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe876dac4,
                xxh_64: 0xf75daf9c9a109b2a,
                xxh3_64: 0x241755ccf1679126,
                xxh3_128: 0x58d9968e9e9c3165241755ccf1679126,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8bce9668,
                xxh_64: 0xfee3e0f0e70119de,
                xxh3_64: 0x0d730969ba4ea009,
                xxh3_128: 0xf31ee6829ff049ce0d730969ba4ea009,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x50b81357,
                xxh_64: 0xe05dbe178ed306c8,
                xxh3_64: 0x5f71aac438bf3a65,
                xxh3_128: 0x9c42f01f216fb8d55f71aac438bf3a65,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1407db3e,
                xxh_64: 0x5f3f1ee25e780f04,
                xxh3_64: 0x07214ee02aa534b5,
                xxh3_128: 0x78a78c8edbf841da07214ee02aa534b5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf1dc5f80,
                xxh_64: 0xa107842359f052e4,
                xxh3_64: 0x24df93980ca3686c,
                xxh3_128: 0x6ea6e85b983c228924df93980ca3686c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb7684d5d,
                xxh_64: 0x4cd7216a70cfba39,
                xxh3_64: 0x33011dec249a9d9f,
                xxh3_128: 0xf102dabc21bd0f6933011dec249a9d9f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x5eb7bb46,
                xxh_64: 0x09417e694556dc49,
                xxh3_64: 0xadabce2833c16c6f,
                xxh3_128: 0xc6016e07903bc7d8adabce2833c16c6f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1d005e07,
                xxh_64: 0x5087063fe62b5a03,
                xxh3_64: 0xc58135ac937c8ea4,
                xxh3_128: 0x224cdcf6dada4e2bc58135ac937c8ea4,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf45c1176,
                xxh_64: 0xdea319d86ae272f0,
                xxh3_64: 0x0aa92ad0c8cba836,
                xxh3_128: 0xadffce44c965dd960aa92ad0c8cba836,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x71b6c3d7,
                xxh_64: 0x7a15e3fdc3c884bf,
                xxh3_64: 0x79bb92a010e7c0f5,
                xxh3_128: 0xa72e27387f5b868679bb92a010e7c0f5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x5f26e6d3,
                xxh_64: 0x75b3845e0fc8ca0e,
                xxh3_64: 0x9c397f34fb8b8131,
                xxh3_128: 0xa6e5c783a2fbf33b9c397f34fb8b8131,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xab67c3c7,
                xxh_64: 0x536694bcadbc82fb,
                xxh3_64: 0xf4d2b100940454b6,
                xxh3_128: 0xb625f80cfacc5ccaf4d2b100940454b6,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xdc771a05,
                xxh_64: 0xd624bb12d3b4547a,
                xxh3_64: 0x6cb14e3661cdb2ce,
                xxh3_128: 0x4b2685e1848b3a286cb14e3661cdb2ce,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7a3ae9d0,
                xxh_64: 0x6ee45b55df0b109b,
                xxh3_64: 0xc55936baa24e0b4d,
                xxh3_128: 0x5758d9232a4fbee2c55936baa24e0b4d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x46fd9fad,
                xxh_64: 0x8eda66ce1a04e6ac,
                xxh3_64: 0xbd1e6857fd9f0520,
                xxh3_128: 0x16f1193abc6fae6ebd1e6857fd9f0520,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6579e162,
                xxh_64: 0xf92704fc5e3d6c42,
                xxh3_64: 0x02801796fea9c322,
                xxh3_128: 0x9ee4e53acdc5d7cf02801796fea9c322,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xcfc93a3b,
                xxh_64: 0xd5dac98697a2e928,
                xxh3_64: 0x1d2c5ed022739506,
                xxh3_128: 0x44dd17df255edd301d2c5ed022739506,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x97f9a6ff,
                xxh_64: 0x765bd2daf5d988ba,
                xxh3_64: 0xc90211e92b4cae50,
                xxh3_128: 0xfb13bdf718fbd98cc90211e92b4cae50,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x60098b08,
                xxh_64: 0xfd79e1503993a159,
                xxh3_64: 0xf38e68e5203c703d,
                xxh3_128: 0xa1f07239d2980842f38e68e5203c703d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd3f89f07,
                xxh_64: 0x3d68d467247b1ddb,
                xxh3_64: 0xcf6eadb794e81b31,
                xxh3_128: 0x8266d279d49912a5cf6eadb794e81b31,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd9928c48,
                xxh_64: 0x6cc5a421923c35b1,
                xxh3_64: 0xdcad73b4ef69ee27,
                xxh3_128: 0x35a8c28ebb928358dcad73b4ef69ee27,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6705709f,
                xxh_64: 0x578fd249a20603f0,
                xxh3_64: 0xc0ae80f0e02f1d97,
                xxh3_128: 0xe85d54683273b60ec0ae80f0e02f1d97,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1e65924f,
                xxh_64: 0xdc194ebe18a95e3e,
                xxh3_64: 0x6a8038b7710eba25,
                xxh3_128: 0x8b7d04c25b344b996a8038b7710eba25,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x943b8627,
                xxh_64: 0x7d6485eae97be8ec,
                xxh3_64: 0x94eeed3870649790,
                xxh3_128: 0x45acdf8c578a034b94eeed3870649790,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf0183967,
                xxh_64: 0xa0aa2fd2a3f59515,
                xxh3_64: 0x3e85a27f63e4c7b6,
                xxh3_128: 0x0e8754ca9f2ef6093e85a27f63e4c7b6,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x38f732d1,
                xxh_64: 0x1a4560eed41bfcd4,
                xxh3_64: 0x00f92e9ac9b46cbf,
                xxh3_128: 0x9609aa98c1c27ad700f92e9ac9b46cbf,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xeee6a85a,
                xxh_64: 0x92fc43450d44e1c6,
                xxh3_64: 0x785d83306ae72d94,
                xxh3_128: 0x8bb2105c61c31220785d83306ae72d94,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x5f37acec,
                xxh_64: 0x7f089a1ec1e1d325,
                xxh3_64: 0x1fa6620edfaf4de5,
                xxh3_128: 0x732811902366f1401fa6620edfaf4de5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x007e038f,
                xxh_64: 0xe52b5c13f155fec1,
                xxh3_64: 0x17ec92285d02ceff,
                xxh3_128: 0x052fdd7634a560de17ec92285d02ceff,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa7a5e034,
                xxh_64: 0xa0bd466c0311343c,
                xxh3_64: 0x998f032f613dc35f,
                xxh3_128: 0xdf19cd82778f89eb998f032f613dc35f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x80894a18,
                xxh_64: 0x80b21029a7976dfc,
                xxh3_64: 0xf29a8241c4942de7,
                xxh3_128: 0xfded8fddb77e510af29a8241c4942de7,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xdee43fc2,
                xxh_64: 0x3f9f7fa6608a0e5f,
                xxh3_64: 0x3aa2535c3c1ab899,
                xxh3_128: 0xdbcaf8ae1088127f3aa2535c3c1ab899,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xad4f5f11,
                xxh_64: 0x28e9a3ed251e1415,
                xxh3_64: 0xccb0382f96800f3a,
                xxh3_128: 0xa5d24de3a386dbc0ccb0382f96800f3a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xdaafd2a0,
                xxh_64: 0xc8f63442a71904a3,
                xxh3_64: 0x83fdc47ab68f7bdc,
                xxh3_128: 0x62cf7d3bc0ea0b6b83fdc47ab68f7bdc,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb6605d9e,
                xxh_64: 0xa50462f5f609aeff,
                xxh3_64: 0xed96f92b78105fbb,
                xxh3_128: 0x3973b66426b143daed96f92b78105fbb,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x61aeaeeb,
                xxh_64: 0x15798936328f4967,
                xxh3_64: 0x6fe66d364dec5d31,
                xxh3_128: 0xb2c681ca395627746fe66d364dec5d31,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc650ac25,
                xxh_64: 0x4baab483cfeb27f1,
                xxh3_64: 0x2fbb3f435af1e228,
                xxh3_128: 0x4f6cf49ec032fddc2fbb3f435af1e228,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf4484a51,
                xxh_64: 0xcb7bbfde1fbeb85f,
                xxh3_64: 0x9ca724c8bece6fec,
                xxh3_128: 0x0ab3f4524f009c699ca724c8bece6fec,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x3e353391,
                xxh_64: 0xa0d5874d62e15bb5,
                xxh3_64: 0x29b41eac6a59a1b9,
                xxh3_128: 0x26b30a141cf66eb329b41eac6a59a1b9,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x67737e47,
                xxh_64: 0xb908b7d82eee7d3d,
                xxh3_64: 0x840dd9f08a50e739,
                xxh3_128: 0xb7631848d6deeceb840dd9f08a50e739,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x88def8e8,
                xxh_64: 0xa6293b341fef52a4,
                xxh3_64: 0xc949100c43b264d4,
                xxh3_128: 0xed6bb22ce5f97a0cc949100c43b264d4,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc6ee2a3b,
                xxh_64: 0xcc82072b04decd80,
                xxh3_64: 0xae187eb99ddf666b,
                xxh3_128: 0xa72921b998c4ab9bae187eb99ddf666b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x9bf55755,
                xxh_64: 0x440a2172f5499c01,
                xxh3_64: 0x7c5d500a1999ddbd,
                xxh3_128: 0xfbb87783932f5c0d7c5d500a1999ddbd,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd0af3655,
                xxh_64: 0x964483ecb4e225cd,
                xxh3_64: 0x80026f9997c6205a,
                xxh3_128: 0x6db76d84fa85811080026f9997c6205a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x39cb2d55,
                xxh_64: 0x2270dcfc33731d32,
                xxh3_64: 0xd3aa611da337705b,
                xxh3_128: 0x84ec2f04dabe004dd3aa611da337705b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x4c4fffc3,
                xxh_64: 0xc84a5e28ac76e17e,
                xxh3_64: 0x174176da869c1a12,
                xxh3_128: 0xb26ff71d3cb777aa174176da869c1a12,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x11f9d4ad,
                xxh_64: 0xcc0217e39557a7b7,
                xxh3_64: 0x9e1501b248094cbe,
                xxh3_128: 0xf07b0bb8536fabe79e1501b248094cbe,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x605f2eee,
                xxh_64: 0x565186eb806fd6d9,
                xxh3_64: 0xb26338cc2d6ee53a,
                xxh3_128: 0xe50a192740ae9cfeb26338cc2d6ee53a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x29421a0f,
                xxh_64: 0x3848baa3f942033b,
                xxh3_64: 0x1a5d54efc8fbe6ec,
                xxh3_128: 0x93dd8dfccbaeb8341a5d54efc8fbe6ec,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x43f23455,
                xxh_64: 0xf9f8e7f33c66e1cd,
                xxh3_64: 0xeb4c9c9579d4bb62,
                xxh3_128: 0xe802385aa6cee612eb4c9c9579d4bb62,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb2374a90,
                xxh_64: 0x7cc1024d0e2a0323,
                xxh3_64: 0xaf4ee9b67150745c,
                xxh3_128: 0xe0b7fb71b44d0617af4ee9b67150745c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0f27f32c,
                xxh_64: 0xcc305bab437f9c30,
                xxh3_64: 0xe1403fa7bf510a43,
                xxh3_128: 0xc9550ca99b94b952e1403fa7bf510a43,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x9ff13e9b,
                xxh_64: 0x6abf9f6cf3e9b8ba,
                xxh3_64: 0x50b2c72052338dc5,
                xxh3_128: 0x1891b5850eb88b7250b2c72052338dc5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe38c18d8,
                xxh_64: 0xaab41b2640e3ecbc,
                xxh3_64: 0x26114fd324dc0b22,
                xxh3_128: 0x20824918fc39856926114fd324dc0b22,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7595a876,
                xxh_64: 0x15a0fd22e52c1711,
                xxh3_64: 0x65dfc2e001c91ab0,
                xxh3_128: 0x2dd3c6f32008874065dfc2e001c91ab0,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xefa485e6,
                xxh_64: 0xaeefbbb1ff7d1068,
                xxh3_64: 0x880f56738f2e0669,
                xxh3_128: 0xfdc260af481f2b6f880f56738f2e0669,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x3556a07f,
                xxh_64: 0xda32b51665ac05a5,
                xxh3_64: 0xb8a35295a6576752,
                xxh3_128: 0xe9961d8f96361fb3b8a35295a6576752,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x67ca5118,
                xxh_64: 0x801af9b835322479,
                xxh3_64: 0x0dbf4c97100da853,
                xxh3_128: 0x4b7a7c88024a38b20dbf4c97100da853,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x9e57257f,
                xxh_64: 0xf2f605600717c9c6,
                xxh3_64: 0x68595565a5724903,
                xxh3_128: 0xba59324ba9096e9f68595565a5724903,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x4fab9820,
                xxh_64: 0x70cf468c5c236be3,
                xxh3_64: 0xa8fb6906b31e09af,
                xxh3_128: 0x5196309b1112117ea8fb6906b31e09af,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xfd0ad430,
                xxh_64: 0xd6176ce428a940c3,
                xxh3_64: 0x0330ec0ffa12304e,
                xxh3_128: 0x18774ee40ebc19870330ec0ffa12304e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x224e8b7d,
                xxh_64: 0x1836bd1d3eb09afc,
                xxh3_64: 0xed3bf28226c71d94,
                xxh3_128: 0xcf27822683811199ed3bf28226c71d94,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x60dd0b77,
                xxh_64: 0x7813dd4baf8fcf58,
                xxh3_64: 0x5c06cba91f9ec84d,
                xxh3_128: 0x38b4db74a89efac85c06cba91f9ec84d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6ac5576c,
                xxh_64: 0xa2cb76ec319826f4,
                xxh3_64: 0x23d6e897522f85c0,
                xxh3_128: 0x0bf7e0790ade845723d6e897522f85c0,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xef4a13bd,
                xxh_64: 0x028ac6e0e519d4fe,
                xxh3_64: 0x6eaa1fef2aeb3f14,
                xxh3_128: 0x2bc94153b8208f796eaa1fef2aeb3f14,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb8a52124,
                xxh_64: 0x8aa3ce36a4a4b239,
                xxh3_64: 0x8dfcccec812c7294,
                xxh3_128: 0xe6b6d9469744bc828dfcccec812c7294,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa99602af,
                xxh_64: 0x0955d512cbddafe4,
                xxh3_64: 0xa9c58ffb1ee28a22,
                xxh3_128: 0x8df5636e66f8afb7a9c58ffb1ee28a22,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x982be137,
                xxh_64: 0x5e94cd7c067b9157,
                xxh3_64: 0x2683056db6fa8ad8,
                xxh3_128: 0xf28cea844ed0fcd12683056db6fa8ad8,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x2bffcd9f,
                xxh_64: 0x32bcab2f3b64e7a4,
                xxh3_64: 0x92babec07da8ded4,
                xxh3_128: 0xee27a6f71b0935a892babec07da8ded4,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe7efa333,
                xxh_64: 0xc61467d167110552,
                xxh3_64: 0xc7e4558a964f71e8,
                xxh3_128: 0x9de1bbbc91dc941ac7e4558a964f71e8,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe25f8fb9,
                xxh_64: 0x170bd11f1b58343f,
                xxh3_64: 0xe642a77410b39e13,
                xxh3_128: 0x8d583f3025f46b12e642a77410b39e13,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x5e95936b,
                xxh_64: 0xe40aa0aa6826fe61,
                xxh3_64: 0x9826b734b29d555f,
                xxh3_128: 0xed7131ce8f4211d49826b734b29d555f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x216c598a,
                xxh_64: 0x321bcfda6fa0e1c3,
                xxh3_64: 0x0ab1d37bc5a31ded,
                xxh3_128: 0xabb920492a4c69d10ab1d37bc5a31ded,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1f696265,
                xxh_64: 0x95e477d6f8b57c9c,
                xxh3_64: 0xd1b73069610c1d55,
                xxh3_128: 0x422b807d67cc9db8d1b73069610c1d55,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1181514e,
                xxh_64: 0x77ec1b82e4e553e6,
                xxh3_64: 0xd77fa77029858335,
                xxh3_128: 0xdf1506ad8ab70decd77fa77029858335,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe4688e02,
                xxh_64: 0xcfda61d8e80e31e0,
                xxh3_64: 0x537a82e9f83622d8,
                xxh3_128: 0xff7996cb1adabc8a537a82e9f83622d8,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd076f682,
                xxh_64: 0xdd35b637bec729c6,
                xxh3_64: 0x9de512a8fe601388,
                xxh3_128: 0x6b15d7ecc39694739de512a8fe601388,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x84eb820c,
                xxh_64: 0xeeb7d9450416af82,
                xxh3_64: 0x1b374492fa495925,
                xxh3_128: 0xfad10816cc165a061b374492fa495925,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x526cff46,
                xxh_64: 0xf250cee6ed7ddf28,
                xxh3_64: 0x5206acbfcac3e614,
                xxh3_128: 0x16f8d3c735603e4d5206acbfcac3e614,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x5f03ec92,
                xxh_64: 0x6ef569156c370049,
                xxh3_64: 0x190c84fd0f389642,
                xxh3_128: 0x3996f0f6119440ba190c84fd0f389642,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x4d479b61,
                xxh_64: 0x78527e9ba23bfaf4,
                xxh3_64: 0x91f9bcd9b497a6e9,
                xxh3_128: 0x79b3ac9adb5f289191f9bcd9b497a6e9,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x19536412,
                xxh_64: 0x1bedc765c826d5cc,
                xxh3_64: 0x032ad1a444c53d0a,
                xxh3_128: 0xc15c225b64fa7316032ad1a444c53d0a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x37d77205,
                xxh_64: 0xa47cf8ba52ad4c8b,
                xxh3_64: 0x41592947ef98ba7a,
                xxh3_128: 0x6fdbf3e7e249986641592947ef98ba7a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1009ff45,
                xxh_64: 0x13eae2f296fafca6,
                xxh3_64: 0x94dda3c5a3137e38,
                xxh3_128: 0x8caa6fe612c3202194dda3c5a3137e38,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xfef41f9e,
                xxh_64: 0x1521820407e8500f,
                xxh3_64: 0x111c370a9b1802a4,
                xxh3_128: 0x354ffef1d6cb9b15111c370a9b1802a4,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x66b93a20,
                xxh_64: 0x1af76d75b1d1a6f5,
                xxh3_64: 0x4fc4caa63a353e56,
                xxh3_128: 0x3706878abb4f9b144fc4caa63a353e56,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x3a4043ae,
                xxh_64: 0x4fcd79516633bd41,
                xxh3_64: 0x04fbf4d2349841ad,
                xxh3_128: 0xb832aa41c4ac771d04fbf4d2349841ad,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x94bd9deb,
                xxh_64: 0x2d976f44ec541b2d,
                xxh3_64: 0x707c02fafe11c348,
                xxh3_128: 0xeeca87d851c326c1707c02fafe11c348,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf2b6c4c3,
                xxh_64: 0xfeb526c2b8928104,
                xxh3_64: 0x34a5c723713ef60f,
                xxh3_128: 0x9e66a656ab27530b34a5c723713ef60f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x020d7607,
                xxh_64: 0x4f17877320b3c188,
                xxh3_64: 0xad39f8d8d097ff55,
                xxh3_128: 0x0eca388035b59511ad39f8d8d097ff55,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xec5724fa,
                xxh_64: 0x7dbc269067c51d5a,
                xxh3_64: 0x964468c8b73f0741,
                xxh3_128: 0x61e8e47a744e97af964468c8b73f0741,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf9247f0b,
                xxh_64: 0x66fa6b2a9a193575,
                xxh3_64: 0x2603a88da9e71ea5,
                xxh3_128: 0x272808c5d4992f372603a88da9e71ea5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf493976f,
                xxh_64: 0xaf016b7750f4f33a,
                xxh3_64: 0x278f53c34f8ae951,
                xxh3_128: 0x31766a1ed7cd332a278f53c34f8ae951,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x080cf74a,
                xxh_64: 0x68e2d9a448492689,
                xxh3_64: 0x94a876493da62ee6,
                xxh3_128: 0xda63155a991dcd3294a876493da62ee6,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x04ab4fb1,
                xxh_64: 0xbb6143df479cabb0,
                xxh3_64: 0xc3b0068a712f6499,
                xxh3_128: 0xa1a75a638efc0fcdc3b0068a712f6499,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x73319ad4,
                xxh_64: 0xe8d9721601136b38,
                xxh3_64: 0x51a3ce12e9ef74dc,
                xxh3_128: 0xabcca2da5cec41b151a3ce12e9ef74dc,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x57a9135e,
                xxh_64: 0x25974bd1f6132ff8,
                xxh3_64: 0xa04944df72012057,
                xxh3_128: 0xb29e0e7fbd69c152a04944df72012057,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x9ac56c82,
                xxh_64: 0x7bc0724330d1f8e3,
                xxh3_64: 0xb5525b8e4f825777,
                xxh3_128: 0x1a39ccc7081eb526b5525b8e4f825777,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb0ce1984,
                xxh_64: 0xfb77b818eb410ae1,
                xxh3_64: 0x18ae9c239cf9abed,
                xxh3_128: 0xa0fdbf8e9db9619018ae9c239cf9abed,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6ee24793,
                xxh_64: 0x368495077f8857ff,
                xxh3_64: 0xb74a8377512d385b,
                xxh3_128: 0xfbaec1f406a533b2b74a8377512d385b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x4f96ff98,
                xxh_64: 0x33f46f5fc875e189,
                xxh3_64: 0x892607812c77471e,
                xxh3_128: 0x4d7545c6d2651ac0892607812c77471e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb81abe2f,
                xxh_64: 0xf3491ab91a1b71ca,
                xxh3_64: 0xe19d7c605f3cd403,
                xxh3_128: 0x2d1108bc98c15802e19d7c605f3cd403,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6fca62a1,
                xxh_64: 0x325e5d4318ac34b5,
                xxh3_64: 0x322aea06f45291e6,
                xxh3_128: 0x2141b7e1f18f389a322aea06f45291e6,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf9ba4b14,
                xxh_64: 0x969e664b2de41dae,
                xxh3_64: 0x64d9a963f9a633e9,
                xxh3_128: 0x4083e5ed7cff1cd264d9a963f9a633e9,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xfbd32cb8,
                xxh_64: 0x03c52645ba86cc76,
                xxh3_64: 0xcbcba05ae591b0d7,
                xxh3_128: 0x777d8ea9f68d775acbcba05ae591b0d7,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0c8ac736,
                xxh_64: 0x2ce40d4d1d6cdf17,
                xxh3_64: 0x6f2db2881692f7ed,
                xxh3_128: 0x042bd69998de6b2e6f2db2881692f7ed,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa4737995,
                xxh_64: 0x5dffef50a1b508e5,
                xxh3_64: 0x9f39c370be6599ba,
                xxh3_128: 0xcbc196981695fbcc9f39c370be6599ba,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xdb1f40f3,
                xxh_64: 0xc453a853b875f9b8,
                xxh3_64: 0x53fdae0308e8ae0c,
                xxh3_128: 0x8ed63cdc8063a8cc53fdae0308e8ae0c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd59926b3,
                xxh_64: 0x2f00e871a83332be,
                xxh3_64: 0xa79ddd730e5a97c0,
                xxh3_128: 0x10ab105fa64e0195a79ddd730e5a97c0,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x218e7363,
                xxh_64: 0xadf70eca42670ad0,
                xxh3_64: 0xe540e5e564b0728b,
                xxh3_128: 0x70e4626a168130fde540e5e564b0728b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6311d090,
                xxh_64: 0xc0edb1c7b374aefb,
                xxh3_64: 0x790dcb1b9aee75c9,
                xxh3_128: 0x94071940084aee4ed39c65dc67c1022f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xdbfd1b31,
                xxh_64: 0xb9282ff6a42d65d7,
                xxh3_64: 0x352e34eb9f928835,
                xxh3_128: 0x85f4a145fc603a7c831d1082e3d744ea,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xfe97eeab,
                xxh_64: 0x81ba587fcc9a50d8,
                xxh3_64: 0x85cf878fcfb5d9d3,
                xxh3_128: 0x31a773291c283a707fd2e4572d4e1522,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0147f40d,
                xxh_64: 0x7723c1f100c7701a,
                xxh3_64: 0x18da248a0ea16012,
                xxh3_128: 0x044d94c2a2a826f862018b8c9956ad16,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6a722f75,
                xxh_64: 0x9a7dc403637b42ec,
                xxh3_64: 0x311a990175a92f2b,
                xxh3_128: 0x0d75e2de8fef624dd1e8a043effff489,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x31d7a31f,
                xxh_64: 0x407c74d6937cc452,
                xxh3_64: 0xb94ddc7f588a772e,
                xxh3_128: 0x36dfb46f1cec5640b760d3ef709ab956,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x79341522,
                xxh_64: 0x8f956a6523fa311d,
                xxh3_64: 0x5d453b72221014cd,
                xxh3_128: 0xf1223a4bece8a9ce0e9828595b6f7ff3,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xcf71e987,
                xxh_64: 0x7fc1128088946bc3,
                xxh3_64: 0x9432367dfa1b753a,
                xxh3_128: 0x99023c5a6037f54325a53ea387c58c8d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7a30b35a,
                xxh_64: 0x219da6824f426e0c,
                xxh3_64: 0x423ddfdb33b036df,
                xxh3_128: 0xda97c2d5ffd3a9efc576b9b05c41fd36,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8df9ed3a,
                xxh_64: 0x9ac3b0865abacac0,
                xxh3_64: 0xd02a22991301c200,
                xxh3_128: 0x6c8c0a0e65e84e5cf676502dbe92aaf5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x2df3e49c,
                xxh_64: 0xfcd72bec8efb88ab,
                xxh3_64: 0x25be1ab1b0b6edc7,
                xxh3_128: 0x771bce6989ba044345dc67271973fbd5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd0635b9d,
                xxh_64: 0x58e37e76e77a1954,
                xxh3_64: 0xb1eb349545ea567b,
                xxh3_128: 0x5f5edcd5d173cb3321697de99b814e69,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6fabd5bd,
                xxh_64: 0x2ef6839b2cc396fe,
                xxh3_64: 0x4d156d357e8f9573,
                xxh3_128: 0xf8920cf816fa944cf361bcfca8ddb064,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa0a8e911,
                xxh_64: 0xf39170e4fdc898cd,
                xxh3_64: 0x98a1ba0c20ea6ec7,
                xxh3_128: 0xd5b9fc6dc5695be7765fb7ef61d9cedf,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf7f3bc0a,
                xxh_64: 0x024f91ec213b4f80,
                xxh3_64: 0x3c0208721b993000,
                xxh3_128: 0x5de89833a683d9d2040dfc009966123d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x318ff3ee,
                xxh_64: 0xce9e9421b2c48dbd,
                xxh3_64: 0xcaa7d4a9c4954c0e,
                xxh3_128: 0xd80c0b85e59490e3082cb437a6edd7ef,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xbe84ee4d,
                xxh_64: 0x77cd7b73069750df,
                xxh3_64: 0x09ccefd266f1afcf,
                xxh3_128: 0x7e7cd3a5e4dd1055646a784b265830ad,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf08b5c43,
                xxh_64: 0xe31d088af1ce6949,
                xxh3_64: 0x06397c8e8180b356,
                xxh3_128: 0xeec7bb7366fdb2fe598edb076faa62b1,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x525aa8af,
                xxh_64: 0x0c7095459453cbd9,
                xxh3_64: 0xf5cdd26c81d07d66,
                xxh3_128: 0x07e023a82eeb6affe034fe89e11768cf,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x851ffafc,
                xxh_64: 0x724eef679d88d8ea,
                xxh3_64: 0x3f2a3740bf0d7734,
                xxh3_128: 0xdff36589c75a866052c99e830de4eddc,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x378d9d06,
                xxh_64: 0xecb601b30bdb8abc,
                xxh3_64: 0x4fa436e478ef5354,
                xxh3_128: 0x0d7ba65f99d513796d6fa8b704eac8a9,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x2c011c27,
                xxh_64: 0x6a1c99d6b2612259,
                xxh3_64: 0xcdc982caa94ff985,
                xxh3_128: 0x086bbe0949da53a1f0b3418735a366e5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x46c33d6c,
                xxh_64: 0xd4bc02d383459229,
                xxh3_64: 0x356878d7d218ac34,
                xxh3_128: 0xdb42db1959894850580b5c70efa1fc7f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf2529ea8,
                xxh_64: 0x597eb81d5f80f03b,
                xxh3_64: 0xe7c65fde0142f5a1,
                xxh3_128: 0xc9334746c3384d22f7fab500708b9d13,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc1c5072d,
                xxh_64: 0xdd0a0c10ba82ff4f,
                xxh3_64: 0x4f984e37d68ef495,
                xxh3_128: 0xb20429f9e402b30c3c5adf2c20f91075,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb36f6aa2,
                xxh_64: 0xd061b8ecf6a0e777,
                xxh3_64: 0x7bcb6d496fa7d4fb,
                xxh3_128: 0xadbc60b507dbd96e00ae563812e65dba,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x83873139,
                xxh_64: 0x02aa0b3179b1ae32,
                xxh3_64: 0x0d6df1cf850acadb,
                xxh3_128: 0x21df993d072464d9ae9b44dbe9ac2b3d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xfbe33113,
                xxh_64: 0x178a9cbb4c2bc89a,
                xxh3_64: 0x6b3f0f3a153f46e0,
                xxh3_128: 0x3004635e74a5c983576c3c35712e60c3,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x2aeeb49e,
                xxh_64: 0x1617914e95c76c8c,
                xxh3_64: 0xc3520b29ac83feee,
                xxh3_128: 0xb112315142fdaf988873d7eeea51a38d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf97157c4,
                xxh_64: 0x65f326cbfc5afdd8,
                xxh3_64: 0xd418e801518bf9e8,
                xxh3_128: 0xe026981ac83581278fe60c9a0255a9f8,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc0f56471,
                xxh_64: 0xbe9092037ab96df4,
                xxh3_64: 0x1aee233124216521,
                xxh3_128: 0x4842f5761db80e10eb83ad4dd1c51c45,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa2713cf6,
                xxh_64: 0x5382ae93ff6cf72d,
                xxh3_64: 0x203f0e240765ac09,
                xxh3_128: 0x830cccb65b5df50352739c35f23616a9,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x72dcaad8,
                xxh_64: 0xd913f50ac6821f3e,
                xxh3_64: 0x07df198052822331,
                xxh3_128: 0xab267f0260f834f05c16aabec9ce1348,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x30e0155c,
                xxh_64: 0x607daab642d0c730,
                xxh3_64: 0x149e94e613a7a666,
                xxh3_128: 0x872245d55b233447d6958b139fa8287c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xafdf7e87,
                xxh_64: 0x4e42b805b59ee5e0,
                xxh3_64: 0x6ee795f693377752,
                xxh3_128: 0x790c2d913bafbbedb7834b567f819184,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x2a93b76a,
                xxh_64: 0xcaff78c9f93db466,
                xxh3_64: 0x4db704b8b52f862a,
                xxh3_128: 0xadfbc07ef2479ae77dc539d97db612f6,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0b3efbf0,
                xxh_64: 0x831cbfd28c882661,
                xxh3_64: 0x529cc074f330949d,
                xxh3_128: 0x4ce9c1366edf6bbbf2938e5879b67861,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x3f31aa8f,
                xxh_64: 0xf4897f6bfd94c15b,
                xxh3_64: 0x6104f7a7903c19be,
                xxh3_128: 0xed80b0eecd4de965c532c16b3405369c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x832c7722,
                xxh_64: 0xe2a7a7793b27b2c9,
                xxh3_64: 0x85d7143f175df3fe,
                xxh3_128: 0x860239b4a2860bf90532cdceede39ab0,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc47ab368,
                xxh_64: 0x245a28a6f54fa2ae,
                xxh3_64: 0x2a5386129673a491,
                xxh3_128: 0xa2a9f5242321e00c161da47aac96676c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x5c9c8ab8,
                xxh_64: 0x63982f009c3cdb12,
                xxh3_64: 0xa776de6731268828,
                xxh3_128: 0xa4e3449e86ac9123f7bf5cc37fc3d3df,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x76fe6fd4,
                xxh_64: 0x148992409f8aa51a,
                xxh3_64: 0x8a98c90fe9dc5683,
                xxh3_128: 0xa4463604a620e0d8a7283229af34ae2f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa7f06814,
                xxh_64: 0xa07a7dad23671413,
                xxh3_64: 0x15758f874ef90788,
                xxh3_128: 0x4086955172735ef5cfd9b3700a9e04c7,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x63f1ff57,
                xxh_64: 0xa15a218d310796a1,
                xxh3_64: 0x97945ea19d1fc6cf,
                xxh3_128: 0xe7a5f05da00f2acf67e14b669b65e784,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xfbe9c0ff,
                xxh_64: 0x2cb95b741b4071e6,
                xxh3_64: 0x63819e961fbffc7d,
                xxh3_128: 0xbad960853c74e81dfc1d89c867268c20,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xfaa7f265,
                xxh_64: 0x407d1c11f16fba75,
                xxh3_64: 0xdd833d9ca1be2b6a,
                xxh3_128: 0x63b257e0960341ad02b2ee0848b437dc,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x4a672272,
                xxh_64: 0x0d2c89cf5e0e4c1b,
                xxh3_64: 0xe69b29c7db3a6646,
                xxh3_128: 0x978e8705852f879be98714c87f64b523,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe4372c08,
                xxh_64: 0xafc393fc26c3fe87,
                xxh3_64: 0x1e71392a6f25b9ea,
                xxh3_128: 0x2812aaf38d10e135f27c53bd4f93866e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x191d0247,
                xxh_64: 0x308d31e899c75b6c,
                xxh3_64: 0xb21946b793395e87,
                xxh3_128: 0xa02e9b4b16b51bd8150b81e44eb4707e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xdf916168,
                xxh_64: 0xd6742a544970e4b8,
                xxh3_64: 0xaf0007e854edb6ae,
                xxh3_128: 0xfeb74063fe71e95f703239dc298b88ec,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xeafb0b9c,
                xxh_64: 0x57283e1200df4ab0,
                xxh3_64: 0xb62981c989aebec8,
                xxh3_128: 0x8f3505dbd26406fddff04696b8fb271a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x29d3e05c,
                xxh_64: 0x08717ea7f8aa01c4,
                xxh3_64: 0xb4e0ae54013331b4,
                xxh3_128: 0xb2b6b1f31b24f6e4204eb35988d8fab0,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x71debba8,
                xxh_64: 0xfb8072a2d52206de,
                xxh3_64: 0x6cb600b68bc944af,
                xxh3_128: 0x598dace7878750719b6556e90e668a8c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x5d8e7199,
                xxh_64: 0x2f072410f212d72f,
                xxh3_64: 0xd551ee0d673d1501,
                xxh3_128: 0x0a783b65acbed0b0a9848aa8d66135a8,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x5a621763,
                xxh_64: 0x8f4442b09843d176,
                xxh3_64: 0x9fabd554e2d4a779,
                xxh3_128: 0xb014052b599fdf573fec0af1b7d12860,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xcb642df8,
                xxh_64: 0x2c8098018b27a3fc,
                xxh3_64: 0x4471938ab8febac2,
                xxh3_128: 0xafd9100bfcdeb9f65d88bcee64ba996b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x97214b7f,
                xxh_64: 0x4f55ef89f3d6e02a,
                xxh3_64: 0x1807f7fd819d6e54,
                xxh3_128: 0x2593fcd512d5ed3280669ddf08658a92,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7804f958,
                xxh_64: 0xf2def1a9d7db0586,
                xxh3_64: 0x4acad54ac968b5fe,
                xxh3_128: 0x8cf9d8eb45bcd5a4b9f6e6f482dfd353,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x345a151f,
                xxh_64: 0x5a30833127b7db4c,
                xxh3_64: 0x86c64d74bf4255b0,
                xxh3_128: 0x047b55f0f6637b53f1bc66de88c8572b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa8189440,
                xxh_64: 0x1272be6243367cf2,
                xxh3_64: 0x9e1fbe14e85b8960,
                xxh3_128: 0x8d5e96848556d615eaecefc69629cf13,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x530ab067,
                xxh_64: 0x66b594d6df8a8a9d,
                xxh3_64: 0x030bae8441275c9b,
                xxh3_128: 0x96db156d2486567980b464fb5dbea574,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x71453a17,
                xxh_64: 0x9f36388f100398cb,
                xxh3_64: 0xf58b7b070341fa38,
                xxh3_128: 0x979c35f817cf041770d9a96d1cbcc2f6,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc2a6fcbb,
                xxh_64: 0x08825ffaa577b353,
                xxh3_64: 0x22223edec705137b,
                xxh3_128: 0xa662a236dec501ca3fccb1ab5449a05a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0465198e,
                xxh_64: 0x0af6dd92ecf40e20,
                xxh3_64: 0x4e1440fcc20c7be4,
                xxh3_128: 0xe7cbda56e50edf3f767bcc4ecab92a38,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x111ab898,
                xxh_64: 0x6f08921a298dddd7,
                xxh3_64: 0x33ab9b095cf5843c,
                xxh3_128: 0x2ab5427ad83cd6354bf011966d450264,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x749d94e2,
                xxh_64: 0x63afd13893ce8fd3,
                xxh3_64: 0x6cdc2d3b781d3af0,
                xxh3_128: 0x25bf86cbb0e99c707673ec189cb4f433,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x4dab00dd,
                xxh_64: 0xb21c9b6bc17f81b0,
                xxh3_64: 0xa86e0952ea101dd3,
                xxh3_128: 0x1c104758939806d9432a947a1cc17337,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x89db898b,
                xxh_64: 0x6b653cb3fe99a7ab,
                xxh3_64: 0xeab0a32fffafa473,
                xxh3_128: 0xfe736bc8fa0f656f1cc4d1aee46af8c2,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x32e53714,
                xxh_64: 0x66712f8ab3de224b,
                xxh3_64: 0x2dbac1d681581a6b,
                xxh3_128: 0x131e0b0bd69b37462c2f60d3c6266894,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe04e6966,
                xxh_64: 0x746aa35dbaee08a2,
                xxh3_64: 0xa5d511d3ec7bee40,
                xxh3_128: 0xfc67b4d6ccbceee7aa6a6b5bdadebb2d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0ea50ed8,
                xxh_64: 0xd9316f7b99d458dc,
                xxh3_64: 0x0292a838ed42d71d,
                xxh3_128: 0x24d72ad41c8ffde73808b7715799ea3b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6a49c30b,
                xxh_64: 0x4bc9065a18194424,
                xxh3_64: 0x294c90eec164b9b2,
                xxh3_128: 0xda02ab096401251bfd7b9059f7aa911a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8556d51b,
                xxh_64: 0xa64a1ddf10a71493,
                xxh3_64: 0x743756e90b13c251,
                xxh3_128: 0xce63416c6c625567abf8991f1304b3a5,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8084dcfa,
                xxh_64: 0x00507a3f98f9db51,
                xxh3_64: 0x2dcffdddd5edfa57,
                xxh3_128: 0x1b4e6b64188429c7832ac9391e8cb3ee,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xdf2fef9b,
                xxh_64: 0x5559a2dcfb8f064b,
                xxh3_64: 0xb970e447ebdbc2f2,
                xxh3_128: 0x371050a9ced0054d987a6fcf43051e33,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x626c8943,
                xxh_64: 0xab86c395153a0ecd,
                xxh3_64: 0x17aab8119c944821,
                xxh3_128: 0xd562c1956c1aaecb265cfa840418ba4c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x406ebaa2,
                xxh_64: 0x3d156efffdb6f1de,
                xxh3_64: 0xe29ad2afbe60f6e1,
                xxh3_128: 0xe88e617c3e120a4dc5a8abc2474f5436,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xadd04ced,
                xxh_64: 0x0e2b21ab0f0038b5,
                xxh3_64: 0xa93f194b09094e07,
                xxh3_128: 0x7d3282c7500dd7dacad930c24a9f2816,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x93772dc1,
                xxh_64: 0xc66f32f1d6fb1b2e,
                xxh3_64: 0x538de0ec2bc97771,
                xxh3_128: 0xfc3719ac5663a7e208ce3a56d76bfef2,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe5af1162,
                xxh_64: 0x09dc94dfefc3835a,
                xxh3_64: 0x07aecd36d505748b,
                xxh3_128: 0x655eaecf17927321d7807e65464d44bd,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb42d94b0,
                xxh_64: 0x1c1c65fe4526aaa4,
                xxh3_64: 0xcabca588ea337835,
                xxh3_128: 0x1c8ff51c1d8f20caa53bc906c864a786,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x9a504ae2,
                xxh_64: 0xf1ce2a20c32d2afa,
                xxh3_64: 0x17e9611601cd86f8,
                xxh3_128: 0x7d3a7ba201fa058b2f96fe5012438193,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x0cd43e42,
                xxh_64: 0x6101f0803371c811,
                xxh3_64: 0xed3d8ede1ba92090,
                xxh3_128: 0x27c45128824e3ca0cd07bd8c84b3ba67,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x06a08325,
                xxh_64: 0xd5d1ceb7d62c40cd,
                xxh3_64: 0x50d5ec814fe059a6,
                xxh3_128: 0x72d1f1b5fda44673b125d3a6e40e2905,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb573bb0d,
                xxh_64: 0x0e43dd90da50217d,
                xxh3_64: 0xcc25b67cc219a19a,
                xxh3_128: 0x35f4e1bd297e2665edc482caebe28488,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x898f94f8,
                xxh_64: 0xc234bcf415629058,
                xxh3_64: 0x1b3d7717a303ffe7,
                xxh3_128: 0x4069dbe50615d77f77acd4fd80862f3e,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xbe704ead,
                xxh_64: 0xe89c4af7b431dfd6,
                xxh3_64: 0x15ff6ed04968789b,
                xxh3_128: 0x0d46df60950e2ac6ac331e9c1b093dcc,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xac5f6eb7,
                xxh_64: 0x50bc602e4b1014ee,
                xxh3_64: 0x710dadfa8cbf575a,
                xxh3_128: 0x862e55706d50e419fb36ab52ea02e94d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd325a74a,
                xxh_64: 0x1fbb7f80dc6f70fe,
                xxh3_64: 0x42437b7c7bfedfd0,
                xxh3_128: 0xbfb89722c933f45c85278768c1460971,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb97d5eb6,
                xxh_64: 0xca4023c6929d1eb7,
                xxh3_64: 0x7d0c6fbbc5df7b1a,
                xxh3_128: 0xde0c4347f2e85d277c42eecaeccec657,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc7ff83f4,
                xxh_64: 0xae0a746e12b05242,
                xxh3_64: 0x9dfcafee0e7a2339,
                xxh3_128: 0x836f161f015d0d4982519157a96acd95,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x55b5f2cc,
                xxh_64: 0x17da319079eba94a,
                xxh3_64: 0xf89143026fcb3c43,
                xxh3_128: 0x576cc31c01b20e18c507b2d7e5c108ed,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8085cfa5,
                xxh_64: 0xa82fcc9fc6ef61f7,
                xxh3_64: 0xa09a48871f937e39,
                xxh3_128: 0x0aac1965ecfd9d453c265410fa076452,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf879a04b,
                xxh_64: 0x0e68dc1abc422b0a,
                xxh3_64: 0x8de45689247fe8bb,
                xxh3_128: 0x45ef0e17dc09c8b1c2d44df10551bff8,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xfb9c5f20,
                xxh_64: 0xabbec663dc814ecb,
                xxh3_64: 0x1d0c1b5c099c2a52,
                xxh3_128: 0x957f365141716c3c317a083a4c3bed36,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x75366108,
                xxh_64: 0x8672441d8774fd70,
                xxh3_64: 0xa20d767da91d7721,
                xxh3_128: 0x9663b8f324208712764e9b5d6670ba13,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xaa442242,
                xxh_64: 0xb778758690409c3b,
                xxh3_64: 0x983fb445ce4c64f2,
                xxh3_128: 0x22008e62e5c8d529da508d47c7dda875,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa1decbac,
                xxh_64: 0xd387f5832e6d6bb7,
                xxh3_64: 0xcb82cf281abe3576,
                xxh3_128: 0x9c2b5165bfdb1c07f2398e5a1471a51b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1b2e410e,
                xxh_64: 0xe614d5be673ea0cc,
                xxh3_64: 0x92912f419dbf3fe4,
                xxh3_128: 0x89656adfc9e8f8d1288eb97f8e73add6,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe95d765e,
                xxh_64: 0xdb5cfca808e40d6e,
                xxh3_64: 0xffbd7b311e50acf3,
                xxh3_128: 0x7c541a0a38d4b41f322fe22c8a623386,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xa0ac16fd,
                xxh_64: 0x5a2cc735103d64f9,
                xxh3_64: 0xdcdc3cc7c26f976d,
                xxh3_128: 0x55322670d8ff09e3ff607fda946b1119,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x027ab1f5,
                xxh_64: 0x6877108fbee8df72,
                xxh3_64: 0x57e535d52f82a8f2,
                xxh3_128: 0xe83570e01e43d569615bf385de25d20b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe599fe5c,
                xxh_64: 0x036a87dbdb9d12b7,
                xxh3_64: 0x8cbfa26b755d8295,
                xxh3_128: 0xedf534c49a353695044a29a445d2b5f4,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xeff7d1a0,
                xxh_64: 0x65be610ff07dafdd,
                xxh3_64: 0x31759f70f25a29ce,
                xxh3_128: 0x25464ceabc7b71d8006a874ec8a740cb,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x600f8b4d,
                xxh_64: 0xa0ee505f3ed79b5e,
                xxh3_64: 0xc7e31ac5e6474b15,
                xxh3_128: 0x176d8bf3a6cc693e3a7ade89754d80af,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x6d92b387,
                xxh_64: 0x0867f91094017da1,
                xxh3_64: 0xb45e8c488e9451ae,
                xxh3_128: 0xf371ca020649ed3100222f108300e956,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xb3d71253,
                xxh_64: 0x6456dcdc20f64be4,
                xxh3_64: 0xea210c8ab1cbe4b2,
                xxh3_128: 0xaadcdf3112dfb00989cc958c482725ee,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x246c818f,
                xxh_64: 0xe14967fdd03fe695,
                xxh3_64: 0xf6c81129add7f9a3,
                xxh3_128: 0x7836321027ca32dab10eb0f334befd9c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xbb9f9d0a,
                xxh_64: 0xe2c6bb55b8fe75c2,
                xxh3_64: 0x77cead9f70acbe92,
                xxh3_128: 0xba3032335c59794e3b3c826679ebb64f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x7dde10bc,
                xxh_64: 0x8a6d2a5eac75b3e9,
                xxh3_64: 0x8b8ae9ca6f81ba5e,
                xxh3_128: 0xd34e58248f2b695553450036567a1e4d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x22daf82e,
                xxh_64: 0x7640a62573fab80d,
                xxh3_64: 0x9eb4a5c6a9483291,
                xxh3_128: 0x5cc52419991208db5516a2a098339a6b,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x538793f8,
                xxh_64: 0x489d78eda2482bfb,
                xxh3_64: 0xdfb4324df27df85a,
                xxh3_128: 0x4209412efa54f9cd61bd17c2fbd42a9d,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xce352ff6,
                xxh_64: 0x58623dcd97a49d83,
                xxh3_64: 0xe0ccfa92c1e58444,
                xxh3_128: 0xa56cad814d74040de0ccfa92c1e58444,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x25a59b2a,
                xxh_64: 0xf72891308ef42713,
                xxh3_64: 0x206aeecc24d3f5b0,
                xxh3_128: 0xd03a8155e8b72842206aeecc24d3f5b0,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xd5dc2d61,
                xxh_64: 0x035d7577abf297f3,
                xxh3_64: 0x6a8982d226e187f7,
                xxh3_128: 0x9ccc04453c5180bb6a8982d226e187f7,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xe85256c5,
                xxh_64: 0x9beaa5de35d7e276,
                xxh3_64: 0x28aa024ca8c6b40a,
                xxh3_128: 0x4c5c2dc46b1f102128aa024ca8c6b40a,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xf91caa37,
                xxh_64: 0x74be73c1eb2cd60d,
                xxh3_64: 0xf2c60b1f7028f247,
                xxh3_128: 0xd2e4f6f0b9779458f2c60b1f7028f247,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xfdaa0959,
                xxh_64: 0xd32f90de28f1c5b8,
                xxh3_64: 0xe9397d94d53560a3,
                xxh3_128: 0x66d54487e3a4a334e9397d94d53560a3,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x1842d9a0,
                xxh_64: 0x8afb2bac0fd6e0c6,
                xxh3_64: 0xdb46fde451c076c7,
                xxh3_128: 0x8abcfeb35f94d371db46fde451c076c7,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xed464803,
                xxh_64: 0x5c783c34f526a1c6,
                xxh3_64: 0xc01d8c9e9aad29ea,
                xxh3_128: 0x3e80cd16c81024dfc01d8c9e9aad29ea,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xea94fca8,
                xxh_64: 0x1f92498320e59b3f,
                xxh3_64: 0x8f413eca5fb60408,
                xxh3_128: 0x7d60a5754d0a1e818f413eca5fb60408,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x106103ce,
                xxh_64: 0x017298a06c538af5,
                xxh3_64: 0x03daa37dec598d4c,
                xxh3_128: 0x2ed9afb8a3dceb5e03daa37dec598d4c,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x30c91970,
                xxh_64: 0x8b2d1c8f0d93e910,
                xxh3_64: 0x0ce0f026f36fea1f,
                xxh3_128: 0x43305af04b6acbff0ce0f026f36fea1f,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x88dd7997,
                xxh_64: 0x59ddb348526f6397,
                xxh3_64: 0x7f2ef1469ea923fc,
                xxh3_128: 0xdbc4cd64e9d4fb607f2ef1469ea923fc,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x8c96ead2,
                xxh_64: 0x956eb94da162fb8b,
                xxh3_64: 0x935b9bdc414ee6c0,
                xxh3_128: 0x734abe2d232106d4935b9bdc414ee6c0,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0xc2ea233a,
                xxh_64: 0xcb7b11d22a821777,
                xxh3_64: 0x8b731d085961fef3,
                xxh3_128: 0x75d3ad54c948cf468b731d085961fef3,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x617f1065,
                xxh_64: 0x360e317aac390b25,
                xxh3_64: 0x8e04e5b76bf6b841,
                xxh3_128: 0x8afa4e1352b0b6908e04e5b76bf6b841,
            },
            XXHASH_Test_Vectors {
                xxh_32: 0x344ce6b4,
                xxh_64: 0x9170f5ce1d3cd99a,
                xxh3_64: 0x262055753d435f95,
                xxh3_128: 0x4f24f6341e0ca2ec262055753d435f95,
            },
        ],
    ),
];

const SECRET_1: &[u8] = b"\x4fdin is a general-purpose programming language with distinct typing, built for high performance, modern systems, and built-in data-oriented data types. The \x4fdin Programming Language, the C alternative for the joy of programming.";
const SECRET_2: &[u8] = b"The pull request (PR) Optional Semicolons #1112 was recently merged into master. This PR makes semicolons truly optional with the language \x4fdin. This effectively makes the now old flag -insert-semicolon on by default (and not opt-out-able).";

static XXHASH_TEST_VECTOR_SECRET: [(&[u8], [XXHASH_Test_Vectors_With_Secret; 257]); 2] = [
    (
        SECRET_1,
        [
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x59b41c3adac0be46,
                xxh3_128_secret: 0x7553b6679bde5657212be7305b49ae75,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xb7ac6c21b6bf73c1,
                xxh3_128_secret: 0x21064e4c772908ecb7ac6c21b6bf73c1,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x7e8ca44769d3b47b,
                xxh3_128_secret: 0x1d357394e25c2afd7e8ca44769d3b47b,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xd47be52c1b813f42,
                xxh3_128_secret: 0xbc53fd77571b2639d47be52c1b813f42,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x203e6fe5437ed35a,
                xxh3_128_secret: 0x21ed85e85bbe55823dd5fd0f56c782a0,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xbff08c47a039c896,
                xxh3_128_secret: 0xb6ab1ad1d6683febd97e68180e404fbf,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xe0da37130ec51f34,
                xxh3_128_secret: 0x3c50d79ab2bcffd94efb9453a296a5bc,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x808c538a293a762b,
                xxh3_128_secret: 0xb6ae8a123895392160a7dbb1ed0b6846,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xa175fe58d16b55b6,
                xxh3_128_secret: 0x3cf7f08cd1a4ee2f40ce6647b4d22453,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x782ddd39d67c52a0,
                xxh3_128_secret: 0x49c748a7b4a9d322abee0721c8609afd,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x8e8444cbc20d4d59,
                xxh3_128_secret: 0x5dd07795c0075c106745b3b9adf92e65,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xa4daac5c4e1a2fd7,
                xxh3_128_secret: 0x054abd54d930150e6352ad2e64b830f2,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x6de4507b17579d37,
                xxh3_128_secret: 0xd080a42d394dbff7a8a4946d5f7c09b1,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x843ab80d9cd1ff48,
                xxh3_128_secret: 0x676813778df3044e6d80a99f5c063443,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x9a911f9e2db3dea0,
                xxh3_128_secret: 0x756aa84571cce977ecfaf64a88ce6b96,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xb0e78730e5bdbc07,
                xxh3_128_secret: 0xecc7f188a3af00448e9a9c872578015b,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x148ab235155f575d,
                xxh3_128_secret: 0x0d39151a1a96505612c164dd1d51f901,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x0ac4532716ac3f16,
                xxh3_128_secret: 0x7377639f8c3ece5d0ac4532716ac3f16,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x9eb6605eb6100fbb,
                xxh3_128_secret: 0xc785159af9e214369eb6605eb6100fbb,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x5245257468a9e4c8,
                xxh3_128_secret: 0x95d7c518214391d95245257468a9e4c8,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xa4a028f314120f45,
                xxh3_128_secret: 0x5c70b17a5ec1fab7a4a028f314120f45,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x599ecacc2ad46bc7,
                xxh3_128_secret: 0xa000c15ac9984e93599ecacc2ad46bc7,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x43c4d26c721234cb,
                xxh3_128_secret: 0xbb34ba960583b02343c4d26c721234cb,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x5a9bfda8ff5fb1ca,
                xxh3_128_secret: 0xac7257e990b7a1c15a9bfda8ff5fb1ca,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xd166d37a722eebf7,
                xxh3_128_secret: 0x4630168d79e55039d166d37a722eebf7,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x5949891a2a7ebb6f,
                xxh3_128_secret: 0x064201d6eeaeb1e85949891a2a7ebb6f,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf9506c7dd5e9860f,
                xxh3_128_secret: 0x7ef3831d5d784cb0f9506c7dd5e9860f,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x263457b1fd9b4dc9,
                xxh3_128_secret: 0xa0de08c60dfb0f79263457b1fd9b4dc9,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x509c3ae5609d969e,
                xxh3_128_secret: 0x0262fc3cc1802d87509c3ae5609d969e,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x3b17e9b23a5a11c5,
                xxh3_128_secret: 0x45a3a88b2886e22e3b17e9b23a5a11c5,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x0164e63b211778bf,
                xxh3_128_secret: 0xcfe7222cdb77d7380164e63b211778bf,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf2882eb922cabc8f,
                xxh3_128_secret: 0x9737225c991153fcf2882eb922cabc8f,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x67db809d803a213c,
                xxh3_128_secret: 0xebe1240fadd6212d67db809d803a213c,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x3c9f0a99df0b0a01,
                xxh3_128_secret: 0x27623aaad6e6bb233c9f0a99df0b0a01,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x96f2f0e528002f7c,
                xxh3_128_secret: 0x787a2a8fa6f3e78c96f2f0e528002f7c,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xd8a6dfea90c37c6f,
                xxh3_128_secret: 0xa16f5071f711249bd8a6dfea90c37c6f,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x8d7c482e64dd6c52,
                xxh3_128_secret: 0x43ba8599ecbb431f8d7c482e64dd6c52,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x6f3e6de8daf1d1ee,
                xxh3_128_secret: 0x100809f426c2fb786f3e6de8daf1d1ee,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xfa9e814c0c51ca3f,
                xxh3_128_secret: 0x8a44f4900e95f270fa9e814c0c51ca3f,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x70f51cac1bf66e8b,
                xxh3_128_secret: 0xe5dcd7017a99690470f51cac1bf66e8b,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xbe560577af822a8d,
                xxh3_128_secret: 0x4004a00c6b923653be560577af822a8d,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x30d514b51ef305e1,
                xxh3_128_secret: 0xd9637a59c691948430d514b51ef305e1,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x3659a26a1e3fca1f,
                xxh3_128_secret: 0x0b180f2f30ff85d73659a26a1e3fca1f,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x80ed3ec609041427,
                xxh3_128_secret: 0x79f23e227a3162b880ed3ec609041427,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x1546e1ba2a50775a,
                xxh3_128_secret: 0x9b1302dd47d9c64d1546e1ba2a50775a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x0408eec938744c4a,
                xxh3_128_secret: 0x3d22329f27a3ec930408eec938744c4a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x14a285671dbadfd0,
                xxh3_128_secret: 0xf47a201c066d490d14a285671dbadfd0,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x77911ea762fa37f3,
                xxh3_128_secret: 0x8704987d66d7731277911ea762fa37f3,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xff13210f3a2ac159,
                xxh3_128_secret: 0x53c389cc7c7e6125ff13210f3a2ac159,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x0193e944d398677d,
                xxh3_128_secret: 0xb79c595703e8f5b40193e944d398677d,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x5751b1de4f9abbef,
                xxh3_128_secret: 0x5fcef9c79e5ed28d5751b1de4f9abbef,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x8bf6401a8f26fdbc,
                xxh3_128_secret: 0xebc45f83215287e58bf6401a8f26fdbc,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xeb9841c6ab81c432,
                xxh3_128_secret: 0x3719f0b151f24253eb9841c6ab81c432,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x3324d6bf937f27b8,
                xxh3_128_secret: 0xef5d890531dc20e43324d6bf937f27b8,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xb4b1f4c7b09469cc,
                xxh3_128_secret: 0x4d786250d11f0333b4b1f4c7b09469cc,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x5836e4022b7df66a,
                xxh3_128_secret: 0x9522e902c1422bbd5836e4022b7df66a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xc7df918d44ae31e4,
                xxh3_128_secret: 0x64327d645e6753dfc7df918d44ae31e4,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x4784ce960e625333,
                xxh3_128_secret: 0x17a3d510660f4c4a4784ce960e625333,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xa40c6c440e2d2760,
                xxh3_128_secret: 0x8b0882f1aae75085a40c6c440e2d2760,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xdce7cb59313a6d2b,
                xxh3_128_secret: 0x891a857e7dad8290dce7cb59313a6d2b,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xee1d507c324dabab,
                xxh3_128_secret: 0xf592bf1ed06901ebee1d507c324dabab,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x061776aa0bb728d1,
                xxh3_128_secret: 0x0c385c074cd03078061776aa0bb728d1,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xa784e724bf3f0f62,
                xxh3_128_secret: 0x0115812c9fd7a1e1a784e724bf3f0f62,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x134180c3fec2388f,
                xxh3_128_secret: 0x3220eb0c50d6a1c5134180c3fec2388f,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x4c0644652ba08450,
                xxh3_128_secret: 0x845ae5058e993a2b4c0644652ba08450,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x90cafd410df73c39,
                xxh3_128_secret: 0xeea0c4d98ccd8ab390cafd410df73c39,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xb8660bd5d299760c,
                xxh3_128_secret: 0x10e762285f369148b8660bd5d299760c,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x6d65f42368bf43e9,
                xxh3_128_secret: 0x3fb1b912fb56cc926d65f42368bf43e9,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x18ef576e153a757a,
                xxh3_128_secret: 0xf24e959157b2e21718ef576e153a757a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf1b6f06edc8f5835,
                xxh3_128_secret: 0xda6a023bbc88c1baf1b6f06edc8f5835,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x376675557966c332,
                xxh3_128_secret: 0xac31d8a4bced2723376675557966c332,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xc43bf78962fcd709,
                xxh3_128_secret: 0xe02c942250b12ab9c43bf78962fcd709,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x6c64a3edb8e4877b,
                xxh3_128_secret: 0x7aff0dad61f91a896c64a3edb8e4877b,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xb1228be016d7cbd5,
                xxh3_128_secret: 0x609bcba3583db93bb1228be016d7cbd5,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf21489e385541fa6,
                xxh3_128_secret: 0x9bc5cd6e8dfb2574f21489e385541fa6,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x6800f40115def4b7,
                xxh3_128_secret: 0x6a8c6f8bb4e05c3b6800f40115def4b7,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x8d442ace785ab0c5,
                xxh3_128_secret: 0xbc4786ece94403d18d442ace785ab0c5,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xb38b9d05c5ffbdb2,
                xxh3_128_secret: 0x25818cc6096f0377b38b9d05c5ffbdb2,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x592b15e35e62e681,
                xxh3_128_secret: 0xe7613d91ea3293a6592b15e35e62e681,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x90ad33a05fe1b514,
                xxh3_128_secret: 0x20eb7ac7461a38d190ad33a05fe1b514,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x47a783ffc2c7ba5a,
                xxh3_128_secret: 0xac65cb87d93e3c0d47a783ffc2c7ba5a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x715e018f3bd32436,
                xxh3_128_secret: 0x78344677d67cbc79715e018f3bd32436,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x0c0b75b0d32b26f8,
                xxh3_128_secret: 0x653d91454bc200e70c0b75b0d32b26f8,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x19fbafe6b801ca24,
                xxh3_128_secret: 0xfe77e7b2afe7789d19fbafe6b801ca24,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xb0d810e784ed61e0,
                xxh3_128_secret: 0x07af4c21fedf3584b0d810e784ed61e0,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x304fc9e5993d32b6,
                xxh3_128_secret: 0x846a0ad723636ff2304fc9e5993d32b6,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xa49db765e566c713,
                xxh3_128_secret: 0x0b3b3d7201352a49a49db765e566c713,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xadb327e06490add1,
                xxh3_128_secret: 0x59fa6a12cca71658adb327e06490add1,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x6c84b450fa5c1999,
                xxh3_128_secret: 0xd97485d717de91ef6c84b450fa5c1999,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x2051dd48223f3eae,
                xxh3_128_secret: 0xb9b5c3ab884dbd972051dd48223f3eae,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x3ef121912fc88f35,
                xxh3_128_secret: 0xd5f8223025052f693ef121912fc88f35,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf6dd6422a1d04fb5,
                xxh3_128_secret: 0x3e246f45a3edea1af6dd6422a1d04fb5,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xddc8a2fc01b1807f,
                xxh3_128_secret: 0x97ce17462a1cfd17ddc8a2fc01b1807f,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xe8f0c76bd8588d1b,
                xxh3_128_secret: 0xd32b7f83e8729ad8e8f0c76bd8588d1b,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xb31a6e29216a32f3,
                xxh3_128_secret: 0xef0c39a88dab66a0b31a6e29216a32f3,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xa961f5505e39e365,
                xxh3_128_secret: 0xa263e59a44c337b2a961f5505e39e365,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xa82696732bacd9ce,
                xxh3_128_secret: 0xa4d38a19e00f6237a82696732bacd9ce,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x8f1512ed2d6ca6f4,
                xxh3_128_secret: 0xa193aef53f78469d8f1512ed2d6ca6f4,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x7714fed74278a906,
                xxh3_128_secret: 0x52b8409334e17a7f7714fed74278a906,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x869bb7a0c664f6c2,
                xxh3_128_secret: 0x432f6efcbaf0a89e869bb7a0c664f6c2,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xc910c51c124e3888,
                xxh3_128_secret: 0x15b63b2f2f8172c4c910c51c124e3888,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xdded8c8b47f33908,
                xxh3_128_secret: 0x683a33f36e582594dded8c8b47f33908,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x7043534d00f1565a,
                xxh3_128_secret: 0x69645fb11b8272567043534d00f1565a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xb768c50ab365da72,
                xxh3_128_secret: 0x8c7207e15fb3cffab768c50ab365da72,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x122e7ed93ccfe150,
                xxh3_128_secret: 0xa1e8a73bde4e4061122e7ed93ccfe150,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x6368f0a7324c4722,
                xxh3_128_secret: 0xd00fffb88f2db2686368f0a7324c4722,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x58c9ec98bf18ea44,
                xxh3_128_secret: 0x108fe651c7cd390358c9ec98bf18ea44,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x35043a86e6c8b1b0,
                xxh3_128_secret: 0x1ede1e1993ed3fcf35043a86e6c8b1b0,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x2a15bd6216833df1,
                xxh3_128_secret: 0x62a79580fa33e5d32a15bd6216833df1,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x3b9d27df15bb8818,
                xxh3_128_secret: 0xd832c0a9b98033803b9d27df15bb8818,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf3f2c7bc16a4f846,
                xxh3_128_secret: 0xb6a73dd88aa270d3f3f2c7bc16a4f846,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xc505c252879950b6,
                xxh3_128_secret: 0x7a333ca610dd9eb4c505c252879950b6,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf4ea8110ba7b61c5,
                xxh3_128_secret: 0x47c250713b033579f4ea8110ba7b61c5,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x74c0c54f20909e0e,
                xxh3_128_secret: 0x94d2ee7c5edd2a7274c0c54f20909e0e,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x8c390fa6d938d6f6,
                xxh3_128_secret: 0x9288c7b17002dfb18c390fa6d938d6f6,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x4c1af886fde59ce5,
                xxh3_128_secret: 0x159cca983a7f86954c1af886fde59ce5,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xa5a8e9a07200fc57,
                xxh3_128_secret: 0x49ea639116a69592a5a8e9a07200fc57,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x73d8af4e922fc48a,
                xxh3_128_secret: 0xfdd69e459e88d04273d8af4e922fc48a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xa98e02d443b83452,
                xxh3_128_secret: 0x9ff25772d8063476a98e02d443b83452,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x977eed420bf018ab,
                xxh3_128_secret: 0xe1f7686b4f23d991977eed420bf018ab,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xd42c50493d5b4e98,
                xxh3_128_secret: 0xa79438c700cbee39d42c50493d5b4e98,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x827f994889e668de,
                xxh3_128_secret: 0xca93fcb168b77543827f994889e668de,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x79841b369fc61bd2,
                xxh3_128_secret: 0xb645bc07c9e375fa79841b369fc61bd2,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x759dff5eac4372b9,
                xxh3_128_secret: 0x3a7d07195496f8ec759dff5eac4372b9,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xca77128d92ec3f96,
                xxh3_128_secret: 0x74954f59560ddcb0ca77128d92ec3f96,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf2b066125b8e543a,
                xxh3_128_secret: 0x18e1a858abf77a73f2b066125b8e543a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xed324884a5ccdb9d,
                xxh3_128_secret: 0xfb7ec2971cd91823ed324884a5ccdb9d,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x2856652e2add9b6b,
                xxh3_128_secret: 0x6ab46906c80b67302856652e2add9b6b,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xca7bf1aeaaf6da7a,
                xxh3_128_secret: 0x94a831654a8a02c9ca7bf1aeaaf6da7a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xfb527cad7ba35dad,
                xxh3_128_secret: 0xbf4195efb72f14ab5f1d86c5d55a28af,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x477888abfc33c26b,
                xxh3_128_secret: 0x7bd268953c1c9555467fd94366ced189,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xdfbbb9b478de13d6,
                xxh3_128_secret: 0x488075f657bdcc5b81bcb36a0f8eb867,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf4f72d6a69ff32e8,
                xxh3_128_secret: 0x7816941bbfa3aa84e1972d2ecddb590e,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xb627cf9f86ab51c5,
                xxh3_128_secret: 0xa770f687b19fedf127e5466a39c963f7,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x1e8d66f1dfde821d,
                xxh3_128_secret: 0xf202dd400fab5d27edb59de3133bd3c7,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x74bc42e1844ac22b,
                xxh3_128_secret: 0xd2d00f89fd1ada6681af6294a5b50579,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xda7185a3aaa7de92,
                xxh3_128_secret: 0x17bab411222186bec87a56d4e4ca8f8d,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x7bfcc54a5af47a6f,
                xxh3_128_secret: 0xbefe9b261d608cd112d6ad045ae362c9,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x9a923f5c2531dc85,
                xxh3_128_secret: 0x575cfa48f81d372d6715e003d9768a3d,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x77512d02d62dc39c,
                xxh3_128_secret: 0x16c988165a4205ce3c4a4f35c0ad0448,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xdce251de390e7caf,
                xxh3_128_secret: 0x7d3f9f1affb79643daac32c9b2202ca6,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xe0d25731420dcfd1,
                xxh3_128_secret: 0xca829d985a6edab23e561ed443a796b9,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf639ead637810b77,
                xxh3_128_secret: 0x4fe73629e6e7c52f08fd9313895327c6,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x80f9efc9a52a190c,
                xxh3_128_secret: 0x924c5268e9efa430dc7854c285f6e972,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xe5160a2f2bb542e4,
                xxh3_128_secret: 0xacb111b7683276df12d43b46635e4e35,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xfabe2ed7f4524377,
                xxh3_128_secret: 0x0c6ec72f7e8ed30b31a1acca7fcec956,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xdb66c27e06a4ffc8,
                xxh3_128_secret: 0xd21a8940c5a69ea617bcdcf64be20331,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xff41dbedb66c2b6c,
                xxh3_128_secret: 0x8c5ab3184ef7094d46bf06d0fa6cfdae,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x751755576b7cf4c7,
                xxh3_128_secret: 0xbeaab2ebe6a33d51f79fb741f54d3a7a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x884a73c09bf75d1f,
                xxh3_128_secret: 0xa38528c8707fe94b73d51348cc139b2e,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x49a70a1ef7cf3062,
                xxh3_128_secret: 0x942aeaec25c52a511b2f58f416c7c63f,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xddf48d5dedab1ef7,
                xxh3_128_secret: 0xd04104d972a1944a206e7e0c7b30cf83,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xe5fd2382c43f317c,
                xxh3_128_secret: 0xae7925191633f7ee4d1b30857718872d,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x99934aa71f1e3259,
                xxh3_128_secret: 0x9bce15142e842c6d12f2114758995115,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf68113614ee33a9d,
                xxh3_128_secret: 0x84dfe5be7d28d110bc65fc32aeb289a4,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x5100543142c656bf,
                xxh3_128_secret: 0x14a06c26c5435d72770cc02e2bf4b9e9,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xe7c0c42cf9d844a7,
                xxh3_128_secret: 0x6eabc461e3e98c35c1754e3cd139ded6,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xe1f7a9153565b13b,
                xxh3_128_secret: 0x8704f64ae81ca7a43ce5a3346c002be2,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xe5649a7fa754b3fa,
                xxh3_128_secret: 0x3ea6d35cc7f1c6ba01542ee9874e5a10,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x7e304e156d9b6e49,
                xxh3_128_secret: 0xb20373b05e175fb1b3a1a1c58bb7c672,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x5eabe59f0594b6d6,
                xxh3_128_secret: 0x5736b3f1863935943c8165778e1b9ae6,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xe099db228be41fde,
                xxh3_128_secret: 0x0ccc0e86085f75c2a537ec11c1a78789,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x65eb30bbdca3f5a3,
                xxh3_128_secret: 0x588d4f6fe7414f41593521e0a184678d,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xbc7957809db0cfc4,
                xxh3_128_secret: 0xb4396b1c48f6d11209583501d4186316,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x783f7ef6f2325f90,
                xxh3_128_secret: 0x736bb486618e4bd49fa5fd46b75366f8,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x82ee1252c5589e75,
                xxh3_128_secret: 0x9890397ea2c8ce6fcacff62cb213749b,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xd5e560f0ea62b724,
                xxh3_128_secret: 0x0b5d0f04ba399eb5e28dce56220c2091,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x53a1967abc9d2c48,
                xxh3_128_secret: 0x410c796576ac74a09b7b91b32963328f,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x6c6d213eaa874c57,
                xxh3_128_secret: 0x19623f41e11ce7e7397ecfdf09237a79,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf3009f1d0bb085ab,
                xxh3_128_secret: 0xb61318803e327fa28374c23e1096e8da,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x6cf431105bcb32d1,
                xxh3_128_secret: 0xb79849fa62b161be7fb59d17a5d3d982,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x03e5bc44aaad8ef1,
                xxh3_128_secret: 0xfce14d6287a0ddadeb6bde9b16d575ff,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xff1142804463aa76,
                xxh3_128_secret: 0x6f70780b228ea70dc34fe1e159259ae9,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x00a8641272ee92ea,
                xxh3_128_secret: 0x56bd23f3f039d5f5efdda1907d2a2e8c,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xcd05e682447dd8b7,
                xxh3_128_secret: 0xa2a747f936a60cb153af90524b333047,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x4ca1cdc7a583ac66,
                xxh3_128_secret: 0xb24cffb11890b49918993ff8ab19e499,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x80fb737073f06ce4,
                xxh3_128_secret: 0x7cef68bd4037ca188f505c9151c05bb5,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf94aebe7d8277ef6,
                xxh3_128_secret: 0x4ed686084da8d359745f835204973f4a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xe023710c422ca317,
                xxh3_128_secret: 0xaf005661b3f0e6092fa9f437de80ea9f,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x38b7adbff215f8d1,
                xxh3_128_secret: 0x6bf5ca844ceaeead6189f355a82c516c,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xe51eca3838bb33a8,
                xxh3_128_secret: 0x6bf16de2b9e362934ede38f7beca68ce,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xc2caa39ecaa492a4,
                xxh3_128_secret: 0xec0781067c076050c46719383b331ae6,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xd3bfc9d09097dc83,
                xxh3_128_secret: 0x839fdcced35832e4b41e77a91632e028,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xcc1e8d3bbee5dbac,
                xxh3_128_secret: 0x89d2d31399449435a005e5c63b66fd32,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x5a14a5fd2fe182cd,
                xxh3_128_secret: 0x710ba60a7652952650c51ce4ea5c27bc,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xc78eda021ecf36bf,
                xxh3_128_secret: 0xd947fd3e86838a29b34d0481eb2f587a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x82a1d705891aa1c0,
                xxh3_128_secret: 0x8b669bcccebdd7a3a3be3abab985e8fe,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xac308bcf5081318b,
                xxh3_128_secret: 0x6d9290c650ef26a56189b7edd31d1a35,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x5ef37585a1bcddca,
                xxh3_128_secret: 0x2efae50a506c0e0393b176cfa95b7b31,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x7e64a3146f288d0c,
                xxh3_128_secret: 0x3e0478af6d71b73d02113e16335d321d,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x0a26a0daebb68ca2,
                xxh3_128_secret: 0x56f40409f04d35c845b31e681618aa59,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x5878c92ab8370b5f,
                xxh3_128_secret: 0x4aa4f81baccc8d6ab53ab8071db56208,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x36c4b7e9f395460f,
                xxh3_128_secret: 0x2a00afb0fcc7ea46636e1cc7d978d234,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xb1ec0fb4f572a0ae,
                xxh3_128_secret: 0x5a612e684060288b3f19c153bf59c683,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x457ac4db4b0077be,
                xxh3_128_secret: 0x635a9607820e5a3b12236e6ed3578a83,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xacb15fea858d1bae,
                xxh3_128_secret: 0x0778a5f839f64074762f96a40499ea90,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x8021f32aa848f530,
                xxh3_128_secret: 0x5bfa3ee5e4677d9c13863026b5178ca2,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xb45aea451d96cbe0,
                xxh3_128_secret: 0x190fa768dbc86f28a6b96c20acdb47a6,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xb7d26067d769e98b,
                xxh3_128_secret: 0x6b5feca4decced3daa9c173a5162d747,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xfd2715c12921dd83,
                xxh3_128_secret: 0x4a0d39f518416008993cdd9681ba42fe,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xda00b1e638cc09c0,
                xxh3_128_secret: 0xaece1843f3d7aa8f655e10eabeac20e1,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x22445f62c8c45fda,
                xxh3_128_secret: 0xed1ef00282aed859b17e80d8f761a65f,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xedd5ae15d60e2d23,
                xxh3_128_secret: 0xf9a339ffac3c5db73441f0a385c9b3ae,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x7d739389a64331b8,
                xxh3_128_secret: 0x94b482c1e64338ae1d0438f5e851956f,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x72f39f34785b251e,
                xxh3_128_secret: 0xe46f414006cb9e29e811ee1682f2f3fd,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x17b7afd33a427d76,
                xxh3_128_secret: 0x0e789a2cfbb601d036d848c73d58479a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xb504427f3205a468,
                xxh3_128_secret: 0xb64025c672be96ee3a9afd89eb090905,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xd82a5cbdb6e8985f,
                xxh3_128_secret: 0x3bc6e05d2132b0228c1f2c4f6fb7d9e5,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xc916b82fdbeee4f8,
                xxh3_128_secret: 0xda4b10dbca28a8a7d861111a929e1a50,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xc57ef4b5277e8262,
                xxh3_128_secret: 0xfeea08b31366fc3077f1c2ef9104c23b,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xcc21cb6fba93365d,
                xxh3_128_secret: 0x59e9555f999c71d2438887d23de01602,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x9fdc46027ffde00f,
                xxh3_128_secret: 0x84ea562f61ed8e73d9b2aa9f8c6c8138,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xd62bc9e7a5d5058e,
                xxh3_128_secret: 0x31d75d30913d1519c4c54c8c170d7387,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x6882bfdbf3aa8214,
                xxh3_128_secret: 0x0d3d6b0c0f7cfc01e55e00ca336e3626,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xfcb4ef7156e866b1,
                xxh3_128_secret: 0x1a62cc2a76aa528e5e9d34d2ba2f5a51,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xe1a10983c1f61e81,
                xxh3_128_secret: 0xc5f23e4598fac650295687e55b9a68de,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x4defb54510c800fc,
                xxh3_128_secret: 0xcd58d0c3fcc6301d9cd073eda927c336,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xcdcd42618534643d,
                xxh3_128_secret: 0x786b60c59008d17095c66f696bd85754,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x0fdc62e6a50a1c12,
                xxh3_128_secret: 0xef8f02a38a2f30aabe1ae25c17aca08d,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xe57c8b7fc4c29c75,
                xxh3_128_secret: 0x176a66f3795c56409be3dbbdf9dd3a75,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xc968d6d94a6b0409,
                xxh3_128_secret: 0x1a3dcf9473c4b65f918b44bfb93ec1c7,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x2b469e429f30ea68,
                xxh3_128_secret: 0xf688da0ff472e90ede99541f5ab7094e,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x4071950cda1c9f6b,
                xxh3_128_secret: 0xc6e28991fc39751c20511b1fd9d50377,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x672eda136b684bf5,
                xxh3_128_secret: 0x19a10b0133cfd81cc9f280e3c4258f2b,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x86d2a869d7589d7c,
                xxh3_128_secret: 0x9e42ceb0756e40940c74f0cac1205a1c,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf94c59c48e0e6972,
                xxh3_128_secret: 0xba279dd2109a4083bcbcfed9a8cbffe1,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x7e8bb0b62a361cba,
                xxh3_128_secret: 0x673ce846f74bf2a4fc00015dbecc0421,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x44a33c07dbd1040b,
                xxh3_128_secret: 0xcecaee9c1544e533e42f9f1aa8937c3e,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xc1fa66cf6d7280a2,
                xxh3_128_secret: 0x6a3eb42d779e99b7a9b002b65f7e2300,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf037674728fe29c5,
                xxh3_128_secret: 0x9be973f8636e4a5172974019496a80da,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xc6c0f0d9eb8cc75b,
                xxh3_128_secret: 0x0d7aec2d11b0eba238e332d79337182d,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xbaf70d235a3351f3,
                xxh3_128_secret: 0x59450bdaced184a4f3bd656e3dbaa997,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x1607c2dbe47aa876,
                xxh3_128_secret: 0x48c27d380f8271ad38e80698eb8f1766,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xfb46e45c11705c06,
                xxh3_128_secret: 0x5ebc7a72b10d5aab5e934f8fbb0e775e,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x3b66f8dcf0ddfb6c,
                xxh3_128_secret: 0xfad6a7f3da65ff7e0c348d811d1946f1,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x0e47eaa0dff9ab7a,
                xxh3_128_secret: 0xf93d44659627f0c859e8b6ae1627f0b1,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xca53735baa915b8b,
                xxh3_128_secret: 0xf7b9a892f15282c236f07c08650cab99,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x4854d26adf6cb3ef,
                xxh3_128_secret: 0x93a6e7c5324be7c78dc4f459dcaf0e5f,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x412df2e67674730b,
                xxh3_128_secret: 0x14984c2df4004d578b8c4e448fe8d871,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x242fed92e9dc2fc3,
                xxh3_128_secret: 0x808e83583f9889fe355e91b1ace44a93,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x8ed90446b3454c87,
                xxh3_128_secret: 0xf33c668bd395114fda1f5a41d82ae4b4,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x8db5ee307054a215,
                xxh3_128_secret: 0xd9179b216c7b83ee8db5ee307054a215,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xd18fae072b63268a,
                xxh3_128_secret: 0xcedc67d5ae728063d18fae072b63268a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xcd68f450d7aea2d2,
                xxh3_128_secret: 0xba00d81b5febd506cd68f450d7aea2d2,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x2ed65614d83c0263,
                xxh3_128_secret: 0x439a87efb0b29e572ed65614d83c0263,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xdb3ad93e19d911b5,
                xxh3_128_secret: 0x8c0c5ccf6143a42cdb3ad93e19d911b5,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xc83e24c8a2285afe,
                xxh3_128_secret: 0xe6bf71c5d2209da7c83e24c8a2285afe,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x453ce057d33f33db,
                xxh3_128_secret: 0x9f53ec5f8c803eef453ce057d33f33db,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x5cd3ec12c18980c7,
                xxh3_128_secret: 0x5d9bae7382ce6ae65cd3ec12c18980c7,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x497e63c670fa52c7,
                xxh3_128_secret: 0x663c212dd1803363497e63c670fa52c7,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xc273d1bb829c07bb,
                xxh3_128_secret: 0x6b65ef9b134b6e9cc273d1bb829c07bb,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xe2452dd6166d0618,
                xxh3_128_secret: 0x244ba132060ffceee2452dd6166d0618,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x93ec503bfeec1dc0,
                xxh3_128_secret: 0x20ff951bbf44e56293ec503bfeec1dc0,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x10e6cc0901ccb616,
                xxh3_128_secret: 0xa4951c6deb7423ff10e6cc0901ccb616,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x8efad46cc5f7e706,
                xxh3_128_secret: 0x3ac58d4680bc11658efad46cc5f7e706,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xd729271f2bfc6846,
                xxh3_128_secret: 0x418eb960823eaa18d729271f2bfc6846,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x390cc1d2a73f04c3,
                xxh3_128_secret: 0xaf91f9c068b14c0d390cc1d2a73f04c3,
            },
        ],
    ),
    (
        SECRET_2,
        [
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x605abf00c24b39d2,
                xxh3_128_secret: 0x6fdc3fdeb41ac6aad71cda596eebe24b,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x8b3299be2805ec06,
                xxh3_128_secret: 0x3a63386b71ffe5b78b3299be2805ec06,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf260b55f9d620103,
                xxh3_128_secret: 0xe1c6d4064643ad83f260b55f9d620103,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x7efa82be3679c0b0,
                xxh3_128_secret: 0x026ef8c452fcfdea7efa82be3679c0b0,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x09bb1e55241bc6eb,
                xxh3_128_secret: 0xd4ebf28365180cf22cd16139c2ea5566,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x6799e51fec466c2a,
                xxh3_128_secret: 0x9a299b936e2c65bb1622d2cff37888c8,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xc7e7c8b80943d5c9,
                xxh3_128_secret: 0xa34d74bcc8222af670d568ce7926a3fb,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x2835ac4ddbfcbb9c,
                xxh3_128_secret: 0xf552eb34d46345d998b66d3e9dd0006e,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x88838fe2b2355ee7,
                xxh3_128_secret: 0x6b507287a3a20748fa579864c011013c,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x66d87f79ce5d9ca6,
                xxh3_128_secret: 0x1cb4fecf94c47110c4fadde79dd6a4e5,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x508217e85acc7e0e,
                xxh3_128_secret: 0xe7487b9b197194dda6066605de8c1f07,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x3a2bb056563d5fbb,
                xxh3_128_secret: 0x59030a48131c64ae35179ee5a30fe7e7,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x23d548c4ee0a3d30,
                xxh3_128_secret: 0xb971cf03957413a3fcd57c9c2a13059e,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xbb327b41298b92d2,
                xxh3_128_secret: 0x02c8b73fb4624d207e1a7c6c4d6e056e,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xa4dc13af505e7c35,
                xxh3_128_secret: 0x9b4672b4904fd54ae2ec78427e9e0140,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x8e85ac1ed8cf59bf,
                xxh3_128_secret: 0xd5b5b4cdb8a9b49af12333e130034ae3,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x782f448cc03c3f24,
                xxh3_128_secret: 0x623ebb11134776a6726833b16fa64ab3,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x7296e85072967145,
                xxh3_128_secret: 0x66a1b6fc5f209cd87296e85072967145,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x5a66d6c9a36d3d13,
                xxh3_128_secret: 0xca70fc1e3c52c23a5a66d6c9a36d3d13,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xd435350d0ef2c962,
                xxh3_128_secret: 0x2db5384ee87e0677d435350d0ef2c962,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x8232c7eff33b67cc,
                xxh3_128_secret: 0x9671253c46c106098232c7eff33b67cc,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x613a95595ffd0ce7,
                xxh3_128_secret: 0x86748325104bc316613a95595ffd0ce7,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x95107c98bb63fd2c,
                xxh3_128_secret: 0x88776a25e4342b0a95107c98bb63fd2c,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x179e6506fa890d5b,
                xxh3_128_secret: 0x0e7bc1f7c8af99d7179e6506fa890d5b,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xde8f90919b3c7ba8,
                xxh3_128_secret: 0x22384e84f5138a9ade8f90919b3c7ba8,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x862f255eaef57206,
                xxh3_128_secret: 0x4234a22fe2af0037862f255eaef57206,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xe4ada294617786d2,
                xxh3_128_secret: 0x5a55aa6e84038d45e4ada294617786d2,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xcfb78fe2cb5541b1,
                xxh3_128_secret: 0x844b07987e5367bfcfb78fe2cb5541b1,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xa85b613475434653,
                xxh3_128_secret: 0xf355d61004cd4933a85b613475434653,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x69f8bdd24ea4f200,
                xxh3_128_secret: 0xddd140ea524874f569f8bdd24ea4f200,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x2835261dbc1d657c,
                xxh3_128_secret: 0x0d9c50270862ce352835261dbc1d657c,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x4bd37f2ab38418e3,
                xxh3_128_secret: 0x0a82da2a0e2b0c264bd37f2ab38418e3,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf10618c3421e6479,
                xxh3_128_secret: 0x93656a8cbedd5288f10618c3421e6479,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x63a63debea205216,
                xxh3_128_secret: 0x5a50b9c39c8aacf063a63debea205216,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x09431b3bc9f0e1f6,
                xxh3_128_secret: 0xa61d03644fd2870d09431b3bc9f0e1f6,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x470efba4ca566a0a,
                xxh3_128_secret: 0x81c76f697cc2744e470efba4ca566a0a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x0e8d4bc8c6a72f40,
                xxh3_128_secret: 0x4217bca8afc751900e8d4bc8c6a72f40,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xeb0b73fc18a1ae33,
                xxh3_128_secret: 0x67a6cab9cbad4bdbeb0b73fc18a1ae33,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xebb022b36c8745b0,
                xxh3_128_secret: 0x6dfac41ad8f3f606ebb022b36c8745b0,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x6e66b8d8ef2c71f4,
                xxh3_128_secret: 0x3eb19078a334a1246e66b8d8ef2c71f4,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x7e1f95cbe6159706,
                xxh3_128_secret: 0x35383dd4b579b1cb7e1f95cbe6159706,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xbbe08d26a0aabb77,
                xxh3_128_secret: 0xd2d2eb85e96a64e0bbe08d26a0aabb77,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xd8d91832a3b34192,
                xxh3_128_secret: 0x4d446319584e1e10d8d91832a3b34192,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x849d3a629a620ac8,
                xxh3_128_secret: 0x15610b0cefbdca56849d3a629a620ac8,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xd6ca1708c9d25957,
                xxh3_128_secret: 0x10e8f07f241edb2bd6ca1708c9d25957,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xef00bea9910d7d92,
                xxh3_128_secret: 0xa6ee8a6af12c657cef00bea9910d7d92,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x94d4b0f21215957c,
                xxh3_128_secret: 0xe8f32d1e2152535494d4b0f21215957c,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x25f9483d385faefd,
                xxh3_128_secret: 0xa3927115b07b860625f9483d385faefd,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x5919105784e42f96,
                xxh3_128_secret: 0xa1bc0410ce803a5d5919105784e42f96,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x06df639a5c749c0f,
                xxh3_128_secret: 0x5ff1ddf552de1cfe06df639a5c749c0f,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x2c943f0a24df6946,
                xxh3_128_secret: 0xa45a56e6bbf357a32c943f0a24df6946,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x74fb000ccea54ee3,
                xxh3_128_secret: 0x504c450313714a4574fb000ccea54ee3,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xbe7092fbde5d70b0,
                xxh3_128_secret: 0x45168ab9ced098bbbe7092fbde5d70b0,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x0376194c420c1624,
                xxh3_128_secret: 0x3f990d013d68643f0376194c420c1624,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x3a0a1028f1c2406a,
                xxh3_128_secret: 0xbca5777cd23ec77f3a0a1028f1c2406a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xfe28718927e79844,
                xxh3_128_secret: 0x10f41108bbba6a37fe28718927e79844,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x8b45996c2d966c09,
                xxh3_128_secret: 0x753cafe31fbaed1a8b45996c2d966c09,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x0d0703eece14e49c,
                xxh3_128_secret: 0xd168c047e6f4ab720d0703eece14e49c,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x1bf89578044d0e70,
                xxh3_128_secret: 0x8f23872747ba89df1bf89578044d0e70,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x988a9df9d87e7562,
                xxh3_128_secret: 0x8b74be8a3937a280988a9df9d87e7562,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xc3d36f7be04e069c,
                xxh3_128_secret: 0xf11815243e09fd16c3d36f7be04e069c,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x01d4bc709f2c7a34,
                xxh3_128_secret: 0x2f1f6ff66cccc30301d4bc709f2c7a34,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xcd4b17fbd1ed5f06,
                xxh3_128_secret: 0x02bc8d1040356121cd4b17fbd1ed5f06,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xae336c005cb30911,
                xxh3_128_secret: 0xd5065bbe00492953ae336c005cb30911,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x206e4c7184e42a81,
                xxh3_128_secret: 0x3386495982815472206e4c7184e42a81,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xa82018776bc0fe5b,
                xxh3_128_secret: 0xc23e2950849bd35da82018776bc0fe5b,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xb7b44a5967a54ddf,
                xxh3_128_secret: 0xeb2672cf705cfccfb7b44a5967a54ddf,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x6dae661b1a0c1f58,
                xxh3_128_secret: 0x0b40a7fe6306f6746dae661b1a0c1f58,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x4ba2839790d78577,
                xxh3_128_secret: 0x16cfd41831d149924ba2839790d78577,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xb3edde68a5418f82,
                xxh3_128_secret: 0xb45c381786e18c03b3edde68a5418f82,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x36f1917c85c75811,
                xxh3_128_secret: 0x01aa65326b515e3936f1917c85c75811,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x2eb5732f29c1614a,
                xxh3_128_secret: 0x2405cb484ea4a61f2eb5732f29c1614a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x9457060d31ca8ae7,
                xxh3_128_secret: 0xc5ff658e90139fdd9457060d31ca8ae7,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x246351da6acf639a,
                xxh3_128_secret: 0x131a97ce1e59181a246351da6acf639a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x0c7fc27f2c5f2acc,
                xxh3_128_secret: 0x596b4a6cd599a7c00c7fc27f2c5f2acc,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x0588f3dae415da1d,
                xxh3_128_secret: 0x25868a0043b4fd600588f3dae415da1d,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xfcedf2660d7cd192,
                xxh3_128_secret: 0x948f33fa3fc68aa2fcedf2660d7cd192,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xdec488220d9f4d94,
                xxh3_128_secret: 0xe98963430e0df15cdec488220d9f4d94,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x5816e727de53cc3e,
                xxh3_128_secret: 0x24d30973891091185816e727de53cc3e,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x062f10cbf1c1b8e3,
                xxh3_128_secret: 0x8df7b0bf6e98d8e0062f10cbf1c1b8e3,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xb7a1de341347e512,
                xxh3_128_secret: 0xf684342e44623dccb7a1de341347e512,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xbf41782859ef3a4b,
                xxh3_128_secret: 0xf6d1660fd37bfdefbf41782859ef3a4b,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xed114cd36f227804,
                xxh3_128_secret: 0x5cb5642131fee54ded114cd36f227804,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x9d0205f333000d81,
                xxh3_128_secret: 0x68f54f3a6b8ed9549d0205f333000d81,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x882ca60150566e79,
                xxh3_128_secret: 0xeadefba751ace34a882ca60150566e79,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xae23b1637002ea8a,
                xxh3_128_secret: 0xe4a3540d32611de8ae23b1637002ea8a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xc9101fd3bb1a1526,
                xxh3_128_secret: 0xd677d9f0d8f38dc7c9101fd3bb1a1526,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x0db43afdbf8f0279,
                xxh3_128_secret: 0x63b9a111c0df0b240db43afdbf8f0279,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x1fd3d93153bbdf7a,
                xxh3_128_secret: 0x0d9f115f75f85ee91fd3d93153bbdf7a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x3acc24efd95c3b08,
                xxh3_128_secret: 0xc27647bce917f8103acc24efd95c3b08,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x6b9eb5b0aabf6c80,
                xxh3_128_secret: 0x6abe5cfd746145c36b9eb5b0aabf6c80,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x9b60c2d0a8700516,
                xxh3_128_secret: 0x88e80528bb02f0d59b60c2d0a8700516,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x9c3fa8dfac3ee5ea,
                xxh3_128_secret: 0x783800861ce31a7f9c3fa8dfac3ee5ea,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x70e642177d2bed72,
                xxh3_128_secret: 0x97fd79ff06639bbc70e642177d2bed72,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xaa805f3de7d6c6fb,
                xxh3_128_secret: 0xd26e4941999d0102aa805f3de7d6c6fb,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xb5b35bdaadaa398a,
                xxh3_128_secret: 0xa7a9815f8a89189bb5b35bdaadaa398a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xfaea0dd33bebbe64,
                xxh3_128_secret: 0x1ed863b45ba4f676faea0dd33bebbe64,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x0132ae4b8dba007a,
                xxh3_128_secret: 0x430e254191a1ba1f0132ae4b8dba007a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xd281ade3ced69c06,
                xxh3_128_secret: 0x9c6f015c532a4840d281ade3ced69c06,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x18dbcc8da9267a69,
                xxh3_128_secret: 0xdf49f3d3c5cee01418dbcc8da9267a69,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x3b7137f0933d9ada,
                xxh3_128_secret: 0x0dc0216790588fa43b7137f0933d9ada,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x3403a3ccb74810fb,
                xxh3_128_secret: 0x5b2cb1dbae2b2c943403a3ccb74810fb,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xd39ea7c11ac51142,
                xxh3_128_secret: 0xd9728fc1182e4985d39ea7c11ac51142,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x0322ca6a964ae0dc,
                xxh3_128_secret: 0xdcd1f85d040ac3b50322ca6a964ae0dc,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xe8349d509c80af1c,
                xxh3_128_secret: 0x6ab7f5665380fc0ce8349d509c80af1c,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x33df84f09d1ff485,
                xxh3_128_secret: 0x507628ecc926559e33df84f09d1ff485,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x74118737c51efc5e,
                xxh3_128_secret: 0x4190ef55e4f7c4bc74118737c51efc5e,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x4ba6206c32543164,
                xxh3_128_secret: 0x5d2a8bc39a25c0124ba6206c32543164,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xfb076264c28c14c3,
                xxh3_128_secret: 0xc99a09384b95956ffb076264c28c14c3,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x84bde8f01bdf7f83,
                xxh3_128_secret: 0x4bc25c54bfb0930f84bde8f01bdf7f83,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x0271655904a76ecd,
                xxh3_128_secret: 0x11e0546ceab266bc0271655904a76ecd,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x2332068326983541,
                xxh3_128_secret: 0x14fe9f4365f0d4392332068326983541,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x192e33fe8c55f05f,
                xxh3_128_secret: 0xaf4e01a17fa712df192e33fe8c55f05f,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x88b2afd58866cdcc,
                xxh3_128_secret: 0x35e61aae77f3c25388b2afd58866cdcc,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x9f92e40bc8103381,
                xxh3_128_secret: 0xf7960efbd4e0e61c9f92e40bc8103381,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x1113a80fc8ab9e83,
                xxh3_128_secret: 0x3703d7bfff90ccdc1113a80fc8ab9e83,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x6f8beff5a1ab13ee,
                xxh3_128_secret: 0x3d8c54ee07c9ce876f8beff5a1ab13ee,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x34e9df2cdf3f40e3,
                xxh3_128_secret: 0x82cf164b076100af34e9df2cdf3f40e3,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xae3ebbc020496900,
                xxh3_128_secret: 0x612b2cada3934125ae3ebbc020496900,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xb3c9c4ba2f38f84b,
                xxh3_128_secret: 0xc7fabe22d4c069b0b3c9c4ba2f38f84b,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x5ed2bc745b96c5d9,
                xxh3_128_secret: 0xb0231c489f9f58435ed2bc745b96c5d9,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xb7dfdc419f6d2635,
                xxh3_128_secret: 0x584ae2452a50b14cb7dfdc419f6d2635,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xc4b5d11ee56382d0,
                xxh3_128_secret: 0xeac7805bad6eb02ac4b5d11ee56382d0,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf77effbb983fc6f0,
                xxh3_128_secret: 0x4e6d3eba1b6f9dcdf77effbb983fc6f0,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x98861815cc76cdba,
                xxh3_128_secret: 0x6beb94016707f8f398861815cc76cdba,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x6daace11e9bf9cb3,
                xxh3_128_secret: 0x2135fb05b5916bf36daace11e9bf9cb3,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf13bb3f576ce1cd9,
                xxh3_128_secret: 0xbbc4d7588e9f8ec4f13bb3f576ce1cd9,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x64eba4571c073dca,
                xxh3_128_secret: 0x06632f7ccaeffe6464eba4571c073dca,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x15a49ad1fd0af523,
                xxh3_128_secret: 0xaac337b253bd99af15a49ad1fd0af523,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x3edfc032000e7bbc,
                xxh3_128_secret: 0x1c4855c666c2a98eddb8c3f53b3ca49f,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x2b4b73454da59a85,
                xxh3_128_secret: 0x97cca89c3b3c21699c07faa517ae30dd,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x293c0a35329b8bda,
                xxh3_128_secret: 0xa48c67337bc580e89c7218411bf048b3,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x22d7cbf955e9dc14,
                xxh3_128_secret: 0x5e10738d7019368480db63c2a508805b,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x36e766d0a56eaab0,
                xxh3_128_secret: 0xaf0034e9628fe3d2a4b61e835826efee,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xbbc30761f06a56fa,
                xxh3_128_secret: 0x8808ecf3ebea7fc016440eecfc499570,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x642b6444f6dc2a21,
                xxh3_128_secret: 0xd23bd8cc4682795bd91a8e7a303c9ed9,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x482f1f03c28f1c22,
                xxh3_128_secret: 0xedfa3af2f25808379645e662ac220b11,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x3b1881aa0c48acea,
                xxh3_128_secret: 0x9ac735b734a9ef8437e6b729062071b7,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf19567454917b99d,
                xxh3_128_secret: 0x42ed7c31d1d849d6fb48a98db0ce8566,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xe52bf20aa6c3d19e,
                xxh3_128_secret: 0x3ca4f8370740f8f28390a49748c309f4,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x6c6b7a420c400830,
                xxh3_128_secret: 0x7ad5e42b7d9e9293440766d34b1e698d,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xdba421ede0601dae,
                xxh3_128_secret: 0x95999390f9ca67c9b67d01688b9bbcac,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x03022ac1ee1afb0b,
                xxh3_128_secret: 0xb074bbd5091c1e84b44e8f12c3ce8332,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x6060e6a37c20096e,
                xxh3_128_secret: 0x99d07cb25ced69040c69a44e80a749a7,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x9163ef498462a588,
                xxh3_128_secret: 0x28d9bcb53dd403e11994534a5af70f11,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x84215bab204b6935,
                xxh3_128_secret: 0x42aeab3f8e4b565d3225b7feadfb971a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xe58f64fc11594813,
                xxh3_128_secret: 0x2dd42f262195e5c2a000a71bccc4aaae,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x3ccaf78bb7503182,
                xxh3_128_secret: 0x3ac4fdaf94ed09d3d48ea9b40273a507,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x14769c3e2fabc5f8,
                xxh3_128_secret: 0x076db168f187d557984922797c6c7bb1,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x4bd2a4cb84ac717b,
                xxh3_128_secret: 0x6d9494035f3469be87ddc14ab5c3f471,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x178c29ad0bc7a75c,
                xxh3_128_secret: 0x15dc3ccdb5b0e9731325db1c2f71913a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xe61202f3825a5a22,
                xxh3_128_secret: 0x643f35e06ea045876aa66c1faa8dacf1,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xad4c7bda3adf368a,
                xxh3_128_secret: 0x89c6fc198c68ed5e1bf07c8c5f5e29cd,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x5eecbaeb3ddd5fd5,
                xxh3_128_secret: 0x071e11c27f21a596bfcbb78fea520910,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xffad1e3ca43b007e,
                xxh3_128_secret: 0xd7a6eafe7b0a11384664f34ef7701003,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x52de1bc5a51c3495,
                xxh3_128_secret: 0xe8df5acd158db0edaa78d1b14ce10ee1,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xe9c20ad28326cdcd,
                xxh3_128_secret: 0x9368c2fab999a6fc967c538af31628f1,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x9e3391f1834de437,
                xxh3_128_secret: 0x7ab947ac3d51fa4a8582beed019b320a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xd3c0c841a465b8a3,
                xxh3_128_secret: 0xd5b02eee09d4381a4d8f61cb6d8544db,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x694bacd0b08dc236,
                xxh3_128_secret: 0x8c621328064052ed677d69c87f05dcb1,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x09aafdb72dca24d1,
                xxh3_128_secret: 0x1b59998f3839e653fedfd0dc468a2357,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x2c93f33855a22aa4,
                xxh3_128_secret: 0x4159a3c564c4e2059a0b9993a9517851,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x3082f5e61ecbb097,
                xxh3_128_secret: 0xd3422d8b8155645d7a238308042a1957,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xce583809542423a6,
                xxh3_128_secret: 0xce7006285e8dbfe599dda430191fb78b,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xaa7ec4bad7588f2d,
                xxh3_128_secret: 0x04c74cfac901ba3fa186e356e01e13cc,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xa6af035636412397,
                xxh3_128_secret: 0x87729420f829478e4fc01f0820cf7346,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xd29ee716c989f997,
                xxh3_128_secret: 0xd0d4a746dff87acd140fdc2204af7975,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x01a134363f18d73c,
                xxh3_128_secret: 0xba1eb873478f45d6b4ae13c0ec0de6a5,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x722e2e21abbd0083,
                xxh3_128_secret: 0x60c3f888103f1d30cf6842650ebb5f99,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf59f6baecf48761f,
                xxh3_128_secret: 0x234f9c4d5ae574b7ed1f67f1c5ce6abb,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf607bc9c7a9c35a5,
                xxh3_128_secret: 0x421b679139934224e68aaa69d563eba1,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x961df162acdc95d6,
                xxh3_128_secret: 0xfd2f7d4ba230f8ed39141eff0cc7c5ed,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xcc81f1ec691ec86b,
                xxh3_128_secret: 0xf67c5dd1f773b5dffa916b1b45f35c0d,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x937531c9419828d9,
                xxh3_128_secret: 0x3c9e512b8c9dc64961f45badd988b3b5,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xeb3b5863b37a209a,
                xxh3_128_secret: 0x3cc034d35f78fd8ecf921009271f7f46,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x718dba7a568cb59a,
                xxh3_128_secret: 0xa7d44d3860e4f2d1d46caa4c854aaa69,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x138a1e92df5ab99e,
                xxh3_128_secret: 0x4d162b78386f01c15809786ad4da1663,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x15231d4959ffb5d7,
                xxh3_128_secret: 0xf7fe0c8146c054586f58be5a1bbbc001,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xd91d558c9b866210,
                xxh3_128_secret: 0x3c79a96fcba6ddd6c15ce10113092884,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xc8495787d32b2c45,
                xxh3_128_secret: 0x074d54b30cb03069981867c378ac6d5c,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x3b13bfde59e7d775,
                xxh3_128_secret: 0x70cc11210587f42f05b59f0b8c3fcb9f,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x871911f6261c5d6e,
                xxh3_128_secret: 0x73d4f4710bcd054a7e45eecd7dfe2a5e,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x6d75f794a0c5532f,
                xxh3_128_secret: 0x48ddf1af9f0da7bacaa570c6225f3138,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x85cd56851d4b6001,
                xxh3_128_secret: 0xc05b488e28ef7ade30f6ac5f5c55320e,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x35e497d62f693899,
                xxh3_128_secret: 0x421309ab52f6c7173a708cb625f1e9f7,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x62c0f2e02752ed0d,
                xxh3_128_secret: 0x66d59f20d9ee4918d87ee58294fdf8d4,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xbda9848020c3038d,
                xxh3_128_secret: 0x8eed46f95b9bf1f8cf084453d77d7d86,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x228044a7e8340703,
                xxh3_128_secret: 0x50499cd014caf2b490aa4f9d648f0073,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x908e48443019f30e,
                xxh3_128_secret: 0x1b309797b95b9227d37a2f8dcf981dc0,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x964953a0e3a5e329,
                xxh3_128_secret: 0x2a86a19694eabd0014c42777bfb0b1c1,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xcec798af01f50b98,
                xxh3_128_secret: 0x17944640ce88bda6f7fa1696e464785c,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xefd9e9bcc22e2b88,
                xxh3_128_secret: 0xbd4928d95ae2bee7e4139554c38c5058,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x2b40a97e018a61a7,
                xxh3_128_secret: 0x484a51caee9959a14bd8bec4a16063d1,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x096ef6bfeadd8c81,
                xxh3_128_secret: 0x9e21eecf6b3ed867b26c59526aafe5a6,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xdbd93952b53c4c60,
                xxh3_128_secret: 0x2d3273861e2b1ca2d0f96d7d2497af15,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf7599f6f149df2b1,
                xxh3_128_secret: 0xf7b4f1ace2b3b70e9852898ecaa74bb2,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x273db132f18b78fe,
                xxh3_128_secret: 0x768692dd4d2f88283f77f3bb7d7e9260,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x274dcf7be32d9017,
                xxh3_128_secret: 0xeabd401f6b82a0fbfe8384dd24166a28,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x6f5dc544c69c3af1,
                xxh3_128_secret: 0x2d835401c5b33967ff5e58a3c383a447,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x8d7fbc229b25abde,
                xxh3_128_secret: 0x69d50e5b30e3777999671b10647006ae,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf2c32cbfa1ea1fc2,
                xxh3_128_secret: 0xc73fe7e6e98e28242e8c02e5093c2ac3,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x4ffdf07f7cfc6128,
                xxh3_128_secret: 0xa7692874e1098f7d9037afbbbcfe7ff2,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x24e3475cba57bd52,
                xxh3_128_secret: 0x10b62af9d79fcd2e53668ca135083685,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x2470d17777ddc6f1,
                xxh3_128_secret: 0x6363edeb0fb7725307deda4d5aa553f9,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x1c95016484d53d90,
                xxh3_128_secret: 0xc827c1d452de3ef5b227518edfb7af5b,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x7e8cb2ce7c9a300a,
                xxh3_128_secret: 0x47d2f61452482e59ff66bf5154dc1f99,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x25ff07994e06c2bf,
                xxh3_128_secret: 0x0d01dcec216c4f7a01b635565e807362,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xc157b580a5637829,
                xxh3_128_secret: 0xeedb54bf195d4571c019e9006839440d,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xaeac6bd40347d065,
                xxh3_128_secret: 0x423c2f2ca30da36adcf3bc184c0ec209,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xb806a9887e99a067,
                xxh3_128_secret: 0xf7b292dcaa0fde1ed52cf2e5982b2699,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf9f02e448c2890ce,
                xxh3_128_secret: 0xe4b9f0dd3e676cb5547f59746f25a079,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x0237340db9c82415,
                xxh3_128_secret: 0x7bc9bfa9d99a03298383021644e4bdeb,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xad25de87acd82249,
                xxh3_128_secret: 0x94dee044a65d47cf6b73b6cf496a17b2,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x5fa23dc8aad02ed5,
                xxh3_128_secret: 0x350a9c4c629ff937192ded757cd05087,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x3a7b5c90d3d247ac,
                xxh3_128_secret: 0x99f1b69f6d27a47d98e4a5655eb86a66,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x93964307d30d5e54,
                xxh3_128_secret: 0x7736ba460d7c122bc2aad9b7862f8dbc,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xc0ff1ce19825b3a2,
                xxh3_128_secret: 0x189fc113e733253761c7a915fccc1725,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xd32a8590919c2cb7,
                xxh3_128_secret: 0x0f5a771768ae9b9b74e718cefd6d48db,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xe12a9c0559b5a2e6,
                xxh3_128_secret: 0xfe4de9ffa46fb96b54d85565b7f0c345,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x6005fd1ed69c5a3f,
                xxh3_128_secret: 0xe9ae0bf615eade2c2f38260e1c4d4fd3,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xcb836d6732828812,
                xxh3_128_secret: 0x5e130b1bc7a8c3199a8f786f1e952f32,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x395f15a6f04672ba,
                xxh3_128_secret: 0x519c53dfa97648836405686ebc65a458,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xa23847aa7b8dc783,
                xxh3_128_secret: 0xa094ab09e20c7ad2197c121af6df641d,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xc75ea6d90ee2bbe9,
                xxh3_128_secret: 0xc79bf9e7c9fa006e0bb8b65df3b6ee2a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x0f773ad99b7f81ae,
                xxh3_128_secret: 0x2029126c3e1afea0bb2952cd9f8e1282,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xe4b5a61c3c89a9ad,
                xxh3_128_secret: 0xf8ef3e5fb56ab01e3bc37888084bbbae,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xb9ace8083ea0e291,
                xxh3_128_secret: 0xa3c01b1255280dcfe4df4b79d3e68774,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xa3a7e45e69b1a72b,
                xxh3_128_secret: 0x3d16d1dec50f251b9692fc6b0a1b5706,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xb94317d62c87e9f8,
                xxh3_128_secret: 0x472a18ebcbc8c0e3817ae26fd65e2203,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x686ac2caa0ac8f1d,
                xxh3_128_secret: 0xf420084b4c1653c626777d932035ec33,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x7384980f8e948d4e,
                xxh3_128_secret: 0xe9d6d6b73fafaeb0d28aa305ed63d3c2,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x079fd7172e9b5dbb,
                xxh3_128_secret: 0x864b3aa46bcf598539d0de2f37fcacae,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf4a93827b0ade00c,
                xxh3_128_secret: 0xe7050fa007dbcca9461beecc3014cb2c,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x6b2cb321679f99bf,
                xxh3_128_secret: 0x0558988910e3d1c779db13a7103d5575,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xcf2e1d3333526224,
                xxh3_128_secret: 0x4adbe1ffd28bb262eff1461bda159c30,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x0867910a0f3d2138,
                xxh3_128_secret: 0xee009f6191a12f2a090aea962168f381,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x794731c8b0191854,
                xxh3_128_secret: 0xcae4471ae45eb104f618abf05e5c4fa9,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x0f7e37ae2ea6f834,
                xxh3_128_secret: 0xca598c24b7d4afa6cbb2752a1a7b7058,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf2195888e4f098f6,
                xxh3_128_secret: 0x569bcf4978c3eae813b244c6aa3a6ff2,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x3e2e160e21c0e4d5,
                xxh3_128_secret: 0x5a9b603b384a9f7e24e60d46d640ad5f,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x050a0118dd91e4db,
                xxh3_128_secret: 0x5a41dd9b353d52e333f2400441c497fc,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x38d79e0ef7350423,
                xxh3_128_secret: 0xb9423667ce4ad97438d79e0ef7350423,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x8a5db4be8dbb00e3,
                xxh3_128_secret: 0x52efcfaa30624cc68a5db4be8dbb00e3,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf9663965ae1921eb,
                xxh3_128_secret: 0xd6e4622630be11fff9663965ae1921eb,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf58f0821b7d192e9,
                xxh3_128_secret: 0x2ee881a52c8906bbf58f0821b7d192e9,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x67967b3a120b6625,
                xxh3_128_secret: 0xc9a40171fc96408667967b3a120b6625,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x3078073b39c60198,
                xxh3_128_secret: 0x39a9969c9fa776143078073b39c60198,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x8ca50e86259ccd4a,
                xxh3_128_secret: 0x3535ca8c5fec86098ca50e86259ccd4a,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x19b491e4d188ccf6,
                xxh3_128_secret: 0xb9f42c92ebc2133019b491e4d188ccf6,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x734abab08d3bf301,
                xxh3_128_secret: 0x610ef920915b0cfb734abab08d3bf301,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x3a60f15368196d63,
                xxh3_128_secret: 0xe2b9ebc10327fdd53a60f15368196d63,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x71cf941871a79552,
                xxh3_128_secret: 0x97f578118285b05071cf941871a79552,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xf270e0829df4a18d,
                xxh3_128_secret: 0x38f7a1c97386ddbff270e0829df4a18d,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0xfa4d1ee0100ff88b,
                xxh3_128_secret: 0x839722f6e1a986d2fa4d1ee0100ff88b,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x838f7b83dbc97c6d,
                xxh3_128_secret: 0x5880c617b580e2f8838f7b83dbc97c6d,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x20a53d4ed48ea8be,
                xxh3_128_secret: 0x16860bc07af2b21620a53d4ed48ea8be,
            },
            XXHASH_Test_Vectors_With_Secret {
                xxh3_64_secret: 0x8bbde48dff0d38ec,
                xxh3_128_secret: 0x0f9b41191242ade48bbde48dff0d38ec,
            },
        ],
    ),
];

const XXH3_PATTERN_VECTORS: [XXH3_Pattern_Test_Vector; 24] = [
    XXH3_Pattern_Test_Vector {
        length: 241,
        seed: 0x0000000000000000,
        xxh3_64: 0x0b3b630948ce4a00,
        xxh3_128: 0x92b991a7192f3f080b3b630948ce4a00,
    },
    XXH3_Pattern_Test_Vector {
        length: 256,
        seed: 0x0000000000000000,
        xxh3_64: 0xec85b75bafe6ca74,
        xxh3_128: 0x24ee30633ca52c6aec85b75bafe6ca74,
    },
    XXH3_Pattern_Test_Vector {
        length: 257,
        seed: 0x0000000000000000,
        xxh3_64: 0x12ef0ff633841459,
        xxh3_128: 0x0f849a4f3e33b6c212ef0ff633841459,
    },
    XXH3_Pattern_Test_Vector {
        length: 320,
        seed: 0x0000000000000000,
        xxh3_64: 0x73df0720aa2b40f3,
        xxh3_128: 0xa53d68f8e791941b73df0720aa2b40f3,
    },
    XXH3_Pattern_Test_Vector {
        length: 511,
        seed: 0x0000000000000000,
        xxh3_64: 0x0fec8fb6eae1df8b,
        xxh3_128: 0xf7b19289ed7568430fec8fb6eae1df8b,
    },
    XXH3_Pattern_Test_Vector {
        length: 1024,
        seed: 0x0000000000000000,
        xxh3_64: 0x23bc880ebf0d29c6,
        xxh3_128: 0x4c17271c906df79223bc880ebf0d29c6,
    },
    XXH3_Pattern_Test_Vector {
        length: 1025,
        seed: 0x0000000000000000,
        xxh3_64: 0xc09fdfbc398c7d82,
        xxh3_128: 0x70a4eb1b9691d77fc09fdfbc398c7d82,
    },
    XXH3_Pattern_Test_Vector {
        length: 1088,
        seed: 0x0000000000000000,
        xxh3_64: 0xa16bad67843c5a45,
        xxh3_128: 0xfcf9dfe2b0ba271ba16bad67843c5a45,
    },
    XXH3_Pattern_Test_Vector {
        length: 2047,
        seed: 0x0000000000000000,
        xxh3_64: 0xc49f1b36d955611e,
        xxh3_128: 0x7d344df231e0f912c49f1b36d955611e,
    },
    XXH3_Pattern_Test_Vector {
        length: 4096,
        seed: 0x0000000000000000,
        xxh3_64: 0xa3c19f8174cde0bb,
        xxh3_128: 0x49d3842b33d51e8aa3c19f8174cde0bb,
    },
    XXH3_Pattern_Test_Vector {
        length: 10000,
        seed: 0x0000000000000000,
        xxh3_64: 0x441f01d9711bebed,
        xxh3_128: 0xd53e809be21e616d441f01d9711bebed,
    },
    XXH3_Pattern_Test_Vector {
        length: 65553,
        seed: 0x0000000000000000,
        xxh3_64: 0xb7f0f58a1abec2db,
        xxh3_128: 0xe6795137352010f4b7f0f58a1abec2db,
    },
    XXH3_Pattern_Test_Vector {
        length: 241,
        seed: 0x9e3779b97f4a7c15,
        xxh3_64: 0x422e82e8913e49e0,
        xxh3_128: 0xc39cbfb460caf47e422e82e8913e49e0,
    },
    XXH3_Pattern_Test_Vector {
        length: 256,
        seed: 0x9e3779b97f4a7c15,
        xxh3_64: 0xb4dbe810e81c3d97,
        xxh3_128: 0xba6635ddc89f0599b4dbe810e81c3d97,
    },
    XXH3_Pattern_Test_Vector {
        length: 257,
        seed: 0x9e3779b97f4a7c15,
        xxh3_64: 0xb87fedcb6c4cd0d3,
        xxh3_128: 0x7eb7dcc911d97a4eb87fedcb6c4cd0d3,
    },
    XXH3_Pattern_Test_Vector {
        length: 320,
        seed: 0x9e3779b97f4a7c15,
        xxh3_64: 0x1442756b9fd983a6,
        xxh3_128: 0x6962e651d3e9134e1442756b9fd983a6,
    },
    XXH3_Pattern_Test_Vector {
        length: 511,
        seed: 0x9e3779b97f4a7c15,
        xxh3_64: 0xb15a032408e79741,
        xxh3_128: 0x655285fb79614244b15a032408e79741,
    },
    XXH3_Pattern_Test_Vector {
        length: 1024,
        seed: 0x9e3779b97f4a7c15,
        xxh3_64: 0x7e249adc60e1f9b4,
        xxh3_128: 0x927c8d2b50d33f537e249adc60e1f9b4,
    },
    XXH3_Pattern_Test_Vector {
        length: 1025,
        seed: 0x9e3779b97f4a7c15,
        xxh3_64: 0x16cfe055154ff1dd,
        xxh3_128: 0x0d225711ec9bb34416cfe055154ff1dd,
    },
    XXH3_Pattern_Test_Vector {
        length: 1088,
        seed: 0x9e3779b97f4a7c15,
        xxh3_64: 0x944ceebc0cd06093,
        xxh3_128: 0x94a42d1b269cc1c9944ceebc0cd06093,
    },
    XXH3_Pattern_Test_Vector {
        length: 2047,
        seed: 0x9e3779b97f4a7c15,
        xxh3_64: 0xed9dffa68a84fdb9,
        xxh3_128: 0xb3976bb88e4197cced9dffa68a84fdb9,
    },
    XXH3_Pattern_Test_Vector {
        length: 4096,
        seed: 0x9e3779b97f4a7c15,
        xxh3_64: 0x224e1aff9c0f0707,
        xxh3_128: 0x95fad31aabba45e1224e1aff9c0f0707,
    },
    XXH3_Pattern_Test_Vector {
        length: 10000,
        seed: 0x9e3779b97f4a7c15,
        xxh3_64: 0xd19cf166bc6207df,
        xxh3_128: 0x0540bede911260ffd19cf166bc6207df,
    },
    XXH3_Pattern_Test_Vector {
        length: 65553,
        seed: 0x9e3779b97f4a7c15,
        xxh3_64: 0x35577cdf8b9c71d9,
        xxh3_128: 0x3b2412f9e665e7d835577cdf8b9c71d9,
    },
];
