//! Package frame_rater encapsulates frame pacing, fixed-timestep ticking, and
//! FPS/TPS measurement for game loops. It is a pure-Rust, SDL-free extraction
//! of the classic renderer loop (fixed logic tick rate decoupled from render
//! frame rate, one-per-second FPS/TPS report, and a small per-frame yield).
//!
//! The clock is injectable so the package works with any monotonic time source
//! (core:time by default, or an SDL/engine timer of your choosing). All timing
//! is derived from an arbitrary nanosecond-counting monotonic clock.
//!
//! Usage:
//!
//! ```text
//!	limiter: frame_rater.Limiter
//!	frame_rater.init(&limiter, frame_rater.default_config(), frame_rater.system_clock())
//!
//!	for {
//!	    // Logic: run the fixed-timestep ticks owed this frame.
//!	    for 0..<frame_rater.begin_frame(&limiter) {
//!	        tick()
//!	    }
//!
//!	    render()
//!
//!	    // Frame accounting and pacing (FPS cap / min sleep).
//!	    if frame_rater.end_frame(&limiter) {
//!	        fmt.printf("fps {} tps {}\n", limiter.fps, limiter.tps)
//!	    }
//!	}
//! ```

// Mirror of `import "core:time"`: only the system clock touches std.
use std::time::Instant;

/// Nanoseconds, mirroring core:time's `Duration` (distinct i64 ns).
pub type Duration = i64;

/// Mirror of core:time.Millisecond.
pub const MILLISECOND: Duration = 1_000_000;
/// Mirror of core:time.Second.
pub const SECOND: Duration = 1_000_000_000;

pub const DEFAULT_TICKS_PER_SEC: f64 = 20.0; // default fixed tick rate; override in Config.ticks_per_sec
pub const DEFAULT_MAX_FPS: f64 = 60.0; // default render frame cap; override in Config.max_fps

/// Config controls the pacing and tick behavior of a Limiter.
///
/// A zeroed Config (Rust `Config::default()`) mirrors the original's zero-value:
/// every disabled subsystem reads as `<= 0`.
#[derive(Clone, Copy, Default)]
pub struct Config {
    /// ticks_per_sec is the fixed-timestep logic rate. The accumulator
    /// converts real elapsed time into a whole number of ticks per frame,
    /// so logic runs at this exact rate regardless of frame rate.
    /// Values <= 0 disable the accumulator and begin_frame always returns 0.
    pub ticks_per_sec: f64,
    /// max_fps caps the render frame rate by sleeping up to the frame
    /// deadline in end_frame. Values <= 0 leave the frame rate uncapped and
    /// end_frame falls back to sleeping min_sleep per frame.
    pub max_fps: f64,
    /// min_sleep is the per-frame yield to the OS when maximally uncapped
    /// (max_fps <= 0). It prevents busy-spinning a tight render loop.
    pub min_sleep: Duration,
    /// stats_interval is the window over which fps and tps are measured. At
    /// the end of each window end_frame reports true and the Limiter's fps
    /// and tps fields hold the measured counts. Values <= 0 disable stats.
    pub stats_interval: Duration,
    /// max_catch_up clamps the number of ticks returned by a single
    /// begin_frame after the loop stalls. Extra backlog is discarded so a
    /// long hitch does not trigger a death spiral of catch-up ticks.
    /// Values <= 0 leave the backlog unlimited (reference behavior).
    pub max_catch_up: i64,
}

/// default_config returns the Config extracted from the reference game loop:
/// 20 ticks/sec, a 60 FPS render cap, 2 ms per-frame yield, and 1 s stats.
pub fn default_config() -> Config {
    Config {
        ticks_per_sec: DEFAULT_TICKS_PER_SEC,
        max_fps: DEFAULT_MAX_FPS,
        min_sleep: 2 * MILLISECOND,
        stats_interval: SECOND,
        max_catch_up: 0,
    }
}

/// Clock is an injectable monotonic time source. now returns the current time
/// in nanoseconds on some arbitrary monotonic origin; sleep suspends the
/// calling thread for at least d nanoseconds.
///
/// The original's `Clock` struct packs two proc pointers plus `user_data: rawptr`;
/// the Rust port folds that vtable + user_data pair into one trait whose
/// implementor owns the state (`&mut self` takes user_data's place).
pub trait Clock {
    fn now(&self) -> i64;
    fn sleep(&mut self, d: Duration);
}

/// SystemClock is the std-backed mirror of core:time's tick_now/tick sleep.
/// It is monotonic and nanosecond-based on every platform std supports.
pub struct SystemClock {
    origin: Instant,
}

/// system_clock returns a Clock backed by std's monotonic Instant/thread
/// sleep (the mirror of core:time's tick_now/tick sleep). It is monotonic and
/// nanosecond-based.
pub fn system_clock() -> SystemClock {
    SystemClock {
        origin: Instant::now(),
    }
}

impl Clock for SystemClock {
    fn now(&self) -> i64 {
        self.origin.elapsed().as_nanos() as i64
    }

    fn sleep(&mut self, d: Duration) {
        // The original's time.sleep returns immediately for d <= 0; guard the u64 cast.
        std::thread::sleep(std::time::Duration::from_nanos(d.max(0) as u64));
    }
}

/// Limiter holds the pacing state of a game loop.
///
/// `C: Clock` is the mirror of the original's stored `Clock` value; the derive
/// requires a zeroable clock only because the original's `l: Limiter` zero-init had
/// one too.
#[derive(Default)]
pub struct Limiter<C: Clock> {
    pub config: Config,
    pub clock: C,
    /// fps and tps hold the measured counts for the last completed stats
    /// window. They are updated inside end_frame when it reports true.
    pub fps: i64,
    pub tps: i64,
    // Internals.
    pub _started: bool,
    pub _last_time: f64,
    pub _unprocessed: f64,
    pub _frames_acc: i64,
    pub _ticks_acc: i64,
    pub _last_stats: f64,
    pub _deadline: f64,
}

/// init stores the config and clock. Initialization happens lazily inside
/// begin_frame so any time spent between init and the first frame is ignored.
pub fn init<C: Clock>(l: &mut Limiter<C>, config: Config, clock: C) {
    l.config = config;
    l.clock = clock;
    l._started = false;
}

/// reset re-baselines the Limiter on the next begin_frame, discarding any
/// accumulated tick backlog. Call it after a blocking load screen.
pub fn reset<C: Clock>(l: &mut Limiter<C>) {
    l._started = false;
}

/// begin_frame accrues the real time elapsed since the previous frame and
/// returns the number of fixed-timestep ticks owed to the game. Run exactly
/// that many ticks between begin_frame and end_frame. The first call in a
/// reset/initialized limiter returns 0 and only records the baseline.
pub fn begin_frame<C: Clock>(l: &mut Limiter<C>) -> i64 {
    let now = l.clock.now() as f64;

    if !l._started {
        l._last_time = now;
        l._last_stats = now;
        l._deadline = now;
        l._unprocessed = 0.0;
        l._frames_acc = 0;
        l._ticks_acc = 0;
        l.fps = 0;
        l.tps = 0;
        l._started = true;
        return 0;
    }

    let dt = now - l._last_time;
    l._last_time = now;

    let mut n: i64 = 0;
    if l.config.ticks_per_sec > 0.0 {
        l._unprocessed += dt * l.config.ticks_per_sec / 1e9;
        n = l._unprocessed as i64;
        if l.config.max_catch_up > 0 && n > l.config.max_catch_up {
            n = l.config.max_catch_up;
            l._unprocessed = 0.0;
        } else {
            l._unprocessed -= n as f64;
        }
        l._ticks_acc += n;
    }

    n
}

/// end_frame accounts for the rendered frame, refreshes the fps/tps stats at
/// the end of each stats_interval, and paces the loop (frame cap or min sleep).
/// It reports true exactly once per stats window, when fps and tps were updated.
pub fn end_frame<C: Clock>(l: &mut Limiter<C>) -> bool {
    let mut stats_updated = false;
    assert!(
        l._started,
        "frame_rater.end_frame called before begin_frame"
    );

    l._frames_acc += 1;
    let now = l.clock.now() as f64;

    if l.config.stats_interval > 0 && now - l._last_stats >= l.config.stats_interval as f64 {
        l.fps = l._frames_acc;
        l.tps = l._ticks_acc;
        l._frames_acc = 0;
        l._ticks_acc = 0;
        // Advance by the interval rather than snapping to now, so a long
        // stall does not restart a fresh window from the stall's end.
        l._last_stats += l.config.stats_interval as f64;
        stats_updated = true;
    }

    if l.config.max_fps > 0.0 {
        let target = 1e9 / l.config.max_fps;
        l._deadline += target;
        let remaining = l._deadline - now;
        if remaining > 0.0 {
            // Round up so sleeping never shortchanges the cap.
            l.clock.sleep((remaining + 0.5) as Duration);
        } else if -remaining > target {
            // Fell more than a full frame behind the deadline; re-baseline
            // so the cap does not spiral into busy-waiting.
            l._deadline = now;
        }
    } else if l.config.min_sleep > 0 {
        l.clock.sleep(l.config.min_sleep);
    }

    stats_updated
}
