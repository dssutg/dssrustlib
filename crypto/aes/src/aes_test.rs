// - The incremental CTR digest test keeps its exact expected digest; SHA-512/256 is implemented locally in this test module because crates are standalone.

use crate::aes::*;

#[derive(Clone, Copy)]
struct Ecb_Vector {
    key: &'static str,
    plaintext: &'static str,
    ciphertext: &'static str,
}

#[derive(Clone, Copy)]
struct Ctr_Vector {
    key: &'static str,
    iv: &'static str,
    plaintext: &'static str,
    ciphertext: &'static str,
}

#[derive(Clone, Copy)]
struct Iv_Case {
    iv: &'static str,
    is_le64: bool,
}

#[derive(Clone, Copy)]
enum Gcm_Algo {
    AES_GCM_128,
    AES_GCM_192,
    AES_GCM_256,
}

#[derive(Clone, Copy)]
struct Gcm_Vector {
    algo: Gcm_Algo,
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
    let n = bytes.len() / 2;
    let mut out = Vec::with_capacity(n);
    let mut i = 0usize;
    while i < bytes.len() {
        let hi = hex_value(bytes[i]);
        let lo = hex_value(bytes[i + 1]);
        out.push((hi << 4) | lo);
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

fn supported_aes_impls() -> Vec<Implementation> {
    let mut impls = Vec::with_capacity(2);
    impls.push(Implementation::Portable);
    if is_hardware_accelerated() {
        impls.push(Implementation::Hardware);
    }
    return impls;
}

fn ecb_vectors() -> [Ecb_Vector; 12] {
    return [
        Ecb_Vector {
            key: "2b7e151628aed2a6abf7158809cf4f3c",
            plaintext: "6bc1bee22e409f96e93d7e117393172a",
            ciphertext: "3ad77bb40d7a3660a89ecaf32466ef97",
        },
        Ecb_Vector {
            key: "2b7e151628aed2a6abf7158809cf4f3c",
            plaintext: "ae2d8a571e03ac9c9eb76fac45af8e51",
            ciphertext: "f5d3d58503b9699de785895a96fdbaaf",
        },
        Ecb_Vector {
            key: "2b7e151628aed2a6abf7158809cf4f3c",
            plaintext: "30c81c46a35ce411e5fbc1191a0a52ef",
            ciphertext: "43b1cd7f598ece23881b00e3ed030688",
        },
        Ecb_Vector {
            key: "2b7e151628aed2a6abf7158809cf4f3c",
            plaintext: "f69f2445df4f9b17ad2b417be66c3710",
            ciphertext: "7b0c785e27e8ad3f8223207104725dd4",
        },
        Ecb_Vector {
            key: "8e73b0f7da0e6452c810f32b809079e562f8ead2522c6b7b",
            plaintext: "6bc1bee22e409f96e93d7e117393172a",
            ciphertext: "bd334f1d6e45f25ff712a214571fa5cc",
        },
        Ecb_Vector {
            key: "8e73b0f7da0e6452c810f32b809079e562f8ead2522c6b7b",
            plaintext: "ae2d8a571e03ac9c9eb76fac45af8e51",
            ciphertext: "974104846d0ad3ad7734ecb3ecee4eef",
        },
        Ecb_Vector {
            key: "8e73b0f7da0e6452c810f32b809079e562f8ead2522c6b7b",
            plaintext: "30c81c46a35ce411e5fbc1191a0a52ef",
            ciphertext: "ef7afd2270e2e60adce0ba2face6444e",
        },
        Ecb_Vector {
            key: "8e73b0f7da0e6452c810f32b809079e562f8ead2522c6b7b",
            plaintext: "f69f2445df4f9b17ad2b417be66c3710",
            ciphertext: "9a4b41ba738d6c72fb16691603c18e0e",
        },
        Ecb_Vector {
            key: "603deb1015ca71be2b73aef0857d77811f352c073b6108d72d9810a30914dff4",
            plaintext: "6bc1bee22e409f96e93d7e117393172a",
            ciphertext: "f3eed1bdb5d2a03c064b5a7e3db181f8",
        },
        Ecb_Vector {
            key: "603deb1015ca71be2b73aef0857d77811f352c073b6108d72d9810a30914dff4",
            plaintext: "ae2d8a571e03ac9c9eb76fac45af8e51",
            ciphertext: "591ccb10d410ed26dc5ba74a31362870",
        },
        Ecb_Vector {
            key: "603deb1015ca71be2b73aef0857d77811f352c073b6108d72d9810a30914dff4",
            plaintext: "30c81c46a35ce411e5fbc1191a0a52ef",
            ciphertext: "b6ed21b99ca6f4f9f153e7b1beafed1d",
        },
        Ecb_Vector {
            key: "603deb1015ca71be2b73aef0857d77811f352c073b6108d72d9810a30914dff4",
            plaintext: "f69f2445df4f9b17ad2b417be66c3710",
            ciphertext: "23304b7a39f9f3ff067d8d8f9e24ecc7",
        },
    ];
}

fn ctr_vectors() -> [Ctr_Vector; 3] {
    return [
        Ctr_Vector {
            key: "2b7e151628aed2a6abf7158809cf4f3c",
            iv: "f0f1f2f3f4f5f6f7f8f9fafbfcfdfeff",
            plaintext: "6bc1bee22e409f96e93d7e117393172aae2d8a571e03ac9c9eb76fac45af8e5130c81c46a35ce411e5fbc1191a0a52eff69f2445df4f9b17ad2b417be66c3710",
            ciphertext: "874d6191b620e3261bef6864990db6ce9806f66b7970fdff8617187bb9fffdff5ae4df3edbd5d35e5b4f09020db03eab1e031dda2fbe03d1792170a0f3009cee",
        },
        Ctr_Vector {
            key: "8e73b0f7da0e6452c810f32b809079e562f8ead2522c6b7b",
            iv: "f0f1f2f3f4f5f6f7f8f9fafbfcfdfeff",
            plaintext: "6bc1bee22e409f96e93d7e117393172aae2d8a571e03ac9c9eb76fac45af8e5130c81c46a35ce411e5fbc1191a0a52eff69f2445df4f9b17ad2b417be66c3710",
            ciphertext: "1abc932417521ca24f2b0459fe7e6e0b090339ec0aa6faefd5ccc2c6f4ce8e941e36b26bd1ebc670d1bd1d665620abf74f78a7f6d29809585a97daec58c6b050",
        },
        Ctr_Vector {
            key: "603deb1015ca71be2b73aef0857d77811f352c073b6108d72d9810a30914dff4",
            iv: "f0f1f2f3f4f5f6f7f8f9fafbfcfdfeff",
            plaintext: "6bc1bee22e409f96e93d7e117393172aae2d8a571e03ac9c9eb76fac45af8e5130c81c46a35ce411e5fbc1191a0a52eff69f2445df4f9b17ad2b417be66c3710",
            ciphertext: "601ec313775789a5b7a7f504bbf3d228f443e3ca4d62b59aca84e990cacaf5c52b0930daa23de94ce87017ba2d84988ddfc9c58db67aada613c2dd08457941a6",
        },
    ];
}

fn gcm_vectors() -> [Gcm_Vector; 18] {
    return [
    Gcm_Vector {
        algo: Gcm_Algo::AES_GCM_128,
        key: "00000000000000000000000000000000",
        iv: "000000000000000000000000",
        aad: "",
        plaintext: "",
        ciphertext: "",
        tag: "58e2fccefa7e3061367f1d57a4e7455a",
    },
    Gcm_Vector {
        algo: Gcm_Algo::AES_GCM_128,
        key: "00000000000000000000000000000000",
        iv: "000000000000000000000000",
        aad: "",
        plaintext: "00000000000000000000000000000000",
        ciphertext: "0388dace60b6a392f328c2b971b2fe78",
        tag: "ab6e47d42cec13bdf53a67b21257bddf",
    },
    Gcm_Vector {
        algo: Gcm_Algo::AES_GCM_128,
        key: "feffe9928665731c6d6a8f9467308308",
        iv: "cafebabefacedbaddecaf888",
        aad: "",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b391aafd255",
        ciphertext: "42831ec2217774244b7221b784d0d49ce3aa212f2c02a4e035c17e2329aca12e21d514b25466931c7d8f6a5aac84aa051ba30b396a0aac973d58e091473f5985",
        tag: "4d5c2af327cd64a62cf35abd2ba6fab4",
    },
    Gcm_Vector {
        algo: Gcm_Algo::AES_GCM_128,
        key: "feffe9928665731c6d6a8f9467308308",
        iv: "cafebabefacedbaddecaf888",
        aad: "feedfacedeadbeeffeedfacedeadbeefabaddad2",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39",
        ciphertext: "42831ec2217774244b7221b784d0d49ce3aa212f2c02a4e035c17e2329aca12e21d514b25466931c7d8f6a5aac84aa051ba30b396a0aac973d58e091",
        tag: "5bc94fbc3221a5db94fae95ae7121a47",
    },
    Gcm_Vector {
        algo: Gcm_Algo::AES_GCM_128,
        key: "feffe9928665731c6d6a8f9467308308",
        iv: "cafebabefacedbad",
        aad: "feedfacedeadbeeffeedfacedeadbeefabaddad2",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39",
        ciphertext: "61353b4c2806934a777ff51fa22a4755699b2a714fcdc6f83766e5f97b6c742373806900e49f24b22b097544d4896b424989b5e1ebac0f07c23f4598",
        tag: "3612d2e79e3b0785561be14aaca2fccb",
    },
    Gcm_Vector {
        algo: Gcm_Algo::AES_GCM_128,
        key: "feffe9928665731c6d6a8f9467308308",
        iv: "9313225df88406e555909c5aff5269aa6a7a9538534f7da1e4c303d2a318a728c3c0c95156809539fcf0e2429a6b525416aedbf5a0de6a57a637b39b",
        aad: "feedfacedeadbeeffeedfacedeadbeefabaddad2",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39",
        ciphertext: "8ce24998625615b603a033aca13fb894be9112a5c3a211a8ba262a3cca7e2ca701e4a9a4fba43c90ccdcb281d48c7c6fd62875d2aca417034c34aee5",
        tag: "619cc5aefffe0bfa462af43c1699d050",
    },
    Gcm_Vector {
        algo: Gcm_Algo::AES_GCM_192,
        key: "000000000000000000000000000000000000000000000000",
        iv: "000000000000000000000000",
        aad: "",
        plaintext: "",
        ciphertext: "",
        tag: "cd33b28ac773f74ba00ed1f312572435",
    },
    Gcm_Vector {
        algo: Gcm_Algo::AES_GCM_192,
        key: "000000000000000000000000000000000000000000000000",
        iv: "000000000000000000000000",
        aad: "",
        plaintext: "00000000000000000000000000000000",
        ciphertext: "98e7247c07f0fe411c267e4384b0f600",
        tag: "2ff58d80033927ab8ef4d4587514f0fb",
    },
    Gcm_Vector {
        algo: Gcm_Algo::AES_GCM_192,
        key: "feffe9928665731c6d6a8f9467308308feffe9928665731c",
        iv: "cafebabefacedbaddecaf888",
        aad: "",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b391aafd255",
        ciphertext: "3980ca0b3c00e841eb06fac4872a2757859e1ceaa6efd984628593b40ca1e19c7d773d00c144c525ac619d18c84a3f4718e2448b2fe324d9ccda2710acade256",
        tag: "9924a7c8587336bfb118024db8674a14",
    },
    Gcm_Vector {
        algo: Gcm_Algo::AES_GCM_192,
        key: "feffe9928665731c6d6a8f9467308308feffe9928665731c",
        iv: "cafebabefacedbaddecaf888",
        aad: "feedfacedeadbeeffeedfacedeadbeefabaddad2",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39",
        ciphertext: "3980ca0b3c00e841eb06fac4872a2757859e1ceaa6efd984628593b40ca1e19c7d773d00c144c525ac619d18c84a3f4718e2448b2fe324d9ccda2710",
        tag: "2519498e80f1478f37ba55bd6d27618c",
    },
    Gcm_Vector {
        algo: Gcm_Algo::AES_GCM_192,
        key: "feffe9928665731c6d6a8f9467308308feffe9928665731c",
        iv: "cafebabefacedbad",
        aad: "feedfacedeadbeeffeedfacedeadbeefabaddad2",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39",
        ciphertext: "0f10f599ae14a154ed24b36e25324db8c566632ef2bbb34f8347280fc4507057fddc29df9a471f75c66541d4d4dad1c9e93a19a58e8b473fa0f062f7",
        tag: "65dcc57fcf623a24094fcca40d3533f8",
    },
    Gcm_Vector {
        algo: Gcm_Algo::AES_GCM_192,
        key: "feffe9928665731c6d6a8f9467308308feffe9928665731c",
        iv: "9313225df88406e555909c5aff5269aa6a7a9538534f7da1e4c303d2a318a728c3c0c95156809539fcf0e2429a6b525416aedbf5a0de6a57a637b39b",
        aad: "feedfacedeadbeeffeedfacedeadbeefabaddad2",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39",
        ciphertext: "d27e88681ce3243c4830165a8fdcf9ff1de9a1d8e6b447ef6ef7b79828666e4581e79012af34ddd9e2f037589b292db3e67c036745fa22e7e9b7373b",
        tag: "dcf566ff291c25bbb8568fc3d376a6d9",
    },
    Gcm_Vector {
        algo: Gcm_Algo::AES_GCM_256,
        key: "0000000000000000000000000000000000000000000000000000000000000000",
        iv: "000000000000000000000000",
        aad: "",
        plaintext: "",
        ciphertext: "",
        tag: "530f8afbc74536b9a963b4f1c4cb738b",
    },
    Gcm_Vector {
        algo: Gcm_Algo::AES_GCM_256,
        key: "0000000000000000000000000000000000000000000000000000000000000000",
        iv: "000000000000000000000000",
        aad: "",
        plaintext: "00000000000000000000000000000000",
        ciphertext: "cea7403d4d606b6e074ec5d3baf39d18",
        tag: "d0d1c8a799996bf0265b98b5d48ab919",
    },
    Gcm_Vector {
        algo: Gcm_Algo::AES_GCM_256,
        key: "feffe9928665731c6d6a8f9467308308feffe9928665731c6d6a8f9467308308",
        iv: "cafebabefacedbaddecaf888",
        aad: "",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b391aafd255",
        ciphertext: "522dc1f099567d07f47f37a32a84427d643a8cdcbfe5c0c97598a2bd2555d1aa8cb08e48590dbb3da7b08b1056828838c5f61e6393ba7a0abcc9f662898015ad",
        tag: "b094dac5d93471bdec1a502270e3cc6c",
    },
    Gcm_Vector {
        algo: Gcm_Algo::AES_GCM_256,
        key: "feffe9928665731c6d6a8f9467308308feffe9928665731c6d6a8f9467308308",
        iv: "cafebabefacedbaddecaf888",
        aad: "feedfacedeadbeeffeedfacedeadbeefabaddad2",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39",
        ciphertext: "522dc1f099567d07f47f37a32a84427d643a8cdcbfe5c0c97598a2bd2555d1aa8cb08e48590dbb3da7b08b1056828838c5f61e6393ba7a0abcc9f662",
        tag: "76fc6ece0f4e1768cddf8853bb2d551b",
    },
    Gcm_Vector {
        algo: Gcm_Algo::AES_GCM_256,
        key: "feffe9928665731c6d6a8f9467308308feffe9928665731c6d6a8f9467308308",
        iv: "cafebabefacedbad",
        aad: "feedfacedeadbeeffeedfacedeadbeefabaddad2",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39",
        ciphertext: "c3762df1ca787d32ae47c13bf19844cbaf1ae14d0b976afac52ff7d79bba9de0feb582d33934a4f0954cc2363bc73f7862ac430e64abe499f47c9b1f",
        tag: "3a337dbf46a792c45e454913fe2ea8f2",
    },
    Gcm_Vector {
        algo: Gcm_Algo::AES_GCM_256,
        key: "feffe9928665731c6d6a8f9467308308feffe9928665731c6d6a8f9467308308",
        iv: "9313225df88406e555909c5aff5269aa6a7a9538534f7da1e4c303d2a318a728c3c0c95156809539fcf0e2429a6b525416aedbf5a0de6a57a637b39b",
        aad: "feedfacedeadbeeffeedfacedeadbeefabaddad2",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39",
        ciphertext: "5a8def2f0c9e53f1f75d7853659e2a20eeb2b22aafde6419a058ab4f6f746bf40fc0c3b780f244452da3ebf1c5d82cdea2418997200ef82e44ae7e3f",
        tag: "a44a8266ee1c8eb0c8b5d4cf5ae9f19a",
    },
    ];
}

#[test]
fn test_aes() {
    let impls = supported_aes_impls();
    for impl_kind in impls {
        test_aes_ecb(impl_kind);
        test_aes_ctr(impl_kind);
    }
    return;
}

fn test_aes_ecb(impl_kind: Implementation) {
    let vectors = ecb_vectors();
    for v in vectors {
        let key = decode_hex(v.key);
        let plaintext = decode_hex(v.plaintext);
        let ciphertext = decode_hex(v.ciphertext);

        let mut ctx = Context_ECB::default();
        let mut dst = [0u8; BLOCK_SIZE];
        init_ecb(&mut ctx, &key, impl_kind);

        encrypt_ecb(&mut ctx, &mut dst, &plaintext);
        let got = encode_hex(&dst);
        assert!(
            got == v.ciphertext,
            "AES-ECB/{:?}: Expected: {} for encrypt({}, {}), but got {} instead",
            impl_kind,
            v.ciphertext,
            v.key,
            v.plaintext,
            got
        );

        decrypt_ecb(&mut ctx, &mut dst, &ciphertext);
        let got = encode_hex(&dst);
        assert!(
            got == v.plaintext,
            "AES-ECB/{:?}: Expected: {} for decrypt({}, {}), but got {} instead",
            impl_kind,
            v.plaintext,
            v.key,
            v.ciphertext,
            got
        );
    }
    return;
}

fn test_aes_ctr(impl_kind: Implementation) {
    let vectors = ctr_vectors();
    for v in vectors {
        let key = decode_hex(v.key);
        let iv = decode_hex(v.iv);
        let plaintext = decode_hex(v.plaintext);
        let ciphertext = decode_hex(v.ciphertext);
        let mut dst = vec![0u8; ciphertext.len()];

        let mut ctx = Context_CTR::default();
        init_ctr(&mut ctx, &key, &iv, impl_kind);
        xor_bytes_ctr(&mut ctx, &mut dst, &plaintext);
        let got = encode_hex(&dst);
        assert!(
            got == v.ciphertext,
            "AES-CTR/{:?}: Expected: {} for encrypt({}, {}, {}), but got {} instead",
            impl_kind,
            v.ciphertext,
            v.key,
            v.iv,
            v.plaintext,
            got
        );
    }

    // Incrementally read 1, 2, 3, ..., 2048 bytes of keystream, and compare the SHA-512/256 digest with a known value.
    let mut tmp = vec![0u8; 2048];
    let mut ctx = Context_CTR::default();
    let key = [0u8; KEY_SIZE_256];
    let iv = [0u8; CTR_IV_SIZE];
    init_ctr(&mut ctx, &key, &iv, impl_kind);

    let mut h = Sha512_256::new();
    let mut i = 1usize;
    while i <= 2048 {
        keystream_bytes_ctr(&mut ctx, &mut tmp[0..i]);
        h.update(&tmp[0..i]);
        i += 1;
    }
    let digest = h.finalize();
    let digest_str = encode_hex(&digest);
    let expected = "b5ba4e7d6e3d1ff2bb54387fc1528573a6b351610ce7bcc80b00da089f4b1bf0";
    assert!(
        digest_str == expected,
        "AES-CTR/{:?}: Expected {} for keystream digest, but got {} instead",
        impl_kind,
        expected,
        digest_str
    );
    return;
}

#[test]
fn test_aes_ctr_counters() {
    let impls = supported_aes_impls();
    let key_sizes = [KEY_SIZE_128, KEY_SIZE_192, KEY_SIZE_256];
    let lengths = [
        0usize, 1, 15, 16, 17, 63, 64, 255, 256, 257, 511, 512, 1000, 4101,
    ];
    let chunk_sizes = [1usize, 7, 16, 33, 255, 256, 300];
    let ivs = [
        Iv_Case {
            iv: "00000000000000000000000000000000",
            is_le64: false,
        },
        Iv_Case {
            iv: "0102030405060708ffffffffffffffeb",
            is_le64: false,
        },
        Iv_Case {
            iv: "ffffffffffffffffffffffffffffffeb",
            is_le64: false,
        },
        Iv_Case {
            iv: "00000000000000000000000000000000",
            is_le64: true,
        },
        Iv_Case {
            iv: "01000000000000000000000000000000",
            is_le64: true,
        },
        Iv_Case {
            iv: "ebffffffffffffff0123456789abcdef",
            is_le64: true,
        },
    ];

    let max_len = lengths[lengths.len() - 1];
    let mut src = vec![0u8; max_len];
    let mut i = 0usize;
    while i < max_len {
        src[i] = (i * 31 + 7) as u8;
        i += 1;
    }
    let mut expected = vec![0u8; max_len];
    let mut dst = vec![0u8; max_len];
    let zeroes = vec![0u8; max_len];

    for impl_kind in impls {
        for key_size in key_sizes {
            let mut key = [0u8; KEY_SIZE_256];
            let mut bi = 0usize;
            while bi < key.len() {
                key[bi] = (bi * 17 + key_size) as u8;
                bi += 1;
            }
            for v in ivs {
                let iv = decode_hex(v.iv);
                for n in lengths {
                    let mut ctx = Context_CTR::default();

                    ctr_reference(
                        &mut expected[0..n],
                        &src[0..n],
                        &key[0..key_size],
                        &iv,
                        v.is_le64,
                    );
                    init_ctr_counter(&mut ctx, &key[0..key_size], &iv, v.is_le64, impl_kind);
                    xor_bytes_ctr(&mut ctx, &mut dst[0..n], &src[0..n]);
                    assert!(
                        dst[0..n] == expected[0..n],
                        "AES-CTR/{:?}: one-shot mismatch, key {}, iv {}, le64 {}, length {}",
                        impl_kind,
                        key_size,
                        v.iv,
                        v.is_le64,
                        n
                    );

                    for chunk in chunk_sizes {
                        init_ctr_counter(&mut ctx, &key[0..key_size], &iv, v.is_le64, impl_kind);
                        let mut off = 0usize;
                        while off < n {
                            let end = if off + chunk < n { off + chunk } else { n };
                            xor_bytes_ctr(&mut ctx, &mut dst[off..end], &src[off..end]);
                            off += chunk;
                        }
                        assert!(
                            dst[0..n] == expected[0..n],
                            "AES-CTR/{:?}: chunked mismatch, key {}, iv {}, le64 {}, length {}, chunk {}",
                            impl_kind,
                            key_size,
                            v.iv,
                            v.is_le64,
                            n,
                            chunk
                        );
                    }

                    dst[0..n].copy_from_slice(&src[0..n]);
                    init_ctr_counter(&mut ctx, &key[0..key_size], &iv, v.is_le64, impl_kind);
                    xor_bytes_ctr_inplace(&mut ctx, &mut dst[0..n]);
                    assert!(
                        dst[0..n] == expected[0..n],
                        "AES-CTR/{:?}: in-place mismatch, key {}, iv {}, le64 {}, length {}",
                        impl_kind,
                        key_size,
                        v.iv,
                        v.is_le64,
                        n
                    );

                    ctr_reference(
                        &mut expected[0..n],
                        &zeroes[0..n],
                        &key[0..key_size],
                        &iv,
                        v.is_le64,
                    );
                    init_ctr_counter(&mut ctx, &key[0..key_size], &iv, v.is_le64, impl_kind);
                    keystream_bytes_ctr(&mut ctx, &mut dst[0..n]);
                    assert!(
                        dst[0..n] == expected[0..n],
                        "AES-CTR/{:?}: keystream mismatch, key {}, iv {}, le64 {}, length {}",
                        impl_kind,
                        key_size,
                        v.iv,
                        v.is_le64,
                        n
                    );

                    reset_ctr(&mut ctx);
                }
            }
        }
    }
    return;
}

fn init_ctr_counter(
    ctx: &mut Context_CTR,
    key: &[u8],
    iv: &[u8],
    is_le64: bool,
    impl_kind: Implementation,
) {
    if is_le64 {
        init_ctr_le64(ctx, key, iv, impl_kind);
    } else {
        init_ctr(ctx, key, iv, impl_kind);
    }
    return;
}

fn ctr_reference(dst: &mut [u8], src: &[u8], key: &[u8], iv: &[u8], is_le64: bool) {
    let mut ecb = Context_ECB::default();
    init_ecb(&mut ecb, key, Implementation::Portable);

    let mut hi = 0u64;
    let lo: u64;
    if is_le64 {
        lo = get_u64le_local(&iv[0..8]);
    } else {
        hi = get_u64be_local(&iv[0..8]);
        lo = get_u64be_local(&iv[8..16]);
    }

    let mut ctr_lo = lo;
    let mut off = 0usize;
    while off < src.len() {
        let mut blk = [0u8; BLOCK_SIZE];
        let mut ks = [0u8; BLOCK_SIZE];
        if is_le64 {
            put_u64le_local(&mut blk[0..8], ctr_lo);
            blk[8..16].copy_from_slice(&iv[8..16]);
            ctr_lo = ctr_lo.wrapping_add(1);
        } else {
            put_u64be_local(&mut blk[0..8], hi);
            put_u64be_local(&mut blk[8..16], ctr_lo);
            if ctr_lo == u64::MAX {
                hi = hi.wrapping_add(1);
            }
            ctr_lo = ctr_lo.wrapping_add(1);
        }
        encrypt_ecb(&mut ecb, &mut ks, &blk);
        let remain = src.len() - off;
        let n = if remain < BLOCK_SIZE {
            remain
        } else {
            BLOCK_SIZE
        };
        let mut i = 0usize;
        while i < n {
            dst[off + i] = src[off + i] ^ ks[i];
            i += 1;
        }
        off += BLOCK_SIZE;
    }
    reset_ecb(&mut ecb);
    return;
}

fn get_u64le_local(data: &[u8]) -> u64 {
    let mut v = 0u64;
    let mut i = 0usize;
    while i < 8 {
        v |= (data[i] as u64) << (i * 8);
        i += 1;
    }
    return v;
}

fn get_u64be_local(data: &[u8]) -> u64 {
    let mut v = 0u64;
    let mut i = 0usize;
    while i < 8 {
        v = (v << 8) | (data[i] as u64);
        i += 1;
    }
    return v;
}

fn put_u64le_local(data: &mut [u8], v: u64) {
    let mut i = 0usize;
    while i < 8 {
        data[i] = ((v >> (i * 8)) & 0xff) as u8;
        i += 1;
    }
    return;
}

fn put_u64be_local(data: &mut [u8], v: u64) {
    let mut i = 0usize;
    while i < 8 {
        data[7 - i] = ((v >> (i * 8)) & 0xff) as u8;
        i += 1;
    }
    return;
}

#[test]
fn test_aes_gcm() {
    let impls = supported_aes_impls();
    let vectors = gcm_vectors();
    for impl_kind in impls {
        for v in vectors {
            let key = decode_hex(v.key);
            let iv = decode_hex(v.iv);
            let aad = decode_hex(v.aad);
            let plaintext = decode_hex(v.plaintext);
            let ciphertext = decode_hex(v.ciphertext);
            let tag = decode_hex(v.tag);

            let algo_name = match v.algo {
                Gcm_Algo::AES_GCM_128 => "AES-GCM-128",
                Gcm_Algo::AES_GCM_192 => "AES-GCM-192",
                Gcm_Algo::AES_GCM_256 => "AES-GCM-256",
            };

            let mut ctx = Context_GCM::default();
            init_gcm(&mut ctx, &key, impl_kind);

            let mut dst = vec![0u8; plaintext.len()];
            let mut tag_buf = vec![0u8; GCM_TAG_SIZE];
            seal_gcm(&mut ctx, &mut dst, &mut tag_buf, &iv, &aad, &plaintext);
            assert!(
                dst == ciphertext && tag_buf == tag,
                "{}/{:?}: seal expected ({}, {}), got ({}, {})",
                algo_name,
                impl_kind,
                v.ciphertext,
                v.tag,
                encode_hex(&dst),
                encode_hex(&tag_buf)
            );

            let mut opened = vec![0u8; ciphertext.len()];
            let ok = open_gcm(&mut ctx, &mut opened, &iv, &aad, &ciphertext, &tag);
            assert!(
                ok && opened == plaintext,
                "{}/{:?}: open expected ({}, true), got ({}, {})",
                algo_name,
                impl_kind,
                v.plaintext,
                encode_hex(&opened),
                ok
            );

            let mut bad_tag = tag.clone();
            bad_tag[0] ^= 0xa5;
            let mut bad_dst = vec![0u8; ciphertext.len()];
            let ok = open_gcm(&mut ctx, &mut bad_dst, &iv, &aad, &ciphertext, &bad_tag);
            assert!(
                !ok,
                "{}/{:?}: expected false for open(bad_tag, aad, ciphertext)",
                algo_name, impl_kind
            );
            let mut zi = 0usize;
            while zi < bad_dst.len() {
                assert!(
                    bad_dst[zi] == 0,
                    "{}/{:?}: failed open did not zero dst[{}]",
                    algo_name,
                    impl_kind,
                    zi
                );
                zi += 1;
            }

            if ciphertext.len() > 0 {
                let mut bad_ct = ciphertext.clone();
                bad_ct[0] ^= 0xa5;
                let mut bad_dst = vec![0u8; ciphertext.len()];
                let ok = open_gcm(&mut ctx, &mut bad_dst, &iv, &aad, &bad_ct, &tag);
                assert!(
                    !ok,
                    "{}/{:?}: expected false for open(tag, aad, bad_ciphertext)",
                    algo_name, impl_kind
                );
            }

            if aad.len() > 0 {
                let mut bad_aad = aad.clone();
                bad_aad[0] ^= 0xa5;
                let mut bad_dst = vec![0u8; ciphertext.len()];
                let ok = open_gcm(&mut ctx, &mut bad_dst, &iv, &bad_aad, &ciphertext, &tag);
                assert!(
                    !ok,
                    "{}/{:?}: expected false for open(tag, bad_aad, ciphertext)",
                    algo_name, impl_kind
                );
            }
            reset_gcm(&mut ctx);
        }
    }
    return;
}

// Local SHA-512/256 used only to check the incremental keystream digest.
const SHA512_K: [u64; 80] = [
    0x428a2f98d728ae22,
    0x7137449123ef65cd,
    0xb5c0fbcfec4d3b2f,
    0xe9b5dba58189dbbc,
    0x3956c25bf348b538,
    0x59f111f1b605d019,
    0x923f82a4af194f9b,
    0xab1c5ed5da6d8118,
    0xd807aa98a3030242,
    0x12835b0145706fbe,
    0x243185be4ee4b28c,
    0x550c7dc3d5ffb4e2,
    0x72be5d74f27b896f,
    0x80deb1fe3b1696b1,
    0x9bdc06a725c71235,
    0xc19bf174cf692694,
    0xe49b69c19ef14ad2,
    0xefbe4786384f25e3,
    0x0fc19dc68b8cd5b5,
    0x240ca1cc77ac9c65,
    0x2de92c6f592b0275,
    0x4a7484aa6ea6e483,
    0x5cb0a9dcbd41fbd4,
    0x76f988da831153b5,
    0x983e5152ee66dfab,
    0xa831c66d2db43210,
    0xb00327c898fb213f,
    0xbf597fc7beef0ee4,
    0xc6e00bf33da88fc2,
    0xd5a79147930aa725,
    0x06ca6351e003826f,
    0x142929670a0e6e70,
    0x27b70a8546d22ffc,
    0x2e1b21385c26c926,
    0x4d2c6dfc5ac42aed,
    0x53380d139d95b3df,
    0x650a73548baf63de,
    0x766a0abb3c77b2a8,
    0x81c2c92e47edaee6,
    0x92722c851482353b,
    0xa2bfe8a14cf10364,
    0xa81a664bbc423001,
    0xc24b8b70d0f89791,
    0xc76c51a30654be30,
    0xd192e819d6ef5218,
    0xd69906245565a910,
    0xf40e35855771202a,
    0x106aa07032bbd1b8,
    0x19a4c116b8d2d0c8,
    0x1e376c085141ab53,
    0x2748774cdf8eeb99,
    0x34b0bcb5e19b48a8,
    0x391c0cb3c5c95a63,
    0x4ed8aa4ae3418acb,
    0x5b9cca4f7763e373,
    0x682e6ff3d6b2b8a3,
    0x748f82ee5defb2fc,
    0x78a5636f43172f60,
    0x84c87814a1f0ab72,
    0x8cc702081a6439ec,
    0x90befffa23631e28,
    0xa4506cebde82bde9,
    0xbef9a3f7b2c67915,
    0xc67178f2e372532b,
    0xca273eceea26619c,
    0xd186b8c721c0c207,
    0xeada7dd6cde0eb1e,
    0xf57d4f7fee6ed178,
    0x06f067aa72176fba,
    0x0a637dc5a2c898a6,
    0x113f9804bef90dae,
    0x1b710b35131c471b,
    0x28db77f523047d84,
    0x32caab7b40c72493,
    0x3c9ebe0a15c9bebc,
    0x431d67c49c100d4c,
    0x4cc5d4becb3e42b6,
    0x597f299cfc657e2a,
    0x5fcb6fab3ad6faec,
    0x6c44198c4a475817,
];

struct Sha512_256 {
    state: [u64; 8],
    buffer: [u8; 128],
    buffer_len: usize,
    total_len: u64,
}

impl Sha512_256 {
    fn new() -> Sha512_256 {
        return Sha512_256 {
            state: [
                0x22312194fc2bf72c,
                0x9f555fa3c84c64c2,
                0x2393b86b6f53b151,
                0x963877195940eabd,
                0x96283ee2a88effe3,
                0xbe5e1e2553863992,
                0x2b0199fc2c85b8aa,
                0x0eb72ddc81c52ca2,
            ],
            buffer: [0u8; 128],
            buffer_len: 0,
            total_len: 0,
        };
    }

    fn update(&mut self, data: &[u8]) {
        self.total_len += data.len() as u64;
        let mut off = 0usize;
        while off < data.len() {
            let take = if 128 - self.buffer_len < data.len() - off {
                128 - self.buffer_len
            } else {
                data.len() - off
            };
            self.buffer[self.buffer_len..self.buffer_len + take]
                .copy_from_slice(&data[off..off + take]);
            self.buffer_len += take;
            off += take;
            if self.buffer_len == 128 {
                sha512_compress(&mut self.state, &self.buffer);
                self.buffer_len = 0;
            }
        }
        return;
    }

    fn finalize(&mut self) -> [u8; 32] {
        let bit_len = self.total_len * 8;
        self.buffer[self.buffer_len] = 0x80;
        self.buffer_len += 1;
        if self.buffer_len > 112 {
            while self.buffer_len < 128 {
                self.buffer[self.buffer_len] = 0;
                self.buffer_len += 1;
            }
            sha512_compress(&mut self.state, &self.buffer);
            self.buffer_len = 0;
        }
        while self.buffer_len < 120 {
            self.buffer[self.buffer_len] = 0;
            self.buffer_len += 1;
        }
        let mut i = 0usize;
        while i < 8 {
            self.buffer[120 + i] = ((bit_len >> (56 - i * 8)) & 0xff) as u8;
            i += 1;
        }
        sha512_compress(&mut self.state, &self.buffer);

        let mut out = [0u8; 32];
        i = 0;
        while i < 4 {
            let v = self.state[i];
            let mut j = 0usize;
            while j < 8 {
                out[i * 8 + j] = ((v >> (56 - j * 8)) & 0xff) as u8;
                j += 1;
            }
            i += 1;
        }
        return out;
    }
}

fn rotr64(v: u64, n: u32) -> u64 {
    return (v >> n) | (v << (64 - n));
}

fn sha512_compress(state: &mut [u64; 8], block: &[u8; 128]) {
    let mut w = [0u64; 80];
    let mut i = 0usize;
    while i < 16 {
        let mut v = 0u64;
        let mut j = 0usize;
        while j < 8 {
            v = (v << 8) | (block[i * 8 + j] as u64);
            j += 1;
        }
        w[i] = v;
        i += 1;
    }
    i = 16;
    while i < 80 {
        let s0 = rotr64(w[i - 15], 1) ^ rotr64(w[i - 15], 8) ^ (w[i - 15] >> 7);
        let s1 = rotr64(w[i - 2], 19) ^ rotr64(w[i - 2], 61) ^ (w[i - 2] >> 6);
        w[i] = w[i - 16]
            .wrapping_add(s0)
            .wrapping_add(w[i - 7])
            .wrapping_add(s1);
        i += 1;
    }
    let mut a = state[0];
    let mut b = state[1];
    let mut c = state[2];
    let mut d = state[3];
    let mut e = state[4];
    let mut f = state[5];
    let mut g = state[6];
    let mut h = state[7];
    i = 0;
    while i < 80 {
        let s1 = rotr64(e, 14) ^ rotr64(e, 18) ^ rotr64(e, 41);
        let ch = (e & f) ^ ((!e) & g);
        let temp1 = h
            .wrapping_add(s1)
            .wrapping_add(ch)
            .wrapping_add(SHA512_K[i])
            .wrapping_add(w[i]);
        let s0 = rotr64(a, 28) ^ rotr64(a, 34) ^ rotr64(a, 39);
        let maj = (a & b) ^ (a & c) ^ (b & c);
        let temp2 = s0.wrapping_add(maj);
        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(temp1);
        d = c;
        c = b;
        b = a;
        a = temp1.wrapping_add(temp2);
        i += 1;
    }
    state[0] = state[0].wrapping_add(a);
    state[1] = state[1].wrapping_add(b);
    state[2] = state[2].wrapping_add(c);
    state[3] = state[3].wrapping_add(d);
    state[4] = state[4].wrapping_add(e);
    state[5] = state[5].wrapping_add(f);
    state[6] = state[6].wrapping_add(g);
    state[7] = state[7].wrapping_add(h);
    return;
}

#[derive(Clone, Copy)]
struct Cbc_Vector {
    key: &'static str,
    iv: &'static str,
    plaintext: &'static str,
    ciphertext: &'static str,
}

fn cbc_vectors() -> [Cbc_Vector; 3] {
    return [
        Cbc_Vector {
            key: "2b7e151628aed2a6abf7158809cf4f3c",
            iv: "000102030405060708090a0b0c0d0e0f",
            plaintext: "6bc1bee22e409f96e93d7e117393172aae2d8a571e03ac9c9eb76fac45af8e5130c81c46a35ce411e5fbc1191a0a52eff69f2445df4f9b17ad2b417be66c3710",
            ciphertext: "7649abac8119b246cee98e9b12e9197d5086cb9b507219ee95db113a917678b273bed6b8e3c1743b7116e69e222295163ff1caa1681fac09120eca307586e1a7",
        },
        Cbc_Vector {
            key: "8e73b0f7da0e6452c810f32b809079e562f8ead2522c6b7b",
            iv: "000102030405060708090a0b0c0d0e0f",
            plaintext: "6bc1bee22e409f96e93d7e117393172aae2d8a571e03ac9c9eb76fac45af8e5130c81c46a35ce411e5fbc1191a0a52eff69f2445df4f9b17ad2b417be66c3710",
            ciphertext: "4f021db243bc633d7178183a9fa071e8b4d9ada9ad7dedf4e5e738763f69145a571b242012fb7ae07fa9baac3df102e008b0e27988598881d920a9e64f5615cd",
        },
        Cbc_Vector {
            key: "603deb1015ca71be2b73aef0857d77811f352c073b6108d72d9810a30914dff4",
            iv: "000102030405060708090a0b0c0d0e0f",
            plaintext: "6bc1bee22e409f96e93d7e117393172aae2d8a571e03ac9c9eb76fac45af8e5130c81c46a35ce411e5fbc1191a0a52eff69f2445df4f9b17ad2b417be66c3710",
            ciphertext: "f58c4c04d6e5f1ba779eabfb5f7bfbd69cfc4e967edb808d679f777bc6702c7d39f23369a9d9bacfa530e26304231461b2eb05e2c39be9fcda6c19078c6a9d1b",
        },
    ];
}

#[test]
fn test_aes_cbc_vectors() {
    let impls = supported_aes_impls();
    let vectors = cbc_vectors();
    for impl_kind in impls {
        for v in vectors {
            let key = decode_hex(v.key);
            let iv = decode_hex(v.iv);
            let plaintext = decode_hex(v.plaintext);
            let ciphertext = decode_hex(v.ciphertext);

            let mut ctx = Context_CBC::default();
            init_cbc(&mut ctx, &key, &iv, impl_kind);
            let mut dst = vec![0u8; plaintext.len()];
            cbc_encrypt(&mut ctx, &mut dst, &plaintext, &iv);
            let got = encode_hex(&dst);
            assert!(
                got == v.ciphertext,
                "AES-CBC/{:?}: expected {}, got {}",
                impl_kind,
                v.ciphertext,
                got
            );

            init_cbc(&mut ctx, &key, &iv, impl_kind);
            let mut dec = vec![0u8; ciphertext.len()];
            cbc_decrypt(&mut ctx, &mut dec, &ciphertext, &iv);
            let got_pt = encode_hex(&dec);
            assert!(
                got_pt == v.plaintext,
                "AES-CBC/{:?}: decrypt expected {}, got {}",
                impl_kind,
                v.plaintext,
                got_pt
            );

            let split = 32usize;
            let mut chunked = vec![0u8; plaintext.len()];
            init_cbc(&mut ctx, &key, &iv, impl_kind);
            cbc_encrypt(&mut ctx, &mut chunked[0..split], &plaintext[0..split], &iv);
            cbc_encrypt_update(&mut ctx, &mut chunked[split..], &plaintext[split..]);
            assert!(
                chunked == ciphertext,
                "AES-CBC/{:?}: chunked ciphertext mismatch",
                impl_kind
            );

            let mut dec_chunked = vec![0u8; ciphertext.len()];
            init_cbc(&mut ctx, &key, &iv, impl_kind);
            cbc_decrypt(
                &mut ctx,
                &mut dec_chunked[0..split],
                &ciphertext[0..split],
                &iv,
            );
            cbc_decrypt_update(&mut ctx, &mut dec_chunked[split..], &ciphertext[split..]);
            assert!(
                dec_chunked == plaintext,
                "AES-CBC/{:?}: chunked plaintext mismatch",
                impl_kind
            );
            reset_cbc(&mut ctx);
        }
    }
    return;
}

fn expect_pkcs7_unpad(data: &[u8], block_size: usize, msg: &str) -> Vec<u8> {
    match pkcs7_unpad(data, block_size) {
        Some(value) => return value,
        None => panic!("{}: expected Some, got None", msg),
    }
}

fn expect_pkcs7_reject(data: &[u8], block_size: usize, msg: &str) {
    match pkcs7_unpad(data, block_size) {
        Some(value) => {
            let _ = value;
            panic!("{}: expected None, got Some", msg);
        }
        None => return,
    }
}

#[test]
fn test_pkcs7_padding() {
    assert!(
        pkcs7_padding_len(b"", 16) == 16
            && pkcs7_padding_len(b"abc", 16) == 13
            && pkcs7_padding_len(&[0u8; 15], 16) == 1
            && pkcs7_padding_len(&[0u8; 16], 16) == 16
            && pkcs7_padding_len(&[0u8; 17], 16) == 15
            && pkcs7_padding_len(&[0u8; 3], 8) == 5
            && pkcs7_padding_len(&[0u8; 8], 8) == 8,
        "pkcs7_padding_len returned unexpected padding counts"
    );

    let empty_padded = pkcs7_pad(b"", 16);
    assert!(
        empty_padded.len() == 16,
        "empty PKCS#7 pad must produce one block, got {}",
        empty_padded.len()
    );
    let mut i = 0usize;
    while i < 16 {
        assert!(
            empty_padded[i] == 0x10,
            "empty PKCS#7 pad byte {} is {:#x}, want 0x10",
            i,
            empty_padded[i]
        );
        i += 1;
    }
    let empty_unpadded = expect_pkcs7_unpad(&empty_padded, 16, "empty padded block");
    assert!(
        empty_unpadded.is_empty(),
        "unpadded empty message must be empty"
    );

    let abc_padded = pkcs7_pad(b"abc", 16);
    assert!(
        abc_padded.len() == 16 && &abc_padded[0..3] == b"abc",
        "PKCS#7 pad of abc has wrong length or prefix"
    );
    i = 3;
    while i < 16 {
        assert!(
            abc_padded[i] == 13,
            "PKCS#7 pad of abc has byte {} = {}, want 13",
            i,
            abc_padded[i]
        );
        i += 1;
    }
    let abc_unpadded = expect_pkcs7_unpad(&abc_padded, 16, "abc padded");
    assert!(
        abc_unpadded == b"abc",
        "unpadded abc mismatch: {:?}",
        abc_unpadded
    );

    let full = [0x5au8; 16];
    let full_padded = pkcs7_pad(&full, 16);
    assert!(
        full_padded.len() == 32,
        "full block must get a full padding block"
    );
    i = 16;
    while i < 32 {
        assert!(
            full_padded[i] == 16,
            "full-block padding byte {} is {}, want 16",
            i,
            full_padded[i]
        );
        i += 1;
    }
    let full_unpadded = expect_pkcs7_unpad(&full_padded, 16, "full padded block");
    assert!(full_unpadded == full, "unpadded full block mismatch");

    let odd_padded = pkcs7_pad(&[1, 2, 3, 4, 5], 8);
    assert!(
        odd_padded.len() == 8 && odd_padded[7] == 3,
        "8-byte block pad"
    );
    let odd_unpadded = expect_pkcs7_unpad(&odd_padded, 8, "8-byte block");
    assert!(odd_unpadded == [1, 2, 3, 4, 5], "8-byte unpadded mismatch");

    let zero_pad = [0u8; 16];
    expect_pkcs7_reject(&zero_pad, 16, "zero padding byte");
    let mut too_much = [0u8; 16];
    too_much[15] = 17;
    expect_pkcs7_reject(&too_much, 16, "padding count > block size");
    let mut inconsistent = [0u8; 16];
    inconsistent[15] = 4;
    inconsistent[13] = 4;
    expect_pkcs7_reject(&inconsistent, 16, "inconsistent padding bytes");
    expect_pkcs7_reject(b"", 16, "empty unpadded input");
    expect_pkcs7_reject(&abc_padded[0..15], 16, "non-block-multiple input");
    expect_pkcs7_reject(&abc_padded, 0, "zero block size");
    expect_pkcs7_reject(&abc_padded, 256, "block size > 255");
    expect_pkcs7_reject(&abc_padded, 15, "misaligned block size");
    return;
}

fn check_cbc_pkcs7_known(
    key: &[u8],
    iv: &[u8; BLOCK_SIZE],
    plaintext: &[u8],
    ciphertext_hex: &str,
    label: &str,
) {
    let ct = match encrypt_cbc_pkcs7(key, iv, plaintext) {
        Ok(value) => value,
        Err(error) => panic!("{}: encrypt failed: {:?}", label, error),
    };
    let got = encode_hex(&ct);
    assert!(
        got == ciphertext_hex,
        "{}: encrypt expected {}, got {}",
        label,
        ciphertext_hex,
        got
    );
    let pt = match decrypt_cbc_pkcs7(key, iv, &ct) {
        Ok(value) => value,
        Err(error) => panic!("{}: decrypt failed: {:?}", label, error),
    };
    assert!(
        pt == plaintext,
        "{}: decrypt expected {:?}, got {:?}",
        label,
        plaintext,
        pt
    );
    return;
}

#[test]
fn test_aes_cbc_pkcs7_known_vectors() {
    let key = decode_hex("2b7e151628aed2a6abf7158809cf4f3c");
    let iv_bytes = decode_hex("000102030405060708090a0b0c0d0e0f");
    let mut iv = [0u8; BLOCK_SIZE];
    iv.copy_from_slice(&iv_bytes);

    check_cbc_pkcs7_known(&key, &iv, b"", "c84af0b613435d5d9182801a9bd9320b", "empty");
    check_cbc_pkcs7_known(&key, &iv, b"abc", "f327e7290b9b923d29d949db2c9f75cc", "abc");
    check_cbc_pkcs7_known(
        &key,
        &iv,
        b"0123456789abcdef",
        "64768548007aef9f3d258e5c34cdc21bde0a1268436e159434fc21de3696d928",
        "one full block",
    );
    check_cbc_pkcs7_known(
        &key,
        &iv,
        b"The quick brown fox jumps over the lazy dog",
        "bd13204f67d8167f20211c99b0a7cc0506d5c703eafb01a7d0473b5cc999aaa24dc316ca580592ee0001df0bdbf4d33a",
        "quick brown fox",
    );
    return;
}

#[test]
fn test_aes_cbc_pkcs7_roundtrip() {
    let key_sizes = [KEY_SIZE_128, KEY_SIZE_192, KEY_SIZE_256];
    let lengths = [0usize, 1, 15, 16, 17, 31, 32, 33, 64, 100, 257];
    let mut iv = [0u8; BLOCK_SIZE];
    let mut j = 0usize;
    while j < BLOCK_SIZE {
        iv[j] = (j * 13 + 7) as u8;
        j += 1;
    }

    let mut ki = 0usize;
    while ki < key_sizes.len() {
        let key_size = key_sizes[ki];
        let mut key = vec![0u8; key_size];
        let mut i = 0usize;
        while i < key_size {
            key[i] = (i * 37 + key_size * 11 + 1) as u8;
            i += 1;
        }

        let mut li = 0usize;
        while li < lengths.len() {
            let n = lengths[li];
            let mut plaintext = Vec::with_capacity(n);
            i = 0;
            while i < n {
                plaintext.push((i * 29 + 3) as u8);
                i += 1;
            }
            let ciphertext = match encrypt_cbc_pkcs7(&key, &iv, &plaintext) {
                Ok(value) => value,
                Err(error) => panic!(
                    "key size {}, length {}: encrypt failed: {:?}",
                    key_size, n, error
                ),
            };
            let want_len = ((n / BLOCK_SIZE) + 1) * BLOCK_SIZE;
            assert!(
                ciphertext.len() == want_len,
                "key size {}, length {}: ciphertext length {}, want {}",
                key_size,
                n,
                ciphertext.len(),
                want_len
            );
            let decoded = match decrypt_cbc_pkcs7(&key, &iv, &ciphertext) {
                Ok(value) => value,
                Err(error) => panic!(
                    "key size {}, length {}: decrypt failed: {:?}",
                    key_size, n, error
                ),
            };
            assert!(
                decoded == plaintext,
                "key size {}, length {}: roundtrip mismatch",
                key_size,
                n
            );
            li += 1;
        }
        ki += 1;
    }
    return;
}

fn expect_cbc_error(result: Result<Vec<u8>, Cbc_Error>, want: Cbc_Error, msg: &str) {
    match result {
        Ok(value) => {
            let _ = value;
            panic!("{}: expected {:?}, got Ok", msg, want);
        }
        Err(error) => {
            assert!(error == want, "{}: got {:?}, want {:?}", msg, error, want);
            return;
        }
    }
}

#[test]
fn test_aes_cbc_pkcs7_errors() {
    let iv = [0u8; BLOCK_SIZE];
    let block = [0u8; BLOCK_SIZE];
    let bad_key_lengths = [0usize, 1, 15, 17, 23, 25, 31, 33, 64];
    let mut i = 0usize;
    while i < bad_key_lengths.len() {
        let key = vec![0u8; bad_key_lengths[i]];
        expect_cbc_error(
            encrypt_cbc_pkcs7(&key, &iv, b"abc"),
            Cbc_Error::InvalidKeySize,
            "encrypt invalid key size",
        );
        expect_cbc_error(
            decrypt_cbc_pkcs7(&key, &iv, &block),
            Cbc_Error::InvalidKeySize,
            "decrypt invalid key size",
        );
        i += 1;
    }

    let key = [0x11u8; KEY_SIZE_128];
    let bad_lengths = [0usize, 1, 2, 15, 17, 31, 33, 47];
    i = 0;
    while i < bad_lengths.len() {
        let ciphertext = vec![0u8; bad_lengths[i]];
        expect_cbc_error(
            decrypt_cbc_pkcs7(&key, &iv, &ciphertext),
            Cbc_Error::InvalidCiphertextLength,
            "decrypt invalid ciphertext length",
        );
        i += 1;
    }

    let mut malformed_padding = [[0u8; BLOCK_SIZE]; 3];
    malformed_padding[0][BLOCK_SIZE - 1] = 0;
    malformed_padding[1][BLOCK_SIZE - 1] = 17;
    malformed_padding[2][BLOCK_SIZE - 1] = 4;
    malformed_padding[2][BLOCK_SIZE - 2] = 4;

    i = 0;
    while i < malformed_padding.len() {
        let mut ciphertext = vec![0u8; BLOCK_SIZE];
        let mut ctx = Context_CBC::default();
        init_cbc(&mut ctx, &key, &iv, Implementation::Portable);
        cbc_encrypt(&mut ctx, &mut ciphertext, &malformed_padding[i], &iv);
        reset_cbc(&mut ctx);
        expect_cbc_error(
            decrypt_cbc_pkcs7(&key, &iv, &ciphertext),
            Cbc_Error::InvalidPadding,
            "decrypt malformed padding",
        );
        i += 1;
    }
    return;
}
