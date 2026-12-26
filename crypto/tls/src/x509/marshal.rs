//!

use crate::x509::asn1;
use crate::x509::name::*;
use crate::x509::time::Time;
use crate::x509::x509_types::*;

const DER_INT_ZERO: &[u8] = &[0x00];
const DER_INT_V3: &[u8] = &[0x02];

fn dn_oid(a: &DN_Attribute) -> &[u8] {
    match a.r#type {
        DN_Attribute_Type::Common_Name => return OID_AT_CN,
        DN_Attribute_Type::Country => return OID_AT_C,
        DN_Attribute_Type::Locality => return OID_AT_L,
        DN_Attribute_Type::State_Or_Province => return OID_AT_ST,
        DN_Attribute_Type::Organization => return OID_AT_O,
        DN_Attribute_Type::Organizational_Unit => return OID_AT_OU,
        DN_Attribute_Type::Serial_Number => return OID_AT_SERIAL,
        DN_Attribute_Type::Other => return &a.oid,
    }
}

fn dn_string_tag(t: DN_Attribute_Type) -> asn1::Tag {
    match t {
        DN_Attribute_Type::Country | DN_Attribute_Type::Serial_Number => {
            return asn1::universal(asn1::Tag_Number::Printable_String, false);
        }
        DN_Attribute_Type::Common_Name
        | DN_Attribute_Type::Locality
        | DN_Attribute_Type::State_Or_Province
        | DN_Attribute_Type::Organization
        | DN_Attribute_Type::Organizational_Unit
        | DN_Attribute_Type::Other => {
            return asn1::universal(asn1::Tag_Number::UTF8_String, false);
        }
    }
}

/// marshal_dn encodes attributes as a DER Name (RDNSequence).
pub fn marshal_dn(attrs: &[DN_Attribute]) -> Result<Vec<u8>, Error> {
    let n = attrs.len();
    let mut rdns: Vec<asn1::Value> = Vec::with_capacity(n);
    let mut i = 0usize;
    while i < n {
        let a = &attrs[i];
        let pair: Vec<asn1::Value> = vec![
            asn1::object_identifier(dn_oid(a)),
            asn1::primitive(dn_string_tag(a.r#type), a.value.as_bytes()),
        ];
        let atv = asn1::sequence(&pair);
        let rdn = asn1::set(&[atv]);
        rdns.push(rdn);
        i += 1;
    }
    let root = asn1::sequence(&rdns);
    match asn1::marshal(&root) {
        Ok(out) => return Ok(out),
        Err(_) => return Err(Error::Allocation_Failed),
    }
}

fn sig_alg_identifier(alg: Signature_Algorithm) -> Option<(&'static [u8], bool)> {
    match alg {
        Signature_Algorithm::RSA_SHA256 => return Some((OID_SIG_RSA_SHA256, true)),
        Signature_Algorithm::RSA_SHA384 => return Some((OID_SIG_RSA_SHA384, true)),
        Signature_Algorithm::RSA_SHA512 => return Some((OID_SIG_RSA_SHA512, true)),
        Signature_Algorithm::ECDSA_SHA256 => return Some((OID_SIG_ECDSA_SHA256, false)),
        Signature_Algorithm::ECDSA_SHA384 => return Some((OID_SIG_ECDSA_SHA384, false)),
        Signature_Algorithm::ECDSA_SHA512 => return Some((OID_SIG_ECDSA_SHA512, false)),
        Signature_Algorithm::Ed25519 => return Some((OID_ED25519, false)),
        Signature_Algorithm::Unknown => return None,
        Signature_Algorithm::RSA_SHA1 => return None,
        Signature_Algorithm::RSA_PSS => return None,
    }
}

fn marshal_alg_id(signature_algorithm: Signature_Algorithm) -> Result<Vec<u8>, Error> {
    let pair_opt = sig_alg_identifier(signature_algorithm);
    let pair;
    match pair_opt {
        Some(v) => pair = v,
        None => return Err(Error::Unsupported_Algorithm),
    }
    let root;
    if pair.1 {
        root = asn1::sequence(&[asn1::object_identifier(pair.0), asn1::null()]);
    } else {
        root = asn1::sequence(&[asn1::object_identifier(pair.0)]);
    }
    match asn1::marshal(&root) {
        Ok(out) => return Ok(out),
        Err(_) => return Err(Error::Allocation_Failed),
    }
}

fn marshal_signed(
    body_der: &[u8],
    signature_algorithm: Signature_Algorithm,
    signature: &[u8],
) -> Result<Vec<u8>, Error> {
    let pair_opt = sig_alg_identifier(signature_algorithm);
    let pair;
    match pair_opt {
        Some(v) => pair = v,
        None => return Err(Error::Unsupported_Algorithm),
    }
    let alg;
    if pair.1 {
        alg = asn1::sequence(&[asn1::object_identifier(pair.0), asn1::null()]);
    } else {
        alg = asn1::sequence(&[asn1::object_identifier(pair.0)]);
    }
    let root = asn1::sequence(&[asn1::raw(body_der), alg, asn1::bit_string_octets(signature)]);
    match asn1::marshal(&root) {
        Ok(out) => return Ok(out),
        Err(_) => return Err(Error::Allocation_Failed),
    }
}

/// Public_Key holds subject public-key material to encode into a SubjectPublicKeyInfo.
#[derive(Clone, Debug, Default)]
pub struct Public_Key {
    /// algorithm selects the key type.
    pub algorithm: Public_Key_Algorithm,
    /// rsa_n is the RSA modulus magnitude.
    pub rsa_n: Vec<u8>,
    /// rsa_e is the RSA public exponent magnitude.
    pub rsa_e: Vec<u8>,
    /// ec_point is the uncompressed EC point or 32-byte Ed25519 key.
    pub ec_point: Vec<u8>,
}

impl Default for Public_Key_Algorithm {
    fn default() -> Self {
        return Public_Key_Algorithm::Unknown;
    }
}

/// marshal_spki encodes a public key as a DER SubjectPublicKeyInfo.
pub fn marshal_spki(key: &Public_Key) -> Result<Vec<u8>, Error> {
    let root;
    match key.algorithm {
        Public_Key_Algorithm::RSA => {
            let rsa_pub = asn1::sequence(&[
                asn1::integer_unsigned(&key.rsa_n),
                asn1::integer_unsigned(&key.rsa_e),
            ]);
            let bits = asn1::bit_string_wrap(&[rsa_pub]);
            let alg = asn1::sequence(&[asn1::object_identifier(OID_KEY_RSA), asn1::null()]);
            root = asn1::sequence(&[alg, bits]);
        }
        Public_Key_Algorithm::ECDSA_P256
        | Public_Key_Algorithm::ECDSA_P384
        | Public_Key_Algorithm::ECDSA_P521 => {
            let curve_oid: &[u8];
            match key.algorithm {
                Public_Key_Algorithm::ECDSA_P256 => curve_oid = OID_CURVE_P256,
                Public_Key_Algorithm::ECDSA_P384 => curve_oid = OID_CURVE_P384,
                Public_Key_Algorithm::ECDSA_P521 => curve_oid = OID_CURVE_P521,
                Public_Key_Algorithm::Unknown => curve_oid = OID_CURVE_P256,
                Public_Key_Algorithm::RSA => curve_oid = OID_CURVE_P256,
                Public_Key_Algorithm::Ed25519 => curve_oid = OID_CURVE_P256,
            }
            let alg = asn1::sequence(&[
                asn1::object_identifier(OID_KEY_EC),
                asn1::object_identifier(curve_oid),
            ]);
            let bits = asn1::bit_string_octets(&key.ec_point);
            root = asn1::sequence(&[alg, bits]);
        }
        Public_Key_Algorithm::Ed25519 => {
            let alg = asn1::sequence(&[asn1::object_identifier(OID_ED25519)]);
            let bits = asn1::bit_string_octets(&key.ec_point);
            root = asn1::sequence(&[alg, bits]);
        }
        Public_Key_Algorithm::Unknown => return Err(Error::Unsupported_Algorithm),
    }
    match asn1::marshal(&root) {
        Ok(out) => return Ok(out),
        Err(_) => return Err(Error::Allocation_Failed),
    }
}

fn marshal_extension(oid: &[u8], critical: bool, value: asn1::Value) -> Result<Vec<u8>, Error> {
    let wrapped = asn1::octet_string_wrap(&[value]);
    let root;
    if critical {
        root = asn1::sequence(&[asn1::object_identifier(oid), asn1::boolean(true), wrapped]);
    } else {
        root = asn1::sequence(&[asn1::object_identifier(oid), wrapped]);
    }
    match asn1::marshal(&root) {
        Ok(out) => return Ok(out),
        Err(_) => return Err(Error::Allocation_Failed),
    }
}

fn uint_be(v: i32) -> Vec<u8> {
    if v <= 0 {
        return Vec::new();
    }
    let mut n = 0usize;
    let mut x = v as u32;
    while x > 0 {
        n += 1;
        x >>= 8;
    }
    let mut out = vec![0u8; n];
    let mut i = 0usize;
    while i < n {
        out[n - 1 - i] = ((v as u32) >> (8 * i)) as u8;
        i += 1;
    }
    return out;
}

/// marshal_ext_basic_constraints encodes id-ce-basicConstraints.
pub fn marshal_ext_basic_constraints(
    is_ca: bool,
    max_path_len: i32,
    critical: bool,
) -> Result<Vec<u8>, Error> {
    let mut vals: Vec<asn1::Value> = Vec::with_capacity(2);
    if is_ca {
        vals.push(asn1::boolean(true));
        if max_path_len >= 0 {
            vals.push(asn1::integer_unsigned(&uint_be(max_path_len)));
        }
    }
    let seq = asn1::sequence(&vals);
    return marshal_extension(OID_EXT_BASIC_CONSTRAINTS, critical, seq);
}

/// marshal_ext_key_usage encodes id-ce-keyUsage.
pub fn marshal_ext_key_usage(usage: Key_Usage, critical: bool) -> Result<Vec<u8>, Error> {
    let mut hi: i32 = -1;
    let mut i = 0u16;
    while i < 9 {
        if usage & (1u16 << i) != 0 {
            hi = i as i32;
        }
        i += 1;
    }
    let content: Vec<u8>;
    if hi < 0 {
        content = vec![0u8];
    } else {
        let nbytes = (hi / 8 + 1) as usize;
        let mut buf = vec![0u8; 1 + nbytes];
        buf[0] = (nbytes * 8 - (hi as usize + 1)) as u8;
        let mut bit = 0usize;
        while bit < 9 {
            if (bit as i32) <= hi && usage & (1u16 << bit) != 0 {
                buf[1 + bit / 8] |= 0x80u8 >> (bit % 8);
            }
            bit += 1;
        }
        content = buf;
    }
    let value = asn1::primitive(
        asn1::universal(asn1::Tag_Number::Bit_String, false),
        &content,
    );
    return marshal_extension(OID_EXT_KEY_USAGE, critical, value);
}

fn eku_oid(bit: EKU_Bit) -> &'static [u8] {
    match bit {
        EKU_Bit::Server_Auth => return OID_EKU_SERVER_AUTH,
        EKU_Bit::Client_Auth => return OID_EKU_CLIENT_AUTH,
        EKU_Bit::Code_Signing => return OID_EKU_CODE_SIGNING,
        EKU_Bit::Email_Protection => return OID_EKU_EMAIL_PROTECTION,
        EKU_Bit::Time_Stamping => return OID_EKU_TIME_STAMPING,
        EKU_Bit::OCSP_Signing => return OID_EKU_OCSP_SIGNING,
        EKU_Bit::Any => return OID_EKU_ANY,
    }
}

/// marshal_ext_ext_key_usage encodes id-ce-extKeyUsage in EKU_Bit order.
pub fn marshal_ext_ext_key_usage(eku: Ext_Key_Usage, critical: bool) -> Result<Vec<u8>, Error> {
    let bits = [
        EKU_Bit::Server_Auth,
        EKU_Bit::Client_Auth,
        EKU_Bit::Code_Signing,
        EKU_Bit::Email_Protection,
        EKU_Bit::Time_Stamping,
        EKU_Bit::OCSP_Signing,
        EKU_Bit::Any,
    ];
    let mut purposes: Vec<asn1::Value> = Vec::with_capacity(7);
    let mut i = 0usize;
    while i < bits.len() {
        if eku & (1u8 << i) != 0 {
            purposes.push(asn1::object_identifier(eku_oid(bits[i])));
        }
        i += 1;
    }
    let seq = asn1::sequence(&purposes);
    return marshal_extension(OID_EXT_EXT_KEY_USAGE, critical, seq);
}

/// marshal_ext_san encodes id-ce-subjectAltName (dNSName then iPAddress).
pub fn marshal_ext_san(
    dns_names: &[String],
    ip_addresses: &[Vec<u8>],
    critical: bool,
) -> Result<Vec<u8>, Error> {
    let mut names: Vec<asn1::Value> = Vec::with_capacity(dns_names.len() + ip_addresses.len());
    let mut i = 0usize;
    while i < dns_names.len() {
        names.push(asn1::context_primitive(2, dns_names[i].as_bytes()));
        i += 1;
    }
    i = 0;
    while i < ip_addresses.len() {
        names.push(asn1::context_primitive(7, &ip_addresses[i]));
        i += 1;
    }
    let seq = asn1::sequence(&names);
    return marshal_extension(OID_EXT_SAN, critical, seq);
}

fn marshal_csr_attributes(extensions: &[Vec<u8>]) -> Result<Vec<u8>, Error> {
    let root;
    if extensions.is_empty() {
        root = asn1::context_explicit(0, &[]);
    } else {
        let mut ext_values: Vec<asn1::Value> = Vec::with_capacity(extensions.len());
        let mut i = 0usize;
        while i < extensions.len() {
            ext_values.push(asn1::raw(&extensions[i]));
            i += 1;
        }
        let exts_seq = asn1::sequence(&ext_values);
        let attr = asn1::sequence(&[
            asn1::object_identifier(OID_EXT_REQUEST),
            asn1::set(&[exts_seq]),
        ]);
        root = asn1::context_explicit(0, &[attr]);
    }
    match asn1::marshal(&root) {
        Ok(out) => return Ok(out),
        Err(_) => return Err(Error::Allocation_Failed),
    }
}

/// marshal_csr_info encodes the CertificationRequestInfo of a PKCS#10 CSR.
pub fn marshal_csr_info(
    subject: &[DN_Attribute],
    key: &Public_Key,
    extensions: &[Vec<u8>],
) -> Result<Vec<u8>, Error> {
    let dn = match marshal_dn(subject) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    let spki = match marshal_spki(key) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    let attrs = match marshal_csr_attributes(extensions) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    let root = asn1::sequence(&[
        asn1::integer_raw(DER_INT_ZERO),
        asn1::raw(&dn),
        asn1::raw(&spki),
        asn1::raw(&attrs),
    ]);
    match asn1::marshal(&root) {
        Ok(out) => return Ok(out),
        Err(_) => return Err(Error::Allocation_Failed),
    }
}

/// marshal_csr wraps a signed CertificationRequestInfo into a CertificationRequest.
pub fn marshal_csr(
    cri_der: &[u8],
    signature_algorithm: Signature_Algorithm,
    signature: &[u8],
) -> Result<Vec<u8>, Error> {
    return marshal_signed(cri_der, signature_algorithm, signature);
}

/// TBS_Certificate gathers the fields of a TBSCertificate to encode.
#[derive(Clone, Debug, Default)]
pub struct TBS_Certificate {
    /// serial is the serial number's unsigned magnitude.
    pub serial: Vec<u8>,
    /// signature_algorithm is the signature AlgorithmIdentifier.
    pub signature_algorithm: Signature_Algorithm,
    /// issuer is the issuer distinguished name.
    pub issuer: Vec<DN_Attribute>,
    /// not_before is the validity start.
    pub not_before: Time,
    /// not_after is the validity end.
    pub not_after: Time,
    /// subject is the subject distinguished name.
    pub subject: Vec<DN_Attribute>,
    /// public_key is the subject public key.
    pub public_key: Public_Key,
    /// extensions are pre-encoded Extension DER values in order.
    pub extensions: Vec<Vec<u8>>,
}

impl Default for Signature_Algorithm {
    fn default() -> Self {
        return Signature_Algorithm::Unknown;
    }
}

fn marshal_extensions_field(extensions: &[Vec<u8>]) -> Result<Option<Vec<u8>>, Error> {
    if extensions.is_empty() {
        return Ok(None);
    }
    let mut raws: Vec<asn1::Value> = Vec::with_capacity(extensions.len());
    let mut i = 0usize;
    while i < extensions.len() {
        raws.push(asn1::raw(&extensions[i]));
        i += 1;
    }
    let seq = asn1::sequence(&raws);
    let root = asn1::context_explicit(3, &[seq]);
    match asn1::marshal(&root) {
        Ok(out) => return Ok(Some(out)),
        Err(_) => return Err(Error::Allocation_Failed),
    }
}

/// marshal_tbs_certificate encodes a v3 TBSCertificate.
pub fn marshal_tbs_certificate(tbs: &TBS_Certificate) -> Result<Vec<u8>, Error> {
    let issuer_dn = match marshal_dn(&tbs.issuer) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    let subject_dn = match marshal_dn(&tbs.subject) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    let spki = match marshal_spki(&tbs.public_key) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    let sig_alg = match marshal_alg_id(tbs.signature_algorithm) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    let ext_field = match marshal_extensions_field(&tbs.extensions) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    let mut fields: Vec<asn1::Value> = Vec::with_capacity(8);
    fields.push(asn1::context_explicit(0, &[asn1::integer_raw(DER_INT_V3)]));
    fields.push(asn1::integer_unsigned(&tbs.serial));
    fields.push(asn1::raw(&sig_alg));
    fields.push(asn1::raw(&issuer_dn));
    fields.push(asn1::sequence(&[
        asn1::time(tbs.not_before),
        asn1::time(tbs.not_after),
    ]));
    fields.push(asn1::raw(&subject_dn));
    fields.push(asn1::raw(&spki));
    match ext_field {
        Some(v) => fields.push(asn1::raw(&v)),
        None => {}
    }
    let root = asn1::sequence(&fields);
    match asn1::marshal(&root) {
        Ok(out) => return Ok(out),
        Err(_) => return Err(Error::Allocation_Failed),
    }
}

/// marshal_certificate wraps a signed TBSCertificate into an X.509 Certificate.
pub fn marshal_certificate(
    tbs_der: &[u8],
    signature_algorithm: Signature_Algorithm,
    signature: &[u8],
) -> Result<Vec<u8>, Error> {
    return marshal_signed(tbs_der, signature_algorithm, signature);
}
