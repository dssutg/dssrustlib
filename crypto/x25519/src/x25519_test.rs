use crate::*;

struct Scalarmult_Vector {
    scalar: &'static str,
    point: &'static str,
    product: &'static str,
}

struct Basepoint_Vector {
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
fn test_scalarmult_rfc7748() {
    let vectors: [Scalarmult_Vector; 2] = [
        Scalarmult_Vector {
            scalar: "a546e36bf0527c9d3b16154b82465edd62144c0ac1fc5a18506a2244ba449ac4",
            point: "e6db6867583030db3594c1a424b15f7c726624ec26b3353b10a903a6d0ab1c4c",
            product: "c3da55379de9c6908e94ea4df28d084f32eccf03491c71f754b4075577a28552",
        },
        Scalarmult_Vector {
            scalar: "4b66e9d4d1b4673c5ad22691957d6af5c11b6421e0ea01d42ca4169e7918ba0d",
            point: "e5210f12786811d3f4b7959d0538ae2c31dbe7106fc03c3efc4cd549c715a493",
            product: "95cbde9476e8907d7aade45cb4b873f88b595a68799fa152e6f8f7647aac7957",
        },
    ];

    let mut i: usize = 0;
    while i < vectors.len() {
        let v = &vectors[i];
        let scalar: Vec<u8> = hex_decode(v.scalar);
        let point: Vec<u8> = hex_decode(v.point);
        let mut got: [u8; 32] = [0u8; 32];
        scalarmult(&mut got, &scalar, &point);
        let got_hex: String = hex_encode(&got);
        assert!(
            got_hex == v.product,
            "failed to deserialize/test x25519 vector {}, got {}",
            i,
            got_hex
        );
        i += 1;
    }
    return;
}

#[test]
fn test_scalarmult_basepoint_rfc7748() {
    let vectors: [Basepoint_Vector; 2] = [
        Basepoint_Vector {
            scalar: "77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a",
            point: "8520f0098930a754748b7ddcb43ef75a0dbf3a0d26381af4eba4a98eaa9b4e6a",
        },
        Basepoint_Vector {
            scalar: "5dab087e624a8a4b79e17f8b83800ee66f3bb1292618b6fd1c2f8b27ff88e0eb",
            point: "de9edb7d7b7dc1b4d35b61c2ece435373f8343c85b78674dadfc7e146f882b4f",
        },
    ];

    let mut i: usize = 0;
    while i < vectors.len() {
        let v = &vectors[i];
        let scalar: Vec<u8> = hex_decode(v.scalar);
        let mut got: [u8; 32] = [0u8; 32];
        scalarmult_basepoint(&mut got, &scalar);
        let got_hex: String = hex_encode(&got);
        assert!(
            got_hex == v.point,
            "basepoint mismatch for vector {}, got {}",
            i,
            got_hex
        );
        i += 1;
    }
    return;
}

#[test]
fn test_scalarmult_zero_point_is_zero() {
    // A low-order/all-zero u-coordinate produces an all-zero shared secret.
    let scalar: [u8; 32] = [
        0x77, 0x07, 0x6d, 0x0a, 0x73, 0x18, 0xa5, 0x7d, 0x3c, 0x16, 0xc1, 0x72, 0x51, 0xb2, 0x66,
        0x45, 0xdf, 0x4c, 0x2f, 0x87, 0xeb, 0xc0, 0x99, 0x2a, 0xb1, 0x77, 0xfb, 0xa5, 0x1d, 0xb9,
        0x2c, 0x2a,
    ];
    let point: [u8; 32] = [0u8; 32];
    let mut got: [u8; 32] = [0u8; 32];
    scalarmult(&mut got, &scalar, &point);
    let want: [u8; 32] = [0u8; 32];
    let mut i: usize = 0;
    while i < 32 {
        assert!(got[i] == want[i], "expected all-zero result");
        i += 1;
    }
    return;
}
