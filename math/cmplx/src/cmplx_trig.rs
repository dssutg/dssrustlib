//! Complex trigonometric and hyperbolic functions.

use crate::cmplx::inf_complex128;
use crate::types::{complex128, complex32, complex64, Complex};

/// Sine of a `complex32`.
pub fn sin_complex32(x: complex32) -> complex32 {
    return complex32::from_complex128(sin_complex128(x.to_complex128()));
}

/// Sine of a `complex64`.
pub fn sin_complex64(x: complex64) -> complex64 {
    return complex64::from_complex128(sin_complex128(x.to_complex128()));
}

/// Sine of a `complex128`.
pub fn sin_complex128(x: complex128) -> complex128 {
    let w = sinh_complex128(complex128::new(-x.imag, x.real));
    return complex128::new(w.imag, -w.real);
}

/// Cosine of a `complex32`.
pub fn cos_complex32(x: complex32) -> complex32 {
    return complex32::from_complex128(cos_complex128(x.to_complex128()));
}

/// Cosine of a `complex64`.
pub fn cos_complex64(x: complex64) -> complex64 {
    return complex64::from_complex128(cos_complex128(x.to_complex128()));
}

/// Cosine of a `complex128`.
pub fn cos_complex128(x: complex128) -> complex128 {
    return cosh_complex128(complex128::new(-x.imag, x.real));
}

/// Hyperbolic sine of a `complex32`.
pub fn sinh_complex32(x: complex32) -> complex32 {
    return complex32::from_complex128(sinh_complex128(x.to_complex128()));
}

/// Hyperbolic sine of a `complex64`.
pub fn sinh_complex64(x: complex64) -> complex64 {
    return complex64::from_complex128(sinh_complex128(x.to_complex128()));
}

/// Hyperbolic sine of a `complex128`.
pub fn sinh_complex128(x: complex128) -> complex128 {
    let re = x.real;
    let im = x.imag;
    if re == 0.0 && (im.is_infinite() || im.is_nan()) {
        return complex128::new(re, f64::NAN);
    }
    if re.is_infinite() {
        if im == 0.0 {
            return complex128::new(re, im);
        }
        if im.is_infinite() || im.is_nan() {
            return complex128::new(re, f64::NAN);
        }
    } else if im == 0.0 && re.is_nan() {
        return complex128::new(f64::NAN, im);
    }
    if x.imag == 0.0 {
        return complex128::new(x.real.sinh(), x.imag);
    }
    let sc = x.imag.sin_cos();
    let s = sc.0;
    let c = sc.1;
    if x.real.abs() > 709.0 {
        let h = (0.5 * x.real.abs()).exp();
        let v = 0.5 * h;
        return complex128::new(1.0f64.copysign(x.real) * ((v * c) * h), (v * s) * h);
    }
    let shch = _sinhcosh_f64(x.real);
    let sh = shch.0;
    let ch = shch.1;
    return complex128::new(c * sh, s * ch);
}

/// Hyperbolic cosine of a `complex32`.
pub fn cosh_complex32(x: complex32) -> complex32 {
    return complex32::from_complex128(cosh_complex128(x.to_complex128()));
}

/// Hyperbolic cosine of a `complex64`.
pub fn cosh_complex64(x: complex64) -> complex64 {
    return complex64::from_complex128(cosh_complex128(x.to_complex128()));
}

/// Hyperbolic cosine of a `complex128`.
pub fn cosh_complex128(x: complex128) -> complex128 {
    let re = x.real;
    let im = x.imag;
    if re == 0.0 && (im.is_infinite() || im.is_nan()) {
        return complex128::new(f64::NAN, re * 0.0f64.copysign(im));
    }
    if re.is_infinite() {
        if im == 0.0 {
            return complex128::new(f64::INFINITY, im * 0.0f64.copysign(re));
        }
        if im.is_infinite() || im.is_nan() {
            return complex128::new(f64::INFINITY, f64::NAN);
        }
    } else if im == 0.0 && re.is_nan() {
        return complex128::new(f64::NAN, im);
    }
    if x.imag == 0.0 {
        return complex128::new(x.real.cosh(), x.imag * 1.0f64.copysign(x.real));
    }
    let sc = x.imag.sin_cos();
    let s = sc.0;
    let c = sc.1;
    if x.real.abs() > 709.0 {
        let h = (0.5 * x.real.abs()).exp();
        let v = 0.5 * h;
        return complex128::new((v * c) * h, 1.0f64.copysign(x.real) * ((v * s) * h));
    }
    let shch = _sinhcosh_f64(x.real);
    let sh = shch.0;
    let ch = shch.1;
    return complex128::new(c * ch, s * sh);
}

/// Tangent of a `complex32`.
pub fn tan_complex32(x: complex32) -> complex32 {
    return complex32::from_complex128(tan_complex128(x.to_complex128()));
}

/// Tangent of a `complex64`.
pub fn tan_complex64(x: complex64) -> complex64 {
    return complex64::from_complex128(tan_complex128(x.to_complex128()));
}

/// Tangent of a `complex128`.
pub fn tan_complex128(x: complex128) -> complex128 {
    let w = tanh_complex128(complex128::new(-x.imag, x.real));
    return complex128::new(w.imag, -w.real);
}

/// Hyperbolic tangent of a `complex32`.
pub fn tanh_complex32(x: complex32) -> complex32 {
    return complex32::from_complex128(tanh_complex128(x.to_complex128()));
}

/// Hyperbolic tangent of a `complex64`.
pub fn tanh_complex64(x: complex64) -> complex64 {
    return complex64::from_complex128(tanh_complex128(x.to_complex128()));
}

/// Hyperbolic tangent of a `complex128`.
pub fn tanh_complex128(x: complex128) -> complex128 {
    let re = x.real;
    let im = x.imag;
    if re.is_infinite() {
        if im.is_infinite() || im.is_nan() {
            return complex128::new(1.0f64.copysign(re), 0.0f64.copysign(im));
        }
    } else if re.is_nan() || im.is_infinite() || im.is_nan() {
        if im == 0.0 {
            return x;
        }
        return complex128::new(f64::NAN, f64::NAN);
    }
    let sc = im.sin_cos();
    let s = sc.0;
    let c = sc.1;
    if re.abs() > 22.0 {
        let e = (-2.0 * re.abs()).exp();
        return complex128::new(1.0f64.copysign(re), 4.0 * s * c * e);
    }
    let shch = _sinhcosh_f64(re);
    let sh = shch.0;
    let ch = shch.1;
    let d = sh * sh + c * c;
    return complex128::new(sh * ch / d, s * c / d);
}

/// Cotangent of a `complex32`.
pub fn cot_complex32(x: complex32) -> complex32 {
    return complex32::from_complex128(cot_complex128(x.to_complex128()));
}

/// Cotangent of a `complex64`.
pub fn cot_complex64(x: complex64) -> complex64 {
    return complex64::from_complex128(cot_complex128(x.to_complex128()));
}

/// Cotangent of a `complex128`.
pub fn cot_complex128(x: complex128) -> complex128 {
    let w = _coth_f64(complex128::new(-x.imag, x.real));
    return complex128::new(-w.imag, w.real);
}

fn _coth_f64(x: complex128) -> complex128 {
    const NEAR_ZERO: f64 = 1.0 / ((1u64 << 27) as f64);
    let re = x.real;
    let im = x.imag;
    if re.is_infinite() {
        if im.is_infinite() || im.is_nan() {
            return complex128::new(1.0f64.copysign(re), 0.0f64.copysign(-im));
        }
    } else if re.is_nan() || im.is_infinite() || im.is_nan() {
        if im == 0.0 {
            return complex128::new(re, -im);
        }
        return complex128::new(f64::NAN, f64::NAN);
    }
    let p = re.abs().max(im.abs());
    if p < NEAR_ZERO {
        if p == 0.0 {
            return inf_complex128();
        }
        let a = re / p;
        let b = im / p;
        let d = p * (a * a + b * b);
        return complex128::new(a / d, -b / d);
    }
    let sc = im.sin_cos();
    let s = sc.0;
    let c = sc.1;
    if re.abs() > 22.0 {
        let e = (-2.0 * re.abs()).exp();
        return complex128::new(1.0f64.copysign(re), -4.0 * s * c * e);
    }
    let shch = _sinhcosh_f64(re);
    let sh = shch.0;
    let ch = shch.1;
    let d = sh * sh + s * s;
    return complex128::new(sh * ch / d, -s * c / d);
}

fn _sinhcosh_f64(x: f64) -> (f64, f64) {
    if x.abs() <= 0.5 {
        return (x.sinh(), x.cosh());
    }
    let mut e = x.exp();
    let ei = 0.5 / e;
    e *= 0.5;
    return (e - ei, e + ei);
}

/// Generic sine.
pub fn sin<T: Complex>(x: T) -> T {
    return T::from_complex128(sin_complex128(x.to_complex128()));
}

/// Generic cosine.
pub fn cos<T: Complex>(x: T) -> T {
    return T::from_complex128(cos_complex128(x.to_complex128()));
}

/// Generic tangent.
pub fn tan<T: Complex>(x: T) -> T {
    return T::from_complex128(tan_complex128(x.to_complex128()));
}

/// Generic cotangent.
pub fn cot<T: Complex>(x: T) -> T {
    return T::from_complex128(cot_complex128(x.to_complex128()));
}

/// Generic hyperbolic sine.
pub fn sinh<T: Complex>(x: T) -> T {
    return T::from_complex128(sinh_complex128(x.to_complex128()));
}

/// Generic hyperbolic cosine.
pub fn cosh<T: Complex>(x: T) -> T {
    return T::from_complex128(cosh_complex128(x.to_complex128()));
}

/// Generic hyperbolic tangent.
pub fn tanh<T: Complex>(x: T) -> T {
    return T::from_complex128(tanh_complex128(x.to_complex128()));
}
