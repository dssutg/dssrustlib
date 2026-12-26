use crate::sha1::*;

struct Vector {
    expected: &'static str,
    input: &'static str,
}

const VECTORS: [Vector; 8] = [
        // - https://csrc.nist.gov/csrc/media/projects/cryptographic-standards-and-guidelines/documents/examples/sha_all.pdf - https://www.di-mgt.com.au/sha_testvectors.html
    Vector {
        expected: "da39a3ee5e6b4b0d3255bfef95601890afd80709",
        input: "",
    },
    Vector {
        expected: "a9993e364706816aba3e25717850c26c9cd0d89d",
        input: "abc",
    },
    Vector {
        expected: "f9537c23893d2014f365adf8ffe33b8eb0297ed1",
        input: "abcdbcdecdefdefgefghfghighijhi",
    },
    Vector {
        expected: "346fb528a24b48f563cb061470bcfd23740427ad",
        input: "jkijkljklmklmnlmnomnopnopq",
    },
    Vector {
        expected: "86f7e437faa5a7fce15d1ddcb9eaeaea377667b8",
        input: "a",
    },
    Vector {
        expected: "c729c8996ee0a6f74f4f3248e8957edf704fb624",
        input: "01234567012345670123456701234567",
    },
    Vector {
        expected: "84983e441c3bd26ebaae4aa1f95129e5e54670f1",
        input: "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
    },
    Vector {
        expected: "a49b2446a02c645bf419f995b67091253a04a259",
        input: "abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu",
    },
];

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    let mut i: usize = 0;
    while i < bytes.len() {
        let byte = bytes[i];
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
        i += 1;
    }
    return out;
}

fn hash_bytes(input: &[u8]) -> [u8; DIGEST_SIZE] {
    let mut ctx = Context::default();
    let mut digest = [0u8; DIGEST_SIZE];
    init(&mut ctx);
    update(&mut ctx, input);
    r#final(&mut ctx, &mut digest);
    return digest;
}

#[test]
fn test_hash_sha1() {
    let mut i: usize = 0;
    while i < VECTORS.len() {
        let vector = &VECTORS[i];
        let digest = hash_bytes(vector.input.as_bytes());
        let got = hex_encode(&digest);
        assert!(
            got == vector.expected,
            "SHA1: expected {} for input of {}, but got {} instead",
            vector.expected,
            vector.input,
            got
        );
        i += 1;
    }
    return;
}

// test_incremental feeds every vector through every chunk size so partial buffers and block boundaries are exercised.
#[test]
fn test_incremental() {
    const CHUNK_SIZES: [usize; 7] = [1, 2, 3, 7, 13, 64, 65];
    let mut c: usize = 0;
    while c < CHUNK_SIZES.len() {
        let chunk = CHUNK_SIZES[c];
        let mut i: usize = 0;
        while i < VECTORS.len() {
            let vector = &VECTORS[i];
            let input = vector.input.as_bytes();
            let mut ctx = Context::default();
            init(&mut ctx);
            let mut off: usize = 0;
            while off < input.len() {
                let mut end = off + chunk;
                if end > input.len() {
                    end = input.len();
                }
                update(&mut ctx, &input[off..end]);
                off = end;
            }
            let mut digest = [0u8; DIGEST_SIZE];
            r#final(&mut ctx, &mut digest);
            let got = hex_encode(&digest);
            assert!(
                got == vector.expected,
                "SHA1/incremental chunk {}: expected {} for input of {}, but got {} instead",
                chunk,
                vector.expected,
                vector.input,
                got
            );
            i += 1;
        }
        c += 1;
    }
    return;
}

#[test]
fn test_finalize_clone() {
    let msg = b"abc";
    let want = "a9993e364706816aba3e25717850c26c9cd0d89d";

    let mut ctx = Context::default();
    init(&mut ctx);
    assert!(
        !ctx.is_hw_accelerated,
        "SHA1: portable implementation set hw flag"
    );
    update(&mut ctx, msg);

    let mut cloned = Context::default();
    clone(&mut cloned, &ctx);

    let mut digest_a = [0u8; DIGEST_SIZE];
    let mut digest_b = [0u8; DIGEST_SIZE];
    let mut digest_c = [0u8; DIGEST_SIZE];

    final_with_clone(&mut ctx, &mut digest_a, true);
    assert!(ctx.is_initialized, "SHA1/finalize_clone reset the original");
    r#final(&mut ctx, &mut digest_b);
    assert!(!ctx.is_initialized, "SHA1/final did not reset the context");
    r#final(&mut cloned, &mut digest_c);

    let a = hex_encode(&digest_a);
    let b = hex_encode(&digest_b);
    let c = hex_encode(&digest_c);
    assert!(
        a == want && b == want && c == want,
        "SHA1/rolling: expected {} == {} == {} == {}",
        want,
        a,
        b,
        c
    );
    return;
}

#[test]
fn test_reset() {
    let mut ctx = Context::default();
    init(&mut ctx);
    update(&mut ctx, b"abc");
    reset(&mut ctx);
    assert!(!ctx.is_initialized, "SHA1/reset left is_initialized set");
    reset(&mut ctx);
    assert!(!ctx.is_initialized, "SHA1/reset changed a reset context");
    return;
}

#[test]
#[should_panic(expected = "crypto/sha1: invalid destination digest size")]
fn test_final_short_digest_panics() {
    let mut ctx = Context::default();
    let mut short = [0u8; DIGEST_SIZE - 1];
    init(&mut ctx);
    r#final(&mut ctx, &mut short);
    return;
}

#[test]
#[should_panic(expected = "crypto/sha1: context is not initialized")]
fn test_update_uninitialized_panics() {
    let mut ctx = Context::default();
    update(&mut ctx, b"abc");
    return;
}
