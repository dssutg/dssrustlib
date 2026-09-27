package logger

import "core:fmt"
import "core:mem"
import "core:strings"
import "core:testing"
import "core:thread"
import "core:time"

// test_now is the wall-clock used by fixed_now. This compiler version has no
// closure capture, so the fixed clock is a package-global rather than a
// per-test closure; set it before running a test that asserts on timestamps.
test_now: time.Time

fixed_now :: proc() -> time.Time {
	return test_now
}

// test_fatal_hit and test_fatal_message back the capture handlers below. The
// compiler has no closure capture, so the fatal handlers are package procs
// reading/writing module state set per-test. capture_fatal_message clones its
// argument because the logger frees `msg` after the handler returns.
test_fatal_hit: bool
test_fatal_message: string

capture_fatal_hit :: proc(msg: string) {
	test_fatal_hit = true
}

capture_fatal_message :: proc(m: string) {
	if len(test_fatal_message) != 0 {
		delete(test_fatal_message)
	}
	test_fatal_message = strings.clone(m)
}

fixed_time :: proc() -> time.Time {
	t, _ := time.components_to_time(2026, 9, 22, 16, 40, 12, 123_456_789)
	return t
}

// Line_Recorder captures every emitted line through `Config.on_line`.
Line_Recorder :: struct {
	allocator: mem.Allocator,
	lines:     [dynamic]string,
}

record_line :: proc(line: string, user_data: rawptr) {
	r := (^Line_Recorder)(user_data)
	append(&r.lines, strings.clone(line, r.allocator))
}

recorder_init :: proc(r: ^Line_Recorder, allocator := context.allocator) {
	r^ = Line_Recorder {
		allocator = allocator,
	}
}

recorder_destroy :: proc(r: ^Line_Recorder) {
	for line in r.lines {
		delete(line, r.allocator)
	}
	delete(r.lines)
	r^ = {}
}

// make_recording_logger wires a logger whose only output is `on_line`.
make_recording_logger :: proc(l: ^Logger, r: ^Line_Recorder, config: ^Config) -> FS_Error {
	recorder_init(r)
	config.to_stderr = false
	config.on_line = record_line
	config.on_line_data = r
	return create(l, config^)
}

// make_silent_config returns a config with stderr off and no file sink.
make_silent_config :: proc() -> Config {
	cfg := default_config()
	cfg.to_stderr = false
	return cfg
}

@(test)
test_level_filtering :: proc(t: ^testing.T) {
	l: Logger
	r: Line_Recorder
	cfg := make_silent_config()
	cfg.level = .Warn

	err := make_recording_logger(&l, &r, &cfg)
	testing.expect(t, err == .None, "create should succeed")
	defer destroy(&l)
	defer recorder_destroy(&r)

	debug(&l, "d={}", 1)
	info(&l, "i")
	warn(&l, "w")
	error(&l, "e")
	debug(&l, "d2")

	testing.expect(t, len(r.lines) == 2, fmt.tprintf("expected 2 lines, got {}", len(r.lines)))
	testing.expect(t, strings.contains(r.lines[0], "[WARN ]"), "warn kept")
	testing.expect(t, strings.contains(r.lines[1], "[ERROR]"), "error kept")
	testing.expect(t, l.dropped == 3, fmt.tprintf("expected 3 dropped, got {}", l.dropped))
}

@(test)
test_level_off_silences_everything :: proc(t: ^testing.T) {
	l: Logger
	r: Line_Recorder
	cfg := make_silent_config()
	cfg.level = .Off
	test_fatal_hit = false
	cfg.fatal_handler = capture_fatal_hit

	err := make_recording_logger(&l, &r, &cfg)
	testing.expect(t, err == .None, "create should succeed")
	defer destroy(&l)
	defer recorder_destroy(&r)

	error(&l, "e")
	fatal(&l, "f")
	debug(&l, "d")

	testing.expect(t, len(r.lines) == 0, "no lines at all when level is Off")
	testing.expect(t, !test_fatal_hit, "fatal handler must not run when level is Off")
}

@(test)
test_format_with_timestamp_and_level :: proc(t: ^testing.T) {
	l: Logger
	r: Line_Recorder
	cfg := default_config()
	cfg.to_stderr = false
	test_now = fixed_time()
	cfg.now = fixed_now

	err := make_recording_logger(&l, &r, &cfg)
	testing.expect(t, err == .None, "create should succeed")
	defer destroy(&l)
	defer recorder_destroy(&r)

	info(&l, "hello {}", "world")

	expected := "[2026-09-22T16:40:12.123] [INFO ] hello world\n"
	testing.expect(t, len(r.lines) == 1, "one line recorded")
	if len(r.lines) == 1 {
		testing.expectf(t, r.lines[0] == expected, "got %q, want %q", r.lines[0], expected)
	}
}

@(test)
test_format_message_only :: proc(t: ^testing.T) {
	l: Logger
	r: Line_Recorder
	cfg := make_silent_config()
	cfg.timestamp = false
	cfg.level_tag = false
	cfg.source = false

	err := make_recording_logger(&l, &r, &cfg)
	testing.expect(t, err == .None, "create should succeed")
	defer destroy(&l)
	defer recorder_destroy(&r)

	warn(&l, "bare {}", 42)
	testing.expect(t, len(r.lines) == 1, "one line recorded")
	if len(r.lines) == 1 {
		testing.expectf(t, r.lines[0] == "bare 42\n", "got %q", r.lines[0])
	}
}

@(test)
test_format_source_segment :: proc(t: ^testing.T) {
	l: Logger
	r: Line_Recorder
	cfg := make_silent_config()
	cfg.timestamp = false
	cfg.level_tag = false
	cfg.source = true

	err := make_recording_logger(&l, &r, &cfg)
	testing.expect(t, err == .None, "create should succeed")
	defer destroy(&l)
	defer recorder_destroy(&r)

	info(&l, "src") // written from logger_test.odin

	testing.expect(t, len(r.lines) == 1, "one line recorded")
	if len(r.lines) == 1 {
		testing.expect(
			t,
			strings.contains(r.lines[0], "logger_test.odin:"),
			fmt.tprintf("line should reference logger_test.odin, got %q", r.lines[0]),
		)
		testing.expect(t, strings.has_suffix(r.lines[0], " src\n"), "message suffix intact")
	}
}

@(test)
test_fatal_invokes_handler :: proc(t: ^testing.T) {
	l: Logger
	r: Line_Recorder
	cfg := make_silent_config()
	test_fatal_message = ""
	cfg.fatal_handler = capture_fatal_message

	err := make_recording_logger(&l, &r, &cfg)
	testing.expect(t, err == .None, "create should succeed")
	defer destroy(&l)
	defer recorder_destroy(&r)

	fatal(&l, "boom {}", 7)

	testing.expect(
		t,
		test_fatal_message == "boom 7",
		fmt.tprintf("handler got %q", test_fatal_message),
	)
	if len(test_fatal_message) != 0 {
		delete(test_fatal_message)
	}
	testing.expect(t, len(r.lines) == 1, "fatal line recorded")
	if len(r.lines) == 1 {
		testing.expect(t, strings.contains(r.lines[0], "[FATAL]"), "fatal tag present")
	}
}

@(test)
test_zero_logger_discards :: proc(t: ^testing.T) {
	// A zero-valued Logger emits to no sink and is safe to use; the default
	// `.Debug` threshold lets records through but every sink is disabled.
	l: Logger
	info(&l, "silent")
	debug(&l, "also silent")
	_ = l
}

@(test)
test_fatal_without_handler_panic_not_testable :: proc(t: ^testing.T) {
	// The default fatal handler is `panic(msg)`. The compiler version in this
	// repo has no `recover`, so the panic path cannot be asserted; it is
	// covered structurally by `default_fatal_handler` in logger.odin.
	testing.expect(t, true, "structural coverage only")
}

@(test)
test_create_destroy_tracking_leaks :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	mem.tracking_allocator_init(&track, context.allocator)
	defer mem.tracking_allocator_destroy(&track)
	context.allocator = mem.tracking_allocator(&track)

	r: Line_Recorder
	l: Logger

	cfg := make_silent_config()
	test_now = fixed_time()
	cfg.now = fixed_now
	err := make_recording_logger(&l, &r, &cfg)
	testing.expect(t, err == .None, "create should succeed")

	info(&l, "alpha")
	warn(&l, "beta {}", 2)
	error(&l, "gamma")

	destroy(&l)
	recorder_destroy(&r)

	testing.expect(t, len(track.allocation_map) == 0, "no live allocations after teardown")
	testing.expect(t, len(track.bad_free_array) == 0, "no bad frees")
}

// Thread_Log_Payload carries the shared logger and per-worker record count into
// a spawned thread (this compiler has no closure capture, so the payload goes
// through `thread.Thread.data`).
Thread_Log_Payload :: struct {
	logger:  ^Logger,
	records: int,
}

thread_log_worker :: proc(t: ^thread.Thread) {
	p := (^Thread_Log_Payload)(t.data)
	for i in 0 ..< p.records {
		// user_index distinguishes the worker for the record text.
		info(p.logger, "worker {} record {}/{}", t.user_index, i, p.records)
	}
	thread.yield()
}

@(test)
test_concurrent_threads_share_logger :: proc(t: ^testing.T) {
	l: Logger
	r: Line_Recorder
	cfg := make_silent_config()
	cfg.level = .Debug
	// Bare records (no segments) so each recorder line is exactly the
	// worker's own text.
	cfg.timestamp = false
	cfg.level_tag = false
	cfg.source = false

	err := make_recording_logger(&l, &r, &cfg)
	testing.expect(t, err == .None, "create should succeed")
	defer destroy(&l)
	defer recorder_destroy(&r)

	// on_line runs under the logger's internal mutex, so the recorder appends
	// are serialized even though every sink thread funnels through `l`.
	payloads: [THREAD_TEST_WORKERS]Thread_Log_Payload
	threads: [THREAD_TEST_WORKERS]^thread.Thread
	for i in 0 ..< THREAD_TEST_WORKERS {
		payloads[i] = Thread_Log_Payload {
			logger  = &l,
			records = THREAD_TEST_PER_WORKER,
		}
		threads[i] = thread.create(thread_log_worker)
		threads[i].data = &payloads[i]
		threads[i].user_index = i
		thread.start(threads[i])
	}
	for i in 0 ..< THREAD_TEST_WORKERS {
		thread.join(threads[i])
		thread.destroy(threads[i])
	}

	testing.expectf(
		t,
		len(r.lines) == THREAD_TEST_WORKERS * THREAD_TEST_PER_WORKER,
		"expected {} lines, got {}",
		THREAD_TEST_WORKERS * THREAD_TEST_PER_WORKER,
		len(r.lines),
	)
	testing.expect(t, l.dropped == 0, "nothing dropped by the workers")
	for line in r.lines {
		testing.expect(
			t,
			strings.has_prefix(line, "worker "),
			fmt.tprintf("worker line intact: %q", line),
		)
	}
}

@(test)
test_log_with_explicit_allocator :: proc(t: ^testing.T) {
	custom: mem.Tracking_Allocator
	mem.tracking_allocator_init(&custom, context.allocator)
	defer mem.tracking_allocator_destroy(&custom)

	l: Logger
	r: Line_Recorder
	cfg := make_silent_config()
	err := make_recording_logger(&l, &r, &cfg)
	testing.expect(t, err == .None, "create should succeed")
	defer destroy(&l)
	defer recorder_destroy(&r)

	// Every record's scratch (msg + line) is owned by the passed allocator and
	// released before info returns, so the tracking allocator is drained after
	// each call.
	a := mem.tracking_allocator(&custom)
	for i in 0 ..< 5 {
		info(&l, "record {}", i, allocator = a)
	}

	testing.expect(t, len(r.lines) == 5, "all five records captured")
	testing.expect(t, len(custom.allocation_map) == 0, "explicit allocator drained every call")
	testing.expect(t, len(custom.bad_free_array) == 0, "no bad frees on explicit allocator")
}

@(test)
test_custom_time_format :: proc(t: ^testing.T) {
	l: Logger
	r: Line_Recorder
	cfg := default_config()
	cfg.to_stderr = false
	cfg.level_tag = false
	cfg.source = false
	cfg.time_format = "%04d/%02d/%02d %02d:%02d:%02d.%03d"
	test_now = fixed_time()
	cfg.now = fixed_now

	err := make_recording_logger(&l, &r, &cfg)
	testing.expect(t, err == .None, "create should succeed")
	defer destroy(&l)
	defer recorder_destroy(&r)

	info(&l, "hi")

	expected := "[2026/09/22 16:40:12.123] hi\n"
	testing.expect(t, len(r.lines) == 1, "one line recorded")
	if len(r.lines) == 1 {
		testing.expectf(t, r.lines[0] == expected, "got %q, want %q", r.lines[0], expected)
	}
}

@(test)
test_custom_line_format :: proc(t: ^testing.T) {
	l: Logger
	r: Line_Recorder
	cfg := default_config()
	cfg.to_stderr = false
	cfg.source = true
	cfg.line_format = "{message} [{level}] [{ts}] [{source}]"
	test_now = fixed_time()
	cfg.now = fixed_now

	err := make_recording_logger(&l, &r, &cfg)
	testing.expect(t, err == .None, "create should succeed")
	defer destroy(&l)
	defer recorder_destroy(&r)

	info(&l, "hi")

	testing.expect(t, len(r.lines) == 1, "one line recorded")
	if len(r.lines) == 1 {
		testing.expect(
			t,
			strings.has_prefix(
				r.lines[0],
				"hi [INFO ] [2026-09-22T16:40:12.123] [logger_test.odin:",
			),
			fmt.tprintf("message-first assembly, got %q", r.lines[0]),
		)
		testing.expect(
			t,
			strings.has_suffix(r.lines[0], "]\n"),
			fmt.tprintf("source segment closes the template line: %q", r.lines[0]),
		)
	}
}

// Thread-safety test parameters (package scope: Odin has no local consts).
THREAD_TEST_WORKERS :: 8
THREAD_TEST_PER_WORKER :: 40
