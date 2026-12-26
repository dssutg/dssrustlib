//! Complex number types, the half-precision `f16` backing type, and the helper trait used by the generic entry points.

/// An IEEE-754 binary16 half-precision floating-point value.
#[derive(Clone, Copy, Default)]
pub struct f16 {
    /// The raw IEEE-754 binary16 bit pattern.
    pub bits: u16,
}

impl f16 {
    /// Positive zero (`0x0000`).
    pub const ZERO: f16 = f16 { bits: 0x0000 };
    /// One (`0x3c00`).
    pub const ONE: f16 = f16 { bits: 0x3c00 };
    /// Positive infinity (`0x7c00`).
    pub const INF: f16 = f16 { bits: 0x7c00 };
    /// Canonical quiet NaN (`0x7e00`).
    pub const NAN: f16 = f16 { bits: 0x7e00 };

    /// Construct from raw bits.
    pub fn from_bits(bits: u16) -> f16 {
        return f16 { bits };
    }

    /// Return the raw bits.
    pub fn to_bits(self) -> u16 {
        return self.bits;
    }

    /// Convert an `f64` to `f16`, rounding to nearest with ties to even.
    pub fn from_f64(v: f64) -> f16 {
        let bits = v.to_bits();
        let sign = ((bits >> 63) & 1) as u16;
        let exp = ((bits >> 52) & 0x7ff) as i32;
        let mant = bits & ((1u64 << 52) - 1);

        if exp == 0x7ff {
            if mant != 0 {
                return f16 {
                    bits: (sign << 15) | 0x7e00,
                };
            }
            return f16 {
                bits: (sign << 15) | 0x7c00,
            };
        }
        if exp == 0 && mant == 0 {
            return f16 { bits: sign << 15 };
        }

        let mut e: i32;
        let sig: u64;
        if exp == 0 {
            let mut m = mant;
            let mut shift = 0i32;
            while (m & (1u64 << 52)) == 0 {
                m <<= 1;
                shift += 1;
            }
            sig = m;
            e = 1 - 1023 - shift;
        } else {
            sig = mant | (1u64 << 52);
            e = exp - 1023;
        }

        if e > 15 {
            return f16 {
                bits: (sign << 15) | 0x7c00,
            };
        }

        let shift: i32;
        if e >= -14 {
            shift = 42;
        } else {
            shift = 28 - e;
        }
        if shift > 63 {
            return f16 { bits: sign << 15 };
        }

        let rounded = round_shift_right(sig, shift as u32);
        let mut q = rounded;
        if e >= -14 {
            if q >= 2048 {
                q >>= 1;
                e += 1;
                if e > 15 {
                    return f16 {
                        bits: (sign << 15) | 0x7c00,
                    };
                }
            }
            let exp_bits = (e + 15) as u16;
            if exp_bits >= 31 {
                return f16 {
                    bits: (sign << 15) | 0x7c00,
                };
            }
            return f16 {
                bits: (sign << 15) | (exp_bits << 10) | ((q as u16) & 0x3ff),
            };
        }
        if q >= 1024 {
            return f16 {
                bits: (sign << 15) | (1 << 10),
            };
        }
        return f16 {
            bits: (sign << 15) | (q as u16),
        };
    }

    /// Convert an `f32` to `f16`.
    pub fn from_f32(v: f32) -> f16 {
        return f16::from_f64(v as f64);
    }

    /// Convert to `f64`.
    pub fn to_f64(self) -> f64 {
        let sign = ((self.bits >> 15) & 1) as u64;
        let exp = ((self.bits >> 10) & 0x1f) as i32;
        let mant = (self.bits & 0x3ff) as u64;
        if exp == 0x1f {
            if mant != 0 {
                return f64::from_bits((sign << 63) | 0x7ff8_0000_0000_0000 | (mant << 42));
            }
            return f64::from_bits((sign << 63) | 0x7ff0_0000_0000_0000);
        }
        if exp == 0 {
            if mant == 0 {
                return f64::from_bits(sign << 63);
            }
            let v = (mant as f64) * 2.0f64.powi(-24);
            if sign != 0 {
                return -v;
            }
            return v;
        }
        let f64_exp = (exp + 1008) as u64;
        let f64_mant = mant << 42;
        return f64::from_bits((sign << 63) | (f64_exp << 52) | f64_mant);
    }

    /// Convert to `f32`.
    pub fn to_f32(self) -> f32 {
        return self.to_f64() as f32;
    }

    /// Return whether this value is NaN.
    pub fn is_nan(self) -> bool {
        let exp = (self.bits >> 10) & 0x1f;
        let mant = self.bits & 0x3ff;
        return exp == 0x1f && mant != 0;
    }

    /// Return whether this value is positive or negative infinity.
    pub fn is_inf(self) -> bool {
        let exp = (self.bits >> 10) & 0x1f;
        let mant = self.bits & 0x3ff;
        return exp == 0x1f && mant == 0;
    }

    /// Return whether this value is finite.
    pub fn is_finite(self) -> bool {
        return ((self.bits >> 10) & 0x1f) != 0x1f;
    }

    /// Return the sign bit.
    pub fn sign_bit(self) -> bool {
        return (self.bits >> 15) != 0;
    }

    /// Return the absolute value.
    pub fn abs(self) -> f16 {
        return f16 {
            bits: self.bits & 0x7fff,
        };
    }

    /// Return the negation.
    pub fn neg(self) -> f16 {
        return f16 {
            bits: self.bits ^ 0x8000,
        };
    }

    /// Copy the sign of `sign` onto the magnitude of `self`.
    pub fn copysign(self, sign: f16) -> f16 {
        return f16 {
            bits: (self.bits & 0x7fff) | (sign.bits & 0x8000),
        };
    }

    /// Add two half-precision values.
    pub fn add(self, rhs: f16) -> f16 {
        return f16::from_f32(self.to_f32() + rhs.to_f32());
    }

    /// Subtract two half-precision values.
    pub fn sub(self, rhs: f16) -> f16 {
        return f16::from_f32(self.to_f32() - rhs.to_f32());
    }

    /// Multiply two half-precision values.
    pub fn mul(self, rhs: f16) -> f16 {
        return f16::from_f32(self.to_f32() * rhs.to_f32());
    }

    /// Divide two half-precision values.
    pub fn div(self, rhs: f16) -> f16 {
        return f16::from_f32(self.to_f32() / rhs.to_f32());
    }

    /// Square root of a half-precision value.
    pub fn sqrt(self) -> f16 {
        return f16::from_f32(self.to_f32().sqrt());
    }
}

fn round_shift_right(v: u64, shift: u32) -> u64 {
    if shift == 0 {
        return v;
    }
    if shift >= 64 {
        return 0;
    }
    let q = v >> shift;
    let mask = (1u64 << shift) - 1;
    let rem = v & mask;
    let half = 1u64 << (shift - 1);
    if rem > half || (rem == half && (q & 1) != 0) {
        return q + 1;
    }
    return q;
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

impl std::fmt::Debug for f16 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return write!(f, "f16({})", self.to_f64());
    }
}

/// A 32-bit complex number with half-precision components.
#[derive(Clone, Copy, Debug, Default)]
pub struct complex32 {
    /// Real component.
    pub real: f16,
    /// Imaginary component.
    pub imag: f16,
}

/// A 64-bit complex number with single-precision components.
#[derive(Clone, Copy, Debug, Default)]
pub struct complex64 {
    /// Real component.
    pub real: f32,
    /// Imaginary component.
    pub imag: f32,
}

/// A 128-bit complex number with double-precision components.
#[derive(Clone, Copy, Debug, Default)]
pub struct complex128 {
    /// Real component.
    pub real: f64,
    /// Imaginary component.
    pub imag: f64,
}

impl complex32 {
    /// Construct a complex number from its components.
    pub fn new(real: f16, imag: f16) -> complex32 {
        return complex32 { real, imag };
    }

    /// Convert to `complex128`.
    pub fn to_complex128(self) -> complex128 {
        return complex128::new(self.real.to_f64(), self.imag.to_f64());
    }

    /// Convert from `complex128`.
    pub fn from_complex128(z: complex128) -> complex32 {
        return complex32::new(f16::from_f64(z.real), f16::from_f64(z.imag));
    }
}

impl complex64 {
    /// Construct a complex number from its components.
    pub fn new(real: f32, imag: f32) -> complex64 {
        return complex64 { real, imag };
    }

    /// Convert to `complex128`.
    pub fn to_complex128(self) -> complex128 {
        return complex128::new(self.real as f64, self.imag as f64);
    }

    /// Convert from `complex128`.
    pub fn from_complex128(z: complex128) -> complex64 {
        return complex64::new(z.real as f32, z.imag as f32);
    }
}

impl complex128 {
    /// Construct a complex number from its components.
    pub fn new(real: f64, imag: f64) -> complex128 {
        return complex128 { real, imag };
    }

    /// Return this value unchanged (identity conversion).
    pub fn to_complex128(self) -> complex128 {
        return self;
    }

    /// Return this value unchanged (identity conversion).
    pub fn from_complex128(z: complex128) -> complex128 {
        return z;
    }
}

impl PartialEq for complex32 {
    fn eq(&self, other: &complex32) -> bool {
        return self.real == other.real && self.imag == other.imag;
    }
}

impl PartialEq for complex64 {
    fn eq(&self, other: &complex64) -> bool {
        return self.real == other.real && self.imag == other.imag;
    }
}

impl PartialEq for complex128 {
    fn eq(&self, other: &complex128) -> bool {
        return self.real == other.real && self.imag == other.imag;
    }
}

impl std::ops::Add for complex128 {
    type Output = complex128;
    fn add(self, rhs: complex128) -> complex128 {
        return complex128::new(self.real + rhs.real, self.imag + rhs.imag);
    }
}

impl std::ops::Sub for complex128 {
    type Output = complex128;
    fn sub(self, rhs: complex128) -> complex128 {
        return complex128::new(self.real - rhs.real, self.imag - rhs.imag);
    }
}

impl std::ops::Sub<f64> for complex128 {
    type Output = complex128;
    fn sub(self, rhs: f64) -> complex128 {
        return complex128::new(self.real - rhs, self.imag);
    }
}

impl std::ops::Mul for complex128 {
    type Output = complex128;
    fn mul(self, rhs: complex128) -> complex128 {
        let x = self.real * rhs.real;
        let y = self.imag * rhs.imag;
        let z = self.imag * rhs.real;
        let w = self.real * rhs.imag;
        return complex128::new(x - y, z + w);
    }
}

impl std::ops::Div for complex128 {
    type Output = complex128;
    fn div(self, rhs: complex128) -> complex128 {
        return crate::cmplx::quo_complex128(self, rhs);
    }
}

impl std::ops::Neg for complex128 {
    type Output = complex128;
    fn neg(self) -> complex128 {
        return complex128::new(-self.real, -self.imag);
    }
}

impl std::ops::Add for complex64 {
    type Output = complex64;
    fn add(self, rhs: complex64) -> complex64 {
        return complex64::new(self.real + rhs.real, self.imag + rhs.imag);
    }
}

impl std::ops::Sub for complex64 {
    type Output = complex64;
    fn sub(self, rhs: complex64) -> complex64 {
        return complex64::new(self.real - rhs.real, self.imag - rhs.imag);
    }
}

impl std::ops::Mul for complex64 {
    type Output = complex64;
    fn mul(self, rhs: complex64) -> complex64 {
        let x = self.real * rhs.real;
        let y = self.imag * rhs.imag;
        let z = self.imag * rhs.real;
        let w = self.real * rhs.imag;
        return complex64::new(x - y, z + w);
    }
}

impl std::ops::Div for complex64 {
    type Output = complex64;
    fn div(self, rhs: complex64) -> complex64 {
        return crate::cmplx::quo_complex64(self, rhs);
    }
}

impl std::ops::Neg for complex64 {
    type Output = complex64;
    fn neg(self) -> complex64 {
        return complex64::new(-self.real, -self.imag);
    }
}

impl std::ops::Add for complex32 {
    type Output = complex32;
    fn add(self, rhs: complex32) -> complex32 {
        return complex32::new(self.real.add(rhs.real), self.imag.add(rhs.imag));
    }
}

impl std::ops::Sub for complex32 {
    type Output = complex32;
    fn sub(self, rhs: complex32) -> complex32 {
        return complex32::new(self.real.sub(rhs.real), self.imag.sub(rhs.imag));
    }
}

impl std::ops::Mul for complex32 {
    type Output = complex32;
    fn mul(self, rhs: complex32) -> complex32 {
        let x = self.real.mul(rhs.real);
        let y = self.imag.mul(rhs.imag);
        let z = self.imag.mul(rhs.real);
        let w = self.real.mul(rhs.imag);
        return complex32::new(x.sub(y), z.add(w));
    }
}

impl std::ops::Div for complex32 {
    type Output = complex32;
    fn div(self, rhs: complex32) -> complex32 {
        return crate::cmplx::quo_complex32(self, rhs);
    }
}

impl std::ops::Neg for complex32 {
    type Output = complex32;
    fn neg(self) -> complex32 {
        return complex32::new(self.real.neg(), self.imag.neg());
    }
}

/// Helper trait for the generic complex entry points.
/// Rust has no overload sets, so the generic functions dispatch through this trait while the concrete `*_complex32`/`*_complex64`/ `*_complex128` procedures remain available.
pub trait Complex: Copy + PartialEq {
    /// The component float type (`f16`, `f32` or `f64`).
    type Float: Copy;

    /// Construct a complex value from components.
    fn new(real: Self::Float, imag: Self::Float) -> Self;
    /// Return the real component.
    fn real(self) -> Self::Float;
    /// Return the imaginary component.
    fn imag(self) -> Self::Float;
    /// Convert to `complex128`.
    fn to_complex128(self) -> complex128;
    /// Convert from `complex128`.
    fn from_complex128(z: complex128) -> Self;
    /// Convert a component to `f64`.
    fn float_to_f64(v: Self::Float) -> f64;
    /// Convert an `f64` to a component.
    fn float_from_f64(v: f64) -> Self::Float;
    /// Return the magnitude.
    fn abs_value(self) -> Self::Float;
    /// Return the phase angle.
    fn phase_value(self) -> Self::Float;
    /// Return whether either component is infinite.
    fn is_inf_value(self) -> bool;
    /// Return whether the value is NaN and not infinite.
    fn is_nan_value(self) -> bool;
    /// Return the complex conjugate.
    fn conj_value(self) -> Self;
    /// Return the negation.
    fn neg_value(self) -> Self;
    /// Add two values.
    fn add_value(self, rhs: Self) -> Self;
    /// Subtract two values.
    fn sub_value(self, rhs: Self) -> Self;
    /// Multiply two values.
    fn mul_value(self, rhs: Self) -> Self;
    /// Divide two values.
    fn div_value(self, rhs: Self) -> Self;
}

impl Complex for complex128 {
    type Float = f64;

    fn new(real: f64, imag: f64) -> complex128 {
        return complex128::new(real, imag);
    }
    fn real(self) -> f64 {
        return self.real;
    }
    fn imag(self) -> f64 {
        return self.imag;
    }
    fn to_complex128(self) -> complex128 {
        return self;
    }
    fn from_complex128(z: complex128) -> complex128 {
        return z;
    }
    fn float_to_f64(v: f64) -> f64 {
        return v;
    }
    fn float_from_f64(v: f64) -> f64 {
        return v;
    }
    fn abs_value(self) -> f64 {
        return crate::cmplx::abs_complex128(self);
    }
    fn phase_value(self) -> f64 {
        return crate::cmplx::phase_complex128(self);
    }
    fn is_inf_value(self) -> bool {
        return crate::cmplx::is_inf_complex128(self);
    }
    fn is_nan_value(self) -> bool {
        return crate::cmplx::is_nan_complex128(self);
    }
    fn conj_value(self) -> complex128 {
        return complex128::new(self.real, -self.imag);
    }
    fn neg_value(self) -> complex128 {
        return -self;
    }
    fn add_value(self, rhs: complex128) -> complex128 {
        return self + rhs;
    }
    fn sub_value(self, rhs: complex128) -> complex128 {
        return self - rhs;
    }
    fn mul_value(self, rhs: complex128) -> complex128 {
        return self * rhs;
    }
    fn div_value(self, rhs: complex128) -> complex128 {
        return self / rhs;
    }
}

impl Complex for complex64 {
    type Float = f32;

    fn new(real: f32, imag: f32) -> complex64 {
        return complex64::new(real, imag);
    }
    fn real(self) -> f32 {
        return self.real;
    }
    fn imag(self) -> f32 {
        return self.imag;
    }
    fn to_complex128(self) -> complex128 {
        return complex128::new(self.real as f64, self.imag as f64);
    }
    fn from_complex128(z: complex128) -> complex64 {
        return complex64::new(z.real as f32, z.imag as f32);
    }
    fn float_to_f64(v: f32) -> f64 {
        return v as f64;
    }
    fn float_from_f64(v: f64) -> f32 {
        return v as f32;
    }
    fn abs_value(self) -> f32 {
        return crate::cmplx::abs_complex64(self);
    }
    fn phase_value(self) -> f32 {
        return crate::cmplx::phase_complex64(self);
    }
    fn is_inf_value(self) -> bool {
        return crate::cmplx::is_inf_complex64(self);
    }
    fn is_nan_value(self) -> bool {
        return crate::cmplx::is_nan_complex64(self);
    }
    fn conj_value(self) -> complex64 {
        return complex64::new(self.real, -self.imag);
    }
    fn neg_value(self) -> complex64 {
        return -self;
    }
    fn add_value(self, rhs: complex64) -> complex64 {
        return self + rhs;
    }
    fn sub_value(self, rhs: complex64) -> complex64 {
        return self - rhs;
    }
    fn mul_value(self, rhs: complex64) -> complex64 {
        return self * rhs;
    }
    fn div_value(self, rhs: complex64) -> complex64 {
        return self / rhs;
    }
}

impl Complex for complex32 {
    type Float = f16;

    fn new(real: f16, imag: f16) -> complex32 {
        return complex32::new(real, imag);
    }
    fn real(self) -> f16 {
        return self.real;
    }
    fn imag(self) -> f16 {
        return self.imag;
    }
    fn to_complex128(self) -> complex128 {
        return complex128::new(self.real.to_f64(), self.imag.to_f64());
    }
    fn from_complex128(z: complex128) -> complex32 {
        return complex32::new(f16::from_f64(z.real), f16::from_f64(z.imag));
    }
    fn float_to_f64(v: f16) -> f64 {
        return v.to_f64();
    }
    fn float_from_f64(v: f64) -> f16 {
        return f16::from_f64(v);
    }
    fn abs_value(self) -> f16 {
        return crate::cmplx::abs_complex32(self);
    }
    fn phase_value(self) -> f16 {
        return crate::cmplx::phase_complex32(self);
    }
    fn is_inf_value(self) -> bool {
        return crate::cmplx::is_inf_complex32(self);
    }
    fn is_nan_value(self) -> bool {
        return crate::cmplx::is_nan_complex32(self);
    }
    fn conj_value(self) -> complex32 {
        return complex32::new(self.real, self.imag.neg());
    }
    fn neg_value(self) -> complex32 {
        return -self;
    }
    fn add_value(self, rhs: complex32) -> complex32 {
        return self + rhs;
    }
    fn sub_value(self, rhs: complex32) -> complex32 {
        return self - rhs;
    }
    fn mul_value(self, rhs: complex32) -> complex32 {
        return self * rhs;
    }
    fn div_value(self, rhs: complex32) -> complex32 {
        return self / rhs;
    }
}
