// Basic mathematics routines.
package utils

import "base:intrinsics"
import "core:math"
import "core:math/bits"

Float32Epsilon :: 1.1920929e-07         // pre-computed math.nextafter32(1, 2) - 1
Float64Epsilon :: 2.220446049250313e-16 // pre-computed math.nextafter(1, 2) - 1

// MinFloat64SafeInt is the minimum exactly representable integer in float64.
MinFloat64SafeInt :: -(1 << 53)

// MaxFloat64SafeInt is the maximum exactly representable integer in float64.
MaxFloat64SafeInt :: 1 << 53

MaxUintptr :: ~uintptr(0)

// sign returns +1 if x > 0, -1 if x < 0, or 0 if x == 0.
sign :: proc(x: $T) -> T where intrinsics.type_is_ordered_numeric(T) {
	if x > 0 {
		return 1
	} else if x < 0 {
		return -1
	}
	return 0
}

// max_num returns the larger of a and b.
max_num :: proc(a, b: $T) -> T where intrinsics.type_is_numeric(T) {
	if a > b {
		return a
	}
	return b
}

// min_num returns the smaller of a and b.
min_num :: proc(a, b: $T) -> T where intrinsics.type_is_numeric(T) {
	if a < b {
		return a
	}
	return b
}

// clamp restricts value to the inclusive range [min_value, max_value].
// If min_value > max_value, their order is swapped.
clamp :: proc(value, min_value, max_value: $T) -> T where intrinsics.type_is_numeric(T) {
	if min_value > max_value {
		min_value, max_value = max_value, min_value
	}
	if value < min_value {
		return min_value
	} else if value > max_value {
		return max_value
	}
	return value
}

// lerp performs linear interpolation between start and end by t in [0, 1].
lerp :: proc(start, end, t: $T) -> T where intrinsics.type_is_float(T) {
	return start + (end - start) * t
}

// unlerp computes the normalized position of value in [min_value, max_value].
// If max_value == min_value, it returns NaN.
unlerp :: proc(min_value, max_value, value: $T) -> T where intrinsics.type_is_float(T) {
	if max_value == min_value {
		return T(math.nan_f64())
	}
	return (value - min_value) / (max_value - min_value)
}

// lerp_range maps value from the range [min0, max0] into the range [min1, max1].
lerp_range :: proc(min0, max0, min1, max1, value: $T) -> T where intrinsics.type_is_float(T) {
	t := unlerp(min0, max0, value)
	return lerp(min1, max1, t)
}

// modulo returns a true modulus result in [0, b). b must be > 0.
modulo :: proc(a, b: $T) -> T where intrinsics.type_is_integer(T) && !intrinsics.type_is_unsigned(T) {
	if b <= 0 {
		panic("Modulo: b must be > 0")
	}
	// This is basically ((a % b) + b) % b
	// but more readable and avoiding overflow.
	r := a % b
	if r < 0 {
		r += b
	}
	return r
}

// wrap_with_offset returns (i + offset) wrapped into [0, n). n must be > 0.
wrap_with_offset :: proc(i, offset, n: $T) -> T where intrinsics.type_is_integer(T) && !intrinsics.type_is_unsigned(T) {
	if n <= 0 {
		panic("WrapWithOffset: n must be > 0")
	}
	return modulo(i + offset % n, n)
}

// wrap_index returns a true modulus result in [0, b) even if a is negative.
// This effectively wraps array index.
// If length is zero, zero is returned.
wrap_index :: proc(index, length: $T) -> T where intrinsics.type_is_integer(T) && !intrinsics.type_is_unsigned(T) {
	if length == 0 {
		return 0
	}
	return modulo(index, length)
}

// step returns 1 if x >= threshold, otherwise 0.
step :: proc(x, threshold: $T) -> T where intrinsics.type_is_numeric(T) {
	if x >= threshold {
		return 1
	}
	return 0
}

// deg2rad converts degrees to radians.
deg2rad :: proc(degrees: $T) -> T where intrinsics.type_is_float(T) {
	return degrees * (math.PI / 180)
}

// rad2deg converts radians to degrees.
rad2deg :: proc(radians: $T) -> T where intrinsics.type_is_float(T) {
	return radians * (180 / math.PI)
}

// fract returns the fractional part of x. Sign is preserved.
fract :: proc(x: f64) -> f64 {
	_, f := math.modf(x)
	return f
}

// is_whole_float64 reports whether x is an integer value.
// It returns false for NaN and infinities.
is_whole_float64 :: proc(x: f64) -> bool {
	return !math.is_nan(x) && !math.is_inf(x, 0) && fract(x) == 0
}

// can_safely_convert_float64_to_int reports whether a floating point number can
// be safely converted to an integer without being truncated.
can_safely_convert_float64_to_int :: proc(x, min_x, max_x: f64) -> bool {
	return is_whole_float64(x) && x >= min_x && x <= max_x
}

// gcd computes the greatest common divisor of a and b using the Euclidean
// algorithm. The result is always non-negative.
gcd :: proc(a, b: $T) -> T where intrinsics.type_is_integer(T) && !intrinsics.type_is_unsigned(T) {
	if b == 0 {
		return a
	}

	x, y := a, b
	for y != 0 {
		x, y = y, x % y
	}

	return abs(x)
}

// reduce_frac returns the reduced fraction a/b by dividing
// by the greatest common divisor.
reduce_frac :: proc(a, b: $T) -> (T, T) where intrinsics.type_is_integer(T) && !intrinsics.type_is_unsigned(T) {
	k := gcd(a, b)
	return a / k, b / k
}

// det3x3 returns the determinant of the provided 3x3 matrix.
det3x3 :: proc(a: [3][3]$T) -> T where intrinsics.type_is_float(T) {
	return a[0][0] * a[1][1] * a[2][2] +
		a[0][1] * a[1][2] * a[2][0] +
		a[0][2] * a[1][0] * a[2][1] -
		a[2][0] * a[1][1] * a[0][2] -
		a[2][1] * a[1][2] * a[0][0] -
		a[2][2] * a[1][0] * a[0][1]
}

// min_num_value returns the minimum possible value of the type T.
min_num_value :: proc(v: $T) -> T where intrinsics.type_is_numeric(T) {
	when intrinsics.type_is_unsigned(T) {
		return 0
	} else when intrinsics.type_is_float(T) {
		return -max(T)
	} else {
		return min(T)
	}
}

// max_num_value returns the maximum possible value of the type T.
max_num_value :: proc(v: $T) -> T where intrinsics.type_is_numeric(T) {
	when intrinsics.type_is_float(T) {
		return max(T)
	} else when intrinsics.type_is_unsigned(T) {
		return ~T(0)
	} else {
		return max(T)
	}
}

// can_safely_decrement reports whether v can be decremented by one
// without overflowing.
can_safely_decrement :: proc(v: $T) -> bool where intrinsics.type_is_integer(T) {
	when intrinsics.type_is_unsigned(T) {
		return v != 0
	} else {
		return v != min(T)
	}
}

// can_safely_increment reports whether v can be incremented by one
// without overflowing.
can_safely_increment :: proc(v: $T) -> bool where intrinsics.type_is_integer(T) {
	when intrinsics.type_is_unsigned(T) {
		return v != ~T(0)
	} else {
		return v != max(T)
	}
}

// safely_decrement decrements v by one, unless v is already at the minimum,
// in which case v is returned unchanged.
safely_decrement :: proc(v: $T) -> T where intrinsics.type_is_integer(T) {
	when intrinsics.type_is_unsigned(T) {
		if v != 0 {
			return v - 1
		}
	} else {
		if v != min(T) {
			return v - 1
		}
	}
	return v
}

// safely_increment increments v by one, unless v is already at the maximum,
// in which case v is returned unchanged.
safely_increment :: proc(v: $T) -> T where intrinsics.type_is_integer(T) {
	when intrinsics.type_is_unsigned(T) {
		if v != ~T(0) {
			return v + 1
		}
	} else {
		if v != max(T) {
			return v + 1
		}
	}
	return v
}

// compare_bool returns 1 if a > b; -1 if a < b; 0 if a = b.
// The function compiles to branchless code and is inline-friendly.
compare_bool :: proc(a, b: bool) -> int {
	ai := 0
	if a {
		ai = 1
	}
	bi := 0
	if b {
		bi = 1
	}
	return ai - bi
}

// Pow10TabUint64[i] = 10^i for u64.
Pow10TabUint64 := [20]u64{
	1, 10, 100, 1_000, 10_000, 100_000, 1_000_000, 10_000_000, 100_000_000, 1_000_000_000,
	10_000_000_000, 100_000_000_000, 1_000_000_000_000, 10_000_000_000_000, 100_000_000_000_000,
	1_000_000_000_000_000, 10_000_000_000_000_000, 100_000_000_000_000_000,
	1_000_000_000_000_000_000, 10_000_000_000_000_000_000,
}

// pow10_uint64 returns the power of ten as u64.
// If the power is negative, 0 is returned.
// If the power results in the integer that cannot be represented by u64,
// max(u64) is returned.
pow10_uint64 :: proc(pow: int) -> u64 {
	if pow < 0 {
		return 0
	}
	if pow >= len(Pow10TabUint64) {
		return max(u64)
	}
	return Pow10TabUint64[pow]
}

// bit64_len_to_near_pow10_tab[bits.len_64(i)] = max(1, decimalDigitCount(i) - 1) for u64.
bit64_len_to_near_pow10_tab := [64 + 1]u8{
	1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 5, 5,
	5, 6, 6, 6, 6, 7, 7, 7, 8, 8, 8, 9, 9, 9, 9, 10, 10, 10,
	11, 11, 11, 12, 12, 12, 12, 13, 13, 13, 14, 14, 14, 15,
	15, 15, 15, 16, 16, 16, 17, 17, 17, 18, 18, 18, 18, 19,
}

// digit_count_uint64 returns the number of decimal digits in the provided
// number. The digit count for zero is one. The computation time is constant.
digit_count_uint64 :: proc(x: u64) -> int {
	// Get the nearest exponent of ten based on the bit length of the number.
	bits := bits.len_u64(x)
	pow := int(bit64_len_to_near_pow10_tab[bits])

	// If the number is less than the power of ten, return the nearest exponent.
	// Otherwise, this number is one digit greater than the nearest exponent.
	if x < Pow10TabUint64[pow] {
		return pow
	}
	return pow + 1
}

// abs_to_uint8 returns the absolute value of the signed value
// in the unsigned type of the same bit width. Two's complement
// is considered so no overflow on the minimum possible values.
abs_to_uint8 :: proc(x: i8) -> u8 {
	if x < 0 {
		// Special case for the minimum possible value.
		if x == min(i8) {
			return u8(max(i8)) + 1
		}
		return u8(-x)
	}
	return u8(x)
}

// abs_to_uint16 returns the absolute value of the signed value
// in the unsigned type of the same bit width. Two's complement
// is considered so no overflow on the minimum possible values.
abs_to_uint16 :: proc(x: i16) -> u16 {
	if x < 0 {
		// Special case for the minimum possible value.
		if x == min(i16) {
			return u16(max(i16)) + 1
		}
		return u16(-x)
	}
	return u16(x)
}

// abs_to_uint32 returns the absolute value of the signed value
// in the unsigned type of the same bit width. Two's complement
// is considered so no overflow on the minimum possible values.
abs_to_uint32 :: proc(x: i32) -> u32 {
	if x < 0 {
		// Special case for the minimum possible value.
		if x == min(i32) {
			return u32(max(i32)) + 1
		}
		return u32(-x)
	}
	return u32(x)
}

// abs_to_uint64 returns the absolute value of the signed value
// in the unsigned type of the same bit width. Two's complement
// is considered so no overflow on the minimum possible values.
abs_to_uint64 :: proc(x: i64) -> u64 {
	if x < 0 {
		// Special case for the minimum possible value.
		if x == min(i64) {
			return u64(max(i64)) + 1
		}
		return u64(-x)
	}
	return u64(x)
}

// clamp_uint8 converts x of int type to u8 ensuring that x is clamped.
// The result value is of u8 type so no type cast is needed
// that could fire overflow detectors.
clamp_uint8 :: proc(x: i64) -> u8 {
	switch {
	case x < 0:
		return 0
	case x > i64(max(u8)):
		return max(u8)
	case:
		return u8(x)
	}
}

// clamp_int8 converts x of int type to i8 ensuring that x is clamped.
// The result value is of i8 type so no type cast is needed
// that could fire overflow detectors.
clamp_int8 :: proc(x: i64) -> i8 {
	switch {
	case x < i64(min(i8)):
		return min(i8)
	case x > i64(max(i8)):
		return max(i8)
	case:
		return i8(x)
	}
}

// clamp_uint16 converts x of int type to u16 ensuring that x is clamped.
// The result value is of u16 type so no type cast is needed
// that could fire overflow detectors.
clamp_uint16 :: proc(x: i64) -> u16 {
	switch {
	case x < 0:
		return 0
	case x > i64(max(u16)):
		return max(u16)
	case:
		return u16(x)
	}
}

// clamp_int16 converts x of int type to i16 ensuring that x is clamped.
// The result value is of i16 type so no type cast is needed
// that could fire overflow detectors.
clamp_int16 :: proc(x: i64) -> i16 {
	switch {
	case x < i64(min(i16)):
		return min(i16)
	case x > i64(max(i16)):
		return max(i16)
	case:
		return i16(x)
	}
}

// clamp_uint32 converts x of int type to u32 ensuring that x is clamped.
// The result value is of u32 type so no type cast is needed
// that could fire overflow detectors.
clamp_uint32 :: proc(x: i64) -> u32 {
	switch {
	case x < 0:
		return 0
	case x > i64(max(u32)):
		return max(u32)
	case:
		return u32(x)
	}
}

// clamp_int32 converts x of int type to i32 ensuring that x is clamped.
// The result value is of i32 type so no type cast is needed
// that could fire overflow detectors.
clamp_int32 :: proc(x: i64) -> i32 {
	switch {
	case x < i64(min(i32)):
		return min(i32)
	case x > i64(max(i32)):
		return max(i32)
	case:
		return i32(x)
	}
}

// clamp_port converts port of int type to u16 ensuring that the port is clamped.
clamp_port :: proc(port: i64) -> u16 {
	return clamp_uint16(port)
}

// bit_size_of returns the bit size of the given value.
bit_size_of :: proc(x: $T) -> int {
	return size_of(T) * 8
}

// nearly_equal reports whether a nearly equals b.
// The distance between a and b is less or equals to epsilon eps.
// If eps is zero, then the result is the same as a == b.
// This function is designed to be used with Float32Epsilon and
// Float64Epsilon epsilons but it is not necessary.
nearly_equal :: proc(a, b, eps: $T) -> bool where intrinsics.type_is_numeric(T) {
	if a > b {
		return a - b <= eps
	}
	return b - a <= eps
}

// IntSinAngles is the total angles represented by int_sin and int_cos
// procedures.
IntSinAngles :: 2048

// int_sin_table is a sine table with IntSinAngles angles for higher precision.
// The table is all integers so the range is multiplied by 16383 instead of
// -1 to 1 range. The range of the table is -16383 to 16383.
// The size must be a power of two for the bitwise-AND and division by two.
int_sin_table: [IntSinAngles]i16

// init_int_sin_table initializes the look-up table for sine.
init_int_sin_table :: proc() {
	for i in 0..<len(int_sin_table) {
		int_sin_table[i] = i16(math.sin(f64(i) * math.PI / (f64(len(int_sin_table)) / 2)) * 16383)
	}
}

// int_sin returns an integer sine within [-16383..16383] range.
// The angle is within [0..IntSinAngles) range.
// Degrees can be converted this way: deg * IntSinAngles / 360.
// Both positive and negative angles are wrapped automatically.
// This function is intended for high performance integer-only computations
// involving trigonometric functions. It must be called only after
// init_int_sin_table is called, otherwise the returned value is always zero.
int_sin :: proc(angle: int) -> i16 {
	// NOTE: we must use bitwise AND here instead of modulo,
	// not only because of performance, but also because
	// AND correctly wraps negative indices unlike modulo.
	// For example, -1 % 16, gives -1, whereas we expect 15;
	// -1 & 0xF gives 15, which is what we want.
	return int_sin_table[angle & (len(int_sin_table) - 1)]
}

// int_cos is similar to int_sin but returns cosine instead of sine.
int_cos :: proc(angle: int) -> i16 {
	// The offset of cosine. We know that cos(a) = sin(a + 360/4 deg).
	// Saving the 1/4 turn offset proportion, it becomes:
	// cos(a) = sin(a + len(sintab)/4)
	cos_off := len(int_sin_table) / 4

	// NOTE: we must use bitwise AND here instead of modulo,
	// not only because of performance, but also because
	// AND correctly wraps negative indices unlike modulo.
	// For example, -1 % 16, gives -1, whereas we expect 15;
	// -1 & 0xF gives 15, which is what we want.
	return int_sin_table[(angle + cos_off) & (len(int_sin_table) - 1)]
}
