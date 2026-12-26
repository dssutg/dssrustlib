# AGENTS.md

## What this is

A collection of standalone Rust utility crates, one Cargo workspace at the repo
root. The crates are independent: **no crate depends on another crate in this
workspace**, and none of them has an external dependency. Crates are grouped
under category directories (`math/aabb/`, `data/binobj/`, `crypto/sha2/`,
`encoding/entity/`, …), and the workspace `members` list in `Cargo.toml` is the
index of them.

Crates keep a flat, free-function API shape (`rect_grow(r, m)`,
`box_intersects(a, b)`, `btree_clone(t)`) instead of turning everything into
methods. Type and constant names keep their established spelling, which is why
most crates start with
`#![allow(non_camel_case_types, non_upper_case_globals)]`.

## Coding style

All code in this repository, including tests, must follow
[ORTHODOX-RUST.md](ORTHODOX-RUST.md). Read it before writing or reviewing code.

Platform-dependent code must support both POSIX/Unix and Windows. Whenever a
crate uses OS-specific APIs, filesystem/process/terminal/entropy/timezone
behaviour, or `cfg(unix)`/`cfg(windows)` branches, provide a working
implementation for both platforms. Other targets may keep a minimal fallback,
but Windows must not be left as a stub under `cfg(not(unix))`. Prefer standard
library APIs; use direct Win32 FFI (`kernel32`, `bcrypt`, …) with no external
crates only where the standard library has no equivalent.

## Commands

```bash
cargo test                      # typecheck + run every test in every crate
cargo test -p btree             # one crate
cargo test -p utils string      # one crate, tests matching a substring
cargo check --workspace         # typecheck only
cargo fmt                       # format (rustfmt, edition 2021)
./scripts/docs                  # build docs and target/doc/index.html
```

CI lives in `.github/workflows/`; there is no Makefile and no code generation.
`cargo` is usually at `~/.cargo/bin/cargo`; if it is not on `PATH`, call it by
that path.

## Layout

- `<category>/<crate>/Cargo.toml`, `<category>/<crate>/src/*.rs`.
- Do not duplicate a category and crate name. When they are the same, the crate
  files live directly in the category directory (`terminal/Cargo.toml`,
  `image/Cargo.toml`), while sibling crates stay below it (`terminal/ansi/`,
  `image/png/`).
- Tests live next to the code they exercise, as `#[cfg(test)] mod <name>_test;`
  in `src/lib.rs`, with the actual tests in `src/<name>_test.rs`. Some crates
  also have tests directly in `src/lib.rs` (e.g. `text/filepos`).
- `graphics/dxt/SPEC.md` and `math/diamond_square/SPEC.md` document their
  algorithms; `graphics/tilemap/docs/isometric_tile_map_culling.png` is the
  culling diagram the isometric row-window math refers to.
- Third-party material and attribution notices live in crate headers and license
  files where applicable.

## Compatibility conventions

- Implementation notes record deliberate design choices (ownership replacing
  allocators, descriptor-driven walking replacing runtime reflection, omitted
  allocator tests, …). Keep them accurate when changing code.
- `unsafe` appears only where raw-memory or FFI behaviour requires it (`binobj`'s
  typed encode/decode, the TLSF allocator, SDL3 bindings, and a few platform
  calls). Everything else is safe Rust, and managed values own their memory.
- The typed `binobj` surface is descriptor-driven: because Rust has no runtime
  reflection, `marshal`/`unmarshal`/`decode` take the value's address plus the
  mirrored `alias::Type_Info` record instead of a compile-time type parameter.
- Established names (`Vec2`, `Type_Info`, `File_State`, `Undo_State`, …) are
  intentional. Do not rename them to idiomatic Rust casing without a reason; the
  crate-root lint allows exist for this.

## Behaviour contracts (do not break)

These are the parts where a crate's tests exist to defend a specific choice;
read the crate's module docs and tests before changing them.

- **`aabb`**: intervals are closed; every normal is the direction that
  separates (the direction a caller adds); an MTV resolves exactly one axis;
  `sweep_*_pair` normals are in the first body's frame. `math/aabb/src/lib.rs` and
  the test file spell the full contract out.
- **`binobj`**: descriptors are transmitted once per type and keyed by the
  identity of the type record; structs match fields by name, and zero-valued
  fields are omitted; a map can only be decoded into a `Value`; non-UTF-8 string
  bytes are the one non-bit-faithful corner. Typed decode allocations are booked
  on the rollback list and released through the recorded (size, align).
- **`btree`**: each node satisfies `children.len() == 0` or
  `children.len() == items.len() + 1`; the explicit `Node.refs` count is the
  authoritative reference count and feeds the free list.
- **`diamond_square`**: `make_layer`, `generate` with the classic defaults, and
  `generate_with_config(default_config())` must stay byte-identical. The golden
  test is tied to both the refinement math and the seeded xoshiro256** stream.
- **`grid_buckets`**: both rects are clamped and the clamp rule is applied to the
  clamped pair, so nothing outside the field is ever reported. The randomized
  oracle recomputes that rule from the grid's dimensions instead of calling the
  implementation.
- **`logger`**: rotation shifts `path.N` down to `path.1` before reopening; an
  empty file never rotates; the mock `FS` in the rotation tests is the reference
  call sequence.
- **`octree`**: straddlers and out-of-bounds items live on an internal/root
  node (loose storage), and must still be found by queries.
- **`textedit`**: undo/redo do not restore the caret or the selection, one
  record is written per primitive edit, and `redo_point == len(records)` means
  "no redo" — all stb behaviours kept on purpose.
- **`tilemap`**: the iterators push all state through generic `user_data`
  (there are no closures), and the culling windows are deliberately floored to
  stay conservative.
- **`frame_rater`**: all timing goes through the injectable `Clock`; the tests
  use a self-advancing fake clock, so they never sleep.

## Test conventions

- Every crate uses `#[test]` functions; helper assertions are local `assert!`
  calls with a `got/want` message.
- Tests that compare floats use an explicit `EPS` (`1e-4` in most crates).
- `diamond_square`'s allocator test installs a thread-local tracking wrapper
  around `System`; the counting is opt-in per test thread, so it does not affect
  the rest of the suite.
- Allocator-accounting tests are intentionally omitted for `binobj` and `dxt`
  because Rust ownership replaces the allocator bookkeeping; round-trip tests
  assert the same behaviour. `frame_rater` and `tilemap` include `test_clock` and
  `test_run_for_each` as additional coverage.

## Adding a crate

Create the directory with a `Cargo.toml` (`edition = "2021"`, no dependencies),
add it to the workspace `members` list at the repo root, then run
`cargo test`. If it reads the filesystem, use `std::fs` and keep the tests
self-contained — the suite must leave `git status` clean.
