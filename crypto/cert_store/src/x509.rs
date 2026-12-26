//! X.509 certificate parsing and chain validation.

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
pub(crate) mod asn1;
#[allow(dead_code)]
pub(crate) mod bigint;
#[allow(dead_code)]
pub(crate) mod ec;
#[allow(dead_code)]
pub(crate) mod ed25519;
pub mod hash;
mod marshal;
mod name;
mod name_constraints;
mod parse;
mod pkcs8;
#[allow(dead_code)]
pub(crate) mod rsa;
#[allow(dead_code)]
pub(crate) mod sha2;
pub mod time;
mod verify;
mod x509_types;

pub use marshal::*;
pub use name::*;
pub use parse::parse;
pub use pkcs8::*;
pub use verify::*;
pub use x509_types::*;
