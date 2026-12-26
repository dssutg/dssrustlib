use crate::derive;
use crate::derive_with;
use crate::Parameters;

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

fn hex_decode(s: &str) -> Vec<u8> {
    let bytes = s.as_bytes();
    assert!((bytes.len() & 1) == 0, "hex decode: odd length");
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut i = 0usize;
    while i < bytes.len() {
        let hi = hex_nibble(bytes[i]);
        let lo = hex_nibble(bytes[i + 1]);
        out.push((hi << 4) | lo);
        i += 2;
    }
    return out;
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
        i += 1;
    }
    return out;
}

#[test]
fn test_argon2id() {
    let params = Parameters {
        memory_size: 32,
        passes: 3,
        parallelism: 4,
    };
    let password_hex = "0101010101010101010101010101010101010101010101010101010101010101";
    let salt_hex = "02020202020202020202020202020202";
    let secret_hex = "0303030303030303";
    let ad_hex = "040404040404040404040404";
    let want = "0d640df58d78766c08c037a34a8b53c9d01ef0452d75b65eb52520e96b01e659";

    let password = hex_decode(password_hex);
    let salt = hex_decode(salt_hex);
    let secret = hex_decode(secret_hex);
    let ad = hex_decode(ad_hex);
    let mut tag = vec![0u8; want.len() / 2];

    derive_with(&params, &password, &salt, &mut tag, &secret, &ad, true);

    let got = hex_encode(&tag);
    assert!(
        got == want,
        "argon2id: expected {} for input of ({}, {}, {}, {}), got {}",
        want,
        password_hex,
        salt_hex,
        secret_hex,
        ad_hex,
        got
    );
    return;
}

// test_derive_defaults checks that `derive` is equivalent to `derive_with` with empty secret/ad and sanitization enabled.
#[test]
fn test_derive_defaults() {
    let params = Parameters {
        memory_size: 32,
        passes: 1,
        parallelism: 1,
    };
    let password = b"password";
    let salt = b"somesalt12345678";
    let mut a = [0u8; 32];
    let mut b = [0u8; 32];
    let mut c = [0u8; 32];

    derive(&params, password, salt, &mut a);
    derive_with(&params, password, salt, &mut b, &[], &[], true);
    derive_with(&params, password, salt, &mut c, &[], &[], false);

    assert!(a == b, "derive should match derive_with defaults");
    assert!(b == c, "sanitize flag should not affect the tag");
    return;
}

#[test]
#[should_panic(expected = "crypto/argon2id: invalid dst size")]
fn test_invalid_tag_too_small() {
    let params = Parameters {
        memory_size: 32,
        passes: 1,
        parallelism: 1,
    };
    let mut tag = [0u8; 3];
    derive(&params, b"password", b"salt", &mut tag);
    return;
}

#[test]
#[should_panic(expected = "crypto/argon2id: invalid parallelism")]
fn test_invalid_parallelism() {
    let params = Parameters {
        memory_size: 32,
        passes: 1,
        parallelism: 0,
    };
    let mut tag = [0u8; 32];
    derive(&params, b"password", b"salt", &mut tag);
    return;
}

#[test]
#[should_panic(expected = "crypto/argon2id: invalid passes")]
fn test_invalid_passes() {
    let params = Parameters {
        memory_size: 32,
        passes: 0,
        parallelism: 1,
    };
    let mut tag = [0u8; 32];
    derive(&params, b"password", b"salt", &mut tag);
    return;
}

#[test]
#[should_panic(expected = "crypto/argon2id: insufficient memory size")]
fn test_insufficient_memory() {
    let params = Parameters {
        memory_size: 7,
        passes: 1,
        parallelism: 1,
    };
    let mut tag = [0u8; 32];
    derive(&params, b"password", b"salt", &mut tag);
    return;
}
