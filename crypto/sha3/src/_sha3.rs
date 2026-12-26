// ROUNDS is the number of Keccak-f[1600] rounds.
pub(crate) const ROUNDS: i32 = 24;

// RATE_128 is the SHAKE128 sponge rate in bytes (only used by shake).
#[allow(dead_code)]
pub(crate) const RATE_128: usize = 1344 / 8;
// RATE_224 is the SHA3-224 / Keccak-224 sponge rate in bytes.
pub(crate) const RATE_224: usize = 1152 / 8;
// RATE_256 is the SHA3-256 / Keccak-256 sponge rate in bytes.
pub(crate) const RATE_256: usize = 1088 / 8;
// RATE_384 is the SHA3-384 / Keccak-384 sponge rate in bytes.
pub(crate) const RATE_384: usize = 832 / 8;
// RATE_512 is the SHA3-512 / Keccak-512 sponge rate in bytes.
pub(crate) const RATE_512: usize = 576 / 8;

// DS_KECCAK is the legacy Keccak domain-separation byte.
#[allow(dead_code)]
pub(crate) const DS_KECCAK: u8 = 0x01;
// DS_SHA3 is the SHA3 domain-separation byte.
pub(crate) const DS_SHA3: u8 = 0x06;
// DS_SHAKE is the SHAKE domain-separation byte.
#[allow(dead_code)]
pub(crate) const DS_SHAKE: u8 = 0x1f;

/// Context is the Keccak sponge state shared by the SHA3/SHAKE families.
#[derive(Clone, Copy, Debug)]
pub struct Context {
    /// st is the 1600-bit Keccak state as 25 little-endian lanes.
    pub st: [u64; 25],
    /// pt is the current absorb/squeeze byte offset into the rate block.
    pub pt: usize,
    /// rsiz is the sponge rate in bytes (`200 - 2 * mdlen`).
    pub rsiz: usize,
    /// mdlen is the digest length in bytes.
    pub mdlen: usize,
    /// keccak_round_start is the first permutation round (0 for SHA3, 12 for reduced-round TurboSHAKE).
    pub keccak_round_start: i32,
    /// dsbyte is the domain-separation/padding byte XORed after the message.
    pub dsbyte: u8,
    /// is_initialized is true after init and false after reset.
    pub is_initialized: bool,
    /// is_finalized is true after the sponge has entered the squeeze phase.
    pub is_finalized: bool,
}

impl Default for Context {
    fn default() -> Self {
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

// xor_byte XORs one message/padding byte into the sponge state at byte index.
fn xor_byte(st: &mut [u64; 25], byte_index: usize, value: u8) {
    let lane = byte_index / 8;
    let shift = (byte_index % 8) * 8;
    st[lane] ^= (value as u64) << shift;
    return;
}

// get_byte reads one sponge byte from the state at byte index.
fn get_byte(st: &[u64; 25], byte_index: usize) -> u8 {
    let lane = byte_index / 8;
    let shift = (byte_index % 8) * 8;
    return (st[lane] >> shift) as u8;
}

// keccak_permute applies Keccak-f[1600] starting at `starting_round`, which supports reduced-round variants such as TurboSHAKE and Keccak-p[1600,12].
pub(crate) fn keccak_permute(st: &mut [u64; 25], starting_round: i32) {
    assert!(
        (0..=23).contains(&starting_round),
        "crypto/sha3: invalid Keccak permutation starting round"
    );

    let mut bc = [0u64; 5];
    let mut r = starting_round as usize;

    while r < ROUNDS as usize {
        // theta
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

        // rho pi
        let mut t = st[1];
        i = 0;
        while i < 24 {
            let j = KECCAK_PILN[i];
            bc[0] = st[j];
            st[j] = t.rotate_left(KECCAK_ROTC[i]);
            t = bc[0];
            i += 1;
        }

        // chi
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

        // iota
        st[0] ^= KECCAK_RNDC[r];
        r += 1;
    }
    return;
}

// init prepares the sponge state for the configured mdlen/dsbyte.
pub(crate) fn init(ctx: &mut Context) {
    let mut i = 0;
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
    assert!(ctx.is_initialized);
    assert!(!ctx.is_finalized);

    let mut j = ctx.pt;
    let mut i = 0;
    while i < data.len() {
        xor_byte(&mut ctx.st, j, data[i]);
        j += 1;
        if j >= ctx.rsiz {
            keccak_permute(&mut ctx.st, ctx.keccak_round_start);
            j = 0;
        }
        i += 1;
    }
    ctx.pt = j;
    return;
}

// final pads, permutes, and writes the digest into hash. When finalize_clone is true the operation works on a copy and leaves ctx untouched; otherwise ctx is reset afterwards.
pub(crate) fn finalize(ctx: &mut Context, hash: &mut [u8], finalize_clone: bool) {
    assert!(ctx.is_initialized);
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

fn finalize_in_place(ctx: &mut Context, hash: &mut [u8]) {
    xor_byte(&mut ctx.st, ctx.pt, ctx.dsbyte);
    xor_byte(&mut ctx.st, ctx.rsiz - 1, 0x80);
    keccak_permute(&mut ctx.st, ctx.keccak_round_start);
    let mut i = 0;
    while i < ctx.mdlen {
        hash[i] = get_byte(&ctx.st, i);
        i += 1;
    }
    return;
}

// clone copies other's complete state into ctx.
pub(crate) fn clone(ctx: &mut Context, other: &Context) {
    *ctx = *other;
    return;
}

// reset sanitizes the context. Calling reset on an uninitialized context is a no-op.
pub(crate) fn reset(ctx: &mut Context) {
    if !ctx.is_initialized {
        return;
    }
    *ctx = Context::default();
    return;
}
