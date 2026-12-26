//!

use crate::curve_ecdh::{self, Curve, Private_Key};
use crate::hash;
use crate::hkdf;
use crate::hmac;
use crate::mlkem;
use crate::tls_crypto::{
    aead_init, aead_reset, hash_bytes, hash_final_clone, Aead_Algorithm, Aead_Ctx, AEAD_IV_SIZE,
};
use crate::tls_params::Named_Group;
use std::fs::File;
use std::io::Write;

const ZEROES: [u8; hash::MAX_DIGEST_SIZE] = [0u8; hash::MAX_DIGEST_SIZE];

/// Ephemeral_Keys holds the client's ephemeral key shares.
pub(crate) struct Ephemeral_Keys {
    /// supported_groups is the client-offered group list.
    pub supported_groups: Vec<Named_Group>,
    /// x25519_priv is the X25519 private key.
    pub x25519_priv: Option<Private_Key>,
    /// x448_priv is the X448 private key.
    pub x448_priv: Option<Private_Key>,
    /// secp256r1_priv is the P-256 private key.
    pub secp256r1_priv: Option<Private_Key>,
    /// secp384r1_priv is the P-384 private key.
    pub secp384r1_priv: Option<Private_Key>,
    /// pqt_x25519mlkem768_decaps is the ML-KEM-768 decapsulation key.
    pub pqt_x25519mlkem768_decaps: mlkem::Decapsulation_Key,
    /// pqt_x25519_priv is the X25519 private key for the hybrid share.
    pub pqt_x25519_priv: Option<Private_Key>,
}

impl Default for Ephemeral_Keys {
    fn default() -> Ephemeral_Keys {
        return Ephemeral_Keys {
            supported_groups: Vec::new(),
            x25519_priv: None,
            x448_priv: None,
            secp256r1_priv: None,
            secp384r1_priv: None,
            pqt_x25519mlkem768_decaps: mlkem::Decapsulation_Key::default(),
            pqt_x25519_priv: None,
        };
    }
}

/// init_ephemeral_keys generates keys for every supported group.
pub(crate) fn init_ephemeral_keys(
    keys: &mut Ephemeral_Keys,
    supported_groups: &[Named_Group],
) -> bool {
    clear_ephemeral_keys(keys);
    let mut did_generate = false;
    let mut i = 0usize;
    while i < supported_groups.len() {
        let group = supported_groups[i];
        match group {
            Named_Group::Unallocated_RESERVED => {}
            Named_Group::Secp256r1 => match curve_ecdh::private_key_generate(Curve::SECP256R1) {
                Some(k) => {
                    keys.secp256r1_priv = Some(k);
                    did_generate = true;
                }
                None => return false,
            },
            Named_Group::Secp384r1 => match curve_ecdh::private_key_generate(Curve::SECP384R1) {
                Some(k) => {
                    keys.secp384r1_priv = Some(k);
                    did_generate = true;
                }
                None => return false,
            },
            Named_Group::X25519 => match curve_ecdh::private_key_generate(Curve::X25519) {
                Some(k) => {
                    keys.x25519_priv = Some(k);
                    did_generate = true;
                }
                None => return false,
            },
            Named_Group::X448 => match curve_ecdh::private_key_generate(Curve::X448) {
                Some(k) => {
                    keys.x448_priv = Some(k);
                    did_generate = true;
                }
                None => return false,
            },
            Named_Group::X25519MLKEM768 => {
                match curve_ecdh::private_key_generate(Curve::X25519) {
                    Some(k) => keys.pqt_x25519_priv = Some(k),
                    None => return false,
                }
                if !mlkem::decapsulation_key_generate(&mut keys.pqt_x25519mlkem768_decaps) {
                    return false;
                }
                did_generate = true;
            }
        }
        i += 1;
    }
    keys.supported_groups = supported_groups.to_vec();
    return did_generate;
}

/// clear_ephemeral_keys clears all ephemeral key material.
pub(crate) fn clear_ephemeral_keys(keys: &mut Ephemeral_Keys) {
    mlkem::clear_decapsulation_key(&mut keys.pqt_x25519mlkem768_decaps);
    *keys = Ephemeral_Keys::default();
    return;
}

/// Handshake_Keys is the evolving TLS 1.3 handshake secret schedule.
pub(crate) struct Handshake_Keys {
    /// secret is the current handshake/master secret.
    pub secret: [u8; hash::MAX_DIGEST_SIZE],
    /// zero_hash is Hash("") for the selected hash algorithm.
    pub zero_hash: [u8; hash::MAX_DIGEST_SIZE],
    /// hash is the transcript hash algorithm.
    pub hash: hash::Algorithm,
}

impl Default for Handshake_Keys {
    fn default() -> Handshake_Keys {
        return Handshake_Keys {
            secret: [0u8; hash::MAX_DIGEST_SIZE],
            zero_hash: [0u8; hash::MAX_DIGEST_SIZE],
            hash: hash::Algorithm::Invalid,
        };
    }
}

/// init_handshake_keys initializes the key schedule for `hash_algo`.
pub(crate) fn init_handshake_keys(keys: &mut Handshake_Keys, hash_algo: hash::Algorithm) {
    keys.hash = hash_algo;
    let zero_len = hash::digest_size(hash_algo);
    let mut zbuf = [0u8; hash::MAX_DIGEST_SIZE];
    hash_bytes(hash_algo, &[], &mut zbuf[..zero_len]);
    let mut i = 0usize;
    while i < zero_len {
        keys.zero_hash[i] = zbuf[i];
        i += 1;
    }
    let mut out = [0u8; hash::MAX_DIGEST_SIZE];
    hkdf::extract(
        hash_algo,
        &ZEROES[..zero_len],
        &ZEROES[..zero_len],
        &mut out[..zero_len],
    );
    i = 0;
    while i < zero_len {
        keys.secret[i] = out[i];
        i += 1;
    }
    return;
}

/// clear_handshake_keys clears the handshake secret schedule.
pub(crate) fn clear_handshake_keys(keys: &mut Handshake_Keys) {
    *keys = Handshake_Keys::default();
    return;
}

fn handshake_keys_secret(keys: &Handshake_Keys) -> &[u8] {
    let len = hash::digest_size(keys.hash);
    return &keys.secret[..len];
}

/// update_handshake_keys advances the handshake secret with `entropy`.
pub(crate) fn update_handshake_keys(keys: &mut Handshake_Keys, entropy: &[u8]) {
    const LABEL_DERIVED: &[u8] = b"derived";
    let len = hash::digest_size(keys.hash);
    let mut secret = [0u8; hash::MAX_DIGEST_SIZE];
    let mut i = 0usize;
    while i < len {
        secret[i] = keys.secret[i];
        i += 1;
    }
    let mut empty_hash = [0u8; hash::MAX_DIGEST_SIZE];
    i = 0;
    while i < len {
        empty_hash[i] = keys.zero_hash[i];
        i += 1;
    }
    let mut derived = [0u8; hash::MAX_DIGEST_SIZE];
    hkdf_expand_label(
        keys.hash,
        &secret[..len],
        LABEL_DERIVED,
        &empty_hash[..len],
        &mut derived[..len],
    );
    let mut next = [0u8; hash::MAX_DIGEST_SIZE];
    hkdf::extract(keys.hash, &derived[..len], entropy, &mut next[..len]);
    i = 0;
    while i < len {
        keys.secret[i] = next[i];
        i += 1;
    }
    return;
}

/// update_handshake_keys_ephemeral performs the selected group's ECDH/KEM and updates the handshake secret with the shared secret.
pub(crate) fn update_handshake_keys_ephemeral(
    keys: &mut Handshake_Keys,
    private_keys: &Ephemeral_Keys,
    named_group: Named_Group,
    public_key_bytes: &[u8],
) -> bool {
    let mut supported = false;
    let mut i = 0usize;
    while i < private_keys.supported_groups.len() {
        if private_keys.supported_groups[i] == named_group {
            supported = true;
            break;
        }
        i += 1;
    }
    if !supported {
        return false;
    }
    let mut shared_secret_buf = [0u8; 64];
    let shared_len: usize;
    match named_group {
        Named_Group::X25519MLKEM768 => {
            let kem_sz = mlkem::CIPHERTEXTBYTES;
            let ecdh_sz = curve_ecdh::PUBLIC_KEY_SIZES[3];
            if public_key_bytes.len() != kem_sz + ecdh_sz {
                return false;
            }
            let mut kem_secret = [0u8; mlkem::SYMBYTES];
            if !mlkem::decaps(
                &private_keys.pqt_x25519mlkem768_decaps,
                &public_key_bytes[..kem_sz],
                &mut kem_secret,
            ) {
                return false;
            }
            let key_opt = &private_keys.pqt_x25519_priv;
            let key;
            match key_opt {
                Some(v) => key = v,
                None => return false,
            }
            let ecdh_opt = curve_ecdh::ecdh(key, &public_key_bytes[kem_sz..]);
            let ecdh_secret;
            match ecdh_opt {
                Some(v) => ecdh_secret = v,
                None => return false,
            }
            i = 0;
            while i < mlkem::SYMBYTES {
                shared_secret_buf[i] = kem_secret[i];
                i += 1;
            }
            i = 0;
            while i < ecdh_secret.len() && mlkem::SYMBYTES + i < 64 {
                shared_secret_buf[mlkem::SYMBYTES + i] = ecdh_secret[i];
                i += 1;
            }
            shared_len = mlkem::SYMBYTES + ecdh_secret.len();
        }
        Named_Group::X25519 => {
            if public_key_bytes.len() != 32 {
                return false;
            }
            let key_opt = &private_keys.x25519_priv;
            let key;
            match key_opt {
                Some(v) => key = v,
                None => return false,
            }
            let out_opt = curve_ecdh::ecdh(key, public_key_bytes);
            let out;
            match out_opt {
                Some(v) => out = v,
                None => return false,
            }
            i = 0;
            while i < out.len() {
                shared_secret_buf[i] = out[i];
                i += 1;
            }
            shared_len = out.len();
        }
        Named_Group::X448 => {
            if public_key_bytes.len() != 56 {
                return false;
            }
            let key_opt = &private_keys.x448_priv;
            let key;
            match key_opt {
                Some(v) => key = v,
                None => return false,
            }
            let out_opt = curve_ecdh::ecdh(key, public_key_bytes);
            let out;
            match out_opt {
                Some(v) => out = v,
                None => return false,
            }
            i = 0;
            while i < out.len() {
                shared_secret_buf[i] = out[i];
                i += 1;
            }
            shared_len = out.len();
        }
        Named_Group::Secp256r1 => {
            if public_key_bytes.len() != 65 {
                return false;
            }
            let key_opt = &private_keys.secp256r1_priv;
            let key;
            match key_opt {
                Some(v) => key = v,
                None => return false,
            }
            let out_opt = curve_ecdh::ecdh(key, public_key_bytes);
            let out;
            match out_opt {
                Some(v) => out = v,
                None => return false,
            }
            i = 0;
            while i < out.len() {
                shared_secret_buf[i] = out[i];
                i += 1;
            }
            shared_len = out.len();
        }
        Named_Group::Secp384r1 => {
            if public_key_bytes.len() != 97 {
                return false;
            }
            let key_opt = &private_keys.secp384r1_priv;
            let key;
            match key_opt {
                Some(v) => key = v,
                None => return false,
            }
            let out_opt = curve_ecdh::ecdh(key, public_key_bytes);
            let out;
            match out_opt {
                Some(v) => out = v,
                None => return false,
            }
            i = 0;
            while i < out.len() {
                shared_secret_buf[i] = out[i];
                i += 1;
            }
            shared_len = out.len();
        }
        Named_Group::Unallocated_RESERVED => return false,
    }
    update_handshake_keys(keys, &shared_secret_buf[..shared_len]);
    return true;
}

/// hkdf_expand_label implements TLS 1.3 HKDF-Expand-Label.
pub(crate) fn hkdf_expand_label(
    hash_algo: hash::Algorithm,
    secret: &[u8],
    label: &[u8],
    ctx: &[u8],
    dst: &mut [u8],
) {
    const PREFIX_LABEL: &[u8] = b"tls13 ";
    let l = PREFIX_LABEL.len() + label.len();
    if l > 255 || ctx.len() > 255 {
        panic!("tls: HKDF-Expand-Label label/context too long");
    }
    let mut info: Vec<u8> = Vec::with_capacity(2 + 1 + l + 1 + ctx.len());
    info.push((dst.len() >> 8) as u8);
    info.push(dst.len() as u8);
    info.push(l as u8);
    info.extend_from_slice(PREFIX_LABEL);
    info.extend_from_slice(label);
    info.push(ctx.len() as u8);
    info.extend_from_slice(ctx);
    hkdf::expand(hash_algo, secret, &info, dst);
    return;
}

/// Aead_State is a keyed AEAD state with IV and sequence number.
pub(crate) struct Aead_State {
    /// ctx is the AEAD context.
    pub ctx: Aead_Ctx,
    /// iv is the static IV.
    pub iv: [u8; AEAD_IV_SIZE],
    /// seq is the record sequence number.
    pub seq: u64,
    /// gen is the traffic-secret generation.
    pub gen: u64,
}

impl Default for Aead_State {
    fn default() -> Aead_State {
        return Aead_State {
            ctx: Aead_Ctx::None,
            iv: [0u8; AEAD_IV_SIZE],
            seq: 0,
            gen: 0,
        };
    }
}

/// Connection_Secrets holds application traffic secrets and AEAD states.
pub(crate) struct Connection_Secrets {
    /// client_secret is the client application traffic secret.
    pub client_secret: [u8; hash::MAX_DIGEST_SIZE],
    /// server_secret is the server application traffic secret.
    pub server_secret: [u8; hash::MAX_DIGEST_SIZE],
    /// client_aead is the client-direction AEAD state.
    pub client_aead: Aead_State,
    /// server_aead is the server-direction AEAD state.
    pub server_aead: Aead_State,
    /// hash is the transcript hash algorithm.
    pub hash: hash::Algorithm,
    /// aead is the AEAD algorithm.
    pub aead: Aead_Algorithm,
    /// client_random is the ClientHello random for key logging.
    pub client_random: [u8; 32],
    /// unsafe_secret_logger writes TLS key log lines when set.
    pub unsafe_secret_logger: Option<File>,
    /// is_client reports this endpoint's role.
    pub is_client: bool,
}

impl Default for Connection_Secrets {
    fn default() -> Connection_Secrets {
        return Connection_Secrets {
            client_secret: [0u8; hash::MAX_DIGEST_SIZE],
            server_secret: [0u8; hash::MAX_DIGEST_SIZE],
            client_aead: Aead_State::default(),
            server_aead: Aead_State::default(),
            hash: hash::Algorithm::Invalid,
            aead: Aead_Algorithm::Invalid,
            client_random: [0u8; 32],
            unsafe_secret_logger: None,
            is_client: false,
        };
    }
}

fn to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
        i += 1;
    }
    return out;
}

/// init_connection_secrets derives handshake traffic secrets and AEAD keys.
pub(crate) fn init_connection_secrets(
    secrets: &mut Connection_Secrets,
    handshake_keys: &Handshake_Keys,
    running_hash: &hash::Context,
    aead_algo: Aead_Algorithm,
    is_client: bool,
    client_random: &[u8],
    unsafe_secret_logger: Option<File>,
) {
    const LABEL_CLIENT: &[u8] = b"c hs traffic";
    const LABEL_SERVER: &[u8] = b"s hs traffic";
    secrets.hash = handshake_keys.hash;
    secrets.aead = aead_algo;
    secrets.is_client = is_client;
    secrets.unsafe_secret_logger = unsafe_secret_logger;

    let hlen = hash::digest_size(secrets.hash);
    let mut transcript_hash = [0u8; hash::MAX_DIGEST_SIZE];
    hash_final_clone(running_hash, &mut transcript_hash[..hlen]);

    let mut sc = [0u8; hash::MAX_DIGEST_SIZE];
    let mut ss = [0u8; hash::MAX_DIGEST_SIZE];
    hkdf_expand_label(
        secrets.hash,
        handshake_keys_secret(handshake_keys),
        LABEL_CLIENT,
        &transcript_hash[..hlen],
        &mut sc[..hlen],
    );
    hkdf_expand_label(
        secrets.hash,
        handshake_keys_secret(handshake_keys),
        LABEL_SERVER,
        &transcript_hash[..hlen],
        &mut ss[..hlen],
    );
    let mut i = 0usize;
    while i < hlen {
        secrets.client_secret[i] = sc[i];
        secrets.server_secret[i] = ss[i];
        i += 1;
    }
    if !client_random.is_empty() || secrets.unsafe_secret_logger.is_some() {
        if client_random.len() == 32 {
            i = 0;
            while i < 32 {
                secrets.client_random[i] = client_random[i];
                i += 1;
            }
        }
        if secrets.unsafe_secret_logger.is_some() {
            let random_hex = to_hex(&secrets.client_random);
            let client_hex = to_hex(&sc[..hlen]);
            let server_hex = to_hex(&ss[..hlen]);
            match secrets.unsafe_secret_logger.as_mut() {
                Some(logger) => {
                    let _ = writeln!(
                        logger,
                        "CLIENT_HANDSHAKE_TRAFFIC_SECRET {} {}",
                        random_hex, client_hex
                    );
                    let _ = writeln!(
                        logger,
                        "SERVER_HANDSHAKE_TRAFFIC_SECRET {} {}",
                        random_hex, server_hex
                    );
                    let _ = logger.flush();
                }
                None => {}
            }
        }
    }
    update_connection_aead(secrets, true, false);
    update_connection_aead(secrets, false, false);
    return;
}

/// finished_connection_secrets derives application traffic secrets.
pub(crate) fn finished_connection_secrets(
    secrets: &mut Connection_Secrets,
    handshake_keys: &mut Handshake_Keys,
    running_hash: &hash::Context,
) {
    const LABEL_CLIENT: &[u8] = b"c ap traffic";
    const LABEL_SERVER: &[u8] = b"s ap traffic";
    let hlen = hash::digest_size(secrets.hash);
    let mut transcript_hash = [0u8; hash::MAX_DIGEST_SIZE];
    hash_final_clone(running_hash, &mut transcript_hash[..hlen]);

    // Derive the master secret.
    update_handshake_keys(handshake_keys, &ZEROES[..hlen]);

    let mut sc = [0u8; hash::MAX_DIGEST_SIZE];
    let mut ss = [0u8; hash::MAX_DIGEST_SIZE];
    hkdf_expand_label(
        secrets.hash,
        handshake_keys_secret(handshake_keys),
        LABEL_CLIENT,
        &transcript_hash[..hlen],
        &mut sc[..hlen],
    );
    hkdf_expand_label(
        secrets.hash,
        handshake_keys_secret(handshake_keys),
        LABEL_SERVER,
        &transcript_hash[..hlen],
        &mut ss[..hlen],
    );
    let mut i = 0usize;
    while i < hlen {
        secrets.client_secret[i] = sc[i];
        secrets.server_secret[i] = ss[i];
        i += 1;
    }
    secrets.client_aead.gen = 0;
    secrets.server_aead.gen = 0;
    update_connection_aead(secrets, true, true);
    update_connection_aead(secrets, false, true);
    return;
}

/// can_update_connection_secret reports whether a rekey is permitted by the algorithm epoch limit.
pub(crate) fn can_update_connection_secret(secrets: &Connection_Secrets, is_send: bool) -> bool {
    let max_epoch: u64;
    match secrets.aead {
        Aead_Algorithm::AES_GCM_128 => max_epoch = 1u64 << 48,
        Aead_Algorithm::AES_GCM_256 => max_epoch = 0,
        Aead_Algorithm::CHACHA20POLY1305 => max_epoch = 0,
        Aead_Algorithm::Invalid => max_epoch = 0,
    }
    let state = if is_send == secrets.is_client {
        &secrets.client_aead
    } else {
        &secrets.server_aead
    };
    return state.gen.wrapping_add(1) != max_epoch;
}

/// should_update_connection_secret reports whether the sequence number has reached the proactive rekey threshold.
pub(crate) fn should_update_connection_secret(secrets: &Connection_Secrets, is_send: bool) -> bool {
    if !can_update_connection_secret(secrets, is_send) {
        return false;
    }
    let threshold: u64;
    match secrets.aead {
        Aead_Algorithm::AES_GCM_128 => threshold = 1u64 << 24,
        Aead_Algorithm::AES_GCM_256 => threshold = 1u64 << 24,
        Aead_Algorithm::CHACHA20POLY1305 => threshold = 1u64 << 63,
        Aead_Algorithm::Invalid => threshold = 1u64 << 63,
    }
    let state = if is_send == secrets.is_client {
        &secrets.client_aead
    } else {
        &secrets.server_aead
    };
    return state.seq >= threshold;
}

/// update_connection_secret ratchets the traffic secret with "traffic upd".
pub(crate) fn update_connection_secret(secrets: &mut Connection_Secrets, is_send: bool) {
    const LABEL_UPDATE: &[u8] = b"traffic upd";
    let hlen = hash::digest_size(secrets.hash);
    let mut secret = [0u8; hash::MAX_DIGEST_SIZE];
    let mut i = 0usize;
    if secrets.is_client {
        if is_send {
            while i < hlen {
                secret[i] = secrets.client_secret[i];
                i += 1;
            }
        } else {
            while i < hlen {
                secret[i] = secrets.server_secret[i];
                i += 1;
            }
        }
    } else {
        if is_send {
            while i < hlen {
                secret[i] = secrets.server_secret[i];
                i += 1;
            }
        } else {
            while i < hlen {
                secret[i] = secrets.client_secret[i];
                i += 1;
            }
        }
    }
    let mut next = [0u8; hash::MAX_DIGEST_SIZE];
    hkdf_expand_label(
        secrets.hash,
        &secret[..hlen],
        LABEL_UPDATE,
        &[],
        &mut next[..hlen],
    );
    i = 0;
    if secrets.is_client {
        if is_send {
            while i < hlen {
                secrets.client_secret[i] = next[i];
                i += 1;
            }
        } else {
            while i < hlen {
                secrets.server_secret[i] = next[i];
                i += 1;
            }
        }
    } else {
        if is_send {
            while i < hlen {
                secrets.server_secret[i] = next[i];
                i += 1;
            }
        } else {
            while i < hlen {
                secrets.client_secret[i] = next[i];
                i += 1;
            }
        }
    }
    update_connection_aead(secrets, is_send == secrets.is_client, true);
    return;
}

fn update_connection_aead(secrets: &mut Connection_Secrets, is_client: bool, debug_log: bool) {
    let hlen = hash::digest_size(secrets.hash);
    let klen = crate::tls_crypto::aead_key_size(secrets.aead);
    let mut key = [0u8; 32];
    let mut secret = [0u8; hash::MAX_DIGEST_SIZE];
    if is_client {
        let mut i = 0usize;
        while i < hlen {
            secret[i] = secrets.client_secret[i];
            i += 1;
        }
    } else {
        let mut i = 0usize;
        while i < hlen {
            secret[i] = secrets.server_secret[i];
            i += 1;
        }
    }
    let mut iv = [0u8; AEAD_IV_SIZE];
    hkdf_expand_label(secrets.hash, &secret[..hlen], b"key", &[], &mut key[..klen]);
    if is_client {
        aead_init(&mut secrets.client_aead.ctx, secrets.aead, &key[..klen]);
    } else {
        aead_init(&mut secrets.server_aead.ctx, secrets.aead, &key[..klen]);
    }
    hkdf_expand_label(secrets.hash, &secret[..hlen], b"iv", &[], &mut iv);
    if is_client {
        secrets.client_aead.iv = iv;
    } else {
        secrets.server_aead.iv = iv;
    }
    if secrets.unsafe_secret_logger.is_some() && debug_log {
        let random_hex = to_hex(&secrets.client_random);
        let secret_hex = to_hex(&secret[..hlen]);
        let gen = if is_client {
            secrets.client_aead.gen
        } else {
            secrets.server_aead.gen
        };
        match secrets.unsafe_secret_logger.as_mut() {
            Some(logger) => {
                if is_client {
                    let _ = writeln!(
                        logger,
                        "CLIENT_TRAFFIC_SECRET_{} {} {}",
                        gen, random_hex, secret_hex
                    );
                } else {
                    let _ = writeln!(
                        logger,
                        "SERVER_TRAFFIC_SECRET_{} {} {}",
                        gen, random_hex, secret_hex
                    );
                }
                let _ = logger.flush();
            }
            None => {}
        }
    }
    let mut i = 0usize;
    while i < 32 {
        key[i] = 0;
        i += 1;
    }
    if is_client {
        secrets.client_aead.seq = 0;
        secrets.client_aead.gen += 1;
    } else {
        secrets.server_aead.seq = 0;
        secrets.server_aead.gen += 1;
    }
    return;
}

/// derive_connection_finished computes Finished verify_data from secrets.
pub(crate) fn derive_connection_finished(
    secrets: &Connection_Secrets,
    transcript_hash: &hash::Context,
    dst: &mut [u8],
    is_client: bool,
) {
    let hlen = hash::digest_size(secrets.hash);
    let mut key = [0u8; hash::MAX_DIGEST_SIZE];
    let mut secret = [0u8; hash::MAX_DIGEST_SIZE];
    let mut i = 0usize;
    if is_client {
        while i < hlen {
            secret[i] = secrets.client_secret[i];
            i += 1;
        }
    } else {
        while i < hlen {
            secret[i] = secrets.server_secret[i];
            i += 1;
        }
    }
    hkdf_expand_label(
        secrets.hash,
        &secret[..hlen],
        b"finished",
        &[],
        &mut key[..hlen],
    );
    hash_final_clone(transcript_hash, &mut dst[..hlen]);
    let transcript_copy = dst[..hlen].to_vec();
    hmac::sum(
        secrets.hash,
        &mut dst[..hlen],
        &transcript_copy,
        &key[..hlen],
    );
    return;
}

/// verify_connection_finished constant-time verifies Finished verify_data.
pub(crate) fn verify_connection_finished(
    secrets: &Connection_Secrets,
    transcript_hash: &hash::Context,
    verify_data: &[u8],
    is_client: bool,
) -> bool {
    let hlen = hash::digest_size(secrets.hash);
    let mut derived = [0u8; hash::MAX_DIGEST_SIZE];
    derive_connection_finished(secrets, transcript_hash, &mut derived, !is_client);
    if verify_data.len() != hlen {
        return false;
    }
    let mut v = 0u8;
    let mut i = 0usize;
    while i < hlen {
        v |= derived[i] ^ verify_data[i];
        i += 1;
    }
    return v == 0;
}

/// clear_connection_secrets wipes traffic secrets and resets AEAD states.
pub(crate) fn clear_connection_secrets(secrets: &mut Connection_Secrets) {
    let mut i = 0usize;
    while i < hash::MAX_DIGEST_SIZE {
        secrets.client_secret[i] = 0;
        secrets.server_secret[i] = 0;
        i += 1;
    }
    aead_reset(&mut secrets.client_aead.ctx);
    aead_reset(&mut secrets.server_aead.ctx);
    secrets.unsafe_secret_logger = None;
    return;
}
