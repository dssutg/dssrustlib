//!

use crate::_sha3;

/// Context is a SHAKE128, SHAKE256, cSHAKE128, or cSHAKE256 instance.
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

/// init_128 initializes a Context for SHAKE128.
pub fn init_128(ctx: &mut Context) {
    _sha3::init_cshake(ctx, &[], &[], 128);
    return;
}

/// init_256 initializes a Context for SHAKE256.
pub fn init_256(ctx: &mut Context) {
    _sha3::init_cshake(ctx, &[], &[], 256);
    return;
}

/// init_cshake_128 initializes a Context for cSHAKE128.
pub fn init_cshake_128(ctx: &mut Context, domain_sep: &[u8]) {
    _sha3::init_cshake(ctx, &[], domain_sep, 128);
    return;
}

/// init_cshake_256 initializes a Context for cSHAKE256.
pub fn init_cshake_256(ctx: &mut Context, domain_sep: &[u8]) {
    _sha3::init_cshake(ctx, &[], domain_sep, 256);
    return;
}

/// write writes more data into the SHAKE instance. This MUST not be called after any reads have been done, and attempts to do so will panic.
pub fn write(ctx: &mut Context, data: &[u8]) {
    _sha3::update(ctx, data);
    return;
}

/// read reads output from the SHAKE instance. There is no practical upper limit to the amount of data that can be read from SHAKE. After read has been called one or more times, further calls to write will panic.
pub fn read(ctx: &mut Context, dst: &mut [u8]) {
    if !ctx.is_finalized {
        _sha3::shake_xof(ctx);
    }
    _sha3::shake_out(ctx, dst);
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
