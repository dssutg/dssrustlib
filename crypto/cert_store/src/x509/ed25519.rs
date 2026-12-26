//! Ed25519 signature verification over twisted Edwards curve edwards25519.

use crate::x509::bigint::{BigUint, Mont};
use crate::x509::ec::from_hex;
use crate::x509::sha2::Sha2_512;
use std::cmp::Ordering;
use std::sync::OnceLock;

/// Ed25519_Curve holds the field/scalar contexts and constants.
#[derive(Debug)]
pub(crate) struct Ed25519_Curve {
    /// p is 2^255 - 19.
    pub p: BigUint,
    /// l is the prime subgroup order.
    pub l: BigUint,
    /// field is arithmetic modulo p.
    pub field: Mont,
    /// scalar is arithmetic modulo l.
    pub scalar: Mont,
    /// d_mont is the curve constant d in Montgomery form.
    pub d_mont: Vec<u32>,
    /// d2_mont is 2d in Montgomery form.
    pub d2_mont: Vec<u32>,
    /// sqrt_m1_mont is sqrt(-1) in Montgomery form.
    pub sqrt_m1_mont: Vec<u32>,
    /// sqrt_exp_be is (p+3)/8 in big-endian bytes.
    pub sqrt_exp_be: Vec<u8>,
    /// gx is the base point x-coordinate.
    pub gx: BigUint,
    /// gy is the base point y-coordinate.
    pub gy: BigUint,
    /// gx_mont is gx in Montgomery form.
    pub gx_mont: Vec<u32>,
    /// gy_mont is gy in Montgomery form.
    pub gy_mont: Vec<u32>,
}

/// Point is an extended twisted Edwards point (X, Y, Z, T) in Montgomery form.
#[derive(Clone, Debug)]
pub(crate) struct Point {
    /// x is the X extended coordinate.
    pub x: Vec<u32>,
    /// y is the Y extended coordinate.
    pub y: Vec<u32>,
    /// z is the Z extended coordinate.
    pub z: Vec<u32>,
    /// t is the T extended coordinate.
    pub t: Vec<u32>,
}

/// curve returns the edwards25519 parameter set.
pub(crate) fn curve() -> &'static Ed25519_Curve {
    static CELL: OnceLock<Ed25519_Curve> = OnceLock::new();
    match CELL.get() {
        Some(v) => return v,
        None => {
            let p = from_hex("7fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffed");
            let l = from_hex("1000000000000000000000000000000014def9dea2f79cd65812631a5cf5d3ed");
            let d = from_hex("52036cee2b6ffe738cc740797779e89800700a4d4141d8ab75eb4dca135978a3");
            let sqrt_m1 =
                from_hex("2b8324804fc1df0b2b4d00993dfbd7a72f431806ad2fe478c4ee1b274a0ea0b0");
            let gx = from_hex("216936d3cd6e53fec0a4e231fdd6dc5c692cc7609525a7b2c9562d608f25d51a");
            let gy = from_hex("6666666666666666666666666666666666666666666666666666666666666658");
            let field = Mont::new(&p);
            let scalar = Mont::new(&l);
            let d_mont = field.to_mont(&d);
            let d2_mont = field.add(&d_mont, &d_mont);
            let sqrt_m1_mont = field.to_mont(&sqrt_m1);
            let gx_mont = field.to_mont(&gx);
            let gy_mont = field.to_mont(&gy);
            let p_plus_3 = p.add(&BigUint::from_u64(3));
            let sqrt_exp = p_plus_3.shr_bits(3);
            let sqrt_exp_be = sqrt_exp.to_be_bytes();
            let c = Ed25519_Curve {
                p,
                l,
                field,
                scalar,
                d_mont,
                d2_mont,
                sqrt_m1_mont,
                sqrt_exp_be,
                gx,
                gy,
                gx_mont,
                gy_mont,
            };
            let _ = CELL.set(c);
            match CELL.get() {
                Some(v) => return v,
                None => panic!("ed25519: curve init failed"),
            }
        }
    }
}

impl Ed25519_Curve {
    /// identity returns the neutral point.
    pub(crate) fn identity(&self) -> Point {
        return Point {
            x: self.field.zero(),
            y: self.field.one(),
            z: self.field.one(),
            t: self.field.zero(),
        };
    }

    /// generator returns the standard base point B.
    pub(crate) fn generator(&self) -> Point {
        let t = self.field.mul(&self.gx_mont, &self.gy_mont);
        return Point {
            x: self.gx_mont.clone(),
            y: self.gy_mont.clone(),
            z: self.field.one(),
            t,
        };
    }

    /// is_identity reports whether p is the neutral element.
    pub(crate) fn is_identity(&self, p: &Point) -> bool {
        return self.field.is_zero(&p.x)
            && self.field.is_zero(&p.t)
            && self.field.equal(&p.y, &p.z);
    }

    /// point_add adds two extended Edwards points.
    pub(crate) fn point_add(&self, p: &Point, q: &Point) -> Point {
        let f = &self.field;
        let a = f.mul(&f.sub(&p.y, &p.x), &f.sub(&q.y, &q.x));
        let b = f.mul(&f.add(&p.y, &p.x), &f.add(&q.y, &q.x));
        let c = f.mul(&self.d2_mont, &f.mul(&p.t, &q.t));
        let zz = f.mul(&p.z, &q.z);
        let d = f.add(&zz, &zz);
        let e = f.sub(&b, &a);
        let ff = f.sub(&d, &c);
        let g = f.add(&d, &c);
        let h = f.add(&b, &a);
        return Point {
            x: f.mul(&e, &ff),
            y: f.mul(&g, &h),
            z: f.mul(&ff, &g),
            t: f.mul(&e, &h),
        };
    }

    /// point_double doubles an extended Edwards point.
    pub(crate) fn point_double(&self, p: &Point) -> Point {
        let f = &self.field;
        let a = f.sqr(&p.x);
        let b = f.sqr(&p.y);
        let z2 = f.sqr(&p.z);
        let c = f.add(&z2, &z2);
        let d = f.neg(&a);
        let xy = f.add(&p.x, &p.y);
        let e = f.sub(&f.sub(&f.sqr(&xy), &a), &b);
        let g = f.add(&d, &b);
        let ff = f.sub(&g, &c);
        let h = f.sub(&d, &b);
        return Point {
            x: f.mul(&e, &ff),
            y: f.mul(&g, &h),
            z: f.mul(&ff, &g),
            t: f.mul(&e, &h),
        };
    }

    /// point_neg negates an extended Edwards point.
    pub(crate) fn point_neg(&self, p: &Point) -> Point {
        return Point {
            x: self.field.neg(&p.x),
            y: p.y.clone(),
            z: p.z.clone(),
            t: self.field.neg(&p.t),
        };
    }

    /// point_scalar_mul computes scalar * p.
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

    /// point_set_bytes decodes a compressed point, rejecting non-canonical encodings and points not on the curve.
    pub(crate) fn point_set_bytes(&self, b: &[u8]) -> Option<Point> {
        if b.len() != 32 {
            return None;
        }
        let mut tmp = [0u8; 32];
        let mut i = 0usize;
        while i < 32 {
            tmp[i] = b[i];
            i += 1;
        }
        let sign = (tmp[31] >> 7) & 1;
        tmp[31] &= 0x7f;
        let y_big = BigUint::from_le_bytes(&tmp);
        if y_big.cmp_big(&self.p) != Ordering::Less {
            return None;
        }
        let f = &self.field;
        let y = f.to_mont(&y_big);
        let y2 = f.sqr(&y);
        let one = f.one();
        let u = f.sub(&y2, &one);
        let v = f.add(&f.mul(&self.d_mont, &y2), &one);
        let v_inv = f.inv(&v);
        let ratio = f.mul(&u, &v_inv);
        let mut x = f.pow(&ratio, &self.sqrt_exp_be);
        if !f.equal(&f.sqr(&x), &ratio) {
            x = f.mul(&x, &self.sqrt_m1_mont);
            if !f.equal(&f.sqr(&x), &ratio) {
                return None;
            }
        }
        let x_plain = f.from_mont(&x);
        let x_is_zero = x_plain.is_zero();
        let mut x_parity = 0u32;
        if x_plain.limbs.len() > 0 {
            x_parity = x_plain.limbs[0] & 1;
        }
        if x_is_zero && sign == 1 {
            return None;
        }
        if (x_parity as u8) != sign {
            x = f.neg(&x);
        }
        let t = f.mul(&x, &y);
        return Some(Point { x, y, z: one, t });
    }

    /// is_small_order reports whether 8 * p is the identity.
    pub(crate) fn is_small_order(&self, p: &Point) -> bool {
        let mut q = self.point_double(p);
        q = self.point_double(&q);
        q = self.point_double(&q);
        return self.is_identity(&q);
    }
}

/// ed25519_verify verifies an Ed25519 signature over `msg` under the 32-byte public key `pub_key`.
pub(crate) fn ed25519_verify(pub_key: &[u8], msg: &[u8], sig: &[u8]) -> bool {
    return ed25519_verify_ex(pub_key, msg, sig, false);
}

///
pub(crate) fn ed25519_verify_ex(
    pub_key: &[u8],
    msg: &[u8],
    sig: &[u8],
    allow_small_order_a: bool,
) -> bool {
    if pub_key.len() != 32 || sig.len() != 64 {
        return false;
    }
    let c = curve();
    let a_opt = c.point_set_bytes(pub_key);
    let a;
    match a_opt {
        Some(v) => a = v,
        None => return false,
    }
    if !allow_small_order_a && c.is_small_order(&a) {
        return false;
    }
    let s_big = BigUint::from_le_bytes(&sig[32..64]);
    if s_big.cmp_big(&c.l) != Ordering::Less {
        return false;
    }
    let r_opt = c.point_set_bytes(&sig[0..32]);
    let r;
    match r_opt {
        Some(v) => r = v,
        None => return false,
    }

    let mut h_bytes = [0u8; 64];
    {
        let mut ctx = Sha2_512::init_512();
        ctx.update(&sig[0..32]);
        ctx.update(pub_key);
        ctx.update(msg);
        ctx.finalize(&mut h_bytes);
    }
    let h_big = BigUint::from_le_bytes_mod(&h_bytes, &c.l);
    let g = c.generator();
    let sb = c.point_scalar_mul(&s_big, &g);
    let ha = c.point_scalar_mul(&h_big, &a);
    let neg_r = c.point_neg(&r);
    let neg_ha = c.point_neg(&ha);
    let v = c.point_add(&sb, &neg_r);
    let v = c.point_add(&v, &neg_ha);
    return c.is_small_order(&v);
}
