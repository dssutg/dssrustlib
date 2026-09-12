# AGENTS.md

## What this is

Skyline rectangle bin-packer under `package rect_pack`. A faithful pure-Odin rewrite of `stb_rect_pack.h` (Skyline Bottom-Left / Best-Fit, v1.01) with the site's public API reshaped into an allocator-friendly Odin package. The whole design is documented in the package doc comment — read it before touching the algorithm.

## File layout

- `rect_pack.odin` — everything (lifecycle `init`/`destroy`, `pack`, `setup_*`, internals)
- `rect_pack_test.odin` — tests

## Algorithm invariants (do not break)

- The skyline is a singly-linked chain of `Node {x, y, next}` threaded through a **flat `[]Node` pool** carved in `init` into an active chain + a free list. Nodes 0 and 1 are sentinels (initial flat skyline + right-edge terminator with `y = INFINITY`); usable count is `len(nodes) - 2` (`free_count`).
- Links are rewritten via the "link owner" indirection: `HEAD_LINK` (`-2`) means the packer's `active_head`, any other value means `nodes[link].next`; `NIL = -1` terminates the free chain. `INFINITY/NIL/HEAD_LINK` are `@(private = "file")`.
- Request widths are **quantized** to multiples of `align = ceil(width / free_count)` so the skyline can never outgrow the pool; `setup_allow_out_of_mem` forces `align = 1` at the risk of running out of nodes.
- `init` must run before each new bin; calling `pack` again without re-initializing continues filling the current bin. The pool is sized `max(max_rects, width) + 2`.

## Type quirks

- `Heuristic :: enum i32` — note `Skyline_default == Skyline_BL_sortHeight` (both `0`); `Skyline_BF_sortHeight` is the slower, tighter Best-Fit.
- `Request`s are **never mutated** — `pack` copies them into scratch, then sorts per `should_sort`.
- `Result` is **index-aligned** with requests (`results[i]` ↔ `requests[i]`); `was_packed == false` means "didn't fit", all other fields zeroed. Padding shifts `x`/`y` only — content occupies `[x, x+w) × [y, y+h)`.

## Testing

```bash
odin test rect_pack     # from the repo root
```

- 9 tests: basic pack, 40-rect no-overlap (sorted), empty rect, too-large, `test_requests_untouched`, heuristic parity (default ≈ BL), stress, `test_no_leaks` (Tracking_Allocator).
- **KNOWN FAILURE at HEAD:** `test_allocator_respected` deterministically fails (expects 3 live allocs, gets 2). Introduced by commit `4942315` (`delete(tagged)` → `delete(tagged, allocator)` in `pack`); the test's hardcoded live-count is stale. Green at `HEAD~1` — do not chase this as a bug in new work.