//! X.509 v3 certificate parsing, DER marshalling, signature verification, and chain (path) validation.
//! The DER reader/writer (`asn1`), hash algorithms (`hash`), SHA-2 primitives (`sha2`), time handling (`time`), big-integer/field arithmetic (`bigint`), RSA PKCS#1 v1.5 and PSS verification (`rsa`), ECDSA P-256/P-384 verification (`ec`), and Ed25519 verification (`ed25519`) are inlined as modules so this crate has no dependencies on other workspace crates.
//! Safe Rust cannot store self-referential views alongside the certificate without a lifetime on every public type and without making `Store` self-referential, so [Certificate] owns copies of its byte-slice fields. `destroy` clears them for API parity. - `final` is a reserved word in Rust; the ASN.1 writer uses `finalize`.
//! See: - <https://www.rfc-editor.org/rfc/rfc5280> - <https://www.rfc-editor.org/rfc/rfc6125> - <https://www.rfc-editor.org/rfc/rfc5929>
#![allow(non_camel_case_types, non_upper_case_globals)]
#![allow(
    clippy::needless_return,
    clippy::question_mark,
    clippy::needless_late_init,
    clippy::single_match,
    clippy::collapsible_if,
    clippy::collapsible_match,
    clippy::manual_div_ceil,
    clippy::manual_range_contains,
    clippy::wrong_self_convention,
    clippy::len_zero,
    clippy::field_reassign_with_default,
    clippy::ptr_arg,
    clippy::op_ref
)]

#[allow(dead_code)]
mod asn1;
#[allow(dead_code)]
mod bigint;
#[allow(dead_code)]
mod ec;
#[allow(dead_code)]
mod ed25519;
pub mod hash;
#[allow(dead_code)]
mod rsa;
#[allow(dead_code)]
mod sha2;
pub mod time;

mod marshal;
mod name;
mod name_constraints;
mod parse;
mod pkcs8;
mod verify;
mod x509;

pub use marshal::*;
pub use name::*;
pub use parse::parse;
pub use pkcs8::*;
pub use verify::*;
pub use x509::*;

#[cfg(test)]
mod fuzz_x509_test;
#[cfg(test)]
mod x509_test;
