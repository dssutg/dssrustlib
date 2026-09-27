# AGENTS.md

## What this is

A collection of standalone Odin utility packages. Not an application — each subdirectory (`binary_builder/`, `btree/`, `colors/`, `diamond_square/`, `dxt/`, `filepos/`, `frame_rater/`, `i18n/`, `jsonc/`, `kvcfg/`, `logger/`, `octree/`, `rect_pack/`, `textedit/`, `tilemap/`, `utils/`) is an independent package with no inter-package dependencies.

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
- `binary_builder`, `btree`, `diamond_square`, `dxt`, `logger`, `octree`, and `rect_pack` tests use `mem.Tracking_Allocator` to verify zero leaks — failures there may indicate allocator issues, not logic bugs.
- Each library package ships a package-local `AGENTS.md` with its own layout, type quirks, and test conventions (e.g. `binary_builder`/`AGENTS.md` documents its endian-marker appender types). `diamond_square`/`AGENTS.md` explains its behavior-preservation contract: `make_layer`, `generate` with classic defaults, and `generate_with_config` with `default_config()` must stay byte-identical (golden lock `GOLDEN_9x9_FS4` covers `make_layer` and is tied to the seeded xoshiro256** PRNG its tests pass as the `random` argument). `frame_rater`/`AGENTS.md` documents its SDL-free injectable `Clock` — its tests use a self-advancing fake clock, so they are deterministic with no real sleeps. `tilemap`/`AGENTS.md` documents that its iterator pushes ALL state through generic `user_data` because Odin has no closures, and that its culling windows are deliberately floor()ed to stay conservative. `logger`/`AGENTS.md` documents its mockable `FS` vtable and size-based rotation contract — rotation unit tests assert the exact open/rename/remove call sequence against an in-memory mock, and real-filesystem behavior against `os.temp_directory`. `octree`/`AGENTS.md` documents its loose-storage correctness contract (straddlers/out-of-bounds items live on an internal/root node) and that its `clear` proc shadows the `clear` builtin inside the package. `textedit`/`AGENTS.md` documents a port of `stb_textedit.h`: it lists the stb behaviours the port reproduces on purpose (undo/redo do not restore the caret or the selection, one record per primitive edit, `redo_point == len(records)` means "no redo") and the three places the C is out of bounds and the port is not — its `discard_redo` memmove overflows the record array, and undo and redo store characters a record names but the text no longer has.
- KNOWN FAILURE at HEAD: `odin test rect_pack` deterministically fails `test_allocator_respected` (expects 3 live allocs, gets 2). Introduced by commit `4942315` (`delete(tagged)` → `delete(tagged, allocator)` in `pack`); the test's hardcoded live-count is now stale. Was green at `HEAD~1` — not caused by your edits.
- This nightly Odin runs memory tracking on ALL tests: leak `WARN` lines (seen in `i18n`, `jsonc`) appear but WARNs do NOT fail tests.
- `utils/` has no single `utils_test.odin` — tests are split per subject (`math_test.odin`, `string_test.odin`, `semver_test.odin`, ...).
- No external services or fixtures required. All tests are self-contained; `git status` stays clean after running (no build artifacts).

## Conventions

- Pure Odin only. All imports are `core:*` or `base:*` standard library.
- No build artifacts or generated code.
- `utils/` is the catch-all package — largest and most diverse. Other packages are focused single-purpose libraries.
- `btree` and `rect_pack` are ports from C libraries (`btree` from Google's btree, `rect_pack` from stb_rect_pack.h). `dxt`, `diamond_square`, and `tilemap` are fully self-contained Odin (`tilemap` was extracted from a game's SDL-coupled `package culling` code).
- `binary_builder`, `frame_rater`, `diamond_square`, and `tilemap` are the oldest/most polished reference packages for standalone style.