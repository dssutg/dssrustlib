package utils

import "core:fmt"
import "core:slice"
import "core:testing"

@(test)
test_get_slice_with_unique_elements :: proc(t: ^testing.T) {
	got := remove_duplicates_from_slice([]int{3, 1, 3, 2, 1})
	defer delete(got)
	want := []int{3, 1, 2}
	testing.expect(t, slice.equal(got, want), fmt.tprintf("got %v, want %v", got, want))
}

@(test)
test_trim_slice_to_max :: proc(t: ^testing.T) {
	a := []int{1, 2, 3, 4, 5}
	got := trim_slice_to_max(a, 3)
	testing.expect(t, len(got) == 3 && got[0] == 1 && got[2] == 3, fmt.tprintf("got %v", got))

	got2 := trim_slice_to_max(a, 10)
	testing.expect(t, len(got2) == 5, fmt.tprintf("got %v", got2))
}

@(test)
test_squeeze_slice :: proc(t: ^testing.T) {
	cases := []struct {
		input:        []string,
		want_len:     int,
		want_backing: []string,
	} {
		{[]string{"", "", ""}, 0, []string{"", "", ""}},
		{[]string{}, 0, []string{}},
		{[]string{"", "", "a"}, 1, []string{"a", "", ""}},
		{[]string{"", "a", "b"}, 2, []string{"a", "b", ""}},
		{[]string{"a", "b", "c"}, 3, []string{"a", "b", "c"}},
		{[]string{"a", "b", "b"}, 3, []string{"a", "b", "b"}},
		{[]string{"a", "", "a"}, 2, []string{"a", "a", ""}},
		{[]string{"a", "", "", "b", "c"}, 3, []string{"a", "b", "c", "", ""}},
	}

	for tc in cases {
		orig := slice.clone(tc.input)
		defer delete(orig)
		got := squeeze_slice(orig, "")
		testing.expect(
			t,
			len(got) == tc.want_len,
			fmt.tprintf("len(got) = %d, want %d", len(got), tc.want_len),
		)
		testing.expect(
			t,
			slice.equal(orig[:len(got)], tc.want_backing[:len(got)]),
			fmt.tprintf("orig = %v, want %v", orig[:len(got)], tc.want_backing[:len(got)]),
		)
	}
}

@(test)
test_slice_get_elem_or_zero :: proc(t: ^testing.T) {
	a := []int{10, 20, 30}
	testing.expect(t, slice_get_elem_or_zero(a, 1) == 20, "in-range index")
	testing.expect(t, slice_get_elem_or_zero(a, -1) == 0, "negative index -> zero")
	testing.expect(t, slice_get_elem_or_zero(a, 5) == 0, "out-of-range index -> zero")
}

@(test)
test_map_slice_family :: proc(t: ^testing.T) {
	strs := map_int_slice_to_string([]int{1, 20, 300})
	defer delete(strs)
	defer for s in strs {
		defer delete(s)
	}
	testing.expect(
		t,
		len(strs) == 3 && strs[0] == "1" && strs[1] == "20" && strs[2] == "300",
		fmt.tprintf("got %v", strs),
	)

	strs2 := map_to_string_slice([]int{1, 2, 3})
	defer delete(strs2)
	defer for s in strs2 {
		delete(s)
	}
	testing.expect(
		t,
		len(strs2) == 3 && strs2[0] == "1" && strs2[2] == "3",
		fmt.tprintf("got %v", strs2),
	)

	joined := join_slice_to_string([]int{1, 2, 3}, ", ")
	defer delete(joined)
	testing.expect(t, joined == "1, 2, 3", fmt.tprintf("got %q", joined))

	joined_empty := join_slice_to_string([]int{}, ",")
	defer delete(joined_empty)
	testing.expect(t, joined_empty == "", "empty join")
}

@(test)
test_find_one_missing_int :: proc(t: ^testing.T) {
	// Missing at second position.
	{
		missing, ok := find_one_missing_int([]int{1, 3, 4, 5})
		testing.expect(
			t,
			ok && missing == 2,
			fmt.tprintf("got %v, ok=%v, want (2, true)", missing, ok),
		)
	}
	// Missing at second-to-last position.
	{
		missing, ok := find_one_missing_int([]int{1, 2, 3, 5})
		testing.expect(
			t,
			ok && missing == 4,
			fmt.tprintf("got %v, ok=%v, want (4, true)", missing, ok),
		)
	}
	// Missing in middle.
	{
		missing, ok := find_one_missing_int([]int{1, 2, 4, 5})
		testing.expect(
			t,
			ok && missing == 3,
			fmt.tprintf("got %v, ok=%v, want (3, true)", missing, ok),
		)
	}
	// Missing at start boundary.
	{
		missing, ok := find_one_missing_int([]int{1, 3})
		testing.expect(
			t,
			ok && missing == 2,
			fmt.tprintf("got %v, ok=%v, want (2, true)", missing, ok),
		)
	}
	// Missing at end boundary.
	{
		missing, ok := find_one_missing_int([]int{1, 2, 4})
		testing.expect(
			t,
			ok && missing == 3,
			fmt.tprintf("got %v, ok=%v, want (3, true)", missing, ok),
		)
	}
	// Single element - too short.
	{
		_, ok := find_one_missing_int([]int{1})
		testing.expect(t, !ok, "single element should return ok=false")
	}
	// No missing element - complete sequence.
	{
		_, ok := find_one_missing_int([]int{1, 2, 3})
		testing.expect(t, !ok, "no missing element must return ok=false")
	}
	// Complete consecutive sequence, no gap.
	{
		_, ok := find_one_missing_int([]int{2, 3, 4, 5})
		testing.expect(t, !ok, "complete sequence must return ok=false")
	}
	// Large slice, missing in first half.
	{
		n := 1000
		s := make([]int, n - 1)
		defer delete(s)
		j := 0
		for i in 0 ..< n {
			if i == 500 {continue}
			s[j] = i
			j += 1
		}
		missing, ok := find_one_missing_int(s)
		testing.expect(
			t,
			ok && missing == 500,
			fmt.tprintf("got %v, ok=%v, want (500, true)", missing, ok),
		)
	}
	// Large slice, missing in second half.
	{
		n := 1000
		s := make([]int, n - 1)
		defer delete(s)
		j := 0
		for i in 0 ..< n {
			if i == 700 {continue}
			s[j] = i
			j += 1
		}
		missing, ok := find_one_missing_int(s)
		testing.expect(
			t,
			ok && missing == 700,
			fmt.tprintf("got %v, ok=%v, want (700, true)", missing, ok),
		)
	}
	// Negative start.
	{
		missing, ok := find_one_missing_int([]int{-5, -4, -3, -1})
		testing.expect(
			t,
			ok && missing == -2,
			fmt.tprintf("got %v, ok=%v, want (-2, true)", missing, ok),
		)
	}
}

@(test)
test_move_in_slice :: proc(t: ^testing.T) {
	a := []int{0, 1, 2, 3, 4}
	move_in_slice_to(a, 4, 0)
	testing.expect(
		t,
		slice.equal(a, []int{1, 2, 3, 4, 0}),
		fmt.tprintf("move_in_slice_to: got %v", a),
	)

	b := []int{0, 1, 2, 3, 4}
	move_in_slice(b, 0, 2)
	testing.expect(
		t,
		slice.equal(b, []int{1, 2, 0, 3, 4}),
		fmt.tprintf("move_in_slice: got %v", b),
	)

	c := []int{0, 1, 2, 3, 4}
	move_in_slice_circular(c, 0, -1)
	testing.expect(
		t,
		slice.equal(c, []int{1, 2, 3, 4, 0}),
		fmt.tprintf("move_in_slice_circular: got %v", c),
	)
}
