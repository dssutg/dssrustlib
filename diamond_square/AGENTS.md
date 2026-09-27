# AGENTS.md

## What this is

**An Odin package** — run `odin test diamond_square` from the repository root; typecheck-only is `odin check diamond_square -no-entry-point`. `diamond_square` was originally `package main` scratch; it is now a real library package.

`diamond_square/` is a self-contained Odin implementation of the diamond-square (midpoint-displacement / plasma fractal) heightmap generator. Two `core:*` imports only: `core:math/rand` and `core:mem`.

## File layout

- `diamond_square.odin` — the implementation. Public API (each takes `random: rand.Generator` — the same type as `context.random_generator` — in slot `random`):
  - `make_layer(w, h, feature_size, random, allocator) -> []f64` — the **original** entry point, kept by name; it is exactly `generate(w, h, feature_size, random, allocator, f64)`.
  - `generate(w, h, feature_size, random, allocator, $T) -> []T` — generic core, classic tuning.
  - `generate_with_config(w, h, feature_size, random, allocator, config: Config, $T) -> []T` — generic core with explicit tuning.
  - `default_config() -> Config` — the classic tuning (reproduces `make_layer` exactly).
  - `Config` — `roughness`, `persistence`, `first_boost`, `boost_decay`, `square_amplitude`; the classic defaults are `1.0/0.8/1.0/0.3/0.5`.
- `diamond_square_test.odin` — 10 tests: golden-output lock, `make_layer` ≡ `generate` equality, same-seed determinism, different-seed divergence, generator-stream advance, f32/f64 agreement, dimension/size/range variants, exact-neighbor-averaging with `roughness == 0`, config-override effect, and a `mem.Tracking_Allocator` leak check.
- `SPEC.md` — how the algorithm refines corners into a grid and what each `Config` knob does.

## Conventions

- **No jitter abstraction.** After the first generalization pass shipped a `Jitter{draw, data}` source, this package was simplified to pass Odin's own generator type around: every random value is `rand.float64_range(-1, 1, random)`, one draw per random value needed. The parameter is `rand.Generator`, the exact type of `context.random_generator`, so callers can pass a seeded PRNG or the ambient generator itself.
- **Behavior preservation is the contract.** `make_layer`, `generate_with_config` with `default_config()`, and `generate` with the classic defaults are three spellings of the same algorithm and must stay byte-identical (`generate` funnels into `generate_with_config`; `make_layer` funnels into `generate`). `test_generate_matches_make_layer` and `test_make_layer_golden` enforce this.
- The `GOLDEN_9x9_FS4` constant in the test file locks the exact output for one seed at 17 significant digits (bit-exact round-trip). It is tied to BOTH the refinement math and the **xoshiro256\*\*** PRNG (seeded with `rand.reset_u64(seed, gen)`) that tests pass as `random` — you can mix in a different explicit PRNG or pass `context.random_generator` for other needs, but if the golden test fails you changed the algorithm, the seed, or the PRNG stream.
- Tests build an explicit, seeded PRNG (`rand.xoshiro256_random_generator(&state)` + `rand.reset_u64`) and pass it directly as `random`; `seed_context(&state, seed)` returns the ready generator. No context mutation is involved, and because the generator's state lives behind the shared `data` pointer, passing the same variable across calls continues the random stream.
- `$T` is deliberately NOT defaultable in this nightly compiler ("A type parameter may not have a default value"), so callers pass the element type explicitly (`generate(..., f64)` / `generate(..., f32)`). `make_layer` always returns `[]f64`.
- Odin language constraints in this codebase: no `var` keyword, binary XOR is `~`, `%`/`%%` are only valid on integers.
- The map wraps toroidally (`%%` normalization), so `w`/`h` need NOT be powers of two or multiples of `feature_size`. When they aren't exact multiples the square step can read never-written (zero) neighbors at the wrap seam — inherent to the original algorithm, unchanged.

## Testing

- 10 self-contained tests, no fixtures or external services.
- The leak test uses `mem.Tracking_Allocator` (live count == 1 before delete, 0 after).
- `git status` stays clean after running (no build artifacts).