//! `Ed25519` EdDSA signature algorithm.
//! Its field backend is derived from the fiat-crypto project (BSD 1-Clause), and its SHA-2 implementation is copyright 2021 zhibog and contributors.
//! Compact scalar-multiplication tables are used instead of the OPT-enabled precomputed basepoint tables; the SHA-512 implementation is the portable software path.
//! Explicit memory zeroing is best-effort in safe Rust using assignment plus a compiler fence. System entropy comes from the operating system CSPRNG (`/dev/urandom` on Unix, `BCryptGenRandom` on Windows).
#![allow(non_camel_case_types, non_upper_case_globals)]

#[cfg(unix)]
use std::fs::File;
#[cfg(unix)]
use std::io::Read;
use std::sync::atomic::compiler_fence;
use std::sync::atomic::Ordering;

mod edwards25519;
mod field_curve25519;
mod scalar25519;
mod sha512;

use edwards25519::*;
use sha512::Context_512;

/// The byte-encoded private key size.
pub const PRIVATE_KEY_SIZE: usize = 32;
/// The byte-encoded public key size.
pub const PUBLIC_KEY_SIZE: usize = 32;
/// The byte-encoded signature size.
pub const SIGNATURE_SIZE: usize = 64;

const HDIGEST2_SIZE: usize = 32;

/// Whether the runtime provides a cryptographic entropy source.
const HAS_RAND_BYTES: bool = cfg!(any(unix, windows));

/// A best-effort constant-time byte comparison (1 equal, 0 not equal).
fn compare_constant_time(a: &[u8], b: &[u8]) -> i32 {
    if a.len() != b.len() {
        return 0;
    }
    let mut v: u8 = 0;
    let mut i: usize = 0;
    while i < a.len() {
        v |= a[i] ^ b[i];
        i += 1;
    }
    let q: u32 = v as u32;
    let eq: u32 = ((q.wrapping_sub(1)) >> 31) & 1;
    return eq as i32;
}

/// Fill `dst` with bytes from the system entropy source.
#[cfg(unix)]
fn rand_bytes(dst: &mut [u8]) -> bool {
    let mut i: usize = 0;
    while i < dst.len() {
        dst[i] = 0;
        i += 1;
    }
    let mut file = match File::open("/dev/urandom") {
        Ok(f) => f,
        Err(_) => return false,
    };
    match file.read_exact(dst) {
        Ok(()) => return true,
        Err(_) => return false,
    }
}

/// Fill `dst` with bytes from the system entropy source.
#[cfg(windows)]
fn rand_bytes(dst: &mut [u8]) -> bool {
    const BCRYPT_USE_SYSTEM_PREFERRED_RNG: u32 = 0x0000_0002;

    #[link(name = "bcrypt")]
    extern "system" {
        fn BCryptGenRandom(
            h_algorithm: *mut std::ffi::c_void,
            pb_buffer: *mut u8,
            cb_buffer: u32,
            dw_flags: u32,
        ) -> i32;
    }

    let mut i: usize = 0;
    while i < dst.len() {
        dst[i] = 0;
        i += 1;
    }
    let mut offset = 0usize;
    while offset < dst.len() {
        let remaining = dst.len() - offset;
        let chunk = if remaining > u32::MAX as usize {
            u32::MAX
        } else {
            remaining as u32
        };
        let status = unsafe {
            BCryptGenRandom(
                std::ptr::null_mut(),
                dst[offset..].as_mut_ptr(),
                chunk,
                BCRYPT_USE_SYSTEM_PREFERRED_RNG,
            )
        };
        if status != 0 {
            return false;
        }
        offset += chunk as usize;
    }
    return true;
}

/// Fill `dst` with bytes from the system entropy source.
#[cfg(not(any(unix, windows)))]
fn rand_bytes(_dst: &mut [u8]) -> bool {
    return false;
}

/// Best-effort explicit clearing of a byte buffer.
fn zero_explicit_bytes(buf: &mut [u8]) {
    let mut i: usize = 0;
    while i < buf.len() {
        buf[i] = 0;
        i += 1;
    }
    compiler_fence(Ordering::SeqCst);
    return;
}

/// An Ed25519 private key.
/// WARNING: All members are internal and the structure is intended to be opaque; altering them can introduce subtle vulnerabilities.
#[derive(Clone, Copy, Default)]
pub struct Private_Key {
    _b: [u8; PRIVATE_KEY_SIZE],
    _s: Scalar,
    _hdigest2: [u8; HDIGEST2_SIZE],
    _pub_key: Public_Key,
    _is_initialized: bool,
}

/// An Ed25519 public key.
/// WARNING: All members are internal and the structure is intended to be opaque.
#[derive(Clone, Copy, Default)]
pub struct Public_Key {
    _b: [u8; PUBLIC_KEY_SIZE],
    _neg_a: Group_Element,
    _is_valid: bool,
    _is_initialized: bool,
}

/// Generate a new private key from the system entropy source.
/// Returns false only when the entropy source is unavailable or fails.
pub fn private_key_generate(priv_key: &mut Private_Key) -> bool {
    private_key_clear(priv_key);

    if !HAS_RAND_BYTES {
        return false;
    }

    let mut b: [u8; PRIVATE_KEY_SIZE] = [0u8; PRIVATE_KEY_SIZE];
    let ok: bool = rand_bytes(&mut b);
    if !ok {
        zero_explicit_bytes(&mut b);
        return false;
    }
    let result: bool = private_key_set_bytes(priv_key, &b);
    zero_explicit_bytes(&mut b);
    return result;
}

/// Decode a byte-encoded private key. Returns true on success.
pub fn private_key_set_bytes(priv_key: &mut Private_Key, b: &[u8]) -> bool {
    if b.len() != PRIVATE_KEY_SIZE {
        return false;
    }

    // Derive the private key: h = SHA-512(seed).
    let mut ctx: Context_512 = sha512::new_context_512();
    let mut h_bytes: [u8; 64] = [0u8; 64];
    sha512::init_512(&mut ctx);
    sha512::update(&mut ctx, b);
    sha512::finalize(&mut ctx, &mut h_bytes);

    let mut i: usize = 0;
    while i < PRIVATE_KEY_SIZE {
        priv_key._b[i] = b[i];
        i += 1;
    }
    i = 0;
    while i < HDIGEST2_SIZE {
        priv_key._hdigest2[i] = h_bytes[32 + i];
        i += 1;
    }
    sc_set_bytes_rfc8032(&mut priv_key._s, &h_bytes[0..32]);

    // Derive the corresponding public key A = [s]G.
    let mut a_point: Group_Element = Group_Element::default();
    ge_scalarmult_basepoint(&mut a_point, &priv_key._s);
    ge_bytes(&a_point, &mut priv_key._pub_key._b);
    let a_copy: Group_Element = a_point;
    ge_negate(&mut priv_key._pub_key._neg_a, &a_copy);
    priv_key._pub_key._is_valid = !ge_is_small_order(&a_point);
    priv_key._pub_key._is_initialized = true;

    priv_key._is_initialized = true;
    return true;
}

/// Set `priv_key` to `src`, or clear it when the source is absent or uninitialized.
pub fn private_key_set(priv_key: &mut Private_Key, src: Option<&Private_Key>) {
    match src {
        None => {
            private_key_clear(priv_key);
            return;
        }
        Some(src_key) => {
            if !src_key._is_initialized {
                private_key_clear(priv_key);
                return;
            }
            let mut i: usize = 0;
            while i < PRIVATE_KEY_SIZE {
                priv_key._b[i] = src_key._b[i];
                i += 1;
            }
            sc_set(&mut priv_key._s, &src_key._s);
            i = 0;
            while i < HDIGEST2_SIZE {
                priv_key._hdigest2[i] = src_key._hdigest2[i];
                i += 1;
            }
            public_key_set(&mut priv_key._pub_key, Some(&src_key._pub_key));
            priv_key._is_initialized = true;
            return;
        }
    }
}

/// Write the byte-encoding of `priv_key` to `dst`. Panics if uninitialized or if the destination is the wrong size.
pub fn private_key_bytes(priv_key: &Private_Key, dst: &mut [u8]) {
    assert!(
        priv_key._is_initialized,
        "crypto/ed25519: uninitialized private key"
    );
    assert!(
        dst.len() == PRIVATE_KEY_SIZE,
        "crypto/ed25519: invalid destination size"
    );
    let mut i: usize = 0;
    while i < PRIVATE_KEY_SIZE {
        dst[i] = priv_key._b[i];
        i += 1;
    }
    return;
}

/// Write the public key corresponding to `priv_key` to `dst`.
pub fn private_key_public_bytes(priv_key: &Private_Key, dst: &mut [u8]) {
    public_key_bytes(&priv_key._pub_key, dst);
    return;
}

/// Clear a private key to the uninitialized state.
pub fn private_key_clear(priv_key: &mut Private_Key) {
    *priv_key = Private_Key::default();
    compiler_fence(Ordering::SeqCst);
    return;
}

/// Sign `msg` with `priv_key`, writing the 64-byte signature to `sig`.
pub fn sign(priv_key: &Private_Key, msg: &[u8], sig: &mut [u8]) {
    assert!(
        priv_key._is_initialized,
        "crypto/ed25519: uninitialized private key"
    );
    assert!(
        sig.len() == SIGNATURE_SIZE,
        "crypto/ed25519: invalid destination size"
    );

    // 1-2. r = SHA-512(hdigest2 || M), interpreted as a little-endian integer and reduced mod L.
    let mut ctx: Context_512 = sha512::new_context_512();
    let mut digest_bytes: [u8; 64] = [0u8; 64];
    sha512::init_512(&mut ctx);
    sha512::update(&mut ctx, &priv_key._hdigest2);
    sha512::update(&mut ctx, msg);
    sha512::finalize(&mut ctx, &mut digest_bytes);

    let mut r: Scalar = [0u64; 4];
    sc_set_bytes_wide(&mut r, &digest_bytes);

    // 3. R = [r]G, encoded into the first 32 signature bytes.
    let mut r_point: Group_Element = Group_Element::default();
    let mut r_bytes: [u8; 32] = [0u8; 32];
    ge_scalarmult_basepoint(&mut r_point, &r);
    ge_bytes(&r_point, &mut r_bytes);
    let mut i: usize = 0;
    while i < 32 {
        sig[i] = r_bytes[i];
        i += 1;
    }

    // 4. digest = SHA-512(R || Q || M), reduced mod L.
    sha512::init_512(&mut ctx);
    sha512::update(&mut ctx, &r_bytes);
    sha512::update(&mut ctx, &priv_key._pub_key._b);
    sha512::update(&mut ctx, msg);
    sha512::finalize(&mut ctx, &mut digest_bytes);

    let mut sc: Scalar = [0u64; 4];
    sc_set_bytes_wide(&mut sc, &digest_bytes);

    // 5. S = (r + digest * s) mod n.
    let sc_factor: Scalar = sc;
    sc_mul(&mut sc, &sc_factor, &priv_key._s);
    let sc_lhs: Scalar = sc;
    sc_add(&mut sc, &sc_lhs, &r);

    // 6. Signature is the concatenation of R and S encodings.
    sc_bytes(&mut sig[32..64], &sc);

    sc_clear(&mut r);
    return;
}

/// Decode a byte-encoded public key. Returns true on success.
pub fn public_key_set_bytes(pub_key: &mut Public_Key, b: &[u8]) -> bool {
    if b.len() != PUBLIC_KEY_SIZE {
        return false;
    }

    let mut a_point: Group_Element = Group_Element::default();
    if !ge_set_bytes(&mut a_point, b) {
        return false;
    }

    let mut i: usize = 0;
    while i < PUBLIC_KEY_SIZE {
        pub_key._b[i] = b[i];
        i += 1;
    }
    let a_copy: Group_Element = a_point;
    ge_negate(&mut pub_key._neg_a, &a_copy);
    pub_key._is_valid = !ge_is_small_order(&a_point);
    pub_key._is_initialized = true;
    return true;
}

/// Set `pub_key` to `src`, or clear it when the source is absent or uninitialized.
pub fn public_key_set(pub_key: &mut Public_Key, src: Option<&Public_Key>) {
    match src {
        None => {
            public_key_clear(pub_key);
            return;
        }
        Some(src_key) => {
            if !src_key._is_initialized {
                public_key_clear(pub_key);
                return;
            }
            *pub_key = *src_key;
            return;
        }
    }
}

/// Set `pub_key` to the public component of `priv_key`.
pub fn public_key_set_priv(pub_key: &mut Public_Key, priv_key: &Private_Key) {
    assert!(
        priv_key._is_initialized,
        "crypto/ed25519: uninitialized private key"
    );
    let mut i: usize = 0;
    while i < PUBLIC_KEY_SIZE {
        pub_key._b[i] = priv_key._pub_key._b[i];
        i += 1;
    }
    let neg_copy: Group_Element = priv_key._pub_key._neg_a;
    ge_set(&mut pub_key._neg_a, &neg_copy);
    pub_key._is_valid = priv_key._pub_key._is_valid;
    pub_key._is_initialized = priv_key._pub_key._is_initialized;
    return;
}

/// Write the byte-encoding of `pub_key` to `dst`.
pub fn public_key_bytes(pub_key: &Public_Key, dst: &mut [u8]) {
    assert!(
        pub_key._is_initialized,
        "crypto/ed25519: uninitialized public key"
    );
    assert!(
        dst.len() == PUBLIC_KEY_SIZE,
        "crypto/ed25519: invalid destination size"
    );
    let mut i: usize = 0;
    while i < PUBLIC_KEY_SIZE {
        dst[i] = pub_key._b[i];
        i += 1;
    }
    return;
}

/// Return true when two public keys are equal, in constant time.
pub fn public_key_equal(pub_key: &Public_Key, other: &Public_Key) -> bool {
    assert!(
        pub_key._is_initialized && other._is_initialized,
        "crypto/ed25519: uninitialized public key"
    );
    return compare_constant_time(&pub_key._b, &other._b) == 1;
}

/// Clear a public key to the uninitialized state.
pub fn public_key_clear(pub_key: &mut Public_Key) {
    *pub_key = Public_Key::default();
    compiler_fence(Ordering::SeqCst);
    return;
}

/// Verify that `sig` is a valid signature by `pub_key` over `msg`.
/// The optional `allow_small_order_a` parameter makes verification strictly compatible with FIPS 186-5 at the expense of SBS security. Doing so is NOT recommended, and the disallowed public keys all have a known discrete log.
pub fn verify(pub_key: &Public_Key, msg: &[u8], sig: &[u8], allow_small_order_a: bool) -> bool {
    if !pub_key._is_initialized {
        return false;
    }
    if sig.len() != SIGNATURE_SIZE {
        return false;
    }

    // This implementation opts for "Algorithm 2" from "Taming the Many EdDSAs": reject non-canonical S, reject non-canonical A/R, reject small-order A (unless explicitly relaxed), and use the cofactored verification equation.

    // 1. Reject the signature if S is not in the range [0, L).
    let mut s: Scalar = [0u64; 4];
    if !sc_set_bytes(&mut s, &sig[32..64]) {
        return false;
    }

    // 2. Reject the signature if A is one of the 8 small-order points.
    if !pub_key._is_valid && !allow_small_order_a {
        return false;
    }

    // 3. Reject the signature if A or R are non-canonical.
    let mut neg_r: Group_Element = Group_Element::default();
    if !ge_set_bytes(&mut neg_r, &sig[0..32]) {
        return false;
    }
    let neg_r_copy: Group_Element = neg_r;
    ge_negate(&mut neg_r, &neg_r_copy);

    // 4. h = SHA-512(R || A || M) mod L.
    let mut ctx: Context_512 = sha512::new_context_512();
    let mut h_bytes: [u8; 64] = [0u8; 64];
    sha512::init_512(&mut ctx);
    sha512::update(&mut ctx, &sig[0..32]);
    sha512::update(&mut ctx, &pub_key._b);
    sha512::update(&mut ctx, msg);
    sha512::finalize(&mut ctx, &mut h_bytes);

    let mut h: Scalar = [0u64; 4];
    sc_set_bytes_wide(&mut h, &h_bytes);

    // 5. Accept if 8(s*G) - 8R - 8(h*A) = 0.
    let mut v_point: Group_Element = Group_Element::default();
    ge_double_scalarmult_basepoint_vartime(&mut v_point, &h, &pub_key._neg_a, &s);
    let v_copy: Group_Element = v_point;
    ge_add(&mut v_point, &v_copy, &neg_r);

    return ge_is_small_order(&v_point);
}

#[cfg(test)]
mod ed25519_test;
