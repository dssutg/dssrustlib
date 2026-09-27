/*
The filesystem seam: every file operation the logger performs is routed
through the `FS` vtable, so size-based rotation can be tested against an
in-memory mock without touching the disk.
*/
package logger

import "core:io"
import "core:os"

// Handle is an opaque reference to an open file as returned by an `FS.open`
// call (a `^os.File` behind `OS_FS`, an index into mock data in tests).
Handle :: distinct rawptr

// FS_Error is a compact, platform-free error set reported through the `FS`
// vtable. The real filesystem implementation maps operating-system errors onto
// it; mocks return it directly.
FS_Error :: enum {
	// None is success.
	None,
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

// FS is the filesystem vtable used by the file sink. `user` is an opaque
// pointer passed back to every procedure (for a mock: the mock's own struct).
//
// The `open` slot is the only one inspected for validity: an `FS` whose `open`
// slot is nil is treated as "not provided" and replaced by `OS_FS`.
//
// All six slots must be populated when a custom `FS` is used. The read size of
// a freshly opened file must be queryable through `size` so already-written
// content counts toward rotation.
FS :: struct {
	// open opens `path` for writing, creating and/or appending to it. The read
	// offset for `size` must observe the full file length (past content of an
	// existing file included).
	open:   proc(user: rawptr, path: string) -> (Handle, FS_Error),
	// write appends `data` and returns the number of bytes written. A short
	// write with `.None` is treated as an internal error by the logger.
	write:  proc(user: rawptr, h: Handle, data: []byte) -> (int, FS_Error),
	// close releases an open handle.
	close:  proc(user: rawptr, h: Handle) -> FS_Error,
	// size returns the current length in bytes of the file behind `h`.
	size:   proc(user: rawptr, h: Handle) -> (i64, FS_Error),
	// rename moves `from` to `to`, reporting `.Not_Found` when `from` does not
	// exist. The rotation code only ever renames into a destination that has
	// just been vacated or removed.
	rename: proc(user: rawptr, from, to: string) -> FS_Error,
	// remove deletes `path`, reporting `.Not_Found` when it does not exist.
	remove: proc(user: rawptr, path: string) -> FS_Error,
	user:   rawptr,
}

// OS_FS is the production filesystem backed by `core:os`: append-mode file
// I/O with the operating system's rename/remove semantics.
OS_FS := FS {
	open   = os_fs_open,
	write  = os_fs_write,
	close  = os_fs_close,
	size   = os_fs_size,
	rename = os_fs_rename,
	remove = os_fs_remove,
}

// map_os_error converts an `os.Error` into a compact `FS_Error`.
@(private = "file")
map_os_error :: proc(err: os.Error) -> FS_Error {
	if err == nil {
		return .None
	}
	#partial switch e in err {
	case os.General_Error:
		#partial switch e {
		case .Not_Exist:
			return .Not_Found
		case .Exist:
			return .Already_Exists
		}
	case io.Error:
		if e == .Permission_Denied {
			return .Permission_Denied
		}
	}
	return .Unknown
}

// os_fs_open opens `path` for writing, creating it when missing and appending
// to it when present (past content is preserved and counted by `os_fs_size`).
@(private = "file")
os_fs_open :: proc(user: rawptr, path: string) -> (Handle, FS_Error) {
	f, err := os.open(path, {.Write, .Create, .Append}, os.Permissions_Read_All + {.Write_User})
	if err != nil {
		return nil, map_os_error(err)
	}
	return Handle(f), .None
}

// os_fs_write appends `data` to the file behind `h`.
@(private = "file")
os_fs_write :: proc(user: rawptr, h: Handle, data: []byte) -> (int, FS_Error) {
	n, err := os.write((^os.File)(rawptr(h)), data)
	if err != nil {
		return n, map_os_error(err)
	}
	if n != len(data) {
		return n, .Unknown
	}
	return n, .None
}

// os_fs_close releases the file behind `h`.
@(private = "file")
os_fs_close :: proc(user: rawptr, h: Handle) -> FS_Error {
	return map_os_error(os.close((^os.File)(rawptr(h))))
}

// os_fs_size returns the byte length of the file behind `h`.
@(private = "file")
os_fs_size :: proc(user: rawptr, h: Handle) -> (i64, FS_Error) {
	n, err := os.file_size((^os.File)(rawptr(h)))
	if err != nil {
		return n, map_os_error(err)
	}
	return n, .None
}

// os_fs_rename moves `from` to `to` (POSIX rename semantics; overwrites an
// existing destination).
@(private = "file")
os_fs_rename :: proc(user: rawptr, from, to: string) -> FS_Error {
	return map_os_error(os.rename(from, to))
}

// os_fs_remove deletes `path`, mapping a missing file to `.Not_Found`.
@(private = "file")
os_fs_remove :: proc(user: rawptr, path: string) -> FS_Error {
	return map_os_error(os.remove(path))
}
