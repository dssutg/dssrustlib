package utils

import "core:fmt"
import "core:slice"
import "core:testing"

@(test)
test_natural_cmp_sort :: proc(t: ^testing.T) {
	want := [14]string{
		"a1", "a2", "a9", "a10", "a11", "a23", "a143",
		"b1", "b2", "b9", "b10", "b11", "b23", "b143",
	}

	v := []string{"a143", "b10", "a2", "b2", "a10", "a1", "b23", "a23", "b1", "a9", "a11", "b9", "b11", "b143"}
	slice.sort_by(v, proc(a, b: string) -> bool {
		return natural_cmp(a, b) < 0
	})

	testing.expect(t, len(v) == len(want), "unexpected result length")
	for i in 0..<len(v) {
		testing.expect(t, v[i] == want[i], fmt.tprintf("v[%d] = %q, want %q", i, v[i], want[i]))
	}
}

@(test)
test_natural_cmp_direct :: proc(t: ^testing.T) {
	cases := []struct {
		a, b: string,
		want: int,
	}{
		{"file2", "file10", -1},
		{"file10", "file2", 1},
		{"file2", "file2", 0},
		{"000", "00", 1},
		{"00", "000", -1},
		{"1", "a", -1},
		{"a", "1", 1},
		{"abc", "abd", -1},
		{"", "a", -1},
		{"a", "", 1},
		{"", "", 0},
	}

	for tc in cases {
		got := natural_cmp(tc.a, tc.b)
		testing.expect(
			t,
			got == tc.want,
			fmt.tprintf("natural_cmp(%q, %q) = %d, want %d", tc.a, tc.b, got, tc.want),
		)
	}
}
