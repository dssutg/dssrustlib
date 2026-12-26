//!

use crate::_sha3;

/// Context is a TurboSHAKE128 or TurboSHAKE256 instance.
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
    /// keccak_round_start is the first Keccak permutation round to run (12 for TurboSHAKE).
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

/// init_128 initializes a Context for TurboSHAKE128 using the default domain separation byte 0x1f.
pub fn init_128(ctx: &mut Context) {
    init_128_with_domain_sep(ctx, _sha3::DS_TURBOSHAKE_DEFAULT);
    return;
}

/// init_128_with_domain_sep initializes a Context for TurboSHAKE128 using an explicit domain separation byte `d` (0x01..=0x7f).
pub fn init_128_with_domain_sep(ctx: &mut Context, d: u8) {
    _sha3::init_turboshake(ctx, d, 128);
    return;
}

/// init_256 initializes a Context for TurboSHAKE256 using the default domain separation byte 0x1f.
pub fn init_256(ctx: &mut Context) {
    init_256_with_domain_sep(ctx, _sha3::DS_TURBOSHAKE_DEFAULT);
    return;
}

/// init_256_with_domain_sep initializes a Context for TurboSHAKE256 using an explicit domain separation byte `d` (0x01..=0x7f).
pub fn init_256_with_domain_sep(ctx: &mut Context, d: u8) {
    _sha3::init_turboshake(ctx, d, 256);
    return;
}

/// write writes more data into the TurboSHAKE instance. This MUST not be called after any reads have been done, and attempts to do so will panic.
pub fn write(ctx: &mut Context, data: &[u8]) {
    _sha3::update(ctx, data);
    return;
}

/// read reads output from the TurboSHAKE instance. There is no practical upper limit to the amount of data that can be read from TurboSHAKE. After read has been called one or more times, further calls to write will panic.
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
