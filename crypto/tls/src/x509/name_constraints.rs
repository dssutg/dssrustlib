//! Name-constraint processing (RFC 5280 4.2.1.10), scoped to dNSName and iPAddress forms; other forms fail closed.

use crate::x509::asn1;
use crate::x509::x509_types::{Certificate, OID_EXT_NAME_CONSTRAINTS};

const GN_RFC822: u32 = 1;
const GN_DNS: u32 = 2;
const GN_DIR: u32 = 4;
const GN_URI: u32 = 6;
const GN_IP: u32 = 7;

pub(crate) fn ascii_lower(b: u8) -> u8 {
    if b >= b'A' && b <= b'Z' {
        return b + 0x20;
    }
    return b;
}

pub(crate) fn ascii_eq_fold(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut i = 0usize;
    while i < ab.len() {
        if ascii_lower(ab[i]) != ascii_lower(bb[i]) {
            return false;
        }
        i += 1;
    }
    return true;
}

pub(crate) fn ascii_suffix_fold(s: &str, suffix: &str) -> bool {
    let sb = s.as_bytes();
    let su = suffix.as_bytes();
    if su.len() > sb.len() {
        return false;
    }
    let off = sb.len() - su.len();
    let mut i = 0usize;
    while i < su.len() {
        if ascii_lower(sb[off + i]) != ascii_lower(su[i]) {
            return false;
        }
        i += 1;
    }
    return true;
}

fn find_name_constraints(cert: &Certificate) -> Option<&[u8]> {
    let mut i = 0usize;
    while i < cert.extensions.len() {
        if cert.extensions[i].oid.as_slice() == OID_EXT_NAME_CONSTRAINTS {
            return Some(cert.extensions[i].value.as_slice());
        }
        i += 1;
    }
    return None;
}

fn nc_section(nc: &[u8], excluded: bool) -> (Option<&[u8]>, bool) {
    let want: u32 = if excluded { 1 } else { 0 };
    let mut cur = asn1::Cursor { data: nc, pos: 0 };
    let mut seq = match asn1::read_sequence(&mut cur) {
        Ok(v) => v,
        Err(_) => return (None, false),
    };
    while !asn1::is_empty(&seq) {
        let pair = match asn1::read_any(&mut seq) {
            Ok(v) => v,
            Err(_) => return (None, false),
        };
        if pair.0.class == asn1::Class::Context_Specific && pair.0.number == want {
            return (Some(pair.1), true);
        }
    }
    return (None, false);
}

fn nc_section_wellformed(content: &[u8]) -> bool {
    let mut cur = asn1::Cursor {
        data: content,
        pos: 0,
    };
    let mut count = 0usize;
    while !asn1::is_empty(&cur) {
        let mut gs = match asn1::read_sequence(&mut cur) {
            Ok(v) => v,
            Err(_) => return false,
        };
        count += 1;
        let pair = match asn1::read_any(&mut gs) {
            Ok(v) => v,
            Err(_) => return false,
        };
        if pair.0.class != asn1::Class::Context_Specific {
            return false;
        }
        if pair.0.number != GN_DNS && pair.0.number != GN_IP {
            return false;
        }
        if asn1::done(&gs) != asn1::Error::None {
            return false;
        }
    }
    return count > 0;
}

fn nc_decidable(nc: &[u8]) -> bool {
    let mut cur = asn1::Cursor { data: nc, pos: 0 };
    let mut seq = match asn1::read_sequence(&mut cur) {
        Ok(v) => v,
        Err(_) => return false,
    };
    if asn1::done(&cur) != asn1::Error::None {
        return false;
    }
    let mut sections = 0usize;
    while !asn1::is_empty(&seq) {
        let pair = match asn1::read_any(&mut seq) {
            Ok(v) => v,
            Err(_) => return false,
        };
        if pair.0.class != asn1::Class::Context_Specific {
            return false;
        }
        if pair.0.number != 0 && pair.0.number != 1 {
            return false;
        }
        sections += 1;
        if !nc_section_wellformed(pair.1) {
            return false;
        }
    }
    return sections > 0;
}

fn nc_section_has(nc: &[u8], excluded: bool, form: u32) -> bool {
    let section = nc_section(nc, excluded);
    if !section.1 {
        return false;
    }
    let content;
    match section.0 {
        Some(v) => content = v,
        None => return false,
    }
    let mut cur = asn1::Cursor {
        data: content,
        pos: 0,
    };
    while !asn1::is_empty(&cur) {
        let mut gs = match asn1::read_sequence(&mut cur) {
            Ok(v) => v,
            Err(_) => return false,
        };
        let pair = match asn1::read_any(&mut gs) {
            Ok(v) => v,
            Err(_) => return false,
        };
        if pair.0.class == asn1::Class::Context_Specific && pair.0.number == form {
            return true;
        }
    }
    return false;
}

fn ascii_trim_prefix_dot(s: &str) -> &str {
    let b = s.as_bytes();
    if b.len() > 0 && b[0] == b'.' {
        return &s[1..];
    }
    return s;
}

fn dns_in_constraint(constraint: &str, name: &str) -> bool {
    let c = constraint.as_bytes();
    let n = name.as_bytes();
    if c.is_empty() {
        return true;
    }
    if c[0] == b'.' {
        return ascii_suffix_fold(name, constraint);
    }
    if ascii_eq_fold(name, constraint) {
        return true;
    }
    if n.len() > c.len() + 1 && n[n.len() - c.len() - 1] == b'.' {
        return ascii_suffix_fold(name, constraint);
    }
    return false;
}

fn nc_dns_match(nc: &[u8], excluded: bool, name: &str) -> bool {
    let section = nc_section(nc, excluded);
    if !section.1 {
        return false;
    }
    let content;
    match section.0 {
        Some(v) => content = v,
        None => return false,
    }
    let mut cur = asn1::Cursor {
        data: content,
        pos: 0,
    };
    while !asn1::is_empty(&cur) {
        let mut gs = match asn1::read_sequence(&mut cur) {
            Ok(v) => v,
            Err(_) => return false,
        };
        let pair = match asn1::read_any(&mut gs) {
            Ok(v) => v,
            Err(_) => return false,
        };
        if pair.0.class == asn1::Class::Context_Specific && pair.0.number == GN_DNS {
            let c = match std::str::from_utf8(pair.1) {
                Ok(v) => v,
                Err(_) => continue,
            };
            let nb = name.as_bytes();
            if nb.len() >= 2 && nb[0] == b'*' && nb[1] == b'.' {
                let b = &name[2..];
                if excluded {
                    let trimmed = ascii_trim_prefix_dot(c);
                    if dns_in_constraint(c, b) || dns_in_constraint(b, trimmed) {
                        return true;
                    }
                } else {
                    let trimmed = ascii_trim_prefix_dot(c);
                    if dns_in_constraint(trimmed, b) {
                        return true;
                    }
                }
            } else if dns_in_constraint(c, name) {
                return true;
            }
        }
    }
    return false;
}

fn ip_in_subnet(ip: &[u8], addr: &[u8], mask: &[u8]) -> bool {
    let mut i = 0usize;
    while i < ip.len() {
        if (ip[i] & mask[i]) != (addr[i] & mask[i]) {
            return false;
        }
        i += 1;
    }
    return true;
}

fn nc_ip_match(nc: &[u8], excluded: bool, ip: &[u8]) -> bool {
    let section = nc_section(nc, excluded);
    if !section.1 {
        return false;
    }
    let content;
    match section.0 {
        Some(v) => content = v,
        None => return false,
    }
    let mut cur = asn1::Cursor {
        data: content,
        pos: 0,
    };
    while !asn1::is_empty(&cur) {
        let mut gs = match asn1::read_sequence(&mut cur) {
            Ok(v) => v,
            Err(_) => return false,
        };
        let pair = match asn1::read_any(&mut gs) {
            Ok(v) => v,
            Err(_) => return false,
        };
        if pair.0.class == asn1::Class::Context_Specific && pair.0.number == GN_IP {
            if pair.1.len() == 2 * ip.len() {
                let addr = &pair.1[..ip.len()];
                let mask = &pair.1[ip.len()..];
                if ip_in_subnet(ip, addr, mask) {
                    return true;
                }
            }
        }
    }
    return false;
}

fn names_permitted(nc: &[u8], sub: &Certificate) -> bool {
    let mut i = 0usize;
    while i < sub.dns_names.len() {
        let dns = &sub.dns_names[i];
        if nc_section_has(nc, false, GN_DNS) && !nc_dns_match(nc, false, dns) {
            return false;
        }
        if nc_dns_match(nc, true, dns) {
            return false;
        }
        i += 1;
    }
    i = 0;
    while i < sub.ip_addresses.len() {
        let ip = &sub.ip_addresses[i];
        if nc_section_has(nc, false, GN_IP) && !nc_ip_match(nc, false, ip) {
            return false;
        }
        if nc_ip_match(nc, true, ip) {
            return false;
        }
        i += 1;
    }
    return true;
}

pub(crate) fn check_name_constraints(chain: &[&Certificate]) -> bool {
    if chain.is_empty() {
        return true;
    }
    let leaf = chain[0];
    match find_name_constraints(leaf) {
        Some(_) => {
            if !leaf.is_ca {
                return false;
            }
        }
        None => {}
    }
    let mut ci = chain.len();
    while ci > 1 {
        ci -= 1;
        let ca = chain[ci];
        let nc_opt = find_name_constraints(ca);
        let nc;
        match nc_opt {
            Some(v) => nc = v,
            None => continue,
        }
        if !nc_decidable(nc) {
            return false;
        }
        let mut sub = ci;
        while sub > 0 {
            sub -= 1;
            let c = chain[sub];
            if sub != 0 && c.raw_subject == c.raw_issuer {
                continue;
            }
            if !names_permitted(nc, c) {
                return false;
            }
        }
    }
    let _ = [GN_RFC822, GN_DIR, GN_URI];
    return true;
}
