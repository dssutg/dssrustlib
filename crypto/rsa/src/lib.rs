//! RSA (Rivest–Shamir–Adleman) cryptosystem.
//! The private `core:crypto/_bigint` constant-time big-integer implementation and the `core:crypto/hash` implementations are inlined as private modules so this crate has no dependencies, including no dependency on sibling workspace crates.
//! See: - <https://www.rfc-editor.org/info/rfc8017/>
//! - The system entropy source is read from `/dev/urandom` on Unix and `BCryptGenRandom` on Windows; `HAS_RAND_BYTES` is false on other targets. - `hash.Algorithm` becomes this crate's [`Algorithm`] enum, and the partial `PKCS1_HASH_OIDS` map is exposed as [`pkcs1_hash_oid`].
#![allow(non_camel_case_types, non_upper_case_globals, clippy::needless_return)]

#[allow(dead_code)]
mod bigint;
#[allow(dead_code)]
mod crypto_util;
#[allow(dead_code)]
mod hash;
mod rng;
mod rsa;
mod rsa_dec_oaep;
mod rsa_dec_tls_pms;
mod rsa_enc_oaep;
#[allow(dead_code)]
mod rsa_int;
mod rsa_keygen;
mod rsa_mgf1;
mod rsa_modpow_priv;
mod rsa_modpow_pub;
mod rsa_sig_pkcs1;
mod rsa_sig_pss;
mod rsa_test_key;
#[allow(dead_code)]
mod subtle;

pub use hash::Algorithm;
pub use rsa::*;
pub use rsa_dec_oaep::decrypt_oaep;
pub use rsa_dec_oaep::oaep_max_plaintext_size;
pub use rsa_dec_tls_pms::unsafe_decrypt_tls_pms;
pub use rsa_enc_oaep::encrypt_oaep;
pub use rsa_sig_pkcs1::pkcs1_hash_oid;
pub use rsa_sig_pkcs1::sign_pkcs1;
pub use rsa_sig_pkcs1::verify_pkcs1;
pub use rsa_sig_pss::sign_pss;
pub use rsa_sig_pss::verify_pss;
pub use rsa_test_key::private_key_set_insecure_test;

#[cfg(test)]
mod rsa_test;
