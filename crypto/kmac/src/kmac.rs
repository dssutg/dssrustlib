//!

use crate::_sha3;

/// MIN_KEY_SIZE_128 is the minimum key size for KMAC128 in bytes.
pub const MIN_KEY_SIZE_128: usize = 128 / 8;
/// MIN_KEY_SIZE_256 is the minimum key size for KMAC256 in bytes.
pub const MIN_KEY_SIZE_256: usize = 256 / 8;
/// MIN_TAG_SIZE is the absolute minimum tag size for KMAC in bytes (8.4.2). Most callers SHOULD use at least 128-bits if not 256-bits for the tag size.
pub const MIN_TAG_SIZE: usize = 32 / 8;

// N_KMAC is the function-name string N for KMAC.
const N_KMAC: &[u8] = b"KMAC";

/// Context is a KMAC instance.
/// The state is stored as 25 little-endian 64-bit lanes instead of a raw byte/lane union, so no `unsafe` is needed.
#[derive(Clone, Copy)]
pub struct Context {
    /// st is the 1600-bit Keccak sponge state as 25 little-endian lanes.
    pub st: [u64; 25],
    /// pt is the current byte position in the sponge state.
    pub pt: usize,
    /// rsiz is the sponge rate in bytes.
    pub rsiz: usize,
    /// mdlen is the digest size in bytes.
    pub mdlen: usize,
    /// keccak_round_start is the first Keccak permutation round to run.
    pub keccak_round_start: i32,
    /// dsbyte is the domain separation / padding byte.
    pub dsbyte: u8,
    /// is_initialized reports whether an init routine has been called and the context has not been reset since.
    pub is_initialized: bool,
    /// is_finalized reports whether the sponge has entered squeeze mode.
    pub is_finalized: bool,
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

/// sum computes the KMAC with the specified security strength, key, and domain separator over `msg`, and writes the computed digest to `dst`.
pub fn sum(sec_strength: usize, dst: &mut [u8], msg: &[u8], key: &[u8], domain_sep: &[u8]) {
    let mut ctx = Context::default();

    init_kmac(&mut ctx, key, domain_sep, sec_strength);
    update(&mut ctx, msg);
    r#final(&mut ctx, dst);
    return;
}

/// verify verifies the KMAC tag computed with the specified security strength, key, and domain separator over `msg` and returns true if and only if the tag is valid.
pub fn verify(sec_strength: usize, tag: &[u8], msg: &[u8], key: &[u8], domain_sep: &[u8]) -> bool {
    if tag.len() < MIN_TAG_SIZE {
        return false;
    }

    let mut derived_tag: Vec<u8> = vec![0u8; tag.len()];

    sum(sec_strength, &mut derived_tag, msg, key, domain_sep);

    // crypto.compare_constant_time(derived_tag, tag) == 1; both slices have the same length here, so compare every byte without early exit.
    let mut diff: u8 = 0;
    let mut i: usize = 0;
    while i < tag.len() {
        diff |= derived_tag[i] ^ tag[i];
        i += 1;
    }
    return diff == 0;
}

/// init_128 initializes a Context for KMAC128. This routine will panic if the key length is less than MIN_KEY_SIZE_128.
pub fn init_128(ctx: &mut Context, key: &[u8], domain_sep: &[u8]) {
    init_kmac(ctx, key, domain_sep, 128);
    return;
}

/// init_256 initializes a Context for KMAC256. This routine will panic if the key length is less than MIN_KEY_SIZE_256.
pub fn init_256(ctx: &mut Context, key: &[u8], domain_sep: &[u8]) {
    init_kmac(ctx, key, domain_sep, 256);
    return;
}

/// update adds more data to the Context.
pub fn update(ctx: &mut Context, data: &[u8]) {
    _sha3::update(ctx, data);
    return;
}

/// r#final finalizes the Context, writes the tag to `dst`, and calls `reset` on the Context. This routine will panic if the `dst` length is less than MIN_TAG_SIZE.
pub fn r#final(ctx: &mut Context, dst: &mut [u8]) {
    assert!(
        dst.len() >= MIN_TAG_SIZE,
        "crypto/kmac: invalid KMAC tag_size, too short"
    );

    _sha3::final_cshake(ctx, dst, false);
    reset(ctx);
    return;
}

/// clone clones the Context `other` into `ctx`.
pub fn clone(ctx: &mut Context, other: &Context) {
    _sha3::clone(ctx, other);
    return;
}

/// reset sanitizes the Context. The Context must be re-initialized to be used again.
pub fn reset(ctx: &mut Context) {
    _sha3::reset(ctx);
    return;
}

fn init_kmac(ctx: &mut Context, key: &[u8], s: &[u8], sec_strength: usize) {
    *ctx = Context::default();

    assert!(
        key.len() >= sec_strength / 8,
        "crypto/kmac: invalid KMAC key, too short"
    );

    _sha3::init_cshake(ctx, N_KMAC, s, sec_strength);
    let x_strings: [&[u8]; 1] = [key];
    _sha3::bytepad(ctx, &x_strings, _sha3::rate_cshake(sec_strength));
    return;
}
