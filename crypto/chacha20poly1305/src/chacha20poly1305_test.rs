use crate::chacha20poly1305::*;

#[derive(Clone, Copy)]
struct Vector {
    algo: &'static str,
    is_xchacha: bool,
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

fn vectors() -> [Vector; 2] {
    return [
    Vector {
        algo: "CHACHA20POLY1305",
        is_xchacha: false,
        key: "808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9f",
        iv: "070000004041424344454647",
        aad: "50515253c0c1c2c3c4c5c6c7",
        plaintext: "4c616469657320616e642047656e746c656d656e206f662074686520636c617373206f66202739393a204966204920636f756c64206f6666657220796f75206f6e6c79206f6e652074697020666f7220746865206675747572652c2073756e73637265656e20776f756c642062652069742e",
        ciphertext: "d31a8d34648e60db7b86afbc53ef7ec2a4aded51296e08fea9e2b5a736ee62d63dbea45e8ca9671282fafb69da92728b1a71de0a9e060b2905d6a5b67ecd3b3692ddbd7f2d778b8c9803aee328091b58fab324e4fad675945585808b4831d7bc3ff4def08e4b7a9de576d26586cec64b6116",
        tag: "1ae10b594f09e26a7e902ecbd0600691",
    },
    Vector {
        algo: "XCHACHA20POLY1305",
        is_xchacha: true,
        key: "808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9f",
        iv: "404142434445464748494a4b4c4d4e4f5051525354555657",
        aad: "50515253c0c1c2c3c4c5c6c7",
        plaintext: "4c616469657320616e642047656e746c656d656e206f662074686520636c617373206f66202739393a204966204920636f756c64206f6666657220796f75206f6e6c79206f6e652074697020666f7220746865206675747572652c2073756e73637265656e20776f756c642062652069742e",
        ciphertext: "bd6d179d3e83d43b9576579493c0e939572a1700252bfaccbed2902c21396cbb731c7f1b0b4aa6440bf3a82f4eda7e39ae64c6708c54c216cb96b72e1213b4522f8c9ba40db5d945b11b69b982c1bb9e3f3fac2bc369488f76b2383565d3fff921f9664c97637da9768812f615c68b13b52e",
        tag: "c0875924c1c7987947deafd8780acf49",
    },
    ];
}

#[test]
fn test_chacha20poly1305() {
    let impls = [crate::DEFAULT_IMPLEMENTATION];
    let vs = vectors();
    for impl_kind in impls {
        for v in vs {
            let key = decode_hex(v.key);
            let iv = decode_hex(v.iv);
            let aad = decode_hex(v.aad);
            let plaintext = decode_hex(v.plaintext);
            let ciphertext = decode_hex(v.ciphertext);
            let tag = decode_hex(v.tag);

            let mut ctx = Context::default();
            if v.is_xchacha {
                init_xchacha(&mut ctx, &key, impl_kind);
            } else {
                init(&mut ctx, &key, impl_kind);
            }

            let mut tag_buf = vec![0u8; TAG_SIZE];
            let mut dst = vec![0u8; plaintext.len()];
            seal(&mut ctx, &mut dst, &mut tag_buf, &iv, &aad, &plaintext);
            assert!(
                dst == ciphertext && tag_buf == tag,
                "{}/{:?}: seal expected ({}, {}), got ({}, {})",
                v.algo,
                impl_kind,
                v.ciphertext,
                v.tag,
                encode_hex(&dst),
                encode_hex(&tag_buf)
            );

            let mut opened = vec![0u8; ciphertext.len()];
            let ok = open(&mut ctx, &mut opened, &iv, &aad, &ciphertext, &tag);
            assert!(
                ok && opened == plaintext,
                "{}/{:?}: open expected ({}, true), got ({}, {})",
                v.algo,
                impl_kind,
                v.plaintext,
                encode_hex(&opened),
                ok
            );

            tag_buf[0] ^= 0xa5;
            let mut bad_dst = vec![0u8; ciphertext.len()];
            let ok = open(&mut ctx, &mut bad_dst, &iv, &aad, &ciphertext, &tag_buf);
            assert!(
                !ok,
                "{}/{:?}: expected false for open(bad_tag, aad, ciphertext)",
                v.algo, impl_kind
            );
            let mut zi = 0usize;
            while zi < bad_dst.len() {
                assert!(
                    bad_dst[zi] == 0,
                    "{}/{:?}: failed open did not zero dst[{}]",
                    v.algo,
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
                    "{}/{:?}: expected false for open(tag, aad, bad_ciphertext)",
                    v.algo, impl_kind
                );
            }

            if aad.len() > 0 {
                let mut bad_aad = aad.clone();
                bad_aad[0] ^= 0xa5;
                let mut bad_dst = vec![0u8; ciphertext.len()];
                let ok = open(&mut ctx, &mut bad_dst, &iv, &bad_aad, &ciphertext, &tag);
                assert!(
                    !ok,
                    "{}/{:?}: expected false for open(tag, bad_aad, ciphertext)",
                    v.algo, impl_kind
                );
            }

            reset(&mut ctx);
        }
    }
    return;
}
