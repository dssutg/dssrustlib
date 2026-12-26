//! Sequence and text diffing.
//! A diff is a [`Changes`] value: one bit per token of `a` (deleted or not) and per token of `b` (inserted or not). Its size is [`changes_size`] words, known before diffing. Everything else reads from it without allocating: [`edit_iterate`] yields edits, [`hunk_iterate`] yields hunks, [`span_iterate`] yields substrings of a [`Text_Diff`], [`unified_iterate`] yields lines of unified output, and [`write_unified`] writes a unified diff to a `std::io::Write`.
//! Algorithms: - [`Algorithm::Myers`]: Myers O(ND) with git's cost cap; close to minimal. - [`Algorithm::Minimal`]: Myers without the cap; always minimal. - [`Algorithm::Histogram`]: anchors on rare tokens, keeping moved blocks whole; falls back to Myers. - [`Algorithm::Ratcliff_Obershelp`]: longest common block first; not minimal; falls back to Myers at the cost budget.
//! Flags: - [`Option_Flag::Prune`]: pre-pass setting aside common ends, unmatched tokens, and runs of very frequent tokens. - [`Option_Flag::Compact`]: post-pass sliding each group of changes to where git puts it. - [`Option_Flag::Indent_Heuristic`]: with `.Compact` on line diffs of text, slide groups by the indentation and blank lines around them.
//! - Rust ownership replaces allocators. [`Changes`] owns its bit vector, allocating procedures return `Changes` directly (allocation failure is absent), and `*_destroy` compatibility functions simply consume the value. [`changes_from_buffer`] copies the leading words into owned storage rather than aliasing the caller's buffer.
#![allow(non_camel_case_types, non_upper_case_globals)]
#![allow(
    clippy::needless_return,
    clippy::too_many_arguments,
    clippy::single_match,
    clippy::needless_late_init,
    clippy::manual_range_contains,
    clippy::manual_swap,
    clippy::collapsible_if,
    clippy::vec_init_then_push,
    clippy::useless_vec,
    clippy::assign_op_pattern
)]
#![warn(missing_docs)]

mod compact;
mod diff;
mod edit;
mod emphasis;
mod histogram;
mod intern;
mod myers;
mod prune;
mod ratcliff_obershelp;
mod scratch;
mod text;
mod unicode;
mod unicode_tables;
mod unified;

pub use diff::*;
pub use edit::*;
pub use emphasis::emphasis_scratch_size;
pub use text::*;
pub use unified::*;

#[cfg(test)]
mod diff_test;
