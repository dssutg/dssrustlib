/*
The filesystem seam: every file operation the logger performs is routed
through the `FS` trait (Odin: vtable), so size-based rotation can be tested against an
in-memory mock without touching the disk.

(Rust port note: Odin's `Handle :: distinct rawptr` becomes an integer id —
the mock stores `index+1` exactly as before and the OS implementation keeps a
side table of boxed files; `Handle(0)` is the nil-handle, mirroring a zero
`rawptr`.)
*/

// Handle is an opaque reference to an open file as returned by an `FS.open`
// call (the OS implementation boxes the underlying file; the mock uses an
// index into its handle table). A nil (zero) handle means "no file".
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Handle(pub i64);

impl Handle {
    pub fn nil() -> Handle {
        Handle(0)
    }
    pub fn is_nil(self) -> bool {
        self.0 == 0
    }
}

// FS_Error is a compact, platform-free error set reported through the `FS`
// trait. The real filesystem implementation maps operating-system errors onto
// it; mocks return it directly.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FS_Error {
    // None is success.
    #[default]
    None = 0,
    // Unknown is any error that could not be better classified.
    Unknown,
    // Not_Found means the path does not exist (expected during rotation when
    // an intermediate backup has not been created yet).
    Not_Found,
    // Already_Exists means the path exists but was expected not to.
    Already_Exists,
    // Permission_Denied means access to the path was denied.
    Permission_Denied,
    // Invalid means the handle is closed, out of range, or otherwise invalid.
    Invalid,
}

// FS is the filesystem vtable used by the file sink (Rust: trait object).
// Odin passed `user: rawptr` back to every procedure — `&mut self` plays the
// same role. `FS: Send + Sync` so a `Logger` can be shared across threads.
//
// All six operations must be implemented when a custom `FS` is used. The read
// size of a freshly opened file must be queryable through `size` so
// already-written content counts toward rotation.
pub trait FS: Send + Sync {
    // open opens `path` for writing, creating and/or appending to it. The read
    // offset for `size` must observe the full file length (past content of an
    // existing file included).
    fn open(&mut self, path: &str) -> (Handle, FS_Error);
    // write appends `data` and returns the number of bytes written. A short
    // write with `.None` is treated as an internal error by the logger.
    fn write(&mut self, h: Handle, data: &[u8]) -> (i64, FS_Error);
    // close releases an open handle.
    fn close(&mut self, h: Handle) -> FS_Error;
    // size returns the current length in bytes of the file behind `h`.
    fn size(&mut self, h: Handle) -> (i64, FS_Error);
    // rename moves `from` to `to`, reporting `.Not_Found` when `from` does not
    // exist. The rotation code only ever renames into a destination that has
    // just been vacated or removed.
    fn rename(&mut self, from: &str, to: &str) -> FS_Error;
    // remove deletes `path`, reporting `.Not_Found` when it does not exist.
    fn remove(&mut self, path: &str) -> FS_Error;
}

// The shared FS handle a `Config`/`File_State` carries. Odin's zero `FS`
// ("all slots nil") maps to `None`.
pub type Fs_Ref = std::sync::Arc<std::sync::Mutex<dyn FS + Send + Sync>>;

// os_fs_open opens `path` for writing, creating it when missing and appending
// to it when present (past content is preserved and counted by `os_fs_size`).
fn os_fs_open(os: &mut OS_FS, path: &str) -> (Handle, FS_Error) {
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .append(true)
        .open(path); // os.open(path, {.Write, .Create, .Append}, …)
    let file = match file {
        Ok(f) => f,
        Err(err) => return (Handle::nil(), map_os_error(err)),
    };
    os.next_id += 1;
    os.files.insert(os.next_id, file);
    (Handle(os.next_id), FS_Error::None)
}

// os_fs_write appends `data` to the file behind `h`.
fn os_fs_write(os: &mut OS_FS, h: Handle, data: &[u8]) -> (i64, FS_Error) {
    let slot = os.files.get_mut(&h.0);
    let file = match slot {
        None => return (0, FS_Error::Invalid),
        Some(f) => f,
    };
    use std::io::Write;
    match file.write(data) {
        Ok(0) => (0, FS_Error::Unknown),
        Ok(n) => {
            if n != data.len() {
                (n as i64, FS_Error::Unknown)
            } else {
                (n as i64, FS_Error::None)
            }
        }
        Err(err) => (0, map_os_error(err)),
    }
}

// os_fs_close releases the file behind `h`.
fn os_fs_close(os: &mut OS_FS, h: Handle) -> FS_Error {
    match os.files.remove(&h.0) {
        Some(f) => {
            drop(f);
            FS_Error::None
        }
        None => FS_Error::Invalid,
    }
}

// os_fs_size returns the byte length of the file behind `h`.
fn os_fs_size(os: &mut OS_FS, h: Handle) -> (i64, FS_Error) {
    match os.files.get(&h.0) {
        Some(f) => match f.metadata() {
            Ok(md) => (md.len() as i64, FS_Error::None),
            Err(err) => (0, map_os_error(err)),
        },
        None => (0, FS_Error::Invalid),
    }
}

// os_fs_rename moves `from` to `to` (POSIX rename semantics; overwrites an
// existing destination).
fn os_fs_rename(_os: &mut OS_FS, from: &str, to: &str) -> FS_Error {
    match std::fs::rename(from, to) {
        Ok(()) => FS_Error::None,
        Err(err) => map_os_error(err),
    }
}

// os_fs_remove deletes `path`, mapping a missing file to `.Not_Found`.
fn os_fs_remove(_os: &mut OS_FS, path: &str) -> FS_Error {
    match std::fs::remove_file(path) {
        Ok(()) => FS_Error::None,
        Err(err) => map_os_error(err),
    }
}

// map_os_error converts a `std::io::Error` into a compact `FS_Error` — the
// Rust-land `map_os_error(os.Error)` with the same mapping arm structure.
pub fn map_os_error(err: std::io::Error) -> FS_Error {
    use std::io::ErrorKind;
    match err.kind() {
        // os.General_Error: .Not_Exist → .Not_Found; .Exist → .Already_Exists
        ErrorKind::NotFound => FS_Error::Not_Found,
        ErrorKind::AlreadyExists => FS_Error::Already_Exists,
        // io.Error: .Permission_Denied → .Permission_Denied
        ErrorKind::PermissionDenied => FS_Error::Permission_Denied,
        _ => FS_Error::Unknown,
    }
}

// OS_FS is the production filesystem backed by `std::fs`: append-mode file
// I/O with the operating system's rename/remove semantics.
//
// (Odin's `OS_FS` was a stateless vtable constant; the Rust impl boxes open
// files in a side table so `Handle`s stay integers like the mock's.)
pub struct OS_FS {
    files: std::collections::HashMap<i64, std::fs::File>,
    next_id: i64,
}

impl OS_FS {
    // OS_FS — build the production filesystem (stateless in Odin).
    pub fn new() -> OS_FS {
        OS_FS {
            files: std::collections::HashMap::new(),
            next_id: 0,
        }
    }
}

impl Default for OS_FS {
    fn default() -> Self {
        OS_FS::new()
    }
}

// OS_FS is the production filesystem backed by `core:os`: append-mode file
// I/O with the operating system's rename/remove semantics.
impl FS for OS_FS {
    fn open(&mut self, path: &str) -> (Handle, FS_Error) {
        os_fs_open(self, path)
    }
    fn write(&mut self, h: Handle, data: &[u8]) -> (i64, FS_Error) {
        os_fs_write(self, h, data)
    }
    fn close(&mut self, h: Handle) -> FS_Error {
        os_fs_close(self, h)
    }
    fn size(&mut self, h: Handle) -> (i64, FS_Error) {
        os_fs_size(self, h)
    }
    fn rename(&mut self, from: &str, to: &str) -> FS_Error {
        os_fs_rename(self, from, to)
    }
    fn remove(&mut self, path: &str) -> FS_Error {
        os_fs_remove(self, path)
    }
}
