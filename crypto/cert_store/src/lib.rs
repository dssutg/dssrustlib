//! Trusted root certificates for verifying TLS servers.
//! The X.509 implementation from `core:crypto/x509` and the PEM decoder/encoder from `core:encoding/pem` are inlined as modules so this crate has no dependencies on other workspace crates; `cert_store::x509` exposes the inlined X.509 API.
//! `verify(None, ...)` performs the leaf validity/hostname checks and then returns `Unknown_Authority`; callers that need trust must supply a populated [Store].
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

mod cert_store;
pub mod pem;
pub mod x509;

pub use cert_store::*;

#[cfg(test)]
mod cert_store_test;
