// Package rect_pack is a skyline rectangle packer.
//
// Typical usage:
//
//	packer: rect_pack.Packer
//	rect_pack.init(&packer, atlas_width, atlas_height, len(sizes))
//	defer rect_pack.destroy(&packer)
//
//	results, all_packed := rect_pack.pack(&packer, sizes)
//	defer delete(results)
//	for r, i in results {
//		if !r.was_packed {
//			continue // did not fit into the bin
//		}
//		draw_at(r.x, r.y, r.w, r.h)
//	}
//
// Results are index-aligned with requests: results[i] describes requests[i].
// Coordinates are pixel offsets in the target bin; each packed rectangle
// occupies [x, x+w) x [y, y+h).
package rect_pack

import "core:c"
import "core:slice"
import rp "vendor:stb/rect_pack"

// Heuristic selects which packing strategy [pack] uses.
//
// Different heuristics produce better/worse results for different data
// sets; Skyline_default is a sensible starting point.
Heuristic :: rp.Heuristic

// Request is the size of a single rectangle to pack.
Request :: struct {
	w: int,
	h: int,
}

// Result is the placement outcome for one request, index-aligned with it.
//
// If was_packed is false the rectangle did not fit and all fields except
// w/h are zeroed. Otherwise the rectangle content occupies
// [x, x+w) x [y, y+h) inside the bin; the padding passed to [pack] is not
// part of the rectangle itself — it only shifts x/y and keeps gaps between
// neighboring contents, so the padded slot spans [x-padding, x+w+padding)
// x [y-padding, y+h+padding).
Result :: struct {
	x:          int,
	y:          int,
	w:          int,
	h:          int,
	was_packed: bool,
}

// Packer places rectangles into a single width x height bin using the
// skyline heuristic.
//
// Storage is allocated once during [init]: enough skyline nodes for up to
// max_rects rectangles and least one node per column of the bin so that
// request widths are never quantized (see [setup_allow_out_of_mem] for
// the alternative). Nothing else is allocated except the slices returned
// by [pack] and a transient scratch array inside it, so a Packer can be
// reused for many bins by calling [init] again.
Packer :: struct {
	ctx:    rp.Context,
	nodes:  []rp.Node,
	width:  int,
	height: int,
}

// init prepares packer for packing into a fresh width x height bin that can
// hold at most max_rects rectangles, resetting any previous state.
//
// The heuristic argument is responsible for the packing heuristic subsequent
// [pack] calls use.
//
// It must be called before every new bin; calling [pack] again afterwards without
// re-initializing continues filling the current bin instead.
init :: proc(
	packer: ^Packer,
	width, height: int,
	max_rects: int,
	heuristic := Heuristic.Skyline_default,
	allocator := context.allocator,
) {
	packer^ = Packer {
		width  = width,
		height = height,
	}
	if max_rects <= 0 {
		return
	}
	packer.nodes = make([]rp.Node, max(max_rects, width), allocator)
	rp.init_target(
		&packer.ctx,
		c.int(width),
		c.int(height),
		&packer.nodes[0],
		c.int(len(packer.nodes)),
	)
	rp.setup_heuristic(&packer.ctx, heuristic)
}

// destroy releases all storage owned by the packer. Safe to call on an
// already destroyed or never initialized packer.
destroy :: proc(packer: ^Packer) {
	delete(packer.nodes)
	packer^ = {}
}

// pack places every requested rectangle into the current bin and returns
// placements index-aligned with requests, allocated with the given
// allocator. The second return reports whether every request was packed.
//
// The returned slice does not track its allocator; free it with that same
// allocator.
//
// padding grows every rectangle by padding pixels on each side before
// packing (to w+2*padding by h+2*padding) so packed rectangles never touch;
// this prevents edge bleeding when a shared sheet is sampled with linear
// filtering. It defaults to 1. Results are padding-free: x/y point at the
// content (slot origin + padding) and w/h mirror the request size.
//
// Rectangles are sorted tallest-first before packing by deafult;
// tie-breakers keep the layout deterministic regardless of request order.
//
// Calling pack again on the same packer continues filling the current bin;
// call [init] first to start a new bin. Requests are copied into scratch
// storage before packing, so the caller's slice is never reordered and stays
// safe to read from other threads.
//
// At most len(packer.nodes) rectangles (the capacity chosen by [init]) can
// be packed; extra requests beyond that capacity stay unpacked rather than
// overflowing the skyline storage. Check was_packed per result as well.
pack :: proc(
	packer: ^Packer,
	requests: []Request,
	padding := 1,
	should_sort := true,
	allocator := context.allocator,
) -> (
	results: []Result,
	all_packed: bool,
) {
	results = make([]Result, len(requests), allocator)

	n := min(len(requests), len(packer.nodes))
	if n == 0 {
		all_packed = len(requests) == 0
		return
	}

	// Map the raw requests to padded tagged rectangles.
	rects := make([dynamic]rp.Rect, 0, n, allocator)
	defer delete(rects)
	for request, i in requests[:n] {
		append(
			&rects,
			rp.Rect {
				id = c.int(i),
				w = rp.Coord(request.w + padding * 2),
				h = rp.Coord(request.h + padding * 2),
			},
		)
	}

	if should_sort {
		slice.sort_by(rects[:], proc(a, b: rp.Rect) -> bool {
			switch {
			case a.h != b.h:
				return a.h > b.h
			case a.w != b.w:
				return a.w > b.w
			case:
				return a.id < b.id
			}
		})
	}

	// Execute the optimal heuristic to pack the padded rectangle.
	all_packed = rp.pack_rects(&packer.ctx, &rects[0], c.int(n)) != 0

	// Map packed padded rectangles back the the unpadded result rectangle
	// list.
	for rect in rects {
		result := Result {
			w          = requests[rect.id].w,
			h          = requests[rect.id].h,
			was_packed = bool(rect.was_packed),
		}
		if rect.was_packed {
			result.x = int(rect.x) + padding
			result.y = int(rect.y) + padding
		}
		results[rect.id] = result
	}

	return
}
