//! A generic interface to Elliptic Curve Diffie-Hellman key exchange.
//! It supports secp256r1, secp384r1, X25519, and X448 private/public key generation, byte encoding, comparison, and shared-secret derivation.
//! Its secp256r1/secp384r1 backend is derived from the fiat-crypto project (BSD 1-Clause).
//! The compact Weierstrass scalar-multiplication path is used instead of precomputed tables.
#![allow(non_camel_case_types, non_upper_case_globals)]

#[cfg(unix)]
use std::fs::File;
#[cfg(unix)]
use std::io::Read;
use std::sync::atomic::compiler_fence;
use std::sync::atomic::Ordering;

mod field_curve25519;
mod field_curve448;
mod mont;
mod weierstrass;
mod x25519;
mod x448;

use weierstrass as secec;

/// Curve identifier associated with a `Private_Key` or `Public_Key`.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
#[repr(usize)]
pub enum Curve {
    /// Invalid / uninitialized curve.
    #[default]
    Invalid,
    /// NIST P-256 (secp256r1).
    SECP256R1,
    /// NIST P-384 (secp384r1).
    SECP384R1,
    /// Curve25519 (X25519).
    X25519,
    /// Curve448 (X448).
    X448,
}

/// `Curve` to curve name string, indexed by `curve as usize`.
pub const CURVE_NAMES: [&str; 5] = ["Invalid", "secp256r1", "secp384r1", "X25519", "X448"];

/// `Curve` to private key size in bytes, indexed by `curve as usize`.
pub const PRIVATE_KEY_SIZES: [usize; 5] = [0, 32, 48, 32, 56];

/// `Curve` to public key size in bytes, indexed by `curve as usize`.
pub const PUBLIC_KEY_SIZES: [usize; 5] = [0, 65, 97, 32, 56];

/// `Curve` to shared secret size in bytes, indexed by `curve as usize`.
pub const SHARED_SECRET_SIZES: [usize; 5] = [0, 32, 48, 32, 56];

const HAS_RAND_BYTES: bool = cfg!(any(unix, windows));

#[derive(Clone, Copy, Default)]
enum Priv_Impl {
    #[default]
    Invalid,
    P256r1(secec::Scalar),
    P384r1(secec::Scalar),
    X25519([u8; 32]),
    X448([u8; 56]),
}

#[derive(Clone, Copy, Default)]
enum Pub_Impl {
    #[default]
    Invalid,
    P256r1(secec::Point),
    P384r1(secec::Point),
    X25519([u8; 32]),
    X448([u8; 56]),
}

/// An ECDH private key.
/// WARNING: All members are internal and the structure is intended to be opaque.
#[derive(Clone, Copy, Default)]
pub struct Private_Key {
    _curve: Curve,
    _impl: Priv_Impl,
    _pub_key: Public_Key,
}

/// An ECDH public key.
/// WARNING: All members are internal and the structure is intended to be opaque.
#[derive(Clone, Copy, Default)]
pub struct Public_Key {
    _curve: Curve,
    _impl: Pub_Impl,
}

/// Fill `dst` with bytes from the system entropy source.
#[cfg(unix)]
pub(crate) fn rand_bytes(dst: &mut [u8]) -> bool {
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
pub(crate) fn rand_bytes(dst: &mut [u8]) -> bool {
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
pub(crate) fn rand_bytes(_dst: &mut [u8]) -> bool {
    return false;
}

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

fn is_zero_constant_time(b: &[u8]) -> i32 {
    let mut v: u8 = 0;
    let mut i: usize = 0;
    while i < b.len() {
        v |= b[i];
        i += 1;
    }
    let q: u32 = v as u32;
    let eq: u32 = ((q.wrapping_sub(1)) >> 31) & 1;
    return eq as i32;
}

fn zero_explicit_bytes(buf: &mut [u8]) {
    let mut i: usize = 0;
    while i < buf.len() {
        buf[i] = 0;
        i += 1;
    }
    compiler_fence(Ordering::SeqCst);
    return;
}

fn extract_pub_p256(k: &Public_Key) -> secec::Point {
    match k._impl {
        Pub_Impl::P256r1(pt) => return pt,
        Pub_Impl::Invalid => panic!("crypto/ecdh: curve mismatch"),
        Pub_Impl::P384r1(_) => panic!("crypto/ecdh: curve mismatch"),
        Pub_Impl::X25519(_) => panic!("crypto/ecdh: curve mismatch"),
        Pub_Impl::X448(_) => panic!("crypto/ecdh: curve mismatch"),
    }
}

fn extract_pub_p384(k: &Public_Key) -> secec::Point {
    match k._impl {
        Pub_Impl::P384r1(pt) => return pt,
        Pub_Impl::Invalid => panic!("crypto/ecdh: curve mismatch"),
        Pub_Impl::P256r1(_) => panic!("crypto/ecdh: curve mismatch"),
        Pub_Impl::X25519(_) => panic!("crypto/ecdh: curve mismatch"),
        Pub_Impl::X448(_) => panic!("crypto/ecdh: curve mismatch"),
    }
}

fn extract_pub_x25519(k: &Public_Key) -> [u8; 32] {
    match k._impl {
        Pub_Impl::X25519(b) => return b,
        Pub_Impl::Invalid => panic!("crypto/ecdh: curve mismatch"),
        Pub_Impl::P256r1(_) => panic!("crypto/ecdh: curve mismatch"),
        Pub_Impl::P384r1(_) => panic!("crypto/ecdh: curve mismatch"),
        Pub_Impl::X448(_) => panic!("crypto/ecdh: curve mismatch"),
    }
}

fn extract_pub_x448(k: &Public_Key) -> [u8; 56] {
    match k._impl {
        Pub_Impl::X448(b) => return b,
        Pub_Impl::Invalid => panic!("crypto/ecdh: curve mismatch"),
        Pub_Impl::P256r1(_) => panic!("crypto/ecdh: curve mismatch"),
        Pub_Impl::P384r1(_) => panic!("crypto/ecdh: curve mismatch"),
        Pub_Impl::X25519(_) => panic!("crypto/ecdh: curve mismatch"),
    }
}

fn generate_public(priv_key: &mut Private_Key) {
    let impl_copy: Priv_Impl = priv_key._impl;
    match impl_copy {
        Priv_Impl::Invalid => panic!("crypto/ecdh: invalid curve"),
        Priv_Impl::P256r1(sc) => {
            let mut pub_pt: secec::Point = secec::Point::default();
            secec::pt_scalar_mul_generator(secec::Curve::P256r1, &mut pub_pt, &sc, false);
            let src: secec::Point = pub_pt;
            secec::pt_rescale(secec::Curve::P256r1, &mut pub_pt, &src);
            priv_key._pub_key._impl = Pub_Impl::P256r1(pub_pt);
            priv_key._pub_key._curve = Curve::SECP256R1;
        }
        Priv_Impl::P384r1(sc) => {
            let mut pub_pt: secec::Point = secec::Point::default();
            secec::pt_scalar_mul_generator(secec::Curve::P384r1, &mut pub_pt, &sc, false);
            let src: secec::Point = pub_pt;
            secec::pt_rescale(secec::Curve::P384r1, &mut pub_pt, &src);
            priv_key._pub_key._impl = Pub_Impl::P384r1(pub_pt);
            priv_key._pub_key._curve = Curve::SECP384R1;
        }
        Priv_Impl::X25519(sc) => {
            let mut pub_buf: [u8; 32] = [0u8; 32];
            x25519::scalarmult_basepoint(&mut pub_buf, &sc);
            priv_key._pub_key._impl = Pub_Impl::X25519(pub_buf);
            priv_key._pub_key._curve = Curve::X25519;
        }
        Priv_Impl::X448(sc) => {
            let mut pub_buf: [u8; 56] = [0u8; 56];
            x448::scalarmult_basepoint(&mut pub_buf, &sc);
            priv_key._pub_key._impl = Pub_Impl::X448(pub_buf);
            priv_key._pub_key._curve = Curve::X448;
        }
    }
    return;
}

/// Generate a new private key from the system entropy source for `curve`.
/// Returns false only when the entropy source is unavailable or fails.
pub fn private_key_generate(priv_key: &mut Private_Key, curve: Curve) -> bool {
    private_key_clear(priv_key);

    if !HAS_RAND_BYTES {
        return false;
    }

    match curve {
        Curve::Invalid => panic!("crypto/ecdh: invalid curve"),
        Curve::SECP256R1 => {
            let mut sc: secec::Scalar = [0u64; 6];
            secec::sc_set_random(secec::Curve::P256r1, &mut sc);
            priv_key._impl = Priv_Impl::P256r1(sc);
            priv_key._curve = curve;
        }
        Curve::SECP384R1 => {
            let mut sc: secec::Scalar = [0u64; 6];
            secec::sc_set_random(secec::Curve::P384r1, &mut sc);
            priv_key._impl = Priv_Impl::P384r1(sc);
            priv_key._curve = curve;
        }
        Curve::X25519 => {
            let mut b: [u8; 32] = [0u8; 32];
            let ok: bool = rand_bytes(&mut b);
            if !ok {
                zero_explicit_bytes(&mut b);
                return false;
            }
            priv_key._impl = Priv_Impl::X25519(b);
            priv_key._curve = curve;
            zero_explicit_bytes(&mut b);
        }
        Curve::X448 => {
            let mut b: [u8; 56] = [0u8; 56];
            let ok: bool = rand_bytes(&mut b);
            if !ok {
                zero_explicit_bytes(&mut b);
                return false;
            }
            priv_key._impl = Priv_Impl::X448(b);
            priv_key._curve = curve;
            zero_explicit_bytes(&mut b);
        }
    }
    generate_public(priv_key);
    return true;
}

/// Decode a byte-encoded private key for `curve`. Returns true on success.
pub fn private_key_set_bytes(priv_key: &mut Private_Key, curve: Curve, b: &[u8]) -> bool {
    private_key_clear(priv_key);

    if b.len() != PRIVATE_KEY_SIZES[curve as usize] {
        return false;
    }

    match curve {
        Curve::Invalid => panic!("crypto/ecdh: invalid curve"),
        Curve::SECP256R1 => {
            let mut sc: secec::Scalar = [0u64; 6];
            let did_reduce: bool = secec::sc_from_bytes(secec::Curve::P256r1, &mut sc, b);
            let is_zero: bool = secec::sc_is_zero(secec::Curve::P256r1, &sc) == 1;
            // Reject 0 and scalars not less than the curve order.
            if did_reduce || is_zero {
                private_key_clear(priv_key);
                return false;
            }
            priv_key._impl = Priv_Impl::P256r1(sc);
            priv_key._curve = curve;
        }
        Curve::SECP384R1 => {
            let mut sc: secec::Scalar = [0u64; 6];
            let did_reduce: bool = secec::sc_from_bytes(secec::Curve::P384r1, &mut sc, b);
            let is_zero: bool = secec::sc_is_zero(secec::Curve::P384r1, &sc) == 1;
            if did_reduce || is_zero {
                private_key_clear(priv_key);
                return false;
            }
            priv_key._impl = Priv_Impl::P384r1(sc);
            priv_key._curve = curve;
        }
        Curve::X25519 => {
            let mut buf: [u8; 32] = [0u8; 32];
            let mut i: usize = 0;
            while i < 32 {
                buf[i] = b[i];
                i += 1;
            }
            priv_key._impl = Priv_Impl::X25519(buf);
            priv_key._curve = curve;
        }
        Curve::X448 => {
            let mut buf: [u8; 56] = [0u8; 56];
            let mut i: usize = 0;
            while i < 56 {
                buf[i] = b[i];
                i += 1;
            }
            priv_key._impl = Priv_Impl::X448(buf);
            priv_key._curve = curve;
        }
    }
    generate_public(priv_key);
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
            if src_key._curve == Curve::Invalid {
                private_key_clear(priv_key);
                return;
            }
            priv_key._curve = src_key._curve;
            priv_key._impl = src_key._impl;
            public_key_set(&mut priv_key._pub_key, Some(&src_key._pub_key));
            return;
        }
    }
}

/// Write the byte-encoding of `priv_key` to `dst`. Panics if uninitialized or if the destination has the wrong size.
pub fn private_key_bytes(priv_key: &Private_Key, dst: &mut [u8]) {
    assert!(
        priv_key._curve != Curve::Invalid,
        "crypto/ecdh: uninitialized private key"
    );
    assert!(
        dst.len() == PRIVATE_KEY_SIZES[priv_key._curve as usize],
        "crypto/ecdh: invalid destination size"
    );

    match priv_key._impl {
        Priv_Impl::Invalid => panic!("crypto/ecdh: invalid curve"),
        Priv_Impl::P256r1(sc) => {
            secec::sc_bytes(secec::Curve::P256r1, dst, &sc);
        }
        Priv_Impl::P384r1(sc) => {
            secec::sc_bytes(secec::Curve::P384r1, dst, &sc);
        }
        Priv_Impl::X25519(sc) => {
            let mut i: usize = 0;
            while i < 32 {
                dst[i] = sc[i];
                i += 1;
            }
        }
        Priv_Impl::X448(sc) => {
            let mut i: usize = 0;
            while i < 56 {
                dst[i] = sc[i];
                i += 1;
            }
        }
    }
    return;
}

/// Write the byte-encoding of the public key corresponding to `priv_key` to `dst`.
pub fn private_key_public_bytes(priv_key: &Private_Key, dst: &mut [u8]) {
    public_key_bytes(&priv_key._pub_key, dst);
    return;
}

/// Return true when two private keys are equal, in constant time.
pub fn private_key_equal(p: &Private_Key, q: &Private_Key) -> bool {
    if p._curve != q._curve {
        return false;
    }
    if p._curve == Curve::Invalid {
        return false;
    }
    let size: usize = PRIVATE_KEY_SIZES[p._curve as usize];
    let mut bp: [u8; 56] = [0u8; 56];
    let mut bq: [u8; 56] = [0u8; 56];
    private_key_bytes(p, &mut bp[0..size]);
    private_key_bytes(q, &mut bq[0..size]);
    let eq: bool = compare_constant_time(&bp[0..size], &bq[0..size]) == 1;
    zero_explicit_bytes(&mut bp);
    zero_explicit_bytes(&mut bq);
    return eq;
}

/// Clear a private key to the uninitialized state.
pub fn private_key_clear(priv_key: &mut Private_Key) {
    *priv_key = Private_Key::default();
    compiler_fence(Ordering::SeqCst);
    return;
}

/// Decode a byte-encoded public key for `curve`. Returns true on success.
pub fn public_key_set_bytes(pub_key: &mut Public_Key, curve: Curve, b: &[u8]) -> bool {
    public_key_clear(pub_key);

    if b.len() != PUBLIC_KEY_SIZES[curve as usize] {
        return false;
    }

    match curve {
        Curve::Invalid => panic!("crypto/ecdh: invalid curve"),
        Curve::SECP256R1 => {
            if b[0] != secec::SEC_PREFIX_UNCOMPRESSED {
                return false;
            }
            let mut pt: secec::Point = secec::Point::default();
            let ok: bool = secec::pt_set_sec_bytes(secec::Curve::P256r1, &mut pt, b);
            if !ok || secec::pt_is_identity(secec::Curve::P256r1, &pt) == 1 {
                return false;
            }
            pub_key._impl = Pub_Impl::P256r1(pt);
            pub_key._curve = curve;
        }
        Curve::SECP384R1 => {
            if b[0] != secec::SEC_PREFIX_UNCOMPRESSED {
                return false;
            }
            let mut pt: secec::Point = secec::Point::default();
            let ok: bool = secec::pt_set_sec_bytes(secec::Curve::P384r1, &mut pt, b);
            if !ok || secec::pt_is_identity(secec::Curve::P384r1, &pt) == 1 {
                return false;
            }
            pub_key._impl = Pub_Impl::P384r1(pt);
            pub_key._curve = curve;
        }
        Curve::X25519 => {
            let mut buf: [u8; 32] = [0u8; 32];
            let mut i: usize = 0;
            while i < 32 {
                buf[i] = b[i];
                i += 1;
            }
            pub_key._impl = Pub_Impl::X25519(buf);
            pub_key._curve = curve;
        }
        Curve::X448 => {
            let mut buf: [u8; 56] = [0u8; 56];
            let mut i: usize = 0;
            while i < 56 {
                buf[i] = b[i];
                i += 1;
            }
            pub_key._impl = Pub_Impl::X448(buf);
            pub_key._curve = curve;
        }
    }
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
            if src_key._curve == Curve::Invalid {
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
        priv_key._curve != Curve::Invalid,
        "crypto/ecdh: uninitialized private key"
    );
    public_key_clear(pub_key);
    *pub_key = priv_key._pub_key;
    return;
}

/// Write the byte-encoding of `pub_key` to `dst`.
pub fn public_key_bytes(pub_key: &Public_Key, dst: &mut [u8]) {
    assert!(
        pub_key._curve != Curve::Invalid,
        "crypto/ecdh: uninitialized public key"
    );
    assert!(
        dst.len() == PUBLIC_KEY_SIZES[pub_key._curve as usize],
        "crypto/ecdh: invalid destination size"
    );

    match pub_key._impl {
        Pub_Impl::Invalid => panic!("crypto/ecdh: invalid curve"),
        Pub_Impl::P256r1(pt) => {
            let mut affine: secec::Point = pt;
            let src: secec::Point = pt;
            secec::pt_rescale(secec::Curve::P256r1, &mut affine, &src);
            let mut xb: [u8; 48] = [0u8; 48];
            let mut yb: [u8; 48] = [0u8; 48];
            secec::fe_to_bytes(secec::Curve::P256r1, &mut xb[0..32], &affine.x);
            secec::fe_to_bytes(secec::Curve::P256r1, &mut yb[0..32], &affine.y);
            dst[0] = secec::SEC_PREFIX_UNCOMPRESSED;
            let mut i: usize = 0;
            while i < 32 {
                dst[1 + i] = xb[i];
                dst[1 + 32 + i] = yb[i];
                i += 1;
            }
        }
        Pub_Impl::P384r1(pt) => {
            let mut affine: secec::Point = pt;
            let src: secec::Point = pt;
            secec::pt_rescale(secec::Curve::P384r1, &mut affine, &src);
            let mut xb: [u8; 48] = [0u8; 48];
            let mut yb: [u8; 48] = [0u8; 48];
            secec::fe_to_bytes(secec::Curve::P384r1, &mut xb[0..48], &affine.x);
            secec::fe_to_bytes(secec::Curve::P384r1, &mut yb[0..48], &affine.y);
            dst[0] = secec::SEC_PREFIX_UNCOMPRESSED;
            let mut i: usize = 0;
            while i < 48 {
                dst[1 + i] = xb[i];
                dst[1 + 48 + i] = yb[i];
                i += 1;
            }
        }
        Pub_Impl::X25519(pt) => {
            let mut i: usize = 0;
            while i < 32 {
                dst[i] = pt[i];
                i += 1;
            }
        }
        Pub_Impl::X448(pt) => {
            let mut i: usize = 0;
            while i < 56 {
                dst[i] = pt[i];
                i += 1;
            }
        }
    }
    return;
}

/// Return true when two public keys are equal, in constant time.
pub fn public_key_equal(p: &Public_Key, q: &Public_Key) -> bool {
    if p._curve != q._curve {
        return false;
    }
    assert!(p._curve != Curve::Invalid, "crypto/ecdh: invalid curve");
    let size: usize = PUBLIC_KEY_SIZES[p._curve as usize];
    let mut bp: [u8; 97] = [0u8; 97];
    let mut bq: [u8; 97] = [0u8; 97];
    public_key_bytes(p, &mut bp[0..size]);
    public_key_bytes(q, &mut bq[0..size]);
    return compare_constant_time(&bp[0..size], &bq[0..size]) == 1;
}

/// Clear a public key to the uninitialized state.
pub fn public_key_clear(pub_key: &mut Public_Key) {
    *pub_key = Public_Key::default();
    compiler_fence(Ordering::SeqCst);
    return;
}

/// Perform ECDH between `priv_key` and `pub_key`, writing the shared secret to `dst`.
/// The neutral element is rejected as an error.
pub fn ecdh(priv_key: &Private_Key, pub_key: &Public_Key, dst: &mut [u8]) -> bool {
    assert!(
        priv_key._curve == pub_key._curve,
        "crypto/ecdh: curve mismatch"
    );
    assert!(
        pub_key._curve != Curve::Invalid,
        "crypto/ecdh: uninitialized public key"
    );
    assert!(
        dst.len() == SHARED_SECRET_SIZES[priv_key._curve as usize],
        "crypto/ecdh: invalid shared secret size"
    );

    match priv_key._impl {
        Priv_Impl::Invalid => panic!("crypto/ecdh: invalid curve"),
        Priv_Impl::P256r1(sc) => {
            let pt: secec::Point = extract_pub_p256(pub_key);
            let mut ss: secec::Point = secec::Point::default();
            secec::pt_scalar_mul(secec::Curve::P256r1, &mut ss, &pt, &sc, false);
            let mut empty: [u8; 0] = [];
            return secec::pt_bytes(secec::Curve::P256r1, dst, &mut empty, &ss);
        }
        Priv_Impl::P384r1(sc) => {
            let pt: secec::Point = extract_pub_p384(pub_key);
            let mut ss: secec::Point = secec::Point::default();
            secec::pt_scalar_mul(secec::Curve::P384r1, &mut ss, &pt, &sc, false);
            let mut empty: [u8; 0] = [];
            return secec::pt_bytes(secec::Curve::P384r1, dst, &mut empty, &ss);
        }
        Priv_Impl::X25519(sc) => {
            let pt: [u8; 32] = extract_pub_x25519(pub_key);
            x25519::scalarmult(dst, &sc, &pt);
            return is_zero_constant_time(dst) == 0;
        }
        Priv_Impl::X448(sc) => {
            let pt: [u8; 56] = extract_pub_x448(pub_key);
            x448::scalarmult(dst, &sc, &pt);
            return is_zero_constant_time(dst) == 0;
        }
    }
}

/// Return the `Curve` used by a `Public_Key`.
pub fn curve(k: &Public_Key) -> Curve {
    return k._curve;
}

/// Return the `Curve` used by a `Private_Key`.
pub fn private_key_curve(k: &Private_Key) -> Curve {
    return k._curve;
}

/// Return the key size in bytes of a `Public_Key`.
pub fn key_size(k: &Public_Key) -> usize {
    return PUBLIC_KEY_SIZES[k._curve as usize];
}

/// Return the key size in bytes of a `Private_Key`.
pub fn private_key_size(k: &Private_Key) -> usize {
    return PRIVATE_KEY_SIZES[k._curve as usize];
}

/// Return the shared secret size in bytes for the key's curve.
pub fn shared_secret_size(k: &Public_Key) -> usize {
    return SHARED_SECRET_SIZES[k._curve as usize];
}

/// Return the shared secret size in bytes for a private key's curve.
pub fn private_shared_secret_size(k: &Private_Key) -> usize {
    return SHARED_SECRET_SIZES[k._curve as usize];
}

#[cfg(test)]
mod ecdh_test;
