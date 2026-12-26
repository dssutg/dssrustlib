use crate::*;

struct Rfc_Vector {
    priv_key: &'static str,
    pub_key: &'static str,
    msg: &'static str,
    sig: &'static str,
}

struct Speccheck_Vector {
    pub_key: &'static str,
    msg: &'static str,
    sig: &'static str,
    pub_key_ok: bool,
    sig_ok: bool,
    sig_ok_relaxed: bool,
}

fn hex_nibble(c: u8) -> u8 {
    if c >= b'0' && c <= b'9' {
        return c - b'0';
    }
    if c >= b'a' && c <= b'f' {
        return c - b'a' + 10;
    }
    if c >= b'A' && c <= b'F' {
        return c - b'A' + 10;
    }
    panic!("invalid hex digit");
}

fn hex_decode(s: &str) -> Vec<u8> {
    let bytes: &[u8] = s.as_bytes();
    assert!(bytes.len() % 2 == 0, "odd hex length");
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len() / 2);
    let mut i: usize = 0;
    while i < bytes.len() {
        let hi: u8 = hex_nibble(bytes[i]);
        let lo: u8 = hex_nibble(bytes[i + 1]);
        out.push((hi << 4) | lo);
        i += 2;
    }
    return out;
}

fn hex_encode(bytes: &[u8]) -> String {
    let digits: &[u8; 16] = b"0123456789abcdef";
    let mut out: String = String::with_capacity(bytes.len() * 2);
    let mut i: usize = 0;
    while i < bytes.len() {
        let hi: usize = (bytes[i] >> 4) as usize;
        let lo: usize = (bytes[i] & 0x0f) as usize;
        out.push(digits[hi] as char);
        out.push(digits[lo] as char);
        i += 1;
    }
    return out;
}

#[test]
fn test_ed25519_rfc8032() {
    // Test vectors from RFC 8032.
    let vectors: [Rfc_Vector; 4] = [
        Rfc_Vector {
            priv_key: "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60",
            pub_key: "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a",
            msg: "",
            sig: "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b",
        },
        Rfc_Vector {
            priv_key: "4ccd089b28ff96da9db6c346ec114e0f5b8a319f35aba624da8cf6ed4fb8a6fb",
            pub_key: "3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c",
            msg: "72",
            sig: "92a009a9f0d4cab8720e820b5f642540a2b27b5416503f8fb3762223ebdb69da085ac1e43e15996e458f3613d0f11d8c387b2eaeb4302aeeb00d291612bb0c00",
        },
        Rfc_Vector {
            priv_key: "c5aa8df43f9f837bedb7442f31dcb7b166d38535076f094b85ce3a2e0b4458f7",
            pub_key: "fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025",
            msg: "af82",
            sig: "6291d657deec24024827e69c3abe01a30ce548a284743a445e3680d7db5ac3ac18ff9b538d16f290ae67f760984dc6594a7c15e9716ed28dc027beceea1ec40a",
        },
                // TEST 1024.
        Rfc_Vector {
            priv_key: "833fe62409237b9d62ec77587520911e9a759cec1d19755b7da901b96dca3d42",
            pub_key: "ec172b93ad5e563bf4932c70e1245034c35467ef2efd4d64ebf819683467e2bf",
            msg: "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f",
            sig: "dc2a4459e7369633a52b1bf277839a00201009a3efbf3ecb69bea2186c26b58909351fc9ac90b3ecfdfbc7c66431e0303dca179c138ac17ad9bef1177331a704",
        },
    ];

    let mut i: usize = 0;
    while i < vectors.len() {
        let v = &vectors[i];
        let priv_bytes: Vec<u8> = hex_decode(v.priv_key);
        let pub_bytes: Vec<u8> = hex_decode(v.pub_key);
        let mut msg_bytes: Vec<u8> = hex_decode(v.msg);
        let sig_bytes: Vec<u8> = hex_decode(v.sig);

        let mut priv_key: Private_Key = Private_Key::default();
        let ok: bool = private_key_set_bytes(&mut priv_key, &priv_bytes);
        assert!(ok, "expected valid private key {}", v.priv_key);

        let mut key_bytes: [u8; 32] = [0u8; 32];
        private_key_bytes(&priv_key, &mut key_bytes);
        let priv_s: String = hex_encode(&key_bytes);
        assert!(
            priv_s == v.priv_key,
            "expected private key {} round-trip, got {}",
            v.priv_key,
            priv_s
        );

        let mut pub_key: Public_Key = Public_Key::default();
        let ok_pub: bool = public_key_set_bytes(&mut pub_key, &pub_bytes);
        assert!(ok_pub, "expected valid public key {}", v.pub_key);

        let mut pub_out: [u8; 32] = [0u8; 32];
        public_key_bytes(&pub_key, &mut pub_out);
        let pub_s: String = hex_encode(&pub_out);
        assert!(
            pub_s == v.pub_key,
            "expected public key {} round-trip, got {}",
            v.pub_key,
            pub_s
        );

        let mut derived_out: [u8; 32] = [0u8; 32];
        private_key_public_bytes(&priv_key, &mut derived_out);
        let derived_s: String = hex_encode(&derived_out);
        assert!(
            derived_s == v.pub_key,
            "expected derived public key {}, got {}",
            v.pub_key,
            derived_s
        );

        let mut sig: [u8; 64] = [0u8; 64];
        sign(&priv_key, &msg_bytes, &mut sig);
        let sig_hex: String = hex_encode(&sig);
        assert!(
            sig_hex == v.sig,
            "expected {} for sign({}, {}), got {}",
            v.sig,
            v.priv_key,
            v.msg,
            sig_hex
        );

        let ok_verify: bool = verify(&pub_key, &msg_bytes, &sig_bytes, false);
        assert!(
            ok_verify,
            "expected true for verify({}, {}, {})",
            v.pub_key, v.msg, v.sig
        );

        let mut derived_pub: Public_Key = Public_Key::default();
        public_key_set_priv(&mut derived_pub, &priv_key);
        let ok_derived: bool = verify(&derived_pub, &msg_bytes, &sig_bytes, false);
        assert!(
            ok_derived,
            "expected true for verify(pub({}), {} {})",
            v.priv_key, v.msg, v.sig
        );

        // Corrupt the message and make sure verification fails.
        if msg_bytes.len() == 0 {
            msg_bytes = vec![69u8];
        } else {
            msg_bytes[0] ^= 69u8;
        }
        let ok_corrupt: bool = verify(&pub_key, &msg_bytes, &sig_bytes, false);
        assert!(
            !ok_corrupt,
            "expected false for verify({}, {} (corrupted), {})",
            v.pub_key, v.msg, v.sig
        );
        i += 1;
    }
    return;
}

#[test]
fn test_ed25519_speccheck() {
    // Test cases from "Taming the many EdDSAs", exercising the Ed25519 edge cases and implementation differences.
    let vectors: [Speccheck_Vector; 12] = [
        Speccheck_Vector {
            pub_key: "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac03fa",
            msg: "8c93255d71dcab10e8f379c26200f3c7bd5f09d9bc3068d3ef4edeb4853022b6",
            sig: "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac037a0000000000000000000000000000000000000000000000000000000000000000",
            pub_key_ok: true,
            sig_ok: false,
            sig_ok_relaxed: true,
        },
        Speccheck_Vector {
            pub_key: "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac03fa",
            msg: "9bd9f44f4dcc75bd531b56b2cd280b0bb38fc1cd6d1230e14861d861de092e79",
            sig: "f7badec5b8abeaf699583992219b7b223f1df3fbbea919844e3f7c554a43dd43a5bb704786be79fc476f91d3f3f89b03984d8068dcf1bb7dfc6637b45450ac04",
            pub_key_ok: true,
            sig_ok: false,
            sig_ok_relaxed: true,
        },
        Speccheck_Vector {
            pub_key: "f7badec5b8abeaf699583992219b7b223f1df3fbbea919844e3f7c554a43dd43",
            msg: "aebf3f2601a0c8c5d39cc7d8911642f740b78168218da8471772b35f9d35b9ab",
            sig: "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac03fa8c4bd45aecaca5b24fb97bc10ac27ac8751a7dfe1baff8b953ec9f5833ca260e",
            pub_key_ok: true,
            sig_ok: true,
            sig_ok_relaxed: true,
        },
        Speccheck_Vector {
            pub_key: "cdb267ce40c5cd45306fa5d2f29731459387dbf9eb933b7bd5aed9a765b88d4d",
            msg: "9bd9f44f4dcc75bd531b56b2cd280b0bb38fc1cd6d1230e14861d861de092e79",
            sig: "9046a64750444938de19f227bb80485e92b83fdb4b6506c160484c016cc1852f87909e14428a7a1d62e9f22f3d3ad7802db02eb2e688b6c52fcd6648a98bd009",
            pub_key_ok: true,
            sig_ok: true,
            sig_ok_relaxed: true,
        },
        Speccheck_Vector {
            pub_key: "cdb267ce40c5cd45306fa5d2f29731459387dbf9eb933b7bd5aed9a765b88d4d",
            msg: "e47d62c63f830dc7a6851a0b1f33ae4bb2f507fb6cffec4011eaccd55b53f56c",
            sig: "160a1cb0dc9c0258cd0a7d23e94d8fa878bcb1925f2c64246b2dee1796bed5125ec6bc982a269b723e0668e540911a9a6a58921d6925e434ab10aa7940551a09",
            pub_key_ok: true,
            sig_ok: true,
            sig_ok_relaxed: true,
        },
        Speccheck_Vector {
            pub_key: "cdb267ce40c5cd45306fa5d2f29731459387dbf9eb933b7bd5aed9a765b88d4d",
            msg: "e47d62c63f830dc7a6851a0b1f33ae4bb2f507fb6cffec4011eaccd55b53f56c",
            sig: "21122a84e0b5fca4052f5b1235c80a537878b38f3142356b2c2384ebad4668b7e40bc836dac0f71076f9abe3a53f9c03c1ceeeddb658d0030494ace586687405",
            pub_key_ok: true,
            sig_ok: true,
            sig_ok_relaxed: true,
        },
        Speccheck_Vector {
            pub_key: "442aad9f089ad9e14647b1ef9099a1ff4798d78589e66f28eca69c11f582a623",
            msg: "85e241a07d148b41e47d62c63f830dc7a6851a0b1f33ae4bb2f507fb6cffec40",
            sig: "e96f66be976d82e60150baecff9906684aebb1ef181f67a7189ac78ea23b6c0e547f7690a0e2ddcd04d87dbc3490dc19b3b3052f7ff0538cb68afb369ba3a514",
            pub_key_ok: true,
            sig_ok: false,
            sig_ok_relaxed: false,
        },
        Speccheck_Vector {
            pub_key: "442aad9f089ad9e14647b1ef9099a1ff4798d78589e66f28eca69c11f582a623",
            msg: "85e241a07d148b41e47d62c63f830dc7a6851a0b1f33ae4bb2f507fb6cffec40",
            sig: "8ce5b96c8f26d0ab6c47958c9e68b937104cd36e13c33566acd2fe8d38aa19427e71f98a473474f2f13f06f97c20d58cc3f54b8bd0d272f42b695dd7e89a8c22",
            pub_key_ok: true,
            sig_ok: false,
            sig_ok_relaxed: false,
        },
        Speccheck_Vector {
            pub_key: "f7badec5b8abeaf699583992219b7b223f1df3fbbea919844e3f7c554a43dd43",
            msg: "9bedc267423725d473888631ebf45988bad3db83851ee85c85e241a07d148b41",
            sig: "ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff03be9678ac102edcd92b0210bb34d7428d12ffc5df5f37e359941266a4e35f0f",
            pub_key_ok: true,
            sig_ok: false,
            sig_ok_relaxed: false,
        },
        Speccheck_Vector {
            pub_key: "f7badec5b8abeaf699583992219b7b223f1df3fbbea919844e3f7c554a43dd43",
            msg: "9bedc267423725d473888631ebf45988bad3db83851ee85c85e241a07d148b41",
            sig: "ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffca8c5b64cd208982aa38d4936621a4775aa233aa0505711d8fdcfdaa943d4908",
            pub_key_ok: true,
            sig_ok: false,
            sig_ok_relaxed: false,
        },
        Speccheck_Vector {
            pub_key: "ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            msg: "e96b7021eb39c1a163b6da4e3093dcd3f21387da4cc4572be588fafae23c155b",
            sig: "a9d55260f765261eb9b84e106f665e00b867287a761990d7135963ee0a7d59dca5bb704786be79fc476f91d3f3f89b03984d8068dcf1bb7dfc6637b45450ac04",
            pub_key_ok: false,
            sig_ok: false,
            sig_ok_relaxed: false,
        },
        Speccheck_Vector {
            pub_key: "ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            msg: "39a591f5321bbe07fd5a23dc2f39d025d74526615746727ceefd6e82ae65c06f",
            sig: "a9d55260f765261eb9b84e106f665e00b867287a761990d7135963ee0a7d59dca5bb704786be79fc476f91d3f3f89b03984d8068dcf1bb7dfc6637b45450ac04",
            pub_key_ok: false,
            sig_ok: false,
            sig_ok_relaxed: false,
        },
    ];

    let mut i: usize = 0;
    while i < vectors.len() {
        let v = &vectors[i];
        let pub_bytes: Vec<u8> = hex_decode(v.pub_key);
        let msg_bytes: Vec<u8> = hex_decode(v.msg);
        let sig_bytes: Vec<u8> = hex_decode(v.sig);

        let mut pub_key: Public_Key = Public_Key::default();
        let ok: bool = public_key_set_bytes(&mut pub_key, &pub_bytes);
        assert!(
            ok == v.pub_key_ok,
            "speccheck/{}: expected {} to be a (in)valid public key, got {}",
            i,
            v.pub_key,
            ok
        );

        // If A is rejected for being non-canonical, skip signature check.
        if !v.pub_key_ok {
            i += 1;
            continue;
        }

        let ok_sig: bool = verify(&pub_key, &msg_bytes, &sig_bytes, false);
        assert!(
            ok_sig == v.sig_ok,
            "speccheck/{}: expected {} for verify({}, {}, {})",
            i,
            v.sig_ok,
            v.pub_key,
            v.msg,
            v.sig
        );

        // If the signature is accepted, skip the relaxed signature check.
        if v.sig_ok {
            i += 1;
            continue;
        }

        let ok_relaxed: bool = verify(&pub_key, &msg_bytes, &sig_bytes, true);
        assert!(
            ok_relaxed == v.sig_ok_relaxed,
            "speccheck/{}: expected {} for verify({}, {}, {}, true)",
            i,
            v.sig_ok_relaxed,
            v.pub_key,
            v.msg,
            v.sig
        );
        i += 1;
    }
    return;
}
