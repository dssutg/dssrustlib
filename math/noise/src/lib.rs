//!

#![allow(non_camel_case_types, non_upper_case_globals)]

mod internal;

/// OpenSimplex2 noise evaluators and coordinate vector aliases.
pub mod opensimplex2;

pub use opensimplex2::*;

#[cfg(test)]
mod noise_fixes_test;
#[cfg(test)]
mod noise_test;
