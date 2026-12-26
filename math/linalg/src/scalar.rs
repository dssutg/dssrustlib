//! Float scalar abstraction and the software binary16 type used by `linalg`.
//! The half type supplies the bit layout, conversion and arithmetic needed by the f16-suffixed paths and the HLSL `half` aliases.

use std::fmt;
use std::ops::{Add, Div, Mul, Neg, Sub};

/// IEEE 754 binary16 (half precision) floating point value.
#[derive(Clone, Copy)]
pub struct f16 {
    bits: u16,
}

impl f16 {
    /// The positive zero value (`0x0000`).
    pub const ZERO: f16 = f16 { bits: 0 };
    /// The positive infinity value (`0x7c00`).
    pub const INFINITY: f16 = f16 { bits: 0x7c00 };
    /// A canonical quiet NaN value (`0x7e00`).
    pub const NAN: f16 = f16 { bits: 0x7e00 };

    /// Constructs a half value from its raw IEEE 754 binary16 bit pattern.
    pub const fn from_bits(bits: u16) -> f16 {
        return f16 { bits };
    }

    /// Returns the raw IEEE 754 binary16 bit pattern.
    pub fn to_bits(self) -> u16 {
        return self.bits;
    }

    /// Converts an `f64` to binary16 with round-to-nearest, ties-to-even.
    pub fn from_f64(value: f64) -> f16 {
        let bits = value.to_bits();
        let sign: u16 = ((bits >> 63) as u16) << 15;
        let exp64: i32 = ((bits >> 52) & 0x7ff) as i32;
        let mant64: u64 = bits & 0x000f_ffff_ffff_ffff;

        if exp64 == 0x7ff {
            if mant64 != 0 {
                return f16 {
                    bits: sign | 0x7e00,
                };
            }
            return f16 {
                bits: sign | 0x7c00,
            };
        }

        let exp: i32 = exp64 - 1023;
        if exp > 15 {
            return f16 {
                bits: sign | 0x7c00,
            };
        }
        if exp < -25 {
            return f16 { bits: sign };
        }

        let sig: u64 = (1u64 << 52) | mant64;
        if exp >= -14 {
            let shift: u32 = 42;
            let mut mant: u16 = (sig >> shift) as u16;
            let rem: u64 = sig & ((1u64 << shift) - 1);
            let halfway: u64 = 1u64 << (shift - 1);
            if rem > halfway || (rem == halfway && (mant & 1) == 1) {
                mant += 1;
            }
            let mut e: i32 = exp + 15;
            if mant == 0x800 {
                mant = 0x400;
                e += 1;
            }
            if e >= 31 {
                return f16 {
                    bits: sign | 0x7c00,
                };
            }
            let body: u16 = ((e as u16) << 10) | (mant & 0x3ff);
            return f16 { bits: sign | body };
        }

        let shift: u32 = (28 - exp) as u32;
        let mut mant: u16 = (sig >> shift) as u16;
        let rem: u64 = sig & ((1u64 << shift) - 1);
        let halfway: u64 = 1u64 << (shift - 1);
        if rem > halfway || (rem == halfway && (mant & 1) == 1) {
            mant += 1;
        }
        if mant == 0x400 {
            return f16 {
                bits: sign | (1 << 10),
            };
        }
        return f16 {
            bits: sign | (mant & 0x3ff),
        };
    }

    /// Widens this half value to the exactly representing `f64`.
    pub fn to_f64(self) -> f64 {
        let sign: u64 = ((self.bits >> 15) as u64) << 63;
        let exp: u16 = (self.bits >> 10) & 0x1f;
        let mant: u16 = self.bits & 0x3ff;

        if exp == 0 {
            if mant == 0 {
                return f64::from_bits(sign);
            }
            let value: f64 = (mant as f64) * (1.0 / 16_777_216.0);
            if sign != 0 {
                return -value;
            }
            return value;
        }
        if exp == 31 {
            if mant == 0 {
                return f64::from_bits(sign | 0x7ff0_0000_0000_0000);
            }
            return f64::from_bits(sign | 0x7ff8_0000_0000_0000);
        }

        let exp64: u64 = ((exp as i32 - 15 + 1023) as u64) << 52;
        let mant64: u64 = (mant as u64) << 42;
        return f64::from_bits(sign | exp64 | mant64);
    }

    /// Returns whether this value is NaN.
    pub fn is_nan(self) -> bool {
        let exp: u16 = (self.bits >> 10) & 0x1f;
        let mant: u16 = self.bits & 0x3ff;
        return exp == 31 && mant != 0;
    }

    /// Returns whether this value is positive or negative infinity.
    pub fn is_infinite(self) -> bool {
        let exp: u16 = (self.bits >> 10) & 0x1f;
        let mant: u16 = self.bits & 0x3ff;
        return exp == 31 && mant == 0;
    }

    /// Returns whether this value is finite (neither infinity nor NaN).
    pub fn is_finite(self) -> bool {
        return !self.is_infinite() && !self.is_nan();
    }
}

impl PartialEq for f16 {
    fn eq(&self, other: &f16) -> bool {
        return self.to_f64() == other.to_f64();
    }
}

impl PartialOrd for f16 {
    fn partial_cmp(&self, other: &f16) -> Option<std::cmp::Ordering> {
        return self.to_f64().partial_cmp(&other.to_f64());
    }
}

impl fmt::Debug for f16 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return write!(f, "f16({})", self.to_f64());
    }
}

impl fmt::Display for f16 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return write!(f, "{}", self.to_f64());
    }
}

impl Add for f16 {
    type Output = f16;
    fn add(self, rhs: f16) -> f16 {
        return f16::from_f64(self.to_f64() + rhs.to_f64());
    }
}

impl Sub for f16 {
    type Output = f16;
    fn sub(self, rhs: f16) -> f16 {
        return f16::from_f64(self.to_f64() - rhs.to_f64());
    }
}

impl Mul for f16 {
    type Output = f16;
    fn mul(self, rhs: f16) -> f16 {
        return f16::from_f64(self.to_f64() * rhs.to_f64());
    }
}

impl Div for f16 {
    type Output = f16;
    fn div(self, rhs: f16) -> f16 {
        return f16::from_f64(self.to_f64() / rhs.to_f64());
    }
}

impl Neg for f16 {
    type Output = f16;
    fn neg(self) -> f16 {
        return f16::from_f64(-self.to_f64());
    }
}

/// Numeric helper trait implemented by the floating point types `linalg` supports.
pub trait Scalar:
    Copy
    + PartialEq
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
{
    /// Additive identity.
    const ZERO: Self;
    /// Multiplicative identity.
    const ONE: Self;

    /// Converts an `f64` constant into this scalar type.
    fn from_f64(value: f64) -> Self;
    /// Widens this value to `f64`.
    fn to_f64(self) -> f64;
    /// Absolute value.
    fn abs(self) -> Self;
    /// Square root.
    fn sqrt(self) -> Self;
    /// Sine.
    fn sin(self) -> Self;
    /// Cosine.
    fn cos(self) -> Self;
    /// Tangent.
    fn tan(self) -> Self;
    /// Arc sine.
    fn asin(self) -> Self;
    /// Arc cosine.
    fn acos(self) -> Self;
    /// Arc tangent.
    fn atan(self) -> Self;
    /// Two-argument arc tangent.
    fn atan2(self, x: Self) -> Self;
    /// Hyperbolic sine.
    fn sinh(self) -> Self;
    /// Hyperbolic cosine.
    fn cosh(self) -> Self;
    /// Hyperbolic tangent.
    fn tanh(self) -> Self;
    /// Hyperbolic arc sine.
    fn asinh(self) -> Self;
    /// Hyperbolic arc cosine.
    fn acosh(self) -> Self;
    /// Hyperbolic arc tangent.
    fn atanh(self) -> Self;
    /// `self` raised to `exponent`.
    fn powf(self, exponent: Self) -> Self;
    /// `e` raised to `self`.
    fn exp(self) -> Self;
    /// Natural logarithm.
    fn ln(self) -> Self;
    /// Base-2 logarithm.
    fn log2(self) -> Self;
    /// Base-10 logarithm.
    fn log10(self) -> Self;
    /// Largest integer not greater than `self`.
    fn floor(self) -> Self;
    /// Smallest integer not less than `self`.
    fn ceil(self) -> Self;
    /// Nearest integer, ties away from zero.
    fn round(self) -> Self;
    /// Nearest integer, ties to even.
    fn round_even(self) -> Self;
    /// Truncate toward zero.
    fn trunc(self) -> Self;
    /// Whether the value is NaN.
    fn is_nan(self) -> bool;
    /// Whether the value is positive or negative infinity.
    fn is_infinite(self) -> bool;
    /// Whether the value is finite.
    fn is_finite(self) -> bool;
    /// Machine epsilon of the binary format as an `f64`.
    fn epsilon() -> f64;
    /// Historic `linalg` tolerance constant for this scalar type.
    fn tolerance_epsilon() -> f64;
}

// The f32 and f64 implementations are written out explicitly: one return per helper and no implicit conversions, following the repository style.

impl Scalar for f32 {
    const ZERO: f32 = 0.0;
    const ONE: f32 = 1.0;

    fn from_f64(value: f64) -> f32 {
        return value as f32;
    }
    fn to_f64(self) -> f64 {
        return self as f64;
    }
    fn abs(self) -> f32 {
        return f32::abs(self);
    }
    fn sqrt(self) -> f32 {
        return f32::sqrt(self);
    }
    fn sin(self) -> f32 {
        return f32::sin(self);
    }
    fn cos(self) -> f32 {
        return f32::cos(self);
    }
    fn tan(self) -> f32 {
        return f32::tan(self);
    }
    fn asin(self) -> f32 {
        return f32::asin(self);
    }
    fn acos(self) -> f32 {
        return f32::acos(self);
    }
    fn atan(self) -> f32 {
        return f32::atan(self);
    }
    fn atan2(self, x: f32) -> f32 {
        return f32::atan2(self, x);
    }
    fn sinh(self) -> f32 {
        return f32::sinh(self);
    }
    fn cosh(self) -> f32 {
        return f32::cosh(self);
    }
    fn tanh(self) -> f32 {
        return f32::tanh(self);
    }
    fn asinh(self) -> f32 {
        return f32::asinh(self);
    }
    fn acosh(self) -> f32 {
        return f32::acosh(self);
    }
    fn atanh(self) -> f32 {
        return f32::atanh(self);
    }
    fn powf(self, exponent: f32) -> f32 {
        return f32::powf(self, exponent);
    }
    fn exp(self) -> f32 {
        return f32::exp(self);
    }
    fn ln(self) -> f32 {
        return f32::ln(self);
    }
    fn log2(self) -> f32 {
        return f32::log2(self);
    }
    fn log10(self) -> f32 {
        return f32::log10(self);
    }
    fn floor(self) -> f32 {
        return f32::floor(self);
    }
    fn ceil(self) -> f32 {
        return f32::ceil(self);
    }
    fn round(self) -> f32 {
        return f32::round(self);
    }
    fn round_even(self) -> f32 {
        return f32::round_ties_even(self);
    }
    fn trunc(self) -> f32 {
        return f32::trunc(self);
    }
    fn is_nan(self) -> bool {
        return f32::is_nan(self);
    }
    fn is_infinite(self) -> bool {
        return f32::is_infinite(self);
    }
    fn is_finite(self) -> bool {
        return f32::is_finite(self);
    }
    fn epsilon() -> f64 {
        return 1.0 / ((1u64 << 23) as f64);
    }
    fn tolerance_epsilon() -> f64 {
        return 1e-7;
    }
}

impl Scalar for f64 {
    const ZERO: f64 = 0.0;
    const ONE: f64 = 1.0;

    fn from_f64(value: f64) -> f64 {
        return value;
    }
    fn to_f64(self) -> f64 {
        return self;
    }
    fn abs(self) -> f64 {
        return f64::abs(self);
    }
    fn sqrt(self) -> f64 {
        return f64::sqrt(self);
    }
    fn sin(self) -> f64 {
        return f64::sin(self);
    }
    fn cos(self) -> f64 {
        return f64::cos(self);
    }
    fn tan(self) -> f64 {
        return f64::tan(self);
    }
    fn asin(self) -> f64 {
        return f64::asin(self);
    }
    fn acos(self) -> f64 {
        return f64::acos(self);
    }
    fn atan(self) -> f64 {
        return f64::atan(self);
    }
    fn atan2(self, x: f64) -> f64 {
        return f64::atan2(self, x);
    }
    fn sinh(self) -> f64 {
        return f64::sinh(self);
    }
    fn cosh(self) -> f64 {
        return f64::cosh(self);
    }
    fn tanh(self) -> f64 {
        return f64::tanh(self);
    }
    fn asinh(self) -> f64 {
        return f64::asinh(self);
    }
    fn acosh(self) -> f64 {
        return f64::acosh(self);
    }
    fn atanh(self) -> f64 {
        return f64::atanh(self);
    }
    fn powf(self, exponent: f64) -> f64 {
        return f64::powf(self, exponent);
    }
    fn exp(self) -> f64 {
        return f64::exp(self);
    }
    fn ln(self) -> f64 {
        return f64::ln(self);
    }
    fn log2(self) -> f64 {
        return f64::log2(self);
    }
    fn log10(self) -> f64 {
        return f64::log10(self);
    }
    fn floor(self) -> f64 {
        return f64::floor(self);
    }
    fn ceil(self) -> f64 {
        return f64::ceil(self);
    }
    fn round(self) -> f64 {
        return f64::round(self);
    }
    fn round_even(self) -> f64 {
        return f64::round_ties_even(self);
    }
    fn trunc(self) -> f64 {
        return f64::trunc(self);
    }
    fn is_nan(self) -> bool {
        return f64::is_nan(self);
    }
    fn is_infinite(self) -> bool {
        return f64::is_infinite(self);
    }
    fn is_finite(self) -> bool {
        return f64::is_finite(self);
    }
    fn epsilon() -> f64 {
        return f64::EPSILON;
    }
    fn tolerance_epsilon() -> f64 {
        return 1e-15;
    }
}

impl Scalar for f16 {
    const ZERO: f16 = f16::ZERO;
    const ONE: f16 = f16 { bits: 0x3c00 };

    fn from_f64(value: f64) -> f16 {
        return f16::from_f64(value);
    }
    fn to_f64(self) -> f64 {
        return f16::to_f64(self);
    }
    fn abs(self) -> f16 {
        if self.to_f64() < 0.0 {
            return -self;
        }
        return self;
    }
    fn sqrt(self) -> f16 {
        return f16::from_f64(self.to_f64().sqrt());
    }
    fn sin(self) -> f16 {
        return f16::from_f64(self.to_f64().sin());
    }
    fn cos(self) -> f16 {
        return f16::from_f64(self.to_f64().cos());
    }
    fn tan(self) -> f16 {
        return f16::from_f64(self.to_f64().tan());
    }
    fn asin(self) -> f16 {
        return f16::from_f64(self.to_f64().asin());
    }
    fn acos(self) -> f16 {
        return f16::from_f64(self.to_f64().acos());
    }
    fn atan(self) -> f16 {
        return f16::from_f64(self.to_f64().atan());
    }
    fn atan2(self, x: f16) -> f16 {
        return f16::from_f64(self.to_f64().atan2(x.to_f64()));
    }
    fn sinh(self) -> f16 {
        return f16::from_f64(self.to_f64().sinh());
    }
    fn cosh(self) -> f16 {
        return f16::from_f64(self.to_f64().cosh());
    }
    fn tanh(self) -> f16 {
        return f16::from_f64(self.to_f64().tanh());
    }
    fn asinh(self) -> f16 {
        return f16::from_f64(self.to_f64().asinh());
    }
    fn acosh(self) -> f16 {
        return f16::from_f64(self.to_f64().acosh());
    }
    fn atanh(self) -> f16 {
        return f16::from_f64(self.to_f64().atanh());
    }
    fn powf(self, exponent: f16) -> f16 {
        return f16::from_f64(self.to_f64().powf(exponent.to_f64()));
    }
    fn exp(self) -> f16 {
        return f16::from_f64(self.to_f64().exp());
    }
    fn ln(self) -> f16 {
        return f16::from_f64(self.to_f64().ln());
    }
    fn log2(self) -> f16 {
        return f16::from_f64(self.to_f64().log2());
    }
    fn log10(self) -> f16 {
        return f16::from_f64(self.to_f64().log10());
    }
    fn floor(self) -> f16 {
        return f16::from_f64(self.to_f64().floor());
    }
    fn ceil(self) -> f16 {
        return f16::from_f64(self.to_f64().ceil());
    }
    fn round(self) -> f16 {
        return f16::from_f64(self.to_f64().round());
    }
    fn round_even(self) -> f16 {
        return f16::from_f64(self.to_f64().round_ties_even());
    }
    fn trunc(self) -> f16 {
        return f16::from_f64(self.to_f64().trunc());
    }
    fn is_nan(self) -> bool {
        return f16::is_nan(self);
    }
    fn is_infinite(self) -> bool {
        return f16::is_infinite(self);
    }
    fn is_finite(self) -> bool {
        return f16::is_finite(self);
    }
    fn epsilon() -> f64 {
        return 1.0 / ((1u64 << 10) as f64);
    }
    fn tolerance_epsilon() -> f64 {
        return 1e-3;
    }
}
