use crate::sha2::*;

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

fn repeat_a(n: usize) -> Vec<u8> {
    let mut data = Vec::with_capacity(n);
    let mut i = 0;
    while i < n {
        data.push(b'a');
        i += 1;
    }
    return data;
}

fn sha224_bytes(data: &[u8]) -> Vec<u8> {
    let mut ctx = Context_256::default();
    init_224(&mut ctx);
    update(&mut ctx, data);
    let mut out = vec![0u8; DIGEST_SIZE_224];
    r#final(&mut ctx, &mut out);
    return out;
}

fn sha256_bytes(data: &[u8]) -> Vec<u8> {
    let mut ctx = Context_256::default();
    init_256(&mut ctx);
    update(&mut ctx, data);
    let mut out = vec![0u8; DIGEST_SIZE_256];
    r#final(&mut ctx, &mut out);
    return out;
}

fn sha384_bytes(data: &[u8]) -> Vec<u8> {
    let mut ctx = Context_512::default();
    init_384(&mut ctx);
    update(&mut ctx, data);
    let mut out = vec![0u8; DIGEST_SIZE_384];
    r#final(&mut ctx, &mut out);
    return out;
}

fn sha512_bytes(data: &[u8]) -> Vec<u8> {
    let mut ctx = Context_512::default();
    init_512(&mut ctx);
    update(&mut ctx, data);
    let mut out = vec![0u8; DIGEST_SIZE_512];
    r#final(&mut ctx, &mut out);
    return out;
}

fn sha512_256_bytes(data: &[u8]) -> Vec<u8> {
    let mut ctx = Context_512::default();
    init_512_256(&mut ctx);
    update(&mut ctx, data);
    let mut out = vec![0u8; DIGEST_SIZE_512_256];
    r#final(&mut ctx, &mut out);
    return out;
}

#[test]
fn test_sha224_vectors() {
    let million_a = repeat_a(1_000_000);
    let vectors = [
        (
            "",
            "d14a028c2a3a2bc9476102bb288234c415a2b01f828ea62ac5b3e42f",
        ),
        ("abc", "23097d223405d8228642a477bda255b32aadbce4bda0b3f7e36c9da7"),
        (
            "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
            "75388b16512776cc5dba5da1fd890150b0c6455cb4f58b1952522525",
        ),
        (
            "abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu",
            "c97ca9a559850ce97a04a96def6d99a9e0e0e2ab14e6b8df265fc0b3",
        ),
    ];
    for v in vectors {
        let got = to_hex(&sha224_bytes(v.0.as_bytes()));
        assert!(got == v.1, "SHA-224({:?}): got {}, want {}", v.0, got, v.1);
    }
    let got = to_hex(&sha224_bytes(&million_a));
    let want = "20794655980c91d8bbb4c1ea97618a4bf03f42581948b2ee4ee7ad67";
    assert!(got == want, "SHA-224(1M a): got {}, want {}", got, want);
    return;
}

#[test]
fn test_sha256_vectors() {
    let vectors = [
        (
            "",
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        ),
        ("abc", "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
        (
            "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
        ),
        (
            "abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu",
            "cf5b16a778af8380036ce59e7b0492370b249b11e8f07a51afac45037afee9d1",
        ),
    ];
    for v in vectors {
        let got = to_hex(&sha256_bytes(v.0.as_bytes()));
        assert!(got == v.1, "SHA-256({:?}): got {}, want {}", v.0, got, v.1);
    }
    return;
}

#[test]
fn test_sha384_vectors() {
    let vectors = [
        (
            "",
            "38b060a751ac96384cd9327eb1b1e36a21fdb71114be07434c0cc7bf63f6e1da274edebfe76f65fbd51ad2f14898b95b",
        ),
        (
            "abc",
            "cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7",
        ),
        (
            "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
            "3391fdddfc8dc7393707a65b1b4709397cf8b1d162af05abfe8f450de5f36bc6b0455a8520bc4e6f5fe95b1fe3c8452b",
        ),
        (
            "abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu",
            "09330c33f71147e83d192fc782cd1b4753111b173b3b05d22fa08086e3b0f712fcc7c71a557e2db966c3e9fa91746039",
        ),
    ];
    for v in vectors {
        let got = to_hex(&sha384_bytes(v.0.as_bytes()));
        assert!(got == v.1, "SHA-384({:?}): got {}, want {}", v.0, got, v.1);
    }
    return;
}

#[test]
fn test_sha512_vectors() {
    let vectors = [
        (
            "",
            "cf83e1357eefb8bdf1542850d66d8007d620e4050b5715dc83f4a921d36ce9ce47d0d13c5d85f2b0ff8318d2877eec2f63b931bd47417a81a538327af927da3e",
        ),
        (
            "abc",
            "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f",
        ),
        (
            "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
            "204a8fc6dda82f0a0ced7beb8e08a41657c16ef468b228a8279be331a703c33596fd15c13b1b07f9aa1d3bea57789ca031ad85c7a71dd70354ec631238ca3445",
        ),
        (
            "abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu",
            "8e959b75dae313da8cf4f72814fc143f8f7779c6eb9f7fa17299aeadb6889018501d289e4900f7e4331b99dec4b5433ac7d329eeb6dd26545e96e55b874be909",
        ),
    ];
    for v in vectors {
        let got = to_hex(&sha512_bytes(v.0.as_bytes()));
        assert!(got == v.1, "SHA-512({:?}): got {}, want {}", v.0, got, v.1);
    }
    return;
}

#[test]
fn test_sha512_256_vectors() {
    let vectors = [
        ("abc", "53048e2681941ef99b2e29b76b4c7dabe4c2d0c634fc6d46e0e2f13107e7af23"),
        (
            "abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu",
            "3928e184fb8690f840da3988121d31be65cb9d3ef83ee6146feac861e19b563a",
        ),
    ];
    for v in vectors {
        let got = to_hex(&sha512_256_bytes(v.0.as_bytes()));
        assert!(
            got == v.1,
            "SHA-512/256({:?}): got {}, want {}",
            v.0,
            got,
            v.1
        );
    }
    return;
}

// test_incremental_matches_oneshot checks that chunked updates through both context types produce the same digest as a one-shot update, mirroring the incremental `hash_stream` comparison in test_core_crypto_hash.
#[test]
fn test_incremental_matches_oneshot() {
    let msg = b"abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu";
    let chunks = [0usize, 1, 7, 13, 31, 63, 64, 65, 100, msg.len()];

    let mut ctx256 = Context_256::default();
    init_256(&mut ctx256);
    let mut off = 0usize;
    for end in chunks {
        if end > off && end <= msg.len() {
            update(&mut ctx256, &msg[off..end]);
            off = end;
        }
    }
    if off < msg.len() {
        update(&mut ctx256, &msg[off..]);
    }
    let mut inc256 = vec![0u8; DIGEST_SIZE_256];
    r#final(&mut ctx256, &mut inc256);
    let one256 = sha256_bytes(msg);
    assert!(
        to_hex(&inc256) == to_hex(&one256),
        "SHA-256 incremental got {}, want {}",
        to_hex(&inc256),
        to_hex(&one256)
    );

    let mut ctx512 = Context_512::default();
    init_512(&mut ctx512);
    off = 0;
    for end in chunks {
        if end > off && end <= msg.len() {
            update(&mut ctx512, &msg[off..end]);
            off = end;
        }
    }
    if off < msg.len() {
        update(&mut ctx512, &msg[off..]);
    }
    let mut inc512 = vec![0u8; DIGEST_SIZE_512];
    r#final(&mut ctx512, &mut inc512);
    let one512 = sha512_bytes(msg);
    assert!(
        to_hex(&inc512) == to_hex(&one512),
        "SHA-512 incremental got {}, want {}",
        to_hex(&inc512),
        to_hex(&one512)
    );
    return;
}

#[test]
fn test_rolling_clone() {
    let data = b"the quick brown fox jumps over the lazy dog";
    let mut ctx = Context_256::default();
    let mut cloned = Context_256::default();
    init_256(&mut ctx);
    update(&mut ctx, data);
    clone(&mut cloned, &ctx);

    let mut first = vec![0u8; DIGEST_SIZE_256];
    final_with(&mut ctx, &mut first, true);
    assert!(
        ctx.is_initialized,
        "finalize_clone must leave ctx initialized"
    );
    let mut second = vec![0u8; DIGEST_SIZE_256];
    r#final(&mut ctx, &mut second);
    assert!(!ctx.is_initialized, "final must reset ctx");

    let mut third = vec![0u8; DIGEST_SIZE_256];
    r#final(&mut cloned, &mut third);
    assert!(
        to_hex(&first) == to_hex(&second) && to_hex(&second) == to_hex(&third),
        "rolling digests differ: {}, {}, {}",
        to_hex(&first),
        to_hex(&second),
        to_hex(&third)
    );

    let mut ctx512 = Context_512::default();
    let mut cloned512 = Context_512::default();
    init_384(&mut ctx512);
    update(&mut ctx512, data);
    clone(&mut cloned512, &ctx512);
    let mut a = vec![0u8; DIGEST_SIZE_384];
    final_with(&mut ctx512, &mut a, true);
    assert!(
        ctx512.is_initialized,
        "finalize_clone must leave ctx initialized"
    );
    let mut b = vec![0u8; DIGEST_SIZE_384];
    r#final(&mut ctx512, &mut b);
    let mut c = vec![0u8; DIGEST_SIZE_384];
    r#final(&mut cloned512, &mut c);
    assert!(
        to_hex(&a) == to_hex(&b) && to_hex(&b) == to_hex(&c),
        "SHA-384 rolling digests differ: {}, {}, {}",
        to_hex(&a),
        to_hex(&b),
        to_hex(&c)
    );

    reset(&mut ctx512);
    assert!(!ctx512.is_initialized, "reset clears initialized");
    assert!(
        !is_hardware_accelerated_256(),
        "portable sha2 has no 256-bit hardware acceleration"
    );
    assert!(
        !is_hardware_accelerated_512(),
        "portable sha2 has no 512-bit hardware acceleration"
    );
    return;
}

#[test]
fn test_oneshot_wrappers() {
    let empty: &[u8] = b"";
    let abc: &[u8] = b"abc";
    let long = b"abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu";

    let got = to_hex(&sha224(empty));
    let want = "d14a028c2a3a2bc9476102bb288234c415a2b01f828ea62ac5b3e42f";
    assert!(
        got == want,
        "one-shot SHA-224 empty: got {}, want {}",
        got,
        want
    );
    let got = to_hex(&sha224(abc));
    let want = "23097d223405d8228642a477bda255b32aadbce4bda0b3f7e36c9da7";
    assert!(
        got == want,
        "one-shot SHA-224 abc: got {}, want {}",
        got,
        want
    );
    assert!(
        sha224_bytes(long) == sha224(long),
        "one-shot SHA-224 long mismatch"
    );

    let got = to_hex(&sha256(empty));
    let want = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    assert!(
        got == want,
        "one-shot SHA-256 empty: got {}, want {}",
        got,
        want
    );
    let got = to_hex(&sha256(abc));
    let want = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    assert!(
        got == want,
        "one-shot SHA-256 abc: got {}, want {}",
        got,
        want
    );
    assert!(
        sha256_bytes(long) == sha256(long),
        "one-shot SHA-256 long mismatch"
    );

    let got = to_hex(&sha384(abc));
    let want = "cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7";
    assert!(
        got == want,
        "one-shot SHA-384 abc: got {}, want {}",
        got,
        want
    );
    assert!(
        sha384_bytes(long) == sha384(long),
        "one-shot SHA-384 long mismatch"
    );

    let got = to_hex(&sha512(abc));
    let want = "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f";
    assert!(
        got == want,
        "one-shot SHA-512 abc: got {}, want {}",
        got,
        want
    );
    assert!(
        sha512_bytes(long) == sha512(long),
        "one-shot SHA-512 long mismatch"
    );

    let got = to_hex(&sha512_256(abc));
    let want = "53048e2681941ef99b2e29b76b4c7dabe4c2d0c634fc6d46e0e2f13107e7af23";
    assert!(
        got == want,
        "one-shot SHA-512/256 abc: got {}, want {}",
        got,
        want
    );
    assert!(
        sha512_256_bytes(long) == sha512_256(long),
        "one-shot SHA-512/256 long mismatch"
    );
    return;
}

fn chunked_sha224(msg: &[u8], chunk: usize) -> [u8; DIGEST_SIZE_224] {
    let mut hasher = Sha224::new();
    let mut off = 0usize;
    while off < msg.len() {
        let end = if off + chunk < msg.len() {
            off + chunk
        } else {
            msg.len()
        };
        hasher.update(&msg[off..end]);
        off += chunk;
    }
    return hasher.finalize();
}

fn chunked_sha256(msg: &[u8], chunk: usize) -> [u8; DIGEST_SIZE_256] {
    let mut hasher = Sha256::new();
    let mut off = 0usize;
    while off < msg.len() {
        let end = if off + chunk < msg.len() {
            off + chunk
        } else {
            msg.len()
        };
        hasher.update(&msg[off..end]);
        off += chunk;
    }
    return hasher.finalize();
}

fn chunked_sha384(msg: &[u8], chunk: usize) -> [u8; DIGEST_SIZE_384] {
    let mut hasher = Sha384::new();
    let mut off = 0usize;
    while off < msg.len() {
        let end = if off + chunk < msg.len() {
            off + chunk
        } else {
            msg.len()
        };
        hasher.update(&msg[off..end]);
        off += chunk;
    }
    return hasher.finalize();
}

fn chunked_sha512(msg: &[u8], chunk: usize) -> [u8; DIGEST_SIZE_512] {
    let mut hasher = Sha512::new();
    let mut off = 0usize;
    while off < msg.len() {
        let end = if off + chunk < msg.len() {
            off + chunk
        } else {
            msg.len()
        };
        hasher.update(&msg[off..end]);
        off += chunk;
    }
    return hasher.finalize();
}

fn chunked_sha512_256(msg: &[u8], chunk: usize) -> [u8; DIGEST_SIZE_512_256] {
    let mut hasher = Sha512_256::new();
    let mut off = 0usize;
    while off < msg.len() {
        let end = if off + chunk < msg.len() {
            off + chunk
        } else {
            msg.len()
        };
        hasher.update(&msg[off..end]);
        off += chunk;
    }
    return hasher.finalize();
}

#[test]
fn test_incremental_hashers() {
    let msg = b"abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu";
    let chunks = [1usize, 2, 7, 16, 31, 63, 64, 65, 100, 1000];
    let mut i = 0usize;
    while i < chunks.len() {
        let chunk = chunks[i];
        assert!(
            chunked_sha224(msg, chunk) == sha224(msg),
            "incremental SHA-224 chunk {} mismatch",
            chunk
        );
        assert!(
            chunked_sha256(msg, chunk) == sha256(msg),
            "incremental SHA-256 chunk {} mismatch",
            chunk
        );
        assert!(
            chunked_sha384(msg, chunk) == sha384(msg),
            "incremental SHA-384 chunk {} mismatch",
            chunk
        );
        assert!(
            chunked_sha512(msg, chunk) == sha512(msg),
            "incremental SHA-512 chunk {} mismatch",
            chunk
        );
        assert!(
            chunked_sha512_256(msg, chunk) == sha512_256(msg),
            "incremental SHA-512/256 chunk {} mismatch",
            chunk
        );
        assert!(
            chunked_sha224(b"", chunk) == sha224(b"")
                && chunked_sha256(b"", chunk) == sha256(b"")
                && chunked_sha384(b"", chunk) == sha384(b"")
                && chunked_sha512(b"", chunk) == sha512(b"")
                && chunked_sha512_256(b"", chunk) == sha512_256(b""),
            "incremental empty message mismatch for chunk {}",
            chunk
        );
        i += 1;
    }

    let mut h = Sha256::new();
    h.update(b"ab");
    let snapshot = h;
    let cloned = h.clone();
    h.update(b"c");
    assert!(
        snapshot.finalize() == sha256(b"ab"),
        "SHA-256 copy snapshot mismatch"
    );
    assert!(
        cloned.finalize() == sha256(b"ab"),
        "SHA-256 clone snapshot mismatch"
    );
    assert!(
        h.finalize() == sha256(b"abc"),
        "SHA-256 continued hasher mismatch"
    );

    let mut hasher = Sha256::new();
    let written = match std::io::Write::write(&mut hasher, b"abc") {
        Ok(value) => value,
        Err(_) => panic!("std::io::Write::write failed for Sha256"),
    };
    assert!(written == 3, "Sha256 Write returned {}, want 3", written);
    let flushed = match std::io::Write::flush(&mut hasher) {
        Ok(_) => true,
        Err(_) => false,
    };
    assert!(flushed, "Sha256 Write::flush failed");
    assert!(
        hasher.finalize() == sha256(b"abc"),
        "Sha256 after Write mismatch"
    );
    return;
}

fn check_hmac_sha256(key: &[u8], data: &[u8], expected_hex: &str, label: &str) {
    let tag = hmac_sha256(key, data);
    let got = to_hex(&tag);
    assert!(
        got == expected_hex,
        "{}: got {}, want {}",
        label,
        got,
        expected_hex
    );
    assert!(
        verify_hmac_sha256(key, data, &tag),
        "{}: verify rejected valid tag",
        label
    );
    let mut bad = tag;
    bad[0] ^= 0x01;
    assert!(
        !verify_hmac_sha256(key, data, &bad),
        "{}: verify accepted modified tag",
        label
    );
    assert!(
        !verify_hmac_sha256(key, data, &tag[0..31]),
        "{}: verify accepted short tag",
        label
    );
    let parts: [&[u8]; 1] = [data];
    assert!(
        hmac_sha256_parts(key, &parts) == tag,
        "{}: parts digest mismatch",
        label
    );
    return;
}

#[test]
fn test_hmac_sha256_vectors() {
    let key1 = [0x0bu8; 20];
    check_hmac_sha256(
        &key1,
        b"Hi There",
        "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7",
        "RFC 4231 case 1",
    );
    check_hmac_sha256(
        b"Jefe",
        b"what do ya want for nothing?",
        "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843",
        "RFC 4231 case 2",
    );
    let key3 = [0xaau8; 20];
    let data3 = [0xddu8; 50];
    check_hmac_sha256(
        &key3,
        &data3,
        "773ea91e36800e46854db8ebd09181a72959098b3ef8c122d9635514ced565fe",
        "RFC 4231 case 3",
    );
    let key4 = [
        0x01u8, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
        0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19,
    ];
    let data4 = [0xcdu8; 50];
    check_hmac_sha256(
        &key4,
        &data4,
        "82558a389a443c0ea4cc819899f2083a85f0faa3e578f8077a2e3ff46729665b",
        "RFC 4231 case 4",
    );
    let key6 = [0xaau8; 131];
    check_hmac_sha256(
        &key6,
        b"Test Using Larger Than Block-Size Key - Hash Key First",
        "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54",
        "RFC 4231 case 6",
    );
    let key7 = [0xaau8; 131];
    let data7 = b"This is a test using a larger than block-size key and a larger than block-size data. The key needs to be hashed before being used by the HMAC algorithm.";
    check_hmac_sha256(
        &key7,
        data7,
        "9b09ffa71b942fcb27635fbcd5b0e944bfdc63644f0713938a7f51535c3a35e2",
        "RFC 4231 case 7",
    );

    let parts: [&[u8]; 4] = [&data7[0..7], &data7[7..40], &data7[40..90], &data7[90..]];
    let parts_tag = hmac_sha256_parts(&key7, &parts);
    let got = to_hex(&parts_tag);
    let want = "9b09ffa71b942fcb27635fbcd5b0e944bfdc63644f0713938a7f51535c3a35e2";
    assert!(
        got == want,
        "RFC 4231 case 7 parts: got {}, want {}",
        got,
        want
    );
    assert!(
        verify_hmac_sha256(&key7, data7, &parts_tag),
        "case 7 parts verify failed"
    );

    let no_parts: [&[u8]; 0] = [];
    assert!(
        hmac_sha256_parts(b"key", &no_parts) == hmac_sha256(b"key", b""),
        "hmac_sha256_parts with no parts mismatch"
    );
    return;
}
