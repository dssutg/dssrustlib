/*
The file sink: opening, appending, and size-based rotation. All I/O goes
through the `FS` vtable so the rotation algorithm runs identically against the
real filesystem and against an in-memory test mock.

The rotation temp names (backup paths) are owned by the allocator passed in from
the `log` call and are released here before returning.
*/
package logger

import "core:fmt"

// open_log_file opens the configured file in append mode and seeds `size` with
// its current length so already-written content counts toward rotation. On any
// failure the handle is closed, `last_error` is set, and the error is returned.
@(private = "package")
open_log_file :: proc(l: ^Logger) -> FS_Error {
	st := &l.file
	path := l.config.file.path

	h, err := st.fs.open(st.fs.user, path)
	if err != .None {
		st.last_error = err
		return err
	}
	st.handle = h
	st.open = true

	size, serr := st.fs.size(st.fs.user, h)
	if serr != .None {
		st.last_error = serr
		_ = st.fs.close(st.fs.user, h)
		st.handle = nil
		st.open = false
		return serr
	}
	st.size = size
	return .None
}

// close_log_file closes the file sink handle, if open, and marks it closed.
@(private = "package")
close_log_file :: proc(l: ^Logger) {
	st := &l.file
	if !st.open {
		return
	}
	_ = st.fs.close(st.fs.user, st.handle)
	st.handle = nil
	st.open = false
}

// write_log_file appends a formatted `line` to the file sink, rotating first
// when needed. Failures are recorded in `l.file.last_error` and close the
// file; subsequent records skip the file sink.
@(private = "package")
write_log_file :: proc(l: ^Logger, line: string, allocator := context.allocator) {
	st := &l.file
	cfg := l.config.file

	if cfg.max_size > 0 && st.size > 0 && st.size + i64(len(line)) > cfg.max_size {
		if rotate_log_file(l, allocator) != .None {
			return
		}
	}

	n, err := st.fs.write(st.fs.user, st.handle, transmute([]byte)line)
	if err != .None {
		st.last_error = err
		close_log_file(l)
		return
	}
	if n != len(line) {
		st.last_error = .Unknown
		close_log_file(l)
		return
	}
	st.size += i64(n)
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
@(private = "package")
rotate_log_file :: proc(l: ^Logger, allocator := context.allocator) -> FS_Error {
	st := &l.file
	cfg := l.config.file
	path := cfg.path

	close_log_file(l)

	if cfg.max_backups <= 0 {
		st.last_error = st.fs.remove(st.fs.user, path)
		if st.last_error != .None && st.last_error != .Not_Found {
			return st.last_error
		}
	} else {
		oldest := fmt.aprintf("{}.{}", path, cfg.max_backups, allocator = allocator)
		st.last_error = st.fs.remove(st.fs.user, oldest)
		delete(oldest, allocator)
		if st.last_error != .None && st.last_error != .Not_Found {
			return st.last_error
		}

		for i := cfg.max_backups - 1; i >= 1; i -= 1 {
			from := fmt.aprintf("{}.{}", path, i, allocator = allocator)
			to := fmt.aprintf("{}.{}", path, i + 1, allocator = allocator)
			err := st.fs.rename(st.fs.user, from, to)
			delete(from, allocator)
			delete(to, allocator)
			if err != .None && err != .Not_Found {
				st.last_error = err
				return err
			}
		}

		first := fmt.aprintf("{}.1", path, allocator = allocator)
		err := st.fs.rename(st.fs.user, path, first)
		delete(first, allocator)
		if err != .None && err != .Not_Found {
			st.last_error = err
			return err
		}
	}

	l.rotations += 1
	return open_log_file(l)
}
