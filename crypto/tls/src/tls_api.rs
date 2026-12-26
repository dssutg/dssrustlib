//!

use crate::hash;
use crate::tls_buffer::*;
use crate::tls_constants::Alpn_Protocols;
use crate::tls_internal::*;
use crate::tls_key_schedule::*;
use crate::tls_params::*;
use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;

/// Protocol_Error is an error translated from a TLS protocol layer alert.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Protocol_Error {
    /// No error.
    None = 0,
    /// close_notify.
    Close_Notify,
    /// unexpected_message.
    Unexpected_Message,
    /// bad_record_mac.
    Bad_Record_Mac,
    /// record_overflow.
    Record_Overflow,
    /// handshake_failure.
    Handshake_Failure,
    /// bad_certificate.
    Bad_Certificate,
    /// unsupported_certificate.
    Unsupported_Certificate,
    /// certificate_revoked.
    Certificate_Revoked,
    /// certificate_expired.
    Certificate_Expired,
    /// certificate_unknown.
    Certificate_Unknown,
    /// illegal_parameter.
    Illegal_Parameter,
    /// unknown_ca.
    Unknown_Ca,
    /// access_denied.
    Access_Denied,
    /// decode_error.
    Decode_Error,
    /// decrypt_error.
    Decrypt_Error,
    /// protocol_version.
    Protocol_Version,
    /// insufficient_security.
    Insufficient_Security,
    /// internal_error.
    Internal_Error,
    /// inappropriate_fallback.
    Inappropriate_Fallback,
    /// user_canceled.
    User_Canceled,
    /// missing_extension.
    Missing_Extension,
    /// unsupported_extension.
    Unsupported_Extension,
    /// unrecognized_name.
    Unrecognized_Name,
    /// bad_certificate_status_response.
    Bad_Certificate_Status_Response,
    /// unknown_psk_identity.
    Unknown_Psk_Identity,
    /// certificate_required.
    Certificate_Required,
    /// general_error.
    General_Error,
    /// no_application_protocol.
    No_Application_Protocol,
}

/// General_Error is an implementation-level TLS error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum General_Error {
    /// The socket is non-blocking.
    Nonblocking_Socket,
    /// The SNI hostname exceeds the DNS limit.
    Invalid_SNI_Hostname,
    /// Ephemeral key share generation failed.
    Failed_Key_Share_Generation,
    /// Client certificate authentication was requested but unsupported.
    Unsupported_Client_Certificate_Requested,
}

/// Error is the common error returned by all TLS calls.
/// IO/network errors are represented by their `std::io::ErrorKind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// No error.
    None,
    /// Allocation failed (kept for API parity).
    Out_Of_Memory,
    /// Underlying IO/socket error kind.
    IO(ErrorKind),
    /// Protocol-layer alert error.
    Protocol(Protocol_Error),
    /// Implementation-level error.
    General(General_Error),
}

/// Socket_State is the internal per-connection state.
pub(crate) struct Socket_State {
    /// err is the first sticky socket error.
    pub err: Error,
    /// secrets are the connection traffic secrets.
    pub secrets: Connection_Secrets,
    /// rx_closed reports receipt of close_notify.
    pub rx_closed: bool,
    /// handshaked reports a completed handshake.
    pub handshaked: bool,
    /// rx_leftover buffers decrypted bytes not yet returned by recv.
    pub rx_leftover: Vec<u8>,
    /// last_peer_rekey_gen tracks the peer's rekey generation.
    pub last_peer_rekey_gen: u64,
}

impl Default for Socket_State {
    fn default() -> Socket_State {
        return Socket_State {
            err: Error::None,
            secrets: Connection_Secrets::default(),
            rx_closed: false,
            handshaked: false,
            rx_leftover: Vec::new(),
            last_peer_rekey_gen: 0,
        };
    }
}

/// Socket is a TLS socket.
#[derive(Default)]
pub struct Socket {
    /// fd is the underlying TCP stream after a handshake.
    pub fd: Option<TcpStream>,
    /// cipher_suite is the negotiated cipher suite.
    pub cipher_suite: Cipher_Suite,
    /// alpn_protocol is the negotiated ALPN protocol.
    pub alpn_protocol: Alpn_Protocols,
    pub(crate) _state: Socket_State,
}

/// socket_error returns the sticky error status of a Socket.
pub fn socket_error(socket: &Socket) -> Error {
    return socket._state.err;
}

pub(crate) fn socket_set_error(socket: &mut Socket, err: Error) -> Error {
    if socket._state.err == Error::None {
        socket._state.err = err;
    }
    return err;
}

fn closed_error() -> Error {
    return Error::IO(ErrorKind::NotConnected);
}

fn send_key_update_sync(socket: &mut Socket, request: Key_Update_Request) -> Error {
    let mut tx = Buffer::default();
    buffer_init_len(
        &mut tx,
        TLS13_MAX_RECORD_SIZE + TLS13_MAX_AEAD_OVERHEAD,
        false,
    );
    let e = buffer_send_key_update(&mut tx, socket, request);
    if e != Error::None {
        return e;
    }
    update_connection_secret(&mut socket._state.secrets, true);
    return Error::None;
}

/// client_handshake performs a TLS 1.3 handshake given an established TCP connection. A non-empty `host_name` is sent as SNI (unless it is an IP literal) and verified against the server certificate. `store = None` uses the portable system-store path (which reports `Unknown_Ca` for valid chains outside an explicit store; see the crate notes).
pub fn client_handshake(
    socket: &mut Socket,
    net_socket: TcpStream,
    host_name: &str,
    store: Option<&crate::cert_store::Store>,
    alpn_protocols: &[Alpn_Protocols],
    unsafe_skip_verify: bool,
    unsafe_secret_logger: Option<std::fs::File>,
) -> Error {
    return crate::tls_client::client_handshake(
        socket,
        net_socket,
        host_name,
        store,
        alpn_protocols,
        unsafe_skip_verify,
        unsafe_secret_logger,
    );
}

/// close closes a Socket and clears its key material. Any pending Close_Notify alert is sent best-effort.
pub fn close(socket: &mut Socket) {
    let mut orig_err = socket_error(socket);
    if orig_err == Error::None {
        orig_err = closed_error();
    } else if orig_err == closed_error() {
        return;
    }
    if socket._state.handshaked {
        let mut tx = Buffer::default();
        buffer_init_len(
            &mut tx,
            TLS13_MAX_RECORD_SIZE + TLS13_MAX_AEAD_OVERHEAD,
            false,
        );
        let _ = buffer_send_alert(&mut tx, socket, Alert_Description::Close_Notify);
    }
    socket.fd = None;
    clear_connection_secrets(&mut socket._state.secrets);
    socket._state.secrets = Connection_Secrets::default();
    socket._state.handshaked = false;
    socket._state.rx_closed = false;
    socket._state.rx_leftover.clear();
    socket._state.err = orig_err;
    return;
}

/// send transmits data over an established connection and returns the number of bytes sent and any error.
pub fn send(socket: &mut Socket, buf: &[u8]) -> (usize, Error) {
    if !socket._state.handshaked {
        return (0, closed_error());
    }
    let serr = socket_error(socket);
    if serr != Error::None {
        return (0, serr);
    }
    if buf.len() == 0 {
        return (0, Error::None);
    }
    let mut tx = Buffer::default();
    buffer_init_len(
        &mut tx,
        TLS13_MAX_RECORD_SIZE + TLS13_MAX_AEAD_OVERHEAD,
        false,
    );
    let total = buf.len();
    let mut n = 0usize;
    while total - n > 0 {
        if should_update_connection_secret(&socket._state.secrets, true) {
            let ke = send_key_update_sync(socket, Key_Update_Request::Update_Not_Requested);
            if ke != Error::None {
                socket_set_error(socket, ke);
                return (n, ke);
            }
        }
        let mut sz = TLS13_MAX_PAYLOAD_SIZE;
        if total - n < sz {
            sz = total - n;
        }
        buffer_clear(&mut tx);
        buffer_unchecked_write_u8(&mut tx, Content_Type::Application_Data as u8);
        buffer_unchecked_write_u16(&mut tx, TLS12_PROTOCOL_VERSION);
        buffer_unchecked_write_u16(&mut tx, (sz + TLS13_AEAD_OVERHEAD) as u16);
        buffer_unchecked_write_bytes(&mut tx, &buf[n..n + sz]);
        buffer_unchecked_write_u8(&mut tx, Content_Type::Application_Data as u8);
        let e = buffer_send_record(&mut tx, socket);
        if e != Error::None {
            socket_set_error(socket, e);
            return (n, e);
        }
        n += sz;
    }
    return (n, Error::None);
}

fn recv_read_record(socket: &mut Socket, rx_buf: &mut Buffer) -> (Content_Type, Error) {
    let is_client = socket._state.secrets.is_client;
    return buffer_recv_record(rx_buf, socket, is_client, false);
}

/// recv receives data from an established Socket into `buf`, returning the number of bytes received and any error.
pub fn recv(socket: &mut Socket, buf: &mut [u8]) -> (usize, Error) {
    if !socket._state.handshaked {
        return (0, closed_error());
    }
    let serr = socket_error(socket);
    if serr != Error::None {
        return (0, serr);
    }
    if socket._state.rx_closed {
        return (0, Error::Protocol(Protocol_Error::Close_Notify));
    }
    if buf.len() == 0 {
        return (0, Error::None);
    }
    if !socket._state.rx_leftover.is_empty() {
        let take = std::cmp::min(buf.len(), socket._state.rx_leftover.len());
        let mut i = 0usize;
        while i < take {
            buf[i] = socket._state.rx_leftover[i];
            i += 1;
        }
        let mut rest: Vec<u8> = Vec::with_capacity(socket._state.rx_leftover.len() - take);
        let mut j = take;
        while j < socket._state.rx_leftover.len() {
            rest.push(socket._state.rx_leftover[j]);
            j += 1;
        }
        socket._state.rx_leftover = rest;
        return (take, Error::None);
    }
    let mut rx_buf = Buffer::default();
    buffer_init_len(
        &mut rx_buf,
        TLS13_MAX_RECORD_SIZE + TLS13_MAX_AEAD_OVERHEAD,
        false,
    );
    let mut useless_record_count = 0usize;
    loop {
        if useless_record_count >= 16 {
            return (0, Error::IO(ErrorKind::Other));
        }
        let rec = recv_read_record(socket, &mut rx_buf);
        let content_type = rec.0;
        let err = rec.1;
        if content_type == Content_Type::Alert
            && err == Error::Protocol(Protocol_Error::User_Canceled)
        {
            useless_record_count += 1;
            continue;
        }
        if err != Error::None {
            if err == Error::Protocol(Protocol_Error::Close_Notify) {
                socket._state.rx_closed = true;
                return (0, err);
            }
            let _ = buffer_send_alert(&mut rx_buf, socket, error_to_alert(err));
            socket_set_error(socket, err);
            return (0, err);
        }
        match content_type {
            Content_Type::Application_Data => {}
            Content_Type::Handshake => {
                let unread = buffer_unread_len(&rx_buf);
                if unread < 1 {
                    let _ = buffer_send_alert(&mut rx_buf, socket, Alert_Description::Decode_Error);
                    socket_set_error(socket, Error::Protocol(Protocol_Error::Decode_Error));
                    return (0, Error::Protocol(Protocol_Error::Decode_Error));
                }
                let l = unread - 1;
                if l < 4 {
                    let _ = buffer_send_alert(&mut rx_buf, socket, Alert_Description::Decode_Error);
                    socket_set_error(socket, Error::Protocol(Protocol_Error::Decode_Error));
                    return (0, Error::Protocol(Protocol_Error::Decode_Error));
                }
                let data = buffer_unread_bytes(&rx_buf).to_vec();
                let payload = &data[..l];
                if payload[0] == Handshake_Type::Key_Update as u8 {
                    let msg_len = ((payload[1] as usize) << 16)
                        | ((payload[2] as usize) << 8)
                        | (payload[3] as usize);
                    if l != 5 || msg_len != 1 {
                        let _ =
                            buffer_send_alert(&mut rx_buf, socket, Alert_Description::Decode_Error);
                        socket_set_error(socket, Error::Protocol(Protocol_Error::Decode_Error));
                        return (0, Error::Protocol(Protocol_Error::Decode_Error));
                    }
                    let req = payload[4];
                    if req == Key_Update_Request::Update_Requested as u8 {
                        if can_update_connection_secret(&socket._state.secrets, true) {
                            let _ = send_key_update_sync(
                                socket,
                                Key_Update_Request::Update_Not_Requested,
                            );
                        }
                    } else if req != Key_Update_Request::Update_Not_Requested as u8 {
                        let _ = buffer_send_alert(
                            &mut rx_buf,
                            socket,
                            Alert_Description::Illegal_Parameter,
                        );
                        socket_set_error(
                            socket,
                            Error::Protocol(Protocol_Error::Illegal_Parameter),
                        );
                        return (0, Error::Protocol(Protocol_Error::Illegal_Parameter));
                    }
                    let gen = if socket._state.secrets.is_client {
                        socket._state.secrets.server_aead.gen
                    } else {
                        socket._state.secrets.client_aead.gen
                    };
                    if gen.wrapping_add(1) == 0 {
                        let _ = buffer_send_alert(
                            &mut rx_buf,
                            socket,
                            Alert_Description::General_Error,
                        );
                        socket_set_error(socket, Error::Protocol(Protocol_Error::General_Error));
                        return (0, Error::Protocol(Protocol_Error::General_Error));
                    }
                    update_connection_secret(&mut socket._state.secrets, false);
                    continue;
                } else if payload[0] == Handshake_Type::New_Session_Ticket as u8 {
                    useless_record_count += 1;
                    continue;
                }
                let _ =
                    buffer_send_alert(&mut rx_buf, socket, Alert_Description::Unexpected_Message);
                socket_set_error(socket, Error::Protocol(Protocol_Error::Unexpected_Message));
                return (0, Error::Protocol(Protocol_Error::Unexpected_Message));
            }
            Content_Type::Alert => {
                let _ =
                    buffer_send_alert(&mut rx_buf, socket, Alert_Description::Unexpected_Message);
                socket_set_error(socket, Error::Protocol(Protocol_Error::Unexpected_Message));
                return (0, Error::Protocol(Protocol_Error::Unexpected_Message));
            }
            Content_Type::Change_Cipher_Spec => {
                useless_record_count += 1;
                continue;
            }
            Content_Type::Invalid => {
                let _ =
                    buffer_send_alert(&mut rx_buf, socket, Alert_Description::Unexpected_Message);
                socket_set_error(socket, Error::Protocol(Protocol_Error::Unexpected_Message));
                return (0, Error::Protocol(Protocol_Error::Unexpected_Message));
            }
        }
        let unread = buffer_unread_len(&rx_buf);
        if unread == 0 {
            useless_record_count += 1;
            continue;
        }
        let payload_len = unread - 1;
        if payload_len == 0 {
            useless_record_count += 1;
            continue;
        }
        let data = buffer_unread_bytes(&rx_buf).to_vec();
        let take = std::cmp::min(payload_len, buf.len());
        let mut i = 0usize;
        while i < take {
            buf[i] = data[i];
            i += 1;
        }
        if take < payload_len {
            let mut left: Vec<u8> = Vec::with_capacity(payload_len - take);
            let mut j = take;
            while j < payload_len {
                left.push(data[j]);
                j += 1;
            }
            socket._state.rx_leftover = left;
        }
        let should_rekey = should_update_connection_secret(&socket._state.secrets, false);
        if should_rekey {
            let gen = if socket._state.secrets.is_client {
                socket._state.secrets.server_aead.gen
            } else {
                socket._state.secrets.client_aead.gen
            };
            if socket._state.last_peer_rekey_gen != gen {
                let ke = send_key_update_sync(socket, Key_Update_Request::Update_Requested);
                if ke != Error::None {
                    socket_set_error(socket, ke);
                    return (take, ke);
                }
            }
            socket._state.last_peer_rekey_gen = gen;
        }
        return (take, Error::None);
    }
}

/// Stream is a borrowed readable/writable wrapper around a handshaked Socket.
pub struct Stream<'a> {
    socket: &'a mut Socket,
}

/// to_stream wraps a handshaked Socket in a Stream.
pub fn to_stream<'a>(socket: &'a mut Socket) -> Stream<'a> {
    return Stream { socket };
}

impl<'a> Read for Stream<'a> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let res = recv(self.socket, buf);
        if res.1 == Error::None {
            return Ok(res.0);
        }
        if res.1 == Error::Protocol(Protocol_Error::Close_Notify) && res.0 == 0 {
            return Ok(0);
        }
        return io_error_from_tls(res.1, true);
    }
}

impl<'a> Write for Stream<'a> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let res = send(self.socket, buf);
        if res.1 == Error::None {
            return Ok(res.0);
        }
        return io_error_from_tls(res.1, false);
    }
    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

fn io_error_from_tls(err: Error, is_read: bool) -> std::io::Result<usize> {
    match err {
        Error::IO(kind) => {
            let mapped: ErrorKind;
            if is_read {
                if kind == ErrorKind::NotConnected {
                    mapped = ErrorKind::BrokenPipe;
                } else if kind == ErrorKind::UnexpectedEof {
                    mapped = ErrorKind::UnexpectedEof;
                } else {
                    mapped = kind;
                }
            } else {
                mapped = kind;
            }
            return Err(std::io::Error::new(mapped, "tls stream error"));
        }
        Error::Protocol(p) => {
            if p == Protocol_Error::Close_Notify && is_read {
                return Ok(0);
            }
            return Err(std::io::Error::other("tls protocol error"));
        }
        Error::General(_) => {
            return Err(std::io::Error::other("tls general error"));
        }
        Error::Out_Of_Memory => {
            return Err(std::io::Error::new(ErrorKind::OutOfMemory, "tls oom"));
        }
        Error::None => return Ok(0),
    }
}

/// test_write_empty_certificate gives crate tests access to the plaintext record writer without exposing Buffer.
#[allow(dead_code)]
pub(crate) fn test_write_empty_certificate(
    storage: &mut [u8],
    server_hash: &mut hash::Context,
    client_hash: &mut hash::Context,
) -> Result<usize, Error> {
    let mut buf = Buffer::default();
    buffer_init_len(&mut buf, storage.len(), false);
    let err = buffer_write_empty_certificate(&mut buf, &[], server_hash, client_hash);
    if err != Error::None {
        return Err(err);
    }
    let b = buffer_bytes(&buf);
    if b.len() > storage.len() {
        return Err(Error::IO(ErrorKind::InvalidInput));
    }
    let mut i = 0usize;
    while i < b.len() {
        storage[i] = b[i];
        i += 1;
    }
    return Ok(b.len());
}
