//! Strict DER (Distinguished Encoding Rules) reader and writer for the PKIX subset of ASN.1, the substrate for X.509 certificates and related structures.
//! The reader is a [`Cursor`] over the input; `read_*` functions return views into it (only `oid_components` and `oid_to_string` allocate). The writer builds a declarative tree of [`Value`] nodes with the constructors, then `encoded_len` + `encode` (no allocation, into a caller buffer) or `marshal` (owned output).
//! - DER only (no BER/CER); strict minimal lengths, minimal integers, etc. - PKIX subset: no typed readers for STRING/REAL/etc. (walk with [`read_any`]); tag numbers up to 30 only, read and written. UTCTime/GeneralizedTime can name years up to 9999; on read, dates beyond the representable range saturate to `i64::MAX`/`i64::MIN` nanoseconds rather than erroring.
//! The date conversion helpers needed by the reader and writer are inlined in a private module so this crate has no dependency on any workspace crate.
//! `encoded_len` returns `isize::MAX` (`max(int)`) for values that `encode`/`marshal` reject.
#![allow(non_camel_case_types, non_upper_case_globals)]
// Orthodox Rust requires explicit returns; clippy prefers the opposite.
#![allow(
    clippy::needless_return,
    clippy::question_mark,
    clippy::byte_char_slices,
    clippy::manual_range_contains,
    clippy::single_match,
    clippy::manual_unwrap_or_default,
    clippy::manual_unwrap_or,
    clippy::manual_is_multiple_of,
    clippy::io_other_error,
    clippy::len_zero,
    clippy::redundant_closure,
    clippy::needless_range_loop,
    clippy::too_many_arguments,
    clippy::collapsible_if,
    clippy::explicit_auto_deref,
    clippy::manual_div_ceil,
    clippy::needless_late_init,
    clippy::assertions_on_constants,
    clippy::assign_op_pattern,
    clippy::manual_swap,
    clippy::needless_borrow,
    clippy::unnecessary_cast,
    clippy::vec_init_then_push,
    clippy::needless_lifetimes,
    clippy::bool_assert_comparison,
    clippy::useless_vec
)]

mod asn1;
#[allow(dead_code)]
mod time;

pub use asn1::*;

/// An instant in UTC represented as nanoseconds since the Unix epoch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Time {
    /// Nanoseconds since the Unix epoch.
    pub nsec: i64,
}

#[cfg(test)]
mod asn1_test;
