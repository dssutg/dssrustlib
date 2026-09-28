# grid_buckets — design

This document records the design of `package grid_buckets`: a generic 2D cell
grid (`x + y*w`) where each cell holds a list of one-type objects. An object
occupies a **cell rect**; as it moves it is detached and re-attached to the
cells it now intersects. A range query returns each object **at most once**,
so a renderer can cull to a visible tile window without deduplicating by hand.

Layout follows `dxt/SPEC.md`; the day-to-day rules live in `AGENTS.md`.

---

## 1. The problem it solves

A 2D tilemap is naturally a flat array indexed `x + y*w`. Making each cell a
*list* of objects (entity lists) turns that into a spatial index: "what is in
this window of cells?" is a walk over a handful of cells instead of a scan over
every object. The catch is that an object spanning several cells is in several
lists, so a query over a range sees it once per cell. **Unique results are the
whole point of the package**, and the representation below is chosen to make
that cheap rather than a post-processing pass.

## 2. Data model

```odin
Cell($C)      { x, y: $C }              // one cell's coordinate
Cell_Rect($C) { min, max: Cell($C) }    // CLOSED intervals

Entry($C, $T) { next: $C, run: $C, data: T }   // intrusive per-cell chain
Run($C)       { rect: Cell_Rect($C),   // the rect AS SUPPLIED, never clamped
                first: $C, count: $C,  // its entry block, first .. first+count
                next_free: $C,         // thread of the unused-run free list
                mark: u32,             // this query's dedup stamp
                overflow, free: bool }

Grid($C, $T)  { width, height: $C,
                cells:      [dynamic]$C,   // per-cell chain head, w*h entries
                entries:    [dynamic]Entry($C, $T),
                runs:       [dynamic]Run($C),
                free_head:  $C,            // intrusive free list of run slots
                free_slots: [dynamic]$C,   // per size class, power of two
                classes:    int,           // size classes are 1 << k
                overflow:   [dynamic]$C,   // run ids stored as a single entry
                query_id:   u32,
                object_count, entry_count: int,
                max_span:    int,
                allocator:   mem.Allocator,
                initialized: bool }
```

`$C` is the generic coordinate/index type (`i32` recommended). `nil` is the
all-ones value of `$C` (`zero: C; ~zero`), so signed *and* unsigned index types
work without a signedness constraint; `max_value_of` does not exist on this
nightly. The whole pool and run table must stay below that value: for `i32`
that is 2^31 entries (≈25 GB), for `i16` it is 32 767.

Sizes: `i32` costs 4 B/cell and a 16 B `^Entity` entry. `i16` halves both,
which is the reason `$C` is generic rather than hard-coded.

## 3. Why this representation

- **A chain per cell, one flat pool.** The obvious alternative — a
  `[dynamic]T` per cell — costs a 24-byte header *per cell* plus a separate
  heap allocation per occupied cell. A 256×256 mostly-empty map would spend
  ~1.5 MB on headers alone. Here `cells` is one contiguous `[dynamic]$C` of
  chain heads (one cache line = 16 cells at `i32`) and every entry of every
  object lives in a single shared pool.
- **One entry per (object, cell) rather than a per-object list of cells.**
  Per-cell chains give O(1) attach and a query that is a pure pointer walk.
  The price is `span` slots per object, which the span cap bounds.
- **Run contiguity is what makes "unique" cheap.** An object's `span` entries
  are appended contiguously and always removed together, so `Run.first` is a
  stable per-object id. Deduplication is then one `mark != query_id` compare
  per candidate — no hash set, no allocation, no sorting, no result set. The
  `u32` stamp lives *inside* the `Run`, so it is recycled with the run rather
  than paid per pool slot.
- **Dedup is order-independent and re-entrancy-safe.** A nested query writes a
  newer `query_id`, so nesting can only cause a *re-emit*, never a miss.
- **Size-classed free list, no compaction.** Freed slot blocks are reused
  best-fit from per-class intrusive lists (`1, 2, 4, 8, …, 2^ceil_log2(max_span)`),
  splitting a larger block when the exact class is empty. Probe cost is bounded
  by the class count, there are no O(pool) memcpy spikes, and the pool only
  grows to its high-water mark. Freed *run* slots use a plain intrusive list.
- **Span cap plus overflow list.** An object whose in-grid part covers more than
  `max_span` cells (default 256) gets **one** pool entry and a run id in
  `overflow`; every query intersects its clamped `Run.rect` against the clamped
  query rect and stamps it. Bounded per-move cost, bounded per-query cost, and no
  10 000-slot blow-up for a large building. An object covering *no* in-grid cell
  takes the same path.
- **Handle-based.** `attach` returns a run id; `detach` unlinks exactly the
  run's `count` entries with no data search. Storing `Run.rect` — the rect as
  the host gave it, unclamped, so `handle_rect` can echo it back — also makes
  `move` to the same rect a true O(1) no-op that preserves the handle: the
  common case in a game loop, and the reason those bytes are worth it. Clamping
  happens at link time, never in the stored record.

Per-object cost at `$C = i32` with `T = ^Entity`: a 1-cell object is 16 B entry
+ 24 B run = 40 B; a 4-cell object is 64 + 24 = 88 B. Plus 4 B per grid cell.

## 4. Public API

```odin
init   :: proc(g: ^Grid($C,$T), width, height: $C, max_span := Default_Max_Span,
                allocator := context.allocator)
destroy :: proc(g: ^Grid($C,$T))
clear   :: proc(g: ^Grid($C,$T))        // keeps allocations, invalidates handles

attach :: proc(g, rect: Cell_Rect($C), data: T) -> $C     // handle, or nil
detach :: proc(g, h: $C) -> bool
move   :: proc(g, h: $C, rect: Cell_Rect($C)) -> bool

handle_rect :: proc(g, h: $C) -> (Cell_Rect($C), bool)
is_attached :: proc(g, h: $C) -> bool
count / entry_count / cell_count / occupancy / in_bounds

for_each   :: proc(g, rect, user_data: $U,
                  visit: proc(user_data: U, data: T, h: $C) -> bool)  // no allocation
query      :: proc(g, rect, allocator := context.allocator) -> []T     // caller deletes
query_into :: proc(g, rect, out: ^[dynamic]T) -> []T                   // appends, reuses caller buffer
```

`for_each` is the workhorse; `query` and `query_into` are thin wrappers over
it. `query` takes an optional `allocator` because it allocates a fresh slice;
`query_into` does not, because a `[dynamic]T` already records its own
allocator — the one deliberate exception to the "everything that allocates
takes an allocator" rule. `query_into`'s returned slice is a view into the
caller's buffer, not memory of its own, so only the buffer is ever deleted.

Handles are raw `$C` run ids so the host can store one in its entity struct
with no wrapper. `max_value_of($C)` means "no handle".

## 5. Semantics to lock in

Each of these has a test; together they are the observable contract.

- Cell rects are **closed** on both corners, and an empty or inverted rect
  covers — and intersects — nothing.
- **Both rects are clamped to the cell field, and the rule is applied to the
  clamped pair.** An object is returned iff the part of its rect inside the
  field intersects the part of the query rect inside the field. So a query that
  reaches off an edge is pulled back to that edge and finds whatever is indexed
  along it, and an object that hangs off an edge is matched on the part of it
  that is indexed.
- Therefore an object lying entirely outside the field is counted, still has a
  handle, and can still be moved back in, but **no query ever reports it**. The
  field is a view of the world, not the world. This is the one rule, and it is
  what keeps overflow objects and cell-linked objects indistinguishable to the
  caller.
- `handle_rect` returns the rect **as supplied**, not the clamped one, so a host
  round-trips its own value.
- Cells are visited in raster order, but **no ordering is guaranteed** within
  the result (chain insertion is LIFO). Tests compare sorted id sets, never
  sequences.
- Every op is a no-op returning a safe default on an uninitialized grid. A nil
  or already-detached handle returns `false` and changes nothing.
- `query_id` wraps at `u32` max: the run marks are zeroed and the query
  re-issues, so a wrapped counter cannot produce stale-stamp duplicates.
- Do **not** mutate the grid from inside `visit`. Detach first, or collect and
  mutate after. Documented on all three query forms.
- `entry_count` counts storage slots, not cells: an overflow object counts as
  one regardless of how many cells its rect spans.

## 6. Odin constraints respected while writing this

- `Grid :: struct($C: typeid, $T: typeid)` — the `Name(...) :: struct` form is
  an error on this nightly. A `$` parameter may be introduced only once per
  proc; later mentions are plain `C` / `T`.
- Every operation is a free proc. No method syntax, no operator overloading.
- `for_each` pushes all host state through a generic `user_data` because Odin
  has no closures (same convention as `tilemap`, `octree`, `aabb`).
- `for v, i in slice` is value-then-index in this nightly, not the Go order.
- `max_value_of` and `context.default_allocator` do not exist here: the first is
  `~zero`, the second is "save `context.allocator` and restore it".
- Shift counts must be unsigned: `1 << u32(k)`, not `1 << k`.
- No `...` spread call, no `cap` on slices, `make([]T, n)` takes no capacity.
- `delete(d)` for a `[dynamic]T`; `delete(s, allocator)` for a `[]T`.
- `x, ok := f()` twice in one scope is a redeclaration — use `ok2` or a fresh
  block.
- **`testing.expect(t, f())` does not test the call on this nightly — it treats
  the call itself as the condition, so a `false` return passes.** Bind the call
  to a local, negate it, or write `f() == true`; `assert(f())` is unaffected.
  This cost 39 rewrites in the test suite and is worth remembering everywhere.
- `odinfmt` formats every touched file; nothing is hand-aligned.

## 7. Tests

27 self-contained tests, `package grid_buckets`, `core:testing`, no fixtures.

Geometry helpers (including that an empty rect intersects nothing); defaults and
init; re-init; uninitialized no-ops; attach/detach basics; multi-cell occupancy
(`entry_count == span`); **query uniqueness** (a 2×2 object under a 2×2 query
yields exactly one visit — the core contract); range edges (1×1, inverted,
grid corners); `move` (old cells empty, new cells hit, count unchanged,
same-rect no-op preserves the handle, and a move that changes only the
off-grid part still relinks, and that same-rect move must not churn the pool);
detach clears every cell; span cap and overflow
(found by an overlapping query, not a non-overlapping one, `entry_count == 1`);
out-of-bounds objects — indexed on their in-grid part, unreported when they have
none; free-list reuse (a steady-state attach/detach loop asserts
`len(g.entries)` and `len(g.runs)` stop growing) and reuse across mixed spans;
clear and refill; early exit; all three query forms agree; `query_id` wrap; a
**seeded xoshiro256\*\* oracle** (random rects, random attach/move/detach, random
query rects versus a brute-force scan of a reference list that recomputes the
clamp rule itself rather than asking `clamp_rect` — the primary correctness
net, and the test that caught the partly-off-grid gap below); a `Grid(i16, …)`
instantiation and a non-trivial `T` to prove the generic; `test_no_leaks` and
`test_allocator_respected` with nested `mem.Tracking_Allocator`s asserting zero
live allocations in both.

## 8. Verify

```bash
odinfmt grid_buckets -w
odin check grid_buckets -no-entry-point
odin test grid_buckets
```
