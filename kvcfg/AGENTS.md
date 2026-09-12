# AGENTS.md

## What this is

Parser/serializer for the kv-format (`key = value` lines, `#` comments) under `package kvcfg`. The canonical use case is localization-string files, served by `parse_to_map`. Only `core:strings` / `core:slice` imports.

## File layout

- `kvcfg.odin` — types + `parse_to_map`, `parse_with_callback`
- `marshal.odin` — `marshal_string_map`
- `kvcfg_test.odin` — tests

## Format rules (keep in sync with `parse_with_callback`)

- One `key = value` pair per line; leading/trailing spaces and spaces around `=` are trimmed. Only the **first** `=` splits a line, so `=` inside a value is legal.
- Blank lines ignored. Comments start with `#` and can only stand **alone** on a line (the parser only checks `has_prefix(line, "#")` after trimming — a `#` mid-line is part of the value).

## Type quirks

- `Error :: union($E: typeid)` is polymorphic: parse failures are `ParseError{msg, line_no}`, user-dispatched failures are `HandlerError(E){msg, line_no}`. Because of this, `parse_to_map` is typed `Error(int)` — the handler returns 0 for "ok".
- `parse_with_callback(data, $E, handle_pair, user_data)` stops at the first non-zero handler return and reports the 1-based `line_no` of the offending line.
- **Borrowing:** keys and values passed to the handler, and all map keys/values from `parse_to_map`, are slices into the input `data`. The caller must keep `data` alive for as long as the map is used, and `delete` the map after.
- `marshal_string_map` sorts keys lexicographically via `core:slice.sort` and returns caller-freed `[]byte`.

## Testing

```bash
odin test kvcfg     # from the repo root
```

- 10 tests: basic parse, `=`-in-value, whitespace trimming, missing-equals error at `line_no == 2`, custom `MyError` via callback, empty data, duplicate-key overwrite (map semantics — last wins), marshal sort order, and a marshal→parse roundtrip.