//! Unicode character classification, case mapping, simple case folding, grapheme cluster segmentation, and display width.
//! The `utf8string` and `utf16` helper packages are outside the requested feature set.
//! # Attribution and data license
//! The generated lookup tables are derived from the Unicode Character Database (UnicodeData.txt and PropList.txt) and Unicode 15.1.0 property data, covered by the Unicode License v3: Copyright (c) 1991-2026 Unicode, Inc. See <https://www.unicode.org/license.txt> for the full notice.

#![allow(non_camel_case_types, non_upper_case_globals)]
// ORTHODOX-RUST requires explicit returns; standard clippy recommends the opposite, so that style lint is silenced here.
#![allow(clippy::needless_return)]
#![warn(missing_docs)]

mod fold;
mod generated;
mod inrange;
mod letter;
mod tables;

pub use fold::simple_fold;
pub use generated::Range;
pub use inrange::in_range;
pub use letter::*;

pub mod utf8;

#[cfg(test)]
mod unicode_test;
