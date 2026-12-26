use crate::weierstrass as wec;
use crate::*;

struct Ecdh_Vector {
    curve: Curve,
    scalar: &'static str,
    point: &'static str,
    product: &'static str,
}

struct Basemult_Vector {
    curve: Curve,
    scalar: &'static str,
    point: &'static str,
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
fn test_ecdh() {
    let test_vectors: [Ecdh_Vector; 8] = [
                // X25519 test vectors from RFC 7748.
        Ecdh_Vector {
            curve: Curve::X25519,
            scalar: "a546e36bf0527c9d3b16154b82465edd62144c0ac1fc5a18506a2244ba449ac4",
            point: "e6db6867583030db3594c1a424b15f7c726624ec26b3353b10a903a6d0ab1c4c",
            product: "c3da55379de9c6908e94ea4df28d084f32eccf03491c71f754b4075577a28552",
        },
        Ecdh_Vector {
            curve: Curve::X25519,
            scalar: "4b66e9d4d1b4673c5ad22691957d6af5c11b6421e0ea01d42ca4169e7918ba0d",
            point: "e5210f12786811d3f4b7959d0538ae2c31dbe7106fc03c3efc4cd549c715a493",
            product: "95cbde9476e8907d7aade45cb4b873f88b595a68799fa152e6f8f7647aac7957",
        },
                // X448 test vectors from RFC 7748.
        Ecdh_Vector {
            curve: Curve::X448,
            scalar: "3d262fddf9ec8e88495266fea19a34d28882acef045104d0d1aae121700a779c984c24f8cdd78fbff44943eba368f54b29259a4f1c600ad3",
            point: "06fce640fa3487bfda5f6cf2d5263f8aad88334cbd07437f020f08f9814dc031ddbdc38c19c6da2583fa5429db94ada18aa7a7fb4ef8a086",
            product: "ce3e4ff95a60dc6697da1db1d85e6afbdf79b50a2412d7546d5f239fe14fbaadeb445fc66a01b0779d98223961111e21766282f73dd96b6f",
        },
        Ecdh_Vector {
            curve: Curve::X448,
            scalar: "203d494428b8399352665ddca42f9de8fef600908e0d461cb021f8c538345dd77c3e4806e25f46d3315c44e0a5b4371282dd2c8d5be3095f",
            point: "0fbcc2f993cd56d3305b0b7d9e55d4c1a8fb5dbb52f8e9a1e9b6201b165d015894e56c4d3570bee52fe205e28a78b91cdfbde71ce8d157db",
            product: "884a02576239ff7a2f2f63b2db6a9ff37047ac13568e1e30fe63c4a7ad1b3ee3a5700df34321d62077e63633c575c1c954514e99da7c179d",
        },
                // secp256r1 test vectors (subset) from NIST CAVP.
        Ecdh_Vector {
            curve: Curve::SECP256R1,
            scalar: "7d7dc5f71eb29ddaf80d6214632eeae03d9058af1fb6d22ed80badb62bc1a534",
            point: "04700c48f77f56584c5cc632ca65640db91b6bacce3a4df6b42ce7cc838833d287db71e509e3fd9b060ddb20ba5c51dcc5948d46fbf640dfe0441782cab85fa4ac",
            product: "46fc62106420ff012e54a434fbdd2d25ccc5852060561e68040dd7778997bd7b",
        },
        Ecdh_Vector {
            curve: Curve::SECP256R1,
            scalar: "38f65d6dce47676044d58ce5139582d568f64bb16098d179dbab07741dd5caf5",
            point: "04809f04289c64348c01515eb03d5ce7ac1a8cb9498f5caa50197e58d43a86a7aeb29d84e811197f25eba8f5194092cb6ff440e26d4421011372461f579271cda3",
            product: "057d636096cb80b67a8c038c890e887d1adfa4195e9b3ce241c8a778c59cda67",
        },
                // secp384r1 test vectors (subset) from NIST CAVP.
        Ecdh_Vector {
            curve: Curve::SECP384R1,
            scalar: "3cc3122a68f0d95027ad38c067916ba0eb8c38894d22e1b15618b6818a661774ad463b205da88cf699ab4d43c9cf98a1",
            point: "04a7c76b970c3b5fe8b05d2838ae04ab47697b9eaf52e764592efda27fe7513272734466b400091adbf2d68c58e0c50066ac68f19f2e1cb879aed43a9969b91a0839c4c38a49749b661efedf243451915ed0905a32b060992b468c64766fc8437a",
            product: "5f9d29dc5e31a163060356213669c8ce132e22f57c9a04f40ba7fcead493b457e5621e766c40a2e3d4d6a04b25e533f1",
        },
        Ecdh_Vector {
            curve: Curve::SECP384R1,
            scalar: "92860c21bde06165f8e900c687f8ef0a05d14f290b3f07d8b3a8cc6404366e5d5119cd6d03fb12dc58e89f13df9cd783",
            point: "0430f43fcf2b6b00de53f624f1543090681839717d53c7c955d1d69efaf0349b7363acb447240101cbb3af6641ce4b88e025e46c0c54f0162a77efcc27b6ea792002ae2ba82714299c860857a68153ab62e525ec0530d81b5aa15897981e858757",
            product: "a23742a2c267d7425fda94b93f93bbcc24791ac51cd8fd501a238d40812f4cbfc59aac9520d758cf789c76300c69d2ff",
        },
    ];

    let mut i: usize = 0;
    while i < test_vectors.len() {
        let v = &test_vectors[i];
        let raw_scalar: Vec<u8> = hex_decode(v.scalar);
        let raw_point: Vec<u8> = hex_decode(v.point);

        let mut pub_key: Public_Key = Public_Key::default();
        let mut priv_key: Private_Key = Private_Key::default();

        let ok_priv: bool = private_key_set_bytes(&mut priv_key, v.curve, &raw_scalar);
        assert!(
            ok_priv,
            "failed to deserialize private key: curve {}, scalar {}",
            CURVE_NAMES[v.curve as usize], v.scalar
        );

        let ok_pub: bool = public_key_set_bytes(&mut pub_key, v.curve, &raw_point);
        assert!(
            ok_pub,
            "failed to deserialize public key: curve {}, point {}",
            CURVE_NAMES[v.curve as usize], v.point
        );

        let secret_len: usize = shared_secret_size(&pub_key);
        let mut shared_secret: Vec<u8> = Vec::with_capacity(secret_len);
        let mut k: usize = 0;
        while k < secret_len {
            shared_secret.push(0);
            k += 1;
        }
        let ok_ecdh: bool = ecdh(&priv_key, &pub_key, &mut shared_secret);
        assert!(
            ok_ecdh,
            "ecdh failed for curve {} vector {}",
            CURVE_NAMES[v.curve as usize], i
        );

        let ss_str: String = hex_encode(&shared_secret);
        assert!(
            ss_str == v.product,
            "Expected {} for {} {} * {}, but got {} instead",
            v.product,
            CURVE_NAMES[v.curve as usize],
            v.scalar,
            v.point,
            ss_str
        );
        i += 1;
    }
    return;
}

#[test]
fn test_ecdh_scalar_basemult() {
    let test_vectors: [Basemult_Vector; 6] = [
                // X25519 from RFC 7748 6.1.
        Basemult_Vector {
            curve: Curve::X25519,
            scalar: "77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a",
            point: "8520f0098930a754748b7ddcb43ef75a0dbf3a0d26381af4eba4a98eaa9b4e6a",
        },
        Basemult_Vector {
            curve: Curve::X25519,
            scalar: "5dab087e624a8a4b79e17f8b83800ee66f3bb1292618b6fd1c2f8b27ff88e0eb",
            point: "de9edb7d7b7dc1b4d35b61c2ece435373f8343c85b78674dadfc7e146f882b4f",
        },
                // X448 from RFC 7748 6.2.
        Basemult_Vector {
            curve: Curve::X448,
            scalar: "9a8f4925d1519f5775cf46b04b5800d4ee9ee8bae8bc5565d498c28dd9c9baf574a9419744897391006382a6f127ab1d9ac2d8c0a598726b",
            point: "9b08f7cc31b7e3e67d22d5aea121074a273bd2b83de09c63faa73d2c22c5d9bbc836647241d953d40c5b12da88120d53177f80e532c41fa0",
        },
        Basemult_Vector {
            curve: Curve::X448,
            scalar: "1c306a7ac2a0e2e0990b294470cba339e6453772b075811d8fad0d1d6927c120bb5ee8972b0d3e21374c9c921b09d1b0366f10b65173992d",
            point: "3eb7a829b0cd20f5bcfc0b599b6feccf6da4627107bdb0d4f345b43027d8b972fc3e34fb4232a13ca706dcb57aec3dae07bdc1c67bf33609",
        },
                // secp256r1 test vectors (subset) from NIST CAVP.
        Basemult_Vector {
            curve: Curve::SECP256R1,
            scalar: "7d7dc5f71eb29ddaf80d6214632eeae03d9058af1fb6d22ed80badb62bc1a534",
            point: "04ead218590119e8876b29146ff89ca61770c4edbbf97d38ce385ed281d8a6b23028af61281fd35e2fa7002523acc85a429cb06ee6648325389f59edfce1405141",
        },
        Basemult_Vector {
            curve: Curve::SECP256R1,
            scalar: "38f65d6dce47676044d58ce5139582d568f64bb16098d179dbab07741dd5caf5",
            point: "04119f2f047902782ab0c9e27a54aff5eb9b964829ca99c06b02ddba95b0a3f6d08f52b726664cac366fc98ac7a012b2682cbd962e5acb544671d41b9445704d1d",
        },
    ];

    let mut i: usize = 0;
    while i < test_vectors.len() {
        let v = &test_vectors[i];
        let raw_scalar: Vec<u8> = hex_decode(v.scalar);

        let mut priv_key: Private_Key = Private_Key::default();
        let mut pub_key: Public_Key = Public_Key::default();

        let ok: bool = private_key_set_bytes(&mut priv_key, v.curve, &raw_scalar);
        assert!(
            ok,
            "failed to deserialize private key: curve {}, scalar {}",
            CURVE_NAMES[v.curve as usize], v.scalar
        );

        public_key_set_priv(&mut pub_key, &priv_key);
        let size: usize = key_size(&pub_key);
        let mut b: Vec<u8> = Vec::with_capacity(size);
        let mut k: usize = 0;
        while k < size {
            b.push(0);
            k += 1;
        }
        public_key_bytes(&pub_key, &mut b);

        let pub_str: String = hex_encode(&b);
        assert!(
            pub_str == v.point,
            "Expected {} for {} {} * G, but got {} instead",
            v.point,
            CURVE_NAMES[v.curve as usize],
            v.scalar,
            pub_str
        );
        i += 1;
    }
    return;
}

#[test]
fn test_ecdh_rejects_zero_shared_secret() {
    // X25519: an all-zero u-coordinate yields an all-zero shared secret, which ECDH must reject.
    let scalar_x25519: Vec<u8> =
        hex_decode("77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a");
    let zero_x25519: [u8; 32] = [0u8; 32];
    let mut priv_key: Private_Key = Private_Key::default();
    let mut pub_key: Public_Key = Public_Key::default();
    assert!(private_key_set_bytes(
        &mut priv_key,
        Curve::X25519,
        &scalar_x25519
    ));
    assert!(public_key_set_bytes(
        &mut pub_key,
        Curve::X25519,
        &zero_x25519
    ));
    let mut shared: [u8; 32] = [0u8; 32];
    assert!(!ecdh(&priv_key, &pub_key, &mut shared));

    // X448: same check with an all-zero u-coordinate.
    let scalar_x448: Vec<u8> = hex_decode(
        "9a8f4925d1519f5775cf46b04b5800d4ee9ee8bae8bc5565d498c28dd9c9baf574a9419744897391006382a6f127ab1d9ac2d8c0a598726b",
    );
    let zero_x448: [u8; 56] = [0u8; 56];
    let mut priv_key448: Private_Key = Private_Key::default();
    let mut pub_key448: Public_Key = Public_Key::default();
    assert!(private_key_set_bytes(
        &mut priv_key448,
        Curve::X448,
        &scalar_x448
    ));
    assert!(public_key_set_bytes(
        &mut pub_key448,
        Curve::X448,
        &zero_x448
    ));
    let mut shared448: [u8; 56] = [0u8; 56];
    assert!(!ecdh(&priv_key448, &pub_key448, &mut shared448));
    return;
}

#[test]
fn test_ecdh_rejects_invalid_public_keys() {
    let mut pub_key: Public_Key = Public_Key::default();

    // Compressed P-256 point (wrong length for ecdh's uncompressed API).
    let compressed: Vec<u8> =
        hex_decode("036b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c296");
    assert!(!public_key_set_bytes(
        &mut pub_key,
        Curve::SECP256R1,
        &compressed
    ));

    // Identity encoding 0x00 for P-256 and P-384 is rejected by ecdh.
    let identity: [u8; 1] = [0x00];
    assert!(!public_key_set_bytes(
        &mut pub_key,
        Curve::SECP256R1,
        &identity
    ));
    assert!(!public_key_set_bytes(
        &mut pub_key,
        Curve::SECP384R1,
        &identity
    ));

    // Correct length but wrong prefix.
    let mut bad_prefix: [u8; 65] = [0u8; 65];
    bad_prefix[0] = 0x02;
    assert!(!public_key_set_bytes(
        &mut pub_key,
        Curve::SECP256R1,
        &bad_prefix
    ));

    // Private scalar zero and scalar >= order are rejected for NIST curves.
    let zero_scalar: [u8; 32] = [0u8; 32];
    let mut priv_key: Private_Key = Private_Key::default();
    assert!(!private_key_set_bytes(
        &mut priv_key,
        Curve::SECP256R1,
        &zero_scalar
    ));
    let order_scalar: Vec<u8> =
        hex_decode("ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632551");
    assert!(!private_key_set_bytes(
        &mut priv_key,
        Curve::SECP256R1,
        &order_scalar
    ));
    return;
}

struct Scalar_Reduce_Vector {
    raw: &'static str,
    reduced: &'static str,
}

struct Point_Vector {
    scalar: &'static str,
    x: &'static str,
    y: &'static str,
}

fn hex32(bytes: &[u8]) -> String {
    return hex_encode(bytes);
}

#[test]
fn test_weierstrass_field_constants() {
    let p256_a: &str = "ffffffff00000001000000000000000000000000fffffffffffffffffffffffc";
    let p256_b: &str = "5ac635d8aa3a93e7b3ebbd55769886bc651d06b0cc53b0f63bce3c3e27d2604b";
    let p256_gx: &str = "6b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c296";
    let p256_gy: &str = "4fe342e2fe1a7f9b8ee7eb4a7c0f9e162bce33576b315ececbb6406837bf51f5";
    let p384_a: &str = "fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffeffffffff0000000000000000fffffffc";
    let p384_b: &str = "b3312fa7e23ee7e4988e056be3f82d19181d9c6efe8141120314088f5013875ac656398d8a2ed19d2a85c8edd3ec2aef";
    let p384_gx: &str = "aa87ca22be8b05378eb1c71ef320ad746e1d3b628ba79b9859f741e082542a385502f25dbf55296c3a545e3872760ab7";
    let p384_gy: &str = "3617de4a96262c6f5d9e98bf9292dc29f8f41dbd289a147ce9da3113b5f0b8c00a60b1ce1d7e819d7a431d7c90ea0e5f";

    let mut b: [u8; 48] = [0u8; 48];
    let a_p256 = wec::fe_a(wec::Curve::P256r1);
    wec::fe_to_bytes(wec::Curve::P256r1, &mut b[0..32], &a_p256);
    assert!(hex32(&b[0..32]) == p256_a, "p256 a mismatch");

    let b_p256 = wec::fe_b(wec::Curve::P256r1);
    wec::fe_to_bytes(wec::Curve::P256r1, &mut b[0..32], &b_p256);
    assert!(hex32(&b[0..32]) == p256_b, "p256 b mismatch");

    let gx_p256 = wec::fe_gen_x(wec::Curve::P256r1);
    wec::fe_to_bytes(wec::Curve::P256r1, &mut b[0..32], &gx_p256);
    assert!(hex32(&b[0..32]) == p256_gx, "p256 gx mismatch");

    let gy_p256 = wec::fe_gen_y(wec::Curve::P256r1);
    wec::fe_to_bytes(wec::Curve::P256r1, &mut b[0..32], &gy_p256);
    assert!(hex32(&b[0..32]) == p256_gy, "p256 gy mismatch");

    let a_p384 = wec::fe_a(wec::Curve::P384r1);
    wec::fe_to_bytes(wec::Curve::P384r1, &mut b, &a_p384);
    assert!(hex32(&b) == p384_a, "p384 a mismatch");

    let b_p384 = wec::fe_b(wec::Curve::P384r1);
    wec::fe_to_bytes(wec::Curve::P384r1, &mut b, &b_p384);
    assert!(hex32(&b) == p384_b, "p384 b mismatch");

    let gx_p384 = wec::fe_gen_x(wec::Curve::P384r1);
    wec::fe_to_bytes(wec::Curve::P384r1, &mut b, &gx_p384);
    assert!(hex32(&b) == p384_gx, "p384 gx mismatch");

    let gy_p384 = wec::fe_gen_y(wec::Curve::P384r1);
    wec::fe_to_bytes(wec::Curve::P384r1, &mut b, &gy_p384);
    assert!(hex32(&b) == p384_gy, "p384 gy mismatch");
    return;
}

#[test]
fn test_weierstrass_scalar_reduce() {
    let p256_vectors: [Scalar_Reduce_Vector; 5] = [
        Scalar_Reduce_Vector {
            raw: "ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632551",
            reduced: "0000000000000000000000000000000000000000000000000000000000000000",
        },
        Scalar_Reduce_Vector {
            raw: "ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632552",
            reduced: "0000000000000000000000000000000000000000000000000000000000000001",
        },
        Scalar_Reduce_Vector {
            raw: "01000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
            reduced: "431905529c0166ce652e96b7ccca0a99679b73e19ad16947f01cf013fc632551",
        },
        Scalar_Reduce_Vector {
            raw: "87622f79b4b0e76001f9c99b0337b61a0bcd2b5a8e9a3937176825ad75ef0fe8742a348a251dd2682d711f76b33df3e6",
            reduced: "f66db86e28d903033d1e17d818c0eb13fe3d1ae095b4d2ecbcd1a1eccf9f2f8c",
        },
        Scalar_Reduce_Vector {
            raw: "6f85507cec3a35fdb3d4f40d23583681144561e77bc4ea88ab0ea219d5c17b7c9178f5f5a6296a2d18eddd4bdf19e61830fc85d7de23fd4fbde31c4cf6694719",
            reduced: "3217ecbee32c8b0dfcca0f10a884fe43658fbe91458f25d0f1bf2075759c5ebe",
        },
    ];
    let mut i: usize = 0;
    while i < p256_vectors.len() {
        let raw: Vec<u8> = hex_decode(p256_vectors[i].raw);
        let mut sc: wec::Scalar = [0u64; 6];
        let _ = wec::sc_from_bytes(wec::Curve::P256r1, &mut sc, &raw);
        let mut out: [u8; 32] = [0u8; 32];
        wec::sc_bytes(wec::Curve::P256r1, &mut out, &sc);
        assert!(
            hex32(&out) == p256_vectors[i].reduced,
            "p256 scalar reduce failed for vector {}",
            i
        );
        i += 1;
    }

    let p384_vectors: [Scalar_Reduce_Vector; 4] = [
        Scalar_Reduce_Vector {
            raw: "ffffffffffffffffffffffffffffffffffffffffffffffffc7634d81f4372ddf581a0db248b0a77aecec196accc52973",
            reduced: "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
        },
        Scalar_Reduce_Vector {
            raw: "ffffffffffffffffffffffffffffffffffffffffffffffffc7634d81f4372ddf581a0db248b0a77aecec196accc52974",
            reduced: "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001",
        },
        Scalar_Reduce_Vector {
            raw: "87622f79b4b0e76001f9c99b0337b61a0bcd2b5a8e9a3937176825ad75ef0fe8742a348a251dd2682d711f76b33df3e6",
            reduced: "87622f79b4b0e76001f9c99b0337b61a0bcd2b5a8e9a3937176825ad75ef0fe8742a348a251dd2682d711f76b33df3e6",
        },
        Scalar_Reduce_Vector {
            raw: "6f85507cec3a35fdb3d4f40d23583681144561e77bc4ea88ab0ea219d5c17b7c9178f5f5a6296a2d18eddd4bdf19e61830fc85d7de23fd4fbde31c4cf6694719",
            reduced: "144561e77bc4ea88c3b80eb3d044daa78b2dd5878dca766578e9c1aad3dba0d211ec862c36d2a7412917b70237c92226",
        },
    ];
    i = 0;
    while i < p384_vectors.len() {
        let raw: Vec<u8> = hex_decode(p384_vectors[i].raw);
        let mut sc: wec::Scalar = [0u64; 6];
        let _ = wec::sc_from_bytes(wec::Curve::P384r1, &mut sc, &raw);
        let mut out: [u8; 48] = [0u8; 48];
        wec::sc_bytes(wec::Curve::P384r1, &mut out, &sc);
        assert!(
            hex32(&out) == p384_vectors[i].reduced,
            "p384 scalar reduce failed for vector {}",
            i
        );
        i += 1;
    }
    return;
}

#[test]
fn test_weierstrass_p384_generator_multiples() {
    let vectors: [Point_Vector; 3] = [
        Point_Vector {
            scalar: "01",
            x: "aa87ca22be8b05378eb1c71ef320ad746e1d3b628ba79b9859f741e082542a385502f25dbf55296c3a545e3872760ab7",
            y: "3617de4a96262c6f5d9e98bf9292dc29f8f41dbd289a147ce9da3113b5f0b8c00a60b1ce1d7e819d7a431d7c90ea0e5f",
        },
        Point_Vector {
            scalar: "02",
            x: "08d999057ba3d2d969260045c55b97f089025959a6f434d651d207d19fb96e9e4fe0e86ebe0e64f85b96a9c75295df61",
            y: "8e80f1fa5b1b3cedb7bfe8dffd6dba74b275d875bc6cc43e904e505f256ab4255ffd43e94d39e22d61501e700a940e80",
        },
        Point_Vector {
            scalar: "03",
            x: "077a41d4606ffa1464793c7e5fdc7d98cb9d3910202dcd06bea4f240d3566da6b408bbae5026580d02d7e5c70500c831",
            y: "c995f7ca0b0c42837d0bbe9602a9fc998520b41c85115aa5f7684c0edc111eacc24abd6be4b5d298b65f28600a2f1df1",
        },
    ];
    let mut i: usize = 0;
    while i < vectors.len() {
        let sc_bytes: Vec<u8> = hex_decode(vectors[i].scalar);
        let mut sc: wec::Scalar = [0u64; 6];
        let _ = wec::sc_from_bytes(wec::Curve::P384r1, &mut sc, &sc_bytes);
        let mut p: wec::Point = wec::Point::default();
        wec::pt_scalar_mul_generator(wec::Curve::P384r1, &mut p, &sc, false);
        let mut xb: [u8; 48] = [0u8; 48];
        let mut yb: [u8; 48] = [0u8; 48];
        assert!(wec::pt_bytes(wec::Curve::P384r1, &mut xb, &mut yb, &p));
        assert!(
            hex32(&xb) == vectors[i].x,
            "p384 generator x mismatch for scalar {}",
            vectors[i].scalar
        );
        assert!(
            hex32(&yb) == vectors[i].y,
            "p384 generator y mismatch for scalar {}",
            vectors[i].scalar
        );
        i += 1;
    }
    return;
}

#[test]
fn test_weierstrass_extra() {
    let mut xv: u64 = 1;
    while xv <= 1024 {
        let mut xb: [u8; 32] = [0u8; 32];
        xb[30] = (xv >> 8) as u8;
        xb[31] = (xv & 0xff) as u8;
        let mut x: wec::Field_Element = [0u64; 6];
        let ok: bool = wec::fe_from_bytes(wec::Curve::P256r1, &mut x, &xb);
        assert!(ok, "fe_from_bytes failed for {}", xv);
        let yy: wec::Field_Element = wec::fe_square(wec::Curve::P256r1, &x);
        let mut root: wec::Field_Element = [0u64; 6];
        let root_ok: i32 = wec::fe_sqrt(wec::Curve::P256r1, &mut root, &yy);
        assert!(root_ok == 1, "fe_sqrt failed for x = {}", xv);
        let check: wec::Field_Element = wec::fe_square(wec::Curve::P256r1, &root);
        assert!(
            wec::fe_equal(wec::Curve::P256r1, &check, &yy) == 1,
            "root^2 != x^2 for x = {}",
            xv
        );
        xv += 1;
    }

    // SEC identity round-trip (p256).
    let mut p: wec::Point = wec::Point::default();
    let one_zero: [u8; 1] = [0x00];
    assert!(wec::pt_set_sec_bytes(wec::Curve::P256r1, &mut p, &one_zero));
    assert!(wec::pt_is_identity(wec::Curve::P256r1, &p) == 1);
    let mut out1: [u8; 1] = [0xff];
    assert!(wec::pt_sec_bytes(wec::Curve::P256r1, &mut out1, &p, true));
    assert!(out1[0] == 0x00);
    let mut out2: [u8; 1] = [0xff];
    assert!(wec::pt_sec_bytes(wec::Curve::P256r1, &mut out2, &p, false));
    assert!(out2[0] == 0x00);

    // SEC uncompressed generator round-trip (p256).
    let mut g: wec::Point = wec::Point::default();
    wec::pt_generator(wec::Curve::P256r1, &mut g);
    let mut b: [u8; 65] = [0u8; 65];
    assert!(wec::pt_sec_bytes(wec::Curve::P256r1, &mut b, &g, false));
    let expected = "046b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c2964fe342e2fe1a7f9b8ee7eb4a7c0f9e162bce33576b315ececbb6406837bf51f5";
    assert!(hex32(&b) == expected, "p256 generator sec bytes mismatch");
    let mut p2: wec::Point = wec::Point::default();
    assert!(wec::pt_set_sec_bytes(wec::Curve::P256r1, &mut p2, &b));
    assert!(wec::pt_equal(wec::Curve::P256r1, &g, &p2) == 1);

    // SEC compressed generator round-trip (p256).
    let mut cb: [u8; 33] = [0u8; 33];
    assert!(wec::pt_sec_bytes(wec::Curve::P256r1, &mut cb, &g, true));
    assert!(cb[0] == 0x03);
    let mut p3: wec::Point = wec::Point::default();
    assert!(wec::pt_set_sec_bytes(wec::Curve::P256r1, &mut p3, &cb));
    assert!(wec::pt_equal(wec::Curve::P256r1, &g, &p3) == 1);

    // Scalar inverse round-trip for p256 and p384 with scalar 7.
    let mut sc_bytes: [u8; 48] = [0u8; 48];
    sc_bytes[47] = 7;
    let mut sc: wec::Scalar = [0u64; 6];
    assert!(!wec::sc_from_bytes(
        wec::Curve::P256r1,
        &mut sc,
        &sc_bytes[16..48]
    ));
    let sc_inv: wec::Scalar = wec::sc_inv(wec::Curve::P256r1, &sc);
    let prod: wec::Scalar = wec::sc_mul(wec::Curve::P256r1, &sc, &sc_inv);
    let one_byte: [u8; 1] = [1];
    let mut one: wec::Scalar = [0u64; 6];
    wec::sc_from_bytes(wec::Curve::P256r1, &mut one, &one_byte);
    assert!(wec::sc_equal(wec::Curve::P256r1, &prod, &one) == 1);

    let mut sc384: wec::Scalar = [0u64; 6];
    assert!(!wec::sc_from_bytes(
        wec::Curve::P384r1,
        &mut sc384,
        &sc_bytes
    ));
    let sc384_inv: wec::Scalar = wec::sc_inv(wec::Curve::P384r1, &sc384);
    let prod384: wec::Scalar = wec::sc_mul(wec::Curve::P384r1, &sc384, &sc384_inv);
    let mut one384: wec::Scalar = [0u64; 6];
    wec::sc_from_bytes(wec::Curve::P384r1, &mut one384, &one_byte);
    assert!(wec::sc_equal(wec::Curve::P384r1, &prod384, &one384) == 1);
    return;
}

struct Scalar_Mul_Vector {
    scalar: &'static str,
    x: &'static str,
    y: &'static str,
}

fn decimal_to_be64(s: &str) -> [u8; 64] {
    let mut out: [u8; 64] = [0u8; 64];
    let bytes: &[u8] = s.as_bytes();
    let mut idx: usize = 0;
    while idx < bytes.len() {
        let digit: u16 = (bytes[idx] - b'0') as u16;
        let mut carry: u16 = digit;
        let mut pos: i32 = 63;
        while pos >= 0 {
            let v: u16 = (out[pos as usize] as u16) * 10u16 + carry;
            out[pos as usize] = (v & 0xff) as u8;
            carry = v >> 8;
            pos -= 1;
        }
        idx += 1;
    }
    return out;
}

fn run_scalar_mul_vectors(curve: wec::Curve, vectors: &[Scalar_Mul_Vector]) {
    let mut i: usize = 0;
    while i < vectors.len() {
        let scalar_bytes: [u8; 64] = decimal_to_be64(vectors[i].scalar);
        let mut sc: wec::Scalar = [0u64; 6];
        wec::sc_from_bytes(curve, &mut sc, &scalar_bytes);

        let x_bytes: Vec<u8> = hex_decode(vectors[i].x);
        let y_bytes: Vec<u8> = hex_decode(vectors[i].y);

        let mut p: wec::Point = wec::Point::default();
        let mut q: wec::Point = wec::Point::default();
        let mut expected: wec::Point = wec::Point::default();
        let mut g: wec::Point = wec::Point::default();

        wec::pt_generator(curve, &mut g);
        let ok: bool = wec::pt_set_xy_bytes(curve, &mut expected, &x_bytes, &y_bytes);
        assert!(ok, "failed to set point for vector {}", i);

        wec::pt_scalar_mul(curve, &mut p, &g, &sc, false);
        wec::pt_scalar_mul_generator(curve, &mut q, &sc, false);
        let p_src: wec::Point = p;
        wec::pt_rescale(curve, &mut p, &p_src);
        let q_src: wec::Point = q;
        wec::pt_rescale(curve, &mut q, &q_src);

        assert!(
            wec::pt_equal(curve, &p, &q) == 1,
            "scalar mul vs generator mismatch for vector {}",
            i
        );
        assert!(
            wec::pt_equal(curve, &p, &expected) == 1,
            "scalar mul mismatch for vector {} scalar {}",
            i,
            vectors[i].scalar
        );
        i += 1;
    }
    return;
}

#[test]
fn test_weierstrass_p256_scalar_mul_vectors() {
    let vectors: [Scalar_Mul_Vector; 53] = [
        Scalar_Mul_Vector {
            scalar: "1",
            x: "6b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c296",
            y: "4fe342e2fe1a7f9b8ee7eb4a7c0f9e162bce33576b315ececbb6406837bf51f5",
        },
        Scalar_Mul_Vector {
            scalar: "2",
            x: "7cf27b188d034f7e8a52380304b51ac3c08969e277f21b35a60b48fc47669978",
            y: "07775510db8ed040293d9ac69f7430dbba7dade63ce982299e04b79d227873d1",
        },
        Scalar_Mul_Vector {
            scalar: "3",
            x: "5ecbe4d1a6330a44c8f7ef951d4bf165e6c6b721efada985fb41661bc6e7fd6c",
            y: "8734640c4998ff7e374b06ce1a64a2ecd82ab036384fb83d9a79b127a27d5032",
        },
        Scalar_Mul_Vector {
            scalar: "4",
            x: "e2534a3532d08fbba02dde659ee62bd0031fe2db785596ef509302446b030852",
            y: "e0f1575a4c633cc719dfee5fda862d764efc96c3f30ee0055c42c23f184ed8c6",
        },
        Scalar_Mul_Vector {
            scalar: "5",
            x: "51590b7a515140d2d784c85608668fdfef8c82fd1f5be52421554a0dc3d033ed",
            y: "e0c17da8904a727d8ae1bf36bf8a79260d012f00d4d80888d1d0bb44fda16da4",
        },
        Scalar_Mul_Vector {
            scalar: "6",
            x: "b01a172a76a4602c92d3242cb897dde3024c740debb215b4c6b0aae93c2291a9",
            y: "e85c10743237dad56fec0e2dfba703791c00f7701c7e16bdfd7c48538fc77fe2",
        },
        Scalar_Mul_Vector {
            scalar: "7",
            x: "8e533b6fa0bf7b4625bb30667c01fb607ef9f8b8a80fef5b300628703187b2a3",
            y: "73eb1dbde03318366d069f83a6f5900053c73633cb041b21c55e1a86c1f400b4",
        },
        Scalar_Mul_Vector {
            scalar: "8",
            x: "62d9779dbee9b0534042742d3ab54cadc1d238980fce97dbb4dd9dc1db6fb393",
            y: "ad5accbd91e9d8244ff15d771167cee0a2ed51f6bbe76a78da540a6a0f09957e",
        },
        Scalar_Mul_Vector {
            scalar: "9",
            x: "ea68d7b6fedf0b71878938d51d71f8729e0acb8c2c6df8b3d79e8a4b90949ee0",
            y: "2a2744c972c9fce787014a964a8ea0c84d714feaa4de823fe85a224a4dd048fa",
        },
        Scalar_Mul_Vector {
            scalar: "10",
            x: "cef66d6b2a3a993e591214d1ea223fb545ca6c471c48306e4c36069404c5723f",
            y: "878662a229aaae906e123cdd9d3b4c10590ded29fe751eeeca34bbaa44af0773",
        },
        Scalar_Mul_Vector {
            scalar: "11",
            x: "3ed113b7883b4c590638379db0c21cda16742ed0255048bf433391d374bc21d1",
            y: "9099209accc4c8a224c843afa4f4c68a090d04da5e9889dae2f8eefce82a3740",
        },
        Scalar_Mul_Vector {
            scalar: "12",
            x: "741dd5bda817d95e4626537320e5d55179983028b2f82c99d500c5ee8624e3c4",
            y: "0770b46a9c385fdc567383554887b1548eeb912c35ba5ca71995ff22cd4481d3",
        },
        Scalar_Mul_Vector {
            scalar: "13",
            x: "177c837ae0ac495a61805df2d85ee2fc792e284b65ead58a98e15d9d46072c01",
            y: "63bb58cd4ebea558a24091adb40f4e7226ee14c3a1fb4df39c43bbe2efc7bfd8",
        },
        Scalar_Mul_Vector {
            scalar: "14",
            x: "54e77a001c3862b97a76647f4336df3cf126acbe7a069c5e5709277324d2920b",
            y: "f599f1bb29f4317542121f8c05a2e7c37171ea77735090081ba7c82f60d0b375",
        },
        Scalar_Mul_Vector {
            scalar: "15",
            x: "f0454dc6971abae7adfb378999888265ae03af92de3a0ef163668c63e59b9d5f",
            y: "b5b93ee3592e2d1f4e6594e51f9643e62a3b21ce75b5fa3f47e59cde0d034f36",
        },
        Scalar_Mul_Vector {
            scalar: "16",
            x: "76a94d138a6b41858b821c629836315fcd28392eff6ca038a5eb4787e1277c6e",
            y: "a985fe61341f260e6cb0a1b5e11e87208599a0040fc78baa0e9ddd724b8c5110",
        },
        Scalar_Mul_Vector {
            scalar: "17",
            x: "47776904c0f1cc3a9c0984b66f75301a5fa68678f0d64af8ba1abce34738a73e",
            y: "aa005ee6b5b957286231856577648e8381b2804428d5733f32f787ff71f1fcdc",
        },
        Scalar_Mul_Vector {
            scalar: "18",
            x: "1057e0ab5780f470defc9378d1c7c87437bb4c6f9ea55c63d936266dbd781fda",
            y: "f6f1645a15cbe5dc9fa9b7dfd96ee5a7dcc11b5c5ef4f1f78d83b3393c6a45a2",
        },
        Scalar_Mul_Vector {
            scalar: "19",
            x: "cb6d2861102c0c25ce39b7c17108c507782c452257884895c1fc7b74ab03ed83",
            y: "58d7614b24d9ef515c35e7100d6d6ce4a496716e30fa3e03e39150752bcecdaa",
        },
        Scalar_Mul_Vector {
            scalar: "20",
            x: "83a01a9378395bab9bcd6a0ad03cc56d56e6b19250465a94a234dc4c6b28da9a",
            y: "76e49b6de2f73234ae6a5eb9d612b75c9f2202bb6923f54ff8240aaa86f640b8",
        },
        Scalar_Mul_Vector {
            scalar: "112233445566778899",
            x: "339150844ec15234807fe862a86be77977dbfb3ae3d96f4c22795513aeaab82f",
            y: "b1c14ddfdc8ec1b2583f51e85a5eb3a155840f2034730e9b5ada38b674336a21",
        },
        Scalar_Mul_Vector {
            scalar: "112233445566778899112233445566778899",
            x: "1b7e046a076cc25e6d7fa5003f6729f665cc3241b5adab12b498cd32f2803264",
            y: "bfea79be2b666b073db69a2a241adab0738fe9d2dd28b5604eb8c8cf097c457b",
        },
        Scalar_Mul_Vector {
            scalar:
                "029852220098221261079183923314599206100666902414330245206392788703677545185283",
            x: "9eace8f4b071e677c5350b02f2bb2b384aae89d58aa72ca97a170572e0fb222f",
            y: "1bbdaec2430b09b93f7cb08678636ce12eaafd58390699b5fd2f6e1188fc2a78",
        },
        Scalar_Mul_Vector {
            scalar:
                "057896042899961394862005778464643882389978449576758748073725983489954366354431",
            x: "878f22cc6db6048d2b767268f22ffad8e56ab8e2dc615f7bd89f1e350500dd8d",
            y: "714a5d7bb901c9c5853400d12341a892ef45d87fc553786756c4f0c9391d763e",
        },
        Scalar_Mul_Vector {
            scalar: "57896042899961394862005778464643882389978449576758748073725983489954366354431",
            x: "878f22cc6db6048d2b767268f22ffad8e56ab8e2dc615f7bd89f1e350500dd8d",
            y: "714a5d7bb901c9c5853400d12341a892ef45d87fc553786756c4f0c9391d763e",
        },
        Scalar_Mul_Vector {
            scalar: "1766845392945710151501889105729049882997660004824848915955419660366636031",
            x: "659a379625ab122f2512b8dada02c6348d53b54452dff67ac7ace4e8856295ca",
            y: "49d81ab97b648464d0b4a288bd7818fab41a16426e943527c4fed8736c53d0f6",
        },
        Scalar_Mul_Vector {
            scalar: "28948025760307534517734791687894775804466072615242963443097661355606862201087",
            x: "cbceaaa8a4dd44bbce58e8db7740a5510ec2cb7ea8da8d8f036b3fb04cda4de4",
            y: "4bd7aa301a80d7f59fd983fedbe59bb7b2863fe46494935e3745b360e32332fa",
        },
        Scalar_Mul_Vector {
            scalar: "113078210460870548944811695960290644973229224625838436424477095834645696384",
            x: "f0c4a0576154ff3a33a3460d42eaed806e854dfa37125221d37935124ba462a4",
            y: "5b392fa964434d29eec6c9dbc261cf116796864aa2faadb984a2df38d1aef7a3",
        },
        Scalar_Mul_Vector {
            scalar: "12078056106883488161242983286051341125085761470677906721917479268909056",
            x: "5e6c8524b6369530b12c62d31ec53e0288173bd662bdf680b53a41ecbcad00cc",
            y: "447fe742c2bfef4d0db14b5b83a2682309b5618e0064a94804e9282179fe089f",
        },
        Scalar_Mul_Vector {
            scalar: "57782969857385448082319957860328652998540760998293976083718804450708503920639",
            x: "03792e541bc209076a3d7920a915021ecd396a6eb5c3960024be5575f3223484",
            y: "fc774ae092403101563b712f68170312304f20c80b40c06282063db25f268de4",
        },
        Scalar_Mul_Vector {
            scalar: "57896017119460046759583662757090100341435943767777707906455551163257755533312",
            x: "2379ff85ab693cdf901d6ce6f2473f39c04a2fe3dcd842ce7aab0e002095bcf8",
            y: "f8b476530a634589d5129e46f322b02fbc610a703d80875ee70d7ce1877436a1",
        },
        Scalar_Mul_Vector {
            scalar: "452312848374287284681282171017647412726433684238464212999305864837160993279",
            x: "c1e4072c529bf2f44da769efc934472848003b3af2c0f5aa8f8ddbd53e12ed7c",
            y: "39a6ee77812bb37e8079cd01ed649d3830fca46f718c1d3993e4a591824abcdb",
        },
        Scalar_Mul_Vector {
            scalar: "904571339174065134293634407946054000774746055866917729876676367558469746684",
            x: "34dfbc09404c21e250a9b40fa8772897ac63a094877db65862b61bd1507b34f3",
            y: "cf6f8a876c6f99ceaec87148f18c7e1e0da6e165ffc8ed82abb65955215f77d3",
        },
        Scalar_Mul_Vector {
            scalar:
                "115792089210356248762697446949407573529996955224135760342422259061068512044349",
            x: "83a01a9378395bab9bcd6a0ad03cc56d56e6b19250465a94a234dc4c6b28da9a",
            y: "891b64911d08cdcc5195a14629ed48a360ddfd4596dc0ab007dbf5557909bf47",
        },
        Scalar_Mul_Vector {
            scalar:
                "115792089210356248762697446949407573529996955224135760342422259061068512044350",
            x: "cb6d2861102c0c25ce39b7c17108c507782c452257884895c1fc7b74ab03ed83",
            y: "a7289eb3db2610afa3ca18eff292931b5b698e92cf05c1fc1c6eaf8ad4313255",
        },
        Scalar_Mul_Vector {
            scalar:
                "115792089210356248762697446949407573529996955224135760342422259061068512044351",
            x: "1057e0ab5780f470defc9378d1c7c87437bb4c6f9ea55c63d936266dbd781fda",
            y: "090e9ba4ea341a246056482026911a58233ee4a4a10b0e08727c4cc6c395ba5d",
        },
        Scalar_Mul_Vector {
            scalar:
                "115792089210356248762697446949407573529996955224135760342422259061068512044352",
            x: "47776904c0f1cc3a9c0984b66f75301a5fa68678f0d64af8ba1abce34738a73e",
            y: "55ffa1184a46a8d89dce7a9a889b717c7e4d7fbcd72a8cc0cd0878008e0e0323",
        },
        Scalar_Mul_Vector {
            scalar:
                "115792089210356248762697446949407573529996955224135760342422259061068512044353",
            x: "76a94d138a6b41858b821c629836315fcd28392eff6ca038a5eb4787e1277c6e",
            y: "567a019dcbe0d9f2934f5e4a1ee178df7a665ffcf0387455f162228db473aeef",
        },
        Scalar_Mul_Vector {
            scalar:
                "115792089210356248762697446949407573529996955224135760342422259061068512044354",
            x: "f0454dc6971abae7adfb378999888265ae03af92de3a0ef163668c63e59b9d5f",
            y: "4a46c11ba6d1d2e1b19a6b1ae069bc19d5c4de328a4a05c0b81a6321f2fcb0c9",
        },
        Scalar_Mul_Vector {
            scalar:
                "115792089210356248762697446949407573529996955224135760342422259061068512044355",
            x: "54e77a001c3862b97a76647f4336df3cf126acbe7a069c5e5709277324d2920b",
            y: "0a660e43d60bce8bbdede073fa5d183c8e8e15898caf6ff7e45837d09f2f4c8a",
        },
        Scalar_Mul_Vector {
            scalar:
                "115792089210356248762697446949407573529996955224135760342422259061068512044356",
            x: "177c837ae0ac495a61805df2d85ee2fc792e284b65ead58a98e15d9d46072c01",
            y: "9c44a731b1415aa85dbf6e524bf0b18dd911eb3d5e04b20c63bc441d10384027",
        },
        Scalar_Mul_Vector {
            scalar:
                "115792089210356248762697446949407573529996955224135760342422259061068512044357",
            x: "741dd5bda817d95e4626537320e5d55179983028b2f82c99d500c5ee8624e3c4",
            y: "f88f4b9463c7a024a98c7caab7784eab71146ed4ca45a358e66a00dd32bb7e2c",
        },
        Scalar_Mul_Vector {
            scalar:
                "115792089210356248762697446949407573529996955224135760342422259061068512044358",
            x: "3ed113b7883b4c590638379db0c21cda16742ed0255048bf433391d374bc21d1",
            y: "6f66df64333b375edb37bc505b0b3975f6f2fb26a16776251d07110317d5c8bf",
        },
        Scalar_Mul_Vector {
            scalar:
                "115792089210356248762697446949407573529996955224135760342422259061068512044359",
            x: "cef66d6b2a3a993e591214d1ea223fb545ca6c471c48306e4c36069404c5723f",
            y: "78799d5cd655517091edc32262c4b3efa6f212d7018ae11135cb4455bb50f88c",
        },
        Scalar_Mul_Vector {
            scalar:
                "115792089210356248762697446949407573529996955224135760342422259061068512044360",
            x: "ea68d7b6fedf0b71878938d51d71f8729e0acb8c2c6df8b3d79e8a4b90949ee0",
            y: "d5d8bb358d36031978feb569b5715f37b28eb0165b217dc017a5ddb5b22fb705",
        },
        Scalar_Mul_Vector {
            scalar:
                "115792089210356248762697446949407573529996955224135760342422259061068512044361",
            x: "62d9779dbee9b0534042742d3ab54cadc1d238980fce97dbb4dd9dc1db6fb393",
            y: "52a533416e1627dcb00ea288ee98311f5d12ae0a4418958725abf595f0f66a81",
        },
        Scalar_Mul_Vector {
            scalar:
                "115792089210356248762697446949407573529996955224135760342422259061068512044362",
            x: "8e533b6fa0bf7b4625bb30667c01fb607ef9f8b8a80fef5b300628703187b2a3",
            y: "8c14e2411fcce7ca92f9607c590a6fffac38c9cd34fbe4de3aa1e5793e0bff4b",
        },
        Scalar_Mul_Vector {
            scalar:
                "115792089210356248762697446949407573529996955224135760342422259061068512044363",
            x: "b01a172a76a4602c92d3242cb897dde3024c740debb215b4c6b0aae93c2291a9",
            y: "17a3ef8acdc8252b9013f1d20458fc86e3ff0890e381e9420283b7ac7038801d",
        },
        Scalar_Mul_Vector {
            scalar:
                "115792089210356248762697446949407573529996955224135760342422259061068512044364",
            x: "51590b7a515140d2d784c85608668fdfef8c82fd1f5be52421554a0dc3d033ed",
            y: "1f3e82566fb58d83751e40c9407586d9f2fed1002b27f7772e2f44bb025e925b",
        },
        Scalar_Mul_Vector {
            scalar:
                "115792089210356248762697446949407573529996955224135760342422259061068512044365",
            x: "e2534a3532d08fbba02dde659ee62bd0031fe2db785596ef509302446b030852",
            y: "1f0ea8a4b39cc339e62011a02579d289b103693d0cf11ffaa3bd3dc0e7b12739",
        },
        Scalar_Mul_Vector {
            scalar:
                "115792089210356248762697446949407573529996955224135760342422259061068512044366",
            x: "5ecbe4d1a6330a44c8f7ef951d4bf165e6c6b721efada985fb41661bc6e7fd6c",
            y: "78cb9bf2b6670082c8b4f931e59b5d1327d54fcac7b047c265864ed85d82afcd",
        },
        Scalar_Mul_Vector {
            scalar:
                "115792089210356248762697446949407573529996955224135760342422259061068512044367",
            x: "7cf27b188d034f7e8a52380304b51ac3c08969e277f21b35a60b48fc47669978",
            y: "f888aaee24712fc0d6c26539608bcf244582521ac3167dd661fb4862dd878c2e",
        },
        Scalar_Mul_Vector {
            scalar:
                "115792089210356248762697446949407573529996955224135760342422259061068512044368",
            x: "6b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c296",
            y: "b01cbd1c01e58065711814b583f061e9d431cca994cea1313449bf97c840ae0a",
        },
    ];
    run_scalar_mul_vectors(wec::Curve::P256r1, &vectors);
    return;
}

#[test]
fn test_weierstrass_p384_scalar_mul_vectors() {
    let vectors: [Scalar_Mul_Vector; 52] = [
        Scalar_Mul_Vector {
            scalar: "1",
            x: "aa87ca22be8b05378eb1c71ef320ad746e1d3b628ba79b9859f741e082542a385502f25dbf55296c3a545e3872760ab7",
            y: "3617de4a96262c6f5d9e98bf9292dc29f8f41dbd289a147ce9da3113b5f0b8c00a60b1ce1d7e819d7a431d7c90ea0e5f",
        },
        Scalar_Mul_Vector {
            scalar: "2",
            x: "08d999057ba3d2d969260045c55b97f089025959a6f434d651d207d19fb96e9e4fe0e86ebe0e64f85b96a9c75295df61",
            y: "8e80f1fa5b1b3cedb7bfe8dffd6dba74b275d875bc6cc43e904e505f256ab4255ffd43e94d39e22d61501e700a940e80",
        },
        Scalar_Mul_Vector {
            scalar: "3",
            x: "077a41d4606ffa1464793c7e5fdc7d98cb9d3910202dcd06bea4f240d3566da6b408bbae5026580d02d7e5c70500c831",
            y: "c995f7ca0b0c42837d0bbe9602a9fc998520b41c85115aa5f7684c0edc111eacc24abd6be4b5d298b65f28600a2f1df1",
        },
        Scalar_Mul_Vector {
            scalar: "4",
            x: "138251cd52ac9298c1c8aad977321deb97e709bd0b4ca0aca55dc8ad51dcfc9d1589a1597e3a5120e1efd631c63e1835",
            y: "cacae29869a62e1631e8a28181ab56616dc45d918abc09f3ab0e63cf792aa4dced7387be37bba569549f1c02b270ed67",
        },
        Scalar_Mul_Vector {
            scalar: "5",
            x: "11de24a2c251c777573cac5ea025e467f208e51dbff98fc54f6661cbe56583b037882f4a1ca297e60abcdbc3836d84bc",
            y: "8fa696c77440f92d0f5837e90a00e7c5284b447754d5dee88c986533b6901aeb3177686d0ae8fb33184414abe6c1713a",
        },
        Scalar_Mul_Vector {
            scalar: "6",
            x: "627be1acd064d2b2226fe0d26f2d15d3c33ebcbb7f0f5da51cbd41f26257383021317d7202ff30e50937f0854e35c5df",
            y: "09766a4cb3f8b1c21be6dda6c14f1575b2c95352644f774c99864f613715441604c45b8d84e165311733a408d3f0f934",
        },
        Scalar_Mul_Vector {
            scalar: "7",
            x: "283c1d7365ce4788f29f8ebf234edffead6fe997fbea5ffa2d58cc9dfa7b1c508b05526f55b9ebb2040f05b48fb6d0e1",
            y: "9475c99061e41b88ba52efdb8c1690471a61d867ed799729d9c92cd01dbd225630d84ede32a78f9e64664cdac512ef8c",
        },
        Scalar_Mul_Vector {
            scalar: "8",
            x: "1692778ea596e0be75114297a6fa383445bf227fbe58190a900c3c73256f11fb5a3258d6f403d5ece6e9b269d822c87d",
            y: "dcd2365700d4106a835388ba3db8fd0e22554adc6d521cd4bd1c30c2ec0eec196bade1e9cdd1708d6f6abfa4022b0ad2",
        },
        Scalar_Mul_Vector {
            scalar: "9",
            x: "8f0a39a4049bcb3ef1bf29b8b025b78f2216f7291e6fd3bac6cb1ee285fb6e21c388528bfee2b9535c55e4461079118b",
            y: "62c77e1438b601d6452c4a5322c3a9799a9b3d7ca3c400c6b7678854aed9b3029e743efedfd51b68262da4f9ac664af8",
        },
        Scalar_Mul_Vector {
            scalar: "10",
            x: "a669c5563bd67eec678d29d6ef4fde864f372d90b79b9e88931d5c29291238cced8e85ab507bf91aa9cb2d13186658fb",
            y: "a988b72ae7c1279f22d9083db5f0ecddf70119550c183c31c502df78c3b705a8296d8195248288d997784f6ab73a21dd",
        },
        Scalar_Mul_Vector {
            scalar: "11",
            x: "099056e27da7b998da1eeec2904816c57fe935ed5837c37456c9fd14892d3f8c4749b66e3afb81d626356f3b55b4ddd8",
            y: "2e4c0c234e30ab96688505544ac5e0396fc4eed8dfc363fd43ff93f41b52a3255466d51263aaff357d5dba8138c5e0bb",
        },
        Scalar_Mul_Vector {
            scalar: "12",
            x: "952a7a349bd49289ab3ac421dcf683d08c2ed5e41f6d0e21648af2691a481406da4a5e22da817cb466da2ea77d2a7022",
            y: "a0320faf84b5bc0563052deae6f66f2e09fb8036ce18a0ebb9028b096196b50d031aa64589743e229ef6bacce21bd16e",
        },
        Scalar_Mul_Vector {
            scalar: "13",
            x: "a567ba97b67aea5bafdaf5002ffcc6ab9632bff9f01f873f6267bcd1f0f11c139ee5f441abd99f1baaf1ca1e3b5cbce7",
            y: "de1b38b3989f3318644e4147af164ecc5185595046932ec086329be057857d66776bcb8272218a7d6423a12736f429cc",
        },
        Scalar_Mul_Vector {
            scalar: "14",
            x: "e8c8f94d44fbc2396bbeac481b89d2b0877b1dffd23e7dc95de541eb651cca2c41aba24dbc02de6637209accf0f59ea0",
            y: "891ae44356fc8ae0932bcbf6de52c8a933b86191e7728d79c8319413a09d0f48fc468ba05509de22d7ee5c9e1b67b888",
        },
        Scalar_Mul_Vector {
            scalar: "15",
            x: "b3d13fc8b32b01058cc15c11d813525522a94156fff01c205b21f9f7da7c4e9ca849557a10b6383b4b88701a9606860b",
            y: "152919e7df9162a61b049b2536164b1beebac4a11d749af484d1114373dfbfd9838d24f8b284af50985d588d33f7bd62",
        },
        Scalar_Mul_Vector {
            scalar: "16",
            x: "d5d89c3b5282369c5fbd88e2b231511a6b80dff0e5152cf6a464fa9428a8583bac8ebc773d157811a462b892401dafcf",
            y: "d815229de12906d241816d5e9a9448f1d41d4fc40e2a3bdb9caba57e440a7abad1210cb8f49bf2236822b755ebab3673",
        },
        Scalar_Mul_Vector {
            scalar: "17",
            x: "4099952208b4889600a5ebbcb13e1a32692befb0733b41e6dcc614e42e5805f817012a991af1f486caf3a9add9ffcc03",
            y: "5ecf94777833059839474594af603598163ad3f8008ad0cd9b797d277f2388b304da4d2faa9680ecfa650ef5e23b09a0",
        },
        Scalar_Mul_Vector {
            scalar: "18",
            x: "dfb1fe3a40f7ac9b64c41d39360a7423828b97cb088a4903315e402a7089fa0f8b6c2355169cc9c99dfb44692a9b93dd",
            y: "453aca1243b5ec6b423a68a25587e1613a634c1c42d2ee7e6c57f449a1c91dc89168b7036ec0a7f37a366185233ec522",
        },
        Scalar_Mul_Vector {
            scalar: "19",
            x: "8d481dab912bc8ab16858a211d750b77e07dbecca86cd9b012390b430467aabf59c8651060801c0e9599e68713f5d41b",
            y: "a1592ff0121460857be99f2a60669050b2291b68a1039aa0594b32fd7adc0e8c11ffba5608004e646995b07e75e52245",
        },
        Scalar_Mul_Vector {
            scalar: "20",
            x: "605508ec02c534bceee9484c86086d2139849e2b11c1a9ca1e2808dec2eaf161ac8a105d70d4f85c50599be5800a623f",
            y: "5158ee87962ac6b81f00a103b8543a07381b7639a3a65f1353aef11b733106dde92e99b78de367b48e238c38dad8eedd",
        },
        Scalar_Mul_Vector {
            scalar: "112233445566778899",
            x: "a499efe48839bc3abcd1c5cedbdd51904f9514db44f4686db918983b0c9dc3aee05a88b72433e9515f91a329f5f4fa60",
            y: "3b7ca28ef31f809c2f1ba24aaed847d0f8b406a4b8968542de139db5828ca410e615d1182e25b91b1131e230b727d36a",
        },
        Scalar_Mul_Vector {
            scalar: "112233445566778899112233445566778899",
            x: "90a0b1cac601676b083f21e07bc7090a3390fe1b9c7f61d842d27fa315fb38d83667a11a71438773e483f2a114836b24",
            y: "3197d3c6123f0d6cd65d5f0de106fef36656cb16dc7cd1a6817eb1d51510135a8f492f72665cfd1053f75ed03a7d04c9",
        },
        Scalar_Mul_Vector {
            scalar: "10158184112867540819754776755819761756724522948540419979637868435924061464745859402573149498125806098880003248619520",
            x: "f2a066bd332dc59bbc3d01da1b124c687d8bb44611186422de94c1da4ecf150e664d353ccdb5cb2652685f8eb4d2cd49",
            y: "d6ed0bf75fdd8e53d87765fa746835b673881d6d1907163a2c43990d75b454294f942ec571ad5aae1806caf2bb8e9a4a",
        },
        Scalar_Mul_Vector {
            scalar: "9850501551105991028245052605056992139810094908912799254115847683881357749738726091734403950439157209401153690566655",
            x: "5c7f9845d1c4aa44747f9137b6f9c39b36b26b8a62e8af97290434d5f3b214f5a0131550adb19058dc4c8780c4165c4a",
            y: "712f7fccc86f647e70db8798228cb16344af3d00b139b6f8502939c2a965af0eb4e39e2e16ab8f597b8d5630a50c9d85",
        },
        Scalar_Mul_Vector {
            scalar: "9850502723405747097317271194763310482462751455185699630571661657946308788426092983270628740691202018691293898608608",
            x: "dd5838f7ec3b8acf1becfd746f8b668c577107e93548ed93ed0d254c112e76b10f053109ef8428bfcd50d38c4c030c57",
            y: "33244f479cdac34f160d9e4ce2d19d2ff0e3305b5bf0eef29e91e9de6e28f678c61b773aa7e3c03740e1a49d1aa2493c",
        },
        Scalar_Mul_Vector {
            scalar: "1146189371817832990947611400450889406070215735255370280811736587845016396640969656447803207438173695115264",
            x: "cb8ed893530bfba04b4ca655923aaad109a62bc8411d5925316c32d33602459c33057a1fbcb5f70aeb295d90f9165fbc",
            y: "426aee3e91b08420f9b357b66d5afcbcf3956590bf5564dbf9086042eb880493d19da39aaa6436c6b5fc66ce5596b43f",
        },
        Scalar_Mul_Vector {
            scalar: "9619341438217097641865390297189708858938017986426152622639500179774624579127744608993294698873437325090751520764",
            x: "67f714012b6b070182122ddd435cc1c2262a1ab88939bc6a2906cb2b4137c5e82b4582160f6403cab887acdf5786a268",
            y: "90e31cf398ce2f8c5897c7380bf541075d1b4d3cb70547262b7095731252f181ac0597c66af8311c7780db39dec0bd32",
        },
        Scalar_Mul_Vector {
            scalar: "1231307996623833742387400352380172566077927415136813282735641918395585376659282194317590461518639141730493780722175",
            x: "55a79df7b53a99d31462c7e1a5ed5623970715bb1021098cb973a7520cbd6365e613e4b2467486fb37e86e01cee09b8f",
            y: "b95aeb71693189911661b709a886a1867f056a0efe401ee11c06030e46f7a87731da4575863178012208707dd666727c",
        },
        Scalar_Mul_Vector {
            scalar: "587118838854683800942906722504810343086699021451906946003274128973058942197377013128840514404789143516741631",
            x: "9539a968cf819a0e52e10eea3baca1b6480d7e4df69bc07002c568569047110ee4fe72fca423fdd5179d6e0e19c44844",
            y: "a7728f37a0ae0df2716061900d83a4da149144129f89a214a8260464bab609bb322e4e67de5e4c4c6cb8d25983ec19b0",
        },
        Scalar_Mul_Vector {
            scalar: "153914077530671739663795070876894766451466019374644150541452557147890542143280855693795882295846834387672681660416",
            x: "933fc13276672ab360d909161cd02d830b1628935df0d800c6ed602c59d575a86a8a97e3a2d697e3ed06be741c0097d6",
            y: "f35296bd7a6b4c6c025ed6d84338cccc7522a45c5d4fbdb1442556caefb598128fa188793ada510eb5f44e90a4e4bef1",
        },
        Scalar_Mul_Vector {
            scalar: "75148784606135150476268171850082176256856776750560539466196504390587921789283134009866871754361028131485122560",
            x: "0ce31e1c4a937071e6ebaca026a93d783848bcc0c1585daf639518125fcd1f1629d63041abfb11ffc8f03fa8b6fcf6bf",
            y: "a69ea55be4beab2d5224050febffbdfcfd614624c3b4f228909eb80012f003756d1c377e52f04fa539237f24dd080e2e",
        },
        Scalar_Mul_Vector {
            scalar: "19691383761310193665095292424754807745686799029814707849273381514021788371252213000473497648851202400395528761229312",
            x: "6842cfe3589ac268818291f31d44177a9168dcbc19f321ed66d81ecf59e31b54cca0ddfd4c4136780171748d69a91c54",
            y: "e3a5ecd5ac725f13dbc631f358c6e817edcf3a613b83832741a9db591a0bae767fc714f70c2e7ea891e4312047deccc0",
        },
        Scalar_Mul_Vector {
            scalar: "39402006196394479212279040100143613805079739270465446667946905279627659399113263569398956308152294913554433653942623",
            x: "605508ec02c534bceee9484c86086d2139849e2b11c1a9ca1e2808dec2eaf161ac8a105d70d4f85c50599be5800a623f",
            y: "aea7117869d53947e0ff5efc47abc5f8c7e489c65c59a0ecac510ee48ccef92116d16647721c984b71dc73c825271122",
        },
        Scalar_Mul_Vector {
            scalar: "39402006196394479212279040100143613805079739270465446667946905279627659399113263569398956308152294913554433653942624",
            x: "8d481dab912bc8ab16858a211d750b77e07dbecca86cd9b012390b430467aabf59c8651060801c0e9599e68713f5d41b",
            y: "5ea6d00fedeb9f7a841660d59f996faf4dd6e4975efc655fa6b4cd028523f172ee0045a8f7ffb19b966a4f828a1addba",
        },
        Scalar_Mul_Vector {
            scalar: "39402006196394479212279040100143613805079739270465446667946905279627659399113263569398956308152294913554433653942625",
            x: "dfb1fe3a40f7ac9b64c41d39360a7423828b97cb088a4903315e402a7089fa0f8b6c2355169cc9c99dfb44692a9b93dd",
            y: "bac535edbc4a1394bdc5975daa781e9ec59cb3e3bd2d118193a80bb65e36e2366e9748fb913f580c85c99e7bdcc13add",
        },
        Scalar_Mul_Vector {
            scalar: "39402006196394479212279040100143613805079739270465446667946905279627659399113263569398956308152294913554433653942626",
            x: "4099952208b4889600a5ebbcb13e1a32692befb0733b41e6dcc614e42e5805f817012a991af1f486caf3a9add9ffcc03",
            y: "a1306b8887ccfa67c6b8ba6b509fca67e9c52c07ff752f32648682d880dc774bfb25b2cf55697f13059af10b1dc4f65f",
        },
        Scalar_Mul_Vector {
            scalar: "39402006196394479212279040100143613805079739270465446667946905279627659399113263569398956308152294913554433653942627",
            x: "d5d89c3b5282369c5fbd88e2b231511a6b80dff0e5152cf6a464fa9428a8583bac8ebc773d157811a462b892401dafcf",
            y: "27eadd621ed6f92dbe7e92a1656bb70e2be2b03bf1d5c42463545a81bbf585442edef3460b640ddc97dd48ab1454c98c",
        },
        Scalar_Mul_Vector {
            scalar: "39402006196394479212279040100143613805079739270465446667946905279627659399113263569398956308152294913554433653942628",
            x: "b3d13fc8b32b01058cc15c11d813525522a94156fff01c205b21f9f7da7c4e9ca849557a10b6383b4b88701a9606860b",
            y: "ead6e618206e9d59e4fb64dac9e9b4e411453b5ee28b650b7b2eeebc8c2040257c72db064d7b50af67a2a773cc08429d",
        },
        Scalar_Mul_Vector {
            scalar: "39402006196394479212279040100143613805079739270465446667946905279627659399113263569398956308152294913554433653942629",
            x: "e8c8f94d44fbc2396bbeac481b89d2b0877b1dffd23e7dc95de541eb651cca2c41aba24dbc02de6637209accf0f59ea0",
            y: "76e51bbca903751f6cd4340921ad3756cc479e6e188d728637ce6bec5f62f0b603b9745eaaf621dd2811a362e4984777",
        },
        Scalar_Mul_Vector {
            scalar: "39402006196394479212279040100143613805079739270465446667946905279627659399113263569398956308152294913554433653942630",
            x: "a567ba97b67aea5bafdaf5002ffcc6ab9632bff9f01f873f6267bcd1f0f11c139ee5f441abd99f1baaf1ca1e3b5cbce7",
            y: "21e4c74c6760cce79bb1beb850e9b133ae7aa6afb96cd13f79cd641fa87a82988894347c8dde75829bdc5ed9c90bd633",
        },
        Scalar_Mul_Vector {
            scalar: "39402006196394479212279040100143613805079739270465446667946905279627659399113263569398956308152294913554433653942631",
            x: "952a7a349bd49289ab3ac421dcf683d08c2ed5e41f6d0e21648af2691a481406da4a5e22da817cb466da2ea77d2a7022",
            y: "5fcdf0507b4a43fa9cfad215190990d1f6047fc931e75f1446fd74f69e694af1fce559b9768bc1dd610945341de42e91",
        },
        Scalar_Mul_Vector {
            scalar: "39402006196394479212279040100143613805079739270465446667946905279627659399113263569398956308152294913554433653942632",
            x: "099056e27da7b998da1eeec2904816c57fe935ed5837c37456c9fd14892d3f8c4749b66e3afb81d626356f3b55b4ddd8",
            y: "d1b3f3dcb1cf5469977afaabb53a1fc6903b1127203c9c02bc006c0be4ad5cd9ab992aec9c5500ca82a2457fc73a1f44",
        },
        Scalar_Mul_Vector {
            scalar: "39402006196394479212279040100143613805079739270465446667946905279627659399113263569398956308152294913554433653942633",
            x: "a669c5563bd67eec678d29d6ef4fde864f372d90b79b9e88931d5c29291238cced8e85ab507bf91aa9cb2d13186658fb",
            y: "567748d5183ed860dd26f7c24a0f132208fee6aaf3e7c3ce3afd20873c48fa56d6927e69db7d77266887b09648c5de22",
        },
        Scalar_Mul_Vector {
            scalar: "39402006196394479212279040100143613805079739270465446667946905279627659399113263569398956308152294913554433653942634",
            x: "8f0a39a4049bcb3ef1bf29b8b025b78f2216f7291e6fd3bac6cb1ee285fb6e21c388528bfee2b9535c55e4461079118b",
            y: "9d3881ebc749fe29bad3b5acdd3c56866564c2835c3bff39489877ab51264cfc618bc100202ae497d9d25b075399b507",
        },
        Scalar_Mul_Vector {
            scalar: "39402006196394479212279040100143613805079739270465446667946905279627659399113263569398956308152294913554433653942635",
            x: "1692778ea596e0be75114297a6fa383445bf227fbe58190a900c3c73256f11fb5a3258d6f403d5ece6e9b269d822c87d",
            y: "232dc9a8ff2bef957cac7745c24702f1ddaab52392ade32b42e3cf3d13f113e594521e15322e8f729095405cfdd4f52d",
        },
        Scalar_Mul_Vector {
            scalar: "39402006196394479212279040100143613805079739270465446667946905279627659399113263569398956308152294913554433653942636",
            x: "283c1d7365ce4788f29f8ebf234edffead6fe997fbea5ffa2d58cc9dfa7b1c508b05526f55b9ebb2040f05b48fb6d0e1",
            y: "6b8a366f9e1be47745ad102473e96fb8e59e2798128668d62636d32fe242dda8cf27b120cd5870619b99b3263aed1073",
        },
        Scalar_Mul_Vector {
            scalar: "39402006196394479212279040100143613805079739270465446667946905279627659399113263569398956308152294913554433653942637",
            x: "627be1acd064d2b2226fe0d26f2d15d3c33ebcbb7f0f5da51cbd41f26257383021317d7202ff30e50937f0854e35c5df",
            y: "f68995b34c074e3de41922593eb0ea8a4d36acad9bb088b36679b09ec8eabbe8fb3ba4717b1e9acee8cc5bf82c0f06cb",
        },
        Scalar_Mul_Vector {
            scalar: "39402006196394479212279040100143613805079739270465446667946905279627659399113263569398956308152294913554433653942638",
            x: "11de24a2c251c777573cac5ea025e467f208e51dbff98fc54f6661cbe56583b037882f4a1ca297e60abcdbc3836d84bc",
            y: "705969388bbf06d2f0a7c816f5ff183ad7b4bb88ab2a211773679acc496fe513ce889791f51704cce7bbeb55193e8ec5",
        },
        Scalar_Mul_Vector {
            scalar: "39402006196394479212279040100143613805079739270465446667946905279627659399113263569398956308152294913554433653942639",
            x: "138251cd52ac9298c1c8aad977321deb97e709bd0b4ca0aca55dc8ad51dcfc9d1589a1597e3a5120e1efd631c63e1835",
            y: "35351d679659d1e9ce175d7e7e54a99e923ba26e7543f60c54f19c3086d55b22128c7840c8445a96ab60e3fe4d8f1298",
        },
        Scalar_Mul_Vector {
            scalar: "39402006196394479212279040100143613805079739270465446667946905279627659399113263569398956308152294913554433653942640",
            x: "077a41d4606ffa1464793c7e5fdc7d98cb9d3910202dcd06bea4f240d3566da6b408bbae5026580d02d7e5c70500c831",
            y: "366a0835f4f3bd7c82f44169fd5603667adf4be37aeea55a0897b3f123eee1523db542931b4a2d6749a0d7a0f5d0e20e",
        },
        Scalar_Mul_Vector {
            scalar: "39402006196394479212279040100143613805079739270465446667946905279627659399113263569398956308152294913554433653942641",
            x: "08d999057ba3d2d969260045c55b97f089025959a6f434d651d207d19fb96e9e4fe0e86ebe0e64f85b96a9c75295df61",
            y: "717f0e05a4e4c312484017200292458b4d8a278a43933bc16fb1afa0da954bd9a002bc15b2c61dd29eafe190f56bf17f",
        },
        Scalar_Mul_Vector {
            scalar: "39402006196394479212279040100143613805079739270465446667946905279627659399113263569398956308152294913554433653942642",
            x: "aa87ca22be8b05378eb1c71ef320ad746e1d3b628ba79b9859f741e082542a385502f25dbf55296c3a545e3872760ab7",
            y: "c9e821b569d9d390a26167406d6d23d6070be242d765eb831625ceec4a0f473ef59f4e30e2817e6285bce2846f15f1a0",
        },
    ];
    run_scalar_mul_vectors(wec::Curve::P384r1, &vectors);
    return;
}
