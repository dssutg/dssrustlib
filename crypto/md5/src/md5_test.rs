use crate::md5::*;

struct Vector {
    expected: &'static str,
    input: &'static str,
}

const VECTORS: [Vector; 7] = [
    // - https://datatracker.ietf.org/doc/html/rfc1321
    Vector {
        expected: "d41d8cd98f00b204e9800998ecf8427e",
        input: "",
    },
    Vector {
        expected: "0cc175b9c0f1b6a831c399e269772661",
        input: "a",
    },
    Vector {
        expected: "900150983cd24fb0d6963f7d28e17f72",
        input: "abc",
    },
    Vector {
        expected: "f96b697d7cb7938d525a2f31aaf161d0",
        input: "message digest",
    },
    Vector {
        expected: "c3fcd3d76192e4007dfb496cca67e13b",
        input: "abcdefghijklmnopqrstuvwxyz",
    },
    Vector {
        expected: "d174ab98d277d9f5a5611c2c9f419d9f",
        input: "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789",
    },
    Vector {
        expected: "57edf4a22be3c955ac49da2e2107b67a",
        input: "12345678901234567890123456789012345678901234567890123456789012345678901234567890",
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
fn test_hash_md5() {
    let mut i: usize = 0;
    while i < VECTORS.len() {
        let vector = &VECTORS[i];
        let digest = hash_bytes(vector.input.as_bytes());
        let got = hex_encode(&digest);
        assert!(
            got == vector.expected,
            "MD5: expected {} for input of {}, but got {} instead",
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
    const CHUNK_SIZES: [usize; 6] = [1, 2, 3, 7, 13, 64];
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
                "MD5/incremental chunk {}: expected {} for input of {}, but got {} instead",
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
    let msg = b"The quick brown fox jumps over the lazy dog";
    let want = "9e107d9d372bb6826bd81d3542a419d6";

    let mut ctx = Context::default();
    init(&mut ctx);
    update(&mut ctx, msg);

    let mut cloned = Context::default();
    clone(&mut cloned, &ctx);

    let mut digest_a = [0u8; DIGEST_SIZE];
    let mut digest_b = [0u8; DIGEST_SIZE];
    let mut digest_c = [0u8; DIGEST_SIZE];

    final_with_clone(&mut ctx, &mut digest_a, true);
    assert!(ctx.is_initialized, "MD5/finalize_clone reset the original");
    r#final(&mut ctx, &mut digest_b);
    assert!(!ctx.is_initialized, "MD5/final did not reset the context");
    r#final(&mut cloned, &mut digest_c);

    let a = hex_encode(&digest_a);
    let b = hex_encode(&digest_b);
    let c = hex_encode(&digest_c);
    assert!(
        a == want && b == want && c == want,
        "MD5/rolling: expected {} == {} == {} == {}",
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
    assert!(!ctx.is_initialized, "MD5/reset left is_initialized set");
    // Resetting an already reset context is a no-op, not a panic.
    reset(&mut ctx);
    assert!(!ctx.is_initialized, "MD5/reset changed a reset context");
    return;
}

#[test]
#[should_panic(expected = "crypto/md5: invalid destination digest size")]
fn test_final_short_digest_panics() {
    let mut ctx = Context::default();
    let mut short = [0u8; DIGEST_SIZE - 1];
    init(&mut ctx);
    r#final(&mut ctx, &mut short);
    return;
}

#[test]
#[should_panic(expected = "crypto/md5: context is not initialized")]
fn test_update_uninitialized_panics() {
    let mut ctx = Context::default();
    update(&mut ctx, b"abc");
    return;
}
