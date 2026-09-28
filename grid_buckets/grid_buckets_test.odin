package grid_buckets

import "core:math/rand"
import "core:mem"
import "core:slice"
import "core:testing"

// ---------------------------------------------------------------------------
// Helpers.
// ---------------------------------------------------------------------------

// rect builds a closed Cell_Rect from two corners, the way every test
// below wants to spell one.
@(private = "file")
rect :: proc(x0, y0, x1, y1: i32) -> Cell_Rect(i32) {
	return Cell_Rect(i32){min = {x = x0, y = y0}, max = {x = x1, y = y1}}
}

// cell spells a Cell(i32) so the polymorphic geometry helpers can infer C
// from a bare literal's absence.
@(private = "file")
cell :: proc(x, y: i32) -> Cell(i32) {
	return Cell(i32){x = x, y = y}
}

// collect_ids gathers a query's results through for_each, so the tests
// exercise the workhorse rather than the wrappers.
@(private = "file")
collect_ids :: proc(g: ^Grid(i32, int), r: Cell_Rect(i32), out: ^[dynamic]int) -> []int {
	for_each(g, r, out, proc(out: ^[dynamic]int, data: int, handle: i32) -> bool {
		append(out, data)
		return true
	})
	return out[:]
}

// expect_same_ids asserts got and want hold the same set of ids. Results
// are unordered by contract, so both sides are sorted before comparing.
@(private = "file")
expect_same_ids :: proc(t: ^testing.T, got: []int, want: []int, what: string) {
	slice.sort_by(got, proc(a, b: int) -> bool {return a < b})
	slice.sort_by(want, proc(a, b: int) -> bool {return a < b})
	testing.expectf(
		t,
		len(got) == len(want),
		"%s: got %d ids %v, want %d ids %v",
		what,
		len(got),
		got,
		len(want),
		want,
	)
	for i in 0 ..< min(len(got), len(want)) {
		testing.expectf(
			t,
			got[i] == want[i],
			"%s: id mismatch at %d: got %d, want %d",
			what,
			i,
			got[i],
			want[i],
		)
	}
}

// id_range builds 0..<n as a freshly allocated slice the caller frees.
@(private = "file")
id_range :: proc(n: int) -> []int {
	out := make([]int, n, context.allocator)
	for i in 0 ..< n {
		out[i] = i
	}
	return out
}

// live_allocation_count counts the blocks still live in a tracking
// allocator.
@(private = "file")
live_allocation_count :: proc(track: ^mem.Tracking_Allocator) -> int {
	n := 0
	for _, _ in track.allocation_map {
		n += 1
	}
	return n
}

@(private = "file")
seed_context :: proc(state: ^rand.Xoshiro256_Random_State, seed: u64) -> (gen: rand.Generator) {
	gen = rand.xoshiro256_random_generator(state)
	rand.reset_u64(seed, gen)
	return
}

// ---------------------------------------------------------------------------
// Geometry helpers and lifecycle.
// ---------------------------------------------------------------------------

@(test)
test_geometry_helpers :: proc(t: ^testing.T) {
	testing.expect(t, cell_equal(cell(1, 2), cell(1, 2)) == true, "identical cells are equal")
	testing.expect(t, !cell_equal(cell(1, 2), cell(2, 1)), "swapped cells are not equal")

	testing.expect(
		t,
		cell_lt(cell(0, 5), cell(1, 5)) == true,
		"raster order: x decides within a row",
	)
	testing.expect(
		t,
		cell_lt(cell(9, 0), cell(0, 1)) == true,
		"raster order: y decides between rows",
	)
	testing.expect(t, !cell_lt(cell(1, 1), cell(1, 1)), "a cell is not before itself")

	testing.expect_value(t, cell_rect_area(rect(0, 0, 0, 0)), 1)
	testing.expect_value(t, cell_rect_area(rect(2, 3, 5, 8)), 4 * 6)
	testing.expect_value(t, cell_rect_area(rect(4, 4, 1, 1)), 0)
	testing.expect_value(t, cell_rect_area(rect(4, 1, 1, 9)), 0)

	testing.expect(t, cell_rect_is_empty(rect(4, 1, 1, 9)) == true, "inverted x is empty")
	testing.expect(t, cell_rect_is_empty(rect(1, 9, 9, 1)) == true, "inverted y is empty")
	testing.expect(t, !cell_rect_is_empty(rect(1, 1, 1, 1)), "a single cell is not empty")

	testing.expect(
		t,
		cell_rect_contains(rect(2, 2, 5, 5), cell(2, 2)) == true,
		"min corner is inclusive",
	)
	testing.expect(
		t,
		cell_rect_contains(rect(2, 2, 5, 5), cell(5, 5)) == true,
		"max corner is inclusive",
	)
	testing.expect(
		t,
		!cell_rect_contains(rect(2, 2, 5, 5), cell(1, 2)),
		"just outside min is not contained",
	)
	testing.expect(
		t,
		!cell_rect_contains(rect(2, 2, 5, 5), cell(6, 5)),
		"just outside max is not contained",
	)

	testing.expect(
		t,
		cell_rect_intersects(rect(0, 0, 2, 2), rect(2, 2, 4, 4)) == true,
		"touching corners intersect",
	)
	testing.expect(
		t,
		cell_rect_intersects(rect(0, 0, 5, 5), rect(1, 1, 2, 2)) == true,
		"containment intersects",
	)
	testing.expect(
		t,
		!cell_rect_intersects(rect(0, 0, 1, 1), rect(2, 0, 3, 1)),
		"adjacent rects do not",
	)
	testing.expect(
		t,
		!cell_rect_intersects(rect(0, 0, 1, 1), rect(0, 2, 1, 3)),
		"one row apart does not",
	)

	testing.expect(
		t,
		cell_rect_equal(rect(1, 2, 3, 4), rect(1, 2, 3, 4)) == true,
		"same rects are equal",
	)
	testing.expect(
		t,
		!cell_rect_equal(rect(1, 2, 3, 4), rect(1, 2, 3, 5)),
		"one cell apart is not equal",
	)
}

// The size-class helpers are closed-form bit tricks, so they get a test of
// their own. The table covers the boundaries where a rounding mistake would
// show up -- 1, an exact power of two, and one past it -- and the sweep
// cross-checks both against the obvious doubling loops over a range wide
// enough to cross every class boundary the pool can reach at its default
// max_span, plus a good deal beyond.
@(test)
test_size_class_helpers :: proc(t: ^testing.T) {
	// n, ceil_log2, highest_pow2
	cases := []struct {
		n, up, down: int,
	} {
		{1, 0, 1},
		{2, 1, 2},
		{3, 2, 2},
		{4, 2, 4},
		{5, 3, 4},
		{7, 3, 4},
		{8, 3, 8},
		{9, 4, 8},
		{15, 4, 8},
		{16, 4, 16},
		{17, 5, 16},
		{31, 5, 16},
		{32, 5, 32},
		{255, 8, 128},
		{256, 8, 256},
		{257, 9, 256},
		{1 << 20, 20, 1 << 20},
		{(1 << 20) + 1, 21, 1 << 20},
	}
	for tc in cases {
		testing.expectf(
			t,
			ceil_log2(tc.n) == tc.up,
			"ceil_log2(%d) = %d, want %d",
			tc.n,
			ceil_log2(tc.n),
			tc.up,
		)
		testing.expectf(
			t,
			highest_pow2(tc.n) == tc.down,
			"highest_pow2(%d) = %d, want %d",
			tc.n,
			highest_pow2(tc.n),
			tc.down,
		)
	}

	for n in 1 ..= 4096 {
		up, p := 0, 1
		for p < n {
			p <<= 1
			up += 1
		}
		down, q := 1, 1
		for (q << 1) <= n {
			q <<= 1
			down = q
		}
		testing.expectf(t, ceil_log2(n) == up, "ceil_log2(%d) = %d, want %d", n, ceil_log2(n), up)
		testing.expectf(
			t,
			highest_pow2(n) == down,
			"highest_pow2(%d) = %d, want %d",
			n,
			highest_pow2(n),
			down,
		)
	}
}

@(test)
test_init_defaults :: proc(t: ^testing.T) {
	testing.expect(t, Default_Max_Span == 256, "Default_Max_Span should be 256")

	g: Grid(i32, int)
	init(&g, 16, 24) // default max_span and default context allocator
	defer destroy(&g)

	testing.expect_value(t, g.width, 16)
	testing.expect_value(t, g.height, 24)
	testing.expect_value(t, g.max_span, Default_Max_Span)
	testing.expect_value(t, cell_count(&g), 16 * 24)
	testing.expect_value(t, count(&g), 0)
	testing.expect_value(t, entry_count(&g), 0)

	// a custom max_span rounds its size classes up
	g2: Grid(i32, int)
	init(&g2, 8, 8, max_span = 5)
	defer destroy(&g2)
	testing.expect_value(t, g2.max_span, 5)
	testing.expect_value(t, g2.classes, ceil_log2(5) + 1)
	testing.expect_value(t, ceil_log2(5) + 1, 4)

	// in_bounds and occupancy agree on the edges
	testing.expect(t, in_bounds(&g, cell(0, 0)) == true, "origin is in bounds")
	testing.expect(t, in_bounds(&g, cell(15, 23)) == true, "far corner is in bounds")
	testing.expect(t, !in_bounds(&g, cell(16, 23)), "one past the width is out")
	testing.expect(t, !in_bounds(&g, cell(15, 24)), "one past the height is out")
	testing.expect(t, !in_bounds(&g, cell(-1, 0)), "negative x is out")
	testing.expect_value(t, occupancy(&g, cell(0, 0)), 0)
	testing.expect_value(t, occupancy(&g, cell(16, 24)), 0)
}

@(test)
test_uninitialized_is_a_noop :: proc(t: ^testing.T) {
	g: Grid(i32, int) // never initialized

	h := attach(&g, rect(0, 0, 1, 1), 7)
	testing.expect(t, h == nil_index(i32), "attach on an uninitialized grid returns nil")
	testing.expect(t, !detach(&g, 0), "detach on an uninitialized grid reports false")
	testing.expect(
		t,
		!move(&g, 0, rect(0, 0, 0, 0)),
		"move on an uninitialized grid reports false",
	)
	testing.expect(t, !is_attached(&g, 0), "is_attached on an uninitialized grid is false")
	_, ok := handle_rect(&g, 0)
	testing.expect(t, !ok, "handle_rect on an uninitialized grid reports not found")
	testing.expect_value(t, count(&g), 0)

	got := query(&g, rect(0, 0, 3, 3))
	defer delete(got)
	testing.expect_value(t, len(got), 0)

	clear(&g) // no-op
	destroy(&g) // safe
}

@(test)
test_reinit_frees_the_previous_grid :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	mem.tracking_allocator_init(&track, context.allocator)
	defer mem.tracking_allocator_destroy(&track)
	prev := context.allocator
	context.allocator = mem.tracking_allocator(&track)
	defer context.allocator = prev

	g: Grid(i32, int)
	init(&g, 32, 32)
	for i in 0 ..< 20 {
		attach(&g, rect(i32(i) % 8, 0, i32(i) % 8, 3), i)
	}
	got := query(&g, rect(0, 0, 31, 31))
	delete(got)
	testing.expect_value(t, count(&g), 20)

	// re-init for a different grid must free the old one, not leak it
	init(&g, 8, 8, max_span = 4)
	testing.expect_value(t, count(&g), 0)
	testing.expect_value(t, entry_count(&g), 0)
	testing.expect_value(t, cell_count(&g), 64)
	testing.expect_value(t, g.max_span, 4)

	attach(&g, rect(0, 0, 0, 0), 99)
	testing.expect_value(t, count(&g), 1)
	destroy(&g)

	testing.expectf(
		t,
		live_allocation_count(&track) == 0,
		"%v allocations leaked",
		live_allocation_count(&track),
	)
}

// ---------------------------------------------------------------------------
// Attach / detach / move.
// ---------------------------------------------------------------------------

@(test)
test_attach_single_cell :: proc(t: ^testing.T) {
	g: Grid(i32, int)
	init(&g, 16, 16)
	defer destroy(&g)

	h := attach(&g, rect(3, 4, 3, 4), 42)
	testing.expect(t, h != nil_index(i32), "a live handle is not nil")
	testing.expect(t, is_attached(&g, h) == true, "the handle is attached")

	testing.expect_value(t, count(&g), 1)
	testing.expect_value(t, entry_count(&g), 1)
	testing.expect_value(t, occupancy(&g, cell(3, 4)), 1)
	testing.expect_value(t, occupancy(&g, cell(3, 5)), 0)
	testing.expect_value(t, occupancy(&g, cell(4, 4)), 0)

	got_rect, ok := handle_rect(&g, h)
	testing.expect(
		t,
		ok && cell_rect_equal(got_rect, rect(3, 4, 3, 4)),
		"handle_rect round-trips the rect",
	)

	testing.expect(t, detach(&g, h) == true, "detach reports success")
	testing.expect_value(t, count(&g), 0)
	testing.expect_value(t, entry_count(&g), 0)
	testing.expect_value(t, occupancy(&g, cell(3, 4)), 0)
	testing.expect(t, !is_attached(&g, h), "a detached handle is not attached")
	testing.expect(t, !detach(&g, h), "detaching twice reports false")
	testing.expect(t, !detach(&g, nil_index(i32)), "detaching nil reports false")
}

@(test)
test_attach_multi_cell_occupies_every_cell :: proc(t: ^testing.T) {
	g: Grid(i32, int)
	init(&g, 16, 16)
	defer destroy(&g)

	h := attach(&g, rect(2, 2, 3, 3), 1) // 2x2
	testing.expect_value(t, entry_count(&g), 4)
	testing.expect_value(t, count(&g), 1)
	for y in 2 ..= 3 {
		for x in 2 ..= 3 {
			testing.expectf(
				t,
				occupancy(&g, cell(i32(x), i32(y))) == 1,
				"cell (%d,%d) should hold the object",
				x,
				y,
			)
		}
	}
	testing.expect_value(t, occupancy(&g, cell(1, 1)), 0)
	testing.expect_value(t, occupancy(&g, cell(4, 2)), 0)

	// a wide run
	h2 := attach(&g, rect(6, 6, 10, 6), 2) // 5x1
	testing.expect_value(t, entry_count(&g), 9)
	for x in 6 ..= 10 {
		testing.expectf(
			t,
			occupancy(&g, cell(i32(x), 6)) == 1,
			"cell (%d,6) should hold the wide object",
			x,
		)
	}

	testing.expect(t, detach(&g, h) == true, "detach the 2x2")
	testing.expect_value(t, entry_count(&g), 5)
	testing.expect(t, detach(&g, h2) == true, "detach the wide one")
	testing.expect_value(t, entry_count(&g), 0)
}

@(test)
test_detach_clears_every_covered_cell :: proc(t: ^testing.T) {
	g: Grid(i32, int)
	init(&g, 16, 16)
	defer destroy(&g)

	// two overlapping objects so each cell holds a real chain
	big := attach(&g, rect(1, 1, 4, 4), 1) // 4x4
	small := attach(&g, rect(3, 3, 3, 3), 2) // inside the corner of the big one
	testing.expect_value(t, count(&g), 2)

	testing.expect(t, detach(&g, big) == true, "detach the big object")
	testing.expect_value(t, count(&g), 1)
	// the big object's cells are empty except the one the survivor sits in
	for y in 1 ..= 4 {
		for x in 1 ..= 4 {
			want := x == 3 && y == 3 ? 1 : 0
			testing.expectf(
				t,
				occupancy(&g, cell(i32(x), i32(y))) == want,
				"cell (%d,%d): got occupancy %d, want %d",
				x,
				y,
				occupancy(&g, cell(i32(x), i32(y))),
				want,
			)
		}
	}
	// the survivor is still reachable and still unique
	got := query(&g, rect(3, 3, 3, 3))
	defer delete(got)
	testing.expectf(
		t,
		len(got) == 1 && got[0] == 2,
		"survivor should be alone in its cell, got %v",
		got,
	)

	testing.expect(t, detach(&g, small) == true, "detach the survivor")
	testing.expect_value(t, entry_count(&g), 0)
}

@(test)
test_move_rebuckets :: proc(t: ^testing.T) {
	g: Grid(i32, int)
	init(&g, 16, 16)
	defer destroy(&g)

	h := attach(&g, rect(1, 1, 2, 2), 5) // 2x2 at (1,1)
	testing.expect_value(t, entry_count(&g), 4)

	testing.expect(t, move(&g, h, rect(8, 8, 9, 9)) == true, "move reports success")
	testing.expect_value(t, count(&g), 1)
	testing.expect_value(t, entry_count(&g), 4)
	testing.expect(t, is_attached(&g, h) == true, "the handle survives the move")

	// the old cells are empty, the new ones hold it
	for y in 1 ..= 2 {
		for x in 1 ..= 2 {
			testing.expectf(
				t,
				occupancy(&g, cell(i32(x), i32(y))) == 0,
				"old cell (%d,%d) should be empty",
				x,
				y,
			)
		}
	}
	for y in 8 ..= 9 {
		for x in 8 ..= 9 {
			testing.expectf(
				t,
				occupancy(&g, cell(i32(x), i32(y))) == 1,
				"new cell (%d,%d) should hold it",
				x,
				y,
			)
		}
	}

	// the payload survives too
	got := query(&g, rect(8, 8, 9, 9))
	defer delete(got)
	testing.expectf(t, len(got) == 1 && got[0] == 5, "moved object keeps its data, got %v", got)

	// a move that changes the span size
	testing.expect(t, move(&g, h, rect(8, 8, 12, 8)) == true, "widen the object")
	testing.expect_value(t, entry_count(&g), 5)
	testing.expect_value(t, occupancy(&g, cell(12, 8)), 1)
	testing.expect_value(t, occupancy(&g, cell(9, 8)), 1)

	// a move to a different rect that clamps to the same cells is a no-op
	// that still reports success and keeps the handle
	testing.expect(t, move(&g, h, rect(8, 8, 12, 8)) == true, "same-rect move succeeds")
	testing.expect(t, is_attached(&g, h) == true, "same-rect move keeps the handle")
	testing.expect_value(t, entry_count(&g), 5)

	testing.expect(
		t,
		!move(&g, nil_index(i32), rect(0, 0, 0, 0)),
		"moving a nil handle reports false",
	)
	testing.expect_value(t, count(&g), 1)
}

@(test)
test_move_to_the_same_rect_is_a_noop :: proc(t: ^testing.T) {
	g: Grid(i32, int)
	init(&g, 8, 8)
	defer destroy(&g)

	h := attach(&g, rect(0, 0, 1, 1), 1)
	pool := len(g.entries)
	testing.expect(t, move(&g, h, rect(0, 0, 1, 1)) == true, "same-rect move reports success")
	testing.expect_value(t, entry_count(&g), 4)
	testing.expect_value(t, occupancy(&g, cell(0, 0)), 1)
	// a no-op move must not churn the pool
	testing.expect_value(t, len(g.entries), pool)

	// this one really moves
	testing.expect(t, move(&g, h, rect(4, 4, 4, 4)) == true, "real move")
	testing.expect_value(t, occupancy(&g, cell(0, 0)), 0)
	testing.expect_value(t, occupancy(&g, cell(4, 4)), 1)
}

// Two different rects can cover exactly the same cells — one inside the
// field, one hanging off it. The cells are already right, but the stored
// rect is not, so move has to relink rather than take the no-op path, or
// handle_rect would keep reporting a rect the host has moved on from.
@(test)
test_move_updates_an_off_grid_rect_over_unchanged_cells :: proc(t: ^testing.T) {
	g: Grid(i32, int)
	init(&g, 8, 8)
	defer destroy(&g)

	h := attach(&g, rect(0, 0, 1, 1), 1)
	testing.expect(t, move(&g, h, rect(-5, -5, 1, 1)) == true, "off-grid move reports success")
	testing.expect_value(t, entry_count(&g), 4)
	testing.expect_value(t, occupancy(&g, cell(0, 0)), 1)
	testing.expect_value(t, occupancy(&g, cell(1, 1)), 1)

	stored, ok := handle_rect(&g, h)
	testing.expect(t, ok == true, "the handle survives the move")
	testing.expect(
		t,
		cell_rect_equal(stored, rect(-5, -5, 1, 1)),
		"the host's rect, unclamped, is what is stored",
	)

	// and it is still indexed exactly where it was
	seen: [dynamic]int
	collect_ids(&g, rect(0, 0, 1, 1), &seen)
	expect_same_ids(t, seen[:], []int{1}, "the moved object is still in the same four cells")
	delete(seen)
}

// ---------------------------------------------------------------------------
// The core contract: unique results.
// ---------------------------------------------------------------------------

@(test)
test_query_returns_each_object_once :: proc(t: ^testing.T) {
	g: Grid(i32, int)
	init(&g, 16, 16)
	defer destroy(&g)

	// One 2x2 object, queried by a 2x2 range that contains all four of its
	// cells. A naive per-cell scan yields it four times; this is the single
	// most important thing the package promises.
	attach(&g, rect(5, 5, 6, 6), 1)

	seen: [dynamic]int
	defer delete(seen)
	collect_ids(&g, rect(5, 5, 6, 6), &seen)
	testing.expectf(
		t,
		len(seen) == 1,
		"a 2x2 object under a 2x2 query must appear once, got %d",
		len(seen),
	)
	if len(seen) == 1 {
		testing.expect_value(t, seen[0], 1)
	}

	// Even a 4x4 query over a 2x2 object sees it once.
	resize(&seen, 0)
	collect_ids(&g, rect(4, 4, 7, 7), &seen)
	testing.expectf(
		t,
		len(seen) == 1,
		"a 4x4 query over a 2x2 object must appear once, got %d",
		len(seen),
	)

	// A single-cell query on one of its cells also sees it once.
	resize(&seen, 0)
	collect_ids(&g, rect(5, 5, 5, 5), &seen)
	testing.expectf(
		t,
		len(seen) == 1,
		"a corner cell of the object must find it once, got %d",
		len(seen),
	)

	// A query that misses the object entirely finds nothing.
	resize(&seen, 0)
	collect_ids(&g, rect(0, 0, 4, 4), &seen)
	testing.expectf(t, len(seen) == 0, "a non-overlapping query must be empty, got %d", len(seen))
}

@(test)
test_query_unique_across_many_overlapping_objects :: proc(t: ^testing.T) {
	g: Grid(i32, int)
	init(&g, 32, 32)
	defer destroy(&g)

	// A 5x5 lattice of 3x3 objects on a 4-cell pitch: every object overlaps
	// four of its neighbours, so a window query hits the same object from up
	// to nine different cells.
	for i in 0 ..< 25 {
		x := i32(i % 5) * 4
		y := i32(i / 5) * 4
		attach(&g, rect(x, y, x + 2, y + 2), i)
	}
	testing.expect_value(t, count(&g), 25)
	testing.expect_value(t, entry_count(&g), 25 * 9)

	// The middle object (12,12) is covered by 9 entries and must still come
	// back exactly once.
	seen: [dynamic]int
	defer delete(seen)
	collect_ids(&g, rect(12, 12, 12, 12), &seen)
	testing.expectf(
		t,
		len(seen) == 1,
		"the object under (12,12) must appear once, got %d",
		len(seen),
	)
	if len(seen) == 1 {
		// The lattice is 4-cell pitched and each object is 3x3, so the only
		// object covering (12,12) is the one whose corner is there: id 18.
		testing.expect_value(t, seen[0], 18)
	}

	// A 6x6 window at (6,6)-(11,11) reaches the four objects whose corners
	// are at (4,4), (4,8), (8,4) and (8,8) — ids 6, 7, 11 and 12 — and each
	// appears once no matter how many of its cells are inside the window.
	resize(&seen, 0)
	collect_ids(&g, rect(6, 6, 11, 11), &seen)
	expect_same_ids(t, seen[:], []int{6, 7, 11, 12}, "overlapping window")

	// The whole grid: every object exactly once.
	resize(&seen, 0)
	collect_ids(&g, rect(0, 0, 31, 31), &seen)
	want2 := id_range(25)
	defer delete(want2)
	expect_same_ids(t, seen[:], want2, "whole grid")
}

@(test)
test_query_range_edges :: proc(t: ^testing.T) {
	g: Grid(i32, int)
	init(&g, 8, 8)
	defer destroy(&g)

	attach(&g, rect(0, 0, 0, 0), 1) // origin corner
	attach(&g, rect(7, 7, 7, 7), 2) // far corner
	attach(&g, rect(0, 7, 0, 7), 3) // top-left corner
	attach(&g, rect(7, 0, 7, 0), 4) // bottom-right corner
	attach(&g, rect(3, 3, 3, 3), 5) // middle
	attach(&g, rect(2, 2, 5, 5), 6) // contains the middle object

	seen: [dynamic]int
	defer delete(seen)

	// a single corner cell
	collect_ids(&g, rect(0, 0, 0, 0), &seen)
	expect_same_ids(t, seen[:], []int{1}, "origin cell")
	resize(&seen, 0)

	collect_ids(&g, rect(7, 7, 7, 7), &seen)
	expect_same_ids(t, seen[:], []int{2}, "far corner cell")
	resize(&seen, 0)

	// an inverted rect covers nothing
	collect_ids(&g, rect(5, 0, 2, 7), &seen)
	testing.expectf(t, len(seen) == 0, "inverted rect must be empty, got %d", len(seen))
	resize(&seen, 0)

	collect_ids(&g, rect(0, 5, 7, 2), &seen)
	testing.expectf(t, len(seen) == 0, "inverted y rect must be empty, got %d", len(seen))
	resize(&seen, 0)

	// a range entirely outside the grid
	collect_ids(&g, rect(100, 100, 200, 200), &seen)
	testing.expectf(t, len(seen) == 0, "off-grid query must be empty, got %d", len(seen))
	resize(&seen, 0)

	// a range straddling the grid edge still finds what is inside it
	collect_ids(&g, rect(-100, -100, 0, 0), &seen)
	expect_same_ids(t, seen[:], []int{1}, "query straddling the origin")
	resize(&seen, 0)

	// the whole grid finds all six, which were attached with ids 1..6
	collect_ids(&g, rect(0, 0, 7, 7), &seen)
	expect_same_ids(t, seen[:], []int{1, 2, 3, 4, 5, 6}, "whole grid")
}

@(test)
test_query_after_detach_is_clean :: proc(t: ^testing.T) {
	g: Grid(i32, int)
	init(&g, 16, 16)
	defer destroy(&g)

	h := attach(&g, rect(4, 4, 6, 6), 1)
	attach(&g, rect(5, 5, 5, 5), 2) // fully inside the first one

	seen: [dynamic]int
	defer delete(seen)
	collect_ids(&g, rect(0, 0, 15, 15), &seen)
	expect_same_ids(t, seen[:], []int{1, 2}, "two objects")
	resize(&seen, 0)

	detach(&g, h)
	collect_ids(&g, rect(0, 0, 15, 15), &seen)
	expect_same_ids(t, seen[:], []int{2}, "only the survivor")
	resize(&seen, 0)

	detach(&g, h) // already gone
	collect_ids(&g, rect(4, 4, 6, 6), &seen)
	testing.expectf(t, len(seen) == 1 && seen[0] == 2, "the survivor is still there, got %v", seen)
}

// ---------------------------------------------------------------------------
// Overflow: objects too large, or entirely outside the grid.
// ---------------------------------------------------------------------------

@(test)
test_span_cap_sends_huge_objects_to_the_overflow_list :: proc(t: ^testing.T) {
	g: Grid(i32, int)
	init(&g, 32, 32, max_span = 4)
	defer destroy(&g)

	// exactly max_span cells stays inline
	small_fit := attach(&g, rect(1, 1, 2, 2), 1) // 4 cells
	testing.expect_value(t, entry_count(&g), 4)
	testing.expect_value(t, occupancy(&g, cell(1, 1)), 1)

	// one cell more goes to the overflow list and costs a single entry
	huge := attach(&g, rect(10, 10, 12, 12), 2) // 9 cells > 4
	testing.expect_value(t, count(&g), 2)
	testing.expect_value(t, entry_count(&g), 5)
	// it is in no cell at all
	for y in 10 ..= 12 {
		for x in 10 ..= 12 {
			testing.expectf(
				t,
				occupancy(&g, cell(i32(x), i32(y))) == 0,
				"cell (%d,%d) must stay empty for an overflow object",
				x,
				y,
			)
		}
	}

	// but it is still found, exactly once, by any query it intersects
	seen: [dynamic]int
	defer delete(seen)
	collect_ids(&g, rect(11, 11, 11, 11), &seen)
	expect_same_ids(t, seen[:], []int{2}, "overflow object under a query of its centre")
	resize(&seen, 0)

	collect_ids(&g, rect(0, 0, 31, 31), &seen)
	expect_same_ids(t, seen[:], []int{1, 2}, "overflow object in a whole-grid query")
	resize(&seen, 0)

	// and a query it does not intersect finds nothing
	// A window that intersects neither object finds nothing. Note that
	// (0,0)-(3,3) would not do: it overlaps the 2x2 object at (1,1).
	collect_ids(&g, rect(20, 20, 25, 25), &seen)
	testing.expectf(t, len(seen) == 0, "a distant window must find nothing, got %d", len(seen))
	resize(&seen, 0)

	// the overflow object's handle rect is still reported, and it can move
	// back down into the cells
	got_rect, ok := handle_rect(&g, huge)
	testing.expect(
		t,
		ok && cell_rect_equal(got_rect, rect(10, 10, 12, 12)),
		"overflow handle_rect",
	)

	testing.expect(t, move(&g, huge, rect(20, 20, 20, 20)) == true, "shrink the overflow object")
	testing.expect_value(t, entry_count(&g), 5)
	testing.expect_value(t, occupancy(&g, cell(20, 20)), 1)
	collect_ids(&g, rect(20, 20, 20, 20), &seen)
	expect_same_ids(t, seen[:], []int{2}, "the shrunken object is now an ordinary one")
	resize(&seen, 0)

	// and back out again
	testing.expect(t, move(&g, huge, rect(5, 5, 9, 9)) == true, "grow it past the cap again")
	testing.expect_value(t, entry_count(&g), 5)
	collect_ids(&g, rect(7, 7, 7, 7), &seen)
	expect_same_ids(t, seen[:], []int{2}, "re-grown overflow object is still found")
	resize(&seen, 0)

	testing.expect(t, detach(&g, huge) == true, "detach the overflow object")
	testing.expect_value(t, entry_count(&g), 4)
	collect_ids(&g, rect(0, 0, 31, 31), &seen)
	expect_same_ids(t, seen[:], []int{1}, "only the inline object is left")
	resize(&seen, 0)

	testing.expect(t, detach(&g, small_fit) == true, "detach the inline object")
	testing.expect_value(t, entry_count(&g), 0)
}

@(test)
test_object_outside_the_grid_is_tracked_but_never_returned :: proc(t: ^testing.T) {
	g: Grid(i32, int)
	init(&g, 16, 16)
	defer destroy(&g)

	// partly inside: clamps to a single in-grid cell
	partial := attach(&g, rect(15, 15, 40, 40), 1)
	testing.expect_value(t, count(&g), 1)
	testing.expect_value(t, entry_count(&g), 1)
	testing.expect_value(t, occupancy(&g, cell(15, 15)), 1)

	// handle_rect round-trips the rect as given, not the in-grid part: the
	// host put the object there, and that is what a query off the grid has
	// to be tested against.
	got_rect, ok := handle_rect(&g, partial)
	testing.expect(
		t,
		ok && cell_rect_equal(got_rect, rect(15, 15, 40, 40)),
		"handle_rect round-trips the unclamped rect",
	)

	// entirely outside: no cell, so the overflow path
	outside := attach(&g, rect(100, 100, 200, 200), 2)
	testing.expect_value(t, count(&g), 2)
	testing.expect_value(t, entry_count(&g), 2)
	testing.expect_value(t, occupancy(&g, cell(0, 0)), 0)

	// a negative rect that misses the grid entirely
	negative := attach(&g, rect(-50, -50, -10, -10), 3)
	testing.expect_value(t, count(&g), 3)

	seen: [dynamic]int
	defer delete(seen)
	collect_ids(&g, rect(0, 0, 15, 15), &seen)
	expect_same_ids(
		t,
		seen[:],
		[]int{1},
		"only the partially-overlapping object is in a grid query",
	)
	resize(&seen, 0)

	// An off-grid query matches nothing: it is pulled back to the field's
	// edge, and no object outside the field is indexed.
	collect_ids(&g, rect(150, 150, 160, 160), &seen)
	testing.expectf(t, len(seen) == 0, "an off-grid query must find nothing, got %v", seen)
	resize(&seen, 0)

	collect_ids(&g, rect(-100, -100, -20, -20), &seen)
	testing.expectf(t, len(seen) == 0, "a negative query must find nothing, got %v", seen)
	resize(&seen, 0)

	// A query that straddles the edge is pulled back to it, so it finds the
	// objects indexed along the last row and column -- the partly-inside
	// object, which is indexed at (15,15) -- but not the two that lie
	// entirely outside.
	collect_ids(&g, rect(10, 10, 110, 110), &seen)
	expect_same_ids(t, seen[:], []int{1}, "a straddling query finds the in-grid object")
	resize(&seen, 0)

	// Pulled back the other way, to the origin: a query reaching off the
	// top-left corner still finds what is indexed at (0,0).
	collect_ids(&g, rect(-100, -100, 0, 0), &seen)
	testing.expectf(t, len(seen) == 0, "nothing is indexed at the origin, got %v", seen)
	resize(&seen, 0)

	// moving one onto the grid brings it in
	testing.expect(t, move(&g, outside, rect(2, 2, 3, 3)) == true, "move the outside object in")
	testing.expect_value(t, entry_count(&g), 1 + 4 + 1)
	testing.expect_value(t, occupancy(&g, cell(2, 2)), 1)

	testing.expect(t, detach(&g, partial) == true, "detach partial")
	testing.expect(t, detach(&g, outside) == true, "detach outside")
	testing.expect(t, detach(&g, negative) == true, "detach negative")
	testing.expect_value(t, count(&g), 0)
	testing.expect_value(t, entry_count(&g), 0)
}

// ---------------------------------------------------------------------------
// Free lists, clear, and reuse.
// ---------------------------------------------------------------------------

@(test)
test_free_lists_recycle_entries_and_runs :: proc(t: ^testing.T) {
	g: Grid(i32, int)
	init(&g, 16, 16, max_span = 4)
	defer destroy(&g)

	handles: [dynamic]i32
	defer delete(handles)

	// Five rounds of: attach 200 objects across a 16x16 sub-block, then
	// detach every one of them. The pool and the run table must stop
	// growing after the first round, because both free their slots.
	entries_after_first := -1
	runs_after_first := -1
	for round in 0 ..< 5 {
		resize(&handles, 0)
		for i in 0 ..< 200 {
			x := i32(i % 16)
			y := i32(i / 16)
			append(&handles, attach(&g, rect(x, y, x, y), i))
		}
		testing.expectf(
			t,
			count(&g) == 200,
			"round %d: expected 200 objects, got %d",
			round,
			count(&g),
		)
		testing.expectf(
			t,
			entry_count(&g) == 200,
			"round %d: expected 200 entries, got %d",
			round,
			entry_count(&g),
		)

		if round == 0 {
			entries_after_first = len(g.entries)
			runs_after_first = len(g.runs)
			testing.expectf(
				t,
				entries_after_first >= 200,
				"first round should have filled the pool, got %d",
				entries_after_first,
			)
		} else {
			testing.expectf(
				t,
				len(g.entries) == entries_after_first,
				"round %d: pool grew from %d to %d; the entry free list is not recycling",
				round,
				entries_after_first,
				len(g.entries),
			)
			testing.expectf(
				t,
				len(g.runs) == runs_after_first,
				"round %d: run table grew from %d to %d; the run free list is not recycling",
				round,
				runs_after_first,
				len(g.runs),
			)
		}

		for h in handles {
			testing.expectf(t, detach(&g, h) == true, "round %d: detach should succeed", round)
		}
		testing.expectf(
			t,
			count(&g) == 0,
			"round %d: expected 0 objects after detaching all, got %d",
			round,
			count(&g),
		)
		testing.expectf(
			t,
			entry_count(&g) == 0,
			"round %d: expected 0 entries after detaching all, got %d",
			round,
			entry_count(&g),
		)
	}
}

@(test)
test_free_lists_handle_mixed_spans :: proc(t: ^testing.T) {
	g: Grid(i32, int)
	init(&g, 64, 64, max_span = 64)
	defer destroy(&g)

	// Spans of 1, 2, 3, 4, 5, 9, 16, 25, 36, 49 and 64 cells all round to
	// size classes; attach and detach them repeatedly so blocks get split and
	// recombined, and check the grid stays exact.
	for round in 0 ..< 4 {
		handles: [dynamic]i32
		defer delete(handles)
		total := 0
		for span in 1 ..= 8 {
			w := i32(span % 8 + 1)
			h_ := i32(span)
			n := 12
			for i in 0 ..< n {
				x := i32(i * 3) % (64 - w)
				y := i32(i * 5) % (64 - h_)
				append(&handles, attach(&g, rect(x, y, x + w - 1, y + h_ - 1), i))
				total += int(w * h_)
			}
		}
		testing.expectf(
			t,
			count(&g) == 96,
			"round %d: expected 96 objects, got %d",
			round,
			count(&g),
		)
		testing.expectf(
			t,
			entry_count(&g) == total,
			"round %d: expected %d entries, got %d",
			round,
			total,
			entry_count(&g),
		)
		for h in handles {
			detach(&g, h)
		}
		testing.expectf(
			t,
			entry_count(&g) == 0,
			"round %d: expected 0 entries, got %d",
			round,
			entry_count(&g),
		)

		got := query(&g, rect(0, 0, 63, 63))
		defer delete(got)
		testing.expectf(
			t,
			len(got) == 0,
			"round %d: expected an empty grid, got %d",
			round,
			len(got),
		)
	}
}

@(test)
test_clear_keeps_the_allocations :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	mem.tracking_allocator_init(&track, context.allocator)
	defer mem.tracking_allocator_destroy(&track)
	prev := context.allocator
	context.allocator = mem.tracking_allocator(&track)
	defer context.allocator = prev

	g: Grid(i32, int)
	init(&g, 32, 32)
	for i in 0 ..< 50 {
		x := i32(i % 8)
		y := i32(i / 8)
		attach(&g, rect(x, y, x + 1, y + 1), i) // 2x2
	}
	// 32x32 = 1024 cells, past Default_Max_Span, so this one is an overflow
	// object and costs a single entry.
	attach(&g, rect(0, 0, 31, 31), 999)
	testing.expect_value(t, count(&g), 51)
	testing.expect_value(t, entry_count(&g), 50 * 4 + 1)

	entries_len := len(g.entries)
	runs_len := len(g.runs)
	cells_len := len(g.cells)

	clear(&g)
	testing.expect_value(t, count(&g), 0)
	testing.expect_value(t, entry_count(&g), 0)
	testing.expect_value(t, len(g.entries), entries_len)
	testing.expect_value(t, len(g.runs), runs_len)
	testing.expect_value(t, len(g.cells), cells_len)
	testing.expect_value(t, len(g.overflow), 0)

	got := query(&g, rect(0, 0, 31, 31))
	testing.expectf(t, len(got) == 0, "clear must empty every query, got %d", len(got))
	testing.expect_value(t, occupancy(&g, cell(0, 0)), 0)

	// refilling works and does not grow anything
	for i in 0 ..< 50 {
		x := i32(i % 8)
		y := i32(i / 8)
		attach(&g, rect(x, y, x + 1, y + 1), i)
	}
	testing.expect_value(t, count(&g), 50)
	testing.expect_value(t, entry_count(&g), 200)
	testing.expect_value(t, len(g.entries), entries_len)
	testing.expect_value(t, len(g.runs), runs_len)

	got2 := query(&g, rect(0, 0, 7, 7))
	testing.expectf(
		t,
		len(got2) == 50,
		"the refilled 8x8 block should be wholly inside the window, got %d",
		len(got2),
	)

	// Both buffers are freed explicitly rather than by `defer`: a deferred
	// delete would still be holding them when the count below is read.
	delete(got)
	delete(got2)
	destroy(&g)
	testing.expectf(
		t,
		live_allocation_count(&track) == 0,
		"%v allocations leaked",
		live_allocation_count(&track),
	)
}

// ---------------------------------------------------------------------------
// Query plumbing.
// ---------------------------------------------------------------------------

@(test)
test_visit_can_stop_the_scan :: proc(t: ^testing.T) {
	g: Grid(i32, int)
	init(&g, 16, 16)
	defer destroy(&g)

	for i in 0 ..< 10 {
		x := i32(i % 4)
		y := i32(i / 4)
		attach(&g, rect(x, y, x, y), i)
	}

	// Note: an Odin proc literal captures nothing, so a visit can only reach
	// the outside world through its user_data parameter -- which is exactly
	// what for_each's signature is built around.
	counter := struct {
		seen:  int,
		limit: int,
	} {
		limit = 3,
	}
	for_each(&g, rect(0, 0, 15, 15), &counter, proc(ctx: ^struct {
			seen:  int,
			limit: int,
		}, data: int, handle: i32) -> bool {
		ctx.seen += 1
		return ctx.seen < ctx.limit
	})
	testing.expectf(
		t,
		counter.seen == 3,
		"a visit returning false should stop after 3, saw %d",
		counter.seen,
	)

	// a visit that never stops sees everything, once each
	counter.limit = 100
	counter.seen = 0
	for_each(&g, rect(0, 0, 15, 15), &counter, proc(ctx: ^struct {
			seen:  int,
			limit: int,
		}, data: int, handle: i32) -> bool {
		ctx.seen += 1
		return true
	})
	testing.expectf(
		t,
		counter.seen == 10,
		"a full scan should visit 10 objects, saw %d",
		counter.seen,
	)

	// the handle handed to visit is the one attach returned
	h := attach(&g, rect(9, 9, 9, 9), 777)
	handle_ctx := struct {
		handle: i32,
		data:   int,
		found:  bool,
	}{}
	for_each(&g, rect(9, 9, 9, 9), &handle_ctx, proc(ctx: ^struct {
			handle: i32,
			data:   int,
			found:  bool,
		}, data: int, handle: i32) -> bool {
		ctx.handle = handle
		ctx.data = data
		ctx.found = true
		return false
	})
	testing.expectf(t, handle_ctx.found, "the visit should have run")
	testing.expect_value(t, handle_ctx.handle, h)
	testing.expect_value(t, handle_ctx.data, 777)
	detach(&g, h)
}

@(test)
test_all_three_query_forms_agree :: proc(t: ^testing.T) {
	g: Grid(i32, int)
	init(&g, 32, 32)
	defer destroy(&g)

	for i in 0 ..< 40 {
		x := i32(i % 8) * 3
		y := i32(i / 8) * 5
		attach(&g, rect(x, y, x + 1, y + 1), i) // 2x2
	}
	attach(&g, rect(10, 10, 25, 25), 1000) // overflow (256 cells == max_span, so inline)
	attach(&g, rect(0, 0, 20, 20), 1001) // 441 cells > max_span, so overflow

	queries := []Cell_Rect(i32) {
		rect(0, 0, 0, 0),
		rect(5, 5, 12, 9),
		rect(0, 0, 31, 31),
		rect(30, 30, 31, 31),
		rect(100, 100, 200, 200),
		rect(15, 0, 15, 31),
	}

	for r in queries {
		via_query := query(&g, r)
		defer delete(via_query)

		via_into: [dynamic]int
		via_into_result := query_into(&g, r, &via_into)
		defer delete(via_into)

		via_for_each: [dynamic]int
		defer delete(via_for_each)
		collect_ids(&g, r, &via_for_each)

		testing.expectf(
			t,
			len(via_query) == len(via_into_result),
			"query %v: query gave %d, query_into gave %d",
			r,
			len(via_query),
			len(via_into_result),
		)
		testing.expectf(
			t,
			len(via_query) == len(via_for_each),
			"query %v: query gave %d, for_each gave %d",
			r,
			len(via_query),
			len(via_for_each),
		)

		a := id_range(len(via_query))
		defer delete(a)
		b := id_range(len(via_into_result))
		defer delete(b)
		c := id_range(len(via_for_each))
		defer delete(c)
		for i in 0 ..< len(via_query) {
			a[i] = via_query[i]
		}
		for i in 0 ..< len(via_into_result) {
			b[i] = via_into_result[i]
		}
		for i in 0 ..< len(via_for_each) {
			c[i] = via_for_each[i]
		}
		expect_same_ids(t, a, b, "query vs query_into")
		expect_same_ids(t, a, c, "query vs for_each")
	}

	// query_into appends: a second call without a reset doubles the buffer.
	// Both return values are views into `buffer`, which owns the memory, so
	// deleting either of them would be a double free -- only the buffer goes.
	buffer: [dynamic]int
	defer delete(buffer)
	first := query_into(&g, rect(0, 0, 0, 0), &buffer)
	// Two objects cover the origin cell: the lattice's own 2x2 at (0,0) and
	// the 21x21 overflow object that starts there.
	testing.expectf(t, len(first) == 2, "the origin cell holds two objects, got %d", len(first))
	second := query_into(&g, rect(0, 0, 0, 0), &buffer)
	testing.expectf(t, len(second) == 4, "query_into must append, got %d", len(second))
	testing.expectf(t, &second[0] == &buffer[0], "the result is a view into the caller's buffer")
}

@(test)
test_query_stamp_wraps_without_duplicating :: proc(t: ^testing.T) {
	g: Grid(i32, int)
	init(&g, 8, 8)
	defer destroy(&g)

	attach(&g, rect(2, 2, 3, 3), 1)

	// Pretend the counter is about to wrap and that some run is already
	// stamped with the id the post-wrap query will use. Without the flush
	// the object would be mistaken for a duplicate and silently dropped.
	g.query_id = 0xFFFFFFFF
	for &run in g.runs {
		run.mark = 1
	}

	seen: [dynamic]int
	defer delete(seen)
	collect_ids(&g, rect(0, 0, 7, 7), &seen)
	testing.expectf(
		t,
		len(seen) == 1,
		"the wrapping query must still find the object, got %d",
		len(seen),
	)
	testing.expect_value(t, g.query_id, 1)

	// and the next query is not confused either
	resize(&seen, 0)
	collect_ids(&g, rect(0, 0, 7, 7), &seen)
	testing.expectf(
		t,
		len(seen) == 1,
		"the query after the wrap must find it once, got %d",
		len(seen),
	)
	testing.expect_value(t, g.query_id, 2)
}

// ---------------------------------------------------------------------------
// The generic index type.
// ---------------------------------------------------------------------------

@(test)
test_small_index_type :: proc(t: ^testing.T) {
	// A 32x32 grid and a few hundred entries both fit comfortably under
	// i16's maximum, so the whole package instantiates at half the size.
	g: Grid(i16, int)
	init(&g, 32, 32, max_span = 16)
	defer destroy(&g)

	testing.expect_value(t, cell_count(&g), 32 * 32)
	testing.expect(t, g.cells[0] == nil_index(i16), "i16 nil is i16's max value")

	handles: [dynamic]i16
	defer delete(handles)
	for i in 0 ..< 100 {
		x := i16(i % 10)
		y := i16(i / 10)
		append(&handles, attach(&g, Cell_Rect(i16){min = {x, y}, max = {x + 1, y + 1}}, i))
	}
	testing.expect_value(t, count(&g), 100)
	testing.expect_value(t, entry_count(&g), 400)

	for h, i in handles {
		testing.expectf(t, is_attached(&g, h) == true, "handle %d should be live", i)
		testing.expectf(t, detach(&g, h) == true, "handle %d should detach", i)
	}
	testing.expect_value(t, count(&g), 0)
	testing.expect_value(t, entry_count(&g), 0)
	testing.expect(t, !is_attached(&g, nil_index(i16)), "nil is not attached")
}

@(test)
test_value_type_is_stored_by_value :: proc(t: ^testing.T) {
	g: Grid(i32, string)
	init(&g, 8, 8)
	defer destroy(&g)

	attach(&g, rect(1, 1, 1, 1), "hello")
	attach(&g, rect(1, 1, 2, 2), "world")

	seen: [dynamic]string
	defer delete(seen)
	query_into(&g, rect(1, 1, 2, 2), &seen)
	testing.expectf(t, len(seen) == 2, "expected 2 strings, got %d", len(seen))
	if len(seen) == 2 {
		found_hello, found_world := false, false
		for s in seen {
			found_hello = found_hello || s == "hello"
			found_world = found_world || s == "world"
		}
		testing.expect(t, found_hello, "should have seen hello")
		testing.expect(t, found_world, "should have seen world")
	}
}

// ---------------------------------------------------------------------------
// The randomized oracle: the primary correctness net.
// ---------------------------------------------------------------------------

Entity :: struct {
	id:     int,
	rect:   Cell_Rect(i32),
	handle: i32,
	live:   bool,
}

// rand_rect draws a small closed rect, deliberately allowed to hang off
// every edge of the grid so clamping and the overflow path are exercised.
@(private = "file")
rand_rect :: proc(gen: rand.Generator, size: int) -> Cell_Rect(i32) {
	// lo and hi straddle the 32x32 grid on every side, so clamping, the
	// overflow path, and queries that reach outside the grid all get hit.
	x := i32(rand.int_range(-4, 36, gen))
	y := i32(rand.int_range(-4, 36, gen))
	w := i32(rand.int_range(0, size, gen))
	h := i32(rand.int_range(0, size, gen))
	return Cell_Rect(i32){min = {x, y}, max = {x + w, y + h}}
}

@(test)
test_oracle_randomized :: proc(t: ^testing.T) {
	state: rand.Xoshiro256_Random_State
	gen := seed_context(&state, 0x6B1D_B5EC)

	N :: 250
	GRID :: 32
	MAX_SPAN :: 12

	g: Grid(i32, int)
	init(&g, GRID, GRID, max_span = MAX_SPAN)
	defer destroy(&g)

	// The reference: a list of objects and the cells each one covers. The
	// oracle never consults the grid, it only knows the rects.
	ref: [dynamic]Entity
	defer delete(ref)
	next_id := 0
	handles: [dynamic]i32
	defer delete(handles)

	// A scripted mix of attach, move, and detach.
	for step in 0 ..< N {
		switch rand.int_range(0, 9, gen) {
		case 0 ..= 4:
			// attach
			r := rand_rect(gen, 5)
			e := Entity {
				id     = next_id,
				rect   = r,
				handle = attach(&g, r, next_id),
				live   = true,
			}
			next_id += 1
			append(&ref, e)
			append(&handles, e.handle)
		case 5 ..= 7:
			// move an existing object
			if len(ref) > 0 {
				i := rand.int_range(0, len(ref), gen)
				if ref[i].live {
					r := rand_rect(gen, 5)
					testing.expectf(
						t,
						move(&g, ref[i].handle, r) == true,
						"oracle move should succeed",
					)
					ref[i].rect = r
				}
			}
		case:
			// detach an existing object
			if len(ref) > 0 {
				i := rand.int_range(0, len(ref), gen)
				if ref[i].live {
					testing.expectf(
						t,
						detach(&g, ref[i].handle) == true,
						"oracle detach should succeed",
					)
					ref[i].live = false
				}
			}
		}
	}

	live := 0
	for e in ref {
		if e.live {
			live += 1
		}
	}
	testing.expectf(
		t,
		count(&g) == live,
		"grid holds %d objects, reference has %d",
		count(&g),
		live,
	)

	// Every live object must have recorded exactly the rect the oracle gave
	// it. That identity is what makes the brute-force intersection below a
	// valid reference: the grid is not asked to agree with a clamped copy of
	// the rect, it is asked to agree with the rect itself.
	for e in ref {
		if !e.live {
			continue
		}
		got, ok := handle_rect(&g, e.handle)
		testing.expectf(t, ok, "oracle: handle %d should be live", e.id)
		testing.expectf(
			t,
			cell_rect_equal(got, e.rect) == true,
			"oracle: object %d recorded as %v, reference says %v",
			e.id,
			got,
			e.rect,
		)
	}

	// Now the queries. Brute force, straight from the documented rule: an
	// object is reported iff the part of it inside the field intersects the
	// part of the query inside the field. Both clamps are recomputed here
	// from GRID so the oracle never asks the implementation to agree with
	// itself.
	for q in 0 ..< 200 {
		r := rand_rect(gen, 24)
		window := Cell_Rect(i32) {
			min = {x = max(r.min.x, 0), y = max(r.min.y, 0)},
			max = {x = min(r.max.x, GRID - 1), y = min(r.max.y, GRID - 1)},
		}

		got := query(&g, r)
		want: [dynamic]int
		for e in ref {
			if !e.live {
				continue
			}
			covered := Cell_Rect(i32) {
				min = {x = max(e.rect.min.x, 0), y = max(e.rect.min.y, 0)},
				max = {x = min(e.rect.max.x, GRID - 1), y = min(e.rect.max.y, GRID - 1)},
			}
			if cell_rect_intersects(covered, window) {
				append(&want, e.id)
			}
		}
		got_ids := id_range(len(got))
		for i in 0 ..< len(got) {
			got_ids[i] = got[i]
		}
		// ids are unique by construction, so a length mismatch means a
		// duplicate slipped through or an object was missed. Report the
		// grid's own view of every object the oracle wanted, so a failure
		// says whether the object is on the overflow list, what rect the
		// grid holds for it, and whether its cells are linked.
		if len(got) != len(want) {
			for e in ref {
				if !e.live {
					continue
				}
				covered := Cell_Rect(i32) {
					min = {x = max(e.rect.min.x, 0), y = max(e.rect.min.y, 0)},
					max = {x = min(e.rect.max.x, GRID - 1), y = min(e.rect.max.y, GRID - 1)},
				}
				if !cell_rect_intersects(covered, window) {
					continue
				}
				gr, live := handle_rect(&g, e.handle)
				on_overflow := false
				for id in g.overflow {
					on_overflow = on_overflow || id == e.handle
				}
				testing.expectf(
					t,
					false,
					"oracle query %d %v: object %d should be reported; live=%v overflow=%v stored=%v ref=%v cells=%d",
					q,
					r,
					e.id,
					live,
					on_overflow,
					gr,
					e.rect,
					entry_count(&g),
				)
			}
		}
		testing.expectf(
			t,
			len(got) == len(want),
			"oracle query %d %v: got %d ids %v, want %d",
			q,
			r,
			len(got),
			got_ids,
			len(want),
		)
		expect_same_ids(t, got_ids, want[:], "oracle query")
		delete(got)
		delete(got_ids)
		delete(want)
	}
}

// ---------------------------------------------------------------------------
// Memory.
// ---------------------------------------------------------------------------

// Nothing may leak across init (incl. re-init), attach, move, detach, every
// query form, clear, and destroy.
@(test)
test_no_leaks :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	mem.tracking_allocator_init(&track, context.allocator)
	defer mem.tracking_allocator_destroy(&track)
	prev := context.allocator
	context.allocator = mem.tracking_allocator(&track)
	defer context.allocator = prev

	for round in 0 ..< 5 {
		g: Grid(i32, int)
		init(&g, 32, 32, max_span = 8)

		handles: [dynamic]i32
		defer delete(handles)
		for i in 0 ..< 60 {
			x := i32(i % 16)
			y := i32(i / 16)
			append(&handles, attach(&g, rect(x, y, x + 1, y + 1), i))
		}
		// an overflow object and a fully out-of-bounds one
		append(&handles, attach(&g, rect(4, 4, 20, 20), 900))
		append(&handles, attach(&g, rect(-40, -40, -5, -5), 901))

		for step in 0 ..< 4 {
			// every query form, each freed with the right allocator
			a := query(&g, rect(0, 0, 31, 31))
			delete(a)
			b := query(&g, rect(0, 0, 31, 31), allocator = context.allocator)
			delete(b)
			c: [dynamic]int
			cc := query_into(&g, rect(0, 0, 31, 31), &c)
			testing.expectf(t, len(cc) == len(a), "query_into should match query")
			delete(c)

			// moves that grow, shrink, and cross the cap
			for h, i in handles {
				move(&g, h, rect(i32(i) % 20, i32(i) % 20, i32(i) % 20 + 2, i32(i) % 20 + 2))
			}
			for h in handles {
				detach(&g, h)
			}
			resize(&handles, 0)
			for i in 0 ..< 30 {
				x := i32(i % 8)
				y := i32(i / 8)
				append(&handles, attach(&g, rect(x, y, x + 2, y + 2), i))
			}
		}

		clear(&g)
		destroy(&g)
		_ = round
	}

	testing.expectf(
		t,
		live_allocation_count(&track) == 0,
		"%v allocations leaked",
		live_allocation_count(&track),
	)
}

// Every grid allocation must come from the caller-supplied allocator and
// never the ambient one, and everything must be freed on destroy.
@(test)
test_allocator_respected :: proc(t: ^testing.T) {
	ambient: mem.Tracking_Allocator
	mem.tracking_allocator_init(&ambient, context.allocator)
	defer mem.tracking_allocator_destroy(&ambient)
	ambient_alloc := mem.tracking_allocator(&ambient)

	user: mem.Tracking_Allocator
	mem.tracking_allocator_init(&user, ambient_alloc)
	defer mem.tracking_allocator_destroy(&user)
	user_alloc := mem.tracking_allocator(&user)

	prev := context.allocator
	context.allocator = ambient_alloc
	defer context.allocator = prev

	g: Grid(i32, int)
	init(&g, 32, 32, max_span = 4, allocator = user_alloc)
	// `handles` is deliberately ambient-allocated: the point of the test is
	// that grid_buckets itself never reaches for context.allocator.
	handles: [dynamic]i32
	for i in 0 ..< 100 {
		x := i32(i % 10)
		y := i32(i / 10)
		append(&handles, attach(&g, rect(x, y, x + 1, y + 1), i))
	}
	// an overflow object, so the overflow list is exercised too
	append(&handles, attach(&g, rect(0, 0, 30, 30), 999))
	testing.expectf(t, count(&g) == 101, "expected 101 objects, got %d", count(&g))

	got := query(&g, rect(0, 0, 31, 31), allocator = user_alloc)
	testing.expectf(t, len(got) == 101, "expected 101 results, got %d", len(got))
	delete(got, user_alloc)

	// A caller-owned result buffer records its own allocator, so it frees
	// itself with `delete` rather than a sized call.
	buffer := make([dynamic]int, 0, user_alloc)
	res := query_into(&g, rect(0, 0, 31, 31), &buffer)
	testing.expectf(t, len(res) == 101, "expected 101 results from query_into, got %d", len(res))
	delete(buffer)

	for h in handles {
		detach(&g, h)
	}
	clear(&g)
	destroy(&g)

	// `handles` was allocated from the ambient allocator, so it has to go
	// before the ambient count is read.
	delete(handles)

	user_left := live_allocation_count(&user)
	ambient_left := live_allocation_count(&ambient)
	testing.expectf(
		t,
		user_left == 0,
		"%v allocations still live under the user allocator",
		user_left,
	)
	testing.expectf(
		t,
		ambient_left == 0,
		"grid_buckets touched the ambient allocator: %v allocations",
		ambient_left,
	)
}
