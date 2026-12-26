//! Fixed-width multi-limb helpers shared by the secp256r1/secp384r1 field and scalar backends: schoolbook Montgomery multiplication, limb add/sub, constant-time selection, and big-endian decoding/reduction.
//! All reductions and selects are branchless with respect to secret limb values.

/// Subtract `b` from `a` limb-wise, returning the final borrow (0 or 1).
pub fn sub_limbs(a: &[u64], b: &[u64], out: &mut [u64]) -> u64 {
    let n: usize = a.len();
    let mut borrow: u64 = 0;
    let mut i: usize = 0;
    while i < n {
        let lhs: u128 = (a[i] as u128) + (1u128 << 64) - (b[i] as u128) - (borrow as u128);
        out[i] = lhs as u64;
        borrow = 1 - (((lhs >> 64) as u64) & 1);
        i += 1;
    }
    return borrow;
}

/// Add `a` and `b` limb-wise, returning the final carry (0 or 1).
pub fn add_limbs(a: &[u64], b: &[u64], out: &mut [u64]) -> u64 {
    let n: usize = a.len();
    let mut carry: u64 = 0;
    let mut i: usize = 0;
    while i < n {
        let sum: u128 = (a[i] as u128) + (b[i] as u128) + (carry as u128);
        out[i] = sum as u64;
        carry = (sum >> 64) as u64;
        i += 1;
    }
    return carry;
}

/// Constant-time select: ctrl == 1 selects `b`, ctrl == 0 selects `a`.
pub fn select_limbs(a: &[u64], b: &[u64], ctrl: u64, out: &mut [u64]) {
    let n: usize = a.len();
    let mask: u64 = 0u64.wrapping_sub(ctrl & 1);
    let mut i: usize = 0;
    while i < n {
        out[i] = (mask & b[i]) | ((!mask) & a[i]);
        i += 1;
    }
    return;
}

/// Return true when a < b, computed via subtraction borrow.
pub fn limbs_lt(a: &[u64], b: &[u64]) -> bool {
    let n: usize = a.len();
    let mut diff: [u64; 6] = [0u64; 6];
    let borrow: u64 = sub_limbs(a, b, &mut diff[0..n]);
    return borrow == 1;
}

/// Return the bitwise OR of all limbs (0 iff the value is zero).
pub fn limbs_non_zero(a: &[u64]) -> u64 {
    let mut v: u64 = 0;
    let mut i: usize = 0;
    while i < a.len() {
        v |= a[i];
        i += 1;
    }
    return v;
}

/// Return 1 when two limb arrays are equal, 0 otherwise, in constant time.
pub fn limbs_equal_i32(a: &[u64], b: &[u64]) -> i32 {
    let n: usize = a.len();
    let mut v: u64 = 0;
    let mut i: usize = 0;
    while i < n {
        v |= a[i] ^ b[i];
        i += 1;
    }
    let neq: u64 = (v | v.wrapping_neg()) >> 63;
    return (neq ^ 1) as i32;
}

/// Add two values modulo m, handling the carry beyond the n-th limb.
pub fn add_mod(a: &[u64], b: &[u64], m: &[u64], out: &mut [u64]) {
    let n: usize = a.len();
    let mut low: [u64; 6] = [0u64; 6];
    let carry: u64 = add_limbs(&a[0..n], &b[0..n], &mut low[0..n]);
    let mut ext: [u64; 7] = [0u64; 7];
    let mut i: usize = 0;
    while i < n {
        ext[i] = low[i];
        i += 1;
    }
    ext[n] = carry;
    let mut m_ext: [u64; 7] = [0u64; 7];
    i = 0;
    while i < n {
        m_ext[i] = m[i];
        i += 1;
    }
    let mut diff: [u64; 7] = [0u64; 7];
    let borrow: u64 = sub_limbs(&ext[0..n + 1], &m_ext[0..n + 1], &mut diff[0..n + 1]);
    let mask: u64 = 0u64.wrapping_sub(1 - borrow);
    i = 0;
    while i < n {
        out[i] = (diff[i] & mask) | (ext[i] & !mask);
        i += 1;
    }
    return;
}

/// Schoolbook Montgomery multiplication modulo `m` with `n0inv = -m^-1 mod 2^64`.
/// `a`, `b`, `m` and `out` all have the same length n (4 or 6). The arrays must not alias. The returned value is fully reduced modulo m.
pub fn mont_mul(a: &[u64], b: &[u64], m: &[u64], n0inv: u64, out: &mut [u64]) {
    let n: usize = a.len();
    let mut t: [u64; 13] = [0u64; 13];

    let mut i: usize = 0;
    while i < n {
        let ai: u128 = a[i] as u128;
        let mut carry: u128 = 0;
        let mut j: usize = 0;
        while j < n {
            let s: u128 = (t[i + j] as u128) + ai * (b[j] as u128) + carry;
            t[i + j] = s as u64;
            carry = s >> 64;
            j += 1;
        }
        let mut k: usize = i + n;
        while k < 2 * n + 1 {
            let s: u128 = (t[k] as u128) + carry;
            t[k] = s as u64;
            carry = s >> 64;
            k += 1;
        }
        i += 1;
    }

    i = 0;
    while i < n {
        let q: u64 = t[i].wrapping_mul(n0inv);
        let mut carry: u128 = 0;
        let mut j: usize = 0;
        while j < n {
            let idx: usize = i + j;
            let s: u128 = (t[idx] as u128) + (q as u128) * (m[j] as u128) + carry;
            t[idx] = s as u64;
            carry = s >> 64;
            j += 1;
        }
        let mut k: usize = i + n;
        while k < 2 * n + 1 {
            let s: u128 = (t[k] as u128) + carry;
            t[k] = s as u64;
            carry = s >> 64;
            k += 1;
        }
        i += 1;
    }

    let mut ext: [u64; 7] = [0u64; 7];
    i = 0;
    while i < n {
        ext[i] = t[n + i];
        i += 1;
    }
    ext[n] = t[2 * n];
    let mut m_ext: [u64; 7] = [0u64; 7];
    i = 0;
    while i < n {
        m_ext[i] = m[i];
        i += 1;
    }
    let mut diff: [u64; 7] = [0u64; 7];
    let borrow: u64 = sub_limbs(&ext[0..n + 1], &m_ext[0..n + 1], &mut diff[0..n + 1]);
    let mask: u64 = 0u64.wrapping_sub(1 - borrow);
    i = 0;
    while i < n {
        out[i] = (diff[i] & mask) | (ext[i] & !mask);
        i += 1;
    }
    return;
}

/// Convert a canonical ordinary value to Montgomery representation.
pub fn to_montgomery(a: &[u64], r2: &[u64], m: &[u64], n0inv: u64, out: &mut [u64]) {
    mont_mul(a, r2, m, n0inv, out);
    return;
}

/// Convert a Montgomery value back to ordinary canonical representation.
pub fn from_montgomery(a: &[u64], m: &[u64], n0inv: u64, out: &mut [u64]) {
    let n: usize = m.len();
    let mut one: [u64; 6] = [0u64; 6];
    one[0] = 1;
    mont_mul(a, &one[0..n], m, n0inv, out);
    return;
}

/// Decode big-endian bytes into exactly `out.len()` little-endian limbs.
pub fn parse_be_limbs(input: &[u8], out: &mut [u64]) {
    let n: usize = out.len();
    assert!(input.len() == n * 8, "invalid big-endian limb buffer size");
    let mut i: usize = 0;
    while i < n {
        let mut v: u64 = 0;
        let mut j: usize = 0;
        while j < 8 {
            let pos: usize = input.len() - 1 - (i * 8 + j);
            v |= (input[pos] as u64) << (j * 8);
            j += 1;
        }
        out[i] = v;
        i += 1;
    }
    return;
}

/// Encode little-endian limbs as big-endian bytes.
pub fn write_be_limbs(out: &mut [u8], limbs: &[u64]) {
    let n: usize = limbs.len();
    assert!(out.len() == n * 8, "invalid big-endian limb buffer size");
    let mut i: usize = 0;
    while i < n {
        let v: u64 = limbs[i];
        let mut j: usize = 0;
        while j < 8 {
            let pos: usize = out.len() - 1 - (i * 8 + j);
            out[pos] = ((v >> (j * 8)) & 0xff) as u8;
            j += 1;
        }
        i += 1;
    }
    return;
}

/// Reduce an arbitrary big-endian byte string modulo m, in constant time with respect to the input bits. Writes canonical little-endian limbs.
pub fn reduce_mod_be(input: &[u8], m: &[u64], out: &mut [u64]) {
    let n: usize = m.len();
    assert!(out.len() >= n, "invalid reduction output size");
    let mut rem: [u64; 7] = [0u64; 7];
    let mut m_ext: [u64; 7] = [0u64; 7];
    let mut diff: [u64; 7] = [0u64; 7];
    let mut i: usize = 0;
    while i < n {
        m_ext[i] = m[i];
        i += 1;
    }
    m_ext[n] = 0;

    let mut byte_index: usize = 0;
    while byte_index < input.len() {
        let byte: u8 = input[byte_index];
        let mut bit_index: i32 = 7;
        while bit_index >= 0 {
            let bit: u64 = ((byte >> bit_index) & 1) as u64;
            let mut carry: u64 = bit;
            let mut k: usize = 0;
            while k < n + 1 {
                let next_carry: u64 = rem[k] >> 63;
                rem[k] = (rem[k] << 1) | carry;
                carry = next_carry;
                k += 1;
            }
            let borrow: u64 = sub_limbs(&rem[0..n + 1], &m_ext[0..n + 1], &mut diff[0..n + 1]);
            let mask: u64 = 0u64.wrapping_sub(1 - borrow);
            k = 0;
            while k < n + 1 {
                rem[k] = (diff[k] & mask) | (rem[k] & !mask);
                k += 1;
            }
            bit_index -= 1;
        }
        byte_index += 1;
    }

    i = 0;
    while i < n {
        out[i] = rem[i];
        i += 1;
    }
    return;
}

/// Return true when an exact-width big-endian value is strictly less than m.
pub fn bytes_lt_mod_be(input: &[u8], m: &[u64]) -> bool {
    let n: usize = m.len();
    assert!(input.len() == n * 8, "invalid big-endian comparison size");
    let mut limbs: [u64; 6] = [0u64; 6];
    parse_be_limbs(input, &mut limbs[0..n]);
    return limbs_lt(&limbs[0..n], m);
}
