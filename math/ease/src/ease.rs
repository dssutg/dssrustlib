//! Forward easing functions and the [`Ease`] dispatch enum.

use crate::f16;
use std::f64::consts::PI;

/// Floating point types accepted by the easing and inverse functions.
pub trait EaseFloat: Copy + PartialEq {
    /// Narrows an `f64` result back to this float type.
    fn from_f64(value: f64) -> Self;

    /// Widens this value to `f64` for evaluation.
    fn to_f64(self) -> f64;
}

impl EaseFloat for f32 {
    fn from_f64(value: f64) -> f32 {
        return value as f32;
    }

    fn to_f64(self) -> f64 {
        return self as f64;
    }
}

impl EaseFloat for f64 {
    fn from_f64(value: f64) -> f64 {
        return value;
    }

    fn to_f64(self) -> f64 {
        return self;
    }
}

impl EaseFloat for f16 {
    fn from_f64(value: f64) -> f16 {
        return f16::from_f64(value);
    }

    fn to_f64(self) -> f64 {
        return f16::to_f64(self);
    }
}

const PI_2: f64 = PI / 2.0;

fn sin_pi(x: f64) -> f64 {
    let folded: f64;
    if x <= 0.5 {
        folded = x;
    } else {
        folded = 1.0 - x;
    }
    return (PI * folded).sin();
}

fn quadratic_in_f64(p: f64) -> f64 {
    return p * p;
}

/// Modeled after the parabola `y = x^2`.
pub fn quadratic_in<T: EaseFloat>(p: T) -> T {
    return T::from_f64(quadratic_in_f64(p.to_f64()));
}

fn quadratic_out_f64(p: f64) -> f64 {
    return -(p * (p - 2.0));
}

/// Modeled after the parabola `y = -x^2 + 2x`.
pub fn quadratic_out<T: EaseFloat>(p: T) -> T {
    return T::from_f64(quadratic_out_f64(p.to_f64()));
}

fn quadratic_in_out_f64(p: f64) -> f64 {
    if p < 0.5 {
        return 2.0 * p * p;
    }
    return (-2.0 * p * p) + (4.0 * p) - 1.0;
}

/// Modeled after the piecewise quadratic, split at `p = 0.5`.
pub fn quadratic_in_out<T: EaseFloat>(p: T) -> T {
    return T::from_f64(quadratic_in_out_f64(p.to_f64()));
}

fn cubic_in_f64(p: f64) -> f64 {
    return p * p * p;
}

/// Modeled after the cubic `y = x^3`.
pub fn cubic_in<T: EaseFloat>(p: T) -> T {
    return T::from_f64(cubic_in_f64(p.to_f64()));
}

fn cubic_out_f64(p: f64) -> f64 {
    let f = p - 1.0;
    return f * f * f + 1.0;
}

/// Modeled after the cubic `y = (x - 1)^3 + 1`.
pub fn cubic_out<T: EaseFloat>(p: T) -> T {
    return T::from_f64(cubic_out_f64(p.to_f64()));
}

fn cubic_in_out_f64(p: f64) -> f64 {
    if p < 0.5 {
        return 4.0 * p * p * p;
    }
    let f = (2.0 * p) - 2.0;
    return 0.5 * f * f * f + 1.0;
}

/// Modeled after the piecewise cubic, split at `p = 0.5`.
pub fn cubic_in_out<T: EaseFloat>(p: T) -> T {
    return T::from_f64(cubic_in_out_f64(p.to_f64()));
}

fn quartic_in_f64(p: f64) -> f64 {
    return p * p * p * p;
}

/// Modeled after the quartic `x^4`.
pub fn quartic_in<T: EaseFloat>(p: T) -> T {
    return T::from_f64(quartic_in_f64(p.to_f64()));
}

fn quartic_out_f64(p: f64) -> f64 {
    let f = p - 1.0;
    return f * f * f * (1.0 - p) + 1.0;
}

/// Modeled after the quartic `y = 1 - (x - 1)^4`.
pub fn quartic_out<T: EaseFloat>(p: T) -> T {
    return T::from_f64(quartic_out_f64(p.to_f64()));
}

fn quartic_in_out_f64(p: f64) -> f64 {
    if p < 0.5 {
        return 8.0 * p * p * p * p;
    }
    let f = p - 1.0;
    return -8.0 * f * f * f * f + 1.0;
}

/// Modeled after the piecewise quartic, split at `p = 0.5`.
pub fn quartic_in_out<T: EaseFloat>(p: T) -> T {
    return T::from_f64(quartic_in_out_f64(p.to_f64()));
}

fn quintic_in_f64(p: f64) -> f64 {
    return p * p * p * p * p;
}

/// Modeled after the quintic `y = x^5`.
pub fn quintic_in<T: EaseFloat>(p: T) -> T {
    return T::from_f64(quintic_in_f64(p.to_f64()));
}

fn quintic_out_f64(p: f64) -> f64 {
    let f = p - 1.0;
    return f * f * f * f * f + 1.0;
}

/// Modeled after the quintic `y = (x - 1)^5 + 1`.
pub fn quintic_out<T: EaseFloat>(p: T) -> T {
    return T::from_f64(quintic_out_f64(p.to_f64()));
}

fn quintic_in_out_f64(p: f64) -> f64 {
    if p < 0.5 {
        return 16.0 * p * p * p * p * p;
    }
    let f = (2.0 * p) - 2.0;
    return 0.5 * f * f * f * f * f + 1.0;
}

/// Modeled after the piecewise quintic, split at `p = 0.5`.
pub fn quintic_in_out<T: EaseFloat>(p: T) -> T {
    return T::from_f64(quintic_in_out_f64(p.to_f64()));
}

fn sine_in_f64(p: f64) -> f64 {
    return ((p - 1.0) * PI_2).sin() + 1.0;
}

/// Modeled after a quarter-cycle of a sine wave.
pub fn sine_in<T: EaseFloat>(p: T) -> T {
    return T::from_f64(sine_in_f64(p.to_f64()));
}

fn sine_out_f64(p: f64) -> f64 {
    return (p * PI_2).sin();
}

/// Modeled after a quarter-cycle of a sine wave with opposite phase.
pub fn sine_out<T: EaseFloat>(p: T) -> T {
    return T::from_f64(sine_out_f64(p.to_f64()));
}

fn sine_in_out_f64(p: f64) -> f64 {
    return 0.5 * (1.0 - (p * PI).cos());
}

/// Modeled after a half sine wave.
pub fn sine_in_out<T: EaseFloat>(p: T) -> T {
    return T::from_f64(sine_in_out_f64(p.to_f64()));
}

fn circular_in_f64(p: f64) -> f64 {
    return 1.0 - ((1.0 - p) * (1.0 + p)).sqrt();
}

/// Modeled after a shifted quadrant IV of the unit circle.
pub fn circular_in<T: EaseFloat>(p: T) -> T {
    return T::from_f64(circular_in_f64(p.to_f64()));
}

fn circular_out_f64(p: f64) -> f64 {
    return ((2.0 - p) * p).sqrt();
}

/// Modeled after a shifted quadrant II of the unit circle.
pub fn circular_out<T: EaseFloat>(p: T) -> T {
    return T::from_f64(circular_out_f64(p.to_f64()));
}

fn circular_in_out_f64(p: f64) -> f64 {
    if p < 0.5 {
        return 0.5 * (1.0 - ((1.0 - 2.0 * p) * (1.0 + 2.0 * p)).sqrt());
    }
    return 0.5 * ((-((2.0 * p) - 3.0) * ((2.0 * p) - 1.0)).sqrt() + 1.0);
}

/// Modeled after the piecewise circular function, split at `p = 0.5`.
pub fn circular_in_out<T: EaseFloat>(p: T) -> T {
    return T::from_f64(circular_in_out_f64(p.to_f64()));
}

fn exponential_in_f64(p: f64) -> f64 {
    if p == 0.0 {
        return p;
    }
    return 2.0_f64.powf(10.0 * (p - 1.0));
}

/// Modeled after `y = 2^(10(x - 1))`, with an exact zero at `p = 0`.
pub fn exponential_in<T: EaseFloat>(p: T) -> T {
    return T::from_f64(exponential_in_f64(p.to_f64()));
}

fn exponential_out_f64(p: f64) -> f64 {
    if p == 1.0 {
        return p;
    }
    return 1.0 - 2.0_f64.powf(-10.0 * p);
}

/// Modeled after `y = -2^(-10x) + 1`, with an exact one at `p = 1`.
pub fn exponential_out<T: EaseFloat>(p: T) -> T {
    return T::from_f64(exponential_out_f64(p.to_f64()));
}

fn exponential_in_out_f64(p: f64) -> f64 {
    if p == 0.0 || p == 1.0 {
        return p;
    }
    if p < 0.5 {
        return 0.5 * 2.0_f64.powf((20.0 * p) - 10.0);
    }
    return -0.5 * 2.0_f64.powf((-20.0 * p) + 10.0) + 1.0;
}

/// Modeled after the piecewise exponential, with exact endpoints.
pub fn exponential_in_out<T: EaseFloat>(p: T) -> T {
    return T::from_f64(exponential_in_out_f64(p.to_f64()));
}

fn elastic_in_f64(p: f64) -> f64 {
    return (13.0 * PI_2 * p).sin() * 2.0_f64.powf(10.0 * (p - 1.0));
}

/// Modeled after the damped sine wave `sin(13pi/2*x)*pow(2, 10*(x-1))`.
pub fn elastic_in<T: EaseFloat>(p: T) -> T {
    return T::from_f64(elastic_in_f64(p.to_f64()));
}

fn elastic_out_f64(p: f64) -> f64 {
    return ((-13.0 * PI_2 * (p + 1.0)).sin() * 2.0_f64.powf(-10.0 * p)) + 1.0;
}

/// Modeled after the damped sine wave `sin(-13pi/2*(x+1))*pow(2, -10x)+1`.
pub fn elastic_out<T: EaseFloat>(p: T) -> T {
    return T::from_f64(elastic_out_f64(p.to_f64()));
}

fn elastic_in_out_f64(p: f64) -> f64 {
    if p < 0.5 {
        return 0.5 * (13.0 * PI_2 * (2.0 * p)).sin() * 2.0_f64.powf(10.0 * ((2.0 * p) - 1.0));
    }
    let factor: f64 =
        (-13.0 * PI_2 * ((2.0 * p - 1.0) + 1.0)).sin() * 2.0_f64.powf(-10.0 * (2.0 * p - 1.0));
    return 0.5 * (factor + 2.0);
}

/// Modeled after the piecewise damped sine wave, split at `p = 0.5`.
pub fn elastic_in_out<T: EaseFloat>(p: T) -> T {
    return T::from_f64(elastic_in_out_f64(p.to_f64()));
}

fn back_in_f64(p: f64) -> f64 {
    return p * p * p - p * sin_pi(p);
}

/// Modeled after the overshooting cubic `x^3 - x*sin(x*pi)`.
pub fn back_in<T: EaseFloat>(p: T) -> T {
    return T::from_f64(back_in_f64(p.to_f64()));
}

fn back_out_f64(p: f64) -> f64 {
    let f = 1.0 - p;
    return 1.0 - (f * f * f - f * sin_pi(f));
}

/// Modeled after the overshooting cubic `1 - ((1-x)^3 - (1-x)*sin((1-x)*pi))`.
pub fn back_out<T: EaseFloat>(p: T) -> T {
    return T::from_f64(back_out_f64(p.to_f64()));
}

fn back_in_out_f64(p: f64) -> f64 {
    if p < 0.5 {
        let f = 2.0 * p;
        return 0.5 * (f * f * f - f * sin_pi(f));
    }
    let f = 1.0 - (2.0 * p - 1.0);
    return 0.5 * (1.0 - (f * f * f - f * sin_pi(f))) + 0.5;
}

/// Modeled after the piecewise overshooting cubic, split at `p = 0.5`.
pub fn back_in_out<T: EaseFloat>(p: T) -> T {
    return T::from_f64(back_in_out_f64(p.to_f64()));
}

fn bounce_in_out_f64(p: f64) -> f64 {
    if p < 0.5 {
        return 0.5 * bounce_in_f64(p * 2.0);
    }
    return 0.5 * bounce_out_f64(p * 2.0 - 1.0) + 0.5;
}

fn bounce_out_f64(p: f64) -> f64 {
    if p < 4.0 / 11.0 {
        return (121.0 * p * p) / 16.0;
    }
    if p < 8.0 / 11.0 {
        return 1.0 - (363.0 / 40.0) * (p - 4.0 / 11.0) * (8.0 / 11.0 - p);
    }
    if p < 9.0 / 10.0 {
        return 1.0 - (4356.0 / 361.0) * (p - 8.0 / 11.0) * (9.0 / 10.0 - p);
    }
    return 1.0 - (54.0 / 5.0) * (p - 9.0 / 10.0) * (1.0 - p);
}

/// Bounce easing entering the endpoint, `1 - bounce_out(1 - p)`.
pub fn bounce_out<T: EaseFloat>(p: T) -> T {
    return T::from_f64(bounce_out_f64(p.to_f64()));
}

/// Bounce easing settling at the start, built from `bounce_out(1 - p)`.
pub fn bounce_in<T: EaseFloat>(p: T) -> T {
    return T::from_f64(1.0 - bounce_out_f64(1.0 - p.to_f64()));
}

/// Piecewise bounce easing across `[0, 1]`.
pub fn bounce_in_out<T: EaseFloat>(p: T) -> T {
    let q = p.to_f64();
    if q < 0.5 {
        return T::from_f64(0.5 * bounce_in_f64(q * 2.0));
    }
    return T::from_f64(0.5 * bounce_out_f64(q * 2.0 - 1.0) + 0.5);
}

fn bounce_in_f64(p: f64) -> f64 {
    return 1.0 - bounce_out_f64(1.0 - p);
}

/// Selector for the easing family and direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ease {
    /// Identity easing, `y = x`.
    Linear,
    /// Quadratic ease in.
    Quadratic_In,
    /// Quadratic ease out.
    Quadratic_Out,
    /// Quadratic ease in and out.
    Quadratic_In_Out,
    /// Cubic ease in.
    Cubic_In,
    /// Cubic ease out.
    Cubic_Out,
    /// Cubic ease in and out.
    Cubic_In_Out,
    /// Quartic ease in.
    Quartic_In,
    /// Quartic ease out.
    Quartic_Out,
    /// Quartic ease in and out.
    Quartic_In_Out,
    /// Quintic ease in.
    Quintic_In,
    /// Quintic ease out.
    Quintic_Out,
    /// Quintic ease in and out.
    Quintic_In_Out,
    /// Sine ease in.
    Sine_In,
    /// Sine ease out.
    Sine_Out,
    /// Sine ease in and out.
    Sine_In_Out,
    /// Circular ease in.
    Circular_In,
    /// Circular ease out.
    Circular_Out,
    /// Circular ease in and out.
    Circular_In_Out,
    /// Exponential ease in.
    Exponential_In,
    /// Exponential ease out.
    Exponential_Out,
    /// Exponential ease in and out.
    Exponential_In_Out,
    /// Elastic ease in.
    Elastic_In,
    /// Elastic ease out.
    Elastic_Out,
    /// Elastic ease in and out.
    Elastic_In_Out,
    /// Back ease in.
    Back_In,
    /// Back ease out.
    Back_Out,
    /// Back ease in and out.
    Back_In_Out,
    /// Bounce ease in.
    Bounce_In,
    /// Bounce ease out.
    Bounce_Out,
    /// Bounce ease in and out.
    Bounce_In_Out,
}

fn ease_f64(kind: Ease, p: f64) -> f64 {
    match kind {
        Ease::Linear => return p,
        Ease::Quadratic_In => return quadratic_in_f64(p),
        Ease::Quadratic_Out => return quadratic_out_f64(p),
        Ease::Quadratic_In_Out => return quadratic_in_out_f64(p),
        Ease::Cubic_In => return cubic_in_f64(p),
        Ease::Cubic_Out => return cubic_out_f64(p),
        Ease::Cubic_In_Out => return cubic_in_out_f64(p),
        Ease::Quartic_In => return quartic_in_f64(p),
        Ease::Quartic_Out => return quartic_out_f64(p),
        Ease::Quartic_In_Out => return quartic_in_out_f64(p),
        Ease::Quintic_In => return quintic_in_f64(p),
        Ease::Quintic_Out => return quintic_out_f64(p),
        Ease::Quintic_In_Out => return quintic_in_out_f64(p),
        Ease::Sine_In => return sine_in_f64(p),
        Ease::Sine_Out => return sine_out_f64(p),
        Ease::Sine_In_Out => return sine_in_out_f64(p),
        Ease::Circular_In => return circular_in_f64(p),
        Ease::Circular_Out => return circular_out_f64(p),
        Ease::Circular_In_Out => return circular_in_out_f64(p),
        Ease::Exponential_In => return exponential_in_f64(p),
        Ease::Exponential_Out => return exponential_out_f64(p),
        Ease::Exponential_In_Out => return exponential_in_out_f64(p),
        Ease::Elastic_In => return elastic_in_f64(p),
        Ease::Elastic_Out => return elastic_out_f64(p),
        Ease::Elastic_In_Out => return elastic_in_out_f64(p),
        Ease::Back_In => return back_in_f64(p),
        Ease::Back_Out => return back_out_f64(p),
        Ease::Back_In_Out => return back_in_out_f64(p),
        Ease::Bounce_In => return bounce_in_f64(p),
        Ease::Bounce_Out => return bounce_out_f64(p),
        Ease::Bounce_In_Out => return bounce_in_out_f64(p),
    }
}

/// Evaluates the selected easing family at progress `p` in `[0, 1]`.
pub fn ease<T: EaseFloat>(kind: Ease, p: T) -> T {
    return T::from_f64(ease_f64(kind, p.to_f64()));
}
