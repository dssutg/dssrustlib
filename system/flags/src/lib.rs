//! The parser, validation, usage writer, color handling, and custom setter/checker hooks all walk that schema.
//! The raw `args` tag text can still be supplied in `args_tag` for custom setters and checkers that call [`get_subtag`]. `f16`, complex, and quaternion types are provided by the crate because Rust's standard library has no equivalents.
#![allow(non_camel_case_types, non_upper_case_globals)]
#![allow(
    clippy::needless_return,
    clippy::question_mark,
    clippy::single_match,
    clippy::collapsible_match,
    clippy::collapsible_if,
    clippy::manual_ok_err,
    clippy::manual_map,
    clippy::manual_unwrap_or_default,
    clippy::manual_unwrap_or,
    clippy::manual_range_contains,
    clippy::manual_strip,
    clippy::needless_late_init,
    clippy::needless_lifetimes,
    clippy::ptr_arg,
    clippy::redundant_pattern_matching,
    clippy::comparison_to_empty,
    clippy::len_zero
)]
#![warn(missing_docs)]

mod ansi_support;
mod color;
mod convert;
mod errors;
mod parsing;
mod scalar;
mod schema;
mod usage;

pub use color::*;
pub use errors::*;
pub use parsing::{get_subtag, parse, parse_with_options, Parsing_Style};
pub use scalar::*;
pub use schema::*;
pub use usage::{parse_or_exit, print_errors, write_usage};

/// The `args` struct-tag key.
pub const TAG_ARGS: &str = "args";
/// The `name=S` args subtag key.
pub const SUBTAG_NAME: &str = "name";
/// The `pos=N` args subtag key.
pub const SUBTAG_POS: &str = "pos";
/// The `required` args subtag key.
pub const SUBTAG_REQUIRED: &str = "required";
/// The `hidden` args subtag key.
pub const SUBTAG_HIDDEN: &str = "hidden";
/// The `manifold` args subtag key.
pub const SUBTAG_MANIFOLD: &str = "manifold";
/// The `file` args subtag key.
pub const SUBTAG_FILE: &str = "file";
/// The `perms` args subtag key.
pub const SUBTAG_PERMS: &str = "perms";
/// The `indistinct` args subtag key.
pub const SUBTAG_INDISTINCT: &str = "indistinct";
/// The `short` args subtag key.
pub const SUBTAG_SHORT: &str = "short";
/// The `color` args subtag key.
pub const SUBTAG_COLOR: &str = "color";
/// The `usage` struct-tag key.
pub const TAG_USAGE: &str = "usage";
/// Placeholder usage text for an undocumented flag.
pub const UNDOCUMENTED_FLAG: &str = "<This flag has not been documented yet.>";
/// The default name of the overflow field.
pub const INTERNAL_OVERFLOW_FLAG: &str = "overflow";
/// The reserved long help flag name.
pub const RESERVED_HELP_FLAG: &str = "help";
/// The reserved short help flag name.
pub const RESERVED_HELP_FLAG_SHORT: &str = "h";
/// If there are more than this number of flags in total, only the required and positional flags are shown in the one-line usage summary.
pub const ONE_LINE_FLAG_CUTOFF_COUNT: usize = 16;
///
pub const NO_CORE_NAMED_TYPES: bool = false;
///
pub const IMPORTING_TIME: bool = true;
///
pub const IMPORTING_NET: bool = true;

#[cfg(test)]
pub(crate) static SETTER_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
mod flags_leaks_test;
#[cfg(test)]
mod flags_test;
