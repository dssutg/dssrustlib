package aabb

import "core:math"
import "core:math/rand"
import "core:mem"
import "core:testing"

// eps is the tolerance for every float comparison in these tests. The shapes
// here are built from small exact values, so 1e-4 is far above the f32 rounding
// of a handful of multiplies and far below any geometric quantity a test
// asserts on.
EPS :: 1e-4

// close_to reports whether a and b agree within EPS, treating an exact match
// as the common case.
close_to :: proc(a, b: f32) -> bool {
	return abs(a - b) <= EPS
}

// expect_close asserts a and b agree within EPS.
expect_close :: proc(t: ^testing.T, a, b: f32, what: string) {
	testing.expectf(t, close_to(a, b), "%s: got %g, want %g", what, a, b)
}

// expect_vec_close asserts v is within EPS of want on every component.
expect_vec_close :: proc(t: ^testing.T, v, want: Vec2, what: string) {
	testing.expectf(
		t,
		close_to(v.x, want.x) && close_to(v.y, want.y),
		"%s: got (%g, %g), want (%g, %g)",
		what,
		v.x,
		v.y,
		want.x,
		want.y,
	)
}

// expect_box_close is the 3D counterpart of expect_vec_close.
expect_box_close :: proc(t: ^testing.T, v, want: Vec3, what: string) {
	testing.expectf(
		t,
		close_to(v.x, want.x) && close_to(v.y, want.y) && close_to(v.z, want.z),
		"%s: got (%g, %g, %g), want (%g, %g, %g)",
		what,
		v.x,
		v.y,
		v.z,
		want.x,
		want.y,
		want.z,
	)
}

// expect_rect_close asserts two rects agree within EPS corner by corner.
expect_rect_close :: proc(t: ^testing.T, got, want: Rect, what: string) {
	expect_vec_close(t, got.min, want.min, what)
	expect_vec_close(t, got.max, want.max, what)
}

// expect_box3_close is the 3D counterpart of expect_rect_close.
expect_box3_close :: proc(t: ^testing.T, got, want: Box, what: string) {
	expect_box_close(t, got.min, want.min, what)
	expect_box_close(t, got.max, want.max, what)
}

// rect_gap is the distance between two rects, and 0 when they overlap or
// touch. "Touching" is a knife-edge in f32 -- a corner that should equal
// another corner exactly can differ by an ulp after a multiply and a sum -- so
// the oracles assert a gap within EPS instead of using ==.
rect_gap :: proc(a, b: Rect) -> f32 {
	gx := max(max(a.min.x - b.max.x, b.min.x - a.max.x), 0)
	gy := max(max(a.min.y - b.max.y, b.min.y - a.max.y), 0)
	return math.sqrt(gx * gx + gy * gy)
}

// box_gap is the 3D counterpart of rect_gap.
box_gap :: proc(a, b: Box) -> f32 {
	gx := max(max(a.min.x - b.max.x, b.min.x - a.max.x), 0)
	gy := max(max(a.min.y - b.max.y, b.min.y - a.max.y), 0)
	gz := max(max(a.min.z - b.max.z, b.min.z - a.max.z), 0)
	return math.sqrt(gx * gx + gy * gy + gz * gz)
}

// rect_overlap_extent is the shared width and height of two rects, and
// (0, 0) when they do not overlap. Where rect_gap asks "how far apart", this
// asks "how much do they still share", which is the tolerance-aware way to
// assert that a correction really separated a pair.
rect_overlap_extent :: proc(a, b: Rect) -> Vec2 {
	return Vec2 {
		max(min(a.max.x, b.max.x) - max(a.min.x, b.min.x), 0),
		max(min(a.max.y, b.max.y) - max(a.min.y, b.min.y), 0),
	}
}

// box_overlap_extent is the 3D counterpart of rect_overlap_extent.
box_overlap_extent :: proc(a, b: Box) -> Vec3 {
	return Vec3 {
		max(min(a.max.x, b.max.x) - max(a.min.x, b.min.x), 0),
		max(min(a.max.y, b.max.y) - max(a.min.y, b.min.y), 0),
		max(min(a.max.z, b.max.z) - max(a.min.z, b.min.z), 0),
	}
}

// Per-oracle salts mixed into the run-wide test seed. They keep the two oracle
// streams independent of each other while still letting
// -define:ODIN_TEST_RANDOM_SEED re-roll both.
MTV_ORACLE_SALT :: u64(0xAABB)
SWEEP_ORACLE_SALT :: u64(0x5EEF)

// seed_context builds an explicitly seeded xoshiro256** PRNG living in state,
// the same pattern the octree oracle test uses.
seed_context :: proc(state: ^rand.Xoshiro256_Random_State, seed: u64) -> (gen: rand.Generator) {
	gen = rand.xoshiro256_random_generator(state)
	rand.reset_u64(seed, gen)
	return
}

// The randomized oracles need a "draw a random shape" helper, but Odin has
// no closures, so the generator context travels as an explicit argument
// instead of being captured.
oracle_rect :: proc(gen: rand.Generator, spread, min_size, max_size: f32) -> Rect {
	c := Vec2{rand.float32_range(-spread, spread, gen), rand.float32_range(-spread, spread, gen)}
	s := Vec2 {
		rand.float32_range(min_size, max_size, gen),
		rand.float32_range(min_size, max_size, gen),
	}
	return rect_from_center_size(c, s)
}

oracle_box :: proc(gen: rand.Generator, spread, min_size, max_size: f32) -> Box {
	c := Vec3 {
		rand.float32_range(-spread, spread, gen),
		rand.float32_range(-spread, spread, gen),
		rand.float32_range(-spread, spread, gen),
	}
	s := Vec3 {
		rand.float32_range(min_size, max_size, gen),
		rand.float32_range(min_size, max_size, gen),
		rand.float32_range(min_size, max_size, gen),
	}
	return box_from_center_size(c, s)
}

oracle_delta :: proc(gen: rand.Generator, reach: f32) -> Vec2 {
	return Vec2{rand.float32_range(-reach, reach, gen), rand.float32_range(-reach, reach, gen)}
}

// UNIT is a 1x1 rect at the origin, the smallest non-degenerate shape, used
// wherever a test needs "some rect" without the values mattering.
UNIT :: Rect {
	min = {0, 0},
	max = {1, 1},
}

@(test)
test_rect_construction_and_queries :: proc(t: ^testing.T) {
	r := rect_from_center_size(Vec2{5, 5}, Vec2{4, 2})
	expect_rect_close(t, r, Rect{min = {3, 4}, max = {7, 6}}, "from_center_size")
	expect_vec_close(t, rect_center(r), Vec2{5, 5}, "center")
	expect_vec_close(t, rect_size(r), Vec2{4, 2}, "size")
	expect_vec_close(t, rect_half_extent(r), Vec2{2, 1}, "half_extent")
	expect_close(t, rect_area(r), 8, "area")

	expect_rect_close(
		t,
		rect_from_min_size(Vec2{1, 1}, Vec2{2, 3}),
		Rect{min = {1, 1}, max = {3, 4}},
		"from_min_size",
	)
	expect_rect_close(
		t,
		rect_from_center_half_extent(Vec2{0, 0}, Vec2{1, 1}),
		Rect{min = {-1, -1}, max = {1, 1}},
		"from_center_half_extent",
	)

	// Closed containment: every face and corner is inside.
	testing.expect(t, rect_contains_point(r, {3, 4}), "min corner is contained")
	testing.expect(t, rect_contains_point(r, {7, 6}), "max corner is contained")
	testing.expect(t, rect_contains_point(r, {3, 6}), "mixed corner is contained")
	testing.expect(t, rect_contains_point(r, {5, 5}), "center is contained")
	testing.expect(t, !rect_contains_point(r, {2.9, 5}), "left of min is outside")
	testing.expect(t, !rect_contains_point(r, {7.1, 5}), "right of max is outside")

	inner := Rect {
		min = {4, 4.5},
		max = {5, 5},
	}
	testing.expect(t, rect_contains_rect(r, inner), "inner is contained")
	testing.expect(t, rect_contains_rect(r, r), "a shape contains itself")
	testing.expect(t, !rect_contains_rect(r, rect_grow(r, 0.5)), "a grown shape is not contained")

	expect_rect_close(t, rect_union(r, inner), r, "union with a subset is a no-op")
	disjoint := Rect {
		min = {20, 20},
		max = {21, 21},
	}
	merged := rect_union(r, disjoint)
	expect_rect_close(t, merged, Rect{min = {3, 4}, max = {21, 21}}, "union grows both ways")
	testing.expect(t, rect_contains_rect(merged, r), "union contains r")
	testing.expect(t, rect_contains_rect(merged, disjoint), "union contains disjoint")
}

@(test)
test_rect_distance_and_closest_point :: proc(t: ^testing.T) {
	r := Rect {
		min = {0, 0},
		max = {10, 10},
	}
	expect_vec_close(t, rect_closest_point(r, {-5, 5}), Vec2{0, 5}, "closest clamps to min face")
	expect_vec_close(t, rect_closest_point(r, {15, 5}), Vec2{10, 5}, "closest clamps to max face")
	expect_vec_close(t, rect_closest_point(r, {5, 5}), Vec2{5, 5}, "closest of an interior point")
	expect_vec_close(
		t,
		rect_closest_point(r, {-5, -5}),
		Vec2{0, 0},
		"closest of an outside corner",
	)

	expect_close(t, rect_distance_squared(r, {-3, 4}), 9, "distance to a face")
	expect_close(t, rect_distance_squared(r, {5, 5}), 0, "inside is zero distance")
	expect_close(t, rect_distance_squared(r, {-4, -3}), 25, "distance to a corner is the diagonal")

	// A point further away than a given radius squared is not a proximity hit.
	testing.expect(t, rect_distance_squared(r, {-3, 4}) <= 4.0 * 4.0, "within 4 units")
	testing.expect(t, rect_distance_squared(r, {-5, 4}) > 4.0 * 4.0, "outside 4 units")
}

@(test)
test_validity_normalize_and_grow :: proc(t: ^testing.T) {
	good := Rect {
		min = {0, 0},
		max = {10, 10},
	}
	testing.expect(t, rect_is_valid(good), "ordered corners are valid")
	testing.expect(
		t,
		!rect_is_valid(Rect{min = {10, 0}, max = {0, 10}}),
		"swapped corners are not",
	)
	testing.expect(t, !rect_is_degenerate(UNIT), "a unit rect is not degenerate")
	testing.expect(
		t,
		rect_is_degenerate(Rect{min = {0, 0}, max = {0, 5}}),
		"zero width is degenerate",
	)
	testing.expect(
		t,
		rect_is_degenerate(Rect{min = {0, 0}, max = {5, 0}}),
		"zero height is degenerate",
	)
	testing.expect(
		t,
		rect_is_degenerate(Rect{min = {4, 4}, max = {4, 4}}),
		"a point is degenerate",
	)
	testing.expect(
		t,
		rect_is_valid(Rect{min = {0, 0}, max = {0, 5}}),
		"a degenerate rect is still a valid one",
	)

	// An inverted rect recovers into a usable shape.
	inverted := Rect {
		min = {10, 10},
		max = {0, 0},
	}
	testing.expect(t, !rect_is_valid(inverted), "inverted is not valid")
	n := rect_normalized(inverted)
	testing.expect(t, rect_is_valid(n), "normalized is valid")
	expect_rect_close(t, n, good, "normalized swaps the corners")

	// Only the swapped axis is corrected.
	half_inverted := Rect {
		min = {10, 0},
		max = {0, 10},
	}
	expect_rect_close(t, rect_normalized(half_inverted), good, "normalizing fixes one axis")

	// Growing is a collision skin; shrinking with a negative margin undoes it.
	grown := rect_grow(good, 1)
	expect_rect_close(t, grown, Rect{min = {-1, -1}, max = {11, 11}}, "grow expands every side")
	expect_rect_close(t, rect_grow(grown, -1), good, "negative grow shrinks back")
	testing.expect(t, rect_contains_rect(grown, good), "a grown shape contains the original")

	// A skin makes an approach collide before it visually touches. The skin
	// reaches 11, so a shape starting at 10.5 is caught while `good`, which
	// stops at 10, still has half a unit of clear air.
	other := Rect {
		min = {10.5, 0},
		max = {20, 10},
	}
	testing.expect(t, !overlaps_rect(good, other), "0.5 of a gap does not overlap")
	testing.expect(t, overlaps_rect(grown, other), "the 1.0 skin bridges a 0.5 gap")
}

@(test)
test_offset_in_3d :: proc(t: ^testing.T) {
	b := box_from_center_size(Vec3{1, 2, 3}, Vec3{2, 4, 6})
	expect_box3_close(t, b, Box{min = {0, 0, 0}, max = {2, 4, 6}}, "from_center_size")
	expect_box_close(t, box_center(b), Vec3{1, 2, 3}, "center")
	expect_box_close(t, box_size(b), Vec3{2, 4, 6}, "size")
	expect_box_close(t, box_half_extent(b), Vec3{1, 2, 3}, "half_extent")
	expect_close(t, box_volume(b), 48, "volume")
	expect_box3_close(
		t,
		box_from_min_size(Vec3{0, 0, 0}, Vec3{1, 1, 1}),
		Box{min = {0, 0, 0}, max = {1, 1, 1}},
		"from_min_size",
	)
	expect_box3_close(
		t,
		box_from_center_half_extent(Vec3{0, 0, 0}, Vec3{1, 1, 1}),
		Box{min = {-1, -1, -1}, max = {1, 1, 1}},
		"from_center_half_extent",
	)

	testing.expect(t, box_contains_point(b, {0, 0, 0}), "min corner is contained")
	testing.expect(t, box_contains_point(b, {2, 4, 6}), "max corner is contained")
	testing.expect(t, !box_contains_point(b, {2, 4, 6.1}), "past max is outside")
	testing.expect(
		t,
		box_contains_box(b, Box{min = {0.5, 1, 2}, max = {1, 2, 3}}),
		"inner box is contained",
	)
	testing.expect(
		t,
		!box_contains_box(b, box_from_center_size(Vec3{1, 2, 3}, Vec3{4, 4, 4})),
		"bigger is not",
	)

	testing.expect(t, box_is_valid(b), "ordered corners are valid")
	testing.expect(t, !box_is_valid(Box{min = {1, 1, 1}, max = {0, 0, 0}}), "swapped is not valid")
	testing.expect(
		t,
		box_is_degenerate(Box{min = {0, 0, 0}, max = {1, 1, 0}}),
		"zero extent is degenerate",
	)
	testing.expect(t, !box_is_degenerate(b), "a solid box is not degenerate")
	expect_box3_close(
		t,
		box_normalized(Box{min = {1, 1, 1}, max = {0, 0, 0}}),
		Box{min = {0, 0, 0}, max = {1, 1, 1}},
		"normalized",
	)
	expect_box3_close(
		t,
		box_grow(Box{min = {0, 0, 0}, max = {1, 1, 1}}, 1),
		Box{min = {-1, -1, -1}, max = {2, 2, 2}},
		"grow",
	)
	testing.expect(t, box_contains_box(box_grow(b, 0.5), b), "a grown box contains the original")

	// Distance and union, the 3D counterparts of the 2D checks.
	expect_box_close(
		t,
		box_closest_point(b, {-5, 2, 3}),
		Vec3{0, 2, 3},
		"closest clamps to min face",
	)
	expect_close(t, box_distance_squared(b, {-4, 2, 3}), 16, "distance to a face")
	expect_close(t, box_distance_squared(b, {1, 2, 3}), 0, "inside is zero distance")
	merged := box_union(b, Box{min = {5, 5, 5}, max = {6, 6, 6}})
	expect_box3_close(t, merged, Box{min = {0, 0, 0}, max = {6, 6, 6}}, "union")

	// Moving preserves size exactly, which resolution relies on.
	moved := box_offset(b, Vec3{1, 1, 1})
	expect_box_close(t, box_size(moved), box_size(b), "offset preserves size")
	expect_box3_close(t, moved, Box{min = {1, 1, 1}, max = {3, 5, 7}}, "offset")
}

@(test)
test_overlap_predicates :: proc(t: ^testing.T) {
	a := Rect {
		min = {0, 0},
		max = {10, 10},
	}

	// Disjoint on each axis, then one axis, then a corner.
	testing.expect(t, !overlaps_rect(a, Rect{min = {20, 20}, max = {30, 30}}), "far apart")
	testing.expect(
		t,
		!overlaps_rect(a, Rect{min = {11, 5}, max = {20, 15}}),
		"right of a, y overlapping",
	)
	testing.expect(
		t,
		!overlaps_rect(a, Rect{min = {-20, 5}, max = {-1, 15}}),
		"left of a, y overlapping",
	)
	testing.expect(
		t,
		!overlaps_rect(a, Rect{min = {5, 11}, max = {15, 20}}),
		"above a, x overlapping",
	)
	testing.expect(
		t,
		!overlaps_rect(a, Rect{min = {5, -20}, max = {15, -1}}),
		"below a, x overlapping",
	)

	// Touching: the inclusive test says yes, the strict test says no.
	touch_x := Rect {
		min = {10, 0},
		max = {20, 10},
	}
	testing.expect(t, overlaps_rect(a, touch_x), "touching on an edge overlaps inclusively")
	testing.expect(
		t,
		!overlaps_rect_strict(a, touch_x),
		"touching on an edge is not a strict overlap",
	)
	touch_corner := Rect {
		min = {10, 10},
		max = {20, 20},
	}
	testing.expect(t, overlaps_rect(a, touch_corner), "touching at a corner overlaps inclusively")
	testing.expect(t, !overlaps_rect_strict(a, touch_corner), "touching at a corner is not strict")

	// Partial, contained, and identical.
	partial := Rect {
		min = {5, 5},
		max = {15, 15},
	}
	testing.expect(t, overlaps_rect(a, partial), "partial overlap")
	testing.expect(t, overlaps_rect_strict(a, partial), "partial overlap is strict")
	inner := Rect {
		min = {2, 2},
		max = {3, 3},
	}
	testing.expect(t, overlaps_rect(a, inner), "contained overlaps")
	testing.expect(t, overlaps_rect_strict(a, inner), "contained is a strict overlap")
	testing.expect(t, overlaps_rect(a, a), "identical overlaps")
	testing.expect(t, overlaps_rect_strict(a, a), "identical is a strict overlap")

	// Symmetry is a property every overlap test must have.
	other := Rect {
		min = {7, -3},
		max = {30, 4},
	}
	testing.expect(
		t,
		overlaps_rect(a, other) == overlaps_rect(other, a),
		"inclusive overlap is symmetric",
	)
	testing.expect(
		t,
		overlaps_rect_strict(a, other) == overlaps_rect_strict(other, a),
		"strict overlap is symmetric",
	)

	// A degenerate (zero-area) shape can never strictly overlap.
	line := Rect {
		min = {5, 5},
		max = {15, 5},
	}
	testing.expect(t, overlaps_rect(a, line), "a line inside a overlaps inclusively")
	testing.expect(t, !overlaps_rect_strict(a, line), "a line has no area, so no strict overlap")

	// The 3D forms, including the case that separates them from the 2D ones:
	// stacking exactly on top of a box is touching, not interpenetration.
	b := Box {
		min = {0, 0, 0},
		max = {10, 10, 10},
	}
	on_top := Box {
		min = {0, 0, 10},
		max = {10, 10, 20},
	}
	testing.expect(t, overlaps_box(b, on_top), "stacked boxes touch inclusively")
	testing.expect(t, !overlaps_box_strict(b, on_top), "stacked boxes are not a strict overlap")
	testing.expect(t, overlaps_box(b, Box{min = {9, 9, 9}, max = {20, 20, 20}}), "corner overlap")
	side_by_side := Box {
		min = {10, 0, 0},
		max = {20, 10, 10},
	}
	y_stacked := Box {
		min = {0, 10, 0},
		max = {10, 20, 10},
	}
	z_stacked := Box {
		min = {0, 0, 10},
		max = {10, 10, 20},
	}
	testing.expect(t, overlaps_box(b, side_by_side), "a shared x face is a touch")
	testing.expect(
		t,
		!overlaps_box_strict(b, side_by_side),
		"side-by-side boxes do not interpenetrate",
	)
	testing.expect(t, overlaps_box(b, y_stacked), "a shared y face is a touch")
	testing.expect(t, !overlaps_box_strict(b, y_stacked), "y-stacked boxes do not interpenetrate")
	testing.expect(t, overlaps_box(b, z_stacked), "a shared z face is a touch")
	testing.expect(t, !overlaps_box_strict(b, z_stacked), "z-stacked boxes do not interpenetrate")
	testing.expect(
		t,
		overlaps_box_strict(b, Box{min = {0, 0, 9.5}, max = {10, 10, 20}}),
		"slight z overlap is strict",
	)
	testing.expect(t, overlaps_box(b, b), "identical boxes overlap")
	testing.expect(
		t,
		overlaps_box(b, Box{min = {1, 1, 1}, max = {2, 2, 2}}) ==
		overlaps_box(Box{min = {1, 1, 1}, max = {2, 2, 2}}, b),
		"box overlap is symmetric",
	)
}

@(test)
test_intersection_volumes :: proc(t: ^testing.T) {
	a := Rect {
		min = {0, 0},
		max = {10, 10},
	}

	r, ok := intersection_rect(a, Rect{min = {5, 5}, max = {20, 20}})
	testing.expect(t, ok, "overlapping pair has an intersection")
	expect_rect_close(t, r, Rect{min = {5, 5}, max = {10, 10}}, "intersection rect")
	expect_close(t, rect_area(r), 25, "intersection area")

	// A touching pair succeeds but yields a zero-area rect.
	touch, touching := intersection_rect(a, Rect{min = {10, 0}, max = {20, 10}})
	testing.expect(t, touching, "touching pair has an (empty) intersection")
	expect_close(t, rect_area(touch), 0, "touching intersection has zero area")
	testing.expect(
		t,
		!overlaps_rect_strict(a, Rect{min = {10, 0}, max = {20, 10}}),
		"touching is not strict",
	)

	// A disjoint pair fails and yields the zero value.
	none, disjoint := intersection_rect(a, Rect{min = {20, 20}, max = {30, 30}})
	testing.expect(t, !disjoint, "disjoint pair has no intersection")
	expect_rect_close(
		t,
		none,
		Rect{min = {0, 0}, max = {0, 0}},
		"failed intersection is the zero Rect",
	)

	expect_close(t, intersection_area_rect(a, Rect{min = {5, 5}, max = {20, 20}}), 25, "area")
	expect_close(
		t,
		intersection_area_rect(a, Rect{min = {10, 0}, max = {20, 10}}),
		0,
		"touching area",
	)
	expect_close(
		t,
		intersection_area_rect(a, Rect{min = {20, 20}, max = {30, 30}}),
		0,
		"disjoint area",
	)
	expect_close(t, intersection_area_rect(a, a), 100, "self area")

	// 3D.
	b := Box {
		min = {0, 0, 0},
		max = {10, 10, 10},
	}
	vol, vol_ok := intersection_box(b, Box{min = {5, 5, 5}, max = {20, 20, 20}})
	testing.expect(t, vol_ok, "overlapping boxes have an intersection")
	expect_box3_close(t, vol, Box{min = {5, 5, 5}, max = {10, 10, 10}}, "intersection box")
	expect_close(t, box_volume(vol), 125, "intersection volume")
	expect_close(
		t,
		intersection_volume_box(b, Box{min = {0, 0, 10}, max = {10, 10, 20}}),
		0,
		"touching volume",
	)
	expect_close(
		t,
		intersection_volume_box(b, Box{min = {20, 0, 0}, max = {30, 10, 10}}),
		0,
		"disjoint volume",
	)
	none3, apart := intersection_box(b, Box{min = {20, 0, 0}, max = {30, 10, 10}})
	testing.expect(t, !apart, "disjoint boxes have no intersection")
	expect_box3_close(
		t,
		none3,
		Box{min = {0, 0, 0}, max = {0, 0, 0}},
		"failed intersection is the zero Box",
	)
}

@(test)
test_penetration_axis :: proc(t: ^testing.T) {
	// Overlapping: the smaller exit wins, and the sign says which one.
	d, s := penetration_axis(0, 10, 5, 20)
	expect_close(t, d, 5, "overlap depth, exit low")
	expect_close(t, s, -1, "exit low means negative")

	d, s = penetration_axis(5, 20, 0, 10)
	expect_close(t, d, 5, "overlap depth, exit high")
	expect_close(t, s, +1, "exit high means positive")

	// Disjoint: the reported depth is the gap, and the sign pushes further out.
	d, s = penetration_axis(0, 5, 10, 20)
	expect_close(t, d, 5, "disjoint gap to the right")
	expect_close(t, s, -1, "disjoint to the right pushes negative")

	d, s = penetration_axis(10, 20, 0, 5)
	expect_close(t, d, 5, "disjoint gap to the left")
	expect_close(t, s, +1, "disjoint to the left pushes positive")

	// Coincident: either exit is 10 long, and the negative one is chosen.
	d, s = penetration_axis(0, 10, 0, 10)
	expect_close(t, d, 10, "coincident depth")
	expect_close(t, s, -1, "coincident picks the low exit")

	// Partially coincident.
	d, s = penetration_axis(0, 10, 5, 10)
	expect_close(t, d, 5, "shared upper bound")
	expect_close(t, s, -1, "shared upper bound exits low")

	// Cross-check the signed depth against its own definition on a dense grid
	// of offsets. The depth is the SMALLER of the two ways out, because
	// separating a pair means escaping through whichever side is nearest.
	for x1 := f32(0); x1 <= 20; x1 += 1 {
		for x2 := f32(0); x2 <= 20; x2 += 1 {
			a_min, a_max := x1, x1 + 4
			b_min, b_max := x2, x2 + 6
			d, s = penetration_axis(a_min, a_max, b_min, b_max)

			if a_max < b_min || b_max < a_min {
				// Disjoint: the "depth" is the gap, never negative.
				testing.expect(t, d >= 0, "a disjoint gap is not negative")
				continue
			}
			want := min(a_max - b_min, b_max - a_min)
			expect_close(t, d, want, "the depth is the nearer way out")
			testing.expect(t, s == -1 || s == +1, "an overlapping pair has a direction")
			// Moving a by sign*d along the chosen side must separate them.
			moved_min, moved_max := a_min, a_max
			if s < 0 {
				moved_min, moved_max = a_min - d, a_max - d
			} else {
				moved_min, moved_max = a_min + d, a_max + d
			}
			testing.expect(
				t,
				moved_max <= b_min || moved_min >= b_max,
				"moving by the reported depth separates the intervals",
			)
		}
	}
}

@(test)
test_mtv :: proc(t: ^testing.T) {
	a := Rect {
		min = {0, 0},
		max = {10, 10},
	}

	// Least-penetration axis wins: x overlaps by 1 and y by 3, so the MTV is
	// the 1-unit x push. (An MTV needs an overlap on EVERY axis: a pair that
	// overlaps on x and is apart on y is simply two disjoint pairs.)
	c, ok := mtv_rect(a, Rect{min = {9, 7}, max = {20, 30}})
	testing.expect(t, ok, "overlapping pair has an MTV")
	expect_vec_close(t, c, Vec2{-1, 0}, "mtv picks the x axis")

	// Symmetry: the translation that frees a from b frees b from a, negated.
	other := Rect {
		min = {9, 7},
		max = {20, 30},
	}
	forward, _ := mtv_rect(a, other)
	backward, _ := mtv_rect(other, a)
	expect_vec_close(t, backward, -forward, "mtv is antisymmetric")

	// Applying the MTV must actually separate them, and only just.
	moved := rect_offset(a, forward)
	testing.expect(t, !overlaps_rect_strict(moved, other), "the MTV fully separates")
	testing.expect(t, overlaps_rect(moved, other), "the MTV leaves them touching")
	expect_vec_close(t, rect_size(moved), rect_size(a), "the MTV preserves size")

	// Both axes overlap: the smaller one is chosen. x by 1, y by 3.
	both := Rect {
		min = {9, 8},
		max = {20, 20},
	}
	c, ok = mtv_rect(a, both)
	testing.expect(t, ok, "overlap on both axes")
	expect_vec_close(t, c, Vec2{-1, 0}, "the smaller of the two axes wins")
	// Reversed: x now overlaps by 1 and y by only 0.5, so y is shallower and
	// wins even though both axes overlap.
	both2 := Rect {
		min = {9, 9.5},
		max = {20, 20},
	}
	c, _ = mtv_rect(a, both2)
	expect_vec_close(t, c, Vec2{0, -0.5}, "y wins when y is the shallower axis")

	// Disjoint pairs have no MTV.
	_, apart := mtv_rect(a, Rect{min = {20, 20}, max = {30, 30}})
	testing.expect(t, !apart, "disjoint pair has no MTV")

	// Exactly flush on every axis: the pair overlaps, but the minimum
	// translation is the zero vector, because it is already out.
	c, ok = mtv_rect(a, Rect{min = {10, 10}, max = {20, 20}})
	testing.expect(t, ok, "a corner touch counts as an overlap")
	expect_vec_close(t, c, Vec2{0, 0}, "a flush pair has a zero MTV")

	// 3D: least-penetration axis across all three. Each case overlaps the axis
	// under test by 0.5 and the other two by 1, so the shallowest axis is
	// forced to be the one that wins.
	b := Box {
		min = {0, 0, 0},
		max = {10, 10, 10},
	}
	// z by 0.5 (9.5), x and y by 1.
	c3, box_ok := mtv_box(b, Box{min = {9, 9, 9.5}, max = {20, 20, 12}})
	testing.expect(t, box_ok, "overlapping boxes have an MTV")
	expect_box_close(t, c3, Vec3{0, 0, -0.5}, "box mtv picks the shallowest axis, z")
	// y by 0.5, x and z by 1.
	c3, _ = mtv_box(b, Box{min = {9, 9.5, 9}, max = {20, 12, 20}})
	expect_box_close(t, c3, Vec3{0, -0.5, 0}, "box mtv picks the y axis")
	// x by 0.5, y and z by 1.
	c3, _ = mtv_box(b, Box{min = {9.5, 9, 9}, max = {12, 20, 20}})
	expect_box_close(t, c3, Vec3{-0.5, 0, 0}, "box mtv picks the x axis")
	_, box_apart := mtv_box(b, Box{min = {20, 20, 20}, max = {30, 30, 30}})
	testing.expect(t, !box_apart, "disjoint boxes have no MTV")

	// Every axis equally shallow: the first one found wins, deterministically.
	tie := Box {
		min = {9, 9, 9},
		max = {11, 11, 11},
	}
	tie_vec, tie_ok := mtv_box(b, tie)
	testing.expect(t, tie_ok, "a symmetric overlap has an MTV")
	expect_box_close(t, tie_vec, Vec3{-1, 0, 0}, "a tie resolves to the first axis")
}

@(test)
test_resolve_single_body :: proc(t: ^testing.T) {
	target := Rect {
		min = {9, 0},
		max = {20, 10},
	}

	a := Rect {
		min = {0, 0},
		max = {10, 10},
	}
	c, moved := resolve_rect(&a, target)
	testing.expect(t, moved, "an overlapping rect is corrected")
	expect_vec_close(t, c, Vec2{-1, 0}, "correction is the MTV")
	expect_rect_close(t, a, Rect{min = {-1, 0}, max = {9, 10}}, "the rect is pushed out")
	testing.expect(t, !overlaps_rect_strict(a, target), "no overlap remains")
	testing.expect(t, overlaps_rect(a, target), "the rect ends exactly touching")

	// Disjoint: untouched, and no correction reported.
	clear := Rect {
		min = {0, 0},
		max = {1, 1},
	}
	c, moved = resolve_rect(&clear, target)
	testing.expect(t, !moved, "a disjoint rect is not corrected")
	expect_vec_close(t, c, Vec2{0, 0}, "no correction vector")
	expect_rect_close(t, clear, Rect{min = {0, 0}, max = {1, 1}}, "the rect is unchanged")

	// slop leaves a shallow penetration alone: 1 unit of depth is within a
	// 2-unit slop, so nothing moves.
	deep := Rect {
		min = {0, 0},
		max = {10, 10},
	}
	_, moved = resolve_rect(&deep, target, slop = 2)
	testing.expect(t, !moved, "a penetration within slop is left alone")
	expect_rect_close(t, deep, Rect{min = {0, 0}, max = {10, 10}}, "slop leaves the rect alone")

	// bias pushes past flush, so the shapes come to rest slightly apart.
	biased := Rect {
		min = {0, 0},
		max = {10, 10},
	}
	c, moved = resolve_rect(&biased, target, bias = 0.5)
	testing.expect(t, moved, "bias is applied")
	expect_vec_close(t, c, Vec2{-1.5, 0}, "correction is depth plus bias")
	testing.expect(t, !overlaps_rect(biased, target), "bias leaves a real gap")

	// Only a real penetration in 3D triggers a push.
	b := Box {
		min = {0, 0, 0},
		max = {10, 10, 10},
	}
	wall := Box {
		min = {9, 0, 0},
		max = {20, 10, 10},
	}
	c3, box_moved := resolve_box(&b, wall)
	testing.expect(t, box_moved, "an overlapping box is corrected")
	expect_box_close(t, c3, Vec3{-1, 0, 0}, "box correction")
	expect_box3_close(t, b, Box{min = {-1, 0, 0}, max = {9, 10, 10}}, "the box is pushed out")
	testing.expect(t, !overlaps_box_strict(b, wall), "no overlap remains")

	untouched := Box {
		min = {0, 0, 0},
		max = {1, 1, 1},
	}
	_, box_moved = resolve_box(&untouched, wall)
	testing.expect(t, !box_moved, "a disjoint box is not corrected")
}

@(test)
test_resolve_pair_inverse_mass :: proc(t: ^testing.T) {
	target := Rect {
		min = {9, 0},
		max = {20, 10},
	}

	// Two equal bodies each take half, and they end exactly flush.
	a := Rect {
		min = {0, 0},
		max = {10, 10},
	}
	b := Rect {
		min = {9, 0},
		max = {20, 10},
	}
	ca, moved := resolve_rect_pair(&a, &b, 1, 1)
	testing.expect(t, moved, "an overlapping pair is corrected")
	expect_vec_close(t, ca, Vec2{-0.5, 0}, "a takes half the MTV")
	expect_rect_close(t, a, Rect{min = {-0.5, 0}, max = {9.5, 10}}, "a moved by half")
	expect_rect_close(t, b, Rect{min = {9.5, 0}, max = {20.5, 10}}, "b moved by the other half")
	testing.expect(t, a.max.x == b.min.x, "the pair ends flush, neither overlapping")

	// An immovable b (the ground, inv_mass 0) takes nothing: this is exactly
	// the one-sided resolve_rect behaviour.
	a = Rect {
		min = {0, 0},
		max = {10, 10},
	}
	b = Rect {
		min = {9, 0},
		max = {20, 10},
	}
	ground := b
	ca, moved = resolve_rect_pair(&a, &b, 1, 0)
	testing.expect(t, moved, "the pair is corrected")
	expect_vec_close(t, ca, Vec2{-1, 0}, "a takes the whole MTV")
	expect_rect_close(t, a, Rect{min = {-1, 0}, max = {9, 10}}, "a is fully pushed out")
	expect_rect_close(t, b, ground, "an immovable b does not move")

	// A share is proportional to the body's OWN inverse mass, so a smaller
	// inv_mass means a heavier body that moves less. With a at 1 and b at 3,
	// the 1.0 MTV splits 1/4 to a and 3/4 to b.
	a = Rect {
		min = {0, 0},
		max = {10, 10},
	}
	b = Rect {
		min = {9, 0},
		max = {20, 10},
	}
	resolve_rect_pair(&a, &b, 1, 3)
	expect_close(t, 0 - a.min.x, 0.25, "the heavier a (inv_mass 1) takes 1/4 of the MTV")
	expect_close(t, b.min.x - 9, 0.75, "the lighter b (inv_mass 3) takes 3/4 of the MTV")
	expect_close(t, (0 - a.min.x) + (b.min.x - 9), 1.0, "the two shares add up to the MTV")
	testing.expect(t, !overlaps_rect_strict(a, b), "the pair separates")

	// Reversing the two inv_masses reverses who moves: b is now the heavy one.
	a = Rect {
		min = {0, 0},
		max = {10, 10},
	}
	b = Rect {
		min = {9, 0},
		max = {20, 10},
	}
	resolve_rect_pair(&a, &b, 3, 1)
	expect_close(t, 0 - a.min.x, 0.75, "the lighter a (inv_mass 3) takes 3/4 of the MTV")
	expect_close(t, b.min.x - 9, 0.25, "the heavier b (inv_mass 1) takes 1/4 of the MTV")

	// Both immovable: no correction is invented.
	a = Rect {
		min = {0, 0},
		max = {10, 10},
	}
	b = Rect {
		min = {9, 0},
		max = {20, 10},
	}
	_, moved = resolve_rect_pair(&a, &b, 0, 0)
	testing.expect(t, !moved, "two immovable bodies are not corrected")
	expect_rect_close(t, a, Rect{min = {0, 0}, max = {10, 10}}, "a is unchanged")
	expect_rect_close(t, b, Rect{min = {9, 0}, max = {20, 10}}, "b is unchanged")

	// percent scales the correction, slop suppresses it.
	a = Rect {
		min = {0, 0},
		max = {10, 10},
	}
	b = Rect {
		min = {9, 0},
		max = {20, 10},
	}
	ca, _ = resolve_rect_pair(&a, &b, 1, 1, percent = 0.5)
	expect_vec_close(t, ca, Vec2{-0.25, 0}, "percent halves the correction for a")

	a = Rect {
		min = {0, 0},
		max = {10, 10},
	}
	b = Rect {
		min = {9, 0},
		max = {20, 10},
	}
	_, moved = resolve_rect_pair(&a, &b, 1, 1, slop = 2)
	testing.expect(t, !moved, "slop suppresses a shallow pair")
	expect_rect_close(t, a, Rect{min = {0, 0}, max = {10, 10}}, "slop leaves a alone")

	// The 3D form splits the same way.
	ba := Box {
		min = {0, 0, 0},
		max = {10, 10, 10},
	}
	bb := Box {
		min = {9, 0, 0},
		max = {20, 10, 10},
	}
	ca3, box_moved := resolve_box_pair(&ba, &bb, 1, 1)
	testing.expect(t, box_moved, "an overlapping box pair is corrected")
	expect_box_close(t, ca3, Vec3{-0.5, 0, 0}, "box pair correction")
	testing.expect(t, ba.max.x == bb.min.x, "the box pair ends flush")
}

@(test)
test_relax_stack :: proc(t: ^testing.T) {
	// Three 1x1 boxes stacked in a column, all slightly overlapping, with a
	// static floor slab underneath. This is the shape of a stack that a
	// one-body-at-a-time pass cannot settle.
	floor := Rect {
		min = {0, 10},
		max = {20, 11},
	}
	boxes := [?]Rect {
		{min = {1, 8.9}, max = {2, 9.9}},
		{min = {1, 9.8}, max = {2, 10.8}},
		{min = {1, 10.7}, max = {2, 11.7}},
	}
	// index 3 is the static floor. A small contact bias is what makes a stack
	// converge: boxes in a 1-wide column overlap by the same amount on x as
	// on y, so with no bias the least-penetration axis is a coin flip and the
	// solver slides them sideways instead of settling them. See aabb/AGENTS.md.
	all := [?]Rect{floor, boxes[0], boxes[1], boxes[2]}
	all_inv := [4]f32{0, 1, 1, 1}
	stack_bias: f32 = 0.01

	applied := relax_rects(all[:], all_inv[:], bias = stack_bias)
	testing.expectf(t, applied > 0, "a jittering stack should need corrections, got %d", applied)

	// The static floor must not have moved a bit.
	expect_rect_close(t, all[0], floor, "the static floor never moves")

	// Every dynamic box ends clear of every other one.
	for i in 1 ..< len(all) {
		for j in i + 1 ..< len(all) {
			testing.expectf(
				t,
				!overlaps_rect_strict(all[i], all[j]),
				"boxes %d and %d still overlap",
				i,
				j,
			)
		}
	}
	// And the column is still a column: nobody was shoved out sideways.
	for i in 1 ..< len(all) {
		testing.expectf(
			t,
			all[i].min.x >= 1 - EPS && all[i].max.x <= 2 + EPS,
			"box %d was pushed sideways out of the column",
			i,
		)
	}
	testing.expect(t, all[1].max.y <= all[2].min.y + EPS, "the stack is ordered bottom to top")
	testing.expect(t, all[2].max.y <= all[3].min.y + EPS, "the stack is ordered bottom to top")

	// Convergence: a second pass on a settled stack applies nothing, because
	// the solver breaks out of its iteration loop on the first clean sweep.
	again := relax_rects(all[:], all_inv[:], bias = stack_bias)
	testing.expectf(t, again == 0, "a settled stack should need no corrections, got %d", again)

	// A single moving box against a static one is the degenerate case and must
	// behave like the one-sided resolve. The box sinks 0.8 into the floor: it
	// can escape 0.8 downward, or 1.0 to the side, so it goes down.
	one := [?]Rect{{min = {0, 9.8}, max = {1, 10.8}}, floor}
	one_inv := [2]f32{1, 0}
	relax_rects(one[:], one_inv[:])
	expect_rect_close(
		t,
		one[0],
		Rect{min = {0, 9}, max = {1, 10}},
		"a single box rests on the floor",
	)
	expect_rect_close(t, one[1], floor, "the static floor never moves")
	testing.expect(
		t,
		!overlaps_rect_strict(one[0], one[1]),
		"and the pair no longer interpenetrates",
	)

	// Empty and single-element sets are no-ops, not crashes.
	empty: []Rect
	empty_inv: []f32
	testing.expect(t, relax_rects(empty, empty_inv) == 0, "an empty set is a no-op")
	single := [?]Rect{floor}
	single_inv := [1]f32{0}
	testing.expect(t, relax_rects(single[:], single_inv[:]) == 0, "a single element is a no-op")

	// 3D.
	slab := Box {
		min = {0, 0, 10},
		max = {20, 20, 11},
	}
	stack := [?]Box {
		{min = {1, 1, 8.9}, max = {2, 2, 9.9}},
		{min = {1, 1, 9.8}, max = {2, 2, 10.8}},
		{min = {1, 1, 10.7}, max = {2, 2, 11.7}},
	}
	all3 := [?]Box{slab, stack[0], stack[1], stack[2]}
	inv3 := [4]f32{0, 1, 1, 1}
	applied3 := relax_boxes(all3[:], inv3[:])
	testing.expectf(t, applied3 > 0, "a 3D stack should need corrections, got %d", applied3)
	expect_box3_close(t, all3[0], slab, "the 3D static slab never moves")
	for i in 1 ..< len(all3) {
		for j in i + 1 ..< len(all3) {
			testing.expectf(
				t,
				!overlaps_box_strict(all3[i], all3[j]),
				"boxes %d and %d still overlap",
				i,
				j,
			)
		}
	}
}

@(test)
test_raycast_rect :: proc(t: ^testing.T) {
	r := Rect {
		min = {0, 0},
		max = {10, 10},
	}

	// Each face, from outside, with the outward normal.
	hit, ok := raycast_rect(Ray2{origin = {-5, 5}, dir = {1, 0}}, r)
	testing.expect(t, ok, "a ray at the min x face hits")
	expect_close(t, hit.t, 5, "t in units of dir")
	expect_vec_close(t, hit.point, Vec2{0, 5}, "hit point on the min x face")
	expect_vec_close(t, hit.normal, Vec2{-1, 0}, "min x face points -x")

	hit, ok = raycast_rect(Ray2{origin = {15, 5}, dir = {-1, 0}}, r)
	testing.expect(t, ok, "a ray at the max x face hits")
	expect_close(t, hit.t, 5, "t")
	expect_vec_close(t, hit.point, Vec2{10, 5}, "hit point on the max x face")
	expect_vec_close(t, hit.normal, Vec2{1, 0}, "max x face points +x")

	hit, ok = raycast_rect(Ray2{origin = {5, 15}, dir = {0, -1}}, r)
	testing.expect(t, ok, "a ray at the max y face hits")
	expect_vec_close(t, hit.normal, Vec2{0, 1}, "max y face points +y")

	hit, ok = raycast_rect(Ray2{origin = {5, -5}, dir = {0, 1}}, r)
	testing.expect(t, ok, "a ray at the min y face hits")
	expect_vec_close(t, hit.normal, Vec2{0, -1}, "min y face points -y")

	// Misses.
	_, ok = raycast_rect(Ray2{origin = {-5, 15}, dir = {1, 0}}, r)
	testing.expect(t, !ok, "a ray past a corner misses")
	_, ok = raycast_rect(Ray2{origin = {-5, 5}, dir = {-1, 0}}, r)
	testing.expect(t, !ok, "a ray pointing away misses")
	_, ok = raycast_rect(Ray2{origin = {5, 5}, dir = {0, 0}}, Rect{min = {20, 20}, max = {30, 30}})
	testing.expect(t, !ok, "a degenerate ray outside the shape misses")

	// A parallel axis is tested for containment instead of dividing by zero.
	_, ok = raycast_rect(Ray2{origin = {-5, 5}, dir = {0, 1}}, r)
	testing.expect(t, !ok, "a ray parallel to x but outside its range misses")
	hit, ok = raycast_rect(Ray2{origin = {-5, 5}, dir = {0, 1}}, r)
	testing.expect(t, !ok, "same ray still misses (x is out of range)")
	hit, ok = raycast_rect(Ray2{origin = {0, -5}, dir = {0, 1}}, r)
	testing.expect(t, ok, "a ray exactly on the min x plane hits")
	expect_vec_close(t, hit.normal, Vec2{0, -1}, "and enters through the min y face")

	// t_max turns the ray into a segment.
	_, ok = raycast_rect(Ray2{origin = {-5, 5}, dir = {1, 0}}, r, t_max = 2)
	testing.expect(t, !ok, "a bounded segment that stops short misses")
	hit, ok = raycast_rect(Ray2{origin = {-5, 5}, dir = {1, 0}}, r, t_max = 5)
	testing.expect(t, ok, "a segment that exactly reaches the face hits")
	expect_close(t, hit.t, 5, "t at the far end of the segment")

	// t is measured in multiples of dir, so an unnormalized dir is fine.
	hit, ok = raycast_rect(Ray2{origin = {-5, 5}, dir = {10, 0}}, r)
	testing.expect(t, ok, "an unnormalized dir still hits")
	expect_close(t, hit.t, 0.5, "t scales inversely with dir length")
	expect_vec_close(t, hit.point, Vec2{0, 5}, "the hit point is unchanged")

	// Starting inside: the hit is immediate and points out through the exit face.
	hit, ok = raycast_rect(Ray2{origin = {5, 5}, dir = {1, 0}}, r)
	testing.expect(t, ok, "a ray starting inside reports a hit")
	expect_close(t, hit.t, 0, "an inside ray hits at t = 0")
	expect_vec_close(t, hit.point, Vec2{5, 5}, "the hit point is the origin")
	expect_vec_close(t, hit.normal, Vec2{1, 0}, "the normal is the exit face")

	// A fully degenerate ray that starts inside has no exit face at all; it
	// still reports a hit, with the zero normal documented for that case.
	hit, ok = raycast_rect(Ray2{origin = {5, 5}, dir = {0, 0}}, r)
	testing.expect(t, ok, "a degenerate ray inside reports a hit")
	expect_vec_close(t, hit.normal, Vec2{0, 0}, "and has no usable normal")

	// Corner and edge grazes are hits, with a unit axis normal.
	hit, ok = raycast_rect(Ray2{origin = {-5, -5}, dir = {1, 1}}, r)
	testing.expect(t, ok, "a diagonal corner graze hits")
	expect_close(t, hit.t, 5, "t at the corner")
	expect_vec_close(t, hit.point, Vec2{0, 0}, "the hit point is the corner")
	expect_close(t, abs(hit.normal.x) + abs(hit.normal.y), 1, "the corner normal is a unit axis")

	hit, ok = raycast_rect(Ray2{origin = {-5, 10}, dir = {1, 0}}, r)
	testing.expect(t, ok, "a ray exactly along a face hits")
	expect_vec_close(t, hit.point, Vec2{0, 10}, "on the edge")

	// A ray starting exactly ON a face and moving inward enters at t = 0, and
	// must report that face's normal -- the same answer it would give if it
	// had started just outside. It is NOT the same as starting inside, which
	// reports the exit face.
	hit, ok = raycast_rect(Ray2{origin = {0, 5}, dir = {1, 0}}, r)
	testing.expect(t, ok, "a ray on the min x face moving in hits at t = 0")
	expect_close(t, hit.t, 0, "at t = 0")
	expect_vec_close(t, hit.normal, Vec2{-1, 0}, "and enters through the min x face")
	hit, ok = raycast_rect(Ray2{origin = {10, 5}, dir = {-1, 0}}, r)
	testing.expect(t, ok, "a ray on the max x face moving in hits too")
	expect_vec_close(t, hit.normal, Vec2{1, 0}, "and enters through the max x face")
	hit, ok = raycast_rect(Ray2{origin = {5, 0}, dir = {0, 1}}, r)
	testing.expect(t, ok, "the same holds on the y axis")
	expect_vec_close(t, hit.normal, Vec2{0, -1}, "entering through the min y face")

	// Starting strictly inside is the different rule: there is no entry face,
	// so the exit face is what a depenetration wants.
	hit, ok = raycast_rect(Ray2{origin = {5, 5}, dir = {1, 0}}, r)
	testing.expect(t, ok, "a ray starting inside hits immediately")
	expect_close(t, hit.t, 0, "at t = 0")
	expect_vec_close(t, hit.normal, Vec2{1, 0}, "reporting the max x exit face")

	// A ray on a face and moving AWAY has no face to enter through: it is on
	// the surface and departing, so the normal is the zero vector and a caller
	// must treat that as "no useful direction" rather than as a direction.
	hit, ok = raycast_rect(Ray2{origin = {0, 5}, dir = {-1, 0}}, r)
	testing.expect(t, ok, "a ray leaving the surface is still on it")
	expect_close(t, hit.t, 0, "at t = 0")
	expect_vec_close(t, hit.normal, Vec2{0, 0}, "with no useful normal")
}

@(test)
test_raycast_box :: proc(t: ^testing.T) {
	b := Box {
		min = {0, 0, 0},
		max = {10, 10, 10},
	}

	hit, ok := raycast_box(Ray3{origin = {-5, 5, 5}, dir = {1, 0, 0}}, b)
	testing.expect(t, ok, "a ray at the min x face hits")
	expect_close(t, hit.t, 5, "t")
	expect_box_close(t, hit.point, Vec3{0, 5, 5}, "hit point")
	expect_box_close(t, hit.normal, Vec3{-1, 0, 0}, "min x face points -x")

	hit, ok = raycast_box(Ray3{origin = {5, 5, 15}, dir = {0, 0, -1}}, b)
	testing.expect(t, ok, "a ray at the max z face hits")
	expect_box_close(t, hit.normal, Vec3{0, 0, 1}, "max z face points +z")

	_, ok = raycast_box(Ray3{origin = {-5, 15, 5}, dir = {1, 0, 0}}, b)
	testing.expect(t, !ok, "a ray past a corner misses")

	// A parallel axis is handled without dividing by zero.
	_, ok = raycast_box(Ray3{origin = {-5, 5, 5}, dir = {0, 1, 0}}, b)
	testing.expect(t, !ok, "a ray parallel to x but outside its range misses")
	hit, ok = raycast_box(Ray3{origin = {0, -5, 5}, dir = {0, 1, 0}}, b)
	testing.expect(t, ok, "a ray exactly on the min x plane hits")
	expect_box_close(t, hit.normal, Vec3{0, -1, 0}, "and enters through the min y face")

	_, ok = raycast_box(Ray3{origin = {-5, 5, 5}, dir = {1, 0, 0}}, b, t_max = 2)
	testing.expect(t, !ok, "a bounded segment that stops short misses")

	hit, ok = raycast_box(Ray3{origin = {5, 5, 5}, dir = {0, 0, 1}}, b)
	testing.expect(t, ok, "a ray starting inside reports a hit")
	expect_close(t, hit.t, 0, "at t = 0")
	expect_box_close(t, hit.normal, Vec3{0, 0, 1}, "pointing out the exit face")

	// The first surface along a diagonal is the corner.
	hit, ok = raycast_box(Ray3{origin = {-5, -5, -5}, dir = {1, 1, 1}}, b)
	testing.expect(t, ok, "a diagonal corner graze hits")
	expect_box_close(t, hit.point, Vec3{0, 0, 0}, "at the corner")

	// The same boundary rules as the 2D form, on a face and inside.
	hit, ok = raycast_box(Ray3{origin = {0, 5, 5}, dir = {1, 0, 0}}, b)
	testing.expect(t, ok, "a ray on the min x face moving in hits at t = 0")
	expect_close(t, hit.t, 0, "at t = 0")
	expect_box_close(t, hit.normal, Vec3{-1, 0, 0}, "entering through the min x face")
	hit, ok = raycast_box(Ray3{origin = {5, 5, 5}, dir = {-1, 0, 0}}, b)
	testing.expect(t, ok, "a ray starting inside hits immediately")
	expect_close(t, hit.t, 0, "at t = 0")
	expect_box_close(t, hit.normal, Vec3{-1, 0, 0}, "reporting the min x exit face")
}

@(test)
test_sweep_blocks_tunneling :: proc(t: ^testing.T) {
	// A 2-unit-thick wall and a 2-unit-thick mover: if the mover travels 20
	// units in one step it starts on one side and ends on the other, so the
	// static overlap test finds NOTHING even though it went straight through.
	mover := Rect {
		min = {0, 0},
		max = {2, 2},
	}
	wall := Rect {
		min = {12, 0},
		max = {14, 2},
	}
	delta := Vec2{20, 0}

	end := rect_offset(mover, delta)
	testing.expect(t, !overlaps_rect(mover, wall), "the mover starts clear")
	testing.expect(
		t,
		!overlaps_rect(end, wall),
		"the mover ends clear: a static test would miss this",
	)
	// t = 0.5 is the impact itself, so the samples that must be clear are the
	// ones strictly before it.
	testing.expect(
		t,
		!overlaps_rect(rect_offset(mover, delta * 0.25), wall),
		"and clear a quarter of the way in",
	)
	testing.expect(
		t,
		!overlaps_rect(rect_offset(mover, delta * 0.49), wall),
		"and clear just before the impact",
	)

	hit, ok := sweep_rect(mover, delta, wall)
	testing.expect(t, ok, "the sweep finds the wall")
	expect_close(t, hit.t, 0.5, "contact begins halfway through the step")
	expect_vec_close(t, hit.normal, Vec2{-1, 0}, "the mover must back off in -x")

	// At the reported t the mover's leading edge is exactly on the wall face.
	at_t := rect_offset(mover, delta * hit.t)
	expect_close(t, at_t.max.x, wall.min.x, "the leading edge stops at the wall face")
	testing.expect(t, overlaps_rect(at_t, wall), "and is exactly touching")
	testing.expect(t, !overlaps_rect_strict(at_t, wall), "without interpenetrating")

	// t_max bounds the lookahead, so a shorter step budget reports no contact.
	_, ok = sweep_rect(mover, delta, wall, t_max = 0.4)
	testing.expect(t, !ok, "a t_max before the impact reports no contact")
	hit, ok = sweep_rect(mover, delta, wall, t_max = 0.5)
	testing.expect(t, ok, "a t_max exactly at the impact is inclusive")
	expect_close(t, hit.t, 0.5, "and reports the impact itself")
	hit, ok = sweep_rect(mover, delta, wall, t_max = 0.6)
	testing.expect(t, ok, "a t_max past the impact reports the contact")
	expect_close(t, hit.t, 0.5, "with the same t")

	// Aiming away never contacts.
	_, ok = sweep_rect(mover, Vec2{-20, 0}, wall)
	testing.expect(t, !ok, "sweeping away from the wall reports nothing")

	// A sweep that misses the wall laterally never contacts.
	_, ok = sweep_rect(mover, Vec2{20, 40}, wall)
	testing.expect(t, !ok, "sweeping past the wall laterally reports nothing")

	// Already overlapping: reported at t = 0 with the separation direction, so
	// a caller resolving a depenetration gets a usable normal immediately.
	inside := Rect {
		min = {11, 0},
		max = {13, 2},
	}
	hit, ok = sweep_rect(inside, Vec2{20, 0}, wall)
	testing.expect(t, ok, "an already-overlapping sweep still reports a contact")
	expect_close(t, hit.t, 0, "at t = 0")
	expect_vec_close(t, hit.normal, Vec2{-1, 0}, "the separation direction is the MTV")

	// The same wall in 3D, where a 2-unit box moves 20 units past a 2-unit one.
	bmover := Box {
		min = {0, 0, 0},
		max = {2, 2, 2},
	}
	bwall := Box {
		min = {12, 0, 0},
		max = {14, 2, 2},
	}
	hit3, box_ok := sweep_box(bmover, Vec3{20, 0, 0}, bwall)
	testing.expect(t, box_ok, "the 3D sweep finds the wall")
	expect_close(t, hit3.t, 0.5, "t")
	expect_box_close(t, hit3.normal, Vec3{-1, 0, 0}, "pushed back out of the +x wall")
	_, box_ok = sweep_box(box_offset(bmover, Vec3{20, 0, 0}), Vec3{0, 0, 0}, bwall)
	testing.expect(t, !box_ok, "a stationary box past the wall is not in contact")
}

@(test)
test_sweep_pair_relative_motion :: proc(t: ^testing.T) {
	a := Rect {
		min = {0, 0},
		max = {2, 2},
	}
	b := Rect {
		min = {20, 0},
		max = {22, 2},
	}

	// Both moving the same amount: the gap never closes.
	_, ok := sweep_rect_pair(a, Vec2{10, 0}, b, Vec2{10, 0})
	testing.expect(t, !ok, "equal velocities never close the gap")
	_, ok = sweep_rect_pair(a, Vec2{10, 0}, b, Vec2{10, 0}, t_max = 100)
	testing.expect(t, !ok, "not even over a much longer budget")

	// Only the RELATIVE motion matters: b is closing hard on a.
	// a's right edge: 2 -> 12. b's left edge: 20 -> 8. They meet when
	// 2 + 10t = 20 - 12t, i.e. t = 18/22.
	hit, pair_ok := sweep_rect_pair(a, Vec2{10, 0}, b, Vec2{-12, 0})
	testing.expect(t, pair_ok, "a closing pair is detected")
	expect_close(t, hit.t, 18.0 / 22.0, "the time of impact from the relative frame")
	expect_vec_close(t, hit.normal, Vec2{-1, 0}, "a must move away in -x")

	// The pair sweep agrees with the single-mover sweep whenever only one side
	// moves: a static b reduces to sweep_rect.
	wall := Rect {
		min = {12, 0},
		max = {14, 2},
	}
	one := Rect {
		min = {0, 0},
		max = {2, 2},
	}
	single, ok1 := sweep_rect(one, Vec2{20, 0}, wall)
	pair, ok2 := sweep_rect_pair(one, Vec2{20, 0}, wall, Vec2{0, 0})
	testing.expect(t, ok1 == ok2, "a static b gives the same verdict")
	if ok1 {
		expect_close(t, pair.t, single.t, "the same time of impact")
		expect_vec_close(t, pair.normal, single.normal, "the same normal")
	}

	// The pair form is symmetric in time: swapping the two bodies reports the
	// same t, with the normal flipped to match the new "a".
	forward, okf := sweep_rect_pair(a, Vec2{10, 0}, b, Vec2{-12, 0})
	reverse, okr := sweep_rect_pair(b, Vec2{-12, 0}, a, Vec2{10, 0})
	testing.expect(t, okf == okr, "the pair sweep verdict is symmetric")
	if okf {
		expect_close(t, reverse.t, forward.t, "the same time of impact from b's side")
		expect_vec_close(t, reverse.normal, -forward.normal, "b's normal is the opposite of a's")
	}

	// Separating motion never contacts, however fast.
	_, pair_ok = sweep_rect_pair(a, Vec2{-20, 0}, b, Vec2{0, 0})
	testing.expect(t, !pair_ok, "moving apart never contacts")

	// 3D.
	ba := Box {
		min = {0, 0, 0},
		max = {2, 2, 2},
	}
	bb := Box {
		min = {20, 0, 0},
		max = {22, 2, 2},
	}
	hit3, ok3 := sweep_box_pair(ba, Vec3{10, 0, 0}, bb, Vec3{-12, 0, 0})
	testing.expect(t, ok3, "a closing 3D pair is detected")
	expect_close(t, hit3.t, 18.0 / 22.0, "t")
	expect_box_close(t, hit3.normal, Vec3{-1, 0, 0}, "a moves in -x")
	_, ok3 = sweep_box_pair(ba, Vec3{10, 0, 0}, bb, Vec3{10, 0, 0})
	testing.expect(t, !ok3, "equal 3D velocities never contact")
}

@(test)
test_resolve_sweep :: proc(t: ^testing.T) {
	wall := Rect {
		min = {12, 0},
		max = {14, 2},
	}

	// The tunneling case: the mover must stop at the wall, not past it.
	mover := Rect {
		min = {0, 0},
		max = {2, 2},
	}
	hit, blocked := resolve_rect_sweep(&mover, Vec2{20, 0}, wall)
	testing.expect(t, blocked, "the sweep blocks the move")
	expect_close(t, hit.t, 0.5, "contact at half the step")
	expect_vec_close(t, hit.normal, Vec2{-1, 0}, "pushed back out of the +x wall")
	expect_rect_close(
		t,
		mover,
		Rect{min = {10, 0}, max = {12, 2}},
		"the mover stops flush at the wall",
	)
	testing.expect(t, !overlaps_rect_strict(mover, wall), "without interpenetrating")
	testing.expect(t, overlaps_rect(mover, wall), "and is exactly touching")

	// A bias stops it just short of the face, which is what keeps a resting
	// body from re-colliding every step.
	biased := Rect {
		min = {0, 0},
		max = {2, 2},
	}
	_, blocked = resolve_rect_sweep(&biased, Vec2{20, 0}, wall, bias = 0.1)
	testing.expect(t, blocked, "the biased sweep still blocks")
	expect_close(t, biased.max.x, 11.9, "the bias backs the body off the face by 0.1")
	testing.expect(t, !overlaps_rect(biased, wall), "the biased mover is fully clear")

	// A clear path takes the whole step.
	free := Rect {
		min = {0, 0},
		max = {2, 2},
	}
	_, blocked = resolve_rect_sweep(&free, Vec2{20, 40}, wall)
	testing.expect(t, !blocked, "a path that misses the wall is not blocked")
	expect_rect_close(
		t,
		free,
		Rect{min = {20, 40}, max = {22, 42}},
		"and the mover advances fully",
	)

	// A step that stops short of the wall is also clear.
	short := Rect {
		min = {0, 0},
		max = {2, 2},
	}
	_, blocked = resolve_rect_sweep(&short, Vec2{5, 0}, wall)
	testing.expect(t, !blocked, "a step that ends before the wall is clear")
	expect_rect_close(t, short, Rect{min = {5, 0}, max = {7, 2}}, "and the mover advances")

	// Already interpenetrating: the mover is pushed clear and no motion is
	// consumed, so a caller can call this once per target per step.
	stuck := Rect {
		min = {11, 0},
		max = {13, 2},
	}
	before := stuck
	hit, blocked = resolve_rect_sweep(&stuck, Vec2{20, 0}, wall)
	testing.expect(t, blocked, "an interpenetrating sweep reports a contact")
	expect_close(t, hit.t, 0, "at t = 0")
	expect_vec_close(t, hit.normal, Vec2{-1, 0}, "pushed back out in -x")
	expect_rect_close(t, stuck, Rect{min = {10, 0}, max = {12, 2}}, "the mover is separated")
	testing.expect(t, !overlaps_rect_strict(stuck, wall), "and no longer interpenetrates")
	testing.expect(t, stuck != before, "so the shape actually moved")

	// t_max bounds the lookahead for the resolve form too. A lookahead that
	// stops short of the impact cannot see the wall, so the WHOLE step is
	// taken — t_max limits the sweep, it does not limit the motion.
	bounded := Rect {
		min = {0, 0},
		max = {2, 2},
	}
	_, blocked = resolve_rect_sweep(&bounded, Vec2{20, 0}, wall, t_max = 0.25)
	testing.expect(t, !blocked, "a t_max before the impact reports no contact")
	expect_rect_close(
		t,
		bounded,
		Rect{min = {20, 0}, max = {22, 2}},
		"and the whole step is taken",
	)
	// Past the impact it is blocked as usual.
	fresh := Rect {
		min = {0, 0},
		max = {2, 2},
	}
	_, blocked = resolve_rect_sweep(&fresh, Vec2{20, 0}, wall, t_max = 0.75)
	testing.expect(t, blocked, "a t_max past the impact blocks")
	expect_rect_close(t, fresh, Rect{min = {10, 0}, max = {12, 2}}, "at the same flush stop")

	// 3D.
	bwall := Box {
		min = {12, 0, 0},
		max = {14, 2, 2},
	}
	bmover := Box {
		min = {0, 0, 0},
		max = {2, 2, 2},
	}
	hit3, blocked3 := resolve_box_sweep(&bmover, Vec3{20, 0, 0}, bwall)
	testing.expect(t, blocked3, "the 3D sweep blocks the move")
	expect_close(t, hit3.t, 0.5, "t")
	expect_box3_close(t, bmover, Box{min = {10, 0, 0}, max = {12, 2, 2}}, "the box stops flush")

	// Re-resolving a body that is already flush and moving into the wall
	// consumes no motion at all, so a per-target loop is idempotent.
	flush := Rect {
		min = {10, 0},
		max = {12, 2},
	}
	_, blocked = resolve_rect_sweep(&flush, Vec2{20, 0}, wall)
	testing.expect(t, blocked, "a flush body pushing into the wall is still blocked")
	expect_rect_close(
		t,
		flush,
		Rect{min = {10, 0}, max = {12, 2}},
		"and does not move without a bias",
	)
}

@(test)
test_slide_velocity :: proc(t: ^testing.T) {
	// The normal is the direction the body must move to SEPARATE, so a body
	// approaching a +x wall is stopped with a -x normal: its +x velocity is a
	// NEGATIVE multiple of the normal, and that is the part removed.
	v := slide_velocity(Vec2{3, 4}, Vec2{-1, 0})
	expect_vec_close(t, v, Vec2{0, 4}, "moving diagonally into a wall keeps the along-wall part")

	v = slide_velocity(Vec2{-3, 4}, Vec2{-1, 0})
	expect_vec_close(t, v, Vec2{-3, 4}, "a body already moving away is untouched")

	v = slide_velocity(Vec2{0, 4}, Vec2{-1, 0})
	expect_vec_close(t, v, Vec2{0, 4}, "a body parallel to the wall is untouched")

	v = slide_velocity(Vec2{3, 0}, Vec2{-1, 0})
	expect_vec_close(t, v, Vec2{0, 0}, "a body moving straight into the wall stops")

	// 3D: a diagonal impact keeps both tangential components.
	v3 := slide_velocity(Vec3{3, 4, 5}, Vec3{0, 0, -1})
	expect_box_close(t, v3, Vec3{3, 4, 0}, "the +z component into a +z wall is cancelled")
	v3 = slide_velocity(Vec3{3, 4, 5}, Vec3{1, 0, 0})
	expect_box_close(t, v3, Vec3{3, 4, 5}, "moving away from a -x wall is untouched")
	v3 = slide_velocity(Vec3{0, 0, -5}, Vec3{0, 0, 1})
	expect_box_close(t, v3, Vec3{0, 0, 0}, "a straight impact on a ceiling stops")
	// Falling onto a floor below: the -y fall is cancelled, the z drift is not.
	v3 = slide_velocity(Vec3{0, -4, 5}, Vec3{0, 1, 0})
	expect_box_close(t, v3, Vec3{0, 0, 5}, "a falling body keeps its sideways drift")
	// A diagonal fall that misses the floor entirely keeps everything.
	v3 = slide_velocity(Vec3{0, -4, 5}, Vec3{1, 0, 0})
	expect_box_close(t, v3, Vec3{0, -4, 5}, "a -x wall does not touch a +x drift")

	// The two forms agree, and sliding is idempotent: a body that is already
	// tangential has nothing left to remove.
	expect_box_close(
		t,
		slide_velocity(Vec3{3, 4, 0}, Vec3{0, 0, -1}),
		Vec3{3, 4, 0},
		"already tangential",
	)
}

// Visit_Count is the user_data for the callback broad-phase tests: a struct,
// because Odin has no closures, so the counter travels through user_data.
Visit_Count :: struct {
	seen:       int,
	first:      int,
	stop_after: int,
}

// counting_visit records a hit and asks to stop once `stop_after` hits are in.
counting_visit :: proc(c: ^Visit_Count, index: int, rect: Rect) -> bool {
	if c.seen == 0 {
		c.first = index
	}
	c.seen += 1
	return c.stop_after <= 0 || c.seen < c.stop_after
}

@(test)
test_broad_phase_queries :: proc(t: ^testing.T) {
	// A 4x4 grid of 1x1 tiles, plus a 17th tile parked far off in space.
	// The 17th slot is reserved up front so `all` is a plain fixed-array
	// slice: the broad phase never allocates, and neither does this test.
	grid := [17]Rect{}
	for y in 0 ..< 4 {
		for x in 0 ..< 4 {
			grid[y * 4 + x] = Rect {
				min = {f32(x), f32(y)},
				max = {f32(x) + 1, f32(y) + 1},
			}
		}
	}
	grid[16] = Rect {
		min = {100, 100},
		max = {101, 101},
	}
	all := grid[:]

	// The tiles are indexed y*4+x, so tile (x, y) is at y*4+x. A probe
	// sitting exactly on the shared corner of the four tiles around (2,2)
	// inclusively touches all four of those plus itself.
	probe := Rect {
		min = {2, 2},
		max = {3, 3},
	}
	out: [32]int
	n := overlap_rect_indices(probe, all, out[:])
	// A probe on [2,3]x[2,3] shares a region or an edge with every tile
	// whose x or y index is 2 or 3: 3x3 = 9 tiles. That is exactly why the
	// inclusive test is the wrong one for a tiled world.
	testing.expectf(t, n == 9, "a probe on a tile corner inclusively touches 9 tiles, got %d", n)
	testing.expect(t, probe == all[10], "index 10 is the tile (2,2) the probe matches")
	// Hits come back in slice order, i.e. y*4+x ascending.
	want_hits := [?]int{5, 6, 7, 9, 10, 11, 13, 14, 15}
	for i in 0 ..< len(want_hits) {
		testing.expectf(
			t,
			out[i] == want_hits[i],
			"hit %d: got %d, want %d",
			i,
			out[i],
			want_hits[i],
		)
	}

	// The strict test drops the neighbours that merely share a corner.
	n_strict := overlap_rect_indices(probe, all, out[:], strict = true)
	testing.expectf(t, n_strict == 1, "only the tile itself is a strict overlap, got %d", n_strict)
	testing.expectf(t, out[0] == 10, "and it is the same tile")

	// A query covering a whole 2x2 block finds exactly those four tiles.
	block := Rect {
		min = {0, 0},
		max = {2, 2},
	}
	n = overlap_rect_indices(block, all, out[:], strict = true)
	testing.expectf(t, n == 4, "a 2x2 block strictly covers 4 tiles, got %d", n)
	testing.expect(t, out[0] == 0, "the first hit is tile 0")
	testing.expect(t, out[1] == 1, "the second hit is tile 1")
	testing.expect(t, out[2] == 4, "the third hit is tile (0,1)")
	testing.expect(t, out[3] == 5, "the fourth hit is tile (1,1)")

	// A query that overlaps nothing returns nothing.
	nowhere := Rect {
		min = {50, 50},
		max = {51, 51},
	}
	testing.expect(t, overlap_rect_indices(nowhere, all, out[:]) == 0, "no hits off in space")
	_, nothing := overlaps_rect_any(nowhere, all)
	testing.expect(t, !nothing, "any reports nothing off in space")

	// overlaps_rect_any short-circuits on the first hit and reports its index.
	idx, found := overlaps_rect_any(probe, all)
	testing.expect(t, found, "any reports a hit for the corner probe")
	testing.expectf(t, idx == 5, "and it is the first in slice order, got %d", idx)

	// A short output buffer truncates instead of overrunning, and the return
	// value tells the caller it happened.
	small: [4]int
	testing.expect(
		t,
		overlap_rect_indices(probe, all, small[:]) == 4,
		"a 4-slot buffer takes 4 hits",
	)
	testing.expect(
		t,
		overlap_rect_indices(probe, all, small[:]) == 4,
		"and stays at 4 on a second call",
	)
	no_room: [0]int
	testing.expect(
		t,
		overlap_rect_indices(nowhere, all, no_room[:]) == 0,
		"an empty buffer is safe",
	)
	testing.expect(t, overlap_rect_indices(probe, all, no_room[:]) == 0, "and truncates to 0 hits")

	// The callback form reports the same hits and can stop early.
	c := Visit_Count {
		seen       = 0,
		first      = -1,
		stop_after = 0,
	}
	for_each_rect_overlap(probe, all, user_data = &c, visit = counting_visit)
	testing.expectf(
		t,
		c.seen == 9,
		"the callback saw the same 9 hits as the buffer form, got %d",
		c.seen,
	)
	testing.expectf(t, c.first == 5, "and started at the same index, got %d", c.first)

	c = Visit_Count {
		seen       = 0,
		first      = -1,
		stop_after = 3,
	}
	for_each_rect_overlap(probe, all, user_data = &c, visit = counting_visit)
	testing.expectf(t, c.seen == 3, "returning false stops the scan after 3, got %d", c.seen)

	// A query on the edge of the grid only sees the tiles it really touches.
	corner := Rect {
		min = {0, 0},
		max = {1, 1},
	}
	testing.expect(
		t,
		overlap_rect_indices(corner, all, out[:], strict = true) == 1,
		"the grid corner tile",
	)

	// 3D on a 2x2x2 grid of unit cubes.
	cubes := [8]Box{}
	n3 := 0
	for z in 0 ..< 2 {
		for y in 0 ..< 2 {
			for x in 0 ..< 2 {
				cubes[n3] = Box {
					min = {f32(x), f32(y), f32(z)},
					max = {f32(x) + 1, f32(y) + 1, f32(z) + 1},
				}
				n3 += 1
			}
		}
	}
	probe3 := Box {
		min = {1, 1, 1},
		max = {2, 2, 2},
	}
	out3: [16]int
	testing.expect(
		t,
		overlap_box_indices(probe3, cubes[:], out3[:]) == 8,
		"a corner cube touches all 8",
	)
	testing.expect(
		t,
		overlap_box_indices(probe3, cubes[:], out3[:], strict = true) == 1,
		"strictly only itself",
	)
	testing.expect(
		t,
		overlap_box_indices(Box{min = {9, 9, 9}, max = {9.5, 9.5, 9.5}}, cubes[:], out3[:]) == 0,
		"no 3D hits",
	)
	_, any3 := overlaps_box_any(probe3, cubes[:])
	testing.expect(t, any3, "any reports a 3D hit")
}

// closest_count is the user_data for the point-proximity broad phase.
@(test)
test_ground_query_raycast_workflow :: proc(t: ^testing.T) {
	// A worked example of the whole point of the package: a character falling
	// toward a floor, with a step large enough to tunnel through it, resolved
	// as a sweep and then slid along.
	floor := Rect {
		min = {0, 10},
		max = {100, 12},
	}
	body := Rect {
		min = {5, 0},
		max = {6, 1},
	}

	// Per-step displacement: 30 units down, which is far more than the floor is
	// thick, so a static overlap test at the end of the step would find the
	// character 19 units BELOW the floor and happily report no collision.
	step := Vec2{0, 30}
	end := rect_offset(body, step)
	testing.expect(
		t,
		!overlaps_rect(end, floor),
		"a static test at the end of the step finds nothing",
	)

	hit, blocked := resolve_rect_sweep(&body, step, floor)
	testing.expect(t, blocked, "the sweep finds the floor")
	// The body's bottom edge starts at 1 and must stop at 10, so it travels 9
	// of the 30 units: t = 0.3.
	expect_close(t, hit.t, 0.3, "the fall is stopped 9 units in")
	expect_vec_close(t, hit.normal, Vec2{0, -1}, "pushed back up, against gravity")
	expect_close(t, body.max.y, 10, "the body rests with its bottom on the floor")
	testing.expect(t, overlaps_rect(body, floor), "exactly touching the floor")

	// Now the same fall with a sideways drift. y grows downward here, so the
	// falling velocity is +30, and the body starts 1 unit above the floor: its
	// bottom edge travels 1 of the 30 units.
	drifting := Rect {
		min = {5, 8},
		max = {6, 9},
	}
	velocity := Vec2{4, 30}
	hit, blocked = resolve_rect_sweep(&drifting, velocity, floor)
	testing.expect(t, blocked, "the drifting fall is also caught")
	expect_vec_close(t, hit.normal, Vec2{0, -1}, "the floor pushes back up, against gravity")
	expect_close(t, hit.t, 1.0 / 30.0, "the diagonal fall stops just short of contact")
	expect_close(t, drifting.max.y, 10, "and the drifted body rests on the floor")

	// The velocity to use NEXT step is the tangential part: the fall is
	// cancelled, the drift survives. That is what turns a stop into a slide.
	after := slide_velocity(velocity, hit.normal)
	expect_vec_close(t, after, Vec2{4, 0}, "the fall is cancelled, the drift survives")

	// Applying it slides the body along the floor instead of leaving it stuck.
	drifting = rect_offset(drifting, after)
	expect_close(t, drifting.max.y, 10, "and the body is still resting on the floor")
	expect_close(t, drifting.min.x, 5.0 + 4.0 / 30.0 + 4.0, "having slid along the floor")
	testing.expect(t, !overlaps_rect_strict(drifting, floor), "without sinking in")
	testing.expect(t, overlaps_rect(drifting, floor), "and still touching it")
}

// Regression: a later slab whose entry parameter is 0 must not overwrite an
// earlier POSITIVE entry time. The ray enters a unit square through the min x
// face at t = 1, but its origin is already inside the y slab (t_enter_y = 0).
// Reporting t = 0 would put the hit point at the origin, outside the target.
@(test)
test_raycast_entry_time_not_clobbered_by_zero_slab :: proc(t: ^testing.T) {
	r := Rect {
		min = {0, 0},
		max = {1, 1},
	}

	// (0, -1) is inside the y slab, so that axis "enters" at t = 0 while the x
	// axis enters later. The hit must come from x at t = 1.
	hit, ok := raycast_rect(Ray2{origin = {-2, 0}, dir = {2, 1}}, r)
	testing.expect(t, ok, "a ray entering through a later slab hits")
	expect_close(t, hit.t, 1, "at the positive entry time, not at 0")
	expect_vec_close(t, hit.point, Vec2{0, 1}, "on the surface the ray entered")
	expect_vec_close(t, hit.normal, Vec2{-1, 0}, "through the min x face")

	// Same shape of bug in 3D: the z slab contains the origin, x and y do not.
	b := Box {
		min = {0, 0, 0},
		max = {1, 1, 1},
	}
	hit3, ok3 := raycast_box(Ray3{origin = {-2, 0, 0}, dir = {2, 1, 1}}, b)
	testing.expect(t, ok3, "the 3D case hits too")
	expect_close(t, hit3.t, 1, "again at the positive entry time")
	expect_box_close(t, hit3.normal, Vec3{-1, 0, 0}, "through the min x face")

	// A sweep of the same ray must not report a t = 0 impact either: at t = 0
	// the body is nowhere near the target.
	sw, sok := sweep_rect(Rect{min = {-2, -0.5}, max = {-1, 0.5}}, Vec2{2, 1}, r)
	testing.expect(t, sok, "the sweep hits")
	testing.expectf(
		t,
		sw.t > 0,
		"a sweep starting outside must not impact at t = 0 (got %v)",
		sw.t,
	)
}

// Regression: a zero-thickness slab makes the entry and exit parameters EQUAL
// (`ta == tb`). The two candidate faces are then both correct in the sense
// that the ray passes through the degenerate span, but only one is the face it
// actually came from -- the one it travels AWAY from. Picking the min face
// unconditionally points the normal the wrong way, and `slide_velocity` then
// removes velocity that was never moving into the surface.
@(test)
test_raycast_zero_thickness_slab_normal :: proc(t: ^testing.T) {
	// A wall of zero thickness standing at x = 5.
	wall := Rect {
		min = {5, 0},
		max = {5, 10},
	}

	// Approaching from +x travelling in -x: it entered through the max x face.
	hit, ok := raycast_rect(Ray2{origin = {10, 5}, dir = {-1, 0}}, wall)
	testing.expect(t, ok, "a ray hits the wall from the +x side")
	expect_vec_close(t, hit.normal, Vec2{1, 0}, "reporting the max x face")
	expect_close(t, hit.t, 5, "at the wall plane")

	// From -x travelling in +x: symmetric, and the min x face.
	hit, ok = raycast_rect(Ray2{origin = {0, 5}, dir = {1, 0}}, wall)
	testing.expect(t, ok, "a ray hits the wall from the -x side")
	expect_vec_close(t, hit.normal, Vec2{-1, 0}, "reporting the min x face")
	expect_close(t, hit.t, 5, "at the wall plane")

	// The same on the y axis, where the tie is broken by dir.y instead.
	floor := Rect {
		min = {0, 5},
		max = {10, 5},
	}
	hit, ok = raycast_rect(Ray2{origin = {5, 10}, dir = {0, -1}}, floor)
	testing.expect(t, ok, "a ray hits a zero-thickness floor from above")
	expect_vec_close(t, hit.normal, Vec2{0, 1}, "reporting the max y face")

	// 3D: a zero-thickness slab on z inside an otherwise normal box.
	slab := Box {
		min = {0, 0, 5},
		max = {10, 10, 5},
	}
	hit3, ok3 := raycast_box(Ray3{origin = {5, 5, 10}, dir = {0, 0, -1}}, slab)
	testing.expect(t, ok3, "a ray hits the degenerate slab from +z")
	expect_box_close(t, hit3.normal, Vec3{0, 0, 1}, "reporting the max z face")
	hit3, ok3 = raycast_box(Ray3{origin = {5, 5, 0}, dir = {0, 0, 1}}, slab)
	testing.expect(t, ok3, "and from -z")
	expect_box_close(t, hit3.normal, Vec3{0, 0, -1}, "reporting the min z face")
}

// Regression: for a body resting exactly against a target, the separating
// normal must come from the axis of LEAST penetration. A center-difference
// fallback picked the wrong axis whenever the body was much wider than the
// target -- a body on a wide floor got a sideways push, and `slide_velocity`
// then deleted the horizontal motion it was supposed to keep.
@(test)
test_overlap_normal_uses_least_penetration_axis :: proc(t: ^testing.T) {
	// A body resting flush against a target has a penetration depth of ZERO on
	// the contact axis, so `overlap_normal_*` has no depth to work from. The
	// old fallback compared the two CENTERS, which is wrong whenever the body
	// is not centred on the target: the center offset is diagonal, so the
	// normal pointed sideways-and-up and pushed the body off its floor.
	//
	// The body is deliberately OFF-CENTRE in x. A centred body makes the
	// center-difference answer accidentally correct and would not catch this.
	floor := Rect {
		min = {0, 0},
		max = {10, 1},
	}
	body := Rect {
		min = {7, -1},
		max = {9, 0},
	}

	n, ok := overlap_normal_rect(body, floor)
	testing.expect(t, ok, "a flush body on a floor is in contact")
	expect_vec_close(t, n, Vec2{0, -1}, "the contact separates straight down, not diagonally")

	// The same trap sideways: a tall wall with the body flush against it and
	// high up the wall. The centers differ mostly in y, which would report a
	// vertical normal and slide the body down the wall.
	wall := Rect {
		min = {0, -100},
		max = {1, 100},
	}
	other := Rect {
		min = {-1, 50},
		max = {0, 90},
	}
	n2, ok2 := overlap_normal_rect(other, wall)
	testing.expect(t, ok2, "a flush body against a wall is in contact")
	expect_vec_close(t, n2, Vec2{-1, 0}, "the wall contact separates sideways, not diagonally")

	// 3D: an off-centre body on a wide floor must not be pushed along the floor.
	floor3 := Box {
		min = {0, 0, 0},
		max = {10, 10, 1},
	}
	body3 := Box {
		min = {7, 7, -1},
		max = {9, 9, 0},
	}
	n3, ok3 := overlap_normal_box(body3, floor3)
	testing.expect(t, ok3, "the 3D flush contact is reported")
	expect_box_close(t, n3, Vec3{0, 0, -1}, "and separates straight down")
}

// The same least-penetration rule has to reach resolve_*, or the body is
// corrected along the wrong axis. Here the body is slightly embedded in the
// floor, so the depth is nonzero and the correction is a real move.
@(test)
test_resolve_picks_least_penetration_axis :: proc(t: ^testing.T) {
	floor := Rect {
		min = {0, 0},
		max = {10, 1},
	}
	// 0.25 deep on y, but 3.0 of slack on x: y is the axis to leave along.
	body := Rect {
		min = {7, -1},
		max = {9, 0.25},
	}

	c, ok := resolve_rect(&body, floor)
	testing.expect(t, ok, "the embedded body is resolved")
	expect_vec_close(t, c, Vec2{0, -0.25}, "the correction is entirely on the contact axis")
	expect_vec_close(t, body.min, Vec2{7, -1.25}, "the body moves down, keeping its x")
	expect_close(t, body.max.y, 0, "and its top face ends up flush with the floor")

	// The old center-difference fallback sent this body diagonally. Assert the
	// axis that must NOT move is untouched, to the bit.
	testing.expect(t, c.x == 0, "no sideways motion is applied")

	// The SAME trap with a body that is exactly flush, so the penetration
	// depth is zero. With `bias == 0` there is nothing to move and a bad
	// fallback normal is computed then discarded. A caller passing a bias to
	// guarantee separation is exactly the caller who USES that normal -- and
	// that is when a sideways push slips through.
	flush := Rect {
		min = {7, -1},
		max = {9, 0},
	}
	cf, okf := resolve_rect(&flush, floor, 0, 0.5)
	testing.expect(t, okf, "a biased flush body is separated")
	expect_vec_close(t, cf, Vec2{0, -0.5}, "along the contact axis, not sideways")

	// 3D.
	floor3 := Box {
		min = {0, 0, 0},
		max = {10, 10, 1},
	}
	body3 := Box {
		min = {7, 7, -1},
		max = {9, 9, 0.25},
	}
	c3, ok3 := resolve_box(&body3, floor3)
	testing.expect(t, ok3, "the 3D embedded body is resolved")
	expect_box_close(t, c3, Vec3{0, 0, -0.25}, "the 3D correction is on the contact axis")
	testing.expect(t, c3.x == 0 && c3.y == 0, "and none of it is sideways")
}

// A negative inverse mass is a caller bug, not a licence to fling the body
// across the world. resolve_*_pair must reject it and leave BOTH shapes alone.
@(test)
test_resolve_pair_rejects_negative_inverse_mass :: proc(t: ^testing.T) {
	a := Box {
		min = {0, 0, 0},
		max = {1, 1, 1},
	}
	b := Box {
		min = {0.5, 0, 0},
		max = {1.5, 1, 1},
	}
	orig_a, orig_b := a, b

	// The masses must still SUM POSITIVE to reach the body of the procedure.
	// {-1, 1} sums to zero and trips the "both static" guard by itself, so
	// that pair would pass even with no explicit sign check. These do not: a
	// negative share inverts the split, sending one body the WRONG WAY while
	// moving the other MORE than the full penetration depth.
	c, ok := resolve_box_pair(&a, &b, -1, 3)
	testing.expect(t, !ok, "a negative inverse mass on a is rejected")
	expect_box_close(t, c, Vec3{0, 0, 0}, "and no correction is produced")
	expect_box3_close(t, a, orig_a, "a is untouched")

	c2, ok2 := resolve_box_pair(&a, &b, 3, -1)
	testing.expect(t, !ok2, "a negative inverse mass on b is rejected")
	expect_box_close(t, c2, Vec3{0, 0, 0}, "and no correction is produced")
	expect_box3_close(t, a, orig_a, "a is still untouched")
	expect_box3_close(t, b, orig_b, "and so is b")

	// The 2D form must reject it too.
	ra := Rect {
		min = {0, 0},
		max = {1, 1},
	}
	rb := Rect {
		min = {0.5, 0},
		max = {1.5, 1},
	}
	orig_ra := ra
	c3, ok3 := resolve_rect_pair(&ra, &rb, -1, 3)
	testing.expect(t, !ok3, "the 2D form rejects it as well")
	expect_vec_close(t, c3, Vec2{0, 0}, "and produces no correction")
	expect_rect_close(t, ra, orig_ra, "leaving a untouched")
}


@(test)
test_oracle_overlap_and_mtv :: proc(t: ^testing.T) {
	// Randomized cross-check of the static predicates against each other and
	// against their own defining property: the MTV must actually separate, and
	// must be no longer than any single-axis alternative would be.
	// Seeded from the run-wide test seed, so -define:ODIN_TEST_RANDOM_SEED
	// re-rolls this oracle instead of replaying a fixed stream. The salt keeps
	// this stream independent of the sweep oracle's.
	state: rand.Xoshiro256_Random_State
	gen := seed_context(&state, t.seed ~ MTV_ORACLE_SALT)


	strict_vs_area := 0
	for _ in 0 ..< 20000 {
		a := oracle_rect(gen, 20, 0.5, 8)
		b := oracle_rect(gen, 20, 0.5, 8)

		// The strict predicate is exactly "the shared area is positive".
		if overlaps_rect_strict(a, b) != (intersection_area_rect(a, b) > 0) {
			strict_vs_area += 1
		}
		// The inclusive predicate is exactly "there is an intersection region".
		_, has := intersection_rect(a, b)
		if overlaps_rect(a, b) != has {
			strict_vs_area += 1
		}
		// The strict predicate implies the inclusive one, never the reverse.
		if overlaps_rect_strict(a, b) && !overlaps_rect(a, b) {
			strict_vs_area += 1
		}

		mtv, ok := mtv_rect(a, b)
		testing.expect(
			t,
			ok == overlaps_rect(a, b),
			"an MTV exists exactly when the pair overlaps",
		)
		if !ok {
			continue
		}

		// The MTV must leave the pair sharing no REGION. It only resolves the
		// axis it chose, so the pair may still share extent on the OTHER axis;
		// what has to vanish is the shared area. The invariant is stated on the
		// RESOLVED axis, because that is the one the MTV had to clear, and EPS
		// is the right tolerance there: the corrected corner is a sum of |coord|
		// ~ 24 magnitudes, where a single f32 ulp is already ~3e-6. An MTV that
		// is an axis-depth short, or has its sign flipped, leaves a real overlap
		// on that axis and is caught here.
		moved := rect_offset(a, mtv)
		shared := rect_overlap_extent(moved, b)
		resolved_x := abs(mtv.x) > 0
		resolved_y := abs(mtv.y) > 0
		if resolved_x {
			testing.expectf(
				t,
				shared.x <= EPS,
				"the MTV resolved x, but it still shares %g",
				shared.x,
			)
		}
		if resolved_y {
			testing.expectf(
				t,
				shared.y <= EPS,
				"the MTV resolved y, but it still shares %g",
				shared.y,
			)
		}
		// AT MOST one non-zero component. A nonzero MTV therefore resolves
		// exactly one axis; a zero MTV means the pair merely touched, where
		// neither flag is set and there is no axis to have resolved.
		testing.expect(t, !(resolved_x && resolved_y), "an MTV has at most one non-zero component")
		testing.expect(
			t,
			shared.x <= EPS || shared.y <= EPS,
			"a minimum translation must clear at least one axis",
		)
		testing.expectf(
			t,
			rect_gap(moved, b) <= EPS,
			"the MTV must not overshoot past a touch: gap %g",
			rect_gap(moved, b),
		)

		// The MTV is minimal: separating along x alone, or y alone, is never
		// shorter than separating along the axis the MTV chose.
		depth := abs(mtv.x) + abs(mtv.y)
		dx, _ := penetration_axis(a.min.x, a.max.x, b.min.x, b.max.x)
		dy, _ := penetration_axis(a.min.y, a.max.y, b.min.y, b.max.y)
		testing.expect(t, close_to(depth, min(dx, dy)), "the MTV takes the shallower axis")
		testing.expect(t, depth <= dx + EPS, "the MTV is no deeper than the x separation")
		testing.expect(t, depth <= dy + EPS, "the MTV is no deeper than the y separation")
		// The reverse MTV always separates b from a, whatever its direction.
		// Checked through `rect_gap` rather than an exact overlap test: the
		// corrected corner is a sum of O(10) magnitudes, so the last axis can
		// land an ulp (~3e-6) inside and leave a rounding-sized sliver.
		reverse, _ := mtv_rect(b, a)
		testing.expectf(
			t,
			rect_gap(rect_offset(b, reverse), a) <= EPS,
			"the reverse MTV must separate b too, got %v (gap %v)",
			reverse,
			rect_gap(rect_offset(b, reverse), a),
		)

		// Antisymmetry -- but NOT when the resolved axis is exactly coincident.
		// `penetration_axis(a, b)` and `penetration_axis(b, a)` swap the low and
		// high candidates, so they negate each other; with a coincident axis the
		// two calls are handed the same arguments and return the same sign, so
		// both MTVs point the same way. That is the documented -1 tie, and both
		// directions still separate the pair.
		coincident_x := a.min.x == b.min.x && a.max.x == b.max.x
		coincident_y := a.min.y == b.min.y && a.max.y == b.max.y
		if !(resolved_x && coincident_x) && !(resolved_y && coincident_y) {
			expect_vec_close(t, reverse, -mtv, "an uncoincident MTV is antisymmetric")
		}

		// 3D, same invariants, on boxes drawn from the same stream.
		ba := oracle_box(gen, 20, 0.5, 8)
		bb := oracle_box(gen, 20, 0.5, 8)
		bmtv, bok := mtv_box(ba, bb)
		testing.expect(
			t,
			bok == overlaps_box(ba, bb),
			"a box MTV exists exactly when the pair overlaps",
		)
		if bok {
			// As in 2D: the invariant is on the axis the MTV resolved.
			bmoved := box_offset(ba, bmtv)
			bshared := box_overlap_extent(bmoved, bb)
			if abs(bmtv.x) > 0 {
				testing.expectf(
					t,
					bshared.x <= EPS,
					"the box MTV resolved x, but it shares %g",
					bshared.x,
				)
			}
			if abs(bmtv.y) > 0 {
				testing.expectf(
					t,
					bshared.y <= EPS,
					"the box MTV resolved y, but it shares %g",
					bshared.y,
				)
			}
			if abs(bmtv.z) > 0 {
				testing.expectf(
					t,
					bshared.z <= EPS,
					"the box MTV resolved z, but it shares %g",
					bshared.z,
				)
			}
			testing.expectf(
				t,
				box_gap(bmoved, bb) <= EPS,
				"the box MTV must not overshoot past a touch: gap %g",
				box_gap(bmoved, bb),
			)
			breverse, _ := mtv_box(bb, ba)
			expect_box_close(t, breverse, -bmtv, "the box MTV is antisymmetric")
		}
		testing.expect(
			t,
			overlaps_box_strict(ba, bb) == (intersection_volume_box(ba, bb) > 0),
			"the box strict predicate is exactly \"the shared volume is positive\"",
		)
	}
	testing.expectf(t, strict_vs_area == 0, "%d predicate disagreements", strict_vs_area)
}

@(test)
test_oracle_sweep_time_of_impact :: proc(t: ^testing.T) {
	// The defining property of a sweep: the reported t is the FIRST contact.
	// So sampling the step must show no overlap strictly before t and an
	// overlap at every sample from t onwards. That is checked against the
	// static predicate, not against the sweep's own math, so it catches a
	// normal or a time that is merely self-consistent but wrong.
	// Same run-wide seed as the other oracle, with its own salt.
	state: rand.Xoshiro256_Random_State
	gen := seed_context(&state, t.seed ~ SWEEP_ORACLE_SALT)

	hits, misses, pass_throughs := 0, 0, 0
	for _ in 0 ..< 20000 {
		mover := oracle_rect(gen, 10, 0.5, 6)
		target := oracle_rect(gen, 10, 0.5, 6)
		delta := oracle_delta(gen, 25)

		start_overlapping := overlaps_rect_strict(mover, target)
		end_overlapping := overlaps_rect_strict(rect_offset(mover, delta), target)
		// A step that finishes INSIDE the target is the pass-through case:
		// any implementation that only tested the endpoints would call this
		// a clean sweep. Count them so the test proves it was exercised.
		if end_overlapping && !start_overlapping {
			pass_throughs += 1
		}

		hit, ok := sweep_rect(mover, delta, target)
		if !ok {
			misses += 1
			// A clean sweep must not have been an overlap at either end.
			testing.expect(t, !start_overlapping, "a clear sweep must not start overlapped")
			testing.expect(
				t,
				!end_overlapping,
				"a sweep that ends inside the target must be a hit",
			)
			// And nothing in between may overlap either: sample the step.
			for s := 1; s < 16; s += 1 {
				f := f32(s) / 16.0
				testing.expectf(
					t,
					!overlaps_rect_strict(rect_offset(mover, delta * f), target),
					"a clear sweep overlapped at t=%g",
					f,
				)
			}
			continue
		}

		hits += 1
		// Already overlapping is reported at t = 0.
		if start_overlapping {
			expect_close(t, hit.t, 0, "an overlapping pair is reported at t = 0")
			continue
		}
		testing.expectf(t, hit.t > 0, "a fresh hit must be after t = 0, got %g", hit.t)
		testing.expectf(t, hit.t <= 1.0 + EPS, "a hit must be within the step, got %g", hit.t)

		// No overlap strictly before t, overlap at t: that is what makes it the
		// FIRST contact.
		for s := 1; s < 32; s += 1 {
			f := f32(s) / 32.0
			if f < hit.t {
				testing.expectf(
					t,
					!overlaps_rect_strict(rect_offset(mover, delta * f), target),
					"overlapped before the reported impact, at t=%g (impact %g)",
					f,
					hit.t,
				)
			}
		}
		// At the reported t the two must be in contact. Same tolerance story
		// as the MTV above: `mover.min + delta * t` should equal the target
		// face exactly, so any gap is rounding, and any gap larger than EPS
		// is a real bug.
		testing.expectf(
			t,
			rect_gap(rect_offset(mover, delta * hit.t), target) <= EPS,
			"not touching at the reported impact t=%g, gap %g",
			hit.t,
			rect_gap(rect_offset(mover, delta * hit.t), target),
		)

		// The normal must be a unit axis pointing out of the contact, and
		// stepping along it must break the contact rather than deepen it.
		testing.expectf(
			t,
			close_to(abs(hit.normal.x) + abs(hit.normal.y), 1),
			"a sweep normal must be a unit axis, got (%g, %g)",
			hit.normal.x,
			hit.normal.y,
		)
		testing.expectf(
			t,
			!overlaps_rect_strict(rect_offset(mover, delta * hit.t + hit.normal * 0.01), target),
			"stepping along the normal should separate, not deepen",
		)
		testing.expectf(
			t,
			overlaps_rect_strict(rect_offset(mover, delta * hit.t - hit.normal * 0.01), target),
			"stepping against the normal should penetrate",
		)

		// A sweep that reports a hit must be a hit the single-mover form finds
		// too, since the pair form with a static b is the same computation.
		pair, pair_ok := sweep_rect_pair(mover, delta, target, Vec2{0, 0})
		testing.expect(t, pair_ok, "the pair form agrees that there is a contact")
		expect_close(t, pair.t, hit.t, "the pair form agrees on the time")
		expect_vec_close(t, pair.normal, hit.normal, "the pair form agrees on the normal")
	}
	testing.expectf(t, hits > 0, "the oracle should have produced some hits, got %d", hits)
	testing.expectf(t, misses > 0, "the oracle should have produced some misses, got %d", misses)
	// Every pass-through above asserted a hit, so a regression that only
	// sampled the endpoints would fail there. Prove the case really came up.
	testing.expectf(
		t,
		pass_throughs > 0,
		"the oracle should have produced pass-through steps, got %d",
		pass_throughs,
	)
}

@(test)
test_zero_allocation :: proc(t: ^testing.T) {
	// The package's headline claim: not one allocation, for any procedure,
	// with any input. A tracking allocator is installed for the whole workload
	// and the total allocation count must still be zero — not merely balanced
	// by a matching free.
	track: mem.Tracking_Allocator
	mem.tracking_allocator_init(&track, context.allocator)
	defer mem.tracking_allocator_destroy(&track)

	prev := context.allocator
	context.allocator = mem.tracking_allocator(&track)

	// Owned by the stack, not the heap: a slice of a local array, exactly
	// what a caller does with a broad-phase scratch buffer.
	rects := [32]Rect{}
	for i in 0 ..< len(rects) {
		rects[i] = rect_from_center_size(Vec2{f32(i % 6) * 3, f32(i / 6) * 3}, Vec2{2, 2})
	}
	boxes := [16]Box{}
	for i in 0 ..< len(boxes) {
		boxes[i] = box_from_center_size(
			Vec3{f32(i % 4) * 3, f32(i / 4) * 3, f32(i % 3)},
			Vec3{2, 2, 2},
		)
	}
	inv: [32]f32
	for i in 0 ..< len(inv) {
		inv[i] = 1
	}
	indices := [64]int{}
	visits: int
	probe := Rect {
		min = {-1, -1},
		max = {4, 4},
	}
	probe3 := Box {
		min = {-1, -1, -1},
		max = {4, 4, 2},
	}
	marker := Rect {
		min = {5, 5},
		max = {6, 6},
	}
	marker3 := Box {
		min = {5, 5, 5},
		max = {6, 6, 6},
	}

	// Basic queries.
	for r in rects {
		_ = rect_center(r)
		_ = rect_size(r)
		_ = rect_half_extent(r)
		_ = rect_area(r)
		_ = rect_is_valid(r)
		_ = rect_is_degenerate(r)
		_ = rect_normalized(r)
		_ = rect_offset(r, Vec2{1, 1})
		_ = rect_grow(r, 0.5)
		_ = rect_contains_point(r, Vec2{0, 0})
		_ = rect_closest_point(r, Vec2{-5, 7})
		_ = rect_distance_squared(r, Vec2{-5, 7})
		_ = rect_union(r, marker)
		_ = rect_from_min_size(r.min, rect_size(r))
		_ = rect_from_center_size(rect_center(r), rect_size(r))
		_ = rect_from_center_half_extent(rect_center(r), rect_half_extent(r))
	}
	for b in boxes {
		_ = box_center(b)
		_ = box_size(b)
		_ = box_half_extent(b)
		_ = box_volume(b)
		_ = box_is_valid(b)
		_ = box_is_degenerate(b)
		_ = box_normalized(b)
		_ = box_offset(b, Vec3{1, 1, 1})
		_ = box_grow(b, 0.5)
		_ = box_contains_point(b, Vec3{0, 0, 0})
		_ = box_closest_point(b, Vec3{-5, 7, 2})
		_ = box_distance_squared(b, Vec3{-5, 7, 2})
		_ = box_union(b, marker3)
	}
	_ = rect_contains_rect(probe, marker)
	_ = box_contains_box(probe3, marker3)

	// Static intersection.
	for r in rects {
		_ = overlaps_rect(r, probe)
		_ = overlaps_rect_strict(r, probe)
		_, _ = intersection_rect(r, probe)
		_ = intersection_area_rect(r, probe)
		_, _ = mtv_rect(r, probe)
	}
	for b in boxes {
		_ = overlaps_box(b, probe3)
		_ = overlaps_box_strict(b, probe3)
		_, _ = intersection_box(b, probe3)
		_ = intersection_volume_box(b, probe3)
		_, _ = mtv_box(b, probe3)
	}
	_, _ = penetration_axis(0, 1, 0.5, 2)

	// Ray casts.
	_, _ = raycast_rect(Ray2{origin = {-10, -10}, dir = {1, 1}}, probe)
	_, _ = raycast_rect(Ray2{origin = {-10, -10}, dir = {1, 1}}, probe, t_max = 4)
	_, _ = raycast_rect(Ray2{origin = {0, 0}, dir = {0, 0}}, probe)
	_, _ = raycast_box(Ray3{origin = {-10, -10, -10}, dir = {1, 1, 1}}, probe3)

	// Sweeps and resolution, including the in-place forms.
	for r in rects {
		_, _ = sweep_rect(r, Vec2{20, 0}, probe)
		_, _ = sweep_rect_pair(r, Vec2{20, 0}, marker, Vec2{-5, 5})
		moved := r
		_, _ = resolve_rect(&moved, probe)
		_, _ = resolve_rect(&moved, probe, slop = 0.1, bias = 0.01)
		_, _ = resolve_rect_sweep(&moved, Vec2{20, 0}, probe)
		_, _ = resolve_rect_sweep(&moved, Vec2{20, 0}, probe, bias = 0.01)
		_ = slide_velocity(Vec2{3, 4}, Vec2{1, 0})
	}
	for b in boxes {
		_, _ = sweep_box(b, Vec3{20, 0, 0}, probe3)
		_, _ = sweep_box_pair(b, Vec3{20, 0, 0}, marker3, Vec3{0, 0, -5})
		moved := b
		_, _ = resolve_box(&moved, probe3)
		_, _ = resolve_box(&moved, probe3, slop = 0.1, bias = 0.01)
		_, _ = resolve_box_sweep(&moved, Vec3{20, 0, 0}, probe3)
		_ = slide_velocity(Vec3{3, 4, 5}, Vec3{0, 0, 1})
	}
	for i in 0 ..< len(rects) {
		for j in i + 1 ..< len(rects) {
			_, _ = resolve_rect_pair(&rects[i], &rects[j], inv[0], inv[0])
		}
	}
	for i in 0 ..< len(boxes) {
		for j in i + 1 ..< len(boxes) {
			_, _ = resolve_box_pair(&boxes[i], &boxes[j], inv[0], inv[0])
		}
	}

	// Broad phase: the buffer-filling form, the callback form, and the solver.
	_ = overlap_rect_indices(probe, rects[:], indices[:])
	_ = overlap_rect_indices(probe, rects[:], indices[:], strict = true)
	_ = overlap_box_indices(probe3, boxes[:], indices[:])
	_ = overlap_box_indices(probe3, boxes[:], indices[:], strict = true)
	_, _ = overlaps_rect_any(probe, rects[:])
	_, _ = overlaps_box_any(probe3, boxes[:])
	visits = 0
	for_each_rect_overlap(probe, rects[:], user_data = &visits, visit = counting_visit_rect)
	visits = 0
	for_each_box_overlap(probe3, boxes[:], user_data = &visits, visit = counting_visit_box)
	_ = relax_rects(rects[:], inv[:])
	_ = relax_boxes(boxes[:], inv[:])

	allocs := track.total_allocation_count
	live := len(track.allocation_map)
	context.allocator = prev

	testing.expectf(t, allocs == 0, "the package allocated %d times, expected 0", allocs)
	testing.expectf(t, live == 0, "%d allocations were still live, expected 0", live)
}

// The two callbacks below are the minimal broad-phase visitors the
// zero-allocation test needs: they only count, so their user_data can be a
// plain int pointer. The rect and box forms are separate procs because Odin
// has no generics on a proc type, so one cannot serve both.
counting_visit_rect :: proc(counter: ^int, index: int, rect: Rect) -> bool {
	counter^ += 1
	return true
}

counting_visit_box :: proc(counter: ^int, index: int, b: Box) -> bool {
	counter^ += 1
	return true
}
