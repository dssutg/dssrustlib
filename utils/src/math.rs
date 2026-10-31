// Basic mathematics routines.
//
// Numeric helpers for the utils crate. Adaptations:
// - `mod_floor` is the floored modulo — the remainder keeps the divisor's
//   sign — and the helpers below use it wherever a floored remainder is
//   required.
// - The original's generic numeric polymorphism becomes Rust generics over
//   the `Num`/`Integer`/`SignedInteger`/`Float` traits below.
// - `int_sin_table` is a package-level mutable table in the original; here it
//   is a `Mutex`-guarded static so `init_int_sin_table` stays a public fn and
//   `int_sin`/`int_cos` read the initialized values in a thread-safe way.

use std::sync::Mutex;

use crate::vector::Vector3f;

// MinFloat64SafeInt is the minimum exactly representable integer in float64.
pub const MinFloat64SafeInt: i64 = -(1 << 53);

// MaxFloat64SafeInt is the maximum exactly representable integer in float64.
pub const MaxFloat64SafeInt: i64 = 1 << 53;

// MaxUintptr is the maximum value of uintptr.
pub const MaxUintptr: usize = usize::MAX; // ~uintptr(0)

// Numeric trait replacing the original's generic numeric polymorphism:
// it covers signed and unsigned integers as well as f32/f64, so the
// numeric type constraints map onto `T: Num`.
pub trait Num:
    Copy
    + PartialEq
    + PartialOrd
    + std::ops::Add<Output = Self>
    + std::ops::Sub<Output = Self>
    + std::ops::Mul<Output = Self>
    + std::ops::Div<Output = Self>
    + std::ops::Rem<Output = Self>
{
    const ZERO: Self;
    const ONE: Self;
    const TWO: Self;
    const MIN: Self;
    const MAX: Self;
    fn to_f32(self) -> f32;
    fn to_f64(self) -> f64;
    // %g-style float formatting on the value's own type (shortest digits with
    // a C-style e±xx exponent switch; see fmt_g_f32/fmt_g_f64 below).
    fn fmt_g_str(self) -> String;
}

// Integer trait for integer-only type constraints.
pub trait Integer: Num {
    const IS_UNSIGNED: bool;
    fn to_u64(self) -> u64;
    fn min_as_i64() -> i64;
    fn max_as_i64() -> i64;
    // Unchecked wrap casts, as in the original.
    fn from_i64(v: i64) -> Self;
    fn from_u64(v: u64) -> Self;
    fn wrapping_add(self, rhs: Self) -> Self;
    fn wrapping_sub(self, rhs: Self) -> Self;
    fn wrapping_mul(self, rhs: Self) -> Self;
}

// SignedInteger for signed-integer-only type constraints.
pub trait SignedInteger: Integer {
    fn wrapping_abs(self) -> Self;
}

// Float trait for float-only type constraints.
pub trait Float: Num {
    const TAU: Self;
    fn floor(self) -> Self;
    fn ceil(self) -> Self;
    fn sqrt(self) -> Self;
    fn abs(self) -> Self;
    fn hypot(self, other: Self) -> Self;
    // min/max with non-NaN semantics: comparisons with NaN are always false,
    // so NaN is never selected.
    fn fmin(self, other: Self) -> Self {
        if self < other {
            self
        } else {
            other
        }
    }
    fn fmax(self, other: Self) -> Self {
        if self > other {
            self
        } else {
            other
        }
    }
}

macro_rules! impl_integer {
    ($($t:ty),*) => {
        $(
            impl Num for $t {
                const ZERO: Self = 0;
                const ONE: Self = 1;
                const TWO: Self = 2;
                const MIN: Self = <$t>::MIN;
                const MAX: Self = <$t>::MAX;
                fn to_f32(self) -> f32 { self as f32 }
                fn to_f64(self) -> f64 { self as f64 }
                // The original %g verb is float-only (ints render a %!g error
                // artifact); the port prints plain decimal for integers.
                fn fmt_g_str(self) -> String { format!("{}", self) }
            }
            impl Integer for $t {
                const IS_UNSIGNED: bool = <$t>::MIN == 0;
                fn to_u64(self) -> u64 { self as u64 }
                fn min_as_i64() -> i64 { <$t>::MIN as i64 }
                fn max_as_i64() -> i64 { <$t>::MAX as i64 }
                fn from_i64(v: i64) -> Self { v as $t }
                fn from_u64(v: u64) -> Self { v as $t }
                fn wrapping_add(self, rhs: Self) -> Self { <$t>::wrapping_add(self, rhs) }
                fn wrapping_sub(self, rhs: Self) -> Self { <$t>::wrapping_sub(self, rhs) }
                fn wrapping_mul(self, rhs: Self) -> Self { <$t>::wrapping_mul(self, rhs) }
            }
        )*
    };
}

macro_rules! impl_signed {
    ($($t:ty),*) => {
        $(
            impl SignedInteger for $t {
                fn wrapping_abs(self) -> Self { <$t>::wrapping_abs(self) }
            }
        )*
    };
}

impl_integer!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);

impl_signed!(i8, i16, i32, i64, isize);

impl Num for f32 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
    const TWO: Self = 2.0;
    const MIN: Self = f32::MIN;
    const MAX: Self = f32::MAX;
    fn to_f32(self) -> f32 {
        self
    }
    fn to_f64(self) -> f64 {
        self as f64
    }
    fn fmt_g_str(self) -> String {
        fmt_g_f32(self)
    }
}

impl Num for f64 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
    const TWO: Self = 2.0;
    const MIN: Self = f64::MIN;
    const MAX: Self = f64::MAX;
    fn to_f32(self) -> f32 {
        self as f32
    }
    fn to_f64(self) -> f64 {
        self
    }
    fn fmt_g_str(self) -> String {
        fmt_g_f64(self)
    }
}

// fmt_g_f64/fmt_g_f32 implement %g shortest-digit formatting in the
// C/printf style: shortest digits, switched to C-style scientific form
// (e.g. "1e+06", "1e-07") when the decimal exponent (of the value's own
// type) is < -4 or >= 6, otherwise plain decimal. Rust's `{:e}` gives the
// shortest mantissa digits, and `{}` gives the shortest fixed form, both per
// type.
pub fn fmt_g_f64(v: f64) -> String {
    if v.is_nan() {
        return "NaN".to_string();
    }
    if v.is_infinite() {
        return if v < 0.0 { "-Inf" } else { "+Inf" }.to_string();
    }
    if v == 0.0 {
        return if v.is_sign_negative() { "-0" } else { "0" }.to_string();
    }

    // Shortest scientific form, e.g. "1.234567e8" / "1e-5" / "2.5e6".
    let es = format!("{:e}", v);
    let epos = es.rfind('e').unwrap();
    let exp: i32 = es[epos + 1..].parse().unwrap();

    if exp < -4 || exp >= 6 {
        // Mantissa digits + C-style two-digit signed exponent: e+06, e-07.
        let mag = exp.unsigned_abs();
        let sign = if exp < 0 { '-' } else { '+' };
        format!("{}e{}{:02}", &es[..epos], sign, mag)
    } else {
        // Plain decimal shortest form already matches (trailing zeros are
        // never printed by Rust's shortest float formatting).
        format!("{}", v)
    }
}

pub fn fmt_g_f32(v: f32) -> String {
    if v.is_nan() {
        return "NaN".to_string();
    }
    if v.is_infinite() {
        return if v < 0.0 { "-Inf" } else { "+Inf" }.to_string();
    }
    if v == 0.0 {
        return if v.is_sign_negative() { "-0" } else { "0" }.to_string();
    }

    // Shortest scientific form, e.g. "1.234567e6" / "1e-5" / "2.5e6".
    let es = format!("{:e}", v);
    let epos = es.rfind('e').unwrap();
    let exp: i32 = es[epos + 1..].parse().unwrap();

    if exp < -4 || exp >= 6 {
        // Mantissa digits + C-style two-digit signed exponent: e+06, e-07.
        let mag = exp.unsigned_abs();
        let sign = if exp < 0 { '-' } else { '+' };
        format!("{}e{}{:02}", &es[..epos], sign, mag)
    } else {
        // Plain decimal shortest form already matches.
        format!("{}", v)
    }
}

impl Float for f32 {
    const TAU: Self = std::f32::consts::TAU;
    fn floor(self) -> Self {
        self.floor()
    }
    fn ceil(self) -> Self {
        self.ceil()
    }
    fn sqrt(self) -> Self {
        self.sqrt()
    }
    fn abs(self) -> Self {
        self.abs()
    }
    fn hypot(self, other: Self) -> Self {
        self.hypot(other)
    }
}

impl Float for f64 {
    const TAU: Self = std::f64::consts::TAU;
    fn floor(self) -> Self {
        self.floor()
    }
    fn ceil(self) -> Self {
        self.ceil()
    }
    fn sqrt(self) -> Self {
        self.sqrt()
    }
    fn abs(self) -> Self {
        self.abs()
    }
    fn hypot(self, other: Self) -> Self {
        self.hypot(other)
    }
}

// mod_floor is the floored modulo — the remainder keeps the divisor's sign.
// For a positive divisor the result is always in [0, n).
pub fn mod_floor<T: Integer>(x: T, n: T) -> T {
    let r = x % n;
    if r != T::ZERO && (r < T::ZERO) != (n < T::ZERO) {
        r + n
    } else {
        r
    }
}

// wrap_with_offset returns (i + offset) wrapped into [0, n). n must be > 0.
pub fn wrap_with_offset<T: SignedInteger>(i: T, offset: T, n: T) -> T {
    if n <= T::ZERO {
        panic!("WrapWithOffset: n must be > 0")
    }
    mod_floor(i.wrapping_add(offset % n), n)
}

// wrap_index returns a true modulus result in [0, b) even if a is negative.
// This effectively wraps array index.
// If length is zero, zero is returned.
pub fn wrap_index<T: SignedInteger>(index: T, length: T) -> T {
    if length == T::ZERO {
        T::ZERO
    } else {
        mod_floor(index, length)
    }
}

// is_whole_float64 reports whether x is an integer value.
// It returns false for NaN and infinities.
pub fn is_whole_float64(x: f64) -> bool {
    // Floor-based fract: fract(x) = x - floor(x).
    !x.is_nan() && !x.is_infinite() && (x - x.floor()) == 0.0
}

// can_safely_convert_float64_to_int reports whether a floating point number can
// be safely converted to an integer without being truncated.
pub fn can_safely_convert_float64_to_int(x: f64, min_x: f64, max_x: f64) -> bool {
    is_whole_float64(x) && x >= min_x && x <= max_x
}

// gcd is the greatest common divisor, matching the original's `gcd` for
// signed integers (Euclid with remainders, result made non-negative by abs).
pub fn gcd<T: SignedInteger>(mut x: T, mut y: T) -> T {
    while y != T::ZERO {
        x = x % y;
        let tmp = x;
        x = y;
        y = tmp;
    }
    x.wrapping_abs()
}

// reduce_frac returns the reduced fraction a/b by dividing
// by the greatest common divisor.
pub fn reduce_frac<T: SignedInteger>(a: T, b: T) -> (T, T) {
    let k = gcd(a, b);
    (a / k, b / k)
}

// min_num_value returns the minimum possible value of the type T.
pub fn min_num_value<T: Num>(v: T) -> T {
    let _ = v;
    // The original branches here: unsigned T -> 0, float T -> -max(T),
    // otherwise min(T); all three coincide with T::MIN.
    T::MIN
}

// max_num_value returns the maximum possible value of the type T.
pub fn max_num_value<T: Num>(v: T) -> T {
    let _ = v;
    // The original branches here: float T -> max(T), unsigned T -> ~T(0),
    // otherwise max(T); all three coincide with T::MAX.
    T::MAX
}

// can_safely_decrement reports whether v can be decremented by one
// without overflowing.
pub fn can_safely_decrement<T: Integer>(v: T) -> bool {
    // Unsigned: v != 0; signed: v != min(T). Both are v != T::MIN.
    v != T::MIN
}

// can_safely_increment reports whether v can be incremented by one
// without overflowing.
pub fn can_safely_increment<T: Integer>(v: T) -> bool {
    // Unsigned: v != ~T(0); signed: v != max(T). Both are v != T::MAX.
    v != T::MAX
}

// safely_decrement decrements v by one, unless v is already at the minimum,
// in which case v is returned unchanged.
pub fn safely_decrement<T: Integer>(v: T) -> T {
    if v != T::MIN {
        return v - T::ONE;
    }
    v
}

// safely_increment increments v by one, unless v is already at the maximum,
// in which case v is returned unchanged.
pub fn safely_increment<T: Integer>(v: T) -> T {
    if v != T::MAX {
        return v + T::ONE;
    }
    v
}

// Pow10TabUint64[i] = 10^i for u64.
pub const Pow10TabUint64: [u64; 20] = [
    1,
    10,
    100,
    1_000,
    10_000,
    100_000,
    1_000_000,
    10_000_000,
    100_000_000,
    1_000_000_000,
    10_000_000_000,
    100_000_000_000,
    1_000_000_000_000,
    10_000_000_000_000,
    100_000_000_000_000,
    1_000_000_000_000_000,
    10_000_000_000_000_000,
    100_000_000_000_000_000,
    1_000_000_000_000_000_000,
    10_000_000_000_000_000_000,
];

// pow10_uint64 returns the power of ten as u64.
// If the power is negative, 0 is returned.
// If the power results in the integer that cannot be represented by u64,
// max(u64) is returned.
pub fn pow10_uint64(pow: i64) -> u64 {
    if pow < 0 {
        return 0;
    }
    if pow as usize >= Pow10TabUint64.len() {
        u64::MAX
    } else {
        Pow10TabUint64[pow as usize]
    }
}

// bit64_len_to_near_pow10_tab[the bit length of i] = max(1, decimalDigitCount(i) - 1) for u64.
pub const bit64_len_to_near_pow10_tab: [u8; 64 + 1] = [
    1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 5, 5, 5, 6, 6, 6, 6, 7, 7, 7, 8, 8, 8, 9, 9,
    9, 9, 10, 10, 10, 11, 11, 11, 12, 12, 12, 12, 13, 13, 13, 14, 14, 14, 15, 15, 15, 15, 16, 16,
    16, 17, 17, 17, 18, 18, 18, 18, 19,
];

// digit_count_uint64 returns the number of decimal digits in the provided
// number. The digit count for zero is one. The computation time is constant.
pub fn digit_count_uint64(x: u64) -> i64 {
    // Get the nearest exponent of ten based on the bit length of the number.
    // The bit length is u64::BITS - x.leading_zeros().
    let bits = (u64::BITS - x.leading_zeros()) as usize;
    let pow = bit64_len_to_near_pow10_tab[bits] as usize;

    // If the number is less than the power of ten,
    // return the nearest exponent. Otherwise,
    // this number is one digit greater than the
    // nearest exponent.
    //
    // If it were greater by more digits than one, it would snap
    // to the greater power of ten in the table, so such
    // a case is actually impossible. Each snap
    // grows by 2 whereas the exponent grows by 10,
    // i.e., much more frequent, so we won't miss the
    // numbers within the snaps.
    // Also, the exponent cannot be outside tables,
    // because they cover the whole possible range.
    //
    // In other words, this is basically this kind of
    // if-else chain:
    // - if x < 10^1: return 1
    // - if x < 10^2: return 2
    // - if x < 10^3: return 3
    // - etc.
    // but it is for any representable exponent and is table-driven.
    //
    // Let's illustrate this for small numbers:
    // - Let x=9 => bits=4 => pow=1, 9<10^1 => 1
    // - Let x=12 => bits=4 => pow=1, 12>=10^1 => 1 + 1 => 2
    // - Let x=63 => bits=6 => pow=1, 63>=10^1 => 1 + 1 => 2
    // - Let x=99 => bits=7 => pow=2, 99<10^2 => 2
    // - Let x=100 => bits=7 => pow=2, 100>=10^2 => 2 + 1 => 3
    if x < Pow10TabUint64[pow] {
        pow as i64
    } else {
        pow as i64 + 1
    }
}

// abs_to_uint8 returns the absolute value of the signed value
// in the unsigned type of the same bit width. Two's complement
// is considered so no overflow on the minimum possible values.
pub fn abs_to_uint8(x: i8) -> u8 {
    if x < 0 {
        // Special case for the minimum possible value.
        return if x == i8::MIN {
            (i8::MAX as u8) + 1
        } else {
            (-x) as u8
        };
    }
    x as u8
}

// abs_to_uint16 returns the absolute value of the signed value
// in the unsigned type of the same bit width. Two's complement
// is considered so no overflow on the minimum possible values.
pub fn abs_to_uint16(x: i16) -> u16 {
    if x < 0 {
        // Special case for the minimum possible value.
        return if x == i16::MIN {
            (i16::MAX as u16) + 1
        } else {
            (-x) as u16
        };
    }
    x as u16
}

// abs_to_uint32 returns the absolute value of the signed value
// in the unsigned type of the same bit width. Two's complement
// is considered so no overflow on the minimum possible values.
pub fn abs_to_uint32(x: i32) -> u32 {
    if x < 0 {
        // Special case for the minimum possible value.
        return if x == i32::MIN {
            (i32::MAX as u32) + 1
        } else {
            (-x) as u32
        };
    }
    x as u32
}

// abs_to_uint64 returns the absolute value of the signed value
// in the unsigned type of the same bit width. Two's complement
// is considered so no overflow on the minimum possible values.
pub fn abs_to_uint64(x: i64) -> u64 {
    if x < 0 {
        // Special case for the minimum possible value.
        return if x == i64::MIN {
            (i64::MAX as u64) + 1
        } else {
            (-x) as u64
        };
    }
    x as u64
}

// clamp_to_narrow converts x of i64 to the narrower integer type T,
// clamping to the representable range of T. The result value is of T type
// so no type cast is needed that could fire overflow detectors.
pub fn clamp_to_narrow<T: Integer>(x: i64) -> T {
    // Mirror of the original's clamp(value, min, max): min first, then max.
    let clamped = if T::IS_UNSIGNED {
        // The original: T(clamp(x, 0, i64(max(T)))). For u64, i64(max(u64))
        // wraps to -1 exactly like Rust's `as` cast, so the literal port
        // reproduces the same behavior.
        if x < 0 {
            0
        } else if x > T::max_as_i64() {
            T::max_as_i64()
        } else {
            x
        }
    } else {
        // The original: T(clamp(x, i64(min(T)), i64(max(T)))).
        if x < T::min_as_i64() {
            T::min_as_i64()
        } else if x > T::max_as_i64() {
            T::max_as_i64()
        } else {
            x
        }
    };
    T::from_i64(clamped)
}

// bit_size_of returns the bit size of the given value.
pub fn bit_size_of<T>(x: T) -> i64 {
    let _ = x;
    let bits_per_byte: i64 = 8;
    (std::mem::size_of::<T>() as i64) * bits_per_byte
}

// nearly_equal reports whether a nearly equals b.
// The distance between a and b is less or equals to epsilon eps.
// If eps is zero, then the result is the same as a == b.
// This function is designed to be used with math.F32_EPSILON and
// math.F64_EPSILON but it is not necessary.
pub fn nearly_equal<T: Num>(a: T, b: T, eps: T) -> bool {
    if a > b {
        return a - b <= eps;
    }
    b - a <= eps
}

// IntSinAngles is the total angles represented by int_sin and int_cos
// procedures.
pub const IntSinAngles: usize = 2048;

// int_sin_table is a sine table with IntSinAngles angles for higher precision.
// The table is all integers so the range is multiplied by 16383 instead of
// -1 to 1 range. The range of the table is -16383 to 16383.
// The size must be a power of two for the bitwise-AND and division by two.
// Port adaptation: the original keeps this as a package-level fixed-size i16
// table; here it lives behind a Mutex so it stays a plain static and is
// still safe to initialize lazily and read from any thread.
pub static int_sin_table: Mutex<[i16; IntSinAngles]> = Mutex::new([0; IntSinAngles]);

// init_int_sin_table initializes the look-up table for sine.
pub fn init_int_sin_table() {
    let mut table = int_sin_table.lock().unwrap();
    for i in 0..table.len() {
        table[i] = (((i as f64) * std::f64::consts::PI / ((table.len() as f64) / 2.0)).sin()
            * 16383.0) as i16;
    }
}

// int_sin returns an integer sine within [-16383..16383] range.
// The angle is within [0..IntSinAngles) range.
// Degrees can be converted this way: deg * IntSinAngles / 360.
// Both positive and negative angles are wrapped automatically.
// This function is intended for high performance integer-only computations
// involving trigonometric functions. It must be called only after
// init_int_sin_table is called, otherwise the returned value is always zero.
pub fn int_sin(angle: i64) -> i16 {
    let table = int_sin_table.lock().unwrap();
    // NOTE: we must use bitwise AND here instead of modulo,
    // not only because of performance, but also because
    // AND correctly wraps negative indices unlike modulo.
    // For example, -1 % 16, gives -1, whereas we expect 15;
    // -1 & 0xF gives 15, which is what we want.
    table[(angle & ((IntSinAngles - 1) as i64)) as usize]
}

// int_cos is similar to int_sin but returns cosine instead of sine.
pub fn int_cos(angle: i64) -> i16 {
    let table = int_sin_table.lock().unwrap();
    // The offset of cosine. We know that cos(a) = sin(a + 360/4 deg).
    // Saving the TAU/4 offset proportion, it becomes:
    // cos(a) = sin(a + len(sintab)/4)
    let cos_off = (IntSinAngles / 4) as i64;

    // NOTE: we must use bitwise AND here instead of modulo,
    // not only because of performance, but also because
    // AND correctly wraps negative indices unlike modulo.
    // For example, -1 % 16, gives -1, whereas we expect 15;
    // -1 & 0xF gives 15, which is what we want.
    table[((angle + cos_off) & (IntSinAngles as i64 - 1)) as usize]
}

// Default_Equality_Tolerance is the default tolerance used by the equality
// checks of the vector types.
pub const Default_Equality_Tolerance: f32 = 1e-10;

// normalize_radians wraps the angle into the range [0, TAU).
pub fn normalize_radians<T: Float>(radians: T) -> T {
    radians - T::TAU * (radians / T::TAU).floor()
}

// get_min_distance_between_radians returns the smallest angular distance
// between the two angles in radians. The result is always in [0, TAU/2].
pub fn get_min_distance_between_radians<T: Float>(angle1: T, angle2: T) -> T {
    let a = normalize_radians(angle1);
    let b = normalize_radians(angle2);

    let difference = (a - b).abs();

    difference.fmin(T::TAU - difference)
}

// binomial computes the binomial coefficient n choose k. If k is outside the
// range [0, n], zero is returned.
pub fn binomial<T: Integer>(n: T, k: T) -> T {
    if k < T::ZERO || k > n {
        return T::ZERO;
    }
    if k == T::ZERO || k == n {
        return T::ONE;
    }

    let mut coefficient: T = T::ONE;

    let mut i: T = T::ONE;
    while i <= k {
        // Integer division in loop order: (n - i + 1) is multiplied with the
        // running coefficient first, then divided by i. Multiplication wraps
        // like the original's unchecked arithmetic.
        coefficient = coefficient.wrapping_mul(n - i + T::ONE) / i;
        i = i + T::ONE;
    }

    coefficient
}

// calculate_square_size_fitting_container calculates the optimal side length
// of squares that can be fit into the container rectangle. It returns the
// largest integer side size so that squares_to_fit squares fit in the
// container of the provided width and height.
pub fn calculate_square_size_fitting_container<T: Float>(
    container_width: T,
    container_height: T,
    squares_to_fit: T,
) -> T {
    let w = container_width;
    let h = container_height;
    let n = squares_to_fit.fmax(T::ONE);

    let container_area = w * h;
    let max_cell_area = container_area / n;
    let max_cell_size = max_cell_area.sqrt();

    let cols = (w / max_cell_size).ceil();
    let rows = (h / max_cell_size).ceil();

    let actual_cell_size_x_case = w / cols;
    let actual_cell_size_y_case = h / rows;

    let fitting_rows = h / actual_cell_size_x_case;
    let fitting_cols = w / actual_cell_size_y_case;

    let x_case_area = fitting_rows.floor() * cols;
    let y_case_area = fitting_cols.floor() * rows;

    let x_case_area_fits = x_case_area >= n;
    let y_case_area_fits = y_case_area >= n;

    let final_x_case_cell_size = if x_case_area_fits {
        actual_cell_size_x_case
    } else {
        h / fitting_rows.ceil()
    };
    let final_y_case_cell_size = if y_case_area_fits {
        actual_cell_size_y_case
    } else {
        w / fitting_cols.ceil()
    };

    let cell_size_covering_max_area = final_x_case_cell_size.fmax(final_y_case_cell_size);

    cell_size_covering_max_area.floor()
}

// round_to_power_of_two rounds n up to the next power of two.
// If n is not positive, zero is returned. If n is already a power of two,
// n itself is returned. Uses the bit length (CLZ-based) for O(1) performance.
pub fn round_to_power_of_two<T: Integer>(n: T) -> T {
    if T::IS_UNSIGNED {
        if n <= T::ONE {
            return n;
        }
    } else if n <= T::ZERO {
        return T::ZERO;
    }
    // n-1 ensures that exact powers of two (e.g. 8->7) don't round up.
    // The bit width of n-1 gives the shift count, so 1<<result gives the
    // smallest power of two >= n.
    // The computation is done in u64, i.e. cast first and subtract there.
    let x = n.to_u64() - 1;
    let bits = u64::BITS - x.leading_zeros();
    // The original's 1 << bits on an out-of-range count is unchecked; the
    // checked shift yields 0 there, matching the wrapped-away result of the
    // cast.
    T::from_u64(1u64.checked_shl(bits).unwrap_or(0))
}

// is_point_within_ndc reports whether the point is
// within the normalized device coordinates (NDC)
// range [-1,1] for every axis.
pub fn is_point_within_ndc(point: Vector3f) -> bool {
    point.x.abs() <= 1.0 && point.y.abs() <= 1.0 && point.z.abs() <= 1.0
}

// multiply_matrices multiplies the two-dimensional matrices a (rows_a x cols_a)
// and b (rows_b x cols_b) and returns the resulting rows_a x cols_b matrix.
// The number of columns in a must equal the number of rows in b. If either
// matrix is empty or the dimensions do not agree, ok is false and nil is
// returned.
// The returned matrix and each row inside are owned by the caller.
// Port adaptation: the original returns a result slice the caller must
// delete; the Rust Vec owns its memory and is simply dropped.
pub fn multiply_matrices<T: Num>(a: &[&[T]], b: &[&[T]]) -> Option<Vec<Vec<T>>> {
    let rows_a = a.len();
    if rows_a == 0 {
        return None;
    }

    let cols_a = a[0].len();
    let rows_b = b.len();
    if rows_b == 0 || cols_a != rows_b {
        return None;
    }

    let cols_b = b[0].len();

    let mut result: Vec<Vec<T>> = Vec::with_capacity(rows_a);
    for i in 0..rows_a {
        let mut row: Vec<T> = Vec::with_capacity(cols_b);
        for j in 0..cols_b {
            let mut sum: T = T::ZERO;
            for k in 0..cols_a {
                sum = sum + a[i][k] * b[k][j];
            }
            row.push(sum);
        }
        result.push(row);
    }
    Some(result)
}
