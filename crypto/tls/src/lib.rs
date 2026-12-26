//! Transport Layer Security protocol (TLS 1.3 client).
//! The crypto primitives used by TLS (AES-GCM, ChaCha20-Poly1305, SHA-2/SHA-3/SHAKE, HMAC, HKDF, X25519, X448, P-256/P-384 ECDH, ML-KEM-768, Ed25519/RSA/ECDSA certificate verification) and `core:crypto/x509`, `core:crypto/cert_store`, and PEM support are inlined as modules so this crate has no dependency on other workspace crates.
//! Background rekey/alert worker threads are omitted; the observable record/key-update behaviour is preserved. - The inlined `x509` and `cert_store` implementations are exposed as `tls::x509` and `tls::cert_store`; `client_handshake` takes `Option<&cert_store::Store>`.
//! See: - <https://www.rfc-editor.org/rfc/rfc9846>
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
    clippy::op_ref,
    clippy::manual_rotate,
    clippy::manual_swap,
    clippy::identity_op,
    clippy::large_enum_variant,
    clippy::needless_lifetimes,
    clippy::match_single_binding,
    clippy::unnecessary_cast,
    clippy::too_many_arguments,
    clippy::match_like_matches_macro
)]

// Inlined crypto implementations.
#[allow(dead_code)]
mod aes;
#[allow(dead_code)]
mod chacha20;
#[allow(dead_code)]
mod chacha20_impl;
#[allow(dead_code)]
mod chacha20_ref;
#[allow(dead_code)]
mod chacha20poly1305;
#[allow(dead_code)]
mod crypto_rand;
#[allow(dead_code)]
mod ct64;
#[allow(dead_code)]
mod curve_ecdh;
#[allow(dead_code)]
mod field_poly1305;
#[allow(dead_code)]
mod hash;
#[allow(dead_code)]
mod hkdf;
#[allow(dead_code)]
mod hmac;
#[allow(dead_code)]
mod mlkem;
#[allow(dead_code)]
mod poly1305;
#[allow(dead_code)]
mod sha3mod;
#[allow(dead_code)]
mod shakemod;
#[allow(dead_code)]
mod tls_crypto;

pub mod cert_store;
pub mod pem;
pub mod x509;

mod tls_api;
#[allow(dead_code)]
mod tls_buffer;
mod tls_client;
mod tls_constants;
#[allow(dead_code)]
mod tls_internal;
mod tls_key_schedule;
mod tls_params;

pub use tls_api::*;
pub use tls_constants::*;
pub use tls_params::{Cipher_Suite, Named_Group, Signature_Scheme};

#[cfg(test)]
mod tls_test;
