use super::_sha3;

/// DIGEST_SIZE_224 is the SHA3-224 digest size.
pub const DIGEST_SIZE_224: usize = 28;
/// DIGEST_SIZE_256 is the SHA3-256 digest size.
pub const DIGEST_SIZE_256: usize = 32;
/// DIGEST_SIZE_384 is the SHA3-384 digest size.
pub const DIGEST_SIZE_384: usize = 48;
/// DIGEST_SIZE_512 is the SHA3-512 digest size.
pub const DIGEST_SIZE_512: usize = 64;

/// BLOCK_SIZE_224 is the SHA3-224 block size in bytes.
pub const BLOCK_SIZE_224: usize = _sha3::RATE_224;
/// BLOCK_SIZE_256 is the SHA3-256 block size in bytes.
pub const BLOCK_SIZE_256: usize = _sha3::RATE_256;
/// BLOCK_SIZE_384 is the SHA3-384 block size in bytes.
pub const BLOCK_SIZE_384: usize = _sha3::RATE_384;
/// BLOCK_SIZE_512 is the SHA3-512 block size in bytes.
pub const BLOCK_SIZE_512: usize = _sha3::RATE_512;

/// Context is a SHA3 instance.
pub use super::_sha3::Context;

/// init_224 initializes a Context for SHA3-224.
pub fn init_224(ctx: &mut Context) {
    ctx.mdlen = DIGEST_SIZE_224;
    init_common(ctx);
    return;
}

/// init_256 initializes a Context for SHA3-256.
pub fn init_256(ctx: &mut Context) {
    ctx.mdlen = DIGEST_SIZE_256;
    init_common(ctx);
    return;
}

/// init_384 initializes a Context for SHA3-384.
pub fn init_384(ctx: &mut Context) {
    ctx.mdlen = DIGEST_SIZE_384;
    init_common(ctx);
    return;
}

/// init_512 initializes a Context for SHA3-512.
pub fn init_512(ctx: &mut Context) {
    ctx.mdlen = DIGEST_SIZE_512;
    init_common(ctx);
    return;
}

fn init_common(ctx: &mut Context) {
    ctx.dsbyte = _sha3::DS_SHA3;
    _sha3::init(ctx);
    return;
}

/// update adds more data to the Context.
pub fn update(ctx: &mut Context, data: &[u8]) {
    _sha3::update(ctx, data);
    return;
}

/// r#final finalizes the Context, writes the digest to hash, and calls reset on the Context.
pub fn r#final(ctx: &mut Context, hash: &mut [u8]) {
    _sha3::finalize(ctx, hash, false);
    return;
}

///
pub fn final_with(ctx: &mut Context, hash: &mut [u8], finalize_clone: bool) {
    _sha3::finalize(ctx, hash, finalize_clone);
    return;
}

/// clone clones the Context other into ctx.
pub fn clone(ctx: &mut Context, other: &Context) {
    _sha3::clone(ctx, other);
    return;
}

/// reset sanitizes the Context. The Context must be re-initialized to be used again.
pub fn reset(ctx: &mut Context) {
    _sha3::reset(ctx);
    return;
}
