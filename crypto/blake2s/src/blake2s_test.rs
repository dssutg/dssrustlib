use crate::blake2s::*;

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
fn test_blake2s_vectors() {
    let vectors = [
        (
            "",
            "69217a3079908094e11121d042354a7c1f55b6482ca1a51e1b250dfd1ed0eef9",
        ),
        (
            "The quick brown fox jumps over the lazy dog",
            "606beeec743ccbeff6cbcdf5d5302aa855c256c29b88c8ed331ea1a6bf3c8812",
        ),
    ];
    for v in vectors {
        let mut ctx = Context::default();
        init(&mut ctx);
        update(&mut ctx, v.0.as_bytes());
        let mut digest = [0u8; DIGEST_SIZE];
        r#final(&mut ctx, &mut digest);
        let got = to_hex(&digest);
        assert!(got == v.1, "BLAKE2s({:?}): got {}, want {}", v.0, got, v.1);
    }
    return;
}

#[test]
fn test_blake2s_self() {
    let expected: [u8; 32] = [
        0x6A, 0x41, 0x1F, 0x08, 0xCE, 0x25, 0xAD, 0xCD, 0xFB, 0x02, 0xAB, 0xA6, 0x41, 0x45, 0x1C,
        0xEC, 0x53, 0xC5, 0x98, 0xB2, 0x4F, 0x4F, 0xC7, 0x87, 0xFB, 0xDC, 0x88, 0x79, 0x7F, 0x4C,
        0x1D, 0xFE,
    ];
    let md_lens = [16usize, 20, 28, 32];
    let src_lens = [0usize, 3, 64, 65, 255, 1024];

    let mut buf = [0u8; 1024];
    let mut md = [0u8; 32];
    let mut key = [0u8; 32];

    let mut ctx = Context::default();
    init(&mut ctx);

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
        "blake2s/self-test: Expected: {} Got {}",
        expected_str,
        actual_str
    );
    return;
}

// test_rolling_clone exercises clone, finalize_clone, reset, and a smaller configured digest size in a wider destination buffer.
#[test]
fn test_rolling_clone() {
    let msg = b"the quick brown fox jumps over the lazy dog";
    let mut ctx = Context::default();
    let mut cloned = Context::default();
    init(&mut ctx);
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
        "rolling BLAKE2s digests differ: {}, {}, {}",
        to_hex(&first),
        to_hex(&second),
        to_hex(&third)
    );

    let mut ctx2 = Context::default();
    init_with(&mut ctx2, 16);
    update(&mut ctx2, msg);
    let mut wide = [0xAAu8; 32];
    r#final(&mut ctx2, &mut wide);
    assert!(
        wide[16] == 0xAAu8,
        "BLAKE2s/16 must not overwrite bytes past configured digest size"
    );

    reset(&mut ctx2);
    assert!(!ctx2.is_initialized, "reset is a no-op after final reset");
    return;
}
