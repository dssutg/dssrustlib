# AGENTS.md

## What this is

Strips `//` line and `/* */` block comments from JSON (JSONC) before handing it to `core:encoding/json`. `package jsonc` with three public procs and a small byte-by-byte state machine (`Flag` bit_set), no allocation beyond the returned string and json's own.

## File layout

- `jsonc.odin` — everything (`sanitize`, `unmarshal`, `has_comment_runes`, private `Flag`/`error_from_unmarshal`)
- `jsonc_test.odin` — tests

## Type quirks

- `sanitize(data, allocator) -> (string, Error)` fast-paths to `strings.clone` when `has_comment_runes` is false. The returned string is caller-freed.
- `Error :: union {Invalid_UTF8_Error, json.Error, json.Unmarshal_Data_Error, json.Unsupported_Type_Error}`.
- `unmarshal` only checks UTF-8 validity when comment runes are actually present; pure JSON goes straight to `json.unmarshal`.
- `has_comment_runes` is a cheap heuristic (looks for `//` or `/*`) and is knowingly a **false positive** on strings like `{"url": "//"}` — that's fine, `sanitize` still yields it unchanged via the state machine.
- The escape-aware state machine is the whole correctness story: `\\` sets `.check_next` so an escaped `"` or escaped `/`/`*` is not mistaken for a comment/string boundary. If you touch the scanner, re-run the string-injection tests (`//` and `*/` inside strings must survive).

## Testing

```bash
odin test jsonc     # from the repo root
```

- 9 tests: line comments, block comments, comment-runes inside strings preserved, invalid UTF-8 error, `has_comment_runes` heuristic, unmarshal into a struct, parse-error propagation, and clean JSON passthrough.
- Leak `WARN`s on the sanitized string appear under the nightly Odin tracker but do not fail tests.