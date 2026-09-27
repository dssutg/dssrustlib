// Package frame_rater encapsulates frame pacing, fixed-timestep ticking, and
// FPS/TPS measurement for game loops. It is a pure-Odin, SDL-free extraction
// of the classic renderer loop (fixed logic tick rate decoupled from render
// frame rate, one-per-second FPS/TPS report, and a small per-frame yield).
//
// The clock is injectable so the package works with any monotonic time source
// (core:time by default, or an SDL/engine timer of your choosing). All timing
// is derived from an arbitrary nanosecond-counting monotonic clock.
//
// Usage:
//
//	limiter: frame_rater.Limiter
//	frame_rater.init(&limiter, frame_rater.default_config(), frame_rater.system_clock())
//
//	for {
//	    // Logic: run the fixed-timestep ticks owed this frame.
//	    for 0..<frame_rater.begin_frame(&limiter) {
//	        tick()
//	    }
//
//	    render()
//
//	    // Frame accounting and pacing (FPS cap / min sleep).
//	    if frame_rater.end_frame(&limiter) {
//	        fmt.printf("fps {} tps {}\n", limiter.fps, limiter.tps)
//	    }
//	}
package frame_rater

import "core:time"

DEFAULT_TICKS_PER_SEC :: 20.0 // default fixed tick rate; override in Config.ticks_per_sec
DEFAULT_MAX_FPS :: 60.0        // default render frame cap; override in Config.max_fps

// Config controls the pacing and tick behavior of a Limiter.
Config :: struct {
	// ticks_per_sec is the fixed-timestep logic rate. The accumulator
	// converts real elapsed time into a whole number of ticks per frame,
	// so logic runs at this exact rate regardless of frame rate.
	// Values <= 0 disable the accumulator and begin_frame always returns 0.
	ticks_per_sec: f64,
	// max_fps caps the render frame rate by sleeping up to the frame
	// deadline in end_frame. Values <= 0 leave the frame rate uncapped and
	// end_frame falls back to sleeping min_sleep per frame.
	max_fps: f64,
	// min_sleep is the per-frame yield to the OS when maximally uncapped
	// (max_fps <= 0). It prevents busy-spinning a tight render loop.
	min_sleep: time.Duration,
	// stats_interval is the window over which fps and tps are measured. At
	// the end of each window end_frame reports true and the Limiter's fps
	// and tps fields hold the measured counts. Values <= 0 disable stats.
	stats_interval: time.Duration,
	// max_catch_up clamps the number of ticks returned by a single
	// begin_frame after the loop stalls. Extra backlog is discarded so a
	// long hitch does not trigger a death spiral of catch-up ticks.
	// Values <= 0 leave the backlog unlimited (reference behavior).
	max_catch_up: int,
}

// default_config returns the Config extracted from the reference game loop:
// 20 ticks/sec, a 60 FPS render cap, 2 ms per-frame yield, and 1 s stats.
default_config :: proc() -> Config {
	return {
		ticks_per_sec  = DEFAULT_TICKS_PER_SEC,
		max_fps        = DEFAULT_MAX_FPS,
		min_sleep      = 2 * time.Millisecond,
		stats_interval = time.Second,
	}
}

// Clock is an injectable monotonic time source. now returns the current time
// in nanoseconds on some arbitrary monotonic origin; sleep suspends the
// calling thread for at least d nanoseconds.
Clock :: struct {
	now:       proc(user_data: rawptr) -> i64,
	sleep:     proc(d: time.Duration, user_data: rawptr),
	user_data: rawptr,
}

// system_clock returns a Clock backed by core:time's tick_now/tick sleep.
// It is monotonic and nanosecond-based on every platform Odin supports.
system_clock :: proc() -> Clock {
	return {
		now = proc(_: rawptr) -> i64 {
			return i64(time.tick_now()._nsec)
		},
		sleep = proc(d: time.Duration, _: rawptr) {
			time.sleep(d)
		},
	}
}

// Limiter holds the pacing state of a game loop.
Limiter :: struct {
	config: Config,
	clock:  Clock,
	// fps and tps hold the measured counts for the last completed stats
	// window. They are updated inside end_frame when it reports true.
	fps: int,
	tps: int,
	// Internals.
	_started:    bool,
	_last_time:  f64,
	_unprocessed: f64,
	_frames_acc: int,
	_ticks_acc:  int,
	_last_stats: f64,
	_deadline:   f64,
}

// init stores the config and clock. Initialization happens lazily inside
// begin_frame so any time spent between init and the first frame is ignored.
init :: proc(l: ^Limiter, config: Config, clock: Clock) {
	l.config = config
	l.clock = clock
	l._started = false
}

// reset re-baselines the Limiter on the next begin_frame, discarding any
// accumulated tick backlog. Call it after a blocking load screen.
reset :: proc(l: ^Limiter) {
	l._started = false
}

// begin_frame accrues the real time elapsed since the previous frame and
// returns the number of fixed-timestep ticks owed to the game. Run exactly
// that many ticks between begin_frame and end_frame. The first call in a
// reset/initialized limiter returns 0 and only records the baseline.
begin_frame :: proc(l: ^Limiter) -> (n: int) {
	now := f64(l.clock.now(l.clock.user_data))

	if !l._started {
		l._last_time = now
		l._last_stats = now
		l._deadline = now
		l._unprocessed = 0
		l._frames_acc = 0
		l._ticks_acc = 0
		l.fps = 0
		l.tps = 0
		l._started = true
		return 0
	}

	dt := now - l._last_time
	l._last_time = now

	if l.config.ticks_per_sec > 0 {
		l._unprocessed += dt * l.config.ticks_per_sec / 1e9
		n = int(l._unprocessed)
		if l.config.max_catch_up > 0 && n > l.config.max_catch_up {
			n = l.config.max_catch_up
			l._unprocessed = 0
		} else {
			l._unprocessed -= f64(n)
		}
		l._ticks_acc += n
	}

	return n
}

// end_frame accounts for the rendered frame, refreshes the fps/tps stats at
// the end of each stats_interval, and paces the loop (frame cap or min sleep).
// It reports true exactly once per stats window, when fps and tps were updated.
end_frame :: proc(l: ^Limiter) -> (stats_updated: bool) {
	assert(l._started, "frame_rater.end_frame called before begin_frame")

	l._frames_acc += 1
	now := f64(l.clock.now(l.clock.user_data))

	if l.config.stats_interval > 0 && now - l._last_stats >= f64(l.config.stats_interval) {
		l.fps = l._frames_acc
		l.tps = l._ticks_acc
		l._frames_acc = 0
		l._ticks_acc = 0
		// Advance by the interval rather than snapping to now, so a long
		// stall does not restart a fresh window from the stall's end.
		l._last_stats += f64(l.config.stats_interval)
		stats_updated = true
	}

	if l.config.max_fps > 0 {
		target := 1e9 / l.config.max_fps
		l._deadline += target
		remaining := l._deadline - now
		if remaining > 0 {
			// Round up so sleeping never shortchanges the cap.
			l.clock.sleep(time.Duration(remaining + 0.5), l.clock.user_data)
		} else if -remaining > target {
			// Fell more than a full frame behind the deadline; re-baseline
			// so the cap does not spiral into busy-waiting.
			l._deadline = now
		}
	} else if l.config.min_sleep > 0 {
		l.clock.sleep(l.config.min_sleep, l.clock.user_data)
	}

	return stats_updated
}