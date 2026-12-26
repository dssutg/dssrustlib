//! Minimal IEEE 754 binary16 value used by the `f16` generic instantiations.

use std::fmt;

/// IEEE 754 binary16 (half precision) floating point value.
/// The wrapped bits follow the standard layout: one sign bit, five exponent bits, and ten fraction bits.
#[derive(Clone, Copy)]
pub struct f16 {
    bits: u16,
}

impl f16 {
    /// The positive zero value (`0x0000`).
    pub const ZERO: f16 = f16 { bits: 0 };

    /// The smallest finite negative value, used as a monotonicity seed.
    pub const MIN: f16 = f16 { bits: 0xfbff };

    /// Constructs a half value from its raw IEEE 754 binary16 bit pattern.
    pub fn from_bits(bits: u16) -> f16 {
        return f16 { bits };
    }

    /// Returns the raw IEEE 754 binary16 bit pattern.
    pub fn to_bits(self) -> u16 {
        return self.bits;
    }

    /// Converts an `f64` to binary16 using round-to-nearest, ties-to-even.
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

        // Subnormal half: the unit is 2^-24, so shift the 53-bit significand right by (28 - exp) bits and round.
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

    /// Converts this half value to an exactly representing `f64`.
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
}

impl PartialEq for f16 {
    fn eq(&self, other: &f16) -> bool {
        let a = self.to_f64();
        let b = other.to_f64();
        return a == b;
    }
}

impl PartialOrd for f16 {
    fn partial_cmp(&self, other: &f16) -> Option<std::cmp::Ordering> {
        let a = self.to_f64();
        let b = other.to_f64();
        return a.partial_cmp(&b);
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
