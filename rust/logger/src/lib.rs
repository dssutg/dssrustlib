// (Rust port of logger.odin/package logger; Odin-name allows at the crate
// root, ownership notes inline in the module docs below.)
#![allow(non_camel_case_types, non_upper_case_globals)]
/*
Package logger is a configurable leveled logger with optional file output,
size-based rotation, and a mockable filesystem seam.

Design notes
------------

Each log record carries one of the severities Debug, Info, Warn, Error, Fatal.
A record is emitted only when its level is at least the configured threshold
(`Config.level`); `.Off`, the highest level, silences everything including
Fatal. Every emitted record is formatted into a single line and delivered to
whichever sinks are enabled, in this order:

  1. the file sink, if `Config.file.path` is non-empty (rotation happens here),
  2. `os.stderr`, if `Config.to_stderr` is set,
  3. the optional `Config.on_line` callback (useful for tests and custom sinks).

A Fatal record additionally invokes `Config.fatal_handler` (default: `panic`)
with the raw message text, after the line has been delivered to all sinks.

`Config.now` injects the clock used for timestamps (default `time.now`), so
tests can log with a fixed wall-clock. Timestamps are UTC. The timestamp text
comes from `Config.time_format` (a printf-style template; empty means
`default_time_format`) and the whole line layout from `Config.line_format` (a
`{ts}`/`{level}`/`{source}`/`{message}` marker template; empty means the
classic `[ts] [LEVEL] [source] message` layout driven by the `timestamp`,
`level_tag`, and `source` booleans).

Rotation is size-based: the active file is renamed to `path.1` once
`Config.file.max_size` would be exceeded, previous backups shift up (`.1` is
the freshest backup, `.N` the oldest), and the oldest backup beyond
`Config.file.max_backups` is removed before the active file is reopened fresh.
Rotation never triggers on an empty file, so a single oversized record is
written in full and rotation only happens on the following record.

All filesystem churn goes through the `FS` interface (`Config.file.fs`). A
`None` FS means the real OS filesystem (`OS_FS`); tests replace it with an
in-memory mock so rotation ordering, backup shifting, and deletion can be
asserted without touching the disk.

Thread safety: a `Logger` carries an internal mutex (`std::sync::Mutex`,
standing in for Odin's `core:sync` mutex). `create`, `log` (and the
`debug`/`info`/`warn`/`error`/`fatal` wrappers), and `destroy` serialize on it,
so distinct threads may emit through the same logger safely. `enabled` is a
severity check on the shared state and is safe to call concurrently while the
logger exists (in Odin it is an explicitly lock-free read; here the same
immutable-after-create guarantee comes from locking the state mutex for the
brief read). `on_line` runs while the mutex is held and must not re-enter
`log` on the same logger (the mutex is not reentrant); `fatal_handler` runs
after the mutex has been released.

Memory ownership: `create` copies the configuration into the logger. In the
Odin original every record was formatted into allocator-owned `msg`/`line`
scratch released before `log` returned; Rust owns those strings by value, so
the same no-scratch-leaks property holds by construction (the Odin tests that
assert drain-empty allocators keep their behavioral sequences; the allocator
count assertions are dropped).
*/

pub mod file;
pub mod fs;
pub mod logger;
pub mod time;

#[cfg(test)]
mod logger_test;
#[cfg(test)]
mod rotation_test;

pub use fs::*;
pub use logger::*;
pub use time::*;
