use crate::tuplehash::*;

struct Vector {
    sec_strength: usize,
    domainsep: &'static str,
    output: &'static str,
    tuple: &'static [&'static str],
    is_xof: bool,
}

const VECTORS: [Vector; 12] = [
        // TupleHash128 - https://csrc.nist.gov/CSRC/media/Projects/Cryptographic-Standards-and-Guidelines/documents/examples/TupleHash_samples.pdf
    Vector {
        sec_strength: 128,
        domainsep: "",
        output: "c5d8786c1afb9b82111ab34b65b2c0048fa64e6d48e263264ce1707d3ffc8ed1",
        tuple: &["000102", "101112131415"],
        is_xof: false,
    },
    Vector {
        sec_strength: 128,
        domainsep: "My Tuple App",
        output: "75cdb20ff4db1154e841d758e24160c54bae86eb8c13e7f5f40eb35588e96dfb",
        tuple: &["000102", "101112131415"],
        is_xof: false,
    },
    Vector {
        sec_strength: 128,
        domainsep: "My Tuple App",
        output: "e60f202c89a2631eda8d4c588ca5fd07f39e5151998deccf973adb3804bb6e84",
        tuple: &["000102", "101112131415", "202122232425262728"],
        is_xof: false,
    },

        // TupleHash256 - https://csrc.nist.gov/CSRC/media/Projects/Cryptographic-Standards-and-Guidelines/documents/examples/TupleHash_samples.pdf
    Vector {
        sec_strength: 256,
        domainsep: "",
        output: "cfb7058caca5e668f81a12a20a2195ce97a925f1dba3e7449a56f82201ec607311ac2696b1ab5ea2352df1423bde7bd4bb78c9aed1a853c78672f9eb23bbe194",
        tuple: &["000102", "101112131415"],
        is_xof: false,
    },
    Vector {
        sec_strength: 256,
        domainsep: "My Tuple App",
        output: "147c2191d5ed7efd98dbd96d7ab5a11692576f5fe2a5065f3e33de6bba9f3aa1c4e9a068a289c61c95aab30aee1e410b0b607de3620e24a4e3bf9852a1d4367e",
        tuple: &["000102", "101112131415"],
        is_xof: false,
    },
    Vector {
        sec_strength: 256,
        domainsep: "My Tuple App",
        output: "45000be63f9b6bfd89f54717670f69a9bc763591a4f05c50d68891a744bcc6e7d6d5b5e82c018da999ed35b0bb49c9678e526abd8e85c13ed254021db9e790ce",
        tuple: &["000102", "101112131415", "202122232425262728"],
        is_xof: false,
    },

        // TupleHashXOF128 - https://csrc.nist.gov/CSRC/media/Projects/Cryptographic-Standards-and-Guidelines/documents/examples/TupleHashXOF_samples.pdf
    Vector {
        sec_strength: 128,
        domainsep: "",
        output: "2f103cd7c32320353495c68de1a8129245c6325f6f2a3d608d92179c96e68488",
        tuple: &["000102", "101112131415"],
        is_xof: true,
    },
    Vector {
        sec_strength: 128,
        domainsep: "My Tuple App",
        output: "3fc8ad69453128292859a18b6c67d7ad85f01b32815e22ce839c49ec374e9b9a",
        tuple: &["000102", "101112131415"],
        is_xof: true,
    },
    Vector {
        sec_strength: 128,
        domainsep: "My Tuple App",
        output: "900fe16cad098d28e74d632ed852f99daab7f7df4d99e775657885b4bf76d6f8",
        tuple: &["000102", "101112131415", "202122232425262728"],
        is_xof: true,
    },

        // TupleHashXOF256 - https://csrc.nist.gov/CSRC/media/Projects/Cryptographic-Standards-and-Guidelines/documents/examples/TupleHashXOF_samples.pdf
    Vector {
        sec_strength: 256,
        domainsep: "",
        output: "03ded4610ed6450a1e3f8bc44951d14fbc384ab0efe57b000df6b6df5aae7cd568e77377daf13f37ec75cf5fc598b6841d51dd207c991cd45d210ba60ac52eb9",
        tuple: &["000102", "101112131415"],
        is_xof: true,
    },
    Vector {
        sec_strength: 256,
        domainsep: "My Tuple App",
        output: "6483cb3c9952eb20e830af4785851fc597ee3bf93bb7602c0ef6a65d741aeca7e63c3b128981aa05c6d27438c79d2754bb1b7191f125d6620fca12ce658b2442",
        tuple: &["000102", "101112131415"],
        is_xof: true,
    },
    Vector {
        sec_strength: 256,
        domainsep: "My Tuple App",
        output: "0c59b11464f2336c34663ed51b2b950bec743610856f36c28d1d088d8a2446284dd09830a6a178dc752376199fae935d86cfdee5913d4922dfd369b66a53c897",
        tuple: &["000102", "101112131415", "202122232425262728"],
        is_xof: true,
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

fn init_for(ctx: &mut Context, sec_strength: usize, domain_sep: &[u8]) {
    if sec_strength == 128 {
        init_128(ctx, domain_sep);
    } else {
        init_256(ctx, domain_sep);
    }
    return;
}

#[test]
fn test_tuplehash() {
    let mut i: usize = 0;
    while i < VECTORS.len() {
        let vector = &VECTORS[i];
        let mut dst = vec![0u8; vector.output.len() / 2];

        let mut ctx = Context::default();
        init_for(&mut ctx, vector.sec_strength, vector.domainsep.as_bytes());

        let mut e: usize = 0;
        while e < vector.tuple.len() {
            let data = hex_decode(vector.tuple[e]);
            write_element(&mut ctx, &data);
            e += 1;
        }

        if vector.is_xof {
            read(&mut ctx, &mut dst);
        } else {
            r#final(&mut ctx, &mut dst);
        }

        let got = hex_encode(&dst);
        let suffix = if vector.is_xof { "XOF" } else { "" };
        assert!(
            got == vector.output,
            "TupleHash{}:{} Expected: {} for input of {:?}, but got {} instead",
            suffix,
            vector.sec_strength,
            vector.output,
            vector.tuple,
            got
        );
        i += 1;
    }
    return;
}

#[test]
fn test_finalize_clone() {
    let want = "c5d8786c1afb9b82111ab34b65b2c0048fa64e6d48e263264ce1707d3ffc8ed1";
    let mut ctx = Context::default();
    init_128(&mut ctx, b"");
    write_element(&mut ctx, &hex_decode("000102"));
    write_element(&mut ctx, &hex_decode("101112131415"));

    let mut cloned = Context::default();
    clone(&mut cloned, &ctx);

    let mut digest_a = [0u8; 32];
    let mut digest_b = [0u8; 32];
    let mut digest_c = [0u8; 32];

    final_with_clone(&mut ctx, &mut digest_a, true);
    assert!(
        ctx.is_initialized,
        "TupleHash/finalize_clone reset the original"
    );
    r#final(&mut ctx, &mut digest_b);
    assert!(
        !ctx.is_initialized,
        "TupleHash/final did not reset the context"
    );
    r#final(&mut cloned, &mut digest_c);

    let a = hex_encode(&digest_a);
    let b = hex_encode(&digest_b);
    let c = hex_encode(&digest_c);
    assert!(
        a == want && b == want && c == want,
        "TupleHash/rolling: expected {} == {} == {} == {}",
        want,
        a,
        b,
        c
    );
    return;
}

#[test]
fn test_reset() {
    let mut ctx = Context::default();
    init_256(&mut ctx, b"test");
    write_element(&mut ctx, b"x");
    reset(&mut ctx);
    assert!(
        !ctx.is_initialized,
        "TupleHash/reset left is_initialized set"
    );
    reset(&mut ctx);
    return;
}

#[test]
#[should_panic(expected = "crypto/sha3: context already finalized")]
fn test_write_element_after_read_panics() {
    let mut ctx = Context::default();
    let mut dst = [0u8; 32];
    init_128(&mut ctx, b"");
    read(&mut ctx, &mut dst);
    write_element(&mut ctx, b"late");
    return;
}
