//!

use crate::curve_ecdh;
use crate::hash;
use crate::mlkem;
use crate::tls_api::{Error, General_Error, Protocol_Error, Socket};
use crate::tls_buffer::*;
use crate::tls_constants::{alpn_to_string, Alpn_Protocols, SNI_MAX_HOSTNAME_SIZE};
use crate::tls_crypto::{hash_final_clone, hash_len};
use crate::tls_internal::*;
use crate::tls_key_schedule::*;
use crate::tls_params::*;
use crate::x509;
use std::fs::File;
use std::io::ErrorKind;
use std::net::TcpStream;

const MAX_SERVER_RESPONSES_SIZE: usize = 256 * 1024;

fn to_x509_hash(a: hash::Algorithm) -> x509::hash::Algorithm {
    match a {
        hash::Algorithm::Invalid => return x509::hash::Algorithm::Invalid,
        hash::Algorithm::BLAKE2B => return x509::hash::Algorithm::BLAKE2B,
        hash::Algorithm::BLAKE2S => return x509::hash::Algorithm::BLAKE2S,
        hash::Algorithm::SHA224 => return x509::hash::Algorithm::SHA224,
        hash::Algorithm::SHA256 => return x509::hash::Algorithm::SHA256,
        hash::Algorithm::SHA384 => return x509::hash::Algorithm::SHA384,
        hash::Algorithm::SHA512 => return x509::hash::Algorithm::SHA512,
        hash::Algorithm::SHA512_256 => return x509::hash::Algorithm::SHA512_256,
        hash::Algorithm::SHA3_224 => return x509::hash::Algorithm::SHA3_224,
        hash::Algorithm::SHA3_256 => return x509::hash::Algorithm::SHA3_256,
        hash::Algorithm::SHA3_384 => return x509::hash::Algorithm::SHA3_384,
        hash::Algorithm::SHA3_512 => return x509::hash::Algorithm::SHA3_512,
        hash::Algorithm::SM3 => return x509::hash::Algorithm::SM3,
        hash::Algorithm::Legacy_KECCAK_224 => return x509::hash::Algorithm::Legacy_KECCAK_224,
        hash::Algorithm::Legacy_KECCAK_256 => return x509::hash::Algorithm::Legacy_KECCAK_256,
        hash::Algorithm::Legacy_KECCAK_384 => return x509::hash::Algorithm::Legacy_KECCAK_384,
        hash::Algorithm::Legacy_KECCAK_512 => return x509::hash::Algorithm::Legacy_KECCAK_512,
        hash::Algorithm::Insecure_MD5 => return x509::hash::Algorithm::Insecure_MD5,
        hash::Algorithm::Insecure_SHA1 => return x509::hash::Algorithm::Insecure_SHA1,
    }
}

fn proto_err(p: Protocol_Error) -> Error {
    return Error::Protocol(p);
}

fn gen_err(g: General_Error) -> Error {
    return Error::General(g);
}

fn is_ip_host(host: &str) -> bool {
    let b = host.as_bytes();
    if b.len() == 0 {
        return false;
    }
    let mut i = 0usize;
    while i < b.len() {
        if b[i] == b':' {
            return true;
        }
        i += 1;
    }
    let mut parts = 0usize;
    let mut cur_digits = 0usize;
    i = 0;
    while i < b.len() {
        let c = b[i];
        if c >= b'0' && c <= b'9' {
            cur_digits += 1;
        } else if c == b'.' {
            if cur_digits == 0 {
                return false;
            }
            parts += 1;
            cur_digits = 0;
        } else {
            return false;
        }
        i += 1;
    }
    return parts == 3 && cur_digits > 0;
}

fn cipher_suite_from_u16(v: u16) -> Option<Cipher_Suite> {
    match v {
        0x1301 => return Some(Cipher_Suite::TLS_AES_128_GCM_SHA256),
        0x1302 => return Some(Cipher_Suite::TLS_AES_256_GCM_SHA384),
        0x1303 => return Some(Cipher_Suite::TLS_CHACHA20_POLY1305_SHA256),
        _ => return None,
    }
}

fn signature_scheme_from_u16(v: u16) -> Option<Signature_Scheme> {
    match v {
        0x0401 => return Some(Signature_Scheme::Rsa_Pkcs1_Sha256),
        0x0501 => return Some(Signature_Scheme::Rsa_Pkcs1_Sha384),
        0x0601 => return Some(Signature_Scheme::Rsa_Pkcs1_Sha512),
        0x0403 => return Some(Signature_Scheme::Ecdsa_Secp256r1_Sha256),
        0x0503 => return Some(Signature_Scheme::Ecdsa_Secp384r1_Sha384),
        0x0804 => return Some(Signature_Scheme::Rsa_Pss_Rsae_Sha256),
        0x0805 => return Some(Signature_Scheme::Rsa_Pss_Rsae_Sha384),
        0x0806 => return Some(Signature_Scheme::Rsa_Pss_Rsae_Sha512),
        0x0807 => return Some(Signature_Scheme::Ed25519),
        0x0809 => return Some(Signature_Scheme::Rsa_Pss_Pss_Sha256),
        0x080A => return Some(Signature_Scheme::Rsa_Pss_Pss_Sha384),
        0x080B => return Some(Signature_Scheme::Rsa_Pss_Pss_Sha512),
        0x0201 => return Some(Signature_Scheme::Rsa_Pkcs1_Sha1),
        0x0203 => return Some(Signature_Scheme::Ecdsa_Sha1),
        _ => return None,
    }
}

fn named_group_from_u16(v: u16) -> Option<Named_Group> {
    match v {
        0x0017 => return Some(Named_Group::Secp256r1),
        0x0018 => return Some(Named_Group::Secp384r1),
        0x001D => return Some(Named_Group::X25519),
        0x001E => return Some(Named_Group::X448),
        0x11EC => return Some(Named_Group::X25519MLKEM768),
        0x0000 => return Some(Named_Group::Unallocated_RESERVED),
        _ => return None,
    }
}

/// client_handshake performs a TLS 1.3 client handshake over `net_socket`.
pub(crate) fn client_handshake(
    socket: &mut Socket,
    net_socket: TcpStream,
    host_name: &str,
    store: Option<&crate::cert_store::Store>,
    alpn_protocols: &[Alpn_Protocols],
    unsafe_skip_verify: bool,
    unsafe_secret_logger: Option<File>,
) -> Error {
    match net_socket.set_nonblocking(false) {
        Ok(_) => {}
        Err(_) => return gen_err(General_Error::Nonblocking_Socket),
    }
    let err = client_handshake_inner(
        socket,
        net_socket,
        host_name,
        store,
        alpn_protocols,
        unsafe_skip_verify,
        unsafe_secret_logger,
    );
    if err != Error::None {
        clear_connection_secrets(&mut socket._state.secrets);
    }
    socket._state.err = err;
    return err;
}

fn client_handshake_inner(
    socket: &mut Socket,
    net_socket: TcpStream,
    host_name: &str,
    store: Option<&crate::cert_store::Store>,
    alpn_protocols: &[Alpn_Protocols],
    unsafe_skip_verify: bool,
    unsafe_secret_logger: Option<File>,
) -> Error {
    if host_name.len() > SNI_MAX_HOSTNAME_SIZE {
        return gen_err(General_Error::Invalid_SNI_Hostname);
    }
    let sni_host = if is_ip_host(host_name) { "" } else { host_name };

    let mut record_buf = Buffer::default();
    buffer_init_len(
        &mut record_buf,
        TLS13_MAX_RECORD_SIZE + TLS13_MAX_AEAD_OVERHEAD,
        false,
    );
    let cipher_suites: &[Cipher_Suite] = if crate::aes::is_hardware_accelerated() {
        &CIPHER_SUITES_HW_AES
    } else {
        &CIPHER_SUITES
    };

    let mut running_hash = hash::empty_context();
    socket.fd = Some(net_socket);
    socket.alpn_protocol = Alpn_Protocols::None;
    socket._state.err = Error::None;
    socket._state.handshaked = false;
    socket._state.rx_closed = false;
    clear_connection_secrets(&mut socket._state.secrets);
    socket._state.secrets = Connection_Secrets::default();

    let mut ephemeral_keys = Ephemeral_Keys::default();
    if !init_ephemeral_keys(&mut ephemeral_keys, &SUPPORTED_GROUPS) {
        return gen_err(General_Error::Failed_Key_Share_Generation);
    }

    let ch = do_client_hello(
        socket,
        &mut record_buf,
        &ephemeral_keys,
        cipher_suites,
        sni_host,
        alpn_protocols,
    );
    let client_random;
    let client_session_id;
    match ch {
        (r, s, e) => {
            if e != Error::None {
                return e;
            }
            client_random = r;
            client_session_id = s;
        }
    }

    let mut handshake_keys = Handshake_Keys::default();
    let sh_err = do_server_hello(
        socket,
        &mut handshake_keys,
        &mut ephemeral_keys,
        &mut running_hash,
        &record_buf,
        &client_session_id,
        &client_random,
        cipher_suites,
        unsafe_secret_logger,
    );
    if sh_err != Error::None {
        return sh_err;
    }
    clear_ephemeral_keys(&mut ephemeral_keys);

    let mut msgs_buf = Buffer::default();
    let me = buffer_make(&mut msgs_buf, MAX_SERVER_RESPONSES_SIZE);
    if me != Error::None {
        let _ = buffer_send_alert(&mut record_buf, socket, Alert_Description::Internal_Error);
        return me;
    }
    let mut allow_change_cipher_spec = true;

    // Receive EncryptedExtensions.
    let mut msg: Vec<u8>;
    {
        let m = buffer_read_handshake_msg(
            &mut msgs_buf,
            &mut record_buf,
            socket,
            true,
            &mut allow_change_cipher_spec,
        );
        match m {
            (v, e) => {
                if e != Error::None {
                    return e;
                }
                msg = v;
            }
        }
        if msg[0] as u8 != Handshake_Type::Encrypted_Extensions as u8 {
            let _ = buffer_send_alert(
                &mut record_buf,
                socket,
                Alert_Description::Unexpected_Message,
            );
            return proto_err(Protocol_Error::Unexpected_Message);
        }
        let body = &msg[4..];
        if body.len() < 2 {
            let _ = buffer_send_alert(&mut record_buf, socket, Alert_Description::Decode_Error);
            return proto_err(Protocol_Error::Decode_Error);
        }
        let l = ((body[0] as usize) << 8) | (body[1] as usize);
        if body.len() - 2 != l {
            let _ = buffer_send_alert(&mut record_buf, socket, Alert_Description::Decode_Error);
            return proto_err(Protocol_Error::Decode_Error);
        }
        let mut i = 2usize;
        let mut got_sni = false;
        let mut got_supported_groups = false;
        while body.len() - i >= 4 {
            let ext_type = ((body[i] as u16) << 8) | (body[i + 1] as u16);
            i += 2;
            let ext_len = ((body[i] as usize) << 8) | (body[i + 1] as usize);
            i += 2;
            if body.len() - i < ext_len {
                let _ = buffer_send_alert(&mut record_buf, socket, Alert_Description::Decode_Error);
                return proto_err(Protocol_Error::Decode_Error);
            }
            let edata = &body[i..i + ext_len];
            i += ext_len;
            if ext_type == Extension_Type::Server_Name as u16 {
                if got_sni || sni_host.is_empty() {
                    let _ = buffer_send_alert(
                        &mut record_buf,
                        socket,
                        Alert_Description::Illegal_Parameter,
                    );
                    return proto_err(Protocol_Error::Illegal_Parameter);
                }
                if edata.len() != 0 {
                    let _ = buffer_send_alert(
                        &mut record_buf,
                        socket,
                        Alert_Description::Illegal_Parameter,
                    );
                    return proto_err(Protocol_Error::Illegal_Parameter);
                }
                got_sni = true;
            } else if ext_type == Extension_Type::Application_Layer_Protocol_Negotiation as u16 {
                if edata.len() < 3 || alpn_protocols.len() == 0 {
                    let _ =
                        buffer_send_alert(&mut record_buf, socket, Alert_Description::Decode_Error);
                    return proto_err(Protocol_Error::Decode_Error);
                }
                if socket.alpn_protocol != Alpn_Protocols::None {
                    let _ = buffer_send_alert(
                        &mut record_buf,
                        socket,
                        Alert_Description::Illegal_Parameter,
                    );
                    return proto_err(Protocol_Error::Illegal_Parameter);
                }
                let alpn_ext_len = ((edata[0] as usize) << 8) | (edata[1] as usize);
                let proto_list = &edata[2..];
                if proto_list.len() != alpn_ext_len {
                    let _ =
                        buffer_send_alert(&mut record_buf, socket, Alert_Description::Decode_Error);
                    return proto_err(Protocol_Error::Decode_Error);
                }
                let proto_len = proto_list[0] as usize;
                let proto_data = &proto_list[1..];
                if proto_data.len() != proto_len {
                    let _ =
                        buffer_send_alert(&mut record_buf, socket, Alert_Description::Decode_Error);
                    return proto_err(Protocol_Error::Decode_Error);
                }
                let proto_str = match std::str::from_utf8(proto_data) {
                    Ok(v) => v,
                    Err(_) => {
                        let _ = buffer_send_alert(
                            &mut record_buf,
                            socket,
                            Alert_Description::Decode_Error,
                        );
                        return proto_err(Protocol_Error::Decode_Error);
                    }
                };
                let mut ai = 0usize;
                while ai < alpn_protocols.len() {
                    if proto_str == alpn_to_string(alpn_protocols[ai]) {
                        socket.alpn_protocol = alpn_protocols[ai];
                        break;
                    }
                    ai += 1;
                }
                if socket.alpn_protocol == Alpn_Protocols::None {
                    let _ = buffer_send_alert(
                        &mut record_buf,
                        socket,
                        Alert_Description::Illegal_Parameter,
                    );
                    return proto_err(Protocol_Error::Illegal_Parameter);
                }
            } else if ext_type == Extension_Type::Supported_Groups as u16 {
                if got_supported_groups {
                    let _ = buffer_send_alert(
                        &mut record_buf,
                        socket,
                        Alert_Description::Illegal_Parameter,
                    );
                    return proto_err(Protocol_Error::Illegal_Parameter);
                }
                if edata.len() <= 4 || (edata.len() & 1) != 0 {
                    let _ =
                        buffer_send_alert(&mut record_buf, socket, Alert_Description::Decode_Error);
                    return proto_err(Protocol_Error::Decode_Error);
                }
                let groups_len = ((edata[0] as usize) << 8) | (edata[1] as usize);
                if groups_len != edata.len() - 2 {
                    let _ =
                        buffer_send_alert(&mut record_buf, socket, Alert_Description::Decode_Error);
                    return proto_err(Protocol_Error::Decode_Error);
                }
                got_supported_groups = true;
            } else {
                let _ = buffer_send_alert(
                    &mut record_buf,
                    socket,
                    Alert_Description::Illegal_Parameter,
                );
                return proto_err(Protocol_Error::Illegal_Parameter);
            }
        }
        if i != body.len() {
            let _ = buffer_send_alert(&mut record_buf, socket, Alert_Description::Decode_Error);
            return proto_err(Protocol_Error::Decode_Error);
        }
        hash::update(&mut running_hash, &msg);
        buffer_trim_read(&mut msgs_buf);
    }

    // Maybe receive CertificateRequest.
    let mut got_certificate_request = false;
    let mut certificate_request_ctx: Vec<u8> = Vec::new();
    {
        let m = buffer_read_handshake_msg(
            &mut msgs_buf,
            &mut record_buf,
            socket,
            true,
            &mut allow_change_cipher_spec,
        );
        match m {
            (v, e) => {
                if e != Error::None {
                    return e;
                }
                msg = v;
            }
        }
        if msg.len() < 4 {
            let _ = buffer_send_alert(&mut record_buf, socket, Alert_Description::Decode_Error);
            return proto_err(Protocol_Error::Decode_Error);
        }
        if msg[0] as u8 == Handshake_Type::Certificate_Request as u8 {
            let mut cb = Buffer::default();
            let body_len = msg.len() - 4;
            buffer_init_len(&mut cb, body_len, false);
            let mut k = 0usize;
            while k < body_len {
                cb.b[k] = msg[4 + k];
                k += 1;
            }
            cb.off = body_len;
            let req = do_certificate_request(socket, &mut cb, &mut record_buf);
            let ctx;
            match req {
                Ok(v) => ctx = v,
                Err(e) => {
                    return e;
                }
            }
            certificate_request_ctx.extend_from_slice(&ctx);
            got_certificate_request = true;
            hash::update(&mut running_hash, &msg);
            buffer_trim_read(&mut msgs_buf);
        }
    }

    // Receive Certificate.
    let leaf_cert: x509::Certificate;
    {
        if msg.len() < 4 || msg[0] as u8 != Handshake_Type::Certificate as u8 {
            if msg.is_empty() {
                let m = buffer_read_handshake_msg(
                    &mut msgs_buf,
                    &mut record_buf,
                    socket,
                    true,
                    &mut allow_change_cipher_spec,
                );
                match m {
                    (v, e) => {
                        if e != Error::None {
                            return e;
                        }
                        msg = v;
                    }
                }
            }
            if msg.len() == 0 || msg[0] as u8 != Handshake_Type::Certificate as u8 {
                let _ = buffer_send_alert(
                    &mut record_buf,
                    socket,
                    Alert_Description::Unexpected_Message,
                );
                return proto_err(Protocol_Error::Unexpected_Message);
            }
        }
        let cert_res = do_certificate(
            socket,
            &msg[4..],
            &mut record_buf,
            host_name,
            store,
            unsafe_skip_verify,
        );
        match cert_res {
            Ok(v) => leaf_cert = v,
            Err(e) => {
                return e;
            }
        }
        hash::update(&mut running_hash, &msg);
        buffer_trim_read(&mut msgs_buf);
    }

    // Receive CertificateVerify.
    {
        let m = buffer_read_handshake_msg(
            &mut msgs_buf,
            &mut record_buf,
            socket,
            true,
            &mut allow_change_cipher_spec,
        );
        match m {
            (v, e) => {
                if e != Error::None {
                    return e;
                }
                msg = v;
            }
        }
        if msg.len() < 4 || msg[0] as u8 != Handshake_Type::Certificate_Verify as u8 {
            let _ = buffer_send_alert(
                &mut record_buf,
                socket,
                Alert_Description::Unexpected_Message,
            );
            return proto_err(Protocol_Error::Unexpected_Message);
        }
        let body = &msg[4..];
        if body.len() < 4 {
            let _ = buffer_send_alert(&mut record_buf, socket, Alert_Description::Decode_Error);
            return proto_err(Protocol_Error::Decode_Error);
        }
        let sig_algo_raw = ((body[0] as u16) << 8) | (body[1] as u16);
        let sig_len = ((body[2] as usize) << 8) | (body[3] as usize);
        if sig_len != body.len() - 4 {
            let _ = buffer_send_alert(&mut record_buf, socket, Alert_Description::Decrypt_Error);
            return proto_err(Protocol_Error::Decode_Error);
        }
        let algo_opt = signature_scheme_from_u16(sig_algo_raw);
        let sig_algo;
        match algo_opt {
            Some(v) => sig_algo = v,
            None => {
                let _ =
                    buffer_send_alert(&mut record_buf, socket, Alert_Description::Decrypt_Error);
                return proto_err(Protocol_Error::Decrypt_Error);
            }
        }
        let hash_algo = signature_scheme_hash(sig_algo);
        if hash_algo == hash::Algorithm::Invalid && sig_algo != Signature_Scheme::Ed25519 {
            let _ = buffer_send_alert(&mut record_buf, socket, Alert_Description::Decrypt_Error);
            return proto_err(Protocol_Error::Decrypt_Error);
        }
        let sig = &body[4..];
        let hlen = hash_len(&running_hash);
        let mut transcript_hash = [0u8; hash::MAX_DIGEST_SIZE];
        hash_final_clone(&running_hash, &mut transcript_hash[..hlen]);
        let mut sig_msg: Vec<u8> = Vec::with_capacity(64 + 34 + 64);
        sig_msg.extend_from_slice(&CERTIFICATE_VERIFY_PREFIX);
        sig_msg.extend_from_slice(&SERVER_CERTIFICATE_VERIFY_PREFIX);
        sig_msg.extend_from_slice(&transcript_hash[..hlen]);
        let pk_type = signature_scheme_to_x509_public_key(sig_algo);
        if pk_type != leaf_cert.public_key_algorithm {
            let _ = buffer_send_alert(&mut record_buf, socket, Alert_Description::Decrypt_Error);
            return proto_err(Protocol_Error::Decrypt_Error);
        }
        let sig_ok: bool;
        let x509_hash = to_x509_hash(hash_algo);
        match pk_type {
            x509::Public_Key_Algorithm::RSA => {
                let pub_opt = x509::rsa::public_key_set_bytes(&leaf_cert.rsa_n, &leaf_cert.rsa_e);
                let pub_key;
                match pub_opt {
                    Some(v) => pub_key = v,
                    None => {
                        let _ = buffer_send_alert(
                            &mut record_buf,
                            socket,
                            Alert_Description::Decrypt_Error,
                        );
                        return proto_err(Protocol_Error::Decrypt_Error);
                    }
                }
                if sig_algo == Signature_Scheme::Rsa_Pkcs1_Sha256
                    || sig_algo == Signature_Scheme::Rsa_Pkcs1_Sha384
                    || sig_algo == Signature_Scheme::Rsa_Pkcs1_Sha512
                {
                    sig_ok = x509::rsa::verify_pkcs1(&pub_key, x509_hash, &sig_msg, sig, false);
                } else {
                    let salt_len = hash::digest_size(hash_algo);
                    sig_ok = x509::rsa::verify_pss(
                        &pub_key, x509_hash, salt_len, &sig_msg, sig, false, None,
                    );
                }
            }
            x509::Public_Key_Algorithm::ECDSA_P256 => {
                let pub_opt = x509::ec::p256().point_from_sec1(&leaf_cert.ec_point);
                match pub_opt {
                    Some(_) => {}
                    None => {
                        let _ = buffer_send_alert(
                            &mut record_buf,
                            socket,
                            Alert_Description::Decrypt_Error,
                        );
                        return proto_err(Protocol_Error::Decrypt_Error);
                    }
                }
                sig_ok = x509::ec::ecdsa_verify_asn1(
                    x509::ec::p256(),
                    &leaf_cert.ec_point,
                    x509_hash,
                    &sig_msg,
                    sig,
                );
            }
            x509::Public_Key_Algorithm::ECDSA_P384 => {
                let pub_opt = x509::ec::p384().point_from_sec1(&leaf_cert.ec_point);
                match pub_opt {
                    Some(_) => {}
                    None => {
                        let _ = buffer_send_alert(
                            &mut record_buf,
                            socket,
                            Alert_Description::Decrypt_Error,
                        );
                        return proto_err(Protocol_Error::Decrypt_Error);
                    }
                }
                sig_ok = x509::ec::ecdsa_verify_asn1(
                    x509::ec::p384(),
                    &leaf_cert.ec_point,
                    x509_hash,
                    &sig_msg,
                    sig,
                );
            }
            x509::Public_Key_Algorithm::Ed25519 => {
                sig_ok = x509::ed25519::ed25519_verify(&leaf_cert.ec_point, &sig_msg, sig);
            }
            x509::Public_Key_Algorithm::Unknown => {
                sig_ok = false;
            }
            x509::Public_Key_Algorithm::ECDSA_P521 => {
                sig_ok = false;
            }
        }
        if !sig_ok {
            let _ = buffer_send_alert(&mut record_buf, socket, Alert_Description::Decrypt_Error);
            return proto_err(Protocol_Error::Decrypt_Error);
        }
        hash::update(&mut running_hash, &msg);
        buffer_trim_read(&mut msgs_buf);
    }

    // Receive Finished.
    {
        let m = buffer_read_handshake_msg(
            &mut msgs_buf,
            &mut record_buf,
            socket,
            true,
            &mut allow_change_cipher_spec,
        );
        match m {
            (v, e) => {
                if e != Error::None {
                    return e;
                }
                msg = v;
            }
        }
        if msg.len() < 4 || msg[0] as u8 != Handshake_Type::Finished as u8 {
            let _ = buffer_send_alert(
                &mut record_buf,
                socket,
                Alert_Description::Unexpected_Message,
            );
            return proto_err(Protocol_Error::Unexpected_Message);
        }
        if !verify_connection_finished(&socket._state.secrets, &running_hash, &msg[4..], true) {
            let _ = buffer_send_alert(&mut record_buf, socket, Alert_Description::Decrypt_Error);
            return proto_err(Protocol_Error::Decrypt_Error);
        }
        hash::update(&mut running_hash, &msg);
        if buffer_unread_len(&msgs_buf) != 0 {
            let _ = buffer_send_alert(
                &mut record_buf,
                socket,
                Alert_Description::Unexpected_Message,
            );
            return proto_err(Protocol_Error::Unexpected_Message);
        }
    }

    // Send ChangeCipherSpec.
    let ccs = buffer_send_change_cipher_spec(socket);
    if ccs != Error::None {
        return ccs;
    }

    // Application traffic secrets use the transcript through server Finished.
    if got_certificate_request {
        let mut client_hash = hash::empty_context();
        let ew = buffer_write_empty_certificate(
            &mut record_buf,
            &certificate_request_ctx[..],
            &mut running_hash,
            &mut client_hash,
        );
        if ew != Error::None {
            return ew;
        }
        let sr = buffer_send_record(&mut record_buf, socket);
        if sr != Error::None {
            return sr;
        }
        let sf = buffer_send_finished(&mut record_buf, socket, &client_hash);
        if sf != Error::None {
            return sf;
        }
        hash::reset(&mut client_hash);
    } else {
        let sf = buffer_send_finished(&mut record_buf, socket, &running_hash);
        if sf != Error::None {
            return sf;
        }
    }

    finished_connection_secrets(
        &mut socket._state.secrets,
        &mut handshake_keys,
        &running_hash,
    );

    socket._state.handshaked = true;
    clear_handshake_keys(&mut handshake_keys);
    hash::reset(&mut running_hash);
    return Error::None;
}

fn do_client_hello(
    socket: &mut Socket,
    buf: &mut Buffer,
    ephemeral_keys: &Ephemeral_Keys,
    cipher_suites: &[Cipher_Suite],
    host_name: &str,
    alpn_protocols: &[Alpn_Protocols],
) -> (Vec<u8>, Vec<u8>, Error) {
    let mut scratch = [0u8; 32 + mlkem::ENCAPSKEYBYTES];
    let mut suites_u16: Vec<u16> = Vec::with_capacity(cipher_suites.len());
    let mut i = 0usize;
    while i < cipher_suites.len() {
        suites_u16.push(cipher_suites[i] as u16);
        i += 1;
    }

    buffer_clear(buf);
    buffer_unchecked_write_u8(buf, Content_Type::Handshake as u8);
    buffer_unchecked_write_u16(buf, TLS10_PROTOCOL_VERSION);
    let tls_plaintext_len_off = buffer_len(buf);
    buffer_unchecked_write_u16(buf, 0);
    buffer_unchecked_write_u8(buf, Handshake_Type::Client_Hello as u8);
    let client_hello_len_off = buffer_len(buf);
    buffer_unchecked_write_u24(buf, 0);
    buffer_unchecked_write_u16(buf, TLS12_PROTOCOL_VERSION);

    let mut r = [0u8; RANDOM_SIZE + LEGACY_SESSION_ID_SIZE];
    if !crate::crypto_rand::rand_bytes(&mut r) {
        return (
            Vec::new(),
            Vec::new(),
            proto_err(Protocol_Error::Internal_Error),
        );
    }
    let client_random_off = buffer_len(buf);
    let w1 = buffer_write_bytes(buf, &r[..RANDOM_SIZE]);
    if w1 != Error::None {
        return (Vec::new(), Vec::new(), w1);
    }
    let session_id_off = buffer_len(buf) + 1;
    let w2 = buffer_write_opaque_bytes(buf, &r[RANDOM_SIZE..], 1);
    if w2 != Error::None {
        return (Vec::new(), Vec::new(), w2);
    }
    let w3 = buffer_write_opaque_u16s(buf, &suites_u16, 2);
    if w3 != Error::None {
        return (Vec::new(), Vec::new(), w3);
    }
    let zeros = [0u8];
    let w4 = buffer_write_opaque_bytes(buf, &zeros, 1);
    if w4 != Error::None {
        return (Vec::new(), Vec::new(), w4);
    }
    let extensions_len_off = buffer_len(buf);
    let w5 = buffer_write_u16(buf, 0);
    if w5 != Error::None {
        return (Vec::new(), Vec::new(), w5);
    }

    // supported_versions
    let w6 = buffer_write_u16(buf, Extension_Type::Supported_Versions as u16);
    if w6 != Error::None {
        return (Vec::new(), Vec::new(), w6);
    }
    let w7 = buffer_write_u16(buf, 1 + 2);
    if w7 != Error::None {
        return (Vec::new(), Vec::new(), w7);
    }
    let versions = [TLS13_PROTOCOL_VERSION];
    let w8 = buffer_write_opaque_u16s(buf, &versions, 1);
    if w8 != Error::None {
        return (Vec::new(), Vec::new(), w8);
    }

    if host_name.len() != 0 {
        let host = host_name.as_bytes();
        let l = host.len();
        if 2 + 1 + 2 + l > u16::MAX as usize {
            return (Vec::new(), Vec::new(), Error::IO(ErrorKind::InvalidInput));
        }
        let e1 = buffer_write_u16(buf, Extension_Type::Server_Name as u16);
        if e1 != Error::None {
            return (Vec::new(), Vec::new(), e1);
        }
        let e2 = buffer_write_u16(buf, (2 + 1 + 2 + l) as u16);
        if e2 != Error::None {
            return (Vec::new(), Vec::new(), e2);
        }
        let e3 = buffer_write_u16(buf, (1 + 2 + l) as u16);
        if e3 != Error::None {
            return (Vec::new(), Vec::new(), e3);
        }
        let e4 = buffer_write_u8(buf, Name_Type::Host_Name as u8);
        if e4 != Error::None {
            return (Vec::new(), Vec::new(), e4);
        }
        let e5 = buffer_write_opaque_bytes(buf, host, 2);
        if e5 != Error::None {
            return (Vec::new(), Vec::new(), e5);
        }
    }

    // signature_algorithms
    {
        let e1 = buffer_write_u16(buf, Extension_Type::Signature_Algorithms as u16);
        if e1 != Error::None {
            return (Vec::new(), Vec::new(), e1);
        }
        let l = SIGNATURE_SCHEMES.len() * 2;
        if 2 + 2 + l > u16::MAX as usize {
            return (Vec::new(), Vec::new(), Error::IO(ErrorKind::InvalidInput));
        }
        let e2 = buffer_write_u16(buf, (2 + l) as u16);
        if e2 != Error::None {
            return (Vec::new(), Vec::new(), e2);
        }
        let e3 = buffer_write_opaque_u16s(buf, &SIGNATURE_SCHEMES, 2);
        if e3 != Error::None {
            return (Vec::new(), Vec::new(), e3);
        }
    }

    // supported_groups
    {
        let e1 = buffer_write_u16(buf, Extension_Type::Supported_Groups as u16);
        if e1 != Error::None {
            return (Vec::new(), Vec::new(), e1);
        }
        let mut groups_u16: Vec<u16> = Vec::with_capacity(ephemeral_keys.supported_groups.len());
        let mut gi = 0usize;
        while gi < ephemeral_keys.supported_groups.len() {
            groups_u16.push(ephemeral_keys.supported_groups[gi] as u16);
            gi += 1;
        }
        let l = groups_u16.len() * 2;
        if 2 + 2 + l > u16::MAX as usize {
            return (Vec::new(), Vec::new(), Error::IO(ErrorKind::InvalidInput));
        }
        let e2 = buffer_write_u16(buf, (2 + l) as u16);
        if e2 != Error::None {
            return (Vec::new(), Vec::new(), e2);
        }
        let e3 = buffer_write_opaque_u16s(buf, &groups_u16, 2);
        if e3 != Error::None {
            return (Vec::new(), Vec::new(), e3);
        }
    }

    // key_share
    {
        let e1 = buffer_write_u16(buf, Extension_Type::Key_Share as u16);
        if e1 != Error::None {
            return (Vec::new(), Vec::new(), e1);
        }
        let ext_len_off = buffer_len(buf);
        let e2 = buffer_write_u16(buf, 0);
        if e2 != Error::None {
            return (Vec::new(), Vec::new(), e2);
        }
        let e3 = buffer_write_u16(buf, 0);
        if e3 != Error::None {
            return (Vec::new(), Vec::new(), e3);
        }
        let mut gi = 0usize;
        while gi < ephemeral_keys.supported_groups.len() {
            let group = ephemeral_keys.supported_groups[gi];
            gi += 1;
            match group {
                Named_Group::X25519MLKEM768 => {
                    let e = buffer_write_u16(buf, Named_Group::X25519MLKEM768 as u16);
                    if e != Error::None {
                        return (Vec::new(), Vec::new(), e);
                    }
                    if !mlkem::decapsulation_key_encaps_bytes(
                        &ephemeral_keys.pqt_x25519mlkem768_decaps,
                        &mut scratch[..mlkem::ENCAPSKEYBYTES],
                    ) {
                        return (
                            Vec::new(),
                            Vec::new(),
                            gen_err(General_Error::Failed_Key_Share_Generation),
                        );
                    }
                    let key_opt = &ephemeral_keys.pqt_x25519_priv;
                    let key;
                    match key_opt {
                        Some(v) => key = v,
                        None => {
                            return (
                                Vec::new(),
                                Vec::new(),
                                gen_err(General_Error::Failed_Key_Share_Generation),
                            );
                        }
                    }
                    let pub_b = curve_ecdh::private_key_public_bytes(key);
                    let mut k = 0usize;
                    while k < pub_b.len() && mlkem::ENCAPSKEYBYTES + k < scratch.len() {
                        scratch[mlkem::ENCAPSKEYBYTES + k] = pub_b[k];
                        k += 1;
                    }
                    let e2 = buffer_write_opaque_bytes(buf, &scratch, 2);
                    if e2 != Error::None {
                        return (Vec::new(), Vec::new(), e2);
                    }
                }
                Named_Group::X25519 => {
                    let e = buffer_write_u16(buf, Named_Group::X25519 as u16);
                    if e != Error::None {
                        return (Vec::new(), Vec::new(), e);
                    }
                    let key_opt = &ephemeral_keys.x25519_priv;
                    let key;
                    match key_opt {
                        Some(v) => key = v,
                        None => {
                            return (
                                Vec::new(),
                                Vec::new(),
                                gen_err(General_Error::Failed_Key_Share_Generation),
                            );
                        }
                    }
                    let pub_b = curve_ecdh::private_key_public_bytes(key);
                    let e2 = buffer_write_opaque_bytes(buf, &pub_b, 2);
                    if e2 != Error::None {
                        return (Vec::new(), Vec::new(), e2);
                    }
                }
                Named_Group::X448 => {
                    let e = buffer_write_u16(buf, Named_Group::X448 as u16);
                    if e != Error::None {
                        return (Vec::new(), Vec::new(), e);
                    }
                    let key_opt = &ephemeral_keys.x448_priv;
                    let key;
                    match key_opt {
                        Some(v) => key = v,
                        None => {
                            return (
                                Vec::new(),
                                Vec::new(),
                                gen_err(General_Error::Failed_Key_Share_Generation),
                            );
                        }
                    }
                    let pub_b = curve_ecdh::private_key_public_bytes(key);
                    let e2 = buffer_write_opaque_bytes(buf, &pub_b, 2);
                    if e2 != Error::None {
                        return (Vec::new(), Vec::new(), e2);
                    }
                }
                Named_Group::Secp256r1 => {
                    let e = buffer_write_u16(buf, Named_Group::Secp256r1 as u16);
                    if e != Error::None {
                        return (Vec::new(), Vec::new(), e);
                    }
                    let key_opt = &ephemeral_keys.secp256r1_priv;
                    let key;
                    match key_opt {
                        Some(v) => key = v,
                        None => {
                            return (
                                Vec::new(),
                                Vec::new(),
                                gen_err(General_Error::Failed_Key_Share_Generation),
                            );
                        }
                    }
                    let pub_b = curve_ecdh::private_key_public_bytes(key);
                    let e2 = buffer_write_opaque_bytes(buf, &pub_b, 2);
                    if e2 != Error::None {
                        return (Vec::new(), Vec::new(), e2);
                    }
                }
                Named_Group::Secp384r1 => {
                    let e = buffer_write_u16(buf, Named_Group::Secp384r1 as u16);
                    if e != Error::None {
                        return (Vec::new(), Vec::new(), e);
                    }
                    let key_opt = &ephemeral_keys.secp384r1_priv;
                    let key;
                    match key_opt {
                        Some(v) => key = v,
                        None => {
                            return (
                                Vec::new(),
                                Vec::new(),
                                gen_err(General_Error::Failed_Key_Share_Generation),
                            );
                        }
                    }
                    let pub_b = curve_ecdh::private_key_public_bytes(key);
                    let e2 = buffer_write_opaque_bytes(buf, &pub_b, 2);
                    if e2 != Error::None {
                        return (Vec::new(), Vec::new(), e2);
                    }
                }
                Named_Group::Unallocated_RESERVED => {}
            }
        }
        let off = buffer_len(buf);
        let ext_len = off - (ext_len_off + 2);
        let list_len = off - (ext_len_off + 4);
        buf.b[ext_len_off] = (ext_len >> 8) as u8;
        buf.b[ext_len_off + 1] = ext_len as u8;
        buf.b[ext_len_off + 2] = (list_len >> 8) as u8;
        buf.b[ext_len_off + 3] = list_len as u8;
    }

    // application_layer_protocol_negotiation
    if alpn_protocols.len() != 0 {
        let e1 = buffer_write_u16(
            buf,
            Extension_Type::Application_Layer_Protocol_Negotiation as u16,
        );
        if e1 != Error::None {
            return (Vec::new(), Vec::new(), e1);
        }
        let ext_len_off = buffer_len(buf);
        let e2 = buffer_write_u16(buf, 0);
        if e2 != Error::None {
            return (Vec::new(), Vec::new(), e2);
        }
        let e3 = buffer_write_u16(buf, 0);
        if e3 != Error::None {
            return (Vec::new(), Vec::new(), e3);
        }
        let mut ai = 0usize;
        while ai < alpn_protocols.len() {
            let s = alpn_to_string(alpn_protocols[ai]);
            if s.len() == 0 || s.len() > u8::MAX as usize {
                return (Vec::new(), Vec::new(), Error::IO(ErrorKind::InvalidInput));
            }
            let e = buffer_write_opaque_bytes(buf, s.as_bytes(), 1);
            if e != Error::None {
                return (Vec::new(), Vec::new(), e);
            }
            ai += 1;
        }
        let off = buffer_len(buf);
        let ext_len = off - (ext_len_off + 2);
        let list_len = off - (ext_len_off + 4);
        buf.b[ext_len_off] = (ext_len >> 8) as u8;
        buf.b[ext_len_off + 1] = ext_len as u8;
        buf.b[ext_len_off + 2] = (list_len >> 8) as u8;
        buf.b[ext_len_off + 3] = list_len as u8;
    }

    // TLS 1.2 backward compatibility.
    {
        let e1 = buffer_write_u16(buf, Extension_Type::Renegotiaton_Info as u16);
        if e1 != Error::None {
            return (Vec::new(), Vec::new(), e1);
        }
        let e2 = buffer_write_u16(buf, 1);
        if e2 != Error::None {
            return (Vec::new(), Vec::new(), e2);
        }
        let e3 = buffer_write_u8(buf, 0);
        if e3 != Error::None {
            return (Vec::new(), Vec::new(), e3);
        }
        let e4 = buffer_write_u16(buf, Extension_Type::Ec_Point_Formats as u16);
        if e4 != Error::None {
            return (Vec::new(), Vec::new(), e4);
        }
        let e5 = buffer_write_u16(buf, 2);
        if e5 != Error::None {
            return (Vec::new(), Vec::new(), e5);
        }
        let z = [0u8];
        let e6 = buffer_write_opaque_bytes(buf, &z, 1);
        if e6 != Error::None {
            return (Vec::new(), Vec::new(), e6);
        }
    }

    let off = buffer_len(buf);
    let outer_len = off - (tls_plaintext_len_off + 2);
    buf.b[tls_plaintext_len_off] = (outer_len >> 8) as u8;
    buf.b[tls_plaintext_len_off + 1] = outer_len as u8;
    let ch_len = off - (client_hello_len_off + 3);
    buf.b[client_hello_len_off] = ((ch_len >> 16) & 0xff) as u8;
    buf.b[client_hello_len_off + 1] = ((ch_len >> 8) & 0xff) as u8;
    buf.b[client_hello_len_off + 2] = (ch_len & 0xff) as u8;
    let ext_len = off - (extensions_len_off + 2);
    buf.b[extensions_len_off] = (ext_len >> 8) as u8;
    buf.b[extensions_len_off + 1] = ext_len as u8;

    let send_err = buffer_send(buf, socket);
    if send_err != Error::None {
        return (Vec::new(), Vec::new(), send_err);
    }
    let client_random = buffer_bytes_at(buf, client_random_off)[..RANDOM_SIZE].to_vec();
    let session_id = buffer_bytes_at(buf, session_id_off)[..LEGACY_SESSION_ID_SIZE].to_vec();
    return (client_random, session_id, Error::None);
}

fn do_server_hello(
    socket: &mut Socket,
    handshake_keys: &mut Handshake_Keys,
    ephemeral_keys: &mut Ephemeral_Keys,
    running_hash: &mut hash::Context,
    client_hello: &Buffer,
    client_session_id: &[u8],
    client_random: &[u8],
    cipher_suites: &[Cipher_Suite],
    unsafe_secret_logger: Option<File>,
) -> Error {
    let mut record_buf = Buffer::default();
    buffer_init_len(&mut record_buf, TLS13_MAX_RECORD_SIZE, false);
    let rec = buffer_recv_unprotected_handshake_record(
        &mut record_buf,
        socket,
        Handshake_Type::Server_Hello,
    );
    let content_type = rec.0;
    let err = rec.1;
    if err != Error::None {
        if content_type == Content_Type::Alert {
            if buffer_unread_len(&record_buf) == 2 {
                let lv = buffer_unchecked_read_u8(&mut record_buf);
                let dv = buffer_unchecked_read_u8(&mut record_buf);
                let level_opt = if lv == 1 {
                    Some(Alert_Level::Warning)
                } else if lv == 2 {
                    Some(Alert_Level::Fatal)
                } else {
                    None
                };
                let desc_opt = alert_desc_from_u8(dv);
                let level;
                match level_opt {
                    Some(v) => level = v,
                    None => return proto_err(Protocol_Error::Decode_Error),
                }
                let desc;
                match desc_opt {
                    Some(v) => desc = v,
                    None => return proto_err(Protocol_Error::Decode_Error),
                }
                return alert_to_error(level, desc);
            }
            return proto_err(Protocol_Error::Decode_Error);
        }
        let _ = buffer_send_early_alert(socket, error_to_alert(err));
        return err;
    }
    if buffer_unread_len(&record_buf) < 2 + RANDOM_SIZE + 1 + LEGACY_SESSION_ID_SIZE + 2 + 1 + 2 {
        let _ = buffer_send_early_alert(socket, Alert_Description::Decode_Error);
        return proto_err(Protocol_Error::Decode_Error);
    }
    if buffer_unchecked_read_u16(&mut record_buf) != TLS12_PROTOCOL_VERSION {
        let _ = buffer_send_early_alert(socket, Alert_Description::Protocol_Version);
        return proto_err(Protocol_Error::Protocol_Version);
    }
    let mut tmp = [0u8; RANDOM_SIZE];
    buffer_unchecked_read_bytes(&mut record_buf, &mut tmp);
    if tmp == HELLO_RETRY_REQUEST_RANDOM {
        let _ = buffer_send_early_alert(socket, Alert_Description::Unexpected_Message);
        return proto_err(Protocol_Error::Unexpected_Message);
    }
    let session_id_len = buffer_unchecked_read_u8(&mut record_buf);
    if session_id_len as usize != LEGACY_SESSION_ID_SIZE {
        let _ = buffer_send_early_alert(socket, Alert_Description::Illegal_Parameter);
        return proto_err(Protocol_Error::Illegal_Parameter);
    }
    buffer_unchecked_read_bytes(&mut record_buf, &mut tmp);
    if tmp.as_slice() != client_session_id {
        let _ = buffer_send_early_alert(socket, Alert_Description::Illegal_Parameter);
        return proto_err(Protocol_Error::Illegal_Parameter);
    }
    let cs_raw = buffer_unchecked_read_u16(&mut record_buf);
    let cs_opt = cipher_suite_from_u16(cs_raw);
    let cs;
    match cs_opt {
        Some(v) => cs = v,
        None => {
            let _ = buffer_send_early_alert(socket, Alert_Description::Illegal_Parameter);
            return proto_err(Protocol_Error::Illegal_Parameter);
        }
    }
    let mut found_cs = false;
    let mut ci = 0usize;
    while ci < cipher_suites.len() {
        if cipher_suites[ci] == cs {
            found_cs = true;
            break;
        }
        ci += 1;
    }
    if !found_cs {
        let _ = buffer_send_early_alert(socket, Alert_Description::Illegal_Parameter);
        return proto_err(Protocol_Error::Illegal_Parameter);
    }
    socket.cipher_suite = cs;
    if buffer_unchecked_read_u8(&mut record_buf) != 0 {
        let _ = buffer_send_early_alert(socket, Alert_Description::Illegal_Parameter);
        return proto_err(Protocol_Error::Illegal_Parameter);
    }
    let hash_algo = cipher_suite_hash(cs);
    let aead_algo = cipher_suite_aead(cs);
    hash::init(running_hash, hash_algo);
    let ch_bytes = buffer_bytes_at(client_hello, TLS_RECORD_HEADER_SIZE).to_vec();
    hash::update(running_hash, &ch_bytes);
    let sh_bytes = buffer_bytes_at(&record_buf, TLS_RECORD_HEADER_SIZE).to_vec();
    hash::update(running_hash, &sh_bytes);
    init_handshake_keys(handshake_keys, hash_algo);

    let extensions_len = buffer_unchecked_read_u16(&mut record_buf) as usize;
    if buffer_unread_len(&record_buf) != extensions_len {
        let _ = buffer_send_early_alert(socket, Alert_Description::Decode_Error);
        return proto_err(Protocol_Error::Decode_Error);
    }
    let mut got_version = false;
    let mut got_key_share = false;
    let mut named_group: Option<Named_Group> = None;
    let mut key_share_bytes: Vec<u8> = Vec::new();
    let mut is_tls13 = false;
    while buffer_unread_len(&record_buf) >= 4 {
        let ext_type = buffer_unchecked_read_u16(&mut record_buf);
        let edata_res = buffer_read_opaque_bytes(&mut record_buf, 2);
        let edata;
        match edata_res {
            Ok(v) => edata = v,
            Err(_) => {
                let _ = buffer_send_early_alert(socket, Alert_Description::Decode_Error);
                return proto_err(Protocol_Error::Decode_Error);
            }
        }
        if ext_type == Extension_Type::Supported_Versions as u16 {
            if got_version {
                let _ = buffer_send_early_alert(socket, Alert_Description::Illegal_Parameter);
                return proto_err(Protocol_Error::Illegal_Parameter);
            }
            got_version = true;
            if edata.len() != 2 {
                let _ = buffer_send_early_alert(socket, Alert_Description::Decode_Error);
                return proto_err(Protocol_Error::Decode_Error);
            }
            let ver = ((edata[0] as u16) << 8) | (edata[1] as u16);
            is_tls13 = ver == TLS13_PROTOCOL_VERSION;
        } else if ext_type == Extension_Type::Key_Share as u16 {
            if got_key_share {
                let _ = buffer_send_early_alert(socket, Alert_Description::Illegal_Parameter);
                return proto_err(Protocol_Error::Illegal_Parameter);
            }
            got_key_share = true;
            if edata.len() < 4 {
                let _ = buffer_send_early_alert(socket, Alert_Description::Decode_Error);
                return proto_err(Protocol_Error::Decode_Error);
            }
            let ng_raw = ((edata[0] as u16) << 8) | (edata[1] as u16);
            named_group = named_group_from_u16(ng_raw);
            let kex_len = ((edata[2] as usize) << 8) | (edata[3] as usize);
            key_share_bytes = edata[4..].to_vec();
            if kex_len != key_share_bytes.len() {
                let _ = buffer_send_early_alert(socket, Alert_Description::Decode_Error);
                return proto_err(Protocol_Error::Decode_Error);
            }
        } else {
            let _ = buffer_send_early_alert(socket, Alert_Description::Unsupported_Extension);
            return proto_err(Protocol_Error::Unsupported_Extension);
        }
    }
    if !is_tls13 {
        let _ = buffer_send_early_alert(socket, Alert_Description::Illegal_Parameter);
        return proto_err(Protocol_Error::Illegal_Parameter);
    }
    if !got_key_share {
        let _ = buffer_send_early_alert(socket, Alert_Description::Missing_Extension);
        return proto_err(Protocol_Error::Missing_Extension);
    }
    if buffer_unread_len(&record_buf) != 0 {
        let _ = buffer_send_early_alert(socket, Alert_Description::Decode_Error);
        return proto_err(Protocol_Error::Decode_Error);
    }
    let ng;
    match named_group {
        Some(v) => ng = v,
        None => {
            let _ = buffer_send_early_alert(socket, Alert_Description::General_Error);
            return proto_err(Protocol_Error::General_Error);
        }
    }
    if !update_handshake_keys_ephemeral(handshake_keys, ephemeral_keys, ng, &key_share_bytes) {
        let _ = buffer_send_early_alert(socket, Alert_Description::General_Error);
        return proto_err(Protocol_Error::General_Error);
    }
    clear_ephemeral_keys(ephemeral_keys);
    let log_random: &[u8] = if unsafe_secret_logger.is_some() {
        client_random
    } else {
        &[]
    };
    init_connection_secrets(
        &mut socket._state.secrets,
        handshake_keys,
        running_hash,
        aead_algo,
        true,
        log_random,
        unsafe_secret_logger,
    );
    return Error::None;
}

fn alert_desc_from_u8(v: u8) -> Option<Alert_Description> {
    match v {
        0 => return Some(Alert_Description::Close_Notify),
        10 => return Some(Alert_Description::Unexpected_Message),
        20 => return Some(Alert_Description::Bad_Record_Mac),
        21 => return Some(Alert_Description::Decryption_Failed_RESERVED),
        22 => return Some(Alert_Description::Record_Overflow),
        30 => return Some(Alert_Description::Decompression_Failure_RESERVED),
        40 => return Some(Alert_Description::Handshake_Failure),
        41 => return Some(Alert_Description::No_Certificate_RESERVED),
        42 => return Some(Alert_Description::Bad_Certificate),
        43 => return Some(Alert_Description::Unsupported_Certificate),
        44 => return Some(Alert_Description::Certificate_Revoked),
        45 => return Some(Alert_Description::Certificate_Expired),
        46 => return Some(Alert_Description::Certificate_Unknown),
        47 => return Some(Alert_Description::Illegal_Parameter),
        48 => return Some(Alert_Description::Unknown_Ca),
        49 => return Some(Alert_Description::Access_Denied),
        50 => return Some(Alert_Description::Decode_Error),
        51 => return Some(Alert_Description::Decrypt_Error),
        60 => return Some(Alert_Description::Export_Restriction_RESERVED),
        70 => return Some(Alert_Description::Protocol_Version),
        71 => return Some(Alert_Description::Insufficient_Security),
        80 => return Some(Alert_Description::Internal_Error),
        86 => return Some(Alert_Description::Inappropriate_Fallback),
        90 => return Some(Alert_Description::User_Canceled),
        100 => return Some(Alert_Description::No_Renegotiation_RESERVED),
        109 => return Some(Alert_Description::Missing_Extension),
        110 => return Some(Alert_Description::Unsupported_Extension),
        111 => return Some(Alert_Description::Certificate_Unobtainable_RESERVED),
        112 => return Some(Alert_Description::Unrecognized_Name),
        113 => return Some(Alert_Description::Bad_Certificate_Status_Response),
        114 => return Some(Alert_Description::Bad_Certificate_Hash_Value_RESERVED),
        115 => return Some(Alert_Description::Unknown_Psk_Identity),
        116 => return Some(Alert_Description::Certificate_Required),
        117 => return Some(Alert_Description::General_Error),
        120 => return Some(Alert_Description::No_Application_Protocol),
        _ => return None,
    }
}

fn do_certificate_request(
    socket: &mut Socket,
    buf: &mut Buffer,
    record_buf: &mut Buffer,
) -> Result<Vec<u8>, Error> {
    let ctx_res = buffer_read_opaque_bytes(buf, 1);
    let ctx;
    match ctx_res {
        Ok(v) => ctx = v,
        Err(e) => return Err(e),
    }
    let len_res = buffer_read_u16(buf);
    let extensions_len;
    match len_res {
        Ok(v) => extensions_len = v as usize,
        Err(e) => return Err(e),
    }
    if buffer_unread_len(buf) != extensions_len {
        let _ = buffer_send_alert(record_buf, socket, Alert_Description::Decode_Error);
        return Err(proto_err(Protocol_Error::Decode_Error));
    }
    let mut got_signature_algorithms = false;
    let mut got_duplicate_unsupported = false;
    let mut unsupported_extensions: u8 = 0;
    while buffer_unread_len(buf) >= 4 {
        let ext_type = buffer_unchecked_read_u16(buf);
        let edata_res = buffer_read_opaque_bytes(buf, 2);
        let edata;
        match edata_res {
            Ok(v) => edata = v,
            Err(e) => return Err(e),
        }
        let extension_len = edata.len();
        let forbidden = match ext_type {
            13 => false,
            5 => false,
            27 => false,
            34 => false,
            47 => false,
            48 => false,
            50 => false,
            52 => false,
            _ => true,
        };
        if forbidden {
            let _ = buffer_send_alert(record_buf, socket, Alert_Description::Unsupported_Extension);
            return Err(proto_err(Protocol_Error::Unsupported_Extension));
        }
        if ext_type == Extension_Type::Signature_Algorithms as u16 {
            if got_signature_algorithms {
                got_signature_algorithms = false;
                break;
            }
            got_signature_algorithms = true;
            if (extension_len & 1) != 0 || extension_len < 4 {
                let _ = buffer_send_alert(record_buf, socket, Alert_Description::Decode_Error);
                return Err(proto_err(Protocol_Error::Decode_Error));
            }
            let list_len = ((edata[0] as usize) << 8) | (edata[1] as usize);
            if list_len != extension_len - 2 {
                let _ = buffer_send_alert(record_buf, socket, Alert_Description::Decode_Error);
                return Err(proto_err(Protocol_Error::Decode_Error));
            }
        } else if ext_type == Extension_Type::Status_Request as u16 {
            if &unsupported_extensions & (1 << 0) != 0 {
                got_duplicate_unsupported = true;
                break;
            }
            unsupported_extensions |= 1 << 0;
        } else if ext_type == Extension_Type::Compress_Certificate as u16 {
            if &unsupported_extensions & (1 << 1) != 0 {
                got_duplicate_unsupported = true;
                break;
            }
            unsupported_extensions |= 1 << 1;
        } else if ext_type == Extension_Type::Delegated_Credential as u16 {
            if &unsupported_extensions & (1 << 2) != 0 {
                got_duplicate_unsupported = true;
                break;
            }
            unsupported_extensions |= 1 << 2;
        } else if ext_type == Extension_Type::Certificate_Authorities as u16 {
            if &unsupported_extensions & (1 << 3) != 0 {
                got_duplicate_unsupported = true;
                break;
            }
            unsupported_extensions |= 1 << 3;
        } else if ext_type == Extension_Type::Oid_Filters as u16 {
            if &unsupported_extensions & (1 << 4) != 0 {
                got_duplicate_unsupported = true;
                break;
            }
            unsupported_extensions |= 1 << 4;
        } else if ext_type == Extension_Type::Signature_Algorithms_Cert as u16 {
            if &unsupported_extensions & (1 << 5) != 0 {
                got_duplicate_unsupported = true;
                break;
            }
            unsupported_extensions |= 1 << 5;
        } else if ext_type == Extension_Type::Transparency_Info as u16 {
            if &unsupported_extensions & (1 << 6) != 0 {
                got_duplicate_unsupported = true;
                break;
            }
            unsupported_extensions |= 1 << 6;
        }
    }
    if !got_signature_algorithms {
        let _ = buffer_send_alert(record_buf, socket, Alert_Description::Missing_Extension);
        return Err(proto_err(Protocol_Error::Missing_Extension));
    }
    if got_duplicate_unsupported {
        let _ = buffer_send_alert(record_buf, socket, Alert_Description::Illegal_Parameter);
        return Err(proto_err(Protocol_Error::Illegal_Parameter));
    }
    if buffer_unread_len(buf) != 0 {
        let _ = buffer_send_alert(record_buf, socket, Alert_Description::Decode_Error);
        return Err(proto_err(Protocol_Error::Decode_Error));
    }
    return Ok(ctx);
}

fn do_certificate(
    socket: &mut Socket,
    body: &[u8],
    record_buf: &mut Buffer,
    host_name: &str,
    store: Option<&crate::cert_store::Store>,
    unsafe_skip_verify: bool,
) -> Result<x509::Certificate, Error> {
    if body.len() == 0 {
        return Err(Error::IO(ErrorKind::UnexpectedEof));
    }
    let mut pos = 0usize;
    if body[pos] != 0 {
        let _ = buffer_send_alert(record_buf, socket, Alert_Description::Illegal_Parameter);
        return Err(proto_err(Protocol_Error::Illegal_Parameter));
    }
    pos += 1;
    if body.len() - pos < 3 {
        return Err(Error::IO(ErrorKind::UnexpectedEof));
    }
    let certs_len =
        ((body[pos] as usize) << 16) | ((body[pos + 1] as usize) << 8) | (body[pos + 2] as usize);
    pos += 3;
    if certs_len != body.len() - pos {
        return Err(Error::IO(ErrorKind::UnexpectedEof));
    }
    let mut cert_chain: Vec<x509::Certificate> = Vec::new();
    let mut leaf: Option<x509::Certificate> = None;
    let mut n = 0usize;
    while pos < body.len() {
        if body.len() - pos < 3 {
            return Err(Error::IO(ErrorKind::UnexpectedEof));
        }
        let der_len = ((body[pos] as usize) << 16)
            | ((body[pos + 1] as usize) << 8)
            | (body[pos + 2] as usize);
        pos += 3;
        if body.len() - pos < der_len + 2 {
            return Err(Error::IO(ErrorKind::UnexpectedEof));
        }
        let cert_der = &body[pos..pos + der_len];
        pos += der_len;
        let ext_len = ((body[pos] as usize) << 8) | (body[pos + 1] as usize);
        pos += 2;
        if ext_len != 0 {
            let _ = buffer_send_alert(record_buf, socket, Alert_Description::Illegal_Parameter);
            return Err(proto_err(Protocol_Error::Illegal_Parameter));
        }
        let parsed = x509::parse(cert_der);
        match parsed {
            Ok(cert) => {
                if n == 0 {
                    leaf = Some(cert);
                } else {
                    cert_chain.push(cert);
                }
            }
            Err(_) => {
                let _ = buffer_send_alert(record_buf, socket, Alert_Description::Bad_Certificate);
                return Err(proto_err(Protocol_Error::Bad_Certificate));
            }
        }
        n += 1;
    }
    if n == 0 {
        let _ = buffer_send_alert(record_buf, socket, Alert_Description::Illegal_Parameter);
        return Err(proto_err(Protocol_Error::Illegal_Parameter));
    }
    let leaf_cert;
    match leaf {
        Some(v) => leaf_cert = v,
        None => {
            let _ = buffer_send_alert(record_buf, socket, Alert_Description::Illegal_Parameter);
            return Err(proto_err(Protocol_Error::Illegal_Parameter));
        }
    }
    if unsafe_skip_verify {
        return Ok(leaf_cert);
    }
    let mut inters: Vec<&x509::Certificate> = Vec::with_capacity(cert_chain.len());
    let mut i = 0usize;
    while i < cert_chain.len() {
        inters.push(&cert_chain[i]);
        i += 1;
    }
    let now = x509::time::now();
    let cert_err = crate::cert_store::verify(store, &leaf_cert, &inters, host_name, now);
    if cert_err != x509::Error::None {
        let alert = match cert_err {
            x509::Error::Signature_Invalid => Alert_Description::Certificate_Expired,
            x509::Error::Unsupported_Algorithm => Alert_Description::Certificate_Expired,
            x509::Error::Not_Yet_Valid => Alert_Description::Certificate_Expired,
            x509::Error::Expired => Alert_Description::Certificate_Expired,
            x509::Error::Unknown_Authority => Alert_Description::Unknown_Ca,
            x509::Error::Unhandled_Critical_Extension => Alert_Description::Certificate_Unknown,
            x509::Error::Incompatible_Usage => Alert_Description::Certificate_Unknown,
            _ => Alert_Description::Bad_Certificate,
        };
        let _ = buffer_send_alert(record_buf, socket, alert);
        return Err(alert_to_error(Alert_Level::Fatal, alert));
    }
    return Ok(leaf_cert);
}
