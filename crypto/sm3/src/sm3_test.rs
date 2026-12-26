use crate::sm3::*;

struct Vector {
    expected: &'static str,
    input: &'static str,
}

const ABCD16: &str = concat!(
    "abcd", "abcd", "abcd", "abcd", "abcd", "abcd", "abcd", "abcd", "abcd", "abcd", "abcd", "abcd",
    "abcd", "abcd", "abcd", "abcd",
);

const VECTORS: [Vector; 5] = [
    Vector {
        expected: "1ab21d8355cfa17f8e61194831e81a8f22bec8c728fefb747ed035eb5082aa2b",
        input: "",
    },
    Vector {
        expected: "66c7f0f462eeedd9d1f2d46bdc10e4e24167c4875cf2f7a2297da02b8f4ba8e0",
        input: "abc",
    },
    Vector {
        expected: "debe9ff92275b8a138604889c18e5a4d6fdb70e5387e5765293dcba39c0c5732",
        input: ABCD16,
    },
    Vector {
        expected: "5fdfe814b8573ca021983970fc79b2218c9570369b4859684e2e4c3fc76cb8ea",
        input: "The quick brown fox jumps over the lazy dog",
    },
    Vector {
        expected: "ca27d14a42fc04c1e5ecf574a95a8c2d70ecb5805e9b429026ccac8f28b20098",
        input: "The quick brown fox jumps over the lazy cog",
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
fn test_hash_sm3() {
    let mut i: usize = 0;
    while i < VECTORS.len() {
        let vector = &VECTORS[i];
        let digest = hash_bytes(vector.input.as_bytes());
        let got = hex_encode(&digest);
        assert!(
            got == vector.expected,
            "SM3: expected {} for input of {}, but got {} instead",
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
                "SM3/incremental chunk {}: expected {} for input of {}, but got {} instead",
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
    let want = "66c7f0f462eeedd9d1f2d46bdc10e4e24167c4875cf2f7a2297da02b8f4ba8e0";

    let mut ctx = Context::default();
    init(&mut ctx);
    update(&mut ctx, msg);

    let mut cloned = Context::default();
    clone(&mut cloned, &ctx);

    let mut digest_a = [0u8; DIGEST_SIZE];
    let mut digest_b = [0u8; DIGEST_SIZE];
    let mut digest_c = [0u8; DIGEST_SIZE];

    final_with_clone(&mut ctx, &mut digest_a, true);
    assert!(ctx.is_initialized, "SM3/finalize_clone reset the original");
    r#final(&mut ctx, &mut digest_b);
    assert!(!ctx.is_initialized, "SM3/final did not reset the context");
    r#final(&mut cloned, &mut digest_c);

    let a = hex_encode(&digest_a);
    let b = hex_encode(&digest_b);
    let c = hex_encode(&digest_c);
    assert!(
        a == want && b == want && c == want,
        "SM3/rolling: expected {} == {} == {} == {}",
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
    assert!(!ctx.is_initialized, "SM3/reset left is_initialized set");
    reset(&mut ctx);
    assert!(!ctx.is_initialized, "SM3/reset changed a reset context");
    return;
}

#[test]
#[should_panic(expected = "crypto/sm3: invalid destination digest size")]
fn test_final_short_digest_panics() {
    let mut ctx = Context::default();
    let mut short = [0u8; DIGEST_SIZE - 1];
    init(&mut ctx);
    r#final(&mut ctx, &mut short);
    return;
}

#[test]
#[should_panic(expected = "crypto/sm3: context is not initialized")]
fn test_update_uninitialized_panics() {
    let mut ctx = Context::default();
    update(&mut ctx, b"abc");
    return;
}
