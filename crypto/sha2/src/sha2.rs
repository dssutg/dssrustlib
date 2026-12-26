/// DIGEST_SIZE_224 is the SHA-224 digest size in bytes.
pub const DIGEST_SIZE_224: usize = 28;
/// DIGEST_SIZE_256 is the SHA-256 digest size in bytes.
pub const DIGEST_SIZE_256: usize = 32;
/// DIGEST_SIZE_384 is the SHA-384 digest size in bytes.
pub const DIGEST_SIZE_384: usize = 48;
/// DIGEST_SIZE_512 is the SHA-512 digest size in bytes.
pub const DIGEST_SIZE_512: usize = 64;
/// DIGEST_SIZE_512_256 is the SHA-512/256 digest size in bytes.
pub const DIGEST_SIZE_512_256: usize = 32;

/// BLOCK_SIZE_256 is the SHA-224 and SHA-256 block size in bytes.
pub const BLOCK_SIZE_256: usize = 64;
/// BLOCK_SIZE_512 is the SHA-384, SHA-512, and SHA-512/256 block size in bytes.
pub const BLOCK_SIZE_512: usize = 128;

/// Context_256 is a SHA-224 or SHA-256 instance.
#[derive(Clone, Copy, Debug)]
pub struct Context_256 {
    /// block accumulates the current partial message block.
    pub block: [u8; BLOCK_SIZE_256],
    /// h is the working hash state (eight 32-bit words).
    pub h: [u32; 8],
    /// bitlength is the number of bytes currently buffered in block.
    pub bitlength: u64,
    /// length is the total number of message bytes absorbed so far.
    pub length: u64,
    /// md_bits is the requested digest size in bits (224 or 256).
    pub md_bits: usize,
    ///
    pub is_hw_accelerated: bool,
    /// is_initialized is true between init_* and final/reset.
    pub is_initialized: bool,
}

/// Context_512 is a SHA-384, SHA-512 or SHA-512/256 instance.
#[derive(Clone, Copy, Debug)]
pub struct Context_512 {
    /// block accumulates the current partial message block.
    pub block: [u8; BLOCK_SIZE_512],
    /// h is the working hash state (eight 64-bit words).
    pub h: [u64; 8],
    /// bitlength is the number of bytes currently buffered in block.
    pub bitlength: u64,
    /// length is the total number of message bytes absorbed so far.
    pub length: u64,
    /// md_bits is the requested digest size in bits (256, 384 or 512).
    pub md_bits: usize,
    ///
    pub is_hw_accelerated: bool,
    /// is_initialized is true between init_* and final/reset.
    pub is_initialized: bool,
}

impl Default for Context_256 {
    fn default() -> Self {
        return Context_256 {
            block: [0u8; BLOCK_SIZE_256],
            h: [0u32; 8],
            bitlength: 0,
            length: 0,
            md_bits: 0,
            is_hw_accelerated: false,
            is_initialized: false,
        };
    }
}

impl Default for Context_512 {
    fn default() -> Self {
        return Context_512 {
            block: [0u8; BLOCK_SIZE_512],
            h: [0u64; 8],
            bitlength: 0,
            length: 0,
            md_bits: 0,
            is_hw_accelerated: false,
            is_initialized: false,
        };
    }
}

/// The free functions `update`, `r#final`, `final_with`, `clone` and `reset` accept either context type through this trait; callers normally never need to import it directly.
pub trait Sha2_Context: Sized {
    /// update_impl appends data to the running hash state.
    fn update_impl(&mut self, data: &[u8]);
    /// final_impl writes the digest into hash; when finalize_clone is true the receiver is left untouched, otherwise the receiver is reset.
    fn final_impl(&mut self, hash: &mut [u8], finalize_clone: bool);
    /// clone_from_impl copies other's complete state into self.
    fn clone_from_impl(&mut self, other: &Self);
    /// reset_impl sanitizes the context back to its zeroed state.
    fn reset_impl(&mut self);
}

/// is_hardware_accelerated_256 returns true if and only if hardware accelerated SHA-224/SHA-256 is supported.
pub fn is_hardware_accelerated_256() -> bool {
    return false;
}

/// is_hardware_accelerated_512 returns true if and only if hardware accelerated SHA-384, SHA-512, and SHA-512/256 are supported.
pub fn is_hardware_accelerated_512() -> bool {
    return false;
}

/// init_224 initializes a Context_256 for SHA-224.
pub fn init_224(ctx: &mut Context_256) {
    ctx.md_bits = 224;
    init_256_inner(ctx);
    return;
}

/// init_256 initializes a Context_256 for SHA-256.
pub fn init_256(ctx: &mut Context_256) {
    ctx.md_bits = 256;
    init_256_inner(ctx);
    return;
}

/// init_384 initializes a Context_512 for SHA-384.
pub fn init_384(ctx: &mut Context_512) {
    ctx.md_bits = 384;
    init_512_inner(ctx);
    return;
}

/// init_512 initializes a Context_512 for SHA-512.
pub fn init_512(ctx: &mut Context_512) {
    ctx.md_bits = 512;
    init_512_inner(ctx);
    return;
}

/// init_512_256 initializes a Context_512 for SHA-512/256.
pub fn init_512_256(ctx: &mut Context_512) {
    ctx.md_bits = 256;
    init_512_inner(ctx);
    return;
}

fn init_256_inner(ctx: &mut Context_256) {
    let mut fresh = Context_256::default();
    match ctx.md_bits {
        224 => {
            fresh.h[0] = 0xc1059ed8;
            fresh.h[1] = 0x367cd507;
            fresh.h[2] = 0x3070dd17;
            fresh.h[3] = 0xf70e5939;
            fresh.h[4] = 0xffc00b31;
            fresh.h[5] = 0x68581511;
            fresh.h[6] = 0x64f98fa7;
            fresh.h[7] = 0xbefa4fa4;
        }
        256 => {
            fresh.h[0] = 0x6a09e667;
            fresh.h[1] = 0xbb67ae85;
            fresh.h[2] = 0x3c6ef372;
            fresh.h[3] = 0xa54ff53a;
            fresh.h[4] = 0x510e527f;
            fresh.h[5] = 0x9b05688c;
            fresh.h[6] = 0x1f83d9ab;
            fresh.h[7] = 0x5be0cd19;
        }
        _ => {
            panic!("crypto/sha2: invalid digest output length");
        }
    }
    fresh.md_bits = ctx.md_bits;
    fresh.is_hw_accelerated = is_hardware_accelerated_256();
    fresh.length = 0;
    fresh.bitlength = 0;
    fresh.is_initialized = true;
    *ctx = fresh;
    return;
}

fn init_512_inner(ctx: &mut Context_512) {
    let mut fresh = Context_512::default();
    match ctx.md_bits {
        256 => {
            // SHA-512/256
            fresh.h[0] = 0x22312194fc2bf72c;
            fresh.h[1] = 0x9f555fa3c84c64c2;
            fresh.h[2] = 0x2393b86b6f53b151;
            fresh.h[3] = 0x963877195940eabd;
            fresh.h[4] = 0x96283ee2a88effe3;
            fresh.h[5] = 0xbe5e1e2553863992;
            fresh.h[6] = 0x2b0199fc2c85b8aa;
            fresh.h[7] = 0x0eb72ddc81c52ca2;
        }
        384 => {
            // SHA-384
            fresh.h[0] = 0xcbbb9d5dc1059ed8;
            fresh.h[1] = 0x629a292a367cd507;
            fresh.h[2] = 0x9159015a3070dd17;
            fresh.h[3] = 0x152fecd8f70e5939;
            fresh.h[4] = 0x67332667ffc00b31;
            fresh.h[5] = 0x8eb44a8768581511;
            fresh.h[6] = 0xdb0c2e0d64f98fa7;
            fresh.h[7] = 0x47b5481dbefa4fa4;
        }
        512 => {
            // SHA-512
            fresh.h[0] = 0x6a09e667f3bcc908;
            fresh.h[1] = 0xbb67ae8584caa73b;
            fresh.h[2] = 0x3c6ef372fe94f82b;
            fresh.h[3] = 0xa54ff53a5f1d36f1;
            fresh.h[4] = 0x510e527fade682d1;
            fresh.h[5] = 0x9b05688c2b3e6c1f;
            fresh.h[6] = 0x1f83d9abfb41bd6b;
            fresh.h[7] = 0x5be0cd19137e2179;
        }
        _ => {
            panic!("crypto/sha2: invalid digest output length");
        }
    }
    fresh.md_bits = ctx.md_bits;
    fresh.is_hw_accelerated = is_hardware_accelerated_512();
    fresh.length = 0;
    fresh.bitlength = 0;
    fresh.is_initialized = true;
    *ctx = fresh;
    return;
}

/// update adds more data to the Context.
pub fn update<T: Sha2_Context>(ctx: &mut T, data: &[u8]) {
    ctx.update_impl(data);
    return;
}

/// r#final finalizes the Context, writes the digest to hash, and calls reset on the Context.
pub fn r#final<T: Sha2_Context>(ctx: &mut T, hash: &mut [u8]) {
    ctx.final_impl(hash, false);
    return;
}

///
pub fn final_with<T: Sha2_Context>(ctx: &mut T, hash: &mut [u8], finalize_clone: bool) {
    ctx.final_impl(hash, finalize_clone);
    return;
}

/// clone clones the Context other into ctx.
pub fn clone<T: Sha2_Context>(ctx: &mut T, other: &T) {
    ctx.clone_from_impl(other);
    return;
}

/// reset sanitizes the Context. The Context must be re-initialized to be used again. Calling reset on an already uninitialized Context is a no-op.
pub fn reset<T: Sha2_Context>(ctx: &mut T) {
    ctx.reset_impl();
    return;
}

fn update_256(ctx: &mut Context_256, data: &[u8]) {
    assert!(ctx.is_initialized);
    ctx.length = ctx.length.wrapping_add(data.len() as u64);
    let mut rest = data;

    if ctx.bitlength > 0 {
        let off = ctx.bitlength as usize;
        let room = BLOCK_SIZE_256 - off;
        let n = if rest.len() < room { rest.len() } else { room };
        let mut i = 0;
        while i < n {
            ctx.block[off + i] = rest[i];
            i += 1;
        }
        ctx.bitlength += n as u64;
        if ctx.bitlength as usize == BLOCK_SIZE_256 {
            let block = ctx.block;
            sha256_transf(ctx, &block);
            ctx.bitlength = 0;
        }
        rest = &rest[n..];
    }

    if rest.len() >= BLOCK_SIZE_256 {
        let n = rest.len() & !(BLOCK_SIZE_256 - 1);
        sha256_transf(ctx, &rest[..n]);
        rest = &rest[n..];
    }
    if !rest.is_empty() {
        let mut i = 0;
        while i < rest.len() {
            ctx.block[i] = rest[i];
            i += 1;
        }
        ctx.bitlength = rest.len() as u64;
    }
    return;
}

fn update_512(ctx: &mut Context_512, data: &[u8]) {
    assert!(ctx.is_initialized);
    ctx.length = ctx.length.wrapping_add(data.len() as u64);
    let mut rest = data;

    if ctx.bitlength > 0 {
        let off = ctx.bitlength as usize;
        let room = BLOCK_SIZE_512 - off;
        let n = if rest.len() < room { rest.len() } else { room };
        let mut i = 0;
        while i < n {
            ctx.block[off + i] = rest[i];
            i += 1;
        }
        ctx.bitlength += n as u64;
        if ctx.bitlength as usize == BLOCK_SIZE_512 {
            let block = ctx.block;
            sha512_transf(ctx, &block);
            ctx.bitlength = 0;
        }
        rest = &rest[n..];
    }

    if rest.len() >= BLOCK_SIZE_512 {
        let n = rest.len() & !(BLOCK_SIZE_512 - 1);
        sha512_transf(ctx, &rest[..n]);
        rest = &rest[n..];
    }
    if !rest.is_empty() {
        let mut i = 0;
        while i < rest.len() {
            ctx.block[i] = rest[i];
            i += 1;
        }
        ctx.bitlength = rest.len() as u64;
    }
    return;
}

fn finalize_256_core(ctx: &mut Context_256, hash: &mut [u8]) {
    let length = ctx.length;

    let mut pad = [0u8; BLOCK_SIZE_512];
    let pm_len = 8usize;
    let pad_len = BLOCK_SIZE_256 - pm_len;

    pad[0] = 0x80;
    let rem = (length % BLOCK_SIZE_256 as u64) as usize;
    if rem < pad_len {
        update_256(ctx, &pad[..pad_len - rem]);
    } else {
        update_256(ctx, &pad[..BLOCK_SIZE_256 + pad_len - rem]);
    }

    // Length in bits, low 64 bits; SHA-256 ignores the high part.
    let length_lo = length.wrapping_mul(8);
    put_u64_be(&mut pad[0..8], length_lo);
    update_256(ctx, &pad[..8]);
    assert!(ctx.bitlength == 0);

    let words = ctx.md_bits / 32;
    let mut i = 0;
    while i < words {
        put_u32_be(&mut hash[i * 4..i * 4 + 4], ctx.h[i]);
        i += 1;
    }
    return;
}

fn finalize_512_core(ctx: &mut Context_512, hash: &mut [u8]) {
    let length = ctx.length;

    let mut pad = [0u8; BLOCK_SIZE_512];
    let pm_len = 16usize;
    let pad_len = BLOCK_SIZE_512 - pm_len;

    pad[0] = 0x80;
    let rem = (length % BLOCK_SIZE_512 as u64) as usize;
    if rem < pad_len {
        update_512(ctx, &pad[..pad_len - rem]);
    } else {
        update_512(ctx, &pad[..BLOCK_SIZE_512 + pad_len - rem]);
    }

    // 128-bit length in bits: high = length >> 61, low = length << 3.
    let length_hi = length >> 61;
    let length_lo = length.wrapping_mul(8);
    put_u64_be(&mut pad[0..8], length_hi);
    put_u64_be(&mut pad[8..16], length_lo);
    update_512(ctx, &pad[..16]);
    assert!(ctx.bitlength == 0);

    let words = ctx.md_bits / 64;
    let mut i = 0;
    while i < words {
        put_u64_be(&mut hash[i * 8..i * 8 + 8], ctx.h[i]);
        i += 1;
    }
    return;
}

impl Sha2_Context for Context_256 {
    fn update_impl(&mut self, data: &[u8]) {
        update_256(self, data);
        return;
    }

    fn final_impl(&mut self, hash: &mut [u8], finalize_clone: bool) {
        assert!(self.is_initialized);
        assert!(
            hash.len() * 8 >= self.md_bits,
            "crypto/sha2: invalid destination digest size"
        );
        if finalize_clone {
            let mut tmp = *self;
            finalize_256_core(&mut tmp, hash);
            reset_256(&mut tmp);
            return;
        }
        finalize_256_core(self, hash);
        reset_256(self);
        return;
    }

    fn clone_from_impl(&mut self, other: &Self) {
        *self = *other;
        return;
    }

    fn reset_impl(&mut self) {
        reset_256(self);
        return;
    }
}

impl Sha2_Context for Context_512 {
    fn update_impl(&mut self, data: &[u8]) {
        update_512(self, data);
        return;
    }

    fn final_impl(&mut self, hash: &mut [u8], finalize_clone: bool) {
        assert!(self.is_initialized);
        assert!(
            hash.len() * 8 >= self.md_bits,
            "crypto/sha2: invalid destination digest size"
        );
        if finalize_clone {
            let mut tmp = *self;
            finalize_512_core(&mut tmp, hash);
            reset_512(&mut tmp);
            return;
        }
        finalize_512_core(self, hash);
        reset_512(self);
        return;
    }

    fn clone_from_impl(&mut self, other: &Self) {
        *self = *other;
        return;
    }

    fn reset_impl(&mut self) {
        reset_512(self);
        return;
    }
}

fn reset_256(ctx: &mut Context_256) {
    if !ctx.is_initialized {
        return;
    }
    *ctx = Context_256::default();
    return;
}

fn reset_512(ctx: &mut Context_512) {
    if !ctx.is_initialized {
        return;
    }
    *ctx = Context_512::default();
    return;
}

// Round constants for SHA-256.
const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

// Round constants for SHA-512.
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

fn sha256_ch(x: u32, y: u32, z: u32) -> u32 {
    return (x & y) ^ (!x & z);
}

fn sha256_maj(x: u32, y: u32, z: u32) -> u32 {
    return (x & y) ^ (x & z) ^ (y & z);
}

fn sha512_ch(x: u64, y: u64, z: u64) -> u64 {
    return (x & y) ^ (!x & z);
}

fn sha512_maj(x: u64, y: u64, z: u64) -> u64 {
    return (x & y) ^ (x & z) ^ (y & z);
}

fn sha256_f1(x: u32) -> u32 {
    return x.rotate_left(30) ^ x.rotate_left(19) ^ x.rotate_left(10);
}

fn sha256_f2(x: u32) -> u32 {
    return x.rotate_left(26) ^ x.rotate_left(21) ^ x.rotate_left(7);
}

fn sha256_f3(x: u32) -> u32 {
    return x.rotate_left(25) ^ x.rotate_left(14) ^ (x >> 3);
}

fn sha256_f4(x: u32) -> u32 {
    return x.rotate_left(15) ^ x.rotate_left(13) ^ (x >> 10);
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

fn read_u32_be(data: &[u8], off: usize) -> u32 {
    let b0 = data[off] as u32;
    let b1 = data[off + 1] as u32;
    let b2 = data[off + 2] as u32;
    let b3 = data[off + 3] as u32;
    return (b0 << 24) | (b1 << 16) | (b2 << 8) | b3;
}

fn read_u64_be(data: &[u8], off: usize) -> u64 {
    let mut v: u64 = 0;
    let mut i = 0;
    while i < 8 {
        v = (v << 8) | (data[off + i] as u64);
        i += 1;
    }
    return v;
}

fn put_u32_be(dst: &mut [u8], v: u32) {
    dst[0] = (v >> 24) as u8;
    dst[1] = (v >> 16) as u8;
    dst[2] = (v >> 8) as u8;
    dst[3] = v as u8;
    return;
}

fn put_u64_be(dst: &mut [u8], v: u64) {
    let mut i = 0;
    while i < 8 {
        let shift = (7 - i) * 8;
        dst[i] = (v >> shift) as u8;
        i += 1;
    }
    return;
}

fn sha256_transf(ctx: &mut Context_256, data: &[u8]) {
    let mut w = [0u32; 64];
    let mut wv = [0u32; 8];
    let mut off = 0usize;

    while off + BLOCK_SIZE_256 <= data.len() {
        let mut i = 0;
        while i < 16 {
            w[i] = read_u32_be(data, off + i * 4);
            i += 1;
        }
        i = 16;
        while i < 64 {
            w[i] = sha256_f4(w[i - 2])
                .wrapping_add(w[i - 7])
                .wrapping_add(sha256_f3(w[i - 15]))
                .wrapping_add(w[i - 16]);
            i += 1;
        }
        i = 0;
        while i < 8 {
            wv[i] = ctx.h[i];
            i += 1;
        }
        i = 0;
        while i < 64 {
            let t1 = wv[7]
                .wrapping_add(sha256_f2(wv[4]))
                .wrapping_add(sha256_ch(wv[4], wv[5], wv[6]))
                .wrapping_add(SHA256_K[i])
                .wrapping_add(w[i]);
            let t2 = sha256_f1(wv[0]).wrapping_add(sha256_maj(wv[0], wv[1], wv[2]));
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
        off += BLOCK_SIZE_256;
    }
    return;
}

fn sha512_transf(ctx: &mut Context_512, data: &[u8]) {
    let mut w = [0u64; 80];
    let mut wv = [0u64; 8];
    let mut off = 0usize;

    while off + BLOCK_SIZE_512 <= data.len() {
        let mut i = 0;
        while i < 16 {
            w[i] = read_u64_be(data, off + i * 8);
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
        i = 0;
        while i < 8 {
            wv[i] = ctx.h[i];
            i += 1;
        }
        i = 0;
        while i < 80 {
            let t1 = wv[7]
                .wrapping_add(sha512_f2(wv[4]))
                .wrapping_add(sha512_ch(wv[4], wv[5], wv[6]))
                .wrapping_add(SHA512_K[i])
                .wrapping_add(w[i]);
            let t2 = sha512_f1(wv[0]).wrapping_add(sha512_maj(wv[0], wv[1], wv[2]));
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

fn zero_bytes(data: &mut [u8]) {
    let mut i = 0usize;
    while i < data.len() {
        data[i] = 0;
        i += 1;
    }
    std::hint::black_box(data);
    return;
}

/// sha224 returns the one-shot SHA-224 digest of `data`.
pub fn sha224(data: &[u8]) -> [u8; DIGEST_SIZE_224] {
    let mut ctx = Context_256::default();
    init_224(&mut ctx);
    update(&mut ctx, data);
    let mut out = [0u8; DIGEST_SIZE_224];
    r#final(&mut ctx, &mut out);
    return out;
}

/// sha256 returns the one-shot SHA-256 digest of `data`.
pub fn sha256(data: &[u8]) -> [u8; DIGEST_SIZE_256] {
    let mut ctx = Context_256::default();
    init_256(&mut ctx);
    update(&mut ctx, data);
    let mut out = [0u8; DIGEST_SIZE_256];
    r#final(&mut ctx, &mut out);
    return out;
}

/// sha384 returns the one-shot SHA-384 digest of `data`.
pub fn sha384(data: &[u8]) -> [u8; DIGEST_SIZE_384] {
    let mut ctx = Context_512::default();
    init_384(&mut ctx);
    update(&mut ctx, data);
    let mut out = [0u8; DIGEST_SIZE_384];
    r#final(&mut ctx, &mut out);
    return out;
}

/// sha512 returns the one-shot SHA-512 digest of `data`.
pub fn sha512(data: &[u8]) -> [u8; DIGEST_SIZE_512] {
    let mut ctx = Context_512::default();
    init_512(&mut ctx);
    update(&mut ctx, data);
    let mut out = [0u8; DIGEST_SIZE_512];
    r#final(&mut ctx, &mut out);
    return out;
}

/// sha512_256 returns the one-shot SHA-512/256 digest of `data`.
pub fn sha512_256(data: &[u8]) -> [u8; DIGEST_SIZE_512_256] {
    let mut ctx = Context_512::default();
    init_512_256(&mut ctx);
    update(&mut ctx, data);
    let mut out = [0u8; DIGEST_SIZE_512_256];
    r#final(&mut ctx, &mut out);
    return out;
}

/// Sha224 is an incremental SHA-224 hasher.
#[derive(Clone, Copy, Debug)]
pub struct Sha224 {
    ctx: Context_256,
}

impl Default for Sha224 {
    fn default() -> Self {
        return Sha224::new();
    }
}

impl Sha224 {
    /// new creates an initialized SHA-224 hasher.
    pub fn new() -> Sha224 {
        let mut ctx = Context_256::default();
        init_224(&mut ctx);
        return Sha224 { ctx: ctx };
    }

    /// update appends `data` to the hasher.
    pub fn update(&mut self, data: &[u8]) {
        update(&mut self.ctx, data);
        return;
    }

    /// finalize consumes the hasher and returns the SHA-224 digest.
    pub fn finalize(mut self) -> [u8; DIGEST_SIZE_224] {
        let mut out = [0u8; DIGEST_SIZE_224];
        r#final(&mut self.ctx, &mut out);
        return out;
    }
}

impl std::io::Write for Sha224 {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.update(buf);
        return Ok(buf.len());
    }

    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// Sha256 is an incremental SHA-256 hasher.
#[derive(Clone, Copy, Debug)]
pub struct Sha256 {
    ctx: Context_256,
}

impl Default for Sha256 {
    fn default() -> Self {
        return Sha256::new();
    }
}

impl Sha256 {
    /// new creates an initialized SHA-256 hasher.
    pub fn new() -> Sha256 {
        let mut ctx = Context_256::default();
        init_256(&mut ctx);
        return Sha256 { ctx: ctx };
    }

    /// update appends `data` to the hasher.
    pub fn update(&mut self, data: &[u8]) {
        update(&mut self.ctx, data);
        return;
    }

    /// finalize consumes the hasher and returns the SHA-256 digest.
    pub fn finalize(mut self) -> [u8; DIGEST_SIZE_256] {
        let mut out = [0u8; DIGEST_SIZE_256];
        r#final(&mut self.ctx, &mut out);
        return out;
    }
}

impl std::io::Write for Sha256 {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.update(buf);
        return Ok(buf.len());
    }

    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// Sha384 is an incremental SHA-384 hasher.
#[derive(Clone, Copy, Debug)]
pub struct Sha384 {
    ctx: Context_512,
}

impl Default for Sha384 {
    fn default() -> Self {
        return Sha384::new();
    }
}

impl Sha384 {
    /// new creates an initialized SHA-384 hasher.
    pub fn new() -> Sha384 {
        let mut ctx = Context_512::default();
        init_384(&mut ctx);
        return Sha384 { ctx: ctx };
    }

    /// update appends `data` to the hasher.
    pub fn update(&mut self, data: &[u8]) {
        update(&mut self.ctx, data);
        return;
    }

    /// finalize consumes the hasher and returns the SHA-384 digest.
    pub fn finalize(mut self) -> [u8; DIGEST_SIZE_384] {
        let mut out = [0u8; DIGEST_SIZE_384];
        r#final(&mut self.ctx, &mut out);
        return out;
    }
}

impl std::io::Write for Sha384 {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.update(buf);
        return Ok(buf.len());
    }

    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// Sha512 is an incremental SHA-512 hasher.
#[derive(Clone, Copy, Debug)]
pub struct Sha512 {
    ctx: Context_512,
}

impl Default for Sha512 {
    fn default() -> Self {
        return Sha512::new();
    }
}

impl Sha512 {
    /// new creates an initialized SHA-512 hasher.
    pub fn new() -> Sha512 {
        let mut ctx = Context_512::default();
        init_512(&mut ctx);
        return Sha512 { ctx: ctx };
    }

    /// update appends `data` to the hasher.
    pub fn update(&mut self, data: &[u8]) {
        update(&mut self.ctx, data);
        return;
    }

    /// finalize consumes the hasher and returns the SHA-512 digest.
    pub fn finalize(mut self) -> [u8; DIGEST_SIZE_512] {
        let mut out = [0u8; DIGEST_SIZE_512];
        r#final(&mut self.ctx, &mut out);
        return out;
    }
}

impl std::io::Write for Sha512 {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.update(buf);
        return Ok(buf.len());
    }

    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// Sha512_256 is an incremental SHA-512/256 hasher.
#[derive(Clone, Copy, Debug)]
pub struct Sha512_256 {
    ctx: Context_512,
}

impl Default for Sha512_256 {
    fn default() -> Self {
        return Sha512_256::new();
    }
}

impl Sha512_256 {
    /// new creates an initialized SHA-512/256 hasher.
    pub fn new() -> Sha512_256 {
        let mut ctx = Context_512::default();
        init_512_256(&mut ctx);
        return Sha512_256 { ctx: ctx };
    }

    /// update appends `data` to the hasher.
    pub fn update(&mut self, data: &[u8]) {
        update(&mut self.ctx, data);
        return;
    }

    /// finalize consumes the hasher and returns the SHA-512/256 digest.
    pub fn finalize(mut self) -> [u8; DIGEST_SIZE_512_256] {
        let mut out = [0u8; DIGEST_SIZE_512_256];
        r#final(&mut self.ctx, &mut out);
        return out;
    }
}

impl std::io::Write for Sha512_256 {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.update(buf);
        return Ok(buf.len());
    }

    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// Hasher224 is an alias for [Sha224].
pub type Hasher224 = Sha224;
/// Hasher256 is an alias for [Sha256].
pub type Hasher256 = Sha256;
/// Hasher384 is an alias for [Sha384].
pub type Hasher384 = Sha384;
/// Hasher512 is an alias for [Sha512].
pub type Hasher512 = Sha512;
/// Hasher512_256 is an alias for [Sha512_256].
pub type Hasher512_256 = Sha512_256;

/// hmac_sha256 computes RFC 2104 HMAC-SHA-256 over `data` with `key`, returning the 32-byte tag.
/// Keys longer than the 64-byte SHA-256 block size are hashed first with SHA-256.
///
/// ```
/// use sha2::hmac_sha256;
///
/// // RFC 4231 test case 1.
/// let key = [0x0b; 20];
/// let tag = hmac_sha256(&key, b"Hi There");
/// assert_eq!(tag[0], 0xb0);
/// assert_eq!(tag[31], 0xf7);
/// ```
pub fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; DIGEST_SIZE_256] {
    let parts: [&[u8]; 1] = [data];
    return hmac_sha256_parts(key, &parts);
}

/// hmac_sha256_parts computes RFC 2104 HMAC-SHA-256 over the concatenation of `parts`, in order,
/// without requiring the caller to join the parts into one buffer. The key handling matches
/// [hmac_sha256].
pub fn hmac_sha256_parts(key: &[u8], parts: &[&[u8]]) -> [u8; DIGEST_SIZE_256] {
    let mut k0 = [0u8; BLOCK_SIZE_256];
    if key.len() > BLOCK_SIZE_256 {
        let hashed_key = sha256(key);
        let mut i = 0usize;
        while i < DIGEST_SIZE_256 {
            k0[i] = hashed_key[i];
            i += 1;
        }
    } else {
        let mut i = 0usize;
        while i < key.len() {
            k0[i] = key[i];
            i += 1;
        }
    }

    let mut ipad = [0u8; BLOCK_SIZE_256];
    let mut opad = [0u8; BLOCK_SIZE_256];
    let mut i = 0usize;
    while i < BLOCK_SIZE_256 {
        ipad[i] = k0[i] ^ 0x36;
        opad[i] = k0[i] ^ 0x5c;
        i += 1;
    }

    let mut inner = Sha256::new();
    inner.update(&ipad);
    let mut pi = 0usize;
    while pi < parts.len() {
        inner.update(parts[pi]);
        pi += 1;
    }
    let mut inner_digest = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(&opad);
    outer.update(&inner_digest);
    let out = outer.finalize();

    zero_bytes(&mut k0);
    zero_bytes(&mut ipad);
    zero_bytes(&mut opad);
    zero_bytes(&mut inner_digest);
    return out;
}

/// verify_hmac_sha256 recomputes HMAC-SHA-256 over `data` with `key` and compares it to `tag`
/// with a constant-time accumulation over the 32 tag bytes. It returns false if `tag` is not
/// 32 bytes long.
pub fn verify_hmac_sha256(key: &[u8], data: &[u8], tag: &[u8]) -> bool {
    if tag.len() != DIGEST_SIZE_256 {
        return false;
    }
    let expected = hmac_sha256(key, data);
    let mut diff = 0u8;
    let mut i = 0usize;
    while i < DIGEST_SIZE_256 {
        diff |= expected[i] ^ tag[i];
        i += 1;
    }
    if diff == 0 {
        return true;
    }
    return false;
}
