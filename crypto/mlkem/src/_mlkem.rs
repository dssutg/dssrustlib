// This implementation is derived from the PQ-CRYSTALS reference implementation <https://github.com/pq-crystals/kyber>, primarily for licensing reasons.

use crate::crypto;
use crate::sha3;
use crate::shake;

pub(crate) const K_512: usize = 2;
pub(crate) const K_768: usize = 3;
pub(crate) const K_1024: usize = 4;
pub(crate) const K_MAX: usize = K_1024;

pub(crate) const N: usize = 256;
pub(crate) const Q: i16 = 3329;
const Q_U32: u32 = 3329;
const Q_U16: u16 = 3329;

const ETA1_512: usize = 3;
const ETA1: usize = 2;
const ETA2: usize = 2;

pub(crate) const POLYBYTES: usize = 384;
pub(crate) const SYMBYTES: usize = 32;

const POLYCOMPRESSEDBYTES_512: usize = 128;
const POLYCOMPRESSEDBYTES_768: usize = 128;
const POLYCOMPRESSEDBYTES_1024: usize = 160;

const POLYVECBYTES_512: usize = K_512 * POLYBYTES;
const POLYVECBYTES_768: usize = K_768 * POLYBYTES;
const POLYVECBYTES_1024: usize = K_1024 * POLYBYTES;

const POLYVECCOMPRESSEDBYTES_512: usize = K_512 * 320;
const POLYVECCOMPRESSEDBYTES_768: usize = K_768 * 320;
const POLYVECCOMPRESSEDBYTES_1024: usize = K_1024 * 352;

const INDCPA_MSGBYTES: usize = SYMBYTES;
const INDCPA_PUBLICKEYBYTES_512: usize = POLYVECBYTES_512 + SYMBYTES;
const INDCPA_SECRETKEYBYTES_512: usize = POLYVECBYTES_512;
const INDCPA_PUBLICKEYBYTES_768: usize = POLYVECBYTES_768 + SYMBYTES;
const INDCPA_SECRETKEYBYTES_768: usize = POLYVECBYTES_768;
const INDCPA_PUBLICKEYBYTES_1024: usize = POLYVECBYTES_1024 + SYMBYTES;
const INDCPA_SECRETKEYBYTES_1024: usize = POLYVECBYTES_1024;
const INDCPA_PUBLICKEYBYTES_MAX: usize = INDCPA_PUBLICKEYBYTES_1024;
const INDCPA_BYTES_512: usize = POLYVECCOMPRESSEDBYTES_512 + POLYCOMPRESSEDBYTES_512;
const INDCPA_BYTES_768: usize = POLYVECCOMPRESSEDBYTES_768 + POLYCOMPRESSEDBYTES_768;
const INDCPA_BYTES_1024: usize = POLYVECCOMPRESSEDBYTES_1024 + POLYCOMPRESSEDBYTES_1024;

pub(crate) const ENCAPSKEYBYTES_512: usize = INDCPA_PUBLICKEYBYTES_512;
pub(crate) const ENCAPSKEYBYTES_768: usize = INDCPA_PUBLICKEYBYTES_768;
pub(crate) const ENCAPSKEYBYTES_1024: usize = INDCPA_PUBLICKEYBYTES_1024;

pub(crate) const DECAPSKEYBYTES_512: usize =
    INDCPA_SECRETKEYBYTES_512 + INDCPA_PUBLICKEYBYTES_512 + 2 * SYMBYTES;
pub(crate) const DECAPSKEYBYTES_768: usize =
    INDCPA_SECRETKEYBYTES_768 + INDCPA_PUBLICKEYBYTES_768 + 2 * SYMBYTES;
pub(crate) const DECAPSKEYBYTES_1024: usize =
    INDCPA_SECRETKEYBYTES_1024 + INDCPA_PUBLICKEYBYTES_1024 + 2 * SYMBYTES;

pub(crate) const CIPHERTEXTBYTES_512: usize = INDCPA_BYTES_512;
pub(crate) const CIPHERTEXTBYTES_768: usize = INDCPA_BYTES_768;
pub(crate) const CIPHERTEXTBYTES_1024: usize = INDCPA_BYTES_1024;
pub(crate) const CIPHERTEXTBYTES_MAX: usize = INDCPA_BYTES_1024;

const XOF_BLOCKBYTES: usize = crate::_sha3::RATE_128;

// Montgomery reduction: returns a * R^-1 mod q where R = 2^16.
fn montgomery_reduce(a: i32) -> i16 {
    const QINV: i16 = -3327; // q^-1 mod 2^16

    let t: i16 = (a as i16).wrapping_mul(QINV);
    return ((a - (t as i32) * (Q as i32)) >> 16) as i16;
}

// Barrett reduction: returns a mod q in the range [-q/2, q/2].
fn barrett_reduce(a: i16) -> i16 {
    const V: i16 = (((1 << 26) + (Q as i32) / 2) / (Q as i32)) as i16;
    let t: i16 = (((V as i32) * (a as i32) + (1 << 25)) >> 26) as i16;
    let t = t.wrapping_mul(Q);
    return a.wrapping_sub(t);
}

const ZETAS: [i16; 128] = [
    -1044, -758, -359, -1517, 1493, 1422, 287, 202, -171, 622, 1577, 182, 962, -1202, -1474, 1468,
    573, -1325, 264, 383, -829, 1458, -1602, -130, -681, 1017, 732, 608, -1542, 411, -205, -1571,
    1223, 652, -552, 1015, -1293, 1491, -282, -1544, 516, -8, -320, -666, -1618, -1162, 126, 1469,
    -853, -90, -271, 830, 107, -1421, -247, -951, -398, 961, -1508, -725, 448, -1065, 677, -1275,
    -1103, 430, 555, 843, -1251, 871, 1550, 105, 422, 587, 177, -235, -291, -460, 1574, 1653, -246,
    778, 1159, -147, -777, 1483, -602, 1119, -1590, 644, -872, 349, 418, 329, -156, -75, 817, 1097,
    603, 610, 1322, -1285, -1465, 384, -1215, -136, 1218, -1335, -874, 220, -1187, -1659, -1185,
    -1530, -1278, 794, -1510, -854, -870, 478, -108, -308, 996, 991, 958, -1460, 1522, 1628,
];

// fqmul multiplies two elements in Montgomery form.
fn fqmul(a: i16, b: i16) -> i16 {
    return montgomery_reduce((a as i32) * (b as i32));
}

// ntt computes the forward NTT of r in Montgomery form.
fn ntt(r: &mut [i16; N]) {
    let mut k = 1usize;
    let mut l = 128usize;
    while l >= 2 {
        let mut start = 0usize;
        while start < N {
            let zeta = ZETAS[k];
            k += 1;
            let mut j = start;
            while j < start + l {
                let t = fqmul(zeta, r[j + l]);
                r[j + l] = r[j].wrapping_sub(t);
                r[j] = r[j].wrapping_add(t);
                j += 1;
            }
            start = j + l;
        }
        l >>= 1;
    }
    return;
}

// invntt computes the inverse NTT of r and multiplies by Montgomery factor.
fn invntt(r: &mut [i16; N]) {
    const F: i16 = 1441; // mont^2/128

    let mut k = 127usize;
    let mut l = 2usize;
    while l <= 128 {
        let mut start = 0usize;
        while start < 256 {
            let zeta = ZETAS[k];
            k -= 1;
            let mut j = start;
            while j < start + l {
                let t = r[j];
                r[j] = barrett_reduce(t.wrapping_add(r[j + l]));
                r[j + l] = r[j + l].wrapping_sub(t);
                r[j + l] = fqmul(zeta, r[j + l]);
                j += 1;
            }
            start = j + l;
        }
        l <<= 1;
    }

    let mut i = 0usize;
    while i < N {
        r[i] = fqmul(r[i], F);
        i += 1;
    }
    return;
}

// base_case_multiply multiplies two degree-one polynomials modulo X^2 - zeta.
fn base_case_multiply(a_0: i16, a_1: i16, b_0: i16, b_1: i16, zeta: i16) -> (i16, i16) {
    let mut r_0 = fqmul(a_1, b_1);
    r_0 = fqmul(r_0, zeta);
    r_0 = r_0.wrapping_add(fqmul(a_0, b_0));
    let mut r_1 = fqmul(a_0, b_1);
    r_1 = r_1.wrapping_add(fqmul(a_1, b_0));
    return (r_0, r_1);
}

// Elements of R_q = Z_q[X]/(X^n + 1). Represents polynomial coeffs[0] + X*coeffs[1] + ... + X^{n-1}*coeffs[n-1].
#[derive(Clone, Copy)]
pub(crate) struct Poly {
    pub(crate) coeffs: [i16; N],
}

impl Default for Poly {
    fn default() -> Poly {
        return Poly { coeffs: [0i16; N] };
    }
}

// Polyvec is a vector of up to K_MAX polynomials.
#[derive(Clone, Copy)]
pub(crate) struct Polyvec {
    pub(crate) vec: [Poly; K_MAX],
}

impl Default for Polyvec {
    fn default() -> Polyvec {
        return Polyvec {
            vec: [Poly::default(); K_MAX],
        };
    }
}

// get_u24_le reads a little-endian 24-bit value.
fn get_u24_le(b: &[u8]) -> u32 {
    let mut r = b[0] as u32;
    r |= (b[1] as u32) << 8;
    r |= (b[2] as u32) << 16;
    return r;
}

// get_u32_le reads a little-endian u32.
fn get_u32_le(b: &[u8]) -> u32 {
    let mut r = b[0] as u32;
    r |= (b[1] as u32) << 8;
    r |= (b[2] as u32) << 16;
    r |= (b[3] as u32) << 24;
    return r;
}

// cbd3 decodes a centered binomial distribution with eta = 3.
fn cbd3(r: &mut Poly, buf: &[u8]) {
    let mut i = 0usize;
    while i < N / 4 {
        let t = get_u24_le(&buf[3 * i..]);
        let mut d = t & 0x0024_9249;
        d = d.wrapping_add((t >> 1) & 0x0024_9249);
        d = d.wrapping_add((t >> 2) & 0x0024_9249);

        let mut j = 0usize;
        while j < 4 {
            let a = ((d >> (6 * j)) & 0x7) as i16;
            let b = ((d >> (6 * j + 3)) & 0x7) as i16;
            r.coeffs[4 * i + j] = a - b;
            j += 1;
        }
        i += 1;
    }
    return;
}

// cbd2 decodes a centered binomial distribution with eta = 2.
fn cbd2(r: &mut Poly, buf: &[u8]) {
    let mut i = 0usize;
    while i < N / 8 {
        let t = get_u32_le(&buf[4 * i..]);
        let mut d = t & 0x5555_5555;
        d = d.wrapping_add((t >> 1) & 0x5555_5555);

        let mut j = 0usize;
        while j < 8 {
            let a = ((d >> (4 * j)) & 0x3) as i16;
            let b = ((d >> (4 * j + 2)) & 0x3) as i16;
            r.coeffs[8 * i + j] = a - b;
            j += 1;
        }
        i += 1;
    }
    return;
}

fn poly_cbd_eta1_512(r: &mut Poly, buf: &[u8]) {
    cbd3(r, buf);
    return;
}

fn poly_cbd_eta1(r: &mut Poly, buf: &[u8]) {
    cbd2(r, buf);
    return;
}

fn poly_cbd_eta2(r: &mut Poly, buf: &[u8]) {
    cbd2(r, buf);
    return;
}

// prf derives len(out) bytes using SHAKE256(key || iv).
fn prf(out: &mut [u8], key: &[u8], iv: u8) {
    let mut ctx = shake::Context::default();
    shake::init_256(&mut ctx);
    shake::write(&mut ctx, key);
    let iv_buf = [iv];
    shake::write(&mut ctx, &iv_buf);
    shake::read(&mut ctx, out);
    shake::reset(&mut ctx);
    return;
}

// rkprf derives len(out) bytes using SHAKE256(key || input).
fn rkprf(out: &mut [u8], key: &[u8], input: &[u8]) {
    let mut ctx = shake::Context::default();
    shake::init_256(&mut ctx);
    shake::write(&mut ctx, key);
    shake::write(&mut ctx, input);
    shake::read(&mut ctx, out);
    shake::reset(&mut ctx);
    return;
}

// xof_absorb initializes a SHAKE128 matrix-sampling stream for (seed, x, y).
fn xof_absorb(ctx: &mut shake::Context, seed: &[u8], x: u8, y: u8) {
    shake::init_128(ctx);

    let mut extseed = [0u8; SYMBYTES + 2];
    let mut i = 0usize;
    while i < SYMBYTES {
        extseed[i] = seed[i];
        i += 1;
    }
    extseed[SYMBYTES] = x;
    extseed[SYMBYTES + 1] = y;
    shake::write(ctx, &extseed);
    crypto::zero_explicit_bytes(&mut extseed);
    return;
}

// hash_h computes SHA3-256(src) into dst.
fn hash_h(dst: &mut [u8], src: &[u8]) {
    let mut ctx = sha3::Context::default();
    sha3::init_256(&mut ctx);
    sha3::update(&mut ctx, src);
    sha3::finalize(&mut ctx, dst);
    return;
}

// hash_g computes SHA3-512(srcs...) into dst.
fn hash_g(dst: &mut [u8], srcs: &[&[u8]]) {
    let mut ctx = sha3::Context::default();
    sha3::init_512(&mut ctx);
    let mut i = 0usize;
    while i < srcs.len() {
        sha3::update(&mut ctx, srcs[i]);
        i += 1;
    }
    sha3::finalize(&mut ctx, dst);
    return;
}

// poly_compress compresses a polynomial to DU bits per coefficient.
fn poly_compress(r: &mut [u8], a: &Poly) {
    let mut t = [0u8; 8];
    if r.len() == POLYCOMPRESSEDBYTES_768 {
        // Also covers POLYCOMPRESSEDBYTES_512.
        let mut off = 0usize;
        let mut i = 0usize;
        while i < N / 8 {
            let mut j = 0usize;
            while j < 8 {
                // Map to positive standard representatives.
                let mut u = a.coeffs[8 * i + j];
                u = u.wrapping_add((u >> 15) & Q);
                // t[j] = ((((u16)u << 4) + Q/2)/Q) & 15
                let mut d0 = (u as u32) << 4;
                d0 = d0.wrapping_add(1665);
                d0 = d0.wrapping_mul(80635);
                d0 >>= 28;
                t[j] = (d0 as u8) & 0xf;
                j += 1;
            }

            r[off] = t[0] | (t[1] << 4);
            r[off + 1] = t[2] | (t[3] << 4);
            r[off + 2] = t[4] | (t[5] << 4);
            r[off + 3] = t[6] | (t[7] << 4);
            off += 4;
            i += 1;
        }
    } else if r.len() == POLYCOMPRESSEDBYTES_1024 {
        let mut off = 0usize;
        let mut i = 0usize;
        while i < N / 8 {
            let mut j = 0usize;
            while j < 8 {
                // Map to positive standard representatives.
                let mut u = a.coeffs[8 * i + j];
                u = u.wrapping_add((u >> 15) & Q);
                // t[j] = ((((u16)u << 5) + Q/2)/Q) & 31
                let mut d0 = (u as u32) << 5;
                d0 = d0.wrapping_add(1664);
                d0 = d0.wrapping_mul(40318);
                d0 >>= 27;
                t[j] = (d0 as u8) & 0x1f;
                j += 1;
            }

            r[off] = t[0] | (t[1] << 5);
            r[off + 1] = (t[1] >> 3) | (t[2] << 2) | (t[3] << 7);
            r[off + 2] = (t[3] >> 1) | (t[4] << 4);
            r[off + 3] = (t[4] >> 4) | (t[5] << 1) | (t[6] << 6);
            r[off + 4] = (t[6] >> 2) | (t[7] << 3);
            off += 5;
            i += 1;
        }
    } else {
        panic!("crypto/mlkem: invalid compressed polynomial length");
    }
    crypto::zero_explicit_bytes(&mut t);
    return;
}

// poly_decompress decompresses a polynomial from DU bits per coefficient.
fn poly_decompress(r: &mut Poly, a: &[u8]) {
    if a.len() == POLYCOMPRESSEDBYTES_768 {
        // Also covers POLYCOMPRESSEDBYTES_512.
        let mut off = 0usize;
        let mut i = 0usize;
        while i < N / 2 {
            let lo = a[off] & 15;
            let hi = a[off] >> 4;
            r.coeffs[2 * i] = (((lo as u16) * Q_U16 + 8) >> 4) as i16;
            r.coeffs[2 * i + 1] = (((hi as u16) * Q_U16 + 8) >> 4) as i16;
            off += 1;
            i += 1;
        }
    } else if a.len() == POLYCOMPRESSEDBYTES_1024 {
        let mut t = [0u8; 8];
        let mut off = 0usize;
        let mut i = 0usize;
        while i < N / 8 {
            t[0] = a[off];
            t[1] = (a[off] >> 5) | (a[off + 1] << 3);
            t[2] = a[off + 1] >> 2;
            t[3] = (a[off + 1] >> 7) | (a[off + 2] << 1);
            t[4] = (a[off + 2] >> 4) | (a[off + 3] << 4);
            t[5] = a[off + 3] >> 1;
            t[6] = (a[off + 3] >> 6) | (a[off + 4] << 2);
            t[7] = a[off + 4] >> 3;
            off += 5;

            let mut j = 0usize;
            while j < 8 {
                r.coeffs[8 * i + j] = (((t[j] & 31) as u32 * Q_U32 + 16) >> 5) as i16;
                j += 1;
            }
            i += 1;
        }
        crypto::zero_explicit_bytes(&mut t);
    } else {
        panic!("crypto/mlkem: invalid compressed polynomial length");
    }
    return;
}

// poly_tobytes serializes a polynomial into 12-bit packed form.
fn poly_tobytes(r: &mut [u8], a: &Poly) {
    assert!(r.len() >= POLYBYTES, "crypto/mlkem: invalid buffer");

    let mut i = 0usize;
    while i < N / 2 {
        // Map to positive standard representatives.
        let mut t0 = a.coeffs[2 * i] as u16;
        t0 = t0.wrapping_add(((t0 as i16) >> 15 & Q) as u16);
        let mut t1 = a.coeffs[2 * i + 1] as u16;
        t1 = t1.wrapping_add(((t1 as i16) >> 15 & Q) as u16);
        r[3 * i] = t0 as u8;
        r[3 * i + 1] = ((t0 >> 8) as u8) | ((t1 << 4) as u8);
        r[3 * i + 2] = (t1 >> 4) as u8;
        i += 1;
    }
    return;
}

// poly_frombytes deserializes a polynomial and checks canonical coefficients (all coefficients must be less than q).
fn poly_frombytes(r: &mut Poly, a: &[u8]) -> bool {
    assert!(a.len() >= POLYBYTES, "crypto/mlkem: invalid buffer");

    let mut ok = true;
    let mut i = 0usize;
    while i < N / 2 {
        let c0 = (((a[3 * i] as u16) | ((a[3 * i + 1] as u16) << 8)) & 0xfff) as i16;
        let c1 = ((((a[3 * i + 1] as u16) >> 4) | ((a[3 * i + 2] as u16) << 4)) & 0xfff) as i16;
        r.coeffs[2 * i] = c0;
        r.coeffs[2 * i + 1] = c1;
        if c0 >= Q || c1 >= Q {
            ok = false;
        }
        i += 1;
    }
    return ok;
}

// poly_frommsg encodes a 32-byte message as a polynomial.
fn poly_frommsg(r: &mut Poly, msg: &[u8]) {
    assert!(
        msg.len() == INDCPA_MSGBYTES,
        "crypto/mlkem: invalid message length"
    );
    let mut i = 0usize;
    while i < N / 8 {
        let mut j = 0usize;
        while j < 8 {
            let bit = ((msg[i] >> j) & 1) as u16;
            r.coeffs[8 * i + j] = crypto::csel_i16(0, (Q + 1) / 2, bit);
            j += 1;
        }
        i += 1;
    }
    return;
}

// poly_tomsg decodes a polynomial into a 32-byte message.
fn poly_tomsg(msg: &mut [u8], a: &Poly) {
    assert!(
        msg.len() == INDCPA_MSGBYTES,
        "crypto/mlkem: invalid message length"
    );
    let mut i = 0usize;
    while i < N / 8 {
        msg[i] = 0;
        let mut j = 0usize;
        while j < 8 {
            let mut t = a.coeffs[8 * i + j] as u32;
            // t = (((t << 1) + Q/2)/Q) & 1
            t = t.wrapping_shl(1);
            t = t.wrapping_add(1665);
            t = t.wrapping_mul(80635);
            t >>= 28;
            t &= 1;
            msg[i] |= (t as u8) << j;
            j += 1;
        }
        i += 1;
    }
    return;
}

fn poly_getnoise_eta1_512(r: &mut Poly, seed: &[u8], iv: u8) {
    let mut buf = [0u8; ETA1_512 * N / 4];
    prf(&mut buf, seed, iv);
    poly_cbd_eta1_512(r, &buf);
    crypto::zero_explicit_bytes(&mut buf);
    return;
}

fn poly_getnoise_eta1(r: &mut Poly, seed: &[u8], iv: u8) {
    let mut buf = [0u8; ETA1 * N / 4];
    prf(&mut buf, seed, iv);
    poly_cbd_eta1(r, &buf);
    crypto::zero_explicit_bytes(&mut buf);
    return;
}

fn poly_getnoise_eta2(r: &mut Poly, seed: &[u8], iv: u8) {
    let mut buf = [0u8; ETA2 * N / 4];
    prf(&mut buf, seed, iv);
    poly_cbd_eta2(r, &buf);
    crypto::zero_explicit_bytes(&mut buf);
    return;
}

fn poly_ntt(r: &mut Poly) {
    ntt(&mut r.coeffs);
    poly_reduce(r);
    return;
}

fn poly_invntt_tomont(r: &mut Poly) {
    invntt(&mut r.coeffs);
    return;
}

fn poly_basemul_montgomery(r: &mut Poly, a: &Poly, b: &Poly) {
    let mut i = 0usize;
    while i < N / 4 {
        let j = 4 * i;
        let p0 = base_case_multiply(
            a.coeffs[j],
            a.coeffs[j + 1],
            b.coeffs[j],
            b.coeffs[j + 1],
            ZETAS[64 + i],
        );
        let p1 = base_case_multiply(
            a.coeffs[j + 2],
            a.coeffs[j + 3],
            b.coeffs[j + 2],
            b.coeffs[j + 3],
            -ZETAS[64 + i],
        );
        r.coeffs[j] = p0.0;
        r.coeffs[j + 1] = p0.1;
        r.coeffs[j + 2] = p1.0;
        r.coeffs[j + 3] = p1.1;
        i += 1;
    }
    return;
}

fn poly_tomont(r: &mut Poly) {
    const F: i16 = 1353; // (1 << 32) % Q
    let mut i = 0usize;
    while i < N {
        r.coeffs[i] = montgomery_reduce((r.coeffs[i] as i32) * (F as i32));
        i += 1;
    }
    return;
}

fn poly_reduce(r: &mut Poly) {
    let mut i = 0usize;
    while i < N {
        r.coeffs[i] = barrett_reduce(r.coeffs[i]);
        i += 1;
    }
    return;
}

fn poly_add_assign(r: &mut Poly, b: &Poly) {
    let mut i = 0usize;
    while i < N {
        r.coeffs[i] = r.coeffs[i].wrapping_add(b.coeffs[i]);
        i += 1;
    }
    return;
}

fn poly_sub_assign(r: &mut Poly, b: &Poly) {
    let mut i = 0usize;
    while i < N {
        r.coeffs[i] = r.coeffs[i].wrapping_sub(b.coeffs[i]);
        i += 1;
    }
    return;
}

fn poly_add(r: &mut Poly, a: &Poly, b: &Poly) {
    let mut i = 0usize;
    while i < N {
        r.coeffs[i] = a.coeffs[i].wrapping_add(b.coeffs[i]);
        i += 1;
    }
    return;
}

fn poly_sub(r: &mut Poly, a: &Poly, b: &Poly) {
    let mut i = 0usize;
    while i < N {
        r.coeffs[i] = a.coeffs[i].wrapping_sub(b.coeffs[i]);
        i += 1;
    }
    return;
}

fn poly_zero(a: &mut Poly) {
    *a = Poly::default();
    return;
}

fn poly_compressed_bytes(k: usize) -> usize {
    if k == K_512 {
        return POLYCOMPRESSEDBYTES_512;
    }
    if k == K_768 {
        return POLYCOMPRESSEDBYTES_768;
    }
    if k == K_1024 {
        return POLYCOMPRESSEDBYTES_1024;
    }
    panic!("crypto/mlkem: invalid k");
}

fn polyvec_compress(r: &mut [u8], a: &Polyvec, kay: usize) {
    if r.len() == POLYVECCOMPRESSEDBYTES_512 || r.len() == POLYVECCOMPRESSEDBYTES_768 {
        assert!(kay == K_512 || kay == K_768);

        let mut t = [0u16; 4];
        let mut off = 0usize;
        let mut i = 0usize;
        while i < kay {
            let mut j = 0usize;
            while j < N / 4 {
                let mut k = 0usize;
                while k < 4 {
                    let mut v = a.vec[i].coeffs[4 * j + k] as u16;
                    v = v.wrapping_add((((v as i16) >> 15) & Q) as u16);
                    // t[k] = ((((u32)t[k] << 10) + Q/2)/Q) & 0x3ff
                    let mut d0 = v as u64;
                    d0 <<= 10;
                    d0 += 1665;
                    d0 *= 1290167;
                    d0 >>= 32;
                    t[k] = (d0 & 0x3ff) as u16;
                    k += 1;
                }
                r[off] = t[0] as u8;
                r[off + 1] = ((t[0] >> 8) | (t[1] << 2)) as u8;
                r[off + 2] = ((t[1] >> 6) | (t[2] << 4)) as u8;
                r[off + 3] = ((t[2] >> 4) | (t[3] << 6)) as u8;
                r[off + 4] = (t[3] >> 2) as u8;
                off += 5;
                j += 1;
            }
            i += 1;
        }
        crypto::zero_explicit_u16(&mut t);
    } else if r.len() == POLYVECCOMPRESSEDBYTES_1024 {
        assert!(kay == K_1024);

        let mut t = [0u16; 8];
        let mut off = 0usize;
        let mut i = 0usize;
        while i < K_1024 {
            let mut j = 0usize;
            while j < N / 8 {
                let mut k = 0usize;
                while k < 8 {
                    let mut v = a.vec[i].coeffs[8 * j + k] as u16;
                    v = v.wrapping_add((((v as i16) >> 15) & Q) as u16);
                    // t[k] = ((((u32)t[k] << 11) + Q/2)/Q) & 0x7ff
                    let mut d0 = v as u64;
                    d0 <<= 11;
                    d0 += 1664;
                    d0 *= 645084;
                    d0 >>= 31;
                    t[k] = (d0 & 0x7ff) as u16;
                    k += 1;
                }
                r[off] = t[0] as u8;
                r[off + 1] = ((t[0] >> 8) | (t[1] << 3)) as u8;
                r[off + 2] = ((t[1] >> 5) | (t[2] << 6)) as u8;
                r[off + 3] = (t[2] >> 2) as u8;
                r[off + 4] = ((t[2] >> 10) | (t[3] << 1)) as u8;
                r[off + 5] = ((t[3] >> 7) | (t[4] << 4)) as u8;
                r[off + 6] = ((t[4] >> 4) | (t[5] << 7)) as u8;
                r[off + 7] = (t[5] >> 1) as u8;
                r[off + 8] = ((t[5] >> 9) | (t[6] << 2)) as u8;
                r[off + 9] = ((t[6] >> 6) | (t[7] << 5)) as u8;
                r[off + 10] = (t[7] >> 3) as u8;
                off += 11;
                j += 1;
            }
            i += 1;
        }
        crypto::zero_explicit_u16(&mut t);
    } else {
        panic!("crypto/mlkem: invalid compressed polyvec length");
    }
    return;
}

fn polyvec_decompress(r: &mut Polyvec, a: &[u8], kay: usize) {
    if a.len() == POLYVECCOMPRESSEDBYTES_512 || a.len() == POLYVECCOMPRESSEDBYTES_768 {
        assert!(kay == K_512 || kay == K_768);

        let mut t = [0u16; 4];
        let mut off = 0usize;
        let mut i = 0usize;
        while i < kay {
            let mut j = 0usize;
            while j < N / 4 {
                t[0] = (a[off] as u16) | ((a[off + 1] as u16) << 8);
                t[1] = ((a[off + 1] >> 2) as u16) | ((a[off + 2] as u16) << 6);
                t[2] = ((a[off + 2] >> 4) as u16) | ((a[off + 3] as u16) << 4);
                t[3] = ((a[off + 3] >> 6) as u16) | ((a[off + 4] as u16) << 2);
                off += 5;

                let mut k = 0usize;
                while k < 4 {
                    r.vec[i].coeffs[4 * j + k] =
                        ((((t[k] & 0x3ff) as u32) * Q_U32 + 512) >> 10) as i16;
                    k += 1;
                }
                j += 1;
            }
            i += 1;
        }
        crypto::zero_explicit_u16(&mut t);
    } else if a.len() == POLYVECCOMPRESSEDBYTES_1024 {
        let mut t = [0u16; 8];
        let mut off = 0usize;
        let mut i = 0usize;
        while i < K_1024 {
            let mut j = 0usize;
            while j < N / 8 {
                t[0] = (a[off] as u16) | ((a[off + 1] as u16) << 8);
                t[1] = ((a[off + 1] >> 3) as u16) | ((a[off + 2] as u16) << 5);
                t[2] = ((a[off + 2] >> 6) as u16)
                    | ((a[off + 3] as u16) << 2)
                    | ((a[off + 4] as u16) << 10);
                t[3] = ((a[off + 4] >> 1) as u16) | ((a[off + 5] as u16) << 7);
                t[4] = ((a[off + 5] >> 4) as u16) | ((a[off + 6] as u16) << 4);
                t[5] = ((a[off + 6] >> 7) as u16)
                    | ((a[off + 7] as u16) << 1)
                    | ((a[off + 8] as u16) << 9);
                t[6] = ((a[off + 8] >> 2) as u16) | ((a[off + 9] as u16) << 6);
                t[7] = ((a[off + 9] >> 5) as u16) | ((a[off + 10] as u16) << 3);
                off += 11;

                let mut k = 0usize;
                while k < 8 {
                    r.vec[i].coeffs[8 * j + k] =
                        ((((t[k] & 0x7ff) as u32) * Q_U32 + 1024) >> 11) as i16;
                    k += 1;
                }
                j += 1;
            }
            i += 1;
        }
        crypto::zero_explicit_u16(&mut t);
    } else {
        panic!("crypto/mlkem: invalid compressed polyvec length");
    }
    return;
}

fn polyvec_tobytes(r: &mut [u8], a: &Polyvec, k: usize) {
    assert!(r.len() == k * POLYBYTES, "crypto/mlkem: invalid buffer");
    let mut off = 0usize;
    let mut i = 0usize;
    while i < k {
        poly_tobytes(&mut r[off..off + POLYBYTES], &a.vec[i]);
        off += POLYBYTES;
        i += 1;
    }
    return;
}

fn polyvec_frombytes(r: &mut Polyvec, a: &[u8], k: usize) -> bool {
    if k != K_512 && k != K_768 && k != K_1024 {
        panic!("crypto/mlkem: invalid POLYVECBYTES");
    }
    assert!(a.len() == k * POLYBYTES, "crypto/mlkem: invalid buffer");

    let mut ok = true;
    let mut off = 0usize;
    let mut i = 0usize;
    while i < k {
        if !poly_frombytes(&mut r.vec[i], &a[off..off + POLYBYTES]) {
            ok = false;
        }
        off += POLYBYTES;
        i += 1;
    }
    return ok;
}

fn polyvec_byte_size(k: usize) -> usize {
    if k == K_512 || k == K_768 || k == K_1024 {
        return k * POLYBYTES;
    }
    return 0;
}

fn polyvec_compressed_byte_size(k: usize) -> usize {
    if k == K_512 {
        return POLYVECCOMPRESSEDBYTES_512;
    }
    if k == K_768 {
        return POLYVECCOMPRESSEDBYTES_768;
    }
    if k == K_1024 {
        return POLYVECCOMPRESSEDBYTES_1024;
    }
    return 0;
}

fn polyvec_ntt(r: &mut Polyvec, k: usize) {
    let mut i = 0usize;
    while i < k {
        poly_ntt(&mut r.vec[i]);
        i += 1;
    }
    return;
}

fn polyvec_invntt_tomont(r: &mut Polyvec, k: usize) {
    let mut i = 0usize;
    while i < k {
        poly_invntt_tomont(&mut r.vec[i]);
        i += 1;
    }
    return;
}

fn polyvec_basemul_acc_montgomery(r: &mut Poly, a: &Polyvec, b: &Polyvec, k: usize) {
    let mut t = Poly::default();
    poly_basemul_montgomery(r, &a.vec[0], &b.vec[0]);
    let mut i = 1usize;
    while i < k {
        poly_basemul_montgomery(&mut t, &a.vec[i], &b.vec[i]);
        poly_add_assign(r, &t);
        i += 1;
    }
    poly_reduce(r);
    poly_zero(&mut t);
    return;
}

fn polyvec_reduce(r: &mut Polyvec, k: usize) {
    let mut i = 0usize;
    while i < k {
        poly_reduce(&mut r.vec[i]);
        i += 1;
    }
    return;
}

fn polyvec_add_assign(r: &mut Polyvec, b: &Polyvec, k: usize) {
    let mut i = 0usize;
    while i < k {
        poly_add_assign(&mut r.vec[i], &b.vec[i]);
        i += 1;
    }
    return;
}

fn polyvec_clear(r: &mut Polyvec) {
    *r = Polyvec::default();
    return;
}

fn pack_pk(r: &mut [u8], pk: &Polyvec, seed: &[u8], k: usize) -> bool {
    let pk_len = polyvec_byte_size(k);
    if pk_len == 0 {
        return false;
    }
    if seed.len() != SYMBYTES || r.len() != pk_len + SYMBYTES {
        return false;
    }

    polyvec_tobytes(&mut r[..pk_len], pk, k);
    let mut i = 0usize;
    while i < SYMBYTES {
        r[pk_len + i] = seed[i];
        i += 1;
    }
    return true;
}

fn unpack_pk(pk: &mut Polyvec, seed: &mut [u8], packedpk: &[u8]) -> bool {
    if packedpk.len() < SYMBYTES {
        return false;
    }
    let pk_len = packedpk.len() - SYMBYTES;
    let k: usize = if pk_len == POLYVECBYTES_512 {
        K_512
    } else if pk_len == POLYVECBYTES_768 {
        K_768
    } else if pk_len == POLYVECBYTES_1024 {
        K_1024
    } else {
        return false;
    };
    if seed.len() != SYMBYTES {
        return false;
    }

    let ok = polyvec_frombytes(pk, &packedpk[..pk_len], k);
    let mut i = 0usize;
    while i < SYMBYTES {
        seed[i] = packedpk[pk_len + i];
        i += 1;
    }
    return ok;
}

fn pack_sk(r: &mut [u8], sk: &Polyvec, k: usize) -> bool {
    if r.is_empty() || r.len() != polyvec_byte_size(k) {
        return false;
    }
    polyvec_tobytes(r, sk, k);
    return true;
}

fn unpack_sk(sk: &mut Polyvec, packedsk: &[u8]) -> bool {
    let k: usize = if packedsk.len() == POLYVECBYTES_512 {
        K_512
    } else if packedsk.len() == POLYVECBYTES_768 {
        K_768
    } else if packedsk.len() == POLYVECBYTES_1024 {
        K_1024
    } else {
        return false;
    };
    return polyvec_frombytes(sk, packedsk, k);
}

fn pack_ciphertext(r: &mut [u8], b: &Polyvec, v: &Poly, k: usize) -> bool {
    let b_len = polyvec_compressed_byte_size(k);
    if r.len() != b_len + poly_compressed_bytes(k) {
        return false;
    }
    polyvec_compress(&mut r[..b_len], b, k);
    poly_compress(&mut r[b_len..], v);
    return true;
}

fn unpack_ciphertext(b: &mut Polyvec, v: &mut Poly, c: &[u8]) -> usize {
    let b_len: usize;
    let k: usize;
    if c.len() == INDCPA_BYTES_512 {
        b_len = POLYVECCOMPRESSEDBYTES_512;
        k = K_512;
    } else if c.len() == INDCPA_BYTES_768 {
        b_len = POLYVECCOMPRESSEDBYTES_768;
        k = K_768;
    } else if c.len() == INDCPA_BYTES_1024 {
        b_len = POLYVECCOMPRESSEDBYTES_1024;
        k = K_1024;
    } else {
        return 0;
    }

    polyvec_decompress(b, &c[..b_len], k);
    poly_decompress(v, &c[b_len..]);
    return k;
}

fn rej_uniform(r: &mut [i16], buf: &[u8]) -> usize {
    let r_len = r.len();
    let b_len = buf.len();
    let mut ctr = 0usize;
    let mut pos = 0usize;
    while ctr < r_len && pos + 3 <= b_len {
        let val0 = ((buf[pos] as u16) | ((buf[pos + 1] as u16) << 8)) & 0xfff;
        let val1 = (((buf[pos + 1] as u16) >> 4) | ((buf[pos + 2] as u16) << 4)) & 0xfff;
        pos += 3;

        if val0 < Q_U16 {
            r[ctr] = val0 as i16;
            ctr += 1;
        }
        if ctr < r_len && val1 < Q_U16 {
            r[ctr] = val1 as i16;
            ctr += 1;
        }
    }
    return ctr;
}

fn gen_matrix(a: &mut [Polyvec], seed: &[u8], transposed: bool, k: usize) {
    const GEN_MATRIX_NBLOCKS: usize =
        (12 * N / 8 * (1 << 12) / (Q_U32 as usize) + XOF_BLOCKBYTES) / XOF_BLOCKBYTES;

    let mut buf = [0u8; GEN_MATRIX_NBLOCKS * XOF_BLOCKBYTES];
    let mut ctx = shake::Context::default();
    let mut i = 0usize;
    while i < k {
        let mut j = 0usize;
        while j < k {
            if transposed {
                xof_absorb(&mut ctx, seed, i as u8, j as u8);
            } else {
                xof_absorb(&mut ctx, seed, j as u8, i as u8);
            }

            shake::read(&mut ctx, &mut buf);
            let mut ctr = rej_uniform(&mut a[i].vec[j].coeffs, &buf);

            let mut b = [0u8; XOF_BLOCKBYTES];
            while ctr < N {
                shake::read(&mut ctx, &mut b);
                ctr += rej_uniform(&mut a[i].vec[j].coeffs[ctr..], &b);
            }
            crypto::zero_explicit_bytes(&mut b);
            j += 1;
        }
        i += 1;
    }
    shake::reset(&mut ctx);
    crypto::zero_explicit_bytes(&mut buf);
    return;
}

// K_PKE_Decryption_Key is the internal K-PKE secret key.
#[derive(Clone, Copy)]
pub(crate) struct K_PKE_Decryption_Key {
    pub(crate) pv: Polyvec,
    pub(crate) k: usize,
}

impl Default for K_PKE_Decryption_Key {
    fn default() -> K_PKE_Decryption_Key {
        return K_PKE_Decryption_Key {
            pv: Polyvec::default(),
            k: 0,
        };
    }
}

// K_PKE_Encryption_Key is the internal K-PKE public key.
#[derive(Clone, Copy)]
pub(crate) struct K_PKE_Encryption_Key {
    pub(crate) pv: Polyvec,
    pub(crate) p: [u8; SYMBYTES],
    pub(crate) k: usize,
}

impl Default for K_PKE_Encryption_Key {
    fn default() -> K_PKE_Encryption_Key {
        return K_PKE_Encryption_Key {
            pv: Polyvec::default(),
            p: [0u8; SYMBYTES],
            k: 0,
        };
    }
}

fn k_pke_encryption_key_set(dst: &mut K_PKE_Encryption_Key, src: &K_PKE_Encryption_Key) {
    *dst = K_PKE_Encryption_Key::default();
    let mut i = 0usize;
    while i < src.k {
        dst.pv.vec[i] = src.pv.vec[i];
        i += 1;
    }
    dst.p = src.p;
    dst.k = src.k;
    return;
}

fn k_pke_keygen(ek: &mut K_PKE_Encryption_Key, dk: &mut K_PKE_Decryption_Key, d: &[u8], k: usize) {
    assert!(d.len() == SYMBYTES, "crypto/mlkem: invalid K-PKE d");
    assert!(
        k == K_512 || k == K_768 || k == K_1024,
        "crypto/mlkem: invalid k"
    );

    let mut ek_out = K_PKE_Encryption_Key::default();
    let mut dk_out = K_PKE_Decryption_Key::default();

    let mut input = [0u8; SYMBYTES + 1];
    let mut i = 0usize;
    while i < SYMBYTES {
        input[i] = d[i];
        i += 1;
    }
    input[SYMBYTES] = k as u8;
    let mut buf = [0u8; 2 * SYMBYTES];
    hash_g(&mut buf, &[&input]);
    crypto::zero_explicit_bytes(&mut input);

    let mut p = [0u8; SYMBYTES];
    let mut sigma = [0u8; SYMBYTES];
    i = 0;
    while i < SYMBYTES {
        p[i] = buf[i];
        sigma[i] = buf[SYMBYTES + i];
        i += 1;
    }
    crypto::zero_explicit_bytes(&mut buf);

    let mut a_ = [Polyvec::default(); K_MAX];
    let mut e = Polyvec::default();

    gen_matrix(&mut a_[..k], &p, false, k);

    let mut n = 0u8;
    i = 0;
    while i < k {
        if k != K_512 {
            poly_getnoise_eta1(&mut dk_out.pv.vec[i], &sigma, n);
        } else {
            poly_getnoise_eta1_512(&mut dk_out.pv.vec[i], &sigma, n);
        }
        n = n.wrapping_add(1);
        i += 1;
    }
    i = 0;
    while i < k {
        if k != K_512 {
            poly_getnoise_eta1(&mut e.vec[i], &sigma, n);
        } else {
            poly_getnoise_eta1_512(&mut e.vec[i], &sigma, n);
        }
        n = n.wrapping_add(1);
        i += 1;
    }

    polyvec_ntt(&mut dk_out.pv, k);
    polyvec_ntt(&mut e, k);

    i = 0;
    while i < k {
        polyvec_basemul_acc_montgomery(&mut ek_out.pv.vec[i], &a_[i], &dk_out.pv, k);
        poly_tomont(&mut ek_out.pv.vec[i]);
        i += 1;
    }

    polyvec_add_assign(&mut ek_out.pv, &e, k);
    polyvec_reduce(&mut ek_out.pv, k);

    ek_out.p = p;
    dk_out.k = k;
    ek_out.k = k;

    *ek = ek_out;
    *dk = dk_out;

    let mut ai = 0usize;
    while ai < k {
        polyvec_clear(&mut a_[ai]);
        ai += 1;
    }
    polyvec_clear(&mut e);
    polyvec_clear(&mut ek_out.pv);
    polyvec_clear(&mut dk_out.pv);
    crypto::zero_explicit_bytes(&mut p);
    crypto::zero_explicit_bytes(&mut sigma);
    return;
}

fn k_pke_encrypt(ciphertext: &mut [u8], ek: &K_PKE_Encryption_Key, m: &[u8], r: &[u8]) -> bool {
    assert!(m.len() == INDCPA_MSGBYTES, "crypto/mlkem: invalid K-PKE m");
    assert!(r.len() == SYMBYTES, "crypto/mlkem: invalid K-PKE r");

    let k = ek.k;

    let mut at_ = [Polyvec::default(); K_MAX];
    let mut sp = Polyvec::default();
    let mut ep = Polyvec::default();
    let mut b = Polyvec::default();
    let mut kay = Poly::default();
    let mut epp = Poly::default();
    let mut v = Poly::default();

    poly_frommsg(&mut kay, m);

    gen_matrix(&mut at_[..k], &ek.p, true, k);

    let mut n = 0u8;
    let mut i = 0usize;
    while i < k {
        if k != K_512 {
            poly_getnoise_eta1(&mut sp.vec[i], r, n);
        } else {
            poly_getnoise_eta1_512(&mut sp.vec[i], r, n);
        }
        n = n.wrapping_add(1);
        i += 1;
    }
    i = 0;
    while i < k {
        poly_getnoise_eta2(&mut ep.vec[i], r, n);
        n = n.wrapping_add(1);
        i += 1;
    }
    poly_getnoise_eta2(&mut epp, r, n);

    polyvec_ntt(&mut sp, k);

    i = 0;
    while i < k {
        polyvec_basemul_acc_montgomery(&mut b.vec[i], &at_[i], &sp, k);
        i += 1;
    }

    polyvec_basemul_acc_montgomery(&mut v, &ek.pv, &sp, k);

    polyvec_invntt_tomont(&mut b, k);
    poly_invntt_tomont(&mut v);

    polyvec_add_assign(&mut b, &ep, k);
    poly_add_assign(&mut v, &epp);
    poly_add_assign(&mut v, &kay);
    polyvec_reduce(&mut b, k);
    poly_reduce(&mut v);

    let ok = pack_ciphertext(ciphertext, &b, &v, k);

    let mut ai = 0usize;
    while ai < k {
        polyvec_clear(&mut at_[ai]);
        ai += 1;
    }
    polyvec_clear(&mut sp);
    polyvec_clear(&mut ep);
    polyvec_clear(&mut b);
    poly_zero(&mut epp);
    poly_zero(&mut v);
    poly_zero(&mut kay);
    return ok;
}

fn k_pke_decrypt(plaintext: &mut [u8], dk: &K_PKE_Decryption_Key, c: &[u8]) -> bool {
    if plaintext.len() != INDCPA_MSGBYTES {
        return false;
    }

    let k = dk.k;

    let mut b = Polyvec::default();
    let mut v = Poly::default();
    let mut mp = Poly::default();

    if unpack_ciphertext(&mut b, &mut v, c) != k {
        polyvec_clear(&mut b);
        poly_zero(&mut v);
        poly_zero(&mut mp);
        return false;
    }

    polyvec_ntt(&mut b, k);
    polyvec_basemul_acc_montgomery(&mut mp, &dk.pv, &b, k);
    poly_invntt_tomont(&mut mp);

    let mp_old = mp;
    poly_sub(&mut mp, &v, &mp_old);
    poly_reduce(&mut mp);

    poly_tomsg(plaintext, &mp);

    polyvec_clear(&mut b);
    poly_zero(&mut v);
    poly_zero(&mut mp);
    return true;
}

/// Decapsulation_Key is a ML-KEM decapsulation (aka "private") key. This implementation includes the encapsulation (aka "public") key as well for cases where the decapsulation key is reused (e.g. HPKE with X-Wing).
#[derive(Clone, Copy)]
pub struct Decapsulation_Key {
    pub(crate) pke_dk: K_PKE_Decryption_Key,
    pub(crate) ek: Encapsulation_Key,
    pub(crate) seed: [u8; SYMBYTES * 2], // (d, z)
}

impl Default for Decapsulation_Key {
    fn default() -> Decapsulation_Key {
        return Decapsulation_Key {
            pke_dk: K_PKE_Decryption_Key::default(),
            ek: Encapsulation_Key::default(),
            seed: [0u8; SYMBYTES * 2],
        };
    }
}

/// Encapsulation_Key is a ML-KEM encapsulation (aka "public") key.
#[derive(Clone, Copy)]
pub struct Encapsulation_Key {
    pub(crate) pke_ek: K_PKE_Encryption_Key,
    pub(crate) raw_bytes: [u8; INDCPA_PUBLICKEYBYTES_MAX],
    pub(crate) h: [u8; SYMBYTES],
}

impl Default for Encapsulation_Key {
    fn default() -> Encapsulation_Key {
        return Encapsulation_Key {
            pke_ek: K_PKE_Encryption_Key::default(),
            raw_bytes: [0u8; INDCPA_PUBLICKEYBYTES_MAX],
            h: [0u8; SYMBYTES],
        };
    }
}

pub(crate) fn decapsulation_key_clear(dk: &mut Decapsulation_Key) {
    *dk = Decapsulation_Key::default();
    return;
}

pub(crate) fn encapsulation_key_clear(ek: &mut Encapsulation_Key) {
    *ek = Encapsulation_Key::default();
    return;
}

pub(crate) fn decapsulation_key_expanded_bytes(dk: &Decapsulation_Key, dst: &mut [u8]) {
    let sk = &dk.pke_dk;
    let pv_len = polyvec_byte_size(sk.k);
    let ek_len = pv_len + SYMBYTES;

    let mut off = 0usize;
    let _ = pack_sk(&mut dst[off..off + pv_len], &sk.pv, sk.k);
    off += pv_len;
    let mut i = 0usize;
    while i < ek_len {
        dst[off + i] = dk.ek.raw_bytes[i];
        i += 1;
    }
    off += ek_len;
    // h is SHA3-256 of the raw encapsulation key.
    let mut ek_copy = [0u8; INDCPA_PUBLICKEYBYTES_MAX];
    let mut j = 0usize;
    while j < ek_len {
        ek_copy[j] = dk.ek.raw_bytes[j];
        j += 1;
    }
    hash_h(&mut dst[off..off + SYMBYTES], &ek_copy[..ek_len]);
    crypto::zero_explicit_bytes(&mut ek_copy);
    off += SYMBYTES;
    j = 0;
    while j < SYMBYTES {
        dst[off + j] = dk.seed[SYMBYTES + j];
        j += 1;
    }
    return;
}

pub(crate) fn encapsulation_key_set_bytes(ek: &mut Encapsulation_Key, k: usize, b: &[u8]) -> bool {
    let k_len: usize = if k == K_512 {
        ENCAPSKEYBYTES_512
    } else if k == K_768 {
        ENCAPSKEYBYTES_768
    } else if k == K_1024 {
        ENCAPSKEYBYTES_1024
    } else {
        return false;
    };
    if b.len() != k_len {
        return false;
    }

    let mut pv = Polyvec::default();
    let mut seed = [0u8; SYMBYTES];
    let ok = unpack_pk(&mut pv, &mut seed, b);
    ek.pke_ek.pv = pv;
    ek.pke_ek.p = seed;
    ek.pke_ek.k = k;
    let mut i = 0usize;
    while i < k_len {
        ek.raw_bytes[i] = b[i];
        i += 1;
    }
    hash_h(&mut ek.h, b);

    // FIPS 203 unlike Kyber requires canonical encoding of encapsulation keys (Section 7.2), which is checked in unpack_pk.
    if !ok {
        encapsulation_key_clear(ek);
    }
    return ok;
}

pub(crate) fn encapsulation_key_set_decaps(ek: &mut Encapsulation_Key, dk: &Decapsulation_Key) {
    let dk_ek = &dk.ek.pke_ek;
    assert!(
        dk_ek.k == K_512 || dk_ek.k == K_768 || dk_ek.k == K_1024,
        "crypto/mlkem: invalid decaps k"
    );

    k_pke_encryption_key_set(&mut ek.pke_ek, dk_ek);
    ek.raw_bytes = dk.ek.raw_bytes;
    ek.h = dk.ek.h;
    return;
}

pub(crate) fn kem_keygen_internal(dk: &mut Decapsulation_Key, seed: &[u8], k: usize) {
    assert!(seed.len() == 2 * SYMBYTES, "crypto/mlkem: invalid seed");

    *dk = Decapsulation_Key::default();

    let mut d = [0u8; SYMBYTES];
    let mut z = [0u8; SYMBYTES];
    let mut i = 0usize;
    while i < SYMBYTES {
        d[i] = seed[i];
        z[i] = seed[SYMBYTES + i];
        i += 1;
    }

    let mut pke_ek = K_PKE_Encryption_Key::default();
    let mut pke_dk = K_PKE_Decryption_Key::default();
    k_pke_keygen(&mut pke_ek, &mut pke_dk, &d, k);

    let mut ek = Encapsulation_Key {
        pke_ek,
        raw_bytes: [0u8; INDCPA_PUBLICKEYBYTES_MAX],
        h: [0u8; SYMBYTES],
    };
    let ek_len = polyvec_byte_size(k) + SYMBYTES;
    let packed = pack_pk(&mut ek.raw_bytes[..ek_len], &ek.pke_ek.pv, &ek.pke_ek.p, k);
    assert!(packed, "crypto/mlkem: failed to pack K-PKE ek");
    hash_h(&mut ek.h, &ek.raw_bytes[..ek_len]);

    dk.pke_dk = pke_dk;
    dk.ek = ek;
    dk.seed[..SYMBYTES].copy_from_slice(&d);
    dk.seed[SYMBYTES..].copy_from_slice(&z);

    crypto::zero_explicit_bytes(&mut d);
    crypto::zero_explicit_bytes(&mut z);
    return;
}

pub(crate) fn kem_encaps_internal(
    shared_secret: &mut [u8],
    ciphertext: &mut [u8],
    ek: &Encapsulation_Key,
    randomness: &[u8],
) {
    assert!(shared_secret.len() == SYMBYTES, "crypto/mlkem: invalid K");
    assert!(randomness.len() == SYMBYTES, "crypto/mlkem: invalid m");
    assert!(
        ciphertext.len() == ct_len_for_k(ek.pke_ek.k),
        "crypto/mlkem: invalid ciphertext length"
    );

    let mut buf = [0u8; 2 * SYMBYTES];
    hash_g(&mut buf, &[randomness, &ek.h]);

    // Cannot fail; ciphertext length is valid.
    let _ = k_pke_encrypt(ciphertext, &ek.pke_ek, randomness, &buf[SYMBYTES..]);

    let mut i = 0usize;
    while i < SYMBYTES {
        shared_secret[i] = buf[i];
        i += 1;
    }
    crypto::zero_explicit_bytes(&mut buf);
    return;
}

pub(crate) fn kem_decaps_internal(
    shared_secret: &mut [u8],
    dk: &Decapsulation_Key,
    ciphertext: &[u8],
) {
    let ct_len = ct_len_for_k(dk.pke_dk.k);
    assert!(
        ciphertext.len() == ct_len,
        "crypto/mlkem: invalid ciphertext length"
    );

    let mut m_ = [0u8; SYMBYTES];
    // Cannot fail; ciphertext length is valid.
    let _ = k_pke_decrypt(&mut m_, &dk.pke_dk, ciphertext);

    let mut buf = [0u8; 2 * SYMBYTES];
    hash_g(&mut buf, &[&m_, &dk.ek.h]);

    rkprf(shared_secret, &dk.seed[SYMBYTES..], ciphertext);

    let mut ct_buf = [0u8; CIPHERTEXTBYTES_MAX];
    {
        let ct_ = &mut ct_buf[..ct_len];
        let _ = k_pke_encrypt(ct_, &dk.ek.pke_ek, &m_, &buf[SYMBYTES..]);
    }

    let ok = crypto::compare_constant_time(ciphertext, &ct_buf[..ct_len]);
    let ctrl: u8 = if ok { 1 } else { 0 };
    crypto::cmov_bytes(shared_secret, &buf[..SYMBYTES], ctrl);

    crypto::zero_explicit_bytes(&mut m_);
    crypto::zero_explicit_bytes(&mut buf);
    crypto::zero_explicit_bytes(&mut ct_buf);
    return;
}

fn ct_len_for_k(k: usize) -> usize {
    if k == K_512 {
        return CIPHERTEXTBYTES_512;
    }
    if k == K_768 {
        return CIPHERTEXTBYTES_768;
    }
    if k == K_1024 {
        return CIPHERTEXTBYTES_1024;
    }
    panic!("crypto/mlkem: invalid k for ciphertext length");
}
