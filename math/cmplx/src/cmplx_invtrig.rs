//! Complex inverse trigonometric and inverse hyperbolic functions.

use crate::cmplx::{_ln_abs_f64, nan_complex128};
use crate::types::{complex128, complex32, complex64, Complex};

/// Inverse cosine of a `complex32`.
pub fn acos_complex32(x: complex32) -> complex32 {
    return complex32::from_complex128(acos_complex128(x.to_complex128()));
}

/// Inverse cosine of a `complex64`.
pub fn acos_complex64(x: complex64) -> complex64 {
    return complex64::from_complex128(acos_complex128(x.to_complex128()));
}

/// Inverse cosine of a `complex128`.
pub fn acos_complex128(x: complex128) -> complex128 {
    let re = x.real;
    let im = x.imag;
    if re.is_infinite() || re.is_nan() || im.is_infinite() || im.is_nan() {
        let w = asin_complex128(x);
        return complex128::new(std::f64::consts::FRAC_PI_2 - w.real, -w.imag);
    }
    let core = _asin_core_f64(re.abs(), im.abs());
    let mut cr = core.1;
    let ci = core.2;
    if re.is_sign_negative() {
        cr = std::f64::consts::PI - cr;
    }
    return complex128::new(cr, -ci.copysign(im));
}

/// Inverse hyperbolic cosine of a `complex32`.
pub fn acosh_complex32(x: complex32) -> complex32 {
    return complex32::from_complex128(acosh_complex128(x.to_complex128()));
}

/// Inverse hyperbolic cosine of a `complex64`.
pub fn acosh_complex64(x: complex64) -> complex64 {
    return complex64::from_complex128(acosh_complex128(x.to_complex128()));
}

/// Inverse hyperbolic cosine of a `complex128`.
pub fn acosh_complex128(x: complex128) -> complex128 {
    if x == complex128::new(0.0, 0.0) {
        return complex128::new(0.0, std::f64::consts::FRAC_PI_2.copysign(x.imag));
    }
    if x.imag.is_nan() && !x.real.is_infinite() {
        return complex128::new(x.imag, x.imag);
    }
    let w = acos_complex128(x);
    return complex128::new(w.imag.abs(), w.real.copysign(x.imag));
}

/// Inverse sine of a `complex32`.
pub fn asin_complex32(x: complex32) -> complex32 {
    return complex32::from_complex128(asin_complex128(x.to_complex128()));
}

/// Inverse sine of a `complex64`.
pub fn asin_complex64(x: complex64) -> complex64 {
    return complex64::from_complex128(asin_complex128(x.to_complex128()));
}

/// Inverse sine of a `complex128`.
pub fn asin_complex128(x: complex128) -> complex128 {
    let re = x.real;
    let im = x.imag;
    if im == 0.0 && re.abs() <= 1.0 {
        return complex128::new(re.asin(), im);
    }
    if re == 0.0 && im.abs() <= 1.0 {
        return complex128::new(re, im.asinh());
    }
    if im.is_nan() {
        if re == 0.0 {
            return complex128::new(re, f64::NAN);
        }
        if re.is_infinite() {
            return complex128::new(f64::NAN, re);
        }
        return nan_complex128();
    }
    if im.is_infinite() {
        if re.is_nan() {
            return x;
        }
        if re.is_infinite() {
            return complex128::new(std::f64::consts::FRAC_PI_4.copysign(re), im);
        }
        return complex128::new(0.0f64.copysign(re), im);
    }
    if re.is_infinite() {
        return complex128::new(std::f64::consts::FRAC_PI_2.copysign(re), re.copysign(im));
    }
    let core = _asin_core_f64(re.abs(), im.abs());
    return complex128::new(core.0.copysign(re), core.2.copysign(im));
}

/// Inverse hyperbolic sine of a `complex32`.
pub fn asinh_complex32(x: complex32) -> complex32 {
    return complex32::from_complex128(asinh_complex128(x.to_complex128()));
}

/// Inverse hyperbolic sine of a `complex64`.
pub fn asinh_complex64(x: complex64) -> complex64 {
    return complex64::from_complex128(asinh_complex128(x.to_complex128()));
}

/// Inverse hyperbolic sine of a `complex128`.
pub fn asinh_complex128(x: complex128) -> complex128 {
    let re = x.real;
    let im = x.imag;
    if im == 0.0 && re.abs() <= 1.0 {
        return complex128::new(re.asinh(), im);
    }
    if re == 0.0 && im.abs() <= 1.0 {
        return complex128::new(re, im.asin());
    }
    if re.is_infinite() {
        if im.is_infinite() {
            return complex128::new(re, std::f64::consts::FRAC_PI_4.copysign(im));
        }
        if im.is_nan() {
            return x;
        }
        return complex128::new(re, 0.0f64.copysign(im));
    }
    if re.is_nan() {
        if im == 0.0 {
            return x;
        }
        if im.is_infinite() {
            return complex128::new(im, re);
        }
        return nan_complex128();
    }
    if im.is_infinite() {
        return complex128::new(im.copysign(re), std::f64::consts::FRAC_PI_2.copysign(im));
    }
    let core = _asin_core_f64(im.abs(), re.abs());
    return complex128::new(core.2.copysign(re), core.0.copysign(im));
}

/// Inverse tangent of a `complex32`.
pub fn atan_complex32(x: complex32) -> complex32 {
    return complex32::from_complex128(atan_complex128(x.to_complex128()));
}

/// Inverse tangent of a `complex64`.
pub fn atan_complex64(x: complex64) -> complex64 {
    return complex64::from_complex128(atan_complex128(x.to_complex128()));
}

/// Inverse tangent of a `complex128`.
pub fn atan_complex128(x: complex128) -> complex128 {
    let w = atanh_complex128(complex128::new(-x.imag, x.real));
    return complex128::new(w.imag, -w.real);
}

/// Inverse hyperbolic tangent of a `complex32`.
pub fn atanh_complex32(x: complex32) -> complex32 {
    return complex32::from_complex128(atanh_complex128(x.to_complex128()));
}

/// Inverse hyperbolic tangent of a `complex64`.
pub fn atanh_complex64(x: complex64) -> complex64 {
    return complex64::from_complex128(atanh_complex128(x.to_complex128()));
}

/// Inverse hyperbolic tangent of a `complex128`.
pub fn atanh_complex128(x: complex128) -> complex128 {
    let large = 2.0f64.powi(500);
    let tiny = 1.0 / large;
    let re = x.real;
    let im = x.imag;
    let ax = re.abs();
    let ay = im.abs();
    let rr: f64;
    let ri: f64;
    if ax.is_infinite() || ay.is_infinite() {
        rr = 0.0;
        if ay.is_nan() {
            ri = ay;
        } else {
            ri = std::f64::consts::FRAC_PI_2;
        }
    } else if ax.is_nan() || ay.is_nan() {
        if ax == 0.0 {
            rr = 0.0;
            ri = ay;
        } else {
            rr = f64::NAN;
            ri = f64::NAN;
        }
    } else if ax > large || ay > large {
        let p = ax.max(ay);
        let q = ax.min(ay) / p;
        rr = ((ax / p) / (1.0 + q * q)) / p;
        ri = std::f64::consts::FRAC_PI_2;
    } else {
        if ax == 1.0 && ay < tiny {
            rr = 0.5 * (std::f64::consts::LN_2 - ay.ln());
        } else {
            let d = (1.0 - ax) * (1.0 - ax) + ay * ay;
            rr = 0.25 * (4.0 * ax / d).ln_1p();
        }
        ri = 0.5 * (2.0 * ay).atan2((1.0 - ax) * (1.0 + ax) - ay * ay);
    }
    return complex128::new(rr.copysign(re), ri.copysign(im));
}

fn _asin_core_f64(x: f64, y: f64) -> (f64, f64, f64) {
    const A_CROSS: f64 = 1.5;
    const B_CROSS: f64 = 0.6417;
    let large = 2.0f64.powi(500);
    let near_zero = 1.0 / ((1u64 << 27) as f64);
    let tiny = 1.0 / 2.0f64.powi(511);

    if x > large || y > large {
        return (
            x.atan2(y),
            y.atan2(x),
            std::f64::consts::LN_2 + _ln_abs_f64(x, y),
        );
    }
    if x < near_zero && y < near_zero {
        return (x, std::f64::consts::FRAC_PI_2 - x, y);
    }

    let xp1 = x + 1.0;
    let xm1 = x - 1.0;
    let r = xp1.hypot(y);
    let s = xm1.hypot(y);
    let a = 0.5 * (r + s);
    let b = x / a;
    let y2 = y * y;

    let im: f64;
    if x < 1.0 && y < tiny {
        im = y / ((1.0 - x) * (1.0 + x)).sqrt();
    } else if a <= A_CROSS {
        let t: f64;
        if x < 1.0 {
            t = y2 / (r + xp1) + y2 / (s + (1.0 - x));
        } else {
            t = y2 / (r + xp1) + (s + xm1);
        }
        im = (0.5 * t + (t * (a + 1.0) * 0.5).sqrt()).ln_1p();
    } else {
        im = (a + (a * a - 1.0).sqrt()).ln();
    }

    let asin_re: f64;
    let acos_re: f64;
    if b <= B_CROSS {
        asin_re = b.asin();
        acos_re = b.acos();
    } else {
        let apx = a + x;
        let d: f64;
        if x <= 1.0 {
            d = (0.5 * apx * (y2 / (r + xp1) + (s + (1.0 - x)))).sqrt();
        } else {
            d = y * (0.5 * (apx / (r + xp1) + apx / (s + xm1))).sqrt();
        }
        asin_re = x.atan2(d);
        acos_re = d.atan2(x);
    }
    return (asin_re, acos_re, im);
}

/// Generic inverse cosine.
pub fn acos<T: Complex>(x: T) -> T {
    return T::from_complex128(acos_complex128(x.to_complex128()));
}

/// Generic inverse hyperbolic cosine.
pub fn acosh<T: Complex>(x: T) -> T {
    return T::from_complex128(acosh_complex128(x.to_complex128()));
}

/// Generic inverse sine.
pub fn asin<T: Complex>(x: T) -> T {
    return T::from_complex128(asin_complex128(x.to_complex128()));
}

/// Generic inverse hyperbolic sine.
pub fn asinh<T: Complex>(x: T) -> T {
    return T::from_complex128(asinh_complex128(x.to_complex128()));
}

/// Generic inverse tangent.
pub fn atan<T: Complex>(x: T) -> T {
    return T::from_complex128(atan_complex128(x.to_complex128()));
}

/// Generic inverse hyperbolic tangent.
pub fn atanh<T: Complex>(x: T) -> T {
    return T::from_complex128(atanh_complex128(x.to_complex128()));
}
