//! BZip2 compression and decompression.
//! The compressor is derived from libbzip2 1.0.8 by Julian R Seward; its compatible license is included as `LICENSE-libbzip2`.
//! - The shared `core:compress` helpers (errors, options, progress, and input context) are inlined privately in `common`, exposing the subset this crate needs. - A caller-supplied `options.buffer` is validated and copied into the reader/writer window instead of aliasing; its length rules are preserved. - `Reader` implements `Read_Stream` directly; `reader_to_stream` and `writer_to_stream` are replaced by those traits and the explicit write/finish methods.
#![allow(non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code)]
// ORTHODOX-RUST requires explicit trailing returns and no `?`; standard clippy prefers the opposite, so those style lints are silenced here.
#![allow(
    clippy::needless_return,
    clippy::question_mark,
    clippy::single_match,
    clippy::too_many_arguments,
    clippy::collapsible_if,
    clippy::manual_range_contains,
    clippy::len_zero,
    clippy::field_reassign_with_default,
    clippy::redundant_pattern_matching,
    clippy::needless_late_init,
    clippy::manual_map,
    clippy::manual_unwrap_or_default,
    clippy::manual_unwrap_or,
    clippy::explicit_auto_deref,
    clippy::byte_char_slices,
    clippy::int_plus_one,
    clippy::implicit_saturating_sub,
    clippy::unnecessary_cast,
    clippy::unnecessary_mut_passed,
    clippy::manual_swap,
    clippy::assign_op_pattern,
    clippy::manual_div_ceil
)]

mod common;
mod compress;
pub(crate) mod decompress;
mod tables;

pub use common::*;
pub use compress::*;
pub use decompress::*;
