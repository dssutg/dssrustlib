//! Public elliptic-curve Diffie-Hellman key API used by the Noise protocol.
//! Only X25519 and X448 are implemented because Noise only defines Diffie-Hellman functions for those curves; the SECP256R1 and SECP384R1 enum variants are retained for API parity and are rejected by key operations.

use crate::crypto;
use crate::curve25519;
use crate::curve448;

/// Curve is the curve identifier associated with a given [Private_Key] or [Public_Key].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Curve {
    /// Invalid is the zero/uninitialized curve.
    #[default]
    Invalid,
    ///
    SECP256R1,
    ///
    SECP384R1,
    /// X25519 selects Curve25519 Diffie-Hellman.
    X25519,
    /// X448 selects Curve448 Diffie-Hellman.
    X448,
}

/// CURVE_NAMES is the Curve to curve name string.
pub const CURVE_NAMES: [&str; 5] = ["Invalid", "secp256r1", "secp384r1", "X25519", "X448"];

/// PRIVATE_KEY_SIZES is the Curve to private key size in bytes.
pub const PRIVATE_KEY_SIZES: [usize; 5] = [0, 32, 48, 32, 56];

/// PUBLIC_KEY_SIZES is the Curve to public key size in bytes.
pub const PUBLIC_KEY_SIZES: [usize; 5] = [0, 65, 97, 32, 56];

/// SHARED_SECRET_SIZES is the Curve to shared secret size in bytes.
pub const SHARED_SECRET_SIZES: [usize; 5] = [0, 32, 48, 32, 56];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Private_Key_Impl {
    None,
    X25519([u8; curve25519::SCALAR_SIZE]),
    X448([u8; curve448::SCALAR_SIZE]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Public_Key_Impl {
    None,
    X25519([u8; curve25519::POINT_SIZE]),
    X448([u8; curve448::POINT_SIZE]),
}

/// Private_Key is an ECDH private key.
/// WARNING: All fields are internal; use the free functions in this module to inspect or copy a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Private_Key {
    pub(crate) _curve: Curve,
    pub(crate) _impl: Private_Key_Impl,
    pub(crate) _pub_key: Public_Key,
}

/// Public_Key is an ECDH public key.
/// WARNING: All fields are internal; use the free functions in this module to inspect or copy a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Public_Key {
    pub(crate) _curve: Curve,
    pub(crate) _impl: Public_Key_Impl,
}

impl Default for Private_Key {
    fn default() -> Self {
        return Private_Key {
            _curve: Curve::Invalid,
            _impl: Private_Key_Impl::None,
            _pub_key: Public_Key::default(),
        };
    }
}

impl Default for Public_Key {
    fn default() -> Self {
        return Public_Key {
            _curve: Curve::Invalid,
            _impl: Public_Key_Impl::None,
        };
    }
}

// private_key_generate_public derives the public key from the private scalar.
fn private_key_generate_public(priv_key: &mut Private_Key) {
    match priv_key._impl {
        Private_Key_Impl::None => {
            priv_key._pub_key = Public_Key::default();
        }
        Private_Key_Impl::X25519(scalar) => {
            let mut point = [0u8; curve25519::POINT_SIZE];
            curve25519::scalarmult_basepoint(&mut point, &scalar);
            priv_key._pub_key._curve = Curve::X25519;
            priv_key._pub_key._impl = Public_Key_Impl::X25519(point);
        }
        Private_Key_Impl::X448(scalar) => {
            let mut point = [0u8; curve448::POINT_SIZE];
            curve448::scalarmult_basepoint(&mut point, &scalar);
            priv_key._pub_key._curve = Curve::X448;
            priv_key._pub_key._impl = Public_Key_Impl::X448(point);
        }
    }
    priv_key._pub_key._curve = priv_key._curve;
    return;
}

/// private_key_generate uses the system entropy source to generate a new [Private_Key]. It fails only if the system entropy source is unavailable.
pub fn private_key_generate(priv_key: &mut Private_Key, curve: Curve) -> bool {
    private_key_clear(priv_key);
    match curve {
        Curve::X25519 => {
            let mut scalar = [0u8; curve25519::SCALAR_SIZE];
            if !crypto::rand_bytes(&mut scalar) {
                return false;
            }
            priv_key._curve = Curve::X25519;
            priv_key._impl = Private_Key_Impl::X25519(scalar);
        }
        Curve::X448 => {
            let mut scalar = [0u8; curve448::SCALAR_SIZE];
            if !crypto::rand_bytes(&mut scalar) {
                return false;
            }
            priv_key._curve = Curve::X448;
            priv_key._impl = Private_Key_Impl::X448(scalar);
        }
        Curve::Invalid | Curve::SECP256R1 | Curve::SECP384R1 => {
            panic!("crypto/ecdh: invalid curve");
        }
    }
    private_key_generate_public(priv_key);
    return true;
}

/// private_key_set_bytes decodes a byte-encoded private key, and returns true if and only if the operation was successful.
pub fn private_key_set_bytes(priv_key: &mut Private_Key, curve: Curve, b: &[u8]) -> bool {
    private_key_clear(priv_key);
    let expected = match curve {
        Curve::X25519 => PRIVATE_KEY_SIZES[3],
        Curve::X448 => PRIVATE_KEY_SIZES[4],
        Curve::Invalid | Curve::SECP256R1 | Curve::SECP384R1 => {
            return false;
        }
    };
    if b.len() != expected {
        return false;
    }
    match curve {
        Curve::X25519 => {
            let mut scalar = [0u8; curve25519::SCALAR_SIZE];
            scalar.copy_from_slice(b);
            priv_key._curve = Curve::X25519;
            priv_key._impl = Private_Key_Impl::X25519(scalar);
        }
        Curve::X448 => {
            let mut scalar = [0u8; curve448::SCALAR_SIZE];
            scalar.copy_from_slice(b);
            priv_key._curve = Curve::X448;
            priv_key._impl = Private_Key_Impl::X448(scalar);
        }
        Curve::Invalid | Curve::SECP256R1 | Curve::SECP384R1 => {
            return false;
        }
    }
    private_key_generate_public(priv_key);
    return true;
}

/// private_key_set sets `priv_key` to `src`.
pub fn private_key_set(priv_key: &mut Private_Key, src: &Private_Key) {
    if src._curve == Curve::Invalid {
        private_key_clear(priv_key);
        return;
    }
    *priv_key = *src;
    return;
}

/// private_key_bytes sets `dst` to the byte encoding of `priv_key`.
pub fn private_key_bytes(priv_key: &Private_Key, dst: &mut [u8]) {
    assert!(
        priv_key._curve != Curve::Invalid,
        "crypto/ecdh: uninitialized private key"
    );
    let expected = PRIVATE_KEY_SIZES[priv_key._curve as usize];
    assert!(
        dst.len() == expected,
        "crypto/ecdh: invalid destination size"
    );
    match priv_key._impl {
        Private_Key_Impl::None => {
            panic!("crypto/ecdh: uninitialized private key");
        }
        Private_Key_Impl::X25519(scalar) => {
            dst.copy_from_slice(&scalar);
        }
        Private_Key_Impl::X448(scalar) => {
            dst.copy_from_slice(&scalar);
        }
    }
    return;
}

/// private_key_public_bytes sets `dst` to the byte encoding of the public key corresponding to `priv_key`.
pub fn private_key_public_bytes(priv_key: &Private_Key, dst: &mut [u8]) {
    public_key_bytes(&priv_key._pub_key, dst);
    return;
}

/// private_key_equal returns true if and only if the private keys are equal, in constant time.
pub fn private_key_equal(p: &Private_Key, q: &Private_Key) -> bool {
    if p._curve != q._curve {
        return false;
    }
    match p._impl {
        Private_Key_Impl::None => {
            return false;
        }
        Private_Key_Impl::X25519(a) => match q._impl {
            Private_Key_Impl::X25519(b) => {
                return crypto::compare_constant_time(&a, &b);
            }
            Private_Key_Impl::None | Private_Key_Impl::X448(_) => {
                return false;
            }
        },
        Private_Key_Impl::X448(a) => match q._impl {
            Private_Key_Impl::X448(b) => {
                return crypto::compare_constant_time(&a, &b);
            }
            Private_Key_Impl::None | Private_Key_Impl::X25519(_) => {
                return false;
            }
        },
    }
}

/// private_key_clear clears `priv_key` to the uninitialized state.
pub fn private_key_clear(priv_key: &mut Private_Key) {
    *priv_key = Private_Key::default();
    return;
}

/// public_key_set_bytes decodes a byte-encoded public key, and returns true if and only if the operation was successful.
pub fn public_key_set_bytes(pub_key: &mut Public_Key, curve: Curve, b: &[u8]) -> bool {
    public_key_clear(pub_key);
    let expected = match curve {
        Curve::X25519 => PUBLIC_KEY_SIZES[3],
        Curve::X448 => PUBLIC_KEY_SIZES[4],
        Curve::Invalid | Curve::SECP256R1 | Curve::SECP384R1 => {
            return false;
        }
    };
    if b.len() != expected {
        return false;
    }
    match curve {
        Curve::X25519 => {
            let mut point = [0u8; curve25519::POINT_SIZE];
            point.copy_from_slice(b);
            pub_key._curve = Curve::X25519;
            pub_key._impl = Public_Key_Impl::X25519(point);
        }
        Curve::X448 => {
            let mut point = [0u8; curve448::POINT_SIZE];
            point.copy_from_slice(b);
            pub_key._curve = Curve::X448;
            pub_key._impl = Public_Key_Impl::X448(point);
        }
        Curve::Invalid | Curve::SECP256R1 | Curve::SECP384R1 => {
            return false;
        }
    }
    return true;
}

/// public_key_set sets `pub_key` to `src`.
pub fn public_key_set(pub_key: &mut Public_Key, src: &Public_Key) {
    if src._curve == Curve::Invalid {
        public_key_clear(pub_key);
        return;
    }
    *pub_key = *src;
    return;
}

/// public_key_set_priv sets `pub_key` to the public component of `priv_key`.
pub fn public_key_set_priv(pub_key: &mut Public_Key, priv_key: &Private_Key) {
    assert!(
        priv_key._curve != Curve::Invalid,
        "crypto/ecdh: uninitialized private key"
    );
    *pub_key = priv_key._pub_key;
    return;
}

/// public_key_bytes sets `dst` to the byte encoding of `pub_key`.
pub fn public_key_bytes(pub_key: &Public_Key, dst: &mut [u8]) {
    assert!(
        pub_key._curve != Curve::Invalid,
        "crypto/ecdh: uninitialized public key"
    );
    let expected = PUBLIC_KEY_SIZES[pub_key._curve as usize];
    assert!(
        dst.len() == expected,
        "crypto/ecdh: invalid destination size"
    );
    match pub_key._impl {
        Public_Key_Impl::None => {
            panic!("crypto/ecdh: uninitialized public key");
        }
        Public_Key_Impl::X25519(point) => {
            dst.copy_from_slice(&point);
        }
        Public_Key_Impl::X448(point) => {
            dst.copy_from_slice(&point);
        }
    }
    return;
}

/// public_key_equal returns true if and only if the public keys are equal, in constant time.
pub fn public_key_equal(p: &Public_Key, q: &Public_Key) -> bool {
    if p._curve != q._curve {
        return false;
    }
    match p._impl {
        Public_Key_Impl::None => {
            return false;
        }
        Public_Key_Impl::X25519(a) => match q._impl {
            Public_Key_Impl::X25519(b) => {
                return crypto::compare_constant_time(&a, &b);
            }
            Public_Key_Impl::None | Public_Key_Impl::X448(_) => {
                return false;
            }
        },
        Public_Key_Impl::X448(a) => match q._impl {
            Public_Key_Impl::X448(b) => {
                return crypto::compare_constant_time(&a, &b);
            }
            Public_Key_Impl::None | Public_Key_Impl::X25519(_) => {
                return false;
            }
        },
    }
}

/// public_key_clear clears `pub_key` to the uninitialized state.
pub fn public_key_clear(pub_key: &mut Public_Key) {
    *pub_key = Public_Key::default();
    return;
}

/// ecdh performs an Elliptic Curve Diffie-Hellman key exchange between the private key and public key, writing the shared secret to `dst`.
/// The neutral element (an all-zero shared secret) is rejected as an error.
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
    match priv_key._curve {
        Curve::X25519 => match priv_key._impl {
            Private_Key_Impl::X25519(scalar) => match pub_key._impl {
                Public_Key_Impl::X25519(point) => {
                    curve25519::scalarmult(dst, &scalar, &point);
                }
                Public_Key_Impl::None | Public_Key_Impl::X448(_) => {
                    panic!("crypto/ecdh: curve mismatch");
                }
            },
            Private_Key_Impl::None | Private_Key_Impl::X448(_) => {
                panic!("crypto/ecdh: invalid curve");
            }
        },
        Curve::X448 => match priv_key._impl {
            Private_Key_Impl::X448(scalar) => match pub_key._impl {
                Public_Key_Impl::X448(point) => {
                    curve448::scalarmult(dst, &scalar, &point);
                }
                Public_Key_Impl::None | Public_Key_Impl::X25519(_) => {
                    panic!("crypto/ecdh: curve mismatch");
                }
            },
            Private_Key_Impl::None | Private_Key_Impl::X25519(_) => {
                panic!("crypto/ecdh: invalid curve");
            }
        },
        Curve::Invalid | Curve::SECP256R1 | Curve::SECP384R1 => {
            panic!("crypto/ecdh: invalid curve");
        }
    }
    return !crypto::is_zero_constant_time(dst);
}

/// curve_private returns the [Curve] used by a [Private_Key].
pub fn curve_private(k: &Private_Key) -> Curve {
    return k._curve;
}

/// curve_public returns the [Curve] used by a [Public_Key].
pub fn curve_public(k: &Public_Key) -> Curve {
    return k._curve;
}

/// private_key_size returns the key size of a [Private_Key] in bytes.
pub fn private_key_size(k: &Private_Key) -> usize {
    return PRIVATE_KEY_SIZES[k._curve as usize];
}

/// public_key_size returns the key size of a [Public_Key] in bytes.
pub fn public_key_size(k: &Public_Key) -> usize {
    return PUBLIC_KEY_SIZES[k._curve as usize];
}

/// shared_secret_size returns the shared secret size of a key exchange in bytes.
pub fn shared_secret_size(curve: Curve) -> usize {
    return SHARED_SECRET_SIZES[curve as usize];
}
