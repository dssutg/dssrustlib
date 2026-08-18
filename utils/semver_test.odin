package utils

import "core:fmt"
import "core:testing"

@(test)
test_compare_sem_ver :: proc(t: ^testing.T) {
	cases := []struct {
		a, b: []int,
		want: int,
	} {
		{[]int{1, 2, 3}, []int{1, 2, 4}, -1},
		{[]int{1, 2, 4}, []int{1, 2, 3}, 1},
		{[]int{1, 2, 3}, []int{1, 2, 3}, 0},
		{[]int{2}, []int{1, 9, 9}, 1},
		{[]int{1}, []int{2}, -1},
		{[]int{}, []int{0}, 0},
	}

	for tc in cases {
		got := compare_sem_ver(tc.a, tc.b)
		testing.expect(
			t,
			got == tc.want,
			fmt.tprintf("compare_sem_ver(%v, %v) = %d, want %d", tc.a, tc.b, got, tc.want),
		)
	}
}

@(test)
test_parse_sem_ver_string_for_sorting :: proc(t: ^testing.T) {
	cases := []struct {
		v:    string,
		want: []int,
	} {
		{"14", []int{14}},
		{"14.3", []int{14, 3}},
		{"14.3.1", []int{14, 3, 1}},
		{"12beta1", []int{12}},
		{"1_2", []int{1, 2}},
		{"1.x.3", []int{1, -1}},
		{"", []int{0}},
	}

	for tc in cases {
		got := parse_sem_ver_string_for_sorting(tc.v)
		defer delete(got)
		ok := len(got) == len(tc.want)
		if ok {
			for i in 0 ..< len(got) {
				if got[i] != tc.want[i] {
					ok = false
					break
				}
			}
		}
		testing.expect(
			t,
			ok,
			fmt.tprintf("parse_sem_ver_string_for_sorting(%q) = %v, want %v", tc.v, got, tc.want),
		)
	}
}
