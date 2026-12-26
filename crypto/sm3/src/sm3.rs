//!

/// DIGEST_SIZE is the SM3 digest size in bytes.
pub const DIGEST_SIZE: usize = 32;

/// BLOCK_SIZE is the SM3 block size in bytes.
pub const BLOCK_SIZE: usize = 64;

/// Context is a SM3 instance.
#[derive(Clone, Copy)]
pub struct Context {
    /// state is the running 8-word chaining value.
    pub state: [u32; 8],
    /// x holds the bytes of the current, partially filled input block.
    pub x: [u8; BLOCK_SIZE],
    /// bitlength is the number of valid bytes currently buffered in `x`.
    pub bitlength: u64,
    /// length is the total number of input bytes absorbed so far.
    pub length: u64,
    /// is_initialized reports whether `init` has been called and `reset` has not cleared the context since.
    pub is_initialized: bool,
}

impl Default for Context {
    fn default() -> Context {
        return Context {
            state: [0u32; 8],
            x: [0u8; BLOCK_SIZE],
            bitlength: 0,
            length: 0,
            is_initialized: false,
        };
    }
}

// IV is the initial chaining value from the SM3 specification.
const IV: [u32; 8] = [
    0x7380166fu32,
    0x4914b2b9u32,
    0x172442d7u32,
    0xda8a0600u32,
    0xa96f30bcu32,
    0x163138aau32,
    0xe38dee4du32,
    0xb0fb0e4eu32,
];

/// init initializes a Context.
pub fn init(ctx: &mut Context) {
    ctx.state[0] = IV[0];
    ctx.state[1] = IV[1];
    ctx.state[2] = IV[2];
    ctx.state[3] = IV[3];
    ctx.state[4] = IV[4];
    ctx.state[5] = IV[5];
    ctx.state[6] = IV[6];
    ctx.state[7] = IV[7];

    ctx.length = 0;
    ctx.bitlength = 0;

    ctx.is_initialized = true;
    return;
}

/// update adds more data to the Context.
pub fn update(ctx: &mut Context, data: &[u8]) {
    assert!(ctx.is_initialized, "crypto/sm3: context is not initialized");

    let mut rest = data;
    ctx.length = ctx.length.wrapping_add(rest.len() as u64);

    if ctx.bitlength > 0 {
        let offset = ctx.bitlength as usize;
        let space = BLOCK_SIZE - offset;
        let mut take = rest.len();
        if take > space {
            take = space;
        }
        let mut i: usize = 0;
        while i < take {
            ctx.x[offset + i] = rest[i];
            i += 1;
        }
        ctx.bitlength += take as u64;
        if ctx.bitlength == BLOCK_SIZE as u64 {
            let block_bytes = ctx.x;
            block(ctx, &block_bytes);
            ctx.bitlength = 0;
        }
        rest = &rest[take..];
    }
    if rest.len() >= BLOCK_SIZE {
        let n = rest.len() & !(BLOCK_SIZE - 1);
        block(ctx, &rest[..n]);
        rest = &rest[n..];
    }
    if !rest.is_empty() {
        let mut i: usize = 0;
        while i < rest.len() {
            ctx.x[i] = rest[i];
            i += 1;
        }
        ctx.bitlength = rest.len() as u64;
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
    assert!(ctx.is_initialized, "crypto/sm3: context is not initialized");
    assert!(
        hash.len() >= DIGEST_SIZE,
        "crypto/sm3: invalid destination digest size"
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
    let length = ctx.length;

    let mut pad = [0u8; BLOCK_SIZE];
    pad[0] = 0x80;
    let rem = (length % BLOCK_SIZE as u64) as usize;
    if rem < 56 {
        update(ctx, &pad[..56 - rem]);
    } else {
        update(ctx, &pad[..BLOCK_SIZE + 56 - rem]);
    }

    let bit_length = length << 3;
    let len_bytes = bit_length.to_be_bytes();
    let mut i: usize = 0;
    while i < 8 {
        pad[i] = len_bytes[i];
        i += 1;
    }
    update(ctx, &pad[..8]);
    assert!(ctx.bitlength == 0, "crypto/sm3: internal padding error");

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

// block compresses every 64-byte block in `buf`.
fn block(ctx: &mut Context, buf: &[u8]) {
    let mut state0 = ctx.state[0];
    let mut state1 = ctx.state[1];
    let mut state2 = ctx.state[2];
    let mut state3 = ctx.state[3];
    let mut state4 = ctx.state[4];
    let mut state5 = ctx.state[5];
    let mut state6 = ctx.state[6];
    let mut state7 = ctx.state[7];

    let mut off: usize = 0;
    while off + BLOCK_SIZE <= buf.len() {
        let mut w = [0u32; 68];
        let mut wp = [0u32; 64];

        let mut i: usize = 0;
        while i < 16 {
            let p = off + i * 4;
            w[i] = u32::from_be_bytes([buf[p], buf[p + 1], buf[p + 2], buf[p + 3]]);
            i += 1;
        }
        i = 16;
        while i < 68 {
            // inlined P1: X ^ rotl(X, 15) ^ rotl(X, 23) where X = w[i-16] ^ w[i-9] ^ rotl(w[i-3], 15)
            let p1v = w[i - 16] ^ w[i - 9] ^ w[i - 3].rotate_left(15);
            w[i] = p1v
                ^ p1v.rotate_left(15)
                ^ p1v.rotate_left(23)
                ^ w[i - 13].rotate_left(7)
                ^ w[i - 6];
            i += 1;
        }
        i = 0;
        while i < 64 {
            wp[i] = w[i] ^ w[i + 4];
            i += 1;
        }

        let mut a = state0;
        let mut b = state1;
        let mut c = state2;
        let mut d = state3;
        let mut e = state4;
        let mut f = state5;
        let mut g = state6;
        let mut h = state7;

        i = 0;
        while i < 16 {
            let v1 = a.rotate_left(12);
            let ss1 = v1
                .wrapping_add(e)
                .wrapping_add(0x79cc4519u32.rotate_left(i as u32))
                .rotate_left(7);
            let ss2 = ss1 ^ v1;

            // inlined FF1 (xor) and GG1 (xor)
            let tt1 = (a ^ b ^ c)
                .wrapping_add(d)
                .wrapping_add(ss2)
                .wrapping_add(wp[i]);
            let tt2 = (e ^ f ^ g)
                .wrapping_add(h)
                .wrapping_add(ss1)
                .wrapping_add(w[i]);

            let new_a = tt1;
            let new_b = a;
            let new_c = b.rotate_left(9);
            let new_d = c;
            // inlined P0(tt2)
            let new_e = tt2 ^ tt2.rotate_left(9) ^ tt2.rotate_left(17);
            let new_f = e;
            let new_g = f.rotate_left(19);
            let new_h = g;
            a = new_a;
            b = new_b;
            c = new_c;
            d = new_d;
            e = new_e;
            f = new_f;
            g = new_g;
            h = new_h;
            i += 1;
        }

        i = 16;
        while i < 64 {
            let v = a.rotate_left(12);
            let ss1 = v
                .wrapping_add(e)
                .wrapping_add(0x7a879d8au32.rotate_left((i % 32) as u32))
                .rotate_left(7);
            let ss2 = ss1 ^ v;

            // inlined FF2 and GG2
            let ff2 = (a & b) | (a & c) | (b & c);
            let gg2 = (e & f) | ((!e) & g);
            let tt1 = ff2.wrapping_add(d).wrapping_add(ss2).wrapping_add(wp[i]);
            let tt2 = gg2.wrapping_add(h).wrapping_add(ss1).wrapping_add(w[i]);

            let new_a = tt1;
            let new_b = a;
            let new_c = b.rotate_left(9);
            let new_d = c;
            // inlined P0(tt2)
            let new_e = tt2 ^ tt2.rotate_left(9) ^ tt2.rotate_left(17);
            let new_f = e;
            let new_g = f.rotate_left(19);
            let new_h = g;
            a = new_a;
            b = new_b;
            c = new_c;
            d = new_d;
            e = new_e;
            f = new_f;
            g = new_g;
            h = new_h;
            i += 1;
        }

        state0 ^= a;
        state1 ^= b;
        state2 ^= c;
        state3 ^= d;
        state4 ^= e;
        state5 ^= f;
        state6 ^= g;
        state7 ^= h;

        off += BLOCK_SIZE;
    }

    ctx.state[0] = state0;
    ctx.state[1] = state1;
    ctx.state[2] = state2;
    ctx.state[3] = state3;
    ctx.state[4] = state4;
    ctx.state[5] = state5;
    ctx.state[6] = state6;
    ctx.state[7] = state7;
    return;
}
