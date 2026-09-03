// Package rect_pack is a skyline rectangle packer.
//
// This is a pure Odin rewrite of stb_rect_pack.h (Skyline Bottom-Left /
// Best-Fit skyline algorithm, v1.01) by Sean Barrett, released under the
// MIT / public-domain licenses. The algorithm and its linked-list node
// handling are transliterated faithfully from the original C; the site's
// public API has been reshaped into an allocator-friendly Odin package.
//
//   Credit:
//     Library  - Sean Barrett
//     Minor    - Martins Mozeiko, github:IntellectualKitty
//     Bugfixes - Jeremy Jaussaud, Fabian Giesen
//     Port     - this Odin port by the dssodinlib maintainers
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

import "core:slice"

// MAXVAL marks an unpacked rectangle's coordinate, mirroring STBRP__MAXVAL.
MAXVAL :: 0x7fffffff

// NIL terminates a linked list of skyline nodes.
NIL :: -1

// HEAD_LINK is the pseudo link-owner standing in for the active-chain head
// variable, mirroring the C use of &context->active_head as stbrp_node**.
HEAD_LINK :: -2

// Heuristic selects which packing strategy [pack] uses.
//
// Different heuristics produce better/worse results for different data
// sets; Skyline_default (Bottom-Left) is a sensible, faster starting point,
// whereas Skyline_BF_sortHeight (Best-Fit) takes about twice as long but
// usually packs tighter.
Heuristic :: enum i32 {
	Skyline_default = 0,
	Skyline_BL_sortHeight = 0,
	Skyline_BF_sortHeight,
}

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

// Node is a single skyline element. It is exposed so callers can reason
// about the temporary node storage [Packer] owns; you normally do not touch
// it. Nodes live in a singly-linked pool indexed by int, where next is an
// index into the owning pool and NIL terminates.
Node :: struct {
	x, y: int,
	next: int,
}

// Packer places rectangles into a single width x height bin using the
// skyline heuristic.
//
// Storage is allocated once during [init]: enough skyline nodes for up to
// max_rects rectangles plus at least one node per column of the bin so that
// request widths are never quantized (see [setup_allow_out_of_mem] for the
// alternative). Nothing else is allocated except the slices returned by
// [pack] and transient scratch inside it, so a Packer can be reused for many
// bins by calling [init] again.
Packer :: struct {
	nodes:  []Node, // skyline node pool: active chain + free chain interleaved
	width:  int,
	height: int,

	align:      int, // quantization to keep free nodes sufficient (see setup_allow_out_of_mem)
	init_mode:  int,
	heuristic:  Heuristic,
	num_nodes:  int, // length of the node pool
	active_head: int, // index of the link owner whose .next starts the active chain
	free_head:  int, // index of the first free node
}

// init prepares packer for packing into a fresh width x height bin that can
// hold at most max_rects rectangles, resetting any previous state.
//
// The heuristic argument is responsible for the packing heuristic subsequent
// [pack] calls use.
//
// It must be called before every new bin; calling [pack] again afterwards
// without re-initializing continues filling the current bin instead.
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
	nodes := make([]Node, max(max_rects, width)+2, allocator)
	init_target(packer, width, height, nodes)
	packer.nodes = nodes
	setup_heuristic(packer, heuristic)
}

// destroy releases all storage owned by the packer. Safe to call on an
// already destroyed or never initialized packer.
destroy :: proc(packer: ^Packer) {
	delete(packer.nodes)
	packer^ = {}
}

// setup_allow_out_of_mem mirrors the STB knob: if true, widths are not
// quantized so the exact widths are used (better packing) at the cost of
// being able to run out of temporary storage. The default false quantizes
// widths so the algorithm never runs short.
setup_allow_out_of_mem :: proc(packer: ^Packer, allow: bool) {
	if allow {
		// if it's ok to run out of memory, don't align; gives better packing
		packer.align = 1
	} else {
		// quantize widths so free_nodes*align >= width
		free_nodes := max(packer.num_nodes - 2, 1)
		packer.align = (packer.width + free_nodes - 1) / free_nodes
	}
}

// setup_heuristic selects the packing heuristic used by subsequent [pack]
// calls. [init] already accepts a heuristic, so this is only needed to
// switch between packs.
setup_heuristic :: proc(packer: ^Packer, heuristic: Heuristic) {
	if packer.init_mode != 1 {
		panic("rect_pack: init_target not called")
	}
	switch heuristic {
	case .Skyline_default:
		packer.heuristic = .Skyline_default
	case .Skyline_BF_sortHeight:
		packer.heuristic = .Skyline_BF_sortHeight
	case:
		panic("rect_pack: invalid heuristic")
	}
}

// init_target initializes the packer around an externally provided node
// array, exactly as the underlying STB function does. [init] wraps this and
// owns the storage; you only need this if you manage the node memory
// yourself.
init_target :: proc(
	packer: ^Packer,
	width, height: int,
	nodes: []Node,
) {
	num_nodes := len(nodes)
	// reserve nodes 0 and 1 as the active-chain sentinels; chain the rest into
	// the free list
	for i in 2 ..< num_nodes - 1 {
		nodes[i].next = i + 1
	}
	if num_nodes > 2 {
		nodes[num_nodes - 1].next = NIL
	}

	packer.init_mode = 1
	packer.heuristic = .Skyline_default
	packer.free_head = 2 if num_nodes > 2 else NIL
	packer.width = width
	packer.height = height
	packer.num_nodes = num_nodes

	// node 0 is the full width, node 1 is the sentinel (lets us not store width)
	nodes[0].x = 0
	nodes[0].y = 0
	nodes[0].next = 1
	nodes[1].x = width
	nodes[1].y = 1 << 30
	nodes[1].next = NIL
	packer.active_head = 0

	setup_allow_out_of_mem(packer, false)
}

// link_next returns the node index stored at the link owner 'link'.
@(private = "file")
link_next :: proc(packer: ^Packer, link: int) -> int {
	if link == HEAD_LINK {
		return packer.active_head
	}
	return packer.nodes[link].next
}

// link_set stores 'value' into the .next field of the link owner 'link'.
@(private = "file")
link_set :: proc(packer: ^Packer, link: int, value: int) {
	if link == HEAD_LINK {
		packer.active_head = value
	} else {
		packer.nodes[link].next = value
	}
}

// skyline_find_min_y computes the minimum y the skyline reaches over
// [x0, x0+width) plus the wasted area beneath it, iterating from node 'first'.
@(private = "file")
skyline_find_min_y :: proc(packer: ^Packer, first: int, x0, width: int) -> (min_y, waste_area: int) {
	x1 := x0 + width
	node := first
	visited_width := 0

	for packer.nodes[node].x < x1 {
		next := packer.nodes[node].next
		if packer.nodes[node].y > min_y {
			// raise min_y higher; account for all waste up to min_y so far
			waste_area += visited_width * (packer.nodes[node].y - min_y)
			min_y = packer.nodes[node].y
			// the first time through visited_width might be reduced
			if packer.nodes[node].x < x0 {
				visited_width += packer.nodes[next].x - x0
			} else {
				visited_width += packer.nodes[next].x - packer.nodes[node].x
			}
		} else {
			// add waste area
			under_width := packer.nodes[next].x - packer.nodes[node].x
			if under_width + visited_width > width {
				under_width = width - visited_width
			}
			waste_area += under_width * (min_y - packer.nodes[node].y)
			visited_width += under_width
		}
		node = packer.nodes[node].next
	}
	return
}

find_result :: struct {
	x, y: int,
	prev: int, // link owner whose .next is the best starting node; NIL if none
}

// find_best_pos returns the best placement for a width x height rectangle
// under the selected heuristic. On success fr.prev is the link to rewrite.
@(private = "file")
find_best_pos :: proc(packer: ^Packer, req_width, height: int) -> (fr: find_result) {
	fr.prev = NIL
	width := req_width

	// align to a multiple of packer.align
	width = (width + packer.align - 1) - ((width + packer.align - 1) % packer.align)

	// if it can't possibly fit, bail immediately
	if width > packer.width || height > packer.height {
		return
	}

	best_waste := 1 << 30
	best_x := 0
	best_y := 1 << 30
	best := NIL

	node := packer.active_head
	prev := HEAD_LINK
	for node != NIL && packer.nodes[node].x+width <= packer.width {
		y, waste := skyline_find_min_y(packer, node, packer.nodes[node].x, width)
		if packer.heuristic == .Skyline_default {
			// bottom-left
			if y < best_y {
				best_y = y
				best = prev
			}
		} else {
			// best-fit
			if y + height <= packer.height {
				if y < best_y || (y == best_y && waste < best_waste) {
					best_y = y
					best_waste = waste
					best = prev
				}
			}
		}
		prev = node
		node = packer.nodes[node].next
	}

	best_x = 0 if best == NIL else packer.nodes[link_next(packer, best)].x

	if packer.heuristic == .Skyline_BF_sortHeight {
		// best-fit also tries aligning the right edge to each node position
		tail := packer.active_head
		node = packer.active_head
		prev = HEAD_LINK
		for tail != NIL && packer.nodes[tail].x < width {
			tail = packer.nodes[tail].next
		}
		for tail != NIL {
			xpos := packer.nodes[tail].x - width
			// find the left position that matches this
			for node != NIL && packer.nodes[link_next(packer, node)].x <= xpos {
				prev = node
				node = link_next(packer, node)
			}
			y, waste := skyline_find_min_y(packer, node, xpos, width)
			if y + height <= packer.height {
				if y <= best_y {
					if y < best_y || waste < best_waste || (waste == best_waste && xpos < best_x) {
						best_x = xpos
						best_y = y
						best_waste = waste
						best = prev
					}
				}
			}
			tail = packer.nodes[tail].next
		}
	}

	fr.prev = best
	fr.x = best_x
	fr.y = best_y
	return
}

// pack_rectangle places a single width x height rectangle, reporting failure
// when it cannot fit or the node pool is exhausted.
@(private = "file")
pack_rectangle :: proc(packer: ^Packer, width, height: int) -> (x, y: int, packed: bool) {
	res := find_best_pos(packer, width, height)

	// bail if it failed, the best node doesn't fit, or we're out of memory
	if res.prev == NIL || res.y+height > packer.height || packer.free_head == NIL {
		return 0, 0, false
	}

	// on success, create a new node into the free list
	node := packer.free_head
	packer.nodes[node].x = res.x
	packer.nodes[node].y = res.y + height
	packer.free_head = link_next(packer, node)

	// insert the new node into the right starting point; 'cur' points to the
	// remaining nodes needing to be stitched back in
	cur := link_next(packer, res.prev)
	if packer.nodes[cur].x < res.x {
		// preserve the existing one, so start testing with the next one
		next := packer.nodes[cur].next
		packer.nodes[cur].next = node
		cur = next
	} else {
		link_set(packer, res.prev, node)
	}

	// from here, traverse cur and free nodes until one that shouldn't be freed
	for cur != NIL && link_next(packer, cur) != NIL && packer.nodes[link_next(packer, cur)].x <= res.x+width {
		next := link_next(packer, cur)
		link_set(packer, cur, packer.free_head)
		packer.free_head = cur
		cur = next
	}

	// stitch the list back in
	packer.nodes[node].next = cur
	if cur != NIL && packer.nodes[cur].x < res.x+width {
		packer.nodes[cur].x = res.x + width
	}

	return res.x, res.y, true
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
// At most the number of nodes chosen by [init] can be packed; extra requests
// beyond that capacity stay unpacked rather than overflowing the skyline
// storage. Check was_packed per result as well.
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
	all_packed = true

	n := min(len(requests), max(packer.num_nodes - 2, 0))
	if n <= 0 {
		all_packed = len(requests) == 0
		return
	}

	// scratch copies keyed by original index so we never reorder the caller's
	// request slice and so the sort inside is stable w.r.t. request order.
	tagged := make([]Tagged, n, allocator)
	defer delete(tagged)
	for request, i in requests[:n] {
		tagged[i] = Tagged {
			w    = request.w + padding * 2,
			h    = request.h + padding * 2,
			orig = i,
		}
	}

	if should_sort {
		slice.sort_by(tagged[:], proc(a, b: Tagged) -> bool {
			switch {
			case a.h != b.h:
				return a.h > b.h
			case a.w != b.w:
				return a.w > b.w
			case:
				return a.orig < b.orig
			}
		})
		for tag in tagged {
			place(packer, &results[tag.orig], tag, requests[tag.orig], padding, &all_packed)
		}
	} else {
		for i in 0 ..< n {
			place(packer, &results[tagged[i].orig], tagged[i], requests[tagged[i].orig], padding, &all_packed)
		}
	}

	return
}

// Tagged is a padded request plus its original request index, used as the
// packing unit so the caller's slice is never mutated.
Tagged :: struct {
	w, h:   int,
	orig:   int,
}

@(private = "file")
place :: proc(
	packer: ^Packer,
	result: ^Result,
	tag: Tagged,
	request: Request,
	padding: int,
	all_packed: ^bool,
) {
	result^ = Result {
		w = request.w,
		h = request.h,
		was_packed = true,
	}
	if request.w == 0 || request.h == 0 {
		// empty rectangle needs no space
		return
	}
	x, y, packed := pack_rectangle(packer, tag.w, tag.h)
	if packed {
		result.x = x + padding
		result.y = y + padding
	} else {
		result.was_packed = false
		all_packed^ = false
	}
}
