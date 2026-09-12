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
// The Skyline algorithm
//
// The bin is imagined as a city skyline viewed from the left: a sequence of
// horizontal "steps" from y=0 on the left to the right edge. Each step is a
// skyline node: {x, y, next} where x is where the step starts and y is its
// height. The sentinel node at the right edge has y = INFINITY so the
// iterator always terminates.
//
// To place a rectangle of width w at x0 the algorithm walks the skyline
// from x0 to x0+w, finds the maximum y in that range (the rectangle's
// bottom edge), and records it. It then rewrites the skyline to include a
// new step at x0 with height = max_y + h (the rectangle's top), pruning
// any existing steps that fall entirely under the rectangle.
//
// The "Bottom-Left" heuristic (Skyline_default) picks the placement with
// the lowest y over all valid x positions; the "Best-Fit" heuristic
// (Skyline_BF_sortHeight) additionally prefers placements with the least
// wasted area beneath the rectangle, and tries right-aligning each
// rectangle against every skyline node (at the cost of ~2x time).
//
// Node pool
//
// The skyline nodes live in a flat []Node pool of length >= max_rects + 2.
// Nodes 0 and 1 are the active-chain sentinel pair (see below). Nodes
// 2 ..< len are initially threaded into a free list via their .next field.
// When a rectangle is placed, one node is popped from the free list, its x
// and y are set to the rectangle's top edge, and it is spliced into the
// active chain. When a skyline step becomes redundant it is recycled back
// into the free list. The free list never grows; it can only shrink, so
// capacity is bounded by the initial allocation.
//
// Two sentinel nodes (extra[2] in the original C code, nodes[0..1] here)
// are required so the optimal user-node-count is `width` rather than
// `width + 2`.  Node 0 covers the full bin width at y=0 (the initial
// flat skyline). Node 1 is the right-edge terminator with y = INFINITY;
// its x position is stored but we never need to scan past it, so it
// also serves as the proof the scan loop always terminates.
//
// The link indirection trick
//
// The active chain is singly-linked, but we frequently need to rewrite
// the *owner* of a link (e.g. the active-head or a node's .next) without
// knowing whether the owner is the global head or a previous node.  To
// avoid special-casing, we pass a "link owner" index: the special value
// HEAD_LINK means "the packer's active_head field", and any other value
// means "the .next field of nodes[link]".  link_next / link_set perform
// this indirection so the rest of the code stays clean.
//
// Width quantization
//
// Each placed rectangle consumes at most one skyline node. The skyline
// for a bin of width W can grow to at most W+1 nodes, but the free list
// only has `free_count` nodes available.  To guarantee the algorithm
// never runs out of temporary storage, request widths are quantized to
// multiples of `align`, which is ceil(width / free_count).  Setting
// align = 1 (via setup_allow_out_of_mem) disables quantization for
// tighter packing at the risk of running out of nodes.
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

import "core:mem"
import "core:slice"

@(private = "file")
INFINITY :: 1 << 30

@(private = "file")
NIL :: -1

// HEAD_LINK is a sentinel link-owner index meaning "the packer's active
// head" rather than a specific node.  It lets link_next/link_set avoid
// special-casing the head-of-list write.
@(private = "file")
HEAD_LINK :: -2

// Heuristic selects which packing strategy [pack] uses.
//
// Skyline_default (Bottom-Left) picks the placement with the lowest y over
// all valid x positions.  It is fast (single scan per candidate) and works
// well for most atlas layouts.
//
// Skyline_BF_sortHeight (Best-Fit) additionally minimises the wasted area
// beneath the placed rectangle and also tries aligning the rectangle's
// right edge to each skyline node.  This usually packs tighter but takes
// about twice as long because of the extra right-alignment pass.
//
// Different heuristics produce better/worse results for different data
// sets; Skyline_default is a sensible, faster starting point.
Heuristic :: enum i32 {
	Skyline_default = 0,
	Skyline_BL_sortHeight = 0,
	Skyline_BF_sortHeight,
}

// Request is the size of a single rectangle to pack. Requests are not
// mutated; [pack] copies them into internal scratch before sorting.
Request :: struct {
	w: int,
	h: int,
}

// Result is the placement outcome for one request, index-aligned with it.
//
// If was_packed is false the rectangle did not fit and all fields except
// w/h are zeroed.  Otherwise the rectangle content occupies
// [x, x+w) x [y, y+h) inside the bin; the padding passed to [pack] is not
// part of the rectangle itself — it only shifts x/y and keeps gaps between
// neighboring contents, so the padded slot spans [x-padding, x+w+padding)
// x [y-padding, y+h+padding).
//
// Coordinates are bottom-left in Cartesian terms (y increases upward), or
// top-left if you imagine y increasing downward — the packer is
// orientation-agnostic.
Result :: struct {
	x:          int,
	y:          int,
	w:          int,
	h:          int,
	was_packed: bool,
}

// Node is a single step in the skyline. x is the horizontal position where
// this step starts, y is its height, and next is the index of the next node
// (NIL for the right-edge sentinel).  Nodes live in a flat pool owned by
// [Packer]; the pool is partitioned at runtime into the active skyline chain
// (linked through active_head) and a free list (linked through free_head).
// Callers never inspect or construct Node values directly.
@(private = "file")
Node :: struct {
	x, y: int,
	next: int,
}

// Packer places rectangles into a single width x height bin using the
// skyline heuristic.
//
// Internally it maintains an active-chain of skyline nodes (singly-linked
// through .next, head stored in active_head) plus a free-list of unused
// nodes (head in free_head).  During [init] both chains are carved from
// a single []Node pool: nodes 0 and 1 are the sentinel pair (the initial
// flat skyline), and the remainder are threaded into the free list.
//
// Storage is allocated once during [init]: enough skyline nodes for up to
// max_rects rectangles plus at least one node per column of the bin so that
// request widths are never quantized (see [setup_allow_out_of_mem] for the
// alternative). Nothing else is allocated except the slices returned by
// [pack] and transient scratch inside it, so a Packer can be reused for many
// bins by calling [init] again.
Packer :: struct {
	nodes:       []Node, // skyline node pool: active chain + free chain interleaved
	allocator:   mem.Allocator, // allocator the node pool was allocated with (used on destroy/re-init)
	width:       int,
	height:      int,
	align:       int, // quantization to keep free nodes sufficient (see setup_allow_out_of_mem)
	initialized: bool,
	heuristic:   Heuristic,
	active_head: int, // index of the first active skyline node
	free_head:   int, // index of the first free node
}

// free_count returns the number of nodes available for packing.  The pool
// always has two sentinel nodes that can never be consumed, so the usable
// count is len(nodes) - 2.
@(private = "file")
free_count :: proc(p: ^Packer) -> int {
	return max(len(p.nodes) - 2, 0)
}

// ---------------------------------------------------------------------------
// Lifecycle.
// ---------------------------------------------------------------------------

// init prepares packer for packing into a fresh width x height bin that can
// hold at most max_rects rectangles, resetting any previous state.
//
// The heuristic argument selects the packing heuristic subsequent [pack]
// calls use (see [Heuristic]).
//
// It must be called before every new bin; calling [pack] again afterwards
// without re-initializing continues filling the current bin instead.
//
// The node pool is sized to max(max_rects, width) + 2, which guarantees
// that even in the worst case (every rectangle is one pixel wide) the
// skyline never needs more nodes than are available.  If max_rects <= 0
// the packer is initialized to an empty state that rejects all placements.
init :: proc(
	packer: ^Packer,
	width, height: int,
	max_rects: int,
	heuristic := Heuristic.Skyline_default,
	allocator := context.allocator,
) {
	// If the packer was previously used, free the old node pool before
	// overwriting — re-init for a new bin must not leak.
	if packer.initialized {
		delete(packer.nodes, packer.allocator)
	}
	// Reset the struct to zero/defaults, recording the new allocator so
	// destroy and future re-inits can free with the correct one.
	packer^ = Packer {
		width     = width,
		height    = height,
		allocator = allocator,
	}
	// A zero or negative max_rects creates an empty packer that rejects
	// every placement — useful for dry-run sizing.
	if max_rects <= 0 {
		return
	}
	// Allocate the node pool: max(max_rects, width) + 2 guarantees at
	// least one free node per column even if every rectangle is one pixel
	// wide.  The +2 accounts for the two sentinel nodes.
	packer.nodes = make([]Node, max(max_rects, width) + 2, allocator)
	init_target(packer, width, height, packer.nodes)
	setup_heuristic(packer, heuristic)
}

// destroy releases all storage owned by the packer. Safe to call on an
// already destroyed or never initialized packer.
destroy :: proc(packer: ^Packer) {
	if packer.initialized {
		delete(packer.nodes, packer.allocator)
	}
	packer^ = {}
}

// ---------------------------------------------------------------------------
// Configuration.
// ---------------------------------------------------------------------------

// setup_allow_out_of_mem controls width quantization.  When allow is false
// (the default) request widths are rounded up to multiples of
// ceil(width / free_count) so the skyline never grows beyond the pool.
// This guarantees the algorithm never runs out of nodes, at the cost of
// slightly wider packed slots.
//
// When allow is true, widths are used exactly (align = 1).  This gives
// tighter packing but the algorithm can fail with an out-of-nodes error
// even though the rectangles physically fit in the bin.
//
// The original C comment: "A smarter approach would be to only quantize
// once we've hit OOM, then we could get rid of this parameter."
@(private = "file")
setup_allow_out_of_mem :: proc(packer: ^Packer, allow: bool) {
	if allow {
		// no quantization: use exact widths (tighter packing, may run out of nodes)
		packer.align = 1
	} else {
		// quantize widths so that free_count * align >= width, guaranteeing
		// the skyline never needs more nodes than the pool provides
		free := max(free_count(packer), 1)
		packer.align = (packer.width + free - 1) / free
	}
}

// setup_heuristic selects the packing heuristic used by subsequent [pack]
// calls. [init] already accepts a heuristic, so this is only needed to
// switch between packs without re-initializing.
@(private = "file")
setup_heuristic :: proc(packer: ^Packer, heuristic: Heuristic) {
	if !packer.initialized {
		panic("rect_pack: init_target not called")
	}
	switch heuristic {
	case .Skyline_default, .Skyline_BF_sortHeight:
		packer.heuristic = heuristic
	case:
		panic("rect_pack: invalid heuristic")
	}
}

// init_target initializes the skyline around an externally provided node
// array, exactly as the underlying STB function does.  [init] wraps this
// and owns the storage; you only need this if you manage the node memory
// yourself.
//
// The initial skyline is a single flat step from x=0 to x=width at y=0
// (node 0), terminated by a sentinel at x=width with y=INFINITY (node 1).
// All remaining nodes in the array are threaded into the free list.
@(private = "file")
init_target :: proc(packer: ^Packer, width, height: int, nodes: []Node) {
	n := len(nodes)
	assert(n >= 2)

	// Thread nodes 2 ..< n-1 into a singly-linked free list.
	// Each node's .next points to the next index; the last node terminates
	// with NIL.  This gives us n-2 free nodes to consume during packing.
	for i in 2 ..< n - 1 {
		nodes[i].next = i + 1
	}
	nodes[n - 1].next = NIL

	packer.initialized = true
	packer.heuristic = .Skyline_default
	// free_head starts at node 2 (first non-sentinel); if only 2 nodes exist
	// there are no free nodes to place into, so mark the list empty.
	packer.free_head = 2 if n > 2 else NIL
	packer.width = width
	packer.height = height

	// The initial skyline is a single horizontal step from x=0 to x=width
	// at height y=0, followed by the right-edge sentinel at y=INFINITY.
	// Node 0 (left step) points at node 1 (sentinel), which terminates
	// with NIL — the active chain is 0 -> 1 -> NIL.
	nodes[0] = Node{0, 0, 1}
	nodes[1] = Node{width, INFINITY, NIL}
	packer.active_head = 0

	setup_allow_out_of_mem(packer, false)
}

// ---------------------------------------------------------------------------
// Skyline linked-list helpers.
// ---------------------------------------------------------------------------

// link_next reads the node index stored at the "link owner" link.  The
// special value HEAD_LINK means "the packer's active_head field"; any other
// value is an index into the nodes array whose .next field is read.
//
// This indirection exists because the active chain is singly-linked and
// we frequently need to rewrite the predecessor of a node without knowing
// whether the predecessor is a previous node or the list head.  The C
// original uses stbrp_node** (pointer-to-pointer) for this; we use an
// integer tag that encodes the same idea without pointer aliasing.
@(private = "file")
link_next :: proc(p: ^Packer, link: int) -> int {
	return p.active_head if link == HEAD_LINK else p.nodes[link].next
}

// link_set stores value into the .next field of the link owner link.
// When link is HEAD_LINK it writes the packer's active_head.
@(private = "file")
link_set :: proc(p: ^Packer, link, value: int) {
	if link == HEAD_LINK {
		p.active_head = value
	} else {
		p.nodes[link].next = value
	}
}

// skyline_find_min_y computes two things in a single left-to-right scan:
//
//  1. min_y — the maximum skyline height over the horizontal range
//     [x0, x0+width).  This is the lowest y-coordinate at which a
//     rectangle of the given width can be placed starting at x0 without
//     overlapping the existing skyline.
//
//  2. waste_area — the total area between the skyline and min_y over that
//     same range.  This is the "dead space" that the new rectangle will
//     leave beneath it.  The Best-Fit heuristic uses waste_area to prefer
//     placements with less dead space when two candidates share the same y.
//
// The scan walks the active chain starting from node 'first'.  Each
// iteration handles one skyline segment.  When a node's y exceeds the
// current min_y the minimum is raised and the accumulated visited_width is
// used to charge waste for the lower region we already passed.  When a
// node's y is below the current min_y, waste is added for the strip
// between that node's y and min_y.  The first node may straddle x0, so
// its contribution is clamped to [x0, node.next.x).
@(private = "file")
skyline_find_min_y :: proc(p: ^Packer, first, x0, width: int) -> (min_y, waste_area: int) {
	x1 := x0 + width
	node := first
	visited_width := 0

	// Walk the skyline from 'first' rightward until we pass x1.
	// At each step we update min_y (the highest y in the range) and
	// waste_area (the total dead space between the skyline and min_y).
	for p.nodes[node].x < x1 {
		nxt := p.nodes[node].next
		if p.nodes[node].y > min_y {
			// This segment is higher than any we've seen: raise min_y.
			// Everything we already visited was below this new min_y, so
			// charge waste for the gap between old min_y and new min_y
			// across all previously visited width.
			waste_area += visited_width * (p.nodes[node].y - min_y)
			min_y = p.nodes[node].y
			// Accumulate the width of this segment.  On the first iteration
			// the segment may start before x0, so clamp to [x0, nxt.x).
			if p.nodes[node].x < x0 {
				visited_width += p.nodes[nxt].x - x0
			} else {
				visited_width += p.nodes[nxt].x - p.nodes[node].x
			}
		} else {
			// This segment is at or below min_y: charge waste for the strip
			// between this segment's y and min_y, but only for the width
			// that falls inside our [x0, x1) range and hasn't been counted yet.
			under_width := min(p.nodes[nxt].x - p.nodes[node].x, width - visited_width)
			waste_area += under_width * (min_y - p.nodes[node].y)
			visited_width += under_width
		}
		node = p.nodes[node].next
	}
	return
}

// ---------------------------------------------------------------------------
// Skyline placement.
// ---------------------------------------------------------------------------

// find_result is the outcome of searching for the best placement of a single
// rectangle.  x/y give the placement coordinates (or INFINITY if no fit
// was found) and link is the link-owner index whose .next must be
// rewritten when the rectangle is spliced into the active chain.
@(private = "file")
find_result :: struct {
	x, y: int,
	link: int,
}

// find_best_pos searches the skyline for the best position to place a
// rectangle of the given (padded) dimensions.
//
// The search has two passes.  The first pass (shared by both heuristics)
// walks the active chain left-to-right, testing each node's x as a
// candidate left-edge.  For Bottom-Left, the candidate with the lowest y
// wins.  For Best-Fit, the candidate with the lowest y and, as a tie-
// breaker, the least waste_area wins; additionally, candidates that would
// place the rectangle above the bin top (y + height > p.height) are
// rejected.
//
// The second pass (Best-Fit only) tries aligning the rectangle's right
// edge to each skyline node's x.  This catches cases where right-aligning
// reduces waste, e.g.:
//
//    ____________________              |                         |
//   |____________________|    into     |             ____________|
//                                      |____________|
//
// This second pass is what makes Best-Fit about 2x slower than
// Bottom-Left.
@(private = "file")
find_best_pos :: proc(p: ^Packer, req_width, height: int) -> (fr: find_result) {
	fr.link = NIL

	// Quantize the request width up to the next multiple of p.align so
	// the skyline never grows beyond the pool capacity.
	width := (req_width + p.align - 1)
	width -= width % p.align

	// Quick rejection: impossible dimensions can never fit.
	if width > p.width || height > p.height {
		return
	}

	best_waste := INFINITY
	best_x := 0
	best_y := INFINITY
	best := NIL

	// ---- Pass 1: left-aligned candidates (both heuristics) ----
	// Walk the active chain.  For each node, test placing the rectangle's
	// left edge at that node's x.  Call skyline_find_min_y to find the
	// lowest y the rectangle can sit at from that x position.
	node := p.active_head
	prev := HEAD_LINK // prev tracks the link-owner of 'node' for later splice
	heuristic := p.heuristic
	for node != NIL && p.nodes[node].x + width <= p.width {
		y, waste := skyline_find_min_y(p, node, p.nodes[node].x, width)
		switch heuristic {
		case .Skyline_default:
			// Bottom-Left: simply prefer the lowest y.
			if y < best_y {
				best_y = y
				best = prev
			}
		case .Skyline_BF_sortHeight:
			// Best-Fit: reject placements that would exceed the bin height,
			// then prefer lowest y; break ties with least waste.
			if y + height <= p.height && (y < best_y || (y == best_y && waste < best_waste)) {
				best_y = y
				best_waste = waste
				best = prev
			}
		}
		prev = node
		node = p.nodes[node].next
	}

	// Resolve the x-coordinate of the winning left-aligned candidate.
	// If no candidate was found (best == NIL), x defaults to 0.
	best_x = 0 if best == NIL else p.nodes[link_next(p, best)].x

	// ---- Pass 2: right-aligned candidates (Best-Fit only) ----
	// For each skyline node whose x is >= width, try placing the rectangle
	// with its right edge aligned to that x.  This catches cases where
	// right-aligning reduces waste that left-alignment would leave.
	if heuristic == .Skyline_BF_sortHeight {
		tail := p.active_head
		node = p.active_head
		prev = HEAD_LINK
		// Advance tail until its x >= width (the first node that can serve
		// as a right-edge anchor for a rectangle of this width).
		for tail != NIL && p.nodes[tail].x < width {
			tail = p.nodes[tail].next
		}
		// For each admissible tail, compute the candidate xpos and evaluate
		// it just like pass 1.
		for tail != NIL {
			xpos := p.nodes[tail].x - width
			// Advance node/prev so that node is the first skyline node at
			// or past xpos — the starting point for skyline_find_min_y.
			for node != NIL && p.nodes[link_next(p, node)].x <= xpos {
				prev = node
				node = link_next(p, node)
			}
			y, waste := skyline_find_min_y(p, node, xpos, width)
			if y + height <= p.height && y <= best_y {
				// Prefer lower y; break ties with less waste, then with
				// the leftmost xpos for determinism.
				if y < best_y || waste < best_waste || (waste == best_waste && xpos < best_x) {
					best_x = xpos
					best_y = y
					best_waste = waste
					best = prev
				}
			}
			tail = p.nodes[tail].next
		}
	}

	fr = {best_x, best_y, best}
	return
}

// pack_single places a single rectangle by:
//
//  1. Finding the best position via find_best_pos.
//
//  2. Bail if the search failed, the rectangle exceeds the bin height, or
//     the free list is empty (no nodes left to represent the new skyline
//     step).
//
//  3. Pop a node from the free list and set its x/y to the rectangle's
//     top-left corner (x, y + height).  This new node represents the
//     skyline step *above* the placed rectangle.
//
//  4. Splice the new node into the active chain at the correct position:
//     - If the predecessor node ends before the rectangle's left edge,
//       keep the predecessor and start unlinking from its successor.
//     - Otherwise rewrite the predecessor's link to point at the new node.
//
//  5. Walk forward from the splice point, recycling any intermediate nodes
//     whose x falls inside [res.x, res.x + width).  These nodes represent
//     skyline steps that are now completely covered by the rectangle and
//     are no longer needed.
//
//  6. Stitch the remaining chain back: the new node's .next points to the
//     first surviving node.  If that survivor's x is less than the
//     rectangle's right edge (it straddles the boundary), advance its x
//     to res.x + width so the skyline stays non-decreasing.
@(private = "file")
pack_single :: proc(p: ^Packer, width, height: int) -> (x, y: int, ok: bool) {
	res := find_best_pos(p, width, height)

	// Bail if:
	//  1. The search found no candidate (res.link == NIL).
	//  2. The candidate y + height exceeds the bin top.
	//  3. The free list is empty — no node available to represent the new
	//     skyline step above the placed rectangle.
	if res.link == NIL || res.y + height > p.height || p.free_head == NIL {
		return
	}

	// Pop a node from the free list and initialise it as the new skyline
	// step at the rectangle's top edge.  This is the node that will be
	// spliced into the active chain in the next steps.
	node := p.free_head
	p.nodes[node].x = res.x
	p.nodes[node].y = res.y + height
	p.free_head = link_next(p, node)

	// Splice the new node into the active chain after 'res.link'.
	// 'cur' is the first node whose position we need to decide about.
	cur := link_next(p, res.link)
	if p.nodes[cur].x < res.x {
		// The current node starts before the rectangle's left edge — it
		// is not covered by the rectangle, so keep it.  Rewire its .next
		// to point at the new node, then continue with cur's successor.
		nxt := p.nodes[cur].next
		p.nodes[cur].next = node
		cur = nxt
	} else {
		// The current node starts at or after the rectangle's left edge —
		// the new node takes its place.
		link_set(p, res.link, node)
	}

	// Walk forward and recycle any intermediate nodes that fall entirely
	// under the rectangle (their x <= res.x + width).  These skyline steps
	// are now invisible — the rectangle covers them — so they go back to
	// the free list for future placements.
	for cur != NIL && link_next(p, cur) != NIL && p.nodes[link_next(p, cur)].x <= res.x + width {
		nxt := link_next(p, cur)
		link_set(p, cur, p.free_head)
		p.free_head = cur
		cur = nxt
	}

	// Stitch the remaining chain: the new node points at the first
	// surviving node 'cur'.
	p.nodes[node].next = cur
	// If 'cur' straddles the rectangle's right edge (cur.x < res.x + width),
	// advance its x so the skyline stays non-decreasing — the covered
	// portion of this step is consumed by the rectangle.
	if cur != NIL && p.nodes[cur].x < res.x + width {
		p.nodes[cur].x = res.x + width
	}

	return res.x, res.y, true
}

// ---------------------------------------------------------------------------
// Public packing API.
// ---------------------------------------------------------------------------

// pack places every requested rectangle into the current bin and returns
// placements index-aligned with requests, allocated with the given
// allocator. The second return reports whether every request was packed.
//
// The algorithm:
//  1. Copy requests into scratch (Tagged), adding padding on each side and
//     recording original indices so the caller's slice is never reordered.
//  2. Sort the scratch tallest-first (deterministic tie-break by index) so
//     large rectangles are placed first when the skyline is most open.
//  3. Place each rectangle via pack_single, which modifies the skyline
//     node pool but nothing else.
//  4. Results are written back index-aligned with the original requests.
//
// Calling pack again on the same packer continues filling the current bin;
// call [init] first to start a new bin.  Requests are copied into scratch
// before packing, so the caller's slice is never reordered and stays safe
// to read from other threads.
//
// At most free_count rectangles can be packed per call; extra requests
// beyond that capacity stay unpacked rather than overflowing the skyline
// storage.  Check was_packed per result as well.
//
// The returned slice does not track its allocator; free it with that same
// allocator.
//
// padding grows every rectangle by padding pixels on each side before
// packing (to w+2*padding by h+2*padding) so packed rectangles never touch;
// this prevents edge bleeding when a shared sheet is sampled with linear
// filtering.  It defaults to 1.  Results are padding-free: x/y point at the
// content (slot origin + padding) and w/h mirror the request size.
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
	// Allocate the result slice up front — one slot per request, zeroed.
	// Results that couldn't be packed keep was_packed = false.
	results = make([]Result, len(requests), allocator)
	all_packed = true

	// Clamp the number of rectangles we'll attempt to pack to the number
	// of free nodes available.  Each placement consumes at most one node;
	// exceeding this would corrupt the skyline.
	n := min(len(requests), free_count(packer))
	if n <= 0 {
		all_packed = len(requests) == 0
		return
	}

	// Copy the first n requests into scratch, adding padding on each side
	// (w+2*padding, h+2*padding) and recording the original index.  This
	// preserves the caller's slice and makes the sort stable w.r.t.
	// request order.
	tagged := make([]Tagged, n, allocator)
	defer delete(tagged, allocator)
	for request, i in requests[:n] {
		tagged[i] = Tagged {
			w    = request.w + padding * 2,
			h    = request.h + padding * 2,
			orig = i,
		}
	}

	// Sort tallest-first so the largest rectangles are placed first while
	// the skyline is most open and has the most room.  Tie-breakers
	// (width, then original index) keep the layout deterministic.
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
	}

	// Place each rectangle in sorted order, writing results back at the
	// original index so results[i] corresponds to requests[i].
	for tag in tagged {
		result := &results[tag.orig]
		result.w = requests[tag.orig].w
		result.h = requests[tag.orig].h

		if request_is_empty(requests[tag.orig]) {
			// Zero-extent rectangle occupies no space — mark it packed
			// without touching the skyline.
			result.was_packed = true
			continue
		}

		// Pack the padded rectangle, then shift the reported coordinates
		// by +padding so the result points at the content origin, not the
		// padded slot origin.
		x, y, packed := pack_single(packer, tag.w, tag.h)
		result.x = x + padding
		result.y = y + padding
		result.was_packed = packed
		all_packed &= packed
	}
	return
}

// request_is_empty reports whether a request has zero extent on either axis.
// Empty rectangles need no space and are marked packed immediately.
@(private = "file")
request_is_empty :: #force_inline proc(r: Request) -> bool {
	return r.w == 0 || r.h == 0
}

// Tagged is a padded request plus its original request index.  It is the
// internal sorting/packing unit so the caller's request slice is never
// mutated and so the sort is stable with respect to request order.
@(private = "file")
Tagged :: struct {
	w, h: int,
	orig: int,
}
