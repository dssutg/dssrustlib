use crate::siphash::*;

#[test]
fn test_siphash_2_4() {
    let test_vectors: [u64; 64] = [
        0x726fdb47dd0e0e31,
        0x74f839c593dc67fd,
        0x0d6c8009d9a94f5a,
        0x85676696d7fb7e2d,
        0xcf2794e0277187b7,
        0x18765564cd99a68d,
        0xcbc9466e58fee3ce,
        0xab0200f58b01d137,
        0x93f5f5799a932462,
        0x9e0082df0ba9e4b0,
        0x7a5dbbc594ddb9f3,
        0xf4b32f46226bada7,
        0x751e8fbc860ee5fb,
        0x14ea5627c0843d90,
        0xf723ca908e7af2ee,
        0xa129ca6149be45e5,
        0x3f2acc7f57c29bdb,
        0x699ae9f52cbe4794,
        0x4bc1b3f0968dd39c,
        0xbb6dc91da77961bd,
        0xbed65cf21aa2ee98,
        0xd0f2cbb02e3b67c7,
        0x93536795e3a33e88,
        0xa80c038ccd5ccec8,
        0xb8ad50c6f649af94,
        0xbce192de8a85b8ea,
        0x17d835b85bbb15f3,
        0x2f2e6163076bcfad,
        0xde4daaaca71dc9a5,
        0xa6a2506687956571,
        0xad87a3535c49ef28,
        0x32d892fad841c342,
        0x7127512f72f27cce,
        0xa7f32346f95978e3,
        0x12e0b01abb051238,
        0x15e034d40fa197ae,
        0x314dffbe0815a3b4,
        0x027990f029623981,
        0xcadcd4e59ef40c4d,
        0x9abfd8766a33735c,
        0x0e3ea96b5304a7d0,
        0xad0c42d6fc585992,
        0x187306c89bc215a9,
        0xd4a60abcf3792b95,
        0xf935451de4f21df2,
        0xa9538f0419755787,
        0xdb9acddff56ca510,
        0xd06c98cd5c0975eb,
        0xe612a3cb9ecba951,
        0xc766e62cfcadaf96,
        0xee64435a9752fe72,
        0xa192d576b245165a,
        0x0a8787bf8ecb74b2,
        0x81b3e73d20b49b6f,
        0x7fa8220ba3b2ecea,
        0x245731c13ca42499,
        0xb78dbfaf3a8d83bd,
        0xea1ad565322a1a0b,
        0x60e61c23a3795013,
        0x6606d7e446282b93,
        0x6ca4ecb15c5f91e1,
        0x9f626da15c9625f3,
        0xe51b38608ef25f57,
        0x958a324ceb064572,
    ];

    let mut key = [0u8; 16];
    let mut i = 0;
    while i < 16 {
        key[i] = i as u8;
        i += 1;
    }

    i = 0;
    while i < test_vectors.len() {
        let mut data = vec![0u8; i];
        let mut j = 0;
        while j < i {
            data[j] = j as u8;
            j += 1;
        }
        let vector = test_vectors[i];
        let computed = sum_bytes_2_4(&data, &key);
        assert!(
            computed == vector,
            "SipHash-2-4 len {}: expected 0x{:x}, got 0x{:x}",
            i,
            vector,
            computed
        );
        assert!(
            verify_u64_2_4(vector, &data, &key),
            "verify_u64_2_4 rejected vector for len {}",
            i
        );
        let mut tag = [0u8; DIGEST_SIZE];
        sum_bytes_to_buffer_2_4(&data, &key, &mut tag);
        assert!(
            verify_bytes_2_4(&tag, &data, &key),
            "verify_bytes_2_4 rejected vector for len {}",
            i
        );
        assert!(
            verify_2_4(&tag, &data, &key),
            "verify_2_4 rejected vector for len {}",
            i
        );
        assert!(
            !verify_bytes_2_4(&[0u8; DIGEST_SIZE], &[1u8, 2, 3], &key)
                || sum_bytes_2_4(&[1u8, 2, 3], &key) == 0,
            "verify_bytes_2_4 accepted a wrong tag"
        );
        i += 1;
    }
    return;
}

// test_siphash_rounds_and_string_helpers checks that SipHash-1-3 and SipHash-4-8 run through the same streaming interface, match their one-shot forms, and that string/byte helpers agree.
#[test]
fn test_siphash_rounds_and_string_helpers() {
    let key_bytes: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
    let msg = b"the quick brown fox jumps over the lazy dog";

    let mut ctx = Context::default();
    init(&mut ctx, &key_bytes, 1, 3);
    update(&mut ctx, &msg[..10]);
    update(&mut ctx, &msg[10..]);
    let mut got_1_3: u64 = 0;
    r#final(&mut ctx, &mut got_1_3);
    assert!(
        got_1_3 == sum_bytes_1_3(msg, &key_bytes),
        "SipHash-1-3 streaming mismatch: got 0x{:x}, want 0x{:x}",
        got_1_3,
        sum_bytes_1_3(msg, &key_bytes)
    );
    assert!(!ctx.is_initialized, "final must reset ctx");

    let mut ctx2 = Context::default();
    init(&mut ctx2, &key_bytes, 4, 8);
    update(&mut ctx2, msg);
    let mut got_4_8: u64 = 0;
    r#final(&mut ctx2, &mut got_4_8);
    assert!(
        got_4_8 == sum_bytes_4_8(msg, &key_bytes),
        "SipHash-4-8 streaming mismatch: got 0x{:x}, want 0x{:x}",
        got_4_8,
        sum_bytes_4_8(msg, &key_bytes)
    );
    assert!(
        sum_bytes_1_3(msg, &key_bytes) != sum_bytes_4_8(msg, &key_bytes) || msg.is_empty(),
        "different rounds should not normally produce the same tag"
    );

    let mut tag = [0u8; 8];
    sum_string_to_buffer(
        "abc",
        "\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f",
        &mut tag,
    );
    let mut tag2 = [0u8; 8];
    sum_bytes_to_buffer(b"abc", &key_bytes, &mut tag2);
    assert!(
        tag == tag2,
        "string and byte helpers disagree: got {:?}, want {:?}",
        tag,
        tag2
    );
    return;
}
