package utils

import "core:fmt"
import "core:testing"

// slice_equal is a small helper to compare two byte slices.
slice_equal :: proc(a, b: []byte) -> bool {
	if len(a) != len(b) {
		return false
	}
	for i in 0 ..< len(a) {
		if a[i] != b[i] {
			return false
		}
	}
	return true
}

@(test)
test_bcd_round_trip :: proc(t: ^testing.T) {
	cases := []struct {
		input: string,
		end:   byte,
		want:  string,
	} {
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
			defer delete(buf)
			string_to_bcd_slice_be(buf, tc.input, tc.end)
			got := bcd_to_string_be(buf)
			defer delete(got)
			testing.expect(
				t,
				got == tc.want,
				fmt.tprintf(
					"BE round-trip: input=%q end=0x%X => got %q want %q",
					tc.input,
					tc.end,
					got,
					tc.want,
				),
			)
		}

		{
			buf := make([]byte, (len(tc.input) + 1) / 2 + 1)
			defer delete(buf)
			string_to_bcd_slice_le(buf, tc.input, tc.end)
			got := bcd_to_string_le(buf)
			defer delete(got)
			testing.expect(
				t,
				got == tc.want,
				fmt.tprintf(
					"LE round-trip: input=%q end=0x%X => got %q want %q",
					tc.input,
					tc.end,
					got,
					tc.want,
				),
			)
		}
	}
}

@(test)
test_bcd_be_vs_le_encoding_differences :: proc(t: ^testing.T) {
	input := "1234"
	be := make([]byte, (len(input) + 1) / 2 + 1)
	defer delete(be)
	le := make([]byte, (len(input) + 1) / 2 + 1)
	defer delete(le)
	string_to_bcd_slice_be(be, input, 0xF)
	string_to_bcd_slice_le(le, input, 0xF)

	// bcd_to_string* should return same textual digits for both.
	be_s := bcd_to_string_be(be)
	defer delete(be_s)
	le_s := bcd_to_string_le(le)
	defer delete(le_s)
	testing.expect(
		t,
		be_s == le_s,
		fmt.tprintf("BE and LE round-trip mismatch: BE=%q LE=%q", be_s, le_s),
	)

	// but raw bytes should differ (nibble ordering).
	testing.expect(t, !slice_equal(be, le), "got equal bytes for BE and LE; want different")
}

@(test)
test_bcd_to_string_stops_on_nibble_greater_than_9 :: proc(t: ^testing.T) {
	// BE: high nibble valid, low nibble > 9 should stop after high digit.
	be := []byte{0x1A}
	s := bcd_to_string_be(be)
	defer delete(s)
	testing.expect(
		t,
		s == "1",
		fmt.tprintf("bcd_to_string_be did not stop at invalid low nibble: got %q want %q", s, "1"),
	)

	// LE: low=0x1, high=0xA should yield "1" then stop.
	le := []byte{0xA1}
	s2 := bcd_to_string_le(le)
	defer delete(s2)
	testing.expect(
		t,
		s2 == "1",
		fmt.tprintf("bcd_to_string_le did not stop at invalid nibble: got %q want %q", s2, "1"),
	)
}

@(test)
bench_string_to_bcd_slice_be :: proc(t: ^testing.T) {
	str := "0123456789012345678901234567890123456789"
	buf := make([]byte, (len(str) + 1) / 2 + 1)
	defer delete(buf)

	iters := 100_000
	for _ in 0 ..< iters {
		string_to_bcd_slice_be(buf, str, 0xF)
	}
}

@(test)
bench_string_to_bcd_slice_le :: proc(t: ^testing.T) {
	str := "0123456789012345678901234567890123456789"
	buf := make([]byte, (len(str) + 1) / 2 + 1)
	defer delete(buf)

	iters := 100_000
	for _ in 0 ..< iters {
		string_to_bcd_slice_le(buf, str, 0xF)
	}
}

@(test)
bench_bcd_to_string_be :: proc(t: ^testing.T) {
	bcd := make([]byte, 20)
	defer delete(bcd)
	for i in 0 ..< 10 {
		bcd[i] = byte(((2 * i) & 0xF) << 4 | ((2 * i + 1) & 0xF))
	}

	iters := 100_000
	for _ in 0 ..< iters {
		s := bcd_to_string_be(bcd)
		defer delete(s)
	}
}

@(test)
bench_bcd_to_string_le :: proc(t: ^testing.T) {
	bcd := make([]byte, 20)
	defer delete(bcd)
	for i in 0 ..< 10 {
		bcd[i] = byte(((2 * i + 1) & 0xF) << 4 | ((2 * i) & 0xF))
	}

	iters := 100_000
	for _ in 0 ..< iters {
		s := bcd_to_string_le(bcd)
		defer delete(s)
	}
}

// test_bcd_behavior_parity locks in BCD behavior that mirrors the Go tests.
@(test)
test_bcd_behavior_parity :: proc(t: ^testing.T) {
	// Round trip through string_to_bcd_slice_be / bcd_to_string_be.
	buf := make([]byte, 4)
	defer delete(buf)
	string_to_bcd_slice_be(buf, "1234", 0xFF)
	got := bcd_to_string_be(buf)
	defer delete(got)
	testing.expect(t, got == "1234", fmt.tprintf("be round trip got %q", got))

	// BE vs LE encode the same digits differently.
	be_buf := make([]byte, 3)
	le_buf := make([]byte, 3)
	defer delete(be_buf)
	defer delete(le_buf)
	string_to_bcd_slice_be(be_buf, "12", 0xFF)
	string_to_bcd_slice_le(le_buf, "12", 0xFF)
	testing.expect(
		t,
		be_buf[0] == 0x12 && le_buf[0] == 0x21,
		fmt.tprintf("be=%02X le=%02X", be_buf[0], le_buf[0]),
	)

	// Decoding stops on a nibble greater than 9.
	bad := []byte{0x9A}
	got2 := bcd_to_string_be(bad)
	defer delete(got2)
	testing.expect(t, got2 == "9", fmt.tprintf("nibble > 9 stop got %q", got2))
}
