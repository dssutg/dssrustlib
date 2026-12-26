//!

use crate::_sha3;

// N_TUPLEHASH is the function-name string N for TupleHash.
const N_TUPLEHASH: &[u8] = b"TupleHash";

/// Context is a TupleHash or TupleHashXOF instance.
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

/// init_128 initializes a Context for TupleHash128 or TupleHashXOF128.
pub fn init_128(ctx: &mut Context, domain_sep: &[u8]) {
    _sha3::init_cshake(ctx, N_TUPLEHASH, domain_sep, 128);
    return;
}

/// init_256 initializes a Context for TupleHash256 or TupleHashXOF256.
pub fn init_256(ctx: &mut Context, domain_sep: &[u8]) {
    _sha3::init_cshake(ctx, N_TUPLEHASH, domain_sep, 256);
    return;
}

/// write_element writes a tuple element into the TupleHash or TupleHashXOF instance. This MUST not be called after any reads have been done, and attempts to do so will panic.
pub fn write_element(ctx: &mut Context, data: &[u8]) {
    let _encoded = _sha3::encode_string(ctx, data);
    return;
}

/// r#final finalizes the Context, writes the digest to `hash`, and calls `reset` on the Context.
/// It behaves like `finalize_clone` set to false; use `final_with_clone` for the rolling-digest variant.
pub fn r#final(ctx: &mut Context, hash: &mut [u8]) {
    _sha3::final_cshake(ctx, hash, false);
    return;
}

/// final_with_clone finalizes the Context, writes the digest to `hash`, and resets the Context.
pub fn final_with_clone(ctx: &mut Context, hash: &mut [u8], finalize_clone: bool) {
    _sha3::final_cshake(ctx, hash, finalize_clone);
    return;
}

/// read reads output from the TupleHashXOF instance. There is no practical upper limit to the amount of data that can be read from TupleHashXOF. After read has been called one or more times, further calls to write_element will panic.
pub fn read(ctx: &mut Context, dst: &mut [u8]) {
    if !ctx.is_finalized {
        _sha3::encode_byte_len(ctx, 0, false); // right_encode(0)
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
