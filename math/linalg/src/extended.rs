//! Component-wise math helpers and vector extended procedures.
//! The scalar helpers generic over [`Scalar`]; vector element-wise versions follow each helper with a `_vector` suffix (or are provided inside the glsl/hlsl modules where those packages define their own overload sets).

use crate::general::{DEG_PER_RAD, RAD_PER_DEG};
use crate::scalar::Scalar;
use crate::types::*;

/// Converts an angle in degrees to radians.
pub fn to_radians<T: Scalar>(degrees: T) -> T {
    return degrees * T::from_f64(RAD_PER_DEG);
}

/// Converts an angle in radians to degrees.
pub fn to_degrees<T: Scalar>(radians: T) -> T {
    return radians * T::from_f64(DEG_PER_RAD);
}

/// Component-wise minimum of two scalars.
pub fn min_scalar<T: Scalar>(a: T, b: T) -> T {
    if a < b {
        return a;
    }
    return b;
}

/// Minimum of three scalars.
pub fn min_triple<T: Scalar>(a: T, b: T, c: T) -> T {
    return min_scalar(a, min_scalar(b, c));
}

/// Component-wise maximum of two scalars.
pub fn max_scalar<T: Scalar>(a: T, b: T) -> T {
    if a > b {
        return a;
    }
    return b;
}

/// Maximum of three scalars.
pub fn max_triple<T: Scalar>(a: T, b: T, c: T) -> T {
    return max_scalar(a, max_scalar(b, c));
}

/// Minimum of two values (`min` overload for scalars).
pub fn min<T: Scalar>(a: T, b: T) -> T {
    return min_scalar(a, b);
}

/// Maximum of two values (`max` overload for scalars).
pub fn max<T: Scalar>(a: T, b: T) -> T {
    return max_scalar(a, b);
}

/// Absolute value.
pub fn abs<T: Scalar>(a: T) -> T {
    return a.abs();
}

/// Component-wise sign: `-1`, `0`, or `1` (NaN maps to zero).
pub fn sign<T: Scalar>(a: T) -> T {
    if a > T::ZERO {
        return T::ONE;
    }
    if a < T::ZERO {
        return -T::ONE;
    }
    return T::ZERO;
}

/// Clamps `x` between `a` and `b`.
pub fn clamp<T: Scalar>(x: T, a: T, b: T) -> T {
    if x < a {
        return a;
    }
    if x > b {
        return b;
    }
    return x;
}

/// Clamps `x` to `[0, 1]`.
pub fn saturate<T: Scalar>(x: T) -> T {
    return clamp(x, T::ZERO, T::ONE);
}

/// Linear interpolation `a*(1-t) + b*t`.
pub fn lerp<T: Scalar>(a: T, b: T, t: T) -> T {
    return a * (T::ONE - t) + b * t;
}

/// Synonym for [`lerp`].
pub fn mix<T: Scalar>(a: T, b: T, t: T) -> T {
    return a * (T::ONE - t) + b * t;
}

/// Inverse of lerp: maps `x` back to the interpolation parameter.
pub fn unlerp<T: Scalar>(a: T, b: T, x: T) -> T {
    return (x - a) / (b - a);
}

/// Step function returning 0 below `edge` and 1 at or above it.
pub fn step<T: Scalar>(edge: T, x: T) -> T {
    if x < edge {
        return T::ZERO;
    }
    return T::ONE;
}

/// Smooth Hermite step over `[e0, e1]`.
pub fn smoothstep<T: Scalar>(e0: T, e1: T, x: T) -> T {
    let t: T = saturate(unlerp(e0, e1, x));
    let three: T = T::from_f64(3.0);
    let two: T = T::from_f64(2.0);
    return t * t * (three - two * t);
}

/// Smoother quintic step over `[e0, e1]`.
pub fn smootherstep<T: Scalar>(e0: T, e1: T, x: T) -> T {
    let t: T = saturate(unlerp(e0, e1, x));
    let six: T = T::from_f64(6.0);
    let ten: T = T::from_f64(10.0);
    let fifteen: T = T::from_f64(15.0);
    return t * t * t * (t * (six * t - fifteen) + ten);
}

/// Square root.
pub fn sqrt<T: Scalar>(x: T) -> T {
    return x.sqrt();
}

/// Reciprocal square root.
pub fn inverse_sqrt<T: Scalar>(x: T) -> T {
    return T::ONE / x.sqrt();
}

/// Cosine.
pub fn cos<T: Scalar>(x: T) -> T {
    return x.cos();
}

/// Sine.
pub fn sin<T: Scalar>(x: T) -> T {
    return x.sin();
}

/// Tangent.
pub fn tan<T: Scalar>(x: T) -> T {
    return x.tan();
}

/// Arc cosine.
pub fn acos<T: Scalar>(x: T) -> T {
    return x.acos();
}

/// Arc sine.
pub fn asin<T: Scalar>(x: T) -> T {
    return x.asin();
}

/// Arc tangent.
pub fn atan<T: Scalar>(x: T) -> T {
    return x.atan();
}

/// Two-argument arc tangent.
pub fn atan2<T: Scalar>(y: T, x: T) -> T {
    return y.atan2(x);
}

/// Natural logarithm.
pub fn ln<T: Scalar>(x: T) -> T {
    return x.ln();
}

/// Base-2 logarithm.
pub fn log2<T: Scalar>(x: T) -> T {
    return x.log2();
}

/// Base-10 logarithm.
pub fn log10<T: Scalar>(x: T) -> T {
    return x.log10();
}

/// Logarithm of `x` in base `b`.
pub fn log<T: Scalar>(x: T, b: T) -> T {
    return x.ln() / b.ln();
}

/// Exponential `e^x`.
pub fn exp<T: Scalar>(x: T) -> T {
    return x.exp();
}

/// Exponential base 2.
pub fn exp2<T: Scalar>(x: T) -> T {
    return T::from_f64(2.0).powf(x);
}

/// Exponential base 10.
pub fn exp10<T: Scalar>(x: T) -> T {
    return T::from_f64(10.0).powf(x);
}

/// General power.
pub fn pow<T: Scalar>(x: T, exponent: T) -> T {
    return x.powf(exponent);
}

/// Ceiling.
pub fn ceil<T: Scalar>(x: T) -> T {
    return x.ceil();
}

/// Floor.
pub fn floor<T: Scalar>(x: T) -> T {
    return x.floor();
}

/// Round to nearest integer (ties away from zero).
pub fn round<T: Scalar>(x: T) -> T {
    return x.round();
}

/// Truncate toward zero.
pub fn trunc<T: Scalar>(x: T) -> T {
    return x.trunc();
}

/// Fractional part `x - floor(x)`.
pub fn fract<T: Scalar>(x: T) -> T {
    return x - x.floor();
}

/// Floored modulo `x - floor(x / m) * m`.
pub fn modulo<T: Scalar>(x: T, m: T) -> T {
    return x - (x / m).floor() * m;
}

/// Orients normal `n` against incident vector `i`.
pub fn face_forward<T: Scalar, const N: usize>(
    n: Vector<T, N>,
    i: Vector<T, N>,
    n_ref: Vector<T, N>,
) -> Vector<T, N> {
    if crate::general::dot(n_ref, i) < T::ZERO {
        return n;
    }
    return -n;
}

/// Distance between two points.
pub fn distance<T: Scalar, const N: usize>(p0: Vector<T, N>, p1: Vector<T, N>) -> T {
    return crate::general::length(p1 - p0);
}

/// Reflects incident vector `i` around normal `n`.
pub fn reflect<T: Scalar, const N: usize>(i: Vector<T, N>, n: Vector<T, N>) -> Vector<T, N> {
    let b: Vector<T, N> = n * (T::from_f64(2.0) * crate::general::dot(n, i));
    return i - b;
}

/// Refracts incident vector `i` through normal `n` with index ratio `eta`.
/// Returns the zero vector when total internal reflection occurs.
pub fn refract<T: Scalar, const N: usize>(
    i: Vector<T, N>,
    normal: Vector<T, N>,
    eta: T,
) -> Vector<T, N> {
    let dv: T = crate::general::dot(normal, i);
    let k: T = T::ONE - eta * eta * (T::ONE - dv * dv);
    let a: Vector<T, N> = i * eta;
    let b: Vector<T, N> = normal * (eta * dv + k.abs().sqrt());
    let gate: T = if k >= T::ZERO { T::ONE } else { T::ZERO };
    return (a - b) * gate;
}

/// Whether a scalar is NaN.
pub fn is_nan<T: Scalar>(x: T) -> bool {
    return x.is_nan();
}

/// Whether a scalar is infinite.
pub fn is_inf<T: Scalar>(x: T) -> bool {
    return x.is_infinite();
}

/// Whether any element of a boolean array is true.
pub fn any<const N: usize>(x: [bool; N]) -> bool {
    for i in 0..N {
        if x[i] {
            return true;
        }
    }
    return false;
}

/// Whether every element of a boolean array is true.
pub fn all<const N: usize>(x: [bool; N]) -> bool {
    for i in 0..N {
        if !x[i] {
            return false;
        }
    }
    return true;
}

/// Logical negation of a boolean array.
pub fn logical_not<const N: usize>(x: [bool; N]) -> [bool; N] {
    let mut out = [false; N];
    for i in 0..N {
        out[i] = !x[i];
    }
    return out;
}
