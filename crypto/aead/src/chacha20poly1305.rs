use crate::chacha20;
use crate::poly1305;

/// KEY_SIZE is the chacha20poly1305 key size in bytes.
pub const KEY_SIZE: usize = chacha20::KEY_SIZE;
/// IV_SIZE is the chacha20poly1305 IV size in bytes.
pub const IV_SIZE: usize = chacha20::IV_SIZE;
/// XIV_SIZE is the xchacha20poly1305 IV size in bytes.
pub const XIV_SIZE: usize = chacha20::XIV_SIZE;
/// TAG_SIZE is the chacha20poly1305 tag size in bytes.
pub const TAG_SIZE: usize = poly1305::TAG_SIZE;

// P_MAX is 64 * (2^32 - 1) due to the IETF ChaCha20 counter limit.
const P_MAX: u64 = 64 * 0xffff_ffffu64;

// PAD is a 16-byte zero padding block used by `update_mac_pad16`.
const PAD: [u8; 16] = [0u8; 16];

// Context is a keyed (X)ChaCha20Poly1305 instance.
#[derive(Default)]
pub struct Context {
    _key: [u8; KEY_SIZE],
    _impl: chacha20::Implementation,
    _is_xchacha: bool,
    _is_initialized: bool,
}

// zero_explicit is the safe zeroing stand-in for `crypto.zero_explicit`.
fn zero_explicit(data: &mut [u8]) {
    let mut i = 0usize;
    while i < data.len() {
        data[i] = 0;
        i += 1;
    }
    std::hint::black_box(data);
    return;
}

// compare_constant_time returns true if and only if a and b are equal.
fn compare_constant_time(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut v = 0u8;
    let mut i = 0usize;
    while i < a.len() {
        v |= a[i] ^ b[i];
        i += 1;
    }
    let eq = ((v as u32).wrapping_sub(1) >> 31) & 1;
    return eq == 1;
}

// put_u64le writes a little-endian u64 used by the length block.
fn put_u64le(data: &mut [u8], v: u64) {
    let mut i = 0usize;
    while i < 8 {
        data[i] = ((v >> (i * 8)) & 0xff) as u8;
        i += 1;
    }
    return;
}

// validate_common_slice_sizes enforces the common tag, IV, AAD and text size limits.
fn validate_common_slice_sizes(tag: &[u8], iv: &[u8], aad: &[u8], text: &[u8], is_xchacha: bool) {
    let expected_iv_len = if is_xchacha { XIV_SIZE } else { IV_SIZE };
    assert!(
        tag.len() == TAG_SIZE,
        "crypto/chacha20poly1305: invalid destination tag size"
    );
    assert!(
        iv.len() == expected_iv_len,
        "crypto/chacha20poly1305: invalid IV size"
    );

    // A_MAX = 2^64 - 1 due to the length field limit. P_MAX = 64 * (2^32 - 1) due to the IETF ChaCha20 counter limit.
    // A_MAX is limited by size_of(int), so there is no need to enforce it. P_MAX only needs to be checked on 64-bit targets; checking against the u64 constant is equivalent on every target.
    assert!(
        (text.len() as u64) <= P_MAX,
        "crypto/chacha20poly1305: oversized src data"
    );
    let _ = aad;
    return;
}

// update_mac_pad16 pads a Poly1305 update to a 16-byte boundary.
fn update_mac_pad16(ctx: &mut poly1305::Context, x_len: usize) {
    let pad_len = 16 - (x_len & (16 - 1));
    if pad_len != 16 {
        poly1305::update(ctx, &PAD[0..pad_len]);
    }
    return;
}

/// init initializes a [Context] with the provided key, for AEAD_CHACHA20_POLY1305.
pub fn init(ctx: &mut Context, key: &[u8], impl_kind: chacha20::Implementation) {
    assert!(
        key.len() == KEY_SIZE,
        "crypto/chacha20poly1305: invalid key size"
    );

    ctx._key[0..KEY_SIZE].copy_from_slice(key);
    ctx._impl = impl_kind;
    ctx._is_xchacha = false;
    ctx._is_initialized = true;
    return;
}

/// init_xchacha initializes a [Context] with the provided key, for AEAD_XChaCha20_Poly1305.
/// Note: While there are multiple definitions of XChaCha20-Poly1305, this sticks to the IETF draft and uses a 32-bit counter.
pub fn init_xchacha(ctx: &mut Context, key: &[u8], impl_kind: chacha20::Implementation) {
    init(ctx, key, impl_kind);
    ctx._is_xchacha = true;
    return;
}

/// seal encrypts the plaintext and authenticates the aad and ciphertext, with the provided [Context] and `iv`, stores the output in `dst` and `tag`.
pub fn seal(
    ctx: &mut Context,
    dst: &mut [u8],
    tag: &mut [u8],
    iv: &[u8],
    aad: &[u8],
    plaintext: &[u8],
) {
    assert!(ctx._is_initialized);

    validate_common_slice_sizes(tag, iv, aad, plaintext, ctx._is_xchacha);
    assert!(
        dst.len() == plaintext.len(),
        "crypto/chacha20poly1305: invalid destination ciphertext size"
    );

    let mut stream_ctx = chacha20::Context::default();
    chacha20::init(&mut stream_ctx, &ctx._key, iv, ctx._impl);
    // XChaCha20-Poly1305 uses the IETF 32-bit counter after subkey derivation.
    stream_ctx._state._is_ietf_flavor = true;

    // otk = poly1305_key_gen(key, iv)
    let mut otk = [0u8; poly1305::KEY_SIZE];
    chacha20::keystream_bytes(&mut stream_ctx, &mut otk);
    let mut mac_ctx = poly1305::Context::default();
    poly1305::init(&mut mac_ctx, &otk);
    zero_explicit(&mut otk);

    let aad_len = aad.len();
    let ciphertext_len = dst.len();

    // There is nothing preventing aad and ciphertext from overlapping, so authenticate the AAD before encrypting (slightly different from the RFC, since the RFC encrypts into a new buffer).
    // mac_data = aad | pad16(aad)
    poly1305::update(&mut mac_ctx, aad);
    update_mac_pad16(&mut mac_ctx, aad_len);

    // ciphertext = chacha20_encrypt(key, 1, iv, plaintext)
    chacha20::seek(&mut stream_ctx, 1);
    chacha20::xor_bytes(&mut stream_ctx, dst, plaintext);
    chacha20::reset(&mut stream_ctx); // Don't need the stream context anymore.

    // mac_data |= ciphertext | pad16(ciphertext)
    poly1305::update(&mut mac_ctx, dst);
    update_mac_pad16(&mut mac_ctx, ciphertext_len);

    // mac_data |= num_to_8_le_bytes(aad.length) mac_data |= num_to_8_le_bytes(ciphertext.length)
    let mut l_buf = [0u8; 16];
    put_u64le(&mut l_buf[0..8], aad_len as u64);
    put_u64le(&mut l_buf[8..16], ciphertext_len as u64);
    poly1305::update(&mut mac_ctx, &l_buf);

    // tag = poly1305_mac(mac_data, otk)
    poly1305::r#final(&mut mac_ctx, tag); // Implicitly sanitizes context.
    zero_explicit(&mut l_buf);
    return;
}

/// open authenticates the aad and ciphertext, and decrypts the ciphertext, with the provided [Context], `iv`, and `tag`, and stores the output in `dst`, returning true if and only if the authentication was successful. If authentication fails, the destination buffer will be zeroed.
pub fn open(
    ctx: &mut Context,
    dst: &mut [u8],
    iv: &[u8],
    aad: &[u8],
    ciphertext: &[u8],
    tag: &[u8],
) -> bool {
    assert!(ctx._is_initialized);

    validate_common_slice_sizes(tag, iv, aad, ciphertext, ctx._is_xchacha);
    assert!(
        dst.len() == ciphertext.len(),
        "crypto/chacha20poly1305: invalid destination plaintext size"
    );

    // Note: Unlike encrypt, this can fail early, so the stream context is reset on every exit path.

    let mut stream_ctx = chacha20::Context::default();
    chacha20::init(&mut stream_ctx, &ctx._key, iv, ctx._impl);
    stream_ctx._state._is_ietf_flavor = true;

    // otk = poly1305_key_gen(key, iv)
    let mut otk = [0u8; poly1305::KEY_SIZE];
    chacha20::keystream_bytes(&mut stream_ctx, &mut otk);

    let mut mac_ctx = poly1305::Context::default();
    poly1305::init(&mut mac_ctx, &otk);
    zero_explicit(&mut otk);

    let aad_len = aad.len();
    let ciphertext_len = ciphertext.len();

    // mac_data = aad | pad16(aad) mac_data |= ciphertext | pad16(ciphertext) mac_data |= num_to_8_le_bytes(aad.length) mac_data |= num_to_8_le_bytes(ciphertext.length)
    poly1305::update(&mut mac_ctx, aad);
    update_mac_pad16(&mut mac_ctx, aad_len);
    poly1305::update(&mut mac_ctx, ciphertext);
    update_mac_pad16(&mut mac_ctx, ciphertext_len);
    let mut l_buf = [0u8; 16];
    put_u64le(&mut l_buf[0..8], aad_len as u64);
    put_u64le(&mut l_buf[8..16], ciphertext_len as u64);
    poly1305::update(&mut mac_ctx, &l_buf);

    // tag = poly1305_mac(mac_data, otk)
    let mut derived_tag = [0u8; poly1305::TAG_SIZE];
    poly1305::r#final(&mut mac_ctx, &mut derived_tag); // Implicitly sanitizes context.

    // Validate the tag in constant time.
    if !compare_constant_time(tag, &derived_tag) {
        // Zero out the plaintext, as a defense in depth measure.
        zero_explicit(dst);
        chacha20::reset(&mut stream_ctx);
        zero_explicit(&mut l_buf);
        zero_explicit(&mut derived_tag);
        return false;
    }

    // plaintext = chacha20_decrypt(key, 1, iv, ciphertext)
    chacha20::seek(&mut stream_ctx, 1);
    chacha20::xor_bytes(&mut stream_ctx, dst, ciphertext);
    chacha20::reset(&mut stream_ctx);
    zero_explicit(&mut l_buf);
    zero_explicit(&mut derived_tag);
    return true;
}

/// reset sanitizes the [Context]. The [Context] must be re-initialized to be used again.
pub fn reset(ctx: &mut Context) {
    zero_explicit(&mut ctx._key);
    ctx._is_xchacha = false;
    ctx._is_initialized = false;
    return;
}
