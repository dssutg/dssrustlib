// from ../testdata. Pointer identity assertions (`chain[0] == &leaf`) become `std::ptr::eq`.

use crate::asn1;
use crate::hash;
use crate::time;
use crate::*;

const RSA_DER: &[u8] = include_bytes!("../testdata/rsa.der");
const EC_DER: &[u8] = include_bytes!("../testdata/ec.der");
const ED_DER: &[u8] = include_bytes!("../testdata/ed.der");
const PSS_DER: &[u8] = include_bytes!("../testdata/pss.der");
const RSA_SHA1_DER: &[u8] = include_bytes!("../testdata/rsa_sha1.der");
const EC_CHAIN_ROOT: &[u8] = include_bytes!("../testdata/chain_ec_root.der");
const EC_CHAIN_INTER: &[u8] = include_bytes!("../testdata/chain_ec_inter.der");
const EC_CHAIN_LEAF: &[u8] = include_bytes!("../testdata/chain_ec_leaf.der");
const EC_OTHER_ROOT: &[u8] = include_bytes!("../testdata/chain_ec_other_root.der");
const ED_CHAIN_ROOT: &[u8] = include_bytes!("../testdata/chain_ed_root.der");
const ED_CHAIN_LEAF: &[u8] = include_bytes!("../testdata/chain_ed_leaf.der");
const EC_EXPIRED_ROOT: &[u8] = include_bytes!("../testdata/chain_ec_expired_root.der");
const EC_EXP_LEAF: &[u8] = include_bytes!("../testdata/chain_ec_expleaf.der");
const NEG_ROOT: &[u8] = include_bytes!("../testdata/neg_root.der");
const NEG_NOKCS_INTER: &[u8] = include_bytes!("../testdata/neg_nokcs_inter.der");
const NEG_NOKCS_LEAF: &[u8] = include_bytes!("../testdata/neg_nokcs_leaf.der");
const NEG_NOTCA_INTER: &[u8] = include_bytes!("../testdata/neg_notca_inter.der");
const NEG_NOTCA_LEAF: &[u8] = include_bytes!("../testdata/neg_notca_leaf.der");
const NEG_EXPINTER: &[u8] = include_bytes!("../testdata/neg_expinter_inter.der");
const NEG_EXPINTER_LEAF: &[u8] = include_bytes!("../testdata/neg_expinter_leaf.der");
const NEG_PL_A: &[u8] = include_bytes!("../testdata/neg_pl_a.der");
const NEG_PL_B: &[u8] = include_bytes!("../testdata/neg_pl_b.der");
const NEG_PL_LEAF: &[u8] = include_bytes!("../testdata/neg_pl_leaf.der");
const NEG_EKU_INTER: &[u8] = include_bytes!("../testdata/neg_eku_inter.der");
const NEG_EKU_LEAF: &[u8] = include_bytes!("../testdata/neg_eku_leaf.der");
const NC_ROOT: &[u8] = include_bytes!("../testdata/nc_root.der");
const NC_INTER: &[u8] = include_bytes!("../testdata/nc_inter.der");
const NC_DIR_INTER: &[u8] = include_bytes!("../testdata/nc_dir_inter.der");
const NC_LEAF_OK: &[u8] = include_bytes!("../testdata/nc_leaf_ok.der");
const NC_LEAF_BAD: &[u8] = include_bytes!("../testdata/nc_leaf_bad.der");
const NC_LEAF_DIR: &[u8] = include_bytes!("../testdata/nc_leaf_dir.der");
const NC_EXCL_INTER: &[u8] = include_bytes!("../testdata/nc_excl_inter.der");
const NC_LEAF_WILD: &[u8] = include_bytes!("../testdata/nc_leaf_wild.der");
const EKU_ALT_BAD: &[u8] = include_bytes!("../testdata/eku_alt_bad.der");
const EKU_ALT_GOOD: &[u8] = include_bytes!("../testdata/eku_alt_good.der");
const EKU_ALT_LEAF: &[u8] = include_bytes!("../testdata/eku_alt_leaf.der");
const CYC_A: &[u8] = include_bytes!("../testdata/cyc_a.der");
const CYC_B: &[u8] = include_bytes!("../testdata/cyc_b.der");
const CYC_A_BY_B: &[u8] = include_bytes!("../testdata/cyc_a_by_b.der");
const CYC_B_BY_A: &[u8] = include_bytes!("../testdata/cyc_b_by_a.der");
const CYC_LEAF: &[u8] = include_bytes!("../testdata/cyc_leaf.der");
const SERIAL_ZERO_DER: &[u8] = include_bytes!("../testdata/serial_zero.der");
const DUP_EXTENSION_DER: &[u8] = include_bytes!("../testdata/dup_extension.der");

const CHAIN_NOW: i64 = 1798761600;
const CHAIN_BEFORE: i64 = 1577836800;
const CHAIN_AFTER: i64 = 2208988800;

fn parse_ok(der: &[u8]) -> Certificate {
    let cert_opt = parse(der);
    match cert_opt {
        Ok(cert) => return cert,
        Err(e) => panic!("parse failed: {:?}", e),
    }
}

#[test]
fn test_duplicate_extension() {
    let res = parse(DUP_EXTENSION_DER);
    let err = match res {
        Ok(cert) => {
            let mut c = cert;
            destroy(&mut c);
            Error::None
        }
        Err(e) => e,
    };
    assert!(
        err == Error::Duplicate_Extension,
        "duplicate extension: got {:?}, want {:?}",
        err,
        Error::Duplicate_Extension
    );
    return;
}

#[test]
fn test_parse_rsa() {
    let mut cert = parse_ok(RSA_DER);
    assert!(cert.version == 3, "version: got {}, want 3", cert.version);
    assert!(
        cert.signature_algorithm == Signature_Algorithm::RSA_SHA256,
        "sig alg: got {:?}, want RSA_SHA256",
        cert.signature_algorithm
    );
    assert!(
        cert.public_key_algorithm == Public_Key_Algorithm::RSA,
        "key alg: got {:?}, want RSA",
        cert.public_key_algorithm
    );
    assert!(
        cert.serial.len() == 20,
        "serial len: got {}, want 20",
        cert.serial.len()
    );
    assert!(
        cert.serial[0] == 0x07,
        "serial[0]: got {}, want 7",
        cert.serial[0]
    );
    assert!(
        cert.serial[19] == 0x56,
        "serial[19]: got {}, want 0x56",
        cert.serial[19]
    );
    assert!(
        cert.rsa_n.len() == 256,
        "rsa_n len: got {}, want 256",
        cert.rsa_n.len()
    );
    assert!(
        cert.rsa_e.len() == 3,
        "rsa_e len: got {}, want 3",
        cert.rsa_e.len()
    );
    assert!(
        cert.rsa_e[0] == 0x01,
        "rsa_e[0]: got {}, want 1",
        cert.rsa_e[0]
    );
    assert!(
        cert.rsa_e[2] == 0x01,
        "rsa_e[2]: got {}, want 1",
        cert.rsa_e[2]
    );
    assert!(
        time::to_unix_seconds(cert.not_before) == 1781290389,
        "not_before: got {}, want 1781290389",
        time::to_unix_seconds(cert.not_before)
    );
    assert!(cert.basic_constraints_valid, "basic constraints valid");
    assert!(cert.is_ca, "is_ca");
    assert!(
        cert.max_path_len == -1,
        "max_path_len: got {}, want -1",
        cert.max_path_len
    );
    assert!(
        cert.dns_names.len() == 1,
        "dns count: got {}, want 1",
        cert.dns_names.len()
    );
    assert!(
        cert.dns_names[0] == "localhost",
        "dns[0]: got {}, want localhost",
        cert.dns_names[0]
    );
    assert!(
        cert.ip_addresses.len() == 1,
        "ip count: got {}, want 1",
        cert.ip_addresses.len()
    );
    assert!(
        cert.ip_addresses[0].len() == 4,
        "ip len: got {}, want 4",
        cert.ip_addresses[0].len()
    );
    assert!(
        cert.ip_addresses[0][0] == 127,
        "ip[0]: got {}, want 127",
        cert.ip_addresses[0][0]
    );
    assert!(cert.raw_issuer.len() > 0, "issuer present");
    assert!(
        cert.raw_issuer == cert.raw_subject,
        "self-signed issuer==subject"
    );
    assert!(cert.subject_key_id.len() > 0, "SKI expected");
    assert!(!cert.unhandled_critical, "all criticals understood");
    assert!(cert.raw.len() == RSA_DER.len(), "raw len");
    assert!(cert.raw_tbs.len() > 0, "raw_tbs nonempty");
    assert!(cert.raw_spki.len() > 0, "raw_spki nonempty");
    assert!(
        cert.signature.len() == 256,
        "signature len: got {}, want 256",
        cert.signature.len()
    );
    destroy(&mut cert);
    return;
}

#[test]
fn test_parse_dn_and_serial() {
    let mut cert = parse_ok(RSA_DER);
    let attrs_res = parse_dn(&cert.raw_subject);
    let attrs = match attrs_res {
        Ok(v) => v,
        Err(e) => panic!("parse_dn: {:?}", e),
    };
    assert!(attrs.len() == 3, "attrs len: got {}, want 3", attrs.len());
    assert!(
        attrs[0].r#type == DN_Attribute_Type::Country,
        "attrs[0] type: got {:?}, want Country",
        attrs[0].r#type
    );
    assert!(
        attrs[0].value == "US",
        "attrs[0].value: got {}, want US",
        attrs[0].value
    );
    assert!(
        attrs[2].r#type == DN_Attribute_Type::Common_Name,
        "attrs[2] type"
    );
    assert!(
        attrs[2].value == "localhost",
        "attrs[2].value: got {}, want localhost",
        attrs[2].value
    );
    let cn = dn_get(&attrs, DN_Attribute_Type::Common_Name);
    assert!(cn.1 && cn.0 == "localhost", "dn_get CN");
    let missing = dn_get(&attrs, DN_Attribute_Type::Locality);
    assert!(!missing.1, "dn_get absent attribute");
    let s = dn_string(&attrs);
    assert!(
        s == "CN=localhost,O=\x4fdin Test,C=US",
        "dn_string: got {}, want CN=localhost,O=\x4fdin Test,C=US",
        s
    );
    let ss = serial_string(&cert);
    assert!(
        ss == "07:44:76:06:6F:A3:81:9E:72:A3:24:BC:52:CE:F3:92:0F:0E:71:56",
        "serial_string: got {}, want expected",
        ss
    );
    let der_res = marshal_dn(&attrs);
    let der = match der_res {
        Ok(v) => v,
        Err(e) => panic!("marshal_dn: {:?}", e),
    };
    assert!(der == cert.raw_subject, "marshal_dn round-trip mismatch");
    destroy(&mut cert);
    return;
}

#[test]
fn test_marshal_pkcs8_rsa() {
    let comps: [Vec<u8>; 8] = [
        vec![0x01, 0x02],
        vec![0x01, 0x00, 0x01],
        vec![0x03],
        vec![0x04],
        vec![0x05],
        vec![0x06],
        vec![0x07],
        vec![0x08],
    ];
    let key = Private_Key {
        algorithm: Public_Key_Algorithm::RSA,
        rsa_n: comps[0].clone(),
        rsa_e: comps[1].clone(),
        rsa_d: comps[2].clone(),
        rsa_p: comps[3].clone(),
        rsa_q: comps[4].clone(),
        rsa_dp: comps[5].clone(),
        rsa_dq: comps[6].clone(),
        rsa_iq: comps[7].clone(),
        private: Vec::new(),
        public: Vec::new(),
    };
    let der_res = marshal_pkcs8(&key);
    let der = match der_res {
        Ok(v) => v,
        Err(e) => panic!("marshal_pkcs8: {:?}", e),
    };
    let mut cur = asn1::Cursor { data: &der, pos: 0 };
    let mut body = match asn1::read_sequence(&mut cur) {
        Ok(v) => v,
        Err(e) => panic!("outer seq: {:?}", e),
    };
    let ver = match asn1::read_i64(&mut body) {
        Ok(v) => v,
        Err(e) => panic!("version: {:?}", e),
    };
    assert!(ver == 0, "version: got {}, want 0", ver);
    let mut alg = match asn1::read_sequence(&mut body) {
        Ok(v) => v,
        Err(e) => panic!("alg: {:?}", e),
    };
    let oid = match asn1::read_oid(&mut alg) {
        Ok(v) => v,
        Err(e) => panic!("oid: {:?}", e),
    };
    assert!(
        oid == &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x01],
        "rsaEncryption oid"
    );
    assert!(
        asn1::read_null(&mut alg) == asn1::Error::None,
        "NULL params"
    );
    assert!(asn1::done(&alg) == asn1::Error::None, "alg done");
    let pk = match asn1::read_octet_string(&mut body) {
        Ok(v) => v,
        Err(e) => panic!("pk: {:?}", e),
    };
    assert!(asn1::done(&body) == asn1::Error::None, "body done");
    let mut inner = asn1::Cursor { data: pk, pos: 0 };
    let mut rpk = match asn1::read_sequence(&mut inner) {
        Ok(v) => v,
        Err(e) => panic!("rpk: {:?}", e),
    };
    let rver = match asn1::read_i64(&mut rpk) {
        Ok(v) => v,
        Err(e) => panic!("rver: {:?}", e),
    };
    assert!(rver == 0, "rver: got {}, want 0", rver);
    let mut ci = 0usize;
    while ci < comps.len() {
        let got_res = asn1::read_unsigned_integer_bytes(&mut rpk);
        let got = match got_res {
            Ok(v) => v,
            Err(e) => panic!("component {}: {:?}", ci, e),
        };
        assert!(
            got == comps[ci].as_slice(),
            "component {}: got {:?}, want {:?}",
            ci,
            got,
            comps[ci]
        );
        ci += 1;
    }
    assert!(asn1::done(&rpk) == asn1::Error::None, "exactly 9 integers");
    assert!(asn1::done(&inner) == asn1::Error::None, "inner done");
    return;
}

#[test]
fn test_private_key_clear() {
    let mut k = Private_Key {
        algorithm: Public_Key_Algorithm::RSA,
        private: vec![0xAA, 0xBB, 0xCC, 0xDD],
        rsa_d: vec![0x11, 0x22, 0x33],
        rsa_p: vec![0x44, 0x55],
        ..Default::default()
    };
    private_key_clear(&mut k);
    assert!(k.private.is_empty(), "private cleared");
    assert!(k.rsa_d.is_empty(), "rsa_d cleared");
    assert!(k.rsa_p.is_empty(), "rsa_p cleared");
    assert!(
        k.algorithm == Public_Key_Algorithm::Unknown,
        "algorithm: got {:?}, want Unknown",
        k.algorithm
    );
    return;
}

#[test]
fn test_parse_ec() {
    let mut cert = parse_ok(EC_DER);
    assert!(
        cert.signature_algorithm == Signature_Algorithm::ECDSA_SHA256,
        "sig alg"
    );
    assert!(
        cert.public_key_algorithm == Public_Key_Algorithm::ECDSA_P256,
        "key alg"
    );
    assert!(
        cert.ec_point.len() == 65,
        "ec_point len: got {}, want 65",
        cert.ec_point.len()
    );
    assert!(
        cert.ec_point[0] == 0x04,
        "ec_point[0]: got {}, want 4",
        cert.ec_point[0]
    );
    assert!(
        time::to_unix_seconds(cert.not_after) == 2096650389,
        "not_after: got {}, want 2096650389",
        time::to_unix_seconds(cert.not_after)
    );
    assert!(cert.basic_constraints_valid, "basic constraints valid");
    assert!(!cert.is_ca, "is_ca false");
    assert!(cert.has_key_usage, "has_key_usage");
    assert!(
        key_usage_contains(cert.key_usage, Key_Usage_Bit::Digital_Signature),
        "digitalSignature"
    );
    assert!(
        !key_usage_contains(cert.key_usage, Key_Usage_Bit::Key_Cert_Sign),
        "not keyCertSign"
    );
    assert!(cert.has_ext_key_usage, "has_ext_key_usage");
    assert!(
        ext_key_usage_contains(cert.ext_key_usage, EKU_Bit::Server_Auth),
        "serverAuth"
    );
    assert!(
        !ext_key_usage_contains(cert.ext_key_usage, EKU_Bit::Client_Auth),
        "not clientAuth"
    );
    assert!(!cert.eku_has_unknown, "eku_has_unknown false");
    assert!(
        cert.dns_names.len() == 2,
        "dns count: got {}, want 2",
        cert.dns_names.len()
    );
    assert!(cert.dns_names[0] == "example.com", "dns[0]");
    assert!(cert.dns_names[1] == "*.example.com", "dns[1]");
    assert!(
        cert.ip_addresses.len() == 1,
        "ip count: got {}, want 1",
        cert.ip_addresses.len()
    );
    assert!(
        cert.ip_addresses[0].len() == 16,
        "ip len: got {}, want 16",
        cert.ip_addresses[0].len()
    );
    assert!(cert.ip_addresses[0][0] == 0x20, "ip[0]");
    assert!(cert.ip_addresses[0][1] == 0x01, "ip[1]");
    destroy(&mut cert);
    return;
}

#[test]
fn test_parse_ed25519() {
    let mut cert = parse_ok(ED_DER);
    assert!(
        cert.signature_algorithm == Signature_Algorithm::Ed25519,
        "sig alg"
    );
    assert!(
        cert.public_key_algorithm == Public_Key_Algorithm::Ed25519,
        "key alg"
    );
    assert!(
        cert.ec_point.len() == 32,
        "ec_point len: got {}, want 32",
        cert.ec_point.len()
    );
    assert!(
        cert.signature.len() == 64,
        "signature len: got {}, want 64",
        cert.signature.len()
    );
    destroy(&mut cert);
    return;
}

#[test]
fn test_serial_zero() {
    let mut cert = parse_ok(SERIAL_ZERO_DER);
    assert!(
        cert.serial.len() == 1,
        "serial len: got {}, want 1",
        cert.serial.len()
    );
    assert!(
        cert.serial[0] == 0x00,
        "serial[0]: got {}, want 0",
        cert.serial[0]
    );
    assert!(cert.is_ca, "is_ca");
    destroy(&mut cert);
    return;
}

#[test]
fn test_valid_at() {
    let mut cert = parse_ok(RSA_DER);
    let inside = time::unix(1893456000, 0);
    let before = time::unix(1577836800, 0);
    let after = time::unix(2208988800, 0);
    assert!(valid_at(&cert, inside), "inside validity");
    assert!(!valid_at(&cert, before), "before validity");
    assert!(!valid_at(&cert, after), "after validity");
    assert!(valid_at(&cert, cert.not_before), "not_before inclusive");
    assert!(valid_at(&cert, cert.not_after), "not_after inclusive");
    destroy(&mut cert);
    return;
}

#[test]
fn test_verify_hostname() {
    let mut ec = parse_ok(EC_DER);
    assert!(
        verify_hostname(&ec, "example.com") == Error::None,
        "example.com"
    );
    assert!(
        verify_hostname(&ec, "EXAMPLE.COM") == Error::None,
        "case-insensitive"
    );
    assert!(
        verify_hostname(&ec, "example.com.") == Error::None,
        "trailing dot"
    );
    assert!(
        verify_hostname(&ec, "api.example.com") == Error::None,
        "wildcard"
    );
    assert!(
        verify_hostname(&ec, "API.Example.Com") == Error::None,
        "wildcard case"
    );
    assert!(
        verify_hostname(&ec, "a.b.example.com") == Error::Hostname_Mismatch,
        "wildcard one label only"
    );
    assert!(
        verify_hostname(&ec, "example.org") == Error::Hostname_Mismatch,
        "other domain"
    );
    assert!(
        verify_hostname(&ec, "com") == Error::Hostname_Mismatch,
        "bare com"
    );
    assert!(
        verify_hostname(&ec, "2001:db8::1") == Error::None,
        "ipv6 SAN"
    );
    assert!(
        verify_hostname(&ec, "2001:db8::2") == Error::Hostname_Mismatch,
        "ipv6 mismatch"
    );
    let mut rsa = parse_ok(RSA_DER);
    assert!(
        verify_hostname(&rsa, "127.0.0.1") == Error::None,
        "ipv4 SAN"
    );
    assert!(
        verify_hostname(&rsa, "127.0.0.2") == Error::Hostname_Mismatch,
        "ipv4 mismatch"
    );
    assert!(verify_hostname(&rsa, "localhost") == Error::None, "dns SAN");
    let mut ed = parse_ok(ED_DER);
    assert!(
        verify_hostname(&ed, "ed.test") == Error::No_SAN,
        "ed no SAN"
    );
    destroy(&mut ec);
    destroy(&mut rsa);
    destroy(&mut ed);
    return;
}

#[test]
fn test_verify_hostname_hostile_input() {
    let mut ec = parse_ok(EC_DER);
    let hostile = [
        "]:80",
        "]:",
        "]",
        "[",
        "[]",
        "::::",
        ":",
        "]:a]:b",
        "\x00\x01\x02",
        "foo]:bar",
        "[not-closed",
        "*.*.*",
    ];
    let mut i = 0usize;
    while i < hostile.len() {
        let _ = verify_hostname(&ec, hostile[i]);
        i += 1;
    }
    destroy(&mut ec);
    return;
}

#[test]
fn test_truncation_sweep() {
    let mut n = 0usize;
    while n < EC_DER.len() {
        match parse(&EC_DER[..n]) {
            Ok(mut cert) => {
                destroy(&mut cert);
                panic!("truncated cert {} parsed", n);
            }
            Err(e) => {
                assert!(e != Error::None, "truncated cert must fail");
            }
        }
        n += 1;
    }
    let mut grown = vec![0u8; EC_DER.len() + 1];
    grown[..EC_DER.len()].copy_from_slice(EC_DER);
    match parse(&grown) {
        Ok(mut cert) => {
            destroy(&mut cert);
            panic!("trailing bytes parsed");
        }
        Err(_) => {}
    }
    return;
}

#[test]
fn test_verify_signature_ec() {
    let mut leaf = parse_ok(EC_CHAIN_LEAF);
    let mut inter = parse_ok(EC_CHAIN_INTER);
    let mut root = parse_ok(EC_CHAIN_ROOT);
    assert!(
        verify_signature(&leaf, &inter) == Error::None,
        "leaf by inter"
    );
    assert!(
        verify_signature(&inter, &root) == Error::None,
        "inter by root"
    );
    assert!(
        verify_signature(&leaf, &root) == Error::Signature_Invalid,
        "cross pairing invalid"
    );
    destroy(&mut leaf);
    destroy(&mut inter);
    destroy(&mut root);
    return;
}

#[test]
fn test_verify_signature_ed() {
    let mut leaf = parse_ok(ED_CHAIN_LEAF);
    let mut root = parse_ok(ED_CHAIN_ROOT);
    assert!(
        verify_signature(&leaf, &root) == Error::None,
        "ed signature: got {:?}",
        verify_signature(&leaf, &root)
    );
    destroy(&mut leaf);
    destroy(&mut root);
    return;
}

#[test]
fn test_verify_signature_rsa() {
    let mut rsa = parse_ok(RSA_DER);
    let mut ec = parse_ok(EC_DER);
    assert!(
        verify_signature(&rsa, &rsa) == Error::None,
        "rsa self-signature: got {:?}",
        verify_signature(&rsa, &rsa)
    );
    assert!(
        verify_signature(&rsa, &ec) == Error::Unsupported_Algorithm,
        "rsa with non-rsa issuer"
    );
    destroy(&mut rsa);
    destroy(&mut ec);
    return;
}

#[test]
fn test_verify_signature_sha1_rejected() {
    let mut c = parse_ok(RSA_SHA1_DER);
    assert!(
        c.signature_algorithm == Signature_Algorithm::RSA_SHA1,
        "signature algorithm SHA1"
    );
    assert!(
        verify_signature(&c, &c) == Error::Unsupported_Algorithm,
        "sha1 rejected"
    );
    destroy(&mut c);
    return;
}

#[test]
fn test_verify_signature_rsa_pss() {
    let mut pss = parse_ok(PSS_DER);
    assert!(
        pss.signature_algorithm == Signature_Algorithm::RSA_PSS,
        "PSS alg"
    );
    assert!(pss.pss_hash == hash::Algorithm::SHA256, "pss hash SHA256");
    assert!(
        pss.pss_mgf_hash == hash::Algorithm::SHA256,
        "pss mgf SHA256"
    );
    assert!(
        pss.pss_salt_len == 32,
        "pss salt len: got {}, want 32",
        pss.pss_salt_len
    );
    assert!(
        verify_signature(&pss, &pss) == Error::None,
        "pss verify: got {:?}",
        verify_signature(&pss, &pss)
    );
    destroy(&mut pss);
    return;
}

#[test]
fn test_verify_chain_ec() {
    let mut leaf = parse_ok(EC_CHAIN_LEAF);
    let mut inter = parse_ok(EC_CHAIN_INTER);
    let mut root = parse_ok(EC_CHAIN_ROOT);
    let roots = [&root];
    let inters = [&inter];
    let opts = Verify_Options {
        roots: &roots,
        intermediates: &inters,
        current_time: time::unix(CHAIN_NOW, 0),
        dns_name: "leaf.example.com",
        required_eku: Some(EKU_Bit::Server_Auth),
    };
    let chain_res = verify_chain(&leaf, opts);
    let chain = match chain_res {
        Ok(v) => v,
        Err(e) => panic!("verify_chain: {:?}", e),
    };
    assert!(chain.len() == 3, "chain len: got {}, want 3", chain.len());
    if chain.len() == 3 {
        assert!(std::ptr::eq(chain[0], &leaf), "chain[0] is leaf");
        assert!(std::ptr::eq(chain[1], &inter), "chain[1] is inter");
        assert!(std::ptr::eq(chain[2], &root), "chain[2] is root");
    }
    drop(chain);
    destroy(&mut leaf);
    destroy(&mut inter);
    destroy(&mut root);
    return;
}

#[test]
fn test_verify_chain_ed() {
    let mut leaf = parse_ok(ED_CHAIN_LEAF);
    let mut root = parse_ok(ED_CHAIN_ROOT);
    let roots = [&root];
    let opts = Verify_Options {
        roots: &roots,
        intermediates: &[],
        current_time: time::unix(CHAIN_NOW, 0),
        dns_name: "ed-leaf.example.com",
        required_eku: None,
    };
    let chain_res = verify_chain(&leaf, opts);
    let chain = match chain_res {
        Ok(v) => v,
        Err(e) => panic!("verify_chain ed: {:?}", e),
    };
    assert!(chain.len() == 2, "chain len: got {}, want 2", chain.len());
    drop(chain);
    destroy(&mut leaf);
    destroy(&mut root);
    return;
}

#[test]
fn test_verify_chain_negatives() {
    let mut leaf = parse_ok(EC_CHAIN_LEAF);
    let mut inter = parse_ok(EC_CHAIN_INTER);
    let mut root = parse_ok(EC_CHAIN_ROOT);
    let mut other = parse_ok(EC_OTHER_ROOT);
    let roots = [&root];
    let inters = [&inter];
    {
        let opts = Verify_Options {
            roots: &roots,
            intermediates: &[],
            current_time: time::unix(CHAIN_NOW, 0),
            dns_name: "",
            required_eku: None,
        };
        let err = match verify_chain(&leaf, opts) {
            Ok(v) => {
                drop(v);
                Error::None
            }
            Err(e) => e,
        };
        assert!(
            err == Error::Unknown_Authority,
            "missing intermediate: got {:?}, want Unknown_Authority",
            err
        );
    }
    {
        let bad_roots = [&other];
        let opts = Verify_Options {
            roots: &bad_roots,
            intermediates: &inters,
            current_time: time::unix(CHAIN_NOW, 0),
            dns_name: "",
            required_eku: None,
        };
        let err = match verify_chain(&leaf, opts) {
            Ok(v) => {
                drop(v);
                Error::None
            }
            Err(e) => e,
        };
        assert!(
            err == Error::Unknown_Authority,
            "untrusted anchor: got {:?}, want Unknown_Authority",
            err
        );
    }
    {
        let opts = Verify_Options {
            roots: &roots,
            intermediates: &inters,
            current_time: time::unix(CHAIN_AFTER, 0),
            dns_name: "",
            required_eku: None,
        };
        let err = match verify_chain(&leaf, opts) {
            Ok(v) => {
                drop(v);
                Error::None
            }
            Err(e) => e,
        };
        assert!(
            err == Error::Expired,
            "expired: got {:?}, want Expired",
            err
        );
    }
    {
        let opts = Verify_Options {
            roots: &roots,
            intermediates: &inters,
            current_time: time::unix(CHAIN_BEFORE, 0),
            dns_name: "",
            required_eku: None,
        };
        let err = match verify_chain(&leaf, opts) {
            Ok(v) => {
                drop(v);
                Error::None
            }
            Err(e) => e,
        };
        assert!(
            err == Error::Not_Yet_Valid,
            "not yet valid: got {:?}, want Not_Yet_Valid",
            err
        );
    }
    {
        let opts = Verify_Options {
            roots: &roots,
            intermediates: &inters,
            current_time: time::unix(CHAIN_NOW, 0),
            dns_name: "wrong.example.com",
            required_eku: None,
        };
        let err = match verify_chain(&leaf, opts) {
            Ok(v) => {
                drop(v);
                Error::None
            }
            Err(e) => e,
        };
        assert!(
            err == Error::Hostname_Mismatch,
            "hostname mismatch: got {:?}, want Hostname_Mismatch",
            err
        );
    }
    {
        let opts = Verify_Options {
            roots: &roots,
            intermediates: &inters,
            current_time: time::unix(CHAIN_NOW, 0),
            dns_name: "",
            required_eku: Some(EKU_Bit::Client_Auth),
        };
        let err = match verify_chain(&leaf, opts) {
            Ok(v) => {
                drop(v);
                Error::None
            }
            Err(e) => e,
        };
        assert!(
            err == Error::Incompatible_Usage,
            "required EKU: got {:?}, want Incompatible_Usage",
            err
        );
    }
    destroy(&mut leaf);
    destroy(&mut inter);
    destroy(&mut root);
    destroy(&mut other);
    return;
}

#[test]
fn test_verify_chain_expired_anchor_rejected() {
    let mut leaf = parse_ok(EC_EXP_LEAF);
    let mut root = parse_ok(EC_EXPIRED_ROOT);
    assert!(
        !valid_at(&root, time::unix(CHAIN_NOW, 0)),
        "anchor really expired"
    );
    let roots = [&root];
    let opts = Verify_Options {
        roots: &roots,
        intermediates: &[],
        current_time: time::unix(CHAIN_NOW, 0),
        dns_name: "",
        required_eku: None,
    };
    let err = match verify_chain(&leaf, opts) {
        Ok(v) => {
            drop(v);
            Error::None
        }
        Err(e) => e,
    };
    assert!(
        err == Error::Unknown_Authority,
        "expired anchor: got {:?}, want Unknown_Authority",
        err
    );
    destroy(&mut leaf);
    destroy(&mut root);
    return;
}

#[test]
fn test_verify_chain_eku_nesting() {
    let mut root = parse_ok(NEG_ROOT);
    let mut inter = parse_ok(NEG_EKU_INTER);
    let mut leaf = parse_ok(NEG_EKU_LEAF);
    let roots = [&root];
    let inters = [&inter];
    let now = time::unix(CHAIN_NOW, 0);
    {
        let opts = Verify_Options {
            roots: &roots,
            intermediates: &inters,
            current_time: now,
            dns_name: "",
            required_eku: None,
        };
        let chain_res = verify_chain(&leaf, opts);
        let chain = match chain_res {
            Ok(v) => v,
            Err(e) => panic!("no EKU requirement: {:?}", e),
        };
        assert!(chain.len() == 3, "chain len: got {}, want 3", chain.len());
    }
    {
        let opts = Verify_Options {
            roots: &roots,
            intermediates: &inters,
            current_time: now,
            dns_name: "",
            required_eku: Some(EKU_Bit::Server_Auth),
        };
        let err = match verify_chain(&leaf, opts) {
            Ok(v) => {
                drop(v);
                Error::None
            }
            Err(e) => e,
        };
        assert!(
            err == Error::Incompatible_Usage,
            "eku nesting: got {:?}, want Incompatible_Usage",
            err
        );
    }
    destroy(&mut root);
    destroy(&mut inter);
    destroy(&mut leaf);
    return;
}

#[test]
fn test_verify_chain_eku_alt_path() {
    let mut root = parse_ok(NEG_ROOT);
    let mut bad = parse_ok(EKU_ALT_BAD);
    let mut good = parse_ok(EKU_ALT_GOOD);
    let mut leaf = parse_ok(EKU_ALT_LEAF);
    let now = time::unix(CHAIN_NOW, 0);
    let roots = [&root];
    {
        let inters = [&bad, &good];
        let opts = Verify_Options {
            roots: &roots,
            intermediates: &inters,
            current_time: now,
            dns_name: "",
            required_eku: Some(EKU_Bit::Server_Auth),
        };
        let chain_res = verify_chain(&leaf, opts);
        let chain = match chain_res {
            Ok(v) => v,
            Err(e) => panic!("bad-first: {:?}", e),
        };
        assert!(chain.len() == 3, "chain len: got {}, want 3", chain.len());
        if chain.len() == 3 {
            assert!(
                std::ptr::eq(chain[1], &good),
                "must select serverAuth-permitting intermediate"
            );
        }
    }
    {
        let inters = [&good, &bad];
        let opts = Verify_Options {
            roots: &roots,
            intermediates: &inters,
            current_time: now,
            dns_name: "",
            required_eku: Some(EKU_Bit::Server_Auth),
        };
        let chain_res = verify_chain(&leaf, opts);
        let chain = match chain_res {
            Ok(v) => v,
            Err(e) => panic!("good-first: {:?}", e),
        };
        assert!(chain.len() == 3, "chain len: got {}, want 3", chain.len());
        if chain.len() == 3 {
            assert!(
                std::ptr::eq(chain[1], &good),
                "must select serverAuth-permitting intermediate"
            );
        }
    }
    destroy(&mut root);
    destroy(&mut bad);
    destroy(&mut good);
    destroy(&mut leaf);
    return;
}

#[test]
fn test_verify_chain_name_constraints_permitted() {
    let mut root = parse_ok(NC_ROOT);
    let mut inter = parse_ok(NC_INTER);
    let mut leaf = parse_ok(NC_LEAF_OK);
    assert!(!inter.unhandled_critical, "critical NC recognized");
    let roots = [&root];
    let inters = [&inter];
    let opts = Verify_Options {
        roots: &roots,
        intermediates: &inters,
        current_time: time::unix(CHAIN_NOW, 0),
        dns_name: "",
        required_eku: None,
    };
    let chain_res = verify_chain(&leaf, opts);
    let chain = match chain_res {
        Ok(v) => v,
        Err(e) => panic!("nc permitted: {:?}", e),
    };
    assert!(chain.len() == 3, "chain len: got {}, want 3", chain.len());
    drop(chain);
    destroy(&mut root);
    destroy(&mut inter);
    destroy(&mut leaf);
    return;
}

#[test]
fn test_verify_chain_name_constraints_violation() {
    let mut root = parse_ok(NC_ROOT);
    let mut inter = parse_ok(NC_INTER);
    let mut leaf = parse_ok(NC_LEAF_BAD);
    let roots = [&root];
    let inters = [&inter];
    let opts = Verify_Options {
        roots: &roots,
        intermediates: &inters,
        current_time: time::unix(CHAIN_NOW, 0),
        dns_name: "",
        required_eku: None,
    };
    let err = match verify_chain(&leaf, opts) {
        Ok(v) => {
            drop(v);
            Error::None
        }
        Err(e) => e,
    };
    assert!(
        err == Error::Unknown_Authority,
        "nc violation: got {:?}, want Unknown_Authority",
        err
    );
    destroy(&mut root);
    destroy(&mut inter);
    destroy(&mut leaf);
    return;
}

#[test]
fn test_verify_chain_name_constraints_wildcard_excluded() {
    let mut root = parse_ok(NC_ROOT);
    let mut inter = parse_ok(NC_EXCL_INTER);
    let mut leaf = parse_ok(NC_LEAF_WILD);
    let roots = [&root];
    let inters = [&inter];
    let opts = Verify_Options {
        roots: &roots,
        intermediates: &inters,
        current_time: time::unix(CHAIN_NOW, 0),
        dns_name: "",
        required_eku: None,
    };
    let err = match verify_chain(&leaf, opts) {
        Ok(v) => {
            drop(v);
            Error::None
        }
        Err(e) => e,
    };
    assert!(
        err == Error::Unknown_Authority,
        "wildcard excluded: got {:?}, want Unknown_Authority",
        err
    );
    destroy(&mut root);
    destroy(&mut inter);
    destroy(&mut leaf);
    return;
}

#[test]
fn test_verify_chain_name_constraints_unevaluable_fail_closed() {
    let mut root = parse_ok(NC_ROOT);
    let mut inter = parse_ok(NC_DIR_INTER);
    let mut leaf = parse_ok(NC_LEAF_DIR);
    let roots = [&root];
    let inters = [&inter];
    let opts = Verify_Options {
        roots: &roots,
        intermediates: &inters,
        current_time: time::unix(CHAIN_NOW, 0),
        dns_name: "",
        required_eku: None,
    };
    let err = match verify_chain(&leaf, opts) {
        Ok(v) => {
            drop(v);
            Error::None
        }
        Err(e) => e,
    };
    assert!(
        err == Error::Unknown_Authority,
        "unevaluable NC: got {:?}, want Unknown_Authority",
        err
    );
    destroy(&mut root);
    destroy(&mut inter);
    destroy(&mut leaf);
    return;
}

#[test]
fn test_verify_chain_cross_signed_cycle() {
    let mut a = parse_ok(CYC_A);
    let mut b = parse_ok(CYC_B);
    let mut a_by_b = parse_ok(CYC_A_BY_B);
    let mut b_by_a = parse_ok(CYC_B_BY_A);
    let mut leaf = parse_ok(CYC_LEAF);
    let inters = [&a, &b, &a_by_b, &b_by_a];
    let opts = Verify_Options {
        roots: &[],
        intermediates: &inters,
        current_time: time::unix(CHAIN_NOW, 0),
        dns_name: "",
        required_eku: None,
    };
    let err = match verify_chain(&leaf, opts) {
        Ok(v) => {
            drop(v);
            Error::None
        }
        Err(e) => e,
    };
    assert!(
        err == Error::Unknown_Authority,
        "cycle: got {:?}, want Unknown_Authority",
        err
    );
    destroy(&mut a);
    destroy(&mut b);
    destroy(&mut a_by_b);
    destroy(&mut b_by_a);
    destroy(&mut leaf);
    return;
}

#[test]
fn test_verify_chain_rsa_selfsigned() {
    let mut rsa = parse_ok(RSA_DER);
    let roots = [&rsa];
    let opts = Verify_Options {
        roots: &roots,
        intermediates: &[],
        current_time: time::unix(CHAIN_NOW, 0),
        dns_name: "",
        required_eku: None,
    };
    let chain_res = verify_chain(&rsa, opts);
    let chain = match chain_res {
        Ok(v) => v,
        Err(e) => panic!("rsa self-signed: {:?}", e),
    };
    assert!(chain.len() >= 1, "RSA self-signed chain built");
    drop(chain);
    destroy(&mut rsa);
    return;
}

#[test]
fn test_verify_chain_bad_issuers() {
    let mut root = parse_ok(NEG_ROOT);
    let now = time::unix(CHAIN_NOW, 0);
    let roots = [&root];
    {
        let mut inter = parse_ok(NEG_NOKCS_INTER);
        let mut leaf = parse_ok(NEG_NOKCS_LEAF);
        let inters = [&inter];
        let opts = Verify_Options {
            roots: &roots,
            intermediates: &inters,
            current_time: now,
            dns_name: "",
            required_eku: None,
        };
        let err = match verify_chain(&leaf, opts) {
            Ok(v) => {
                drop(v);
                Error::None
            }
            Err(e) => e,
        };
        assert!(
            err == Error::Unknown_Authority,
            "no keyCertSign: got {:?}, want Unknown_Authority",
            err
        );
        destroy(&mut inter);
        destroy(&mut leaf);
    }
    {
        let mut inter = parse_ok(NEG_NOTCA_INTER);
        let mut leaf = parse_ok(NEG_NOTCA_LEAF);
        let inters = [&inter];
        let opts = Verify_Options {
            roots: &roots,
            intermediates: &inters,
            current_time: now,
            dns_name: "",
            required_eku: None,
        };
        let err = match verify_chain(&leaf, opts) {
            Ok(v) => {
                drop(v);
                Error::None
            }
            Err(e) => e,
        };
        assert!(
            err == Error::Unknown_Authority,
            "cA=false: got {:?}, want Unknown_Authority",
            err
        );
        destroy(&mut inter);
        destroy(&mut leaf);
    }
    {
        let mut inter = parse_ok(NEG_EXPINTER);
        let mut leaf = parse_ok(NEG_EXPINTER_LEAF);
        assert!(!valid_at(&inter, now), "intermediate expired");
        let inters = [&inter];
        let opts = Verify_Options {
            roots: &roots,
            intermediates: &inters,
            current_time: now,
            dns_name: "",
            required_eku: None,
        };
        let err = match verify_chain(&leaf, opts) {
            Ok(v) => {
                drop(v);
                Error::None
            }
            Err(e) => e,
        };
        assert!(
            err == Error::Unknown_Authority,
            "expired intermediate: got {:?}, want Unknown_Authority",
            err
        );
        destroy(&mut inter);
        destroy(&mut leaf);
    }
    {
        let mut a = parse_ok(NEG_PL_A);
        let mut b = parse_ok(NEG_PL_B);
        let mut leaf = parse_ok(NEG_PL_LEAF);
        let inters = [&a, &b];
        let opts = Verify_Options {
            roots: &roots,
            intermediates: &inters,
            current_time: now,
            dns_name: "",
            required_eku: None,
        };
        let err = match verify_chain(&leaf, opts) {
            Ok(v) => {
                drop(v);
                Error::None
            }
            Err(e) => e,
        };
        assert!(
            err == Error::Unknown_Authority,
            "pathlen violation: got {:?}, want Unknown_Authority",
            err
        );
        destroy(&mut a);
        destroy(&mut b);
        destroy(&mut leaf);
    }
    destroy(&mut root);
    return;
}

fn check_tamper_sweep(der: &[u8], issuer_der: &[u8], high: bool) {
    let mut issuer = parse_ok(issuer_der);
    let mut buf = der.to_vec();
    let pivot = der.len() / 2;
    let mut min = 0usize;
    let mut max = pivot;
    if high {
        min = pivot;
        max = der.len();
    }
    let mut pos = min;
    while pos < max {
        buf.copy_from_slice(der);
        buf[pos] ^= 0x01;
        match parse(&buf) {
            Ok(mut cert) => {
                let accepted = verify_signature(&cert, &issuer) == Error::None;
                destroy(&mut cert);
                assert!(!accepted, "tampered byte {} parsed and verified", pos);
            }
            Err(_) => {}
        }
        pos += 1;
    }
    destroy(&mut issuer);
    return;
}

#[test]
fn test_verify_signature_tamper_sweep_ecdsa_1() {
    check_tamper_sweep(EC_CHAIN_LEAF, EC_CHAIN_INTER, false);
    return;
}

#[test]
fn test_verify_signature_tamper_sweep_ecdsa_2() {
    check_tamper_sweep(EC_CHAIN_LEAF, EC_CHAIN_INTER, true);
    return;
}

#[test]
fn test_verify_signature_tamper_sweep_ed25519_1() {
    check_tamper_sweep(ED_CHAIN_LEAF, ED_CHAIN_ROOT, false);
    return;
}

#[test]
fn test_verify_signature_tamper_sweep_ed25519_2() {
    check_tamper_sweep(ED_CHAIN_LEAF, ED_CHAIN_ROOT, true);
    return;
}

#[test]
fn test_marshal_spki_and_certificate_roundtrip() {
    let fixtures = [RSA_DER, EC_DER, ED_DER];
    let mut i = 0usize;
    while i < fixtures.len() {
        let mut cert = parse_ok(fixtures[i]);
        let key = Public_Key {
            algorithm: cert.public_key_algorithm,
            rsa_n: cert.rsa_n.clone(),
            rsa_e: cert.rsa_e.clone(),
            ec_point: cert.ec_point.clone(),
        };
        let spki_res = marshal_spki(&key);
        let spki = match spki_res {
            Ok(v) => v,
            Err(e) => panic!("marshal_spki {}: {:?}", i, e),
        };
        assert!(
            spki == cert.raw_spki,
            "SPKI round-trip mismatch for fixture {}",
            i
        );
        let cert_res =
            marshal_certificate(&cert.raw_tbs, cert.signature_algorithm, &cert.signature);
        let rec = match cert_res {
            Ok(v) => v,
            Err(e) => panic!("marshal_certificate {}: {:?}", i, e),
        };
        assert!(
            rec == cert.raw,
            "Certificate round-trip mismatch for fixture {}",
            i
        );
        destroy(&mut cert);
        i += 1;
    }
    return;
}

#[test]
fn test_marshal_extensions_roundtrip() {
    let bc = match marshal_ext_basic_constraints(true, -1, true) {
        Ok(v) => v,
        Err(e) => panic!("bc: {:?}", e),
    };
    let bc_expected: [u8; 17] = [
        0x30, 0x0F, 0x06, 0x03, 0x55, 0x1D, 0x13, 0x01, 0x01, 0xFF, 0x04, 0x05, 0x30, 0x03, 0x01,
        0x01, 0xFF,
    ];
    assert!(
        bc == &bc_expected[..],
        "bc encoded: got {:02x?}, want {:02x?}",
        bc,
        bc_expected
    );
    let ku = match marshal_ext_key_usage(1u16 << 0, false) {
        Ok(v) => v,
        Err(e) => panic!("ku: {:?}", e),
    };
    assert!(ku.len() > 0, "key usage encoded");
    let eku = match marshal_ext_ext_key_usage(1u8 << 0, false) {
        Ok(v) => v,
        Err(e) => panic!("eku: {:?}", e),
    };
    assert!(eku.len() > 0, "eku encoded");
    let names = vec!["example.com".to_string()];
    let ips = vec![vec![127, 0, 0, 1]];
    let san = match marshal_ext_san(&names, &ips, false) {
        Ok(v) => v,
        Err(e) => panic!("san: {:?}", e),
    };
    assert!(san.len() > 0, "san encoded");
    let key = Public_Key {
        algorithm: Public_Key_Algorithm::RSA,
        rsa_n: vec![0x01, 0x02],
        rsa_e: vec![0x01, 0x00, 0x01],
        ec_point: Vec::new(),
    };
    let cri = match marshal_csr_info(&[], &key, &[bc.clone(), san.clone()]) {
        Ok(v) => v,
        Err(e) => panic!("cri: {:?}", e),
    };
    let csr = match marshal_csr(&cri, Signature_Algorithm::RSA_SHA256, &[0u8; 8]) {
        Ok(v) => v,
        Err(e) => panic!("csr: {:?}", e),
    };
    assert!(csr.len() > 0, "csr encoded");
    return;
}
