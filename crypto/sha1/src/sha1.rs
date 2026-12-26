//!

/// DIGEST_SIZE is the SHA1 digest size in bytes.
pub const DIGEST_SIZE: usize = 20;

/// BLOCK_SIZE is the SHA1 block size in bytes.
pub const BLOCK_SIZE: usize = 64;

/// Context is a SHA1 instance.
#[derive(Clone, Copy)]
pub struct Context {
    /// data holds the bytes of the current, partially filled input block.
    pub data: [u8; BLOCK_SIZE],
    /// state is the running chaining value.
    pub state: [u32; 5],
    /// k holds the four round constants.
    pub k: [u32; 4],
    /// bitlen is the number of compressed message bits.
    pub bitlen: u64,
    /// datalen is the number of valid bytes currently in `data`.
    pub datalen: u32,
    ///
    pub is_hw_accelerated: bool,
    /// is_initialized reports whether `init` has been called and `reset` has not cleared the context since.
    pub is_initialized: bool,
}

impl Default for Context {
    fn default() -> Context {
        return Context {
            data: [0u8; BLOCK_SIZE],
            state: [0u32; 5],
            k: [0u32; 4],
            bitlen: 0,
            datalen: 0,
            is_hw_accelerated: false,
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
    ctx.state[4] = 0xc3d2e1f0;
    ctx.k[0] = 0x5a827999;
    ctx.k[1] = 0x6ed9eba1;
    ctx.k[2] = 0x8f1bbcdc;
    ctx.k[3] = 0xca62c1d6;

    ctx.datalen = 0;
    ctx.bitlen = 0;

    ctx.is_hw_accelerated = false;
    ctx.is_initialized = true;
    return;
}

/// update adds more data to the Context.
pub fn update(ctx: &mut Context, data: &[u8]) {
    assert!(
        ctx.is_initialized,
        "crypto/sha1: context is not initialized"
    );

    let mut rest = data;
    if ctx.datalen > 0 {
        let offset = ctx.datalen as usize;
        let space = BLOCK_SIZE - offset;
        let mut take = rest.len();
        if take > space {
            take = space;
        }
        let mut i: usize = 0;
        while i < take {
            ctx.data[offset + i] = rest[i];
            i += 1;
        }
        ctx.datalen += take as u32;
        rest = &rest[take..];
        if ctx.datalen == BLOCK_SIZE as u32 {
            let block = ctx.data;
            transform(ctx, &block);
            ctx.bitlen = ctx.bitlen.wrapping_add(512);
            ctx.datalen = 0;
        }
    }
    if rest.len() >= BLOCK_SIZE {
        let n = rest.len() & !(BLOCK_SIZE - 1);
        transform(ctx, &rest[..n]);
        ctx.bitlen = ctx.bitlen.wrapping_add((n as u64).wrapping_mul(8));
        rest = &rest[n..];
    }
    if !rest.is_empty() {
        let mut i: usize = 0;
        while i < rest.len() {
            ctx.data[i] = rest[i];
            i += 1;
        }
        ctx.datalen = rest.len() as u32;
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
    assert!(
        ctx.is_initialized,
        "crypto/sha1: context is not initialized"
    );
    assert!(
        hash.len() >= DIGEST_SIZE,
        "crypto/sha1: invalid destination digest size"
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
    // endian.unchecked_put_u64be(ctx.data[56:], ctx.bitlen)
    let len_bytes = ctx.bitlen.to_be_bytes();
    let mut j: usize = 0;
    while j < 8 {
        ctx.data[56 + j] = len_bytes[j];
        j += 1;
    }
    let block = ctx.data;
    transform(ctx, &block);

    let mut word: usize = 0;
    while word < DIGEST_SIZE / 4 {
        // endian.unchecked_put_u32be(hash[i * 4:], ctx.state[i])
        let bytes = ctx.state[word].to_be_bytes();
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

// transform compresses every 64-byte block in `data`.
fn transform(ctx: &mut Context, data: &[u8]) {
    let mut off: usize = 0;
    while off + BLOCK_SIZE <= data.len() {
        transform_block(ctx, &data[off..off + BLOCK_SIZE]);
        off += BLOCK_SIZE;
    }
    return;
}

// transform_block compresses one 64-byte SHA-1 block.
fn transform_block(ctx: &mut Context, data: &[u8]) {
    let mut m = [0u32; 80];
    let k = ctx.k;

    let mut i: usize = 0;
    while i < 16 {
        let off = i * 4;
        m[i] = u32::from_be_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]]);
        i += 1;
    }
    while i < 80 {
        m[i] = (m[i - 3] ^ m[i - 8] ^ m[i - 14] ^ m[i - 16]).rotate_left(1);
        i += 1;
    }

    let mut a = ctx.state[0];
    let mut b = ctx.state[1];
    let mut c = ctx.state[2];
    let mut d = ctx.state[3];
    let mut e = ctx.state[4];
    let mut t: u32;

    i = 0;
    while i < 20 {
        t = a
            .rotate_left(5)
            .wrapping_add((b & c) ^ ((!b) & d))
            .wrapping_add(e)
            .wrapping_add(k[0])
            .wrapping_add(m[i]);
        e = d;
        d = c;
        c = b.rotate_left(30);
        b = a;
        a = t;
        i += 1;
    }
    while i < 40 {
        t = a
            .rotate_left(5)
            .wrapping_add(b ^ c ^ d)
            .wrapping_add(e)
            .wrapping_add(k[1])
            .wrapping_add(m[i]);
        e = d;
        d = c;
        c = b.rotate_left(30);
        b = a;
        a = t;
        i += 1;
    }
    while i < 60 {
        t = a
            .rotate_left(5)
            .wrapping_add((b & c) ^ (b & d) ^ (c & d))
            .wrapping_add(e)
            .wrapping_add(k[2])
            .wrapping_add(m[i]);
        e = d;
        d = c;
        c = b.rotate_left(30);
        b = a;
        a = t;
        i += 1;
    }
    while i < 80 {
        t = a
            .rotate_left(5)
            .wrapping_add(b ^ c ^ d)
            .wrapping_add(e)
            .wrapping_add(k[3])
            .wrapping_add(m[i]);
        e = d;
        d = c;
        c = b.rotate_left(30);
        b = a;
        a = t;
        i += 1;
    }

    ctx.state[0] = ctx.state[0].wrapping_add(a);
    ctx.state[1] = ctx.state[1].wrapping_add(b);
    ctx.state[2] = ctx.state[2].wrapping_add(c);
    ctx.state[3] = ctx.state[3].wrapping_add(d);
    ctx.state[4] = ctx.state[4].wrapping_add(e);
    return;
}
