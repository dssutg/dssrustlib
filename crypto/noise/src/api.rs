use crate::aead;
use crate::ecdh;
use crate::hash;
use crate::patterns::Handshake_Pattern;
use crate::patterns::Message_Pattern;
use crate::protocol;
use crate::protocol::Cipher_State;
use crate::protocol::Symmetric_State;
use crate::Curve;
use crate::Private_Key;
use crate::Public_Key;

/// MAX_PACKET_SIZE is the maximum Noise message size, including TAG_SIZE if relevant (`seal_message`, `open_message`).
pub const MAX_PACKET_SIZE: usize = 65535;

/// PSK_SIZE is the size of an optional handshake pre-shared symmetric key.
pub const PSK_SIZE: usize = 32;
/// TAG_SIZE is the size of the AEAD authentication tag.
pub const TAG_SIZE: usize = 16;
/// MAX_STEP_MSG_SIZE is the maximum per-handshake step message size, excluding the optional payload.
pub const MAX_STEP_MSG_SIZE: usize = (protocol::MAX_DH_SIZE * 2) + TAG_SIZE + TAG_SIZE;

/// Status is the status of a Noise protocol operation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    /// The operation succeeded.
    #[default]
    Ok,

    /// The handshake is still in progress.
    Handshake_Pending,
    /// The handshake completed successfully.
    Handshake_Complete,
    /// The handshake was split into cipher states.
    Handshake_Split,
    /// The handshake failed.
    Handshake_Failed,

    /// The protocol string could not be parsed or is unsupported.
    Invalid_Protocol_String,
    /// The pre-shared key is missing, has the wrong size, or is unexpected.
    Invalid_Pre_Shared_Key,
    /// A DH key does not match the protocol curve or is malformed.
    Invalid_DH_Key,
    /// The local static identity key was required but not provided.
    No_Self_Identity,
    /// The peer static identity key was required but not provided.
    No_Peer_Identity,
    /// A peer static identity key was provided for a pattern without one.
    Unexpected_Peer_Identity,
    /// A pre-shared key was provided for a non-PSK pattern.
    Unexpected_Pre_Shared_Key,

    /// A Diffie-Hellman exchange failed (invalid or neutral public key).
    DH_Failure,
    /// The handshake message was malformed or had the wrong size.
    Invalid_Handshake_Message,

    /// AEAD authentication/decryption failed.
    Decryption_Failure,
    /// The AEAD nonce counter is exhausted.
    IV_Exhausted,
    /// The cipher state is invalid (for example a disabled one-way channel).
    Invalid_Cipher_State,
    /// The destination buffer has the wrong size.
    Invalid_Destination_Buffer,
    /// The payload message is too short to contain a tag.
    Invalid_Payload_Message,
    /// The plaintext exceeds MAX_PACKET_SIZE.
    Max_Packet_Size,

    /// Allocation failed.
    Out_Of_Memory,
}

/// Handshake_State is the per-handshake state.
pub struct Handshake_State {
    /// s is our static DH key.
    pub s: Private_Key,
    /// e is our ephemeral DH key.
    pub e: Private_Key,
    /// rs is the peer static DH public key.
    pub rs: Public_Key,
    /// re is the peer ephemeral DH public key.
    pub re: Public_Key,
    /// psk is the optional handshake pre-shared symmetric key.
    pub psk: [u8; PSK_SIZE],

    pub(crate) symmetric_state: Symmetric_State,
    pub(crate) message_pattern: Option<&'static Message_Pattern>,
    pub(crate) current_message: isize,

    /// status is the current handshake status.
    pub status: Status,

    /// initiator is true for the initiating party.
    pub initiator: bool,
    pub(crate) pre_set_e: bool,
}

impl Default for Handshake_State {
    fn default() -> Self {
        return Handshake_State {
            s: Private_Key::default(),
            e: Private_Key::default(),
            rs: Public_Key::default(),
            re: Public_Key::default(),
            psk: [0u8; PSK_SIZE],
            symmetric_state: Symmetric_State::default(),
            message_pattern: None,
            current_message: 0,
            status: Status::Ok,
            initiator: false,
            pre_set_e: false,
        };
    }
}

/// Cipher_States are the keyed AEAD instances and associated state, derived from a successful handshake.
pub struct Cipher_States {
    pub(crate) c1_i_to_r: Cipher_State,
    pub(crate) c2_r_to_i: Cipher_State,

    /// initiator is true if this side initiated the handshake.
    pub initiator: bool,
}

impl Default for Cipher_States {
    fn default() -> Self {
        return Cipher_States {
            c1_i_to_r: Cipher_State::default(),
            c2_r_to_i: Cipher_State::default(),
            initiator: false,
        };
    }
}

/// handshake_init initializes a [Handshake_State] with the provided parameters.
/// The relevant values are copied into the instance and can be discarded or sanitized right after this call returns (for example the PSK).
/// Note: While this implementation supports setting `e`, this is primarily intended for testing, or cases where the runtime cryptographic entropy source is unavailable. Use of this functionality is strongly discouraged.
#[allow(clippy::too_many_arguments)]
pub fn handshake_init(
    self_: &mut Handshake_State,
    initiator: bool,
    prologue: &[u8],
    s: Option<&Private_Key>,
    rs: Option<&Public_Key>,
    protocol_name: &str,
    psk: &[u8],
    e: Option<&Private_Key>,
) -> Status {
    return protocol::handshakestate_initialize(
        self_,
        initiator,
        prologue,
        s,
        e,
        rs,
        None,
        protocol_name,
        psk,
    );
}

/// handshake_initiator_step takes an input message received from the responder if any and an optional payload to be sent to the responder, and performs one step of the Noise handshake process.
/// It returns the message to send to the responder if any, the payload received from the responder if any, and the status of the handshake. The output message must be sent to the responder even if the status is [Status::Handshake_Complete].
/// The `dst` destination-buffer path is available through [handshake_write_message_to] and [handshake_read_message_to].
pub fn handshake_initiator_step(
    self_: &mut Handshake_State,
    input_message: &[u8],
    payload: &[u8],
) -> (Vec<u8>, Vec<u8>, Status) {
    if input_message.is_empty() {
        let result = protocol::handshakestate_write_message(self_, payload);
        return (result.0, Vec::new(), result.1);
    }
    let read_result = protocol::handshakestate_read_message(self_, input_message);
    let payload_buffer = read_result.0;
    let status = read_result.1;
    if status == Status::Handshake_Pending {
        let write_result = protocol::handshakestate_write_message(self_, payload);
        return (write_result.0, payload_buffer, write_result.1);
    }
    return (Vec::new(), payload_buffer, status);
}

/// handshake_responder_step takes an input message received from the initiator and an optional payload to be sent to the initiator, and performs one step of the Noise handshake process.
/// It returns the message to send to the initiator if any, the payload received from the initiator if any, and the status of the handshake. The output message must be sent to the initiator even if the status is [Status::Handshake_Complete].
/// The `dst` destination-buffer path is available through [handshake_write_message_to] and [handshake_read_message_to].
pub fn handshake_responder_step(
    self_: &mut Handshake_State,
    input_message: &[u8],
    payload: &[u8],
) -> (Vec<u8>, Vec<u8>, Status) {
    if input_message.is_empty() {
        return (Vec::new(), Vec::new(), Status::Invalid_Handshake_Message);
    }
    let read_result = protocol::handshakestate_read_message(self_, input_message);
    let payload_buffer = read_result.0;
    let status = read_result.1;
    if status == Status::Handshake_Pending {
        let write_result = protocol::handshakestate_write_message(self_, payload);
        return (write_result.0, payload_buffer, write_result.1);
    }
    return (Vec::new(), payload_buffer, status);
}

/// handshake_initiator_step_to performs one initiator handshake step into the caller-provided destination buffer `dst`.
/// It returns the received payload length, the output message length and the status. The received payload is written at `dst[..payload_len]` and the output message at `dst[payload_len..payload_len + msg_len]`.
pub fn handshake_initiator_step_to(
    self_: &mut Handshake_State,
    input_message: &[u8],
    payload: &[u8],
    dst: &mut [u8],
) -> (usize, usize, Status) {
    if input_message.is_empty() {
        let write_result = protocol::handshakestate_write_message_to(self_, payload, dst);
        return (0, write_result.0, write_result.1);
    }
    let read_result = protocol::handshakestate_read_message_to(self_, input_message, dst);
    let payload_len = read_result.0;
    let status = read_result.1;
    if status == Status::Handshake_Pending {
        let write_result =
            protocol::handshakestate_write_message_to(self_, payload, &mut dst[payload_len..]);
        return (payload_len, write_result.0, write_result.1);
    }
    return (payload_len, 0, status);
}

/// handshake_responder_step_to performs one responder handshake step into the caller-provided destination buffer `dst`.
/// It returns the received payload length, the output message length and the status. The received payload is written at `dst[..payload_len]` and the output message at `dst[payload_len..payload_len + msg_len]`.
pub fn handshake_responder_step_to(
    self_: &mut Handshake_State,
    input_message: &[u8],
    payload: &[u8],
    dst: &mut [u8],
) -> (usize, usize, Status) {
    if input_message.is_empty() {
        return (0, 0, Status::Invalid_Handshake_Message);
    }
    let read_result = protocol::handshakestate_read_message_to(self_, input_message, dst);
    let payload_len = read_result.0;
    let status = read_result.1;
    if status == Status::Handshake_Pending {
        let write_result =
            protocol::handshakestate_write_message_to(self_, payload, &mut dst[payload_len..]);
        return (payload_len, write_result.0, write_result.1);
    }
    return (payload_len, 0, status);
}

/// handshake_write_message calls the HandshakeState's WriteMessage function directly. In most cases you are better off using [handshake_initiator_step] or [handshake_responder_step].
pub fn handshake_write_message(self_: &mut Handshake_State, payload: &[u8]) -> (Vec<u8>, Status) {
    return protocol::handshakestate_write_message(self_, payload);
}

/// handshake_write_message_to writes the next handshake message directly into `dst`.
pub fn handshake_write_message_to(
    self_: &mut Handshake_State,
    payload: &[u8],
    dst: &mut [u8],
) -> (usize, Status) {
    return protocol::handshakestate_write_message_to(self_, payload, dst);
}

/// handshake_read_message calls the HandshakeState's ReadMessage function directly. In most cases you are better off using [handshake_initiator_step] or [handshake_responder_step].
pub fn handshake_read_message(self_: &mut Handshake_State, message: &[u8]) -> (Vec<u8>, Status) {
    return protocol::handshakestate_read_message(self_, message);
}

/// handshake_read_message_to reads the next handshake message directly into `dst`.
pub fn handshake_read_message_to(
    self_: &mut Handshake_State,
    message: &[u8],
    dst: &mut [u8],
) -> (usize, Status) {
    return protocol::handshakestate_read_message_to(self_, message, dst);
}

/// handshake_split initializes a [Cipher_States] instance from a completed handshake. This can be called once and only once per [Handshake_State] instance.
pub fn handshake_split(self_: &mut Handshake_State, cipher_states: &mut Cipher_States) -> Status {
    if self_.status != Status::Handshake_Complete {
        return self_.status;
    }
    protocol::symmetricstate_split(&mut self_.symmetric_state, cipher_states);
    let is_one_way = match self_.message_pattern {
        Some(p) => p.is_one_way,
        None => false,
    };
    if is_one_way {
        protocol::cipherstate_reset(&mut cipher_states.c2_r_to_i);
        cipher_states.c2_r_to_i.is_invalid = true;
    }
    cipher_states.initiator = self_.initiator;
    self_.status = Status::Handshake_Split;
    return Status::Ok;
}

// handshake_is_complete_status reports whether a handshake has completed and can be queried or split.
fn handshake_is_complete_status(status: Status) -> bool {
    match status {
        Status::Handshake_Complete | Status::Handshake_Split => {
            return true;
        }
        Status::Ok
        | Status::Handshake_Pending
        | Status::Handshake_Failed
        | Status::Invalid_Protocol_String
        | Status::Invalid_Pre_Shared_Key
        | Status::Invalid_DH_Key
        | Status::No_Self_Identity
        | Status::No_Peer_Identity
        | Status::Unexpected_Peer_Identity
        | Status::Unexpected_Pre_Shared_Key
        | Status::DH_Failure
        | Status::Invalid_Handshake_Message
        | Status::Decryption_Failure
        | Status::IV_Exhausted
        | Status::Invalid_Cipher_State
        | Status::Invalid_Destination_Buffer
        | Status::Invalid_Payload_Message
        | Status::Max_Packet_Size
        | Status::Out_Of_Memory => {
            return false;
        }
    }
}

/// handshake_peer_identity returns the peer's static DH key used by a completed handshake.
/// This returns a reference to the [Handshake_State]'s copy of the peer's public key, which gets wiped by [handshake_reset]. If the key is needed after a call to [handshake_reset], it must be copied.
pub fn handshake_peer_identity(self_: &Handshake_State) -> (Option<&Public_Key>, Status) {
    if !handshake_is_complete_status(self_.status) {
        return (None, self_.status);
    }
    if ecdh::curve_public(&self_.rs) == Curve::Invalid {
        return (None, Status::No_Peer_Identity);
    }
    return (Some(&self_.rs), Status::Ok);
}

/// handshake_hash returns the handshake transcript hash of a completed handshake, for the purposes of channel binding. See section 11.2 of the specification for details on usage.
/// This returns a slice of an internal buffer that gets wiped by [handshake_reset]. If the hash is needed after a call to [handshake_reset], the slice must be copied.
pub fn handshake_hash(self_: &Handshake_State) -> (&[u8], Status) {
    if !handshake_is_complete_status(self_.status) {
        return (&[], self_.status);
    }
    return (
        protocol::symmetricstate_get_handshake_hash(&self_.symmetric_state),
        Status::Ok,
    );
}

/// handshake_reset sanitizes the [Handshake_State]. It is both safe and recommended to call this as soon as practical after any calls to [handshake_peer_identity], [handshake_hash], and [handshake_split] are complete.
pub fn handshake_reset(self_: &mut Handshake_State) {
    protocol::handshakestate_reset(self_);
    return;
}

// cipherstates_cs selects the sending or receiving cipher state based on this side's role.
fn cipherstates_cs(self_: &mut Cipher_States, seal_key: bool) -> &mut Cipher_State {
    match self_.initiator {
        true => match seal_key {
            true => {
                return &mut self_.c1_i_to_r;
            }
            false => {
                return &mut self_.c2_r_to_i;
            }
        },
        false => match seal_key {
            true => {
                return &mut self_.c2_r_to_i;
            }
            false => {
                return &mut self_.c1_i_to_r;
            }
        },
    }
}

/// seal_message encrypts the provided data, authenticates the aad and ciphertext, and returns the resulting ciphertext. The ciphertext is always `plaintext.len() + TAG_SIZE` bytes in length.
pub fn seal_message(self_: &mut Cipher_States, aad: &[u8], plaintext: &[u8]) -> (Vec<u8>, Status) {
    let data_len = plaintext.len();
    let mut dst = vec![0u8; data_len + TAG_SIZE];
    let status = protocol::cipherstate_encrypt_with_ad(
        cipherstates_cs(self_, true),
        aad,
        plaintext,
        &mut dst,
    );
    if status != Status::Ok {
        return (Vec::new(), status);
    }
    return (dst, status);
}

/// seal_message_to encrypts the provided data into `dst`.
pub fn seal_message_to(
    self_: &mut Cipher_States,
    aad: &[u8],
    plaintext: &[u8],
    dst: &mut [u8],
) -> Status {
    let data_len = plaintext.len();
    if dst.len() != data_len + TAG_SIZE {
        return Status::Invalid_Destination_Buffer;
    }
    return protocol::cipherstate_encrypt_with_ad(
        cipherstates_cs(self_, true),
        aad,
        plaintext,
        dst,
    );
}

/// open_message authenticates the aad and ciphertext, decrypts the ciphertext and returns the resulting plaintext. The plaintext is always `ciphertext.len() - TAG_SIZE` bytes in length.
pub fn open_message(self_: &mut Cipher_States, aad: &[u8], ciphertext: &[u8]) -> (Vec<u8>, Status) {
    if ciphertext.len() < TAG_SIZE {
        return (Vec::new(), Status::Invalid_Payload_Message);
    }
    let data_len = ciphertext.len() - TAG_SIZE;
    let mut dst = vec![0u8; data_len];
    let status = protocol::cipherstate_decrypt_with_ad(
        cipherstates_cs(self_, false),
        aad,
        ciphertext,
        &mut dst,
    );
    if status != Status::Ok {
        return (Vec::new(), status);
    }
    return (dst, status);
}

/// open_message_to authenticates and decrypts the ciphertext into `dst`.
pub fn open_message_to(
    self_: &mut Cipher_States,
    aad: &[u8],
    ciphertext: &[u8],
    dst: &mut [u8],
) -> Status {
    if ciphertext.len() < TAG_SIZE {
        return Status::Invalid_Payload_Message;
    }
    let data_len = ciphertext.len() - TAG_SIZE;
    if dst.len() != data_len {
        return Status::Invalid_Destination_Buffer;
    }
    return protocol::cipherstate_decrypt_with_ad(
        cipherstates_cs(self_, false),
        aad,
        ciphertext,
        dst,
    );
}

/// cipherstates_rekey updates the selected AEAD key, using a one way function. See section 11.3 of the specification for examples of usage.
/// Note: If one side updates the seal_key, the other side must update the non-seal_key and vice versa.
pub fn cipherstates_rekey(self_: &mut Cipher_States, seal_key: bool) -> Status {
    let cs = cipherstates_cs(self_, seal_key);
    if cs.is_invalid {
        return Status::Invalid_Cipher_State;
    }
    if !protocol::cipherstate_has_key(cs) {
        return Status::Handshake_Pending;
    }
    protocol::cipherstate_rekey(cs);
    return Status::Ok;
}

/// cipherstates_set_n sets the internal counter used to generate the AEAD IV to an explicit value. This can be used to deal with out-of-order transport messages. See section 11.4 of the specification.
/// WARNING: Reusing n across different aad/messages with the same [Cipher_States] will result in catastrophic loss of security.
pub fn cipherstates_set_n(self_: &mut Cipher_States, seal_key: bool, n: u64) -> Status {
    let cs = cipherstates_cs(self_, seal_key);
    if cs.is_invalid {
        return Status::Invalid_Cipher_State;
    }
    if !protocol::cipherstate_has_key(cs) {
        return Status::Handshake_Pending;
    }
    cs.n = n;
    return Status::Ok;
}

/// cipherstates_n returns the internal counter used to generate the AEAD IV. This can be used to deal with out-of-order transport messages. See section 11.4 of the specification.
/// WARNING: Reusing n across different aad/messages with the same [Cipher_States] will result in catastrophic loss of security.
pub fn cipherstates_n(self_: &mut Cipher_States, seal_key: bool) -> (u64, Status) {
    let cs = cipherstates_cs(self_, seal_key);
    if cs.is_invalid {
        return (0, Status::Invalid_Cipher_State);
    }
    if !protocol::cipherstate_has_key(cs) {
        return (0, Status::Handshake_Pending);
    }
    return (cs.n, Status::Ok);
}

/// cipherstates_reset sanitizes the [Cipher_States].
pub fn cipherstates_reset(self_: &mut Cipher_States) {
    self_.initiator = false;
    protocol::cipherstate_reset(&mut self_.c1_i_to_r);
    protocol::cipherstate_reset(&mut self_.c2_r_to_i);
    return;
}

fn split_next<'a>(rest: &mut &'a str, sep: u8) -> (&'a str, bool) {
    let bytes = rest.as_bytes();
    let mut pos: Option<usize> = None;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == sep {
            pos = Some(i);
            break;
        }
        i += 1;
    }
    match pos {
        Some(m) => {
            let result = &rest[..m];
            *rest = &rest[m + 1..];
            return (result, true);
        }
        None => {
            let result = *rest;
            let ok = !result.is_empty();
            *rest = "";
            return (result, ok);
        }
    }
}

// invalid_protocol_result returns the standard parse-failure tuple.
fn invalid_protocol_result() -> (
    Handshake_Pattern,
    Curve,
    aead::Algorithm,
    hash::Algorithm,
    Status,
) {
    return (
        Handshake_Pattern::Invalid,
        Curve::Invalid,
        aead::Algorithm::Invalid,
        hash::Algorithm::Invalid,
        Status::Invalid_Protocol_String,
    );
}

/// split_protocol_string splits a Noise protocol string into its pattern, DH, cipher and hash components.
pub fn split_protocol_string(
    protocol_name: &str,
) -> (
    Handshake_Pattern,
    Curve,
    aead::Algorithm,
    hash::Algorithm,
    Status,
) {
    let mut rest = protocol_name;
    if protocol_name.len() > 255 {
        return invalid_protocol_result();
    }

    let first = split_next(&mut rest, b'_');
    if !first.1 || first.0 != "Noise" {
        return invalid_protocol_result();
    }

    let pattern_part = split_next(&mut rest, b'_');
    if !pattern_part.1 {
        return invalid_protocol_result();
    }
    let pattern = match pattern_part.0 {
        "N" => Handshake_Pattern::N,
        "K" => Handshake_Pattern::K,
        "X" => Handshake_Pattern::X,
        "XX" => Handshake_Pattern::XX,
        "NK" => Handshake_Pattern::NK,
        "NN" => Handshake_Pattern::NN,
        "KN" => Handshake_Pattern::KN,
        "KK" => Handshake_Pattern::KK,
        "NX" => Handshake_Pattern::NX,
        "KX" => Handshake_Pattern::KX,
        "XN" => Handshake_Pattern::XN,
        "IN" => Handshake_Pattern::IN,
        "XK" => Handshake_Pattern::XK,
        "IK" => Handshake_Pattern::IK,
        "IX" => Handshake_Pattern::IX,
        "NK1" => Handshake_Pattern::NK1,
        "NX1" => Handshake_Pattern::NX1,
        "X1N" => Handshake_Pattern::X1N,
        "X1K" => Handshake_Pattern::X1K,
        "XK1" => Handshake_Pattern::XK1,
        "X1K1" => Handshake_Pattern::X1K1,
        "X1X" => Handshake_Pattern::X1X,
        "XX1" => Handshake_Pattern::XX1,
        "X1X1" => Handshake_Pattern::X1X1,
        "K1N" => Handshake_Pattern::K1N,
        "K1K" => Handshake_Pattern::K1K,
        "KK1" => Handshake_Pattern::KK1,
        "K1K1" => Handshake_Pattern::K1K1,
        "K1X" => Handshake_Pattern::K1X,
        "KX1" => Handshake_Pattern::KX1,
        "K1X1" => Handshake_Pattern::K1X1,
        "I1N" => Handshake_Pattern::I1N,
        "I1K" => Handshake_Pattern::I1K,
        "IK1" => Handshake_Pattern::IK1,
        "I1K1" => Handshake_Pattern::I1K1,
        "I1X" => Handshake_Pattern::I1X,
        "IX1" => Handshake_Pattern::IX1,
        "I1X1" => Handshake_Pattern::I1X1,
        "Npsk0" => Handshake_Pattern::Npsk0,
        "Kpsk0" => Handshake_Pattern::Kpsk0,
        "Xpsk1" => Handshake_Pattern::Xpsk1,
        "NNpsk0" => Handshake_Pattern::NNpsk0,
        "NNpsk2" => Handshake_Pattern::NNpsk2,
        "NKpsk0" => Handshake_Pattern::NKpsk0,
        "NKpsk2" => Handshake_Pattern::NKpsk2,
        "NXpsk2" => Handshake_Pattern::NXpsk2,
        "XNpsk3" => Handshake_Pattern::XNpsk3,
        "XKpsk3" => Handshake_Pattern::XKpsk3,
        "XXpsk3" => Handshake_Pattern::XXpsk3,
        "KNpsk0" => Handshake_Pattern::KNpsk0,
        "KNpsk2" => Handshake_Pattern::KNpsk2,
        "KKpsk0" => Handshake_Pattern::KKpsk0,
        "KKpsk2" => Handshake_Pattern::KKpsk2,
        "KXpsk2" => Handshake_Pattern::KXpsk2,
        "INpsk1" => Handshake_Pattern::INpsk1,
        "INpsk2" => Handshake_Pattern::INpsk2,
        "IKpsk1" => Handshake_Pattern::IKpsk1,
        "IKpsk2" => Handshake_Pattern::IKpsk2,
        "IXpsk2" => Handshake_Pattern::IXpsk2,
        _ => Handshake_Pattern::Invalid,
    };

    let dh_part = split_next(&mut rest, b'_');
    if !dh_part.1 {
        return invalid_protocol_result();
    }
    let dh = match dh_part.0 {
        "25519" => Curve::X25519,
        "448" => Curve::X448,
        _ => Curve::Invalid,
    };

    let cipher_part = split_next(&mut rest, b'_');
    if !cipher_part.1 {
        return invalid_protocol_result();
    }
    let cipher = match cipher_part.0 {
        "AESGCM" => aead::Algorithm::AES_GCM_256,
        "ChaChaPoly" => aead::Algorithm::CHACHA20POLY1305,
        _ => aead::Algorithm::Invalid,
    };

    let hash_part = split_next(&mut rest, b'_');
    if !hash_part.1 {
        return invalid_protocol_result();
    }
    let hash_algorithm = match hash_part.0 {
        "SHA512" => hash::Algorithm::SHA512,
        "SHA256" => hash::Algorithm::SHA256,
        "BLAKE2s" => hash::Algorithm::BLAKE2S,
        "BLAKE2b" => hash::Algorithm::BLAKE2B,
        _ => hash::Algorithm::Invalid,
    };

    let mut status = Status::Ok;
    if !rest.is_empty() {
        status = Status::Invalid_Protocol_String;
    }
    if pattern == Handshake_Pattern::Invalid
        || dh == Curve::Invalid
        || cipher == aead::Algorithm::Invalid
        || hash_algorithm == hash::Algorithm::Invalid
    {
        status = Status::Invalid_Protocol_String;
    }
    return (pattern, dh, cipher, hash_algorithm, status);
}
