# AGENTS.md

## What this is

Zero-allocation axis-aligned bounding box math under `package aabb`: 2D `Rect` and 3D `Box` overlap tests, intersection volumes, penetration depth / minimum translation vector, positional depenetration, and continuous (swept) collision so fast movers do not tunnel. Everything is a pure function or an in-place write into a caller-owned struct or slice. There is no `Body`, no world, and no scene graph — the host owns the state, this package answers questions about axis-aligned shapes and hands back corrections.

## File layout

- `aabb.odin` — types (`Vec2`/`Vec3`, `Rect`, `Box`, `Ray2`/`Ray3`, hit structs, sweep result structs), constructors, and per-shape accessors/transforms.
- `intersect.odin` — overlap predicates, intersection rect/box, area/volume, `penetration_axis`, `mtv_rect`/`mtv_box`.
- `sweep.odin` — `raycast_*`, `overlap_normal_*`, `sweep_*` (single body vs static, and pair relative-motion forms).
- `resolve.odin` — `resolve_*` (single body, inverse-mass pair), `relax_*` iterative depenetration, `resolve_*_sweep`, `slide_velocity`.
- `query.odin` — broad-phase: `overlap_*_indices`, `for_each_*_overlap`, `overlaps_*_any`.
- `aabb_test.odin` — 27 tests.

## Semantic contracts (do not break)

These are the choices a caller can observe. Several of them exist because the *opposite* convention is equally defensible, so nothing in the code states them more forcefully than a comment or a test.

- **Intervals are closed.** `min` and `max` are both included, so two shapes that exactly touch report an overlap. `overlaps_rect_strict` / `overlaps_box_strict` require *positive* shared extent (a shared area/volume), so a degenerate or flush-touching pair is never "strictly" overlapping. The strict test is `max(a.min, b.min) < min(a.max, b.max)` per axis, not `<=`.
- **Every normal is the direction that separates.** A normal always points the way the body must move to stop overlapping — this is the direction a caller adds. This holds for raycasts, sweeps, `overlap_normal_*`, and `resolve_*`, so one convention covers the whole package. Two consequences worth knowing:
  - `raycast_*` reports the outward normal of the face the ray **enters** through, which is what makes `slide_velocity` keep tangential motion. A ray entering one axis at `t = 0` (its origin already inside that slab) must **not** clobber a later axis's positive entry time, so the zero-time entry is only accepted while `t_enter` is still `0`. A **zero-thickness** slab makes entry and exit parameters equal, so the face is picked by travel direction (`ray.dir[axis] < 0` takes the max face), not unconditionally by the min face. But an origin **strictly inside** has no entry face, so it reports the **exit** face at `t = 0` (the "I'm stuck, push me out" answer). An origin **exactly on** a face moving inward is *not* inside: it enters at `t = 0` and reports that face. Those two cases are told apart by a direct containment test, **not** by "the entry normal is still zero" — inferring it that way reports the exit face for a surface-hugging ray. An origin on a face moving *away* has no face it entered through and reports a zero normal; treat a zero normal as "no useful direction".
  - `slide_velocity2/3(velocity, normal)` removes the component moving **into** the surface, i.e. `dot(velocity, normal) < 0` given a separating normal. A raycast normal therefore feeds it directly.
- **`penetration_axis` never returns a zero sign.** Exactly coincident 1D intervals can be separated either way; a `sign` of 0 would be a trap, since a caller computing `axis * sign * depth` would move by nothing and call the overlap resolved. A tie resolves deterministically to `-1`.
- **An MTV resolves exactly one axis.** After `a + mtv` the pair may still share extent on the *other* axes, so the post-condition is "no shared area/volume", not "no shared extent on every axis". In f32 the corrected corner is a sum of O(10) magnitudes where one ulp is ~3e-6, so tests assert the *resolved* axis is clear to `EPS` (`1e-4`) and check the separation through `rect_gap`/`box_gap`; an area- or per-axis-exact assertion is a knife-edge that fails on rounding, not on a bug.
- **Sweep `bias` is added along `+normal`.** A positive bias opens a small gap in the separating direction; it does not pull the body back toward the surface. `slop`/`bias` default to `0.0`.
- **`t_max` is a lookahead bound, not a movement limit.** `sweep_*` reports the time of impact along `delta` and clamps the search to `t_max` (default `1.0`); the reported `t` is unaffected by `t_max` as long as the impact is within it. A `t_max` at exactly the impact is inclusive.
- **`sweep_*_pair` normals are for the FIRST body.** The relative-motion form returns the normal in `a`'s frame; a caller resolving `b` must negate it. `resolve_*_pair` already handles the inverse-mass split internally.
- **Symmetric AABB stacks can oscillate at zero bias.** A symmetric stack hit with equal overlaps has no unique resolution order, so `relax_rects`/`relax_boxes` can bounce a body between two equally valid resting states. Pass a small `stack_bias` (`0.01` in the tests) for stack solves.
- **A contact normal is the least-penetration axis, never a center difference.** For a flush (zero-depth) contact the center difference is diagonal or, after `unit_axis`, a purely cardinal guess — a body resting off-centre on a floor gets pushed sideways instead of down. `overlap_normal_*` and `contact_normal_*` both read per-axis `penetration_axis` and take the minimum. This only becomes observable when the depth is zero, because `resolve_*` returns `false` before using the normal when `max(depth - slop, 0) + bias <= 0` — a caller passing `bias > 0` to force separation is the one that consumes the bad normal.
- **Broad-phase results are indices into the caller's slice**, in slice order, and are truncated to `len(out)` with no error — a short buffer is a silent partial result, so size it for the worst case or use `for_each_*_overlap`. `for_each_*_overlap` takes `user_data` + a `visit` proc and pushes all host state that way (Odin has no closures); returning `false` stops the scan early.

## Type quirks

- `Vec2 :: [2]f32` and `Vec3 :: [3]f32` are plain **fixed arrays, not structs**, and that is deliberate. This nightly has no methods and no operator overloading, so an array-backed vector gets the built-in `+ - * /`, the `.x`/`.y`/`.xy`/`.zyx` swizzles, and `core:math/linalg`'s `length`/`dot`/`cross`/`normalize`/`distance` for free. Do not "improve" them into structs — every `+` in the package would stop compiling.
- Consequently **every operation is a free proc named `<type>_<verb>`**: `rect_grow`, `rect_union`, `box_intersects`-style predicates, etc. There is no `r.grow(m)` and no `a.union(b)` (`union` is a reserved word and does not even parse).
- Write every element of an array-backed literal — `Vec2{margin}` is a hard error (`Expected 2 values for this array literal`), while `Rect{min = {3, 4}, max = {21, 21}}` and `Ray2{origin, delta}` are fine. Compare vectors against the named constants `ZERO_VEC2`/`ZERO_VEC3`; a bare `Vec2{0, 0}` is a type, not an expression, and cannot sit in an `if`.
- **Untyped float defaults silently become `f64`.** `t_max: f32 = math.F32_MAX` and `slop: f32 = 0.0` are the required spellings; without the annotation the parameter types as `f64` and every `f32` in the body mismatches.
- `penetration_axis` returns `(depth, sign: f32)` rather than an `int`, because it is the primitive `mtv_*` is built from and is also meant to be multiplied by an axis vector directly.

## Testing

```bash
odin test aabb    # from the repo root
```

- 27 tests: construction/accessors, distance and closest point, validity/normalize/grow, overlap + strict overlap, intersection volumes, `penetration_axis`, MTV, single-body resolve, inverse-mass pair resolve, stack relaxation, 2D and 3D raycasts (incl. the boundary-origin and starts-inside normals above), sweep tunneling, pair relative motion, sweep resolution, slide velocity, broad-phase queries, a ground-query workflow, two randomized oracles (overlap/MTV and sweep time-of-impact), `test_zero_allocation`, plus five review regressions: raycast entry-time clobbering, zero-thickness slab normals, least-penetration contact normals in `overlap_normal_*` and `resolve_*`, and negative inverse-mass rejection.
- The **oracles** are the primary correctness net. They take a `rand.Generator` **by value** — Odin has no closures, so there is nothing to capture — and compare the package against brute-force reference math. If an oracle fails you changed a geometric rule, not a number.
- Each oracle seeds from `t.seed` (mixed with its own salt, `MTV_ORACLE_SALT` / `SWEEP_ORACLE_SALT`), so `-define:ODIN_TEST_RANDOM_SEED` genuinely re-rolls both streams rather than replaying a fixed one. Run several when touching this area: `odin test aabb -define:ODIN_TEST_RANDOM_SEED=42`. The salts must be written `u64(0xAABB)` — a bare `0xAABB` is a type literal, not an expression.
- `test_zero_allocation` uses `mem.Tracking_Allocator` and asserts a zero total count and an empty live `allocation_map` after a representative workload, with `context.allocator` restored **before** the assertions. It also uses a small fixed array as the out-buffer to prove the broad-phase path appends nothing.
- Bitwise XOR is `~`, not `^` (which is not an operator in Odin at all), and `0xAABB` untyped is a type literal — a salt must be a typed constant.
- `expect_vec_close` is 2D; the 3D counterparts are `expect_box_close` (a `Vec3`) and `expect_box3_close` (a `Box`). `resolve_*` take `^Rect` / `^Box` and return the correction vector, so pass `&body` and assert on the mutation.
- An exactly-flush pair has depth `0` and is NOT resolved by `resolve_*` at `bias == 0`. That is correct: there is nothing to separate.
- `for v, i in slice` is value-then-index in this nightly. `x, ok := f()` twice in one scope is a redeclaration, so repeat calls use a distinct name (`ok2`) or a fresh `if` scope.
- `git status` stays clean after running (no build artifacts).
