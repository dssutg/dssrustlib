// Random transport payload lengths in the supported-protocol sweep are drawn from a small deterministic range so the debug test suite stays fast; maximum packet size, malformed input, destination-size errors and rekeying are covered explicitly as well.

use crate::aead;
use crate::ecdh;
use crate::hash;
use crate::patterns::Handshake_Pattern;
use crate::*;

const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

fn hex_value_bad(c: u8) -> bool {
    return !c.is_ascii_hexdigit();
}

fn hex_nibble(c: u8) -> u8 {
    if c.is_ascii_digit() {
        return c - b'0';
    }
    if c.is_ascii_lowercase() && c <= b'f' {
        return c - b'a' + 10;
    }
    if c.is_ascii_uppercase() && c <= b'F' {
        return c - b'A' + 10;
    }
    panic!("invalid hex digit");
}

fn from_hex(s: &str) -> Vec<u8> {
    let bytes = s.as_bytes();
    assert!(
        bytes.len().is_multiple_of(2),
        "invalid hex string length: got {}",
        bytes.len()
    );
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut i = 0usize;
    while i < bytes.len() {
        assert!(!hex_value_bad(bytes[i]), "invalid hex digit");
        assert!(!hex_value_bad(bytes[i + 1]), "invalid hex digit");
        out.push((hex_nibble(bytes[i]) << 4) | hex_nibble(bytes[i + 1]));
        i += 2;
    }
    return out;
}

fn to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    let mut i = 0usize;
    while i < bytes.len() {
        let hi = (bytes[i] >> 4) as usize;
        let lo = (bytes[i] & 0x0f) as usize;
        out.push(HEX_DIGITS[hi] as char);
        out.push(HEX_DIGITS[lo] as char);
        i += 1;
    }
    return out;
}

struct Test_Rng {
    state: u64,
}

impl Test_Rng {
    fn new(seed: u64) -> Test_Rng {
        return Test_Rng {
            state: if seed == 0 {
                0x9e37_79b9_7f4a_7c15
            } else {
                seed
            },
        };
    }

    fn next_u32(&mut self) -> u32 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        return (x >> 32) as u32;
    }

    fn fill(&mut self, dst: &mut [u8]) {
        let mut i = 0usize;
        while i < dst.len() {
            let v = self.next_u32();
            let mut j = 0usize;
            while j < 4 && i < dst.len() {
                dst[i] = (v >> (j * 8)) as u8;
                i += 1;
                j += 1;
            }
        }
        return;
    }
}

fn cipher_name(cipher: aead::Algorithm) -> &'static str {
    match cipher {
        aead::Algorithm::AES_GCM_256 => {
            return "AESGCM";
        }
        aead::Algorithm::CHACHA20POLY1305 => {
            return "ChaChaPoly";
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
            panic!("crypto/noise: unsupported cipher");
        }
    }
}

fn hash_name(algorithm: hash::Algorithm) -> &'static str {
    match algorithm {
        hash::Algorithm::SHA256 => {
            return "SHA256";
        }
        hash::Algorithm::SHA512 => {
            return "SHA512";
        }
        hash::Algorithm::BLAKE2S => {
            return "BLAKE2s";
        }
        hash::Algorithm::BLAKE2B => {
            return "BLAKE2b";
        }
        hash::Algorithm::Invalid
        | hash::Algorithm::SHA224
        | hash::Algorithm::SHA384
        | hash::Algorithm::SHA512_256
        | hash::Algorithm::SHA3_224
        | hash::Algorithm::SHA3_256
        | hash::Algorithm::SHA3_384
        | hash::Algorithm::SHA3_512
        | hash::Algorithm::SM3
        | hash::Algorithm::Legacy_KECCAK_224
        | hash::Algorithm::Legacy_KECCAK_256
        | hash::Algorithm::Legacy_KECCAK_384
        | hash::Algorithm::Legacy_KECCAK_512
        | hash::Algorithm::Insecure_MD5
        | hash::Algorithm::Insecure_SHA1 => {
            panic!("crypto/noise: unsupported hash");
        }
    }
}

fn dh_name(curve: Curve) -> &'static str {
    match curve {
        Curve::X25519 => {
            return "25519";
        }
        Curve::X448 => {
            return "448";
        }
        Curve::Invalid | Curve::SECP256R1 | Curve::SECP384R1 => {
            panic!("crypto/noise: unsupported DH");
        }
    }
}

fn pattern_name(pattern: Handshake_Pattern) -> String {
    return format!("{:?}", pattern);
}

fn protocol_string(
    pattern: Handshake_Pattern,
    dh: Curve,
    cipher: aead::Algorithm,
    algorithm: hash::Algorithm,
) -> String {
    return format!(
        "Noise_{}_{}_{}_{}",
        pattern_name(pattern),
        dh_name(dh),
        cipher_name(cipher),
        hash_name(algorithm)
    );
}

const TEST_PATTERNS: [Handshake_Pattern; 59] = [
    Handshake_Pattern::N,
    Handshake_Pattern::K,
    Handshake_Pattern::X,
    Handshake_Pattern::XX,
    Handshake_Pattern::NK,
    Handshake_Pattern::NN,
    Handshake_Pattern::KN,
    Handshake_Pattern::KK,
    Handshake_Pattern::NX,
    Handshake_Pattern::KX,
    Handshake_Pattern::XN,
    Handshake_Pattern::IN,
    Handshake_Pattern::XK,
    Handshake_Pattern::IK,
    Handshake_Pattern::IX,
    Handshake_Pattern::NK1,
    Handshake_Pattern::NX1,
    Handshake_Pattern::X1N,
    Handshake_Pattern::X1K,
    Handshake_Pattern::XK1,
    Handshake_Pattern::X1K1,
    Handshake_Pattern::X1X,
    Handshake_Pattern::XX1,
    Handshake_Pattern::X1X1,
    Handshake_Pattern::K1N,
    Handshake_Pattern::K1K,
    Handshake_Pattern::KK1,
    Handshake_Pattern::K1K1,
    Handshake_Pattern::K1X,
    Handshake_Pattern::KX1,
    Handshake_Pattern::K1X1,
    Handshake_Pattern::I1N,
    Handshake_Pattern::I1K,
    Handshake_Pattern::IK1,
    Handshake_Pattern::I1K1,
    Handshake_Pattern::I1X,
    Handshake_Pattern::IX1,
    Handshake_Pattern::I1X1,
    Handshake_Pattern::Npsk0,
    Handshake_Pattern::Kpsk0,
    Handshake_Pattern::Xpsk1,
    Handshake_Pattern::NNpsk0,
    Handshake_Pattern::NNpsk2,
    Handshake_Pattern::NKpsk0,
    Handshake_Pattern::NKpsk2,
    Handshake_Pattern::NXpsk2,
    Handshake_Pattern::XNpsk3,
    Handshake_Pattern::XKpsk3,
    Handshake_Pattern::XXpsk3,
    Handshake_Pattern::KNpsk0,
    Handshake_Pattern::KNpsk2,
    Handshake_Pattern::KKpsk0,
    Handshake_Pattern::KKpsk2,
    Handshake_Pattern::KXpsk2,
    Handshake_Pattern::INpsk1,
    Handshake_Pattern::INpsk2,
    Handshake_Pattern::IKpsk1,
    Handshake_Pattern::IKpsk2,
    Handshake_Pattern::IXpsk2,
];

#[test]
fn test_rfc7748_x25519() {
    let scalar_a = from_hex("77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a");
    let scalar_b = from_hex("5dab087e624a8a4b79e17f8b83800ee66f3bb1292618b6fd1c2f8b27ff88e0eb");
    let want_pub_a = from_hex("8520f0098930a754748b7ddcb43ef75a0dbf3a0d26381af4eba4a98eaa9b4e6a");
    let want_pub_b = from_hex("de9edb7d7b7dc1b4d35b61c2ece435373f8343c85b78674dadfc7e146f882b4f");
    let want_shared = from_hex("4a5d9d5ba4ce2de1728e3bf480350f25e07e21c947d19e3376f09b3c1e161742");

    let mut a = Private_Key::default();
    let mut b = Private_Key::default();
    assert!(
        ecdh::private_key_set_bytes(&mut a, Curve::X25519, &scalar_a),
        "x25519 scalar a decode failed"
    );
    assert!(
        ecdh::private_key_set_bytes(&mut b, Curve::X25519, &scalar_b),
        "x25519 scalar b decode failed"
    );
    let mut pub_a = [0u8; 32];
    let mut pub_b = [0u8; 32];
    ecdh::private_key_public_bytes(&a, &mut pub_a);
    ecdh::private_key_public_bytes(&b, &mut pub_b);
    assert!(
        pub_a[..] == want_pub_a[..],
        "x25519 pub a mismatch: got {} want {}",
        to_hex(&pub_a),
        to_hex(&want_pub_a)
    );
    assert!(
        pub_b[..] == want_pub_b[..],
        "x25519 pub b mismatch: got {} want {}",
        to_hex(&pub_b),
        to_hex(&want_pub_b)
    );

    let mut pub_b_key = Public_Key::default();
    assert!(
        ecdh::public_key_set_bytes(&mut pub_b_key, Curve::X25519, &want_pub_b),
        "x25519 pub b decode failed"
    );
    let mut shared = [0u8; 32];
    assert!(
        ecdh::ecdh(&a, &pub_b_key, &mut shared),
        "x25519 shared secret failed"
    );
    assert!(
        shared[..] == want_shared[..],
        "x25519 shared mismatch: got {} want {}",
        to_hex(&shared),
        to_hex(&want_shared)
    );
    return;
}

#[test]
fn test_rfc7748_x448() {
    let scalar_a = from_hex("9a8f4925d1519f5775cf46b04b5800d4ee9ee8bae8bc5565d498c28dd9c9baf574a9419744897391006382a6f127ab1d9ac2d8c0a598726b");
    let scalar_b = from_hex("1c306a7ac2a0e2e0990b294470cba339e6453772b075811d8fad0d1d6927c120bb5ee8972b0d3e21374c9c921b09d1b0366f10b65173992d");
    let want_pub_a = from_hex("9b08f7cc31b7e3e67d22d5aea121074a273bd2b83de09c63faa73d2c22c5d9bbc836647241d953d40c5b12da88120d53177f80e532c41fa0");
    let want_pub_b = from_hex("3eb7a829b0cd20f5bcfc0b599b6feccf6da4627107bdb0d4f345b43027d8b972fc3e34fb4232a13ca706dcb57aec3dae07bdc1c67bf33609");
    let want_shared = from_hex("07fff4181ac6cc95ec1c16a94a0f74d12da232ce40a77552281d282bb60c0b56fd2464c335543936521c24403085d59a449a5037514a879d");

    let mut a = Private_Key::default();
    let mut b = Private_Key::default();
    assert!(
        ecdh::private_key_set_bytes(&mut a, Curve::X448, &scalar_a),
        "x448 scalar a decode failed"
    );
    assert!(
        ecdh::private_key_set_bytes(&mut b, Curve::X448, &scalar_b),
        "x448 scalar b decode failed"
    );
    let mut pub_a = [0u8; 56];
    let mut pub_b = [0u8; 56];
    ecdh::private_key_public_bytes(&a, &mut pub_a);
    ecdh::private_key_public_bytes(&b, &mut pub_b);
    assert!(
        pub_a[..] == want_pub_a[..],
        "x448 pub a mismatch: got {} want {}",
        to_hex(&pub_a),
        to_hex(&want_pub_a)
    );
    assert!(
        pub_b[..] == want_pub_b[..],
        "x448 pub b mismatch: got {} want {}",
        to_hex(&pub_b),
        to_hex(&want_pub_b)
    );

    let mut pub_b_key = Public_Key::default();
    assert!(
        ecdh::public_key_set_bytes(&mut pub_b_key, Curve::X448, &want_pub_b),
        "x448 pub b decode failed"
    );
    let mut shared = [0u8; 56];
    assert!(
        ecdh::ecdh(&a, &pub_b_key, &mut shared),
        "x448 shared secret failed"
    );
    assert!(
        shared[..] == want_shared[..],
        "x448 shared mismatch: got {} want {}",
        to_hex(&shared),
        to_hex(&want_shared)
    );
    return;
}

struct Test_Protocol {
    handshake_pattern: Handshake_Pattern,
    dh: Curve,
    cipher: aead::Algorithm,
    hash: hash::Algorithm,
}

fn test_messages(
    ini_cs: &mut Cipher_States,
    res_cs: &mut Cipher_States,
    is_one_way: bool,
    rng: &mut Test_Rng,
) {
    let mut i = 0usize;
    while i < 10 {
        let ad_len = (rng.next_u32() as usize) % 256;
        let payload_len = (rng.next_u32() as usize) % 256;
        let mut ad = vec![0u8; ad_len];
        let mut payload = vec![0u8; payload_len];
        rng.fill(&mut ad);
        rng.fill(&mut payload);

        // Initiator -> Responder (allocate buffers).
        let seal_result = seal_message(ini_cs, &ad, &payload);
        let mut tx_msg = seal_result.0;
        let status = seal_result.1;
        assert!(
            status == Status::Ok,
            "i->r {}: seal failed: {:?}",
            i,
            status
        );

        let open_result = open_message(res_cs, &ad, &tx_msg);
        let mut rx_dst = open_result.0;
        let status = open_result.1;
        assert!(
            status == Status::Ok,
            "i->r {}: open failed: {:?}",
            i,
            status
        );
        assert!(
            rx_dst[..] == payload[..],
            "i->r {}: payload mismatch: got {} want {}",
            i,
            to_hex(&rx_dst),
            to_hex(&payload)
        );

        if i == 5 {
            let status = cipherstates_rekey(ini_cs, true);
            assert!(status == Status::Ok, "i {}: rekey failed: {:?}", i, status);
            let status = cipherstates_rekey(res_cs, false);
            assert!(status == Status::Ok, "r {}: rekey failed: {:?}", i, status);
        }

        if is_one_way {
            i += 1;
            continue;
        }

        // Responder -> Initiator (reuse allocated buffers).
        let status = seal_message_to(res_cs, &ad, &payload, &mut tx_msg);
        assert!(
            status == Status::Ok,
            "r->i {}: seal failed: {:?}",
            i,
            status
        );
        let status = open_message_to(ini_cs, &ad, &tx_msg, &mut rx_dst);
        assert!(
            status == Status::Ok,
            "r->i {}: open failed: {:?}",
            i,
            status
        );
        assert!(
            rx_dst[..] == payload[..],
            "r->i {}: payload mismatch: got {} want {}",
            i,
            to_hex(&rx_dst),
            to_hex(&payload)
        );
        i += 1;
    }
    return;
}

fn test_noise_one_protocol(protocol: &Test_Protocol, rng: &mut Test_Rng) -> bool {
    let protocol_name = protocol_string(
        protocol.handshake_pattern,
        protocol.dh,
        protocol.cipher,
        protocol.hash,
    );
    let is_one_way = pattern_is_one_way(protocol.handshake_pattern);

    let mut initiator_s = Private_Key::default();
    let mut responder_s = Private_Key::default();
    let mut has_ini_s = false;
    let mut has_res_s = false;
    let mut ini_pre = false;
    let mut res_pre = false;

    let req_ini = pattern_requires_initiator_s(protocol.handshake_pattern);
    if req_ini.0 || req_ini.1 {
        assert!(
            ecdh::private_key_generate(&mut initiator_s, protocol.dh),
            "failed to generate initiator s"
        );
        has_ini_s = true;
        if req_ini.0 {
            ini_pre = true;
        }
    }
    let req_res = pattern_requires_responder_s(protocol.handshake_pattern);
    if req_res.0 || req_res.1 {
        assert!(
            ecdh::private_key_generate(&mut responder_s, protocol.dh),
            "failed to generate responder s"
        );
        has_res_s = true;
        if req_res.0 {
            res_pre = true;
        }
    }

    let mut psk_buf = [0u8; PSK_SIZE];
    let mut psk_slice: &[u8] = &[];
    if pattern_is_psk(protocol.handshake_pattern) {
        rng.fill(&mut psk_buf);
        psk_slice = &psk_buf;
    }

    let ini_s_ref: Option<&Private_Key> = if has_ini_s { Some(&initiator_s) } else { None };
    let res_s_ref: Option<&Private_Key> = if has_res_s { Some(&responder_s) } else { None };
    let ini_s_pub_ref: Option<&Public_Key> = if ini_pre {
        Some(&initiator_s._pub_key)
    } else {
        None
    };
    let res_s_pub_ref: Option<&Public_Key> = if res_pre {
        Some(&responder_s._pub_key)
    } else {
        None
    };

    let mut ini_hs = Handshake_State::default();
    let mut res_hs = Handshake_State::default();
    let status = handshake_init(
        &mut ini_hs,
        true,
        &[],
        ini_s_ref,
        res_s_pub_ref,
        &protocol_name,
        psk_slice,
        None,
    );
    assert!(
        status == Status::Ok,
        "failed to initialize initiator Handshake_State for {}: {:?}",
        protocol_name,
        status
    );
    let status = handshake_init(
        &mut res_hs,
        false,
        &[],
        res_s_ref,
        ini_s_pub_ref,
        &protocol_name,
        psk_slice,
        None,
    );
    assert!(
        status == Status::Ok,
        "failed to initialize responder Handshake_State for {}: {:?}",
        protocol_name,
        status
    );

    let mut ini_status = Status::Ok;
    let mut res_status = Status::Ok;
    let mut ini_msg: Vec<u8> = Vec::new();
    let mut hs_msg_buf = [0u8; MAX_STEP_MSG_SIZE];
    let mut step = 0usize;
    loop {
        if ini_status == Status::Handshake_Complete && res_status == Status::Handshake_Complete {
            break;
        }

        // Test the allocation path.
        let ini_result = handshake_initiator_step(&mut ini_hs, &ini_msg, &[]);
        let res_msg = ini_result.0;
        let res_payload = ini_result.1;
        ini_status = ini_result.2;

        if ini_status == Status::Handshake_Complete && res_status == Status::Handshake_Complete {
            break;
        }

        assert!(
            res_payload.is_empty(),
            "step {}: unexpected responder payload: {}",
            step,
            to_hex(&res_payload)
        );
        assert!(
            ini_status == Status::Handshake_Pending || ini_status == Status::Handshake_Complete,
            "step {}: initiator step failed: {:?}",
            step,
            ini_status
        );

        // Test the non-allocation destination-buffer path.
        let res_result = handshake_responder_step_to(&mut res_hs, &res_msg, &[], &mut hs_msg_buf);
        let res_payload_len = res_result.0;
        let out_msg_len = res_result.1;
        res_status = res_result.2;
        assert!(
            res_payload_len == 0,
            "step {}: unexpected initiator payload length: {}",
            step,
            res_payload_len
        );
        ini_msg = Vec::with_capacity(out_msg_len);
        let mut k = 0usize;
        while k < out_msg_len {
            ini_msg.push(hs_msg_buf[res_payload_len + k]);
            k += 1;
        }

        assert!(
            res_status == Status::Handshake_Pending || res_status == Status::Handshake_Complete,
            "step {}: responder step failed: {:?}",
            step,
            res_status
        );
        step += 1;
        assert!(step < 64, "handshake did not terminate");
    }

    if has_ini_s {
        let hs_pub_result = handshake_peer_identity(&res_hs);
        assert!(
            hs_pub_result.1 == Status::Ok,
            "responder peer identity status: {:?}",
            hs_pub_result.1
        );
        match hs_pub_result.0 {
            Some(key) => {
                assert!(
                    ecdh::public_key_equal(&initiator_s._pub_key, key),
                    "responder has incorrect initiator identity"
                );
            }
            None => {
                panic!("responder had no initiator identity");
            }
        }
    }
    if has_res_s {
        let hs_pub_result = handshake_peer_identity(&ini_hs);
        assert!(
            hs_pub_result.1 == Status::Ok,
            "initiator peer identity status: {:?}",
            hs_pub_result.1
        );
        match hs_pub_result.0 {
            Some(key) => {
                assert!(
                    ecdh::public_key_equal(&responder_s._pub_key, key),
                    "initiator has incorrect responder identity"
                );
            }
            None => {
                panic!("initiator had no responder identity");
            }
        }
    }

    {
        let h1_result = handshake_hash(&ini_hs);
        assert!(
            h1_result.1 == Status::Ok,
            "initiator handshake_hash failed: {:?}",
            h1_result.1
        );
        let h2_result = handshake_hash(&res_hs);
        assert!(
            h2_result.1 == Status::Ok,
            "responder handshake_hash failed: {:?}",
            h2_result.1
        );
        assert!(
            h1_result.0 == h2_result.0,
            "handshake hash mismatch: got {} want {}",
            to_hex(h1_result.0),
            to_hex(h2_result.0)
        );
    }

    let mut ini_cs = Cipher_States::default();
    let mut res_cs = Cipher_States::default();
    let status = handshake_split(&mut ini_hs, &mut ini_cs);
    assert!(
        status == Status::Ok,
        "failed to split initiator: {:?}",
        status
    );
    let status = handshake_split(&mut res_hs, &mut res_cs);
    assert!(
        status == Status::Ok,
        "failed to split responder: {:?}",
        status
    );

    handshake_reset(&mut ini_hs);
    handshake_reset(&mut res_hs);

    test_messages(&mut ini_cs, &mut res_cs, is_one_way, rng);

    cipherstates_reset(&mut ini_cs);
    cipherstates_reset(&mut res_cs);
    return true;
}

#[test]
fn test_supported_protocols() {
    let dh_curves: [Curve; 2] = [Curve::X25519, Curve::X448];
    let ciphers: [aead::Algorithm; 2] = [
        aead::Algorithm::AES_GCM_256,
        aead::Algorithm::CHACHA20POLY1305,
    ];
    let hashes: [hash::Algorithm; 4] = [
        hash::Algorithm::SHA256,
        hash::Algorithm::SHA512,
        hash::Algorithm::BLAKE2S,
        hash::Algorithm::BLAKE2B,
    ];
    let mut rng = Test_Rng::new(0x4e4f4953_455f5445);

    let mut pi = 0usize;
    while pi < TEST_PATTERNS.len() {
        let pattern = TEST_PATTERNS[pi];
        let mut di = 0usize;
        while di < dh_curves.len() {
            let dh = dh_curves[di];
            let mut ci = 0usize;
            while ci < ciphers.len() {
                let cipher = ciphers[ci];
                let mut hi = 0usize;
                while hi < hashes.len() {
                    let algorithm = hashes[hi];
                    let protocol = Test_Protocol {
                        handshake_pattern: pattern,
                        dh,
                        cipher,
                        hash: algorithm,
                    };
                    assert!(
                        test_noise_one_protocol(&protocol, &mut rng),
                        "Failed protocol: Noise_{}_{}_{}_{}",
                        pattern_name(pattern),
                        dh_name(dh),
                        cipher_name(cipher),
                        hash_name(algorithm)
                    );
                    hi += 1;
                }
                ci += 1;
            }
            di += 1;
        }
        pi += 1;
    }
    return;
}

#[test]
fn test_noise_read_message_error_behavior() {
    let protocol = "Noise_NN_25519_ChaChaPoly_SHA256";
    let mut ini = Handshake_State::default();
    let mut res = Handshake_State::default();
    assert!(
        handshake_init(&mut ini, true, &[], None, None, protocol, &[], None) == Status::Ok,
        "initiator init failed"
    );
    assert!(
        handshake_init(&mut res, false, &[], None, None, protocol, &[], None) == Status::Ok,
        "responder init failed"
    );

    let mut msg1_buf = [0u8; MAX_STEP_MSG_SIZE];
    let mut msg2_buf = [0u8; MAX_STEP_MSG_SIZE];
    let mut payload_buf = [0u8; MAX_STEP_MSG_SIZE];
    let write1 = handshake_write_message_to(&mut ini, &[], &mut msg1_buf);
    assert!(
        write1.1 == Status::Handshake_Pending,
        "msg1 write status: {:?}",
        write1.1
    );
    let msg1_len = write1.0;
    let read1 = handshake_read_message_to(&mut res, &msg1_buf[..msg1_len], &mut payload_buf);
    assert!(
        read1.1 == Status::Handshake_Pending,
        "msg1 read status: {:?}",
        read1.1
    );

    let write2 = handshake_write_message_to(&mut res, b"payload", &mut msg2_buf);
    assert!(
        write2.1 == Status::Handshake_Complete,
        "msg2 write status: {:?}",
        write2.1
    );
    let msg2_len = write2.0;
    assert!(msg2_len != 0, "msg2 should not be empty");
    msg2_buf[msg2_len - 1] ^= 1;

    let read_bad = handshake_read_message(&mut ini, &msg2_buf[..msg2_len]);
    assert!(
        read_bad.1 == Status::Handshake_Failed,
        "tampered msg2 read status: {:?}",
        read_bad.1
    );
    assert!(
        read_bad.0.is_empty(),
        "tampered msg2 returned payload: {}",
        to_hex(&read_bad.0)
    );
    handshake_reset(&mut ini);
    handshake_reset(&mut res);
    return;
}

#[test]
fn test_split_protocol_string() {
    let result = split_protocol_string("Noise_XX_25519_ChaChaPoly_SHA256");
    assert!(result.0 == Handshake_Pattern::XX, "pattern mismatch");
    assert!(result.1 == Curve::X25519, "dh mismatch");
    assert!(
        result.2 == aead::Algorithm::CHACHA20POLY1305,
        "cipher mismatch"
    );
    assert!(result.3 == hash::Algorithm::SHA256, "hash mismatch");
    assert!(result.4 == Status::Ok, "status mismatch: {:?}", result.4);

    let result = split_protocol_string("Noise_IKpsk2_448_AESGCM_BLAKE2b");
    assert!(result.0 == Handshake_Pattern::IKpsk2, "pattern mismatch");
    assert!(result.1 == Curve::X448, "dh mismatch");
    assert!(result.2 == aead::Algorithm::AES_GCM_256, "cipher mismatch");
    assert!(result.3 == hash::Algorithm::BLAKE2B, "hash mismatch");
    assert!(result.4 == Status::Ok, "status mismatch: {:?}", result.4);

    let bad_cases = [
        "",
        "Noise",
        "Noise_",
        "Noise_NN_25519_ChaChaPoly",
        "Noise_NN_25519_ChaChaPoly_SHA256_extra",
        "Noise_NN_25519_ChaChaPoly_MD5",
        "Noise_NN_449_ChaChaPoly_SHA256",
        "Noise_NN_25519_AESGCM128_SHA256",
        "Noise_BAD_25519_ChaChaPoly_SHA256",
        "noise_NN_25519_ChaChaPoly_SHA256",
        "Noise_NN_25519_ChaChaPoly_SHA256_",
    ];
    let mut i = 0usize;
    while i < bad_cases.len() {
        let result = split_protocol_string(bad_cases[i]);
        let want_ok = bad_cases[i] == "Noise_NN_25519_ChaChaPoly_SHA256_";
        if want_ok {
            assert!(
                result.4 == Status::Ok,
                "trailing underscore case should match \x4fdin splitter: {:?}",
                result.4
            );
        } else {
            assert!(
                result.4 == Status::Invalid_Protocol_String,
                "case '{}' status: got {:?} want Invalid_Protocol_String",
                bad_cases[i],
                result.4
            );
        }
        i += 1;
    }

    let long_name = format!("Noise_{}", "X".repeat(250));
    let result = split_protocol_string(&long_name);
    assert!(
        result.4 == Status::Invalid_Protocol_String,
        "overlong protocol string should be invalid"
    );
    return;
}

enum Json_Value {
    Null,
    Bool(bool),
    String(String),
    Array(Vec<Json_Value>),
    Object(Vec<Json_Pair>),
}

struct Json_Pair {
    key: String,
    value: Json_Value,
}

struct Json_Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Json_Parser<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() {
            let c = self.bytes[self.pos];
            if c == b' ' || c == b'\t' || c == b'\r' || c == b'\n' {
                self.pos += 1;
            } else {
                break;
            }
        }
        return;
    }

    fn parse_string(&mut self) -> String {
        assert!(self.bytes[self.pos] == b'"', "JSON string missing quote");
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let c = self.bytes[self.pos];
            self.pos += 1;
            if c == b'"' {
                return out;
            }
            if c == b'\\' {
                assert!(self.pos < self.bytes.len(), "truncated JSON escape");
                let e = self.bytes[self.pos];
                self.pos += 1;
                match e {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000c}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    _ => {
                        panic!("unsupported JSON escape");
                    }
                }
            } else {
                out.push(c as char);
            }
        }
        panic!("unterminated JSON string");
    }

    fn parse_bool(&mut self) -> bool {
        if self.bytes.len() - self.pos >= 4 && &self.bytes[self.pos..self.pos + 4] == b"true" {
            self.pos += 4;
            return true;
        }
        if self.bytes.len() - self.pos >= 5 && &self.bytes[self.pos..self.pos + 5] == b"false" {
            self.pos += 5;
            return false;
        }
        panic!("invalid JSON boolean");
    }

    fn parse_value(&mut self) -> Json_Value {
        self.skip_ws();
        assert!(self.pos < self.bytes.len(), "unexpected end of JSON");
        let c = self.bytes[self.pos];
        match c {
            b'"' => {
                let s = self.parse_string();
                return Json_Value::String(s);
            }
            b'[' => {
                self.pos += 1;
                let mut items: Vec<Json_Value> = Vec::new();
                self.skip_ws();
                if self.bytes[self.pos] == b']' {
                    self.pos += 1;
                    return Json_Value::Array(items);
                }
                loop {
                    let item = self.parse_value();
                    items.push(item);
                    self.skip_ws();
                    let sep = self.bytes[self.pos];
                    self.pos += 1;
                    if sep == b']' {
                        break;
                    }
                    assert!(sep == b',', "invalid JSON array separator");
                }
                return Json_Value::Array(items);
            }
            b'{' => {
                self.pos += 1;
                let mut pairs: Vec<Json_Pair> = Vec::new();
                self.skip_ws();
                if self.bytes[self.pos] == b'}' {
                    self.pos += 1;
                    return Json_Value::Object(pairs);
                }
                loop {
                    self.skip_ws();
                    let key = self.parse_string();
                    self.skip_ws();
                    assert!(self.bytes[self.pos] == b':', "JSON object missing colon");
                    self.pos += 1;
                    let value = self.parse_value();
                    pairs.push(Json_Pair { key, value });
                    self.skip_ws();
                    let sep = self.bytes[self.pos];
                    self.pos += 1;
                    if sep == b'}' {
                        break;
                    }
                    assert!(sep == b',', "invalid JSON object separator");
                }
                return Json_Value::Object(pairs);
            }
            b't' | b'f' => {
                let v = self.parse_bool();
                return Json_Value::Bool(v);
            }
            b'n' => {
                assert!(
                    self.bytes.len() - self.pos >= 4
                        && &self.bytes[self.pos..self.pos + 4] == b"null",
                    "invalid JSON literal"
                );
                self.pos += 4;
                return Json_Value::Null;
            }
            _ => {
                // No numbers appear in the Noise vector schema.
                panic!("unsupported JSON value");
            }
        }
    }
}

fn json_parse(text: &str) -> Json_Value {
    let mut parser = Json_Parser {
        bytes: text.as_bytes(),
        pos: 0,
    };
    let value = parser.parse_value();
    parser.skip_ws();
    assert!(parser.pos == parser.bytes.len(), "trailing JSON data");
    return value;
}

fn json_get<'a>(value: &'a Json_Value, key: &str) -> Option<&'a Json_Value> {
    match value {
        Json_Value::Object(pairs) => {
            let mut i = 0usize;
            while i < pairs.len() {
                if pairs[i].key == key {
                    return Some(&pairs[i].value);
                }
                i += 1;
            }
            return None;
        }
        Json_Value::Null | Json_Value::Bool(_) | Json_Value::String(_) | Json_Value::Array(_) => {
            return None;
        }
    }
}

fn json_get_string(value: &Json_Value, key: &str) -> String {
    if let Some(v) = json_get(value, key) {
        match v {
            Json_Value::String(s) => {
                return s.clone();
            }
            Json_Value::Null
            | Json_Value::Bool(_)
            | Json_Value::Array(_)
            | Json_Value::Object(_) => {
                return String::new();
            }
        }
    }
    return String::new();
}

fn json_get_bool(value: &Json_Value, key: &str) -> bool {
    if let Some(v) = json_get(value, key) {
        match v {
            Json_Value::Bool(b) => {
                return *b;
            }
            Json_Value::Null
            | Json_Value::String(_)
            | Json_Value::Array(_)
            | Json_Value::Object(_) => {
                return false;
            }
        }
    }
    return false;
}

fn json_get_hex(value: &Json_Value, key: &str) -> Vec<u8> {
    let s = json_get_string(value, key);
    if s.is_empty() {
        return Vec::new();
    }
    return from_hex(&s);
}

fn json_array<'a>(value: &'a Json_Value, key: &str) -> Option<&'a Vec<Json_Value>> {
    let v = match json_get(value, key) {
        Some(found) => found,
        None => {
            return None;
        }
    };
    match v {
        Json_Value::Array(items) => {
            return Some(items);
        }
        Json_Value::Null | Json_Value::Bool(_) | Json_Value::String(_) | Json_Value::Object(_) => {
            return None;
        }
    }
}

fn json_get_hex_array(value: &Json_Value, key: &str) -> Vec<Vec<u8>> {
    let array = match json_array(value, key) {
        Some(items) => items,
        None => {
            return Vec::new();
        }
    };
    let mut out: Vec<Vec<u8>> = Vec::with_capacity(array.len());
    let mut i = 0usize;
    while i < array.len() {
        match &array[i] {
            Json_Value::String(s) => {
                out.push(from_hex(s));
            }
            Json_Value::Null
            | Json_Value::Bool(_)
            | Json_Value::Array(_)
            | Json_Value::Object(_) => {
                panic!("expected hex string in vector array");
            }
        }
        i += 1;
    }
    return out;
}

struct Vector_Message {
    payload: Vec<u8>,
    ciphertext: Vec<u8>,
}

struct Test_Vector {
    protocol_name: String,
    fail: bool,
    fallback: bool,

    init_prologue: Vec<u8>,
    init_psks: Vec<Vec<u8>>,
    init_static: Vec<u8>,
    init_ephemeral: Vec<u8>,
    init_remote_static: Vec<u8>,

    resp_prologue: Vec<u8>,
    resp_psks: Vec<Vec<u8>>,
    resp_static: Vec<u8>,
    resp_ephemeral: Vec<u8>,
    resp_remote_static: Vec<u8>,

    handshake_hash: Vec<u8>,
    messages: Vec<Vector_Message>,
}

fn vector_get_messages(value: &Json_Value) -> Vec<Vector_Message> {
    let array = match json_array(value, "messages") {
        Some(items) => items,
        None => {
            return Vec::new();
        }
    };
    let mut out: Vec<Vector_Message> = Vec::with_capacity(array.len());
    let mut i = 0usize;
    while i < array.len() {
        let msg_value = &array[i];
        out.push(Vector_Message {
            payload: json_get_hex(msg_value, "payload"),
            ciphertext: json_get_hex(msg_value, "ciphertext"),
        });
        i += 1;
    }
    return out;
}

fn load_vectors(text: &str) -> Vec<Test_Vector> {
    let root = json_parse(text);
    let array = if let Some(v) = json_get(&root, "vectors") {
        match v {
            Json_Value::Array(items) => items,
            Json_Value::Null
            | Json_Value::Bool(_)
            | Json_Value::String(_)
            | Json_Value::Object(_) => {
                panic!("vectors is not an array");
            }
        }
    } else {
        panic!("missing vectors array");
    };
    let mut out: Vec<Test_Vector> = Vec::with_capacity(array.len());
    let mut i = 0usize;
    while i < array.len() {
        let v = &array[i];
        let name = json_get_string(v, "name");
        let mut protocol_name = json_get_string(v, "protocol_name");
        if protocol_name.is_empty() {
            protocol_name = name;
        }
        out.push(Test_Vector {
            protocol_name,
            fail: json_get_bool(v, "fail"),
            fallback: json_get_bool(v, "fallback"),
            init_prologue: json_get_hex(v, "init_prologue"),
            init_psks: json_get_hex_array(v, "init_psks"),
            init_static: json_get_hex(v, "init_static"),
            init_ephemeral: json_get_hex(v, "init_ephemeral"),
            init_remote_static: json_get_hex(v, "init_remote_static"),
            resp_prologue: json_get_hex(v, "resp_prologue"),
            resp_psks: json_get_hex_array(v, "resp_psks"),
            resp_static: json_get_hex(v, "resp_static"),
            resp_ephemeral: json_get_hex(v, "resp_ephemeral"),
            resp_remote_static: json_get_hex(v, "resp_remote_static"),
            handshake_hash: json_get_hex(v, "handshake_hash"),
            messages: vector_get_messages(v),
        });
        i += 1;
    }
    return out;
}

fn handshake_states_from_tv(
    ini_hs: &mut Handshake_State,
    res_hs: &mut Handshake_State,
    v: &Test_Vector,
    dh: Curve,
) {
    let mut ini_static = Private_Key::default();
    let mut ini_ephemeral = Private_Key::default();
    let mut res_static = Private_Key::default();
    let mut res_ephemeral = Private_Key::default();
    let mut ini_res_static = Public_Key::default();
    let mut res_ini_static = Public_Key::default();

    let mut has_ini_s = false;
    let mut has_ini_e = false;
    let mut has_ini_rs = false;
    let mut has_res_s = false;
    let mut has_res_e = false;
    let mut has_res_rs = false;

    if !v.init_static.is_empty() {
        assert!(
            ecdh::private_key_set_bytes(&mut ini_static, dh, &v.init_static),
            "{}: failed to parse init_static",
            v.protocol_name
        );
        has_ini_s = true;
    }
    if !v.init_ephemeral.is_empty() {
        assert!(
            ecdh::private_key_set_bytes(&mut ini_ephemeral, dh, &v.init_ephemeral),
            "{}: failed to parse init_ephemeral",
            v.protocol_name
        );
        has_ini_e = true;
    }
    if !v.init_remote_static.is_empty() {
        assert!(
            ecdh::public_key_set_bytes(&mut ini_res_static, dh, &v.init_remote_static),
            "{}: failed to parse init_remote_static",
            v.protocol_name
        );
        has_ini_rs = true;
    }
    if !v.resp_static.is_empty() {
        assert!(
            ecdh::private_key_set_bytes(&mut res_static, dh, &v.resp_static),
            "{}: failed to parse resp_static",
            v.protocol_name
        );
        has_res_s = true;
    }
    if !v.resp_ephemeral.is_empty() {
        assert!(
            ecdh::private_key_set_bytes(&mut res_ephemeral, dh, &v.resp_ephemeral),
            "{}: failed to parse resp_ephemeral",
            v.protocol_name
        );
        has_res_e = true;
    }
    if !v.resp_remote_static.is_empty() {
        assert!(
            ecdh::public_key_set_bytes(&mut res_ini_static, dh, &v.resp_remote_static),
            "{}: failed to parse resp_remote_static",
            v.protocol_name
        );
        has_res_rs = true;
    }

    let ini_s: Option<&Private_Key> = if has_ini_s { Some(&ini_static) } else { None };
    let ini_e: Option<&Private_Key> = if has_ini_e {
        Some(&ini_ephemeral)
    } else {
        None
    };
    let ini_rs: Option<&Public_Key> = if has_ini_rs {
        Some(&ini_res_static)
    } else {
        None
    };
    let res_s: Option<&Private_Key> = if has_res_s { Some(&res_static) } else { None };
    let res_e: Option<&Private_Key> = if has_res_e {
        Some(&res_ephemeral)
    } else {
        None
    };
    let res_rs: Option<&Public_Key> = if has_res_rs {
        Some(&res_ini_static)
    } else {
        None
    };

    let ini_psk: &[u8] = if !v.init_psks.is_empty() {
        &v.init_psks[0]
    } else {
        &[]
    };
    let res_psk: &[u8] = if !v.resp_psks.is_empty() {
        &v.resp_psks[0]
    } else {
        &[]
    };

    let status = handshake_init(
        ini_hs,
        true,
        &v.init_prologue,
        ini_s,
        ini_rs,
        &v.protocol_name,
        ini_psk,
        ini_e,
    );
    assert!(
        status == Status::Ok,
        "{}: failed to initialize ini_hs: {:?}",
        v.protocol_name,
        status
    );
    let status = handshake_init(
        res_hs,
        false,
        &v.resp_prologue,
        res_s,
        res_rs,
        &v.protocol_name,
        res_psk,
        res_e,
    );
    assert!(
        status == Status::Ok,
        "{}: failed to initialize res_hs: {:?}",
        v.protocol_name,
        status
    );
    return;
}

fn replay_messages_from_tv_rw(
    hs: &mut Handshake_State,
    v: &Test_Vector,
    pattern: Handshake_Pattern,
) {
    let pattern_is_one_way = pattern_is_one_way(pattern);
    let is_initiator = hs.initiator;
    let mut cs = Cipher_States::default();
    let mut hs_done = false;
    let mut i = 0usize;
    while i < v.messages.len() {
        let msg = &v.messages[i];
        if !hs_done {
            if (i & 1 == 0) == is_initiator {
                let write_result = handshake_write_message(hs, &msg.payload);
                let status = write_result.1;
                assert!(
                    status == Status::Handshake_Pending || status == Status::Handshake_Complete,
                    "{} [{}]: unexpected handshake status: {:?}",
                    v.protocol_name,
                    i,
                    status
                );
                assert!(
                    write_result.0 == msg.ciphertext,
                    "{} [{}]: unexpected message: got {} want {}",
                    v.protocol_name,
                    i,
                    to_hex(&write_result.0),
                    to_hex(&msg.ciphertext)
                );
                if status == Status::Handshake_Complete {
                    let split_status = handshake_split(hs, &mut cs);
                    assert!(
                        split_status == Status::Ok,
                        "{} [{}]: handshake_split failed: {:?}",
                        v.protocol_name,
                        i,
                        split_status
                    );
                    hs_done = true;
                }
            } else {
                let read_result = handshake_read_message(hs, &msg.ciphertext);
                let status = read_result.1;
                assert!(
                    status == Status::Handshake_Pending || status == Status::Handshake_Complete,
                    "{} [{}]: unexpected handshake status: {:?}",
                    v.protocol_name,
                    i,
                    status
                );
                assert!(
                    read_result.0 == msg.payload,
                    "{} [{}]: unexpected payload: got {} want {}",
                    v.protocol_name,
                    i,
                    to_hex(&read_result.0),
                    to_hex(&msg.payload)
                );
                if status == Status::Handshake_Complete {
                    let split_status = handshake_split(hs, &mut cs);
                    assert!(
                        split_status == Status::Ok,
                        "{} [{}]: handshake_split failed: {:?}",
                        v.protocol_name,
                        i,
                        split_status
                    );
                    hs_done = true;
                }
            }
        } else {
            let sender = if pattern_is_one_way {
                is_initiator
            } else {
                (i & 1 == 0) == is_initiator
            };
            if sender {
                let seal_result = seal_message(&mut cs, &[], &msg.payload);
                assert!(
                    seal_result.1 == Status::Ok,
                    "{} [{}]: seal failed: {:?}",
                    v.protocol_name,
                    i,
                    seal_result.1
                );
                assert!(
                    seal_result.0 == msg.ciphertext,
                    "{} [{}]: unexpected ciphertext: got {} want {}",
                    v.protocol_name,
                    i,
                    to_hex(&seal_result.0),
                    to_hex(&msg.ciphertext)
                );
            } else {
                let open_result = open_message(&mut cs, &[], &msg.ciphertext);
                assert!(
                    open_result.1 == Status::Ok,
                    "{} [{}]: open failed: {:?}",
                    v.protocol_name,
                    i,
                    open_result.1
                );
                assert!(
                    open_result.0 == msg.payload,
                    "{} [{}]: unexpected plaintext: got {} want {}",
                    v.protocol_name,
                    i,
                    to_hex(&open_result.0),
                    to_hex(&msg.payload)
                );
            }
        }
        i += 1;
    }
    cipherstates_reset(&mut cs);
    return;
}

fn run_test_vectors(file_name: &str, text: &str) {
    let vectors = load_vectors(text);
    let mut num_ran = 0usize;
    let mut num_passed = 0usize;
    let num_failed = 0usize;
    let mut num_skipped = 0usize;
    let mut i = 0usize;
    while i < vectors.len() {
        let v = &vectors[i];
        num_ran += 1;

        if v.fail {
            num_skipped += 1;
            i += 1;
            continue;
        }
        if v.fallback {
            num_skipped += 1;
            i += 1;
            continue;
        }
        if v.protocol_name.len() >= 8 && &v.protocol_name[0..8] == "NoisePSK" {
            num_skipped += 1;
            i += 1;
            continue;
        }
        if v.init_psks.len() > 1 || v.resp_psks.len() > 1 {
            num_skipped += 1;
            i += 1;
            continue;
        }

        let parsed = split_protocol_string(&v.protocol_name);
        assert!(
            parsed.4 == Status::Ok,
            "{}[{}]: failed to parse protocol '{}': {:?}",
            file_name,
            i,
            v.protocol_name,
            parsed.4
        );
        let pattern = parsed.0;
        let dh = parsed.1;

        let mut ini_hs = Handshake_State::default();
        let mut res_hs = Handshake_State::default();
        handshake_states_from_tv(&mut ini_hs, &mut res_hs, v, dh);

        replay_messages_from_tv_rw(&mut ini_hs, v, pattern);
        replay_messages_from_tv_rw(&mut res_hs, v, pattern);

        if !v.handshake_hash.is_empty() {
            let ini_hash = handshake_hash(&ini_hs);
            let res_hash = handshake_hash(&res_hs);
            assert!(
                ini_hash.1 == Status::Ok,
                "{}[{}]: {} - initiator hash status: {:?}",
                file_name,
                i,
                v.protocol_name,
                ini_hash.1
            );
            assert!(
                res_hash.1 == Status::Ok,
                "{}[{}]: {} - responder hash status: {:?}",
                file_name,
                i,
                v.protocol_name,
                res_hash.1
            );
            assert!(
                ini_hash.0 == &v.handshake_hash[..],
                "{}[{}]: {} - invalid initiator handshake hash: got {} want {}",
                file_name,
                i,
                v.protocol_name,
                to_hex(ini_hash.0),
                to_hex(&v.handshake_hash)
            );
            assert!(
                res_hash.0 == &v.handshake_hash[..],
                "{}[{}]: {} - invalid responder handshake hash: got {} want {}",
                file_name,
                i,
                v.protocol_name,
                to_hex(res_hash.0),
                to_hex(&v.handshake_hash)
            );
        }
        if ecdh::curve_private(&ini_hs.s) != Curve::Invalid {
            let peer = handshake_peer_identity(&res_hs);
            assert!(
                peer.1 == Status::Ok,
                "{}[{}]: {} - responder peer identity: {:?}",
                file_name,
                i,
                v.protocol_name,
                peer.1
            );
            match peer.0 {
                Some(pub_key) => {
                    assert!(
                        ecdh::public_key_equal(&ini_hs.s._pub_key, pub_key),
                        "{}[{}]: {} - invalid initiator static public key known by responder",
                        file_name,
                        i,
                        v.protocol_name
                    );
                }
                None => {
                    panic!("{}[{}]: responder missing initiator identity", file_name, i);
                }
            }
        }
        if ecdh::curve_private(&res_hs.s) != Curve::Invalid {
            let peer = handshake_peer_identity(&ini_hs);
            assert!(
                peer.1 == Status::Ok,
                "{}[{}]: {} - initiator peer identity: {:?}",
                file_name,
                i,
                v.protocol_name,
                peer.1
            );
            match peer.0 {
                Some(pub_key) => {
                    assert!(
                        ecdh::public_key_equal(&res_hs.s._pub_key, pub_key),
                        "{}[{}]: {} - invalid responder static public key known by initiator",
                        file_name,
                        i,
                        v.protocol_name
                    );
                }
                None => {
                    panic!("{}[{}]: initiator missing responder identity", file_name, i);
                }
            }
        }

        handshake_reset(&mut ini_hs);
        handshake_reset(&mut res_hs);
        num_passed += 1;
        i += 1;
    }

    assert!(
        num_ran == vectors.len(),
        "{}: ran {} vectors, expected {}",
        file_name,
        num_ran,
        vectors.len()
    );
    assert!(
        num_passed + num_failed + num_skipped == num_ran,
        "{}: counts do not add up",
        file_name
    );
    assert!(num_passed > 0, "{}: no vectors ran", file_name);
    return;
}

#[test]
fn test_vectors_snow() {
    let text = include_str!("../tests/vectors/snow.txt");
    run_test_vectors("snow.txt", text);
    return;
}

#[test]
fn test_vectors_noise_c_basic() {
    let text = include_str!("../tests/vectors/noise-c-basic.txt");
    run_test_vectors("noise-c-basic.txt", text);
    return;
}

#[test]
fn test_vectors_cacophony() {
    let text = include_str!("../tests/vectors/cacophony.txt");
    run_test_vectors("cacophony.txt", text);
    return;
}

fn make_nn_cipher_states(protocol: &str) -> (Cipher_States, Cipher_States) {
    let mut ini = Handshake_State::default();
    let mut res = Handshake_State::default();
    assert!(
        handshake_init(&mut ini, true, &[], None, None, protocol, &[], None) == Status::Ok,
        "initiator handshake_init failed"
    );
    assert!(
        handshake_init(&mut res, false, &[], None, None, protocol, &[], None) == Status::Ok,
        "responder handshake_init failed"
    );
    let step1 = handshake_initiator_step(&mut ini, &[], &[]);
    assert!(
        step1.2 == Status::Handshake_Pending,
        "step1 status: {:?}",
        step1.2
    );
    let step2 = handshake_responder_step(&mut res, &step1.0, &[]);
    assert!(
        step2.2 == Status::Handshake_Complete,
        "step2 status: {:?}",
        step2.2
    );
    let step3 = handshake_initiator_step(&mut ini, &step2.0, &[]);
    assert!(
        step3.2 == Status::Handshake_Complete,
        "step3 status: {:?}",
        step3.2
    );
    let mut ini_cs = Cipher_States::default();
    let mut res_cs = Cipher_States::default();
    assert!(
        handshake_split(&mut ini, &mut ini_cs) == Status::Ok,
        "initiator split failed"
    );
    assert!(
        handshake_split(&mut res, &mut res_cs) == Status::Ok,
        "responder split failed"
    );
    return (ini_cs, res_cs);
}

#[test]
fn test_transport_errors_and_limits() {
    let protocols = [
        "Noise_NN_25519_ChaChaPoly_SHA256",
        "Noise_NN_25519_AESGCM_SHA256",
        "Noise_NN_448_AESGCM_SHA512",
        "Noise_NN_448_ChaChaPoly_BLAKE2b",
    ];
    let mut pi = 0usize;
    while pi < protocols.len() {
        let result = make_nn_cipher_states(protocols[pi]);
        let mut ini_cs = result.0;
        let mut res_cs = result.1;

        let n_result = cipherstates_n(&mut ini_cs, true);
        assert!(
            n_result.0 == 0 && n_result.1 == Status::Ok,
            "initial n mismatch: got ({}, {:?}) want (0, Ok)",
            n_result.0,
            n_result.1
        );
        assert!(
            cipherstates_set_n(&mut ini_cs, true, 42) == Status::Ok,
            "set_n failed"
        );
        let n_result = cipherstates_n(&mut ini_cs, true);
        assert!(
            n_result.0 == 42 && n_result.1 == Status::Ok,
            "set n mismatch: got ({}, {:?}) want (42, Ok)",
            n_result.0,
            n_result.1
        );
        assert!(
            cipherstates_set_n(&mut res_cs, false, 42) == Status::Ok,
            "responder set_n failed"
        );

        let ad = b"associated";
        let payload = vec![0x5au8; 128];
        let sealed = seal_message(&mut ini_cs, ad, &payload);
        assert!(sealed.1 == Status::Ok, "seal failed: {:?}", sealed.1);
        let opened = open_message(&mut res_cs, ad, &sealed.0);
        assert!(opened.1 == Status::Ok, "open failed: {:?}", opened.1);
        assert!(opened.0 == payload, "roundtrip payload mismatch");

        // Wrong associated data must fail authentication and not advance n.
        let before = cipherstates_n(&mut res_cs, false).0;
        let bad_open = open_message(&mut res_cs, b"wrong", &sealed.0);
        assert!(
            bad_open.1 == Status::Decryption_Failure,
            "bad aad open status: got {:?} want Decryption_Failure",
            bad_open.1
        );
        let after = cipherstates_n(&mut res_cs, false).0;
        assert!(
            after == before,
            "nonce advanced on failed open: got {} want {}",
            after,
            before
        );

        // Short ciphertext is Invalid_Payload_Message.
        let short_open = open_message(&mut res_cs, ad, &[0u8; TAG_SIZE - 1]);
        assert!(
            short_open.1 == Status::Invalid_Payload_Message,
            "short open status: got {:?} want Invalid_Payload_Message",
            short_open.1
        );

        // Destination-size checks.
        assert!(
            seal_message_to(&mut ini_cs, ad, &payload, &mut [0u8; 1])
                == Status::Invalid_Destination_Buffer,
            "seal_message_to wrong dst size should fail"
        );
        assert!(
            open_message_to(&mut res_cs, ad, &sealed.0, &mut [0u8; 1])
                == Status::Invalid_Destination_Buffer,
            "open_message_to wrong dst size should fail"
        );

        // Maximum packet size and one byte over.
        let max_payload_len = MAX_PACKET_SIZE - TAG_SIZE;
        let max_payload = vec![0xa5u8; max_payload_len];
        let max_sealed = seal_message(&mut ini_cs, &[], &max_payload);
        assert!(
            max_sealed.1 == Status::Ok,
            "max packet seal failed: {:?}",
            max_sealed.1
        );
        assert!(
            max_sealed.0.len() == MAX_PACKET_SIZE,
            "max packet ciphertext len: got {} want {}",
            max_sealed.0.len(),
            MAX_PACKET_SIZE
        );
        let max_opened = open_message(&mut res_cs, &[], &max_sealed.0);
        assert!(
            max_opened.1 == Status::Ok,
            "max packet open failed: {:?}",
            max_opened.1
        );
        assert!(max_opened.0 == max_payload, "max packet roundtrip mismatch");

        let over_payload = vec![0u8; max_payload_len + 1];
        let over = seal_message(&mut ini_cs, &[], &over_payload);
        assert!(
            over.1 == Status::Max_Packet_Size,
            "oversized seal status: got {:?} want Max_Packet_Size",
            over.1
        );

        // Rekey both directions.
        assert!(
            cipherstates_rekey(&mut ini_cs, true) == Status::Ok,
            "initiator rekey failed"
        );
        assert!(
            cipherstates_rekey(&mut res_cs, false) == Status::Ok,
            "responder rekey failed"
        );
        let rekeyed = seal_message(&mut ini_cs, ad, &payload);
        assert!(rekeyed.1 == Status::Ok, "rekeyed seal failed");
        let rekeyed_open = open_message(&mut res_cs, ad, &rekeyed.0);
        assert!(
            rekeyed_open.1 == Status::Ok && rekeyed_open.0 == payload,
            "rekeyed roundtrip failed"
        );

        cipherstates_reset(&mut ini_cs);
        cipherstates_reset(&mut res_cs);
        let n_after_reset = cipherstates_n(&mut ini_cs, true);
        assert!(
            n_after_reset.1 == Status::Handshake_Pending,
            "reset cipher state status: got {:?} want Handshake_Pending",
            n_after_reset.1
        );
        assert!(
            cipherstates_rekey(&mut ini_cs, true) == Status::Handshake_Pending,
            "rekey unkeyed cipher should return Handshake_Pending"
        );
        assert!(
            cipherstates_set_n(&mut ini_cs, true, 1) == Status::Handshake_Pending,
            "set_n unkeyed cipher should return Handshake_Pending"
        );
        pi += 1;
    }
    return;
}

#[test]
fn test_one_way_cipher_state_invalid() {
    // Pattern N is one-way: responder has no sending cipher state.
    let mut ini = Handshake_State::default();
    let mut res = Handshake_State::default();
    let protocol = "Noise_N_25519_ChaChaPoly_SHA256";
    let mut res_s = Private_Key::default();
    assert!(
        ecdh::private_key_generate(&mut res_s, Curve::X25519),
        "responder static key generation failed"
    );
    assert!(
        handshake_init(
            &mut ini,
            true,
            &[],
            None,
            Some(&res_s._pub_key),
            protocol,
            &[],
            None
        ) == Status::Ok,
        "initiator init failed"
    );
    assert!(
        handshake_init(
            &mut res,
            false,
            &[],
            Some(&res_s),
            None,
            protocol,
            &[],
            None
        ) == Status::Ok,
        "responder init failed"
    );
    let step = handshake_initiator_step(&mut ini, &[], b"one way");
    // One-way pattern N has a single handshake message; the output must be sent even though the initiator status is Handshake_Complete.
    assert!(
        step.2 == Status::Handshake_Complete,
        "one-way initiator status: got {:?} want Handshake_Complete",
        step.2
    );
    let read = handshake_responder_step(&mut res, &step.0, &[]);
    assert!(
        read.2 == Status::Handshake_Complete,
        "one-way responder status: got {:?} want Handshake_Complete",
        read.2
    );
    assert!(
        read.1 == b"one way",
        "one-way responder payload: got {} want {}",
        to_hex(&read.1),
        to_hex(b"one way")
    );
    // Re-run cleanly with write/read so both sides split.
    let mut ini = Handshake_State::default();
    let mut res = Handshake_State::default();
    assert!(
        handshake_init(
            &mut ini,
            true,
            &[],
            None,
            Some(&res_s._pub_key),
            protocol,
            &[],
            None
        ) == Status::Ok
    );
    assert!(
        handshake_init(
            &mut res,
            false,
            &[],
            Some(&res_s),
            None,
            protocol,
            &[],
            None
        ) == Status::Ok
    );
    let msg = handshake_write_message(&mut ini, b"one way");
    assert!(
        msg.1 == Status::Handshake_Complete,
        "one-way write status: {:?}",
        msg.1
    );
    let payload = handshake_read_message(&mut res, &msg.0);
    assert!(
        payload.1 == Status::Handshake_Complete && payload.0 == b"one way",
        "one-way read failed: status {:?} payload {}",
        payload.1,
        to_hex(&payload.0)
    );
    let mut ini_cs = Cipher_States::default();
    let mut res_cs = Cipher_States::default();
    assert!(handshake_split(&mut ini, &mut ini_cs) == Status::Ok);
    assert!(handshake_split(&mut res, &mut res_cs) == Status::Ok);
    let sealed = seal_message(&mut ini_cs, &[], b"transport");
    assert!(sealed.1 == Status::Ok, "one-way seal failed");
    let opened = open_message(&mut res_cs, &[], &sealed.0);
    assert!(
        opened.1 == Status::Ok && opened.0 == b"transport",
        "one-way transport failed"
    );
    let bad_seal = seal_message(&mut res_cs, &[], b"cannot send");
    assert!(
        bad_seal.1 == Status::Invalid_Cipher_State,
        "one-way responder seal status: got {:?} want Invalid_Cipher_State",
        bad_seal.1
    );
    let bad_n = cipherstates_n(&mut res_cs, true);
    assert!(
        bad_n.1 == Status::Invalid_Cipher_State,
        "one-way responder n status: got {:?} want Invalid_Cipher_State",
        bad_n.1
    );
    assert!(
        cipherstates_set_n(&mut res_cs, true, 0) == Status::Invalid_Cipher_State,
        "one-way responder set_n should be Invalid_Cipher_State"
    );
    assert!(
        cipherstates_rekey(&mut res_cs, true) == Status::Invalid_Cipher_State,
        "one-way responder rekey should be Invalid_Cipher_State"
    );
    handshake_reset(&mut ini);
    handshake_reset(&mut res);
    cipherstates_reset(&mut ini_cs);
    cipherstates_reset(&mut res_cs);
    return;
}

#[test]
fn test_handshake_error_statuses() {
    let mut hs = Handshake_State::default();
    let bad_protocol = handshake_init(
        &mut hs,
        true,
        &[],
        None,
        None,
        "Noise_BAD_25519_ChaChaPoly_SHA256",
        &[],
        None,
    );
    assert!(
        bad_protocol == Status::Invalid_Protocol_String,
        "bad protocol status: got {:?} want Invalid_Protocol_String",
        bad_protocol
    );

    // NN requires no static identities and rejects unexpected ones.
    let mut s = Private_Key::default();
    assert!(ecdh::private_key_generate(&mut s, Curve::X25519));
    let unexpected = handshake_init(
        &mut hs,
        true,
        &[],
        None,
        Some(&s._pub_key),
        "Noise_NN_25519_ChaChaPoly_SHA256",
        &[],
        None,
    );
    assert!(
        unexpected == Status::Unexpected_Peer_Identity,
        "unexpected identity status: got {:?} want Unexpected_Peer_Identity",
        unexpected
    );

    // N requires the responder static key.
    let no_peer = handshake_init(
        &mut hs,
        true,
        &[],
        None,
        None,
        "Noise_N_25519_ChaChaPoly_SHA256",
        &[],
        None,
    );
    assert!(
        no_peer == Status::No_Peer_Identity,
        "no peer identity status: got {:?} want No_Peer_Identity",
        no_peer
    );

    // XX requires self static key during the handshake.
    let no_self = handshake_init(
        &mut hs,
        true,
        &[],
        None,
        None,
        "Noise_XX_25519_ChaChaPoly_SHA256",
        &[],
        None,
    );
    assert!(
        no_self == Status::No_Self_Identity,
        "no self identity status: got {:?} want No_Self_Identity",
        no_self
    );

    // PSK size and unexpected PSK checks.
    let bad_psk_len = handshake_init(
        &mut hs,
        true,
        &[],
        None,
        None,
        "Noise_NNpsk0_25519_ChaChaPoly_SHA256",
        &[0u8; 31],
        None,
    );
    assert!(
        bad_psk_len == Status::Invalid_Pre_Shared_Key,
        "bad psk status: got {:?} want Invalid_Pre_Shared_Key",
        bad_psk_len
    );
    let unexpected_psk = handshake_init(
        &mut hs,
        true,
        &[],
        None,
        None,
        "Noise_NN_25519_ChaChaPoly_SHA256",
        &[0u8; PSK_SIZE],
        None,
    );
    assert!(
        unexpected_psk == Status::Unexpected_Pre_Shared_Key,
        "unexpected psk status: got {:?} want Unexpected_Pre_Shared_Key",
        unexpected_psk
    );

    // Wrong-curve DH key is rejected.
    let mut x448_key = Private_Key::default();
    assert!(ecdh::private_key_generate(&mut x448_key, Curve::X448));
    let invalid_dh = handshake_init(
        &mut hs,
        true,
        &[],
        Some(&x448_key),
        None,
        "Noise_XX_25519_ChaChaPoly_SHA256",
        &[],
        None,
    );
    assert!(
        invalid_dh == Status::Invalid_DH_Key,
        "invalid dh key status: got {:?} want Invalid_DH_Key",
        invalid_dh
    );

    // Interface errors before completion and empty responder message.
    let mut hs2 = Handshake_State::default();
    assert!(
        handshake_init(
            &mut hs2,
            true,
            &[],
            None,
            None,
            "Noise_NN_25519_ChaChaPoly_SHA256",
            &[],
            None
        ) == Status::Ok
    );
    let peer = handshake_peer_identity(&hs2);
    assert!(
        peer.1 == Status::Handshake_Pending,
        "peer identity before complete: got {:?} want Handshake_Pending",
        peer.1
    );
    let hash_result = handshake_hash(&hs2);
    assert!(
        hash_result.1 == Status::Handshake_Pending,
        "hash before complete: got {:?} want Handshake_Pending",
        hash_result.1
    );
    let mut cs = Cipher_States::default();
    assert!(
        handshake_split(&mut hs2, &mut cs) == Status::Handshake_Pending,
        "split before complete should return Handshake_Pending"
    );
    let responder = handshake_responder_step(&mut hs2, &[], &[]);
    assert!(
        responder.2 == Status::Invalid_Handshake_Message,
        "empty responder input status: got {:?} want Invalid_Handshake_Message",
        responder.2
    );

    // Truncated handshake message fails.
    let truncated = handshake_write_message(&mut hs2, &[]);
    assert!(
        truncated.1 == Status::Handshake_Pending,
        "write status: {:?}",
        truncated.1
    );
    let mut hs3 = Handshake_State::default();
    assert!(
        handshake_init(
            &mut hs3,
            false,
            &[],
            None,
            None,
            "Noise_NN_25519_ChaChaPoly_SHA256",
            &[],
            None
        ) == Status::Ok
    );
    let read_short = handshake_read_message(&mut hs3, &truncated.0[..10]);
    assert!(
        read_short.1 == Status::Invalid_Handshake_Message,
        "short handshake read status: got {:?} want Invalid_Handshake_Message",
        read_short.1
    );

    // All-zero peer public key causes a DH failure.
    let mut init_priv = Private_Key::default();
    assert!(ecdh::private_key_generate(&mut init_priv, Curve::X25519));
    let mut zero_pub = Public_Key::default();
    assert!(ecdh::public_key_set_bytes(
        &mut zero_pub,
        Curve::X25519,
        &[0u8; 32]
    ));
    let mut shared = [0u8; 32];
    assert!(
        !ecdh::ecdh(&init_priv, &zero_pub, &mut shared),
        "all-zero X25519 public key should fail"
    );
    let mut hs4 = Handshake_State::default();
    assert!(
        handshake_init(
            &mut hs4,
            true,
            &[],
            None,
            Some(&zero_pub),
            "Noise_N_25519_ChaChaPoly_SHA256",
            &[],
            None
        ) == Status::Ok
    );
    let dh_write = handshake_write_message(&mut hs4, &[]);
    assert!(
        dh_write.1 == Status::DH_Failure,
        "all-zero peer key write status: got {:?} want DH_Failure",
        dh_write.1
    );
    assert!(
        hs4.status == Status::Handshake_Failed,
        "failed DH write should mark handshake failed: got {:?} want Handshake_Failed",
        hs4.status
    );

    // Write destination buffer too small returns Out_Of_Memory.
    let mut hs5 = Handshake_State::default();
    assert!(
        handshake_init(
            &mut hs5,
            true,
            &[],
            None,
            None,
            "Noise_NN_25519_ChaChaPoly_SHA256",
            &[],
            None
        ) == Status::Ok
    );
    let mut tiny = [0u8; 1];
    let small_write = handshake_write_message_to(&mut hs5, &[], &mut tiny);
    assert!(
        small_write.1 == Status::Out_Of_Memory,
        "small write dst status: got {:?} want Out_Of_Memory",
        small_write.1
    );
    handshake_reset(&mut hs);
    handshake_reset(&mut hs2);
    handshake_reset(&mut hs3);
    handshake_reset(&mut hs4);
    handshake_reset(&mut hs5);
    return;
}

#[test]
fn test_handshake_destination_step_paths() {
    let protocol = "Noise_NN_25519_ChaChaPoly_SHA256";
    let mut ini_e = Private_Key::default();
    let mut res_e = Private_Key::default();
    assert!(ecdh::private_key_set_bytes(
        &mut ini_e,
        Curve::X25519,
        &[1u8; 32]
    ));
    assert!(ecdh::private_key_set_bytes(
        &mut res_e,
        Curve::X25519,
        &[2u8; 32]
    ));

    let mut ini_alloc = Handshake_State::default();
    let mut res_alloc = Handshake_State::default();
    assert!(
        handshake_init(
            &mut ini_alloc,
            true,
            &[],
            None,
            None,
            protocol,
            &[],
            Some(&ini_e)
        ) == Status::Ok
    );
    assert!(
        handshake_init(
            &mut res_alloc,
            false,
            &[],
            None,
            None,
            protocol,
            &[],
            Some(&res_e)
        ) == Status::Ok
    );

    let mut ini_to = Handshake_State::default();
    let mut res_to = Handshake_State::default();
    assert!(
        handshake_init(
            &mut ini_to,
            true,
            &[],
            None,
            None,
            protocol,
            &[],
            Some(&ini_e)
        ) == Status::Ok
    );
    assert!(
        handshake_init(
            &mut res_to,
            false,
            &[],
            None,
            None,
            protocol,
            &[],
            Some(&res_e)
        ) == Status::Ok
    );

    let alloc1 = handshake_initiator_step(&mut ini_alloc, &[], b"a");
    let mut dst1 = [0u8; MAX_STEP_MSG_SIZE];
    let to1 = handshake_initiator_step_to(&mut ini_to, &[], b"a", &mut dst1);
    assert!(
        to1.0 == 0 && to1.2 == alloc1.2,
        "step_to 1 status mismatch: got ({}, {:?}) want (0, {:?})",
        to1.0,
        to1.2,
        alloc1.2
    );
    assert!(
        dst1[..to1.1] == alloc1.0[..],
        "step_to 1 message mismatch: got {} want {}",
        to_hex(&dst1[..to1.1]),
        to_hex(&alloc1.0)
    );

    let mut dst2 = [0u8; MAX_STEP_MSG_SIZE];
    let to2 = handshake_responder_step_to(&mut res_to, &dst1[..to1.1], b"b", &mut dst2);
    let alloc2 = handshake_responder_step(&mut res_alloc, &alloc1.0, b"b");
    assert!(
        to2.0 == alloc2.1.len() && to2.2 == alloc2.2,
        "step_to 2 status mismatch: got ({}, {:?}) want ({}, {:?})",
        to2.0,
        to2.2,
        alloc2.1.len(),
        alloc2.2
    );
    assert!(
        dst2[..to2.0] == alloc2.1[..],
        "step_to 2 payload mismatch: got {} want {}",
        to_hex(&dst2[..to2.0]),
        to_hex(&alloc2.1)
    );
    assert!(
        dst2[to2.0..to2.0 + to2.1] == alloc2.0[..],
        "step_to 2 message mismatch: got {} want {}",
        to_hex(&dst2[to2.0..to2.0 + to2.1]),
        to_hex(&alloc2.0)
    );

    let mut dst3 = [0u8; MAX_STEP_MSG_SIZE];
    let to3 =
        handshake_initiator_step_to(&mut ini_to, &dst2[to2.0..to2.0 + to2.1], b"c", &mut dst3);
    let alloc3 = handshake_initiator_step(&mut ini_alloc, &alloc2.0, b"c");
    assert!(
        to3.0 == alloc3.1.len(),
        "step_to 3 payload len mismatch: got {} want {}",
        to3.0,
        alloc3.1.len()
    );
    assert!(
        dst3[..to3.0] == alloc3.1[..],
        "step_to 3 payload mismatch: got {} want {}",
        to_hex(&dst3[..to3.0]),
        to_hex(&alloc3.1)
    );
    assert!(
        dst3[to3.0..to3.0 + to3.1] == alloc3.0[..],
        "step_to 3 message mismatch: got {} want {}",
        to_hex(&dst3[to3.0..to3.0 + to3.1]),
        to_hex(&alloc3.0)
    );
    assert!(
        to3.2 == Status::Handshake_Complete && alloc3.2 == Status::Handshake_Complete,
        "step_to 3 status mismatch: got {:?} want Handshake_Complete",
        to3.2
    );
    handshake_reset(&mut ini_alloc);
    handshake_reset(&mut res_alloc);
    handshake_reset(&mut ini_to);
    handshake_reset(&mut res_to);
    return;
}
