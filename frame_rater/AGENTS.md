# AGENTS.md

## What this is

Game-loop pacing for Odin games: fixed-timestep tick accumulation, render-frame cap, per-second FPS/TPS stats, and a per-frame OS yield. `package frame_rater`, extracted from an SDL game loop but **SDL-free** — all timing goes through an injectable `Clock`, with `core:time` used by `system_clock()`. Only `core:time` is imported.

## File layout

- `frame_rater.odin` — `Config`, `Clock`, `Limiter` + `init`/`reset`/`begin_frame`/`end_frame`
- `frame_rater_test.odin` — 11 tests

## Type quirks

- **Injectable `Clock`**: `{ now(rawptr) -> i64, sleep(time.Duration, rawptr), user_data }`. `now` must be monotonic and report nanoseconds on an arbitrary origin; `system_clock()` wraps `time.tick_now()`/`time.sleep`. Tests use a fake clock that advances itself by the slept duration (`test_clock_sleep`); that self-consistency is what makes pacing tests deterministic.
- All internal timing is `f64` nanoseconds. `init` is lazy: the first `begin_frame` only records baseline and returns 0, mirroring the reference's `had_first_loop`. `reset` re-baselines (call after a blocking load screen).
- **Config semantics are polarity-sensitive** (`<= 0 disables`): `ticks_per_sec <= 0` → no fixed timestep (`begin_frame` always 0); `max_fps <= 0` → uncapped, `end_frame` sleeps `min_sleep` instead (reference's 2 ms yield); `stats_interval <= 0` → no stats; `max_catch_up <= 0` → unlimited backlog.
- `begin_frame` returns the number of ticks owed; run exactly that many between `begin_frame` and `end_frame`. `end_frame` returns `true` exactly once per stats window and fills `Limiter.fps`/`tps`.
- Stats window advances by `+= interval` (not snap-to-now, reference behavior), and capped pacing checks the window **before** sleeping that frame — so the measured `fps` can be off by ±1 frame from the configured `max_fps`. Tests assert a range.
- `max_catch_up` clamps the ticks a single `begin_frame` returns after a stall and **discards** the excess backlog (anti-death-spiral); the default unlimited backlog replays all dropped ticks.
- `end_frame` rounds the capped sleep (`remaining + 0.5`) so it never under-sleeps the deadline; the deadline re-baselines after falling more than one full frame behind.
- No allocation anywhere — `Limiter` is a plain struct over two proc pointers.

## Testing

```bash
odin test frame_rater    # from the repo root
```

- 11 tests, all deterministic via the fake clock: tick accumulation at 20/s, tick count independent of frame timing, custom `ticks_per_sec` (10/50), accumulator disabled, catch-up clamp, uncapped 2 ms pacing, 60 FPS cap ≈ 1 s of clock time, custom `max_fps` (30/120) pacing, stats (fps/tps) counting, stats disabled, and `reset` re-baselining.
- No memory tracking concerns — the only allocation is the fake-clock `new`/`free` inside tests.
- Behavior-preservation contract vs the reference game loop: `default_config()` keeps the same 20 ticks/sec, 1 s stats window, and 2 ms yield the reference used; only the FPS cap is newly enforced — `DEFAULT_MAX_FPS` (60) via `Config.max_fps`, overridable per `Limiter` (the reference only *intended* 60 via comments).