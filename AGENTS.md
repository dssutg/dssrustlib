# AGENTS.md

## What this is

A collection of standalone Odin utility packages. Not an application — each subdirectory (`aabb/`, `binary_builder/`, `binobj/`, `btree/`, `colors/`, `diamond_square/`, `dxt/`, `filepos/`, `frame_rater/`, `grid_buckets/`, `i18n/`, `jsonc/`, `kvcfg/`, `logger/`, `octree/`, `rect_pack/`, `textedit/`, `tilemap/`, `utils/`) is an independent package with no inter-package dependencies.

## Commands

```bash
odin test <package>                     # typecheck + run all tests (e.g. odin test btree)
odin check <package> -no-entry-point    # typecheck only
```

- Plain `odin check <package>` FAILS on every package with `Undefined entry point procedure 'main'` — these are all libraries. `-no-entry-point` is required.
- Run a single test: `odin test <pkg> -define:ODIN_TEST_NAMES=<pkg>.<test_name>`.
- No Makefile, no CI, no linter, no codegen. The Odin compiler is the only toolchain; `odinfmt` is the formatter.

## Formatting

- Use `odinfmt` to format code — do not format by hand. Write changes, then run `odinfmt -w <path>` on the touched files (or the package directory).
- For blocks that need manual layout (tables, aligned comment grids, or similar), wrap them so the formatter leaves them alone:

```odin
// odinfmt: disable
...manually formatted code...
// odinfmt: enable
```

## Testing

- Every package ships `*_test.odin` files using `core:testing` with the `@(test)` attribute.
- Test files declare the plain package name (`package btree`), never a `btree_test`-style package.
- `binary_builder`, `binobj`, `btree`, `diamond_square`, `dxt`, `grid_buckets`, `logger`, `octree`, and `rect_pack` tests use `mem.Tracking_Allocator` to verify zero leaks — failures there may indicate allocator issues, not logic bugs.
- Each library package ships a package-local `AGENTS.md` with its own layout, type quirks, and test conventions (e.g. `binary_builder`/`AGENTS.md` documents its endian-marker appender types). `binobj`/`AGENTS.md` documents a gob-style binary serializer: it records the reflection `as_*` accessor layout (`cstring` is an 8-byte pointer, `[]u8` is `.Bytes`), the name-matched struct rule, and — the trap its tests exist to catch — that decoded `string`/slice/cstring blocks must be freed with the *sized* `runtime.delete_*` calls on the decode allocator, because the rollback list frees on any error and the destination dangles. `diamond_square`/`AGENTS.md` explains its behavior-preservation contract: `make_layer`, `generate` with classic defaults, and `generate_with_config` with `default_config()` must stay byte-identical (golden lock `GOLDEN_9x9_FS4` covers `make_layer` and is tied to the seeded xoshiro256** PRNG its tests pass as the `random` argument). `frame_rater`/`AGENTS.md` documents its SDL-free injectable `Clock` — its tests use a self-advancing fake clock, so they are deterministic with no real sleeps. `tilemap`/`AGENTS.md` documents that its iterator pushes ALL state through generic `user_data` because Odin has no closures, and that its culling windows are deliberately floor()ed to stay conservative. `logger`/`AGENTS.md` documents its mockable `FS` vtable and size-based rotation contract — rotation unit tests assert the exact open/rename/remove call sequence against an in-memory mock, and real-filesystem behavior against `os.temp_directory`. `octree`/`AGENTS.md` documents its loose-storage correctness contract (straddlers/out-of-bounds items live on an internal/root node) and that its `clear` proc shadows the `clear` builtin inside the package. `textedit`/`AGENTS.md` documents a port of `stb_textedit.h`: it lists the stb behaviours the port reproduces on purpose (undo/redo do not restore the caret or the selection, one record per primitive edit, `redo_point == len(records)` means "no redo") and the three places the C is out of bounds and the port is not — its `discard_redo` memmove overflows the record array, and undo and redo store characters a record names but the text no longer has. `grid_buckets`/`AGENTS.md` documents the one clamp rule (both rects clamped, applied to the clamped pair, so nothing outside the field is ever reported) that its randomized oracle exists to defend, and the general lesson that the oracle must recompute the rule from the grid's own dimensions rather than calling the implementation's `clamp_rect`.
- KNOWN FAILURE at HEAD: `odin test rect_pack` deterministically fails `test_allocator_respected` (expects 3 live allocs, gets 2). Introduced by commit `4942315` (`delete(tagged)` → `delete(tagged, allocator)` in `pack`); the test's hardcoded live-count is now stale. Was green at `HEAD~1` — not caused by your edits.
- This nightly Odin runs memory tracking on ALL tests: leak `WARN` lines (seen in `i18n`, `jsonc`) appear but WARNs do NOT fail tests. Still read them: a `+++ leak` or `+++ bad free` line in a green run is a real defect (`grid_buckets` hid a double-freed `query_into` view and a missing `delete` that way).
- `utils/` has no single `utils_test.odin` — tests are split per subject (`math_test.odin`, `string_test.odin`, `semver_test.odin`, ...).
- No external services or fixtures required. All tests are self-contained; `git status` stays clean after running (no build artifacts).

## Odin gotchas in this repo

Compiler: `dev-2026-08-nightly:902106f`. Every item below was reproduced with `odin check <pkg> -no-entry-point` on throwaway probe packages; full error strings live in the `odin` skill's "compile-breakers" table.

- **No methods, and no operator overloading.** Every operation is a free proc named `<type>_<verb>` — `rect_grow(r, m)`, `rect_union(a, b)`, `box_intersects(a, b)`. `r.grow(m)` is `Error: 'r' of type 'Rect' has no field 'grow'`, and `a.union(b)` does not even parse (`union` is a reserved word → `Syntax Error: Expected a selector`; same class of trap as `where`). There is no way to declare `+`/`-`/`*` for your own type in this nightly. That is exactly why `aabb` models geometry as plain fixed arrays — `Vec2 :: [2]f32`, `Vec3 :: [3]f32` (`aabb/aabb.odin`) — which buys the built-in `+ - * /`, the `.x`/`.y`/`.xy`/`.zyx` swizzles, and `core:math/linalg`'s `length`/`dot`/`cross`/`normalize`/`distance` for free. Keep `Vec2` an array; do not "improve" it into a struct.
- **Overload sets need the explicit group form.** Re-declaring one name is a hard error (`Redeclaration of 'length' in this scope`), not an overload group — write one `name :: proc{member_a, member_b}` declaration (`utils/strftime.odin` `buffer_append :: proc{…}` is the in-repo example). Two members with the same signature are also rejected (`Overloaded procedure '…' has the same type as another procedure in the procedure group`), so vary the signatures. Separately, a `@(private)` member **is** callable through the exported group name from another package — that is how you expose ONE public name over several private implementations (note `strftime`'s own group is `@(private="file")`, so it is not visible outside the file either).
- **Untyped float defaults silently become `f64`.** A default argument takes its type from the default value, and an untyped float literal or untyped float constant is `f64` — `math.F32_MAX` is declared `F32_MAX :: 3.402823466e+38` with no type annotation. So `t_max := math.F32_MAX` types the parameter `f64` and every `f32` in the body then mismatches. Always annotate: `t_max: f32 = math.F32_MAX`, `slop: f32 = 0.0`, `bias: f32 = 0.0`, `t_max: f32 = 1.0` — which is what `aabb/sweep.odin` and `aabb/resolve.odin` already do. Int defaults (`iterations := 8`) are fine. Same rule for locals: `x1 := 0.0` is `f64`; write `x1: f32 = 0`.
- **Array-backed composite literals.** `Vec2{margin}` is `Error: Expected 2 values for this array literal, got 1` — write every element. A bare type literal is not an expression and cannot sit in an `if` condition: `if normal == Vec2{}` is `'Vec2' is not an expression but a type`, and `if normal == Vec2{0, 0}` is `Expected 1 expression`. Compare against a named package constant instead (`aabb` uses `ZERO_VEC2`/`ZERO_VEC3`); parenthesizing (`n == (Vec2{0, 0})`) or a local `zero := Vec2{0, 0}` also work. These forms *are* fine and are used in the repo: inferred length in a struct field (`Rect{min = {3, 4}, max = {21, 21}}`) and `Ray2{origin, delta}` as a call argument. And `_ := d, e, h, i` is a syntax error (`Too many values on the right hand side of the declaration`) — one `_ = x` per statement; `for _, _ in track.allocation_map` and `for x in 0 ..< n` are unaffected.
- **`for v, i in slice` is value-then-index** in this nightly, not the Go/older-Odin order. It compiles either way, so the swap is silent.
- **`core:fmt` treats `{` and `}` as format delimiters**, so a literal brace in output must be spelled `%c` with a `'('`/`')'` argument (`fmt.tprintf("struct%c%d fields%c", '{', n, '}')`), and strings cannot be composed with `+` at runtime (concatenation is constant-string only in this compiler) — build them with `fmt.tprintf` pieces (see `binobj/value.odin` `value_to_string`).
- **`delete` and `delete_explicit` freeze the string/slice with `context.allocator`.** A buffer produced by a library call that takes its own allocator must be freed with the sized `runtime.delete_string`/`runtime.delete_cstring`/`runtime.delete_slice(ptr, allocator)` — never plain `delete` — or a `mem.Tracking_Allocator` test reports it as both a leak and a bad-free. A `[dynamic]` records its allocator and `delete`s correctly. (One corollary: `mem.free(ptr, allocator)` takes no size; a sized free is `runtime.mem_free_with_size`.)
- **`x, ok := f()` twice in one scope is a redeclaration,** not a reassignment: `Error: Redeclaration of 'ok' in this scope`, and it does not shadow. Use a distinct name per call (`utils/string_test.odin` uses `ok` / `ok2`; `logger/logger.odin` scopes one in an `if` init-statement) or wrap the second in `{ }`. Re-declaring inside a `for` body is fine — each iteration is a new scope.
- **`testing.expect(t, f())` does not test the call** — it evaluates the call *itself* as the condition, so a `false` return passes silently. Write `f() == true`, bind it to a local, or negate it; `testing.expectf(t, f(), "...")` has the same defect, and `assert(f())` is unaffected. This bit `grid_buckets` in 39 places and is the single most expensive trap found so far — grep for `expect\w*(\s*\w*\.\w+\(` before trusting a green test run.
- **`@(private)` is package-scope, not file-scope.** A bare `@(private)` proc is visible in every other file of the same package and invisible to importers. That is what lets the `*_test.odin` files call unexported helpers declared in the library file — e.g. `octree/octree_test.odin` calling `box_contains_point` / `box_contains_box` / `node_count` from `octree/octree.odin`, and `textedit/textedit_test.odin` using its own `@(private)` helpers. For genuine file scope use the explicit `@(private = "file")` form (`utils/strftime.odin`, `binary_builder/binary_builder_test.odin`); the only accepted values are `"file"` and `"package"`.

## Conventions

- Pure Odin only. All imports are `core:*` or `base:*` standard library.
- No build artifacts or generated code.
- `utils/` is the catch-all package — largest and most diverse. Other packages are focused single-purpose libraries.
- `btree` and `rect_pack` are ports from C libraries (`btree` from Google's btree, `rect_pack` from stb_rect_pack.h). `dxt`, `diamond_square`, and `tilemap` are fully self-contained Odin (`tilemap` was extracted from a game's SDL-coupled `package culling` code).
- `binary_builder`, `frame_rater`, `diamond_square`, and `tilemap` are the oldest/most polished reference packages for standalone style.
- `aabb` is the reference for the "separating normal" convention that a whole collision stack must share; read `aabb/AGENTS.md` before adding a proc that returns a direction.
