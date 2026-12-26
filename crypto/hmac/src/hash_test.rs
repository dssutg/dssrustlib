// This pins the private implementations used by HMAC (and copied into the standalone hkdf/pbkdf2 crates).

use crate::hash;
use crate::Algorithm;

fn hash_hex(algorithm: Algorithm, data: &[u8]) -> String {
    let mut ctx = hash::empty_context();
    hash::init(&mut ctx, algorithm);
    hash::update(&mut ctx, data);
    let mut digest = [0u8; hash::MAX_DIGEST_SIZE];
    let n = hash::digest_size(algorithm);
    hash::finalize(&mut ctx, &mut digest[..n]);
    let table = b"0123456789abcdef";
    let mut out = String::with_capacity(n * 2);
    let mut i = 0;
    while i < n {
        let b = digest[i];
        out.push(table[(b >> 4) as usize] as char);
        out.push(table[(b & 0x0f) as usize] as char);
        i += 1;
    }
    return out;
}

fn check_vectors(algorithm: Algorithm, vectors: &[(&str, &str)]) {
    let mut i = 0;
    while i < vectors.len() {
        let input = vectors[i].0;
        let want = vectors[i].1;
        let got = hash_hex(algorithm, input.as_bytes());
        assert!(
            got == want,
            "{:?}({:?}): got {}, want {}",
            algorithm,
            input,
            got,
            want
        );
        i += 1;
    }
    return;
}

#[test]
fn test_inlined_hash_vectors() {
    check_vectors(
        Algorithm::Insecure_MD5,
        &[
            ("", "d41d8cd98f00b204e9800998ecf8427e"),
            ("a", "0cc175b9c0f1b6a831c399e269772661"),
            ("abc", "900150983cd24fb0d6963f7d28e17f72"),
            ("message digest", "f96b697d7cb7938d525a2f31aaf161d0"),
            (
                "abcdefghijklmnopqrstuvwxyz",
                "c3fcd3d76192e4007dfb496cca67e13b",
            ),
            (
                "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789",
                "d174ab98d277d9f5a5611c2c9f419d9f",
            ),
            (
                "12345678901234567890123456789012345678901234567890123456789012345678901234567890",
                "57edf4a22be3c955ac49da2e2107b67a",
            ),
        ],
    );

    check_vectors(
        Algorithm::Insecure_SHA1,
        &[
            ("", "da39a3ee5e6b4b0d3255bfef95601890afd80709"),
            ("abc", "a9993e364706816aba3e25717850c26c9cd0d89d"),
            (
                "abcdbcdecdefdefgefghfghighijhi",
                "f9537c23893d2014f365adf8ffe33b8eb0297ed1",
            ),
            (
                "jkijkljklmklmnlmnomnopnopq",
                "346fb528a24b48f563cb061470bcfd23740427ad",
            ),
            ("a", "86f7e437faa5a7fce15d1ddcb9eaeaea377667b8"),
            (
                "01234567012345670123456701234567",
                "c729c8996ee0a6f74f4f3248e8957edf704fb624",
            ),
            (
                "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
                "84983e441c3bd26ebaae4aa1f95129e5e54670f1",
            ),
            (
                "abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu",
                "a49b2446a02c645bf419f995b67091253a04a259",
            ),
        ],
    );

    check_vectors(
        Algorithm::SM3,
        &[
            (
                "",
                "1ab21d8355cfa17f8e61194831e81a8f22bec8c728fefb747ed035eb5082aa2b",
            ),
            (
                "abc",
                "66c7f0f462eeedd9d1f2d46bdc10e4e24167c4875cf2f7a2297da02b8f4ba8e0",
            ),
            (
                "abcdabcdabcdabcdabcdabcdabcdabcdabcdabcdabcdabcdabcdabcdabcdabcd",
                "debe9ff92275b8a138604889c18e5a4d6fdb70e5387e5765293dcba39c0c5732",
            ),
            (
                "The quick brown fox jumps over the lazy dog",
                "5fdfe814b8573ca021983970fc79b2218c9570369b4859684e2e4c3fc76cb8ea",
            ),
            (
                "The quick brown fox jumps over the lazy cog",
                "ca27d14a42fc04c1e5ecf574a95a8c2d70ecb5805e9b429026ccac8f28b20098",
            ),
        ],
    );

    check_vectors(
        Algorithm::BLAKE2B,
        &[
            ("", "786a02f742015903c6c6fd852552d272912f4740e15847618a86e217f71f5419d25e1031afee585313896444934eb04b903a685b1448b755d56f701afe9be2ce"),
            ("The quick brown fox jumps over the lazy dog", "a8add4bdddfd93e4877d2746e62817b116364a1fa7bc148d95090bc7333b3673f82401cf7aa2e4cb1ecd90296e3f14cb5413f8ed77be73045b13914cdcd6a918"),
        ],
    );
    check_vectors(
        Algorithm::BLAKE2S,
        &[
            (
                "",
                "69217a3079908094e11121d042354a7c1f55b6482ca1a51e1b250dfd1ed0eef9",
            ),
            (
                "The quick brown fox jumps over the lazy dog",
                "606beeec743ccbeff6cbcdf5d5302aa855c256c29b88c8ed331ea1a6bf3c8812",
            ),
        ],
    );

    check_vectors(
        Algorithm::SHA224,
        &[
            (
                "",
                "d14a028c2a3a2bc9476102bb288234c415a2b01f828ea62ac5b3e42f",
            ),
            (
                "abc",
                "23097d223405d8228642a477bda255b32aadbce4bda0b3f7e36c9da7",
            ),
            (
                "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
                "75388b16512776cc5dba5da1fd890150b0c6455cb4f58b1952522525",
            ),
        ],
    );
    check_vectors(
        Algorithm::SHA256,
        &[
            ("", "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
            ("abc", "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
            (
                "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
                "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
            ),
            (
                "abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu",
                "cf5b16a778af8380036ce59e7b0492370b249b11e8f07a51afac45037afee9d1",
            ),
        ],
    );
    check_vectors(
        Algorithm::SHA384,
        &[
            ("", "38b060a751ac96384cd9327eb1b1e36a21fdb71114be07434c0cc7bf63f6e1da274edebfe76f65fbd51ad2f14898b95b"),
            ("abc", "cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7"),
        ],
    );
    check_vectors(
        Algorithm::SHA512,
        &[
            ("", "cf83e1357eefb8bdf1542850d66d8007d620e4050b5715dc83f4a921d36ce9ce47d0d13c5d85f2b0ff8318d2877eec2f63b931bd47417a81a538327af927da3e"),
            ("abc", "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"),
        ],
    );
    check_vectors(
        Algorithm::SHA512_256,
        &[
            ("abc", "53048e2681941ef99b2e29b76b4c7dabe4c2d0c634fc6d46e0e2f13107e7af23"),
            (
                "abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu",
                "3928e184fb8690f840da3988121d31be65cb9d3ef83ee6146feac861e19b563a",
            ),
        ],
    );

    check_vectors(
        Algorithm::SHA3_224,
        &[
            (
                "",
                "6b4e03423667dbb73b6e15454f0eb1abd4597f9a1b078e3f5b5a6bc7",
            ),
            (
                "abc",
                "e642824c3f8cf24ad09234ee7d3c766fc9a3a5168d0c94ad73b46fdf",
            ),
        ],
    );
    check_vectors(
        Algorithm::SHA3_256,
        &[
            (
                "",
                "a7ffc6f8bf1ed76651c14756a061d662f580ff4de43b49fa82d80a4b80f8434a",
            ),
            (
                "abc",
                "3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532",
            ),
        ],
    );
    check_vectors(
        Algorithm::SHA3_384,
        &[
            ("", "0c63a75b845e4f7d01107d852e4c2485c51a50aaaa94fc61995e71bbee983a2ac3713831264adb47fb6bd1e058d5f004"),
            ("abc", "ec01498288516fc926459f58e2c6ad8df9b473cb0fc08c2596da7cf0e49be4b298d88cea927ac7f539f1edf228376d25"),
        ],
    );
    check_vectors(
        Algorithm::SHA3_512,
        &[
            ("", "a69f73cca23a9ac5c8b567dc185a756e97c982164fe25859e0d1dcc1475c80a615b2123af1f5f94c11e3e9402c3ac558f500199d95b6d3e301758586281dcd26"),
            ("abc", "b751850b1a57168a5693cd924b6b096e08f621827444f70d884f5d0240d2712e10e116e9192af3c91a7ec57647e3934057340b4cf408d5a56592f8274eec53f0"),
        ],
    );

    check_vectors(
        Algorithm::Legacy_KECCAK_224,
        &[
            (
                "",
                "f71837502ba8e10837bdd8d365adb85591895602fc552b48b7390abd",
            ),
            (
                "abc",
                "c30411768506ebe1c2871b1ee2e87d38df342317300a9b97a95ec6a8",
            ),
        ],
    );
    check_vectors(
        Algorithm::Legacy_KECCAK_256,
        &[
            (
                "",
                "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470",
            ),
            (
                "abc",
                "4e03657aea45a94fc7d47ba826c8d667c0d1e6e33a64a036ec44f58fa12d6c45",
            ),
        ],
    );
    check_vectors(
        Algorithm::Legacy_KECCAK_384,
        &[
            ("", "2c23146a63a29acf99e73b88f8c24eaa7dc60aa771780ccc006afbfa8fe2479b2dd2b21362337441ac12b515911957ff"),
            ("abc", "f7df1165f033337be098e7d288ad6a2f74409d7a60b49c36642218de161b1f99f8c681e4afaf31a34db29fb763e3c28e"),
        ],
    );
    check_vectors(
        Algorithm::Legacy_KECCAK_512,
        &[
            ("", "0eab42de4c3ceb9235fc91acffe746b29c29a8c366b7c60e4e67c466f36a4304c00fa9caf9d87976ba469bcbe06713b435f091ef2769fb160cdab33d3670680e"),
            ("abc", "18587dc2ea106b9a1563e32b3312421ca164c7f1f07bc922a9c83d77cea3a1e5d0c69910739025372dc14ac9642629379540c17e2a65b19d77aa511a9d00bb96"),
        ],
    );
    return;
}
