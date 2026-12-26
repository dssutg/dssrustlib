/// Big_Int is a fixed-capacity unsigned big-endian byte buffer with a used length.
#[derive(Clone, Copy)]
pub(crate) struct Big_Int<const N: usize> {
    /// v holds the big-endian magnitude bytes; only v[..v_len] are used.
    pub(crate) v: [u8; N],
    /// v_len is the number of leading significant bytes in v.
    pub(crate) v_len: usize,
}

impl<const N: usize> Default for Big_Int<N> {
    fn default() -> Big_Int<N> {
        return Big_Int {
            v: [0u8; N],
            v_len: 0,
        };
    }
}

/// Modulus is a big integer sized for a full RSA modulus.
pub(crate) type Modulus = Big_Int<512>;
/// Factor is a big integer sized for one RSA prime factor.
pub(crate) type Factor = Big_Int<260>;

fn trim_leading_zeroes(b: &[u8]) -> &[u8] {
    let mut off: usize = 0;
    while off < b.len() && b[off] == 0 {
        off += 1;
    }
    return &b[off..];
}

/// modulus_set_bytes decodes a big-endian modulus, rejecting zero or oversized values.
pub(crate) fn modulus_set_bytes(n: &mut Modulus, b: &[u8]) -> bool {
    let b_ = trim_leading_zeroes(b);
    let b_len = b_.len();
    if b_len > n.v.len() || b_len == 0 {
        return false;
    }
    let mut i: usize = 0;
    while i < b_len {
        n.v[i] = b_[i];
        i += 1;
    }
    n.v_len = b_len;
    return true;
}

/// modulus_set copies other into n.
pub(crate) fn modulus_set(n: &mut Modulus, other: &Modulus) {
    let mut i: usize = 0;
    while i < n.v.len() {
        n.v[i] = other.v[i];
        i += 1;
    }
    n.v_len = other.v_len;
    return;
}

/// modulus_bytes returns the active bytes of n.
pub(crate) fn modulus_bytes(n: &Modulus) -> &[u8] {
    return &n.v[..n.v_len];
}

/// modulus_len returns the number of significant bytes in n.
pub(crate) fn modulus_len(n: &Modulus) -> usize {
    return n.v_len;
}

/// modulus_copyout copies n into dst (when nonzero length) and returns the number of bytes that are (or would be) copied.
pub(crate) fn modulus_copyout(n: &Modulus, dst: &mut [u8]) -> usize {
    let n_len = modulus_len(n);
    if n_len == 0 {
        return n_len;
    }
    if !dst.is_empty() {
        assert!(dst.len() >= n_len, "crypto/rsa: insufficent buffer size");
        let src = modulus_bytes(n);
        let mut i: usize = 0;
        while i < n_len {
            dst[i] = src[i];
            i += 1;
        }
    }
    return n_len;
}

/// modulus_is_odd reports whether n is odd.
pub(crate) fn modulus_is_odd(n: &Modulus) -> bool {
    if n.v_len == 0 || (n.v[n.v_len - 1] & 1) == 0 {
        return false;
    }
    return true;
}

/// factor_set_bytes decodes a big-endian factor, rejecting zero or oversized values.
pub(crate) fn factor_set_bytes(n: &mut Factor, b: &[u8]) -> bool {
    let b_ = trim_leading_zeroes(b);
    let b_len = b_.len();
    if b_len > n.v.len() || b_len == 0 {
        return false;
    }
    let mut i: usize = 0;
    while i < b_len {
        n.v[i] = b_[i];
        i += 1;
    }
    n.v_len = b_len;
    return true;
}

/// factor_set copies other into n.
pub(crate) fn factor_set(n: &mut Factor, other: &Factor) {
    let mut i: usize = 0;
    while i < n.v.len() {
        n.v[i] = other.v[i];
        i += 1;
    }
    n.v_len = other.v_len;
    return;
}

/// factor_bytes returns the active bytes of n.
pub(crate) fn factor_bytes(n: &Factor) -> &[u8] {
    return &n.v[..n.v_len];
}

/// factor_bytes_mut returns the active bytes of n mutably.
pub(crate) fn factor_bytes_mut(n: &mut Factor) -> &mut [u8] {
    let len = n.v_len;
    return &mut n.v[..len];
}

/// factor_len returns the number of significant bytes in n.
pub(crate) fn factor_len(n: &Factor) -> usize {
    return n.v_len;
}

/// factor_copyout copies n into dst (when nonzero length) and returns the number of bytes that are (or would be) copied.
pub(crate) fn factor_copyout(n: &Factor, dst: &mut [u8]) -> usize {
    let n_len = factor_len(n);
    if n_len == 0 {
        return n_len;
    }
    if !dst.is_empty() {
        assert!(dst.len() >= n_len, "crypto/rsa: insufficent buffer size");
        let src = factor_bytes(n);
        let mut i: usize = 0;
        while i < n_len {
            dst[i] = src[i];
            i += 1;
        }
    }
    return n_len;
}
