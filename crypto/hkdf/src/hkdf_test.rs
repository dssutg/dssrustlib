use crate::hkdf::*;
use crate::Algorithm;

fn hex_nibble(c: u8) -> u8 {
    if c.is_ascii_digit() {
        return c - b'0';
    }
    if (b'a'..=b'f').contains(&c) {
        return c - b'a' + 10;
    }
    panic!("invalid hex digit");
}

fn from_hex(s: &str) -> Vec<u8> {
    let bytes = s.as_bytes();
    let n = bytes.len() / 2;
    let mut out = Vec::with_capacity(n);
    let mut i = 0;
    while i < n {
        let hi = hex_nibble(bytes[i * 2]);
        let lo = hex_nibble(bytes[i * 2 + 1]);
        out.push((hi << 4) | lo);
        i += 1;
    }
    return out;
}

fn to_hex(bytes: &[u8]) -> String {
    let table = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        out.push(table[(b >> 4) as usize] as char);
        out.push(table[(b & 0x0f) as usize] as char);
        i += 1;
    }
    return out;
}

#[test]
fn test_hkdf() {
    let vectors = [
        (
            Algorithm::SHA256,
            "0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b",
            "000102030405060708090a0b0c",
            "f0f1f2f3f4f5f6f7f8f9",
            "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865",
        ),
        (
            Algorithm::SHA256,
            "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f404142434445464748494a4b4c4d4e4f",
            "606162636465666768696a6b6c6d6e6f707172737475767778797a7b7c7d7e7f808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9fa0a1a2a3a4a5a6a7a8a9aaabacadaeaf",
            "b0b1b2b3b4b5b6b7b8b9babbbcbdbebfc0c1c2c3c4c5c6c7c8c9cacbcccdcecfd0d1d2d3d4d5d6d7d8d9dadbdcdddedfe0e1e2e3e4e5e6e7e8e9eaebecedeeeff0f1f2f3f4f5f6f7f8f9fafbfcfdfeff",
            "b11e398dc80327a1c8e7f78c596a49344f012eda2d4efad8a050cc4c19afa97c59045a99cac7827271cb41c65e590e09da3275600c2f09b8367793a9aca3db71cc30c58179ec3e87c14c01d5c1f3434f1d87",
        ),
        (
            Algorithm::SHA256,
            "0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b",
            "",
            "",
            "8da4e775a563c18f715f802a063c5a31b8a11f5c5ee1879ec3454e5f3c738d2d9d201395faa4b61a96c8",
        ),
    ];

    let mut i = 0;
    while i < vectors.len() {
        let v = vectors[i];
        let algo = v.0;
        let ikm = from_hex(v.1);
        let salt = from_hex(v.2);
        let info = from_hex(v.3);
        let want = v.4;
        let mut dst = vec![0u8; want.len() / 2];

        extract_and_expand(algo, &salt, &ikm, &info, &mut dst);

        let got = to_hex(&dst);
        assert!(
            got == want,
            "HKDF-{:?}: expected {} for ikm {}, salt {}, info {}, got {}",
            algo,
            want,
            v.1,
            v.2,
            v.3,
            got
        );
        i += 1;
    }
    return;
}

// test_extract_expand_split checks that extract followed by expand matches extract_and_expand and that a zero-length destination is a no-op.
#[test]
fn test_extract_expand_split() {
    let ikm = from_hex("0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b");
    let salt = from_hex("000102030405060708090a0b0c");
    let info = from_hex("f0f1f2f3f4f5f6f7f8f9");
    let want =
        "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865";

    let mut combined = vec![0u8; 42];
    extract_and_expand(Algorithm::SHA256, &salt, &ikm, &info, &mut combined);

    let mut prk = [0u8; 32];
    extract(Algorithm::SHA256, &salt, &ikm, &mut prk);
    let mut split = vec![0u8; 42];
    expand(Algorithm::SHA256, &prk, &info, &mut split);

    assert!(
        to_hex(&combined) == to_hex(&split),
        "HKDF split mismatch: combined {}, split {}",
        to_hex(&combined),
        to_hex(&split)
    );
    assert!(
        to_hex(&split) == want,
        "HKDF split vector mismatch: got {}, want {}",
        to_hex(&split),
        want
    );

    let mut empty: [u8; 0] = [];
    expand(Algorithm::SHA256, &prk, &info, &mut empty);
    return;
}
