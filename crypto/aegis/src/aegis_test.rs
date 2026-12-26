// All AEGIS-128L, AEGIS-128L-256, AEGIS-256 and AEGIS-256-256 vectors are preserved, along with seal/open and the bad-tag, bad-ciphertext and bad-aad tamper checks.

use crate::aegis::*;

#[derive(Clone, Copy)]
enum Algo {
    AEGIS_128L,
    AEGIS_128L_256,
    AEGIS_256,
    AEGIS_256_256,
}

#[derive(Clone, Copy)]
struct Vector {
    algo: Algo,
    key: &'static str,
    iv: &'static str,
    aad: &'static str,
    plaintext: &'static str,
    ciphertext: &'static str,
    tag: &'static str,
}

fn hex_value(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => return c - b'0',
        b'a'..=b'f' => return c - b'a' + 10,
        b'A'..=b'F' => return c - b'A' + 10,
        _ => return 0,
    }
}

fn decode_hex(s: &str) -> Vec<u8> {
    let bytes = s.as_bytes();
    assert!(bytes.len() % 2 == 0, "odd hex length");
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut i = 0usize;
    while i < bytes.len() {
        out.push((hex_value(bytes[i]) << 4) | hex_value(bytes[i + 1]));
        i += 2;
    }
    return out;
}

fn encode_hex(data: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(data.len() * 2);
    let mut i = 0usize;
    while i < data.len() {
        out.push(DIGITS[(data[i] >> 4) as usize] as char);
        out.push(DIGITS[(data[i] & 0x0f) as usize] as char);
        i += 1;
    }
    return out;
}

fn supported_aegis_impls() -> Vec<Implementation> {
    let mut impls = Vec::with_capacity(2);
    impls.push(Implementation::Portable);
    if is_hardware_accelerated() {
        impls.push(Implementation::Hardware);
    }
    return impls;
}

fn algo_name(algo: Algo) -> &'static str {
    match algo {
        Algo::AEGIS_128L => return "AEGIS-128L",
        Algo::AEGIS_128L_256 => return "AEGIS-128L-256",
        Algo::AEGIS_256 => return "AEGIS-256",
        Algo::AEGIS_256_256 => return "AEGIS-256-256",
    }
}

fn test_vectors() -> [Vector; 20] {
    return [
    Vector {
        algo: Algo::AEGIS_128L,
        key: "10010000000000000000000000000000",
        iv: "10000200000000000000000000000000",
        aad: "",
        plaintext: "00000000000000000000000000000000",
        ciphertext: "c1c0e58bd913006feba00f4b3cc3594e",
        tag: "abe0ece80c24868a226a35d16bdae37a",
    },
    Vector {
        algo: Algo::AEGIS_128L_256,
        key: "10010000000000000000000000000000",
        iv: "10000200000000000000000000000000",
        aad: "",
        plaintext: "00000000000000000000000000000000",
        ciphertext: "c1c0e58bd913006feba00f4b3cc3594e",
        tag: "25835bfbb21632176cf03840687cb968cace4617af1bd0f7d064c639a5c79ee4",
    },
    Vector {
        algo: Algo::AEGIS_128L,
        key: "10010000000000000000000000000000",
        iv: "10000200000000000000000000000000",
        aad: "",
        plaintext: "",
        ciphertext: "",
        tag: "c2b879a67def9d74e6c14f708bbcc9b4",
    },
    Vector {
        algo: Algo::AEGIS_128L_256,
        key: "10010000000000000000000000000000",
        iv: "10000200000000000000000000000000",
        aad: "",
        plaintext: "",
        ciphertext: "",
        tag: "1360dc9db8ae42455f6e5b6a9d488ea4f2184c4e12120249335c4ee84bafe25d",
    },
    Vector {
        algo: Algo::AEGIS_128L,
        key: "10010000000000000000000000000000",
        iv: "10000200000000000000000000000000",
        aad: "0001020304050607",
        plaintext: "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f",
        ciphertext: "79d94593d8c2119d7e8fd9b8fc77845c5c077a05b2528b6ac54b563aed8efe84",
        tag: "cc6f3372f6aa1bb82388d695c3962d9a",
    },
    Vector {
        algo: Algo::AEGIS_128L_256,
        key: "10010000000000000000000000000000",
        iv: "10000200000000000000000000000000",
        aad: "0001020304050607",
        plaintext: "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f",
        ciphertext: "79d94593d8c2119d7e8fd9b8fc77845c5c077a05b2528b6ac54b563aed8efe84",
        tag: "022cb796fe7e0ae1197525ff67e309484cfbab6528ddef89f17d74ef8ecd82b3",
    },
    Vector {
        algo: Algo::AEGIS_128L,
        key: "10010000000000000000000000000000",
        iv: "10000200000000000000000000000000",
        aad: "0001020304050607",
        plaintext: "000102030405060708090a0b0c0d",
        ciphertext: "79d94593d8c2119d7e8fd9b8fc77",
        tag: "5c04b3dba849b2701effbe32c7f0fab7",
    },
    Vector {
        algo: Algo::AEGIS_128L_256,
        key: "10010000000000000000000000000000",
        iv: "10000200000000000000000000000000",
        aad: "0001020304050607",
        plaintext: "000102030405060708090a0b0c0d",
        ciphertext: "79d94593d8c2119d7e8fd9b8fc77",
        tag: "86f1b80bfb463aba711d15405d094baf4a55a15dbfec81a76f35ed0b9c8b04ac",
    },
    Vector {
        algo: Algo::AEGIS_128L,
        key: "10010000000000000000000000000000",
        iv: "10000200000000000000000000000000",
        aad: "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20212223242526272829",
        plaintext: "101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f3031323334353637",
        ciphertext: "b31052ad1cca4e291abcf2df3502e6bdb1bfd6db36798be3607b1f94d34478aa7ede7f7a990fec10",
        tag: "7542a745733014f9474417b337399507",
    },
    Vector {
        algo: Algo::AEGIS_128L_256,
        key: "10010000000000000000000000000000",
        iv: "10000200000000000000000000000000",
        aad: "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20212223242526272829",
        plaintext: "101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f3031323334353637",
        ciphertext: "b31052ad1cca4e291abcf2df3502e6bdb1bfd6db36798be3607b1f94d34478aa7ede7f7a990fec10",
        tag: "b91e2947a33da8bee89b6794e647baf0fc835ff574aca3fc27c33be0db2aff98",
    },
    Vector {
        algo: Algo::AEGIS_256,
        key: "1001000000000000000000000000000000000000000000000000000000000000",
        iv: "1000020000000000000000000000000000000000000000000000000000000000",
        aad: "",
        plaintext: "00000000000000000000000000000000",
        ciphertext: "754fc3d8c973246dcc6d741412a4b236",
        tag: "3fe91994768b332ed7f570a19ec5896e",
    },
    Vector {
        algo: Algo::AEGIS_256_256,
        key: "1001000000000000000000000000000000000000000000000000000000000000",
        iv: "1000020000000000000000000000000000000000000000000000000000000000",
        aad: "",
        plaintext: "00000000000000000000000000000000",
        ciphertext: "754fc3d8c973246dcc6d741412a4b236",
        tag: "1181a1d18091082bf0266f66297d167d2e68b845f61a3b0527d31fc7b7b89f13",
    },
    Vector {
        algo: Algo::AEGIS_256,
        key: "1001000000000000000000000000000000000000000000000000000000000000",
        iv: "1000020000000000000000000000000000000000000000000000000000000000",
        aad: "",
        plaintext: "",
        ciphertext: "",
        tag: "e3def978a0f054afd1e761d7553afba3",
    },
    Vector {
        algo: Algo::AEGIS_256_256,
        key: "1001000000000000000000000000000000000000000000000000000000000000",
        iv: "1000020000000000000000000000000000000000000000000000000000000000",
        aad: "",
        plaintext: "",
        ciphertext: "",
        tag: "6a348c930adbd654896e1666aad67de989ea75ebaa2b82fb588977b1ffec864a",
    },
    Vector {
        algo: Algo::AEGIS_256,
        key: "1001000000000000000000000000000000000000000000000000000000000000",
        iv: "1000020000000000000000000000000000000000000000000000000000000000",
        aad: "0001020304050607",
        plaintext: "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f",
        ciphertext: "f373079ed84b2709faee373584585d60accd191db310ef5d8b11833df9dec711",
        tag: "8d86f91ee606e9ff26a01b64ccbdd91d",
    },
    Vector {
        algo: Algo::AEGIS_256_256,
        key: "1001000000000000000000000000000000000000000000000000000000000000",
        iv: "1000020000000000000000000000000000000000000000000000000000000000",
        aad: "0001020304050607",
        plaintext: "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f",
        ciphertext: "f373079ed84b2709faee373584585d60accd191db310ef5d8b11833df9dec711",
        tag: "b7d28d0c3c0ebd409fd22b44160503073a547412da0854bfb9723020dab8da1a",
    },
    Vector {
        algo: Algo::AEGIS_256,
        key: "1001000000000000000000000000000000000000000000000000000000000000",
        iv: "1000020000000000000000000000000000000000000000000000000000000000",
        aad: "0001020304050607",
        plaintext: "000102030405060708090a0b0c0d",
        ciphertext: "f373079ed84b2709faee37358458",
        tag: "c60b9c2d33ceb058f96e6dd03c215652",
    },
    Vector {
        algo: Algo::AEGIS_256_256,
        key: "1001000000000000000000000000000000000000000000000000000000000000",
        iv: "1000020000000000000000000000000000000000000000000000000000000000",
        aad: "0001020304050607",
        plaintext: "000102030405060708090a0b0c0d",
        ciphertext: "f373079ed84b2709faee37358458",
        tag: "8c1cc703c81281bee3f6d9966e14948b4a175b2efbdc31e61a98b4465235c2d9",
    },
    Vector {
        algo: Algo::AEGIS_256,
        key: "1001000000000000000000000000000000000000000000000000000000000000",
        iv: "1000020000000000000000000000000000000000000000000000000000000000",
        aad: "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20212223242526272829",
        plaintext: "101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f3031323334353637",
        ciphertext: "57754a7d09963e7c787583a2e7b859bb24fa1e04d49fd550b2511a358e3bca252a9b1b8b30cc4a67",
        tag: "ab8a7d53fd0e98d727accca94925e128",
    },
    Vector {
        algo: Algo::AEGIS_256_256,
        key: "1001000000000000000000000000000000000000000000000000000000000000",
        iv: "1000020000000000000000000000000000000000000000000000000000000000",
        aad: "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20212223242526272829",
        plaintext: "101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f3031323334353637",
        ciphertext: "57754a7d09963e7c787583a2e7b859bb24fa1e04d49fd550b2511a358e3bca252a9b1b8b30cc4a67",
        tag: "a3aca270c006094d71c20e6910b5161c0826df233d08919a566ec2c05990f734",
    },
    ];
}

#[test]
fn test_aegis() {
    let vectors = test_vectors();
    for v in vectors {
        let name = algo_name(v.algo);
        let key = decode_hex(v.key);
        let iv = decode_hex(v.iv);
        let aad = decode_hex(v.aad);
        let plaintext = decode_hex(v.plaintext);
        let ciphertext = decode_hex(v.ciphertext);
        let tag = decode_hex(v.tag);

        let impls = supported_aegis_impls();
        for impl_kind in impls {
            let mut ctx = Context::default();
            init(&mut ctx, &key, impl_kind);

            let mut tag_buf = vec![0u8; tag.len()];
            let mut dst = vec![0u8; plaintext.len()];
            seal(&mut ctx, &mut dst, &mut tag_buf, &iv, &aad, &plaintext);
            assert!(
                dst == ciphertext && tag_buf == tag,
                "{}/{:?}: Expected ({}, {}) for seal({}, {}, {}, {}), but got ({}, {}) instead",
                name,
                impl_kind,
                v.ciphertext,
                v.tag,
                v.key,
                v.iv,
                v.aad,
                v.plaintext,
                encode_hex(&dst),
                encode_hex(&tag_buf)
            );

            let mut opened = vec![0u8; ciphertext.len()];
            let ok = open(&mut ctx, &mut opened, &iv, &aad, &ciphertext, &tag);
            assert!(
                ok && opened == plaintext,
                "{}/{:?}: Expected ({}, true) for open({}, {}, {}, {}, {}), but got ({}, {}) instead",
                name,
                impl_kind,
                v.plaintext,
                v.key,
                v.iv,
                v.aad,
                v.ciphertext,
                v.tag,
                encode_hex(&opened),
                ok
            );

            let mut bad_tag = tag.clone();
            bad_tag[0] ^= 0xa5;
            let mut bad_dst = vec![0u8; ciphertext.len()];
            let ok = open(&mut ctx, &mut bad_dst, &iv, &aad, &ciphertext, &bad_tag);
            assert!(
                !ok,
                "{}/{:?}: Expected false for open(bad_tag, aad, ciphertext)",
                name, impl_kind
            );
            let mut zi = 0usize;
            while zi < bad_dst.len() {
                assert!(
                    bad_dst[zi] == 0,
                    "{}/{:?}: failed open did not zero dst[{}]",
                    name,
                    impl_kind,
                    zi
                );
                zi += 1;
            }

            if ciphertext.len() > 0 {
                let mut bad_ct = ciphertext.clone();
                bad_ct[0] ^= 0xa5;
                let mut bad_dst = vec![0u8; ciphertext.len()];
                let ok = open(&mut ctx, &mut bad_dst, &iv, &aad, &bad_ct, &tag);
                assert!(
                    !ok,
                    "{}/{:?}: Expected false for open(tag, aad, bad_ciphertext)",
                    name, impl_kind
                );
            }

            if aad.len() > 0 {
                let mut bad_aad = aad.clone();
                bad_aad[0] ^= 0xa5;
                let mut bad_dst = vec![0u8; ciphertext.len()];
                let ok = open(&mut ctx, &mut bad_dst, &iv, &bad_aad, &ciphertext, &tag);
                assert!(
                    !ok,
                    "{}/{:?}: Expected false for open(tag, bad_aad, ciphertext)",
                    name, impl_kind
                );
            }

            reset(&mut ctx);
        }
    }
    return;
}

#[test]
fn test_aegis_constants() {
    assert!(KEY_SIZE_128L == 16, "KEY_SIZE_128L");
    assert!(KEY_SIZE_256 == 32, "KEY_SIZE_256");
    assert!(IV_SIZE_128L == 16, "IV_SIZE_128L");
    assert!(IV_SIZE_256 == 32, "IV_SIZE_256");
    assert!(TAG_SIZE_128 == 16, "TAG_SIZE_128");
    assert!(TAG_SIZE_256 == 32, "TAG_SIZE_256");
    assert!(!is_hardware_accelerated(), "portable-only implementation");
    return;
}
