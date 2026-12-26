use crate::rng::HAS_RAND_BYTES;
use crate::*;

struct Ecdsa_Vector {
    curve: Curve,
    hash: Algorithm,
    priv_key: &'static str,
    pub_key: &'static str,
    msg: &'static str,
    sig_raw: &'static str,
}

const TEST_VECTORS: [Ecdsa_Vector; 11] = [
    Ecdsa_Vector { curve: Curve::SECP256R1, hash: Algorithm::SHA256, priv_key: "c9afa9d845ba75166b5c215767b1d6934e50c3db36e89b127b8a622b120f6721", pub_key: "0460fed4ba255a9d31c961eb74c6356d68c049b8923b61fa6ce669622e60f29fb67903fe1008b8bc99a41ae9e95628bc64f2f1b20c2d7e9f5177a3c294d4462299", msg: "sample", sig_raw: "efd48b2aacb6a8fd1140dd9cd45e81d69d2c877b56aaf991c34d0ea84eaf3716f7cb1c942d657c41d436c7a1b6e29f65f3e900dbb9aff4064dc4ab2f843acda8" },
    Ecdsa_Vector { curve: Curve::SECP256R1, hash: Algorithm::SHA384, priv_key: "c9afa9d845ba75166b5c215767b1d6934e50c3db36e89b127b8a622b120f6721", pub_key: "0460fed4ba255a9d31c961eb74c6356d68c049b8923b61fa6ce669622e60f29fb67903fe1008b8bc99a41ae9e95628bc64f2f1b20c2d7e9f5177a3c294d4462299", msg: "sample", sig_raw: "0eafea039b20e9b42309fb1d89e213057cbf973dc0cfc8f129edddc800ef77194861f0491e6998b9455193e34e7b0d284ddd7149a74b95b9261f13abde940954" },
    Ecdsa_Vector { curve: Curve::SECP256R1, hash: Algorithm::SHA512, priv_key: "c9afa9d845ba75166b5c215767b1d6934e50c3db36e89b127b8a622b120f6721", pub_key: "0460fed4ba255a9d31c961eb74c6356d68c049b8923b61fa6ce669622e60f29fb67903fe1008b8bc99a41ae9e95628bc64f2f1b20c2d7e9f5177a3c294d4462299", msg: "sample", sig_raw: "8496a60b5e9b47c825488827e0495b0e3fa109ec4568fd3f8d1097678eb97f002362ab1adbe2b8adf9cb9edab740ea6049c028114f2460f96554f61fae3302fe" },
    Ecdsa_Vector { curve: Curve::SECP256R1, hash: Algorithm::SHA256, priv_key: "c9afa9d845ba75166b5c215767b1d6934e50c3db36e89b127b8a622b120f6721", pub_key: "0460fed4ba255a9d31c961eb74c6356d68c049b8923b61fa6ce669622e60f29fb67903fe1008b8bc99a41ae9e95628bc64f2f1b20c2d7e9f5177a3c294d4462299", msg: "test", sig_raw: "f1abb023518351cd71d881567b1ea663ed3efcf6c5132b354f28d3b0b7d38367019f4113742a2b14bd25926b49c649155f267e60d3814b4c0cc84250e46f0083" },
    Ecdsa_Vector { curve: Curve::SECP256R1, hash: Algorithm::SHA384, priv_key: "c9afa9d845ba75166b5c215767b1d6934e50c3db36e89b127b8a622b120f6721", pub_key: "0460fed4ba255a9d31c961eb74c6356d68c049b8923b61fa6ce669622e60f29fb67903fe1008b8bc99a41ae9e95628bc64f2f1b20c2d7e9f5177a3c294d4462299", msg: "test", sig_raw: "83910e8b48bb0c74244ebdf7f07a1c5413d61472bd941ef3920e623fbccebeb68ddbec54cf8cd5874883841d712142a56a8d0f218f5003cb0296b6b509619f2c" },
    Ecdsa_Vector { curve: Curve::SECP256R1, hash: Algorithm::SHA512, priv_key: "c9afa9d845ba75166b5c215767b1d6934e50c3db36e89b127b8a622b120f6721", pub_key: "0460fed4ba255a9d31c961eb74c6356d68c049b8923b61fa6ce669622e60f29fb67903fe1008b8bc99a41ae9e95628bc64f2f1b20c2d7e9f5177a3c294d4462299", msg: "test", sig_raw: "461d93f31b6540894788fd206c07cfa0cc35f46fa3c91816fff1040ad1581a0439af9f15de0db8d97e72719c74820d304ce5226e32dedae67519e840d1194e55" },
    Ecdsa_Vector { curve: Curve::SECP384R1, hash: Algorithm::SHA384, priv_key: "6b9d3dad2e1b8c1c05b19875b6659f4de23c3b667bf297ba9aa47740787137d896d5724e4c70a825f872c9ea60d2edf5", pub_key: "04ec3a4e415b4e19a4568618029f427fa5da9a8bc4ae92e02e06aae5286b300c64def8f0ea9055866064a254515480bc138015d9b72d7d57244ea8ef9ac0c621896708a59367f9dfb9f54ca84b3f1c9db1288b231c3ae0d4fe7344fd2533264720", msg: "sample", sig_raw: "94edbb92a5ecb8aad4736e56c691916b3f88140666ce9fa73d64c4ea95ad133c81a648152e44acf96e36dd1e80fabe4699ef4aeb15f178cea1fe40db2603138f130e740a19624526203b6351d0a3a94fa329c145786e679e7b82c71a38628ac8" },
    Ecdsa_Vector { curve: Curve::SECP384R1, hash: Algorithm::SHA512, priv_key: "6b9d3dad2e1b8c1c05b19875b6659f4de23c3b667bf297ba9aa47740787137d896d5724e4c70a825f872c9ea60d2edf5", pub_key: "04ec3a4e415b4e19a4568618029f427fa5da9a8bc4ae92e02e06aae5286b300c64def8f0ea9055866064a254515480bc138015d9b72d7d57244ea8ef9ac0c621896708a59367f9dfb9f54ca84b3f1c9db1288b231c3ae0d4fe7344fd2533264720", msg: "sample", sig_raw: "ed0959d5880ab2d869ae7f6c2915c6d60f96507f9cb3e047c0046861da4a799cfe30f35cc900056d7c99cd7882433709512c8cceee3890a84058ce1e22dbc2198f42323ce8aca9135329f03c068e5112dc7cc3ef3446defceb01a45c2667fdd5" },
    Ecdsa_Vector { curve: Curve::SECP384R1, hash: Algorithm::SHA384, priv_key: "6b9d3dad2e1b8c1c05b19875b6659f4de23c3b667bf297ba9aa47740787137d896d5724e4c70a825f872c9ea60d2edf5", pub_key: "04ec3a4e415b4e19a4568618029f427fa5da9a8bc4ae92e02e06aae5286b300c64def8f0ea9055866064a254515480bc138015d9b72d7d57244ea8ef9ac0c621896708a59367f9dfb9f54ca84b3f1c9db1288b231c3ae0d4fe7344fd2533264720", msg: "test", sig_raw: "8203b63d3c853e8d77227fb377bcf7b7b772e97892a80f36ab775d509d7a5feb0542a7f0812998da8f1dd3ca3cf023dbddd0760448d42d8a43af45af836fce4de8be06b485e9b61b827c2f13173923e06a739f040649a667bf3b828246baa5a5" },
    Ecdsa_Vector { curve: Curve::SECP384R1, hash: Algorithm::SHA512, priv_key: "6b9d3dad2e1b8c1c05b19875b6659f4de23c3b667bf297ba9aa47740787137d896d5724e4c70a825f872c9ea60d2edf5", pub_key: "04ec3a4e415b4e19a4568618029f427fa5da9a8bc4ae92e02e06aae5286b300c64def8f0ea9055866064a254515480bc138015d9b72d7d57244ea8ef9ac0c621896708a59367f9dfb9f54ca84b3f1c9db1288b231c3ae0d4fe7344fd2533264720", msg: "test", sig_raw: "a0d5d090c9980faf3c2ce57b7ae951d31977dd11c775d314af55f76c676447d06fb6495cd21b4b6e340fc236584fb277976984e59b4c77b0e8e4460dca3d9f20e07b9bb1f63beefaf576f6b2e8b224634a2092cd3792e0159ad9cee37659c736" },
    Ecdsa_Vector { curve: Curve::SECP256R1, hash: Algorithm::SHA256, priv_key: "c9afa9d845ba75166b5c215767b1d6934e50c3db36e89b127b8a622b120f6721", pub_key: "0460fed4ba255a9d31c961eb74c6356d68c049b8923b61fa6ce669622e60f29fb67903fe1008b8bc99a41ae9e95628bc64f2f1b20c2d7e9f5177a3c294d4462299", msg: "wv[vnX", sig_raw: "efd9073b652e76da1b5a019c0e4a2e3fa529b035a6abb91ef67f0ed7a1f212343db4706c9d9f4a4fe13bb5e08ef0fab53a57dbab2061c83a35fa411c68d2ba33" },
];

fn hex_val(c: u8) -> u8 {
    if c.is_ascii_digit() {
        return c - b'0';
    }
    if (b'a'..=b'f').contains(&c) {
        return c - b'a' + 10;
    }
    panic!("invalid hex digit");
}

fn hex_decode(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let n = b.len() / 2;
    let mut out = Vec::with_capacity(n);
    let mut i = 0usize;
    while i < n {
        out.push((hex_val(b[2 * i]) << 4) | hex_val(b[2 * i + 1]));
        i += 1;
    }
    return out;
}

fn hex_encode(bytes: &[u8]) -> String {
    let table = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    let mut i = 0usize;
    while i < bytes.len() {
        out.push(table[(bytes[i] >> 4) as usize] as char);
        out.push(table[(bytes[i] & 0x0f) as usize] as char);
        i += 1;
    }
    return out;
}

#[test]
fn test_ecdsa() {
    let mut idx = 0usize;
    while idx < TEST_VECTORS.len() {
        let v = &TEST_VECTORS[idx];
        let priv_bytes = hex_decode(v.priv_key);
        let pub_bytes = hex_decode(v.pub_key);
        let mut msg_bytes = v.msg.as_bytes().to_vec();
        let sig_bytes = hex_decode(v.sig_raw);

        let mut priv_key = Private_Key::default();
        let ok = private_key_set_bytes(&mut priv_key, v.curve, &priv_bytes);
        assert!(ok, "Expected {} to be a valid private key", v.priv_key);

        let mut priv_key_bytes = vec![0u8; PRIVATE_KEY_SIZES[v.curve as usize]];
        private_key_bytes(&priv_key, &mut priv_key_bytes);
        assert!(hex_encode(&priv_key_bytes) == v.priv_key);

        let mut pub_key = Public_Key::default();
        let ok = public_key_set_bytes(&mut pub_key, v.curve, &pub_bytes);
        assert!(ok, "Expected {} to be a valid public key", v.pub_key);

        let mut pub_key_bytes = vec![0u8; PUBLIC_KEY_SIZES[v.curve as usize]];
        public_key_bytes(&pub_key, &mut pub_key_bytes);
        assert!(hex_encode(&pub_key_bytes) == v.pub_key);

        let mut priv_pub_key = Public_Key::default();
        public_key_set_priv(&mut priv_pub_key, &priv_key);
        assert!(public_key_equal(&pub_key, &priv_pub_key));

        let ok = verify_raw(&pub_key, v.hash, &msg_bytes, &sig_bytes);
        assert!(ok, "verify failed for vector {}", idx);

        let mut sig = vec![0u8; RAW_SIGNATURE_SIZES[v.curve as usize]];
        let ok = sign_raw(&priv_key, v.hash, &msg_bytes, &mut sig, true);
        let x = hex_encode(&sig);
        assert!(
            ok && x == v.sig_raw,
            "sign mismatch: got {} want {}",
            x,
            v.sig_raw
        );

        if HAS_RAND_BYTES {
            let ok = sign_raw(&priv_key, v.hash, &msg_bytes, &mut sig, false);
            let y = hex_encode(&sig);
            assert!(
                ok && y != v.sig_raw,
                "hedged sign returned deterministic result"
            );
        }

        msg_bytes[0] ^= 0x69;
        let ok = verify_raw(&pub_key, v.hash, &msg_bytes, &sig_bytes);
        assert!(!ok, "corrupted message verified");
        idx += 1;
    }

    if !HAS_RAND_BYTES {
        return;
    }
    let msg = b"Feed the Fire. Let the Last Cinders Burn.";
    let mut iteration = 0usize;
    while iteration < 1000 {
        let mut priv_key = Private_Key::default();
        let ok = private_key_generate(&mut priv_key, Curve::SECP256R1);
        assert!(ok, "Failed to generate private key");

        let (sig, ok) = sign_asn1(&priv_key, Algorithm::SHA256, msg, false);
        assert!(ok && !sig.is_empty(), "sign_asn1 failed");

        let mut pub_key = Public_Key::default();
        public_key_set_priv(&mut pub_key, &priv_key);
        let ok = verify_asn1(&pub_key, Algorithm::SHA256, msg, &sig);
        assert!(ok, "verify_asn1 failed");
        iteration += 1;
    }
    return;
}

#[test]
fn test_ecdsa_sign_asn1() {
    let msg = b"sign me";
    let curves = [Curve::SECP256R1, Curve::SECP384R1];
    let mut ci = 0usize;
    while ci < curves.len() {
        let curve = curves[ci];
        let mut key_bytes = [0u8; 48];
        let mut i = 0usize;
        while i < key_bytes.len() {
            key_bytes[i] = (i + 1) as u8;
            i += 1;
        }
        let mut priv_key = Private_Key::default();
        let len = PRIVATE_KEY_SIZES[curve as usize];
        let ok = private_key_set_bytes(&mut priv_key, curve, &key_bytes[..len]);
        assert!(ok, "private_key_set_bytes failed");
        let deterministic = !HAS_RAND_BYTES;
        let (sig, ok) = sign_asn1(&priv_key, Algorithm::SHA256, msg, deterministic);
        assert!(ok && !sig.is_empty(), "sign_asn1 failed");
        let mut pub_key = Public_Key::default();
        public_key_set_priv(&mut pub_key, &priv_key);
        assert!(verify_asn1(&pub_key, Algorithm::SHA256, msg, &sig));
        private_key_clear(&mut priv_key);
        ci += 1;
    }
    return;
}

#[test]
fn test_ecdsa_invalid_inputs() {
    // Key decoding rejects wrong lengths, zero scalars and bad public prefixes.
    let mut key = Private_Key::default();
    assert!(!private_key_set_bytes(
        &mut key,
        Curve::SECP256R1,
        &[0u8; 31]
    ));
    assert!(!private_key_set_bytes(
        &mut key,
        Curve::SECP256R1,
        &[0u8; 32]
    ));
    let mut pub_key = Public_Key::default();
    assert!(!public_key_set_bytes(
        &mut pub_key,
        Curve::SECP256R1,
        &[0u8; 65]
    ));
    let mut bad_pref = [0u8; 65];
    bad_pref[0] = 0x02;
    assert!(!public_key_set_bytes(
        &mut pub_key,
        Curve::SECP256R1,
        &bad_pref
    ));

    // A valid key rejects truncated/malformed signatures and non-canonical public keys.
    let mut key_bytes = [0u8; 48];
    let mut i = 0usize;
    while i < 48 {
        key_bytes[i] = (i + 1) as u8;
        i += 1;
    }
    assert!(private_key_set_bytes(
        &mut key,
        Curve::SECP256R1,
        &key_bytes[..32]
    ));
    let mut pub_key = Public_Key::default();
    public_key_set_priv(&mut pub_key, &key);
    let msg = b"test";
    assert!(!verify_raw(&pub_key, Algorithm::SHA256, msg, &[0u8; 63]));
    assert!(!verify_asn1(
        &pub_key,
        Algorithm::SHA256,
        msg,
        &[0x30, 0x00]
    ));
    return;
}
