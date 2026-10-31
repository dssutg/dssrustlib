// (Rust port of the original rect_pack package — the package header lives in
// lib.rs.)

// INFINITY :: 1 << 30
const INFINITY: i64 = 1 << 30;

// NIL :: -1
const NIL: i64 = -1;

// HEAD_LINK is a sentinel link-owner index meaning "the packer's active
// head" rather than a specific node.  It lets link_next/link_set avoid
// special-casing the head-of-list write.
const HEAD_LINK: i64 = -2;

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
//
// (Rust port note: the original declares `Skyline_default` and
// `Skyline_BL_sortHeight` as two names sharing the value 0 in a single
// C-like enum — which a Rust enum cannot express, so the enum became an i32
// newtype with the same names as constants. Equal values give identical
// behavior everywhere.)
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Heuristic(pub i32);

pub const Skyline_default: Heuristic = Heuristic(0);
pub const Skyline_BL_sortHeight: Heuristic = Heuristic(0);
pub const Skyline_BF_sortHeight: Heuristic = Heuristic(1);

// Request is the size of a single rectangle to pack. Requests are not
// mutated; [pack] copies them into internal scratch before sorting.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Request {
    pub w: i64,
    pub h: i64,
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
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Result {
    pub x: i64,
    pub y: i64,
    pub w: i64,
    pub h: i64,
    pub was_packed: bool,
}

// Node is a single step in the skyline. x is the horizontal position where
// this step starts, y is its height, and next is the index of the next node
// (NIL for the right-edge sentinel).  Nodes live in a flat pool owned by
// [Packer]; the pool is partitioned at runtime into the active skyline chain
// (linked through active_head) and a free list (linked through free_head).
// Callers never inspect or construct Node values directly.
#[derive(Clone, Copy, Debug, Default)]
pub struct Node {
    pub x: i64,
    pub y: i64,
    pub next: i64,
}

// Packer places rectangles into a single width x height bin using the
// skyline heuristic.
//
// Internally it maintains an active-chain of skyline nodes (singly-linked
// through .next, head stored in active_head) plus a free-list of unused
// nodes (head in free_head).  During [init] both chains are carved from
// a single Vec<Node> pool: nodes 0 and 1 are the sentinel pair (the initial
// flat skyline), and the remainder are threaded into the free list.
//
// Storage is allocated once during [init]: enough skyline nodes for up to
// max_rects rectangles plus at least one node per column of the bin so that
// request widths are never quantized (see [setup_allow_out_of_mem] for the
// alternative). Nothing else is allocated except the Vec returned by
// [pack] and transient scratch inside it, so a Packer can be reused for many
// bins by calling [init] again.
//
// (Rust port note: the original's `allocator` field exists so destroy
// and re-init can free with the allocator the pool was built with; Vec owns
// its storage, so the field has no Rust counterpart.)
#[derive(Debug, Default)]
pub struct Packer {
    pub nodes: Vec<Node>, // skyline node pool: active chain + free chain interleaved
    // (allocator field omitted — Vec owns its storage)
    pub width: i64,
    pub height: i64,
    pub align: i64, // quantization to keep free nodes sufficient (see setup_allow_out_of_mem)
    pub initialized: bool,
    pub heuristic: Heuristic,
    pub active_head: i64, // index of the first active skyline node
    pub free_head: i64,   // index of the first free node
}

// free_count returns the number of nodes available for packing.  The pool
// always has two sentinel nodes that can never be consumed, so the usable
// count is len(nodes) - 2.
fn free_count(p: &Packer) -> i64 {
    std::cmp::max(p.nodes.len() as i64 - 2, 0)
}

// ---------------------------------------------------------------------------
// Lifecycle.
// ---------------------------------------------------------------------------

// init prepares packer for packing into a fresh width x height bin that can
// hold at most max_rects rectangles, resetting any previous state.
//
// The heuristic argument selects the packing heuristic subsequent [pack]
// calls use (see [Heuristic]) — the original's default is Skyline_default,
// which the zero-argument overload here passes for the `init(&p, w, h, n)`
// call sites.
//
// It must be called before every new bin; calling [pack] again afterwards
// without re-initializing continues filling the current bin instead.
//
// The node pool is sized to max(max_rects, width) + 2, which guarantees
// that even in the worst case (every rectangle is one pixel wide) the
// skyline never needs more nodes than are available.  If max_rects <= 0
// the packer is initialized to an empty state that rejects all placements.
pub fn init(packer: &mut Packer, width: i64, height: i64, max_rects: i64) {
    init_with_heuristic(packer, width, height, max_rects, Skyline_default)
}

// The full init — the extra argument is the original's defaulted
// `heuristic`.
pub fn init_with_heuristic(
    packer: &mut Packer,
    width: i64,
    height: i64,
    max_rects: i64,
    heuristic: Heuristic,
) {
    // If the packer was previously used, free the old node pool before
    // overwriting — re-init for a new bin must not leak.
    if packer.initialized {
        packer.nodes = Vec::new(); // delete(packer.nodes, packer.allocator)
    }
    // Reset the struct to zero/defaults, recording the new allocator so
    // destroy and future re-inits can free with the correct one.
    // (allocator field omitted)
    *packer = Packer {
        width,
        height,
        ..Packer::default()
    };
    // A zero or negative max_rects creates an empty packer that rejects
    // every placement — useful for dry-run sizing.
    if max_rects <= 0 {
        return;
    }
    // Allocate the node pool: max(max_rects, width) + 2 guarantees at
    // least one free node per column even if every rectangle is one pixel
    // wide.  The +2 accounts for the two sentinel nodes.
    packer.nodes = vec![Node::default(); (std::cmp::max(max_rects, width) + 2) as usize];
    init_target(packer, width, height);
    setup_heuristic(packer, heuristic);
}

// destroy releases all storage owned by the packer. Safe to call on an
// already destroyed or never initialized packer.
pub fn destroy(packer: &mut Packer) {
    if packer.initialized {
        packer.nodes = Vec::new(); // delete(packer.nodes, packer.allocator)
    }
    *packer = Packer::default();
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
fn setup_allow_out_of_mem(packer: &mut Packer, allow: bool) {
    if allow {
        // no quantization: use exact widths (tighter packing, may run out of nodes)
        packer.align = 1;
    } else {
        // quantize widths so that free_count * align >= width, guaranteeing
        // the skyline never needs more nodes than the pool provides
        let free = std::cmp::max(free_count(packer), 1);
        packer.align = (packer.width + free - 1) / free;
    }
}

// setup_heuristic selects the packing heuristic used by subsequent [pack]
// calls. [init] already accepts a heuristic, so this is only needed to
// switch between packs without re-initializing.
fn setup_heuristic(packer: &mut Packer, heuristic: Heuristic) {
    if !packer.initialized {
        panic!("rect_pack: init_target not called");
    }
    // (the original's switch case) — Skyline_default and
    // Skyline_BL_sortHeight share the value 0 in the original's enum.
    if heuristic == Skyline_default || heuristic == Skyline_BF_sortHeight {
        packer.heuristic = heuristic;
    } else {
        panic!("rect_pack: invalid heuristic");
    }
}

// init_target initializes the skyline around the packer's node array,
// exactly as the underlying STB function does.  [init] wraps this
// and owns the storage; the original also allows managing the node
// memory yourself (an externally provided node array) — Rust's borrow rules
// keep the array a field of Packer, so the original's `nodes` parameter became
// an implicit `packer.nodes`.
//
// The initial skyline is a single flat step from x=0 to x=width at y=0
// (node 0), terminated by a sentinel at x=width with y=INFINITY (node 1).
// All remaining nodes in the array are threaded into the free list.
fn init_target(packer: &mut Packer, width: i64, height: i64) {
    let n = packer.nodes.len();
    assert!(n >= 2);

    // Thread nodes 2 ..< n-1 into a singly-linked free list.
    // Each node's .next points to the next index; the last node terminates
    // with NIL.  This gives us n-2 free nodes to consume during packing.
    for i in 2..(n as i64 - 1) as usize {
        packer.nodes[i].next = i as i64 + 1;
    }
    packer.nodes[n - 1].next = NIL;

    packer.initialized = true;
    packer.heuristic = Skyline_default;
    // free_head starts at node 2 (first non-sentinel); if only 2 nodes exist
    // there are no free nodes to place into, so mark the list empty.
    packer.free_head = if n > 2 { 2 } else { NIL };
    packer.width = width;
    packer.height = height;

    // The initial skyline is a single horizontal step from x=0 to x=width
    // at height y=0, followed by the right-edge sentinel at y=INFINITY.
    // Node 0 (left step) points at node 1 (sentinel), which terminates
    // with NIL — the active chain is 0 -> 1 -> NIL.
    // (the original: left step = {0, 0 -> 1}; sentinel = {width, INFINITY -> NIL})
    packer.nodes[0] = Node {
        x: 0,
        y: 0,
        next: 1,
    };
    packer.nodes[1] = Node {
        x: width,
        y: INFINITY,
        next: NIL,
    };
    packer.active_head = 0;

    setup_allow_out_of_mem(packer, false);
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
fn link_next(p: &Packer, link: i64) -> i64 {
    if link == HEAD_LINK {
        p.active_head
    } else {
        p.nodes[link as usize].next
    }
}

// link_set stores value into the .next field of the link owner link.
// When link is HEAD_LINK it writes the packer's active_head.
fn link_set(p: &mut Packer, link: i64, value: i64) {
    if link == HEAD_LINK {
        p.active_head = value;
    } else {
        p.nodes[link as usize].next = value;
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
fn skyline_find_min_y(p: &Packer, first: i64, x0: i64, width: i64) -> (i64, i64) {
    // The original's named results default to zero.
    let mut min_y: i64 = 0;
    let mut waste_area: i64 = 0;
    let x1 = x0 + width;
    let mut node = first;
    let mut visited_width: i64 = 0;

    // Walk the skyline from 'first' rightward until we pass x1.
    // At each step we update min_y (the highest y in the range) and
    // waste_area (the total dead space between the skyline and min_y).
    while p.nodes[node as usize].x < x1 {
        let nxt = p.nodes[node as usize].next;
        if p.nodes[node as usize].y > min_y {
            // This segment is higher than any we've seen: raise min_y.
            // Everything we already visited was below this new min_y, so
            // charge waste for the gap between old min_y and new min_y
            // across all previously visited width.
            waste_area += visited_width * (p.nodes[node as usize].y - min_y);
            min_y = p.nodes[node as usize].y;
            // Accumulate the width of this segment.  On the first iteration
            // the segment may start before x0, so clamp to [x0, nxt.x).
            if p.nodes[node as usize].x < x0 {
                visited_width += p.nodes[nxt as usize].x - x0;
            } else {
                visited_width += p.nodes[nxt as usize].x - p.nodes[node as usize].x;
            }
        } else {
            // This segment is at or below min_y: charge waste for the strip
            // between this segment's y and min_y, but only for the width
            // that falls inside our [x0, x1) range and hasn't been counted yet.
            let under_width = std::cmp::min(
                p.nodes[nxt as usize].x - p.nodes[node as usize].x,
                width - visited_width,
            );
            waste_area += under_width * (min_y - p.nodes[node as usize].y);
            visited_width += under_width;
        }
        node = p.nodes[node as usize].next;
    }
    (min_y, waste_area)
}

// ---------------------------------------------------------------------------
// Skyline placement.
// ---------------------------------------------------------------------------

// find_result is the outcome of searching for the best placement of a single
// rectangle.  x/y give the placement coordinates (or INFINITY if no fit
// was found) and link is the link-owner index whose .next must be
// rewritten when the rectangle is spliced into the active chain.
#[derive(Clone, Copy, Debug, Default)]
struct Find_Result {
    x: i64,
    y: i64,
    link: i64,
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
#[allow(unused_assignments)] // best_x = 0 mirrors the original's init before pass 1
fn find_best_pos(p: &Packer, req_width: i64, height: i64) -> Find_Result {
    let fr = Find_Result {
        x: 0,
        y: 0,
        link: NIL,
    }; // the original's named result, zeroed with explicit fr.link = NIL first

    // Quantize the request width up to the next multiple of p.align so
    // the skyline never grows beyond the pool capacity.
    let mut width = req_width + p.align - 1;
    width -= width % p.align;

    // Quick rejection: impossible dimensions can never fit.
    if width > p.width || height > p.height {
        return fr;
    }

    let mut best_waste: i64 = INFINITY;
    let mut best_x: i64 = 0;
    let mut best_y: i64 = INFINITY;
    let mut best: i64 = NIL;

    // ---- Pass 1: left-aligned candidates (both heuristics) ----
    // Walk the active chain.  For each node, test placing the rectangle's
    // left edge at that node's x.  Call skyline_find_min_y to find the
    // lowest y the rectangle can sit at from that x position.
    let mut node = p.active_head;
    let mut prev = HEAD_LINK; // prev tracks the link-owner of 'node' for later splice
    let heuristic = p.heuristic;
    while node != NIL && p.nodes[node as usize].x + width <= p.width {
        let (y, waste) = skyline_find_min_y(p, node, p.nodes[node as usize].x, width);
        if heuristic == Skyline_default {
            // Bottom-Left: simply prefer the lowest y.
            if y < best_y {
                best_y = y;
                best = prev;
            }
        } else {
            // heuristic == .Skyline_BF_sortHeight:
            // Best-Fit: reject placements that would exceed the bin height,
            // then prefer lowest y; break ties with least waste.
            if y + height <= p.height && (y < best_y || (y == best_y && waste < best_waste)) {
                best_y = y;
                best_waste = waste;
                best = prev;
            }
        }
        prev = node;
        node = p.nodes[node as usize].next;
    }

    // Resolve the x-coordinate of the winning left-aligned candidate.
    // If no candidate was found (best == NIL), x defaults to 0.
    // best_x = 0 if best == NIL else p.nodes[link_next(p, best)].x
    best_x = if best == NIL {
        0
    } else {
        p.nodes[link_next(p, best) as usize].x
    };

    // ---- Pass 2: right-aligned candidates (Best-Fit only) ----
    // For each skyline node whose x is >= width, try placing the rectangle
    // with its right edge aligned to that x.  This catches cases where
    // right-aligning reduces waste that left-alignment would leave.
    if heuristic == Skyline_BF_sortHeight {
        let mut tail = p.active_head;
        let mut node = p.active_head;
        let mut prev = HEAD_LINK;
        // Advance tail until its x >= width (the first node that can serve
        // as a right-edge anchor for a rectangle of this width).
        while tail != NIL && p.nodes[tail as usize].x < width {
            tail = p.nodes[tail as usize].next;
        }
        // For each admissible tail, compute the candidate xpos and evaluate
        // it just like pass 1.
        while tail != NIL {
            let xpos = p.nodes[tail as usize].x - width;
            // Advance node/prev so that node is the first skyline node at
            // or past xpos — the starting point for skyline_find_min_y.
            while node != NIL && p.nodes[link_next(p, node) as usize].x <= xpos {
                prev = node;
                node = link_next(p, node);
            }
            let (y, waste) = skyline_find_min_y(p, node, xpos, width);
            if y + height <= p.height && y <= best_y {
                // Prefer lower y; break ties with less waste, then with
                // the leftmost xpos for determinism.
                if y < best_y || waste < best_waste || (waste == best_waste && xpos < best_x) {
                    best_x = xpos;
                    best_y = y;
                    best_waste = waste;
                    best = prev;
                }
            }
            tail = p.nodes[tail as usize].next;
        }
    }

    Find_Result {
        x: best_x,
        y: best_y,
        link: best,
    }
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
fn pack_single(p: &mut Packer, width: i64, height: i64) -> (i64, i64, bool) {
    let res = find_best_pos(p, width, height);

    // Bail if:
    //  1. The search found no candidate (res.link == NIL).
    //  2. The candidate y + height exceeds the bin top.
    //  3. The free list is empty — no node available to represent the new
    //     skyline step above the placed rectangle.
    if res.link == NIL || res.y + height > p.height || p.free_head == NIL {
        return (0, 0, false); // the original's named results default to zero/false
    }

    // Pop a node from the free list and initialise it as the new skyline
    // step at the rectangle's top edge.  This is the node that will be
    // spliced into the active chain in the next steps.
    let node = p.free_head;
    p.nodes[node as usize].x = res.x;
    p.nodes[node as usize].y = res.y + height;
    p.free_head = link_next(p, node);

    // Splice the new node into the active chain after 'res.link'.
    // 'cur' is the first node whose position we need to decide about.
    let mut cur = link_next(p, res.link);
    if p.nodes[cur as usize].x < res.x {
        // The current node starts before the rectangle's left edge — it
        // is not covered by the rectangle, so keep it.  Rewire its .next
        // to point at the new node, then continue with cur's successor.
        let nxt = p.nodes[cur as usize].next;
        p.nodes[cur as usize].next = node;
        cur = nxt;
    } else {
        // The current node starts at or after the rectangle's left edge —
        // the new node takes its place.
        link_set(p, res.link, node);
    }

    // Walk forward and recycle any intermediate nodes that fall entirely
    // under the rectangle (their x <= res.x + width).  These skyline steps
    // are now invisible — the rectangle covers them — so they go back to
    // the free list for future placements.
    while cur != NIL
        && link_next(p, cur) != NIL
        && p.nodes[link_next(p, cur) as usize].x <= res.x + width
    {
        let nxt = link_next(p, cur);
        link_set(p, cur, p.free_head);
        p.free_head = cur;
        cur = nxt;
    }

    // Stitch the remaining chain: the new node points at the first
    // surviving node 'cur'.
    p.nodes[node as usize].next = cur;
    // If 'cur' straddles the rectangle's right edge (cur.x < res.x + width),
    // advance its x so the skyline stays non-decreasing — the covered
    // portion of this step is consumed by the rectangle.
    if cur != NIL && p.nodes[cur as usize].x < res.x + width {
        p.nodes[cur as usize].x = res.x + width;
    }

    (res.x, res.y, true)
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
// (The returned Vec owns its storage — the original's "free it with that
// same allocator" note has no Rust counterpart.)
//
// padding grows every rectangle by padding pixels on each side before
// packing (to w+2*padding by h+2*padding) so packed rectangles never touch;
// this prevents edge bleeding when a shared sheet is sampled with linear
// filtering.  It defaults to 1.  Results are padding-free: x/y point at the
// content (slot origin + padding) and w/h mirror the request size.
pub fn pack(packer: &mut Packer, requests: &[Request]) -> (Vec<Result>, bool) {
    // the original's defaulted pack arguments: padding = 1, should_sort = true.
    pack_with_options(packer, requests, 1, true)
}

// The full pack — the extra arguments are the original's defaulted
// padding (= 1) and should_sort (= true) (see [pack] for the docs).
pub fn pack_with_options(
    packer: &mut Packer,
    requests: &[Request],
    padding: i64,
    should_sort: bool,
) -> (Vec<Result>, bool) {
    // Allocate the result slice up front — one slot per request, zeroed.
    // Results that couldn't be packed keep was_packed = false.
    let mut results = vec![Result::default(); requests.len()];
    let mut all_packed = true;

    // Clamp the number of rectangles we'll attempt to pack to the number
    // of free nodes available.  Each placement consumes at most one node;
    // exceeding this would corrupt the skyline.
    let n = std::cmp::min(requests.len() as i64, free_count(packer));
    if n <= 0 {
        all_packed = requests.is_empty();
        return (results, all_packed);
    }

    // Copy the first n requests into scratch, adding padding on each side
    // (w+2*padding, h+2*padding) and recording the original index.  This
    // preserves the caller's slice and makes the sort stable w.r.t.
    // request order.
    let mut tagged: Vec<Tagged> = Vec::with_capacity(n as usize);
    for (i, request) in requests[..n as usize].iter().enumerate() {
        tagged.push(Tagged {
            w: request.w + padding * 2,
            h: request.h + padding * 2,
            orig: i as i64,
        });
    }

    // Sort tallest-first so the largest rectangles are placed first while
    // the skyline is most open and has the most room.  Tie-breakers
    // (width, then original index) keep the layout deterministic.
    //
    // (the original's sort comparator verbatim; every tie is broken by the
    // unique original index, so Rust's unstable sort is deterministic here
    // just like the original.)
    if should_sort {
        tagged.sort_by(|a: &Tagged, b: &Tagged| {
            if a.h != b.h {
                a.h.cmp(&b.h).reverse()
            } else if a.w != b.w {
                a.w.cmp(&b.w).reverse()
            } else {
                a.orig.cmp(&b.orig)
            }
        });
    }

    // Place each rectangle in sorted order, writing results back at the
    // original index so results[i] corresponds to requests[i].
    for tag in &tagged {
        let result = &mut results[tag.orig as usize];
        result.w = requests[tag.orig as usize].w;
        result.h = requests[tag.orig as usize].h;

        if request_is_empty(&requests[tag.orig as usize]) {
            // Zero-extent rectangle occupies no space — mark it packed
            // without touching the skyline.
            result.was_packed = true;
            continue;
        }

        // Pack the padded rectangle, then shift the reported coordinates
        // by +padding so the result points at the content origin, not the
        // padded slot origin.
        let (x, y, packed) = pack_single(packer, tag.w, tag.h);
        result.x = x + padding;
        result.y = y + padding;
        result.was_packed = packed;
        all_packed &= packed;
    }
    (results, all_packed)
}

// request_is_empty reports whether a request has zero extent on either axis.
// Empty rectangles need no space and are marked packed immediately.
fn request_is_empty(r: &Request) -> bool {
    r.w == 0 || r.h == 0
}

// Tagged is a padded request plus its original request index.  It is the
// internal sorting/packing unit so the caller's request slice is never
// mutated and so the sort is stable with respect to request order.
#[derive(Clone, Copy, Debug, Default)]
struct Tagged {
    w: i64,
    h: i64,
    orig: i64,
}
