# AGENTS.md

## What this is

**An Odin package** — run `odin test grid_buckets` from the repository root; typecheck-only is `odin check grid_buckets -no-entry-point`.

`grid_buckets/` is a generic 2D spatial index: a flat `x + y*w` cell field where each cell holds a list of one-type objects. An object occupies every cell its **closed** rect covers, so a 2x2 object sits in four cells and a query over a 2x2 range would see it four times. **Returning each object exactly once is the entire point of the package**, and the representation is chosen to make that one `u32` compare per candidate rather than a hash set, a sort-and-unique pass, or a second pass over the results.

## File layout

- `DESIGN.md` — the design record: data model, why each representation choice, the locked-in semantics, and the Odin constraints the code had to respect. Read this before changing the representation.
- `grid_buckets.odin` — types, geometry helpers, lifecycle, attach/detach/move, and the free lists. Types: `Cell{x,y}`, `Cell_Rect{min,max}` (closed), `Entry{next,run,data}` (one per occupied object-cell pair), `Run{rect,first,count,next_free,mark,overflow,free}`, `Grid{...}`, plus `Default_Max_Span :: 256`.
- `query.odin` — the three query forms. `for_each` is the workhorse (allocates nothing, no allocator argument, can stop early); `query` and `query_into` are thin wrappers over it, because passing a callback is the only way to hand results back without closures.
- `grid_buckets_test.odin` — 27 tests, `@(test)`, plain `package grid_buckets`.

## Conventions

- **No methods and no closures.** Every op is a free proc named `<type>_<verb>` (`cell_rect_intersects`, `cell_rect_is_empty`). All host state reaches a query through the generic `user_data` — same convention as `tilemap`, `octree`, `aabb`. This is why the test helpers carry `t`, the grid, and the result buffer in a `ctx` struct rather than capturing them.
- **Clamping happens at link time, never in the stored record.** `Run.rect` is the rect exactly as the host supplied it — that is what `handle_rect` echoes back. `link_run` clamps to get the cells to cover. Nothing else clamps a stored rect.
- **Both rects are clamped in the query, and the rule is applied to the clamped pair.** An object is reported iff the part of its rect inside the field intersects the part of the query rect inside the field. Consequences, all test-locked: a query reaching off an edge is pulled back to that edge; an object hanging off an edge is matched on the part of it that is indexed; and an object lying *entirely* outside the field is counted, keeps its handle, and can be moved back in, but **no query ever reports it**. The field is a view of the world, not the world.
  - This was found by the oracle, not by inspection. The first version left the query rect unclamped so an off-grid query could see an off-grid object — which made a *partly* off-grid object invisible to an off-grid query that overlapped its off-grid part, because only its in-grid cells were linked. The one uniform rule above has no such hole.
  - `cell_rect_intersects` therefore rejects empty/inverted rects itself, including two empty rects. Do not "optimize" the emptiness check out of the callers in `query.odin`.
- **`move` is a no-op only when both the clamped rect and the stored rect match.** Comparing only the clamped rects makes a move that only changes the off-grid part silently drop the host's new rect, so `handle_rect` would return a stale value.
- **Overflow is the escape hatch, not a second index.** A run whose in-grid part covers more than `max_span` cells — or none at all — owns exactly one entry and is listed in `g.overflow`; `for_each` intersects those rects explicitly. It bounds both the cost of a move and the cost of a query. Callers must not depend on an object being cell-linked.
- **Free lists, never compaction.** Entry blocks are recycled through per-size-class intrusive lists (`1 << k` for `k < classes`, classes = `ceil_log2(max_span) + 1`), splitting a larger block when the exact class is empty; run slots use a plain intrusive list through `Run.next_free`. The pool only grows to its high-water mark and never shrinks on its own — `destroy` is the way to get memory back. `clear` keeps every allocation and invalidates handles.
- **`entry_count` counts storage slots, not cells.** An overflow object counts as one no matter how many cells its rect spans.
- **`init` asserts** that width, height and `width*height` fit in `$C`'s positive range (i16 caps a grid at 32767 cells, so no 200x200).

## Testing

- 27 self-contained tests, no fixtures, no external services.
- `test_oracle_randomized` is the primary net: seeded xoshiro256\*\* PRNG, random rects, random attach/move/detach, then 200 random queries against a brute-force scan of a reference list. **The oracle recomputes the clamp rule itself from `GRID` instead of calling `clamp_rect`** — an oracle that asks the implementation to agree with itself proves nothing. Its failure message prints the grid's own view of every object the oracle expected (live, on the overflow list, stored rect, live entry count) so a regression says which of those three facts drifted.
- `test_no_leaks` and `test_allocator_respected` use nested `mem.Tracking_Allocator`s and assert zero live allocations. `query` returns a slice that must be freed with **the allocator it was given** — `delete(results, allocator)`, never plain `delete`. `query_into`'s `[dynamic]T` carries its own allocator and is freed with plain `delete` — but it is the **buffer**, not the slice `query_into` returns, that must be deleted: the return value is a view into it, so deleting the result double-frees.
- `test_no_leaks` also runs the query-id wraparound (`begin_query` flushing the marks at `u32` max) and the free-list steady state, where `len(g.entries)` and `len(g.runs)` must stop growing.
- **This nightly's `testing.expect(t, f())` does not test the call** — it evaluates the call itself as the condition, so a `false` return passes silently. Bind it to a local, negate it, or write `f() == true`. `assert(f())` is unaffected. There are 39 such rewrites in the test file; do not "clean them up" back.
- The nightly tracks memory on **every** test, so a leaked local in any test prints `+++ leak` even though the run stays green. Treat any `+++ leak` / `+++ bad free` line as a failure — two real defects hid that way here (a double-freed `query_into` view, and a missing `delete` on a `for_each` buffer).
- `git status` stays clean after running (no build artifacts).
