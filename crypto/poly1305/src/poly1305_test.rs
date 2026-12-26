use crate::poly1305::*;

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

#[test]
fn test_poly1305() {
    // Test cases taken from poly1305-donna.
    let key: [u8; KEY_SIZE] = [
        0xee, 0xa6, 0xa7, 0x25, 0x1c, 0x1e, 0x72, 0x91, 0x6d, 0x11, 0xc2, 0xcb, 0x21, 0x4d, 0x3c,
        0x25, 0x25, 0x39, 0x12, 0x1d, 0x8e, 0x23, 0x4e, 0x65, 0x2d, 0x65, 0x1f, 0xa4, 0xc8, 0xcf,
        0xf8, 0x80,
    ];
    let msg: [u8; 131] = [
        0x8e, 0x99, 0x3b, 0x9f, 0x48, 0x68, 0x12, 0x73, 0xc2, 0x96, 0x50, 0xba, 0x32, 0xfc, 0x76,
        0xce, 0x48, 0x33, 0x2e, 0xa7, 0x16, 0x4d, 0x96, 0xa4, 0x47, 0x6f, 0xb8, 0xc5, 0x31, 0xa1,
        0x18, 0x6a, 0xc0, 0xdf, 0xc1, 0x7c, 0x98, 0xdc, 0xe8, 0x7b, 0x4d, 0xa7, 0xf0, 0x11, 0xec,
        0x48, 0xc9, 0x72, 0x71, 0xd2, 0xc2, 0x0f, 0x9b, 0x92, 0x8f, 0xe2, 0x27, 0x0d, 0x6f, 0xb8,
        0x63, 0xd5, 0x17, 0x38, 0xb4, 0x8e, 0xee, 0xe3, 0x14, 0xa7, 0xcc, 0x8a, 0xb9, 0x32, 0x16,
        0x45, 0x48, 0xe5, 0x26, 0xae, 0x90, 0x22, 0x43, 0x68, 0x51, 0x7a, 0xcf, 0xea, 0xbd, 0x6b,
        0xb3, 0x73, 0x2b, 0xc0, 0xe9, 0xda, 0x99, 0x83, 0x2b, 0x61, 0xca, 0x01, 0xb6, 0xde, 0x56,
        0x24, 0x4a, 0x9e, 0x88, 0xd5, 0xf9, 0xb3, 0x79, 0x73, 0xf6, 0x22, 0xa4, 0x3d, 0x14, 0xa6,
        0x59, 0x9b, 0x1f, 0x65, 0x4c, 0xb4, 0x5a, 0x74, 0xe3, 0x55, 0xa5,
    ];
    let tag: [u8; TAG_SIZE] = [
        0xf3, 0xff, 0xc7, 0x70, 0x3f, 0x94, 0x00, 0xe5, 0x2a, 0x7d, 0xfb, 0x4b, 0x3d, 0x33, 0x05,
        0xd9,
    ];
    let tag_str = encode_hex(&tag);

    // Verify - one-shot + compare
    let ok = verify(&tag, &msg, &key);
    assert!(ok, "one-shot verify call failed");

    // Sum - one-shot
    let mut derived_tag = [0u8; TAG_SIZE];
    sum(&mut derived_tag, &msg, &key);
    let derived_tag_str = encode_hex(&derived_tag);
    assert!(
        derived_tag_str == tag_str,
        "Expected {} for sum(msg, key), but got {} instead",
        tag_str,
        derived_tag_str
    );

    // Incremental
    let mut derived_tag = [0u8; TAG_SIZE];
    let mut ctx = Context::default();
    init(&mut ctx, &key);
    let read_lengths = [32usize, 64, 16, 8, 4, 2, 1, 1, 1, 1, 1];
    let mut off = 0usize;
    for read_length in read_lengths {
        let to_read = &msg[off..off + read_length];
        update(&mut ctx, to_read);
        off += read_length;
    }
    r#final(&mut ctx, &mut derived_tag);
    let derived_tag_str = encode_hex(&derived_tag);
    assert!(
        derived_tag_str == tag_str,
        "Expected {} for init/update/final - incremental, but got {} instead",
        tag_str,
        derived_tag_str
    );
    return;
}

#[test]
fn test_poly1305_rfc8439() {
    // RFC 8439 section 2.5.2.
    let key = decode_hex("85d6be7857556d337f4452fe42d506a80103808afb0db2fd4abff6af4149f51b");
    let msg = b"Cryptographic Forum Research Group";
    let expected = decode_hex("a8061dc1305136c6c22b8baf0c0127a9");

    let mut tag = [0u8; TAG_SIZE];
    sum(&mut tag, msg, &key);
    assert!(
        tag[..] == expected[..],
        "RFC 8439 oneshot expected {}, got {}",
        encode_hex(&expected),
        encode_hex(&tag)
    );
    assert!(verify(&expected, msg, &key), "RFC 8439 verify failed");

    // Split across the 16-byte block boundary, including a 1-byte chunk.
    let mut ctx = Context::default();
    init(&mut ctx, &key);
    let chunks = [1usize, 15, 16, 2];
    let mut off = 0usize;
    for n in chunks {
        update(&mut ctx, &msg[off..off + n]);
        off += n;
    }
    update(&mut ctx, &msg[off..]);
    let mut derived = [0u8; TAG_SIZE];
    r#final(&mut ctx, &mut derived);
    assert!(
        derived[..] == expected[..],
        "RFC 8439 incremental expected {}, got {}",
        encode_hex(&expected),
        encode_hex(&derived)
    );
    return;
}
