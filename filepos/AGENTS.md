# AGENTS.md

## What this is

Maps a byte offset into a byte buffer to a human-readable `LinePosition` for parser error messages. Tiny, single-purpose package (`package filepos`): one public type and one public proc, plus `core:bytes` as the only import.

## File layout

- `filepos.odin` — everything
- `filepos_test.odin` — tests

## Type quirks

- `LinePosition { byte_offset, line_number, column, line }`: `byte_offset` is 0-based, `line_number` is 1-based, `column` is the byte offset **within** the line (0-based), and `line` is the full line content **borrowed from** the input data — no allocation, so `line` must not outlive `data`.
- Out-of-range offsets are clamped to `[0, len(data) - 1]` rather than erroring.
- Edge case to keep in mind: **empty** `data` returns `{line_number = 1, column = 1, line = ""}` — note `column` is 1 here, not 0.
- Newlines are counted as `\n` bytes; a position exactly on a `\n` sits at the end of the line above it (column counting stops at the line start scan, the `\n` itself is the line terminator).

## Testing

```bash
odin test filepos    # from the repo root
```

- 6 self-contained tests: empty data, first/second line, offset-at-newline, out-of-range clamp, and last-line-without-trailing-newline.
- No allocator/leak concerns — the package never allocates.