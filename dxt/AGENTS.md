# AGENTS.md

## What this is

**An Odin package** — run `odin test dxt` (or `odin check dxt`) from the repository root.

`dxt/` is a pure Odin port of stb_dxt.h (v1.12) — DXT1/DXT5/BC4/BC5 4x4 block compressors.

## File layout

- `dxt.odin` — the port. Public API: `compress_dxt1_block(src: []u8, mode := Mode.Normal) -> [8]u8`, `compress_dxt5_block(src: []u8, mode := Mode.Normal) -> [16]u8`, `compress_bc4_block(src: []u8) -> [8]u8`, `compress_bc5_block(src: []u8) -> [16]u8`. Input is 64 bytes (16 RGBA pixels) for DXT1/DXT5, 16 or 32 bytes for BC4/BC5.
- `stb_dxt.h` — the upstream C reference header (v1.12). Read-only; do not edit.
- `dxt_test.odin` — tests (golden vectors vs the C reference, round-trip decode quality, format invariants, determinism, no-allocation check).

## Conventions

- The port must stay bit-exact with `stb_dxt.h`. Golden vectors in `dxt_test.odin` lock this in; if you change encoder logic, re-derive them from the C reference via the harness in `/tmp/opencode/golden.c`.
- Was written under Odin `dev-2026-08-nightly`. Notable language constraints seen while porting: no `var` keyword, binary XOR is `~` (not `^`), `::`-declared constants cannot be dynamically indexed (declare lookup tables with `:=`), no switch-as-expression — use `if`/arrays.
- `Mode.Normal` and `Mode.HighQual` map to `STB_DXT_NORMAL`/`STB_DXT_HIGHQUAL` (STB_DXT_DITHER is a no-op since v1.11 and is omitted). DXT1 requires constant alpha; DXT5 forces alpha opaque before color-compressing.
- The reference's alpha index remap (`ind = -ind & 7; ind ^= (2 > ind)`) sends extreme values to midpoints, so BC4/BC5 round-trip per-pixel error can be large even for valid blocks — keep quality assertions mean-based, not per-pixel.