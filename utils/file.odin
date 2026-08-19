package utils

import "core:encoding/json"
import "core:os"
import "core:path/filepath"
import "core:strings"

// FILE_PERM is the default file permission (rw-r--r--).
FILE_PERM :: 0o644

// DIR_PERM is the default directory permission (rwxr-xr-x).
DIR_PERM :: 0o755

// Json_Read_File_Error describes an error that occurred while reading a JSON file.
Json_Read_File_Error :: union #shared_nil {
	os.Error,
	json.Unmarshal_Error,
}

// Json_Write_File_Error describes an error that occurred while writing a JSON file.
Json_Write_File_Error :: union #shared_nil {
	os.Error,
	json.Marshal_Error,
}

// read_json_file reads a JSON file at path and unmarshals it into ptr.
// Returns a Json_Read_File_Error on failure.
read_json_file :: proc(
	path: string,
	ptr: ^$T,
	spec := json.DEFAULT_SPECIFICATION,
	allocator := context.allocator,
) -> Json_Read_File_Error {
	data, err := os.read_entire_file(path, allocator = allocator)
	defer delete(data, allocator)
	if err != nil {
		return err
	}
	return json.unmarshal(data, ptr, spec, allocator = allocator)
}

// write_json_file marshals v as pretty-printed JSON and writes it to the file
// at path. Returns a Json_Write_File_Error on failure.
write_json_file :: proc(
	path: string,
	v: any,
	perm := os.Permissions_Read_All | {.Write_User},
	truncate := true,
) -> Json_Write_File_Error {
	opt := json.Marshal_Options {
		pretty = true,
	}
	flags := os.File_Flags{.Write, .Create}
	if truncate {
		flags |= {.Trunc}
	}
	f, err := os.open(path, flags, perm)
	if err != nil {
		return err
	}
	defer os.close(f)
	return json.marshal_to_writer(os.to_writer(f), v, &opt)
}

// remove_filename_extension returns the filename without its file extension.
remove_filename_extension :: proc(filename: string) -> string {
	return strings.trim_suffix(filename, filepath.ext(filename))
}

// is_filename_windows_reserved reports whether the provided filename
// is a reserved name on Windows. Such a name is not allowed to be used
// as filename. The provided name must be a trimmed base name only (no path),
// no trailing spaces/dots.
//
// The check is case-insensitive for these names:
//   - CON, PRN, AUX, NUL
//   - COM1, COM2, COM3, COM4, COM5, COM6, COM7, COM8, COM9
//   - LPT1, LPT2, LPT3, LPT4, LPT5, LPT6, LPT7, LPT8, LPT9
is_filename_windows_reserved :: proc(name: string) -> bool {
	// Match the filename as fast as possible. This is not pretty but fast.
	// It can be even faster though if we utilized SIMD and bit tricks.
	switch len(name) {
	case 3:
		switch name[0] {
		case 'c', 'C':
			// CON
			if (name[1] == 'o' || name[1] == 'O') && (name[2] == 'n' || name[2] == 'N') {
				return true
			}
		case 'p', 'P':
			// PRN
			if (name[1] == 'r' || name[1] == 'R') && (name[2] == 'n' || name[2] == 'N') {
				return true
			}
		case 'a', 'A':
			// AUX
			if (name[1] == 'u' || name[1] == 'U') && (name[2] == 'x' || name[2] == 'X') {
				return true
			}
		case 'n', 'N':
			// NUL
			if (name[1] == 'u' || name[1] == 'U') && (name[2] == 'l' || name[2] == 'L') {
				return true
			}
		}
	case 4:
		switch name[0] {
		case 'c', 'C':
			// COM1 .. COM9
			if (name[1] == 'o' || name[1] == 'O') && (name[2] == 'm' || name[2] == 'M') {
				num := name[3]
				if num >= '1' && num <= '9' {
					return true
				}
			}
		case 'l', 'L':
			// LPT1 .. LPT9
			if (name[1] == 'p' || name[1] == 'P') && (name[2] == 't' || name[2] == 'T') {
				num := name[3]
				if num >= '1' && num <= '9' {
					return true
				}
			}
		}
	}
	return false
}

// is_illegal_windows_filename_char reports whether the provided
// character cannot be part of filename on Windows.
// The invalid characters are:
// '/', '\\', '<', '>', ':', '"', '|', '?', '*'.
is_illegal_windows_filename_char :: proc(c: rune) -> bool {
	switch c {
	case '/', '\\', '<', '>', ':', '"', '|', '?', '*':
		return true
	case:
		return false
	}
}

// sanitize_string_to_filename converts s to filename with appended extension.
// The final name is at most 255 bytes. If the sanitied name is empty,
// "file" is returned. The extension must be a valid non-empty ASCII string
// that starts with dot.
sanitize_string_to_filename :: proc(
	s, extension: string,
	allocator := context.allocator,
) -> string {
	b := strings.builder_make_len_cap(0, len(s), allocator)

	for r in s {
		switch {
		case is_ascii_control(r):
			continue
		case is_illegal_windows_filename_char(r):
			strings.write_rune(&b, ' ')
		case:
			strings.write_rune(&b, r)
		}
	}

	collapsed := string_collapse_spaces(strings.to_string(b), allocator)

	collapsed = truncate_string_bytes(collapsed, 255 - len(extension))

	components := []string{collapsed == "" ? "file" : collapsed, extension}

	return strings.concatenate(components, allocator = allocator)
}
