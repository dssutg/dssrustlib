// HMAC is defined in RFC 2104 and FIPS 198-1.

use crate::hash;
use crate::hash::Algorithm;

/// Context is a concrete instantiation of HMAC with a specific hash algorithm.
#[derive(Clone, Copy, Debug)]
pub struct Context {
    // _o_hash hashes the outer padding block H(K0 ^ opad) before finalizing.
    _o_hash: hash::Context,
    // _i_hash hashes the inner padding block H(K0 ^ ipad) before finalizing.
    _i_hash: hash::Context,
    // _tag_sz is the digest/tag size in bytes for the selected hash.
    _tag_sz: usize,
    // _is_initialized is true between init and final/reset.
    _is_initialized: bool,
}

impl Default for Context {
    fn default() -> Self {
        return Context {
            _o_hash: hash::empty_context(),
            _i_hash: hash::empty_context(),
            _tag_sz: 0,
            _is_initialized: false,
        };
    }
}

/// sum will compute the HMAC with the specified algorithm and key over msg, and write the computed tag to dst. It requires that the dst buffer is the tag size.
pub fn sum(algorithm: Algorithm, dst: &mut [u8], msg: &[u8], key: &[u8]) {
    let mut ctx = Context::default();
    init(&mut ctx, algorithm, key);
    update(&mut ctx, msg);
    r#final(&mut ctx, dst);
    return;
}

/// verify will verify the HMAC tag computed with the specified algorithm and key over msg and return true if and only if the tag is valid. It requires that the tag is correctly sized.
pub fn verify(algorithm: Algorithm, tag: &[u8], msg: &[u8], key: &[u8]) -> bool {
    let mut tag_buf = [0u8; hash::MAX_DIGEST_SIZE];
    let tag_len = hash::digest_size(algorithm);
    let derived_tag = &mut tag_buf[..tag_len];
    sum(algorithm, derived_tag, msg, key);
    return compare_constant_time(derived_tag, tag);
}

fn compare_constant_time(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut v: u8 = 0;
    let mut i = 0;
    while i < a.len() {
        v |= a[i] ^ b[i];
        i += 1;
    }
    return v == 0;
}

const I_PAD: u8 = 0x36;
const O_PAD: u8 = 0x5c;

/// init initializes a Context with a specific hash Algorithm and key.
pub fn init(ctx: &mut Context, algorithm: Algorithm, key: &[u8]) {
    assert!(
        algorithm != Algorithm::Invalid,
        "crypto/hash: uninitialized algorithm"
    );
    let mut k0 = [0u8; hash::MAX_BLOCK_SIZE];
    let b = hash::block_size(algorithm);
    let tag_len = hash::digest_size(algorithm);
    let k_len = key.len();

    if k_len <= b {
        // If the length of K = B: set K0 = K.
        // If the length of K < B: append zeros to the end of K to create a B-byte string K0. K0 is zero-initialized, so the copy handles both cases.
        let mut i = 0;
        while i < k_len {
            k0[i] = key[i];
            i += 1;
        }
    } else {
        // If the length of K > B: hash K to obtain an L-byte string, then append (B-L) zeros to create a B-byte string K0.
        let mut tmp = hash::empty_context();
        hash::init(&mut tmp, algorithm);
        hash::update(&mut tmp, key);
        let mut digest = [0u8; hash::MAX_DIGEST_SIZE];
        hash::finalize(&mut tmp, &mut digest[..tag_len]);
        let mut i = 0;
        while i < tag_len {
            k0[i] = digest[i];
            i += 1;
        }
    }

    // Initialize the hashes, and write the padded keys: - _i_hash -> H(K0 ^ ipad) - _o_hash -> H(K0 ^ opad)
    let mut i_hash = hash::empty_context();
    let mut o_hash = hash::empty_context();
    hash::init(&mut i_hash, algorithm);
    hash::init(&mut o_hash, algorithm);

    let mut k_pad = [0u8; hash::MAX_BLOCK_SIZE];
    let mut i = 0;
    while i < b {
        k_pad[i] = k0[i] ^ I_PAD;
        i += 1;
    }
    hash::update(&mut i_hash, &k_pad[..b]);

    i = 0;
    while i < b {
        k_pad[i] = k0[i] ^ O_PAD;
        i += 1;
    }
    hash::update(&mut o_hash, &k_pad[..b]);

    i = 0;
    while i < hash::MAX_BLOCK_SIZE {
        k0[i] = 0;
        k_pad[i] = 0;
        i += 1;
    }

    ctx._i_hash = i_hash;
    ctx._o_hash = o_hash;
    ctx._tag_sz = tag_len;
    ctx._is_initialized = true;
    return;
}

/// update adds more data to the Context.
pub fn update(ctx: &mut Context, data: &[u8]) {
    assert!(ctx._is_initialized);
    hash::update(&mut ctx._i_hash, data);
    return;
}

/// r#final finalizes the Context, writes the tag to dst, and calls reset on the Context.
pub fn r#final(ctx: &mut Context, dst: &mut [u8]) {
    assert!(ctx._is_initialized);
    assert!(
        dst.len() == ctx._tag_sz,
        "crypto/hmac: invalid destination tag size"
    );

    hash::finalize(&mut ctx._i_hash, dst); // H((K0 ^ ipad) || text)
    hash::update(&mut ctx._o_hash, dst); // H((K0 ^ opad) || inner)
    hash::finalize(&mut ctx._o_hash, dst);
    reset(ctx);
    return;
}

/// clone clones the Context other into ctx.
pub fn clone(ctx: &mut Context, other: &Context) {
    hash::clone(&mut ctx._o_hash, &other._o_hash);
    hash::clone(&mut ctx._i_hash, &other._i_hash);
    ctx._tag_sz = other._tag_sz;
    ctx._is_initialized = other._is_initialized;
    return;
}

/// reset sanitizes the Context. The Context must be re-initialized to be used again.
pub fn reset(ctx: &mut Context) {
    if !ctx._is_initialized {
        return;
    }
    hash::reset(&mut ctx._o_hash);
    hash::reset(&mut ctx._i_hash);
    ctx._tag_sz = 0;
    ctx._is_initialized = false;
    return;
}

/// algorithm returns the Algorithm used by a Context instance.
pub fn algorithm(ctx: &Context) -> Algorithm {
    assert!(ctx._is_initialized);
    let a = hash::algorithm(&ctx._i_hash);
    return a;
}

/// tag_size returns the tag size of a Context instance in bytes.
pub fn tag_size(ctx: &Context) -> usize {
    assert!(ctx._is_initialized);
    return ctx._tag_sz;
}
