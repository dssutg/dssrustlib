// This module implements the Noise Protocol Framework revision 34 state transitions: symmetric state initialization, MixHash/MixKey/MixKeyAndHash, Split, handshake WriteMessage/ReadMessage and transport CipherState operations.
// The allocator out-of-memory status is kept in the API for parity.

use crate::aead;
use crate::aes;
use crate::chacha20;
use crate::chacha20poly1305;
use crate::crypto;
use crate::ecdh;
use crate::hash;
use crate::hkdf;
use crate::patterns;
use crate::patterns::Handshake_Pattern;
use crate::patterns::Pre_Token;
use crate::patterns::Token;
use crate::Curve;
use crate::Private_Key;
use crate::Public_Key;
use crate::Status;
use crate::TAG_SIZE;

/// AEAD_KEY_SIZE is the key size used by Noise AEAD ciphers in bytes.
pub(crate) const AEAD_KEY_SIZE: usize = 32;
/// MAX_DH_SIZE is the largest supported DH public key / shared secret size.
pub(crate) const MAX_DH_SIZE: usize = 56;
/// MAX_HASH_SIZE is the largest supported hash digest size.
pub(crate) const MAX_HASH_SIZE: usize = 64;

/// Protocol is the parsed protocol name components.
#[derive(Clone, Copy)]
pub(crate) struct Protocol {
    pub(crate) handshake_pattern: Handshake_Pattern,
    pub(crate) dh: Curve,
    pub(crate) cipher: aead::Algorithm,
    pub(crate) hash: hash::Algorithm,
}

impl Default for Protocol {
    fn default() -> Self {
        return Protocol {
            handshake_pattern: Handshake_Pattern::Invalid,
            dh: Curve::Invalid,
            cipher: aead::Algorithm::Invalid,
            hash: hash::Algorithm::Invalid,
        };
    }
}

// Cipher_Context is the concrete AEAD context held by a Cipher_State.
#[derive(Default)]
#[allow(clippy::large_enum_variant)]
enum Cipher_Context {
    #[default]
    None,
    AES_GCM(aes::Context_GCM),
    ChaCha20Poly1305(chacha20poly1305::Context),
}

/// Symmetric_State is the Noise symmetric state (ck, h and cipher state).
pub(crate) struct Symmetric_State {
    pub(crate) protocol: Protocol,
    pub(crate) cipher_state: Cipher_State,
    pub(crate) _ck: [u8; MAX_HASH_SIZE],
    pub(crate) _h: [u8; MAX_HASH_SIZE],
}

impl Default for Symmetric_State {
    fn default() -> Self {
        return Symmetric_State {
            protocol: Protocol::default(),
            cipher_state: Cipher_State::default(),
            _ck: [0u8; MAX_HASH_SIZE],
            _h: [0u8; MAX_HASH_SIZE],
        };
    }
}

/// Cipher_State is one direction's keyed AEAD context and nonce counter.
pub(crate) struct Cipher_State {
    ctx: Cipher_Context,
    pub(crate) n: u64,
    pub(crate) n_exhausted: bool,
    pub(crate) is_invalid: bool,
}

impl Default for Cipher_State {
    fn default() -> Self {
        return Cipher_State {
            ctx: Cipher_Context::None,
            n: 0,
            n_exhausted: false,
            is_invalid: false,
        };
    }
}

/// dh_len returns the DH public key size in bytes for the protocol.
pub(crate) fn dh_len(protocol: &Protocol) -> usize {
    return ecdh::PUBLIC_KEY_SIZES[protocol.dh as usize];
}

/// hash_len returns the hash digest size in bytes for the protocol.
pub(crate) fn hash_len(protocol: &Protocol) -> usize {
    return hash::digest_size(protocol.hash);
}

/// generate_keypair generates a new DH key pair for the protocol.
pub(crate) fn generate_keypair(protocol: &Protocol, private_key: &mut Private_Key) {
    match protocol.dh {
        Curve::X25519 | Curve::X448 => {
            if !ecdh::private_key_generate(private_key, protocol.dh) {
                panic!("crypto/noise: entropy source unavailable");
            }
        }
        Curve::Invalid | Curve::SECP256R1 | Curve::SECP384R1 => {
            panic!("crypto/noise: unsupported DH curve in protocol");
        }
    }
    return;
}

// _dh performs a Diffie-Hellman calculation and writes the shared secret to dst.
fn _dh(our_private_key: &Private_Key, their_public_key: &Public_Key, dst: &mut [u8]) -> Status {
    if !ecdh::ecdh(our_private_key, their_public_key, dst) {
        return Status::DH_Failure;
    }
    return Status::Ok;
}

// _encrypt encrypts plaintext with the AEAD context and nonce n, writing the ciphertext and tag into dst.
fn _encrypt(ctx: &mut Cipher_Context, n: u64, ad: &[u8], plaintext: &[u8], dst: &mut [u8]) {
    let pt_len = plaintext.len();
    assert!(
        dst.len() == pt_len + TAG_SIZE,
        "crypto/noise: invalid AEAD encrypt destination"
    );
    let mut iv = [0u8; 12];
    match ctx {
        Cipher_Context::None => {
            panic!("crypto/noise: uninitialized algorithm");
        }
        Cipher_Context::AES_GCM(inner) => {
            crypto::put_u64be(&mut iv[4..12], n);
            let parts = dst.split_at_mut(pt_len);
            aes::seal_gcm(inner, parts.0, parts.1, &iv, ad, plaintext);
        }
        Cipher_Context::ChaCha20Poly1305(inner) => {
            crypto::put_u64le(&mut iv[4..12], n);
            let parts = dst.split_at_mut(pt_len);
            chacha20poly1305::seal(inner, parts.0, parts.1, &iv, ad, plaintext);
        }
    }
    return;
}

// _decrypt decrypts ciphertext with the AEAD context and nonce n, writing the plaintext into dst.
fn _decrypt(
    ctx: &mut Cipher_Context,
    n: u64,
    ad: &[u8],
    ciphertext: &[u8],
    dst: &mut [u8],
) -> Status {
    if ciphertext.len() < TAG_SIZE {
        return Status::Decryption_Failure;
    }
    let mut iv = [0u8; 12];
    let ct_len = ciphertext.len() - TAG_SIZE;
    let parts = ciphertext.split_at(ct_len);
    let ct = parts.0;
    let tag = parts.1;
    let ok = match ctx {
        Cipher_Context::None => {
            panic!("crypto/noise: uninitialized algorithm");
        }
        Cipher_Context::AES_GCM(inner) => {
            crypto::put_u64be(&mut iv[4..12], n);
            aes::open_gcm(inner, dst, &iv, ad, ct, tag)
        }
        Cipher_Context::ChaCha20Poly1305(inner) => {
            crypto::put_u64le(&mut iv[4..12], n);
            chacha20poly1305::open(inner, dst, &iv, ad, ct, tag)
        }
    };
    if !ok {
        return Status::Decryption_Failure;
    }
    return Status::Ok;
}

// _hash hashes the concatenation of data slices with the protocol hash.
fn _hash(dst: &mut [u8], protocol: &Protocol, data: &[&[u8]]) {
    let mut ctx = hash::empty_context();
    hash::init(&mut ctx, protocol.hash);
    let mut i = 0usize;
    while i < data.len() {
        hash::update(&mut ctx, data[i]);
        i += 1;
    }
    hash::finalize(&mut ctx, dst);
    return;
}

// _hkdf derives the two or three HKDF outputs into dst and returns HASHLEN.
fn _hkdf(
    dst: &mut [u8],
    chaining_key: &[u8],
    input_key_material: &[u8],
    protocol: &Protocol,
) -> usize {
    let h_len = hash_len(protocol);
    assert!(
        input_key_material.is_empty()
            || input_key_material.len() == 32
            || input_key_material.len() == dh_len(protocol),
        "crypto/noise: invalid HKDF input key material size"
    );
    assert!(
        dst.len() == h_len * 2 || dst.len() == h_len * 3,
        "crypto/noise: invalid HKDF destination size"
    );
    hkdf::extract_and_expand(protocol.hash, chaining_key, input_key_material, &[], dst);
    return h_len;
}

// cipherstate_initialize_key sets k = key and n = 0.
pub(crate) fn cipherstate_initialize_key(
    self_: &mut Cipher_State,
    key: &[u8],
    protocol: &Protocol,
) {
    let k_len = key.len();
    if k_len == 0 {
        // k = empty
        self_.ctx = Cipher_Context::None;
        self_.n = 0;
    } else if k_len < AEAD_KEY_SIZE {
        panic!("crypto/noise: invalid AEAD key size");
    } else {
        match protocol.cipher {
            aead::Algorithm::AES_GCM_256 => {
                let mut inner = aes::Context_GCM::default();
                aes::init_gcm(
                    &mut inner,
                    &key[..AEAD_KEY_SIZE],
                    aes::DEFAULT_IMPLEMENTATION,
                );
                self_.ctx = Cipher_Context::AES_GCM(inner);
            }
            aead::Algorithm::CHACHA20POLY1305 => {
                let mut inner = chacha20poly1305::Context::default();
                chacha20poly1305::init(
                    &mut inner,
                    &key[..AEAD_KEY_SIZE],
                    chacha20::DEFAULT_IMPLEMENTATION,
                );
                self_.ctx = Cipher_Context::ChaCha20Poly1305(inner);
            }
            aead::Algorithm::Invalid
            | aead::Algorithm::AES_GCM_128
            | aead::Algorithm::AES_GCM_192
            | aead::Algorithm::XCHACHA20POLY1305
            | aead::Algorithm::AEGIS_128L
            | aead::Algorithm::AEGIS_128L_256
            | aead::Algorithm::AEGIS_256
            | aead::Algorithm::AEGIS_256_256
            | aead::Algorithm::DEOXYS_II_256 => {
                panic!("crypto/noise: unsupported cipher in protocol");
            }
        }
        self_.n = 0;
    }
    return;
}

// cipherstate_has_key returns true if the cipher state has a non-empty key.
pub(crate) fn cipherstate_has_key(self_: &Cipher_State) -> bool {
    match self_.ctx {
        Cipher_Context::None => {
            return false;
        }
        Cipher_Context::AES_GCM(_) | Cipher_Context::ChaCha20Poly1305(_) => {
            return true;
        }
    }
}

// cipherstate_encrypt_with_ad encrypts or copies plaintext into dst and advances the nonce.
pub(crate) fn cipherstate_encrypt_with_ad(
    self_: &mut Cipher_State,
    ad: &[u8],
    plaintext: &[u8],
    dst: &mut [u8],
) -> Status {
    if self_.is_invalid {
        return Status::Invalid_Cipher_State;
    }
    if self_.n_exhausted {
        return Status::IV_Exhausted;
    }
    let pt_len = plaintext.len();
    if pt_len > crate::MAX_PACKET_SIZE - TAG_SIZE {
        return Status::Max_Packet_Size;
    }

    if cipherstate_has_key(self_) {
        if dst.len() != pt_len + TAG_SIZE {
            return Status::Invalid_Destination_Buffer;
        }
        _encrypt(&mut self_.ctx, self_.n, ad, plaintext, dst);
        if self_.n == u64::MAX {
            self_.n_exhausted = true;
        } else {
            self_.n += 1;
            if self_.n == u64::MAX {
                self_.n_exhausted = true;
            }
        }
    } else {
        if dst.len() != pt_len {
            return Status::Invalid_Destination_Buffer;
        }
        dst.copy_from_slice(plaintext);
    }
    return Status::Ok;
}

// cipherstate_decrypt_with_ad decrypts or copies ciphertext into dst and advances the nonce only on success.
pub(crate) fn cipherstate_decrypt_with_ad(
    self_: &mut Cipher_State,
    ad: &[u8],
    ciphertext: &[u8],
    dst: &mut [u8],
) -> Status {
    if self_.is_invalid {
        return Status::Invalid_Cipher_State;
    }
    if self_.n_exhausted {
        return Status::IV_Exhausted;
    }

    if cipherstate_has_key(self_) {
        let status = _decrypt(&mut self_.ctx, self_.n, ad, ciphertext, dst);
        if status != Status::Ok {
            return status;
        }
        if self_.n == u64::MAX {
            self_.n_exhausted = true;
        } else {
            self_.n += 1;
            if self_.n == u64::MAX {
                self_.n_exhausted = true;
            }
        }
    } else {
        if dst.len() != ciphertext.len() {
            return Status::Invalid_Destination_Buffer;
        }
        dst.copy_from_slice(ciphertext);
    }
    return Status::Ok;
}

// cipherstate_rekey updates the AEAD key using ENCRYPT(k, maxnonce, zeroes).
pub(crate) fn cipherstate_rekey(self_: &mut Cipher_State) {
    if !cipherstate_has_key(self_) {
        return;
    }
    let is_aes = match self_.ctx {
        Cipher_Context::AES_GCM(_) => true,
        Cipher_Context::ChaCha20Poly1305(_) => false,
        Cipher_Context::None => {
            return;
        }
    };
    let zero_plaintext = [0u8; AEAD_KEY_SIZE];
    let mut out = [0u8; AEAD_KEY_SIZE + TAG_SIZE];
    _encrypt(&mut self_.ctx, u64::MAX, &[], &zero_plaintext, &mut out);
    if is_aes {
        let mut inner = aes::Context_GCM::default();
        aes::init_gcm(
            &mut inner,
            &out[..AEAD_KEY_SIZE],
            aes::DEFAULT_IMPLEMENTATION,
        );
        self_.ctx = Cipher_Context::AES_GCM(inner);
    } else {
        let mut inner = chacha20poly1305::Context::default();
        chacha20poly1305::init(
            &mut inner,
            &out[..AEAD_KEY_SIZE],
            chacha20::DEFAULT_IMPLEMENTATION,
        );
        self_.ctx = Cipher_Context::ChaCha20Poly1305(inner);
    }
    crypto::zero_explicit(&mut out);
    return;
}

// cipherstate_reset sanitizes a Cipher_State.
pub(crate) fn cipherstate_reset(self_: &mut Cipher_State) {
    self_.ctx = Cipher_Context::None;
    self_.n = 0;
    self_.n_exhausted = false;
    self_.is_invalid = false;
    return;
}

// symmetricstate_initialize parses the protocol name and initializes h/ck and the empty cipher state.
pub(crate) fn symmetricstate_initialize(ss: &mut Symmetric_State, protocol_name: &str) -> Status {
    let status = protocol_from_string(&mut ss.protocol, protocol_name);
    if status != Status::Ok {
        return status;
    }

    let protocol = ss.protocol;
    cipherstate_initialize_key(&mut ss.cipher_state, &[], &protocol);

    let h_len = hash_len(&protocol);
    let mut i = 0usize;
    while i < MAX_HASH_SIZE {
        ss._h[i] = 0;
        i += 1;
    }
    let name_bytes = protocol_name.as_bytes();
    if name_bytes.len() <= h_len {
        ss._h[..name_bytes.len()].copy_from_slice(name_bytes);
    } else {
        let mut h = ss._h;
        let parts = [name_bytes];
        _hash(&mut h[..h_len], &protocol, &parts);
        ss._h = h;
    }
    ss._ck[..h_len].copy_from_slice(&ss._h[..h_len]);
    return Status::Ok;
}

// symmetricstate_mix_hash sets h = HASH(h || data).
pub(crate) fn symmetricstate_mix_hash(self_: &mut Symmetric_State, data: &[u8]) {
    let h_len = hash_len(&self_.protocol);
    let mut old_h = [0u8; MAX_HASH_SIZE];
    old_h[..h_len].copy_from_slice(&self_._h[..h_len]);
    let parts = [&old_h[..h_len], data];
    let mut new_h = self_._h;
    _hash(&mut new_h[..h_len], &self_.protocol, &parts);
    self_._h = new_h;
    crypto::zero_explicit(&mut old_h);
    return;
}

// symmetricstate_mix_key sets ck, temp_k = HKDF(ck, ikm, 2) and initializes the cipher key from temp_k.
pub(crate) fn symmetricstate_mix_key(self_: &mut Symmetric_State, input_key_material: &[u8]) {
    let protocol = self_.protocol;
    let h_len = hash_len(&protocol);
    let dst_len = h_len * 2;
    let mut dst = [0u8; 2 * MAX_HASH_SIZE];
    _hkdf(
        &mut dst[..dst_len],
        &self_._ck[..h_len],
        input_key_material,
        &protocol,
    );
    self_._ck[..h_len].copy_from_slice(&dst[..h_len]);
    cipherstate_initialize_key(&mut self_.cipher_state, &dst[h_len..h_len * 2], &protocol);
    crypto::zero_explicit(&mut dst[..dst_len]);
    return;
}

// symmetricstate_mix_key_and_hash sets ck, temp_h, temp_k = HKDF(ck, ikm, 3), mixes temp_h and initializes the cipher key from temp_k.
pub(crate) fn symmetricstate_mix_key_and_hash(
    self_: &mut Symmetric_State,
    input_key_material: &[u8],
) {
    let protocol = self_.protocol;
    let h_len = hash_len(&protocol);
    let dst_len = h_len * 3;
    let mut dst = [0u8; 3 * MAX_HASH_SIZE];
    _hkdf(
        &mut dst[..dst_len],
        &self_._ck[..h_len],
        input_key_material,
        &protocol,
    );
    self_._ck[..h_len].copy_from_slice(&dst[..h_len]);
    let temp_h = &dst[h_len..h_len * 2];
    symmetricstate_mix_hash(self_, temp_h);
    cipherstate_initialize_key(
        &mut self_.cipher_state,
        &dst[h_len * 2..h_len * 3],
        &protocol,
    );
    crypto::zero_explicit(&mut dst[..dst_len]);
    return;
}

/// symmetricstate_get_handshake_hash returns the handshake transcript hash h.
pub(crate) fn symmetricstate_get_handshake_hash(self_: &Symmetric_State) -> &[u8] {
    let h_len = hash_len(&self_.protocol);
    return &self_._h[..h_len];
}

// symmetricstate_encrypt_and_hash encrypts plaintext with h as AD and mixes the ciphertext into h.
pub(crate) fn symmetricstate_encrypt_and_hash(
    self_: &mut Symmetric_State,
    plaintext: &[u8],
    dst: &mut [u8],
) -> Status {
    let h_len = hash_len(&self_.protocol);
    let mut ad = [0u8; MAX_HASH_SIZE];
    ad[..h_len].copy_from_slice(&self_._h[..h_len]);
    let status = cipherstate_encrypt_with_ad(&mut self_.cipher_state, &ad[..h_len], plaintext, dst);
    if status != Status::Ok {
        return status;
    }
    symmetricstate_mix_hash(self_, dst);
    return status;
}

// symmetricstate_decrypt_and_hash mixes the ciphertext into h and decrypts it with the pre-update h as AD.
pub(crate) fn symmetricstate_decrypt_and_hash(
    self_: &mut Symmetric_State,
    ciphertext: &[u8],
    dst: &mut [u8],
) -> Status {
    let h_len = hash_len(&self_.protocol);
    let mut old_h = [0u8; MAX_HASH_SIZE];
    old_h[..h_len].copy_from_slice(&self_._h[..h_len]);
    symmetricstate_mix_hash(self_, ciphertext);
    let status =
        cipherstate_decrypt_with_ad(&mut self_.cipher_state, &old_h[..h_len], ciphertext, dst);
    crypto::zero_explicit(&mut old_h);
    return status;
}

// symmetricstate_split derives the two transport keys and initializes the Cipher_States pair.
pub(crate) fn symmetricstate_split(
    self_: &mut Symmetric_State,
    cipher_states: &mut crate::Cipher_States,
) {
    let protocol = self_.protocol;
    let h_len = hash_len(&protocol);
    let dst_len = h_len * 2;
    let mut dst = [0u8; 2 * MAX_HASH_SIZE];
    _hkdf(&mut dst[..dst_len], &self_._ck[..h_len], &[], &protocol);
    cipherstate_initialize_key(&mut cipher_states.c1_i_to_r, &dst[..h_len], &protocol);
    cipherstate_initialize_key(
        &mut cipher_states.c2_r_to_i,
        &dst[h_len..h_len * 2],
        &protocol,
    );
    crypto::zero_explicit(&mut dst[..dst_len]);
    return;
}

// symmetricstate_reset sanitizes a Symmetric_State.
pub(crate) fn symmetricstate_reset(self_: &mut Symmetric_State) {
    cipherstate_reset(&mut self_.cipher_state);
    *self_ = Symmetric_State::default();
    return;
}

// handshakestate_initialize_inner performs the body of handshake_init that can fail before state keys are copied.
#[allow(clippy::too_many_arguments)]
fn handshakestate_initialize_inner(
    ss: &mut Symmetric_State,
    initiator: bool,
    prologue: &[u8],
    s: Option<&Private_Key>,
    e: Option<&Private_Key>,
    rs: Option<&Public_Key>,
    re: Option<&Public_Key>,
    protocol_name: &str,
    psk: &[u8],
) -> Status {
    let status = symmetricstate_initialize(ss, protocol_name);
    if status != Status::Ok {
        return status;
    }

    let curve = ss.protocol.dh;
    if let Some(key) = s {
        if ecdh::curve_private(key) != curve {
            return Status::Invalid_DH_Key;
        }
    }
    if let Some(key) = e {
        if ecdh::curve_private(key) != curve {
            return Status::Invalid_DH_Key;
        }
    }
    if let Some(key) = rs {
        if ecdh::curve_public(key) != curve {
            return Status::Invalid_DH_Key;
        }
    }
    if let Some(key) = re {
        if ecdh::curve_public(key) != curve {
            return Status::Invalid_DH_Key;
        }
    }

    // Check if we will require s later down the line.
    let req = if initiator {
        patterns::pattern_requires_initiator_s(ss.protocol.handshake_pattern)
    } else {
        patterns::pattern_requires_responder_s(ss.protocol.handshake_pattern)
    };
    let s_pre = req.0;
    let s_hs = req.1;
    if (s_pre || s_hs) && s.is_none() {
        return Status::No_Self_Identity;
    }

    let message_pattern = match patterns::HANDSHAKE_PATTERNS[ss.protocol.handshake_pattern as usize]
    {
        Some(p) => p,
        None => {
            panic!("crypto/noise: invalid handshake pattern");
        }
    };
    if !message_pattern.pre_messages.is_empty() {
        if initiator {
            if pre_has(message_pattern.pre_messages, Pre_Token::res_s) && rs.is_none() {
                return Status::No_Peer_Identity;
            }
        } else {
            if pre_has(message_pattern.pre_messages, Pre_Token::ini_s) && rs.is_none() {
                return Status::No_Peer_Identity;
            }
        }
    } else if rs.is_some() {
        return Status::Unexpected_Peer_Identity;
    }

    symmetricstate_mix_hash(ss, prologue);

    // In all supported patterns, `ini_s` always precedes `res_s`.
    if !message_pattern.pre_messages.is_empty() {
        let d_len = dh_len(&ss.protocol);
        let mut tmp = [0u8; MAX_DH_SIZE];
        if initiator {
            if pre_has(message_pattern.pre_messages, Pre_Token::ini_s) {
                match s {
                    Some(key) => {
                        ecdh::private_key_public_bytes(key, &mut tmp[..d_len]);
                    }
                    None => {
                        panic!("crypto/noise: missing initiator static key");
                    }
                }
                symmetricstate_mix_hash(ss, &tmp[..d_len]);
            }
            if pre_has(message_pattern.pre_messages, Pre_Token::res_s) {
                match rs {
                    Some(key) => {
                        ecdh::public_key_bytes(key, &mut tmp[..d_len]);
                    }
                    None => {
                        panic!("crypto/noise: missing responder static key");
                    }
                }
                symmetricstate_mix_hash(ss, &tmp[..d_len]);
            }
        } else {
            if pre_has(message_pattern.pre_messages, Pre_Token::ini_s) {
                match rs {
                    Some(key) => {
                        ecdh::public_key_bytes(key, &mut tmp[..d_len]);
                    }
                    None => {
                        panic!("crypto/noise: missing initiator static key");
                    }
                }
                symmetricstate_mix_hash(ss, &tmp[..d_len]);
            }
            if pre_has(message_pattern.pre_messages, Pre_Token::res_s) {
                match s {
                    Some(key) => {
                        ecdh::private_key_public_bytes(key, &mut tmp[..d_len]);
                    }
                    None => {
                        panic!("crypto/noise: missing responder static key");
                    }
                }
                symmetricstate_mix_hash(ss, &tmp[..d_len]);
            }
        }
    }
    if message_pattern.is_psk {
        if psk.len() != crate::PSK_SIZE {
            return Status::Invalid_Pre_Shared_Key;
        }
    } else if !psk.is_empty() {
        return Status::Unexpected_Pre_Shared_Key;
    }
    return Status::Ok;
}

// pre_has reports whether a pre-message token list contains needle.
fn pre_has(tokens: &[Pre_Token], needle: Pre_Token) -> bool {
    let mut i = 0usize;
    while i < tokens.len() {
        if tokens[i] == needle {
            return true;
        }
        i += 1;
    }
    return false;
}

/// handshakestate_initialize initializes a Handshake_State from the provided Noise parameters.
#[allow(clippy::too_many_arguments)]
pub(crate) fn handshakestate_initialize(
    handshake_state: &mut crate::Handshake_State,
    initiator: bool,
    prologue: &[u8],
    s: Option<&Private_Key>,
    e: Option<&Private_Key>,
    rs: Option<&Public_Key>,
    re: Option<&Public_Key>,
    protocol_name: &str,
    psk: &[u8],
) -> Status {
    *handshake_state = crate::Handshake_State::default();
    let status = handshakestate_initialize_inner(
        &mut handshake_state.symmetric_state,
        initiator,
        prologue,
        s,
        e,
        rs,
        re,
        protocol_name,
        psk,
    );
    if status != Status::Ok {
        symmetricstate_reset(&mut handshake_state.symmetric_state);
        return status;
    }

    if let Some(key) = s {
        ecdh::private_key_set(&mut handshake_state.s, key);
    }
    if let Some(key) = e {
        ecdh::private_key_set(&mut handshake_state.e, key);
        handshake_state.pre_set_e = true;
    }
    if let Some(key) = rs {
        ecdh::public_key_set(&mut handshake_state.rs, key);
    }
    if let Some(key) = re {
        ecdh::public_key_set(&mut handshake_state.re, key);
    }
    let mut i = 0usize;
    while i < psk.len() && i < crate::PSK_SIZE {
        handshake_state.psk[i] = psk[i];
        i += 1;
    }
    handshake_state.message_pattern = patterns::HANDSHAKE_PATTERNS
        [handshake_state.symmetric_state.protocol.handshake_pattern as usize];
    handshake_state.current_message = 0;
    handshake_state.status = Status::Handshake_Pending;
    handshake_state.initiator = initiator;
    return Status::Ok;
}

/// handshakestate_reset sanitizes a Handshake_State.
pub(crate) fn handshakestate_reset(self_: &mut crate::Handshake_State) {
    symmetricstate_reset(&mut self_.symmetric_state);
    ecdh::private_key_clear(&mut self_.s);
    ecdh::private_key_clear(&mut self_.e);
    *self_ = crate::Handshake_State::default();
    return;
}

// write_tokens processes the tokens of the current message pattern into pattern_buf.
fn write_tokens(self_: &mut crate::Handshake_State, pattern_buf: &mut Vec<u8>) -> Status {
    let protocol = self_.symmetric_state.protocol;
    let d_len = dh_len(&protocol);
    let mut dh_buf = [0u8; MAX_DH_SIZE];
    let message_pattern = match self_.message_pattern {
        Some(p) => p,
        None => {
            panic!("crypto/noise: missing message pattern");
        }
    };
    let pattern = message_pattern.messages[self_.current_message as usize];
    let mut idx = 0usize;
    while idx < pattern.len() {
        let token = pattern[idx];
        match token {
            Token::e => {
                match self_.pre_set_e {
                    true => {
                        // Note: "which must be empty", but we allow pre-generated `e` for testing/rng-less systems.
                        self_.pre_set_e = false;
                    }
                    false => {
                        if ecdh::curve_private(&self_.e) != Curve::Invalid {
                            panic!("crypto/noise: e was not empty when processing token 'e' during WriteMessage");
                        }
                        generate_keypair(&protocol, &mut self_.e);
                    }
                }
                let mut e_public = [0u8; MAX_DH_SIZE];
                ecdh::private_key_public_bytes(&self_.e, &mut e_public[..d_len]);
                pattern_buf.extend_from_slice(&e_public[..d_len]);
                symmetricstate_mix_hash(&mut self_.symmetric_state, &e_public[..d_len]);
                if message_pattern.is_psk {
                    symmetricstate_mix_key(&mut self_.symmetric_state, &e_public[..d_len]);
                }
            }
            Token::s => {
                let mut s_public = [0u8; MAX_DH_SIZE];
                ecdh::private_key_public_bytes(&self_.s, &mut s_public[..d_len]);
                let mut tmp = [0u8; MAX_DH_SIZE + TAG_SIZE];
                let active_len = if cipherstate_has_key(&self_.symmetric_state.cipher_state) {
                    d_len + TAG_SIZE
                } else {
                    d_len
                };
                let status = symmetricstate_encrypt_and_hash(
                    &mut self_.symmetric_state,
                    &s_public[..d_len],
                    &mut tmp[..active_len],
                );
                if status != Status::Ok {
                    self_.status = Status::Handshake_Failed;
                    return status;
                }
                pattern_buf.extend_from_slice(&tmp[..active_len]);
            }
            Token::ee => {
                let status = _dh(&self_.e, &self_.re, &mut dh_buf[..d_len]);
                if status != Status::Ok {
                    self_.status = Status::Handshake_Failed;
                    return status;
                }
                symmetricstate_mix_key(&mut self_.symmetric_state, &dh_buf[..d_len]);
            }
            Token::es => {
                let status = if self_.initiator {
                    _dh(&self_.e, &self_.rs, &mut dh_buf[..d_len])
                } else {
                    _dh(&self_.s, &self_.re, &mut dh_buf[..d_len])
                };
                if status != Status::Ok {
                    self_.status = Status::Handshake_Failed;
                    return status;
                }
                symmetricstate_mix_key(&mut self_.symmetric_state, &dh_buf[..d_len]);
            }
            Token::se => {
                let status = if self_.initiator {
                    _dh(&self_.s, &self_.re, &mut dh_buf[..d_len])
                } else {
                    _dh(&self_.e, &self_.rs, &mut dh_buf[..d_len])
                };
                if status != Status::Ok {
                    self_.status = Status::Handshake_Failed;
                    return status;
                }
                symmetricstate_mix_key(&mut self_.symmetric_state, &dh_buf[..d_len]);
            }
            Token::ss => {
                let status = _dh(&self_.s, &self_.rs, &mut dh_buf[..d_len]);
                if status != Status::Ok {
                    self_.status = Status::Handshake_Failed;
                    return status;
                }
                symmetricstate_mix_key(&mut self_.symmetric_state, &dh_buf[..d_len]);
            }
            Token::psk => {
                let psk = self_.psk;
                symmetricstate_mix_key_and_hash(&mut self_.symmetric_state, &psk);
            }
        }
        idx += 1;
    }
    self_.current_message += 1;
    return Status::Ok;
}

// write_finish updates current_message/status after the last message.
fn write_finish(self_: &mut crate::Handshake_State) {
    let message_pattern = match self_.message_pattern {
        Some(p) => p,
        None => {
            return;
        }
    };
    if self_.current_message as usize == message_pattern.messages.len() {
        self_.current_message = -1;
        self_.status = Status::Handshake_Complete;
    }
    return;
}

/// handshakestate_write_message writes the next handshake message, allocating the result.
pub(crate) fn handshakestate_write_message(
    self_: &mut crate::Handshake_State,
    payload: &[u8],
) -> (Vec<u8>, Status) {
    assert!(
        self_.status == Status::Handshake_Pending,
        "crypto/noise: invalid state for WriteMessage"
    );
    let mut pattern_buf = Vec::with_capacity(crate::MAX_STEP_MSG_SIZE);
    let status = write_tokens(self_, &mut pattern_buf);
    if status != Status::Ok {
        return (Vec::new(), status);
    }
    let pattern_len = pattern_buf.len();
    let payload_len = payload.len();
    let mut msg_len = pattern_len + payload_len;
    let has_key = cipherstate_has_key(&self_.symmetric_state.cipher_state);
    if has_key {
        msg_len += TAG_SIZE;
    }
    let mut msg = Vec::new();
    if msg_len != 0 {
        msg = vec![0u8; msg_len];
        msg[..pattern_len].copy_from_slice(&pattern_buf[..]);
        let status = symmetricstate_encrypt_and_hash(
            &mut self_.symmetric_state,
            payload,
            &mut msg[pattern_len..],
        );
        if status != Status::Ok {
            self_.status = Status::Handshake_Failed;
            return (Vec::new(), status);
        }
    }
    write_finish(self_);
    return (msg, self_.status);
}

/// handshakestate_write_message_to writes the next handshake message into `dst`.
pub(crate) fn handshakestate_write_message_to(
    self_: &mut crate::Handshake_State,
    payload: &[u8],
    dst: &mut [u8],
) -> (usize, Status) {
    assert!(
        self_.status == Status::Handshake_Pending,
        "crypto/noise: invalid state for WriteMessage"
    );
    let mut pattern_buf = Vec::with_capacity(crate::MAX_STEP_MSG_SIZE);
    let status = write_tokens(self_, &mut pattern_buf);
    if status != Status::Ok {
        return (0, status);
    }
    let pattern_len = pattern_buf.len();
    let payload_len = payload.len();
    let mut msg_len = pattern_len + payload_len;
    let has_key = cipherstate_has_key(&self_.symmetric_state.cipher_state);
    if has_key {
        msg_len += TAG_SIZE;
    }
    if msg_len != 0 {
        if dst.len() < msg_len {
            self_.status = Status::Handshake_Failed;
            return (0, Status::Out_Of_Memory);
        }
        let msg = &mut dst[..msg_len];
        msg[..pattern_len].copy_from_slice(&pattern_buf[..]);
        let status = symmetricstate_encrypt_and_hash(
            &mut self_.symmetric_state,
            payload,
            &mut msg[pattern_len..],
        );
        if status != Status::Ok {
            self_.status = Status::Handshake_Failed;
            return (0, status);
        }
    }
    write_finish(self_);
    return (msg_len, self_.status);
}

// read_tokens processes the tokens of the current message from message and returns the number of consumed bytes.
fn read_tokens(self_: &mut crate::Handshake_State, message: &[u8]) -> (usize, Status) {
    let protocol = self_.symmetric_state.protocol;
    let d_len = dh_len(&protocol);
    let mut dh_buf = [0u8; MAX_DH_SIZE];
    let message_pattern = match self_.message_pattern {
        Some(p) => p,
        None => {
            panic!("crypto/noise: missing message pattern");
        }
    };
    let pattern = message_pattern.messages[self_.current_message as usize];
    let mut off = 0usize;
    let mut idx = 0usize;
    while idx < pattern.len() {
        let token = pattern[idx];
        match token {
            Token::e => {
                if message.len() - off < d_len {
                    return (off, Status::Invalid_Handshake_Message);
                }
                let re = &message[off..off + d_len];
                if ecdh::curve_public(&self_.re) != Curve::Invalid {
                    panic!("crypto/noise: re was not empty when processing token 'e' during ReadMessage");
                }
                if !ecdh::public_key_set_bytes(&mut self_.re, protocol.dh, re) {
                    return (off, Status::Invalid_Handshake_Message);
                }
                symmetricstate_mix_hash(&mut self_.symmetric_state, re);
                if message_pattern.is_psk {
                    symmetricstate_mix_key(&mut self_.symmetric_state, re);
                }
                off += d_len;
            }
            Token::s => {
                let mut rs_len = d_len;
                if cipherstate_has_key(&self_.symmetric_state.cipher_state) {
                    rs_len += TAG_SIZE;
                }
                if message.len() - off < rs_len {
                    self_.status = Status::Handshake_Failed;
                    return (off, Status::Invalid_Handshake_Message);
                }
                let mut rs = [0u8; MAX_DH_SIZE];
                let status = symmetricstate_decrypt_and_hash(
                    &mut self_.symmetric_state,
                    &message[off..off + rs_len],
                    &mut rs[..d_len],
                );
                if status != Status::Ok {
                    self_.status = Status::Handshake_Failed;
                    return (off, status);
                }
                if ecdh::curve_public(&self_.rs) != Curve::Invalid {
                    panic!("crypto/noise: rs was not empty when processing token 's' during ReadMessage");
                }
                if !ecdh::public_key_set_bytes(&mut self_.rs, protocol.dh, &rs[..d_len]) {
                    self_.status = Status::Handshake_Failed;
                    return (off, Status::Invalid_Handshake_Message);
                }
                off += rs_len;
            }
            Token::ee => {
                let status = _dh(&self_.e, &self_.re, &mut dh_buf[..d_len]);
                if status != Status::Ok {
                    self_.status = Status::Handshake_Failed;
                    return (off, status);
                }
                symmetricstate_mix_key(&mut self_.symmetric_state, &dh_buf[..d_len]);
            }
            Token::es => {
                let status = if self_.initiator {
                    _dh(&self_.e, &self_.rs, &mut dh_buf[..d_len])
                } else {
                    _dh(&self_.s, &self_.re, &mut dh_buf[..d_len])
                };
                if status != Status::Ok {
                    self_.status = Status::Handshake_Failed;
                    return (off, status);
                }
                symmetricstate_mix_key(&mut self_.symmetric_state, &dh_buf[..d_len]);
            }
            Token::se => {
                let status = if self_.initiator {
                    _dh(&self_.s, &self_.re, &mut dh_buf[..d_len])
                } else {
                    _dh(&self_.e, &self_.rs, &mut dh_buf[..d_len])
                };
                if status != Status::Ok {
                    self_.status = Status::Handshake_Failed;
                    return (off, status);
                }
                symmetricstate_mix_key(&mut self_.symmetric_state, &dh_buf[..d_len]);
            }
            Token::ss => {
                let status = _dh(&self_.s, &self_.rs, &mut dh_buf[..d_len]);
                if status != Status::Ok {
                    self_.status = Status::Handshake_Failed;
                    return (off, status);
                }
                symmetricstate_mix_key(&mut self_.symmetric_state, &dh_buf[..d_len]);
            }
            Token::psk => {
                let psk = self_.psk;
                symmetricstate_mix_key_and_hash(&mut self_.symmetric_state, &psk);
            }
        }
        idx += 1;
    }
    self_.current_message += 1;
    return (off, Status::Ok);
}

/// handshakestate_read_message reads the next handshake message, allocating the payload result.
pub(crate) fn handshakestate_read_message(
    self_: &mut crate::Handshake_State,
    message: &[u8],
) -> (Vec<u8>, Status) {
    assert!(
        self_.status == Status::Handshake_Pending,
        "crypto/noise: invalid state for ReadMessage"
    );
    let consumed_result = read_tokens(self_, message);
    let consumed = consumed_result.0;
    let status = consumed_result.1;
    if status != Status::Ok {
        return (Vec::new(), status);
    }
    let msg = &message[consumed..];
    let mut payload_len = msg.len();
    if cipherstate_has_key(&self_.symmetric_state.cipher_state) {
        if payload_len < TAG_SIZE {
            self_.status = Status::Handshake_Failed;
            return (Vec::new(), self_.status);
        }
        payload_len -= TAG_SIZE;
    }
    let mut payload = vec![0u8; payload_len];
    let status = symmetricstate_decrypt_and_hash(
        &mut self_.symmetric_state,
        msg,
        &mut payload[..payload_len],
    );
    if status != Status::Ok {
        self_.status = Status::Handshake_Failed;
        return (Vec::new(), self_.status);
    }
    write_finish(self_);
    return (payload, self_.status);
}

/// handshakestate_read_message_to reads the next handshake message into `dst`.
pub(crate) fn handshakestate_read_message_to(
    self_: &mut crate::Handshake_State,
    message: &[u8],
    dst: &mut [u8],
) -> (usize, Status) {
    assert!(
        self_.status == Status::Handshake_Pending,
        "crypto/noise: invalid state for ReadMessage"
    );
    let consumed_result = read_tokens(self_, message);
    let consumed = consumed_result.0;
    let status = consumed_result.1;
    if status != Status::Ok {
        return (0, status);
    }
    let msg = &message[consumed..];
    let mut payload_len = msg.len();
    if cipherstate_has_key(&self_.symmetric_state.cipher_state) {
        if payload_len < TAG_SIZE {
            self_.status = Status::Handshake_Failed;
            return (0, self_.status);
        }
        payload_len -= TAG_SIZE;
    }
    if dst.len() < payload_len {
        self_.status = Status::Handshake_Failed;
        return (0, Status::Out_Of_Memory);
    }
    let status =
        symmetricstate_decrypt_and_hash(&mut self_.symmetric_state, msg, &mut dst[..payload_len]);
    if status != Status::Ok {
        self_.status = Status::Handshake_Failed;
        return (0, self_.status);
    }
    write_finish(self_);
    return (payload_len, self_.status);
}

/// protocol_from_string parses a protocol name into a Protocol.
pub(crate) fn protocol_from_string(self_: &mut Protocol, protocol_name: &str) -> Status {
    *self_ = Protocol::default();
    let result = crate::split_protocol_string(protocol_name);
    let pattern = result.0;
    let dh = result.1;
    let cipher = result.2;
    let hash_algorithm = result.3;
    let status = result.4;
    if status != Status::Ok {
        return status;
    }
    self_.handshake_pattern = pattern;
    self_.dh = dh;
    self_.cipher = cipher;
    self_.hash = hash_algorithm;
    return Status::Ok;
}
