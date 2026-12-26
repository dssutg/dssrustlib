//!

use crate::general::*;
use crate::scalar::Scalar;
use crate::specific::*;
use crate::types::*;

pub use crate::general::{E, LN10, LN2, PI, SQRT_FIVE, SQRT_THREE, SQRT_TWO, TAU};

/// Small epsilon used by GLSL f32 helpers.
pub const F32_EPSILON: f64 = 1e-7;
/// Small epsilon used by GLSL f64 helpers.
pub const F64_EPSILON: f64 = 1e-15;

/// GLSL 2-component float vector.
pub type vec2 = Vector<f32, 2>;
/// GLSL 3-component float vector.
pub type vec3 = Vector<f32, 3>;
/// GLSL 4-component float vector.
pub type vec4 = Vector<f32, 4>;
/// GLSL 2-component signed integer vector.
pub type ivec2 = Vector<i32, 2>;
/// GLSL 3-component signed integer vector.
pub type ivec3 = Vector<i32, 3>;
/// GLSL 4-component signed integer vector.
pub type ivec4 = Vector<i32, 4>;
/// GLSL 2-component unsigned integer vector.
pub type uvec2 = Vector<u32, 2>;
/// GLSL 3-component unsigned integer vector.
pub type uvec3 = Vector<u32, 3>;
/// GLSL 4-component unsigned integer vector.
pub type uvec4 = Vector<u32, 4>;
/// GLSL 2-component boolean vector.
pub type bvec2 = [bool; 2];
/// GLSL 3-component boolean vector.
pub type bvec3 = [bool; 3];
/// GLSL 4-component boolean vector.
pub type bvec4 = [bool; 4];
/// GLSL 2-component double vector.
pub type dvec2 = Vector<f64, 2>;
/// GLSL 3-component double vector.
pub type dvec3 = Vector<f64, 3>;
/// GLSL 4-component double vector.
pub type dvec4 = Vector<f64, 4>;
/// GLSL 2x2 float matrix.
pub type mat2 = Matrix<f32, 2, 2>;
/// GLSL 3x3 float matrix.
pub type mat3 = Matrix<f32, 3, 3>;
/// GLSL 4x4 float matrix.
pub type mat4 = Matrix<f32, 4, 4>;
/// GLSL 2x2 double matrix.
pub type dmat2 = Matrix<f64, 2, 2>;
/// GLSL 3x3 double matrix.
pub type dmat3 = Matrix<f64, 3, 3>;
/// GLSL 4x4 double matrix.
pub type dmat4 = Matrix<f64, 4, 4>;
/// GLSL `mat3x2` alias (2 rows, 3 columns).
pub type mat3x2 = Matrix<f32, 2, 3>;
/// GLSL `mat4x2` alias (2 rows, 4 columns).
pub type mat4x2 = Matrix<f32, 2, 4>;
/// GLSL `mat2x3` alias (3 rows, 2 columns).
pub type mat2x3 = Matrix<f32, 3, 2>;
/// GLSL `mat4x3` alias (3 rows, 4 columns).
pub type mat4x3 = Matrix<f32, 3, 4>;
/// GLSL `mat2x4` alias (4 rows, 2 columns).
pub type mat2x4 = Matrix<f32, 4, 2>;
/// GLSL `mat3x4` alias (4 rows, 3 columns).
pub type mat3x4 = Matrix<f32, 4, 3>;
/// GLSL single-precision rotation quaternion alias.
pub type quat = Quaternion<f32>;
/// GLSL double-precision rotation quaternion alias.
pub type dquat = Quaternion<f64>;

/// Cosine of a scalar.
pub fn cos<T: Scalar>(x: T) -> T {
    return x.cos();
}
/// Sine of a scalar.
pub fn sin<T: Scalar>(x: T) -> T {
    return x.sin();
}
/// Tangent of a scalar.
pub fn tan<T: Scalar>(x: T) -> T {
    return x.tan();
}
/// Arc cosine of a scalar.
pub fn acos<T: Scalar>(x: T) -> T {
    return x.acos();
}
/// Arc sine of a scalar.
pub fn asin<T: Scalar>(x: T) -> T {
    return x.asin();
}
/// Arc tangent of a scalar.
pub fn atan<T: Scalar>(x: T) -> T {
    return x.atan();
}
/// Two-argument arc tangent of scalars.
pub fn atan2<T: Scalar>(y: T, x: T) -> T {
    return y.atan2(x);
}
/// Hyperbolic cosine of a scalar.
pub fn cosh<T: Scalar>(x: T) -> T {
    return x.cosh();
}
/// Hyperbolic sine of a scalar.
pub fn sinh<T: Scalar>(x: T) -> T {
    return x.sinh();
}
/// Hyperbolic tangent of a scalar.
pub fn tanh<T: Scalar>(x: T) -> T {
    return x.tanh();
}
/// Inverse hyperbolic cosine of a scalar.
pub fn acosh<T: Scalar>(x: T) -> T {
    return x.acosh();
}
/// Inverse hyperbolic sine of a scalar.
pub fn asinh<T: Scalar>(x: T) -> T {
    return x.asinh();
}
/// Inverse hyperbolic tangent of a scalar.
pub fn atanh<T: Scalar>(x: T) -> T {
    return x.atanh();
}
/// Square root of a scalar.
pub fn sqrt<T: Scalar>(x: T) -> T {
    return x.sqrt();
}
/// Reciprocal square root of a scalar.
pub fn inversesqrt<T: Scalar>(x: T) -> T {
    return T::ONE / x.sqrt();
}
/// `x` raised to `y`.
pub fn pow<T: Scalar>(x: T, y: T) -> T {
    return x.powf(y);
}
/// Exponential `e^x`.
pub fn exp<T: Scalar>(x: T) -> T {
    return x.exp();
}
/// Natural logarithm.
pub fn log<T: Scalar>(x: T) -> T {
    return x.ln();
}
/// Base-2 exponential.
pub fn exp2<T: Scalar>(x: T) -> T {
    return T::from_f64(2.0).powf(x);
}
/// Sign of a scalar as a float.
pub fn sign<T: Scalar>(x: T) -> T {
    return crate::extended::sign(x);
}
/// Floor of a scalar.
pub fn floor<T: Scalar>(x: T) -> T {
    return x.floor();
}
/// Truncation toward zero.
pub fn trunc<T: Scalar>(x: T) -> T {
    return x.trunc();
}
/// Nearest integer, ties away from zero.
pub fn round<T: Scalar>(x: T) -> T {
    return x.round();
}
/// Ceiling of a scalar.
pub fn ceil<T: Scalar>(x: T) -> T {
    return x.ceil();
}
/// Floored modulo `x - y * floor(x / y)`.
pub fn modulo<T: Scalar>(x: T, y: T) -> T {
    return x - y * (x / y).floor();
}
/// Fractional part `x - floor(x)`.
pub fn fract<T: Scalar>(x: T) -> T {
    return x - x.floor();
}
/// Vector square root.
pub fn sqrt_vector<T: Scalar, const N: usize>(x: Vector<T, N>) -> Vector<T, N> {
    let mut out = [T::ZERO; N];
    for i in 0..N {
        out[i] = x.data[i].sqrt();
    }
    return Vector::new(out);
}
/// Vector floored modulo.
pub fn modulo_vector<T: Scalar, const N: usize>(x: Vector<T, N>, y: Vector<T, N>) -> Vector<T, N> {
    let mut out = [T::ZERO; N];
    for i in 0..N {
        out[i] = x.data[i] - y.data[i] * (x.data[i] / y.data[i]).floor();
    }
    return Vector::new(out);
}
/// Vector modulo with a scalar divisor.
pub fn modulo_vector_scalar<T: Scalar, const N: usize>(x: Vector<T, N>, y: T) -> Vector<T, N> {
    let mut out = [T::ZERO; N];
    for i in 0..N {
        out[i] = x.data[i] - y * (x.data[i] / y).floor();
    }
    return Vector::new(out);
}
/// Vector fractional part.
pub fn fract_vector<T: Scalar, const N: usize>(x: Vector<T, N>) -> Vector<T, N> {
    let mut out = [T::ZERO; N];
    for i in 0..N {
        out[i] = x.data[i] - x.data[i].floor();
    }
    return Vector::new(out);
}
/// Converts degrees to radians for a scalar.
pub fn degrees_to_radians<T: Scalar>(degrees: T) -> T {
    return degrees * T::from_f64(TAU / 360.0);
}
/// Converts radians to degrees for a scalar.
pub fn degrees_from_radians<T: Scalar>(radians: T) -> T {
    return radians * T::from_f64(360.0 / TAU);
}
/// Converts degrees to radians for a vector.
pub fn radians_vector<T: Scalar, const N: usize>(degrees: Vector<T, N>) -> Vector<T, N> {
    let mut out = [T::ZERO; N];
    let factor: T = T::from_f64(TAU / 360.0);
    for i in 0..N {
        out[i] = degrees.data[i] * factor;
    }
    return Vector::new(out);
}
/// Converts radians to degrees for a vector.
pub fn degrees_vector<T: Scalar, const N: usize>(radians: Vector<T, N>) -> Vector<T, N> {
    let mut out = [T::ZERO; N];
    let factor: T = T::from_f64(360.0 / TAU);
    for i in 0..N {
        out[i] = radians.data[i] * factor;
    }
    return Vector::new(out);
}
/// Normalizes a scalar to its sign (`x / abs(x)`).
pub fn normalize_scalar<T: Scalar>(x: T) -> T {
    return x / x.abs();
}
/// Normalizes a vector to unit length.
pub fn normalize_vector<T: Scalar, const N: usize>(v: Vector<T, N>) -> Vector<T, N> {
    return normalize(v);
}
/// Dot product of two vectors.
pub fn dot<T: Scalar, const N: usize>(a: Vector<T, N>, b: Vector<T, N>) -> T {
    return crate::general::dot(a, b);
}
/// Length of a vector.
pub fn length<T: Scalar, const N: usize>(v: Vector<T, N>) -> T {
    return crate::general::length(v);
}
/// Cross product of two 3D vectors.
pub fn cross<T: Scalar>(a: Vector<T, 3>, b: Vector<T, 3>) -> Vector<T, 3> {
    return crate::general::cross(a, b);
}
/// Refracts `i` through normal `n` with ratio `eta`, returning zero on TIR.
pub fn refract<T: Scalar, const N: usize>(
    i: Vector<T, N>,
    n: Vector<T, N>,
    eta: T,
) -> Vector<T, N> {
    let cosi: T = crate::general::dot(-i, n);
    let cost2: T = T::ONE - eta * eta * (T::ONE - cosi * cosi);
    let t: Vector<T, N> = i * eta + n * (eta * cosi - cost2.abs().sqrt());
    let gate: T = if cost2 >= T::ZERO { T::ONE } else { T::ZERO };
    return t * gate;
}
/// Normalized quaternion linear interpolation on the shortest path.
pub fn nlerp<T: Scalar>(a: Quaternion<T>, b: Quaternion<T>, t: T) -> Quaternion<T> {
    return crate::specific::quaternion_nlerp(a, b, t);
}
/// 4x4 float orientation matrix rotating `up` onto `normal`.
pub fn mat4_orientation(normal: vec3, up: vec3) -> mat4 {
    return matrix4_orientation(normal, up);
}
/// 4x4 double orientation matrix rotating `up` onto `normal`.
pub fn dmat4_orientation(normal: dvec3, up: dvec3) -> dmat4 {
    return matrix4_orientation(normal, up);
}
/// Converts a `dvec4` to a `vec4` by narrowing each component.
pub fn vec4_from_dvec4(v: dvec4) -> vec4 {
    let mut out = [0.0f32; 4];
    for i in 0..4 {
        out[i] = v.data[i] as f32;
    }
    return Vector::new(out);
}
/// Converts a `dvec3` to a `vec3` by narrowing each component.
pub fn vec3_from_dvec3(v: dvec3) -> vec3 {
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        out[i] = v.data[i] as f32;
    }
    return Vector::new(out);
}
/// Converts a `dvec2` to a `vec2` by narrowing each component.
pub fn vec2_from_dvec2(v: dvec2) -> vec2 {
    let mut out = [0.0f32; 2];
    for i in 0..2 {
        out[i] = v.data[i] as f32;
    }
    return Vector::new(out);
}
/// Converts a `vec4` to a `dvec4` by widening each component.
pub fn dvec4_from_vec4(v: vec4) -> dvec4 {
    let mut out = [0.0f64; 4];
    for i in 0..4 {
        out[i] = v.data[i] as f64;
    }
    return Vector::new(out);
}
/// Constructs a `dmat4` from a translation vector.
pub fn dmat4_translate(v: dvec3) -> dmat4 {
    return matrix4_translate(v);
}
/// Constructs a `mat4` from a translation vector.
pub fn mat4_translate(v: vec3) -> mat4 {
    return matrix4_translate(v);
}
