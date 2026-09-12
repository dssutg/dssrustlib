# AGENTS.md

## What this is

Pure, allocation-free color utilities under `package colors`: sRGB types (`RGB`, `RGBA`) plus `CMYK`/`HSL`/`HSV` conversion, source-over alpha blending, photo filters, and named constants. All procs are pure — no state, no heap allocation, no external deps (only `core:math`).

## File layout

- `colors.odin` — type definitions + basics (`rgba_from_rgb`, private `clamp_u8`)
- `convert.odin` — all color-space conversions
- `fx.odin` — `blend`, `grayscale`, `black_white`, `sepia`, `negative`
- `constants.odin` — named color constants
- `colors_test.odin` — tests

Add new code in the matching file; keep all conversions in `convert.odin`, all filters in `fx.odin`.

## Type quirks

- `RGB`/`RGBA` are `distinct [3]u8`/`distinct [4]u8` **arrays**, not structs. `.r`/`.g`/`.b`/`.a` access works via Odin swizzles, but field-name literals (`{r = 5, ...}`) are invalid — use positional literals (`RGBA{255, 0, 0, 255}`).
- `CMYK`, `HSL`, `HSV` are `f32` structs: hue in degrees, other components in [0, 1].
- All exported procs use `@(require_results)`.
- Conversions clamp to the u8 range (never wrap) via the private `clamp_u8` helper — reuse it.
- Constant aliases: `Cyan == Aqua`, `Magenta == Fuchsia`; `Green` is (0, 128, 0).

## Testing

```bash
odin test colors    # from the repo root
```

- 15 tests; no allocator/leak concerns — this package never allocates.
- Conversion roundtrips are lossy (clamping + rounding), so tests compare with tolerance via the local `near(t, got, want, tol = 1)` helper. Don't assert exact `==` on conversion results.