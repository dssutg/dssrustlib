package utils

import "core:fmt"
import "core:mem"
import "core:slice"
import "core:strings"
import "core:testing"
import "core:time"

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

@(test)
test_compare_sem_ver :: proc(t: ^testing.T) {
	cases := []struct {
		a, b: []int,
		want: int,
	}{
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
	}{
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
		ok := len(got) == len(tc.want)
		if ok {
			for i in 0..<len(got) {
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
		delete(got)
	}
}

@(test)
test_fuzzy_search :: proc(t: ^testing.T) {
	Item :: struct {
		name: string,
		id:   int,
	}

	identity :: proc(s: string) -> string {
		return s
	}

	get_name :: proc(it: Item) -> string {
		return it.name
	}

	items := []Item{
		{"Apple", 1},
		{"Banana", 2},
		{"Avocado", 3},
		{"Cherry", 4},
	}

	// Empty query returns a clone of the whole array.
	all := fuzzy_search("", items, identity, get_name)
	defer delete(all)
	testing.expect(t, len(all) == len(items), fmt.tprintf("empty query: got %d items, want %d", len(all), len(items)))

	// Exact substring match wins (identity clean is case-sensitive).
	res := fuzzy_search("Apple", items, identity, get_name)
	defer delete(res)
	testing.expect(t, len(res) == 1 && res[0].name == "Apple", fmt.tprintf("got %v", res))

	// Fuzzy subsequence match.
	res2 := fuzzy_search("vco", items, identity, get_name)
	defer delete(res2)
	testing.expect(t, len(res2) == 1 && res2[0].name == "Avocado", fmt.tprintf("got %v", res2))

	// No matches.
	res3 := fuzzy_search("zzz", items, identity, get_name)
	defer delete(res3)
	testing.expect(t, len(res3) == 0, fmt.tprintf("got %v", res3))
}

@(test)
test_get_slice_with_unique_elements :: proc(t: ^testing.T) {
	got := get_slice_with_unique_elements([]int{3, 1, 3, 2, 1})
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
		input:       []string,
		want_len:    int,
		want_backing: []string,
	}{
		{[]string{"", "", ""}, 0, []string{"", "", ""}},
		{[]string{}, 0, []string{}},
		{[]string{"", "", "a"}, 1, []string{"a", "", ""}},
		{[]string{"", "a", "b"}, 2, []string{"a", "b", ""}},
		{[]string{"a", "b", "c"}, 3, []string{"a", "b", "c"}},
		{[]string{"a", "", "", "b", "c"}, 3, []string{"a", "b", "c", "", ""}},
	}

	for tc in cases {
		orig := slice.clone(tc.input)
		defer delete(orig)
		got := squeeze_slice(orig)
		testing.expect(t, len(got) == tc.want_len, fmt.tprintf("len(got) = %d, want %d", len(got), tc.want_len))
		testing.expect(t, slice.equal(orig, tc.want_backing), fmt.tprintf("orig = %v, want %v", orig, tc.want_backing))
	}

	testing.expect(t, !slice_every([]int{11, 22, 33}, proc(x: int) -> bool { return x < 0 }), "slice_every must return false (< 0)")
	testing.expect(t, slice_every([]int{11, 22, 33}, proc(x: int) -> bool { return x >= 0 }), "slice_every must return true (>= 0)")
	testing.expect(t, slice_every([]int{}, proc(x: int) -> bool { return x >= 0 }), "slice_every must return true for empty arrays")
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
	doubled := map_slice([]int{1, 2, 3}, proc(x: int) -> int { return x * 2 })
	defer delete(doubled)
	testing.expect(t, slice.equal(doubled, []int{2, 4, 6}), fmt.tprintf("got %v", doubled))

	strs := map_int_slice_to_string([]int{1, 20, 300})
	defer delete(strs)
	testing.expect(t, len(strs) == 3 && strs[0] == "1" && strs[1] == "20" && strs[2] == "300", fmt.tprintf("got %v", strs))
	for s in strs {
		delete(s)
	}

	strs2 := map_to_string_slice([]int{1, 2, 3})
	defer delete(strs2)
	testing.expect(t, len(strs2) == 3 && strs2[0] == "1" && strs2[2] == "3", fmt.tprintf("got %v", strs2))
	for s in strs2 {
		delete(s)
	}

	joined := join_slice_to_string([]int{1, 2, 3}, ", ")
	defer delete(joined)
	testing.expect(t, joined == "1, 2, 3", fmt.tprintf("got %q", joined))

	joined_empty := join_slice_to_string([]int{}, ",")
	defer delete(joined_empty)
	testing.expect(t, joined_empty == "", "empty join")
}

@(test)
test_find_one_missing_int :: proc(t: ^testing.T) {
	missing, ok := find_one_missing_int([]int{1, 2, 3, 4, 6})
	testing.expect(t, ok && missing == 5, fmt.tprintf("got (%d, %v)", missing, ok))

	missing2, ok2 := find_one_missing_int([]int{0, 2})
	testing.expect(t, ok2 && missing2 == 1, fmt.tprintf("got (%d, %v)", missing2, ok2))

	_, ok3 := find_one_missing_int([]int{1, 2, 3})
	testing.expect(t, !ok3, "no missing element must return ok=false")

	_, ok4 := find_one_missing_int([]int{1})
	testing.expect(t, !ok4, "too short slice must return ok=false")
}

@(test)
test_move_in_slice :: proc(t: ^testing.T) {
	a := []int{0, 1, 2, 3, 4}
	move_in_slice_to(a, 4, 0)
	testing.expect(t, slice.equal(a, []int{1, 2, 3, 4, 0}), fmt.tprintf("move_in_slice_to: got %v", a))

	b := []int{0, 1, 2, 3, 4}
	move_in_slice(b, 0, 2)
	testing.expect(t, slice.equal(b, []int{1, 2, 0, 3, 4}), fmt.tprintf("move_in_slice: got %v", b))

	c := []int{0, 1, 2, 3, 4}
	move_in_slice_circular(c, 0, -1)
	testing.expect(t, slice.equal(c, []int{1, 2, 3, 4, 0}), fmt.tprintf("move_in_slice_circular: got %v", c))
}

@(test)
test_capitalize_string :: proc(t: ^testing.T) {
	got := capitalize_string("hello")
	defer delete(got)
	testing.expect(t, got == "Hello", fmt.tprintf("got %q", got))

	got2 := capitalize_string("")
	defer delete(got2)
	testing.expect(t, got2 == "", "empty string")
}

@(test)
test_uncapitalize_string :: proc(t: ^testing.T) {
	got := uncapitalize_string("Hello")
	defer delete(got)
	testing.expect(t, got == "hello", fmt.tprintf("got %q", got))
}

@(test)
test_string_whitespace_checks :: proc(t: ^testing.T) {
	testing.expect(t, string_has_leading_whitespace("  x"), "leading ws")
	testing.expect(t, !string_has_leading_whitespace("x "), "no leading ws")
	testing.expect(t, !string_has_leading_whitespace(""), "empty")

	testing.expect(t, string_has_trailing_whitespace("x "), "trailing ws")
	testing.expect(t, !string_has_trailing_whitespace(" x"), "no trailing ws")

	testing.expect(t, string_has_whitespace("a b"), "has ws")
	testing.expect(t, !string_has_whitespace("ab"), "no ws")
}

@(test)
test_string_contains_fold :: proc(t: ^testing.T) {
	testing.expect(t, string_contains_fold("Hello World", "WORLD"), "fold contains")
	testing.expect(t, string_contains_fold("Hello", ""), "empty substr")
	testing.expect(t, !string_contains_fold("hello", "world"), "no match")
}

@(test)
test_win1251_round_trip :: proc(t: ^testing.T) {
	// UTF-8 "Привет" -> Windows-1251 bytes.
	got := utf8_to_win1251_soft("Привет")
	defer delete(got)
	want := []byte{0xCF, 0xF0, 0xE8, 0xE2, 0xE5, 0xF2}
	testing.expect(t, slice.equal(got, want), fmt.tprintf("got %v, want %v", got, want))

	// ASCII passes through.
	ascii := utf8_to_win1251_soft("Hello")
	defer delete(ascii)
	testing.expect(t, slice.equal(ascii, []byte{'H', 'e', 'l', 'l', 'o'}), fmt.tprintf("got %v", ascii))

	// Characters without a mapping are ignored.
	ignored := utf8_to_win1251_soft("日本語")
	defer delete(ignored)
	testing.expect(t, len(ignored) == 0, fmt.tprintf("got %v", ignored))

	// Round trip.
	back := win1251_to_string_soft(got)
	defer delete(back)
	testing.expect(t, back == "Привет", fmt.tprintf("got %q", back))

	// NUL-terminated input stops at the first NUL.
	terminated := win1251_to_string_soft([]byte{'A', 'B', 0, 0xCF})
	defer delete(terminated)
	testing.expect(t, terminated == "AB", fmt.tprintf("got %q", terminated))
}

@(test)
test_trim_string_to_rune_count :: proc(t: ^testing.T) {
	testing.expect(t, trim_string_to_rune_count("Привет мир", 4) == "Прив", "rune truncation")
	testing.expect(t, trim_string_to_rune_count("hello", 10) == "hello", "no truncation")
	testing.expect(t, trim_string_to_rune_count("hello", 0) == "", "zero limit")
	testing.expect(t, trim_string_to_rune_count("hello", -1) == "", "negative limit")
}

@(test)
test_string_collapse_spaces :: proc(t: ^testing.T) {
	got := string_collapse_spaces("  a  b   c ")
	defer delete(got)
	testing.expect(t, got == "a b c", fmt.tprintf("got %q", got))

	// Already clean: no allocation, the original slice is returned.
	s := "a b c"
	got2 := string_collapse_spaces(s)
	testing.expect(t, got2 == "a b c", fmt.tprintf("got %q", got2))
}

@(test)
test_string_has_only_non_consecutive_ascii_spaces :: proc(t: ^testing.T) {
	testing.expect(t, string_has_only_non_consecutive_ascii_spaces("a b"), "single spaces ok")
	testing.expect(t, string_has_only_non_consecutive_ascii_spaces("ab"), "no whitespace ok")
	testing.expect(t, !string_has_only_non_consecutive_ascii_spaces("a  b"), "consecutive spaces")
	testing.expect(t, !string_has_only_non_consecutive_ascii_spaces("a\tb"), "tab")
}

@(test)
test_truncate_string_bytes :: proc(t: ^testing.T) {
	// "Привет" is 6 bytes: П(2) р(2) и(2) ... 5 bytes cuts inside a rune.
	got := truncate_string_bytes("Привет", 5)
	testing.expect(t, got == "Пр", fmt.tprintf("got %q", got))

	testing.expect(t, truncate_string_bytes("hello", 10) == "hello", "within limit")
	testing.expect(t, truncate_string_bytes("hello", 0) == "", "zero limit")
}

@(test)
test_is_ascii_control :: proc(t: ^testing.T) {
	testing.expect(t, is_ascii_control(u8(0x1F)), "0x1F is control")
	testing.expect(t, is_ascii_control(u8(0x7F)), "0x7F is control")
	testing.expect(t, !is_ascii_control(u8('A')), "'A' is not control")
	testing.expect(t, is_ascii_control(rune('\n')), "'\\n' is control")
	testing.expect(t, !is_ascii_control(rune('z')), "'z' is not control")
}

@(test)
test_split_to_slice :: proc(t: ^testing.T) {
	parts := make([]string, 3)
	defer delete(parts)
	n := split_to_slice(parts, "a,b,c,d", ",")
	testing.expect(t, n == 4, fmt.tprintf("n = %d, want 4", n))
	testing.expect(t, parts[0] == "a" && parts[1] == "b" && parts[2] == "c", fmt.tprintf("parts = %v", parts))
}

@(test)
test_get_split_part :: proc(t: ^testing.T) {
	part, ok := get_split_part("a,b,c", ",", 1)
	testing.expect(t, ok && part == "b", fmt.tprintf("got (%q, %v)", part, ok))

	part2, ok2 := get_split_part("a,b,c", ",", 5)
	testing.expect(t, !ok2 && part2 == "", fmt.tprintf("got (%q, %v)", part2, ok2))
}

@(test)
test_string_prefix_suffix_fold :: proc(t: ^testing.T) {
	testing.expect(t, string_has_prefix_fold("HelloWorld", "hello"), "prefix fold")
	testing.expect(t, string_has_suffix_fold("HelloWorld", "WORLD"), "suffix fold")

	testing.expect(t, string_trim_prefix_fold("HelloWorld", "hello") == "World", "trim prefix fold")
	testing.expect(t, string_trim_suffix_fold("HelloWorld", "world") == "Hello", "trim suffix fold")
	testing.expect(t, string_trim_prefix_fold("Hello", "zzz") == "Hello", "no trim")
}

@(test)
test_vector2f_basic :: proc(t: ^testing.T) {
	a := new_vector2f(1, 2)
	b := new_vector2f(3, 4)

	testing.expect(t, vector2f_is_zero(new_zero_vector2f()), "zero vector")
	testing.expect(t, vector2f_is_nan(new_nan_vector2f()), "NaN vector")
	testing.expect(t, !vector2f_is_nan(a), "not NaN")

	testing.expect(t, nearly_equal(vector2f_add(a, b).x, 4, 1e-9) && nearly_equal(vector2f_add(a, b).y, 6, 1e-9), "add")
	testing.expect(t, nearly_equal(vector2f_sub(a, b).x, -2, 1e-9) && nearly_equal(vector2f_sub(a, b).y, -2, 1e-9), "sub")
	testing.expect(t, nearly_equal(vector2f_mul(a, b).x, 3, 1e-9) && nearly_equal(vector2f_mul(a, b).y, 8, 1e-9), "mul")
	testing.expect(t, nearly_equal(vector2f_mul_n(a, 3).x, 3, 1e-9) && nearly_equal(vector2f_mul_n(a, 3).y, 6, 1e-9), "mul_n")
	testing.expect(t, nearly_equal(vector2f_neg(a).x, -1, 1e-9) && nearly_equal(vector2f_neg(a).y, -2, 1e-9), "neg")

	testing.expect(t, nearly_equal(vector2f_length(new_vector2f(3, 4)), 5, 1e-9), "length")
	testing.expect(t, nearly_equal(vector2f_sqrlen(new_vector2f(3, 4)), 25, 1e-9), "sqrlen")
	testing.expect(t, nearly_equal(vector2f_dot(a, b), 11, 1e-9), "dot")
	testing.expect(t, nearly_equal(vector2f_cross(new_vector2f(1, 0), new_vector2f(0, 1)), 1, 1e-9), "cross")

	unit := vector2f_unit(new_vector2f(3, 0))
	testing.expect(t, nearly_equal(unit.x, 1, 1e-9) && nearly_equal(unit.y, 0, 1e-9), "unit")
	testing.expect(t, vector2f_is_nan(vector2f_unit(new_zero_vector2f())), "unit of zero is NaN")

	testing.expect(t, nearly_equal(vector2f_distance_to(new_zero_vector2f(), new_vector2f(3, 4)), 5, 1e-9), "distance")
	testing.expect(t, nearly_equal(vector2f_polar_angle(new_vector2f(1, 0)), 0, 1e-9), "polar angle")

	radius, radians := vector2f_polar(new_vector2f(3, 4))
	testing.expect(t, nearly_equal(radius, 5, 1e-9) && nearly_equal(radians, 0.9272952180016123, 1e-9), "polar")

	testing.expect(t, nearly_equal(vector2f_angle_between(new_vector2f(1, 0), new_vector2f(0, 1)), 1.5707963267948966, 1e-9), "angle between")
	testing.expect(t, math_is_nan(vector2f_angle_between(new_zero_vector2f(), new_vector2f(1, 0))), "angle between zero -> NaN")
}

@(test)
test_vector2f_transforms :: proc(t: ^testing.T) {
	lerp := vector2f_lerp(new_zero_vector2f(), new_vector2f(10, 0), 0.5)
	testing.expect(t, nearly_equal(lerp.x, 5, 1e-9) && nearly_equal(lerp.y, 0, 1e-9), "lerp")

	rot := vector2f_rotate(new_vector2f(1, 0), 1.5707963267948966)
	testing.expect(t, nearly_equal(rot.x, 0, 1e-9) && nearly_equal(rot.y, 1, 1e-9), "rotate")

	rot_around := vector2f_rotate_around(new_vector2f(1, 0), new_zero_vector2f(), 1.5707963267948966)
	testing.expect(t, nearly_equal(rot_around.x, 0, 1e-9) && nearly_equal(rot_around.y, 1, 1e-9), "rotate around")

	clamped := vector2f_clamp_length(new_vector2f(3, 4), 2)
	testing.expect(t, nearly_equal(vector2f_length(clamped), 2, 1e-9), "clamp length")

	proj := vector2f_project(new_vector2f(1, 1), new_vector2f(1, 0))
	testing.expect(t, nearly_equal(proj.x, 1, 1e-9) && nearly_equal(proj.y, 0, 1e-9), "project")
	testing.expect(t, vector2f_is_nan(vector2f_project(new_vector2f(1, 1), new_zero_vector2f())), "project onto zero -> NaN")

	refl := vector2f_reflect(new_vector2f(1, -1), new_vector2f(0, 1))
	testing.expect(t, nearly_equal(refl.x, 1, 1e-9) && nearly_equal(refl.y, 1, 1e-9), "reflect")

	normal := vector2f_normal(new_vector2f(1, 2))
	testing.expect(t, nearly_equal(normal.x, -2, 1e-9) && nearly_equal(normal.y, 1, 1e-9), "normal")

	abs := vector2f_abs(new_vector2f(-1, -2))
	testing.expect(t, nearly_equal(abs.x, 1, 1e-9) && nearly_equal(abs.y, 2, 1e-9), "abs")

	sgn := vector2f_sign(new_vector2f(-3, 3))
	testing.expect(t, nearly_equal(sgn.x, -1, 1e-9) && nearly_equal(sgn.y, 1, 1e-9), "sign")

	testing.expect(t, nearly_equal(vector2f_min_component(new_vector2f(2, 5)), 2, 1e-9), "min component")
	testing.expect(t, nearly_equal(vector2f_max_component(new_vector2f(2, 5)), 5, 1e-9), "max component")
	testing.expect(t, nearly_equal(vector2f_aspect(new_vector2f(4, 2)), 2, 1e-9), "aspect")

	testing.expect(t, math_is_nan(vector2f_aspect(new_vector2f(1, 0))), "aspect of zero -> NaN")

	from_radians := new_vector2f_from_radians(0)
	testing.expect(t, nearly_equal(from_radians.x, 1, 1e-9) && nearly_equal(from_radians.y, 0, 1e-9), "from radians")

	s := vector2f_to_string(new_vector2f(1.5, -2))
	defer delete(s)
	testing.expect(t, s == "Vector2f{1.5, -2}", fmt.tprintf("got %q", s))
}

@(test)
test_vector2f_rounding :: proc(t: ^testing.T) {
	tr := vector2f_trunc(new_vector2f(1.7, -1.7))
	testing.expect(t, nearly_equal(tr.x, 1, 1e-9) && nearly_equal(tr.y, -1, 1e-9), "trunc")

	fl := vector2f_floor(new_vector2f(1.7, -1.7))
	testing.expect(t, nearly_equal(fl.x, 1, 1e-9) && nearly_equal(fl.y, -2, 1e-9), "floor")

	rd := vector2f_round(new_vector2f(1.5, -1.5))
	testing.expect(t, nearly_equal(rd.x, 2, 1e-9) && nearly_equal(rd.y, -2, 1e-9), "round")

	ce := vector2f_ceil(new_vector2f(1.2, -1.2))
	testing.expect(t, nearly_equal(ce.x, 2, 1e-9) && nearly_equal(ce.y, -1, 1e-9), "ceil")

	sn := vector2f_snapped_round(new_vector2f(2.3, 1.9), new_vector2f(0.5, 0.5))
	testing.expect(t, nearly_equal(sn.x, 2.5, 1e-9) && nearly_equal(sn.y, 2.0, 1e-9), "snapped round")

	sf := vector2f_snapped_floor(new_vector2f(2.3, 1.9), new_vector2f(0.5, 0.5))
	testing.expect(t, nearly_equal(sf.x, 2.0, 1e-9) && nearly_equal(sf.y, 1.5, 1e-9), "snapped floor")

	sc := vector2f_snapped_ceil(new_vector2f(2.3, 1.9), new_vector2f(0.5, 0.5))
	testing.expect(t, nearly_equal(sc.x, 2.5, 1e-9) && nearly_equal(sc.y, 2.0, 1e-9), "snapped ceil")

	testing.expect(t, vector2f_is_nan(vector2f_snapped_round(new_vector2f(1, 1), new_vector2f(0, 1))), "snapped with zero -> NaN")
}

// math_is_nan reports whether the value is NaN.
math_is_nan :: proc(x: f64) -> bool {
	return x != x
}

// Counting_Allocator_Data tracks live allocations made through the
// counting allocator used by the allocator-parameter tests below.
Counting_Allocator_Data :: struct {
	live:  int,
	total: int,
}

// counting_allocator_proc is a minimal allocator that counts how many
// allocations are live at any moment. It is backed by context.allocator.
counting_allocator_proc :: proc(
	data: rawptr,
	mode: mem.Allocator_Mode,
	size, alignment: int,
	old_mem: rawptr,
	old_size: int,
	loc := #caller_location,
) -> (result: []byte, err: mem.Allocator_Error) {
	cd := cast(^Counting_Allocator_Data)data
	switch mode {
	case .Alloc, .Alloc_Non_Zeroed:
		res, e := mem.alloc(size, alignment)
		if e == .None {
			cd.total += 1
			cd.live += 1
		}
		return mem.byte_slice(res, size), e
	case .Free:
		mem.free(old_mem)
		cd.live -= 1
		return nil, .None
	case .Resize, .Resize_Non_Zeroed:
		p, _ := mem.resize(old_mem, old_size, size, alignment)
		return mem.byte_slice(p, size), .None
	case .Query_Info:
		return nil, .None
	case .Free_All:
		return nil, .None
	case .Query_Features:
		return nil, .None
	}
	return nil, .None
}

@(test)
test_allocator_parameter_respected :: proc(t: ^testing.T) {
	cd := Counting_Allocator_Data{}
	alloc := mem.Allocator{procedure = counting_allocator_proc, data = &cd}

	// itoa must allocate the returned string with the given allocator.
	s := itoa(123, alloc)
	testing.expect(t, s == "123", fmt.tprintf("itoa got %q", s))
	testing.expect(t, cd.live == 1 && cd.total == 1, fmt.tprintf("itoa: expected 1 live/1 total, got %d/%d", cd.live, cd.total))
	delete(s, alloc)
	testing.expect(t, cd.live == 0, fmt.tprintf("itoa: expected 0 live after delete, got %d", cd.live))

	// Reset counters before the strftime section.
	cd.total = 0

	// strftime must use the allocator for its internal buffer and the result.
	edt := Timezone{name = "EDT", offset = -4 * 60 * 60}
	f := strftime("%Y-%m-%d %z", time.unix(0, 0), edt, alloc)
	testing.expect(t, f == "1970-01-01 -0400", fmt.tprintf("strftime got %q", f))
	testing.expect(t, cd.live == 1 && cd.total == 2, fmt.tprintf("strftime: expected 1 live/2 total, got %d/%d", cd.live, cd.total))
	delete(f, alloc)
	testing.expect(t, cd.live == 0, fmt.tprintf("strftime: expected 0 live after delete, got %d", cd.live))
}

@(test)
test_allocator_parameter_map_and_slice :: proc(t: ^testing.T) {
	cd := Counting_Allocator_Data{}
	alloc := mem.Allocator{procedure = counting_allocator_proc, data = &cd}

	// map_int_slice_to_string threads the allocator to both the result slice
	// and each itoa string inside it.
	strs := map_int_slice_to_string([]int{1, 20, 300}, alloc)
	testing.expect(t, strs[0] == "1" && strs[1] == "20" && strs[2] == "300", "map_int_slice_to_string values")
	testing.expect(t, cd.live == 4 && cd.total == 4, fmt.tprintf("map_int_slice_to_string: expected 4 live/4 total, got %d/%d", cd.live, cd.total))
	for str in strs {
		delete(str, alloc)
	}
	delete(strs, alloc)
	testing.expect(t, cd.live == 0, fmt.tprintf("map_int_slice_to_string: expected 0 live after cleanup, got %d", cd.live))

	// bcd_to_string_be with a custom allocator.
	buf := make([]byte, 2, alloc)
	buf[0] = 0x12
	buf[1] = 0x34
	bcd := bcd_to_string_be(buf, alloc)
	testing.expect(t, bcd == "1234", fmt.tprintf("bcd got %q", bcd))
	// 2 live allocations: buf and the returned string; the internal builder
	// is freed by builder_destroy.
	testing.expect(t, cd.live == 2, fmt.tprintf("bcd: expected 2 live allocations, got %d", cd.live))
	delete(bcd, alloc)
	delete(buf, alloc)
	testing.expect(t, cd.live == 0, fmt.tprintf("bcd: expected 0 live after delete, got %d", cd.live))
}



