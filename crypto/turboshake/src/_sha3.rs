//! Private inline copy of the reduced-round Keccak core used by the standalone `turboshake` crate.

use crate::turboshake::Context;

// ROUNDS is the number of full Keccak-f[1600] permutation rounds.
const ROUNDS: i32 = 24;

// DS_TURBOSHAKE_DEFAULT is the RFC 9861 default domain separation byte.
pub(crate) const DS_TURBOSHAKE_DEFAULT: u8 = 0x1f;

// Round constants for the Keccak permutation.
const KECCAK_RNDC: [u64; 24] = [
    0x0000000000000001u64,
    0x0000000000008082u64,
    0x800000000000808au64,
    0x8000000080008000u64,
    0x000000000000808bu64,
    0x0000000080000001u64,
    0x8000000080008081u64,
    0x8000000000008009u64,
    0x000000000000008au64,
    0x0000000000000088u64,
    0x0000000080008009u64,
    0x000000008000000au64,
    0x000000008000808bu64,
    0x800000000000008bu64,
    0x8000000000008089u64,
    0x8000000000008003u64,
    0x8000000000008002u64,
    0x8000000000000080u64,
    0x000000000000800au64,
    0x800000008000000au64,
    0x8000000080008081u64,
    0x8000000000008080u64,
    0x0000000080000001u64,
    0x8000000080008008u64,
];

// Rho rotation offsets in the rho/pi walk order.
const KECCAK_ROTC: [u32; 24] = [
    1, 3, 6, 10, 15, 21, 28, 36, 45, 55, 2, 14, 27, 41, 56, 8, 25, 43, 62, 18, 39, 61, 20, 44,
];

// Pi destination lane indices in the rho/pi walk order.
const KECCAK_PILN: [usize; 24] = [
    10, 7, 11, 17, 18, 3, 5, 16, 8, 21, 24, 4, 15, 23, 19, 13, 12, 2, 20, 14, 22, 9, 6, 1,
];

#[inline(always)]
fn xor_byte(ctx: &mut Context, index: usize, value: u8) {
    let lane = index / 8;
    let shift = ((index % 8) * 8) as u32;
    ctx.st[lane] ^= (value as u64) << shift;
    return;
}

#[inline(always)]
fn get_byte(ctx: &Context, index: usize) -> u8 {
    let lane = index / 8;
    let shift = ((index % 8) * 8) as u32;
    return ((ctx.st[lane] >> shift) & 0xff) as u8;
}

// keccak_permute applies Keccak-p[1600, n] starting at `starting_round`.
fn keccak_permute(st: &mut [u64; 25], starting_round: i32) {
    assert!(
        starting_round >= 0 && starting_round <= 23,
        "crypto/sha3: invalid Keccak permutation starting round"
    );

    let mut bc = [0u64; 5];
    let mut t: u64;
    let mut r = starting_round;

    while r < ROUNDS {
        // theta
        let mut i: usize = 0;
        while i < 5 {
            bc[i] = st[i] ^ st[i + 5] ^ st[i + 10] ^ st[i + 15] ^ st[i + 20];
            i += 1;
        }
        i = 0;
        while i < 5 {
            t = bc[(i + 4) % 5] ^ bc[(i + 1) % 5].rotate_left(1);
            let mut j: usize = 0;
            while j < 25 {
                st[j + i] ^= t;
                j += 5;
            }
            i += 1;
        }

        // rho pi
        t = st[1];
        i = 0;
        while i < 24 {
            let j = KECCAK_PILN[i];
            let saved = st[j];
            st[j] = t.rotate_left(KECCAK_ROTC[i]);
            t = saved;
            i += 1;
        }

        // chi
        let mut j: usize = 0;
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

        st[0] ^= KECCAK_RNDC[r as usize];
        r += 1;
    }
    return;
}

fn init(ctx: &mut Context) {
    let mut i: usize = 0;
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

// init_turboshake initializes a TurboSHAKE context and selects the reduced 12-round Keccak-p[1600, 12] permutation.
pub(crate) fn init_turboshake(ctx: &mut Context, d: u8, sec_strength: usize) {
    assert!(
        d >= 0x01 && d <= 0x7f,
        "crypto/sha3: invalid TurboSHAKE domain separation byte, allowed: >= 0x01 && <= 0x7f"
    );

    ctx.mdlen = sec_strength / 8;
    ctx.dsbyte = d;

    init(ctx);

    ctx.keccak_round_start = 12;
    return;
}

pub(crate) fn update(ctx: &mut Context, data: &[u8]) {
    assert!(
        ctx.is_initialized,
        "crypto/sha3: context is not initialized"
    );
    assert!(!ctx.is_finalized, "crypto/sha3: context already finalized");

    let mut j = ctx.pt;
    let mut i: usize = 0;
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

pub(crate) fn shake_xof(ctx: &mut Context) {
    assert!(
        ctx.is_initialized,
        "crypto/sha3: context is not initialized"
    );
    assert!(!ctx.is_finalized, "crypto/sha3: context already finalized");

    let pt = ctx.pt;
    let dsbyte = ctx.dsbyte;
    xor_byte(ctx, pt, dsbyte);
    let last = ctx.rsiz - 1;
    xor_byte(ctx, last, 0x80);
    let start = ctx.keccak_round_start;
    keccak_permute(&mut ctx.st, start);
    ctx.pt = 0;

    ctx.is_finalized = true;
    return;
}

pub(crate) fn shake_out(ctx: &mut Context, hash: &mut [u8]) {
    assert!(
        ctx.is_initialized,
        "crypto/sha3: context is not initialized"
    );
    assert!(ctx.is_finalized, "crypto/sha3: context is not finalized");

    let mut j = ctx.pt;
    let mut i: usize = 0;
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

pub(crate) fn clone(ctx: &mut Context, other: &Context) {
    *ctx = *other;
    return;
}

pub(crate) fn reset(ctx: &mut Context) {
    if !ctx.is_initialized {
        return;
    }

    *ctx = Context::default();
    return;
}
