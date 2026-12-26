use crate::*;

const RSA_DER: &[u8] = include_bytes!("../testdata/rsa.der");
const EC_DER: &[u8] = include_bytes!("../testdata/ec.der");
const ED_DER: &[u8] = include_bytes!("../testdata/ed.der");
const PSS_DER: &[u8] = include_bytes!("../testdata/pss.der");

struct Rng {
    state: u64,
}

impl Rng {
    fn next(&mut self) -> u32 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        return (x >> 32) as u32;
    }
    fn int_max(&mut self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        return (self.next() as usize) % n;
    }
}

fn in_bounds(view: &[u8], der: &[u8]) -> bool {
    if view.is_empty() {
        return true;
    }
    return view.len() <= der.len();
}

fn check_views(cert: &Certificate, der: &[u8]) {
    assert!(in_bounds(&cert.raw, der), "raw out of bounds");
    assert!(cert.raw == der, "raw does not cover input");
    assert!(in_bounds(&cert.raw_tbs, der), "raw_tbs out of bounds");
    assert!(in_bounds(&cert.raw_issuer, der), "raw_issuer out of bounds");
    assert!(
        in_bounds(&cert.raw_subject, der),
        "raw_subject out of bounds"
    );
    assert!(in_bounds(&cert.raw_spki, der), "raw_spki out of bounds");
    assert!(in_bounds(&cert.serial, der), "serial out of bounds");
    assert!(in_bounds(&cert.signature, der), "signature out of bounds");
    assert!(
        cert.version >= 1 && cert.version <= 3,
        "version range: got {}",
        cert.version
    );
    let mut i = 0usize;
    while i < cert.dns_names.len() {
        assert!(
            in_bounds(cert.dns_names[i].as_bytes(), der),
            "dns name out of bounds"
        );
        i += 1;
    }
    i = 0;
    while i < cert.ip_addresses.len() {
        assert!(in_bounds(&cert.ip_addresses[i], der), "ip out of bounds");
        assert!(
            cert.ip_addresses[i].len() == 4 || cert.ip_addresses[i].len() == 16,
            "ip width"
        );
        i += 1;
    }
    i = 0;
    while i < cert.extensions.len() {
        assert!(
            in_bounds(&cert.extensions[i].oid, der),
            "ext oid out of bounds"
        );
        assert!(
            in_bounds(&cert.extensions[i].value, der),
            "ext value out of bounds"
        );
        i += 1;
    }
    return;
}

#[test]
fn test_fuzz_bitflips() {
    let mut buf = vec![0u8; EC_DER.len()];
    let mut i = 0usize;
    while i < EC_DER.len() {
        let mut bit = 0u8;
        while bit < 8 {
            buf.copy_from_slice(EC_DER);
            buf[i] ^= 1u8 << bit;
            match parse(&buf) {
                Ok(mut cert) => {
                    check_views(&cert, &buf);
                    destroy(&mut cert);
                }
                Err(_) => {}
            }
            bit += 1;
        }
        i += 1;
    }
    return;
}

#[test]
fn test_fuzz_mutations() {
    let fixtures = [RSA_DER, PSS_DER, EC_DER, ED_DER];
    let mut max_len = 0usize;
    let mut fi = 0usize;
    while fi < fixtures.len() {
        if fixtures[fi].len() > max_len {
            max_len = fixtures[fi].len();
        }
        fi += 1;
    }
    let mut buf = vec![0u8; max_len];
    let mut rng = Rng {
        state: 0x9e3779b97f4a7c15,
    };
    let mut iter = 0usize;
    while iter < 1500 {
        let fixture = fixtures[rng.int_max(fixtures.len())];
        let mut len = fixture.len();
        buf[..len].copy_from_slice(fixture);
        if rng.int_max(8) == 0 {
            len = rng.int_max(len + 1);
        }
        let count = 1 + rng.int_max(16);
        let mut k = 0usize;
        while k < count {
            if len == 0 {
                break;
            }
            let pos = rng.int_max(len);
            buf[pos] = rng.next() as u8;
            k += 1;
        }
        let input = &buf[..len];
        match parse(input) {
            Ok(mut cert) => {
                check_views(&cert, input);
                destroy(&mut cert);
            }
            Err(_) => {}
        }
        iter += 1;
    }
    return;
}

#[test]
fn test_fuzz_random_garbage() {
    let mut buf = [0u8; 128];
    let mut rng = Rng {
        state: 0x123456789abcdef0,
    };
    let mut iter = 0usize;
    while iter < 2048 {
        let n = rng.int_max(buf.len() + 1);
        let mut i = 0usize;
        while i < n {
            buf[i] = rng.next() as u8;
            i += 1;
        }
        if n > 4 && rng.int_max(2) == 0 {
            buf[0] = 0x30;
            buf[1] = rng.int_max(n) as u8;
        }
        let input = &buf[..n];
        match parse(input) {
            Ok(mut cert) => {
                check_views(&cert, input);
                destroy(&mut cert);
            }
            Err(_) => {}
        }
        iter += 1;
    }
    return;
}
