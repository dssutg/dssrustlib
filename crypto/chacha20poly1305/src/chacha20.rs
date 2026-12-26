use crate::chacha20_impl;
use crate::chacha20_ref;

/// KEY_SIZE is the (X)ChaCha20 key size in bytes.
pub(crate) const KEY_SIZE: usize = chacha20_impl::KEY_SIZE;
/// IV_SIZE is the ChaCha20 IV size in bytes.
pub(crate) const IV_SIZE: usize = chacha20_impl::IV_SIZE;
/// XIV_SIZE is the XChaCha20 IV size in bytes.
pub(crate) const XIV_SIZE: usize = chacha20_impl::XIV_SIZE;

/// Implementation is a ChaCha20 implementation. Most callers will not need to use this as the package will automatically select the most performant implementation available.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Implementation {
    /// Portable reference implementation.
    #[default]
    Portable,
    ///
    Simd128,
    ///
    Simd256,
}

/// DEFAULT_IMPLEMENTATION is the implementation that will be used by default if possible.
pub const DEFAULT_IMPLEMENTATION: Implementation = Implementation::Simd256;

/// Context is a ChaCha20 or XChaCha20 instance.
#[derive(Default)]
pub(crate) struct Context {
    pub(crate) _state: chacha20_impl::Context,
    _impl: Implementation,
}

// zero_explicit is the safe zeroing stand-in for `crypto.zero_explicit`.
fn zero_explicit(data: &mut [u8]) {
    chacha20_impl::zero_u8(data);
    return;
}

fn init_impl(ctx: &mut Context, impl_kind: Implementation) {
    let selected: Implementation;
    match impl_kind {
        Implementation::Simd256 => {
            selected = Implementation::Portable;
        }
        Implementation::Simd128 => {
            selected = Implementation::Portable;
        }
        Implementation::Portable => {
            selected = Implementation::Portable;
        }
    }
    ctx._impl = selected;
    return;
}

/// init initializes a [Context] for ChaCha20 or XChaCha20 with the provided key and IV.
pub(crate) fn init(ctx: &mut Context, key: &[u8], iv: &[u8], impl_kind: Implementation) {
    assert!(
        key.len() == KEY_SIZE,
        "crypto/chacha20: invalid (X)ChaCha20 key size"
    );
    assert!(
        iv.len() == IV_SIZE || iv.len() == XIV_SIZE,
        "crypto/chacha20: invalid (X)ChaCha20 IV size"
    );

    let k: &[u8];
    let n: &[u8];
    init_impl(ctx, impl_kind);

    let is_xchacha = iv.len() == XIV_SIZE;
    let mut sub_key = [0u8; KEY_SIZE];
    let mut sub_iv = [0u8; IV_SIZE];
    if is_xchacha {
        chacha20_ref::hchacha20(&mut sub_key, key, &iv[0..16]);
        k = &sub_key;
        sub_iv[4..IV_SIZE].copy_from_slice(&iv[16..24]);
        n = &sub_iv;
    } else {
        k = key;
        n = iv;
    }

    chacha20_impl::init(&mut ctx._state, k, n, is_xchacha);

    if is_xchacha {
        zero_explicit(&mut sub_key);
    }
    zero_explicit(&mut sub_iv);
    return;
}

/// seek seeks the (X)ChaCha20 stream counter to the specified block.
pub(crate) fn seek(ctx: &mut Context, block_nr: u64) {
    chacha20_impl::seek(&mut ctx._state, block_nr);
    return;
}

// stream_blocks delegates to the portable backend and restores the IETF nonce's first word if the 64-bit counter carried into it.
fn stream_blocks(ctx: &mut Context, dst: &mut [u8], src: Option<&[u8]>, nr_blocks: usize) {
    // The implementations increment the counter as a 64-bit value. With the IETF flavor, the counter is 32 bits, and the increment after the final block carries into the first word of the IV.
    let iv_0 = ctx._state._s[13];
    let _ = ctx._impl;
    chacha20_ref::stream_blocks(&mut ctx._state, dst, src, nr_blocks);
    if ctx._state._is_ietf_flavor {
        ctx._state._s[13] = iv_0;
    }
    return;
}

/// xor_bytes XORs each byte in `src` with bytes taken from the (X)ChaCha20 keystream, and writes the resulting output to `dst`.
pub(crate) fn xor_bytes(ctx: &mut Context, dst: &mut [u8], src: &[u8]) {
    assert!(ctx._state._is_initialized);

    let src_len = if dst.len() < src.len() {
        dst.len()
    } else {
        src.len()
    };
    let src = &src[0..src_len];
    let dst = &mut dst[0..src_len];

    let mut dst_off = 0usize;
    let mut src_off = 0usize;
    let mut remaining = src.len();
    while remaining > 0 {
        if ctx._state._off == chacha20_impl::BLOCK_SIZE {
            let nr_blocks = remaining / chacha20_impl::BLOCK_SIZE;
            if nr_blocks > 0 {
                let direct_bytes = nr_blocks * chacha20_impl::BLOCK_SIZE;
                stream_blocks(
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
            let mut buffered = [0u8; chacha20_impl::BLOCK_SIZE];
            stream_blocks(ctx, &mut buffered, None, 1);
            ctx._state._buffer = buffered;
            ctx._state._off = 0;
            zero_explicit(&mut buffered);
        }

        let left = chacha20_impl::BLOCK_SIZE - ctx._state._off;
        let to_xor = if left < remaining { left } else { remaining };
        let mut i = 0usize;
        while i < to_xor {
            dst[dst_off + i] = ctx._state._buffer[ctx._state._off + i] ^ src[src_off + i];
            i += 1;
        }
        ctx._state._off += to_xor;
        dst_off += to_xor;
        src_off += to_xor;
        remaining -= to_xor;
    }
    return;
}

/// xor_bytes_inplace XORs the (X)ChaCha20 keystream into `dst` in place.
pub(crate) fn xor_bytes_inplace(ctx: &mut Context, dst: &mut [u8]) {
    assert!(ctx._state._is_initialized);
    let mut dst_off = 0usize;
    let mut remaining = dst.len();
    while remaining > 0 {
        if ctx._state._off == chacha20_impl::BLOCK_SIZE {
            let nr_blocks = remaining / chacha20_impl::BLOCK_SIZE;
            if nr_blocks > 0 {
                let direct_bytes = nr_blocks * chacha20_impl::BLOCK_SIZE;
                let mut tmp = vec![0u8; direct_bytes];
                stream_blocks(ctx, &mut tmp, None, nr_blocks);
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
            let mut buffered = [0u8; chacha20_impl::BLOCK_SIZE];
            stream_blocks(ctx, &mut buffered, None, 1);
            ctx._state._buffer = buffered;
            ctx._state._off = 0;
            zero_explicit(&mut buffered);
        }
        let left = chacha20_impl::BLOCK_SIZE - ctx._state._off;
        let to_xor = if left < remaining { left } else { remaining };
        let mut i = 0usize;
        while i < to_xor {
            dst[dst_off + i] ^= ctx._state._buffer[ctx._state._off + i];
            i += 1;
        }
        ctx._state._off += to_xor;
        dst_off += to_xor;
        remaining -= to_xor;
    }
    return;
}

/// keystream_bytes fills `dst` with the raw (X)ChaCha20 keystream output.
pub(crate) fn keystream_bytes(ctx: &mut Context, dst: &mut [u8]) {
    assert!(ctx._state._is_initialized);
    let mut dst_off = 0usize;
    let mut remaining = dst.len();
    while remaining > 0 {
        if ctx._state._off == chacha20_impl::BLOCK_SIZE {
            let nr_blocks = remaining / chacha20_impl::BLOCK_SIZE;
            if nr_blocks > 0 {
                let direct_bytes = nr_blocks * chacha20_impl::BLOCK_SIZE;
                stream_blocks(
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

            // If there is a partial block, generate and buffer one block worth of keystream.
            let mut buffered = [0u8; chacha20_impl::BLOCK_SIZE];
            stream_blocks(ctx, &mut buffered, None, 1);
            ctx._state._buffer = buffered;
            ctx._state._off = 0;
            zero_explicit(&mut buffered);
        }

        let left = chacha20_impl::BLOCK_SIZE - ctx._state._off;
        let to_copy = if left < remaining { left } else { remaining };
        let mut i = 0usize;
        while i < to_copy {
            dst[dst_off + i] = ctx._state._buffer[ctx._state._off + i];
            i += 1;
        }
        ctx._state._off += to_copy;
        dst_off += to_copy;
        remaining -= to_copy;
    }
    return;
}

/// reset sanitizes the [Context]. The [Context] must be re-initialized to be used again.
pub(crate) fn reset(ctx: &mut Context) {
    chacha20_impl::reset(&mut ctx._state);
    return;
}
