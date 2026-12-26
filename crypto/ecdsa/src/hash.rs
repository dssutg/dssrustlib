// Private hash module for the standalone rsa crate (inlined copy of the dependency-free hash implementations also used by hmac/hkdf/pbkdf2).

// MAX_DIGEST_SIZE is the large st digest any supported algorithm produces.
pub(crate) const MAX_DIGEST_SIZE: usize = 64;
// MAX_BLOCK_SIZE is the largest block size used by any supported algorithm (SHA3-224/Keccak-224 sponge rate).
pub(crate) const MAX_BLOCK_SIZE: usize = 144;

///
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Algorithm {
    /// Invalid is the zero/uninitialized sentinel.
    Invalid,
    /// BLAKE2B selects unkeyed BLAKE2b with the full 64-byte digest.
    BLAKE2B,
    /// BLAKE2S selects unkeyed BLAKE2s with the full 32-byte digest.
    BLAKE2S,
    /// SHA224 selects SHA-224.
    SHA224,
    /// SHA256 selects SHA-256.
    SHA256,
    /// SHA384 selects SHA-384.
    SHA384,
    /// SHA512 selects SHA-512.
    SHA512,
    /// SHA512_256 selects SHA-512/256.
    SHA512_256,
    /// SHA3_224 selects SHA3-224.
    SHA3_224,
    /// SHA3_256 selects SHA3-256.
    SHA3_256,
    /// SHA3_384 selects SHA3-384.
    SHA3_384,
    /// SHA3_512 selects SHA3-512.
    SHA3_512,
    /// SM3 selects the SM3 hash function.
    SM3,
    /// Legacy_KECCAK_224 selects pre-standardization Keccak-224.
    Legacy_KECCAK_224,
    /// Legacy_KECCAK_256 selects pre-standardization Keccak-256.
    Legacy_KECCAK_256,
    /// Legacy_KECCAK_384 selects pre-standardization Keccak-384.
    Legacy_KECCAK_384,
    /// Legacy_KECCAK_512 selects pre-standardization Keccak-512.
    Legacy_KECCAK_512,
    /// Insecure_MD5 selects MD5 (legacy/insecure, present for API parity).
    Insecure_MD5,
    /// Insecure_SHA1 selects SHA-1 (legacy/insecure, present for API parity).
    Insecure_SHA1,
}

// digest_size returns the digest size in bytes for algorithm.
pub(crate) fn digest_size(algorithm: Algorithm) -> usize {
    let size = match algorithm {
        Algorithm::Invalid => 0,
        Algorithm::BLAKE2B => 64,
        Algorithm::BLAKE2S => 32,
        Algorithm::SHA224 => 28,
        Algorithm::SHA256 => 32,
        Algorithm::SHA384 => 48,
        Algorithm::SHA512 => 64,
        Algorithm::SHA512_256 => 32,
        Algorithm::SHA3_224 => 28,
        Algorithm::SHA3_256 => 32,
        Algorithm::SHA3_384 => 48,
        Algorithm::SHA3_512 => 64,
        Algorithm::SM3 => 32,
        Algorithm::Legacy_KECCAK_224 => 28,
        Algorithm::Legacy_KECCAK_256 => 32,
        Algorithm::Legacy_KECCAK_384 => 48,
        Algorithm::Legacy_KECCAK_512 => 64,
        Algorithm::Insecure_MD5 => 16,
        Algorithm::Insecure_SHA1 => 20,
    };
    return size;
}

// block_size returns the HMAC block size in bytes for algorithm.
pub(crate) fn block_size(algorithm: Algorithm) -> usize {
    let size = match algorithm {
        Algorithm::Invalid => 0,
        Algorithm::BLAKE2B => 128,
        Algorithm::BLAKE2S => 64,
        Algorithm::SHA224 => 64,
        Algorithm::SHA256 => 64,
        Algorithm::SHA384 => 128,
        Algorithm::SHA512 => 128,
        Algorithm::SHA512_256 => 128,
        Algorithm::SHA3_224 => 144,
        Algorithm::SHA3_256 => 136,
        Algorithm::SHA3_384 => 104,
        Algorithm::SHA3_512 => 72,
        Algorithm::SM3 => 64,
        Algorithm::Legacy_KECCAK_224 => 144,
        Algorithm::Legacy_KECCAK_256 => 136,
        Algorithm::Legacy_KECCAK_384 => 104,
        Algorithm::Legacy_KECCAK_512 => 72,
        Algorithm::Insecure_MD5 => 64,
        Algorithm::Insecure_SHA1 => 64,
    };
    return size;
}

#[derive(Clone, Copy, Debug)]
struct Sha2_256 {
    h: [u32; 8],
    block: [u8; 64],
    bitlength: usize,
    length: u64,
    md_bits: usize,
}

#[derive(Clone, Copy, Debug)]
struct Sha2_512 {
    h: [u64; 8],
    block: [u8; 128],
    bitlength: usize,
    length: u64,
    md_bits: usize,
}

#[derive(Clone, Copy, Debug)]
struct Sha1 {
    h: [u32; 5],
    block: [u8; 64],
    bitlength: usize,
    length: u64,
}

#[derive(Clone, Copy, Debug)]
struct Md5 {
    h: [u32; 4],
    block: [u8; 64],
    bitlength: usize,
    length: u64,
}

#[derive(Clone, Copy, Debug)]
struct Sm3 {
    h: [u32; 8],
    block: [u8; 64],
    bitlength: usize,
    length: u64,
}

#[derive(Clone, Copy, Debug)]
struct Keccak {
    st: [u64; 25],
    pt: usize,
    rsiz: usize,
    mdlen: usize,
    dsbyte: u8,
}

#[derive(Clone, Copy, Debug)]
struct Blake2b {
    h: [u64; 8],
    t: [u64; 2],
    f: [u64; 2],
    x: [u8; 128],
    nx: usize,
    size: u8,
}

#[derive(Clone, Copy, Debug)]
struct Blake2s {
    h: [u32; 8],
    t: [u32; 2],
    f: [u32; 2],
    x: [u8; 64],
    nx: usize,
    size: u8,
}

#[derive(Clone, Copy, Debug)]
enum State {
    Sha2_256(Sha2_256),
    Sha2_512(Sha2_512),
    Sha1(Sha1),
    Md5(Md5),
    Sm3(Sm3),
    Keccak(Keccak),
    Blake2b(Blake2b),
    Blake2s(Blake2s),
}

// Context is a concrete initialized hash algorithm instance.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Context {
    algorithm: Algorithm,
    state: State,
}

fn empty_sha1() -> Sha1 {
    return Sha1 {
        h: [0u32; 5],
        block: [0u8; 64],
        bitlength: 0,
        length: 0,
    };
}

// empty_context returns an uninitialized hash context.
pub(crate) fn empty_context() -> Context {
    return Context {
        algorithm: Algorithm::Invalid,
        state: State::Sha1(empty_sha1()),
    };
}

// init initializes ctx for algorithm.
pub(crate) fn init(ctx: &mut Context, algorithm: Algorithm) {
    match algorithm {
        Algorithm::Invalid => {
            panic!("crypto/hash: uninitialized algorithm");
        }
        Algorithm::BLAKE2B => {
            ctx.algorithm = algorithm;
            ctx.state = State::Blake2b(blake2b_new(64));
        }
        Algorithm::BLAKE2S => {
            ctx.algorithm = algorithm;
            ctx.state = State::Blake2s(blake2s_new(32));
        }
        Algorithm::SHA224 => {
            ctx.algorithm = algorithm;
            ctx.state = State::Sha2_256(sha256_new(224));
        }
        Algorithm::SHA256 => {
            ctx.algorithm = algorithm;
            ctx.state = State::Sha2_256(sha256_new(256));
        }
        Algorithm::SHA384 => {
            ctx.algorithm = algorithm;
            ctx.state = State::Sha2_512(sha512_new(384));
        }
        Algorithm::SHA512 => {
            ctx.algorithm = algorithm;
            ctx.state = State::Sha2_512(sha512_new(512));
        }
        Algorithm::SHA512_256 => {
            ctx.algorithm = algorithm;
            ctx.state = State::Sha2_512(sha512_new(256));
        }
        Algorithm::SHA3_224 => {
            ctx.algorithm = algorithm;
            ctx.state = State::Keccak(keccak_new(28, 0x06));
        }
        Algorithm::SHA3_256 => {
            ctx.algorithm = algorithm;
            ctx.state = State::Keccak(keccak_new(32, 0x06));
        }
        Algorithm::SHA3_384 => {
            ctx.algorithm = algorithm;
            ctx.state = State::Keccak(keccak_new(48, 0x06));
        }
        Algorithm::SHA3_512 => {
            ctx.algorithm = algorithm;
            ctx.state = State::Keccak(keccak_new(64, 0x06));
        }
        Algorithm::SM3 => {
            ctx.algorithm = algorithm;
            ctx.state = State::Sm3(sm3_new());
        }
        Algorithm::Legacy_KECCAK_224 => {
            ctx.algorithm = algorithm;
            ctx.state = State::Keccak(keccak_new(28, 0x01));
        }
        Algorithm::Legacy_KECCAK_256 => {
            ctx.algorithm = algorithm;
            ctx.state = State::Keccak(keccak_new(32, 0x01));
        }
        Algorithm::Legacy_KECCAK_384 => {
            ctx.algorithm = algorithm;
            ctx.state = State::Keccak(keccak_new(48, 0x01));
        }
        Algorithm::Legacy_KECCAK_512 => {
            ctx.algorithm = algorithm;
            ctx.state = State::Keccak(keccak_new(64, 0x01));
        }
        Algorithm::Insecure_MD5 => {
            ctx.algorithm = algorithm;
            ctx.state = State::Md5(md5_new());
        }
        Algorithm::Insecure_SHA1 => {
            ctx.algorithm = algorithm;
            ctx.state = State::Sha1(sha1_new());
        }
    }
    return;
}

// update appends data to ctx's hash state.
pub(crate) fn update(ctx: &mut Context, data: &[u8]) {
    match &mut ctx.state {
        State::Sha2_256(st) => sha256_update(st, data),
        State::Sha2_512(st) => sha512_update(st, data),
        State::Sha1(st) => sha1_update(st, data),
        State::Md5(st) => md5_update(st, data),
        State::Sm3(st) => sm3_update(st, data),
        State::Keccak(st) => keccak_update(st, data),
        State::Blake2b(st) => blake2b_update(st, data),
        State::Blake2s(st) => blake2s_update(st, data),
    }
    return;
}

// finalize writes the digest to hash and resets ctx.
pub(crate) fn finalize(ctx: &mut Context, hash: &mut [u8]) {
    match &mut ctx.state {
        State::Sha2_256(st) => sha256_final(st, hash),
        State::Sha2_512(st) => sha512_final(st, hash),
        State::Sha1(st) => sha1_final(st, hash),
        State::Md5(st) => md5_final(st, hash),
        State::Sm3(st) => sm3_final(st, hash),
        State::Keccak(st) => keccak_final(st, hash),
        State::Blake2b(st) => blake2b_final(st, hash),
        State::Blake2s(st) => blake2s_final(st, hash),
    }
    reset(ctx);
    return;
}

// clone copies other's complete state into ctx.
pub(crate) fn clone(ctx: &mut Context, other: &Context) {
    *ctx = *other;
    return;
}

// reset sanitizes ctx back to the empty state.
pub(crate) fn reset(ctx: &mut Context) {
    ctx.algorithm = Algorithm::Invalid;
    ctx.state = State::Sha1(empty_sha1());
    return;
}

// algorithm returns the algorithm selected for ctx.
pub(crate) fn algorithm(ctx: &Context) -> Algorithm {
    return ctx.algorithm;
}

// --------------------------------------------------------------------------- Byte-order helpers. ---------------------------------------------------------------------------

fn read_u32_be(data: &[u8], off: usize) -> u32 {
    let mut v: u32 = 0;
    let mut i = 0;
    while i < 4 {
        v = (v << 8) | (data[off + i] as u32);
        i += 1;
    }
    return v;
}

fn read_u32_le(data: &[u8], off: usize) -> u32 {
    let mut v: u32 = 0;
    let mut i = 0;
    while i < 4 {
        v |= (data[off + i] as u32) << (i * 8);
        i += 1;
    }
    return v;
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

fn read_u64_le(data: &[u8], off: usize) -> u64 {
    let mut v: u64 = 0;
    let mut i = 0;
    while i < 8 {
        v |= (data[off + i] as u64) << (i * 8);
        i += 1;
    }
    return v;
}

fn put_u32_be(dst: &mut [u8], off: usize, v: u32) {
    dst[off] = (v >> 24) as u8;
    dst[off + 1] = (v >> 16) as u8;
    dst[off + 2] = (v >> 8) as u8;
    dst[off + 3] = v as u8;
    return;
}

fn put_u32_le(dst: &mut [u8], off: usize, v: u32) {
    dst[off] = v as u8;
    dst[off + 1] = (v >> 8) as u8;
    dst[off + 2] = (v >> 16) as u8;
    dst[off + 3] = (v >> 24) as u8;
    return;
}

fn put_u64_be(dst: &mut [u8], off: usize, v: u64) {
    let mut i = 0;
    while i < 8 {
        dst[off + i] = (v >> ((7 - i) * 8)) as u8;
        i += 1;
    }
    return;
}

fn put_u64_le(dst: &mut [u8], off: usize, v: u64) {
    let mut i = 0;
    while i < 8 {
        dst[off + i] = (v >> (i * 8)) as u8;
        i += 1;
    }
    return;
}

// --------------------------------------------------------------------------- SHA-2. ---------------------------------------------------------------------------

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

fn sha256_new(md_bits: usize) -> Sha2_256 {
    let mut h = [0u32; 8];
    if md_bits == 224 {
        h[0] = 0xc1059ed8;
        h[1] = 0x367cd507;
        h[2] = 0x3070dd17;
        h[3] = 0xf70e5939;
        h[4] = 0xffc00b31;
        h[5] = 0x68581511;
        h[6] = 0x64f98fa7;
        h[7] = 0xbefa4fa4;
    } else {
        h[0] = 0x6a09e667;
        h[1] = 0xbb67ae85;
        h[2] = 0x3c6ef372;
        h[3] = 0xa54ff53a;
        h[4] = 0x510e527f;
        h[5] = 0x9b05688c;
        h[6] = 0x1f83d9ab;
        h[7] = 0x5be0cd19;
    }
    return Sha2_256 {
        h,
        block: [0u8; 64],
        bitlength: 0,
        length: 0,
        md_bits,
    };
}

fn sha512_new(md_bits: usize) -> Sha2_512 {
    let mut h = [0u64; 8];
    if md_bits == 256 {
        h[0] = 0x22312194fc2bf72c;
        h[1] = 0x9f555fa3c84c64c2;
        h[2] = 0x2393b86b6f53b151;
        h[3] = 0x963877195940eabd;
        h[4] = 0x96283ee2a88effe3;
        h[5] = 0xbe5e1e2553863992;
        h[6] = 0x2b0199fc2c85b8aa;
        h[7] = 0x0eb72ddc81c52ca2;
    } else if md_bits == 384 {
        h[0] = 0xcbbb9d5dc1059ed8;
        h[1] = 0x629a292a367cd507;
        h[2] = 0x9159015a3070dd17;
        h[3] = 0x152fecd8f70e5939;
        h[4] = 0x67332667ffc00b31;
        h[5] = 0x8eb44a8768581511;
        h[6] = 0xdb0c2e0d64f98fa7;
        h[7] = 0x47b5481dbefa4fa4;
    } else {
        h[0] = 0x6a09e667f3bcc908;
        h[1] = 0xbb67ae8584caa73b;
        h[2] = 0x3c6ef372fe94f82b;
        h[3] = 0xa54ff53a5f1d36f1;
        h[4] = 0x510e527fade682d1;
        h[5] = 0x9b05688c2b3e6c1f;
        h[6] = 0x1f83d9abfb41bd6b;
        h[7] = 0x5be0cd19137e2179;
    }
    return Sha2_512 {
        h,
        block: [0u8; 128],
        bitlength: 0,
        length: 0,
        md_bits,
    };
}

fn sha256_update(ctx: &mut Sha2_256, data: &[u8]) {
    ctx.length = ctx.length.wrapping_add(data.len() as u64);
    let mut rest = data;
    if ctx.bitlength > 0 {
        let off = ctx.bitlength;
        let room = 64 - off;
        let n = if rest.len() < room { rest.len() } else { room };
        let mut i = 0;
        while i < n {
            ctx.block[off + i] = rest[i];
            i += 1;
        }
        ctx.bitlength += n;
        if ctx.bitlength == 64 {
            let b = ctx.block;
            sha256_transf(ctx, &b);
            ctx.bitlength = 0;
        }
        rest = &rest[n..];
    }
    if rest.len() >= 64 {
        let n = rest.len() & !63;
        sha256_transf(ctx, &rest[..n]);
        rest = &rest[n..];
    }
    if !rest.is_empty() {
        let mut i = 0;
        while i < rest.len() {
            ctx.block[i] = rest[i];
            i += 1;
        }
        ctx.bitlength = rest.len();
    }
    return;
}

fn sha256_transf(ctx: &mut Sha2_256, data: &[u8]) {
    let mut w = [0u32; 64];
    let mut wv = [0u32; 8];
    let mut off = 0usize;
    while off + 64 <= data.len() {
        let mut i = 0;
        while i < 16 {
            w[i] = read_u32_be(data, off + i * 4);
            i += 1;
        }
        i = 16;
        while i < 64 {
            let x2 = w[i - 2];
            let x15 = w[i - 15];
            let s0 = x2.rotate_right(17) ^ x2.rotate_right(19) ^ (x2 >> 10);
            let s1 = x15.rotate_right(7) ^ x15.rotate_right(18) ^ (x15 >> 3);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
            i += 1;
        }
        i = 0;
        while i < 8 {
            wv[i] = ctx.h[i];
            i += 1;
        }
        i = 0;
        while i < 64 {
            let s1 = wv[4].rotate_right(6) ^ wv[4].rotate_right(11) ^ wv[4].rotate_right(25);
            let ch = (wv[4] & wv[5]) ^ (!wv[4] & wv[6]);
            let t1 = wv[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA256_K[i])
                .wrapping_add(w[i]);
            let s0 = wv[0].rotate_right(2) ^ wv[0].rotate_right(13) ^ wv[0].rotate_right(22);
            let maj = (wv[0] & wv[1]) ^ (wv[0] & wv[2]) ^ (wv[1] & wv[2]);
            let t2 = s0.wrapping_add(maj);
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
        off += 64;
    }
    return;
}

fn sha256_final(ctx: &mut Sha2_256, hash: &mut [u8]) {
    assert!(hash.len() * 8 >= ctx.md_bits);
    let length = ctx.length;
    let mut pad = [0u8; 128];
    pad[0] = 0x80;
    let rem = (length % 64) as usize;
    if rem < 56 {
        sha256_update(ctx, &pad[..56 - rem]);
    } else {
        sha256_update(ctx, &pad[..120 - rem]);
    }
    let bits = length.wrapping_mul(8);
    put_u64_be(&mut pad, 0, bits);
    sha256_update(ctx, &pad[..8]);
    assert!(ctx.bitlength == 0);
    let words = ctx.md_bits / 32;
    let mut i = 0;
    while i < words {
        put_u32_be(hash, i * 4, ctx.h[i]);
        i += 1;
    }
    return;
}

fn sha512_update(ctx: &mut Sha2_512, data: &[u8]) {
    ctx.length = ctx.length.wrapping_add(data.len() as u64);
    let mut rest = data;
    if ctx.bitlength > 0 {
        let off = ctx.bitlength;
        let room = 128 - off;
        let n = if rest.len() < room { rest.len() } else { room };
        let mut i = 0;
        while i < n {
            ctx.block[off + i] = rest[i];
            i += 1;
        }
        ctx.bitlength += n;
        if ctx.bitlength == 128 {
            let b = ctx.block;
            sha512_transf(ctx, &b);
            ctx.bitlength = 0;
        }
        rest = &rest[n..];
    }
    if rest.len() >= 128 {
        let n = rest.len() & !127;
        sha512_transf(ctx, &rest[..n]);
        rest = &rest[n..];
    }
    if !rest.is_empty() {
        let mut i = 0;
        while i < rest.len() {
            ctx.block[i] = rest[i];
            i += 1;
        }
        ctx.bitlength = rest.len();
    }
    return;
}

fn sha512_transf(ctx: &mut Sha2_512, data: &[u8]) {
    let mut w = [0u64; 80];
    let mut wv = [0u64; 8];
    let mut off = 0usize;
    while off + 128 <= data.len() {
        let mut i = 0;
        while i < 16 {
            w[i] = read_u64_be(data, off + i * 8);
            i += 1;
        }
        i = 16;
        while i < 80 {
            let x2 = w[i - 2];
            let x15 = w[i - 15];
            let s0 = x2.rotate_right(19) ^ x2.rotate_right(61) ^ (x2 >> 6);
            let s1 = x15.rotate_right(1) ^ x15.rotate_right(8) ^ (x15 >> 7);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
            i += 1;
        }
        i = 0;
        while i < 8 {
            wv[i] = ctx.h[i];
            i += 1;
        }
        i = 0;
        while i < 80 {
            let s1 = wv[4].rotate_right(14) ^ wv[4].rotate_right(18) ^ wv[4].rotate_right(41);
            let ch = (wv[4] & wv[5]) ^ (!wv[4] & wv[6]);
            let t1 = wv[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA512_K[i])
                .wrapping_add(w[i]);
            let s0 = wv[0].rotate_right(28) ^ wv[0].rotate_right(34) ^ wv[0].rotate_right(39);
            let maj = (wv[0] & wv[1]) ^ (wv[0] & wv[2]) ^ (wv[1] & wv[2]);
            let t2 = s0.wrapping_add(maj);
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
        off += 128;
    }
    return;
}

fn sha512_final(ctx: &mut Sha2_512, hash: &mut [u8]) {
    assert!(hash.len() * 8 >= ctx.md_bits);
    let length = ctx.length;
    let mut pad = [0u8; 128];
    pad[0] = 0x80;
    let rem = (length % 128) as usize;
    if rem < 112 {
        sha512_update(ctx, &pad[..112 - rem]);
    } else {
        sha512_update(ctx, &pad[..240 - rem]);
    }
    let hi = length >> 61;
    let lo = length.wrapping_mul(8);
    put_u64_be(&mut pad, 0, hi);
    put_u64_be(&mut pad, 8, lo);
    sha512_update(ctx, &pad[..16]);
    assert!(ctx.bitlength == 0);
    let words = ctx.md_bits / 64;
    let mut i = 0;
    while i < words {
        put_u64_be(hash, i * 8, ctx.h[i]);
        i += 1;
    }
    return;
}

// --------------------------------------------------------------------------- SHA-1. ---------------------------------------------------------------------------

fn sha1_new() -> Sha1 {
    return Sha1 {
        h: [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0],
        block: [0u8; 64],
        bitlength: 0,
        length: 0,
    };
}

fn sha1_update(ctx: &mut Sha1, data: &[u8]) {
    ctx.length = ctx.length.wrapping_add(data.len() as u64);
    let mut rest = data;
    if ctx.bitlength > 0 {
        let off = ctx.bitlength;
        let room = 64 - off;
        let n = if rest.len() < room { rest.len() } else { room };
        let mut i = 0;
        while i < n {
            ctx.block[off + i] = rest[i];
            i += 1;
        }
        ctx.bitlength += n;
        if ctx.bitlength == 64 {
            let b = ctx.block;
            sha1_transf(ctx, &b);
            ctx.bitlength = 0;
        }
        rest = &rest[n..];
    }
    if rest.len() >= 64 {
        let n = rest.len() & !63;
        sha1_transf(ctx, &rest[..n]);
        rest = &rest[n..];
    }
    if !rest.is_empty() {
        let mut i = 0;
        while i < rest.len() {
            ctx.block[i] = rest[i];
            i += 1;
        }
        ctx.bitlength = rest.len();
    }
    return;
}

fn sha1_transf(ctx: &mut Sha1, data: &[u8]) {
    let mut w = [0u32; 80];
    let mut off = 0usize;
    while off + 64 <= data.len() {
        let mut i = 0;
        while i < 16 {
            w[i] = read_u32_be(data, off + i * 4);
            i += 1;
        }
        i = 16;
        while i < 80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
            i += 1;
        }
        let mut a = ctx.h[0];
        let mut b = ctx.h[1];
        let mut c = ctx.h[2];
        let mut d = ctx.h[3];
        let mut e = ctx.h[4];
        i = 0;
        while i < 80 {
            let f: u32;
            let k: u32;
            if i < 20 {
                f = (b & c) | (!b & d);
                k = 0x5a827999;
            } else if i < 40 {
                f = b ^ c ^ d;
                k = 0x6ed9eba1;
            } else if i < 60 {
                f = (b & c) | (b & d) | (c & d);
                k = 0x8f1bbcdc;
            } else {
                f = b ^ c ^ d;
                k = 0xca62c1d6;
            }
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(w[i]);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
            i += 1;
        }
        ctx.h[0] = ctx.h[0].wrapping_add(a);
        ctx.h[1] = ctx.h[1].wrapping_add(b);
        ctx.h[2] = ctx.h[2].wrapping_add(c);
        ctx.h[3] = ctx.h[3].wrapping_add(d);
        ctx.h[4] = ctx.h[4].wrapping_add(e);
        off += 64;
    }
    return;
}

fn sha1_final(ctx: &mut Sha1, hash: &mut [u8]) {
    assert!(hash.len() >= 20);
    let length = ctx.length;
    let mut pad = [0u8; 128];
    pad[0] = 0x80;
    let rem = (length % 64) as usize;
    if rem < 56 {
        sha1_update(ctx, &pad[..56 - rem]);
    } else {
        sha1_update(ctx, &pad[..120 - rem]);
    }
    let bits = length.wrapping_mul(8);
    put_u64_be(&mut pad, 0, bits);
    sha1_update(ctx, &pad[..8]);
    assert!(ctx.bitlength == 0);
    let mut i = 0;
    while i < 5 {
        put_u32_be(hash, i * 4, ctx.h[i]);
        i += 1;
    }
    return;
}

// --------------------------------------------------------------------------- MD5. ---------------------------------------------------------------------------

const MD5_K: [u32; 64] = [
    0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613, 0xfd469501,
    0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193, 0xa679438e, 0x49b40821,
    0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d, 0x02441453, 0xd8a1e681, 0xe7d3fbc8,
    0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed, 0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a,
    0xfffa3942, 0x8771f681, 0x6d9d6122, 0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70,
    0x289b7ec6, 0xeaa127fa, 0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665,
    0xf4292244, 0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
    0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb, 0xeb86d391,
];

const MD5_S: [u32; 64] = [
    7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9,
    14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10, 15,
    21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
];

fn md5_new() -> Md5 {
    return Md5 {
        h: [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476],
        block: [0u8; 64],
        bitlength: 0,
        length: 0,
    };
}

fn md5_update(ctx: &mut Md5, data: &[u8]) {
    ctx.length = ctx.length.wrapping_add(data.len() as u64);
    let mut rest = data;
    if ctx.bitlength > 0 {
        let off = ctx.bitlength;
        let room = 64 - off;
        let n = if rest.len() < room { rest.len() } else { room };
        let mut i = 0;
        while i < n {
            ctx.block[off + i] = rest[i];
            i += 1;
        }
        ctx.bitlength += n;
        if ctx.bitlength == 64 {
            let b = ctx.block;
            md5_transf(ctx, &b);
            ctx.bitlength = 0;
        }
        rest = &rest[n..];
    }
    if rest.len() >= 64 {
        let n = rest.len() & !63;
        md5_transf(ctx, &rest[..n]);
        rest = &rest[n..];
    }
    if !rest.is_empty() {
        let mut i = 0;
        while i < rest.len() {
            ctx.block[i] = rest[i];
            i += 1;
        }
        ctx.bitlength = rest.len();
    }
    return;
}

fn md5_transf(ctx: &mut Md5, data: &[u8]) {
    let mut m = [0u32; 16];
    let mut off = 0usize;
    while off + 64 <= data.len() {
        let mut i = 0;
        while i < 16 {
            m[i] = read_u32_le(data, off + i * 4);
            i += 1;
        }
        let mut a = ctx.h[0];
        let mut b = ctx.h[1];
        let mut c = ctx.h[2];
        let mut d = ctx.h[3];
        i = 0;
        while i < 64 {
            let f: u32;
            let g: usize;
            if i < 16 {
                f = (b & c) | (!b & d);
                g = i;
            } else if i < 32 {
                f = (d & b) | (!d & c);
                g = (5 * i + 1) % 16;
            } else if i < 48 {
                f = b ^ c ^ d;
                g = (3 * i + 5) % 16;
            } else {
                f = c ^ (b | !d);
                g = (7 * i) % 16;
            }
            let temp = d;
            let sum = a.wrapping_add(f).wrapping_add(MD5_K[i]).wrapping_add(m[g]);
            d = c;
            c = b;
            b = b.wrapping_add(sum.rotate_left(MD5_S[i]));
            a = temp;
            i += 1;
        }
        ctx.h[0] = ctx.h[0].wrapping_add(a);
        ctx.h[1] = ctx.h[1].wrapping_add(b);
        ctx.h[2] = ctx.h[2].wrapping_add(c);
        ctx.h[3] = ctx.h[3].wrapping_add(d);
        off += 64;
    }
    return;
}

fn md5_final(ctx: &mut Md5, hash: &mut [u8]) {
    assert!(hash.len() >= 16);
    let length = ctx.length;
    let mut pad = [0u8; 128];
    pad[0] = 0x80;
    let rem = (length % 64) as usize;
    if rem < 56 {
        md5_update(ctx, &pad[..56 - rem]);
    } else {
        md5_update(ctx, &pad[..120 - rem]);
    }
    let bits = length.wrapping_mul(8);
    put_u64_le(&mut pad, 0, bits);
    md5_update(ctx, &pad[..8]);
    assert!(ctx.bitlength == 0);
    let mut i = 0;
    while i < 4 {
        put_u32_le(hash, i * 4, ctx.h[i]);
        i += 1;
    }
    return;
}

// --------------------------------------------------------------------------- SM3. ---------------------------------------------------------------------------

fn sm3_new() -> Sm3 {
    return Sm3 {
        h: [
            0x7380166f, 0x4914b2b9, 0x172442d7, 0xda8a0600, 0xa96f30bc, 0x163138aa, 0xe38dee4d,
            0xb0fb0e4e,
        ],
        block: [0u8; 64],
        bitlength: 0,
        length: 0,
    };
}

fn sm3_update(ctx: &mut Sm3, data: &[u8]) {
    ctx.length = ctx.length.wrapping_add(data.len() as u64);
    let mut rest = data;
    if ctx.bitlength > 0 {
        let off = ctx.bitlength;
        let room = 64 - off;
        let n = if rest.len() < room { rest.len() } else { room };
        let mut i = 0;
        while i < n {
            ctx.block[off + i] = rest[i];
            i += 1;
        }
        ctx.bitlength += n;
        if ctx.bitlength == 64 {
            let b = ctx.block;
            sm3_transf(ctx, &b);
            ctx.bitlength = 0;
        }
        rest = &rest[n..];
    }
    if rest.len() >= 64 {
        let n = rest.len() & !63;
        sm3_transf(ctx, &rest[..n]);
        rest = &rest[n..];
    }
    if !rest.is_empty() {
        let mut i = 0;
        while i < rest.len() {
            ctx.block[i] = rest[i];
            i += 1;
        }
        ctx.bitlength = rest.len();
    }
    return;
}

fn sm3_p0(x: u32) -> u32 {
    return x ^ x.rotate_left(9) ^ x.rotate_left(17);
}

fn sm3_p1(x: u32) -> u32 {
    return x ^ x.rotate_left(15) ^ x.rotate_left(23);
}

fn sm3_transf(ctx: &mut Sm3, data: &[u8]) {
    let mut w = [0u32; 68];
    let mut wp = [0u32; 64];
    let mut off = 0usize;
    while off + 64 <= data.len() {
        let mut i = 0;
        while i < 16 {
            w[i] = read_u32_be(data, off + i * 4);
            i += 1;
        }
        i = 16;
        while i < 68 {
            let t = w[i - 16] ^ w[i - 9] ^ w[i - 3].rotate_left(15);
            w[i] = sm3_p1(t) ^ w[i - 13].rotate_left(7) ^ w[i - 6];
            i += 1;
        }
        i = 0;
        while i < 64 {
            wp[i] = w[i] ^ w[i + 4];
            i += 1;
        }
        let mut a = ctx.h[0];
        let mut b = ctx.h[1];
        let mut c = ctx.h[2];
        let mut d = ctx.h[3];
        let mut e = ctx.h[4];
        let mut f = ctx.h[5];
        let mut g = ctx.h[6];
        let mut h = ctx.h[7];
        let mut j = 0;
        while j < 64 {
            let t_j: u32 = if j < 16 { 0x79cc4519 } else { 0x7a879d8a };
            let a12 = a.rotate_left(12);
            let ss1 = a12
                .wrapping_add(e)
                .wrapping_add(t_j.rotate_left(j as u32))
                .rotate_left(7);
            let ss2 = ss1 ^ a12;
            let ff: u32;
            let gg: u32;
            if j < 16 {
                ff = a ^ b ^ c;
                gg = e ^ f ^ g;
            } else {
                ff = (a & b) | (a & c) | (b & c);
                gg = (e & f) | (!e & g);
            }
            let tt1 = ff.wrapping_add(d).wrapping_add(ss2).wrapping_add(wp[j]);
            let tt2 = gg.wrapping_add(h).wrapping_add(ss1).wrapping_add(w[j]);
            d = c;
            c = b.rotate_left(9);
            b = a;
            a = tt1;
            h = g;
            g = f.rotate_left(19);
            f = e;
            e = sm3_p0(tt2);
            j += 1;
        }
        ctx.h[0] ^= a;
        ctx.h[1] ^= b;
        ctx.h[2] ^= c;
        ctx.h[3] ^= d;
        ctx.h[4] ^= e;
        ctx.h[5] ^= f;
        ctx.h[6] ^= g;
        ctx.h[7] ^= h;
        off += 64;
    }
    return;
}

fn sm3_final(ctx: &mut Sm3, hash: &mut [u8]) {
    assert!(hash.len() >= 32);
    let length = ctx.length;
    let mut pad = [0u8; 128];
    pad[0] = 0x80;
    let rem = (length % 64) as usize;
    if rem < 56 {
        sm3_update(ctx, &pad[..56 - rem]);
    } else {
        sm3_update(ctx, &pad[..120 - rem]);
    }
    let bits = length.wrapping_mul(8);
    put_u64_be(&mut pad, 0, bits);
    sm3_update(ctx, &pad[..8]);
    assert!(ctx.bitlength == 0);
    let mut i = 0;
    while i < 8 {
        put_u32_be(hash, i * 4, ctx.h[i]);
        i += 1;
    }
    return;
}

// --------------------------------------------------------------------------- SHA-3 / legacy Keccak. ---------------------------------------------------------------------------

const KECCAK_RNDC: [u64; 24] = [
    0x0000000000000001,
    0x0000000000008082,
    0x800000000000808a,
    0x8000000080008000,
    0x000000000000808b,
    0x0000000080000001,
    0x8000000080008081,
    0x8000000000008009,
    0x000000000000008a,
    0x0000000000000088,
    0x0000000080008009,
    0x000000008000000a,
    0x000000008000808b,
    0x800000000000008b,
    0x8000000000008089,
    0x8000000000008003,
    0x8000000000008002,
    0x8000000000000080,
    0x000000000000800a,
    0x800000008000000a,
    0x8000000080008081,
    0x8000000000008080,
    0x0000000080000001,
    0x8000000080008008,
];

const KECCAK_ROTC: [u32; 24] = [
    1, 3, 6, 10, 15, 21, 28, 36, 45, 55, 2, 14, 27, 41, 56, 8, 25, 43, 62, 18, 39, 61, 20, 44,
];

const KECCAK_PILN: [usize; 24] = [
    10, 7, 11, 17, 18, 3, 5, 16, 8, 21, 24, 4, 15, 23, 19, 13, 12, 2, 20, 14, 22, 9, 6, 1,
];

fn keccak_new(mdlen: usize, dsbyte: u8) -> Keccak {
    return Keccak {
        st: [0u64; 25],
        pt: 0,
        rsiz: 200 - 2 * mdlen,
        mdlen,
        dsbyte,
    };
}

fn keccak_permute(st: &mut [u64; 25]) {
    let mut bc = [0u64; 5];
    let mut r = 0usize;
    while r < 24 {
        let mut i = 0;
        while i < 5 {
            bc[i] = st[i] ^ st[i + 5] ^ st[i + 10] ^ st[i + 15] ^ st[i + 20];
            i += 1;
        }
        i = 0;
        while i < 5 {
            let t = bc[(i + 4) % 5] ^ bc[(i + 1) % 5].rotate_left(1);
            let mut j = 0;
            while j < 25 {
                st[j + i] ^= t;
                j += 5;
            }
            i += 1;
        }
        let mut t = st[1];
        i = 0;
        while i < 24 {
            let j = KECCAK_PILN[i];
            bc[0] = st[j];
            st[j] = t.rotate_left(KECCAK_ROTC[i]);
            t = bc[0];
            i += 1;
        }
        let mut j = 0;
        while j < 25 {
            let mut i = 0;
            while i < 5 {
                bc[i] = st[j + i];
                i += 1;
            }
            i = 0;
            while i < 5 {
                st[j + i] ^= !bc[(i + 1) % 5] & bc[(i + 2) % 5];
                i += 1;
            }
            j += 5;
        }
        st[0] ^= KECCAK_RNDC[r];
        r += 1;
    }
    return;
}

fn keccak_xor_byte(st: &mut [u64; 25], index: usize, value: u8) {
    let lane = index / 8;
    let shift = (index % 8) * 8;
    st[lane] ^= (value as u64) << shift;
    return;
}

fn keccak_get_byte(st: &[u64; 25], index: usize) -> u8 {
    let lane = index / 8;
    let shift = (index % 8) * 8;
    return (st[lane] >> shift) as u8;
}

fn keccak_update(ctx: &mut Keccak, data: &[u8]) {
    let mut j = ctx.pt;
    let mut i = 0;
    while i < data.len() {
        keccak_xor_byte(&mut ctx.st, j, data[i]);
        j += 1;
        if j >= ctx.rsiz {
            keccak_permute(&mut ctx.st);
            j = 0;
        }
        i += 1;
    }
    ctx.pt = j;
    return;
}

fn keccak_final(ctx: &mut Keccak, hash: &mut [u8]) {
    assert!(hash.len() >= ctx.mdlen);
    keccak_xor_byte(&mut ctx.st, ctx.pt, ctx.dsbyte);
    keccak_xor_byte(&mut ctx.st, ctx.rsiz - 1, 0x80);
    keccak_permute(&mut ctx.st);
    let mut i = 0;
    while i < ctx.mdlen {
        hash[i] = keccak_get_byte(&ctx.st, i);
        i += 1;
    }
    return;
}

// --------------------------------------------------------------------------- BLAKE2b and BLAKE2s (unkeyed). ---------------------------------------------------------------------------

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

const BLAKE2S_IV: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

const BLAKE2_SIGMA: [[usize; 16]; 12] = [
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

fn blake2b_new(size: usize) -> Blake2b {
    let mut p = [0u8; 128];
    p[0] = size as u8;
    p[2] = 1;
    p[3] = 1;
    let mut h = [0u64; 8];
    let mut i = 0;
    while i < 8 {
        h[i] = BLAKE2B_IV[i] ^ read_u64_le(&p, i * 8);
        i += 1;
    }
    return Blake2b {
        h,
        t: [0u64; 2],
        f: [0u64; 2],
        x: [0u8; 128],
        nx: 0,
        size: size as u8,
    };
}

fn blake2b_g(v: &mut [u64; 16], a: usize, b: usize, c: usize, d: usize, x: u64, y: u64) {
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

fn blake2b_blocks(ctx: &mut Blake2b, p: &[u8]) {
    let mut off = 0usize;
    while off + 128 <= p.len() {
        ctx.t[0] = ctx.t[0].wrapping_add(128);
        if ctx.t[0] < 128 {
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
            let s = BLAKE2_SIGMA[round];
            blake2b_g(&mut v, 0, 4, 8, 12, m[s[0]], m[s[1]]);
            blake2b_g(&mut v, 1, 5, 9, 13, m[s[2]], m[s[3]]);
            blake2b_g(&mut v, 2, 6, 10, 14, m[s[4]], m[s[5]]);
            blake2b_g(&mut v, 3, 7, 11, 15, m[s[6]], m[s[7]]);
            blake2b_g(&mut v, 0, 5, 10, 15, m[s[8]], m[s[9]]);
            blake2b_g(&mut v, 1, 6, 11, 12, m[s[10]], m[s[11]]);
            blake2b_g(&mut v, 2, 7, 8, 13, m[s[12]], m[s[13]]);
            blake2b_g(&mut v, 3, 4, 9, 14, m[s[14]], m[s[15]]);
            round += 1;
        }
        i = 0;
        while i < 8 {
            ctx.h[i] ^= v[i] ^ v[i + 8];
            i += 1;
        }
        off += 128;
    }
    return;
}

fn blake2b_update(ctx: &mut Blake2b, data: &[u8]) {
    let mut p = data;
    let left = 128 - ctx.nx;
    if p.len() > left {
        let mut i = 0;
        while i < left {
            ctx.x[ctx.nx + i] = p[i];
            i += 1;
        }
        p = &p[left..];
        let b = ctx.x;
        blake2b_blocks(ctx, &b);
        ctx.nx = 0;
    }
    if p.len() > 128 {
        let mut n = p.len() & !127;
        if n == p.len() {
            n -= 128;
        }
        blake2b_blocks(ctx, &p[..n]);
        p = &p[n..];
    }
    let n = if p.len() < 128 - ctx.nx {
        p.len()
    } else {
        128 - ctx.nx
    };
    let mut i = 0;
    while i < n {
        ctx.x[ctx.nx + i] = p[i];
        i += 1;
    }
    ctx.nx += n;
    return;
}

fn blake2b_final(ctx: &mut Blake2b, hash: &mut [u8]) {
    assert!(hash.len() >= ctx.size as usize);
    let dec = 128u64.wrapping_sub(ctx.nx as u64);
    if ctx.t[0] < dec {
        ctx.t[1] = ctx.t[1].wrapping_sub(1);
    }
    ctx.t[0] = ctx.t[0].wrapping_sub(dec);
    ctx.f[0] = u64::MAX;
    let mut i = ctx.nx;
    while i < 128 {
        ctx.x[i] = 0;
        i += 1;
    }
    let b = ctx.x;
    blake2b_blocks(ctx, &b);
    let mut dst = [0u8; 64];
    i = 0;
    while i < 8 {
        put_u64_le(&mut dst, i * 8, ctx.h[i]);
        i += 1;
    }
    i = 0;
    while i < ctx.size as usize {
        hash[i] = dst[i];
        i += 1;
    }
    return;
}

fn blake2s_new(size: usize) -> Blake2s {
    let mut p = [0u8; 64];
    p[0] = size as u8;
    p[2] = 1;
    p[3] = 1;
    let mut h = [0u32; 8];
    let mut i = 0;
    while i < 8 {
        h[i] = BLAKE2S_IV[i] ^ read_u32_le(&p, i * 4);
        i += 1;
    }
    return Blake2s {
        h,
        t: [0u32; 2],
        f: [0u32; 2],
        x: [0u8; 64],
        nx: 0,
        size: size as u8,
    };
}

fn blake2s_g(v: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize, x: u32, y: u32) {
    v[a] = v[a].wrapping_add(v[b]).wrapping_add(x);
    v[d] = (v[d] ^ v[a]).rotate_right(16);
    v[c] = v[c].wrapping_add(v[d]);
    v[b] = (v[b] ^ v[c]).rotate_right(12);
    v[a] = v[a].wrapping_add(v[b]).wrapping_add(y);
    v[d] = (v[d] ^ v[a]).rotate_right(8);
    v[c] = v[c].wrapping_add(v[d]);
    v[b] = (v[b] ^ v[c]).rotate_right(7);
    return;
}

fn blake2s_blocks(ctx: &mut Blake2s, p: &[u8]) {
    let mut off = 0usize;
    while off + 64 <= p.len() {
        ctx.t[0] = ctx.t[0].wrapping_add(64);
        if ctx.t[0] < 64 {
            ctx.t[1] = ctx.t[1].wrapping_add(1);
        }
        let mut v = [0u32; 16];
        let mut i = 0;
        while i < 8 {
            v[i] = ctx.h[i];
            i += 1;
        }
        v[8] = BLAKE2S_IV[0];
        v[9] = BLAKE2S_IV[1];
        v[10] = BLAKE2S_IV[2];
        v[11] = BLAKE2S_IV[3];
        v[12] = BLAKE2S_IV[4] ^ ctx.t[0];
        v[13] = BLAKE2S_IV[5] ^ ctx.t[1];
        v[14] = BLAKE2S_IV[6] ^ ctx.f[0];
        v[15] = BLAKE2S_IV[7] ^ ctx.f[1];
        let mut m = [0u32; 16];
        i = 0;
        while i < 16 {
            m[i] = read_u32_le(p, off + i * 4);
            i += 1;
        }
        let mut round = 0;
        while round < 10 {
            let s = BLAKE2_SIGMA[round];
            blake2s_g(&mut v, 0, 4, 8, 12, m[s[0]], m[s[1]]);
            blake2s_g(&mut v, 1, 5, 9, 13, m[s[2]], m[s[3]]);
            blake2s_g(&mut v, 2, 6, 10, 14, m[s[4]], m[s[5]]);
            blake2s_g(&mut v, 3, 7, 11, 15, m[s[6]], m[s[7]]);
            blake2s_g(&mut v, 0, 5, 10, 15, m[s[8]], m[s[9]]);
            blake2s_g(&mut v, 1, 6, 11, 12, m[s[10]], m[s[11]]);
            blake2s_g(&mut v, 2, 7, 8, 13, m[s[12]], m[s[13]]);
            blake2s_g(&mut v, 3, 4, 9, 14, m[s[14]], m[s[15]]);
            round += 1;
        }
        i = 0;
        while i < 8 {
            ctx.h[i] ^= v[i] ^ v[i + 8];
            i += 1;
        }
        off += 64;
    }
    return;
}

fn blake2s_update(ctx: &mut Blake2s, data: &[u8]) {
    let mut p = data;
    let left = 64 - ctx.nx;
    if p.len() > left {
        let mut i = 0;
        while i < left {
            ctx.x[ctx.nx + i] = p[i];
            i += 1;
        }
        p = &p[left..];
        let b = ctx.x;
        blake2s_blocks(ctx, &b);
        ctx.nx = 0;
    }
    if p.len() > 64 {
        let mut n = p.len() & !63;
        if n == p.len() {
            n -= 64;
        }
        blake2s_blocks(ctx, &p[..n]);
        p = &p[n..];
    }
    let n = if p.len() < 64 - ctx.nx {
        p.len()
    } else {
        64 - ctx.nx
    };
    let mut i = 0;
    while i < n {
        ctx.x[ctx.nx + i] = p[i];
        i += 1;
    }
    ctx.nx += n;
    return;
}

fn blake2s_final(ctx: &mut Blake2s, hash: &mut [u8]) {
    assert!(hash.len() >= ctx.size as usize);
    let dec = 64u32.wrapping_sub(ctx.nx as u32);
    if ctx.t[0] < dec {
        ctx.t[1] = ctx.t[1].wrapping_sub(1);
    }
    ctx.t[0] = ctx.t[0].wrapping_sub(dec);
    ctx.f[0] = u32::MAX;
    let mut i = ctx.nx;
    while i < 64 {
        ctx.x[i] = 0;
        i += 1;
    }
    let b = ctx.x;
    blake2s_blocks(ctx, &b);
    let mut dst = [0u8; 32];
    i = 0;
    while i < 8 {
        put_u32_le(&mut dst, i * 4, ctx.h[i]);
        i += 1;
    }
    i = 0;
    while i < ctx.size as usize {
        hash[i] = dst[i];
        i += 1;
    }
    return;
}

pub(crate) fn hash_bytes_to_buffer<'a>(
    algorithm: Algorithm,
    data: &[u8],
    hash: &'a mut [u8],
) -> &'a [u8] {
    let n = digest_size(algorithm);
    assert!(hash.len() >= n, "crypto/hash: destination too small");
    let mut ctx = empty_context();
    init(&mut ctx, algorithm);
    update(&mut ctx, data);
    finalize(&mut ctx, &mut hash[..n]);
    return &hash[..n];
}

// hash_into writes the digest of data into the exact digest-sized slice hash.
pub(crate) fn hash_into(algorithm: Algorithm, data: &[u8], hash: &mut [u8]) {
    let n = digest_size(algorithm);
    assert!(hash.len() == n, "crypto/hash: invalid destination size");
    let mut ctx = empty_context();
    init(&mut ctx, algorithm);
    update(&mut ctx, data);
    finalize(&mut ctx, hash);
    return;
}
