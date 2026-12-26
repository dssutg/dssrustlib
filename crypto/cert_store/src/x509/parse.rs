//!

use crate::x509::asn1;
use crate::x509::hash;
use crate::x509::x509_types::*;

fn read_algorithm_identifier<'a>(
    r: &mut asn1::Cursor<'a>,
) -> Result<(&'a [u8], &'a [u8]), asn1::Error> {
    let mut alg = match asn1::read_sequence(r) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    let oid = match asn1::read_oid(&mut alg) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    let mut params: &'a [u8] = &[];
    if !asn1::is_empty(&alg) {
        let params_start = alg.pos;
        let e = asn1::skip(&mut alg);
        if e != asn1::Error::None {
            return Err(e);
        }
        params = &alg.data[params_start..alg.pos];
    }
    let de = asn1::done(&alg);
    if de != asn1::Error::None {
        return Err(de);
    }
    return Ok((oid, params));
}

fn signature_algorithm(oid: &[u8]) -> Signature_Algorithm {
    if oid == OID_SIG_RSA_SHA256 {
        return Signature_Algorithm::RSA_SHA256;
    }
    if oid == OID_SIG_ECDSA_SHA256 {
        return Signature_Algorithm::ECDSA_SHA256;
    }
    if oid == OID_SIG_RSA_SHA384 {
        return Signature_Algorithm::RSA_SHA384;
    }
    if oid == OID_SIG_RSA_SHA512 {
        return Signature_Algorithm::RSA_SHA512;
    }
    if oid == OID_SIG_ECDSA_SHA384 {
        return Signature_Algorithm::ECDSA_SHA384;
    }
    if oid == OID_SIG_ECDSA_SHA512 {
        return Signature_Algorithm::ECDSA_SHA512;
    }
    if oid == OID_ED25519 {
        return Signature_Algorithm::Ed25519;
    }
    if oid == OID_SIG_RSA_PSS {
        return Signature_Algorithm::RSA_PSS;
    }
    if oid == OID_SIG_RSA_SHA1 {
        return Signature_Algorithm::RSA_SHA1;
    }
    return Signature_Algorithm::Unknown;
}

fn hash_from_oid(oid: &[u8]) -> (hash::Algorithm, bool) {
    if oid == OID_HASH_SHA256 {
        return (hash::Algorithm::SHA256, true);
    }
    if oid == OID_HASH_SHA384 {
        return (hash::Algorithm::SHA384, true);
    }
    if oid == OID_HASH_SHA512 {
        return (hash::Algorithm::SHA512, true);
    }
    if oid == OID_HASH_SHA1 {
        return (hash::Algorithm::Insecure_SHA1, true);
    }
    return (hash::Algorithm::Invalid, false);
}

fn parse_pss_params(cert: &mut Certificate, params: &[u8]) -> Error {
    cert.pss_hash = hash::Algorithm::Insecure_SHA1;
    cert.pss_mgf_hash = hash::Algorithm::Insecure_SHA1;
    cert.pss_salt_len = 20;
    if params.is_empty() {
        return Error::None;
    }
    let mut cur = asn1::Cursor {
        data: params,
        pos: 0,
    };
    let mut seq = match asn1::read_sequence(&mut cur) {
        Ok(v) => v,
        Err(_) => return Error::Malformed,
    };
    if asn1::done(&cur) != asn1::Error::None {
        return Error::Malformed;
    }
    let exp0 = match asn1::read_explicit(&mut seq, 0) {
        Ok(v) => v,
        Err(_) => return Error::Malformed,
    };
    if exp0.1 {
        let mut inner = exp0.0;
        let pair = match read_algorithm_identifier(&mut inner) {
            Ok(v) => v,
            Err(_) => return Error::Malformed,
        };
        if asn1::done(&inner) != asn1::Error::None {
            return Error::Malformed;
        }
        let hpair = hash_from_oid(pair.0);
        cert.pss_hash = hpair.0;
    }
    let exp1 = match asn1::read_explicit(&mut seq, 1) {
        Ok(v) => v,
        Err(_) => return Error::Malformed,
    };
    if exp1.1 {
        let mut inner = exp1.0;
        let pair = match read_algorithm_identifier(&mut inner) {
            Ok(v) => v,
            Err(_) => return Error::Malformed,
        };
        if asn1::done(&inner) != asn1::Error::None {
            return Error::Malformed;
        }
        if pair.0 != OID_MGF1 {
            cert.pss_mgf_hash = hash::Algorithm::Invalid;
        } else {
            let mut mp = asn1::Cursor {
                data: pair.1,
                pos: 0,
            };
            let hpair = match read_algorithm_identifier(&mut mp) {
                Ok(v) => v,
                Err(_) => return Error::Malformed,
            };
            if asn1::done(&mp) != asn1::Error::None {
                return Error::Malformed;
            }
            let hp = hash_from_oid(hpair.0);
            cert.pss_mgf_hash = hp.0;
        }
    }
    let exp2 = match asn1::read_explicit(&mut seq, 2) {
        Ok(v) => v,
        Err(_) => return Error::Malformed,
    };
    if exp2.1 {
        let mut inner = exp2.0;
        let sl = match asn1::read_i64(&mut inner) {
            Ok(v) => v,
            Err(_) => return Error::Malformed,
        };
        if asn1::done(&inner) != asn1::Error::None || sl < 0 {
            return Error::Malformed;
        }
        cert.pss_salt_len = sl as usize;
    }
    let exp3 = match asn1::read_explicit(&mut seq, 3) {
        Ok(v) => v,
        Err(_) => return Error::Malformed,
    };
    if exp3.1 {
        let mut inner = exp3.0;
        let tf = match asn1::read_i64(&mut inner) {
            Ok(v) => v,
            Err(_) => return Error::Malformed,
        };
        if asn1::done(&inner) != asn1::Error::None || tf != 1 {
            return Error::Malformed;
        }
    }
    if asn1::done(&seq) != asn1::Error::None {
        return Error::Malformed;
    }
    return Error::None;
}

fn parse_spki(cert: &mut Certificate, spki: &mut asn1::Cursor<'_>) -> Error {
    let pair = match read_algorithm_identifier(spki) {
        Ok(v) => v,
        Err(_) => return Error::Malformed,
    };
    let key_oid = pair.0;
    let key_params = pair.1;
    let key_bits = match asn1::read_bit_string_octets(spki) {
        Ok(v) => v,
        Err(_) => return Error::Malformed,
    };
    if asn1::done(spki) != asn1::Error::None {
        return Error::Malformed;
    }
    if key_oid == OID_KEY_RSA {
        cert.public_key_algorithm = Public_Key_Algorithm::RSA;
        let mut kr = asn1::Cursor {
            data: key_bits,
            pos: 0,
        };
        let mut rsa = match asn1::read_sequence(&mut kr) {
            Ok(v) => v,
            Err(_) => return Error::Malformed,
        };
        if asn1::done(&kr) != asn1::Error::None {
            return Error::Malformed;
        }
        let n = match asn1::read_unsigned_integer_bytes(&mut rsa) {
            Ok(v) => v,
            Err(_) => return Error::Malformed,
        };
        let e = match asn1::read_unsigned_integer_bytes(&mut rsa) {
            Ok(v) => v,
            Err(_) => return Error::Malformed,
        };
        if asn1::done(&rsa) != asn1::Error::None {
            return Error::Malformed;
        }
        cert.rsa_n = n.to_vec();
        cert.rsa_e = e.to_vec();
        return Error::None;
    }
    if key_oid == OID_KEY_EC {
        let mut pr = asn1::Cursor {
            data: key_params,
            pos: 0,
        };
        let curve_oid = match asn1::read_oid(&mut pr) {
            Ok(v) => v,
            Err(_) => return Error::Malformed,
        };
        if asn1::done(&pr) != asn1::Error::None {
            return Error::Malformed;
        }
        if curve_oid == OID_CURVE_P256 {
            cert.public_key_algorithm = Public_Key_Algorithm::ECDSA_P256;
        } else if curve_oid == OID_CURVE_P384 {
            cert.public_key_algorithm = Public_Key_Algorithm::ECDSA_P384;
        } else if curve_oid == OID_CURVE_P521 {
            cert.public_key_algorithm = Public_Key_Algorithm::ECDSA_P521;
        } else {
            cert.public_key_algorithm = Public_Key_Algorithm::Unknown;
        }
        cert.ec_point = key_bits.to_vec();
        return Error::None;
    }
    if key_oid == OID_ED25519 {
        cert.public_key_algorithm = Public_Key_Algorithm::Ed25519;
        if key_bits.len() != 32 {
            return Error::Malformed;
        }
        cert.ec_point = key_bits.to_vec();
        return Error::None;
    }
    cert.public_key_algorithm = Public_Key_Algorithm::Unknown;
    return Error::None;
}

fn parse_san(cert: &mut Certificate, vr: &mut asn1::Cursor<'_>) -> Error {
    let mut names = match asn1::read_sequence(vr) {
        Ok(v) => v,
        Err(_) => return Error::Invalid_Extension,
    };
    if asn1::done(vr) != asn1::Error::None {
        return Error::Invalid_Extension;
    }
    let mut dns_count = 0usize;
    let mut ip_count = 0usize;
    {
        let mut tmp = names;
        while !asn1::is_empty(&tmp) {
            let pair = match asn1::read_any(&mut tmp) {
                Ok(v) => v,
                Err(_) => return Error::Invalid_Extension,
            };
            if pair.0.class != asn1::Class::Context_Specific {
                return Error::Invalid_Extension;
            }
            if pair.0.number == 2 {
                dns_count += 1;
            } else if pair.0.number == 7 {
                if pair.1.len() != 4 && pair.1.len() != 16 {
                    return Error::Invalid_Extension;
                }
                ip_count += 1;
            }
        }
    }
    cert.dns_names = Vec::with_capacity(dns_count);
    cert.ip_addresses = Vec::with_capacity(ip_count);
    while !asn1::is_empty(&names) {
        let pair = match asn1::read_any(&mut names) {
            Ok(v) => v,
            Err(_) => return Error::Invalid_Extension,
        };
        if pair.0.number == 2 {
            let s = match std::str::from_utf8(pair.1) {
                Ok(v) => v,
                Err(_) => return Error::Invalid_Extension,
            };
            cert.dns_names.push(s.to_string());
        } else if pair.0.number == 7 {
            cert.ip_addresses.push(pair.1.to_vec());
        }
    }
    return Error::None;
}

fn parse_known_extension(
    cert: &mut Certificate,
    oid: &[u8],
    critical: bool,
    value: &[u8],
) -> Error {
    let mut vr = asn1::Cursor {
        data: value,
        pos: 0,
    };
    if oid == OID_EXT_BASIC_CONSTRAINTS {
        let mut bc = match asn1::read_sequence(&mut vr) {
            Ok(v) => v,
            Err(_) => return Error::Invalid_Extension,
        };
        if asn1::done(&vr) != asn1::Error::None {
            return Error::Invalid_Extension;
        }
        if !asn1::is_empty(&bc) {
            let tag = match asn1::peek_tag(&bc) {
                Ok(v) => v,
                Err(_) => return Error::Invalid_Extension,
            };
            if tag == asn1::universal(asn1::Tag_Number::Boolean, false) {
                let ca = match asn1::read_boolean(&mut bc) {
                    Ok(v) => v,
                    Err(_) => return Error::Invalid_Extension,
                };
                cert.is_ca = ca;
            }
        }
        if !asn1::is_empty(&bc) {
            let depth = match asn1::read_i64(&mut bc) {
                Ok(v) => v,
                Err(_) => return Error::Invalid_Extension,
            };
            if depth < 0 {
                return Error::Invalid_Extension;
            }
            cert.max_path_len = depth as i32;
        }
        if asn1::done(&bc) != asn1::Error::None {
            return Error::Invalid_Extension;
        }
        cert.basic_constraints_valid = true;
        return Error::None;
    }
    if oid == OID_EXT_KEY_USAGE {
        let pair = match asn1::read_bit_string(&mut vr) {
            Ok(v) => v,
            Err(_) => return Error::Invalid_Extension,
        };
        if asn1::done(&vr) != asn1::Error::None {
            return Error::Invalid_Extension;
        }
        let bits = pair.0;
        let unused = pair.1;
        let total = (bits.len() * 8) as i32 - unused as i32;
        let mut usage: Key_Usage = 0;
        let bit_list = [
            Key_Usage_Bit::Digital_Signature,
            Key_Usage_Bit::Content_Commitment,
            Key_Usage_Bit::Key_Encipherment,
            Key_Usage_Bit::Data_Encipherment,
            Key_Usage_Bit::Key_Agreement,
            Key_Usage_Bit::Key_Cert_Sign,
            Key_Usage_Bit::CRL_Sign,
            Key_Usage_Bit::Encipher_Only,
            Key_Usage_Bit::Decipher_Only,
        ];
        let mut i = 0usize;
        while i < bit_list.len() {
            let idx = i as i32;
            if idx < total && (bits[i / 8] & (0x80 >> (i % 8))) != 0 {
                usage |= 1u16 << i;
            }
            i += 1;
        }
        cert.key_usage = usage;
        cert.has_key_usage = true;
        return Error::None;
    }
    if oid == OID_EXT_EXT_KEY_USAGE {
        let mut seq = match asn1::read_sequence(&mut vr) {
            Ok(v) => v,
            Err(_) => return Error::Invalid_Extension,
        };
        if asn1::done(&vr) != asn1::Error::None {
            return Error::Invalid_Extension;
        }
        while !asn1::is_empty(&seq) {
            let purpose = match asn1::read_oid(&mut seq) {
                Ok(v) => v,
                Err(_) => return Error::Invalid_Extension,
            };
            if purpose == OID_EKU_SERVER_AUTH {
                cert.ext_key_usage |= 1u8 << 0;
            } else if purpose == OID_EKU_CLIENT_AUTH {
                cert.ext_key_usage |= 1u8 << 1;
            } else if purpose == OID_EKU_CODE_SIGNING {
                cert.ext_key_usage |= 1u8 << 2;
            } else if purpose == OID_EKU_EMAIL_PROTECTION {
                cert.ext_key_usage |= 1u8 << 3;
            } else if purpose == OID_EKU_TIME_STAMPING {
                cert.ext_key_usage |= 1u8 << 4;
            } else if purpose == OID_EKU_OCSP_SIGNING {
                cert.ext_key_usage |= 1u8 << 5;
            } else if purpose == OID_EKU_ANY {
                cert.ext_key_usage |= 1u8 << 6;
            } else {
                cert.eku_has_unknown = true;
            }
        }
        cert.has_ext_key_usage = true;
        return Error::None;
    }
    if oid == OID_EXT_SAN {
        return parse_san(cert, &mut vr);
    }
    if oid == OID_EXT_SUBJECT_KEY_ID {
        let ski = match asn1::read_octet_string(&mut vr) {
            Ok(v) => v,
            Err(_) => return Error::Invalid_Extension,
        };
        if asn1::done(&vr) != asn1::Error::None {
            return Error::Invalid_Extension;
        }
        cert.subject_key_id = ski.to_vec();
        return Error::None;
    }
    if oid == OID_EXT_AUTHORITY_KEY_ID {
        let mut aki = match asn1::read_sequence(&mut vr) {
            Ok(v) => v,
            Err(_) => return Error::Invalid_Extension,
        };
        if asn1::done(&vr) != asn1::Error::None {
            return Error::Invalid_Extension;
        }
        if !asn1::is_empty(&aki) {
            let tag = match asn1::peek_tag(&aki) {
                Ok(v) => v,
                Err(_) => return Error::Invalid_Extension,
            };
            if tag == asn1::context_specific(0, false) {
                let kid = match asn1::expect(&mut aki, tag) {
                    Ok(v) => v,
                    Err(_) => return Error::Invalid_Extension,
                };
                cert.authority_key_id = kid.to_vec();
            }
        }
        return Error::None;
    }
    if oid == OID_EXT_NAME_CONSTRAINTS {
        return Error::None;
    }
    if critical {
        cert.unhandled_critical = true;
    }
    return Error::None;
}

fn parse_extensions(cert: &mut Certificate, er: &mut asn1::Cursor<'_>) -> Error {
    let mut exts = match asn1::read_sequence(er) {
        Ok(v) => v,
        Err(_) => return Error::Malformed,
    };
    if asn1::done(er) != asn1::Error::None {
        return Error::Malformed;
    }
    let mut count = 0usize;
    {
        let mut tmp = exts;
        while !asn1::is_empty(&tmp) {
            if asn1::skip(&mut tmp) != asn1::Error::None {
                return Error::Malformed;
            }
            count += 1;
        }
    }
    cert.extensions = Vec::with_capacity(count);
    let mut i = 0usize;
    while i < count {
        let mut ext = match asn1::read_sequence(&mut exts) {
            Ok(v) => v,
            Err(_) => return Error::Malformed,
        };
        let oid = match asn1::read_oid(&mut ext) {
            Ok(v) => v,
            Err(_) => return Error::Malformed,
        };
        let mut critical = false;
        let tag = match asn1::peek_tag(&ext) {
            Ok(v) => v,
            Err(_) => return Error::Malformed,
        };
        if tag == asn1::universal(asn1::Tag_Number::Boolean, false) {
            let c = match asn1::read_boolean(&mut ext) {
                Ok(v) => v,
                Err(_) => return Error::Malformed,
            };
            critical = c;
        }
        let value = match asn1::read_octet_string(&mut ext) {
            Ok(v) => v,
            Err(_) => return Error::Malformed,
        };
        if asn1::done(&ext) != asn1::Error::None {
            return Error::Malformed;
        }
        let mut j = 0usize;
        while j < cert.extensions.len() {
            if cert.extensions[j].oid.as_slice() == oid {
                return Error::Duplicate_Extension;
            }
            j += 1;
        }
        cert.extensions.push(Extension {
            oid: oid.to_vec(),
            critical,
            value: value.to_vec(),
        });
        let herr = parse_known_extension(cert, oid, critical, value);
        if herr != Error::None {
            return herr;
        }
        i += 1;
    }
    return Error::None;
}

/// parse decodes one DER certificate. Trailing bytes after the certificate are an error.
pub fn parse(der: &[u8]) -> Result<Certificate, Error> {
    let mut cert = Certificate {
        max_path_len: -1,
        ..Default::default()
    };
    let mut r = asn1::Cursor { data: der, pos: 0 };
    let mut outer = match asn1::read_sequence(&mut r) {
        Ok(v) => v,
        Err(_) => return Err(Error::Malformed),
    };
    if asn1::done(&r) != asn1::Error::None {
        return Err(Error::Malformed);
    }
    cert.raw = der[..r.pos].to_vec();

    let tbs_start = outer.pos;
    let mut tbs = match asn1::read_sequence(&mut outer) {
        Ok(v) => v,
        Err(_) => return Err(Error::Malformed),
    };
    cert.raw_tbs = outer.data[tbs_start..outer.pos].to_vec();

    let sig_pair = match read_algorithm_identifier(&mut outer) {
        Ok(v) => v,
        Err(_) => return Err(Error::Malformed),
    };
    let sig_oid = sig_pair.0;
    let sig_params = sig_pair.1;
    cert.signature_oid = sig_oid.to_vec();
    cert.signature_algorithm = signature_algorithm(sig_oid);
    if cert.signature_algorithm == Signature_Algorithm::RSA_PSS {
        let perr = parse_pss_params(&mut cert, sig_params);
        if perr != Error::None {
            return Err(perr);
        }
    }
    let sig_bits = match asn1::read_bit_string_octets(&mut outer) {
        Ok(v) => v,
        Err(_) => return Err(Error::Malformed),
    };
    if asn1::done(&outer) != asn1::Error::None {
        return Err(Error::Malformed);
    }
    cert.signature = sig_bits.to_vec();

    // TBSCertificate.
    cert.version = 1;
    let ver_exp = match asn1::read_explicit(&mut tbs, 0) {
        Ok(v) => v,
        Err(_) => return Err(Error::Malformed),
    };
    if ver_exp.1 {
        let mut vr = ver_exp.0;
        let v = match asn1::read_i64(&mut vr) {
            Ok(x) => x,
            Err(_) => return Err(Error::Malformed),
        };
        if asn1::done(&vr) != asn1::Error::None {
            return Err(Error::Malformed);
        }
        if v < 0 || v > 2 {
            return Err(Error::Unsupported_Version);
        }
        cert.version = (v + 1) as i32;
    }

    let serial = match asn1::read_integer_bytes(&mut tbs) {
        Ok(v) => v,
        Err(_) => return Err(Error::Malformed),
    };
    cert.serial = serial.to_vec();

    let tbs_sig = match read_algorithm_identifier(&mut tbs) {
        Ok(v) => v,
        Err(_) => return Err(Error::Malformed),
    };
    if tbs_sig.0 != sig_oid {
        return Err(Error::Malformed);
    }
    if cert.signature_algorithm == Signature_Algorithm::RSA_PSS && tbs_sig.1 != sig_params {
        return Err(Error::Malformed);
    }

    let issuer_start = tbs.pos;
    match asn1::read_sequence(&mut tbs) {
        Ok(_) => {}
        Err(_) => return Err(Error::Malformed),
    }
    cert.raw_issuer = tbs.data[issuer_start..tbs.pos].to_vec();

    let mut validity = match asn1::read_sequence(&mut tbs) {
        Ok(v) => v,
        Err(_) => return Err(Error::Invalid_Validity),
    };
    let nb = match asn1::read_time(&mut validity) {
        Ok(v) => v,
        Err(_) => return Err(Error::Invalid_Validity),
    };
    let na = match asn1::read_time(&mut validity) {
        Ok(v) => v,
        Err(_) => return Err(Error::Invalid_Validity),
    };
    if asn1::done(&validity) != asn1::Error::None {
        return Err(Error::Invalid_Validity);
    }
    cert.not_before = nb;
    cert.not_after = na;

    let subject_start = tbs.pos;
    match asn1::read_sequence(&mut tbs) {
        Ok(_) => {}
        Err(_) => return Err(Error::Malformed),
    }
    cert.raw_subject = tbs.data[subject_start..tbs.pos].to_vec();

    let spki_start = tbs.pos;
    let mut spki = match asn1::read_sequence(&mut tbs) {
        Ok(v) => v,
        Err(_) => return Err(Error::Malformed),
    };
    cert.raw_spki = tbs.data[spki_start..tbs.pos].to_vec();
    let kerr = parse_spki(&mut cert, &mut spki);
    if kerr != Error::None {
        return Err(kerr);
    }

    // issuerUniqueID / subjectUniqueID are obsolete; skip if present.
    let mut number = 1u32;
    while number <= 2 {
        if asn1::is_empty(&tbs) {
            break;
        }
        let tag = match asn1::peek_tag(&tbs) {
            Ok(v) => v,
            Err(_) => return Err(Error::Malformed),
        };
        if tag.class == asn1::Class::Context_Specific && tag.number == number {
            if asn1::skip(&mut tbs) != asn1::Error::None {
                return Err(Error::Malformed);
            }
        }
        number += 1;
    }

    let ext_exp = match asn1::read_explicit(&mut tbs, 3) {
        Ok(v) => v,
        Err(_) => return Err(Error::Malformed),
    };
    if asn1::done(&tbs) != asn1::Error::None {
        return Err(Error::Malformed);
    }
    if ext_exp.1 {
        if cert.version != 3 {
            return Err(Error::Malformed);
        }
        let mut er = ext_exp.0;
        let xe = parse_extensions(&mut cert, &mut er);
        if xe != Error::None {
            destroy(&mut cert);
            return Err(xe);
        }
    }
    return Ok(cert);
}
