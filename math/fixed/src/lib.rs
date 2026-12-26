//! Fixed-point rational numbers and conversion to/from `f64`.
//! Rust represents that with `Fixed<Backing, const Fraction_Width: u32>` and the [`Fixed_Backing`] helper trait, which supplies the integer operations the generic routines need.
//! Arithmetic wraps on overflow; the `*_sat` variants clamp to the backing type's range.
#![allow(non_camel_case_types, non_upper_case_globals)]

pub mod fixed;

pub use fixed::*;

#[cfg(test)]
mod fixed_test;
