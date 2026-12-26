use crate::blake2b::*;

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

fn selftest_seq(dst: &mut [u8], seed: u32) {
    let mut a: u32 = 0xdead4badu32.wrapping_mul(seed);
    let mut b: u32 = 1;
    let mut i = 0;
    while i < dst.len() {
        let next = a.wrapping_add(b);
        a = b;
        b = next;
        dst[i] = (b >> 24) as u8;
        i += 1;
    }
    return;
}

#[test]
fn test_blake2b_vectors() {
    let vectors = [
        (
            "",
            "786a02f742015903c6c6fd852552d272912f4740e15847618a86e217f71f5419d25e1031afee585313896444934eb04b903a685b1448b755d56f701afe9be2ce",
        ),
        (
            "The quick brown fox jumps over the lazy dog",
            "a8add4bdddfd93e4877d2746e62817b116364a1fa7bc148d95090bc7333b3673f82401cf7aa2e4cb1ecd90296e3f14cb5413f8ed77be73045b13914cdcd6a918",
        ),
    ];
    for v in vectors {
        let mut ctx = Context::default();
        init(&mut ctx);
        update(&mut ctx, v.0.as_bytes());
        let mut digest = [0u8; DIGEST_SIZE];
        r#final(&mut ctx, &mut digest);
        let got = to_hex(&digest);
        assert!(got == v.1, "BLAKE2b({:?}): got {}, want {}", v.0, got, v.1);
    }
    return;
}

#[test]
fn test_blake2b_self() {
    let expected: [u8; 32] = [
        0xC2, 0x3A, 0x78, 0x00, 0xD9, 0x81, 0x23, 0xBD, 0x10, 0xF5, 0x06, 0xC6, 0x1E, 0x29, 0xDA,
        0x56, 0x03, 0xD7, 0x63, 0xB8, 0xBB, 0xAD, 0x2E, 0x73, 0x7F, 0x5E, 0x76, 0x5A, 0x7B, 0xCC,
        0xD4, 0x75,
    ];
    let md_lens = [20usize, 32, 48, 64];
    let src_lens = [0usize, 3, 128, 129, 255, 1024];

    let mut buf = [0u8; 1024];
    let mut md = [0u8; 64];
    let mut key = [0u8; 64];

    let mut ctx = Context::default();
    init_with(&mut ctx, 32);

    for md_len in md_lens {
        for src_len in src_lens {
            selftest_seq(&mut buf[..src_len], src_len as u32);

            {
                let mut c = Context::default();
                init_with(&mut c, md_len);
                update(&mut c, &buf[..src_len]);
                r#final(&mut c, &mut md[..md_len]);
            }
            update(&mut ctx, &md[..md_len]);

            selftest_seq(&mut key[..md_len], md_len as u32);
            {
                let mut c = Context::default();
                init_mac_with(&mut c, &key[..md_len], md_len);
                update(&mut c, &buf[..src_len]);
                r#final(&mut c, &mut md[..md_len]);
            }
            update(&mut ctx, &md[..md_len]);
        }
    }

    let mut got = [0u8; 32];
    r#final(&mut ctx, &mut got);

    let expected_str = to_hex(&expected);
    let actual_str = to_hex(&got);
    assert!(
        expected_str == actual_str,
        "blake2b/self-test: Expected: {} Got {}",
        expected_str,
        actual_str
    );
    return;
}

#[test]
fn test_rolling_clone() {
    let msg = b"the quick brown fox jumps over the lazy dog";
    let mut ctx = Context::default();
    let mut cloned = Context::default();
    init_with(&mut ctx, 32);
    update(&mut ctx, msg);
    clone(&mut cloned, &ctx);

    let mut first = [0u8; 32];
    final_with(&mut ctx, &mut first, true);
    assert!(
        ctx.is_initialized,
        "finalize_clone must leave ctx initialized"
    );
    let mut second = [0u8; 32];
    r#final(&mut ctx, &mut second);
    assert!(!ctx.is_initialized, "final must reset ctx");
    let mut third = [0u8; 32];
    r#final(&mut cloned, &mut third);
    assert!(
        to_hex(&first) == to_hex(&second) && to_hex(&second) == to_hex(&third),
        "rolling BLAKE2b digests differ: {}, {}, {}",
        to_hex(&first),
        to_hex(&second),
        to_hex(&third)
    );

    let mut ctx2 = Context::default();
    init_with(&mut ctx2, 32);
    update(&mut ctx2, msg);
    let mut wide = [0xAAu8; 64];
    r#final(&mut ctx2, &mut wide);
    assert!(
        to_hex(&wide[..32]) == to_hex(&first),
        "BLAKE2b/32 digest mismatch in wide buffer: got {}, want {}",
        to_hex(&wide[..32]),
        to_hex(&first)
    );
    assert!(
        wide[32] == 0xAAu8,
        "BLAKE2b/32 must not overwrite bytes past configured digest size"
    );

    reset(&mut ctx2);
    assert!(!ctx2.is_initialized, "reset is a no-op after final reset");
    return;
}
