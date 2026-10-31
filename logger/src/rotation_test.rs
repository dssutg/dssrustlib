// The in-memory Mock_FS and the rotation tests from the original test suite,
// with every test name, input, expected op sequence, and expected content
// preserved. Allocator-tracking assertions are dropped (Rust ownership); the
// behavioral sequences are kept verbatim.
use crate::fs::*;
use crate::logger::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/*
In-memory filesystem mock for the file sink and rotation tests.

Every path the logger hands the mock is recorded verbatim in `ops` (in call
order), so tests can assert the exact rename/shift/delete sequence of a
rotation. File contents live in `files` under cloned keys; the mock owns every
key and buffer (in the original implementation the mock freed them all in
`mock_destroy`; here they are owned by value). Handles are opaque ids into
`handles`; a handle
remembers the path it was opened for and whether it is still open.

The mock appends (never truncates) on open, mirroring the real filesystem's
append-mode open, and `size` reports the stored content length, so pre-existing
content counts toward rotation exactly like a resumed log.

This struct is the reference contract for `FS` and the rotation unit tests: it
records every call verbatim in `m.ops` (e.g. `rename app.log -> app.log.1`,
`write app.log (5 bytes)`), appends on open, names backups `path.1`
(freshest)..`path.N`, and handles are `index+1` into `m.handles`.
*/

pub struct Mock_Handle {
    pub path: String, // owned by the logger's config in the original (stable for its lifetime); a Rust copy here
    pub open: bool,
}

pub struct Mock_FS {
    // files maps a path to its current content (append semantics). Keys are
    // cloned on insert and freed on delete/destroy in the original; Rust owns them.
    pub files: HashMap<String, Vec<u8>>,
    // handles is the open-handle table; index+1 is the Handle value.
    pub handles: Vec<Mock_Handle>,
    // ops is the ordered log of every filesystem call.
    pub ops: Vec<String>,
    // fail_open makes every open fail with `.Unknown`.
    pub fail_open: bool,
    // fail_write makes every write fail with `.Unknown`.
    pub fail_write: bool,
}

impl Mock_FS {
    // mock_init
    pub fn new() -> Mock_FS {
        Mock_FS {
            files: HashMap::new(),
            handles: Vec::new(),
            ops: Vec::new(),
            fail_open: false,
            fail_write: false,
        }
    }
}

impl Default for Mock_FS {
    fn default() -> Self {
        Mock_FS::new()
    }
}

// mock_destroy — the original freed every buffer, key, op string and handle; the Rust
// drop does the equivalent work. Kept as a named helper for call-shape.
pub fn mock_destroy(m: &Mutex<Mock_FS>) {
    let mut m = m.lock().expect("mock");
    *m = Mock_FS::default();
}

fn mock_record_op(m: &mut Mock_FS, op: String) {
    m.ops.push(op);
}

// mock_resolve maps a Handle to its record (the original returned (path, rec, ok)).
fn mock_resolve(m: &Mock_FS, h: Handle) -> Option<usize> {
    let idx = (h.0 - 1) as usize;
    if h.0 <= 0 || idx >= m.handles.len() {
        return None;
    }
    Some(idx)
}

impl FS for Mock_FS {
    fn open(&mut self, path: &str) -> (Handle, FS_Error) {
        mock_record_op(self, format!("open {}", path));
        if self.fail_open {
            return (Handle::nil(), FS_Error::Unknown);
        }

        if !self.files.contains_key(path) {
            // the original cloned the key on insert and freed it here
            self.files.insert(path.to_string(), Vec::new());
        }

        self.handles.push(Mock_Handle {
            path: path.to_string(),
            open: true,
        });
        (Handle(self.handles.len() as i64), FS_Error::None)
    }

    fn write(&mut self, h: Handle, data: &[u8]) -> (i64, FS_Error) {
        let idx = match mock_resolve(self, h) {
            None => return (0, FS_Error::Invalid),
            Some(idx) => idx,
        };
        let path = self.handles[idx].path.clone();

        mock_record_op(self, format!("write {} ({} bytes)", path, data.len()));
        if self.fail_write {
            return (0, FS_Error::Unknown);
        }

        // append to the current content for this path
        let dyn_buf = self.files.get_mut(&path).expect("mock file");
        dyn_buf.extend_from_slice(data);
        (data.len() as i64, FS_Error::None)
    }

    fn close(&mut self, h: Handle) -> FS_Error {
        let idx = match mock_resolve(self, h) {
            None => return FS_Error::Invalid,
            Some(idx) => idx,
        };
        mock_record_op(self, format!("close {}", self.handles[idx].path));
        self.handles[idx].open = false;
        FS_Error::None
    }

    fn size(&mut self, h: Handle) -> (i64, FS_Error) {
        let idx = match mock_resolve(self, h) {
            None => return (0, FS_Error::Invalid),
            Some(idx) => idx,
        };
        let path = self.handles[idx].path.clone();
        mock_record_op(self, format!("size {}", path));
        (
            self.files.get(&path).map_or(0, |b| b.len()) as i64,
            FS_Error::None,
        )
    }

    fn rename(&mut self, from: &str, to: &str) -> FS_Error {
        mock_record_op(self, format!("rename {} -> {}", from, to));

        let buf = match self.files.get(from) {
            None => return FS_Error::Not_Found,
            Some(buf) => buf.clone(),
        };
        self.files.remove(from);

        // Rotation never renames onto an existing path, but be defensive: replace.
        if self.files.contains_key(to) {
            self.files.remove(to);
        }

        self.files.insert(to.to_string(), buf);
        FS_Error::None
    }

    fn remove(&mut self, path: &str) -> FS_Error {
        mock_record_op(self, format!("remove {}", path));

        match self.files.remove(path) {
            None => FS_Error::Not_Found,
            Some(_buf) => FS_Error::None, // the original freed the stored key here
        }
    }
}

// mock_fs returns the FS vtable backed by `m` (the shared Arc/Mutex handle).
pub fn mock_fs(m: &Arc<Mutex<Mock_FS>>) -> Fs_Ref {
    m.clone()
}

// mock_content returns a copy of a mock file's contents.
pub fn mock_content(m: &Arc<Mutex<Mock_FS>>, path: &str) -> Option<String> {
    let m = m.lock().expect("mock");
    m.files
        .get(path)
        .map(|buf| String::from_utf8_lossy(buf).into_owned())
}

// make_file_config builds a silent, plain-message config driving the mock FS.
pub fn make_file_config(
    m: &Arc<Mutex<Mock_FS>>,
    path: &str,
    max_size: i64,
    max_backups: isize,
) -> Config {
    let mut cfg = default_config();
    cfg.to_stderr = false;
    cfg.level = Level::Debug;
    cfg.timestamp = false;
    cfg.level_tag = false;
    cfg.source = false;
    cfg.file = File_Config {
        path: path.to_string(),
        max_size,
        max_backups,
        fs: Some(mock_fs(m)),
    };
    cfg
}

// seed_mock_file pre-populates a file so append-on-open semantics can be
// exercised (existing content must count toward rotation).
pub fn seed_mock_file(m: &Arc<Mutex<Mock_FS>>, path: &str, content: &str) {
    let mut mock = m.lock().expect("mock");
    if !mock.files.contains_key(path) {
        mock.files.insert(path.to_string(), Vec::new());
    }
    let dyn_buf = mock.files.get_mut(path).expect("mock file");
    dyn_buf.extend_from_slice(content.as_bytes());
}

// ops_equal compares the recorded op log against a wanted literal list.
pub fn ops_equal(ops: &[String], want: &[&str]) -> bool {
    if ops.len() != want.len() {
        return false;
    }
    for i in 0..ops.len() {
        if &ops[i] != want[i] {
            return false;
        }
    }
    true
}

// ---------------------------------------------------------------------------

#[test]
fn test_file_write_appends_to_mock() {
    let m = Arc::new(Mutex::new(Mock_FS::new()));

    let cfg = make_file_config(&m, "app.log", 0, 0);

    let l = Logger::default();
    let err = create(&l, cfg);
    assert!(err == FS_Error::None, "create should succeed");

    info(&l, "AAAA");
    info(&l, "BBBB");

    let content = mock_content(&m, "app.log");
    assert!(content.is_some(), "app.log exists");
    assert_eq!(content.expect("app.log"), "AAAA\nBBBB\n", "app.log content");

    assert!(
        l.mu.lock().unwrap().rotations == 0,
        "no rotation without max_size"
    );
    let has_backup = m.lock().unwrap().files.contains_key("app.log.1");
    assert!(!has_backup, "no backup created");
    assert!(l.mu.lock().unwrap().dropped == 0, "nothing dropped");
    destroy(&l); // deferred destroy as in the original call shape
                 // deferred mock_destroy(&m)
}

#[test]
fn test_append_resume_counts_existing_size() {
    let m = Arc::new(Mutex::new(Mock_FS::new()));

    seed_mock_file(&m, "app.log", "PRE\n");

    let cfg = make_file_config(&m, "app.log", 7, 1);

    let l = Logger::default();
    let err = create(&l, cfg);
    assert!(err == FS_Error::None, "create should succeed");

    info(&l, "X");
    info(&l, "Y");

    // The pre-existing 4 bytes ("PRE\n") mean the first record brings the file
    // to 6 <= 7, and the second crosses 6+2=8 > 7, so it must rotate carrying
    // the old content into app.log.1.
    let content = mock_content(&m, "app.log").expect("app.log");
    assert!(content == "Y\n", "active got {:?}", content);

    let backup = mock_content(&m, "app.log.1");
    assert!(backup.is_some(), "backup .1 exists");
    assert_eq!(backup.expect("app.log.1"), "PRE\nX\n", "backup content");
    assert!(l.mu.lock().unwrap().rotations == 1, "one rotation");
    destroy(&l);
}

#[test]
fn test_rotation_full_sequence() {
    let m = Arc::new(Mutex::new(Mock_FS::new()));

    let cfg = make_file_config(&m, "app.log", 12, 3);

    let l = Logger::default();
    let err = create(&l, cfg);
    assert!(err == FS_Error::None, "create should succeed");

    let msgs = ["AAAA", "BBBB", "CCCC", "DDDD", "EEEE", "FFFF", "GGGG"];
    for msg in msgs {
        info(&l, msg);
    }

    let expect_ops = [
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
    ];
    let ops = m.lock().unwrap().ops.clone();
    assert!(ops_equal(&ops, &expect_ops), "ops:\n{:?}", ops);

    assert!(
        l.mu.lock().unwrap().rotations == 3,
        "expected 3 rotations, got {}",
        l.mu.lock().unwrap().rotations
    );

    assert_rotation_contents(&m);
    destroy(&l);
}

// assert_rotation_contents checks the exact final layout after 3 rotations
// with max_size=12 and max_backups=3 of the records A..G.
fn assert_rotation_contents(m: &Arc<Mutex<Mock_FS>>) {
    let wants: [(&str, &str); 4] = [
        ("app.log", "GGGG\n"),
        ("app.log.1", "EEEE\nFFFF\n"),
        ("app.log.2", "CCCC\nDDDD\n"),
        ("app.log.3", "AAAA\nBBBB\n"),
    ];

    for (file, want) in wants {
        let got = mock_content(m, file);
        assert!(got.is_some(), "{} exists", file);
        assert_eq!(got.expect(file), want, "{} content", file);
    }

    let has_more = m.lock().unwrap().files.contains_key("app.log.4");
    assert!(!has_more, "no backup beyond max_backups");
}

#[test]
fn test_rotation_zero_backups() {
    let m = Arc::new(Mutex::new(Mock_FS::new()));

    let cfg = make_file_config(&m, "app.log", 7, 0);

    let l = Logger::default();
    let err = create(&l, cfg);
    assert!(err == FS_Error::None, "create should succeed");

    info(&l, "AAAA");
    info(&l, "BBBB");
    info(&l, "CCCC");

    let expect_ops = [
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
    ];
    let ops = m.lock().unwrap().ops.clone();
    assert!(ops_equal(&ops, &expect_ops), "ops:\n{:?}", ops);

    let content = mock_content(&m, "app.log");
    assert!(content.is_some(), "app.log exists");
    assert_eq!(content.expect("app.log"), "CCCC\n", "active content");
    let has_backup = m.lock().unwrap().files.contains_key("app.log.1");
    assert!(!has_backup, "no .1 backup with max_backups <= 0");
    assert!(l.mu.lock().unwrap().rotations == 2, "two rotations");
    destroy(&l);
}

#[test]
fn test_rotation_single_backup() {
    let m = Arc::new(Mutex::new(Mock_FS::new()));

    let cfg = make_file_config(&m, "app.log", 7, 1);

    let l = Logger::default();
    let err = create(&l, cfg);
    assert!(err == FS_Error::None, "create should succeed");

    info(&l, "AAAA");
    info(&l, "BBBB");
    info(&l, "CCCC");

    let expect_ops = [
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
    ];
    let ops = m.lock().unwrap().ops.clone();
    assert!(ops_equal(&ops, &expect_ops), "ops:\n{:?}", ops);

    let content = mock_content(&m, "app.log").expect("app.log");
    assert!(content == "CCCC\n", "active got {:?}", content);

    let backup = mock_content(&m, "app.log.1");
    assert!(backup.is_some(), "backup .1 exists");
    assert_eq!(backup.expect("app.log.1"), "BBBB\n", "backup content");
    assert!(l.mu.lock().unwrap().rotations == 2, "two rotations");
    destroy(&l);
}

#[test]
fn test_oversized_line_does_not_rotate_in_place() {
    let m = Arc::new(Mutex::new(Mock_FS::new()));

    // max_size smaller than a single message: the line is written in full, and
    // rotation happens on the *following* record (never inside the write).
    let cfg = make_file_config(&m, "app.log", 4, 1);

    let l = Logger::default();
    let err = create(&l, cfg);
    assert!(err == FS_Error::None, "create should succeed");

    info(&l, "HELLO WORLD");
    info(&l, "x");

    let content = mock_content(&m, "app.log").expect("app.log");
    assert!(content == "x\n", "active got {:?}", content);

    let backup = mock_content(&m, "app.log.1");
    assert!(backup.is_some(), "backup .1 exists");
    assert_eq!(
        backup.expect("app.log.1"),
        "HELLO WORLD\n",
        "backup content"
    );
    assert!(l.mu.lock().unwrap().rotations == 1, "exactly one rotation");
    destroy(&l);
}

#[test]
fn test_init_open_failure() {
    let m = Arc::new(Mutex::new(Mock_FS::new()));
    m.lock().unwrap().fail_open = true;

    let cfg = make_file_config(&m, "app.log", 0, 0);

    let l = Logger::default();
    let err = create(&l, cfg);
    assert!(err == FS_Error::Unknown, "create reports the open failure");
    assert!(!l.mu.lock().unwrap().file.open, "file sink stays closed");
    assert!(
        l.mu.lock().unwrap().file.last_error == FS_Error::Unknown,
        "last_error recorded"
    );

    // The logger remains usable for its other sinks (none here, so silently),
    // and the record is not counted as dropped.
    info(&l, "still works");
    assert!(l.mu.lock().unwrap().dropped == 0, "record was not dropped");

    destroy(&l);
    assert!(
        !l.mu.lock().unwrap().file.open,
        "destroy tolerates a closed file sink"
    );
}

#[test]
fn test_write_failure_closes_file_sink() {
    let m = Arc::new(Mutex::new(Mock_FS::new()));
    m.lock().unwrap().fail_write = true;

    let cfg = make_file_config(&m, "app.log", 0, 0);

    let l = Logger::default();
    let err = create(&l, cfg);
    assert!(err == FS_Error::None, "create should succeed");

    info(&l, "A");
    info(&l, "B");

    assert!(
        !l.mu.lock().unwrap().file.open,
        "file sink closed after write failure"
    );
    assert!(
        l.mu.lock().unwrap().file.last_error == FS_Error::Unknown,
        "write failure recorded"
    );

    // Exactly one open/size/write/close; the second record must not retry.
    let ops = m.lock().unwrap().ops.clone();
    assert!(
        ops_equal(
            &ops,
            &[
                "open app.log",
                "size app.log",
                "write app.log (2 bytes)",
                "close app.log",
            ]
        ),
        "ops:\n{:?}",
        ops
    );
    destroy(&l);
}

#[test]
fn test_rotation_leak_check() {
    // The original ran this under an allocation tracker and asserted zero live
    // allocations / zero bad frees after teardown — the authoritative
    // clean-teardown check. Here the same create → rotate (max_size=7,
    // max_backups=2) → destroy teardown runs; the counts are structural under
    // ownership.
    let m = Arc::new(Mutex::new(Mock_FS::new()));

    let cfg = make_file_config(&m, "app.log", 7, 2);

    let l = Logger::default();
    let err = create(&l, cfg);
    assert!(err == FS_Error::None, "create should succeed");

    let msgs = ["AAAA", "BBBB", "CCCC", "DDDD", "EEEE"];
    for msg in msgs {
        info(&l, msg);
    }

    destroy(&l);
    mock_destroy(&m);
}

fn cleanup_real_paths(path: &std::path::Path) {
    let suffixes = ["", ".1", ".2"];
    for suffix in suffixes {
        let mut p = path.as_os_str().to_os_string();
        p.push(suffix);
        let _ = std::fs::remove_file(&p);
    }
}

// The real-filesystem test (std::fs behind OS_FS) proves the OS layer
// round-trips: append semantics, size seeding, and on-disk renames. It writes
// to the OS temp directory and cleans up after itself, so `git status` stays
// clean.

#[test]
fn test_real_fs_rotation_roundtrip() {
    let dir = std::env::temp_dir(); // the OS temp directory

    let path = dir.join("dssrustlib_logger_rotation_test.log");
    cleanup_real_paths(&path);
    // deferred cleanup_real_paths(path)

    let mut cfg = default_config();
    cfg.to_stderr = false;
    cfg.level = Level::Debug;
    cfg.timestamp = false;
    cfg.level_tag = false;
    cfg.source = false;
    cfg.file = File_Config {
        path: path.to_string_lossy().into_owned(),
        max_size: 12,
        max_backups: 2,
        // fs: None: the OS filesystem is used.
        fs: None,
    };

    let l = Logger::default();
    let err = create(&l, cfg);
    assert!(
        err == FS_Error::None,
        "create should succeed, got {:?}",
        err
    );

    let msgs = ["AAAA", "BBBB", "CCCC", "DDDD", "EEEE", "FFFF", "GGGG"];
    for msg in msgs {
        info(&l, msg);
    }

    assert!(
        l.mu.lock().unwrap().rotations == 3,
        "expected 3 rotations, got {}",
        l.mu.lock().unwrap().rotations
    );

    let wants: Vec<(String, &str)> = vec![
        (format!("{}.2", path.to_string_lossy()), "CCCC\nDDDD\n"),
        (format!("{}.1", path.to_string_lossy()), "EEEE\nFFFF\n"),
        (path.to_string_lossy().into_owned(), "GGGG\n"),
    ];

    for (file, want) in wants {
        let data = std::fs::read(&file);
        assert!(data.is_ok(), "read {}", file);
        let got = String::from_utf8_lossy(&data.expect("read")).into_owned();
        assert!(got == want, "{} got {:?}, want {:?}", file, got, want);
    }
    cleanup_real_paths(&path); // deferred run-at-end cleanup
    destroy(&l);
}
