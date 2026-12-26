//! ECDH key exchange for X25519, X448, P-256 and P-384 used by TLS.

use crate::x509::bigint::{BigUint, Mont};
use crate::x509::ec;

/// Curve is an ECDH curve selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Curve {
    /// Invalid/uninitialized curve.
    Invalid,
    /// secp256r1.
    SECP256R1,
    /// secp384r1.
    SECP384R1,
    /// X25519.
    X25519,
    /// X448.
    X448,
}

/// PRIVATE_KEY_SIZES is the private key size per curve in bytes.
pub(crate) const PRIVATE_KEY_SIZES: [usize; 5] = [0, 32, 48, 32, 56];
/// PUBLIC_KEY_SIZES is the public key size per curve in bytes.
pub(crate) const PUBLIC_KEY_SIZES: [usize; 5] = [0, 65, 97, 32, 56];
/// SHARED_SECRET_SIZES is the shared secret size per curve in bytes.
pub(crate) const SHARED_SECRET_SIZES: [usize; 5] = [0, 32, 48, 32, 56];

/// Private_Key is an ECDH private key with its derived public bytes.
#[derive(Clone, Debug)]
pub(crate) struct Private_Key {
    pub(crate) curve: Curve,
    pub(crate) private: Vec<u8>,
    pub(crate) public: Vec<u8>,
}

/// Private key sizes indexed by Curve value.
fn curve_index(c: Curve) -> usize {
    match c {
        Curve::Invalid => return 0,
        Curve::SECP256R1 => return 1,
        Curve::SECP384R1 => return 2,
        Curve::X25519 => return 3,
        Curve::X448 => return 4,
    }
}

fn x25519_scalarmult(scalar: &[u8; 32], point: &[u8; 32]) -> [u8; 32] {
    let p = ec::from_hex("7fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffed");
    let mont = Mont::new(&p);
    let mut e = [0u8; 32];
    let mut i = 0usize;
    while i < 32 {
        e[i] = scalar[i];
        i += 1;
    }
    e[0] &= 248;
    e[31] &= 127;
    e[31] |= 64;
    let mut u = [0u8; 32];
    i = 0;
    while i < 32 {
        u[i] = point[i];
        i += 1;
    }
    u[31] &= 127;
    let x1_big = BigUint::from_le_bytes_mod(&u, &p);
    let x1 = mont.to_mont(&x1_big);
    let a24_big = BigUint::from_u64(121665);
    let a24 = mont.to_mont(&a24_big);
    let mut x2 = mont.one();
    let mut z2 = mont.zero();
    let mut x3 = x1.clone();
    let mut z3 = mont.one();
    let mut swap = 0u32;
    let mut t: i32 = 254;
    while t >= 0 {
        let idx = t as usize;
        let kt = ((e[idx / 8] >> (idx % 8)) & 1) as u32;
        swap ^= kt;
        if swap != 0 {
            let tmp = x2;
            x2 = x3;
            x3 = tmp;
            let tmpz = z2;
            z2 = z3;
            z3 = tmpz;
        }
        swap = kt;
        let a = mont.add(&x2, &z2);
        let b = mont.sub(&x2, &z2);
        let aa = mont.sqr(&a);
        let bb = mont.sqr(&b);
        let e_diff = mont.sub(&aa, &bb);
        let c = mont.add(&x3, &z3);
        let d = mont.sub(&x3, &z3);
        let da = mont.mul(&d, &a);
        let cb = mont.mul(&c, &b);
        let da_cb = mont.add(&da, &cb);
        let da_minus_cb = mont.sub(&da, &cb);
        x3 = mont.sqr(&da_cb);
        let dm_sq = mont.sqr(&da_minus_cb);
        z3 = mont.mul(&x1, &dm_sq);
        x2 = mont.mul(&aa, &bb);
        let a24e = mont.mul(&a24, &e_diff);
        let sum = mont.add(&aa, &a24e);
        z2 = mont.mul(&e_diff, &sum);
        t -= 1;
    }
    if swap != 0 {
        let tmp = x2;
        x2 = x3;
        let _ = tmp;
        let tmpz = z2;
        z2 = z3;
        let _ = tmpz;
    }
    let zinv = mont.inv(&z2);
    let res = mont.mul(&x2, &zinv);
    let value = mont.from_mont(&res);
    let bytes = value.to_le_bytes_fixed(32);
    let mut out = [0u8; 32];
    i = 0;
    while i < 32 {
        out[i] = bytes[i];
        i += 1;
    }
    return out;
}

fn x448_scalarmult(scalar: &[u8; 56], point: &[u8; 56]) -> [u8; 56] {
    let p = ec::from_hex(
        "fffffffffffffffffffffffffffffffffffffffffffffffffffffffeffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
    );
    let mont = Mont::new(&p);
    let mut e = [0u8; 56];
    let mut i = 0usize;
    while i < 56 {
        e[i] = scalar[i];
        i += 1;
    }
    e[0] &= 252;
    e[55] |= 128;
    let x1_big = BigUint::from_le_bytes_mod(point, &p);
    let x1 = mont.to_mont(&x1_big);
    let a24_big = BigUint::from_u64(39081);
    let a24 = mont.to_mont(&a24_big);
    let mut x2 = mont.one();
    let mut z2 = mont.zero();
    let mut x3 = x1.clone();
    let mut z3 = mont.one();
    let mut swap = 0u32;
    let mut t: i32 = 447;
    while t >= 0 {
        let idx = t as usize;
        let kt = ((e[idx / 8] >> (idx % 8)) & 1) as u32;
        swap ^= kt;
        if swap != 0 {
            let tmp = x2;
            x2 = x3;
            x3 = tmp;
            let tmpz = z2;
            z2 = z3;
            z3 = tmpz;
        }
        swap = kt;
        let a = mont.add(&x2, &z2);
        let b = mont.sub(&x2, &z2);
        let aa = mont.sqr(&a);
        let bb = mont.sqr(&b);
        let e_diff = mont.sub(&aa, &bb);
        let c = mont.add(&x3, &z3);
        let d = mont.sub(&x3, &z3);
        let da = mont.mul(&d, &a);
        let cb = mont.mul(&c, &b);
        let da_cb = mont.add(&da, &cb);
        let da_minus_cb = mont.sub(&da, &cb);
        x3 = mont.sqr(&da_cb);
        let dm_sq = mont.sqr(&da_minus_cb);
        z3 = mont.mul(&x1, &dm_sq);
        x2 = mont.mul(&aa, &bb);
        let a24e = mont.mul(&a24, &e_diff);
        let sum = mont.add(&aa, &a24e);
        z2 = mont.mul(&e_diff, &sum);
        t -= 1;
    }
    if swap != 0 {
        let tmp = x2;
        x2 = x3;
        let _ = tmp;
        let tmpz = z2;
        z2 = z3;
        let _ = tmpz;
    }
    let zinv = mont.inv(&z2);
    let res = mont.mul(&x2, &zinv);
    let value = mont.from_mont(&res);
    let bytes = value.to_le_bytes_fixed(56);
    let mut out = [0u8; 56];
    i = 0;
    while i < 56 {
        out[i] = bytes[i];
        i += 1;
    }
    return out;
}

fn all_zero(b: &[u8]) -> bool {
    let mut v = 0u8;
    let mut i = 0usize;
    while i < b.len() {
        v |= b[i];
        i += 1;
    }
    return v == 0;
}

/// private_key_generate generates a fresh ECDH key for `curve`.
pub(crate) fn private_key_generate(curve: Curve) -> Option<Private_Key> {
    match curve {
        Curve::Invalid => return None,
        Curve::X25519 => {
            let mut scalar = [0u8; 32];
            if !crate::crypto_rand::rand_bytes(&mut scalar) {
                return None;
            }
            let mut base_arr = [0u8; 32];
            base_arr[0] = 9;
            let pub_bytes = x25519_scalarmult(&scalar, &base_arr);
            return Some(Private_Key {
                curve,
                private: scalar.to_vec(),
                public: pub_bytes.to_vec(),
            });
        }
        Curve::X448 => {
            let mut scalar = [0u8; 56];
            if !crate::crypto_rand::rand_bytes(&mut scalar) {
                return None;
            }
            let mut base_arr = [0u8; 56];
            base_arr[0] = 5;
            let pub_bytes = x448_scalarmult(&scalar, &base_arr);
            return Some(Private_Key {
                curve,
                private: scalar.to_vec(),
                public: pub_bytes.to_vec(),
            });
        }
        Curve::SECP256R1 => {
            let c = ec::p256();
            let mut scalar = [0u8; 32];
            let mut tries = 0usize;
            while tries < 100 {
                if !crate::crypto_rand::rand_bytes(&mut scalar) {
                    return None;
                }
                let pub_opt = ec::ecdh_public_key(c, &scalar);
                match pub_opt {
                    Some(pub_bytes) => {
                        return Some(Private_Key {
                            curve,
                            private: scalar.to_vec(),
                            public: pub_bytes,
                        });
                    }
                    None => {}
                }
                tries += 1;
            }
            return None;
        }
        Curve::SECP384R1 => {
            let c = ec::p384();
            let mut scalar = [0u8; 48];
            let mut tries = 0usize;
            while tries < 100 {
                if !crate::crypto_rand::rand_bytes(&mut scalar) {
                    return None;
                }
                let pub_opt = ec::ecdh_public_key(c, &scalar);
                match pub_opt {
                    Some(pub_bytes) => {
                        return Some(Private_Key {
                            curve,
                            private: scalar.to_vec(),
                            public: pub_bytes,
                        });
                    }
                    None => {}
                }
                tries += 1;
            }
            return None;
        }
    }
}

/// private_key_public_bytes returns the encoded public key bytes.
pub(crate) fn private_key_public_bytes(key: &Private_Key) -> Vec<u8> {
    return key.public.clone();
}

/// ecdh computes the shared secret from `key` and a peer public key.
pub(crate) fn ecdh(key: &Private_Key, peer: &[u8]) -> Option<Vec<u8>> {
    let idx = curve_index(key.curve);
    if peer.len() != PUBLIC_KEY_SIZES[idx] {
        return None;
    }
    match key.curve {
        Curve::Invalid => return None,
        Curve::X25519 => {
            let mut sc = [0u8; 32];
            let mut pt = [0u8; 32];
            let mut i = 0usize;
            while i < 32 {
                sc[i] = key.private[i];
                pt[i] = peer[i];
                i += 1;
            }
            let out = x25519_scalarmult(&sc, &pt);
            if all_zero(&out) {
                return None;
            }
            return Some(out.to_vec());
        }
        Curve::X448 => {
            let mut sc = [0u8; 56];
            let mut pt = [0u8; 56];
            let mut i = 0usize;
            while i < 56 {
                sc[i] = key.private[i];
                pt[i] = peer[i];
                i += 1;
            }
            let out = x448_scalarmult(&sc, &pt);
            if all_zero(&out) {
                return None;
            }
            return Some(out.to_vec());
        }
        Curve::SECP256R1 => {
            return ec::ecdh_shared_secret(ec::p256(), &key.private, peer);
        }
        Curve::SECP384R1 => {
            return ec::ecdh_shared_secret(ec::p384(), &key.private, peer);
        }
    }
}
