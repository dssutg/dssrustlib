//! Unsigned big integers and Montgomery modular arithmetic used by the inlined RSA/ECDSA/Ed25519 verifiers.
//! The arithmetic is exact; performance is sufficient for certificate verification.

use std::cmp::Ordering;

/// BigUint is an arbitrary-precision unsigned integer stored little-endian in 32-bit limbs with no trailing zero limbs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BigUint {
    /// limbs holds base-2^32 digits, least significant first.
    pub limbs: Vec<u32>,
}

impl BigUint {
    /// zero returns the integer 0.
    pub(crate) fn zero() -> BigUint {
        return BigUint { limbs: Vec::new() };
    }

    /// from_u64 builds a BigUint from a u64.
    pub(crate) fn from_u64(mut v: u64) -> BigUint {
        let mut limbs: Vec<u32> = Vec::new();
        if v == 0 {
            return BigUint { limbs };
        }
        while v != 0 {
            limbs.push((v & 0xffff_ffff) as u32);
            v >>= 32;
        }
        return BigUint { limbs };
    }

    /// from_be_bytes decodes a big-endian unsigned byte string.
    pub(crate) fn from_be_bytes(b: &[u8]) -> BigUint {
        let mut start = 0usize;
        while start < b.len() && b[start] == 0 {
            start += 1;
        }
        let mut limbs: Vec<u32> = Vec::with_capacity((b.len() - start + 3) / 4);
        let mut end = b.len();
        while end > start {
            let begin;
            if end >= start + 4 {
                begin = end - 4;
            } else {
                begin = start;
            }
            let mut v: u32 = 0;
            let mut i = begin;
            while i < end {
                v = (v << 8) | (b[i] as u32);
                i += 1;
            }
            limbs.push(v);
            end = begin;
        }
        let mut out = BigUint { limbs };
        out.trim();
        return out;
    }

    /// from_le_bytes decodes a little-endian unsigned byte string.
    pub(crate) fn from_le_bytes(b: &[u8]) -> BigUint {
        let mut limbs: Vec<u32> = Vec::with_capacity((b.len() + 3) / 4);
        let mut i = 0usize;
        while i < b.len() {
            let mut v: u32 = 0;
            let mut j = 0usize;
            while j < 4 && i + j < b.len() {
                v |= (b[i + j] as u32) << (8 * j);
                j += 1;
            }
            limbs.push(v);
            i += 4;
        }
        let mut out = BigUint { limbs };
        out.trim();
        return out;
    }

    fn trim(&mut self) {
        while !self.limbs.is_empty() && self.limbs[self.limbs.len() - 1] == 0 {
            self.limbs.pop();
        }
        return;
    }

    /// is_zero reports whether self is 0.
    pub(crate) fn is_zero(&self) -> bool {
        return self.limbs.is_empty();
    }

    /// bit_len returns the exact bit length.
    pub(crate) fn bit_len(&self) -> usize {
        if self.limbs.is_empty() {
            return 0;
        }
        let mut v = self.limbs[self.limbs.len() - 1];
        let mut n = 0usize;
        while v != 0 {
            n += 1;
            v >>= 1;
        }
        return (self.limbs.len() - 1) * 32 + n;
    }

    /// is_odd reports whether the low bit is set.
    pub(crate) fn is_odd(&self) -> bool {
        if self.limbs.is_empty() {
            return false;
        }
        return self.limbs[0] & 1 != 0;
    }

    /// cmp_big compares two BigUints.
    pub(crate) fn cmp_big(&self, other: &BigUint) -> Ordering {
        if self.limbs.len() != other.limbs.len() {
            if self.limbs.len() < other.limbs.len() {
                return Ordering::Less;
            }
            return Ordering::Greater;
        }
        let mut i = self.limbs.len();
        while i > 0 {
            i -= 1;
            if self.limbs[i] != other.limbs[i] {
                if self.limbs[i] < other.limbs[i] {
                    return Ordering::Less;
                }
                return Ordering::Greater;
            }
        }
        return Ordering::Equal;
    }

    /// add returns self + other.
    pub(crate) fn add(&self, other: &BigUint) -> BigUint {
        let n = std::cmp::max(self.limbs.len(), other.limbs.len());
        let mut out: Vec<u32> = Vec::with_capacity(n + 1);
        let mut carry: u64 = 0;
        let mut i = 0usize;
        while i < n {
            let av = if i < self.limbs.len() {
                self.limbs[i]
            } else {
                0
            };
            let bv = if i < other.limbs.len() {
                other.limbs[i]
            } else {
                0
            };
            let s = av as u64 + bv as u64 + carry;
            out.push(s as u32);
            carry = s >> 32;
            i += 1;
        }
        if carry != 0 {
            out.push(carry as u32);
        }
        let mut r = BigUint { limbs: out };
        r.trim();
        return r;
    }

    /// sub returns self - other, requiring self >= other.
    pub(crate) fn sub(&self, other: &BigUint) -> BigUint {
        assert!(
            self.cmp_big(other) != Ordering::Less,
            "bigint: negative subtraction"
        );
        let mut out: Vec<u32> = Vec::with_capacity(self.limbs.len());
        let mut borrow: i64 = 0;
        let mut i = 0usize;
        while i < self.limbs.len() {
            let av = self.limbs[i] as i64;
            let bv = if i < other.limbs.len() {
                other.limbs[i] as i64
            } else {
                0
            };
            let mut d = av - bv - borrow;
            if d < 0 {
                d += 1i64 << 32;
                borrow = 1;
            } else {
                borrow = 0;
            }
            out.push(d as u32);
            i += 1;
        }
        let mut r = BigUint { limbs: out };
        r.trim();
        return r;
    }

    /// mul returns self * other.
    pub(crate) fn mul(&self, other: &BigUint) -> BigUint {
        if self.is_zero() || other.is_zero() {
            return BigUint::zero();
        }
        let na = self.limbs.len();
        let nb = other.limbs.len();
        let mut out: Vec<u32> = vec![0u32; na + nb];
        let mut i = 0usize;
        while i < na {
            let mut carry: u64 = 0;
            let mut j = 0usize;
            while j < nb {
                let cur = out[i + j] as u64 + self.limbs[i] as u64 * other.limbs[j] as u64 + carry;
                out[i + j] = cur as u32;
                carry = cur >> 32;
                j += 1;
            }
            let mut k = i + nb;
            let mut c = carry;
            while c != 0 {
                let cur = out[k] as u64 + c;
                out[k] = cur as u32;
                c = cur >> 32;
                k += 1;
            }
            i += 1;
        }
        let mut r = BigUint { limbs: out };
        r.trim();
        return r;
    }

    /// shl1 returns self * 2.
    pub(crate) fn shl1(&self) -> BigUint {
        let mut out: Vec<u32> = Vec::with_capacity(self.limbs.len() + 1);
        let mut carry: u32 = 0;
        let mut i = 0usize;
        while i < self.limbs.len() {
            let v = self.limbs[i];
            out.push((v << 1) | carry);
            carry = v >> 31;
            i += 1;
        }
        if carry != 0 {
            out.push(carry);
        }
        let mut r = BigUint { limbs: out };
        r.trim();
        return r;
    }

    fn add_bit0(&mut self, bit: u32) {
        if bit == 0 {
            return;
        }
        if self.limbs.is_empty() {
            self.limbs.push(1);
            return;
        }
        let mut i = 0usize;
        let mut carry = bit;
        while carry != 0 && i < self.limbs.len() {
            let s = self.limbs[i] as u64 + carry as u64;
            self.limbs[i] = s as u32;
            carry = (s >> 32) as u32;
            i += 1;
        }
        if carry != 0 {
            self.limbs.push(carry);
        }
        return;
    }

    /// from_be_bytes_mod decodes a big-endian byte string modulo `modulus`.
    pub(crate) fn from_be_bytes_mod(b: &[u8], modulus: &BigUint) -> BigUint {
        let mut rem = BigUint::zero();
        let mut i = 0usize;
        while i < b.len() {
            let byte = b[i];
            let mut j = 7i32;
            while j >= 0 {
                rem = rem.shl1();
                let bit = ((byte >> j) & 1) as u32;
                rem.add_bit0(bit);
                if rem.cmp_big(modulus) != Ordering::Less {
                    rem = rem.sub(modulus);
                }
                j -= 1;
            }
            i += 1;
        }
        return rem;
    }

    /// shl_bits returns self shifted left by `bits`.
    pub(crate) fn shl_bits(&self, bits: usize) -> BigUint {
        let limb_shift = bits / 32;
        let bit_shift = bits % 32;
        let mut out = vec![0u32; self.limbs.len() + limb_shift + 1];
        let mut i = 0usize;
        while i < self.limbs.len() {
            let v = self.limbs[i] as u64;
            out[i + limb_shift] |= (v << bit_shift) as u32;
            if bit_shift != 0 {
                out[i + limb_shift + 1] |= (v >> (32 - bit_shift)) as u32;
            }
            i += 1;
        }
        let mut r = BigUint { limbs: out };
        r.trim();
        return r;
    }

    /// shr_bits returns self shifted right by `bits`.
    pub(crate) fn shr_bits(&self, bits: usize) -> BigUint {
        let limb_shift = bits / 32;
        let bit_shift = bits % 32;
        if limb_shift >= self.limbs.len() {
            return BigUint::zero();
        }
        let n = self.limbs.len() - limb_shift;
        let mut out = vec![0u32; n];
        let mut i = 0usize;
        while i < n {
            let lo = self.limbs[i + limb_shift] as u64;
            let mut v = lo >> bit_shift;
            if bit_shift != 0 && i + limb_shift + 1 < self.limbs.len() {
                let hi = self.limbs[i + limb_shift + 1] as u64;
                v |= hi << (32 - bit_shift);
            }
            out[i] = v as u32;
            i += 1;
        }
        let mut r = BigUint { limbs: out };
        r.trim();
        return r;
    }

    /// from_le_bytes_mod decodes a little-endian byte string modulo `modulus`.
    pub(crate) fn from_le_bytes_mod(b: &[u8], modulus: &BigUint) -> BigUint {
        if b.is_empty() {
            return BigUint::zero();
        }
        let mut rev = vec![0u8; b.len()];
        let mut i = 0usize;
        while i < b.len() {
            rev[i] = b[b.len() - 1 - i];
            i += 1;
        }
        return BigUint::from_be_bytes_mod(&rev, modulus);
    }

    /// to_be_bytes returns the minimal big-endian encoding (empty for 0).
    pub(crate) fn to_be_bytes(&self) -> Vec<u8> {
        if self.is_zero() {
            return Vec::new();
        }
        let n = self.limbs.len() * 4;
        let mut bytes = vec![0u8; n];
        let mut i = 0usize;
        while i < self.limbs.len() {
            let v = self.limbs[i];
            let off = n - 4 * (i + 1);
            bytes[off] = (v >> 24) as u8;
            bytes[off + 1] = (v >> 16) as u8;
            bytes[off + 2] = (v >> 8) as u8;
            bytes[off + 3] = v as u8;
            i += 1;
        }
        let mut start = 0usize;
        while start < bytes.len() && bytes[start] == 0 {
            start += 1;
        }
        return bytes[start..].to_vec();
    }

    /// to_be_bytes_fixed returns a big-endian encoding padded on the left to exactly `len` bytes.
    pub(crate) fn to_be_bytes_fixed(&self, len: usize) -> Vec<u8> {
        let raw = self.to_be_bytes();
        let mut out = vec![0u8; len];
        if raw.len() >= len {
            let src_off = raw.len() - len;
            let mut i = 0usize;
            while i < len {
                out[i] = raw[src_off + i];
                i += 1;
            }
            return out;
        }
        let off = len - raw.len();
        let mut i = 0usize;
        while i < raw.len() {
            out[off + i] = raw[i];
            i += 1;
        }
        return out;
    }

    /// to_le_bytes_fixed returns a little-endian encoding padded on the right to exactly `len` bytes.
    pub(crate) fn to_le_bytes_fixed(&self, len: usize) -> Vec<u8> {
        let raw = self.to_be_bytes();
        let mut out = vec![0u8; len];
        let mut i = 0usize;
        while i < raw.len() && i < len {
            out[i] = raw[raw.len() - 1 - i];
            i += 1;
        }
        return out;
    }
}

fn limbs_trimmed(limbs: &[u32]) -> Vec<u32> {
    let mut n = limbs.len();
    while n > 0 && limbs[n - 1] == 0 {
        n -= 1;
    }
    return limbs[..n].to_vec();
}

fn limbs_cmp(a: &[u32], b: &[u32]) -> Ordering {
    let na = limbs_trimmed(a);
    let nb = limbs_trimmed(b);
    if na.len() != nb.len() {
        if na.len() < nb.len() {
            return Ordering::Less;
        }
        return Ordering::Greater;
    }
    let mut i = na.len();
    while i > 0 {
        i -= 1;
        if na[i] != nb[i] {
            if na[i] < nb[i] {
                return Ordering::Less;
            }
            return Ordering::Greater;
        }
    }
    return Ordering::Equal;
}

fn limbs_sub(a: &[u32], b: &[u32], k: usize) -> Vec<u32> {
    let mut out = vec![0u32; k];
    let mut borrow: i64 = 0;
    let mut i = 0usize;
    while i < k {
        let av = a[i] as i64;
        let bv = if i < b.len() { b[i] as i64 } else { 0 };
        let mut d = av - bv - borrow;
        if d < 0 {
            d += 1i64 << 32;
            borrow = 1;
        } else {
            borrow = 0;
        }
        out[i] = d as u32;
        i += 1;
    }
    return out;
}

/// Mont is a Montgomery multiplication context for an odd modulus.
#[derive(Clone, Debug)]
pub(crate) struct Mont {
    /// k is the number of 32-bit limbs in the modulus.
    pub k: usize,
    /// m is the modulus in little-endian limbs (length k).
    pub m: Vec<u32>,
    /// n0inv is -m[0]^(-1) mod 2^32.
    pub n0inv: u32,
    /// r2 is R^2 mod m in little-endian limbs (length k).
    pub r2: Vec<u32>,
    /// one is R mod m in Montgomery form (length k).
    pub one: Vec<u32>,
    /// modulus_big is the modulus as a BigUint.
    pub modulus_big: BigUint,
    /// exp_inv is m - 2 encoded big-endian, for Fermat inversion.
    pub exp_inv_be: Vec<u8>,
}

impl Mont {
    /// new builds a Montgomery context for an odd modulus.
    pub(crate) fn new(modulus: &BigUint) -> Mont {
        assert!(modulus.is_odd(), "bigint: modulus must be odd");
        let k = modulus.limbs.len();
        let m = modulus.limbs.clone();
        let m0 = m[0];
        let mut inv = m0;
        let mut i = 0usize;
        while i < 5 {
            inv = inv.wrapping_mul(2u32.wrapping_sub(m0.wrapping_mul(inv)));
            i += 1;
        }
        let n0inv = 0u32.wrapping_sub(inv);

        let mut one_big = BigUint::from_u64(1);
        i = 0;
        while i < 32 * k {
            one_big = one_big.shl1();
            if one_big.cmp_big(modulus) != Ordering::Less {
                one_big = one_big.sub(modulus);
            }
            i += 1;
        }
        let one = Mont::pad_limbs(&one_big, k);

        let mut r2_big = one_big.clone();
        i = 0;
        while i < 32 * k {
            r2_big = r2_big.shl1();
            if r2_big.cmp_big(modulus) != Ordering::Less {
                r2_big = r2_big.sub(modulus);
            }
            i += 1;
        }
        let r2 = Mont::pad_limbs(&r2_big, k);

        let mut minus_two = modulus.clone();
        if minus_two.cmp_big(&BigUint::from_u64(2)) == Ordering::Less {
            minus_two = BigUint::zero();
        } else {
            minus_two = minus_two.sub(&BigUint::from_u64(2));
        }
        let exp_inv_be = minus_two.to_be_bytes();

        return Mont {
            k,
            m,
            n0inv,
            r2,
            one,
            modulus_big: modulus.clone(),
            exp_inv_be,
        };
    }

    fn pad_limbs(v: &BigUint, k: usize) -> Vec<u32> {
        let mut out = vec![0u32; k];
        let mut i = 0usize;
        while i < v.limbs.len() && i < k {
            out[i] = v.limbs[i];
            i += 1;
        }
        return out;
    }

    /// zero returns the additive identity in Montgomery form.
    pub(crate) fn zero(&self) -> Vec<u32> {
        return vec![0u32; self.k];
    }

    /// one returns 1 in Montgomery form.
    pub(crate) fn one(&self) -> Vec<u32> {
        return self.one.clone();
    }

    /// is_zero reports whether a Montgomery-domain value is zero.
    pub(crate) fn is_zero(&self, a: &[u32]) -> bool {
        let mut i = 0usize;
        while i < self.k {
            if a[i] != 0 {
                return false;
            }
            i += 1;
        }
        return true;
    }

    /// equal reports whether two Montgomery-domain values are equal.
    pub(crate) fn equal(&self, a: &[u32], b: &[u32]) -> bool {
        let mut i = 0usize;
        while i < self.k {
            if a[i] != b[i] {
                return false;
            }
            i += 1;
        }
        return true;
    }

    /// add returns a + b in Montgomery form.
    pub(crate) fn add(&self, a: &[u32], b: &[u32]) -> Vec<u32> {
        let mut out = vec![0u32; self.k];
        let mut carry: u64 = 0;
        let mut i = 0usize;
        while i < self.k {
            let s = a[i] as u64 + b[i] as u64 + carry;
            out[i] = s as u32;
            carry = s >> 32;
            i += 1;
        }
        if carry != 0 || limbs_cmp(&out, &self.m) != Ordering::Less {
            out = limbs_sub(&out, &self.m, self.k);
        }
        return out;
    }

    /// sub returns a - b in Montgomery form.
    pub(crate) fn sub(&self, a: &[u32], b: &[u32]) -> Vec<u32> {
        let mut out = vec![0u32; self.k];
        let mut borrow: i64 = 0;
        let mut i = 0usize;
        while i < self.k {
            let mut d = a[i] as i64 - b[i] as i64 - borrow;
            if d < 0 {
                d += 1i64 << 32;
                borrow = 1;
            } else {
                borrow = 0;
            }
            out[i] = d as u32;
            i += 1;
        }
        if borrow != 0 {
            let mut carry: u64 = 0;
            i = 0;
            while i < self.k {
                let s = out[i] as u64 + self.m[i] as u64 + carry;
                out[i] = s as u32;
                carry = s >> 32;
                i += 1;
            }
        }
        return out;
    }

    /// neg returns -a in Montgomery form.
    pub(crate) fn neg(&self, a: &[u32]) -> Vec<u32> {
        if self.is_zero(a) {
            return self.zero();
        }
        return limbs_sub(&self.m, a, self.k);
    }

    /// mul returns a * b in Montgomery form (Montgomery reduction).
    pub(crate) fn mul(&self, a: &[u32], b: &[u32]) -> Vec<u32> {
        let k = self.k;
        let mut t = vec![0u32; 2 * k + 2];
        let mut i = 0usize;
        while i < k {
            let mut carry: u64 = 0;
            let mut j = 0usize;
            while j < k {
                let cur = t[i + j] as u64 + a[i] as u64 * b[j] as u64 + carry;
                t[i + j] = cur as u32;
                carry = cur >> 32;
                j += 1;
            }
            let mut idx = i + k;
            let mut c = carry;
            while c != 0 {
                let cur = t[idx] as u64 + c;
                t[idx] = cur as u32;
                c = cur >> 32;
                idx += 1;
            }
            i += 1;
        }
        i = 0;
        while i < k {
            let u = t[i].wrapping_mul(self.n0inv);
            let mut carry: u64 = 0;
            let mut j = 0usize;
            while j < k {
                let cur = t[i + j] as u64 + u as u64 * self.m[j] as u64 + carry;
                t[i + j] = cur as u32;
                carry = cur >> 32;
                j += 1;
            }
            let mut idx = i + k;
            let mut c = carry;
            while c != 0 {
                let cur = t[idx] as u64 + c;
                t[idx] = cur as u32;
                c = cur >> 32;
                idx += 1;
            }
            i += 1;
        }
        let mut out = vec![0u32; k];
        i = 0;
        while i < k {
            out[i] = t[k + i];
            i += 1;
        }
        let extra = t[2 * k];
        if extra != 0 || limbs_cmp(&out, &self.m) != Ordering::Less {
            out = limbs_sub(&out, &self.m, k);
        }
        return out;
    }

    /// sqr returns a^2 in Montgomery form.
    pub(crate) fn sqr(&self, a: &[u32]) -> Vec<u32> {
        return self.mul(a, a);
    }

    /// to_mont converts a canonical BigUint (< modulus) to Montgomery form.
    pub(crate) fn to_mont(&self, x: &BigUint) -> Vec<u32> {
        let padded = Mont::pad_limbs(x, self.k);
        return self.mul(&padded, &self.r2);
    }

    /// to_mont_bytes reduces big-endian bytes modulo the modulus and converts the result to Montgomery form.
    pub(crate) fn to_mont_bytes(&self, b: &[u8]) -> Vec<u32> {
        let reduced = BigUint::from_be_bytes_mod(b, &self.modulus_big);
        return self.to_mont(&reduced);
    }

    /// from_mont converts a Montgomery-domain value back to a canonical BigUint.
    pub(crate) fn from_mont(&self, a: &[u32]) -> BigUint {
        let mut one_plain = vec![0u32; self.k];
        one_plain[0] = 1;
        let limbs = self.mul(a, &one_plain);
        let mut out = BigUint { limbs };
        out.trim();
        return out;
    }

    /// from_mont_bytes converts a Montgomery value to fixed-length big-endian bytes.
    pub(crate) fn from_mont_bytes(&self, a: &[u32], len: usize) -> Vec<u8> {
        let v = self.from_mont(a);
        return v.to_be_bytes_fixed(len);
    }

    /// pow computes base^exp in Montgomery form, with exp big-endian bytes.
    pub(crate) fn pow(&self, base: &[u32], exp_be: &[u8]) -> Vec<u32> {
        let mut result = self.one();
        let mut i = 0usize;
        while i < exp_be.len() {
            let byte = exp_be[i];
            let mut j = 7i32;
            while j >= 0 {
                result = self.sqr(&result);
                if ((byte >> j) & 1) != 0 {
                    result = self.mul(&result, base);
                }
                j -= 1;
            }
            i += 1;
        }
        return result;
    }

    /// inv computes a^(m-2) in Montgomery form (Fermat inversion).
    pub(crate) fn inv(&self, a: &[u32]) -> Vec<u32> {
        let exp = self.exp_inv_be.clone();
        return self.pow(a, &exp);
    }
}
