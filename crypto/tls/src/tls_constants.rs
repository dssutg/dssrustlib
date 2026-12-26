//!

/// SNI_MAX_HOSTNAME_SIZE is the maximum DNS hostname length for SNI.
pub const SNI_MAX_HOSTNAME_SIZE: usize = 253;

/// Alpn_Protocols enumerates the ALPN protocol identifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alpn_Protocols {
    /// Invalid/unset ALPN protocol.
    None,
    /// "http/0.9".
    Http_0_9,
    /// "http/1.0".
    Http_1_0,
    /// "http/1.1".
    Http_1_1,
    /// "spdy/1".
    Spdy_1,
    /// "spdy/2".
    Spdy_2,
    /// "spdy/3".
    Spdy_3,
    /// "stun.turn".
    Turn,
    /// "stun.nat-discovery".
    Stun,
    /// "h2".
    Http_2,
    /// "webrtc".
    Webrtc,
    /// "c-webrtc".
    Confidential_Webrtc,
    /// "ftp".
    Ftp,
    /// "imap".
    Imap,
    /// "pop3".
    Pop3,
    /// "managesieve".
    Managesieve,
    /// "coap".
    Coap_Tls,
    /// "co".
    Coap_Dtls,
    /// "xmpp-client".
    Xmpp_Client,
    /// "xmpp-server".
    Xmpp_Server,
    /// "acme-tls/1".
    Acme_Tls_1,
    /// "mqtt".
    Mqtt,
    /// "dot".
    Dot,
    /// "ntske/1".
    Ntske_1,
    /// "sunrpc".
    Sunrpc,
    /// "h3".
    Http_3,
    /// "smb".
    Smb2,
    /// "irc".
    Irc,
    /// "nntp".
    Nntp_Reading,
    /// "nnsp".
    Nntp_Transit,
    /// "doq".
    Doq,
    /// "sip/2".
    Sip,
    /// "tds/8.0".
    Tds_8_0,
    /// "dicom".
    Dicom,
    /// "postgresql".
    Postgresql,
    /// "radius/1.0".
    Radius_1_0,
    /// "radius/1.1".
    Radius_1_1,
    /// "netperfmeter/control".
    Npmp_Control,
    /// "netperfmeter/data".
    Npmp_Data,
    /// "n-pamp/2".
    N_Pamp,
    /// "EoQ".
    Eoq,
    /// "snifq/1".
    Snif_Over_Quic,
}

impl Default for Alpn_Protocols {
    fn default() -> Self {
        return Alpn_Protocols::None;
    }
}

/// alpn_to_string returns the wire string for an ALPN protocol.
pub(crate) fn alpn_to_string(p: Alpn_Protocols) -> &'static str {
    match p {
        Alpn_Protocols::None => return "",
        Alpn_Protocols::Http_0_9 => return "http/0.9",
        Alpn_Protocols::Http_1_0 => return "http/1.0",
        Alpn_Protocols::Http_1_1 => return "http/1.1",
        Alpn_Protocols::Spdy_1 => return "spdy/1",
        Alpn_Protocols::Spdy_2 => return "spdy/2",
        Alpn_Protocols::Spdy_3 => return "spdy/3",
        Alpn_Protocols::Turn => return "stun.turn",
        Alpn_Protocols::Stun => return "stun.nat-discovery",
        Alpn_Protocols::Http_2 => return "h2",
        Alpn_Protocols::Webrtc => return "webrtc",
        Alpn_Protocols::Confidential_Webrtc => return "c-webrtc",
        Alpn_Protocols::Ftp => return "ftp",
        Alpn_Protocols::Imap => return "imap",
        Alpn_Protocols::Pop3 => return "pop3",
        Alpn_Protocols::Managesieve => return "managesieve",
        Alpn_Protocols::Coap_Tls => return "coap",
        Alpn_Protocols::Coap_Dtls => return "co",
        Alpn_Protocols::Xmpp_Client => return "xmpp-client",
        Alpn_Protocols::Xmpp_Server => return "xmpp-server",
        Alpn_Protocols::Acme_Tls_1 => return "acme-tls/1",
        Alpn_Protocols::Mqtt => return "mqtt",
        Alpn_Protocols::Dot => return "dot",
        Alpn_Protocols::Ntske_1 => return "ntske/1",
        Alpn_Protocols::Sunrpc => return "sunrpc",
        Alpn_Protocols::Http_3 => return "h3",
        Alpn_Protocols::Smb2 => return "smb",
        Alpn_Protocols::Irc => return "irc",
        Alpn_Protocols::Nntp_Reading => return "nntp",
        Alpn_Protocols::Nntp_Transit => return "nnsp",
        Alpn_Protocols::Doq => return "doq",
        Alpn_Protocols::Sip => return "sip/2",
        Alpn_Protocols::Tds_8_0 => return "tds/8.0",
        Alpn_Protocols::Dicom => return "dicom",
        Alpn_Protocols::Postgresql => return "postgresql",
        Alpn_Protocols::Radius_1_0 => return "radius/1.0",
        Alpn_Protocols::Radius_1_1 => return "radius/1.1",
        Alpn_Protocols::Npmp_Control => return "netperfmeter/control",
        Alpn_Protocols::Npmp_Data => return "netperfmeter/data",
        Alpn_Protocols::N_Pamp => return "n-pamp/2",
        Alpn_Protocols::Eoq => return "EoQ",
        Alpn_Protocols::Snif_Over_Quic => return "snifq/1",
    }
}
