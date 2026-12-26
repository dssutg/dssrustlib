//! Field-based linear algebra: 2D/3D/4D vectors, column-major matrices,
//! quaternions, affine transforms and a software binary16 scalar.
//!
//! Matrices are column-major with public axis fields; vector components are
//! public `x`, `y`, `z`, `w` fields accessed through concrete types and
//! component swizzle traits.

#![allow(non_camel_case_types, non_upper_case_globals)]

/// Field-based vectors, matrices, quaternions and affine transforms.
pub mod field_math;
/// Software binary16 scalar representation.
pub mod scalar;

pub use field_math::*;
pub use scalar::*;

#[cfg(test)]
mod field_math_test;
#[cfg(test)]
mod scalar_test;
