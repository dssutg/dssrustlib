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
// The grid is one contiguous array of per-cell chain heads
// plus one shared pool of entries. There is deliberately no per-cell
// heap-allocated list: a 24-byte header per cell plus a separate heap allocation per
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
// Memory ownership is explicit: init prepares the grid and destroy frees
// every cell array, pool entry, and run record (through Rust's global
// allocator via drop). clear empties the grid but keeps every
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
// for_each is the workhorse: it allocates nothing, and
// can stop early. query and query_into are thin wrappers over it — query
// returns a fresh vector, query_into appends into a caller-owned buffer
// so a render loop can reuse one buffer every frame. All three push
// host state through an explicit callback parameter, mirroring the
// original implementation's visitor convention.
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
//   - Every function is a no-op with a safe default on a grid that was
//     never initialized, and a nil or stale handle changes nothing.
//
// Typical usage:
//
//	let mut grid: Grid<i32, *const Entity> = Grid::default();
//	let mut handles: Vec<i32> = Vec::new();
//	init(&mut grid, 512, 512); // the grid is released when it goes out of scope
//
//	handles[0] = attach(&mut grid, Cell_Rect {
//		min: Cell { x: 10, y: 10 }, max: Cell { x: 11, y: 11 },
//	}, &entities[0]);
//
//	// every frame, as the entity moves
//	r#move(&mut grid, handles[0], current_cells);
//
//	// cull: unique entities in the visible window, reused buffer
//	query_into(&mut grid, visible_range, &mut scratch)
//
// (Rust port of the original implementation. The original's explicit
// allocator plumbing — allocator parameters and an allocator field — is
// omitted: Rust's global allocator owns everything the grid allocates. The
// original's native integer type maps to i64 here; its growable arrays
// become owned `Vec`s, so the manual frees happen in the `Drop` of the
// overwritten Grid instead — the original's zero-assignment pattern maps
// onto `*g = Grid::default()`, which keeps `initialized` exactly as the
// original zero-fills it.)
//
// (The original's user_data convention is kept: the visit callback receives the
// user_data as a `&mut U` first argument, so closures cannot capture it and
// all state still flows through the explicit parameter. The original's visit
// passes the payload by value; this port passes it as a `&T` borrow so the
// scan stays allocation-free with no Clone bound on T — see query.rs.)
//
// `move` is a Rust keyword, so that function is spelled with the raw
// identifier `r#move`. The same `r#` treatment is not needed anywhere else.

// Default_Max_Span is the largest number of cells an object may occupy
// before it is stored as a single overflow entry instead of one entry per
// cell. The default of 256 already covers a 16x16-tile building, which is
// far past what a normal entity needs. Raising it trades pool memory and
// per-move cost for a slightly wider query, lowering it pushes more
// objects onto the overflow list that every query has to rect-test.
#[allow(non_upper_case_globals)]
pub const Default_Max_Span: i64 = 256;

// Coord is the coordinate and index type of a Grid, generic over any
// integer type. The generic functions of the original implementation work
// structurally over any integer type; Rust needs the operations those
// functions actually perform
// spelled out here — ordering, +/- (the original traps on signed overflow
// the way a checked Rust build panics, and wraps unsigned ones, so native
// ops match), and the three casts the bodies use: the widening cast to i64,
// the widening cast to u64 (which for a negative signed C sign-extends into
// 64 all-ones bits, exactly like the original's cast) and the truncating
// cast back to C.
//
// index_limit detects signedness at run time in the original implementation
// with a subtract-and-compare probe — a subtraction that does not even
// compile for an
// unsigned coordinate type — so this trait's IS_SIGNED resolves that probe
// per type. The port therefore admits unsigned C as a harmless superset of
// what the original allows.
pub trait Coord:
    Copy
    + Default
    + Eq
    + Ord
    + std::ops::Not<Output = Self>
    + std::ops::Add<Output = Self>
    + std::ops::Sub<Output = Self>
{
    // IS_SIGNED is what the original's runtime probe subtraction computes
    // without reflection.
    const IS_SIGNED: bool;
    // to_i64 is the original's widening cast to the native integer:
    // sign-extended for a signed
    // type, zero-extended for an unsigned one.
    fn to_i64(self) -> i64;
    // to_u64 is the original's widening cast to 64 bits: the C-width bit
    // pattern widened into
    // 64 bits, sign-extended for a signed type.
    fn to_u64(self) -> u64;
    // from_i64 is the original's truncating cast back to C.
    fn from_i64(v: i64) -> Self;
}

macro_rules! impl_coord {
    ($($t:ty => $signed:expr),* $(,)?) => {
        $(
            impl Coord for $t {
                const IS_SIGNED: bool = $signed;
                fn to_i64(self) -> i64 { self as i64 }
                fn to_u64(self) -> u64 { self as u64 }
                fn from_i64(v: i64) -> Self { v as $t }
            }
        )*
    };
}

impl_coord!(
    i8 => true,
    i16 => true,
    i32 => true,
    i64 => true,
    i128 => true,
    u8 => false,
    u16 => false,
    u32 => false,
    u64 => false,
    u128 => false,
);

// Cell is one cell of the grid, in cell units. A grid of width w maps
// (x, y) to the flat index x + y*w.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cell<C> {
    pub x: C,
    pub y: C,
}

// Cell_Rect is a closed rectangle of cells: min and max are both included,
// so a single cell is a rect whose min equals its max. A rect whose max is
// below its min on either axis is empty and covers nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cell_Rect<C> {
    pub min: Cell<C>,
    pub max: Cell<C>,
}

// Entry is one occupied (object, cell) pair. next chains to the next entry
// in the same cell, and run points at the run that owns this object. A run
// owns `span` entries at consecutive indices, which is what lets detach
// unlink exactly the right cells and what makes the uniqueness stamp a
// single compare.
#[derive(Clone, Copy, Debug)]
pub struct Entry<C, T> {
    pub next: C,
    pub run: C,
    pub data: T,
}

// Run is the per-object record. It owns the object's cell rect, the block
// of pool entries its cells occupy (first .. first+reserved), and the
// u32 stamp the query dedup reads. next_free threads the free list of
// unused run slots. overflow marks an object stored as a single entry that
// is not linked into any cell: either it covers no in-grid cell at all, or
// it covers more than max_span of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Run<C> {
    pub rect: Cell_Rect<C>,
    pub first: C,
    pub count: C,
    pub next_free: C,
    pub mark: u32,
    pub overflow: bool,
    pub free: bool,
}

// Grid is the spatial index over a width x height cell field. It is owned
// by the host: init, destroy, and clear manage it, and every other
// function takes a pointer to it.
//
// C is the coordinate and index type (i32 is the sensible default, i16
// halves every per-cell and per-entry cost for a small grid). Its maximum
// value is the package's nil, so both a width*height cell field and the
// whole entry pool must stay below it. T is the object type; it is stored
// by value, so a pointer is the usual choice.
//
// (Rust port: the original's allocator field maps onto Rust's
// global allocator and is omitted.)
#[derive(Clone)]
pub struct Grid<C, T> {
    pub width: C,
    pub height: C,
    pub cells: Vec<C>,             // per-cell chain head, width*height entries
    pub entries: Vec<Entry<C, T>>, // shared pool, one entry per (object, cell)
    pub runs: Vec<Run<C>>,         // one record per live object
    pub free_head: C,              // free list of unused run slots
    pub free_slots: Vec<C>,        // per size class, head of its free block list
    pub overflow: Vec<C>,          // run ids of objects stored as a single entry
    pub classes: i64,              // number of size classes, sizes are 1 << k
    pub query_id: u32,             // bumped per query; wraps and is flushed
    pub object_count: i64,         // live runs
    pub entry_count: i64,          // live entries linked into cells, plus overflow entries
    pub max_span: i64,             // cells an object may occupy before overflowing
    pub initialized: bool,
}

impl<C: Coord, T> std::default::Default for Grid<C, T> {
    // The original's zero-assignment pattern: every field zero, every array empty.
    // free_head is C(0) here, not the package nil — an uninitialized grid
    // is recognized by its flag, and init sets nil explicitly.
    fn default() -> Self {
        Grid {
            width: C::default(),
            height: C::default(),
            cells: Vec::new(),
            entries: Vec::new(),
            runs: Vec::new(),
            free_head: C::default(),
            free_slots: Vec::new(),
            overflow: Vec::new(),
            classes: 0,
            query_id: 0,
            object_count: 0,
            entry_count: 0,
            max_span: 0,
            initialized: false,
        }
    }
}

// ---------------------------------------------------------------------------
// Geometry helpers. Useful on their own, and the tests build their oracles
// out of them.
// ---------------------------------------------------------------------------

// cell_equal reports whether two cells are the same.
pub fn cell_equal<C: Coord>(a: Cell<C>, b: Cell<C>) -> bool {
    a.x == b.x && a.y == b.y
}

// cell_lt reports whether a sorts strictly before b in raster order.
pub fn cell_lt<C: Coord>(a: Cell<C>, b: Cell<C>) -> bool {
    a.y < b.y || (a.y == b.y && a.x < b.x)
}

// cell_rect_equal reports whether two rects cover exactly the same cells.
pub fn cell_rect_equal<C: Coord>(a: Cell_Rect<C>, b: Cell_Rect<C>) -> bool {
    cell_equal(a.min, b.min) && cell_equal(a.max, b.max)
}

// cell_rect_is_empty reports whether r covers no cell, which includes the
// inverted case where max is below min on either axis.
pub fn cell_rect_is_empty<C: Coord>(r: Cell_Rect<C>) -> bool {
    r.max.x < r.min.x || r.max.y < r.min.y
}

// cell_rect_area returns how many cells r covers, or 0 when it is empty.
pub fn cell_rect_area<C: Coord>(r: Cell_Rect<C>) -> i64 {
    if cell_rect_is_empty(r) {
        return 0;
    }
    (r.max.x.to_i64() - r.min.x.to_i64() + 1) * (r.max.y.to_i64() - r.min.y.to_i64() + 1)
}

// cell_rect_contains reports whether r covers cell c.
pub fn cell_rect_contains<C: Coord>(r: Cell_Rect<C>, c: Cell<C>) -> bool {
    c.x >= r.min.x && c.x <= r.max.x && c.y >= r.min.y && c.y <= r.max.y
}

// cell_rect_intersects reports whether two closed rects share at least one
// cell. Touching edges count as overlapping, as in every other closed
// interval in this repository, and an empty rect shares nothing with
// anything -- including another empty rect.
pub fn cell_rect_intersects<C: Coord>(a: Cell_Rect<C>, b: Cell_Rect<C>) -> bool {
    if cell_rect_is_empty(a) || cell_rect_is_empty(b) {
        return false;
    }
    a.min.x <= b.max.x && b.min.x <= a.max.x && a.min.y <= b.max.y && b.min.y <= a.max.y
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
pub fn init<C: Coord, T>(g: &mut Grid<C, T>, width: C, height: C) {
    // (Rust port: the original's default argument for max_span —
    // the spelled-out form is init_with, which carries the asserts.)
    init_with(g, width, height, Default_Max_Span)
}

// init_with is init with the max_span default argument spelled out.
pub fn init_with<C: Coord, T>(g: &mut Grid<C, T>, width: C, height: C, max_span: i64) {
    assert!(width.to_i64() > 0, "grid_buckets: width must be positive");
    assert!(height.to_i64() > 0, "grid_buckets: height must be positive");
    let cells = width.to_i64() * height.to_i64();
    assert!(
        cells as u64 <= index_limit::<C>(),
        "grid_buckets: width*height exceeds the index type"
    );
    assert!(max_span > 0, "grid_buckets: max_span must be positive");

    if g.initialized {
        destroy(g);
    }
    *g = Grid::default();
    g.width = width;
    g.height = height;
    g.max_span = max_span;
    g.classes = ceil_log2(max_span) + 1;
    g.cells = vec![nil_index::<C>(); cells as usize];
    for i in 0..cells {
        g.cells[i as usize] = nil_index::<C>();
    }
    g.free_slots = vec![nil_index::<C>(); g.classes as usize];
    for k in 0..g.classes {
        g.free_slots[k as usize] = nil_index::<C>();
    }
    g.free_head = nil_index::<C>();
    g.initialized = true;
}

// destroy frees every cell array, pool entry, and run record, and zeroes g.
// Safe on an already destroyed or never-initialized grid.
pub fn destroy<C: Coord, T>(g: &mut Grid<C, T>) {
    if !g.initialized {
        return;
    }
    // The original explicitly deleted the cell array, entry pool, run table,
    // per-class free lists and overflow list; the Vecs drop with the struct
    // here, and the whole thing is overwritten with the zero value at once.
    *g = Grid::default();
}

// clear empties the grid but keeps every allocation, and returns the whole
// pool and the whole run table to the free lists. A world re-bucketed
// every frame therefore re-uses the same memory forever and never
// re-allocates. Handles are invalidated.
pub fn clear<C: Coord, T>(g: &mut Grid<C, T>) {
    if !g.initialized {
        return;
    }
    for i in 0..g.cells.len() {
        g.cells[i] = nil_index::<C>();
    }

    // The whole pool becomes free again, handed back as the fewest possible
    // power-of-two blocks. A block never exceeds the largest size class, so
    // a pool grown past max_span is returned in max_span-sized chunks rather
    // than as one oversized block the free list cannot hold.
    for k in 0..g.classes {
        g.free_slots[k as usize] = nil_index::<C>();
    }
    let max_block = 1 << (g.classes - 1) as u32;
    let mut rem = g.entries.len() as i64;
    let mut cursor: i64 = 0;
    while rem > 0 {
        let b = i64::min(highest_pow2(rem), max_block);
        push_free_block(g, cursor, b);
        cursor += b;
        rem -= b;
    }

    // The whole run table becomes free again, threaded through itself. The
    // order the runs land in the free list does not matter.
    g.free_head = nil_index::<C>();
    for i in 0..g.runs.len() {
        let run_id = C::from_i64(i as i64);
        let next_free = g.free_head;
        let run = &mut g.runs[i];
        run.free = true;
        run.mark = 0;
        run.first = nil_index::<C>();
        run.count = C::default();
        run.next_free = next_free;
        g.free_head = run_id;
    }
    g.overflow.clear(); // the original resized to 0: same effect, capacity kept

    g.query_id = 0;
    g.object_count = 0;
    g.entry_count = 0;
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
pub fn attach<C: Coord, T: Clone>(g: &mut Grid<C, T>, rect: Cell_Rect<C>, data: T) -> C {
    if !g.initialized {
        return nil_index::<C>();
    }
    let run_id = alloc_run(g);
    link_run(g, run_id, rect, data);
    run_id
}

// detach removes the object behind h from every cell it occupies and frees
// its storage. It reports whether h named a live object; a nil, stale, or
// double-freed handle is a no-op returning false.
pub fn detach<C: Coord, T>(g: &mut Grid<C, T>, h: C) -> bool {
    if !g.initialized {
        return false;
    }
    let run_id = live_run(g, h);
    if run_id == nil_index::<C>() {
        return false;
    }
    unlink_run(g, run_id);
    free_run(g, run_id);
    true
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
pub fn r#move<C: Coord, T: Clone>(g: &mut Grid<C, T>, h: C, rect: Cell_Rect<C>) -> bool {
    if !g.initialized {
        return false;
    }
    let run_id = live_run(g, h);
    if run_id == nil_index::<C>() {
        return false;
    }
    let clamped = clamp_rect(g, rect);
    let stored = g.runs[run_id.to_i64() as usize].rect;
    if cell_rect_equal(clamp_rect(g, stored), clamped) && cell_rect_equal(stored, rect) {
        return true;
    }
    // Re-listing into the same run keeps the handle valid across the move.
    let mark = g.runs[run_id.to_i64() as usize].mark;
    let data = g.entries[g.runs[run_id.to_i64() as usize].first.to_i64() as usize]
        .data
        .clone();
    unlink_run(g, run_id);
    link_run(g, run_id, rect, data);
    // unlink_run resets the stamp to un-stamp the object; move carries the
    // old one over so a query in flight is not disturbed.
    g.runs[run_id.to_i64() as usize].mark = mark;
    true
}

// handle_rect returns the cell rect an object currently occupies, exactly
// as it was last given to attach or move and not clamped: an object that
// hangs off the grid reports the part that hangs off. The in-grid part, the
// one that actually costs entries, is the intersection of this rect with
// the cell field. ok is false for a nil or stale handle.
pub fn handle_rect<C: Coord, T>(g: &Grid<C, T>, h: C) -> (Cell_Rect<C>, bool) {
    if !g.initialized {
        return (Cell_Rect::default(), false);
    }
    let run_id = live_run(g, h);
    if run_id == nil_index::<C>() {
        return (Cell_Rect::default(), false);
    }
    (g.runs[run_id.to_i64() as usize].rect, true)
}

// is_attached reports whether h names a live object.
pub fn is_attached<C: Coord, T>(g: &Grid<C, T>, h: C) -> bool {
    if !g.initialized {
        return false;
    }
    live_run(g, h) != nil_index::<C>()
}

// count returns how many objects the grid holds (O(1)).
pub fn count<C, T>(g: &Grid<C, T>) -> i64 {
    g.object_count
}

// entry_count returns how many pool entries are in use. It is the sum of
// every live object's occupied cell count, except that an object on the
// overflow list counts as one no matter how many cells its rect spans.
pub fn entry_count<C, T>(g: &Grid<C, T>) -> i64 {
    g.entry_count
}

// cell_count returns the size of the cell field, width*height.
pub fn cell_count<C, T>(g: &Grid<C, T>) -> i64 {
    g.cells.len() as i64
}

// in_bounds reports whether c addresses a cell of the grid.
pub fn in_bounds<C: Coord, T>(g: &Grid<C, T>, c: Cell<C>) -> bool {
    c.x >= C::default() && c.x < g.width && c.y >= C::default() && c.y < g.height
}

// occupancy returns how many object entries are stored in cell c, that is
// how many objects cover that cell. It walks the cell's chain, so it is
// O(occupancy); mostly useful for tests and debug overlays.
pub fn occupancy<C: Coord, T>(g: &Grid<C, T>, c: Cell<C>) -> i64 {
    if !g.initialized || !in_bounds(g, c) {
        return 0;
    }
    let mut n: i64 = 0;
    let mut e = g.cells[cell_index(g, c) as usize];
    while e != nil_index::<C>() {
        n += 1;
        e = g.entries[e.to_i64() as usize].next;
    }
    n
}

// ---------------------------------------------------------------------------
// Internals: geometry.
// ---------------------------------------------------------------------------

// nil_index is the package's nil: the largest value the index type can
// hold, which is one past anything the cell field or the pool can address.
// It is the all-ones pattern, so it works for signed and unsigned integer
// types alike; C must be an integer type.
pub fn nil_index<C: Coord>() -> C {
    let zero: C = C::default();
    !zero
}

// index_limit is the largest cell or entry count whose indices all stay
// positive in C. A signed type has to keep its top bit clear, an unsigned
// one does not, and 0 - 1 distinguishes them without reflection: it wraps
// to a large value only for the unsigned case.
//
// (Rust port: the original's runtime subtract-and-compare probe is
// resolved per type as Coord::IS_SIGNED, because that subtraction does not
// compile at all for an unsigned coordinate type. The
// signed-vs-unsigned limit selection is kept.)
pub fn index_limit<C: Coord>() -> u64 {
    let all_ones = nil_index::<C>().to_u64();
    let is_signed = C::IS_SIGNED;
    if is_signed {
        all_ones >> 1
    } else {
        all_ones
    }
}

// cell_index maps a cell to its flat x + y*w slot.
pub fn cell_index<C: Coord, T>(g: &Grid<C, T>, c: Cell<C>) -> i64 {
    c.x.to_i64() + c.y.to_i64() * g.width.to_i64()
}

// clamp_rect intersects rect with the cell field. The result may be empty
// when the object lies entirely outside the grid.
pub fn clamp_rect<C: Coord, T>(g: &Grid<C, T>, rect: Cell_Rect<C>) -> Cell_Rect<C> {
    Cell_Rect {
        min: Cell {
            x: C::max(rect.min.x, C::default()),
            y: C::max(rect.min.y, C::default()),
        },
        max: Cell {
            x: C::min(rect.max.x, g.width - C::from_i64(1)),
            y: C::min(rect.max.y, g.height - C::from_i64(1)),
        },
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
pub fn ceil_log2(n: i64) -> i64 {
    let v = (n - 1) as u64;
    (64 - v.leading_zeros()) as i64
}

// highest_pow2 returns the largest power of two that is <= n. n must be
// positive. log2 is the count-leading-zeros intrinsic, so this is one
// instruction and a shift rather than one iteration per bit; both loops it
// replaces ran once per split block, and the free-list split is exactly where
// a worst-case allocation spends its time.
pub fn highest_pow2(n: i64) -> i64 {
    let floor_log2 = 63 - (n as u64).leading_zeros();
    1 << floor_log2
}

// run_slots is how many pool entries a run with this many occupied cells
// reserves. The reservation is rounded up to a power of two so the free
// list only ever holds power-of-two blocks; the rounding wastes at most
// half a block, and a run that needs no cell at all still reserves one.
pub fn run_slots<C: Coord>(run: Run<C>) -> i64 {
    if run.overflow {
        return 1;
    }
    1 << ceil_log2(i64::max(run.count.to_i64(), 1)) as u32
}

// push_free_block hands a block of `size` pool slots, which must be a power
// of two, back to the free list of its class. The block's first slot holds
// the list link; the rest is left as garbage.
pub fn push_free_block<C: Coord, T>(g: &mut Grid<C, T>, start: i64, size: i64) {
    let k = ceil_log2(size);
    let s = C::from_i64(start);
    let head = g.free_slots[k as usize];
    g.entries[s.to_i64() as usize].next = head;
    g.free_slots[k as usize] = s;
}

// alloc_slots returns the index of a block of n pool slots, reusing a free
// block when one large enough exists and growing the pool when none does.
// It is O(classes) worst case and O(1) in steady state.
//
// A block taken from a larger class is split: the first 2^c slots (c the
// class of n) satisfy the request and whatever is left is handed back as
// the fewest power-of-two blocks that cover it, so a block in class k
// always holds exactly 2^k slots.
//
// (Rust port note: the original's growable-array resize zero-fills the
// grown block, including
// `data`; a Vec cannot hold an Entry without a T value in hand, so growth
// here pushes the block with `data` stamped straight in — exactly what
// link_run's stamp loop writes into every slot of the block anyway, so no
// slot is ever read with anything else in it. That is the one signature
// change against the original.)
pub fn alloc_slots<C: Coord, T: Clone>(g: &mut Grid<C, T>, n: i64, data: T) -> C {
    let need = 1 << ceil_log2(n) as u32;
    for k in ceil_log2(n)..g.classes {
        if g.free_slots[k as usize] == nil_index::<C>() {
            continue;
        }
        let start = g.free_slots[k as usize].to_i64() as usize;
        let block_head = g.entries[start].next;
        g.free_slots[k as usize] = block_head;
        let mut rem = (1 << k as u32) - need;
        let mut cursor = start as i64 + need;
        while rem > 0 {
            let b = highest_pow2(rem);
            push_free_block(g, cursor, b);
            cursor += b;
            rem -= b;
        }
        return C::from_i64(start as i64);
    }

    // Nothing free is big enough; grow the pool.
    let start = g.entries.len();
    for _i in 0..need {
        g.entries.push(Entry {
            next: nil_index::<C>(),
            run: nil_index::<C>(),
            data: data.clone(),
        });
    }
    C::from_i64(start as i64)
}

// free_slots_for returns a run's reserved block to the free list.
pub fn free_slots_for<C: Coord, T>(g: &mut Grid<C, T>, run: Run<C>) {
    push_free_block(g, run.first.to_i64(), run_slots(run));
}

// ---------------------------------------------------------------------------
// Internals: the run table and its free list.
// ---------------------------------------------------------------------------

// alloc_run returns a run slot, reusing a freed one when there is a free
// one and growing the table otherwise.
pub fn alloc_run<C: Coord, T>(g: &mut Grid<C, T>) -> C {
    if g.free_head != nil_index::<C>() {
        let id = g.free_head;
        g.free_head = g.runs[id.to_i64() as usize].next_free;
        g.runs[id.to_i64() as usize] = Run::default();
        g.runs[id.to_i64() as usize].free = false;
        return id;
    }
    let id = C::from_i64(g.runs.len() as i64);
    g.runs.push(Run {
        rect: Cell_Rect::default(),
        first: nil_index::<C>(),
        count: C::default(),
        next_free: nil_index::<C>(),
        mark: 0,
        overflow: false,
        free: false,
    });
    id
}

// free_run returns a run slot to the free list. Its stamp is cleared so a
// later query cannot mistake it for a hit.
pub fn free_run<C: Coord, T>(g: &mut Grid<C, T>, run_id: C) {
    let head = g.free_head;
    let run = &mut g.runs[run_id.to_i64() as usize];
    run.free = true;
    run.mark = 0;
    run.first = nil_index::<C>();
    run.count = C::default();
    run.next_free = head;
    g.free_head = run_id;
}

// live_run maps a handle to a live run id, or nil. A handle is a run slot
// id, so a recycled one is only trustworthy if the slot is in use.
pub fn live_run<C: Coord, T>(g: &Grid<C, T>, h: C) -> C {
    if h == nil_index::<C>() || h < C::default() || h.to_i64() as usize >= g.runs.len() {
        return nil_index::<C>();
    }
    if g.runs[h.to_i64() as usize].free {
        return nil_index::<C>();
    }
    h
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
pub fn link_run<C: Coord, T: Clone>(g: &mut Grid<C, T>, run_id: C, rect: Cell_Rect<C>, data: T) {
    let covered = clamp_rect(g, rect);
    let n_cells = cell_rect_area(covered);

    let max_span = g.max_span;
    let run_is_overflow = n_cells == 0 || n_cells > max_span;
    {
        let run = &mut g.runs[run_id.to_i64() as usize];
        run.rect = rect;
        run.count = C::from_i64(n_cells);
        run.overflow = run_is_overflow;
    }
    let reserved = run_slots(g.runs[run_id.to_i64() as usize]);
    let first = alloc_slots(g, reserved, data.clone());
    {
        let run = &mut g.runs[run_id.to_i64() as usize];
        run.first = first;
        run.mark = 0;
    }

    let entry = first;
    g.object_count += 1;

    // Every entry in the block carries the payload and the id of the run
    // that owns it, so the cell walk can read either straight out of the
    // entry with no second indirection. The trailing slots of a block that
    // is rounded up past the object's cell count are never linked into a
    // cell, but they are stamped anyway to keep the block self-consistent.
    let entry_i = entry.to_i64() as usize;
    for k in 0..reserved {
        let slot = entry_i + k as usize;
        g.entries[slot].run = run_id;
        g.entries[slot].data = data.clone();
    }

    if run_is_overflow {
        g.overflow.push(run_id);
        g.entry_count += 1;
        return;
    }

    // One entry per covered cell, in raster order, contiguous. Head
    // insertion: a cell costs exactly one `C` and an attach is a single
    // store.
    let w = covered.max.x - covered.min.x + C::from_i64(1);
    let min_x = covered.min.x.to_i64();
    let max_x = covered.max.x.to_i64();
    let min_y = covered.min.y.to_i64();
    let max_y = covered.max.y.to_i64();
    let w_i = w.to_i64();
    let mut cy = min_y;
    while cy <= max_y {
        let row = cell_index(
            g,
            Cell {
                x: C::default(),
                y: C::from_i64(cy),
            },
        );
        let mut cx = min_x;
        while cx <= max_x {
            let e = C::from_i64(entry_i as i64 + (cy - min_y) * w_i + (cx - min_x));
            let slot = row + cx;
            g.entries[e.to_i64() as usize].next = g.cells[slot as usize];
            g.cells[slot as usize] = e;
            cx += 1;
        }
        cy += 1;
    }
    g.entry_count += n_cells;
}

// unlink_run removes a run from its cells (or the overflow list) and frees
// its pool block. The run slot itself is left alone, so link_run can take
// it straight back and a handle survives a move.
pub fn unlink_run<C: Coord, T>(g: &mut Grid<C, T>, run_id: C) {
    let run_overflow = g.runs[run_id.to_i64() as usize].overflow;
    if run_overflow {
        for i in 0..g.overflow.len() {
            if g.overflow[i] == run_id {
                g.overflow.remove(i); // the original's ordered-remove: same effect
                break;
            }
        }
        g.entry_count -= 1;
    } else {
        // The entries are consecutive and in raster order, so the cell of
        // entry k is derivable and no per-entry cell has to be stored. The
        // rect to walk is the run's, re-clamped exactly as link_run clamped
        // it, so the two always agree.
        let run_rect = g.runs[run_id.to_i64() as usize].rect;
        let covered = clamp_rect(g, run_rect);
        let w = covered.max.x - covered.min.x + C::from_i64(1); // dead in the source; the block is identified by k, not w
        let _ = w;
        let first = g.runs[run_id.to_i64() as usize].first;
        let min_x = covered.min.x.to_i64();
        let max_x = covered.max.x.to_i64();
        let min_y = covered.min.y.to_i64();
        let max_y = covered.max.y.to_i64();
        let first_i = first.to_i64();
        let mut k: i64 = 0;
        let mut cy = min_y;
        while cy <= max_y {
            let row = cell_index(
                g,
                Cell {
                    x: C::default(),
                    y: C::from_i64(cy),
                },
            );
            let mut cx = min_x;
            while cx <= max_x {
                unlink_entry(g, C::from_i64(row + cx), C::from_i64(first_i + k));
                k += 1;
                cx += 1;
            }
            cy += 1;
        }
        g.entry_count -= g.runs[run_id.to_i64() as usize].count.to_i64();
    }
    let run_data = g.runs[run_id.to_i64() as usize];
    free_slots_for(g, run_data);
    g.object_count -= 1;
    {
        let run = &mut g.runs[run_id.to_i64() as usize];
        run.first = nil_index::<C>();
        run.count = C::default();
        run.rect = Cell_Rect::default();
        run.overflow = false;
        run.mark = 0;
    }
}

// unlink_entry removes a known entry from one cell's chain.
pub fn unlink_entry<C: Coord, T>(g: &mut Grid<C, T>, slot: C, e: C) {
    let mut prev: C = nil_index::<C>();
    let mut cur = g.cells[slot.to_i64() as usize];
    while cur != nil_index::<C>() {
        if cur == e {
            let next = g.entries[cur.to_i64() as usize].next;
            if prev == nil_index::<C>() {
                g.cells[slot.to_i64() as usize] = next;
            } else {
                g.entries[prev.to_i64() as usize].next = next;
            }
            g.entries[cur.to_i64() as usize].next = nil_index::<C>();
            return;
        }
        prev = cur;
        cur = g.entries[cur.to_i64() as usize].next;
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
pub fn begin_query<C, T>(g: &mut Grid<C, T>) -> u32 {
    g.query_id = g.query_id.wrapping_add(1);
    if g.query_id == 0 {
        for run in g.runs.iter_mut() {
            run.mark = 0;
        }
        g.query_id = 1;
    }
    g.query_id
}
