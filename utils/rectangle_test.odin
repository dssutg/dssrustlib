package utils

import "core:fmt"
import "core:math"
import "core:strings"
import "core:testing"

@(test)
test_rectangle_identity :: proc(t: ^testing.T) {
	r := rectangle_get_identity(f32)
	testing.expect(t, r == Rectangle(f32){0, 0, 1, 1}, fmt.tprintf("identity = %v", r))
}

@(test)
test_rectangle_area :: proc(t: ^testing.T) {
	cases := []struct {
		r:    Rectangle(f32),
		want: f32,
	} {
		{Rectangle(f32){0, 0, 10, 5}, 50},
		{Rectangle(f32){0, 0, 1, 1}, 1},
		{Rectangle(f32){0, 0, 0, 0}, 0},
		{Rectangle(f32){-2, -3, 4, 6}, 24},
	}

	for tc in cases {
		got := rectangle_area(tc.r)
		testing.expect(
			t,
			got == tc.want,
			fmt.tprintf("rectangle_area(%v) = %v, want %v", tc.r, got, tc.want),
		)
	}
}

@(test)
test_rectangle_perimeter :: proc(t: ^testing.T) {
	cases := []struct {
		r:    Rectangle(f32),
		want: f32,
	} {
		{Rectangle(f32){0, 0, 10, 5}, 30},
		{Rectangle(f32){0, 0, 3, 4}, 14},
		{Rectangle(f32){0, 0, 1, 1}, 4},
	}

	for tc in cases {
		got := rectangle_perimeter(tc.r)
		testing.expect(
			t,
			got == tc.want,
			fmt.tprintf("rectangle_perimeter(%v) = %v, want %v", tc.r, got, tc.want),
		)
	}
}

@(test)
test_rectangle_points :: proc(t: ^testing.T) {
	r := Rectangle(f32){2, 3, 10, 5}

	start := rectangle_get_start_point(r)
	testing.expect(t, start == Vector2f{2, 3}, fmt.tprintf("start = %v", start))

	start_excl := rectangle_get_start_point_excluding_start_boundary(r)
	testing.expect(t, start_excl == Vector2f{3, 4}, fmt.tprintf("start excl = %v", start_excl))

	end_pt := rectangle_get_end_point(r)
	testing.expect(t, end_pt == Vector2f{12, 8}, fmt.tprintf("end = %v", end_pt))

	end_excl := rectangle_get_end_point_excluding_end_boundary(r)
	testing.expect(t, end_excl == Vector2f{11, 7}, fmt.tprintf("end excl = %v", end_excl))
}

@(test)
test_rectangle_center :: proc(t: ^testing.T) {
	cases := []struct {
		r:    Rectangle(f32),
		want: Vector2f,
	} {
		{Rectangle(f32){0, 0, 10, 5}, Vector2f{5, 2.5}},
		{Rectangle(f32){0, 0, 4, 4}, Vector2f{2, 2}},
		{Rectangle(f32){-2, -3, 4, 6}, Vector2f{0, 0}},
	}

	for tc in cases {
		got := rectangle_center(tc.r)
		testing.expect(
			t,
			got == tc.want,
			fmt.tprintf("rectangle_center(%v) = %v, want %v", tc.r, got, tc.want),
		)
	}
}

@(test)
test_rectangle_hypot :: proc(t: ^testing.T) {
	r := Rectangle(f32){0, 0, 3, 4}
	got := rectangle_hypot(r)
	want := math.hypot(f32(3), f32(4))
	testing.expect(t, got == want, fmt.tprintf("rectangle_hypot = %v, want %v", got, want))
}

@(test)
test_rectangle_to_string :: proc(t: ^testing.T) {
	r := Rectangle(f32){1, 2, 3, 4}
	s := rectangle_to_string(r)
	defer delete(s)
	testing.expect(t, strings.contains(s, "Rectangle"), fmt.tprintf("to_string = %q", s))
	testing.expect(t, strings.contains(s, "1"), "to_string should contain x")
	testing.expect(t, strings.contains(s, "2"), "to_string should contain y")
}

@(test)
test_rectangle_equals :: proc(t: ^testing.T) {
	a := Rectangle(f32){1, 2, 3, 4}
	b := Rectangle(f32){1, 2, 3, 4}
	c := Rectangle(f32){1, 2, 3, 5}

	testing.expect(t, rectangle_equals(a, b), "equal rectangles")
	testing.expect(t, !rectangle_equals(a, c), "unequal rectangles")
	testing.expect(
		t,
		rectangle_equals(Rectangle(f32){0, 0, 0, 0}, Rectangle(f32){0, 0, 0, 0}),
		"zero rectangles equal",
	)
}

@(test)
test_rectangle_contains_point :: proc(t: ^testing.T) {
	r := Rectangle(f32){0, 0, 10, 5}

	testing.expect(t, rectangle_contains_point(r, Vector2f{0, 0}), "top-left inclusive")
	testing.expect(t, rectangle_contains_point(r, Vector2f{5, 2.5}), "interior point")
	testing.expect(t, rectangle_contains_point(r, Vector2f{9.9, 4.9}), "near bottom-right")

	testing.expect(t, !rectangle_contains_point(r, Vector2f{10, 0}), "right boundary exclusive")
	testing.expect(t, !rectangle_contains_point(r, Vector2f{0, 5}), "bottom boundary exclusive")
	testing.expect(t, !rectangle_contains_point(r, Vector2f{-1, 0}), "outside left")
	testing.expect(t, !rectangle_contains_point(r, Vector2f{0, -1}), "outside top")
	testing.expect(t, !rectangle_contains_point(r, Vector2f{100, 100}), "far outside")

	r2 := Rectangle(f32){2, 3, 5, 5}
	testing.expect(t, rectangle_contains_point(r2, Vector2f{2, 3}), "shifted top-left inclusive")
	testing.expect(
		t,
		!rectangle_contains_point(r2, Vector2f{7, 8}),
		"shifted bottom-right exclusive",
	)
}

@(test)
test_rectangle_contains :: proc(t: ^testing.T) {
	r := Rectangle(f32){0, 0, 10, 10}

	inner := Rectangle(f32){2, 2, 3, 3}
	testing.expect(t, rectangle_contains_rect(r, inner), "contains inner")

	equal := Rectangle(f32){0, 0, 10, 10}
	testing.expect(t, rectangle_contains_rect(r, equal), "contains equal")

	too_big := Rectangle(f32){0, 0, 20, 20}
	testing.expect(t, !rectangle_contains_rect(r, too_big), "does not contain bigger")

	partial := Rectangle(f32){5, 5, 10, 10}
	testing.expect(t, !rectangle_contains_rect(r, partial), "does not contain partial overlap")

	testing.expect(t, rectangle_contains_rect(r, Rectangle(f32){0, 0, 0, 0}), "contains zero-size")
}

@(test)
test_rectangle_intersects :: proc(t: ^testing.T) {
	r := Rectangle(f32){0, 0, 10, 10}

	overlapping := Rectangle(f32){5, 5, 10, 10}
	testing.expect(t, rectangle_intersects(r, overlapping), "overlapping")

	contained := Rectangle(f32){2, 2, 3, 3}
	testing.expect(t, rectangle_intersects(r, contained), "contained intersects")

	touching_edge := Rectangle(f32){10, 0, 5, 5}
	testing.expect(t, rectangle_intersects(r, touching_edge), "touching at edge")

	disjoint := Rectangle(f32){20, 20, 5, 5}
	testing.expect(t, !rectangle_intersects(r, disjoint), "disjoint")

	touching_corner := Rectangle(f32){10, 10, 5, 5}
	testing.expect(t, rectangle_intersects(r, touching_corner), "touching at corner")

	inside := Rectangle(f32){3, 3, 4, 4}
	testing.expect(t, rectangle_intersects(r, inside), "fully inside")

	// Symmetry.
	testing.expect(t, rectangle_intersects(overlapping, r), "symmetric overlap")
	testing.expect(t, !rectangle_intersects(disjoint, r), "symmetric disjoint")
}

@(test)
test_rectangle_generic_types :: proc(t: ^testing.T) {
	ri := Rectangle(f32){0, 0, 10, 5}
	testing.expect(t, rectangle_area(ri) == 50, "int area")

	rf := Rectangle(f32){0.5, 0.5, 2.0, 3.0}
	testing.expect(t, rectangle_area(rf) == 6, "float area")
}

@(test)
test_rectangle_negative_coords :: proc(t: ^testing.T) {
	r := Rectangle(f32){-5, -5, 10, 10}
	testing.expect(t, rectangle_area(r) == 100, "area with negative coords")
	testing.expect(t, rectangle_contains_point(r, Vector2f{0, 0}), "origin inside")
	testing.expect(t, !rectangle_contains_point(r, Vector2f{-6, 0}), "outside left")
	testing.expect(
		t,
		rectangle_equals(r, Rectangle(f32){-5, -5, 10, 10}),
		"equals with negative coords",
	)
}

@(test)
test_rectangle_unit_square :: proc(t: ^testing.T) {
	r := Rectangle(f32){0, 0, 1, 1}
	testing.expect(t, rectangle_area(r) == 1, "unit area")
	testing.expect(t, rectangle_perimeter(r) == 4, "unit perimeter")
	testing.expect(t, rectangle_contains_point(r, Vector2f{0, 0}), "unit contains origin")
	testing.expect(t, !rectangle_contains_point(r, Vector2f{1, 0}), "unit right exclusive")
	testing.expect(t, !rectangle_contains_point(r, Vector2f{0, 1}), "unit bottom exclusive")
	testing.expect(t, rectangle_contains_point(r, Vector2f{0.5, 0.5}), "unit contains center")
}
