//! An implementation of the Noise Protocol Framework (Revision 34).
//! Because workspace crates are independent, all cryptographic primitives Noise needs are inlined as private modules in this crate: AES-GCM (portable bitsliced AES), ChaCha20-Poly1305, SHA-256/SHA-512, BLAKE2s/b, HMAC/HKDF, X25519 and X448. The public `ecdh`, `aead` and `hash` modules expose only the selector enums and key API needed by the Noise surface; no sibling crate is referenced.
//! See: - <https://noiseprotocol.org/>
//! Allocator failure statuses are retained for API parity. - The system entropy source reads `/dev/urandom` on Unix and `BCryptGenRandom` on Windows. - Hardware-accelerated AES/SIMD paths are omitted; the portable backends are always selected. - `ecdh.curve` and key-size helpers are split into explicit private/public functions because Rust has no overloading.
#![allow(non_camel_case_types, non_upper_case_globals)]
#![allow(clippy::needless_return)]

#[allow(dead_code, clippy::len_zero)]
mod aes;
#[allow(dead_code, clippy::needless_late_init)]
mod chacha20;
#[allow(dead_code)]
mod chacha20_impl;
#[allow(dead_code)]
mod chacha20_ref;
#[allow(dead_code)]
mod chacha20poly1305;
mod crypto;
#[allow(dead_code, clippy::manual_rotate, clippy::needless_late_init)]
mod ct64;
mod curve25519;
mod curve448;
#[allow(dead_code, clippy::identity_op)]
mod field_poly1305;
#[allow(dead_code)]
mod hkdf;
#[allow(dead_code)]
mod hmac;
#[allow(dead_code)]
mod poly1305;
mod protocol;

pub mod aead;
pub mod ecdh;
#[allow(dead_code)]
pub mod hash;
mod patterns;

mod api;

pub use api::*;
pub use patterns::*;

/// Cipher_Algorithm is an alias for [aead::Algorithm], the AEAD selector used by the Noise protocol.
pub use aead::Algorithm as Cipher_Algorithm;
pub use ecdh::{Curve, Private_Key, Public_Key};
/// Hash_Algorithm is an alias for [hash::Algorithm], the hash selector used by the Noise protocol.
pub use hash::Algorithm as Hash_Algorithm;

#[cfg(test)]
mod noise_test;
