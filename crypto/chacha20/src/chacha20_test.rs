// - SHA-512/256 is implemented locally in this test module for the digest vector; crates are standalone.

use crate::chacha20::*;

const PLAINTEXT_SUNSCREEN_STR: &str = "Ladies and Gentlemen of the class of '99: If I could offer you only one tip for the future, sunscreen would be it.";

fn decode_hex(s: &str) -> Vec<u8> {
    fn value(c: u8) -> u8 {
        match c {
            b'0'..=b'9' => return c - b'0',
            b'a'..=b'f' => return c - b'a' + 10,
            b'A'..=b'F' => return c - b'A' + 10,
            _ => return 0,
        }
    }
    let bytes = s.as_bytes();
    assert!(bytes.len() % 2 == 0, "odd hex length");
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut i = 0usize;
    while i < bytes.len() {
        out.push((value(bytes[i]) << 4) | value(bytes[i + 1]));
        i += 2;
    }
    return out;
}

fn encode_hex(data: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(data.len() * 2);
    let mut i = 0usize;
    while i < data.len() {
        out.push(DIGITS[(data[i] >> 4) as usize] as char);
        out.push(DIGITS[(data[i] & 0x0f) as usize] as char);
        i += 1;
    }
    return out;
}

fn supported_chacha_impls() -> Vec<Implementation> {
    let mut impls = Vec::with_capacity(1);
    impls.push(Implementation::Portable);
    return impls;
}

#[test]
fn test_chacha20() {
    let impls = supported_chacha_impls();
    for impl_kind in impls {
        test_chacha20_stream(impl_kind);
        test_chacha20_final_block(impl_kind);
    }
    return;
}

fn test_chacha20_stream(impl_kind: Implementation) {
    // Test cases taken from RFC 8439 and draft-irtf-cfrg-xchacha-03.
    let plaintext = PLAINTEXT_SUNSCREEN_STR.as_bytes();

    let key: [u8; KEY_SIZE] = [
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e,
        0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d,
        0x1e, 0x1f,
    ];
    let iv: [u8; IV_SIZE] = [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x4a, 0x00, 0x00, 0x00, 0x00,
    ];
    let ciphertext_hex = "6e2e359a2568f98041ba0728dd0d6981e97e7aec1d4360c20a27afccfd9fae0bf91b65c5524733ab8f593dabcd62b3571639d624e65152ab8f530c359f0861d807ca0dbf500d6a6156a38e088a22b65e52bc514d16ccf806818ce91ab77937365af90bbf74a35be6b40b8eedf2785e42874d";
    let ciphertext = decode_hex(ciphertext_hex);

    let mut derived_ciphertext = vec![0u8; ciphertext.len()];
    let mut ctx = Context::default();
    init(&mut ctx, &key, &iv, impl_kind);
    seek(&mut ctx, 1); // The test vectors start the counter at 1.
    xor_bytes(&mut ctx, &mut derived_ciphertext, plaintext);
    assert!(
        derived_ciphertext == ciphertext,
        "chacha20/{:?}: Expected {} for xor_bytes(plaintext_str), but got {} instead",
        impl_kind,
        ciphertext_hex,
        encode_hex(&derived_ciphertext)
    );

    let xkey: [u8; KEY_SIZE] = [
        0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8a, 0x8b, 0x8c, 0x8d, 0x8e,
        0x8f, 0x90, 0x91, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0x9b, 0x9c, 0x9d,
        0x9e, 0x9f,
    ];
    let xiv: [u8; XIV_SIZE] = [
        0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x4b, 0x4c, 0x4d, 0x4e,
        0x4f, 0x50, 0x51, 0x52, 0x53, 0x54, 0x55, 0x56, 0x57,
    ];
    let xciphertext_hex = "bd6d179d3e83d43b9576579493c0e939572a1700252bfaccbed2902c21396cbb731c7f1b0b4aa6440bf3a82f4eda7e39ae64c6708c54c216cb96b72e1213b4522f8c9ba40db5d945b11b69b982c1bb9e3f3fac2bc369488f76b2383565d3fff921f9664c97637da9768812f615c68b13b52e";
    let xciphertext = decode_hex(xciphertext_hex);

    init(&mut ctx, &xkey, &xiv, impl_kind);
    seek(&mut ctx, 1);
    xor_bytes(&mut ctx, &mut derived_ciphertext, plaintext);
    assert!(
        derived_ciphertext == xciphertext,
        "chacha20/{:?}: Expected {} for xor_bytes(plaintext_str), but got {} instead",
        impl_kind,
        xciphertext_hex,
        encode_hex(&derived_ciphertext)
    );

    // Exact in-place XOR through the Rust-only helper.
    let mut in_place = plaintext.to_vec();
    init(&mut ctx, &xkey, &xiv, impl_kind);
    seek(&mut ctx, 1);
    xor_bytes_inplace(&mut ctx, &mut in_place);
    assert!(
        in_place == xciphertext,
        "chacha20/{:?}: in-place XChaCha20 mismatch",
        impl_kind
    );

    // Incrementally read 1, 2, 3, ..., 2048 bytes of keystream, and compare the SHA-512/256 digest with a known value.
    let mut tmp = vec![0u8; 2048];
    let zero_key = [0u8; KEY_SIZE];
    let zero_iv = [0u8; IV_SIZE];
    init(&mut ctx, &zero_key, &zero_iv, impl_kind);
    let mut h = Sha512_256::new();
    let mut i = 1usize;
    while i <= 2048 {
        keystream_bytes(&mut ctx, &mut tmp[0..i]);
        h.update(&tmp[0..i]);
        i += 1;
    }
    let digest = h.finalize();
    let digest_str = encode_hex(&digest);
    let expected = "cfd6e949225b854fe04946491e6935ff05ff983d1554bc885bca0ec8082dd5b8";
    assert!(
        digest_str == expected,
        "chacha20/{:?}: Expected {} for keystream digest, but got {} instead",
        impl_kind,
        expected,
        digest_str
    );
    return;
}

fn test_chacha20_final_block(impl_kind: Implementation) {
    // RFC 8439 allows the block with the counter 2^32 - 1. Expected values are for the all-zero key and IV, at the counters 2^32 - 2 and 2^32 - 1.
    const PENULTIMATE_BLOCK_STR: &str = "032cc123482c31711f94c941af5ab1f4155784332ed5348fe79aec5ead4c06c3f13c280d8cc49925e4a6a5922ec80e13a4cdfa840c70a1427a3cb699166991a5";
    const FINAL_BLOCK_STR: &str = "ace4cd09e294d1912d4ad205d06f95d9c2f2bfcf453e8753f128765b62215f4d92c74f2f626c6a640c0b1284d839ec81f1696281dafc3e684593937023b58b1d";

    let key = [0u8; KEY_SIZE];
    let iv = [0u8; IV_SIZE];
    let xiv = [0u8; XIV_SIZE];
    let mut block_0 = [0u8; 64];
    let mut blocks = [0u8; 128];
    let mut other_blocks = [0u8; 128];

    let mut ctx = Context::default();
    init(&mut ctx, &key, &iv, impl_kind);
    keystream_bytes(&mut ctx, &mut block_0);
    let block_0_str = encode_hex(&block_0);

    seek(&mut ctx, 0xffff_ffff);
    keystream_bytes(&mut ctx, &mut blocks[0..64]);
    let blocks_str = encode_hex(&blocks[0..64]);
    assert!(
        blocks_str == FINAL_BLOCK_STR,
        "chacha20/{:?}: Expected {} for the final block, but got {} instead",
        impl_kind,
        FINAL_BLOCK_STR,
        blocks_str
    );

    seek(&mut ctx, 0xffff_fffe);
    keystream_bytes(&mut ctx, &mut blocks);
    let blocks_str = encode_hex(&blocks);
    assert!(
        blocks_str == format!("{}{}", PENULTIMATE_BLOCK_STR, FINAL_BLOCK_STR),
        "chacha20/{:?}: Expected {} for the last two blocks, but got {} instead",
        impl_kind,
        format!("{}{}", PENULTIMATE_BLOCK_STR, FINAL_BLOCK_STR),
        blocks_str
    );

    // The same, with the final block taken from the buffered keystream.
    let mut zi = 0usize;
    while zi < blocks.len() {
        blocks[zi] = 0;
        zi += 1;
    }
    seek(&mut ctx, 0xffff_fffe);
    keystream_bytes(&mut ctx, &mut blocks[0..100]);
    keystream_bytes(&mut ctx, &mut blocks[100..128]);
    let blocks_str = encode_hex(&blocks);
    assert!(
        blocks_str == format!("{}{}", PENULTIMATE_BLOCK_STR, FINAL_BLOCK_STR),
        "chacha20/{:?}: Expected {} for the last two blocks (buffered), but got {} instead",
        impl_kind,
        format!("{}{}", PENULTIMATE_BLOCK_STR, FINAL_BLOCK_STR),
        blocks_str
    );

    // After the final block, seeking back must give the keystream of the same IV.
    seek(&mut ctx, 0);
    keystream_bytes(&mut ctx, &mut blocks[0..64]);
    let blocks_str = encode_hex(&blocks[0..64]);
    assert!(
        blocks_str == block_0_str,
        "chacha20/{:?}: Expected {} for block 0 after the final block, but got {} instead",
        impl_kind,
        block_0_str,
        blocks_str
    );

    // XChaCha20 has a 64-bit counter. The last two blocks in one call must match the last two blocks taken one at a time.
    init(&mut ctx, &key, &xiv, impl_kind);
    keystream_bytes(&mut ctx, &mut block_0);
    let block_0_str = encode_hex(&block_0);

    seek(&mut ctx, u64::MAX - 1);
    keystream_bytes(&mut ctx, &mut other_blocks[0..64]);
    seek(&mut ctx, u64::MAX);
    keystream_bytes(&mut ctx, &mut other_blocks[64..128]);
    let other_blocks_str = encode_hex(&other_blocks);

    seek(&mut ctx, u64::MAX - 1);
    keystream_bytes(&mut ctx, &mut blocks);
    let blocks_str = encode_hex(&blocks);
    assert!(
        blocks_str == other_blocks_str,
        "xchacha20/{:?}: Expected {} for the last two blocks, but got {} instead",
        impl_kind,
        other_blocks_str,
        blocks_str
    );

    seek(&mut ctx, 0);
    keystream_bytes(&mut ctx, &mut blocks[0..64]);
    let blocks_str = encode_hex(&blocks[0..64]);
    assert!(
        blocks_str == block_0_str,
        "xchacha20/{:?}: Expected {} for block 0 after the final block, but got {} instead",
        impl_kind,
        block_0_str,
        blocks_str
    );
    return;
}

const ERR_CHACHA20_EXHAUSTED: &str =
    "crypto/chacha20: maximum (X)ChaCha20 keystream per IV reached";

#[test]
#[should_panic(expected = "crypto/chacha20: maximum (X)ChaCha20 keystream per IV reached")]
fn test_chacha20_refuse_after_final_block() {
    assert!(
        ERR_CHACHA20_EXHAUSTED == "crypto/chacha20: maximum (X)ChaCha20 keystream per IV reached",
        "error message fixture mismatch"
    );
    let key = [0u8; KEY_SIZE];
    let iv = [0u8; IV_SIZE];
    let mut block = [0u8; 64];
    let mut ctx = Context::default();
    init(&mut ctx, &key, &iv, Implementation::Portable);
    seek(&mut ctx, 0xffff_ffff);
    keystream_bytes(&mut ctx, &mut block);
    keystream_bytes(&mut ctx, &mut block[0..1]);
    return;
}

#[test]
#[should_panic(expected = "crypto/chacha20: maximum (X)ChaCha20 keystream per IV reached")]
fn test_chacha20_refuse_past_final_block() {
    let key = [0u8; KEY_SIZE];
    let iv = [0u8; IV_SIZE];
    let mut blocks = [0u8; 192];
    let mut ctx = Context::default();
    init(&mut ctx, &key, &iv, Implementation::Portable);
    seek(&mut ctx, 0xffff_fffe);
    keystream_bytes(&mut ctx, &mut blocks);
    return;
}

#[test]
#[should_panic(expected = "crypto/chacha20: maximum (X)ChaCha20 keystream per IV reached")]
fn test_xchacha20_refuse_after_final_block() {
    let key = [0u8; KEY_SIZE];
    let iv = [0u8; XIV_SIZE];
    let mut block = [0u8; 64];
    let mut ctx = Context::default();
    init(&mut ctx, &key, &iv, Implementation::Portable);
    seek(&mut ctx, u64::MAX);
    keystream_bytes(&mut ctx, &mut block);
    keystream_bytes(&mut ctx, &mut block[0..1]);
    return;
}

#[test]
#[should_panic(expected = "crypto/chacha20: maximum (X)ChaCha20 keystream per IV reached")]
fn test_xchacha20_refuse_past_final_block() {
    let key = [0u8; KEY_SIZE];
    let iv = [0u8; XIV_SIZE];
    let mut blocks = [0u8; 192];
    let mut ctx = Context::default();
    init(&mut ctx, &key, &iv, Implementation::Portable);
    seek(&mut ctx, u64::MAX - 1);
    keystream_bytes(&mut ctx, &mut blocks);
    return;
}

// Local SHA-512/256 used only to check the incremental keystream digest.
const SHA512_K: [u64; 80] = [
    0x428a2f98d728ae22,
    0x7137449123ef65cd,
    0xb5c0fbcfec4d3b2f,
    0xe9b5dba58189dbbc,
    0x3956c25bf348b538,
    0x59f111f1b605d019,
    0x923f82a4af194f9b,
    0xab1c5ed5da6d8118,
    0xd807aa98a3030242,
    0x12835b0145706fbe,
    0x243185be4ee4b28c,
    0x550c7dc3d5ffb4e2,
    0x72be5d74f27b896f,
    0x80deb1fe3b1696b1,
    0x9bdc06a725c71235,
    0xc19bf174cf692694,
    0xe49b69c19ef14ad2,
    0xefbe4786384f25e3,
    0x0fc19dc68b8cd5b5,
    0x240ca1cc77ac9c65,
    0x2de92c6f592b0275,
    0x4a7484aa6ea6e483,
    0x5cb0a9dcbd41fbd4,
    0x76f988da831153b5,
    0x983e5152ee66dfab,
    0xa831c66d2db43210,
    0xb00327c898fb213f,
    0xbf597fc7beef0ee4,
    0xc6e00bf33da88fc2,
    0xd5a79147930aa725,
    0x06ca6351e003826f,
    0x142929670a0e6e70,
    0x27b70a8546d22ffc,
    0x2e1b21385c26c926,
    0x4d2c6dfc5ac42aed,
    0x53380d139d95b3df,
    0x650a73548baf63de,
    0x766a0abb3c77b2a8,
    0x81c2c92e47edaee6,
    0x92722c851482353b,
    0xa2bfe8a14cf10364,
    0xa81a664bbc423001,
    0xc24b8b70d0f89791,
    0xc76c51a30654be30,
    0xd192e819d6ef5218,
    0xd69906245565a910,
    0xf40e35855771202a,
    0x106aa07032bbd1b8,
    0x19a4c116b8d2d0c8,
    0x1e376c085141ab53,
    0x2748774cdf8eeb99,
    0x34b0bcb5e19b48a8,
    0x391c0cb3c5c95a63,
    0x4ed8aa4ae3418acb,
    0x5b9cca4f7763e373,
    0x682e6ff3d6b2b8a3,
    0x748f82ee5defb2fc,
    0x78a5636f43172f60,
    0x84c87814a1f0ab72,
    0x8cc702081a6439ec,
    0x90befffa23631e28,
    0xa4506cebde82bde9,
    0xbef9a3f7b2c67915,
    0xc67178f2e372532b,
    0xca273eceea26619c,
    0xd186b8c721c0c207,
    0xeada7dd6cde0eb1e,
    0xf57d4f7fee6ed178,
    0x06f067aa72176fba,
    0x0a637dc5a2c898a6,
    0x113f9804bef90dae,
    0x1b710b35131c471b,
    0x28db77f523047d84,
    0x32caab7b40c72493,
    0x3c9ebe0a15c9bebc,
    0x431d67c49c100d4c,
    0x4cc5d4becb3e42b6,
    0x597f299cfc657e2a,
    0x5fcb6fab3ad6faec,
    0x6c44198c4a475817,
];

struct Sha512_256 {
    state: [u64; 8],
    buffer: [u8; 128],
    buffer_len: usize,
    total_len: u64,
}

impl Sha512_256 {
    fn new() -> Sha512_256 {
        return Sha512_256 {
            state: [
                0x22312194fc2bf72c,
                0x9f555fa3c84c64c2,
                0x2393b86b6f53b151,
                0x963877195940eabd,
                0x96283ee2a88effe3,
                0xbe5e1e2553863992,
                0x2b0199fc2c85b8aa,
                0x0eb72ddc81c52ca2,
            ],
            buffer: [0u8; 128],
            buffer_len: 0,
            total_len: 0,
        };
    }

    fn update(&mut self, data: &[u8]) {
        self.total_len += data.len() as u64;
        let mut off = 0usize;
        while off < data.len() {
            let take = if 128 - self.buffer_len < data.len() - off {
                128 - self.buffer_len
            } else {
                data.len() - off
            };
            self.buffer[self.buffer_len..self.buffer_len + take]
                .copy_from_slice(&data[off..off + take]);
            self.buffer_len += take;
            off += take;
            if self.buffer_len == 128 {
                sha512_compress(&mut self.state, &self.buffer);
                self.buffer_len = 0;
            }
        }
        return;
    }

    fn finalize(&mut self) -> [u8; 32] {
        let bit_len = self.total_len * 8;
        self.buffer[self.buffer_len] = 0x80;
        self.buffer_len += 1;
        if self.buffer_len > 112 {
            while self.buffer_len < 128 {
                self.buffer[self.buffer_len] = 0;
                self.buffer_len += 1;
            }
            sha512_compress(&mut self.state, &self.buffer);
            self.buffer_len = 0;
        }
        while self.buffer_len < 120 {
            self.buffer[self.buffer_len] = 0;
            self.buffer_len += 1;
        }
        let mut i = 0usize;
        while i < 8 {
            self.buffer[120 + i] = ((bit_len >> (56 - i * 8)) & 0xff) as u8;
            i += 1;
        }
        sha512_compress(&mut self.state, &self.buffer);

        let mut out = [0u8; 32];
        i = 0;
        while i < 4 {
            let v = self.state[i];
            let mut j = 0usize;
            while j < 8 {
                out[i * 8 + j] = ((v >> (56 - j * 8)) & 0xff) as u8;
                j += 1;
            }
            i += 1;
        }
        return out;
    }
}

fn rotr64(v: u64, n: u32) -> u64 {
    return (v >> n) | (v << (64 - n));
}

fn sha512_compress(state: &mut [u64; 8], block: &[u8; 128]) {
    let mut w = [0u64; 80];
    let mut i = 0usize;
    while i < 16 {
        let mut v = 0u64;
        let mut j = 0usize;
        while j < 8 {
            v = (v << 8) | (block[i * 8 + j] as u64);
            j += 1;
        }
        w[i] = v;
        i += 1;
    }
    i = 16;
    while i < 80 {
        let s0 = rotr64(w[i - 15], 1) ^ rotr64(w[i - 15], 8) ^ (w[i - 15] >> 7);
        let s1 = rotr64(w[i - 2], 19) ^ rotr64(w[i - 2], 61) ^ (w[i - 2] >> 6);
        w[i] = w[i - 16]
            .wrapping_add(s0)
            .wrapping_add(w[i - 7])
            .wrapping_add(s1);
        i += 1;
    }
    let mut a = state[0];
    let mut b = state[1];
    let mut c = state[2];
    let mut d = state[3];
    let mut e = state[4];
    let mut f = state[5];
    let mut g = state[6];
    let mut h = state[7];
    i = 0;
    while i < 80 {
        let s1 = rotr64(e, 14) ^ rotr64(e, 18) ^ rotr64(e, 41);
        let ch = (e & f) ^ ((!e) & g);
        let temp1 = h
            .wrapping_add(s1)
            .wrapping_add(ch)
            .wrapping_add(SHA512_K[i])
            .wrapping_add(w[i]);
        let s0 = rotr64(a, 28) ^ rotr64(a, 34) ^ rotr64(a, 39);
        let maj = (a & b) ^ (a & c) ^ (b & c);
        let temp2 = s0.wrapping_add(maj);
        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(temp1);
        d = c;
        c = b;
        b = a;
        a = temp1.wrapping_add(temp2);
        i += 1;
    }
    state[0] = state[0].wrapping_add(a);
    state[1] = state[1].wrapping_add(b);
    state[2] = state[2].wrapping_add(c);
    state[3] = state[3].wrapping_add(d);
    state[4] = state[4].wrapping_add(e);
    state[5] = state[5].wrapping_add(f);
    state[6] = state[6].wrapping_add(g);
    state[7] = state[7].wrapping_add(h);
    return;
}
