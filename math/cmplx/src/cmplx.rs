//! Core complex operations: construction, magnitude, phase, polar/rect, square root, logarithm, exponential, power, and classification.

use crate::types::{complex128, complex32, complex64, f16, Complex};

/// Return the real component of a complex value.
pub fn real<T: Complex>(x: T) -> T::Float {
    return x.real();
}

/// Return the imaginary component of a complex value.
pub fn imag<T: Complex>(x: T) -> T::Float {
    return x.imag();
}

/// Return the complex conjugate.
pub fn conj<T: Complex>(x: T) -> T {
    return x.conj_value();
}

/// Return the magnitude of a complex value.
pub fn abs<T: Complex>(x: T) -> T::Float {
    return x.abs_value();
}

/// Return the magnitude of a `complex32`.
pub(crate) fn abs_complex32(x: complex32) -> f16 {
    let inf = f16::INF;
    let mut p = x.real.abs();
    let mut q = x.imag.abs();
    if p == inf || q == inf {
        return inf;
    }
    if p < q {
        let t = p;
        p = q;
        q = t;
    }
    if p == f16::ZERO {
        return p.add(q);
    }
    q = q.div(p);
    let q2 = q.mul(q);
    let one_plus = f16::ONE.add(q2);
    let root = f16::from_f32(one_plus.to_f32().sqrt());
    return p.mul(root);
}

/// Return the magnitude of a `complex64`.
pub(crate) fn abs_complex64(x: complex64) -> f32 {
    let inf = f32::INFINITY;
    let mut p = x.real.abs();
    let mut q = x.imag.abs();
    if p == inf || q == inf {
        return inf;
    }
    if p < q {
        let t = p;
        p = q;
        q = t;
    }
    if p == 0.0 {
        return p + q;
    }
    q = q / p;
    return p * (1.0 + q * q).sqrt();
}

/// Return the magnitude of a `complex128`.
pub(crate) fn abs_complex128(x: complex128) -> f64 {
    let inf = f64::INFINITY;
    let mut p = x.real.abs();
    let mut q = x.imag.abs();
    if p == inf || q == inf {
        return inf;
    }
    if p < q {
        let t = p;
        p = q;
        q = t;
    }
    if p == 0.0 {
        return p + q;
    }
    q = q / p;
    return p * (1.0 + q * q).sqrt();
}

///
pub(crate) fn quo_complex32(n: complex32, m: complex32) -> complex32 {
    let nr = n.real.to_f32();
    let ni = n.imag.to_f32();
    let mr = m.real.to_f32();
    let mi = m.imag.to_f32();
    let e: f32;
    let f: f32;
    if mr.abs() >= mi.abs() {
        let ratio = mi / mr;
        let denom = mr + ratio * mi;
        e = (nr + ni * ratio) / denom;
        f = (ni - nr * ratio) / denom;
    } else {
        let ratio = mr / mi;
        let denom = mi + ratio * mr;
        e = (nr * ratio + ni) / denom;
        f = (ni * ratio - nr) / denom;
    }
    return complex32::new(f16::from_f32(e), f16::from_f32(f));
}

///
pub(crate) fn quo_complex64(n: complex64, m: complex64) -> complex64 {
    let e: f32;
    let f: f32;
    if m.real.abs() >= m.imag.abs() {
        let ratio = m.imag / m.real;
        let denom = m.real + ratio * m.imag;
        e = (n.real + n.imag * ratio) / denom;
        f = (n.imag - n.real * ratio) / denom;
    } else {
        let ratio = m.real / m.imag;
        let denom = m.imag + ratio * m.real;
        e = (n.real * ratio + n.imag) / denom;
        f = (n.imag * ratio - n.real) / denom;
    }
    return complex64::new(e, f);
}

///
pub(crate) fn quo_complex128(n: complex128, m: complex128) -> complex128 {
    let e: f64;
    let f: f64;
    if m.real.abs() >= m.imag.abs() {
        let ratio = m.imag / m.real;
        let denom = m.real + ratio * m.imag;
        e = (n.real + n.imag * ratio) / denom;
        f = (n.imag - n.real * ratio) / denom;
    } else {
        let ratio = m.real / m.imag;
        let denom = m.imag + ratio * m.real;
        e = (n.real * ratio + n.imag) / denom;
        f = (n.imag * ratio - n.real) / denom;
    }
    return complex128::new(e, f);
}

/// Square root of a `complex32`.
pub fn sqrt_complex32(x: complex32) -> complex32 {
    return complex32::from_complex128(sqrt_complex128(x.to_complex128()));
}

/// Square root of a `complex64`.
pub fn sqrt_complex64(x: complex64) -> complex64 {
    return complex64::from_complex128(sqrt_complex128(x.to_complex128()));
}

/// Square root of a `complex128`.
/// The result `r` is chosen so that `real(r) >= 0` and `imag(r)` has the same sign as `imag(x)`.
pub fn sqrt_complex128(x: complex128) -> complex128 {
    if x.imag == 0.0 {
        if x.real == 0.0 {
            return complex128::new(0.0, x.imag);
        }
        if x.real < 0.0 {
            return complex128::new(0.0, (-x.real).sqrt().copysign(x.imag));
        }
        if x.real.is_nan() {
            return complex128::new(x.real, x.real);
        }
        return complex128::new(x.real.sqrt(), x.imag);
    } else if x.imag.is_infinite() {
        return complex128::new(f64::INFINITY, x.imag);
    }
    if x.real == 0.0 {
        let y = x.imag.abs();
        let r: f64;
        if y >= 2.0 * f64::MIN_POSITIVE {
            r = (0.5 * y).sqrt();
        } else {
            r = (0.5 * (y * ((1u64 << 52) as f64))).sqrt() / ((1u64 << 26) as f64);
        }
        return complex128::new(r, r.copysign(x.imag));
    }
    let mut a = x.real;
    let mut b = x.imag;
    let scale: f64;
    if a.abs() > 4.0 || b.abs() > 4.0 {
        a *= 0.25;
        b *= 0.25;
        scale = 2.0;
    } else {
        a *= 1.8014398509481984e16;
        b *= 1.8014398509481984e16;
        scale = 7.450580596923828125e-9;
    }
    let mut r = a.hypot(b);
    let t: f64;
    if a > 0.0 {
        t = (0.5 * r + 0.5 * a).sqrt();
        r = scale * ((0.5 * b) / t).abs();
        let tt = t * scale;
        if b < 0.0 {
            return complex128::new(tt, -r);
        }
        return complex128::new(tt, r);
    } else {
        r = (0.5 * r - 0.5 * a).sqrt();
        t = scale * ((0.5 * b) / r).abs();
        let rr = r * scale;
        if b < 0.0 {
            return complex128::new(t, -rr);
        }
        return complex128::new(t, rr);
    }
}

/// Natural logarithm of a `complex32`.
pub fn ln_complex32(x: complex32) -> complex32 {
    return complex32::from_complex128(ln_complex128(x.to_complex128()));
}

/// Natural logarithm of a `complex64`.
pub fn ln_complex64(x: complex64) -> complex64 {
    return complex64::from_complex128(ln_complex128(x.to_complex128()));
}

/// Natural logarithm of a `complex128`.
pub fn ln_complex128(x: complex128) -> complex128 {
    return complex128::new(_ln_abs_f64(x.real, x.imag), phase_complex128(x));
}

/// Exponential of a `complex32`.
pub fn exp_complex32(x: complex32) -> complex32 {
    return complex32::from_complex128(exp_complex128(x.to_complex128()));
}

/// Exponential of a `complex64`.
pub fn exp_complex64(x: complex64) -> complex64 {
    return complex64::from_complex128(exp_complex128(x.to_complex128()));
}

/// Exponential of a `complex128`.
pub fn exp_complex128(x: complex128) -> complex128 {
    let re = x.real;
    let im = x.imag;
    if re.is_infinite() {
        if re > 0.0 && im == 0.0 {
            return x;
        }
        if im.is_infinite() || im.is_nan() {
            if re < 0.0 {
                return complex128::new(0.0, 0.0f64.copysign(im));
            }
            return complex128::new(f64::INFINITY, f64::NAN);
        }
    } else if re.is_nan() {
        if im == 0.0 {
            return complex128::new(f64::NAN, im);
        }
    }
    if x.imag == 0.0 {
        return complex128::new(x.real.exp(), x.imag);
    }
    let sc = x.imag.sin_cos();
    let s = sc.0;
    let c = sc.1;
    if x.real > 709.0 {
        let h = (0.5 * x.real).exp();
        return complex128::new((h * c) * h, (h * s) * h);
    }
    let r = x.real.exp();
    return complex128::new(r * c, r * s);
}

/// Raise a `complex32` to a `complex32` power.
pub fn pow_complex32(x: complex32, y: complex32) -> complex32 {
    return complex32::from_complex128(pow_complex128(x.to_complex128(), y.to_complex128()));
}

/// Raise a `complex64` to a `complex64` power.
pub fn pow_complex64(x: complex64, y: complex64) -> complex64 {
    return complex64::from_complex128(pow_complex128(x.to_complex128(), y.to_complex128()));
}

/// Raise a `complex128` to a `complex128` power.
pub fn pow_complex128(x: complex128, y: complex128) -> complex128 {
    if x == complex128::new(0.0, 0.0) {
        if is_nan_complex128(y) {
            return nan_complex128();
        }
        let r = y.real;
        let i = y.imag;
        if r == 0.0 {
            return complex128::new(1.0, 0.0);
        }
        if r < 0.0 {
            if i == 0.0 {
                return complex128::new(f64::INFINITY, 0.0);
            }
            return inf_complex128();
        }
        if r > 0.0 {
            return complex128::new(0.0, 0.0);
        }
        return nan_complex128();
    }
    let modulus = abs_complex128(x);
    if modulus == 0.0 {
        return complex128::new(0.0, 0.0);
    }
    let mut r = modulus.powf(y.real);
    let arg = phase_complex128(x);
    let mut theta = y.real * arg;
    if y.imag != 0.0 {
        r *= (-y.imag * arg).exp();
        theta += y.imag * modulus.ln();
    }
    if theta == 0.0 {
        return complex128::new(r, theta);
    }
    let sc = theta.sin_cos();
    let s = sc.0;
    let c = sc.1;
    return complex128::new(r * c, r * s);
}

/// Base-10 logarithm of a `complex32`.
pub fn log10_complex32(x: complex32) -> complex32 {
    return complex32::from_complex128(log10_complex128(x.to_complex128()));
}

/// Base-10 logarithm of a `complex64`.
pub fn log10_complex64(x: complex64) -> complex64 {
    return complex64::from_complex128(log10_complex128(x.to_complex128()));
}

/// Base-10 logarithm of a `complex128`.
pub fn log10_complex128(x: complex128) -> complex128 {
    let z = ln_complex128(x);
    return complex128::new(
        z.real / std::f64::consts::LN_10,
        z.imag / std::f64::consts::LN_10,
    );
}

/// Phase angle of a `complex32`.
pub fn phase_complex32(x: complex32) -> f16 {
    let z = complex64::new(x.real.to_f32(), x.imag.to_f32());
    return f16::from_f32(phase_complex64(z));
}

/// Phase angle of a `complex64`.
pub fn phase_complex64(x: complex64) -> f32 {
    let y = x.imag as f64;
    let xx = x.real as f64;
    return y.atan2(xx) as f32;
}

/// Phase angle of a `complex128`.
pub fn phase_complex128(x: complex128) -> f64 {
    return x.imag.atan2(x.real);
}

/// Convert polar coordinates to a `complex32`.
pub fn rect_complex32(r: f16, theta: f16) -> complex32 {
    return complex32::from_complex128(rect_complex128(r.to_f64(), theta.to_f64()));
}

/// Convert polar coordinates to a `complex64`.
pub fn rect_complex64(r: f32, theta: f32) -> complex64 {
    return complex64::from_complex128(rect_complex128(r as f64, theta as f64));
}

/// Convert polar coordinates to a `complex128`.
pub fn rect_complex128(r: f64, theta: f64) -> complex128 {
    if theta == 0.0 {
        return complex128::new(r, theta * 1.0f64.copysign(r));
    }
    let sc = theta.sin_cos();
    let s = sc.0;
    let c = sc.1;
    return complex128::new(r * c, r * s);
}

/// Convert a `complex32` to polar coordinates.
pub fn polar_complex32(x: complex32) -> (f16, f16) {
    return (abs_complex32(x), phase_complex32(x));
}

/// Convert a `complex64` to polar coordinates.
pub fn polar_complex64(x: complex64) -> (f32, f32) {
    return (abs_complex64(x), phase_complex64(x));
}

/// Convert a `complex128` to polar coordinates.
pub fn polar_complex128(x: complex128) -> (f64, f64) {
    return (abs_complex128(x), phase_complex128(x));
}

/// Return a `complex32` with both components NaN.
pub fn nan_complex32() -> complex32 {
    return complex32::new(f16::NAN, f16::NAN);
}

/// Return a `complex64` with both components NaN.
pub fn nan_complex64() -> complex64 {
    return complex64::new(f32::NAN, f32::NAN);
}

/// Return a `complex128` with both components NaN.
pub fn nan_complex128() -> complex128 {
    return complex128::new(f64::NAN, f64::NAN);
}

/// Return a `complex32` with both components positive infinity.
pub fn inf_complex32() -> complex32 {
    return complex32::new(f16::INF, f16::INF);
}

/// Return a `complex64` with both components positive infinity.
pub fn inf_complex64() -> complex64 {
    return complex64::new(f32::INFINITY, f32::INFINITY);
}

/// Return a `complex128` with both components positive infinity.
pub fn inf_complex128() -> complex128 {
    return complex128::new(f64::INFINITY, f64::INFINITY);
}

/// Return whether either component of a `complex32` is infinite.
pub fn is_inf_complex32(x: complex32) -> bool {
    return x.real.is_inf() || x.imag.is_inf();
}

/// Return whether either component of a `complex64` is infinite.
pub fn is_inf_complex64(x: complex64) -> bool {
    return x.real.is_infinite() || x.imag.is_infinite();
}

/// Return whether either component of a `complex128` is infinite.
pub fn is_inf_complex128(x: complex128) -> bool {
    return x.real.is_infinite() || x.imag.is_infinite();
}

/// Return whether a `complex32` is NaN and not infinite.
pub fn is_nan_complex32(x: complex32) -> bool {
    if x.real.is_inf() || x.imag.is_inf() {
        return false;
    }
    return x.real.is_nan() || x.imag.is_nan();
}

/// Return whether a `complex64` is NaN and not infinite.
pub fn is_nan_complex64(x: complex64) -> bool {
    if x.real.is_infinite() || x.imag.is_infinite() {
        return false;
    }
    return x.real.is_nan() || x.imag.is_nan();
}

/// Return whether a `complex128` is NaN and not infinite.
pub fn is_nan_complex128(x: complex128) -> bool {
    if x.real.is_infinite() || x.imag.is_infinite() {
        return false;
    }
    return x.real.is_nan() || x.imag.is_nan();
}

/// Generic square root.
pub fn sqrt<T: Complex>(x: T) -> T {
    return T::from_complex128(sqrt_complex128(x.to_complex128()));
}

/// Generic natural logarithm.
pub fn ln<T: Complex>(x: T) -> T {
    return T::from_complex128(ln_complex128(x.to_complex128()));
}

/// Generic base-10 logarithm.
pub fn log10<T: Complex>(x: T) -> T {
    return T::from_complex128(log10_complex128(x.to_complex128()));
}

/// Generic exponential.
pub fn exp<T: Complex>(x: T) -> T {
    return T::from_complex128(exp_complex128(x.to_complex128()));
}

/// Generic complex power.
pub fn pow<T: Complex>(x: T, y: T) -> T {
    return T::from_complex128(pow_complex128(x.to_complex128(), y.to_complex128()));
}

/// Generic phase angle.
pub fn phase<T: Complex>(x: T) -> T::Float {
    return x.phase_value();
}

/// Generic polar conversion.
pub fn polar<T: Complex>(x: T) -> (T::Float, T::Float) {
    return (x.abs_value(), x.phase_value());
}

/// Generic rect conversion.
pub fn rect<T: Complex>(r: T::Float, theta: T::Float) -> T {
    return T::from_complex128(rect_complex128(T::float_to_f64(r), T::float_to_f64(theta)));
}

/// Generic infinity test.
pub fn is_inf<T: Complex>(x: T) -> bool {
    return x.is_inf_value();
}

/// Generic NaN test.
pub fn is_nan<T: Complex>(x: T) -> bool {
    return x.is_nan_value();
}

pub(crate) fn _ln_abs_f64(re: f64, im: f64) -> f64 {
    let mut p = re.abs();
    let mut q = im.abs();
    if p.is_infinite() || q.is_infinite() {
        return f64::INFINITY;
    }
    if p.is_nan() || q.is_nan() {
        return p + q;
    }
    if p < q {
        let t = p;
        p = q;
        q = t;
    }
    if p == 0.0 {
        return f64::NEG_INFINITY;
    }
    if p >= 0.5 && p <= 1.0 {
        return 0.5 * _x2y2m1_f64(p, q).ln_1p();
    }
    let r = q / p;
    return p.ln() + 0.5 * (r * r).ln_1p();
}

fn _x2y2m1_f64(p: f64, q: f64) -> f64 {
    const SPLIT: f64 = ((1u64 << 27) + 1) as f64;
    let t = SPLIT * p;
    let ph = t - (t - p);
    let pl = p - ph;
    let t2 = SPLIT * q;
    let qh = t2 - (t2 - q);
    let ql = q - qh;

    let terms: [f64; 6] = [
        ph * ph - 1.0,
        qh * qh,
        2.0 * ph * pl,
        2.0 * qh * ql,
        pl * pl,
        ql * ql,
    ];
    let mut e = [0.0f64; 6];
    let mut n = 0usize;
    let mut ti = 0usize;
    while ti < terms.len() {
        let mut v = terms[ti];
        let mut i = 0usize;
        while i < n {
            let sum = v + e[i];
            let bv = sum - v;
            e[i] = (v - (sum - bv)) + (e[i] - bv);
            v = sum;
            i += 1;
        }
        e[n] = v;
        n += 1;
        ti += 1;
    }
    let mut r = 0.0f64;
    let mut i = 0usize;
    while i < n {
        r += e[i];
        i += 1;
    }
    return r;
}
