//! Elliptic Curve Digital Signature Algorithm per SEC 2.0 section 4.1.
//! The private `core:crypto/_weierstrass`, `core:crypto/_fiat` field backends (secp256r1/secp384r1 base field and scalar field), `core:crypto/hash`, `core:crypto/hmac` and the minimal DER ASN.1 signature codec are inlined as private modules so this crate has no external or sibling-crate dependency.
//! See: - <https://secg.org/sec1-v2.pdf>
//! - The system entropy source is read from `/dev/urandom` on Unix and `BCryptGenRandom` on Windows; `HAS_RAND_BYTES` is false on other targets.
#![allow(non_camel_case_types, non_upper_case_globals, clippy::needless_return)]

#[allow(dead_code)]
mod crypto_util;
mod ecdsa;
#[allow(clippy::question_mark)]
mod ecdsa_asn1;
mod ecdsa_k_rfc6979;
mod ecdsa_sign;
mod ecdsa_verify;
#[allow(
    dead_code,
    unused_parens,
    unused_assignments,
    unused_mut,
    clippy::double_parens
)]
mod field_p256r1;
#[allow(
    dead_code,
    unused_parens,
    unused_assignments,
    unused_mut,
    clippy::double_parens
)]
mod field_p384r1;
#[allow(
    dead_code,
    unused_parens,
    unused_assignments,
    unused_mut,
    clippy::double_parens
)]
mod field_scalarp256r1;
#[allow(
    dead_code,
    unused_parens,
    unused_assignments,
    unused_mut,
    clippy::double_parens
)]
mod field_scalarp384r1;
#[allow(dead_code)]
mod hash;
#[allow(dead_code)]
mod hmac;
#[allow(dead_code)]
mod rng;
#[allow(dead_code)]
mod subtle;
#[allow(dead_code)]
mod weierstrass_p256;
#[allow(dead_code)]
mod weierstrass_p384;

pub use ecdsa::*;
pub use ecdsa_sign::sign_asn1;
pub use ecdsa_sign::sign_raw;
pub use ecdsa_verify::verify_asn1;
pub use ecdsa_verify::verify_raw;
pub use hash::Algorithm;

#[cfg(test)]
mod ecdsa_test;
#[cfg(test)]
mod weierstrass_test;
