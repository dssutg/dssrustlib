//! For `y = ease_fn(x)`, the inverse recovers `x` up to floating point imprecision.

use crate::ease::{Ease, EaseFloat};
use std::f64::consts::PI;

const PI_2: f64 = PI / 2.0;
const PI_2_INV: f64 = 2.0 / PI;

fn signed_pow(x: f64, exp: f64) -> f64 {
    if x >= 0.0 {
        return x.powf(exp);
    }
    return -((-x).powf(exp));
}

fn quadratic_in_inverse_f64(p: f64) -> f64 {
    return p.sqrt();
}

/// Inverse of [`crate::quadratic_in`], `x = sqrt(y)`.
pub fn quadratic_in_inverse<T: EaseFloat>(p: T) -> T {
    return T::from_f64(quadratic_in_inverse_f64(p.to_f64()));
}

fn quadratic_out_inverse_f64(p: f64) -> f64 {
    return 1.0 - (1.0 - p).sqrt();
}

/// Inverse of [`crate::quadratic_out`], `x = 1 - sqrt(1 - y)`.
pub fn quadratic_out_inverse<T: EaseFloat>(p: T) -> T {
    return T::from_f64(quadratic_out_inverse_f64(p.to_f64()));
}

fn quadratic_in_out_inverse_f64(p: f64) -> f64 {
    if p < 0.5 {
        return (p * 0.5).sqrt();
    }
    return 1.0 - ((1.0 - p) * 0.5).sqrt();
}

/// Inverse of [`crate::quadratic_in_out`].
pub fn quadratic_in_out_inverse<T: EaseFloat>(p: T) -> T {
    return T::from_f64(quadratic_in_out_inverse_f64(p.to_f64()));
}

fn cubic_in_inverse_f64(p: f64) -> f64 {
    return p.powf(1.0 / 3.0);
}

/// Inverse of [`crate::cubic_in`], `x = y^(1/3)`.
pub fn cubic_in_inverse<T: EaseFloat>(p: T) -> T {
    return T::from_f64(cubic_in_inverse_f64(p.to_f64()));
}

fn cubic_out_inverse_f64(p: f64) -> f64 {
    return signed_pow(p - 1.0, 1.0 / 3.0) + 1.0;
}

/// Inverse of [`crate::cubic_out`], `x = (y - 1)^(1/3) + 1`.
pub fn cubic_out_inverse<T: EaseFloat>(p: T) -> T {
    return T::from_f64(cubic_out_inverse_f64(p.to_f64()));
}

fn cubic_in_out_inverse_f64(p: f64) -> f64 {
    if p < 0.5 {
        return (p * 0.25).powf(1.0 / 3.0);
    }
    return signed_pow((p - 1.0) * 2.0, 1.0 / 3.0) * 0.5 + 1.0;
}

/// Inverse of [`crate::cubic_in_out`].
pub fn cubic_in_out_inverse<T: EaseFloat>(p: T) -> T {
    return T::from_f64(cubic_in_out_inverse_f64(p.to_f64()));
}

fn quartic_in_inverse_f64(p: f64) -> f64 {
    return p.powf(0.25);
}

/// Inverse of [`crate::quartic_in`], `x = y^(1/4)`.
pub fn quartic_in_inverse<T: EaseFloat>(p: T) -> T {
    return T::from_f64(quartic_in_inverse_f64(p.to_f64()));
}

fn quartic_out_inverse_f64(p: f64) -> f64 {
    return 1.0 - (1.0 - p).powf(0.25);
}

/// Inverse of [`crate::quartic_out`], `x = 1 - (1 - y)^(1/4)`.
pub fn quartic_out_inverse<T: EaseFloat>(p: T) -> T {
    return T::from_f64(quartic_out_inverse_f64(p.to_f64()));
}

fn quartic_in_out_inverse_f64(p: f64) -> f64 {
    if p < 0.5 {
        return (p * 0.125).powf(0.25);
    }
    return 1.0 - ((1.0 - p) * 0.125).powf(0.25);
}

/// Inverse of [`crate::quartic_in_out`].
pub fn quartic_in_out_inverse<T: EaseFloat>(p: T) -> T {
    return T::from_f64(quartic_in_out_inverse_f64(p.to_f64()));
}

fn quintic_in_inverse_f64(p: f64) -> f64 {
    return p.powf(0.2);
}

/// Inverse of [`crate::quintic_in`], `x = y^(1/5)`.
pub fn quintic_in_inverse<T: EaseFloat>(p: T) -> T {
    return T::from_f64(quintic_in_inverse_f64(p.to_f64()));
}

fn quintic_out_inverse_f64(p: f64) -> f64 {
    return signed_pow(p - 1.0, 0.2) + 1.0;
}

/// Inverse of [`crate::quintic_out`], `x = (y - 1)^(1/5) + 1`.
pub fn quintic_out_inverse<T: EaseFloat>(p: T) -> T {
    return T::from_f64(quintic_out_inverse_f64(p.to_f64()));
}

fn quintic_in_out_inverse_f64(p: f64) -> f64 {
    if p < 0.5 {
        return (0.0625 * p).powf(0.2);
    }
    return signed_pow((p - 1.0) * 2.0, 0.2) * 0.5 + 1.0;
}

/// Inverse of [`crate::quintic_in_out`].
pub fn quintic_in_out_inverse<T: EaseFloat>(p: T) -> T {
    return T::from_f64(quintic_in_out_inverse_f64(p.to_f64()));
}

fn sine_in_inverse_f64(p: f64) -> f64 {
    if p < 0.5 {
        return (p * 0.5).sqrt().asin() / (PI_2 * 0.5);
    }
    return (1.0 - p).acos() / PI_2;
}

/// Inverse of [`crate::sine_in`].
pub fn sine_in_inverse<T: EaseFloat>(p: T) -> T {
    return T::from_f64(sine_in_inverse_f64(p.to_f64()));
}

fn sine_out_inverse_f64(p: f64) -> f64 {
    return p.asin() * PI_2_INV;
}

/// Inverse of [`crate::sine_out`], `x = asin(y) * 2/pi`.
pub fn sine_out_inverse<T: EaseFloat>(p: T) -> T {
    return T::from_f64(sine_out_inverse_f64(p.to_f64()));
}

fn sine_in_out_inverse_f64(p: f64) -> f64 {
    if p < 0.5 {
        return p.sqrt().asin() / PI_2;
    }
    return 1.0 - (1.0 - p).sqrt().asin() / PI_2;
}

/// Inverse of [`crate::sine_in_out`].
pub fn sine_in_out_inverse<T: EaseFloat>(p: T) -> T {
    return T::from_f64(sine_in_out_inverse_f64(p.to_f64()));
}

fn circular_in_inverse_f64(p: f64) -> f64 {
    return (p * (2.0 - p)).sqrt();
}

/// Inverse of [`crate::circular_in`], `x = sqrt(2y - y^2)`.
pub fn circular_in_inverse<T: EaseFloat>(p: T) -> T {
    return T::from_f64(circular_in_inverse_f64(p.to_f64()));
}

fn circular_out_inverse_f64(p: f64) -> f64 {
    return 1.0 - ((1.0 - p) * (1.0 + p)).sqrt();
}

/// Inverse of [`crate::circular_out`], `x = 1 - sqrt(1 - y^2)`.
pub fn circular_out_inverse<T: EaseFloat>(p: T) -> T {
    return T::from_f64(circular_out_inverse_f64(p.to_f64()));
}

fn circular_in_out_inverse_f64(p: f64) -> f64 {
    if p < 0.5 {
        return (p * (1.0 - p)).sqrt();
    }
    return 1.0 - (p * (1.0 - p)).sqrt();
}

/// Inverse of [`crate::circular_in_out`].
pub fn circular_in_out_inverse<T: EaseFloat>(p: T) -> T {
    return T::from_f64(circular_in_out_inverse_f64(p.to_f64()));
}

fn exponential_in_inverse_f64(p: f64) -> f64 {
    if p == 0.0 {
        return 0.0;
    }
    return 0.1 * p.log2() + 1.0;
}

/// Inverse of [`crate::exponential_in`], `x = log2(y) / 10 + 1`.
pub fn exponential_in_inverse<T: EaseFloat>(p: T) -> T {
    return T::from_f64(exponential_in_inverse_f64(p.to_f64()));
}

fn exponential_out_inverse_f64(p: f64) -> f64 {
    if p == 1.0 {
        return 1.0;
    }
    return 0.1 * -(1.0 - p).log2();
}

/// Inverse of [`crate::exponential_out`], `x = -log2(1 - y) / 10`.
pub fn exponential_out_inverse<T: EaseFloat>(p: T) -> T {
    return T::from_f64(exponential_out_inverse_f64(p.to_f64()));
}

fn exponential_in_out_inverse_f64(p: f64) -> f64 {
    if p == 0.0 || p == 1.0 {
        return p;
    }
    if p < 0.5 {
        return 0.05 * ((2.0 * p).log2() + 10.0);
    }
    return 0.05 * (10.0 - (2.0 * (1.0 - p)).log2());
}

/// Inverse of [`crate::exponential_in_out`].
pub fn exponential_in_out_inverse<T: EaseFloat>(p: T) -> T {
    return T::from_f64(exponential_in_out_inverse_f64(p.to_f64()));
}

fn ease_inverse_f64(kind: Ease, p: f64) -> f64 {
    match kind {
        Ease::Linear => return p,
        Ease::Quadratic_In => return quadratic_in_inverse_f64(p),
        Ease::Quadratic_Out => return quadratic_out_inverse_f64(p),
        Ease::Quadratic_In_Out => return quadratic_in_out_inverse_f64(p),
        Ease::Cubic_In => return cubic_in_inverse_f64(p),
        Ease::Cubic_Out => return cubic_out_inverse_f64(p),
        Ease::Cubic_In_Out => return cubic_in_out_inverse_f64(p),
        Ease::Quartic_In => return quartic_in_inverse_f64(p),
        Ease::Quartic_Out => return quartic_out_inverse_f64(p),
        Ease::Quartic_In_Out => return quartic_in_out_inverse_f64(p),
        Ease::Quintic_In => return quintic_in_inverse_f64(p),
        Ease::Quintic_Out => return quintic_out_inverse_f64(p),
        Ease::Quintic_In_Out => return quintic_in_out_inverse_f64(p),
        Ease::Sine_In => return sine_in_inverse_f64(p),
        Ease::Sine_Out => return sine_out_inverse_f64(p),
        Ease::Sine_In_Out => return sine_in_out_inverse_f64(p),
        Ease::Circular_In => return circular_in_inverse_f64(p),
        Ease::Circular_Out => return circular_out_inverse_f64(p),
        Ease::Circular_In_Out => return circular_in_out_inverse_f64(p),
        Ease::Exponential_In => return exponential_in_inverse_f64(p),
        Ease::Exponential_Out => return exponential_out_inverse_f64(p),
        Ease::Exponential_In_Out => return exponential_in_out_inverse_f64(p),
        Ease::Elastic_In => return 0.0,
        Ease::Elastic_Out => return 0.0,
        Ease::Elastic_In_Out => return 0.0,
        Ease::Back_In => return 0.0,
        Ease::Back_Out => return 0.0,
        Ease::Back_In_Out => return 0.0,
        Ease::Bounce_In => return 0.0,
        Ease::Bounce_Out => return 0.0,
        Ease::Bounce_In_Out => return 0.0,
    }
}

/// Evaluates the inverse of the selected easing family at `p`.
pub fn ease_inverse<T: EaseFloat>(kind: Ease, p: T) -> T {
    return T::from_f64(ease_inverse_f64(kind, p.to_f64()));
}
