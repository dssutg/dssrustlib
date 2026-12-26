//!

use crate::x509::ec;
use crate::x509::ed25519;
use crate::x509::hash;
use crate::x509::name_constraints;
use crate::x509::rsa;
use crate::x509::time::{self, Time};
use crate::x509::x509_types::*;

/// valid_at returns true if and only if `now` falls within the certificate's validity window (inclusive on both ends).
pub fn valid_at(cert: &Certificate, now: Time) -> bool {
    return time::diff(cert.not_before, now) >= 0 && time::diff(now, cert.not_after) >= 0;
}

fn trim_suffix_dot(s: &str) -> &str {
    let b = s.as_bytes();
    if b.len() > 0 && b[b.len() - 1] == b'.' {
        return &s[..s.len() - 1];
    }
    return s;
}

fn parse_ipv4(s: &str) -> Option<Vec<u8>> {
    let b = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(4);
    let mut i = 0usize;
    let mut part = 0usize;
    while part < 4 {
        if i >= b.len() {
            return None;
        }
        let start = i;
        let mut val: u32 = 0;
        let mut digits = 0usize;
        while i < b.len() && b[i] >= b'0' && b[i] <= b'9' {
            if digits >= 3 {
                return None;
            }
            val = val * 10 + (b[i] - b'0') as u32;
            digits += 1;
            i += 1;
        }
        if digits == 0 || val > 255 {
            return None;
        }
        if i > start && i - start > 1 && b[start] == b'0' {
            return None;
        }
        out.push(val as u8);
        part += 1;
        if part < 4 {
            if i >= b.len() || b[i] != b'.' {
                return None;
            }
            i += 1;
        }
    }
    if i != b.len() {
        return None;
    }
    return Some(out);
}

fn hex_val(c: u8) -> Option<u16> {
    if c >= b'0' && c <= b'9' {
        return Some((c - b'0') as u16);
    }
    if c >= b'a' && c <= b'f' {
        return Some((c - b'a' + 10) as u16);
    }
    if c >= b'A' && c <= b'F' {
        return Some((c - b'A' + 10) as u16);
    }
    return None;
}

fn parse_ipv6(s: &str) -> Option<Vec<u8>> {
    let b = s.as_bytes();
    if b.len() == 0 {
        return None;
    }
    let mut groups: Vec<u16> = Vec::with_capacity(8);
    let mut i = 0usize;
    let mut double_pos = usize::MAX;
    if b.len() >= 2 && b[0] == b':' && b[1] == b':' {
        double_pos = 0;
        i = 2;
    } else if b[0] == b':' {
        return None;
    }
    while i < b.len() {
        let mut val: u16 = 0;
        let mut digits = 0usize;
        while i < b.len() && b[i] != b':' {
            let hv = match hex_val(b[i]) {
                Some(v) => v,
                None => return None,
            };
            val = (val << 4) | hv;
            digits += 1;
            i += 1;
        }
        if digits == 0 || digits > 4 {
            return None;
        }
        groups.push(val);
        if i == b.len() {
            break;
        }
        if i + 1 < b.len() && b[i + 1] == b':' {
            if double_pos != usize::MAX {
                return None;
            }
            double_pos = groups.len();
            i += 2;
            if i == b.len() {
                break;
            }
        } else {
            i += 1;
            if i == b.len() {
                return None;
            }
        }
    }
    if double_pos != usize::MAX {
        if groups.len() >= 8 {
            return None;
        }
        let zeros = 8 - groups.len();
        let mut full: Vec<u16> = Vec::with_capacity(8);
        let mut j = 0usize;
        while j < double_pos {
            full.push(groups[j]);
            j += 1;
        }
        let mut z = 0usize;
        while z < zeros {
            full.push(0);
            z += 1;
        }
        while j < groups.len() {
            full.push(groups[j]);
            j += 1;
        }
        groups = full;
    } else if groups.len() != 8 {
        return None;
    }
    let mut out: Vec<u8> = Vec::with_capacity(16);
    let mut k = 0usize;
    while k < 8 {
        out.push((groups[k] >> 8) as u8);
        out.push((groups[k] & 0xff) as u8);
        k += 1;
    }
    return Some(out);
}

fn parse_ip_address(s: &str) -> Option<Vec<u8>> {
    if s.contains(':') {
        return parse_ipv6(s);
    }
    return parse_ipv4(s);
}

fn match_hostname(pattern: &str, host: &str) -> bool {
    let p = trim_suffix_dot(pattern);
    let h = host.as_bytes();
    if p.len() == 0 || h.len() == 0 {
        return false;
    }
    let pb = p.as_bytes();
    if !(pb.len() >= 2 && pb[0] == b'*' && pb[1] == b'.') {
        return name_constraints::ascii_eq_fold(p, host);
    }
    let base = &p[2..];
    let mut dot: i32 = -1;
    let mut i = 0usize;
    while i < h.len() {
        if h[i] == b'.' {
            dot = i as i32;
            break;
        }
        i += 1;
    }
    if dot < 1 {
        return false;
    }
    let rest = &host[(dot as usize) + 1..];
    if rest.len() == 0 {
        return false;
    }
    let bb = base.as_bytes();
    let mut j = 0usize;
    while j < bb.len() {
        if bb[j] == b'*' {
            return false;
        }
        j += 1;
    }
    return name_constraints::ascii_eq_fold(base, rest);
}

/// verify_hostname checks `host` against the certificate's subject alternative names per RFC 6125 (no CommonName fallback).
pub fn verify_hostname(cert: &Certificate, host: &str) -> Error {
    let hostname = trim_suffix_dot(host);
    let ip_opt = parse_ip_address(hostname);
    match ip_opt {
        Some(addr) => {
            if cert.ip_addresses.is_empty() {
                return Error::No_SAN;
            }
            let mut i = 0usize;
            while i < cert.ip_addresses.len() {
                if cert.ip_addresses[i].as_slice() == addr.as_slice() {
                    return Error::None;
                }
                i += 1;
            }
            return Error::Hostname_Mismatch;
        }
        None => {}
    }
    if cert.dns_names.is_empty() {
        return Error::No_SAN;
    }
    let mut i = 0usize;
    while i < cert.dns_names.len() {
        if match_hostname(&cert.dns_names[i], hostname) {
            return Error::None;
        }
        i += 1;
    }
    return Error::Hostname_Mismatch;
}

fn hash_for_ecdsa(s: Signature_Algorithm) -> hash::Algorithm {
    match s {
        Signature_Algorithm::ECDSA_SHA384 => return hash::Algorithm::SHA384,
        Signature_Algorithm::ECDSA_SHA512 => return hash::Algorithm::SHA512,
        Signature_Algorithm::Unknown => return hash::Algorithm::SHA256,
        Signature_Algorithm::RSA_SHA1 => return hash::Algorithm::SHA256,
        Signature_Algorithm::RSA_SHA256 => return hash::Algorithm::SHA256,
        Signature_Algorithm::RSA_SHA384 => return hash::Algorithm::SHA256,
        Signature_Algorithm::RSA_SHA512 => return hash::Algorithm::SHA256,
        Signature_Algorithm::RSA_PSS => return hash::Algorithm::SHA256,
        Signature_Algorithm::ECDSA_SHA256 => return hash::Algorithm::SHA256,
        Signature_Algorithm::Ed25519 => return hash::Algorithm::SHA256,
    }
}

fn hash_for_rsa(s: Signature_Algorithm) -> hash::Algorithm {
    match s {
        Signature_Algorithm::RSA_SHA384 => return hash::Algorithm::SHA384,
        Signature_Algorithm::RSA_SHA512 => return hash::Algorithm::SHA512,
        Signature_Algorithm::Unknown => return hash::Algorithm::SHA256,
        Signature_Algorithm::RSA_SHA1 => return hash::Algorithm::SHA256,
        Signature_Algorithm::RSA_SHA256 => return hash::Algorithm::SHA256,
        Signature_Algorithm::RSA_PSS => return hash::Algorithm::SHA256,
        Signature_Algorithm::ECDSA_SHA256 => return hash::Algorithm::SHA256,
        Signature_Algorithm::ECDSA_SHA384 => return hash::Algorithm::SHA256,
        Signature_Algorithm::ECDSA_SHA512 => return hash::Algorithm::SHA256,
        Signature_Algorithm::Ed25519 => return hash::Algorithm::SHA256,
    }
}

/// verify_signature checks `cert`'s signature against `issuer`'s public key.
pub fn verify_signature(cert: &Certificate, issuer: &Certificate) -> Error {
    match cert.signature_algorithm {
        Signature_Algorithm::RSA_SHA1 => return Error::Unsupported_Algorithm,
        Signature_Algorithm::RSA_SHA256
        | Signature_Algorithm::RSA_SHA384
        | Signature_Algorithm::RSA_SHA512 => {
            if issuer.public_key_algorithm != Public_Key_Algorithm::RSA {
                return Error::Unsupported_Algorithm;
            }
            let pub_opt = rsa::public_key_set_bytes(&issuer.rsa_n, &issuer.rsa_e);
            let pub_key;
            match pub_opt {
                Some(v) => pub_key = v,
                None => return Error::Signature_Invalid,
            }
            let h = hash_for_rsa(cert.signature_algorithm);
            if !rsa::verify_pkcs1(&pub_key, h, &cert.raw_tbs, &cert.signature, false) {
                return Error::Signature_Invalid;
            }
            return Error::None;
        }
        Signature_Algorithm::RSA_PSS => {
            if issuer.public_key_algorithm != Public_Key_Algorithm::RSA {
                return Error::Unsupported_Algorithm;
            }
            if cert.pss_hash == hash::Algorithm::Invalid
                || cert.pss_mgf_hash == hash::Algorithm::Invalid
            {
                return Error::Unsupported_Algorithm;
            }
            if cert.pss_hash == hash::Algorithm::Insecure_SHA1
                || cert.pss_mgf_hash == hash::Algorithm::Insecure_SHA1
            {
                return Error::Unsupported_Algorithm;
            }
            let pub_opt = rsa::public_key_set_bytes(&issuer.rsa_n, &issuer.rsa_e);
            let pub_key;
            match pub_opt {
                Some(v) => pub_key = v,
                None => return Error::Signature_Invalid,
            }
            if !rsa::verify_pss(
                &pub_key,
                cert.pss_hash,
                cert.pss_salt_len,
                &cert.raw_tbs,
                &cert.signature,
                false,
                Some(cert.pss_mgf_hash),
            ) {
                return Error::Signature_Invalid;
            }
            return Error::None;
        }
        Signature_Algorithm::ECDSA_SHA256
        | Signature_Algorithm::ECDSA_SHA384
        | Signature_Algorithm::ECDSA_SHA512 => {
            let curve;
            match issuer.public_key_algorithm {
                Public_Key_Algorithm::ECDSA_P256 => curve = ec::p256(),
                Public_Key_Algorithm::ECDSA_P384 => curve = ec::p384(),
                Public_Key_Algorithm::Unknown => return Error::Unsupported_Algorithm,
                Public_Key_Algorithm::RSA => return Error::Unsupported_Algorithm,
                Public_Key_Algorithm::ECDSA_P521 => return Error::Unsupported_Algorithm,
                Public_Key_Algorithm::Ed25519 => return Error::Unsupported_Algorithm,
            }
            let h = hash_for_ecdsa(cert.signature_algorithm);
            if !ec::ecdsa_verify_asn1(curve, &issuer.ec_point, h, &cert.raw_tbs, &cert.signature) {
                return Error::Signature_Invalid;
            }
            return Error::None;
        }
        Signature_Algorithm::Ed25519 => {
            if issuer.public_key_algorithm != Public_Key_Algorithm::Ed25519 {
                return Error::Unsupported_Algorithm;
            }
            if !ed25519::ed25519_verify(&issuer.ec_point, &cert.raw_tbs, &cert.signature) {
                return Error::Signature_Invalid;
            }
            return Error::None;
        }
        Signature_Algorithm::Unknown => return Error::Unsupported_Algorithm,
    }
}

/// Verify_Options parameterizes verify_chain.
#[derive(Clone, Copy, Debug)]
pub struct Verify_Options<'a> {
    /// roots are the trusted anchors (trusted input).
    pub roots: &'a [&'a Certificate],
    /// intermediates are untrusted intermediates available to bridge.
    pub intermediates: &'a [&'a Certificate],
    /// current_time is the reference time for validity checks.
    pub current_time: Time,
    /// dns_name, when non-empty, must match the leaf.
    pub dns_name: &'a str,
    /// required_eku, when set, must be permitted by leaf and intermediates.
    pub required_eku: Option<EKU_Bit>,
}

impl<'a> Default for Verify_Options<'a> {
    fn default() -> Self {
        return Verify_Options {
            roots: &[],
            intermediates: &[],
            current_time: Time::default(),
            dns_name: "",
            required_eku: None,
        };
    }
}

const MAX_CHAIN_DEPTH: usize = 10;
const MAX_SIG_CHECKS: i32 = 100;

fn check_validity(cert: &Certificate, now: Time) -> Error {
    if time::diff(now, cert.not_before) > 0 {
        return Error::Not_Yet_Valid;
    }
    if time::diff(cert.not_after, now) > 0 {
        return Error::Expired;
    }
    return Error::None;
}

fn is_issuer_of(issuer: &Certificate, cert: &Certificate) -> bool {
    return issuer.raw_subject == cert.raw_issuer;
}

fn non_self_issued_below(acc: &[&Certificate]) -> i32 {
    let mut n: i32 = 0;
    let mut i = 1usize;
    while i < acc.len() {
        let c = acc[i];
        if c.raw_subject != c.raw_issuer {
            n += 1;
        }
        i += 1;
    }
    return n;
}

fn issuer_usable(issuer: &Certificate, now: Time, below: i32) -> bool {
    if issuer.unhandled_critical {
        return false;
    }
    if !issuer.basic_constraints_valid || !issuer.is_ca {
        return false;
    }
    if issuer.has_key_usage && !key_usage_contains(issuer.key_usage, Key_Usage_Bit::Key_Cert_Sign) {
        return false;
    }
    if issuer.max_path_len >= 0 && below > issuer.max_path_len {
        return false;
    }
    if check_validity(issuer, now) != Error::None {
        return false;
    }
    return true;
}

fn anchor_usable(anchor: &Certificate, now: Time) -> bool {
    if anchor.unhandled_critical {
        return false;
    }
    if check_validity(anchor, now) != Error::None {
        return false;
    }
    return true;
}

fn permits_eku(cert: &Certificate, ask: EKU_Bit) -> bool {
    if !cert.has_ext_key_usage {
        return true;
    }
    if ext_key_usage_contains(cert.ext_key_usage, EKU_Bit::Any) {
        return true;
    }
    return ext_key_usage_contains(cert.ext_key_usage, ask);
}

fn contains_cert(acc: &[&Certificate], target: &Certificate) -> bool {
    let mut i = 0usize;
    while i < acc.len() {
        if std::ptr::eq(acc[i], target) {
            return true;
        }
        i += 1;
    }
    return false;
}

fn build_to_anchor<'a>(
    cert: &'a Certificate,
    opts: &Verify_Options<'a>,
    acc: &mut Vec<&'a Certificate>,
    depth: usize,
    saw_unsupported: &mut bool,
    saw_eku_reject: &mut bool,
    budget: &mut i32,
) -> bool {
    if depth >= MAX_CHAIN_DEPTH {
        return false;
    }
    match opts.required_eku {
        Some(ask) => {
            if !permits_eku(cert, ask) {
                *saw_eku_reject = true;
                return false;
            }
        }
        None => {}
    }
    let below = non_self_issued_below(&acc[..]);
    let mut ri = 0usize;
    while ri < opts.roots.len() {
        let root = opts.roots[ri];
        ri += 1;
        if !is_issuer_of(root, cert) || !anchor_usable(root, opts.current_time) {
            continue;
        }
        if *budget <= 0 {
            return false;
        }
        *budget -= 1;
        let verr = verify_signature(cert, root);
        if verr == Error::None {
            acc.push(root);
            if name_constraints::check_name_constraints(&acc[..]) {
                return true;
            }
            acc.pop();
        } else if verr == Error::Unsupported_Algorithm {
            *saw_unsupported = true;
        }
    }
    let mut ii = 0usize;
    while ii < opts.intermediates.len() {
        let inter = opts.intermediates[ii];
        ii += 1;
        if std::ptr::eq(inter, cert) || contains_cert(&acc[..], inter) {
            continue;
        }
        if !is_issuer_of(inter, cert) || !issuer_usable(inter, opts.current_time, below) {
            continue;
        }
        if *budget <= 0 {
            return false;
        }
        *budget -= 1;
        let verr = verify_signature(cert, inter);
        if verr == Error::None {
            acc.push(inter);
            if build_to_anchor(
                inter,
                opts,
                acc,
                depth + 1,
                saw_unsupported,
                saw_eku_reject,
                budget,
            ) {
                return true;
            }
            acc.pop();
        } else if verr == Error::Unsupported_Algorithm {
            *saw_unsupported = true;
        }
    }
    return false;
}

/// verify_chain builds and validates a certificate path from `leaf` to one of `opts.roots`, returning the verified chain leaf-first on success.
pub fn verify_chain<'a>(
    leaf: &'a Certificate,
    opts: Verify_Options<'a>,
) -> Result<Vec<&'a Certificate>, Error> {
    if leaf.unhandled_critical {
        return Err(Error::Unhandled_Critical_Extension);
    }
    let verr = check_validity(leaf, opts.current_time);
    if verr != Error::None {
        return Err(verr);
    }
    if opts.dns_name.len() > 0 {
        let herr = verify_hostname(leaf, opts.dns_name);
        if herr != Error::None {
            return Err(herr);
        }
    }
    let mut acc: Vec<&'a Certificate> = Vec::with_capacity(MAX_CHAIN_DEPTH + 1);
    acc.push(leaf);
    let mut saw_unsupported = false;
    let mut saw_eku_reject = false;
    let mut budget = MAX_SIG_CHECKS;
    if build_to_anchor(
        leaf,
        &opts,
        &mut acc,
        0,
        &mut saw_unsupported,
        &mut saw_eku_reject,
        &mut budget,
    ) {
        return Ok(acc);
    }
    if saw_unsupported {
        return Err(Error::Unsupported_Algorithm);
    }
    if saw_eku_reject {
        return Err(Error::Incompatible_Usage);
    }
    return Err(Error::Unknown_Authority);
}
