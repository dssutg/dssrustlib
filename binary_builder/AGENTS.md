# AGENTS.md

## What this is

A growable byte buffer for serializing binary game resources (headers, strings, LE integers, raw structs) and writing the result to a file. Extracted from the author's game project; renamed from `package game` to `package binary_builder`.

## File layout

- `binary_builder.odin` — everything (with full doc comments on every public symbol)
- `binary_builder_test.odin` — tests

## API quirks

- Core type is `Binary_Builder { data: [dynamic]byte }`. The dynamic array stores the allocator it was made with, so `binary_builder_destroy` (`delete(b.data)`) pairs correctly even when created with a non-default allocator (e.g. an arena). `b^ = {}` afterwards zeroes the struct.
- `create` / `create_with_header` take `allocator := context.allocator`. `create_with_header(^$T) where type_is_struct` appends the raw struct bytes first, so the struct **must have `[packed]`/compatible layout** or documented size if you rely on byte offsets.
- Every append/reserve proc returns the byte **offset *before*** the write (`len(b.data)` before mutation).
- `append_string` appends raw bytes with **no** terminator; use `append_string_with_nil` for NUL-terminated strings. The same pair exists for `cstring` (`append_cstring` / `append_cstring_with_nil`): the source is scanned up to its existing NUL and the `_with_nil` variant emits a trailing NUL. `copy_cstring_at` is the in-place copy variant.
- `append_bytes` (raw `[]byte`) and `append_slice` (any element type, via `slice.to_bytes`) are the generic appenders; `append_slice` is the append-side mirror of `reserve_slice`. `append_string` is not `append_bytes` of a string — the raw appenders don't take strings.
- `append_u32le` / `append_u64le` take `u32le`/`u64le` types (defined in `core:endian`), NOT `u32`/`u64` — transmuting those gives host-endian bytes. Same marker-type convention extends to the other widths: `append_u16le`/`append_i16le`/`append_i32le`/`append_i64le`/`append_f32le`/`append_f64le`, plus single-byte `append_u8`/`append_i8` (endianness-free) and `append_bool` (1 byte, `1`/`0`).
- `copy_slice_at` uses `copy()`, so it **truncates silently** if `offset + len(bytes)` exceeds the current length — caller must have reserved enough room first. `copy_string_at` is the string variant (also `copy()`, same truncation caveat), `copy_cstring_at` the cstring variant.
- `clear` truncates to length 0 via `resize`, **keeping** the backing buffer and its allocator (use `destroy` to free); a builder is reusable after `clear`.
- Newly reserved bytes are zeroed (`resize` on a dynamic array zero-inits).
- `write_to_file` default `perm := os.Permissions_Read_All + {.Write_User}`.

## Testing

```bash
odin test binary_builder    # from the repo root
odin check binary_builder -no-entry-point
```

- 17 self-contained tests: empty create/destroy (with `mem.Tracking_Allocator` leak check, per repo convention), string appends + offsets, NUL-terminated strings, cstring appends (incl. stop-at-NUL and copy variants), LE integer byte layouts (all widths, signed + unsigned), f32le/f64le layouts, bool appends, raw-struct append + `create_with_header`, reserved-bytes are zeroed, `reserve_slice`, `copy_slice_at` (incl. truncation), `append_bytes`/`append_slice`, `copy_string_at`, `clear`/reuse, and round-trip `write_to_file` → `read_entire_file`. The file test writes to the OS temp dir and removes it, so `git status` stays clean.
- Struct tests compare against `mem.any_to_bytes`, so they pass regardless of host endianness.