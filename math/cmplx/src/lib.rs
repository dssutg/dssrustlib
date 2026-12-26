//! Trigonometric and other mathematical operations on complex numbers.
#![allow(non_camel_case_types, non_upper_case_globals)]

pub mod cmplx;
pub mod cmplx_invtrig;
pub mod cmplx_trig;
pub mod types;

pub use cmplx::*;
pub use cmplx_invtrig::*;
pub use cmplx_trig::*;
pub use types::*;

#[cfg(test)]
mod cmplx_test;
