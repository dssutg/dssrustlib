use crate::sha3::*;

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

fn sha3_bytes(init: fn(&mut Context), data: &[u8], digest_size: usize) -> Vec<u8> {
    let mut ctx = Context::default();
    init(&mut ctx);
    update(&mut ctx, data);
    let mut out = vec![0u8; digest_size];
    r#final(&mut ctx, &mut out);
    return out;
}

#[test]
fn test_sha3_224_vectors() {
    let vectors = [
        (
            "",
            "6b4e03423667dbb73b6e15454f0eb1abd4597f9a1b078e3f5b5a6bc7",
        ),
        (
            "abc",
            "e642824c3f8cf24ad09234ee7d3c766fc9a3a5168d0c94ad73b46fdf",
        ),
        (
            "abcdbcdecdefdefgefghfghighijhi",
            "10241ac5187380bd501192e4e56b5280908727dd8fe0d10d4e5ad91e",
        ),
        (
            "jkijkljklmklmnlmnomnopnopq",
            "fd645fe07d814c397e85e85f92fe58b949f55efa4d3468b2468da45a",
        ),
        (
            "a",
            "9e86ff69557ca95f405f081269685b38e3a819b309ee942f482b6a8b",
        ),
        (
            "01234567012345670123456701234567",
            "6961f694b2ff3ed6f0c830d2c66da0c5e7ca9445f7c0dca679171112",
        ),
        (
            "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
            "8a24108b154ada21c9fd5574494479ba5c7e7ab76ef264ead0fcce33",
        ),
        (
            "abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu",
            "543e6868e1666c1a643630df77367ae5a62a85070a51c14cbf665cbc",
        ),
    ];
    for v in vectors {
        let got = to_hex(&sha3_bytes(init_224, v.0.as_bytes(), DIGEST_SIZE_224));
        assert!(got == v.1, "SHA3-224({:?}): got {}, want {}", v.0, got, v.1);
    }
    return;
}

#[test]
fn test_sha3_256_vectors() {
    let vectors = [
        (
            "",
            "a7ffc6f8bf1ed76651c14756a061d662f580ff4de43b49fa82d80a4b80f8434a",
        ),
        (
            "abc",
            "3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532",
        ),
        (
            "abcdbcdecdefdefgefghfghighijhi",
            "565ada1ced21278cfaffdde00dea0107964121ac25e4e978abc59412be74550a",
        ),
        (
            "jkijkljklmklmnlmnomnopnopq",
            "8cc1709d520f495ce972ece48b0d2e1f74ec80d53bc5c47457142158fae15d98",
        ),
        (
            "a",
            "80084bf2fba02475726feb2cab2d8215eab14bc6bdd8bfb2c8151257032ecd8b",
        ),
        (
            "01234567012345670123456701234567",
            "e4786de5f88f7d374b7288f225ea9f2f7654da200bab5d417e1fb52d49202767",
        ),
        (
            "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
            "41c0dba2a9d6240849100376a8235e2c82e1b9998a999e21db32dd97496d3376",
        ),
        (
            "abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu",
            "916f6061fe879741ca6469b43971dfdb28b1a32dc36cb3254e812be27aad1d18",
        ),
    ];
    for v in vectors {
        let got = to_hex(&sha3_bytes(init_256, v.0.as_bytes(), DIGEST_SIZE_256));
        assert!(got == v.1, "SHA3-256({:?}): got {}, want {}", v.0, got, v.1);
    }
    return;
}

#[test]
fn test_sha3_384_vectors() {
    let vectors = [
        (
            "",
            "0c63a75b845e4f7d01107d852e4c2485c51a50aaaa94fc61995e71bbee983a2ac3713831264adb47fb6bd1e058d5f004",
        ),
        (
            "abc",
            "ec01498288516fc926459f58e2c6ad8df9b473cb0fc08c2596da7cf0e49be4b298d88cea927ac7f539f1edf228376d25",
        ),
        (
            "abcdbcdecdefdefgefghfghighijhi",
            "9aa92dbb716ebb573def0d5e3cdd28d6add38ada310b602b8916e690a3257b7144e5ddd3d0dbbc559c48480d34d57a9a",
        ),
        (
            "jkijkljklmklmnlmnomnopnopq",
            "77c90323d7392bcdee8a3e7f74f19f47b7d1b1a825ac6a2d8d882a72317879cc26597035f1fc24fe65090b125a691282",
        ),
        (
            "a",
            "1815f774f320491b48569efec794d249eeb59aae46d22bf77dafe25c5edc28d7ea44f93ee1234aa88f61c91912a4ccd9",
        ),
        (
            "01234567012345670123456701234567",
            "51072590ad4c51b27ff8265590d74f92de7cc55284168e414ca960087c693285b08a283c6b19d77632994cb9eb93f1be",
        ),
        (
            "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
            "991c665755eb3a4b6bbdfb75c78a492e8c56a22c5c4d7e429bfdbc32b9d4ad5aa04a1f076e62fea19eef51acd0657c22",
        ),
        (
            "abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu",
            "79407d3b5916b59c3e30b09822974791c313fb9ecc849e406f23592d04f625dc8c709b98b43b3852b337216179aa7fc7",
        ),
    ];
    for v in vectors {
        let got = to_hex(&sha3_bytes(init_384, v.0.as_bytes(), DIGEST_SIZE_384));
        assert!(got == v.1, "SHA3-384({:?}): got {}, want {}", v.0, got, v.1);
    }
    return;
}

#[test]
fn test_sha3_512_vectors() {
    let vectors = [
        (
            "",
            "a69f73cca23a9ac5c8b567dc185a756e97c982164fe25859e0d1dcc1475c80a615b2123af1f5f94c11e3e9402c3ac558f500199d95b6d3e301758586281dcd26",
        ),
        (
            "abc",
            "b751850b1a57168a5693cd924b6b096e08f621827444f70d884f5d0240d2712e10e116e9192af3c91a7ec57647e3934057340b4cf408d5a56592f8274eec53f0",
        ),
        (
            "abcdbcdecdefdefgefghfghighijhi",
            "9f9a327944a35988d67effc4fa748b3c07744f736ac70b479d8e12a3d10d6884d00a7ef593690305462e9e9030a67c51636fd346fd8fa0ee28a5ac2aee103d2e",
        ),
        (
            "jkijkljklmklmnlmnomnopnopq",
            "dbb124a0deda966eb4d199d0844fa0beb0770ea1ccddabcd335a7939a931ac6fb4fa6aebc6573f462ced2e4e7178277803be0d24d8bc2864626d9603109b7891",
        ),
        (
            "a",
            "697f2d856172cb8309d6b8b97dac4de344b549d4dee61edfb4962d8698b7fa803f4f93ff24393586e28b5b957ac3d1d369420ce53332712f997bd336d09ab02a",
        ),
        (
            "01234567012345670123456701234567",
            "5679e353bc8eeea3e801ca60448b249bcfd3ac4a6c3abe429a807bcbd4c9cd12da87a5a9dc74fde64c0d44718632cae966b078397c6f9ec155c6a238f2347cf1",
        ),
        (
            "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
            "04a371e84ecfb5b8b77cb48610fca8182dd457ce6f326a0fd3d7ec2f1e91636dee691fbe0c985302ba1b0d8dc78c086346b533b49c030d99a27daf1139d6e75e",
        ),
        (
            "abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu",
            "afebb2ef542e6579c50cad06d2e578f9f8dd6881d7dc824d26360feebf18a4fa73e3261122948efcfd492e74e82e2189ed0fb440d187f382270cb455f21dd185",
        ),
    ];
    for v in vectors {
        let got = to_hex(&sha3_bytes(init_512, v.0.as_bytes(), DIGEST_SIZE_512));
        assert!(got == v.1, "SHA3-512({:?}): got {}, want {}", v.0, got, v.1);
    }
    return;
}

// test_incremental_and_rolling exercises chunked updates, clone, and the finalize_clone rolling digest flag for SHA3, mirroring the `hash` loop assertions in test_core_crypto_hash.
#[test]
fn test_incremental_and_rolling() {
    let msg = b"abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu";
    let chunks = [0usize, 1, 3, 8, 71, 72, 73, 135, 136, 137, 200, msg.len()];

    let mut ctx = Context::default();
    init_512(&mut ctx);
    let mut off = 0usize;
    for end in chunks {
        if end > off && end <= msg.len() {
            update(&mut ctx, &msg[off..end]);
            off = end;
        }
    }
    if off < msg.len() {
        update(&mut ctx, &msg[off..]);
    }
    let mut inc = vec![0u8; DIGEST_SIZE_512];
    r#final(&mut ctx, &mut inc);
    let one = sha3_bytes(init_512, msg, DIGEST_SIZE_512);
    assert!(
        to_hex(&inc) == to_hex(&one),
        "SHA3-512 incremental got {}, want {}",
        to_hex(&inc),
        to_hex(&one)
    );

    let mut rolling = Context::default();
    let mut cloned = Context::default();
    init_256(&mut rolling);
    update(&mut rolling, b"rolling digest input");
    clone(&mut cloned, &rolling);

    let mut first = [0u8; DIGEST_SIZE_256];
    final_with(&mut rolling, &mut first, true);
    assert!(
        rolling.is_initialized,
        "finalize_clone must leave ctx initialized"
    );
    let mut second = [0u8; DIGEST_SIZE_256];
    r#final(&mut rolling, &mut second);
    assert!(!rolling.is_initialized, "final must reset ctx");
    let mut third = [0u8; DIGEST_SIZE_256];
    r#final(&mut cloned, &mut third);
    assert!(
        to_hex(&first) == to_hex(&second) && to_hex(&second) == to_hex(&third),
        "rolling SHA3-256 digests differ: {}, {}, {}",
        to_hex(&first),
        to_hex(&second),
        to_hex(&third)
    );

    reset(&mut cloned);
    assert!(!cloned.is_initialized, "reset clears initialized");
    return;
}
