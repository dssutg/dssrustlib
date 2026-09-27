# AGENTS.md

## What this is

A configurable leveled logger (Debug/Info/Warn/Error/Fatal) with optional file output, size-based log rotation, and a mockable filesystem seam. Replaces an earlier SDL-coupled logger (`vendor:sdl3` + `package utils` imports) that did not compile; this version is pure `core:*`/`base:*` and compiles with `odin check logger -no-entry-point`.

## File layout

- `logger.odin` — public API: `Level`, `File_Config`, `Config`, `default_config`, `default_time_format`, `Logger`, `File_State`, `create`/`destroy`, `enabled`, `log`, `debug`/`info`/`warn`/`error`/`fatal`, `level_name`, `format_line`/`format_timestamp` (and the package-private segment/render helpers)
- `fs.odin` — the `FS` vtable (`user`, open/write/close/size/rename/remove), `Handle`, `FS_Error`, `OS_FS` (real filesystem), `map_os_error`
- `file.odin` — package-private file sink: `open_log_file`, `close_log_file`, `write_log_file`, `rotate_log_file`
- `logger_test.odin` — core behavior tests
- `rotation_test.odin` — `Mock_FS` in-memory filesystem + rotation tests

## API quirks

- Instance-based: `l: Logger; create(&l, cfg)` then `info(&l, "...")`; `destroy(&l)` closes the file sink and resets state. A zero-valued `Logger` is safe to call (emits to nothing). **Thread-safe**: `Logger` carries a `core:sync` mutex; `create`, `log` (and the level wrappers), and `destroy` serialize on it, so distinct threads may share one logger. `enabled` is lock-free/read-only. `on_line` runs *under* the mutex (must not re-enter `log`); the fatal handler runs *after* it is released. Do not copy a `Logger` by value (the mutex is not copyable).
- `Config.level` is the threshold; records below it are dropped and counted in `l.dropped`. `.Off` silences **everything including Fatal** (the fatal handler is not invoked on `.Off`).
- Emitted records go to sinks in this order: file sink (rotation here) → `os.stderr` (`to_stderr`) → `on_line` callback. A `.Fatal` record additionally invokes `config.fatal_handler` with the raw message after sinks; nil default panics. The panic path is untested — this compiler has no `recover`; it is covered structurally in `logger.odin`.
- `create` **borrows** `config.file.path` — the caller must keep the string alive for the logger's lifetime. Record memory (formatted `msg`, `line`, and rotation temp names) is owned by the allocator passed to the call — **default `context.allocator`** — and is released before `log` returns. `on_line` receives a line valid only for the call; the Fatal handler receives a `msg` that is deleted after the handler returns. To scratch-allocate per call, pass `context.temp_allocator` (and hold your own temp guard over the logging region); for hot loops pass an arena you reset. This replaces the old implicit `DEFAULT_TEMP_ALLOCATOR_TEMP_GUARD()` scratch: nothing is left live on *any* allocator after a call (asserted by `test_log_with_explicit_allocator`). `format_line`/`format_timestamp` return allocator-owned strings the caller must `delete`.
- `enableder` severity check is `level != .Off && level >= config.level` (a record logged at `.Off` never emits).
- Formatting: the built-in layout is `[{ts}] [{level}] [{source}] {message}\n`, each segment gated by the `timestamp`/`level_tag`/`source` booleans, `ts` rendered by `format_timestamp` from `config.time_format` (default `default_time_format`, UTC `%04d-%02d-%02dT%02d:%02d:%02d.%03d`, clock from `config.now`, default `time.now`). Setting `config.line_format` overrides the layout with a template where the **bare** markers `{ts}`, `{level}`, `{source}`, `{message}` are replaced (the template supplies its own brackets/spacing; a trailing newline is added). `time_format` is a printf template; `default_time_format` documents the exact positional arg order (year, month, day, hour, minute, second, millisecond).
- **Rotation semantics** (only when `file.max_size > 0` AND current `st.size > 0`): before a write that would push the file past `max_size`, the active file is closed, then `max_backups <= 0` → the active file is removed (no backup); `max_backups >= 1` → remove `path.max_backups` (oldest), shift `path.(N-1)`→`path.N` down to `path.1`→`path.2`, then `path`→`path.1`, reopen fresh, `l.rotations += 1`. `.Not_Found` on intermediates is expected and ignored; any other error aborts rotation, leaves the file sink closed, sets `l.file.last_error`, and future records skip the file sink. Because rotation never triggers on an empty/absent file, a single oversized record is written in full and only rotates on the *following* record.
- Files open in **append** mode and `st.size` is seeded from the existing file, so resumed logs rotate based on total content. A short write (n != len(line)) is treated as a failure.
- **`fs.odin` quirk**: `Handle :: distinct rawptr`; `OS_FS.open` returns `Handle(f)` — converting back is `(^os.File)(rawptr(h))`. `map_os_error` maps `os.General_Error.Not_Exist`→`.Not_Found`, `io.Error.Permission_Denied`→`.Permission_Denied`, else `.Unknown` via `#partial switch`. `create` swaps a zero `FS` for `OS_FS`.
- The `Mock_FS` in `rotation_test.odin` is the reference contract for `FS` and the rotation unit tests: it records every call verbatim in `m.ops` (e.g. `rename app.log -> app.log.1`, `write app.log (5 bytes)`), appends on open, names backups `path.1` (freshest)..`path.N`, and owns/frees every buffer, key string, op string and handle. Handles are `index+1` into `m.handles`.

## Testing

```bash
odin test logger    # from the repo root
odin check logger -no-entry-point
```

- 23 tests. Core tests capture lines through `Config.on_line` (recorder with a package-global fixed `time` because this compiler has **no closure capture** — don't "fix" tests to use closures). Fatal-handler capture uses package-global flags for the same reason; `capture_fatal_message` **clones** its argument because `log` deletes `msg` after the handler returns.
- Thread safety is exercised by `test_concurrent_threads_share_logger`: 8 OS threads emit 40 records each through one `Logger` (payload passed via `thread.Thread.data`/`user_index`, never closures); the recorder appends are serialized by the logger's mutex. Allocator plumbing by `test_log_with_explicit_allocator` (a `mem.Tracking_Allocator` passed as `allocator` must be drained after every call). Format configurability by `test_custom_time_format` and `test_custom_line_format`.
- Rotation tests use `Mock_FS`. Reminder: backup content after the canonical 7×5-byte sequence with `max_size=12` is `app.log="GGGG\n"`, `.1="EEEE\nFFFF\n"`, `.2="CCCC\nDDDD\n"`, `.3="AAAA\nBBBB\n"` (for `max_backups=3`; `.2` drops to `"CCCC\nDDDD\n"` again for `max_backups=2`) — `.NN` preserves *each* rotated chunk, the `.1` chunk is the most recent two messages.
- `test_rotation_leak_check` and `test_create_destroy_tracking_leaks` use `mem.Tracking_Allocator` (repo convention) to assert zero live allocations and zero bad frees — these two are the *authoritative* clean-teardown checks.
- `test_real_fs_rotation_roundtrip` exercises the real `OS_FS` against `os.temp_directory`, asserting append-resume + on-disk rename/shift, then removes `dssodinlib_logger_rotation_test.log[.1|.2]` (see `cleanup_real_paths`) so `git status` stays clean.
- `i64` note: rotation math compares `st.size + i64(len(line)) > max_size`; test messages are 5 bytes with `\n`. When adjusting tests remember the mock reports write sizes in bytes *including* the trailing newline.
- The runner may emit benign `bad free`/WARN lines against `mock_destroy` on non-leak-checked rotation tests; this is a known artifact of this nightly's tracking runner (also seen on `i18n`, `jsonc`) and WARNs do not fail tests.
- Known pre-existing repo failure not caused here: `odin test rect_pack` fails `test_allocator_respected` at HEAD (`4942315`).