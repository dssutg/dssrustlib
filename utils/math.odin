// Basic mathematics routines.
package utils

import "base:intrinsics"
import "core:math"
import "core:math/bits"
import "core:math/linalg"

Float32Epsilon :: 1.1920929e-07 // pre-computed math.nextafter32(1, 2) - 1
Float64Epsilon :: 2.220446049250313e-16 // pre-computed math.nextafter(1, 2) - 1

// MinFloat64SafeInt is the minimum exactly representable integer in float64.
MinFloat64SafeInt :: -(1 << 53)

// MaxFloat64SafeInt is the maximum exactly representable integer in float64.
MaxFloat64SafeInt :: 1 << 53

MaxUintptr :: ~uintptr(0)

// compare_ordered returns -1 if a < b, 1 if a > b, and 0 if a == b.
// The type T must be ordered (integers, floats, strings, ...).
compare_ordered :: proc(a, b: $T) -> int where intrinsics.type_is_ordered(T) {
	return a < b ? -1 : (a > b ? 1 : 0)
}

// wrap_with_offset returns (i + offset) wrapped into [0, n). n must be > 0.
wrap_with_offset :: proc(
	i, offset, n: $T,
) -> T where intrinsics.type_is_integer(T) &&
	!intrinsics.type_is_unsigned(T) {
	if n <= 0 {
		panic("WrapWithOffset: n must be > 0")
	}
	return (i + offset % n) %% n
}

// wrap_index returns a true modulus result in [0, b) even if a is negative.
// This effectively wraps array index.
// If length is zero, zero is returned.
wrap_index :: proc(
	index, length: $T,
) -> T where intrinsics.type_is_integer(T) &&
	!intrinsics.type_is_unsigned(T) {
	if length == 0 {
		return 0
	}
	return index %% length
}

// is_whole_float64 reports whether x is an integer value.
// It returns false for NaN and infinities.
is_whole_float64 :: proc(x: f64) -> bool {
	return !math.is_nan(x) && !math.is_inf(x, 0) && linalg.fract(x) == 0
}

// can_safely_convert_float64_to_int reports whether a floating point number can
// be safely converted to an integer without being truncated.
can_safely_convert_float64_to_int :: proc(x, min_x, max_x: f64) -> bool {
	return is_whole_float64(x) && x >= min_x && x <= max_x
}

// reduce_frac returns the reduced fraction a/b by dividing
// by the greatest common divisor.
reduce_frac :: proc(
	a, b: $T,
) -> (
	T,
	T,
) where intrinsics.type_is_integer(T) &&
	!intrinsics.type_is_unsigned(T) {
	k := math.gcd(a, b)
	return a / k, b / k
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
	return int(a) - int(b)
}

// Pow10TabUint64[i] = 10^i for u64.
Pow10TabUint64 := [20]u64 {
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
bit64_len_to_near_pow10_tab := [64 + 1]u8 {
	1,
	1,
	1,
	1,
	1,
	1,
	1,
	2,
	2,
	2,
	3,
	3,
	3,
	3,
	4,
	4,
	4,
	5,
	5,
	5,
	6,
	6,
	6,
	6,
	7,
	7,
	7,
	8,
	8,
	8,
	9,
	9,
	9,
	9,
	10,
	10,
	10,
	11,
	11,
	11,
	12,
	12,
	12,
	12,
	13,
	13,
	13,
	14,
	14,
	14,
	15,
	15,
	15,
	15,
	16,
	16,
	16,
	17,
	17,
	17,
	18,
	18,
	18,
	18,
	19,
}

// digit_count_uint64 returns the number of decimal digits in the provided
// number. The digit count for zero is one. The computation time is constant.
digit_count_uint64 :: proc(x: u64) -> int {
	// Get the nearest exponent of ten based on the bit length of the number.
	bits := bits.len_u64(x)
	pow := int(bit64_len_to_near_pow10_tab[bits])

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
	return x < Pow10TabUint64[pow] ? pow : pow + 1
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
	bits_per_byte :: 8
	return size_of(T) * bits_per_byte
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
	for i in 0 ..< len(int_sin_table) {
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
	// Saving the 1/4 math.TAU offset proportion, it becomes:
	// cos(a) = sin(a + len(sintab)/4)
	cos_off := len(int_sin_table) / 4

	// NOTE: we must use bitwise AND here instead of modulo,
	// not only because of performance, but also because
	// AND correctly wraps negative indices unlike modulo.
	// For example, -1 % 16, gives -1, whereas we expect 15;
	// -1 & 0xF gives 15, which is what we want.
	return int_sin_table[(angle + cos_off) & (len(int_sin_table) - 1)]
}

// Default_Equality_Tolerance is the default tolerance used by the equality
// checks of the vector types.
Default_Equality_Tolerance :: 1e-10

// normalize_radians wraps the angle into the range [0, math.TAU).
normalize_radians :: proc(radians: $T) -> T where intrinsics.type_is_float(T) {
	return radians - math.TAU * math.floor(radians / math.TAU)
}

// get_min_distance_between_radians returns the smallest angular distance
// between the two angles in radians. The result is always in [0, math.TAU/2].
get_min_distance_between_radians :: proc(
	angle1, angle2: $T,
) -> T where intrinsics.type_is_float(T) {
	a := normalize_radians(angle1)
	b := normalize_radians(angle2)

	difference := math.abs(a - b)

	return min(difference, math.TAU - difference)
}

// binomial computes the binomial coefficient n choose k. If k is outside the
// range [0, n], zero is returned.
binomial :: proc(n, k: $T) -> T where intrinsics.type_is_integer(T) {
	if k < 0 || k > n {
		return 0
	}

	if k == 0 || k == n {
		return 1
	}

	coefficient: T = 1

	for i: T = 1; i <= k; i += 1 {
		coefficient = coefficient * (n - i + 1) / i
	}

	return coefficient
}

// calculate_square_size_fitting_container calculates the optimal side length
// of squares that can be fit into the container rectangle. It returns the
// largest integer side size so that squares_to_fit squares fit in the
// container of the provided width and height.
calculate_square_size_fitting_container :: proc(
	container_width, container_height, squares_to_fit: $T,
) -> T where intrinsics.type_is_float(T) {
	w := container_width
	h := container_height
	n := max(squares_to_fit, 1)

	container_area := w * h
	max_cell_area := container_area / n
	max_cell_size := math.sqrt(max_cell_area)

	cols := math.ceil(w / max_cell_size)
	rows := math.ceil(h / max_cell_size)

	actual_cell_size_x_case := w / cols
	actual_cell_size_y_case := h / rows

	fitting_rows := h / actual_cell_size_x_case
	fitting_cols := w / actual_cell_size_y_case

	x_case_area := math.floor(fitting_rows) * cols
	y_case_area := math.floor(fitting_cols) * rows

	x_case_area_fits := x_case_area >= n
	y_case_area_fits := y_case_area >= n

	final_x_case_cell_size :=
		x_case_area_fits ? actual_cell_size_x_case : h / math.ceil(fitting_rows)
	final_y_case_cell_size :=
		y_case_area_fits ? actual_cell_size_y_case : w / math.ceil(fitting_cols)

	cell_size_covering_max_area := max(final_x_case_cell_size, final_y_case_cell_size)

	return math.floor(cell_size_covering_max_area)
}

// round_to_power_of_two rounds n up to the next power of two.
// If n is not positive, zero is returned.
round_to_power_of_two :: proc(n: $T) -> T where intrinsics.type_is_integer(T) {
	when intrinsics.type_is_unsigned(T) {
		if n == 0 {
			return 0
		}
	} else {
		if n <= 0 {
			return 0
		}
	}

	power: T = 1
	for power < n {
		power *= 2
	}
	return power
}

// is_point_within_ndc reports whether the point is
// within the normalized device coordinates (NDC)
// range [-1,1] for every axis.
is_point_within_ndc :: proc(point: Vector3f) -> bool {
	return math.abs(point[0]) <= 1 && math.abs(point[1]) <= 1 && math.abs(point[2]) <= 1
}

// multiply_matrices multiplies the two-dimensional matrices a (rows_a x cols_a)
// and b (rows_b x cols_b) and returns the resulting rows_a x cols_b matrix.
// The number of columns in a must equal the number of rows in b. If either
// matrix is empty or the dimensions do not agree, ok is false and nil is
// returned.
// The returned matrix and each row inside must be deleted with delete()
// by the caller.
multiply_matrices :: proc(
	a, b: [][]$T,
	allocator := context.allocator,
) -> (
	result: [][]T,
	ok: bool,
) where intrinsics.type_is_numeric(T) {
	rows_a := len(a)
	if rows_a == 0 {
		return
	}
	cols_a := len(a[0])
	rows_b := len(b)
	if rows_b == 0 || cols_a != rows_b {
		return
	}
	cols_b := len(b[0])

	result = make([][]T, rows_a, allocator)
	for i in 0 ..< rows_a {
		result[i] = make([]T, cols_b, allocator)
		for j in 0 ..< cols_b {
			sum: T
			for k in 0 ..< cols_a {
				sum += a[i][k] * b[k][j]
			}
			result[i][j] = sum
		}
	}
	ok = true
	return
}
