// Manipulate semantic versions.
package utils

import "core:strconv"
import "core:strings"

// compare_sem_ver compares two semantic version slices component by component.
// Returns -1 if a < b (older), 1 if a > b (newer), 0 if equal. Missing
// components are treated as zero.
compare_sem_ver :: proc(a, b: []int) -> int {
	la, lb := len(a), len(b)
	n := max(lb, la)

	for i in 0 ..< n {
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

// parse_sem_ver_string_for_sorting parses a version string like "14", "14.3",
// or "12beta1" into a slice of ints for numeric components. Non-numeric suffixes
// are ignored. Non-parsable components are treated as -1 so they sort lower.
// The returned slice must be deleted with delete() by the caller.
parse_sem_ver_string_for_sorting :: proc(v: string, allocator := context.allocator) -> []int {
	if v == "" {
		out := make([]int, 1, allocator)
		out[0] = 0
		return out
	}

	// Split by '.' or '_'.
	parts := strings.fields_proc(
		v,
		proc(r: rune) -> bool {return r == '.' || r == '_'},
		allocator,
	)
	defer delete(parts, allocator)

	out := make([dynamic]int, 0, len(parts), allocator)
	for p in parts {
		// Trim to leading digits only.
		trimmed := p
		for r, i in p {
			if r < '0' || r > '9' {
				trimmed = p[:i]
				break
			}
		}
		if trimmed == "" {
			// Invalid prefix: append -1 to signal parse error and stop.
			append(&out, -1)
			break
		}
		if n, ok := strconv.parse_int(trimmed, 10); ok {
			append(&out, int(n))
		} else {
			append(&out, -1)
			break
		}
	}

	if len(out) == 0 {
		append(&out, 0)
	}
	return out[:]
}
