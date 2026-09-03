package utils

import "base:runtime"
import "core:bytes"
import "core:encoding/json"
import "core:os"
import "core:path/filepath"
import "core:strings"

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
	data := os.read_entire_file(path, allocator = allocator) or_return
	defer delete(data, allocator)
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
	f := os.open(path, flags, perm) or_return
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
			return (name[1] == 'o' || name[1] == 'O') && (name[2] == 'n' || name[2] == 'N')
		case 'p', 'P':
			// PRN
			return (name[1] == 'r' || name[1] == 'R') && (name[2] == 'n' || name[2] == 'N')
		case 'a', 'A':
			// AUX
			return (name[1] == 'u' || name[1] == 'U') && (name[2] == 'x' || name[2] == 'X')
		case 'n', 'N':
			// NUL
			return (name[1] == 'u' || name[1] == 'U') && (name[2] == 'l' || name[2] == 'L')
		}
	case 4:
		switch name[0] {
		case 'c', 'C':
			// COM1 .. COM9
			return(
				(name[1] == 'o' || name[1] == 'O') &&
				(name[2] == 'm' || name[2] == 'M') &&
				(name[3] >= '1' && name[3] <= '9') \
			)
		case 'l', 'L':
			// LPT1 .. LPT9
			return(
				(name[1] == 'p' || name[1] == 'P') &&
				(name[2] == 't' || name[2] == 'T') &&
				(name[3] >= '1' && name[3] <= '9') \
			)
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
	}
	return false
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
	defer strings.builder_destroy(&b)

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

// Writes the file only if its on-disk content differs from data,
// preserving its modification time otherwise and avoiding wearing
// out the disk.
write_entire_file_if_content_differs :: proc(
	filename: string,
	data: []byte,
	allocator := context.allocator,
) -> (
	written: bool,
	err: os.Error,
) {
	// If cannot get the file metadata,
	// for example it doesn't exist, then write.
	info, stat_err := os.stat(filename, allocator)
	defer os.file_info_delete(info, allocator)
	if stat_err != nil {
		return true, os.write_entire_file(filename, data)
	}

	// Fast path for different file sizes. The file content
	// is definitely different if the size differs.
	if info.size != i64(len(data)) {
		return true, os.write_entire_file(filename, data)
	}

	// If the size is the same, ensure it's the same contents.
	// If there's any read errors or the content is different,
	// then force write.
	existing, read_err := os.read_entire_file(filename, allocator)
	defer delete(existing, allocator = allocator)
	if read_err != nil {
		return true, os.write_entire_file(filename, data)
	}
	if !bytes.equal(existing, data) {
		return true, os.write_entire_file(filename, data)
	}

	// All difference tests passed, the content is
	// the same - no write needed.
	return false, nil
}

read_entire_file_aligned :: proc {
	read_entire_file_from_path_aligned,
	read_entire_file_from_file_aligned,
}

// read_entire_file_from_path_aligned does the same as os.read_entire_file_from_path
// but accepts an optional alignment.
@(require_results)
read_entire_file_from_path_aligned :: proc(
	name: string,
	alignment: int,
	allocator: runtime.Allocator,
	loc := #caller_location,
) -> (
	data: []byte,
	err: os.Error,
) {
	f := os.open(name) or_return
	defer os.close(f)
	return read_entire_file_from_file_aligned(
		f = f,
		alignment = alignment,
		allocator = allocator,
		loc = loc,
	)
}

// read_entire_file_from_file_aligned does the same as os.read_entire_file_from_file
// but accepts an optional alignment.
@(require_results)
read_entire_file_from_file_aligned :: proc(
	f: ^os.File,
	alignment: int,
	allocator: runtime.Allocator,
	loc := #caller_location,
) -> (
	data: []byte,
	err: os.Error,
) {
	size: int
	has_size := false
	if size64, serr := os.file_size(f); serr == nil {
		if i64(int(size64)) == size64 {
			has_size = true
			size = int(size64)
		}
	}

	if has_size && size > 0 {
		total: int
		data = make_aligned([]byte, size, alignment, allocator, loc) or_return
		for total < len(data) {
			n: int
			n, err = os.read(f, data[total:])
			total += n
			if err != nil {
				if err == .EOF {
					err = nil
				}
				data = data[:total]
				break
			}
		}
		return
	} else {
		buffer: [1024]byte

		// Workaround to allocate an aligned dynamic array.
		out_buffer: [dynamic]byte
		{
			out_len :: 0
			out_cap :: 0
			runtime.make_dynamic_array_error_loc(loc, out_len, out_cap)
			out_buffer.allocator = allocator // initialize allocator before just in case it fails to allocate any memory
			data := runtime.mem_alloc_bytes(out_cap, alignment, allocator, loc) or_return
			use_zero := data == nil
			raw_out_buffer := (^runtime.Raw_Dynamic_Array)(&out_buffer)
			raw_out_buffer.data = raw_data(data)
			raw_out_buffer.len = 0 if use_zero else out_len
			raw_out_buffer.cap = 0 if use_zero else out_cap
		}

		for {
			n: int
			n, err = os.read(f, buffer[:])
			if _, aerr := append_elems(&out_buffer, ..buffer[:n], loc = loc); aerr != nil {
				return out_buffer[:], aerr
			}
			if err != nil {
				if err == .EOF || err == .Broken_Pipe {
					err = nil
				}
				return out_buffer[:], err
			}
		}
	}
}
