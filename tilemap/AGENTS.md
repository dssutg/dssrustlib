# AGENTS.md

## What this is

**An Odin package** — run `odin test tilemap` from the repository root; typecheck-only is `odin check tilemap -no-entry-point`.

`tilemap/` is the tile-map camera math extracted from a game (it was previously `package culling` code tied to SDL types, a global `Tile_Size`, and a `Level` struct). It is now a standalone library with two projections plus the shared camera/config: the projection/unprojection, camera focus/zoom, and the frustum-culling algorithm that tells a renderer which tile grid positions are on screen and where. All camera math is pure additive — nothing here knows about level tile layouts, tile IDs, or sprites.

## File layout

- `tilemap.odin` — shared, projection-agnostic state. Types: `Point{x,y:int}`, `FPoint{x,y:f32}`, `FRect{x,y,w,h:f32}`, `Camera{pos:FPoint, zoom:f32}`, and `Config{zoom_min, zoom_max:f32}` with `default_config()` (the classic `[0.5, 5.0]` range). Constants `Min_Camera_Zoom == 0.5`, `Max_Camera_Zoom == 5.0` are kept as the range `default_config()` exposes for callers that want to reproduce the original behavior.
- `isometric.odin` — the isometric projection (`iso_*` procs). A tile renders as a diamond twice as wide as its top half is tall; the culling anchor is the diamond's top vertex, the viewport cuts a parallelogram out of the grid, and the row windows are the original L/R/T/B half-plane intersection math.
- `top_down.odin` — the axis-aligned projection (`top_down_*` procs, 1:1 feature parity with `isometric.odin`). A tile is a square, the culling anchor is the rect's top-left corner, and the visible region is a plain rectangle (closed ranges per axis).

  Public API (identical per projection; prefix `iso_` or `top_down_`):
  - `*_projected_tile_size(camera, tile_size_px) -> FPoint` — the on-screen tile size (iso: `{px*zoom, px/2*zoom}`; top-down: `{px*zoom, px*zoom}`).
  - `*_tile_to_screen_rect(camera, tile_pos, tile_size_px) -> FRect` — grid → screen rect.
  - `*_screen_pos_to_tile(camera, screen_pos, tile_size_px) -> FPoint` — screen → fractional tile; exact inverse of the rect projection sampled at the culling anchor.
  - `*_focus_camera_on_tile(camera: ^Camera, tile_pos, screen, tile_size_px)` — centers a tile in the viewport (iso anchors the rect top-left at screen center; top-down centers the tile's rect center).
  - `*_zoom_at_cursor(camera: ^Camera, mouse_pos, new_zoom, tile_size_px, config: Config)` — zoom while keeping the world point under the cursor fixed; clamps to `config.zoom_min/zoom_max`.
  - `*_visible_y_range(camera, screen, level_height, tile_size_px[, padding]) -> (y_min, y_max)` — the row band that intersects the viewport, clamped to the level. (iso needs no padding here — its band comes from the four projected screen corners; top-down takes padding because its rectangle converts directly.)
  - `*_visible_row_range(camera, screen, level_width, row, tile_size_px, padding) -> (x_min, x_max, ok)` — the column window for one row; `ok == false` when the row is empty/off-screen.
  - `*_for_each_visible_tile(camera, screen, level_width, level_height, tile_size_px, padding, user_data: $T, visit: proc(user_data: T, tile_pos: Point, rect: FRect) -> bool)` — row-major scan of every visible tile; `visit` returning `false` stops early.
- `tilemap_test.odin` — 19 tests: known-value projection for both projections, unproject round-trips, focus/zoom fixed-points and clamping (default + custom config), y-range bounds, and each projection's culling set cross-checked against an independent anchor oracle.
- `docs/isometric_tile_map_culling.png` — the original culling diagram the isometric row-window math preserves and references in its doc comment.

## Conventions

- **Pure additive camera math.** `tile_size_px`, `screen`, and `padding` are parameters, never globals; the camera is passed by value for queries and by `^Camera` for the mutators. `Config` is the one explicit tuning object, threaded into `*_zoom_at_cursor` (the only proc that clamps).
- **ODIN HAS NO CLOSURES.** The iterators therefore push ALL state through the generic `user_data` — a host that wants a counter, its `Level`, or its render context stores it in a struct, passes `&ctx`, and reads/writes it in `visit`. This is why test `ctx` structs and the `Visits` helper carry `t`, `camera`, and `level_w` inside rather than capturing them.
- **The isometric math proof is preserved.** `isometric.odin` carries the original L/R/T/B derivation verbatim (substituting screen bounds into the forward projection to isolate `x` for a fixed row, then intersecting the two 1D windows with `row_x_min = max(L, T)` / `row_x_max = min(R, B)`), with the swap of the L/T and R/B pairs at the diamond's midline called out. Do not "simplify" the doc comment — it is the spec.
- **Culling is conservative by design.** The L/R/T/B windows use `floor()` on boundary equations so they pull in at most one extra tile per edge vs. the exact projection box; `*_visible_row_range` returns `ok == false` when the clamped window is empty, which the iterators skip. This makes the culling sets tidy for tests: the oracle asserts a tile is visited iff its anchor is inside an expanded strip, never exact equality.
- **`*_for_each_visible_tile` reports the exact projected rect per tile** (`*_tile_to_screen_rect` per tile, not an incremental accumulator) so positions never drift with f32 rounding across a long row; the original game code stepped `dest` and skipped stepping on "air" tiles, which was a bug — that quirk was not carried over.
- **Screen coords grow down/right**, and iso tile-screen y grows with `(x + y)`; the `y` band and per-row windows assume `camera.zoom` already applied via `*_projected_tile_size`.

## Testing

- 19 self-contained tests, no fixtures or external services.
- Culling correctness is checked with an anchor oracle (`anchor_and_margin` + `check_pick` in the test file): a projection defines an anchor point (iso diamond top vertex; top-down rect top-left) and a one-step margin; EVERY tile whose anchor is strictly inside the padded viewport by one margin must be visited (completeness), while nothing visited has an anchor more than a margin outside (soundness).
- `@(test)` procs, plain `package tilemap`, `testing.expectf` for formatted messages.
- This nightly's `for i, v in arr` binds `i` to the VALUE and `v` to the INDEX (reversed from older Odin) — the tests use single-value iteration (`for padding in paddings`) to stay unambiguous.
- `git status` stays clean after running (no build artifacts).