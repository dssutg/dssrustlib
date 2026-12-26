//! Fixed-point number type and operations.

use std::mem::size_of;

/// A fixed-point number with an integer backing type `Backing` and `Fraction_Width` fractional bits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fixed<Backing, const Fraction_Width: u32> {
    /// The raw two's-complement (or unsigned) fixed-point representation.
    pub i: Backing,
}

/// Fixed-point with 4 integer bits and 4 fractional bits in an `i8`.
pub type Fixed4_4 = Fixed<i8, 4>;
/// Fixed-point with 5 integer bits and 3 fractional bits in an `i8`.
pub type Fixed5_3 = Fixed<i8, 3>;
/// Fixed-point with 6 integer bits and 2 fractional bits in an `i8`.
pub type Fixed6_2 = Fixed<i8, 2>;
/// Fixed-point with 7 integer bits and 1 fractional bit in an `i8`.
pub type Fixed7_1 = Fixed<i8, 1>;
/// Fixed-point with 8 integer bits and 8 fractional bits in an `i16`.
pub type Fixed8_8 = Fixed<i16, 8>;
/// Fixed-point with 13 integer bits and 3 fractional bits in an `i16`.
pub type Fixed13_3 = Fixed<i16, 3>;
/// Fixed-point with 16 integer bits and 16 fractional bits in an `i32`.
pub type Fixed16_16 = Fixed<i32, 16>;
/// Fixed-point with 26 integer bits and 6 fractional bits in an `i32`.
pub type Fixed26_6 = Fixed<i32, 6>;
/// Fixed-point with 32 integer bits and 32 fractional bits in an `i64`.
pub type Fixed32_32 = Fixed<i64, 32>;
/// Fixed-point with 52 integer bits and 12 fractional bits in an `i64`.
pub type Fixed52_12 = Fixed<i64, 12>;

/// Integer backing operations needed by [`Fixed`].
pub trait Fixed_Backing: Copy + PartialEq + PartialOrd {
    /// Width of the backing integer in bits.
    const BITS: u32;
    /// Whether the backing integer is signed.
    const IS_SIGNED: bool;

    /// Return the zero value.
    fn zero() -> Self;
    /// Return the one value.
    fn one() -> Self;
    /// Return the minimum representable value.
    fn min_value() -> Self;
    /// Return the maximum representable value.
    fn max_value() -> Self;
    /// Return all bits set.
    fn all_ones() -> Self;
    /// Convert from an `i128`, truncating to the backing width.
    fn from_i128(v: i128) -> Self;
    /// Convert from a `u128`, truncating to the backing width.
    fn from_u128(v: u128) -> Self;
    /// Convert from an `f64` with Rust's saturating integer cast.
    fn from_f64_cast(v: f64) -> Self;
    /// Convert to `f64`.
    fn to_f64(self) -> f64;
    /// Convert to `i128`, sign-extending signed types.
    fn to_i128(self) -> i128;
    /// Return the magnitude as a `u128`.
    fn magnitude_u128(self) -> u128;
    /// Return whether the value is negative.
    fn is_negative(self) -> bool;
    /// Return whether the value is zero.
    fn is_zero(self) -> bool;
    /// Wrapping addition.
    fn wrapping_add(self, rhs: Self) -> Self;
    /// Wrapping subtraction.
    fn wrapping_sub(self, rhs: Self) -> Self;
    /// Bitwise and.
    fn bit_and(self, rhs: Self) -> Self;
    /// Bitwise or.
    fn bit_or(self, rhs: Self) -> Self;
    /// Shift left, truncating to the backing width.
    fn shl_wrap(self, bits: u32) -> Self;
    /// Shift right with sign extension for signed types.
    fn shr_arith(self, bits: u32) -> Self;
    /// Mask of the low `bits` bits.
    fn low_mask(bits: u32) -> Self;
    /// Fixed-point multiply with a twice-width intermediate.
    fn fixed_mul(self, rhs: Self, scale: u32) -> Self;
    /// Saturating fixed-point multiply.
    fn fixed_mul_sat(self, rhs: Self, scale: u32) -> Self;
    /// Fixed-point divide with a twice-width intermediate.
    fn fixed_div(self, rhs: Self, scale: u32) -> Self;
    /// Saturating fixed-point divide.
    fn fixed_div_sat(self, rhs: Self, scale: u32) -> Self;
}

/// A 256-bit unsigned integer used for the twice-width `i128`/`u128` fixed-point intermediates.
#[derive(Clone, Copy)]
struct U256 {
    limbs: [u64; 4],
}

impl U256 {
    fn zero() -> U256 {
        return U256 {
            limbs: [0, 0, 0, 0],
        };
    }

    fn from_u128(v: u128) -> U256 {
        return U256 {
            limbs: [v as u64, (v >> 64) as u64, 0, 0],
        };
    }

    fn from_i128(v: i128) -> U256 {
        if v >= 0 {
            return U256::from_u128(v as u128);
        }
        let mag = v.unsigned_abs();
        let mut r = U256::from_u128(mag);
        r = r.neg();
        return r;
    }

    fn neg(self) -> U256 {
        let mut out = [0u64; 4];
        let mut carry = 1u64;
        let mut i = 0usize;
        while i < 4 {
            let v = (!self.limbs[i]).wrapping_add(carry);
            out[i] = v;
            if v == 0 && carry == 1 {
                carry = 1;
            } else {
                carry = 0;
            }
            i += 1;
        }
        return U256 { limbs: out };
    }

    fn add(self, rhs: U256) -> U256 {
        let mut out = [0u64; 4];
        let mut carry = 0u128;
        let mut i = 0usize;
        while i < 4 {
            let sum = self.limbs[i] as u128 + rhs.limbs[i] as u128 + carry;
            out[i] = sum as u64;
            carry = sum >> 64;
            i += 1;
        }
        return U256 { limbs: out };
    }

    fn sub(self, rhs: U256) -> U256 {
        let mut out = [0u64; 4];
        let mut borrow = 0u128;
        let mut i = 0usize;
        while i < 4 {
            let a = self.limbs[i] as u128;
            let b = rhs.limbs[i] as u128 + borrow;
            if a >= b {
                out[i] = (a - b) as u64;
                borrow = 0;
            } else {
                out[i] = ((1u128 << 64) + a - b) as u64;
                borrow = 1;
            }
            i += 1;
        }
        return U256 { limbs: out };
    }

    fn mul(self, rhs: U256) -> U256 {
        let mut out = [0u64; 4];
        let mut i = 0usize;
        while i < 4 {
            let mut carry = 0u128;
            let mut j = 0usize;
            while i + j < 4 {
                let cur = out[i + j] as u128 + self.limbs[i] as u128 * rhs.limbs[j] as u128 + carry;
                out[i + j] = cur as u64;
                carry = cur >> 64;
                j += 1;
            }
            i += 1;
        }
        return U256 { limbs: out };
    }

    fn shl(self, bits: u32) -> U256 {
        if bits == 0 {
            return self;
        }
        if bits >= 256 {
            return U256::zero();
        }
        let word = (bits / 64) as usize;
        let bit = bits % 64;
        let mut out = [0u64; 4];
        let mut i = 0usize;
        while i < 4 {
            if i + word < 4 {
                let mut v = self.limbs[i] << bit;
                if bit != 0 && i > 0 && i + word - 1 < 4 {
                    v |= self.limbs[i - 1] >> (64 - bit);
                }
                out[i + word] = v;
            }
            i += 1;
        }
        return U256 { limbs: out };
    }

    fn shr_logical(self, bits: u32) -> U256 {
        if bits == 0 {
            return self;
        }
        if bits >= 256 {
            return U256::zero();
        }
        let word = (bits / 64) as usize;
        let bit = bits % 64;
        let mut out = [0u64; 4];
        let mut i = 0usize;
        while i < 4 {
            if i + word < 4 {
                let mut v = self.limbs[i + word] >> bit;
                if bit != 0 && i + word + 1 < 4 {
                    v |= self.limbs[i + word + 1] << (64 - bit);
                }
                out[i] = v;
            }
            i += 1;
        }
        return U256 { limbs: out };
    }

    fn shr_arith(self, bits: u32) -> U256 {
        let negative = (self.limbs[3] >> 63) != 0;
        if !negative {
            return self.shr_logical(bits);
        }
        if bits == 0 {
            return self;
        }
        if bits >= 256 {
            return U256 {
                limbs: [u64::MAX, u64::MAX, u64::MAX, u64::MAX],
            };
        }
        let shifted = self.shr_logical(bits);
        let keep_bits = 256 - bits;
        let mut mask = U256::zero();
        let mut i = 0usize;
        while i < 4 {
            let bit_index = i as u32 * 64;
            if bit_index + 64 <= keep_bits {
                mask.limbs[i] = u64::MAX;
            } else if bit_index < keep_bits {
                let keep = keep_bits - bit_index;
                mask.limbs[i] = (1u64 << keep) - 1;
            }
            i += 1;
        }
        let fill = U256 {
            limbs: [u64::MAX, u64::MAX, u64::MAX, u64::MAX],
        };
        let filled = fill.sub(mask);
        return shifted.bit_or(filled);
    }

    fn bit_or(self, rhs: U256) -> U256 {
        return U256 {
            limbs: [
                self.limbs[0] | rhs.limbs[0],
                self.limbs[1] | rhs.limbs[1],
                self.limbs[2] | rhs.limbs[2],
                self.limbs[3] | rhs.limbs[3],
            ],
        };
    }

    fn low_u128(self) -> u128 {
        return self.limbs[0] as u128 | ((self.limbs[1] as u128) << 64);
    }

    fn high_nonzero(self) -> bool {
        return self.limbs[2] != 0 || self.limbs[3] != 0;
    }

    fn cmp(self, rhs: U256) -> i32 {
        let mut i = 4usize;
        while i > 0 {
            i -= 1;
            if self.limbs[i] < rhs.limbs[i] {
                return -1;
            }
            if self.limbs[i] > rhs.limbs[i] {
                return 1;
            }
        }
        return 0;
    }

    fn bit(self, index: u32) -> bool {
        let word = (index / 64) as usize;
        let b = index % 64;
        return ((self.limbs[word] >> b) & 1) != 0;
    }

    fn set_bit(&mut self, index: u32) {
        let word = (index / 64) as usize;
        let b = index % 64;
        self.limbs[word] |= 1u64 << b;
    }

    fn div_rem_u128(self, divisor: u128) -> (U256, u128) {
        let mut quotient = U256::zero();
        let mut rem = U256::zero();
        let mut i = 256u32;
        while i > 0 {
            i -= 1;
            rem = rem.shl(1);
            if self.bit(i) {
                rem.limbs[0] |= 1;
            }
            if rem.cmp(U256::from_u128(divisor)) >= 0 {
                rem = rem.sub(U256::from_u128(divisor));
                quotient.set_bit(i);
            }
        }
        return (quotient, rem.low_u128());
    }
}

macro_rules! impl_fixed_backing_small_signed {
    ($($t:ty),*) => {
        $(
            impl Fixed_Backing for $t {
                const BITS: u32 = <$t>::BITS;
                const IS_SIGNED: bool = true;

                fn zero() -> Self {
                    return 0;
                }
                fn one() -> Self {
                    return 1;
                }
                fn min_value() -> Self {
                    return <$t>::MIN;
                }
                fn max_value() -> Self {
                    return <$t>::MAX;
                }
                fn all_ones() -> Self {
                    return -1;
                }
                fn from_i128(v: i128) -> Self {
                    return v as $t;
                }
                fn from_u128(v: u128) -> Self {
                    return v as $t;
                }
                fn from_f64_cast(v: f64) -> Self {
                    return v as $t;
                }
                fn to_f64(self) -> f64 {
                    return self as f64;
                }
                fn to_i128(self) -> i128 {
                    return self as i128;
                }
                fn magnitude_u128(self) -> u128 {
                    let v = self as i128;
                    if v < 0 {
                        return (v as u128).wrapping_neg();
                    }
                    return v as u128;
                }
                fn is_negative(self) -> bool {
                    return self < 0;
                }
                fn is_zero(self) -> bool {
                    return self == 0;
                }
                fn wrapping_add(self, rhs: Self) -> Self {
                    return <$t>::wrapping_add(self, rhs);
                }
                fn wrapping_sub(self, rhs: Self) -> Self {
                    return <$t>::wrapping_sub(self, rhs);
                }
                fn bit_and(self, rhs: Self) -> Self {
                    return self & rhs;
                }
                fn bit_or(self, rhs: Self) -> Self {
                    return self | rhs;
                }
                fn shl_wrap(self, bits: u32) -> Self {
                    if bits >= <$t>::BITS {
                        return 0;
                    }
                    return self.wrapping_shl(bits);
                }
                fn shr_arith(self, bits: u32) -> Self {
                    if bits >= <$t>::BITS {
                        if self < 0 {
                            return -1;
                        }
                        return 0;
                    }
                    return self >> bits;
                }
                fn low_mask(bits: u32) -> Self {
                    if bits >= <$t>::BITS {
                        return -1;
                    }
                    return ((1u128 << bits) - 1) as $t;
                }
                fn fixed_mul(self, rhs: Self, scale: u32) -> Self {
                    let x = self as i128;
                    let y = rhs as i128;
                    let m = x * y;
                    let q = m >> scale;
                    return q as $t;
                }
                fn fixed_mul_sat(self, rhs: Self, scale: u32) -> Self {
                    let x = self as i128;
                    let y = rhs as i128;
                    let m = x * y;
                    let q = m >> scale;
                    let lo = <$t>::MIN as i128;
                    let hi = <$t>::MAX as i128;
                    if q < lo {
                        return <$t>::MIN;
                    }
                    if q > hi {
                        return <$t>::MAX;
                    }
                    return q as $t;
                }
                fn fixed_div(self, rhs: Self, scale: u32) -> Self {
                    let x = self as i128;
                    let y = rhs as i128;
                    let n = x << scale;
                    let mut q = n / y;
                    let r = n % y;
                    if r != 0 && ((r < 0) != (y < 0)) {
                        q -= 1;
                    }
                    return q as $t;
                }
                fn fixed_div_sat(self, rhs: Self, scale: u32) -> Self {
                    let x = self as i128;
                    let y = rhs as i128;
                    let n = x << scale;
                    let mut q = n / y;
                    let r = n % y;
                    if r != 0 && ((r < 0) != (y < 0)) {
                        q -= 1;
                    }
                    let lo = <$t>::MIN as i128;
                    let hi = <$t>::MAX as i128;
                    if q < lo {
                        return <$t>::MIN;
                    }
                    if q > hi {
                        return <$t>::MAX;
                    }
                    return q as $t;
                }
            }
        )*
    };
}

macro_rules! impl_fixed_backing_small_unsigned {
    ($($t:ty),*) => {
        $(
            impl Fixed_Backing for $t {
                const BITS: u32 = <$t>::BITS;
                const IS_SIGNED: bool = false;

                fn zero() -> Self {
                    return 0;
                }
                fn one() -> Self {
                    return 1;
                }
                fn min_value() -> Self {
                    return <$t>::MIN;
                }
                fn max_value() -> Self {
                    return <$t>::MAX;
                }
                fn all_ones() -> Self {
                    return <$t>::MAX;
                }
                fn from_i128(v: i128) -> Self {
                    return v as $t;
                }
                fn from_u128(v: u128) -> Self {
                    return v as $t;
                }
                fn from_f64_cast(v: f64) -> Self {
                    return v as $t;
                }
                fn to_f64(self) -> f64 {
                    return self as f64;
                }
                fn to_i128(self) -> i128 {
                    return self as i128;
                }
                fn magnitude_u128(self) -> u128 {
                    return self as u128;
                }
                fn is_negative(self) -> bool {
                    return false;
                }
                fn is_zero(self) -> bool {
                    return self == 0;
                }
                fn wrapping_add(self, rhs: Self) -> Self {
                    return <$t>::wrapping_add(self, rhs);
                }
                fn wrapping_sub(self, rhs: Self) -> Self {
                    return <$t>::wrapping_sub(self, rhs);
                }
                fn bit_and(self, rhs: Self) -> Self {
                    return self & rhs;
                }
                fn bit_or(self, rhs: Self) -> Self {
                    return self | rhs;
                }
                fn shl_wrap(self, bits: u32) -> Self {
                    if bits >= <$t>::BITS {
                        return 0;
                    }
                    return self.wrapping_shl(bits);
                }
                fn shr_arith(self, bits: u32) -> Self {
                    if bits >= <$t>::BITS {
                        return 0;
                    }
                    return self >> bits;
                }
                fn low_mask(bits: u32) -> Self {
                    if bits >= <$t>::BITS {
                        return <$t>::MAX;
                    }
                    return ((1u128 << bits) - 1) as $t;
                }
                fn fixed_mul(self, rhs: Self, scale: u32) -> Self {
                    let x = self as u128;
                    let y = rhs as u128;
                    let m = x * y;
                    let q = m >> scale;
                    return q as $t;
                }
                fn fixed_mul_sat(self, rhs: Self, scale: u32) -> Self {
                    let x = self as u128;
                    let y = rhs as u128;
                    let m = x * y;
                    let q = m >> scale;
                    if q > <$t>::MAX as u128 {
                        return <$t>::MAX;
                    }
                    return q as $t;
                }
                fn fixed_div(self, rhs: Self, scale: u32) -> Self {
                    let x = self as u128;
                    let y = rhs as u128;
                    let n = x << scale;
                    let q = n / y;
                    return q as $t;
                }
                fn fixed_div_sat(self, rhs: Self, scale: u32) -> Self {
                    let x = self as u128;
                    let y = rhs as u128;
                    let n = x << scale;
                    let q = n / y;
                    if q > <$t>::MAX as u128 {
                        return <$t>::MAX;
                    }
                    return q as $t;
                }
            }
        )*
    };
}

impl_fixed_backing_small_signed!(i8, i16, i32, i64);
impl_fixed_backing_small_unsigned!(u8, u16, u32, u64);

impl Fixed_Backing for i128 {
    const BITS: u32 = 128;
    const IS_SIGNED: bool = true;

    fn zero() -> Self {
        return 0;
    }
    fn one() -> Self {
        return 1;
    }
    fn min_value() -> Self {
        return i128::MIN;
    }
    fn max_value() -> Self {
        return i128::MAX;
    }
    fn all_ones() -> Self {
        return -1;
    }
    fn from_i128(v: i128) -> Self {
        return v;
    }
    fn from_u128(v: u128) -> Self {
        return v as i128;
    }
    fn from_f64_cast(v: f64) -> Self {
        return v as i128;
    }
    fn to_f64(self) -> f64 {
        return self as f64;
    }
    fn to_i128(self) -> i128 {
        return self;
    }
    fn magnitude_u128(self) -> u128 {
        if self < 0 {
            return (self as u128).wrapping_neg();
        }
        return self as u128;
    }
    fn is_negative(self) -> bool {
        return self < 0;
    }
    fn is_zero(self) -> bool {
        return self == 0;
    }
    fn wrapping_add(self, rhs: Self) -> Self {
        return i128::wrapping_add(self, rhs);
    }
    fn wrapping_sub(self, rhs: Self) -> Self {
        return i128::wrapping_sub(self, rhs);
    }
    fn bit_and(self, rhs: Self) -> Self {
        return self & rhs;
    }
    fn bit_or(self, rhs: Self) -> Self {
        return self | rhs;
    }
    fn shl_wrap(self, bits: u32) -> Self {
        if bits >= 128 {
            return 0;
        }
        return self.wrapping_shl(bits);
    }
    fn shr_arith(self, bits: u32) -> Self {
        if bits >= 128 {
            if self < 0 {
                return -1;
            }
            return 0;
        }
        return self >> bits;
    }
    fn low_mask(bits: u32) -> Self {
        if bits >= 128 {
            return -1;
        }
        return ((1u128 << bits) - 1) as i128;
    }
    fn fixed_mul(self, rhs: Self, scale: u32) -> Self {
        let x = U256::from_i128(self);
        let y = U256::from_i128(rhs);
        let m = x.mul(y);
        let q = m.shr_arith(scale);
        return q.low_u128() as i128;
    }
    fn fixed_mul_sat(self, rhs: Self, scale: u32) -> Self {
        let x = U256::from_i128(self);
        let y = U256::from_i128(rhs);
        let m = x.mul(y);
        let q = m.shr_arith(scale);
        return clamp_signed_u256(q);
    }
    fn fixed_div(self, rhs: Self, scale: u32) -> Self {
        let x_neg = self < 0;
        let y_neg = rhs < 0;
        let x_mag = self.unsigned_abs();
        let y_mag = rhs.unsigned_abs();
        let n = U256::from_u128(x_mag).shl(scale);
        let (mut q, rem) = n.div_rem_u128(y_mag);
        let negative = x_neg != y_neg;
        if negative && rem != 0 {
            q = q.add(U256::from_u128(1));
        }
        if negative {
            let low = q.low_u128();
            return low.wrapping_neg() as i128;
        }
        return q.low_u128() as i128;
    }
    fn fixed_div_sat(self, rhs: Self, scale: u32) -> Self {
        let x_neg = self < 0;
        let y_neg = rhs < 0;
        let x_mag = self.unsigned_abs();
        let y_mag = rhs.unsigned_abs();
        let n = U256::from_u128(x_mag).shl(scale);
        let (mut q, rem) = n.div_rem_u128(y_mag);
        let negative = x_neg != y_neg;
        if negative && rem != 0 {
            q = q.add(U256::from_u128(1));
        }
        let limit = U256::from_u128(1u128 << 127);
        if negative {
            if q.cmp(limit) >= 0 {
                return i128::MIN;
            }
            return -(q.low_u128() as i128);
        }
        let max = U256::from_u128(i128::MAX as u128);
        if q.cmp(max) > 0 {
            return i128::MAX;
        }
        return q.low_u128() as i128;
    }
}

impl Fixed_Backing for u128 {
    const BITS: u32 = 128;
    const IS_SIGNED: bool = false;

    fn zero() -> Self {
        return 0;
    }
    fn one() -> Self {
        return 1;
    }
    fn min_value() -> Self {
        return u128::MIN;
    }
    fn max_value() -> Self {
        return u128::MAX;
    }
    fn all_ones() -> Self {
        return u128::MAX;
    }
    fn from_i128(v: i128) -> Self {
        return v as u128;
    }
    fn from_u128(v: u128) -> Self {
        return v;
    }
    fn from_f64_cast(v: f64) -> Self {
        return v as u128;
    }
    fn to_f64(self) -> f64 {
        return self as f64;
    }
    fn to_i128(self) -> i128 {
        return self as i128;
    }
    fn magnitude_u128(self) -> u128 {
        return self;
    }
    fn is_negative(self) -> bool {
        return false;
    }
    fn is_zero(self) -> bool {
        return self == 0;
    }
    fn wrapping_add(self, rhs: Self) -> Self {
        return u128::wrapping_add(self, rhs);
    }
    fn wrapping_sub(self, rhs: Self) -> Self {
        return u128::wrapping_sub(self, rhs);
    }
    fn bit_and(self, rhs: Self) -> Self {
        return self & rhs;
    }
    fn bit_or(self, rhs: Self) -> Self {
        return self | rhs;
    }
    fn shl_wrap(self, bits: u32) -> Self {
        if bits >= 128 {
            return 0;
        }
        return self.wrapping_shl(bits);
    }
    fn shr_arith(self, bits: u32) -> Self {
        if bits >= 128 {
            return 0;
        }
        return self >> bits;
    }
    fn low_mask(bits: u32) -> Self {
        if bits >= 128 {
            return u128::MAX;
        }
        return (1u128 << bits) - 1;
    }
    fn fixed_mul(self, rhs: Self, scale: u32) -> Self {
        let x = U256::from_u128(self);
        let y = U256::from_u128(rhs);
        let m = x.mul(y);
        let q = m.shr_logical(scale);
        return q.low_u128();
    }
    fn fixed_mul_sat(self, rhs: Self, scale: u32) -> Self {
        let x = U256::from_u128(self);
        let y = U256::from_u128(rhs);
        let m = x.mul(y);
        let q = m.shr_logical(scale);
        if q.high_nonzero() {
            return u128::MAX;
        }
        return q.low_u128();
    }
    fn fixed_div(self, rhs: Self, scale: u32) -> Self {
        let n = U256::from_u128(self).shl(scale);
        let (q, _) = n.div_rem_u128(rhs);
        return q.low_u128();
    }
    fn fixed_div_sat(self, rhs: Self, scale: u32) -> Self {
        let n = U256::from_u128(self).shl(scale);
        let (q, _) = n.div_rem_u128(rhs);
        if q.high_nonzero() {
            return u128::MAX;
        }
        return q.low_u128();
    }
}

fn clamp_signed_u256(q: U256) -> i128 {
    let negative = (q.limbs[3] >> 63) != 0;
    if negative {
        let mag = q.neg();
        let limit = U256::from_u128(1u128 << 127);
        if mag.cmp(limit) >= 0 {
            return i128::MIN;
        }
        return -(mag.low_u128() as i128);
    }
    let max = U256::from_u128(i128::MAX as u128);
    if q.cmp(max) > 0 {
        return i128::MAX;
    }
    return q.low_u128() as i128;
}

/// Initialize a fixed-point value from an `f64`.
/// Returns `true` when the value fits in the backing type, and `false` when it was clamped or was NaN (NaN stores zero).
pub fn init_from_f64<Backing: Fixed_Backing, const Fraction_Width: u32>(
    x: &mut Fixed<Backing, Fraction_Width>,
    val: f64,
) -> bool {
    let lower: f64;
    let upper: f64;
    if Backing::IS_SIGNED {
        let half = 2.0f64.powi((Backing::BITS - 1) as i32);
        lower = -half;
        upper = half;
    } else {
        lower = 0.0;
        upper = 2.0f64.powi(Backing::BITS as i32);
    }

    let scale = 2.0f64.powi(Fraction_Width as i32);
    let scaled = (val * scale).trunc();
    if scaled.is_nan() {
        x.i = Backing::zero();
        return false;
    }
    if scaled < lower {
        x.i = Backing::min_value();
        return false;
    }
    if scaled >= upper {
        x.i = Backing::max_value();
        return false;
    }
    x.i = Backing::from_f64_cast(scaled);
    return true;
}

/// Initialize a fixed-point value from separate integer and fraction parts.
pub fn init_from_parts<Backing: Fixed_Backing, const Fraction_Width: u32>(
    x: &mut Fixed<Backing, Fraction_Width>,
    integer: Backing,
    fraction: Backing,
) {
    let mask = Backing::low_mask(Fraction_Width);
    let frac = fraction.bit_and(mask);
    let int = integer.shl_wrap(Fraction_Width);
    x.i = frac.bit_or(int);
    return;
}

/// Convert a fixed-point value to `f64`.
pub fn to_f64<Backing: Fixed_Backing, const Fraction_Width: u32>(
    x: Fixed<Backing, Fraction_Width>,
) -> f64 {
    let scale = 2.0f64.powi(Fraction_Width as i32);
    return x.i.to_f64() / scale;
}

/// Add two fixed-point values, wrapping on overflow.
pub fn add<Backing: Fixed_Backing, const Fraction_Width: u32>(
    x: Fixed<Backing, Fraction_Width>,
    y: Fixed<Backing, Fraction_Width>,
) -> Fixed<Backing, Fraction_Width> {
    return Fixed {
        i: x.i.wrapping_add(y.i),
    };
}

/// Subtract two fixed-point values, wrapping on overflow.
pub fn sub<Backing: Fixed_Backing, const Fraction_Width: u32>(
    x: Fixed<Backing, Fraction_Width>,
    y: Fixed<Backing, Fraction_Width>,
) -> Fixed<Backing, Fraction_Width> {
    return Fixed {
        i: x.i.wrapping_sub(y.i),
    };
}

/// Multiply two fixed-point values, wrapping on overflow.
pub fn mul<Backing: Fixed_Backing, const Fraction_Width: u32>(
    x: Fixed<Backing, Fraction_Width>,
    y: Fixed<Backing, Fraction_Width>,
) -> Fixed<Backing, Fraction_Width> {
    return Fixed {
        i: x.i.fixed_mul(y.i, Fraction_Width),
    };
}

/// Multiply two fixed-point values, saturating on overflow.
pub fn mul_sat<Backing: Fixed_Backing, const Fraction_Width: u32>(
    x: Fixed<Backing, Fraction_Width>,
    y: Fixed<Backing, Fraction_Width>,
) -> Fixed<Backing, Fraction_Width> {
    return Fixed {
        i: x.i.fixed_mul_sat(y.i, Fraction_Width),
    };
}

/// Divide two fixed-point values, wrapping on overflow.
pub fn div<Backing: Fixed_Backing, const Fraction_Width: u32>(
    x: Fixed<Backing, Fraction_Width>,
    y: Fixed<Backing, Fraction_Width>,
) -> Fixed<Backing, Fraction_Width> {
    return Fixed {
        i: x.i.fixed_div(y.i, Fraction_Width),
    };
}

/// Divide two fixed-point values, saturating on overflow.
pub fn div_sat<Backing: Fixed_Backing, const Fraction_Width: u32>(
    x: Fixed<Backing, Fraction_Width>,
    y: Fixed<Backing, Fraction_Width>,
) -> Fixed<Backing, Fraction_Width> {
    return Fixed {
        i: x.i.fixed_div_sat(y.i, Fraction_Width),
    };
}

/// Return the floor of a fixed-point value as its backing integer.
pub fn floor<Backing: Fixed_Backing, const Fraction_Width: u32>(
    x: Fixed<Backing, Fraction_Width>,
) -> Backing {
    return x.i.shr_arith(Fraction_Width);
}

/// Return the ceiling of a fixed-point value as its backing integer.
pub fn ceil<Backing: Fixed_Backing, const Fraction_Width: u32>(
    x: Fixed<Backing, Fraction_Width>,
) -> Backing {
    let base = x.i.shr_arith(Fraction_Width);
    let mask = Backing::low_mask(Fraction_Width);
    let frac = x.i.bit_and(mask);
    if !frac.is_zero() {
        return base.wrapping_add(Backing::one());
    }
    return base;
}

/// Round a fixed-point value to the nearest integer (ties toward positive infinity), returning the backing integer.
pub fn round<Backing: Fixed_Backing, const Fraction_Width: u32>(
    x: Fixed<Backing, Fraction_Width>,
) -> Backing {
    if Fraction_Width == 0 {
        return x.i;
    }
    let base = x.i.shr_arith(Fraction_Width);
    let half = x.i.shr_arith(Fraction_Width - 1).bit_and(Backing::one());
    return base.wrapping_add(half);
}

fn write_uint_decimal(buf: &mut Vec<u8>, value: u128) {
    if value == 0 {
        buf.push(b'0');
        return;
    }
    let mut digits = [0u8; 39];
    let mut count = 0usize;
    let mut v = value;
    while v > 0 {
        digits[count] = b'0' + (v % 10) as u8;
        v /= 10;
        count += 1;
    }
    while count > 0 {
        count -= 1;
        buf.push(digits[count]);
    }
    return;
}

/// Write `x` as a decimal number into `dst` and return the written prefix as a string. Returns `""` if `dst` is too small to hold the result.
pub fn write<'a, Backing: Fixed_Backing, const Fraction_Width: u32>(
    dst: &'a mut [u8],
    x: Fixed<Backing, Fraction_Width>,
) -> &'a str {
    let mut buf: Vec<u8> = Vec::with_capacity(3 + 8 * size_of::<Backing>());
    let magnitude = x.i.magnitude_u128();
    if x.i.is_negative() {
        buf.push(b'-');
    }

    let integer: u128;
    let mut fraction: u128;
    if Fraction_Width >= 128 {
        integer = 0;
        fraction = magnitude;
    } else {
        integer = magnitude >> Fraction_Width;
        fraction = magnitude & Backing::low_mask(Fraction_Width).magnitude_u128();
    }
    write_uint_decimal(&mut buf, integer);

    if fraction != 0 {
        buf.push(b'.');
        while fraction > 0 {
            if Fraction_Width + 4 <= 128 {
                fraction *= 10;
                let digit = fraction >> Fraction_Width;
                buf.push(b'0' + digit as u8);
                fraction &= Backing::low_mask(Fraction_Width).magnitude_u128();
            } else {
                let low_bits = Fraction_Width - 4;
                let low_mask = (1u128 << low_bits) - 1;
                let lo = (fraction & low_mask) * 10;
                let hi = (fraction >> low_bits) * 10 + (lo >> low_bits);
                buf.push(b'0' + (hi >> 4) as u8);
                fraction = ((hi & 15) << low_bits) | (lo & low_mask);
            }
        }
    }

    if dst.len() < buf.len() {
        return "";
    }
    let mut i = 0usize;
    while i < buf.len() {
        dst[i] = buf[i];
        i += 1;
    }
    let s = match std::str::from_utf8(&dst[..buf.len()]) {
        Ok(v) => v,
        Err(_) => "",
    };
    return s;
}

/// Convert a fixed-point value to a decimal string.
pub fn to_string<Backing: Fixed_Backing, const Fraction_Width: u32>(
    x: Fixed<Backing, Fraction_Width>,
) -> String {
    let mut buf: Vec<u8> = Vec::with_capacity(3 + 8 * size_of::<Backing>());
    let mut i = 0usize;
    let cap = 3 + 8 * size_of::<Backing>();
    while i < cap {
        buf.push(0);
        i += 1;
    }
    let s = write(&mut buf, x);
    let mut out = String::with_capacity(s.len());
    out.push_str(s);
    return out;
}
