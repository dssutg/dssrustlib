use crate::hash;
use crate::tls_api::test_write_empty_certificate;

fn hash_bytes(algo: hash::Algorithm, data: &[u8]) -> Vec<u8> {
    let len = hash::digest_size(algo);
    let mut out = vec![0u8; len];
    let mut ctx = hash::empty_context();
    hash::init(&mut ctx, algo);
    hash::update(&mut ctx, data);
    hash::finalize(&mut ctx, &mut out);
    return out;
}

#[test]
fn test_tls_empty_client_certificate() {
    let mut storage = [0u8; 64];
    let mut transcript = hash::empty_context();
    let mut client_hash = hash::empty_context();
    let mut tmp = [0u8; hash::MAX_DIGEST_SIZE];
    hash::init(&mut transcript, hash::Algorithm::SHA256);
    hash::update(&mut transcript, &[0xab]);

    let n_res = test_write_empty_certificate(&mut storage, &mut transcript, &mut client_hash);
    let n = match n_res {
        Ok(v) => v,
        Err(e) => panic!("test_write_empty_certificate: {:?}", e),
    };
    let expected: [u8; 14] = [0x17, 0x03, 0x03, 0, 25, 0x0b, 0, 0, 4, 0, 0, 0, 0, 0x16];
    assert!(
        n == expected.len(),
        "record len: got {}, want {}",
        n,
        expected.len()
    );
    assert!(
        storage[..n] == expected[..],
        "record bytes mismatch: got {:02x?}, want {:02x?}",
        &storage[..n],
        expected
    );

    let hlen = hash::digest_size(hash::Algorithm::SHA256);
    let want = hash_bytes(hash::Algorithm::SHA256, &[0xab, 0x0b, 0, 0, 4, 0, 0, 0, 0]);
    hash::finalize(&mut client_hash, &mut tmp[..hlen]);
    assert!(
        tmp[..hlen] == want[..],
        "client_hash mismatch: got {:02x?}, want {:02x?}",
        &tmp[..hlen],
        &want[..]
    );

    let want2 = hash_bytes(hash::Algorithm::SHA256, &[0xab]);
    hash::finalize(&mut transcript, &mut tmp[..hlen]);
    assert!(
        tmp[..hlen] == want2[..],
        "transcript mismatch: got {:02x?}, want {:02x?}",
        &tmp[..hlen],
        &want2[..]
    );
    return;
}

#[test]
fn test_mlkem768_roundtrip() {
    let mut dk = crate::mlkem::Decapsulation_Key::default();
    let mut seed = [0u8; 64];
    let mut i = 0usize;
    while i < 64 {
        seed[i] = i as u8;
        i += 1;
    }
    assert!(
        crate::mlkem::decapsulation_key_set_bytes(&mut dk, &seed),
        "mlkem keygen"
    );
    let mut ek_bytes = [0u8; crate::mlkem::ENCAPSKEYBYTES];
    assert!(
        crate::mlkem::decapsulation_key_encaps_bytes(&dk, &mut ek_bytes),
        "mlkem ek bytes"
    );
    let mut ek = crate::mlkem::Encapsulation_Key::default();
    assert!(
        crate::mlkem::encapsulation_key_set_bytes(&mut ek, &ek_bytes),
        "mlkem ek set"
    );
    let mut m = [0u8; 32];
    i = 0;
    while i < 32 {
        m[i] = (0xa0 + i) as u8;
        i += 1;
    }
    let mut ss1 = [0u8; 32];
    let mut ct = [0u8; crate::mlkem::CIPHERTEXTBYTES];
    assert!(
        crate::mlkem::encaps_internal(&ek, &mut ss1, &mut ct, &m),
        "mlkem encaps"
    );
    let mut ss2 = [0u8; 32];
    assert!(crate::mlkem::decaps(&dk, &ct, &mut ss2), "mlkem decaps");
    assert!(ss1 == ss2, "mlkem shared secret mismatch");
    ct[0] ^= 1;
    let mut ss3 = [0u8; 32];
    assert!(
        crate::mlkem::decaps(&dk, &ct, &mut ss3),
        "mlkem implicit reject"
    );
    assert!(ss3 != ss1, "mlkem implicit rejection must differ");
    return;
}

#[test]
fn test_ecdh_roundtrip() {
    use crate::curve_ecdh::{self, Curve};
    let curves = [
        Curve::X25519,
        Curve::X448,
        Curve::SECP256R1,
        Curve::SECP384R1,
    ];
    let mut ci = 0usize;
    while ci < curves.len() {
        let a_opt = curve_ecdh::private_key_generate(curves[ci]);
        let b_opt = curve_ecdh::private_key_generate(curves[ci]);
        let a = match a_opt {
            Some(v) => v,
            None => panic!("keygen a failed for curve {}", ci),
        };
        let b = match b_opt {
            Some(v) => v,
            None => panic!("keygen b failed for curve {}", ci),
        };
        let a_pub = curve_ecdh::private_key_public_bytes(&a);
        let b_pub = curve_ecdh::private_key_public_bytes(&b);
        let ab_opt = curve_ecdh::ecdh(&a, &b_pub);
        let ba_opt = curve_ecdh::ecdh(&b, &a_pub);
        let ab = match ab_opt {
            Some(v) => v,
            None => panic!("ecdh ab failed curve {}", ci),
        };
        let ba = match ba_opt {
            Some(v) => v,
            None => panic!("ecdh ba failed curve {}", ci),
        };
        assert!(ab == ba, "ecdh mismatch curve {}", ci);
        ci += 1;
    }
    return;
}

#[test]
fn test_aead_roundtrip() {
    use crate::hash;
    use crate::tls_crypto::{
        aead_init, aead_open, aead_seal, Aead_Algorithm, Aead_Ctx, AEAD_IV_SIZE, AEAD_TAG_SIZE,
    };
    let algos = [
        Aead_Algorithm::AES_GCM_128,
        Aead_Algorithm::AES_GCM_256,
        Aead_Algorithm::CHACHA20POLY1305,
    ];
    let mut ai = 0usize;
    while ai < algos.len() {
        let klen = crate::tls_crypto::aead_key_size(algos[ai]);
        let mut key = vec![0u8; klen];
        let mut i = 0usize;
        while i < klen {
            key[i] = (i + 1) as u8;
            i += 1;
        }
        let mut ctx = Aead_Ctx::default();
        aead_init(&mut ctx, algos[ai], &key);
        let iv = [0u8; AEAD_IV_SIZE];
        let aad = [0x17u8, 0x03, 0x03, 0x00, 0x10];
        let plain = b"hello tls aead";
        let mut cipher = vec![0u8; plain.len()];
        let mut tag = [0u8; AEAD_TAG_SIZE];
        aead_seal(&mut ctx, &mut cipher, &mut tag, &iv, &aad, plain);
        let mut out = vec![0u8; plain.len()];
        let ok = aead_open(&mut ctx, &mut out, &iv, &aad, &cipher, &tag);
        assert!(ok, "aead open failed algo {}", ai);
        assert!(out == plain, "aead plaintext mismatch algo {}", ai);
        tag[0] ^= 1;
        let ok2 = aead_open(&mut ctx, &mut out, &iv, &aad, &cipher, &tag);
        assert!(!ok2, "aead accepted bad tag algo {}", ai);
        let _ = hash::MAX_DIGEST_SIZE;
        ai += 1;
    }
    return;
}
