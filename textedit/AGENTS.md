# AGENTS.md

## What this is

**An Odin package** — run `odin test textedit` from the repository root; typecheck-only is `odin check textedit -no-entry-point` (a `textedit` binary has no `main`).

`textedit/` is a port of the single-header C widget `stb_textedit.h`: caret, selection, insert/overwrite, mouse hit-testing, word and line motion, and a bounded undo history. The port is self-contained — it was written against stb 1.14, which is no longer vendored here, and nothing in it is generated.

## File layout

- `textedit.odin` — the port. Public entry points: `init_state` / `clear_state` / `destroy_state`, `has_selection`, `sort_selection`, and the input handlers `key`, `input_char`, `click`, `drag`, `paste`, `cut`. Everything else is `@(private)`.
- `buffer.odin` — `Buffer`, a ready-made `Backend` for callers that do not have their own text storage, plus `init`, `set_text`, `text`, `destroy` and the `Buffer` backend slots.
- `textedit_test.odin` — tests: one test per behaviour group plus two seeded random-edit property tests.

## API shape

- `Backend` is the seam. It is the C's `STB_TEXTEDIT_STRING` plus the `STB_TEXTEDIT_*` macros as a vtable: `length`, `char_at`, `char_width`, `layout_row`, `delete_chars`, `insert_chars`, and the optional `is_space` / `move_word_left` / `move_word_right`. `user` is an opaque pointer passed back to every slot, so a `Backend` is a type-erased view of any object.
- Positions are **character indices, not byte offsets**, and half-open: the caret at index `i` sits before character `i`.
- `State` holds the caret, the selection, insert mode, the page size and the undo buffers. It does **not** own the text.
- `undo_point` / `redo_point` are the two history cursors. A `redo_point` (or `redo_char_point`) equal to the buffer length means *no redo* — that is stb's convention and `clear_state` sets it that way, so a fresh state has `redo_point == len(records)`, not 0.
- `insert_mode` is per-`State`, not global. Copy it in and out of your app state to share one mode across widgets.

## Behaviour contract

These are the parts where the port deliberately reproduces stb rather than what a reader might expect. Changing one of them is a behaviour change, not a cleanup.

- **Undo and redo do not restore the caret.** Both set it to `record.pos + record.insert_length` of the record they just applied. That is not where the caret was before the edit, and it is not the start of the inserted text either. The property tests assert this rule directly.
- **Undo and redo do not touch `select_start` / `select_end`.** Only a selection-manipulating operation updates them, so after a caret-only edit they can legitimately point past the end of the text. Do not treat "the selection is in range" as an invariant.
- **One record per primitive edit.** A keystroke that replaces a selection writes two records (the deletion, then the insertion), so it takes two undos. The intermediate state is not observable from outside.
- **A refused edit still changes the text.** `insert_chars` returning false leaves the characters it could not store in place; the user undoes back out. `paste` refuses only when the insertion is refused, and it still records the deletion it made first.
- **An edit that cannot be recorded empties the history.** `create_undo_record` returns nil when the edit needs more character storage than the whole buffer could ever hold, and resets `undo_point` to 0, because the surviving records' stored characters interleave with the rejected edit's.
- **A record can name characters the text no longer has, and undo/redo do not read them.** stb stores the characters an edit is about to delete without checking that they are still there, so a client that replaced the text behind the editor's back (which `Buffer.runes` allows) makes undo and redo read past the end of the text. The port bails on storing in that case, exactly as it does when the undo character buffer has no room: the edit still happens, the record it leaves behind just cannot put the characters back. The `delete_chars` call itself is still made, since the record's range can legitimately run past the end.
- **`discard_redo` trades the oldest redo record, and stb's version of it overflows.** stb memmoves `UNDOSTATECOUNT - redo_point` records to `undo_rec + redo_point + 1`, which writes one element past the array. The port moves one record fewer, which shifts exactly the same real records and stays in bounds. `move_chars` likewise clamps instead of trusting the fixed-capacity count stb passes to its memmoves.
- **`text()` returns a caller-owned string.** It allocates with the buffer's allocator; free it with `delete_string(s, b.allocator)`. It uses a stack-local `strings.Builder` and clones before destroying it, because `strings.to_string` on a `Builder` aliases the builder's buffer.
- **`buffer_delete_chars` reallocates.** It copies into a right-sized slice and frees the old one rather than reslicing, because `delete` on a slice frees `len` elements — a buffer whose length was trimmed would be handed back to the allocator with a size it was never allocated with.
- **Layout is the client's job.** The C has `STB_TEXTEDIT_LAYOUTROW` as a macro; here it is `Backend.layout_row`. The package only walks rows and accumulates `Row.baseline_y_delta`. A pointer below the last row lands at the end of the text, as in stb — the row walk gives up rather than walking back — and in a `single_line` state `Up` / `Down` become `Left` / `Right` — paged movement is left alone, since there is only one row to page through.

## Tests

- `core:testing` with `@(test)`, in `package textedit` (never a `_test` package). Helpers are `@(private)`.
- Every test drives the `Fixture` (`buf` + `st` + `edit`) built by `setup` and released by `teardown`, both `defer`red. Metrics are fixed at 10px per character and 20px per row, so expected positions are round numbers.
- `setup` takes `context.allocator`, which `core:testing` replaces with a tracking allocator, so a leak shows up as a `WARN`. The suite is currently warning-free: anything returned by `text()` is freed through `delete_string`, and `paste_str` owns the temporary rune slice it builds for `paste`.
- `expect_text`, `expect_caret`, `expect_pos` and friends check one aspect each. `expect_caret` also asserts there is no selection — do not use it where stale selection endpoints are expected.
- Two tests change the text behind the editor's back with `set_text(&f.buf, ...)` on purpose: that is how a client that replaced its document leaves a record naming characters that are gone, which is the only way to reach the guard in `undo` / `redo`.
- The two property tests use a seeded xoshiro-style `Random` in the file, not `core:testing`'s seed, so they are deterministic. `test_random_edit_script_undoes_exactly` undoes and redoes each step on its own; `test_random_edit_script_undoes_the_whole_history` lets a short run pile up and then walks the whole history. The deep run is deliberately short (`DEEP_STEPS`) so that nothing is discarded: once stb drops the oldest record, the state it started from is gone and there is nothing left to compare against.
- `Snap` snapshots hold the text in a fixed rune array (`MAX_SNAP_CHARS`) rather than a string, so taking one cannot allocate and cannot leak. A step asserts the buffer still fits before comparing.

## Odin notes for this package

- `~` is bitwise NOT, not boolean negation. Insert-mode toggling is `!state.insert_mode`.
- Procedure parameters are immutable, so clamping a count means a new local (`n := min(count, ...)`).
- `copy` is memmove-safe, which is what `move_chars` relies on.
- Test failures print strings raw, so a message containing `\n` spans lines and looks truncated when filtered through `grep`. Use `%q` in diagnostics for text that may contain newlines.
