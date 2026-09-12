# AGENTS.md

## What this is

**An Odin package** — run `odin test dxt` from the repository root; typecheck-only is `odin check dxt -no-entry-point` (a `dxt` binary has no `main`).

`dxt/` is a self-contained Odin implementation of the block-compressed GPU texture formats DXT1/DXT5/BC4/BC5 — 4x4 block compressors.

## File layout

- `dxt.odin` — the implementation. Public API: `compress_dxt1_block(src: []u8, mode := Mode.Normal) -> [8]u8`, `compress_dxt5_block(src: []u8, mode := Mode.Normal) -> [16]u8`, `compress_bc4_block(src: []u8) -> [8]u8`, `compress_bc5_block(src: []u8) -> [16]u8`. Input is 64 bytes (16 RGBA pixels) for DXT1/DXT5, 16 or 32 bytes for BC4/BC5.
- `dxt_test.odin` — tests (golden vectors, round-trip decode quality, format invariants, determinism, no-allocation check). Golden vectors are fixed constants locking the exact encoder output.
- `SPEC.md` — how DXT1/DXT5/BC4/BC5 blocks are laid out on disk and how this encoder builds them.

## Conventions

- The encoder output is final. Golden vectors in `dxt_test.odin` lock it; if you change encoder logic, update the vectors to the new (verified to round-trip well) output and explain why.
- Written under Odin `dev-2026-08-nightly`. Notable Odin language constraints in this codebase: no `var` keyword, binary XOR is `~` (not `^`), `::`-declared constants cannot be dynamically indexed (declare lookup tables with `:=`), no switch-as-expression — use `if`/arrays.
- `Mode.Normal` runs one color-refinement pass; `Mode.HighQual` runs two (~30-40% slower). DXT1 requires a constant alpha across all 16 pixels; DXT5 forces alpha opaque before color-compressing.
- The alpha index remap (`ind = -ind & 7; ind ^= (2 > ind)`) sends extreme values to interior slots, so BC4/BC5 round-trip per-pixel error can be large even for valid blocks — keep quality assertions mean-based, not per-pixel.