# AGENTS.md

## What this is

The catch-all package (`package utils`) — the largest and most diverse in the repo. A grab-bag of math, string, slice, time, geometry, and formatting helpers, many iteratively ported from a prior TypeScript codebase (doc comments reference files like `math.tsx`). Everything is pure Odin, `core:*`/`base:*` imports only.

## File layout

Tests are split per subject — there is **no** `utils_test.odin`. When you add a helper, put it in the matching module (or create a new one) and add a matching `*_test.odin`.

- `math.odin` — wrap/clamp, safe float→int conversion, digit counting, `nearly_equal` (`Default_Equality_Tolerance = 1e-10`), `int_sin`/`int_cos`, radians helpers, binomial, power-of-two rounding, NDC checks
- `vector.odin` — `Vector2f`/`Vector3f`, axis/direction constants, comparisons, polar coordinates, rotation, intersections, `vector_random_direction`, bezier
- `mat4.odin` — `mat4_translation`/`perspective` (infinite-far ok)/`ortho`/`rotate`, column-major/GL convention
- `slice.odin` — trim/squeeze/chunk, `move_in_slice*`, dedupe, mapped max/min, `sum/average/median/mode`, `sorted_slice(_stable)`
- `string.odin` — casing, folding variants, win1251 ↔ UTF-8 (`utf8_to_win1251_soft`), collapse/truncate, split helpers
- `time.odin` — 12h clock helpers, `is_weekend`, day duration, `sleep_until_hms`, calendar/months
- `conv.odin` — `bool_to_string`, range-checked `parse_decimal_*`, `format_float32/64`, hms and IPv4 formatters
- `bcd.odin` — BCD ↔ string/bytes conversions (`_be`/`_le`, `end`-nibble terminator, default `0xa`)
- `digit.odin` — decimal/hex digit predicates
- `natural_cmp.odin` — `natural_cmp`, allocation-free, linear-time natural sort for ASCII digit runs ("file2" < "file10"); digit runs beat non-digits and ties break on fewer leading zeros
- `semver.odin` — `compare_sem_ver`, `parse_sem_ver_string_for_sorting` (missing components = 0, non-digit prefixes sort lower)
- `strftime.odin` — `strftime`/`strftime_append` with rich conversions (`%z/%:z/%::z/%:::z`, ISO `%V`, `%j`, `%s`, `%N`, `%e/%-d/%_d/%0d`); timezone offsets have documented end-of-string quirks
- `rectangle.odin` — `Rectangle($T)` with half-open `contains_point`, `contains_rect`, `intersects`
- `circle.odin` — `Circle` geometry (boundaries inclusive — note the contrast with `Rectangle`)
- `triangle.odin` — `Triangle :: [3]Vector2f`, SAT intersection, winding-independent containment
- `ring_buffer.odin` — `Ring_Buffer($T)`, logical index 0 = oldest, overwrites oldest when full
- `fuzzy.odin` — `fuzzy_search` substring (exact = highest score) + subsequence scoring, descending quality results
- `map.odin` — sorted map keys/entries
- `nibble_array_builder.odin` — packed 2-nibbles-per-byte writer
- `file.odin` — `read_json_file`/`write_json_file` (pretty or compact), filename sanitization/windows-reserved checks, aligned reads, write-if-differs
- `yesno.odin` — `ask_yes_no(reader, writer, ...)`, loops on y/yes/n/no, EOF/empty → default
- `ranges.odin` — `Num_Range($T)`, in-place allocate-free `merge_num_ranges` vs allocating `merge_nums_to_ranges`

## Conventions

- Generic helpers use `$T`/`[$N]$E` polymorphism (see `wrap_with_offset`, vector generics).
- Returned strings/slices are caller-freed with the allocator they were created with.
- Geometry consistency: `Rectangle` uses half-open (right/bottom edge excluded) predicates but `Circle` is inclusive — preserve the asymmetry, tests depend on it.

## Testing

```bash
odin test utils     # from the repo root
```

- 13 test files (no single `utils_test.odin`): `array_math`, `bcd`, `fuzzy`, `math`, `natural_cmp`, `nibble_array_builder`, `ring_buffer`, `semver`, `slice`, `strftime`, `string`, `time`, `vector`.
- Benches are plain `@(test)` procs running ~100k iterations, so `odin test utils` is slower than the other packages — don't mistake weight for a hang.
- Run one subject: `odin test utils -define:ODIN_TEST_NAMES=utils.test_something` or with the exact proc name.