// Every vector and assertion is preserved: AES-GCM-128/192/256, ChaCha20-Poly1305 (RFC 8439), XChaCha20-Poly1305 (draft arciszewski-xchacha-03), AEGIS-128L/AEGIS-256 (128- and 256-bit tags) and Deoxys-II-256, with context and one-shot seal/open plus bad-tag, bad-ciphertext and bad-aad tamper checks.

use crate::aead::*;

#[derive(Clone, Copy)]
struct Vector {
    algo: Algorithm,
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

fn supported_aes_impls() -> Vec<Implementation> {
    let mut impls = Vec::with_capacity(1);
    impls.push(Implementation::AES(AES_Implementation::Portable));
    return impls;
}

fn supported_chacha_impls() -> Vec<Implementation> {
    let mut impls = Vec::with_capacity(1);
    impls.push(Implementation::ChaCha20(ChaCha20_Implementation::Portable));
    return impls;
}

fn supported_aegis_impls() -> Vec<Implementation> {
    let mut impls = Vec::with_capacity(1);
    impls.push(Implementation::AES(AES_Implementation::Portable));
    return impls;
}

fn supported_deoxysii_impls() -> Vec<Implementation> {
    let mut impls = Vec::with_capacity(1);
    impls.push(Implementation::AES(AES_Implementation::Portable));
    return impls;
}

fn impls_for(algo: Algorithm) -> Vec<Implementation> {
    match algo {
        Algorithm::Invalid => return Vec::with_capacity(0),
        Algorithm::AES_GCM_128 | Algorithm::AES_GCM_192 | Algorithm::AES_GCM_256 => {
            return supported_aes_impls();
        }
        Algorithm::CHACHA20POLY1305 | Algorithm::XCHACHA20POLY1305 => {
            return supported_chacha_impls();
        }
        Algorithm::AEGIS_128L
        | Algorithm::AEGIS_128L_256
        | Algorithm::AEGIS_256
        | Algorithm::AEGIS_256_256 => {
            return supported_aegis_impls();
        }
        Algorithm::DEOXYS_II_256 => {
            return supported_deoxysii_impls();
        }
    }
}

fn test_vectors() -> [Vector; 48] {
    return [
    Vector {
        algo: Algorithm::AES_GCM_128,
        key: "00000000000000000000000000000000",
        iv: "000000000000000000000000",
        aad: "",
        plaintext: "",
        ciphertext: "",
        tag: "58e2fccefa7e3061367f1d57a4e7455a",
    },
    Vector {
        algo: Algorithm::AES_GCM_128,
        key: "00000000000000000000000000000000",
        iv: "000000000000000000000000",
        aad: "",
        plaintext: "00000000000000000000000000000000",
        ciphertext: "0388dace60b6a392f328c2b971b2fe78",
        tag: "ab6e47d42cec13bdf53a67b21257bddf",
    },
    Vector {
        algo: Algorithm::AES_GCM_128,
        key: "feffe9928665731c6d6a8f9467308308",
        iv: "cafebabefacedbaddecaf888",
        aad: "",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b391aafd255",
        ciphertext: "42831ec2217774244b7221b784d0d49ce3aa212f2c02a4e035c17e2329aca12e21d514b25466931c7d8f6a5aac84aa051ba30b396a0aac973d58e091473f5985",
        tag: "4d5c2af327cd64a62cf35abd2ba6fab4",
    },
    Vector {
        algo: Algorithm::AES_GCM_128,
        key: "feffe9928665731c6d6a8f9467308308",
        iv: "cafebabefacedbaddecaf888",
        aad: "feedfacedeadbeeffeedfacedeadbeefabaddad2",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39",
        ciphertext: "42831ec2217774244b7221b784d0d49ce3aa212f2c02a4e035c17e2329aca12e21d514b25466931c7d8f6a5aac84aa051ba30b396a0aac973d58e091",
        tag: "5bc94fbc3221a5db94fae95ae7121a47",
    },
    Vector {
        algo: Algorithm::AES_GCM_128,
        key: "feffe9928665731c6d6a8f9467308308",
        iv: "cafebabefacedbad",
        aad: "feedfacedeadbeeffeedfacedeadbeefabaddad2",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39",
        ciphertext: "61353b4c2806934a777ff51fa22a4755699b2a714fcdc6f83766e5f97b6c742373806900e49f24b22b097544d4896b424989b5e1ebac0f07c23f4598",
        tag: "3612d2e79e3b0785561be14aaca2fccb",
    },
    Vector {
        algo: Algorithm::AES_GCM_128,
        key: "feffe9928665731c6d6a8f9467308308",
        iv: "9313225df88406e555909c5aff5269aa6a7a9538534f7da1e4c303d2a318a728c3c0c95156809539fcf0e2429a6b525416aedbf5a0de6a57a637b39b",
        aad: "feedfacedeadbeeffeedfacedeadbeefabaddad2",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39",
        ciphertext: "8ce24998625615b603a033aca13fb894be9112a5c3a211a8ba262a3cca7e2ca701e4a9a4fba43c90ccdcb281d48c7c6fd62875d2aca417034c34aee5",
        tag: "619cc5aefffe0bfa462af43c1699d050",
    },
    Vector {
        algo: Algorithm::AES_GCM_192,
        key: "000000000000000000000000000000000000000000000000",
        iv: "000000000000000000000000",
        aad: "",
        plaintext: "",
        ciphertext: "",
        tag: "cd33b28ac773f74ba00ed1f312572435",
    },
    Vector {
        algo: Algorithm::AES_GCM_192,
        key: "000000000000000000000000000000000000000000000000",
        iv: "000000000000000000000000",
        aad: "",
        plaintext: "00000000000000000000000000000000",
        ciphertext: "98e7247c07f0fe411c267e4384b0f600",
        tag: "2ff58d80033927ab8ef4d4587514f0fb",
    },
    Vector {
        algo: Algorithm::AES_GCM_192,
        key: "feffe9928665731c6d6a8f9467308308feffe9928665731c",
        iv: "cafebabefacedbaddecaf888",
        aad: "",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b391aafd255",
        ciphertext: "3980ca0b3c00e841eb06fac4872a2757859e1ceaa6efd984628593b40ca1e19c7d773d00c144c525ac619d18c84a3f4718e2448b2fe324d9ccda2710acade256",
        tag: "9924a7c8587336bfb118024db8674a14",
    },
    Vector {
        algo: Algorithm::AES_GCM_192,
        key: "feffe9928665731c6d6a8f9467308308feffe9928665731c",
        iv: "cafebabefacedbaddecaf888",
        aad: "feedfacedeadbeeffeedfacedeadbeefabaddad2",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39",
        ciphertext: "3980ca0b3c00e841eb06fac4872a2757859e1ceaa6efd984628593b40ca1e19c7d773d00c144c525ac619d18c84a3f4718e2448b2fe324d9ccda2710",
        tag: "2519498e80f1478f37ba55bd6d27618c",
    },
    Vector {
        algo: Algorithm::AES_GCM_192,
        key: "feffe9928665731c6d6a8f9467308308feffe9928665731c",
        iv: "cafebabefacedbad",
        aad: "feedfacedeadbeeffeedfacedeadbeefabaddad2",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39",
        ciphertext: "0f10f599ae14a154ed24b36e25324db8c566632ef2bbb34f8347280fc4507057fddc29df9a471f75c66541d4d4dad1c9e93a19a58e8b473fa0f062f7",
        tag: "65dcc57fcf623a24094fcca40d3533f8",
    },
    Vector {
        algo: Algorithm::AES_GCM_192,
        key: "feffe9928665731c6d6a8f9467308308feffe9928665731c",
        iv: "9313225df88406e555909c5aff5269aa6a7a9538534f7da1e4c303d2a318a728c3c0c95156809539fcf0e2429a6b525416aedbf5a0de6a57a637b39b",
        aad: "feedfacedeadbeeffeedfacedeadbeefabaddad2",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39",
        ciphertext: "d27e88681ce3243c4830165a8fdcf9ff1de9a1d8e6b447ef6ef7b79828666e4581e79012af34ddd9e2f037589b292db3e67c036745fa22e7e9b7373b",
        tag: "dcf566ff291c25bbb8568fc3d376a6d9",
    },
    Vector {
        algo: Algorithm::AES_GCM_256,
        key: "0000000000000000000000000000000000000000000000000000000000000000",
        iv: "000000000000000000000000",
        aad: "",
        plaintext: "",
        ciphertext: "",
        tag: "530f8afbc74536b9a963b4f1c4cb738b",
    },
    Vector {
        algo: Algorithm::AES_GCM_256,
        key: "0000000000000000000000000000000000000000000000000000000000000000",
        iv: "000000000000000000000000",
        aad: "",
        plaintext: "00000000000000000000000000000000",
        ciphertext: "cea7403d4d606b6e074ec5d3baf39d18",
        tag: "d0d1c8a799996bf0265b98b5d48ab919",
    },
    Vector {
        algo: Algorithm::AES_GCM_256,
        key: "feffe9928665731c6d6a8f9467308308feffe9928665731c6d6a8f9467308308",
        iv: "cafebabefacedbaddecaf888",
        aad: "",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b391aafd255",
        ciphertext: "522dc1f099567d07f47f37a32a84427d643a8cdcbfe5c0c97598a2bd2555d1aa8cb08e48590dbb3da7b08b1056828838c5f61e6393ba7a0abcc9f662898015ad",
        tag: "b094dac5d93471bdec1a502270e3cc6c",
    },
    Vector {
        algo: Algorithm::AES_GCM_256,
        key: "feffe9928665731c6d6a8f9467308308feffe9928665731c6d6a8f9467308308",
        iv: "cafebabefacedbaddecaf888",
        aad: "feedfacedeadbeeffeedfacedeadbeefabaddad2",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39",
        ciphertext: "522dc1f099567d07f47f37a32a84427d643a8cdcbfe5c0c97598a2bd2555d1aa8cb08e48590dbb3da7b08b1056828838c5f61e6393ba7a0abcc9f662",
        tag: "76fc6ece0f4e1768cddf8853bb2d551b",
    },
    Vector {
        algo: Algorithm::AES_GCM_256,
        key: "feffe9928665731c6d6a8f9467308308feffe9928665731c6d6a8f9467308308",
        iv: "cafebabefacedbad",
        aad: "feedfacedeadbeeffeedfacedeadbeefabaddad2",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39",
        ciphertext: "c3762df1ca787d32ae47c13bf19844cbaf1ae14d0b976afac52ff7d79bba9de0feb582d33934a4f0954cc2363bc73f7862ac430e64abe499f47c9b1f",
        tag: "3a337dbf46a792c45e454913fe2ea8f2",
    },
    Vector {
        algo: Algorithm::AES_GCM_256,
        key: "feffe9928665731c6d6a8f9467308308feffe9928665731c6d6a8f9467308308",
        iv: "9313225df88406e555909c5aff5269aa6a7a9538534f7da1e4c303d2a318a728c3c0c95156809539fcf0e2429a6b525416aedbf5a0de6a57a637b39b",
        aad: "feedfacedeadbeeffeedfacedeadbeefabaddad2",
        plaintext: "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39",
        ciphertext: "5a8def2f0c9e53f1f75d7853659e2a20eeb2b22aafde6419a058ab4f6f746bf40fc0c3b780f244452da3ebf1c5d82cdea2418997200ef82e44ae7e3f",
        tag: "a44a8266ee1c8eb0c8b5d4cf5ae9f19a",
    },
    Vector {
        algo: Algorithm::CHACHA20POLY1305,
        key: "808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9f",
        iv: "070000004041424344454647",
        aad: "50515253c0c1c2c3c4c5c6c7",
        plaintext: "4c616469657320616e642047656e746c656d656e206f662074686520636c617373206f66202739393a204966204920636f756c64206f6666657220796f75206f6e6c79206f6e652074697020666f7220746865206675747572652c2073756e73637265656e20776f756c642062652069742e",
        ciphertext: "d31a8d34648e60db7b86afbc53ef7ec2a4aded51296e08fea9e2b5a736ee62d63dbea45e8ca9671282fafb69da92728b1a71de0a9e060b2905d6a5b67ecd3b3692ddbd7f2d778b8c9803aee328091b58fab324e4fad675945585808b4831d7bc3ff4def08e4b7a9de576d26586cec64b6116",
        tag: "1ae10b594f09e26a7e902ecbd0600691",
    },
    Vector {
        algo: Algorithm::XCHACHA20POLY1305,
        key: "808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9f",
        iv: "404142434445464748494a4b4c4d4e4f5051525354555657",
        aad: "50515253c0c1c2c3c4c5c6c7",
        plaintext: "4c616469657320616e642047656e746c656d656e206f662074686520636c617373206f66202739393a204966204920636f756c64206f6666657220796f75206f6e6c79206f6e652074697020666f7220746865206675747572652c2073756e73637265656e20776f756c642062652069742e",
        ciphertext: "bd6d179d3e83d43b9576579493c0e939572a1700252bfaccbed2902c21396cbb731c7f1b0b4aa6440bf3a82f4eda7e39ae64c6708c54c216cb96b72e1213b4522f8c9ba40db5d945b11b69b982c1bb9e3f3fac2bc369488f76b2383565d3fff921f9664c97637da9768812f615c68b13b52e",
        tag: "c0875924c1c7987947deafd8780acf49",
    },
    Vector {
        algo: Algorithm::AEGIS_128L,
        key: "10010000000000000000000000000000",
        iv: "10000200000000000000000000000000",
        aad: "",
        plaintext: "00000000000000000000000000000000",
        ciphertext: "c1c0e58bd913006feba00f4b3cc3594e",
        tag: "abe0ece80c24868a226a35d16bdae37a",
    },
    Vector {
        algo: Algorithm::AEGIS_128L_256,
        key: "10010000000000000000000000000000",
        iv: "10000200000000000000000000000000",
        aad: "",
        plaintext: "00000000000000000000000000000000",
        ciphertext: "c1c0e58bd913006feba00f4b3cc3594e",
        tag: "25835bfbb21632176cf03840687cb968cace4617af1bd0f7d064c639a5c79ee4",
    },
    Vector {
        algo: Algorithm::AEGIS_128L,
        key: "10010000000000000000000000000000",
        iv: "10000200000000000000000000000000",
        aad: "",
        plaintext: "",
        ciphertext: "",
        tag: "c2b879a67def9d74e6c14f708bbcc9b4",
    },
    Vector {
        algo: Algorithm::AEGIS_128L_256,
        key: "10010000000000000000000000000000",
        iv: "10000200000000000000000000000000",
        aad: "",
        plaintext: "",
        ciphertext: "",
        tag: "1360dc9db8ae42455f6e5b6a9d488ea4f2184c4e12120249335c4ee84bafe25d",
    },
    Vector {
        algo: Algorithm::AEGIS_128L,
        key: "10010000000000000000000000000000",
        iv: "10000200000000000000000000000000",
        aad: "0001020304050607",
        plaintext: "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f",
        ciphertext: "79d94593d8c2119d7e8fd9b8fc77845c5c077a05b2528b6ac54b563aed8efe84",
        tag: "cc6f3372f6aa1bb82388d695c3962d9a",
    },
    Vector {
        algo: Algorithm::AEGIS_128L_256,
        key: "10010000000000000000000000000000",
        iv: "10000200000000000000000000000000",
        aad: "0001020304050607",
        plaintext: "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f",
        ciphertext: "79d94593d8c2119d7e8fd9b8fc77845c5c077a05b2528b6ac54b563aed8efe84",
        tag: "022cb796fe7e0ae1197525ff67e309484cfbab6528ddef89f17d74ef8ecd82b3",
    },
    Vector {
        algo: Algorithm::AEGIS_128L,
        key: "10010000000000000000000000000000",
        iv: "10000200000000000000000000000000",
        aad: "0001020304050607",
        plaintext: "000102030405060708090a0b0c0d",
        ciphertext: "79d94593d8c2119d7e8fd9b8fc77",
        tag: "5c04b3dba849b2701effbe32c7f0fab7",
    },
    Vector {
        algo: Algorithm::AEGIS_128L_256,
        key: "10010000000000000000000000000000",
        iv: "10000200000000000000000000000000",
        aad: "0001020304050607",
        plaintext: "000102030405060708090a0b0c0d",
        ciphertext: "79d94593d8c2119d7e8fd9b8fc77",
        tag: "86f1b80bfb463aba711d15405d094baf4a55a15dbfec81a76f35ed0b9c8b04ac",
    },
    Vector {
        algo: Algorithm::AEGIS_128L,
        key: "10010000000000000000000000000000",
        iv: "10000200000000000000000000000000",
        aad: "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20212223242526272829",
        plaintext: "101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f3031323334353637",
        ciphertext: "b31052ad1cca4e291abcf2df3502e6bdb1bfd6db36798be3607b1f94d34478aa7ede7f7a990fec10",
        tag: "7542a745733014f9474417b337399507",
    },
    Vector {
        algo: Algorithm::AEGIS_128L_256,
        key: "10010000000000000000000000000000",
        iv: "10000200000000000000000000000000",
        aad: "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20212223242526272829",
        plaintext: "101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f3031323334353637",
        ciphertext: "b31052ad1cca4e291abcf2df3502e6bdb1bfd6db36798be3607b1f94d34478aa7ede7f7a990fec10",
        tag: "b91e2947a33da8bee89b6794e647baf0fc835ff574aca3fc27c33be0db2aff98",
    },
    Vector {
        algo: Algorithm::AEGIS_256,
        key: "1001000000000000000000000000000000000000000000000000000000000000",
        iv: "1000020000000000000000000000000000000000000000000000000000000000",
        aad: "",
        plaintext: "00000000000000000000000000000000",
        ciphertext: "754fc3d8c973246dcc6d741412a4b236",
        tag: "3fe91994768b332ed7f570a19ec5896e",
    },
    Vector {
        algo: Algorithm::AEGIS_256_256,
        key: "1001000000000000000000000000000000000000000000000000000000000000",
        iv: "1000020000000000000000000000000000000000000000000000000000000000",
        aad: "",
        plaintext: "00000000000000000000000000000000",
        ciphertext: "754fc3d8c973246dcc6d741412a4b236",
        tag: "1181a1d18091082bf0266f66297d167d2e68b845f61a3b0527d31fc7b7b89f13",
    },
    Vector {
        algo: Algorithm::AEGIS_256,
        key: "1001000000000000000000000000000000000000000000000000000000000000",
        iv: "1000020000000000000000000000000000000000000000000000000000000000",
        aad: "",
        plaintext: "",
        ciphertext: "",
        tag: "e3def978a0f054afd1e761d7553afba3",
    },
    Vector {
        algo: Algorithm::AEGIS_256_256,
        key: "1001000000000000000000000000000000000000000000000000000000000000",
        iv: "1000020000000000000000000000000000000000000000000000000000000000",
        aad: "",
        plaintext: "",
        ciphertext: "",
        tag: "6a348c930adbd654896e1666aad67de989ea75ebaa2b82fb588977b1ffec864a",
    },
    Vector {
        algo: Algorithm::AEGIS_256,
        key: "1001000000000000000000000000000000000000000000000000000000000000",
        iv: "1000020000000000000000000000000000000000000000000000000000000000",
        aad: "0001020304050607",
        plaintext: "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f",
        ciphertext: "f373079ed84b2709faee373584585d60accd191db310ef5d8b11833df9dec711",
        tag: "8d86f91ee606e9ff26a01b64ccbdd91d",
    },
    Vector {
        algo: Algorithm::AEGIS_256_256,
        key: "1001000000000000000000000000000000000000000000000000000000000000",
        iv: "1000020000000000000000000000000000000000000000000000000000000000",
        aad: "0001020304050607",
        plaintext: "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f",
        ciphertext: "f373079ed84b2709faee373584585d60accd191db310ef5d8b11833df9dec711",
        tag: "b7d28d0c3c0ebd409fd22b44160503073a547412da0854bfb9723020dab8da1a",
    },
    Vector {
        algo: Algorithm::AEGIS_256,
        key: "1001000000000000000000000000000000000000000000000000000000000000",
        iv: "1000020000000000000000000000000000000000000000000000000000000000",
        aad: "0001020304050607",
        plaintext: "000102030405060708090a0b0c0d",
        ciphertext: "f373079ed84b2709faee37358458",
        tag: "c60b9c2d33ceb058f96e6dd03c215652",
    },
    Vector {
        algo: Algorithm::AEGIS_256_256,
        key: "1001000000000000000000000000000000000000000000000000000000000000",
        iv: "1000020000000000000000000000000000000000000000000000000000000000",
        aad: "0001020304050607",
        plaintext: "000102030405060708090a0b0c0d",
        ciphertext: "f373079ed84b2709faee37358458",
        tag: "8c1cc703c81281bee3f6d9966e14948b4a175b2efbdc31e61a98b4465235c2d9",
    },
    Vector {
        algo: Algorithm::AEGIS_256,
        key: "1001000000000000000000000000000000000000000000000000000000000000",
        iv: "1000020000000000000000000000000000000000000000000000000000000000",
        aad: "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20212223242526272829",
        plaintext: "101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f3031323334353637",
        ciphertext: "57754a7d09963e7c787583a2e7b859bb24fa1e04d49fd550b2511a358e3bca252a9b1b8b30cc4a67",
        tag: "ab8a7d53fd0e98d727accca94925e128",
    },
    Vector {
        algo: Algorithm::AEGIS_256_256,
        key: "1001000000000000000000000000000000000000000000000000000000000000",
        iv: "1000020000000000000000000000000000000000000000000000000000000000",
        aad: "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20212223242526272829",
        plaintext: "101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f3031323334353637",
        ciphertext: "57754a7d09963e7c787583a2e7b859bb24fa1e04d49fd550b2511a358e3bca252a9b1b8b30cc4a67",
        tag: "a3aca270c006094d71c20e6910b5161c0826df233d08919a566ec2c05990f734",
    },
    Vector {
        algo: Algorithm::DEOXYS_II_256,
        key: "101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f",
        iv: "202122232425262728292a2b2c2d2e",
        aad: "",
        plaintext: "",
        ciphertext: "",
        tag: "2b97bd77712f0cde975309959dfe1d7c",
    },
    Vector {
        algo: Algorithm::DEOXYS_II_256,
        key: "101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f",
        iv: "202122232425262728292a2b2c2d2e",
        aad: "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f",
        plaintext: "",
        ciphertext: "",
        tag: "54708ae5565a71f147bdb94d7ba3aed7",
    },
    Vector {
        algo: Algorithm::DEOXYS_II_256,
        key: "101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f",
        iv: "202122232425262728292a2b2c2d2e",
        aad: "f495c9c03d29989695d98ff5d430650125805c1e0576d06f26cbda42b1f82238b8",
        plaintext: "",
        ciphertext: "",
        tag: "3277689dc4208cc1ff59d15434a1baf1",
    },
    Vector {
        algo: Algorithm::DEOXYS_II_256,
        key: "101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f",
        iv: "202122232425262728292a2b2c2d2e",
        aad: "",
        plaintext: "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f",
        ciphertext: "9da20db1c2781f6669257d87e2a4d9be1970f7581bef2c995e1149331e5e8cc1",
        tag: "92ce3aec3a4b72ff9eab71c2a93492fa",
    },
    Vector {
        algo: Algorithm::DEOXYS_II_256,
        key: "101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f",
        iv: "202122232425262728292a2b2c2d2e",
        aad: "",
        plaintext: "15cd77732f9d0c4c6e581ef400876ad9188c5b8850ebd38224da95d7cdc99f7acc",
        ciphertext: "e5ffd2abc5b459a73667756eda6443ede86c0883fc51dd75d22bb14992c684618c",
        tag: "5fa78d57308f19d0252072ee39df5ecc",
    },
    Vector {
        algo: Algorithm::DEOXYS_II_256,
        key: "101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f",
        iv: "202122232425262728292a2b2c2d2e",
        aad: "000102030405060708090a0b0c0d0e0f",
        plaintext: "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f",
        ciphertext: "109f8a168b36dfade02628a9e129d5257f03cc7912aefa79729b67b186a2b08f",
        tag: "6549f9bf10acba0a451dbb2484a60d90",
    },
    Vector {
        algo: Algorithm::DEOXYS_II_256,
        key: "101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f",
        iv: "202122232425262728292a2b2c2d2e",
        aad: "000102030405060708090a0b0c0d0e0f10",
        plaintext: "422857fb165af0a35c03199fb895604dca9cea6d788954962c419e0d5c225c0327",
        ciphertext: "7d772203fa38be296d8d20d805163130c69aba8cb16ed845c2296c61a8f34b394e",
        tag: "0b3f10e3933c78190b24b33008bf80e9",
    },
    Vector {
        algo: Algorithm::DEOXYS_II_256,
        key: "101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f",
        iv: "202122232425262728292a2b2c2d2e",
        aad: "3290bb8441279dc6083a43e9048c3dc08966ab30d7a6b35759e7a13339f124918f3b5ab1affa65e6c0e3680eb33a6ec82424ab1ce5a40b8654e13d845c29b13896a1466a75fc875acba4527ded37ed00c600a357c9a6e586c74cf3d85cd3258c813218f319d12b82480e5124ff19ec00bda1fbb8bd25eeb3de9fcbf3296deba250caf7e9f4ef0be1918e24221dd0be888c59c166ad761d7b58462a1b1d44b04265b45827172c133dd5b6c870b9af7b21368d12a88f4efa1751047543d584382d9ec22e7550d50ecddba27d1f65453f1f3398de54ee8c1f4ac8e16f5523d89641e99a632380af0f0b1e6b0e192ec29bf1d8714978ff9fbfb93604142393e9a82c3aaebbbe15e3b4e5cfd18bdfe309315c9f9f830deebe2edcdc24f8eca90fda49f6646e789c5041fb5be933fa843278e95f3a54f8eb41f14777ea949d5ea442b01249e64816151a325769e264ed4acd5c3f21700ca755d5bc0c2c5f9453419510bc74f2d71621dcecb9efc9c24791b4bb560fb70a8231521d6560af89d8d50144d9c080863f043781153bcd59030e60bd17a6d7aa083211b67b581fa4f74cce4d030d1e8f9429fd725c110040d41eb6989ffb1595c72cbe3c9b78a8ab80d71a6a5283da77b89cae295bb13c14fbe466b617f4da8ad60b085e2ea153f6713ae0046aa31e0ba44e43ef36a111bf05c073a4e3624cd35f63a546f9142b35aa81b8826d",
        plaintext: "83dab23b1379e090755c99079cfe918cb737e989f2d720ccaff493a744927644fec3653211fa75306a83486e5c34ecfe63870c97251a73e4b9033ae374809711b211ed5d293a592e466a81170f1d85750b5ca025ccd4579947edbae9ec132bfb1a7233ad79fae30006a6699f143893861b975226ed9d3cfb8a240be232fbf4e83755d59d20bc2faa2ea5e5b0428427485cca5e76a89fe32bdd59ab4177ad7cb1899c101e3c4f7535129591390ebdf30140846078b13867bbb2efd6cf434afe356eb18d716b21fd664c26c908496534bf2cde6d6b897799016594fb6d9f830ae5f44ccec26d42ff0d1a21b80cdbe8c8c170a5f766fad884abcc781b5b8ebc0f559bfeaa4557b04d977d51411a7f47bf437d0280cf9f92bc4f9cd6226337a492320851955adae2cafea22a89c3132dd252e4728328eda05555dff3241404341b8aa502d45c456113af42a8e91a85e4b4e9555028982ec3d144722af0eb04a6d3b8127c3040629de53f5fd187048198e8f8e8cc857afcbae45c693fec12fc2149d5e7587d0121b1717d0147f6979f75e8f085293f705c3399a6cc8df7057bf481e6c374edf0a0af7479f858045357b7fe21021c3fabdaf012652bf2e5db257bd9490ce637a81477bd3f9814a2198fdb9afa9344321f2393798670e588c47a1924d592cda3eb5a96754dfd92d87ee1ffa9d4ee586c85d7518c5d2db57d0451c33de0",
        ciphertext: "88294fcef65a1bdfd7baaa472816c64ef5bef2622b88c1ec5a739396157ef4935f3aa76449e391c32da28ee2857f399ac3dd95aed30cfb26cc0063cd4cd8f7431108176fbf370123856662b000a8348e5925fbb97c9ec0c737758330a7983f06b51590c1d2f5e5faaf0eb58e34e19e5fc85cec03d3926dd46a79ba7026e83dec24e07484c9103dd0cdb0edb505500caca5e1d5dbc71348cf00648821488ebaab7f9d84bbbf91b3c521dbef30110e7bd94f8dad5ab8e0cc5411ca9682d210d5d80c0c4bdbba8181789a4273d6deb80899fdcd976ca6f3a9770b54305f586a04256cfbeb4c11254e88559f294db3b9a94b80ab9f9a02cb4c0748de0af7818685521691dba5738be546dba13a56016fb8635af9dff50f25d1b17ad21707db2640a76a741e65e559b2afaaec0f37e18436bf02008f84dbd7b2698687a22376b65dc7524fca8a28709eee3f3caee3b28ed1173d1e08ee849e2ca63d2c90d555755c8fbafd5d2f4b37f06a1dbd6852ee2ffcfe79d510152e98fc4f3094f740a4aede9ee378b606d34576776bf5f1269f5385a84b3928433bfca177550ccfcd22cd0331bbc595e38c2758b2662476fa66354c4e84c7b360405aa3f5b2a48621bdca1a90c69b21789c91b5b8c568e3c741d99e22f6d7e26f2abed045f1d578b782ab4a5cf2af636d842b3012e180e4b045d8d15b057b69c92398a517053daf9be7c2935e",
        tag: "a616f0c218e18b526cf2a3f8c115e262",
    },
    ];
}

#[test]
fn test_aead() {
    let vectors = test_vectors();
    for v in vectors {
        let algo_name = ALGORITHM_NAMES[v.algo as usize];
        let key = decode_hex(v.key);
        let iv = decode_hex(v.iv);
        let aad = decode_hex(v.aad);
        let plaintext = decode_hex(v.plaintext);
        let ciphertext = decode_hex(v.ciphertext);
        let tag = decode_hex(v.tag);

        let impls = impls_for(v.algo);
        for impl_kind in impls {
            let mut ctx = Context::default();
            init(&mut ctx, v.algo, &key, Some(impl_kind));

            let mut tag_buf = vec![0u8; tag.len()];
            let mut dst = vec![0u8; ciphertext.len()];
            seal_ctx(&mut ctx, &mut dst, &mut tag_buf, &iv, &aad, &plaintext);
            assert!(
                dst == ciphertext && tag_buf == tag,
                "{}/{:?}: Expected ({}, {}) for seal_ctx({}, {}, {}, {}), but got ({}, {}) instead",
                algo_name,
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

            let mut tag_buf2 = vec![0u8; tag.len()];
            let mut dst2 = vec![0u8; ciphertext.len()];
            seal_oneshot(
                v.algo,
                &mut dst2,
                &mut tag_buf2,
                &key,
                &iv,
                &aad,
                &plaintext,
                Some(impl_kind),
            );
            assert!(
                dst2 == ciphertext && tag_buf2 == tag,
                "{}/{:?}: Expected ({}, {}) for seal_oneshot({}, {}, {}, {}), but got ({}, {}) instead",
                algo_name,
                impl_kind,
                v.ciphertext,
                v.tag,
                v.key,
                v.iv,
                v.aad,
                v.plaintext,
                encode_hex(&dst2),
                encode_hex(&tag_buf2)
            );

            let mut opened = vec![0u8; plaintext.len()];
            let ok = open_ctx(&mut ctx, &mut opened, &iv, &aad, &ciphertext, &tag);
            assert!(
                ok && opened == plaintext,
                "{}/{:?}: Expected ({}, true) for open_ctx({}, {}, {}, {}, {}), but got ({}, {}) instead",
                algo_name,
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

            let mut opened2 = vec![0u8; plaintext.len()];
            let ok = open_oneshot(
                v.algo,
                &mut opened2,
                &key,
                &iv,
                &aad,
                &ciphertext,
                &tag,
                Some(impl_kind),
            );
            assert!(
                ok && opened2 == plaintext,
                "{}/{:?}: Expected ({}, true) for open_oneshot({}, {}, {}, {}, {}), but got ({}, {}) instead",
                algo_name,
                impl_kind,
                v.plaintext,
                v.key,
                v.iv,
                v.aad,
                v.ciphertext,
                v.tag,
                encode_hex(&opened2),
                ok
            );

            let mut bad_tag = tag.clone();
            bad_tag[0] ^= 0xa5;
            let mut bad_dst = vec![0u8; plaintext.len()];
            let ok = open_ctx(&mut ctx, &mut bad_dst, &iv, &aad, &ciphertext, &bad_tag);
            assert!(
                !ok,
                "{}/{:?}: Expected false for open(bad_tag, aad, ciphertext)",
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

            if dst.len() > 0 {
                let mut bad_ct = ciphertext.clone();
                bad_ct[0] ^= 0xa5;
                let mut bad_dst = vec![0u8; plaintext.len()];
                let ok = open_ctx(&mut ctx, &mut bad_dst, &iv, &aad, &bad_ct, &tag);
                assert!(
                    !ok,
                    "{}/{:?}: Expected false for open(tag, aad, bad_ciphertext)",
                    algo_name, impl_kind
                );
            }

            if aad.len() > 0 {
                let mut bad_aad = aad.clone();
                bad_aad[0] ^= 0xa5;
                let mut bad_dst = vec![0u8; plaintext.len()];
                let ok = open_ctx(&mut ctx, &mut bad_dst, &iv, &bad_aad, &ciphertext, &tag);
                assert!(
                    !ok,
                    "{}/{:?}: Expected false for open(tag, bad_aad, ciphertext)",
                    algo_name, impl_kind
                );
            }

            reset(&mut ctx);
        }
    }
    return;
}

#[test]
fn test_aead_sizes_and_reset() {
    assert!(MAX_TAG_SIZE == 32, "MAX_TAG_SIZE");
    assert!(
        ALGORITHM_NAMES[Algorithm::Invalid as usize] == "Invalid",
        "Invalid name"
    );
    assert!(
        ALGORITHM_NAMES[Algorithm::AES_GCM_128 as usize] == "AES-GCM-128",
        "AES-GCM-128 name"
    );
    assert!(
        ALGORITHM_NAMES[Algorithm::XCHACHA20POLY1305 as usize] == "xchacha20poly1305",
        "xchacha20poly1305 name"
    );
    assert!(
        ALGORITHM_NAMES[Algorithm::DEOXYS_II_256 as usize] == "Deoxys-II-256",
        "Deoxys-II-256 name"
    );
    assert!(
        TAG_SIZES[Algorithm::AES_GCM_128 as usize] == 16,
        "GCM tag size"
    );
    assert!(
        TAG_SIZES[Algorithm::AEGIS_128L_256 as usize] == 32,
        "AEGIS 256 tag"
    );
    assert!(
        KEY_SIZES[Algorithm::AES_GCM_192 as usize] == 24,
        "GCM-192 key"
    );
    assert!(
        IV_SIZES[Algorithm::DEOXYS_II_256 as usize] == 15,
        "Deoxys IV"
    );

    let mut ctx = Context::default();
    assert!(algorithm(&ctx) == Algorithm::Invalid, "default algo");
    assert!(iv_size(&ctx) == 0, "default iv size");
    assert!(tag_size(&ctx) == 0, "default tag size");
    reset(&mut ctx);
    assert!(algorithm(&ctx) == Algorithm::Invalid, "reset algo");

    let key = [0u8; 16];
    let mut tag = [0u8; 16];
    let iv = [0u8; 12];
    let mut dst = [0u8; 0];
    init(&mut ctx, Algorithm::AES_GCM_128, &key, None);
    assert!(algorithm(&ctx) == Algorithm::AES_GCM_128, "init algo");
    assert!(iv_size(&ctx) == 12, "GCM iv size");
    assert!(tag_size(&ctx) == 16, "GCM tag size");
    seal_ctx(&mut ctx, &mut dst, &mut tag, &iv, &[], &[]);
    reset(&mut ctx);
    assert!(algorithm(&ctx) == Algorithm::Invalid, "reset after init");
    return;
}
