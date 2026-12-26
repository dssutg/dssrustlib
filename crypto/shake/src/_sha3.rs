//! Private inline copy of the Keccak core and SP 800-185 cSHAKE helpers used by the standalone `shake` crate.

use crate::shake::Context;

// ROUNDS is the number of Keccak-f[1600] permutation rounds.
const ROUNDS: i32 = 24;

// Rate sizes in bytes needed by SHAKE/cSHAKE.
const RATE_128: usize = 1344 / 8;
const RATE_256: usize = 1088 / 8;

// Domain separation bytes.
const DS_SHAKE: u8 = 0x1f;
const DS_CSHAKE: u8 = 0x04;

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

fn xor_byte(ctx: &mut Context, index: usize, value: u8) {
    let lane = index / 8;
    let shift = ((index % 8) * 8) as u32;
    ctx.st[lane] ^= (value as u64) << shift;
    return;
}

fn get_byte(ctx: &Context, index: usize) -> u8 {
    let lane = index / 8;
    let shift = ((index % 8) * 8) as u32;
    return ((ctx.st[lane] >> shift) & 0xff) as u8;
}

// keccak_permute applies Keccak-f[1600] starting at `starting_round`.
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

fn rate_cshake(sec_strength: usize) -> usize {
    if sec_strength == 128 {
        return RATE_128;
    }
    if sec_strength == 256 {
        return RATE_256;
    }
    panic!("crypto/sha3: invalid security strength");
}

// init_cshake initializes cSHAKE128/256 (and falls back to plain SHAKE128/256 when both N and S are empty, per SP 800-185).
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

// bytepad implements SP 800-185 bytepad(X, w): absorb left_encode(w) || encode_string(X_0) || ... and pad with zero bytes up to a multiple of w.
fn bytepad(ctx: &mut Context, x_strings: &[&[u8]], w: usize) {
    let mut z_hi: u64 = 0;
    let mut z_lo: u64 = left_right_encode(ctx, 0, w as u64, true);

    let mut idx: usize = 0;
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
    let mut i: usize = 0;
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
