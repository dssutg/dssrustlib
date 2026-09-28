// Package grid_buckets is a generic 2D cell grid — a flat `x + y*w`
// tilemap array where every cell holds a list of one-type objects — built
// for *contiguous range queries*: "give me the unique objects in this
// window of cells".
//
// The motivating workload is a renderer that only wants the entities
// inside a visible tile range, and a simulation that re-buckets every
// entity each frame as it moves. A grid answers the first in time
// proportional to the queried area, not to the number of objects.
//
// An object does not live in one cell but in every cell its rectangle
// covers, so a 2x2 object sits in four cells and a query over a 2x2 range
// would see it four times. **Returning each object once is the whole
// point of this package**, and the representation is chosen to make that a
// single integer compare per candidate rather than a hash set, a
// sort-and-unique pass, or a second pass over the results.
//
// # Representation
//
// The grid is one contiguous array of per-cell chain heads (one `$C` each)
// plus one shared pool of entries. There is deliberately no `[dynamic]T`
// per cell: a 24-byte header per cell plus a separate heap allocation per
// occupied cell would cost megabytes of overhead on a large, mostly-empty
// map, where a chain head costs 4.
//
// An object's cells get one pool entry each, appended contiguously and
// always removed together, so a run — the record describing one object —
// has a stable id. Uniqueness is then a `u32` stamp stored in the run
// itself: a candidate whose run was already stamped during this query is
// skipped. No set, no allocation, no ordering guarantee to satisfy.
//
// A run that would cover more than `max_span` cells (a 100x100 building)
// is not exploded into 10,000 entries. It gets a single entry and a place
// in a small overflow list, and every query rectangle-tests it instead.
// That bounds both the cost of a move and the cost of a query.
//
// # Lifecycle
//
// Memory is explicit, Odin-style. init captures the caller's allocator
// once and every cell array, pool entry, and run record is allocated with
// it; destroy frees all of it. clear empties the grid but keeps every
// allocation, so a per-frame re-bucket does not re-allocate. Handles are
// invalidated by clear.
//
// Freed pool slots are recycled through per-size-class free lists, so the
// pool only ever grows to its high-water mark and there are no
// whole-pool copies. Freed run records are recycled the same way. The
// grid therefore never shrinks on its own; a caller that wants the memory
// back calls destroy.
//
// # Queries
//
// for_each is the workhorse: it allocates nothing, takes no allocator, and
// can stop early. query and query_into are thin wrappers over it — query
// returns a fresh slice, query_into appends into a caller-owned dynamic
// array so a render loop can reuse one buffer every frame. All three push
// host state through a generic `user_data` callback, because Odin has no
// closures.
//
// # Semantics
//
//   - Cell rectangles are CLOSED: a rect covering x 2..4 includes cell 4.
//   - An object is indexed by the part of its rect that lies in the cell
//     field, and a query is searched over the part of the query rect that
//     lies in the field. An object is returned iff those two intersect, so
//     a rect or a query that hangs off an edge is matched on its in-grid
//     part and a query is pulled back to the edge.
//   - An object entirely outside the field is counted and still has a
//     handle, but no query reports it: nothing outside the field is
//     indexed. The field is a view of the world, not the world.
//   - Results are unique but unordered. Cells are walked in raster order,
//     but insertion into a cell is LIFO, so the sequence within a cell is
//     not part of the contract.
//   - A query must not mutate the grid from inside its visit callback.
//     Detach first, or collect and mutate after the query returns.
//   - Every procedure is a no-op with a safe default on a grid that was
//     never initialized, and a nil or stale handle changes nothing.
//
// Typical usage:
//
//	world: grid_buckets.Grid(i32, ^Entity)
//	grid_buckets.init(&world, 512, 512)
//	defer grid_buckets.destroy(&world)
//
//	world.handles[0] = grid_buckets.attach(&world, grid_buckets.Cell_Rect(i32){
//		min = {x = 10, y = 10}, max = {x = 11, y = 11},
//	}, &entities[0])
//
//	// every frame, as the entity moves
//	grid_buckets.move(&world, world.handles[0], current_cells)
//
//	// cull: unique entities in the visible window, reused buffer
//	grid_buckets.query_into(&world, visible_range, &scratch)
package grid_buckets

import "core:math/bits"
import "core:mem"

// Default_Max_Span is the largest number of cells an object may occupy
// before it is stored as a single overflow entry instead of one entry per
// cell. The default of 256 already covers a 16x16-tile building, which is
// far past what a normal entity needs. Raising it trades pool memory and
// per-move cost for a slightly wider query, lowering it pushes more
// objects onto the overflow list that every query has to rect-test.
Default_Max_Span :: 256

// Cell is one cell of the grid, in cell units. A grid of width w maps
// (x, y) to the flat index x + y*w.
Cell :: struct($C: typeid) {
	x, y: C,
}

// Cell_Rect is a closed rectangle of cells: min and max are both included,
// so a single cell is a rect whose min equals its max. A rect whose max is
// below its min on either axis is empty and covers nothing.
Cell_Rect :: struct($C: typeid) {
	min, max: Cell(C),
}

// Entry is one occupied (object, cell) pair. next chains to the next entry
// in the same cell, and run points at the run that owns this object. A run
// owns `span` entries at consecutive indices, which is what lets detach
// unlink exactly the right cells and what makes the uniqueness stamp a
// single compare.
Entry :: struct($C: typeid, $T: typeid) {
	next: C,
	run:  C,
	data: T,
}

// Run is the per-object record. It owns the object's cell rect, the block
// of pool entries its cells occupy (first .. first+reserved), and the
// u32 stamp the query dedup reads. next_free threads the free list of
// unused run slots. overflow marks an object stored as a single entry that
// is not linked into any cell: either it covers no in-grid cell at all, or
// it covers more than max_span of them.
Run :: struct($C: typeid) {
	rect:      Cell_Rect(C),
	first:     C,
	count:     C,
	next_free: C,
	mark:      u32,
	overflow:  bool,
	free:      bool,
}

// Grid is the spatial index over a width x height cell field. It is owned
// by the host: init, destroy, and clear manage it, and every other
// procedure takes a pointer to it.
//
// $C is the coordinate and index type (i32 is the sensible default, i16
// halves every per-cell and per-entry cost for a small grid). Its maximum
// value is the package's nil, so both a width*height cell field and the
// whole entry pool must stay below it. $T is the object type; it is stored
// by value, so a pointer is the usual choice.
Grid :: struct($C: typeid, $T: typeid) {
	width, height: C,
	cells:         [dynamic]C, // per-cell chain head, width*height entries
	entries:       [dynamic]Entry(C, T), // shared pool, one entry per (object, cell)
	runs:          [dynamic]Run(C), // one record per live object
	free_head:     C, // free list of unused run slots
	free_slots:    [dynamic]C, // per size class, head of its free block list
	overflow:      [dynamic]C, // run ids of objects stored as a single entry
	classes:       int, // number of size classes, sizes are 1 << k
	query_id:      u32, // bumped per query; wraps and is flushed
	object_count:  int, // live runs
	entry_count:   int, // live entries linked into cells, plus overflow entries
	max_span:      int, // cells an object may occupy before overflowing
	allocator:     mem.Allocator,
	initialized:   bool,
}

// ---------------------------------------------------------------------------
// Geometry helpers. Useful on their own, and the tests build their oracles
// out of them.
// ---------------------------------------------------------------------------

// cell_equal reports whether two cells are the same.
cell_equal :: proc(a, b: Cell($C)) -> bool {
	return a.x == b.x && a.y == b.y
}

// cell_lt reports whether a sorts strictly before b in raster order.
cell_lt :: proc(a, b: Cell($C)) -> bool {
	return a.y < b.y || (a.y == b.y && a.x < b.x)
}

// cell_rect_equal reports whether two rects cover exactly the same cells.
cell_rect_equal :: proc(a, b: Cell_Rect($C)) -> bool {
	return cell_equal(a.min, b.min) && cell_equal(a.max, b.max)
}

// cell_rect_is_empty reports whether r covers no cell, which includes the
// inverted case where max is below min on either axis.
cell_rect_is_empty :: proc(r: Cell_Rect($C)) -> bool {
	return r.max.x < r.min.x || r.max.y < r.min.y
}

// cell_rect_area returns how many cells r covers, or 0 when it is empty.
cell_rect_area :: proc(r: Cell_Rect($C)) -> int {
	if cell_rect_is_empty(r) {
		return 0
	}
	return (int(r.max.x) - int(r.min.x) + 1) * (int(r.max.y) - int(r.min.y) + 1)
}

// cell_rect_contains reports whether r covers cell c.
cell_rect_contains :: proc(r: Cell_Rect($C), c: Cell(C)) -> bool {
	return c.x >= r.min.x && c.x <= r.max.x && c.y >= r.min.y && c.y <= r.max.y
}

// cell_rect_intersects reports whether two closed rects share at least one
// cell. Touching edges count as overlapping, as in every other closed
// interval in this repository, and an empty rect shares nothing with
// anything -- including another empty rect.
cell_rect_intersects :: proc(a, b: Cell_Rect($C)) -> bool {
	if cell_rect_is_empty(a) || cell_rect_is_empty(b) {
		return false
	}
	return a.min.x <= b.max.x && b.min.x <= a.max.x && a.min.y <= b.max.y && b.min.y <= a.max.y
}

// ---------------------------------------------------------------------------
// Lifecycle.
// ---------------------------------------------------------------------------

// init prepares g as a width x height cell field. It re-initializes an
// already initialized grid, freeing the previous structure first.
//
// max_span is the cell count above which an object is stored as a single
// overflow entry rather than one entry per cell. The width*height cell
// field and the whole entry pool must both stay inside the coordinate
// type's positive range; for i32 that is 2^31 - 1, and for i16 it is
// 32 767 — a 200x200 grid will not fit in i16. Exceeding it is a
// programming error and asserts.
init :: proc(
	g: ^Grid($C, $T),
	width, height: C,
	max_span := Default_Max_Span,
	allocator := context.allocator,
) {
	assert(int(width) > 0, "grid_buckets: width must be positive")
	assert(int(height) > 0, "grid_buckets: height must be positive")
	cells := int(width) * int(height)
	assert(u64(cells) <= index_limit(C), "grid_buckets: width*height exceeds the index type")
	assert(max_span > 0, "grid_buckets: max_span must be positive")

	if g.initialized {
		destroy(g)
	}
	g^ = Grid(C, T){}
	g.width = width
	g.height = height
	g.max_span = max_span
	g.allocator = allocator
	g.classes = ceil_log2(max_span) + 1
	g.cells = make([dynamic]C, cells, allocator)
	for i in 0 ..< cells {
		g.cells[i] = nil_index(C)
	}
	g.free_slots = make([dynamic]C, g.classes, allocator)
	for k in 0 ..< g.classes {
		g.free_slots[k] = nil_index(C)
	}
	g.free_head = nil_index(C)
	g.initialized = true
}

// destroy frees every cell array, pool entry, and run record, and zeroes g.
// Safe on an already destroyed or never-initialized grid.
destroy :: proc(g: ^Grid($C, $T)) {
	if !g.initialized {
		return
	}
	delete(g.cells)
	delete(g.entries)
	delete(g.runs)
	delete(g.free_slots)
	delete(g.overflow)
	g^ = {}
}

// clear empties the grid but keeps every allocation, and returns the whole
// pool and the whole run table to the free lists. A world re-bucketed
// every frame therefore re-uses the same memory forever and never
// re-allocates. Handles are invalidated.
clear :: proc(g: ^Grid($C, $T)) {
	if !g.initialized {
		return
	}
	for i in 0 ..< len(g.cells) {
		g.cells[i] = nil_index(C)
	}

	// The whole pool becomes free again, handed back as the fewest possible
	// power-of-two blocks. A block never exceeds the largest size class, so
	// a pool grown past max_span is returned in max_span-sized chunks rather
	// than as one oversized block the free list cannot hold.
	for k in 0 ..< g.classes {
		g.free_slots[k] = nil_index(C)
	}
	max_block := 1 << u32(g.classes - 1)
	rem := len(g.entries)
	cursor := 0
	for rem > 0 {
		b := min(highest_pow2(rem), max_block)
		push_free_block(g, cursor, b)
		cursor += b
		rem -= b
	}

	// The whole run table becomes free again, threaded through itself. The
	// order the runs land in the free list does not matter.
	g.free_head = nil_index(C)
	for i in 0 ..< len(g.runs) {
		run_id := C(i)
		run := &g.runs[run_id]
		run.free = true
		run.mark = 0
		run.first = nil_index(C)
		run.count = 0
		run.next_free = g.free_head
		g.free_head = run_id
	}
	resize(&g.overflow, 0)

	g.query_id = 0
	g.object_count = 0
	g.entry_count = 0
}

// ---------------------------------------------------------------------------
// Attach / detach / move.
// ---------------------------------------------------------------------------

// attach puts data into every cell rect covers and returns a handle for
// it. The rect is recorded as given and only the cells it shares with the
// grid are linked, so an object may hang off an edge or sit entirely
// outside the field; an object covering no in-grid cell is still tracked
// and still counted, and is still reported to a query that overlaps it —
// including a query that is itself entirely off the grid.
//
// The returned handle is a run id in the index type; it is not valid
// before attach, after detach, or after clear. An uninitialized grid
// returns a nil handle and does nothing.
attach :: proc(g: ^Grid($C, $T), rect: Cell_Rect(C), data: T) -> C {
	if !g.initialized {
		return nil_index(C)
	}
	run_id := alloc_run(g)
	link_run(g, run_id, rect, data)
	return run_id
}

// detach removes the object behind h from every cell it occupies and frees
// its storage. It reports whether h named a live object; a nil, stale, or
// double-freed handle is a no-op returning false.
detach :: proc(g: ^Grid($C, $T), h: C) -> bool {
	if !g.initialized {
		return false
	}
	run_id := live_run(g, h)
	if run_id == nil_index(C) {
		return false
	}
	unlink_run(g, run_id)
	free_run(g, run_id)
	return true
}

// move re-buckets the object behind h to rect, keeping the handle valid.
// It reports whether h named a live object.
//
// A move whose rect covers exactly the same in-grid cells as the current one
// — the common case for an entity that stepped but did not cross a cell
// boundary — is detected and does nothing at all, so a host may call move
// for every object every frame without thinking about it. The comparison is
// made on the clamped rects, because those are what the cells hold; the
// unclamped rect is still updated, so an object hanging off the grid keeps
// the full rect the host gave it.
move :: proc(g: ^Grid($C, $T), h: C, rect: Cell_Rect(C)) -> bool {
	if !g.initialized {
		return false
	}
	run_id := live_run(g, h)
	if run_id == nil_index(C) {
		return false
	}
	clamped := clamp_rect(g, rect)
	if cell_rect_equal(clamp_rect(g, g.runs[run_id].rect), clamped) &&
	   cell_rect_equal(g.runs[run_id].rect, rect) {
		return true
	}
	// Re-listing into the same run keeps the handle valid across the move.
	mark := g.runs[run_id].mark
	data := g.entries[g.runs[run_id].first].data
	unlink_run(g, run_id)
	link_run(g, run_id, rect, data)
	// unlink_run resets the stamp to un-stamp the object; move carries the
	// old one over so a query in flight is not disturbed.
	g.runs[run_id].mark = mark
	return true
}

// handle_rect returns the cell rect an object currently occupies, exactly
// as it was last given to attach or move and not clamped: an object that
// hangs off the grid reports the part that hangs off. The in-grid part, the
// one that actually costs entries, is the intersection of this rect with
// the cell field. ok is false for a nil or stale handle.
handle_rect :: proc(g: ^Grid($C, $T), h: C) -> (rect: Cell_Rect(C), ok: bool) {
	if !g.initialized {
		return
	}
	run_id := live_run(g, h)
	if run_id == nil_index(C) {
		return
	}
	return g.runs[run_id].rect, true
}

// is_attached reports whether h names a live object.
is_attached :: proc(g: ^Grid($C, $T), h: C) -> bool {
	return !g.initialized ? false : live_run(g, h) != nil_index(C)
}

// count returns how many objects the grid holds (O(1)).
count :: proc(g: ^Grid($C, $T)) -> int {
	return g.object_count
}

// entry_count returns how many pool entries are in use. It is the sum of
// every live object's occupied cell count, except that an object on the
// overflow list counts as one no matter how many cells its rect spans.
entry_count :: proc(g: ^Grid($C, $T)) -> int {
	return g.entry_count
}

// cell_count returns the size of the cell field, width*height.
cell_count :: proc(g: ^Grid($C, $T)) -> int {
	return len(g.cells)
}

// in_bounds reports whether c addresses a cell of the grid.
in_bounds :: proc(g: ^Grid($C, $T), c: Cell(C)) -> bool {
	return c.x >= 0 && c.x < g.width && c.y >= 0 && c.y < g.height
}

// occupancy returns how many object entries are stored in cell c, that is
// how many objects cover that cell. It walks the cell's chain, so it is
// O(occupancy); mostly useful for tests and debug overlays.
occupancy :: proc(g: ^Grid($C, $T), c: Cell(C)) -> int {
	if !g.initialized || !in_bounds(g, c) {
		return 0
	}
	n := 0
	e := g.cells[cell_index(g, c)]
	for e != nil_index(C) {
		n += 1
		e = g.entries[e].next
	}
	return n
}

// ---------------------------------------------------------------------------
// Internals: geometry.
// ---------------------------------------------------------------------------

// nil_index is the package's nil: the largest value the index type can
// hold, which is one past anything the cell field or the pool can address.
// It is the all-ones pattern, so it works for signed and unsigned integer
// types alike; C must be an integer type.
nil_index :: proc($C: typeid) -> C {
	zero: C
	return ~zero
}

// index_limit is the largest cell or entry count whose indices all stay
// positive in C. A signed type has to keep its top bit clear, an unsigned
// one does not, and 0 - 1 distinguishes them without reflection: it wraps
// to a large value only for the unsigned case.
index_limit :: proc($C: typeid) -> u64 {
	all_ones := u64(nil_index(C))
	is_signed := C(0) - C(1) < C(0)
	return is_signed ? (all_ones >> 1) : all_ones
}

// cell_index maps a cell to its flat x + y*w slot.
cell_index :: proc(g: ^Grid($C, $T), c: Cell(C)) -> int {
	return int(c.x) + int(c.y) * int(g.width)
}

// clamp_rect intersects rect with the cell field. The result may be empty
// when the object lies entirely outside the grid.
clamp_rect :: proc(g: ^Grid($C, $T), rect: Cell_Rect(C)) -> Cell_Rect(C) {
	return Cell_Rect(C) {
		min = {x = max(rect.min.x, C(0)), y = max(rect.min.y, C(0))},
		max = {x = min(rect.max.x, g.width - C(1)), y = min(rect.max.y, g.height - C(1))},
	}
}

// ---------------------------------------------------------------------------
// Internals: size classes and the pool free list.
// ---------------------------------------------------------------------------

// ceil_log2 returns the smallest c with 1<<c >= n, so 1<<ceil_log2(n) is the
// smallest power of two that covers n. n must be positive.
//
// len_u64 is the bit width of n-1, and for n >= 1 that width *is* the
// exponent: 1 -> 0, 2 -> 1, 3 -> 2, 4 -> 2, 5 -> 3, 9 -> 4. The -1 is what
// keeps an exact power of two from rounding up. This is the same trick
// utils.round_to_power_of_two uses, and it turns a loop that ran once per
// bit -- alloc_slots calls it once per size class on every allocation -- into
// a bit-width computation.
ceil_log2 :: proc(n: int) -> int {
	return bits.len_u64(u64(n - 1))
}

// highest_pow2 returns the largest power of two that is <= n. n must be
// positive. log2 is the count-leading-zeros intrinsic, so this is one
// instruction and a shift rather than one iteration per bit; both loops it
// replaces ran once per split block, and the free-list split is exactly where
// a worst-case allocation spends its time.
highest_pow2 :: proc(n: int) -> int {
	return 1 << bits.log2(u64(n))
}

// run_slots is how many pool entries a run with this many occupied cells
// reserves. The reservation is rounded up to a power of two so the free
// list only ever holds power-of-two blocks; the rounding wastes at most
// half a block, and a run that needs no cell at all still reserves one.
run_slots :: proc(run: Run($C)) -> int {
	if run.overflow {
		return 1
	}
	return 1 << u32(ceil_log2(max(int(run.count), 1)))
}

// push_free_block hands a block of `size` pool slots, which must be a power
// of two, back to the free list of its class. The block's first slot holds
// the list link; the rest is left as garbage.
push_free_block :: proc(g: ^Grid($C, $T), start: int, size: int) {
	k := ceil_log2(size)
	s := C(start)
	g.entries[s].next = g.free_slots[k]
	g.free_slots[k] = s
}

// alloc_slots returns the index of a block of n pool slots, reusing a free
// block when one large enough exists and growing the pool when none does.
// It is O(classes) worst case and O(1) in steady state.
//
// A block taken from a larger class is split: the first 2^c slots (c the
// class of n) satisfy the request and whatever is left is handed back as
// the fewest power-of-two blocks that cover it, so a block in class k
// always holds exactly 2^k slots.
alloc_slots :: proc(g: ^Grid($C, $T), n: int) -> C {
	need := 1 << u32(ceil_log2(n))
	for k in ceil_log2(n) ..< g.classes {
		if g.free_slots[k] == nil_index(C) {
			continue
		}
		start := int(g.free_slots[k])
		g.free_slots[k] = g.entries[C(start)].next
		rem := (1 << u32(k)) - need
		cursor := start + need
		for rem > 0 {
			b := highest_pow2(rem)
			push_free_block(g, cursor, b)
			cursor += b
			rem -= b
		}
		return C(start)
	}

	// Nothing free is big enough; grow the pool.
	start := len(g.entries)
	resize(&g.entries, start + need)
	for i in 0 ..< need {
		e := C(start + i)
		g.entries[e].next = nil_index(C)
		g.entries[e].run = nil_index(C)
	}
	return C(start)
}

// free_slots_for returns a run's reserved block to the free list.
free_slots_for :: proc(g: ^Grid($C, $T), run: Run(C)) {
	push_free_block(g, int(run.first), run_slots(run))
}

// ---------------------------------------------------------------------------
// Internals: the run table and its free list.
// ---------------------------------------------------------------------------

// alloc_run returns a run slot, reusing a freed one when there is a free
// one and growing the table otherwise.
alloc_run :: proc(g: ^Grid($C, $T)) -> C {
	if g.free_head != nil_index(C) {
		id := g.free_head
		g.free_head = g.runs[id].next_free
		g.runs[id] = {}
		g.runs[id].free = false
		return id
	}
	id := C(len(g.runs))
	append(&g.runs, Run(C){first = nil_index(C), next_free = nil_index(C)})
	return id
}

// free_run returns a run slot to the free list. Its stamp is cleared so a
// later query cannot mistake it for a hit.
free_run :: proc(g: ^Grid($C, $T), run_id: C) {
	run := &g.runs[run_id]
	run.free = true
	run.mark = 0
	run.first = nil_index(C)
	run.count = 0
	run.next_free = g.free_head
	g.free_head = run_id
}

// live_run maps a handle to a live run id, or nil. A handle is a run slot
// id, so a recycled one is only trustworthy if the slot is in use.
live_run :: proc(g: ^Grid($C, $T), h: C) -> C {
	if h == nil_index(C) || h < 0 || int(h) >= len(g.runs) {
		return nil_index(C)
	}
	if g.runs[h].free {
		return nil_index(C)
	}
	return h
}

// ---------------------------------------------------------------------------
// Internals: linking and unlinking an object.
// ---------------------------------------------------------------------------

// link_run writes rect and data into an already-allocated run slot and
// connects it to the cells it covers.
//
// rect is the rect exactly as the host gave it and is what handle_rect
// hands back; the cells actually linked are its intersection with the cell
// field. A rect whose in-grid part covers more than max_span cells — or no
// cell at all — is linked as a single entry recorded on the overflow list
// instead, and the overflow rect test in for_each still uses the original
// rect, so an object that hangs off the grid is reported to a query that
// hangs off the grid the same way.
link_run :: proc(g: ^Grid($C, $T), run_id: C, rect: Cell_Rect(C), data: T) {
	covered := clamp_rect(g, rect)
	n_cells := cell_rect_area(covered)

	run := &g.runs[run_id]
	run.rect = rect
	run.count = C(n_cells)
	run.overflow = n_cells == 0 || n_cells > g.max_span
	reserved := run_slots(run^)
	run.first = alloc_slots(g, reserved)
	run.mark = 0

	entry := run.first
	g.object_count += 1

	// Every entry in the block carries the payload and the id of the run
	// that owns it, so the cell walk can read either straight out of the
	// entry with no second indirection. The trailing slots of a block that
	// is rounded up past the object's cell count are never linked into a
	// cell, but they are stamped anyway to keep the block self-consistent.
	for k in 0 ..< reserved {
		slot := C(int(entry) + k)
		g.entries[slot].run = run_id
		g.entries[slot].data = data
	}

	if run.overflow {
		append(&g.overflow, run_id)
		g.entry_count += 1
		return
	}

	// One entry per covered cell, in raster order, contiguous. Head
	// insertion: a cell costs exactly one `C` and an attach is a single
	// store.
	w := covered.max.x - covered.min.x + C(1)
	for cy in covered.min.y ..= covered.max.y {
		row := cell_index(g, Cell(C){x = 0, y = cy})
		for cx in covered.min.x ..= covered.max.x {
			e := C(int(entry) + int(cy - covered.min.y) * int(w) + int(cx - covered.min.x))
			slot := row + int(cx)
			g.entries[e].next = g.cells[slot]
			g.cells[slot] = e
		}
	}
	g.entry_count += n_cells
}

// unlink_run removes a run from its cells (or the overflow list) and frees
// its pool block. The run slot itself is left alone, so link_run can take
// it straight back and a handle survives a move.
unlink_run :: proc(g: ^Grid($C, $T), run_id: C) {
	run := &g.runs[run_id]
	if run.overflow {
		for id, i in g.overflow {
			if id == run_id {
				ordered_remove(&g.overflow, i)
				break
			}
		}
		g.entry_count -= 1
	} else {
		// The entries are consecutive and in raster order, so the cell of
		// entry k is derivable and no per-entry cell has to be stored. The
		// rect to walk is the run's, re-clamped exactly as link_run clamped
		// it, so the two always agree.
		covered := clamp_rect(g, run.rect)
		w := covered.max.x - covered.min.x + C(1)
		k := 0
		for cy in covered.min.y ..= covered.max.y {
			row := cell_index(g, Cell(C){x = 0, y = cy})
			for cx in covered.min.x ..= covered.max.x {
				unlink_entry(g, C(row + int(cx)), C(int(run.first) + k))
				k += 1
			}
		}
		g.entry_count -= int(run.count)
	}
	free_slots_for(g, run^)
	g.object_count -= 1
	run.first = nil_index(C)
	run.count = 0
	run.rect = {}
	run.overflow = false
	run.mark = 0
}

// unlink_entry removes a known entry from one cell's chain.
unlink_entry :: proc(g: ^Grid($C, $T), slot, e: C) {
	prev := nil_index(C)
	cur := g.cells[slot]
	for cur != nil_index(C) {
		if cur == e {
			if prev == nil_index(C) {
				g.cells[slot] = g.entries[cur].next
			} else {
				g.entries[prev].next = g.entries[cur].next
			}
			g.entries[cur].next = nil_index(C)
			return
		}
		prev = cur
		cur = g.entries[cur].next
	}
}

// ---------------------------------------------------------------------------
// Internals: the query stamp.
// ---------------------------------------------------------------------------

// begin_query advances the dedup stamp and returns it. Every run whose mark
// equals the returned value has already been yielded by this query.
//
// The stamp is a wrapping u32. On wrap every mark is flushed first, so a
// grid queried more than 2^32 times cannot report an object twice; the
// flush costs O(runs) once per four billion queries.
begin_query :: proc(g: ^Grid($C, $T)) -> u32 {
	g.query_id += 1
	if g.query_id == 0 {
		for &run in g.runs {
			run.mark = 0
		}
		g.query_id = 1
	}
	return g.query_id
}
