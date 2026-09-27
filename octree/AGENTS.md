# AGENTS.md

## What this is

Generic axis-aligned **loose octree** for 3D spatial partitioning under `package octree`. Build for games: `query_box`/`query_sphere` for culling and broad-phase, `query_ray` for picking, `query_point`/`at_point` for lookup. Items are stored with their own AABB (`Item(T)`), not just a center point. All memory is explicit Odin-style; every allocation flows from the allocator captured at `init` (`context.allocator` by default) through to `destroy`.

## File layout

- `octree.odin` — whole implementation: geometry predicates, lifecycle (`init`/`destroy`/`clear`), `insert`/`remove`, `for_each_*` callbacks, `query_*` collectors, `prepare`-free internals.
- `octree_test.odin` — 16 tests.

## Algorithm invariants (do not break)

- **Loose storage is a correctness contract, not a heuristic.** An item that straddles a node's center plane, or whose box extends outside the root bounds, is stored on the internal/root node's own `items` instead of being forced down a child. Queries must therefore always test a node's own `items` regardless of whether the query volume intersects that node's `bounds`; only *descending into children* is gated on `bounds` intersection. The root-level `for_each_*` procs do **not** early-return when the query misses the root `bounds` — an out-of-bounds loose item would otherwise be unreachable.
- **Lazy subdivision.** A node is a leaf until its bucket overflows (`len(items) >= item_capacity`) and `depth < max_depth`; then `subdivide` allocates all 8 children at once and redistributes the bucket. Children split the parent in half on each axis; child index bits: x bit = `c & 1`, y bit = `c & 2`, z bit = `c & 4`.
- **The drain-after-subdivide loop must not push straddlers straight back into `node.items`** — the node is now an internal node, so a straddler re-appended there gets popped again forever. Straddlers go into a temp `overflow` dynamic array and are re-appended only after the loop. (`insert_node` documents this; the oracle test would hang, not fail, if lost.)
- **`remove` prunes.** Children whose whole subtree is empty (`is_empty_subtree`: no own items and no non-empty children) are destroyed and freed; `node_count` after pruning only the last item collapses back to root.
- Root tracks `total` (item count) so `count` is O(1); per-node `items` length is `len(node.items)`. `node_count` is O(nodes) and recurses.

## Type quirks

- Generic struct syntax is `Octree :: struct($T: typeid)`, NOT `Octree($T) :: struct` — the latter errors on this nightly. Recursive `[8]^Octree(T)` is legal (pointer indirection).
- A polymorphic type parameter may only be introduced once per proc with `$`; later mentions must be plain `T`. `proc(o: ^Octree($T), item: Item($T))` is a **Redeclaration of 'T'** error; use `Item(T)`.
- **The `clear` proc shadows the `clear` builtin** inside the package. Do not call builtin `clear(&o.items)` anywhere in `octree.odin`; use the pop-drain loop (`for len(o.items) > 0 { pop(&o.items) }`) or the compiler tries to resolve `clear` as this package's own proc and fails type inference.
- The traversal procs push ALL host state through a generic `user_data` (`for_each_*(o, ..., user_data: $U, visit: proc(user_data: U, data: T, box: Box) -> bool)`), same convention as `tilemap`: Odin has no closures. `visit` returning `false` stops the traversal early.
- `query_*` collectors allocate a fresh `[]Item(T)` / `[]Ray_Hit(T)` with the given allocator (`context.allocator` default); the caller `delete`s it. `Ray_Hit` carries the entry `t` — hits are in tree order, **not** sorted by `t`.
- Ray culling roughs-in with the segment's AABB and refines with a slab (`ray_hits_box`), so check the exact slab logic if you touch rays. Sphere culling roughs-in with the sphere's AABB and refines with `sphere_box_intersects` (clamped-distance, inclusive of touching the surface).
- In tests, Odin cannot parse nested `{}` struct literals directly inside `for p in []Point{...}` — bind the array to a variable first. Use `proc(data: int) -> bool { return ... }` predicates; `remove` returns the count removed.

## Testing

```bash
odin test octree    # from the repo root
```

- 16 tests: defaults/geometry, basic box insert/query, subdivision depth, loose storage (out-of-bounds + world-spanning items), sphere/point/ray queries (incl. inclusive edges, clipped `max_t`, parallel-lane rays), remove + prune, clear/reinsert, re-init, early-exit visits, uninitialized no-op, a seeded randomized **oracle** (300 inserts, ~360 probes × brute-force scan for box/sphere/point/ray), `test_no_leaks`, and `test_allocator_respected`.
- The oracle test uses a fixed-seed `xoshiro256**` generator (`0xC4F00D`) and compares the octree's answer to a brute-force scan of the reference item list; it is the primary correctness net for the loose-storage invariants. If it fails you changed a geometry predicate or an ownership rule, not a number.
- `test_no_leaks` uses `mem.Tracking_Allocator` (live count 0 after destroy incl. re-init path). `test_allocator_respected` nests a user tracking allocator inside an ambient one and asserts 0 live in both — the ambient one proves the tree never secretly used `context.allocator`.
- `filepos`-style: run one test with `odin test octree -define:ODIN_TEST_NAMES=octree.test_query_ray`.
- `git status` stays clean after running (no build artifacts).