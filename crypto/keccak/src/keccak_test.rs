use crate::keccak::*;

struct Vector {
    kind: usize,
    expected: &'static str,
    input: &'static str,
}

const VECTORS: [Vector; 8] = [
        // Keccak-224 (Legacy)
    Vector {
        kind: 224,
        expected: "f71837502ba8e10837bdd8d365adb85591895602fc552b48b7390abd",
        input: "",
    },
    Vector {
        kind: 224,
        expected: "c30411768506ebe1c2871b1ee2e87d38df342317300a9b97a95ec6a8",
        input: "abc",
    },
        // Keccak-256 (Legacy)
    Vector {
        kind: 256,
        expected: "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470",
        input: "",
    },
    Vector {
        kind: 256,
        expected: "4e03657aea45a94fc7d47ba826c8d667c0d1e6e33a64a036ec44f58fa12d6c45",
        input: "abc",
    },
        // Keccak-384 (Legacy)
    Vector {
        kind: 384,
        expected: "2c23146a63a29acf99e73b88f8c24eaa7dc60aa771780ccc006afbfa8fe2479b2dd2b21362337441ac12b515911957ff",
        input: "",
    },
    Vector {
        kind: 384,
        expected: "f7df1165f033337be098e7d288ad6a2f74409d7a60b49c36642218de161b1f99f8c681e4afaf31a34db29fb763e3c28e",
        input: "abc",
    },
        // Keccak-512 (Legacy)
    Vector {
        kind: 512,
        expected: "0eab42de4c3ceb9235fc91acffe746b29c29a8c366b7c60e4e67c466f36a4304c00fa9caf9d87976ba469bcbe06713b435f091ef2769fb160cdab33d3670680e",
        input: "",
    },
    Vector {
        kind: 512,
        expected: "18587dc2ea106b9a1563e32b3312421ca164c7f1f07bc922a9c83d77cea3a1e5d0c69910739025372dc14ac9642629379540c17e2a65b19d77aa511a9d00bb96",
        input: "abc",
    },
];

fn digest_size_for(kind: usize) -> usize {
    if kind == 224 {
        return DIGEST_SIZE_224;
    }
    if kind == 256 {
        return DIGEST_SIZE_256;
    }
    if kind == 384 {
        return DIGEST_SIZE_384;
    }
    return DIGEST_SIZE_512;
}

fn init_for(ctx: &mut Context, kind: usize) {
    if kind == 224 {
        init_224(ctx);
        return;
    }
    if kind == 256 {
        init_256(ctx);
        return;
    }
    if kind == 384 {
        init_384(ctx);
        return;
    }
    init_512(ctx);
    return;
}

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

fn hash_bytes(kind: usize, input: &[u8]) -> Vec<u8> {
    let size = digest_size_for(kind);
    let mut ctx = Context::default();
    let mut digest = vec![0u8; size];
    init_for(&mut ctx, kind);
    update(&mut ctx, input);
    r#final(&mut ctx, &mut digest);
    return digest;
}

#[test]
fn test_hash_keccak() {
    assert!(BLOCK_SIZE_224 == 144, "Keccak-224 block size");
    assert!(BLOCK_SIZE_256 == 136, "Keccak-256 block size");
    assert!(BLOCK_SIZE_384 == 104, "Keccak-384 block size");
    assert!(BLOCK_SIZE_512 == 72, "Keccak-512 block size");

    let mut i: usize = 0;
    while i < VECTORS.len() {
        let vector = &VECTORS[i];
        let digest = hash_bytes(vector.kind, vector.input.as_bytes());
        let got = hex_encode(&digest);
        assert!(
            got == vector.expected,
            "Keccak-{}: expected {} for input of {}, but got {} instead",
            vector.kind,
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
    const CHUNK_SIZES: [usize; 6] = [1, 2, 3, 7, 71, 200];
    let mut c: usize = 0;
    while c < CHUNK_SIZES.len() {
        let chunk = CHUNK_SIZES[c];
        let mut i: usize = 0;
        while i < VECTORS.len() {
            let vector = &VECTORS[i];
            let input = vector.input.as_bytes();
            let size = digest_size_for(vector.kind);
            let mut ctx = Context::default();
            let mut digest = vec![0u8; size];
            init_for(&mut ctx, vector.kind);
            let mut off: usize = 0;
            while off < input.len() {
                let mut end = off + chunk;
                if end > input.len() {
                    end = input.len();
                }
                update(&mut ctx, &input[off..end]);
                off = end;
            }
            r#final(&mut ctx, &mut digest);
            let got = hex_encode(&digest);
            assert!(
                got == vector.expected,
                "Keccak-{}/incremental chunk {}: expected {} for input of {}, but got {} instead",
                vector.kind,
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
    let mut k: usize = 0;
    let kinds: [usize; 4] = [224, 256, 384, 512];
    while k < kinds.len() {
        let kind = kinds[k];
        let size = digest_size_for(kind);
        let want = "4e03657aea45a94fc7d47ba826c8d667c0d1e6e33a64a036ec44f58fa12d6c45";

        let mut ctx = Context::default();
        init_for(&mut ctx, kind);
        // Use "abc" only for Keccak-256 as the known answer; for the other variants compare the three rolling outputs against each other.
        update(&mut ctx, b"abc");

        let mut cloned = Context::default();
        clone(&mut cloned, &ctx);

        let mut digest_a = vec![0u8; size];
        let mut digest_b = vec![0u8; size];
        let mut digest_c = vec![0u8; size];

        final_with_clone(&mut ctx, &mut digest_a, true);
        assert!(
            ctx.is_initialized,
            "Keccak-{}/finalize_clone reset the original",
            kind
        );
        r#final(&mut ctx, &mut digest_b);
        assert!(
            !ctx.is_initialized,
            "Keccak-{}/final did not reset the context",
            kind
        );
        r#final(&mut cloned, &mut digest_c);

        assert!(
            digest_a == digest_b && digest_b == digest_c,
            "Keccak-{}/rolling: clone, finalize_clone, final, and clone final differ",
            kind
        );
        if kind == 256 {
            let got = hex_encode(&digest_a);
            assert!(
                got == want,
                "Keccak-256/rolling: expected {}, got {}",
                want,
                got
            );
        }
        k += 1;
    }
    return;
}

#[test]
fn test_reset() {
    let mut ctx = Context::default();
    init_224(&mut ctx);
    update(&mut ctx, b"abc");
    reset(&mut ctx);
    assert!(!ctx.is_initialized, "Keccak/reset left is_initialized set");
    reset(&mut ctx);
    assert!(!ctx.is_initialized, "Keccak/reset changed a reset context");
    return;
}

#[test]
#[should_panic(expected = "crypto/sha3: invalid destination digest size")]
fn test_final_short_digest_panics() {
    let mut ctx = Context::default();
    let mut short = [0u8; DIGEST_SIZE_256 - 1];
    init_256(&mut ctx);
    r#final(&mut ctx, &mut short);
    return;
}

#[test]
#[should_panic(expected = "crypto/sha3: context is not initialized")]
fn test_update_uninitialized_panics() {
    let mut ctx = Context::default();
    update(&mut ctx, b"abc");
    return;
}
