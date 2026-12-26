//!

use crate::_sha3;

/// DIGEST_SIZE_224 is the Keccak-224 digest size.
pub const DIGEST_SIZE_224: usize = 28;
/// DIGEST_SIZE_256 is the Keccak-256 digest size.
pub const DIGEST_SIZE_256: usize = 32;
/// DIGEST_SIZE_384 is the Keccak-384 digest size.
pub const DIGEST_SIZE_384: usize = 48;
/// DIGEST_SIZE_512 is the Keccak-512 digest size.
pub const DIGEST_SIZE_512: usize = 64;

/// BLOCK_SIZE_224 is the Keccak-224 block size in bytes.
pub const BLOCK_SIZE_224: usize = _sha3::RATE_224;
/// BLOCK_SIZE_256 is the Keccak-256 block size in bytes.
pub const BLOCK_SIZE_256: usize = _sha3::RATE_256;
/// BLOCK_SIZE_384 is the Keccak-384 block size in bytes.
pub const BLOCK_SIZE_384: usize = _sha3::RATE_384;
/// BLOCK_SIZE_512 is the Keccak-512 block size in bytes.
pub const BLOCK_SIZE_512: usize = _sha3::RATE_512;

/// Context is a Keccak instance.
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
    /// is_initialized reports whether `init_*` has been called and the context has not been reset since.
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

/// init_224 initializes a Context for Keccak-224.
pub fn init_224(ctx: &mut Context) {
    ctx.mdlen = DIGEST_SIZE_224;
    init_for_keccak(ctx);
    return;
}

/// init_256 initializes a Context for Keccak-256.
pub fn init_256(ctx: &mut Context) {
    ctx.mdlen = DIGEST_SIZE_256;
    init_for_keccak(ctx);
    return;
}

/// init_384 initializes a Context for Keccak-384.
pub fn init_384(ctx: &mut Context) {
    ctx.mdlen = DIGEST_SIZE_384;
    init_for_keccak(ctx);
    return;
}

/// init_512 initializes a Context for Keccak-512.
pub fn init_512(ctx: &mut Context) {
    ctx.mdlen = DIGEST_SIZE_512;
    init_for_keccak(ctx);
    return;
}

fn init_for_keccak(ctx: &mut Context) {
    ctx.dsbyte = _sha3::DS_KECCAK;
    _sha3::init(ctx);
    return;
}

/// update adds more data to the Context.
pub fn update(ctx: &mut Context, data: &[u8]) {
    _sha3::update(ctx, data);
    return;
}

/// r#final finalizes the Context, writes the digest to `hash`, and calls `reset` on the Context.
/// It behaves like `finalize_clone` set to false; use `final_with_clone` for the rolling-digest variant.
pub fn r#final(ctx: &mut Context, hash: &mut [u8]) {
    _sha3::final_with_clone(ctx, hash, false);
    return;
}

/// final_with_clone finalizes the Context, writes the digest to `hash`, and resets the Context.
pub fn final_with_clone(ctx: &mut Context, hash: &mut [u8], finalize_clone: bool) {
    _sha3::final_with_clone(ctx, hash, finalize_clone);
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
