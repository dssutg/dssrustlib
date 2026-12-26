//! Generic helpers cover all three floating element types; bit-cast helpers are concrete because they depend on the element width.

use crate::general::*;
use crate::scalar::{f16, Scalar};
use crate::types::*;

pub use crate::general::{E, LN10, LN2, PI, SQRT_FIVE, SQRT_THREE, SQRT_TWO, TAU};

/// Small epsilon for HLSL float comparisons.
pub const FLOAT_EPSILON: f64 = 1e-7;
/// Small epsilon for HLSL double comparisons.
pub const DOUBLE_EPSILON: f64 = 1e-15;

/// HLSL `half` scalar alias.
pub type half = f16;
/// HLSL `float` scalar alias.
pub type float = f32;
/// HLSL `double` scalar alias.
pub type double = f64;
/// HLSL `int` scalar alias.
pub type int = i32;
/// HLSL `uint` scalar alias.
pub type uint = u32;

/// HLSL `half2` vector alias.
pub type half2 = Vector<half, 2>;
/// HLSL `half3` vector alias.
pub type half3 = Vector<half, 3>;
/// HLSL `half4` vector alias.
pub type half4 = Vector<half, 4>;
/// HLSL `float2` vector alias.
pub type float2 = Vector<float, 2>;
/// HLSL `float3` vector alias.
pub type float3 = Vector<float, 3>;
/// HLSL `float4` vector alias.
pub type float4 = Vector<float, 4>;
/// HLSL `double2` vector alias.
pub type double2 = Vector<double, 2>;
/// HLSL `double3` vector alias.
pub type double3 = Vector<double, 3>;
/// HLSL `double4` vector alias.
pub type double4 = Vector<double, 4>;
/// HLSL `int2` vector alias.
pub type int2 = Vector<int, 2>;
/// HLSL `int3` vector alias.
pub type int3 = Vector<int, 3>;
/// HLSL `int4` vector alias.
pub type int4 = Vector<int, 4>;
/// HLSL `uint2` vector alias.
pub type uint2 = Vector<uint, 2>;
/// HLSL `uint3` vector alias.
pub type uint3 = Vector<uint, 3>;
/// HLSL `uint4` vector alias.
pub type uint4 = Vector<uint, 4>;
/// HLSL `bool2` boolean vector alias.
pub type bool2 = [bool; 2];
/// HLSL `bool3` boolean vector alias.
pub type bool3 = [bool; 3];
/// HLSL `bool4` boolean vector alias.
pub type bool4 = [bool; 4];
/// HLSL `half1x1` matrix alias.
pub type half1x1 = Matrix<half, 1, 1>;
/// HLSL `half1x2` matrix alias.
pub type half1x2 = Matrix<half, 1, 2>;
/// HLSL `half1x3` matrix alias.
pub type half1x3 = Matrix<half, 1, 3>;
/// HLSL `half1x4` matrix alias.
pub type half1x4 = Matrix<half, 1, 4>;
/// HLSL `half2x1` matrix alias.
pub type half2x1 = Matrix<half, 2, 1>;
/// HLSL `half2x2` matrix alias.
pub type half2x2 = Matrix<half, 2, 2>;
/// HLSL `half2x3` matrix alias.
pub type half2x3 = Matrix<half, 2, 3>;
/// HLSL `half2x4` matrix alias.
pub type half2x4 = Matrix<half, 2, 4>;
/// HLSL `half3x1` matrix alias.
pub type half3x1 = Matrix<half, 3, 1>;
/// HLSL `half3x2` matrix alias.
pub type half3x2 = Matrix<half, 3, 2>;
/// HLSL `half3x3` matrix alias.
pub type half3x3 = Matrix<half, 3, 3>;
/// HLSL `half3x4` matrix alias.
pub type half3x4 = Matrix<half, 3, 4>;
/// HLSL `half4x1` matrix alias.
pub type half4x1 = Matrix<half, 4, 1>;
/// HLSL `half4x2` matrix alias.
pub type half4x2 = Matrix<half, 4, 2>;
/// HLSL `half4x3` matrix alias.
pub type half4x3 = Matrix<half, 4, 3>;
/// HLSL `half4x4` matrix alias.
pub type half4x4 = Matrix<half, 4, 4>;
/// HLSL `float1x1` matrix alias.
pub type float1x1 = Matrix<float, 1, 1>;
/// HLSL `float1x2` matrix alias.
pub type float1x2 = Matrix<float, 1, 2>;
/// HLSL `float1x3` matrix alias.
pub type float1x3 = Matrix<float, 1, 3>;
/// HLSL `float1x4` matrix alias.
pub type float1x4 = Matrix<float, 1, 4>;
/// HLSL `float2x1` matrix alias.
pub type float2x1 = Matrix<float, 2, 1>;
/// HLSL `float2x2` matrix alias.
pub type float2x2 = Matrix<float, 2, 2>;
/// HLSL `float2x3` matrix alias.
pub type float2x3 = Matrix<float, 2, 3>;
/// HLSL `float2x4` matrix alias.
pub type float2x4 = Matrix<float, 2, 4>;
/// HLSL `float3x1` matrix alias.
pub type float3x1 = Matrix<float, 3, 1>;
/// HLSL `float3x2` matrix alias.
pub type float3x2 = Matrix<float, 3, 2>;
/// HLSL `float3x3` matrix alias.
pub type float3x3 = Matrix<float, 3, 3>;
/// HLSL `float3x4` matrix alias.
pub type float3x4 = Matrix<float, 3, 4>;
/// HLSL `float4x1` matrix alias.
pub type float4x1 = Matrix<float, 4, 1>;
/// HLSL `float4x2` matrix alias.
pub type float4x2 = Matrix<float, 4, 2>;
/// HLSL `float4x3` matrix alias.
pub type float4x3 = Matrix<float, 4, 3>;
/// HLSL `float4x4` matrix alias.
pub type float4x4 = Matrix<float, 4, 4>;
/// HLSL `double1x1` matrix alias.
pub type double1x1 = Matrix<double, 1, 1>;
/// HLSL `double1x2` matrix alias.
pub type double1x2 = Matrix<double, 1, 2>;
/// HLSL `double1x3` matrix alias.
pub type double1x3 = Matrix<double, 1, 3>;
/// HLSL `double1x4` matrix alias.
pub type double1x4 = Matrix<double, 1, 4>;
/// HLSL `double2x1` matrix alias.
pub type double2x1 = Matrix<double, 2, 1>;
/// HLSL `double2x2` matrix alias.
pub type double2x2 = Matrix<double, 2, 2>;
/// HLSL `double2x3` matrix alias.
pub type double2x3 = Matrix<double, 2, 3>;
/// HLSL `double2x4` matrix alias.
pub type double2x4 = Matrix<double, 2, 4>;
/// HLSL `double3x1` matrix alias.
pub type double3x1 = Matrix<double, 3, 1>;
/// HLSL `double3x2` matrix alias.
pub type double3x2 = Matrix<double, 3, 2>;
/// HLSL `double3x3` matrix alias.
pub type double3x3 = Matrix<double, 3, 3>;
/// HLSL `double3x4` matrix alias.
pub type double3x4 = Matrix<double, 3, 4>;
/// HLSL `double4x1` matrix alias.
pub type double4x1 = Matrix<double, 4, 1>;
/// HLSL `double4x2` matrix alias.
pub type double4x2 = Matrix<double, 4, 2>;
/// HLSL `double4x3` matrix alias.
pub type double4x3 = Matrix<double, 4, 3>;
/// HLSL `double4x4` matrix alias.
pub type double4x4 = Matrix<double, 4, 4>;
/// HLSL `int1x1` matrix alias.
pub type int1x1 = Matrix<int, 1, 1>;
/// HLSL `int1x2` matrix alias.
pub type int1x2 = Matrix<int, 1, 2>;
/// HLSL `int1x3` matrix alias.
pub type int1x3 = Matrix<int, 1, 3>;
/// HLSL `int1x4` matrix alias.
pub type int1x4 = Matrix<int, 1, 4>;
/// HLSL `int2x1` matrix alias.
pub type int2x1 = Matrix<int, 2, 1>;
/// HLSL `int2x2` matrix alias.
pub type int2x2 = Matrix<int, 2, 2>;
/// HLSL `int2x3` matrix alias.
pub type int2x3 = Matrix<int, 2, 3>;
/// HLSL `int2x4` matrix alias.
pub type int2x4 = Matrix<int, 2, 4>;
/// HLSL `int3x1` matrix alias.
pub type int3x1 = Matrix<int, 3, 1>;
/// HLSL `int3x2` matrix alias.
pub type int3x2 = Matrix<int, 3, 2>;
/// HLSL `int3x3` matrix alias.
pub type int3x3 = Matrix<int, 3, 3>;
/// HLSL `int3x4` matrix alias.
pub type int3x4 = Matrix<int, 3, 4>;
/// HLSL `int4x1` matrix alias.
pub type int4x1 = Matrix<int, 4, 1>;
/// HLSL `int4x2` matrix alias.
pub type int4x2 = Matrix<int, 4, 2>;
/// HLSL `int4x3` matrix alias.
pub type int4x3 = Matrix<int, 4, 3>;
/// HLSL `int4x4` matrix alias.
pub type int4x4 = Matrix<int, 4, 4>;

/// HLSL `frac` for a scalar: fractional part clamped below one.
pub fn frac<T: Scalar>(x: T) -> T {
    let mut r: T = x - x.floor();
    if r >= T::ONE {
        r = T::ONE - T::from_f64(0.5 * T::epsilon());
    }
    return r;
}

/// HLSL `frac` for a vector.
pub fn frac_vector<T: Scalar, const N: usize>(x: Vector<T, N>) -> Vector<T, N> {
    let mut out = [T::ZERO; N];
    for i in 0..N {
        out[i] = frac(x.data[i]);
    }
    return Vector::new(out);
}

/// HLSL `round` for a scalar: nearest integer, ties to even.
pub fn round<T: Scalar>(x: T) -> T {
    return x.round_even();
}

/// HLSL `round` for a vector.
pub fn round_vector<T: Scalar, const N: usize>(x: Vector<T, N>) -> Vector<T, N> {
    let mut out = [T::ZERO; N];
    for i in 0..N {
        out[i] = round(x.data[i]);
    }
    return Vector::new(out);
}

/// Converts radians to degrees for a scalar.
pub fn degrees<T: Scalar>(radians: T) -> T {
    return radians * T::from_f64(360.0 / TAU);
}

/// Converts degrees to radians for a scalar.
pub fn radians<T: Scalar>(degrees: T) -> T {
    return degrees * T::from_f64(TAU / 360.0);
}

/// Converts radians to degrees for a vector.
pub fn degrees_vector<T: Scalar, const N: usize>(radians_in: Vector<T, N>) -> Vector<T, N> {
    let mut out = [T::ZERO; N];
    let factor: T = T::from_f64(360.0 / TAU);
    for i in 0..N {
        out[i] = radians_in.data[i] * factor;
    }
    return Vector::new(out);
}

/// Converts degrees to radians for a vector.
pub fn radians_vector<T: Scalar, const N: usize>(degrees_in: Vector<T, N>) -> Vector<T, N> {
    let mut out = [T::ZERO; N];
    let factor: T = T::from_f64(TAU / 360.0);
    for i in 0..N {
        out[i] = degrees_in.data[i] * factor;
    }
    return Vector::new(out);
}

/// HLSL `lerp` for three vectors.
pub fn lerp<T: Scalar, const N: usize>(
    x: Vector<T, N>,
    y: Vector<T, N>,
    t: Vector<T, N>,
) -> Vector<T, N> {
    let mut out = [T::ZERO; N];
    for i in 0..N {
        out[i] = x.data[i] * (T::ONE - t.data[i]) + y.data[i] * t.data[i];
    }
    return Vector::new(out);
}

/// HLSL `normalize` for a scalar (`x / abs(x)`).
pub fn normalize_scalar<T: Scalar>(x: T) -> T {
    return x / x.abs();
}

/// HLSL `normalize` for a vector.
pub fn normalize_vector<T: Scalar, const N: usize>(v: Vector<T, N>) -> Vector<T, N> {
    return normalize(v);
}

/// Dot product of two vectors.
pub fn dot<T: Scalar, const N: usize>(a: Vector<T, N>, b: Vector<T, N>) -> T {
    return crate::general::dot(a, b);
}

/// Euclidean length of a vector.
pub fn length<T: Scalar, const N: usize>(v: Vector<T, N>) -> T {
    return crate::general::length(v);
}

/// HLSL `refract` for vectors, returning zero under total internal reflection.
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

/// HLSL `isinf` for a scalar: true for positive or negative infinity.
pub fn isinf_scalar<T: Scalar>(x: T) -> bool {
    return x != T::ZERO && (x * T::from_f64(0.5)) == x;
}

/// HLSL `isinf` for a vector; returns a boolean array.
pub fn isinf_vector<T: Scalar, const N: usize>(x: Vector<T, N>) -> [bool; N] {
    let mut out = [false; N];
    for i in 0..N {
        out[i] = isinf_scalar(x.data[i]);
    }
    return out;
}

/// HLSL `isfinite` for a scalar.
pub fn isfinite_scalar<T: Scalar>(x: T) -> bool {
    return x.is_finite();
}

/// HLSL `isfinite` for a vector; returns a boolean array.
pub fn isfinite_vector<T: Scalar, const N: usize>(x: Vector<T, N>) -> [bool; N] {
    let mut out = [false; N];
    for i in 0..N {
        out[i] = isfinite_scalar(x.data[i]);
    }
    return out;
}

/// HLSL `isnan` for a scalar.
pub fn isnan_scalar<T: Scalar>(x: T) -> bool {
    return x.is_nan();
}

/// HLSL `sign` for a floating scalar, returning `int`.
pub fn sign_scalar<T: Scalar>(x: T) -> i32 {
    if x > T::ZERO {
        return 1;
    }
    if x < T::ZERO {
        return -1;
    }
    return 0;
}

/// HLSL `sign` for an integer scalar, returning `int`.
pub fn sign_int_scalar(x: i32) -> i32 {
    if x > 0 {
        return 1;
    }
    if x < 0 {
        return -1;
    }
    return 0;
}

/// HLSL `sign` for an unsigned scalar, returning `int`.
pub fn sign_uint_scalar(x: u32) -> i32 {
    if x > 0 {
        return 1;
    }
    return 0;
}

/// HLSL `sign` for a floating vector, returning an `int` vector.
pub fn sign_vector<T: Scalar, const N: usize>(x: Vector<T, N>) -> Vector<i32, N> {
    let mut out = [0i32; N];
    for i in 0..N {
        out[i] = sign_scalar(x.data[i]);
    }
    return Vector::from_array(out);
}

/// HLSL `sign` for an unsigned integer vector.
pub fn sign_uint_vector<const N: usize>(x: Vector<u32, N>) -> Vector<i32, N> {
    let mut out = [0i32; N];
    for i in 0..N {
        if x.data[i] > 0 {
            out[i] = 1;
        }
    }
    return Vector::from_array(out);
}

/// HLSL `all` over a boolean vector.
pub fn all<const N: usize>(v: [bool; N]) -> bool {
    for i in 0..N {
        if !v[i] {
            return false;
        }
    }
    return true;
}

/// HLSL `any` over a boolean vector.
pub fn any<const N: usize>(v: [bool; N]) -> bool {
    for i in 0..N {
        if v[i] {
            return true;
        }
    }
    return false;
}

/// HLSL `not` over a boolean vector.
pub fn not<const N: usize>(v: [bool; N]) -> [bool; N] {
    let mut out = [false; N];
    for i in 0..N {
        out[i] = !v[i];
    }
    return out;
}

/// Reinterprets an `f32` bit pattern as `i32`.
pub fn asint_f32(v: f32) -> i32 {
    return v.to_bits() as i32;
}

/// Reinterprets an `f32` vector bit pattern as an `i32` vector.
pub fn asint_vec_f32<const N: usize>(v: Vector<f32, N>) -> Vector<i32, N> {
    let mut out = [0i32; N];
    for i in 0..N {
        out[i] = v.data[i].to_bits() as i32;
    }
    return Vector::from_array(out);
}

/// Reinterprets an `f32` matrix bit pattern as an `i32` matrix.
pub fn asint_mat_f32<const R: usize, const C: usize>(v: Matrix<f32, R, C>) -> Matrix<i32, R, C> {
    let mut out = [[0i32; C]; R];
    for r in 0..R {
        for c in 0..C {
            out[r][c] = v.m[r][c].to_bits() as i32;
        }
    }
    return Matrix::new(out);
}

/// Reinterprets an `f32` bit pattern as `u32`.
pub fn asuint_f32(v: f32) -> u32 {
    return v.to_bits();
}

/// Reinterprets an `i32` bit pattern as `u32`.
pub fn asuint_i32(v: i32) -> u32 {
    return v as u32;
}

/// Reinterprets an `f32` vector bit pattern as a `u32` vector.
pub fn asuint_vec_f32<const N: usize>(v: Vector<f32, N>) -> Vector<u32, N> {
    let mut out = [0u32; N];
    for i in 0..N {
        out[i] = v.data[i].to_bits();
    }
    return Vector::from_array(out);
}

/// Reinterprets an `i32` vector bit pattern as a `u32` vector.
pub fn asuint_vec_i32<const N: usize>(v: Vector<i32, N>) -> Vector<u32, N> {
    let mut out = [0u32; N];
    for i in 0..N {
        out[i] = v.data[i] as u32;
    }
    return Vector::from_array(out);
}

/// Reinterprets a `u32` bit pattern as `i32`.
pub fn asint_u32(v: u32) -> i32 {
    return v as i32;
}

/// Reinterprets a `u32` bit pattern as `f32`.
pub fn asfloat_u32(v: u32) -> f32 {
    return f32::from_bits(v);
}

/// Reinterprets an `i32` bit pattern as `f32`.
pub fn asfloat_i32(v: i32) -> f32 {
    return f32::from_bits(v as u32);
}

/// Reinterprets an `i32` vector bit pattern as an `f32` vector.
pub fn asfloat_vec_i32<const N: usize>(v: Vector<i32, N>) -> Vector<f32, N> {
    let mut out = [0.0f32; N];
    for i in 0..N {
        out[i] = f32::from_bits(v.data[i] as u32);
    }
    return Vector::new(out);
}

/// Reinterprets a `u32` vector bit pattern as an `f32` vector.
pub fn asfloat_vec_u32<const N: usize>(v: Vector<u32, N>) -> Vector<f32, N> {
    let mut out = [0.0f32; N];
    for i in 0..N {
        out[i] = f32::from_bits(v.data[i]);
    }
    return Vector::new(out);
}

/// Reinterprets an `i32` matrix bit pattern as an `f32` matrix.
pub fn asfloat_mat_i32<const R: usize, const C: usize>(v: Matrix<i32, R, C>) -> Matrix<f32, R, C> {
    let mut out = [[0.0f32; C]; R];
    for r in 0..R {
        for c in 0..C {
            out[r][c] = f32::from_bits(v.m[r][c] as u32);
        }
    }
    return Matrix::new(out);
}

/// Splits an `f64` into little-endian `(low, high)` `u32` bit halves.
pub fn asuint_f64(v: f64) -> (u32, u32) {
    let bits: u64 = v.to_bits();
    return ((bits & 0xffff_ffff) as u32, (bits >> 32) as u32);
}

/// Joins `(low, high)` `u32` bit halves into an `f64`.
pub fn asdouble_u32(lo: u32, hi: u32) -> f64 {
    return f64::from_bits(((hi as u64) << 32) | (lo as u64));
}

/// Splits each `f64` of a vector into low and high `u32` vectors.
pub fn asuint_f64x2(v: Vector<f64, 2>) -> (Vector<u32, 2>, Vector<u32, 2>) {
    let mut lo = [0u32; 2];
    let mut hi = [0u32; 2];
    for i in 0..2 {
        let bits: u64 = v.data[i].to_bits();
        lo[i] = (bits & 0xffff_ffff) as u32;
        hi[i] = (bits >> 32) as u32;
    }
    return (Vector::from_array(lo), Vector::from_array(hi));
}

/// Joins low and high `u32` vectors into an `f64` vector.
pub fn asdouble_u32x2(lo: Vector<u32, 2>, hi: Vector<u32, 2>) -> Vector<f64, 2> {
    let mut out = [0.0f64; 2];
    for i in 0..2 {
        let bits: u64 = ((hi.data[i] as u64) << 32) | (lo.data[i] as u64);
        out[i] = f64::from_bits(bits);
    }
    return Vector::new(out);
}

///
pub fn half_from_f64(v: f64) -> half {
    return half::from_f64(v);
}

/// Constructs a `float` from an `f64`.
pub fn float_from_f64(v: f64) -> float {
    return v as f32;
}
