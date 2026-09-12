# AGENTS.md

## What this is

A collection of standalone Odin utility packages. Not an application — each subdirectory (`btree/`, `colors/`, `dxt/`, `filepos/`, `i18n/`, `jsonc/`, `kvcfg/`, `rect_pack/`, `utils/`) is an independent package with no inter-package dependencies.

## Commands

```bash
odin test <package>                     # typecheck + run all tests (e.g. odin test btree)
odin check <package> -no-entry-point    # typecheck only
```

- Plain `odin check <package>` FAILS on every package with `Undefined entry point procedure 'main'` — these are all libraries. `-no-entry-point` is required.
- Run a single test: `odin test <pkg> -define:ODIN_TEST_NAMES=<pkg>.<test_name>`.
- No Makefile, no CI, no linter, no formatter, no codegen. The Odin compiler is the only toolchain.

## Testing

- Every package ships `*_test.odin` files using `core:testing` with the `@(test)` attribute.
- Test files declare the plain package name (`package btree`), never a `btree_test`-style package.
- `btree`, `dxt`, and `rect_pack` tests use `mem.Tracking_Allocator` to verify zero leaks — failures there may indicate allocator issues, not logic bugs.
- KNOWN FAILURE at HEAD: `odin test rect_pack` deterministically fails `test_allocator_respected` (expects 3 live allocs, gets 2). Introduced by commit `4942315` (`delete(tagged)` → `delete(tagged, allocator)` in `pack`); the test's hardcoded live-count is now stale. Was green at `HEAD~1` — not caused by your edits.
- This nightly Odin runs memory tracking on ALL tests: leak `WARN` lines (seen in `i18n`, `jsonc`) appear but WARNs do NOT fail tests.
- `utils/` has no single `utils_test.odin` — tests are split per subject (`math_test.odin`, `string_test.odin`, `semver_test.odin`, ...).
- No external services or fixtures required. All tests are self-contained; `git status` stays clean after running (no build artifacts).

## Conventions

- Pure Odin only. All imports are `core:*` or `base:*` standard library.
- No build artifacts or generated code.
- `utils/` is the catch-all package — largest and most diverse. Other packages are focused single-purpose libraries.
- Several packages are ports from C libraries (`btree` from Google's btree, `dxt` from stb_dxt.h, `rect_pack` from stb_rect_pack.h). `dxt/` also keeps the upstream `stb_dxt.h` C header as read-only reference material next to the Odin port — do not edit it.