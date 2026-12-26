//! Only the SHA-512 context used by Ed25519 is included here.
#![allow(dead_code)]

/// The SHA-512 digest size in bytes.
pub const DIGEST_SIZE_512: usize = 64;
/// The SHA-512 block size in bytes.
pub const BLOCK_SIZE_512: usize = 128;

/// A SHA-512 hashing context.
#[derive(Clone, Copy)]
pub struct Context_512 {
    block: [u8; BLOCK_SIZE_512],
    h: [u64; 8],
    bitlength: u64,
    length: u64,
    md_bits: i32,
    is_initialized: bool,
}

/// Return a zeroed, uninitialized context.
pub fn new_context_512() -> Context_512 {
    return Context_512 {
        block: [0u8; BLOCK_SIZE_512],
        h: [0u64; 8],
        bitlength: 0,
        length: 0,
        md_bits: 0,
        is_initialized: false,
    };
}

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

fn load_u64_be(data: &[u8], off: usize) -> u64 {
    let mut v: u64 = 0;
    let mut i: usize = 0;
    while i < 8 {
        v = (v << 8) | (data[off + i] as u64);
        i += 1;
    }
    return v;
}

fn store_u64_be(out: &mut [u8], off: usize, v: u64) {
    let mut i: usize = 0;
    while i < 8 {
        out[off + i] = ((v >> (56 - i * 8)) & 0xff) as u8;
        i += 1;
    }
    return;
}

fn sha512_ch(x: u64, y: u64, z: u64) -> u64 {
    return (x & y) ^ ((!x) & z);
}

fn sha512_maj(x: u64, y: u64, z: u64) -> u64 {
    return (x & y) ^ (x & z) ^ (y & z);
}

fn sha512_f1(x: u64) -> u64 {
    return x.rotate_left(36) ^ x.rotate_left(30) ^ x.rotate_left(25);
}

fn sha512_f2(x: u64) -> u64 {
    return x.rotate_left(50) ^ x.rotate_left(46) ^ x.rotate_left(23);
}

fn sha512_f3(x: u64) -> u64 {
    return x.rotate_left(63) ^ x.rotate_left(56) ^ (x >> 7);
}

fn sha512_f4(x: u64) -> u64 {
    return x.rotate_left(45) ^ x.rotate_left(3) ^ (x >> 6);
}

fn sha512_transf(ctx: &mut Context_512, data: &[u8]) {
    let mut off: usize = 0;
    while off + BLOCK_SIZE_512 <= data.len() {
        let mut w: [u64; 80] = [0u64; 80];
        let mut i: usize = 0;
        while i < 16 {
            w[i] = load_u64_be(data, off + i * 8);
            i += 1;
        }
        i = 16;
        while i < 80 {
            w[i] = sha512_f4(w[i - 2])
                .wrapping_add(w[i - 7])
                .wrapping_add(sha512_f3(w[i - 15]))
                .wrapping_add(w[i - 16]);
            i += 1;
        }

        let mut wv: [u64; 8] = ctx.h;
        i = 0;
        while i < 80 {
            let t1: u64 = wv[7]
                .wrapping_add(sha512_f2(wv[4]))
                .wrapping_add(sha512_ch(wv[4], wv[5], wv[6]))
                .wrapping_add(SHA512_K[i])
                .wrapping_add(w[i]);
            let t2: u64 = sha512_f1(wv[0]).wrapping_add(sha512_maj(wv[0], wv[1], wv[2]));
            wv[7] = wv[6];
            wv[6] = wv[5];
            wv[5] = wv[4];
            wv[4] = wv[3].wrapping_add(t1);
            wv[3] = wv[2];
            wv[2] = wv[1];
            wv[1] = wv[0];
            wv[0] = t1.wrapping_add(t2);
            i += 1;
        }

        i = 0;
        while i < 8 {
            ctx.h[i] = ctx.h[i].wrapping_add(wv[i]);
            i += 1;
        }
        off += BLOCK_SIZE_512;
    }
    return;
}

/// Initialize a context as SHA-512.
pub fn init_512(ctx: &mut Context_512) {
    ctx.md_bits = 512;
    ctx.h[0] = 0x6a09e667f3bcc908;
    ctx.h[1] = 0xbb67ae8584caa73b;
    ctx.h[2] = 0x3c6ef372fe94f82b;
    ctx.h[3] = 0xa54ff53a5f1d36f1;
    ctx.h[4] = 0x510e527fade682d1;
    ctx.h[5] = 0x9b05688c2b3e6c1f;
    ctx.h[6] = 0x1f83d9abfb41bd6b;
    ctx.h[7] = 0x5be0cd19137e2179;
    ctx.length = 0;
    ctx.bitlength = 0;
    ctx.is_initialized = true;
    return;
}

/// Absorb more bytes into the context.
pub fn update(ctx: &mut Context_512, data: &[u8]) {
    assert!(ctx.is_initialized, "crypto/sha2: uninitialized context");
    ctx.length = ctx.length.wrapping_add(data.len() as u64);

    let mut pos: usize = 0;
    if ctx.bitlength > 0 {
        let mut n: usize = 0;
        let need: usize = BLOCK_SIZE_512 - ctx.bitlength as usize;
        while n < need && pos < data.len() {
            let idx: usize = ctx.bitlength as usize + n;
            ctx.block[idx] = data[pos];
            pos += 1;
            n += 1;
        }
        ctx.bitlength += n as u64;
        if ctx.bitlength == BLOCK_SIZE_512 as u64 {
            let block_copy: [u8; BLOCK_SIZE_512] = ctx.block;
            sha512_transf(ctx, &block_copy);
            ctx.bitlength = 0;
        }
    }
    if data.len() - pos >= BLOCK_SIZE_512 {
        let n: usize = (data.len() - pos) & !(BLOCK_SIZE_512 - 1);
        let slice: &[u8] = &data[pos..pos + n];
        sha512_transf(ctx, slice);
        pos += n;
    }
    if pos < data.len() {
        let mut n: usize = 0;
        while pos + n < data.len() {
            ctx.block[n] = data[pos + n];
            n += 1;
        }
        ctx.bitlength = n as u64;
    }
    return;
}

/// Finalize the context, write the 64-byte digest, and reset the context.
pub fn finalize(ctx: &mut Context_512, hash: &mut [u8]) {
    assert!(ctx.is_initialized, "crypto/sha2: uninitialized context");
    assert!(
        hash.len() * 8 >= ctx.md_bits as usize,
        "crypto/sha2: invalid destination digest size"
    );

    let length: u64 = ctx.length;
    let mut raw_pad: [u8; BLOCK_SIZE_512] = [0u8; BLOCK_SIZE_512];
    raw_pad[0] = 0x80;
    let pad_len: usize = BLOCK_SIZE_512 - 16;

    let rem: usize = (length % BLOCK_SIZE_512 as u64) as usize;
    if rem < pad_len {
        let n: usize = pad_len - rem;
        let pad_slice: [u8; BLOCK_SIZE_512] = raw_pad;
        update(ctx, &pad_slice[0..n]);
    } else {
        let n: usize = BLOCK_SIZE_512 + pad_len - rem;
        let pad_slice: [u8; BLOCK_SIZE_512] = raw_pad;
        update(ctx, &pad_slice[0..n]);
    }

    let bits: u128 = (length as u128) * 8u128;
    let length_hi: u64 = (bits >> 64) as u64;
    let length_lo: u64 = bits as u64;
    store_u64_be(&mut raw_pad, 0, length_hi);
    store_u64_be(&mut raw_pad, 8, length_lo);
    let len_slice: [u8; 16] = [
        raw_pad[0],
        raw_pad[1],
        raw_pad[2],
        raw_pad[3],
        raw_pad[4],
        raw_pad[5],
        raw_pad[6],
        raw_pad[7],
        raw_pad[8],
        raw_pad[9],
        raw_pad[10],
        raw_pad[11],
        raw_pad[12],
        raw_pad[13],
        raw_pad[14],
        raw_pad[15],
    ];
    update(ctx, &len_slice);
    assert!(ctx.bitlength == 0, "crypto/sha2: internal padding bug");

    let words: usize = (ctx.md_bits as usize) / 64;
    let mut i: usize = 0;
    while i < words {
        store_u64_be(hash, i * 8, ctx.h[i]);
        i += 1;
    }
    *ctx = new_context_512();
    return;
}
