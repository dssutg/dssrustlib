use crate::frame_rater::*;

// the fake clock: test_clock_state + test_clock_now + test_clock_sleep.
// The state doubles as the Clock implementor; sleep advances the clock by
// exactly the slept duration, which keeps the pacing tests deterministic.
// Default mirrors the original's `new(test_clock_state)` zero-init (now == 0).
#[derive(Default)]
struct TestClockState {
    now: i64,
}

impl Clock for TestClockState {
    fn now(&self) -> i64 {
        self.now
    }

    fn sleep(&mut self, d: Duration) {
        self.now += d;
    }
}

fn test_clock() -> TestClockState {
    TestClockState { now: 0 }
}

#[test]
fn test_accumulates_ticks_at_20_per_sec() {
    let mut l: Limiter<TestClockState> = Limiter::default();
    init(
        &mut l,
        Config {
            ticks_per_sec: 20.0,
            stats_interval: SECOND,
            ..Config::default()
        },
        test_clock(),
    );
    assert_eq!(begin_frame(&mut l), 0, "first frame only baselines");

    // 10 frames of 100 ms each accumulate exactly 20 ticks.
    let mut total: i64 = 0;
    let mut updated = false;
    for _ in 0..10 {
        l.clock.now += 100 * MILLISECOND;
        total += begin_frame(&mut l);
        updated |= end_frame(&mut l);
    }
    assert_eq!(total, 20, "20 ticks per second, waited a full second");
    assert!(updated, "stats window elapsed after one second");
    assert_eq!(l.tps, 20, "tps measured over the window");
    assert_eq!(l.fps, 10, "fps measured over the window");
}

#[test]
fn test_ticks_decoupled_from_frame_rate() {
    let mut l: Limiter<TestClockState> = Limiter::default();
    init(
        &mut l,
        Config {
            ticks_per_sec: 20.0,
            ..Config::default()
        },
        test_clock(),
    );
    begin_frame(&mut l);

    let mut total: i64 = 0;
    // Frame times deliberately uneven: 10, 100, 400, 20, 470 ms per 5-frame
    // block, i.e. exactly 1 s per block, over 5 s.
    let frame_times: [i64; 5] = [10, 100, 400, 20, 470];
    for i in 0..25 {
        l.clock.now += MILLISECOND * frame_times[i % frame_times.len()];
        total += begin_frame(&mut l);
        end_frame(&mut l);
    }
    assert_eq!(
        total, 100,
        "5 s at 20 ticks/s == 100 ticks regardless of frame timing"
    );
}

#[test]
fn test_ticks_per_sec_is_configurable() {
    struct Rate {
        tps: f64,
        ticks: i64,
    }
    let rates = [
        Rate {
            tps: 10.0,
            ticks: 10,
        },
        Rate {
            tps: 50.0,
            ticks: 50,
        },
    ];

    for rate in &rates {
        let mut l: Limiter<TestClockState> = Limiter::default();
        init(
            &mut l,
            Config {
                ticks_per_sec: rate.tps,
                ..Config::default()
            },
            test_clock(),
        );
        begin_frame(&mut l);

        let mut total: i64 = 0;
        for _ in 0..10 {
            l.clock.now += 100 * MILLISECOND;
            total += begin_frame(&mut l);
            end_frame(&mut l);
        }
        assert_eq!(
            total, rate.ticks,
            "custom ticks_per_sec accumulates over one second"
        );
    }
}

#[test]
fn test_ticks_per_sec_zero_disables_accumulator() {
    let mut l: Limiter<TestClockState> = Limiter::default();
    init(
        &mut l,
        Config {
            ticks_per_sec: 0.0,
            ..Config::default()
        },
        test_clock(),
    );
    begin_frame(&mut l);
    l.clock.now += 5 * SECOND;
    assert_eq!(begin_frame(&mut l), 0, "no fixed timestep, no ticks");
}

#[test]
fn test_max_catch_up_clamps_backlog() {
    let mut l: Limiter<TestClockState> = Limiter::default();
    init(
        &mut l,
        Config {
            ticks_per_sec: 20.0,
            max_catch_up: 5,
            ..Config::default()
        },
        test_clock(),
    );
    begin_frame(&mut l);

    // One-second stall would owe 20 ticks; only 5 are allowed through and
    // the backlog is discarded rather than serially replayed.
    l.clock.now += SECOND;
    assert_eq!(begin_frame(&mut l), 5, "backlog clamped to max_catch_up");
    assert_eq!(begin_frame(&mut l), 0, "no backlog left to replay");
}

#[test]
fn test_uncapped_paces_with_min_sleep() {
    let mut l: Limiter<TestClockState> = Limiter::default();
    init(
        &mut l,
        Config {
            max_fps: 0.0,
            min_sleep: 2 * MILLISECOND,
            ..Config::default()
        },
        test_clock(),
    );
    begin_frame(&mut l);
    end_frame(&mut l);
    assert_eq!(
        l.clock.now,
        2 * MILLISECOND,
        "uncapped frame slept min_sleep (2 ms)"
    );

    begin_frame(&mut l);
    end_frame(&mut l);
    assert_eq!(
        l.clock.now,
        4 * MILLISECOND,
        "every uncapped frame yields 2 ms"
    );
}

#[test]
fn test_max_fps_caps_frame_rate() {
    let mut l: Limiter<TestClockState> = Limiter::default();
    init(
        &mut l,
        Config {
            max_fps: 60.0,
            ..Config::default()
        },
        test_clock(),
    );
    begin_frame(&mut l);

    for _ in 0..60 {
        begin_frame(&mut l);
        end_frame(&mut l);
    }
    // 60 frames at a 60 FPS cap space exactly one second of clock time.
    assert!(
        (l.clock.now as f64 - 1e9).abs() < 1e6,
        "60 capped frames take ~1 s of clock time"
    );
}

#[test]
fn test_max_fps_is_configurable() {
    struct Cap {
        fps: f64,
        frames: i64,
    }
    let caps = [
        Cap {
            fps: 30.0,
            frames: 30,
        },
        Cap {
            fps: 120.0,
            frames: 120,
        },
    ];

    for cap in &caps {
        let mut l: Limiter<TestClockState> = Limiter::default();
        init(
            &mut l,
            Config {
                max_fps: cap.fps,
                ..Config::default()
            },
            test_clock(),
        );
        begin_frame(&mut l);
        for _ in 0..cap.frames {
            begin_frame(&mut l);
            end_frame(&mut l);
        }
        assert!(
            (l.clock.now as f64 - 1e9).abs() < 1e6,
            "custom max_fps paces a full second of clock time"
        );
    }
}

#[test]
fn test_stats_fps_and_tps_after_one_second() {
    let mut l: Limiter<TestClockState> = Limiter::default();
    init(&mut l, default_config(), test_clock());
    begin_frame(&mut l);

    // Capped pacing lands the clock just past 1 s on the 61st frame and the
    // stats window fires there, so accept a frame of truncation slack.
    let mut updated = false;
    for _ in 0..70 {
        begin_frame(&mut l);
        updated = end_frame(&mut l);
        if updated {
            break;
        }
    }
    assert!(updated, "stats refreshed after the one-second window");
    assert!(l.fps >= 59 && l.fps <= 62, "fps counted ~60 frames");
    assert_eq!(l.tps, 20, "tps counted 20 ticks");
}

#[test]
fn test_stats_interval_zero_disables_stats() {
    let mut l: Limiter<TestClockState> = Limiter::default();
    init(
        &mut l,
        Config {
            ticks_per_sec: 20.0,
            max_fps: 0.0,
            min_sleep: 0,
            ..Config::default()
        },
        test_clock(),
    );
    begin_frame(&mut l);
    l.clock.now += 5 * SECOND;
    begin_frame(&mut l);
    assert!(!end_frame(&mut l), "no stats reporting without an interval");
    assert!(l.fps == 0 && l.tps == 0, "stats stay zeroed");
}

#[test]
fn test_reset_discards_backlog_and_baselines() {
    let mut l: Limiter<TestClockState> = Limiter::default();
    init(
        &mut l,
        Config {
            ticks_per_sec: 20.0,
            ..Config::default()
        },
        test_clock(),
    );
    begin_frame(&mut l);
    l.clock.now += SECOND;
    assert_eq!(begin_frame(&mut l), 20, "one second of backlog");

    reset(&mut l);
    // A further second elapses before the next frame; reset means it is ignored.
    l.clock.now += SECOND;
    assert_eq!(begin_frame(&mut l), 0, "reset frame baselines, no ticks");
    l.clock.now += 50 * MILLISECOND;
    assert_eq!(
        begin_frame(&mut l),
        1,
        "accumulation resumes from the new baseline"
    );
}
