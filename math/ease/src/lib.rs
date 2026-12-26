//! The forward formulas are converted from Warren Moore's AHEasing library and grouped behind the [`Ease`] enum for data-driven animation. The inverse module supplies closed-form inverses for the families that have them, and the flux module implements a small tween map driven by explicit `dt` updates.

#![allow(non_camel_case_types, non_upper_case_globals)]

mod ease;
mod ease_inverse;
mod flux;
mod half;

pub use ease::*;
pub use ease_inverse::*;
pub use flux::*;
pub use half::f16;

#[cfg(test)]
mod ease_fixes_test;
#[cfg(test)]
mod ease_test;
