use crate::crypto_util;
use crate::hash;
use crate::hmac;
use crate::rng;
use crate::weierstrass_p256 as p256;
use crate::weierstrass_p384 as p384;
use crate::Algorithm;

#[derive(Clone, Copy)]
pub(crate) struct Drbg_RFC6979 {
    v: [u8; hash::MAX_DIGEST_SIZE],
    k: [u8; hash::MAX_DIGEST_SIZE],
    algorithm: Algorithm,
    sz: usize,
    need_update: bool,
}

impl Default for Drbg_RFC6979 {
    fn default() -> Drbg_RFC6979 {
        return Drbg_RFC6979 {
            v: [0u8; hash::MAX_DIGEST_SIZE],
            k: [0u8; hash::MAX_DIGEST_SIZE],
            algorithm: Algorithm::Invalid,
            sz: 0,
            need_update: false,
        };
    }
}

/// init_drbg_rfc6979 initializes the DRBG with x (private scalar) and e (message hash), optionally mixing in 64 bytes of system entropy.
pub(crate) fn init_drbg_rfc6979(
    rng_state: &mut Drbg_RFC6979,
    algorithm: Algorithm,
    x_bytes: &[u8],
    e_bytes: &[u8],
    deterministic: bool,
) {
    rng_state.algorithm = algorithm;
    rng_state.sz = hash::digest_size(algorithm);
    rng_state.need_update = false;
    let mut i: usize = 0;
    while i < rng_state.sz {
        rng_state.v[i] = 0x01;
        rng_state.k[i] = 0x00;
        i += 1;
    }

    if !deterministic {
        let mut additional_input = [0u8; 64];
        rng::rand_bytes(&mut additional_input);
        drbg_init_update_k(rng_state, x_bytes, e_bytes, 0x00, &additional_input);
        drbg_update_v(rng_state);
        drbg_init_update_k(rng_state, x_bytes, e_bytes, 0x01, &[]);
        drbg_update_v(rng_state);
        crypto_util::zero_explicit_bytes(&mut additional_input);
    } else {
        drbg_init_update_k(rng_state, x_bytes, e_bytes, 0x00, &[]);
        drbg_update_v(rng_state);
        drbg_init_update_k(rng_state, x_bytes, e_bytes, 0x01, &[]);
        drbg_update_v(rng_state);
    }
    return;
}

/// drbg_read_rfc6979_p256 produces the next P-256 scalar candidate and returns true if the candidate required reduction modulo the order.
pub(crate) fn drbg_read_rfc6979_p256(rng_state: &mut Drbg_RFC6979, sc: &mut p256::Scalar) -> bool {
    if rng_state.need_update {
        drbg_update_k(rng_state);
        drbg_update_v(rng_state);
    }
    drbg_update_v(rng_state);
    rng_state.need_update = true;
    return p256::sc_set_bytes(sc, &rng_state.v[..p256::SC_SIZE]);
}

/// drbg_read_rfc6979_p384 produces the next P-384 scalar candidate and returns true if the candidate required reduction modulo the order.
pub(crate) fn drbg_read_rfc6979_p384(rng_state: &mut Drbg_RFC6979, sc: &mut p384::Scalar) -> bool {
    if rng_state.need_update {
        drbg_update_k(rng_state);
        drbg_update_v(rng_state);
    }
    drbg_update_v(rng_state);
    rng_state.need_update = true;
    return p384::sc_set_bytes(sc, &rng_state.v[..p384::SC_SIZE]);
}

/// drbg_clear_rfc6979 clears the DRBG state.
pub(crate) fn drbg_clear_rfc6979(rng_state: &mut Drbg_RFC6979) {
    *rng_state = Drbg_RFC6979::default();
    std::hint::black_box(rng_state);
    return;
}

fn drbg_update_v(rng_state: &mut Drbg_RFC6979) {
    let sz = rng_state.sz;
    let mut out = [0u8; hash::MAX_DIGEST_SIZE];
    {
        let v = &rng_state.v[..sz];
        let k = &rng_state.k[..sz];
        hmac::sum(rng_state.algorithm, &mut out[..sz], v, k);
    }
    let mut i: usize = 0;
    while i < sz {
        rng_state.v[i] = out[i];
        i += 1;
    }
    crypto_util::zero_explicit_bytes(&mut out[..sz]);
    return;
}

fn drbg_update_k(rng_state: &mut Drbg_RFC6979) {
    let sz = rng_state.sz;
    let zero = [0x00u8; 1];
    let mut ctx = hmac::Context::default();
    hmac::init(&mut ctx, rng_state.algorithm, &rng_state.k[..sz]);
    hmac::update(&mut ctx, &rng_state.v[..sz]);
    hmac::update(&mut ctx, &zero);
    hmac::r#final(&mut ctx, &mut rng_state.k[..sz]);
    return;
}

fn drbg_init_update_k(
    rng_state: &mut Drbg_RFC6979,
    i2o_b: &[u8],
    b2o_h1: &[u8],
    internal_octet: u8,
    additional_input: &[u8],
) {
    let sz = rng_state.sz;
    let octet = [internal_octet];
    let mut ctx = hmac::Context::default();
    hmac::init(&mut ctx, rng_state.algorithm, &rng_state.k[..sz]);
    hmac::update(&mut ctx, &rng_state.v[..sz]);
    hmac::update(&mut ctx, &octet);
    hmac::update(&mut ctx, i2o_b);
    hmac::update(&mut ctx, b2o_h1);
    if !additional_input.is_empty() {
        hmac::update(&mut ctx, additional_input);
    }
    hmac::r#final(&mut ctx, &mut rng_state.k[..sz]);
    return;
}
