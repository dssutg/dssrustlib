// This implementation is derived from the PQ-CRYSTALS reference implementation <https://github.com/pq-crystals/dilithium>, primarily for licensing reasons.

use crate::crypto;
use crate::shake;

pub(crate) const CRHBYTES: usize = 64;
pub(crate) const TRBYTES: usize = 64;
pub(crate) const N: usize = 256;
pub(crate) const Q: i32 = 8380417;
const D: i32 = 13;
const K_MAX: usize = 8;
const L_MAX: usize = 7;

const POLYZ_PACKEDBYTES_MAX: usize = 640;
const POLYT1_PACKEDBYTES: usize = 320;
const POLYT0_PACKEDBYTES: usize = 416;
const POLYVECT1_PACKEDBYTES_MAX: usize = K_MAX * POLYT1_PACKEDBYTES;
const POLYW1_PACKEDBYTES_MAX: usize = 192;
const CTILDBYTES_MAX: usize = 64;

pub(crate) const SEEDBYTES: usize = 32;
pub(crate) const RNDBYTES: usize = 32;
pub(crate) const CTXBYTES_MAX: usize = 255;

const STREAM128_BLOCKBYTES: usize = crate::_sha3::RATE_128;
const STREAM256_BLOCKBYTES: usize = crate::_sha3::RATE_256;

fn polyeta_packedbytes(params: &Params) -> usize {
    if params.eta == 2 {
        return 96;
    }
    if params.eta == 4 {
        return 128;
    }
    panic!("crypto/mldsa: invalid eta");
}

fn polyz_packedbytes(params: &Params) -> usize {
    if params.gamma1 == (1 << 17) {
        return 576;
    }
    if params.gamma1 == (1 << 19) {
        return 640;
    }
    panic!("crypto/mldsa: invalid gamma1");
}

fn polyw1_packedbytes(params: &Params) -> usize {
    if params.gamma2 == (Q - 1) / 88 {
        return 192;
    }
    if params.gamma2 == (Q - 1) / 32 {
        return 128;
    }
    panic!("crypto/mldsa: invalid gamma2");
}

fn polyvech_packedbytes(params: &Params) -> usize {
    return params.omega + params.k;
}

/// Params describes one ML-DSA parameter set.
#[derive(Clone, Copy)]
pub(crate) struct Params {
    pub(crate) k: usize,
    pub(crate) l: usize,
    pub(crate) eta: i32,
    pub(crate) tau: usize,
    pub(crate) beta: i32,
    pub(crate) gamma1: i32,
    pub(crate) gamma2: i32,
    pub(crate) omega: usize,
    pub(crate) ctild_bytes: usize,
}

pub(crate) static PARAMS_44: Params = Params {
    k: 4,
    l: 4,
    eta: 2,
    tau: 39,
    beta: 78,
    gamma1: 1 << 17,
    gamma2: (Q - 1) / 88,
    omega: 80,
    ctild_bytes: 32,
};

pub(crate) static PARAMS_65: Params = Params {
    k: 6,
    l: 5,
    eta: 4,
    tau: 49,
    beta: 196,
    gamma1: 1 << 19,
    gamma2: (Q - 1) / 32,
    omega: 55,
    ctild_bytes: 48,
};

pub(crate) static PARAMS_87: Params = Params {
    k: 8,
    l: 7,
    eta: 2,
    tau: 60,
    beta: 120,
    gamma1: 1 << 19,
    gamma2: (Q - 1) / 32,
    omega: 75,
    ctild_bytes: 64,
};

fn valid_params(params: Option<&'static Params>) -> Option<&'static Params> {
    match params {
        None => {
            return None;
        }
        Some(p) => {
            if std::ptr::eq(p, &PARAMS_44)
                || std::ptr::eq(p, &PARAMS_65)
                || std::ptr::eq(p, &PARAMS_87)
            {
                return Some(p);
            }
            return None;
        }
    }
}

pub(crate) fn params_equal(a: Option<&'static Params>, b: Option<&'static Params>) -> bool {
    match a {
        None => match b {
            None => {
                return true;
            }
            Some(_) => {
                return false;
            }
        },
        Some(pa) => match b {
            None => {
                return false;
            }
            Some(pb) => {
                return std::ptr::eq(pa, pb);
            }
        },
    }
}

// Montgomery reduction: returns a * R^-1 mod q where R = 2^32.
fn montgomery_reduce(a: i64) -> i32 {
    const QINV: i32 = 58728449; // q^(-1) mod 2^32

    let t: i32 = (a as i32).wrapping_mul(QINV);
    let r: i64 = (a - (t as i64) * (Q as i64)) >> 32;
    return r as i32;
}

// reduce32 returns a mod q in the range (-6283009, 6283008].
fn reduce32(a: i32) -> i32 {
    let t = (a.wrapping_add(1 << 22)) >> 23;
    return a.wrapping_sub(t.wrapping_mul(Q));
}

// caddq adds q if a is negative.
fn caddq(a: i32) -> i32 {
    let mut a = a;
    a = a.wrapping_add((a >> 31) & Q);
    return a;
}

// power2round splits a into a0 and a1 = round(a / 2^D) with a0 in (-(2^(D-1)), 2^(D-1)].
fn power2round(a: i32) -> (i32, i32) {
    let a1 = (a.wrapping_add((1 << (D - 1)) - 1)) >> D;
    let a0 = a.wrapping_sub(a1 << D);
    return (a0, a1);
}

// decompose splits a into high bits a1 and low bits a0 modulo 2*gamma2.
fn decompose(a: i32, gamma2: i32) -> (i32, i32) {
    let mut a1 = (a.wrapping_add(127)) >> 7;
    if gamma2 == (Q - 1) / 32 {
        a1 = (a1.wrapping_mul(1025).wrapping_add(1 << 21)) >> 22;
        a1 &= 15;
    } else if gamma2 == (Q - 1) / 88 {
        a1 = (a1.wrapping_mul(11275).wrapping_add(1 << 23)) >> 24;
        a1 ^= ((43 - a1) >> 31) & a1;
    } else {
        panic!("crypto/mldsa: invalid gamma2");
    }

    let mut a0 = a.wrapping_sub(a1.wrapping_mul(2).wrapping_mul(gamma2));
    a0 = a0.wrapping_sub((((Q - 1) / 2 - a0) >> 31) & Q);
    return (a0, a1);
}

// make_hint returns one if the low bits of a need a hint adjustment.
fn make_hint(a0: i32, a1: i32, gamma2: i32) -> u32 {
    if a0 > gamma2 || a0 < -gamma2 || (a0 == -gamma2 && a1 != 0) {
        return 1;
    }
    return 0;
}

// use_hint reconstructs high bits from a and a hint bit.
fn use_hint(a: i32, hint: u32, gamma2: i32) -> i32 {
    let d = decompose(a, gamma2);
    let a0 = d.0;
    let a1 = d.1;
    if hint == 0 {
        return a1;
    }

    if gamma2 == (Q - 1) / 32 {
        if a0 > 0 {
            return (a1 + 1) & 15;
        } else {
            return (a1 - 1) & 15;
        }
    }
    if gamma2 == (Q - 1) / 88 {
        if a0 > 0 {
            if a1 == 43 {
                return 0;
            }
            return a1 + 1;
        } else {
            if a1 == 0 {
                return 43;
            }
            return a1 - 1;
        }
    }
    panic!("crypto/mldsa: invalid gamma2");
}

const ZETAS: [i32; N] = [
    0, 25847, -2608894, -518909, 237124, -777960, -876248, 466468, 1826347, 2353451, -359251,
    -2091905, 3119733, -2884855, 3111497, 2680103, 2725464, 1024112, -1079900, 3585928, -549488,
    -1119584, 2619752, -2108549, -2118186, -3859737, -1399561, -3277672, 1757237, -19422, 4010497,
    280005, 2706023, 95776, 3077325, 3530437, -1661693, -3592148, -2537516, 3915439, -3861115,
    -3043716, 3574422, -2867647, 3539968, -300467, 2348700, -539299, -1699267, -1643818, 3505694,
    -3821735, 3507263, -2140649, -1600420, 3699596, 811944, 531354, 954230, 3881043, 3900724,
    -2556880, 2071892, -2797779, -3930395, -1528703, -3677745, -3041255, -1452451, 3475950,
    2176455, -1585221, -1257611, 1939314, -4083598, -1000202, -3190144, -3157330, -3632928, 126922,
    3412210, -983419, 2147896, 2715295, -2967645, -3693493, -411027, -2477047, -671102, -1228525,
    -22981, -1308169, -381987, 1349076, 1852771, -1430430, -3343383, 264944, 508951, 3097992,
    44288, -1100098, 904516, 3958618, -3724342, -8578, 1653064, -3249728, 2389356, -210977, 759969,
    -1316856, 189548, -3553272, 3159746, -1851402, -2409325, -177440, 1315589, 1341330, 1285669,
    -1584928, -812732, -1439742, -3019102, -3881060, -3628969, 3839961, 2091667, 3407706, 2316500,
    3817976, -3342478, 2244091, -2446433, -3562462, 266997, 2434439, -1235728, 3513181, -3520352,
    -3759364, -1197226, -3193378, 900702, 1859098, 909542, 819034, 495491, -1613174, -43260,
    -522500, -655327, -3122442, 2031748, 3207046, -3556995, -525098, -768622, -3595838, 342297,
    286988, -2437823, 4108315, 3437287, -3342277, 1735879, 203044, 2842341, 2691481, -2590150,
    1265009, 4055324, 1247620, 2486353, 1595974, -3767016, 1250494, 2635921, -3548272, -2994039,
    1869119, 1903435, -1050970, -1333058, 1237275, -3318210, -1430225, -451100, 1312455, 3306115,
    -1962642, -1279661, 1917081, -2546312, -1374803, 1500165, 777191, 2235880, 3406031, -542412,
    -2831860, -1671176, -1846953, -2584293, -3724270, 594136, -3776993, -2013608, 2432395, 2454455,
    -164721, 1957272, 3369112, 185531, -1207385, -3183426, 162844, 1616392, 3014001, 810149,
    1652634, -3694233, -1799107, -3038916, 3523897, 3866901, 269760, 2213111, -975884, 1717735,
    472078, -426683, 1723600, -1803090, 1910376, -1667432, -1104333, -260646, -3833893, -2939036,
    -2235985, -420899, -2286327, 183443, -976891, 1612842, -3545687, -554416, 3919660, -48306,
    -1362209, 3937738, 1400424, -846154, 1976782,
];

// ntt computes the forward NTT of a in Montgomery form.
fn ntt(a: &mut [i32; N]) {
    let mut k = 1usize;
    let mut l = 128usize;
    while l > 0 {
        let mut start = 0usize;
        while start < N {
            let zeta = ZETAS[k];
            k += 1;
            let mut j = start;
            while j < start + l {
                let t = montgomery_reduce((zeta as i64) * (a[j + l] as i64));
                a[j + l] = a[j].wrapping_sub(t);
                a[j] = a[j].wrapping_add(t);
                j += 1;
            }
            start = j + l;
        }
        l >>= 1;
    }
    return;
}

// invntt_tomont computes the inverse NTT and multiplies by Montgomery factor.
fn invntt_tomont(a: &mut [i32; N]) {
    const F: i32 = 41978; // mont^2/256

    let mut k = 255usize;
    let mut l = 1usize;
    while l < N {
        let mut start = 0usize;
        while start < N {
            let zeta = -ZETAS[k];
            k -= 1;
            let mut j = start;
            while j < start + l {
                let t = a[j];
                a[j] = t.wrapping_add(a[j + l]);
                a[j + l] = t.wrapping_sub(a[j + l]);
                a[j + l] = montgomery_reduce((zeta as i64) * (a[j + l] as i64));
                j += 1;
            }
            start = j + l;
        }
        l <<= 1;
    }

    let mut i = 0usize;
    while i < N {
        a[i] = montgomery_reduce((F as i64) * (a[i] as i64));
        i += 1;
    }
    return;
}

// Poly is an element of R_q = Z_q[X]/(X^256 + 1).
#[derive(Clone, Copy)]
pub(crate) struct Poly {
    pub(crate) coeffs: [i32; N],
}

impl Default for Poly {
    fn default() -> Poly {
        return Poly { coeffs: [0i32; N] };
    }
}

// Polyvec_L is a vector of up to L_MAX polynomials.
#[derive(Clone, Copy)]
pub(crate) struct Polyvec_L {
    pub(crate) vec: [Poly; L_MAX],
}

impl Default for Polyvec_L {
    fn default() -> Polyvec_L {
        return Polyvec_L {
            vec: [Poly::default(); L_MAX],
        };
    }
}

// Polyvec_K is a vector of up to K_MAX polynomials.
#[derive(Clone, Copy)]
pub(crate) struct Polyvec_K {
    pub(crate) vec: [Poly; K_MAX],
}

impl Default for Polyvec_K {
    fn default() -> Polyvec_K {
        return Polyvec_K {
            vec: [Poly::default(); K_MAX],
        };
    }
}

fn polyvec_l_copy(dst: &mut Polyvec_L, src: &Polyvec_L, params: &Params) {
    let mut i = 0usize;
    while i < params.l {
        dst.vec[i] = src.vec[i];
        i += 1;
    }
    return;
}

fn polyvec_k_copy(dst: &mut Polyvec_K, src: &Polyvec_K, params: &Params) {
    let mut i = 0usize;
    while i < params.k {
        dst.vec[i] = src.vec[i];
        i += 1;
    }
    return;
}

fn polyvec_l_clear(v: &mut Polyvec_L) {
    *v = Polyvec_L::default();
    return;
}

fn polyvec_k_clear(v: &mut Polyvec_K) {
    *v = Polyvec_K::default();
    return;
}

fn polyvec_l_clear_all(v: &mut [Polyvec_L]) {
    let mut i = 0usize;
    while i < v.len() {
        v[i] = Polyvec_L::default();
        i += 1;
    }
    return;
}

fn polyvec_k_clear_all(v: &mut [Polyvec_K]) {
    let mut i = 0usize;
    while i < v.len() {
        v[i] = Polyvec_K::default();
        i += 1;
    }
    return;
}

fn polyvec_matrix_expand(mat: &mut [Polyvec_L], rho: &[u8], params: &Params) {
    let mut i = 0usize;
    while i < params.k {
        let mut j = 0usize;
        while j < params.l {
            let nonce = ((i << 8) + j) as u16;
            poly_uniform(&mut mat[i].vec[j], rho, nonce);
            j += 1;
        }
        i += 1;
    }
    return;
}

fn polyvec_matrix_pointwise_montgomery(
    t: &mut Polyvec_K,
    mat: &[Polyvec_L],
    v: &Polyvec_L,
    params: &Params,
) {
    let mut i = 0usize;
    while i < params.k {
        polyvec_l_pointwise_acc_montgomery(&mut t.vec[i], &mat[i], v, params);
        i += 1;
    }
    return;
}

fn polyvec_l_uniform_eta(v: &mut Polyvec_L, seed: &[u8], iv: u16, params: &Params) {
    let mut iv = iv;
    let mut i = 0usize;
    while i < params.l {
        poly_uniform_eta(&mut v.vec[i], seed, iv, params);
        iv = iv.wrapping_add(1);
        i += 1;
    }
    return;
}

fn polyvec_l_uniform_gamma1(v: &mut Polyvec_L, seed: &[u8], iv: u32, params: &Params) {
    let mut i = 0usize;
    while i < params.l {
        let nonce = (params.l as u32).wrapping_mul(iv).wrapping_add(i as u32) as u16;
        poly_uniform_gamma1(&mut v.vec[i], seed, nonce, params);
        i += 1;
    }
    return;
}

fn polyvec_l_reduce(v: &mut Polyvec_L, params: &Params) {
    let mut i = 0usize;
    while i < params.l {
        poly_reduce(&mut v.vec[i]);
        i += 1;
    }
    return;
}

fn polyvec_l_add_assign(w: &mut Polyvec_L, v: &Polyvec_L, params: &Params) {
    let mut i = 0usize;
    while i < params.l {
        poly_add_assign(&mut w.vec[i], &v.vec[i]);
        i += 1;
    }
    return;
}

fn polyvec_l_ntt(v: &mut Polyvec_L, params: &Params) {
    let mut i = 0usize;
    while i < params.l {
        poly_ntt(&mut v.vec[i]);
        i += 1;
    }
    return;
}

fn polyvec_l_invntt_tomont(v: &mut Polyvec_L, params: &Params) {
    let mut i = 0usize;
    while i < params.l {
        poly_invntt_tomont(&mut v.vec[i]);
        i += 1;
    }
    return;
}

fn polyvec_l_pointwise_poly_montgomery(
    r: &mut Polyvec_L,
    a: &Poly,
    v: &Polyvec_L,
    params: &Params,
) {
    let mut i = 0usize;
    while i < params.l {
        poly_pointwise_montgomery(&mut r.vec[i], a, &v.vec[i]);
        i += 1;
    }
    return;
}

fn polyvec_l_pointwise_acc_montgomery(w: &mut Poly, u: &Polyvec_L, v: &Polyvec_L, params: &Params) {
    let mut t = Poly::default();
    poly_pointwise_montgomery(w, &u.vec[0], &v.vec[0]);
    let mut i = 1usize;
    while i < params.l {
        poly_pointwise_montgomery(&mut t, &u.vec[i], &v.vec[i]);
        poly_add_assign(w, &t);
        i += 1;
    }
    return;
}

fn polyvec_l_chknorm(v: &Polyvec_L, bound: i32, params: &Params) -> bool {
    let mut i = 0usize;
    while i < params.l {
        if poly_chknorm(&v.vec[i], bound) {
            return true;
        }
        i += 1;
    }
    return false;
}

fn polyvec_k_uniform_eta(v: &mut Polyvec_K, seed: &[u8], iv: u16, params: &Params) {
    let mut iv = iv;
    let mut i = 0usize;
    while i < params.k {
        poly_uniform_eta(&mut v.vec[i], seed, iv, params);
        iv = iv.wrapping_add(1);
        i += 1;
    }
    return;
}

fn polyvec_k_reduce(v: &mut Polyvec_K, params: &Params) {
    let mut i = 0usize;
    while i < params.k {
        poly_reduce(&mut v.vec[i]);
        i += 1;
    }
    return;
}

fn polyvec_k_caddq(v: &mut Polyvec_K, params: &Params) {
    let mut i = 0usize;
    while i < params.k {
        poly_caddq(&mut v.vec[i]);
        i += 1;
    }
    return;
}

fn polyvec_k_add_assign(w: &mut Polyvec_K, v: &Polyvec_K, params: &Params) {
    let mut i = 0usize;
    while i < params.k {
        poly_add_assign(&mut w.vec[i], &v.vec[i]);
        i += 1;
    }
    return;
}

fn polyvec_k_sub_assign(w: &mut Polyvec_K, v: &Polyvec_K, params: &Params) {
    let mut i = 0usize;
    while i < params.k {
        poly_sub_assign(&mut w.vec[i], &v.vec[i]);
        i += 1;
    }
    return;
}

fn polyvec_k_shiftl(v: &mut Polyvec_K, params: &Params) {
    let mut i = 0usize;
    while i < params.k {
        poly_shiftl(&mut v.vec[i]);
        i += 1;
    }
    return;
}

fn polyvec_k_ntt(v: &mut Polyvec_K, params: &Params) {
    let mut i = 0usize;
    while i < params.k {
        poly_ntt(&mut v.vec[i]);
        i += 1;
    }
    return;
}

fn polyvec_k_invntt_tomont(v: &mut Polyvec_K, params: &Params) {
    let mut i = 0usize;
    while i < params.k {
        poly_invntt_tomont(&mut v.vec[i]);
        i += 1;
    }
    return;
}

fn polyvec_k_pointwise_poly_montgomery(
    r: &mut Polyvec_K,
    a: &Poly,
    v: &Polyvec_K,
    params: &Params,
) {
    let mut i = 0usize;
    while i < params.k {
        poly_pointwise_montgomery(&mut r.vec[i], a, &v.vec[i]);
        i += 1;
    }
    return;
}

fn polyvec_k_chknorm(v: &Polyvec_K, bound: i32, params: &Params) -> bool {
    let mut i = 0usize;
    while i < params.k {
        if poly_chknorm(&v.vec[i], bound) {
            return true;
        }
        i += 1;
    }
    return false;
}

fn polyvec_k_power2round(v1: &mut Polyvec_K, v0: &mut Polyvec_K, v: &Polyvec_K, params: &Params) {
    let mut i = 0usize;
    while i < params.k {
        poly_power2round(&mut v1.vec[i], &mut v0.vec[i], &v.vec[i]);
        i += 1;
    }
    return;
}

fn polyvec_k_decompose(v1: &mut Polyvec_K, v0: &mut Polyvec_K, v: &Polyvec_K, params: &Params) {
    let mut i = 0usize;
    while i < params.k {
        poly_decompose(&mut v1.vec[i], &mut v0.vec[i], &v.vec[i], params);
        i += 1;
    }
    return;
}

fn polyvec_k_make_hint(h: &mut Polyvec_K, v0: &Polyvec_K, v1: &Polyvec_K, params: &Params) -> u32 {
    let mut s: u32 = 0;
    let mut i = 0usize;
    while i < params.k {
        s = s.wrapping_add(poly_make_hint(
            &mut h.vec[i],
            &v0.vec[i],
            &v1.vec[i],
            params,
        ));
        i += 1;
    }
    return s;
}

fn polyvec_k_use_hint(w: &mut Polyvec_K, u: &Polyvec_K, h: &Polyvec_K, params: &Params) {
    let mut i = 0usize;
    while i < params.k {
        poly_use_hint(&mut w.vec[i], &u.vec[i], &h.vec[i], params);
        i += 1;
    }
    return;
}

fn polyvec_k_pack_w1(r: &mut [u8], w1: &Polyvec_K, params: &Params) {
    let packed_len = polyw1_packedbytes(params);
    let mut i = 0usize;
    while i < params.k {
        polyw1_pack(&mut r[i * packed_len..], &w1.vec[i], params);
        i += 1;
    }
    return;
}

fn poly_reduce(a: &mut Poly) {
    let mut i = 0usize;
    while i < N {
        a.coeffs[i] = reduce32(a.coeffs[i]);
        i += 1;
    }
    return;
}

fn poly_caddq(a: &mut Poly) {
    let mut i = 0usize;
    while i < N {
        a.coeffs[i] = caddq(a.coeffs[i]);
        i += 1;
    }
    return;
}

fn poly_add_assign(c: &mut Poly, b: &Poly) {
    let mut i = 0usize;
    while i < N {
        c.coeffs[i] = c.coeffs[i].wrapping_add(b.coeffs[i]);
        i += 1;
    }
    return;
}

fn poly_add(c: &mut Poly, a: &Poly, b: &Poly) {
    let mut i = 0usize;
    while i < N {
        c.coeffs[i] = a.coeffs[i].wrapping_add(b.coeffs[i]);
        i += 1;
    }
    return;
}

fn poly_sub_assign(c: &mut Poly, b: &Poly) {
    let mut i = 0usize;
    while i < N {
        c.coeffs[i] = c.coeffs[i].wrapping_sub(b.coeffs[i]);
        i += 1;
    }
    return;
}

fn poly_shiftl(a: &mut Poly) {
    let mut i = 0usize;
    while i < N {
        a.coeffs[i] = a.coeffs[i].wrapping_shl(D as u32);
        i += 1;
    }
    return;
}

fn poly_ntt(a: &mut Poly) {
    ntt(&mut a.coeffs);
    return;
}

fn poly_invntt_tomont(a: &mut Poly) {
    invntt_tomont(&mut a.coeffs);
    return;
}

fn poly_pointwise_montgomery(c: &mut Poly, a: &Poly, b: &Poly) {
    let mut i = 0usize;
    while i < N {
        c.coeffs[i] = montgomery_reduce((a.coeffs[i] as i64) * (b.coeffs[i] as i64));
        i += 1;
    }
    return;
}

fn poly_power2round(a1: &mut Poly, a0: &mut Poly, a: &Poly) {
    let mut i = 0usize;
    while i < N {
        let p = power2round(a.coeffs[i]);
        a0.coeffs[i] = p.0;
        a1.coeffs[i] = p.1;
        i += 1;
    }
    return;
}

fn poly_decompose(a1: &mut Poly, a0: &mut Poly, a: &Poly, params: &Params) {
    let mut i = 0usize;
    while i < N {
        let d = decompose(a.coeffs[i], params.gamma2);
        a0.coeffs[i] = d.0;
        a1.coeffs[i] = d.1;
        i += 1;
    }
    return;
}

fn poly_make_hint(h: &mut Poly, a0: &Poly, a1: &Poly, params: &Params) -> u32 {
    let mut s: u32 = 0;
    let mut i = 0usize;
    while i < N {
        h.coeffs[i] = make_hint(a0.coeffs[i], a1.coeffs[i], params.gamma2) as i32;
        s = s.wrapping_add(h.coeffs[i] as u32);
        i += 1;
    }
    return s;
}

fn poly_use_hint(b: &mut Poly, a: &Poly, h: &Poly, params: &Params) {
    let mut i = 0usize;
    while i < N {
        b.coeffs[i] = use_hint(a.coeffs[i], h.coeffs[i] as u32, params.gamma2);
        i += 1;
    }
    return;
}

fn poly_chknorm(a: &Poly, bound: i32) -> bool {
    // It is ok to leak which coefficient violates the bound since the probability for each coefficient is independent of secret data, but we must not leak the sign of the centered representative.
    let mut i = 0usize;
    while i < N {
        let mut t = a.coeffs[i] >> 31;
        t = a.coeffs[i].wrapping_sub(t & a.coeffs[i].wrapping_mul(2));
        if t >= bound {
            return true;
        }
        i += 1;
    }
    return false;
}

fn unchecked_get_u24le(b: &[u8]) -> u32 {
    let mut r = b[0] as u32;
    r |= (b[1] as u32) << 8;
    r |= (b[2] as u32) << 16;
    return r;
}

fn rej_uniform(a: &mut [i32], buf: &[u8]) -> usize {
    let a_len = a.len();
    let b_len = buf.len();
    let mut ctr = 0usize;
    let mut pos = 0usize;
    while ctr < a_len && pos + 3 <= b_len {
        let mut t = unchecked_get_u24le(&buf[pos..]);
        t &= 0x7fffff;
        pos += 3;
        if t < Q as u32 {
            a[ctr] = t as i32;
            ctr += 1;
        }
    }
    return ctr;
}

fn stream128_init(ctx: &mut shake::Context, seed: &[u8], iv: u16) {
    let t = [iv as u8, (iv >> 8) as u8];
    shake::init_128(ctx);
    shake::write(ctx, seed);
    shake::write(ctx, &t);
    return;
}

fn stream256_init(ctx: &mut shake::Context, seed: &[u8], iv: u16) {
    let t = [iv as u8, (iv >> 8) as u8];
    shake::init_256(ctx);
    shake::write(ctx, seed);
    shake::write(ctx, &t);
    return;
}

fn shake256(dst: &mut [u8], srcs: &[&[u8]]) {
    let mut ctx = shake::Context::default();
    shake::init_256(&mut ctx);
    let mut i = 0usize;
    while i < srcs.len() {
        shake::write(&mut ctx, srcs[i]);
        i += 1;
    }
    shake::read(&mut ctx, dst);
    shake::reset(&mut ctx);
    return;
}

fn poly_uniform(a: &mut Poly, seed: &[u8], iv: u16) {
    // The dilithium reference code does something inexplicably more complicated, but this is identical in behavior and simpler.
    const POLY_UNIFORM_NBLOCKS: usize = 768usize.div_ceil(STREAM128_BLOCKBYTES);
    let mut buf = [0u8; POLY_UNIFORM_NBLOCKS * STREAM128_BLOCKBYTES];
    let mut ctx = shake::Context::default();
    stream128_init(&mut ctx, seed, iv);

    shake::read(&mut ctx, &mut buf);
    let mut ctr = rej_uniform(&mut a.coeffs, &buf);

    let mut b = [0u8; STREAM128_BLOCKBYTES];
    while ctr < N {
        shake::read(&mut ctx, &mut b);
        ctr += rej_uniform(&mut a.coeffs[ctr..], &b);
    }
    crypto::zero_explicit_bytes(&mut buf);
    crypto::zero_explicit_bytes(&mut b);
    shake::reset(&mut ctx);
    return;
}

fn rej_eta(a: &mut [i32], buf: &[u8], params: &Params) -> usize {
    let a_len = a.len();
    let b_len = buf.len();
    let mut ctr = 0usize;
    let mut pos = 0usize;
    if params.eta == 2 {
        while ctr < a_len && pos < b_len {
            let mut t0 = (buf[pos] & 0x0f) as u32;
            let mut t1 = (buf[pos] >> 4) as u32;
            pos += 1;

            if t0 < 15 {
                t0 -= ((205 * t0) >> 10) * 5;
                a[ctr] = 2 - (t0 as i32);
                ctr += 1;
            }
            if t1 < 15 && ctr < a_len {
                t1 -= ((205 * t1) >> 10) * 5;
                a[ctr] = 2 - (t1 as i32);
                ctr += 1;
            }
        }
    } else if params.eta == 4 {
        while ctr < a_len && pos < b_len {
            let t0 = (buf[pos] & 0x0f) as u32;
            let t1 = (buf[pos] >> 4) as u32;
            pos += 1;

            if t0 < 9 {
                a[ctr] = 4 - (t0 as i32);
                ctr += 1;
            }
            if t1 < 9 && ctr < a_len {
                a[ctr] = 4 - (t1 as i32);
                ctr += 1;
            }
        }
    } else {
        panic!("crypto/mldsa: invalid eta");
    }
    return ctr;
}

fn poly_uniform_eta(a: &mut Poly, seed: &[u8], iv: u16, params: &Params) {
    const POLY_UNIFORM_ETA2_NBLOCKS: usize = 136usize.div_ceil(STREAM256_BLOCKBYTES);
    const POLY_UNIFORM_ETA4_NBLOCKS: usize = 227usize.div_ceil(STREAM256_BLOCKBYTES);
    let mut buf_ = [0u8; POLY_UNIFORM_ETA4_NBLOCKS * STREAM256_BLOCKBYTES];
    let buf_len: usize = if params.eta == 2 {
        POLY_UNIFORM_ETA2_NBLOCKS * STREAM256_BLOCKBYTES
    } else if params.eta == 4 {
        POLY_UNIFORM_ETA4_NBLOCKS * STREAM256_BLOCKBYTES
    } else {
        panic!("crypto/mldsa: invalid eta");
    };

    let mut ctx = shake::Context::default();
    stream256_init(&mut ctx, seed, iv);

    shake::read(&mut ctx, &mut buf_[..buf_len]);
    let mut ctr = rej_eta(&mut a.coeffs, &buf_[..buf_len], params);

    let mut b = [0u8; STREAM256_BLOCKBYTES];
    while ctr < N {
        shake::read(&mut ctx, &mut b);
        ctr += rej_eta(&mut a.coeffs[ctr..], &b, params);
    }
    crypto::zero_explicit_bytes(&mut buf_);
    crypto::zero_explicit_bytes(&mut b);
    shake::reset(&mut ctx);
    return;
}

fn poly_uniform_gamma1(a: &mut Poly, seed: &[u8], iv: u16, params: &Params) {
    const POLY_UNIFORM_GAMMA1_NBLOCKS_MAX: usize =
        POLYZ_PACKEDBYTES_MAX.div_ceil(STREAM256_BLOCKBYTES);
    let n_blocks = polyz_packedbytes(params).div_ceil(STREAM256_BLOCKBYTES);
    let mut buf_ = [0u8; POLY_UNIFORM_GAMMA1_NBLOCKS_MAX * STREAM256_BLOCKBYTES];

    let mut ctx = shake::Context::default();
    stream256_init(&mut ctx, seed, iv);

    shake::read(&mut ctx, &mut buf_[..n_blocks * STREAM256_BLOCKBYTES]);
    polyz_unpack(a, &buf_[..polyz_packedbytes(params)], params);
    crypto::zero_explicit_bytes(&mut buf_);
    shake::reset(&mut ctx);
    return;
}

fn poly_challenge(c: &mut Poly, seed: &[u8], params: &Params) {
    let mut buf = [0u8; STREAM256_BLOCKBYTES];
    let mut ctx = shake::Context::default();

    shake::init_256(&mut ctx);
    shake::write(&mut ctx, seed);
    shake::read(&mut ctx, &mut buf);

    let mut signs: u64 = 0;
    let mut i = 0usize;
    while i < 8 {
        signs |= (buf[i] as u64) << (8 * i);
        i += 1;
    }
    let mut pos = 8usize;

    *c = Poly::default();
    i = N - params.tau;
    while i < N {
        let b: usize = loop {
            if pos >= STREAM256_BLOCKBYTES {
                shake::read(&mut ctx, &mut buf);
                pos = 0;
            }
            let candidate = buf[pos] as usize;
            pos += 1;
            if candidate <= i {
                break candidate;
            }
        };

        c.coeffs[i] = c.coeffs[b];
        c.coeffs[b] = 1 - 2 * ((signs & 1) as i32);
        signs >>= 1;
        i += 1;
    }
    crypto::zero_explicit_bytes(&mut buf);
    shake::reset(&mut ctx);
    return;
}

fn polyeta_pack(r: &mut [u8], a: &Poly, params: &Params) {
    let eta = params.eta;
    let mut t = [0u8; 8];
    if eta == 2 {
        let mut i = 0usize;
        while i < N / 8 {
            let mut j = 0usize;
            while j < 8 {
                t[j] = (eta - a.coeffs[8 * i + j]) as u8;
                j += 1;
            }
            r[3 * i] = t[0] | (t[1] << 3) | (t[2] << 6);
            r[3 * i + 1] = (t[2] >> 2) | (t[3] << 1) | (t[4] << 4) | (t[5] << 7);
            r[3 * i + 2] = (t[5] >> 1) | (t[6] << 2) | (t[7] << 5);
            i += 1;
        }
    } else if eta == 4 {
        let mut i = 0usize;
        while i < N / 2 {
            t[0] = (eta - a.coeffs[2 * i]) as u8;
            t[1] = (eta - a.coeffs[2 * i + 1]) as u8;
            r[i] = t[0] | (t[1] << 4);
            i += 1;
        }
    } else {
        panic!("crypto/mldsa: invalid eta");
    }
    crypto::zero_explicit_bytes(&mut t);
    return;
}

fn polyeta_unpack(r: &mut Poly, a: &[u8], params: &Params) {
    let eta = params.eta;
    if eta == 2 {
        let mut i = 0usize;
        while i < N / 8 {
            r.coeffs[8 * i] = (a[3 * i] & 7) as i32;
            r.coeffs[8 * i + 1] = ((a[3 * i] >> 3) & 7) as i32;
            r.coeffs[8 * i + 2] = (((a[3 * i] >> 6) | (a[3 * i + 1] << 2)) & 7) as i32;
            r.coeffs[8 * i + 3] = ((a[3 * i + 1] >> 1) & 7) as i32;
            r.coeffs[8 * i + 4] = ((a[3 * i + 1] >> 4) & 7) as i32;
            r.coeffs[8 * i + 5] = (((a[3 * i + 1] >> 7) | (a[3 * i + 2] << 1)) & 7) as i32;
            r.coeffs[8 * i + 6] = ((a[3 * i + 2] >> 2) & 7) as i32;
            r.coeffs[8 * i + 7] = ((a[3 * i + 2] >> 5) & 7) as i32;

            let mut j = 0usize;
            while j < 8 {
                r.coeffs[8 * i + j] = eta - r.coeffs[8 * i + j];
                j += 1;
            }
            i += 1;
        }
    } else if eta == 4 {
        let mut i = 0usize;
        while i < N / 2 {
            r.coeffs[2 * i] = (a[i] & 0x0f) as i32;
            r.coeffs[2 * i + 1] = (a[i] >> 4) as i32;
            r.coeffs[2 * i] = eta - r.coeffs[2 * i];
            r.coeffs[2 * i + 1] = eta - r.coeffs[2 * i + 1];
            i += 1;
        }
    } else {
        panic!("crypto/mldsa: invalid eta");
    }
    return;
}

fn polyt1_pack(r: &mut [u8], a: &Poly) {
    let mut i = 0usize;
    while i < N / 4 {
        r[5 * i] = a.coeffs[4 * i] as u8;
        r[5 * i + 1] = ((a.coeffs[4 * i] >> 8) | (a.coeffs[4 * i + 1] << 2)) as u8;
        r[5 * i + 2] = ((a.coeffs[4 * i + 1] >> 6) | (a.coeffs[4 * i + 2] << 4)) as u8;
        r[5 * i + 3] = ((a.coeffs[4 * i + 2] >> 4) | (a.coeffs[4 * i + 3] << 6)) as u8;
        r[5 * i + 4] = (a.coeffs[4 * i + 3] >> 2) as u8;
        i += 1;
    }
    return;
}

fn polyt1_unpack(r: &mut Poly, a: &[u8]) {
    let mut i = 0usize;
    while i < N / 4 {
        r.coeffs[4 * i] = (((a[5 * i] as u32) | ((a[5 * i + 1] as u32) << 8)) & 0x3ff) as i32;
        r.coeffs[4 * i + 1] =
            ((((a[5 * i + 1] >> 2) as u32) | ((a[5 * i + 2] as u32) << 6)) & 0x3ff) as i32;
        r.coeffs[4 * i + 2] =
            ((((a[5 * i + 2] >> 4) as u32) | ((a[5 * i + 3] as u32) << 4)) & 0x3ff) as i32;
        r.coeffs[4 * i + 3] =
            ((((a[5 * i + 3] >> 6) as u32) | ((a[5 * i + 4] as u32) << 2)) & 0x3ff) as i32;
        i += 1;
    }
    return;
}

fn polyt0_pack(r: &mut [u8], a: &Poly) {
    let mut i = 0usize;
    while i < N / 8 {
        let mut t = [0u16; 8];
        let mut k = 0usize;
        while k < 8 {
            t[k] = ((1 << (D - 1)) - a.coeffs[8 * i + k]) as u16;
            k += 1;
        }
        let mut acc: u32 = 0;
        let mut accbits: usize = 0;
        let mut off = 13 * i;
        k = 0;
        while k < 8 {
            acc |= (t[k] as u32) << accbits;
            accbits += 13;
            while accbits >= 8 {
                r[off] = (acc & 0xff) as u8;
                off += 1;
                acc >>= 8;
                accbits -= 8;
            }
            k += 1;
        }
        i += 1;
    }
    return;
}

fn polyt0_unpack(r: &mut Poly, a: &[u8]) {
    let mut i = 0usize;
    while i < N / 8 {
        let mut acc: u32 = 0;
        let mut accbits: usize = 0;
        let mut off = 13 * i;
        let mut k = 0usize;
        while k < 8 {
            while accbits < 13 {
                acc |= (a[off] as u32) << accbits;
                off += 1;
                accbits += 8;
            }
            let v = (acc & 0x1fff) as i32;
            acc >>= 13;
            accbits -= 13;
            r.coeffs[8 * i + k] = (1 << (D - 1)) - v;
            k += 1;
        }
        i += 1;
    }
    return;
}

fn polyz_pack(r: &mut [u8], a: &Poly, params: &Params) {
    let gamma1 = params.gamma1;
    let mut t = [0u32; 4];
    if gamma1 == (1 << 17) {
        let mut i = 0usize;
        while i < N / 4 {
            t[0] = (gamma1 - a.coeffs[4 * i]) as u32;
            t[1] = (gamma1 - a.coeffs[4 * i + 1]) as u32;
            t[2] = (gamma1 - a.coeffs[4 * i + 2]) as u32;
            t[3] = (gamma1 - a.coeffs[4 * i + 3]) as u32;

            r[9 * i] = t[0] as u8;
            r[9 * i + 1] = (t[0] >> 8) as u8;
            r[9 * i + 2] = (t[0] >> 16) as u8 | ((t[1] << 2) as u8);
            r[9 * i + 3] = (t[1] >> 6) as u8;
            r[9 * i + 4] = (t[1] >> 14) as u8 | ((t[2] << 4) as u8);
            r[9 * i + 5] = (t[2] >> 4) as u8;
            r[9 * i + 6] = (t[2] >> 12) as u8 | ((t[3] << 6) as u8);
            r[9 * i + 7] = (t[3] >> 2) as u8;
            r[9 * i + 8] = (t[3] >> 10) as u8;
            i += 1;
        }
    } else if gamma1 == (1 << 19) {
        let mut i = 0usize;
        while i < N / 2 {
            t[0] = (gamma1 - a.coeffs[2 * i]) as u32;
            t[1] = (gamma1 - a.coeffs[2 * i + 1]) as u32;

            r[5 * i] = t[0] as u8;
            r[5 * i + 1] = (t[0] >> 8) as u8;
            r[5 * i + 2] = (t[0] >> 16) as u8 | ((t[1] << 4) as u8);
            r[5 * i + 3] = (t[1] >> 4) as u8;
            r[5 * i + 4] = (t[1] >> 12) as u8;
            i += 1;
        }
    } else {
        panic!("crypto/mldsa: invalid gamma1");
    }
    crypto::zero_explicit_u32(&mut t);
    return;
}

fn polyz_unpack(r: &mut Poly, a: &[u8], params: &Params) {
    let gamma1 = params.gamma1;
    if gamma1 == (1 << 17) {
        let mut i = 0usize;
        while i < N / 4 {
            r.coeffs[4 * i] =
                (((a[9 * i] as u32) | ((a[9 * i + 1] as u32) << 8) | ((a[9 * i + 2] as u32) << 16))
                    & 0x3ffff) as i32;
            r.coeffs[4 * i + 1] = ((((a[9 * i + 2] >> 2) as u32)
                | ((a[9 * i + 3] as u32) << 6)
                | ((a[9 * i + 4] as u32) << 14))
                & 0x3ffff) as i32;
            r.coeffs[4 * i + 2] = ((((a[9 * i + 4] >> 4) as u32)
                | ((a[9 * i + 5] as u32) << 4)
                | ((a[9 * i + 6] as u32) << 12))
                & 0x3ffff) as i32;
            r.coeffs[4 * i + 3] = ((((a[9 * i + 6] >> 6) as u32)
                | ((a[9 * i + 7] as u32) << 2)
                | ((a[9 * i + 8] as u32) << 10))
                & 0x3ffff) as i32;

            r.coeffs[4 * i] = gamma1 - r.coeffs[4 * i];
            r.coeffs[4 * i + 1] = gamma1 - r.coeffs[4 * i + 1];
            r.coeffs[4 * i + 2] = gamma1 - r.coeffs[4 * i + 2];
            r.coeffs[4 * i + 3] = gamma1 - r.coeffs[4 * i + 3];
            i += 1;
        }
    } else if gamma1 == (1 << 19) {
        let mut i = 0usize;
        while i < N / 2 {
            r.coeffs[2 * i] =
                (((a[5 * i] as u32) | ((a[5 * i + 1] as u32) << 8) | ((a[5 * i + 2] as u32) << 16))
                    & 0xfffff) as i32;
            r.coeffs[2 * i + 1] = (((a[5 * i + 2] >> 4) as u32)
                | ((a[5 * i + 3] as u32) << 4)
                | ((a[5 * i + 4] as u32) << 12)) as i32;
            r.coeffs[2 * i] = gamma1 - r.coeffs[2 * i];
            r.coeffs[2 * i + 1] = gamma1 - r.coeffs[2 * i + 1];
            i += 1;
        }
    } else {
        panic!("crypto/mldsa: invalid gamma1");
    }
    return;
}

fn polyw1_pack(r: &mut [u8], a: &Poly, params: &Params) {
    if params.gamma2 == (Q - 1) / 88 {
        let mut i = 0usize;
        while i < N / 4 {
            r[3 * i] = a.coeffs[4 * i] as u8 | ((a.coeffs[4 * i + 1] << 6) as u8);
            r[3 * i + 1] = (a.coeffs[4 * i + 1] >> 2) as u8 | ((a.coeffs[4 * i + 2] << 4) as u8);
            r[3 * i + 2] = (a.coeffs[4 * i + 2] >> 4) as u8 | ((a.coeffs[4 * i + 3] << 2) as u8);
            i += 1;
        }
    } else if params.gamma2 == (Q - 1) / 32 {
        let mut i = 0usize;
        while i < N / 2 {
            r[i] = (a.coeffs[2 * i] | (a.coeffs[2 * i + 1] << 4)) as u8;
            i += 1;
        }
    } else {
        panic!("crypto/mldsa: invalid gamma2");
    }
    return;
}

/// Private_Key is an ML-DSA private key.
#[derive(Clone, Copy)]
pub struct Private_Key {
    pub(crate) params: Option<&'static Params>,
    pub(crate) rho: [u8; SEEDBYTES],
    pub(crate) tr: [u8; TRBYTES],
    pub(crate) key: [u8; SEEDBYTES],
    pub(crate) t0: Polyvec_K,
    pub(crate) s1: Polyvec_L,
    pub(crate) s2: Polyvec_K,
    pub(crate) pub_key: Public_Key,
    pub(crate) seed: [u8; SEEDBYTES],
}

impl Default for Private_Key {
    fn default() -> Private_Key {
        return Private_Key {
            params: None,
            rho: [0u8; SEEDBYTES],
            tr: [0u8; TRBYTES],
            key: [0u8; SEEDBYTES],
            t0: Polyvec_K::default(),
            s1: Polyvec_L::default(),
            s2: Polyvec_K::default(),
            pub_key: Public_Key::default(),
            seed: [0u8; SEEDBYTES],
        };
    }
}

/// Public_Key is an ML-DSA public key.
#[derive(Clone, Copy)]
pub struct Public_Key {
    pub(crate) params: Option<&'static Params>,
    pub(crate) t1: Polyvec_K,
    pub(crate) rho: [u8; SEEDBYTES],
    pub(crate) mu: [u8; TRBYTES],
}

impl Default for Public_Key {
    fn default() -> Public_Key {
        return Public_Key {
            params: None,
            t1: Polyvec_K::default(),
            rho: [0u8; SEEDBYTES],
            mu: [0u8; TRBYTES],
        };
    }
}

// Signature is the internal ML-DSA signature representation.
#[derive(Clone, Copy)]
struct Signature {
    params: Option<&'static Params>,
    c: [u8; CTILDBYTES_MAX],
    z: Polyvec_L,
    h: Polyvec_K,
}

impl Default for Signature {
    fn default() -> Signature {
        return Signature {
            params: None,
            c: [0u8; CTILDBYTES_MAX],
            z: Polyvec_L::default(),
            h: Polyvec_K::default(),
        };
    }
}

fn public_key_size(params: &Params) -> usize {
    return SEEDBYTES + params.k * POLYT1_PACKEDBYTES;
}

fn private_key_size(params: &Params) -> usize {
    return 2 * SEEDBYTES
        + TRBYTES
        + (params.l + params.k) * polyeta_packedbytes(params)
        + params.k * POLYT0_PACKEDBYTES;
}

fn signature_size(params: &Params) -> usize {
    return params.ctild_bytes
        + params.l * polyz_packedbytes(params)
        + polyvech_packedbytes(params);
}

pub(crate) fn pack_pk(pk_bytes: &mut [u8], pub_key: &Public_Key) -> bool {
    let params = match pub_key.params {
        Some(p) => p,
        None => {
            return false;
        }
    };
    if pk_bytes.len() != public_key_size(params) {
        return false;
    }

    let mut i = 0usize;
    while i < SEEDBYTES {
        pk_bytes[i] = pub_key.rho[i];
        i += 1;
    }
    i = 0;
    while i < params.k {
        polyt1_pack(
            &mut pk_bytes[SEEDBYTES + i * POLYT1_PACKEDBYTES..],
            &pub_key.t1.vec[i],
        );
        i += 1;
    }
    return true;
}

pub(crate) fn unpack_pk(
    pub_key: &mut Public_Key,
    pk_bytes: &[u8],
    params: &'static Params,
) -> bool {
    if pk_bytes.len() != public_key_size(params) {
        return false;
    }

    pub_key.params = Some(params);
    let mut i = 0usize;
    while i < SEEDBYTES {
        pub_key.rho[i] = pk_bytes[i];
        i += 1;
    }
    i = 0;
    while i < params.k {
        polyt1_unpack(
            &mut pub_key.t1.vec[i],
            &pk_bytes[SEEDBYTES + i * POLYT1_PACKEDBYTES..],
        );
        i += 1;
    }

    shake256(&mut pub_key.mu, &[pk_bytes]);
    return true;
}

pub(crate) fn set_pk(dst: &mut Public_Key, src: &Public_Key) {
    dst.params = src.params;
    match src.params {
        None => {
            let fresh = Public_Key::default();
            *dst = fresh;
            return;
        }
        Some(params) => {
            let mut i = 0usize;
            while i < params.k {
                dst.t1.vec[i] = src.t1.vec[i];
                i += 1;
            }
        }
    }
    let mut j = 0usize;
    while j < SEEDBYTES {
        dst.rho[j] = src.rho[j];
        j += 1;
    }
    j = 0;
    while j < TRBYTES {
        dst.mu[j] = src.mu[j];
        j += 1;
    }
    return;
}

pub(crate) fn clear_pk(pub_key: &mut Public_Key) {
    *pub_key = Public_Key::default();
    return;
}

pub(crate) fn pack_sk(sk_bytes: &mut [u8], priv_key: &Private_Key) -> bool {
    let params = match priv_key.params {
        Some(p) => p,
        None => {
            return false;
        }
    };
    if sk_bytes.len() != private_key_size(params) {
        return false;
    }

    let polyeta_len = polyeta_packedbytes(params);
    let mut off = 0usize;
    let mut i = 0usize;
    while i < SEEDBYTES {
        sk_bytes[off + i] = priv_key.rho[i];
        i += 1;
    }
    off += SEEDBYTES;
    i = 0;
    while i < SEEDBYTES {
        sk_bytes[off + i] = priv_key.key[i];
        i += 1;
    }
    off += SEEDBYTES;
    i = 0;
    while i < TRBYTES {
        sk_bytes[off + i] = priv_key.tr[i];
        i += 1;
    }
    off += TRBYTES;

    i = 0;
    while i < params.l {
        polyeta_pack(
            &mut sk_bytes[off + i * polyeta_len..],
            &priv_key.s1.vec[i],
            params,
        );
        i += 1;
    }
    off += polyeta_len * params.l;
    i = 0;
    while i < params.k {
        polyeta_pack(
            &mut sk_bytes[off + i * polyeta_len..],
            &priv_key.s2.vec[i],
            params,
        );
        i += 1;
    }
    off += polyeta_len * params.k;
    i = 0;
    while i < params.k {
        polyt0_pack(
            &mut sk_bytes[off + i * POLYT0_PACKEDBYTES..],
            &priv_key.t0.vec[i],
        );
        i += 1;
    }
    return true;
}

pub(crate) fn set_sk(dst: &mut Private_Key, src: &Private_Key) {
    dst.params = src.params;
    let params = match src.params {
        None => {
            *dst = Private_Key::default();
            return;
        }
        Some(p) => p,
    };

    let mut i = 0usize;
    while i < SEEDBYTES {
        dst.rho[i] = src.rho[i];
        i += 1;
    }
    i = 0;
    while i < TRBYTES {
        dst.tr[i] = src.tr[i];
        i += 1;
    }
    i = 0;
    while i < SEEDBYTES {
        dst.key[i] = src.key[i];
        i += 1;
    }
    i = 0;
    while i < params.k {
        dst.t0.vec[i] = src.t0.vec[i];
        i += 1;
    }
    i = 0;
    while i < params.l {
        dst.s1.vec[i] = src.s1.vec[i];
        i += 1;
    }
    i = 0;
    while i < params.k {
        dst.s2.vec[i] = src.s2.vec[i];
        i += 1;
    }
    set_pk(&mut dst.pub_key, &src.pub_key);
    i = 0;
    while i < SEEDBYTES {
        dst.seed[i] = src.seed[i];
        i += 1;
    }
    return;
}

pub(crate) fn clear_sk(priv_key: &mut Private_Key) {
    *priv_key = Private_Key::default();
    return;
}

fn pack_sig(sig_bytes: &mut [u8], sig: &Signature) -> bool {
    let params = match sig.params {
        Some(p) => p,
        None => {
            return false;
        }
    };
    if sig_bytes.len() != signature_size(params) {
        return false;
    }

    let mut off = 0usize;
    let mut i = 0usize;
    while i < params.ctild_bytes {
        sig_bytes[off + i] = sig.c[i];
        i += 1;
    }
    off += params.ctild_bytes;

    let polyz_len = polyz_packedbytes(params);
    i = 0;
    while i < params.l {
        polyz_pack(&mut sig_bytes[off + i * polyz_len..], &sig.z.vec[i], params);
        i += 1;
    }
    off += params.l * polyz_len;

    let mut j = off;
    while j < sig_bytes.len() {
        sig_bytes[j] = 0;
        j += 1;
    }

    let mut k = 0usize;
    i = 0;
    while i < params.k {
        let mut jj = 0usize;
        while jj < N {
            if sig.h.vec[i].coeffs[jj] != 0 {
                sig_bytes[off + k] = jj as u8;
                k += 1;
            }
            jj += 1;
        }
        sig_bytes[off + params.omega + i] = k as u8;
        i += 1;
    }
    return true;
}

fn unpack_sig(sig: &mut Signature, sig_bytes: &[u8], params: &'static Params) -> bool {
    if sig_bytes.len() != signature_size(params) {
        return false;
    }

    *sig = Signature::default();
    let polyz_len = polyz_packedbytes(params);
    let mut off = 0usize;
    let mut i = 0usize;
    while i < params.ctild_bytes {
        sig.c[i] = sig_bytes[off + i];
        i += 1;
    }
    off += params.ctild_bytes;

    i = 0;
    while i < params.l {
        polyz_unpack(&mut sig.z.vec[i], &sig_bytes[off + i * polyz_len..], params);
        i += 1;
    }
    off += params.l * polyz_len;

    let h_bytes = &sig_bytes[off..];
    let omega = params.omega;
    let mut k = 0usize;
    i = 0;
    while i < params.k {
        let count = h_bytes[omega + i] as usize;
        if count < k || count > omega {
            return false;
        }
        let mut j = k;
        while j < count {
            // Coefficients are ordered for strong unforgeability.
            if j > k && h_bytes[j] <= h_bytes[j - 1] {
                return false;
            }
            sig.h.vec[i].coeffs[h_bytes[j] as usize] = 1;
            j += 1;
        }
        k = count;
        i += 1;
    }

    // Extra indices are zero for strong unforgeability.
    let mut j = k;
    while j < omega {
        if h_bytes[j] != 0 {
            return false;
        }
        j += 1;
    }

    sig.params = Some(params);
    return true;
}

pub(crate) fn dsa_keygen_internal(
    priv_key: &mut Private_Key,
    seed: &[u8],
    params: &'static Params,
) {
    assert!(seed.len() == SEEDBYTES, "crypto/mldsa: invalid seed");

    *priv_key = Private_Key::default();
    priv_key.params = Some(params);
    priv_key.pub_key.params = Some(params);

    let mut i = 0usize;
    while i < SEEDBYTES {
        priv_key.seed[i] = seed[i];
        i += 1;
    }

    let mut seedbuf = [0u8; 2 * SEEDBYTES + CRHBYTES];
    let mut mat_ = [Polyvec_L::default(); K_MAX];
    let mut input = [0u8; SEEDBYTES + 2];
    i = 0;
    while i < SEEDBYTES {
        input[i] = seed[i];
        i += 1;
    }
    input[SEEDBYTES] = params.k as u8;
    input[SEEDBYTES + 1] = params.l as u8;
    shake256(&mut seedbuf, &[&input]);
    crypto::zero_explicit_bytes(&mut input);

    i = 0;
    while i < SEEDBYTES {
        priv_key.rho[i] = seedbuf[i];
        priv_key.key[i] = seedbuf[SEEDBYTES + CRHBYTES + i];
        i += 1;
    }
    let mut rhoprime = [0u8; CRHBYTES];
    i = 0;
    while i < CRHBYTES {
        rhoprime[i] = seedbuf[SEEDBYTES + i];
        i += 1;
    }

    // Expand matrix.
    polyvec_matrix_expand(&mut mat_[..params.k], &priv_key.rho, params);

    // Sample short vectors s1 and s2.
    polyvec_l_uniform_eta(&mut priv_key.s1, &rhoprime, 0, params);
    polyvec_k_uniform_eta(&mut priv_key.s2, &rhoprime, params.l as u16, params);

    // Matrix-vector multiplication.
    let mut s1hat = Polyvec_L::default();
    polyvec_l_copy(&mut s1hat, &priv_key.s1, params);
    polyvec_l_ntt(&mut s1hat, params);
    polyvec_matrix_pointwise_montgomery(
        &mut priv_key.pub_key.t1,
        &mat_[..params.k],
        &s1hat,
        params,
    );
    polyvec_k_reduce(&mut priv_key.pub_key.t1, params);
    polyvec_k_invntt_tomont(&mut priv_key.pub_key.t1, params);

    // Add error vector s2.
    polyvec_k_add_assign(&mut priv_key.pub_key.t1, &priv_key.s2, params);

    // Extract t1 and write public key.
    let mut pk_bytes_ = [0u8; SEEDBYTES + POLYVECT1_PACKEDBYTES_MAX];
    let pk_len = public_key_size(params);
    polyvec_k_caddq(&mut priv_key.pub_key.t1, params);
    let t1_old = priv_key.pub_key.t1;
    polyvec_k_power2round(&mut priv_key.pub_key.t1, &mut priv_key.t0, &t1_old, params);
    i = 0;
    while i < SEEDBYTES {
        priv_key.pub_key.rho[i] = priv_key.rho[i];
        i += 1;
    }
    let _ = pack_pk(&mut pk_bytes_[..pk_len], &priv_key.pub_key);

    // Compute H(rho, t1) and write secret key.
    shake256(&mut priv_key.pub_key.mu, &[&pk_bytes_[..pk_len]]);
    i = 0;
    while i < TRBYTES {
        priv_key.tr[i] = priv_key.pub_key.mu[i];
        i += 1;
    }

    crypto::zero_explicit_bytes(&mut seedbuf);
    crypto::zero_explicit_bytes(&mut rhoprime);
    crypto::zero_explicit_bytes(&mut pk_bytes_);
    polyvec_l_clear_all(&mut mat_);
    polyvec_l_clear(&mut s1hat);
    return;
}

pub(crate) fn dsa_sign_internal(
    sig_bytes: &mut [u8],
    m: &[u8],
    ctx: &[u8],
    rnd: &[u8],
    priv_key: &Private_Key,
    external_mu: &[u8],
) -> bool {
    let params = match valid_params(priv_key.params) {
        Some(p) => p,
        None => {
            return false;
        }
    };
    if sig_bytes.len() != signature_size(params) {
        return false;
    }
    assert!(
        ctx.len() <= CTXBYTES_MAX,
        "crypto/mldsa: invalid context size"
    );
    assert!(rnd.len() == RNDBYTES, "crypto/mldsa: invalid rnd size");

    let mut mu = [0u8; CRHBYTES];
    let mut rhoprime = [0u8; CRHBYTES];
    let mut mat_ = [Polyvec_L::default(); K_MAX];
    let mut w1_bytes_ = [0u8; SEEDBYTES + POLYVECT1_PACKEDBYTES_MAX];
    let mut s1 = Polyvec_L::default();
    let mut y = Polyvec_L::default();
    let mut t0 = Polyvec_K::default();
    let mut s2 = Polyvec_K::default();
    let mut w1 = Polyvec_K::default();
    let mut w0 = Polyvec_K::default();
    let mut cp = Poly::default();
    let mut z = Polyvec_L::default();
    let mut h = Polyvec_K::default();
    let mut c = [0u8; CTILDBYTES_MAX];

    polyvec_l_copy(&mut s1, &priv_key.s1, params);
    polyvec_k_copy(&mut s2, &priv_key.s2, params);
    polyvec_k_copy(&mut t0, &priv_key.t0, params);

    // Compute mu = CRH(tr, pre, msg).
    if external_mu.is_empty() {
        let mut ctx_buf = [0u8; 2];
        let mut shake_ctx = shake::Context::default();
        let ctx_len = ctx.len();

        shake::init_256(&mut shake_ctx);
        shake::write(&mut shake_ctx, &priv_key.tr);
        if ctx_len > 0 {
            ctx_buf[1] = ctx_len as u8;
        }
        shake::write(&mut shake_ctx, &ctx_buf);
        if ctx_len > 0 {
            shake::write(&mut shake_ctx, ctx);
        }
        shake::write(&mut shake_ctx, m);
        shake::read(&mut shake_ctx, &mut mu);
        shake::reset(&mut shake_ctx);
    } else {
        assert!(
            external_mu.len() == CRHBYTES,
            "crypto/mldsa: invalid external mu"
        );
        let mut i = 0usize;
        while i < CRHBYTES {
            mu[i] = external_mu[i];
            i += 1;
        }
    }

    // Compute rhoprime = CRH(key, rnd, mu).
    shake256(&mut rhoprime, &[&priv_key.key, rnd, &mu]);

    // Expand matrix and transform vectors.
    polyvec_matrix_expand(&mut mat_[..params.k], &priv_key.rho, params);
    polyvec_l_ntt(&mut s1, params);
    polyvec_k_ntt(&mut s2, params);
    polyvec_k_ntt(&mut t0, params);

    // Rejection-sampling loop.
    let mut iv: u32 = 0;
    loop {
        // Sample intermediate vector y.
        polyvec_l_uniform_gamma1(&mut y, &rhoprime, iv, params);
        iv = iv.wrapping_add(1);

        // Matrix-vector multiplication.
        polyvec_l_copy(&mut z, &y, params);
        polyvec_l_ntt(&mut z, params);
        polyvec_matrix_pointwise_montgomery(&mut w1, &mat_[..params.k], &z, params);
        polyvec_k_reduce(&mut w1, params);
        polyvec_k_invntt_tomont(&mut w1, params);

        // Decompose w and call the random oracle.
        polyvec_k_caddq(&mut w1, params);
        let w1_old = w1;
        polyvec_k_decompose(&mut w1, &mut w0, &w1_old, params);
        let w1_len = params.k * polyw1_packedbytes(params);
        polyvec_k_pack_w1(&mut w1_bytes_[..w1_len], &w1, params);

        let ctild = params.ctild_bytes;
        shake256(&mut c[..ctild], &[&mu, &w1_bytes_[..w1_len]]);
        poly_challenge(&mut cp, &c[..ctild], params);
        poly_ntt(&mut cp);

        // Compute z, reject if it reveals secret.
        polyvec_l_pointwise_poly_montgomery(&mut z, &cp, &s1, params);
        polyvec_l_invntt_tomont(&mut z, params);
        polyvec_l_add_assign(&mut z, &y, params);
        polyvec_l_reduce(&mut z, params);
        if polyvec_l_chknorm(&z, params.gamma1 - params.beta, params) {
            continue;
        }

        // Check that subtracting cs2 does not change high bits of w and low bits do not reveal secret information.
        polyvec_k_pointwise_poly_montgomery(&mut h, &cp, &s2, params);
        polyvec_k_invntt_tomont(&mut h, params);
        polyvec_k_sub_assign(&mut w0, &h, params);
        polyvec_k_reduce(&mut w0, params);
        if polyvec_k_chknorm(&w0, params.gamma2 - params.beta, params) {
            continue;
        }

        // Compute hints for w1.
        polyvec_k_pointwise_poly_montgomery(&mut h, &cp, &t0, params);
        polyvec_k_invntt_tomont(&mut h, params);
        polyvec_k_reduce(&mut h, params);
        if polyvec_k_chknorm(&h, params.gamma2, params) {
            continue;
        }

        polyvec_k_add_assign(&mut w0, &h, params);
        let n = polyvec_k_make_hint(&mut h, &w0, &w1, params);
        if n <= params.omega as u32 {
            break;
        }
    }

    let mut sig = Signature {
        params: Some(params),
        c: [0u8; CTILDBYTES_MAX],
        z: Polyvec_L::default(),
        h: Polyvec_K::default(),
    };
    let mut i = 0usize;
    while i < params.ctild_bytes {
        sig.c[i] = c[i];
        i += 1;
    }
    sig.z = z;
    sig.h = h;

    let ok = pack_sig(sig_bytes, &sig);

    crypto::zero_explicit_bytes(&mut mu);
    crypto::zero_explicit_bytes(&mut rhoprime);
    crypto::zero_explicit_bytes(&mut w1_bytes_);
    crypto::zero_explicit_bytes(&mut c);
    polyvec_l_clear(&mut s1);
    polyvec_l_clear(&mut y);
    polyvec_l_clear(&mut z);
    polyvec_k_clear(&mut t0);
    polyvec_k_clear(&mut s2);
    polyvec_k_clear(&mut w1);
    polyvec_k_clear(&mut w0);
    polyvec_k_clear(&mut h);
    polyvec_l_clear_all(&mut mat_);
    return ok;
}

pub(crate) fn dsa_verify_internal(
    sig_bytes: &[u8],
    m: &[u8],
    ctx: &[u8],
    pub_key: &Public_Key,
) -> bool {
    assert!(
        ctx.len() <= CTXBYTES_MAX,
        "crypto/mldsa: invalid context size"
    );

    let params = match valid_params(pub_key.params) {
        Some(p) => p,
        None => {
            return false;
        }
    };

    let mut sig = Signature::default();
    if !unpack_sig(&mut sig, sig_bytes, params) {
        return false;
    }
    if polyvec_l_chknorm(&sig.z, params.gamma1 - params.beta, params) {
        return false;
    }

    let mut c = [0u8; CTILDBYTES_MAX];
    let mut i = 0usize;
    while i < params.ctild_bytes {
        c[i] = sig.c[i];
        i += 1;
    }
    let mut z = sig.z;
    let h = sig.h;

    let mut t1 = Polyvec_K::default();
    polyvec_k_copy(&mut t1, &pub_key.t1, params);
    let rho = pub_key.rho;

    // Compute CRH(H(rho, t1), pre, msg).
    let mut mu = [0u8; CRHBYTES];
    {
        let mut ctx_buf = [0u8; 2];
        let mut shake_ctx = shake::Context::default();
        let ctx_len = ctx.len();

        shake::init_256(&mut shake_ctx);
        shake::write(&mut shake_ctx, &pub_key.mu);
        if ctx_len > 0 {
            ctx_buf[1] = ctx_len as u8;
        }
        shake::write(&mut shake_ctx, &ctx_buf);
        if ctx_len > 0 {
            shake::write(&mut shake_ctx, ctx);
        }
        shake::write(&mut shake_ctx, m);
        shake::read(&mut shake_ctx, &mut mu);
        shake::reset(&mut shake_ctx);
    }

    // Matrix-vector multiplication; compute Az - c2^dt1.
    let mut mat_ = [Polyvec_L::default(); K_MAX];
    let mut w1 = Polyvec_K::default();
    let mut cp = Poly::default();
    poly_challenge(&mut cp, &c[..params.ctild_bytes], params);
    polyvec_matrix_expand(&mut mat_[..params.k], &rho, params);

    polyvec_l_ntt(&mut z, params);
    polyvec_matrix_pointwise_montgomery(&mut w1, &mat_[..params.k], &z, params);

    poly_ntt(&mut cp);
    polyvec_k_shiftl(&mut t1, params);
    polyvec_k_ntt(&mut t1, params);
    let t1_old = t1;
    polyvec_k_pointwise_poly_montgomery(&mut t1, &cp, &t1_old, params);

    polyvec_k_sub_assign(&mut w1, &t1, params);
    polyvec_k_reduce(&mut w1, params);
    polyvec_k_invntt_tomont(&mut w1, params);

    // Reconstruct w1.
    let mut buf_ = [0u8; K_MAX * POLYW1_PACKEDBYTES_MAX];
    let w1_len = params.k * polyw1_packedbytes(params);
    polyvec_k_caddq(&mut w1, params);
    let w1_old = w1;
    polyvec_k_use_hint(&mut w1, &w1_old, &h, params);
    polyvec_k_pack_w1(&mut buf_[..w1_len], &w1, params);

    // Call random oracle and verify challenge.
    let mut c2 = [0u8; CTILDBYTES_MAX];
    shake256(&mut c2[..params.ctild_bytes], &[&mu, &buf_[..w1_len]]);

    // Note/perf: Can be variable time.
    let ok = crypto::compare_constant_time(&c[..params.ctild_bytes], &c2[..params.ctild_bytes]);

    crypto::zero_explicit_bytes(&mut c);
    crypto::zero_explicit_bytes(&mut c2);
    crypto::zero_explicit_bytes(&mut mu);
    crypto::zero_explicit_bytes(&mut buf_);
    polyvec_l_clear_all(&mut mat_);
    polyvec_l_clear(&mut z);
    polyvec_k_clear(&mut t1);
    polyvec_k_clear(&mut w1);
    return ok;
}
