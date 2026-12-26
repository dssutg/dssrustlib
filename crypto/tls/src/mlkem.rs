//! Inlined ML-KEM-768 (FIPS 203) implementation used by the TLS X25519MLKEM768 hybrid key share.
//! SHA3/SHAKE are provided by the inlined `sha3mod`/`shakemod` modules.

use crate::sha3mod;
use crate::shakemod;

/// K_768 is the module rank for ML-KEM-768.
const K: usize = 3;
/// N is the polynomial degree.
const N: usize = 256;
/// Q is the ML-KEM prime modulus.
const Q: i32 = 3329;
/// SYMBYTES is the shared-secret / seed symbol size.
pub(crate) const SYMBYTES: usize = 32;
/// POLYBYTES is the serialized polynomial size.
const POLYBYTES: usize = 384;
/// POLYCOMPRESSEDBYTES is the compressed polynomial size.
const POLYCOMPRESSEDBYTES: usize = 128;
/// POLYVECBYTES is the serialized vector size.
const POLYVECBYTES: usize = K * POLYBYTES;
/// POLYVECCOMPRESSEDBYTES is the compressed vector size.
const POLYVECCOMPRESSEDBYTES: usize = K * 320;
/// INDCPA_MSGBYTES is the ML-KEM message size.
const INDCPA_MSGBYTES: usize = SYMBYTES;
/// ENCAPSKEYBYTES is the encapsulation key size.
pub(crate) const ENCAPSKEYBYTES: usize = POLYVECBYTES + SYMBYTES;
/// CIPHERTEXTBYTES is the ciphertext size.
pub(crate) const CIPHERTEXTBYTES: usize = POLYVECCOMPRESSEDBYTES + POLYCOMPRESSEDBYTES;
/// DECAPSKEYBYTES is the expanded decapsulation key size.
const DECAPSKEYBYTES: usize = POLYVECBYTES + ENCAPSKEYBYTES + 2 * SYMBYTES;
/// DECAPSKEY_SEED_SIZE is the (d, z) seed size.
pub(crate) const DECAPSKEY_SEED_SIZE: usize = 2 * SYMBYTES;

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

/// Poly is a polynomial in R_q.
#[derive(Clone, Copy)]
struct Poly {
    coeffs: [i16; N],
}

impl Default for Poly {
    fn default() -> Poly {
        return Poly { coeffs: [0i16; N] };
    }
}

/// Polyvec is a K-element polynomial vector.
#[derive(Clone, Copy)]
struct Polyvec {
    vec: [Poly; K],
}

impl Default for Polyvec {
    fn default() -> Polyvec {
        return Polyvec {
            vec: [Poly::default(); K],
        };
    }
}

/// Encapsulation_Key is a validated ML-KEM-768 encapsulation key.
#[derive(Clone)]
pub(crate) struct Encapsulation_Key {
    pv: Polyvec,
    p: [u8; SYMBYTES],
    raw: [u8; ENCAPSKEYBYTES],
    h: [u8; SYMBYTES],
}

impl Default for Encapsulation_Key {
    fn default() -> Encapsulation_Key {
        return Encapsulation_Key {
            pv: Polyvec::default(),
            p: [0u8; SYMBYTES],
            raw: [0u8; ENCAPSKEYBYTES],
            h: [0u8; SYMBYTES],
        };
    }
}

/// Decapsulation_Key is an ML-KEM-768 decapsulation key.
#[derive(Clone)]
pub(crate) struct Decapsulation_Key {
    pv: Polyvec,
    ek: Encapsulation_Key,
    seed: [u8; DECAPSKEY_SEED_SIZE],
    initialized: bool,
}

impl Default for Decapsulation_Key {
    fn default() -> Decapsulation_Key {
        return Decapsulation_Key {
            pv: Polyvec::default(),
            ek: Encapsulation_Key::default(),
            seed: [0u8; DECAPSKEY_SEED_SIZE],
            initialized: false,
        };
    }
}

fn montgomery_reduce(a: i32) -> i16 {
    const QINV: i16 = -3327;
    let t = (a as i16).wrapping_mul(QINV);
    return ((a - (t as i32) * Q) >> 16) as i16;
}

fn barrett_reduce(a: i16) -> i16 {
    let v: i32 = ((1i32 << 26) + Q / 2) / Q;
    let t = ((v * (a as i32) + (1i32 << 25)) >> 26) as i16;
    let t = t.wrapping_mul(Q as i16);
    return a.wrapping_sub(t);
}

fn fqmul(a: i16, b: i16) -> i16 {
    return montgomery_reduce((a as i32) * (b as i32));
}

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
                let rj = r[j];
                r[j + l] = rj.wrapping_sub(t);
                r[j] = rj.wrapping_add(t);
                j += 1;
            }
            start += 2 * l;
        }
        l >>= 1;
    }
    return;
}

fn invntt(r: &mut [i16; N]) {
    const F: i16 = 1441;
    let mut k = 127usize;
    let mut l = 2usize;
    while l <= 128 {
        let mut start = 0usize;
        while start < N {
            let zeta = ZETAS[k];
            k -= 1;
            let mut j = start;
            while j < start + l {
                let t = r[j];
                let rjl = r[j + l];
                r[j] = barrett_reduce(t.wrapping_add(rjl));
                r[j + l] = rjl.wrapping_sub(t);
                r[j + l] = fqmul(zeta, r[j + l]);
                j += 1;
            }
            start += 2 * l;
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

fn base_case_multiply(a0: i16, a1: i16, b0: i16, b1: i16, zeta: i16) -> (i16, i16) {
    let mut r0 = fqmul(a1, b1);
    r0 = fqmul(r0, zeta);
    r0 = r0.wrapping_add(fqmul(a0, b0));
    let r1 = fqmul(a0, b1).wrapping_add(fqmul(a1, b0));
    return (r0, r1);
}

fn cbd2(buf: &[u8; 128]) -> Poly {
    let mut r = Poly::default();
    let mut i = 0usize;
    while i < N / 8 {
        let off = 4 * i;
        let t = (buf[off] as u32)
            | ((buf[off + 1] as u32) << 8)
            | ((buf[off + 2] as u32) << 16)
            | ((buf[off + 3] as u32) << 24);
        let mut d = t & 0x5555_5555;
        d += (t >> 1) & 0x5555_5555;
        let mut j = 0usize;
        while j < 8 {
            let a = ((d >> (4 * j)) & 0x3) as i16;
            let b = ((d >> (4 * j + 2)) & 0x3) as i16;
            r.coeffs[8 * i + j] = a.wrapping_sub(b);
            j += 1;
        }
        i += 1;
    }
    return r;
}

fn prf(out: &mut [u8], key: &[u8], iv: u8) {
    let mut ctx = shakemod::Context::default();
    shakemod::init_256(&mut ctx);
    shakemod::write(&mut ctx, key);
    let b = [iv];
    shakemod::write(&mut ctx, &b);
    shakemod::read(&mut ctx, out);
    shakemod::reset(&mut ctx);
    return;
}

fn rkprf(out: &mut [u8], key: &[u8], input: &[u8]) {
    let mut ctx = shakemod::Context::default();
    shakemod::init_256(&mut ctx);
    shakemod::write(&mut ctx, key);
    shakemod::write(&mut ctx, input);
    shakemod::read(&mut ctx, out);
    shakemod::reset(&mut ctx);
    return;
}

fn xof_absorb(ctx: &mut shakemod::Context, seed: &[u8], x: u8, y: u8) {
    shakemod::init_128(ctx);
    let mut extseed = [0u8; SYMBYTES + 2];
    let mut i = 0usize;
    while i < SYMBYTES {
        extseed[i] = seed[i];
        i += 1;
    }
    extseed[SYMBYTES] = x;
    extseed[SYMBYTES + 1] = y;
    shakemod::write(ctx, &extseed);
    return;
}

fn hash_h_one(dst: &mut [u8], src: &[u8]) {
    let mut ctx = sha3mod::Context::default();
    sha3mod::init_256(&mut ctx);
    sha3mod::update(&mut ctx, src);
    sha3mod::r#final(&mut ctx, dst);
    return;
}

fn hash_g_two(dst: &mut [u8], a: &[u8], b: &[u8]) {
    let mut ctx = sha3mod::Context::default();
    sha3mod::init_512(&mut ctx);
    sha3mod::update(&mut ctx, a);
    sha3mod::update(&mut ctx, b);
    sha3mod::r#final(&mut ctx, dst);
    return;
}

fn poly_compress(r: &mut [u8], a: &Poly) {
    let mut i = 0usize;
    while i < N / 8 {
        let mut t = [0u8; 8];
        let mut j = 0usize;
        while j < 8 {
            let mut u = a.coeffs[8 * i + j];
            u = u.wrapping_add((u >> 15) & (Q as i16));
            let mut d0 = (u as u32) << 4;
            d0 += 1665;
            d0 = d0.wrapping_mul(80635);
            d0 >>= 28;
            t[j] = (d0 & 0xf) as u8;
            j += 1;
        }
        r[4 * i] = t[0] | (t[1] << 4);
        r[4 * i + 1] = t[2] | (t[3] << 4);
        r[4 * i + 2] = t[4] | (t[5] << 4);
        r[4 * i + 3] = t[6] | (t[7] << 4);
        i += 1;
    }
    return;
}

fn poly_decompress(r: &mut Poly, a: &[u8]) {
    let mut i = 0usize;
    while i < N / 2 {
        let byte = a[i];
        let lo = (byte & 15) as u32;
        let hi = (byte >> 4) as u32;
        r.coeffs[2 * i] = ((lo * (Q as u32) + 8) >> 4) as i16;
        r.coeffs[2 * i + 1] = ((hi * (Q as u32) + 8) >> 4) as i16;
        i += 1;
    }
    return;
}

fn poly_tobytes(r: &mut [u8], a: &Poly) {
    let mut i = 0usize;
    while i < N / 2 {
        let mut t0 = a.coeffs[2 * i];
        let mut t1 = a.coeffs[2 * i + 1];
        t0 = t0.wrapping_add((t0 >> 15) & (Q as i16));
        t1 = t1.wrapping_add((t1 >> 15) & (Q as i16));
        let u0 = t0 as u16;
        let u1 = t1 as u16;
        r[3 * i] = (u0 >> 0) as u8;
        r[3 * i + 1] = ((u0 >> 8) | (u1 << 4)) as u8;
        r[3 * i + 2] = (u1 >> 4) as u8;
        i += 1;
    }
    return;
}

fn poly_frombytes(r: &mut Poly, a: &[u8]) -> bool {
    let mut ok = true;
    let mut i = 0usize;
    while i < N / 2 {
        let b0 = a[3 * i] as u16;
        let b1 = a[3 * i + 1] as u16;
        let b2 = a[3 * i + 2] as u16;
        let c0 = ((b0 >> 0) | (b1 << 8)) & 0xFFF;
        let c1 = ((b1 >> 4) | (b2 << 4)) & 0xFFF;
        r.coeffs[2 * i] = c0 as i16;
        r.coeffs[2 * i + 1] = c1 as i16;
        ok &= (c0 as i32) < Q && (c1 as i32) < Q;
        i += 1;
    }
    return ok;
}

fn poly_frommsg(r: &mut Poly, msg: &[u8]) {
    let mut i = 0usize;
    while i < N / 8 {
        let mut j = 0usize;
        while j < 8 {
            let bit = (msg[i] >> j) & 1;
            if bit != 0 {
                r.coeffs[8 * i + j] = ((Q + 1) / 2) as i16;
            } else {
                r.coeffs[8 * i + j] = 0;
            }
            j += 1;
        }
        i += 1;
    }
    return;
}

fn poly_tomsg(msg: &mut [u8], a: &Poly) {
    let mut i = 0usize;
    while i < N / 8 {
        msg[i] = 0;
        let mut j = 0usize;
        while j < 8 {
            let mut t = a.coeffs[8 * i + j] as u32;
            t = t.wrapping_shl(1);
            t = t.wrapping_add(1665);
            t = t.wrapping_mul(80635);
            t >>= 28;
            t &= 1;
            msg[i] |= (t << j) as u8;
            j += 1;
        }
        i += 1;
    }
    return;
}

fn poly_getnoise_eta(r: &mut Poly, seed: &[u8], iv: u8) {
    let mut buf = [0u8; 128];
    prf(&mut buf, seed, iv);
    *r = cbd2(&buf);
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
        r.coeffs[j] = p0.0;
        r.coeffs[j + 1] = p0.1;
        let p1 = base_case_multiply(
            a.coeffs[j + 2],
            a.coeffs[j + 3],
            b.coeffs[j + 2],
            b.coeffs[j + 3],
            -ZETAS[64 + i],
        );
        r.coeffs[j + 2] = p1.0;
        r.coeffs[j + 3] = p1.1;
        i += 1;
    }
    return;
}

fn poly_tomont(r: &mut Poly) {
    let f = ((1u64 << 32) % (Q as u64)) as i16;
    let mut i = 0usize;
    while i < N {
        r.coeffs[i] = montgomery_reduce((r.coeffs[i] as i32) * (f as i32));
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

fn polyvec_compress(r: &mut [u8], a: &Polyvec) {
    let mut ri = 0usize;
    let mut i = 0usize;
    while i < K {
        let mut j = 0usize;
        while j < N / 4 {
            let mut t = [0u16; 4];
            let mut k = 0usize;
            while k < 4 {
                let mut v = a.vec[i].coeffs[4 * j + k];
                v = v.wrapping_add((v >> 15) & (Q as i16));
                let mut d0 = v as u64;
                d0 <<= 10;
                d0 += 1665;
                d0 *= 1_290_167;
                d0 >>= 32;
                t[k] = (d0 & 0x3ff) as u16;
                k += 1;
            }
            r[ri] = (t[0] >> 0) as u8;
            r[ri + 1] = ((t[0] >> 8) | (t[1] << 2)) as u8;
            r[ri + 2] = ((t[1] >> 6) | (t[2] << 4)) as u8;
            r[ri + 3] = ((t[2] >> 4) | (t[3] << 6)) as u8;
            r[ri + 4] = (t[3] >> 2) as u8;
            ri += 5;
            j += 1;
        }
        i += 1;
    }
    return;
}

fn polyvec_decompress(r: &mut Polyvec, a: &[u8]) {
    let mut ai = 0usize;
    let mut i = 0usize;
    while i < K {
        let mut j = 0usize;
        while j < N / 4 {
            let mut t = [0u16; 4];
            t[0] = (a[ai] as u16) | ((a[ai + 1] as u16) << 8);
            t[1] = ((a[ai + 1] as u16) >> 2) | ((a[ai + 2] as u16) << 6);
            t[2] = ((a[ai + 2] as u16) >> 4) | ((a[ai + 3] as u16) << 4);
            t[3] = ((a[ai + 3] as u16) >> 6) | ((a[ai + 4] as u16) << 2);
            ai += 5;
            let mut k = 0usize;
            while k < 4 {
                let v = (t[k] & 0x3ff) as u32;
                r.vec[i].coeffs[4 * j + k] = ((v * (Q as u32) + 512) >> 10) as i16;
                k += 1;
            }
            j += 1;
        }
        i += 1;
    }
    return;
}

fn polyvec_tobytes(r: &mut [u8], a: &Polyvec) {
    let mut off = 0usize;
    let mut i = 0usize;
    while i < K {
        poly_tobytes(&mut r[off..off + POLYBYTES], &a.vec[i]);
        off += POLYBYTES;
        i += 1;
    }
    return;
}

fn polyvec_frombytes(r: &mut Polyvec, a: &[u8]) -> bool {
    let mut ok = true;
    let mut off = 0usize;
    let mut i = 0usize;
    while i < K {
        ok &= poly_frombytes(&mut r.vec[i], &a[off..off + POLYBYTES]);
        off += POLYBYTES;
        i += 1;
    }
    return ok;
}

fn polyvec_ntt(r: &mut Polyvec) {
    let mut i = 0usize;
    while i < K {
        poly_ntt(&mut r.vec[i]);
        i += 1;
    }
    return;
}

fn polyvec_invntt_tomont(r: &mut Polyvec) {
    let mut i = 0usize;
    while i < K {
        poly_invntt_tomont(&mut r.vec[i]);
        i += 1;
    }
    return;
}

fn polyvec_basemul_acc_montgomery(r: &mut Poly, a: &Polyvec, b: &Polyvec) {
    let mut t = Poly::default();
    poly_basemul_montgomery(r, &a.vec[0], &b.vec[0]);
    let mut i = 1usize;
    while i < K {
        poly_basemul_montgomery(&mut t, &a.vec[i], &b.vec[i]);
        let curr = *r;
        poly_add(r, &curr, &t);
        i += 1;
    }
    poly_reduce(r);
    return;
}

fn polyvec_reduce(r: &mut Polyvec) {
    let mut i = 0usize;
    while i < K {
        poly_reduce(&mut r.vec[i]);
        i += 1;
    }
    return;
}

fn polyvec_add(r: &mut Polyvec, a: &Polyvec, b: &Polyvec) {
    let mut i = 0usize;
    while i < K {
        poly_add(&mut r.vec[i], &a.vec[i], &b.vec[i]);
        i += 1;
    }
    return;
}

fn pack_pk(r: &mut [u8], pk: &Polyvec, seed: &[u8]) {
    polyvec_tobytes(&mut r[..POLYVECBYTES], pk);
    let mut i = 0usize;
    while i < SYMBYTES {
        r[POLYVECBYTES + i] = seed[i];
        i += 1;
    }
    return;
}

fn unpack_pk(pk: &mut Polyvec, seed: &mut [u8], packed: &[u8]) -> bool {
    if packed.len() != ENCAPSKEYBYTES {
        return false;
    }
    let ok = polyvec_frombytes(pk, &packed[..POLYVECBYTES]);
    let mut i = 0usize;
    while i < SYMBYTES {
        seed[i] = packed[POLYVECBYTES + i];
        i += 1;
    }
    return ok;
}

fn pack_ciphertext(r: &mut [u8], b: &Polyvec, v: &Poly) {
    polyvec_compress(&mut r[..POLYVECCOMPRESSEDBYTES], b);
    poly_compress(&mut r[POLYVECCOMPRESSEDBYTES..], v);
    return;
}

fn unpack_ciphertext(b: &mut Polyvec, v: &mut Poly, c: &[u8]) -> bool {
    if c.len() != CIPHERTEXTBYTES {
        return false;
    }
    polyvec_decompress(b, &c[..POLYVECCOMPRESSEDBYTES]);
    poly_decompress(v, &c[POLYVECCOMPRESSEDBYTES..]);
    return true;
}

fn rej_uniform(r: &mut [i16], buf: &[u8]) -> usize {
    let mut ctr = 0usize;
    let mut pos = 0usize;
    while ctr < r.len() && pos + 3 <= buf.len() {
        let val0 = ((buf[pos] as u16) | ((buf[pos + 1] as u16) << 8)) & 0xFFF;
        let val1 = (((buf[pos + 1] as u16) >> 4) | ((buf[pos + 2] as u16) << 4)) & 0xFFF;
        pos += 3;
        if (val0 as i32) < Q {
            r[ctr] = val0 as i16;
            ctr += 1;
        }
        if ctr < r.len() && (val1 as i32) < Q {
            r[ctr] = val1 as i16;
            ctr += 1;
        }
    }
    return ctr;
}

fn gen_matrix(a: &mut [Polyvec; K], seed: &[u8], transposed: bool) {
    const XOF_BLOCKBYTES: usize = 168;
    const NBLOCKS: usize = 3;
    let mut buf = [0u8; NBLOCKS * XOF_BLOCKBYTES];
    let mut ctx = shakemod::Context::default();
    let mut i = 0usize;
    while i < K {
        let mut j = 0usize;
        while j < K {
            if transposed {
                xof_absorb(&mut ctx, seed, i as u8, j as u8);
            } else {
                xof_absorb(&mut ctx, seed, j as u8, i as u8);
            }
            shakemod::read(&mut ctx, &mut buf);
            let mut ctr = rej_uniform(&mut a[i].vec[j].coeffs, &buf);
            while ctr < N {
                let mut b = [0u8; XOF_BLOCKBYTES];
                shakemod::read(&mut ctx, &mut b);
                ctr += rej_uniform(&mut a[i].vec[j].coeffs[ctr..], &b);
            }
            shakemod::reset(&mut ctx);
            j += 1;
        }
        i += 1;
    }
    return;
}

fn k_pke_keygen(ek: &mut Encapsulation_Key, dk: &mut Polyvec, d: &[u8]) -> bool {
    if d.len() != SYMBYTES {
        return false;
    }
    let mut buf = [0u8; 2 * SYMBYTES];
    let mut i = 0usize;
    while i < SYMBYTES {
        buf[i] = d[i];
        i += 1;
    }
    buf[SYMBYTES] = K as u8;
    let mut g = [0u8; 64];
    hash_g_two(&mut g, &buf, &[]);
    let p = &g[..SYMBYTES];
    let sigma = &g[SYMBYTES..];
    let mut a = [Polyvec::default(); K];
    let mut pbuf = [0u8; SYMBYTES];
    let mut si = 0usize;
    while si < SYMBYTES {
        pbuf[si] = p[si];
        si += 1;
    }
    gen_matrix(&mut a, &pbuf, false);
    let mut e = Polyvec::default();
    let mut n = 0u8;
    i = 0;
    while i < K {
        poly_getnoise_eta(&mut dk.vec[i], sigma, n);
        n += 1;
        i += 1;
    }
    i = 0;
    while i < K {
        poly_getnoise_eta(&mut e.vec[i], sigma, n);
        n += 1;
        i += 1;
    }
    polyvec_ntt(dk);
    polyvec_ntt(&mut e);
    i = 0;
    while i < K {
        let mut tmp = Poly::default();
        polyvec_basemul_acc_montgomery(&mut tmp, &a[i], dk);
        poly_tomont(&mut tmp);
        ek.pv.vec[i] = tmp;
        i += 1;
    }
    let ek_old = ek.pv;
    polyvec_add(&mut ek.pv, &ek_old, &e);
    polyvec_reduce(&mut ek.pv);
    ek.p = pbuf;
    return true;
}

fn k_pke_encrypt(ciphertext: &mut [u8], ek: &Encapsulation_Key, m: &[u8], r: &[u8]) -> bool {
    if m.len() != INDCPA_MSGBYTES || r.len() != SYMBYTES {
        return false;
    }
    let mut at = [Polyvec::default(); K];
    gen_matrix(&mut at, &ek.p, true);
    let mut sp = Polyvec::default();
    let mut ep = Polyvec::default();
    let mut b = Polyvec::default();
    let mut kay = Poly::default();
    let mut epp = Poly::default();
    let mut v = Poly::default();
    let mut n = 0u8;
    let mut i = 0usize;
    while i < K {
        poly_getnoise_eta(&mut sp.vec[i], r, n);
        n += 1;
        i += 1;
    }
    i = 0;
    while i < K {
        poly_getnoise_eta(&mut ep.vec[i], r, n);
        n += 1;
        i += 1;
    }
    poly_getnoise_eta(&mut epp, r, n);
    let mut mm = [0u8; SYMBYTES];
    let mut mi = 0usize;
    while mi < SYMBYTES {
        mm[mi] = m[mi];
        mi += 1;
    }
    poly_frommsg(&mut kay, &mm);
    polyvec_ntt(&mut sp);
    i = 0;
    while i < K {
        polyvec_basemul_acc_montgomery(&mut b.vec[i], &at[i], &sp);
        i += 1;
    }
    polyvec_basemul_acc_montgomery(&mut v, &ek.pv, &sp);
    polyvec_invntt_tomont(&mut b);
    poly_invntt_tomont(&mut v);
    let b_old = b;
    polyvec_add(&mut b, &b_old, &ep);
    let v_old = v;
    poly_add(&mut v, &v_old, &epp);
    let v_old2 = v;
    poly_add(&mut v, &v_old2, &kay);
    polyvec_reduce(&mut b);
    poly_reduce(&mut v);
    pack_ciphertext(ciphertext, &b, &v);
    return true;
}

fn k_pke_decrypt(plaintext: &mut [u8], dk: &Polyvec, c: &[u8]) -> bool {
    if plaintext.len() != INDCPA_MSGBYTES {
        return false;
    }
    let mut b = Polyvec::default();
    let mut v = Poly::default();
    if !unpack_ciphertext(&mut b, &mut v, c) {
        return false;
    }
    let mut mp = Poly::default();
    polyvec_ntt(&mut b);
    polyvec_basemul_acc_montgomery(&mut mp, dk, &b);
    poly_invntt_tomont(&mut mp);
    let mp_old = mp;
    poly_sub(&mut mp, &v, &mp_old);
    poly_reduce(&mut mp);
    poly_tomsg(plaintext, &mp);
    return true;
}

/// decapsulation_key_generate generates a fresh ML-KEM-768 key pair from 64 random seed bytes.
pub(crate) fn decapsulation_key_generate(dk: &mut Decapsulation_Key) -> bool {
    let mut seed = [0u8; DECAPSKEY_SEED_SIZE];
    if !crate::crypto_rand::rand_bytes(&mut seed) {
        return false;
    }
    return decapsulation_key_set_bytes(dk, &seed);
}

/// decapsulation_key_set_bytes initializes a key from a 64-byte (d, z) seed.
pub(crate) fn decapsulation_key_set_bytes(dk: &mut Decapsulation_Key, seed: &[u8]) -> bool {
    if seed.len() != DECAPSKEY_SEED_SIZE {
        return false;
    }
    let mut d = [0u8; SYMBYTES];
    let mut i = 0usize;
    while i < SYMBYTES {
        d[i] = seed[i];
        i += 1;
    }
    let mut pv = Polyvec::default();
    let mut ek = Encapsulation_Key::default();
    if !k_pke_keygen(&mut ek, &mut pv, &d) {
        return false;
    }
    pack_pk(&mut ek.raw, &ek.pv, &ek.p);
    hash_h_one(&mut ek.h, &ek.raw);
    dk.pv = pv;
    dk.ek = ek;
    i = 0;
    while i < DECAPSKEY_SEED_SIZE {
        dk.seed[i] = seed[i];
        i += 1;
    }
    dk.initialized = true;
    return true;
}

/// decapsulation_key_encaps_bytes writes the encapsulation key bytes.
pub(crate) fn decapsulation_key_encaps_bytes(dk: &Decapsulation_Key, dst: &mut [u8]) -> bool {
    if !dk.initialized || dst.len() != ENCAPSKEYBYTES {
        return false;
    }
    let mut i = 0usize;
    while i < ENCAPSKEYBYTES {
        dst[i] = dk.ek.raw[i];
        i += 1;
    }
    return true;
}

/// encapsulation_key_set_bytes validates and decodes an encapsulation key.
pub(crate) fn encapsulation_key_set_bytes(ek: &mut Encapsulation_Key, b: &[u8]) -> bool {
    if b.len() != ENCAPSKEYBYTES {
        return false;
    }
    let mut pv = Polyvec::default();
    let mut seed = [0u8; SYMBYTES];
    if !unpack_pk(&mut pv, &mut seed, b) {
        return false;
    }
    let mut raw = [0u8; ENCAPSKEYBYTES];
    let mut i = 0usize;
    while i < ENCAPSKEYBYTES {
        raw[i] = b[i];
        i += 1;
    }
    let mut h = [0u8; SYMBYTES];
    hash_h_one(&mut h, &raw);
    ek.pv = pv;
    ek.p = seed;
    ek.raw = raw;
    ek.h = h;
    return true;
}

/// encaps_ek_raw_bytes provides an ML-KEM-768 shared secret and ciphertext using the supplied 32-byte randomness.
pub(crate) fn encaps_internal(
    ek: &Encapsulation_Key,
    shared_secret: &mut [u8],
    ciphertext: &mut [u8],
    m: &[u8],
) -> bool {
    if shared_secret.len() != SYMBYTES || ciphertext.len() != CIPHERTEXT_BYTES {
        return false;
    }
    if m.len() != SYMBYTES {
        return false;
    }
    let mut buf = [0u8; 64];
    hash_g_two(&mut buf, m, &ek.h);
    let mut i = 0usize;
    while i < SYMBYTES {
        shared_secret[i] = buf[i];
        i += 1;
    }
    return k_pke_encrypt(ciphertext, ek, m, &buf[SYMBYTES..]);
}

/// encaps_raw_ek_bytes validates the raw encapsulation key, generates 32 random bytes m, and encapsulates.
pub(crate) fn encaps_raw_ek_bytes(
    raw_ek: &[u8],
    shared_secret: &mut [u8],
    ciphertext: &mut [u8],
) -> bool {
    let mut ek = Encapsulation_Key::default();
    if !encapsulation_key_set_bytes(&mut ek, raw_ek) {
        return false;
    }
    let mut m = [0u8; SYMBYTES];
    if !crate::crypto_rand::rand_bytes(&mut m) {
        return false;
    }
    return encaps_internal(&ek, shared_secret, ciphertext, &m);
}

/// decaps decapsulates an ML-KEM-768 ciphertext.
pub(crate) fn decaps(dk: &Decapsulation_Key, ciphertext: &[u8], shared_secret: &mut [u8]) -> bool {
    if !dk.initialized || shared_secret.len() != SYMBYTES {
        return false;
    }
    if ciphertext.len() != CIPHERTEXT_BYTES {
        return false;
    }
    let mut m = [0u8; SYMBYTES];
    if !k_pke_decrypt(&mut m, &dk.pv, ciphertext) {
        return false;
    }
    let mut buf = [0u8; 64];
    hash_g_two(&mut buf, &m, &dk.ek.h);
    rkprf(shared_secret, &dk.seed[SYMBYTES..], ciphertext);
    let mut ct2 = [0u8; CIPHERTEXT_BYTES];
    let _ = k_pke_encrypt(&mut ct2, &dk.ek, &m, &buf[SYMBYTES..]);
    let mut eq = 0u8;
    let mut i = 0usize;
    while i < CIPHERTEXT_BYTES {
        eq |= ciphertext[i] ^ ct2[i];
        i += 1;
    }
    if eq == 0 {
        i = 0;
        while i < SYMBYTES {
            shared_secret[i] = buf[i];
            i += 1;
        }
    }
    return true;
}

/// clear_decapsulation_key clears an initialized key.
pub(crate) fn clear_decapsulation_key(dk: &mut Decapsulation_Key) {
    *dk = Decapsulation_Key::default();
    return;
}

///
pub(crate) fn decapsulation_key_clear(dk: &mut Decapsulation_Key) {
    clear_decapsulation_key(dk);
    return;
}

const CIPHERTEXT_BYTES: usize = CIPHERTEXTBYTES;
const _: () = assert!(DECAPSKEYBYTES == 2400);
