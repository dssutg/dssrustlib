use crate::pem;
use crate::x509;
use crate::x509::time;
use crate::*;

const ROOT_DER: &[u8] = include_bytes!("../testdata/chain_ec_root.der");
const INTER_DER: &[u8] = include_bytes!("../testdata/chain_ec_inter.der");
const LEAF_DER: &[u8] = include_bytes!("../testdata/chain_ec_leaf.der");
const LEAF_HOST: &str = "leaf.example.com";

const CHAIN_NOW: i64 = 1798761600;
const CHAIN_BEFORE: i64 = 1577836800;
const CHAIN_AFTER: i64 = 2208988800;

struct Chain {
    inter: x509::Certificate,
    leaf: x509::Certificate,
}

fn parse_chain() -> Chain {
    let inter_res = x509::parse(INTER_DER);
    let inter = match inter_res {
        Ok(v) => v,
        Err(e) => panic!("parse inter: {:?}", e),
    };
    let leaf_res = x509::parse(LEAF_DER);
    let leaf = match leaf_res {
        Ok(v) => v,
        Err(e) => panic!("parse leaf: {:?}", e),
    };
    return Chain { inter, leaf };
}

fn destroy_chain(chain: &mut Chain) {
    x509::destroy(&mut chain.inter);
    x509::destroy(&mut chain.leaf);
    return;
}

#[test]
fn test_append_der() {
    let mut store = Store::default();
    init(&mut store);
    assert!(
        append_der(&mut store, ROOT_DER).is_ok(),
        "append root failed"
    );
    assert!(
        append_der(&mut store, ROOT_DER).is_ok(),
        "append duplicate root failed"
    );
    assert!(
        append_der(&mut store, INTER_DER).is_ok(),
        "append inter failed"
    );
    assert!(
        store.roots.len() == 2,
        "roots len: got {}, want 2",
        store.roots.len()
    );
    let truncated = &ROOT_DER[..ROOT_DER.len() - 1];
    let err = match append_der(&mut store, truncated) {
        Ok(_) => Error::X509(x509::Error::None),
        Err(e) => e,
    };
    let is_parse_err = match err {
        Error::X509(pe) => pe != x509::Error::None,
        Error::Pem(_) => false,
        Error::Out_Of_Memory => false,
    };
    assert!(is_parse_err, "truncated DER: got {:?}", err);
    assert!(
        store.roots.len() == 2,
        "roots len after error: got {}, want 2",
        store.roots.len()
    );
    destroy(&mut store);
    return;
}

#[test]
fn test_append_pem() {
    let root_pem_res = pem::encode(pem::LABEL_CERTIFICATE, ROOT_DER);
    let root_pem = match root_pem_res {
        Ok(v) => v,
        Err(e) => panic!("root pem encode: {:?}", e),
    };
    let key_pem_res = pem::encode(pem::LABEL_PRIVATE_KEY, INTER_DER);
    let key_pem = match key_pem_res {
        Ok(v) => v,
        Err(e) => panic!("key pem encode: {:?}", e),
    };
    let inter_pem_res = pem::encode(pem::LABEL_CERTIFICATE, INTER_DER);
    let inter_pem = match inter_pem_res {
        Ok(v) => v,
        Err(e) => panic!("inter pem encode: {:?}", e),
    };
    let mut bundle: Vec<u8> = Vec::new();
    bundle.extend_from_slice(b"# a comment between blocks\n");
    bundle.extend_from_slice(&root_pem);
    bundle.extend_from_slice(&key_pem);
    bundle.extend_from_slice(b"text dump\n");
    bundle.extend_from_slice(&inter_pem);
    bundle.extend_from_slice(&root_pem);
    let mut store = Store::default();
    init(&mut store);
    let res = append_pem(&mut store, &bundle);
    assert!(res.is_ok(), "append_pem failed: {:?}", res);
    assert!(
        store.roots.len() == 2,
        "roots len: got {}, want 2",
        store.roots.len()
    );
    let res2 = append_pem(&mut store, &[]);
    assert!(res2.is_ok(), "append_pem empty failed: {:?}", res2);
    assert!(
        store.roots.len() == 2,
        "roots len after empty: got {}, want 2",
        store.roots.len()
    );
    destroy(&mut store);
    return;
}

struct Verify_Case {
    name: &'static str,
    leaf_index: i32,
    include_inter: bool,
    host: &'static str,
    now: i64,
    caller: x509::Error,
    system: x509::Error,
}

#[test]
fn test_verify() {
    let mut chain = parse_chain();
    let mut store = Store::default();
    init(&mut store);
    let res = append_der(&mut store, ROOT_DER);
    assert!(res.is_ok(), "append root failed: {:?}", res);
    let mut empty = Store::default();
    init(&mut empty);
    let system_untrusted = x509::Error::Unknown_Authority;
    let cases = [
        Verify_Case {
            name: "valid",
            leaf_index: 0,
            include_inter: true,
            host: LEAF_HOST,
            now: CHAIN_NOW,
            caller: x509::Error::None,
            system: system_untrusted,
        },
        Verify_Case {
            name: "no host name",
            leaf_index: 0,
            include_inter: true,
            host: "",
            now: CHAIN_NOW,
            caller: x509::Error::None,
            system: system_untrusted,
        },
        Verify_Case {
            name: "wrong host",
            leaf_index: 0,
            include_inter: true,
            host: "wrong.example.com",
            now: CHAIN_NOW,
            caller: x509::Error::Hostname_Mismatch,
            system: x509::Error::Hostname_Mismatch,
        },
        Verify_Case {
            name: "not yet valid",
            leaf_index: 0,
            include_inter: true,
            host: LEAF_HOST,
            now: CHAIN_BEFORE,
            caller: x509::Error::Not_Yet_Valid,
            system: x509::Error::Not_Yet_Valid,
        },
        Verify_Case {
            name: "expired",
            leaf_index: 0,
            include_inter: true,
            host: LEAF_HOST,
            now: CHAIN_AFTER,
            caller: x509::Error::Expired,
            system: x509::Error::Expired,
        },
        Verify_Case {
            name: "missing intermediate",
            leaf_index: 0,
            include_inter: false,
            host: LEAF_HOST,
            now: CHAIN_NOW,
            caller: x509::Error::Unknown_Authority,
            system: system_untrusted,
        },
        Verify_Case {
            name: "intermediate as leaf",
            leaf_index: 1,
            include_inter: false,
            host: LEAF_HOST,
            now: CHAIN_NOW,
            caller: x509::Error::No_SAN,
            system: x509::Error::No_SAN,
        },
    ];
    let mut ci = 0usize;
    while ci < cases.len() {
        let c = &cases[ci];
        ci += 1;
        let now = time::unix(c.now, 0);
        let leaf = if c.leaf_index == 0 {
            &chain.leaf
        } else {
            &chain.inter
        };
        let mut inters: Vec<&x509::Certificate> = Vec::new();
        if c.include_inter {
            inters.push(&chain.inter);
        }
        let caller = verify(Some(&store), leaf, &inters, c.host, now);
        assert!(
            caller == c.caller,
            "{}, caller store: got {:?}, want {:?}",
            c.name,
            caller,
            c.caller
        );
        let system = verify(None, leaf, &inters, c.host, now);
        assert!(
            system == c.system,
            "{}, system store: got {:?}, want {:?}",
            c.name,
            system,
            c.system
        );
        let other = verify(Some(&empty), leaf, &inters, c.host, now);
        let want = if c.caller != x509::Error::None {
            c.caller
        } else {
            x509::Error::Unknown_Authority
        };
        assert!(
            other == want,
            "{}, empty store: got {:?}, want {:?}",
            c.name,
            other,
            want
        );
    }
    destroy_chain(&mut chain);
    destroy(&mut store);
    destroy(&mut empty);
    return;
}
