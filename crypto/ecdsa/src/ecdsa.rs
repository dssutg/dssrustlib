use crate::rng;
use crate::weierstrass_p256 as p256;
use crate::weierstrass_p384 as p384;

/// Curve is the curve identifier associated with a [Private_Key] or [Public_Key].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Curve {
    /// Invalid is the zero/uninitialized sentinel.
    Invalid,
    /// SECP256R1 selects NIST P-256.
    SECP256R1,
    /// SECP384R1 selects NIST P-384.
    SECP384R1,
}

/// CURVE_NAMES maps curve identifiers to their display names.
pub const CURVE_NAMES: [&str; 3] = ["Invalid", "secp256r1", "secp384r1"];
/// PRIVATE_KEY_SIZES maps curve identifiers to private key sizes in bytes.
pub const PRIVATE_KEY_SIZES: [usize; 3] = [0, p256::SC_SIZE, p384::SC_SIZE];
/// PUBLIC_KEY_SIZES maps curve identifiers to public key sizes in bytes.
pub const PUBLIC_KEY_SIZES: [usize; 3] = [0, 1 + 2 * p256::FE_SIZE, 1 + 2 * p384::FE_SIZE];
/// RAW_SIGNATURE_SIZES maps curve identifiers to raw signature sizes in bytes.
pub const RAW_SIGNATURE_SIZES: [usize; 3] = [0, 2 * p256::SC_SIZE, 2 * p384::SC_SIZE];

#[derive(Clone, Copy)]
pub(crate) enum Private_Impl {
    Invalid,
    P256(p256::Scalar),
    P384(p384::Scalar),
}

#[derive(Clone, Copy)]
pub(crate) enum Public_Impl {
    Invalid,
    P256(p256::Point),
    P384(p384::Point),
}

/// Private_Key is an ECDSA private key.
#[derive(Clone, Copy)]
pub struct Private_Key {
    pub(crate) _curve: Curve,
    pub(crate) _impl: Private_Impl,
    pub(crate) _pub_key: Public_Key,
}

impl Default for Private_Key {
    fn default() -> Private_Key {
        return Private_Key {
            _curve: Curve::Invalid,
            _impl: Private_Impl::Invalid,
            _pub_key: Public_Key::default(),
        };
    }
}

/// Public_Key is an ECDSA public key.
#[derive(Clone, Copy)]
pub struct Public_Key {
    pub(crate) _curve: Curve,
    pub(crate) _impl: Public_Impl,
}

impl Default for Public_Key {
    fn default() -> Public_Key {
        return Public_Key {
            _curve: Curve::Invalid,
            _impl: Public_Impl::Invalid,
        };
    }
}

///
pub trait Key {
    /// key_curve returns the key's curve.
    fn key_curve(&self) -> Curve;
    /// key_size_bytes returns the key's serialized byte size.
    fn key_size_bytes(&self) -> usize;
}

impl Key for Private_Key {
    fn key_curve(&self) -> Curve {
        return self._curve;
    }

    fn key_size_bytes(&self) -> usize {
        return PRIVATE_KEY_SIZES[self._curve as usize];
    }
}

impl Key for Public_Key {
    fn key_curve(&self) -> Curve {
        return self._curve;
    }

    fn key_size_bytes(&self) -> usize {
        return PUBLIC_KEY_SIZES[self._curve as usize];
    }
}

/// private_key_generate uses the system entropy source to generate a new [Private_Key] on curve.
pub fn private_key_generate(priv_key: &mut Private_Key, curve: Curve) -> bool {
    private_key_clear(priv_key);
    if !rng::HAS_RAND_BYTES {
        return false;
    }
    match curve {
        Curve::SECP256R1 => {
            let mut sc = [0u64; 4];
            p256::sc_set_random(&mut sc);
            priv_key._impl = Private_Impl::P256(sc);
        }
        Curve::SECP384R1 => {
            let mut sc = [0u64; 6];
            p384::sc_set_random(&mut sc);
            priv_key._impl = Private_Impl::P384(sc);
        }
        Curve::Invalid => {
            panic!("crypto/ecdsa: invalid curve");
        }
    }
    priv_key._curve = curve;
    private_key_generate_public(priv_key);
    return true;
}

/// private_key_set_bytes decodes a byte-encoded private key, returning true on success.
pub fn private_key_set_bytes(priv_key: &mut Private_Key, curve: Curve, b: &[u8]) -> bool {
    private_key_clear(priv_key);
    if b.len() != PRIVATE_KEY_SIZES[curve as usize] {
        return false;
    }
    match curve {
        Curve::SECP256R1 => {
            let mut sc = [0u64; 4];
            let did_reduce = p256::sc_set_bytes(&mut sc, b);
            let is_zero = p256::sc_is_zero(&sc) == 1;
            if did_reduce || is_zero {
                private_key_clear(priv_key);
                return false;
            }
            priv_key._impl = Private_Impl::P256(sc);
        }
        Curve::SECP384R1 => {
            let mut sc = [0u64; 6];
            let did_reduce = p384::sc_set_bytes(&mut sc, b);
            let is_zero = p384::sc_is_zero(&sc) == 1;
            if did_reduce || is_zero {
                private_key_clear(priv_key);
                return false;
            }
            priv_key._impl = Private_Impl::P384(sc);
        }
        Curve::Invalid => {
            panic!("crypto/ecdsa: invalid curve");
        }
    }
    priv_key._curve = curve;
    private_key_generate_public(priv_key);
    return true;
}

fn private_key_generate_public(priv_key: &mut Private_Key) {
    let curve = priv_key._curve;
    match curve {
        Curve::SECP256R1 => {
            let sc = match priv_key._impl {
                Private_Impl::P256(sc) => sc,
                Private_Impl::P384(_) => panic!("crypto/ecdsa: invalid curve"),
                Private_Impl::Invalid => panic!("crypto/ecdsa: invalid curve"),
            };
            let mut pub_key = p256::Point::default();
            p256::pt_scalar_mul_generator(&mut pub_key, &sc, false);
            let old = pub_key;
            p256::pt_rescale(&mut pub_key, &old);
            priv_key._pub_key._impl = Public_Impl::P256(pub_key);
        }
        Curve::SECP384R1 => {
            let sc = match priv_key._impl {
                Private_Impl::P384(sc) => sc,
                Private_Impl::P256(_) => panic!("crypto/ecdsa: invalid curve"),
                Private_Impl::Invalid => panic!("crypto/ecdsa: invalid curve"),
            };
            let mut pub_key = p384::Point::default();
            p384::pt_scalar_mul_generator(&mut pub_key, &sc, false);
            let old = pub_key;
            p384::pt_rescale(&mut pub_key, &old);
            priv_key._pub_key._impl = Public_Impl::P384(pub_key);
        }
        Curve::Invalid => {
            panic!("crypto/ecdsa: invalid curve");
        }
    }
    priv_key._pub_key._curve = curve;
    return;
}

/// private_key_bytes writes the byte-encoding of priv_key into dst.
pub fn private_key_bytes(priv_key: &Private_Key, dst: &mut [u8]) {
    assert!(
        priv_key._curve != Curve::Invalid,
        "crypto/ecdsa: uninitialized private key"
    );
    assert!(
        dst.len() == PRIVATE_KEY_SIZES[priv_key._curve as usize],
        "crypto/ecdsa: invalid destination size"
    );
    match priv_key._curve {
        Curve::SECP256R1 => {
            let sc = match priv_key._impl {
                Private_Impl::P256(sc) => sc,
                Private_Impl::P384(_) => panic!("crypto/ecdsa: invalid curve"),
                Private_Impl::Invalid => panic!("crypto/ecdsa: invalid curve"),
            };
            p256::sc_bytes(dst, &sc);
        }
        Curve::SECP384R1 => {
            let sc = match priv_key._impl {
                Private_Impl::P384(sc) => sc,
                Private_Impl::P256(_) => panic!("crypto/ecdsa: invalid curve"),
                Private_Impl::Invalid => panic!("crypto/ecdsa: invalid curve"),
            };
            p384::sc_bytes(dst, &sc);
        }
        Curve::Invalid => {
            panic!("crypto/ecdsa: invalid curve");
        }
    }
    return;
}

/// private_key_public_bytes writes the public key corresponding to priv_key into dst.
pub fn private_key_public_bytes(priv_key: &Private_Key, dst: &mut [u8]) {
    public_key_bytes(&priv_key._pub_key, dst);
    return;
}

/// private_key_set sets priv_key to src.
pub fn private_key_set(priv_key: &mut Private_Key, src: &Private_Key) {
    if src._curve == Curve::Invalid {
        private_key_clear(priv_key);
        return;
    }
    priv_key._curve = src._curve;
    priv_key._impl = src._impl;
    public_key_set(&mut priv_key._pub_key, &src._pub_key);
    return;
}

/// private_key_equal returns true if and only if the private keys are equal, in constant time.
pub fn private_key_equal(p: &Private_Key, q: &Private_Key) -> bool {
    if p._curve != q._curve {
        return false;
    }
    match p._curve {
        Curve::SECP256R1 => {
            let sp = match p._impl {
                Private_Impl::P256(sc) => sc,
                Private_Impl::P384(_) => return false,
                Private_Impl::Invalid => return false,
            };
            let sq = match q._impl {
                Private_Impl::P256(sc) => sc,
                Private_Impl::P384(_) => return false,
                Private_Impl::Invalid => return false,
            };
            return p256::sc_equal(&sp, &sq) == 1;
        }
        Curve::SECP384R1 => {
            let sp = match p._impl {
                Private_Impl::P384(sc) => sc,
                Private_Impl::P256(_) => return false,
                Private_Impl::Invalid => return false,
            };
            let sq = match q._impl {
                Private_Impl::P384(sc) => sc,
                Private_Impl::P256(_) => return false,
                Private_Impl::Invalid => return false,
            };
            return p384::sc_equal(&sp, &sq) == 1;
        }
        Curve::Invalid => return false,
    }
}

/// private_key_clear clears priv_key to the uninitialized state.
pub fn private_key_clear(priv_key: &mut Private_Key) {
    *priv_key = Private_Key::default();
    std::hint::black_box(priv_key);
    return;
}

/// public_key_set_bytes decodes a byte-encoded public key, returning true on success.
pub fn public_key_set_bytes(pub_key: &mut Public_Key, curve: Curve, b: &[u8]) -> bool {
    public_key_clear(pub_key);
    if b.len() != PUBLIC_KEY_SIZES[curve as usize] {
        return false;
    }
    match curve {
        Curve::SECP256R1 => {
            if b[0] != p256::SEC_PREFIX_UNCOMPRESSED {
                return false;
            }
            let mut pt = p256::Point::default();
            let ok = p256::pt_set_sec_bytes(&mut pt, b);
            if !ok || p256::pt_is_identity(&pt) == 1 {
                public_key_clear(pub_key);
                return false;
            }
            pub_key._impl = Public_Impl::P256(pt);
        }
        Curve::SECP384R1 => {
            if b[0] != p384::SEC_PREFIX_UNCOMPRESSED {
                return false;
            }
            let mut pt = p384::Point::default();
            let ok = p384::pt_set_sec_bytes(&mut pt, b);
            if !ok || p384::pt_is_identity(&pt) == 1 {
                public_key_clear(pub_key);
                return false;
            }
            pub_key._impl = Public_Impl::P384(pt);
        }
        Curve::Invalid => {
            panic!("crypto/ecdsa: invalid curve");
        }
    }
    pub_key._curve = curve;
    return true;
}

/// public_key_set sets pub_key to src.
pub fn public_key_set(pub_key: &mut Public_Key, src: &Public_Key) {
    if src._curve == Curve::Invalid {
        public_key_clear(pub_key);
        return;
    }
    *pub_key = *src;
    return;
}

/// public_key_set_priv sets pub_key to the public component of priv_key.
pub fn public_key_set_priv(pub_key: &mut Public_Key, priv_key: &Private_Key) {
    assert!(
        priv_key._curve != Curve::Invalid,
        "crypto/ecdsa: uninitialized private key"
    );
    public_key_clear(pub_key);
    *pub_key = priv_key._pub_key;
    return;
}

/// public_key_bytes writes the byte-encoding of pub_key into dst.
pub fn public_key_bytes(pub_key: &Public_Key, dst: &mut [u8]) {
    assert!(
        pub_key._curve != Curve::Invalid,
        "crypto/ecdsa: uninitialized public key"
    );
    assert!(
        dst.len() == PUBLIC_KEY_SIZES[pub_key._curve as usize],
        "crypto/ecdsa: invalid destination size"
    );
    match pub_key._curve {
        Curve::SECP256R1 => {
            let pt = match pub_key._impl {
                Public_Impl::P256(pt) => pt,
                Public_Impl::P384(_) => panic!("crypto/ecdsa: invalid curve"),
                Public_Impl::Invalid => panic!("crypto/ecdsa: invalid curve"),
            };
            dst[0] = p256::SEC_PREFIX_UNCOMPRESSED;
            p256::fe_bytes(&mut dst[1..1 + p256::FE_SIZE], &pt.x);
            p256::fe_bytes(&mut dst[1 + p256::FE_SIZE..], &pt.y);
        }
        Curve::SECP384R1 => {
            let pt = match pub_key._impl {
                Public_Impl::P384(pt) => pt,
                Public_Impl::P256(_) => panic!("crypto/ecdsa: invalid curve"),
                Public_Impl::Invalid => panic!("crypto/ecdsa: invalid curve"),
            };
            dst[0] = p384::SEC_PREFIX_UNCOMPRESSED;
            p384::fe_bytes(&mut dst[1..1 + p384::FE_SIZE], &pt.x);
            p384::fe_bytes(&mut dst[1 + p384::FE_SIZE..], &pt.y);
        }
        Curve::Invalid => {
            panic!("crypto/ecdsa: invalid curve");
        }
    }
    return;
}

/// public_key_equal returns true if and only if the public keys are equal, in constant time.
pub fn public_key_equal(p: &Public_Key, q: &Public_Key) -> bool {
    if p._curve != q._curve {
        return false;
    }
    match p._curve {
        Curve::SECP256R1 => {
            let pp = match p._impl {
                Public_Impl::P256(pt) => pt,
                Public_Impl::P384(_) => panic!("crypto/ecdsa: invalid curve"),
                Public_Impl::Invalid => panic!("crypto/ecdsa: invalid curve"),
            };
            let qq = match q._impl {
                Public_Impl::P256(pt) => pt,
                Public_Impl::P384(_) => panic!("crypto/ecdsa: invalid curve"),
                Public_Impl::Invalid => panic!("crypto/ecdsa: invalid curve"),
            };
            return p256::pt_equal(&pp, &qq) == 1;
        }
        Curve::SECP384R1 => {
            let pp = match p._impl {
                Public_Impl::P384(pt) => pt,
                Public_Impl::P256(_) => panic!("crypto/ecdsa: invalid curve"),
                Public_Impl::Invalid => panic!("crypto/ecdsa: invalid curve"),
            };
            let qq = match q._impl {
                Public_Impl::P384(pt) => pt,
                Public_Impl::P256(_) => panic!("crypto/ecdsa: invalid curve"),
                Public_Impl::Invalid => panic!("crypto/ecdsa: invalid curve"),
            };
            return p384::pt_equal(&pp, &qq) == 1;
        }
        Curve::Invalid => {
            panic!("crypto/ecdsa: invalid curve");
        }
    }
}

/// public_key_clear clears pub_key to the uninitialized state.
pub fn public_key_clear(pub_key: &mut Public_Key) {
    *pub_key = Public_Key::default();
    std::hint::black_box(pub_key);
    return;
}

/// curve returns the [Curve] used by a [Private_Key] or [Public_Key].
pub fn curve<T: Key>(k: &T) -> Curve {
    return k.key_curve();
}

/// key_size returns the key size in bytes for a [Private_Key] or [Public_Key].
pub fn key_size<T: Key>(k: &T) -> usize {
    return k.key_size_bytes();
}
