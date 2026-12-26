use crate::kmac::*;

struct Vector {
    sec_strength: usize,
    key: &'static str,
    domainsep: &'static str,
    msg: &'static str,
    output: &'static str,
}

const KEY: &str = "404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f";
const LONG_MSG: &str = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f606162636465666768696a6b6c6d6e6f707172737475767778797a7b7c7d7e7f808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9fa0a1a2a3a4a5a6a7a8a9aaabacadaeafb0b1b2b3b4b5b6b7b8b9babbbcbdbebfc0c1c2c3c4c5c6c7";

const VECTORS: [Vector; 6] = [
        // KMAC128 - https://csrc.nist.gov/CSRC/media/Projects/Cryptographic-Standards-and-Guidelines/documents/examples/KMAC_samples.pdf
    Vector {
        sec_strength: 128,
        key: KEY,
        domainsep: "",
        msg: "00010203",
        output: "e5780b0d3ea6f7d3a429c5706aa43a00fadbd7d49628839e3187243f456ee14e",
    },
    Vector {
        sec_strength: 128,
        key: KEY,
        domainsep: "My Tagged Application",
        msg: "00010203",
        output: "3b1fba963cd8b0b59e8c1a6d71888b7143651af8ba0a7070c0979e2811324aa5",
    },
    Vector {
        sec_strength: 128,
        key: KEY,
        domainsep: "My Tagged Application",
        msg: LONG_MSG,
        output: "1f5b4e6cca02209e0dcb5ca635b89a15e271ecc760071dfd805faa38f9729230",
    },

        // KMAC256 - https://csrc.nist.gov/CSRC/media/Projects/Cryptographic-Standards-and-Guidelines/documents/examples/KMAC_samples.pdf
    Vector {
        sec_strength: 256,
        key: KEY,
        domainsep: "My Tagged Application",
        msg: "00010203",
        output: "20c570c31346f703c9ac36c61c03cb64c3970d0cfc787e9b79599d273a68d2f7f69d4cc3de9d104a351689f27cf6f5951f0103f33f4f24871024d9c27773a8dd",
    },
    Vector {
        sec_strength: 256,
        key: KEY,
        domainsep: "",
        msg: LONG_MSG,
        output: "75358cf39e41494e949707927cee0af20a3ff553904c86b08f21cc414bcfd691589d27cf5e15369cbbff8b9a4c2eb17800855d0235ff635da82533ec6b759b69",
    },
    Vector {
        sec_strength: 256,
        key: KEY,
        domainsep: "My Tagged Application",
        msg: LONG_MSG,
        output: "b58618f71f92e1d56c1b8c55ddd7cd188b97b4ca4d99831eb2699a837da2e4d970fbacfde50033aea585f1a2708510c32d07880801bd182898fe476876fc8965",
    },
];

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
    let bytes = s.as_bytes();
    assert!(bytes.len() % 2 == 0, "hex decode: odd length");
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut i: usize = 0;
    while i < bytes.len() {
        let hi = hex_nibble(bytes[i]);
        let lo = hex_nibble(bytes[i + 1]);
        out.push((hi << 4) | lo);
        i += 2;
    }
    return out;
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    let mut i: usize = 0;
    while i < bytes.len() {
        let byte = bytes[i];
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
        i += 1;
    }
    return out;
}

fn init_for(ctx: &mut Context, sec_strength: usize, key: &[u8], domain_sep: &[u8]) {
    if sec_strength == 128 {
        init_128(ctx, key, domain_sep);
    } else {
        init_256(ctx, key, domain_sep);
    }
    return;
}

#[test]
fn test_kmac() {
    assert!(MIN_KEY_SIZE_128 == 16, "MIN_KEY_SIZE_128");
    assert!(MIN_KEY_SIZE_256 == 32, "MIN_KEY_SIZE_256");
    assert!(MIN_TAG_SIZE == 4, "MIN_TAG_SIZE");

    let mut i: usize = 0;
    while i < VECTORS.len() {
        let vector = &VECTORS[i];
        let mut dst = vec![0u8; vector.output.len() / 2];
        let key = hex_decode(vector.key);
        let data = hex_decode(vector.msg);

        let mut ctx = Context::default();
        init_for(
            &mut ctx,
            vector.sec_strength,
            &key,
            vector.domainsep.as_bytes(),
        );
        update(&mut ctx, &data);
        r#final(&mut ctx, &mut dst);

        let got = hex_encode(&dst);
        assert!(
            got == vector.output,
            "KMAC{}: Expected: {} for input of ({}, {}, {}), but got {} instead",
            vector.sec_strength,
            vector.output,
            vector.key,
            vector.domainsep,
            vector.msg,
            got
        );
        i += 1;
    }
    return;
}

#[test]
fn test_kmac_verify_allocator() {
    let mut key = [0u8; 32];
    key[0] = 1;
    let msg = b"message";
    let mut tag = [0u8; 32];
    sum(128, &mut tag, msg, &key, &[]);

    assert!(
        verify(128, &tag, msg, &key, &[]),
        "KMAC verify rejected a valid tag"
    );

    let mut bad = tag;
    bad[0] ^= 1;
    assert!(
        !verify(128, &bad, msg, &key, &[]),
        "KMAC verify accepted a modified tag"
    );

    let short = &tag[..MIN_TAG_SIZE - 1];
    assert!(
        !verify(128, short, msg, &key, &[]),
        "KMAC verify accepted a too-short tag"
    );
    return;
}

// test_clone_reset exercises KMAC's clone, reset, and sum path.
#[test]
fn test_clone_reset() {
    let key = hex_decode(KEY);
    let msg = hex_decode("00010203");
    let sep = b"My Tagged Application";

    let mut ctx = Context::default();
    init_128(&mut ctx, &key, sep);
    update(&mut ctx, &msg);
    let mut cloned = Context::default();
    clone(&mut cloned, &ctx);

    let mut tag_a = [0u8; 32];
    let mut tag_b = [0u8; 32];
    let mut tag_c = [0u8; 32];
    r#final(&mut ctx, &mut tag_a);
    assert!(!ctx.is_initialized, "KMAC/final did not reset the context");
    r#final(&mut cloned, &mut tag_b);

    sum(128, &mut tag_c, &msg, &key, sep);

    let want = "3b1fba963cd8b0b59e8c1a6d71888b7143651af8ba0a7070c0979e2811324aa5";
    let a = hex_encode(&tag_a);
    let b = hex_encode(&tag_b);
    let c = hex_encode(&tag_c);
    assert!(
        a == want && b == want && c == want,
        "KMAC/clone: expected {} == {} == {} == {}",
        want,
        a,
        b,
        c
    );

    reset(&mut ctx);
    return;
}

#[test]
#[should_panic(expected = "crypto/kmac: invalid KMAC key, too short")]
fn test_init_short_key_panics() {
    let mut ctx = Context::default();
    let key = [0u8; MIN_KEY_SIZE_128 - 1];
    init_128(&mut ctx, &key, &[]);
    return;
}

#[test]
#[should_panic(expected = "crypto/kmac: invalid KMAC key, too short")]
fn test_sum_short_key_panics() {
    let key = [0u8; MIN_KEY_SIZE_256 - 1];
    let mut dst = [0u8; 32];
    sum(256, &mut dst, b"msg", &key, &[]);
    return;
}

#[test]
#[should_panic(expected = "crypto/kmac: invalid KMAC tag_size, too short")]
fn test_final_short_tag_panics() {
    let mut ctx = Context::default();
    let key = [0u8; MIN_KEY_SIZE_128];
    let mut short = [0u8; MIN_TAG_SIZE - 1];
    init_128(&mut ctx, &key, &[]);
    r#final(&mut ctx, &mut short);
    return;
}
