# AGENTS.md

## What this is

A collection of standalone Odin utility packages. Not an application — each subdirectory (`btree/`, `colors/`, `filepos/`, `i18n/`, `jsonc/`, `kvcfg/`, `rect_pack/`, `utils/`) is an independent package with no inter-package dependencies.

## Commands

```bash
odin test <package>      # run all tests for a package (e.g. odin test btree)
odin check <package>     # typecheck only (no tests)
```

There is no Makefile, no CI, no linter, no formatter, no codegen. The Odin compiler is the only toolchain.

## Testing

- Every package has a `<package>_test.odin` file using `core:testing` with the `@(test)` attribute.
- Tests are internal (same package name, not `_test` suffix).
- `btree` and `rect_pack` tests use `mem.Tracking_Allocator` to verify zero memory leaks — test failures there may indicate allocator issues, not logic bugs.
- No external services or fixtures required. All tests are self-contained.

## Conventions

- Pure Odin only. All imports are `core:*` or `base:*` standard library.
- No build artifacts or generated code.
- `utils/` is the catch-all package — largest and most diverse. Other packages are focused single-purpose libraries.
- Several packages are ports from C libraries (`btree` from Google's btree, `rect_pack` from stb_rect_pack.h).
