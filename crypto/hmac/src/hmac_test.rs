use crate::*;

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
fn test_hmac() {
    let key0 = [0x0bu8; 20];
    let key1 = b"Jefe";
    let key2 = [0xaau8; 20];
    let key3: [u8; 25] = [
        0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
        0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19,
    ];
    let key4 = [0x0cu8; 20];
    let key5 = [0xaau8; 131];
    let key6 = [0xaau8; 131];

    let msg0 = b"Hi There";
    let msg1 = b"what do ya want for nothing?";
    let msg2 = [0xddu8; 50];
    let msg3 = [0xcdu8; 50];
    let msg4 = b"Test With Truncation";
    let msg5 = b"Test Using Larger Than Block-Size Key - Hash Key First";
    let msg6 = b"This is a test using a larger than block-size key and a larger than block-size data. The key needs to be hashed before being used by the HMAC algorithm.";

    let keys: [&[u8]; 7] = [&key0, key1, &key2, &key3, &key4, &key5, &key6];
    let msgs: [&[u8]; 7] = [msg0, msg1, &msg2, &msg3, msg4, msg5, msg6];
    let tags_sha256: [&str; 7] = [
        "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7",
        "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843",
        "773ea91e36800e46854db8ebd09181a72959098b3ef8c122d9635514ced565fe",
        "82558a389a443c0ea4cc819899f2083a85f0faa3e578f8077a2e3ff46729665b",
        "a3b6167473100ee06e0c796c2955552b",
        "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54",
        "9b09ffa71b942fcb27635fbcd5b0e944bfdc63644f0713938a7f51535c3a35e2",
    ];

    let algo = Algorithm::SHA256;
    let mut tag = [0u8; 64];

    let mut i = 0;
    while i < 7 {
        let dst = &mut tag[..32];
        let key = keys[i];
        let msg = msgs[i];

        let mut ctx = Context::default();
        init(&mut ctx, algo, key);
        assert!(
            algorithm(&ctx) == algo,
            "hmac algorithm mismatch: got {:?}, want SHA256",
            algorithm(&ctx)
        );
        assert!(
            tag_size(&ctx) == 32,
            "hmac tag_size mismatch: got {}, want 32",
            tag_size(&ctx)
        );
        update(&mut ctx, msg);
        r#final(&mut ctx, dst);

        let expected_str = tags_sha256[i];
        let tag_len = expected_str.len() / 2;
        let dst_str = to_hex(&dst[..tag_len]);
        assert!(
            dst_str == expected_str,
            "HMAC-SHA256/incremental: expected {} for key {}, msg {}, got {}",
            expected_str,
            to_hex(key),
            to_hex(msg),
            dst_str
        );

        // sum overwrites the whole digest slice.
        sum(algo, dst, msg, key);
        let oneshot_str = to_hex(&dst[..tag_len]);
        assert!(
            oneshot_str == expected_str,
            "HMAC-SHA256/oneshot: expected {} for key {}, msg {}, got {}",
            expected_str,
            to_hex(key),
            to_hex(msg),
            oneshot_str
        );

        assert!(
            verify(algo, dst, msg, key),
            "HMAC-SHA256/verify rejected valid full tag for case {}",
            i
        );
        if tag_len != 32 {
            // crypto/hmac does not support truncation: verify requires the exact tag size.
            assert!(
                !verify(algo, &dst[..tag_len], msg, key),
                "HMAC-SHA256/verify accepted a truncated tag for case {}",
                i
            );
        }
        i += 1;
    }
    return;
}

// test_hmac_clone_and_reset exercises the streaming clone/reset helpers.
#[test]
fn test_hmac_clone_and_reset() {
    let key = b"Jefe";
    let msg = b"what do ya want for nothing?";
    let mut ctx = Context::default();
    init(&mut ctx, Algorithm::SHA256, key);
    update(&mut ctx, b"what do ya want ");
    let mut cloned = Context::default();
    clone(&mut cloned, &ctx);
    update(&mut ctx, b"for nothing?");
    update(&mut cloned, b"for nothing?");

    let mut a = [0u8; 32];
    let mut b = [0u8; 32];
    r#final(&mut ctx, &mut a);
    r#final(&mut cloned, &mut b);
    assert!(
        a == b,
        "HMAC clone divergence: got {}, want {}",
        to_hex(&a),
        to_hex(&b)
    );
    assert!(
        !verify(Algorithm::SHA256, &a, msg, b"wrong key"),
        "bad key verified"
    );
    assert!(
        !verify(Algorithm::SHA256, &a[..31], msg, key),
        "wrong tag length verified"
    );

    reset(&mut ctx);
    return;
}
