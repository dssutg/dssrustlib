//! Core arbitrary-precision integer storage and arithmetic.

use crate::common::*;
use crate::private::_private_int_log;

/// Integer types accepted by [`int_set_from_integer`].
pub trait Int_Value: Copy {
    /// Return whether the value is negative.
    fn is_negative_value(self) -> bool;
    /// Return the magnitude as a `u128`.
    fn magnitude_u128(self) -> u128;
}

macro_rules! impl_int_value_signed {
    ($($t:ty),*) => {
        $(
            impl Int_Value for $t {
                fn is_negative_value(self) -> bool {
                    return self < 0;
                }
                fn magnitude_u128(self) -> u128 {
                    if self < 0 {
                        return (self as i128 as u128).wrapping_neg();
                    }
                    return self as u128;
                }
            }
        )*
    };
}

macro_rules! impl_int_value_unsigned {
    ($($t:ty),*) => {
        $(
            impl Int_Value for $t {
                fn is_negative_value(self) -> bool {
                    return false;
                }
                fn magnitude_u128(self) -> u128 {
                    return self as u128;
                }
            }
        )*
    };
}

impl_int_value_signed!(i8, i16, i32, i64, i128, isize);
impl_int_value_unsigned!(u8, u16, u32, u64, u128, usize);

/// Integer types accepted by [`int_get`].
pub trait Int_Target: Copy {
    /// Bit width of the target type.
    const BITS: u32;
    /// Whether the target type is signed.
    const SIGNED: bool;
    /// Return the minimum value.
    fn min_value() -> Self;
    /// Return the maximum value.
    fn max_value() -> Self;
    /// Return zero.
    fn zero() -> Self;
    /// Build a value from a sign and magnitude.
    fn from_mag(negative: bool, mag: u128) -> Self;
}

macro_rules! impl_int_target_signed {
    ($($t:ty),*) => {
        $(
            impl Int_Target for $t {
                const BITS: u32 = <$t>::BITS;
                const SIGNED: bool = true;
                fn min_value() -> Self {
                    return <$t>::MIN;
                }
                fn max_value() -> Self {
                    return <$t>::MAX;
                }
                fn zero() -> Self {
                    return 0;
                }
                fn from_mag(negative: bool, mag: u128) -> Self {
                    let v = mag as $t;
                    if negative {
                        return v.wrapping_neg();
                    }
                    return v;
                }
            }
        )*
    };
}

macro_rules! impl_int_target_unsigned {
    ($($t:ty),*) => {
        $(
            impl Int_Target for $t {
                const BITS: u32 = <$t>::BITS;
                const SIGNED: bool = false;
                fn min_value() -> Self {
                    return <$t>::MIN;
                }
                fn max_value() -> Self {
                    return <$t>::MAX;
                }
                fn zero() -> Self {
                    return 0;
                }
                fn from_mag(_negative: bool, mag: u128) -> Self {
                    return mag as $t;
                }
            }
        )*
    };
}

impl_int_target_signed!(i8, i16, i32, i64, i128, isize);
impl_int_target_unsigned!(u8, u16, u32, u64, u128, usize);

/// Signed integer types accepted by [`platform_abs`].
pub trait Platform_Abs: Copy + PartialOrd {
    /// Return the absolute value.
    fn platform_abs_value(self) -> Self;
}

macro_rules! impl_platform_abs {
    ($($t:ty),*) => {
        $(
            impl Platform_Abs for $t {
                fn platform_abs_value(self) -> Self {
                    if self >= 0 {
                        return self;
                    }
                    return self.wrapping_neg();
                }
            }
        )*
    };
}

impl_platform_abs!(i8, i16, i32, i64, i128, isize);

/// Unsigned integer types accepted by [`platform_count_lsb`].
pub trait Platform_Count_LSB: Copy {
    /// Return the number of trailing zero bits, or zero for zero.
    fn platform_count_lsb_value(self) -> isize;
}

macro_rules! impl_platform_count_lsb {
    ($($t:ty),*) => {
        $(
            impl Platform_Count_LSB for $t {
                fn platform_count_lsb_value(self) -> isize {
                    if self == 0 {
                        return 0;
                    }
                    return self.trailing_zeros() as isize;
                }
            }
        )*
    };
}

impl_platform_count_lsb!(u8, u16, u32, u64, u128, usize);

/// Integer types accepted by [`bit_length`].
pub trait Bit_Length: Copy {
    /// Return the number of bits needed for the value.
    fn bit_length_value(self) -> Self;
}

macro_rules! impl_bit_length_unsigned {
    ($($t:ty),*) => {
        $(
            impl Bit_Length for $t {
                fn bit_length_value(self) -> Self {
                    let bits = (std::mem::size_of::<$t>() * 8) as u32;
                    return (bits - self.leading_zeros()) as $t;
                }
            }
        )*
    };
}

macro_rules! impl_bit_length_signed {
    ($($t:ty => $u:ty),*) => {
        $(
            impl Bit_Length for $t {
                fn bit_length_value(self) -> Self {
                    let bits = (std::mem::size_of::<$t>() * 8) as u32;
                    let u = self as $u;
                    return (bits - u.leading_zeros()) as $t;
                }
            }
        )*
    };
}

impl_bit_length_unsigned!(u8, u16, u32, u64, u128, usize);
impl_bit_length_signed!(i8 => u8, i16 => u16, i32 => u32, i64 => u64, i128 => u128, isize => usize);

/// Return the number of bits needed for a non-negative integer value.
pub fn bit_length<T: Bit_Length>(value: T) -> T {
    return value.bit_length_value();
}

/// Return the absolute value of a platform integer.
pub fn platform_abs<T: Platform_Abs>(n: T) -> T {
    return n.platform_abs_value();
}

/// Return the number of trailing zero bits of an unsigned platform integer.
pub fn platform_count_lsb<T: Platform_Count_LSB>(a: T) -> isize {
    return a.platform_count_lsb_value();
}

/// Return whether a platform integer is a power of two.
pub fn platform_int_is_power_of_two(a: isize) -> bool {
    return a > 0 && (a & (a - 1)) == 0;
}

/// Return the allocated capacity of an `Int`'s digit storage.
pub fn internal_int_allocated_cap(a: &Int) -> usize {
    return a.digit.capacity();
}

/// Return whether an `Int` has been initialized.
pub fn internal_int_is_initialized(a: &Int) -> bool {
    return internal_int_allocated_cap(a) >= _MIN_DIGIT_COUNT;
}

/// Return whether an `Int` has been initialized.
pub fn int_is_initialized(a: &Int) -> bool {
    return internal_int_is_initialized(a);
}

/// Grow or shrink the digit storage to at least `digits` digits.
pub fn internal_int_grow(a: &mut Int, digits: isize, allow_shrink: bool) -> Error {
    let cap = a.digit.capacity();
    let mut needed = _MIN_DIGIT_COUNT;
    if a.used > needed {
        needed = a.used;
    }
    if digits > 0 && (digits as usize) > needed {
        needed = digits as usize;
    }
    if needed > _MAX_DIGIT_COUNT {
        return Error::Integer_Overflow;
    }
    if !allow_shrink && cap > needed {
        needed = cap;
    }
    if a.digit.len() != needed {
        a.digit.resize(needed, 0);
    }
    if allow_shrink && a.digit.capacity() > needed {
        a.digit.shrink_to(needed);
    }
    if a.digit.capacity() < needed {
        a.digit.reserve(needed - a.digit.len());
    }
    return Error::None;
}

/// Grow or shrink the digit storage.
pub fn internal_grow(a: &mut Int, digits: isize, allow_shrink: bool) -> Error {
    return internal_int_grow(a, digits, allow_shrink);
}

/// Grow or shrink the digit storage.
pub fn grow(a: &mut Int, digits: isize, allow_shrink: bool) -> Error {
    return internal_int_grow(a, digits, allow_shrink);
}

/// Shrink the digit storage to the used size (at least the minimum).
pub fn internal_int_shrink(a: &mut Int) -> Error {
    let mut needed = a.used;
    if needed < _MIN_DIGIT_COUNT {
        needed = _MIN_DIGIT_COUNT;
    }
    if a.digit.capacity() != needed {
        return internal_int_grow(a, needed as isize, true);
    }
    if a.digit.len() != needed {
        a.digit.resize(needed, 0);
    }
    return Error::None;
}

/// Shrink the digit storage to the used size.
pub fn shrink(a: &mut Int) -> Error {
    return internal_int_shrink(a);
}

/// Clear an `Int` and resize it to the default or minimum size.
pub fn internal_int_clear(a: &mut Int, minimize: bool) -> Error {
    if a.digit.capacity() != 0 {
        let mut i = 0usize;
        while i < a.used && i < a.digit.len() {
            a.digit[i] = 0;
            i += 1;
        }
    }
    a.sign = Sign::Zero_or_Positive;
    a.used = 0;
    a.flags.remove(Flags::NAN | Flags::INF);
    let digits = if minimize {
        _MIN_DIGIT_COUNT as isize
    } else {
        _DEFAULT_DIGIT_COUNT as isize
    };
    return internal_int_grow(a, digits, minimize);
}

/// Clear an `Int`.
pub fn clear(a: &mut Int, minimize: bool) -> Error {
    let err = error_if_immutable(a);
    if err != Error::None {
        return err;
    }
    return internal_int_clear(a, minimize);
}

/// Clear an `Int` without minimizing.
pub fn zero(a: &mut Int) -> Error {
    return clear(a, false);
}

/// Zero the full backing storage and reset an `Int` to its zero value.
pub fn internal_int_destroy(a: &mut Int) {
    let mut i = 0usize;
    while i < a.digit.len() {
        a.digit[i] = 0;
        i += 1;
    }
    a.digit.clear();
    a.digit.shrink_to_fit();
    a.used = 0;
    a.sign = Sign::Zero_or_Positive;
    a.flags = Flags::EMPTY;
    return;
}

/// Zero the full backing storage and reset an `Int` to its zero value.
pub fn destroy(a: &mut Int) {
    internal_int_destroy(a);
    return;
}

/// Swap two `Int`s completely.
pub fn internal_int_swap(a: &mut Int, b: &mut Int) {
    std::mem::swap(a, b);
    return;
}

/// Swap two `Int`s completely.
pub fn swap(a: &mut Int, b: &mut Int) {
    assert!(
        !a.flags.contains(Flags::IMMUTABLE) && !b.flags.contains(Flags::IMMUTABLE),
        "Assignment to immutable"
    );
    internal_int_swap(a, b);
    return;
}

/// Zero digits above `used`.
pub fn internal_int_zero_unused(dest: &mut Int, old_used: isize) {
    let start = dest.used;
    let end = if old_used < 0 {
        dest.digit.len()
    } else if old_used as usize > dest.digit.len() {
        dest.digit.len()
    } else {
        old_used as usize
    };
    if start < end {
        let mut i = start;
        while i < end {
            dest.digit[i] = 0;
            i += 1;
        }
    }
    return;
}

/// Zero digits above `used`.
pub fn zero_unused(dest: &mut Int, old_used: isize) {
    internal_int_zero_unused(dest, old_used);
    return;
}

/// Trim leading zero digits and fix the sign.
pub fn internal_clamp(a: &mut Int) -> Error {
    while a.used > 0 && a.digit[a.used - 1] == 0 {
        a.used -= 1;
    }
    if a.used == 0 {
        a.sign = Sign::Zero_or_Positive;
    }
    let mut i = a.used;
    while i < a.digit.len() {
        a.digit[i] = 0;
        i += 1;
    }
    return Error::None;
}

/// Trim leading zero digits and fix the sign.
pub fn clamp(a: &mut Int) -> Error {
    return internal_clamp(a);
}

/// Ensure an `Int` has initialized backing storage.
pub fn internal_clear_if_uninitialized(a: &mut Int) -> Error {
    if !internal_int_is_initialized(a) {
        return internal_int_grow(a, _DEFAULT_DIGIT_COUNT as isize, false);
    }
    return Error::None;
}

/// Ensure an `Int` has initialized backing storage.
pub fn clear_if_uninitialized(a: &mut Int) -> Error {
    return internal_clear_if_uninitialized(a);
}

/// Initialize an `Int` to zero with minimum storage.
pub fn init_multi(a: &mut Int) -> Error {
    let err = error_if_immutable(a);
    if err != Error::None {
        return err;
    }
    return internal_int_clear(a, true);
}

/// Return whether an `Int` is zero.
pub fn internal_int_is_zero(a: &Int) -> bool {
    return a.used == 0;
}

/// Return whether an `Int` is zero.
pub fn int_is_zero(a: &Int) -> (bool, Error) {
    let err = error_if_non_finite(a);
    if err != Error::None {
        return (false, err);
    }
    return (internal_int_is_zero(a), Error::None);
}

/// Return whether an `Int` is positive (zero or positive).
pub fn internal_int_is_positive(a: &Int) -> bool {
    return a.sign == Sign::Zero_or_Positive;
}

/// Return whether an `Int` is positive.
pub fn int_is_positive(a: &Int) -> (bool, Error) {
    let err = error_if_non_finite(a);
    if err != Error::None {
        return (false, err);
    }
    return (internal_int_is_positive(a), Error::None);
}

/// Return whether an `Int` is negative.
pub fn internal_int_is_negative(a: &Int) -> bool {
    return a.sign == Sign::Negative;
}

/// Return whether an `Int` is negative.
pub fn int_is_negative(a: &Int) -> (bool, Error) {
    let err = error_if_non_finite(a);
    if err != Error::None {
        return (false, err);
    }
    return (internal_int_is_negative(a), Error::None);
}

/// Return whether an `Int` is even.
pub fn internal_int_is_even(a: &Int) -> bool {
    if internal_int_is_zero(a) {
        return true;
    }
    return (a.digit[0] & 1) == 0;
}

/// Return whether an `Int` is even.
pub fn int_is_even(a: &Int) -> (bool, Error) {
    let err = error_if_non_finite(a);
    if err != Error::None {
        return (false, err);
    }
    return (internal_int_is_even(a), Error::None);
}

/// Return whether an `Int` is odd.
pub fn internal_int_is_odd(a: &Int) -> bool {
    return !internal_int_is_even(a);
}

/// Return whether an `Int` is odd.
pub fn int_is_odd(a: &Int) -> (bool, Error) {
    let err = error_if_non_finite(a);
    if err != Error::None {
        return (false, err);
    }
    return (internal_int_is_odd(a), Error::None);
}

/// Return whether a limb is a power of two.
pub fn _digit_is_power_of_two(a: DIGIT) -> bool {
    return a != 0 && (a & (a - 1)) == 0;
}

/// Return whether an `Int` is a power of two (magnitude only).
pub fn internal_int_is_power_of_two(a: &Int) -> bool {
    if internal_int_is_zero(a) {
        return false;
    }
    if !_digit_is_power_of_two(a.digit[a.used - 1]) {
        return false;
    }
    if a.used == 1 {
        return true;
    }
    let mut i = 0usize;
    while i < a.used - 1 {
        if a.digit[i] != 0 {
            return false;
        }
        i += 1;
    }
    return true;
}

/// Return whether an `Int` is a power of two.
pub fn internal_is_power_of_two(a: &Int) -> bool {
    return internal_int_is_power_of_two(a);
}

/// Return whether an `Int` is a non-negative power of two.
pub fn int_is_power_of_two(a: &Int) -> (bool, Error) {
    let err = error_if_non_finite(a);
    if err != Error::None {
        return (false, err);
    }
    return (
        a.sign == Sign::Zero_or_Positive && internal_int_is_power_of_two(a),
        Error::None,
    );
}

/// Return whether an `Int` is a power of two.
pub fn is_power_of_two(a: &Int) -> (bool, Error) {
    return int_is_power_of_two(a);
}

/// Return whether an `Int` is zero.
pub fn is_zero(a: &Int) -> (bool, Error) {
    return int_is_zero(a);
}

/// Return whether an `Int` is positive.
pub fn is_positive(a: &Int) -> (bool, Error) {
    return int_is_positive(a);
}

/// Return whether an `Int` is negative.
pub fn is_negative(a: &Int) -> (bool, Error) {
    return int_is_negative(a);
}

/// Return whether an `Int` is even.
pub fn is_even(a: &Int) -> (bool, Error) {
    return int_is_even(a);
}

/// Return whether an `Int` is odd.
pub fn is_odd(a: &Int) -> (bool, Error) {
    return int_is_odd(a);
}

/// Compare two `Int`s by magnitude.
pub fn internal_int_compare_magnitude(a: &Int, b: &Int) -> isize {
    if a.used != b.used {
        if a.used > b.used {
            return 1;
        }
        return -1;
    }
    let mut n = a.used;
    while n > 0 {
        n -= 1;
        if a.digit[n] != b.digit[n] {
            if a.digit[n] > b.digit[n] {
                return 1;
            }
            return -1;
        }
    }
    return 0;
}

/// Compare two `Int`s by magnitude.
pub fn internal_compare_magnitude(a: &Int, b: &Int) -> isize {
    return internal_int_compare_magnitude(a, b);
}

/// Compare two `Int`s by magnitude.
pub fn int_compare_magnitude(a: &Int, b: &Int) -> (isize, Error) {
    let ea = error_if_non_finite(a);
    if ea != Error::None {
        return (0, ea);
    }
    let eb = error_if_non_finite(b);
    if eb != Error::None {
        return (0, eb);
    }
    return (internal_int_compare_magnitude(a, b), Error::None);
}

/// Compare two `Int`s by magnitude.
pub fn cmp_mag(a: &Int, b: &Int) -> (isize, Error) {
    return int_compare_magnitude(a, b);
}

/// Compare two `Int`s signed.
pub fn internal_int_compare(a: &Int, b: &Int) -> isize {
    let a_negative = internal_int_is_negative(a);
    if a.sign != b.sign {
        if a_negative {
            return -1;
        }
        return 1;
    }
    if a_negative {
        return internal_int_compare_magnitude(b, a);
    }
    return internal_int_compare_magnitude(a, b);
}

/// Compare two `Int`s signed.
pub fn internal_compare(a: &Int, b: &Int) -> isize {
    return internal_int_compare(a, b);
}

/// Compare two `Int`s signed.
pub fn int_compare(a: &Int, b: &Int) -> (isize, Error) {
    let ea = error_if_non_finite(a);
    if ea != Error::None {
        return (0, ea);
    }
    let eb = error_if_non_finite(b);
    if eb != Error::None {
        return (0, eb);
    }
    return (internal_int_compare(a, b), Error::None);
}

/// Compare two `Int`s signed.
pub fn cmp(a: &Int, b: &Int) -> (isize, Error) {
    return int_compare(a, b);
}

/// Compare an `Int` to an unsigned digit.
pub fn internal_int_compare_digit(a: &Int, b: DIGIT) -> isize {
    if internal_int_is_negative(a) {
        return -1;
    }
    if a.used > 2 {
        return 1;
    }
    if a.used == 2 {
        let v = ((a.digit[1] as u128) << _DIGIT_BITS) | (a.digit[0] as u128);
        if v > b as u128 {
            return 1;
        }
        if v < b as u128 {
            return -1;
        }
        return 0;
    }
    if a.used == 0 {
        if b == 0 {
            return 0;
        }
        return -1;
    }
    if a.digit[0] < b {
        return -1;
    }
    if a.digit[0] == b {
        return 0;
    }
    return 1;
}

/// Compare an `Int` to an unsigned digit.
pub fn internal_compare_digit(a: &Int, b: DIGIT) -> isize {
    return internal_int_compare_digit(a, b);
}

/// Compare an `Int` to an unsigned digit.
pub fn int_compare_digit(a: &Int, b: DIGIT) -> (isize, Error) {
    let err = error_if_non_finite(a);
    if err != Error::None {
        return (0, err);
    }
    return (internal_int_compare_digit(a, b), Error::None);
}

/// Compare an `Int` to an unsigned digit.
pub fn cmp_digit(a: &Int, b: DIGIT) -> (isize, Error) {
    return int_compare_digit(a, b);
}

/// Return whether `a < b`.
pub fn int_less_than(a: &Int, b: &Int) -> (bool, Error) {
    let c = int_compare(a, b);
    if c.1 != Error::None {
        return (false, c.1);
    }
    return (c.0 < 0, Error::None);
}

/// Return whether `a < b`.
pub fn lt(a: &Int, b: &Int) -> (bool, Error) {
    return int_less_than(a, b);
}

/// Return whether `a < digit`.
pub fn int_less_than_digit(a: &Int, b: DIGIT) -> (bool, Error) {
    let c = int_compare_digit(a, b);
    if c.1 != Error::None {
        return (false, c.1);
    }
    return (c.0 < 0, Error::None);
}

/// Return whether `|a| < |b|`.
pub fn int_less_than_abs(a: &Int, b: &Int) -> (bool, Error) {
    let c = int_compare_magnitude(a, b);
    if c.1 != Error::None {
        return (false, c.1);
    }
    return (c.0 < 0, Error::None);
}

/// Return whether `|a| < |b|`.
pub fn lt_abs(a: &Int, b: &Int) -> (bool, Error) {
    return int_less_than_abs(a, b);
}

/// Return whether `a <= b`.
pub fn int_less_than_or_equal(a: &Int, b: &Int) -> (bool, Error) {
    let c = int_compare(a, b);
    if c.1 != Error::None {
        return (false, c.1);
    }
    return (c.0 <= 0, Error::None);
}

/// Return whether `a <= b`.
pub fn lteq(a: &Int, b: &Int) -> (bool, Error) {
    return int_less_than_or_equal(a, b);
}

/// Return whether `a <= digit`.
pub fn int_less_than_or_equal_digit(a: &Int, b: DIGIT) -> (bool, Error) {
    let c = int_compare_digit(a, b);
    if c.1 != Error::None {
        return (false, c.1);
    }
    return (c.0 <= 0, Error::None);
}

/// Return whether `|a| <= |b|`.
pub fn int_less_than_or_equal_abs(a: &Int, b: &Int) -> (bool, Error) {
    let c = int_compare_magnitude(a, b);
    if c.1 != Error::None {
        return (false, c.1);
    }
    return (c.0 <= 0, Error::None);
}

/// Return whether `a == b`.
pub fn int_equals(a: &Int, b: &Int) -> (bool, Error) {
    let c = int_compare(a, b);
    if c.1 != Error::None {
        return (false, c.1);
    }
    return (c.0 == 0, Error::None);
}

/// Return whether `a == b`.
pub fn eq(a: &Int, b: &Int) -> (bool, Error) {
    return int_equals(a, b);
}

/// Return whether `a == digit`.
pub fn int_equals_digit(a: &Int, b: DIGIT) -> (bool, Error) {
    let c = int_compare_digit(a, b);
    if c.1 != Error::None {
        return (false, c.1);
    }
    return (c.0 == 0, Error::None);
}

/// Return whether `|a| == |b|`.
pub fn int_equals_abs(a: &Int, b: &Int) -> (bool, Error) {
    let c = int_compare_magnitude(a, b);
    if c.1 != Error::None {
        return (false, c.1);
    }
    return (c.0 == 0, Error::None);
}

/// Return whether `|a| == |b|`.
pub fn eq_abs(a: &Int, b: &Int) -> (bool, Error) {
    return int_equals_abs(a, b);
}

/// Return whether `a >= b`.
pub fn int_greater_than_or_equal(a: &Int, b: &Int) -> (bool, Error) {
    let c = int_compare(a, b);
    if c.1 != Error::None {
        return (false, c.1);
    }
    return (c.0 >= 0, Error::None);
}

/// Return whether `a >= b`.
pub fn gteq(a: &Int, b: &Int) -> (bool, Error) {
    return int_greater_than_or_equal(a, b);
}

/// Return whether `a >= digit`.
pub fn int_greater_than_or_equal_digit(a: &Int, b: DIGIT) -> (bool, Error) {
    let c = int_compare_digit(a, b);
    if c.1 != Error::None {
        return (false, c.1);
    }
    return (c.0 >= 0, Error::None);
}

/// Return whether `|a| >= |b|`.
pub fn int_greater_than_or_equal_abs(a: &Int, b: &Int) -> (bool, Error) {
    let c = int_compare_magnitude(a, b);
    if c.1 != Error::None {
        return (false, c.1);
    }
    return (c.0 >= 0, Error::None);
}

/// Return whether `a > b`.
pub fn int_greater_than(a: &Int, b: &Int) -> (bool, Error) {
    let c = int_compare(a, b);
    if c.1 != Error::None {
        return (false, c.1);
    }
    return (c.0 > 0, Error::None);
}

/// Return whether `a > b`.
pub fn gt(a: &Int, b: &Int) -> (bool, Error) {
    return int_greater_than(a, b);
}

/// Return whether `a > digit`.
pub fn int_greater_than_digit(a: &Int, b: DIGIT) -> (bool, Error) {
    let c = int_compare_digit(a, b);
    if c.1 != Error::None {
        return (false, c.1);
    }
    return (c.0 > 0, Error::None);
}

/// Return whether `|a| > |b|`.
pub fn int_greater_than_abs(a: &Int, b: &Int) -> (bool, Error) {
    let c = int_compare_magnitude(a, b);
    if c.1 != Error::None {
        return (false, c.1);
    }
    return (c.0 > 0, Error::None);
}

/// Return whether `|a| > |b|`.
pub fn gt_abs(a: &Int, b: &Int) -> (bool, Error) {
    return int_greater_than_abs(a, b);
}

/// Return whether `a < b`.
pub fn internal_int_less_than(a: &Int, b: &Int) -> bool {
    return internal_int_compare(a, b) < 0;
}

/// Return whether `a < b`.
pub fn internal_lt(a: &Int, b: &Int) -> bool {
    return internal_int_less_than(a, b);
}

/// Return whether `a < digit`.
pub fn internal_int_less_than_digit(a: &Int, b: DIGIT) -> bool {
    return internal_int_compare_digit(a, b) < 0;
}

/// Return whether `|a| < |b|`.
pub fn internal_int_less_than_abs(a: &Int, b: &Int) -> bool {
    return internal_int_compare_magnitude(a, b) < 0;
}

/// Return whether `|a| < |b|`.
pub fn internal_lt_abs(a: &Int, b: &Int) -> bool {
    return internal_int_less_than_abs(a, b);
}

/// Return whether `a <= b`.
pub fn internal_int_less_than_or_equal(a: &Int, b: &Int) -> bool {
    return internal_int_compare(a, b) <= 0;
}

/// Return whether `a <= b`.
pub fn internal_lte(a: &Int, b: &Int) -> bool {
    return internal_int_less_than_or_equal(a, b);
}

/// Return whether `a <= digit`.
pub fn internal_int_less_than_or_equal_digit(a: &Int, b: DIGIT) -> bool {
    return internal_int_compare_digit(a, b) <= 0;
}

/// Return whether `|a| <= |b|`.
pub fn internal_int_less_than_or_equal_abs(a: &Int, b: &Int) -> bool {
    return internal_int_compare_magnitude(a, b) <= 0;
}

/// Return whether `|a| <= |b|`.
pub fn internal_lte_abs(a: &Int, b: &Int) -> bool {
    return internal_int_less_than_or_equal_abs(a, b);
}

/// Return whether `a == b`.
pub fn internal_int_equals(a: &Int, b: &Int) -> bool {
    return internal_int_compare(a, b) == 0;
}

/// Return whether `a == b`.
pub fn internal_eq(a: &Int, b: &Int) -> bool {
    return internal_int_equals(a, b);
}

/// Return whether `a == digit`.
pub fn internal_int_equals_digit(a: &Int, b: DIGIT) -> bool {
    return internal_int_compare_digit(a, b) == 0;
}

/// Return whether `|a| == |b|`.
pub fn internal_int_equals_abs(a: &Int, b: &Int) -> bool {
    return internal_int_compare_magnitude(a, b) == 0;
}

/// Return whether `|a| == |b|`.
pub fn internal_eq_abs(a: &Int, b: &Int) -> bool {
    return internal_int_equals_abs(a, b);
}

/// Return whether `a >= b`.
pub fn internal_int_greater_than_or_equal(a: &Int, b: &Int) -> bool {
    return internal_int_compare(a, b) >= 0;
}

/// Return whether `a >= b`.
pub fn internal_gte(a: &Int, b: &Int) -> bool {
    return internal_int_greater_than_or_equal(a, b);
}

/// Return whether `a >= digit`.
pub fn internal_int_greater_than_or_equal_digit(a: &Int, b: DIGIT) -> bool {
    return internal_int_compare_digit(a, b) >= 0;
}

/// Return whether `|a| >= |b|`.
pub fn internal_int_greater_than_or_equal_abs(a: &Int, b: &Int) -> bool {
    return internal_int_compare_magnitude(a, b) >= 0;
}

/// Return whether `|a| >= |b|`.
pub fn internal_gte_abs(a: &Int, b: &Int) -> bool {
    return internal_int_greater_than_or_equal_abs(a, b);
}

/// Return whether `a > b`.
pub fn internal_int_greater_than(a: &Int, b: &Int) -> bool {
    return internal_int_compare(a, b) > 0;
}

/// Return whether `a > b`.
pub fn internal_gt(a: &Int, b: &Int) -> bool {
    return internal_int_greater_than(a, b);
}

/// Return whether `a > digit`.
pub fn internal_int_greater_than_digit(a: &Int, b: DIGIT) -> bool {
    return internal_int_compare_digit(a, b) > 0;
}

/// Return whether `|a| > |b|`.
pub fn internal_int_greater_than_abs(a: &Int, b: &Int) -> bool {
    return internal_int_compare_magnitude(a, b) > 0;
}

/// Return whether `|a| > |b|`.
pub fn internal_gt_abs(a: &Int, b: &Int) -> bool {
    return internal_int_greater_than_abs(a, b);
}

/// Return the number of bits in an `Int`.
pub fn internal_count_bits(a: &Int) -> usize {
    if internal_int_is_zero(a) {
        return 0;
    }
    let count = (a.used - 1) * (_DIGIT_BITS as usize);
    let top = a.digit[a.used - 1];
    let clz = top.leading_zeros() as usize;
    return count + (_DIGIT_TYPE_BITS as usize - clz);
}

/// Return the number of bits in an `Int`.
pub fn count_bits(a: &Int) -> (usize, Error) {
    let err = error_if_non_finite(a);
    if err != Error::None {
        return (0, err);
    }
    return (internal_count_bits(a), Error::None);
}

/// Return the number of trailing zero bits, or zero for zero.
pub fn internal_int_count_lsb(a: &Int) -> (usize, Error) {
    if internal_int_is_zero(a) {
        return (0, Error::None);
    }
    let mut x = 0usize;
    while x < a.used && a.digit[x] == 0 {
        x += 1;
    }
    let q = a.digit[x];
    let mut count = x * (_DIGIT_BITS as usize);
    count += q.trailing_zeros() as usize;
    return (count, Error::None);
}

/// Return the number of trailing zero bits, or zero for zero.
pub fn internal_count_lsb(a: &Int) -> (usize, Error) {
    return internal_int_count_lsb(a);
}

/// Return the number of trailing zero bits, or zero for zero.
pub fn int_count_lsb(a: &Int) -> (usize, Error) {
    let err = error_if_non_finite(a);
    if err != Error::None {
        return (0, err);
    }
    return internal_int_count_lsb(a);
}

/// Return the number of trailing zero bits, or zero for zero.
pub fn count_lsb(a: &Int) -> (usize, Error) {
    return int_count_lsb(a);
}

/// Copy digits from `src` to `dest`.
pub fn _private_copy_digits(dest: &mut Int, src: &Int, digits: isize, offset: isize) -> Error {
    if offset < 0 || digits < 0 {
        return Error::Invalid_Argument;
    }
    let mut count = digits as usize;
    if offset as usize > src.digit.len() {
        return Error::Invalid_Argument;
    }
    if count > src.digit.len() - offset as usize {
        count = src.digit.len() - offset as usize;
    }
    if count > dest.digit.len() {
        count = dest.digit.len();
    }
    if count == 0 {
        return Error::None;
    }
    let mut i = 0usize;
    while i < count {
        dest.digit[i] = src.digit[offset as usize + i];
        i += 1;
    }
    return Error::None;
}

/// Copy digits from `src` to `dest`.
pub fn internal_copy_digits(dest: &mut Int, src: &Int, digits: isize, offset: isize) -> Error {
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    if digits < 0 || offset < 0 || offset as usize > src.digit.len() {
        return Error::Invalid_Argument;
    }
    let mut count = digits as usize;
    if count > src.digit.len() - offset as usize {
        count = src.digit.len() - offset as usize;
    }
    if count > dest.digit.len() {
        count = dest.digit.len();
    }
    if count == 0 {
        return Error::None;
    }
    return _private_copy_digits(dest, src, count as isize, offset);
}

/// Copy digits from `src` to `dest`.
pub fn copy_digits(dest: &mut Int, src: &Int, digits: isize, offset: isize) -> Error {
    let err = internal_clear_if_uninitialized(dest);
    if err != Error::None {
        return err;
    }
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(src);
    if err != Error::None {
        return err;
    }
    clear_non_finite(dest);
    return internal_copy_digits(dest, src, digits, offset);
}

/// Copy one `Int` to another.
pub fn internal_int_copy(dest: &mut Int, src: &Int, minimize: bool) -> Error {
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    let needed = if minimize {
        let mut n = src.used;
        if n < _MIN_DIGIT_COUNT {
            n = _MIN_DIGIT_COUNT;
        }
        n
    } else {
        let mut n = src.used;
        if n < _DEFAULT_DIGIT_COUNT {
            n = _DEFAULT_DIGIT_COUNT;
        }
        n
    };
    let err = internal_int_grow(dest, needed as isize, minimize);
    if err != Error::None {
        return err;
    }
    let mut i = 0usize;
    while i < src.used {
        dest.digit[i] = src.digit[i];
        i += 1;
    }
    dest.used = src.used;
    dest.sign = src.sign;
    dest.flags = src.flags;
    dest.flags.remove(Flags::IMMUTABLE);
    internal_int_zero_unused(dest, -1);
    return Error::None;
}

/// Copy one `Int` to another.
pub fn internal_copy(dest: &mut Int, src: &Int) -> Error {
    return internal_int_copy(dest, src, false);
}

/// Copy one `Int` to another.
pub fn int_copy(dest: &mut Int, src: &Int, minimize: bool) -> Error {
    return internal_int_copy(dest, src, minimize);
}

/// Set an `Int` from an integer value.
pub fn internal_int_set_from_integer<T: Int_Value>(
    dest: &mut Int,
    src: T,
    minimize: bool,
) -> Error {
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    let err = internal_clear_if_uninitialized(dest);
    if err != Error::None {
        return err;
    }
    dest.flags = Flags::EMPTY;
    dest.used = 0;
    dest.sign = if src.is_negative_value() {
        Sign::Negative
    } else {
        Sign::Zero_or_Positive
    };
    let mut temp = src.magnitude_u128();
    let mut i = 0usize;
    while temp != 0 {
        if i >= dest.digit.len() {
            let err = internal_int_grow(dest, (i + 1) as isize, false);
            if err != Error::None {
                return err;
            }
        }
        dest.digit[i] = (temp as DIGIT) & _MASK;
        dest.used += 1;
        temp >>= _DIGIT_BITS;
        i += 1;
    }
    internal_int_zero_unused(dest, -1);
    if dest.used == 0 {
        dest.sign = Sign::Zero_or_Positive;
    }
    if minimize {
        return internal_int_shrink(dest);
    }
    return Error::None;
}

/// Set an `Int` from an integer value.
pub fn int_set_from_integer<T: Int_Value>(dest: &mut Int, src: T, minimize: bool) -> Error {
    return internal_int_set_from_integer(dest, src, minimize);
}

/// Set an `Int` to zero.
pub fn internal_zero(dest: &mut Int) -> Error {
    return internal_int_clear(dest, false);
}

/// Set an `Int` to one.
pub fn internal_one(dest: &mut Int) -> Error {
    return internal_int_set_from_integer(dest, 1i32, false);
}

/// Set an `Int` to one.
pub fn one(dest: &mut Int) -> Error {
    return internal_one(dest);
}

/// Set an `Int` to minus one.
pub fn internal_minus_one(dest: &mut Int) -> Error {
    return internal_int_set_from_integer(dest, -1i32, false);
}

/// Set an `Int` to minus one.
pub fn minus_one(dest: &mut Int) -> Error {
    return internal_minus_one(dest);
}

/// Set an `Int` to positive infinity.
pub fn internal_inf(dest: &mut Int) -> Error {
    let err = internal_int_set_from_integer(dest, 1i32, false);
    if err != Error::None {
        return err;
    }
    dest.flags = Flags::INF;
    return Error::None;
}

/// Set an `Int` to positive infinity.
pub fn inf(dest: &mut Int) -> Error {
    return internal_inf(dest);
}

/// Set an `Int` to negative infinity.
pub fn internal_minus_inf(dest: &mut Int) -> Error {
    let err = internal_int_set_from_integer(dest, -1i32, false);
    if err != Error::None {
        return err;
    }
    dest.flags = Flags::INF;
    return Error::None;
}

/// Set an `Int` to negative infinity.
pub fn minus_inf(dest: &mut Int) -> Error {
    return internal_minus_inf(dest);
}

/// Set an `Int` to NaN.
pub fn internal_nan(dest: &mut Int) -> Error {
    let err = internal_int_set_from_integer(dest, 1i32, false);
    if err != Error::None {
        return err;
    }
    dest.flags = Flags::NAN;
    return Error::None;
}

/// Set an `Int` to NaN.
pub fn nan(dest: &mut Int) -> Error {
    return internal_nan(dest);
}

/// Set an `Int` to `2^power`.
pub fn internal_int_power_of_two(dest: &mut Int, power: isize) -> Error {
    if power < 0 || (power as usize) > _MAX_BIT_COUNT {
        return Error::Invalid_Argument;
    }
    let p = power as usize;
    let needed = (p / (_DIGIT_BITS as usize)) + 1;
    let err = internal_int_grow(dest, needed as isize, false);
    if err != Error::None {
        return err;
    }
    dest.used = needed;
    dest.sign = Sign::Zero_or_Positive;
    dest.flags = Flags::EMPTY;
    let mut i = 0usize;
    while i < dest.digit.len() {
        dest.digit[i] = 0;
        i += 1;
    }
    dest.digit[p / (_DIGIT_BITS as usize)] = 1u64 << (p % (_DIGIT_BITS as usize));
    return Error::None;
}

/// Set an `Int` to `2^power`.
pub fn power_of_two(dest: &mut Int, power: isize) -> Error {
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    return internal_int_power_of_two(dest, power);
}

/// Set `dest` to `|src|`.
pub fn internal_int_abs(dest: &mut Int, src: &Int) -> Error {
    if internal_int_is_zero(src) {
        let err = internal_int_clear(dest, false);
        if err != Error::None {
            return err;
        }
        dest.sign = Sign::Zero_or_Positive;
        return Error::None;
    }
    let err = internal_int_copy(dest, src, false);
    if err != Error::None {
        return err;
    }
    dest.sign = Sign::Zero_or_Positive;
    return Error::None;
}

/// Set `dest` to `|src|`.
pub fn internal_abs(dest: &mut Int, src: &Int) -> Error {
    return internal_int_abs(dest, src);
}

/// Set `dest` to `|src|`.
pub fn int_abs(dest: &mut Int, src: &Int) -> Error {
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    return internal_int_abs(dest, src);
}

/// Set `dest` to `-src`.
pub fn internal_int_neg(dest: &mut Int, src: &Int) -> Error {
    let sign = if internal_int_is_zero(src) || internal_int_is_negative(src) {
        Sign::Zero_or_Positive
    } else {
        Sign::Negative
    };
    let err = internal_int_copy(dest, src, false);
    if err != Error::None {
        return err;
    }
    dest.sign = sign;
    return Error::None;
}

/// Set `dest` to `-src`.
pub fn internal_neg(dest: &mut Int, src: &Int) -> Error {
    return internal_int_neg(dest, src);
}

/// Set `dest` to `-src`.
pub fn int_neg(dest: &mut Int, src: &Int) -> Error {
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    return internal_int_neg(dest, src);
}

/// Return the low 64 bits of an `Int`.
pub fn internal_get_low_u64(a: &Int) -> u64 {
    if a.used == 0 {
        return 0;
    }
    let mut v = a.digit[0];
    if a.used > 1 {
        v |= a.digit[1] << _DIGIT_BITS;
    }
    return v;
}

/// Return the low 32 bits of an `Int`.
pub fn internal_get_low_u32(a: &Int) -> u32 {
    if a.used == 0 {
        return 0;
    }
    return a.digit[0] as u32;
}

/// Extract an integer value from an `Int`.
pub fn internal_int_get<T: Int_Target>(a: &Int) -> (T, Error) {
    let mut target_bit_size = T::BITS as isize;
    if T::SIGNED {
        if a.sign == Sign::Zero_or_Positive {
            target_bit_size -= 1;
        }
    } else if a.sign == Sign::Negative {
        return (T::zero(), Error::Integer_Underflow);
    }

    let bits_used = internal_count_bits(a) as isize;
    if T::SIGNED && a.sign == Sign::Negative && bits_used == target_bit_size {
        let lsb = internal_int_count_lsb(a);
        if lsb.0 as isize != target_bit_size - 1 {
            return (T::min_value(), Error::Integer_Underflow);
        }
    }
    if bits_used > target_bit_size {
        if a.sign == Sign::Negative {
            return (T::min_value(), Error::Integer_Underflow);
        }
        return (T::max_value(), Error::Integer_Overflow);
    }

    let mut mag = 0u128;
    let mut i = a.used;
    while i > 0 {
        i -= 1;
        mag = (mag << _DIGIT_BITS) | (a.digit[i] as u128);
    }
    let negative = a.sign == Sign::Negative;
    return (T::from_mag(negative, mag), Error::None);
}

/// Extract an integer value from an `Int`.
pub fn internal_get<T: Int_Target>(a: &Int) -> (T, Error) {
    return internal_int_get::<T>(a);
}

/// Extract an integer value from an `Int`.
pub fn int_get<T: Int_Target>(a: &Int) -> (T, Error) {
    let err = error_if_non_finite(a);
    if err != Error::None {
        return (T::zero(), err);
    }
    return internal_int_get::<T>(a);
}

/// Extract an `i64` from an `Int`.
pub fn get_i64(a: &Int) -> (i64, Error) {
    return int_get::<i64>(a);
}

/// Extract a `u64` from an `Int`.
pub fn get_u64(a: &Int) -> (u64, Error) {
    return int_get::<u64>(a);
}

/// Extract an `i32` from an `Int`.
pub fn get_i32(a: &Int) -> (i32, Error) {
    return int_get::<i32>(a);
}

/// Extract a `u32` from an `Int`.
pub fn get_u32(a: &Int) -> (u32, Error) {
    return int_get::<u32>(a);
}

/// Extract an `i128` from an `Int`.
pub fn get_i128(a: &Int) -> (i128, Error) {
    return int_get::<i128>(a);
}

/// Extract a `u128` from an `Int`.
pub fn get_u128(a: &Int) -> (u128, Error) {
    return int_get::<u128>(a);
}

/// Extract an `i8` from an `Int`.
pub fn get_i8(a: &Int) -> (i8, Error) {
    return int_get::<i8>(a);
}

/// Extract a `u8` from an `Int`.
pub fn get_u8(a: &Int) -> (u8, Error) {
    return int_get::<u8>(a);
}

/// Extract an `i16` from an `Int`.
pub fn get_i16(a: &Int) -> (i16, Error) {
    return int_get::<i16>(a);
}

/// Extract a `u16` from an `Int`.
pub fn get_u16(a: &Int) -> (u16, Error) {
    return int_get::<u16>(a);
}

/// Extract an `isize` from an `Int`.
pub fn get_isize(a: &Int) -> (isize, Error) {
    return int_get::<isize>(a);
}

/// Extract a `usize` from an `Int`.
pub fn get_usize(a: &Int) -> (usize, Error) {
    return int_get::<usize>(a);
}

/// Extract a `u128` from an `Int`.
pub fn int_get_u128(a: &Int) -> (u128, Error) {
    return get_u128(a);
}

/// Extract an `i128` from an `Int`.
pub fn int_get_i128(a: &Int) -> (i128, Error) {
    return get_i128(a);
}

/// Extract a `u64` from an `Int`.
pub fn int_get_u64(a: &Int) -> (u64, Error) {
    return get_u64(a);
}

/// Extract an `i64` from an `Int`.
pub fn int_get_i64(a: &Int) -> (i64, Error) {
    return get_i64(a);
}

/// Extract a `u32` from an `Int`.
pub fn int_get_u32(a: &Int) -> (u32, Error) {
    return get_u32(a);
}

/// Extract an `i32` from an `Int`.
pub fn int_get_i32(a: &Int) -> (i32, Error) {
    return get_i32(a);
}

/// Convert an `Int` to `f64`.
pub fn internal_int_get_float(a: &Int) -> (f64, Error) {
    let bits = internal_count_bits(a);
    let mut res: f64;
    if bits <= _DIGIT_BITS as usize {
        if bits > 0 {
            res = a.digit[0] as f64;
        } else {
            res = 0.0;
        }
    } else if bits > 1024 {
        res = f64::INFINITY;
    } else {
        let shift = bits - 64;
        let top = internal_int_bitfield_extract(a, shift as isize, 64);
        let mut mantissa = top.0 as u64;
        let lsb = internal_int_count_lsb(a);
        if lsb.0 < shift {
            mantissa |= 1;
        }
        res = ldexp_f64(mantissa as f64, shift as i32);
    }
    if a.sign == Sign::Negative {
        res = -res;
    }
    return (res, Error::None);
}

/// Convert an `Int` to `f64`.
pub fn int_get_float(a: &Int) -> (f64, Error) {
    if a.flags.contains(Flags::NAN) {
        return (f64::NAN, Error::None);
    }
    if a.flags.contains(Flags::INF) {
        if a.sign == Sign::Negative {
            return (f64::NEG_INFINITY, Error::None);
        }
        return (f64::INFINITY, Error::None);
    }
    return internal_int_get_float(a);
}

/// Scale a float by a power of two.
pub(crate) fn ldexp_f64(x: f64, exp: i32) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    let bits = x.to_bits();
    let sign = bits & (1u64 << 63);
    let mut e = ((bits >> 52) & 0x7ff) as i32;
    let mut m = bits & ((1u64 << 52) - 1);
    if e == 0 {
        let mut shift = 0i32;
        while (m & (1u64 << 52)) == 0 {
            m <<= 1;
            shift += 1;
        }
        e = 1 - shift;
        m &= (1u64 << 52) - 1;
    }
    let new_e = e + exp;
    if new_e >= 0x7ff {
        return f64::from_bits(sign | (0x7ffu64 << 52));
    }
    if new_e <= 0 {
        let shift = 1 - new_e;
        if shift > 53 {
            return f64::from_bits(sign);
        }
        let full = m | (1u64 << 52);
        let rounded = round_shift_right(full, shift as u32);
        return f64::from_bits(sign | rounded);
    }
    return f64::from_bits(sign | ((new_e as u64) << 52) | m);
}

pub(crate) fn round_shift_right(v: u64, shift: u32) -> u64 {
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

/// Extract a bitfield from an `Int`.
pub fn internal_int_bitfield_extract(a: &Int, offset: isize, count: isize) -> (u128, Error) {
    if offset < 0 || (offset as usize) / (_DIGIT_BITS as usize) >= a.used {
        return (0, Error::Invalid_Argument);
    }
    if count == 1 {
        let limb = (offset as usize) / (_DIGIT_BITS as usize);
        let bit = (offset as usize) % (_DIGIT_BITS as usize);
        let i = 1u128 << bit;
        if ((a.digit[limb] as u128) & i) != 0 {
            return (1, Error::None);
        }
        return (0, Error::None);
    }
    if count > _WORD_BITS as isize || count < 1 {
        return (0, Error::Invalid_Argument);
    }
    let limb = (offset as usize) / (_DIGIT_BITS as usize);
    let mut bits_left = count as usize;
    let bits_offset = (offset as usize) % (_DIGIT_BITS as usize);
    let mut num_bits = bits_left;
    if num_bits > (_DIGIT_BITS as usize) - bits_offset {
        num_bits = (_DIGIT_BITS as usize) - bits_offset;
    }
    let mask = (1u128 << num_bits) - 1;
    let mut res = ((a.digit[limb] as u128) >> bits_offset) & mask;
    bits_left -= num_bits;
    if bits_left == 0 || limb + 1 >= a.used {
        return (res, Error::None);
    }
    let res_shift = num_bits;
    num_bits = bits_left;
    if num_bits > _DIGIT_BITS as usize {
        num_bits = _DIGIT_BITS as usize;
    }
    let mask2 = (1u128 << num_bits) - 1;
    res |= ((a.digit[limb + 1] as u128) & mask2) << res_shift;
    bits_left -= num_bits;
    if bits_left == 0 || limb + 2 >= a.used {
        return (res, Error::None);
    }
    let mask3 = (1u128 << bits_left) - 1;
    res |= ((a.digit[limb + 2] as u128) & mask3) << (res_shift + _DIGIT_BITS as usize);
    return (res, Error::None);
}

/// Extract a bitfield from an `Int`.
pub fn int_bitfield_extract(a: &Int, offset: isize, count: isize) -> (u128, Error) {
    let err = error_if_non_finite(a);
    if err != Error::None {
        return (0, err);
    }
    return internal_int_bitfield_extract(a, offset, count);
}

/// Extract a single bit as a `u128`.
pub fn internal_int_bitfield_extract_single(a: &Int, offset: isize) -> (u128, Error) {
    if offset < 0 {
        return (0, Error::Invalid_Argument);
    }
    let limb = (offset as usize) / (_DIGIT_BITS as usize);
    if limb >= a.used {
        return (0, Error::Invalid_Argument);
    }
    let bit = (offset as usize) % (_DIGIT_BITS as usize);
    let i = 1u128 << bit;
    if ((a.digit[limb] as u128) & i) != 0 {
        return (1, Error::None);
    }
    return (0, Error::None);
}

/// Extract a single bit as a `bool`.
pub fn internal_int_bitfield_extract_bool(a: &Int, offset: isize) -> (bool, Error) {
    if offset < 0 {
        return (false, Error::Invalid_Argument);
    }
    let limb = (offset as usize) / (_DIGIT_BITS as usize);
    if limb >= a.used {
        return (false, Error::Invalid_Argument);
    }
    let bit = (offset as usize) % (_DIGIT_BITS as usize);
    let i = 1u128 << bit;
    return (((a.digit[limb] as u128) & i) != 0, Error::None);
}

/// Set a single bit in an `Int`.
pub fn internal_int_bitfield_set_single(a: &mut Int, offset: isize) -> Error {
    if offset < 0 {
        return Error::Invalid_Argument;
    }
    let limb = (offset as usize) / (_DIGIT_BITS as usize);
    if limb >= a.used {
        return Error::Invalid_Argument;
    }
    let bit = (offset as usize) % (_DIGIT_BITS as usize);
    a.digit[limb] |= 1u64 << bit;
    return Error::None;
}

/// Unset a single bit in an `Int`.
pub fn internal_int_bitfield_unset_single(a: &mut Int, offset: isize) -> Error {
    if offset < 0 {
        return Error::Invalid_Argument;
    }
    let limb = (offset as usize) / (_DIGIT_BITS as usize);
    if limb >= a.used {
        return Error::Invalid_Argument;
    }
    let bit = (offset as usize) % (_DIGIT_BITS as usize);
    a.digit[limb] &= _MASK - (1u64 << bit);
    return internal_clamp(a);
}

/// Toggle a single bit in an `Int`.
pub fn internal_int_bitfield_toggle_single(a: &mut Int, offset: isize) -> Error {
    if offset < 0 {
        return Error::Invalid_Argument;
    }
    let limb = (offset as usize) / (_DIGIT_BITS as usize);
    if limb >= a.used {
        return Error::Invalid_Argument;
    }
    let bit = (offset as usize) % (_DIGIT_BITS as usize);
    a.digit[limb] ^= 1u64 << bit;
    return internal_clamp(a);
}

// Magnitude helpers used throughout the crate.

pub(crate) fn trim_mag(mut v: Vec<u64>) -> Vec<u64> {
    while v.len() > 0 && v[v.len() - 1] == 0 {
        v.pop();
    }
    return v;
}

pub(crate) fn mag_from_int(a: &Int) -> Vec<u64> {
    let mut v = Vec::with_capacity(a.used);
    let mut i = 0usize;
    while i < a.used {
        v.push(a.digit[i]);
        i += 1;
    }
    return trim_mag(v);
}

pub(crate) fn mag_cmp(a: &[u64], b: &[u64]) -> isize {
    let mut al = a.len();
    let mut bl = b.len();
    while al > 0 && a[al - 1] == 0 {
        al -= 1;
    }
    while bl > 0 && b[bl - 1] == 0 {
        bl -= 1;
    }
    if al != bl {
        if al > bl {
            return 1;
        }
        return -1;
    }
    let mut i = al;
    while i > 0 {
        i -= 1;
        if a[i] != b[i] {
            if a[i] > b[i] {
                return 1;
            }
            return -1;
        }
    }
    return 0;
}

pub(crate) fn mag_add(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut n = a.len();
    if b.len() > n {
        n = b.len();
    }
    let mut out = Vec::with_capacity(n + 1);
    let mut carry = 0u128;
    let mut i = 0usize;
    while i < n {
        let av = if i < a.len() { a[i] as u128 } else { 0 };
        let bv = if i < b.len() { b[i] as u128 } else { 0 };
        let sum = av + bv + carry;
        out.push((sum & _MASK as u128) as u64);
        carry = sum >> _DIGIT_BITS;
        i += 1;
    }
    if carry != 0 {
        out.push(carry as u64);
    }
    return trim_mag(out);
}

pub(crate) fn mag_sub(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut out = Vec::with_capacity(a.len());
    let mut borrow = 0i128;
    let mut i = 0usize;
    while i < a.len() {
        let bv = if i < b.len() { b[i] as i128 } else { 0 };
        let mut v = a[i] as i128 - bv - borrow;
        if v < 0 {
            v += 1i128 << _DIGIT_BITS;
            borrow = 1;
        } else {
            borrow = 0;
        }
        out.push(v as u64);
        i += 1;
    }
    return trim_mag(out);
}

pub(crate) fn mag_mul_digit(a: &[u64], d: u64) -> Vec<u64> {
    if d == 0 || a.len() == 0 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(a.len() + 1);
    let mut carry = 0u128;
    let mut i = 0usize;
    while i < a.len() {
        let cur = (a[i] as u128) * (d as u128) + carry;
        out.push((cur & _MASK as u128) as u64);
        carry = cur >> _DIGIT_BITS;
        i += 1;
    }
    if carry != 0 {
        out.push(carry as u64);
    }
    return trim_mag(out);
}

pub(crate) fn mag_mul(a: &[u64], b: &[u64]) -> Vec<u64> {
    if a.len() == 0 || b.len() == 0 {
        return Vec::new();
    }
    let mut out = vec![0u64; a.len() + b.len()];
    let mut i = 0usize;
    while i < a.len() {
        let mut carry = 0u128;
        let mut j = 0usize;
        while j < b.len() {
            let cur = out[i + j] as u128 + (a[i] as u128) * (b[j] as u128) + carry;
            out[i + j] = (cur & _MASK as u128) as u64;
            carry = cur >> _DIGIT_BITS;
            j += 1;
        }
        let mut k = i + b.len();
        while carry != 0 {
            let cur = out[k] as u128 + carry;
            out[k] = (cur & _MASK as u128) as u64;
            carry = cur >> _DIGIT_BITS;
            k += 1;
        }
        i += 1;
    }
    return trim_mag(out);
}

pub(crate) fn mag_shl_bits(a: &[u64], bits: usize) -> Vec<u64> {
    if a.len() == 0 || bits == 0 {
        return trim_mag(a.to_vec());
    }
    let word_shift = bits / (_DIGIT_BITS as usize);
    let bit_shift = bits % (_DIGIT_BITS as usize);
    let mut out = vec![0u64; a.len() + word_shift + 1];
    let mut carry = 0u64;
    let mut i = 0usize;
    while i < a.len() {
        let v = a[i];
        if bit_shift == 0 {
            out[i + word_shift] = v;
        } else {
            out[i + word_shift] = ((v << bit_shift) | carry) & _MASK;
            carry = v >> ((_DIGIT_BITS as usize) - bit_shift);
        }
        i += 1;
    }
    if bit_shift != 0 {
        out[a.len() + word_shift] = carry;
    }
    return trim_mag(out);
}

pub(crate) fn mag_shr_bits(a: &[u64], bits: usize) -> Vec<u64> {
    if a.len() == 0 || bits == 0 {
        return trim_mag(a.to_vec());
    }
    let word_shift = bits / (_DIGIT_BITS as usize);
    let bit_shift = bits % (_DIGIT_BITS as usize);
    if word_shift >= a.len() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(a.len() - word_shift);
    let mut i = word_shift;
    while i < a.len() {
        let mut v = a[i] >> bit_shift;
        if bit_shift != 0 && i + 1 < a.len() {
            v |= (a[i + 1] << ((_DIGIT_BITS as usize) - bit_shift)) & _MASK;
        }
        out.push(v & _MASK);
        i += 1;
    }
    return trim_mag(out);
}

pub(crate) fn mag_divmod_digit(a: &[u64], d: u64) -> (Vec<u64>, u64) {
    if a.len() == 0 {
        return (Vec::new(), 0);
    }
    let mut q = vec![0u64; a.len()];
    let mut rem = 0u128;
    let mut i = a.len();
    while i > 0 {
        i -= 1;
        let cur = (rem << _DIGIT_BITS) | (a[i] as u128);
        q[i] = (cur / (d as u128)) as u64;
        rem = cur % (d as u128);
    }
    return (trim_mag(q), rem as u64);
}

pub(crate) fn mag_divmod(a: &[u64], b: &[u64]) -> (Vec<u64>, Vec<u64>) {
    let aa = trim_mag(a.to_vec());
    let bb = trim_mag(b.to_vec());
    if bb.len() == 0 {
        return (Vec::new(), Vec::new());
    }
    if mag_cmp(&aa, &bb) < 0 {
        return (Vec::new(), aa);
    }
    if bb.len() == 1 {
        let (q, r) = mag_divmod_digit(&aa, bb[0]);
        if r == 0 {
            return (q, Vec::new());
        }
        return (q, vec![r]);
    }
    let n = bb.len();
    let top = bb[n - 1];
    let shift = top.leading_zeros() as usize - 1; // top bit is at 62 after shift
    let v = mag_shl_bits(&bb, shift);
    let mut u = mag_shl_bits(&aa, shift);
    let m = u.len() - n;
    u.push(0);
    let mut q = vec![0u64; m + 1];
    let base = 1u128 << _DIGIT_BITS;
    let mut j = m + 1;
    while j > 0 {
        j -= 1;
        let numerator = ((u[j + n] as u128) << _DIGIT_BITS) | (u[j + n - 1] as u128);
        let mut qhat = numerator / (v[n - 1] as u128);
        let mut rhat = numerator % (v[n - 1] as u128);
        if qhat >= base {
            qhat = base - 1;
            rhat = numerator - qhat * (v[n - 1] as u128);
        }
        while qhat * (v[n - 2] as u128) > (rhat << _DIGIT_BITS) + (u[j + n - 2] as u128) {
            qhat -= 1;
            rhat += v[n - 1] as u128;
            if rhat >= base {
                break;
            }
        }
        let mut carry = 0u128;
        let mut borrow = 0i128;
        let mut i = 0usize;
        while i < n {
            let p = qhat * (v[i] as u128) + carry;
            let p_low = (p & _MASK as u128) as i128;
            carry = p >> _DIGIT_BITS;
            let sub = u[j + i] as i128 - p_low - borrow;
            if sub < 0 {
                u[j + i] = (sub + (1i128 << _DIGIT_BITS)) as u64;
                borrow = 1;
            } else {
                u[j + i] = sub as u64;
                borrow = 0;
            }
            i += 1;
        }
        let sub = u[j + n] as i128 - carry as i128 - borrow;
        if sub < 0 {
            u[j + n] = (sub + (1i128 << _DIGIT_BITS)) as u64;
            qhat -= 1;
            let mut carry2 = 0u128;
            let mut k = 0usize;
            while k < n {
                let sum = u[j + k] as u128 + v[k] as u128 + carry2;
                u[j + k] = (sum & _MASK as u128) as u64;
                carry2 = sum >> _DIGIT_BITS;
                k += 1;
            }
            u[j + n] = ((u[j + n] as u128 + carry2) & _MASK as u128) as u64;
        } else {
            u[j + n] = sub as u64;
        }
        q[j] = qhat as u64;
    }
    let mut rem = Vec::with_capacity(n);
    let mut i = 0usize;
    while i < n {
        rem.push(u[i]);
        i += 1;
    }
    rem = mag_shr_bits(&rem, shift);
    return (trim_mag(q), trim_mag(rem));
}

pub(crate) fn mag_gcd(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut x = trim_mag(a.to_vec());
    let mut y = trim_mag(b.to_vec());
    while y.len() != 0 {
        let r = mag_divmod(&x, &y).1;
        x = y;
        y = r;
    }
    return x;
}

pub(crate) fn assign_mag(dest: &mut Int, mag: &[u64], sign: Sign, minimize: bool) -> Error {
    let trimmed = trim_mag(mag.to_vec());
    let mut needed = trimmed.len();
    if minimize {
        if needed < _MIN_DIGIT_COUNT {
            needed = _MIN_DIGIT_COUNT;
        }
    } else if needed < _DEFAULT_DIGIT_COUNT {
        needed = _DEFAULT_DIGIT_COUNT;
    }
    let err = internal_int_grow(dest, needed as isize, minimize);
    if err != Error::None {
        return err;
    }
    let mut i = 0usize;
    while i < trimmed.len() {
        dest.digit[i] = trimmed[i];
        i += 1;
    }
    while i < dest.digit.len() {
        dest.digit[i] = 0;
        i += 1;
    }
    dest.used = trimmed.len();
    if dest.used == 0 {
        dest.sign = Sign::Zero_or_Positive;
    } else {
        dest.sign = sign;
    }
    return Error::None;
}

/// Unsigned addition of magnitudes.
pub fn internal_int_add_unsigned(dest: &mut Int, a: &Int, b: &Int) -> Error {
    let ma = mag_from_int(a);
    let mb = mag_from_int(b);
    let m = mag_add(&ma, &mb);
    return assign_mag(dest, &m, Sign::Zero_or_Positive, false);
}

/// Unsigned addition of magnitudes.
pub fn internal_add_unsigned(dest: &mut Int, a: &Int, b: &Int) -> Error {
    return internal_int_add_unsigned(dest, a, b);
}

/// Unsigned subtraction of magnitudes, assuming `|a| >= |b|`.
pub fn internal_int_sub_unsigned(dest: &mut Int, a: &Int, b: &Int) -> Error {
    let ma = mag_from_int(a);
    let mb = mag_from_int(b);
    let m = mag_sub(&ma, &mb);
    return assign_mag(dest, &m, Sign::Zero_or_Positive, false);
}

/// Unsigned subtraction of magnitudes.
pub fn internal_sub_unsigned(dest: &mut Int, a: &Int, b: &Int) -> Error {
    return internal_int_sub_unsigned(dest, a, b);
}

/// Signed addition.
pub fn internal_int_add_signed(dest: &mut Int, a: &Int, b: &Int) -> Error {
    if a.sign == b.sign {
        let ma = mag_from_int(a);
        let mb = mag_from_int(b);
        let m = mag_add(&ma, &mb);
        return assign_mag(dest, &m, a.sign, false);
    }
    let ma = mag_from_int(a);
    let mb = mag_from_int(b);
    if mag_cmp(&ma, &mb) < 0 {
        let m = mag_sub(&mb, &ma);
        return assign_mag(dest, &m, b.sign, false);
    }
    let m = mag_sub(&ma, &mb);
    return assign_mag(dest, &m, a.sign, false);
}

/// Signed addition.
pub fn internal_add_signed(dest: &mut Int, a: &Int, b: &Int) -> Error {
    return internal_int_add_signed(dest, a, b);
}

/// Add an unsigned digit to an `Int`.
pub fn internal_int_add_digit(dest: &mut Int, a: &Int, digit: DIGIT) -> Error {
    if digit > _MASK {
        let mut t = Int::new();
        let err = internal_int_set_from_integer(&mut t, digit, false);
        if err != Error::None {
            return err;
        }
        return internal_int_add_signed(dest, a, &t);
    }
    let ma = mag_from_int(a);
    let md = vec![digit];
    if a.sign == Sign::Negative {
        if mag_cmp(&ma, &md) >= 0 {
            let m = mag_sub(&ma, &md);
            return assign_mag(dest, &m, Sign::Negative, false);
        }
        let m = mag_sub(&md, &ma);
        return assign_mag(dest, &m, Sign::Zero_or_Positive, false);
    }
    let m = mag_add(&ma, &md);
    return assign_mag(dest, &m, Sign::Zero_or_Positive, false);
}

/// Add an unsigned digit to an `Int`.
pub fn internal_add_digit(dest: &mut Int, a: &Int, digit: DIGIT) -> Error {
    return internal_int_add_digit(dest, a, digit);
}

/// Increment an `Int` by one.
pub fn internal_int_incr(dest: &mut Int) -> Error {
    let copy = dest.clone();
    return internal_int_add_digit(dest, &copy, 1);
}

/// Increment an `Int` by one.
pub fn internal_incr(dest: &mut Int) -> Error {
    return internal_int_incr(dest);
}

/// Signed subtraction.
pub fn internal_int_sub_signed(dest: &mut Int, number: &Int, decrease: &Int) -> Error {
    if number.sign != decrease.sign {
        let ma = mag_from_int(number);
        let mb = mag_from_int(decrease);
        let m = mag_add(&ma, &mb);
        return assign_mag(dest, &m, number.sign, false);
    }
    let ma = mag_from_int(number);
    let mb = mag_from_int(decrease);
    if mag_cmp(&ma, &mb) < 0 {
        let m = mag_sub(&mb, &ma);
        let sign = if number.sign == Sign::Zero_or_Positive {
            Sign::Negative
        } else {
            Sign::Zero_or_Positive
        };
        return assign_mag(dest, &m, sign, false);
    }
    let m = mag_sub(&ma, &mb);
    return assign_mag(dest, &m, number.sign, false);
}

/// Signed subtraction.
pub fn internal_sub_signed(dest: &mut Int, number: &Int, decrease: &Int) -> Error {
    return internal_int_sub_signed(dest, number, decrease);
}

/// Subtract an unsigned digit from an `Int`.
pub fn internal_int_sub_digit(dest: &mut Int, number: &Int, digit: DIGIT) -> Error {
    if digit > _MASK {
        let mut t = Int::new();
        let err = internal_int_set_from_integer(&mut t, digit, false);
        if err != Error::None {
            return err;
        }
        return internal_int_sub_signed(dest, number, &t);
    }
    let ma = mag_from_int(number);
    let md = vec![digit];
    if number.sign == Sign::Negative {
        let m = mag_add(&ma, &md);
        return assign_mag(dest, &m, Sign::Negative, false);
    }
    if mag_cmp(&ma, &md) < 0 {
        let m = mag_sub(&md, &ma);
        return assign_mag(dest, &m, Sign::Negative, false);
    }
    let m = mag_sub(&ma, &md);
    return assign_mag(dest, &m, Sign::Zero_or_Positive, false);
}

/// Subtract an unsigned digit from an `Int`.
pub fn internal_sub_digit(dest: &mut Int, number: &Int, digit: DIGIT) -> Error {
    return internal_int_sub_digit(dest, number, digit);
}

/// Decrement an `Int` by one.
pub fn internal_int_decr(dest: &mut Int) -> Error {
    let copy = dest.clone();
    return internal_int_sub_digit(dest, &copy, 1);
}

/// Decrement an `Int` by one.
pub fn internal_decr(dest: &mut Int) -> Error {
    return internal_int_decr(dest);
}

/// High-level addition.
pub fn int_add(dest: &mut Int, a: &Int, b: &Int) -> Error {
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(a);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(b);
    if err != Error::None {
        return err;
    }
    clear_non_finite(dest);
    return internal_int_add_signed(dest, a, b);
}

/// Add an unsigned digit to an `Int`.
pub fn int_add_digit(dest: &mut Int, a: &Int, digit: DIGIT) -> Error {
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(a);
    if err != Error::None {
        return err;
    }
    clear_non_finite(dest);
    return internal_int_add_digit(dest, a, digit);
}

/// High-level subtraction.
pub fn int_sub(dest: &mut Int, number: &Int, decrease: &Int) -> Error {
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(number);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(decrease);
    if err != Error::None {
        return err;
    }
    clear_non_finite(dest);
    return internal_int_sub_signed(dest, number, decrease);
}

/// Subtract an unsigned digit from an `Int`.
pub fn int_sub_digit(dest: &mut Int, a: &Int, digit: DIGIT) -> Error {
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(a);
    if err != Error::None {
        return err;
    }
    clear_non_finite(dest);
    return internal_int_sub_digit(dest, a, digit);
}

/// Halve an `Int` (arithmetic shift right by one).
pub fn internal_int_shr1(dest: &mut Int, src: &Int) -> Error {
    let ma = mag_from_int(src);
    let m = mag_shr_bits(&ma, 1);
    return assign_mag(dest, &m, src.sign, true);
}

/// Halve an `Int`.
pub fn int_halve(dest: &mut Int, src: &Int) -> Error {
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(src);
    if err != Error::None {
        return err;
    }
    clear_non_finite(dest);
    return internal_int_shr1(dest, src);
}

/// Halve an `Int`.
pub fn halve(dest: &mut Int, src: &Int) -> Error {
    return int_halve(dest, src);
}

/// Double an `Int`.
pub fn internal_int_shl1(dest: &mut Int, src: &Int) -> Error {
    let ma = mag_from_int(src);
    let m = mag_shl_bits(&ma, 1);
    return assign_mag(dest, &m, src.sign, false);
}

/// Double an `Int`.
pub fn int_double(dest: &mut Int, src: &Int) -> Error {
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(src);
    if err != Error::None {
        return err;
    }
    clear_non_finite(dest);
    return internal_int_shl1(dest, src);
}

/// Double an `Int`.
pub fn double(dest: &mut Int, src: &Int) -> Error {
    return int_double(dest, src);
}

/// Multiply an `Int` by a digit.
pub fn internal_int_mul_digit(dest: &mut Int, src: &Int, multiplier: DIGIT) -> Error {
    if multiplier == 0 || src.used == 0 {
        let err = internal_int_clear(dest, false);
        if err != Error::None {
            return err;
        }
        return Error::None;
    }
    if multiplier == 1 {
        return internal_int_copy(dest, src, false);
    }
    if multiplier == 2 {
        return internal_int_shl1(dest, src);
    }
    if _digit_is_power_of_two(multiplier) {
        let ix = multiplier.trailing_zeros() as isize;
        return internal_int_shl(dest, src, ix);
    }
    if multiplier > _MASK {
        let mut t = Int::new();
        let err = internal_int_set_from_integer(&mut t, multiplier, false);
        if err != Error::None {
            return err;
        }
        return internal_int_mul(dest, src, &t);
    }
    let ma = mag_from_int(src);
    let m = mag_mul_digit(&ma, multiplier);
    return assign_mag(dest, &m, src.sign, false);
}

/// Multiply an `Int` by a digit.
pub fn internal_mul_digit(dest: &mut Int, src: &Int, multiplier: DIGIT) -> Error {
    return internal_int_mul_digit(dest, src, multiplier);
}

/// Multiply an `Int` by a digit.
pub fn int_mul_digit(dest: &mut Int, src: &Int, multiplier: DIGIT) -> Error {
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(src);
    if err != Error::None {
        return err;
    }
    clear_non_finite(dest);
    return internal_int_mul_digit(dest, src, multiplier);
}

/// High-level multiplication.
pub fn internal_int_mul(dest: &mut Int, src: &Int, multiplier: &Int) -> Error {
    if multiplier.used == 0 || src.used == 0 {
        let err = internal_int_clear(dest, false);
        if err != Error::None {
            return err;
        }
        return Error::None;
    }
    let neg = src.sign != multiplier.sign;
    let ma = mag_from_int(src);
    let mb = mag_from_int(multiplier);
    let m = mag_mul(&ma, &mb);
    let sign = if neg {
        Sign::Negative
    } else {
        Sign::Zero_or_Positive
    };
    return assign_mag(dest, &m, sign, false);
}

/// High-level multiplication.
pub fn internal_mul(dest: &mut Int, src: &Int, multiplier: &Int) -> Error {
    return internal_int_mul(dest, src, multiplier);
}

/// High-level multiplication.
pub fn int_mul(dest: &mut Int, src: &Int, multiplier: &Int) -> Error {
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(src);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(multiplier);
    if err != Error::None {
        return err;
    }
    clear_non_finite(dest);
    return internal_int_mul(dest, src, multiplier);
}

/// Square an `Int`.
pub fn internal_int_sqr(dest: &mut Int, src: &Int) -> Error {
    return internal_int_mul(dest, src, src);
}

/// Square an `Int`.
pub fn internal_sqr(dest: &mut Int, src: &Int) -> Error {
    return internal_int_sqr(dest, src);
}

/// Square an `Int`.
pub fn int_sqr(dest: &mut Int, src: &Int) -> Error {
    return int_mul(dest, src, src);
}

/// Square an `Int`.
pub fn sqr(dest: &mut Int, src: &Int) -> Error {
    return int_sqr(dest, src);
}

/// Divide two magnitudes, returning quotient and remainder.
pub fn internal_int_divmod(
    quotient: Option<&mut Int>,
    remainder: Option<&mut Int>,
    numerator: &Int,
    denominator: &Int,
) -> Error {
    if denominator.used == 0 {
        return Error::Division_by_Zero;
    }
    let ma = mag_from_int(numerator);
    let mb = mag_from_int(denominator);
    let (q, r) = mag_divmod(&ma, &mb);
    if let Some(qd) = quotient {
        let neg = numerator.sign != denominator.sign;
        let sign = if neg {
            Sign::Negative
        } else {
            Sign::Zero_or_Positive
        };
        let err = assign_mag(qd, &q, sign, false);
        if err != Error::None {
            return err;
        }
    }
    if let Some(rd) = remainder {
        let err = assign_mag(rd, &r, numerator.sign, false);
        if err != Error::None {
            return err;
        }
    }
    return Error::None;
}

/// Divide two magnitudes.
pub fn internal_divmod(
    quotient: Option<&mut Int>,
    remainder: Option<&mut Int>,
    numerator: &Int,
    denominator: &Int,
) -> Error {
    return internal_int_divmod(quotient, remainder, numerator, denominator);
}

/// Divide two `Int`s, returning quotient and remainder.
pub fn int_divmod(
    mut quotient: Option<&mut Int>,
    mut remainder: Option<&mut Int>,
    numerator: &Int,
    denominator: &Int,
) -> Error {
    if quotient.is_none() && remainder.is_none() {
        return Error::None;
    }
    if let Some(q) = quotient.as_ref() {
        let err = error_if_immutable(*q);
        if err != Error::None {
            return err;
        }
    }
    if let Some(r) = remainder.as_ref() {
        let err = error_if_immutable(*r);
        if err != Error::None {
            return err;
        }
    }
    let err = error_if_non_finite(numerator);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(denominator);
    if err != Error::None {
        return err;
    }
    if let Some(q) = quotient.as_mut() {
        clear_non_finite(*q);
    }
    if let Some(r) = remainder.as_mut() {
        clear_non_finite(*r);
    }
    return internal_int_divmod(quotient, remainder, numerator, denominator);
}

/// Divide two `Int`s.
pub fn divmod(
    quotient: Option<&mut Int>,
    remainder: Option<&mut Int>,
    numerator: &Int,
    denominator: &Int,
) -> Error {
    return int_divmod(quotient, remainder, numerator, denominator);
}

/// Divide an `Int` by a digit.
pub fn internal_int_divmod_digit(
    quotient: Option<&mut Int>,
    numerator: &Int,
    denominator: DIGIT,
) -> (DIGIT, Error) {
    if denominator == 0 {
        return (0, Error::Division_by_Zero);
    }
    if denominator == 1 || numerator.used == 0 {
        if let Some(q) = quotient {
            let err = internal_int_copy(q, numerator, false);
            if err != Error::None {
                return (0, err);
            }
        }
        return (0, Error::None);
    }
    let ma = mag_from_int(numerator);
    let (q, r) = mag_divmod_digit(&ma, denominator);
    if let Some(qd) = quotient {
        let err = assign_mag(qd, &q, numerator.sign, false);
        if err != Error::None {
            return (r, err);
        }
    }
    return (r, Error::None);
}

/// Divide an `Int` by a digit.
pub fn internal_divmod_digit(
    quotient: Option<&mut Int>,
    numerator: &Int,
    denominator: DIGIT,
) -> (DIGIT, Error) {
    return internal_int_divmod_digit(quotient, numerator, denominator);
}

/// Divide an `Int` by a digit.
pub fn int_divmod_digit(quotient: &mut Int, numerator: &Int, denominator: DIGIT) -> (DIGIT, Error) {
    let err = error_if_immutable(quotient);
    if err != Error::None {
        return (0, err);
    }
    let err = error_if_non_finite(numerator);
    if err != Error::None {
        return (0, err);
    }
    clear_non_finite(quotient);
    return internal_int_divmod_digit(Some(quotient), numerator, denominator);
}

/// Divide two `Int`s.
pub fn internal_int_div(dest: &mut Int, numerator: &Int, denominator: &Int) -> Error {
    return internal_int_divmod(Some(dest), None, numerator, denominator);
}

/// Divide two `Int`s.
pub fn internal_div(dest: &mut Int, numerator: &Int, denominator: &Int) -> Error {
    return internal_int_div(dest, numerator, denominator);
}

/// Divide two `Int`s.
pub fn int_div(quotient: &mut Int, numerator: &Int, denominator: &Int) -> Error {
    let err = error_if_immutable(quotient);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(numerator);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(denominator);
    if err != Error::None {
        return err;
    }
    clear_non_finite(quotient);
    return internal_int_divmod(Some(quotient), None, numerator, denominator);
}

/// Divide two `Int`s.
pub fn div(quotient: &mut Int, numerator: &Int, denominator: &Int) -> Error {
    return int_div(quotient, numerator, denominator);
}

/// Divide an `Int` by a digit.
pub fn int_div_digit(quotient: &mut Int, numerator: &Int, denominator: DIGIT) -> Error {
    let err = error_if_immutable(quotient);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(numerator);
    if err != Error::None {
        return err;
    }
    clear_non_finite(quotient);
    let res = internal_int_divmod_digit(Some(quotient), numerator, denominator);
    return res.1;
}

/// Compute the remainder of `numerator / denominator` with the divisor's sign.
pub fn internal_int_mod(remainder: &mut Int, numerator: &Int, denominator: &Int) -> Error {
    let err = internal_int_divmod(None, Some(remainder), numerator, denominator);
    if err != Error::None {
        return err;
    }
    if remainder.used == 0 || denominator.sign == remainder.sign {
        return Error::None;
    }
    let copy = remainder.clone();
    return internal_int_add_signed(remainder, &copy, denominator);
}

/// Compute the remainder of `numerator / denominator`.
pub fn internal_mod(remainder: &mut Int, numerator: &Int, denominator: &Int) -> Error {
    return internal_int_mod(remainder, numerator, denominator);
}

/// Compute the remainder of `numerator / denominator`.
pub fn int_mod(remainder: &mut Int, numerator: &Int, denominator: &Int) -> Error {
    let err = error_if_immutable(remainder);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(numerator);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(denominator);
    if err != Error::None {
        return err;
    }
    clear_non_finite(remainder);
    return internal_int_mod(remainder, numerator, denominator);
}

/// Compute the remainder of `numerator / denominator`.
pub fn mod_int(remainder: &mut Int, numerator: &Int, denominator: &Int) -> Error {
    return int_mod(remainder, numerator, denominator);
}

/// Compute the remainder of `numerator / digit`.
pub fn internal_int_mod_digit(numerator: &Int, denominator: DIGIT) -> (DIGIT, Error) {
    let res = internal_int_divmod_digit(None, numerator, denominator);
    if res.1 != Error::None {
        return res;
    }
    let mut rem = res.0;
    if rem != 0 && numerator.sign == Sign::Negative {
        rem = denominator - rem;
    }
    return (rem, Error::None);
}

/// Compute the remainder of `numerator / digit`.
pub fn internal_mod_digit(numerator: &Int, denominator: DIGIT) -> (DIGIT, Error) {
    return internal_int_mod_digit(numerator, denominator);
}

/// Compute the remainder of `numerator / digit`.
pub fn int_mod_digit(numerator: &Int, denominator: DIGIT) -> (DIGIT, Error) {
    let err = error_if_non_finite(numerator);
    if err != Error::None {
        return (0, err);
    }
    return internal_int_mod_digit(numerator, denominator);
}

/// Compute `(number + addend) % modulus`.
pub fn internal_int_addmod(
    remainder: &mut Int,
    number: &Int,
    addend: &Int,
    modulus: &Int,
) -> Error {
    let mut t = Int::new();
    let err = internal_int_add_signed(&mut t, number, addend);
    if err != Error::None {
        return err;
    }
    return internal_int_mod(remainder, &t, modulus);
}

/// Compute `(number + addend) % modulus`.
pub fn internal_addmod(remainder: &mut Int, number: &Int, addend: &Int, modulus: &Int) -> Error {
    return internal_int_addmod(remainder, number, addend, modulus);
}

/// Compute `(number + addend) % modulus`.
pub fn int_addmod(remainder: &mut Int, number: &Int, addend: &Int, modulus: &Int) -> Error {
    let err = error_if_immutable(remainder);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(number);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(addend);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(modulus);
    if err != Error::None {
        return err;
    }
    clear_non_finite(remainder);
    return internal_int_addmod(remainder, number, addend, modulus);
}

/// Compute `(number - decrease) % modulus`.
pub fn internal_int_submod(
    remainder: &mut Int,
    number: &Int,
    decrease: &Int,
    modulus: &Int,
) -> Error {
    let mut t = Int::new();
    let err = internal_int_sub_signed(&mut t, number, decrease);
    if err != Error::None {
        return err;
    }
    return internal_int_mod(remainder, &t, modulus);
}

/// Compute `(number - decrease) % modulus`.
pub fn internal_submod(remainder: &mut Int, number: &Int, decrease: &Int, modulus: &Int) -> Error {
    return internal_int_submod(remainder, number, decrease, modulus);
}

/// Compute `(number - decrease) % modulus`.
pub fn int_submod(remainder: &mut Int, number: &Int, decrease: &Int, modulus: &Int) -> Error {
    let err = error_if_immutable(remainder);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(number);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(decrease);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(modulus);
    if err != Error::None {
        return err;
    }
    clear_non_finite(remainder);
    return internal_int_submod(remainder, number, decrease, modulus);
}

/// Compute `(number * multiplicand) % modulus`.
pub fn internal_int_mulmod(
    remainder: &mut Int,
    number: &Int,
    multiplicand: &Int,
    modulus: &Int,
) -> Error {
    let mut t = Int::new();
    let err = internal_int_mul(&mut t, number, multiplicand);
    if err != Error::None {
        return err;
    }
    return internal_int_mod(remainder, &t, modulus);
}

/// Compute `(number * multiplicand) % modulus`.
pub fn internal_mulmod(
    remainder: &mut Int,
    number: &Int,
    multiplicand: &Int,
    modulus: &Int,
) -> Error {
    return internal_int_mulmod(remainder, number, multiplicand, modulus);
}

/// Compute `(number * multiplicand) % modulus`.
pub fn int_mulmod(remainder: &mut Int, number: &Int, multiplicand: &Int, modulus: &Int) -> Error {
    let err = error_if_immutable(remainder);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(number);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(multiplicand);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(modulus);
    if err != Error::None {
        return err;
    }
    clear_non_finite(remainder);
    return internal_int_mulmod(remainder, number, multiplicand, modulus);
}

/// Compute `(number * number) % modulus`.
pub fn internal_int_sqrmod(remainder: &mut Int, number: &Int, modulus: &Int) -> Error {
    let mut t = Int::new();
    let err = internal_int_mul(&mut t, number, number);
    if err != Error::None {
        return err;
    }
    return internal_int_mod(remainder, &t, modulus);
}

/// Compute `(number * number) % modulus`.
pub fn internal_sqrmod(remainder: &mut Int, number: &Int, modulus: &Int) -> Error {
    return internal_int_sqrmod(remainder, number, modulus);
}

/// Compute `(number * number) % modulus`.
pub fn int_sqrmod(remainder: &mut Int, number: &Int, modulus: &Int) -> Error {
    let err = error_if_immutable(remainder);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(number);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(modulus);
    if err != Error::None {
        return err;
    }
    clear_non_finite(remainder);
    return internal_int_sqrmod(remainder, number, modulus);
}

/// Compute `numerator % (1 << bits)`.
pub fn internal_int_mod_bits(remainder: &mut Int, numerator: &Int, bits: isize) -> Error {
    if bits == 0 {
        return internal_int_clear(remainder, false);
    }
    let err = internal_int_copy(remainder, numerator, false);
    if err != Error::None {
        return err;
    }
    if bits as usize >= numerator.used * (_DIGIT_BITS as usize) {
        return Error::None;
    }
    let zero_count = (bits as usize) / (_DIGIT_BITS as usize)
        + if (bits as usize) % (_DIGIT_BITS as usize) == 0 {
            0
        } else {
            1
        };
    let mut i = zero_count;
    while i < remainder.digit.len() {
        remainder.digit[i] = 0;
        i += 1;
    }
    let limb = (bits as usize) / (_DIGIT_BITS as usize);
    let bit = (bits as usize) % (_DIGIT_BITS as usize);
    if limb < remainder.digit.len() {
        remainder.digit[limb] &= (1u64 << bit) - 1;
    }
    return internal_clamp(remainder);
}

/// Compute `numerator % (1 << bits)`.
pub fn int_mod_bits(remainder: &mut Int, numerator: &Int, bits: isize) -> Error {
    let err = error_if_immutable(remainder);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(numerator);
    if err != Error::None {
        return err;
    }
    clear_non_finite(remainder);
    if bits < 0 {
        return Error::Invalid_Argument;
    }
    return internal_int_mod_bits(remainder, numerator, bits);
}

/// Compute `numerator % (1 << bits)`.
pub fn mod_bits(remainder: &mut Int, numerator: &Int, bits: isize) -> Error {
    return int_mod_bits(remainder, numerator, bits);
}

/// Shift left by `bits`.
pub fn internal_int_shl(dest: &mut Int, src: &Int, bits: isize) -> Error {
    if bits < 0 {
        return Error::Invalid_Argument;
    }
    let ma = mag_from_int(src);
    let m = mag_shl_bits(&ma, bits as usize);
    return assign_mag(dest, &m, src.sign, false);
}

/// Shift left by `bits`.
pub fn internal_shl(dest: &mut Int, src: &Int, bits: isize) -> Error {
    return internal_int_shl(dest, src, bits);
}

/// Shift left by `bits`.
pub fn int_shl(dest: &mut Int, src: &Int, bits: isize) -> Error {
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(src);
    if err != Error::None {
        return err;
    }
    clear_non_finite(dest);
    return internal_int_shl(dest, src, bits);
}

/// Shift left by `bits`.
pub fn shl(dest: &mut Int, src: &Int, bits: isize) -> Error {
    return int_shl(dest, src, bits);
}

/// Shift right by `bits`, optionally storing the remainder.
pub fn internal_int_shrmod(
    quotient: &mut Int,
    remainder: Option<&mut Int>,
    numerator: &Int,
    bits: isize,
) -> Error {
    if bits < 0 {
        return Error::Invalid_Argument;
    }
    let err = internal_int_copy(quotient, numerator, false);
    if err != Error::None {
        return err;
    }
    if let Some(rem) = remainder {
        let err = internal_int_mod_bits(rem, numerator, bits);
        if err != Error::None {
            return err;
        }
    }
    let ma = mag_from_int(quotient);
    let m = mag_shr_bits(&ma, bits as usize);
    return assign_mag(quotient, &m, quotient.sign, false);
}

/// Shift right by `bits`, optionally storing the remainder.
pub fn internal_shrmod(
    quotient: &mut Int,
    remainder: Option<&mut Int>,
    numerator: &Int,
    bits: isize,
) -> Error {
    return internal_int_shrmod(quotient, remainder, numerator, bits);
}

/// Shift right by `bits`.
pub fn internal_int_shr(dest: &mut Int, source: &Int, bits: isize) -> Error {
    return internal_int_shrmod(dest, None, source, bits);
}

/// Shift right by `bits`.
pub fn internal_shr(dest: &mut Int, source: &Int, bits: isize) -> Error {
    return internal_int_shr(dest, source, bits);
}

/// Shift right by `bits`.
pub fn int_shr(dest: &mut Int, source: &Int, bits: isize) -> Error {
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(source);
    if err != Error::None {
        return err;
    }
    clear_non_finite(dest);
    return internal_int_shr(dest, source, bits);
}

/// Shift right by `bits`.
pub fn shr(dest: &mut Int, source: &Int, bits: isize) -> Error {
    return int_shr(dest, source, bits);
}

/// Shift right by `bits`, optionally storing the remainder.
pub fn int_shrmod(
    quotient: &mut Int,
    mut remainder: Option<&mut Int>,
    numerator: &Int,
    bits: isize,
) -> Error {
    let err = error_if_immutable(quotient);
    if err != Error::None {
        return err;
    }
    if let Some(r) = remainder.as_ref() {
        let err = error_if_immutable(r);
        if err != Error::None {
            return err;
        }
    }
    let err = error_if_non_finite(numerator);
    if err != Error::None {
        return err;
    }
    clear_non_finite(quotient);
    if let Some(r) = remainder.as_mut() {
        clear_non_finite(*r);
    }
    return internal_int_shrmod(quotient, remainder, numerator, bits);
}

/// Shift right by `bits`, optionally storing the remainder.
pub fn shrmod(
    quotient: &mut Int,
    remainder: Option<&mut Int>,
    numerator: &Int,
    bits: isize,
) -> Error {
    return int_shrmod(quotient, remainder, numerator, bits);
}

/// Arithmetic shift right with sign extension.
pub fn internal_int_shr_signed(dest: &mut Int, src: &Int, bits: isize) -> Error {
    if src.sign == Sign::Zero_or_Positive {
        return internal_int_shr(dest, src, bits);
    }
    let mut t = Int::new();
    let err = internal_int_add_digit(&mut t, src, 1);
    if err != Error::None {
        return err;
    }
    let tcopy = t.clone();
    let err = internal_int_shr(&mut t, &tcopy, bits);
    if err != Error::None {
        return err;
    }
    return internal_int_sub_digit(dest, &t, 1);
}

/// Arithmetic shift right with sign extension.
pub fn internal_shr_signed(dest: &mut Int, src: &Int, bits: isize) -> Error {
    return internal_int_shr_signed(dest, src, bits);
}

/// Arithmetic shift right with sign extension.
pub fn int_shr_signed(dest: &mut Int, src: &Int, bits: isize) -> Error {
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(src);
    if err != Error::None {
        return err;
    }
    clear_non_finite(dest);
    return internal_int_shr_signed(dest, src, bits);
}

/// Arithmetic shift right with sign extension.
pub fn shr_signed(dest: &mut Int, src: &Int, bits: isize) -> Error {
    return int_shr_signed(dest, src, bits);
}

/// Return the base-`base` logarithm of an `Int`.
pub fn internal_int_log(a: &Int, base: DIGIT) -> (isize, Error) {
    if base < 2 || base > _DIGIT_MAX {
        return (-1, Error::Invalid_Argument);
    }
    if internal_int_is_negative(a) {
        return (-1, Error::Math_Domain_Error);
    }
    if internal_int_is_zero(a) {
        return (-1, Error::Math_Domain_Error);
    }
    if _digit_is_power_of_two(base) {
        let mut y = 0isize;
        let mut b = base;
        while (b & 1) == 0 {
            y += 1;
            b >>= 1;
        }
        let log = internal_count_bits(a) as isize;
        return ((log - 1) / y, Error::None);
    }
    if a.used == 1 {
        return internal_digit_log(a.digit[0], base);
    }
    return _private_int_log(a, base);
}

/// Return the base-`base` logarithm of an `Int`.
pub fn int_log(a: &Int, base: DIGIT) -> (isize, Error) {
    let err = error_if_non_finite(a);
    if err != Error::None {
        return (-1, err);
    }
    return internal_int_log(a, base);
}

/// Return the base-`base` logarithm of an `Int`.
pub fn log(a: &Int, base: DIGIT) -> (isize, Error) {
    return int_log(a, base);
}

/// Return the base-`base` logarithm of a digit.
pub fn internal_digit_log(a: DIGIT, base: DIGIT) -> (isize, Error) {
    if base < 2 {
        return (-1, Error::Invalid_Argument);
    }
    if a == 0 {
        return (-1, Error::Math_Domain_Error);
    }
    if a < base {
        return (0, Error::None);
    }
    if a == base {
        return (1, Error::None);
    }
    let n = a as u128;
    let mut bracket_low = 1u128;
    let mut bracket_high = base as u128;
    let mut high = 1isize;
    let mut low = 0isize;
    while bracket_high < n {
        low = high;
        bracket_low = bracket_high;
        high <<= 1;
        bracket_high *= bracket_high;
    }
    while high - low > 1 {
        let mid = (low + high) >> 1;
        let mut bracket_mid = bracket_low;
        let mut e = (mid - low) as u128;
        let mut b = base as u128;
        while e != 0 {
            if (e & 1) == 1 {
                bracket_mid *= b;
            }
            e >>= 1;
            b *= b;
        }
        if n < bracket_mid {
            high = mid;
            bracket_high = bracket_mid;
        }
        if n > bracket_mid {
            low = mid;
            bracket_low = bracket_mid;
        }
        if n == bracket_mid {
            return (mid, Error::None);
        }
    }
    if bracket_high == n {
        return (high, Error::None);
    }
    return (low, Error::None);
}

/// Return the base-`base` logarithm of a digit.
pub fn digit_log(a: DIGIT, base: DIGIT) -> (isize, Error) {
    return internal_digit_log(a, base);
}

/// Compute `dest = base^power`.
pub fn internal_int_pow(dest: &mut Int, base: &Int, power: isize) -> Error {
    let mut p = power;
    if internal_int_is_zero(base) {
        if p < 0 {
            let err = internal_int_clear(dest, false);
            if err != Error::None {
                return err;
            }
            return Error::Math_Domain_Error;
        }
        if p == 0 {
            return internal_one(dest);
        }
        return internal_int_clear(dest, false);
    }
    if p < 0 {
        if base.used == 1 && base.digit[0] == 1 {
            if internal_int_is_negative(base) && (p & 1) == 1 {
                return internal_minus_one(dest);
            }
            return internal_one(dest);
        }
        return internal_int_clear(dest, false);
    }
    if p == 0 {
        return internal_one(dest);
    }
    if p == 1 {
        return internal_int_copy(dest, base, false);
    }
    if p == 2 {
        return internal_sqr(dest, base);
    }
    let mut g = Int::new();
    let err = internal_int_copy(&mut g, base, false);
    if err != Error::None {
        return err;
    }
    let err = internal_one(dest);
    if err != Error::None {
        return err;
    }
    while p > 0 {
        if (p & 1) != 0 {
            let dcopy = dest.clone();
            let err = internal_int_mul(dest, &g, &dcopy);
            if err != Error::None {
                return err;
            }
        }
        if p > 1 {
            let gcopy = g.clone();
            let err = internal_sqr(&mut g, &gcopy);
            if err != Error::None {
                return err;
            }
        }
        p >>= 1;
    }
    return Error::None;
}

/// Compute `dest = base^power`.
pub fn internal_pow(dest: &mut Int, base: &Int, power: isize) -> Error {
    return internal_int_pow(dest, base, power);
}

/// Compute `dest = base^power`.
pub fn int_pow(dest: &mut Int, base: &Int, power: isize) -> Error {
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(base);
    if err != Error::None {
        return err;
    }
    clear_non_finite(dest);
    return internal_int_pow(dest, base, power);
}

/// Compute `dest = base^power`.
pub fn pow(dest: &mut Int, base: &Int, power: isize) -> Error {
    return int_pow(dest, base, power);
}

/// Compute `dest = base^power` for a platform integer base.
pub fn internal_int_pow_int(dest: &mut Int, base: isize, power: isize) -> Error {
    let mut t = Int::new();
    let err = internal_int_set_from_integer(&mut t, base, false);
    if err != Error::None {
        return err;
    }
    return internal_int_pow(dest, &t, power);
}

/// Compute `dest = base^power` for a platform integer base.
pub fn int_pow_int(dest: &mut Int, base: isize, power: isize) -> Error {
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    clear_non_finite(dest);
    return internal_int_pow_int(dest, base, power);
}

/// Compute the integer square root.
pub fn internal_int_sqrt(dest: &mut Int, src: &Int) -> Error {
    if internal_int_is_negative(src) {
        return Error::Invalid_Argument;
    }
    if internal_int_is_zero(src) {
        return internal_int_clear(dest, false);
    }
    let count = internal_count_bits(src);
    let a = count >> 1;
    let b = count & 1;
    let mut x = Int::new();
    let err = internal_int_power_of_two(&mut x, (a + b) as isize);
    if err != Error::None {
        return err;
    }
    loop {
        let mut t1 = Int::new();
        let err = internal_int_div(&mut t1, src, &x);
        if err != Error::None {
            return err;
        }
        let mut t2 = Int::new();
        let err = internal_int_add_signed(&mut t2, &t1, &x);
        if err != Error::None {
            return err;
        }
        let mut y = Int::new();
        let err = internal_int_shr(&mut y, &t2, 1);
        if err != Error::None {
            return err;
        }
        if internal_gte(&y, &x) {
            return internal_int_copy(dest, &x, false);
        }
        x = y;
    }
}

/// Compute the integer square root.
pub fn int_sqrt(dest: &mut Int, src: &Int) -> Error {
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(src);
    if err != Error::None {
        return err;
    }
    clear_non_finite(dest);
    return internal_int_sqrt(dest, src);
}

/// Compute the integer square root.
pub fn sqrt(dest: &mut Int, src: &Int) -> Error {
    return int_sqrt(dest, src);
}

/// Compute the integer nth root.
pub fn internal_int_root_n(dest: &mut Int, src: &Int, n: isize) -> Error {
    if n == 2 {
        return internal_int_sqrt(dest, src);
    }
    if n < 1 || (n as u128) > _DIGIT_MAX as u128 {
        return Error::Invalid_Argument;
    }
    if (n & 1) == 0 && internal_int_is_negative(src) {
        return Error::Invalid_Argument;
    }
    if n == 1 {
        return internal_int_copy(dest, src, false);
    }
    if internal_int_is_zero(src) {
        return internal_int_clear(dest, false);
    }
    let sign = src.sign;
    let bits = internal_count_bits(src);
    if bits <= n as usize {
        let err = internal_one(dest);
        if err != Error::None {
            return err;
        }
        dest.sign = sign;
        return Error::None;
    }
    let mut t1 = Int::new();
    let mut t2 = Int::new();
    let mut t3 = Int::new();
    let mut a = Int::new();
    a.sign = Sign::Zero_or_Positive;
    a.used = src.used;
    a.digit = src.digit.clone();
    let root_bits = (bits + n as usize - 1) / n as usize;
    let n_bits = _DIGIT_TYPE_BITS - (n as u64).leading_zeros();
    let mut top_bits = root_bits;
    if top_bits > (n_bits as usize) + 2 {
        top_bits = (n_bits as usize) + 2;
    }
    let mut i = root_bits as isize - 1;
    while i >= root_bits as isize - top_bits as isize {
        let err = internal_int_power_of_two(&mut t3, i);
        if err != Error::None {
            return err;
        }
        let t1copy = t1.clone();
        let err = internal_int_add_signed(&mut t1, &t1copy, &t3);
        if err != Error::None {
            return err;
        }
        let err = internal_int_pow(&mut t2, &t1, n);
        if err != Error::None {
            return err;
        }
        if internal_gt(&t2, &a) {
            let t1copy = t1.clone();
            let err = internal_int_sub_signed(&mut t1, &t1copy, &t3);
            if err != Error::None {
                return err;
            }
        }
        i -= 1;
    }
    if top_bits < root_bits {
        let err = internal_int_power_of_two(&mut t3, (root_bits - top_bits) as isize);
        if err != Error::None {
            return err;
        }
        let t1copy = t1.clone();
        let err = internal_int_add_signed(&mut t1, &t1copy, &t3);
        if err != Error::None {
            return err;
        }
        let mut iterations = 0usize;
        loop {
            let err = internal_int_pow(&mut t3, &t1, n - 1);
            if err != Error::None {
                return err;
            }
            let t3copy = t3.clone();
            let err = internal_int_div(&mut t3, &a, &t3copy);
            if err != Error::None {
                return err;
            }
            let err = internal_int_mul_digit(&mut t2, &t1, (n - 1) as DIGIT);
            if err != Error::None {
                return err;
            }
            let t2copy = t2.clone();
            let err = internal_int_add_signed(&mut t2, &t2copy, &t3);
            if err != Error::None {
                return err;
            }
            let t2copy2 = t2.clone();
            let res = internal_int_divmod_digit(Some(&mut t2), &t2copy2, n as DIGIT);
            if res.1 != Error::None {
                return res.1;
            }
            if internal_gte(&t2, &t1) {
                break;
            }
            t1 = t2.clone();
            iterations += 1;
            if iterations == MAX_ITERATIONS_ROOT_N {
                return Error::Max_Iterations_Reached;
            }
        }
    }
    let err = internal_int_copy(dest, &t1, false);
    if err != Error::None {
        return err;
    }
    dest.sign = sign;
    return Error::None;
}

/// Compute the integer nth root.
pub fn internal_root_n(dest: &mut Int, src: &Int, n: isize) -> Error {
    return internal_int_root_n(dest, src, n);
}

/// Compute the integer nth root.
pub fn int_root_n(dest: &mut Int, src: &Int, n: isize) -> Error {
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(src);
    if err != Error::None {
        return err;
    }
    clear_non_finite(dest);
    return internal_int_root_n(dest, src, n);
}

/// Compute the integer nth root.
pub fn root_n(dest: &mut Int, src: &Int, n: isize) -> Error {
    return int_root_n(dest, src, n);
}

/// Compute the greatest common divisor and optionally the least common multiple.
pub fn internal_int_gcd_lcm(
    res_gcd: Option<&mut Int>,
    res_lcm: Option<&mut Int>,
    a: &Int,
    b: &Int,
) -> Error {
    if res_gcd.is_none() && res_lcm.is_none() {
        return Error::None;
    }
    if a.used == 0 && b.used == 0 {
        if let Some(g) = res_gcd {
            let err = internal_int_clear(g, false);
            if err != Error::None {
                return err;
            }
        }
        if let Some(l) = res_lcm {
            let err = internal_int_clear(l, false);
            if err != Error::None {
                return err;
            }
        }
        return Error::None;
    }
    if a.used == 0 {
        if let Some(g) = res_gcd {
            let err = internal_int_abs(g, b);
            if err != Error::None {
                return err;
            }
        }
        if let Some(l) = res_lcm {
            let err = internal_int_clear(l, false);
            if err != Error::None {
                return err;
            }
        }
        return Error::None;
    }
    if b.used == 0 {
        if let Some(g) = res_gcd {
            let err = internal_int_abs(g, a);
            if err != Error::None {
                return err;
            }
        }
        if let Some(l) = res_lcm {
            let err = internal_int_clear(l, false);
            if err != Error::None {
                return err;
            }
        }
        return Error::None;
    }
    let ma = mag_from_int(a);
    let mb = mag_from_int(b);
    let gmag = mag_gcd(&ma, &mb);
    if res_lcm.is_none() {
        if let Some(g) = res_gcd {
            return assign_mag(g, &gmag, Sign::Zero_or_Positive, false);
        }
        return Error::None;
    }
    let mut smaller = &ma;
    let mut larger = &mb;
    if mag_cmp(&mb, &ma) < 0 {
        smaller = &mb;
        larger = &ma;
    }
    let (q, _) = mag_divmod(smaller, &gmag);
    let lmag = mag_mul(&q, larger);
    if let Some(l) = res_lcm {
        let err = assign_mag(l, &lmag, Sign::Zero_or_Positive, false);
        if err != Error::None {
            return err;
        }
    }
    if let Some(g) = res_gcd {
        let err = assign_mag(g, &gmag, Sign::Zero_or_Positive, false);
        if err != Error::None {
            return err;
        }
    }
    return Error::None;
}

/// Compute the greatest common divisor and optionally the least common multiple.
pub fn internal_gcd_lcm(
    res_gcd: Option<&mut Int>,
    res_lcm: Option<&mut Int>,
    a: &Int,
    b: &Int,
) -> Error {
    return internal_int_gcd_lcm(res_gcd, res_lcm, a, b);
}

/// Compute the greatest common divisor.
pub fn internal_int_gcd(res: &mut Int, a: &Int, b: &Int) -> Error {
    return internal_int_gcd_lcm(Some(res), None, a, b);
}

/// Compute the greatest common divisor.
pub fn internal_gcd(res: &mut Int, a: &Int, b: &Int) -> Error {
    return internal_int_gcd(res, a, b);
}

/// Compute the least common multiple.
pub fn internal_int_lcm(res: &mut Int, a: &Int, b: &Int) -> Error {
    return internal_int_gcd_lcm(None, Some(res), a, b);
}

/// Compute the least common multiple.
pub fn internal_lcm(res: &mut Int, a: &Int, b: &Int) -> Error {
    return internal_int_lcm(res, a, b);
}

/// Compute the greatest common divisor and optionally the least common multiple.
pub fn int_gcd_lcm(
    mut res_gcd: Option<&mut Int>,
    mut res_lcm: Option<&mut Int>,
    a: &Int,
    b: &Int,
) -> Error {
    if let Some(g) = res_gcd.as_ref() {
        let err = error_if_immutable(*g);
        if err != Error::None {
            return err;
        }
    }
    if let Some(l) = res_lcm.as_ref() {
        let err = error_if_immutable(*l);
        if err != Error::None {
            return err;
        }
    }
    let err = error_if_non_finite(a);
    if err != Error::None {
        return err;
    }
    let err = error_if_non_finite(b);
    if err != Error::None {
        return err;
    }
    if let Some(g) = res_gcd.as_mut() {
        clear_non_finite(*g);
    }
    if let Some(l) = res_lcm.as_mut() {
        clear_non_finite(*l);
    }
    return internal_int_gcd_lcm(res_gcd, res_lcm, a, b);
}

/// Compute the greatest common divisor and optionally the least common multiple.
pub fn gcd_lcm(res_gcd: Option<&mut Int>, res_lcm: Option<&mut Int>, a: &Int, b: &Int) -> Error {
    return int_gcd_lcm(res_gcd, res_lcm, a, b);
}

/// Compute the greatest common divisor.
pub fn int_gcd(res: &mut Int, a: &Int, b: &Int) -> Error {
    return int_gcd_lcm(Some(res), None, a, b);
}

/// Compute the greatest common divisor.
pub fn gcd(res: &mut Int, a: &Int, b: &Int) -> Error {
    return int_gcd(res, a, b);
}

/// Compute the least common multiple.
pub fn int_lcm(res: &mut Int, a: &Int, b: &Int) -> Error {
    return int_gcd_lcm(None, Some(res), a, b);
}

/// Compute the least common multiple.
pub fn lcm(res: &mut Int, a: &Int, b: &Int) -> Error {
    return int_lcm(res, a, b);
}

/// Compute the factorial of `n`.
pub fn internal_int_factorial(res: &mut Int, n: isize) -> Error {
    if n < 0 {
        return Error::Invalid_Argument;
    }
    let mut acc = Int::new();
    let err = internal_one(&mut acc);
    if err != Error::None {
        return err;
    }
    let mut i = 2isize;
    while i <= n {
        let copy = acc.clone();
        let err = internal_int_mul_digit(&mut acc, &copy, i as DIGIT);
        if err != Error::None {
            return err;
        }
        i += 1;
    }
    return internal_int_copy(res, &acc, false);
}

/// Compute the factorial of `n`.
pub fn int_factorial(res: &mut Int, n: isize) -> Error {
    if n < 0 || (n as usize) > FACTORIAL_MAX_N {
        return Error::Invalid_Argument;
    }
    let err = error_if_immutable(res);
    if err != Error::None {
        return err;
    }
    clear_non_finite(res);
    return internal_int_factorial(res, n);
}

/// Compute the factorial of `n`.
pub fn factorial(res: &mut Int, n: isize) -> Error {
    return int_factorial(res, n);
}

/// Compute the binomial coefficient `n choose k`.
pub fn int_choose_digit(res: &mut Int, n: isize, k: isize) -> Error {
    if n < 0 || (n as usize) > FACTORIAL_MAX_N {
        return Error::Invalid_Argument;
    }
    let err = error_if_immutable(res);
    if err != Error::None {
        return err;
    }
    clear_non_finite(res);
    if k < 0 || k > n {
        return internal_int_clear(res, false);
    }
    let mut n_fac = Int::new();
    let mut k_fac = Int::new();
    let mut n_minus_k_fac = Int::new();
    let err = internal_int_factorial(&mut n_minus_k_fac, n - k);
    if err != Error::None {
        return err;
    }
    let err = internal_int_factorial(&mut k_fac, k);
    if err != Error::None {
        return err;
    }
    let kcopy = k_fac.clone();
    let err = internal_int_mul(&mut k_fac, &kcopy, &n_minus_k_fac);
    if err != Error::None {
        return err;
    }
    let err = internal_int_factorial(&mut n_fac, n);
    if err != Error::None {
        return err;
    }
    return internal_int_div(res, &n_fac, &k_fac);
}

/// Compute the binomial coefficient `n choose k`.
pub fn choose(res: &mut Int, n: isize, k: isize) -> Error {
    return int_choose_digit(res, n, k);
}

/// Return whether an `Int` is a perfect square.
pub fn internal_int_is_square(a: &Int) -> (bool, Error) {
    if internal_int_is_negative(a) {
        return (false, Error::None);
    }
    if internal_int_is_zero(a) {
        return (true, Error::None);
    }
    let mut t = Int::new();
    let err = internal_int_sqrt(&mut t, a);
    if err != Error::None {
        return (false, err);
    }
    let tcopy = t.clone();
    let err = internal_int_mul(&mut t, &tcopy, &tcopy);
    if err != Error::None {
        return (false, err);
    }
    return (internal_int_equals_abs(&t, a), Error::None);
}

/// Return whether an `Int` is a perfect square.
pub fn int_is_square(a: &Int) -> (bool, Error) {
    let err = error_if_non_finite(a);
    if err != Error::None {
        return (false, err);
    }
    return internal_int_is_square(a);
}

/// Generate a random `Int` with the given bit count.
pub fn internal_int_random(dest: &mut Int, bits: isize) -> Error {
    if bits <= 0 {
        return Error::Invalid_Argument;
    }
    let mut b = bits as usize;
    let mut digits = b / (_DIGIT_BITS as usize);
    b %= _DIGIT_BITS as usize;
    if b > 0 {
        digits += 1;
    }
    let err = internal_int_grow(dest, digits as isize, false);
    if err != Error::None {
        return err;
    }
    let old_used = dest.used;
    let mut i = 0usize;
    while i < digits {
        dest.digit[i] = random_digit() & _MASK;
        i += 1;
    }
    if b > 0 {
        dest.digit[digits - 1] &= (1u64 << b) - 1;
    }
    dest.used = digits;
    dest.sign = Sign::Zero_or_Positive;
    dest.flags = Flags::EMPTY;
    internal_int_zero_unused(dest, old_used as isize);
    return internal_clamp(dest);
}

/// Generate a random `Int` with the given bit count.
pub fn int_random(dest: &mut Int, bits: isize) -> Error {
    let err = error_if_immutable(dest);
    if err != Error::None {
        return err;
    }
    clear_non_finite(dest);
    return internal_int_random(dest, bits);
}

/// Generate a random `Int` with the given bit count.
pub fn random(dest: &mut Int, bits: isize) -> Error {
    return int_random(dest, bits);
}

fn random_digit() -> DIGIT {
    // The big crate has no external dependencies, so a private splitmix64 stream seeded from the clock provides the random limbs.
    use std::sync::atomic::{AtomicU64, Ordering};
    static STATE: AtomicU64 = AtomicU64::new(0);
    let mut s = STATE.load(Ordering::Relaxed);
    if s == 0 {
        s = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
            Ok(d) => d.as_nanos() as u64,
            Err(_) => 0x9e3779b97f4a7c15,
        };
    }
    s = s.wrapping_add(0x9e3779b97f4a7c15);
    STATE.store(s, Ordering::Relaxed);
    let mut z = s;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    return z ^ (z >> 31);
}
