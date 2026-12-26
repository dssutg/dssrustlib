//! Elliptic-curve arithmetic for secp256r1 and secp384r1, used by the inlined ECDSA verifier and (in the TLS crate) by ECDH.
//! Verification is on public data; coordinate formulas are standard short-Weierstrass Jacobian formulas.

use crate::x509::bigint::{BigUint, Mont};
use crate::x509::hash;
use std::sync::OnceLock;

/// Curve is one short-Weierstrass elliptic curve with precomputed tables.
#[derive(Debug)]
pub(crate) struct Curve {
    /// p is the field prime.
    pub p: BigUint,
    /// n is the group order.
    pub n: BigUint,
    /// b is the curve constant b.
    pub b: BigUint,
    /// gx is the generator x-coordinate.
    pub gx: BigUint,
    /// gy is the generator y-coordinate.
    pub gy: BigUint,
    /// field is the Montgomery arithmetic context modulo p.
    pub field: Mont,
    /// scalar is the Montgomery arithmetic context modulo n.
    pub scalar: Mont,
    /// b_mont is b in Montgomery form.
    pub b_mont: Vec<u32>,
    /// gx_mont is gx in Montgomery form.
    pub gx_mont: Vec<u32>,
    /// gy_mont is gy in Montgomery form.
    pub gy_mont: Vec<u32>,
    /// fe_len is the field byte width (32 or 48).
    pub fe_len: usize,
}

/// Point is a projective Jacobian point (X, Y, Z) with X, Y, Z in the field's Montgomery form. Z == 0 represents the point at infinity.
#[derive(Clone, Debug)]
pub(crate) struct Point {
    /// x is the Jacobian X coordinate in Montgomery form.
    pub x: Vec<u32>,
    /// y is the Jacobian Y coordinate in Montgomery form.
    pub y: Vec<u32>,
    /// z is the Jacobian Z coordinate in Montgomery form.
    pub z: Vec<u32>,
}

fn hex_nibble(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => return c - b'0',
        b'a'..=b'f' => return c - b'a' + 10,
        b'A'..=b'F' => return c - b'A' + 10,
        _ => panic!("bigint: invalid hex digit"),
    }
}

/// from_hex parses a big-endian hexadecimal string into a BigUint.
pub(crate) fn from_hex(s: &str) -> BigUint {
    let b = s.as_bytes();
    let mut start = 0usize;
    while start < b.len() && b[start] == b'0' {
        start += 1;
    }
    let mut bytes: Vec<u8> = Vec::with_capacity((b.len() - start + 1) / 2);
    let mut i = start;
    if (b.len() - start) % 2 == 1 {
        bytes.push(hex_nibble(b[i]));
        i += 1;
    }
    while i + 1 < b.len() {
        let hi = hex_nibble(b[i]);
        let lo = hex_nibble(b[i + 1]);
        bytes.push((hi << 4) | lo);
        i += 2;
    }
    if i < b.len() {
        bytes.push(hex_nibble(b[i]));
    }
    return BigUint::from_be_bytes(&bytes);
}

fn build_curve(p_hex: &str, n_hex: &str, b_hex: &str, gx_hex: &str, gy_hex: &str) -> Curve {
    let p = from_hex(p_hex);
    let n = from_hex(n_hex);
    let b = from_hex(b_hex);
    let gx = from_hex(gx_hex);
    let gy = from_hex(gy_hex);
    let field = Mont::new(&p);
    let scalar = Mont::new(&n);
    let b_mont = field.to_mont(&b);
    let gx_mont = field.to_mont(&gx);
    let gy_mont = field.to_mont(&gy);
    let fe_len = (p.bit_len() + 7) / 8;
    return Curve {
        p,
        n,
        b,
        gx,
        gy,
        field,
        scalar,
        b_mont,
        gx_mont,
        gy_mont,
        fe_len,
    };
}

/// p256 returns the secp256r1 curve parameters.
pub(crate) fn p256() -> &'static Curve {
    static CELL: OnceLock<Curve> = OnceLock::new();
    match CELL.get() {
        Some(c) => return c,
        None => {
            let c = build_curve(
                "FFFFFFFF00000001000000000000000000000000FFFFFFFFFFFFFFFFFFFFFFFF",
                "FFFFFFFF00000000FFFFFFFFFFFFFFFFBCE6FAADA7179E84F3B9CAC2FC632551",
                "5AC635D8AA3A93E7B3EBBD55769886BC651D06B0CC53B0F63BCE3C3E27D2604B",
                "6B17D1F2E12C4247F8BCE6E563A440F277037D812DEB33A0F4A13945D898C296",
                "4FE342E2FE1A7F9B8EE7EB4A7C0F9E162BCE33576B315ECECBB6406837BF51F5",
            );
            let _ = CELL.set(c);
            match CELL.get() {
                Some(v) => return v,
                None => panic!("ec: p256 init failed"),
            }
        }
    }
}

/// p384 returns the secp384r1 curve parameters.
pub(crate) fn p384() -> &'static Curve {
    static CELL: OnceLock<Curve> = OnceLock::new();
    match CELL.get() {
        Some(c) => return c,
        None => {
            let c = build_curve(
                "FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEFFFFFFFF0000000000000000FFFFFFFF",
                "FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFC7634D81F4372DDF581A0DB248B0A77AECEC196ACCC52973",
                "B3312FA7E23EE7E4988E056BE3F82D19181D9C6EFE8141120314088F5013875AC656398D8A2ED19D2A85C8EDD3EC2AEF",
                "AA87CA22BE8B05378EB1C71EF320AD746E1D3B628BA79B9859F741E082542A385502F25DBF55296C3A545E3872760AB7",
                "3617DE4A96262C6F5D9E98BF9292DC29F8F41DBD289A147CE9DA3113B5F0B8C00A60B1CE1D7E819D7A431D7C90EA0E5F",
            );
            let _ = CELL.set(c);
            match CELL.get() {
                Some(v) => return v,
                None => panic!("ec: p384 init failed"),
            }
        }
    }
}

impl Curve {
    /// identity returns the point at infinity.
    pub(crate) fn identity(&self) -> Point {
        return Point {
            x: self.field.zero(),
            y: self.field.one(),
            z: self.field.zero(),
        };
    }

    /// generator returns the standard base point.
    pub(crate) fn generator(&self) -> Point {
        return Point {
            x: self.gx_mont.clone(),
            y: self.gy_mont.clone(),
            z: self.field.one(),
        };
    }

    /// is_identity reports whether p is the point at infinity.
    pub(crate) fn is_identity(&self, p: &Point) -> bool {
        return self.field.is_zero(&p.z);
    }

    /// point_from_bytes decodes an uncompressed SEC1 point (0x04 || X || Y) and validates that it lies on the curve and is not the identity.
    pub(crate) fn point_from_sec1(&self, b: &[u8]) -> Option<Point> {
        if b.len() != 1 + 2 * self.fe_len {
            return None;
        }
        if b[0] != 0x04 {
            return None;
        }
        let xb = BigUint::from_be_bytes(&b[1..1 + self.fe_len]);
        let yb = BigUint::from_be_bytes(&b[1 + self.fe_len..]);
        if xb.cmp_big(&self.p) != std::cmp::Ordering::Less {
            return None;
        }
        if yb.cmp_big(&self.p) != std::cmp::Ordering::Less {
            return None;
        }
        let x = self.field.to_mont(&xb);
        let y = self.field.to_mont(&yb);
        if !self.is_on_curve_mont(&x, &y) {
            return None;
        }
        return Some(Point {
            x,
            y,
            z: self.field.one(),
        });
    }

    fn is_on_curve_mont(&self, x: &[u32], y: &[u32]) -> bool {
        let y2 = self.field.sqr(y);
        let x2 = self.field.sqr(x);
        let x3 = self.field.mul(&x2, x);
        let three_x = self.field.add(x, &self.field.add(x, x));
        let rhs = self.field.sub(&self.field.add(&x3, &self.b_mont), &three_x);
        return self.field.equal(&y2, &rhs);
    }

    /// point_double doubles a Jacobian point.
    pub(crate) fn point_double(&self, p: &Point) -> Point {
        if self.is_identity(p) {
            return self.identity();
        }
        let f = &self.field;
        let yy = f.sqr(&p.y);
        let yyyy = f.sqr(&yy);
        let zz = f.sqr(&p.z);
        let zzzz = f.sqr(&zz);
        // S = 4*X*YY
        let xy2 = f.mul(&p.x, &yy);
        let s = f.add(&xy2, &xy2);
        let s = f.add(&s, &s);
        // M = 3*(XX - ZZZZ) since a = -3
        let xx = f.sqr(&p.x);
        let m0 = f.sub(&xx, &zzzz);
        let m = f.add(&m0, &f.add(&m0, &m0));
        // X3 = M^2 - 2*S
        let m2 = f.sqr(&m);
        let s2 = f.add(&s, &s);
        let x3 = f.sub(&m2, &s2);
        // Y3 = M*(S - X3) - 8*YYYY
        let eight_yyyy = f.add(&yyyy, &yyyy);
        let eight_yyyy = f.add(&eight_yyyy, &eight_yyyy);
        let eight_yyyy = f.add(&eight_yyyy, &eight_yyyy);
        let y3 = f.sub(&f.mul(&m, &f.sub(&s, &x3)), &eight_yyyy);
        // Z3 = (Y+Z)^2 - YY - ZZ = 2*Y*Z
        let yz = f.mul(&p.y, &p.z);
        let z3 = f.add(&yz, &yz);
        return Point {
            x: x3,
            y: y3,
            z: z3,
        };
    }

    /// point_add adds two Jacobian points.
    pub(crate) fn point_add(&self, p: &Point, q: &Point) -> Point {
        if self.is_identity(p) {
            return q.clone();
        }
        if self.is_identity(q) {
            return p.clone();
        }
        let f = &self.field;
        let z1z1 = f.sqr(&p.z);
        let z2z2 = f.sqr(&q.z);
        let u1 = f.mul(&p.x, &z2z2);
        let u2 = f.mul(&q.x, &z1z1);
        let s1 = f.mul(&p.y, &f.mul(&q.z, &z2z2));
        let s2 = f.mul(&q.y, &f.mul(&p.z, &z1z1));
        if f.equal(&u1, &u2) {
            if f.equal(&s1, &s2) {
                return self.point_double(p);
            }
            return self.identity();
        }
        let h = f.sub(&u2, &u1);
        let r = f.sub(&s2, &s1);
        let h2 = f.sqr(&h);
        let h3 = f.mul(&h, &h2);
        let u1h2 = f.mul(&u1, &h2);
        let two_u1h2 = f.add(&u1h2, &u1h2);
        let x3 = f.sub(&f.sub(&f.sqr(&r), &h3), &two_u1h2);
        let y3 = f.sub(&f.mul(&r, &f.sub(&u1h2, &x3)), &f.mul(&s1, &h3));
        let z3 = f.mul(&h, &f.mul(&p.z, &q.z));
        return Point {
            x: x3,
            y: y3,
            z: z3,
        };
    }

    /// point_scalar_mul computes scalar * p in Jacobian coordinates.
    pub(crate) fn point_scalar_mul(&self, scalar: &BigUint, p: &Point) -> Point {
        let mut result = self.identity();
        let bits = scalar.bit_len();
        let mut i = bits;
        while i > 0 {
            i -= 1;
            result = self.point_double(&result);
            let limb = scalar.limbs[i / 32];
            if ((limb >> (i % 32)) & 1) != 0 {
                result = self.point_add(&result, p);
            }
        }
        return result;
    }

    /// point_scalar_mul_bytes computes scalar * p from big-endian scalar bytes.
    pub(crate) fn point_scalar_mul_bytes(&self, scalar: &[u8], p: &Point) -> Point {
        let s = BigUint::from_be_bytes(scalar);
        return self.point_scalar_mul(&s, p);
    }

    /// point_to_affine returns the affine (x, y) of a non-identity point.
    pub(crate) fn point_to_affine(&self, p: &Point) -> Option<(BigUint, BigUint)> {
        if self.is_identity(p) {
            return None;
        }
        let f = &self.field;
        let z_inv = f.inv(&p.z);
        let z_inv2 = f.sqr(&z_inv);
        let z_inv3 = f.mul(&z_inv2, &z_inv);
        let x = f.mul(&p.x, &z_inv2);
        let y = f.mul(&p.y, &z_inv3);
        return Some((f.from_mont(&x), f.from_mont(&y)));
    }

    /// point_to_sec1 encodes a non-identity point as 0x04 || X || Y.
    pub(crate) fn point_to_sec1(&self, p: &Point) -> Option<Vec<u8>> {
        let pair = self.point_to_affine(p);
        let (x, y);
        match pair {
            Some(v) => {
                x = v.0;
                y = v.1;
            }
            None => return None,
        }
        let mut out = Vec::with_capacity(1 + 2 * self.fe_len);
        out.push(0x04);
        out.extend_from_slice(&x.to_be_bytes_fixed(self.fe_len));
        out.extend_from_slice(&y.to_be_bytes_fixed(self.fe_len));
        return Some(out);
    }

    /// scalar_from_bytes computes the scalar modulo n, returning false for 0 or values whose byte width is too large.
    pub(crate) fn scalar_from_bytes(&self, b: &[u8]) -> Option<BigUint> {
        if b.len() > self.fe_len {
            return None;
        }
        let v = BigUint::from_be_bytes(b);
        if v.is_zero() {
            return None;
        }
        if v.cmp_big(&self.n) != std::cmp::Ordering::Less {
            return None;
        }
        return Some(v);
    }
}

fn parse_der_rs(sig: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    let mut cur = crate::x509::asn1::Cursor { data: sig, pos: 0 };
    let seq_res = crate::x509::asn1::read_sequence(&mut cur);
    let mut seq;
    match seq_res {
        Ok(v) => seq = v,
        Err(_) => return None,
    }
    if crate::x509::asn1::done(&cur) != crate::x509::asn1::Error::None {
        return None;
    }
    let r_res = crate::x509::asn1::read_unsigned_integer_bytes(&mut seq);
    let r;
    match r_res {
        Ok(v) => r = v.to_vec(),
        Err(_) => return None,
    }
    let s_res = crate::x509::asn1::read_unsigned_integer_bytes(&mut seq);
    let s;
    match s_res {
        Ok(v) => s = v.to_vec(),
        Err(_) => return None,
    }
    if crate::x509::asn1::done(&seq) != crate::x509::asn1::Error::None {
        return None;
    }
    return Some((r, s));
}

/// ecdsa_verify_asn1 verifies a DER-encoded ECDSA signature over `msg` using `hash_algo` and an uncompressed public key point.
pub(crate) fn ecdsa_verify_asn1(
    curve: &Curve,
    pub_key_sec1: &[u8],
    hash_algo: hash::Algorithm,
    msg: &[u8],
    sig: &[u8],
) -> bool {
    let q_opt = curve.point_from_sec1(pub_key_sec1);
    let q;
    match q_opt {
        Some(v) => q = v,
        None => return false,
    }
    let rs_opt = parse_der_rs(sig);
    let (r_bytes, s_bytes);
    match rs_opt {
        Some(v) => {
            r_bytes = v.0;
            s_bytes = v.1;
        }
        None => return false,
    }
    let r_opt = curve.scalar_from_bytes(&r_bytes);
    let r;
    match r_opt {
        Some(v) => r = v,
        None => return false,
    }
    let s_opt = curve.scalar_from_bytes(&s_bytes);
    let s;
    match s_opt {
        Some(v) => s = v,
        None => return false,
    }

    let mut digest = [0u8; hash::MAX_DIGEST_SIZE];
    let hash_len = hash::digest_size(hash_algo);
    if hash_len == 0 {
        return false;
    }
    let _ = hash::hash_bytes_to_buffer(hash_algo, msg, &mut digest[..hash_len]);
    let mut e_bytes = &digest[..hash_len];
    if e_bytes.len() > curve.fe_len {
        e_bytes = &e_bytes[..curve.fe_len];
    }
    let e_big = BigUint::from_be_bytes_mod(e_bytes, &curve.n);
    let sm = &curve.scalar;
    let s_mont = sm.to_mont(&s);
    let s_inv = sm.inv(&s_mont);
    let e_mont = sm.to_mont(&e_big);
    let r_mont = sm.to_mont(&r);
    let u1 = sm.mul(&e_mont, &s_inv);
    let u2 = sm.mul(&r_mont, &s_inv);
    let u1_big = sm.from_mont(&u1);
    let u2_big = sm.from_mont(&u2);

    let g = curve.generator();
    let p1 = curve.point_scalar_mul(&u1_big, &g);
    let p2 = curve.point_scalar_mul(&u2_big, &q);
    let rp = curve.point_add(&p1, &p2);
    let affine = curve.point_to_affine(&rp);
    let x_big;
    match affine {
        Some(v) => x_big = v.0,
        None => return false,
    }
    let x_bytes = x_big.to_be_bytes_fixed(curve.fe_len);
    let v = BigUint::from_be_bytes_mod(&x_bytes, &curve.n);
    return v.cmp_big(&r) == std::cmp::Ordering::Equal;
}

/// ecdh_public_key derives the uncompressed SEC1 public key from a private scalar (used by the TLS crate).
pub(crate) fn ecdh_public_key(curve: &Curve, priv_scalar: &[u8]) -> Option<Vec<u8>> {
    let s = BigUint::from_be_bytes(priv_scalar);
    if s.is_zero() || s.cmp_big(&curve.n) != std::cmp::Ordering::Less {
        return None;
    }
    let g = curve.generator();
    let p = curve.point_scalar_mul(&s, &g);
    return curve.point_to_sec1(&p);
}

/// ecdh_shared_secret computes the x-coordinate shared secret for a private scalar and peer SEC1 public key.
pub(crate) fn ecdh_shared_secret(
    curve: &Curve,
    priv_scalar: &[u8],
    peer_sec1: &[u8],
) -> Option<Vec<u8>> {
    let s = BigUint::from_be_bytes(priv_scalar);
    if s.is_zero() || s.cmp_big(&curve.n) != std::cmp::Ordering::Less {
        return None;
    }
    let q_opt = curve.point_from_sec1(peer_sec1);
    let q;
    match q_opt {
        Some(v) => q = v,
        None => return None,
    }
    let p = curve.point_scalar_mul(&s, &q);
    let affine_opt = curve.point_to_affine(&p);
    let affine;
    match affine_opt {
        Some(v) => affine = v,
        None => return None,
    }
    return Some(affine.0.to_be_bytes_fixed(curve.fe_len));
}
