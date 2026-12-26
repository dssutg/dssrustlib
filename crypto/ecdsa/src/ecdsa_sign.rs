use crate::crypto_util;
use crate::ecdsa::Curve;
use crate::ecdsa::Private_Impl;
use crate::ecdsa::Private_Key;
use crate::ecdsa::RAW_SIGNATURE_SIZES;
use crate::ecdsa_asn1::generate_asn1_sig;
use crate::ecdsa_k_rfc6979::drbg_clear_rfc6979;
use crate::ecdsa_k_rfc6979::drbg_read_rfc6979_p256;
use crate::ecdsa_k_rfc6979::drbg_read_rfc6979_p384;
use crate::ecdsa_k_rfc6979::init_drbg_rfc6979;
use crate::ecdsa_k_rfc6979::Drbg_RFC6979;
use crate::hash;
use crate::rng;
use crate::weierstrass_p256 as p256;
use crate::weierstrass_p384 as p384;
use crate::Algorithm;

/// sign_asn1 signs msg with priv_key using hash_algo, returning the DER ASN.1 SEQUENCE { r INTEGER, s INTEGER } signature and a success flag.
pub fn sign_asn1(
    priv_key: &Private_Key,
    hash_algo: Algorithm,
    msg: &[u8],
    deterministic: bool,
) -> (Vec<u8>, bool) {
    assert!(
        hash_algo != Algorithm::Invalid,
        "crypto/ecdsa: invalid hash algorithm"
    );
    assert!(
        priv_key._curve != Curve::Invalid,
        "crypto/ecdsa: invalid curve"
    );
    if !deterministic && !rng::HAS_RAND_BYTES {
        return (Vec::new(), false);
    }
    match priv_key._curve {
        Curve::SECP256R1 => {
            let sk = match priv_key._impl {
                Private_Impl::P256(sc) => sc,
                Private_Impl::P384(_) => panic!("crypto/ecdsa: invalid curve"),
                Private_Impl::Invalid => panic!("crypto/ecdsa: invalid curve"),
            };
            let mut r = [0u64; 4];
            let mut s = [0u64; 4];
            sign_internal_p256(&sk, &mut r, &mut s, hash_algo, msg, deterministic);
            let mut rb = [0u8; 32];
            let mut sb = [0u8; 32];
            p256::sc_bytes(&mut rb, &r);
            p256::sc_bytes(&mut sb, &s);
            let sig = generate_asn1_sig(&rb, &sb);
            return (sig, true);
        }
        Curve::SECP384R1 => {
            let sk = match priv_key._impl {
                Private_Impl::P384(sc) => sc,
                Private_Impl::P256(_) => panic!("crypto/ecdsa: invalid curve"),
                Private_Impl::Invalid => panic!("crypto/ecdsa: invalid curve"),
            };
            let mut r = [0u64; 6];
            let mut s = [0u64; 6];
            sign_internal_p384(&sk, &mut r, &mut s, hash_algo, msg, deterministic);
            let mut rb = [0u8; 48];
            let mut sb = [0u8; 48];
            p384::sc_bytes(&mut rb, &r);
            p384::sc_bytes(&mut sb, &s);
            let sig = generate_asn1_sig(&rb, &sb);
            return (sig, true);
        }
        Curve::Invalid => {
            panic!("crypto/ecdsa: invalid curve");
        }
    }
}

/// sign_raw writes the raw r | s signature into sig.
pub fn sign_raw(
    priv_key: &Private_Key,
    hash_algo: Algorithm,
    msg: &[u8],
    sig: &mut [u8],
    deterministic: bool,
) -> bool {
    assert!(
        hash_algo != Algorithm::Invalid,
        "crypto/ecdsa: invalid hash algorithm"
    );
    assert!(
        priv_key._curve != Curve::Invalid,
        "crypto/ecdsa: invalid curve"
    );
    assert!(
        sig.len() == RAW_SIGNATURE_SIZES[priv_key._curve as usize],
        "crypto/ecdsa: invalid destination size"
    );
    if !deterministic && !rng::HAS_RAND_BYTES {
        return false;
    }
    match priv_key._curve {
        Curve::SECP256R1 => {
            let sk = match priv_key._impl {
                Private_Impl::P256(sc) => sc,
                Private_Impl::P384(_) => panic!("crypto/ecdsa: invalid curve"),
                Private_Impl::Invalid => panic!("crypto/ecdsa: invalid curve"),
            };
            let mut r = [0u64; 4];
            let mut s = [0u64; 4];
            sign_internal_p256(&sk, &mut r, &mut s, hash_algo, msg, deterministic);
            let (r_bytes, s_bytes) = sig.split_at_mut(p256::SC_SIZE);
            p256::sc_bytes(r_bytes, &r);
            p256::sc_bytes(s_bytes, &s);
            return true;
        }
        Curve::SECP384R1 => {
            let sk = match priv_key._impl {
                Private_Impl::P384(sc) => sc,
                Private_Impl::P256(_) => panic!("crypto/ecdsa: invalid curve"),
                Private_Impl::Invalid => panic!("crypto/ecdsa: invalid curve"),
            };
            let mut r = [0u64; 6];
            let mut s = [0u64; 6];
            sign_internal_p384(&sk, &mut r, &mut s, hash_algo, msg, deterministic);
            let (r_bytes, s_bytes) = sig.split_at_mut(p384::SC_SIZE);
            p384::sc_bytes(r_bytes, &r);
            p384::sc_bytes(s_bytes, &s);
            return true;
        }
        Curve::Invalid => {
            panic!("crypto/ecdsa: invalid curve");
        }
    }
}

fn sign_internal_p256(
    priv_key: &p256::Scalar,
    sig_r: &mut p256::Scalar,
    sig_s: &mut p256::Scalar,
    hash_algo: Algorithm,
    msg: &[u8],
    deterministic: bool,
) {
    let sc_sz = p256::SC_SIZE;

    // Steps 4/5: compute e from H = Hash(M), truncated to the curve size.
    let mut h_buf = [0u8; hash::MAX_DIGEST_SIZE];
    let digest_len = hash::digest_size(hash_algo);
    hash::hash_into(hash_algo, msg, &mut h_buf[..digest_len]);
    let e_len = if digest_len > sc_sz {
        sc_sz
    } else {
        digest_len
    };
    let mut e_bytes = [0u8; hash::MAX_DIGEST_SIZE];
    let mut i: usize = 0;
    while i < e_len {
        e_bytes[i] = h_buf[i];
        i += 1;
    }
    let mut e = [0u64; 4];
    if p256::sc_set_bytes(&mut e, &e_bytes[..e_len]) {
        // RFC 6979 wants the reduced encoding.
        let mut tmp = [0u8; 32];
        p256::sc_bytes(&mut tmp, &e);
        let mut j: usize = 0;
        while j < p256::SC_SIZE {
            e_bytes[j] = tmp[j];
            j += 1;
        }
    }

    let mut x_bytes = [0u8; 32];
    p256::sc_bytes(&mut x_bytes, priv_key);

    let mut drbg_hash = hash_algo;
    if hash::digest_size(hash_algo) < p256::SC_SIZE {
        drbg_hash = Algorithm::SHA256;
    }

    let mut rng_state = Drbg_RFC6979::default();
    init_drbg_rfc6979(
        &mut rng_state,
        drbg_hash,
        &x_bytes,
        &e_bytes[..e_len],
        deterministic,
    );

    let mut k = [0u64; 4];
    loop {
        let did_reduce = drbg_read_rfc6979_p256(&mut rng_state, &mut k);
        if did_reduce || p256::sc_is_zero(&k) == 1 {
            continue;
        }
        let mut r_pt = p256::Point::default();
        p256::pt_scalar_mul_generator(&mut r_pt, &k, false);

        let mut rx_bytes = [0u8; 32];
        let mut empty: [u8; 0] = [];
        let _ = p256::pt_bytes(&mut rx_bytes, &mut empty, &r_pt);

        let _ = p256::sc_set_bytes(sig_r, &rx_bytes);
        if p256::sc_is_zero(sig_r) == 1 {
            continue;
        }

        let k_old = k;
        p256::sc_inv(&mut k, &k_old);
        p256::sc_mul(sig_s, sig_r, priv_key);
        let tmp = *sig_s;
        p256::sc_add(sig_s, &tmp, &e);
        let tmp2 = *sig_s;
        p256::sc_mul(sig_s, &tmp2, &k);
        if p256::sc_is_zero(sig_s) == 0 {
            break;
        }
    }

    p256::sc_clear(&mut k);
    drbg_clear_rfc6979(&mut rng_state);
    crypto_util::zero_explicit_bytes(&mut x_bytes);
    return;
}

fn sign_internal_p384(
    priv_key: &p384::Scalar,
    sig_r: &mut p384::Scalar,
    sig_s: &mut p384::Scalar,
    hash_algo: Algorithm,
    msg: &[u8],
    deterministic: bool,
) {
    let sc_sz = p384::SC_SIZE;

    let mut h_buf = [0u8; hash::MAX_DIGEST_SIZE];
    let digest_len = hash::digest_size(hash_algo);
    hash::hash_into(hash_algo, msg, &mut h_buf[..digest_len]);
    let e_len = if digest_len > sc_sz {
        sc_sz
    } else {
        digest_len
    };
    let mut e_bytes = [0u8; hash::MAX_DIGEST_SIZE];
    let mut i: usize = 0;
    while i < e_len {
        e_bytes[i] = h_buf[i];
        i += 1;
    }
    let mut e = [0u64; 6];
    if p384::sc_set_bytes(&mut e, &e_bytes[..e_len]) {
        let mut tmp = [0u8; 48];
        p384::sc_bytes(&mut tmp, &e);
        let mut j: usize = 0;
        while j < p384::SC_SIZE {
            e_bytes[j] = tmp[j];
            j += 1;
        }
    }

    let mut x_bytes = [0u8; 48];
    p384::sc_bytes(&mut x_bytes, priv_key);

    let mut drbg_hash = hash_algo;
    if hash::digest_size(hash_algo) < p384::SC_SIZE {
        drbg_hash = Algorithm::SHA384;
    }

    let mut rng_state = Drbg_RFC6979::default();
    init_drbg_rfc6979(
        &mut rng_state,
        drbg_hash,
        &x_bytes,
        &e_bytes[..e_len],
        deterministic,
    );

    let mut k = [0u64; 6];
    loop {
        let did_reduce = drbg_read_rfc6979_p384(&mut rng_state, &mut k);
        if did_reduce || p384::sc_is_zero(&k) == 1 {
            continue;
        }
        let mut r_pt = p384::Point::default();
        p384::pt_scalar_mul_generator(&mut r_pt, &k, false);

        let mut rx_bytes = [0u8; 48];
        let mut empty: [u8; 0] = [];
        let _ = p384::pt_bytes(&mut rx_bytes, &mut empty, &r_pt);

        let _ = p384::sc_set_bytes(sig_r, &rx_bytes);
        if p384::sc_is_zero(sig_r) == 1 {
            continue;
        }

        let k_old = k;
        p384::sc_inv(&mut k, &k_old);
        p384::sc_mul(sig_s, sig_r, priv_key);
        let tmp = *sig_s;
        p384::sc_add(sig_s, &tmp, &e);
        let tmp2 = *sig_s;
        p384::sc_mul(sig_s, &tmp2, &k);
        if p384::sc_is_zero(sig_s) == 0 {
            break;
        }
    }

    p384::sc_clear(&mut k);
    drbg_clear_rfc6979(&mut rng_state);
    crypto_util::zero_explicit_bytes(&mut x_bytes);
    return;
}
