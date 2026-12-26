use crate::pbkdf2::*;
use crate::Algorithm;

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

#[derive(Clone, Copy)]
struct Vector {
    algo: Algorithm,
    password: &'static [u8],
    salt: &'static [u8],
    iterations: u32,
    dk: &'static str,
}

#[test]
fn test_pbkdf2() {
    let vectors: [Vector; 7] = [
                // SHA-1 (RFC 2898)
        Vector {
            algo: Algorithm::Insecure_SHA1,
            password: b"password",
            salt: b"salt",
            iterations: 1,
            dk: "0c60c80f961f0e71f3a9b524af6012062fe037a6",
        },
        Vector {
            algo: Algorithm::Insecure_SHA1,
            password: b"password",
            salt: b"salt",
            iterations: 2,
            dk: "ea6c014dc72d6f8ccd1ed92ace1d41f0d8de8957",
        },
        Vector {
            algo: Algorithm::Insecure_SHA1,
            password: b"password",
            salt: b"salt",
            iterations: 4096,
            dk: "4b007901b765489abead49d926f721d065a429c1",
        },
                Vector {
            algo: Algorithm::Insecure_SHA1,
            password: b"passwordPASSWORDpassword",
            salt: b"saltSALTsaltSALTsaltSALTsaltSALTsalt",
            iterations: 4096,
            dk: "3d2eec4fe41c849b80c8d83662c0e44a8b291a964cf2f07038",
        },
        Vector {
            algo: Algorithm::Insecure_SHA1,
            password: b"pass\x00word",
            salt: b"sa\x00lt",
            iterations: 4096,
            dk: "56fa6aa75548099dcc37d7f03425e0c3",
        },
                // SHA-256 (RFC 7914)
        Vector {
            algo: Algorithm::SHA256,
            password: b"passwd",
            salt: b"salt",
            iterations: 1,
            dk: "55ac046e56e3089fec1691c22544b605f94185216dde0465e68b9d57c20dacbc49ca9cccf179b645991664b39d77ef317c71b845b1e30bd509112041d3a19783",
        },
        Vector {
            algo: Algorithm::SHA256,
            password: b"Password",
            salt: b"NaCl",
            iterations: 80000,
            dk: "4ddcd8f60b98be21830cee5ef22701f9641a4418d04c0414aeff08876b34ab56a1d425a1225833549adb841b51c9b3176a272bdebba1d078478f62b397f33c8d",
        },
    ];

    let mut i = 0;
    while i < vectors.len() {
        let v = vectors[i];
        let want = v.dk;
        let mut dst = vec![0u8; want.len() / 2];
        derive(v.algo, v.password, v.salt, v.iterations, &mut dst);
        let got = to_hex(&dst);
        assert!(
            got == want,
            "PBKDF2-{:?}: expected {} for password {:?}, salt {:?}, iterations {}, got {}",
            v.algo,
            want,
            v.password,
            v.salt,
            v.iterations,
            got
        );
        i += 1;
    }
    return;
}

// test_derive_zero_length_and_output_is_prefix checks the early zero-length return and that deriving a longer output starts with the shorter digest.
#[test]
fn test_derive_zero_length_and_output_is_prefix() {
    let mut empty: [u8; 0] = [];
    derive(
        Algorithm::Insecure_SHA1,
        b"password",
        b"salt",
        1,
        &mut empty,
    );

    let mut short = [0u8; 20];
    let mut long = [0u8; 37];
    derive(
        Algorithm::Insecure_SHA1,
        b"password",
        b"salt",
        2,
        &mut short,
    );
    derive(Algorithm::Insecure_SHA1, b"password", b"salt", 2, &mut long);
    let mut i = 0;
    while i < short.len() {
        assert!(
            short[i] == long[i],
            "PBKDF2 prefix mismatch at {}: got {}, want {}",
            i,
            long[i],
            short[i]
        );
        i += 1;
    }
    return;
}
