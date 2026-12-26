// BLAKE2b is defined in RFC 7693 and <https://www.blake2.net/>.

pub(crate) const BLAKE2B_BLOCK_SIZE: usize = 128;
pub(crate) const BLAKE2B_SIZE: usize = 64;

const BLAKE2B_IV: [u64; 8] = [
    0x6a09e667f3bcc908,
    0xbb67ae8584caa73b,
    0x3c6ef372fe94f82b,
    0xa54ff53a5f1d36f1,
    0x510e527fade682d1,
    0x9b05688c2b3e6c1f,
    0x1f83d9abfb41bd6b,
    0x5be0cd19137e2179,
];

// SIGMA is the RFC 7693 message-word permutation for the 12 rounds of BLAKE2b (the last two rows repeat the first two).
const SIGMA: [[usize; 16]; 12] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
    [14, 10, 4, 8, 9, 15, 13, 6, 1, 12, 0, 2, 11, 7, 5, 3],
    [11, 8, 12, 0, 5, 2, 15, 13, 10, 14, 3, 6, 7, 1, 9, 4],
    [7, 9, 3, 1, 13, 12, 11, 14, 2, 6, 5, 10, 4, 0, 15, 8],
    [9, 0, 5, 7, 2, 4, 10, 15, 14, 1, 11, 12, 6, 8, 3, 13],
    [2, 12, 6, 10, 0, 11, 8, 3, 4, 13, 7, 5, 15, 14, 1, 9],
    [12, 5, 1, 15, 14, 13, 4, 10, 0, 7, 6, 3, 9, 2, 8, 11],
    [13, 11, 7, 14, 12, 1, 3, 9, 5, 0, 15, 4, 8, 6, 2, 10],
    [6, 15, 14, 9, 11, 3, 0, 8, 12, 2, 13, 7, 1, 4, 10, 5],
    [10, 2, 8, 4, 7, 6, 1, 5, 15, 11, 9, 14, 3, 12, 13, 0],
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
    [14, 10, 4, 8, 9, 15, 13, 6, 1, 12, 0, 2, 11, 7, 5, 3],
];

/// Blake2b_Context is a BLAKE2b instance.
#[derive(Clone, Copy, Debug)]
pub struct Blake2b_Context {
    /// h is the eight-word chaining state.
    pub h: [u64; 8],
    /// t is the 128-bit byte counter (low word, high word).
    pub t: [u64; 2],
    /// f is the finalization flag pair (`f[0]` always set at final, `f[1]` set for the last tree node).
    pub f: [u64; 2],
    /// x is the current input block buffer (also used as config scratch in init).
    pub x: [u8; BLAKE2B_BLOCK_SIZE],
    /// nx is the number of valid bytes currently buffered in x.
    pub nx: usize,
    /// size is the configured digest size in bytes.
    pub size: u8,
    /// is_last_node marks the final node of a BLAKE2 tree.
    pub is_last_node: bool,
    /// is_initialized is true between init and final/reset.
    pub is_initialized: bool,
}

impl Default for Blake2b_Context {
    fn default() -> Self {
        return Blake2b_Context {
            h: [0u64; 8],
            t: [0u64; 2],
            f: [0u64; 2],
            x: [0u8; BLAKE2B_BLOCK_SIZE],
            nx: 0,
            size: 0,
            is_last_node: false,
            is_initialized: false,
        };
    }
}

// read_u64_le reads a little-endian u64 at offset off.
fn read_u64_le(data: &[u8], off: usize) -> u64 {
    let mut v: u64 = 0;
    let mut i = 0;
    while i < 8 {
        v |= (data[off + i] as u64) << (i * 8);
        i += 1;
    }
    return v;
}

// put_u64_le writes a little-endian u64 at offset off.
fn put_u64_le(dst: &mut [u8], off: usize, v: u64) {
    let mut i = 0;
    while i < 8 {
        dst[off + i] = (v >> (i * 8)) as u8;
        i += 1;
    }
    return;
}

// init_core prepares a BLAKE2b context with the given digest size and optional key (empty for unkeyed hashing).
pub(crate) fn init_core(ctx: &mut Blake2b_Context, digest_size: usize, key: &[u8]) {
    assert!(
        digest_size <= BLAKE2B_SIZE,
        "crypto/blake2b: invalid digest size"
    );
    assert!(
        key.len() <= BLAKE2B_SIZE,
        "crypto/blake2b: invalid key size"
    );

    let mut fresh = Blake2b_Context::default();

    // Parameter block: digest length, key length, fanout=1, depth=1; salt, personalization and tree fields stay zero for the public config.
    let mut p = [0u8; BLAKE2B_BLOCK_SIZE];
    p[0] = digest_size as u8;
    p[1] = key.len() as u8;
    p[2] = 1;
    p[3] = 1;

    let mut i = 0;
    while i < 8 {
        fresh.h[i] = BLAKE2B_IV[i] ^ read_u64_le(&p, i * 8);
        i += 1;
    }
    fresh.size = digest_size as u8;
    fresh.is_last_node = false;

    if !key.is_empty() {
        let mut k = 0;
        while k < key.len() {
            fresh.x[k] = key[k];
            k += 1;
        }
        // A keyed BLAKE2 message starts with the key padded with zeros to a full block; x is already zero-filled so the whole block is ready.
        fresh.nx = BLAKE2B_BLOCK_SIZE;
    } else {
        fresh.nx = 0;
    }
    fresh.is_initialized = true;
    *ctx = fresh;
    return;
}

// update appends data to the BLAKE2b context.
pub(crate) fn update(ctx: &mut Blake2b_Context, data: &[u8]) {
    assert!(ctx.is_initialized);
    let mut p = data;

    let left = BLAKE2B_BLOCK_SIZE - ctx.nx;
    if p.len() > left {
        let mut i = 0;
        while i < left {
            ctx.x[ctx.nx + i] = p[i];
            i += 1;
        }
        p = &p[left..];
        let block = ctx.x;
        blocks(ctx, &block);
        ctx.nx = 0;
    }
    if p.len() > BLAKE2B_BLOCK_SIZE {
        let mut n = p.len() & !(BLAKE2B_BLOCK_SIZE - 1);
        if n == p.len() {
            n -= BLAKE2B_BLOCK_SIZE;
        }
        blocks(ctx, &p[..n]);
        p = &p[n..];
    }
    let n = if p.len() < BLAKE2B_BLOCK_SIZE - ctx.nx {
        p.len()
    } else {
        BLAKE2B_BLOCK_SIZE - ctx.nx
    };
    let mut i = 0;
    while i < n {
        ctx.x[ctx.nx + i] = p[i];
        i += 1;
    }
    ctx.nx += n;
    return;
}

// final_core pads and finalizes the context and writes digest_size bytes into hash.
pub(crate) fn final_core(ctx: &mut Blake2b_Context, hash: &mut [u8]) {
    let dec = (BLAKE2B_BLOCK_SIZE as u64).wrapping_sub(ctx.nx as u64);
    if ctx.t[0] < dec {
        ctx.t[1] = ctx.t[1].wrapping_sub(1);
    }
    ctx.t[0] = ctx.t[0].wrapping_sub(dec);

    ctx.f[0] = u64::MAX;
    if ctx.is_last_node {
        ctx.f[1] = u64::MAX;
    }

    let mut i = ctx.nx;
    while i < BLAKE2B_BLOCK_SIZE {
        ctx.x[i] = 0;
        i += 1;
    }
    let block = ctx.x;
    blocks(ctx, &block);

    let mut dst = [0u8; BLAKE2B_SIZE];
    i = 0;
    while i < BLAKE2B_SIZE / 8 {
        put_u64_le(&mut dst, i * 8, ctx.h[i]);
        i += 1;
    }
    let size = ctx.size as usize;
    let mut j = 0;
    while j < size {
        hash[j] = dst[j];
        j += 1;
    }
    return;
}

// reset_core clears an initialized context back to all zeros.
pub(crate) fn reset_core(ctx: &mut Blake2b_Context) {
    if !ctx.is_initialized {
        return;
    }
    *ctx = Blake2b_Context::default();
    return;
}

// g is the BLAKE2b mixing function G.
fn g(v: &mut [u64; 16], a: usize, b: usize, c: usize, d: usize, x: u64, y: u64) {
    v[a] = v[a].wrapping_add(v[b]).wrapping_add(x);
    v[d] = (v[d] ^ v[a]).rotate_right(32);
    v[c] = v[c].wrapping_add(v[d]);
    v[b] = (v[b] ^ v[c]).rotate_right(24);
    v[a] = v[a].wrapping_add(v[b]).wrapping_add(y);
    v[d] = (v[d] ^ v[a]).rotate_right(16);
    v[c] = v[c].wrapping_add(v[d]);
    v[b] = (v[b] ^ v[c]).rotate_right(63);
    return;
}

// blocks compresses every complete 128-byte block in p.
fn blocks(ctx: &mut Blake2b_Context, p: &[u8]) {
    let mut off = 0usize;
    while off + BLAKE2B_BLOCK_SIZE <= p.len() {
        ctx.t[0] = ctx.t[0].wrapping_add(BLAKE2B_BLOCK_SIZE as u64);
        if ctx.t[0] < BLAKE2B_BLOCK_SIZE as u64 {
            ctx.t[1] = ctx.t[1].wrapping_add(1);
        }

        let mut v = [0u64; 16];
        let mut i = 0;
        while i < 8 {
            v[i] = ctx.h[i];
            i += 1;
        }
        v[8] = BLAKE2B_IV[0];
        v[9] = BLAKE2B_IV[1];
        v[10] = BLAKE2B_IV[2];
        v[11] = BLAKE2B_IV[3];
        v[12] = BLAKE2B_IV[4] ^ ctx.t[0];
        v[13] = BLAKE2B_IV[5] ^ ctx.t[1];
        v[14] = BLAKE2B_IV[6] ^ ctx.f[0];
        v[15] = BLAKE2B_IV[7] ^ ctx.f[1];

        let mut m = [0u64; 16];
        i = 0;
        while i < 16 {
            m[i] = read_u64_le(p, off + i * 8);
            i += 1;
        }

        let mut round = 0;
        while round < 12 {
            let s = SIGMA[round];
            g(&mut v, 0, 4, 8, 12, m[s[0]], m[s[1]]);
            g(&mut v, 1, 5, 9, 13, m[s[2]], m[s[3]]);
            g(&mut v, 2, 6, 10, 14, m[s[4]], m[s[5]]);
            g(&mut v, 3, 7, 11, 15, m[s[6]], m[s[7]]);
            g(&mut v, 0, 5, 10, 15, m[s[8]], m[s[9]]);
            g(&mut v, 1, 6, 11, 12, m[s[10]], m[s[11]]);
            g(&mut v, 2, 7, 8, 13, m[s[12]], m[s[13]]);
            g(&mut v, 3, 4, 9, 14, m[s[14]], m[s[15]]);
            round += 1;
        }

        i = 0;
        while i < 8 {
            ctx.h[i] ^= v[i] ^ v[i + 8];
            i += 1;
        }
        off += BLAKE2B_BLOCK_SIZE;
    }
    return;
}
