//!

use crate::x509::hash;
use crate::x509::time::Time;

/// Error is the common result error returned by X.509 parsing, marshalling and verification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// None is success.
    None,
    /// Malformed DER-level violation, structural mismatch or trailing garbage.
    Malformed,
    /// Certificate version beyond v3.
    Unsupported_Version,
    /// notBefore/notAfter missing or unparseable.
    Invalid_Validity,
    /// A recognized extension's content did not match its schema.
    Invalid_Extension,
    /// The same extension OID appeared more than once.
    Duplicate_Extension,
    /// Hostname verification: no SAN matched.
    Hostname_Mismatch,
    /// Hostname verification: no usable SANs of the queried kind.
    No_SAN,
    /// Allocating the extension/SAN tables failed (kept for API parity).
    Allocation_Failed,
    /// A signature did not verify against the issuer's public key.
    Signature_Invalid,
    /// The signature or public-key algorithm is recognized but unsupported.
    Unsupported_Algorithm,
    /// A certificate's notBefore is in the future relative to the supplied time.
    Not_Yet_Valid,
    /// A certificate's notAfter is in the past relative to the supplied time.
    Expired,
    /// No issuer found, failed name chaining, validity, CA constraints or signature.
    Unknown_Authority,
    /// Failed to handle a critical extension; automatic rejection.
    Unhandled_Critical_Extension,
    /// Lacks EKU, or EKU not authorized.
    Incompatible_Usage,
    /// Revoked certificate (not checked by verify_chain).
    Revoked,
    /// Distrusted certificate.
    Distrusted,
    /// Rejected certificate.
    Rejected,
}

/// Signature_Algorithm covers the PKIX signature algorithms a client encounters in practice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signature_Algorithm {
    /// Unknown or unrecognized signature algorithm.
    Unknown,
    /// SHA-1 with RSA (obsolete; parsed for identification only).
    RSA_SHA1,
    /// SHA-256 with RSA PKCS#1 v1.5.
    RSA_SHA256,
    /// SHA-384 with RSA PKCS#1 v1.5.
    RSA_SHA384,
    /// SHA-512 with RSA PKCS#1 v1.5.
    RSA_SHA512,
    /// RSASSA-PSS with decoded parameters.
    RSA_PSS,
    /// ECDSA with SHA-256.
    ECDSA_SHA256,
    /// ECDSA with SHA-384.
    ECDSA_SHA384,
    /// ECDSA with SHA-512.
    ECDSA_SHA512,
    /// Ed25519.
    Ed25519,
}

/// Public_Key_Algorithm identifies the certificate's subject public-key type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Public_Key_Algorithm {
    /// Unknown or unsupported key algorithm/curve.
    Unknown,
    /// RSA.
    RSA,
    /// ECDSA P-256.
    ECDSA_P256,
    /// ECDSA P-384.
    ECDSA_P384,
    /// ECDSA P-521.
    ECDSA_P521,
    /// Ed25519.
    Ed25519,
}

/// Key_Usage_Bit are the KeyUsage extension bit positions (RFC 5280 4.2.1.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Key_Usage_Bit {
    /// digitalSignature.
    Digital_Signature = 0,
    /// nonRepudiation/contentCommitment.
    Content_Commitment = 1,
    /// keyEncipherment.
    Key_Encipherment = 2,
    /// dataEncipherment.
    Data_Encipherment = 3,
    /// keyAgreement.
    Key_Agreement = 4,
    /// keyCertSign.
    Key_Cert_Sign = 5,
    /// cRLSign.
    CRL_Sign = 6,
    /// encipherOnly.
    Encipher_Only = 7,
    /// decipherOnly.
    Decipher_Only = 8,
}

/// Key_Usage is the decoded KeyUsage extension bit set.
pub type Key_Usage = u16;

/// key_usage_contains reports whether `usage` has the given bit set.
pub fn key_usage_contains(usage: Key_Usage, bit: Key_Usage_Bit) -> bool {
    let mask = 1u16 << (bit as u16);
    return usage & mask != 0;
}

/// EKU_Bit are the recognized Extended Key Usage purposes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum EKU_Bit {
    /// id-kp-serverAuth.
    Server_Auth = 0,
    /// id-kp-clientAuth.
    Client_Auth = 1,
    /// id-kp-codeSigning.
    Code_Signing = 2,
    /// id-kp-emailProtection.
    Email_Protection = 3,
    /// id-kp-timeStamping.
    Time_Stamping = 4,
    /// id-kp-OCSPSigning.
    OCSP_Signing = 5,
    /// anyExtendedKeyUsage.
    Any = 6,
}

/// Ext_Key_Usage is the decoded set of recognized ExtKeyUsage purposes.
pub type Ext_Key_Usage = u8;

/// ext_key_usage_contains reports whether `eku` has the given bit set.
pub fn ext_key_usage_contains(eku: Ext_Key_Usage, bit: EKU_Bit) -> bool {
    let mask = 1u8 << (bit as u8);
    return eku & mask != 0;
}

/// Extension is one raw entry from the TBS extensions list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Extension {
    /// oid is the OID content octets.
    pub oid: Vec<u8>,
    /// critical is the criticality flag.
    pub critical: bool,
    /// value is the extnValue OCTET STRING content.
    pub value: Vec<u8>,
}

/// Certificate is a parsed X.509 v3 certificate.
#[derive(Clone, Debug, Default)]
pub struct Certificate {
    /// raw is the whole Certificate element.
    pub raw: Vec<u8>,
    /// raw_tbs is TBSCertificate, header included (the signed bytes).
    pub raw_tbs: Vec<u8>,
    /// raw_issuer is the issuer Name element.
    pub raw_issuer: Vec<u8>,
    /// raw_subject is the subject Name element.
    pub raw_subject: Vec<u8>,
    /// raw_spki is the SubjectPublicKeyInfo element.
    pub raw_spki: Vec<u8>,
    /// version is 1, 2, or 3.
    pub version: i32,
    /// serial is the raw DER INTEGER content (minimal two's-complement).
    pub serial: Vec<u8>,
    /// signature_algorithm is the decoded signature algorithm.
    pub signature_algorithm: Signature_Algorithm,
    /// signature_oid is the signature algorithm OID content octets.
    pub signature_oid: Vec<u8>,
    /// signature is the signatureValue BIT STRING payload.
    pub signature: Vec<u8>,
    /// not_before is the certificate validity start.
    pub not_before: Time,
    /// not_after is the certificate validity end.
    pub not_after: Time,
    /// public_key_algorithm is the decoded subject public-key algorithm.
    pub public_key_algorithm: Public_Key_Algorithm,
    /// rsa_n is the RSA modulus magnitude.
    pub rsa_n: Vec<u8>,
    /// rsa_e is the RSA public exponent magnitude.
    pub rsa_e: Vec<u8>,
    /// ec_point is the uncompressed EC point or 32-byte Ed25519 key.
    pub ec_point: Vec<u8>,
    /// pss_hash is the RSASSA-PSS message digest.
    pub pss_hash: hash::Algorithm,
    /// pss_mgf_hash is the RSASSA-PSS MGF1 digest.
    pub pss_mgf_hash: hash::Algorithm,
    /// pss_salt_len is the RSASSA-PSS salt length.
    pub pss_salt_len: usize,
    /// basic_constraints_valid reports presence of BasicConstraints.
    pub basic_constraints_valid: bool,
    /// is_ca is the BasicConstraints cA flag.
    pub is_ca: bool,
    /// max_path_len is the pathLenConstraint, or -1 when absent.
    pub max_path_len: i32,
    /// has_key_usage reports presence of KeyUsage.
    pub has_key_usage: bool,
    /// key_usage is the decoded KeyUsage bit mask.
    pub key_usage: Key_Usage,
    /// has_ext_key_usage reports presence of ExtKeyUsage.
    pub has_ext_key_usage: bool,
    /// ext_key_usage is the decoded ExtKeyUsage bit mask.
    pub ext_key_usage: Ext_Key_Usage,
    /// eku_has_unknown reports an unrecognized EKU OID was present.
    pub eku_has_unknown: bool,
    /// subject_key_id is the SubjectKeyIdentifier octets.
    pub subject_key_id: Vec<u8>,
    /// authority_key_id is the AuthorityKeyIdentifier octets.
    pub authority_key_id: Vec<u8>,
    /// dns_names are all dNSName SAN entries.
    pub dns_names: Vec<String>,
    /// ip_addresses are all iPAddress SAN entries (4 or 16 octets).
    pub ip_addresses: Vec<Vec<u8>>,
    /// extensions are all raw extensions in order.
    pub extensions: Vec<Extension>,
    /// unhandled_critical reports an unrecognized critical extension.
    pub unhandled_critical: bool,
}

impl Default for hash::Algorithm {
    fn default() -> Self {
        return hash::Algorithm::Invalid;
    }
}

/// destroy releases all owned data in `cert` and resets it to the default.
/// Here all fields own their data; this clears every field and drops the buffers.
pub fn destroy(cert: &mut Certificate) {
    *cert = Certificate::default();
    return;
}

// PKIX object identifiers as DER content octets.
pub(crate) const OID_SIG_RSA_SHA1: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x05];
pub(crate) const OID_SIG_RSA_SHA256: &[u8] =
    &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x0B];
pub(crate) const OID_SIG_RSA_SHA384: &[u8] =
    &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x0C];
pub(crate) const OID_SIG_RSA_SHA512: &[u8] =
    &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x0D];
pub(crate) const OID_SIG_RSA_PSS: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x0A];
pub(crate) const OID_SIG_ECDSA_SHA256: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x04, 0x03, 0x02];
pub(crate) const OID_SIG_ECDSA_SHA384: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x04, 0x03, 0x03];
pub(crate) const OID_SIG_ECDSA_SHA512: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x04, 0x03, 0x04];
pub(crate) const OID_ED25519: &[u8] = &[0x2B, 0x65, 0x70];
pub(crate) const OID_EXT_REQUEST: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x09, 0x0E];
pub(crate) const OID_HASH_SHA1: &[u8] = &[0x2B, 0x0E, 0x03, 0x02, 0x1A];
pub(crate) const OID_HASH_SHA256: &[u8] = &[0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01];
pub(crate) const OID_HASH_SHA384: &[u8] = &[0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x02];
pub(crate) const OID_HASH_SHA512: &[u8] = &[0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x03];
pub(crate) const OID_MGF1: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x08];
pub(crate) const OID_KEY_RSA: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x01];
pub(crate) const OID_KEY_EC: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x02, 0x01];
pub(crate) const OID_CURVE_P256: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x03, 0x01, 0x07];
pub(crate) const OID_CURVE_P384: &[u8] = &[0x2B, 0x81, 0x04, 0x00, 0x22];
pub(crate) const OID_CURVE_P521: &[u8] = &[0x2B, 0x81, 0x04, 0x00, 0x23];
pub(crate) const OID_EXT_SUBJECT_KEY_ID: &[u8] = &[0x55, 0x1D, 0x0E];
pub(crate) const OID_EXT_KEY_USAGE: &[u8] = &[0x55, 0x1D, 0x0F];
pub(crate) const OID_EXT_SAN: &[u8] = &[0x55, 0x1D, 0x11];
pub(crate) const OID_EXT_BASIC_CONSTRAINTS: &[u8] = &[0x55, 0x1D, 0x13];
pub(crate) const OID_EXT_NAME_CONSTRAINTS: &[u8] = &[0x55, 0x1D, 0x1E];
pub(crate) const OID_EXT_AUTHORITY_KEY_ID: &[u8] = &[0x55, 0x1D, 0x23];
pub(crate) const OID_EXT_EXT_KEY_USAGE: &[u8] = &[0x55, 0x1D, 0x25];
pub(crate) const OID_EKU_ANY: &[u8] = &[0x55, 0x1D, 0x25, 0x00];
pub(crate) const OID_EKU_SERVER_AUTH: &[u8] = &[0x2B, 0x06, 0x01, 0x05, 0x05, 0x07, 0x03, 0x01];
pub(crate) const OID_EKU_CLIENT_AUTH: &[u8] = &[0x2B, 0x06, 0x01, 0x05, 0x05, 0x07, 0x03, 0x02];
pub(crate) const OID_EKU_CODE_SIGNING: &[u8] = &[0x2B, 0x06, 0x01, 0x05, 0x05, 0x07, 0x03, 0x03];
pub(crate) const OID_EKU_EMAIL_PROTECTION: &[u8] =
    &[0x2B, 0x06, 0x01, 0x05, 0x05, 0x07, 0x03, 0x04];
pub(crate) const OID_EKU_TIME_STAMPING: &[u8] = &[0x2B, 0x06, 0x01, 0x05, 0x05, 0x07, 0x03, 0x08];
pub(crate) const OID_EKU_OCSP_SIGNING: &[u8] = &[0x2B, 0x06, 0x01, 0x05, 0x05, 0x07, 0x03, 0x09];
