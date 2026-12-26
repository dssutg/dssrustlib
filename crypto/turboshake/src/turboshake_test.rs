use crate::turboshake::*;

#[derive(Clone, Copy)]
enum Msg {
    Empty,
    Ptn(usize),
    Bytes(&'static [u8]),
}

#[derive(Clone, Copy)]
struct Vector {
    sec_strength: usize,
    domainsep: u8,
    output: &'static str,
    msg: Msg,
    out_len: usize,
    last_only: bool,
}

const FF3: &[u8] = &[0xff, 0xff, 0xff];
const FF7: &[u8] = &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff];

const VECTORS: [Vector; 31] = [
        // TurboSHAKE128 - https://datatracker.ietf.org/doc/html/rfc9861#section-5

        // TurboSHAKE128(M=`00`^0, D=`1F`, 32)
    Vector {
        sec_strength: 128,
        domainsep: 0x1f,
        output: "1e415f1c5983aff2169217277d17bb538cd945a397ddec541f1ce41af2c1b74c",
        msg: Msg::Empty,
        out_len: 32,
        last_only: false,
    },
        // TurboSHAKE128(M=`00`^0, D=`1F`, 64)
    Vector {
        sec_strength: 128,
        domainsep: 0x1f,
        output: "1e415f1c5983aff2169217277d17bb538cd945a397ddec541f1ce41af2c1b74c3e8ccae2a4dae56c84a04c2385c03c15e8193bdf58737363321691c05462c8df",
        msg: Msg::Empty,
        out_len: 64,
        last_only: false,
    },
        // TurboSHAKE128(M=`00`^0, D=`1F`, 10032), last 32 bytes
    Vector {
        sec_strength: 128,
        domainsep: 0x1f,
        output: "a3b9b0385900ce761f22aed548e754da10a5242d62e8c658e3f3a923a7555607",
        msg: Msg::Empty,
        out_len: 10032,
        last_only: true,
    },
        // TurboSHAKE128(M=ptn(17**0), D=`1F`, 32)
    Vector {
        sec_strength: 128,
        domainsep: 0x1f,
        output: "55cedd6f60af7bb29a4042ae832ef3f58db7299f893ebb9247247d856958daa9",
        msg: Msg::Ptn(1),
        out_len: 32,
        last_only: false,
    },
        // TurboSHAKE128(M=ptn(17**1), D=`1F`, 32)
    Vector {
        sec_strength: 128,
        domainsep: 0x1f,
        output: "9c97d036a3bac819db70ede0ca554ec6e4c2a1a4ffbfd9ec269ca6a111161233",
        msg: Msg::Ptn(17),
        out_len: 32,
        last_only: false,
    },
        // TurboSHAKE128(M=ptn(17**2), D=`1F`, 32)
    Vector {
        sec_strength: 128,
        domainsep: 0x1f,
        output: "96c77c279e0126f7fc07c9b07f5cdae1e0be60bdbe10620040e75d7223a624d2",
        msg: Msg::Ptn(17 * 17),
        out_len: 32,
        last_only: false,
    },
        // TurboSHAKE128(M=ptn(17**3), D=`1F`, 32)
    Vector {
        sec_strength: 128,
        domainsep: 0x1f,
        output: "d4976eb56bcf118520582b709f73e1d6853e001fdaf80e1b13e0d0599d5fb372",
        msg: Msg::Ptn(17 * 17 * 17),
        out_len: 32,
        last_only: false,
    },
        // TurboSHAKE128(M=ptn(17**4), D=`1F`, 32)
    Vector {
        sec_strength: 128,
        domainsep: 0x1f,
        output: "da67c7039e98bf530cf7a37830c6664e14cbab7f540f58403b1b82951318ee5c",
        msg: Msg::Ptn(17 * 17 * 17 * 17),
        out_len: 32,
        last_only: false,
    },
        // TurboSHAKE128(M=ptn(17**5), D=`1F`, 32)
    Vector {
        sec_strength: 128,
        domainsep: 0x1f,
        output: "b97a906fbf83ef7c812517abf3b2d0aea0c4f60318ce11cf103925127f59eecd",
        msg: Msg::Ptn(17 * 17 * 17 * 17 * 17),
        out_len: 32,
        last_only: false,
    },
        // TurboSHAKE128(M=ptn(17**6), D=`1F`, 32)
    Vector {
        sec_strength: 128,
        domainsep: 0x1f,
        output: "35cd494adeded2f25239af09a7b8ef0c4d1ca4fe2d1ac370fa63216fe7b4c2b1",
        msg: Msg::Ptn(17 * 17 * 17 * 17 * 17 * 17),
        out_len: 32,
        last_only: false,
    },
        // TurboSHAKE128(M=`FF FF FF`, D=`01`, 32)
    Vector {
        sec_strength: 128,
        domainsep: 0x01,
        output: "bf323f940494e88ee1c540fe660be8a0c93f43d15ec006998462fa994eed5dab",
        msg: Msg::Bytes(FF3),
        out_len: 32,
        last_only: false,
    },
        // TurboSHAKE128(M=`FF`, D=`06`, 32)
    Vector {
        sec_strength: 128,
        domainsep: 0x06,
        output: "8ec9c66465ed0d4a6c35d13506718d687a25cb05c74cca1e42501abd83874a67",
        msg: Msg::Bytes(&[0xff]),
        out_len: 32,
        last_only: false,
    },
        // TurboSHAKE128(M=`FF FF FF`, D=`07`, 32)
    Vector {
        sec_strength: 128,
        domainsep: 0x07,
        output: "b658576001cad9b1e5f399a9f77723bba05458042d68206f7252682dba3663ed",
        msg: Msg::Bytes(FF3),
        out_len: 32,
        last_only: false,
    },
        // TurboSHAKE128(M=`FF FF FF FF FF FF FF`, D=`0B`, 32)
    Vector {
        sec_strength: 128,
        domainsep: 0x0b,
        output: "8deeaa1aec47ccee569f659c21dfa8e112db3cee37b18178b2acd805b799cc37",
        msg: Msg::Bytes(FF7),
        out_len: 32,
        last_only: false,
    },
        // TurboSHAKE128(M=`FF`, D=`30`, 32)
    Vector {
        sec_strength: 128,
        domainsep: 0x30,
        output: "553122e2135e363c3292bed2c6421fa232bab03daa07c7d6636603286506325b",
        msg: Msg::Bytes(&[0xff]),
        out_len: 32,
        last_only: false,
    },
        // TurboSHAKE128(M=`FF FF FF`, D=`7F`, 32)
    Vector {
        sec_strength: 128,
        domainsep: 0x7f,
        output: "16274cc656d44cefd422395d0f9053bda6d28e122aba15c765e5ad0e6eaf26f9",
        msg: Msg::Bytes(FF3),
        out_len: 32,
        last_only: false,
    },

        // TurboSHAKE256 - https://datatracker.ietf.org/doc/html/rfc9861#section-5

        // TurboSHAKE256(M=`00`^0, D=`1F`, 64)
    Vector {
        sec_strength: 256,
        domainsep: 0x1f,
        output: "367a329dafea871c7802ec67f905ae13c57695dc2c6663c61035f59a18f8e7db11edc0e12e91ea60eb6b32df06dd7f002fbafabb6e13ec1cc20d995547600db0",
        msg: Msg::Empty,
        out_len: 64,
        last_only: false,
    },
        // TurboSHAKE256(M=`00`^0, D=`1F`, 10032), last 32 bytes
    Vector {
        sec_strength: 256,
        domainsep: 0x1f,
        output: "abefa11630c661269249742685ec082f207265dccf2f43534e9c61ba0c9d1d75",
        msg: Msg::Empty,
        out_len: 10032,
        last_only: true,
    },
        // TurboSHAKE256(M=ptn(17**0), D=`1F`, 64)
    Vector {
        sec_strength: 256,
        domainsep: 0x1f,
        output: "3e1712f928f8eaf1054632b2aa0a246ed8b0c378728f60bc970410155c28820e90cc90d8a3006aa2372c5c5ea176b0682bf22bae7467ac94f74d43d39b0482e2",
        msg: Msg::Ptn(1),
        out_len: 64,
        last_only: false,
    },
        // TurboSHAKE256(M=ptn(17**1), D=`1F`, 64)
    Vector {
        sec_strength: 256,
        domainsep: 0x1f,
        output: "b3bab0300e6a191fbe6137939835923578794ea54843f5011090fa2f3780a9e5cb22c59d78b40a0fbff9e672c0fbe0970bd2c845091c6044d687054da5d8e9c7",
        msg: Msg::Ptn(17),
        out_len: 64,
        last_only: false,
    },
        // TurboSHAKE256(M=ptn(17**2), D=`1F`, 64)
    Vector {
        sec_strength: 256,
        domainsep: 0x1f,
        output: "66b810db8e90780424c0847372fdc95710882fde31c6df75beb9d4cd9305cfcae35e7b83e8b7e6eb4b78605880116316fe2c078a09b94ad7b8213c0a738b65c0",
        msg: Msg::Ptn(17 * 17),
        out_len: 64,
        last_only: false,
    },
        // TurboSHAKE256(M=ptn(17**3), D=`1F`, 64)
    Vector {
        sec_strength: 256,
        domainsep: 0x1f,
        output: "c74ebc919a5b3b0dd1228185ba02d29ef442d69d3d4276a93efe0bf9a16a7dc0cd4eabadab8cd7a5edd96695f5d360abe09e2c6511a3ec397da3b76b9e1674fb",
        msg: Msg::Ptn(17 * 17 * 17),
        out_len: 64,
        last_only: false,
    },
        // TurboSHAKE256(M=ptn(17**4), D=`1F`, 64)
    Vector {
        sec_strength: 256,
        domainsep: 0x1f,
        output: "02cc3a8897e6f4f6ccb6fd46631b1f5207b66c6de9c7b55b2d1a23134a170afdac234eaba9a77cff88c1f020b73724618c5687b362c430b248cd38647f848a1d",
        msg: Msg::Ptn(17 * 17 * 17 * 17),
        out_len: 64,
        last_only: false,
    },
        // TurboSHAKE256(M=ptn(17**5), D=`1F`, 64)
    Vector {
        sec_strength: 256,
        domainsep: 0x1f,
        output: "add53b06543e584b5823f626996aee50fe45ed15f20243a7165485acb4aa76b4ffda75cedf6d8cdc95c332bd56f4b986b58bb17d1778bfc1b1a97545cdf4ec9f",
        msg: Msg::Ptn(17 * 17 * 17 * 17 * 17),
        out_len: 64,
        last_only: false,
    },
        // TurboSHAKE256(M=ptn(17**6), D=`1F`, 64)
    Vector {
        sec_strength: 256,
        domainsep: 0x1f,
        output: "9e11bc59c24e73993c1484ec66358ef71db74aefd84e123f7800ba9c4853e02cfe701d9e6bb765a304f0dc34a4ee3ba82c410f0da70e86bfbd90ea877c2d6104",
        msg: Msg::Ptn(17 * 17 * 17 * 17 * 17 * 17),
        out_len: 64,
        last_only: false,
    },
        // TurboSHAKE256(M=`FF FF FF`, D=`01`, 64)
    Vector {
        sec_strength: 256,
        domainsep: 0x01,
        output: "d21c6fbbf587fa2282f29aea620175fb0257413af78a0b1b2a87419ce031d933ae7a4d383327a8a17641a34f8a1d1003ad7da6b72dba84bb62fef28f62f12424",
        msg: Msg::Bytes(FF3),
        out_len: 64,
        last_only: false,
    },
        // TurboSHAKE256(M=`FF`, D=`06`, 64)
    Vector {
        sec_strength: 256,
        domainsep: 0x06,
        output: "738d7b4e37d18b7f22ad1b5313e357e3dd7d07056a26a303c433fa3533455280f4f5a7d4f700efb437fe6d281405e07be32a0a972e22e63adc1b090daefe004b",
        msg: Msg::Bytes(&[0xff]),
        out_len: 64,
        last_only: false,
    },
        // TurboSHAKE256(M=`FF FF FF`, D=`07`, 64)
    Vector {
        sec_strength: 256,
        domainsep: 0x07,
        output: "18b3b5b7061c2e67c1753a00e6ad7ed7ba1c906cf93efb7092eaf27fbeebb755ae6e292493c110e48d260028492b8e09b5500612b8f2578985ded5357d00ec67",
        msg: Msg::Bytes(FF3),
        out_len: 64,
        last_only: false,
    },
        // TurboSHAKE256(M=`FF FF FF FF FF FF FF`, D=`0B`, 64)
    Vector {
        sec_strength: 256,
        domainsep: 0x0b,
        output: "bb36764951ec97e9d85f7ee9a67a7718fc005cf42556be79ce12c0bde50e5736d6632b0d0dfb202d1bbb8ffe3dd74cb00834fa756cb03471bab13a1e2c16b3c0",
        msg: Msg::Bytes(FF7),
        out_len: 64,
        last_only: false,
    },
        // TurboSHAKE256(M=`FF`, D=`30`, 64)
    Vector {
        sec_strength: 256,
        domainsep: 0x30,
        output: "f3fe12873d34bcbb2e608779d6b70e7f86bec7e90bf113cbd4fdd0c4e2f4625e148dd7ee1a52776cf77f240514d9ccfc3b5ddab8ee255e39ee389072962c111a",
        msg: Msg::Bytes(&[0xff]),
        out_len: 64,
        last_only: false,
    },
        // TurboSHAKE256(M=`FF FF FF`, D=`7F`, 64)
    Vector {
        sec_strength: 256,
        domainsep: 0x7f,
        output: "abe569c1f77ec340f02705e7d37c9ab7e155516e4a6a150021d70b6fac0bb40c069f9a9828a0d575cd99f9bae435ab1acf7ed9110ba97ce0388d074bac768776",
        msg: Msg::Bytes(FF3),
        out_len: 64,
        last_only: false,
    },
];

fn ptn(n: usize) -> Vec<u8> {
    let mut p = vec![0u8; n];
    let mut i: usize = 0;
    while i < n {
        p[i] = (i % 251) as u8;
        i += 1;
    }
    return p;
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

fn init_for(ctx: &mut Context, sec_strength: usize, d: u8) {
    if sec_strength == 128 {
        init_128_with_domain_sep(ctx, d);
    } else {
        init_256_with_domain_sep(ctx, d);
    }
    return;
}

fn message_bytes(msg: Msg) -> Vec<u8> {
    match msg {
        Msg::Empty => {
            return Vec::new();
        }
        Msg::Ptn(n) => {
            return ptn(n);
        }
        Msg::Bytes(bytes) => {
            let mut out = Vec::with_capacity(bytes.len());
            let mut i: usize = 0;
            while i < bytes.len() {
                out.push(bytes[i]);
                i += 1;
            }
            return out;
        }
    }
}

#[test]
fn test_turboshake() {
    let mut i: usize = 0;
    while i < VECTORS.len() {
        let vector = &VECTORS[i];
        let msg = message_bytes(vector.msg);
        let mut dst = vec![0u8; vector.out_len];

        let mut ctx = Context::default();
        init_for(&mut ctx, vector.sec_strength, vector.domainsep);
        write(&mut ctx, &msg);
        read(&mut ctx, &mut dst);

        let got: &[u8];
        if vector.last_only {
            got = &dst[dst.len() - 32..];
        } else {
            got = &dst[..];
        }
        let got_str = hex_encode(got);
        assert!(
            got_str == vector.output,
            "TurboSHAKE{}: expected {}, got {}",
            vector.sec_strength,
            vector.output,
            got_str
        );
        i += 1;
    }
    return;
}

// test_default_domain_sep verifies the Rust convenience init_128/init_256 use the RFC default domain separation byte 0x1f.
#[test]
fn test_default_domain_sep() {
    let mut a = Context::default();
    let mut b = Context::default();
    init_128(&mut a);
    init_128_with_domain_sep(&mut b, 0x1f);
    write(&mut a, b"");
    write(&mut b, b"");
    let mut da = [0u8; 16];
    let mut db = [0u8; 16];
    read(&mut a, &mut da);
    read(&mut b, &mut db);
    assert!(da == db, "TurboSHAKE128 default domain separator mismatch");

    let mut c = Context::default();
    let mut d = Context::default();
    init_256(&mut c);
    init_256_with_domain_sep(&mut d, 0x1f);
    let mut dc = [0u8; 16];
    let mut dd = [0u8; 16];
    read(&mut c, &mut dc);
    read(&mut d, &mut dd);
    assert!(dc == dd, "TurboSHAKE256 default domain separator mismatch");
    return;
}

// test_streaming_clone_reset checks chunked reads, clone state, and reset.
#[test]
fn test_streaming_clone_reset() {
    let mut ctx = Context::default();
    init_128(&mut ctx);
    write(&mut ctx, &ptn(200));

    let mut cloned = Context::default();
    clone(&mut cloned, &ctx);

    let mut first = [0u8; 17];
    let mut rest = [0u8; 19];
    let mut whole = [0u8; 36];
    read(&mut ctx, &mut first);
    read(&mut ctx, &mut rest);
    read(&mut cloned, &mut whole);

    let mut joined = [0u8; 36];
    let mut i: usize = 0;
    while i < first.len() {
        joined[i] = first[i];
        i += 1;
    }
    while i < 36 {
        joined[i] = rest[i - first.len()];
        i += 1;
    }
    assert!(
        joined == whole,
        "TurboSHAKE chunked read differs from single read"
    );

    reset(&mut ctx);
    assert!(
        !ctx.is_initialized,
        "TurboSHAKE/reset left is_initialized set"
    );
    reset(&mut ctx);
    return;
}

#[test]
#[should_panic(
    expected = "crypto/sha3: invalid TurboSHAKE domain separation byte, allowed: >= 0x01 && <= 0x7f"
)]
fn test_invalid_domain_sep_panics() {
    let mut ctx = Context::default();
    init_128_with_domain_sep(&mut ctx, 0x00);
    return;
}

#[test]
#[should_panic(expected = "crypto/sha3: context already finalized")]
fn test_write_after_read_panics() {
    let mut ctx = Context::default();
    let mut dst = [0u8; 16];
    init_128(&mut ctx);
    read(&mut ctx, &mut dst);
    write(&mut ctx, b"late");
    return;
}
