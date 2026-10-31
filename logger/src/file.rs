/*
The file sink: opening, appending, and size-based rotation. All I/O goes
through the `FS` vtable so the rotation algorithm runs identically against the
real filesystem and against an in-memory test mock.

(Port note: the backup path strings were allocator-owned in the original
implementation, released before returning — here they are owned by value and
dropped at the same points.)
*/

use crate::fs::*;
use crate::logger::Log_Inner;

// open_log_file opens the configured file in append mode and seeds `size` with
// its current length so already-written content counts toward rotation. On any
// failure the handle is closed, `last_error` is set, and the error is returned.
pub(crate) fn open_log_file(inner: &mut Log_Inner) -> FS_Error {
    let path = inner.config.file.path.clone();
    let fs = inner.file.fs.clone().expect("file sink filesystem");

    let (h, err) = fs.lock().expect("fs mutex").open(&path);
    if err != FS_Error::None {
        inner.file.last_error = err;
        return err;
    }
    inner.file.handle = h;
    inner.file.open = true;

    let (size, serr) = fs.lock().expect("fs mutex").size(h);
    if serr != FS_Error::None {
        inner.file.last_error = serr;
        let _ = fs.lock().expect("fs mutex").close(h);
        inner.file.handle = Handle::nil();
        inner.file.open = false;
        return serr;
    }
    inner.file.size = size;
    FS_Error::None
}

// close_log_file closes the file sink handle, if open, and marks it closed.
pub(crate) fn close_log_file(inner: &mut Log_Inner) {
    if !inner.file.open {
        return;
    }
    let fs = inner.file.fs.clone().expect("file sink filesystem");
    let _ = fs.lock().expect("fs mutex").close(inner.file.handle);
    inner.file.handle = Handle::nil();
    inner.file.open = false;
}

// write_log_file appends a formatted `line` to the file sink, rotating first
// when needed. Failures are recorded in `l.file.last_error` and close the
// file; subsequent records skip the file sink.
pub(crate) fn write_log_file(inner: &mut Log_Inner, line: &str) {
    let fs = inner.file.fs.clone().expect("file sink filesystem");

    // rotate when max_size > 0, the tracked size is non-empty, and this line
    // would push the file past max_size
    let max_size = inner.config.file.max_size;
    if max_size > 0 && inner.file.size > 0 && inner.file.size + line.len() as i64 > max_size {
        if rotate_log_file(inner) != FS_Error::None {
            return;
        }
    }

    let (n, err) = fs
        .lock()
        .expect("fs mutex")
        .write(inner.file.handle, line.as_bytes());
    if err != FS_Error::None {
        inner.file.last_error = err;
        close_log_file(inner);
        return;
    }
    if n != line.len() as i64 {
        inner.file.last_error = FS_Error::Unknown;
        close_log_file(inner);
        return;
    }
    inner.file.size += n;
}

// rotate_log_file performs one size-based rotation:
//
//	close    the active file,
//	max_backups <= 0: remove the active file; no backup is kept.
//	max_backups >= 1: remove path.max_backups (the oldest), shift
//	                   path.(N-1) .. path.1 one step up, then move the active
//	                   file to path.1.
//	reopen   the active path fresh and count the rotation.
//
// A `.Not_Found` on an intermediate step is expected (that backup simply does
// not exist yet) and is ignored; any other error aborts the rotation, leaving
// the file sink closed with `last_error` set.
pub(crate) fn rotate_log_file(inner: &mut Log_Inner) -> FS_Error {
    let fs = inner.file.fs.clone().expect("file sink filesystem");
    let path = inner.config.file.path.clone();
    let max_backups = inner.config.file.max_backups;

    close_log_file(inner);

    if max_backups <= 0 {
        let err = fs.lock().expect("fs mutex").remove(&path);
        inner.file.last_error = err;
        if err != FS_Error::None && err != FS_Error::Not_Found {
            return err;
        }
    } else {
        // oldest = path.max_backups (the oldest backup path, e.g. "app.log.3")
        let oldest = format!("{}.{}", path, max_backups);
        let err = fs.lock().expect("fs mutex").remove(&oldest);
        inner.file.last_error = err;
        drop(oldest);
        if err != FS_Error::None && err != FS_Error::Not_Found {
            return err;
        }

        // for i from max_backups - 1 down to 1 — shift
        // path.(N-1) -> path.N … path.1 -> path.2.
        let mut i = max_backups - 1;
        while i >= 1 {
            let from = format!("{}.{}", path, i);
            let to = format!("{}.{}", path, i + 1);
            let err = fs.lock().expect("fs mutex").rename(&from, &to);
            drop(from);
            drop(to);
            if err != FS_Error::None && err != FS_Error::Not_Found {
                inner.file.last_error = err;
                return err;
            }
            i -= 1;
        }

        let first = format!("{}.1", path);
        let err = fs.lock().expect("fs mutex").rename(&path, &first);
        drop(first);
        if err != FS_Error::None && err != FS_Error::Not_Found {
            inner.file.last_error = err;
            return err;
        }
    }

    inner.rotations += 1;
    open_log_file(inner)
}
