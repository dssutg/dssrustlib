package utils

import "core:fmt"
import "core:math"
import "core:testing"

@(test)
test_digit_count_uint64 :: proc(t: ^testing.T) {
	// Slow but surely correct implementation of the same function.
	digit_count_slow :: proc(x: u64) -> int {
		n := x
		if n == 0 {
			return 1
		}
		c := 0
		for n > 0 {
			n /= 10
			c += 1
		}
		return c
	}

	for i in u64(0) ..= u64(max(u16)) {
		got := digit_count_uint64(i)
		want := digit_count_slow(i)
		testing.expect(
			t,
			got == want,
			fmt.tprintf("digit_count_uint64(%d) = %d; want %d", i, got, want),
		)
	}

	assert_count :: proc(t: ^testing.T, x: u64) {
		got := digit_count_uint64(x)
		want := digit_count_slow(x)
		testing.expect(
			t,
			got == want,
			fmt.tprintf("digit_count_uint64(%d) = %d; want %d", x, got, want),
		)
	}

	for i in 4 ..= 18 {
		x := u64(1)
		for _ in 0 ..< i {
			x *= 10
		}
		assert_count(t, x)
	}

	assert_count(t, max(u64))
}

@(test)
test_nearly_equal :: proc(t: ^testing.T) {
	cases := []struct {
		a, b, eps: f64,
		want:      bool,
	} {
		{0.3, 0.30000000000000004, 0.0000001, true},
		{0.30000000000000004, 0.3, 0.0000001, true},
		{4, 4, 0, true},
		{5, 2, 0, false},
		{2, 5, 0, false},
		{2, 5, 100, true},
	}

	for tc in cases {
		got := nearly_equal(tc.a, tc.b, tc.eps)
		testing.expect(
			t,
			got == tc.want,
			fmt.tprintf(
				"nearly_equal(%v, %v, %v) = %v; want = %v",
				tc.a,
				tc.b,
				tc.eps,
				got,
				tc.want,
			),
		)
	}
}

@(test)
bench_int_sin :: proc(t: ^testing.T) {
	init_int_sin_table()

	iters := 100
	for _ in 0 ..< iters {
		for i: int = -512; i <= 512; i += 1 {
			s := int_sin(i * IntSinAngles / 360)
			_ = s
		}
	}
}

@(test)
bench_sin :: proc(t: ^testing.T) {
	iters := 100
	for _ in 0 ..< iters {
		for i: f64 = -512; i <= 512; i += 1 {
			s := math.sin(i * math.PI / 180)
			_ = s
		}
	}
}
