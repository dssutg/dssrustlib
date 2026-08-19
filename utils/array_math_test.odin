package utils

import "core:fmt"
import "core:math"
import "core:math/linalg"
import "core:slice"
import "core:strings"
import "core:testing"

@(test)
test_chunk_slice :: proc(t: ^testing.T) {
	chunks := chunk_slice([]int{1, 2, 3, 4, 5, 6, 7}, 3)
	defer {
		for chunk in chunks {
			delete(chunk)
		}
		delete(chunks)
	}

	testing.expect(t, len(chunks) == 3, fmt.tprintf("len = %d, want 3", len(chunks)))
	testing.expect(
		t,
		slice.equal(chunks[0], []int{1, 2, 3}),
		fmt.tprintf("chunk0 = %v", chunks[0]),
	)
	testing.expect(
		t,
		slice.equal(chunks[1], []int{4, 5, 6}),
		fmt.tprintf("chunk1 = %v", chunks[1]),
	)
	testing.expect(t, slice.equal(chunks[2], []int{7}), fmt.tprintf("chunk2 = %v", chunks[2]))

	empty := chunk_slice([]int{}, 4)
	testing.expect(t, empty == nil, "empty slice should return nil")

	bad := chunk_slice([]int{1, 2, 3}, 0)
	testing.expect(t, bad == nil, "non-positive chunk size should return nil")
}

@(test)
test_get_string_slice_as_column_lines :: proc(t: ^testing.T) {
	lines := get_string_slice_as_column_lines([]string{"a", "bb"}, 1)
	defer {
		for line in lines {
			delete(line)
		}
		delete(lines)
	}

	testing.expect(t, len(lines) == 2, fmt.tprintf("len = %d, want 2", len(lines)))
	testing.expect(t, lines[0] == "  a   ", fmt.tprintf("line0 = %q", lines[0]))
	testing.expect(t, lines[1] == "  bb  ", fmt.tprintf("line1 = %q", lines[1]))

	lines2 := get_string_slice_as_column_lines([]string{}, 3)
	defer delete(lines2)
	testing.expect(t, len(lines2) == 0, "empty slice should produce empty lines")
}

@(test)
test_group_slice_by_property :: proc(t: ^testing.T) {
	Item :: struct {
		name:  string,
		group: string,
	}

	array := []Item{{"a", "x"}, {"b", "y"}, {"c", "x"}}

	groups := group_slice_by_property(array, proc(item: Item) -> string {return item.group})
	defer {
		for _, values in groups {
			delete(values)
		}
		delete(groups)
	}

	testing.expect(t, len(groups) == 2, fmt.tprintf("len = %d, want 2", len(groups)))
	x_group := groups["x"]
	y_group := groups["y"]
	testing.expect(t, len(x_group) == 2, fmt.tprintf("x group len = %d, want 2", len(x_group)))
	testing.expect(t, len(y_group) == 1, fmt.tprintf("y group len = %d, want 1", len(y_group)))
	testing.expect(t, x_group[0].name == "a" && x_group[1].name == "c", "x group order wrong")
	testing.expect(t, y_group[0].name == "b", "y group order wrong")
}

@(test)
test_group_slice_by_property_unique :: proc(t: ^testing.T) {
	Item :: struct {
		name:  string,
		group: string,
	}

	array := []Item{{"a", "x"}, {"b", "y"}, {"c", "x"}}

	groups := group_slice_by_property_unique(array, proc(item: Item) -> string {return item.group})
	defer delete(groups)

	testing.expect(t, len(groups) == 2, fmt.tprintf("len = %d, want 2", len(groups)))
	testing.expect(t, groups["x"].name == "c", fmt.tprintf("x = %v, want c", groups["x"]))
	testing.expect(t, groups["y"].name == "b", fmt.tprintf("y = %v, want b", groups["y"]))
}

@(test)
test_max_min_in_slice_mapped :: proc(t: ^testing.T) {
	array := []string{"aa", "bbbb", "ccc"}

	max, max_elem, max_idx, max_ok := max_in_slice_mapped(
		array,
		proc(elem: string, _: int) -> f64 {return f64(len(elem))},
	)
	testing.expect(
		t,
		max_ok && max == 4 && max_elem == "bbbb" && max_idx == 1,
		fmt.tprintf("got %v %q %d %v", max, max_elem, max_idx, max_ok),
	)

	min, min_elem, min_idx, min_ok := min_in_slice_mapped(
		array,
		proc(elem: string, _: int) -> f64 {return f64(len(elem))},
	)
	testing.expect(
		t,
		min_ok && min == 2 && min_elem == "aa" && min_idx == 0,
		fmt.tprintf("got %v %q %d %v", min, min_elem, min_idx, min_ok),
	)

	_, _, _, empty_ok := max_in_slice_mapped(
		[]string{},
		proc(elem: string, _: int) -> f64 {return 0},
	)
	testing.expect(t, !empty_ok, "mapped max of empty slice should be not ok")
}

@(test)
test_sum_average_median :: proc(t: ^testing.T) {
	sum := sum_slice([]int{1, 2, 3, 4})
	testing.expect(t, sum == 10, fmt.tprintf("sum = %d, want 10", sum))

	avg := average_slice([]int{1, 2, 3, 4})
	testing.expect(t, avg == 2.5, fmt.tprintf("avg = %v, want 2.5", avg))

	testing.expect(t, average_slice([]int{}) == 0, "avg of empty slice should be 0")

	median := median_in_sorted_slice([]int{1, 2, 3})
	testing.expect(t, median == 2, fmt.tprintf("median = %v", median))

	median2 := median_in_sorted_slice([]int{1, 2, 3, 4})
	testing.expect(t, median2 == 2.5, fmt.tprintf("median2 = %v", median2))
}

@(test)
test_mode_in_slice :: proc(t: ^testing.T) {
	modes := mode_in_slice([]int{1, 2, 2, 3, 3, 4})
	defer delete(modes)

	testing.expect(t, len(modes) == 2, fmt.tprintf("len = %d, want 2", len(modes)))
	testing.expect(t, modes[0] == 2 && modes[1] == 3, fmt.tprintf("modes = %v, want [2 3]", modes))

	empty := mode_in_slice([]int{})
	testing.expect(t, empty == nil, "mode of empty slice should be nil")

	unique := mode_in_slice([]int{5, 6, 7})
	defer delete(unique)
	testing.expect(t, len(unique) == 3, fmt.tprintf("all-unique len = %d, want 3", len(unique)))
}

@(test)
test_remove_duplicates_from_slice :: proc(t: ^testing.T) {
	Item :: struct {
		x: int,
		y: string,
	}

	array := []Item{{1, "a"}, {2, "b"}, {1, "a"}, {3, "c"}}

	unique := remove_duplicates_from_slice(array)
	defer delete(unique)

	testing.expect(t, len(unique) == 3, fmt.tprintf("len = %d, want 3", len(unique)))
	testing.expect(
		t,
		unique[0].x == 1 && unique[1].x == 2 && unique[2].x == 3,
		fmt.tprintf("unique = %v", unique),
	)
}

@(test)
test_normalize_radians :: proc(t: ^testing.T) {
	testing.expect(
		t,
		nearly_equal(normalize_radians(3 * math.PI), math.PI, 1e-12),
		"normalize 3PI",
	)
	testing.expect(
		t,
		nearly_equal(normalize_radians(-math.PI / 2), 3 * math.PI / 2, 1e-12),
		"normalize -PI/2",
	)
	testing.expect(t, nearly_equal(normalize_radians(0.0), 0, 1e-12), "normalize 0")
	testing.expect(t, normalize_radians(math.TAU) == 0, "normalize TAU")
}

@(test)
test_get_min_distance_between_radians :: proc(t: ^testing.T) {
	testing.expect(
		t,
		nearly_equal(get_min_distance_between_radians(0.0, math.PI), math.PI, 1e-12),
		"dist 0..PI",
	)
	testing.expect(
		t,
		nearly_equal(get_min_distance_between_radians(0.0, 3 * math.PI / 2), math.PI / 2, 1e-12),
		"dist 0..3PI/2",
	)
	testing.expect(t, get_min_distance_between_radians(0.0, 0.0) == 0, "dist 0..0")
	testing.expect(
		t,
		nearly_equal(get_min_distance_between_radians(-math.PI, math.PI), 0, 1e-12),
		"dist -PI..PI",
	)
}

@(test)
test_binomial :: proc(t: ^testing.T) {
	cases := []struct {
		n, k, want: int,
	}{{5, 2, 10}, {5, 0, 1}, {5, 5, 1}, {0, 0, 1}, {6, 3, 20}, {5, 6, 0}, {5, -1, 0}}

	for tc in cases {
		got := binomial(tc.n, tc.k)
		testing.expect(
			t,
			got == tc.want,
			fmt.tprintf("binomial(%d, %d) = %d, want %d", tc.n, tc.k, got, tc.want),
		)
	}
}

@(test)
test_calculate_square_size_fitting_container :: proc(t: ^testing.T) {
	size := calculate_square_size_fitting_container(100.0, 100.0, 4)
	testing.expect(t, size == 50, fmt.tprintf("100x100/4 = %v, want 50", size))

	size2 := calculate_square_size_fitting_container(100.0, 50.0, 4)
	testing.expect(t, size2 == 25, fmt.tprintf("100x50/4 = %v, want 25", size2))

	size3 := calculate_square_size_fitting_container(10.0, 10.0, 1)
	testing.expect(t, size3 == 10, fmt.tprintf("10x10/1 = %v, want 10", size3))
}

@(test)
test_round_to_power_of_two :: proc(t: ^testing.T) {
	cases := []struct {
		n, want: int,
	}{{5, 8}, {8, 8}, {1, 1}, {0, 0}, {-3, 0}, {1000, 1024}}

	for tc in cases {
		got := round_to_power_of_two(tc.n)
		testing.expect(
			t,
			got == tc.want,
			fmt.tprintf("round_to_power_of_two(%d) = %d, want %d", tc.n, got, tc.want),
		)
	}
}

@(test)
test_is_point_within_normalized_device_coordinates :: proc(t: ^testing.T) {
	testing.expect(t, is_point_within_ndc([3]f32{0.5, 0.5, 0.5}), "inside NDC")
	testing.expect(t, is_point_within_ndc([3]f32{1, 1, 1}), "on NDC boundary")
	testing.expect(t, !is_point_within_ndc([3]f32{1.1, 0, 0}), "outside NDC x")
	testing.expect(t, !is_point_within_ndc([3]f32{0, 0, -2}), "outside NDC z")
}

@(test)
test_vector2f_missing_methods :: proc(t: ^testing.T) {
	a := Vector2f{1, 1}
	b := Vector2f{1, 1 + 1e-12}
	testing.expect(t, vector_equals(a, b), "equals within tolerance")
	testing.expect(t, !vector_equals(a, Vector2f{1.1, 1}), "not equals outside tolerance")
	testing.expect(
		t,
		vector_is_zero_with_tolerance(Vector2f{1e-12, 1e-12}),
		"is zero within tolerance",
	)
	testing.expect(
		t,
		!vector_is_zero_with_tolerance(Vector2f{0.5, 0}),
		"not zero outside tolerance",
	)
	testing.expect(t, vector_is_unit(Vector2f{0, 1}), "is unit")
	testing.expect(t, !vector_is_unit(Vector2f{2, 0}), "not unit")

	scaled := vector_scale_to(Vector2f{0, 2}, 1)
	testing.expect(t, vector_equals(scaled, Vector2f{0, 1}), fmt.tprintf("scale_to = %v", scaled))

	testing.expect(t, vector_inside_radius(Vector2f{1, 1}, 2), "inside radius")
	testing.expect(t, !vector_inside_radius(Vector2f{3, 0}, 2), "outside radius")

	polar := vector2f_from_polar(0, 2)
	testing.expect(t, vector_equals(polar, Vector2f{2, 0}), fmt.tprintf("from_polar = %v", polar))

	dir := vector_random_direction(3, f32)
	testing.expect(t, vector_is_unit(dir, 1e-5), "random direction is unit")
}

@(test)
test_vector2f_get_intersection :: proc(t: ^testing.T) {
	pt, ok := vector2f_get_intersection(
		Vector2f{0, 0},
		Vector2f{2, 2},
		Vector2f{0, 2},
		Vector2f{2, 0},
	)
	testing.expect(t, ok, "intersection should be found")
	testing.expect(
		t,
		vector_equals(pt, Vector2f{1, 1}),
		fmt.tprintf("intersection = %v, want (1,1)", pt),
	)

	_, no_ok := vector2f_get_intersection(
		Vector2f{0, 0},
		Vector2f{1, 1},
		Vector2f{0, 1},
		Vector2f{1, 2},
	)
	testing.expect(t, !no_ok, "parallel segments should not intersect")
}

@(test)
test_vector3f_basics :: proc(t: ^testing.T) {
	a := Vector3f{1, 0, 0}
	b := Vector3f{0, 1, 0}

	testing.expect(t, a + b == Vector3f{1, 1, 0}, "add")
	testing.expect(t, a - b == Vector3f{1, -1, 0}, "sub")
	testing.expect(t, a * 3 == Vector3f{3, 0, 0}, "mul_n")
	testing.expect(t, linalg.cross(a, b) == Vector3f{0, 0, 1}, "cross")
	testing.expect(t, linalg.dot(a, b) == 0, "dot")
	testing.expect(t, linalg.vector_length(Vector3f{3, 4, 0}) == 5, "length")
	testing.expect(t, linalg.normalize(Vector3f{0, 2, 0}) == Vector3f{0, 1, 0}, "unit")

	rot := vector3f_rotate(a, math.PI / 2, .z)
	testing.expect(
		t,
		vector_equals(rot, Vector3f{0, 1, 0}, 1e-5),
		fmt.tprintf("rotate z = %v", rot),
	)

	normal := vector3f_calc_normal(Vector3f{0, 0, 0}, Vector3f{1, 0, 0}, Vector3f{0, 1, 0})
	testing.expect(
		t,
		vector_equals(normal, Vector3f{0, 0, 1}, 1e-12),
		fmt.tprintf("calc_normal = %v", normal),
	)

	deg := vector3f_calc_normal(Vector3f{0, 0, 0}, Vector3f{1, 0, 0}, Vector3f{0, 0, 0})
	testing.expect(t, deg == 0, "degenerate triangle normal is zero")

	testing.expect(t, vector_is_zero(Vector3f{1e-12, 0, 0}), "is zero within tolerance")
	testing.expect(t, vector_is_unit(Vector3f{0, 1, 0}), "is unit")
}

@(test)
test_bezier :: proc(t: ^testing.T) {
	pts3 := []Vector3f{{0, 0, 0}, {1, 0, 0}, {2, 0, 0}}
	mid := vector_bezier(pts3, 0.5)
	testing.expect(
		t,
		vector_equals(mid, Vector3f{1, 0, 0}, 1e-12),
		fmt.tprintf("vector_bezier mid = %v", mid),
	)

	start := vector_bezier(pts3, 0)
	testing.expect(t, vector_equals(start, Vector3f{0, 0, 0}, 1e-12), "vector_bezier start")
	end := vector_bezier(pts3, 1)
	testing.expect(t, vector_equals(end, Vector3f{2, 0, 0}, 1e-12), "vector_bezier end")

	pts2 := []Vector2f{{0, 0}, {2, 2}}
	mid2 := vector_bezier(pts2, 0.5)
	testing.expect(
		t,
		vector_equals(mid2, Vector2f{1, 1}, 1e-12),
		fmt.tprintf("bezier_2d mid = %v", mid2),
	)
}

@(test)
test_rectangle :: proc(t: ^testing.T) {
	r := Rectangle(f32){0, 0, 10, 5}

	testing.expect(t, rectangle_area(r) == 50, fmt.tprintf("area = %v", rectangle_area(r)))
	testing.expect(
		t,
		rectangle_perimeter(r) == 30,
		fmt.tprintf("perimeter = %v", rectangle_perimeter(r)),
	)
	testing.expect(
		t,
		rectangle_center(r) == Vector2f{5, 2.5},
		fmt.tprintf("center = %v", rectangle_center(r)),
	)
	testing.expect(t, rectangle_hypot(r) == math.hypot(f32(10), f32(5)), "hypot")

	testing.expect(t, rectangle_contains_point(r, Vector2f{0, 0}), "contains (0,0)")
	testing.expect(
		t,
		!rectangle_contains_point(r, Vector2f{10, 0}),
		"does not contain (10,0) exclusive",
	)

	inner := Rectangle(f32){1, 1, 5, 2}
	testing.expect(t, rectangle_contains_rect(r, inner), "contains inner")
	testing.expect(t, !rectangle_contains_rect(inner, r), "inner does not contain r")

	overlapping := Rectangle(f32){5, 2, 10, 10}
	testing.expect(t, rectangle_intersects(r, overlapping), "intersects")
	testing.expect(t, !rectangle_intersects(r, Rectangle(f32){20, 20, 1, 1}), "does not intersect")

	testing.expect(t, rectangle_get_identity(f32) == Rectangle(f32){0, 0, 1, 1}, "identity")
	testing.expect(t, rectangle_get_start_point(r) == Vector2f{0, 0}, "start point")
	testing.expect(t, rectangle_get_end_point(r) == Vector2f{10, 5}, "end point")

	to_string := rectangle_to_string(r)
	defer delete(to_string)
	testing.expect(t, strings.contains(to_string, "Rectangle"), "to_string")
}

@(test)
test_circle :: proc(t: ^testing.T) {
	c := new_circle(Vector2f{0, 0}, 5)

	// Area, circumference, diameter.
	testing.expect(
		t,
		math.abs(circle_area(c) - 25 * math.PI) < 1e-9,
		fmt.tprintf("area = %v", circle_area(c)),
	)
	testing.expect(
		t,
		math.abs(circle_circumference(c) - 10 * math.PI) < 1e-5,
		fmt.tprintf("circumference = %v", circle_circumference(c)),
	)
	testing.expect(t, circle_diameter(c) == 10, "diameter should be 10")

	// Point containment (boundary inclusive).
	testing.expect(t, circle_contains_point(c, Vector2f{0, 0}), "center should be inside")
	testing.expect(t, circle_contains_point(c, Vector2f{5, 0}), "boundary point should be inside")
	testing.expect(
		t,
		circle_contains_point(c, Vector2f{3, 4}),
		"point on boundary should be inside",
	)
	testing.expect(
		t,
		!circle_contains_point(c, Vector2f{5.1, 0}),
		"point just outside should not be inside",
	)
	testing.expect(
		t,
		!circle_contains_point(c, Vector2f{10, 10}),
		"far point should not be inside",
	)

	// Circle-circle containment and intersection.
	inner := new_circle(Vector2f{1, 0}, 2)
	overlapping := new_circle(Vector2f{7, 0}, 4)
	disjoint := new_circle(Vector2f{20, 0}, 1)
	testing.expect(t, circle_contains(c, inner), "inner circle should be contained")
	testing.expect(t, !circle_contains(inner, c), "containment should not be symmetric here")
	testing.expect(t, circle_intersects(c, overlapping), "overlapping circles should intersect")
	testing.expect(t, !circle_intersects(c, disjoint), "disjoint circles should not intersect")
	testing.expect(t, circle_intersects(c, inner), "contained circle should also intersect")
	testing.expect(t, c == new_circle(Vector2f{0, 0}, 5), "equal circles should compare equal")

	// Circle vs rectangle.
	r_inside := Rectangle(f32){0, 0, 2, 2}
	r_overlap := Rectangle(f32){4, 0, 2, 2}
	r_far := Rectangle(f32){20, 20, 1, 1}
	testing.expect(
		t,
		circle_contains_rectangle(c, r_inside),
		"small rectangle near center should be contained",
	)
	testing.expect(
		t,
		circle_intersects_rectangle(c, r_inside),
		"contained rectangle should intersect",
	)
	testing.expect(
		t,
		circle_intersects_rectangle(c, r_overlap),
		"overlapping rectangle should intersect",
	)
	testing.expect(t, !circle_intersects_rectangle(c, r_far), "far rectangle should not intersect")
	testing.expect(
		t,
		!circle_contains_rectangle(c, r_overlap),
		"partially overlapping rectangle should not be contained",
	)

	// Circle vs segment.
	testing.expect(
		t,
		circle_intersects_segment(c, Vector2f{-10, 0}, Vector2f{10, 0}),
		"segment through the circle should intersect",
	)
	testing.expect(
		t,
		circle_intersects_segment(c, Vector2f{5, 5}, Vector2f{5, -5}),
		"tangent segment should intersect",
	)
	testing.expect(
		t,
		!circle_intersects_segment(c, Vector2f{10, 0}, Vector2f{20, 0}),
		"segment past the circle should not intersect",
	)
	testing.expect(
		t,
		!circle_intersects_segment(c, Vector2f{-10, 10}, Vector2f{10, 10}),
		"segment above the circle should not intersect",
	)

	// to_string round trip sanity.
	s := circle_to_string(c)
	defer delete(s)
	testing.expect(t, len(s) > 0, "circle_to_string should return a non-empty string")
}

@(test)
test_triangle :: proc(t: ^testing.T) {
	tri := Triangle{Vector2f{0, 0}, Vector2f{4, 0}, Vector2f{0, 3}}

	// Area: right triangle with legs 4 and 3 -> 6.
	testing.expect(
		t,
		math.abs(triangle_area(tri) - 6) < 1e-9,
		fmt.tprintf("area = %v", triangle_area(tri)),
	)

	// Point containment (boundary inclusive), both winding orders.
	testing.expect(
		t,
		triangle_contains_point(tri, Vector2f{1, 1}),
		"interior point should be inside",
	)
	testing.expect(t, triangle_contains_point(tri, Vector2f{0, 0}), "vertex should be inside")
	testing.expect(t, triangle_contains_point(tri, Vector2f{2, 0}), "edge point should be inside")
	testing.expect(
		t,
		triangle_contains_point(tri, Vector2f{0, 1.5}),
		"edge point should be inside",
	)
	testing.expect(
		t,
		!triangle_contains_point(tri, Vector2f{3, 3}),
		"point outside should not be inside",
	)
	testing.expect(
		t,
		!triangle_contains_point(tri, Vector2f{-1, 0}),
		"point outside should not be inside",
	)

	reversed := Triangle{Vector2f{0, 0}, Vector2f{0, 3}, Vector2f{4, 0}}
	testing.expect(
		t,
		triangle_contains_point(reversed, Vector2f{1, 1}),
		"interior point should be inside regardless of winding",
	)

	// Triangle-triangle intersection.
	t2_overlap := Triangle{Vector2f{2, 0}, Vector2f{6, 0}, Vector2f{2, 3}}
	testing.expect(
		t,
		triangle_intersects(tri, t2_overlap),
		"overlapping triangles should intersect",
	)

	t2_edge := Triangle{Vector2f{0, 3}, Vector2f{4, 0}, Vector2f{4, 3}}
	testing.expect(
		t,
		triangle_intersects(tri, t2_edge),
		"triangles sharing an edge should intersect",
	)

	t2_inside := Triangle{Vector2f{1, 0.5}, Vector2f{1.5, 0.5}, Vector2f{1, 1}}
	testing.expect(t, triangle_intersects(tri, t2_inside), "contained triangle should intersect")

	t2_disjoint := Triangle{Vector2f{10, 10}, Vector2f{11, 10}, Vector2f{10, 11}}
	testing.expect(
		t,
		!triangle_intersects(tri, t2_disjoint),
		"disjoint triangles should not intersect",
	)

	t2_corner := Triangle{Vector2f{4, 0}, Vector2f{8, 0}, Vector2f{4, 4}}
	testing.expect(
		t,
		triangle_intersects(tri, t2_corner),
		"triangles touching at a vertex should intersect",
	)

	// to_string sanity.
	s := triangle_to_string(tri)
	defer delete(s)
	testing.expect(t, len(s) > 0, "triangle_to_string should return a non-empty string")
}
