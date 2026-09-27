package frame_rater

import "core:testing"
import "core:time"

test_clock_state :: struct {
	now: i64,
}

test_clock_now :: proc(ud: rawptr) -> i64 {
	return (cast(^test_clock_state)ud).now
}

test_clock_sleep :: proc(d: time.Duration, ud: rawptr) {
	s := cast(^test_clock_state)ud
	s.now += i64(d)
}

test_clock :: proc() -> (Clock, ^test_clock_state) {
	s := new(test_clock_state)
	return {now = test_clock_now, sleep = test_clock_sleep, user_data = s}, s
}

@(test)
test_accumulates_ticks_at_20_per_sec :: proc(t: ^testing.T) {
	clock, s := test_clock()
	defer free(s)

	l: Limiter
	init(&l, {ticks_per_sec = 20, stats_interval = time.Second}, clock)
	testing.expect(t, begin_frame(&l) == 0, "first frame only baselines")

	// 10 frames of 100 ms each accumulate exactly 20 ticks.
	total := 0
	updated := false
	for i in 0..<10 {
		s.now += i64(100 * time.Millisecond)
		total += begin_frame(&l)
		updated |= end_frame(&l)
	}
	testing.expect(t, total == 20, "20 ticks per second, waited a full second")
	testing.expect(t, updated, "stats window elapsed after one second")
	testing.expect(t, l.tps == 20, "tps measured over the window")
	testing.expect(t, l.fps == 10, "fps measured over the window")
}

@(test)
test_ticks_decoupled_from_frame_rate :: proc(t: ^testing.T) {
	clock, s := test_clock()
	defer free(s)

	l: Limiter
	init(&l, {ticks_per_sec = 20}, clock)
	begin_frame(&l)

	total := 0
	// Frame times deliberately uneven: 10, 100, 400, 20, 470 ms per 5-frame
	// block, i.e. exactly 1 s per block, over 5 s.
	frame_times := [5]i64{10, 100, 400, 20, 470}
	for i in 0..<25 {
		s.now += i64(time.Millisecond) * frame_times[i % len(frame_times)]
		total += begin_frame(&l)
		end_frame(&l)
	}
	testing.expect(t, total == 100, "5 s at 20 ticks/s == 100 ticks regardless of frame timing")
}

@(test)
test_ticks_per_sec_is_configurable :: proc(t: ^testing.T) {
	rates := [?]struct {
		tps:   f64,
		ticks: int,
	}{ {tps = 10, ticks = 10}, {tps = 50, ticks = 50} }

	for rate in rates {
		clock, s := test_clock()
		defer free(s)

		l: Limiter
		init(&l, {ticks_per_sec = rate.tps}, clock)
		begin_frame(&l)

		total := 0
		for i in 0..<10 {
			s.now += i64(100 * time.Millisecond)
			total += begin_frame(&l)
			end_frame(&l)
		}
		testing.expect(
			t,
			total == rate.ticks,
			"custom ticks_per_sec accumulates over one second",
		)
	}
}

@(test)
test_ticks_per_sec_zero_disables_accumulator :: proc(t: ^testing.T) {
	clock, s := test_clock()
	defer free(s)

	l: Limiter
	init(&l, {ticks_per_sec = 0}, clock)
	begin_frame(&l)
	s.now += i64(5 * time.Second)
	testing.expect(t, begin_frame(&l) == 0, "no fixed timestep, no ticks")
}

@(test)
test_max_catch_up_clamps_backlog :: proc(t: ^testing.T) {
	clock, s := test_clock()
	defer free(s)

	l: Limiter
	init(&l, {ticks_per_sec = 20, max_catch_up = 5}, clock)
	begin_frame(&l)

	// One-second stall would owe 20 ticks; only 5 are allowed through and
	// the backlog is discarded rather than serially replayed.
	s.now += i64(time.Second)
	testing.expect(t, begin_frame(&l) == 5, "backlog clamped to max_catch_up")
	testing.expect(t, begin_frame(&l) == 0, "no backlog left to replay")
}

@(test)
test_uncapped_paces_with_min_sleep :: proc(t: ^testing.T) {
	clock, s := test_clock()
	defer free(s)

	l: Limiter
	init(&l, {max_fps = 0, min_sleep = 2 * time.Millisecond}, clock)
	begin_frame(&l)
	end_frame(&l)
	testing.expect(t, s.now == i64(2 * time.Millisecond), "uncapped frame slept min_sleep (2 ms)")

	begin_frame(&l)
	end_frame(&l)
	testing.expect(t, s.now == i64(4 * time.Millisecond), "every uncapped frame yields 2 ms")
}

@(test)
test_max_fps_caps_frame_rate :: proc(t: ^testing.T) {
	clock, s := test_clock()
	defer free(s)

	l: Limiter
	init(&l, {max_fps = 60}, clock)
	begin_frame(&l)

	for i in 0..<60 {
		begin_frame(&l)
		end_frame(&l)
	}
	// 60 frames at a 60 FPS cap space exactly one second of clock time.
	testing.expect(
		t,
		abs(f64(s.now) - 1e9) < 1e6,
		"60 capped frames take ~1 s of clock time",
	)
}

@(test)
test_max_fps_is_configurable :: proc(t: ^testing.T) {
	caps := [?]struct {
		fps:    f64,
		frames: int,
	}{ {fps = 30, frames = 30}, {fps = 120, frames = 120} }

	for cap in caps {
		clock, s := test_clock()
		defer free(s)

		l: Limiter
		init(&l, {max_fps = cap.fps}, clock)
		begin_frame(&l)
		for i in 0..<cap.frames {
			begin_frame(&l)
			end_frame(&l)
		}
		testing.expect(
			t,
			abs(f64(s.now) - 1e9) < 1e6,
			"custom max_fps paces a full second of clock time",
		)
	}
}

@(test)
test_stats_fps_and_tps_after_one_second :: proc(t: ^testing.T) {
	clock, s := test_clock()
	defer free(s)

	l: Limiter
	init(&l, default_config(), clock)
	begin_frame(&l)

	// Capped pacing lands the clock just past 1 s on the 61st frame and the
	// stats window fires there, so accept a frame of truncation slack.
	updated := false
	for i in 0..<70 {
		begin_frame(&l)
		updated = end_frame(&l)
		if updated {
			break
		}
	}
	testing.expect(t, updated, "stats refreshed after the one-second window")
	testing.expect(t, l.fps >= 59 && l.fps <= 62, "fps counted ~60 frames")
	testing.expect(t, l.tps == 20, "tps counted 20 ticks")
}

@(test)
test_stats_interval_zero_disables_stats :: proc(t: ^testing.T) {
	clock, s := test_clock()
	defer free(s)

	l: Limiter
	init(&l, {ticks_per_sec = 20, max_fps = 0, min_sleep = 0}, clock)
	begin_frame(&l)
	s.now += i64(5 * time.Second)
	begin_frame(&l)
	testing.expect(t, !end_frame(&l), "no stats reporting without an interval")
	testing.expect(t, l.fps == 0 && l.tps == 0, "stats stay zeroed")
}

@(test)
test_reset_discards_backlog_and_baselines :: proc(t: ^testing.T) {
	clock, s := test_clock()
	defer free(s)

	l: Limiter
	init(&l, {ticks_per_sec = 20}, clock)
	begin_frame(&l)
	s.now += i64(time.Second)
	testing.expect(t, begin_frame(&l) == 20, "one second of backlog")

	reset(&l)
	// A further second elapses before the next frame; reset means it is ignored.
	s.now += i64(time.Second)
	testing.expect(t, begin_frame(&l) == 0, "reset frame baselines, no ticks")
	s.now += i64(50 * time.Millisecond)
	testing.expect(t, begin_frame(&l) == 1, "accumulation resumes from the new baseline")
}