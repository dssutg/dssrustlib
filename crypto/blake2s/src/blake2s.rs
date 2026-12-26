use crate::_blake2;

/// DIGEST_SIZE is the BLAKE2s digest size in bytes.
pub const DIGEST_SIZE: usize = 32;
/// BLOCK_SIZE is the BLAKE2s block size in bytes.
pub const BLOCK_SIZE: usize = 64;

/// Context is a BLAKE2s instance.
pub use crate::_blake2::Blake2s_Context as Context;

/// init initializes a Context with the default BLAKE2s config (32-byte digest).
pub fn init(ctx: &mut Context) {
    init_with(ctx, DIGEST_SIZE);
    return;
}

///
pub fn init_with(ctx: &mut Context, digest_size: usize) {
    assert!(
        digest_size <= DIGEST_SIZE,
        "crypto/blake2s: invalid digest size"
    );
    _blake2::init_core(ctx, digest_size, &[]);
    return;
}

/// init_mac initializes a Context with a user provided key and the default 32-byte digest size.
pub fn init_mac(ctx: &mut Context, key: &[u8]) {
    init_mac_with(ctx, key, DIGEST_SIZE);
    return;
}

///
pub fn init_mac_with(ctx: &mut Context, key: &[u8], digest_size: usize) {
    assert!(
        digest_size <= DIGEST_SIZE,
        "crypto/blake2s: invalid digest size"
    );
    assert!(key.len() <= DIGEST_SIZE, "crypto/blake2s: invalid key size");
    _blake2::init_core(ctx, digest_size, key);
    return;
}

/// update adds more data to the Context.
pub fn update(ctx: &mut Context, data: &[u8]) {
    _blake2::update(ctx, data);
    return;
}

/// r#final finalizes the Context, writes the digest to hash, and calls reset on the Context.
pub fn r#final(ctx: &mut Context, hash: &mut [u8]) {
    final_with(ctx, hash, false);
    return;
}

///
pub fn final_with(ctx: &mut Context, hash: &mut [u8], finalize_clone: bool) {
    assert!(ctx.is_initialized);
    assert!(
        hash.len() >= ctx.size as usize,
        "crypto/blake2: invalid destination digest size"
    );
    if finalize_clone {
        let mut tmp = *ctx;
        _blake2::final_core(&mut tmp, hash);
        _blake2::reset_core(&mut tmp);
        return;
    }
    _blake2::final_core(ctx, hash);
    _blake2::reset_core(ctx);
    return;
}

/// clone clones the Context other into ctx.
pub fn clone(ctx: &mut Context, other: &Context) {
    *ctx = *other;
    return;
}

/// reset sanitizes the Context. The Context must be re-initialized to be used again.
pub fn reset(ctx: &mut Context) {
    _blake2::reset_core(ctx);
    return;
}
