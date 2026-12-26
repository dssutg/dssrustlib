//! Matrix indexing is `m[(row, column)]`; vector component access is `v[i]`, and compile-time swizzles are methods (`v.xy()`, `v.xyz()`).

#![allow(non_camel_case_types, non_upper_case_globals)]

/// Euler angle conversion helpers.
pub mod euler;
/// Component-wise extended math helpers.
pub mod extended;
/// General dot/cross, matrix inverse and spline helpers.
pub mod general;
/// GLSL-style math helpers.
pub mod glsl;
/// HLSL-style math helpers.
pub mod hlsl;
/// Floating scalar abstraction and software binary16 support.
pub mod scalar;
/// Specific quaternion, matrix, color and camera helpers.
pub mod specific;
/// Runtime component swizzles and component enums.
pub mod swizzle;
/// Vector, matrix and quaternion data structures.
pub mod types;

pub use euler::*;
pub use extended::*;
pub use general::*;
pub use scalar::*;
pub use specific::*;
pub use swizzle::*;
pub use types::*;

#[cfg(test)]
mod euler_test;
#[cfg(test)]
mod glsl_math_test;
#[cfg(test)]
mod glsl_spec_test;
#[cfg(test)]
mod glsl_test;
#[cfg(test)]
mod hlsl_spec_test;
#[cfg(test)]
mod hlsl_test;
#[cfg(test)]
mod linalg_test;
#[cfg(test)]
mod misc_test;
