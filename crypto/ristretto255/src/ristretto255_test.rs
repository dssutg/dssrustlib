use crate::field_curve25519 as field;
use crate::*;

struct Sqrt_Vector {
    u: &'static str,
    v: &'static str,
    r: &'static str,
    was_square: bool,
}

struct Wide_Vector {
    input: &'static str,
    output: &'static str,
}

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
    let bytes: &[u8] = s.as_bytes();
    assert!(bytes.len() % 2 == 0, "odd hex length");
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len() / 2);
    let mut i: usize = 0;
    while i < bytes.len() {
        let hi: u8 = hex_nibble(bytes[i]);
        let lo: u8 = hex_nibble(bytes[i + 1]);
        out.push((hi << 4) | lo);
        i += 2;
    }
    return out;
}

fn hex_encode(bytes: &[u8]) -> String {
    let digits: &[u8; 16] = b"0123456789abcdef";
    let mut out: String = String::with_capacity(bytes.len() * 2);
    let mut i: usize = 0;
    while i < bytes.len() {
        let hi: usize = (bytes[i] >> 4) as usize;
        let lo: usize = (bytes[i] & 0x0f) as usize;
        out.push(digits[hi] as char);
        out.push(digits[lo] as char);
        i += 1;
    }
    return out;
}

fn bytes32(v: &[u8]) -> [u8; 32] {
    let mut out: [u8; 32] = [0u8; 32];
    let mut i: usize = 0;
    while i < 32 {
        out[i] = v[i];
        i += 1;
    }
    return out;
}

fn ge_str(ge: &Group_Element) -> String {
    let mut b: [u8; ELEMENT_SIZE] = [0u8; ELEMENT_SIZE];
    ge_bytes(ge, &mut b);
    return hex_encode(&b);
}

fn fe_str(fe: &field::Tight_Field_Element) -> String {
    let b: [u8; 32] = field::fe_to_bytes(fe);
    return hex_encode(&b);
}

#[test]
fn test_edwards25519_sqrt_ratio_m1() {
    let vectors: [Sqrt_Vector; 6] = [
        Sqrt_Vector {
            u: "0000000000000000000000000000000000000000000000000000000000000000",
            v: "0000000000000000000000000000000000000000000000000000000000000000",
            r: "0000000000000000000000000000000000000000000000000000000000000000",
            was_square: true,
        },
        Sqrt_Vector {
            u: "0000000000000000000000000000000000000000000000000000000000000000",
            v: "0100000000000000000000000000000000000000000000000000000000000000",
            r: "0000000000000000000000000000000000000000000000000000000000000000",
            was_square: true,
        },
        Sqrt_Vector {
            u: "0100000000000000000000000000000000000000000000000000000000000000",
            v: "0000000000000000000000000000000000000000000000000000000000000000",
            r: "0000000000000000000000000000000000000000000000000000000000000000",
            was_square: false,
        },
        Sqrt_Vector {
            u: "0200000000000000000000000000000000000000000000000000000000000000",
            v: "0100000000000000000000000000000000000000000000000000000000000000",
            r: "3c5ff1b5d8e4113b871bd052f9e7bcd0582804c266ffb2d4f4203eb07fdb7c54",
            was_square: false,
        },
        Sqrt_Vector {
            u: "0400000000000000000000000000000000000000000000000000000000000000",
            v: "0100000000000000000000000000000000000000000000000000000000000000",
            r: "0200000000000000000000000000000000000000000000000000000000000000",
            was_square: true,
        },
        Sqrt_Vector {
            u: "0100000000000000000000000000000000000000000000000000000000000000",
            v: "0400000000000000000000000000000000000000000000000000000000000000",
            r: "f6ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff3f",
            was_square: true,
        },
    ];

    let mut i: usize = 0;
    while i < vectors.len() {
        let vec = &vectors[i];
        let u_bytes: Vec<u8> = hex_decode(vec.u);
        let v_bytes: Vec<u8> = hex_decode(vec.v);
        let r_bytes: Vec<u8> = hex_decode(vec.r);
        let u_arr: [u8; 32] = bytes32(&u_bytes);
        let v_arr: [u8; 32] = bytes32(&v_bytes);
        let r_arr: [u8; 32] = bytes32(&r_bytes);

        let u = field::fe_from_bytes(&u_arr);
        let v = field::fe_from_bytes(&v_arr);
        let result = field::fe_carry_sqrt_ratio_m1(&u, &v);
        let r = result.0;
        let was_square = result.1;

        assert!(
            (was_square == 1) == vec.was_square && field::fe_equal_bytes(&r, &r_arr) == 1,
            "Expected ({}, {}) for SQRT_RATIO_M1({}, {}), got {}",
            vec.was_square,
            vec.r,
            vec.u,
            vec.v,
            fe_str(&r)
        );
        i += 1;
    }
    return;
}

#[test]
fn test_ristretto255() {
    let mut ge_gen: Group_Element = Group_Element::default();
    ge_generator(&mut ge_gen);

    // Invalid encodings.
    let bad_encodings: [&'static str; 29] = [
        // Non-canonical field encodings.
        "00ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
        "f3ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
        "edffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
        // Negative field elements.
        "0100000000000000000000000000000000000000000000000000000000000000",
        "01ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
        "ed57ffd8c914fb201471d1c3d245ce3c746fcbe63a3679d51b6a516ebebe0e20",
        "c34c4e1826e5d403b78e246e88aa051c36ccf0aafebffe137d148a2bf9104562",
        "c940e5a4404157cfb1628b108db051a8d439e1a421394ec4ebccb9ec92a8ac78",
        "47cfc5497c53dc8e61c91d17fd626ffb1c49e2bca94eed052281b510b1117a24",
        "f1c6165d33367351b0da8f6e4511010c68174a03b6581212c71c0e1d026c3c72",
        "87260f7a2f12495118360f02c26a470f450dadf34a413d21042b43b9d93e1309",
        // Non-square x^2.
        "26948d35ca62e643e26a83177332e6b6afeb9d08e4268b650f1f5bbd8d81d371",
        "4eac077a713c57b4f4397629a4145982c661f48044dd3f96427d40b147d9742f",
        "de6a7b00deadc788eb6b6c8d20c0ae96c2f2019078fa604fee5b87d6e989ad7b",
        "bcab477be20861e01e4a0e295284146a510150d9817763caf1a6f4b422d67042",
        "2a292df7e32cababbd9de088d1d1abec9fc0440f637ed2fba145094dc14bea08",
        "f4a9e534fc0d216c44b218fa0c42d99635a0127ee2e53c712f70609649fdff22",
        "8268436f8c4126196cf64b3c7ddbda90746a378625f9813dd9b8457077256731",
        "2810e5cbc2cc4d4eece54f61c6f69758e289aa7ab440b3cbeaa21995c2f4232b",
        // Negative x * y value.
        "3eb858e78f5a7254d8c9731174a94f76755fd3941c0ac93735c07ba14579630e",
        "a45fdc55c76448c049a1ab33f17023edfb2be3581e9c7aade8a6125215e04220",
        "d483fe813c6ba647ebbfd3ec41adca1c6130c2beeee9d9bf065c8d151c5f396e",
        "8a2e1d30050198c65a54483123960ccc38aef6848e1ec8f5f780e8523769ba32",
        "32888462f8b486c68ad7dd9610be5192bbeaf3b443951ac1a8118419d9fa097b",
        "227142501b9d4355ccba290404bde41575b037693cef1f438c47f8fbf35d1165",
        "5c37cc491da847cfeb9281d407efc41e15144c876e0170b499a96a22ed31e01e",
        "445425117cb8c90edcbc7c1cc0e74f747f2c1efa5630a967c64f287792a48a4b",
        // s = -1, which causes y = 0.
        "ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
    ];

    let mut i: usize = 0;
    while i < bad_encodings.len() {
        let b: Vec<u8> = hex_decode(bad_encodings[i]);
        let mut ge: Group_Element = Group_Element::default();
        let ok: bool = ge_set_bytes(&mut ge, &b);
        assert!(!ok, "Expected false for {}", bad_encodings[i]);
        i += 1;
    }

    let generator_multiples: [&'static str; 16] = [
        "0000000000000000000000000000000000000000000000000000000000000000",
        "e2f2ae0a6abc4e71a884a961c500515f58e30b6aa582dd8db6a65945e08d2d76",
        "6a493210f7499cd17fecb510ae0cea23a110e8d5b901f8acadd3095c73a3b919",
        "94741f5d5d52755ece4f23f044ee27d5d1ea1e2bd196b462166b16152a9d0259",
        "da80862773358b466ffadfe0b3293ab3d9fd53c5ea6c955358f568322daf6a57",
        "e882b131016b52c1d3337080187cf768423efccbb517bb495ab812c4160ff44e",
        "f64746d3c92b13050ed8d80236a7f0007c3b3f962f5ba793d19a601ebb1df403",
        "44f53520926ec81fbd5a387845beb7df85a96a24ece18738bdcfa6a7822a176d",
        "903293d8f2287ebe10e2374dc1a53e0bc887e592699f02d077d5263cdd55601c",
        "02622ace8f7303a31cafc63f8fc48fdc16e1c8c8d234b2f0d6685282a9076031",
        "20706fd788b2720a1ed2a5dad4952b01f413bcf0e7564de8cdc816689e2db95f",
        "bce83f8ba5dd2fa572864c24ba1810f9522bc6004afe95877ac73241cafdab42",
        "e4549ee16b9aa03099ca208c67adafcafa4c3f3e4e5303de6026e3ca8ff84460",
        "aa52e000df2e16f55fb1032fc33bc42742dad6bd5a8fc0be0167436c5948501f",
        "46376b80f409b29dc2b5f6f0c52591990896e5716f41477cd30085ab7f10301e",
        "e0c418f7c8d9c4cdd7395b93ea124f3ad99021bb681dfc3302a9d99a2e53e64e",
    ];
    let mut ges: [Group_Element; 16] = [Group_Element::default(); 16];
    i = 0;
    while i < generator_multiples.len() {
        let b: Vec<u8> = hex_decode(generator_multiples[i]);
        let ok: bool = ge_set_bytes(&mut ges[i], &b);
        assert!(ok, "Expected true for {}", generator_multiples[i]);

        let x_check: String = ge_str(&ges[i]);
        assert!(
            generator_multiples[i] == x_check,
            "Expected {} (round-trip) but got {} instead",
            generator_multiples[i],
            x_check
        );

        if i == 1 {
            assert!(
                ge_equal(&ges[i], &ge_gen) == 1,
                "Expected element 1 to be the generator"
            );
        }
        i += 1;
    }

    // Addition/Multiplication.
    i = 0;
    while i < 16 {
        let mut sc: Scalar = [0u64; 4];
        sc_set_u64(&mut sc, i as u64);

        let mut ge_check: Group_Element = Group_Element::default();

        ge_scalarmult_generator(&mut ge_check, &sc);
        let mut x_check: String = ge_str(&ge_check);
        assert!(
            x_check == generator_multiples[i],
            "Expected {} for G * {} (specialized), got {}",
            generator_multiples[i],
            i,
            x_check
        );

        ge_scalarmult(&mut ge_check, &ges[1], &sc);
        x_check = ge_str(&ge_check);
        assert!(
            x_check == generator_multiples[i],
            "Expected {} for G * {} (generic), got {}",
            generator_multiples[i],
            i,
            x_check
        );

        ge_scalarmult_vartime(&mut ge_check, &ges[1], &sc);
        x_check = ge_str(&ge_check);
        assert!(
            x_check == generator_multiples[i],
            "Expected {} for G * {} (generic vartime), got {}",
            generator_multiples[i],
            i,
            x_check
        );

        if i != 0 {
            let ge_prev: Group_Element = ges[i - 1];
            ge_add(&mut ge_check, &ge_prev, &ge_gen);
            x_check = ge_str(&ge_check);
            assert!(
                x_check == generator_multiples[i],
                "Expected {} for ges[{}] + ges[1], got {}",
                generator_multiples[i],
                i - 1,
                x_check
            );
            assert!(
                ge_equal(&ges[i], &ge_check) == 1,
                "Expected {} for ges[{}] + ges[1], got {}",
                generator_multiples[i],
                i - 1,
                x_check
            );
        }
        i += 1;
    }

    let wide_test_vectors: [Wide_Vector; 11] = [
        Wide_Vector {
            input: "5d1be09e3d0c82fc538112490e35701979d99e06ca3e2b5b54bffe8b4dc772c14d98b696a1bbfb5ca32c436cc61c16563790306c79eaca7705668b47dffe5bb6",
            output: "3066f82a1a747d45120d1740f14358531a8f04bbffe6a819f86dfe50f44a0a46",
        },
        Wide_Vector {
            input: "f116b34b8f17ceb56e8732a60d913dd10cce47a6d53bee9204be8b44f6678b270102a56902e2488c46120e9276cfe54638286b9e4b3cdb470b542d46c2068d38",
            output: "f26e5b6f7d362d2d2a94c5d0e7602cb4773c95a2e5c31a64f133189fa76ed61b",
        },
        Wide_Vector {
            input: "8422e1bbdaab52938b81fd602effb6f89110e1e57208ad12d9ad767e2e25510c27140775f9337088b982d83d7fcf0b2fa1edffe51952cbe7365e95c86eaf325c",
            output: "006ccd2a9e6867e6a2c5cea83d3302cc9de128dd2a9a57dd8ee7b9d7ffe02826",
        },
        Wide_Vector {
            input: "ac22415129b61427bf464e17baee8db65940c233b98afce8d17c57beeb7876c2150d15af1cb1fb824bbd14955f2b57d08d388aab431a391cfc33d5bafb5dbbaf",
            output: "f8f0c87cf237953c5890aec3998169005dae3eca1fbb04548c635953c817f92a",
        },
        Wide_Vector {
            input: "165d697a1ef3d5cf3c38565beefcf88c0f282b8e7dbd28544c483432f1cec7675debea8ebb4e5fe7d6f6e5db15f15587ac4d4d4a1de7191e0c1ca6664abcc413",
            output: "ae81e7dedf20a497e10c304a765c1767a42d6e06029758d2d7e8ef7cc4c41179",
        },
        Wide_Vector {
            input: "a836e6c9a9ca9f1e8d486273ad56a78c70cf18f0ce10abb1c7172ddd605d7fd2979854f47ae1ccf204a33102095b4200e5befc0465accc263175485f0e17ea5c",
            output: "e2705652ff9f5e44d3e841bf1c251cf7dddb77d140870d1ab2ed64f1a9ce8628",
        },
        Wide_Vector {
            input: "2cdc11eaeb95daf01189417cdddbf95952993aa9cb9c640eb5058d09702c74622c9965a697a3b345ec24ee56335b556e677b30e6f90ac77d781064f866a3c982",
            output: "80bd07262511cdde4863f8a7434cef696750681cb9510eea557088f76d9e5065",
        },
                // These all produce the same output.
        Wide_Vector {
            input: "edffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff1200000000000000000000000000000000000000000000000000000000000000",
            output: "304282791023b73128d277bdcb5c7746ef2eac08dde9f2983379cb8e5ef0517f",
        },
        Wide_Vector {
            input: "edffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            output: "304282791023b73128d277bdcb5c7746ef2eac08dde9f2983379cb8e5ef0517f",
        },
        Wide_Vector {
            input: "0000000000000000000000000000000000000000000000000000000000000080ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
            output: "304282791023b73128d277bdcb5c7746ef2eac08dde9f2983379cb8e5ef0517f",
        },
        Wide_Vector {
            input: "00000000000000000000000000000000000000000000000000000000000000001200000000000000000000000000000000000000000000000000000000000080",
            output: "304282791023b73128d277bdcb5c7746ef2eac08dde9f2983379cb8e5ef0517f",
        },
    ];

    i = 0;
    while i < wide_test_vectors.len() {
        let in_bytes: Vec<u8> = hex_decode(wide_test_vectors[i].input);
        let mut ge: Group_Element = Group_Element::default();
        ge_set_wide_bytes(&mut ge, &in_bytes);
        let ge_check: String = ge_str(&ge);
        assert!(
            ge_check == wide_test_vectors[i].output,
            "Expected {} for {}, got {}",
            wide_test_vectors[i].output,
            wide_test_vectors[i].input,
            ge_check
        );
        i += 1;
    }
    return;
}
