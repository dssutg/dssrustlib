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

All filesystem churn goes through the `FS` vtable (`Config.file.fs`). A zero
`FS` means the real OS filesystem (`OS_FS`); tests replace it with an
in-memory mock so rotation ordering, backup shifting, and deletion can be
asserted without touching the disk.

Thread safety: a `Logger` carries an internal `core:sync` mutex. `create`,
`log` (and the `debug`/`info`/`warn`/`error`/`fatal` wrappers), and `destroy`
serialize on it, so distinct threads may emit through the same logger safely.
`enabled` is a lock-free read-only severity check and is safe to call
concurrently while the logger exists. `on_line` runs while the mutex is held
and must not re-enter `log` on the same logger (the mutex is not reentrant);
`fatal_handler` runs after the mutex has been released.

Memory ownership: `create` borrows the configuration; strings inside it (log
file path) must outlive the logger. Every record is formatted into `msg` and a
`line` owned by the allocator passed to the call (default `context.allocator`)
and released before `log` returns; `on_line` receives a line valid only for
that call. The file offset is tracked incrementally, so no buffering or record
is kept between calls.
*/
package logger

import "base:runtime"
import "core:fmt"
import "core:mem"
import "core:os"
import "core:strings"
import "core:sync"
import "core:time"

// default_time_format is the printf-style template `format_timestamp` uses when
// `Config.time_format` is empty. Argument order (all passed positionally):
// 1 year int, 2 month u8, 3 day u8, 4 hour int, 5 minute int, 6 second int,
// 7 millisecond i64.
default_time_format :: "%04d-%02d-%02dT%02d:%02d:%02d.%03d"

// Level is the severity of a log record. A logger emits a record only when its
// Level is greater than or equal to the configured `Config.level`.
Level :: enum u8 {
	Debug,
	Info,
	Warn,
	Error,
	Fatal,
	// Off is not a real severity: it is used as a `Config.level` threshold to
	// silence the logger entirely (including Fatal records).
	Off,
}

// level_name returns the 5-character, space-padded name of `level` used in the
// `[LEVEL]` segment of a formatted line.
level_name :: proc(level: Level) -> string {
	switch level {
	case .Debug:
		return "DEBUG"
	case .Info:
		return "INFO "
	case .Warn:
		return "WARN "
	case .Error:
		return "ERROR"
	case .Fatal:
		return "FATAL"
	case .Off:
		return "OFF  "
	}
	unreachable()
}

// File_Config configures the file sink and its rotation policy.
File_Config :: struct {
	// path is the log file to write.
	//
	// A non-empty path enables the file sink. The file is opened in append
	// mode, so an existing log keeps its content and its current size counts
	// toward rotation.
	//
	// `path` is borrowed by the logger for its lifetime: the caller must keep
	// the string data alive.
	path:        string,
	// max_size is the file size in bytes at which rotation is triggered.
	// Rotation happens before a write that would push the file past this
	// limit; a value <= 0 disables rotation entirely.
	max_size:    i64,
	// max_backups is how many rotated backups are kept, named path.1
	// (freshest) through path.max_backups (oldest). A value <= 0 keeps no
	// backups: the active file is discarded on rotation.
	max_backups: int,
	// fs is the filesystem used for the file sink. A zero `FS` (all procedure
	// slots nil) selects the real OS filesystem (`OS_FS`); a populated one
	// (e.g. an in-memory mock in tests) receives all open/write/close/size/
	// rename/remove traffic through the user pointer.
	fs:          FS,
}

// Config is the full configuration of a logger.
Config :: struct {
	// level is the minimum severity that will be emitted. `.Off` disables
	// logging entirely (Fatal included).
	level:         Level,
	// timestamp controls the leading `[YYYY-MM-DDTHH:MM:SS.mmm]` segment
	// (UTC). The wall clock comes from `now`.
	timestamp:     bool,
	// level_tag controls the `[LEVEL]` segment.
	level_tag:     bool,
	// source controls the `[file.odin:42]` segment taken from the caller
	// location of the log call.
	source:        bool,
	// time_format is the printf-style template used to render the timestamp
	// segment. Empty (or `default_config`) selects `default_time_format`; see
	// its comment for the positional argument order.
	time_format:   string,
	// line_format overrides how a record is assembled into one line. It is a
	// template in which these markers are replaced with the corresponding bare
	// segment: `{ts}` (empty unless `timestamp`; the UTC time text),
	// `{level}` (empty unless `level_tag`; the padded severity name),
	// `{source}` (empty unless `source`; `file.odin:42`), and `{message}`.
	// The template supplies its own brackets/spacing/newlines; the result is
	// guaranteed to end in a newline. Empty (the default) selects the built-in
	// layout `[{ts}] [{level}] [{source}] {message}\n` with the enabled
	// segments as specified by the three booleans above.
	line_format:   string,
	// to_stderr mirrors every emitted line to `os.stderr`.
	to_stderr:     bool,
	// file enables and configures the file sink (see File_Config).
	file:          File_Config,
	// now is the clock used for timestamps (nil selects `time.now`). Tests
	// replace it with a fixed clock to make records deterministic.
	now:           proc() -> time.Time,
	// on_line, when non-nil, is invoked with every emitted line (including
	// its trailing newline). `line` is only valid for the duration of the
	// call. Tests use this to capture records without a file.
	on_line:       proc(line: string, user_data: rawptr),
	on_line_data:  rawptr,
	// fatal_handler is invoked with the raw message text after a `.Fatal`
	// record has been delivered to every sink. nil (default) panics with the
	// message; programs that must exit set `os.exit`. `msg` is only valid for
	// the duration of the call.
	fatal_handler: proc(msg: string),
}

// default_config returns the standard configuration: level `.Info`, timestamp
// and level tag enabled, default timestamp format, source disabled, stderr
// output on, no file sink, real clock, default Fatal panic handler.
default_config :: proc() -> Config {
	return Config {
		level = .Info,
		timestamp = true,
		level_tag = true,
		time_format = default_time_format,
		to_stderr = true,
	}
}

// Logger is a configured logger. It is created with `create` and must be
// released with `destroy` once done. A zero-valued Logger discards every
// record and is safe to use (nothing is emitted anywhere).
Logger :: struct {
	// mu serializes `create`, `log`, and `destroy` so distinct threads may
	// share one Logger. A zero-valued mutex is unlocked and usable.
	mu:        sync.Mutex,
	// config is the configuration `create` copied in.
	config:    Config,
	// file holds the open file sink state (all zeros when no file sink).
	file:      File_State,
	// rotations is the number of rotations this logger has performed.
	rotations: u64,
	// dropped counts the records suppressed by the configured level.
	dropped:   u64,
}

// File_State is the runtime state of the file sink.
File_State :: struct {
	// fs is the filesystem backing the file sink (never zero after `create`).
	fs:         FS,
	// handle is the open file handle (nil when closed).
	handle:     Handle,
	// size is the current tracked size in bytes of the active file.
	size:       i64,
	// open reports whether the file handle is open.
	open:       bool,
	// last_error is the most recent filesystem error from the file sink. When
	// a write or rotation fails, `open` becomes false and further records no
	// longer attempt file output.
	last_error: FS_Error,
}

// create configures `l` and, if `config.file.path` is non-empty, opens the log
// file in append mode. On failure the logger is still usable for its other
// sinks (stderr, on_line), but the file sink stays closed and `l.file.last_error`
// carries the reason; call `destroy` regardless.
create :: proc(l: ^Logger, config: Config) -> (err: FS_Error) {
	sync.mutex_lock(&l.mu)
	defer sync.mutex_unlock(&l.mu)

	l.config = config
	l.file = {}
	l.rotations = 0
	l.dropped = 0

	l.file.fs = config.file.fs
	if l.file.fs.open == nil {
		l.file.fs = OS_FS
	}

	if config.file.path != "" {
		return open_log_file(l)
	}
	return .None
}

// destroy closes the file sink (if open) and resets `l` to a zero Logger.
// It serializes with in-flight `log` calls on the same mutex.
destroy :: proc(l: ^Logger) {
	sync.mutex_lock(&l.mu)
	defer sync.mutex_unlock(&l.mu)

	close_log_file(l)
	l.config = {}
	l.file = {}
	l.rotations = 0
	l.dropped = 0
}

// enabled reports whether a record at `level` would be emitted. `.Off` levels
// (as the recorded severity) and a `.Off` threshold both yield false. It is a
// lock-free read of the configuration and is safe to call concurrently with
// logging; it needs no allocation.
enabled :: proc(l: ^Logger, level: Level) -> bool {
	return level != .Off && level >= l.config.level
}

// log formats a record at `level` and delivers it to every enabled sink.
// Records below `l.config.level` are dropped (and counted in `l.dropped`).
//
// `allocator` owns the formatted `msg` and `line` for the duration of this
// call; both are released (or passed along, see below) before `log` returns.
// The default `context.allocator` is fine; pass `context.temp_allocator` to
// scratch-allocate, or an arena for hot loops. `on_line` receives a `line` (and
// the Fatal handler the raw `msg`) owned by this allocator.
log :: proc(
	l: ^Logger,
	level: Level,
	format: string,
	args: ..any,
	allocator := context.allocator,
	loc := #caller_location,
) {
	if !enabled(l, level) {
		sync.mutex_lock(&l.mu)
		l.dropped += 1
		sync.mutex_unlock(&l.mu)
		return
	}

	sync.mutex_lock(&l.mu)

	msg := fmt.aprintf(format, ..args, allocator = allocator)
	line := format_line(l, level, msg, loc, allocator)

	if l.file.open {
		write_log_file(l, line, allocator)
	}

	if l.config.to_stderr {
		fmt.fprintf(os.stderr, "{}", line)
	}

	if l.config.on_line != nil {
		l.config.on_line(line, l.config.on_line_data)
	}

	delete(line, allocator)

	if level == .Fatal {
		// Grab the handler under the lock, then release before invoking it: a
		// custom handler may log again (or exit the process), and must not
		// self-deadlock on this non-reentrant mutex.
		fatal_handler := l.config.fatal_handler
		sync.mutex_unlock(&l.mu)
		if fatal_handler == nil {
			fatal_handler = default_fatal_handler
		}
		fatal_handler(msg)
		delete(msg, allocator)
	} else {
		sync.mutex_unlock(&l.mu)
		delete(msg, allocator)
	}
}

// debug logs a record at the Debug level.
debug :: proc(
	l: ^Logger,
	format: string,
	args: ..any,
	allocator := context.allocator,
	loc := #caller_location,
) {
	log(l, .Debug, format, ..args, allocator = allocator, loc = loc)
}

// info logs a record at the Info level.
info :: proc(
	l: ^Logger,
	format: string,
	args: ..any,
	allocator := context.allocator,
	loc := #caller_location,
) {
	log(l, .Info, format, ..args, allocator = allocator, loc = loc)
}

// warn logs a record at the Warn level.
warn :: proc(
	l: ^Logger,
	format: string,
	args: ..any,
	allocator := context.allocator,
	loc := #caller_location,
) {
	log(l, .Warn, format, ..args, allocator = allocator, loc = loc)
}

// error logs a record at the Error level.
error :: proc(
	l: ^Logger,
	format: string,
	args: ..any,
	allocator := context.allocator,
	loc := #caller_location,
) {
	log(l, .Error, format, ..args, allocator = allocator, loc = loc)
}

// fatal logs a record at the Fatal level and then invokes the configured
// fatal_handler (default: panic). Use a custom handler to exit the process
// instead of panicking.
fatal :: proc(
	l: ^Logger,
	format: string,
	args: ..any,
	allocator := context.allocator,
	loc := #caller_location,
) {
	log(l, .Fatal, format, ..args, allocator = allocator, loc = loc)
}

// default_fatal_handler is the fallback Fatal behavior: panic with the message.
@(private = "package")
default_fatal_handler :: proc(msg: string) {
	panic(msg)
}

// format_line renders a fully formatted line (with trailing newline) for a
// record. The result is owned by `allocator` (default `context.allocator`);
// the caller must delete it when done. The layout honors `Config.line_format`
// when set, otherwise the enabled segment booleans.
@(private = "package")
format_line :: proc(
	l: ^Logger,
	level: Level,
	msg: string,
	loc: runtime.Source_Code_Location,
	allocator := context.allocator,
) -> string {
	cfg := &l.config

	now := time.now()
	if cfg.now != nil {
		now = cfg.now()
	}

	ts_seg := segment_ts(cfg, now, allocator)
	defer drop_str(ts_seg, allocator)
	lvl_seg := segment_level(cfg, level)
	src_seg := segment_source(cfg, loc, allocator)
	defer drop_str(src_seg, allocator)

	if cfg.line_format != "" {
		return render_template(cfg.line_format, ts_seg, lvl_seg, src_seg, msg, allocator, true)
	}

	b := strings.builder_make(allocator)
	defer strings.builder_destroy(&b)
	if len(ts_seg) != 0 {
		strings.write_byte(&b, '[')
		strings.write_string(&b, ts_seg)
		strings.write_string(&b, "] ")
	}
	if len(lvl_seg) != 0 {
		strings.write_byte(&b, '[')
		strings.write_string(&b, lvl_seg)
		strings.write_string(&b, "] ")
	}
	if len(src_seg) != 0 {
		strings.write_byte(&b, '[')
		strings.write_string(&b, src_seg)
		strings.write_string(&b, "] ")
	}
	strings.write_string(&b, msg)
	strings.write_byte(&b, '\n')
	return strings.clone(strings.to_string(b), allocator)
}

// segment_ts returns the bare `YYYY-MM-DDTHH:MM:SS.mmm` text, or "" when the
// timestamp is disabled. Owned by `allocator`.
@(private = "package")
segment_ts :: proc(cfg: ^Config, now: time.Time, allocator: mem.Allocator) -> string {
	if !cfg.timestamp {
		return ""
	}
	return format_timestamp(now, cfg.time_format, allocator)
}

// segment_level returns the 5-character padded severity name, or "" when the
// level tag is disabled.
@(private = "package")
segment_level :: proc(cfg: ^Config, level: Level) -> string {
	if !cfg.level_tag {
		return ""
	}
	return level_name(level)
}

// segment_source returns the bare `file.odin:42` text, or "" when source
// tracking is disabled. Owned by `allocator`.
@(private = "package")
segment_source :: proc(
	cfg: ^Config,
	loc: runtime.Source_Code_Location,
	allocator: mem.Allocator,
) -> string {
	if !cfg.source {
		return ""
	}
	return fmt.aprintf("{}:{}", os.base(loc.file_path), loc.line, allocator = allocator)
}

// render_template substitutes `{ts}`, `{level}`, `{source}`, and `{message}`
// in `template` with the corresponding segments; any other text passes through
// verbatim. When `ensure_newline` is set the result is guaranteed to end in
// "\n". The result is owned by `allocator`.
@(private = "package")
render_template :: proc(
	template, ts, level, source, message: string,
	allocator: mem.Allocator,
	ensure_newline: bool,
) -> string {
	b := strings.builder_make(allocator)
	defer strings.builder_destroy(&b)

	i := 0
	for i < len(template) {
		if template[i] == '{' {
			closer := strings.index_byte(template[i:], '}')
			if closer >= 0 {
				token := template[i:i + closer + 1]
				if seg, ok := template_segment(token, ts, level, source, message); ok {
					strings.write_string(&b, seg)
					i += closer + 1
					continue
				}
			}
		}
		strings.write_string(&b, template[i:i + 1])
		i += 1
	}

	if ensure_newline && !strings.has_suffix(strings.to_string(b), "\n") {
		strings.write_byte(&b, '\n')
	}
	return strings.clone(strings.to_string(b), allocator)
}

// template_segment maps a single `{...}` marker to its segment.
@(private = "package")
template_segment :: proc(token, ts, level, source, message: string) -> (string, bool) {
	switch token {
	case "{ts}":
		return ts, true
	case "{level}":
		return level, true
	case "{source}":
		return source, true
	case "{message}":
		return message, true
	}
	return "", false
}

// format_timestamp renders `t` (UTC) using the printf-style `format` template
// (empty selects `default_time_format`) with the positional argument order
// documented on `default_time_format`. The result is owned by `allocator`
// (default `context.allocator`); the caller must delete it when done.
@(private = "package")
format_timestamp :: proc(
	t: time.Time,
	format: string = "",
	allocator := context.allocator,
) -> string {
	dt, ok := time.time_to_datetime(t)
	if !ok {
		return strings.clone("1970-01-01T00:00:00.000", allocator)
	}
	f := format
	if f == "" {
		f = default_time_format
	}
	return fmt.aprintf(
		f,
		dt.year,
		dt.month,
		dt.day,
		dt.hour,
		dt.minute,
		dt.second,
		dt.nano / 1_000_000,
		allocator = allocator,
	)
}

// drop_str releases a segment string allocated with `allocator`, skipping the
// empty strings that mark a disabled segment.
@(private = "package")
drop_str :: proc(s: string, allocator: mem.Allocator) {
	if len(s) != 0 {
		delete(s, allocator)
	}
}
