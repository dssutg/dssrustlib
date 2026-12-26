//!

use crate::hash;
use crate::tls_api::{Error, Socket};
use crate::tls_buffer::*;
use crate::tls_crypto::{aead_seal, AEAD_IV_SIZE, AEAD_TAG_SIZE};
use crate::tls_key_schedule::{derive_connection_finished, Connection_Secrets};
use std::io::{ErrorKind, Read, Write};

/// TLS 1.0 protocol version code point.
pub(crate) const TLS10_PROTOCOL_VERSION: u16 = 0x0301;
/// TLS 1.2 protocol version code point.
pub(crate) const TLS12_PROTOCOL_VERSION: u16 = 0x0303;
/// TLS 1.3 protocol version code point.
pub(crate) const TLS13_PROTOCOL_VERSION: u16 = 0x0304;

/// TLS record header size.
pub(crate) const TLS_RECORD_HEADER_SIZE: usize = 5;
/// Maximum TLS 1.3 plaintext record size.
pub(crate) const TLS13_MAX_RECORD_SIZE: usize = 1 << 14;
/// TLS 1.3 AEAD overhead (inner content type + tag).
pub(crate) const TLS13_AEAD_OVERHEAD: usize = 1 + AEAD_TAG_SIZE;
/// Maximum AEAD overhead accepted on a protected record.
pub(crate) const TLS13_MAX_AEAD_OVERHEAD: usize = 255;
/// Maximum TLS 1.3 record payload size.
pub(crate) const TLS13_MAX_PAYLOAD_SIZE: usize = TLS13_MAX_RECORD_SIZE - TLS_RECORD_HEADER_SIZE;

/// Client/ServerHello random size.
pub(crate) const RANDOM_SIZE: usize = 32;
/// Legacy session id size.
pub(crate) const LEGACY_SESSION_ID_SIZE: usize = 32;

/// HelloRetryRequest special random.
pub(crate) const HELLO_RETRY_REQUEST_RANDOM: [u8; 32] = [
    0xcf, 0x21, 0xad, 0x74, 0xe5, 0x9a, 0x61, 0x11, 0xbe, 0x1d, 0x8c, 0x02, 0x1e, 0x65, 0xb8, 0x91,
    0xc2, 0xa2, 0x11, 0x16, 0x7a, 0xbb, 0x8c, 0x5e, 0x07, 0x9e, 0x09, 0xe2, 0xc8, 0xa8, 0x33, 0x9c,
];

/// 64-space TLS 1.3 CertificateVerify prefix.
pub(crate) const CERTIFICATE_VERIFY_PREFIX: [u8; 64] = [0x20; 64];
/// Server CertificateVerify context string (with trailing NUL).
pub(crate) const SERVER_CERTIFICATE_VERIFY_PREFIX: [u8; 34] = [
    0x54, 0x4c, 0x53, 0x20, 0x31, 0x2e, 0x33, 0x2c, 0x20, 0x73, 0x65, 0x72, 0x76, 0x65, 0x72, 0x20,
    0x43, 0x65, 0x72, 0x74, 0x69, 0x66, 0x69, 0x63, 0x61, 0x74, 0x65, 0x56, 0x65, 0x72, 0x69, 0x66,
    0x79, 0x00,
];

/// Content_Type is a TLS record content type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Content_Type {
    /// Invalid content type.
    Invalid = 0,
    /// Alert.
    Alert = 21,
    /// ChangeCipherSpec.
    Change_Cipher_Spec = 20,
    /// Handshake.
    Handshake = 22,
    /// ApplicationData.
    Application_Data = 23,
}

/// Alert_Level is a TLS alert level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Alert_Level {
    /// Warning alert.
    Warning = 1,
    /// Fatal alert.
    Fatal = 2,
}

/// Alert_Description is a TLS alert description code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Alert_Description {
    /// close_notify.
    Close_Notify = 0,
    /// unexpected_message.
    Unexpected_Message = 10,
    /// bad_record_mac.
    Bad_Record_Mac = 20,
    /// decryption_failed_RESERVED.
    Decryption_Failed_RESERVED = 21,
    /// record_overflow.
    Record_Overflow = 22,
    /// decompression_failure_RESERVED.
    Decompression_Failure_RESERVED = 30,
    /// handshake_failure.
    Handshake_Failure = 40,
    /// no_certificate_RESERVED.
    No_Certificate_RESERVED = 41,
    /// bad_certificate.
    Bad_Certificate = 42,
    /// unsupported_certificate.
    Unsupported_Certificate = 43,
    /// certificate_revoked.
    Certificate_Revoked = 44,
    /// certificate_expired.
    Certificate_Expired = 45,
    /// certificate_unknown.
    Certificate_Unknown = 46,
    /// illegal_parameter.
    Illegal_Parameter = 47,
    /// unknown_ca.
    Unknown_Ca = 48,
    /// access_denied.
    Access_Denied = 49,
    /// decode_error.
    Decode_Error = 50,
    /// decrypt_error.
    Decrypt_Error = 51,
    /// export_restriction_RESERVED.
    Export_Restriction_RESERVED = 60,
    /// protocol_version.
    Protocol_Version = 70,
    /// insufficient_security.
    Insufficient_Security = 71,
    /// internal_error.
    Internal_Error = 80,
    /// inappropriate_fallback.
    Inappropriate_Fallback = 86,
    /// user_canceled.
    User_Canceled = 90,
    /// missing_extension.
    Missing_Extension = 109,
    /// no_renegotiation_RESERVED.
    No_Renegotiation_RESERVED = 100,
    /// unsupported_extension.
    Unsupported_Extension = 110,
    /// certificate_unobtainable_RESERVED.
    Certificate_Unobtainable_RESERVED = 111,
    /// unrecognized_name.
    Unrecognized_Name = 112,
    /// bad_certificate_status_response.
    Bad_Certificate_Status_Response = 113,
    /// bad_certificate_hash_value_RESERVED.
    Bad_Certificate_Hash_Value_RESERVED = 114,
    /// unknown_psk_identity.
    Unknown_Psk_Identity = 115,
    /// certificate_required.
    Certificate_Required = 116,
    /// general_error.
    General_Error = 117,
    /// no_application_protocol.
    No_Application_Protocol = 120,
}

/// Handshake_Type is a TLS handshake message type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Handshake_Type {
    /// hello_request_RESERVED.
    Hello_Request_RESERVED = 0,
    /// client_hello.
    Client_Hello = 1,
    /// server_hello.
    Server_Hello = 2,
    /// hello_verify_request_RESERVED.
    Hello_Verify_Request_RESERVED = 3,
    /// new_session_ticket.
    New_Session_Ticket = 4,
    /// end_of_early_data.
    End_Of_Early_Data = 5,
    /// hello_retry_request_RESERVED.
    Hello_Retry_Request_RESERVED = 6,
    /// encrypted_extensions.
    Encrypted_Extensions = 8,
    /// certificate.
    Certificate = 11,
    /// server_key_exchange_RESERVED.
    Server_Key_Exchange_RESERVED = 12,
    /// certificate_request.
    Certificate_Request = 13,
    /// server_hello_done_RESERVED.
    Server_Hello_Done_RESERVED = 14,
    /// certificate_verify.
    Certificate_Verify = 15,
    /// client_key_exchange_RESERVED.
    Client_Key_Exchange_RESERVED = 16,
    /// finished.
    Finished = 20,
    /// certificate_url_RESERVED.
    Certificate_Url_RESERVED = 21,
    /// certificate_status_RESERVED.
    Certificate_Status_RESERVED = 22,
    /// supplemental_data_RESERVED.
    Supplemental_Data_RESERVED = 23,
    /// key_update.
    Key_Update = 24,
    /// message_hash.
    Message_Hash = 254,
}

/// Extension_Type is a TLS extension type code point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub(crate) enum Extension_Type {
    /// server_name.
    Server_Name = 0,
    /// status_request.
    Status_Request = 5,
    /// supported_groups.
    Supported_Groups = 10,
    /// signature_algorithms.
    Signature_Algorithms = 13,
    /// use_srtp.
    Use_Srtp = 14,
    /// heartbeat.
    Heartbeat = 15,
    /// application_layer_protocol_negotiation.
    Application_Layer_Protocol_Negotiation = 16,
    /// client_certificate_type.
    Client_Certificate_Type = 19,
    /// server_certificate_type.
    Server_Certificate_Type = 20,
    /// padding.
    Padding = 21,
    /// compress_certificate.
    Compress_Certificate = 27,
    /// record_size_limit.
    Record_Size_Limit = 28,
    /// delegated_credential.
    Delegated_Credential = 34,
    /// supported_ekt_ciphers.
    Supported_Ekt_Ciphers = 39,
    /// pre_shared_key.
    Pre_Shared_Key = 41,
    /// early_data.
    Early_Data = 42,
    /// supported_versions.
    Supported_Versions = 43,
    /// cookie.
    Cookie = 44,
    /// psk_key_exchange_modes.
    Psk_Key_Exchange_Modes = 45,
    /// certificate_authorities.
    Certificate_Authorities = 47,
    /// oid_filters.
    Oid_Filters = 48,
    /// post_handshake_auth.
    Post_Handshake_Auth = 49,
    /// signature_algorithms_cert.
    Signature_Algorithms_Cert = 50,
    /// key_share.
    Key_Share = 51,
    /// transparency_info.
    Transparency_Info = 52,
    /// external_id_hash.
    External_Id_Hash = 55,
    /// external_session_id.
    External_Session_Id = 56,
    /// quic_transport_parameters.
    Quic_Transport_Parameters = 57,
    /// ticket_request.
    Ticket_Request = 58,
    /// ech_outer_extensions.
    Ech_Outer_Extensions = 64768,
    /// encrypted_client_hello.
    Encrypted_Client_Hello = 65037,
    /// ec_point_formats (TLS 1.2).
    Ec_Point_Formats = 11,
    /// renegotiation_info (TLS 1.2).
    Renegotiaton_Info = 65281,
}

/// Key_Update_Request is the KeyUpdate request_update field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Key_Update_Request {
    /// update_not_requested.
    Update_Not_Requested = 0,
    /// update_requested.
    Update_Requested = 1,
}

/// Name_Type is the ServerName extension name_type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Name_Type {
    /// host_name.
    Host_Name = 0,
}

/// is_certificate_forbidden_extension matches RFC 9846's forbidden list.
pub(crate) fn is_certificate_forbidden_extension(ext_type: Extension_Type) -> bool {
    match ext_type {
        Extension_Type::Signature_Algorithms => return false,
        Extension_Type::Status_Request => return false,
        Extension_Type::Compress_Certificate => return false,
        Extension_Type::Delegated_Credential => return false,
        Extension_Type::Certificate_Authorities => return false,
        Extension_Type::Oid_Filters => return false,
        Extension_Type::Signature_Algorithms_Cert => return false,
        Extension_Type::Transparency_Info => return false,
        Extension_Type::Server_Name => return true,
        Extension_Type::Supported_Groups => return true,
        Extension_Type::Use_Srtp => return true,
        Extension_Type::Heartbeat => return true,
        Extension_Type::Application_Layer_Protocol_Negotiation => return true,
        Extension_Type::Client_Certificate_Type => return true,
        Extension_Type::Server_Certificate_Type => return true,
        Extension_Type::Padding => return true,
        Extension_Type::Record_Size_Limit => return true,
        Extension_Type::Supported_Ekt_Ciphers => return true,
        Extension_Type::Pre_Shared_Key => return true,
        Extension_Type::Early_Data => return true,
        Extension_Type::Supported_Versions => return true,
        Extension_Type::Cookie => return true,
        Extension_Type::Psk_Key_Exchange_Modes => return true,
        Extension_Type::Post_Handshake_Auth => return true,
        Extension_Type::Key_Share => return true,
        Extension_Type::External_Id_Hash => return true,
        Extension_Type::External_Session_Id => return true,
        Extension_Type::Quic_Transport_Parameters => return true,
        Extension_Type::Ticket_Request => return true,
        Extension_Type::Ech_Outer_Extensions => return true,
        Extension_Type::Encrypted_Client_Hello => return true,
        Extension_Type::Ec_Point_Formats => return true,
        Extension_Type::Renegotiaton_Info => return true,
    }
}

fn protocol_error_to_alert(p: crate::tls_api::Protocol_Error) -> Alert_Description {
    use crate::tls_api::Protocol_Error;
    match p {
        Protocol_Error::None => return Alert_Description::General_Error,
        Protocol_Error::Close_Notify => return Alert_Description::Close_Notify,
        Protocol_Error::Unexpected_Message => return Alert_Description::Unexpected_Message,
        Protocol_Error::Bad_Record_Mac => return Alert_Description::Bad_Record_Mac,
        Protocol_Error::Record_Overflow => return Alert_Description::Record_Overflow,
        Protocol_Error::Handshake_Failure => return Alert_Description::Handshake_Failure,
        Protocol_Error::Bad_Certificate => return Alert_Description::Bad_Certificate,
        Protocol_Error::Unsupported_Certificate => {
            return Alert_Description::Unsupported_Certificate;
        }
        Protocol_Error::Certificate_Revoked => return Alert_Description::Certificate_Revoked,
        Protocol_Error::Certificate_Expired => return Alert_Description::Certificate_Expired,
        Protocol_Error::Certificate_Unknown => return Alert_Description::Certificate_Unknown,
        Protocol_Error::Illegal_Parameter => return Alert_Description::Illegal_Parameter,
        Protocol_Error::Unknown_Ca => return Alert_Description::Unknown_Ca,
        Protocol_Error::Access_Denied => return Alert_Description::Access_Denied,
        Protocol_Error::Decode_Error => return Alert_Description::Decode_Error,
        Protocol_Error::Decrypt_Error => return Alert_Description::Decrypt_Error,
        Protocol_Error::Protocol_Version => return Alert_Description::Protocol_Version,
        Protocol_Error::Insufficient_Security => {
            return Alert_Description::Insufficient_Security;
        }
        Protocol_Error::Internal_Error => return Alert_Description::Internal_Error,
        Protocol_Error::Inappropriate_Fallback => {
            return Alert_Description::Inappropriate_Fallback;
        }
        Protocol_Error::User_Canceled => return Alert_Description::User_Canceled,
        Protocol_Error::Missing_Extension => return Alert_Description::Missing_Extension,
        Protocol_Error::Unsupported_Extension => return Alert_Description::Unsupported_Extension,
        Protocol_Error::Unrecognized_Name => return Alert_Description::Unrecognized_Name,
        Protocol_Error::Bad_Certificate_Status_Response => {
            return Alert_Description::Bad_Certificate_Status_Response;
        }
        Protocol_Error::Unknown_Psk_Identity => return Alert_Description::Unknown_Psk_Identity,
        Protocol_Error::Certificate_Required => return Alert_Description::Certificate_Required,
        Protocol_Error::General_Error => return Alert_Description::General_Error,
        Protocol_Error::No_Application_Protocol => {
            return Alert_Description::No_Application_Protocol;
        }
    }
}

/// alert_to_error maps an alert level/description to an Error.
pub(crate) fn alert_to_error(level: Alert_Level, alert: Alert_Description) -> Error {
    match level {
        Alert_Level::Warning => {}
        Alert_Level::Fatal => {}
    }
    use crate::tls_api::Protocol_Error;
    let p = match alert {
        Alert_Description::Close_Notify => Protocol_Error::Close_Notify,
        Alert_Description::Unexpected_Message => Protocol_Error::Unexpected_Message,
        Alert_Description::Bad_Record_Mac => Protocol_Error::Bad_Record_Mac,
        Alert_Description::Record_Overflow => Protocol_Error::Record_Overflow,
        Alert_Description::Handshake_Failure => Protocol_Error::Handshake_Failure,
        Alert_Description::Bad_Certificate => Protocol_Error::Bad_Certificate,
        Alert_Description::Unsupported_Certificate => Protocol_Error::Unsupported_Certificate,
        Alert_Description::Certificate_Revoked => Protocol_Error::Certificate_Revoked,
        Alert_Description::Certificate_Expired => Protocol_Error::Certificate_Expired,
        Alert_Description::Certificate_Unknown => Protocol_Error::Certificate_Unknown,
        Alert_Description::Illegal_Parameter => Protocol_Error::Illegal_Parameter,
        Alert_Description::Unknown_Ca => Protocol_Error::Unknown_Ca,
        Alert_Description::Access_Denied => Protocol_Error::Access_Denied,
        Alert_Description::Decode_Error => Protocol_Error::Decode_Error,
        Alert_Description::Decrypt_Error => Protocol_Error::Decrypt_Error,
        Alert_Description::Protocol_Version => Protocol_Error::Protocol_Version,
        Alert_Description::Insufficient_Security => Protocol_Error::Insufficient_Security,
        Alert_Description::Internal_Error => Protocol_Error::Internal_Error,
        Alert_Description::Inappropriate_Fallback => Protocol_Error::Inappropriate_Fallback,
        Alert_Description::User_Canceled => Protocol_Error::User_Canceled,
        Alert_Description::Missing_Extension => Protocol_Error::Missing_Extension,
        Alert_Description::Unsupported_Extension => Protocol_Error::Unsupported_Extension,
        Alert_Description::Unrecognized_Name => Protocol_Error::Unrecognized_Name,
        Alert_Description::Bad_Certificate_Status_Response => {
            Protocol_Error::Bad_Certificate_Status_Response
        }
        Alert_Description::Unknown_Psk_Identity => Protocol_Error::Unknown_Psk_Identity,
        Alert_Description::Certificate_Required => Protocol_Error::Certificate_Required,
        Alert_Description::General_Error => Protocol_Error::General_Error,
        Alert_Description::No_Application_Protocol => Protocol_Error::No_Application_Protocol,
        Alert_Description::Decryption_Failed_RESERVED => Protocol_Error::General_Error,
        Alert_Description::Decompression_Failure_RESERVED => Protocol_Error::General_Error,
        Alert_Description::No_Certificate_RESERVED => Protocol_Error::General_Error,
        Alert_Description::Export_Restriction_RESERVED => Protocol_Error::General_Error,
        Alert_Description::No_Renegotiation_RESERVED => Protocol_Error::General_Error,
        Alert_Description::Certificate_Unobtainable_RESERVED => Protocol_Error::General_Error,
        Alert_Description::Bad_Certificate_Hash_Value_RESERVED => Protocol_Error::General_Error,
    };
    return Error::Protocol(p);
}

/// error_to_alert maps an Error to the alert to send.
pub(crate) fn error_to_alert(err: Error) -> Alert_Description {
    match err {
        Error::Protocol(p) => return protocol_error_to_alert(p),
        Error::None => return Alert_Description::Internal_Error,
        Error::Out_Of_Memory => return Alert_Description::Internal_Error,
        Error::IO(_) => return Alert_Description::Internal_Error,
        Error::General(_) => return Alert_Description::Internal_Error,
    }
}

/// alert_to_level returns the level for an alert description.
pub(crate) fn alert_to_level(alert: Alert_Description) -> Alert_Level {
    match alert {
        Alert_Description::Close_Notify => return Alert_Level::Warning,
        Alert_Description::User_Canceled => return Alert_Level::Warning,
        Alert_Description::Unexpected_Message => return Alert_Level::Fatal,
        Alert_Description::Bad_Record_Mac => return Alert_Level::Fatal,
        Alert_Description::Decryption_Failed_RESERVED => return Alert_Level::Fatal,
        Alert_Description::Record_Overflow => return Alert_Level::Fatal,
        Alert_Description::Decompression_Failure_RESERVED => return Alert_Level::Fatal,
        Alert_Description::Handshake_Failure => return Alert_Level::Fatal,
        Alert_Description::No_Certificate_RESERVED => return Alert_Level::Fatal,
        Alert_Description::Bad_Certificate => return Alert_Level::Fatal,
        Alert_Description::Unsupported_Certificate => return Alert_Level::Fatal,
        Alert_Description::Certificate_Revoked => return Alert_Level::Fatal,
        Alert_Description::Certificate_Expired => return Alert_Level::Fatal,
        Alert_Description::Certificate_Unknown => return Alert_Level::Fatal,
        Alert_Description::Illegal_Parameter => return Alert_Level::Fatal,
        Alert_Description::Unknown_Ca => return Alert_Level::Fatal,
        Alert_Description::Access_Denied => return Alert_Level::Fatal,
        Alert_Description::Decode_Error => return Alert_Level::Fatal,
        Alert_Description::Decrypt_Error => return Alert_Level::Fatal,
        Alert_Description::Export_Restriction_RESERVED => return Alert_Level::Fatal,
        Alert_Description::Protocol_Version => return Alert_Level::Fatal,
        Alert_Description::Insufficient_Security => return Alert_Level::Fatal,
        Alert_Description::Internal_Error => return Alert_Level::Fatal,
        Alert_Description::Inappropriate_Fallback => return Alert_Level::Fatal,
        Alert_Description::Missing_Extension => return Alert_Level::Fatal,
        Alert_Description::No_Renegotiation_RESERVED => return Alert_Level::Fatal,
        Alert_Description::Unsupported_Extension => return Alert_Level::Fatal,
        Alert_Description::Certificate_Unobtainable_RESERVED => return Alert_Level::Fatal,
        Alert_Description::Unrecognized_Name => return Alert_Level::Fatal,
        Alert_Description::Bad_Certificate_Status_Response => return Alert_Level::Fatal,
        Alert_Description::Bad_Certificate_Hash_Value_RESERVED => return Alert_Level::Fatal,
        Alert_Description::Unknown_Psk_Identity => return Alert_Level::Fatal,
        Alert_Description::Certificate_Required => return Alert_Level::Fatal,
        Alert_Description::General_Error => return Alert_Level::Fatal,
        Alert_Description::No_Application_Protocol => return Alert_Level::Fatal,
    }
}

fn alert_description_from_u8(v: u8) -> Option<Alert_Description> {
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

fn alert_level_from_u8(v: u8) -> Option<Alert_Level> {
    match v {
        1 => return Some(Alert_Level::Warning),
        2 => return Some(Alert_Level::Fatal),
        _ => return None,
    }
}

fn abort_seq_secret(secrets: &Connection_Secrets) -> u64 {
    match secrets.aead {
        crate::tls_crypto::Aead_Algorithm::AES_GCM_128 => return 23_726_566,
        crate::tls_crypto::Aead_Algorithm::AES_GCM_256 => return 23_726_566,
        crate::tls_crypto::Aead_Algorithm::CHACHA20POLY1305 => return 0,
        crate::tls_crypto::Aead_Algorithm::Invalid => return 0,
    }
}

/// buffer_send writes all bytes in `buf` to the socket.
pub(crate) fn buffer_send(buf: &Buffer, socket: &mut Socket) -> Error {
    let b = buffer_bytes(buf);
    if b.len() == 0 {
        return Error::None;
    }
    let fd = match socket.fd.as_mut() {
        Some(v) => v,
        None => return Error::IO(ErrorKind::NotConnected),
    };
    let data = b.to_vec();
    match fd.write_all(&data) {
        Ok(_) => return Error::None,
        Err(e) => return Error::IO(e.kind()),
    }
}

/// buffer_write_recv reads exactly `n` bytes from the socket into `buf`.
pub(crate) fn buffer_write_recv(buf: &mut Buffer, socket: &mut Socket, n: usize) -> Error {
    if n == 0 {
        return Error::None;
    }
    let e = buffer_check_write(buf, n);
    if e != Error::None {
        return e;
    }
    let mut i = 0usize;
    while i < n {
        let fd = match socket.fd.as_mut() {
            Some(v) => v,
            None => return Error::IO(ErrorKind::NotConnected),
        };
        let start = buf.off + i;
        match fd.read(&mut buf.b[start..buf.off + n]) {
            Ok(0) => return Error::IO(ErrorKind::UnexpectedEof),
            Ok(n_read) => {
                i += n_read;
            }
            Err(e) => {
                if e.kind() == ErrorKind::Interrupted {
                    continue;
                }
                return Error::IO(e.kind());
            }
        }
    }
    buf.off += n;
    return Error::None;
}

/// buffer_recv_raw_record reads one TLS record header and payload.
pub(crate) fn buffer_recv_raw_record(
    buf: &mut Buffer,
    socket: &mut Socket,
    expected_content_type: Content_Type,
    protected: bool,
) -> (Content_Type, Error) {
    buffer_clear(buf);
    let rerr = buffer_write_recv(buf, socket, TLS_RECORD_HEADER_SIZE);
    if rerr != Error::None {
        return (Content_Type::Invalid, rerr);
    }
    let raw_ct = buffer_unchecked_read_u8(buf);
    let content_type: Content_Type;
    match raw_ct {
        20 => content_type = Content_Type::Change_Cipher_Spec,
        21 => content_type = Content_Type::Alert,
        22 => content_type = Content_Type::Handshake,
        23 => content_type = Content_Type::Application_Data,
        _ => {
            return (
                Content_Type::Invalid,
                Error::Protocol(crate::tls_api::Protocol_Error::Unexpected_Message),
            )
        }
    }
    let _ = buffer_unchecked_read_u16(buf);
    let length = buffer_unchecked_read_u16(buf) as usize;
    let max_len = if protected {
        TLS13_MAX_RECORD_SIZE + TLS13_MAX_AEAD_OVERHEAD
    } else {
        TLS13_MAX_RECORD_SIZE
    };
    if length > max_len {
        return (
            Content_Type::Invalid,
            Error::Protocol(crate::tls_api::Protocol_Error::Record_Overflow),
        );
    }
    let rerr2 = buffer_write_recv(buf, socket, length);
    if rerr2 != Error::None {
        return (content_type, rerr2);
    }
    let mut err = Error::None;
    if content_type != expected_content_type {
        err = Error::Protocol(crate::tls_api::Protocol_Error::Unexpected_Message);
    }
    return (content_type, err);
}

/// buffer_recv_unprotected_handshake_record reads an unprotected handshake message, reassembling fragmented records.
pub(crate) fn buffer_recv_unprotected_handshake_record(
    buf: &mut Buffer,
    socket: &mut Socket,
    handshake_type: Handshake_Type,
) -> (Content_Type, Error) {
    let mut tmp_buf = Buffer::default();
    buffer_init_len(&mut tmp_buf, TLS13_MAX_RECORD_SIZE, false);
    let raw = buffer_recv_raw_record(buf, socket, Content_Type::Handshake, false);
    let content_type = raw.0;
    let err = raw.1;
    if err != Error::None {
        return (content_type, err);
    }
    if buffer_unread_len(buf) < 4 {
        return (
            Content_Type::Invalid,
            Error::Protocol(crate::tls_api::Protocol_Error::Decode_Error),
        );
    }
    if buffer_unchecked_read_u8(buf) != handshake_type as u8 {
        return (
            Content_Type::Invalid,
            Error::Protocol(crate::tls_api::Protocol_Error::Unexpected_Message),
        );
    }
    let payload_len = buffer_unchecked_read_u24(buf);
    if buffer_unread_len(buf) == payload_len {
        return (content_type, Error::None);
    }
    if payload_len > buffer_available(buf) {
        return (
            content_type,
            Error::Protocol(crate::tls_api::Protocol_Error::Decode_Error),
        );
    }
    let mut remaining = payload_len;
    while remaining != 0 {
        let tmp_raw = buffer_recv_raw_record(&mut tmp_buf, socket, Content_Type::Handshake, false);
        let ct_ = tmp_raw.0;
        let e_ = tmp_raw.1;
        if e_ != Error::None {
            return (ct_, e_);
        }
        if ct_ != content_type {
            return (
                ct_,
                Error::Protocol(crate::tls_api::Protocol_Error::Unexpected_Message),
            );
        }
        let l = buffer_unread_len(&tmp_buf);
        if l > remaining {
            return (
                Content_Type::Invalid,
                Error::Protocol(crate::tls_api::Protocol_Error::Decode_Error),
            );
        }
        let pull = buffer_pullup(buf, &tmp_buf);
        if pull != Error::None {
            return (Content_Type::Invalid, pull);
        }
        remaining -= l;
    }
    return (content_type, Error::None);
}

/// buffer_send_change_cipher_spec sends a legacy ChangeCipherSpec record.
pub(crate) fn buffer_send_change_cipher_spec(socket: &mut Socket) -> Error {
    let data = [0u8; TLS_RECORD_HEADER_SIZE + 1];
    let mut buf = Buffer::default();
    buffer_init_len(&mut buf, data.len(), false);
    buffer_unchecked_write_u8(&mut buf, Content_Type::Change_Cipher_Spec as u8);
    buffer_unchecked_write_u16(&mut buf, TLS12_PROTOCOL_VERSION);
    buffer_unchecked_write_u16(&mut buf, 1);
    buffer_unchecked_write_u8(&mut buf, 0x01);
    return buffer_send(&buf, socket);
}

/// buffer_send_early_alert sends an unprotected alert record.
pub(crate) fn buffer_send_early_alert(socket: &mut Socket, alert: Alert_Description) -> Error {
    let data = [0u8; TLS_RECORD_HEADER_SIZE + 2];
    let mut buf = Buffer::default();
    buffer_init_len(&mut buf, data.len(), false);
    buffer_unchecked_write_u8(&mut buf, Content_Type::Alert as u8);
    buffer_unchecked_write_u16(&mut buf, TLS12_PROTOCOL_VERSION);
    buffer_unchecked_write_u16(&mut buf, 2);
    buffer_unchecked_write_u8(&mut buf, alert_to_level(alert) as u8);
    buffer_unchecked_write_u8(&mut buf, alert as u8);
    return buffer_send(&buf, socket);
}

/// buffer_send_alert sends an encrypted alert record.
pub(crate) fn buffer_send_alert(
    buf: &mut Buffer,
    socket: &mut Socket,
    alert: Alert_Description,
) -> Error {
    const PAYLOAD_SIZE: usize = 2;
    buffer_clear(buf);
    let e = buffer_check_write(
        buf,
        TLS_RECORD_HEADER_SIZE + PAYLOAD_SIZE + TLS13_AEAD_OVERHEAD,
    );
    if e != Error::None {
        return e;
    }
    buffer_unchecked_write_u8(buf, Content_Type::Application_Data as u8);
    buffer_unchecked_write_u16(buf, TLS12_PROTOCOL_VERSION);
    buffer_unchecked_write_u16(buf, (PAYLOAD_SIZE + TLS13_AEAD_OVERHEAD) as u16);
    buffer_unchecked_write_u8(buf, alert_to_level(alert) as u8);
    buffer_unchecked_write_u8(buf, alert as u8);
    buffer_unchecked_write_u8(buf, Content_Type::Alert as u8);
    return buffer_send_record(buf, socket);
}

/// buffer_send_key_update sends an encrypted KeyUpdate handshake message.
pub(crate) fn buffer_send_key_update(
    buf: &mut Buffer,
    socket: &mut Socket,
    update_requested: Key_Update_Request,
) -> Error {
    const PAYLOAD_SIZE: usize = 1 + 3 + 1;
    buffer_clear(buf);
    let e = buffer_check_write(
        buf,
        TLS_RECORD_HEADER_SIZE + PAYLOAD_SIZE + TLS13_AEAD_OVERHEAD,
    );
    if e != Error::None {
        return e;
    }
    buffer_unchecked_write_u8(buf, Content_Type::Application_Data as u8);
    buffer_unchecked_write_u16(buf, TLS12_PROTOCOL_VERSION);
    buffer_unchecked_write_u16(buf, (PAYLOAD_SIZE + TLS13_AEAD_OVERHEAD) as u16);
    buffer_unchecked_write_u8(buf, Handshake_Type::Key_Update as u8);
    buffer_unchecked_write_u24(buf, 1);
    buffer_unchecked_write_u8(buf, update_requested as u8);
    buffer_unchecked_write_u8(buf, Content_Type::Handshake as u8);
    return buffer_send_record(buf, socket);
}

/// buffer_send_finished sends the endpoint's Finished message.
pub(crate) fn buffer_send_finished(
    buf: &mut Buffer,
    socket: &mut Socket,
    transcript_hash: &hash::Context,
) -> Error {
    let mut tmp = [0u8; hash::MAX_DIGEST_SIZE];
    let secret_hash_len = hash::digest_size(socket._state.secrets.hash);
    let verify_data = &mut tmp[..secret_hash_len];
    derive_connection_finished(
        &socket._state.secrets,
        transcript_hash,
        verify_data,
        socket._state.secrets.is_client,
    );
    let payload_size = 3 + 1 + secret_hash_len;
    buffer_clear(buf);
    let e = buffer_check_write(
        buf,
        TLS_RECORD_HEADER_SIZE + payload_size + TLS13_AEAD_OVERHEAD,
    );
    if e != Error::None {
        return e;
    }
    buffer_unchecked_write_u8(buf, Content_Type::Application_Data as u8);
    buffer_unchecked_write_u16(buf, TLS12_PROTOCOL_VERSION);
    buffer_unchecked_write_u16(buf, (payload_size + TLS13_AEAD_OVERHEAD) as u16);
    buffer_unchecked_write_u8(buf, Handshake_Type::Finished as u8);
    buffer_unchecked_write_u24(buf, secret_hash_len);
    buffer_unchecked_write_bytes(buf, verify_data);
    buffer_unchecked_write_u8(buf, Content_Type::Handshake as u8);
    return buffer_send_record(buf, socket);
}

/// buffer_write_empty_certificate writes an empty Certificate record and updates the client transcript hash.
pub(crate) fn buffer_write_empty_certificate(
    buf: &mut Buffer,
    request_ctx: &[u8],
    server_hash: &mut hash::Context,
    client_hash: &mut hash::Context,
) -> Error {
    let body_size = 1 + request_ctx.len() + 3;
    let payload_size = 1 + 3 + body_size;
    buffer_clear(buf);
    let e = buffer_check_write(
        buf,
        TLS_RECORD_HEADER_SIZE + payload_size + TLS13_AEAD_OVERHEAD,
    );
    if e != Error::None {
        return e;
    }
    buffer_unchecked_write_u8(buf, Content_Type::Application_Data as u8);
    buffer_unchecked_write_u16(buf, TLS12_PROTOCOL_VERSION);
    buffer_unchecked_write_u16(buf, (payload_size + TLS13_AEAD_OVERHEAD) as u16);
    buffer_unchecked_write_u8(buf, Handshake_Type::Certificate as u8);
    buffer_unchecked_write_u24(buf, body_size);
    buffer_unchecked_write_u8(buf, request_ctx.len() as u8);
    buffer_unchecked_write_bytes(buf, request_ctx);
    buffer_unchecked_write_u24(buf, 0);
    hash::clone(client_hash, server_hash);
    let payload = buffer_bytes_at(buf, TLS_RECORD_HEADER_SIZE).to_vec();
    hash::update(client_hash, &payload);
    buffer_unchecked_write_u8(buf, Content_Type::Handshake as u8);
    return Error::None;
}

/// buffer_read_handshake_msg reassembles and returns the next handshake message (including its 4-byte header).
pub(crate) fn buffer_read_handshake_msg(
    buf: &mut Buffer,
    record_buf: &mut Buffer,
    socket: &mut Socket,
    is_client: bool,
    allow_change_cipher_spec: &mut bool,
) -> (Vec<u8>, Error) {
    loop {
        let l = buffer_unread_len(buf);
        if l >= 4 {
            let hdr = buffer_unread_bytes(buf);
            let msg_len = ((hdr[1] as usize) << 16) | ((hdr[2] as usize) << 8) | (hdr[3] as usize);
            let n = 4 + msg_len;
            if l >= n {
                let msg = buffer_unchecked_read_skip(buf, n).to_vec();
                return (msg, Error::None);
            }
        }
        loop {
            let rec = buffer_recv_handshake_record(
                record_buf,
                socket,
                is_client,
                *allow_change_cipher_spec,
            );
            let mut content_type = rec.0;
            let mut err = rec.1;
            let send_alert = rec.2;
            if err != Error::None {
                if send_alert {
                    let _ = buffer_send_alert(record_buf, socket, error_to_alert(err));
                }
                return (Vec::new(), err);
            }
            if content_type == Content_Type::Change_Cipher_Spec {
                *allow_change_cipher_spec = false;
                continue;
            }
            let pull = buffer_pullup(buf, record_buf);
            if pull != Error::None {
                let _ = buffer_send_alert(record_buf, socket, Alert_Description::Internal_Error);
                return (Vec::new(), pull);
            }
            let _ = &mut content_type;
            let _ = &mut err;
            break;
        }
    }
}

/// buffer_recv_handshake_record reads and decrypts one handshake record.
pub(crate) fn buffer_recv_handshake_record(
    buf: &mut Buffer,
    socket: &mut Socket,
    is_client: bool,
    allow_change_cipher_spec: bool,
) -> (Content_Type, Error, bool) {
    let rec = buffer_recv_record(buf, socket, is_client, allow_change_cipher_spec);
    let content_type = rec.0;
    let err = rec.1;
    if err != Error::None {
        if content_type == Content_Type::Alert {
            return (Content_Type::Alert, err, false);
        }
        return (Content_Type::Invalid, err, true);
    }
    match content_type {
        Content_Type::Handshake => {}
        Content_Type::Change_Cipher_Spec => return (content_type, err, false),
        Content_Type::Alert => return (content_type, err, true),
        Content_Type::Application_Data => {
            return (
                content_type,
                Error::Protocol(crate::tls_api::Protocol_Error::Unexpected_Message),
                true,
            );
        }
        Content_Type::Invalid => {
            return (
                content_type,
                Error::Protocol(crate::tls_api::Protocol_Error::Unexpected_Message),
                true,
            );
        }
    }
    if buffer_unread_len(buf) < 1 {
        return (
            content_type,
            Error::Protocol(crate::tls_api::Protocol_Error::Decode_Error),
            true,
        );
    }
    let _ = buffer_trim(buf, 1);
    if buffer_unread_len(buf) == 0 {
        return (
            content_type,
            Error::Protocol(crate::tls_api::Protocol_Error::Unexpected_Message),
            true,
        );
    }
    return (content_type, Error::None, false);
}

/// buffer_recv_record reads, decrypts and authenticates one protected record.
pub(crate) fn buffer_recv_record(
    buf: &mut Buffer,
    socket: &mut Socket,
    is_client: bool,
    allow_change_cipher_spec: bool,
) -> (Content_Type, Error) {
    let raw = buffer_recv_raw_record(buf, socket, Content_Type::Application_Data, true);
    let mut content_type = raw.0;
    let err = raw.1;
    if err != Error::None {
        let cc_err = Error::Protocol(crate::tls_api::Protocol_Error::Unexpected_Message);
        if err == cc_err
            && content_type == Content_Type::Change_Cipher_Spec
            && allow_change_cipher_spec
        {
            if buffer_unread_len(buf) != 1 {
                return (
                    content_type,
                    Error::Protocol(crate::tls_api::Protocol_Error::Decode_Error),
                );
            }
            if buffer_unchecked_read_u8(buf) != 0x01 {
                return (
                    content_type,
                    Error::Protocol(crate::tls_api::Protocol_Error::Illegal_Parameter),
                );
            }
            return (content_type, Error::None);
        }
        return (content_type, err);
    }
    let payload_len = buffer_bytes_at(buf, TLS_RECORD_HEADER_SIZE).len() - AEAD_TAG_SIZE;
    if payload_len == 0 {
        return (
            Content_Type::Invalid,
            Error::Protocol(crate::tls_api::Protocol_Error::Decode_Error),
        );
    }
    let mut aad = [0u8; TLS_RECORD_HEADER_SIZE];
    let mut i = 0usize;
    while i < TLS_RECORD_HEADER_SIZE {
        aad[i] = buf.b[i];
        i += 1;
    }
    let mut ciphertext = vec![0u8; payload_len];
    i = 0;
    while i < payload_len {
        ciphertext[i] = buf.b[TLS_RECORD_HEADER_SIZE + i];
        i += 1;
    }
    let mut tag = [0u8; AEAD_TAG_SIZE];
    i = 0;
    while i < AEAD_TAG_SIZE {
        tag[i] = buf.b[TLS_RECORD_HEADER_SIZE + payload_len + i];
        i += 1;
    }
    let (seq, iv) = {
        let aead_state = if is_client {
            &mut socket._state.secrets.server_aead
        } else {
            &mut socket._state.secrets.client_aead
        };
        let mut iv = [0u8; AEAD_IV_SIZE];
        let seq = aead_state.seq;
        iv[4] = (seq >> 56) as u8;
        iv[5] = (seq >> 48) as u8;
        iv[6] = (seq >> 40) as u8;
        iv[7] = (seq >> 32) as u8;
        iv[8] = (seq >> 24) as u8;
        iv[9] = (seq >> 16) as u8;
        iv[10] = (seq >> 8) as u8;
        iv[11] = seq as u8;
        let mut j = 0usize;
        while j < AEAD_IV_SIZE {
            if j < 4 {
                iv[j] = aead_state.iv[j];
            } else {
                iv[j] ^= aead_state.iv[j];
            }
            j += 1;
        }
        (seq, iv)
    };
    let mut plain = vec![0u8; payload_len];
    let ok = {
        let aead_state = if is_client {
            &mut socket._state.secrets.server_aead
        } else {
            &mut socket._state.secrets.client_aead
        };
        crate::tls_crypto::aead_open(
            &mut aead_state.ctx,
            &mut plain,
            &iv,
            &aad,
            &ciphertext,
            &tag,
        )
    };
    if !ok {
        return (
            Content_Type::Invalid,
            Error::Protocol(crate::tls_api::Protocol_Error::Bad_Record_Mac),
        );
    }
    i = 0;
    while i < payload_len {
        buf.b[TLS_RECORD_HEADER_SIZE + i] = plain[i];
        i += 1;
    }
    let abort_seq = abort_seq_secret(&socket._state.secrets);
    {
        let aead_state = if is_client {
            &mut socket._state.secrets.server_aead
        } else {
            &mut socket._state.secrets.client_aead
        };
        aead_state.seq = aead_state.seq.wrapping_add(1);
        if aead_state.seq == abort_seq {
            return (
                Content_Type::Invalid,
                Error::Protocol(crate::tls_api::Protocol_Error::Internal_Error),
            );
        }
    }
    let _ = seq;
    let tr = buffer_trim(buf, AEAD_TAG_SIZE);
    if tr != Error::None {
        return (Content_Type::Invalid, tr);
    }
    // Trim trailing zero padding.
    let mut l = payload_len;
    while l > 0 && buf.b[TLS_RECORD_HEADER_SIZE + l - 1] == 0 {
        l -= 1;
    }
    if l == 0 {
        return (
            Content_Type::Invalid,
            Error::Protocol(crate::tls_api::Protocol_Error::Bad_Record_Mac),
        );
    }
    let tr2 = buffer_trim(buf, payload_len - l);
    if tr2 != Error::None {
        return (Content_Type::Invalid, tr2);
    }
    let inner = buf.b[TLS_RECORD_HEADER_SIZE + l - 1];
    if inner == Content_Type::Alert as u8 {
        if buffer_unread_len(buf) == 3 {
            let lv = buffer_unchecked_read_u8(buf);
            let dv = buffer_unchecked_read_u8(buf);
            let level_opt = alert_level_from_u8(lv);
            let desc_opt = alert_description_from_u8(dv);
            let level;
            match level_opt {
                Some(v) => level = v,
                None => {
                    return (
                        Content_Type::Alert,
                        Error::Protocol(crate::tls_api::Protocol_Error::Decode_Error),
                    );
                }
            }
            let desc;
            match desc_opt {
                Some(v) => desc = v,
                None => {
                    return (
                        Content_Type::Alert,
                        Error::Protocol(crate::tls_api::Protocol_Error::General_Error),
                    );
                }
            }
            return (Content_Type::Alert, alert_to_error(level, desc));
        }
        return (
            Content_Type::Invalid,
            Error::Protocol(crate::tls_api::Protocol_Error::Bad_Record_Mac),
        );
    }
    content_type = match inner {
        20 => Content_Type::Change_Cipher_Spec,
        21 => Content_Type::Alert,
        22 => Content_Type::Handshake,
        23 => Content_Type::Application_Data,
        _ => Content_Type::Invalid,
    };
    return (content_type, Error::None);
}

/// buffer_send_record encrypts and sends one protected record in `buf`.
pub(crate) fn buffer_send_record(buf: &mut Buffer, socket: &mut Socket) -> Error {
    let off = buf.off;
    if off < TLS_RECORD_HEADER_SIZE + 1 {
        return Error::Protocol(crate::tls_api::Protocol_Error::Decode_Error);
    }
    let mut aad = [0u8; TLS_RECORD_HEADER_SIZE];
    let mut i = 0usize;
    while i < TLS_RECORD_HEADER_SIZE {
        aad[i] = buf.b[i];
        i += 1;
    }
    let payload_len = off - TLS_RECORD_HEADER_SIZE;
    let plain = buf.b[TLS_RECORD_HEADER_SIZE..off].to_vec();
    let mut tag = [0u8; AEAD_TAG_SIZE];
    let mut iv = [0u8; AEAD_IV_SIZE];
    {
        let aead_state = if socket._state.secrets.is_client {
            &mut socket._state.secrets.client_aead
        } else {
            &mut socket._state.secrets.server_aead
        };
        let seq = aead_state.seq;
        iv[4] = (seq >> 56) as u8;
        iv[5] = (seq >> 48) as u8;
        iv[6] = (seq >> 40) as u8;
        iv[7] = (seq >> 32) as u8;
        iv[8] = (seq >> 24) as u8;
        iv[9] = (seq >> 16) as u8;
        iv[10] = (seq >> 8) as u8;
        iv[11] = seq as u8;
        let mut j = 0usize;
        while j < AEAD_IV_SIZE {
            if j < 4 {
                iv[j] = aead_state.iv[j];
            } else {
                iv[j] ^= aead_state.iv[j];
            }
            j += 1;
        }
        aead_seal(
            &mut aead_state.ctx,
            &mut buf.b[TLS_RECORD_HEADER_SIZE..off],
            &mut tag,
            &iv,
            &aad,
            &plain,
        );
        aead_state.seq = aead_state.seq.wrapping_add(1);
        if aead_state.seq == abort_seq_secret(&socket._state.secrets) {
            return Error::Protocol(crate::tls_api::Protocol_Error::Internal_Error);
        }
    }
    let _ = payload_len;
    let w = buffer_write_bytes(buf, &tag);
    if w != Error::None {
        return w;
    }
    return buffer_send(buf, socket);
}
