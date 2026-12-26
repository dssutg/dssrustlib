use crate::shake::*;

struct ShakeVector {
    sec_strength: usize,
    output: &'static str,
    input: &'static str,
}

const SHAKE_VECTORS: [ShakeVector; 6] = [
    // SHAKE128
    ShakeVector {
        sec_strength: 128,
        output: "7f9c2ba4e88f827d616045507605853e",
        input: "",
    },
    ShakeVector {
        sec_strength: 128,
        output: "f4202e3c5852f9182a0430fd8144f0a7",
        input: "The quick brown fox jumps over the lazy dog",
    },
    ShakeVector {
        sec_strength: 128,
        output: "853f4538be0db9621a6cea659a06c110",
        input: "The quick brown fox jumps over the lazy dof",
    },
    // SHAKE256
    ShakeVector {
        sec_strength: 256,
        output: "46b9dd2b0ba88d13233b3feb743eeb243fcd52ea62b81b82b50c27646ed5762f",
        input: "",
    },
    ShakeVector {
        sec_strength: 256,
        output: "2f671343d9b2e1604dc9dcf0753e5fe15c7c64a0d283cbbf722d411a0e36f6ca",
        input: "The quick brown fox jumps over the lazy dog",
    },
    ShakeVector {
        sec_strength: 256,
        output: "46b1ebb2e142c38b9ac9081bef72877fe4723959640fa57119b366ce6899d401",
        input: "The quick brown fox jumps over the lazy dof",
    },
];

struct CShakeVector {
    sec_strength: usize,
    domainsep: String,
    output: &'static str,
    input: &'static str,
}

fn hex_nibble(c: u8) -> u8 {
    if c >= b'0' && c <= b'9' {
        return c - b'0';
    }
    if c >= b'a' && c <= b'f' {
        return c - b'a' + 10;
    }
    if c >= b'A' && c <= b'F' {
        return c - b'A' + 10;
    }
    panic!("invalid hex digit");
}

fn hex_decode(s: &str) -> Vec<u8> {
    let bytes = s.as_bytes();
    assert!(bytes.len() % 2 == 0, "hex decode: odd length");
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut i: usize = 0;
    while i < bytes.len() {
        let hi = hex_nibble(bytes[i]);
        let lo = hex_nibble(bytes[i + 1]);
        out.push((hi << 4) | lo);
        i += 2;
    }
    return out;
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

fn init_for(ctx: &mut Context, sec_strength: usize) {
    if sec_strength == 128 {
        init_128(ctx);
    } else {
        init_256(ctx);
    }
    return;
}

fn init_cshake_for(ctx: &mut Context, sec_strength: usize, domain_sep: &[u8]) {
    if sec_strength == 128 {
        init_cshake_128(ctx, domain_sep);
    } else {
        init_cshake_256(ctx, domain_sep);
    }
    return;
}

#[test]
fn test_shake() {
    let mut i: usize = 0;
    while i < SHAKE_VECTORS.len() {
        let vector = &SHAKE_VECTORS[i];
        let mut dst = vec![0u8; vector.output.len() / 2];
        let mut ctx = Context::default();
        init_for(&mut ctx, vector.sec_strength);
        write(&mut ctx, vector.input.as_bytes());
        read(&mut ctx, &mut dst);
        let got = hex_encode(&dst);
        assert!(
            got == vector.output,
            "SHAKE{}: Expected: {} for input of {}, but got {} instead",
            vector.sec_strength,
            vector.output,
            vector.input,
            got
        );
        i += 1;
    }
    return;
}

// TurboSHAKE runs reduced rounds; init must restore all 24 for SHAKE. The standalone shake crate has no turboshake dependency, so the reduced-round state is reproduced by setting the context's starting round directly.
#[test]
fn test_shake_reused_context() {
    let mut ctx = Context::default();
    init_128(&mut ctx);
    ctx.keccak_round_start = 12;
    init_128(&mut ctx);

    let mut dst = [0u8; 16];
    read(&mut ctx, &mut dst);
    let got = hex_encode(&dst);
    let want = "7f9c2ba4e88f827d616045507605853e";
    assert!(
        got == want,
        "SHAKE128 after TurboSHAKE128: Expected: {}, but got {} instead",
        want,
        got
    );
    return;
}

#[test]
fn test_cshake() {
    let vectors: [CShakeVector; 5] = [
                // cSHAKE128 - https://csrc.nist.gov/CSRC/media/Projects/Cryptographic-Standards-and-Guidelines/documents/examples/cSHAKE_samples.pdf
        CShakeVector {
            sec_strength: 128,
            domainsep: "Email Signature".to_string(),
            output: "c1c36925b6409a04f1b504fcbca9d82b4017277cb5ed2b2065fc1d3814d5aaf5",
            input: "00010203",
        },
        CShakeVector {
            sec_strength: 128,
            domainsep: "Email Signature".to_string(),
            output: "c5221d50e4f822d96a2e8881a961420f294b7b24fe3d2094baed2c6524cc166b",
            input: "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f606162636465666768696a6b6c6d6e6f707172737475767778797a7b7c7d7e7f808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9fa0a1a2a3a4a5a6a7a8a9aaabacadaeafb0b1b2b3b4b5b6b7b8b9babbbcbdbebfc0c1c2c3c4c5c6c7",
        },
                // cSHAKE256 - https://csrc.nist.gov/CSRC/media/Projects/Cryptographic-Standards-and-Guidelines/documents/examples/cSHAKE_samples.pdf
        CShakeVector {
            sec_strength: 256,
            domainsep: "Email Signature".to_string(),
            output: "d008828e2b80ac9d2218ffee1d070c48b8e4c87bff32c9699d5b6896eee0edd164020e2be0560858d9c00c037e34a96937c561a74c412bb4c746469527281c8c",
            input: "00010203",
        },
        CShakeVector {
            sec_strength: 256,
            domainsep: "Email Signature".to_string(),
            output: "07dc27b11e51fbac75bc7b3c1d983e8b4b85fb1defaf218912ac86430273091727f42b17ed1df63e8ec118f04b23633c1dfb1574c8fb55cb45da8e25afb092bb",
            input: "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f606162636465666768696a6b6c6d6e6f707172737475767778797a7b7c7d7e7f808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9fa0a1a2a3a4a5a6a7a8a9aaabacadaeafb0b1b2b3b4b5b6b7b8b9babbbcbdbebfc0c1c2c3c4c5c6c7",
        },
                // cSHAKE128 - bytepad edge case (https://github.com/golang/go/issues/69169)
        // If the implementation incorrectly pads an extra rate-bytes of 0s if the domain separator is exactly rate-bytes long, this will return:
        // 430d3ebae1528304465f3b6f2ed34a7b931af804afe97d0e2a2796abf5725281
        // See: https://github.com/golang/go/issues/69169
        CShakeVector {
            sec_strength: 128,
            domainsep: "x".repeat(161),
            output: "2cf20c4b26c9ee7751eaa273368e616c868e7275178634e1ecdbac80d4cab5f4",
            input: "",
        },
    ];

    let mut i: usize = 0;
    while i < vectors.len() {
        let vector = &vectors[i];
        let mut dst = vec![0u8; vector.output.len() / 2];
        let data = hex_decode(vector.input);
        let mut ctx = Context::default();
        init_cshake_for(&mut ctx, vector.sec_strength, vector.domainsep.as_bytes());
        write(&mut ctx, &data);
        read(&mut ctx, &mut dst);
        let got = hex_encode(&dst);
        assert!(
            got == vector.output,
            "cSHAKE{}: Expected: {} for input of {}, but got {} instead",
            vector.sec_strength,
            vector.output,
            vector.input,
            got
        );
        i += 1;
    }
    return;
}

// test_streaming_clone_reset exercises XOF chunked reads, clone state preservation, and reset.
#[test]
fn test_streaming_clone_reset() {
    let msg = b"The quick brown fox jumps over the lazy dog";
    let mut ctx = Context::default();
    init_128(&mut ctx);
    write(&mut ctx, msg);

    let mut cloned = Context::default();
    clone(&mut cloned, &ctx);

    let mut first = [0u8; 7];
    let mut rest = [0u8; 9];
    let mut whole = [0u8; 16];
    read(&mut ctx, &mut first);
    read(&mut ctx, &mut rest);
    read(&mut cloned, &mut whole);

    let mut joined = [0u8; 16];
    let mut i: usize = 0;
    while i < first.len() {
        joined[i] = first[i];
        i += 1;
    }
    while i < 16 {
        joined[i] = rest[i - first.len()];
        i += 1;
    }
    assert!(
        joined == whole,
        "SHAKE chunked read differs from single read"
    );

    reset(&mut ctx);
    assert!(!ctx.is_initialized, "SHAKE/reset left is_initialized set");
    reset(&mut ctx);
    return;
}

#[test]
#[should_panic(expected = "crypto/sha3: context already finalized")]
fn test_write_after_read_panics() {
    let mut ctx = Context::default();
    let mut dst = [0u8; 16];
    init_128(&mut ctx);
    read(&mut ctx, &mut dst);
    write(&mut ctx, b"late");
    return;
}
