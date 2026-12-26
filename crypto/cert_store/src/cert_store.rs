//!

use crate::pem;
use crate::x509;
use crate::x509::time::{self, Time};
use std::collections::HashSet;

/// Error is the error union returned by store loading functions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// An X.509 parse/validation error.
    X509(x509::Error),
    /// A PEM decode error.
    Pem(pem::Decode_Error),
    /// Allocation failed (kept for API parity).
    Out_Of_Memory,
}

/// Store holds trusted root certificates.
#[derive(Default)]
pub struct Store {
    /// roots are the parsed trusted root certificates.
    pub roots: Vec<x509::Certificate>,
    /// seen is the set of DER inputs already added.
    pub seen: HashSet<Vec<u8>>,
}

/// init prepares an empty store.
pub fn init(store: &mut Store) {
    store.roots = Vec::new();
    store.seen = HashSet::new();
    return;
}

/// destroy frees every certificate in the store and resets it.
pub fn destroy(store: &mut Store) {
    store.roots.clear();
    store.seen.clear();
    *store = Store::default();
    return;
}

/// append_der adds a DER-encoded certificate as a trusted root. The bytes are copied. A certificate already in the store is ignored, and on error the store is unchanged.
pub fn append_der(store: &mut Store, der: &[u8]) -> Result<(), Error> {
    let key = der.to_vec();
    if store.seen.contains(&key) {
        return Ok(());
    }
    let cert_res = x509::parse(der);
    let cert = match cert_res {
        Ok(v) => v,
        Err(e) => return Err(Error::X509(e)),
    };
    store.roots.push(cert);
    store.seen.insert(key);
    return Ok(());
}

/// append_pem adds every CERTIFICATE block in `data` as a trusted root, in order, skipping other blocks and the text between them. It stops at the first block that fails to decode or parse; the roots added before it stay in the store.
pub fn append_pem(store: &mut Store, data: &[u8]) -> Result<(), Error> {
    let mut rest = data;
    loop {
        let decoded = pem::decode(rest);
        let blk_opt = decoded.0;
        let next = decoded.1;
        let derr = decoded.2;
        if derr != pem::Decode_Error::None {
            return Err(Error::Pem(derr));
        }
        rest = next;
        let blk;
        match blk_opt {
            Some(v) => blk = v,
            None => return Ok(()),
        }
        if blk.label == pem::LABEL_CERTIFICATE {
            let res = append_der(store, &blk.data);
            match res {
                Ok(_) => {}
                Err(e) => return Err(e),
            }
        }
    }
}

fn check_leaf(leaf: &x509::Certificate, host_name: &str, now: Time) -> x509::Error {
    if time::diff(now, leaf.not_before) > 0 {
        return x509::Error::Not_Yet_Valid;
    }
    if time::diff(leaf.not_after, now) > 0 {
        return x509::Error::Expired;
    }
    if !host_name.is_empty() {
        return x509::verify_hostname(leaf, host_name);
    }
    return x509::Error::None;
}

fn verify_with_roots(
    roots: &[&x509::Certificate],
    leaf: &x509::Certificate,
    intermediates: &[&x509::Certificate],
    host_name: &str,
    now: Time,
) -> x509::Error {
    let opts = x509::Verify_Options {
        roots,
        intermediates,
        current_time: now,
        dns_name: host_name,
        required_eku: Some(x509::EKU_Bit::Server_Auth),
    };
    let chain_res = x509::verify_chain(leaf, opts);
    match chain_res {
        Ok(v) => {
            drop(v);
            return x509::Error::None;
        }
        Err(e) => return e,
    }
}

/// verify checks that `leaf`, with the peer's `intermediates`, chains to a trusted root and is valid for TLS server authentication at `now`. A non-empty `host_name` must match the leaf.
pub fn verify(
    store: Option<&Store>,
    leaf: &x509::Certificate,
    intermediates: &[&x509::Certificate],
    host_name: &str,
    now: Time,
) -> x509::Error {
    match store {
        None => {
            let leaf_err = check_leaf(leaf, host_name, now);
            if leaf_err != x509::Error::None {
                return leaf_err;
            }
            return x509::Error::Unknown_Authority;
        }
        Some(st) => {
            let mut roots: Vec<&x509::Certificate> = Vec::with_capacity(st.roots.len());
            let mut i = 0usize;
            while i < st.roots.len() {
                roots.push(&st.roots[i]);
                i += 1;
            }
            return verify_with_roots(&roots, leaf, intermediates, host_name, now);
        }
    }
}
