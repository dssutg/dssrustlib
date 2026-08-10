package utils

import "core:fmt"
import "core:testing"
import "core:time"

@(test)
test_bcd_round_trip :: proc(t: ^testing.T) {
	cases := []struct {
		input: string,
		end:  byte,
		want: string,
	}{
		{"", 0xF, ""}, // empty input -> terminated immediately
		{"0", 0xF, "0"},
		{"1", 0xF, "1"},
		{"12", 0xF, "12"},
		{"123", 0xF, "123"},
		{"0123456789", 0xF, "0123456789"},
		{"1a2b3", 0xF, "123"},
	}

	for tc in cases {
		{
			buf := make([]byte, (len(tc.input) + 1) / 2 + 1)
			string_to_bcd_slice_be(buf, tc.input, tc.end)
			got := bcd_to_string_be(buf)
			testing.expect(
				t,
				got == tc.want,
				fmt.tprintf("BE round-trip: input=%q end=0x%X => got %q want %q", tc.input, tc.end, got, tc.want),
			)
			delete(buf)
			delete(got)
		}

		{
			buf := make([]byte, (len(tc.input) + 1) / 2 + 1)
			string_to_bcd_slice_le(buf, tc.input, tc.end)
			got := bcd_to_string_le(buf)
			testing.expect(
				t,
				got == tc.want,
				fmt.tprintf("LE round-trip: input=%q end=0x%X => got %q want %q", tc.input, tc.end, got, tc.want),
			)
			delete(buf)
			delete(got)
		}
	}
}

@(test)
test_bcd_be_vs_le_encoding_differences :: proc(t: ^testing.T) {
	input := "1234"
	be := make([]byte, (len(input) + 1) / 2 + 1)
	le := make([]byte, (len(input) + 1) / 2 + 1)
	string_to_bcd_slice_be(be, input, 0xF)
	string_to_bcd_slice_le(le, input, 0xF)

	// bcd_to_string* should return same textual digits for both.
	be_s := bcd_to_string_be(be)
	le_s := bcd_to_string_le(le)
	testing.expect(t, be_s == le_s, fmt.tprintf("BE and LE round-trip mismatch: BE=%q LE=%q", be_s, le_s))
	delete(be_s)
	delete(le_s)

	// but raw bytes should differ (nibble ordering).
	testing.expect(t, !slice_equal(be, le), "got equal bytes for BE and LE; want different")
	delete(be)
	delete(le)
}

@(test)
test_bcd_to_string_stops_on_nibble_greater_than_9 :: proc(t: ^testing.T) {
	// BE: high nibble valid, low nibble > 9 should stop after high digit.
	be := []byte{0x1A}
	s := bcd_to_string_be(be)
	testing.expect(t, s == "1", fmt.tprintf("bcd_to_string_be did not stop at invalid low nibble: got %q want %q", s, "1"))
	delete(s)

	// LE: low=0x1, high=0xA should yield "1" then stop.
	le := []byte{0xA1}
	s2 := bcd_to_string_le(le)
	testing.expect(t, s2 == "1", fmt.tprintf("bcd_to_string_le did not stop at invalid nibble: got %q want %q", s2, "1"))
	delete(s2)
}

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

	for i in u64(0)..=u64(max(u16)) {
		got := digit_count_uint64(i)
		want := digit_count_slow(i)
		testing.expect(t, got == want, fmt.tprintf("digit_count_uint64(%d) = %d; want %d", i, got, want))
	}

	assert_count :: proc(t: ^testing.T, x: u64) {
		got := digit_count_uint64(x)
		want := digit_count_slow(x)
		testing.expect(t, got == want, fmt.tprintf("digit_count_uint64(%d) = %d; want %d", x, got, want))
	}

	for i in 4..=18 {
		x := u64(1)
		for _ in 0..<i {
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
	}{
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
			fmt.tprintf("nearly_equal(%v, %v, %v) = %v; want = %v", tc.a, tc.b, tc.eps, got, tc.want),
		)
	}
}

@(test)
test_write_nibble_be :: proc(t: ^testing.T) {
	buf: [4]byte

	b := make_nibble_array_builder(buf[:])
	write_nibble_be(&b, 0xAA)
	write_nibble_be(&b, 0xBB)
	write_nibble_be(&b, 0xCC)
	write_nibble_be(&b, 0xDD)

	want := [4]byte{0xab, 0xcd, 0x00, 0x00}

	testing.expect(t, buf == want, fmt.tprintf("buf: %v; want: %v", buf, want))
}

@(test)
test_write_nibble_le :: proc(t: ^testing.T) {
	buf: [4]byte

	b := make_nibble_array_builder(buf[:])
	write_nibble_le(&b, 0xAA)
	write_nibble_le(&b, 0xBB)
	write_nibble_le(&b, 0xCC)
	write_nibble_le(&b, 0xDD)

	want := [4]byte{0xba, 0xdc, 0x00, 0x00}

	testing.expect(t, buf == want, fmt.tprintf("buf: %v; want: %v", buf, want))
}

@(test)
test_hour12 :: proc(t: ^testing.T) {
	for hour24 in 0..<24 {
		hour12 := make_hour12_from_24(hour24)
		testing.expect(
			t,
			hour12_to_24_format(hour12) == hour24,
			fmt.tprintf("bad conversion for hour %d", hour24),
		)
	}
}

@(test)
test_ring_buffer :: proc(t: ^testing.T) {
  /* TODO refactor
	buf := new_ring_buffer(i32, 3)
	defer delete(buf.data)

	for i in 0..<3 {
		ring_buffer_append(&buf, i32(i))
	}
	testing.expect(t, ring_buffer_length(&buf) == 3, "length after filling")

	ring_buffer_append(&buf, 10)
	testing.expect(t, ring_buffer_length(&buf) == 3, "length stays full")
	testing.expect(t, buf.data[0] == 10, "oldest overwritten")
	testing.expect(t, buf.data[1] == 1, "rest preserved")
	testing.expect(t, ring_buffer_at(&buf, 0)^ == 1, "logical index 0")
	testing.expect(t, ring_buffer_at(&buf, 1)^ == 2, "logical index 1")
	testing.expect(t, ring_buffer_at(&buf, 2)^ == 10, "logical index 2")
	testing.expect(t, ring_buffer_raw_at(&buf, -1)^ == 2, "negative raw index wraps")
  */
}

@(test)
test_strftime :: proc(t: ^testing.T) {
	t0 := time.unix(0, 0)

	s := strftime("%Y-%m-%d %H:%M:%S", t0)
	defer delete(s)
	testing.expect(t, s == "1970-01-01 00:00:00", fmt.tprintf("got %q", s))

	s2 := strftime("%A, %B %d, %Y (week %V, day %j, %I:%M %p)", t0)
	defer delete(s2)
	testing.expect(
		t,
		s2 == "Thursday, January 01, 1970 (week 01, day 001, 12:00 AM)",
		fmt.tprintf("got %q", s2),
	)

	s3 := strftime("%e|%-d|%_d|%0d", t0)
	defer delete(s3)
	testing.expect(t, s3 == " 1|1| 1|01", fmt.tprintf("got %q", s3))

	s4 := strftime("%z|%Z", t0)
	defer delete(s4)
	testing.expect(t, s4 == "+0000|UTC", fmt.tprintf("got %q", s4))

	// NOTE: the original Go implementation only recognizes %:z and %::z
	// when they appear at the very end of the format string, so we test
	// them separately.
	s4a := strftime("%:z", t0)
	defer delete(s4a)
	testing.expect(t, s4a == "+00:00", fmt.tprintf("got %q", s4a))

	s4b := strftime("%::z", t0)
	defer delete(s4b)
	testing.expect(t, s4b == "+00:00:00", fmt.tprintf("got %q", s4b))

	s4c := strftime("%:::z", t0)
	defer delete(s4c)
	testing.expect(t, s4c == "+00", fmt.tprintf("got %q", s4c))

	s5 := strftime("%c", t0)
	defer delete(s5)
	testing.expect(t, s5 == "Thu Jan  1 00:00:00 1970", fmt.tprintf("got %q", s5))

	s6 := strftime("%s|%N", t0)
	defer delete(s6)
	testing.expect(t, s6 == "0|0", fmt.tprintf("got %q", s6))
}

@(test)
test_strftime_timezone :: proc(t: ^testing.T) {
	t0 := time.unix(0, 0)

	// Named timezone with a non-zero offset.
	edt := Timezone{name = "EDT", offset = -4 * 60 * 60}

	s := strftime("%z|%Z|%:::z", t0, edt)
	defer delete(s)
	testing.expect(t, s == "-0400|EDT|-04", fmt.tprintf("got %q", s))

	// %:z and %::z are only recognized at the very end of the format string
	// (a quirk inherited from the Go port), so test them separately.
	s_z := strftime("%:z", t0, edt)
	defer delete(s_z)
	testing.expect(t, s_z == "-04:00", fmt.tprintf("got %q", s_z))

	s_zz := strftime("%::z", t0, edt)
	defer delete(s_zz)
	testing.expect(t, s_zz == "-04:00:00", fmt.tprintf("got %q", s_zz))

	// Offset-only timezone: %Z derives a numeric UTC label.
	ist := Timezone{offset = 5 * 60 * 60 + 30 * 60}
	s2 := strftime("%z|%Z|%:::z", t0, ist)
	defer delete(s2)
	testing.expect(t, s2 == "+0530|UTC+05:30|+05:30", fmt.tprintf("got %q", s2))

	// Sub-minute offsets are shown with %:::z only when non-zero seconds exist.
	odd := Timezone{offset = 5 * 60 * 60 + 30 * 60 + 15}
	s3 := strftime("%:::z|%::z", t0, odd)
	defer delete(s3)
	testing.expect(t, s3 == "+05:30:15|+05:30:15", fmt.tprintf("got %q", s3))

	// Default zero timezone is UTC.
	s4 := strftime("%Z", t0)
	defer delete(s4)
	testing.expect(t, s4 == "UTC", fmt.tprintf("got %q", s4))

	// %:z and %::z are only recognized at the very end of the format string,
	// while %:::z is recognized anywhere (a quirk inherited from the Go port).
	s5 := strftime("t=%:z|%:::z done", t0, edt)
	defer delete(s5)
	testing.expect(t, s5 == "t=%:z|-04 done", fmt.tprintf("got %q", s5))
}

// slice_equal is a small helper to compare two byte slices.
slice_equal :: proc(a, b: []byte) -> bool {
	if len(a) != len(b) {
		return false
	}
	for i in 0..<len(a) {
		if a[i] != b[i] {
			return false
		}
	}
	return true
}
