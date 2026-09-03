package rect_pack

import "core:mem"
import "core:testing"

@(test)
test_basic_pack :: proc(t: ^testing.T) {
	p := Packer{}
	init(&p, 100, 100, 16)
	defer destroy(&p)

	requests := []Request{{10, 10}, {20, 15}, {5, 30}, {12, 12}}
	results, all_packed := pack(&p, requests)
	defer delete(results)

	testing.expect(t, all_packed, "expected all rectangles to pack")
	testing.expect(t, len(results) == len(requests), "result count mismatch")
	for r, i in results {
		testing.expectf(t, r.was_packed, "request %d was not packed", i)
		testing.expectf(t, r.w == requests[i].w, "request %d w mismatch", i)
		testing.expectf(t, r.h == requests[i].h, "request %d h mismatch", i)
		// padded slot must lie inside the bin
		testing.expectf(
			t,
			r.x >= 0 && r.y >= 0 && r.x + r.w <= p.width && r.y + r.h <= p.height,
			"request %d out of bounds (%d,%d %dx%d)",
			i,
			r.x,
			r.y,
			r.w,
			r.h,
		)
	}
}

// rects must not overlap once padded.
@(test)
test_no_overlap :: proc(t: ^testing.T) {
	p := Packer{}
	init(&p, 256, 256, 64, .Skyline_BF_sortHeight)
	defer destroy(&p)

	requests := make([]Request, 40, context.allocator)
	defer delete(requests)
	// repeat determinism-friendly sizes
	sizes := []Request{{32, 32}, {64, 16}, {16, 64}, {8, 8}, {24, 48}}
	for i in 0 ..< len(requests) {
		requests[i] = sizes[i % len(sizes)]
	}

	results, all_packed := pack(&p, requests, should_sort = true)
	defer delete(results)
	testing.expect(t, all_packed, "expected all to fit in a 256 bin")

	for a in 0 ..< len(results) {
		ra := &results[a]
		if !ra.was_packed {
			continue
		}
		// padded bounds
		ax0 := ra.x - 1
		ay0 := ra.y - 1
		ax1 := ra.x + ra.w
		ay1 := ra.y + ra.h
		for b in a + 1 ..< len(results) {
			rb := &results[b]
			if !rb.was_packed {
				continue
			}
			bx0 := rb.x - 1
			by0 := rb.y - 1
			bx1 := rb.x + rb.w
			by1 := rb.y + rb.h
			overlap := ax0 < bx1 && bx0 < ax1 && ay0 < by1 && by0 < ay1
			testing.expectf(t, !overlap, "rects %d and %d overlap (padded)", a, b)
		}
	}
}

// Empty rectangles consume no space and still report packed.
@(test)
test_empty_rect :: proc(t: ^testing.T) {
	p := Packer{}
	init(&p, 50, 50, 8)
	defer destroy(&p)

	requests := []Request{{20, 20}, {0, 0}, {0, 10}, {10, 0}}
	results, all_packed := pack(&p, requests)
	defer delete(results)
	testing.expect(t, all_packed, "empties should pack trivially")
	for i in 0 ..< len(results) {
		testing.expectf(t, results[i].was_packed, "empty request %d should be packed", i)
		if requests[i].w == 0 || requests[i].h == 0 {
			testing.expect(
				t,
				results[i].x == 0 && results[i].y == 0,
				"empty rect should be at origin",
			)
		}
	}
}

// A rectangle too large to fit must be reported unpacked.
@(test)
test_too_large :: proc(t: ^testing.T) {
	p := Packer{}
	init(&p, 32, 32, 8)
	defer destroy(&p)

	requests := []Request{{8, 8}, {40, 40}, {12, 12}}
	results, all_packed := pack(&p, requests)
	defer delete(results)
	testing.expect(t, !all_packed, "a too-large rect must fail packing")
	testing.expect(t, results[1].was_packed == false, "rect index 1 (40x40) should not fit")
	testing.expect(t, results[0].was_packed, "rect index 0 should fit")
	testing.expect(t, results[2].was_packed, "rect index 2 should fit")
}

// pack without sorting must leave the caller's slice untouched and still link
// results index-aligned.
@(test)
test_requests_untouched :: proc(t: ^testing.T) {
	p := Packer{}
	init(&p, 64, 64, 16)
	defer destroy(&p)

	requests := []Request{{30, 30}, {20, 20}, {10, 10}}
	before := []Request{requests[0], requests[1], requests[2]}
	results, _ := pack(&p, requests, should_sort = false)
	defer delete(results)
	for i in 0 ..< len(requests) {
		testing.expect(t, requests[i] == before[i], "caller slice was reordered")
		testing.expectf(t, results[i].was_packed, "request %d should pack", i)
		testing.expectf(
			t,
			results[i].w == requests[i].w && results[i].h == requests[i].h,
			"request %d w/h mismatch",
			i,
		)
	}
}

// The two heuristics must agree on whether something fits in a roomy bin.
@(test)
test_heuristic_parity :: proc(t: ^testing.T) {
	mk := proc(heuristic: Heuristic, allocator := context.allocator) -> (results: []Result) {
		p := Packer{}
		init(&p, 128, 128, 32, heuristic)
		defer destroy(&p)
		requests := []Request{{16, 16}, {48, 32}, {24, 24}, {64, 12}}
		results, _ = pack(&p, requests, allocator = allocator)
		return
	}
	bl := mk(.Skyline_default)
	defer delete(bl)
	bf := mk(.Skyline_BF_sortHeight)
	defer delete(bf)

	for i in 0 ..< len(bl) {
		testing.expectf(
			t,
			bl[i].was_packed == bf[i].was_packed,
			"heuristics disagree on packing request %d",
			i,
		)
	}
}

// Stress: many rects must all be placed in-bounds without overlap, matching
// the skyline invariant that every packed slot is fully inside the bin.
@(test)
test_stress :: proc(t: ^testing.T) {
	p := Packer{}
	init(&p, 512, 512, 128)
	defer destroy(&p)

	requests := make([]Request, 100, context.allocator)
	defer delete(requests)
	for i in 0 ..< len(requests) {
		// deterministic pseudo-random-ish but non-trivially sized
		w := 8 + ((i * 37) % 96)
		h := 8 + ((i * 53) % 96)
		requests[i] = Request {
			w = w,
			h = h,
		}
	}

	results, _ := pack(&p, requests)
	defer delete(results)

	// The C stb_rect_pack.h packs exactly 49 of these 100 rects in a 512x512
	// bin with padding=1; verify our port matches.
	packed_count := 0
	for r in results {
		if r.was_packed {
			packed_count += 1
		}
	}
	testing.expectf(t, packed_count == 49, "expected 49 packed, got %d", packed_count)

	for i in 0 ..< len(results) {
		r := &results[i]
		if !r.was_packed do continue
		testing.expectf(
			t,
			r.w == requests[i].w && r.h == requests[i].h,
			"request %d size mismatch",
			i,
		)
		testing.expectf(
			t,
			r.x >= 0 && r.y >= 0 && r.x + r.w <= p.width && r.y + r.h <= p.height,
			"request %d out of bounds: (%d,%d %dx%d)",
			i,
			r.x,
			r.y,
			r.w,
			r.h,
		)
	}

	// padded bounds must not overlap
	for a in 0 ..< len(results) {
		ra := &results[a]
		if !ra.was_packed do continue
		ax0 := ra.x - 1
		ay0 := ra.y - 1
		ax1 := ra.x + ra.w
		ay1 := ra.y + ra.h
		for b in a + 1 ..< len(results) {
			rb := &results[b]
			if !rb.was_packed do continue
			overlap :=
				ax0 < rb.x - 1 + rb.w && rb.x - 1 < ax1 && ay0 < rb.y - 1 + rb.h && rb.y - 1 < ay1
			testing.expectf(t, !overlap, "requests %d and %d overlap", a, b)
		}
	}
}

// No storage may leak after init/init (re-init for a new bin)/destroy, and
// pack results plus scratch must be repayable through the caller's allocator.
@(test)
test_no_leaks :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	mem.tracking_allocator_init(&track, context.allocator)
	defer mem.tracking_allocator_destroy(&track)
	context.allocator = mem.tracking_allocator(&track)

	p: Packer
	for i in 0 ..< 5 {
		// re-init must free the previous node pool, not leak it.
		init(&p, 64 + i, 64 + i, 32)
		requests := []Request{{16, 16}, {24, 24}, {8, 8}}
		results, _ := pack(&p, requests)
		delete(results)
	}
	destroy(&p)

	leaked := 0
	for _, _ in track.allocation_map {
		leaked += 1
	}
	testing.expectf(t, leaked == 0, "%v allocations leaked", leaked)
}

// Every allocation must come from the user-provided allocator, never the
// ambient context allocator.
@(test)
test_allocator_respected :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	mem.tracking_allocator_init(&track, context.allocator)
	defer mem.tracking_allocator_destroy(&track)
	user_alloc := mem.tracking_allocator(&track)

	p: Packer
	defer destroy(&p)
	init(&p, 100, 100, 32, allocator = user_alloc)
	requests := []Request{{20, 20}, {30, 30}, {10, 10}}
	results, _ := pack(&p, requests, allocator = user_alloc)
	defer delete(results, user_alloc)

	// nodes + results + transient scratch must all be live under the user
	// allocator; anything else would have come from the ambient allocator.
	leaked := 0
	for _, _ in track.allocation_map {
		leaked += 1
	}
	testing.expectf(t, leaked == 3, "expected nodes + results + scratch from user allocator, got %v live", leaked)
}
