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
            scalar: "3d262fddf9ec8e88495266fea19a34d28882acef045104d0d1aae121700a779c984c24f8cdd78fbff44943eba368f54b29259a4f1c600ad3",
            point: "06fce640fa3487bfda5f6cf2d5263f8aad88334cbd07437f020f08f9814dc031ddbdc38c19c6da2583fa5429db94ada18aa7a7fb4ef8a086",
            product: "ce3e4ff95a60dc6697da1db1d85e6afbdf79b50a2412d7546d5f239fe14fbaadeb445fc66a01b0779d98223961111e21766282f73dd96b6f",
        },
        Scalarmult_Vector {
            scalar: "203d494428b8399352665ddca42f9de8fef600908e0d461cb021f8c538345dd77c3e4806e25f46d3315c44e0a5b4371282dd2c8d5be3095f",
            point: "0fbcc2f993cd56d3305b0b7d9e55d4c1a8fb5dbb52f8e9a1e9b6201b165d015894e56c4d3570bee52fe205e28a78b91cdfbde71ce8d157db",
            product: "884a02576239ff7a2f2f63b2db6a9ff37047ac13568e1e30fe63c4a7ad1b3ee3a5700df34321d62077e63633c575c1c954514e99da7c179d",
        },
    ];

    let mut i: usize = 0;
    while i < vectors.len() {
        let v = &vectors[i];
        let scalar: Vec<u8> = hex_decode(v.scalar);
        let point: Vec<u8> = hex_decode(v.point);
        let mut got: [u8; 56] = [0u8; 56];
        scalarmult(&mut got, &scalar, &point);
        let got_hex: String = hex_encode(&got);
        assert!(
            got_hex == v.product,
            "x448 scalar multiplication mismatch for vector {}, got {}",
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
            scalar: "9a8f4925d1519f5775cf46b04b5800d4ee9ee8bae8bc5565d498c28dd9c9baf574a9419744897391006382a6f127ab1d9ac2d8c0a598726b",
            point: "9b08f7cc31b7e3e67d22d5aea121074a273bd2b83de09c63faa73d2c22c5d9bbc836647241d953d40c5b12da88120d53177f80e532c41fa0",
        },
        Basepoint_Vector {
            scalar: "1c306a7ac2a0e2e0990b294470cba339e6453772b075811d8fad0d1d6927c120bb5ee8972b0d3e21374c9c921b09d1b0366f10b65173992d",
            point: "3eb7a829b0cd20f5bcfc0b599b6feccf6da4627107bdb0d4f345b43027d8b972fc3e34fb4232a13ca706dcb57aec3dae07bdc1c67bf33609",
        },
    ];

    let mut i: usize = 0;
    while i < vectors.len() {
        let v = &vectors[i];
        let scalar: Vec<u8> = hex_decode(v.scalar);
        let mut got: [u8; 56] = [0u8; 56];
        scalarmult_basepoint(&mut got, &scalar);
        let got_hex: String = hex_encode(&got);
        assert!(
            got_hex == v.point,
            "x448 basepoint mismatch for vector {}, got {}",
            i,
            got_hex
        );
        i += 1;
    }
    return;
}
