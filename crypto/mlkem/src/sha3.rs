// The underlying Keccak core lives in the private `_sha3` module.

use crate::_sha3;

// Context is the SHA3 sponge state.
pub(crate) type Context = _sha3::Context;

// init_256 initializes a Context for SHA3-256.
pub(crate) fn init_256(ctx: &mut Context) {
    ctx.mdlen = 32;
    ctx.dsbyte = _sha3::DS_SHA3;
    _sha3::init(ctx);
    return;
}

// init_512 initializes a Context for SHA3-512.
pub(crate) fn init_512(ctx: &mut Context) {
    ctx.mdlen = 64;
    ctx.dsbyte = _sha3::DS_SHA3;
    _sha3::init(ctx);
    return;
}

// update adds more data to the Context.
pub(crate) fn update(ctx: &mut Context, data: &[u8]) {
    _sha3::update(ctx, data);
    return;
}

// finalize writes the digest to hash and resets the Context.
pub(crate) fn finalize(ctx: &mut Context, hash: &mut [u8]) {
    _sha3::finalize(ctx, hash, false);
    return;
}
