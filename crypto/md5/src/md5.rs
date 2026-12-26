//!

/// DIGEST_SIZE is the MD5 digest size in bytes.
pub const DIGEST_SIZE: usize = 16;

/// BLOCK_SIZE is the MD5 block size in bytes.
pub const BLOCK_SIZE: usize = 64;

/// Context is an MD5 instance.
#[derive(Clone, Copy)]
pub struct Context {
    /// data holds the bytes of the current, partially filled input block.
    pub data: [u8; BLOCK_SIZE],
    /// state is the running chaining value (A, B, C, D).
    pub state: [u32; 4],
    /// bitlen is the number of message bits already compressed plus the final partial block length when finalizing.
    pub bitlen: u64,
    /// datalen is the number of valid bytes currently in `data`.
    pub datalen: u32,
    /// is_initialized reports whether `init` has been called and `reset` has not cleared the context since.
    pub is_initialized: bool,
}

impl Default for Context {
    fn default() -> Context {
        return Context {
            data: [0u8; BLOCK_SIZE],
            state: [0u32; 4],
            bitlen: 0,
            datalen: 0,
            is_initialized: false,
        };
    }
}

/// init initializes a Context.
pub fn init(ctx: &mut Context) {
    ctx.state[0] = 0x67452301;
    ctx.state[1] = 0xefcdab89;
    ctx.state[2] = 0x98badcfe;
    ctx.state[3] = 0x10325476;

    ctx.bitlen = 0;
    ctx.datalen = 0;

    ctx.is_initialized = true;
    return;
}

/// update adds more data to the Context.
pub fn update(ctx: &mut Context, data: &[u8]) {
    assert!(ctx.is_initialized, "crypto/md5: context is not initialized");

    let mut i: usize = 0;
    while i < data.len() {
        ctx.data[ctx.datalen as usize] = data[i];
        ctx.datalen += 1;
        if ctx.datalen == BLOCK_SIZE as u32 {
            let block = ctx.data;
            transform(ctx, &block);
            ctx.bitlen = ctx.bitlen.wrapping_add(512);
            ctx.datalen = 0;
        }
        i += 1;
    }
    return;
}

/// r#final finalizes the Context, writes the digest to `hash`, and calls `reset` on the Context.
/// It behaves like `finalize_clone` set to false; use `final_with_clone` for the rolling-digest variant.
pub fn r#final(ctx: &mut Context, hash: &mut [u8]) {
    final_with_clone(ctx, hash, false);
    return;
}

/// final_with_clone finalizes the Context, writes the digest to `hash`, and resets the Context.
pub fn final_with_clone(ctx: &mut Context, hash: &mut [u8], finalize_clone: bool) {
    assert!(ctx.is_initialized, "crypto/md5: context is not initialized");
    assert!(
        hash.len() >= DIGEST_SIZE,
        "crypto/md5: invalid destination digest size"
    );

    if finalize_clone {
        let mut tmp = Context::default();
        clone(&mut tmp, ctx);
        final_impl(&mut tmp, hash);
    } else {
        final_impl(ctx, hash);
    }
    return;
}

/// clone clones the Context `other` into `ctx`.
pub fn clone(ctx: &mut Context, other: &Context) {
    *ctx = *other;
    return;
}

/// reset sanitizes the Context. The Context must be re-initialized to be used again.
pub fn reset(ctx: &mut Context) {
    if !ctx.is_initialized {
        return;
    }

    *ctx = Context::default();
    return;
}

fn final_impl(ctx: &mut Context, hash: &mut [u8]) {
    let mut i: usize = ctx.datalen as usize;

    if ctx.datalen < 56 {
        ctx.data[i] = 0x80;
        i += 1;
        while i < 56 {
            ctx.data[i] = 0x00;
            i += 1;
        }
    } else {
        ctx.data[i] = 0x80;
        i += 1;
        while i < BLOCK_SIZE {
            ctx.data[i] = 0x00;
            i += 1;
        }
        let block = ctx.data;
        transform(ctx, &block);
        let mut j: usize = 0;
        while j < 56 {
            ctx.data[j] = 0x00;
            j += 1;
        }
    }

    ctx.bitlen = ctx
        .bitlen
        .wrapping_add((ctx.datalen as u64).wrapping_mul(8));
    // endian.unchecked_put_u64le(ctx.data[56:], ctx.bitlen)
    let len_bytes = ctx.bitlen.to_le_bytes();
    let mut j: usize = 0;
    while j < 8 {
        ctx.data[56 + j] = len_bytes[j];
        j += 1;
    }
    let block = ctx.data;
    transform(ctx, &block);

    let mut word: usize = 0;
    while word < DIGEST_SIZE / 4 {
        // endian.unchecked_put_u32le(hash[i * 4:], ctx.state[i])
        let bytes = ctx.state[word].to_le_bytes();
        let off = word * 4;
        hash[off] = bytes[0];
        hash[off + 1] = bytes[1];
        hash[off + 2] = bytes[2];
        hash[off + 3] = bytes[3];
        word += 1;
    }

    reset(ctx);
    return;
}

// All additions wrap modulo 2^32.
fn ff(a: u32, b: u32, c: u32, d: u32, m: u32, s: u32, t: u32) -> u32 {
    let inner = (b & c) | ((!b) & d);
    let sum = a.wrapping_add(inner).wrapping_add(m).wrapping_add(t);
    return b.wrapping_add(sum.rotate_left(s));
}

fn gg(a: u32, b: u32, c: u32, d: u32, m: u32, s: u32, t: u32) -> u32 {
    let inner = (b & d) | (c & (!d));
    let sum = a.wrapping_add(inner).wrapping_add(m).wrapping_add(t);
    return b.wrapping_add(sum.rotate_left(s));
}

fn hh(a: u32, b: u32, c: u32, d: u32, m: u32, s: u32, t: u32) -> u32 {
    let inner = b ^ c ^ d;
    let sum = a.wrapping_add(inner).wrapping_add(m).wrapping_add(t);
    return b.wrapping_add(sum.rotate_left(s));
}

fn ii(a: u32, b: u32, c: u32, d: u32, m: u32, s: u32, t: u32) -> u32 {
    let inner = c ^ (b | (!d));
    let sum = a.wrapping_add(inner).wrapping_add(m).wrapping_add(t);
    return b.wrapping_add(sum.rotate_left(s));
}

fn transform(ctx: &mut Context, data: &[u8]) {
    let mut m = [0u32; DIGEST_SIZE];
    let mut i: usize = 0;
    while i < DIGEST_SIZE {
        let off = i * 4;
        m[i] = u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]]);
        i += 1;
    }

    let mut a = ctx.state[0];
    let mut b = ctx.state[1];
    let mut c = ctx.state[2];
    let mut d = ctx.state[3];

    a = ff(a, b, c, d, m[0], 7, 0xd76aa478);
    d = ff(d, a, b, c, m[1], 12, 0xe8c7b756);
    c = ff(c, d, a, b, m[2], 17, 0x242070db);
    b = ff(b, c, d, a, m[3], 22, 0xc1bdceee);
    a = ff(a, b, c, d, m[4], 7, 0xf57c0faf);
    d = ff(d, a, b, c, m[5], 12, 0x4787c62a);
    c = ff(c, d, a, b, m[6], 17, 0xa8304613);
    b = ff(b, c, d, a, m[7], 22, 0xfd469501);
    a = ff(a, b, c, d, m[8], 7, 0x698098d8);
    d = ff(d, a, b, c, m[9], 12, 0x8b44f7af);
    c = ff(c, d, a, b, m[10], 17, 0xffff5bb1);
    b = ff(b, c, d, a, m[11], 22, 0x895cd7be);
    a = ff(a, b, c, d, m[12], 7, 0x6b901122);
    d = ff(d, a, b, c, m[13], 12, 0xfd987193);
    c = ff(c, d, a, b, m[14], 17, 0xa679438e);
    b = ff(b, c, d, a, m[15], 22, 0x49b40821);

    a = gg(a, b, c, d, m[1], 5, 0xf61e2562);
    d = gg(d, a, b, c, m[6], 9, 0xc040b340);
    c = gg(c, d, a, b, m[11], 14, 0x265e5a51);
    b = gg(b, c, d, a, m[0], 20, 0xe9b6c7aa);
    a = gg(a, b, c, d, m[5], 5, 0xd62f105d);
    d = gg(d, a, b, c, m[10], 9, 0x02441453);
    c = gg(c, d, a, b, m[15], 14, 0xd8a1e681);
    b = gg(b, c, d, a, m[4], 20, 0xe7d3fbc8);
    a = gg(a, b, c, d, m[9], 5, 0x21e1cde6);
    d = gg(d, a, b, c, m[14], 9, 0xc33707d6);
    c = gg(c, d, a, b, m[3], 14, 0xf4d50d87);
    b = gg(b, c, d, a, m[8], 20, 0x455a14ed);
    a = gg(a, b, c, d, m[13], 5, 0xa9e3e905);
    d = gg(d, a, b, c, m[2], 9, 0xfcefa3f8);
    c = gg(c, d, a, b, m[7], 14, 0x676f02d9);
    b = gg(b, c, d, a, m[12], 20, 0x8d2a4c8a);

    a = hh(a, b, c, d, m[5], 4, 0xfffa3942);
    d = hh(d, a, b, c, m[8], 11, 0x8771f681);
    c = hh(c, d, a, b, m[11], 16, 0x6d9d6122);
    b = hh(b, c, d, a, m[14], 23, 0xfde5380c);
    a = hh(a, b, c, d, m[1], 4, 0xa4beea44);
    d = hh(d, a, b, c, m[4], 11, 0x4bdecfa9);
    c = hh(c, d, a, b, m[7], 16, 0xf6bb4b60);
    b = hh(b, c, d, a, m[10], 23, 0xbebfbc70);
    a = hh(a, b, c, d, m[13], 4, 0x289b7ec6);
    d = hh(d, a, b, c, m[0], 11, 0xeaa127fa);
    c = hh(c, d, a, b, m[3], 16, 0xd4ef3085);
    b = hh(b, c, d, a, m[6], 23, 0x04881d05);
    a = hh(a, b, c, d, m[9], 4, 0xd9d4d039);
    d = hh(d, a, b, c, m[12], 11, 0xe6db99e5);
    c = hh(c, d, a, b, m[15], 16, 0x1fa27cf8);
    b = hh(b, c, d, a, m[2], 23, 0xc4ac5665);

    a = ii(a, b, c, d, m[0], 6, 0xf4292244);
    d = ii(d, a, b, c, m[7], 10, 0x432aff97);
    c = ii(c, d, a, b, m[14], 15, 0xab9423a7);
    b = ii(b, c, d, a, m[5], 21, 0xfc93a039);
    a = ii(a, b, c, d, m[12], 6, 0x655b59c3);
    d = ii(d, a, b, c, m[3], 10, 0x8f0ccc92);
    c = ii(c, d, a, b, m[10], 15, 0xffeff47d);
    b = ii(b, c, d, a, m[1], 21, 0x85845dd1);
    a = ii(a, b, c, d, m[8], 6, 0x6fa87e4f);
    d = ii(d, a, b, c, m[15], 10, 0xfe2ce6e0);
    c = ii(c, d, a, b, m[6], 15, 0xa3014314);
    b = ii(b, c, d, a, m[13], 21, 0x4e0811a1);
    a = ii(a, b, c, d, m[4], 6, 0xf7537e82);
    d = ii(d, a, b, c, m[11], 10, 0xbd3af235);
    c = ii(c, d, a, b, m[2], 15, 0x2ad7d2bb);
    b = ii(b, c, d, a, m[9], 21, 0xeb86d391);

    ctx.state[0] = ctx.state[0].wrapping_add(a);
    ctx.state[1] = ctx.state[1].wrapping_add(b);
    ctx.state[2] = ctx.state[2].wrapping_add(c);
    ctx.state[3] = ctx.state[3].wrapping_add(d);
    return;
}
