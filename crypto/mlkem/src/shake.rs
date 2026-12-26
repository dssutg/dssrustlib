use crate::_sha3;

// Context is a SHAKE128 or SHAKE256 sponge state.
pub(crate) type Context = _sha3::Context;

// init_128 initializes a Context for SHAKE128.
pub(crate) fn init_128(ctx: &mut Context) {
    _sha3::init_cshake(ctx, &[], &[], 128);
    return;
}

// init_256 initializes a Context for SHAKE256.
pub(crate) fn init_256(ctx: &mut Context) {
    _sha3::init_cshake(ctx, &[], &[], 256);
    return;
}

// write writes more data into the SHAKE instance.
pub(crate) fn write(ctx: &mut Context, data: &[u8]) {
    _sha3::update(ctx, data);
    return;
}

// read reads output from the SHAKE instance.
pub(crate) fn read(ctx: &mut Context, dst: &mut [u8]) {
    if !ctx.is_finalized {
        _sha3::shake_xof(ctx);
    }
    _sha3::shake_out(ctx, dst);
    return;
}

// reset sanitizes the Context. The Context must be re-initialized before it can be used again.
pub(crate) fn reset(ctx: &mut Context) {
    _sha3::reset(ctx);
    return;
}
