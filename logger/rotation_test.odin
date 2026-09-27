package logger

import "core:fmt"
import "core:mem"
import "core:os"
import "core:strings"
import "core:testing"

/*
In-memory filesystem mock for the file sink and rotation tests.

Every path the logger hands the mock is recorded verbatim in `ops` (in call
order), so tests can assert the exact rename/shift/delete sequence of a
rotation. File contents live in `files` under cloned keys; the mock owns every
key and buffer and frees them all in `mock_destroy`. Handles are opaque ids
into `handles`; a handle remembers the path it was opened for and whether it is
still open.

The mock appends (never truncates) on open, mirroring the real filesystem's
append-mode open, and `size` reports the stored content length, so pre-existing
content counts toward rotation exactly like a resumed log.
*/

Mock_Handle :: struct {
	path: string, // borrowed from the logger's config (stable for its lifetime)
	open: bool,
}

Mock_FS :: struct {
	// allocator owns every buffer, key, and op string the mock creates.
	allocator:  mem.Allocator,
	// files maps a path to its current content (append semantics). Keys are
	// cloned with `allocator` on insert and freed on delete/destroy.
	files:      map[string][dynamic]byte,
	// handles is the open-handle table; index+1 is the Handle value.
	handles:    [dynamic]Mock_Handle,
	// ops is the ordered log of every filesystem call.
	ops:        [dynamic]string,
	// fail_open makes every open fail with `.Unknown`.
	fail_open:  bool,
	// fail_write makes every write fail with `.Unknown`.
	fail_write: bool,
}

// mock_fs returns the FS vtable backed by `m`.
mock_fs :: proc(m: ^Mock_FS) -> FS {
	return FS {
		open = mock_open,
		write = mock_write,
		close = mock_close,
		size = mock_size,
		rename = mock_rename,
		remove = mock_remove,
		user = m,
	}
}

mock_init :: proc(m: ^Mock_FS, allocator := context.allocator) {
	m^ = Mock_FS {
		allocator = allocator,
	}
	m.files = make(map[string][dynamic]byte, allocator)
	m.handles = make([dynamic]Mock_Handle, allocator)
	m.ops = make([dynamic]string, allocator)
}

mock_destroy :: proc(m: ^Mock_FS) {
	for _, buf in m.files {
		delete(buf)
	}

	keys_ := make([dynamic]string, m.allocator)
	defer delete(keys_)
	for k in m.files {
		append(&keys_, k)
	}
	for k in keys_ {
		delete(k, m.allocator)
	}
	delete(m.files)

	for op in m.ops {
		delete(op, m.allocator)
	}
	delete(m.ops)
	delete(m.handles)
	m^ = {}
}

mock_record_op :: proc(m: ^Mock_FS, format: string, args: ..any) {
	op := fmt.aprintf(format, ..args, allocator = m.allocator)
	append(&m.ops, op)
}

mock_resolve :: proc(m: ^Mock_FS, h: Handle) -> (path: string, rec: ^Mock_Handle, ok: bool) {
	idx := int(uintptr(rawptr(h))) - 1
	if idx < 0 || idx >= len(m.handles) {
		return "", nil, false
	}
	rec = &m.handles[idx]
	return rec.path, rec, rec.open
}

mock_find_key :: proc(m: ^Mock_FS, path: string) -> (key: string, ok: bool) {
	for k in m.files {
		if k == path {
			return k, true
		}
	}
	return "", false
}

mock_open :: proc(user: rawptr, path: string) -> (Handle, FS_Error) {
	m := (^Mock_FS)(user)

	mock_record_op(m, "open {}", path)
	if m.fail_open {
		return nil, .Unknown
	}

	if _, exists := m.files[path]; !exists {
		key := strings.clone(path, m.allocator)
		m.files[key] = make([dynamic]byte, m.allocator)
	}

	append(&m.handles, Mock_Handle{path = path, open = true})
	return Handle(rawptr(uintptr(len(m.handles)))), .None
}

mock_write :: proc(user: rawptr, h: Handle, data: []byte) -> (int, FS_Error) {
	m := (^Mock_FS)(user)

	path, _, ok := mock_resolve(m, h)
	if !ok {
		return 0, .Invalid
	}

	mock_record_op(m, "write {} ({} bytes)", path, len(data))
	if m.fail_write {
		return 0, .Unknown
	}

	dyn := &m.files[path]
	append(dyn, ..data)
	return len(data), .None
}

mock_close :: proc(user: rawptr, h: Handle) -> FS_Error {
	m := (^Mock_FS)(user)

	path, rec, ok := mock_resolve(m, h)
	if !ok {
		return .Invalid
	}

	mock_record_op(m, "close {}", path)
	rec.open = false
	return .None
}

mock_size :: proc(user: rawptr, h: Handle) -> (i64, FS_Error) {
	m := (^Mock_FS)(user)

	path, _, ok := mock_resolve(m, h)
	if !ok {
		return 0, .Invalid
	}

	mock_record_op(m, "size {}", path)
	return i64(len(m.files[path])), .None
}

mock_rename :: proc(user: rawptr, from, to: string) -> FS_Error {
	m := (^Mock_FS)(user)

	mock_record_op(m, "rename {} -> {}", from, to)

	buf, ok := m.files[from]
	if !ok {
		return .Not_Found
	}
	from_key, _ := mock_find_key(m, from)
	delete_key(&m.files, from)
	delete(from_key, m.allocator)

	// Rotation never renames onto an existing path, but be defensive: replace.
	if old, has := m.files[to]; has {
		old_key, _ := mock_find_key(m, to)
		delete(old)
		delete_key(&m.files, to)
		delete(old_key, m.allocator)
	}

	key := strings.clone(to, m.allocator)
	m.files[key] = buf
	return .None
}

mock_remove :: proc(user: rawptr, path: string) -> FS_Error {
	m := (^Mock_FS)(user)

	mock_record_op(m, "remove {}", path)

	buf, ok := m.files[path]
	if !ok {
		return .Not_Found
	}
	key, _ := mock_find_key(m, path)
	delete(buf)
	delete_key(&m.files, path)
	delete(key, m.allocator)
	return .None
}

// mock_content returns a copy (with allocator) of a mock file's contents.
mock_content :: proc(m: ^Mock_FS, path: string) -> (content: string, ok: bool) {
	buf, found := m.files[path]
	if !found {
		return "", false
	}
	return string(buf[:]), true
}

// make_file_config builds a silent, plain-message config driving the mock FS.
make_file_config :: proc(m: ^Mock_FS, path: string, max_size: i64, max_backups: int) -> Config {
	cfg := default_config()
	cfg.to_stderr = false
	cfg.level = .Debug
	cfg.timestamp = false
	cfg.level_tag = false
	cfg.source = false
	cfg.file = File_Config {
		path        = path,
		max_size    = max_size,
		max_backups = max_backups,
		fs          = mock_fs(m),
	}
	return cfg
}

// seed_mock_file pre-populates a file so append-on-open semantics can be
// exercised (existing content must count toward rotation).
seed_mock_file :: proc(m: ^Mock_FS, path, content: string) {
	if _, exists := m.files[path]; !exists {
		key := strings.clone(path, m.allocator)
		m.files[key] = make([dynamic]byte, m.allocator)
	}
	dyn := &m.files[path]
	append(dyn, ..transmute([]byte)content)
}

ops_equal :: proc(ops: [dynamic]string, want: ..string) -> bool {
	if len(ops) != len(want) {
		return false
	}
	for i in 0 ..< len(ops) {
		if ops[i] != want[i] {
			return false
		}
	}
	return true
}

@(test)
test_file_write_appends_to_mock :: proc(t: ^testing.T) {
	m: Mock_FS
	mock_init(&m)
	defer mock_destroy(&m)

	cfg := make_file_config(&m, "app.log", 0, 0)

	l: Logger
	err := create(&l, cfg)
	testing.expect(t, err == .None, "create should succeed")
	defer destroy(&l)

	info(&l, "AAAA")
	info(&l, "BBBB")

	content, ok := mock_content(&m, "app.log")
	testing.expect(t, ok, "app.log exists")
	if ok {
		defer delete(content)
		testing.expectf(t, content == "AAAA\nBBBB\n", "got %q", content)
	}

	testing.expect(t, l.rotations == 0, "no rotation without max_size")
	_, has_backup := m.files["app.log.1"]
	testing.expect(t, !has_backup, "no backup created")
	testing.expect(t, l.dropped == 0, "nothing dropped")
}

@(test)
test_append_resume_counts_existing_size :: proc(t: ^testing.T) {
	m: Mock_FS
	mock_init(&m)
	defer mock_destroy(&m)

	seed_mock_file(&m, "app.log", "PRE\n")

	cfg := make_file_config(&m, "app.log", 7, 1)

	l: Logger
	err := create(&l, cfg)
	testing.expect(t, err == .None, "create should succeed")
	defer destroy(&l)

	info(&l, "X")
	info(&l, "Y")

	// The pre-existing 4 bytes ("PRE\n") mean the first record brings the file
	// to 6 <= 7, and the second crosses 6+2=8 > 7, so it must rotate carrying
	// the old content into app.log.1.
	content, _ := mock_content(&m, "app.log")
	defer delete(content)
	testing.expectf(t, content == "Y\n", "active got %q", content)

	backup, ok := mock_content(&m, "app.log.1")
	testing.expect(t, ok, "backup .1 exists")
	if ok {
		defer delete(backup)
		testing.expectf(t, backup == "PRE\nX\n", "backup got %q", backup)
	}
	testing.expect(t, l.rotations == 1, "one rotation")
}

@(test)
test_rotation_full_sequence :: proc(t: ^testing.T) {
	m: Mock_FS
	mock_init(&m)
	defer mock_destroy(&m)

	cfg := make_file_config(&m, "app.log", 12, 3)

	l: Logger
	err := create(&l, cfg)
	testing.expect(t, err == .None, "create should succeed")
	defer destroy(&l)

	msgs := [7]string{"AAAA", "BBBB", "CCCC", "DDDD", "EEEE", "FFFF", "GGGG"}
	for msg in msgs {
		info(&l, "{}", msg)
	}

	expect_ops := []string {
		// create: 5-byte records, rotate when size would exceed 12
		"open app.log",
		"size app.log",
		"write app.log (5 bytes)",
		"write app.log (5 bytes)",
		// rotation #1 (records A+B -> .1)
		"close app.log",
		"remove app.log.3",
		"rename app.log.2 -> app.log.3",
		"rename app.log.1 -> app.log.2",
		"rename app.log -> app.log.1",
		"open app.log",
		"size app.log",
		"write app.log (5 bytes)",
		"write app.log (5 bytes)",
		// rotation #2 (records A..D -> .1, A+B -> .2)
		"close app.log",
		"remove app.log.3",
		"rename app.log.2 -> app.log.3",
		"rename app.log.1 -> app.log.2",
		"rename app.log -> app.log.1",
		"open app.log",
		"size app.log",
		"write app.log (5 bytes)",
		"write app.log (5 bytes)",
		// rotation #3 (records E+F -> .1, A..D -> .2, A+B -> .3)
		"close app.log",
		"remove app.log.3",
		"rename app.log.2 -> app.log.3",
		"rename app.log.1 -> app.log.2",
		"rename app.log -> app.log.1",
		"open app.log",
		"size app.log",
		"write app.log (5 bytes)",
	}
	testing.expectf(t, ops_equal(m.ops, ..expect_ops), "ops:\n{}", m.ops)

	testing.expect(t, l.rotations == 3, fmt.tprintf("expected 3 rotations, got {}", l.rotations))

	assert_rotation_contents(t, &m)
}

// assert_rotation_contents checks the exact final layout after 3 rotations
// with max_size=12 and max_backups=3 of the records A..G.
assert_rotation_contents :: proc(t: ^testing.T, m: ^Mock_FS) {
	wants := [4]struct {
		file, want: string,
	} {
		{file = "app.log", want = "GGGG\n"},
		{file = "app.log.1", want = "EEEE\nFFFF\n"},
		{file = "app.log.2", want = "CCCC\nDDDD\n"},
		{file = "app.log.3", want = "AAAA\nBBBB\n"},
	}

	for w in wants {
		got, ok := mock_content(m, w.file)
		testing.expect(t, ok, fmt.tprintf("{} exists", w.file))
		if ok {
			defer delete(got)
			testing.expectf(t, got == w.want, "%s got %q, want %q", w.file, got, w.want)
		}
	}

	_, has_more := m.files["app.log.4"]
	testing.expect(t, !has_more, "no backup beyond max_backups")
}

@(test)
test_rotation_zero_backups :: proc(t: ^testing.T) {
	m: Mock_FS
	mock_init(&m)
	defer mock_destroy(&m)

	cfg := make_file_config(&m, "app.log", 7, 0)

	l: Logger
	err := create(&l, cfg)
	testing.expect(t, err == .None, "create should succeed")
	defer destroy(&l)

	info(&l, "AAAA")
	info(&l, "BBBB")
	info(&l, "CCCC")

	expect_ops := []string {
		"open app.log",
		"size app.log",
		"write app.log (5 bytes)",
		"close app.log",
		"remove app.log",
		"open app.log",
		"size app.log",
		"write app.log (5 bytes)",
		"close app.log",
		"remove app.log",
		"open app.log",
		"size app.log",
		"write app.log (5 bytes)",
	}
	testing.expectf(t, ops_equal(m.ops, ..expect_ops), "ops:\n{}", m.ops)

	content, ok := mock_content(&m, "app.log")
	testing.expect(t, ok, "app.log exists")
	if ok {
		defer delete(content)
		testing.expectf(t, content == "CCCC\n", "active got %q", content)
	}
	_, has_backup := m.files["app.log.1"]
	testing.expect(t, !has_backup, "no .1 backup with max_backups <= 0")
	testing.expect(t, l.rotations == 2, "two rotations")
}

@(test)
test_rotation_single_backup :: proc(t: ^testing.T) {
	m: Mock_FS
	mock_init(&m)
	defer mock_destroy(&m)

	cfg := make_file_config(&m, "app.log", 7, 1)

	l: Logger
	err := create(&l, cfg)
	testing.expect(t, err == .None, "create should succeed")
	defer destroy(&l)

	info(&l, "AAAA")
	info(&l, "BBBB")
	info(&l, "CCCC")

	expect_ops := []string {
		"open app.log",
		"size app.log",
		"write app.log (5 bytes)",
		"close app.log",
		"remove app.log.1",
		"rename app.log -> app.log.1",
		"open app.log",
		"size app.log",
		"write app.log (5 bytes)",
		"close app.log",
		"remove app.log.1",
		"rename app.log -> app.log.1",
		"open app.log",
		"size app.log",
		"write app.log (5 bytes)",
	}
	testing.expectf(t, ops_equal(m.ops, ..expect_ops), "ops:\n{}", m.ops)

	content, _ := mock_content(&m, "app.log")
	defer delete(content)
	testing.expectf(t, content == "CCCC\n", "active got %q", content)

	backup, ok := mock_content(&m, "app.log.1")
	testing.expect(t, ok, "backup .1 exists")
	if ok {
		defer delete(backup)
		testing.expectf(t, backup == "BBBB\n", "backup got %q", backup)
	}
	testing.expect(t, l.rotations == 2, "two rotations")
}

@(test)
test_oversized_line_does_not_rotate_in_place :: proc(t: ^testing.T) {
	m: Mock_FS
	mock_init(&m)
	defer mock_destroy(&m)

	// max_size smaller than a single message: the line is written in full, and
	// rotation happens on the *following* record (never inside the write).
	cfg := make_file_config(&m, "app.log", 4, 1)

	l: Logger
	err := create(&l, cfg)
	testing.expect(t, err == .None, "create should succeed")
	defer destroy(&l)

	info(&l, "HELLO WORLD")
	info(&l, "x")

	content, _ := mock_content(&m, "app.log")
	defer delete(content)
	testing.expectf(t, content == "x\n", "active got %q", content)

	backup, ok := mock_content(&m, "app.log.1")
	testing.expect(t, ok, "backup .1 exists")
	if ok {
		defer delete(backup)
		testing.expectf(t, backup == "HELLO WORLD\n", "backup got %q", backup)
	}
	testing.expect(t, l.rotations == 1, "exactly one rotation")
}

@(test)
test_init_open_failure :: proc(t: ^testing.T) {
	m: Mock_FS
	mock_init(&m)
	defer mock_destroy(&m)
	m.fail_open = true

	cfg := make_file_config(&m, "app.log", 0, 0)

	l: Logger
	err := create(&l, cfg)
	testing.expect(t, err == .Unknown, "create reports the open failure")
	testing.expect(t, !l.file.open, "file sink stays closed")
	testing.expect(t, l.file.last_error == .Unknown, "last_error recorded")

	// The logger remains usable for its other sinks (none here, so silently),
	// and the record is not counted as dropped.
	info(&l, "still works")
	testing.expect(t, l.dropped == 0, "record was not dropped")

	destroy(&l)
	testing.expect(t, !l.file.open, "destroy tolerates a closed file sink")
}

@(test)
test_write_failure_closes_file_sink :: proc(t: ^testing.T) {
	m: Mock_FS
	mock_init(&m)
	defer mock_destroy(&m)
	m.fail_write = true

	cfg := make_file_config(&m, "app.log", 0, 0)

	l: Logger
	err := create(&l, cfg)
	testing.expect(t, err == .None, "create should succeed")
	defer destroy(&l)

	info(&l, "A")
	info(&l, "B")

	testing.expect(t, !l.file.open, "file sink closed after write failure")
	testing.expect(t, l.file.last_error == .Unknown, "write failure recorded")

	// Exactly one open/size/write/close; the second record must not retry.
	testing.expectf(
		t,
		ops_equal(
			m.ops,
			"open app.log",
			"size app.log",
			"write app.log (2 bytes)",
			"close app.log",
		),
		"ops:\n{}",
		m.ops,
	)
}

@(test)
test_rotation_leak_check :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	mem.tracking_allocator_init(&track, context.allocator)
	defer mem.tracking_allocator_destroy(&track)
	context.allocator = mem.tracking_allocator(&track)

	m: Mock_FS
	mock_init(&m)
	defer mock_destroy(&m)

	cfg := make_file_config(&m, "app.log", 7, 2)

	l: Logger
	err := create(&l, cfg)
	testing.expect(t, err == .None, "create should succeed")

	msgs := [5]string{"AAAA", "BBBB", "CCCC", "DDDD", "EEEE"}
	for msg in msgs {
		info(&l, "{}", msg)
	}

	destroy(&l)
	mock_destroy(&m)

	testing.expect(t, len(track.allocation_map) == 0, "no live allocations after teardown")
	testing.expect(t, len(track.bad_free_array) == 0, "no bad frees")
}

cleanup_real_paths :: proc(path: string) {
	suffixes := [3]string{"", ".1", ".2"}
	for suffix in suffixes {
		os.remove(fmt.tprintf("{}{}", path, suffix))
	}
}

// The real-filesystem test (os.* behind OS_FS) proves the OS layer round-trips:
// append semantics, size seeding, and on-disk renames. It writes to the OS temp
// directory and cleans up after itself, so `git status` stays clean.

@(test)
test_real_fs_rotation_roundtrip :: proc(t: ^testing.T) {
	dir, terr := os.temp_directory(context.temp_allocator)
	testing.expect(t, terr == nil, "temp directory available")
	if terr != nil {
		return
	}

	path := fmt.tprintf("{}/dssodinlib_logger_rotation_test.log", dir)
	cleanup_real_paths(path)
	defer cleanup_real_paths(path)

	cfg := default_config()
	cfg.to_stderr = false
	cfg.level = .Debug
	cfg.timestamp = false
	cfg.level_tag = false
	cfg.source = false
	cfg.file = File_Config {
		path        = path,
		max_size    = 12,
		max_backups = 2,
		// fs left zero: the OS filesystem is used.
	}

	l: Logger
	err := create(&l, cfg)
	testing.expect(t, err == .None, fmt.tprintf("create should succeed, got {}", err))
	if err != .None {
		return
	}
	defer destroy(&l)

	msgs := [7]string{"AAAA", "BBBB", "CCCC", "DDDD", "EEEE", "FFFF", "GGGG"}
	for msg in msgs {
		info(&l, "{}", msg)
	}

	testing.expect(t, l.rotations == 3, fmt.tprintf("expected 3 rotations, got {}", l.rotations))

	wants := [3]struct {
		file, want: string,
	} {
		{file = fmt.tprintf("{}.2", path), want = "CCCC\nDDDD\n"},
		{file = fmt.tprintf("{}.1", path), want = "EEEE\nFFFF\n"},
		{file = path, want = "GGGG\n"},
	}

	for w in wants {
		data, rerr := os.read_entire_file(w.file, context.temp_allocator)
		testing.expect(t, rerr == nil, fmt.tprintf("read {}", w.file))
		if rerr == nil {
			testing.expectf(
				t,
				string(data) == w.want,
				"%s got %q, want %q",
				w.file,
				string(data),
				w.want,
			)
		}
	}
}
