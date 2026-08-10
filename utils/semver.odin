// Manipulate semantic versions.
package utils

import "core:strconv"

// compare_sem_ver returns -1, if version a < version b (older), 1, if a > b (newer), 0, if same.
compare_sem_ver :: proc(a, b: []int) -> int {
	la, lb := len(a), len(b)
	n := max(lb, la)

	for i in 0..<n {
		va, vb := 0, 0

		if i < la {
			va = a[i]
		}
		if i < lb {
			vb = b[i]
		}

		if va != vb {
			if va < vb {
				return -1
			}
			return 1
		}
	}

	return 0
}

// parse_sem_ver_string_for_sorting attempts to parse a version string like "14", "14.3", "12beta1", etc.
// It returns a slice of ints for numeric components (non-numeric suffixes are ignored).
// Non-parsable components are treated as -1 so they sort lower.
// The returned slice must be deleted with delete() by the caller.
parse_sem_ver_string_for_sorting :: proc(v: string, allocator := context.allocator) -> []int {
	// Keep only prefix until first non-digit/dot/underscore char
	trimmed := v
	for i in 0..<len(v) {
		r := v[i]
		if r != '.' && r != '_' && (r < '0' || r > '9') {
			trimmed = v[:i]
			break
		}
	}
	if trimmed == "" {
		out := make([]int, 1, allocator)
		out[0] = 0
		return out
	}

	// Split by '.' or '_'.
	parts := make([dynamic]string, 0, 8, allocator)
	defer delete(parts)
	start := 0
	for i in 0..=len(trimmed) {
		if i == len(trimmed) || trimmed[i] == '.' || trimmed[i] == '_' {
			append(&parts, trimmed[start:i])
			start = i + 1
		}
	}

	out := make([]int, len(parts), allocator)
	for i in 0..<len(parts) {
		if n, ok := strconv.parse_int(parts[i], 10); ok {
			out[i] = int(n)
		} else {
			out[i] = -1
		}
	}
	return out
}
