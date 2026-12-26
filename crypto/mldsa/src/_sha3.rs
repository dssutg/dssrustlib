// ROUNDS is the number of Keccak-f[1600] rounds.
pub(crate) const ROUNDS: i32 = 24;

// RATE_128 is the SHAKE128 sponge rate in bytes.
pub(crate) const RATE_128: usize = 1344 / 8;
// RATE_256 is the SHA3-256 / SHAKE256 sponge rate in bytes.
pub(crate) const RATE_256: usize = 1088 / 8;

// DS_SHA3 is the SHA-3 domain separation byte.
pub(crate) const DS_SHA3: u8 = 0x06;
// DS_SHAKE is the SHAKE domain separation byte.
const DS_SHAKE: u8 = 0x1f;
// DS_CSHAKE is the cSHAKE domain separation byte.
const DS_CSHAKE: u8 = 0x04;

// Context is the Keccak sponge state shared by the SHA3 and SHAKE helpers.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Context {
    // st is the 1600-bit Keccak state as 25 little-endian lanes.
    pub(crate) st: [u64; 25],
    // pt is the current absorb/squeeze byte offset into the rate block.
    pub(crate) pt: usize,
    // rsiz is the sponge rate in bytes (200 - 2 * mdlen).
    pub(crate) rsiz: usize,
    // mdlen is the digest/output length in bytes.
    pub(crate) mdlen: usize,
    // keccak_round_start is the first permutation round to run.
    pub(crate) keccak_round_start: i32,
    // dsbyte is the domain separation / padding byte.
    pub(crate) dsbyte: u8,
    // is_initialized is true after init and false after reset.
    pub(crate) is_initialized: bool,
    // is_finalized is true after the sponge enters squeeze mode.
    pub(crate) is_finalized: bool,
}

impl Default for Context {
    fn default() -> Context {
        return Context {
            st: [0u64; 25],
            pt: 0,
            rsiz: 0,
            mdlen: 0,
            keccak_round_start: 0,
            dsbyte: 0,
            is_initialized: false,
            is_finalized: false,
        };
    }
}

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

// xor_byte XORs one byte into the sponge state at byte index.
fn xor_byte(ctx: &mut Context, index: usize, value: u8) {
    let lane = index / 8;
    let shift = ((index % 8) * 8) as u32;
    ctx.st[lane] ^= (value as u64) << shift;
    return;
}

// get_byte reads one sponge byte from the state at byte index.
fn get_byte(ctx: &Context, index: usize) -> u8 {
    let lane = index / 8;
    let shift = ((index % 8) * 8) as u32;
    return ((ctx.st[lane] >> shift) & 0xff) as u8;
}

// keccak_permute applies Keccak-f[1600] starting at starting_round.
fn keccak_permute(st: &mut [u64; 25], starting_round: i32) {
    assert!(
        (0..=23).contains(&starting_round),
        "crypto/sha3: invalid Keccak permutation starting round"
    );

    let mut bc = [0u64; 5];
    let mut r = starting_round;
    while r < ROUNDS {
        // theta
        let mut i = 0usize;
        while i < 5 {
            bc[i] = st[i] ^ st[i + 5] ^ st[i + 10] ^ st[i + 15] ^ st[i + 20];
            i += 1;
        }
        i = 0;
        while i < 5 {
            let t = bc[(i + 4) % 5] ^ bc[(i + 1) % 5].rotate_left(1);
            let mut j = 0usize;
            while j < 25 {
                st[j + i] ^= t;
                j += 5;
            }
            i += 1;
        }

        // rho pi
        let mut t = st[1];
        i = 0;
        while i < 24 {
            let j = KECCAK_PILN[i];
            let saved = st[j];
            st[j] = t.rotate_left(KECCAK_ROTC[i]);
            t = saved;
            i += 1;
        }

        // chi
        let mut j = 0usize;
        while j < 25 {
            i = 0;
            while i < 5 {
                bc[i] = st[j + i];
                i += 1;
            }
            i = 0;
            while i < 5 {
                st[j + i] ^= (!bc[(i + 1) % 5]) & bc[(i + 2) % 5];
                i += 1;
            }
            j += 5;
        }

        // iota
        st[0] ^= KECCAK_RNDC[r as usize];
        r += 1;
    }
    return;
}

// init prepares the sponge state for the configured mdlen and dsbyte.
pub(crate) fn init(ctx: &mut Context) {
    let mut i = 0usize;
    while i < 25 {
        ctx.st[i] = 0;
        i += 1;
    }
    ctx.rsiz = 200 - 2 * ctx.mdlen;
    ctx.pt = 0;
    ctx.keccak_round_start = 0;
    ctx.is_initialized = true;
    ctx.is_finalized = false;
    return;
}

// update absorbs data into the sponge.
pub(crate) fn update(ctx: &mut Context, data: &[u8]) {
    assert!(ctx.is_initialized, "crypto/sha3: context not initialized");
    assert!(!ctx.is_finalized, "crypto/sha3: context already finalized");

    let mut j = ctx.pt;
    let mut i = 0usize;
    while i < data.len() {
        xor_byte(ctx, j, data[i]);
        j += 1;
        if j >= ctx.rsiz {
            let start = ctx.keccak_round_start;
            keccak_permute(&mut ctx.st, start);
            j = 0;
        }
        i += 1;
    }
    ctx.pt = j;
    return;
}

// finalize pads, permutes, and writes the digest into hash. When finalize_clone is true the operation works on a copy and leaves ctx untouched; otherwise ctx is reset afterwards.
pub(crate) fn finalize(ctx: &mut Context, hash: &mut [u8], finalize_clone: bool) {
    assert!(ctx.is_initialized, "crypto/sha3: context not initialized");
    assert!(
        hash.len() >= ctx.mdlen,
        "crypto/sha3: invalid destination digest size"
    );

    if finalize_clone {
        let mut tmp = *ctx;
        finalize_in_place(&mut tmp, hash);
        reset(&mut tmp);
        return;
    }
    finalize_in_place(ctx, hash);
    reset(ctx);
    return;
}

// finalize_in_place pads and squeezes the digest into hash.
fn finalize_in_place(ctx: &mut Context, hash: &mut [u8]) {
    xor_byte(ctx, ctx.pt, ctx.dsbyte);
    let last = ctx.rsiz - 1;
    xor_byte(ctx, last, 0x80);
    let start = ctx.keccak_round_start;
    keccak_permute(&mut ctx.st, start);
    let mut i = 0usize;
    while i < ctx.mdlen {
        hash[i] = get_byte(ctx, i);
        i += 1;
    }
    return;
}

// shake_xof switches the sponge from absorption to unlimited squeezing.
pub(crate) fn shake_xof(ctx: &mut Context) {
    assert!(ctx.is_initialized, "crypto/sha3: context not initialized");
    assert!(!ctx.is_finalized, "crypto/sha3: context already finalized");

    xor_byte(ctx, ctx.pt, ctx.dsbyte);
    let last = ctx.rsiz - 1;
    xor_byte(ctx, last, 0x80);
    let start = ctx.keccak_round_start;
    keccak_permute(&mut ctx.st, start);
    ctx.pt = 0;
    ctx.is_finalized = true;
    return;
}

// shake_out squeezes bytes from the finalized sponge.
pub(crate) fn shake_out(ctx: &mut Context, hash: &mut [u8]) {
    assert!(ctx.is_initialized, "crypto/sha3: context not initialized");
    assert!(ctx.is_finalized, "crypto/sha3: context not finalized");

    let mut j = ctx.pt;
    let mut i = 0usize;
    while i < hash.len() {
        if j >= ctx.rsiz {
            let start = ctx.keccak_round_start;
            keccak_permute(&mut ctx.st, start);
            j = 0;
        }
        hash[i] = get_byte(ctx, j);
        j += 1;
        i += 1;
    }
    ctx.pt = j;
    return;
}

// clone copies other's complete state into ctx.
pub(crate) fn clone(ctx: &mut Context, other: &Context) {
    *ctx = *other;
    return;
}

// reset clears an initialized context back to the default state.
pub(crate) fn reset(ctx: &mut Context) {
    if !ctx.is_initialized {
        return;
    }
    *ctx = Context::default();
    return;
}

// rate_cshake returns the cSHAKE rate for the given security strength.
fn rate_cshake(sec_strength: usize) -> usize {
    if sec_strength == 128 {
        return RATE_128;
    }
    if sec_strength == 256 {
        return RATE_256;
    }
    panic!("crypto/sha3: invalid security strength");
}

// init_cshake initializes SHAKE/cSHAKE for the given security strength.
pub(crate) fn init_cshake(ctx: &mut Context, n: &[u8], s: &[u8], sec_strength: usize) {
    ctx.mdlen = sec_strength / 8;

    // No domain separator is equivalent to vanilla SHAKE.
    if n.is_empty() && s.is_empty() {
        ctx.dsbyte = DS_SHAKE;
        init(ctx);
        return;
    }

    ctx.dsbyte = DS_CSHAKE;
    init(ctx);
    let x_strings: [&[u8]; 2] = [n, s];
    bytepad(ctx, &x_strings, rate_cshake(sec_strength));
    return;
}

// bytepad implements SP 800-185 bytepad(X, w).
fn bytepad(ctx: &mut Context, x_strings: &[&[u8]], w: usize) {
    let mut z_hi: u64 = 0;
    let mut z_lo: u64 = left_right_encode(ctx, 0, w as u64, true);

    let mut idx = 0usize;
    while idx < x_strings.len() {
        let x = x_strings[idx];
        let encoded = encode_string(ctx, x);
        let hi = encoded.0;
        let lo = encoded.1;

        let sum_lo: u128 = (z_lo as u128) + (lo as u128);
        let new_lo = sum_lo as u64;
        let carry_lo = (sum_lo >> 64) as u64;
        let sum_hi: u128 = (z_hi as u128) + (hi as u128) + (carry_lo as u128);
        let new_hi = sum_hi as u64;
        let carry = (sum_hi >> 64) as u64;
        z_lo = new_lo;
        z_hi = new_hi;

        assert!(carry == 0, "crypto/sha3: bytepad input length overflow");
        idx += 1;
    }

    let z_len: u128 = ((z_hi as u128) << 64) | (z_lo as u128);
    let z_rem = (z_len % (w as u128)) as usize;
    if z_rem != 0 {
        let pad_len = w - z_rem;
        let zeros = [0u8; RATE_128];
        update(ctx, &zeros[..pad_len]);
    }
    return;
}

// encode_string absorbs left_encode(len(s) * 8) || s and returns the encoded byte length as a 128-bit (hi, lo) pair for bytepad's length accounting.
fn encode_string(ctx: &mut Context, s: &[u8]) -> (u64, u64) {
    let l = encode_byte_len(ctx, s.len(), true);
    update(ctx, s);
    let total: u128 = (l as u128) + (s.len() as u128);
    let hi = (total >> 64) as u64;
    let lo = total as u64;
    return (hi, lo);
}

// encode_byte_len absorbs left/right_encode(l * 8).
fn encode_byte_len(ctx: &mut Context, l: usize, is_left: bool) -> u64 {
    let value: u128 = (l as u128) * 8;
    let hi = (value >> 64) as u64;
    let lo = value as u64;
    return left_right_encode(ctx, hi, lo, is_left);
}

// left_right_encode absorbs SP 800-185 left_encode(x) or right_encode(x) for the 128-bit value hi << 64 | lo and returns the number of bytes written.
fn left_right_encode(ctx: &mut Context, hi: u64, lo: u64, is_left: bool) -> u64 {
    const HI_OFFSET: usize = 1;
    const LO_OFFSET: usize = HI_OFFSET + 8;
    const RIGHT_OFFSET: usize = LO_OFFSET + 8;
    const BUF_LEN: usize = RIGHT_OFFSET + 1;

    let mut buf = [0u8; BUF_LEN];
    let hi_bytes = hi.to_be_bytes();
    let lo_bytes = lo.to_be_bytes();
    let mut i = 0usize;
    while i < 8 {
        buf[HI_OFFSET + i] = hi_bytes[i];
        buf[LO_OFFSET + i] = lo_bytes[i];
        i += 1;
    }

    // Strip leading 0x00 bytes; minimum size is 1, not 0.
    let mut off = HI_OFFSET;
    while off < RIGHT_OFFSET - 1 {
        if buf[off] != 0 {
            break;
        }
        off += 1;
    }
    let n = (RIGHT_OFFSET - off) as u8;

    let start: usize;
    let end: usize;
    if is_left {
        buf[off - 1] = n;
        start = off - 1;
        end = RIGHT_OFFSET;
    } else {
        buf[RIGHT_OFFSET] = n;
        start = off;
        end = BUF_LEN;
    }

    update(ctx, &buf[start..end]);
    return (end - start) as u64;
}
