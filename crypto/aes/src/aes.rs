use crate::ct64;

/// KEY_SIZE_128 is the AES-128 key size in bytes.
pub const KEY_SIZE_128: usize = ct64::KEY_SIZE_128;
/// KEY_SIZE_192 is the AES-192 key size in bytes.
pub const KEY_SIZE_192: usize = ct64::KEY_SIZE_192;
/// KEY_SIZE_256 is the AES-256 key size in bytes.
pub const KEY_SIZE_256: usize = ct64::KEY_SIZE_256;

/// BLOCK_SIZE is the AES block size in bytes.
pub const BLOCK_SIZE: usize = ct64::BLOCK_SIZE;

/// CTR_IV_SIZE is the size of the CTR mode IV in bytes.
pub const CTR_IV_SIZE: usize = 16;

/// GCM_IV_SIZE is the default size of the GCM IV in bytes.
pub const GCM_IV_SIZE: usize = 12;
/// GCM_IV_SIZE_MAX is the maximum size of the GCM IV in bytes.
pub const GCM_IV_SIZE_MAX: u64 = 0x2000_0000_0000_0000;
/// GCM_TAG_SIZE is the size of a GCM tag in bytes.
pub const GCM_TAG_SIZE: usize = ct64::GHASH_TAG_SIZE;

const GCM_A_MAX: u64 = u64::MAX / 8;
const GCM_P_MAX: u64 = 0xffff_fffe0;

// Implementation is an AES implementation. Most callers will not need to use this as the package will automatically select the most performant implementation available (see [is_hardware_accelerated]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Implementation {
    /// Portable bitsliced implementation.
    Portable,
    ///
    Hardware,
}

/// DEFAULT_IMPLEMENTATION is the implementation that will be used by default if possible.
pub const DEFAULT_IMPLEMENTATION: Implementation = Implementation::Hardware;

/// is_hardware_accelerated returns true if and only if hardware accelerated AES is supported.
pub fn is_hardware_accelerated() -> bool {
    return false;
}

// zero_explicit is the safe zeroing stand-in for `crypto.zero_explicit`.
fn zero_explicit(data: &mut [u8]) {
    ct64::zero_u8(data);
    return;
}

// compare_constant_time returns true if and only if a and b are equal, using the same constant-time accumulation as `crypto.compare_constant_time`.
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

// Context_ECB is a keyed AES-ECB instance.
// WARNING: Using ECB mode is strongly discouraged unless it is being used to implement higher level constructs.
#[derive(Default)]
pub struct Context_ECB {
    _impl: ct64::Context,
    _is_initialized: bool,
}

/// init_ecb initializes a [Context_ECB] with the provided key.
/// The hardware implementation selection falls back to the portable backend.
pub fn init_ecb(ctx: &mut Context_ECB, key: &[u8], impl_kind: Implementation) {
    let _ = impl_kind;
    ctx._impl = ct64::Context::default();
    ctx._impl.init(key);
    ctx._is_initialized = true;
    return;
}

/// encrypt_ecb encrypts the [BLOCK_SIZE] buffer `src`, and writes the result to `dst`.
pub fn encrypt_ecb(ctx: &mut Context_ECB, dst: &mut [u8], src: &[u8]) {
    assert!(ctx._is_initialized);
    assert!(dst.len() == BLOCK_SIZE, "crypto/aes: invalid dst size");
    assert!(src.len() == BLOCK_SIZE, "crypto/aes: invalid src size");
    if dst.as_ptr() == src.as_ptr() {
        let mut tmp = [0u8; BLOCK_SIZE];
        ctx._impl.encrypt_block(&mut tmp, src);
        dst.copy_from_slice(&tmp);
        zero_explicit(&mut tmp);
        return;
    }
    ctx._impl.encrypt_block(dst, src);
    return;
}

/// decrypt_ecb decrypts the [BLOCK_SIZE] buffer `src`, and writes the result to `dst`.
pub fn decrypt_ecb(ctx: &mut Context_ECB, dst: &mut [u8], src: &[u8]) {
    assert!(ctx._is_initialized);
    assert!(dst.len() == BLOCK_SIZE, "crypto/aes: invalid dst size");
    assert!(src.len() == BLOCK_SIZE, "crypto/aes: invalid src size");
    if dst.as_ptr() == src.as_ptr() {
        let mut tmp = [0u8; BLOCK_SIZE];
        ctx._impl.decrypt_block(&mut tmp, src);
        dst.copy_from_slice(&tmp);
        zero_explicit(&mut tmp);
        return;
    }
    ctx._impl.decrypt_block(dst, src);
    return;
}

/// reset_ecb sanitizes the [Context_ECB]. The [Context_ECB] must be re-initialized to be used again.
pub fn reset_ecb(ctx: &mut Context_ECB) {
    ctx._impl.reset();
    ctx._is_initialized = false;
    return;
}

/// Context_CTR is a keyed AES-CTR instance.
#[derive(Default)]
pub struct Context_CTR {
    _impl: ct64::Context,
    _buffer: [u8; BLOCK_SIZE],
    _off: usize,
    _ctr_hi: u64,
    _ctr_lo: u64,
    _is_le64: bool,
    _is_initialized: bool,
}

/// init_ctr initializes a [Context_CTR] with the provided key and IV.
pub fn init_ctr(ctx: &mut Context_CTR, key: &[u8], iv: &[u8], impl_kind: Implementation) {
    assert!(iv.len() == CTR_IV_SIZE, "crypto/aes: invalid CTR IV size");
    let _ = impl_kind;
    ctx._impl = ct64::Context::default();
    ctx._impl.init(key);
    ctx._off = BLOCK_SIZE;
    ctx._ctr_hi = ct64::get_u64be(&iv[0..8]);
    ctx._ctr_lo = ct64::get_u64be(&iv[8..16]);
    ctx._is_le64 = false;
    ctx._is_initialized = true;
    return;
}

/// init_ctr_le64 initializes a [Context_CTR] with the provided key and IV, using the first 8 bytes of the IV as a 64-bit little-endian counter that wraps at 2^64, with the last 8 bytes left as they are. This is a special case for WinZip AES (AE-1 and AE-2) as used by zip archives.
pub fn init_ctr_le64(ctx: &mut Context_CTR, key: &[u8], iv: &[u8], impl_kind: Implementation) {
    assert!(iv.len() == CTR_IV_SIZE, "crypto/aes: invalid CTR IV size");
    let _ = impl_kind;
    ctx._impl = ct64::Context::default();
    ctx._impl.init(key);
    ctx._off = BLOCK_SIZE;
    ctx._ctr_hi = ct64::get_u64le(&iv[8..16]);
    ctx._ctr_lo = ct64::get_u64le(&iv[0..8]);
    ctx._is_le64 = true;
    ctx._is_initialized = true;
    return;
}

// ctr_blocks generates `nr_blocks` blocks of CTR keystream into `dst`, XORing `src` when present.
fn ctr_blocks(ctx: &mut Context_CTR, dst: &mut [u8], src: Option<&[u8]>, nr_blocks: usize) {
    let mut ctr_hi = ctx._ctr_hi;
    let mut ctr_lo = ctx._ctr_lo;
    let is_le64 = ctx._is_le64;
    let mut dst_off = 0usize;
    let mut remaining = nr_blocks;
    while remaining > 0 {
        let n = if remaining < ct64::STRIDE {
            remaining
        } else {
            ct64::STRIDE
        };
        let mut blocks = [[0u8; BLOCK_SIZE]; ct64::STRIDE];
        let mut i = 0usize;
        while i < n {
            if is_le64 {
                ct64::put_u64le(&mut blocks[i][0..8], ctr_lo);
                ct64::put_u64le(&mut blocks[i][8..16], ctr_hi);
                ctr_lo = ctr_lo.wrapping_add(1);
            } else {
                ct64::put_u64be(&mut blocks[i][0..8], ctr_hi);
                ct64::put_u64be(&mut blocks[i][8..16], ctr_lo);
                ctr_lo = ctr_lo.wrapping_add(1);
                if ctr_lo == 0 {
                    ctr_hi = ctr_hi.wrapping_add(1);
                }
            }
            i += 1;
        }
        ctx._impl.encrypt_blocks_in_place(&mut blocks[0..n]);
        let mut i = 0usize;
        while i < n {
            let base = i * BLOCK_SIZE;
            match src {
                Some(s) => {
                    let off = dst_off + base;
                    let mut j = 0usize;
                    while j < BLOCK_SIZE {
                        dst[off + j] = blocks[i][j] ^ s[off + j];
                        j += 1;
                    }
                }
                None => {
                    let off = dst_off + base;
                    let mut j = 0usize;
                    while j < BLOCK_SIZE {
                        dst[off + j] = blocks[i][j];
                        j += 1;
                    }
                }
            }
            i += 1;
        }
        dst_off += n * BLOCK_SIZE;
        remaining -= n;
    }
    ctx._ctr_hi = ctr_hi;
    ctx._ctr_lo = ctr_lo;
    return;
}

/// xor_bytes_ctr XORs each byte in `src` with bytes taken from the AES-CTR keystream, and writes the resulting output to `dst`.
pub fn xor_bytes_ctr(ctx: &mut Context_CTR, dst: &mut [u8], src: &[u8]) {
    assert!(ctx._is_initialized);

    let src_len = if dst.len() < src.len() {
        dst.len()
    } else {
        src.len()
    };
    let src = &src[0..src_len];
    let dst = &mut dst[0..src_len];

    let mut src_off = 0usize;
    let mut dst_off = 0usize;
    let mut remaining = src.len();
    while remaining > 0 {
        if ctx._off == BLOCK_SIZE {
            let nr_blocks = remaining / BLOCK_SIZE;
            if nr_blocks > 0 {
                let direct_bytes = nr_blocks * BLOCK_SIZE;
                ctr_blocks(
                    ctx,
                    &mut dst[dst_off..dst_off + direct_bytes],
                    Some(&src[src_off..src_off + direct_bytes]),
                    nr_blocks,
                );
                remaining -= direct_bytes;
                if remaining == 0 {
                    return;
                }
                dst_off += direct_bytes;
                src_off += direct_bytes;
            }

            // If there is a partial block, generate and buffer one block worth of keystream.
            let mut buffered = [0u8; BLOCK_SIZE];
            ctr_blocks(ctx, &mut buffered, None, 1);
            ctx._buffer = buffered;
            ctx._off = 0;
            zero_explicit(&mut buffered);
        }

        let left = BLOCK_SIZE - ctx._off;
        let to_xor = if left < remaining { left } else { remaining };
        let mut i = 0usize;
        while i < to_xor {
            dst[dst_off + i] = ctx._buffer[ctx._off + i] ^ src[src_off + i];
            i += 1;
        }
        ctx._off += to_xor;
        dst_off += to_xor;
        src_off += to_xor;
        remaining -= to_xor;
    }
    return;
}

/// xor_bytes_ctr_inplace XORs the AES-CTR keystream into `dst` in place.
pub fn xor_bytes_ctr_inplace(ctx: &mut Context_CTR, dst: &mut [u8]) {
    assert!(ctx._is_initialized);
    let mut dst_off = 0usize;
    let mut remaining = dst.len();
    while remaining > 0 {
        if ctx._off == BLOCK_SIZE {
            let nr_blocks = remaining / BLOCK_SIZE;
            if nr_blocks > 0 {
                let direct_bytes = nr_blocks * BLOCK_SIZE;
                let mut tmp = vec![0u8; direct_bytes];
                ctr_blocks(ctx, &mut tmp, None, nr_blocks);
                let mut i = 0usize;
                while i < direct_bytes {
                    dst[dst_off + i] ^= tmp[i];
                    i += 1;
                }
                remaining -= direct_bytes;
                if remaining == 0 {
                    return;
                }
                dst_off += direct_bytes;
            }
            let mut buffered = [0u8; BLOCK_SIZE];
            ctr_blocks(ctx, &mut buffered, None, 1);
            ctx._buffer = buffered;
            ctx._off = 0;
            zero_explicit(&mut buffered);
        }
        let left = BLOCK_SIZE - ctx._off;
        let to_xor = if left < remaining { left } else { remaining };
        let mut i = 0usize;
        while i < to_xor {
            dst[dst_off + i] ^= ctx._buffer[ctx._off + i];
            i += 1;
        }
        ctx._off += to_xor;
        dst_off += to_xor;
        remaining -= to_xor;
    }
    return;
}

/// keystream_bytes_ctr fills `dst` with the raw AES-CTR keystream output.
pub fn keystream_bytes_ctr(ctx: &mut Context_CTR, dst: &mut [u8]) {
    assert!(ctx._is_initialized);
    let mut dst_off = 0usize;
    let mut remaining = dst.len();
    while remaining > 0 {
        if ctx._off == BLOCK_SIZE {
            let nr_blocks = remaining / BLOCK_SIZE;
            if nr_blocks > 0 {
                let direct_bytes = nr_blocks * BLOCK_SIZE;
                ctr_blocks(
                    ctx,
                    &mut dst[dst_off..dst_off + direct_bytes],
                    None,
                    nr_blocks,
                );
                remaining -= direct_bytes;
                if remaining == 0 {
                    return;
                }
                dst_off += direct_bytes;
            }
            let mut buffered = [0u8; BLOCK_SIZE];
            ctr_blocks(ctx, &mut buffered, None, 1);
            ctx._buffer = buffered;
            ctx._off = 0;
            zero_explicit(&mut buffered);
        }
        let left = BLOCK_SIZE - ctx._off;
        let to_copy = if left < remaining { left } else { remaining };
        let mut i = 0usize;
        while i < to_copy {
            dst[dst_off + i] = ctx._buffer[ctx._off + i];
            i += 1;
        }
        ctx._off += to_copy;
        dst_off += to_copy;
        remaining -= to_copy;
    }
    return;
}

/// reset_ctr sanitizes the [Context_CTR]. The [Context_CTR] must be re-initialized to be used again.
pub fn reset_ctr(ctx: &mut Context_CTR) {
    ctx._impl.reset();
    ctx._off = 0;
    ctx._ctr_hi = 0;
    ctx._ctr_lo = 0;
    ctx._is_le64 = false;
    zero_explicit(&mut ctx._buffer);
    ctx._is_initialized = false;
    return;
}

/// Context_GCM is a keyed AES-GCM instance.
#[derive(Default)]
pub struct Context_GCM {
    _impl: ct64::Context,
    _is_initialized: bool,
}

/// init_gcm initializes a [Context_GCM] with the provided key.
pub fn init_gcm(ctx: &mut Context_GCM, key: &[u8], impl_kind: Implementation) {
    let _ = impl_kind;
    ctx._impl = ct64::Context::default();
    ctx._impl.init(key);
    ctx._is_initialized = true;
    return;
}

// gcm_validate_common_slice_sizes enforces the tag, IV, AAD and data limits shared by seal/open.
fn gcm_validate_common_slice_sizes(tag: &[u8], iv: &[u8], aad: &[u8], text: &[u8]) {
    assert!(
        tag.len() == GCM_TAG_SIZE,
        "crypto/aes: invalid GCM tag size"
    );
    // The specification supports IVs in the range [1, 2^64) bits.
    assert!(
        iv.len() == 0 || (iv.len() as u64) <= GCM_IV_SIZE_MAX,
        "crypto/aes: invalid GCM IV size"
    );
    assert!(
        (aad.len() as u64) <= GCM_A_MAX,
        "crypto/aes: oversized GCM aad"
    );
    assert!(
        (text.len() as u64) <= GCM_P_MAX,
        "crypto/aes: oversized GCM data"
    );
    return;
}

// init_ghash_ct64 derives H and the pre-counter block J0 from the keyed AES context and the IV.
fn init_ghash_ct64(
    ctx: &Context_GCM,
    h: &mut [u8; ct64::GHASH_KEY_SIZE],
    j0: &mut [u8; ct64::GHASH_BLOCK_SIZE],
    j0_enc: &mut [u8; ct64::GHASH_BLOCK_SIZE],
    iv: &[u8],
) {
    // 1. Let H = CIPH(k, 0^128).
    let zeros = [0u8; BLOCK_SIZE];
    ctx._impl.encrypt_block(h, &zeros);

    // Define a block, J0, as follows:
    let l = iv.len();
    if l == GCM_IV_SIZE {
        // if len(IV) = 96, then let J0 = IV || 0^31 || 1
        j0[0..12].copy_from_slice(&iv[0..12]);
        j0[ct64::GHASH_BLOCK_SIZE - 1] = 1;
    } else {
        // If len(IV) != 96, then let s = 128 ceil(len(IV)/128) - len(IV), and let J0 = GHASHH(IV || 0^(s+64) || ceil(len(IV))^64).
        ct64::ghash(j0, h, iv);
        let mut tmp = [0u8; ct64::GHASH_BLOCK_SIZE];
        ct64::put_u64be(&mut tmp[8..16], (l as u64) * 8);
        ct64::ghash(j0, h, &tmp);
    }

    // ECB encrypt j0, so that we can just XOR with the tag.
    ctx._impl.encrypt_block(j0_enc, j0);
    return;
}

// final_ghash_ct64 hashes the length block and folds in the encrypted J0.
fn final_ghash_ct64(
    s: &mut [u8; ct64::GHASH_BLOCK_SIZE],
    h: &[u8; ct64::GHASH_KEY_SIZE],
    j0_enc: &[u8; ct64::GHASH_BLOCK_SIZE],
    a_len: usize,
    t_len: usize,
) {
    let mut blk = [0u8; ct64::GHASH_BLOCK_SIZE];
    ct64::put_u64be(&mut blk[0..8], (a_len as u64) * 8);
    ct64::put_u64be(&mut blk[8..16], (t_len as u64) * 8);
    ct64::ghash(s, h, &blk);
    let mut i = 0usize;
    while i < s.len() {
        s[i] ^= j0_enc[i];
        i += 1;
    }
    return;
}

fn gctr_ct64(
    ctx: &Context_GCM,
    dst: &mut [u8],
    s: &mut [u8; ct64::GHASH_BLOCK_SIZE],
    src: &[u8],
    h: &[u8; ct64::GHASH_KEY_SIZE],
    iv: &[u8; ct64::GHASH_BLOCK_SIZE],
    is_seal: bool,
) {
    let mut ctr = ct64::get_u32be(&iv[GCM_IV_SIZE..16]).wrapping_add(1);
    let mut ctrs = [[0u8; BLOCK_SIZE]; ct64::STRIDE];
    let mut blks = [[0u8; BLOCK_SIZE]; ct64::STRIDE];
    let mut i = 0usize;
    while i < ct64::STRIDE {
        ctrs[i][0..GCM_IV_SIZE].copy_from_slice(&iv[0..GCM_IV_SIZE]);
        i += 1;
    }

    let mut src_off = 0usize;
    let mut dst_off = 0usize;
    let mut nr_blocks = src.len() / BLOCK_SIZE;
    while nr_blocks > 0 {
        let n = if nr_blocks < ct64::STRIDE {
            nr_blocks
        } else {
            ct64::STRIDE
        };
        let l = n * BLOCK_SIZE;
        if !is_seal {
            ct64::ghash(s, h, &src[src_off..src_off + l]);
        }

        // The keystream is written to a separate buffer, as we will reuse the first 96-bits of each counter.
        let mut i = 0usize;
        while i < n {
            ct64::put_u32be(&mut ctrs[i][12..16], ctr);
            ctr = ctr.wrapping_add(1);
            i += 1;
        }
        // Encrypt the n counter blocks.
        let mut i = 0usize;
        while i < n {
            blks[i] = ctrs[i];
            i += 1;
        }
        ctx._impl.encrypt_blocks_in_place(&mut blks[0..n]);

        let mut i = 0usize;
        while i < l {
            dst[dst_off + i] = src[src_off + i] ^ blks[i / BLOCK_SIZE][i % BLOCK_SIZE];
            i += 1;
        }
        if is_seal {
            ct64::ghash(s, h, &dst[dst_off..dst_off + l]);
        }

        src_off += l;
        dst_off += l;
        nr_blocks -= n;
    }

    let l = src.len() - src_off;
    if l > 0 {
        if !is_seal {
            ct64::ghash(s, h, &src[src_off..src_off + l]);
        }
        ct64::put_u32be(&mut ctrs[0][12..16], ctr);
        blks[0] = ctrs[0];
        ctx._impl.encrypt_block(&mut blks[0], &ctrs[0]);

        let mut i = 0usize;
        while i < l {
            dst[dst_off + i] = src[src_off + i] ^ blks[0][i];
            i += 1;
        }
        if is_seal {
            ct64::ghash(s, h, &dst[dst_off..dst_off + l]);
        }
    }

    let mut zi = 0usize;
    while zi < ct64::STRIDE {
        ct64::zero_u8(&mut ctrs[zi]);
        ct64::zero_u8(&mut blks[zi]);
        zi += 1;
    }
    return;
}

/// seal_gcm encrypts the plaintext and authenticates the aad and ciphertext, with the provided [Context_GCM] and `iv`, stores the output in `dst` and `tag`.
/// `dst` and `plaintext` normally live in separate buffers.
pub fn seal_gcm(
    ctx: &mut Context_GCM,
    dst: &mut [u8],
    tag: &mut [u8],
    iv: &[u8],
    aad: &[u8],
    plaintext: &[u8],
) {
    assert!(ctx._is_initialized);
    gcm_validate_common_slice_sizes(tag, iv, aad, plaintext);
    assert!(
        dst.len() == plaintext.len(),
        "crypto/aes: invalid destination ciphertext size"
    );

    let mut h = [0u8; ct64::GHASH_KEY_SIZE];
    let mut j0 = [0u8; ct64::GHASH_BLOCK_SIZE];
    let mut j0_enc = [0u8; ct64::GHASH_BLOCK_SIZE];
    let mut s = [0u8; ct64::GHASH_TAG_SIZE];
    init_ghash_ct64(ctx, &mut h, &mut j0, &mut j0_enc, iv);

    // Note: Our GHASH implementation handles appending padding.
    ct64::ghash(&mut s, &h, aad);
    gctr_ct64(ctx, dst, &mut s, plaintext, &h, &j0, true);
    final_ghash_ct64(&mut s, &h, &j0_enc, aad.len(), plaintext.len());
    tag.copy_from_slice(&s);

    zero_explicit(&mut h);
    zero_explicit(&mut j0);
    zero_explicit(&mut j0_enc);
    zero_explicit(&mut s);
    return;
}

/// open_gcm authenticates the aad and ciphertext, and decrypts the ciphertext, with the provided [Context_GCM], `iv`, and `tag`, and stores the output in `dst`, returning true if and only if the authentication was successful. If authentication fails, the destination buffer will be zeroed.
/// `dst` and `ciphertext` normally live in separate buffers.
pub fn open_gcm(
    ctx: &mut Context_GCM,
    dst: &mut [u8],
    iv: &[u8],
    aad: &[u8],
    ciphertext: &[u8],
    tag: &[u8],
) -> bool {
    assert!(ctx._is_initialized);
    gcm_validate_common_slice_sizes(tag, iv, aad, ciphertext);
    assert!(
        dst.len() == ciphertext.len(),
        "crypto/aes: invalid destination plaintext size"
    );

    let mut h = [0u8; ct64::GHASH_KEY_SIZE];
    let mut j0 = [0u8; ct64::GHASH_BLOCK_SIZE];
    let mut j0_enc = [0u8; ct64::GHASH_BLOCK_SIZE];
    let mut s = [0u8; ct64::GHASH_TAG_SIZE];
    init_ghash_ct64(ctx, &mut h, &mut j0, &mut j0_enc, iv);

    ct64::ghash(&mut s, &h, aad);
    gctr_ct64(ctx, dst, &mut s, ciphertext, &h, &j0, false);
    final_ghash_ct64(&mut s, &h, &j0_enc, aad.len(), ciphertext.len());

    let ok = compare_constant_time(&s, tag);
    if !ok {
        zero_explicit(dst);
    }

    zero_explicit(&mut h);
    zero_explicit(&mut j0);
    zero_explicit(&mut j0_enc);
    zero_explicit(&mut s);
    return ok;
}

/// reset_gcm sanitizes the [Context_GCM]. The [Context_GCM] must be re-initialized to be used again.
pub fn reset_gcm(ctx: &mut Context_GCM) {
    ctx._impl.reset();
    ctx._is_initialized = false;
    return;
}

/// Cbc_Error reports why a safe AES-CBC/PKCS#7 operation was rejected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cbc_Error {
    /// The key is not 16, 24 or 32 bytes long.
    InvalidKeySize,
    /// The ciphertext is empty or its length is not a multiple of [BLOCK_SIZE].
    InvalidCiphertextLength,
    /// The decrypted plaintext does not end with valid PKCS#7 padding.
    InvalidPadding,
}

impl std::fmt::Display for Cbc_Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Cbc_Error::InvalidKeySize => return write!(f, "invalid AES key size"),
            Cbc_Error::InvalidCiphertextLength => {
                return write!(f, "invalid AES-CBC ciphertext length");
            }
            Cbc_Error::InvalidPadding => return write!(f, "invalid PKCS#7 padding"),
        }
    }
}

impl std::error::Error for Cbc_Error {}

fn is_valid_aes_key(key: &[u8]) -> bool {
    if key.len() == KEY_SIZE_128 || key.len() == KEY_SIZE_192 || key.len() == KEY_SIZE_256 {
        return true;
    }
    return false;
}

/// pkcs7_padding_len returns the number of padding bytes PKCS#7 appends to `data` with `block_size`.
/// `block_size` must be in the range 1..=255 because each padding byte stores the padding length.
pub fn pkcs7_padding_len(data: &[u8], block_size: usize) -> usize {
    assert!(
        block_size >= 1 && block_size <= 255,
        "crypto/aes: invalid PKCS#7 block size"
    );
    let rem = data.len() % block_size;
    return block_size - rem;
}

/// pkcs7_pad returns `data` followed by PKCS#7 padding for `block_size`.
/// `block_size` must be in the range 1..=255. An empty input or an input whose length is a
/// multiple of `block_size` gets one full block of padding.
pub fn pkcs7_pad(data: &[u8], block_size: usize) -> Vec<u8> {
    let pad_len = pkcs7_padding_len(data, block_size);
    let total = data.len() + pad_len;
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(data);
    let pad = pad_len as u8;
    let mut i = 0usize;
    while i < pad_len {
        out.push(pad);
        i += 1;
    }
    return out;
}

/// pkcs7_unpad validates and strips PKCS#7 padding from `data`, returning the plaintext on success.
/// It returns `None` when `block_size` is outside 1..=255, `data` is empty or not a multiple of
/// `block_size`, or the trailing padding is invalid. Padding bytes are checked without an early
/// exit once the candidate length is known.
pub fn pkcs7_unpad(data: &[u8], block_size: usize) -> Option<Vec<u8>> {
    if block_size == 0 || block_size > 255 {
        return None;
    }
    if data.is_empty() || data.len() % block_size != 0 {
        return None;
    }
    let last = data[data.len() - 1];
    let pad = last as usize;
    if pad == 0 || pad > block_size || pad > data.len() {
        return None;
    }
    let start = data.len() - pad;
    let mut diff = 0u8;
    let mut i = start;
    while i < data.len() {
        diff |= data[i] ^ last;
        i += 1;
    }
    if diff != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(start);
    out.extend_from_slice(&data[..start]);
    return Some(out);
}

/// Context_CBC is a keyed AES-CBC instance. It stores the cipher and the chaining IV used by
/// cbc_encrypt_update/cbc_decrypt_update; one-shot callers can use encrypt_cbc_pkcs7 and
/// decrypt_cbc_pkcs7 instead.
#[derive(Default)]
pub struct Context_CBC {
    _impl: ct64::Context,
    _iv: [u8; BLOCK_SIZE],
    _is_initialized: bool,
}

/// init_cbc initializes a [Context_CBC] with the provided key and IV.
/// The key must be 16, 24 or 32 bytes and the IV must be [BLOCK_SIZE] bytes.
pub fn init_cbc(ctx: &mut Context_CBC, key: &[u8], iv: &[u8], impl_kind: Implementation) {
    assert!(is_valid_aes_key(key), "crypto/aes: invalid AES key size");
    assert!(iv.len() == BLOCK_SIZE, "crypto/aes: invalid CBC IV size");
    let _ = impl_kind;
    ctx._impl = ct64::Context::default();
    ctx._impl.init(key);
    ctx._iv = [0u8; BLOCK_SIZE];
    ctx._iv.copy_from_slice(iv);
    ctx._is_initialized = true;
    return;
}

/// reset_cbc sanitizes the [Context_CBC]. The [Context_CBC] must be re-initialized to be used again.
pub fn reset_cbc(ctx: &mut Context_CBC) {
    ctx._impl.reset();
    zero_explicit(&mut ctx._iv);
    ctx._is_initialized = false;
    return;
}

fn cbc_encrypt_core(ctx: &mut Context_CBC, dst: &mut [u8], src: &[u8], iv: &[u8]) {
    assert!(ctx._is_initialized);
    assert!(dst.len() == src.len(), "crypto/aes: invalid dst size");
    assert!(
        src.len() % BLOCK_SIZE == 0,
        "crypto/aes: invalid CBC data length"
    );
    assert!(iv.len() == BLOCK_SIZE, "crypto/aes: invalid CBC IV size");

    let mut chain = [0u8; BLOCK_SIZE];
    chain.copy_from_slice(iv);
    let mut off = 0usize;
    while off < src.len() {
        let mut block = [0u8; BLOCK_SIZE];
        let mut i = 0usize;
        while i < BLOCK_SIZE {
            block[i] = src[off + i] ^ chain[i];
            i += 1;
        }
        ctx._impl
            .encrypt_block(&mut dst[off..off + BLOCK_SIZE], &block);
        chain.copy_from_slice(&dst[off..off + BLOCK_SIZE]);
        zero_explicit(&mut block);
        off += BLOCK_SIZE;
    }
    ctx._iv = chain;
    zero_explicit(&mut chain);
    return;
}

fn cbc_decrypt_core(ctx: &mut Context_CBC, dst: &mut [u8], src: &[u8], iv: &[u8]) {
    assert!(ctx._is_initialized);
    assert!(dst.len() == src.len(), "crypto/aes: invalid dst size");
    assert!(
        src.len() % BLOCK_SIZE == 0,
        "crypto/aes: invalid CBC data length"
    );
    assert!(iv.len() == BLOCK_SIZE, "crypto/aes: invalid CBC IV size");

    let mut chain = [0u8; BLOCK_SIZE];
    chain.copy_from_slice(iv);
    let mut off = 0usize;
    while off < src.len() {
        let mut ciphertext_block = [0u8; BLOCK_SIZE];
        ciphertext_block.copy_from_slice(&src[off..off + BLOCK_SIZE]);
        let mut block = [0u8; BLOCK_SIZE];
        ctx._impl.decrypt_block(&mut block, &ciphertext_block);
        let mut i = 0usize;
        while i < BLOCK_SIZE {
            block[i] ^= chain[i];
            i += 1;
        }
        dst[off..off + BLOCK_SIZE].copy_from_slice(&block);
        chain = ciphertext_block;
        zero_explicit(&mut block);
        zero_explicit(&mut ciphertext_block);
        off += BLOCK_SIZE;
    }
    ctx._iv = chain;
    zero_explicit(&mut chain);
    return;
}

/// cbc_encrypt encrypts every [BLOCK_SIZE] block of `src` into `dst` with CBC chaining starting
/// from `iv`, which must be [BLOCK_SIZE] bytes. `dst` and `src` must have the same length, a
/// multiple of [BLOCK_SIZE]. The final chaining value is retained in `ctx` for
/// cbc_encrypt_update.
pub fn cbc_encrypt(ctx: &mut Context_CBC, dst: &mut [u8], src: &[u8], iv: &[u8]) {
    cbc_encrypt_core(ctx, dst, src, iv);
    return;
}

/// cbc_decrypt decrypts every [BLOCK_SIZE] block of `src` into `dst` with CBC chaining starting
/// from `iv`, which must be [BLOCK_SIZE] bytes. `dst` and `src` must have the same length, a
/// multiple of [BLOCK_SIZE]. The final ciphertext block is retained in `ctx` as the next
/// chaining value for cbc_decrypt_update.
pub fn cbc_decrypt(ctx: &mut Context_CBC, dst: &mut [u8], src: &[u8], iv: &[u8]) {
    cbc_decrypt_core(ctx, dst, src, iv);
    return;
}

/// cbc_encrypt_update continues CBC encryption from the chaining value retained in `ctx`.
pub fn cbc_encrypt_update(ctx: &mut Context_CBC, dst: &mut [u8], src: &[u8]) {
    assert!(ctx._is_initialized);
    let iv = ctx._iv;
    cbc_encrypt_core(ctx, dst, src, &iv);
    return;
}

/// cbc_decrypt_update continues CBC decryption from the chaining value retained in `ctx`.
pub fn cbc_decrypt_update(ctx: &mut Context_CBC, dst: &mut [u8], src: &[u8]) {
    assert!(ctx._is_initialized);
    let iv = ctx._iv;
    cbc_decrypt_core(ctx, dst, src, &iv);
    return;
}

/// encrypt_cbc_pkcs7 pads `plaintext` with PKCS#7 and encrypts it in AES-CBC mode.
/// Returns [Cbc_Error::InvalidKeySize] if `key` is not 16, 24 or 32 bytes; other inputs are safe
/// and never panic. An empty plaintext produces one ciphertext block.
pub fn encrypt_cbc_pkcs7(
    key: &[u8],
    iv: &[u8; BLOCK_SIZE],
    plaintext: &[u8],
) -> Result<Vec<u8>, Cbc_Error> {
    if !is_valid_aes_key(key) {
        return Err(Cbc_Error::InvalidKeySize);
    }
    let mut padded = pkcs7_pad(plaintext, BLOCK_SIZE);
    let mut out = vec![0u8; padded.len()];
    let mut ctx = Context_CBC::default();
    init_cbc(&mut ctx, key, &iv[..], Implementation::Portable);
    cbc_encrypt(&mut ctx, &mut out, &padded, &iv[..]);
    reset_cbc(&mut ctx);
    zero_explicit(&mut padded);
    return Ok(out);
}

/// decrypt_cbc_pkcs7 decrypts AES-CBC ciphertext and validates/removes its PKCS#7 padding.
/// Returns [Cbc_Error::InvalidKeySize] for a key that is not 16, 24 or 32 bytes,
/// [Cbc_Error::InvalidCiphertextLength] for an empty or non-block-multiple ciphertext, and
/// [Cbc_Error::InvalidPadding] when the padding is malformed. Other inputs are safe and never
/// panic; the plaintext buffer is zeroed when padding validation fails.
pub fn decrypt_cbc_pkcs7(
    key: &[u8],
    iv: &[u8; BLOCK_SIZE],
    ciphertext: &[u8],
) -> Result<Vec<u8>, Cbc_Error> {
    if !is_valid_aes_key(key) {
        return Err(Cbc_Error::InvalidKeySize);
    }
    if ciphertext.is_empty() || ciphertext.len() % BLOCK_SIZE != 0 {
        return Err(Cbc_Error::InvalidCiphertextLength);
    }
    let mut out = vec![0u8; ciphertext.len()];
    let mut ctx = Context_CBC::default();
    init_cbc(&mut ctx, key, &iv[..], Implementation::Portable);
    cbc_decrypt(&mut ctx, &mut out, ciphertext, &iv[..]);
    reset_cbc(&mut ctx);
    let unpadded = pkcs7_unpad(&out, BLOCK_SIZE);
    match unpadded {
        Some(plaintext) => {
            zero_explicit(&mut out);
            return Ok(plaintext);
        }
        None => {
            zero_explicit(&mut out);
            return Err(Cbc_Error::InvalidPadding);
        }
    }
}

/// One-shot aliases for CBC with PKCS#7 padding.
pub fn encrypt_cbc(
    key: &[u8],
    iv: &[u8; BLOCK_SIZE],
    plaintext: &[u8],
) -> Result<Vec<u8>, Cbc_Error> {
    return encrypt_cbc_pkcs7(key, iv, plaintext);
}

/// One-shot aliases for CBC with PKCS#7 padding.
pub fn decrypt_cbc(
    key: &[u8],
    iv: &[u8; BLOCK_SIZE],
    ciphertext: &[u8],
) -> Result<Vec<u8>, Cbc_Error> {
    return decrypt_cbc_pkcs7(key, iv, ciphertext);
}
