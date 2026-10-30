use crate::file::{close_log_file, open_log_file, write_log_file};
use crate::fs::*;
use crate::time::*;
use std::sync::Arc;

#[allow(unused_imports)]
use crate::fs::{Fs_Ref, Handle, FS, OS_FS};

// default_time_format is the printf-style template `format_timestamp` uses when
// `Config.time_format` is empty. Argument order (all passed positionally):
// 1 year int, 2 month u8, 3 day u8, 4 hour int, 5 minute int, 6 second int,
// 7 millisecond i64.
pub const default_time_format: &str = "%04d-%02d-%02dT%02d:%02d:%02d.%03d";

// Level is the severity of a log record. A logger emits a record only when its
// Level is greater than or equal to the configured `Config.level`.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub enum Level {
    #[default]
    Debug = 0,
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
pub fn level_name(level: Level) -> &'static str {
    match level {
        Level::Debug => "DEBUG",
        Level::Info => "INFO ",
        Level::Warn => "WARN ",
        Level::Error => "ERROR",
        Level::Fatal => "FATAL",
        Level::Off => "OFF  ",
    }
}

// File_Config configures the file sink and its rotation policy.
#[derive(Clone, Default)]
pub struct File_Config {
    // path is the log file to write.
    //
    // A non-empty path enables the file sink. The file is opened in append
    // mode, so an existing log keeps its content and its current size counts
    // toward rotation.
    //
    // In the Odin original `path` was borrowed by the logger for its lifetime
    // (the caller had to keep the string alive); the Rust Config owns a copy.
    pub path: String,
    // max_size is the file size in bytes at which rotation is triggered.
    // Rotation happens before a write that would push the file past this
    // limit; a value <= 0 disables rotation entirely.
    pub max_size: i64,
    // max_backups is how many rotated backups are kept, named path.1
    // (freshest) through path.max_backups (oldest). A value <= 0 keeps no
    // backups: the active file is discarded on rotation.
    pub max_backups: isize,
    // fs is the filesystem used for the file sink. `None` (Odin: a zero `FS`
    // with all procedure slots nil) selects the real OS filesystem (`OS_FS`);
    // a populated one (e.g. an in-memory mock in tests) receives all
    // open/write/close/size/rename/remove traffic.
    pub fs: Option<Fs_Ref>,
}

// Config is the full configuration of a logger.
#[derive(Clone, Default)]
pub struct Config {
    // level is the minimum severity that will be emitted. `.Off` disables
    // logging entirely (Fatal included).
    pub level: Level,
    // timestamp controls the leading `[YYYY-MM-DDTHH:MM:SS.mmm]` segment
    // (UTC). The wall clock comes from `now`.
    pub timestamp: bool,
    // level_tag controls the `[LEVEL]` segment.
    pub level_tag: bool,
    // source controls the `[file.odin:42]` segment taken from the caller
    // location of the log call.
    pub source: bool,
    // time_format is the printf-style template used to render the timestamp
    // segment. Empty (or `default_config`) selects `default_time_format`; see
    // its comment for the positional argument order.
    pub time_format: String,
    // line_format overrides how a record is assembled into one line. It is a
    // template in which these markers are replaced with the corresponding bare
    // segment: `{ts}` (empty unless `timestamp`; the UTC time text),
    // `{level}` (empty unless `level_tag`; the padded severity name),
    // `{source}` (empty unless `source`; `file.rs:42`), and `{message}`.
    // The template supplies its own brackets/spacing/newlines; the result is
    // guaranteed to end in a newline. Empty (the default) selects the built-in
    // layout `[{ts}] [{level}] [{source}] {message}\n` with the enabled
    // segments as specified by the three booleans above.
    pub line_format: String,
    // to_stderr mirrors every emitted line to stderr.
    pub to_stderr: bool,
    // file enables and configures the file sink (see File_Config).
    pub file: File_Config,
    // now is the clock used for timestamps (None selects `now()` from the
    // time module). Tests replace it with a fixed clock to make records
    // deterministic.
    pub now: Option<Now_Fn>,
    // on_line, when present, is invoked with every emitted line (including
    // its trailing newline). Tests use this to capture records without a
    // file. (Odin separated `on_line` and `on_line_data`; in Rust the closure
    // captures its own data.)
    pub on_line: Option<On_Line_Fn>,
    // fatal_handler is invoked with the raw message text after a `.Fatal`
    // record has been delivered to every sink. None (default) panics with the
    // message; programs that must exit set an exiting handler. The message is
    // only valid for the duration of the call.
    pub fatal_handler: Option<Arc<dyn Fn(&str) + Send + Sync>>,
}

pub type Now_Fn = Arc<dyn Fn() -> Time + Send + Sync>;
pub type On_Line_Fn = Arc<dyn Fn(&str) + Send + Sync>;

// default_config returns the standard configuration: level `.Info`, timestamp
// and level tag enabled, default timestamp format, source disabled, stderr
// output on, no file sink, real clock, default Fatal panic handler.
pub fn default_config() -> Config {
    Config {
        level: Level::Info,
        timestamp: true,
        level_tag: true,
        time_format: default_time_format.to_string(),
        to_stderr: true,
        ..Config::default()
    }
}

// Thread-safe mutable state. Odin's Logger carried the `sync.Mutex` inline
// alongside the config/state fields; Rust holds the whole interior behind
// `std::sync::Mutex` for the same serialization guarantees (`create`, `log`
// and the level wrappers, and `destroy` serialize on it; `enabled` reads
// through the same lock — see its port note).

// Logger is a configured logger. It is created with `create` and must be
// released with `destroy` once done. A zero-valued (default) Logger discards
// every record and is safe to use (nothing is emitted anywhere).
//
// A `Logger` may be shared across threads (`&Logger` is `Sync`); it must not
// be copied by value (its mutex is not copyable).
pub struct Logger {
    // mu serializes `create`, `log`, and `destroy` so distinct threads may
    // share one Logger. A default-valued mutex is unlocked and usable.
    pub mu: std::sync::Mutex<Log_Inner>,
}

// The state Odin's Logger struct carried inline (config, file, counters).
pub struct Log_Inner {
    // config is the configuration `create` copied in.
    pub config: Config,
    // file holds the open file sink state (all zeros when no file sink).
    pub file: File_State,
    // rotations is the number of rotations this logger has performed.
    pub rotations: u64,
    // dropped counts the records suppressed by the configured level.
    pub dropped: u64,
}

impl Default for Log_Inner {
    fn default() -> Self {
        Log_Inner {
            config: Config::default(),
            file: File_State::default(),
            rotations: 0,
            dropped: 0,
        }
    }
}

impl Default for Logger {
    fn default() -> Self {
        Logger {
            mu: std::sync::Mutex::new(Log_Inner::default()),
        }
    }
}

// File_State is the runtime state of the file sink.
#[derive(Default)]
pub struct File_State {
    // fs is the filesystem backing the file sink (never None after `create`).
    // (Odin's File_State kept the vtable inline; the Option mirrors the
    // zero-until-create initialization.)
    pub fs: Option<Fs_Ref>,
    // handle is the open file handle (nil when closed).
    pub handle: Handle,
    // size is the current tracked size in bytes of the active file.
    pub size: i64,
    // open reports whether the file handle is open.
    pub open: bool,
    // last_error is the most recent filesystem error from the file sink. When
    // a write or rotation fails, `open` becomes false and further records no
    // longer attempt file output.
    pub last_error: FS_Error,
}

// The Rust-land `#caller_location`: a source location for the `source`
// segment. The level wrappers forward the call site exactly as the Odin
// `loc := #caller_location` default did.
pub type Source_Code_Location = &'static std::panic::Location<'static>;

// create configures `l` and, if `config.file.path` is non-empty, opens the log
// file in append mode. On failure the logger is still usable for its other
// sinks (stderr, on_line), but the file sink stays closed and `l.file.last_error`
// carries the reason; call `destroy` regardless.
pub fn create(l: &Logger, config: Config) -> FS_Error {
    let mut inner = l.mu.lock().expect("logger mutex");

    inner.config = config;
    inner.file = File_State::default();
    inner.rotations = 0;
    inner.dropped = 0;

    inner.file.fs = inner.config.file.fs.clone();
    // if l.file.fs.open == nil { l.file.fs = OS_FS } — a zero vtable selects
    // the real filesystem.
    if inner.file.fs.is_none() {
        inner.file.fs = Some(Arc::new(std::sync::Mutex::new(OS_FS::new())));
    }

    if !inner.config.file.path.is_empty() {
        return open_log_file(&mut inner);
    }
    FS_Error::None
}

// destroy closes the file sink (if open) and resets `l` to a zero Logger.
// It serializes with in-flight `log` calls on the same mutex.
pub fn destroy(l: &Logger) {
    let mut inner = l.mu.lock().expect("logger mutex");

    close_log_file(&mut inner);
    inner.config = Config::default();
    inner.file = File_State::default();
    inner.rotations = 0;
    inner.dropped = 0;
}

// enabled reports whether a record at `level` would be emitted. `.Off` levels
// (as the recorded severity) and a `.Off` threshold both yield false. It is a
// read of the (immutable-after-create) configuration and is safe to call
// concurrently with logging. In Odin it was an explicitly lock-free read;
// Rust reads the shared value through the same mutex `log` holds.
pub fn enabled(l: &Logger, level: Level) -> bool {
    let inner = l.mu.lock().expect("logger mutex");
    level != Level::Off && level >= inner.config.level
}

// log formats a record at `level` and delivers it to every enabled sink.
// Records below `l.config.level` are dropped (and counted in `l.dropped`).
//
// In the Odin original the formatted `msg` and `line` were owned scratch
// released before `log` returned; the Rust port owns them by value and drops
// them at the same points. `on_line` receives a `line` (and the Fatal handler
// the raw `msg`) valid for the call.
//
// (Odin's `format: string, args: ..any` variadic printf became a
// pre-formatted message: call sites use `log(l, level, format!("fmt", …))
// which is the same expansion the Odin `fmt.aprintf` did, forwarded through
// the level wrappers like `info(l, format!(…))`.)
#[track_caller]
pub fn log(l: &Logger, level: Level, msg_text: impl std::fmt::Display) {
    // Odin: `args: ..any` formatted with fmt.aprintf; the caller formats up
    // front here. `loc := #caller_location` is forwarded.
    log_impl(
        l,
        level,
        msg_text.to_string(),
        Some(std::panic::Location::caller()),
    );
}

// The innermost `log`, parameterized like the Odin proc: takes the formatted
// message (fmt.aprintf's result) and the caller location.
fn log_impl(l: &Logger, level: Level, msg: String, loc: impl Into<Option<Source_Code_Location>>) {
    if !enabled(l, level) {
        {
            let mut inner = l.mu.lock().expect("logger mutex");
            inner.dropped += 1;
        }
        return;
    }

    let mut inner = l.mu.lock().expect("logger mutex");

    // msg := fmt.aprintf(format, ..args, allocator = allocator)
    let line = format_line(&inner.config, level, &msg, loc.into());

    if inner.file.open {
        write_log_file(&mut inner, &line);
    }

    if inner.config.to_stderr {
        eprint!("{}", line); // fmt.fprintf(os.stderr, "{}", line)
    }

    if let Some(ref on_line) = inner.config.on_line {
        // on_line runs under the mutex (must not re-enter log).
        on_line(&line);
    }

    drop(line); // delete(line, allocator)

    if level == Level::Fatal {
        // Grab the handler under the lock, then release before invoking it: a
        // custom handler may log again (or exit the process), and must not
        // self-deadlock on this non-reentrant mutex.
        let fatal_handler = inner.config.fatal_handler.clone();
        drop(inner); // sync.mutex_unlock(&l.mu)
        match fatal_handler {
            None => default_fatal_handler(&msg),
            Some(handler) => handler(&msg),
        }
        // delete(msg, allocator) — owned by value; drops at scope exit.
    } else {
        drop(inner); // sync.mutex_unlock(&l.mu)
                     // delete(msg, allocator)
    }
}

// debug logs a record at the Debug level.
#[track_caller]
pub fn debug(l: &Logger, msg_text: impl std::fmt::Display) {
    log_impl(
        l,
        Level::Debug,
        msg_text.to_string(),
        Some(std::panic::Location::caller()),
    );
}

// info logs a record at the Info level.
#[track_caller]
pub fn info(l: &Logger, msg_text: impl std::fmt::Display) {
    log_impl(
        l,
        Level::Info,
        msg_text.to_string(),
        Some(std::panic::Location::caller()),
    );
}

// warn logs a record at the Warn level.
#[track_caller]
pub fn warn(l: &Logger, msg_text: impl std::fmt::Display) {
    log_impl(
        l,
        Level::Warn,
        msg_text.to_string(),
        Some(std::panic::Location::caller()),
    );
}

// error logs a record at the Error level.
#[track_caller]
pub fn error(l: &Logger, msg_text: impl std::fmt::Display) {
    log_impl(
        l,
        Level::Error,
        msg_text.to_string(),
        Some(std::panic::Location::caller()),
    );
}

// fatal logs a record at the Fatal level and then invokes the configured
// fatal_handler (default: panic). Use a custom handler to exit the process
// instead of panicking.
#[track_caller]
pub fn fatal(l: &Logger, msg_text: impl std::fmt::Display) {
    log_impl(
        l,
        Level::Fatal,
        msg_text.to_string(),
        Some(std::panic::Location::caller()),
    );
}

// default_fatal_handler is the fallback Fatal behavior: panic with the message.
pub(crate) fn default_fatal_handler(msg: &str) {
    panic!("{}", msg);
}

// format_line renders a fully formatted line (with trailing newline) for a
// record. The result is owned by the caller (in the Odin original it was an
// allocator-owned string to `delete`); the layout honors `Config.line_format`
// when set, otherwise the enabled segment booleans.
pub(crate) fn format_line(
    cfg: &Config,
    level: Level,
    msg: &str,
    loc: impl Into<Option<Source_Code_Location>>,
) -> String {
    let t = now();
    let now = match &cfg.now {
        None => t,              // nil selects `time.now`
        Some(clock) => clock(), // cfg.now()
    };

    let ts_seg = segment_ts(cfg, now);
    let lvl_seg: &str = segment_level(cfg, level);
    let src_seg = segment_source(cfg, loc.into());

    if !cfg.line_format.is_empty() {
        return render_template(&cfg.line_format, &ts_seg, lvl_seg, &src_seg, msg, true);
    }

    let mut b = String::new();
    if !ts_seg.is_empty() {
        b.push('[');
        b.push_str(&ts_seg);
        b.push_str("] ");
    }
    if !lvl_seg.is_empty() {
        b.push('[');
        b.push_str(lvl_seg);
        b.push_str("] ");
    }
    if !src_seg.is_empty() {
        b.push('[');
        b.push_str(&src_seg);
        b.push_str("] ");
    }
    b.push_str(msg);
    b.push('\n');
    b
}

// segment_ts returns the bare `YYYY-MM-DDTHH:MM:SS.mmm` text, or "" when the
// timestamp is disabled.
fn segment_ts(cfg: &Config, t: Time) -> String {
    if !cfg.timestamp {
        return String::new();
    }
    format_timestamp(t, &cfg.time_format)
}

// segment_level returns the 5-character padded severity name, or "" when the
// level tag is disabled.
fn segment_level(cfg: &Config, level: Level) -> &'static str {
    if !cfg.level_tag {
        return "";
    }
    level_name(level)
}

// segment_source returns the bare `file.rs:42` text, or "" when source
// tracking is disabled.
fn segment_source(cfg: &Config, loc: Option<Source_Code_Location>) -> String {
    if !cfg.source {
        return String::new();
    }
    // fmt.aprintf("{}:{}", os.base(loc.file_path), loc.line) — Rust's caller
    // location carries a path relative to the crate root; the basename is the
    // same `os.base` result.
    match loc {
        None => String::new(),
        Some(loc) => {
            let base = std::path::Path::new(loc.file())
                .file_name()
                .map(|f| f.to_string_lossy().into_owned())
                .unwrap_or_default();
            format!("{}:{}", base, loc.line())
        }
    }
}

// render_template substitutes `{ts}`, `{level}`, `{source}`, and `{message}`
// in `template` with the corresponding segments; any other text passes through
// verbatim. When `ensure_newline` is set the result is guaranteed to end in
// "\n".
fn render_template(
    template: &str,
    ts: &str,
    level: &str,
    source: &str,
    message: &str,
    ensure_newline: bool,
) -> String {
    let mut b = String::new();

    let bytes = template.as_bytes();
    let mut i = 0usize;
    while i < template.len() {
        if bytes[i] == b'{' {
            // strings.index_byte(template[i:], '}')
            if let Some(closer_off) = template[i..].find('}') {
                let token = &template[i..i + closer_off + 1];
                if let Some(seg) = template_segment(token, ts, level, source, message) {
                    b.push_str(seg);
                    i += closer_off + 1;
                    continue;
                }
            }
        }
        b.push_str(&template[i..i + 1]);
        i += 1;
    }

    // if not ends_with("\n") { push '\n' } — strings.has_suffix check
    if ensure_newline && !b.ends_with("\n") {
        b.push('\n');
    }
    b
}

// template_segment maps a single `{...}` token to its segment.
fn template_segment<'a>(
    token: &str,
    ts: &'a str,
    level: &'a str,
    source: &'a str,
    message: &'a str,
) -> Option<&'a str> {
    match token {
        "{ts}" => Some(ts),
        "{level}" => Some(level),
        "{source}" => Some(source),
        "{message}" => Some(message),
        _ => None,
    }
}

// format_timestamp renders `t` (UTC) using the printf-style `format` template
// (empty selects `default_time_format`) with the positional argument order
// documented on `default_time_format`.
pub(crate) fn format_timestamp(t: Time, format: &str) -> String {
    // dt, ok := time.time_to_datetime(t)
    let dt = match time_to_datetime(t) {
        None => return "1970-01-01T00:00:00.000".to_string(),
        Some(dt) => dt,
    };
    let f = if format.is_empty() {
        default_time_format
    } else {
        format
    };
    // fmt.aprintf(f,
    //     dt.year, dt.month, dt.day, dt.hour, dt.minute, dt.second,
    //     dt.nano / 1_000_000) — the `printf_ints` helper renders the same
    // `%0Nd` template subset with the same positional args.
    printf_ints(
        f,
        &[
            dt.year,
            dt.month as i64,
            dt.day as i64,
            dt.hour,
            dt.minute,
            dt.second,
            dt.nano / 1_000_000,
        ],
    )
}

// printf_ints renders a printf-style template where each `%0Nd` conversion
// zero-pads the next positional int to width N (the only conversions
// `format_timestamp` templates use; other bytes pass through).
fn printf_ints(format: &str, args: &[i64]) -> String {
    let bytes = format.as_bytes();
    let mut out = String::new();
    let mut arg_index = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            // Optional leading '0', a digit run (width), then 'd'.
            let mut j = i + 1;
            if j < bytes.len() && bytes[j] == b'0' {
                j += 1;
            }
            let digits_start = j;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'd' && j > digits_start {
                let width: usize = format[digits_start..j].parse().unwrap_or(0);
                let value = args.get(arg_index).copied().unwrap_or(0);
                arg_index += 1;
                let text = value.to_string();
                for _ in 0..width.saturating_sub(text.chars().count()) {
                    out.push('0'); // zero-pad
                }
                out.push_str(&text);
                i = j + 1;
                continue;
            }
        }
        out.push_str(&format[i..i + 1]);
        i += 1;
    }
    out
}
