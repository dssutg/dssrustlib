use crate::crypto_util;
use crate::rng;
use crate::rsa_int;
use crate::rsa_int::Big_Int;
use crate::rsa_sig_pkcs1::pkcs1_sig_selftest;
use crate::subtle;

/// Minimum size for an RSA modulus (in bits).
pub const MODULUS_MIN_SIZE: usize = 1024;
/// Maximum size for an RSA modulus (in bits).
pub const MODULUS_MAX_SIZE: usize = 4096;
/// Maximum size for an RSA public exponent (in bits).
pub const EXPONENT_MAX_SIZE: usize = 32;
/// Maximum size for an RSA factor (in bits).
pub const FACTOR_MAX_SIZE: usize = (MODULUS_MAX_SIZE + 64) >> 1;
/// Default size for an RSA key (in bits).
pub const DEFAULT_MODULUS_SIZE: usize = 2048;
pub(crate) const PUBLIC_EXPONENT: u32 = 65537;

/// Modulus is an RSA modulus big integer.
pub(crate) type Modulus = rsa_int::Modulus;
/// Factor is one RSA prime factor big integer.
pub(crate) type Factor = rsa_int::Factor;

/// Private_Key is an RSA private key.
#[derive(Clone, Copy)]
pub struct Private_Key {
    /// _pub_key is the public component (n, e).
    pub(crate) _pub_key: Public_Key,
    /// _d is the private exponent d.
    pub(crate) _d: Modulus,
    /// _p is the first prime factor p.
    pub(crate) _p: Factor,
    /// _q is the second prime factor q.
    pub(crate) _q: Factor,
    /// _dp is d % (p - 1).
    pub(crate) _dp: Factor,
    /// _dq is d % (q - 1).
    pub(crate) _dq: Factor,
    /// _iq is q^(-1) mod p.
    pub(crate) _iq: Factor,
    /// _is_initialized is true when the key holds a valid key.
    pub(crate) _is_initialized: bool,
}

impl Default for Private_Key {
    fn default() -> Private_Key {
        return Private_Key {
            _pub_key: Public_Key::default(),
            _d: Big_Int::default(),
            _p: Big_Int::default(),
            _q: Big_Int::default(),
            _dp: Big_Int::default(),
            _dq: Big_Int::default(),
            _iq: Big_Int::default(),
            _is_initialized: false,
        };
    }
}

/// Public_Key is an RSA public key.
#[derive(Clone, Copy)]
pub struct Public_Key {
    /// _n is the public modulus n.
    pub(crate) _n: Modulus,
    /// _e is the public exponent e.
    pub(crate) _e: u32,
    /// _is_initialized is true when the key holds a valid key.
    pub(crate) _is_initialized: bool,
}

impl Default for Public_Key {
    fn default() -> Public_Key {
        return Public_Key {
            _n: Big_Int::default(),
            _e: 0,
            _is_initialized: false,
        };
    }
}

///
pub trait Key {
    /// key_is_initialized reports whether the key is initialized.
    fn key_is_initialized(&self) -> bool;
    /// key_modulus_len returns the public modulus size in bytes, asserting initialization.
    fn key_modulus_len(&self) -> usize;
}

impl Key for Private_Key {
    fn key_is_initialized(&self) -> bool {
        return self._is_initialized;
    }

    fn key_modulus_len(&self) -> usize {
        return private_key_size(self);
    }
}

impl Key for Public_Key {
    fn key_is_initialized(&self) -> bool {
        return self._is_initialized;
    }

    fn key_modulus_len(&self) -> usize {
        return public_key_size(self);
    }
}

/// private_key_generate uses the system entropy source to generate a new [Private_Key] of key_size bits (a multiple of 8).
pub fn private_key_generate(priv_key: &mut Private_Key, key_size: usize) -> bool {
    if !rng::HAS_RAND_BYTES {
        return false;
    }
    if !(MODULUS_MIN_SIZE..=MODULUS_MAX_SIZE).contains(&key_size) {
        return false;
    }
    if !key_size.is_multiple_of(8) {
        return false;
    }
    private_key_clear(priv_key);
    loop {
        // The only failure is failure to derive iq; retry in that case.
        if crate::rsa_keygen::keygen_inner(priv_key, key_size) == 1 {
            break;
        }
    }
    priv_key._is_initialized = true;
    priv_key._pub_key._is_initialized = true;

    // Self-test the key.
    if !pkcs1_sig_selftest(priv_key) {
        private_key_clear(priv_key);
        return false;
    }
    return priv_key._is_initialized;
}

/// private_key_n copies the private key's public modulus to dst (if non-empty) and returns the number of bytes copied or required.
pub fn private_key_n(priv_key: &Private_Key, dst: &mut [u8]) -> usize {
    assert!(
        priv_key._is_initialized,
        "crypto/rsa: uninitialized private key"
    );
    return public_key_n(&priv_key._pub_key, dst);
}

/// private_key_e returns the private key's public exponent as a u32.
pub fn private_key_e(priv_key: &Private_Key) -> u32 {
    assert!(
        priv_key._is_initialized,
        "crypto/rsa: uninitialized private key"
    );
    return public_key_e(&priv_key._pub_key);
}

/// private_key_d copies the private exponent d to dst and returns the number of bytes copied or required.
pub fn private_key_d(priv_key: &Private_Key, dst: &mut [u8]) -> usize {
    assert!(
        priv_key._is_initialized,
        "crypto/rsa: uninitialized private key"
    );
    return rsa_int::modulus_copyout(&priv_key._d, dst);
}

/// private_key_p copies the first prime factor p to dst and returns the number of bytes copied or required.
pub fn private_key_p(priv_key: &Private_Key, dst: &mut [u8]) -> usize {
    assert!(
        priv_key._is_initialized,
        "crypto/rsa: uninitialized private key"
    );
    return rsa_int::factor_copyout(&priv_key._p, dst);
}

/// private_key_q copies the second prime factor q to dst and returns the number of bytes copied or required.
pub fn private_key_q(priv_key: &Private_Key, dst: &mut [u8]) -> usize {
    assert!(
        priv_key._is_initialized,
        "crypto/rsa: uninitialized private key"
    );
    return rsa_int::factor_copyout(&priv_key._q, dst);
}

/// private_key_dp copies d % (p - 1) to dst and returns the number of bytes copied or required.
pub fn private_key_dp(priv_key: &Private_Key, dst: &mut [u8]) -> usize {
    assert!(
        priv_key._is_initialized,
        "crypto/rsa: uninitialized private key"
    );
    return rsa_int::factor_copyout(&priv_key._dp, dst);
}

/// private_key_dq copies d % (q - 1) to dst and returns the number of bytes copied or required.
pub fn private_key_dq(priv_key: &Private_Key, dst: &mut [u8]) -> usize {
    assert!(
        priv_key._is_initialized,
        "crypto/rsa: uninitialized private key"
    );
    return rsa_int::factor_copyout(&priv_key._dq, dst);
}

/// private_key_iq copies the CRT coefficient iq to dst and returns the number of bytes copied or required.
pub fn private_key_iq(priv_key: &Private_Key, dst: &mut [u8]) -> usize {
    assert!(
        priv_key._is_initialized,
        "crypto/rsa: uninitialized private key"
    );
    return rsa_int::factor_copyout(&priv_key._iq, dst);
}

/// private_key_size returns the size of the private key's public modulus in bytes.
pub fn private_key_size(priv_key: &Private_Key) -> usize {
    assert!(
        priv_key._is_initialized,
        "crypto/rsa: uninitialized private key"
    );
    return priv_key._pub_key._n.v_len;
}

/// private_key_set_bytes sets a private key from PKCS#1 byte-encoded components, returning true on success.
#[allow(clippy::too_many_arguments)]
/// This routine does not check that p/q are prime, nor that d is consistent.
pub fn private_key_set_bytes(
    priv_key: &mut Private_Key,
    n: &[u8],
    e: &[u8],
    d: &[u8],
    p: &[u8],
    q: &[u8],
    dp: &[u8],
    dq: &[u8],
    iq: &[u8],
) -> bool {
    private_key_clear(priv_key);

    if !public_key_set_bytes(&mut priv_key._pub_key, n, e) {
        private_key_clear(priv_key);
        return false;
    }
    if !rsa_int::modulus_set_bytes(&mut priv_key._d, d) {
        private_key_clear(priv_key);
        return false;
    }
    if !rsa_int::factor_set_bytes(&mut priv_key._p, p) {
        private_key_clear(priv_key);
        return false;
    }
    if !rsa_int::factor_set_bytes(&mut priv_key._q, q) {
        private_key_clear(priv_key);
        return false;
    }
    if !rsa_int::factor_set_bytes(&mut priv_key._dp, dp) {
        private_key_clear(priv_key);
        return false;
    }
    if !rsa_int::factor_set_bytes(&mut priv_key._dq, dq) {
        private_key_clear(priv_key);
        return false;
    }
    if !rsa_int::factor_set_bytes(&mut priv_key._iq, iq) {
        private_key_clear(priv_key);
        return false;
    }

    priv_key._is_initialized = true;

    // Test the key.
    if !pkcs1_sig_selftest(priv_key) {
        private_key_clear(priv_key);
        return false;
    }
    return priv_key._is_initialized;
}

/// private_key_set sets priv_key to src.
pub fn private_key_set(priv_key: &mut Private_Key, src: &Private_Key) {
    if !src._is_initialized {
        private_key_clear(priv_key);
        return;
    }
    public_key_set(&mut priv_key._pub_key, &src._pub_key);
    rsa_int::modulus_set(&mut priv_key._d, &src._d);
    rsa_int::factor_set(&mut priv_key._p, &src._p);
    rsa_int::factor_set(&mut priv_key._q, &src._q);
    rsa_int::factor_set(&mut priv_key._dp, &src._dp);
    rsa_int::factor_set(&mut priv_key._dq, &src._dq);
    rsa_int::factor_set(&mut priv_key._iq, &src._iq);
    priv_key._is_initialized = true;
    return;
}

/// private_key_equal returns true if and only if priv_key equals other, in constant time.
pub fn private_key_equal(priv_key: &Private_Key, other: &Private_Key) -> bool {
    assert!(
        priv_key._is_initialized && other._is_initialized,
        "crypto/rsa: uninitialized private key"
    );
    let pk_eq = public_key_equal(&priv_key._pub_key, &other._pub_key);
    let mut eq = crypto_util::compare_constant_time(
        rsa_int::modulus_bytes(&priv_key._d),
        rsa_int::modulus_bytes(&other._d),
    );
    eq &= crypto_util::compare_constant_time(
        rsa_int::factor_bytes(&priv_key._p),
        rsa_int::factor_bytes(&other._p),
    );
    eq &= crypto_util::compare_constant_time(
        rsa_int::factor_bytes(&priv_key._q),
        rsa_int::factor_bytes(&other._q),
    );
    eq &= crypto_util::compare_constant_time(
        rsa_int::factor_bytes(&priv_key._dp),
        rsa_int::factor_bytes(&other._dp),
    );
    eq &= crypto_util::compare_constant_time(
        rsa_int::factor_bytes(&priv_key._dq),
        rsa_int::factor_bytes(&other._dq),
    );
    eq &= crypto_util::compare_constant_time(
        rsa_int::factor_bytes(&priv_key._iq),
        rsa_int::factor_bytes(&other._iq),
    );
    return pk_eq & (eq == 1);
}

/// private_key_clear clears priv_key to the uninitialized state.
pub fn private_key_clear(priv_key: &mut Private_Key) {
    *priv_key = Private_Key::default();
    std::hint::black_box(priv_key);
    return;
}

/// public_key_n copies the public key's modulus n to dst (if non-empty) and returns the number of bytes copied or required.
pub fn public_key_n(pub_key: &Public_Key, dst: &mut [u8]) -> usize {
    assert!(
        pub_key._is_initialized,
        "crypto/rsa: uninitialized public key"
    );
    return rsa_int::modulus_copyout(&pub_key._n, dst);
}

/// public_key_e returns the public key's exponent as a u32.
pub fn public_key_e(pub_key: &Public_Key) -> u32 {
    assert!(
        pub_key._is_initialized,
        "crypto/rsa: uninitialized public key"
    );
    return pub_key._e;
}

/// public_key_size returns the size of the public key's modulus in bytes.
pub fn public_key_size(pub_key: &Public_Key) -> usize {
    assert!(
        pub_key._is_initialized,
        "crypto/rsa: uninitialized public key"
    );
    return pub_key._n.v_len;
}

/// public_key_set_bytes sets a public key from big-endian n and e bytes, returning true on success.
pub fn public_key_set_bytes(pub_key: &mut Public_Key, n: &[u8], e: &[u8]) -> bool {
    public_key_clear(pub_key);

    if !rsa_int::modulus_set_bytes(&mut pub_key._n, n) {
        public_key_clear(pub_key);
        return false;
    }
    if rsa_int::modulus_len(&pub_key._n) < MODULUS_MIN_SIZE >> 3 {
        public_key_clear(pub_key);
        return false;
    }
    if !rsa_int::modulus_is_odd(&pub_key._n) {
        public_key_clear(pub_key);
        return false;
    }

    let mut e_off: usize = 0;
    while e_off < e.len() && e[e_off] == 0 {
        e_off += 1;
    }
    let e_ = &e[e_off..];
    let e_len = e_.len();
    if e_len > EXPONENT_MAX_SIZE >> 3 {
        public_key_clear(pub_key);
        return false;
    }
    let mut e_buf = [0u8; 4];
    let mut i: usize = 0;
    while i < e_len {
        e_buf[4 - e_len + i] = e_[i];
        i += 1;
    }
    let e_u32 = crypto_util::read_u32_be(&e_buf);
    if e_u32 < 3 || (e_u32 & 1) == 0 {
        public_key_clear(pub_key);
        return false;
    }
    pub_key._e = e_u32;
    pub_key._is_initialized = true;
    return true;
}

/// public_key_set sets pub_key to src.
pub fn public_key_set(pub_key: &mut Public_Key, src: &Public_Key) {
    if !src._is_initialized {
        public_key_clear(pub_key);
        return;
    }
    rsa_int::modulus_set(&mut pub_key._n, &src._n);
    pub_key._e = src._e;
    pub_key._is_initialized = true;
    return;
}

/// public_key_set_priv sets pub_key to the public component of priv_key.
pub fn public_key_set_priv(pub_key: &mut Public_Key, priv_key: &Private_Key) {
    assert!(
        priv_key._is_initialized,
        "crypto/rsa: uninitialized private key"
    );
    *pub_key = priv_key._pub_key;
    return;
}

/// public_key_equal returns true if and only if pub_key equals other, in constant time.
pub fn public_key_equal(pub_key: &Public_Key, other: &Public_Key) -> bool {
    assert!(
        pub_key._is_initialized && other._is_initialized,
        "crypto/rsa: uninitialized public key"
    );
    let mut eq = crypto_util::compare_constant_time(
        rsa_int::modulus_bytes(&pub_key._n),
        rsa_int::modulus_bytes(&other._n),
    );
    eq &= subtle::eq_u32(pub_key._e, other._e) as i32;
    return eq == 1;
}

/// public_key_clear clears pub_key to the uninitialized state.
pub fn public_key_clear(pub_key: &mut Public_Key) {
    *pub_key = Public_Key::default();
    std::hint::black_box(pub_key);
    return;
}

/// size returns the size of the key's public modulus in bytes.
pub fn size<T: Key>(key: &T) -> usize {
    return key.key_modulus_len();
}
