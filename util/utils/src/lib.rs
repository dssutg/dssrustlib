//! The catch-all package (`package utils`) — the largest and most diverse in the repo.
//! (Remaining modules, if any, arrive in follow-up parts.)

#![allow(non_camel_case_types, non_upper_case_globals)]

pub mod bcd;
pub mod circle;
pub mod conv;
pub mod digit;
pub mod file;
pub mod fuzzy;
pub mod map;
pub mod mat4;
pub mod math;
pub mod natural_cmp;
pub mod nibble_array_builder;
pub mod ranges;
pub mod rectangle;
pub mod ring_buffer;
pub mod semver;
pub mod slice;
pub mod strftime;
pub mod string;
pub mod time;
pub mod triangle;
pub mod vector;
pub mod yesno;

pub use bcd::*;
pub use circle::*;
pub use conv::*;
pub use digit::*;
pub use file::*;
pub use fuzzy::*;
pub use map::*;
pub use mat4::*;
pub use math::*;
pub use natural_cmp::*;
pub use nibble_array_builder::*;
pub use ranges::*;
pub use rectangle::*;
pub use ring_buffer::*;
pub use semver::*;
pub use slice::*;
pub use strftime::*;
pub use string::*;
pub use time::*;
pub use triangle::*;
pub use vector::*;
pub use yesno::*;

#[cfg(test)]
mod array_math_test;
#[cfg(test)]
mod bcd_test;
#[cfg(test)]
mod file_test;
#[cfg(test)]
mod fuzzy_test;
#[cfg(test)]
mod math_test;
#[cfg(test)]
mod natural_cmp_test;
#[cfg(test)]
mod nibble_array_builder_test;
#[cfg(test)]
mod ring_buffer_test;
#[cfg(test)]
mod semver_test;
#[cfg(test)]
mod slice_test;
#[cfg(test)]
mod strftime_test;
#[cfg(test)]
mod string_test;
#[cfg(test)]
mod time_test;
#[cfg(test)]
mod vector_test;
