use crate::ecdsa::Curve;
use crate::ecdsa::Public_Impl;
use crate::ecdsa::Public_Key;
use crate::ecdsa::RAW_SIGNATURE_SIZES;
use crate::ecdsa_asn1::parse_asn1_sig;
use crate::hash;
use crate::weierstrass_p256 as p256;
use crate::weierstrass_p384 as p384;
use crate::Algorithm;

/// verify_raw verifies a raw r | s signature by pub_key over msg hashed with hash_algo.
pub fn verify_raw(pub_key: &Public_Key, hash_algo: Algorithm, msg: &[u8], sig: &[u8]) -> bool {
    assert!(
        hash_algo != Algorithm::Invalid,
        "crypto/ecdsa: invalid hash algorithm"
    );
    assert!(
        pub_key._curve != Curve::Invalid,
        "crypto/ecdsa: invalid curve"
    );
    if sig.len() != RAW_SIGNATURE_SIZES[pub_key._curve as usize] {
        return false;
    }
    match pub_key._curve {
        Curve::SECP256R1 => {
            let pk = match pub_key._impl {
                Public_Impl::P256(pt) => pt,
                Public_Impl::P384(_) => panic!("crypto/ecdsa: invalid curve"),
                Public_Impl::Invalid => panic!("crypto/ecdsa: invalid curve"),
            };
            let (r_bytes, s_bytes) = sig.split_at(p256::SC_SIZE);
            return verify_internal_p256(&pk, hash_algo, r_bytes, s_bytes, msg);
        }
        Curve::SECP384R1 => {
            let pk = match pub_key._impl {
                Public_Impl::P384(pt) => pt,
                Public_Impl::P256(_) => panic!("crypto/ecdsa: invalid curve"),
                Public_Impl::Invalid => panic!("crypto/ecdsa: invalid curve"),
            };
            let (r_bytes, s_bytes) = sig.split_at(p384::SC_SIZE);
            return verify_internal_p384(&pk, hash_algo, r_bytes, s_bytes, msg);
        }
        Curve::Invalid => {
            panic!("crypto/ecdsa: invalid curve");
        }
    }
}

/// verify_asn1 verifies a DER ASN.1 SEQUENCE { r INTEGER, s INTEGER } signature by pub_key over msg hashed with hash_algo.
pub fn verify_asn1(pub_key: &Public_Key, hash_algo: Algorithm, msg: &[u8], sig: &[u8]) -> bool {
    assert!(
        hash_algo != Algorithm::Invalid,
        "crypto/ecdsa: invalid hash algorithm"
    );
    assert!(
        pub_key._curve != Curve::Invalid,
        "crypto/ecdsa: invalid curve"
    );
    let parsed = parse_asn1_sig(sig);
    let pair = match parsed {
        Some(pair) => pair,
        None => return false,
    };
    let r_bytes = pair.0;
    let s_bytes = pair.1;
    match pub_key._curve {
        Curve::SECP256R1 => {
            let pk = match pub_key._impl {
                Public_Impl::P256(pt) => pt,
                Public_Impl::P384(_) => panic!("crypto/ecdsa: invalid curve"),
                Public_Impl::Invalid => panic!("crypto/ecdsa: invalid curve"),
            };
            return verify_internal_p256(&pk, hash_algo, r_bytes, s_bytes, msg);
        }
        Curve::SECP384R1 => {
            let pk = match pub_key._impl {
                Public_Impl::P384(pt) => pt,
                Public_Impl::P256(_) => panic!("crypto/ecdsa: invalid curve"),
                Public_Impl::Invalid => panic!("crypto/ecdsa: invalid curve"),
            };
            return verify_internal_p384(&pk, hash_algo, r_bytes, s_bytes, msg);
        }
        Curve::Invalid => {
            panic!("crypto/ecdsa: invalid curve");
        }
    }
}

fn verify_internal_p256(
    pub_key: &p256::Point,
    hash_algo: Algorithm,
    sig_r: &[u8],
    sig_s: &[u8],
    msg: &[u8],
) -> bool {
    let sc_sz = p256::SC_SIZE;
    if sig_r.len() > sc_sz || sig_s.len() > sc_sz {
        return false;
    }
    let mut r = [0u64; 4];
    let mut s = [0u64; 4];
    if p256::sc_set_bytes(&mut r, sig_r) {
        return false;
    }
    if p256::sc_set_bytes(&mut s, sig_s) {
        return false;
    }
    if p256::sc_is_zero(&r) == 1 || p256::sc_is_zero(&s) == 1 {
        return false;
    }

    let mut h_buf = [0u8; hash::MAX_DIGEST_SIZE];
    let digest_len = hash::digest_size(hash_algo);
    hash::hash_into(hash_algo, msg, &mut h_buf[..digest_len]);
    let e_len = if digest_len > sc_sz {
        sc_sz
    } else {
        digest_len
    };
    let mut e = [0u64; 4];
    let _ = p256::sc_set_bytes(&mut e, &h_buf[..e_len]);

    let mut s_inv = [0u64; 4];
    p256::sc_inv(&mut s_inv, &s);
    let mut u1 = [0u64; 4];
    let mut u2 = [0u64; 4];
    p256::sc_mul(&mut u1, &e, &s_inv);
    p256::sc_mul(&mut u2, &r, &s_inv);

    let mut r_pt = p256::Point::default();
    p256::pt_double_scalar_mul_generator_vartime(&mut r_pt, pub_key, &u1, &u2);
    if p256::pt_is_identity(&r_pt) == 1 {
        return false;
    }

    let mut r_x = [0u8; 32];
    let mut empty: [u8; 0] = [];
    let _ = p256::pt_bytes(&mut r_x, &mut empty, &r_pt);
    let mut v = [0u64; 4];
    let _ = p256::sc_set_bytes(&mut v, &r_x);
    return p256::sc_equal(&r, &v) == 1;
}

fn verify_internal_p384(
    pub_key: &p384::Point,
    hash_algo: Algorithm,
    sig_r: &[u8],
    sig_s: &[u8],
    msg: &[u8],
) -> bool {
    let sc_sz = p384::SC_SIZE;
    if sig_r.len() > sc_sz || sig_s.len() > sc_sz {
        return false;
    }
    let mut r = [0u64; 6];
    let mut s = [0u64; 6];
    if p384::sc_set_bytes(&mut r, sig_r) {
        return false;
    }
    if p384::sc_set_bytes(&mut s, sig_s) {
        return false;
    }
    if p384::sc_is_zero(&r) == 1 || p384::sc_is_zero(&s) == 1 {
        return false;
    }

    let mut h_buf = [0u8; hash::MAX_DIGEST_SIZE];
    let digest_len = hash::digest_size(hash_algo);
    hash::hash_into(hash_algo, msg, &mut h_buf[..digest_len]);
    let e_len = if digest_len > sc_sz {
        sc_sz
    } else {
        digest_len
    };
    let mut e = [0u64; 6];
    let _ = p384::sc_set_bytes(&mut e, &h_buf[..e_len]);

    let mut s_inv = [0u64; 6];
    p384::sc_inv(&mut s_inv, &s);
    let mut u1 = [0u64; 6];
    let mut u2 = [0u64; 6];
    p384::sc_mul(&mut u1, &e, &s_inv);
    p384::sc_mul(&mut u2, &r, &s_inv);

    let mut r_pt = p384::Point::default();
    p384::pt_double_scalar_mul_generator_vartime(&mut r_pt, pub_key, &u1, &u2);
    if p384::pt_is_identity(&r_pt) == 1 {
        return false;
    }

    let mut r_x = [0u8; 48];
    let mut empty: [u8; 0] = [];
    let _ = p384::pt_bytes(&mut r_x, &mut empty, &r_pt);
    let mut v = [0u64; 6];
    let _ = p384::sc_set_bytes(&mut v, &r_x);
    return p384::sc_equal(&r, &v) == 1;
}
