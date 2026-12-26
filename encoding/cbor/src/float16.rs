//! IEEE 754 binary16 support.
//! Rust's primitive `f16` type is still unstable, so the CBOR crate defines its own transparent [`f16`] bit wrapper and implements the conversions needed by the encoder, decoder and diagnostic formatter explicitly.

/// A raw IEEE 754 binary16 value, stored as its 16-bit pattern.
/// Equality compares the raw bit pattern, so positive and negative zero and NaN payloads stay distinct.
#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct f16(pub u16);

impl f16 {
    /// Creates an `f16` from its raw 16-bit IEEE representation.
    pub fn from_bits(bits: u16) -> Self {
        return f16(bits);
    }

    /// Returns the raw 16-bit IEEE representation.
    pub fn to_bits(self) -> u16 {
        return self.0;
    }

    /// Converts an `f64` to `f16` using IEEE round-to-nearest-even.
    pub fn from_f64(value: f64) -> Self {
        let bits = value.to_bits();
        let sign = ((bits >> 63) & 1) as u16;
        let exp = ((bits >> 52) & 0x7ff) as i32;
        let frac = bits & 0x000f_ffff_ffff_ffff;

        if exp == 0x7ff {
            if frac == 0 {
                return f16((sign << 15) | 0x7c00);
            }
            let mut f16_frac = ((frac >> 42) & 0x3ff) as u16;
            // A NaN always carries a set quiet bit after conversion.
            f16_frac |= 0x200;
            return f16((sign << 15) | 0x7e00 | (f16_frac & 0x3ff));
        }

        if exp == 0 {
            // f64 zero and subnormals are far below the smallest f16 value.
            return f16(sign << 15);
        }

        let unbiased = exp - 1023;
        let sig: u64 = (1u64 << 52) | frac;

        if unbiased > 15 {
            return f16((sign << 15) | 0x7c00);
        }

        if unbiased >= -14 {
            let shifted = sig >> 42;
            let rem = sig & ((1u64 << 42) - 1);
            let half = 1u64 << 41;
            let mut rounded = shifted;
            if rem > half || (rem == half && (shifted & 1) != 0) {
                rounded += 1;
            }
            let mut out_exp = (unbiased + 15) as u16;
            if rounded == (1u64 << 11) {
                rounded >>= 1;
                out_exp += 1;
                if out_exp > 30 {
                    return f16((sign << 15) | 0x7c00);
                }
            }
            let frac16 = (rounded as u16) & 0x3ff;
            return f16((sign << 15) | (out_exp << 10) | frac16);
        }

        // Subnormal f16 (or underflow to zero). The value in units of 2^-24 is sig * 2^(unbiased - 28).
        let shift = 28 - unbiased;
        if shift >= 54 {
            return f16(sign << 15);
        }
        let units: u128 = sig as u128;
        let sh = shift as u32;
        let quotient = units >> sh;
        let rem = units & ((1u128 << sh) - 1);
        let half = 1u128 << (sh - 1);
        let mut rounded = quotient;
        if rem > half || (rem == half && (quotient & 1) != 0) {
            rounded += 1;
        }
        let frac16 = rounded as u16;
        return f16((sign << 15) | frac16);
    }

    /// Converts an `f32` to `f16` using IEEE round-to-nearest-even.
    pub fn from_f32(value: f32) -> Self {
        return f16::from_f64(f32_to_f64_exact(value));
    }

    /// Converts an `f16` to `f64` exactly, preserving NaN payload bits.
    pub fn to_f64(self) -> f64 {
        let bits = self.0;
        let sign = ((bits >> 15) & 1) as u64;
        let exp = ((bits >> 10) & 0x1f) as i32;
        let frac = (bits & 0x3ff) as u64;

        if exp == 0x1f {
            if frac == 0 {
                return f64::from_bits((sign << 63) | (0x7ffu64 << 52));
            }
            let frac64 = ((frac << 42) & 0x000f_ffff_ffff_ffff) | (1u64 << 51);
            return f64::from_bits((sign << 63) | (0x7ffu64 << 52) | frac64);
        }

        if exp == 0 {
            if frac == 0 {
                return f64::from_bits(sign << 63);
            }
            // Normalize the subnormal binary16 significand.
            let mut k: i32 = 9;
            while k >= 0 && ((frac >> k) & 1) == 0 {
                k -= 1;
            }
            let unbiased = k - 24;
            let exp64 = (unbiased + 1023) as u64;
            let frac64 = (frac << (52 - k)) & 0x000f_ffff_ffff_ffff;
            return f64::from_bits((sign << 63) | (exp64 << 52) | frac64);
        }

        let unbiased = exp - 15;
        let exp64 = (unbiased + 1023) as u64;
        let frac64 = (frac << 42) & 0x000f_ffff_ffff_ffff;
        return f64::from_bits((sign << 63) | (exp64 << 52) | frac64);
    }

    /// Converts an `f16` to `f32` exactly.
    pub fn to_f32(self) -> f32 {
        return exact_f64_to_f32(f16::to_f64(self));
    }

    /// Returns true when the value is NaN.
    pub fn is_nan(self) -> bool {
        let exp = (self.0 >> 10) & 0x1f;
        let frac = self.0 & 0x3ff;
        return exp == 0x1f && frac != 0;
    }

    /// Returns true when the value is positive or negative infinity.
    pub fn is_infinite(self) -> bool {
        let exp = (self.0 >> 10) & 0x1f;
        let frac = self.0 & 0x3ff;
        return exp == 0x1f && frac == 0;
    }
}

/// Exact f32 -> f64 conversion; Rust's `as` does the same for finite values, and this bit-level form also keeps the NaN payload mapping deterministic.
pub(crate) fn f32_to_f64_exact(value: f32) -> f64 {
    let bits = value.to_bits();
    let sign = ((bits >> 31) & 1) as u64;
    let exp = (bits >> 23) & 0xff;
    let frac = (bits & 0x7f_ffff) as u64;

    if exp == 0xff {
        // The masked f32 mantissa is widened by 29 zero bits below.
        if frac == 0 {
            return f64::from_bits((sign << 63) | (0x7ffu64 << 52));
        }
        let mut frac64 = frac << 29;
        frac64 |= 1u64 << 51;
        frac64 &= 0x000f_ffff_ffff_ffff;
        return f64::from_bits((sign << 63) | (0x7ffu64 << 52) | frac64);
    }

    if exp == 0 {
        if frac == 0 {
            return f64::from_bits(sign << 63);
        }
        // Normalize f32 subnormal.
        let mut k: i32 = 22;
        while k >= 0 && ((frac >> k) & 1) == 0 {
            k -= 1;
        }
        let unbiased = k - 149;
        let exp64 = (unbiased + 1023) as u64;
        let frac64 = (frac << (52 - k)) & 0x000f_ffff_ffff_ffff;
        return f64::from_bits((sign << 63) | (exp64 << 52) | frac64);
    }

    let unbiased = exp as i32 - 127;
    let exp64 = (unbiased + 1023) as u64;
    let frac64 = frac << 29;
    return f64::from_bits((sign << 63) | (exp64 << 52) | frac64);
}

/// Exact f64 -> f32 conversion used by `f16::to_f32` where the f64 came from a binary16 value and therefore fits without rounding.
fn exact_f64_to_f32(value: f64) -> f32 {
    let bits = value.to_bits();
    let sign = ((bits >> 63) & 1) as u32;
    let exp = ((bits >> 52) & 0x7ff) as u32;
    let frac = bits & 0x000f_ffff_ffff_ffff;

    if exp == 0x7ff {
        if frac == 0 {
            return f32::from_bits((sign << 31) | (0xffu32 << 23));
        }
        let mut frac32 = ((frac >> 29) & 0x7f_ffff) as u32;
        frac32 |= 1u32 << 22;
        return f32::from_bits((sign << 31) | (0xffu32 << 23) | frac32);
    }
    if exp == 0 {
        return f32::from_bits(sign << 31);
    }
    let unbiased = exp as i32 - 1023;
    let exp32 = (unbiased + 127) as u32;
    let frac32 = ((frac >> 29) & 0x7f_ffff) as u32;
    return f32::from_bits((sign << 31) | (exp32 << 23) | frac32);
}

/// Converts an `f64` to `f32` using IEEE round-to-nearest-even.
/// Used by deterministic encoding to check whether an f64 value survives a narrowing round trip unchanged.
pub fn f64_to_f32(value: f64) -> f32 {
    let bits = value.to_bits();
    let sign = ((bits >> 63) & 1) as u32;
    let exp = ((bits >> 52) & 0x7ff) as i32;
    let frac = bits & 0x000f_ffff_ffff_ffff;

    if exp == 0x7ff {
        if frac == 0 {
            return f32::from_bits((sign << 31) | (0xffu32 << 23));
        }
        let mut frac32 = ((frac >> 29) & 0x7f_ffff) as u32;
        frac32 |= 1u32 << 22;
        return f32::from_bits((sign << 31) | (0xffu32 << 23) | frac32);
    }

    if exp == 0 {
        return f32::from_bits(sign << 31);
    }

    let unbiased = exp - 1023;
    let sig: u64 = (1u64 << 52) | frac;

    if unbiased > 127 {
        return f32::from_bits((sign << 31) | (0xffu32 << 23));
    }

    if unbiased >= -126 {
        let shifted = sig >> 29;
        let rem = sig & ((1u64 << 29) - 1);
        let half = 1u64 << 28;
        let mut rounded = shifted;
        if rem > half || (rem == half && (shifted & 1) != 0) {
            rounded += 1;
        }
        let mut out_exp = (unbiased + 127) as u32;
        if rounded == (1u64 << 24) {
            rounded >>= 1;
            out_exp += 1;
            if out_exp > 254 {
                return f32::from_bits((sign << 31) | (0xffu32 << 23));
            }
        }
        let frac32 = (rounded as u32) & 0x7f_ffff;
        return f32::from_bits((sign << 31) | (out_exp << 23) | frac32);
    }

    // Subnormal f32: value in units of 2^-149 is sig * 2^(unbiased + 97).
    let shift = -(unbiased + 97);
    if shift >= 54 {
        return f32::from_bits(sign << 31);
    }
    let sh = shift as u32;
    let units: u128 = sig as u128;
    let quotient = units >> sh;
    let rem = units & ((1u128 << sh) - 1);
    let half = 1u128 << (sh - 1);
    let mut rounded = quotient;
    if rem > half || (rem == half && (quotient & 1) != 0) {
        rounded += 1;
    }
    let frac32 = rounded as u32;
    return f32::from_bits((sign << 31) | frac32);
}
