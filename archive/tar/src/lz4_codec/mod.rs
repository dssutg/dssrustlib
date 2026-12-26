//! LZ4 block and frame compression and decompression.
//! - The shared `core:compress` helpers (errors, options, progress, and input context) are inlined privately in `common`, exposing the subset this crate needs. - A caller-supplied `options.buffer` is validated and copied into the decoder/writer window rather than aliased; the length and memory rules are preserved. - `Frame_Reader` implements `Read_Stream` directly; `frame_reader_to_stream` and `frame_writer_to_stream` are replaced by those traits and the explicit write/finish methods.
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
    clippy::int_plus_one
)]

mod common;
mod compress;
pub(crate) mod decompress;
mod xxhash;

pub use common::*;
pub use compress::*;
pub use decompress::*;
