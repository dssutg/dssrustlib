package octree

import "core:math"
import "core:mem"
import "core:slice"
import "core:testing"
import "core:math/rand"

// Test world: a 256^3 cube centered on the origin.
TEST_WORLD :: Box {
	min = {-128, -128, -128},
	max = {128, 128, 128},
}

// seed_context builds an explicitly seeded xoshiro256** PRNG living in state.
seed_context :: proc(state: ^rand.Xoshiro256_Random_State, seed: u64) -> (gen: rand.Generator) {
	gen = rand.xoshiro256_random_generator(state)
	rand.reset_u64(seed, gen)
	return
}

// rand_box draws an AABB with each min corner in [min_lo, min_hi) and each
// extent in [size_lo, size_hi). Extents and corners deliberately wander
// outside the octree root in some tests to exercise loose storage.
rand_box :: proc(gen: rand.Generator, min_lo, min_hi, size_lo, size_hi: f32) -> Box {
	p := Point{
		rand.float32_range(min_lo, min_hi, gen),
		rand.float32_range(min_lo, min_hi, gen),
		rand.float32_range(min_lo, min_hi, gen),
	}
	s := Point{
		rand.float32_range(size_lo, size_hi, gen),
		rand.float32_range(size_lo, size_hi, gen),
		rand.float32_range(size_lo, size_hi, gen),
	}
	return Box{min = p, max = {p.x + s.x, p.y + s.y, p.z + s.z}}
}

ids_of :: proc(items: []Item(int)) -> []int {
	out := make([]int, len(items), context.allocator)
	for it, i in items {
		out[i] = it.data
	}
	return out
}

ray_ids_of :: proc(hits: []Ray_Hit(int)) -> []int {
	out := make([]int, len(hits), context.allocator)
	for h, i in hits {
		out[i] = h.data
	}
	return out
}

sort_ids :: proc(s: []int) {
	slice.sort_by(s, proc(a, b: int) -> bool { return a < b })
}

// expect_same_ids asserts got and want hold the same set of ids. Neither
// order nor duplicates are expected, so both are sorted then compared.
expect_same_ids :: proc(t: ^testing.T, got: []int, want: []int, what: string) {
	sort_ids(got)
	sort_ids(want)
	testing.expectf(t, len(got) == len(want), "%s: got %d ids, want %d", what, len(got), len(want))
	for i in 0 ..< min(len(got), len(want)) {
		testing.expectf(t, got[i] == want[i], "%s: id mismatch at %d: got %d, want %d", what, i, got[i], want[i])
	}
}

@(test)
test_defaults :: proc(t: ^testing.T) {
	testing.expect(t, Default_Item_Capacity == 8, "Default_Item_Capacity should be 8")
	testing.expect(t, Default_Max_Depth == 8, "Default_Max_Depth should be 8")

	o: Octree(int)
	init(&o, TEST_WORLD) // default capacity/depth and default context allocator
	defer destroy(&o)
	testing.expect(t, o.item_capacity == Default_Item_Capacity, "init should honour Default_Item_Capacity")
	testing.expect(t, o.max_depth == Default_Max_Depth, "init should honour Default_Max_Depth")

	testing.expect(t, box_contains_point(TEST_WORLD, {0, 0, 0}), "origin inside world")
	testing.expect(t, box_contains_point(TEST_WORLD, {128, 128, 128}), "max corner is inclusive")
	testing.expect(t, box_contains_point(TEST_WORLD, {-128, -128, -128}), "min corner is inclusive")
	testing.expect(t, box_contains_point(TEST_WORLD, {128.5, 0, 0}) == false, "just past max corner is outside")
	testing.expect(t, box_contains_box(TEST_WORLD, {min = {1, 1, 1}, max = {2, 2, 2}}), "small box inside world")
	testing.expect(t, box_intersects({min = {0, 0, 0}, max = {10, 10, 10}}, {min = {10, 10, 10}, max = {20, 20, 20}}), "touching boxes intersect")
}

@(test)
test_insert_basic_and_query_box :: proc(t: ^testing.T) {
	o: Octree(int)
	init(&o, TEST_WORLD)
	defer destroy(&o)

	insert(&o, {min = {10, 10, 10}, max = {20, 20, 20}}, 100)
	insert(&o, {min = {40, 40, 40}, max = {50, 50, 50}}, 200)
	insert(&o, {min = {90, 90, 90}, max = {95, 95, 95}}, 300)

	testing.expectf(t, count(&o) == 3, "expected 3 items, got %d", count(&o))

	// a query covering only the first item's region finds exactly it
	got := query_box(&o, {min = {5, 5, 5}, max = {25, 25, 25}})
	defer delete(got)
	testing.expectf(t, len(got) == 1, "expected 1 hit, got %d", len(got))
	if len(got) == 1 {
		testing.expectf(t, got[0].data == 100, "expected item 100, got %d", got[0].data)
	}

	// overlapping the 100/200 seam pulls both in
	got2 := query_box(&o, {min = {15, 15, 15}, max = {45, 45, 45}})
	defer delete(got2)
	got2_ids := ids_of(got2)
	defer delete(got2_ids)
	want2 := []int{100, 200}
	expect_same_ids(t, got2_ids, want2, "seam query")

	// a box entirely outside the world finds nothing
	got3 := query_box(&o, {min = {1000, 1000, 1000}, max = {2000, 2000, 2000}})
	defer delete(got3)
	testing.expectf(t, len(got3) == 0, "off-world query should be empty, got %d", len(got3))
}

@(test)
test_subdivision_cluster :: proc(t: ^testing.T) {
	// Small bucket forces deep subdivision of a dense cluster. Items sit on a
	// 3x3x3 lattice whose 2-unit boxes are separated by 2-unit gaps, so a
	// tight corner query sees only a subset.
	o: Octree(int)
	init(&o, TEST_WORLD, item_capacity = 2, max_depth = 5)
	defer destroy(&o)

	for i in 0 ..< 27 {
		x := f32(i % 3) * 4
		y := f32((i / 3) % 3) * 4
		z := f32(i / 9) * 4
		insert(&o, {min = {x, y, z}, max = {x + 2, y + 2, z + 2}}, i)
	}
	testing.expectf(t, count(&o) == 27, "expected 27 items, got %d", count(&o))
	testing.expectf(t, node_count(&o) > 1, "dense cluster should subdivide, node_count=%d", node_count(&o))

	// every item in the cluster is still reachable
	got := query_box(&o, {min = {-1, -1, -1}, max = {11, 11, 11}})
	defer delete(got)
	got_ids := ids_of(got)
	defer delete(got_ids)
	want := make([]int, 27, context.allocator)
	defer delete(want)
	for i in 0 ..< 27 {
		want[i] = i
	}
	expect_same_ids(t, got_ids, want, "full cluster retrieval")

	// a tight query in one corner sees only the corner lattice box
	got2 := query_box(&o, {min = {-1, -1, -1}, max = {1, 1, 1}})
	defer delete(got2)
	testing.expectf(t, len(got2) == 1 && got2[0].data == 0, "corner query should see only item 0, got %d", len(got2))
}

@(test)
test_loose_storage :: proc(t: ^testing.T) {
	o: Octree(int)
	init(&o, TEST_WORLD, item_capacity = 4)
	defer destroy(&o)

	// out-of-bounds item: stored loosely on the root, still queryable
	insert(&o, {min = {295, 295, 295}, max = {305, 305, 305}}, 7)
	// world-spanning item: fits no octant either
	insert(&o, {min = {-200, -200, -200}, max = {200, 200, 200}}, 8)

	testing.expectf(t, count(&o) == 2, "expected 2 loose items, got %d", count(&o))

	got := query_box(&o, {min = {290, 290, 290}, max = {310, 310, 310}})
	defer delete(got)
	testing.expectf(t, len(got) == 1 && got[0].data == 7, "off-world query should find loose item, got %v", got)

	// queries outside the world still reach root-bound items
	val, ok := at_point(&o, {300, 300, 300})
	testing.expectf(t, ok && val == 7, "point lookup should find the loose item, got %v ok=%v", val, ok)

	sgot := query_sphere(&o, {300, 300, 300}, 2)
	defer delete(sgot)
	testing.expectf(t, len(sgot) == 1 && sgot[0].data == 7, "sphere predicate should reach loose item, got %d", len(sgot))

	// a query covering both the stray item and the world-spanning one
	all := query_box(&o, {min = {-250, -250, -250}, max = {310, 310, 310}})
	defer delete(all)
	all_ids := ids_of(all)
	defer delete(all_ids)
	expect_same_ids(t, all_ids, []int{7, 8}, "covering query finds all loose items")
}

@(test)
test_query_sphere :: proc(t: ^testing.T) {
	o: Octree(int)
	init(&o, TEST_WORLD)
	defer destroy(&o)

	insert(&o, {min = {10, 10, 10}, max = {20, 20, 20}}, 1)
	insert(&o, {min = {50, 50, 50}, max = {60, 60, 60}}, 2)

	// sphere fully inside item 1
	got := query_sphere(&o, {15, 15, 15}, 2)
	defer delete(got)
	got_ids := ids_of(got)
	defer delete(got_ids)
	expect_same_ids(t, got_ids, []int{1}, "sphere inside box")

	// touching the box face (radius 0 at the face) is inclusive
	got2 := query_sphere(&o, {10, 15, 15}, 0)
	defer delete(got2)
	testing.expectf(t, len(got2) == 1, "radius-0 face touch should hit, got %d", len(got2))

	got3 := query_sphere(&o, {9, 15, 15}, 0)
	defer delete(got3)
	testing.expectf(t, len(got3) == 0, "radius-0 just off the face should miss, got %d", len(got3))

	// sphere at the origin, too far from both boxes
	got4 := query_sphere(&o, {0, 0, 0}, 5)
	defer delete(got4)
	testing.expectf(t, len(got4) == 0, "distant sphere should miss, got %d", len(got4))

	// wraparound sphere covering both
	got5 := query_sphere(&o, {0, 0, 0}, 100)
	defer delete(got5)
	got5_ids := ids_of(got5)
	defer delete(got5_ids)
	expect_same_ids(t, got5_ids, []int{1, 2}, "wraparound sphere")
}

@(test)
test_query_point_and_at_point :: proc(t: ^testing.T) {
	o: Octree(int)
	init(&o, TEST_WORLD)
	defer destroy(&o)

	insert(&o, {min = {10, 10, 10}, max = {20, 20, 20}}, 1)
	insert(&o, {min = {20, 20, 20}, max = {30, 30, 30}}, 2) // shares the 20-plane with item 1

	// inclusive on both corners: interior points hit exactly one item each
	points := []Point{{10, 10, 10}, {15, 15, 15}, {25, 25, 25}}
	for p in points {
		got := query_point(&o, p)
		testing.expectf(t, len(got) == 1, "point %v should hit exactly one item, got %d", p, len(got))
		delete(got)
	}
	// the shared 20,20,20 corner is inside both
	got := query_point(&o, {20, 20, 20})
	defer delete(got)
	got_ids := ids_of(got)
	defer delete(got_ids)
	expect_same_ids(t, got_ids, []int{1, 2}, "shared corner")

	// just past the bounds misses
	got2 := query_point(&o, {9.999, 15, 15})
	got3 := query_point(&o, {30.001, 25, 25})
	defer delete(got2)
	defer delete(got3)
	testing.expectf(t, len(got2) == 0, "just-under point should miss, got %d", len(got2))
	testing.expectf(t, len(got3) == 0, "just-over point should miss, got %d", len(got3))

	v, ok := at_point(&o, {15, 15, 15})
	testing.expectf(t, ok && v == 1, "at_point should find id 1, got %v ok=%v", v, ok)
	_, ok2 := at_point(&o, {0, 0, 0})
	testing.expect(t, !ok2, "at_point at empty space reports not found")
}

@(test)
test_query_ray :: proc(t: ^testing.T) {
	o: Octree(int)
	init(&o, TEST_WORLD)
	defer destroy(&o)

	insert(&o, {min = {10, 10, 10}, max = {20, 20, 20}}, 1)
	insert(&o, {min = {10, 10, 30}, max = {20, 20, 40}}, 2)

	// straight up the +z axis from below the first box; both boxes straddle
	// the x=15,y=15 line the ray travels along
	got := query_ray(&o, {15, 15, -100}, {0, 0, 1}, 1000)
	defer delete(got)
	testing.expectf(t, len(got) == 2, "ray should hit both boxes, got %d", len(got))
	if len(got) == 2 {
		testing.expectf(t, math.abs(got[0].t - 110) < 1e-3, "box 1 entry t should be 110, got %v", got[0].t)
		testing.expectf(t, math.abs(got[1].t - 130) < 1e-3, "box 2 entry t should be 130, got %v", got[1].t)
	}

	// raised start: the ray misses the z-bands of all boxes
	got2 := query_ray(&o, {15, 15, 60}, {0, 0, 1}, 1000)
	defer delete(got2)
	testing.expectf(t, len(got2) == 0, "z-detached ray should miss, got %d", len(got2))

	// clipped max_t cuts the far box
	got3 := query_ray(&o, {15, 15, -100}, {0, 0, 1}, 120)
	defer delete(got3)
	got3_ids := ray_ids_of(got3)
	defer delete(got3_ids)
	expect_same_ids(t, got3_ids, []int{1}, "clipped ray")

	// x-directed ray passes between the boxes (x=25, z=25 misses both)
	got4 := query_ray(&o, {-100, 25, 25}, {1, 0, 0}, 1000)
	defer delete(got4)
	testing.expectf(t, len(got4) == 0, "x-ray through the gap should miss, got %d", len(got4))

	// exactly along a box face: parallel, origin outside slab x range -> miss
	got5 := query_ray(&o, {5, 15, -100}, {0, 0, 1}, 1000)
	defer delete(got5)
	testing.expectf(t, len(got5) == 0, "parallel ray outside the x-face should miss, got %d", len(got5))
}

@(test)
test_remove_predicate :: proc(t: ^testing.T) {
	o: Octree(int)
	init(&o, TEST_WORLD, item_capacity = 2, max_depth = 4)
	defer destroy(&o)
	for i in 0 ..< 10 {
		insert(&o, {min = {f32(i) * 10, 0, 0}, max = {f32(i) * 10 + 5, 5, 5}}, i)
	}
	removed := remove(&o, proc(data: int) -> bool { return data % 2 == 0 })
	testing.expectf(t, removed == 5, "expected 5 removals, got %d", removed)
	testing.expectf(t, count(&o) == 5, "expected 5 remaining, got %d", count(&o))

	got := query_box(&o, TEST_WORLD)
	defer delete(got)
	got_ids := ids_of(got)
	defer delete(got_ids)
	expect_same_ids(t, got_ids, []int{1, 3, 5, 7, 9}, "remaining after remove")

	removed2 := remove(&o, proc(data: int) -> bool { return true })
	testing.expectf(t, removed2 == 5 && count(&o) == 0, "removing all should yield 5 then 0, got %d count=%d", removed2, count(&o))
}

@(test)
test_remove_prunes_nodes :: proc(t: ^testing.T) {
	o: Octree(int)
	init(&o, TEST_WORLD, item_capacity = 2, max_depth = 4)
	defer destroy(&o)

	// three items clustered in the +x+y+z octant, one in the -x-y-z octant
	for i in 0 ..< 3 {
		insert(&o, {min = {70, 70, 70}, max = {80, 80, 80}}, i)
	}
	insert(&o, {min = {-70, -70, -70}, max = {-60, -60, -60}}, 3)

	before := node_count(&o)
	testing.expectf(t, before > 2, "expected a partitioned tree, node_count=%d", before)

	// dying: remove the cluster of ids 0..2; its whole subtree must be freed
	remove(&o, proc(data: int) -> bool { return data < 3 })

	testing.expectf(t, node_count(&o) == 2, "pruned tree should be root + surviving child, got %d", node_count(&o))
	testing.expectf(t, count(&o) == 1, "one item should survive, got %d", count(&o))
	got := query_box(&o, TEST_WORLD)
	defer delete(got)
	got_ids := ids_of(got)
	defer delete(got_ids)
	expect_same_ids(t, got_ids, []int{3}, "survivor after prune")
}

@(test)
test_clear_and_reinsert :: proc(t: ^testing.T) {
	o: Octree(int)
	init(&o, TEST_WORLD, item_capacity = 2, max_depth = 4)
	defer destroy(&o)
	for i in 0 ..< 20 {
		insert(&o, {min = {f32(i), 0, 0}, max = {f32(i) + 1, 1, 1}}, i)
	}
	testing.expect(t, node_count(&o) > 1, "tree should be partitioned before clear")

	clear(&o)
	testing.expectf(t, count(&o) == 0, "clear should empty the tree, got %d", count(&o))
	testing.expectf(t, node_count(&o) == 1, "clear should free all children, got %d nodes", node_count(&o))

	for i in 0 ..< 20 {
		insert(&o, {min = {f32(i), 0, 0}, max = {f32(i) + 1, 1, 1}}, i)
	}
	testing.expectf(t, count(&o) == 20, "reinsert should repopulate, got %d", count(&o))
	got := query_box(&o, TEST_WORLD)
	defer delete(got)
	testing.expectf(t, len(got) == 20, "reinserted items all found, got %d", len(got))
}

@(test)
test_init_reused :: proc(t: ^testing.T) {
	o: Octree(int)
	init(&o, TEST_WORLD, item_capacity = 4)
	insert(&o, {min = {0, 0, 0}, max = {1, 1, 1}}, 42)
	// re-init for a different world must free the old structure, not leak
	init(&o, {min = {-10, -10, -10}, max = {10, 10, 10}})
	testing.expectf(t, count(&o) == 0, "re-init should start empty, got %d", count(&o))
	insert(&o, {min = {0, 0, 0}, max = {1, 1, 1}}, 99)
	got := query_box(&o, TEST_WORLD)
	defer delete(got)
	got_ids := ids_of(got)
	defer delete(got_ids)
	expect_same_ids(t, got_ids, []int{99}, "re-init insert")
	destroy(&o)
}

@(test)
test_uninitialized_noop :: proc(t: ^testing.T) {
	o: Octree(int) // never initialized
	insert(&o, {min = {0, 0, 0}, max = {1, 1, 1}}, 1)
	testing.expectf(t, count(&o) == 0, "uninitialized count should be 0")
	testing.expectf(t, remove(&o, proc(data: int) -> bool { return true }) == 0, "uninitialized remove should remove 0")
	got := query_box(&o, TEST_WORLD)
	defer delete(got)
	testing.expectf(t, len(got) == 0, "uninitialized query should be empty, got %d", len(got))
	destroy(&o) // safe no-op
}

@(test)
test_early_exit :: proc(t: ^testing.T) {
	o: Octree(int)
	init(&o, TEST_WORLD, item_capacity = 2)
	defer destroy(&o)
	for i in 0 ..< 10 {
		insert(&o, {min = {f32(i) * 10, 0, 0}, max = {f32(i) * 10 + 5, 5, 5}}, i)
	}

	ctx := struct{ count: int }{}
	for_each_box(
		&o, TEST_WORLD,
		&ctx,
		proc(ctx: ^struct{ count: int }, data: int, box: Box) -> bool {
			ctx.count += 1
			return ctx.count < 3
		},
	)
	testing.expectf(t, ctx.count == 3, "visit returning false should stop after 3, was %d", ctx.count)

	ray_ctx := struct{ seen: int, last_t: f32 }{}
	for_each_ray(
		&o, {0, -100, 0}, {0, 1, 0}, 1000,
		&ray_ctx,
		proc(ctx: ^struct{ seen: int, last_t: f32 }, data: int, box: Box, t: f32) -> bool {
			ctx.seen += 1
			ctx.last_t = t
			return false // stop at the first hit
		},
	)
	testing.expectf(t, ray_ctx.seen == 1, "ray visit should stop after one hit, was %d", ray_ctx.seen)
}

// The randomized oracle test: build a tree, then for every random probe query
// compare the octree's answer against a brute-force scan of the item list.
// The reference list includes out-of-bounds and oversized items, so this also
// locks the loose-storage contract.
@(test)
test_oracle_randomized :: proc(t: ^testing.T) {
	state: rand.Xoshiro256_Random_State
	gen := seed_context(&state, 0xC4F00D)

	N :: 300
	box := rand_box(gen, -130, 110, 1, 45)
	ref := make([]Box, N, context.allocator)
	defer delete(ref)
	for i in 0 ..< N {
		ref[i] = box
		if i + 1 < N {
			box = rand_box(gen, -130, 110, 1, 45)
		}
	}

	o: Octree(int)
	init(&o, TEST_WORLD, item_capacity = 4, max_depth = 6)
	defer destroy(&o)
	for i in 0 ..< N {
		insert(&o, ref[i], i)
	}
	testing.expectf(t, count(&o) == N, "oracle tree should hold %d items, got %d", N, count(&o))

	// box queries
	for q in 0 ..< 100 {
		qbox := rand_box(gen, -140, 100, 1, 100)
		got := query_box(&o, qbox)
		want: [dynamic]int
		for i in 0 ..< N {
			if box_intersects(qbox, ref[i]) {
				append(&want, i)
			}
		}
		got_ids := ids_of(got)
		expect_same_ids(t, got_ids, want[:], "oracle box")
		delete(got)
		delete(got_ids)
		delete(want)
	}

	// sphere queries
	for q in 0 ..< 100 {
		center := Point{
			rand.float32_range(-150, 150, gen),
			rand.float32_range(-150, 150, gen),
			rand.float32_range(-150, 150, gen),
		}
		radius := rand.float32_range(1, 100, gen)
		got := query_sphere(&o, center, radius)
		want: [dynamic]int
		for i in 0 ..< N {
			if sphere_box_intersects(center, radius, ref[i]) {
				append(&want, i)
			}
		}
		got_ids := ids_of(got)
		expect_same_ids(t, got_ids, want[:], "oracle sphere")
		delete(got)
		delete(got_ids)
		delete(want)
	}

	// point queries
	for q in 0 ..< 80 {
		p := Point{
			rand.float32_range(-150, 150, gen),
			rand.float32_range(-150, 150, gen),
			rand.float32_range(-150, 150, gen),
		}
		got := query_point(&o, p)
		want: [dynamic]int
		for i in 0 ..< N {
			if box_contains_point(ref[i], p) {
				append(&want, i)
			}
		}
		got_ids := ids_of(got)
		expect_same_ids(t, got_ids, want[:], "oracle point")
		delete(got)
		delete(got_ids)
		delete(want)
	}

	// ray queries
	for q in 0 ..< 80 {
		origin := Point{
			rand.float32_range(-120, 120, gen),
			rand.float32_range(-120, 120, gen),
			rand.float32_range(-120, 120, gen),
		}
		dir := Point{
			rand.float32_range(-1, 1, gen),
			rand.float32_range(-1, 1, gen),
			rand.float32_range(-1, 1, gen),
		}
		max_t := rand.float32_range(10, 600, gen)
		got := query_ray(&o, origin, dir, max_t)
		want: [dynamic]int
		for i in 0 ..< N {
			if _, ok := ray_hits_box(origin, dir, ref[i], max_t); ok {
				append(&want, i)
			}
		}
		got_ids := ray_ids_of(got)
		expect_same_ids(t, got_ids, want[:], "oracle ray")
		delete(got)
		delete(got_ids)
		delete(want)
	}
}

// No storage may leak across init (incl. re-init)/insert/query/remove/destroy.
@(test)
test_no_leaks :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	mem.tracking_allocator_init(&track, context.allocator)
	defer mem.tracking_allocator_destroy(&track)
	context.allocator = mem.tracking_allocator(&track)

	for i in 0 ..< 5 {
		o: Octree(int)
		init(&o, TEST_WORLD, item_capacity = 2, max_depth = 5)
		for j in 0 ..< 40 {
			insert(&o, {min = {f32(j % 10), f32(j % 7), 0}, max = {f32(j%10) + 3, f32(j%7) + 3, 3}}, j)
		}
		got := query_box(&o, TEST_WORLD)
		delete(got)
		got = query_sphere(&o, {0, 0, 0}, 50)
		delete(got)
		remove(&o, proc(data: int) -> bool { return data % 3 == 0 })
		ray := query_ray(&o, {0, 0, -100}, {0, 0, 1}, 200)
		delete(ray)
		destroy(&o)
	}

	// re-init path must also free the previous structure
	o2: Octree(int)
	init(&o2, TEST_WORLD, item_capacity = 4)
	insert(&o2, {min = {0, 0, 0}, max = {5, 5, 5}}, 1)
	init(&o2, TEST_WORLD)
	destroy(&o2)

	leaked := 0
	for _, _ in track.allocation_map {
		leaked += 1
	}
	testing.expectf(t, leaked == 0, "%v allocations leaked", leaked)
}

// Every octree allocation must come from the user-provided allocator, never
// the ambient context allocator, and everything must be freed on destroy.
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

	o: Octree(int)
	init(&o, TEST_WORLD, item_capacity = 2, max_depth = 5, allocator = user_alloc)
	for i in 0 ..< 60 {
		insert(&o, {min = {f32(i), 0, 0}, max = {f32(i) + 1, 1, 1}}, i)
	}
	testing.expectf(t, node_count(&o) > 1, "user-allocated tree should subdivide, node_count=%d", node_count(&o))
	got := query_box(&o, TEST_WORLD, allocator = user_alloc)
	testing.expectf(t, len(got) == 60, "expected 60 results, got %d", len(got))
	delete(got, user_alloc)
	destroy(&o)

	user_left := 0
	for _, _ in user.allocation_map {
		user_left += 1
	}
	ambient_left := 0
	for _, _ in ambient.allocation_map {
		ambient_left += 1
	}
	testing.expectf(t, user_left == 0, "%v allocations still live under the user allocator", user_left)
	testing.expectf(t, ambient_left == 0, "octree touched the ambient allocator: %v allocations", ambient_left)
}