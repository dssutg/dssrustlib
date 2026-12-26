//!

use crate::hash;
use crate::tls_crypto::Aead_Algorithm;

/// Cipher_Suite is a TLS 1.3 cipher suite identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Cipher_Suite {
    /// TLS_AES_128_GCM_SHA256.
    TLS_AES_128_GCM_SHA256 = 0x1301,
    /// TLS_AES_256_GCM_SHA384.
    TLS_AES_256_GCM_SHA384 = 0x1302,
    /// TLS_CHACHA20_POLY1305_SHA256.
    TLS_CHACHA20_POLY1305_SHA256 = 0x1303,
}

impl Default for Cipher_Suite {
    fn default() -> Self {
        return Cipher_Suite::TLS_AES_128_GCM_SHA256;
    }
}

/// Signature_Scheme is a TLS signature scheme code point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Signature_Scheme {
    /// rsa_pkcs1_sha256.
    Rsa_Pkcs1_Sha256 = 0x0401,
    /// rsa_pkcs1_sha384.
    Rsa_Pkcs1_Sha384 = 0x0501,
    /// rsa_pkcs1_sha512.
    Rsa_Pkcs1_Sha512 = 0x0601,
    /// ecdsa_secp256r1_sha256.
    Ecdsa_Secp256r1_Sha256 = 0x0403,
    /// ecdsa_secp384r1_sha384.
    Ecdsa_Secp384r1_Sha384 = 0x0503,
    /// rsa_pss_rsae_sha256.
    Rsa_Pss_Rsae_Sha256 = 0x0804,
    /// rsa_pss_rsae_sha384.
    Rsa_Pss_Rsae_Sha384 = 0x0805,
    /// rsa_pss_rsae_sha512.
    Rsa_Pss_Rsae_Sha512 = 0x0806,
    /// ed25519.
    Ed25519 = 0x0807,
    /// rsa_pss_pss_sha256.
    Rsa_Pss_Pss_Sha256 = 0x0809,
    /// rsa_pss_pss_sha384.
    Rsa_Pss_Pss_Sha384 = 0x080A,
    /// rsa_pss_pss_sha512.
    Rsa_Pss_Pss_Sha512 = 0x080B,
    /// rsa_pkcs1_sha1 (legacy).
    Rsa_Pkcs1_Sha1 = 0x0201,
    /// ecdsa_sha1 (legacy).
    Ecdsa_Sha1 = 0x0203,
}

/// Named_Group is a TLS supported group code point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Named_Group {
    /// Unallocated reserved value.
    Unallocated_RESERVED = 0x0000,
    /// secp256r1.
    Secp256r1 = 0x0017,
    /// secp384r1.
    Secp384r1 = 0x0018,
    /// X25519.
    X25519 = 0x001D,
    /// X448.
    X448 = 0x001E,
    /// X25519MLKEM768.
    X25519MLKEM768 = 0x11EC,
}

///
pub(crate) const SIGNATURE_SCHEMES: [u16; 13] = [
    Signature_Scheme::Ed25519 as u16,
    Signature_Scheme::Ecdsa_Secp256r1_Sha256 as u16,
    Signature_Scheme::Ecdsa_Secp384r1_Sha384 as u16,
    Signature_Scheme::Rsa_Pss_Rsae_Sha256 as u16,
    Signature_Scheme::Rsa_Pss_Pss_Sha256 as u16,
    Signature_Scheme::Rsa_Pss_Rsae_Sha256 as u16,
    Signature_Scheme::Rsa_Pkcs1_Sha256 as u16,
    Signature_Scheme::Rsa_Pss_Pss_Sha384 as u16,
    Signature_Scheme::Rsa_Pss_Rsae_Sha384 as u16,
    Signature_Scheme::Rsa_Pkcs1_Sha384 as u16,
    Signature_Scheme::Rsa_Pss_Pss_Sha512 as u16,
    Signature_Scheme::Rsa_Pss_Rsae_Sha512 as u16,
    Signature_Scheme::Rsa_Pkcs1_Sha512 as u16,
];

/// SUPPORTED_GROUPS is the client supported_groups/key_share list.
pub(crate) const SUPPORTED_GROUPS: [Named_Group; 5] = [
    Named_Group::X25519MLKEM768,
    Named_Group::X448,
    Named_Group::Secp384r1,
    Named_Group::X25519,
    Named_Group::Secp256r1,
];

/// CIPHER_SUITES_HW_AES is the hardware-AES preference list (same order used when hardware acceleration reports support).
pub(crate) const CIPHER_SUITES_HW_AES: [Cipher_Suite; 3] = [
    Cipher_Suite::TLS_AES_256_GCM_SHA384,
    Cipher_Suite::TLS_CHACHA20_POLY1305_SHA256,
    Cipher_Suite::TLS_AES_128_GCM_SHA256,
];

/// CIPHER_SUITES is the portable preference list.
pub(crate) const CIPHER_SUITES: [Cipher_Suite; 3] = [
    Cipher_Suite::TLS_CHACHA20_POLY1305_SHA256,
    Cipher_Suite::TLS_AES_256_GCM_SHA384,
    Cipher_Suite::TLS_AES_128_GCM_SHA256,
];

/// cipher_suite_aead maps a cipher suite to its AEAD algorithm.
pub(crate) fn cipher_suite_aead(s: Cipher_Suite) -> Aead_Algorithm {
    match s {
        Cipher_Suite::TLS_AES_128_GCM_SHA256 => return Aead_Algorithm::AES_GCM_128,
        Cipher_Suite::TLS_AES_256_GCM_SHA384 => return Aead_Algorithm::AES_GCM_256,
        Cipher_Suite::TLS_CHACHA20_POLY1305_SHA256 => return Aead_Algorithm::CHACHA20POLY1305,
    }
}

/// cipher_suite_hash maps a cipher suite to its transcript hash algorithm.
pub(crate) fn cipher_suite_hash(s: Cipher_Suite) -> hash::Algorithm {
    match s {
        Cipher_Suite::TLS_AES_128_GCM_SHA256 => return hash::Algorithm::SHA256,
        Cipher_Suite::TLS_AES_256_GCM_SHA384 => return hash::Algorithm::SHA384,
        Cipher_Suite::TLS_CHACHA20_POLY1305_SHA256 => return hash::Algorithm::SHA256,
    }
}

/// signature_scheme_hash returns the digest algorithm of a signature scheme.
pub(crate) fn signature_scheme_hash(scheme: Signature_Scheme) -> hash::Algorithm {
    match scheme {
        Signature_Scheme::Rsa_Pkcs1_Sha256 => return hash::Algorithm::SHA256,
        Signature_Scheme::Rsa_Pkcs1_Sha384 => return hash::Algorithm::SHA384,
        Signature_Scheme::Rsa_Pkcs1_Sha512 => return hash::Algorithm::SHA512,
        Signature_Scheme::Ecdsa_Secp256r1_Sha256 => return hash::Algorithm::SHA256,
        Signature_Scheme::Ecdsa_Secp384r1_Sha384 => return hash::Algorithm::SHA384,
        Signature_Scheme::Rsa_Pss_Rsae_Sha256 => return hash::Algorithm::SHA256,
        Signature_Scheme::Rsa_Pss_Rsae_Sha384 => return hash::Algorithm::SHA384,
        Signature_Scheme::Rsa_Pss_Rsae_Sha512 => return hash::Algorithm::SHA512,
        Signature_Scheme::Ed25519 => return hash::Algorithm::Invalid,
        Signature_Scheme::Rsa_Pss_Pss_Sha256 => return hash::Algorithm::SHA256,
        Signature_Scheme::Rsa_Pss_Pss_Sha384 => return hash::Algorithm::SHA384,
        Signature_Scheme::Rsa_Pss_Pss_Sha512 => return hash::Algorithm::SHA512,
        Signature_Scheme::Rsa_Pkcs1_Sha1 => return hash::Algorithm::Invalid,
        Signature_Scheme::Ecdsa_Sha1 => return hash::Algorithm::Invalid,
    }
}

/// signature_scheme_to_x509_public_key maps a signature scheme to the expected certificate public-key algorithm.
pub(crate) fn signature_scheme_to_x509_public_key(
    scheme: Signature_Scheme,
) -> crate::x509::Public_Key_Algorithm {
    match scheme {
        Signature_Scheme::Rsa_Pkcs1_Sha256 => {
            return crate::x509::Public_Key_Algorithm::RSA;
        }
        Signature_Scheme::Rsa_Pkcs1_Sha384 => {
            return crate::x509::Public_Key_Algorithm::RSA;
        }
        Signature_Scheme::Rsa_Pkcs1_Sha512 => {
            return crate::x509::Public_Key_Algorithm::RSA;
        }
        Signature_Scheme::Ecdsa_Secp256r1_Sha256 => {
            return crate::x509::Public_Key_Algorithm::ECDSA_P256;
        }
        Signature_Scheme::Ecdsa_Secp384r1_Sha384 => {
            return crate::x509::Public_Key_Algorithm::ECDSA_P384;
        }
        Signature_Scheme::Rsa_Pss_Rsae_Sha256 => {
            return crate::x509::Public_Key_Algorithm::RSA;
        }
        Signature_Scheme::Rsa_Pss_Rsae_Sha384 => {
            return crate::x509::Public_Key_Algorithm::RSA;
        }
        Signature_Scheme::Rsa_Pss_Rsae_Sha512 => {
            return crate::x509::Public_Key_Algorithm::RSA;
        }
        Signature_Scheme::Ed25519 => return crate::x509::Public_Key_Algorithm::Ed25519,
        Signature_Scheme::Rsa_Pss_Pss_Sha256 => {
            return crate::x509::Public_Key_Algorithm::RSA;
        }
        Signature_Scheme::Rsa_Pss_Pss_Sha384 => {
            return crate::x509::Public_Key_Algorithm::RSA;
        }
        Signature_Scheme::Rsa_Pss_Pss_Sha512 => {
            return crate::x509::Public_Key_Algorithm::RSA;
        }
        Signature_Scheme::Rsa_Pkcs1_Sha1 => {
            return crate::x509::Public_Key_Algorithm::Unknown;
        }
        Signature_Scheme::Ecdsa_Sha1 => return crate::x509::Public_Key_Algorithm::Unknown,
    }
}
