//! # cbor
//! Encodes and decodes types from/into RFC 8949 compatible CBOR binary, with RFC 8949 diagnostic notation and JSON conversion.
//! Runtime reflection and allocators are replaced by concrete Rust APIs:
//! - The dynamic CBOR model is [`Value`] with owned [`Bytes`], [`Text`], [`Array`], [`Map`] and boxed [`Tag`] payloads. - Typed marshalling uses the [`Cbor_Marshal`] trait and typed unmarshalling uses [`Cbor_Unmarshal`]. Structs and unions implement these traits explicitly instead of using runtime reflection. - Built-in tags are concrete wrapper types: [`Epoch`] (tag 1), [`Big_Int`] (tags 2/3), [`Raw_Cbor`] (tag 24) and [`Base64`] (tag 34). - Base64, hex, big integers and JSON support are inlined privately or exposed as small concrete types so this crate has no dependencies.
//! Owners own their data: `destroy` is retained only as a no-op for source parity. Allocation failures caused by hostile length headers are caught with fallible reservations and reported as allocator errors.
#![allow(non_camel_case_types, non_upper_case_globals)]
// ORTHODOX-RUST requires explicit returns and forbids `?`; these clippy suggestions conflict with that policy. The remaining style allowances keep the hand-written procedural loops and explicit matches readable.
#![allow(
    clippy::needless_return,
    clippy::question_mark,
    clippy::len_zero,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::manual_range_patterns
)]
#![warn(missing_docs)]

mod base64;
mod bigint;
mod coding;
mod diagnostic;
mod float16;
mod json;
mod marshal;
mod tags;
mod unmarshal;
mod value;

pub use bigint::*;
pub use coding::*;
pub use diagnostic::*;
pub use float16::f16;
pub use json::*;
pub use marshal::*;
pub use tags::*;
pub use unmarshal::*;
pub use value::*;

#[cfg(test)]
mod cbor_test;
